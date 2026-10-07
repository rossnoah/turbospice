//! Run control and preparation: Stop keeps partial results, Pause/Resume,
//! progress detail, analysis choice, default options and `.save` defaults,
//! `.step` sign correction and include resolution with an output folder.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tspice_session::pipeline::{self, ProgressDetail, RunControl, RunOptions, RunStatus};
use tspice_session::prep::SaveDefaults;
use tspice_session::{Session, SessionConfig};
use tspice_wave::raw;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tspice-runctl-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(path: &Path, text: &str, opts: &RunOptions, ctl: &RunControl) -> pipeline::RunOutput {
    let cfg = SessionConfig::builtin_only();
    let lib = cfg.symbol_library();
    pipeline::run(path, Some(text), &cfg, &lib, opts, ctl)
}

/// A transient long enough (many accepted points) to stop part-way.
const LONG: &str =
    "* long rc\nV1 in 0 SINE(0 1 10k)\nR1 in out 1k\nC1 out 0 10n\n.tran 0 20m 0 1u\n.end\n";

#[test]
fn stop_keeps_a_readable_partial_raw() {
    for store in [true, false] {
        let dir = tmp(&format!("stop-{store}"));
        let p = dir.join("long.cir");
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        let ctl = RunControl {
            progress: Some(Arc::new(move |pr: tspice_sim::Progress| {
                if pr.fraction >= 0.5 {
                    c2.store(true, Ordering::SeqCst);
                }
            })),
            cancel: Some(cancel),
            ..Default::default()
        };
        let opts = RunOptions {
            native_store: store,
            ..Default::default()
        };
        let out = run(&p, LONG, &opts, &ctl);
        let s = &out.summary;
        assert_eq!(s.status, RunStatus::Cancelled, "{s:?}");
        // Stopping isn't an error.
        assert!(
            !s.diagnostics.iter().any(|d| d.is_error()),
            "{:?}",
            s.diagnostics
        );
        let at = s.stopped_at.expect("stop time");
        assert!(at > 9e-3 && at < 15e-3, "stopped at {at}");
        let rawp = s.files.raw.as_ref().expect("partial .raw written");
        let back = raw::read_raw_file(rawp).unwrap().dataset;
        let t = back.runs[0].axis();
        assert!(t.len() > 100);
        assert!(
            (t.last().unwrap() - at).abs() < 1e-4,
            "{} vs {at}",
            t.last().unwrap()
        );
        assert!(back.var_index("V(out)").is_some());
        assert!(out.log.contains("stopped by the user"), "{}", out.log);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn pause_and_resume_give_the_same_raw() {
    let dir = tmp("pause");
    let a = dir.join("a.cir");
    let b = dir.join("b.cir");
    let opts = RunOptions {
        ascii: true,
        native_store: false,
        ..Default::default()
    };
    let plain = run(&a, LONG, &opts, &RunControl::default());
    assert!(plain.summary.ok());

    let pause = Arc::new(AtomicBool::new(false));
    let paused_once = Arc::new(AtomicBool::new(false));
    let (p2, once) = (pause.clone(), paused_once.clone());
    let ctl = RunControl {
        progress: Some(Arc::new(move |pr: tspice_sim::Progress| {
            if pr.fraction > 0.3 && !once.swap(true, Ordering::SeqCst) {
                p2.store(true, Ordering::SeqCst);
            }
        })),
        pause: Some(pause.clone()),
        ..Default::default()
    };
    // Resume from another thread after a while.
    let resumer = {
        let pause = pause.clone();
        let once = paused_once.clone();
        std::thread::spawn(move || {
            while !once.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
            assert!(pause.load(Ordering::SeqCst), "run should still be paused");
            pause.store(false, Ordering::SeqCst);
        })
    };
    let t0 = std::time::Instant::now();
    let paused = run(&b, LONG, &opts, &ctl);
    resumer.join().unwrap();
    assert!(paused.summary.ok(), "{:?}", paused.summary);
    assert!(t0.elapsed().as_millis() >= 150);
    let ra = raw::read_raw_file(plain.summary.files.raw.as_ref().unwrap())
        .unwrap()
        .dataset;
    let rb = raw::read_raw_file(paused.summary.files.raw.as_ref().unwrap())
        .unwrap()
        .dataset;
    assert_eq!(ra.variables, rb.variables);
    assert_eq!(ra.runs, rb.runs);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn progress_reports_step_and_total() {
    let dir = tmp("steps");
    let p = dir.join("stepped.cir");
    let text = "* stepped\nV1 in 0 PULSE(0 1 0 1u 1u 1m 2m)\nR1 in out {r}\nC1 out 0 100n\n.step param r list 1k 2k 3k 4k\n.tran 0 2m 0 1u\n.end\n";
    let seen: Arc<Mutex<Vec<ProgressDetail>>> = Arc::default();
    let s2 = seen.clone();
    let ctl = RunControl {
        detail: Some(Arc::new(move |d| s2.lock().unwrap().push(d))),
        ..Default::default()
    };
    let opts = RunOptions {
        write_files: false,
        ..Default::default()
    };
    let out = run(&p, text, &opts, &ctl);
    assert!(out.summary.ok());
    let seen = seen.lock().unwrap();
    assert!(
        seen.iter()
            .all(|d| d.steps == 4 && (1..=4).contains(&d.step))
    );
    let steps: std::collections::BTreeSet<usize> = seen.iter().map(|d| d.step).collect();
    assert_eq!(steps.into_iter().collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    assert!(seen.iter().all(|d| d.x_end == Some(2e-3)));
    // steps never go backwards
    assert!(seen.windows(2).all(|w| w[0].step <= w[1].step));

    // The same through a session job.
    let mut s = Session::new(SessionConfig::builtin_only());
    std::fs::write(&p, text).unwrap();
    let (id, _) = s.open(&p).unwrap();
    let job = s.start_run(id, &RunOptions::default()).unwrap();
    let max_step = AtomicUsize::new(0);
    let info = s
        .wait_with(job, Some(std::time::Duration::from_secs(60)), |j| {
            if j.steps > 0 {
                assert_eq!(j.steps, 4);
                max_step.fetch_max(j.step, Ordering::Relaxed);
            }
        })
        .unwrap();
    assert!(info.summary.unwrap().ok());
    assert_eq!(info.steps, 4);
    assert_eq!(info.step, 4);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn session_job_pauses_and_resumes() {
    let dir = tmp("jobpause");
    let p = dir.join("long.cir");
    std::fs::write(&p, LONG).unwrap();
    let mut s = Session::new(SessionConfig::builtin_only());
    let (id, _) = s.open(&p).unwrap();
    let job = s.start_run(id, &RunOptions::default()).unwrap();
    s.pause(job, true).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(120));
    let a = s.job(job).unwrap();
    assert!(a.paused);
    std::thread::sleep(std::time::Duration::from_millis(120));
    let b = s.job(job).unwrap();
    assert_eq!(a.x, b.x, "no progress while paused");
    s.pause(job, false).unwrap();
    let info = s
        .wait(job, Some(std::time::Duration::from_secs(60)))
        .unwrap();
    assert!(!info.paused);
    assert!(info.summary.unwrap().ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn descending_step_is_corrected_with_a_warning() {
    let text = "* desc\nV1 a 0 1\nR1 a 0 {r}\n.step param r 3k 1k 1k\n.op\n.end\n";
    let opts = RunOptions {
        write_files: false,
        ..Default::default()
    };
    let out = run(
        Path::new("/tmp/desc.cir"),
        text,
        &opts,
        &RunControl::default(),
    );
    assert!(out.summary.ok(), "{:?}", out.summary);
    assert_eq!(out.summary.steps, 3);
    let w = out
        .summary
        .diagnostics
        .iter()
        .find(|d| d.code == "step-sign")
        .expect("warning");
    assert_eq!(w.message, "Corrected wrong sign of increment.");
    assert_eq!((w.line, w.col, w.end_col), (Some(4), Some(21), Some(23)));
    assert!(
        out.log
            .contains("WARNING: Corrected wrong sign of increment.")
    );
    // LTspice then runs the values in ascending order (oracle, answers.md).
    let rs: Vec<f64> = out
        .main
        .unwrap()
        .runs
        .iter()
        .map(|r| r.params[0].1)
        .collect();
    assert_eq!(rs, vec![1000.0, 2000.0, 3000.0]);
}

#[test]
fn chosen_analysis_runs() {
    let text = "* two\nV1 in 0 AC 1 SINE(0 1 1k)\nR1 in out 1k\nC1 out 0 100n\n.tran 2m\n.ac dec 10 10 100k\n.end\n";
    let opts = |a: Option<&str>| RunOptions {
        write_files: false,
        analysis: a.map(str::to_string),
        ..Default::default()
    };
    // Several analyses without a choice: an error, as in LTspice's batch mode.
    let out = run(
        Path::new("/tmp/two.cir"),
        text,
        &opts(None),
        &RunControl::default(),
    );
    assert_eq!(out.summary.status, RunStatus::Invalid);
    assert_eq!(out.summary.analyses, vec![".tran 2m", ".ac dec 10 10 100k"]);
    let out = run(
        Path::new("/tmp/two.cir"),
        text,
        &opts(Some(".tran 2m")),
        &RunControl::default(),
    );
    assert_eq!(out.summary.analysis.as_deref(), Some("Transient Analysis"));
    for w in [".ac", ".AC dec 10 10 100k"] {
        let out = run(
            Path::new("/tmp/two.cir"),
            text,
            &opts(Some(w)),
            &RunControl::default(),
        );
        assert!(out.summary.ok());
        assert_eq!(out.summary.analysis.as_deref(), Some("AC Analysis"));
        assert_eq!(
            out.summary.selected_analysis.as_deref(),
            Some(".ac dec 10 10 100k")
        );
    }
    let out = run(
        Path::new("/tmp/two.cir"),
        text,
        &opts(Some(".noise")),
        &RunControl::default(),
    );
    assert!(
        out.summary
            .diagnostics
            .iter()
            .any(|d| d.code == "analysis-choice")
    );
    // line numbers of later lines are unchanged by the commenting out
    let bad = text.replace(".end", "Rx out\n.end");
    let out = run(
        Path::new("/tmp/two.cir"),
        &bad,
        &opts(Some(".ac")),
        &RunControl::default(),
    );
    let d = out
        .summary
        .diagnostics
        .iter()
        .find(|d| d.is_error())
        .unwrap();
    assert_eq!(d.line, Some(7), "{d:?}");
}

#[test]
fn default_options_reach_the_solver_and_the_netlist_wins() {
    let text = "* opts\nV1 in 0 PULSE(0 1 0 1u 1u 1m 2m)\nR1 in out 1k\nC1 out 0 100n\n.options numdgt=7\n.tran 1m\n.end\n";
    let opts = RunOptions {
        write_files: false,
        default_lines: vec![".options method=gear numdgt=3".into()],
        ..Default::default()
    };
    let out = run(
        Path::new("/tmp/opts.cir"),
        text,
        &opts,
        &RunControl::default(),
    );
    assert!(out.summary.ok(), "{:?}", out.summary);
    assert!(out.log.contains("method = gear"), "{}", out.log);
    // the netlist's numdgt=7 (> 6: double precision) beats the default 3
    assert_eq!(out.summary.precision, "double");
    // without defaults: trap
    let plain = RunOptions {
        write_files: false,
        ..Default::default()
    };
    let out = run(
        Path::new("/tmp/opts.cir"),
        text,
        &plain,
        &RunControl::default(),
    );
    assert!(out.log.contains("method = trap"));
}

#[test]
fn save_defaults_control_subcircuit_vectors() {
    let text = "* sub\nV1 in 0 1\nX1 in out half\nR9 out 0 1k\n.subckt half a b\nR1 a m 1k\nR2 m b 1k\n.ends\n.op\n.end\n";
    let names = |sd: Option<SaveDefaults>| -> Vec<String> {
        let opts = RunOptions {
            write_files: false,
            save_defaults: sd,
            ..Default::default()
        };
        let out = run(
            Path::new("/tmp/sub.cir"),
            text,
            &opts,
            &RunControl::default(),
        );
        assert!(out.summary.ok(), "{:?}", out.summary);
        out.main
            .unwrap()
            .variables
            .iter()
            .map(|v| v.name.to_ascii_lowercase())
            .collect()
    };
    let base = names(None);
    assert!(base.contains(&"v(out)".to_string()));
    assert!(!base.iter().any(|n| n.contains("x1:m")), "{base:?}");
    assert!(base.contains(&"i(r9)".to_string()));
    let with = names(Some(SaveDefaults {
        device_currents: true,
        subckt_voltages: true,
        subckt_currents: true,
    }));
    assert!(with.contains(&"v(x1:m)".to_string()), "{with:?}");
    assert!(with.iter().any(|n| n.starts_with("i(x1:r1")), "{with:?}");
    let no_currents = names(Some(SaveDefaults {
        device_currents: false,
        subckt_voltages: false,
        subckt_currents: false,
    }));
    assert!(
        no_currents.iter().all(|n| n.starts_with("v(")),
        "{no_currents:?}"
    );
    assert!(no_currents.contains(&"v(out)".to_string()));
}

#[test]
fn simulator_errors_name_the_element_and_line() {
    let text = "* bad k\nV1 a 0 PULSE(0 1 0 1u)\nL1 a b 1m\nR1 b 0 1k\nL2 c 0 1m\nR2 c 0 1k\nK3 L1 L9 1\n.tran 1m\n.end\n";
    let opts = RunOptions {
        write_files: false,
        ..Default::default()
    };
    let out = run(Path::new("/tmp/k.cir"), text, &opts, &RunControl::default());
    assert!(!out.summary.ok());
    let d = out
        .summary
        .diagnostics
        .iter()
        .find(|d| d.is_error())
        .unwrap();
    assert_eq!(d.element.as_deref(), Some("K3"));
    assert_eq!(d.line, Some(7));
    assert!(!d.message.starts_with("setup error"), "{}", d.message);
    assert!(
        !out.summary
            .error
            .as_deref()
            .unwrap_or("")
            .starts_with("setup error")
    );
}

#[test]
fn out_dir_keeps_includes_relative_to_the_source() {
    let dir = tmp("outdir");
    let src = dir.join("src");
    let outd = dir.join("out");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("parts.inc"), "V1 in 0 1\nR1 in 0 1k\n").unwrap();
    let p = src.join("top.asc");
    let text =
        "Version 4\nSHEET 1 880 680\nTEXT 0 0 Left 2 !.include parts.inc\nTEXT 0 40 Left 2 !.op\n";
    std::fs::write(&p, text).unwrap();
    let opts = RunOptions {
        out_dir: Some(outd.clone()),
        ..Default::default()
    };
    let cfg = SessionConfig::builtin_only();
    let out = pipeline::run(
        &p,
        None,
        &cfg,
        &cfg.symbol_library(),
        &opts,
        &RunControl::default(),
    );
    assert!(out.summary.ok(), "{:?}", out.summary.diagnostics);
    assert!(outd.join("top.raw").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn expanded_listing_flattens_subcircuits() {
    let text = "* sub\nV1 in 0 1\nX1 in out half\nR9 out 0 {2*500}\n.subckt half a b\nR1 a m 1k\nR2 m b 1k\n.ends\n.op\n.end\n";
    let cfg = SessionConfig::builtin_only();
    let (l, d) = pipeline::expanded_listing(
        Path::new("/tmp/x.cir"),
        Some(text),
        &cfg,
        &cfg.symbol_library(),
    )
    .unwrap();
    assert!(d.iter().all(|d| !d.is_error()), "{d:?}");
    assert!(l.contains("R9 out 0 r=1000"), "{l}");
    assert!(l.to_ascii_lowercase().contains("x1:r1 in x1:m"), "{l}");
    assert!(l.contains(".op"));
    assert!(l.trim_end().ends_with(".end"));
}
