//! Generic behavioural stand-ins for KiCad parts that have no SPICE model.
//!
//! These are TurboSpice's own first-principles models (MIT OR Apache-2.0),
//! written from textbook device behaviour; no vendor model is copied:
//!
//! | id | For | Model |
//! |---|---|---|
//! | `led` | `Device:LED*`, LEDs by name | Shockley diode, `N=2`, `Rs=2`, with `Is` chosen so `Vf` at 10 mA matches the colour in the value (red 1.9 V, green 2.1 V, blue/white 3.0 V, ...) |
//! | `ldo` | `Regulator_Linear:*`, parts with VI/VO/GND pins | behavioural dropout limiter: `Vout = min(Vset, Vin - Vdrop)` behind 10 mΩ, input current = load + 5 mA quiescent; adjustable parts regulate ADJ + 1.25 V |
//! | `opamp` | `Amplifier_Operational:*`, parts with +/-/output pins | single pole, `Aol` 100 dB, GBW 1 MHz, output clamped to the rails, 50 Ω output; one per section |
//! | `ferrite` | `Device:FerriteBead*`, `FB` refs | 50 mΩ DC resistance in series with R‖L that reaches the rated impedance (`600R@100MHz`) at the rated frequency |
//! | `remove` | connectors, test points, mounting holes | removed; its nets become DUT ports |
//!
//! Everything else becomes an open stub (its pins stay unconnected).

use super::{BundlePart, BundlePin};

/// Thermal voltage at 27 °C (k·T/q).
const VT_27C: f64 = 0.025_865;

/// A stand-in chosen for a part.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    /// Stand-in id (`led`, `ldo`, `opamp`, `ferrite`, `remove`).
    pub id: &'static str,
    /// Element lines inside the DUT subcircuit.
    pub lines: Vec<String>,
    /// Global definitions (`.model`, `.subckt`) the lines need.
    pub defs: Vec<String>,
    /// What was approximated, for the agent and the file headers.
    pub note: String,
}

/// The stand-in ids understood in a bundle's `standin` field.
pub const STANDIN_IDS: &[&str] = &["led", "ldo", "opamp", "ferrite", "remove", "stub"];

/// Maps a part's pins to node names in the DUT (ground already mapped to `0`).
pub type NodeOf<'a> = dyn Fn(&BundlePin) -> String + 'a;

fn lower(s: Option<&str>) -> String {
    s.unwrap_or("").to_ascii_lowercase()
}

fn lib_and_value(p: &BundlePart) -> String {
    format!(
        "{} {}",
        lower(p.lib_id.as_deref()),
        lower(p.value.as_deref())
    )
}

fn ref_prefix(r: &str) -> String {
    r.chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_uppercase()
}

fn pin_named<'a>(p: &'a BundlePart, names: &[&str]) -> Option<&'a BundlePin> {
    p.pins.iter().find(|pin| {
        let n = pin.name.as_deref().unwrap_or("").trim();
        names.iter().any(|w| n.eq_ignore_ascii_case(w))
    })
}

/// Pick a stand-in automatically: `Some(id)` or `None` for a stub.
pub fn classify(p: &BundlePart) -> Option<&'static str> {
    let lib = lower(p.lib_id.as_deref());
    let lv = lib_and_value(p);
    let pre = ref_prefix(&p.reference);
    let lib_name = lib.split(':').next().unwrap_or("");
    if lib_name.starts_with("connector")
        || lib.contains("testpoint")
        || lib.contains("mountinghole")
        || lib_name == "mechanical"
        || matches!(pre.as_str(), "J" | "P" | "CN" | "TP" | "H" | "MH")
    {
        return Some("remove");
    }
    let part_name = lib.split(':').nth(1).unwrap_or("");
    if lib_name == "led"
        || part_name.starts_with("led")
        || part_name.contains("_led")
        || (pre == "D" && lv.contains("led"))
    {
        return Some("led");
    }
    if lib_name == "regulator_linear"
        || (pin_named(p, IN_NAMES).is_some()
            && pin_named(p, OUT_NAMES).is_some()
            && pin_named(p, GND_NAMES).is_some()
            && pin_named(p, &["+", "-", "IN+", "IN-"]).is_none())
    {
        return Some("ldo");
    }
    if lib_name == "amplifier_operational"
        || lib.contains("opamp")
        || (pin_named(p, PLUS_NAMES).is_some() && pin_named(p, MINUS_NAMES).is_some())
    {
        return Some("opamp");
    }
    if lib.contains("ferrite") || pre == "FB" {
        return Some("ferrite");
    }
    None
}

/// Build stand-in `id` for part `p`. `Err` carries why it could not be used.
pub fn build(id: &str, p: &BundlePart, node: &NodeOf) -> Result<Built, String> {
    match id {
        "led" => led(p, node),
        "ldo" => ldo(p, node),
        "opamp" => opamp(p, node),
        "ferrite" => ferrite(p, node),
        "remove" => Ok(Built {
            id: "remove",
            lines: Vec::new(),
            defs: Vec::new(),
            note: "removed (connector, test point or mechanical part); its nets become ports"
                .into(),
        }),
        other => Err(format!("unknown stand-in `{other}`")),
    }
}

/// Element name for a stand-in element of kind `letter` (`D`, `X`, ...).
fn elem(letter: char, reference: &str, suffix: &str) -> String {
    let r = reference.replace(|c: char| !c.is_ascii_alphanumeric() && c != '_', "_");
    if r.starts_with(letter) || r.starts_with(letter.to_ascii_lowercase()) {
        format!("{r}{suffix}")
    } else {
        format!("{letter}{r}{suffix}")
    }
}

// ---------------------------------------------------------------- LED

/// Forward voltage at 10 mA for an LED colour named in `text`.
fn led_vf(text: &str) -> Option<(f64, &'static str)> {
    let words: Vec<&str> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let has = |w: &str| words.contains(&w) || (w.len() > 3 && text.contains(w));
    if has("infrared") || words.contains(&"ir") {
        Some((1.3, "IR"))
    } else if has("red") {
        Some((1.9, "red"))
    } else if has("orange") || has("amber") {
        Some((2.0, "orange"))
    } else if has("yellow") {
        Some((2.05, "yellow"))
    } else if has("green") {
        Some((2.1, "green"))
    } else if has("blue")
        || has("white")
        || has("violet")
        || has("purple")
        || has("pink")
        || words.contains(&"uv")
    {
        Some((3.0, "blue/white"))
    } else {
        None
    }
}

fn led(p: &BundlePart, node: &NodeOf) -> Result<Built, String> {
    if p.pins.len() != 2 {
        return Err(format!(
            "LED stand-in needs a 2-pin LED, {} has {} pins",
            p.reference,
            p.pins.len()
        ));
    }
    let a = pin_named(p, &["A", "anode"]);
    let k = pin_named(p, &["K", "cathode", "C"]);
    let (a, k) = match (a, k) {
        (Some(a), Some(k)) => (a, k),
        // KiCad's Device:LED: pin 1 is the cathode, pin 2 the anode
        _ => {
            let by = |n: &str| p.pins.iter().find(|q| q.number == n);
            match (by("2"), by("1")) {
                (Some(a), Some(k)) => (a, k),
                _ => return Err("cannot tell the LED's anode from its cathode".into()),
            }
        }
    };
    let text = lib_and_value(p);
    let (vf, colour, known) = match led_vf(&text) {
        Some((v, c)) => (v, c, true),
        None => (2.0, "unknown colour", false),
    };
    let (n, rs, i_ref) = (2.0, 2.0, 0.01);
    let is = i_ref / ((vf - i_ref * rs) / (n * VT_27C)).exp();
    let model = format!("TSPICE_LED_{}", (vf * 100.0).round() as i64);
    let def = format!(
        ".model {model} D(Is={is:.4e} N={n} Rs={rs} Cjo=20p BV=5 IBV=10u) ; stand-in LED, Vf {vf} V at 10 mA"
    );
    Ok(Built {
        id: "led",
        lines: vec![format!(
            "{} {} {} {model}",
            elem('D', &p.reference, ""),
            node(a),
            node(k)
        )],
        defs: vec![def],
        note: if known {
            format!("generic {colour} LED: Vf {vf} V at 10 mA")
        } else {
            format!("generic LED (colour not in the value, assumed Vf {vf} V at 10 mA)")
        },
    })
}

// ---------------------------------------------------------------- LDO

const IN_NAMES: &[&str] = &["VI", "VIN", "IN", "INPUT", "VIN+"];
const OUT_NAMES: &[&str] = &["VO", "VOUT", "OUT", "OUTPUT"];
const GND_NAMES: &[&str] = &[
    "GND", "VSS", "GND/ADJ", "ADJ/GND", "COM", "COMMON", "PGND", "AGND",
];
const ADJ_NAMES: &[&str] = &["ADJ", "ADJUST", "ADJ/GND", "GND/ADJ", "FB"];

const LDO_DEF: &str = "\
.subckt TSPICE_LDO in out gnd params: vout=3.3 vdrop=1 rout=10m iq=5m
* stand-in linear regulator: Vout = min(vout, Vin - vdrop), load current drawn from in
B1 ref gnd V=min(vout, max(V(in,gnd)-vdrop, 0))
R1 ref out {rout}
B2 in gnd I=iq+max(V(ref,out)/rout, 0)
.ends TSPICE_LDO";

const LDO_ADJ_DEF: &str = "\
.subckt TSPICE_LDO_ADJ in out adj params: vref=1.25 vdrop=1 rout=10m iadj=50u
* stand-in adjustable regulator: V(out) = min(V(adj) + vref, Vin - vdrop)
B1 ref 0 V=max(min(V(adj)+vref, V(in)-vdrop), 0)
R1 ref out {rout}
B2 in 0 I=max(V(ref,out)/rout, 0)
I1 in adj {iadj}
.ends TSPICE_LDO_ADJ";

/// Output voltage from a regulator name or value (`AMS1117-3.3`, `LM7805`,
/// `LD1117S33`, `MCP1700-3302E`, `3V3`, `5.0V`); `None` if not found.
pub fn regulator_vout(text: &str) -> Option<f64> {
    let t = text.to_ascii_uppercase();
    let b = t.as_bytes();
    let digits_at = |i: usize| -> &str {
        let e = b[i..]
            .iter()
            .position(|c| !c.is_ascii_digit())
            .map_or(b.len(), |k| i + k);
        &t[i..e]
    };
    // 78xx positive fixed regulators (LM7805, L78M12, MC78L05)
    if let Some(i) = t.find("78") {
        let mut j = i + 2;
        if j < b.len() && matches!(b[j], b'L' | b'M' | b'S') {
            j += 1;
        }
        if j + 2 <= b.len() && b[j].is_ascii_digit() && b[j + 1].is_ascii_digit() {
            let d = &t[j..j + 2];
            let after_ok = j + 2 == b.len() || !b[j + 2].is_ascii_digit();
            let before_ok = i == 0 || !b[i - 1].is_ascii_digit();
            if after_ok && before_ok {
                return d.parse::<f64>().ok();
            }
        }
    }
    // `3V3`, `1V8`, `5V`, `3.3V`
    for (i, &c) in b.iter().enumerate() {
        if c == b'V' && i > 0 && b[i - 1].is_ascii_digit() {
            let mut s = i;
            while s > 0 && (b[s - 1].is_ascii_digit() || b[s - 1] == b'.') {
                s -= 1;
            }
            let whole = &t[s..i];
            let frac = if i + 1 < b.len() && b[i + 1].is_ascii_digit() {
                digits_at(i + 1)
            } else {
                ""
            };
            let txt = if frac.is_empty() {
                whole.to_string()
            } else {
                format!("{whole}.{frac}")
            };
            if let Ok(v) = txt.parse::<f64>()
                && v > 0.0
                && v < 100.0
            {
                return Some(v);
            }
        }
    }
    // `-3.3`, `-5.0`, `-33`, `-3302`, and suffixes like `S33`
    let parse_code = |d: &str, dotted: Option<&str>| -> Option<f64> {
        if let Some(x) = dotted {
            return x.parse().ok();
        }
        match d.len() {
            1 => d.parse().ok(),
            2 => {
                let n: f64 = d.parse().ok()?;
                Some(if [10.0, 12.0, 15.0, 24.0].contains(&n) {
                    n
                } else {
                    n / 10.0
                })
            }
            3 | 4 => Some(d[..2].parse::<f64>().ok()? / 10.0),
            _ => None,
        }
    };
    for (i, &c) in b.iter().enumerate() {
        if c == b'-' && i + 1 < b.len() && b[i + 1].is_ascii_digit() {
            let d = digits_at(i + 1);
            let e = i + 1 + d.len();
            let dotted =
                (e < b.len() && b[e] == b'.' && e + 1 < b.len() && b[e + 1].is_ascii_digit())
                    .then(|| format!("{d}.{}", digits_at(e + 1)));
            if let Some(v) = parse_code(d, dotted.as_deref()) {
                return Some(v);
            }
        }
    }
    None
}

fn ldo(p: &BundlePart, node: &NodeOf) -> Result<Built, String> {
    let vin = pin_named(p, IN_NAMES).ok_or("no input pin (VI/VIN/IN)")?;
    let vout = pin_named(p, OUT_NAMES).ok_or("no output pin (VO/VOUT/OUT)")?;
    let text = format!(
        "{} {}",
        p.value.as_deref().unwrap_or(""),
        p.lib_id.as_deref().unwrap_or("")
    );
    let adjustable = text.to_ascii_uppercase().contains("ADJ")
        || (pin_named(p, &["ADJ", "ADJUST"]).is_some() && pin_named(p, &["GND"]).is_none());
    let enable = p
        .pins
        .iter()
        .filter(|q| {
            let n = q.name.as_deref().unwrap_or("").to_ascii_uppercase();
            n.contains("EN") || n.contains("SHDN") || n.contains("SHUTDOWN")
        })
        .count();
    let en_note = if enable > 0 {
        "; enable/shutdown pins ignored (always on)"
    } else {
        ""
    };
    let name = elem('X', &p.reference, "");
    if adjustable {
        let adj = pin_named(p, ADJ_NAMES).ok_or("adjustable regulator without an ADJ pin")?;
        return Ok(Built {
            id: "ldo",
            lines: vec![format!(
                "{name} {} {} {} TSPICE_LDO_ADJ",
                node(vin),
                node(vout),
                node(adj)
            )],
            defs: vec![LDO_ADJ_DEF.to_string()],
            note: format!(
                "generic adjustable regulator: Vout = V(ADJ) + 1.25 V, dropout 1 V, 50 uA ADJ current{en_note}"
            ),
        });
    }
    let gnd = pin_named(p, GND_NAMES).ok_or("no ground pin (GND)")?;
    let v = regulator_vout(&text).ok_or_else(|| {
        format!(
            "output voltage not found in \"{}\" (expected e.g. AMS1117-3.3)",
            text.trim()
        )
    })?;
    Ok(Built {
        id: "ldo",
        lines: vec![format!(
            "{name} {} {} {} TSPICE_LDO vout={v}",
            node(vin),
            node(vout),
            node(gnd)
        )],
        defs: vec![LDO_DEF.to_string()],
        note: format!(
            "generic linear regulator: Vout {v} V, dropout 1 V, 10 mOhm output, 5 mA quiescent{en_note}"
        ),
    })
}

// ---------------------------------------------------------------- op-amp

const PLUS_NAMES: &[&str] = &["+", "IN+", "+IN", "NI", "INP", "V_IN+"];
const MINUS_NAMES: &[&str] = &["-", "IN-", "-IN", "INV", "INN", "V_IN-"];
const VPOS_NAMES: &[&str] = &["V+", "VCC", "VDD", "VS+", "+VS", "V+/VCC"];
const VNEG_NAMES: &[&str] = &["V-", "VEE", "VSS", "VS-", "-VS", "GND"];

const OPAMP_DEF: &str = "\
.subckt TSPICE_OPAMP inp inn vp vn out params: aol=100k gbw=1meg rout=50
* stand-in op-amp: one pole (Aol, GBW), output clamped to the rails
G1 0 n1 inp inn 1
R1 n1 0 {aol}
C1 n1 0 {1/(6.283185307*gbw)}
B1 n2 0 V=min(max(V(n1)+(V(vp)+V(vn))/2, V(vn)), V(vp))
R2 n2 out {rout}
.ends TSPICE_OPAMP";

fn pin_num_key(n: &str) -> (u64, String) {
    (n.parse::<u64>().unwrap_or(u64::MAX), n.to_string())
}

fn opamp(p: &BundlePart, node: &NodeOf) -> Result<Built, String> {
    let named = |names: &[&str]| -> Vec<&BundlePin> {
        let mut v: Vec<&BundlePin> = p
            .pins
            .iter()
            .filter(|q| {
                let n = q.name.as_deref().unwrap_or("").trim();
                names.iter().any(|w| n.eq_ignore_ascii_case(w))
            })
            .collect();
        v.sort_by_key(|q| pin_num_key(&q.number));
        v
    };
    let plus = named(PLUS_NAMES);
    let minus = named(MINUS_NAMES);
    let mut outs: Vec<&BundlePin> = p
        .pins
        .iter()
        .filter(|q| {
            let n = q.name.as_deref().unwrap_or("").trim().to_ascii_uppercase();
            q.r#type.as_deref() == Some("output") || n == "OUT" || n == "~" || n.starts_with("OUT")
        })
        .collect();
    outs.sort_by_key(|q| pin_num_key(&q.number));
    let vp = named(VPOS_NAMES);
    let vn = named(VNEG_NAMES);
    if plus.is_empty() || plus.len() != minus.len() || plus.len() != outs.len() {
        return Err(format!(
            "cannot pair op-amp pins ({} +, {} -, {} outputs)",
            plus.len(),
            minus.len(),
            outs.len()
        ));
    }
    let (Some(vp), Some(vn)) = (vp.first(), vn.first()) else {
        return Err("op-amp supply pins (V+/V-) not found".into());
    };
    let sections = plus.len();
    let mut lines = Vec::new();
    let mut unused = Vec::new();
    for k in 0..sections {
        let suffix = if sections == 1 {
            String::new()
        } else {
            format!("_{}", (b'A' + k as u8) as char)
        };
        // An unused section (both inputs no-connect) is left out: its inputs
        // would float (LTspice warns and needs Gmin stepping).
        if plus[k].net.is_none() && minus[k].net.is_none() {
            unused.push(if sections == 1 {
                "the only section".to_string()
            } else {
                format!("section {}", (b'A' + k as u8) as char)
            });
            continue;
        }
        lines.push(format!(
            "{} {} {} {} {} {} TSPICE_OPAMP",
            elem('X', &p.reference, &suffix),
            node(plus[k]),
            node(minus[k]),
            node(vp),
            node(vn),
            node(outs[k])
        ));
    }
    Ok(Built {
        id: "opamp",
        lines,
        defs: vec![OPAMP_DEF.to_string()],
        note: format!(
            "generic op-amp{}: Aol 100 dB, GBW 1 MHz, rail-to-rail output, 50 Ohm, no slew limit or supply current{}",
            if sections > 1 {
                format!(" x{sections}")
            } else {
                String::new()
            },
            if unused.is_empty() {
                String::new()
            } else {
                format!(
                    "; {} unused (inputs not connected), left out",
                    unused.join(", ")
                )
            }
        ),
    })
}

// ---------------------------------------------------------------- ferrite bead

/// `(impedance ohms, at frequency hz)` from `600R@100MHz`, `600 ohm`, `120`.
fn bead_rating(value: &str) -> Option<(f64, f64)> {
    let v = value.trim();
    let (z, f) = match v.split_once('@') {
        Some((z, f)) => (z, Some(f)),
        None => (v, None),
    };
    let num = |s: &str| -> Option<f64> {
        let s = s.trim().to_ascii_lowercase();
        let s = s
            .trim_end_matches("ohms")
            .trim_end_matches("ohm")
            .trim_end_matches('Ω')
            .trim_end_matches("hz")
            .trim();
        // `600R` is 600 ohm (R as the decimal point/unit), `2R2` is 2.2
        let s = if let Some((a, b)) = s.split_once('r') {
            if b.is_empty() {
                a.to_string()
            } else {
                format!("{a}.{b}")
            }
        } else {
            s.to_string()
        };
        // SI here: `100MHz` is 100e6
        let (mant, mult) = match s.chars().last() {
            Some('k') => (&s[..s.len() - 1], 1e3),
            Some('m') => (&s[..s.len() - 1], 1e6),
            Some('g') => (&s[..s.len() - 1], 1e9),
            _ => (s.as_str(), 1.0),
        };
        mant.trim().parse::<f64>().ok().map(|x| x * mult)
    };
    let z = num(z)?;
    let f = match f {
        Some(f) => num(f)?,
        None => 100e6,
    };
    (z > 0.0 && f > 0.0).then_some((z, f))
}

fn ferrite(p: &BundlePart, node: &NodeOf) -> Result<Built, String> {
    if p.pins.len() != 2 {
        return Err(format!("ferrite bead with {} pins", p.pins.len()));
    }
    let mut pins: Vec<&BundlePin> = p.pins.iter().collect();
    pins.sort_by_key(|q| pin_num_key(&q.number));
    let value = p.value.as_deref().unwrap_or("");
    let (rating, known) = match bead_rating(value) {
        Some(r) => (r, true),
        None => ((100.0, 100e6), false),
    };
    let (z, f) = rating;
    let l = z / (2.0 * std::f64::consts::PI * f);
    let r = p
        .reference
        .replace(|c: char| !c.is_ascii_alphanumeric(), "_");
    let mid = format!("{r}_m");
    let (a, b) = (node(pins[0]), node(pins[1]));
    Ok(Built {
        id: "ferrite",
        lines: vec![
            format!("R{r}_dc {a} {mid} 50m"),
            format!("L{r} {mid} {b} {l:.4e}"),
            format!("R{r}_p {mid} {b} {z}"),
        ],
        defs: Vec::new(),
        note: if known {
            format!(
                "generic ferrite bead: 50 mOhm DC, {z} Ohm at {} MHz (L {:.3} uH parallel {z} Ohm)",
                f / 1e6,
                l * 1e6
            )
        } else {
            format!(
                "generic ferrite bead (rating not in the value \"{value}\", assumed 100 Ohm at 100 MHz)"
            )
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(r: &str, lib: &str, value: &str, pins: &[(&str, &str, &str, &str)]) -> BundlePart {
        BundlePart {
            reference: r.into(),
            uuid: None,
            lib_id: Some(lib.into()),
            value: Some(value.into()),
            in_scope: true,
            status: super::super::PartStatus::Unmodeled,
            locked: None,
            sim: None,
            pins: pins
                .iter()
                .map(|(num, name, ty, net)| BundlePin {
                    number: (*num).into(),
                    name: Some((*name).into()),
                    r#type: Some((*ty).into()),
                    net: Some((*net).into()),
                })
                .collect(),
            tunable: None,
            standin: None,
        }
    }

    fn node(p: &BundlePin) -> String {
        p.net.clone().unwrap_or_default()
    }

    #[test]
    fn regulator_voltages() {
        assert_eq!(regulator_vout("AMS1117-3.3"), Some(3.3));
        assert_eq!(regulator_vout("LM1117-5.0"), Some(5.0));
        assert_eq!(regulator_vout("LM7805"), Some(5.0));
        assert_eq!(regulator_vout("L78M12CDT"), Some(12.0));
        assert_eq!(regulator_vout("MCP1700-3302E"), Some(3.3));
        assert_eq!(regulator_vout("XC6206P332MR 3V3"), Some(3.3));
        assert_eq!(regulator_vout("LDO 1V8"), Some(1.8));
        assert_eq!(regulator_vout("TLV75533 3.3V"), Some(3.3));
        assert_eq!(regulator_vout("AP2112K-1.8"), Some(1.8));
        assert_eq!(regulator_vout("LM1117"), None);
    }

    #[test]
    fn classifies_parts() {
        let led = part(
            "D1",
            "Device:LED",
            "red",
            &[("1", "K", "passive", "0"), ("2", "A", "passive", "a")],
        );
        assert_eq!(classify(&led), Some("led"));
        let j = part("J1", "Connector:Conn_01x02_Pin", "x", &[]);
        assert_eq!(classify(&j), Some("remove"));
        let u = part(
            "U1",
            "Regulator_Linear:AMS1117-3.3",
            "AMS1117-3.3",
            &[
                ("1", "GND", "power_in", "0"),
                ("2", "VO", "power_out", "+3V3"),
                ("3", "VI", "power_in", "VIN"),
            ],
        );
        assert_eq!(classify(&u), Some("ldo"));
        let b = build("ldo", &u, &node).unwrap();
        assert_eq!(b.lines, vec!["XU1 VIN +3V3 0 TSPICE_LDO vout=3.3"]);
        let fb = part("FB1", "Device:FerriteBead", "600R@100MHz", &[]);
        assert_eq!(classify(&fb), Some("ferrite"));
        let x = part(
            "U9",
            "MCU:STM32",
            "STM32",
            &[("1", "PA0", "bidirectional", "a")],
        );
        assert_eq!(classify(&x), None);
    }

    #[test]
    fn led_model_hits_vf() {
        let p = part(
            "D1",
            "Device:LED",
            "green",
            &[("1", "K", "passive", "0"), ("2", "A", "passive", "a")],
        );
        let b = build("led", &p, &node).unwrap();
        assert_eq!(b.lines, vec!["D1 a 0 TSPICE_LED_210"]);
        let is: f64 = b.defs[0]
            .split("Is=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let v = 2.0 * VT_27C * (0.01 / is).ln() + 0.01 * 2.0;
        assert!((v - 2.1).abs() < 1e-3, "{v}");
    }

    #[test]
    fn dual_opamp_sections() {
        let p = part(
            "U2",
            "Amplifier_Operational:LM358",
            "LM358",
            &[
                ("1", "", "output", "oa"),
                ("2", "-", "input", "na"),
                ("3", "+", "input", "pa"),
                ("4", "V-", "power_in", "0"),
                ("5", "+", "input", "pb"),
                ("6", "-", "input", "nb"),
                ("7", "", "output", "ob"),
                ("8", "V+", "power_in", "+5V"),
            ],
        );
        assert_eq!(classify(&p), Some("opamp"));
        let b = build("opamp", &p, &node).unwrap();
        assert_eq!(
            b.lines,
            vec![
                "XU2_A pa na +5V 0 oa TSPICE_OPAMP",
                "XU2_B pb nb +5V 0 ob TSPICE_OPAMP"
            ]
        );
    }

    #[test]
    fn unused_opamp_section_is_left_out() {
        let mut p = part(
            "U2",
            "Amplifier_Operational:LM358",
            "LM358",
            &[
                ("1", "", "output", "oa"),
                ("2", "-", "input", "oa"),
                ("3", "+", "input", "pa"),
                ("4", "V-", "power_in", "0"),
                ("5", "+", "input", "-"),
                ("6", "-", "input", "-"),
                ("7", "", "output", "-"),
                ("8", "V+", "power_in", "+5V"),
            ],
        );
        for q in &mut p.pins {
            if q.net.as_deref() == Some("-") {
                q.net = None;
            }
        }
        let b = build("opamp", &p, &node).unwrap();
        assert_eq!(b.lines, vec!["XU2_A pa oa +5V 0 oa TSPICE_OPAMP"]);
        assert!(b.note.contains("section B unused"), "{}", b.note);
    }

    #[test]
    fn bead_ratings() {
        assert_eq!(bead_rating("600R@100MHz"), Some((600.0, 100e6)));
        assert_eq!(bead_rating("120 ohm @ 100MHz"), Some((120.0, 100e6)));
        assert_eq!(bead_rating("220"), Some((220.0, 100e6)));
        assert_eq!(bead_rating("BLM18"), None);
    }
}
