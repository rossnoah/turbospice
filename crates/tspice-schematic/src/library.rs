//! Symbol library resolution and indexing.
//!
//! LTspice looks for a symbol named on a `SYMBOL` line in, by priority
//! (help: "Search Paths"):
//! 1. the folder of the schematic (and its subfolders),
//! 2. the user's symbol search paths,
//! 3. the user folder (`Documents/LTspice`),
//! 4. the installed library `lib/sym`.
//!
//! Names are matched case-insensitively. Any run of `\` or `/` is one
//! separator. The directory part is only a hint: `LTC7050` resolves to
//! `PowerProducts/LTC7050.asy`, and a stale directory falls back to the bare
//! name (format spec asc.md §8).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::asy::Symbol;

/// Where symbols are searched.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LibraryConfig {
    /// Extra symbol folders (Settings › Search Paths), searched recursively.
    pub user_paths: Vec<PathBuf>,
    /// The installed library's `sym` folder (LTspice: `%LOCALAPPDATA%\LTspice\lib\sym`).
    pub lib_sym_root: Option<PathBuf>,
    /// Search subfolders of the schematic's folder (LTspice default: yes).
    #[serde(default = "yes")]
    pub schematic_subdirs: bool,
}

fn yes() -> bool {
    true
}

impl LibraryConfig {
    /// Configuration with just an installed-library root.
    pub fn with_lib_root(root: impl Into<PathBuf>) -> Self {
        LibraryConfig {
            user_paths: Vec::new(),
            lib_sym_root: Some(root.into()),
            schematic_subdirs: true,
        }
    }
}

/// Normalize a symbol name: separators become `/`, `.asy` is stripped.
pub fn normalize_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_sep = false;
    for c in name.chars() {
        if c == '\\' || c == '/' {
            if !last_sep && !out.is_empty() {
                out.push('/');
            }
            last_sep = true;
        } else {
            out.push(c);
            last_sep = false;
        }
    }
    let lower = out.to_ascii_lowercase();
    if lower.ends_with(".asy") {
        out.truncate(out.len() - 4);
    }
    out
}

/// The final path component of a normalized name.
pub fn bare_name(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

/// How a symbol was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResolutionKind {
    /// The path as written, under some root.
    Exact,
    /// By bare name (the directory part was missing or stale).
    BareName,
}

/// A symbol found on disk.
#[derive(Debug, Clone)]
pub struct ResolvedSymbol {
    pub path: PathBuf,
    /// The root folder it was found under.
    pub root: PathBuf,
    /// Path relative to the root, with `/` separators and the `.asy` suffix.
    pub rel_path: String,
    pub kind: ResolutionKind,
    pub symbol: Arc<Symbol>,
}

/// One indexed symbol, for the part browser.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolEntry {
    /// Name to put on a `SYMBOL` line (`OpAmps\\LT1001`).
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Default)]
struct RootIndex {
    /// lowercase bare name → relative paths (lowercase rel path, real rel path).
    by_bare: HashMap<String, Vec<String>>,
    /// lowercase relative path (no extension) → real relative path.
    by_rel: HashMap<String, String>,
}

impl RootIndex {
    fn build(root: &Path, recursive: bool) -> RootIndex {
        let mut idx = RootIndex::default();
        let mut stack = vec![(root.to_path_buf(), String::new())];
        while let Some((dir, prefix)) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for e in entries {
                let fname = e.file_name().to_string_lossy().into_owned();
                let p = e.path();
                let rel = if prefix.is_empty() {
                    fname.clone()
                } else {
                    format!("{prefix}/{fname}")
                };
                if p.is_dir() {
                    if recursive {
                        stack.push((p, rel));
                    }
                } else if fname.to_ascii_lowercase().ends_with(".asy") {
                    let stem_rel = rel[..rel.len() - 4].to_ascii_lowercase();
                    let bare = bare_name(&stem_rel).to_string();
                    idx.by_rel.insert(stem_rel, rel.clone());
                    idx.by_bare.entry(bare).or_default().push(rel);
                }
            }
        }
        for v in idx.by_bare.values_mut() {
            // Prefer the shallowest path, then alphabetical (deterministic).
            v.sort_by(|a, b| {
                a.matches('/')
                    .count()
                    .cmp(&b.matches('/').count())
                    .then(a.cmp(b))
            });
        }
        idx
    }
}

/// Resolves symbol names to `.asy` files, with caching.
#[derive(Debug, Default)]
pub struct SymbolLibrary {
    pub config: LibraryConfig,
    indexes: Mutex<HashMap<PathBuf, Arc<RootIndex>>>,
    symbols: Mutex<HashMap<PathBuf, Arc<Symbol>>>,
    /// Unsaved editor contents (`path → file text`) consulted before the
    /// disk, for `.asy` symbols and hierarchical `.asc` sheets.
    overlays: Mutex<HashMap<PathBuf, String>>,
}

/// Overlay key for a path: absolute and lexically clean, compared
/// case-insensitively (LTspice file names are case-insensitive).
fn overlay_key(p: &Path) -> PathBuf {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            c => out.push(c.as_os_str()),
        }
    }
    PathBuf::from(out.to_string_lossy().replace('\\', "/").to_lowercase())
}

impl SymbolLibrary {
    pub fn new(config: LibraryConfig) -> Self {
        SymbolLibrary {
            config,
            ..Default::default()
        }
    }

    fn index(&self, root: &Path, recursive: bool) -> Arc<RootIndex> {
        let mut m = self.indexes.lock().unwrap();
        m.entry(root.to_path_buf())
            .or_insert_with(|| Arc::new(RootIndex::build(root, recursive)))
            .clone()
    }

    /// Use unsaved editor contents instead of the files on disk: `overlays`
    /// maps a file path (`.asy` or `.asc`) to its current text. Replaces any
    /// previous overlays and drops cached symbols.
    pub fn set_overlays<P: AsRef<Path>>(&self, overlays: impl IntoIterator<Item = (P, String)>) {
        let mut m = self.overlays.lock().unwrap();
        m.clear();
        for (p, t) in overlays {
            m.insert(overlay_key(p.as_ref()), t);
        }
        drop(m);
        self.symbols.lock().unwrap().clear();
    }

    /// The unsaved text of `path`, if an overlay was given for it.
    pub fn overlay(&self, path: &Path) -> Option<String> {
        let m = self.overlays.lock().unwrap();
        if m.is_empty() {
            return None;
        }
        m.get(&overlay_key(path)).cloned()
    }

    /// Read a schematic sheet, preferring its overlay.
    pub fn read_schematic(&self, path: &Path) -> std::io::Result<crate::asc::Schematic> {
        match self.overlay(path) {
            Some(t) => Ok(crate::asc::Schematic::parse_str(&t)),
            None => crate::asc::Schematic::read(path),
        }
    }

    /// Forget cached indexes and parsed symbols (after files change).
    pub fn refresh(&self) {
        self.indexes.lock().unwrap().clear();
        self.symbols.lock().unwrap().clear();
    }

    /// Load (and cache) a symbol file.
    pub fn load(&self, path: &Path) -> Option<Arc<Symbol>> {
        if let Some(s) = self.symbols.lock().unwrap().get(path) {
            return Some(s.clone());
        }
        let s = Arc::new(match self.overlay(path) {
            Some(t) => Symbol::parse_str(&t),
            None => Symbol::read(path).ok()?,
        });
        self.symbols
            .lock()
            .unwrap()
            .insert(path.to_path_buf(), s.clone());
        Some(s)
    }

    /// Search roots in priority order for a schematic in `schematic_dir`.
    pub fn roots(&self, schematic_dir: Option<&Path>) -> Vec<(PathBuf, bool)> {
        let mut roots = Vec::new();
        if let Some(d) = schematic_dir {
            roots.push((d.to_path_buf(), self.config.schematic_subdirs));
        }
        for p in &self.config.user_paths {
            roots.push((p.clone(), true));
        }
        if let Some(r) = &self.config.lib_sym_root {
            roots.push((r.clone(), true));
        }
        roots
    }

    /// Resolve a symbol name as written on a `SYMBOL` line.
    pub fn resolve(&self, name: &str, schematic_dir: Option<&Path>) -> Option<ResolvedSymbol> {
        let norm = normalize_name(name);
        let lower = norm.to_ascii_lowercase();
        let bare = bare_name(&lower).to_string();
        for (root, recursive) in self.roots(schematic_dir) {
            let idx = self.index(&root, recursive);
            let found = idx
                .by_rel
                .get(&lower)
                .map(|r| (r.clone(), ResolutionKind::Exact))
                .or_else(|| {
                    idx.by_bare
                        .get(&bare)
                        .and_then(|v| v.first())
                        .map(|r| (r.clone(), ResolutionKind::BareName))
                });
            if let Some((rel, kind)) = found {
                let path = root.join(&rel);
                if let Some(symbol) = self.load(&path) {
                    return Some(ResolvedSymbol {
                        path,
                        root: root.clone(),
                        rel_path: rel,
                        kind,
                        symbol,
                    });
                }
            }
        }
        None
    }

    /// All symbols under the configured roots (not the schematic folder),
    /// for a part browser. Names use LTspice's `\\` separator.
    pub fn entries(&self) -> Vec<SymbolEntry> {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (root, recursive) in self.roots(None) {
            let idx = self.index(&root, recursive);
            let mut rels: Vec<&String> = idx.by_rel.values().collect();
            rels.sort();
            for rel in rels {
                let stem = &rel[..rel.len() - 4];
                if seen.insert(stem.to_ascii_lowercase()) {
                    out.push(SymbolEntry {
                        name: stem.replace('/', "\\\\"),
                        path: root.join(rel),
                    });
                }
            }
        }
        out
    }

    /// Case-insensitive search over symbol names (and descriptions, which
    /// requires loading each candidate). Best matches first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SymbolEntry> {
        let q = query.to_ascii_lowercase();
        let mut scored: Vec<(i32, SymbolEntry)> = Vec::new();
        for e in self.entries() {
            let name = e.name.to_ascii_lowercase();
            let bare = name.rsplit('\\').next().unwrap_or(&name).to_string();
            let score = if bare == q {
                0
            } else if bare.starts_with(&q) {
                1
            } else if bare.contains(&q) {
                2
            } else if name.contains(&q) {
                3
            } else {
                continue;
            };
            scored.push((score, e));
        }
        if scored.len() < limit {
            // Fall back to descriptions.
            let have: std::collections::HashSet<PathBuf> =
                scored.iter().map(|(_, e)| e.path.clone()).collect();
            for e in self.entries() {
                if have.contains(&e.path) {
                    continue;
                }
                if let Some(s) = self.load(&e.path)
                    && s.attr("Description")
                        .is_some_and(|d| d.to_ascii_lowercase().contains(&q))
                {
                    scored.push((4, e));
                }
            }
        }
        scored.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.name.len().cmp(&b.1.name.len()))
                .then(a.1.name.cmp(&b.1.name))
        });
        scored.into_iter().take(limit).map(|(_, e)| e).collect()
    }
}

/// Find a file case-insensitively in `dir` (non-recursive).
pub fn find_file_ci(dir: &Path, file_name: &str) -> Option<PathBuf> {
    let direct = dir.join(file_name);
    if direct.is_file() {
        return Some(direct);
    }
    let lower = file_name.to_ascii_lowercase();
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().to_ascii_lowercase() == lower)
        .map(|e| e.path())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes() {
        assert_eq!(normalize_name("OpAmps\\\\LT1001"), "OpAmps/LT1001");
        assert_eq!(normalize_name("OpAmps/x.asy"), "OpAmps/x");
        assert_eq!(normalize_name("\\\\a\\b"), "a/b");
        assert_eq!(bare_name("a/b/c"), "c");
    }

    #[test]
    fn resolves_in_temp_tree() {
        let dir = std::env::temp_dir().join(format!("tspice-lib-test-{}", std::process::id()));
        let lib = dir.join("lib");
        std::fs::create_dir_all(lib.join("OpAmps")).unwrap();
        std::fs::create_dir_all(dir.join("sch")).unwrap();
        let sym = "Version 4\r\nSymbolType CELL\r\nSYMATTR Prefix X\r\nSYMATTR Description amp\r\n";
        std::fs::write(lib.join("OpAmps/MyAmp.asy"), sym).unwrap();
        std::fs::write(
            lib.join("res.asy"),
            "Version 4\r\nSymbolType CELL\r\nSYMATTR Prefix R\r\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("sch/res.asy"),
            "Version 4\r\nSymbolType CELL\r\nSYMATTR Prefix Q\r\n",
        )
        .unwrap();
        let l = SymbolLibrary::new(LibraryConfig::with_lib_root(&lib));
        let r = l.resolve("opamps\\\\myamp", None).unwrap();
        assert_eq!(r.kind, ResolutionKind::Exact);
        assert_eq!(r.rel_path, "OpAmps/MyAmp.asy");
        let r = l.resolve("Stale\\\\MYAMP", None).unwrap();
        assert_eq!(r.kind, ResolutionKind::BareName);
        // Schematic folder has priority.
        let r = l.resolve("res", Some(&dir.join("sch"))).unwrap();
        assert_eq!(r.symbol.attr("Prefix"), Some("Q"));
        assert!(l.resolve("nothere", None).is_none());
        assert_eq!(l.search("amp", 5)[0].name, "OpAmps\\\\MyAmp");
        std::fs::remove_dir_all(&dir).ok();
    }
}
