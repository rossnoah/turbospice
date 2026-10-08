//! Drives `tspice mcp` with a scripted JSON-RPC session over stdio:
//! initialize → tools/list → open → run (with progress) → read waveforms →
//! stats / meas / plot / export, plus building a schematic with structured
//! edits and undo.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

struct Mcp {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
    notifications: Vec<Value>,
}

impl Mcp {
    fn start() -> Mcp {
        let mut child = Command::new(env!("CARGO_BIN_EXE_tspice"))
            // A private session even if a TurboSpice app is running.
            .args(["--no-ltspice-lib", "mcp", "--headless"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn tspice mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Mcp {
            child,
            stdin,
            stdout,
            next_id: 1,
            notifications: Vec::new(),
        }
    }

    fn send(&mut self, v: &Value) {
        writeln!(self.stdin, "{v}").unwrap();
        self.stdin.flush().unwrap();
    }

    /// Send a request and return its response; notifications are collected.
    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let mut line = String::new();
            let n = self.stdout.read_line(&mut line).unwrap();
            assert!(n > 0, "server closed stdout");
            let v: Value = serde_json::from_str(&line).unwrap();
            if v.get("id") == Some(&json!(id)) {
                return v;
            }
            assert!(v.get("method").is_some(), "unexpected message {v}");
            self.notifications.push(v);
        }
    }

    /// Call a tool; returns (structured result, isError, full result).
    fn tool(&mut self, name: &str, args: Value) -> (Value, bool, Value) {
        let r = self.request("tools/call", json!({"name": name, "arguments": args}));
        let result = r
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("{name}: {r}"));
        let is_error = result["isError"].as_bool().unwrap_or(false);
        let structured = result
            .get("structuredContent")
            .cloned()
            .or_else(|| {
                result["content"][0]["text"]
                    .as_str()
                    .and_then(|t| serde_json::from_str(t).ok())
            })
            .unwrap_or(Value::Null);
        (structured, is_error, result)
    }

    fn ok(&mut self, name: &str, args: Value) -> Value {
        let (v, err, full) = self.tool(name, args);
        assert!(!err, "{name} failed: {full}");
        v
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tspice-mcp-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn b64decode(s: &str) -> Vec<u8> {
    let val = |c: u8| -> u32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    };
    let mut out = Vec::new();
    for ch in s.as_bytes().chunks(4) {
        let n = ch.iter().fold(0u32, |a, &c| (a << 6) | val(c));
        let pad = ch.iter().filter(|&&c| c == b'=').count();
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    out
}

#[test]
fn scripted_session() {
    let dir = tmp("session");
    let cir = dir.join("tran_all.cir");
    std::fs::copy(repo().join("conformance/circuits/meas/tran_all.cir"), &cir).unwrap();
    let c = cir.to_str().unwrap();
    let mut m = Mcp::start();

    // initialize
    let init = m.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "tspice");
    assert!(
        init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("run_simulation")
    );
    m.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

    // tools/list covers LTspice's surface and our extras
    let tools = m.request("tools/list", json!({}));
    let names: Vec<String> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    for t in [
        "list_designs",
        "open_design",
        "get_active_design",
        "get_design_content",
        "set_design_content",
        "get_netlist",
        "run_simulation",
        "get_simulation_status",
        "get_log",
        "get_raw_info",
        "read_waveforms",
        "export_waveforms_sqlite",
        "list_reference_docs",
        "get_reference_doc",
        "edit_schematic",
        "get_connectivity",
        "get_operating_point",
        "get_signal_stats",
        "evaluate_meas",
        "plot_waveforms",
        "undo",
        "redo",
        "import_kicad",
    ] {
        assert!(names.iter().any(|n| n == t), "missing tool {t}");
    }

    // open + run
    let o = m.ok("open_design", json!({"path": c}));
    assert_eq!(o["type"], "netlist");
    assert_eq!(o["already_open"], false);
    assert_eq!(
        m.ok("open_design", json!({"path": c}))["already_open"],
        true
    );
    let active = m.ok("get_active_design", json!({}));
    assert!(active["path"].as_str().unwrap().ends_with("tran_all.cir"));
    let run = m.ok("run_simulation", json!({}));
    assert_eq!(run["result"], true);
    let s = &run["summary"];
    assert_eq!(s["analysis"], "Transient Analysis");
    assert!(s["points"].as_u64().unwrap() > 100);
    let vmax = s["measurements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "vmax")
        .unwrap();
    assert!((vmax["value"].as_f64().unwrap() - 0.9933).abs() < 1e-3);
    assert!(dir.join("tran_all.raw").exists());
    let st = m.ok("get_simulation_status", json!({"path": c}));
    assert_eq!(st["result"], false);

    // results
    let info = m.ok("get_raw_info", json!({}));
    assert_eq!(info["x_name"], "time");
    assert!(
        info["signals"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "V(out)")
    );
    let w = m.ok(
        "read_waveforms",
        json!({"signals": ["V(out)", "V(in)", "V(bogus)"], "max_points": 200}),
    );
    let n = w["n_points_returned"].as_u64().unwrap();
    assert!(n <= 200 && n > 20);
    assert_eq!(w["data"]["V(out)"].as_array().unwrap().len() as u64, n);
    assert_eq!(w["data"]["x"].as_array().unwrap().len() as u64, n);
    assert_eq!(w["unknown_signals"][0], "V(bogus)");
    let (e, is_err, _) = m.tool(
        "read_waveforms",
        json!({"signals": ["V(out)"], "max_values": 10}),
    );
    assert!(is_err);
    assert!(e["error"].as_str().unwrap().contains("max_values"));
    let win = m.ok(
        "read_waveforms",
        json!({"signals": ["V(out)"], "x_min": 1e-3, "x_max": 2e-3}),
    );
    let xs = win["data"]["x"].as_array().unwrap();
    assert!(
        xs.iter()
            .all(|x| (1e-3..=2e-3).contains(&x.as_f64().unwrap()))
    );

    let stats = m.ok("get_signal_stats", json!({"signals": ["V(out)"]}));
    assert!((stats["stats"][0]["max"].as_f64().unwrap() - 0.9933).abs() < 1e-3);
    let meas = m.ok(
        "evaluate_meas",
        json!({"statements": ["tran vpk MAX V(out)", ".meas tran t50 WHEN V(out)=0.5 RISE=1"]}),
    );
    assert_eq!(meas["measurements"].as_array().unwrap().len(), 2);
    assert!(meas["log"].as_str().unwrap().contains("vpk: MAX(V(out))="));
    let op = m.ok("get_operating_point", json!({}));
    assert!(op["steps"][0]["values"].as_array().unwrap().len() > 2);
    let log = m.ok("get_log", json!({}));
    assert!(log["text"].as_str().unwrap().contains("vmax: MAX(V(out))="));
    let db = dir.join("w.sqlite");
    let ex = m.ok(
        "export_waveforms_sqlite",
        json!({"signals": ["V(out)"], "db_path": db.to_str().unwrap()}),
    );
    assert_eq!(ex["n_signals_exported"], 1);
    assert!(db.exists());
    let (_, is_err, _) = m.tool(
        "export_waveforms_sqlite",
        json!({"signals": ["V(out)"], "db_path": db.to_str().unwrap(), "no_overwrite": true}),
    );
    assert!(is_err);

    // plot
    let (_, is_err, full) = m.tool(
        "plot_waveforms",
        json!({"signals": ["V(out)", "V(in)"], "title": "tran"}),
    );
    assert!(!is_err);
    let img = &full["content"][0];
    assert_eq!(img["type"], "image");
    assert_eq!(img["mimeType"], "image/png");
    let png = b64decode(img["data"].as_str().unwrap());
    assert_eq!(&png[1..4], b"PNG");

    // netlist editing through set_design_content, connectivity
    let content = m.ok("get_design_content", json!({}));
    let text = content["text"]
        .as_str()
        .unwrap()
        .replace("C1 out 0 100n", "C1 out 0 200n");
    assert!(text.contains("200n"));
    let set = m.ok("set_design_content", json!({"text": text}));
    assert_eq!(set["status"], "ok");
    let nets = m.ok("get_connectivity", json!({}));
    assert!(
        nets["nets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["name"] == "out")
    );

    // a slower run with a progress token: progress notifications arrive
    let slow = dir.join("slow.cir");
    std::fs::write(
        &slow,
        "* slow\nV1 in 0 SINE(0 1 1k)\nR1 in out 1k\nC1 out 0 1u\n.tran 0 0.5 0 1u\n.end\n",
    )
    .unwrap();
    m.ok("open_design", json!({"path": slow.to_str().unwrap()}));
    m.notifications.clear();
    let r = m.request(
        "tools/call",
        json!({"name": "run_simulation", "arguments": {}, "_meta": {"progressToken": "tok-1"}}),
    );
    assert_eq!(r["result"]["isError"], false, "{r}");
    let progress: Vec<&Value> = m
        .notifications
        .iter()
        .filter(|n| n["method"] == "notifications/progress")
        .collect();
    assert!(!progress.is_empty(), "no progress notifications");
    assert!(
        progress
            .iter()
            .all(|p| p["params"]["progressToken"] == "tok-1")
    );

    // background job + status + cancel
    let j = m.ok("run_simulation", json!({"wait": false}));
    let job = j["job"].as_u64().unwrap();
    let st = m.ok("get_simulation_status", json!({"job": job}));
    assert!(st["job"]["id"] == job);
    m.ok("cancel_simulation", json!({"job": job}));

    // build a schematic with structured edits, run it, undo
    let asc = dir.join("rc.asc");
    m.ok("create_design", json!({"path": asc.to_str().unwrap()}));
    let edit = m.ok(
        "edit_schematic",
        json!({"operations": [
            {"op": "place_symbol", "symbol": "voltage", "at": {"x": 0, "y": 0}, "attrs": {"Value": "PULSE(0 1 0 1u 1u 1m 2m)"}},
            {"op": "place_symbol", "symbol": "res", "at": {"x": 96, "y": -16}, "orientation": "R90", "attrs": {"Value": "1k"}},
            {"op": "place_symbol", "symbol": "cap", "at": {"x": 160, "y": 0}, "attrs": {"Value": "100n"}},
            {"op": "add_wire", "a": {"x": 0, "y": 16}, "b": {"x": 0, "y": 0}},
            {"op": "add_wire", "a": {"x": 80, "y": 0}, "b": {"x": 176, "y": 0}},
            {"op": "add_flag", "at": {"x": 0, "y": 96}, "name": "0"},
            {"op": "add_flag", "at": {"x": 176, "y": 64}, "name": "0"},
            {"op": "add_flag", "at": {"x": 176, "y": 0}, "name": "out"},
            {"op": "add_text", "at": {"x": 0, "y": 160}, "text": ".tran 3m"}
        ]}),
    );
    assert_eq!(edit["applied"], 9);
    assert_eq!(edit["effects"][1]["inst_name"], "R1");
    let errors = edit["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == "error")
        .count();
    assert_eq!(errors, 0, "{edit}");
    let nl = m.ok("get_netlist", json!({}));
    assert!(
        nl["text"].as_str().unwrap().contains("C1 out 0 100n"),
        "{nl}"
    );
    let run = m.ok("run_simulation", json!({}));
    assert_eq!(run["result"], true);
    let st = m.ok("get_signal_stats", json!({"signals": ["out"]}));
    assert!(st["stats"][0]["max"].as_f64().unwrap() > 0.99);
    let conn = m.ok("get_connectivity", json!({}));
    let out = conn["nets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["name"] == "out")
        .unwrap()
        .clone();
    assert_eq!(out["pins"].as_array().unwrap().len(), 2);
    let ed = m.ok(
        "edit_schematic",
        json!({"operations": [{"op": "set_attribute", "target": {"kind": "instance", "name": "R1"}, "key": "Value", "value": "10k"}]}),
    );
    assert_eq!(ed["applied"], 1);
    assert!(
        m.ok("get_netlist", json!({}))["text"]
            .as_str()
            .unwrap()
            .contains("10k")
    );
    m.ok("undo", json!({}));
    assert!(
        !m.ok("get_netlist", json!({}))["text"]
            .as_str()
            .unwrap()
            .contains("10k")
    );
    m.ok("redo", json!({}));
    assert!(
        std::fs::read_to_string(&asc)
            .unwrap()
            .contains("SYMATTR Value 10k")
    );
    let (bad, is_err, _) = m.tool(
        "edit_schematic",
        json!({"operations": [{"op": "delete", "target": {"kind": "instance", "name": "R99"}}]}),
    );
    assert!(is_err);
    assert_eq!(bad["applied"], 0);
    let items = m.ok("list_schematic_items", json!({}));
    assert!(items["items"].as_array().unwrap().len() >= 9);
    let log = m.ok("get_operation_log", json!({}));
    assert!(log["log"].as_array().unwrap().len() >= 12);
    let designs = m.ok("list_designs", json!({}));
    assert_eq!(designs["designs"].as_array().unwrap().len(), 3);

    // library + docs + resources
    let syms = m.ok("search_symbols", json!({"query": "nmos"}));
    assert!(!syms["symbols"].as_array().unwrap().is_empty());
    let sym = m.ok("get_symbol", json!({"name": "res"}));
    assert_eq!(sym["prefix"], "R");
    let docs = m.ok("list_reference_docs", json!({}));
    assert!(docs["docs"].as_array().unwrap().len() >= 5);
    let res = m.request("resources/list", json!({}));
    let uri = res["result"]["resources"][0]["uri"]
        .as_str()
        .unwrap()
        .to_string();
    let read = m.request("resources/read", json!({"uri": uri}));
    assert!(
        read["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .len()
            > 100
    );

    // unknown tool is a protocol error
    let r = m.request("tools/call", json!({"name": "nope", "arguments": {}}));
    assert!(r.get("error").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn import_kicad_then_simulate() {
    let dir = tmp("kicad");
    let src = repo().join("crates/tspice-session/tests/data/kicad/ldo");
    for f in ["block.json", "kicad.cir"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    let mut m = Mcp::start();
    m.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}),
    );
    m.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    let bundle = dir.join("block.json");
    let r = m.ok(
        "import_kicad",
        json!({"bundle_path": bundle.to_str().unwrap(), "out_dir": dir.join("sim").to_str().unwrap()}),
    );
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["format"], "tspice.kicad-import/1");
    assert_eq!(r["testbench_written"], true);
    let roles: Vec<(String, String)> = r["ports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["net"].as_str().unwrap().to_string(),
                p["role"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(
        roles.contains(&("/VIN".into(), "supply".into())),
        "{roles:?}"
    );
    assert!(
        roles.contains(&("+3V3".into(), "output".into())),
        "{roles:?}"
    );
    assert_eq!(r["standins"][1]["standin"], "ldo");
    assert_eq!(r["tunables"][1]["param"], "R3");
    // the testbench is now the active design
    let active = m.ok("get_active_design", json!({}));
    assert!(active["path"].as_str().unwrap().ends_with("testbench.cir"));
    let run = m.ok("run_simulation", json!({}));
    assert_eq!(run["result"], true, "{run}");
    let stats = m.ok(
        "get_signal_stats",
        json!({"signals": ["V(+3v3)", "V(xdut:/led_a)"]}),
    );
    let v = stats["stats"][0]["max"].as_f64().unwrap();
    assert!((v - 3.3).abs() < 1e-3, "{stats}");
    // a missing bundle is a tool error
    let (e, is_err, _) = m.tool(
        "import_kicad",
        json!({"bundle_path": "/no/such/handoff.json"}),
    );
    assert!(is_err);
    assert!(e["error"].as_str().unwrap().contains("handoff.json"));
    let _ = std::fs::remove_dir_all(&dir);
}
