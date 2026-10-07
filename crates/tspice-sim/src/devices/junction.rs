//! Shared semiconductor helpers: physical constants, Newton limiting
//! (pnjlim/fetlim/limvds, Nagel 1975 / SPICE3), depletion charge and the
//! standard SPICE temperature scaling of junction parameters.

/// Boltzmann constant (J/K), CODATA 2006.
pub const BOLTZ: f64 = 1.380_650_4e-23;
/// Elementary charge (C), CODATA 2006.
pub const CHARGE: f64 = 1.602_176_487e-19;
pub const KOQ: f64 = BOLTZ / CHARGE;
pub const CTOK: f64 = 273.15;
pub const REFTEMP: f64 = 300.15;
pub const EPS_OX: f64 = 3.9 * 8.854_214_871e-12;
pub const EPS_SI: f64 = 11.7 * 8.854_214_871e-12;

#[inline]
pub fn vt(t_kelvin: f64) -> f64 {
    KOQ * t_kelvin
}

/// Critical voltage of a junction with saturation current `is` and thermal voltage `vte`.
#[inline]
pub fn vcrit(vte: f64, is: f64) -> f64 {
    let is = if is > 0.0 { is } else { 1e-14 };
    vte * (vte / (std::f64::consts::SQRT_2 * is)).ln()
}

/// PN junction voltage limiting. Returns (limited voltage, was_limited).
pub fn pnjlim(vnew: f64, vold: f64, vte: f64, vcrit: f64) -> (f64, bool) {
    if vnew > vcrit && (vnew - vold).abs() > 2.0 * vte {
        if vold > 0.0 {
            let arg = 1.0 + (vnew - vold) / vte;
            if arg > 0.0 {
                (vold + vte * arg.ln(), true)
            } else {
                (vcrit, true)
            }
        } else {
            (vte * (vnew / vte).ln(), true)
        }
    } else if vnew < 0.0 && vold < 0.0 && vnew < 3.0 * vold && vnew < -10.0 * vte {
        // keep big reverse jumps bounded (helps breakdown convergence)
        let lim = 3.0 * vold.min(-10.0 * vte);
        if vnew < lim {
            (lim, true)
        } else {
            (vnew, false)
        }
    } else {
        (vnew, false)
    }
}

/// FET gate voltage limiting.
pub fn fetlim(vnew: f64, vold: f64, vto: f64) -> f64 {
    let vtsthi = (2.0 * (vold - vto)).abs() + 2.0;
    let vtstlo = vtsthi / 2.0 + 2.0;
    let vtox = vto + 3.5;
    let delv = vnew - vold;
    let mut v = vnew;
    if vold >= vto {
        if vold >= vtox {
            if delv <= 0.0 {
                if vnew >= vtox {
                    if -delv > vtstlo {
                        v = vold - vtstlo;
                    }
                } else {
                    v = vnew.max(vto + 2.0);
                }
            } else if delv >= vtsthi {
                v = vold + vtsthi;
            }
        } else if delv <= 0.0 {
            v = vnew.max(vto - 0.5);
        } else {
            v = vnew.min(vto + 4.0);
        }
    } else if delv <= 0.0 {
        if -delv > vtsthi {
            v = vold - vtsthi;
        }
    } else {
        let vtemp = vto + 0.5;
        if vnew <= vtemp {
            if delv > vtstlo {
                v = vold + vtstlo;
            }
        } else {
            v = vtemp;
        }
    }
    v
}

/// Drain-source voltage limiting.
pub fn limvds(vnew: f64, vold: f64) -> f64 {
    if vold >= 3.5 {
        if vnew > vold {
            vnew.min(3.0 * vold + 2.0)
        } else if vnew < 3.5 {
            vnew.max(2.0)
        } else {
            vnew
        }
    } else if vnew > vold {
        vnew.min(4.0)
    } else {
        vnew.max(-0.5)
    }
}

/// Depletion charge and capacitance of a junction (SPICE forward-bias
/// linearization above `fc*vj`).
pub fn depletion(v: f64, cj0: f64, vj: f64, m: f64, fc: f64) -> (f64, f64) {
    if cj0 == 0.0 {
        return (0.0, 0.0);
    }
    let fcv = fc * vj;
    if v < fcv {
        let arg = 1.0 - v / vj;
        if (m - 1.0).abs() < 1e-9 {
            let sarg = 1.0 / arg;
            (-cj0 * vj * arg.ln(), cj0 * sarg)
        } else {
            // m = 0.5 (abrupt junction, the usual default) without exp/log
            let sarg = if m == 0.5 {
                1.0 / arg.sqrt()
            } else {
                (-m * arg.ln()).exp()
            };
            (cj0 * vj * (1.0 - arg * sarg) / (1.0 - m), cj0 * sarg)
        }
    } else {
        let f1 = if (m - 1.0).abs() < 1e-9 {
            -vj * (1.0 - fc).ln()
        } else {
            vj * (1.0 - (1.0 - fc).powf(1.0 - m)) / (1.0 - m)
        };
        let f2 = (1.0 - fc).powf(1.0 + m);
        let f3 = 1.0 - fc * (1.0 + m);
        let q = cj0 * (f1 + (f3 * (v - fcv) + (m / (2.0 * vj)) * (v * v - fcv * fcv)) / f2);
        let c = cj0 * (f3 + m * v / vj) / f2;
        (q, c)
    }
}

/// [`depletion`] in dual-number arithmetic (charge with its derivatives).
pub fn depletion_d<const N: usize>(
    v: super::ad::Dual<N>,
    cj0: f64,
    vj: f64,
    m: f64,
    fc: f64,
) -> super::ad::Dual<N> {
    let (q, c) = depletion(v.v, cj0, vj, m, fc);
    let mut d = v.d;
    for x in d.iter_mut() {
        *x *= c;
    }
    super::ad::Dual { v: q, d }
}

/// Silicon bandgap at temperature `t` (K).
#[inline]
pub fn egfet(t: f64) -> f64 {
    1.16 - (7.02e-4 * t * t) / (t + 1108.0)
}

/// Temperature scaling of junction potential and zero-bias capacitance
/// (SPICE3 style). Returns (vj(T), cj0(T)).
pub fn junction_temp(vj: f64, cj0: f64, m: f64, tnom: f64, temp: f64) -> (f64, f64) {
    junction_temp_n(vj, cj0, (m, m), tnom, temp, 1.0)
}

/// [`junction_temp`] with the thermal voltage at the device temperature
/// (not at Tnom) scaled by an emission
/// coefficient `n` (LTspice's JFET scales its gate potential this way) and
/// separate grading coefficients `m = (m_tnom, m_temp)` for the
/// normalization at Tnom and the scaling to the device temperature.
pub fn junction_temp_n(
    vj: f64,
    cj0: f64,
    m: (f64, f64),
    tnom: f64,
    temp: f64,
    n: f64,
) -> (f64, f64) {
    let (m_old, m) = m;
    if (temp - tnom).abs() < 1e-12 {
        return (vj, cj0);
    }
    let vtnom = vt(tnom);
    let fact1 = tnom / REFTEMP;
    let egfet1 = egfet(tnom);
    let arg1 = -egfet1 / (2.0 * BOLTZ * tnom) + 1.115_087_7 / (BOLTZ * 2.0 * REFTEMP);
    let pbfact1 = -2.0 * vtnom * (1.5 * fact1.ln() + CHARGE * arg1);
    let pbo = (vj - pbfact1) / fact1;
    let gmaold = (vj - pbo) / pbo;
    let cjunc = cj0 / (1.0 + m_old * (4e-4 * (tnom - REFTEMP) - gmaold));

    let vtt = n * vt(temp);
    let fact2 = temp / REFTEMP;
    let egf = egfet(temp);
    let arg = -egf / (2.0 * BOLTZ * temp) + 1.115_087_7 / (BOLTZ * 2.0 * REFTEMP);
    let pbfact = -2.0 * vtt * (1.5 * fact2.ln() + CHARGE * arg);
    let vjt = fact2 * pbo + pbfact;
    let gmanew = (vjt - pbo) / pbo;
    let cjt = cjunc * (1.0 + m * (4e-4 * (temp - REFTEMP) - gmanew));
    (vjt, cjt)
}

/// Saturation current scaling: `is * exp((T/Tnom - 1) * eg / (n vt) + xti/n * ln(T/Tnom))`.
pub fn is_temp(is: f64, eg: f64, xti: f64, n: f64, tnom: f64, temp: f64) -> f64 {
    if (temp - tnom).abs() < 1e-12 {
        return is;
    }
    let ratio = temp / tnom;
    let eg = eg.max(0.1);
    is * ((ratio - 1.0) * eg / (n * vt(temp)) + xti / n * ratio.ln()).exp()
}

/// Ideal exponential junction with gmin: returns (current, conductance).
#[inline]
pub fn exp_junction(v: f64, is: f64, vte: f64, gmin: f64) -> (f64, f64) {
    let arg = (v / vte).min(700.0);
    let e = arg.exp();
    (is * (e - 1.0) + gmin * v, is * e / vte + gmin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depletion_continuous_at_fc() {
        let (cj0, vj, m, fc) = (1e-12, 0.7, 0.4, 0.5);
        let v = fc * vj;
        let (q1, c1) = depletion(v - 1e-9, cj0, vj, m, fc);
        let (q2, c2) = depletion(v + 1e-9, cj0, vj, m, fc);
        assert!((q1 - q2).abs() < 1e-20);
        assert!((c1 - c2).abs() / c1 < 1e-6);
        // capacitance is dq/dv
        let h = 1e-6;
        for v in [-2.0, 0.0, 0.2, 0.6, 1.0] {
            let (qa, _) = depletion(v - h, cj0, vj, m, fc);
            let (qb, _) = depletion(v + h, cj0, vj, m, fc);
            let (_, c) = depletion(v, cj0, vj, m, fc);
            assert!(((qb - qa) / (2.0 * h) - c).abs() / c < 1e-6, "v={v}");
        }
    }

    #[test]
    fn junction_temp_identity_at_tnom() {
        let (vj, cj) = junction_temp(0.7, 1e-12, 0.5, 300.15, 300.15);
        assert_eq!((vj, cj), (0.7, 1e-12));
        let (vj2, _) = junction_temp(0.7, 1e-12, 0.5, 300.15, 400.0);
        assert!(vj2 < 0.7);
    }
}
