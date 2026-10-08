//! Runs the `tspice` binary against the conformance circuits and checks the
//! command surface: outputs, `--json`, and exit codes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tspice-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn tspice(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tspice"))
        .arg("--no-ltspice-lib")
        .args(args)
        .output()
        .expect("run tspice")
}

fn json_of(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| {
        panic!(
            "bad JSON ({e}): {}\nstderr: {}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    })
}

fn circuits(dir: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(repo().join("conformance/circuits").join(dir))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "cir"))
        .collect();
    v.sort();
    v
}

#[test]
fn run_every_conformance_circuit() {
    let out = tmp("corpus");
    let mut n = 0;
    let mut ok = 0;
    for dir in [
        "analysis",
        "behavioral",
        "controlled",
        "devices",
        "ic",
        "meas",
        "opamp",
        "param",
        "sim",
        "sources",
        "step",
        "subckt",
        "switches",
        "temp",
    ] {
        for cir in circuits(dir) {
            n += 1;
            let od = out.join(dir);
            let o = tspice(&[
                "run",
                "--json",
                "--timeout",
                "60",
                "--out",
                od.to_str().unwrap(),
                cir.to_str().unwrap(),
            ]);
            let code = o.status.code().unwrap();
            let v = json_of(&o);
            assert!(
                [0, 1, 3, 5].contains(&code),
                "{}: exit {code}",
                cir.display()
            );
            assert_eq!(v["ok"], code == 0, "{}", cir.display());
            if code != 0 {
                continue;
            }
            ok += 1;
            let stem = cir.file_stem().unwrap().to_str().unwrap();
            let raw = od.join(format!("{stem}.raw"));
            let log = od.join(format!("{stem}.log"));
            assert!(raw.exists() && log.exists(), "{}", cir.display());
            let back = tspice_wave::raw::read_raw_file(&raw).unwrap().dataset;
            assert_eq!(
                back.total_points() as u64,
                v["points"].as_u64().unwrap(),
                "{}",
                cir.display()
            );
            let log = std::fs::read_to_string(&log).unwrap();
            assert!(log.starts_with("TurboSpice "), "{log}");
            if dir == "sim" || dir == "sources" {
                assert_eq!(v["status"], "ok", "{}", cir.display());
            }
            // every .meas in the summary is also in the .log
            for m in v["measurements"].as_array().unwrap() {
                let name = m["name"].as_str().unwrap();
                assert!(log.contains(name), "{name} missing from the log");
            }
        }
    }
    assert!(n >= 70, "only {n} circuits");
    assert!(ok * 10 >= n * 7, "only {ok}/{n} circuits simulated");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn commands_and_exit_codes() {
    let d = tmp("cmds");
    let src = repo().join("conformance/circuits/step/param_list.cir");
    let cir = d.join("param_list.cir");
    std::fs::copy(&src, &cir).unwrap();
    let c = cir.to_str().unwrap();

    // run (binary), outputs next to the input
    let o = tspice(&["run", c]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(stdout.contains("4 steps"), "{stdout}");
    assert!(stdout.contains("Measurement: vmax"), "{stdout}");
    for ext in ["raw", "log", "db", "tsw"] {
        assert!(d.join(format!("param_list.{ext}")).exists(), "{ext}");
    }
    // .log carries the .step lines, so the stepped .raw reads back with params
    let raw = d.join("param_list.raw");
    let r = raw.to_str().unwrap();
    let info = json_of(&tspice(&["--json", "query", r]));
    assert_eq!(info["n_steps"], 4);
    assert_eq!(info["stepped"], true);
    assert_eq!(info["steps"][1]["params"][0][0], "r");
    assert_eq!(info["steps"][1]["params"][0][1], 2200.0);

    // query: value, stats, csv, data
    let at = json_of(&tspice(&[
        "--json", "query", r, "V(out)", "--at", "50u", "--step", "0",
    ]));
    let v = at["values"][0]["value"].as_f64().unwrap();
    assert!(v > 0.9 && v < 1.0, "{v}");
    let st = json_of(&tspice(&[
        "--json", "query", r, "out", "--stats", "--step", "3",
    ]));
    assert!(st["stats"][0]["max"].as_f64().unwrap() > 0.5);
    let csv = tspice(&["query", r, "V(out)", "--csv", "--step", "0"]);
    assert!(String::from_utf8_lossy(&csv.stdout).starts_with("time,V(out)\n"));
    let data = json_of(&tspice(&[
        "--json",
        "query",
        r,
        "V(out)",
        "--max-points",
        "50",
        "--step",
        "2",
    ]));
    assert!(data["steps"][0]["n_points"].as_u64().unwrap() <= 50);
    assert_eq!(
        tspice(&["query", r, "V(nope)", "--stats"]).status.code(),
        Some(1)
    );

    // meas on existing results; a FAIL'ed measurement exits 1
    let m = json_of(&tspice(&[
        "--json",
        "meas",
        r,
        "-e",
        "tran vmin MIN V(out) FROM 50u TO 100u",
    ]));
    assert_eq!(m["measurements"].as_array().unwrap().len(), 4);
    assert_eq!(
        tspice(&["meas", r, "-e", "tran nope FIND V(out) AT 1"])
            .status
            .code(),
        Some(1)
    );
    let script = d.join("m.meas");
    std::fs::write(&script, "* comment\n.meas tran vmax MAX V(out)\n").unwrap();
    let o = tspice(&["meas", r, "--script", script.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&o.stdout).contains("Measurement: vmax"));

    // convert
    for out in ["c.csv", "c.db", "c.json", "c.tsw", "a.raw"] {
        let p = d.join(out);
        let mut args = vec!["convert", r, p.to_str().unwrap()];
        if out == "a.raw" {
            args.push("--ascii");
        }
        let o = tspice(&args);
        assert_eq!(
            o.status.code(),
            Some(0),
            "{out}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(p.exists());
    }
    let ascii = tspice_wave::raw::read_raw_file(d.join("a.raw")).unwrap();
    assert_eq!(ascii.dataset.runs.len(), 4);
    let o = tspice(&["convert", r, d.join("x.xyz").to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2));

    // plot
    let png = d.join("p.png");
    let o = tspice(&["plot", r, "V(out)", "-o", png.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(&std::fs::read(&png).unwrap()[1..4], b"PNG");

    // check: ok, and an erroneous netlist exits 1 with located diagnostics
    assert_eq!(tspice(&["check", c]).status.code(), Some(0));
    let bad = d.join("bad.cir");
    std::fs::write(&bad, "* bad\nV1 a 0 1\nQ1 a a 0 NOPE\n.op\n.end\n").unwrap();
    let o = tspice(&["--json", "check", bad.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    let v = json_of(&o);
    let d0 = &v["diagnostics"][0];
    assert_eq!(d0["severity"], "error");
    assert_eq!(d0["line"], 3);
    assert!(d0["col"].as_u64().is_some());
    let o = tspice(&["run", "--json", bad.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(json_of(&o)["status"], "invalid");

    // missing file, usage error
    assert_eq!(tspice(&["run", "/no/such.cir"]).status.code(), Some(4));
    let o = tspice(&["--json", "run", "/no/such.cir"]);
    assert_eq!(json_of(&o)["exit_code"], 4);
    assert_eq!(tspice(&["frobnicate"]).status.code(), Some(2));

    // timeout -> 5
    let slow = d.join("slow.cir");
    std::fs::write(
        &slow,
        "* slow\nV1 in 0 SINE(0 1 1k)\nR1 in out 1k\nC1 out 0 1u\n.tran 0 10 0 1u\n.end\n",
    )
    .unwrap();
    let o = tspice(&[
        "run",
        "--timeout",
        "0.2",
        "--no-store",
        slow.to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(5));

    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn schematic_commands() {
    let d = tmp("asc");
    let lib = repo().join("conformance/circuits/schematic");
    for f in [
        "ts_rc_lowpass.asc",
        "ts_hier_top.asc",
        "ts_hamp.asc",
        "ts_hamp.asy",
        "ts_hfilt.asc",
        "ts_hfilt.asy",
    ] {
        std::fs::copy(lib.join(f), d.join(f)).unwrap();
    }
    let asc = d.join("ts_rc_lowpass.asc");
    let a = asc.to_str().unwrap();
    // netlist matches LTspice's golden (bar the two header lines)
    let o = tspice(&["netlist", a]);
    assert_eq!(o.status.code(), Some(0));
    let ours = String::from_utf8_lossy(&o.stdout).to_string();
    let golden =
        std::fs::read_to_string(repo().join("conformance/golden/netlist/ts_rc_lowpass.net"))
            .unwrap();
    let body = |t: &str| {
        t.lines()
            .skip(2)
            .map(|l| l.trim_end().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(body(&ours), body(&golden));
    let v = json_of(&tspice(&[
        "--json",
        "netlist",
        d.join("ts_hier_top.asc").to_str().unwrap(),
    ]));
    assert!(v["text"].as_str().unwrap().contains(".subckt"));

    // fmt: canonical files are unchanged
    let o = tspice(&["fmt", "--check", a]);
    assert_eq!(o.status.code(), Some(0));
    std::fs::write(
        d.join("messy.asc"),
        "Version 4\nSHEET 1 880 680\nTEXT 0 0 Left 2 !.op\nWIRE 0 0 16 0\n",
    )
    .unwrap();
    let m = d.join("messy.asc");
    assert_eq!(
        tspice(&["fmt", "--check", m.to_str().unwrap()])
            .status
            .code(),
        Some(1)
    );
    assert_eq!(
        tspice(&["fmt", "-w", m.to_str().unwrap()]).status.code(),
        Some(0)
    );
    assert_eq!(
        tspice(&["fmt", "--check", m.to_str().unwrap()])
            .status
            .code(),
        Some(0)
    );
    assert!(
        std::fs::read_to_string(&m).unwrap().find("WIRE")
            < std::fs::read_to_string(&m).unwrap().find("TEXT")
    );

    // lib
    let v = json_of(&tspice(&["--json", "lib", "search", "res"]));
    assert!(
        v["symbols"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "res")
    );
    let v = json_of(&tspice(&["--json", "lib", "show", "nmos"]));
    assert_eq!(v["pins"].as_array().unwrap().len(), 3);
    assert_eq!(
        tspice(&["lib", "show", "no_such_symbol"]).status.code(),
        Some(4)
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn kicad_formats_and_import() {
    let f = tspice(&["--json", "kicad", "formats"]);
    assert!(f.status.success());
    let v = json_of(&f);
    assert_eq!(v["handoff"][0], "tspice.kicad-handoff/1");

    let dir = tmp("kicad");
    let src = repo().join("crates/tspice-session/tests/data/kicad/ldo");
    for f in ["block.json", "design.json", "kicad.cir"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    let b = dir.join("block.json");
    let o = tspice(&["--json", "kicad", "import", b.to_str().unwrap()]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
    let v = json_of(&o);
    assert_eq!(v["ok"], true);
    assert!(dir.join("dut.sub").is_file());
    assert!(dir.join("testbench.tspice-link.json").is_file());
    let tb = dir.join("testbench.cir");
    let run = tspice(&["--json", "run", tb.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(0));
    // human output
    let o = tspice(&[
        "kicad",
        "import",
        dir.join("design.json").to_str().unwrap(),
        "-o",
        dir.join("design").to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(0));
    let text = String::from_utf8_lossy(&o.stdout);
    assert!(text.contains("stand-in J1 -> remove"), "{text}");
    assert!(text.contains("port VBUS"), "{text}");

    // KiCad's raw export: unmodeled parts are unsupported (exit 3), unless
    // the LTspice dialect is forced (then the placeholders are node-count errors)
    let cir = dir.join("kicad.cir");
    let c = tspice(&["--json", "check", cir.to_str().unwrap()]);
    assert_eq!(c.status.code(), Some(3));
    let v = json_of(&c);
    assert!(
        v["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "unmodeled-part" && d["element"] == "U1")
    );
    let c = tspice(&["check", "--dialect", "ltspice", cir.to_str().unwrap()]);
    assert_eq!(c.status.code(), Some(1));
    let r = tspice(&["run", "--dialect", "kicad", cir.to_str().unwrap()]);
    assert_eq!(r.status.code(), Some(3));

    // missing bundle: exit 4; bad bundle: exit 1
    let o = tspice(&["kicad", "import", dir.join("nope.json").to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(4));
    std::fs::write(
        dir.join("bad.json"),
        "{\"format\": \"tspice.kicad-handoff/9\"}",
    )
    .unwrap();
    let o = tspice(&["kicad", "import", dir.join("bad.json").to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    let _ = std::fs::remove_dir_all(&dir);
}
