//! KiCad / Cathode hand-off: `tspice kicad import`.
//!
//! A hand-off bundle (`tspice.kicad-handoff/1`, see
//! `docs/integration/schemas/kicad-handoff-1.json`) carries KiCad's own SPICE
//! export of a design plus its connectivity, the parts in scope and the
//! ports. [`import`] turns it into three files:
//!
//! - `dut.sub`: the in-scope circuit as `.subckt DUT <ports> params: <tunables>`,
//!   with every simple R/C/L value turned into a parameter named after its
//!   reference, generic stand-ins for unmodeled parts ([`standins`]) and the
//!   models and includes it needs. Regenerated on every import.
//! - `testbench.cir`: instantiates the DUT as `Xdut`, drives its ports and
//!   holds the analyses. Written once; the user and agents own it after that.
//! - `testbench.tspice-link.json`: the map back to KiCad (refs, UUIDs,
//!   original values, net names).
//!
//! The design is in `docs/integration/CATHODE.md`; what the Cathode side calls
//! is in `docs/integration/CATHODE-SLICE-1.md`.

pub mod standins;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tspice_netlist::kicad::{self, Dialect, LowerOptions};

use crate::config::SessionConfig;
use crate::diag::{Diagnostic, Severity};

/// Bundle format this build reads.
pub const HANDOFF_FORMAT: &str = "tspice.kicad-handoff/1";
/// Back-annotation format (written by a later slice; listed for discovery).
pub const BACKANNO_FORMAT: &str = "tspice.backanno/1";
/// Link file format written next to the testbench.
pub const LINK_FORMAT: &str = "tspice.kicad-link/1";
/// Import result format (`tspice --json kicad import`, MCP `import_kicad`).
pub const IMPORT_RESULT_FORMAT: &str = "tspice.kicad-import/1";

/// Name of the generated subcircuit.
pub const DUT_NAME: &str = "DUT";
/// Instance name of the DUT in the testbench.
pub const DUT_INSTANCE: &str = "Xdut";
/// The pin a DUT without ports gets: LTspice rejects a `.subckt` with no
/// pins, so the testbench ties this unused pin to node 0.
pub const DUT_TIE_PIN: &str = "tspice_tie";

// ---------------------------------------------------------------- bundle

/// A hand-off bundle (`tspice.kicad-handoff/1`). Unknown fields are ignored.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Bundle {
    pub format: String,
    pub id: String,
    pub source: BundleSource,
    pub spice: BundleSpice,
    pub parts: Vec<BundlePart>,
    pub nets: Vec<BundleNet>,
    pub ports: Vec<BundlePort>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub analyses: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub directives: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundleSource {
    /// `cathode` or `kicad`.
    pub tool: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_version: Option<String>,
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schematic: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// `design`, `sheet`, `block` or `selection`.
    pub scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundleSpice {
    /// Always `kicad-ngspice`.
    pub dialect: String,
    /// KiCad's SPICE export; relative paths are relative to the bundle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The export inline (alternative to `path`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PartStatus {
    Inferred,
    Modeled,
    Unmodeled,
    Unsupported,
    Excluded,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundlePart {
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lib_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub in_scope: bool,
    pub status: PartStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sim: Option<SimFields>,
    pub pins: Vec<BundlePin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunable: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standin: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SimFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pins: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundlePin {
    pub number: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// KiCad electrical type (`input`, `output`, `passive`, `power_out`, ...).
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// SPICE net name; `None` for a no-connect.
    pub net: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum NetKind {
    Ground,
    Power,
    Signal,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundleNet {
    pub kicad: String,
    pub spice: String,
    pub kind: NetKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rail: Option<Rail>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Rail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voltage: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_current: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum PortRole {
    Ground,
    Supply,
    Input,
    Output,
    Bidir,
}

impl PortRole {
    pub fn name(self) -> &'static str {
        match self {
            PortRole::Ground => "ground",
            PortRole::Supply => "supply",
            PortRole::Input => "input",
            PortRole::Output => "output",
            PortRole::Bidir => "bidir",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundlePort {
    pub net: String,
    pub role: PortRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_r: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load: Option<String>,
}

// ---------------------------------------------------------------- results

/// Overall outcome of an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ImportStatus {
    /// Files written and the testbench checks clean (warnings allowed).
    Ok,
    /// Files written, but the testbench has errors.
    Invalid,
    /// Files written, but constructs the simulator does not support remain.
    Unsupported,
}

/// One DUT port as generated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PortOut {
    /// SPICE net name.
    pub net: String,
    /// KiCad net name.
    pub kicad: String,
    pub role: PortRole,
    /// Whether the net is a pin of the DUT subcircuit (ground is node 0, not a pin).
    pub pin: bool,
    /// `bundle` (from the bundle's `ports`) or `inferred`.
    pub origin: String,
    pub why: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_r: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load: Option<String>,
    /// The vector to read in results, e.g. `V(+3v3)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vector: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StandinUse {
    #[serde(rename = "ref")]
    pub reference: String,
    pub standin: String,
    pub note: String,
    /// Element names generated for it in `dut.sub`.
    pub elements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Stub {
    #[serde(rename = "ref")]
    pub reference: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Tunable {
    /// The `.subckt DUT` parameter (the reference).
    pub param: String,
    #[serde(rename = "ref")]
    pub reference: String,
    /// The element in `dut.sub`.
    pub element: String,
    /// KiCad's Value text (SI notation).
    pub original: String,
    /// The value as KiCad exported it (SPICE notation, e.g. `1Meg`).
    pub spice_value: String,
    /// The numeric value.
    pub value: f64,
    /// Where the value lives in KiCad (`Value`, `Sim.Params:<key>`).
    pub field: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct NetMap {
    pub kicad: String,
    pub spice: String,
    /// The vector in testbench results: `V(net)` for ports, `V(xdut:net)`
    /// inside the DUT, absent for ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vector: Option<String>,
}

/// What [`import`] did (`tspice.kicad-import/1`).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ImportResult {
    pub format: String,
    pub ok: bool,
    pub status: ImportStatus,
    pub handoff_id: String,
    pub dut: PathBuf,
    pub testbench: PathBuf,
    pub link: PathBuf,
    /// Whether testbench.cir was (re)written by this import.
    pub testbench_written: bool,
    pub subckt: String,
    pub instance: String,
    pub ports: Vec<PortOut>,
    pub standins: Vec<StandinUse>,
    pub stubbed: Vec<Stub>,
    pub tunables: Vec<Tunable>,
    pub nets: Vec<NetMap>,
    /// Analyses in a newly written testbench.
    pub analyses: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Link file written beside the testbench (`tspice.kicad-link/1`).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LinkFile {
    pub format: String,
    pub handoff_id: String,
    pub bundle: PathBuf,
    pub dut: PathBuf,
    pub testbench: PathBuf,
    pub source: BundleSource,
    pub subckt: String,
    pub instance: String,
    pub ports: Vec<PortOut>,
    /// DUT element name -> the KiCad part it came from.
    pub parts: BTreeMap<String, LinkPart>,
    /// Tunable parameters, as in the import result.
    pub tunables: Vec<Tunable>,
    /// SPICE net name -> KiCad net name.
    pub nets: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LinkPart {
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunable: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standin: Option<String>,
}

/// The formats this build reads and writes (`tspice kicad formats`).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Formats {
    pub handoff: Vec<String>,
    pub backanno: Vec<String>,
    pub link: Vec<String>,
    pub import_result: Vec<String>,
    pub standins: Vec<String>,
    pub version: String,
}

pub fn formats() -> Formats {
    Formats {
        handoff: vec![HANDOFF_FORMAT.into()],
        backanno: Vec::new(),
        link: vec![LINK_FORMAT.into()],
        import_result: vec![IMPORT_RESULT_FORMAT.into()],
        standins: standins::STANDIN_IDS
            .iter()
            .map(|s| s.to_string())
            .collect(),
        version: env!("CARGO_PKG_VERSION").into(),
    }
}

/// Import options.
#[derive(Debug, Clone)]
pub struct ImportOptions {
    /// Folder for the generated files (default: the bundle's).
    pub out_dir: Option<PathBuf>,
    /// Use stand-ins for unmodeled parts (otherwise every one is a stub).
    pub standins: bool,
    /// Rewrite testbench.cir even when it exists.
    pub refresh_testbench: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        ImportOptions {
            out_dir: None,
            standins: true,
            refresh_testbench: false,
        }
    }
}

/// Why an import could not produce files.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid bundle: {0}")]
    Bundle(String),
}

fn io_err(path: &Path) -> impl FnOnce(std::io::Error) -> ImportError + '_ {
    move |source| ImportError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Parse a bundle, checking its format and major version.
pub fn parse_bundle(text: &str) -> Result<Bundle, ImportError> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| ImportError::Bundle(e.to_string()))?;
    let format = v.get("format").and_then(|f| f.as_str()).unwrap_or("");
    let Some(ver) = format.strip_prefix("tspice.kicad-handoff/") else {
        return Err(ImportError::Bundle(format!(
            "format is {format:?}, expected \"{HANDOFF_FORMAT}\""
        )));
    };
    if ver.split('.').next() != Some("1") {
        return Err(ImportError::Bundle(format!(
            "unsupported bundle version {ver:?}: this build reads \"{HANDOFF_FORMAT}\""
        )));
    }
    let b: Bundle = serde_json::from_value(v).map_err(|e| ImportError::Bundle(e.to_string()))?;
    if b.spice.path.is_none() && b.spice.text.is_none() {
        return Err(ImportError::Bundle(
            "spice needs `path` or `text` (KiCad's SPICE export)".into(),
        ));
    }
    Ok(b)
}

/// Read a bundle file and import it.
pub fn import(
    bundle_path: &Path,
    opts: &ImportOptions,
    config: &SessionConfig,
) -> Result<ImportResult, ImportError> {
    let bundle_path = std::path::absolute(bundle_path).unwrap_or_else(|_| bundle_path.into());
    let text = std::fs::read_to_string(&bundle_path).map_err(io_err(&bundle_path))?;
    let bundle = parse_bundle(&text)?;
    let dir = bundle_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    import_bundle(&bundle, &bundle_path, &dir, opts, config)
}

// ---------------------------------------------------------------- helpers

/// Last path component of a KiCad net name (`/sub/GND` -> `GND`).
fn last_component(net: &str) -> &str {
    net.rsplit('/').next().unwrap_or(net)
}

/// Whether a net name means ground (`GND`, `0`, `/sheet/GND`, any case).
pub fn is_ground_name(net: &str) -> bool {
    let l = last_component(net);
    l.eq_ignore_ascii_case("gnd") || l == "0" || net == "0"
}

/// Supply voltage implied by a rail name: `+3V3` 3.3, `+5V` 5, `-12V` -12,
/// `VCC_1V8` 1.8, `VBUS` 5. `None` when the name says nothing. Names such as
/// `VBUS_DET` or `VCC_EN` say nothing: they are usually signals.
pub fn rail_voltage_from_name(net: &str) -> Option<f64> {
    let n = last_component(net).trim();
    let up = n.to_ascii_uppercase();
    if up == "VBUS" || up == "USB_VBUS" {
        return Some(5.0);
    }
    let (neg, body) = match n.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, n.strip_prefix('+').unwrap_or(n)),
    };
    let has_v = body.to_ascii_uppercase().contains('V');
    if !has_v {
        return None;
    }
    let v = standins::regulator_vout(&body.replace('-', "_"))?;
    Some(if neg { -v } else { v })
}

/// Supply voltage of a net already known to be a supply (an explicit supply
/// port, or `kind: "power"`): [`rail_voltage_from_name`], plus `VBUS_*`
/// (a filtered or switched VBUS) at 5 V.
pub fn supply_voltage_from_name(net: &str) -> Option<f64> {
    rail_voltage_from_name(net).or_else(|| {
        last_component(net)
            .to_ascii_uppercase()
            .starts_with("VBUS_")
            .then_some(5.0)
    })
}

/// Whether a net name looks like a supply rail. Only consulted for nets the
/// bundle gives no kind for: an explicit `kind: "signal"` wins.
///
/// `VCC`, `+3V3`, `VDD_1V8`, `VCC_3V3`, `AVDD_IO` look like rails;
/// `VCC_EN`, `VBUS_DET`, `VDD_SENSE` do not (a rail prefix with a suffix
/// that is neither a voltage nor a rail domain is usually a signal).
pub fn looks_like_supply(net: &str) -> bool {
    let n = last_component(net).to_ascii_uppercase();
    if (n.starts_with('+') || n.starts_with('-'))
        && n[1..].starts_with(|c: char| c.is_ascii_digit())
    {
        return true;
    }
    const RAILS: &[&str] = &[
        "VBUS", "VCC", "VDD", "VEE", "VBAT", "VSYS", "VDDA", "AVDD", "DVDD", "VCCA", "V+", "V-",
    ];
    const DOMAINS: &[&str] = &[
        "A", "D", "IO", "CORE", "MCU", "PLL", "USB", "ANA", "ANALOG", "DIG", "DIGITAL", "RF",
    ];
    let rail_suffix = |rest: &str| {
        DOMAINS.contains(&rest)
            || rest.starts_with(|c: char| c.is_ascii_digit())
                && standins::regulator_vout(rest).is_some()
    };
    RAILS.iter().any(|r| {
        n == *r
            || n.strip_prefix(r)
                .and_then(|x| x.strip_prefix('_'))
                .is_some_and(rail_suffix)
    }) || rail_voltage_from_name(net).is_some() && (n.starts_with('V') || n.starts_with('+'))
}

/// A net name as KiCad's SPICE exporter writes it: whitespace, `(` and `)`
/// become `_` (`Net-(D1-A)` -> `Net-_D1-A_`).
pub fn spice_net_name(net: &str) -> String {
    net.chars()
        .map(|c| {
            if c.is_whitespace() || c == '(' || c == ')' {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// The bundle with every net name (pins, `nets[].spice`, `ports[].net`) in
/// its SPICE form, and the renamed nets (SPICE name -> name as given).
fn spice_net_names(b: &Bundle) -> (Bundle, BTreeMap<String, String>) {
    let mut b = b.clone();
    let mut renamed = BTreeMap::new();
    let mut fix = |n: &mut String| {
        let s = spice_net_name(n);
        if s != *n {
            renamed.insert(s.clone(), std::mem::replace(n, s));
        }
    };
    for p in &mut b.parts {
        for pin in &mut p.pins {
            if let Some(n) = &mut pin.net {
                fix(n);
            }
        }
    }
    for n in &mut b.nets {
        fix(&mut n.spice);
    }
    for p in &mut b.ports {
        fix(&mut p.net);
    }
    (b, renamed)
}

/// The spice vector name for a node in a testbench.
fn vector(node: &str, internal: bool) -> String {
    let l = node.to_ascii_lowercase();
    if internal {
        format!("V({}:{l})", DUT_INSTANCE.to_ascii_lowercase())
    } else {
        format!("V({l})")
    }
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn warn(code: &str, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::warning(code, msg)
}

fn note(code: &str, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::new(Severity::Note, code, msg)
}

const ANALYSES: &[&str] = &[".tran", ".ac", ".dc", ".op", ".noise", ".tf"];
const TB_DIRECTIVES: &[&str] = &[
    ".options", ".option", ".opt", ".temp", ".step", ".meas", ".measure", ".four", ".ic",
    ".nodeset", ".net",
];
const GLOBAL_DIRECTIVES: &[&str] = &[
    ".model", ".include", ".inc", ".lib", ".param", ".params", ".func", ".global",
];

/// Who owns an element line: the part whose ref equals the instance name, or
/// equals it without its one-letter device prefix (`XU1` for `U1`).
fn owner<'a>(name: &str, by_ref: &HashMap<String, &'a BundlePart>) -> Option<&'a BundlePart> {
    let up = name.to_ascii_uppercase();
    if let Some(p) = by_ref.get(&up) {
        return Some(p);
    }
    let mut cs = up.chars();
    cs.next();
    by_ref.get(cs.as_str()).copied()
}

/// Rewrite ground-net tokens of an element line to `0` (node positions only:
/// everything before the first `name=value` token, after the instance name).
fn rewrite_ground(tokens: &[&str], ground: &BTreeSet<String>) -> Vec<String> {
    let first_eq = tokens
        .iter()
        .position(|t| t.contains('='))
        .unwrap_or(tokens.len());
    tokens
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i > 0 && i < first_eq && ground.contains(&t.to_ascii_uppercase()) {
                "0".to_string()
            } else {
                t.to_string()
            }
        })
        .collect()
}

/// A load spec (`R=10k C=10p I=100m`, or a bare resistance) as elements from
/// `net` to ground. Returns the lines and whether a resistor was given.
fn load_lines(spec: &str, k: usize, net: &str, diags: &mut Vec<Diagnostic>) -> (Vec<String>, bool) {
    let mut lines = Vec::new();
    let mut has_r = false;
    for tok in spec.split_whitespace() {
        let (kind, val) = match tok.split_once('=') {
            Some((a, b)) => (a.to_ascii_uppercase(), b),
            None => ("R".to_string(), tok),
        };
        match kind.as_str() {
            "R" => {
                has_r = true;
                lines.push(format!("Rload{k} {net} 0 {val}"));
            }
            "C" => lines.push(format!("Cload{k} {net} 0 {val}")),
            "L" => lines.push(format!("Lload{k} {net} 0 {val}")),
            "I" => lines.push(format!("Iload{k} {net} 0 {val}")),
            _ => diags.push(warn(
                "port-load",
                format!("load `{tok}` on {net} not understood (use R=, C=, L= or I=)"),
            )),
        }
    }
    (lines, has_r)
}

// ---------------------------------------------------------------- import

struct NetInfo<'a> {
    inside: Vec<(&'a BundlePart, &'a BundlePin)>,
    outside: Vec<(&'a BundlePart, &'a BundlePin)>,
}

/// Import a parsed bundle. `bundle_path` is recorded in the link file; `dir`
/// resolves a relative `spice.path` and is the default output folder.
pub fn import_bundle(
    b: &Bundle,
    bundle_path: &Path,
    dir: &Path,
    opts: &ImportOptions,
    config: &SessionConfig,
) -> Result<ImportResult, ImportError> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    // KiCad's SPICE exporter writes `Net-(D1-A)` as `Net-_D1-A_`; use the
    // names kicad.cir uses, and remember KiCad's for the net map.
    let (b, renamed) = spice_net_names(b);
    let b = &b;
    if !renamed.is_empty() {
        diags.push(note(
            "net-name",
            format!(
                "net names rewritten as KiCad's SPICE export writes them (`(`, `)` and spaces become `_`): {}",
                renamed
                    .iter()
                    .map(|(s, k)| format!("{k} -> {s}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    let out_dir = opts.out_dir.clone().unwrap_or_else(|| dir.to_path_buf());
    let out_dir = std::path::absolute(&out_dir).unwrap_or(out_dir);
    std::fs::create_dir_all(&out_dir).map_err(io_err(&out_dir))?;
    let dut_path = out_dir.join("dut.sub");
    let tb_path = out_dir.join("testbench.cir");
    let link_path = out_dir.join("testbench.tspice-link.json");

    // 1. KiCad's SPICE export, lowered
    let (spice_text, spice_file) = match (&b.spice.text, &b.spice.path) {
        (Some(t), _) => (t.clone(), bundle_path.to_path_buf()),
        (None, Some(p)) => {
            let p = Path::new(p);
            let p = if p.is_absolute() {
                p.to_path_buf()
            } else {
                dir.join(p)
            };
            let bytes = std::fs::read(&p).map_err(io_err(&p))?;
            (tspice_netlist::decode(&bytes).0, p)
        }
        (None, None) => return Err(ImportError::Bundle("spice has no path or text".into())),
    };
    if b.spice.dialect != "kicad-ngspice" {
        diags.push(warn(
            "bundle",
            format!(
                "spice.dialect is {:?}; reading it as kicad-ngspice",
                b.spice.dialect
            ),
        ));
    }
    let lowered = kicad::lower(
        &spice_text,
        LowerOptions {
            placeholders_handled: true,
        },
    );
    for d in crate::pipeline::lowering_diagnostics(&lowered, &spice_text, &spice_file) {
        // placeholders and XSPICE lines are handled below, per part
        if d.code == "unmodeled-part" || d.code == "unsupported-xspice" {
            continue;
        }
        diags.push(d);
    }
    let placeholders: BTreeSet<String> = lowered
        .placeholders
        .iter()
        .map(|s| s.to_ascii_uppercase())
        .collect();
    let xspice: BTreeSet<String> = lowered
        .xspice
        .iter()
        .map(|s| s.to_ascii_uppercase())
        .collect();

    // 2. parts
    let mut by_ref: HashMap<String, &BundlePart> = HashMap::new();
    for p in &b.parts {
        if by_ref.insert(p.reference.to_ascii_uppercase(), p).is_some() {
            diags.push(warn(
                "bundle",
                format!("part {} is listed twice", p.reference),
            ));
        }
    }
    let design_scope = b.source.scope.eq_ignore_ascii_case("design");

    // 3. net kinds, ground set, case collisions
    let bundle_net: HashMap<String, &BundleNet> = b
        .nets
        .iter()
        .map(|n| (n.spice.to_ascii_uppercase(), n))
        .collect();
    let explicit: HashMap<String, &BundlePort> = b
        .ports
        .iter()
        .map(|p| (p.net.to_ascii_uppercase(), p))
        .collect();
    let mut ground: BTreeSet<String> = BTreeSet::new();
    let mut all_nets: BTreeSet<String> = b.nets.iter().map(|n| n.spice.clone()).collect();
    for p in &b.parts {
        for pin in &p.pins {
            if let Some(n) = &pin.net {
                all_nets.insert(n.clone());
            }
        }
    }
    for n in &all_nets {
        let up = n.to_ascii_uppercase();
        let kind_ground = bundle_net
            .get(&up)
            .is_some_and(|x| x.kind == NetKind::Ground);
        let ex = explicit.get(&up).map(|p| p.role);
        let is_g = match ex {
            Some(PortRole::Ground) => true,
            Some(_) => false,
            None => kind_ground || is_ground_name(n),
        };
        if is_g {
            ground.insert(up);
        }
    }
    {
        let mut seen: HashMap<String, &String> = HashMap::new();
        for n in &all_nets {
            let l = n.to_ascii_lowercase();
            if let Some(other) = seen.insert(l, n)
                && other != n
            {
                diags.push(Diagnostic::error(
                    "net-case-collision",
                    format!(
                        "nets `{other}` and `{n}` differ only in case; the simulator folds node names to lower case, so rename one in KiCad"
                    ),
                ));
            }
        }
    }
    let node_of = |pin: &BundlePin, reference: &str| -> String {
        match &pin.net {
            Some(n) if ground.contains(&n.to_ascii_uppercase()) => "0".to_string(),
            Some(n) => n.clone(),
            None => format!("nc_{}_{}", sanitize(reference), sanitize(&pin.number)),
        }
    };

    // 4. walk the netlist
    let stmts = kicad::statements(&lowered.text);
    let mut globals: Vec<String> = Vec::new();
    let mut tb_from_netlist: Vec<String> = Vec::new();
    let mut netlist_analyses: Vec<String> = Vec::new();
    let mut body: Vec<String> = Vec::new();
    let mut tunables: Vec<Tunable> = Vec::new();
    let mut link_parts: BTreeMap<String, LinkPart> = BTreeMap::new();
    let mut has_line: BTreeSet<String> = BTreeSet::new();
    let mut cir_tokens: BTreeSet<String> = BTreeSet::new();
    let mut i = 0;
    while i < stmts.len() {
        let st = &stmts[i];
        let kw = st.keyword();
        if kw.starts_with('.') {
            if kw == ".subckt" {
                let mut block = Vec::new();
                while i < stmts.len() {
                    block.push(stmts[i].text.clone());
                    if stmts[i].keyword() == ".ends" {
                        break;
                    }
                    i += 1;
                }
                globals.push(block.join("\n"));
            } else if ANALYSES.contains(&kw.as_str()) {
                netlist_analyses.push(st.text.clone());
            } else if TB_DIRECTIVES.contains(&kw.as_str()) {
                tb_from_netlist.push(st.text.clone());
            } else if GLOBAL_DIRECTIVES.contains(&kw.as_str()) {
                globals.push(st.text.clone());
            } else if matches!(kw.as_str(), ".title" | ".end" | ".ends" | ".endc") {
            } else {
                diags.push(warn(
                    "kicad-directive",
                    format!(
                        "`{}` from KiCad's netlist kept in dut.sub outside the subcircuit",
                        st.text
                    ),
                ));
                globals.push(st.text.clone());
            }
            i += 1;
            continue;
        }
        let toks = st.tokens();
        let Some(name) = toks.first().copied() else {
            i += 1;
            continue;
        };
        cir_tokens.extend(toks.iter().skip(1).map(|t| t.to_ascii_uppercase()));
        match owner(name, &by_ref) {
            None => {
                if design_scope {
                    diags.push(warn(
                        "unknown-element",
                        format!("{name} is not one of the bundle's parts; kept"),
                    ));
                    body.push(rewrite_ground(&toks, &ground).join(" "));
                } else {
                    diags.push(warn(
                        "unknown-element",
                        format!("{name} is not one of the bundle's parts; dropped"),
                    ));
                }
            }
            Some(p) => {
                has_line.insert(p.reference.to_ascii_uppercase());
                let usable =
                    p.in_scope && matches!(p.status, PartStatus::Inferred | PartStatus::Modeled);
                if usable {
                    let mut t = rewrite_ground(&toks, &ground);
                    let letter = name.chars().next().unwrap_or(' ').to_ascii_uppercase();
                    let mut param = None;
                    if matches!(letter, 'R' | 'C' | 'L')
                        && t.len() == 4
                        && let Ok(v) = tspice_units::parse_number(&t[3])
                    {
                        let pname = p.reference.clone();
                        tunables.push(Tunable {
                            param: pname.clone(),
                            reference: p.reference.clone(),
                            element: name.to_string(),
                            original: p.value.clone().unwrap_or_else(|| t[3].clone()),
                            spice_value: t[3].clone(),
                            value: v,
                            field: p.tunable.clone().unwrap_or_else(|| "Value".into()),
                            locked: p.locked.unwrap_or(false),
                        });
                        t[3] = format!("{{{pname}}}");
                        param = Some(pname);
                    }
                    link_parts.insert(
                        name.to_string(),
                        LinkPart {
                            reference: p.reference.clone(),
                            uuid: p.uuid.clone(),
                            tunable: p.tunable.clone(),
                            original: p.value.clone(),
                            param,
                            standin: None,
                        },
                    );
                    body.push(t.join(" "));
                }
            }
        }
        i += 1;
    }

    // Nets of parts that KiCad's netlist models must appear in it; a net
    // that doesn't is named differently in the bundle and in kicad.cir, and
    // the DUT would be split into two nets.
    {
        let mut missing: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for p in &b.parts {
            let up = p.reference.to_ascii_uppercase();
            if !p.in_scope
                || !matches!(p.status, PartStatus::Inferred | PartStatus::Modeled)
                || !has_line.contains(&up)
                || placeholders.contains(&up)
            {
                continue;
            }
            for pin in &p.pins {
                if let Some(n) = &pin.net
                    && !ground.contains(&n.to_ascii_uppercase())
                    && !cir_tokens.contains(&n.to_ascii_uppercase())
                {
                    missing
                        .entry(n.clone())
                        .or_default()
                        .push(format!("{}.{}", p.reference, pin.number));
                }
            }
        }
        for (n, pins) in missing {
            diags.push(warn(
                "net-name-mismatch",
                format!(
                    "net `{n}` (on {}) does not appear in KiCad's netlist; the bundle's `pins[].net`/`nets[].spice` must use the names kicad.cir uses, or the DUT is split into two nets",
                    pins.join(", ")
                ),
            ));
        }
    }

    // 5. in-scope parts without a usable line: stand-ins or stubs
    let mut standin_uses: Vec<StandinUse> = Vec::new();
    let mut stubs: Vec<Stub> = Vec::new();
    let mut defs: Vec<String> = Vec::new();
    let mut removed: BTreeSet<String> = BTreeSet::new();
    let mut standin_lines: Vec<String> = Vec::new();
    for p in &b.parts {
        if !p.in_scope || p.status == PartStatus::Excluded {
            continue;
        }
        let up = p.reference.to_ascii_uppercase();
        let is_ph = placeholders.contains(&up);
        let is_x = xspice.contains(&up) || xspice.contains(&format!("A{up}"));
        let needs = match p.status {
            PartStatus::Unmodeled | PartStatus::Unsupported => true,
            _ => is_ph || is_x || !has_line.contains(&up),
        };
        if !needs {
            continue;
        }
        if matches!(p.status, PartStatus::Inferred | PartStatus::Modeled) {
            diags.push(warn(
                "bundle",
                format!(
                    "{} is marked {:?} but KiCad's netlist has no model line for it",
                    p.reference, p.status
                ),
            ));
        }
        let requested = p.standin.as_deref().map(str::to_ascii_lowercase);
        if let Some(r) = &requested
            && !standins::STANDIN_IDS.contains(&r.as_str())
        {
            diags.push(warn(
                "standin",
                format!(
                    "{}: unknown stand-in `{r}` (known: {}); choosing one automatically",
                    p.reference,
                    standins::STANDIN_IDS.join(", ")
                ),
            ));
        }
        let choice: Option<&str> = match requested.as_deref() {
            Some("stub") => None,
            Some(r) if standins::STANDIN_IDS.contains(&r) => {
                standins::STANDIN_IDS.iter().copied().find(|s| *s == r)
            }
            _ => standins::classify(p),
        };
        let why_stub = |reason: String, stubs: &mut Vec<Stub>, diags: &mut Vec<Diagnostic>| {
            diags.push(warn(
                "stubbed-part",
                format!("{}: left open ({reason})", p.reference),
            ));
            stubs.push(Stub {
                reference: p.reference.clone(),
                reason,
            });
        };
        let kind_text = if is_x || p.status == PartStatus::Unsupported {
            "unsupported model (XSPICE/IBIS)"
        } else {
            "no SPICE model"
        };
        if !opts.standins && choice != Some("remove") {
            why_stub(
                format!("{kind_text}; stand-ins disabled"),
                &mut stubs,
                &mut diags,
            );
            continue;
        }
        let Some(id) = choice else {
            why_stub(
                format!(
                    "{kind_text}, and no generic stand-in fits {}",
                    p.lib_id.as_deref().unwrap_or("this part")
                ),
                &mut stubs,
                &mut diags,
            );
            continue;
        };
        let node = |pin: &BundlePin| node_of(pin, &p.reference);
        match standins::build(id, p, &node) {
            Ok(built) => {
                if built.id == "remove" {
                    removed.insert(up.clone());
                }
                let elements: Vec<String> = built
                    .lines
                    .iter()
                    .filter_map(|l| l.split_whitespace().next().map(str::to_string))
                    .collect();
                for e in &elements {
                    link_parts.insert(
                        e.clone(),
                        LinkPart {
                            reference: p.reference.clone(),
                            uuid: p.uuid.clone(),
                            tunable: None,
                            original: p.value.clone(),
                            param: None,
                            standin: Some(built.id.into()),
                        },
                    );
                }
                diags.push(note(
                    "standin",
                    format!("{}: {} stand-in, {}", p.reference, built.id, built.note),
                ));
                standin_lines.extend(built.lines.iter().cloned());
                for d in built.defs {
                    if !defs.contains(&d) {
                        defs.push(d);
                    }
                }
                standin_uses.push(StandinUse {
                    reference: p.reference.clone(),
                    standin: built.id.into(),
                    note: built.note,
                    elements,
                });
            }
            Err(reason) => why_stub(
                format!("{kind_text}; {id} stand-in not usable: {reason}"),
                &mut stubs,
                &mut diags,
            ),
        }
    }

    // 6. ports: nets that cross the cut, plus the bundle's explicit ports
    let kept = |p: &BundlePart| {
        p.in_scope
            && p.status != PartStatus::Excluded
            && !removed.contains(&p.reference.to_ascii_uppercase())
    };
    let mut nets: BTreeMap<String, NetInfo> = BTreeMap::new();
    for p in &b.parts {
        for pin in &p.pins {
            let Some(n) = &pin.net else { continue };
            let e = nets.entry(n.clone()).or_insert(NetInfo {
                inside: Vec::new(),
                outside: Vec::new(),
            });
            if kept(p) {
                e.inside.push((p, pin));
            } else {
                e.outside.push((p, pin));
            }
        }
    }
    let mut ports: Vec<PortOut> = Vec::new();
    let kicad_name = |n: &str| -> String {
        bundle_net
            .get(&n.to_ascii_uppercase())
            .map(|x| x.kicad.clone())
            .or_else(|| renamed.get(n).cloned())
            .unwrap_or_else(|| n.to_string())
    };
    for bp in &b.ports {
        let up = bp.net.to_ascii_uppercase();
        let known = nets.keys().any(|k| k.eq_ignore_ascii_case(&bp.net));
        if !known {
            diags.push(warn(
                "port-net",
                format!(
                    "port {} is not a net of the bundle's parts; it is still a DUT pin",
                    bp.net
                ),
            ));
        } else if !nets
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case(&bp.net) && !v.inside.is_empty())
        {
            diags.push(warn(
                "port-net",
                format!("port {} does not touch any kept part", bp.net),
            ));
        }
        let mut po = PortOut {
            net: bp.net.clone(),
            kicad: kicad_name(&bp.net),
            role: bp.role,
            pin: bp.role != PortRole::Ground,
            origin: "bundle".into(),
            why: bp
                .why
                .clone()
                .unwrap_or_else(|| "given in the bundle".into()),
            drive: bp.drive.clone(),
            series_r: bp.series_r.clone(),
            load: bp.load.clone(),
            vector: None,
        };
        if bp.role == PortRole::Supply && po.series_r.is_none() {
            po.series_r = Some("10m".into());
        }
        if bp.role == PortRole::Supply && po.drive.is_none() {
            let v = bundle_net
                .get(&up)
                .and_then(|n| n.rail.as_ref())
                .and_then(|r| r.voltage)
                .or_else(|| supply_voltage_from_name(&bp.net));
            match v {
                Some(v) => po.drive = Some(format!("DC {v}")),
                None => {
                    diags.push(Diagnostic::error(
                        "port-voltage-unknown",
                        format!(
                            "supply port {} has no voltage: give it a `drive` (e.g. \"DC 5\") or a rail voltage",
                            bp.net
                        ),
                    ));
                    po.drive = Some("DC 0".into());
                }
            }
        }
        ports.push(po);
    }
    // Cut nets become ports; so do power nets with nothing driving them in
    // the scope (KiCad schematics rarely draw their supplies).
    for (net, info) in &nets {
        if info.inside.is_empty() || explicit.contains_key(&net.to_ascii_uppercase()) {
            continue;
        }
        let cut = !info.outside.is_empty();
        let is_ground = ground.contains(&net.to_ascii_uppercase());
        if !cut && is_ground {
            continue;
        }
        let mut scratch = Vec::new();
        let p = infer_port(
            net,
            info,
            bundle_net.get(&net.to_ascii_uppercase()).copied(),
            is_ground,
            kicad_name(net),
            &mut scratch,
        );
        if cut || p.role == PortRole::Supply {
            diags.extend(scratch);
            ports.push(p);
        }
    }
    for p in &mut ports {
        if p.role == PortRole::Ground || ground.contains(&p.net.to_ascii_uppercase()) {
            p.pin = false;
            p.role = PortRole::Ground;
        } else {
            p.vector = Some(vector(&p.net, false));
        }
    }
    let pins: Vec<&PortOut> = ports.iter().filter(|p| p.pin).collect();

    // 7. dut.sub
    let label = b
        .source
        .scope_label
        .clone()
        .unwrap_or_else(|| b.source.scope.clone());
    let mut dut = String::new();
    dut += &format!(
        "* dut.sub: {label}, from KiCad hand-off {} ({})\n",
        b.id, b.source.project
    );
    dut += "* Generated by `tspice kicad import` and rewritten on every import: edit testbench.cir instead.\n";
    dut += &format!(
        "* Ports (pin order): {}{}\n",
        if pins.is_empty() {
            "none".to_string()
        } else {
            pins.iter()
                .map(|p| format!("{} {}", p.net, p.role.name()))
                .collect::<Vec<_>>()
                .join(", ")
        },
        if ports.iter().any(|p| p.role == PortRole::Ground) {
            "; ground is node 0"
        } else {
            ""
        }
    );
    for s in &standin_uses {
        dut += &format!("* Stand-in {}: {} ({})\n", s.reference, s.standin, s.note);
    }
    for s in &stubs {
        dut += &format!("* Left open: {} ({})\n", s.reference, s.reason);
    }
    if !globals.is_empty() {
        dut += "\n* From KiCad's netlist\n";
        for g in &globals {
            dut += g;
            dut += "\n";
        }
    }
    if !defs.is_empty() {
        dut += "\n* TurboSpice generic stand-ins\n";
        for d in &defs {
            dut += d;
            dut += "\n";
        }
    }
    dut += "\n";
    let mut header = format!(".subckt {DUT_NAME}");
    if pins.is_empty() {
        dut += &format!(
            "* No ports: {DUT_TIE_PIN} is a placeholder pin (LTspice rejects a subcircuit without pins); the testbench ties it to node 0.\n"
        );
        header += " ";
        header += DUT_TIE_PIN;
    }
    for p in &pins {
        header += " ";
        header += &p.net;
    }
    if !tunables.is_empty() {
        header += " params:";
        for t in &tunables {
            header += &format!(" {}={}", t.param, t.spice_value);
        }
    }
    dut += &header;
    dut += "\n";
    for l in &body {
        dut += l;
        dut += "\n";
    }
    for l in &standin_lines {
        dut += l;
        dut += "\n";
    }
    dut += &format!(".ends {DUT_NAME}\n");
    std::fs::write(&dut_path, &dut).map_err(io_err(&dut_path))?;

    // 8. net map
    let port_set: BTreeSet<String> = pins.iter().map(|p| p.net.to_ascii_uppercase()).collect();
    let mut net_maps: Vec<NetMap> = Vec::new();
    let mut link_nets: BTreeMap<String, String> = BTreeMap::new();
    for (net, info) in &nets {
        if info.inside.is_empty() && !port_set.contains(&net.to_ascii_uppercase()) {
            continue;
        }
        let up = net.to_ascii_uppercase();
        let vector = if ground.contains(&up) {
            None
        } else {
            Some(vector(net, !port_set.contains(&up)))
        };
        net_maps.push(NetMap {
            kicad: kicad_name(net),
            spice: net.clone(),
            vector,
        });
        link_nets.insert(net.clone(), kicad_name(net));
    }

    // 9. testbench (created once)
    let analyses: Vec<String> = if !b.analyses.is_empty() {
        b.analyses.clone()
    } else if !netlist_analyses.is_empty() {
        netlist_analyses.clone()
    } else {
        diags.push(note(
            "testbench",
            "no analysis in the bundle or KiCad's netlist; the testbench runs .op",
        ));
        vec![".op".into()]
    };
    let old_link: Option<LinkFile> = std::fs::read_to_string(&link_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    let tb_exists = tb_path.exists();
    let write_tb = !tb_exists || opts.refresh_testbench;
    if write_tb {
        let tb = testbench_text(
            b,
            &label,
            &ports,
            &tunables,
            &standin_uses,
            &stubs,
            &analyses,
            &tb_from_netlist,
            &net_maps,
            &link_parts,
            &mut diags,
        );
        std::fs::write(&tb_path, tb).map_err(io_err(&tb_path))?;
    } else {
        let sig = |ps: &[PortOut]| -> Vec<(String, PortRole, bool)> {
            ps.iter()
                .map(|p| (p.net.to_ascii_uppercase(), p.role, p.pin))
                .collect()
        };
        let changed = match &old_link {
            Some(l) => sig(&l.ports) != sig(&ports),
            None => true,
        };
        if changed {
            diags.push(warn(
                "testbench-stale",
                format!(
                    "{} was kept, but the DUT's ports may have changed; check its Xdut line, or re-import with --refresh-testbench (refresh_testbench) to regenerate it",
                    tb_path.display()
                ),
            ));
        } else {
            diags.push(note(
                "testbench",
                format!(
                    "{} already exists and was kept (dut.sub was regenerated)",
                    tb_path.display()
                ),
            ));
        }
    }

    // 10. link file
    let link = LinkFile {
        format: LINK_FORMAT.into(),
        handoff_id: b.id.clone(),
        bundle: bundle_path.to_path_buf(),
        dut: dut_path.clone(),
        testbench: tb_path.clone(),
        source: b.source.clone(),
        subckt: DUT_NAME.into(),
        instance: DUT_INSTANCE.into(),
        ports: ports.clone(),
        parts: link_parts,
        tunables: tunables.clone(),
        nets: link_nets,
    };
    let link_text = serde_json::to_string_pretty(&link).unwrap_or_default() + "\n";
    std::fs::write(&link_path, link_text).map_err(io_err(&link_path))?;

    // 11. check the testbench
    let mut cfg = config.clone();
    cfg.dialect = Dialect::Ltspice;
    let lib = cfg.symbol_library();
    match crate::pipeline::check(&tb_path, None, &cfg, &lib) {
        Ok(d) => diags.extend(d),
        Err(e) => diags.push(Diagnostic::error(
            "io",
            format!("{}: {e}", tb_path.display()),
        )),
    }
    let errors: Vec<&Diagnostic> = diags.iter().filter(|d| d.is_error()).collect();
    let status = if errors.is_empty() {
        ImportStatus::Ok
    } else if errors.iter().any(|d| d.code.contains("unsupported")) {
        ImportStatus::Unsupported
    } else {
        ImportStatus::Invalid
    };
    Ok(ImportResult {
        format: IMPORT_RESULT_FORMAT.into(),
        ok: status == ImportStatus::Ok,
        status,
        handoff_id: b.id.clone(),
        dut: dut_path,
        testbench: tb_path,
        link: link_path,
        testbench_written: write_tb,
        subckt: DUT_NAME.into(),
        instance: DUT_INSTANCE.into(),
        ports,
        standins: standin_uses,
        stubbed: stubs,
        tunables,
        nets: net_maps,
        analyses: if write_tb { analyses } else { Vec::new() },
        diagnostics: diags,
    })
}

/// Infer a cut net's role from what lies outside the kept parts
/// (CATHODE.md §3, "Partial selection"), in this order: ground; supply (a
/// rail voltage, a rail-like name or an outside `power_out` pin, unless a
/// kept part drives the net); input (an outside output-type pin); output.
/// Whether a kept part's pin drives its net: an output-type pin, or any pin
/// of an independent source.
fn drives(p: &BundlePart, pin: &BundlePin) -> bool {
    let ty = pin.r#type.as_deref().unwrap_or("");
    if matches!(ty, "power_out" | "output") {
        return true;
    }
    let dev = p
        .sim
        .as_ref()
        .and_then(|s| s.device.as_deref())
        .unwrap_or("")
        .to_ascii_uppercase();
    let first = p
        .reference
        .chars()
        .next()
        .unwrap_or(' ')
        .to_ascii_uppercase();
    dev == "V" || dev == "I" || (dev.is_empty() && first == 'V' && p.status == PartStatus::Modeled)
}

fn infer_port(
    net: &str,
    info: &NetInfo,
    bnet: Option<&BundleNet>,
    is_ground: bool,
    kicad: String,
    diags: &mut Vec<Diagnostic>,
) -> PortOut {
    let mut p = PortOut {
        net: net.to_string(),
        kicad,
        role: PortRole::Output,
        pin: true,
        origin: "inferred".into(),
        why: String::new(),
        drive: None,
        series_r: None,
        load: None,
        vector: None,
    };
    let ty = |x: &(&BundlePart, &BundlePin)| x.1.r#type.clone().unwrap_or_default();
    let outside_refs = |pred: &dyn Fn(&str) -> bool| -> Vec<String> {
        info.outside
            .iter()
            .filter(|x| pred(&ty(x)))
            .map(|x| format!("{}.{}", x.0.reference, x.1.number))
            .collect()
    };
    if is_ground {
        p.role = PortRole::Ground;
        p.pin = false;
        p.why = "ground net (node 0)".into();
        return p;
    }
    let inside_drives = info.inside.iter().any(|x| drives(x.0, x.1));
    let rail_v = bnet.and_then(|n| n.rail.as_ref()).and_then(|r| r.voltage);
    let power_out = outside_refs(&|t| t == "power_out");
    // The bundle's net kind wins over the name: a `signal` net named
    // `VBUS_F` or `VCC_EN` is not a rail, a `power` net always is.
    let kind = bnet.map(|n| n.kind);
    let by_name = match kind {
        Some(NetKind::Power) => true,
        Some(_) => false,
        None => looks_like_supply(net),
    };
    let rail_like = rail_v.is_some() || by_name || !power_out.is_empty();
    if rail_like && !inside_drives {
        p.role = PortRole::Supply;
        // (a `signal` net gets here only through a rail voltage or an
        // outside `power_out` pin)
        let v = rail_v.or_else(|| match kind {
            Some(NetKind::Power) => supply_voltage_from_name(net),
            _ => rail_voltage_from_name(net),
        });
        p.why = match (&rail_v, power_out.is_empty()) {
            _ if info.outside.is_empty() => "power net with no source in the scope".into(),
            (Some(v), _) => format!("supply rail at {v} V (from the design's rail intent)"),
            (None, false) => format!("powered from outside the scope ({})", power_out.join(", ")),
            (None, true) => "supply rail by name".into(),
        };
        p.series_r = Some("10m".into());
        match v {
            Some(v) => p.drive = Some(format!("DC {v}")),
            None => {
                diags.push(Diagnostic::error(
                    "port-voltage-unknown",
                    format!(
                        "supply port {net}: its voltage is unknown; add a `ports` entry with a drive (e.g. \"DC 5\") or a rail voltage"
                    ),
                ));
                p.drive = Some("DC 0".into());
            }
        }
        return p;
    }
    let drivers = outside_refs(&|t| {
        matches!(
            t,
            "output"
                | "tri_state"
                | "bidirectional"
                | "open_collector"
                | "open_emitter"
                | "power_out"
        )
    });
    if !drivers.is_empty() {
        p.role = PortRole::Input;
        p.drive = Some("DC 0 AC 1".into());
        p.why = format!(
            "driven from outside the scope ({}); default source DC 0 AC 1",
            drivers.join(", ")
        );
        return p;
    }
    p.role = PortRole::Output;
    p.why = if inside_drives {
        "driven inside the scope; loaded only by 1 GOhm to ground".into()
    } else {
        "only passive/input pins outside the scope; loaded only by 1 GOhm to ground".into()
    };
    p
}

#[allow(clippy::too_many_arguments)]
fn testbench_text(
    b: &Bundle,
    label: &str,
    ports: &[PortOut],
    tunables: &[Tunable],
    standin_uses: &[StandinUse],
    stubs: &[Stub],
    analyses: &[String],
    from_netlist: &[String],
    net_maps: &[NetMap],
    link_parts: &BTreeMap<String, LinkPart>,
    diags: &mut Vec<Diagnostic>,
) -> String {
    let mut t = String::new();
    t += &format!("* tspice-handoff {}\n", b.id);
    t += &format!(
        "* TurboSpice testbench for {label} (KiCad project {}).\n",
        b.source.project
    );
    t += "* Created once by `tspice kicad import` and yours to edit; dut.sub is regenerated\n";
    t += "* on every import. Tunable values are the .param line below, passed to Xdut:\n";
    t += "* change one there, or sweep it (.step param R3 list 470 1k 2.2k).\n*\n";
    t += "* Ports (DUT pin order):\n";
    let w = ports.iter().map(|p| p.net.len()).max().unwrap_or(0);
    for p in ports {
        let what = match p.role {
            PortRole::Ground => "node 0".to_string(),
            PortRole::Supply | PortRole::Input => format!(
                "{}{}",
                p.drive.as_deref().unwrap_or(""),
                p.series_r
                    .as_deref()
                    .map(|r| format!(" through {r}"))
                    .unwrap_or_default()
            ),
            PortRole::Output | PortRole::Bidir => {
                p.load.clone().unwrap_or_else(|| "1G to ground".into())
            }
        };
        t += &format!(
            "*   {:<w$}  {:<6}  {what}  ({})\n",
            p.net,
            p.role.name(),
            p.why
        );
    }
    if !tunables.is_empty() {
        t += "* Tunable values: ";
        t += &tunables
            .iter()
            .map(|x| format!("{}={}", x.param, x.spice_value))
            .collect::<Vec<_>>()
            .join(" ");
        t += "\n";
    }
    for s in standin_uses {
        t += &format!("* Stand-in {}: {} ({})\n", s.reference, s.standin, s.note);
    }
    for s in stubs {
        t += &format!("* Left open: {} ({})\n", s.reference, s.reason);
    }
    if !b.probes.is_empty() {
        t += &format!("* Signals of interest: {}\n", b.probes.join(", "));
    }
    t += "\n.include dut.sub\n";
    // Tunables are top-level parameters passed to the DUT, so `.param` edits
    // and `.step param` sweeps reach it as well as instance overrides.
    let wrap = |first: &str, items: Vec<String>| -> String {
        let mut out = String::new();
        let mut line = first.to_string();
        for it in items {
            if line.len() + it.len() > 96 {
                out += &line;
                out += "\n";
                line = "+".into();
            }
            line += " ";
            line += &it;
        }
        out += &line;
        out += "\n";
        out
    };
    if !tunables.is_empty() {
        t += &wrap(
            ".param",
            tunables
                .iter()
                .map(|x| format!("{}={}", x.param, x.spice_value))
                .collect(),
        );
    }
    let pins: Vec<&PortOut> = ports.iter().filter(|p| p.pin).collect();
    let mut inst: Vec<String> = pins.iter().map(|p| p.net.clone()).collect();
    if inst.is_empty() {
        // the DUT's placeholder pin (DUT_TIE_PIN)
        inst.push("0".into());
    }
    inst.push(DUT_NAME.into());
    inst.extend(tunables.iter().map(|x| format!("{0}={{{0}}}", x.param)));
    t += &wrap(DUT_INSTANCE, inst);
    for (k, p) in pins.iter().enumerate() {
        let k = k + 1;
        let net = &p.net;
        match p.role {
            PortRole::Supply | PortRole::Input => {
                let drive = p.drive.clone().unwrap_or_else(|| "DC 0".into());
                let tag = if p.role == PortRole::Supply {
                    "sup"
                } else {
                    "in"
                };
                match p
                    .series_r
                    .as_deref()
                    .filter(|r| tspice_units::parse_number(r) != Ok(0.0))
                {
                    Some(r) => {
                        t += &format!("V{tag}{k} tb_{tag}{k} 0 {drive}\n");
                        t += &format!("R{tag}{k} tb_{tag}{k} {net} {r}\n");
                    }
                    None => t += &format!("V{tag}{k} {net} 0 {drive}\n"),
                }
            }
            PortRole::Output | PortRole::Bidir => {
                let (lines, has_r) = match &p.load {
                    Some(l) => load_lines(l, k, net, diags),
                    None => (Vec::new(), false),
                };
                for l in lines {
                    t += &l;
                    t += "\n";
                }
                if !has_r {
                    t += &format!("Rleak{k} {net} 0 1G\n");
                }
            }
            PortRole::Ground => {}
        }
    }
    // Save the DUT's internal nets and part currents, which are not saved by
    // default, so the agent can read them as V(xdut:<net>) and I(xdut:<part>).
    let mut save: Vec<String> = vec!["V(*)".into(), "I(*)".into()];
    for n in net_maps {
        if let Some(v) = &n.vector
            && v.contains(':')
        {
            save.push(v.clone());
        }
    }
    let inst = DUT_INSTANCE.to_ascii_lowercase();
    for e in link_parts.keys() {
        if e.starts_with(['R', 'C', 'L', 'D', 'V', 'I', 'r', 'c', 'l', 'd', 'v', 'i']) {
            save.push(format!("I({inst}:{})", e.to_ascii_lowercase()));
        }
    }
    t += "\n* Internal DUT nets and currents (not saved by default inside a subcircuit)\n";
    let mut line = String::from(".save");
    for s in save {
        if line.len() + s.len() > 100 {
            t += &line;
            t += "\n";
            line = String::from("+");
        }
        line += " ";
        line += &s;
    }
    t += &line;
    t += "\n\n";
    for a in analyses {
        t += a;
        t += "\n";
    }
    if !from_netlist.is_empty() {
        t += "* From KiCad's netlist\n";
        for d in from_netlist {
            t += d;
            t += "\n";
        }
    }
    for d in &b.directives {
        t += d;
        t += "\n";
    }
    t += ".end\n";
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rail_names() {
        assert_eq!(rail_voltage_from_name("+3V3"), Some(3.3));
        assert_eq!(rail_voltage_from_name("+5V"), Some(5.0));
        assert_eq!(rail_voltage_from_name("-12V"), Some(-12.0));
        assert_eq!(rail_voltage_from_name("VBUS"), Some(5.0));
        assert_eq!(rail_voltage_from_name("/sub/VCC_1V8"), Some(1.8));
        assert_eq!(rail_voltage_from_name("VDD"), None);
        assert_eq!(rail_voltage_from_name("/LED_A"), None);
        assert!(looks_like_supply("+3V3"));
        assert!(looks_like_supply("VDD"));
        assert!(looks_like_supply("VCC_3V3"));
        assert!(!looks_like_supply("/FILT"));
        assert!(!looks_like_supply("/VIN"));
        // a rail prefix with a signal-like suffix is not a rail
        assert!(looks_like_supply("AVDD_IO"));
        assert!(looks_like_supply("VDD_1V8"));
        assert!(!looks_like_supply("/VCC_EN"));
        assert!(!looks_like_supply("/VBUS_DET"));
        assert!(!looks_like_supply("/VDD_SENSE"));
        assert_eq!(rail_voltage_from_name("/VBUS_DET"), None);
        assert_eq!(supply_voltage_from_name("/VBUS_F"), Some(5.0));
        assert_eq!(supply_voltage_from_name("+3V3A"), Some(3.3));
        assert_eq!(spice_net_name("Net-(D1-A)"), "Net-_D1-A_");
        assert_eq!(spice_net_name("/my net"), "/my_net");
        assert!(is_ground_name("GND"));
        assert!(is_ground_name("/sub/gnd"));
        assert!(!is_ground_name("GNDA"));
    }

    #[test]
    fn bundle_versions() {
        assert!(matches!(
            parse_bundle(r#"{"format":"tspice.kicad-handoff/2"}"#),
            Err(ImportError::Bundle(_))
        ));
        assert!(matches!(
            parse_bundle(r#"{"format":"other"}"#),
            Err(ImportError::Bundle(_))
        ));
        let ok = r#"{"format":"tspice.kicad-handoff/1.3","id":"x","future":1,
            "source":{"tool":"kicad","project":"/p","scope":"design"},
            "spice":{"dialect":"kicad-ngspice","text":".title KiCad schematic\n.end\n"},
            "parts":[],"nets":[],"ports":[]}"#;
        assert!(parse_bundle(ok).is_ok());
    }

    #[test]
    fn ground_rewrite_only_touches_nodes() {
        let g: BTreeSet<String> = ["/SUB/GND".to_string()].into_iter().collect();
        let t = rewrite_ground(&["R1", "a", "/sub/GND", "1k"], &g);
        assert_eq!(t, vec!["R1", "a", "0", "1k"]);
        let t = rewrite_ground(&["X1", "/sub/GND", "m", "foo=/sub/GND"], &g);
        assert_eq!(t, vec!["X1", "0", "m", "foo=/sub/GND"]);
    }
}
