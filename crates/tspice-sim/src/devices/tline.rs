//! Lossless transmission line `T a1 b1 a2 b2 Z0= Td=` (or `F= [NL=]`),
//! by the method of characteristics (Branin 1967; SPICE3 TRA):
//!
//! ```text
//! V1(t) - Z0 I1(t) = V2(t-Td) + Z0 I2(t-Td)
//! V2(t) - Z0 I2(t) = V1(t-Td) + Z0 I1(t-Td)
//! ```
//!
//! with I1/I2 the currents into the `a1`/`a2` terminals. In DC the line is
//! a wire (`V1 = V2`, `I1 = -I2`); in AC the delay is `exp(-jwTd)`. The
//! time step is limited to Td so the delayed values come from the stored
//! history. Output vectors follow LTspice (oracle, sim2/tline): `Ia`/`Ib`
//! are the currents into `a1`/`a2`, `Ic`/`Id` into `b1`/`b2`.

use num_complex::Complex64;
use tspice_netlist::circuit::Element;
use tspice_wave::dataset::VarKind;

use super::{DeviceGroup, param};
use crate::SimError;
use crate::ctx::{AcCtx, LoadCtx, MatrixAlloc, OutVar, States, UnknownAlloc, dev_display};

const QUAD_INTERP: bool = true;

#[derive(Debug, Clone)]
struct TLine {
    name: String,
    n: [usize; 4],
    z0: f64,
    td: f64,
    br1: usize,
    br2: usize,
    /// [br1: a1, b1, i1, a2, b2, i2], [br2: same], kcl [a1,b1,a2,b2]
    h1: [usize; 6],
    h2: [usize; 6],
    hk: [usize; 4],
    /// (t, v1, i1, v2, i2)
    hist: Vec<(f64, f64, f64, f64, f64)>,
    /// Time of the current trial and the delayed values used for it.
    trial_t: f64,
    /// Delayed values in use, and the history interval (its lower point)
    /// of the last accepted point's delayed time (see `load`).
    cached: (f64, f64, f64, f64),
    cache_key: Option<f64>,
    /// `IC=v1,i1,v2,i2`: the port values before t = 0, used with `uic`
    /// (oracle: tline/tline_ic; ignored without uic).
    ic: Option<(f64, f64, f64, f64)>,
    use_ic: bool,
}

#[derive(Debug, Default)]
pub struct TLineGroup {
    devs: Vec<TLine>,
}

impl TLineGroup {
    pub fn add(&mut self, e: &Element) -> Result<(), SimError> {
        if e.nodes.len() < 4 {
            return Err(SimError::Setup(format!("{}: expected 4 nodes", e.name)));
        }
        let z0 = param(e, &["zo", "z0"]).ok_or_else(|| {
            SimError::Setup(format!("{}: transmission line Z0 must be given", e.name))
        })?;
        // no Td and no F: Td = 0 (NL alone is ignored the same way), which
        // LTspice runs. tspice treats it as a wire between the ports, also
        // in a transient; this matches LTspice with resistive terminations
        // (with a reactive one LTspice's zero-delay history lags erratically;
        // oracle: tline/adv_tline_zero)
        let td = match (param(e, &["td"]), param(e, &["f"])) {
            (Some(td), _) => td,
            (None, Some(f)) => param(e, &["nl"]).unwrap_or(0.25) / f,
            (None, None) => 0.0,
        };
        if !(td >= 0.0 && z0 > 0.0) {
            return Err(SimError::Setup(format!(
                "{}: Zo must be positive and Td not negative",
                e.name
            )));
        }
        self.devs.push(TLine {
            name: e.name.clone(),
            n: [
                e.nodes[0] as usize,
                e.nodes[1] as usize,
                e.nodes[2] as usize,
                e.nodes[3] as usize,
            ],
            z0,
            td,
            br1: 0,
            br2: 0,
            h1: [0; 6],
            h2: [0; 6],
            hk: [0; 4],
            hist: Vec::new(),
            trial_t: f64::NAN,
            cached: (0.0, 0.0, 0.0, 0.0),
            cache_key: None,
            ic: (1..=4)
                .any(|i| e.params.contains_key(&format!("ic{i}")) || e.params.contains_key("ic"))
                .then(|| {
                    let g = |i: usize| {
                        e.params
                            .get(&format!("ic{i}"))
                            .or(if i == 1 { e.params.get("ic") } else { None })
                            .copied()
                            .unwrap_or(0.0)
                    };
                    (g(1), g(2), g(3), g(4))
                }),
            use_ic: false,
        });
        Ok(())
    }
}

impl TLine {
    fn delayed(&self, t: f64) -> (f64, f64, f64, f64) {
        let td = t - self.td;
        let h = &self.hist;
        let g = |p: &(f64, f64, f64, f64, f64)| (p.1, p.2, p.3, p.4);
        if td < 0.0
            && self.use_ic
            && let Some(ic) = self.ic
        {
            return ic;
        }
        if h.is_empty() {
            return (0.0, 0.0, 0.0, 0.0);
        }
        if td <= h[0].0 {
            return g(&h[0]);
        }
        let k = h.partition_point(|p| p.0 <= td);
        if k >= h.len() {
            return g(&h[h.len() - 1]);
        }
        let (p0, p1) = (&h[k - 1], &h[k]);
        if p1.0 <= p0.0 {
            return g(p1);
        }
        if QUAD_INTERP {
            // three points: the bracketing pair and the one before it
            // (oracle: tline/tline_reflect, first sample of a delayed ramp)
            let p2 = if k >= 2 {
                Some(&h[k - 2])
            } else if k + 1 < h.len() {
                Some(&h[k + 1])
            } else {
                None
            };
            if let Some(p2) = p2
                && p2.0 != p0.0
                && p2.0 != p1.0
            {
                let (t0, t1, t2) = (p0.0, p1.0, p2.0);
                let w0 = (td - t1) * (td - t2) / ((t0 - t1) * (t0 - t2));
                let w1 = (td - t0) * (td - t2) / ((t1 - t0) * (t1 - t2));
                let w2 = (td - t0) * (td - t1) / ((t2 - t0) * (t2 - t1));
                let q = |a: f64, b: f64, c: f64| a * w0 + b * w1 + c * w2;
                return (
                    q(p0.1, p1.1, p2.1),
                    q(p0.2, p1.2, p2.2),
                    q(p0.3, p1.3, p2.3),
                    q(p0.4, p1.4, p2.4),
                );
            }
        }
        let f = (td - p0.0) / (p1.0 - p0.0);
        let l = |a: f64, b: f64| a + (b - a) * f;
        (l(p0.1, p1.1), l(p0.2, p1.2), l(p0.3, p1.3), l(p0.4, p1.4))
    }
    /// Time of the last history point at or before `td` (-inf if none).
    fn lower_point(&self, td: f64) -> f64 {
        let k = self.hist.partition_point(|p| p.0 <= td);
        if k == 0 {
            f64::NEG_INFINITY
        } else {
            self.hist[k - 1].0
        }
    }
    fn port_v(&self, x: &[f64]) -> (f64, f64) {
        (x[self.n[0]] - x[self.n[1]], x[self.n[2]] - x[self.n[3]])
    }
}

impl DeviceGroup for TLineGroup {
    fn kind(&self) -> &'static str {
        "T"
    }
    fn save_extra(&self) -> Vec<f64> {
        // per line: history length, then (t, v1, i1, v2, i2) records
        let mut v = Vec::new();
        for d in &self.devs {
            v.push(d.hist.len() as f64);
            for h in &d.hist {
                v.extend_from_slice(&[h.0, h.1, h.2, h.3, h.4]);
            }
        }
        v
    }
    fn load_extra(&mut self, data: &[f64]) {
        let mut k = 0;
        for d in &mut self.devs {
            let Some(&n) = data.get(k) else { return };
            k += 1;
            d.hist.clear();
            for _ in 0..n as usize {
                let Some(r) = data.get(k..k + 5) else { return };
                d.hist.push((r[0], r[1], r[2], r[3], r[4]));
                k += 5;
            }
        }
    }
    fn len(&self) -> usize {
        self.devs.len()
    }
    fn alloc_unknowns(&mut self, a: &mut UnknownAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            d.br1 = a.branch(format!("{}#i1", d.name), None);
            d.br2 = a.branch(format!("{}#i2", d.name), None);
        }
        Ok(())
    }
    fn alloc_matrix(&mut self, m: &mut MatrixAlloc) -> Result<(), SimError> {
        for d in &mut self.devs {
            let [a1, b1, a2, b2] = d.n;
            let row = |m: &mut MatrixAlloc, r: usize| {
                [
                    m.entry(r, a1),
                    m.entry(r, b1),
                    m.entry(r, d.br1),
                    m.entry(r, a2),
                    m.entry(r, b2),
                    m.entry(r, d.br2),
                ]
            };
            d.h1 = row(m, d.br1);
            d.h2 = row(m, d.br2);
            d.hk = [
                m.entry(a1, d.br1),
                m.entry(b1, d.br1),
                m.entry(a2, d.br2),
                m.entry(b2, d.br2),
            ];
        }
        Ok(())
    }
    fn load(&mut self, c: &mut LoadCtx) {
        for d in &mut self.devs {
            c.add(d.hk[0], 1.0);
            c.add(d.hk[1], -1.0);
            c.add(d.hk[2], 1.0);
            c.add(d.hk[3], -1.0);
            let z = d.z0;
            // own port terms
            c.add(d.h1[0], 1.0);
            c.add(d.h1[1], -1.0);
            c.add(d.h1[2], -z);
            c.add(d.h2[3], 1.0);
            c.add(d.h2[4], -1.0);
            c.add(d.h2[5], -z);
            if c.is_tran() && d.td > 0.0 {
                if d.hist.is_empty() {
                    let (v1, v2) = d.port_v(c.x);
                    d.hist.push((0.0, v1, c.x[d.br1], v2, c.x[d.br2]));
                }
                if c.time != d.trial_t {
                    // LTspice refreshes the delayed values only when the
                    // delayed time lies in a different history interval
                    // than the delayed time of the last accepted point;
                    // otherwise it keeps the values it computed last, even
                    // those of a rejected trial (oracle: tline/tline_ic,
                    // tline/tline_freq).
                    d.trial_t = c.time;
                    let key = d.lower_point(c.time - d.td);
                    if d.cache_key != Some(key) {
                        d.cached = d.delayed(c.time);
                    }
                }
                let (v1, i1, v2, i2) = d.cached;
                c.rhs[d.br1] += v2 + z * i2;
                c.rhs[d.br2] += v1 + z * i1;
            } else {
                // DC: E1 = V2 + Z0 I2, E2 = V1 + Z0 I1 at the same instant
                c.add(d.h1[3], -1.0);
                c.add(d.h1[4], 1.0);
                c.add(d.h1[5], -z);
                c.add(d.h2[0], -1.0);
                c.add(d.h2[1], 1.0);
                c.add(d.h2[2], -z);
            }
        }
    }
    fn init_uic(&mut self, _x: &[f64], _st: &mut States) {
        for d in &mut self.devs {
            d.use_ic = d.ic.is_some();
        }
    }
    fn accept(&mut self, x: &[f64], _st: &States, time: f64) {
        for d in &mut self.devs {
            let (v1, v2) = d.port_v(x);
            if d.hist.is_empty() {
                d.hist.push((0.0, v1, x[d.br1], v2, x[d.br2]));
            }
            d.hist.push((time, v1, x[d.br1], v2, x[d.br2]));
            d.trial_t = f64::NAN;
            d.cache_key = Some(d.lower_point(time - d.td));
            let keep_from = time - 2.0 * d.td;
            let k = d.hist.partition_point(|p| p.0 < keep_from);
            if k > 1 {
                d.hist.drain(..k - 1);
            }
        }
    }
    fn load_ac(&mut self, c: &mut AcCtx) {
        for d in &self.devs {
            let k = Complex64::from_polar(1.0, -c.omega * d.td);
            let z = d.z0;
            c.add_re(d.hk[0], 1.0);
            c.add_re(d.hk[1], -1.0);
            c.add_re(d.hk[2], 1.0);
            c.add_re(d.hk[3], -1.0);
            c.add_re(d.h1[0], 1.0);
            c.add_re(d.h1[1], -1.0);
            c.add_re(d.h1[2], -z);
            c.add(d.h1[3], -k);
            c.add(d.h1[4], k);
            c.add(d.h1[5], -k * z);
            c.add_re(d.h2[3], 1.0);
            c.add_re(d.h2[4], -1.0);
            c.add_re(d.h2[5], -z);
            c.add(d.h2[0], -k);
            c.add(d.h2[1], k);
            c.add(d.h2[2], -k * z);
        }
    }
    fn time_hints(&self) -> (f64, f64) {
        let m = self
            .devs
            .iter()
            .map(|d| d.td)
            .filter(|t| *t > 0.0)
            .fold(f64::INFINITY, f64::min);
        (f64::INFINITY, m)
    }
    fn outputs(&self, out: &mut Vec<OutVar>) {
        for d in &self.devs {
            for p in ["Ia", "Ib", "Ic", "Id"] {
                out.push(OutVar {
                    name: format!("{p}({})", dev_display(&d.name)),
                    kind: VarKind::DeviceCurrent,
                });
            }
        }
    }
    fn eval_outputs(&self, x: &[f64], _st: &States, out: &mut Vec<f64>) {
        for d in &self.devs {
            out.extend([x[d.br1], x[d.br2], -x[d.br1], -x[d.br2]]);
        }
    }
    fn eval_outputs_ac(&self, x: &[Complex64], _omega: f64, out: &mut Vec<Complex64>) {
        for d in &self.devs {
            out.extend([x[d.br1], x[d.br2], -x[d.br1], -x[d.br2]]);
        }
    }
}
