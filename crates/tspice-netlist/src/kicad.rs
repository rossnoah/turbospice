//! The `kicad` dialect: lowering KiCad's SPICE export (written for ngspice)
//! into something the LTspice-dialect front end accepts.
//!
//! The behaviour follows `docs/integration/CATHODE.md` §P0. It was worked out
//! from KiCad's documented netlist output and black-box exports of our own
//! test schematics (`kicad-cli sch export netlist --format spice`); no KiCad
//! code is used.
//!
//! The pass works on text and never changes the line count: a dropped
//! statement is commented out with `*`, so diagnostics from later stages
//! still point at the right line of the original file.
//!
//! | Input | Action |
//! |---|---|
//! | `.save ...`, `.probe ...` | dropped (note); every vector is saved by default |
//! | `.control` ... `.endc` | dropped (warning): ngspice scripting |
//! | `REF __REF` (a part KiCad has no model for) | dropped; error `unmodeled-part` unless the caller handles placeholders |
//! | `A...` lines (XSPICE code-model instances) | dropped; error `unsupported-xspice` |
//! | `.model NAME <xspice code model>` | dropped (note) |

/// Which netlist dialect a file is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dialect {
    /// Detect: a file whose first line is `.title KiCad schematic` is KiCad's,
    /// anything else is LTspice's.
    #[default]
    Auto,
    Ltspice,
    Kicad,
}

impl Dialect {
    /// Parse `auto`, `ltspice` or `kicad` (any case).
    pub fn parse(s: &str) -> Option<Dialect> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" | "" => Some(Dialect::Auto),
            "ltspice" | "spice" => Some(Dialect::Ltspice),
            "kicad" | "kicad-ngspice" | "ngspice" => Some(Dialect::Kicad),
            _ => None,
        }
    }

    /// Whether `text` should be lowered as a KiCad export.
    pub fn is_kicad_for(self, text: &str) -> bool {
        match self {
            Dialect::Auto => is_kicad_export(text),
            Dialect::Ltspice => false,
            Dialect::Kicad => true,
        }
    }
}

/// `true` when the first non-blank line is KiCad's `.title KiCad schematic`.
pub fn is_kicad_export(text: &str) -> bool {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .is_some_and(|l| {
            let lower = l.to_ascii_lowercase();
            lower.starts_with(".title") && lower.contains("kicad")
        })
}

/// XSPICE code-model names (from the ngspice manual's code-model library
/// chapter). A `.model` of one of these types only serves `A` instances.
pub const XSPICE_CODE_MODELS: &[&str] = &[
    // analog
    "gain",
    "summer",
    "mult",
    "divide",
    "limit",
    "ilimit",
    "climit",
    "pwl",
    "filesource",
    "multi_input_pwl",
    "aswitch",
    "zener",
    "hyst",
    "d_dt",
    "int",
    "s_xfer",
    "slew",
    "lcouple",
    "core",
    "sine",
    "triangle",
    "square",
    "oneshot",
    "cmeter",
    "lmeter",
    "potentiometer",
    "memristor",
    "sidiode",
    "delay",
    "pswitch",
    // hybrid
    "adc_bridge",
    "dac_bridge",
    "d_osc",
    "d_to_real",
    "real_to_d",
    "real_delay",
    "real_gain",
    "real_to_int",
    "int_to_real",
    "bidi_bridge",
    // digital
    "d_buffer",
    "d_inverter",
    "d_and",
    "d_nand",
    "d_or",
    "d_nor",
    "d_xor",
    "d_xnor",
    "d_tristate",
    "d_pullup",
    "d_pulldown",
    "d_open_c",
    "d_open_e",
    "d_dff",
    "d_jkff",
    "d_tff",
    "d_srff",
    "d_dlatch",
    "d_srlatch",
    "d_state",
    "d_fsm",
    "d_source",
    "d_ram",
    "d_lut",
    "d_genlut",
    "d_pwm",
    "d_process",
    "d_cosim",
];

/// Severity of a lowering message (mirrors [`crate::Severity`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LowerSeverity {
    Note,
    Warning,
    Error,
}

/// One thing the lowering did or found.
#[derive(Debug, Clone, PartialEq)]
pub struct LowerNote {
    pub severity: LowerSeverity,
    /// `kicad-lowered`, `unmodeled-part` or `unsupported-xspice`.
    pub code: &'static str,
    pub message: String,
    /// 1-based physical line of the statement.
    pub line: usize,
    /// The element (instance name) the note is about, if any.
    pub element: Option<String>,
}

/// Lowering options.
#[derive(Debug, Clone, Copy, Default)]
pub struct LowerOptions {
    /// The caller rebuilds unmodeled parts itself (`tspice kicad import`):
    /// `REF __REF` placeholders become notes instead of errors.
    pub placeholders_handled: bool,
}

/// Result of [`lower`].
#[derive(Debug, Clone, Default)]
pub struct Lowered {
    /// The lowered text, with exactly the original lines.
    pub text: String,
    pub notes: Vec<LowerNote>,
    /// Instance names of `REF __REF` placeholders (the refs KiCad had no model for).
    pub placeholders: Vec<String>,
    /// Instance names of dropped XSPICE `A` lines.
    pub xspice: Vec<String>,
}

impl Lowered {
    pub fn has_errors(&self) -> bool {
        self.notes
            .iter()
            .any(|n| n.severity == LowerSeverity::Error)
    }
}

/// One statement: its first physical line and every line it spans
/// (continuations), plus the joined text.
#[derive(Debug, Clone)]
pub struct Statement {
    /// 0-based physical line indices (first line, then `+` continuations).
    pub lines: Vec<usize>,
    /// The joined text, comments removed, continuation `+` dropped.
    pub text: String,
}

impl Statement {
    /// Whitespace-separated tokens of the joined text.
    pub fn tokens(&self) -> Vec<&str> {
        self.text.split_whitespace().collect()
    }

    /// The first token, lower-cased.
    pub fn keyword(&self) -> String {
        self.text
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    }
}

fn strip_comment(s: &str) -> &str {
    // `;` starts an end-of-line comment outside quotes (ngspice also uses `$`
    // and `//`, which KiCad does not emit).
    let mut in_quote = false;
    for (i, c) in s.char_indices() {
        match c {
            '"' => in_quote = !in_quote,
            ';' if !in_quote => return &s[..i],
            _ => {}
        }
    }
    s
}

/// Group the physical lines of `text` into statements. The first line (the
/// title) is not a statement. Comment and blank lines belong to none; `+`
/// lines continue the previous statement.
pub fn statements(text: &str) -> Vec<Statement> {
    let mut out: Vec<Statement> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        if i == 0 {
            continue;
        }
        let t = raw.trim();
        if t.is_empty() || t.starts_with('*') {
            continue;
        }
        if let Some(rest) = t.strip_prefix('+')
            && let Some(last) = out.last_mut()
        {
            last.lines.push(i);
            last.text.push(' ');
            last.text.push_str(strip_comment(rest).trim());
            continue;
        }
        out.push(Statement {
            lines: vec![i],
            text: strip_comment(t).trim().to_string(),
        });
    }
    out
}

/// Whether a statement is KiCad's `REF __REF` placeholder for a part without a model.
pub fn is_placeholder(tokens: &[&str]) -> bool {
    tokens.len() == 2
        && !tokens[0].starts_with('.')
        && tokens[1]
            .strip_prefix("__")
            .is_some_and(|r| r.eq_ignore_ascii_case(tokens[0]))
}

/// Lower a KiCad export (see the module docs).
pub fn lower(text: &str, opts: LowerOptions) -> Lowered {
    let mut out = Lowered::default();
    let mut drop = vec![false; text.lines().count()];
    let stmts = statements(text);
    let mut k = 0;
    while k < stmts.len() {
        let st = &stmts[k];
        let toks = st.tokens();
        let kw = st.keyword();
        let line = st.lines[0] + 1;
        let note = |out: &mut Lowered, sev, code, msg: String, el: Option<String>| {
            out.notes.push(LowerNote {
                severity: sev,
                code,
                message: msg,
                line,
                element: el,
            })
        };
        if kw == ".control" {
            // Drop through `.endc` (or the end of the file).
            let mut j = k;
            while j < stmts.len() {
                for &l in &stmts[j].lines {
                    drop[l] = true;
                }
                if stmts[j].keyword() == ".endc" {
                    break;
                }
                j += 1;
            }
            // Comment and blank lines inside the block too.
            let last = stmts
                .get(j)
                .map(|s| *s.lines.last().unwrap_or(&s.lines[0]))
                .unwrap_or(drop.len().saturating_sub(1));
            for d in drop.iter_mut().take(last + 1).skip(st.lines[0]) {
                *d = true;
            }
            note(
                &mut out,
                LowerSeverity::Warning,
                "kicad-lowered",
                ".control block skipped: ngspice scripting is not supported".into(),
                None,
            );
            k = j + 1;
            continue;
        }
        let mut drop_it = false;
        if kw == ".save" || kw == ".probe" {
            drop_it = true;
            note(
                &mut out,
                LowerSeverity::Note,
                "kicad-lowered",
                format!("`{}` dropped: every vector is saved by default", st.text),
                None,
            );
        } else if kw == ".model"
            && let Some(ty) = toks.get(2)
        {
            let ty = ty.split('(').next().unwrap_or("").to_ascii_lowercase();
            if XSPICE_CODE_MODELS.contains(&ty.as_str()) {
                drop_it = true;
                note(
                    &mut out,
                    LowerSeverity::Note,
                    "kicad-lowered",
                    format!(
                        "XSPICE model `{}` ({ty}) dropped",
                        toks.get(1).unwrap_or(&"")
                    ),
                    None,
                );
            }
        } else if is_placeholder(&toks) {
            drop_it = true;
            out.placeholders.push(toks[0].to_string());
            if opts.placeholders_handled {
                note(
                    &mut out,
                    LowerSeverity::Note,
                    "unmodeled-part",
                    format!("{} has no SPICE model in KiCad", toks[0]),
                    Some(toks[0].to_string()),
                );
            } else {
                note(
                    &mut out,
                    LowerSeverity::Error,
                    "unmodeled-part",
                    format!(
                        "{} has no SPICE model in KiCad (exported as a placeholder without pins); give it Sim.* fields, or import through a hand-off bundle (`tspice kicad import`) to use a stand-in",
                        toks[0]
                    ),
                    Some(toks[0].to_string()),
                );
            }
        } else if toks
            .first()
            .is_some_and(|t| t.starts_with(['a', 'A']) && !t.starts_with('.'))
        {
            drop_it = true;
            out.xspice.push(toks[0].to_string());
            note(
                &mut out,
                LowerSeverity::Error,
                "unsupported-xspice",
                format!(
                    "{} is an XSPICE code-model instance, which LTspice-dialect simulation does not support",
                    toks[0]
                ),
                Some(toks[0].to_string()),
            );
        }
        if drop_it {
            for &l in &st.lines {
                drop[l] = true;
            }
        }
        k += 1;
    }
    let mut s = String::with_capacity(text.len() + 16);
    for (i, l) in text.split_inclusive('\n').enumerate() {
        if drop.get(i).copied().unwrap_or(false) {
            s.push('*');
        }
        s.push_str(l);
    }
    out.text = s;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Our own design exported with `kicad-cli sch export netlist --format spice`.
    const LDO: &str = ".title KiCad schematic\nD1 __D1\nJ1 __J1\nC2 +3V3 GND 22u\nR3 +3V3 /LED_A 1.5k\nR5 /FILT GND 1Meg\nU1 __U1\nC1 /VIN GND 4.7u\n.end\n";

    #[test]
    fn detects_kicad() {
        assert!(is_kicad_export(LDO));
        assert!(is_kicad_export("\n\n.TITLE KiCad schematic\n"));
        assert!(!is_kicad_export("* my circuit\nR1 a 0 1k\n"));
        assert!(Dialect::Auto.is_kicad_for(LDO));
        assert!(!Dialect::Ltspice.is_kicad_for(LDO));
        assert!(Dialect::Kicad.is_kicad_for("x\n"));
        assert_eq!(Dialect::parse("KiCad"), Some(Dialect::Kicad));
        assert_eq!(Dialect::parse("bogus"), None);
    }

    #[test]
    fn placeholders_are_errors_by_default() {
        let l = lower(LDO, LowerOptions::default());
        assert_eq!(l.text.lines().count(), LDO.lines().count());
        assert_eq!(l.placeholders, vec!["D1", "J1", "U1"]);
        assert!(l.has_errors());
        let e = &l.notes[0];
        assert_eq!(e.code, "unmodeled-part");
        assert_eq!(e.line, 2);
        assert_eq!(e.element.as_deref(), Some("D1"));
        assert!(l.text.contains("*D1 __D1\n"));
        assert!(l.text.contains("\nC2 +3V3 GND 22u\n"));
    }

    #[test]
    fn placeholders_handled_by_importer() {
        let l = lower(
            LDO,
            LowerOptions {
                placeholders_handled: true,
            },
        );
        assert!(!l.has_errors());
        assert_eq!(l.placeholders.len(), 3);
    }

    #[test]
    fn drops_ngspice_isms() {
        let t = ".title KiCad schematic\n.save all\n.probe alli\n.model buf1 d_buffer(rise_delay=1n)\n+ fall_delay=1n\nA1 [in] [out] buf1\n.control\nrun\nplot v(out)\n.endc\nR1 in 0 1k\n.tran 1u 1m\n.end\n";
        let l = lower(t, LowerOptions::default());
        let lines: Vec<&str> = l.text.lines().collect();
        assert_eq!(lines.len(), t.lines().count());
        for (i, line) in lines.iter().enumerate().take(10).skip(1) {
            assert!(line.starts_with('*'), "line {i} kept: {line}");
        }
        assert_eq!(lines[10], "R1 in 0 1k");
        assert_eq!(lines[11], ".tran 1u 1m");
        assert_eq!(l.xspice, vec!["A1"]);
        assert!(
            l.notes
                .iter()
                .any(|n| n.code == "unsupported-xspice" && n.severity == LowerSeverity::Error)
        );
        assert!(
            l.notes
                .iter()
                .any(|n| n.message.contains(".control") && n.severity == LowerSeverity::Warning)
        );
    }

    #[test]
    fn lowered_text_elaborates() {
        let t = ".title KiCad schematic\n.save all\n.model __D2 D\n+           is=4n\n+           n=1.9\nD2 +5V /OUT __D2\nV1 /OUT GND DC 1 \nR1 +5V GND 1k\nV2 +5V 0 5\n.op\n.end\n";
        let l = lower(t, LowerOptions::default());
        assert!(!l.has_errors());
        let n = crate::parse_str(&l.text, "k.cir");
        let r = crate::elaborate(&n, &crate::ElabOptions::default()).expect("elaborates");
        assert_eq!(r.circuits[0].elements.len(), 4);
    }
}
