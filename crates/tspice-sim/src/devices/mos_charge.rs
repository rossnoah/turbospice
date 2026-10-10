//! Intrinsic charge model of MOSFET levels 1, 2 and 3 (LTspice dialect).
//!
//! LTspice documents a "Yang-Chatterjee charge-based model" for these
//! levels. Its behaviour was measured with the oracle (small-signal
//! capacitance matrices over bias, see re/docs/spec/answers.md) and matches
//! the linear-charge model of Yang & Chatterjee in the form used by the
//! BSIM charge model with 0/100 drain/source partition (Sheu et al., IEEE
//! JSSC 1987; BSIM3 `capMod=0`):
//!
//! * accumulation (`vgb <= vfb`): `Qg = Cox (vgb - vfb)`;
//! * depletion (`vgs <= vth`): `Qg = Cox K1 (sqrt(K1^2/4 + vgb - vfb) - K1/2)`;
//! * inversion: linear-charge model with the bulk-charge factor
//!   `A = 1 + K1/sqrt(x) (1/2 - 1/(3.488 + 1.6728 x))`, `x = phi - vbs`,
//!   `vth = vbi + K1 sqrt(x)`, `vdsat = (vgs - vth)/A`;
//!   saturation puts all channel charge on the source.
//!
//! `K1` is a (barely documented) model parameter, default 0.25; it is
//! independent of `Gamma`. `vfb = vbi - phi` with the DC model's
//! built-in voltage. In inversion the body bias is clamped at zero, and
//! LTspice keeps the vbs derivatives of the clamped point (oracle).

use std::ops::{Add, Div, Mul, Neg, Sub};

/// Value with derivatives w.r.t. (vgs, vds, vbs).
#[derive(Debug, Clone, Copy, PartialEq)]
struct D {
    v: f64,
    d: [f64; 3],
}

impl D {
    fn c(v: f64) -> D {
        D { v, d: [0.0; 3] }
    }
    fn var(v: f64, i: usize) -> D {
        let mut d = [0.0; 3];
        d[i] = 1.0;
        D { v, d }
    }
    fn sqrt(self) -> D {
        let s = self.v.sqrt();
        let k = 0.5 / s;
        D {
            v: s,
            d: [self.d[0] * k, self.d[1] * k, self.d[2] * k],
        }
    }
}

impl Add for D {
    type Output = D;
    fn add(self, o: D) -> D {
        D {
            v: self.v + o.v,
            d: [self.d[0] + o.d[0], self.d[1] + o.d[1], self.d[2] + o.d[2]],
        }
    }
}
impl Sub for D {
    type Output = D;
    fn sub(self, o: D) -> D {
        D {
            v: self.v - o.v,
            d: [self.d[0] - o.d[0], self.d[1] - o.d[1], self.d[2] - o.d[2]],
        }
    }
}
impl Neg for D {
    type Output = D;
    fn neg(self) -> D {
        D {
            v: -self.v,
            d: [-self.d[0], -self.d[1], -self.d[2]],
        }
    }
}
impl Mul for D {
    type Output = D;
    fn mul(self, o: D) -> D {
        D {
            v: self.v * o.v,
            d: [
                self.d[0] * o.v + self.v * o.d[0],
                self.d[1] * o.v + self.v * o.d[1],
                self.d[2] * o.v + self.v * o.d[2],
            ],
        }
    }
}
impl Div for D {
    type Output = D;
    fn div(self, o: D) -> D {
        let inv = 1.0 / o.v;
        let q = self.v * inv;
        D {
            v: q,
            d: [
                (self.d[0] - q * o.d[0]) * inv,
                (self.d[1] - q * o.d[1]) * inv,
                (self.d[2] - q * o.d[2]) * inv,
            ],
        }
    }
}
impl Mul<f64> for D {
    type Output = D;
    fn mul(self, k: f64) -> D {
        D {
            v: self.v * k,
            d: [self.d[0] * k, self.d[1] * k, self.d[2] * k],
        }
    }
}
impl Add<f64> for D {
    type Output = D;
    fn add(self, k: f64) -> D {
        D {
            v: self.v + k,
            ..self
        }
    }
}
impl Sub<f64> for D {
    type Output = D;
    fn sub(self, k: f64) -> D {
        D {
            v: self.v - k,
            ..self
        }
    }
}

/// Gate, drain and bulk charges with their derivatives (rows g, d, b;
/// columns d/dvgs, d/dvds, d/dvbs). The source charge is `-(qg+qd+qb)`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Charges {
    pub q: [f64; 3],
    pub c: [[f64; 3]; 3],
}

/// Model constants of the charge model.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChargePar {
    /// Total oxide capacitance (F).
    pub cox: f64,
    /// Built-in voltage, n-channel normalized.
    pub vbi: f64,
    pub phi: f64,
    pub k1: f64,
    /// Smoothed form: exact derivatives of the clamped body bias (zero in
    /// vbs under forward bias) and no charge step at the
    /// depletion/inversion boundary (see [`charges`]). Only a transient
    /// convergence fallback (`SimParams::smooth_charge`): LTspice keeps the
    /// step, and the trap ringing it sets off (`mos/charge_fwd_threshold`).
    pub exact: bool,
}

/// Charges in normal-mode coordinates (`vds >= 0`, n-channel polarity).
pub fn charges(p: &ChargePar, vgs: f64, vds: f64, vbs: f64) -> Charges {
    let g = D::var(vgs, 0);
    let ds = D::var(vds, 1);
    let bs = D::var(vbs, 2);
    let k1 = p.k1;
    let vfb = p.vbi - p.phi;
    let vgb = g - bs;
    let (qg, qd, qb);
    // inversion test uses the body bias clamped at 0 (with the derivative
    // of the clamped point). That makes the charge jump at the
    // depletion/inversion boundary under forward body bias (the depletion
    // charge follows vgb), which LTspice shares (oracle: its inversion
    // charge is linear in vbs > 0 with about 1/7 of the slope at 0, while
    // the depletion charge follows vgb). A charge step defeats Newton at
    // small time steps (CMOS outputs overshooting a rail put the source
    // junction of the off device in forward bias). When a run would abort
    // on that, the smoothed model (`exact`) differentiates the clamp
    // exactly and fades the step out over the first `BLEND` volts of
    // inversion (below).
    let bsc = if p.exact && vbs > 0.0 {
        D::c(0.0)
    } else {
        D {
            v: vbs.min(0.0),
            d: [0.0, 0.0, 1.0],
        }
    };
    let x = -bsc + p.phi;
    let sq = x.sqrt();
    let vth = sq * k1 + p.vbi;
    if vgb.v - vfb <= 0.0 {
        qg = (vgb - vfb) * p.cox;
        qb = -qg;
        qd = D::c(0.0);
    } else if vgs <= vth.v {
        let t1 = 0.5 * k1;
        let t2 = (vgb - vfb + t1 * t1).sqrt();
        qg = (t2 - t1) * (p.cox * k1);
        qb = -qg;
        qd = D::c(0.0);
    } else {
        let fb = D::c(k1) / sq * (D::c(0.5) - D::c(1.0) / (x * 1.6728 + 3.488));
        let a = fb + 1.0;
        let vgst = g - vth;
        let vdsat = vgst / a;
        if vds >= vdsat.v {
            qg = (g - p.vbi - vdsat * (1.0 / 3.0)) * p.cox;
            qb = -(qg - vgst * (2.0 / 3.0 * p.cox));
            qd = D::c(0.0);
        } else {
            let t1 = vdsat * 2.0 - ds;
            let t3 = ds * ds / (t1 * 3.0);
            qg = (g - p.vbi - (ds - t3) * 0.5) * p.cox;
            let t4 = a * (0.25 * p.cox);
            let t7 = ds * 2.0 - t1 - t3 * 3.0;
            let t8 = t3 - t1 - ds * 2.0;
            qd = t4 * t7;
            qb = -(qg + qd + t4 * t8);
        }
    }
    let (mut qg, mut qb) = (qg, qb);
    if p.exact && vbs > 0.0 && vgb.v - vfb > 0.0 && vgs > vth.v {
        // Fade-out of the charge step under forward bias: at vgs = vth
        // the inversion gate charge is cox*k1*sqrt(phi) and the depletion
        // one cox*k1*(sqrt((sqrt(phi) + k1/2)^2 - vbs) - k1/2). Their
        // difference is added to qg (and taken from qb, so no charge is
        // created) and decays quadratically to 0 over BLEND volts of vgst.
        // The charge is LTspice's for vbs <= 0 and beyond BLEND, but the
        // waveform is not: LTspice's trap rings on the step for the rest
        // of the run, so this is a fallback only.
        const BLEND: f64 = 0.1;
        let u = (g - vth) * (1.0 / BLEND);
        if u.v < 1.0 {
            let t1 = 0.5 * k1;
            let s0 = p.phi.sqrt() + t1;
            let depl = ((-bs + s0 * s0).sqrt() - t1) * (p.cox * k1);
            let delta = depl - p.cox * k1 * p.phi.sqrt();
            let w = (D::c(1.0) - u) * (D::c(1.0) - u);
            let corr = delta * w;
            qg = qg + corr;
            qb = qb - corr;
        }
    }
    Charges {
        q: [qg.v, qd.v, qb.v],
        c: [qg.d, qd.d, qb.d],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: ChargePar = ChargePar {
        cox: 1.0,
        vbi: 1.0 - 0.5 * 0.836_660_026_534_075_6,
        phi: 0.7,
        k1: 0.25,
        exact: false,
    };

    #[test]
    fn oracle_matrix_points() {
        // oracle (LTspice 26.1.1, level 1, Vto=1 Gamma=.5 Phi=.7 Tox=50n,
        // capacitances normalized to Cox): dQg/dVg, dQd/dVg, dQb/dVg
        let c = charges(&P, 3.0, 5.0, 0.0);
        assert!((c.c[0][0] - 0.692_856).abs() < 2e-6, "{c:?}");
        assert!((c.c[2][0] + 0.026_189).abs() < 2e-6);
        assert_eq!(c.c[1][0], 0.0);
        let c = charges(&P, 1.5, 0.5, 0.0);
        assert!((c.c[0][0] - 0.882_06).abs() < 1e-4, "{c:?}");
        assert!((c.c[1][0] + 0.308_01).abs() < 1e-4);
        // depletion: Cgg = 1/sqrt(1 + 4 (vgb - vfb)/K1^2)
        let c = charges(&P, 0.0, 1.0, 0.0);
        assert!((c.c[0][0] - 0.341_53).abs() < 1e-4, "{c:?}");
    }

    #[test]
    fn transient_charge_continuous_under_forward_bias() {
        // the depletion/inversion boundary: the charge must not jump when
        // vbs > 0 (it does with the clamped body bias of the AC model)
        let p = ChargePar { exact: true, ..P };
        for vbs in [0.02, 0.1, 0.3] {
            let vth = P.vbi + P.k1 * P.phi.sqrt();
            for vds in [1.0, 1e-3] {
                let lo = charges(&p, vth - 1e-9, vds, vbs);
                let hi = charges(&p, vth + 1e-9, vds, vbs);
                for k in 0..3 {
                    assert!((lo.q[k] - hi.q[k]).abs() < 1e-7, "{vbs} {k}: {lo:?} {hi:?}");
                }
            }
            // and the fade-out ends without a step: 0.1 V into inversion
            // the charges are LTspice's again
            let end = vth + 0.1;
            let a = charges(&p, end + 1e-9, 1.0, vbs);
            let b = charges(&P, end + 1e-9, 1.0, vbs);
            for k in 0..3 {
                assert!((a.q[k] - b.q[k]).abs() < 1e-9, "{vbs} {k}: {a:?} {b:?}");
            }
            // the clamped (small-signal) model does jump there
            let vth_c = P.vbi + P.k1 * P.phi.sqrt();
            let lo_c = charges(&P, vth_c - 1e-9, 1.0, vbs);
            let hi_c = charges(&P, vth_c + 1e-9, 1.0, vbs);
            assert!((hi_c.q[0] - lo_c.q[0]).abs() > 1e-3, "{vbs}");
        }
        // unchanged for vbs <= 0
        let a = charges(&p, 2.0, 0.3, -0.5);
        let b = charges(&P, 2.0, 0.3, -0.5);
        assert_eq!(a, b);
    }

    #[test]
    fn derivatives_match_finite_differences() {
        let h = 1e-7;
        for &(g, d, b) in &[
            (2.0, 0.3, -0.5),
            (2.0, 3.0, -0.5),
            (0.5, 1.0, -0.2),
            (-1.0, 1.0, 0.0),
            (1.2, 0.05, -2.0),
        ] {
            let c = charges(&P, g, d, b);
            for (j, dv) in [(0, [h, 0.0, 0.0]), (1, [0.0, h, 0.0]), (2, [0.0, 0.0, h])] {
                let p = charges(&P, g + dv[0], d + dv[1], b + dv[2]);
                let m = charges(&P, g - dv[0], d - dv[1], b - dv[2]);
                for i in 0..3 {
                    let fd = (p.q[i] - m.q[i]) / (2.0 * h);
                    assert!((fd - c.c[i][j]).abs() < 1e-6, "{i}{j} at {g},{d},{b}");
                }
            }
        }
    }

    #[test]
    fn transient_derivatives_match_under_forward_bias() {
        let p = ChargePar { exact: true, ..P };
        let vth = P.vbi + P.k1 * P.phi.sqrt();
        let h = 1e-7;
        for &(g, d, b) in &[
            (vth + 0.03, 0.5, 0.2),
            (vth + 0.07, 0.01, 0.4),
            (vth - 0.1, 1.0, 0.3),
            (vth + 0.5, 0.3, 0.1),
        ] {
            let c = charges(&p, g, d, b);
            for (j, dv) in [(0, [h, 0.0, 0.0]), (1, [0.0, h, 0.0]), (2, [0.0, 0.0, h])] {
                let hi = charges(&p, g + dv[0], d + dv[1], b + dv[2]);
                let lo = charges(&p, g - dv[0], d - dv[1], b - dv[2]);
                for i in 0..3 {
                    let fd = (hi.q[i] - lo.q[i]) / (2.0 * h);
                    assert!((fd - c.c[i][j]).abs() < 1e-6, "{i}{j} at {g},{d},{b}");
                }
            }
        }
    }

    #[test]
    fn charge_continuous_at_saturation() {
        let vth = P.vbi + 0.25 * 0.7f64.sqrt();
        let a = charges(&P, 2.0, 0.0, 0.0);
        let _ = a;
        let vgst = 2.0 - vth;
        let fb = 0.25 / 0.7f64.sqrt() * (0.5 - 1.0 / (3.488 + 1.6728 * 0.7));
        let vdsat = vgst / (1.0 + fb);
        let lo = charges(&P, 2.0, vdsat - 1e-9, 0.0);
        let hi = charges(&P, 2.0, vdsat + 1e-9, 0.0);
        for i in 0..3 {
            assert!((lo.q[i] - hi.q[i]).abs() < 1e-8);
        }
    }
}
