//! Running the engines and collecting results (status, timing, counters, waveforms).

use crate::case::Case;
use crate::dialect::{self, Mode};
use crate::wave::{self, Signals};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const ALL_ENGINES: [&str; 5] = ["tspice", "ltspice", "ngspice", "qspice", "xyce"];

/// Engines that are scored but do not vote in the leave-one-out reference consensus and get
/// no reference (tight) runs: QSPICE was added after the reference set was established, and
/// its Wine runs are slow. It is graded against the truth or the other engines' consensus.
pub const SCORE_ONLY: [&str; 1] = ["qspice"];

/// Engines run through Wine (x86-64 under Rosetta 2): timed by their own elapsed time,
/// reference runs in the small Wine pool.
pub fn is_wine(engine: &str) -> bool {
    matches!(engine, "ltspice" | "qspice")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    /// The engine reported a time-step-too-small / convergence abort.
    Timestep,
    /// Any other error (nonzero exit, missing output, parse error).
    Fail,
    Timeout,
}

impl Status {
    pub fn ok(self) -> bool {
        self == Status::Ok
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub engine: String,
    pub mode: String,
    pub status: Status,
    /// The time the speed comparison uses. TurboSpice and ngspice: wall time of the whole
    /// process. LTspice: its own "Total elapsed time" from the .log (excludes the Wine and
    /// LTspice process start-up); the process wall time when the log has none.
    pub wall_s: f64,
    /// Wall time of the whole engine process as launched (LTspice: including the Wine
    /// start-up, the job copy in and out of the bottle and Rosetta translation).
    #[serde(default)]
    pub proc_s: Option<f64>,
    /// 1-minute load average of the machine when the run started (timed runs only).
    #[serde(default)]
    pub load1: Option<f64>,
    /// The engine's own reported analysis time, when it prints one.
    pub engine_s: Option<f64>,
    pub points: usize,
    pub iterations: Option<u64>,
    pub message: String,
    pub signals: Signals,
}

#[derive(Debug, Clone)]
pub struct EngineInfo {
    pub name: String,
    pub available: bool,
    pub version: String,
    /// Slow-down of this engine's code from running emulated (LTspice: x86-64 under
    /// Rosetta 2), from the calibration (docs/bench/CALIBRATION.json); 1 when native.
    pub emulation: Option<f64>,
    pub note: String,
}

pub struct Ctx {
    pub tspice: PathBuf,
    pub work: PathBuf,
    /// Checkout holding the local oracles (`re/scripts/*-run` and the ignored `re/runtime`).
    /// Usually `root`; a worktree points it at the main checkout (`--oracle-root`).
    pub oracle: PathBuf,
}

impl Ctx {
    pub fn ltspice_script(&self) -> PathBuf {
        self.oracle.join("re/scripts/ltspice-run")
    }
    pub fn qspice_script(&self) -> PathBuf {
        self.oracle.join("re/scripts/qspice-run")
    }
}

fn which(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(bin))
        .find(|p| p.is_file())
}

pub fn detect(ctx: &Ctx, name: &str) -> EngineInfo {
    let mut info = EngineInfo {
        name: name.into(),
        available: false,
        version: String::new(),
        emulation: None,
        note: String::new(),
    };
    match name {
        "tspice" => {
            info.available = ctx.tspice.is_file();
            if let Ok(o) = Command::new(&ctx.tspice).arg("--version").output() {
                info.version = String::from_utf8_lossy(&o.stdout).trim().to_string();
            }
            if !info.available {
                info.note = format!(
                    "{} not built (cargo build --release -p tspice-cli)",
                    ctx.tspice.display()
                );
            }
        }
        "ltspice" => {
            let rt = ctx.oracle.join("re/runtime");
            info.available = ctx.ltspice_script().is_file() && rt.is_dir();
            info.version = "LTspice 26.1.1 (Wine/CrossOver)".into();
            if !info.available {
                info.note = "re/runtime (local LTspice oracle) not present".into();
            }
        }
        "ngspice" => {
            if let Some(p) = which("ngspice") {
                info.available = true;
                if let Ok(o) = Command::new(p).arg("--version").output() {
                    let s = String::from_utf8_lossy(&o.stdout);
                    info.version = s
                        .lines()
                        .find(|l| l.contains("ngspice-"))
                        .map(|l| l.trim_matches(|c| c == '*' || c == ' ').to_string())
                        .unwrap_or_default();
                }
            } else {
                info.note = "ngspice not on PATH (brew install ngspice)".into();
            }
        }
        "qspice" => {
            let exe = ctx
                .oracle
                .join("re/runtime/qspice-bottle/drive_c/users/crossover/QSPICE/QSPICE64.exe");
            info.available = ctx.qspice_script().is_file() && exe.is_file();
            info.version = "QSPICE64 (Wine/CrossOver)".into();
            if !info.available {
                info.note = "re/runtime/qspice-bottle (local QSPICE oracle) not present".into();
            }
        }
        "xyce" => {
            info.available = false;
            info.note = if which("Xyce").is_some() {
                "Xyce found but no adapter yet".into()
            } else {
                "not installable here: no Homebrew/conda package for macOS arm64; a source build needs Trilinos".into()
            };
        }
        _ => info.note = "unknown engine".into(),
    }
    info
}

/// Run a child with a timeout; returns (exit ok, stdout, stderr, wall, timed_out).
fn run_child(mut cmd: Command, timeout: f64) -> Result<(bool, String, String, f64, bool)> {
    let out_path =
        std::env::temp_dir().join(format!("tsb_{}_{}.out", std::process::id(), rand_u64()));
    let err_path = out_path.with_extension("err");
    cmd.stdout(Stdio::from(std::fs::File::create(&out_path)?));
    cmd.stderr(Stdio::from(std::fs::File::create(&err_path)?));
    cmd.stdin(Stdio::null());
    let t0 = Instant::now();
    let mut child = cmd.spawn().context("spawning engine")?;
    let mut timed_out = false;
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break Some(s);
        }
        if t0.elapsed().as_secs_f64() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            timed_out = true;
            break None;
        }
        std::thread::sleep(Duration::from_millis(2));
    };
    let wall = t0.elapsed().as_secs_f64();
    let stdout =
        String::from_utf8_lossy(&std::fs::read(&out_path).unwrap_or_default()).into_owned();
    let stderr =
        String::from_utf8_lossy(&std::fs::read(&err_path).unwrap_or_default()).into_owned();
    let _ = std::fs::remove_file(&out_path);
    let _ = std::fs::remove_file(&err_path);
    Ok((
        status.is_some_and(|s| s.success()),
        stdout,
        stderr,
        wall,
        timed_out,
    ))
}

/// The machine's 1-minute load average (macOS `vm.loadavg`, else /proc/loadavg).
pub fn load_average() -> Option<f64> {
    let text = Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .filter(|t| !t.trim().is_empty())
        .or_else(|| std::fs::read_to_string("/proc/loadavg").ok())?;
    text.split_whitespace().find_map(|t| t.parse::<f64>().ok())
}

fn rand_u64() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(Instant::now().elapsed().as_nanos());
    h.finish()
}

fn read_log(path: &Path) -> String {
    let b = std::fs::read(path).unwrap_or_default();
    if b.len() > 1 && b[1] == 0 {
        let u: Vec<u16> = b
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(&b).into_owned()
    }
}

fn grab_f64(text: &str, key: &str) -> Option<f64> {
    let i = text.find(key)?;
    text[i + key.len()..]
        .split_whitespace()
        .next()?
        .trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()
}

fn timestep_like(text: &str) -> bool {
    let l = text.to_ascii_lowercase();
    l.contains("time step too small")
        || l.contains("timestep too small")
        || l.contains("convergence failed")
        || l.contains("gmin stepping failed")
        || l.contains("source stepping failed")
        || l.contains("singular matrix")
        || l.contains("iteration limit")
        || l.contains("no convergence")
}

/// The LTspice log without the operating-point fallbacks that were recovered from: LTspice logs
/// "Direct Newton iteration failed", "Gmin stepping failed", "Source stepping failed" and
/// then, often, "Source stepping succeeded in finding the operating point" or "Pseudo
/// Transient succeeded". Those runs are fine and must not count as failures.
fn ltspice_unrecovered(log: &str) -> String {
    let recovered = log.contains("succeeded in finding the operating point")
        || log.contains("Pseudo Transient succeeded");
    if !recovered {
        return log.to_string();
    }
    log.lines()
        .filter(|l| {
            let l = l.to_ascii_lowercase();
            !(l.contains("direct newton iteration failed")
                || l.contains("gmin stepping failed")
                || l.contains("source stepping failed")
                || l.contains("could not converge to dc"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn first_error_lines(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| {
            let l = l.to_ascii_lowercase();
            l.contains("error")
                || l.contains("too small")
                || l.contains("fail")
                || l.contains("singular")
                || l.contains("unknown")
                || l.contains("abort")
        })
        .take(3)
        .collect();
    lines.join(" | ").chars().take(300).collect()
}

/// Run one engine on one case in one mode.
pub fn run(
    ctx: &Ctx,
    info: &EngineInfo,
    case: &Case,
    mode: Mode,
    timeout: f64,
) -> Result<RunResult> {
    let net = dialect::translate(&info.name, mode, case);
    let dir = ctx
        .work
        .join(&info.name)
        .join(format!("{}__{}", case.name(), mode.name()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let stem = format!("{}__{}", case.name(), mode.name());
    let cir = dir.join(format!("{stem}.cir"));
    std::fs::write(&cir, &net)?;
    let wanted = case.needed_signals();
    let mut r = RunResult {
        engine: info.name.clone(),
        mode: mode.name().into(),
        status: Status::Fail,
        wall_s: 0.0,
        proc_s: None,
        load1: mode.timed().then(load_average).flatten(),
        engine_s: None,
        points: 0,
        iterations: None,
        message: String::new(),
        signals: Signals::new(),
    };
    match info.name.as_str() {
        "tspice" => {
            let mut cmd = Command::new(&ctx.tspice);
            cmd.args([
                "run",
                "--json",
                "--no-store",
                "--no-ltspice-lib",
                "--timeout",
            ])
            .arg(format!("{}", timeout.ceil()))
            .arg(&cir)
            .env("TSPICE_STATS", "1");
            let (ok, stdout, stderr, wall, to) = run_child(cmd, timeout + 10.0)?;
            r.wall_s = wall;
            r.proc_s = Some(wall);
            let js: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
            r.engine_s = js
                .pointer("/timing/simulate_ms")
                .and_then(|v| v.as_f64())
                .map(|ms| ms / 1e3);
            r.points = js.get("points").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let iters: u64 = stderr
                .lines()
                .filter_map(|l| {
                    let i = l.find(" Newton iterations")?;
                    l[..i]
                        .rsplit(|c: char| !c.is_ascii_digit())
                        .next()?
                        .parse::<u64>()
                        .ok()
                })
                .sum();
            r.iterations = (iters > 0).then_some(iters);
            let raw = dir.join(format!("{stem}.raw"));
            let diag = js
                .get("diagnostics")
                .map(|d| d.to_string())
                .unwrap_or_default();
            let all = format!("{stdout}\n{stderr}");
            let cancelled = js.get("status").and_then(|s| s.as_str()) == Some("timeout")
                || stdout.contains("\"stopped\"")
                || stdout.contains("cancelled");
            if to || cancelled {
                r.status = Status::Timeout;
                r.message = "timeout".into();
            } else if ok && raw.is_file() {
                r.status = Status::Ok;
            } else {
                r.status = if timestep_like(&all) {
                    Status::Timestep
                } else {
                    Status::Fail
                };
                r.message = format!(
                    "{} {}",
                    first_error_lines(&all),
                    diag.chars().take(200).collect::<String>()
                );
            }
            if raw.is_file() {
                match wave::read_lt_raw(&raw, &wanted) {
                    Ok((s, _)) => r.signals = s,
                    Err(e) if r.status.ok() => {
                        r.status = Status::Fail;
                        r.message = format!("raw: {e}");
                    }
                    Err(_) => {}
                }
            }
        }
        "ltspice" => {
            let mut cmd = Command::new(ctx.ltspice_script());
            cmd.arg(&cir)
                .env("LTSPICE_TIMEOUT", format!("{}", timeout.ceil() as u64));
            let (_ok, _so, _se, wall, to) = run_child(cmd, timeout + 30.0)?;
            if to || wall > timeout {
                kill_wine_job(&format!("{stem}.cir"));
            }
            r.proc_s = Some(wall);
            let log = read_log(&dir.join(format!("{stem}.log")));
            r.engine_s = grab_f64(&log, "Total elapsed time:");
            r.iterations = grab_f64(&log, "Total iterations:").map(|v| v as u64);
            // LTspice's own clock: no Wine start-up, no copying in and out of the bottle.
            r.wall_s = r.engine_s.unwrap_or(wall);
            let raw = dir.join(format!("{stem}.raw"));
            let log_fatal = ltspice_unrecovered(&log);
            let fatal =
                timestep_like(&log_fatal) || log_fatal.to_ascii_lowercase().contains("error");
            // A run that LTspice finished always logs its elapsed time; without it the .raw is
            // partial (the oracle script's alarm stopped LTspice).
            let finished = log.contains("Total elapsed time");
            if to || (!finished && wall >= timeout) {
                r.status = Status::Timeout;
                r.message = "timeout".into();
            } else if raw.is_file() && !fatal && finished {
                r.status = Status::Ok;
            } else {
                r.status = if timestep_like(&log_fatal) {
                    Status::Timestep
                } else {
                    Status::Fail
                };
                r.message = first_error_lines(&log_fatal);
                if r.message.is_empty() {
                    r.message = "no .raw written".into();
                }
            }
            if raw.is_file() {
                match wave::read_lt_raw(&raw, &wanted) {
                    Ok((s, pts)) => {
                        r.signals = s;
                        r.points = pts;
                    }
                    Err(e) if r.status.ok() => {
                        r.status = Status::Fail;
                        r.message = format!("raw: {e}");
                    }
                    Err(_) => {}
                }
            }
        }
        "ngspice" => {
            let raw = dir.join("out.raw");
            let mut cmd = Command::new("ngspice");
            cmd.arg("-b")
                .arg("-r")
                .arg(&raw)
                .arg(&cir)
                .current_dir(&dir);
            let (ok, stdout, stderr, wall, to) = run_child(cmd, timeout)?;
            r.wall_s = wall;
            r.proc_s = Some(wall);
            let all = format!("{stdout}\n{stderr}");
            r.engine_s = grab_f64(&all, "Total analysis time (seconds) =");
            r.iterations = grab_f64(&all, "Total iterations =").map(|v| v as u64);
            let aborted = all.contains("simulation(s) aborted")
                || all.contains("run simulation(s) aborted")
                || all.to_ascii_lowercase().contains("timestep too small")
                || all.contains("Error:");
            if to {
                r.status = Status::Timeout;
                r.message = "timeout".into();
            } else if ok && raw.is_file() && !aborted {
                r.status = Status::Ok;
            } else {
                r.status = if timestep_like(&all) {
                    Status::Timestep
                } else {
                    Status::Fail
                };
                r.message = first_error_lines(&all);
            }
            if raw.is_file() {
                match wave::read_ngspice_raw(&raw, &wanted) {
                    Ok((s, pts)) => {
                        r.signals = s;
                        r.points = pts;
                    }
                    Err(e) if r.status.ok() => {
                        r.status = Status::Fail;
                        r.message = format!("raw: {e}");
                    }
                    Err(_) => {}
                }
            }
        }
        "qspice" => {
            let mut cmd = Command::new(ctx.qspice_script());
            cmd.arg(&cir)
                .env("QSPICE_TIMEOUT", format!("{}", timeout.ceil() as u64))
                .env("QSPICE_NO_POST", "1");
            let (_ok, _so, se, wall, to) = run_child(cmd, timeout + 30.0)?;
            if to || wall > timeout {
                kill_wine_job(&format!("{stem}.cir"));
            }
            r.proc_s = Some(wall);
            let log = read_log(&dir.join(format!("{stem}.log")));
            r.engine_s = grab_f64(&log, "Total elapsed time:");
            // QSPICE's own clock, like LTspice's: no Wine start-up or bottle copies.
            r.wall_s = r.engine_s.unwrap_or(wall);
            let raw = dir.join(format!("{stem}.qraw"));
            let finished = log.contains("Total elapsed time");
            let fatal = log.contains("Fatal error") || timestep_like(&log);
            if to || se.contains("timed out") || (!finished && wall >= timeout) {
                r.status = Status::Timeout;
                r.message = "timeout".into();
            } else if raw.is_file() && finished && !fatal {
                r.status = Status::Ok;
            } else {
                r.status = if timestep_like(&log) {
                    Status::Timestep
                } else {
                    Status::Fail
                };
                r.message = first_error_lines(&log);
                if r.message.is_empty() {
                    r.message = if raw.is_file() {
                        "no elapsed time in log".into()
                    } else {
                        "no .qraw written".into()
                    };
                }
            }
            if raw.is_file() {
                match wave::read_qspice_raw(&raw, &wanted) {
                    Ok((s, pts)) => {
                        r.signals = s;
                        r.points = pts;
                    }
                    Err(e) if r.status.ok() => {
                        r.status = Status::Fail;
                        r.message = format!("qraw: {e}");
                    }
                    Err(_) => {}
                }
            }
        }
        other => anyhow::bail!("engine {other} has no runner"),
    }
    if r.status.ok() {
        let missing: Vec<&String> = wanted
            .iter()
            .filter(|w| !r.signals.contains_key(*w))
            .collect();
        if !missing.is_empty() {
            r.status = Status::Fail;
            r.message = format!("missing signals {missing:?}");
        }
    }
    if r.status.ok() {
        let _ = std::fs::remove_dir_all(&dir);
    }
    Ok(r)
}

/// `ltspice-run`'s alarm only stops the Wine launcher; the LTspice.exe process for that job
/// keeps running. Kill it by its (unique) netlist name. Never `pkill -f LTspice.exe`: that
/// also matches other processes that name the executable.
fn kill_wine_job(file: &str) {
    let Ok(o) = Command::new("ps").args(["-axo", "pid=,command="]).output() else {
        return;
    };
    for line in String::from_utf8_lossy(&o.stdout).lines() {
        let l = line.trim();
        if l.contains("C:\\work\\job_")
            && l.ends_with(file)
            && let Some(pid) = l.split_whitespace().next()
        {
            let _ = Command::new("kill").arg(pid).status();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovered_operating_point_is_not_a_failure() {
        let log = "Direct Newton iteration failed to find operating point.\nStarting Gmin stepping\n\
                   Gmin stepping failed to find operating point.\n\
                   Source stepping succeeded in finding the operating point.\nTotal elapsed time: 0.161 seconds.\n";
        assert!(!timestep_like(&ltspice_unrecovered(log)));
        let pseudo = "Gmin stepping failed to find operating point.\nSource stepping failed to find operating point.\n\
                      Pseudo Transient succeeded in finding the operating point at 475.127 ms\n";
        assert!(!timestep_like(&ltspice_unrecovered(pseudo)));
        let bad = "Direct Newton iteration failed to find operating point.\nGmin stepping failed to find operating point.\n";
        assert!(timestep_like(&ltspice_unrecovered(bad)));
    }

    #[test]
    fn elapsed_time_parsed() {
        let log = "Total elapsed time: 0.360 seconds.\nTotal iterations: 2099\n";
        assert_eq!(grab_f64(log, "Total elapsed time:"), Some(0.36));
        assert_eq!(grab_f64(log, "Total iterations:"), Some(2099.0));
    }
}
