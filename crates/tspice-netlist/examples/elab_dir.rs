//! Elaborate every `.cir` in a directory and compare acceptance with the
//! LTspice `.log` next to it (a log with "Total elapsed time" = accepted).
//!
//! ```text
//! cargo run -p tspice-netlist --example elab_dir -- conformance/circuits/questions [-v]
//! ```

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("usage: elab_dir <dir> [-v]"));
    let verbose = args.any(|a| a == "-v");
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("read dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "cir"))
        .collect();
    entries.sort();
    let (mut agree, mut total) = (0, 0);
    for p in entries {
        let log = p.with_extension("log");
        let Ok(bytes) = std::fs::read(&log) else {
            continue;
        };
        let (text, _) = tspice_netlist::decode(&bytes);
        let lt_ok = text.contains("Total elapsed time");
        let ours = match tspice_netlist::parse_file(&p) {
            Ok(n) => tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
                .map(|_| ())
                .map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        total += 1;
        let same = lt_ok == ours.is_ok();
        if same {
            agree += 1;
        }
        if !same || verbose {
            println!(
                "{} {}: ltspice={} ours={}",
                if same { "  " } else { "!!" },
                p.file_name().unwrap().to_string_lossy(),
                if lt_ok { "ok" } else { "error" },
                if ours.is_ok() { "ok" } else { "error" }
            );
            if !same {
                if let Err(e) = &ours {
                    println!("{}", e.lines().take(6).collect::<Vec<_>>().join("\n"));
                } else {
                    let errs: Vec<&str> = text
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .skip(1)
                        .take(6)
                        .collect();
                    println!("    ltspice: {}", errs.join("\n    "));
                }
            }
        }
    }
    println!("agreement: {agree}/{total}");
}
