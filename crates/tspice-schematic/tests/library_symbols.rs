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
        if s.attr("Prefix")
            .is_some_and(|p| p.trim().eq_ignore_ascii_case("A"))
        {
            // A-devices have eight fixed netlist slots; like LTspice's
            // symbols, ours list only the pins they use (gaps allowed)
            assert!(
                orders.windows(2).all(|w| w[0] < w[1])
                    && orders.first().is_none_or(|&o| o >= 1)
                    && orders.last().is_none_or(|&o| o <= 8),
                "{}: A-device SpiceOrder {orders:?}",
                f.display()
            );
        } else {
            assert_eq!(
                orders,
                (1..=orders.len() as i32).collect::<Vec<_>>(),
                "{}",
                f.display()
            );
        }
    }
}

/// LTspice's symbol at `rel` (names compared case-insensitively, as on
/// LTspice's file systems), or `None` when LTspice does not ship one.
fn ltspice_symbol(root: &Path, rel: &Path) -> Option<Symbol> {
    let mut dir = root.to_path_buf();
    let n = rel.components().count();
    for (i, c) in rel.components().enumerate() {
        let want = c.as_os_str().to_string_lossy().to_lowercase();
        let hit = std::fs::read_dir(&dir).ok()?.flatten().find(|e| {
            e.file_name().to_string_lossy().to_lowercase() == want
                && (i + 1 == n) != e.path().is_dir()
        })?;
        dir = hit.path();
    }
    Symbol::read(&dir).ok()
}

/// Pin positions/names/order and netlisting attributes must match LTspice's
/// symbol of the same name; the artwork must not be a copy. Symbols LTspice
/// does not ship (our own parts) have nothing to match and are skipped.
#[test]
#[ignore]
fn pin_compatible_with_ltspice() {
    let ref_root = PathBuf::from(
        std::env::var("TSPICE_LTSPICE_SYM")
            .unwrap_or("/Users/noah/Code/turbo-spice/re/extract/lib/lib/sym".into()),
    );
    assert!(
        ref_root.is_dir(),
        "no LTspice symbols at {}",
        ref_root.display()
    );
    let mut compared = 0;
    for f in all() {
        let rel = f.strip_prefix(lib()).unwrap();
        let Some(theirs) = ltspice_symbol(&ref_root, rel) else {
            continue;
        };
        compared += 1;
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
    assert!(compared > 0, "no symbol has an LTspice counterpart");
}
