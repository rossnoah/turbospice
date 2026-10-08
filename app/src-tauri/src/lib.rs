//! Thin Tauri glue: file access, dialogs, the engine dispatcher
//! (`tspice_app_core::call`, including in-process simulation through
//! tspice-session) and the optional external simulator used for A/B
//! comparison. The TypeScript side reaches these only through
//! `app/src/bridge/tauri.ts`.

mod agent;
mod wave;

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Instant;
use tauri::State;
use tauri::ipc::Response;

#[derive(Default)]
struct AppState {
    sim: Mutex<Option<Child>>,
    pending_opens: Mutex<Vec<String>>,
}

#[tauri::command]
fn read_file(path: String) -> Result<Response, String> {
    std::fs::read(&path)
        .map(Response::new)
        .map_err(|e| format!("{path}: {e}"))
}

/// Write a file. The body is the raw bytes (no JSON number arrays); the
/// path travels in the percent-encoded `x-path` header.
#[tauri::command]
fn write_file(request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let path = request
        .headers()
        .get("x-path")
        .and_then(|v| v.to_str().ok())
        .map(percent_decode)
        .ok_or("write_file: missing x-path header")?;
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err("write_file: expected a raw body".into());
    };
    std::fs::write(&path, data).map_err(|e| format!("{path}: {e}"))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Files the OS asked us to open (command line, Finder/Explorer "Open
/// With", a second launch) that the webview hasn't taken yet.
#[tauri::command]
fn take_pending_opens(state: State<'_, AppState>) -> Vec<String> {
    std::mem::take(
        &mut *state
            .pending_opens
            .lock()
            .unwrap_or_else(|e| e.into_inner()),
    )
}

const OPENABLE: &[&str] = &[
    "asc", "asy", "raw", "plt", "cir", "net", "sp", "spi", "spice", "lib", "sub", "inc", "mod",
    "log",
];

fn openable_args(args: impl IntoIterator<Item = String>, cwd: &Path) -> Vec<String> {
    args.into_iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| {
            let p = PathBuf::from(&a);
            if p.is_absolute() { p } else { cwd.join(p) }
        })
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| OPENABLE.contains(&e.to_ascii_lowercase().as_str()))
                && p.is_file()
        })
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Queue files to open and tell the webview (it may not be listening yet;
/// it drains the queue with `take_pending_opens` on startup).
fn queue_opens(app: &tauri::AppHandle, paths: Vec<String>) {
    use tauri::{Emitter, Manager};
    if paths.is_empty() {
        return;
    }
    if let Some(state) = app.try_state::<AppState>() {
        state
            .pending_opens
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .extend(paths);
    }
    let _ = app.emit("open-files", ());
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn file_exists(path: String) -> bool {
    Path::new(&path).exists()
}

/// Create a folder and any missing parents (no error if it already exists).
/// Used for the app config folder, which does not exist on a fresh install.
#[tauri::command]
fn make_dir(path: String) -> Result<(), String> {
    std::fs::create_dir_all(&path).map_err(|e| format!("{path}: {e}"))
}

/// Settings › Operation "delete .raw on close": removes `<stem>.raw` and
/// `<stem>.op.raw` next to a schematic or netlist, and nothing else.
#[tauri::command]
fn delete_sim_outputs(path: String) -> Vec<String> {
    sim_output_paths(Path::new(&path))
        .into_iter()
        .filter(|p| p.is_file() && std::fs::remove_file(p).is_ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

fn sim_output_paths(source: &Path) -> Vec<PathBuf> {
    let is_source = source
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            ["asc", "cir", "net", "sp", "spi", "spice", "txt"]
                .contains(&e.to_ascii_lowercase().as_str())
        });
    if !is_source {
        return Vec::new();
    }
    vec![
        source.with_extension("raw"),
        source.with_extension("op.raw"),
    ]
}

#[derive(Serialize)]
struct DefaultPaths {
    home: Option<String>,
    /// Detected LTspice library roots (folders holding `sym/` and `cmp/`).
    lib_roots: Vec<String>,
    platform: &'static str,
    /// Debug builds only: a local LTspice oracle wrapper found next to the
    /// source tree (`re/scripts/ltspice-run`), for the dev edit→run loop.
    dev_simulator: Option<String>,
}

/// Debug builds: walk up from the crate dir looking for the dirty-room `re/`
/// tree (present only on dev machines) to suggest local tools and symbols.
fn dev_tree() -> Option<PathBuf> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let mut dir = Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    while let Some(d) = dir {
        if d.join("re/runtime").is_dir() && d.join("re/scripts/ltspice-run").is_file() {
            return Some(d);
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    None
}

#[tauri::command]
fn default_paths() -> DefaultPaths {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Some(l) = std::env::var_os("TSPICE_LTSPICE_LIB") {
        cands.push(PathBuf::from(l));
    }
    if let Some(h) = &home {
        cands.push(h.join("Library/Application Support/LTspice/lib"));
        cands.push(h.join("Documents/LTspice/lib"));
        cands.push(h.join("AppData/Local/LTspice/lib"));
    }
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        cands.push(PathBuf::from(l).join("LTspice/lib"));
    }
    // Never the reverse-engineering extract under re/ (clean-room rule).
    let dev = dev_tree();
    DefaultPaths {
        home: home.map(|h| h.to_string_lossy().into_owned()),
        lib_roots: cands
            .into_iter()
            .filter(|p| p.join("sym").is_dir())
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        platform: std::env::consts::OS,
        dev_simulator: dev.map(|d| {
            d.join("re/scripts/ltspice-run")
                .to_string_lossy()
                .into_owned()
        }),
    }
}

/// Engine calls (schematics, symbols, netlists, plot settings): see
/// `tspice_app_core::call`. Runs on a blocking thread; documents are JSON.
#[tauri::command]
async fn engine(cmd: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || tspice_app_core::call(&cmd, args))
        .await
        .map_err(|e| e.to_string())?
}

/// Open a waveform file and return it as a TSWV binary buffer.
#[tauri::command]
async fn wave_open(path: String) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ds = tspice_app_core::read_waveform(Path::new(&path))?;
        Ok(Response::new(wave::encode(&ds)))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// New points of the running simulation of `path` (marching waveforms):
/// see `wave::encode_live`. `have` is the point count per run the viewer
/// already holds.
#[tauri::command]
async fn wave_live(path: String, have: Vec<usize>) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = tspice_app_core::store_path_for(Path::new(&path));
        wave::encode_live(&store, &have).map(Response::new)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SimResult {
    ok: bool,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    raw_path: Option<String>,
    op_raw_path: Option<String>,
    log_path: Option<String>,
    log: Option<String>,
    elapsed_ms: u128,
    extra_raw_paths: Vec<String>,
}

/// Run a simulation by shelling out to an external simulator command
/// (LTspice, for "Compare with LTspice" and what only it can run).
#[tauri::command]
async fn run_simulation(
    state: State<'_, AppState>,
    path: String,
    command: String,
    args: Vec<String>,
    out_dir: Option<String>,
) -> Result<SimResult, String> {
    if command.trim().is_empty() {
        return Err("No simulator command configured (Settings → Simulator).".into());
    }
    let input = PathBuf::from(&path);
    let started = Instant::now();
    // Remove stale results so we never show a previous run's data; with an
    // output folder (Compare with LTspice) our own results are kept aside.
    let ext = tspice_app_core::external::ExternalArgs {
        path: path.clone(),
        out_dir,
    };
    tspice_app_core::external::prepare(&ext)?;
    let res = run_external(&state, &input, &command, &args).await;
    let outs = tspice_app_core::external::collect(&ext)?;
    let output = res?;
    let log = outs
        .log_path
        .as_ref()
        .and_then(|p| std::fs::read(p).ok())
        .map(|b| tspice_app_core::decode_log(&b));
    Ok(SimResult {
        ok: output.status.success() && outs.raw_path.is_some(),
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        raw_path: outs.raw_path,
        op_raw_path: outs.op_raw_path,
        log_path: outs.log_path,
        log,
        elapsed_ms: started.elapsed().as_millis(),
        extra_raw_paths: outs.extra_raw_paths,
    })
}

async fn run_external(
    state: &State<'_, AppState>,
    input: &Path,
    command: &str,
    args: &[String],
) -> Result<std::process::Output, String> {
    let path = input.to_string_lossy().into_owned();
    let child = Command::new(command)
        .args(args)
        .arg(&path)
        .current_dir(input.parent().unwrap_or(Path::new(".")))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start {command}: {e}"))?;
    let pid = child.id();
    *state.sim.lock().map_err(|e| e.to_string())? = Some(child);

    // Wait without holding the lock so `stop_simulation` can kill it.
    let output = loop {
        {
            let mut guard = state.sim.lock().map_err(|e| e.to_string())?;
            match guard.as_mut() {
                Some(c) if c.id() == pid => {
                    if let Ok(Some(_)) = c.try_wait() {
                        let c = guard.take().unwrap();
                        break c.wait_with_output().map_err(|e| e.to_string())?;
                    }
                }
                _ => return Err("simulation stopped".into()),
            }
        }
        tauri::async_runtime::spawn_blocking(|| {
            std::thread::sleep(std::time::Duration::from_millis(50))
        })
        .await
        .ok();
    };
    Ok(output)
}

#[tauri::command]
fn stop_simulation(state: State<'_, AppState>) -> bool {
    if let Ok(mut g) = state.sim.lock()
        && let Some(mut c) = g.take()
    {
        let _ = c.kill();
        return true;
    }
    false
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    // A second launch (double-clicked file on Windows/Linux) forwards its
    // arguments to the running instance instead of opening a new window. An
    // isolated instance (its own agent discovery directory, e.g. a test
    // build) runs alongside instead.
    if !tspice_mcp::discovery::dir_overridden() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            let paths = openable_args(argv.into_iter().skip(1), Path::new(&cwd));
            queue_opens(app, paths);
        }));
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .manage(agent::AgentState::default())
        .setup(|app| {
            // Agents (`tspice mcp`) attach to this app's documents.
            if let Err(e) = agent::start(app.handle()) {
                eprintln!("TurboSpice: agent attach unavailable: {e}");
            }
            let cwd = std::env::current_dir().unwrap_or_default();
            queue_opens(app.handle(), openable_args(std::env::args().skip(1), &cwd));
            // Our bundled symbol library (release builds ship it as a resource).
            use tauri::Manager;
            if let Ok(dir) = app.path().resource_dir() {
                let lib = dir.join("library");
                if lib.join("sym").is_dir() {
                    tspice_app_core::set_library_dir(lib);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_file,
            write_file,
            file_exists,
            make_dir,
            delete_sim_outputs,
            default_paths,
            engine,
            wave_open,
            wave_live,
            wave::wave_open_lazy,
            wave::wave_column,
            run_simulation,
            stop_simulation,
            take_pending_opens,
            agent::agent_reply,
            agent::agent_status
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, _event| {
            if let tauri::RunEvent::Exit = _event {
                agent::stop(_app);
            }
            // macOS delivers Finder double-clicks / "Open With" as an event.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = _event {
                let paths = urls
                    .into_iter()
                    .filter_map(|u| u.to_file_path().ok())
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                queue_opens(_app, paths);
            }
        });
}

#[cfg(test)]
mod sim_output_tests {
    use super::*;

    #[test]
    fn only_raw_files_next_to_a_source() {
        let dir = std::env::temp_dir().join(format!("tspice-del-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let asc = dir.join("amp.asc");
        for f in ["amp.asc", "amp.raw", "amp.op.raw", "amp.log", "amp.plt"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let removed = delete_sim_outputs(asc.to_string_lossy().into_owned());
        assert_eq!(removed.len(), 2);
        assert!(asc.exists() && dir.join("amp.log").exists() && dir.join("amp.plt").exists());
        assert!(!dir.join("amp.raw").exists() && !dir.join("amp.op.raw").exists());
        // Never anything for a non-source path (e.g. a .raw itself or a symbol).
        assert!(sim_output_paths(&dir.join("amp.raw")).is_empty());
        assert!(sim_output_paths(&dir.join("amp.asy")).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// G-01: on a fresh install the config folder (e.g. `~/Library/Application
    /// Support/dev.turbospice.app`) doesn't exist; `make_dir` creates it with its
    /// parents so the first settings.json can be written, and is a no-op after.
    #[test]
    fn make_dir_creates_a_missing_config_folder() {
        let root = std::env::temp_dir().join(format!("tspice-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cfg = root.join("Application Support").join("dev.turbospice.app");
        let path = cfg.to_string_lossy().into_owned();
        make_dir(path.clone()).unwrap();
        assert!(cfg.is_dir());
        std::fs::write(cfg.join("settings.json"), b"{}").unwrap();
        make_dir(path).unwrap();
        assert!(cfg.join("settings.json").is_file());
        // A file in the way is reported, not ignored.
        let blocked = cfg.join("settings.json").join("x");
        assert!(make_dir(blocked.to_string_lossy().into_owned()).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
