//! Shared helpers for the simulator's differential tests.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use num_complex::Complex64;
use tspice_wave::dataset::{Columns, Dataset};

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

pub fn circuit_path(name: &str) -> PathBuf {
    repo_root()
        .join("conformance/circuits/sim")
        .join(format!("{name}.cir"))
}

pub fn golden_path(name: &str, ext: &str) -> PathBuf {
    repo_root()
        .join("conformance/golden/sim")
        .join(name)
        .join(format!("{name}.{ext}"))
}

/// Minimal LTspice `.raw` reader (binary, UTF-16LE header). Test-only.
#[derive(Debug, Clone)]
pub struct Raw {
    pub plotname: String,
    pub flags: Vec<String>,
    pub names: Vec<String>,
    pub real: Vec<Vec<f64>>,
    pub complex: Vec<Vec<Complex64>>,
}

impl Raw {
    pub fn read(path: &Path) -> Raw {
        let buf = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let marker: Vec<u8> = "Binary:\n"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let pos = buf
            .windows(marker.len())
            .position(|w| w == marker.as_slice())
            .expect("no Binary: marker");
        let hdr: Vec<u16> = buf[..pos]
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let hdr = String::from_utf16_lossy(&hdr);
        let body = &buf[pos + marker.len()..];
        let mut plotname = String::new();
        let mut flags = Vec::new();
        let mut nvars = 0usize;
        let mut npts = 0usize;
        let mut names = Vec::new();
        let mut in_vars = false;
        for line in hdr.lines() {
            if in_vars {
                if line.starts_with('\t') {
                    let parts: Vec<&str> = line.split('\t').collect();
                    names.push(parts[2].to_string());
                    continue;
                }
                in_vars = false;
            }
            if let Some(v) = line.strip_prefix("Plotname:") {
                plotname = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Flags:") {
                flags = v.split_whitespace().map(|s| s.to_string()).collect();
            } else if let Some(v) = line.strip_prefix("No. Variables:") {
                nvars = v.trim().parse().unwrap();
            } else if let Some(v) = line.strip_prefix("No. Points:") {
                npts = v.trim().parse().unwrap();
            } else if line.starts_with("Variables:") {
                in_vars = true;
            }
        }
        assert_eq!(names.len(), nvars);
        let f64at = |o: usize| f64::from_le_bytes(body[o..o + 8].try_into().unwrap());
        let f32at = |o: usize| f32::from_le_bytes(body[o..o + 4].try_into().unwrap()) as f64;
        let mut real = vec![Vec::with_capacity(npts); nvars];
        let mut complex = Vec::new();
        if flags.iter().any(|f| f == "complex") {
            complex = vec![Vec::with_capacity(npts); nvars];
            let mut o = 0;
            for _ in 0..npts {
                for v in complex.iter_mut() {
                    v.push(Complex64::new(f64at(o), f64at(o + 8)));
                    o += 16;
                }
            }
        } else {
            let double = flags.iter().any(|f| f == "double");
            let mut o = 0;
            for _ in 0..npts {
                for (k, v) in real.iter_mut().enumerate() {
                    if double || k == 0 {
                        v.push(f64at(o));
                        o += 8;
                    } else {
                        v.push(f32at(o));
                        o += 4;
                    }
                }
            }
            if !real.is_empty() && plotname.starts_with("Transient") {
                for t in real[0].iter_mut() {
                    *t = t.abs();
                }
            }
        }
        Raw {
            plotname,
            flags,
            names,
            real,
            complex,
        }
    }

    pub fn index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n.eq_ignore_ascii_case(name))
    }
}

pub fn ds_real<'a>(ds: &'a Dataset, name: &str) -> &'a [f64] {
    let i = ds
        .var_index(name)
        .unwrap_or_else(|| panic!("no variable {name} in dataset"));
    match &ds.runs[0].columns {
        Columns::Real(c) => &c[i],
        _ => panic!("complex dataset"),
    }
}

pub fn ds_complex<'a>(ds: &'a Dataset, name: &str) -> &'a [Complex64] {
    let i = ds
        .var_index(name)
        .unwrap_or_else(|| panic!("no variable {name} in dataset"));
    match &ds.runs[0].columns {
        Columns::Complex(c) => &c[i],
        _ => panic!("real dataset"),
    }
}

pub fn interp(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    if x <= xs[0] {
        return ys[0];
    }
    if x >= xs[xs.len() - 1] {
        return ys[ys.len() - 1];
    }
    let i = xs.partition_point(|&v| v <= x);
    let (x0, x1) = (xs[i - 1], xs[i]);
    if x1 <= x0 {
        return ys[i];
    }
    ys[i - 1] + (ys[i] - ys[i - 1]) * (x - x0) / (x1 - x0)
}

/// Normalized RMS error of `ours` (on `t_ours`) vs. golden (on `t_gold`),
/// normalized by the golden peak-to-peak range (or peak magnitude if flat).
pub fn nrms(t_gold: &[f64], y_gold: &[f64], t_ours: &[f64], y_ours: &[f64]) -> (f64, f64) {
    let mut se = 0.0;
    let mut maxe: f64 = 0.0;
    let mut tmax = 0.0;
    // Event-timing tolerance: at a discontinuity the two simulators may put
    // the sample on either side of the jump; accept the closer of the values
    // within +-eps of the sample time.
    let span = t_gold[t_gold.len() - 1] - t_gold[0];
    let eps = span * 1e-4;
    for (t, g) in t_gold.iter().zip(y_gold) {
        let cands = [
            interp(t_ours, y_ours, *t),
            interp(t_ours, y_ours, *t - eps),
            interp(t_ours, y_ours, *t + eps),
        ];
        let e =
            cands.iter().map(|o| o - g).fold(
                f64::INFINITY,
                |a: f64, b: f64| if b.abs() < a.abs() { b } else { a },
            );
        se += e * e;
        if e.abs() > maxe {
            maxe = e.abs();
            tmax = *t;
        }
    }
    if std::env::var_os("NRMS_WHERE").is_some() {
        eprintln!("    max error at t={tmax:e}");
    }
    let rms = (se / t_gold.len() as f64).sqrt();
    let lo = y_gold.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = y_gold.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = (hi - lo).max(hi.abs().max(lo.abs()) * 1e-3).max(1e-15);
    (rms / range, maxe / range)
}

/// Relative error with an absolute floor.
pub fn rel_err(ours: f64, gold: f64, floor: f64) -> f64 {
    (ours - gold).abs() / gold.abs().max(floor)
}

/// Parse + elaborate a conformance circuit with the real front end.
pub fn load(name: &str) -> Vec<tspice_netlist::circuit::FlatCircuit> {
    let path = circuit_path(name);
    let n = tspice_netlist::parse_file(&path).unwrap();
    match tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default()) {
        Ok(r) => r.circuits,
        Err(e) => panic!("{name}: elaboration failed:\n{e}"),
    }
}

pub fn simulate(p: &[tspice_netlist::circuit::FlatCircuit]) -> Dataset {
    tspice_sim::simulate_plan(p, &tspice_sim::SimOptions::default())
        .unwrap_or_else(|e| panic!("simulation failed: {e}"))
}

/// Compare every variable of an OP dataset with the golden `.raw` (OP plot).
/// Returns the worst relative error (with absolute floor `floor`).
pub fn compare_op(name: &str, ds: &Dataset, raw: &Raw, floor: f64) -> f64 {
    let mut worst: f64 = 0.0;
    for (i, gname) in raw.names.iter().enumerate() {
        if gname.ends_with(":flux") {
            continue;
        }
        let Some(j) = ds.var_index(gname) else {
            panic!("{name}: variable {gname} missing in our output");
        };
        let ours = match &ds.runs[0].columns {
            Columns::Real(c) => c[j][0],
            _ => unreachable!(),
        };
        let gold = raw.real[i][0];
        let e = rel_err(ours, gold, floor);
        eprintln!("  {name:>14} {gname:>12}: ours {ours:>16.9e} gold {gold:>16.9e} rel {e:.2e}");
        worst = worst.max(e);
    }
    worst
}

/// Compare all transient waveforms; returns (worst nrms of node voltages,
/// worst nrms over all vectors), both normalized to the golden range.
pub fn compare_tran(name: &str, ds: &Dataset, raw: &Raw, skip: &[&str]) -> (f64, f64) {
    let t_ours = ds_real(ds, "time");
    let t_gold = &raw.real[0];
    let mut worst = (0.0f64, 0.0f64);
    for (i, gname) in raw.names.iter().enumerate().skip(1) {
        if skip.iter().any(|s| s.eq_ignore_ascii_case(gname)) {
            continue;
        }
        let ours = ds_real(ds, gname);
        let (r, m) = nrms(t_gold, &raw.real[i], t_ours, ours);
        eprintln!("  {name:>14} {gname:>12}: nrms {r:.2e} max {m:.2e}");
        if gname.starts_with("V(") {
            worst.0 = worst.0.max(r);
        }
        worst.1 = worst.1.max(r);
    }
    eprintln!(
        "  {name:>14} points: ours {} gold {}",
        t_ours.len(),
        t_gold.len()
    );
    worst
}

/// Compare AC magnitudes (dB) and phases (deg); returns (max dB err, max deg err).
pub fn compare_ac(name: &str, ds: &Dataset, raw: &Raw, vars: &[&str]) -> (f64, f64) {
    let mut worst = (0.0f64, 0.0f64);
    for v in vars {
        let gi = raw.index(v).unwrap_or_else(|| panic!("golden lacks {v}"));
        let ours = ds_complex(ds, v);
        assert_eq!(ours.len(), raw.complex[gi].len(), "{name}: point count");
        for (o, g) in ours.iter().zip(&raw.complex[gi]) {
            if g.norm() < 1e-30 {
                continue;
            }
            let db = 20.0 * (o.norm() / g.norm()).log10();
            let mut dph = (o.arg() - g.arg()).to_degrees();
            while dph > 180.0 {
                dph -= 360.0;
            }
            while dph < -180.0 {
                dph += 360.0;
            }
            worst.0 = worst.0.max(db.abs());
            worst.1 = worst.1.max(dph.abs());
        }
        eprintln!(
            "  {name:>14} {v:>12}: max |dB| {:.2e} max |deg| {:.2e}",
            worst.0, worst.1
        );
    }
    worst
}

/// Compare a (possibly nested) DC sweep pointwise; returns worst error
/// normalized by each variable's golden range.
pub fn compare_dc(name: &str, ds: &Dataset, raw: &Raw) -> f64 {
    let mut worst: f64 = 0.0;
    for (i, gname) in raw.names.iter().enumerate() {
        let j = ds
            .var_index(gname)
            .unwrap_or_else(|| panic!("{name}: missing {gname}"));
        let mut ours = Vec::new();
        for r in &ds.runs {
            match &r.columns {
                Columns::Real(c) => ours.extend_from_slice(&c[j]),
                _ => unreachable!(),
            }
        }
        let gold = &raw.real[i];
        assert_eq!(ours.len(), gold.len(), "{name}: point count for {gname}");
        let lo = gold.iter().cloned().fold(f64::INFINITY, f64::min);
        let hi = gold.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = (hi - lo).max(hi.abs().max(lo.abs())).max(1e-12);
        let e = ours
            .iter()
            .zip(gold)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max)
            / range;
        eprintln!("  {name:>14} {gname:>12}: max err/range {e:.2e}");
        worst = worst.max(e);
    }
    worst
}
