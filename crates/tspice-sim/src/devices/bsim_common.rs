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

/// Minimal C `printf` formatting for the BSIM check messages (`%g`, `%d`,
/// `%s` take the next argument; other text is copied).
pub fn cfmt(fmt: &str, args: &[f64]) -> String {
    let mut out = String::new();
    let mut it = args.iter();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('g') => out.push_str(&fmt_g(*it.next().unwrap_or(&0.0))),
            Some('d') => out.push_str(&format!("{}", *it.next().unwrap_or(&0.0) as i64)),
            Some('%') => out.push('%'),
            Some(o) => {
                out.push('%');
                out.push(o);
            }
            None => out.push('%'),
        }
    }
    out
}

/// C `%g` (6 significant digits).
fn fmt_g(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return format!("{v}");
    }
    let exp = v.abs().log10().floor() as i32;
    let trim = |s: String| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    };
    if !(-4..6).contains(&exp) {
        let s = format!("{:.5e}", v);
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let e: i32 = e.parse().unwrap_or(0);
        format!(
            "{}e{}{:02}",
            trim(m.to_string()),
            if e < 0 { '-' } else { '+' },
            e.abs()
        )
    } else {
        let prec = (5 - exp).max(0) as usize;
        trim(format!("{:.*}", prec, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_percent_g() {
        assert_eq!(cfmt("Vsat = %g.", &[-5.27992e9]), "Vsat = -5.27992e+09.");
        assert_eq!(
            cfmt("%g %g %g", &[0.0001, 123456.0, 0.5]),
            "0.0001 123456 0.5"
        );
        assert_eq!(cfmt("%g", &[1.0e-5]), "1e-05");
        assert_eq!(
            cfmt("Pd = %g is less than W.", &[0.0]),
            "Pd = 0 is less than W."
        );
    }
}
