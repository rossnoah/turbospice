//! Symbol library index for the part browser: every symbol under the
//! library roots with the metadata the browser shows and searches
//! (description, prefix, pin count...). Symbols are parsed in parallel on
//! first use and the index is cached per set of roots.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tspice_schematic::SymbolLibrary;

/// One library root, as shown in the browser's folder list.
#[derive(Debug, Clone, Serialize)]
pub struct IndexRoot {
    pub label: String,
    pub path: String,
}

/// One browsable symbol.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexEntry {
    /// Name for a `SYMBOL` line (`OpAmps\\opamp2`).
    pub name: String,
    /// Sub-folder under the root (`OpAmps`, `""` at the top level).
    pub folder: String,
    /// Index into [`SymbolIndex::roots`].
    pub root: usize,
    pub path: String,
    pub description: String,
    pub prefix: String,
    pub value: String,
    pub spice_model: String,
    /// `CELL` or `BLOCK`.
    pub kind: String,
    pub pins: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SymbolIndex {
    pub roots: Vec<IndexRoot>,
    pub entries: Vec<IndexEntry>,
}

type Cache = Option<(Vec<(PathBuf, String)>, Arc<SymbolIndex>)>;
static CACHE: Mutex<Cache> = Mutex::new(None);

/// Forget the cached index (after the library changed on disk).
pub fn invalidate() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// All `.asy` files under `root` (recursively), as paths relative to it.
fn scan(root: &Path, recursive: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let fname = e.file_name().to_string_lossy().into_owned();
            let rel = if prefix.is_empty() {
                fname.clone()
            } else {
                format!("{prefix}/{fname}")
            };
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() || (ft.is_symlink() && e.path().is_dir()) {
                if recursive {
                    stack.push((e.path(), rel));
                }
            } else if fname.to_ascii_lowercase().ends_with(".asy") {
                out.push(rel);
            }
        }
    }
    out.sort_by_key(|r| r.to_ascii_lowercase());
    out
}

/// Build (or reuse) the index of `roots` (label, path, recursive), in
/// resolution priority order. A symbol shadowed by an earlier root (same
/// relative name) is listed once, from the root it would resolve to.
pub fn index(lib: &SymbolLibrary, roots: &[(PathBuf, String, bool)]) -> Arc<SymbolIndex> {
    let key: Vec<(PathBuf, String)> = roots
        .iter()
        .map(|(p, l, _)| (p.clone(), l.clone()))
        .collect();
    {
        let g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((k, idx)) = g.as_ref()
            && *k == key
        {
            return idx.clone();
        }
    }
    let idx = Arc::new(build(lib, roots));
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, idx.clone()));
    idx
}

fn build(lib: &SymbolLibrary, roots: &[(PathBuf, String, bool)]) -> SymbolIndex {
    let mut seen = HashSet::new();
    let mut todo: Vec<(usize, String, PathBuf)> = Vec::new();
    let mut out_roots = Vec::new();
    for (ri, (root, label, recursive)) in roots.iter().enumerate() {
        out_roots.push(IndexRoot {
            label: label.clone(),
            path: root.to_string_lossy().into_owned(),
        });
        for rel in scan(root, *recursive) {
            let stem = rel[..rel.len() - 4].to_string();
            if seen.insert(stem.to_ascii_lowercase()) {
                let path = root.join(&rel);
                todo.push((ri, stem, path));
            }
        }
    }
    // Parse in parallel: thousands of small files.
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 16);
    let chunk = todo.len().div_ceil(threads).max(1);
    let mut entries: Vec<IndexEntry> = std::thread::scope(|s| {
        let handles: Vec<_> = todo
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    part.iter()
                        .map(|(ri, stem, path)| entry(lib, *ri, stem, path))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    entries.sort_by(|a, b| {
        a.root
            .cmp(&b.root)
            .then_with(|| {
                a.folder
                    .to_ascii_lowercase()
                    .cmp(&b.folder.to_ascii_lowercase())
            })
            .then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
    });
    SymbolIndex {
        roots: out_roots,
        entries,
    }
}

fn entry(lib: &SymbolLibrary, root: usize, stem: &str, path: &Path) -> IndexEntry {
    let (folder, _) = stem.rsplit_once('/').unwrap_or(("", stem));
    let sym = lib.load(path);
    let attr = |k: &str| {
        sym.as_ref()
            .and_then(|s| s.attr(k))
            .unwrap_or("")
            .to_string()
    };
    IndexEntry {
        name: stem.replace('/', "\\\\"),
        folder: folder.replace('/', "\\"),
        root,
        path: path.to_string_lossy().into_owned(),
        description: attr("Description"),
        prefix: attr("Prefix"),
        value: attr("Value"),
        spice_model: attr("SpiceModel"),
        kind: sym
            .as_ref()
            .map(|s| s.kind().as_str().to_ascii_uppercase())
            .unwrap_or_else(|| "CELL".into()),
        pins: sym.as_ref().map(|s| s.pins().count()).unwrap_or(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tspice_schematic::LibraryConfig;

    #[test]
    fn indexes_with_shadowing_and_metadata() {
        let d = std::env::temp_dir().join(format!("tspice-symindex-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let a = d.join("a");
        let b = d.join("b");
        std::fs::create_dir_all(a.join("Amps")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let sym = |prefix: &str, desc: &str| {
            format!(
                "Version 4\r\nSymbolType CELL\r\nSYMATTR Prefix {prefix}\r\nSYMATTR Description {desc}\r\nPIN 0 0 NONE 0\r\nPINATTR PinName A\r\n"
            )
        };
        std::fs::write(a.join("res.asy"), sym("R", "our resistor")).unwrap();
        std::fs::write(a.join("Amps/amp1.asy"), sym("X", "an amplifier")).unwrap();
        std::fs::write(b.join("res.asy"), sym("R", "shadowed")).unwrap();
        std::fs::write(b.join("cap.asy"), sym("C", "capacitor")).unwrap();
        let lib = SymbolLibrary::new(LibraryConfig::default());
        let roots = vec![(a.clone(), "A".into(), true), (b.clone(), "B".into(), true)];
        let idx = index(&lib, &roots);
        let names: Vec<&str> = idx.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["res", "Amps\\\\amp1", "cap"]);
        let res = &idx.entries[0];
        assert_eq!((res.root, res.description.as_str()), (0, "our resistor"));
        assert_eq!(idx.entries[1].folder, "Amps");
        assert_eq!(idx.entries[1].pins, 1);
        assert_eq!(idx.entries[2].prefix, "C");
        // Cached until invalidated.
        assert!(Arc::ptr_eq(&idx, &index(&lib, &roots)));
        invalidate();
        assert!(!Arc::ptr_eq(&idx, &index(&lib, &roots)));
        std::fs::remove_dir_all(&d).ok();
    }
}
