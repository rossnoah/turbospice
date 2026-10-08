//! Model- and instance-parameter coverage audit against
//! `crates/tspice-netlist/params.json` (the names LTspice 26.1.1 accepts,
//! each confirmed by black-box oracle runs, see `param_probe.py`).
//!
//! LTspice accepts every listed name silently: no "Ignoring unknown model
//! parameter" warning and no error. Every name must therefore either be
//! honored by turbo-spice or be accepted and ignored the same way. This test
//! walks the JSON and, for each model parameter (and alias), flag and
//! instance parameter of each device family:
//!
//! 1. elaborates a netlist whose `.model` card (or instance line) sets just
//!    that name, and requires no error and no unknown-parameter warning;
//! 2. for the families turbo-spice simulates, runs the operating point with
//!    each instance parameter set and requires no setup or "unsupported"
//!    error.

use std::collections::BTreeMap;

use serde_json::Value;
use tspice_sim::SimError;

fn json() -> Value {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tspice-netlist/params.json");
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

/// A device family: how to build a test circuit around one instance.
struct Family {
    key: &'static str,
    /// `.model` type and extra card parameters (level, required values).
    kind: &'static str,
    base: &'static str,
    /// Circuit lines; `{M}` is the model name, `{I}` the instance parameters.
    circuit: &'static str,
    /// turbo-spice simulates this family.
    sim: bool,
}

const FAMILIES: &[Family] = &[
    Family {
        key: "diode",
        kind: "D",
        base: "",
        circuit: "V1 a 0 0.7\nR1 a b 10\nD1 b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "diode2",
        kind: "D",
        base: "level=2",
        circuit: "V1 a 0 0.7\nR1 a b 10\nD1 b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "bjt",
        kind: "NPN",
        base: "",
        circuit: "Vc c 0 5\nVb bb 0 0.75\nRb bb b 1k\nQ1 c b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "vbic",
        kind: "NPN",
        base: "level=9",
        circuit: "Vc c 0 5\nVb bb 0 0.75\nRb bb b 1k\nQ1 c b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "mextram",
        kind: "NPN",
        base: "level=504",
        circuit: "Vc c 0 5\nVb bb 0 0.75\nRb bb b 1k\nQ1 c b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "jfet",
        kind: "NJF",
        base: "",
        circuit: "Vd d 0 5\nVg g 0 -0.5\nJ1 d g 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "mesfet",
        kind: "NMF",
        base: "",
        circuit: "Vd d 0 5\nVg g 0 -0.5\nZ1 d g 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "mos1",
        kind: "NMOS",
        base: "level=1",
        circuit: "Vd d 0 2\nVg g 0 2\nM1 d g 0 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "mos2",
        kind: "NMOS",
        base: "level=2",
        circuit: "Vd d 0 2\nVg g 0 2\nM1 d g 0 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "mos3",
        kind: "NMOS",
        base: "level=3",
        circuit: "Vd d 0 2\nVg g 0 2\nM1 d g 0 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "mos6",
        kind: "NMOS",
        base: "level=6",
        circuit: "Vd d 0 2\nVg g 0 2\nM1 d g 0 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "bsim1",
        kind: "NMOS",
        base: "level=4",
        circuit: "Vd d 0 2\nVg g 0 2\nM1 d g 0 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "bsim2",
        kind: "NMOS",
        base: "level=5",
        circuit: "Vd d 0 2\nVg g 0 2\nM1 d g 0 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "bsim3",
        kind: "NMOS",
        base: "level=8",
        circuit: "Vd d 0 1\nVg g 0 1\nM1 d g 0 0 {M} L=1u W=10u {I}",
        sim: true,
    },
    Family {
        key: "bsim4",
        kind: "NMOS",
        base: "level=14",
        circuit: "Vd d 0 1\nVg g 0 1\nM1 d g 0 0 {M} L=1u W=10u {I}",
        sim: true,
    },
    Family {
        key: "b3soi",
        kind: "NMOS",
        base: "level=9",
        circuit: "Vd d 0 1\nVg g 0 1\nM1 d g 0 0 {M} L=1u W=10u {I}",
        sim: true,
    },
    Family {
        key: "ekv",
        kind: "NMOS",
        base: "level=12",
        circuit: "Vd d 0 1\nVg g 0 1\nM1 d g 0 0 {M} L=1u W=10u {I}",
        sim: true,
    },
    Family {
        key: "hisimhv",
        kind: "NMOS",
        base: "level=73",
        // LTspice too rejects L=1u with the default card (negative
        // effective channel length).
        circuit: "Vd d 0 1\nVg g 0 1\nM1 d g 0 0 {M} L=3u W=20u {I}",
        sim: true,
    },
    Family {
        key: "vdmos",
        kind: "VDMOS",
        base: "",
        circuit: "Vd d 0 5\nVg g 0 4\nM1 d g 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "igbt",
        kind: "NIGBT",
        base: "",
        circuit: "Vd d 0 2\nVg g 0 10\nZ1 d g 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "sw",
        kind: "SW",
        base: "",
        circuit: "V1 a0 0 1\nR1 a0 a 1k\nVc c 0 1\nS1 a 0 c 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "sw_oneway",
        kind: "SW",
        base: "level=2 vt=0.5 vh=-0.1",
        circuit: "V1 a0 0 1\nR1 a0 a 1k\nVc c 0 1\nS1 a 0 c 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "csw",
        kind: "CSW",
        base: "",
        circuit: "V1 a0 0 1\nR1 a0 a 1k\nVc c 0 0\nRc c 0 1\nW1 a 0 Vc {M} {I}",
        sim: true,
    },
    Family {
        key: "resistor",
        kind: "R",
        base: "",
        circuit: "V1 a 0 1\nR1 a 0 {M} 1k {I}",
        sim: true,
    },
    Family {
        key: "capacitor",
        kind: "CAP",
        base: "",
        circuit: "V1 a0 0 1\nR1 a0 a 1k\nC1 a 0 {M} 1n {I}",
        sim: true,
    },
    Family {
        key: "ltra",
        kind: "LTRA",
        base: "len=1 R=0.1 L=1e-7 C=1e-11",
        circuit: "V1 a 0 1\nR1 b 0 50\nO1 a 0 b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "txl",
        kind: "TXL",
        base: "R=1 L=1e-7 G=0 C=1e-11 length=1",
        circuit: "V1 a 0 1\nR1 b 0 50\nY1 a 0 b 0 {M} {I}",
        sim: true,
    },
    Family {
        key: "urc",
        kind: "URC",
        base: "Rperl=1k Cperl=1p",
        circuit: "V1 a 0 1\nR1 b 0 1k\nU1 a b 0 {M} L=1m {I}",
        sim: true,
    },
    Family {
        key: "inductor",
        kind: "",
        base: "",
        circuit: "V1 a0 0 1\nR1 a0 a 1\nL1 a 0 1u {I}",
        sim: true,
    },
    Family {
        key: "tline",
        kind: "",
        base: "",
        circuit: "V1 a 0 1\nR1 b 0 50\nT1 a 0 b 0 Td=1n Z0=50 {I}",
        sim: true,
    },
];

/// Instance parameters whose test value makes LTspice itself fail (oracle,
/// 2026-10-07): turbo-spice must fail the same way.
const VALUE_ERRORS: &[(&str, &str, &str)] = &[
    // a Chan core needs Hc and Bs: "Missing(or zero) coercive force(Hc) for
    // non-linear inductor." / "... saturation flux density(Bs) ..."
    ("inductor", "br", "coercive force"),
    ("inductor", "bs", "coercive force"),
    ("inductor", "hc", "saturation flux density"),
];

/// Check a simulation result against [`VALUE_ERRORS`].
fn judge(key: &str, name: &str, res: Result<(), String>) -> Result<(), String> {
    let expected = VALUE_ERRORS
        .iter()
        .find(|(k, n, _)| *k == key && *n == name);
    match (res, expected) {
        (Ok(()), None) => Ok(()),
        (Err(e), Some((_, _, msg))) if e.contains(msg) => Ok(()),
        (Err(e), _) => Err(e),
        (Ok(()), Some(_)) => Err("LTspice fails on this value, turbo-spice did not".into()),
    }
}

/// Value for an instance parameter in the simulation run.
fn instance_value(name: &str) -> f64 {
    match name {
        "temp" | "t_abs" | "t_measured" | "tambient" => 27.0,
        "t_rel_gobal" | "t_rel_local" => 0.0,
        "l" | "w" => 1e-5,
        "length" | "len" => 1.0,
        _ => 1.0,
    }
}

fn netlist(f: &Family, card: &str, inst: &str) -> String {
    let c = f.circuit.replace("{M}", "mm").replace("{I}", inst);
    if f.kind.is_empty() {
        return format!("* param audit\n{c}\n.op\n.end\n");
    }
    format!(
        "* param audit\n{c}\n.model mm {}({} {card})\n.op\n.end\n",
        f.kind, f.base
    )
}

/// Elaborate; returns the problem (error or unknown-parameter warning).
fn elab(src: &str) -> Result<tspice_netlist::ElabResult, String> {
    let n = tspice_netlist::parse_str(src, "t.cir");
    let r = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default())
        .map_err(|e| format!("elaboration failed: {e}"))?;
    for d in &r.diagnostics {
        let m = d.message.to_ascii_lowercase();
        if m.contains("unknown") || d.severity == tspice_netlist::Severity::Error {
            return Err(d.message.clone());
        }
    }
    Ok(r)
}

fn simulate(r: &tspice_netlist::ElabResult) -> Result<(), String> {
    match tspice_sim::simulate_plan(&r.circuits, &Default::default()) {
        Ok(_) => Ok(()),
        Err(e) => match e.inner() {
            SimError::Setup(_) | SimError::Unsupported(_) => Err(e.to_string()),
            // a default value that does not converge on its own is not a
            // parameter-acceptance problem
            _ => Ok(()),
        },
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

#[test]
fn every_accepted_parameter_is_accepted() {
    let j = json();
    let families = j["families"].as_object().unwrap();
    let mut problems: BTreeMap<String, String> = BTreeMap::new();
    let mut counts = (0usize, 0usize, 0usize);
    for f in FAMILIES {
        let fam = families
            .get(f.key)
            .unwrap_or_else(|| panic!("{} not in params.json", f.key));
        // baseline must work
        let base = netlist(f, "", "");
        match elab(&base) {
            Ok(r) if f.sim => {
                if let Err(e) = simulate(&r) {
                    problems.insert(format!("{} baseline", f.key), e);
                }
            }
            Ok(_) => {}
            Err(e) => {
                problems.insert(format!("{} baseline", f.key), e);
            }
        }
        let model_names = fam["params"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(strings)
            .map(|n| format!("{n}=1"));
        let flags = strings(&fam["flags"]);
        counts.1 += flags.len();
        for card in model_names.chain(flags) {
            counts.0 += 1;
            if let Err(e) = elab(&netlist(f, &card, "")) {
                problems.insert(format!("{} model {card}", f.key), e);
            }
        }
        for name in strings(&fam["instance"]) {
            counts.2 += 1;
            let inst = format!("{name}={}", instance_value(&name));
            match elab(&netlist(f, "", &inst)) {
                Err(e) => {
                    problems.insert(format!("{} instance {name}", f.key), e);
                }
                Ok(r) => {
                    if f.sim
                        && let Err(e) = judge(f.key, &name, simulate(&r))
                    {
                        problems.insert(format!("{} instance {name} (sim)", f.key), e);
                    }
                }
            }
        }
    }
    eprintln!(
        "{} model names elaborated ({} of them flags), {} instance names",
        counts.0, counts.1, counts.2
    );
    let list: Vec<String> = problems.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    assert!(
        list.is_empty(),
        "{} problems:\n{}",
        list.len(),
        list.join("\n")
    );
}
