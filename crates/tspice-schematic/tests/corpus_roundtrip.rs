//! Round-trip every `.asc`/`.asy`/`.plt` in the local LTspice corpora.
//!
//! The corpora are ADI material and are not in the repository, so this test is
//! `#[ignore]`d. Run it with `cargo test -p tspice-schematic -- --ignored corpus`.
//! The byte-exact check uses the record-preserving writer (`to_text` +
//! re-encode), not the "return the original bytes" shortcut.

use std::path::{Path, PathBuf};

use tspice_schematic::text::encode;
use tspice_schematic::{PlotSettings, Schematic, Symbol};

const ROOTS: &[&str] = &[
    "/Users/noah/Code/turbo-spice/re/extract/examples",
    "/Users/noah/Code/turbo-spice/re/extract/lib/lib",
    "/Users/noah/Documents/LTspice",
];

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn ext(p: &Path) -> String {
    p.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

#[test]
#[ignore]
fn corpus_roundtrip() {
    let mut files = Vec::new();
    for r in ROOTS {
        walk(Path::new(r), &mut files);
    }
    let mut stats = std::collections::BTreeMap::<String, (usize, usize, usize)>::new();
    let mut failures = Vec::new();
    for f in &files {
        let e = ext(f);
        if !matches!(e.as_str(), "asc" | "asy" | "plt") {
            continue;
        }
        let bytes = std::fs::read(f).unwrap();
        let (out, diags, json_ok) = match e.as_str() {
            "asc" => {
                let s = Schematic::parse(&bytes);
                let j: Schematic =
                    serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
                let json_ok = encode(&j.to_text(), j.source.encoding).0 == bytes;
                (
                    encode(&s.to_text(), s.source.encoding).0,
                    s.diagnostics.len(),
                    json_ok,
                )
            }
            "asy" => {
                let s = Symbol::parse(&bytes);
                let j: Symbol = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
                let json_ok = encode(&j.to_text(), j.source.encoding).0 == bytes;
                (
                    encode(&s.to_text(), s.source.encoding).0,
                    s.diagnostics.len(),
                    json_ok,
                )
            }
            _ => {
                let s = PlotSettings::parse(&bytes);
                let j: PlotSettings =
                    serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
                let json_ok = encode(&j.to_text(), j.source.encoding).0 == bytes;
                (
                    encode(&s.to_text(), s.source.encoding).0,
                    s.diagnostics.len(),
                    json_ok,
                )
            }
        };
        let st = stats.entry(e.clone()).or_default();
        st.0 += 1;
        if out == bytes && json_ok {
            st.1 += 1;
        } else {
            failures.push(f.display().to_string());
        }
        if diags > 0 {
            st.2 += 1;
        }
    }
    for (e, (n, ok, d)) in &stats {
        println!("{e}: {ok}/{n} byte-exact, {d} files with diagnostics");
    }
    for f in failures.iter().take(20) {
        println!("MISMATCH {f}");
    }
    assert!(
        stats.values().map(|s| s.0).sum::<usize>() > 0,
        "no corpus files found"
    );
    assert!(
        failures.is_empty(),
        "{} files did not round-trip",
        failures.len()
    );
}
