//! Help › Connect AI Assistant (src/app/help/ConnectAi.tsx): the command MCP
//! clients run to reach TurboSpice, whether each client has it, and adding it
//! to the clients whose config files are safe to edit (Claude Desktop, Codex).
//! Claude Code rewrites its own config while it runs, so it gets a command to
//! paste instead.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

/// TurboSpice's name in every client's server list.
pub const SERVER: &str = "turbospice";

/// The bundled `tspice` command-line tool: next to the app's executable on
/// every platform (Contents/MacOS, the install folder, /usr/bin).
pub fn sidecar() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("the app's folder is unknown")?;
    Ok(dir.join(if cfg!(windows) {
        "tspice.exe"
    } else {
        "tspice"
    }))
}

/// A command for a GUI process to run without flashing a console on Windows.
fn quiet(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct McpCommand {
    /// "mac", "windows" or "linux".
    pub os: &'static str,
    pub command: String,
    pub args: Vec<String>,
    /// What `tspice --version` answered.
    pub version: Option<String>,
    /// Why the command can't be used.
    pub error: Option<String>,
    /// The app runs from somewhere that won't last (a disk image, Downloads,
    /// macOS's quarantine copy), so the path will stop working.
    pub transient: bool,
}

fn os() -> &'static str {
    if cfg!(target_os = "macos") {
        "mac"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}

/// A path that won't last: run from Downloads, a disk image, macOS's
/// quarantine copy, or (outside `$APPIMAGE`) an AppImage's mount.
pub fn transient(path: &str) -> bool {
    let p = path.replace('\\', "/");
    p.contains("/AppTranslocation/")
        || p.starts_with("/Volumes/")
        || p.contains("/Downloads/")
        || p.contains("/tmp/.mount_")
}

#[tauri::command]
pub async fn mcp_command() -> McpCommand {
    tauri::async_runtime::spawn_blocking(resolve_command)
        .await
        .unwrap_or_else(|e| McpCommand {
            os: os(),
            command: "tspice".into(),
            args: vec!["mcp".into()],
            version: None,
            error: Some(e.to_string()),
            transient: false,
        })
}

fn resolve_command() -> McpCommand {
    let side = sidecar();
    // An AppImage mounts itself somewhere new on every launch, so clients run
    // the AppImage itself, which hands `mcp` on to the sidecar (main.rs).
    let appimage = if cfg!(target_os = "linux") {
        std::env::var_os("APPIMAGE").map(PathBuf::from)
    } else {
        None
    };
    let mut out = McpCommand {
        os: os(),
        command: "tspice".into(),
        args: vec!["mcp".into()],
        version: None,
        error: None,
        transient: false,
    };
    match &side {
        Ok(s) if s.is_file() => match quiet(s).arg("--version").output() {
            Ok(o) if o.status.success() => {
                out.version = Some(
                    String::from_utf8_lossy(&o.stdout)
                        .trim()
                        .trim_start_matches("tspice ")
                        .to_string(),
                )
            }
            Ok(o) => {
                out.error = Some(format!(
                    "{} --version failed: {}",
                    s.display(),
                    String::from_utf8_lossy(&o.stderr).trim()
                ))
            }
            Err(e) => out.error = Some(format!("{} doesn't run: {e}", s.display())),
        },
        Ok(s) => out.error = Some(format!("{} is missing", s.display())),
        Err(e) => out.error = Some(e.clone()),
    }
    if let Some(a) = appimage {
        out.command = a.to_string_lossy().into_owned();
    } else if let Ok(s) = side {
        out.command = s.to_string_lossy().into_owned();
    }
    out.transient = transient(&out.command);
    out
}

// ---------------------------------------------------------------- clients

/// TurboSpice's entry in a client's config.
#[derive(Serialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum EntryState {
    /// No entry.
    Missing,
    /// It runs this app's command.
    Current,
    /// It runs some other command (an older install, a moved app).
    Outdated,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientStatus {
    pub id: &'static str,
    /// The client looks installed (its config folder exists).
    pub present: bool,
    pub state: EntryState,
    /// The config files read (and written by Add).
    pub files: Vec<String>,
    /// A config file couldn't be read.
    pub error: Option<String>,
}

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

/// Claude Desktop's config folders. On Windows the Microsoft Store (MSIX)
/// build reads a copy under its package folder rather than %APPDATA%\Claude,
/// so both count when they exist.
fn claude_desktop_dirs() -> Vec<PathBuf> {
    let mut dirs_found = Vec::new();
    let documented = if cfg!(target_os = "macos") {
        home().join("Library/Application Support/Claude")
    } else {
        dirs::config_dir().unwrap_or_default().join("Claude")
    };
    dirs_found.push(documented);
    #[cfg(windows)]
    if let Some(local) = dirs::data_local_dir()
        && let Ok(entries) = std::fs::read_dir(local.join("Packages"))
    {
        for e in entries.flatten() {
            if e.file_name().to_string_lossy().starts_with("Claude_") {
                dirs_found.push(e.path().join("LocalCache/Roaming/Claude"));
            }
        }
    }
    dirs_found
}

fn codex_file() -> PathBuf {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".codex"))
        .join("config.toml")
}

fn claude_code_file() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(home)
        .join(".claude.json")
}

/// A server entry: its command and arguments.
type Entry = (String, Vec<String>);

fn state_of(entry: Option<Entry>, command: &str) -> EntryState {
    match entry {
        None => EntryState::Missing,
        Some((c, a)) if c == command && a == ["mcp"] => EntryState::Current,
        Some(_) => EntryState::Outdated,
    }
}

/// `mcpServers.turbospice` in a JSON config (Claude Desktop, Claude Code).
fn json_entry(path: &Path) -> Result<Option<Entry>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    if text.trim().is_empty() {
        return Ok(None);
    }
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("{} isn't valid JSON: {e}", path.display()))?;
    Ok(v.get("mcpServers").and_then(|s| s.get(SERVER)).map(|e| {
        let command = e
            .get("command")
            .and_then(|c| c.as_str())
            .unwrap_or_default()
            .to_string();
        let args = e
            .get("args")
            .and_then(|a| a.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        (command, args)
    }))
}

/// `[mcp_servers.turbospice]` in Codex's config.toml.
fn toml_entry(path: &Path) -> Result<Option<Entry>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let doc: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e| format!("{} isn't valid TOML: {e}", path.display()))?;
    Ok(doc.get("mcp_servers").and_then(|s| s.get(SERVER)).map(|e| {
        let command = e
            .get("command")
            .and_then(|c| c.as_str())
            .unwrap_or_default()
            .to_string();
        let args = e
            .get("args")
            .and_then(|a| a.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        (command, args)
    }))
}

fn status(
    id: &'static str,
    files: &[PathBuf],
    present: bool,
    read: fn(&Path) -> Result<Option<Entry>, String>,
    command: &str,
) -> ClientStatus {
    let mut states = Vec::new();
    let mut error = None;
    for f in files {
        match read(f) {
            Ok(e) => states.push(state_of(e, command)),
            Err(e) => error = Some(e),
        }
    }
    // Every copy must be current (Claude Desktop on Windows may have two).
    let state = if states.iter().all(|s| *s == EntryState::Missing) {
        EntryState::Missing
    } else if states.iter().all(|s| *s == EntryState::Current) {
        EntryState::Current
    } else {
        EntryState::Outdated
    };
    ClientStatus {
        id,
        present,
        state,
        files: files
            .iter()
            .map(|f| f.to_string_lossy().into_owned())
            .collect(),
        error,
    }
}

fn claude_desktop_files() -> (Vec<PathBuf>, bool) {
    let dirs_all = claude_desktop_dirs();
    let present: Vec<PathBuf> = dirs_all
        .iter()
        .filter(|d| d.is_dir())
        .map(|d| d.join("claude_desktop_config.json"))
        .collect();
    if present.is_empty() {
        (vec![dirs_all[0].join("claude_desktop_config.json")], false)
    } else {
        (present, true)
    }
}

#[tauri::command]
pub fn mcp_client_status(command: String) -> Vec<ClientStatus> {
    let (desktop, desktop_present) = claude_desktop_files();
    let codex = codex_file();
    let code = claude_code_file();
    vec![
        status(
            "claude-code",
            std::slice::from_ref(&code),
            code.is_file(),
            json_entry,
            &command,
        ),
        status(
            "claude-desktop",
            &desktop,
            desktop_present,
            json_entry,
            &command,
        ),
        status(
            "codex",
            std::slice::from_ref(&codex),
            codex.parent().is_some_and(|d| d.is_dir()),
            toml_entry,
            &command,
        ),
    ]
}

// ---------------------------------------------------------------- editing

/// Replace `path` with `text`: the old file is kept as `<name>.turbospice.bak`,
/// and the new one goes in through a rename, so a crash leaves one or the other.
fn replace_file(path: &Path, text: &str) -> Result<(), String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(err)?;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if path.is_file() {
        std::fs::copy(path, path.with_file_name(format!("{name}.turbospice.bak"))).map_err(err)?;
    }
    let tmp = path.with_file_name(format!(".{name}.turbospice.tmp"));
    std::fs::write(&tmp, text).map_err(err)?;
    std::fs::rename(&tmp, path).map_err(err)
}

/// Set (or with `None`, remove) `mcpServers.turbospice`, keeping everything else.
pub fn edit_json(path: &Path, entry: Option<(&str, &[&str])>) -> Result<(), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut v: serde_json::Value = if text.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(&text).map_err(|e| {
            format!(
                "{} isn't valid JSON ({e}); fix it, or set TurboSpice up by hand",
                path.display()
            )
        })?
    };
    let root = v
        .as_object_mut()
        .ok_or_else(|| format!("{} isn't a JSON object", path.display()))?;
    match entry {
        Some((command, args)) => {
            let servers = root
                .entry("mcpServers")
                .or_insert_with(|| serde_json::json!({}));
            let servers = servers
                .as_object_mut()
                .ok_or_else(|| format!("mcpServers in {} isn't an object", path.display()))?;
            servers.insert(
                SERVER.into(),
                serde_json::json!({ "command": command, "args": args }),
            );
        }
        None => {
            let Some(servers) = root.get_mut("mcpServers").and_then(|s| s.as_object_mut()) else {
                return Ok(());
            };
            if servers.shift_remove(SERVER).is_none() {
                return Ok(());
            }
        }
    }
    replace_file(
        path,
        &format!(
            "{}\n",
            serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
        ),
    )
}

/// Set (or with `None`, remove) `[mcp_servers.turbospice]`, keeping the rest
/// of the file as written (comments, order, formatting).
pub fn edit_toml(path: &Path, entry: Option<(&str, &[&str])>) -> Result<(), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e| {
        format!(
            "{} isn't valid TOML ({e}); fix it, or set TurboSpice up by hand",
            path.display()
        )
    })?;
    match entry {
        Some((command, args)) => {
            if !doc.contains_key("mcp_servers") {
                let mut t = toml_edit::Table::new();
                t.set_implicit(true);
                doc.insert("mcp_servers", toml_edit::Item::Table(t));
            }
            let servers = doc["mcp_servers"]
                .as_table_mut()
                .ok_or_else(|| format!("mcp_servers in {} isn't a table", path.display()))?;
            let mut t = toml_edit::Table::new();
            t.insert("command", toml_edit::value(command));
            t.insert(
                "args",
                toml_edit::value(args.iter().copied().collect::<toml_edit::Array>()),
            );
            servers.insert(SERVER, toml_edit::Item::Table(t));
        }
        None => {
            let Some(servers) = doc.get_mut("mcp_servers").and_then(|s| s.as_table_mut()) else {
                return Ok(());
            };
            if servers.remove(SERVER).is_none() {
                return Ok(());
            }
        }
    }
    replace_file(path, &doc.to_string())
}

/// Add TurboSpice to a client (`add`), or take it out. Returns the files changed.
#[tauri::command]
pub fn mcp_client_set(client: String, command: String, add: bool) -> Result<Vec<String>, String> {
    let args: &[&str] = &["mcp"];
    let entry = add.then_some((command.as_str(), args));
    let files = match client.as_str() {
        "claude-desktop" => {
            let (files, present) = claude_desktop_files();
            if !present && add {
                return Err("Claude Desktop isn't installed here (or hasn't been opened yet). Install it, open it once, then try again.".into());
            }
            for f in &files {
                edit_json(f, entry)?;
            }
            files
        }
        "codex" => {
            let f = codex_file();
            edit_toml(&f, entry)?;
            vec![f]
        }
        other => return Err(format!("TurboSpice can't set up {other} itself")),
    };
    Ok(files
        .iter()
        .map(|f| f.to_string_lossy().into_owned())
        .collect())
}

/// `TurboSpice mcp …` (main.rs): run the bundled CLI with these arguments,
/// sharing this process's stdin and stdout, and return its exit code.
pub fn run_cli(args: impl Iterator<Item = std::ffi::OsString>) -> i32 {
    let side = match sidecar() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("TurboSpice: {e}");
            return 1;
        }
    };
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Becomes the CLI: the MCP client talks to it directly.
        let e = Command::new(&side).args(args).exec();
        eprintln!("TurboSpice: {}: {e}", side.display());
        1
    }
    #[cfg(not(unix))]
    match Command::new(&side).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("TurboSpice: {}: {e}", side.display());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-mcpc-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn json_add_keeps_other_servers_and_order() {
        let d = tmp("json");
        let f = d.join("claude_desktop_config.json");
        std::fs::write(
            &f,
            r#"{"zeta":1,"mcpServers":{"other":{"command":"x"}},"alpha":true}"#,
        )
        .unwrap();
        edit_json(
            &f,
            Some(("/Apps/TurboSpice.app/Contents/MacOS/tspice", &["mcp"])),
        )
        .unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["zeta", "mcpServers", "alpha"]);
        assert_eq!(v["mcpServers"]["other"]["command"], "x");
        assert_eq!(v["mcpServers"][SERVER]["args"][0], "mcp");
        assert!(
            d.join("claude_desktop_config.json.turbospice.bak")
                .is_file()
        );
        assert_eq!(
            state_of(
                json_entry(&f).unwrap(),
                "/Apps/TurboSpice.app/Contents/MacOS/tspice"
            ),
            EntryState::Current
        );
        assert_eq!(
            state_of(json_entry(&f).unwrap(), "/elsewhere/tspice"),
            EntryState::Outdated
        );
        edit_json(&f, None).unwrap();
        assert_eq!(json_entry(&f).unwrap(), None);
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["other"]["command"], "x");
    }

    #[test]
    fn json_creates_a_missing_file_and_refuses_a_broken_one() {
        let d = tmp("json-new");
        let f = d.join("sub/claude_desktop_config.json");
        edit_json(
            &f,
            Some((
                "C:\\Users\\A B\\AppData\\Local\\TurboSpice\\tspice.exe",
                &["mcp"],
            )),
        )
        .unwrap();
        assert_eq!(
            json_entry(&f).unwrap().unwrap().0,
            "C:\\Users\\A B\\AppData\\Local\\TurboSpice\\tspice.exe"
        );
        std::fs::write(&f, "{ not json").unwrap();
        assert!(
            edit_json(&f, Some(("x", &["mcp"])))
                .unwrap_err()
                .contains("isn't valid JSON")
        );
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ not json");
    }

    #[test]
    fn toml_add_keeps_comments_and_other_tables() {
        let d = tmp("toml");
        let f = d.join("config.toml");
        std::fs::write(
            &f,
            "# my settings\nmodel = \"o5\"\n\n[mcp_servers.other]\ncommand = \"npx\" # keep\n",
        )
        .unwrap();
        edit_toml(&f, Some(("C:\\Program Files\\T\\tspice.exe", &["mcp"]))).unwrap();
        let text = std::fs::read_to_string(&f).unwrap();
        assert!(text.starts_with("# my settings\nmodel = \"o5\"\n"));
        assert!(text.contains("command = \"npx\" # keep"));
        assert!(text.contains("[mcp_servers.turbospice]"));
        assert!(!text.contains("[mcp_servers]\n"));
        assert_eq!(
            toml_entry(&f).unwrap().unwrap(),
            (
                "C:\\Program Files\\T\\tspice.exe".to_string(),
                vec!["mcp".to_string()]
            )
        );
        edit_toml(&f, None).unwrap();
        assert_eq!(toml_entry(&f).unwrap(), None);
        assert!(
            std::fs::read_to_string(&f)
                .unwrap()
                .contains("[mcp_servers.other]")
        );
    }

    #[test]
    fn toml_into_an_empty_file() {
        let d = tmp("toml-new");
        let f = d.join("config.toml");
        edit_toml(&f, Some(("/usr/bin/tspice", &["mcp"]))).unwrap();
        assert_eq!(
            std::fs::read_to_string(&f).unwrap(),
            "[mcp_servers.turbospice]\ncommand = \"/usr/bin/tspice\"\nargs = [\"mcp\"]\n"
        );
    }

    #[test]
    fn every_copy_must_be_current() {
        let d = tmp("copies");
        let (a, b) = (d.join("a.json"), d.join("b.json"));
        edit_json(&a, Some(("/t", &["mcp"]))).unwrap();
        assert_eq!(
            status("x", std::slice::from_ref(&a), true, json_entry, "/t").state,
            EntryState::Current
        );
        assert_eq!(
            status("x", &[a.clone(), b.clone()], true, json_entry, "/t").state,
            EntryState::Outdated
        );
        edit_json(&b, Some(("/t", &["mcp"]))).unwrap();
        assert_eq!(
            status("x", &[a, b], true, json_entry, "/t").state,
            EntryState::Current
        );
    }

    #[test]
    fn transient_locations() {
        assert!(transient(
            "/Volumes/TurboSpice/TurboSpice.app/Contents/MacOS/tspice"
        ));
        assert!(transient(
            "/private/var/folders/x/T/AppTranslocation/ABC/d/TurboSpice.app/Contents/MacOS/tspice"
        ));
        assert!(transient(
            "/Users/a/Downloads/TurboSpice.app/Contents/MacOS/tspice"
        ));
        assert!(transient("/tmp/.mount_TurboSXYZ/usr/bin/tspice"));
        assert!(!transient(
            "/Applications/TurboSpice.app/Contents/MacOS/tspice"
        ));
        assert!(!transient(
            "C:\\Users\\a\\AppData\\Local\\TurboSpice\\tspice.exe"
        ));
    }

    /// Against this computer's real Claude Desktop and Codex configs, through
    /// the same calls as the Add button: `TSPICE_LIVE_MCP=<tspice path>
    /// cargo test live_add -- --ignored`, then `live_remove`.
    #[test]
    #[ignore]
    fn live_add() {
        let cmd = std::env::var("TSPICE_LIVE_MCP").expect("TSPICE_LIVE_MCP");
        for c in ["claude-desktop", "codex"] {
            println!(
                "{c}: {:?}",
                mcp_client_set(c.into(), cmd.clone(), true).unwrap()
            );
        }
        for s in mcp_client_status(cmd) {
            println!("{s:?}");
        }
    }

    #[test]
    #[ignore]
    fn live_remove() {
        let cmd = std::env::var("TSPICE_LIVE_MCP").expect("TSPICE_LIVE_MCP");
        for c in ["claude-desktop", "codex"] {
            mcp_client_set(c.into(), cmd.clone(), false).unwrap();
        }
        for s in mcp_client_status(cmd) {
            println!("{s:?}");
        }
    }
}
