//! Setup and load contexts shared by all device groups.
//!
//! Unknown numbering: index 0 is ground (always 0 V, never solved). Unknowns
//! `1..=n` are node voltages (circuit nodes, then device-internal nodes) and
//! branch currents. Matrix row/col `i-1` corresponds to unknown `i`.
//!
//! Matrix handles: handle 0 is a "trash" slot that absorbs every stamp that
//! touches ground; real entries are `1 + sparse_handle`. Devices therefore
//! always stamp unconditionally with `mat[h] += g`.

use std::collections::HashMap;

use num_complex::Complex64;
use tspice_sparse::PatternBuilder;

use crate::SimError;

/// Kind of an unknown, for convergence tolerances and naming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownKind {
    Voltage,
    Current,
}

/// Phase A of setup: allocation of internal nodes, branch currents and state slots.
pub struct UnknownAlloc {
    pub names: Vec<String>,
    pub kinds: Vec<UnknownKind>,
    /// Device name (lower-case) -> branch-current unknown, for F/H/W and `I(...)`.
    pub branches: HashMap<String, usize>,
    pub n_states: usize,
}

impl UnknownAlloc {
    pub fn new(node_names: &[String]) -> Self {
        let mut names = Vec::with_capacity(node_names.len());
        let mut kinds = Vec::with_capacity(node_names.len());
        for n in node_names {
            names.push(n.clone());
            kinds.push(UnknownKind::Voltage);
        }
        if names.is_empty() {
            names.push("0".into());
            kinds.push(UnknownKind::Voltage);
        }
        Self {
            names,
            kinds,
            branches: HashMap::new(),
            n_states: 0,
        }
    }

    /// New internal node (e.g. a diode's ohmic node).
    pub fn internal_node(&mut self, name: String) -> usize {
        self.names.push(name);
        self.kinds.push(UnknownKind::Voltage);
        self.names.len() - 1
    }

    /// New branch-current unknown. If `register` is given, it becomes the
    /// sense current for that device name.
    pub fn branch(&mut self, name: String, register: Option<&str>) -> usize {
        self.names.push(name);
        self.kinds.push(UnknownKind::Current);
        let idx = self.names.len() - 1;
        if let Some(r) = register {
            self.branches.insert(r.to_ascii_lowercase(), idx);
        }
        idx
    }

    /// Reserve `n` consecutive state slots.
    pub fn states(&mut self, n: usize) -> usize {
        let s = self.n_states;
        self.n_states += n;
        s
    }
}

/// Phase B of setup: matrix entries.
pub struct MatrixAlloc<'a> {
    pub pb: PatternBuilder,
    pub branches: &'a HashMap<String, usize>,
    /// Circuit node name (lower-case) -> unknown index.
    pub nodes: &'a HashMap<String, usize>,
    pub kinds: &'a [UnknownKind],
    pub names: &'a [String],
    /// Device output variables (lower-case names like `i(s1)`, `ib(q1)`)
    /// that behavioral expressions may read quasi-statically.
    pub outputs: &'a [String],
    /// Output indices requested so far (each becomes a probe slot).
    pub probes: Vec<usize>,
}

impl MatrixAlloc<'_> {
    /// Handle for entry (row unknown, col unknown). Ground maps to the trash slot 0.
    pub fn entry(&mut self, r: usize, c: usize) -> usize {
        if r == 0 || c == 0 {
            0
        } else {
            1 + self.pb.entry(r - 1, c - 1)
        }
    }

    /// The 4 entries of a two-terminal conductance between a and b:
    /// `[aa, bb, ab, ba]`.
    pub fn conductance(&mut self, a: usize, b: usize) -> [usize; 4] {
        [
            self.entry(a, a),
            self.entry(b, b),
            self.entry(a, b),
            self.entry(b, a),
        ]
    }

    /// VCCS entries: current from `p` to `n` controlled by V(cp, cn):
    /// `[p_cp, p_cn, n_cp, n_cn]`.
    pub fn vccs(&mut self, p: usize, n: usize, cp: usize, cn: usize) -> [usize; 4] {
        [
            self.entry(p, cp),
            self.entry(p, cn),
            self.entry(n, cp),
            self.entry(n, cn),
        ]
    }

    pub fn branch_of(&self, dev: &str) -> Option<usize> {
        self.branches.get(&dev.to_ascii_lowercase()).copied()
    }

    /// Probe slot for a device current `f(dev)` that has no branch unknown
    /// (quasi-static reference, LTspice "no instantaneous feedback").
    pub fn probe_of(&mut self, f: &str, dev: &str) -> Option<usize> {
        let want = format!("{}({})", f.to_ascii_lowercase(), dev.to_ascii_lowercase());
        let oi = self.outputs.iter().position(|n| *n == want)?;
        if let Some(p) = self.probes.iter().position(|&o| o == oi) {
            return Some(p);
        }
        self.probes.push(oi);
        Some(self.probes.len() - 1)
    }

    pub fn node_of(&self, name: &str) -> Option<usize> {
        if name == "0" || name.eq_ignore_ascii_case("gnd") {
            return Some(0);
        }
        self.nodes.get(&name.to_ascii_lowercase()).copied()
    }

    pub fn dim(&self) -> usize {
        self.kinds.len()
    }
}

/// History of device state vectors: `s[0]` is the state being computed at the
/// current time point/iteration, `s[1]` the last accepted time point, etc.
#[derive(Debug, Clone)]
pub struct States {
    pub s: Vec<Vec<f64>>,
}

pub const STATE_DEPTH: usize = 5;

impl States {
    pub fn new(n: usize) -> Self {
        Self {
            s: vec![vec![0.0; n]; STATE_DEPTH],
        }
    }
    #[inline]
    pub fn get(&self, k: usize, i: usize) -> f64 {
        self.s[k][i]
    }
    /// After an accepted time point: shift history, and start the next point
    /// from a copy of the accepted state.
    pub fn rotate(&mut self) {
        self.s.rotate_right(1);
        let (a, b) = self.s.split_at_mut(1);
        a[0].copy_from_slice(&b[0]);
    }
    /// Restart the current point from the last accepted state (rejected step).
    pub fn restore(&mut self) {
        let (a, b) = self.s.split_at_mut(1);
        a[0].copy_from_slice(&b[0]);
    }
    /// Make the whole history equal to the current state (start of transient).
    pub fn fill_history(&mut self) {
        let (a, b) = self.s.split_at_mut(1);
        for h in b.iter_mut() {
            h.copy_from_slice(&a[0]);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Trap,
    Gear,
}

/// Integration coefficients for the current time step.
#[derive(Debug, Clone, Copy)]
pub struct Integ {
    pub method: Method,
    /// 1 (backward Euler) or 2 (trapezoidal / Gear-2).
    pub order: usize,
    /// `dq/dt ≈ ag[0] q0 + ag[1] q1 + ag[2] q2 + ci1 * i1` with `i1` the
    /// previous point's derivative (trap: `ag = [2/h, -2/h, 0]`, `ci1 = -1`;
    /// BE: `[1/h, -1/h, 0]`, 0; Gear-2: three terms, 0).
    pub ag: [f64; 3],
    /// Coefficient of the previous derivative (trapezoidal only).
    pub ci1: f64,
    /// Step sizes: `h[0]` current step, `h[1]` previous, ...
    pub h: [f64; 4],
}

impl Integ {
    pub fn new(method: Method, order: usize, h: [f64; 4]) -> Self {
        let mut ag = [0.0; 3];
        let mut ci1 = 0.0;
        match (method, order) {
            (_, 1) => {
                ag[0] = 1.0 / h[0];
                ag[1] = -1.0 / h[0];
            }
            (Method::Trap, _) => {
                ag[0] = 2.0 / h[0];
                ag[1] = -2.0 / h[0];
                ci1 = -1.0;
            }
            (Method::Gear, _) => {
                let (h0, h1) = (h[0], h[1]);
                ag[0] = (2.0 * h0 + h1) / (h0 * (h0 + h1));
                ag[1] = -(h0 + h1) / (h0 * h1);
                ag[2] = h0 / (h1 * (h0 + h1));
            }
        }
        Self {
            method,
            order,
            ag,
            ci1,
            h,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitMode {
    /// First Newton iteration of a DC solve: junctions start at their
    /// critical voltage (or off).
    Junction,
    /// Regular iteration.
    Float,
}

/// Global numeric parameters seen by devices.
#[derive(Debug, Clone)]
pub struct SimParams {
    pub abstol: f64,
    pub reltol: f64,
    pub vntol: f64,
    pub chgtol: f64,
    pub trtol: f64,
    pub gmin: f64,
    pub gfarad: f64,
    pub temp: f64,
    pub tnom: f64,
    pub thev_induc: bool,
    pub defl: f64,
    pub defw: f64,
    pub defad: f64,
    pub defas: f64,
    /// The circuit's analysis is `.ac` or `.noise` (in the LTspice dialect
    /// some device defaults differ in small-signal runs).
    pub small_signal: bool,
    /// An `.ac` or `.noise` analysis is being done (B-source `smallsig()`).
    pub smallsig: bool,
    /// A `.noise` analysis is being done (B-source `noise()`).
    pub noise_an: bool,
    /// Transient convergence fallback: MOS levels 1-3 smooth the gate-charge
    /// step at threshold under forward body bias (see
    /// `devices::mos_charge::charges`). Off unless the run would otherwise
    /// abort with a too-small time step.
    pub smooth_charge: bool,
    /// `.options cshuntintern` (F): capacitance on device-internal nodes.
    pub cshunt_int: f64,
    /// Turn off the behavioral-source transition location
    /// (`TSPICE_NO_TRANSITION`, for comparisons).
    pub no_transition: bool,
    /// Turn off the capacitor extremum landing (`TSPICE_NO_EXTREMUM`).
    pub no_extremum: bool,
}

impl SimParams {
    /// SPICE defaults (27 degC), for unit tests.
    pub fn test_default() -> Self {
        Self {
            abstol: 1e-12,
            reltol: 1e-3,
            vntol: 1e-6,
            chgtol: 1e-14,
            trtol: 2.0,
            gmin: 1e-12,
            gfarad: 1e-12,
            temp: 27.0,
            tnom: 27.0,
            thev_induc: false,
            defl: 100e-6,
            defw: 100e-6,
            defad: 0.0,
            defas: 0.0,
            small_signal: false,
            smallsig: false,
            noise_an: false,
            smooth_charge: false,
            cshunt_int: 0.0,
            no_transition: false,
            no_extremum: false,
        }
    }
}

/// Context for a DC / transient load (Newton linearization).
pub struct LoadCtx<'a> {
    pub mat: &'a mut [f64],
    pub rhs: &'a mut [f64],
    /// Current Newton iterate (index 0 is ground = 0).
    pub x: &'a [f64],
    pub st: &'a mut States,
    pub p: &'a SimParams,
    /// `Some` in transient analysis.
    pub integ: Option<Integ>,
    pub time: f64,
    pub init: InitMode,
    /// Source stepping factor (1 = full sources).
    pub src_factor: f64,
    /// Count of devices that limited or failed their own convergence test.
    pub noncon: u32,
    /// Hold initial conditions (OP with `.ic` / `ic=`), or `uic` start.
    pub use_ic: bool,
    /// True for the very first transient load after a `uic` start.
    pub uic: bool,
    /// Quasi-static device-current probes (values of the output variables
    /// listed in [`MatrixAlloc::probes`] at the previous Newton iterate).
    pub probes: &'a [f64],
    /// First transient Newton iteration of a step: the linear
    /// extrapolation of the last two accepted points (see
    /// `Engine::x_lin`).
    pub x_lin: Option<&'a [f64]>,
    /// Round-off floor of the currents at the previous Newton iteration of
    /// this solve (0 at the first): about 64·eps·G·V for the largest
    /// conductance G and node voltage V of the matrix. A device current
    /// that changes by less than this between iterations is converged as
    /// far as the linear solve can tell.
    pub i_floor: f64,
}

impl LoadCtx<'_> {
    #[inline]
    pub fn v(&self, n: usize) -> f64 {
        self.x[n]
    }
    #[inline]
    pub fn add(&mut self, h: usize, g: f64) {
        self.mat[h] += g;
    }
    #[inline]
    pub fn stamp_g(&mut self, h: &[usize; 4], g: f64) {
        self.mat[h[0]] += g;
        self.mat[h[1]] += g;
        self.mat[h[2]] -= g;
        self.mat[h[3]] -= g;
    }
    /// Stamp VCCS `I(p->n) = g * V(cp,cn)` with entries from [`MatrixAlloc::vccs`].
    #[inline]
    pub fn stamp_vccs(&mut self, h: &[usize; 4], g: f64) {
        self.mat[h[0]] += g;
        self.mat[h[1]] -= g;
        self.mat[h[2]] -= g;
        self.mat[h[3]] += g;
    }
    /// Current `i` flowing out of node `a` into node `b` through the device
    /// (an independent current contribution of the linearization).
    #[inline]
    pub fn stamp_i(&mut self, a: usize, b: usize, i: f64) {
        self.rhs[a] -= i;
        self.rhs[b] += i;
    }
    #[inline]
    pub fn is_tran(&self) -> bool {
        self.integ.is_some()
    }

    /// Integrate the charge in state slot `q` (current goes to slot `q+1`).
    /// Returns `ag0` (the factor that multiplies dq/dv to get the companion
    /// conductance). In DC mode returns 0 and sets the current to 0.
    #[inline(always)]
    pub fn integrate(&mut self, q: usize) -> f64 {
        let Some(ig) = self.integ else {
            self.st.s[0][q + 1] = 0.0;
            return 0.0;
        };
        let (s0, rest) = self.st.s.split_at_mut(1);
        let (s1, s2) = (&rest[0], &rest[1]);
        let q1 = s1[q];
        // ag0 (q0 - q1) is the BE/trap form; Gear adds the q1/q2 terms
        let mut i = ig.ag[0] * (s0[0][q] - q1) + ig.ci1 * s1[q + 1];
        if ig.ag[2] != 0.0 {
            i = ig.ag[0] * s0[0][q] + ig.ag[1] * q1 + ig.ag[2] * s2[q];
        }
        s0[0][q + 1] = i;
        ig.ag[0]
    }

    /// Junction/convergence helper: SPICE-style test of a predicted vs.
    /// computed current.
    #[inline]
    pub fn current_converged(&self, i_hat: f64, i: f64) -> bool {
        (i_hat - i).abs() <= self.p.reltol * i_hat.abs().max(i.abs()) + self.p.abstol
    }
}

/// Context for AC (complex) stamping at the operating point.
pub struct AcCtx<'a> {
    pub mat: &'a mut [Complex64],
    pub rhs: &'a mut [Complex64],
    /// Operating point.
    pub x: &'a [f64],
    pub st: &'a States,
    pub omega: f64,
    pub p: &'a SimParams,
}

impl AcCtx<'_> {
    #[inline]
    pub fn add(&mut self, h: usize, y: Complex64) {
        self.mat[h] += y;
    }
    #[inline]
    pub fn add_re(&mut self, h: usize, g: f64) {
        self.mat[h].re += g;
    }
    #[inline]
    pub fn stamp_y(&mut self, h: &[usize; 4], y: Complex64) {
        self.mat[h[0]] += y;
        self.mat[h[1]] += y;
        self.mat[h[2]] -= y;
        self.mat[h[3]] -= y;
    }
    #[inline]
    pub fn stamp_g(&mut self, h: &[usize; 4], g: f64) {
        self.stamp_y(h, Complex64::new(g, 0.0));
    }
    /// Capacitance `c` between the nodes of conductance handles `h`.
    #[inline]
    pub fn stamp_c(&mut self, h: &[usize; 4], c: f64) {
        self.stamp_y(h, Complex64::new(0.0, self.omega * c));
    }
    #[inline]
    pub fn stamp_vccs(&mut self, h: &[usize; 4], g: Complex64) {
        self.mat[h[0]] += g;
        self.mat[h[1]] -= g;
        self.mat[h[2]] -= g;
        self.mat[h[3]] += g;
    }
}

/// Context for local truncation error estimation.
pub struct TruncCtx<'a> {
    pub st: &'a States,
    pub integ: Integ,
    pub p: &'a SimParams,
    /// Minimum step for event location.
    pub hmin: f64,
    /// Time at the start of the step.
    pub time: f64,
    /// Set by a device to reject the step even if the returned step is
    /// not much smaller than the trial (event location).
    pub reject: std::cell::Cell<bool>,
    /// Set by a device whose state changes discontinuously within the
    /// trial step (a switch toggling): truncation-error estimates of the
    /// other devices are meaningless across it and are ignored.
    pub event: std::cell::Cell<bool>,
}

impl TruncCtx<'_> {
    /// Suggested time step from the LTE of the charge in state slot `q`
    /// (current in `q+1`). Classical SPICE divided-difference estimator.
    pub fn charge_step(&self, q: usize) -> f64 {
        self.charge_step_k(q, 1.0)
    }

    /// [`charge_step`](Self::charge_step) with the current part of the
    /// tolerance (`abstol + reltol*max|i|`) scaled by `kv`.
    pub fn charge_step_k(&self, q: usize, kv: f64) -> f64 {
        let ig = &self.integ;
        let order = ig.order;
        let s = &self.st.s;
        let i0 = s[0][q + 1].abs();
        let i1 = s[1][q + 1].abs();
        let volttol = kv * (self.p.abstol + self.p.reltol * i0.max(i1));
        let q0 = s[0][q].abs();
        let q1 = s[1][q].abs();
        let chargetol = self.p.reltol * q0.max(q1).max(self.p.chgtol) / ig.h[0];
        let tol = volttol.max(chargetol);
        let mut diff = [0.0f64; 4];
        for (i, d) in diff.iter_mut().enumerate().take(order + 2) {
            *d = s[i][q];
        }
        let mut deltmp = [0.0f64; 4];
        deltmp[..=order].copy_from_slice(&ig.h[..=order]);
        let mut j = order as isize;
        loop {
            for i in 0..=(j as usize) {
                diff[i] = (diff[i] - diff[i + 1]) / deltmp[i];
            }
            j -= 1;
            if j < 0 {
                break;
            }
            for i in 0..=(j as usize) {
                deltmp[i] = deltmp[i + 1] + ig.h[i];
            }
        }
        let factor = match (ig.method, order) {
            (_, 1) => 0.5,
            (Method::Trap, _) => 1.0 / 12.0,
            (Method::Gear, _) => 2.0 / 9.0,
        };
        let del = self.p.trtol * tol / (self.p.abstol.max(factor * diff[0].abs()));
        static DEBUG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *DEBUG.get_or_init(|| std::env::var_os("TSPICE_DEBUG_LTE").is_some()) {
            eprintln!(
                "lte q={q} order={order} h={:?} s=[{:e},{:e},{:e},{:e}] i=[{:e},{:e}] tol={tol:e} diff={:e}",
                &ig.h[..3],
                s[0][q],
                s[1][q],
                s[2][q],
                s[3][q],
                s[0][q + 1],
                s[1][q + 1],
                diff[0]
            );
        }
        match order {
            1 => del,
            2 => del.sqrt(),
            k => del.powf(1.0 / k as f64),
        }
    }
}

/// Description of an output variable produced by a device group.
#[derive(Debug, Clone)]
pub struct OutVar {
    pub name: String,
    pub kind: tspice_wave::dataset::VarKind,
}

/// Display name of a device in output vectors. The engine renames elements
/// to `FlatCircuit::display_names` (LTspice keeps the case as written), so
/// this is the identity.
pub fn dev_display(name: &str) -> String {
    name.to_string()
}

pub fn err_setup(msg: impl Into<String>) -> SimError {
    SimError::Setup(msg.into())
}

/// Context for noise evaluation at the operating point.
pub struct NoiseCtx<'a> {
    /// Operating point.
    pub x: &'a [f64],
    pub st: &'a States,
    pub p: &'a SimParams,
    /// Frequency (Hz).
    pub freq: f64,
}

impl NoiseCtx<'_> {
    /// Boltzmann constant times the circuit temperature (J).
    pub fn kt(&self) -> f64 {
        crate::devices::junction::BOLTZ * (self.p.temp + crate::devices::junction::CTOK)
    }
    /// Thermal-noise current density 4kT*g (A^2/Hz) of a conductance.
    pub fn thermal(&self, g: f64) -> f64 {
        4.0 * self.kt() * g.abs()
    }
    /// Shot-noise current density 2q|i| (A^2/Hz).
    pub fn shot(&self, i: f64) -> f64 {
        2.0 * crate::devices::junction::CHARGE * i.abs()
    }
    /// Flicker-noise density kf*|i|^af/f (A^2/Hz).
    pub fn flicker(&self, kf: f64, af: f64, i: f64) -> f64 {
        if kf == 0.0 || self.freq <= 0.0 {
            0.0
        } else {
            kf * i.abs().max(1e-38).powf(af) / self.freq
        }
    }
}

/// Where a noise generator sits in the MNA system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoisePort {
    /// Current generator between two nodes (A^2/Hz).
    Current(usize, usize),
    /// Voltage generator in the equation row of a branch unknown (V^2/Hz).
    Branch(usize),
    /// One current generator driving both a->b and c->d (fully correlated;
    /// an A-device common-mode input current noise).
    CurrentPair(usize, usize, usize, usize),
}

/// One noise generator: owning device (display name), port, density.
#[derive(Debug, Clone)]
pub struct NoiseSrc {
    pub dev: String,
    /// Mechanism (`rd`, `sid`, `fid`, ...) for semiconductor devices, which
    /// LTspice reports separately as `v(M1.sid)`; empty for passives.
    pub part: &'static str,
    pub port: NoisePort,
    pub psd: f64,
}
