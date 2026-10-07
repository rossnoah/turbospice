//! C `printf`-compatible number formatting (`%g`, `%.Ne`, `%W.Pe`), as used in
//! LTspice `.raw` headers, ASCII raw bodies and `.log` measurement lines.
//!
//! Exponents always have at least two digits (`1e-05`, `2.5e+100`), matching the
//! UCRT that LTspice 26 links against.

/// `%.{prec}e`
pub fn exp(x: f64, prec: usize) -> String {
    if !x.is_finite() {
        return nonfinite(x);
    }
    let s = format!("{:.*e}", prec, x);
    // Rust gives `1.5e-7` / `1.5e7`; C gives `1.5e-07` / `1.5e+07`.
    let (mant, e) = s.split_once('e').expect("exp format has an 'e'");
    let ev: i32 = e.parse().expect("exponent");
    format!("{mant}e{}{:02}", if ev < 0 { '-' } else { '+' }, ev.abs())
}

/// `%{width}.{prec}e` (right-aligned).
pub fn exp_width(x: f64, width: usize, prec: usize) -> String {
    format!("{:>width$}", exp(x, prec), width = width)
}

/// `%.{digits}g`
pub fn g(x: f64, digits: usize) -> String {
    if !x.is_finite() {
        return nonfinite(x);
    }
    let p = digits.max(1);
    if x == 0.0 {
        return if x.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let e_form = format!("{:.*e}", p - 1, x);
    let (_, e) = e_form.split_once('e').expect("exp format");
    let xexp: i32 = e.parse().expect("exponent");
    if xexp < -4 || xexp >= p as i32 {
        // exponential, strip trailing zeros of the mantissa
        let s = exp(x, p - 1);
        let (mant, e) = s.split_once('e').expect("e");
        format!("{}e{}", strip_zeros(mant), e)
    } else {
        let decimals = (p as i32 - 1 - xexp).max(0) as usize;
        strip_zeros(&format!("{:.*}", decimals, x)).to_string()
    }
}

fn strip_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

fn nonfinite(x: f64) -> String {
    if x.is_nan() {
        "nan".into()
    } else if x > 0.0 {
        "inf".into()
    } else {
        "-inf".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g_matches_c() {
        assert_eq!(g(0.993347406387329, 12), "0.993347406387");
        assert_eq!(g(2.28394459674216e-05, 12), "2.28394459674e-05");
        assert_eq!(g(0.005, 12), "0.005");
        assert_eq!(g(0.0, 12), "0");
        assert_eq!(g(1000.0, 12), "1000");
        assert_eq!(g(1e6, 12), "1000000");
        assert_eq!(g(1371.0205078125, 3), "1.37e+03");
        assert_eq!(g(0.00250432121322211, 3), "0.0025");
        assert_eq!(g(0.993347406387329, 1), "1");
        assert_eq!(g(1e200, 12), "1e+200");
        assert_eq!(g(-32.141907635342, 12), "-32.1419076353");
        assert_eq!(g(1e-4, 6), "0.0001");
        assert_eq!(g(123456.0, 6), "123456");
        assert_eq!(g(1234567.0, 6), "1.23457e+06");
    }

    #[test]
    fn exp_matches_c() {
        assert_eq!(exp(0.0, 15), "0.000000000000000e+00");
        assert_eq!(exp(4.882812557061023e-11, 15), "4.882812557061023e-11");
        assert_eq!(exp(-1.0, 3), "-1.000e+00");
        assert_eq!(exp_width(0.0, 25, 16), "   0.0000000000000000e+00");
        assert_eq!(exp_width(2e-3, 25, 16), "   2.0000000000000000e-03");
    }
}
