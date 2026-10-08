//! LTspice discrete component databases (`lib/cmp/standard.*` and `user.*`).
//!
//! Implemented from `re/docs/formats/component-db.md`:
//!
//! * `bjt dio jft mos` are SPICE text (`.model` statements, UTF-16LE without
//!   BOM or cp1252) carrying non-SPICE catalog parameters (`Vceo`, `mfg`, ...)
//!   that drive the pick dialogs;
//! * `cap ind bead res` are MFC `CArchive` serializations of `CCapacitorRec`,
//!   `CInductorRec` and `CResistorRec` records (cp1252 strings + float32s).
//!
//! The list for a kind is `standard.<kind>` followed by `user.<kind>` (if
//! present, entries flagged `user`). Parsed files are cached by
//! (path, mtime, length).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::ser::SerializeSeq;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CmpArgs {
    pub lib_root: String,
    pub kind: String,
}

/// One database entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    /// Model name (semiconductors) or part number (passives).
    pub name: String,
    pub mfg: String,
    /// `NPN PNP D NJF PJF VDMOS NMOS PMOS`; empty for passives.
    pub model_type: String,
    /// `N`, `P` or empty.
    pub polarity: String,
    /// Diode `type=` (lowercased) or the capacitor type string.
    pub category: String,
    /// Catalog numbers in SI units (see module docs for the keys per kind).
    pub values: BTreeMap<&'static str, f64>,
    /// Semiconductors: the full `.model` statement (continuations joined).
    pub model: Option<String>,
    /// Came from `user.<kind>`.
    pub user: bool,
}

/// The parts for one kind: standard entries followed by user entries.
/// Serializes as a flat JSON array of [`Part`].
#[derive(Debug, Clone, Default)]
pub struct PartList {
    chunks: Vec<Arc<Vec<Part>>>,
}

impl PartList {
    pub fn len(&self) -> usize {
        self.chunks.iter().map(|c| c.len()).sum()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = &Part> {
        self.chunks.iter().flat_map(|c| c.iter())
    }
}

impl Serialize for PartList {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.len()))?;
        for p in self.iter() {
            seq.serialize_element(p)?;
        }
        seq.end()
    }
}

const KINDS: &[&str] = &["bjt", "dio", "jft", "mos", "cap", "ind", "res", "bead"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PartsArgs {
    #[serde(default)]
    pub lib_root: Option<String>,
    pub kind: String,
}

/// The parts a picker lists, and where they came from.
#[derive(Debug, Serialize)]
pub struct PartsResult {
    /// `ltspice` (the configured library's `cmp/`), `starter` (our
    /// clean-room models in `library/cmp/`) or `none`.
    pub source: &'static str,
    /// The library root whose `cmp/` was read.
    pub root: Option<String>,
    pub parts: PartList,
}

/// Our starter library root (the folder holding `sym/` and `cmp/`).
pub fn starter_root() -> Option<PathBuf> {
    crate::bundled_sym_dir()?.parent().map(Path::to_path_buf)
}

/// Parts for a picker: the LTspice library's database when one is
/// configured (it is also what the netlister includes), else our starter
/// models. This matches what a simulation will find by model name.
pub fn parts(lib_root: Option<&Path>, kind: &str) -> Result<PartsResult, String> {
    if let Some(r) = lib_root.filter(|r| r.join("cmp").is_dir()) {
        return Ok(PartsResult {
            source: "ltspice",
            root: Some(r.to_string_lossy().into_owned()),
            parts: load(r, kind)?,
        });
    }
    if let Some(r) = starter_root().filter(|r| r.join("cmp").is_dir()) {
        return Ok(PartsResult {
            source: "starter",
            root: Some(r.to_string_lossy().into_owned()),
            parts: load(&r, kind)?,
        });
    }
    if !KINDS.contains(&kind) {
        return Err(format!("unknown component database kind {kind:?}"));
    }
    Ok(PartsResult {
        source: "none",
        root: None,
        parts: PartList::default(),
    })
}

// ------------------------------------------------------------------ library scan

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanArgs {
    pub files: Vec<String>,
    #[serde(default)]
    pub schematic_dir: Option<String>,
    /// Also scan every model file in our bundled `library/sub` (the models
    /// the netlister uses when a bundled symbol's subcircuit isn't included).
    #[serde(default)]
    pub bundled: bool,
    #[serde(flatten)]
    pub lib: crate::LibArgs,
}

/// A `.subckt` parameter with its default and the comment that explains it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SubcktParam {
    pub name: String,
    pub default: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SubcktDef {
    pub name: String,
    pub pins: Vec<String>,
    pub params: Vec<SubcktParam>,
    /// The `*` comment block just above the `.subckt` line.
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelDef {
    pub name: String,
    pub model_type: String,
    pub polarity: String,
    pub text: String,
}

/// What a model library file defines.
#[derive(Debug, Clone, Serialize)]
pub struct ScannedFile {
    /// The name as written (`UniversalOpAmp2.lib`).
    pub file: String,
    /// Where it was found; `None` if it wasn't.
    pub path: Option<String>,
    pub error: Option<String>,
    pub subckts: Vec<SubcktDef>,
    pub models: Vec<ModelDef>,
}

/// Find a library file the way the netlister does: absolute, then the
/// schematic's folder, the extra search paths, the LTspice `sub/` and `cmp/`
/// folders, then our starter `cmp/` and `sub/`.
fn resolve_lib_file(file: &str, a: &ScanArgs) -> Option<PathBuf> {
    let f = file.trim().trim_matches('"').trim_matches('\'');
    if f.is_empty() {
        return None;
    }
    let p = PathBuf::from(f.replace('\\', std::path::MAIN_SEPARATOR_STR));
    if p.is_absolute() {
        return p.is_file().then_some(p);
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = a.schematic_dir.as_deref().filter(|d| !d.is_empty()) {
        dirs.push(PathBuf::from(d));
    }
    dirs.extend(a.lib.search_paths.iter().map(PathBuf::from));
    if let Some(r) = a
        .lib
        .lib_root
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
    {
        let r = PathBuf::from(r);
        dirs.push(r.join("sub"));
        dirs.push(r.join("cmp"));
    }
    if let Some(r) = starter_root() {
        dirs.push(r.join("cmp"));
        dirs.push(r.join("sub"));
    }
    dirs.into_iter().map(|d| d.join(&p)).find(|c| c.is_file())
}

/// Scan library files for `.subckt` and `.model` definitions.
pub fn scan(a: &ScanArgs) -> Vec<ScannedFile> {
    let bundled = if a.bundled {
        bundled_sub_files(starter_root().map(|r| r.join("sub")).as_deref())
    } else {
        Vec::new()
    };
    a.files
        .iter()
        .chain(bundled.iter())
        .map(|file| {
            let mut out = ScannedFile {
                file: file.clone(),
                path: None,
                error: None,
                subckts: Vec::new(),
                models: Vec::new(),
            };
            let Some(path) = resolve_lib_file(file, a) else {
                out.error = Some(format!("{file}: not found"));
                return out;
            };
            out.path = Some(path.to_string_lossy().into_owned());
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let (subckts, models) = scan_text(&decode_text(&bytes));
                    out.subckts = subckts;
                    out.models = models;
                }
                Err(e) => out.error = Some(format!("{}: {e}", path.display())),
            }
            out
        })
        .collect()
}

/// The model files in our bundled `sub/` folder, by name, sorted.
fn bundled_sub_files(dir: Option<&Path>) -> Vec<String> {
    let Some(rd) = dir.and_then(|d| std::fs::read_dir(d).ok()) else {
        return Vec::new();
    };
    let mut out: Vec<String> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("sub")))
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    out.sort();
    out
}

/// `.subckt` and `.model` definitions in SPICE library text. Parameter
/// descriptions come from `;` comments on the line that declares them.
pub fn scan_text(text: &str) -> (Vec<SubcktDef>, Vec<ModelDef>) {
    let mut subckts = Vec::new();
    let mut models = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut comment: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if let Some(c) = t.strip_prefix('*') {
            let c = c.trim();
            if !c.is_empty() {
                comment.push(c.to_string());
            }
            i += 1;
            continue;
        }
        // The statement and its `+` continuation lines, each with its comment.
        let mut parts: Vec<(String, String)> = vec![split_comment(t)];
        let mut j = i + 1;
        while j < lines.len() {
            let n = lines[j].trim_start();
            if let Some(rest) = n.strip_prefix('+') {
                parts.push(split_comment(rest));
                j += 1;
            } else if n.trim_start().starts_with('*')
                && j + 1 < lines.len()
                && lines[j + 1].trim_start().starts_with('+')
            {
                j += 1;
            } else {
                break;
            }
        }
        let lower = t.to_ascii_lowercase();
        // Only top-level definitions can be called; nested ones are local.
        if lower.starts_with(".subckt") {
            if depth == 0
                && let Some(s) = parse_subckt(&parts, &comment)
            {
                subckts.push(s);
            }
            depth += 1;
        } else if lower.starts_with(".ends") {
            depth = depth.saturating_sub(1);
        } else if depth == 0 && lower.starts_with(".model") {
            let stmt: Vec<&str> = parts.iter().map(|(s, _)| s.as_str()).collect();
            let stmt = stmt.join(" ");
            if let Some(p) = parse_model(&stmt, false, |_| None) {
                models.push(ModelDef {
                    name: p.name,
                    model_type: p.model_type,
                    polarity: p.polarity,
                    text: stmt,
                });
            }
        }
        if !t.is_empty() {
            comment.clear();
        }
        i = j;
    }
    (subckts, models)
}

fn split_comment(s: &str) -> (String, String) {
    let body = strip_comment(s);
    let rest = s[body.len()..].trim_start_matches(';').trim().to_string();
    (body.trim().to_string(), rest)
}

fn parse_subckt(parts: &[(String, String)], comment: &[String]) -> Option<SubcktDef> {
    let mut name = String::new();
    let mut pins = Vec::new();
    let mut params: Vec<SubcktParam> = Vec::new();
    let mut in_params = false;
    for (k, (body, note)) in parts.iter().enumerate() {
        let mut words: Vec<String> = Vec::new();
        // Join `a = b` into `a=b`.
        for w in body.split_whitespace() {
            let joins =
                w.starts_with('=') || words.last().is_some_and(|l: &String| l.ends_with('='));
            if joins && let Some(l) = words.last_mut() {
                l.push_str(w);
                continue;
            }
            words.push(w.to_string());
        }
        let mut it = words.into_iter();
        if k == 0 {
            it.next(); // .subckt
            name = it.next()?;
        }
        let declared_here: Vec<String> = it.collect();
        let mut line_params = Vec::new();
        for w in declared_here {
            if w.eq_ignore_ascii_case("params:") {
                in_params = true;
                continue;
            }
            if let Some((pn, dv)) = w.split_once('=') {
                in_params = true;
                line_params.push(SubcktParam {
                    name: pn.to_string(),
                    default: dv.to_string(),
                    description: String::new(),
                });
            } else if !in_params {
                pins.push(w);
            }
        }
        if line_params.len() == 1 {
            line_params[0].description = note.clone();
        }
        params.extend(line_params);
    }
    Some(SubcktDef {
        name,
        pins,
        params,
        description: comment.join("\n"),
    })
}

fn is_text_kind(kind: &str) -> bool {
    matches!(kind, "bjt" | "dio" | "jft" | "mos")
}

type CacheEntry = (Option<SystemTime>, u64, Arc<Vec<Part>>);
static CACHE: Mutex<Option<HashMap<PathBuf, CacheEntry>>> = Mutex::new(None);

/// Load `<lib_root>/cmp/standard.<kind>` plus `user.<kind>` if present.
/// Missing files yield an empty list.
pub fn load(lib_root: &Path, kind: &str) -> Result<PartList, String> {
    if !KINDS.contains(&kind) {
        return Err(format!("unknown component database kind {kind:?}"));
    }
    let dir = lib_root.join("cmp");
    let mut list = PartList::default();
    let std_parts = load_file(&dir.join(format!("standard.{kind}")), kind, false, &[])?;
    if let Some(p) = &std_parts {
        list.chunks.push(p.clone());
    }
    let prior: &[Part] = std_parts.as_deref().map_or(&[], |v| v.as_slice());
    if let Some(p) = load_file(&dir.join(format!("user.{kind}")), kind, true, prior)? {
        list.chunks.push(p);
    }
    Ok(list)
}

fn load_file(
    path: &Path,
    kind: &str,
    user: bool,
    prior: &[Part],
) -> Result<Option<Arc<Vec<Part>>>, String> {
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mtime = meta.modified().ok();
    let len = meta.len();
    {
        let g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, l, parts)) = g.as_ref().and_then(|m| m.get(path))
            && *t == mtime
            && *l == len
        {
            return Ok(Some(parts.clone()));
        }
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let parts = if is_text_kind(kind) {
        parse_text(&decode_text(&bytes), user, prior)
    } else {
        parse_archive(&bytes, user).map_err(|e| format!("{}: {e}", path.display()))?
    };
    let parts = Arc::new(parts);
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(HashMap::new)
        .insert(path.to_path_buf(), (mtime, len, parts.clone()));
    Ok(Some(parts))
}

// ------------------------------------------------------------------ text

/// cp1252 code points for bytes 0x80..=0x9F (undefined bytes map to the C1 control).
const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
];

fn cp1252_char(b: u8) -> char {
    if (0x80..0xA0).contains(&b) {
        char::from_u32(u32::from(CP1252_HIGH[usize::from(b - 0x80)])).unwrap_or('\u{FFFD}')
    } else {
        char::from(b)
    }
}

fn decode_cp1252(bytes: &[u8]) -> String {
    if bytes.is_ascii() {
        // Fast path; ASCII is valid UTF-8.
        return String::from_utf8_lossy(bytes).into_owned();
    }
    bytes.iter().map(|&b| cp1252_char(b)).collect()
}

fn decode_utf16le(bytes: &[u8]) -> String {
    let (units, _) = bytes.as_chunks::<2>();
    char::decode_utf16(units.iter().map(|&u| u16::from_le_bytes(u)))
        .map(|r| r.unwrap_or('\u{FFFD}'))
        .collect()
}

/// UTF-16LE without BOM if the second byte is 0 (or a UTF-16LE BOM), else cp1252.
fn decode_text(bytes: &[u8]) -> String {
    let bom = bytes.starts_with(&[0xFF, 0xFE]);
    if bom || (bytes.len() >= 2 && bytes[1] == 0) {
        let body = if bom { &bytes[2..] } else { bytes };
        decode_utf16le(body)
    } else {
        decode_cp1252(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes))
    }
}

/// Strip a `;` comment that is not inside double quotes.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Split SPICE text into statements: `*` comment lines dropped, `+`
/// continuations joined with one space, `;` comments removed.
fn statements(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with('*') {
            continue;
        }
        if let Some(rest) = t.strip_prefix('+') {
            let rest = strip_comment(rest).trim();
            if !cur.is_empty() && !rest.is_empty() {
                cur.push(' ');
                cur.push_str(rest);
            }
            continue;
        }
        if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        cur.push_str(strip_comment(t).trim_end());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[derive(Debug, PartialEq)]
enum Tok<'a> {
    Word(&'a str),
    Eq,
}

/// Tokenize a `.model` body: whitespace, parens and commas separate; `=` is
/// its own token; `"..."` is one word (quotes stripped).
fn tokenize(s: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() || matches!(c, b'(' | b')' | b',') {
            i += 1;
        } else if c == b'=' {
            out.push(Tok::Eq);
            i += 1;
        } else if c == b'"' {
            let start = i + 1;
            let end = s[start..].find('"').map_or(s.len(), |e| start + e);
            out.push(Tok::Word(&s[start..end]));
            i = end + 1;
        } else {
            let start = i;
            while i < b.len()
                && !b[i].is_ascii_whitespace()
                && !matches!(b[i], b'(' | b')' | b',' | b'=' | b'"')
            {
                i += 1;
            }
            out.push(Tok::Word(&s[start..i]));
        }
    }
    out
}

fn num(s: &str) -> Option<f64> {
    tspice_units::parse_number(s).ok().filter(|v| v.is_finite())
}

/// Parse one `.model` statement into a [`Part`]. `None` if it isn't one.
fn parse_model(stmt: &str, user: bool, lookup: impl Fn(&str) -> Option<Part>) -> Option<Part> {
    let head = stmt.get(..6)?;
    if !head.eq_ignore_ascii_case(".model") {
        return None;
    }
    let body = &stmt[6..];
    if !body.starts_with(|c: char| c.is_whitespace()) {
        return None;
    }
    let toks = tokenize(body);
    let mut i = 0;
    let Some(Tok::Word(name)) = toks.first() else {
        return None;
    };
    i += 1;
    let mut base: Option<&str> = None;
    if let Some(Tok::Word(w)) = toks.get(i)
        && w.len() >= 4
        && w[..4].eq_ignore_ascii_case("ako:")
    {
        i += 1;
        if w.len() > 4 {
            base = Some(&w[4..]);
        } else if let Some(Tok::Word(b)) = toks.get(i) {
            base = Some(b);
            i += 1;
        }
    }
    let Some(Tok::Word(ty)) = toks.get(i) else {
        return None;
    };
    i += 1;
    let model_type = ty.to_ascii_uppercase();

    let mut part = base.and_then(&lookup).unwrap_or_else(|| Part {
        name: String::new(),
        mfg: String::new(),
        model_type: String::new(),
        polarity: String::new(),
        category: String::new(),
        values: BTreeMap::new(),
        model: None,
        user,
    });
    part.name = (*name).to_string();
    part.model_type = model_type;
    part.model = Some(stmt.to_string());
    part.user = user;

    let mut pchan = false;
    while i < toks.len() {
        let Tok::Word(key) = toks[i] else {
            i += 1;
            continue;
        };
        let value = if toks.get(i + 1) == Some(&Tok::Eq) {
            let v = match toks.get(i + 2) {
                Some(Tok::Word(v)) => Some(*v),
                _ => None,
            };
            i += if v.is_some() { 3 } else { 2 };
            v
        } else {
            i += 1;
            None
        };
        let k = |s: &str| key.eq_ignore_ascii_case(s);
        match value {
            None => {
                if k("pchan") {
                    pchan = true;
                } else if k("nchan") {
                    pchan = false;
                }
            }
            Some(v) => {
                if k("mfg") {
                    part.mfg = v.replace('_', " ");
                } else if k("type") {
                    part.category = v.to_lowercase();
                } else if k("pchan") {
                    pchan = num(v).is_none_or(|x| x != 0.0);
                } else {
                    let slot = [
                        ("vceo", "vceo"),
                        ("icrating", "ic"),
                        ("vpk", "vbr"),
                        ("iave", "iave"),
                        ("vds", "vds"),
                        ("ron", "ron"),
                        ("qg", "qg"),
                    ]
                    .into_iter()
                    .find(|(p, _)| k(p));
                    if let Some((_, out)) = slot
                        && let Some(x) = num(v)
                    {
                        part.values.insert(out, x);
                    }
                }
            }
        }
    }
    part.polarity = match part.model_type.as_str() {
        "NPN" | "NJF" | "NMOS" => "N",
        "PNP" | "PJF" | "PMOS" => "P",
        "VDMOS" if pchan => "P",
        "VDMOS" => "N",
        _ => "",
    }
    .to_string();
    Some(part)
}

/// Parse a SPICE-text database. `prior` (the standard list, when parsing a
/// user file) is searched for `ako:` bases not found in this file.
fn parse_text(text: &str, user: bool, prior: &[Part]) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for stmt in statements(text) {
        let found = |base: &str| {
            out.iter()
                .rev()
                .chain(prior.iter().rev())
                .find(|p| p.name.eq_ignore_ascii_case(base))
                .cloned()
        };
        if let Some(p) = parse_model(&stmt, user, found) {
            out.push(p);
        }
    }
    out
}

// --------------------------------------------------------------- archive

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.p..self.p.checked_add(n)?)?;
        self.p += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|s| s[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|s| u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits)
    }

    /// MFC `CString`: u8 length, 0xFF -> u16, 0xFFFF -> u32; a `FF FE FF`
    /// prefix marks a UTF-16LE string (length then counts code units).
    fn cstring(&mut self) -> Option<String> {
        let mut unicode = false;
        let len = loop {
            let l = self.u8()?;
            if l != 0xFF {
                break l as usize;
            }
            let l = self.u16()?;
            if l == 0xFFFE {
                unicode = true;
                continue;
            }
            if l != 0xFFFF {
                break l as usize;
            }
            break self.u32()? as usize;
        };
        if unicode {
            let raw = self.take(len.checked_mul(2)?)?;
            Some(decode_utf16le(raw))
        } else {
            Some(decode_cp1252(self.take(len)?))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum RecClass {
    Capacitor,
    Inductor,
    Resistor,
}

/// Round-trip a float32 through its shortest decimal form, so `1e-6f32`
/// becomes `1e-6` rather than `9.99999997e-7`.
fn clean(x: f32) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    x.to_string().parse().unwrap_or(f64::from(x))
}

fn read_record(r: &mut Reader, class: RecClass, user: bool) -> Option<Part> {
    let mfg = r.cstring()?;
    let pn = r.cstring()?;
    let mut part = Part {
        name: String::new(),
        mfg: mfg.trim_matches('"').to_string(),
        model_type: String::new(),
        polarity: String::new(),
        category: String::new(),
        values: BTreeMap::new(),
        model: None,
        user,
    };
    let pn = pn.trim_matches('"').to_string();
    let v = &mut part.values;
    match class {
        RecClass::Capacitor => {
            part.category = r.cstring()?.trim_matches('"').to_string();
            let mut f = [0f32; 7];
            for x in &mut f {
                *x = r.f32()?;
            }
            v.insert("c", clean(f[0]));
            v.insert("v", clean(f[1]));
            for (k, x) in [("irms", f[2]), ("rser", f[3]), ("lser", f[5])] {
                if x != 0.0 {
                    v.insert(k, clean(x));
                }
            }
            part.name = pn;
        }
        RecClass::Inductor => {
            let mut f = [0f32; 5];
            for x in &mut f {
                *x = r.f32()?;
            }
            v.insert("l", clean(f[0]));
            v.insert("ipk", clean(f[1]));
            v.insert("rser", clean(f[2]));
            for (k, x) in [("rpar", f[3]), ("cpar", f[4])] {
                if x != 0.0 {
                    v.insert(k, clean(x));
                }
            }
            part.name = pn;
        }
        RecClass::Resistor => {
            let mut f = [0f32; 3];
            for x in &mut f {
                *x = r.f32()?;
            }
            let ohms = clean(f[0]);
            v.insert("r", ohms);
            v.insert("power", clean(f[1]));
            // Fraction -> percent, rounded to kill float noise (0.01 -> 1).
            v.insert("tol", (clean(f[2]) * 100.0 * 1e9).round() / 1e9);
            part.name = if pn.is_empty() {
                tspice_units::format_eng(
                    ohms,
                    tspice_units::EngFormat {
                        digits: 4,
                        ascii_micro: false,
                        capital_kilo: true,
                    },
                )
            } else {
                pn
            };
        }
    }
    Some(part)
}

/// Parse an MFC `CArchive` collection of `C*Rec` objects. A truncated or
/// unrecognised record ends the list; that is an error only if no record
/// was read at all.
fn parse_archive(bytes: &[u8], user: bool) -> Result<Vec<Part>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let mut r = Reader { b: bytes, p: 0 };
    let count = match r.u16() {
        Some(0xFFFF) => r.u32().ok_or("truncated count")? as usize,
        Some(n) => n as usize,
        None => return Err("truncated count".into()),
    };
    // MFC load map: index 0 is null; classes and objects share the counter.
    let mut map_count: u32 = 1;
    let mut classes: Vec<(u32, RecClass)> = Vec::new();
    let mut out = Vec::with_capacity(count.min(bytes.len() / 8));
    let mut err: Option<String> = None;
    for _ in 0..count {
        let Some(tag) = r.u16() else {
            err = Some("truncated record".into());
            break;
        };
        let class_ref = match tag {
            0xFFFF => {
                let rec = (|| {
                    let _schema = r.u16()?;
                    let n = r.u16()? as usize;
                    Some(r.take(n)?.to_vec())
                })();
                let Some(name) = rec else {
                    err = Some("truncated class header".into());
                    break;
                };
                let class = match name.as_slice() {
                    b"CCapacitorRec" => RecClass::Capacitor,
                    b"CInductorRec" => RecClass::Inductor,
                    b"CResistorRec" => RecClass::Resistor,
                    other => {
                        err = Some(format!(
                            "unknown record class {:?}",
                            String::from_utf8_lossy(other)
                        ));
                        break;
                    }
                };
                classes.push((map_count, class));
                map_count += 1;
                Some(class)
            }
            0x7FFF => r
                .u32()
                .filter(|t| t & 0x8000_0000 != 0)
                .and_then(|t| lookup_class(&classes, t & 0x7FFF_FFFF)),
            t if t & 0x8000 != 0 => lookup_class(&classes, u32::from(t & 0x7FFF)),
            _ => None,
        };
        let Some(class) = class_ref else {
            err = Some(format!("bad record tag {tag:#06x} at byte {}", r.p - 2));
            break;
        };
        map_count += 1; // the object itself
        match read_record(&mut r, class, user) {
            Some(p) => out.push(p),
            None => {
                err = Some("truncated record".into());
                break;
            }
        }
    }
    match err {
        Some(e) if out.is_empty() => Err(e),
        _ => Ok(out),
    }
}

fn lookup_class(classes: &[(u32, RecClass)], idx: u32) -> Option<RecClass> {
    classes.iter().find(|(i, _)| *i == idx).map(|(_, c)| *c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn tmp_lib() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!(
            "tspice-cmpdb-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("cmp")).unwrap();
        d
    }

    fn utf16(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
    }

    /// Minimal CArchive writer for our own synthetic records.
    struct Ar(Vec<u8>);
    impl Ar {
        fn new(count: usize) -> Self {
            let mut a = Ar(Vec::new());
            if count >= 0xFFFF {
                a.0.extend_from_slice(&0xFFFFu16.to_le_bytes());
                a.0.extend_from_slice(&(count as u32).to_le_bytes());
            } else {
                a.0.extend_from_slice(&(count as u16).to_le_bytes());
            }
            a
        }
        fn class(&mut self, first: bool, name: &str) {
            if first {
                self.0.extend_from_slice(&[0xFF, 0xFF, 0, 0]);
                self.0.extend_from_slice(&(name.len() as u16).to_le_bytes());
                self.0.extend_from_slice(name.as_bytes());
            } else {
                self.0.extend_from_slice(&[0x01, 0x80]);
            }
        }
        fn s(&mut self, bytes: &[u8]) {
            if bytes.len() < 0xFF {
                self.0.push(bytes.len() as u8);
            } else {
                self.0.push(0xFF);
                self.0
                    .extend_from_slice(&(bytes.len() as u16).to_le_bytes());
            }
            self.0.extend_from_slice(bytes);
        }
        fn f(&mut self, xs: &[f32]) {
            for x in xs {
                self.0.extend_from_slice(&x.to_le_bytes());
            }
        }
    }

    #[test]
    fn text_bjt_utf16_continuation_ako() {
        let lib = tmp_lib();
        let text = "* Synthetic test library \u{a9} us\n*\n\
.model QA1 NPN(IS=1E-15 VAF=50\n\
+   BF=150 IKF=0.2\n\
+   Vceo = 45 Icrating=300m  Mfg=Acme_Semi) ; trailing note\n\
\n\
.model QA2 ako:QA1 NPN(Vceo=60)\n\
.model QB1 PNP Bf=99 vceo=20 ICRATING=1.5 mfg=\"Foo Bar\"\n";
        std::fs::write(lib.join("cmp/standard.bjt"), utf16(text)).unwrap();
        let list = load(&lib, "bjt").unwrap();
        let v: Vec<&Part> = list.iter().collect();
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].name, "QA1");
        assert_eq!(v[0].mfg, "Acme Semi");
        assert_eq!(v[0].polarity, "N");
        assert_eq!(v[0].model_type, "NPN");
        assert_eq!(v[0].values["vceo"], 45.0);
        assert_eq!(v[0].values["ic"], 0.3);
        assert_eq!(
            v[0].model.as_deref(),
            Some(
                ".model QA1 NPN(IS=1E-15 VAF=50 BF=150 IKF=0.2 \
                 Vceo = 45 Icrating=300m  Mfg=Acme_Semi)"
            )
        );
        // ako inherits catalog values, overrides its own.
        assert_eq!(v[1].name, "QA2");
        assert_eq!(v[1].mfg, "Acme Semi");
        assert_eq!(v[1].values["vceo"], 60.0);
        assert_eq!(v[1].values["ic"], 0.3);
        assert_eq!(v[2].polarity, "P");
        assert_eq!(v[2].mfg, "Foo Bar");
        assert_eq!(v[2].values["ic"], 1.5);
        assert!(v.iter().all(|p| !p.user));

        // user file appended and flagged; JSON shape.
        std::fs::write(lib.join("cmp/user.bjt"), b".model QU1 PNP(Vceo=12)\n").unwrap();
        let list = load(&lib, "bjt").unwrap();
        assert_eq!(list.len(), 4);
        let json = serde_json::to_value(&list).unwrap();
        assert_eq!(json[3]["name"], "QU1");
        assert_eq!(json[3]["user"], true);
        assert_eq!(json[3]["modelType"], "PNP");
        assert_eq!(json[3]["values"]["vceo"], 12.0);
        std::fs::remove_dir_all(&lib).ok();
    }

    #[test]
    fn text_mos_pchan_and_dio_cp1252() {
        let lib = tmp_lib();
        let mos = "* x\n.model MX1 VDMOS(pchan Rg=3 Vto=-1 mfg=Acme Vds=-30 Ron=25m Qg=12n)\n\
.model MX2 VDMOS(Rg=3 Vds=60 Ron=5m Qg=40n mfg=Acme)\n\
.model MX3 VDMOS(PCHAN Rg=1)\n\
.model MX4 NMOS (Level=3 W=10u)\n";
        std::fs::write(lib.join("cmp/standard.mos"), utf16(mos)).unwrap();
        let v: Vec<Part> = load(&lib, "mos").unwrap().iter().cloned().collect();
        let pol: Vec<&str> = v.iter().map(|p| p.polarity.as_str()).collect();
        assert_eq!(pol, ["P", "N", "P", "N"]);
        assert_eq!(v[0].values["vds"], -30.0);
        assert_eq!(v[0].values["ron"], 0.025);
        assert_eq!(v[0].values["qg"], 12e-9);
        assert_eq!(v[3].model_type, "NMOS");

        // cp1252: 0xA9 copyright in a comment, 0xB5 micro in a value, 0x80 euro.
        let mut dio = b"* \xA9 test\n".to_vec();
        dio.extend_from_slice(
            b".model DX1 D(Is=1n Iave=500\xB5 Vpk=40 mfg=Caf\xE9_\x80 type=Schottky)\n\
.model DX2 D(Is=1n Vpk=5.1 type=zener)\n",
        );
        std::fs::write(lib.join("cmp/standard.dio"), &dio).unwrap();
        let v: Vec<Part> = load(&lib, "dio").unwrap().iter().cloned().collect();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].values["iave"], 500e-6);
        assert_eq!(v[0].values["vbr"], 40.0);
        assert_eq!(v[0].mfg, "Caf\u{e9} \u{20ac}");
        assert_eq!(v[0].category, "schottky");
        assert_eq!(v[0].polarity, "");
        assert_eq!(v[1].category, "zener");
        std::fs::remove_dir_all(&lib).ok();
    }

    #[test]
    fn archive_cap_ind_res() {
        let lib = tmp_lib();
        let mut a = Ar::new(2);
        a.class(true, "CCapacitorRec");
        a.s(b"Acme");
        a.s(b"CAP-001");
        a.s(b"X7R");
        a.f(&[2.2e-6, 25.0, 0.0, 0.004, 0.0, 1e-9, 0.0]);
        a.class(false, "");
        a.s(b"W\xFCrth");
        a.s(b"CAP-002");
        a.s(b"Al electrolytic");
        a.f(&[100e-6, 63.0, 1.5, 0.0, 0.0, 0.0, 0.0]);
        std::fs::write(lib.join("cmp/standard.cap"), &a.0).unwrap();
        let v: Vec<Part> = load(&lib, "cap").unwrap().iter().cloned().collect();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].name, "CAP-001");
        assert_eq!(v[0].mfg, "Acme");
        assert_eq!(v[0].category, "X7R");
        assert_eq!(v[0].values["c"], 2.2e-6);
        assert_eq!(v[0].values["rser"], 0.004);
        assert_eq!(v[0].values["lser"], 1e-9);
        assert!(!v[0].values.contains_key("irms"));
        assert_eq!(v[1].mfg, "W\u{fc}rth");
        assert_eq!(v[1].values["irms"], 1.5);
        assert!(!v[1].values.contains_key("rser"));
        assert!(v[0].model.is_none());

        // Inductors (and beads, same class); long string uses the 0xFF+u16 form.
        let long = vec![b'x'; 300];
        let mut a = Ar::new(2);
        a.class(true, "CInductorRec");
        a.s(b"Coils Inc");
        a.s(&long);
        a.f(&[10e-6, 2.5, 0.05, 1000.0, 2e-12]);
        a.class(false, "");
        a.s(b"Coils Inc");
        a.s(b"L-2");
        a.f(&[1e-3, 0.1, 3.0, 0.0, 0.0]);
        std::fs::write(lib.join("cmp/standard.ind"), &a.0).unwrap();
        std::fs::write(lib.join("cmp/user.bead"), &a.0).unwrap();
        let v: Vec<Part> = load(&lib, "ind").unwrap().iter().cloned().collect();
        assert_eq!(v[0].name.len(), 300);
        assert_eq!(v[0].values["l"], 10e-6);
        assert_eq!(v[0].values["rpar"], 1000.0);
        assert_eq!(v[0].values["cpar"], 2e-12);
        assert_eq!(v[1].values.len(), 3);
        let b = load(&lib, "bead").unwrap();
        assert_eq!(b.len(), 2);
        assert!(b.iter().all(|p| p.user));

        // Resistors: f1 = power [W], f2 = tolerance fraction.
        let mut a = Ar::new(2);
        a.class(true, "CResistorRec");
        a.s(b"");
        a.s(b"");
        a.f(&[28700.0, 0.25, 0.05]);
        a.class(false, "");
        a.s(b"");
        a.s(b"");
        a.f(&[10.0, 0.1, 0.01]);
        std::fs::write(lib.join("cmp/standard.res"), &a.0).unwrap();
        let v: Vec<Part> = load(&lib, "res").unwrap().iter().cloned().collect();
        assert_eq!(v[0].values["r"], 28700.0);
        assert_eq!(v[0].values["power"], 0.25);
        assert_eq!(v[0].values["tol"], 5.0);
        assert_eq!(v[0].name, "28.7K");
        assert_eq!(v[1].values["tol"], 1.0);
        assert_eq!(v[1].name, "10");
        std::fs::remove_dir_all(&lib).ok();
    }

    #[test]
    fn archive_truncated_and_corrupt() {
        let mut a = Ar::new(3);
        a.class(true, "CResistorRec");
        a.s(b"");
        a.s(b"");
        a.f(&[10.0, 0.1, 0.01]);
        a.class(false, "");
        a.s(b"");
        a.0.extend_from_slice(&[1, 2]); // truncated second record
        assert_eq!(parse_archive(&a.0, false).unwrap().len(), 1);
        assert!(parse_archive(&[1, 0, 0xFF, 0xFF, 0, 0, 3, 0, b'C'], false).is_err());
        assert!(parse_archive(&[1, 0, 0x01, 0x80], false).is_err());
        assert!(parse_archive(&[], false).unwrap().is_empty());
        // 0xFFFF + u32 count form.
        let mut a = Ar::new(0x1_0000);
        a.class(true, "CResistorRec");
        a.s(b"");
        a.s(b"");
        a.f(&[1.0, 0.1, 0.01]);
        assert_eq!(parse_archive(&a.0, false).unwrap().len(), 1);
    }

    #[test]
    fn starter_library_lists_parts() {
        let r = parts(None, "dio").unwrap();
        assert_eq!(r.source, "starter");
        assert!(r.parts.len() >= 10, "{} diodes", r.parts.len());
        let npn = parts(None, "bjt").unwrap();
        assert!(npn.parts.iter().filter(|p| p.polarity == "N").count() >= 10);
        let q = npn
            .parts
            .iter()
            .find(|p| p.name == "2N3904")
            .expect("2N3904");
        assert_eq!(q.values["vceo"], 40.0);
        assert!(!q.mfg.is_empty());
        assert!(parts(None, "mos").unwrap().parts.len() >= 10);
        assert!(parts(None, "jft").unwrap().parts.len() >= 10);
        // A configured LTspice root without cmp/ falls back to the starter set.
        let lib = tmp_lib();
        std::fs::remove_dir_all(lib.join("cmp")).ok();
        assert_eq!(parts(Some(&lib), "dio").unwrap().source, "starter");
        std::fs::remove_dir_all(&lib).ok();
    }

    #[test]
    fn scan_subckts_and_models() {
        let text = "* A test macromodel\n* with two comment lines\n\
.subckt amp in+ in- vcc vee out params: Avol=1Meg ; open-loop gain\n\
+ GBW = 10Meg ; gain-bandwidth\n\
+ Slew=10Meg Vos=0\n\
R1 in+ in- 1Meg\n\
.model LOCALD D\n\
.subckt inner a b\n.ends\n\
.ends\n\
.subckt plain a b\n.ends\n\
.model DX D(Is=1n)\n\
.model QX NPN Bf=100\n";
        let (s, m) = scan_text(text);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].name, "amp");
        assert_eq!(s[0].pins, ["in+", "in-", "vcc", "vee", "out"]);
        let names: Vec<_> = s[0].params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Avol", "GBW", "Slew", "Vos"]);
        assert_eq!(s[0].params[0].default, "1Meg");
        assert_eq!(s[0].params[0].description, "open-loop gain");
        assert_eq!(s[0].params[1].default, "10Meg");
        assert_eq!(s[0].params[1].description, "gain-bandwidth");
        assert_eq!(
            s[0].description,
            "A test macromodel\nwith two comment lines"
        );
        assert_eq!(s[1].pins, ["a", "b"]);
        assert_eq!(m.len(), 2);
        assert_eq!(m[1].model_type, "NPN");
        assert_eq!(m[1].polarity, "N");
    }

    #[test]
    fn scan_resolves_files() {
        let lib = tmp_lib();
        std::fs::create_dir_all(lib.join("sub")).unwrap();
        std::fs::write(lib.join("sub/x.lib"), ".subckt foo a b\n.ends\n").unwrap();
        let a = ScanArgs {
            files: vec!["x.lib".into(), "missing.lib".into()],
            schematic_dir: None,
            bundled: false,
            lib: crate::LibArgs {
                search_paths: vec![],
                lib_root: Some(lib.to_string_lossy().into_owned()),
            },
        };
        let r = scan(&a);
        assert_eq!(r[0].subckts[0].name, "foo");
        assert!(r[1].error.is_some());
        std::fs::remove_dir_all(&lib).ok();
    }

    #[test]
    fn scan_lists_bundled_models() {
        // Our own op amp (library/sub/opamp.sub): listed with `bundled`, and
        // `.lib opamp.sub` resolves to it with no LTspice library, as when netlisting.
        let a = ScanArgs {
            files: vec!["opamp.sub".into()],
            schematic_dir: None,
            bundled: true,
            lib: crate::LibArgs {
                search_paths: vec![],
                lib_root: None,
            },
        };
        let r = scan(&a);
        assert!(r[0].error.is_none(), "{:?}", r[0].error);
        assert_eq!(r[0].subckts[0].name, "opamp");
        let b = r[1..]
            .iter()
            .find(|f| f.file == "opamp.sub")
            .expect("bundled opamp.sub");
        assert_eq!(b.subckts[0].pins, ["invin", "noninvin", "out"]);
        let names: Vec<_> = b.subckts[0]
            .params
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(names, ["Aol", "GBW"]);
        assert!(bundled_sub_files(None).is_empty());
    }

    #[test]
    fn missing_and_bad_kind() {
        let lib = tmp_lib();
        assert!(load(&lib, "jft").unwrap().is_empty());
        assert!(load(&lib, "xyz").is_err());
        std::fs::remove_dir_all(&lib).ok();
    }

    /// Manual check against a real LTspice `lib` folder (not shipped):
    /// `TSPICE_LTSPICE_LIB=/path/to/lib cargo test -p tspice-app-core -- --ignored`.
    #[test]
    #[ignore]
    fn real_ltspice_lib_counts() {
        let Ok(root) = std::env::var("TSPICE_LTSPICE_LIB") else {
            eprintln!("TSPICE_LTSPICE_LIB not set; skipping");
            return;
        };
        let root = PathBuf::from(root);
        let expect = [
            ("bjt", 297),
            ("dio", 926),
            ("jft", 138),
            ("mos", 1204),
            ("cap", 10804),
            ("ind", 13368),
            ("res", 481),
            ("bead", 371),
        ];
        for (kind, n) in expect {
            let t = std::time::Instant::now();
            let list = load(&root, kind).unwrap();
            let cold = t.elapsed();
            let t = std::time::Instant::now();
            let _ = load(&root, kind).unwrap();
            eprintln!(
                "{kind}: {} parts, cold {cold:?}, cached {:?}",
                list.len(),
                t.elapsed()
            );
            assert_eq!(list.iter().filter(|p| !p.user).count(), n, "{kind}");
        }
        let cap = load(&root, "cap").unwrap();
        let c0 = cap.iter().next().unwrap();
        assert_eq!(c0.mfg, "AVX");
        assert_eq!(c0.name, "TAJA105K016");
        assert_eq!(c0.category, "Tantalum");
        assert_eq!(c0.values["c"], 1e-6);
        assert_eq!(c0.values["v"], 16.0);
        assert_eq!(c0.values["rser"], 11.0);
        assert!(!c0.values.contains_key("irms"));
    }

    /// With no LTspice library, a schematic using a starter part by name
    /// netlists `.lib <library>/cmp/standard.bjt` and simulates.
    #[test]
    fn starter_2n3904_circuit_runs() {
        use tspice_session::SessionConfig;
        use tspice_session::pipeline::{self, RunControl, RunOptions, RunStatus};
        let sym = crate::bundled_sym_dir().expect("library/sym");
        assert!(starter_root().unwrap().join("cmp/standard.bjt").is_file());
        let config = SessionConfig {
            builtin_sym: Some(sym),
            ..Default::default()
        };
        let d = tmp_lib();
        let asc = "Version 4\nSHEET 1 1000 300\n\
            FLAG 0 16 vcc\nFLAG 0 96 0\n\
            FLAG 416 16 vcc\nFLAG 416 96 c\n\
            FLAG 816 16 vcc\nFLAG 816 96 b\n\
            FLAG 664 0 c\nFLAG 600 48 b\nFLAG 664 96 0\n\
            SYMBOL voltage 0 0 R0\nSYMATTR InstName V1\nSYMATTR Value 5\n\
            SYMBOL res 400 0 R0\nSYMATTR InstName R1\nSYMATTR Value 1k\n\
            SYMBOL res 800 0 R0\nSYMATTR InstName R2\nSYMATTR Value 470k\n\
            SYMBOL npn 600 0 R0\nSYMATTR InstName Q1\nSYMATTR Value 2N3904\n\
            TEXT 0 200 Left 2 !.op\n";
        let path = d.join("q2n3904.asc");
        std::fs::write(&path, asc).unwrap();
        let library = config.symbol_library();
        let out = pipeline::run(
            &path,
            None,
            &config,
            &library,
            &RunOptions::default(),
            &RunControl::default(),
        );
        assert_eq!(out.summary.status, RunStatus::Ok, "{:?}", out.summary.error);
        let netlist = out.netlist.clone().unwrap_or_default();
        assert!(netlist.contains("standard.bjt"), "{netlist}");
        let op = out.op.as_ref().or(out.main.as_ref()).expect("op dataset");
        let vc = op.runs[0].columns.real(op.var_index("V(c)").expect("V(c)"))[0];
        let vb = op.runs[0].columns.real(op.var_index("V(b)").expect("V(b)"))[0];
        // Ib ≈ 9 µA, so Ic ≈ hFE·Ib is a few mA: active region, base ≈ 0.65 V.
        assert!((0.5..0.8).contains(&vb), "V(b) = {vb}");
        assert!((0.3..4.5).contains(&vc), "V(c) = {vc}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
