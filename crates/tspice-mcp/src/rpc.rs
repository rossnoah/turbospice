//! JSON-RPC daemon (`tspice serve`, and the desktop app's agent socket): the
//! session's operations over a local socket, for the app and for agents that
//! attach to a running session.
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
//! - `session.auth` `{token}`: required first when the server has a token
//!   (the app's socket always does); until then every other request fails
//!   with code `-32001`. Without a token it always succeeds.
//! - MCP methods (`initialize`, `tools/list`, `tools/call`, `resources/*`), so
//!   an MCP client can attach to the same socket.

use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::backend::SessionBackend;
use crate::{Backend, Content, Notifier, handle_message};

/// A backend served over the socket.
pub trait RpcBackend: Backend + Send {
    /// Session events for `session.subscribe` (None: not supported).
    fn subscribe(&mut self) -> Option<Box<dyn Iterator<Item = Value> + Send>> {
        None
    }
}

impl RpcBackend for SessionBackend {
    fn subscribe(&mut self) -> Option<Box<dyn Iterator<Item = Value> + Send>> {
        let rx = self.session.subscribe();
        Some(Box::new(
            rx.into_iter()
                .map(|e| serde_json::to_value(e).unwrap_or(Value::Null)),
        ))
    }
}

/// A backend shared by all connections.
pub type Shared<B = SessionBackend> = Arc<Mutex<B>>;

/// Called with +1 when a connection starts working (its first call beyond
/// the MCP handshake) and -1 when that connection closes.
pub type ConnectionHook = Arc<dyn Fn(i32) + Send + Sync>;

/// Server settings.
#[derive(Clone, Default)]
pub struct ServeOptions {
    /// Connections must send `session.auth` with this token first.
    pub token: Option<String>,
    pub on_connection: Option<ConnectionHook>,
}

const UNAUTHORIZED: i64 = -32001;

struct ConnNotifier<W: Write> {
    out: Arc<Mutex<W>>,
}

impl<W: Write> Notifier for ConnNotifier<W> {
    fn notify(&self, method: &str, params: Value) {
        let msg = json!({"jsonrpc": "2.0", "method": method, "params": params});
        let mut o = self.out.lock().unwrap_or_else(|e| e.into_inner());
        let _ = writeln!(o, "{msg}");
        let _ = o.flush();
    }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn lock<B>(b: &Shared<B>) -> std::sync::MutexGuard<'_, B> {
    b.lock().unwrap_or_else(|e| e.into_inner())
}

/// Handle one request. Returns the response (None for notifications).
pub fn handle_rpc<B: RpcBackend>(
    backend: &Shared<B>,
    msg: &Value,
    notifier: &dyn Notifier,
) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    if method.starts_with("tools/")
        || method.starts_with("resources/")
        || method.starts_with("prompts/")
        || method.starts_with("notifications/")
        || method == "initialize"
        || method == "ping"
    {
        let mut b = lock(backend);
        return handle_message(&mut *b, msg, notifier);
    }
    let id = id?;
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    if method == "rpc.discover" {
        let b = lock(backend);
        return Some(json!({"jsonrpc": "2.0", "id": id, "result": {"methods": b.tools()}}));
    }
    let mut b = lock(backend);
    if !b.tools().iter().any(|t| t.name == method) {
        return Some(error(id, -32601, &format!("method not found: {method}")));
    }
    let r = b.call_tool(method, params, notifier);
    drop(b);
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

/// Serve one connection until EOF (no token required).
pub fn serve_connection<B, R, W>(backend: Shared<B>, input: R, output: W) -> std::io::Result<()>
where
    B: RpcBackend + 'static,
    R: BufRead,
    W: Write + Send + 'static,
{
    serve_connection_with(backend, input, output, &ServeOptions::default())
}

/// Calls every MCP client makes as soon as it starts, used or not: an agent
/// that only did these isn't working on anything yet. (MCP clients start
/// their servers with each session and keep them connected while idle.)
fn is_handshake(method: &str) -> bool {
    matches!(
        method,
        "initialize"
            | "ping"
            | "tools/list"
            | "resources/list"
            | "resources/templates/list"
            | "prompts/list"
            | "session.auth"
            | "session.subscribe"
    ) || method.starts_with("notifications/")
}

/// Releases a connection's count however its loop ends.
struct Counted(Option<ConnectionHook>);

impl Drop for Counted {
    fn drop(&mut self) {
        if let Some(h) = &self.0 {
            h(-1);
        }
    }
}

/// Serve one connection until EOF.
pub fn serve_connection_with<B, R, W>(
    backend: Shared<B>,
    input: R,
    output: W,
    opts: &ServeOptions,
) -> std::io::Result<()>
where
    B: RpcBackend + 'static,
    R: BufRead,
    W: Write + Send + 'static,
{
    let out = Arc::new(Mutex::new(output));
    let notifier = ConnNotifier { out: out.clone() };
    let mut subscribed = false;
    let mut authed = opts.token.is_none();
    let mut counted = Counted(None);
    let count = |counted: &mut Counted| {
        if let Some(h) = &opts.on_connection {
            h(1);
            counted.0 = Some(h.clone());
        }
    };
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Value>(&line) {
            Err(e) => Some(error(Value::Null, -32700, &format!("parse error: {e}"))),
            Ok(msg) => {
                let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
                let id = msg.get("id").cloned();
                if authed && counted.0.is_none() && !method.is_empty() && !is_handshake(method) {
                    count(&mut counted);
                }
                if method == "session.auth" {
                    let given = msg["params"]["token"].as_str().unwrap_or("");
                    let ok = match &opts.token {
                        None => true,
                        Some(t) => crate::discovery::token_eq(t, given),
                    };
                    if ok {
                        authed = true;
                    }
                    id.map(|id| {
                        if ok {
                            json!({"jsonrpc": "2.0", "id": id, "result": {"authenticated": true}})
                        } else {
                            error(id, UNAUTHORIZED, "invalid token")
                        }
                    })
                } else if !authed {
                    id.map(|id| {
                        error(
                            id,
                            UNAUTHORIZED,
                            "unauthorized: send session.auth {token} first (the token is in the discovery file)",
                        )
                    })
                } else if method == "session.subscribe" {
                    if !subscribed && let Some(events) = lock(&backend).subscribe() {
                        subscribed = true;
                        let out = out.clone();
                        std::thread::spawn(move || {
                            for ev in events {
                                let msg =
                                    json!({"jsonrpc": "2.0", "method": "event", "params": ev});
                                let mut o = out.lock().unwrap_or_else(|e| e.into_inner());
                                if writeln!(o, "{msg}").and_then(|_| o.flush()).is_err() {
                                    break;
                                }
                            }
                        });
                    }
                    id.map(|id| {
                        json!({"jsonrpc": "2.0", "id": id, "result": {"subscribed": subscribed}})
                    })
                } else {
                    handle_rpc(&backend, &msg, &notifier)
                }
            }
        };
        if let Some(r) = resp {
            let mut o = out.lock().unwrap_or_else(|e| e.into_inner());
            writeln!(o, "{r}")?;
            o.flush()?;
        }
    }
    Ok(())
}

/// Listen on a Unix domain socket and serve every connection on its own thread.
#[cfg(unix)]
pub fn serve_unix<B: RpcBackend + 'static>(
    path: &std::path::Path,
    backend: Shared<B>,
) -> std::io::Result<()> {
    serve_unix_with(bind_unix(path)?, backend, ServeOptions::default())
}

/// Bind a Unix socket at `path` (replacing a stale socket file), private to
/// the user.
#[cfg(unix)]
pub fn bind_unix(path: &std::path::Path) -> std::io::Result<std::os::unix::net::UnixListener> {
    use std::os::unix::fs::PermissionsExt;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let listener = std::os::unix::net::UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

/// Serve every connection of a bound Unix listener on its own thread.
#[cfg(unix)]
pub fn serve_unix_with<B: RpcBackend + 'static>(
    listener: std::os::unix::net::UnixListener,
    backend: Shared<B>,
    opts: ServeOptions,
) -> std::io::Result<()> {
    for stream in listener.incoming() {
        let stream = stream?;
        let b = backend.clone();
        let opts = opts.clone();
        std::thread::spawn(move || {
            let reader = match stream.try_clone() {
                Ok(r) => BufReader::new(r),
                Err(_) => return,
            };
            let _ = serve_connection_with(b, reader, stream, &opts);
        });
    }
    Ok(())
}

/// Listen on a TCP address (e.g. `127.0.0.1:7777`).
pub fn serve_tcp<B: RpcBackend + 'static>(addr: &str, backend: Shared<B>) -> std::io::Result<()> {
    serve_tcp_with(
        std::net::TcpListener::bind(addr)?,
        backend,
        ServeOptions::default(),
    )
}

/// Serve every connection of a bound TCP listener on its own thread. A
/// listener on a loopback address serves only loopback peers.
pub fn serve_tcp_with<B: RpcBackend + 'static>(
    listener: std::net::TcpListener,
    backend: Shared<B>,
    opts: ServeOptions,
) -> std::io::Result<()> {
    let local_only = listener.local_addr()?.ip().is_loopback();
    for stream in listener.incoming() {
        let stream = stream?;
        if local_only && !stream.peer_addr().is_ok_and(|a| a.ip().is_loopback()) {
            continue;
        }
        let b = backend.clone();
        let opts = opts.clone();
        std::thread::spawn(move || {
            let reader = match stream.try_clone() {
                Ok(r) => BufReader::new(r),
                Err(_) => return,
            };
            let _ = serve_connection_with(b, reader, stream, &opts);
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    use tspice_session::{Session, SessionConfig};

    fn backend() -> Shared {
        Arc::new(Mutex::new(SessionBackend::new(Session::new(
            SessionConfig::builtin_only(),
        ))))
    }

    fn lines(out: &SharedBuf) -> Vec<Value> {
        let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
        text.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn rpc_round_trip() {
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
            r#"{"jsonrpc":"2.0","id":7,"method":"session.auth","params":{"token":"anything"}}"#,
            "\n",
        );
        let out = SharedBuf::default();
        serve_connection(backend(), input.as_bytes(), out.clone()).unwrap();
        let rs = lines(&out);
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
        // No token configured: auth is a no-op that succeeds.
        assert_eq!(rs[6]["result"]["authenticated"], true);
    }

    #[test]
    fn token_is_required_first() {
        let input = concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"list_designs"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":3,"method":"session.auth","params":{"token":"wrong"}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":4,"method":"session.auth","params":{"token":"s3cret"}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":5,"method":"list_designs"}"#,
            "\n",
        );
        let n = Arc::new(AtomicI32::new(0));
        let peak = Arc::new(AtomicI32::new(0));
        let (n2, p2) = (n.clone(), peak.clone());
        let opts = ServeOptions {
            token: Some("s3cret".into()),
            on_connection: Some(Arc::new(move |d| {
                let v = n2.fetch_add(d, Ordering::SeqCst) + d;
                p2.fetch_max(v, Ordering::SeqCst);
            })),
        };
        let out = SharedBuf::default();
        serve_connection_with(backend(), input.as_bytes(), out.clone(), &opts).unwrap();
        let rs = lines(&out);
        assert_eq!(rs[0]["error"]["code"], UNAUTHORIZED);
        assert_eq!(rs[1]["error"]["code"], UNAUTHORIZED);
        assert_eq!(rs[2]["error"]["code"], UNAUTHORIZED);
        assert_eq!(rs[3]["result"]["authenticated"], true);
        assert!(rs[4]["result"]["designs"].is_array());
        // Counted once authenticated, released at EOF.
        assert_eq!(peak.load(Ordering::SeqCst), 1);
        assert_eq!(n.load(Ordering::SeqCst), 0);
    }

    fn counter() -> (Arc<AtomicI32>, ServeOptions) {
        let n = Arc::new(AtomicI32::new(0));
        let n2 = n.clone();
        let opts = ServeOptions {
            token: Some("t".into()),
            on_connection: Some(Arc::new(move |d| {
                n2.fetch_add(d, Ordering::SeqCst);
            })),
        };
        (n, opts)
    }

    #[test]
    fn idle_mcp_clients_are_not_counted() {
        // What an MCP client sends when its session starts, then nothing.
        let input = concat!(
            r#"{"jsonrpc":"2.0","id":"a","method":"session.auth","params":{"token":"t"}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "\n",
        );
        let (n, mut opts) = counter();
        let seen = Arc::new(AtomicI32::new(0));
        let s2 = seen.clone();
        let inner = opts.on_connection.take().unwrap();
        opts.on_connection = Some(Arc::new(move |d| {
            s2.fetch_add(1, Ordering::SeqCst);
            inner(d);
        }));
        serve_connection_with(backend(), input.as_bytes(), SharedBuf::default(), &opts).unwrap();
        assert_eq!(seen.load(Ordering::SeqCst), 0);
        assert_eq!(n.load(Ordering::SeqCst), 0);
    }

    #[cfg(unix)]
    #[test]
    fn working_connection_counts_until_it_disconnects() {
        use std::io::{BufRead, BufReader};
        use std::os::unix::net::UnixStream;
        let (n, opts) = counter();
        let (mut client, server) = UnixStream::pair().unwrap();
        let reader = BufReader::new(server.try_clone().unwrap());
        let t = std::thread::spawn(move || serve_connection_with(backend(), reader, server, &opts));
        let mut replies = BufReader::new(client.try_clone().unwrap());
        let mut send = |line: &str| {
            writeln!(client, "{line}").unwrap();
            let mut r = String::new();
            replies.read_line(&mut r).unwrap();
        };
        send(r#"{"jsonrpc":"2.0","id":1,"method":"session.auth","params":{"token":"t"}}"#);
        send(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        assert_eq!(
            n.load(Ordering::SeqCst),
            0,
            "handshake only: not working yet"
        );
        send(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_designs","arguments":{}}}"#,
        );
        assert_eq!(n.load(Ordering::SeqCst), 1);
        send(r#"{"jsonrpc":"2.0","id":4,"method":"list_designs"}"#);
        assert_eq!(n.load(Ordering::SeqCst), 1, "counted once per connection");
        drop(send);
        client.shutdown(std::net::Shutdown::Both).unwrap();
        t.join().unwrap().unwrap();
        assert_eq!(n.load(Ordering::SeqCst), 0, "released on disconnect");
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
