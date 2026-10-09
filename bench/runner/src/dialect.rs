//! Dialect adapter: portable benchmark netlist -> engine-specific netlist.
//!
//! The circuits are written in a SPICE3 subset that all engines parse. The adapter only
//! adds what is needed to make the engines simulate the *same* circuit and write comparable
//! output:
//!
//! - LTspice and TurboSpice give inductors a default 1 mOhm series resistance (LTspice
//!   semantics); SPICE3 inductors are ideal, so `Rser=0` is appended to every `L` line.
//! - LTspice: `.options numdgt=16 plotwinsize=0` (double precision, no waveform compression),
//!   otherwise the .raw file itself would dominate the error.
//! - ngspice: `.options acct` so the iteration and time-point counters are printed.
//! - Reference modes tighten the tolerances and cap the time step (see `Mode`).
//! - `.save` of the needed signals for very large circuits.
//! - QSPICE: VBIC is `level=4` as in ngspice. Otherwise nothing: its inductors are already ideal, it always writes float64 without
//!   compression (and rejects `plotwinsize`), and `wave::read_qspice_raw` maps its names.
//!   Cases using a model it doesn't have are not run on it (`engine_lacks`).

use crate::case::{Analysis, Case};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mode {
    /// Each engine's own defaults: "what a user gets".
    Default,
    /// Reference level 1: reltol=1e-6, vntol=1e-9, chgtol=1e-16, trtol=1, maxstep = span/N.
    /// (abstol stays at its default: abstol=1e-14 makes LTspice stall on ideal switches.)
    Tight,
    /// Reference level 2: maxstep halved and reltol / 4 (one Richardson refinement of a
    /// second-order integrator).
    Tight2,
    /// Fallback reference: engine-default tolerances, only the step cap of `Tight`. Used when
    /// the tight runs fail (hard switching often hits time-step-too-small at reltol=1e-6).
    Capped,
    /// One point of the error-vs-runtime (Pareto) ladder: `SWEEP[i]`.
    Sweep(u8),
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Default => "default",
            Mode::Tight => "tight",
            Mode::Tight2 => "tight2",
            Mode::Capped => "capped",
            Mode::Sweep(i) => SWEEP[i as usize].name,
        }
    }

    /// Runs whose time is measured (and repeated): the default run and the Pareto ladder.
    pub fn timed(self) -> bool {
        matches!(self, Mode::Default | Mode::Sweep(_))
    }
}

/// One accuracy setting of the Pareto ladder. `None` leaves the engine default.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    pub name: &'static str,
    /// `.options reltol=`; below the 1e-3 default `vntol` is scaled with it
    /// (`vntol = 1e-6 V * reltol / 1e-3`, the ratio of the `tight` mode).
    pub reltol: Option<f64>,
    /// Maximum time step = (tstop - tstart) / n (the 4th `.tran` argument).
    pub n: Option<f64>,
    /// Which ladder the point belongs to (for the plots): "default", "reltol", "maxstep", "both".
    pub ladder: &'static str,
}

const fn st(
    name: &'static str,
    reltol: Option<f64>,
    n: Option<f64>,
    ladder: &'static str,
) -> Setting {
    Setting {
        name,
        reltol,
        n,
        ladder,
    }
}

/// The Pareto ladder (transient cases): the engine defaults, a `reltol` ladder at the default
/// step control, a max-step ladder at the default tolerances and three points that tighten
/// both. See docs/bench/METHODOLOGY.md, section 9.
pub const SWEEP: [Setting; 17] = [
    st("sw_default", None, None, "default"),
    st("sw_rt1e-2", Some(1e-2), None, "reltol"),
    st("sw_rt3e-3", Some(3e-3), None, "reltol"),
    st("sw_rt3e-4", Some(3e-4), None, "reltol"),
    st("sw_rt1e-4", Some(1e-4), None, "reltol"),
    st("sw_rt3e-5", Some(3e-5), None, "reltol"),
    st("sw_rt1e-5", Some(1e-5), None, "reltol"),
    st("sw_rt1e-6", Some(1e-6), None, "reltol"),
    st("sw_n100", None, Some(100.0), "maxstep"),
    st("sw_n300", None, Some(300.0), "maxstep"),
    st("sw_n1k", None, Some(1e3), "maxstep"),
    st("sw_n3k", None, Some(3e3), "maxstep"),
    st("sw_n10k", None, Some(1e4), "maxstep"),
    st("sw_n30k", None, Some(3e4), "maxstep"),
    st("sw_rt1e-4_n3k", Some(1e-4), Some(3e3), "both"),
    st("sw_rt1e-5_n10k", Some(1e-5), Some(1e4), "both"),
    st("sw_rt1e-6_n30k", Some(1e-6), Some(3e4), "both"),
];

pub const TIGHT_N_DEFAULT: f64 = 20000.0;

pub fn translate(engine: &str, mode: Mode, case: &Case) -> String {
    let lt_like = engine == "ltspice" || engine == "tspice";
    let mut out: Vec<String> = Vec::new();
    let mut end_seen = false;
    for (i, line) in case.netlist.lines().enumerate() {
        let t = line.trim();
        if i > 0 && t.eq_ignore_ascii_case(".end") {
            end_seen = true;
            break;
        }
        let first = t.chars().next().unwrap_or(' ').to_ascii_lowercase();
        if i > 0 && first == 'l' && lt_like && !t.to_ascii_lowercase().contains("rser") {
            out.push(format!("{t} Rser=0"));
            continue;
        }
        if i > 0 && matches!(engine, "ngspice" | "qspice") && is_vbic_model(t) {
            out.push(vbic_level_ngspice(t));
            continue;
        }
        if i > 0 && t.to_ascii_lowercase().starts_with(".tran") {
            match mode {
                Mode::Default => {}
                Mode::Sweep(k) => {
                    if let Some(n) = SWEEP[k as usize].n {
                        out.push(capped_tran(t, n, false));
                        continue;
                    }
                }
                _ => {
                    out.push(tight_tran(t, mode, case));
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    let _ = end_seen;
    let mut opts: Vec<String> = Vec::new();
    match engine {
        "ltspice" | "tspice" => opts.push("numdgt=16 plotwinsize=0".into()),
        "ngspice" => opts.push("acct".into()),
        _ => {}
    }
    match mode {
        Mode::Default | Mode::Capped => {}
        Mode::Sweep(k) => {
            if let Some(rt) = SWEEP[k as usize].reltol {
                if rt < 1e-3 {
                    opts.push(format!("reltol={rt:e} vntol={:e}", 1e-6 * rt / 1e-3));
                } else {
                    opts.push(format!("reltol={rt:e}"));
                }
            }
        }
        Mode::Tight => opts.push("reltol=1e-6 vntol=1e-9 chgtol=1e-16 trtol=1".into()),
        Mode::Tight2 => opts.push("reltol=2.5e-7 vntol=2.5e-10 chgtol=1e-16 trtol=1".into()),
    }
    for o in opts {
        out.push(format!(".options {o}"));
    }
    if case.meta.save.unwrap_or(false) {
        let sigs = case.needed_signals();
        if !sigs.is_empty() {
            out.push(format!(".save {}", sigs.join(" ")));
        }
    }
    out.push(".end".into());
    out.join("\n") + "\n"
}

/// A model the engine doesn't implement, if the case uses one: the case is then
/// unsupported on that engine rather than a failure. QSPICE has no lossy-line `txl` model
/// ("Unknown model type").
pub fn engine_lacks(engine: &str, case: &Case) -> Option<&'static str> {
    let uses_model = |kind: &str| {
        case.netlist.lines().any(|l| {
            let t: Vec<String> = l
                .split_whitespace()
                .map(|w| w.to_ascii_lowercase())
                .collect();
            t.len() >= 3 && t[0] == ".model" && t[2].split('(').next() == Some(kind)
        })
    };
    match engine {
        "qspice" if uses_model("txl") => Some("txl"),
        _ => None,
    }
}

/// A bipolar `.model` card that selects VBIC with LTspice's number (`Level=9`).
fn is_vbic_model(line: &str) -> bool {
    let l = line.to_ascii_lowercase().replace(' ', "");
    l.starts_with(".model") && (l.contains("npn(") || l.contains("pnp(")) && l.contains("level=9")
}

/// ngspice and QSPICE number VBIC `level=4` (LTspice: 9); the parameter names are the same.
fn vbic_level_ngspice(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let Some(i) = lower.find("level") else {
        return line.to_string();
    };
    let rest = &lower[i + 5..];
    let eq = rest.find('=').map_or(0, |e| e + 1);
    let digits_from = i + 5 + eq + (rest[eq..].len() - rest[eq..].trim_start().len());
    let digits_to = digits_from
        + lower[digits_from..]
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(lower.len() - digits_from);
    format!("{}4{}", &line[..digits_from], &line[digits_to..])
}

/// `.tran tstep tstop [tstart [tmax]] [uic]` with tmax = span/N (Tight) or span/2N (Tight2).
fn tight_tran(line: &str, mode: Mode, case: &Case) -> String {
    let n = case.meta.tight_n.unwrap_or(TIGHT_N_DEFAULT);
    capped_tran(line, n, mode == Mode::Tight2)
}

/// `.tran tstep tstop [tstart [tmax]] [uic]` with tmax = span/n, halved if `halve` (and
/// tstep <= tmax). (Halving after the division keeps the cached reference netlists identical.)
fn capped_tran(line: &str, n: f64, halve: bool) -> String {
    let toks: Vec<&str> = line.split_whitespace().collect();
    let uic = toks.iter().any(|t| t.eq_ignore_ascii_case("uic"));
    let nums: Vec<f64> = toks[1..]
        .iter()
        .filter(|t| !t.eq_ignore_ascii_case("uic"))
        .filter_map(|t| t.parse::<f64>().ok())
        .collect();
    if nums.len() < 2 {
        return line.to_string();
    }
    let (tstep, tstop) = (nums[0], nums[1]);
    let tstart = nums.get(2).copied().unwrap_or(0.0);
    let mut tmax = (tstop - tstart.min(0.0)) / n;
    if halve {
        tmax /= 2.0;
    }
    let tstep = tstep.min(tmax);
    format!(
        ".tran {tstep:e} {tstop:e} {tstart:e} {tmax:e}{}",
        if uic { " uic" } else { "" }
    )
}

/// Which reference modes a case gets.
pub fn reference_modes(case: &Case) -> Vec<Mode> {
    if !case.meta.wants_tight() {
        return vec![];
    }
    match case.meta.analysis {
        Analysis::Tran => vec![Mode::Tight, Mode::Tight2, Mode::Capped],
        _ => vec![Mode::Tight],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case::Meta;

    fn case(net: &str) -> Case {
        let meta: Meta = serde_json::from_value(serde_json::json!({
            "name": "x", "category": "c", "family": "f", "description": "d", "analysis": "tran",
            "probes": ["v(out)"], "tight_n": 1000.0
        }))
        .unwrap();
        Case {
            meta,
            netlist: net.into(),
        }
    }

    #[test]
    fn qspice_lacks_txl() {
        let c =
            case("* t\nY1 a 0 b 0 ymod\n.model ymod txl r=10 l=9e-9 c=0.5e-12 length=12\n.end\n");
        assert_eq!(engine_lacks("qspice", &c), Some("txl"));
        assert!(!c.supports("qspice") && c.supports("ngspice"));
        let q = translate("qspice", Mode::Default, &case("* t\nL1 a b 1u\n.end\n"));
        assert!(q.contains("L1 a b 1u\n") && !q.contains(".options"));
        let v = case("* t\n.model QV NPN(level=9 Is=1e-16)\n.end\n");
        assert!(translate("qspice", Mode::Default, &v).contains("NPN(level=4 Is=1e-16)"));
    }

    #[test]
    fn inductors_get_rser0_for_lt_dialect() {
        let c = case("* t\nL1 a b 1e-6\nR1 b 0 1\n.tran 1e-6 1e-3\n.end\n");
        let lt = translate("ltspice", Mode::Default, &c);
        assert!(lt.contains("L1 a b 1e-6 Rser=0"));
        assert!(lt.contains("plotwinsize=0"));
        let ng = translate("ngspice", Mode::Default, &c);
        assert!(ng.contains("L1 a b 1e-6\n"));
        assert!(ng.contains(".options acct"));
        assert!(ng.trim_end().ends_with(".end"));
    }

    #[test]
    fn vbic_level_renumbered_for_ngspice() {
        let c = case("* t\n.model QV NPN(Level=9 Is=1e-16)\nQ1 c b 0 QV\n.tran 1e-6 1e-3\n.end\n");
        let ng = translate("ngspice", Mode::Default, &c);
        assert!(ng.contains(".model QV NPN(Level=4 Is=1e-16)"), "{ng}");
        let lt = translate("ltspice", Mode::Default, &c);
        assert!(lt.contains("Level=9"));
        assert_eq!(
            vbic_level_ngspice(".model Q NPN(level = 9)"),
            ".model Q NPN(level = 4)"
        );
    }

    #[test]
    fn sweep_settings() {
        let c = case("* t\nR1 a 0 1\n.tran 1e-6 1e-3\n.end\n");
        let d = translate("ngspice", Mode::Sweep(0), &c);
        assert_eq!(d, translate("ngspice", Mode::Default, &c));
        let k = SWEEP.iter().position(|s| s.name == "sw_rt1e-5").unwrap() as u8;
        let t = translate("ltspice", Mode::Sweep(k), &c);
        assert!(t.contains("reltol=1e-5 vntol=1e-8"), "{t}");
        assert!(t.contains(".tran 1e-6 1e-3\n"), "{t}");
        let k = SWEEP.iter().position(|s| s.name == "sw_n10k").unwrap() as u8;
        let t = translate("ngspice", Mode::Sweep(k), &c);
        assert!(t.contains(".tran 1e-7 1e-3 0e0 1e-7"), "{t}");
        assert!(!t.contains("reltol"), "{t}");
        let k = SWEEP.iter().position(|s| s.name == "sw_n100").unwrap() as u8;
        let t = translate("ngspice", Mode::Sweep(k), &c);
        assert!(t.contains(".tran 1e-6 1e-3 0e0 1e-5"), "{t}");
        let names: std::collections::BTreeSet<&str> = SWEEP.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), SWEEP.len());
    }

    #[test]
    fn tight_caps_the_step() {
        let c = case("* t\nR1 a 0 1\n.tran 1e-6 1e-3\n.end\n");
        let t = translate("ngspice", Mode::Tight, &c);
        assert!(t.contains(".tran 1e-6 1e-3 0e0 1e-6"), "{t}");
        let t2 = translate("ngspice", Mode::Tight2, &c);
        assert!(t2.contains("5e-7 1e-3 0e0 5e-7"), "{t2}");
        assert!(t2.contains("reltol=2.5e-7"));
    }
}
