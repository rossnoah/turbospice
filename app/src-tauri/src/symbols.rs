//! Symbol search-path index (stand-in for tspice-library).
//!
//! Resolution order follows `re/docs/formats/asc.md` §8: the schematic's own
//! folder, then each configured search root. Matching is case-insensitive;
//! the directory part of a name is a hint and falls back to the bare name.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
struct RootIndex {
    /// lower-case relative path without extension ("opamps/lt1001") -> file
    by_rel: HashMap<String, PathBuf>,
    /// lower-case bare stem ("lt1001") -> file (first found wins)
    by_stem: HashMap<String, PathBuf>,
}

#[derive(Default)]
pub struct SymbolIndex {
    roots: HashMap<PathBuf, RootIndex>,
}

fn normalize(name: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;
    for c in name.chars() {
        if c == '\\' || c == '/' {
            if !last_sep {
                out.push('/');
            }
            last_sep = true;
        } else {
            out.extend(c.to_lowercase());
            last_sep = false;
        }
    }
    out.trim_end_matches(".asy").to_string()
}

fn walk(dir: &Path, base: &Path, idx: &mut RootIndex, depth: usize) {
    if depth > 8 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, base, idx, depth + 1);
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("asy")) {
            let rel = p.strip_prefix(base).unwrap_or(&p).with_extension("");
            let rel = normalize(&rel.to_string_lossy());
            let stem = rel.rsplit('/').next().unwrap_or(&rel).to_string();
            idx.by_stem.entry(stem).or_insert_with(|| p.clone());
            idx.by_rel.insert(rel, p);
        }
    }
}

impl SymbolIndex {
    fn root(&mut self, root: &Path) -> &RootIndex {
        self.roots.entry(root.to_path_buf()).or_insert_with(|| {
            let mut idx = RootIndex::default();
            walk(root, root, &mut idx, 0);
            idx
        })
    }

    pub fn resolve(
        &mut self,
        name: &str,
        schematic_dir: Option<&str>,
        roots: &[String],
    ) -> Option<PathBuf> {
        let norm = normalize(name);
        let stem = norm.rsplit('/').next().unwrap_or(&norm).to_string();
        if let Some(dir) = schematic_dir {
            let dir = Path::new(dir);
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("asy"))
                        && p.file_stem()
                            .is_some_and(|s| s.to_string_lossy().to_lowercase() == stem)
                    {
                        return Some(p);
                    }
                }
            }
        }
        for r in roots {
            let idx = self.root(Path::new(r));
            if let Some(p) = idx.by_rel.get(&norm) {
                return Some(p.clone());
            }
        }
        for r in roots {
            let idx = self.root(Path::new(r));
            if let Some(p) = idx.by_stem.get(&stem) {
                return Some(p.clone());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_names() {
        assert_eq!(normalize("OpAmps\\\\LT1001"), "opamps/lt1001");
        assert_eq!(normalize("Digital/AND.asy"), "digital/and");
    }
}
