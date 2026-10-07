//! Parse every plain-text model library in an LTspice library tree and
//! report the parse-failure rate.
//!
//! ```text
//! cargo run --release -p tspice-netlist --example corpus -- [DIR...] [-v] [--elab]
//! ```
//!
//! Default directories: `$TSPICE_CORPUS` or `re/extract/lib/lib/{sub,cmp}`
//! of the main checkout. Encrypted / `<Binary File>` / binary database
//! files are skipped (see re/docs/formats/library-inventory.md).
//! With `--elab`, every `.subckt` in each file is also instantiated and
//! elaborated (catches model/param evaluation problems).

use std::path::PathBuf;

fn main() {
    let mut dirs = Vec::new();
    let mut verbose = false;
    let mut elab = false;
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "-v" => verbose = true,
            "--elab" => elab = true,
            _ => dirs.push(PathBuf::from(a)),
        }
    }
    if dirs.is_empty() {
        dirs = tspice_netlist::corpus::default_dirs();
    }
    let report = tspice_netlist::corpus::run(&dirs, elab);
    if verbose {
        for f in &report.failures {
            println!("FAIL {}\n{}", f.0.display(), f.1);
        }
        for f in &report.elab_failures {
            println!("ELAB {}\n{}", f.0.display(), f.1);
        }
    }
    println!("{}", report.summary());
}
