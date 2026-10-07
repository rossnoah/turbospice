//! Checks on the symbols we ship in `library/sym`.

use std::path::{Path, PathBuf};

use tspice_schematic::Symbol;
use tspice_schematic::geom::GRID;

fn lib() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../library/sym")
}

fn symbols(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            symbols(&p, out);
        } else if p.extension().is_some_and(|x| x == "asy") {
            out.push(p);
        }
    }
}

fn all() -> Vec<PathBuf> {
    let mut v = Vec::new();
    symbols(&lib(), &mut v);
    v.sort();
    v
}

#[test]
fn shipped_symbols_are_well_formed() {
    let files = all();
    assert!(files.len() >= 40, "only {} symbols", files.len());
    for f in files {
        let bytes = std::fs::read(&f).unwrap();
        let s = Symbol::parse(&bytes);
        assert!(
            s.diagnostics.is_empty(),
            "{}: {:?}",
            f.display(),
            s.diagnostics
        );
        let canon = s.to_canonical_text();
        let orig = String::from_utf8_lossy(&bytes);
        if let Some((a, b)) = canon.lines().zip(orig.lines()).find(|(a, b)| a != b) {
            panic!("{} is not canonical: {a:?} vs {b:?}", f.display());
        }
        assert_eq!(canon, orig, "{} is not canonical", f.display());
        assert!(s.attr("Prefix").is_some(), "{} has no Prefix", f.display());
        let mut orders: Vec<i32> = s.pins().map(|p| p.order().expect("SpiceOrder")).collect();
        for p in s.pins() {
            assert!(
                p.pos.on_grid(GRID),
                "{}: pin {} off grid",
                f.display(),
                p.name()
            );
        }
        orders.sort_unstable();
        assert_eq!(
            orders,
            (1..=orders.len() as i32).collect::<Vec<_>>(),
            "{}",
            f.display()
        );
    }
}

/// Pin positions/names/order and netlisting attributes must match LTspice's
/// symbol of the same name; the artwork must not be a copy.
#[test]
#[ignore]
fn pin_compatible_with_ltspice() {
    let ref_root = PathBuf::from(
        std::env::var("TSPICE_LTSPICE_SYM")
            .unwrap_or("/Users/noah/Code/turbo-spice/re/extract/lib/lib/sym".into()),
    );
    for f in all() {
        let rel = f.strip_prefix(lib()).unwrap();
        let theirs = Symbol::read(ref_root.join(rel))
            .unwrap_or_else(|_| panic!("no LTspice symbol {}", rel.display()));
        let ours = Symbol::read(&f).unwrap();
        let pins = |s: &Symbol| {
            let mut v: Vec<(i32, i32, String, Option<i32>)> = s
                .pins()
                .map(|p| (p.pos.x, p.pos.y, p.name().to_string(), p.order()))
                .collect();
            v.sort();
            v
        };
        assert_eq!(pins(&ours), pins(&theirs), "{}: pins differ", rel.display());
        for k in [
            "Prefix",
            "Value",
            "Value2",
            "SpiceModel",
            "SpiceLine",
            "SpiceLine2",
            "ModelFile",
        ] {
            let norm = |v: Option<&str>| v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            assert_eq!(
                norm(ours.attr(k)),
                norm(theirs.attr(k)),
                "{}: {k} differs",
                rel.display()
            );
        }
        assert_eq!(ours.is_block(), theirs.is_block(), "{}", rel.display());
        let shapes = |s: &Symbol| s.shapes().map(|x| x.to_line()).collect::<Vec<_>>();
        let (a, b) = (shapes(&ours), shapes(&theirs));
        let common = a.iter().filter(|l| b.contains(l)).count();
        assert!(
            common * 2 < a.len().max(1),
            "{}: artwork too close to LTspice's ({common}/{})",
            rel.display(),
            a.len()
        );
    }
}
