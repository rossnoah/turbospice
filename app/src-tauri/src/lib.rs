//! Thin Tauri glue: file access, dialogs, the engine dispatcher
//! (`tspice_app_core::call`, including in-process simulation through
//! tspice-session). The TypeScript side reaches these only through
//! `app/src/bridge/tauri.ts`.

mod agent;
pub mod mcp_clients;
mod wave;

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::State;
use tauri::ipc::Response;

#[derive(Default)]
struct AppState {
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
    DefaultPaths {
        home: home.map(|h| h.to_string_lossy().into_owned()),
        lib_roots: cands
            .into_iter()
            .filter(|p| p.join("sym").is_dir())
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        platform: std::env::consts::OS,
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// Before 0.1.0 the bundle identifier was `net.turbospice.app`, which also
/// named the settings folder (`appConfigDir`). Move that folder to the new
/// identifier's, unless the new one already exists. Runs before the window
/// loads, so the frontend reads the moved settings.
fn migrate_config_dir(config: &Path, identifier: &str) {
    let (old, new) = (config.join("net.turbospice.app"), config.join(identifier));
    if old.is_dir()
        && !new.exists()
        && let Err(e) = std::fs::rename(&old, &new)
    {
        eprintln!(
            "TurboSpice: couldn't move {} to {}: {e}",
            old.display(),
            new.display()
        );
    }
}

pub fn run() {
    let context = tauri::generate_context!();
    if let Some(config) = dirs::config_dir() {
        migrate_config_dir(&config, &context.config().identifier);
    }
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
    // Auto-update from the download site (src/app/updater.ts; `pnpm release` publishes).
    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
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
            take_pending_opens,
            agent::agent_reply,
            agent::agent_status,
            mcp_clients::mcp_command,
            mcp_clients::mcp_client_status,
            mcp_clients::mcp_client_set
        ])
        .build(context)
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
    /// Support/net.turbospice.TurboSpice`) doesn't exist; `make_dir` creates it with its
    /// parents so the first settings.json can be written, and is a no-op after.
    #[test]
    fn make_dir_creates_a_missing_config_folder() {
        let root = std::env::temp_dir().join(format!("tspice-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cfg = root
            .join("Application Support")
            .join("net.turbospice.TurboSpice");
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

    #[test]
    fn config_dir_moves_to_the_new_identifier_once() {
        let root = std::env::temp_dir().join(format!("tspice-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (old, new) = (
            root.join("net.turbospice.app"),
            root.join("net.turbospice.TurboSpice"),
        );
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("settings.json"), b"{\"theme\":\"dark\"}").unwrap();
        migrate_config_dir(&root, "net.turbospice.TurboSpice");
        assert!(!old.exists());
        assert_eq!(
            std::fs::read(new.join("settings.json")).unwrap(),
            b"{\"theme\":\"dark\"}"
        );
        // An existing new folder is never replaced.
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("settings.json"), b"{}").unwrap();
        migrate_config_dir(&root, "net.turbospice.TurboSpice");
        assert!(old.exists());
        assert_eq!(
            std::fs::read(new.join("settings.json")).unwrap(),
            b"{\"theme\":\"dark\"}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
