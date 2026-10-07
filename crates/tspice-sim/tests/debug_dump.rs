//! Debug helper: `DUMP=rel:var:t0:t1 cargo test --test debug_dump -- --nocapture`
//! where `rel` is a corpus path like `sim/buck` or `devices/buck_ideal`.
mod common;
use common::*;

#[test]
fn dump() {
    let Ok(spec) = std::env::var("DUMP") else {
        return;
    };
    let parts: Vec<&str> = spec.split(':').collect();
    let (rel, var) = (parts[0], parts[1]);
    let t0: f64 = parts[2].parse().unwrap();
    let t1: f64 = parts[3].parse().unwrap();
    let root = repo_root().join("conformance");
    let stem = rel.rsplit('/').next().unwrap();
    let n = tspice_netlist::parse_file(root.join("circuits").join(format!("{rel}.cir"))).unwrap();
    let c = tspice_netlist::elaborate(&n, &Default::default())
        .unwrap()
        .circuits;
    let ds = simulate(&c);
    let raw = Raw::read(&root.join("golden").join(rel).join(format!("{stem}.raw")));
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
