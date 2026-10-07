//! Thin Tauri glue: file access, dialogs, the engine dispatcher
//! (`tspice_app_core::call`, including in-process simulation through
//! tspice-session) and the optional external simulator used for A/B
//! comparison. The TypeScript side reaches these only through
//! `app/src/bridge/tauri.ts`.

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
}

#[tauri::command]
fn read_file(path: String) -> Result<Response, String> {
    std::fs::read(&path)
        .map(Response::new)
        .map_err(|e| format!("{path}: {e}"))
}

#[tauri::command]
fn write_file(path: String, data: Vec<u8>) -> Result<(), String> {
    std::fs::write(&path, data).map_err(|e| format!("{path}: {e}"))
}

#[tauri::command]
fn file_exists(path: String) -> bool {
    Path::new(&path).exists()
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
    let dev = dev_tree();
    if let Some(d) = &dev {
        cands.push(d.join("re/extract/lib/lib"));
    }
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
}

fn existing(p: PathBuf) -> Option<String> {
    p.exists().then(|| p.to_string_lossy().into_owned())
}

/// Run a simulation by shelling out to an external simulator command.
/// TEMPORARY until tspice-sim/tspice-session provide in-process jobs.
#[tauri::command]
async fn run_simulation(
    state: State<'_, AppState>,
    path: String,
    command: String,
    args: Vec<String>,
) -> Result<SimResult, String> {
    if command.trim().is_empty() {
        return Err("No simulator command configured (Settings → Simulator).".into());
    }
    let input = PathBuf::from(&path);
    let raw = input.with_extension("raw");
    let started = Instant::now();
    // Remove stale results so we never show a previous run's data.
    let _ = std::fs::remove_file(&raw);
    let child = Command::new(&command)
        .args(&args)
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
    let log_path = input.with_extension("log");
    let log = std::fs::read(&log_path)
        .ok()
        .map(|b| tspice_app_core::decode_log(&b));
    Ok(SimResult {
        ok: output.status.success() && raw.exists(),
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        raw_path: existing(raw),
        op_raw_path: existing(input.with_extension("op.raw")),
        log_path: existing(log_path),
        log,
        elapsed_ms: started.elapsed().as_millis(),
    })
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
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .setup(|app| {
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
            default_paths,
            engine,
            wave_open,
            run_simulation,
            stop_simulation
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
