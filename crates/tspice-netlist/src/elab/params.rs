//! Model-parameter validation and alias normalization using the keyword
//! tables in `param_tables.rs` (generated from `params.json`, whose every
//! name was confirmed against LTspice by black-box runs).

use super::param_tables::{DEVICES, DeviceTable, OPTIONS, OptKind};

fn table(name: &str) -> Option<&'static DeviceTable> {
    DEVICES.iter().find(|t| t.name == name)
}

/// Device tables that apply to a model `kind` at `level`.
/// `Ok(None)` = no table known (no validation); `Err` = invalid level.
pub(crate) fn tables_for(
    kind: &str,
    level: Option<f64>,
) -> Result<Option<Vec<&'static DeviceTable>>, String> {
    let lvl = level.map(|l| l.round() as i64);
    let names: Vec<&str> = match kind {
        // the oxide-tunnelling `level=2` diode takes its own parameter set
        "d" => match lvl {
            Some(2) => vec!["diode2"],
            _ => vec!["diode"],
        },
        "npn" | "pnp" | "lpnp" | "lnpn" => match lvl {
            Some(9) | Some(4) => vec!["vbic"],
            Some(504) | Some(2) => vec!["mextram"],
            _ => vec!["bjt"],
        },
        "njf" | "pjf" => vec!["jfet"],
        "nmf" | "pmf" => vec!["mesfet"],
        "nmos" | "pmos" => {
            vec![match lvl.unwrap_or(1) {
                1 => "mos1",
                2 => "mos2",
                3 => "mos3",
                4 => "bsim1",
                5 => "bsim2",
                6 => "mos6",
                7 | 8 | 49 => "bsim3",
                9 => "b3soi",
                12 | 44 | 55 => "ekv",
                14 | 54 => "bsim4",
                73 => "hisimhv",
                _ => return Err("Invalid level parameter.".into()),
            }]
        }
        "vdmos" | "nvdmos" | "pvdmos" => vec!["vdmos"],
        "nigbt" | "pigbt" => vec!["igbt"],
        "sw" | "vswitch" => match lvl {
            Some(2) => vec!["sw_oneway"],
            _ => vec!["sw"],
        },
        "csw" | "iswitch" => vec!["csw"],
        "r" | "res" => vec!["resistor"],
        "c" | "cap" => vec!["capacitor"],
        "ltra" => vec!["ltra"],
        "urc" => vec!["urc"],
        "txl" => vec!["txl"],
        "cpl" => vec!["cpl"],
        _ => return Ok(None),
    };
    Ok(Some(names.into_iter().filter_map(table).collect()))
}

/// Parameters every device accepts (the per-family names are in the tables).
const GENERIC: &[&str] = &["level"];

/// Canonical name for `key` (which may be an alias), or `None` if unknown.
pub(crate) fn canonical(tables: &[&'static DeviceTable], key: &str) -> Option<&'static str> {
    for t in tables {
        for (name, aliases) in t.params {
            if *name == key || aliases.contains(&key) {
                return Some(name);
            }
        }
        if let Some(f) = t.flags.iter().find(|f| **f == key) {
            return Some(f);
        }
    }
    GENERIC.iter().find(|g| **g == key).copied()
}

/// All known model type keywords.
pub(crate) fn is_model_type(kind: &str) -> bool {
    matches!(
        kind,
        "c" | "cap"
            | "cpl"
            | "csw"
            | "iswitch"
            | "d"
            | "lnpn"
            | "lpnp"
            | "ltra"
            | "nigbt"
            | "njf"
            | "nmf"
            | "nmos"
            | "npn"
            | "nvdmos"
            | "pigbt"
            | "pjf"
            | "pmf"
            | "pmos"
            | "pnp"
            | "pvdmos"
            | "r"
            | "res"
            | "sw"
            | "vswitch"
            | "txl"
            | "urc"
            | "vdmos"
    )
}

/// Kind of an `.options` keyword, `None` if LTspice rejects it.
pub(crate) fn option_kind(name: &str) -> Option<OptKind> {
    OPTIONS.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_and_levels() {
        let t = tables_for("npn", None).unwrap().unwrap();
        assert_eq!(canonical(&t, "vaf"), Some("vaf"));
        assert_eq!(canonical(&t, "va"), Some("vaf"));
        assert_eq!(canonical(&t, "bf"), Some("bf"));
        assert_eq!(canonical(&t, "noiseless"), Some("noiseless"));
        assert_eq!(canonical(&t, "zzbogus"), None);
        let d = tables_for("d", None).unwrap().unwrap();
        assert_eq!(canonical(&d, "cj"), Some("cjo"));
        assert_eq!(canonical(&d, "tox"), None);
        let d2 = tables_for("d", Some(2.0)).unwrap().unwrap();
        assert_eq!(canonical(&d2, "tox"), Some("tox"));
        assert_eq!(canonical(&d, "ron"), Some("ron"));
        assert!(tables_for("nmos", Some(10.0)).is_err());
        assert!(tables_for("nmos", Some(14.0)).unwrap().is_some());
        assert_eq!(tables_for("whatever", None).unwrap().map(|v| v.len()), None);
        assert_eq!(option_kind("reltol"), Some(OptKind::Number));
        assert_eq!(option_kind("noopiter"), Some(OptKind::Flag));
        assert_eq!(option_kind("maxclocks"), None);
        assert_eq!(option_kind("foo"), None);
    }
}
