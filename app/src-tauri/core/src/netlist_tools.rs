//! Netlist-editor and hierarchy engine calls: the `.subckt` definitions in a
//! model library (Create Symbol, subcircuit pickers), live checking of a
//! netlist being edited, include-path resolution (Open .inc/.lib File), and
//! exporting a sheet as a subcircuit.
//!
//! Reads `tspice-netlist`'s public parser API; nothing here simulates.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tspice_netlist::ast::{Stmt, StmtKind};
use tspice_netlist::source::{Encoding, SourceFile, SourceMap};
use tspice_schematic::{NetlistOptions, Schematic};
use tspice_session::Diagnostic;

use crate::LibArgs;

// ---------------------------------------------------------------- .subckt list

#[derive(Deserialize)]
pub(crate) struct SubcktsArgs {
    /// Library file to read (used for relative paths and when `text` is absent).
    path: Option<String>,
    /// Current text (an open, possibly unsaved, document).
    text: Option<String>,
}

/// A parameter declared on a `.subckt` line (`params: gain=10`).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SubcktParam {
    pub name: String,
    /// Default value as written.
    pub default: String,
}

/// One `.subckt` definition.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct SubcktInfo {
    /// Name as written.
    pub name: String,
    /// Port names in order.
    pub ports: Vec<String>,
    pub params: Vec<SubcktParam>,
    /// 1-based line of the `.subckt` statement.
    pub line: usize,
    /// `.lib` section the definition is in, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// Comment lines (`*`) right above the definition, without the `*`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
}

/// Parse a library/netlist text without a title line (model files start
/// with statements), returning its source map and statements.
fn parse_untitled(
    text: &str,
    path: &Path,
) -> (SourceMap, Vec<Stmt>, Vec<tspice_netlist::Diagnostic>) {
    let mut sources = SourceMap::default();
    let root = sources.add(SourceFile::new(
        path.to_path_buf(),
        text.to_string(),
        Encoding::Utf8,
    ));
    let (_title, stmts, diags) = tspice_netlist::parse_source(&sources, root, false);
    (sources, stmts, diags)
}

fn read_text(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    if tspice_netlist::detect_protected(&bytes).is_some() {
        return Err(format!(
            "{path} is a protected (encrypted or binary) model file"
        ));
    }
    Ok(tspice_netlist::decode(&bytes).0)
}

/// Every `.subckt` in a model library or netlist, in file order.
pub(crate) fn subckts(a: SubcktsArgs) -> Result<Vec<SubcktInfo>, String> {
    let text = match (a.text, a.path.as_deref()) {
        (Some(t), _) => t,
        (None, Some(p)) => read_text(p)?,
        (None, None) => return Err("netlist_subckts needs a path or text".into()),
    };
    Ok(subckts_in(
        &text,
        Path::new(a.path.as_deref().unwrap_or("untitled.lib")),
    ))
}

pub fn subckts_in(text: &str, path: &Path) -> Vec<SubcktInfo> {
    let (sources, stmts, _) = parse_untitled(text, path);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    collect(&stmts, None, &sources, &lines, &mut out);
    out
}

fn collect(
    stmts: &[Stmt],
    section: Option<&str>,
    sources: &SourceMap,
    lines: &[&str],
    out: &mut Vec<SubcktInfo>,
) {
    for s in stmts {
        match &s.kind {
            StmtKind::Subckt(d) => {
                let f = sources.get(s.span.file);
                let (line, _) = f.line_col(s.span.start);
                out.push(SubcktInfo {
                    // As written (the parser folds case).
                    name: as_written(sources, d.name_span, &d.name),
                    ports: d
                        .ports
                        .iter()
                        .map(|(p, sp)| as_written(sources, *sp, p))
                        .collect(),
                    params: d
                        .params
                        .iter()
                        .map(|p| SubcktParam {
                            name: sources
                                .snippet(p.span)
                                .split('=')
                                .next()
                                .unwrap_or(&p.name)
                                .trim()
                                .to_string(),
                            default: sources.snippet(p.value.span).trim().to_string(),
                        })
                        .collect(),
                    line,
                    section: section.map(str::to_string),
                    description: comment_above(lines, line),
                });
            }
            StmtKind::LibSection { name, body } => collect(body, Some(name), sources, lines, out),
            _ => {}
        }
    }
}

fn as_written(sources: &SourceMap, span: tspice_netlist::source::Span, folded: &str) -> String {
    let s = sources.snippet(span).trim();
    if s.eq_ignore_ascii_case(folded) {
        s.to_string()
    } else {
        folded.to_string()
    }
}

/// The run of `*` comment lines directly above 1-based `line`.
fn comment_above(lines: &[&str], line: usize) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut i = line.saturating_sub(1);
    while i > 0 {
        let l = lines[i - 1].trim();
        let Some(c) = l.strip_prefix('*') else { break };
        let c = c.trim_matches(['*', ' ', '\t']);
        if !c.is_empty() {
            out.push(c);
        }
        i -= 1;
        if out.len() >= 6 {
            break;
        }
    }
    out.reverse();
    out.join(" ")
}

// ---------------------------------------------------------------- live check

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CheckArgs {
    path: Option<String>,
    text: String,
    /// A model library (`.lib`/`.sub`/...): no title line, no circuit, so
    /// only syntax is checked.
    #[serde(default)]
    library: bool,
    #[serde(flatten)]
    lib: LibArgs,
}

/// Problems in a netlist as it is being edited: parse errors (unknown
/// directives, bad syntax) and, for a circuit deck, elaboration problems
/// (undefined models and subcircuits, missing include files, …).
pub(crate) fn check(a: CheckArgs) -> Vec<Diagnostic> {
    let path = PathBuf::from(a.path.as_deref().unwrap_or("untitled.cir"));
    if a.library {
        let (sources, _, diags) = parse_untitled(&a.text, &path);
        return tspice_session::diag::from_netlist_all(&diags, &sources);
    }
    let config = crate::sim::session_config(&a.lib);
    let library = config.symbol_library();
    match tspice_session::pipeline::check(&path, Some(&a.text), &config, &library) {
        Ok(d) => d
            .into_iter()
            // Problems in other files (includes) are shown at the include line by the parser.
            .filter(|d| {
                d.file
                    .as_deref()
                    .is_none_or(|f| same_file(Path::new(f), &path))
            })
            .collect(),
        Err(e) => vec![Diagnostic::new(
            tspice_session::Severity::Error,
            "io",
            e.to_string(),
        )],
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    let abs = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    abs(a) == abs(b)
}

// ---------------------------------------------------------------- includes

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolveArgs {
    /// The netlist containing the directive.
    path: Option<String>,
    /// File name as written in the `.include`/`.lib` directive.
    file: String,
    /// `.lib` (searches the library folders too) rather than `.include`.
    #[serde(default)]
    lib: bool,
    #[serde(flatten)]
    libs: LibArgs,
}

/// Resolve an include the way the simulator does: the including file's
/// folder, then the search paths, then (for `.lib`) the library folders
/// (`lib/cmp`, `lib/sub`). Backslashes are separators; a case-insensitive
/// match is tried. `None` when no file exists.
pub(crate) fn resolve(a: ResolveArgs) -> Option<String> {
    let config = crate::sim::session_config(&a.libs);
    let base = a
        .path
        .as_deref()
        .and_then(|p| Path::new(p).parent())
        .map(Path::to_path_buf);
    let opts = config.elab_options(base.as_deref());
    resolve_in(
        &a.file,
        base.as_deref(),
        &opts.search_paths,
        &opts.lib_paths,
        a.lib,
    )
    .map(|p| p.to_string_lossy().into_owned())
}

pub fn resolve_in(
    raw: &str,
    base: Option<&Path>,
    search: &[PathBuf],
    lib_paths: &[PathBuf],
    lib: bool,
) -> Option<PathBuf> {
    let mut norm = raw.trim().trim_matches(['"', '\'']).replace('\\', "/");
    if norm.len() > 2
        && norm.as_bytes()[1] == b':'
        && norm.as_bytes()[0].is_ascii_alphabetic()
        && norm.as_bytes()[2] == b'/'
    {
        norm = norm[2..].to_string();
    }
    if norm.is_empty() {
        return None;
    }
    let p = PathBuf::from(&norm);
    let mut candidates = Vec::new();
    if p.is_absolute() {
        candidates.push(p.clone());
    } else if let Some(b) = base {
        candidates.push(b.join(&p));
    }
    for sp in search.iter().chain(lib_paths.iter().filter(|_| lib)) {
        candidates.push(sp.join(&p));
        if let Some(name) = p.file_name() {
            candidates.push(sp.join(name));
        }
    }
    if !lib {
        for sp in lib_paths {
            candidates.push(sp.join(&p));
        }
    }
    candidates.into_iter().find_map(|c| existing(&c))
}

fn existing(p: &Path) -> Option<PathBuf> {
    if p.is_file() {
        return Some(p.to_path_buf());
    }
    let dir = p.parent()?;
    let name = p.file_name()?.to_str()?;
    tspice_schematic::library::find_file_ci(dir, name)
}

// ---------------------------------------------------------------- export as subcircuit

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchematicSubcktArgs {
    path: Option<String>,
    schematic: Schematic,
    /// Subcircuit name (default: the file's base name).
    name: Option<String>,
    #[serde(flatten)]
    lib: LibArgs,
}

pub(crate) fn schematic_subckt(a: SchematicSubcktArgs) -> tspice_schematic::NetlistResult {
    let lib = crate::library(&a.lib);
    let path = a.path.as_deref().map(Path::new);
    let name = a
        .name
        .filter(|n| !n.trim().is_empty())
        .or_else(|| {
            path.and_then(|p| p.file_stem())
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "sheet".into());
    tspice_schematic::netlist::netlist_subckt(
        &a.schematic,
        path,
        &lib,
        &NetlistOptions::default(),
        &name,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIB: &str = "* Vendor-style test library (our own)\n\n\
        * Generic op amp, single pole\n\
        .subckt OPA_TEST inp inn out vcc vee params: gbw=1Meg avol={1e5}\n\
        E1 out 0 inp inn {avol}\n\
        .ends OPA_TEST\n\
        \n\
        .SUBCKT diode_pair a\n\
        + k\n\
        D1 a k dmod\n\
        .model dmod D\n\
        .ENDS\n";

    #[test]
    fn lists_subckts_with_ports_params_and_lines() {
        let s = subckts_in(LIB, Path::new("/tmp/vendor.lib"));
        assert_eq!(s.len(), 2, "{s:?}");
        assert_eq!(s[0].name, "OPA_TEST");
        assert_eq!(s[0].ports, ["inp", "inn", "out", "vcc", "vee"]);
        assert_eq!(
            s[0].params,
            [
                SubcktParam {
                    name: "gbw".into(),
                    default: "1Meg".into()
                },
                SubcktParam {
                    name: "avol".into(),
                    default: "{1e5}".into()
                }
            ]
        );
        assert_eq!(s[0].line, 4);
        assert_eq!(s[0].description, "Generic op amp, single pole");
        assert_eq!(s[1].name, "diode_pair");
        assert_eq!(s[1].ports, ["a", "k"]);
        assert_eq!(s[1].line, 8);
    }

    #[test]
    fn subckts_inside_lib_sections() {
        let t = ".lib fast\n.subckt f1 a b\nR1 a b 1\n.ends\n.endl\n";
        let s = subckts_in(t, Path::new("x.lib"));
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].section.as_deref(), Some("fast"));
    }

    #[test]
    fn check_flags_a_typo_on_its_line() {
        let d = check(CheckArgs {
            path: Some("/tmp/tspice-check.cir".into()),
            text: "* t\nV1 a 0 1\nR1 a 0 1k\n.tarn 1m\n.end\n".into(),
            library: false,
            lib: LibArgs::default(),
        });
        let typo = d
            .iter()
            .find(|d| d.line == Some(4))
            .expect("diagnostic on line 4");
        assert!(typo.message.to_lowercase().contains("tarn"), "{d:?}");
        // A model library is checked for syntax only (no title, no analysis).
        let d = check(CheckArgs {
            path: Some("/tmp/x.lib".into()),
            text: LIB.into(),
            library: true,
            lib: LibArgs::default(),
        });
        assert!(d.is_empty(), "{d:?}");
    }

    #[test]
    fn resolves_includes_case_insensitively_and_on_search_paths() {
        let d = std::env::temp_dir().join(format!("tspice-resolve-{}", std::process::id()));
        let lib = d.join("libdir");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(d.join("Models.LIB"), "*").unwrap();
        std::fs::write(lib.join("other.sub"), "*").unwrap();
        assert_eq!(
            resolve_in("models.lib", Some(&d), &[], &[], false)
                .map(|p| p.to_string_lossy().to_lowercase()),
            Some(d.join("models.lib").to_string_lossy().to_lowercase())
        );
        assert_eq!(
            resolve_in(
                "sub\\other.sub",
                Some(&d),
                &[],
                std::slice::from_ref(&lib),
                true
            ),
            Some(lib.join("other.sub"))
        );
        assert_eq!(resolve_in("nope.lib", Some(&d), &[], &[], true), None);
        std::fs::remove_dir_all(&d).ok();
    }
}
