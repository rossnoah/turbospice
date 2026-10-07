//! JSON-RPC daemon (`tspice serve`): the session's operations over a local
//! socket, for the app and for agents that attach to a running session.
//!
//! Newline-delimited JSON-RPC 2.0. Methods:
//! - every MCP tool by name (`open_design`, `edit_schematic`, `run_simulation`,
//!   ...), with the tool arguments as `params`; the result is the tool's
//!   structured JSON (or `{content: [...]}` for image results). Tool errors
//!   are JSON-RPC errors with code `-32000`.
//! - `rpc.discover`: the tool list with input schemas.
//! - `session.subscribe`: from now on, session events (document changes, job
//!   progress, job completion) arrive as `{"method": "event", "params": ...}`
//!   notifications on this connection.
//! - MCP methods (`initialize`, `tools/list`, `tools/call`, `resources/*`), so
//!   an MCP client can attach to the same socket.

use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::backend::SessionBackend;
use crate::{Backend, Content, Notifier, handle_message};

/// A session backend shared by all connections.
pub type Shared = Arc<Mutex<SessionBackend>>;

struct ConnNotifier<W: Write> {
    out: Arc<Mutex<W>>,
}

impl<W: Write> Notifier for ConnNotifier<W> {
    fn notify(&self, method: &str, params: Value) {
        let msg = json!({"jsonrpc": "2.0", "method": method, "params": params});
        let mut o = self.out.lock().unwrap();
        let _ = writeln!(o, "{msg}");
        let _ = o.flush();
    }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Handle one request. Returns the response (None for notifications).
pub fn handle_rpc(backend: &Shared, msg: &Value, notifier: &dyn Notifier) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    if method.starts_with("tools/")
        || method.starts_with("resources/")
        || method.starts_with("prompts/")
        || method.starts_with("notifications/")
        || method == "initialize"
        || method == "ping"
    {
        let mut b = backend.lock().unwrap();
        return handle_message(&mut *b, msg, notifier);
    }
    let id = id?;
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    if method == "rpc.discover" {
        let b = backend.lock().unwrap();
        return Some(json!({"jsonrpc": "2.0", "id": id, "result": {"methods": b.tools()}}));
    }
    let mut b = backend.lock().unwrap();
    if !b.tools().iter().any(|t| t.name == method) {
        return Some(error(id, -32601, &format!("method not found: {method}")));
    }
    let r = b.call_tool(method, params, notifier);
    let text = r
        .content
        .iter()
        .find_map(|c| match c {
            Content::Text(t) => Some(t.clone()),
            _ => None,
        })
        .unwrap_or_default();
    if r.is_error {
        let data = r
            .structured
            .clone()
            .or_else(|| serde_json::from_str::<Value>(&text).ok());
        let message = data
            .as_ref()
            .and_then(|d| d.get("error").and_then(Value::as_str).map(str::to_string))
            .unwrap_or(text);
        let mut e = error(id, -32000, &message);
        if let Some(d) = data {
            e["error"]["data"] = d;
        }
        return Some(e);
    }
    let result = match r.structured {
        Some(s) => s,
        None => json!({"content": r.content.iter().map(|c| match c {
            Content::Text(t) => json!({"type": "text", "text": t}),
            Content::Image { data, mime_type } => json!({"type": "image", "data": data, "mimeType": mime_type}),
        }).collect::<Vec<_>>()}),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// Serve one connection until EOF.
pub fn serve_connection<R: BufRead, W: Write + Send + 'static>(
    backend: Shared,
    input: R,
    output: W,
) -> std::io::Result<()> {
    let out = Arc::new(Mutex::new(output));
    let notifier = ConnNotifier { out: out.clone() };
    let mut subscribed = false;
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Value>(&line) {
            Err(e) => Some(error(Value::Null, -32700, &format!("parse error: {e}"))),
            Ok(msg) => {
                if msg.get("method").and_then(Value::as_str) == Some("session.subscribe") {
                    if !subscribed {
                        subscribed = true;
                        let rx = backend.lock().unwrap().session.subscribe();
                        let out = out.clone();
                        std::thread::spawn(move || {
                            for ev in rx {
                                let msg =
                                    json!({"jsonrpc": "2.0", "method": "event", "params": ev});
                                let mut o = out.lock().unwrap();
                                if writeln!(o, "{msg}").and_then(|_| o.flush()).is_err() {
                                    break;
                                }
                            }
                        });
                    }
                    msg.get("id").cloned().map(
                        |id| json!({"jsonrpc": "2.0", "id": id, "result": {"subscribed": true}}),
                    )
                } else {
                    handle_rpc(&backend, &msg, &notifier)
                }
            }
        };
        if let Some(r) = resp {
            let mut o = out.lock().unwrap();
            writeln!(o, "{r}")?;
            o.flush()?;
        }
    }
    Ok(())
}

/// Listen on a Unix domain socket and serve every connection on its own thread.
#[cfg(unix)]
pub fn serve_unix(path: &std::path::Path, backend: Shared) -> std::io::Result<()> {
    use std::os::unix::net::UnixListener;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    for stream in listener.incoming() {
        let stream = stream?;
        let b = backend.clone();
        std::thread::spawn(move || {
            let reader = match stream.try_clone() {
                Ok(r) => BufReader::new(r),
                Err(_) => return,
            };
            let _ = serve_connection(b, reader, stream);
        });
    }
    Ok(())
}

/// Listen on a TCP address (e.g. `127.0.0.1:7777`).
pub fn serve_tcp(addr: &str, backend: Shared) -> std::io::Result<()> {
    let listener = std::net::TcpListener::bind(addr)?;
    for stream in listener.incoming() {
        let stream = stream?;
        let b = backend.clone();
        std::thread::spawn(move || {
            let reader = match stream.try_clone() {
                Ok(r) => BufReader::new(r),
                Err(_) => return,
            };
            let _ = serve_connection(b, reader, stream);
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tspice_session::{Session, SessionConfig};

    #[test]
    fn rpc_round_trip() {
        let b: Shared = Arc::new(Mutex::new(SessionBackend::new(Session::new(
            SessionConfig::builtin_only(),
        ))));
        let input = concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"rpc.discover"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"list_designs"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":3,"method":"get_design_content"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":4,"method":"nope"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/list"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":6,"method":"session.subscribe"}"#,
            "\n",
        );
        let out = SharedBuf::default();
        serve_connection(b, input.as_bytes(), out.clone()).unwrap();
        let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
        let rs: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert!(rs[0]["result"]["methods"].as_array().unwrap().len() > 20);
        assert!(rs[1]["result"]["designs"].is_array());
        assert_eq!(rs[2]["error"]["code"], -32000);
        assert!(
            rs[2]["error"]["message"]
                .as_str()
                .unwrap()
                .contains("no active design")
        );
        assert_eq!(rs[3]["error"]["code"], -32601);
        assert!(rs[4]["result"]["tools"].is_array());
        assert_eq!(rs[5]["result"]["subscribed"], true);
    }

    #[derive(Clone, Default)]
    struct SharedBuf(Arc<Mutex<Vec<u8>>>);
    impl Write for SharedBuf {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}
