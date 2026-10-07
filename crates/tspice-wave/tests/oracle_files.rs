//! Reader/writer checks against real LTspice 26.1.1 output (fixtures in tests/data,
//! generated from the `.cir` files next to them with `re/scripts/ltspice-run`).

use std::path::PathBuf;
use tspice_wave::dataset::{AnalysisKind, Dataset, VarKind};
use tspice_wave::raw::{self, RawFormat, RawWriteOptions, read_raw_file};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

fn read(name: &str) -> raw::RawFile {
    let r = read_raw_file(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(r.warnings.is_empty(), "{name}: {:?}", r.warnings);
    r
}

fn max_rel_diff(a: &Dataset, b: &Dataset) -> f64 {
    assert_eq!(a.runs.len(), b.runs.len());
    let mut m: f64 = 0.0;
    for (ra, rb) in a.runs.iter().zip(&b.runs) {
        assert_eq!(ra.len(), rb.len());
        for v in 0..a.variables.len() {
            let ca = ra.columns.complex(v);
            let cb = rb.columns.complex(v);
            let scale = ca.iter().map(|z| z.norm()).fold(1e-30, f64::max);
            for (x, y) in ca.iter().zip(&cb) {
                m = m.max((x - y).norm() / scale);
            }
        }
    }
    m
}

/// Rewriting an LTspice file with the same flags reproduces it byte for byte.
fn assert_byte_roundtrip(name: &str) {
    let bytes = std::fs::read(data(name)).unwrap();
    let r = raw::read_raw(&bytes).unwrap();
    let opts = RawWriteOptions {
        format: if r.header.binary {
            RawFormat::Binary
        } else {
            RawFormat::Ascii
        },
        double: Some(r.header.has_flag("double")),
        fastaccess: r.header.has_flag("fastaccess"),
        nocompression: r.header.has_flag("nocompression"),
        ..Default::default()
    };
    let out = raw::write_raw(&r.dataset, &opts);
    if out != bytes {
        let pos = out
            .iter()
            .zip(&bytes)
            .position(|(a, b)| a != b)
            .unwrap_or(out.len().min(bytes.len()));
        panic!(
            "{name}: rewrite differs at byte {pos} (len {} vs {})",
            out.len(),
            bytes.len()
        );
    }
}

#[test]
fn byte_exact_rewrite_of_oracle_files() {
    for f in [
        "fx_tran.raw",
        "fx_tran.op.raw",
        "fx_tran_dbl.raw",
        "fx_step.raw",
        "fx_step_fa.raw",
        "fx_ac.raw",
        "fx_ac_step.raw",
        "fx_op.raw",
        "fx_op_step.raw",
        "fx_dc2.raw",
        "fx_noise.raw",
        "fx_tf.raw",
        "fx_hier.raw",
        "fx_step_ascii.raw",
        "fx_ac_ascii.raw",
        "fx_noise_ascii.raw",
    ] {
        assert_byte_roundtrip(f);
    }
}

#[test]
fn transient_basic() {
    let r = read("fx_tran.raw");
    let ds = &r.dataset;
    assert_eq!(ds.analysis, AnalysisKind::Transient);
    assert_eq!(ds.runs.len(), 1);
    assert_eq!(ds.variables[0].name, "time");
    assert_eq!(ds.var_index("v(OUT)"), Some(2));
    assert_eq!(r.header.flags, ["real", "forward", "nocompression"]);
    assert!(r.negative_time_points.is_empty());
    let t = ds.runs[0].axis();
    assert_eq!(t[0], 0.0);
    assert!((t[t.len() - 1] - 2e-4).abs() < 1e-15);
    // double-precision run of the same circuit agrees to float32 precision
    let d = read("fx_tran_dbl.raw");
    assert_eq!(
        d.header.flags,
        ["real", "double", "forward", "nocompression"]
    );
    assert!(max_rel_diff(ds, &d.dataset) < 1e-6);
}

#[test]
fn stepped_transient_binary_fastaccess_ascii_agree() {
    let b = read("fx_step.raw");
    assert_eq!(b.dataset.runs.len(), 2);
    for run in &b.dataset.runs {
        assert_eq!(run.axis()[0], 0.0);
    }
    let fa = read("fx_step_fa.raw");
    assert!(fa.header.has_flag("fastaccess"));
    assert_eq!(fa.header.command, "Analog Devices Inc. LTspice");
    assert_eq!(max_rel_diff(&b.dataset, &fa.dataset), 0.0);
    let a = read("fx_step_ascii.raw");
    assert!(!a.header.binary);
    // ASCII carries doubles, binary float32
    assert!(max_rel_diff(&b.dataset, &a.dataset) < 1e-6);
    // step params from the log
    let mut ds = b.dataset.clone();
    let log = std::fs::read_to_string(data("fx_step.log")).unwrap();
    assert!(raw::apply_log_steps(&mut ds, &log));
    assert_eq!(ds.runs[1].params, vec![("r".to_string(), 3000.0)]);
}

#[test]
fn ac_complex() {
    let r = read("fx_ac.raw");
    assert_eq!(r.dataset.analysis, AnalysisKind::Ac);
    assert!(r.dataset.is_complex());
    assert_eq!(r.header.flags, ["complex", "forward", "log"]);
    assert_eq!(r.dataset.runs[0].len(), 26);
    let a = read("fx_ac_ascii.raw");
    assert!(max_rel_diff(&r.dataset, &a.dataset) < 1e-12);
    let s = read("fx_ac_step.raw");
    assert_eq!(s.header.flags, ["complex", "forward", "linear", "stepped"]);
    assert_eq!(s.dataset.runs.len(), 2);
    assert_eq!(s.dataset.runs[1].len(), 10);
}

#[test]
fn op_tf_noise_dc() {
    let op = read("fx_op.raw");
    assert_eq!(op.dataset.analysis, AnalysisKind::Operating);
    assert_eq!(op.dataset.runs[0].len(), 1);
    assert_eq!(op.dataset.variables[0].name, "V(in)");

    let ops = read("fx_op_step.raw");
    assert_eq!(ops.dataset.runs.len(), 3);
    assert_eq!(ops.dataset.variables[0].kind, VarKind::Param);
    assert_eq!(ops.dataset.runs[2].params, vec![("r".to_string(), 3000.0)]);

    let tf = read("fx_tf.raw");
    assert_eq!(tf.dataset.analysis, AnalysisKind::TransferFunction);
    assert_eq!(tf.dataset.variables[0].name, "transfer_function");

    let n = read("fx_noise.raw");
    assert_eq!(n.dataset.analysis, AnalysisKind::Noise);
    assert_eq!(n.dataset.meta_get("Output"), Some("out"));
    assert!(n.header.plotname.contains('\u{bd}'));
    let na = read("fx_noise_ascii.raw");
    assert_eq!(na.header.plotname, n.header.plotname);
    assert!(max_rel_diff(&n.dataset, &na.dataset) < 1e-6);

    let dc = read("fx_dc2.raw");
    assert_eq!(dc.dataset.runs.len(), 3);
    let mut ds = dc.dataset.clone();
    let log = std::fs::read_to_string(data("fx_dc2.log")).unwrap();
    assert!(raw::apply_log_steps(&mut ds, &log));
    assert_eq!(ds.runs[2].params, vec![("temp".to_string(), 100.0)]);
}

#[test]
fn offset_and_backannotation() {
    let r = read("fx_tstart.raw");
    assert_eq!(r.header.offset, 1e-4);
    let t = r.dataset.runs[0].axis();
    assert_eq!(t[0], 1e-4);
    assert!((t[t.len() - 1] - 2e-4).abs() < 1e-15);
    // write + read keeps absolute times
    let back = raw::read_raw(&raw::write_raw(&r.dataset, &RawWriteOptions::default())).unwrap();
    assert!(max_rel_diff(&r.dataset, &back.dataset) < 1e-15);

    let h = read("fx_hier.raw");
    assert_eq!(h.header.backannotation, vec!["x1 a b".to_string()]);
    let ix = h.dataset.var_index("Ix(x1:a)").unwrap();
    assert_eq!(h.dataset.variables[ix].kind, VarKind::SubcktCurrent);
}

/// Every `.raw` in the conformance goldens decodes cleanly and rewrites byte for byte.
#[test]
fn all_conformance_goldens_roundtrip() {
    fn walk(d: &std::path::Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "raw") {
                    out.push(p);
                }
            }
        }
    }
    let mut files = Vec::new();
    walk(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden"),
        &mut files,
    );
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let r = raw::read_raw(&bytes).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        assert!(r.warnings.is_empty(), "{}: {:?}", f.display(), r.warnings);
        assert_eq!(
            r.dataset.total_points(),
            r.header.n_points,
            "{}",
            f.display()
        );
        let opts = RawWriteOptions {
            format: if r.header.binary {
                RawFormat::Binary
            } else {
                RawFormat::Ascii
            },
            double: Some(r.header.has_flag("double")),
            fastaccess: r.header.has_flag("fastaccess"),
            nocompression: r.header.has_flag("nocompression"),
            ..Default::default()
        };
        // LTspice writes a `.fra` result with skipped frequencies through
        // its legacy writer (`Flags: complex forward`, unpadded counts,
        // 3-digit exponents); our writer produces the regular layout.
        let legacy_fra =
            f.to_string_lossy().contains(".fra_") && !r.header.has_flag("nocompression");
        if r.header.offset == 0.0 && !legacy_fra {
            assert!(
                raw::write_raw(&r.dataset, &opts) == bytes,
                "{}: rewrite differs",
                f.display()
            );
        }
    }
    eprintln!("{} golden .raw files", files.len());
}
