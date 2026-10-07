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

/// Dispatch one engine call. `args` is the command's argument object.
pub fn call(cmd: &str, args: Value) -> Result<Value, String> {
    match cmd {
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
            let lib = library(&a.search_paths);
            to_json(lib.search(&a.query, a.limit.unwrap_or(200)))
        }
        "library_refresh" => {
            *LIB.lock().map_err(|e| e.to_string())? = None;
            Ok(Value::Null)
        }
        "schematic_netlist" => to_json(schematic_netlist(parse(args)?)),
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
        _ => Err(format!("unknown engine command {cmd:?}")),
    }
}

fn parse<T: for<'de> Deserialize<'de>>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("bad arguments: {e}"))
}

fn to_json<T: Serialize>(v: T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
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
#[serde(rename_all = "camelCase")]
struct SearchArgs {
    query: String,
    #[serde(default)]
    search_paths: Vec<String>,
    limit: Option<usize>,
}

// ---------------------------------------------------------------- library

/// The symbol library for the current search paths. Rebuilt (and its file
/// index re-scanned) only when the paths change or on `library_refresh`.
static LIB: Mutex<Option<(Vec<String>, Arc<SymbolLibrary>)>> = Mutex::new(None);

fn library(search_paths: &[String]) -> Arc<SymbolLibrary> {
    let mut g = LIB.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((paths, lib)) = g.as_ref()
        && paths == search_paths
    {
        return lib.clone();
    }
    let lib = Arc::new(SymbolLibrary::new(LibraryConfig {
        user_paths: search_paths.iter().map(PathBuf::from).collect(),
        lib_sym_root: None,
        schematic_subdirs: true,
    }));
    *g = Some((search_paths.to_vec(), lib.clone()));
    lib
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
    #[serde(default)]
    search_paths: Vec<String>,
}

#[derive(Serialize)]
struct LoadedSymbol {
    name: String,
    path: String,
    symbol: Symbol,
}

fn symbols_load(a: SymbolsArgs) -> Vec<Option<LoadedSymbol>> {
    let lib = library(&a.search_paths);
    let dir = a.schematic_dir.as_deref().map(Path::new);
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
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NetlistArgs {
    path: Option<String>,
    schematic: Schematic,
    #[serde(default)]
    search_paths: Vec<String>,
}

fn schematic_netlist(a: NetlistArgs) -> tspice_schematic::NetlistResult {
    let lib = library(&a.search_paths);
    let path = a.path.as_deref().map(Path::new);
    tspice_schematic::netlist(&a.schematic, path, &lib, &NetlistOptions::default())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NetsArgs {
    schematic: Schematic,
    schematic_dir: Option<String>,
    #[serde(default)]
    search_paths: Vec<String>,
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
    let lib = library(&a.search_paths);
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
