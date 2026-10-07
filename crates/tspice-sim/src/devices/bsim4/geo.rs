//! BSIM4 multi-finger diffusion geometry (`b4geo.c`).
//!
//! Translated from the Berkeley BSIM4.6.1 reference source
//! (third_party/bsim/bsim4.6.1/b4geo.c, Copyright 2006 Regents of the
//! University of California; see third_party/bsim/README.md).
#![allow(non_snake_case, clippy::too_many_arguments)]

/// `BSIM4NumFingerDiff`: (nuIntD, nuEndD, nuIntS, nuEndS).
pub fn num_finger_diff(nf: f64, minSD: i64) -> (f64, f64, f64, f64) {
    let NF = nf as i64;
    if NF % 2 != 0 {
        let e = 1.0;
        let i = 2.0 * ((nf - 1.0) / 2.0).max(0.0);
        (i, e, i, e)
    } else if minSD == 1 {
        // minimize the number of sources
        (2.0 * (nf / 2.0 - 1.0).max(0.0), 2.0, nf, 0.0)
    } else {
        (nf, 0.0, 2.0 * (nf / 2.0 - 1.0).max(0.0), 2.0)
    }
}

/// `BSIM4PAeffGeo`: (Ps, Pd, As, Ad).
pub fn pa_eff_geo(
    nf: f64,
    geo: i64,
    minSD: i64,
    Weffcj: f64,
    DMCG: f64,
    DMCI: f64,
    DMDG: f64,
) -> (f64, f64, f64, f64) {
    let (mut nuIntD, mut nuEndD, mut nuIntS, mut nuEndS) = (0.0, 0.0, 0.0, 0.0);
    if geo < 9 {
        (nuIntD, nuEndD, nuIntS, nuEndS) = num_finger_diff(nf, minSD);
    }
    let T0 = DMCG + DMCI;
    let T1 = DMCG + DMCG;
    let T2 = DMDG + DMDG;
    let PSiso = T0 + T0 + Weffcj;
    let PDiso = PSiso;
    let PSsha = T1;
    let PDsha = T1;
    let PSmer = T2;
    let PDmer = T2;
    let ASiso = T0 * Weffcj;
    let ADiso = ASiso;
    let ASsha = DMCG * Weffcj;
    let ADsha = ASsha;
    let ASmer = DMDG * Weffcj;
    let ADmer = ASmer;
    match geo {
        0 => (
            nuEndS * PSiso + nuIntS * PSsha,
            nuEndD * PDiso + nuIntD * PDsha,
            nuEndS * ASiso + nuIntS * ASsha,
            nuEndD * ADiso + nuIntD * ADsha,
        ),
        1 => (
            nuEndS * PSiso + nuIntS * PSsha,
            (nuEndD + nuIntD) * PDsha,
            nuEndS * ASiso + nuIntS * ASsha,
            (nuEndD + nuIntD) * ADsha,
        ),
        2 => (
            (nuEndS + nuIntS) * PSsha,
            nuEndD * PDiso + nuIntD * PDsha,
            (nuEndS + nuIntS) * ASsha,
            nuEndD * ADiso + nuIntD * ADsha,
        ),
        3 => (
            (nuEndS + nuIntS) * PSsha,
            (nuEndD + nuIntD) * PDsha,
            (nuEndS + nuIntS) * ASsha,
            (nuEndD + nuIntD) * ADsha,
        ),
        4 => (
            nuEndS * PSiso + nuIntS * PSsha,
            nuEndD * PDmer + nuIntD * PDsha,
            nuEndS * ASiso + nuIntS * ASsha,
            nuEndD * ADmer + nuIntD * ADsha,
        ),
        5 => (
            (nuEndS + nuIntS) * PSsha,
            nuEndD * PDmer + nuIntD * PDsha,
            (nuEndS + nuIntS) * ASsha,
            nuEndD * ADmer + nuIntD * ADsha,
        ),
        6 => (
            nuEndS * PSmer + nuIntS * PSsha,
            nuEndD * PDiso + nuIntD * PDsha,
            nuEndS * ASmer + nuIntS * ASsha,
            nuEndD * ADiso + nuIntD * ADsha,
        ),
        7 => (
            nuEndS * PSmer + nuIntS * PSsha,
            (nuEndD + nuIntD) * PDsha,
            nuEndS * ASmer + nuIntS * ASsha,
            (nuEndD + nuIntD) * ADsha,
        ),
        8 => (
            nuEndS * PSmer + nuIntS * PSsha,
            nuEndD * PDmer + nuIntD * PDsha,
            nuEndS * ASmer + nuIntS * ASsha,
            nuEndD * ADmer + nuIntD * ADsha,
        ),
        // geo = 9 and 10 happen only when nf is even
        9 => (
            PSiso + (nf - 1.0) * PSsha,
            nf * PDsha,
            ASiso + (nf - 1.0) * ASsha,
            nf * ADsha,
        ),
        10 => (
            nf * PSsha,
            PDiso + (nf - 1.0) * PDsha,
            nf * ASsha,
            ADiso + (nf - 1.0) * ADsha,
        ),
        // "Specified GEO not matched": outputs untouched (zero here)
        _ => (0.0, 0.0, 0.0, 0.0),
    }
}

/// `BSIM4RdseffGeo`: total source (`Type == 1`) or drain resistance.
pub fn rds_eff_geo(
    nf: f64,
    geo: i64,
    rgeo: i64,
    minSD: i64,
    Weffcj: f64,
    Rsh: f64,
    DMCG: f64,
    DMCI: f64,
    DMDG: f64,
    Type: i64,
) -> f64 {
    let mut Rint = 0.0;
    let mut Rend = 0.0;
    let (mut nuEndD, mut nuEndS) = (0.0, 0.0);
    if geo < 9 {
        let (nuIntD, eD, nuIntS, eS) = num_finger_diff(nf, minSD);
        (nuEndD, nuEndS) = (eD, eS);
        // internal S/D resistance: shared S or D, all wide contacts
        let nuInt = if Type == 1 { nuIntS } else { nuIntD };
        Rint = if nuInt == 0.0 {
            0.0
        } else {
            Rsh * DMCG / (Weffcj * nuInt)
        };
    }
    let iso = |nuEnd: f64, t: i64| rds_end_iso(Weffcj, Rsh, DMCG, DMCI, DMDG, nuEnd, rgeo, t);
    let sha = |nuEnd: f64, t: i64| rds_end_sha(Weffcj, Rsh, DMCG, DMCI, DMDG, nuEnd, rgeo, t);
    let src = Type == 1;
    match geo {
        0 => Rend = if src { iso(nuEndS, 1) } else { iso(nuEndD, 0) },
        1 => Rend = if src { iso(nuEndS, 1) } else { sha(nuEndD, 0) },
        2 => Rend = if src { sha(nuEndS, 1) } else { iso(nuEndD, 0) },
        3 => Rend = if src { sha(nuEndS, 1) } else { sha(nuEndD, 0) },
        4 => {
            Rend = if src {
                iso(nuEndS, 1)
            } else {
                Rsh * DMDG / Weffcj
            }
        }
        5 => {
            Rend = if src {
                sha(nuEndS, 1)
            } else {
                Rsh * DMDG / (Weffcj * nuEndD)
            }
        }
        6 => {
            Rend = if src {
                Rsh * DMDG / Weffcj
            } else {
                iso(nuEndD, 0)
            }
        }
        7 => {
            Rend = if src {
                Rsh * DMDG / (Weffcj * nuEndS)
            } else {
                sha(nuEndD, 0)
            }
        }
        8 => Rend = Rsh * DMDG / Weffcj,
        // all wide contacts assumed for geo = 9 and 10
        9 => {
            if src {
                Rend = 0.5 * Rsh * DMCG / Weffcj;
                Rint = if nf == 2.0 {
                    0.0
                } else {
                    Rsh * DMCG / (Weffcj * (nf - 2.0))
                };
            } else {
                Rend = 0.0;
                Rint = Rsh * DMCG / (Weffcj * nf);
            }
        }
        10 => {
            if src {
                Rend = 0.0;
                Rint = Rsh * DMCG / (Weffcj * nf);
            } else {
                Rend = 0.5 * Rsh * DMCG / Weffcj;
                Rint = if nf == 2.0 {
                    0.0
                } else {
                    Rsh * DMCG / (Weffcj * (nf - 2.0))
                };
            }
        }
        _ => {}
    }
    if Rint <= 0.0 {
        Rend
    } else if Rend <= 0.0 {
        Rint
    } else {
        Rint * Rend / (Rint + Rend)
    }
}

/// `BSIM4RdsEndIso`.
pub fn rds_end_iso(
    Weffcj: f64,
    Rsh: f64,
    DMCG: f64,
    DMCI: f64,
    _DMDG: f64,
    nuEnd: f64,
    rgeo: i64,
    Type: i64,
) -> f64 {
    let narrow = if Type == 1 {
        matches!(rgeo, 1 | 2 | 5)
    } else {
        matches!(rgeo, 1 | 3 | 7)
    };
    let wide = if Type == 1 {
        matches!(rgeo, 3 | 4 | 6)
    } else {
        matches!(rgeo, 2 | 4 | 8)
    };
    if nuEnd == 0.0 || !(narrow || wide) {
        0.0
    } else if narrow {
        Rsh * DMCG / (Weffcj * nuEnd)
    } else {
        Rsh * Weffcj / (3.0 * nuEnd * (DMCG + DMCI))
    }
}

/// `BSIM4RdsEndSha`.
pub fn rds_end_sha(
    Weffcj: f64,
    Rsh: f64,
    DMCG: f64,
    _DMCI: f64,
    _DMDG: f64,
    nuEnd: f64,
    rgeo: i64,
    Type: i64,
) -> f64 {
    let narrow = if Type == 1 {
        matches!(rgeo, 1 | 2 | 5)
    } else {
        matches!(rgeo, 1 | 3 | 7)
    };
    let wide = if Type == 1 {
        matches!(rgeo, 3 | 4 | 6)
    } else {
        matches!(rgeo, 2 | 4 | 8)
    };
    if nuEnd == 0.0 || !(narrow || wide) {
        0.0
    } else if narrow {
        Rsh * DMCG / (Weffcj * nuEnd)
    } else {
        Rsh * Weffcj / (6.0 * nuEnd * DMCG)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finger_split() {
        // odd: one end diffusion each, shared interior
        assert_eq!(num_finger_diff(3.0, 0), (2.0, 1.0, 2.0, 1.0));
        // even, minimize drains (minSD = 0): drain interior, two source ends
        assert_eq!(num_finger_diff(4.0, 0), (4.0, 0.0, 2.0, 2.0));
        assert_eq!(num_finger_diff(4.0, 1), (2.0, 2.0, 4.0, 0.0));
        // geo 0, single finger: isolated source and drain
        let (ps, pd, as_, ad) = pa_eff_geo(1.0, 0, 0, 1e-6, 1e-7, 0.0, 0.0);
        assert!((ps - 1.2e-6).abs() < 1e-18 && (pd - ps).abs() < 1e-18);
        assert!((as_ - 1e-13).abs() < 1e-25 && (ad - as_).abs() < 1e-25);
    }
}
