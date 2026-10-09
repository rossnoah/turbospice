//! Interop: LTspice must be able to open `.raw` files we write.
//!
//! LTspice's `-FastAccess` converter parses the whole file and rewrites it
//! column-major. If the converted file decodes to the same values, LTspice read
//! our header and data correctly. Needs the local oracle, so it only runs when
//! `TSPICE_ORACLE=1` (it is skipped otherwise).

use std::path::PathBuf;
use std::process::Command;
use tspice_wave::dataset::{AnalysisKind, Columns, Dataset, Run, VarKind, Variable};
use tspice_wave::raw::{RawWriteOptions, read_raw_file, write_raw_file};

fn sample(runs: usize, double: bool) -> Dataset {
    let mut out = Vec::new();
    for k in 0..runs {
        let t: Vec<f64> = (0..300).map(|i| i as f64 * 1e-6).collect();
        let v: Vec<f64> = t.iter().map(|t| (2e4 * t).sin() * (k + 1) as f64).collect();
        let i: Vec<f64> = v.iter().map(|v| v * 1e-3).collect();
        out.push(Run {
            params: vec![],
            columns: Columns::Real(vec![t, v, i]),
            digital: Vec::new(),
        });
    }
    let mut ds = Dataset {
        title: "* tspice-wave interop test".into(),
        analysis: AnalysisKind::Transient,
        variables: vec![
            Variable {
                name: "time".into(),
                kind: VarKind::Time,
            },
            Variable {
                name: "V(out)".into(),
                kind: VarKind::Voltage,
            },
            Variable {
                name: "I(R1)".into(),
                kind: VarKind::DeviceCurrent,
            },
        ],
        runs: out,
        meta: vec![],
    };
    if double {
        ds.meta_set("Flags", "real double forward");
    }
    ds
}

#[test]
fn ltspice_reads_our_raw_files() {
    if std::env::var("TSPICE_ORACLE").ok().as_deref() != Some("1") {
        eprintln!("skipped: set TSPICE_ORACLE=1 to run against real LTspice");
        return;
    }
    let script =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/ltspice-fastaccess.sh");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("oracle_roundtrip");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, runs, double) in [
        ("one.raw", 1, false),
        ("stepped.raw", 3, false),
        ("double.raw", 2, true),
    ] {
        let ds = sample(runs, double);
        let path = dir.join(name);
        write_raw_file(&path, &ds, &RawWriteOptions::default()).unwrap();
        let ours = read_raw_file(&path).unwrap();
        let st = Command::new("bash")
            .arg(&script)
            .arg(&path)
            .status()
            .unwrap();
        assert!(st.success(), "{name}: LTspice -FastAccess failed");
        let conv = read_raw_file(&path).unwrap();
        assert!(
            conv.header.has_flag("fastaccess"),
            "{name}: LTspice did not convert the file"
        );
        assert_eq!(conv.dataset.variables, ours.dataset.variables);
        assert_eq!(
            conv.dataset.runs, ours.dataset.runs,
            "{name}: values changed"
        );
    }
}
