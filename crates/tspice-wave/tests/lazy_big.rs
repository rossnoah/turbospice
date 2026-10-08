//! Timing of lazy `.raw` access on a synthetic 500 MB transient file.
//!
//! Ignored by default (it writes 500 MB to the temp dir). Run with
//! `cargo test --release -p tspice-wave --test lazy_big -- --ignored --nocapture`.
//! Budget (P1-48): open (header + axis) < 2 s, one more trace < 1 s.

use std::io::Write;
use std::time::Instant;
use tspice_wave::lazy::LazyRaw;

#[test]
#[ignore]
fn synthetic_500mb_raw_opens_fast() {
    let nv = 21usize;
    let rec = 8 + 4 * (nv - 1);
    let npts = 500_000_000 / rec;
    let path = std::env::temp_dir().join(format!("tspice-big-{}.raw", std::process::id()));
    {
        let mut f =
            std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(&path).unwrap());
        let mut h = format!(
            "Title: * synthetic\nDate: Thu Jan  1 00:00:00 2026\nPlotname: Transient Analysis\nFlags: real forward\nNo. Variables: {nv}\nNo. Points: {npts}\nOffset:   0.0000000000000000e+000\nCommand: synthetic\nVariables:\n\t0\ttime\ttime\n"
        );
        for v in 1..nv {
            h += &format!("\t{v}\tV(n{v})\tvoltage\n");
        }
        h += "Binary:\n";
        f.write_all(h.as_bytes()).unwrap();
        let mut row = vec![0u8; rec];
        for p in 0..npts {
            let t = p as f64 * 1e-9;
            row[..8].copy_from_slice(&t.to_le_bytes());
            for v in 1..nv {
                let y = ((p as f32) * 1e-4 * v as f32).sin();
                row[8 + 4 * (v - 1)..12 + 4 * (v - 1)].copy_from_slice(&y.to_le_bytes());
            }
            f.write_all(&row).unwrap();
        }
    }
    let size = std::fs::metadata(&path).unwrap().len();
    let t0 = Instant::now();
    let lazy = LazyRaw::open(&path, None).unwrap();
    let open = t0.elapsed();
    let t1 = Instant::now();
    let col = lazy.column(7);
    let trace = t1.elapsed();
    eprintln!(
        "{:.0} MB, {npts} points × {nv} vars: open {:.0} ms, add trace {:.0} ms",
        size as f64 / 1e6,
        open.as_secs_f64() * 1e3,
        trace.as_secs_f64() * 1e3
    );
    assert_eq!(col.len(), npts);
    assert!((col[1000] - ((1000f32) * 7e-4).sin() as f64).abs() < 1e-6);
    let _ = std::fs::remove_file(&path);
    assert!(open.as_secs_f64() < 2.0, "open took {open:?}");
    assert!(trace.as_secs_f64() < 1.0, "trace took {trace:?}");
}
