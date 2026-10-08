//! Session configuration: symbol libraries and model search paths.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tspice_schematic::library::{LibraryConfig, SymbolLibrary};

/// Where symbols, models and include files are looked up.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SessionConfig {
    /// turbo-spice's own symbol library (`library/sym`). Searched after the
    /// schematic's folder and `symbol_paths`, before an LTspice library.
    pub builtin_sym: Option<PathBuf>,
    /// An LTspice library root (the folder holding `sym/`, `cmp/` and
    /// `sub/`), e.g. `%LOCALAPPDATA%\LTspice\lib`. Optional; never shipped.
    pub ltspice_lib: Option<PathBuf>,
    /// Extra symbol folders (searched recursively, before the libraries).
    pub symbol_paths: Vec<PathBuf>,
    /// Extra `.include`/`.lib` search folders.
    pub search_paths: Vec<PathBuf>,
    /// Netlist dialect of input netlists. `Auto` lowers KiCad SPICE exports
    /// (first line `.title KiCad schematic`); see [`tspice_netlist::kicad`].
    #[serde(skip)]
    #[schemars(skip)]
    pub dialect: tspice_netlist::kicad::Dialect,
}

impl SessionConfig {
    /// Configuration from the environment and well-known locations:
    ///
    /// - `TSPICE_LIBRARY` (a folder with `sym/`), else `library/` next to the
    ///   executable or in the source tree;
    /// - `TSPICE_LTSPICE_LIB`, else an installed LTspice library if one is found.
    pub fn discover() -> SessionConfig {
        SessionConfig {
            builtin_sym: find_builtin_sym(),
            ltspice_lib: find_ltspice_lib(),
            symbol_paths: Vec::new(),
            search_paths: Vec::new(),
            dialect: Default::default(),
        }
    }

    /// Only the built-in library (no LTspice library), for reproducible tests.
    pub fn builtin_only() -> SessionConfig {
        SessionConfig {
            builtin_sym: find_builtin_sym(),
            ..Default::default()
        }
    }

    /// The symbol library used by the netlister.
    ///
    /// Search order: schematic folder, `symbol_paths`, built-in symbols, then
    /// the LTspice library's `sym/` (which is the netlister's "installed
    /// library", so its `.lib` lines resolve against `cmp/`).
    pub fn symbol_library(&self) -> SymbolLibrary {
        let mut user_paths = self.symbol_paths.clone();
        let lt_sym = self.ltspice_lib.as_ref().map(|l| l.join("sym"));
        let lib_sym_root = match (&self.builtin_sym, lt_sym) {
            (Some(b), Some(l)) if l.is_dir() => {
                user_paths.push(b.clone());
                Some(l)
            }
            (Some(b), _) => Some(b.clone()),
            (None, l) => l,
        };
        SymbolLibrary::new(LibraryConfig {
            user_paths,
            lib_sym_root,
            schematic_subdirs: true,
        })
    }

    /// Elaboration options for a netlist in `base_dir`.
    pub fn elab_options(&self, base_dir: Option<&Path>) -> tspice_netlist::ElabOptions {
        let mut o = tspice_netlist::ElabOptions {
            search_paths: self.search_paths.clone(),
            base_dir: base_dir.map(Path::to_path_buf),
            ..Default::default()
        };
        if let Some(l) = &self.ltspice_lib {
            o = o.with_ltspice_lib(l);
        }
        // Our own clean-room models (`library/sub`), after LTspice's so an
        // installed LTspice library keeps its behaviour.
        if let Some(sub) = self.builtin_sub() {
            o.lib_paths.push(sub);
        }
        o
    }

    /// turbo-spice's own subcircuit folder (`library/sub`, next to
    /// `builtin_sym`), when it exists.
    pub fn builtin_sub(&self) -> Option<PathBuf> {
        let sym = self.builtin_sym.as_ref()?;
        let sub = sym.parent()?.join("sub");
        sub.is_dir().then_some(sub)
    }

    /// The bundled model file defining subcircuit `name` (`library/sub/<name>.sub`,
    /// matched case-insensitively), used when a netlist calls a bundled symbol's
    /// subcircuit without including a library for it.
    pub fn builtin_subckt_file(&self, name: &str) -> Option<PathBuf> {
        let dir = self.builtin_sub()?;
        let want = format!("{}.sub", name.to_ascii_lowercase());
        std::fs::read_dir(&dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().to_ascii_lowercase() == want)
            })
    }
}

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
}

fn find_builtin_sym() -> Option<PathBuf> {
    if let Some(d) = env_dir("TSPICE_LIBRARY") {
        let s = d.join("sym");
        return Some(if s.is_dir() { s } else { d });
    }
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("library/sym"));
        candidates.push(dir.join("../share/tspice/library/sym"));
        // The `tspice` sidecar inside the desktop app's bundle: macOS
        // `.app/Contents/{MacOS,Resources}`, Linux deb/AppImage `usr/{bin,lib/turbo-spice}`.
        candidates.push(dir.join("../Resources/library/sym"));
        candidates.push(dir.join("../lib/turbo-spice/library/sym"));
        // target/{debug,release}/ in the source tree
        candidates.push(dir.join("../../library/sym"));
        candidates.push(dir.join("../../../library/sym"));
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../library/sym"));
    candidates
        .into_iter()
        .find(|p| p.is_dir())
        .map(|p| std::fs::canonicalize(&p).unwrap_or(p))
}

fn find_ltspice_lib() -> Option<PathBuf> {
    if let Some(d) = env_dir("TSPICE_LTSPICE_LIB") {
        return Some(d);
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(la) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(la).join("LTspice/lib"));
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        // LTspice for macOS runs in a private Wine bottle.
        let users = home.join("Library/Application Support/LTspice/Bottles/ltspice/drive_c/users");
        if let Ok(rd) = std::fs::read_dir(&users) {
            let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            v.sort();
            for u in v {
                candidates.push(u.join("AppData/Local/LTspice/lib"));
            }
        }
        if let Some(user) = std::env::var_os("USER") {
            candidates.push(
                home.join(".wine/drive_c/users")
                    .join(user)
                    .join("AppData/Local/LTspice/lib"),
            );
        }
    }
    candidates.into_iter().find(|p| p.join("sym").is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_library_is_found() {
        let c = SessionConfig::builtin_only();
        let sym = c.builtin_sym.clone().expect("library/sym");
        assert!(sym.join("res.asy").is_file());
        let lib = c.symbol_library();
        assert!(lib.resolve("res", None).is_some());
    }

    #[test]
    fn builtin_opamp_model_is_found() {
        let c = SessionConfig::builtin_only();
        let f = c
            .builtin_subckt_file("OPAMP")
            .expect("library/sub/opamp.sub");
        assert!(f.ends_with("opamp.sub"));
        assert!(
            c.elab_options(None)
                .lib_paths
                .contains(&c.builtin_sub().unwrap())
        );
        assert!(c.builtin_subckt_file("nosuchamp").is_none());
    }
}
