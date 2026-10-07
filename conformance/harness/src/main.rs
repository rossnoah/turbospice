//! `tspice-conformance`: run the conformance corpus and write reports.
//!
//! ```text
//! tspice-conformance [--sim golden|none] [--sim-cmd "tspice run {cir} --raw {raw}"]
//!                    [--circuits DIR] [--golden DIR] [--out DIR] [filter...]
//! ```
//! Exits 1 if any test fails (known-diff tests never fail the run).

use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use tspice_conformance::sim::{CommandSimulator, GoldenEcho, Simulator, Unavailable};
use tspice_conformance::{Status, corpus, report, run_all};

fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut circuits = root.join("circuits");
    let mut golden = root.join("golden");
    let mut out = root.join("work/report");
    let mut sim_kind = "none".to_string();
    let mut sim_cmd: Option<String> = None;
    let mut filters = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--sim" => sim_kind = args.next().context("--sim needs a value")?,
            "--sim-cmd" => sim_cmd = Some(args.next().context("--sim-cmd needs a value")?),
            "--circuits" => circuits = args.next().context("--circuits needs a value")?.into(),
            "--golden" => golden = args.next().context("--golden needs a value")?.into(),
            "--out" => out = args.next().context("--out needs a value")?.into(),
            "-h" | "--help" => {
                println!(
                    "usage: tspice-conformance [--sim golden|none] [--sim-cmd TEMPLATE] [--circuits DIR] [--golden DIR] [--out DIR] [filter...]"
                );
                return Ok(());
            }
            f if f.starts_with('-') => bail!("unknown option {f}"),
            f => filters.push(f.to_string()),
        }
    }
    let sim: Box<dyn Simulator> = match (&sim_cmd, sim_kind.as_str()) {
        (Some(t), _) => Box::new(CommandSimulator::new(t, root.join("work/sim"))),
        (None, "golden") => Box::new(GoldenEcho),
        (None, "none") => Box::new(Unavailable),
        (None, k) => bail!("unknown --sim {k}"),
    };
    let cases = corpus::discover(&circuits, &golden, &filters);
    if cases.is_empty() {
        bail!("no circuits found under {}", circuits.display());
    }
    let reports = run_all(&cases, sim.as_ref());
    report::write(&out, &reports)
        .with_context(|| format!("writing reports to {}", out.display()))?;
    let s = report::summarize(&reports);
    println!(
        "{} tests: {} pass, {} fail, {} known-diff, {} error, {} skipped ({:.0}% of run tests pass)",
        s.total.tests,
        s.total.pass,
        s.total.fail,
        s.total.known_diff,
        s.total.error,
        s.total.skipped,
        s.total.pass_pct()
    );
    println!("report: {}", out.join("summary.md").display());
    if reports
        .iter()
        .any(|r| matches!(r.status, Status::Fail | Status::Error))
    {
        std::process::exit(1);
    }
    Ok(())
}
