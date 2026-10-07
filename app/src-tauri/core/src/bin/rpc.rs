//! `tspice-app-rpc`: the app's engine calls over stdin/stdout, for the Vite
//! dev server (browser mode and Playwright). DEV ONLY.
//!
//! Protocol: one JSON object per line in, `{"id", "cmd", "args"}`; one JSON
//! object per line out, `{"id", "ok": <result>}` or `{"id", "err": "<msg>"}`.

use std::io::{BufRead, Write};

use serde_json::{Value, json};

fn main() {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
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
        let mut out = stdout.lock();
        if writeln!(out, "{reply}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}
