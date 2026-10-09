//! Generic multi-terminal stamping for compact models evaluated with dual
//! numbers ([`super::ad::Dual`]).
//!
//! A device is described by
//! - its terminals (global unknown indices; internal nodes included),
//! - `N` controlling voltages, each the difference of two terminals,
//! - charge branches `p -> n` whose charges are integrated (their
//!   displacement current flows from terminal `p` through the device to `n`).
//!
//! The model returns, as functions of the controlling voltages, the DC
//! current flowing *into the device* at every terminal and the charge of
//! every charge branch. The kernel integrates the charges, builds the
//! companion model at the (possibly limited) controlling voltages, stamps
//! it, runs the SPICE-style current convergence test, and keeps the
//! small-signal admittances for AC analysis.

use num_complex::Complex64;

/// Largest number of terminals of a kernel device.
const MAXT: usize = 16;

use super::ad::Dual;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, States, TruncCtx, UnknownAlloc};

#[derive(Debug, Clone)]
pub struct Kernel<const N: usize> {
    /// Global unknown of every local terminal.
    pub term: Vec<usize>,
    /// Controlling voltages as (local terminal +, local terminal -).
    pub ctrl: Vec<(usize, usize)>,
    /// Charge branches as (local terminal p, local terminal n).
    pub qbr: Vec<(usize, usize)>,
    /// Bit `k` set: charge branch `k` is left out of the small-signal
    /// (AC) capacitance matrix.
    pub no_ac: u64,
    /// Bit `k` set: terminal `k` is left out of the current convergence
    /// test (internal nodes whose net current is a cancellation of large
    /// branch currents).
    pub no_check: u64,
    /// In a transient the current convergence test looks at the first
    /// `n_check` terminals only (the external ones; an internal node's net
    /// current is only a KCL residual, and testing it costs LTspice's
    /// iteration counts an extra iteration per step: bjt/pushpull_tran).
    pub n_check: usize,
    h: Vec<usize>,
    /// First state slot: `ctrl.len()` limited control voltages, then
    /// (charge, current) per charge branch.
    pub st: usize,
    /// Small-signal conductance and capacitance matrices (nt x nt, row =
    /// terminal current, col = terminal voltage) at the last load.
    pub g: Vec<f64>,
    pub c: Vec<f64>,
    /// Terminal currents (into the device) at the last load: DC part and
    /// total (with charge currents).
    pub idc: Vec<f64>,
    pub itot: Vec<f64>,
    /// Charge-branch currents at the last load.
    pub iq: Vec<f64>,
    /// For the convergence test: DC currents and their derivatives wrt the
    /// controls at the last load.
    last_i: Vec<f64>,
    last_di: Vec<[f64; N]>,
    last_u: [f64; N],
    have_last: bool,
    /// Scratch: terminal-current Jacobian wrt the controls (nt rows),
    /// rewritten by every load.
    jac: Vec<[f64; N]>,
    /// Matrix handles of the stamp of control `m` in terminal row `k`, at
    /// `k * ctrl.len() + m`: (`+` terminal column, `-` terminal column).
    hc: Vec<(usize, usize)>,
    /// Controls whose two terminals are distinct unknowns. The matrix stamp
    /// of a control across a collapsed resistance (`Rc = 0`: collector and
    /// internal collector are one node) is `+j`, `-j` on one entry, so it
    /// is skipped (a third of a plain BJT's 13 controls). Its right-hand
    /// side term stays: after junction limiting the control may be nonzero.
    active: Vec<usize>,
}

impl<const N: usize> Kernel<N> {
    pub fn new(term: Vec<usize>, ctrl: Vec<(usize, usize)>, qbr: Vec<(usize, usize)>) -> Self {
        assert!(ctrl.len() <= N);
        let nt = term.len();
        assert!(nt <= MAXT);
        Self {
            term,
            ctrl,
            qbr,
            no_ac: 0,
            no_check: 0,
            n_check: nt,
            h: Vec::new(),
            st: 0,
            g: vec![0.0; nt * nt],
            c: vec![0.0; nt * nt],
            idc: vec![0.0; nt],
            itot: vec![0.0; nt],
            iq: Vec::new(),
            last_i: vec![0.0; nt],
            last_di: vec![[0.0; N]; nt],
            last_u: [0.0; N],
            have_last: false,
            jac: vec![[0.0; N]; nt],
            hc: Vec::new(),
            active: Vec::new(),
        }
    }

    pub fn nt(&self) -> usize {
        self.term.len()
    }

    /// Number of state slots used.
    pub fn n_states(&self) -> usize {
        self.ctrl.len() + 2 * self.qbr.len()
    }

    pub fn alloc_states(&mut self, a: &mut UnknownAlloc) {
        self.st = a.states(self.n_states());
        self.iq = vec![0.0; self.qbr.len()];
    }

    pub fn alloc_matrix(&mut self, m: &mut MatrixAlloc) {
        let nt = self.nt();
        self.h = Vec::with_capacity(nt * nt);
        for r in 0..nt {
            for c in 0..nt {
                self.h.push(m.entry(self.term[r], self.term[c]));
            }
        }
        self.hc.clear();
        for k in 0..nt {
            for &(a, b) in &self.ctrl {
                self.hc.push((self.h[k * nt + a], self.h[k * nt + b]));
            }
        }
        self.active = (0..self.ctrl.len())
            .filter(|&m| {
                let (a, b) = self.ctrl[m];
                self.term[a] != self.term[b]
            })
            .collect();
    }

    /// Raw controlling voltages at the solution vector `x`.
    pub fn controls(&self, x: &[f64]) -> [f64; N] {
        let mut u = [0.0; N];
        for (k, &(a, b)) in self.ctrl.iter().enumerate() {
            u[k] = x[self.term[a]] - x[self.term[b]];
        }
        u
    }

    /// Controlling voltages of the previous iteration (limited), from the states.
    pub fn old(&self, st: &States) -> [f64; N] {
        let mut u = [0.0; N];
        for (k, v) in u.iter_mut().enumerate().take(self.ctrl.len()) {
            *v = st.s[0][self.st + k];
        }
        u
    }

    /// Dual variables for the controls `u`.
    pub fn vars(&self, u: &[f64; N]) -> [Dual<N>; N] {
        std::array::from_fn(|k| Dual::var(u[k], k))
    }

    /// State slot of charge branch `k` (the charge; the current is `+1`).
    pub fn q_slot(&self, k: usize) -> usize {
        self.st + self.ctrl.len() + 2 * k
    }

    /// Stamp the companion model. `u_raw` are the unlimited controls (for
    /// the convergence test), `u` the limited ones at which `i` (DC currents
    /// into each terminal) and `q` (charge per charge branch) were evaluated.
    /// Returns false if the device-level current convergence test failed.
    pub fn load(
        &mut self,
        ck: &mut LoadCtx,
        u_raw: &[f64; N],
        u: &[f64; N],
        i: &[Dual<N>],
        q: &[Dual<N>],
        check: bool,
    ) -> bool {
        let nt = self.nt();
        let nc = self.ctrl.len();
        debug_assert_eq!(i.len(), nt);
        debug_assert_eq!(q.len(), self.qbr.len());
        // convergence test against the linear prediction of the last load
        let mut conv = true;
        if check && self.have_last {
            // at an operating point every terminal is tested
            let ncheck = if ck.is_tran() {
                self.n_check.min(nt)
            } else {
                nt
            };
            for k in 0..ncheck {
                if self.no_check & (1 << k) != 0 {
                    continue;
                }
                let mut ihat = self.last_i[k];
                for m in 0..nc {
                    ihat += self.last_di[k][m] * (u_raw[m] - self.last_u[m]);
                }
                if !ck.current_converged(ihat, i[k].v) {
                    conv = false;
                    break;
                }
            }
        }
        for k in 0..nt {
            self.last_i[k] = i[k].v;
            self.last_di[k] = i[k].d;
        }
        self.last_u = *u;
        self.have_last = true;
        for m in 0..nc {
            ck.st.s[0][self.st + m] = u[m];
        }
        // terminal currents and Jacobian wrt controls (scratch buffers that
        // need no clearing: this runs for every device in every Newton
        // iteration)
        let mut itot = [0.0f64; MAXT];
        let mut jac = std::mem::take(&mut self.jac);
        for k in 0..nt {
            itot[k] = i[k].v;
            jac[k] = i[k].d;
            self.idc[k] = i[k].v;
        }
        for (k, &(p, n)) in self.qbr.iter().enumerate() {
            let slot = self.q_slot(k);
            ck.st.s[0][slot] = q[k].v;
            let ag0 = ck.integrate(slot);
            let iq = ck.st.s[0][slot + 1];
            self.iq[k] = iq;
            itot[p] += iq;
            itot[n] -= iq;
            if ag0 != 0.0 {
                for m in 0..nc {
                    let dq = q[k].d[m];
                    jac[p][m] += ag0 * dq;
                    jac[n][m] -= ag0 * dq;
                }
            }
        }
        // stamp
        for k in 0..nt {
            let mut rhs = itot[k];
            for m in 0..nc {
                rhs -= jac[k][m] * u[m];
            }
            ck.rhs[self.term[k]] -= rhs;
        }
        for (jk, hk) in jac.iter().zip(self.hc.chunks_exact(nc.max(1))) {
            for &m in &self.active {
                let j = jk[m];
                if j != 0.0 {
                    let (ha, hb) = hk[m];
                    ck.mat[ha] += j;
                    ck.mat[hb] -= j;
                }
            }
        }
        self.jac = jac;
        // the small-signal matrices are only needed at an operating point
        if !ck.is_tran() {
            let mut cq = [[0.0f64; N]; MAXT];
            for (k, &(p, n)) in self.qbr.iter().enumerate() {
                if self.no_ac & (1 << k) != 0 {
                    continue;
                }
                for m in 0..nc {
                    let dq = q[k].d[m];
                    cq[p][m] += dq;
                    cq[n][m] -= dq;
                }
            }
            self.g.iter_mut().for_each(|x| *x = 0.0);
            self.c.iter_mut().for_each(|x| *x = 0.0);
            for k in 0..nt {
                let gk = &i[k].d;
                for (m, &(a, b)) in self.ctrl.iter().enumerate() {
                    self.g[k * nt + a] += gk[m];
                    self.g[k * nt + b] -= gk[m];
                    self.c[k * nt + a] += cq[k][m];
                    self.c[k * nt + b] -= cq[k][m];
                }
            }
        }
        self.itot.copy_from_slice(&itot[..nt]);
        conv
    }

    /// Small-signal stamp at the operating point of the last load.
    pub fn load_ac(&self, ck: &mut AcCtx) {
        let nt = self.nt();
        for k in 0..nt * nt {
            let (g, c) = (self.g[k], self.c[k]);
            if g != 0.0 || c != 0.0 {
                ck.mat[self.h[k]] += Complex64::new(g, ck.omega * c);
            }
        }
    }

    /// Small-signal terminal currents (into the device).
    pub fn ac_currents(&self, x: &[Complex64], omega: f64) -> Vec<Complex64> {
        let nt = self.nt();
        (0..nt)
            .map(|k| {
                (0..nt)
                    .map(|j| {
                        Complex64::new(self.g[k * nt + j], omega * self.c[k * nt + j])
                            * x[self.term[j]]
                    })
                    .sum()
            })
            .collect()
    }

    pub fn trunc(&self, c: &TruncCtx) -> f64 {
        (0..self.qbr.len())
            .map(|k| c.charge_step(self.q_slot(k)))
            .fold(f64::INFINITY, f64::min)
    }

    /// Forget the convergence history (new analysis / temperature).
    pub fn reset(&mut self) {
        self.have_last = false;
    }
}
