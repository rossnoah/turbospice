//! HiSIM_HV helper functions and constants: the macros of `hsmhveval.c` and
//! `hsmhvevalenv.h` (HiSIM_HV 1.2.1, Hiroshima University & STARC) as Rust
//! functions returning their output arguments.
#![allow(non_snake_case, non_upper_case_globals, dead_code, clippy::all)]

pub const C_EPS_M: f64 = 2.2204460492503131e-16;
pub const MAX_EXP: f64 = 5.834617425e14;
pub const MIN_EXP: f64 = 1.713908431e-15;
pub const EXP_THR: f64 = 34.0;
pub const C_SQRT_2: f64 = 1.414213562373095e+00;
pub const C_1o3: f64 = 3.333333333333333e-01;
pub const C_2o3: f64 = 6.666666666666667e-01;
pub const C_2p_1o3: f64 = 1.259921049894873e+00;
pub const C_Pi: f64 = 3.141592653589793;
pub const C_Pio2: f64 = 1.570796326794897;
pub const C_m2cm_p2: f64 = 1.0e4;
pub const C_m2um: f64 = 1.0e6;
pub const C_m2cm: f64 = 1.0e2;
pub const C_m2cm_p1o2: f64 = 1.0e1;
pub const C_cm2m: f64 = 1.0e-2;
pub const C_cm2m_p3: f64 = 1.0e-6;
pub const C_cm2m_p2: f64 = 1.0e-4;
pub const C_QE: f64 = 1.6021918e-19;
pub const C_KB: f64 = 1.3806226e-23;
pub const C_ESI: f64 = 1.034943e-10;
pub const C_EOX: f64 = 3.453133e-11;
pub const C_VAC: f64 = 8.8541878e-12;
pub const C_T300: f64 = 300e+00;
pub const C_b300: f64 = 3.868283e+01;
pub const C_Nin0: f64 = 1.04e+16;
pub const C_IDD_MIN: f64 = 1.0e-15;
pub const C_sub_delta: f64 = 0.1;
pub const C_sub_delta2: f64 = 1.0e-9;
pub const C_gidl_delta: f64 = 0.5;
pub const HiSIM_NORMAL_MODE: f64 = 1.0;
pub const HiSIM_REVERSE_MODE: f64 = -1.0;

#[inline]
pub fn Fn_Pow(x: f64, y: f64) -> f64 {
    x.powf(y)
}
#[inline]
pub fn Fn_Sqr(x: f64) -> f64 {
    x * x
}
#[inline]
pub fn Fn_Max(x: f64, y: f64) -> f64 {
    if x >= y { x } else { y }
}
#[inline]
pub fn Fn_Min(x: f64, y: f64) -> f64 {
    if x <= y { x } else { y }
}
#[inline]
pub fn Fn_Sgn(x: f64) -> f64 {
    if x >= 0.0 { 1.0 } else { -1.0 }
}

/// `Fn_ExpLim(y, x, dx)`.
pub fn Fn_ExpLim(x: f64) -> (f64, f64) {
    if x < -3.0 {
        (0.0, 0.0)
    } else if x < 0.0 {
        (
            1.0 + x * (1.0 + x * ((1.0 / 3.0) + x * (1.0 / 27.0))),
            1.0 + x * (2.0 * (1.0 / 3.0) + x * 3.0 * (1.0 / 27.0)),
        )
    } else {
        (
            1.0 + x * (1.0 + x * ((1.0 / 3.0) + x * (0.0402052934513951 + x * 0.148148111111111))),
            1.0 + x
                * (2.0 * (1.0 / 3.0)
                    + x * (3.0 * 0.0402052934513951 + x * 4.0 * 0.148148111111111)),
        )
    }
}

/// `Fn_SU(y, x, xmax, delta, dx)`: smooth ceiling.
pub fn Fn_SU(x: f64, xmax: f64, delta: f64) -> (f64, f64) {
    let t1 = xmax - x - delta;
    let t2 = (4.0 * xmax * delta).abs();
    let t2 = (t1 * t1 + t2).sqrt();
    (xmax - 0.5 * (t1 + t2), 0.5 * (1.0 + t1 / t2))
}

/// `Fn_SU2(y, x, xmax, delta, dy_dx, dy_dxmax)`.
pub fn Fn_SU2(x: f64, xmax: f64, delta: f64) -> (f64, f64, f64) {
    let t1 = xmax - x - delta;
    let t2 = (4.0 * xmax * delta).abs();
    let t2 = (t1 * t1 + t2).sqrt();
    (
        xmax - 0.5 * (t1 + t2),
        0.5 * (1.0 + t1 / t2),
        0.5 * (1.0 - (t1 + 2.0 * delta) / t2),
    )
}

/// `Fn_SL(y, x, xmin, delta, dx)`: smooth flooring.
pub fn Fn_SL(x: f64, xmin: f64, delta: f64) -> (f64, f64) {
    let t1 = x - xmin - delta;
    let t2 = (4.0 * xmin * delta).abs();
    let t2 = (t1 * t1 + t2).sqrt();
    (xmin + 0.5 * (t1 + t2), 0.5 * (1.0 + t1 / t2))
}

/// `Fn_SL2(y, x, xmin, delta, dy_dx, dy_dxmin)`.
pub fn Fn_SL2(x: f64, xmin: f64, delta: f64) -> (f64, f64, f64) {
    let t1 = x - xmin - delta;
    let t2 = (4.0 * xmin * delta).abs();
    let t2 = (t1 * t1 + t2).sqrt();
    (
        xmin + 0.5 * (t1 + t2),
        0.5 * (1.0 + t1 / t2),
        0.5 * (1.0 - (t1 - 2.0 * delta) / t2),
    )
}

/// `Fn_SZ(y, x, delta, dx)`: smooth flooring to zero.
pub fn Fn_SZ(x: f64, delta: f64) -> (f64, f64) {
    let t2 = (x * x + 4.0 * delta * delta).sqrt();
    let dx = 0.5 * (1.0 + x / t2);
    let y = 0.5 * (x + t2);
    if y < 0.0 { (0.0, 0.0) } else { (y, dx) }
}

/// `Fn_CP(y, x, xmax, pw, dx)`: ceiling power function.
pub fn Fn_CP(x: f64, xmax: f64, pw: f64) -> (f64, f64) {
    let pw = pw as i32;
    let x2 = x * x;
    let xmax2 = xmax * xmax;
    let mut xp = 1.0;
    let mut xmp = 1.0;
    for _ in 0..pw {
        xp *= x2;
        xmp *= xmax2;
    }
    let arg_cp = xp + xmp;
    let mut dnm = arg_cp;
    if pw == 1 || pw == 2 || pw == 4 || pw == 8 {
        let mm = match pw {
            1 => 1,
            2 => 2,
            4 => 3,
            _ => 4,
        };
        for _ in 0..mm {
            dnm = dnm.sqrt();
        }
    } else {
        dnm = dnm.powf(1.0 / (2.0 * pw as f64));
    }
    let dnm = 1.0 / dnm;
    (x * xmax * dnm, xmax * xmp * dnm / arg_cp)
}

/// `Fn_DclPoly4(y, x, dx)`.
pub fn Fn_DclPoly4(x: f64) -> (f64, f64) {
    let t2 = x * x;
    let t3 = t2 * x;
    let t4 = t2 * t2;
    let y = 1.0 / (1.0 + x + t2 + t3 + t4);
    (y, -(1.0 + 2.0 * x + 3.0 * t2 + 4.0 * t3) * y * y)
}

/// `Fn_DclPoly6(y, x, dx)`.
pub fn Fn_DclPoly6(x: f64) -> (f64, f64) {
    let t2 = x * x;
    let t3 = t2 * x;
    let t4 = t2 * t2;
    let t5 = t2 * t3;
    let t6 = t3 * t3;
    let y = 1.0 / (1.0 + x + t2 + t3 + t4 + t5 + t6);
    (
        y,
        -(1.0 + 2.0 * x + 3.0 * t2 + 4.0 * t3 + 5.0 * t4 + 6.0 * t5) * y * y,
    )
}

/// `Fn_SUPoly4(y, x, xmax, dx)`.
pub fn Fn_SUPoly4(x: f64, xmax: f64) -> (f64, f64) {
    let (y, dx) = Fn_DclPoly4(x / xmax);
    (xmax * (1.0 - y), -dx)
}

/// `Fn_SUPoly4m(y, x, xmax, dx, dxmax)`.
pub fn Fn_SUPoly4m(x: f64, xmax: f64) -> (f64, f64, f64) {
    let t1 = x / xmax;
    let (t0, dx) = Fn_DclPoly4(t1);
    (xmax * (1.0 - t0), -dx, 1.0 - t0 + t1 * dx)
}

/// `Fn_SUPoly6m(y, x, xmax, dx, dxmax)`.
pub fn Fn_SUPoly6m(x: f64, xmax: f64) -> (f64, f64, f64) {
    let t1 = x / xmax;
    let (t0, dx) = Fn_DclPoly6(t1);
    (xmax * (1.0 - t0), -dx, 1.0 - t0 + t1 * dx)
}

/// `Fn_SymAdd(y, x, add0, dx)`.
pub fn Fn_SymAdd(x: f64, add0: f64) -> (f64, f64) {
    let t1 = 2.0 * x / add0;
    let t2 = 1.0
        + t1 * ((1.0 / 2.0)
            + t1 * ((1.0 / 6.0)
                + t1 * ((1.0 / 24.0)
                    + t1 * ((1.0 / 120.0) + t1 * ((1.0 / 720.0) + t1 * (1.0 / 5040.0))))));
    let t3 = (1.0 / 2.0)
        + t1 * ((1.0 / 3.0)
            + t1 * ((1.0 / 8.0) + t1 * ((1.0 / 30.0) + t1 * ((1.0 / 144.0) + t1 * (1.0 / 840.0)))));
    (add0 / t2, -2.0 * t3 / (t2 * t2))
}

pub const C_rdtemp_min: f64 = 5.0e-3;
pub const C_rdtemp_dlt: f64 = 1.0e-2;
