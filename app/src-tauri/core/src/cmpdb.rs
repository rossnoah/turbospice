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
}
