//! Print the netlist of a schematic (dev tool).
//!
//! usage: cargo run -p tspice-schematic --example netlist -- file.asc [--lib DIR] [--pins]

use std::path::PathBuf;

use tspice_schematic::Schematic;
use tspice_schematic::asc::AscItem;
use tspice_schematic::connectivity::{Connectivity, pin_points};
use tspice_schematic::library::{LibraryConfig, SymbolLibrary};
use tspice_schematic::netlist::{NetlistOptions, netlist_file};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut file = None;
    let mut lib = PathBuf::from("/Users/noah/Code/turbo-spice/re/extract/lib/lib/sym");
    let mut pins = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--lib" => lib = PathBuf::from(args.next().expect("--lib DIR")),
            "--pins" => pins = true,
            _ => file = Some(PathBuf::from(a)),
        }
    }
    let file = file.expect("schematic path");
    let library = SymbolLibrary::new(LibraryConfig::with_lib_root(&lib));
    let opts = NetlistOptions {
        lib_root_display: Some("C:\\users\\crossover\\AppData\\Local\\LTspice\\lib".into()),
        ..Default::default()
    };
    let r = netlist_file(&file, &library, &opts).expect("read");
    print!("{}", r.text);
    for d in &r.diagnostics {
        eprintln!("diagnostic: {d}");
    }
    if pins {
        let sch = Schematic::read(&file).unwrap();
        let dir = file.parent();
        let syms: Vec<_> = sch
            .items
            .iter()
            .map(|it| match it {
                AscItem::Symbol(s) => library.resolve(&s.name, dir).map(|r| r.symbol),
                _ => None,
            })
            .collect();
        let conn = Connectivity::build(&sch, |i| syms[i].as_deref());
        for (i, it) in sch.items.iter().enumerate() {
            if let (AscItem::Symbol(s), Some(sym)) = (it, &syms[i]) {
                let pts = pin_points(s, sym);
                for (k, (p, pin)) in pts.iter().zip(sym.pins()).enumerate() {
                    let n = conn
                        .net_of_pin(i, k)
                        .map(|n| n.name.as_str())
                        .unwrap_or("?");
                    eprintln!(
                        "{} {} ({},{}) -> {}",
                        s.inst_name(),
                        pin.name(),
                        p.x,
                        p.y,
                        n
                    );
                }
            }
        }
    }
}
