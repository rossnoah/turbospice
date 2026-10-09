//! Loading: `.include`/`.lib` resolution and building definition scopes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use tspice_expr::fold;

use crate::ast::*;
use crate::diag::{DiagCode, Diagnostic, Severity};
use crate::parser::parse_source;
use crate::source::{FileId, Protected, SourceFile, SourceMap, Span, decode, detect_protected};

use super::ElabOptions;

/// Definitions visible at one level (top level or one `.subckt` body).
#[derive(Debug, Default)]
pub(crate) struct Scope {
    pub params: Vec<ParamDef>,
    pub funcs: Vec<(FuncDef, Span)>,
    pub models: Vec<(ModelStmt, Span, String)>,
    pub subckts: HashMap<String, Rc<SubcktEntry>>,
    pub elements: Vec<(ElementStmt, Span)>,
    /// `.ic`/`.nodeset` and `.machine` in a `.subckt` body, applied per
    /// instance.
    pub inits: Vec<Stmt>,
    /// Top-level directives (analyses, options, steps, ...).
    pub directives: Vec<Stmt>,
    pub globals: Vec<String>,
}

#[derive(Debug)]
pub(crate) struct SubcktEntry {
    pub name: String,
    pub ports: Vec<(String, Span)>,
    pub params: Vec<ParamDef>,
    pub scope: Scope,
    pub span: Span,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Netlist or `.include`d text: everything counts.
    Full,
    /// `.lib`: only definitions (models, subckts, params, funcs).
    Lib,
}

pub(crate) struct Loader<'o> {
    pub opts: &'o ElabOptions,
    pub sources: SourceMap,
    pub diags: Vec<Diagnostic>,
    parsed: HashMap<PathBuf, (FileId, Rc<Vec<Stmt>>)>,
    depth: usize,
}

impl<'o> Loader<'o> {
    pub fn new(opts: &'o ElabOptions, sources: SourceMap) -> Self {
        Loader {
            opts,
            sources,
            diags: Vec::new(),
            parsed: HashMap::new(),
            depth: 0,
        }
    }

    fn dir_of(&self, file: FileId) -> PathBuf {
        if (file.0 as usize) < self.sources.files.len() {
            let d = self.sources.get(file).dir();
            if d.as_os_str().is_empty() {
                return self
                    .opts
                    .base_dir
                    .clone()
                    .unwrap_or_else(|| PathBuf::from("."));
            }
            if file.0 == 0
                && let Some(b) = &self.opts.base_dir
                && !d.is_absolute()
            {
                return b.join(d);
            }
            return d;
        }
        self.opts
            .base_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("."))
    }

    /// Resolve a file name from a directive in `file`. `.include` resolves
    /// against the including file's directory; `.lib` additionally searches
    /// the configured library paths. Backslashes are accepted as separators
    /// and a case-insensitive match is tried on case-sensitive file systems.
    pub fn resolve(&self, raw: &str, file: FileId, lib: bool) -> Option<PathBuf> {
        let mut norm = raw.trim().trim_matches(['"', '\'']).replace('\\', "/");
        // Windows drive paths: under Wine `Z:` is the Unix root.
        if norm.len() > 2
            && norm.as_bytes()[1] == b':'
            && norm.as_bytes()[0].is_ascii_alphabetic()
            && norm.as_bytes()[2] == b'/'
        {
            norm = norm[2..].to_string();
        }
        let p = PathBuf::from(&norm);
        let mut candidates = Vec::new();
        if p.is_absolute() {
            candidates.push(p.clone());
        } else {
            candidates.push(self.dir_of(file).join(&p));
        }
        let search = self.opts.search_paths.iter().chain(if lib {
            self.opts.lib_paths.iter()
        } else {
            [].iter()
        });
        for sp in search {
            candidates.push(sp.join(&p));
            if let Some(name) = p.file_name() {
                candidates.push(sp.join(name));
            }
        }
        if !lib {
            for sp in &self.opts.lib_paths {
                candidates.push(sp.join(&p));
            }
        }
        candidates.into_iter().find_map(|c| existing(&c))
    }

    fn load(&mut self, path: &Path, span: Span, lib: bool) -> Option<(FileId, Rc<Vec<Stmt>>)> {
        if let Some(x) = self.parsed.get(path) {
            return Some(x.clone());
        }
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                self.diags.push(Diagnostic::error(
                    DiagCode::FileNotFound,
                    format!("Could not read {}: {e}", path.display()),
                    Some(span),
                ));
                return None;
            }
        };
        if let Some(kind) = detect_protected(&bytes) {
            let what = match kind {
                Protected::Binary => "a binary (<Binary File>) model file",
                Protected::Encrypted => "a vendor-encrypted model file",
            };
            self.diags.push(Diagnostic::error(
                DiagCode::ProtectedFile,
                format!(
                    "{} is {what}; it can only be simulated in LTspice",
                    path.display()
                ),
                Some(span),
            ));
            return None;
        }
        let (text, enc) = decode(&bytes);
        let id = self
            .sources
            .add(SourceFile::new(path.to_path_buf(), text, enc));
        let (_, stmts, mut diags) = parse_source(&self.sources, id, false);
        if lib {
            // Errors in library files only matter if the faulty definition is
            // used (24.1.10 changelog); report them as warnings.
            for d in &mut diags {
                if d.severity == Severity::Error {
                    d.severity = Severity::Warning;
                }
            }
        }
        self.diags.extend(diags);
        let r = (id, Rc::new(stmts));
        self.parsed.insert(path.to_path_buf(), r.clone());
        Some(r)
    }

    /// Add statements to a scope. `top` is true for the top-level scope of
    /// the netlist (where analyses and other directives live).
    pub fn add(&mut self, scope: &mut Scope, stmts: &[Stmt], mode: Mode, top: bool) {
        for s in stmts {
            self.add_one(scope, s, mode, top);
        }
    }

    fn add_one(&mut self, scope: &mut Scope, s: &Stmt, mode: Mode, top: bool) {
        match &s.kind {
            StmtKind::Element(e) => {
                if mode == Mode::Full {
                    scope.elements.push((e.clone(), s.span));
                }
            }
            StmtKind::Subckt(def) => {
                // LTspice rejects `.options` inside a subcircuit, used or not
                // (oracle: "Expected a sequence <directive or device
                // instantiation end of line> here."). In libraries errors are
                // warnings, as for other library syntax errors.
                for b in &def.body {
                    if matches!(b.kind, StmtKind::Options(_)) {
                        let msg = "Expected a sequence <directive or device instantiation end of line> here.";
                        self.diags.push(if mode == Mode::Lib {
                            Diagnostic::warning(DiagCode::Syntax, msg, Some(b.span))
                        } else {
                            Diagnostic::error(DiagCode::Syntax, msg, Some(b.span))
                        });
                    }
                }
                let mut sub = Scope::default();
                self.add(&mut sub, &def.body, Mode::Full, false);
                let entry = SubcktEntry {
                    name: def.name.clone(),
                    ports: def.ports.clone(),
                    params: def.params.clone(),
                    scope: sub,
                    span: s.span,
                    text: s.text.clone(),
                };
                match scope.subckts.get(&def.name) {
                    Some(prev) => {
                        if prev.span != s.span && prev.text != s.text {
                            self.diags.push(
                                Diagnostic::warning(
                                    DiagCode::Duplicate,
                                    format!("Subcircuit `{}` is defined more than once; using the first definition", def.name),
                                    Some(def.name_span),
                                )
                                .note("first defined here", Some(prev.span)),
                            );
                        }
                    }
                    None => {
                        scope.subckts.insert(def.name.clone(), Rc::new(entry));
                    }
                }
            }
            StmtKind::Model(m) => scope.models.push((m.clone(), s.span, normalize(&s.text))),
            StmtKind::Param(ps) => scope.params.extend(ps.iter().cloned()),
            StmtKind::Func(f) => scope.funcs.push((f.clone(), s.span)),
            StmtKind::Include { path, path_span } => {
                let Some(p) = self.resolve(path, s.span.file, false) else {
                    self.diags.push(Diagnostic::error(
                        DiagCode::FileNotFound,
                        format!("File not found: `{path}`"),
                        Some(*path_span),
                    ));
                    return;
                };
                self.nested(&p, *path_span, mode == Mode::Lib, |this, stmts| {
                    this.add(scope, stmts, mode, top)
                });
            }
            StmtKind::Lib {
                path,
                section,
                path_span,
            } => {
                let Some(p) = self.resolve(path, s.span.file, true) else {
                    self.diags.push(Diagnostic::error(
                        DiagCode::FileNotFound,
                        format!("File not found: `{path}`"),
                        Some(*path_span),
                    ));
                    return;
                };
                let section = section.clone();
                let span = *path_span;
                self.nested(&p, span, true, |this, stmts| match &section {
                    None => this.add(scope, stmts, Mode::Lib, top),
                    Some(sec) => {
                        let found = find_section(stmts, sec);
                        match found {
                            Some(body) => this.add(scope, body, Mode::Lib, top),
                            None => this.diags.push(Diagnostic::error(
                                DiagCode::FileNotFound,
                                format!("Library section `{sec}` not found in {}", p.display()),
                                Some(span),
                            )),
                        }
                    }
                });
            }
            StmtKind::LibSection { .. } => {}
            StmtKind::Global(names) => scope.globals.extend(names.iter().cloned()),
            StmtKind::End => {}
            // reported where the subcircuit is defined
            StmtKind::Options(_) if !top && mode == Mode::Full => {}
            // LTspice 26.1.1 applies a `.step` found in a library read at
            // the top level (oracle, coverage/directives/lib_step)
            // LTspice applies `.ic`/`.nodeset` written in a subcircuit to
            // every instance (oracle)
            StmtKind::Ic(_) | StmtKind::Nodeset(_) if !top && mode == Mode::Full => {
                scope.inits.push(s.clone())
            }
            // a `.machine` block in a subcircuit runs once per instance
            // (oracle: a toggling machine in `X1` drives `x1:out`)
            StmtKind::Machine(_) if !top && mode == Mode::Full => scope.inits.push(s.clone()),
            // a `.digital` block in a subcircuit is instantiated per instance
            StmtKind::Digital(_) if !top && mode == Mode::Full => scope.inits.push(s.clone()),
            // LTspice 26.1.1 applies a `.step` found in a `.lib` file read
            // from the top level (oracle, coverage lib_step)
            StmtKind::Step(_) if mode == Mode::Lib && top => scope.directives.push(s.clone()),
            _ => {
                if mode == Mode::Full && top {
                    scope.directives.push(s.clone());
                } else if mode == Mode::Full {
                    // LTspice refuses analyses, options, .temp, .step,
                    // .meas, .save, ... in a subcircuit body; .backanno is
                    // accepted (oracle)
                    if matches!(&s.kind, StmtKind::Other { name, .. } if name == "backanno") {
                        return;
                    }
                    self.diags.push(Diagnostic::error(
                        DiagCode::Syntax,
                        "This directive is not allowed inside a subcircuit (LTspice: \"Expected a sequence <directive or device instantiation end of line> here.\")",
                        Some(s.span),
                    ));
                }
                // In libraries, everything but definitions (and a top-level
                // `.step`, above) is ignored.
            }
        }
    }

    fn nested(&mut self, path: &Path, span: Span, lib: bool, f: impl FnOnce(&mut Self, &[Stmt])) {
        if self.depth > 40 {
            self.diags.push(Diagnostic::error(
                DiagCode::Other,
                "Files are included too deeply (recursive include?)",
                Some(span),
            ));
            return;
        }
        let Some((_, stmts)) = self.load(path, span, lib) else {
            return;
        };
        self.depth += 1;
        f(self, &stmts);
        self.depth -= 1;
    }
}

fn find_section<'a>(stmts: &'a [Stmt], name: &str) -> Option<&'a [Stmt]> {
    stmts.iter().find_map(|s| match &s.kind {
        StmtKind::LibSection { name: n, body } if fold(n) == name => Some(body.as_slice()),
        _ => None,
    })
}

/// Whitespace-normalized, case-folded statement text (for duplicate checks).
fn normalize(s: &str) -> String {
    fold(&s.split_whitespace().collect::<Vec<_>>().join(" "))
        .replace(" (", "(")
        .replace("( ", "(")
        .replace(" )", ")")
}

/// Return the path if it exists, trying a case-insensitive match of the
/// final component.
fn existing(p: &Path) -> Option<PathBuf> {
    if p.is_file() {
        return Some(p.to_path_buf());
    }
    let dir = p.parent()?;
    let name = p.file_name()?.to_string_lossy().to_lowercase();
    let rd = std::fs::read_dir(if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    })
    .ok()?;
    for e in rd.flatten() {
        if e.file_name().to_string_lossy().to_lowercase() == name && e.path().is_file() {
            return Some(e.path());
        }
    }
    None
}
