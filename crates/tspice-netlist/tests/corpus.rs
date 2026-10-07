//! Parse LTspice's plain-text libraries. The corpus is not in the repository:
//! run with `cargo test -p tspice-netlist --release -- --ignored corpus`
//! (set `TSPICE_CORPUS=dir1:dir2` to override the location).

#[test]
#[ignore = "needs the LTspice library corpus (re/extract), not in the repo"]
fn corpus_parses() {
    let dirs = tspice_netlist::corpus::default_dirs();
    if !dirs.iter().any(|d| d.is_dir()) {
        eprintln!("corpus not found at {dirs:?}; skipping");
        return;
    }
    let r = tspice_netlist::corpus::run(&dirs, false);
    println!("{}", r.summary());
    for (p, d) in r.failures.iter().take(20) {
        println!("FAIL {}\n{d}", p.display());
    }
    assert!(r.plain() > 0);
    assert!(
        r.failures.is_empty(),
        "{} plain files failed to parse",
        r.failures.len()
    );
}
