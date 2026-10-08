//! Output bookkeeping around an external simulator run (LTspice), which
//! always writes `<stem>.raw`, `.op.raw`, `.log`, `.db`, `.net` and
//! `.fra_<name>.raw` next to its input.
//!
//! - [`prepare`] removes stale results so a failed run never shows old data.
//!   With an output folder ("Compare with LTspice"), it also stashes the
//!   built-in engine's results that the external run would overwrite.
//! - [`collect`] finds what the run wrote. With an output folder, it moves
//!   those files there and puts the stashed files back.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ExternalArgs {
    pub path: String,
    /// Move the external run's outputs into this folder (created if needed).
    #[serde(default)]
    pub out_dir: Option<String>,
}

#[derive(Serialize, Default, Debug)]
pub struct ExternalOutputs {
    pub raw_path: Option<String>,
    pub op_raw_path: Option<String>,
    pub log_path: Option<String>,
    /// Other result files, e.g. the `.fra` Bode data `<stem>.fra_1.raw`.
    pub extra_raw_paths: Vec<String>,
}

const STASH: &str = ".tspice-stash";

fn stem_of(input: &Path) -> String {
    input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Is `name` one of the files an external run of `stem` writes?
fn is_output(name: &str, stem: &str, input_ext: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let s = format!("{}.", stem.to_ascii_lowercase());
    let Some(rest) = n.strip_prefix(&s) else {
        return false;
    };
    match rest {
        "raw" | "op.raw" | "log" | "db" => true,
        // The netlist LTspice writes for a schematic; never the input itself.
        "net" => !input_ext.eq_ignore_ascii_case("net"),
        r => r.starts_with("fra_") && r.ends_with(".raw") && !r.contains('/'),
    }
}

/// Output files of `input` currently present in `dir`.
fn outputs_in(dir: &Path, input: &Path) -> Vec<PathBuf> {
    let stem = stem_of(input);
    let ext = input
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter(|e| is_output(&e.file_name().to_string_lossy(), &stem, &ext))
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

fn source_dir(input: &Path) -> PathBuf {
    input
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn stash_dir(input: &Path) -> PathBuf {
    source_dir(input).join(format!("{}{STASH}", stem_of(input)))
}

fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    std::fs::remove_file(from)
}

/// Before the external run.
pub fn prepare(a: &ExternalArgs) -> Result<(), String> {
    let input = PathBuf::from(&a.path);
    let dir = source_dir(&input);
    match &a.out_dir {
        None => {
            // Stale results would be shown if the run fails to write new ones.
            for p in outputs_in(&dir, &input) {
                let name = p.file_name().unwrap_or_default().to_string_lossy();
                if !name.to_ascii_lowercase().ends_with(".net") {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
        Some(out) => {
            let out = PathBuf::from(out);
            std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
            for p in outputs_in(&out, &input) {
                let _ = std::fs::remove_file(&p);
            }
            // Keep the built-in engine's results: the external run would overwrite them.
            let stash = stash_dir(&input);
            restore(&input); // a previous interrupted compare
            std::fs::create_dir_all(&stash).map_err(|e| format!("{}: {e}", stash.display()))?;
            for p in outputs_in(&dir, &input) {
                let to = stash.join(p.file_name().unwrap_or_default());
                move_file(&p, &to).map_err(|e| format!("{}: {e}", p.display()))?;
            }
        }
    }
    Ok(())
}

/// Put stashed files back (replacing whatever the external run wrote).
fn restore(input: &Path) {
    let stash = stash_dir(input);
    let Ok(rd) = std::fs::read_dir(&stash) else {
        return;
    };
    let dir = source_dir(input);
    for e in rd.flatten() {
        let _ = move_file(&e.path(), &dir.join(e.file_name()));
    }
    let _ = std::fs::remove_dir(&stash);
}

/// After the external run (also after it fails or is stopped).
pub fn collect(a: &ExternalArgs) -> Result<ExternalOutputs, String> {
    let input = PathBuf::from(&a.path);
    let dir = source_dir(&input);
    let target = match &a.out_dir {
        None => dir.clone(),
        Some(out) => {
            let out = PathBuf::from(out);
            for p in outputs_in(&dir, &input) {
                let to = out.join(p.file_name().unwrap_or_default());
                move_file(&p, &to).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            restore(&input);
            out
        }
    };
    let stem = stem_of(&input);
    let at = |ext: &str| {
        let p = target.join(format!("{stem}.{ext}"));
        p.exists().then(|| p.to_string_lossy().into_owned())
    };
    let extra_raw_paths = outputs_in(&target, &input)
        .into_iter()
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().to_ascii_lowercase().contains(".fra_"))
                .unwrap_or(false)
        })
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    Ok(ExternalOutputs {
        raw_path: at("raw"),
        op_raw_path: at("op.raw"),
        log_path: at("log"),
        extra_raw_paths,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-ext-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn recognises_outputs() {
        assert!(is_output("RC.raw", "rc", "asc"));
        assert!(is_output("rc.op.raw", "rc", "asc"));
        assert!(is_output("rc.fra_1.raw", "rc", "asc"));
        assert!(is_output("rc.net", "rc", "asc"));
        assert!(!is_output("rc.net", "rc", "net"));
        assert!(!is_output("rc.asc", "rc", "asc"));
        assert!(!is_output("rc2.raw", "rc", "asc"));
        assert!(!is_output("rc.raw.bak", "rc", "asc"));
    }

    #[test]
    fn plain_run_clears_stale_results_and_finds_fra() {
        let d = tmp("plain");
        let input = d.join("c.asc");
        std::fs::write(&input, "x").unwrap();
        std::fs::write(d.join("c.raw"), "old").unwrap();
        std::fs::write(d.join("c.fra_1.raw"), "old").unwrap();
        let a = ExternalArgs {
            path: input.to_string_lossy().into(),
            out_dir: None,
        };
        prepare(&a).unwrap();
        assert!(!d.join("c.raw").exists() && !d.join("c.fra_1.raw").exists());
        // the "run"
        std::fs::write(d.join("c.raw"), "new").unwrap();
        std::fs::write(d.join("c.fra_2.raw"), "new").unwrap();
        let o = collect(&a).unwrap();
        assert!(o.raw_path.unwrap().ends_with("c.raw"));
        assert_eq!(o.extra_raw_paths.len(), 1);
        assert!(o.op_raw_path.is_none());
    }

    #[test]
    fn compare_run_goes_to_its_folder_and_keeps_ours() {
        let d = tmp("cmp");
        let input = d.join("c.asc");
        let out = d.join("ltspice-compare");
        std::fs::write(&input, "x").unwrap();
        std::fs::write(d.join("c.raw"), "ours").unwrap();
        std::fs::write(d.join("c.log"), "our log").unwrap();
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("c.op.raw"), "stale").unwrap();
        let a = ExternalArgs {
            path: input.to_string_lossy().into(),
            out_dir: Some(out.to_string_lossy().into()),
        };
        prepare(&a).unwrap();
        assert!(
            !out.join("c.op.raw").exists(),
            "stale compare output removed"
        );
        assert!(!d.join("c.raw").exists(), "ours stashed");
        // the external "run"
        std::fs::write(d.join("c.raw"), "theirs").unwrap();
        std::fs::write(d.join("c.log"), "their log").unwrap();
        std::fs::write(d.join("c.net"), "their net").unwrap();
        let o = collect(&a).unwrap();
        assert_eq!(
            std::fs::read_to_string(out.join("c.raw")).unwrap(),
            "theirs"
        );
        assert_eq!(
            std::fs::read_to_string(out.join("c.net")).unwrap(),
            "their net"
        );
        assert_eq!(std::fs::read_to_string(d.join("c.raw")).unwrap(), "ours");
        assert_eq!(std::fs::read_to_string(d.join("c.log")).unwrap(), "our log");
        assert!(!d.join("c.net").exists());
        assert!(!stash_dir(&input).exists());
        assert!(o.raw_path.unwrap().starts_with(&*out.to_string_lossy()));
        assert!(o.log_path.is_some());
    }
}
