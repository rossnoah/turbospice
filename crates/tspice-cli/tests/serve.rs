//! `tspice serve --socket`: JSON-RPC over a Unix socket, with session events.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

#[test]
fn serve_socket_session() {
    let dir = std::env::temp_dir().join(format!("tspice-serve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sock = dir.join("s.sock");
    let mut child = Command::new(env!("CARGO_BIN_EXE_tspice"))
        .args([
            "--no-ltspice-lib",
            "serve",
            "--socket",
            sock.to_str().unwrap(),
        ])
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let t0 = Instant::now();
    let stream = loop {
        if let Ok(s) = UnixStream::connect(&sock) {
            break s;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(20),
            "server did not start"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut w = stream.try_clone().unwrap();
    let mut r = BufReader::new(stream);
    let mut events: Vec<Value> = Vec::new();
    let mut call = |method: &str, params: Value, id: u64, events: &mut Vec<Value>| -> Value {
        writeln!(
            w,
            "{}",
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
        )
        .unwrap();
        loop {
            let mut line = String::new();
            assert!(r.read_line(&mut line).unwrap() > 0);
            let v: Value = serde_json::from_str(&line).unwrap();
            if v["id"] == json!(id) {
                return v;
            }
            events.push(v);
        }
    };
    let cir: PathBuf = dir.join("rc.cir");
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/circuits/sim/rc_tran.cir"),
        &cir,
    )
    .unwrap();
    assert_eq!(
        call("session.subscribe", json!({}), 1, &mut events)["result"]["subscribed"],
        true
    );
    let o = call("open_design", json!({"path": cir}), 2, &mut events);
    assert_eq!(o["result"]["type"], "netlist", "{o}");
    let j = call("run_simulation", json!({"wait": false}), 3, &mut events);
    let job = j["result"]["job"].as_u64().unwrap();
    // poll until finished
    let mut id = 10;
    loop {
        id += 1;
        let st = call(
            "get_simulation_status",
            json!({"job": job}),
            id,
            &mut events,
        );
        if st["result"]["job"]["state"] == "finished" {
            assert_eq!(st["result"]["job"]["summary"]["status"], "ok");
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(60));
        std::thread::sleep(Duration::from_millis(20));
    }
    let info = call("get_raw_info", json!({}), 100, &mut events);
    assert_eq!(info["result"]["analysis"], "Transient Analysis");
    let err = call("get_symbol", json!({"name": "no_such"}), 101, &mut events);
    assert_eq!(err["error"]["code"], -32000);
    // events were pushed to this subscriber
    let kinds: Vec<String> = events
        .iter()
        .filter(|e| e["method"] == "event")
        .map(|e| e["params"]["event"].as_str().unwrap_or("").to_string())
        .collect();
    assert!(kinds.iter().any(|k| k == "document_opened"), "{kinds:?}");
    assert!(kinds.iter().any(|k| k == "job_started"), "{kinds:?}");
    assert!(kinds.iter().any(|k| k == "job_finished"), "{kinds:?}");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}
