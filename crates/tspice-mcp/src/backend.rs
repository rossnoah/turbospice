//! The MCP tool surface over a [`tspice_session::Session`].
//!
//! Coverage: everything LTspice 26's MCP server offers (designs, content,
//! netlist, simulation jobs, logs, raw-file info, waveform reads with a size
//! cap, SQLite export, reference docs), plus structured schematic edits with
//! undo, connectivity, operating point, signal statistics, ad-hoc `.meas`
//! and PNG plots.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tspice_session::results::{ExportRequest, ReadRequest};
use tspice_session::{
    DocId, FileKind, JobState, Operation, RunOptions, Session, SessionError, plot,
};

use crate::{Backend, Content, Notifier, ResourceDef, ToolAnnotations, ToolDef, ToolResult};

/// A reference document served as a resource and through the doc tools.
pub struct RefDoc {
    pub name: &'static str,
    pub summary: &'static str,
    pub text: &'static str,
}

/// Our documentation, embedded at build time.
pub const REFERENCE_DOCS: &[RefDoc] = &[
    RefDoc {
        name: "architecture",
        summary: "TurboSpice architecture, CLI, MCP and roadmap (docs/PLAN.md)",
        text: include_str!("../../../docs/PLAN.md"),
    },
    RefDoc {
        name: "dot-commands",
        summary: "Simulation directives: .tran .ac .dc .op .noise .tf .step .meas .param .func .options .ic .save .four and more",
        text: include_str!("../../../re/docs/spec/dot-commands.md"),
    },
    RefDoc {
        name: "elements",
        summary: "Circuit elements (R C L K V I E F G H B D Q J M S W T A X ...) and their netlist syntax and instance parameters",
        text: include_str!("../../../re/docs/spec/elements.md"),
    },
    RefDoc {
        name: "models",
        summary: "Device .model types and their parameters (diode, BJT, JFET, MOSFET, VDMOS, switches, ...)",
        text: include_str!("../../../re/docs/spec/models.md"),
    },
    RefDoc {
        name: "expressions",
        summary: "Expression language: operators, functions, B-source and .param semantics",
        text: include_str!("../../../re/docs/spec/expressions.md"),
    },
    RefDoc {
        name: "lexical",
        summary: "Netlist lexical rules: numbers and suffixes, comments, continuation lines, names",
        text: include_str!("../../../re/docs/spec/lexical.md"),
    },
    RefDoc {
        name: "options",
        summary: ".options keys, defaults and meaning",
        text: include_str!("../../../re/docs/spec/options.md"),
    },
    RefDoc {
        name: "analysis-semantics",
        summary: "How analyses behave: operating point strategy, transient timestep, AC, DC sweeps, stepping",
        text: include_str!("../../../re/docs/spec/analysis-semantics.md"),
    },
    RefDoc {
        name: "waveforms",
        summary: "Waveform viewer features and waveform expressions",
        text: include_str!("../../../re/docs/spec/waveform-and-gui-features.md"),
    },
    RefDoc {
        name: "netlist-and-log",
        summary: "Netlist files, .log layout, .meas output formats and the .meas SQLite database",
        text: include_str!("../../../re/docs/formats/netlist-and-log.md"),
    },
    RefDoc {
        name: "raw-format",
        summary: "The .raw waveform file format (binary/ASCII, stepped runs, flags)",
        text: include_str!("../../../re/docs/formats/raw.md"),
    },
    RefDoc {
        name: "asc-format",
        summary: "The .asc schematic format: records, coordinates, orientations, connectivity rules",
        text: include_str!("../../../re/docs/formats/asc.md"),
    },
];

const DOC_SCHEME: &str = "tspice-doc:///";

/// MCP backend backed by a session.
pub struct SessionBackend {
    pub session: Session,
}

impl SessionBackend {
    pub fn new(session: Session) -> SessionBackend {
        SessionBackend { session }
    }
}

fn s(v: &str) -> Value {
    json!({"type": "string", "description": v})
}

fn path_prop(what: &str) -> Value {
    s(&format!(
        "Optional path of the {what} (absolute, or '#<id>' for an open document). Defaults to the active design."
    ))
}

fn obj(props: Value, required: &[&str]) -> Value {
    let mut o = json!({"type": "object", "properties": props});
    if !required.is_empty() {
        o["required"] = json!(required);
    }
    o
}

fn tool(name: &str, title: &str, read_only: bool, description: &str, schema: Value) -> ToolDef {
    ToolDef {
        name: name.into(),
        description: description.into(),
        input_schema: schema,
        annotations: Some(ToolAnnotations {
            title: Some(title.into()),
            read_only_hint: Some(read_only),
            destructive_hint: (!read_only).then_some(false),
            idempotent_hint: None,
        }),
    }
}

fn signal_read_props() -> Value {
    json!({
        "path": path_prop("results (.raw/.tsw) or design whose results to use"),
        "signals": {"type": "array", "items": {"type": "string"}, "description": "Signal names exactly as listed by get_raw_info (e.g. 'V(out)', 'I(R1)'); a bare node name means its voltage."},
        "steps": {"type": "array", "items": {"type": "integer", "minimum": 0}, "description": "0-based .step indices to include (default: all)."},
        "x_min": {"type": "number", "description": "Start of the x-axis window (seconds, hertz, or sweep units)."},
        "x_max": {"type": "number", "description": "End of the x-axis window."},
    })
}

fn operation_schema() -> Value {
    let schema = schemars::schema_for!(Operation);
    let mut v = serde_json::to_value(&schema).unwrap_or_default();
    let defs = v
        .as_object_mut()
        .and_then(|o| o.remove("$defs"))
        .unwrap_or_else(|| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.remove("$schema");
        o.remove("title");
    }
    let mut defs = defs;
    defs["Operation"] = v;
    json!({
        "type": "object",
        "properties": {
            "path": path_prop("schematic or netlist"),
            "operations": {
                "type": "array",
                "items": {"$ref": "#/$defs/Operation"},
                "description": "Edits applied in order. Each is undoable. Coordinates are LTspice schematic units (grid 16, y grows downward)."
            },
            "save": {"type": "boolean", "description": "Write the document to disk afterwards (default true)."}
        },
        "required": ["operations"],
        "$defs": defs,
    })
}

pub(crate) fn tool_defs() -> Vec<ToolDef> {
    vec![
        tool(
            "list_designs",
            "List open designs",
            true,
            "Lists every open document (schematics, netlists, results) with its id, path, type, whether it has unsaved edits, undo/redo availability and whether results are loaded. The active design is marked.",
            obj(json!({}), &[]),
        ),
        tool(
            "open_design",
            "Open a design",
            false,
            "Opens a schematic (.asc), netlist (.cir/.net/.sp/.lib/.sub) or results file (.raw/.tsw) and makes it the active design. Returns its id, type and whether it was already open. A headless session starts with nothing open.",
            obj(
                json!({"path": s("Absolute path of the file to open.")}),
                &["path"],
            ),
        ),
        tool(
            "create_design",
            "Create a design",
            false,
            "Creates a new schematic (.asc, empty unless 'text' is given) or netlist (.cir/.net) at 'path', writes it to disk and makes it active. Use edit_schematic to draw a schematic.",
            obj(
                json!({"path": s("Absolute path of the new file (.asc or netlist extension)."), "text": s("Optional initial content.")}),
                &["path"],
            ),
        ),
        tool(
            "close_design",
            "Close a design",
            false,
            "Closes an open document without saving.",
            obj(json!({"path": path_prop("document")}), &[]),
        ),
        tool(
            "get_active_design",
            "Get the active design",
            true,
            "Returns the active document's id, path and type, or an empty path when nothing is open.",
            obj(json!({}), &[]),
        ),
        tool(
            "get_design_content",
            "Get design text",
            true,
            "Returns the full text of a schematic (.asc records) or netlist, including unsaved edits.",
            obj(json!({"path": path_prop("schematic or netlist")}), &[]),
        ),
        tool(
            "set_design_content",
            "Replace design text",
            false,
            "Replaces the whole text of a schematic or netlist (undoable) and saves it unless save=false. Prefer edit_schematic for schematics. Returns diagnostics from checking the new content.",
            obj(
                json!({"path": path_prop("schematic or netlist"), "text": s("The new content."), "save": {"type": "boolean", "description": "Write to disk (default true)."}}),
                &["text"],
            ),
        ),
        tool(
            "save_design",
            "Save a design",
            false,
            "Writes a document to disk, optionally under a new path ('save_as').",
            obj(
                json!({"path": path_prop("document"), "save_as": s("Optional new absolute path.")}),
                &[],
            ),
        ),
        tool(
            "edit_schematic",
            "Edit a schematic",
            false,
            "Applies structured edits: place_symbol, add_wire, add_flag (net label, '0' = ground), add_text (SPICE directive or comment), edit_text, move, rotate, mirror, set_attribute, delete, replace_text, set_text. Targets name symbols by instance name, wires by endpoints, texts by index or content. Returns what each edit changed (assigned instance names, item indices) and diagnostics of the resulting circuit. Every edit can be undone with undo.",
            operation_schema(),
        ),
        tool(
            "list_schematic_items",
            "List schematic items",
            true,
            "Lists the items of a schematic in file order (symbols with instance names, positions, orientation and attributes; wires; flags; texts) with indices usable as edit targets.",
            obj(json!({"path": path_prop("schematic")}), &[]),
        ),
        tool(
            "undo",
            "Undo",
            false,
            "Undoes the last edit of a document (saves the result unless save=false).",
            obj(
                json!({"path": path_prop("document"), "save": {"type": "boolean"}}),
                &[],
            ),
        ),
        tool(
            "redo",
            "Redo",
            false,
            "Redoes the last undone edit of a document (saves the result unless save=false).",
            obj(
                json!({"path": path_prop("document"), "save": {"type": "boolean"}}),
                &[],
            ),
        ),
        tool(
            "get_operation_log",
            "Get the edit history",
            true,
            "Returns the session's operation log: every edit, undo and redo with its document and time.",
            obj(json!({}), &[]),
        ),
        tool(
            "get_netlist",
            "Get the SPICE netlist",
            true,
            "Returns the SPICE netlist of a design (generated from a schematic, LTspice-compatible) and any netlisting problems.",
            obj(json!({"path": path_prop("schematic or netlist")}), &[]),
        ),
        tool(
            "get_diagnostics",
            "Get diagnostics",
            true,
            "Parses and elaborates a design without simulating and returns structured diagnostics (file, line, column, severity, code, message), plus the diagnostics of its last simulation run.",
            obj(json!({"path": path_prop("schematic or netlist")}), &[]),
        ),
        tool(
            "get_connectivity",
            "Get nets and pins",
            true,
            "Returns every net of a design with the component pins on it (schematics: symbol pins with positions; netlists: flattened element terminals).",
            obj(json!({"path": path_prop("schematic or netlist")}), &[]),
        ),
        tool(
            "run_simulation",
            "Run a simulation",
            false,
            "Simulates a design. Writes <name>.raw, <name>.log (with .meas results), <name>.op.raw and <name>.db next to it, like LTspice. By default waits for completion (sending progress notifications when the request has a progressToken) and returns a summary: status, analysis, steps, points, timings, .meas values, warnings and errors. With wait=false it returns a job id immediately; poll get_simulation_status.",
            obj(
                json!({
                    "path": path_prop("schematic or netlist"),
                    "wait": {"type": "boolean", "description": "Wait for the run to finish (default true)."},
                    "timeout_s": {"type": "number", "description": "Cancel the simulation after this many seconds (default 300)."},
                    "ascii": {"type": "boolean", "description": "Write an ASCII .raw file instead of binary."}
                }),
                &[],
            ),
        ),
        tool(
            "get_simulation_status",
            "Simulation status",
            true,
            "Reports whether a simulation is running (for a design, a job id, or the whole session), its progress fraction and current x value, and the summary once finished.",
            obj(
                json!({"path": path_prop("schematic or netlist"), "job": {"type": "integer"}}),
                &[],
            ),
        ),
        tool(
            "cancel_simulation",
            "Cancel a simulation",
            false,
            "Stops a running simulation (by design path or job id).",
            obj(
                json!({"path": path_prop("schematic or netlist"), "job": {"type": "integer"}}),
                &[],
            ),
        ),
        tool(
            "get_log",
            "Get the simulation log",
            true,
            "Returns the .log text of a design's last simulation (LTspice layout: header, options, .step lines, warnings, elapsed time, .meas results, .four). A '.log' path is read directly.",
            obj(json!({"path": path_prop("design or .log file")}), &[]),
        ),
        tool(
            "get_raw_info",
            "Describe results",
            true,
            "Describes simulation results without sample data: analysis, complex or real, x-axis name, total points, precision, signal names and types, and for .step runs each step's parameters and point count. 'path' may be a .raw/.tsw file or a design whose results are used. Call this before read_waveforms.",
            obj(json!({"path": path_prop("results or design")}), &[]),
        ),
        tool(
            "read_waveforms",
            "Read waveform data",
            true,
            "Returns sample data for the named signals (the x axis is always included). Stepped runs come back as 'steps' (index, params, n_points, data per step), otherwise as 'data' {x, <signal>...}. Complex (AC) data is {real, imag} or, with complex_format='polar', {mag_db20, phase_deg}. 'max_points' decimates each step with per-bucket min/max so peaks survive. Reads larger than 'max_values' (points x series, default 10000, -1 = unlimited) fail with an error explaining how to narrow them.",
            {
                let mut p = signal_read_props();
                p["max_points"] = json!({"type": "integer", "minimum": 2, "description": "Decimate each step to at most this many points."});
                p["max_values"] = json!({"type": "integer", "description": "Size cap in values (default 10000, -1 for unlimited)."});
                p["complex_format"] = json!({"type": "string", "enum": ["cartesian", "polar"], "description": "Complex data shape (default cartesian)."});
                obj(p, &["signals"])
            },
        ),
        tool(
            "export_waveforms_sqlite",
            "Export waveforms to SQLite",
            false,
            "Writes signals to a SQLite file instead of returning them: table 'samples' (step, point, x column named after the x axis, one column per signal; complex signals as '<name>|real'/'<name>|imag' or '|mag_db20'/'|phase_deg'), plus 'signals', 'run', 'steps' and 'step_params'. Non-finite values become NULL. Overwrites 'db_path' unless no_overwrite=true. Returns row and signal counts.",
            {
                let mut p = signal_read_props();
                p["db_path"] = s("Absolute path of the SQLite file to write.");
                p["no_overwrite"] =
                    json!({"type": "boolean", "description": "Fail if db_path exists."});
                p["complex_format"] = json!({"type": "string", "enum": ["cartesian", "polar"]});
                obj(p, &["db_path"])
            },
        ),
        tool(
            "get_operating_point",
            "Get the operating point",
            true,
            "Returns DC operating-point values (node voltages, device currents) of a design's last run: the .op analysis itself, or the initial operating point before a .tran/.ac. One entry per .step.",
            obj(json!({"path": path_prop("results or design")}), &[]),
        ),
        tool(
            "get_signal_stats",
            "Signal statistics",
            true,
            "Summary statistics per signal and step over an optional x window: min/max (and where), peak-to-peak, average, RMS, initial and final value, 10-90% rise or fall time, overshoot (% of the step) and 2% settling time. AC data is analysed in dB.",
            obj(signal_read_props(), &["signals"]),
        ),
        tool(
            "evaluate_meas",
            "Evaluate .meas statements",
            true,
            "Evaluates .meas statements against existing results without re-simulating (e.g. 'tran vpk MAX V(out)', 'tran tr TRIG V(out) VAL=0.1 RISE=1 TARG V(out) VAL=0.9 RISE=1', 'ac f3db WHEN mag(V(out))=0.707'). Returns values per step and the LTspice-formatted log lines.",
            obj(
                json!({"path": path_prop("results or design"), "statements": {"type": "array", "items": {"type": "string"}, "description": ".meas statements; the leading '.meas' is optional."}}),
                &["statements"],
            ),
        ),
        tool(
            "plot_waveforms",
            "Plot waveforms",
            true,
            "Renders the named signals as a PNG line plot (image content) so you can look at waveform shape. AC data plots magnitude in dB on a log frequency axis by default ('complex_part' selects db, mag, phase, real or imag).",
            {
                let mut p = signal_read_props();
                p["width"] = json!({"type": "integer", "description": "Pixels (default 800)."});
                p["height"] = json!({"type": "integer", "description": "Pixels (default 480)."});
                p["title"] = s("Optional plot title.");
                p["complex_part"] =
                    json!({"type": "string", "enum": ["db", "mag", "phase", "real", "imag"]});
                p["log_x"] = json!({"type": "boolean", "description": "Logarithmic x axis."});
                obj(p, &["signals"])
            },
        ),
        tool(
            "search_symbols",
            "Search the symbol library",
            true,
            "Finds schematic symbols by name or description (built-in library, plus an LTspice library if configured). Returns names usable with place_symbol.",
            obj(
                json!({"query": s("Name fragment, e.g. 'res', 'opamp', 'nmos'."), "limit": {"type": "integer", "description": "Maximum results (default 20)."}}),
                &["query"],
            ),
        ),
        tool(
            "get_symbol",
            "Describe a symbol",
            true,
            "Returns a library symbol's prefix, description, default attributes and pins (name and position in symbol coordinates, in SPICE order), for wiring place_symbol results.",
            obj(
                json!({"name": s("Symbol name, e.g. 'res' or 'OpAmps\\\\opamp2'.")}),
                &["name"],
            ),
        ),
        tool(
            "import_kicad",
            "Import from KiCad",
            false,
            "Builds a simulation from a KiCad/Cathode hand-off bundle (tspice.kicad-handoff/1): writes dut.sub (the in-scope circuit as a subcircuit whose ports are the cut nets and whose simple R/C/L values are parameters named after their references), a testbench.cir that drives the ports (created once; never overwritten unless refresh_testbench), and testbench.tspice-link.json (the map back to KiCad refs and nets). Unmodeled parts get generic stand-ins (led, ldo, opamp, ferrite; connectors removed) or are left open, all listed in the result with the ports (net, role, drive, why), tunables, net-to-vector map (internal nets read as V(xdut:<net>)) and diagnostics from checking the testbench. Opens the testbench as the active design.",
            obj(
                json!({
                    "bundle_path": s("Absolute path of handoff.json."),
                    "out_dir": s("Folder for dut.sub/testbench.cir (default: the bundle's)."),
                    "standins": {"type": "boolean", "description": "Use generic stand-ins for unmodeled parts (default true)."},
                    "refresh_testbench": {"type": "boolean", "description": "Regenerate testbench.cir even if it exists (default false)."}
                }),
                &["bundle_path"],
            ),
        ),
        tool(
            "list_reference_docs",
            "List reference docs",
            true,
            "Lists TurboSpice's reference documents (directives, elements, models, expressions, options, file formats) with summaries. The same documents are exposed as resources (tspice-doc:///<name>). Consult them for syntax questions.",
            obj(json!({}), &[]),
        ),
        tool(
            "get_reference_doc",
            "Read a reference doc",
            true,
            "Returns the markdown text of a reference document listed by list_reference_docs.",
            obj(
                json!({"name": s("Document name from list_reference_docs.")}),
                &["name"],
            ),
        ),
    ]
}

pub(crate) fn err(e: impl std::fmt::Display) -> ToolResult {
    ToolResult::error(json!({"error": e.to_string()}).to_string())
}

pub(crate) fn str_arg<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str)
}

pub(crate) fn bool_arg(a: &Value, k: &str, default: bool) -> bool {
    a.get(k).and_then(Value::as_bool).unwrap_or(default)
}

fn steps_arg(a: &Value) -> Result<Option<Vec<usize>>, String> {
    match a.get("steps") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(v)) => v
            .iter()
            .map(|x| {
                x.as_u64().map(|n| n as usize).ok_or_else(|| {
                    "'steps' must be an array of non-negative step indices".to_string()
                })
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some),
        _ => Err("'steps' must be an array of non-negative step indices".into()),
    }
}

fn signals_arg(a: &Value) -> Vec<String> {
    match a.get("signals") {
        Some(Value::Array(v)) => v
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        Some(Value::String(s)) => vec![s.clone()],
        _ => Vec::new(),
    }
}

pub(crate) fn kind_name(k: FileKind) -> &'static str {
    match k {
        FileKind::Schematic => "schematic",
        FileKind::Netlist => "netlist",
        FileKind::Results => "results",
        FileKind::Symbol => "symbol",
    }
}

impl SessionBackend {
    fn doc(&mut self, a: &Value) -> Result<DocId, SessionError> {
        self.session.resolve(str_arg(a, "path"))
    }

    fn maybe_save(&mut self, id: DocId, a: &Value) -> Result<Option<PathBuf>, SessionError> {
        if bool_arg(a, "save", true) {
            Ok(Some(self.session.save(id, None)?))
        } else {
            Ok(None)
        }
    }

    fn check_json(&self, id: DocId) -> Value {
        match self.session.check(id) {
            Ok(d) => json!(d),
            Err(e) => json!([{"severity": "error", "code": "check", "message": e.to_string()}]),
        }
    }

    fn call(&mut self, name: &str, a: &Value, n: &dyn Notifier) -> Result<ToolResult, String> {
        let se = |e: SessionError| e.to_string();
        Ok(match name {
            "list_designs" => ToolResult::json(json!({"designs": self.session.documents()})),
            "open_design" => {
                let p = str_arg(a, "path").ok_or("missing 'path'")?;
                let (id, already) = self.session.open(p).map_err(se)?;
                let info = self.session.info(id).map_err(se)?;
                ToolResult::json(json!({
                    "id": id, "path": info.path, "type": kind_name(info.kind),
                    "status": "ok", "already_open": already,
                }))
            }
            "create_design" => {
                let p = str_arg(a, "path").ok_or("missing 'path'")?;
                if Path::new(p).exists() {
                    return Err(format!("{p} already exists; use open_design"));
                }
                let id = self
                    .session
                    .create(p, str_arg(a, "text").unwrap_or(""))
                    .map_err(se)?;
                let path = self.session.save(id, None).map_err(se)?;
                ToolResult::json(json!({"id": id, "path": path, "status": "ok"}))
            }
            "close_design" => {
                let id = self.doc(a).map_err(se)?;
                self.session.close(id).map_err(se)?;
                ToolResult::json(json!({"status": "ok", "closed": id}))
            }
            "get_active_design" => match self.session.active() {
                Some(id) => {
                    let i = self.session.info(id).map_err(se)?;
                    ToolResult::json(
                        json!({"id": id, "path": i.path, "type": kind_name(i.kind), "dirty": i.dirty}),
                    )
                }
                None => ToolResult::json(json!({"path": "", "type": ""})),
            },
            "get_design_content" => {
                let id = self.doc(a).map_err(se)?;
                let i = self.session.info(id).map_err(se)?;
                let text = self.session.text(id).map_err(se)?;
                ToolResult::json(json!({"path": i.path, "type": kind_name(i.kind), "text": text}))
            }
            "set_design_content" => {
                let text = str_arg(a, "text").ok_or("missing 'text'")?;
                let id = self.doc(a).map_err(se)?;
                let before = self.session.text(id).map_err(se)?;
                if before == text {
                    return Ok(ToolResult::json(json!({"status": "unchanged"})));
                }
                self.session.set_text(id, text).map_err(se)?;
                let saved = self.maybe_save(id, a).map_err(se)?;
                ToolResult::json(
                    json!({"status": "ok", "saved": saved, "diagnostics": self.check_json(id)}),
                )
            }
            "save_design" => {
                let id = self.doc(a).map_err(se)?;
                let p = self
                    .session
                    .save(id, str_arg(a, "save_as").map(Path::new))
                    .map_err(se)?;
                ToolResult::json(json!({"status": "ok", "path": p}))
            }
            "edit_schematic" => {
                let ops: Vec<Operation> =
                    serde_json::from_value(a.get("operations").cloned().unwrap_or(Value::Null))
                        .map_err(|e| format!("invalid 'operations': {e}"))?;
                let id = self.doc(a).map_err(se)?;
                let mut effects = Vec::new();
                let mut error = None;
                for (k, op) in ops.iter().enumerate() {
                    match self.session.apply(id, op) {
                        Ok(e) => effects.push(e),
                        Err(e) => {
                            error = Some(format!("operation {k} ({}) failed: {e}", op.describe()));
                            break;
                        }
                    }
                }
                let saved = if effects.is_empty() {
                    None
                } else {
                    self.maybe_save(id, a).map_err(se)?
                };
                let v = json!({
                    "applied": effects.len(),
                    "effects": effects,
                    "error": error,
                    "saved": saved,
                    "diagnostics": self.check_json(id),
                });
                if error.is_some() {
                    ToolResult {
                        is_error: true,
                        ..ToolResult::json(v)
                    }
                } else {
                    ToolResult::json(v)
                }
            }
            "list_schematic_items" => {
                let id = self.doc(a).map_err(se)?;
                ToolResult::json(json!({"items": self.session.items(id).map_err(se)?}))
            }
            "undo" | "redo" => {
                let id = self.doc(a).map_err(se)?;
                let msg = if name == "undo" {
                    self.session.undo(id)
                } else {
                    self.session.redo(id)
                }
                .map_err(se)?;
                let saved = self.maybe_save(id, a).map_err(se)?;
                ToolResult::json(json!({"status": "ok", "message": msg, "saved": saved}))
            }
            "get_operation_log" => ToolResult::json(json!({"log": self.session.op_log()})),
            "get_netlist" => {
                let id = self.doc(a).map_err(se)?;
                let (text, diags) = self.session.netlist(id).map_err(se)?;
                ToolResult::json(json!({"text": text, "diagnostics": diags}))
            }
            "get_diagnostics" => {
                let id = self.doc(a).map_err(se)?;
                let last = self
                    .session
                    .doc(id)
                    .ok()
                    .and_then(|d| d.last_run.as_ref())
                    .map(|r| r.diagnostics.clone());
                ToolResult::json(json!({"check": self.check_json(id), "last_run": last}))
            }
            "get_connectivity" => {
                let id = self.doc(a).map_err(se)?;
                ToolResult::json(json!({"nets": self.session.connectivity(id).map_err(se)?}))
            }
            "run_simulation" => {
                let id = self.doc(a).map_err(se)?;
                // Simulate what is on screen: save pending edits first, like LTspice.
                if self.session.info(id).map_err(se)?.dirty {
                    self.session.save(id, None).map_err(se)?;
                }
                let opts = RunOptions {
                    ascii: bool_arg(a, "ascii", false),
                    timeout_s: Some(a.get("timeout_s").and_then(Value::as_f64).unwrap_or(300.0)),
                    ..Default::default()
                };
                let job = self.session.start_run(id, &opts).map_err(se)?;
                if !bool_arg(a, "wait", true) {
                    return Ok(ToolResult::json(
                        json!({"result": true, "job": job, "status": "running"}),
                    ));
                }
                let token = a.get("_meta").and_then(|m| m.get("progressToken")).cloned();
                let mut last = -1.0;
                let info = self
                    .session
                    .wait_with(job, None, |j| {
                        if let Some(t) = &token
                            && j.progress - last >= 0.01
                        {
                            last = j.progress;
                            n.notify(
                                "notifications/progress",
                                json!({"progressToken": t, "progress": (j.progress * 100.0).round(), "total": 100, "message": format!("x = {:.6e}", j.x)}),
                            );
                        }
                    })
                    .map_err(se)?;
                let summary = info.summary.ok_or("job produced no summary")?;
                let ok = summary.ok();
                let v = json!({"result": ok, "job": job, "summary": summary});
                if ok {
                    ToolResult::json(v)
                } else {
                    ToolResult {
                        is_error: true,
                        ..ToolResult::json(v)
                    }
                }
            }
            "get_simulation_status" | "cancel_simulation" => {
                let job = match a.get("job").and_then(Value::as_u64) {
                    Some(j) => Some(j),
                    None if str_arg(a, "path").is_some() || name == "cancel_simulation" => {
                        let id = self.doc(a).map_err(se)?;
                        self.session.latest_job(id)
                    }
                    None => None,
                };
                if name == "cancel_simulation" {
                    let j = job.ok_or("no simulation to cancel")?;
                    self.session.cancel(j).map_err(se)?;
                    return Ok(ToolResult::json(json!({"status": "ok", "job": j})));
                }
                match job {
                    Some(j) => {
                        let info = self.session.job(j).map_err(se)?;
                        ToolResult::json(
                            json!({"result": info.state == JobState::Running, "job": info}),
                        )
                    }
                    None => {
                        let jobs = self.session.jobs();
                        let running = jobs.iter().any(|j| j.state == JobState::Running);
                        ToolResult::json(json!({"result": running, "jobs": jobs}))
                    }
                }
            }
            "get_log" => {
                if let Some(p) = str_arg(a, "path")
                    && p.to_ascii_lowercase().ends_with(".log")
                {
                    let text = tspice_session::pipeline::read_netlist_text(Path::new(p))
                        .map_err(|e| format!("{p}: {e}"))?;
                    return Ok(ToolResult::json(json!({"path": p, "text": text})));
                }
                let id = self.doc(a).map_err(se)?;
                ToolResult::json(json!({"text": self.session.log(id).map_err(se)?}))
            }
            "get_raw_info" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                ToolResult::json(serde_json::to_value(r.info()).unwrap_or_default())
            }
            "read_waveforms" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                let req = ReadRequest {
                    signals: signals_arg(a),
                    steps: steps_arg(a)?,
                    x_min: a.get("x_min").and_then(Value::as_f64),
                    x_max: a.get("x_max").and_then(Value::as_f64),
                    max_points: a
                        .get("max_points")
                        .and_then(Value::as_u64)
                        .map(|v| v as usize),
                    max_values: match a.get("max_values") {
                        None | Some(Value::Null) => None,
                        Some(v) => Some(v.as_i64().filter(|&n| n > 0 || n == -1).ok_or(
                            "'max_values' must be a positive integer, or -1 for unlimited",
                        )?),
                    },
                    complex_format: complex_format(a)?,
                };
                ToolResult::json(r.read(&req)?)
            }
            "export_waveforms_sqlite" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                let db = str_arg(a, "db_path")
                    .filter(|p| Path::new(p).is_absolute())
                    .ok_or("'db_path' is required and must be an absolute path")?;
                let req = ExportRequest {
                    signals: signals_arg(a),
                    db_path: PathBuf::from(db),
                    no_overwrite: bool_arg(a, "no_overwrite", false),
                    steps: steps_arg(a)?,
                    x_min: a.get("x_min").and_then(Value::as_f64),
                    x_max: a.get("x_max").and_then(Value::as_f64),
                    complex_format: complex_format(a)?,
                };
                ToolResult::json(r.export_sqlite(&req)?)
            }
            "get_operating_point" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                let op = r.op_point().ok_or(
                    "these results have no operating point (.op, or .tran/.ac without uic)",
                )?;
                ToolResult::json(json!({"steps": op}))
            }
            "get_signal_stats" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                let steps = steps_arg(a)?.unwrap_or_else(|| (0..r.main.runs.len()).collect());
                let (x0, x1) = (
                    a.get("x_min").and_then(Value::as_f64),
                    a.get("x_max").and_then(Value::as_f64),
                );
                let mut out = Vec::new();
                for sig in signals_arg(a) {
                    for &k in &steps {
                        out.push(r.stats(&sig, k, x0, x1)?);
                    }
                }
                if out.is_empty() {
                    return Err("'signals' must name at least one signal".into());
                }
                ToolResult::json(json!({"stats": out}))
            }
            "evaluate_meas" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                let stmts = match a.get("statements") {
                    Some(Value::Array(v)) => v
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect(),
                    Some(Value::String(s)) => vec![s.clone()],
                    _ => return Err("'statements' must be an array of .meas statements".into()),
                };
                ToolResult::json(serde_json::to_value(r.measure(&stmts)).unwrap_or_default())
            }
            "plot_waveforms" => {
                let id = self.doc(a).map_err(se)?;
                let r = self.session.results(id).map_err(se)?;
                let mut req: plot::PlotRequest = serde_json::from_value(json!({
                    "signals": signals_arg(a),
                    "steps": steps_arg(a)?,
                    "x_min": a.get("x_min"),
                    "x_max": a.get("x_max"),
                    "title": a.get("title"),
                    "log_x": a.get("log_x"),
                }))
                .map_err(|e| e.to_string())?;
                if let Some(w) = a.get("width").and_then(Value::as_u64) {
                    req.width = w as u32;
                }
                if let Some(h) = a.get("height").and_then(Value::as_u64) {
                    req.height = h as u32;
                }
                if let Some(c) = str_arg(a, "complex_part") {
                    req.complex_part =
                        serde_json::from_value(json!(c)).map_err(|e| e.to_string())?;
                }
                let png = plot::render_png(&r, &req)?;
                ToolResult {
                    content: vec![
                        Content::Image {
                            data: plot::base64(&png),
                            mime_type: "image/png".into(),
                        },
                        Content::Text(format!(
                            "{} plot of {} ({} bytes)",
                            r.main.analysis.plotname(),
                            req.signals.join(", "),
                            png.len()
                        )),
                    ],
                    structured: None,
                    is_error: false,
                }
            }
            "search_symbols" => {
                let q = str_arg(a, "query").ok_or("missing 'query'")?;
                let limit = a.get("limit").and_then(Value::as_u64).unwrap_or(20) as usize;
                let hits = self.session.search_symbols(q, limit);
                ToolResult::json(json!({"symbols": hits}))
            }
            "get_symbol" => {
                let nm = str_arg(a, "name").ok_or("missing 'name'")?;
                ToolResult::json(
                    serde_json::to_value(self.session.symbol_info(nm).map_err(se)?)
                        .unwrap_or_default(),
                )
            }
            "import_kicad" => {
                use tspice_session::kicad;
                let bundle = str_arg(a, "bundle_path").ok_or("missing 'bundle_path'")?;
                let opts = kicad::ImportOptions {
                    out_dir: str_arg(a, "out_dir")
                        .filter(|d| !d.trim().is_empty())
                        .map(PathBuf::from),
                    standins: bool_arg(a, "standins", true),
                    refresh_testbench: bool_arg(a, "refresh_testbench", false),
                };
                let r = kicad::import(Path::new(bundle), &opts, &self.session.config)
                    .map_err(|e| e.to_string())?;
                let (id, already) = self.session.open(&r.testbench).map_err(se)?;
                if already && r.testbench_written {
                    // Show the regenerated testbench (pending edits are kept).
                    if !self.session.info(id).map_err(se)?.dirty
                        && let Ok(text) = std::fs::read_to_string(&r.testbench)
                        && self.session.text(id).map_err(se)? != text
                    {
                        self.session.set_text(id, &text).map_err(se)?;
                        self.session.save(id, None).map_err(se)?;
                    }
                }
                self.session.set_active(id).map_err(se)?;
                let mut v = serde_json::to_value(&r).unwrap_or_default();
                v["design_id"] = json!(id);
                ToolResult::json(v)
            }
            "list_reference_docs" => ToolResult::json(json!({
                "docs": REFERENCE_DOCS.iter().map(|d| json!({"docname": d.name, "summary": d.summary, "uri": format!("{DOC_SCHEME}{}", d.name)})).collect::<Vec<_>>()
            })),
            "get_reference_doc" => {
                let nm = str_arg(a, "name").ok_or("missing 'name'")?;
                let nm = nm.strip_prefix(DOC_SCHEME).unwrap_or(nm);
                let d = REFERENCE_DOCS
                    .iter()
                    .find(|d| d.name.eq_ignore_ascii_case(nm))
                    .ok_or_else(|| {
                        format!("no reference doc named {nm}; see list_reference_docs")
                    })?;
                ToolResult::json(json!({"docname": d.name, "text": d.text}))
            }
            _ => return Err(format!("unknown tool {name}")),
        })
    }
}

fn complex_format(a: &Value) -> Result<tspice_session::results::ComplexFormat, String> {
    match str_arg(a, "complex_format") {
        None => Ok(Default::default()),
        Some(f) => serde_json::from_value(json!(f.to_ascii_lowercase()))
            .map_err(|_| "'complex_format' must be 'polar' or 'cartesian'".to_string()),
    }
}

pub(crate) const INSTRUCTIONS: &str = "TurboSpice: an LTspice-compatible circuit simulator. Typical flow: open_design (or create_design) -> \
edit_schematic / set_design_content -> run_simulation -> get_raw_info -> read_waveforms / get_signal_stats / \
evaluate_meas / plot_waveforms. Paths are absolute; tools default to the active design. Edits are undoable. \
Consult list_reference_docs for directive, element and model syntax. KiCad designs come in through \
import_kicad (a hand-off bundle -> dut.sub + testbench.cir).";

impl Backend for SessionBackend {
    fn server_name(&self) -> &str {
        "tspice"
    }

    fn instructions(&self) -> Option<String> {
        Some(INSTRUCTIONS.into())
    }

    fn tools(&self) -> Vec<ToolDef> {
        tool_defs()
    }

    fn call_tool(&mut self, name: &str, args: Value, notifier: &dyn Notifier) -> ToolResult {
        let args = if args.is_null() { json!({}) } else { args };
        match self.call(name, &args, notifier) {
            Ok(r) => r,
            Err(e) => err(e),
        }
    }

    fn resources(&self) -> Vec<ResourceDef> {
        REFERENCE_DOCS
            .iter()
            .map(|d| ResourceDef {
                uri: format!("{DOC_SCHEME}{}", d.name),
                name: d.name.into(),
                description: Some(d.summary.into()),
                mime_type: Some("text/markdown".into()),
            })
            .collect()
    }

    fn read_resource(&mut self, uri: &str) -> Option<(String, String)> {
        let name = uri.strip_prefix(DOC_SCHEME)?;
        REFERENCE_DOCS
            .iter()
            .find(|d| d.name == name)
            .map(|d| ("text/markdown".to_string(), d.text.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Quiet;
    impl Notifier for Quiet {
        fn notify(&self, _: &str, _: Value) {}
    }

    #[test]
    fn tool_list_is_well_formed() {
        let tools = tool_defs();
        let mut names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n, "duplicate tool names");
        assert!(n >= 25);
        for t in &tools {
            assert_eq!(t.input_schema["type"], "object", "{}", t.name);
        }
        let edit = tools.iter().find(|t| t.name == "edit_schematic").unwrap();
        assert!(edit.input_schema["$defs"]["Operation"].is_object());
    }

    #[test]
    fn errors_are_tool_errors() {
        let mut b =
            SessionBackend::new(Session::new(tspice_session::SessionConfig::builtin_only()));
        let r = b.call_tool("get_design_content", json!({}), &Quiet);
        assert!(r.is_error);
        let r = b.call_tool("open_design", json!({"path": "/no/such/file.asc"}), &Quiet);
        assert!(r.is_error);
        let r = b.call_tool("list_reference_docs", json!({}), &Quiet);
        assert!(!r.is_error);
        let r = b.call_tool("get_reference_doc", json!({"name": "dot-commands"}), &Quiet);
        assert!(r.structured.unwrap()["text"].as_str().unwrap().len() > 1000);
        assert!(b.read_resource("tspice-doc:///elements").is_some());
    }
}
