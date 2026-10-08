//! `tspice mcp` finds a running app through its discovery file and works on
//! the app's documents; `--headless` (or a stale file) keeps it private.
//!
//! The "app" here is the live backend over a stand-in frontend
//! (`tspice_mcp::live::testing`), served exactly as the desktop app serves
//! it: a Unix socket with a token, advertised in `app.json`.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tspice_mcp::discovery::{self, AppInfo};
use tspice_mcp::live::LiveBackend;
use tspice_mcp::live::testing::SessionFrontend;
use tspice_mcp::rpc::{self, ServeOptions};

struct Mcp {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    id: u64,
}

impl Mcp {
    fn start(discovery_dir: &Path, extra: &[&str]) -> Mcp {
        let mut child = Command::new(env!("CARGO_BIN_EXE_tspice"))
            .args(["--no-ltspice-lib", "mcp"])
            .args(extra)
            .env(discovery::DIR_ENV, discovery_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut m = Mcp {
            child,
            stdin,
            stdout,
            id: 0,
        };
        let init = m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        assert_eq!(init["result"]["serverInfo"]["name"], "tspice", "{init}");
        m
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let id = self.id;
        writeln!(
            self.stdin,
            "{}",
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
        )
        .unwrap();
        self.stdin.flush().unwrap();
        loop {
            let mut line = String::new();
            assert!(self.stdout.read_line(&mut line).unwrap() > 0, "EOF");
            let v: Value = serde_json::from_str(&line).unwrap();
            if v["id"] == json!(id) {
                return v;
            }
        }
    }

    fn tool(&mut self, name: &str, args: Value) -> Value {
        let r = self.request("tools/call", json!({"name": name, "arguments": args}));
        assert_eq!(r["result"]["isError"], false, "{name}: {r}");
        r["result"]["structuredContent"].clone()
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tsa-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::canonicalize(&d).unwrap()
}

/// Serve a stand-in app in this process and advertise it in `dir`.
fn start_app(dir: &Path) -> Arc<SessionFrontend> {
    let fe = Arc::new(SessionFrontend::default());
    let backend = Arc::new(Mutex::new(LiveBackend::new(fe.clone())));
    let sock = dir.join("app.sock");
    let listener = rpc::bind_unix(&sock).unwrap();
    let token = discovery::new_token();
    let opts = ServeOptions {
        token: Some(token.clone()),
        on_connection: None,
    };
    std::thread::spawn(move || rpc::serve_unix_with(listener, backend, opts));
    discovery::write(
        dir,
        &AppInfo {
            pid: std::process::id(),
            socket: Some(sock),
            port: None,
            token,
            version: "test".into(),
        },
    )
    .unwrap();
    fe
}

#[test]
fn mcp_attaches_to_the_running_app() {
    let dir = tmp("live");
    let fe = start_app(&dir);
    let mut m = Mcp::start(&dir, &[]);
    let tools = m.request("tools/list", json!({}));
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 31);
    let p = dir.join("amp.asc");
    m.tool("create_design", json!({"path": p}));
    let e = m.tool(
        "edit_schematic",
        json!({"operations": [{"op": "place_symbol", "symbol": "res", "at": {"x": 64, "y": 64}}]}),
    );
    assert_eq!(e["effects"][0]["inst_name"], "R1");
    // The edit happened in the app, as a labelled undo entry.
    assert_eq!(fe.undo_labels(&p), vec!["Agent: place R1".to_string()]);
    let reqs = fe.requests.lock().unwrap().clone();
    assert!(reqs.iter().any(|r| r == "apply"), "{reqs:?}");
    drop(m);

    // --headless: a private session that doesn't see the app's documents.
    let mut h = Mcp::start(&dir, &["--headless"]);
    let d = h.tool("list_designs", json!({}));
    assert!(d["designs"].as_array().unwrap().is_empty(), "{d}");
    drop(h);

    // --attach with the socket: the token comes from the discovery file.
    let mut a = Mcp::start(&dir, &["--attach", dir.join("app.sock").to_str().unwrap()]);
    let d = a.tool("list_designs", json!({}));
    assert_eq!(d["designs"].as_array().unwrap().len(), 1, "{d}");
    drop(a);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stale_discovery_falls_back_to_headless() {
    let dir = tmp("stale");
    // Advertised, but nothing listens on the socket.
    discovery::write(
        &dir,
        &AppInfo {
            pid: std::process::id(),
            socket: Some(dir.join("gone.sock")),
            port: None,
            token: "x".into(),
            version: "test".into(),
        },
    )
    .unwrap();
    let mut m = Mcp::start(&dir, &[]);
    let d = m.tool("list_designs", json!({}));
    assert!(d["designs"].as_array().unwrap().is_empty());
    drop(m);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wrong_token_is_refused() {
    let dir = tmp("tok");
    start_app(&dir);
    let out = Command::new(env!("CARGO_BIN_EXE_tspice"))
        .args(["mcp", "--attach"])
        .arg(dir.join("app.sock"))
        .args(["--token", "nope"])
        .env(discovery::DIR_ENV, &dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("invalid token"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
