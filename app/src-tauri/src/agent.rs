//! Live agent attach: the app serves the `tspice serve` JSON-RPC protocol
//! (and MCP) on a private local socket, so `tspice mcp` works on the
//! documents open here instead of a headless session.
//!
//! The socket is advertised in the discovery file (`~/.turbospice/app.json`,
//! or `$TURBOSPICE_DISCOVERY_DIR/app.json`) with a random token every
//! connection must present; both are removed on exit. Tool calls are served
//! by `tspice_mcp::live::LiveBackend`, which asks the webview to snapshot,
//! open, edit, save, undo and run documents through `agent-request` events;
//! the webview answers with the `agent_reply` command (`src/app/agent.ts`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, State};
use tspice_mcp::discovery::{self, AppInfo};
use tspice_mcp::live::{Frontend, LiveBackend, RunProgress};
use tspice_mcp::rpc::{self, ServeOptions};
use tspice_session::{RunSummary, SessionConfig};

type Reply = Result<Value, String>;

#[derive(Default)]
pub struct AgentState {
    pending: Mutex<HashMap<u64, mpsc::Sender<Reply>>>,
    seq: AtomicU64,
    connections: AtomicI32,
    /// What to clean up on exit: the discovery directory and our socket.
    published: Mutex<Option<(PathBuf, Option<PathBuf>)>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct TauriFrontend {
    app: AppHandle,
}

impl Frontend for TauriFrontend {
    fn request(&self, method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
        let st = self.app.state::<AgentState>();
        let id = st.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let (tx, rx) = mpsc::channel();
        lock(&st.pending).insert(id, tx);
        let sent = self.app.emit_to(
            "main",
            "agent-request",
            json!({"id": id, "method": method, "params": params}),
        );
        let r = match sent {
            Ok(()) => rx
                .recv_timeout(timeout)
                .unwrap_or_else(|_| Err("the TurboSpice window did not answer".into())),
            Err(e) => Err(e.to_string()),
        };
        lock(&st.pending).remove(&id);
        r
    }

    fn config(&self, lib: &Value) -> SessionConfig {
        tspice_app_core::sim::config_for(lib)
    }

    fn progress(&self, path: &Path) -> Option<RunProgress> {
        tspice_app_core::sim::running(path).map(|p| RunProgress {
            fraction: p.fraction,
            x: p.x,
            x_end: p.x_end,
            step: p.step,
            steps: p.steps,
            paused: p.paused,
        })
    }

    fn last_summary(&self, path: &Path) -> Option<RunSummary> {
        tspice_app_core::sim::last_summary(path)
    }

    fn cancel(&self, path: &Path) -> bool {
        tspice_app_core::sim::stop_path(path)
    }
}

/// The webview's answer to an `agent-request`.
#[tauri::command]
pub fn agent_reply(
    state: State<'_, AgentState>,
    id: u64,
    result: Option<Value>,
    error: Option<String>,
) {
    if let Some(tx) = lock(&state.pending).remove(&id) {
        let _ = tx.send(match error {
            Some(e) => Err(e),
            None => Ok(result.unwrap_or(Value::Null)),
        });
    }
}

/// Number of agent connections (the status bar indicator).
#[tauri::command]
pub fn agent_status(state: State<'_, AgentState>) -> i32 {
    state.connections.load(Ordering::SeqCst).max(0)
}

/// Start serving agents and publish the discovery file. Skipped (with a
/// message) when another live app already published one.
pub fn start(app: &AppHandle) -> Result<(), String> {
    let dir = discovery::dir().ok_or("no home directory for the discovery file")?;
    let me = std::process::id();
    if let Some(other) = discovery::find_live(&dir)
        && other.pid != me
        && discovery::connect(&other).is_ok()
    {
        return Err(format!(
            "another TurboSpice (pid {}) already serves agents",
            other.pid
        ));
    }
    let token = discovery::new_token();
    let backend = Arc::new(Mutex::new(LiveBackend::new(Arc::new(TauriFrontend {
        app: app.clone(),
    }))));
    let handle = app.clone();
    let opts = ServeOptions {
        token: Some(token.clone()),
        on_connection: Some(Arc::new(move |d| {
            let st = handle.state::<AgentState>();
            let n = st.connections.fetch_add(d, Ordering::SeqCst) + d;
            let _ = handle.emit("agent-status", n.max(0));
        })),
    };
    let (socket, port) = listen(app, &dir, backend, opts)?;
    discovery::write(
        &dir,
        &AppInfo {
            pid: me,
            socket: socket.clone(),
            port,
            token,
            version: env!("CARGO_PKG_VERSION").into(),
        },
    )
    .map_err(|e| format!("{}: {e}", dir.display()))?;
    *lock(&app.state::<AgentState>().published) = Some((dir, socket));
    Ok(())
}

#[cfg(unix)]
fn listen(
    app: &AppHandle,
    dir: &Path,
    backend: Arc<Mutex<LiveBackend>>,
    opts: ServeOptions,
) -> Result<(Option<PathBuf>, Option<u16>), String> {
    // The socket lives with the app's data (or next to an overridden
    // discovery file, so a test instance stays separate).
    let sock_dir = if discovery::dir_overridden() {
        dir.to_path_buf()
    } else {
        app.path().app_data_dir().map_err(|e| e.to_string())?
    };
    discovery::create_private_dir(&sock_dir).map_err(|e| format!("{}: {e}", sock_dir.display()))?;
    let mut sock = sock_dir.join("agent.sock");
    let listener = match rpc::bind_unix(&sock) {
        Ok(l) => l,
        // Socket paths are short (about 100 bytes): fall back to the temp dir.
        Err(_) => {
            sock =
                std::env::temp_dir().join(format!("turbospice-agent-{}.sock", std::process::id()));
            rpc::bind_unix(&sock).map_err(|e| format!("{}: {e}", sock.display()))?
        }
    };
    std::thread::spawn(move || rpc::serve_unix_with(listener, backend, opts));
    Ok((Some(sock), None))
}

#[cfg(not(unix))]
fn listen(
    _app: &AppHandle,
    _dir: &Path,
    backend: Arc<Mutex<LiveBackend>>,
    opts: ServeOptions,
) -> Result<(Option<PathBuf>, Option<u16>), String> {
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    std::thread::spawn(move || rpc::serve_tcp_with(listener, backend, opts));
    Ok((None, Some(port)))
}

/// Remove the discovery file (if still ours) and the socket.
pub fn stop(app: &AppHandle) {
    let Some(st) = app.try_state::<AgentState>() else {
        return;
    };
    if let Some((dir, socket)) = lock(&st.published).take() {
        discovery::remove_if_owner(&dir, std::process::id());
        if let Some(s) = socket {
            let _ = std::fs::remove_file(s);
        }
    }
}
