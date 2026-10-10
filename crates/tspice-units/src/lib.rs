//! Numbers with engineering multipliers (LTspice dialect): parsing and formatting.
//!
//! Behaviour follows `re/docs/spec/lexical.md` §6, with the uncertain cases
//! settled by oracle runs (see `re/docs/spec/answers.md`):
//!
//! * multipliers `T G Meg K mil m u µ μ n p f`, case-insensitive; `M` is milli;
//!   longest match first (`meg`, `mil` before `m`); there is no `a` (atto) or `x`;
//! * an exponent may precede a multiplier: `1e3k` = 1e6;
//! * a multiplier may act as the decimal point: `3k4` = 3.4k, `1mil5` = 1.5 mil.
//!   The digits after the multiplier are added as a fraction to the mantissa,
//!   so `1.2k3` = (1.2 + 0.3) k = 1500 (oracle-observed);
//! * after the plain form, a trailing "tail" of identifier characters is ignored
//!   (`10V`, `1kohm`, `10uF`, `10Ω`, `10_`); after the embedded-decimal form, a
//!   tail is an error (`1k5V`, `1k5k`, `6K34e3` are rejected by LTspice);
//! * `+`, `-` and U+2212 MINUS SIGN are accepted as signs.

use std::fmt::Write as _;

/// Errors from [`parse_number`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UnitsError {
    #[error("empty number")]
    Empty,
    #[error("not a number: `{0}`")]
    NotANumber(String),
    #[error("unexpected text `{tail}` after number `{number}`")]
    TrailingText { number: String, tail: String },
}

/// Parse options.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParseOptions {
    /// `.options reject_number_tails`: any tail after the number is an error.
    pub reject_tails: bool,
}

/// Result of scanning a number prefix of a string.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scanned {
    pub value: f64,
    /// Bytes consumed, including any ignored tail.
    pub len: usize,
    /// Byte length of the numeric part (without the ignored tail).
    pub number_len: usize,
    /// True when the embedded-multiplier form (`3k4`) was used.
    pub embedded: bool,
}

/// Engineering multipliers; order matters for longest match.
const MULTIPLIERS: &[(&str, f64)] = &[
    ("meg", 1e6),
    ("mil", 25.4e-6),
    ("t", 1e12),
    ("g", 1e9),
    ("k", 1e3),
    ("m", 1e-3),
    ("u", 1e-6),
    ("µ", 1e-6), // U+00B5 MICRO SIGN
    ("μ", 1e-6), // U+03BC GREEK SMALL LETTER MU
    ("n", 1e-9),
    ("p", 1e-12),
    ("f", 1e-15),
];

/// True for characters that can continue an identifier / number tail. The
/// Unicode operators `−` `≥` `≤` `≠` end a number (oracle: `V=2≠3` is 1).
pub fn is_tail_char(c: char) -> bool {
    c.is_alphanumeric()
        || c == '_'
        || (!c.is_ascii() && !c.is_whitespace() && !matches!(c, '\u{2212}' | '≥' | '≤' | '≠'))
}

/// Multiply by an engineering multiplier with correct decimal rounding
/// (`10µ` must be exactly the double nearest to 1e-5, not 10 * 1e-6).
fn scale(v: f64, mult: f64) -> f64 {
    if mult == 25.4e-6 || v == 0.0 || !v.is_finite() {
        return v * mult;
    }
    let e = mult.log10().round() as i32;
    format!("{v:e}")
        .split_once('e')
        .and_then(|(m, x)| format!("{m}e{}", x.parse::<i32>().ok()? + e).parse().ok())
        .unwrap_or(v * mult)
}

fn match_multiplier(s: &str) -> Option<(f64, usize)> {
    for (name, mult) in MULTIPLIERS {
        let n = name.chars().count();
        let mut it = s.chars();
        let mut ok = true;
        let mut len = 0;
        for expect in name.chars() {
            match it.next() {
                Some(c) if c.to_lowercase().eq(std::iter::once(expect)) || c == expect => {
                    len += c.len_utf8()
                }
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if ok && n > 0 {
            return Some((*mult, len));
        }
    }
    None
}

/// Scan a number at the start of `s`. Returns `None` if `s` does not start
/// with a number. Leading whitespace is not skipped.
///
/// If `allow_sign` is false, a leading sign is not consumed (useful inside
/// expressions where `-` is an operator).
pub fn scan_number(s: &str, allow_sign: bool) -> Option<Result<Scanned, UnitsError>> {
    let b = s.as_bytes();
    let mut i = 0usize;
    let mut neg = false;
    if allow_sign {
        if s.starts_with('\u{2212}') {
            neg = true;
            i += '\u{2212}'.len_utf8();
        } else if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            neg = b[i] == b'-';
            i += 1;
        }
    }
    let mant_start = i;
    let mut saw_digit = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        saw_digit = true;
    }
    if i < b.len() && b[i] == b'.' {
        let save = i;
        i += 1;
        let mut frac = false;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            frac = true;
        }
        if !saw_digit && !frac {
            i = save;
        }
        saw_digit |= frac;
    }
    if !saw_digit {
        return None;
    }
    let mant_end = i;
    // exponent
    let mut exp_end = mant_end;
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let ds = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > ds {
            exp_end = j;
            i = j;
        }
    }
    let base: f64 = match s[mant_start..exp_end].parse::<f64>() {
        Ok(v) => v,
        Err(_) => return Some(Err(UnitsError::NotANumber(s[..exp_end].to_string()))),
    };
    let mut value = base;
    let mut embedded = false;
    let mut number_len = i;
    if let Some((mult, mlen)) = match_multiplier(&s[i..]) {
        i += mlen;
        // embedded decimal digits ("3k4")
        let ds = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i > ds {
            embedded = true;
            let frac: f64 = format!("0.{}", &s[ds..i]).parse().unwrap_or(0.0);
            value = scale(base + frac, mult);
            number_len = i;
            // A tail after the embedded form is an error in LTspice.
            if let Some(c) = s[i..].chars().next()
                && (is_tail_char(c) || c == '.')
            {
                let tail_end = tail_end(s, i);
                return Some(Err(UnitsError::TrailingText {
                    number: s[..i].to_string(),
                    tail: s[i..tail_end.max(i + c.len_utf8())].to_string(),
                }));
            }
        } else {
            value = scale(base, mult);
            number_len = i;
        }
    }
    let len = if embedded { i } else { tail_end(s, i) };
    if neg {
        value = -value;
    }
    Some(Ok(Scanned {
        value,
        len,
        number_len,
        embedded,
    }))
}

fn tail_end(s: &str, from: usize) -> usize {
    let mut end = from;
    for (off, c) in s[from..].char_indices() {
        if is_tail_char(c) {
            end = from + off + c.len_utf8();
        } else {
            break;
        }
    }
    end
}

/// Parse a complete token as an LTspice number (`1k`, `10uF`, `3k4`, `1e-3`, `.5`).
pub fn parse_number(s: &str) -> Result<f64, UnitsError> {
    parse_number_with(s, ParseOptions::default())
}

/// [`parse_number`] with options.
pub fn parse_number_with(s: &str, opts: ParseOptions) -> Result<f64, UnitsError> {
    let t = s.trim();
    if t.is_empty() {
        return Err(UnitsError::Empty);
    }
    match scan_number(t, true) {
        None => Err(UnitsError::NotANumber(t.to_string())),
        Some(Err(e)) => Err(e),
        Some(Ok(sc)) => {
            if sc.len != t.len() || (opts.reject_tails && sc.number_len != t.len()) {
                let from = if opts.reject_tails {
                    sc.number_len
                } else {
                    sc.len
                };
                return Err(UnitsError::TrailingText {
                    number: t[..sc.number_len].to_string(),
                    tail: t[from..].to_string(),
                });
            }
            Ok(sc.value)
        }
    }
}

/// True if `s` parses as a number.
pub fn is_number(s: &str) -> bool {
    parse_number(s).is_ok()
}

/// Format like C's `printf("%.*g", precision, v)`.
pub fn format_g(v: f64, precision: usize) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let p = precision.max(1);
    if v == 0.0 {
        return if v.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    // Determine the exponent after rounding to p significant digits.
    let e_repr = format!("{:.*e}", p - 1, v);
    let (mant, exp) = e_repr.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    if exp < -4 || exp >= p as i32 {
        let mant = trim_zeros(mant);
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{mant}e{sign}{:02}", exp.abs())
    } else {
        let decimals = (p as i32 - 1 - exp).max(0) as usize;
        trim_zeros(&format!("{:.*}", decimals, v)).to_string()
    }
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        let t = s.trim_end_matches('0');
        t.trim_end_matches('.')
    } else {
        s
    }
}

/// Number -> string conversion used for string parameters (`"" + 1/3`).
/// LTspice prints 16 significant digits, `%g` style (oracle: `"z"+1/3` ->
/// `z0.3333333333333333`, `"w"+1e-9` -> `w1e-09`).
pub fn to_param_string(v: f64) -> String {
    format_g(v, 16)
}

/// Options for [`format_eng`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngFormat {
    /// Significant digits (trailing zeros are removed).
    pub digits: usize,
    /// Use `u` instead of `µ` for micro.
    pub ascii_micro: bool,
    /// Use `K` instead of `k` (LTspice `CAPITAL_KILO`).
    pub capital_kilo: bool,
}

impl Default for EngFormat {
    fn default() -> Self {
        Self {
            digits: 6,
            ascii_micro: false,
            capital_kilo: false,
        }
    }
}

/// Format a value with an LTspice engineering suffix: `1k`, `2.2Meg`, `10µ`,
/// `4.7n`, `1.5`. Values outside the f..T range fall back to `%g`.
pub fn format_eng(v: f64, fmt: EngFormat) -> String {
    if !v.is_finite() {
        return format_g(v, fmt.digits);
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    let micro = if fmt.ascii_micro { "u" } else { "µ" };
    let kilo = if fmt.capital_kilo { "K" } else { "k" };
    let table: [(f64, &str); 9] = [
        (1e12, "T"),
        (1e9, "G"),
        (1e6, "Meg"),
        (1e3, kilo),
        (1.0, ""),
        (1e-3, "m"),
        (1e-6, micro),
        (1e-9, "n"),
        (1e-12, "p"),
    ];
    let mut chosen = None;
    for (scale, suf) in table {
        // Round first so that 999.9999999 prints as 1k, not 1000.
        let m = a / scale;
        let rounded: f64 = format_g(m, fmt.digits).parse().unwrap_or(m);
        if (1.0..1000.0).contains(&rounded) {
            chosen = Some((scale, suf));
            break;
        }
    }
    if chosen.is_none() && (1e-18..1e-12).contains(&a) {
        chosen = Some((1e-15, "f"));
    }
    match chosen {
        Some((scale, suf)) => {
            let mut s = format_g(v / scale, fmt.digits);
            let _ = write!(s, "{suf}");
            s
        }
        None => format_g(v, fmt.digits),
    }
}

/// Parse a free-form list of numbers, as used by `.step ... file=`, `.ac file=`
/// and PWL `file=`: whitespace and/or comma separated, `*`/`;` comments, `+`
/// continuation markers ignored, engineering suffixes allowed.
pub fn parse_number_list(text: &str) -> Result<Vec<f64>, UnitsError> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        if line.starts_with('*') {
            continue;
        }
        let line = match line.find(';') {
            Some(i) => &line[..i],
            None => line,
        };
        let line = line.strip_prefix('+').unwrap_or(line);
        for tok in line.split(|c: char| c.is_whitespace() || c == ',') {
            if tok.is_empty() {
                continue;
            }
            out.push(parse_number(tok)?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> f64 {
        parse_number(s).unwrap_or_else(|e| panic!("{s}: {e}"))
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
    }

    #[test]
    fn exact_decimal_scaling() {
        assert_eq!(p("10µ"), 1e-5);
        assert_eq!(p("10u"), 10e-6);
        assert_eq!(p("4.7n"), 4.7e-9);
        assert_eq!(p("3.3k"), 3300.0);
        assert_eq!(p("2.2meg"), 2.2e6);
        assert_eq!(p("0.1p"), 1e-13);
    }

    #[test]
    fn unicode_operators_end_a_number() {
        for op in ['≠', '≥', '≤', '\u{2212}'] {
            assert!(!is_tail_char(op));
        }
        assert!(is_tail_char('µ'));
    }

    #[test]
    fn plain_numbers() {
        assert_eq!(p("1"), 1.0);
        assert_eq!(p("1.5"), 1.5);
        assert_eq!(p(".5"), 0.5);
        assert_eq!(p("5."), 5.0);
        assert_eq!(p("+5"), 5.0);
        assert_eq!(p("-5"), -5.0);
        assert_eq!(p("\u{2212}5"), -5.0);
        assert_eq!(p("1e3"), 1000.0);
        assert_eq!(p("1E-3"), 1e-3);
        assert_eq!(p("2.5e+2"), 250.0);
    }

    #[test]
    fn multipliers_case_insensitive() {
        for (s, v) in [
            ("1t", 1e12),
            ("1T", 1e12),
            ("1g", 1e9),
            ("1G", 1e9),
            ("1meg", 1e6),
            ("1MEG", 1e6),
            ("1Meg", 1e6),
            ("1k", 1e3),
            ("1K", 1e3),
            ("1m", 1e-3),
            ("1M", 1e-3),
            ("1u", 1e-6),
            ("1U", 1e-6),
            ("1µ", 1e-6),
            ("1μ", 1e-6),
            ("1n", 1e-9),
            ("1p", 1e-12),
            ("1f", 1e-15),
            ("1F", 1e-15),
            ("1mil", 25.4e-6),
            ("1MIL", 25.4e-6),
        ] {
            assert!(close(p(s), v), "{s} -> {} expected {v}", p(s));
        }
    }

    #[test]
    fn oracle_observed_values() {
        // answers.md "Number lexing"
        let cases = [
            ("1a", 1.0),
            ("1x", 1.0),
            ("1mils", 25.4e-6),
            ("1min", 1e-3),
            ("1mega", 1e6),
            ("1megohm", 1e6),
            ("1e3k", 1e6),
            ("1e-3meg", 1e3),
            ("1ff", 1e-15),
            ("1k5", 1500.0),
            ("4u7", 4.7e-6),
            ("2meg2", 2.2e6),
            ("1m5", 1.5e-3),
            ("1mil5", 1.5 * 25.4e-6),
            ("1k05", 1050.0),
            ("1Mohm", 1e-3),
            ("1MEGHz", 1e6),
            ("10Farad", 1e-14),
            ("10Volts", 10.0),
            ("1.5e-3k", 1.5),
            ("1kohm", 1e3),
            ("10uF", 1e-5),
            ("1G5", 1.5e9),
            ("1.2k3", 1500.0),
            ("10_", 10.0),
            ("10Ω", 10.0),
            ("3k4", 3400.0),
        ];
        for (s, v) in cases {
            assert!(close(p(s), v), "{s} -> {} expected {v}", p(s));
        }
    }

    #[test]
    fn embedded_form_rejects_tails() {
        for s in ["1k5v", "1k5k", "6K34e3", "1k5.2"] {
            assert!(parse_number(s).is_err(), "{s} should fail");
        }
    }

    #[test]
    fn reject_tails_option() {
        let o = ParseOptions { reject_tails: true };
        assert!(parse_number_with("10V", o).is_err());
        assert!(parse_number_with("1kohm", o).is_err());
        assert_eq!(parse_number_with("1k", o).unwrap(), 1e3);
        assert_eq!(parse_number_with("1meg", o).unwrap(), 1e6);
    }

    #[test]
    fn non_numbers() {
        for s in ["", "abc", "k1", ".", "-", "e3", "V(1)"] {
            assert!(parse_number(s).is_err(), "{s}");
        }
        assert!(!is_number("x"));
        assert!(is_number("1"));
    }

    #[test]
    fn scan_prefix() {
        let sc = scan_number("10k*2", false).unwrap().unwrap();
        assert_eq!(sc.value, 1e4);
        assert_eq!(sc.len, 3);
        let sc = scan_number("2.5e3+x", false).unwrap().unwrap();
        assert_eq!(sc.value, 2500.0);
        assert_eq!(sc.len, 5);
        assert!(scan_number("-1", false).is_none());
        assert!(scan_number("x1", true).is_none());
        let sc = scan_number("1uF)", false).unwrap().unwrap();
        assert_eq!(sc.len, 3);
        assert_eq!(sc.number_len, 2);
    }

    #[test]
    fn format_g_matches_c() {
        assert_eq!(format_g(1.5, 16), "1.5");
        assert_eq!(format_g(1e-9, 16), "1e-09");
        assert_eq!(format_g(1.0 / 3.0, 16), "0.3333333333333333");
        assert_eq!(format_g(1_000_000.0, 16), "1000000");
        assert_eq!(format_g(1e20, 6), "1e+20");
        assert_eq!(format_g(123456789.0, 6), "1.23457e+08");
        assert_eq!(format_g(0.0001, 6), "0.0001");
        assert_eq!(format_g(0.00001, 6), "1e-05");
        assert_eq!(format_g(-2.5, 6), "-2.5");
        assert_eq!(format_g(0.0, 6), "0");
        assert_eq!(to_param_string(12.0), "12");
    }

    #[test]
    fn format_engineering() {
        let f = EngFormat::default();
        assert_eq!(format_eng(1000.0, f), "1k");
        assert_eq!(format_eng(2.2e6, f), "2.2Meg");
        assert_eq!(format_eng(1e-5, f), "10µ");
        assert_eq!(format_eng(4.7e-9, f), "4.7n");
        assert_eq!(format_eng(1.5, f), "1.5");
        assert_eq!(format_eng(-3.3e-3, f), "-3.3m");
        assert_eq!(format_eng(1e-15, f), "1f");
        assert_eq!(format_eng(0.0, f), "0");
        assert_eq!(format_eng(999.99999999, f), "1k");
        assert_eq!(format_eng(1e15, f), "1e+15");
        let a = EngFormat {
            ascii_micro: true,
            capital_kilo: true,
            ..f
        };
        assert_eq!(format_eng(1e-6, a), "1u");
        assert_eq!(format_eng(4.7e3, a), "4.7K");
        // round trip
        for v in [1.0, 47e3, 2.2e-6, 3.3e9, 1.234e-12, 0.5] {
            assert!(close(p(&format_eng(v, f)), v));
        }
    }

    #[test]
    fn number_lists() {
        let v = parse_number_list("* comment\n1µHz, 1k\n100 ; x\n1e3 1meg\n+ 2").unwrap();
        assert_eq!(v, vec![1e-6, 1e3, 100.0, 1e3, 1e6, 2.0]);
        assert!(parse_number_list("1 abc").is_err());
    }
}
