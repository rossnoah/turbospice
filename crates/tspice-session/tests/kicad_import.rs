//! `tspice kicad import`: hand-off bundles built from our own KiCad designs
//! (see `tests/data/kicad/README.md`) turned into a DUT subcircuit and a
//! testbench, then simulated.

use std::path::{Path, PathBuf};

use tspice_session::kicad::{self, ImportOptions, ImportResult, ImportStatus, PortRole};
use tspice_session::pipeline::{self, RunControl, RunOptions, RunOutput, RunStatus};
use tspice_session::{Dialect, SessionConfig};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/kicad")
}

/// A scratch copy of the fixture folder `sub` (the importer writes next to the bundle).
fn scratch(name: &str, sub: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tspice-kicad-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for e in std::fs::read_dir(data().join(sub)).unwrap().flatten() {
        std::fs::copy(e.path(), d.join(e.file_name())).unwrap();
    }
    d
}

fn cfg() -> SessionConfig {
    SessionConfig::builtin_only()
}

fn import(bundle: &Path, opts: &ImportOptions) -> ImportResult {
    kicad::import(bundle, opts, &cfg()).expect("import")
}

fn run(path: &Path) -> RunOutput {
    let c = cfg();
    let lib = c.symbol_library();
    let out = pipeline::run(
        path,
        None,
        &c,
        &lib,
        &RunOptions::default(),
        &RunControl::default(),
    );
    assert_eq!(
        out.summary.status,
        RunStatus::Ok,
        "{:#?}",
        out.summary.diagnostics
    );
    out
}

/// Operating-point value of a vector (the .op analysis, or a .tran's initial point).
fn op(out: &RunOutput, name: &str) -> f64 {
    for ds in [&out.op, &out.main].into_iter().flatten() {
        if let Some(i) = ds.var_index(name) {
            return ds.runs[0].columns.real(i)[0];
        }
    }
    panic!("no vector {name}");
}

fn port<'a>(r: &'a ImportResult, net: &str) -> &'a kicad::PortOut {
    r.ports
        .iter()
        .find(|p| p.net == net)
        .unwrap_or_else(|| panic!("no port {net}: {:#?}", r.ports))
}

#[test]
fn ldo_block_selection() {
    let d = scratch("ldo-block", "ldo");
    let r = import(&d.join("block.json"), &ImportOptions::default());
    assert!(r.ok, "{:#?}", r.diagnostics);
    assert_eq!(r.status, ImportStatus::Ok);
    assert!(r.testbench_written);

    // ports: /VIN from the bundle, +3V3 inferred (driven by U1 inside), ground
    let vin = port(&r, "/VIN");
    assert_eq!(vin.role, PortRole::Supply);
    assert_eq!(vin.origin, "bundle");
    assert_eq!(vin.drive.as_deref(), Some("DC 5"));
    assert_eq!(vin.series_r.as_deref(), Some("10m"));
    let out = port(&r, "+3V3");
    assert_eq!(out.role, PortRole::Output);
    assert_eq!(out.origin, "inferred");
    assert_eq!(out.vector.as_deref(), Some("V(+3v3)"));
    let gnd = port(&r, "GND");
    assert_eq!(gnd.role, PortRole::Ground);
    assert!(!gnd.pin);

    // tunables named after the refs, with KiCad's original text
    let params: Vec<(&str, &str)> = r
        .tunables
        .iter()
        .map(|t| (t.param.as_str(), t.original.as_str()))
        .collect();
    assert_eq!(params, vec![("C2", "22u"), ("R3", "1.5k")]);
    // stand-ins
    let si: Vec<(&str, &str)> = r
        .standins
        .iter()
        .map(|s| (s.reference.as_str(), s.standin.as_str()))
        .collect();
    assert_eq!(si, vec![("D1", "led"), ("U1", "ldo")]);
    assert!(r.stubbed.is_empty());

    let dut = std::fs::read_to_string(&r.dut).unwrap();
    assert!(
        dut.contains(".subckt DUT /VIN +3V3 params: C2=22u R3=1.5k\n"),
        "{dut}"
    );
    assert!(dut.contains("R3 +3V3 /LED_A {R3}\n"), "{dut}");
    assert!(dut.contains("C2 +3V3 0 {C2}\n"), "{dut}");
    assert!(
        dut.contains("XU1 /VIN +3V3 0 TSPICE_LDO vout=3.3\n"),
        "{dut}"
    );
    // out-of-scope parts are not in the DUT
    assert!(!dut.contains("R4 ") && !dut.contains("C1 "), "{dut}");
    let tb = std::fs::read_to_string(&r.testbench).unwrap();
    assert!(tb.starts_with("* tspice-handoff ldo-block\n"));
    assert!(tb.contains("\n.include dut.sub\n"));
    assert!(
        tb.contains("\nXdut /VIN +3V3 DUT C2={C2} R3={R3}\n"),
        "{tb}"
    );
    assert!(tb.contains("\n.tran 2m\n"));

    // the link file maps elements back to KiCad
    let link: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&r.link).unwrap()).unwrap();
    assert_eq!(link["format"], "tspice.kicad-link/1");
    assert_eq!(link["parts"]["R3"]["ref"], "R3");
    assert_eq!(link["parts"]["R3"]["param"], "R3");
    assert_eq!(link["parts"]["XU1"]["standin"], "ldo");
    assert_eq!(link["nets"]["/LED_A"], "/LED_A");

    // simulate: the LDO regulates and the LED conducts
    let out = run(&r.testbench);
    let v = op(&out, "V(+3v3)");
    assert!((v - 3.3).abs() < 1e-3, "V(+3v3) = {v}");
    let vled = op(&out, "V(xdut:/led_a)");
    assert!(vled > 1.6 && vled < 1.9, "LED anode {vled}");
    let i = op(&out, "I(xdut:d1)");
    assert!(((3.3 - vled) / 1.5e3 - i).abs() < 1e-6, "LED current {i}");
}

#[test]
fn ldo_design_scope_removes_the_connector() {
    let d = scratch("ldo-design", "ldo");
    let r = import(&d.join("design.json"), &ImportOptions::default());
    assert!(r.ok, "{:#?}", r.diagnostics);
    // J1 removed: VBUS (its net) becomes a 5 V supply port by name
    let vbus = port(&r, "VBUS");
    assert_eq!(vbus.role, PortRole::Supply);
    assert_eq!(vbus.drive.as_deref(), Some("DC 5"));
    let ids: Vec<&str> = r.standins.iter().map(|s| s.standin.as_str()).collect();
    for want in ["led", "ferrite", "remove", "ldo"] {
        assert!(ids.contains(&want), "{ids:?}");
    }
    assert_eq!(r.tunables.len(), 6);
    let r5 = r.tunables.iter().find(|t| t.param == "R5").unwrap();
    assert_eq!(r5.original, "1M");
    assert_eq!(r5.spice_value, "1Meg");
    assert_eq!(r5.value, 1e6);
    let out = run(&r.testbench);
    assert!((op(&out, "V(xdut:+3v3)") - 3.3).abs() < 1e-3);
    // the 4.7k / 1Meg divider
    let f = op(&out, "V(xdut:/filt)");
    assert!((f - 3.3 * 1e6 / (1e6 + 4.7e3)).abs() < 1e-3, "{f}");
}

#[test]
fn amp_design_gets_its_supply_and_opamp() {
    let d = scratch("amp-design", "amp");
    let r = import(&d.join("design.json"), &ImportOptions::default());
    assert!(r.ok, "{:#?}", r.diagnostics);
    // +5V is a power net with no source in the design: a supply port
    let p5 = port(&r, "+5V");
    assert_eq!(p5.role, PortRole::Supply);
    assert_eq!(p5.drive.as_deref(), Some("DC 5"));
    let u1 = &r.standins[0];
    assert_eq!(u1.standin, "opamp");
    assert_eq!(u1.elements, vec!["XU1_A", "XU1_B"]);
    let dut = std::fs::read_to_string(&r.dut).unwrap();
    // modeled parts keep KiCad's lines and models
    assert!(dut.contains(".model __D2 D is=4n rs=0.6 n=1.9\n"), "{dut}");
    assert!(dut.contains("D2 /OUT +5V __D2\n"), "{dut}");
    assert!(dut.contains("V1 /SIG 0 DC 1\n"), "{dut}");
    let out = run(&r.testbench);
    let vo = op(&out, "V(xdut:/out)");
    assert!((vo - 2.0).abs() < 1e-3, "gain-of-2 output {vo}");
}

#[test]
fn amp_selection_with_explicit_input() {
    let d = scratch("amp-sel", "amp");
    let r = import(&d.join("selection.json"), &ImportOptions::default());
    assert!(r.ok, "{:#?}", r.diagnostics);
    let inp = port(&r, "/IN");
    assert_eq!((inp.role, inp.origin.as_str()), (PortRole::Input, "bundle"));
    // rail voltage from the bundle's nets[].rail
    let p5 = port(&r, "+5V");
    assert_eq!(p5.role, PortRole::Supply);
    assert!(p5.why.contains("5 V"), "{}", p5.why);
    // /OUT reaches D2 outside: an output port driven inside
    assert_eq!(port(&r, "/OUT").role, PortRole::Output);
    // no analysis anywhere: .op
    assert_eq!(r.analyses, vec![".op"]);
    let out = run(&r.testbench);
    assert!((op(&out, "V(/out)") - 2.0).abs() < 1e-3);
}

#[test]
fn testbench_is_created_once() {
    let d = scratch("once", "ldo");
    let b = d.join("block.json");
    let r = import(&b, &ImportOptions::default());
    let tb = r.testbench.clone();
    let mine = std::fs::read_to_string(&tb).unwrap() + "* my edit\n";
    std::fs::write(&tb, &mine).unwrap();
    // re-import: dut.sub regenerated, testbench kept, nothing stale
    std::fs::remove_file(&r.dut).unwrap();
    let r2 = import(&b, &ImportOptions::default());
    assert!(!r2.testbench_written);
    assert!(r2.dut.is_file());
    assert_eq!(std::fs::read_to_string(&tb).unwrap(), mine);
    assert!(!r2.diagnostics.iter().any(|d| d.code == "testbench-stale"));
    // ports change (selection grows to include C1 and FB1): warn, keep the file
    let mut bundle: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&b).unwrap()).unwrap();
    for p in bundle["parts"].as_array_mut().unwrap() {
        if p["ref"] == "C1" || p["ref"] == "FB1" {
            p["in_scope"] = true.into();
        }
    }
    bundle["ports"] = serde_json::json!([]);
    std::fs::write(&b, bundle.to_string()).unwrap();
    let r3 = import(&b, &ImportOptions::default());
    assert!(
        r3.diagnostics.iter().any(|d| d.code == "testbench-stale"),
        "{:#?}",
        r3.diagnostics
    );
    assert_eq!(std::fs::read_to_string(&tb).unwrap(), mine);
    // the new cut: VBUS (outside J1) is a supply by name
    assert_eq!(port(&r3, "VBUS").role, PortRole::Supply);
    let r4 = import(
        &b,
        &ImportOptions {
            refresh_testbench: true,
            ..Default::default()
        },
    );
    assert!(r4.testbench_written);
    assert!(!std::fs::read_to_string(&tb).unwrap().contains("my edit"));
    assert!((op(&run(&tb), "V(+3v3)") - 3.3).abs() < 1e-3);
}

#[test]
fn without_standins_parts_are_left_open() {
    let d = scratch("nostandins", "ldo");
    let r = import(
        &d.join("block.json"),
        &ImportOptions {
            standins: false,
            ..Default::default()
        },
    );
    let open: Vec<&str> = r.stubbed.iter().map(|s| s.reference.as_str()).collect();
    assert_eq!(open, vec!["D1", "U1"]);
    assert!(r.standins.is_empty());
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.code == "stubbed-part" && d.message.contains("U1"))
    );
}

/// A bundle written by hand: an XSPICE part, a stand-in request, an
/// unknown supply and nets that differ only in case.
fn inline_bundle(spice: &str, parts: serde_json::Value, ports: serde_json::Value) -> String {
    serde_json::json!({
        "format": "tspice.kicad-handoff/1",
        "id": "inline",
        "source": {"tool": "cathode", "project": "/p", "scope": "selection", "scope_label": "test"},
        "spice": {"dialect": "kicad-ngspice", "text": spice},
        "parts": parts,
        "nets": [],
        "ports": ports,
        "analyses": [".op"]
    })
    .to_string()
}

fn pin(num: &str, name: &str, ty: &str, net: &str) -> serde_json::Value {
    serde_json::json!({"number": num, "name": name, "type": ty, "net": net})
}

#[test]
fn xspice_parts_and_requested_standins() {
    let d = scratch("xspice", "ldo");
    let spice = ".title KiCad schematic\n.model buf1 d_buffer\nA1 [IN] [OUT] buf1\nR1 OUT GND 1k\nR2 VCC IN 10k\nU2 __U2\n.end\n";
    let parts = serde_json::json!([
        {"ref": "A1", "in_scope": true, "status": "unsupported", "lib_id": "Simulation_SPICE:BUF",
         "pins": [pin("1", "IN", "input", "IN"), pin("2", "OUT", "output", "OUT")]},
        {"ref": "R1", "in_scope": true, "status": "inferred", "value": "1k",
         "pins": [pin("1", "", "passive", "OUT"), pin("2", "", "passive", "GND")]},
        {"ref": "R2", "in_scope": true, "status": "inferred", "value": "10k",
         "pins": [pin("1", "", "passive", "VCC"), pin("2", "", "passive", "IN")]},
        {"ref": "U2", "in_scope": true, "status": "unmodeled", "lib_id": "Custom:MyReg", "value": "REG 3V3",
         "standin": "ldo",
         "pins": [pin("1", "IN", "power_in", "VCC"), pin("2", "OUT", "power_out", "IN"), pin("3", "GND", "power_in", "GND")]}
    ]);
    let b = d.join("x.json");
    std::fs::write(
        &b,
        inline_bundle(
            spice,
            parts,
            serde_json::json!([{"net": "VCC", "role": "supply", "drive": "DC 5"}]),
        ),
    )
    .unwrap();
    let r = import(&b, &ImportOptions::default());
    assert!(r.ok, "{:#?}", r.diagnostics);
    assert_eq!(r.stubbed.len(), 1);
    assert_eq!(r.stubbed[0].reference, "A1");
    assert!(
        r.stubbed[0].reason.contains("XSPICE"),
        "{}",
        r.stubbed[0].reason
    );
    assert_eq!(r.standins[0].reference, "U2");
    assert_eq!(r.standins[0].standin, "ldo");
    let dut = std::fs::read_to_string(&r.dut).unwrap();
    assert!(!dut.contains("d_buffer"), "{dut}");
    assert!(dut.contains("XU2 VCC IN 0 TSPICE_LDO vout=3.3"), "{dut}");
    let out = run(&r.testbench);
    assert!((op(&out, "V(xdut:in)") - 3.3).abs() < 1e-3);
}

#[test]
fn bundle_errors() {
    let d = scratch("errors", "ldo");
    // case collision and an unknown supply voltage
    let spice = ".title KiCad schematic\nR1 /a /A 1k\nR2 VDD /a 1k\n.end\n";
    let parts = serde_json::json!([
        {"ref": "R1", "in_scope": true, "status": "inferred",
         "pins": [pin("1", "", "passive", "/a"), pin("2", "", "passive", "/A")]},
        {"ref": "R2", "in_scope": true, "status": "inferred",
         "pins": [pin("1", "", "passive", "VDD"), pin("2", "", "passive", "/a")]}
    ]);
    let b = d.join("bad.json");
    std::fs::write(&b, inline_bundle(spice, parts, serde_json::json!([]))).unwrap();
    let r = import(&b, &ImportOptions::default());
    assert!(!r.ok);
    assert_eq!(r.status, ImportStatus::Invalid);
    let codes: Vec<&str> = r
        .diagnostics
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code.as_str())
        .collect();
    assert!(codes.contains(&"net-case-collision"), "{codes:?}");
    assert!(codes.contains(&"port-voltage-unknown"), "{codes:?}");

    // a future major version is refused
    let v2 = d.join("v2.json");
    std::fs::write(
        &v2,
        std::fs::read_to_string(d.join("block.json"))
            .unwrap()
            .replace("tspice.kicad-handoff/1", "tspice.kicad-handoff/2"),
    )
    .unwrap();
    assert!(matches!(
        kicad::import(&v2, &ImportOptions::default(), &cfg()),
        Err(kicad::ImportError::Bundle(_))
    ));
    // a missing SPICE file is an I/O error
    std::fs::remove_file(d.join("kicad.cir")).unwrap();
    assert!(matches!(
        kicad::import(&d.join("block.json"), &ImportOptions::default(), &cfg()),
        Err(kicad::ImportError::Io { .. })
    ));
}

#[test]
fn raw_kicad_export_reports_unmodeled_parts() {
    let p = data().join("ldo/kicad.cir");
    let c = cfg();
    let lib = c.symbol_library();
    let diags = pipeline::check(&p, None, &c, &lib).unwrap();
    let unmodeled: Vec<&str> = diags
        .iter()
        .filter(|d| d.code == "unmodeled-part")
        .filter_map(|d| d.element.as_deref())
        .collect();
    assert_eq!(unmodeled, vec!["D1", "J1", "U1", "FB1"]);
    assert!(pipeline::has_unsupported_kicad(&diags));
    let first = diags.iter().find(|d| d.code == "unmodeled-part").unwrap();
    assert_eq!(first.line, Some(2));
    assert_eq!(first.source.as_deref(), Some("D1 __D1"));
    // forcing the LTspice dialect skips the lowering
    let mut lt = cfg();
    lt.dialect = Dialect::Ltspice;
    let diags = pipeline::check(&p, None, &lt, &lib).unwrap();
    assert!(!diags.iter().any(|d| d.code == "unmodeled-part"));
    // a run stops as unsupported
    let out = pipeline::run(
        &p,
        Some(&std::fs::read_to_string(&p).unwrap()),
        &c,
        &lib,
        &RunOptions {
            write_files: false,
            ..Default::default()
        },
        &RunControl::default(),
    );
    assert_eq!(out.summary.status, RunStatus::Unsupported);
}

#[test]
fn formats_list() {
    let f = kicad::formats();
    assert_eq!(f.handoff, vec!["tspice.kicad-handoff/1"]);
    assert!(f.standins.contains(&"ldo".to_string()));
}
