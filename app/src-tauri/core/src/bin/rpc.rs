//! `tspice-app-rpc`: the app's engine calls over stdin/stdout, for the Vite
//! dev server (browser mode and Playwright). DEV ONLY.
//!
//! Protocol: one JSON object per line in, `{"id", "cmd", "args"}`; one JSON
//! object per line out, `{"id", "ok": <result>}` or `{"id", "err": "<msg>"}`.
//! Requests run concurrently (a simulation doesn't block progress polls or
//! Stop), so replies may come out of order.

use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

fn main() {
    let stdin = std::io::stdin();
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let mut workers = Vec::new();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let out = out.clone();
        workers.retain(|h: &std::thread::JoinHandle<()>| !h.is_finished());
        workers.push(std::thread::spawn(move || {
            let reply = match serde_json::from_str::<Value>(&line) {
                Ok(req) => {
                    let id = req.get("id").cloned().unwrap_or(Value::Null);
                    let cmd = req.get("cmd").and_then(Value::as_str).unwrap_or("");
                    let args = req.get("args").cloned().unwrap_or(Value::Null);
                    match tspice_app_core::call(cmd, args) {
                        Ok(v) => json!({ "id": id, "ok": v }),
                        Err(e) => json!({ "id": id, "err": e }),
                    }
                }
                Err(e) => json!({ "id": null, "err": format!("bad request: {e}") }),
            };
            let o = out.lock().unwrap_or_else(|e| e.into_inner());
            let mut o = o.lock();
            let _ = writeln!(o, "{reply}").and_then(|_| o.flush());
        }));
    }
    // Input closed: finish the outstanding requests before exiting.
    for h in workers {
        let _ = h.join();
    }
}
