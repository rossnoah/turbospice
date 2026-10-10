//! Engine calls behind the app's bridge, as one JSON-in/JSON-out dispatcher.
//!
//! The Tauri app exposes [`call`] as the `engine` command; the dev server
//! (browser mode) talks to the same code through the `tspice-app-rpc` binary
//! over stdin/stdout. Keeping a single implementation means the browser
//! harness and Playwright screenshots exercise exactly what the desktop app
//! runs.
//!
//! Documents cross the boundary as `tspice-schematic`'s serde types, including
//! each record's original text (`raw`), so a schematic that round-trips
//! through the UI unchanged is written back byte for byte.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tspice_schematic::asc::AscItem;
use tspice_schematic::netlist::{element_name, netlist_connectivity};
use tspice_schematic::{
    LibraryConfig, NetlistOptions, PlotSettings, Schematic, Symbol, SymbolLibrary,
};

mod cmpdb;
mod netlist_tools;
pub mod sim;
mod symindex;
pub mod wavebin;

/// Read an LTspice-format `.raw` file (with `.step` values from the sibling
/// `.log` when the file has several runs).
pub fn read_waveform(path: &Path) -> Result<tspice_wave::dataset::Dataset, String> {
    let mut ds = tspice_wave::raw::read_raw_file(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .dataset;
    if ds.runs.len() > 1 {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let stem = name.strip_suffix(".raw").unwrap_or(&name);
        if let Ok(b) = std::fs::read(path.with_file_name(format!("{stem}.log"))) {
            tspice_wave::raw::apply_log_steps(&mut ds, &decode_log(&b));
        }
    }
    Ok(ds)
}

/// The native results store a run of `input` writes while it simulates.
pub fn store_path_for(input: &Path) -> PathBuf {
    tspice_session::pipeline::store_path_for(input, None)
}

/// Decode a `.log` file: UTF-16LE (LTspice) or UTF-8.
pub fn decode_log(bytes: &[u8]) -> String {
    if bytes.len() > 1 && bytes[1] == 0 {
        let u: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

/// Dispatch one engine call. `args` is the command's argument object.
pub fn call(cmd: &str, args: Value) -> Result<Value, String> {
    match cmd {
        "sim_run" => to_json(sim::run(parse(args)?)?),
        "sim_progress" => to_json(sim::progress(parse_or_default(args)?)),
        "sim_jobs" => to_json(sim::jobs()),
        "sim_pause" => to_json(sim::pause(parse(args)?)),
        "sim_listing" => to_json(sim::expanded_listing(parse(args)?)?),
        "sim_live" => to_json(sim::live(parse(args)?)?),
        "sim_stop" => to_json(sim::stop(parse_or_default(args)?)),
        "meas_run" => to_json(sim::meas_run(parse(args)?)?),
        "schematic_open" => to_json(schematic_open(parse(args)?)?),
        "schematic_parse" => {
            let a: TextArgs = parse(args)?;
            to_json(Schematic::parse_str(&a.text))
        }
        "schematic_save" => {
            let a: SaveArgs = parse(args)?;
            let bytes = a.schematic.to_bytes();
            std::fs::write(&a.path, bytes).map_err(|e| format!("{}: {e}", a.path))?;
            Ok(Value::Null)
        }
        "schematic_text" => {
            let a: DocArgs = parse(args)?;
            Ok(Value::String(a.schematic.to_text()))
        }
        "symbols_load" => to_json(symbols_load(parse(args)?)),
        "symbol_search" => {
            let a: SearchArgs = parse(args)?;
            let lib = library(&a.lib);
            to_json(lib.search(&a.query, a.limit.unwrap_or(200)))
        }
        "symbol_index" => {
            let a: IndexArgs = parse(args)?;
            let lib = library(&a.lib);
            let roots = browse_roots(&a.lib, a.schematic_dir.as_deref());
            to_json(&*symindex::index(&lib, &roots))
        }
        "symbol_read" => {
            let a: PathArgs = parse(args)?;
            let bytes = std::fs::read(&a.path).map_err(|e| format!("{}: {e}", a.path))?;
            to_json(Symbol::parse(&bytes))
        }
        "symbol_parse" => {
            let a: TextArgs = parse(args)?;
            to_json(Symbol::parse_str(&a.text))
        }
        "symbol_save" => {
            let a: SymbolSaveArgs = parse(args)?;
            // Our shipped library is read-only to the app, whatever spelling
            // of the path (symlink, case, `..`) reaches it.
            if is_shipped_library_path(Path::new(&a.path)) {
                return Err(format!(
                    "{}: TurboSpice's bundled library isn't changed in place; save a copy in a folder of your own",
                    a.path
                ));
            }
            // "Save a copy to my symbols" may target a folder that doesn't exist yet.
            if let Some(dir) = Path::new(&a.path).parent()
                && !dir.as_os_str().is_empty()
            {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::write(&a.path, a.symbol.to_bytes()).map_err(|e| format!("{}: {e}", a.path))?;
            if let Ok(g) = LIB.lock()
                && let Some((_, lib)) = g.as_ref()
            {
                lib.refresh();
            }
            symindex::invalidate();
            Ok(Value::Null)
        }
        "symbol_text" => {
            let a: SymbolArgs = parse(args)?;
            Ok(Value::String(a.symbol.to_text()))
        }
        "library_info" => {
            let a: LibArgs = parse(args)?;
            to_json(LibraryInfo {
                roots: library_roots(&a)
                    .into_iter()
                    .map(|(p, label)| symindex::IndexRoot {
                        label,
                        path: p.to_string_lossy().into_owned(),
                    })
                    .collect(),
                bundled: bundled_sym_dir().map(|p| p.to_string_lossy().into_owned()),
            })
        }
        "library_is_shipped" => {
            let a: PathArgs = parse(args)?;
            Ok(Value::Bool(is_shipped_library_path(Path::new(&a.path))))
        }
        "library_refresh" => {
            *LIB.lock().map_err(|e| e.to_string())? = None;
            symindex::invalidate();
            Ok(Value::Null)
        }
        "schematic_netlist" => to_json(schematic_netlist(parse(args)?)),
        "netlist_subckts" => to_json(netlist_tools::subckts(parse(args)?)?),
        "netlist_check" => to_json(netlist_tools::check(parse(args)?)),
        "netlist_resolve" => to_json(netlist_tools::resolve(parse(args)?)),
        "schematic_subckt" => to_json(netlist_tools::schematic_subckt(parse(args)?)),
        "schematic_nets" => to_json(schematic_nets(parse(args)?)),
        "plt_open" => {
            let a: PathArgs = parse(args)?;
            match std::fs::read(&a.path) {
                Ok(b) => to_json(PlotSettings::parse(&b)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
                Err(e) => Err(format!("{}: {e}", a.path)),
            }
        }
        "plt_save" => {
            let a: PltSaveArgs = parse(args)?;
            std::fs::write(&a.path, a.plt.to_bytes()).map_err(|e| format!("{}: {e}", a.path))?;
            Ok(Value::Null)
        }
        "plt_text" => {
            let a: PltArgs = parse(args)?;
            Ok(Value::String(a.plt.to_text()))
        }
        "plt_parse" => {
            let a: TextArgs = parse(args)?;
            to_json(PlotSettings::parse_str(&a.text))
        }
        "component_db" => {
            let a: cmpdb::CmpArgs = parse(args)?;
            to_json(cmpdb::load(Path::new(&a.lib_root), &a.kind)?)
        }
        "component_parts" => {
            let a: cmpdb::PartsArgs = parse(args)?;
            let root = a
                .lib_root
                .as_deref()
                .map(str::trim)
                .filter(|r| !r.is_empty());
            to_json(cmpdb::parts(root.map(Path::new), &a.kind)?)
        }
        "library_scan" => to_json(cmpdb::scan(&parse(args)?)),
        "examples_using" => to_json(symindex::examples_using(&parse(args)?)),
        "files_stat" => to_json(files_stat(parse(args)?)),
        "scratch_dir" => to_json(scratch_dir(parse(args)?)?),
        c if c.starts_with("wave_") => tspice_wave::rpc::call(c, args),
        _ => Err(format!("unknown engine command {cmd:?}")),
    }
}

fn parse<T: for<'de> Deserialize<'de>>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("bad arguments: {e}"))
}

/// Like [`parse`], but `null`/missing arguments give the default.
fn parse_or_default<T: for<'de> Deserialize<'de> + Default>(v: Value) -> Result<T, String> {
    if v.is_null() {
        return Ok(T::default());
    }
    parse(v)
}

fn to_json<T: Serialize>(v: T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct PathsArgs {
    paths: Vec<String>,
}

/// Whether a file exists, and when it was last modified.
#[derive(Serialize, Debug, PartialEq)]
struct FileStat {
    exists: bool,
    /// Milliseconds since the Unix epoch.
    modified: Option<f64>,
}

/// Existence and modification time of each path (the Recent list).
fn files_stat(a: PathsArgs) -> Vec<FileStat> {
    a.paths
        .iter()
        .map(|p| match std::fs::metadata(p) {
            Ok(m) => FileStat {
                exists: true,
                modified: m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs_f64() * 1000.0),
            },
            Err(_) => FileStat {
                exists: false,
                modified: None,
            },
        })
        .collect()
}

#[derive(Deserialize)]
struct ScratchArgs {
    /// A name unique to the document (letters, digits, `-`, `_`).
    key: String,
}

/// A private temporary folder for an untitled document's simulation outputs
/// (`<temp>/TurboSpice/untitled-<key>`), created if needed.
fn scratch_dir(a: ScratchArgs) -> Result<String, String> {
    let key: String = a
        .key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if key.is_empty() {
        return Err("bad scratch key".into());
    }
    let dir = temp_dir()
        .join("TurboSpice")
        .join(format!("untitled-{}-{key}", process_id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir.to_string_lossy().into_owned())
}

/// This process's id (0 in the browser build: WASI has none).
fn process_id() -> u32 {
    if cfg!(target_family = "wasm") {
        0
    } else {
        std::process::id()
    }
}

/// The system temporary folder (`/tmp` in the browser build: WASI has none).
fn temp_dir() -> PathBuf {
    if cfg!(target_family = "wasm") {
        PathBuf::from("/tmp")
    } else {
        std::env::temp_dir()
    }
}

#[derive(Deserialize)]
struct PathArgs {
    path: String,
}

#[derive(Deserialize)]
struct TextArgs {
    text: String,
}

#[derive(Deserialize)]
struct SaveArgs {
    path: String,
    schematic: Schematic,
}

#[derive(Deserialize)]
struct DocArgs {
    schematic: Schematic,
}

#[derive(Deserialize)]
struct PltSaveArgs {
    path: String,
    plt: PlotSettings,
}

#[derive(Deserialize)]
struct PltArgs {
    plt: PlotSettings,
}

#[derive(Deserialize)]
struct SymbolSaveArgs {
    path: String,
    symbol: Symbol,
}

#[derive(Deserialize)]
struct SymbolArgs {
    symbol: Symbol,
}

/// Where symbols come from: the user's extra folders, the LTspice library
/// root (the folder holding `sym/` and `cmp/`) and our bundled library.
#[derive(Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LibArgs {
    #[serde(default)]
    pub search_paths: Vec<String>,
    #[serde(default)]
    pub lib_root: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchArgs {
    query: String,
    #[serde(flatten)]
    lib: LibArgs,
    limit: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IndexArgs {
    #[serde(flatten)]
    lib: LibArgs,
    schematic_dir: Option<String>,
}

#[derive(Serialize)]
struct LibraryInfo {
    roots: Vec<symindex::IndexRoot>,
    bundled: Option<String>,
}

// ---------------------------------------------------------------- library

static LIBRARY_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Where our bundled library (`<dir>/sym`) is installed (the desktop app's
/// resources). Without it, the source tree's `library/` is used.
pub fn set_library_dir(dir: PathBuf) {
    let _ = LIBRARY_DIR.set(dir);
}

/// Our own symbol library (`library/sym`), searched after the user's folders
/// and the LTspice library. `TSPICE_LIBRARY_DIR` overrides it.
pub fn bundled_sym_dir() -> Option<PathBuf> {
    let source_tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../library/sym");
    // Debug builds run against the source tree: Tauri's copy of the
    // resources in target/debug is only refreshed when the app crate is
    // rebuilt, so it goes stale when only library/ changes.
    if cfg!(debug_assertions)
        && std::env::var_os("TSPICE_LIBRARY_DIR").is_none()
        && source_tree.is_dir()
    {
        return Some(source_tree.canonicalize().unwrap_or(source_tree));
    }
    let configured = std::env::var_os("TSPICE_LIBRARY_DIR")
        .map(PathBuf::from)
        .or_else(|| LIBRARY_DIR.get().cloned());
    if let Some(d) = configured {
        let p = d.join("sym");
        if p.is_dir() {
            return Some(p);
        }
    }
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../library/sym");
    p.is_dir().then(|| p.canonicalize().unwrap_or(p))
}

/// `path` with symlinks and `..` resolved. A path that doesn't exist yet
/// (a Save As target) resolves its nearest existing ancestor and keeps the rest.
fn canonical_lenient(path: &Path) -> PathBuf {
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    let mut cur = path.to_path_buf();
    loop {
        if let Ok(c) = cur.canonicalize() {
            return rest.iter().rev().fold(c, |p, r| p.join(r));
        }
        match (cur.file_name().map(|n| n.to_os_string()), cur.parent()) {
            (Some(n), Some(parent)) => {
                rest.push(n);
                cur = parent.to_path_buf();
            }
            _ => return path.to_path_buf(),
        }
    }
}

/// Whether `path` is inside our shipped symbol library (`library/sym` or
/// `library/sym-iec`), compared after resolving symlinks, and without regard
/// to case on macOS and Windows (their volumes are usually case-insensitive).
pub fn is_shipped_library_path(path: &Path) -> bool {
    let Some(sym) = bundled_sym_dir() else {
        return false;
    };
    let key = |p: &Path| {
        let s = canonical_lenient(p).to_string_lossy().replace('\\', "/");
        if cfg!(any(target_os = "macos", target_os = "windows")) {
            s.to_lowercase()
        } else {
            s
        }
    };
    let p = key(path);
    let iec = sym.with_file_name("sym-iec");
    [sym, iec].iter().any(|d| {
        let d = key(d);
        p.len() > d.len() && p.starts_with(&d) && p[d.len()..].starts_with('/')
    })
}

/// The LTspice library's `sym` folder for a configured library root (the
/// root itself is accepted if it already is a `sym` folder).
fn ltspice_sym_dir(lib: &LibArgs) -> Option<PathBuf> {
    let root = PathBuf::from(lib.lib_root.as_deref()?.trim());
    let sym = root.join("sym");
    if sym.is_dir() {
        Some(sym)
    } else if root.is_dir()
        && root
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("sym"))
    {
        Some(root)
    } else {
        None
    }
}

/// Library roots in resolution order (after the schematic's own folder):
/// the user's folders, ours, then the LTspice library.
fn library_roots(lib: &LibArgs) -> Vec<(PathBuf, String)> {
    let mut out: Vec<(PathBuf, String)> = Vec::new();
    let mut push = |p: PathBuf, label: String| {
        if !out.iter().any(|(q, _)| *q == p) {
            out.push((p, label));
        }
    };
    for p in &lib.search_paths {
        let pb = PathBuf::from(p);
        let label = pb
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| p.clone());
        push(pb, label);
    }
    // Same order as the session's netlister: our symbols, then LTspice's.
    if let Some(p) = bundled_sym_dir() {
        push(p, "turbo-spice".into());
    }
    if let Some(p) = ltspice_sym_dir(lib) {
        push(p, "LTspice".into());
    }
    out
}

/// Roots shown in the part browser: the schematic's folder first (top level
/// only), then the library roots.
fn browse_roots(lib: &LibArgs, schematic_dir: Option<&str>) -> Vec<(PathBuf, String, bool)> {
    let mut out: Vec<(PathBuf, String, bool)> = Vec::new();
    if let Some(d) = schematic_dir.filter(|d| !d.is_empty()) {
        out.push((PathBuf::from(d), "This folder".into(), false));
    }
    for (p, l) in library_roots(lib) {
        if !out.iter().any(|(q, _, _)| *q == p) {
            out.push((p, l, true));
        }
    }
    out
}

/// The symbol library for the current configuration. Rebuilt (and its file
/// index re-scanned) only when the roots change or on `library_refresh`.
static LIB: Mutex<Option<(Vec<PathBuf>, Arc<SymbolLibrary>)>> = Mutex::new(None);

fn library(lib: &LibArgs) -> Arc<SymbolLibrary> {
    let roots: Vec<PathBuf> = library_roots(lib).into_iter().map(|(p, _)| p).collect();
    let mut g = LIB.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((paths, l)) = g.as_ref()
        && *paths == roots
    {
        return l.clone();
    }
    let l = Arc::new(SymbolLibrary::new(LibraryConfig {
        user_paths: roots.clone(),
        lib_sym_root: None,
        schematic_subdirs: true,
    }));
    *g = Some((roots, l.clone()));
    l
}

// ---------------------------------------------------------------- schematics

#[derive(Serialize)]
struct OpenResult {
    schematic: Schematic,
}

fn schematic_open(a: PathArgs) -> Result<OpenResult, String> {
    let bytes = std::fs::read(&a.path).map_err(|e| format!("{}: {e}", a.path))?;
    Ok(OpenResult {
        schematic: Schematic::parse(&bytes),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SymbolsArgs {
    names: Vec<String>,
    schematic_dir: Option<String>,
    #[serde(flatten)]
    lib: LibArgs,
}

#[derive(Serialize)]
struct LoadedSymbol {
    name: String,
    path: String,
    symbol: Symbol,
}

fn symbols_load(a: SymbolsArgs) -> Vec<Option<LoadedSymbol>> {
    let lib = library(&a.lib);
    let dir = a.schematic_dir.as_deref().map(Path::new);
    let load = |lib: &SymbolLibrary| -> Vec<Option<LoadedSymbol>> {
        a.names
            .iter()
            .map(|n| {
                lib.resolve(n, dir).map(|r| LoadedSymbol {
                    name: n.clone(),
                    path: r.path.to_string_lossy().into_owned(),
                    symbol: (*r.symbol).clone(),
                })
            })
            .collect()
    };
    let out = load(&lib);
    // A miss may be a file created since the folders were indexed: re-scan
    // (at most every few seconds, so genuinely missing symbols stay cheap).
    if out.iter().any(Option::is_none) && rescan_allowed() {
        lib.refresh();
        symindex::invalidate();
        return load(&lib);
    }
    out
}

fn rescan_allowed() -> bool {
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut g = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(3)) {
        return false;
    }
    *g = Some(std::time::Instant::now());
    true
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NetlistArgs {
    path: Option<String>,
    schematic: Schematic,
    #[serde(flatten)]
    lib: LibArgs,
}

fn schematic_netlist(a: NetlistArgs) -> tspice_schematic::NetlistResult {
    let lib = library(&a.lib);
    let path = a.path.as_deref().map(Path::new);
    tspice_schematic::netlist(&a.schematic, path, &lib, &NetlistOptions::default())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NetsArgs {
    schematic: Schematic,
    schematic_dir: Option<String>,
    #[serde(flatten)]
    lib: LibArgs,
}

/// One net, by item indices into `Schematic::items`.
#[derive(Serialize, Debug)]
pub struct NetInfo {
    pub name: String,
    pub kind: tspice_schematic::connectivity::NetKind,
    pub wires: Vec<usize>,
    pub flags: Vec<usize>,
    /// `(item, pin index in symbol file order)`.
    pub pins: Vec<(usize, usize)>,
}

/// Net names and element names as the netlister (and so the simulator's
/// output) sees them.
#[derive(Serialize, Debug)]
pub struct NetsResult {
    pub nets: Vec<NetInfo>,
    /// `(item, SPICE element name)` for every netlisted symbol.
    pub elements: Vec<(usize, String)>,
    /// `(item, pin names in file order)` for every resolved symbol.
    pub pin_names: Vec<(usize, Vec<String>)>,
}

fn schematic_nets(a: NetsArgs) -> NetsResult {
    let lib = library(&a.lib);
    let dir = a.schematic_dir.as_deref().map(Path::new);
    let sch = &a.schematic;
    let mut resolved: HashMap<usize, Arc<Symbol>> = HashMap::new();
    for (i, it) in sch.items.iter().enumerate() {
        if let AscItem::Symbol(s) = it
            && let Some(r) = lib.resolve(&s.name, dir)
        {
            resolved.insert(i, r.symbol);
        }
    }
    let conn = netlist_connectivity(sch, |i| resolved.get(&i).map(|s| s.as_ref()));
    let nets = conn
        .nets
        .iter()
        .map(|n| NetInfo {
            name: n.name.clone(),
            kind: n.kind,
            wires: n.wires.clone(),
            flags: n.flags.clone(),
            pins: n.pins.iter().map(|p| (p.item, p.pin)).collect(),
        })
        .collect();
    let mut elements = Vec::new();
    let mut pin_names = Vec::new();
    let mut items: Vec<&usize> = resolved.keys().collect();
    items.sort();
    for &i in items {
        if let AscItem::Symbol(inst) = &sch.items[i] {
            let sym = &resolved[&i];
            if let Some(n) = element_name(inst, sym) {
                elements.push((i, n));
            }
            pin_names.push((i, sym.pins().map(|p| p.name().to_string()).collect()));
        }
    }
    NetsResult {
        nets,
        elements,
        pin_names,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn files_stat_and_scratch_dir() {
        use super::call;
        use serde_json::json;
        let dir = call("scratch_dir", json!({"key": "t-1/../x"})).unwrap();
        let dir = dir.as_str().unwrap().to_string();
        assert!(dir.contains("untitled-") && !dir.contains(".."));
        let f = std::path::Path::new(&dir).join("a.asc");
        std::fs::write(&f, "x").unwrap();
        let missing = std::path::Path::new(&dir).join("missing.asc");
        let r = call("files_stat", json!({"paths": [f, missing]})).unwrap();
        assert_eq!(r[0]["exists"], true);
        assert!(r[0]["modified"].as_f64().unwrap() > 1.6e12);
        assert_eq!(r[1]["exists"], false);
        assert!(r[1]["modified"].is_null());
        assert!(call("scratch_dir", json!({"key": "../"})).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shipped_library_guard_sees_through_path_spellings() {
        use super::{bundled_sym_dir, call, is_shipped_library_path};
        use std::path::Path;
        let sym = bundled_sym_dir().expect("bundled library");
        let asy = sym.join("OpAmps/opamp.asy");
        assert!(is_shipped_library_path(&asy));
        assert!(is_shipped_library_path(
            &sym.with_file_name("sym-iec").join("res.asy")
        ));
        // `..` spellings and not-yet-existing targets inside it.
        assert!(is_shipped_library_path(&sym.join("OpAmps/../res.asy")));
        assert!(is_shipped_library_path(&sym.join("new/dir/mine.asy")));
        // A symlink to the library.
        let tmp = std::env::temp_dir().join(format!("tspice-shipped-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let link = tmp.join("lib");
        let _ = std::fs::remove_file(&link);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&sym, &link).unwrap();
            assert!(is_shipped_library_path(&link.join("OpAmps/opamp.asy")));
        }
        // Case on case-insensitive volumes.
        if cfg!(target_os = "macos") {
            let upper = asy.to_string_lossy().to_uppercase();
            assert!(is_shipped_library_path(Path::new(&upper)));
        }
        assert!(!is_shipped_library_path(&tmp.join("opamp.asy")));
        assert!(!is_shipped_library_path(
            &sym.with_file_name("symbols-of-mine").join("x.asy")
        ));
        // The save command refuses it.
        let sym_text = std::fs::read_to_string(&asy).unwrap();
        let parsed = call("symbol_parse", serde_json::json!({ "text": sym_text })).unwrap();
        #[cfg(unix)]
        {
            let r = call(
                "symbol_save",
                serde_json::json!({ "path": link.join("OpAmps/opamp.asy"), "symbol": parsed }),
            );
            assert!(
                r.is_err(),
                "saving into the bundled library through a symlink must fail"
            );
        }
        let _ = parsed;
        std::fs::remove_dir_all(&tmp).ok();
    }

    use super::*;
    use serde_json::json;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-app-core-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const RES: &str = "Version 4\r\nSymbolType CELL\r\nLINE Normal 16 16 16 96\r\nWINDOW 0 36 40 Left 2\r\nWINDOW 3 36 76 Left 2\r\nSYMATTR Prefix R\r\nSYMATTR Value R\r\nPIN 16 16 NONE 0\r\nPINATTR PinName A\r\nPINATTR SpiceOrder 1\r\nPIN 16 96 NONE 0\r\nPINATTR PinName B\r\nPINATTR SpiceOrder 2\r\n";

    const SCH: &str = "Version 4\r\nSHEET 1 880 680\r\nWIRE 16 16 96 16\r\n\r\nWIRE 16 96 16 128\r\nFLAG 96 16 Out\r\nFLAG 16 128 0\r\nSYMBOL res 0 0 R0\r\nWINDOW 3 40 80 Left 2\r\nSYMATTR InstName R1\r\nSYMATTR Value 1k\r\nTEXT 0 200 Left 2 !.op\r\n";

    #[test]
    fn open_json_save_is_byte_exact() {
        let d = tmp("rt");
        let p = d.join("a.asc");
        std::fs::write(&p, SCH).unwrap();
        let opened = call("schematic_open", json!({ "path": p })).unwrap();
        // Through JSON text, as over IPC.
        let text = serde_json::to_string(&opened["schematic"]).unwrap();
        let back: Value = serde_json::from_str(&text).unwrap();
        let out = d.join("b.asc");
        call("schematic_save", json!({ "path": out, "schematic": back })).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), SCH.as_bytes());
    }

    #[test]
    fn symbols_nets_and_netlist() {
        let d = tmp("nets");
        std::fs::write(d.join("res.asy"), RES).unwrap();
        let sch = call("schematic_parse", json!({ "text": SCH })).unwrap();
        let syms = call(
            "symbols_load",
            json!({ "names": ["res", "nope"], "schematicDir": d, "searchPaths": [] }),
        )
        .unwrap();
        assert_eq!(syms[0]["name"], "res");
        assert!(syms[1].is_null());
        let nets = call(
            "schematic_nets",
            json!({ "schematic": sch, "schematicDir": d, "searchPaths": [] }),
        )
        .unwrap();
        let names: Vec<&str> = nets["nets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"Out") && names.contains(&"0"), "{names:?}");
        // The R1 symbol is item 4 (two wires, two flags before it).
        assert_eq!(nets["elements"][0], json!([4, "R1"]));
        let nl = call(
            "schematic_netlist",
            json!({ "path": d.join("a.asc"), "schematic": sch, "searchPaths": [] }),
        )
        .unwrap();
        let text = nl["text"].as_str().unwrap();
        assert!(text.contains("R1 Out 0 1k"), "{text}");
        assert!(text.contains(".op"));
    }

    #[test]
    fn simulates_in_process() {
        let d = tmp("sim");
        let p = d.join("div.cir");
        std::fs::write(
            &p,
            "* divider\nV1 in 0 6\nR1 in out 1k\nR2 out 0 2k\n.op\n.end\n",
        )
        .unwrap();
        // Unsaved text wins over the file.
        let text = "* divider\nV1 in 0 3\nR1 in out 1k\nR2 out 0 2k\n.op\n.end\n";
        let r = call(
            "sim_run",
            json!({ "path": p, "text": text, "searchPaths": [] }),
        )
        .unwrap();
        assert_eq!(r["status"], "ok", "{r}");
        let raw = r["rawPath"].as_str().unwrap();
        let ds = read_waveform(Path::new(raw)).unwrap();
        let i = ds
            .variables
            .iter()
            .position(|v| v.name.eq_ignore_ascii_case("V(out)"))
            .unwrap();
        let v = match &ds.runs[0].columns {
            tspice_wave::dataset::Columns::Real(c) => c[i][0],
            other => panic!("{other:?}"),
        };
        assert!((v - 2.0).abs() < 1e-9, "{v}");
        assert!(
            !call("sim_progress", json!({ "path": p })).unwrap()["running"]
                .as_bool()
                .unwrap()
        );
        assert_eq!(
            call("sim_stop", json!({ "path": p })).unwrap(),
            json!(false)
        );
        // A broken netlist reports structured diagnostics.
        let r = call(
            "sim_run",
            json!({ "path": p, "text": "* bad\nR1 a\n.op\n.end\n", "searchPaths": [] }),
        )
        .unwrap();
        assert_ne!(r["status"], "ok");
        assert!(!r["diagnostics"].as_array().unwrap().is_empty() || !r["error"].is_null());
    }

    #[test]
    fn concurrent_jobs_pause_and_stop() {
        let d = tmp("jobs");
        let long =
            "* long\nV1 in 0 SINE(0 1 10k)\nR1 in out 1k\nC1 out 0 10n\n.tran 0 2 0 1u\n.end\n";
        let paths: Vec<PathBuf> = ["a.cir", "b.cir"].iter().map(|n| d.join(n)).collect();
        let handles: Vec<_> = paths
            .iter()
            .map(|p| {
                let p = p.clone();
                let text = long.to_string();
                std::thread::spawn(move || {
                    call(
                        "sim_run",
                        json!({ "path": p, "text": text, "searchPaths": [] }),
                    )
                    .unwrap()
                })
            })
            .collect();
        // Both run at once.
        let t0 = std::time::Instant::now();
        loop {
            let jobs = call("sim_jobs", json!({})).unwrap();
            let mine = jobs
                .as_array()
                .unwrap()
                .iter()
                .filter(|j| j["path"].as_str().is_some_and(|p| p.contains("-jobs")))
                .count();
            if mine == 2 {
                break;
            }
            assert!(t0.elapsed().as_secs() < 20, "jobs never both started");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // Pause both, check one is frozen.
        let a = paths[0].to_string_lossy().to_string();
        for p in &paths {
            assert_eq!(
                call("sim_pause", json!({ "path": p, "paused": true })).unwrap(),
                json!(true)
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        let p1 = call("sim_progress", json!({ "path": a })).unwrap();
        assert_eq!(p1["paused"], true);
        std::thread::sleep(std::time::Duration::from_millis(100));
        let p2 = call("sim_progress", json!({ "path": a })).unwrap();
        assert_eq!(p1["x"], p2["x"]);
        assert!(p2["steps"].as_u64().unwrap() <= 1);
        // Stop both: they end "cancelled" with partial results.
        for p in &paths {
            assert_eq!(call("sim_stop", json!({ "path": p })).unwrap(), json!(true));
        }
        for h in handles {
            let r = h.join().unwrap();
            assert_eq!(r["status"], "cancelled", "{r}");
            assert!(r["stoppedAt"].as_f64().is_some(), "{r}");
            assert!(r["rawPath"].is_string(), "{r}");
        }
        for p in &paths {
            assert_eq!(
                call("sim_progress", json!({ "path": p })).unwrap()["running"],
                false
            );
        }
    }

    #[test]
    fn listing_and_live_json() {
        let d = tmp("listing");
        let p = d.join("x.cir");
        let text = "* x\nV1 a 0 1\nR1 a 0 {1k*2}\n.op\n.end\n";
        let r = call("sim_listing", json!({ "path": p, "text": text })).unwrap();
        assert!(r["text"].as_str().unwrap().contains("R1 a 0 r=2000"), "{r}");
        let r = call("sim_run", json!({ "path": p, "text": "* x\nV1 a 0 PULSE(0 1 0 1u)\nR1 a b 1k\nC1 b 0 1n\n.tran 10u\n.end\n" })).unwrap();
        assert_eq!(r["status"], "ok");
        let live = call("sim_live", json!({ "path": p, "have": [] })).unwrap();
        assert_eq!(live["analysis"], "tran");
        let n = live["runs"][0]["points"].as_u64().unwrap();
        assert!(n > 2);
        let again = call("sim_live", json!({ "path": p, "have": [n] })).unwrap();
        assert_eq!(again["runs"][0]["points"], 0);
    }

    #[test]
    fn plt_roundtrip() {
        let d = tmp("plt");
        let p = d.join("a.plt");
        let src = "[Transient Analysis]\r\n{\r\n   Npanes: 1\r\n   {\r\n      traces: 1 {524290,0,\"V(out)\"}\r\n      X: ('m',0,0,0.001,0.01)\r\n      Y[0]: (' ',1,-0.2,0.2,2.2)\r\n      Y[1]: ('_',0,1e+308,0,-1e+308)\r\n      Volts: (' ',0,0,1,-0.2,0.2,2.2)\r\n      Log: 0 0 0\r\n      GridStyle: 1\r\n   }\r\n}\r\n";
        std::fs::write(&p, src).unwrap();
        let plt = call("plt_open", json!({ "path": p })).unwrap();
        let out = d.join("b.plt");
        call("plt_save", json!({ "path": out, "plt": plt })).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), src);
        assert!(
            call("plt_open", json!({ "path": d.join("missing.plt") }))
                .unwrap()
                .is_null()
        );
    }
}
