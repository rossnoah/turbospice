//! `.tran ... steady`: steady-state detection for switching regulators.
//!
//! LTspice detects steady state with an OTA A-device whose `EAclk=` names a
//! gate giving the switching clock (ADI's SMPS macromodels). Behaviour found
//! with black-box oracle runs (re/docs/spec/answers.md, "Steady-state
//! detection"):
//!
//! * The clock's rising edges (the first accepted point where the gate output
//!   is high) cut the run into blocks of `N = ststclocks` cycles, starting at
//!   the first edge. Detection is only checked at block ends.
//! * Per block, the mean OTA output current of each cycle is fitted with a
//!   least-squares line over time, and the line is evaluated a quarter block
//!   after the block's end (`pred`). This reproduces the detection time of all
//!   ~50 oracle runs (constant currents, ramps, exponential decays with
//!   1/20..10 block time constants, closed loops, N = 2..40); horizons of
//!   0.24..0.26 blocks fit, 0.22 and 0.28 do not.
//! * Steady state is detected when `|pred| < 2·sstol·(Iout − Isink)/(N − 1)`
//!   (with the default `Isink = −Iout`: `4·sstol·Iout/(N − 1)`). A constant
//!   current never gets there unless it is that small. A `linear` OTA never
//!   detects.
//! * The run then continues `N` more clock cycles and stops at the `N`-th
//!   edge. Without `nodiscard` the `.raw` keeps the points from the one before
//!   the detection edge up to the one before the final edge, with `Offset:`
//!   set to the first kept time.

use tspice_netlist::circuit::{Element, ElementKind, FlatCircuit};

/// What the transient loop must do after a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SteadyEvent {
    None,
    /// Steady state found at this clock edge.
    Detected(f64),
    /// `N` cycles after detection: stop here.
    Done(f64),
}

/// Static description of the detector (from the circuit).
#[derive(Debug, Clone)]
pub struct SteadySpec {
    /// Display name of the OTA (`I7(<name>)` is its output current).
    pub ota: String,
    /// Gate output node and common node (`EAclk=`).
    pub clk_out: usize,
    pub clk_com: usize,
    /// Logic threshold of the gate output.
    pub clk_mid: f64,
    pub threshold: f64,
    pub n: usize,
    pub delay: f64,
    /// A `linear` OTA never detects steady state (oracle).
    pub linear: bool,
}

impl SteadySpec {
    /// The detector of a circuit: its first OTA with `EAclk=` (case-insensitive
    /// gate name, looked up in the OTA's own subcircuit).
    pub fn find(ckt: &FlatCircuit) -> Option<SteadySpec> {
        let ota = ckt.elements.iter().find(|e| is_detector(e))?;
        let clk = ota
            .extra
            .iter()
            .find_map(|x| x.strip_prefix("eaclk="))?
            .trim_matches('"')
            .to_ascii_lowercase();
        let path = ota.name.rsplit_once(':').map(|(p, _)| p);
        let gate_name = match path {
            Some(p) => format!("{p}:{clk}"),
            None => clk,
        };
        let gate = ckt
            .elements
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(&gate_name) && e.nodes.len() >= 8)?;
        let num = |e: &Element, k: &str| -> Option<f64> {
            e.params.get(k).copied().or_else(|| {
                e.model
                    .as_ref()
                    .and_then(|m| ckt.models.get(m))
                    .and_then(|m| m.params.get(k).copied())
            })
        };
        let iout = num(ota, "iout")
            .or_else(|| num(ota, "isource"))
            .or_else(|| num(ota, "isrc"))
            .unwrap_or(10e-6);
        let isink = num(ota, "isink").unwrap_or(-iout);
        let opt = |k: &str, d: f64| -> f64 {
            ckt.options
                .other
                .get(k)
                .and_then(|v| tspice_units::parse_number(v.trim()).ok())
                .unwrap_or(d)
        };
        let sstol = opt("sstol", 1e-3);
        let n = (opt("ststclocks", 10.0).round() as i64).max(2) as usize;
        let vh = num(gate, "vhigh").unwrap_or(1.0);
        let vl = num(gate, "vlow").unwrap_or(0.0);
        Some(SteadySpec {
            ota: ckt
                .display_names
                .get(&ota.name)
                .cloned()
                .unwrap_or_else(|| ota.name.clone()),
            clk_out: gate.nodes[6] as usize,
            clk_com: gate.nodes[7] as usize,
            clk_mid: 0.5 * (vh + vl),
            threshold: 2.0 * sstol * (iout - isink).abs() / (n - 1) as f64,
            n,
            delay: opt("ststdelay", 0.0),
            linear: ota.flags.iter().any(|f| f.eq_ignore_ascii_case("linear")),
        })
    }
}

/// An OTA A-device with `EAclk=`.
pub fn is_detector(e: &Element) -> bool {
    e.kind == ElementKind::Special
        && e.model
            .as_deref()
            .is_some_and(|m| m.starts_with("ota") || m.starts_with("mota"))
        && e.extra.iter().any(|x| x.starts_with("eaclk="))
}

/// Running state of the detector.
#[derive(Debug, Clone)]
pub struct SteadyState {
    pub spec: SteadySpec,
    last: Option<(f64, f64, bool)>,
    /// Start of the current cycle (None before the first edge).
    cycle_start: Option<f64>,
    charge: f64,
    /// (centre time, mean current) of the cycles of the current block.
    cycles: Vec<(f64, f64)>,
    block_start: f64,
    /// Time of detection and edges counted since.
    detected: Option<(f64, usize)>,
}

impl SteadyState {
    pub fn new(spec: SteadySpec) -> Self {
        SteadyState {
            spec,
            last: None,
            cycle_start: None,
            charge: 0.0,
            cycles: Vec::new(),
            block_start: 0.0,
            detected: None,
        }
    }

    /// Feed one accepted point: time, OTA output current, gate output
    /// voltage (relative to its common).
    pub fn point(&mut self, t: f64, i: f64, vclk: f64) -> SteadyEvent {
        let high = vclk > self.spec.clk_mid;
        let Some((t0, i0, high0)) = self.last.replace((t, i, high)) else {
            return SteadyEvent::None;
        };
        if self.cycle_start.is_some() {
            self.charge += 0.5 * (i0 + i) * (t - t0);
        }
        if !(high && !high0) {
            return SteadyEvent::None;
        }
        // a rising clock edge at t
        if let Some((_, k)) = &mut self.detected {
            *k += 1;
            if *k >= self.spec.n {
                return SteadyEvent::Done(t);
            }
            return SteadyEvent::None;
        }
        let Some(start) = self.cycle_start.replace(t) else {
            if t < self.spec.delay {
                self.cycle_start = None;
            }
            self.block_start = t;
            self.charge = 0.0;
            return SteadyEvent::None;
        };
        if t > start {
            self.cycles
                .push((0.5 * (start + t), self.charge / (t - start)));
        }
        self.charge = 0.0;
        if self.cycles.len() < self.spec.n {
            return SteadyEvent::None;
        }
        let pred = predict(&self.cycles, t + 0.25 * (t - self.block_start));
        self.cycles.clear();
        self.block_start = t;
        if self.spec.linear || pred.abs() >= self.spec.threshold {
            return SteadyEvent::None;
        }
        self.detected = Some((t, 0));
        SteadyEvent::Detected(t)
    }
}

/// Least-squares line through `(t, y)`, evaluated at `at`.
fn predict(pts: &[(f64, f64)], at: f64) -> f64 {
    let n = pts.len() as f64;
    let mt = pts.iter().map(|p| p.0).sum::<f64>() / n;
    let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
    let stt: f64 = pts.iter().map(|p| (p.0 - mt).powi(2)).sum();
    if stt <= 0.0 {
        return my;
    }
    let sty: f64 = pts.iter().map(|p| (p.0 - mt) * (p.1 - my)).sum();
    my + sty / stt * (at - mt)
}

/// A number the way LTspice prints these log values (shortest round-trip
/// digits; exponent form below 1e-4, like `5.001e-05`).
pub fn repr(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let a = x.abs();
    if (1e-4..1e16).contains(&a) {
        let s = format!("{x}");
        if s.contains('.') { s } else { format!("{s}.0") }
    } else {
        let s = format!("{x:e}");
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let e: i32 = e.parse().unwrap_or(0);
        let sign = if e < 0 { '-' } else { '+' };
        format!("{m}e{sign}{:02}", e.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(n: usize, thr: f64) -> SteadySpec {
        SteadySpec {
            ota: "A2".into(),
            clk_out: 1,
            clk_com: 0,
            clk_mid: 0.5,
            threshold: thr,
            n,
            delay: 0.0,
            linear: false,
        }
    }

    /// Feed a 10 us clock and current i(t) on a 0.1 us grid.
    fn run(st: &mut SteadyState, i: impl Fn(f64) -> f64, tend: f64) -> Vec<SteadyEvent> {
        let mut ev = Vec::new();
        let mut k = 0u64;
        loop {
            let t = k as f64 * 1e-7;
            if t > tend {
                break;
            }
            let phase = (k % 100) as f64;
            let v = if phase >= 1.0 && phase < 51.0 {
                1.0
            } else {
                0.0
            };
            let e = st.point(t, i(t), v);
            if e != SteadyEvent::None {
                ev.push(e);
            }
            k += 1;
        }
        ev
    }

    #[test]
    fn constant_current_threshold() {
        // 4 sstol Iout / (N-1) with sstol = Iout = 1e-3, N = 10: 0.444 uA
        let thr = 4.0 * 1e-6 / 9.0;
        let mut st = SteadyState::new(spec(10, thr));
        let ev = run(&mut st, |_| 0.42e-6, 300e-6);
        assert!(matches!(ev[0], SteadyEvent::Detected(t) if (t - 100.1e-6).abs() < 1e-9));
        assert!(matches!(ev[1], SteadyEvent::Done(t) if (t - 200.1e-6).abs() < 1e-9));
        let mut st = SteadyState::new(spec(10, thr));
        assert!(run(&mut st, |_| 0.46e-6, 300e-6).is_empty());
    }

    #[test]
    fn decaying_current_is_extrapolated() {
        // oracle: 100 uA·exp(-t/100 us), N = 10 → detected at the 500 us edge
        let thr = 4.0 * 1e-6 / 9.0;
        let mut st = SteadyState::new(spec(10, thr));
        let ev = run(&mut st, |t| 1e-4 * (-t / 100e-6).exp(), 2e-3);
        assert!(matches!(ev[0], SteadyEvent::Detected(t) if (t - 500.1e-6).abs() < 1e-9));
    }

    #[test]
    fn log_numbers() {
        assert_eq!(repr(0.0011000099999999998), "0.0011000099999999998");
        assert_eq!(repr(5.001e-05), "5.001e-05");
        assert_eq!(repr(99990.00099990002), "99990.00099990002");
    }
}
