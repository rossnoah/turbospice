//! Helpers shared by the BSIM3/BSIM4 translations: the C math library and
//! SPICE macros under their C names, so the translated equations read like
//! the Berkeley reference sources (third_party/bsim/).
#![allow(non_snake_case, non_upper_case_globals, dead_code)]

#[inline]
pub fn exp(x: f64) -> f64 {
    x.exp()
}
#[inline]
pub fn log(x: f64) -> f64 {
    x.ln()
}
#[inline]
pub fn log10(x: f64) -> f64 {
    x.log10()
}
#[inline]
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}
#[inline]
pub fn pow(a: f64, b: f64) -> f64 {
    a.powf(b)
}
#[inline]
pub fn fabs(x: f64) -> f64 {
    x.abs()
}
#[inline]
pub fn tanh(x: f64) -> f64 {
    x.tanh()
}
#[inline]
pub fn atan(x: f64) -> f64 {
    x.atan()
}
/// C `MAX` macro: `((a) > (b) ? (a) : (b))`.
#[inline]
pub fn MAX(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}
/// C `MIN` macro: `((a) < (b) ? (a) : (b))`.
#[inline]
pub fn MIN(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}

pub const NMOS: f64 = 1.0;
pub const PMOS: f64 = -1.0;

/// SPICE3 `CONSTCtoK`.
pub const CONSTCtoK: f64 = 273.15;
/// SPICE3 `CONSTroot2`.
pub const CONSTroot2: f64 = std::f64::consts::SQRT_2;
/// SPICE3 `CONSTvt0` = k*(27 C)/q (with the SPICE3 constants).
pub const CONSTvt0: f64 = 1.3806226e-23 * (27.0 + CONSTCtoK) / 1.6021918e-19;
/// SPICE3 `CONSTboltz`.
pub const CONSTboltz: f64 = 1.3806226e-23;
/// SPICE3 `CHARGE`.
pub const CHARGE: f64 = 1.6021918e-19;

/// C truthiness of a translated flag (`int` fields are f64 here).
pub trait Truth {
    fn truth(self) -> bool;
}
impl Truth for f64 {
    #[inline]
    fn truth(self) -> bool {
        self != 0.0
    }
}
impl Truth for bool {
    #[inline]
    fn truth(self) -> bool {
        self
    }
}

/// C truthiness of a flag value.
#[inline]
pub fn truth<T: Truth>(x: T) -> bool {
    x.truth()
}
