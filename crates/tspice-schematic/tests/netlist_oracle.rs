//! Differential netlist tests against LTspice `-netlist` output.
//!
//! - `committed_goldens`: our own schematics in `conformance/circuits/schematic/`
//!   (plus the user's drafts) against goldens in `conformance/golden/netlist/`,
//!   using only the symbols we ship in `library/sym`. Runs everywhere.
//! - `adi_examples` (`#[ignore]`): ADI example schematics sampled into the
//!   git-ignored `conformance/work/netlist-adi/` by
//!   `conformance/harness/netlist_oracle.py`, resolved against the local
//!   LTspice library. Prints the exact-match rate.
//!
//! The two header comment lines (path, generator) are not compared.

use std::path::{Path, PathBuf};

use tspice_schematic::library::{LibraryConfig, SymbolLibrary};
use tspice_schematic::netlist::{NetlistOptions, netlist_file};

const LTSPICE_LIB_DISPLAY: &str = "C:\\users\\crossover\\AppData\\Local\\LTspice\\lib";
const LOCAL_LTSPICE_SYM: &str = "/Users/noah/Code/turbo-spice/re/extract/lib/lib/sym";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn body(text: &str) -> Vec<String> {
    text.lines()
        .skip(2)
        .map(|l| l.trim_end_matches('\r').to_string())
        .collect()
}

/// Compare; returns the first differing line pair on mismatch.
fn compare(ours: &str, golden: &str) -> Result<(), String> {
    let (a, b) = (body(ours), body(golden));
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).map(String::as_str).unwrap_or("<eof>");
        let y = b.get(i).map(String::as_str).unwrap_or("<eof>");
        if x != y {
            return Err(format!("line {}:\n  ours:   {x}\n  ltspice: {y}", i + 3));
        }
    }
    Ok(())
}

fn opts() -> NetlistOptions {
    NetlistOptions {
        lib_root_display: Some(LTSPICE_LIB_DISPLAY.into()),
        ..Default::default()
    }
}

#[test]
fn committed_goldens() {
    let circuits = repo().join("conformance/circuits/schematic");
    let golden = repo().join("conformance/golden/netlist");
    let lib = SymbolLibrary::new(LibraryConfig::with_lib_root(repo().join("library/sym")));
    let mut n = 0;
    let mut failures = Vec::new();
    let Ok(rd) = std::fs::read_dir(&circuits) else {
        return;
    };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        if f.extension().is_none_or(|e| e != "asc") {
            continue;
        }
        let g = golden.join(f.with_extension("net").file_name().unwrap());
        let Ok(gtext) = std::fs::read(&g) else {
            continue;
        };
        n += 1;
        let ours = netlist_file(&f, &lib, &opts()).unwrap();
        if let Err(e) = compare(&ours.text, &String::from_utf8_lossy(&gtext)) {
            failures.push(format!("{}: {e}", f.display()));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {n} netlists differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
#[ignore]
fn adi_examples() {
    let work = repo().join("conformance/work/netlist-adi");
    // Prefer the oracle's own library (inside the Wine bottle): it can be
    // newer than the extracted copy.
    let home = std::env::var("HOME").unwrap_or_default();
    let bottle = PathBuf::from(home)
        .join("Library/Application Support/LTspice/Bottles/ltspice/drive_c/users/crossover/AppData/Local/LTspice/lib/sym");
    let root = std::env::var("TSPICE_LTSPICE_SYM")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            if bottle.is_dir() {
                bottle
            } else {
                PathBuf::from(LOCAL_LTSPICE_SYM)
            }
        });
    let lib = SymbolLibrary::new(LibraryConfig::with_lib_root(root));
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&work)
        .expect("run netlist_oracle.py first")
        .flatten()
        .map(|e| e.path())
        .collect();
    dirs.sort();
    let (mut total, mut ok) = (0, 0);
    let mut report = String::new();
    for d in dirs {
        let Some(stem) = d
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.split_once('_'))
            .map(|(_, s)| s.to_string())
        else {
            continue;
        };
        let asc = d.join(format!("{stem}.asc"));
        let net = d.join(format!("{stem}.net"));
        let Ok(golden) = std::fs::read(&net) else {
            continue;
        };
        total += 1;
        let ours = netlist_file(&asc, &lib, &opts()).unwrap();
        match compare(&ours.text, &String::from_utf8_lossy(&golden)) {
            Ok(()) => ok += 1,
            Err(e) => report += &format!("== {}\n{e}\n", d.display()),
        }
    }
    std::fs::write(work.join("../netlist-adi-report.txt"), &report).ok();
    println!(
        "netlist exact match: {ok}/{total} ({:.1}%)",
        100.0 * ok as f64 / total.max(1) as f64
    );
    print!("{}", report.lines().take(60).collect::<Vec<_>>().join("\n"));
    assert!(total > 0);
}
