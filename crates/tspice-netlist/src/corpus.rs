//! Corpus checking helpers (used by `examples/corpus.rs` and the ignored
//! `tests/corpus.rs`). The corpus is LTspice's own library tree, which is not
//! in the repository.

use std::path::{Path, PathBuf};

use crate::diag::{Severity, render_all};
use crate::source::{SourceFile, SourceMap, decode, detect_protected};

/// Outcome of a corpus run.
#[derive(Debug, Default)]
pub struct Report {
    pub files: usize,
    pub skipped_protected: usize,
    pub skipped_binary: usize,
    pub parsed_ok: usize,
    /// (file, rendered diagnostics)
    pub failures: Vec<(PathBuf, String)>,
    pub subckts: usize,
    pub subckts_ok: usize,
    /// Subcircuits that only fail because they need instance parameters
    /// (`No such parameter defined`), which the symbol normally supplies.
    pub subckts_need_params: usize,
    pub elab_failures: Vec<(PathBuf, String)>,
}

impl Report {
    pub fn plain(&self) -> usize {
        self.files - self.skipped_protected - self.skipped_binary
    }
    pub fn summary(&self) -> String {
        let plain = self.plain();
        let fail = self.failures.len();
        let mut s = format!(
            "files: {}  protected (skipped): {}  binary (skipped): {}  plain: {}\nparse OK: {}  parse failures: {} ({:.2}%)",
            self.files,
            self.skipped_protected,
            self.skipped_binary,
            plain,
            self.parsed_ok,
            fail,
            if plain > 0 {
                100.0 * fail as f64 / plain as f64
            } else {
                0.0
            }
        );
        if self.subckts > 0 {
            s.push_str(&format!(
                "\nsubckts elaborated: {}  OK: {}  need instance params: {}  other failures: {} ({:.2}%)",
                self.subckts,
                self.subckts_ok,
                self.subckts_need_params,
                self.elab_failures.len(),
                100.0 * self.elab_failures.len() as f64 / self.subckts as f64
            ));
        }
        s
    }
}

/// `$TSPICE_CORPUS` (colon separated) or the main checkout's extracted
/// library (`sub` and `cmp`).
pub fn default_dirs() -> Vec<PathBuf> {
    if let Ok(v) = std::env::var("TSPICE_CORPUS") {
        return v.split(':').map(PathBuf::from).collect();
    }
    let base = PathBuf::from("/Users/noah/Code/turbo-spice/re/extract/lib/lib");
    vec![base.join("sub"), base.join("cmp")]
}

const EXTS: &[&str] = &[
    "cir", "net", "sp", "lib", "sub", "mod", "inc", "bjt", "dio", "mos", "jft",
];

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            collect(&p, out);
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| EXTS.contains(&e.to_ascii_lowercase().as_str()))
        {
            out.push(p);
        }
    }
}

/// Binary data that is not text in any supported encoding (GUI databases).
fn is_binary(bytes: &[u8]) -> bool {
    let (text, enc) = decode(bytes);
    let _ = enc;
    let n = text.chars().take(4096).count().max(1);
    let ctrl = text
        .chars()
        .take(4096)
        .filter(|&c| (c as u32) < 32 && !matches!(c, '\n' | '\r' | '\t' | '\x0c' | '\x1a'))
        .count();
    ctrl * 20 > n
}

/// Parse (and optionally elaborate) every library file under `dirs`.
pub fn run(dirs: &[PathBuf], elab: bool) -> Report {
    let mut files = Vec::new();
    for d in dirs {
        collect(d, &mut files);
    }
    let mut r = Report::default();
    for path in files {
        r.files += 1;
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if detect_protected(&bytes).is_some() {
            r.skipped_protected += 1;
            continue;
        }
        if is_binary(&bytes) {
            r.skipped_binary += 1;
            continue;
        }
        let (text, enc) = decode(&bytes);
        let mut sm = SourceMap::default();
        let id = sm.add(SourceFile::new(path.clone(), text, enc));
        let (_, stmts, diags) = crate::parser::parse_source(&sm, id, false);
        let errs: Vec<_> = diags
            .into_iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        if errs.is_empty() {
            r.parsed_ok += 1;
        } else {
            r.failures.push((path.clone(), render_all(&errs, &sm)));
        }
        if elab {
            elaborate_subckts(&path, &stmts, &mut r);
        }
    }
    r
}

/// Instantiate each top-level `.subckt` of a library with dummy nodes.
fn elaborate_subckts(path: &Path, stmts: &[crate::ast::Stmt], r: &mut Report) {
    use crate::ast::StmtKind;
    let mut defs: Vec<(String, usize)> = Vec::new();
    for s in stmts {
        if let StmtKind::Subckt(d) = &s.kind {
            defs.push((d.name.clone(), d.ports.len()));
        }
    }
    for (name, nports) in defs {
        r.subckts += 1;
        let ports: Vec<String> = (0..nports).map(|i| format!("p{i}")).collect();
        let text = format!(
            "* corpus\n.lib \"{}\"\nX1 {} {}\n.op\n",
            path.display(),
            ports.join(" "),
            name
        );
        let n = crate::parse_str(&text, "corpus.cir");
        match crate::elaborate(&n, &crate::ElabOptions::default()) {
            Ok(_) => r.subckts_ok += 1,
            Err(e) => {
                let only_params = e.diagnostics.iter().filter(|d| d.is_error()).all(|d| {
                    d.code == crate::diag::DiagCode::UndefinedParam
                        && d.message.starts_with("No such parameter")
                });
                if only_params {
                    r.subckts_need_params += 1;
                } else {
                    r.elab_failures
                        .push((path.to_path_buf(), format!("{name}: {e}")));
                }
            }
        }
    }
}
