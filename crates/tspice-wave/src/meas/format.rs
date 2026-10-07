//! LTspice-compatible `.log` text for `.meas` results.
//!
//! Formats verified against LTspice 26.1.1 (see netlist-and-log.md §B.3.0):
//!
//! ```text
//! vmax: MAX(V(out))=0.993347406387 FROM 0 TO 0.005
//! vat: V(out)=0.00678786728531 at 0.002
//! tcross: V(out)=0.2 AT 2.28394459674e-05
//! trise=5.87630495717e-05 FROM 1.10394259493e-05 TO 6.9802475521e-05
//! ratio: vmax/vavg=1.98326676535
//! Measurement "nope" FAIL'ed
//! g1k: V(out)=(-1.44507011621dB,-32.1419076353°) at 1000
//! ```
//!
//! Every measurement line ends in CRLF, as in LTspice.

use super::{MeasKind, MeasResult, MeasStatement};
use crate::cfmt;
use num_complex::Complex64;

/// `.options meascplxfmt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComplexFormat {
    /// `(dB,deg°)`, the default.
    #[default]
    Bode,
    /// `(mag,deg°)`
    Polar,
    /// `(re,im)`
    Cartesian,
}

impl ComplexFormat {
    /// `Measurements.Format` in the `.db`: 1 polar, 2 cartesian, 3 bode.
    pub fn db_code(self) -> i64 {
        match self {
            ComplexFormat::Polar => 1,
            ComplexFormat::Cartesian => 2,
            ComplexFormat::Bode => 3,
        }
    }

    pub fn from_option(s: &str) -> Option<ComplexFormat> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bode" => Some(ComplexFormat::Bode),
            "polar" => Some(ComplexFormat::Polar),
            "cartesian" => Some(ComplexFormat::Cartesian),
            _ => None,
        }
    }
}

/// Output options (`.options measdgt=N meascplxfmt=...`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasOptions {
    /// Significant digits; LTspice's default is 12 and values above 16 act as 16.
    pub digits: usize,
    pub cplxfmt: ComplexFormat,
}

impl Default for MeasOptions {
    fn default() -> Self {
        MeasOptions {
            digits: 12,
            cplxfmt: ComplexFormat::Bode,
        }
    }
}

impl MeasOptions {
    /// Options from `.options` assignments (`measdgt`, `meascplxfmt`).
    pub fn from_options<'a>(opts: impl IntoIterator<Item = (&'a str, &'a str)>) -> MeasOptions {
        let mut o = MeasOptions::default();
        for (k, v) in opts {
            match k.to_ascii_lowercase().as_str() {
                "measdgt" => {
                    if let Some((d, _)) = super::expr::parse_number(v.trim()) {
                        o.digits = (d.round().max(1.0) as usize).min(16);
                    }
                }
                "meascplxfmt" => {
                    if let Some(f) = ComplexFormat::from_option(v) {
                        o.cplxfmt = f;
                    }
                }
                _ => {}
            }
        }
        o
    }

    fn digits(&self) -> usize {
        self.digits.clamp(1, 16)
    }

    pub fn num(&self, x: f64) -> String {
        cfmt::g(x, self.digits())
    }

    pub fn complex(&self, z: Complex64) -> String {
        let d = self.digits();
        match self.cplxfmt {
            ComplexFormat::Bode => {
                format!(
                    "({}dB,{}\u{b0})",
                    cfmt::g(20.0 * z.norm().log10(), d),
                    cfmt::g(z.arg().to_degrees(), d)
                )
            }
            ComplexFormat::Polar => format!(
                "({},{}\u{b0})",
                cfmt::g(z.norm(), d),
                cfmt::g(z.arg().to_degrees(), d)
            ),
            ComplexFormat::Cartesian => format!("({},{})", cfmt::g(z.re, d), cfmt::g(z.im, d)),
        }
    }

    pub fn value(&self, r: &MeasResult) -> String {
        match r.value {
            Some(v) if r.complex => self.complex(v),
            Some(v) => self.num(v.re),
            None => String::new(),
        }
    }
}

/// Text for one non-stepped result line (without the line end).
pub fn result_line(stmt: &MeasStatement, r: &MeasResult, o: &MeasOptions) -> String {
    if !r.success {
        return format!("Measurement \"{}\" FAIL'ed", stmt.name);
    }
    let name = &stmt.name;
    match &stmt.kind {
        MeasKind::Range { op: None, .. } => format!(
            "{}={} FROM {} TO {}",
            name,
            o.value(r),
            o.num(r.from.unwrap_or(0.0)),
            o.num(r.to.unwrap_or(0.0))
        ),
        MeasKind::Range { .. } => format!(
            "{}: {}={} FROM {} TO {}",
            name,
            stmt.display_expr().unwrap_or_default(),
            o.value(r),
            o.num(r.from.unwrap_or(0.0)),
            o.num(r.to.unwrap_or(0.0))
        ),
        MeasKind::Find { expr, .. } => {
            format!(
                "{}: {}={} at {}",
                name,
                expr,
                o.value(r),
                o.num(r.at.unwrap_or(0.0))
            )
        }
        MeasKind::When(c) => format!("{}: {} AT {}", name, c.text(), o.num(r.at.unwrap_or(0.0))),
        MeasKind::Param(e) => format!("{}: {}={}", name, e, o.value(r)),
    }
}

/// The `.meas` block of a non-stepped log (CRLF line ends).
pub fn log_block(stmts: &[MeasStatement], results: &[MeasResult], o: &MeasOptions) -> String {
    let mut s = String::new();
    for r in results {
        if let Some(st) = stmts.iter().find(|s| s.name == r.name) {
            s += &result_line(st, r, o);
            s += "\r\n";
        }
    }
    s
}

/// Column header of a stepped table: `MAX(V(out))\tFROM\tTO`, `V(out)\tat`, ...
fn stepped_header(stmt: &MeasStatement) -> String {
    match &stmt.kind {
        MeasKind::Range { op: None, .. } => format!("{}\tFROM\tTO", stmt.name),
        MeasKind::Range { .. } => format!("{}\tFROM\tTO", stmt.display_expr().unwrap_or_default()),
        MeasKind::Find { expr, .. } => format!("{expr}\tat"),
        MeasKind::When(c) => c.text(),
        MeasKind::Param(e) => e.clone(),
    }
}

fn stepped_row(stmt: &MeasStatement, step: usize, r: &MeasResult, o: &MeasOptions) -> String {
    if !r.success {
        return format!("{step:6}\tfailed");
    }
    match &stmt.kind {
        MeasKind::Range { .. } => format!(
            "{step:6}\t{}\t{}\t{}",
            o.value(r),
            o.num(r.from.unwrap_or(0.0)),
            o.num(r.to.unwrap_or(0.0))
        ),
        MeasKind::Find { .. } => {
            format!("{step:6}\t{}\t{}", o.value(r), o.num(r.at.unwrap_or(0.0)))
        }
        MeasKind::When(_) => format!("{step:6}\t{}", o.num(r.at.unwrap_or(0.0))),
        MeasKind::Param(_) => format!("{step:6}\t{}", o.value(r)),
    }
}

/// The `.meas` block of a stepped log: one table per measurement.
/// `per_step[i]` holds the results of step `i + 1`.
pub fn stepped_log_block(
    stmts: &[MeasStatement],
    per_step: &[Vec<MeasResult>],
    o: &MeasOptions,
) -> String {
    let mut s = String::new();
    let Some(first) = per_step.first() else {
        return s;
    };
    for (k, r0) in first.iter().enumerate() {
        let Some(st) = stmts.iter().find(|s| s.name == r0.name) else {
            continue;
        };
        let rows: Vec<&MeasResult> = per_step.iter().filter_map(|v| v.get(k)).collect();
        if rows.iter().all(|r| !r.success) {
            s += &format!("Measurement \"{}\" FAIL'ed\r\n", st.name);
            continue;
        }
        s += &format!(
            "\r\nMeasurement: {}\r\n  step\t{}\r\n",
            st.name,
            stepped_header(st)
        );
        for (i, r) in rows.iter().enumerate() {
            s += &stepped_row(st, i + 1, r, o);
            s += "\r\n";
        }
    }
    s
}

/// The `.meas` block for either case: a table per measurement when there is
/// more than one run, single lines otherwise.
pub fn meas_log(stmts: &[MeasStatement], per_step: &[Vec<MeasResult>], o: &MeasOptions) -> String {
    if per_step.len() > 1 {
        stepped_log_block(stmts, per_step, o)
    } else {
        per_step
            .first()
            .map(|r| log_block(stmts, r, o))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meas::parse_meas;

    fn res(
        name: &str,
        value: Option<f64>,
        at: Option<f64>,
        from: Option<f64>,
        to: Option<f64>,
    ) -> MeasResult {
        MeasResult {
            name: name.into(),
            value: value.map(|v| Complex64::new(v, 0.0)),
            complex: false,
            at,
            from,
            to,
            success: true,
            error: None,
        }
    }

    #[test]
    fn lines_match_oracle() {
        let o = MeasOptions::default();
        let s = parse_meas(".meas TRAN vmax MAX V(out)").unwrap();
        let r = res(
            "vmax",
            Some(0.993347406387329),
            None,
            Some(0.0),
            Some(0.005),
        );
        assert_eq!(
            result_line(&s, &r, &o),
            "vmax: MAX(V(out))=0.993347406387 FROM 0 TO 0.005"
        );
        let s =
            parse_meas(".meas TRAN trise TRIG V(out) VAL=0.1 RISE=1 TARG V(out) VAL=0.5 RISE=1")
                .unwrap();
        let r = res(
            "trise",
            Some(5.87630495716752e-05),
            None,
            Some(1.10394259493309e-05),
            Some(6.98024755210061e-05),
        );
        assert_eq!(
            result_line(&s, &r, &o),
            "trise=5.87630495717e-05 FROM 1.10394259493e-05 TO 6.9802475521e-05"
        );
        let s = parse_meas(".meas TRAN tcross WHEN V(out)=0.2 RISE=1").unwrap();
        let r = res("tcross", None, Some(2.28394459674216e-05), None, None);
        assert_eq!(
            result_line(&s, &r, &o),
            "tcross: V(out)=0.2 AT 2.28394459674e-05"
        );
        let s = parse_meas(".meas TRAN vat FIND V(out) AT 2m").unwrap();
        let r = res("vat", Some(0.00678786728531122), Some(0.002), None, None);
        assert_eq!(
            result_line(&s, &r, &o),
            "vat: V(out)=0.00678786728531 at 0.002"
        );
        let mut f = r.clone();
        f.success = false;
        assert_eq!(result_line(&s, &f, &o), "Measurement \"vat\" FAIL'ed");

        let mut c = res("g1k", None, Some(1000.0), None, None);
        c.value = Some(Complex64::new(0.716956800324898, -0.450477243368388));
        c.complex = true;
        let s = parse_meas(".meas AC g1k FIND V(out) AT 1k").unwrap();
        assert_eq!(
            result_line(&s, &c, &o),
            "g1k: V(out)=(-1.44507011621dB,-32.1419076353\u{b0}) at 1000"
        );
        let p = MeasOptions {
            cplxfmt: ComplexFormat::Polar,
            ..o
        };
        assert_eq!(
            result_line(&s, &c, &p),
            "g1k: V(out)=(0.846733015965,-32.1419076353\u{b0}) at 1000"
        );
        let k = MeasOptions {
            cplxfmt: ComplexFormat::Cartesian,
            ..o
        };
        assert_eq!(
            result_line(&s, &c, &k),
            "g1k: V(out)=(0.716956800325,-0.450477243368) at 1000"
        );
        let d3 = MeasOptions::from_options([("measdgt", "3")]);
        let s = parse_meas(".meas TRAN dv DERIV V(out) AT 0.2m").unwrap();
        let r = res("dv", Some(1371.0205078125), Some(0.0002), None, None);
        assert_eq!(result_line(&s, &r, &d3), "dv: V(out)=1.37e+03 at 0.0002");
    }

    #[test]
    fn stepped_table() {
        let o = MeasOptions::default();
        let s = vec![parse_meas(".meas TRAN tcross2 WHEN V(out)=0.2 FALL=2").unwrap()];
        let mut fail = res("tcross2", None, None, None, None);
        fail.success = false;
        let steps = vec![
            vec![res("tcross2", None, Some(0.00166177327532525), None, None)],
            vec![fail.clone()],
        ];
        assert_eq!(
            stepped_log_block(&s, &steps, &o),
            "\r\nMeasurement: tcross2\r\n  step\tV(out)=0.2\r\n     1\t0.00166177327533\r\n     2\tfailed\r\n"
        );
        let all_fail = vec![vec![fail.clone()], vec![fail]];
        assert_eq!(
            stepped_log_block(&s, &all_fail, &o),
            "Measurement \"tcross2\" FAIL'ed\r\n"
        );
    }
}
