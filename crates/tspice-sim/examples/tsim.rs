//! Development driver: simulate a netlist, write an LTspice-format `.raw`
//! next to it (`<stem>.ts.raw`), print `.meas` results and the wall time.
//!
//! `cargo run --release -p tspice-sim --example tsim -- file.cir [--repeat N]`

use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: tsim file.cir [--repeat N]");
    let mut repeat = 1usize;
    while let Some(a) = args.next() {
        if a == "--repeat" {
            repeat = args.next().and_then(|v| v.parse().ok()).unwrap_or(1);
        }
    }
    let t0 = Instant::now();
    let n = tspice_netlist::parse_file(&path).expect("parse");
    let elab = match tspice_netlist::elaborate(&n, &Default::default()) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let t_elab = t0.elapsed();
    let mut best = f64::INFINITY;
    let mut ds = None;
    for _ in 0..repeat {
        let t1 = Instant::now();
        let r = tspice_sim::simulate_plan(&elab.circuits, &Default::default());
        best = best.min(t1.elapsed().as_secs_f64());
        match r {
            Ok(d) => ds = Some(d),
            Err(e) => {
                eprintln!("simulation failed: {e}");
                std::process::exit(1);
            }
        }
    }
    let ds = ds.unwrap();
    for (k, v) in &ds.meta {
        eprintln!("{k}: {v}");
    }
    let pts: usize = ds.runs.iter().map(|r| r.len()).sum();
    eprintln!(
        "elab {:.3} ms, simulate {:.3} ms (best of {repeat}), {} points",
        t_elab.as_secs_f64() * 1e3,
        best * 1e3,
        pts
    );
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let stmts: Vec<_> = tspice_wave::meas::parse_netlist_meas(&text)
        .into_iter()
        .filter_map(Result::ok)
        .collect();
    if !stmts.is_empty() {
        for (r, res) in tspice_wave::meas::evaluate(&stmts, &ds, &[])
            .iter()
            .enumerate()
        {
            for m in res {
                eprintln!(
                    "meas run {r} {} = {:?} at {:?}",
                    m.name,
                    m.value.map(|c| c.re),
                    m.at
                );
            }
        }
    }
    let out = std::path::Path::new(&path).with_extension("ts.raw");
    let opts = tspice_wave::raw::RawWriteOptions {
        double: Some(true),
        ..Default::default()
    };
    tspice_wave::raw::write_raw_file(&out, &ds, &opts).expect("write raw");
    eprintln!("wrote {}", out.display());
}
