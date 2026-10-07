//! `.savestate` / `.loadstate`: the complete transient state of a run in
//! turbo-spice's own file format (LTspice's is proprietary and not
//! compatible; re/docs/spec/dot-commands.md §5.5).
//!
//! The file is JSON: the time, the next planned step, the unknown names
//! (to check that the circuit matches), the solution vector, every row of
//! the device state history, and per device group whatever it keeps outside
//! the state vector (delay-line histories, digital levels).
//!
//! Behaviour (oracle runs, re/docs/spec/answers.md "`.savestate`"):
//! * a save time is a hard breakpoint; without one the state at the end of
//!   the run is saved;
//! * a load skips the operating point and continues at the saved time; the
//!   first step is a tenth of the step that was planned when saving, taken
//!   twice, then doubling as at a breakpoint;
//! * `reset` reports time relative to the saved time (like Tstart);
//! * a missing default file (`<name>.state`) is a warning and the run starts
//!   at t = 0.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::SimError;
use crate::engine::Engine;

pub const FORMAT: &str = "turbospice-state";
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateFile {
    pub format: String,
    pub version: u32,
    /// Simulation time of the saved point (s).
    pub time: f64,
    /// Step the integrator planned after that point (s).
    pub step: f64,
    /// Names of the unknowns, in solution-vector order (circuit check).
    pub unknowns: Vec<String>,
    pub x: Vec<f64>,
    /// Device state history, newest first.
    pub states: Vec<Vec<f64>>,
    /// Per device group: kind and extra data.
    pub groups: Vec<(String, Vec<f64>)>,
}

impl StateFile {
    pub fn capture(eng: &Engine, time: f64, step: f64) -> StateFile {
        StateFile {
            format: FORMAT.into(),
            version: VERSION,
            time,
            step,
            unknowns: eng.names.clone(),
            x: eng.x.clone(),
            states: eng.states.s.clone(),
            groups: eng
                .groups
                .iter()
                .map(|g| (g.kind().to_string(), g.save_extra()))
                .collect(),
        }
    }

    /// Put this state into `eng`. The circuit must have the same unknowns.
    pub fn restore(&self, eng: &mut Engine) -> Result<(), String> {
        if self.format != FORMAT {
            return Err("not a turbo-spice state file".into());
        }
        if self.version > VERSION {
            return Err(format!("state file version {} is too new", self.version));
        }
        let same = self.unknowns.len() == eng.names.len()
            && self
                .unknowns
                .iter()
                .zip(&eng.names)
                .all(|(a, b)| a.eq_ignore_ascii_case(b));
        if !same || self.x.len() != eng.x.len() {
            return Err("the state file was saved from a different circuit".into());
        }
        if self.states.len() != eng.states.s.len()
            || self
                .states
                .iter()
                .zip(&eng.states.s)
                .any(|(a, b)| a.len() != b.len())
            || self.groups.len() != eng.groups.len()
        {
            return Err("the state file was saved from a different circuit".into());
        }
        eng.x.copy_from_slice(&self.x);
        for (dst, src) in eng.states.s.iter_mut().zip(&self.states) {
            dst.copy_from_slice(src);
        }
        for (g, (kind, data)) in eng.groups.iter_mut().zip(&self.groups) {
            if g.kind() != kind {
                return Err("the state file was saved from a different circuit".into());
            }
            g.load_extra(data);
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Result<StateFile, String> {
        serde_json::from_str(text).map_err(|e| format!("bad state file: {e}"))
    }

    pub fn write(&self, path: &Path) -> Result<(), SimError> {
        std::fs::write(path, self.to_json()).map_err(|e| {
            SimError::Setup(format!("cannot write state file {}: {e}", path.display()))
        })
    }

    pub fn read(path: &Path) -> Result<StateFile, SimError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            SimError::Setup(format!("cannot read state file {}: {e}", path.display()))
        })?;
        StateFile::from_json(&text).map_err(SimError::Setup)
    }
}

/// Path of a state file: `file` relative to the directory of `base`
/// (`<dir>/<name>` without extension), or `<base>.state` by default.
pub fn resolve(base: Option<&Path>, file: Option<&str>) -> PathBuf {
    let dir = base
        .and_then(|b| b.parent())
        .map(Path::to_path_buf)
        .unwrap_or_default();
    match file {
        Some(f) => {
            let f = f.replace('\\', "/");
            let p = Path::new(&f);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                dir.join(p)
            }
        }
        None => match base {
            Some(b) => {
                let mut s = b.as_os_str().to_owned();
                s.push(".state");
                PathBuf::from(s)
            }
            None => PathBuf::from("tspice.state"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        let b = Path::new("/w/out/ckt");
        assert_eq!(resolve(Some(b), None), PathBuf::from("/w/out/ckt.state"));
        assert_eq!(
            resolve(Some(b), Some("x.state")),
            PathBuf::from("/w/out/x.state")
        );
        assert_eq!(
            resolve(Some(b), Some("/abs/y.state")),
            PathBuf::from("/abs/y.state")
        );
        assert_eq!(
            resolve(Some(b), Some("sub\\z.state")),
            PathBuf::from("/w/out/sub/z.state")
        );
    }

    #[test]
    fn json_roundtrip_is_exact() {
        let s = StateFile {
            format: FORMAT.into(),
            version: VERSION,
            time: 1.25e-3,
            step: 5e-7,
            unknowns: vec!["0".into(), "a".into()],
            x: vec![0.0, 0.1 + 0.2],
            states: vec![vec![1.0 / 3.0]; 3],
            groups: vec![("C".into(), vec![])],
        };
        let back = StateFile::from_json(&s.to_json()).unwrap();
        assert_eq!(back, s);
    }
}
