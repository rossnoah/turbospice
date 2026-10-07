//! Debug helper: `DUMP=name:var:t0:t1 cargo test --test debug_dump -- --nocapture`
mod common;
use common::*;

#[test]
fn dump() {
    let Ok(spec) = std::env::var("DUMP") else {
        return;
    };
    let parts: Vec<&str> = spec.split(':').collect();
    let (name, var) = (parts[0], parts[1]);
    let t0: f64 = parts[2].parse().unwrap();
    let t1: f64 = parts[3].parse().unwrap();
    let p = load(name);
    let ds = simulate(&p);
    let raw = Raw::read(&golden_path(name, "raw"));
    let gi = raw.index(var).unwrap();
    let to = ds_real(&ds, "time");
    let yo = ds_real(&ds, var);
    for (k, t) in raw.real[0].iter().enumerate() {
        if *t >= t0 && *t <= t1 {
            eprintln!(
                "gold t={t:.9e} {:.6e}  ours {:.6e}",
                raw.real[gi][k],
                interp(to, yo, *t)
            );
        }
    }
    for (k, t) in to.iter().enumerate() {
        if *t >= t0 && *t <= t1 {
            eprintln!("ours t={t:.9e} {:.6e}", yo[k]);
        }
    }
}
