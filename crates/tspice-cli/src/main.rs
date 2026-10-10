//! `tspice`: the turbo-spice command line.
//!
//! Every command accepts `--json` for machine-readable output. Exit codes are
//! stable (see [`exit`]).

use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};
use serde_json::{Value, json};
use tspice_session::Dialect;
use tspice_session::results::{ComplexFormat, ExportRequest, ReadRequest, Results};
use tspice_session::{
    Diagnostic, FileKind, RunControl, RunOptions, RunStatus, Session, SessionConfig, pipeline, plot,
};

/// Process exit codes.
pub mod exit {
    /// Success.
    pub const OK: i32 = 0;
    /// The circuit has errors, the simulation failed, or a check/measurement failed.
    pub const FAILED: i32 = 1;
    /// Bad command-line usage.
    pub const USAGE: i32 = 2;
    /// The circuit uses something the simulator does not support yet.
    pub const UNSUPPORTED: i32 = 3;
    /// A file could not be found, read or written.
    pub const IO: i32 = 4;
    /// The run was cancelled or timed out.
    pub const CANCELLED: i32 = 5;
}

const EXIT_CODES_HELP: &str = "Exit codes: 0 ok, 1 circuit/simulation/check failure, 2 usage error, \
3 unsupported feature, 4 file not found or unreadable, 5 cancelled or timed out.";

#[derive(Parser)]
#[command(
    name = "tspice",
    version,
    about = "TurboSpice: a circuit simulator and schematic toolchain",
    after_help = EXIT_CODES_HELP
)]
struct Cli {
    /// Machine-readable JSON output.
    #[arg(long, global = true)]
    json: bool,
    /// LTspice library root (the folder holding sym/, cmp/, sub/). Default:
    /// $TSPICE_LTSPICE_LIB or an installed LTspice.
    #[arg(long, global = true, value_name = "DIR")]
    ltspice_lib: Option<PathBuf>,
    /// Do not use an LTspice library, only turbo-spice's own symbols.
    #[arg(long, global = true)]
    no_ltspice_lib: bool,
    /// Extra symbol search folder (repeatable).
    #[arg(long = "sym-path", global = true, value_name = "DIR")]
    sym_paths: Vec<PathBuf>,
    /// Extra .include/.lib search folder (repeatable).
    #[arg(long = "include-path", short = 'I', global = true, value_name = "DIR")]
    include_paths: Vec<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Simulate a schematic or netlist; writes .raw/.log/.op.raw/.db next to it.
    Run(RunArgs),
    /// Parse and elaborate without simulating; print diagnostics.
    Check {
        file: PathBuf,
        /// Netlist dialect: auto (KiCad exports are detected by their
        /// `.title KiCad schematic` line), ltspice or kicad.
        #[arg(long, value_name = "DIALECT", value_parser = dialect_arg)]
        dialect: Option<Dialect>,
    },
    /// Print the SPICE netlist of a schematic (LTspice dialect).
    Netlist {
        file: PathBuf,
        /// Write to a file instead of stdout.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Evaluate .meas statements against existing results.
    Meas {
        /// A .raw/.tsw file, or a design whose results to use.
        results: PathBuf,
        /// File with .meas statements (one per line).
        #[arg(long, short)]
        script: Option<PathBuf>,
        /// A .meas statement (repeatable), e.g. "tran vmax MAX V(out)".
        #[arg(long = "expr", short = 'e')]
        exprs: Vec<String>,
    },
    /// Inspect results: signal list, values at a point, statistics, CSV.
    Query(QueryArgs),
    /// Convert results: .raw (binary/ASCII), .csv, .sqlite/.db, .tsw, .json.
    Convert {
        input: PathBuf,
        output: PathBuf,
        /// ASCII .raw output.
        #[arg(long)]
        ascii: bool,
        /// Signals to keep (default: all).
        #[arg(long, short)]
        signals: Vec<String>,
    },
    /// Render signals to a PNG plot.
    Plot {
        results: PathBuf,
        signals: Vec<String>,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long, default_value_t = 800)]
        width: u32,
        #[arg(long, default_value_t = 480)]
        height: u32,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        step: Vec<usize>,
        #[arg(long, value_parser = spice_num)]
        from: Option<f64>,
        #[arg(long, value_parser = spice_num)]
        to: Option<f64>,
    },
    /// Normalize a schematic/symbol to LTspice's canonical form.
    Fmt {
        file: PathBuf,
        /// Rewrite the file in place.
        #[arg(short, long)]
        write: bool,
        /// Exit 1 if the file is not already canonical.
        #[arg(long)]
        check: bool,
    },
    /// Symbol library.
    Lib {
        #[command(subcommand)]
        cmd: LibCmd,
    },
    /// MCP server over stdio. Works on the running TurboSpice app's documents
    /// when the app is open, else on a private headless session.
    Mcp {
        /// Always run a private, headless session, even when the app is running.
        #[arg(long, conflicts_with = "attach")]
        headless: bool,
        /// Attach to this socket (the app's, or a `tspice serve` daemon's)
        /// instead of discovering the app.
        #[arg(long, value_name = "SOCKET")]
        attach: Option<PathBuf>,
        /// Token for --attach (default: the app's discovery file, or
        /// $TSPICE_TOKEN; `tspice serve` needs none).
        #[arg(long, requires = "attach")]
        token: Option<String>,
        /// Open these designs at startup.
        #[arg(long)]
        open: Vec<PathBuf>,
    },
    /// KiCad / Cathode hand-off: import bundles, list formats.
    Kicad {
        #[command(subcommand)]
        cmd: KicadCmd,
    },
    /// JSON-RPC daemon exposing the session (for the app and agents).
    Serve {
        /// Unix socket path.
        #[arg(long, value_name = "PATH")]
        socket: Option<PathBuf>,
        /// TCP address, e.g. 127.0.0.1:7777.
        #[arg(long, value_name = "ADDR")]
        tcp: Option<String>,
    },
}

#[derive(Subcommand)]
enum KicadCmd {
    /// The hand-off formats this build reads and writes.
    Formats,
    /// Build dut.sub, testbench.cir and a link file from a hand-off bundle
    /// (tspice.kicad-handoff/1).
    Import {
        /// The bundle (handoff.json).
        bundle: PathBuf,
        /// Output folder (default: the bundle's).
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Do not use generic stand-ins for unmodeled parts (leave them open).
        #[arg(long)]
        no_standins: bool,
        /// Rewrite testbench.cir even if it exists.
        #[arg(long)]
        refresh_testbench: bool,
    },
}

fn dialect_arg(s: &str) -> Result<Dialect, String> {
    Dialect::parse(s).ok_or_else(|| format!("unknown dialect {s:?} (auto, ltspice, kicad)"))
}

#[derive(Args)]
struct RunArgs {
    file: PathBuf,
    /// Netlist dialect: auto (KiCad exports are detected), ltspice or kicad.
    #[arg(long, value_name = "DIALECT", value_parser = dialect_arg)]
    dialect: Option<Dialect>,
    /// Write the .raw file in ASCII.
    #[arg(long)]
    ascii: bool,
    /// Output directory (default: next to the input).
    #[arg(long)]
    out: Option<PathBuf>,
    /// Cancel after this many seconds.
    #[arg(long, value_parser = spice_num)]
    timeout: Option<f64>,
    /// Do not write the native results store (.tsw).
    #[arg(long)]
    no_store: bool,
    /// Show progress on stderr.
    #[arg(long)]
    progress: bool,
    /// Which analysis to run when the netlist has several: a directive
    /// (".ac dec 10 1 1meg") or a kind (".ac").
    #[arg(long, value_name = "DIRECTIVE")]
    analysis: Option<String>,
    /// A default directive (e.g. ".options method=gear"), repeatable. The
    /// netlist's own options and .save win over these.
    #[arg(long = "default", value_name = "LINE")]
    defaults: Vec<String>,
}

#[derive(Args)]
struct QueryArgs {
    /// A .raw/.tsw file, or a design whose results to use.
    results: PathBuf,
    /// Signals (`V(out)`, `I(R1)`; a bare node name means its voltage).
    signals: Vec<String>,
    /// Value at this x (time, frequency, sweep value).
    #[arg(long, value_parser = spice_num)]
    at: Option<f64>,
    /// Summary statistics.
    #[arg(long)]
    stats: bool,
    /// CSV of the signals.
    #[arg(long)]
    csv: bool,
    /// Operating point values.
    #[arg(long)]
    op: bool,
    /// 0-based step indices (default: all).
    #[arg(long)]
    step: Vec<usize>,
    #[arg(long, value_parser = spice_num)]
    from: Option<f64>,
    #[arg(long, value_parser = spice_num)]
    to: Option<f64>,
    /// Decimate to at most this many points per step (JSON reads).
    #[arg(long)]
    max_points: Option<usize>,
    /// Complex data as dB/degrees.
    #[arg(long)]
    polar: bool,
    /// Digital change lists (`.digital` logic) of the signals given, or of
    /// all; read from the native `.tsw` results.
    #[arg(long)]
    digital: bool,
}

#[derive(Subcommand)]
enum LibCmd {
    /// Search symbols by name or description.
    Search {
        query: String,
        #[arg(long, default_value_t = 30)]
        limit: usize,
    },
    /// Show a symbol's attributes and pins.
    Show { name: String },
}

/// Parse a number with SPICE suffixes (`1m`, `2.5u`, `10k`, `1meg`).
fn spice_num(s: &str) -> Result<f64, String> {
    tspice_units::parse_number(s.trim()).map_err(|e| format!("invalid number {s:?}: {e}"))
}

/// An error with an exit code.
struct Fail {
    code: i32,
    msg: String,
}

impl Fail {
    fn new(code: i32, msg: impl Into<String>) -> Fail {
        Fail {
            code,
            msg: msg.into(),
        }
    }
}

impl From<tspice_session::SessionError> for Fail {
    fn from(e: tspice_session::SessionError) -> Fail {
        use tspice_session::SessionError as E;
        let code = match &e {
            E::NotFound(_) | E::Io(_) => exit::IO,
            E::Format(_) => exit::IO,
            _ => exit::FAILED,
        };
        Fail::new(code, e.to_string())
    }
}

impl From<std::io::Error> for Fail {
    fn from(e: std::io::Error) -> Fail {
        Fail::new(exit::IO, e.to_string())
    }
}

type R = Result<i32, Fail>;

fn config(cli: &Cli) -> SessionConfig {
    let mut c = SessionConfig::discover();
    if cli.no_ltspice_lib {
        c.ltspice_lib = None;
    }
    if let Some(l) = &cli.ltspice_lib {
        c.ltspice_lib = Some(l.clone());
    }
    c.symbol_paths = cli.sym_paths.clone();
    c.search_paths = cli.include_paths.clone();
    c
}

fn print_json(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

fn require_file(p: &Path) -> Result<(), Fail> {
    if p.is_file() {
        Ok(())
    } else {
        Err(Fail::new(
            exit::IO,
            format!("{}: no such file", p.display()),
        ))
    }
}

fn print_diags(diags: &[Diagnostic]) {
    for d in diags {
        eprintln!("{}", d.render());
    }
}

fn main() {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            std::process::exit(match e.kind() {
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => 0,
                _ => exit::USAGE,
            });
        }
    };
    let json = cli.json;
    let code = match dispatch(&cli) {
        Ok(c) => c,
        Err(f) => {
            if json {
                print_json(&json!({"error": f.msg, "exit_code": f.code}));
            } else {
                eprintln!("tspice: {}", f.msg);
            }
            f.code
        }
    };
    let _ = std::io::stdout().flush();
    std::process::exit(code);
}

fn dispatch(cli: &Cli) -> R {
    match &cli.cmd {
        Cmd::Run(a) => cmd_run(cli, a),
        Cmd::Check { file, dialect } => cmd_check(cli, file, *dialect),
        Cmd::Netlist { file, output } => cmd_netlist(cli, file, output.as_deref()),
        Cmd::Meas {
            results,
            script,
            exprs,
        } => cmd_meas(cli, results, script.as_deref(), exprs),
        Cmd::Query(q) => cmd_query(cli, q),
        Cmd::Convert {
            input,
            output,
            ascii,
            signals,
        } => cmd_convert(cli, input, output, *ascii, signals),
        Cmd::Plot {
            results,
            signals,
            output,
            width,
            height,
            title,
            step,
            from,
            to,
        } => {
            let r = Results::open(results)?;
            let req = plot::PlotRequest {
                signals: signals.clone(),
                steps: (!step.is_empty()).then(|| step.clone()),
                x_min: *from,
                x_max: *to,
                width: *width,
                height: *height,
                title: title.clone(),
                ..Default::default()
            };
            let png = plot::render_png(&r, &req).map_err(|e| Fail::new(exit::FAILED, e))?;
            std::fs::write(output, &png)?;
            if cli.json {
                print_json(&json!({"output": output, "bytes": png.len()}));
            } else {
                println!("{}: {} bytes", output.display(), png.len());
            }
            Ok(exit::OK)
        }
        Cmd::Fmt { file, write, check } => cmd_fmt(cli, file, *write, *check),
        Cmd::Lib { cmd } => cmd_lib(cli, cmd),
        Cmd::Mcp {
            headless,
            attach,
            token,
            open,
        } => cmd_mcp(cli, *headless, attach.as_deref(), token.as_deref(), open),
        Cmd::Serve { socket, tcp } => cmd_serve(cli, socket.as_deref(), tcp.as_deref()),
        Cmd::Kicad { cmd } => cmd_kicad(cli, cmd),
    }
}

fn status_code(s: RunStatus) -> i32 {
    match s {
        RunStatus::Ok => exit::OK,
        RunStatus::Invalid | RunStatus::Failed => exit::FAILED,
        RunStatus::Unsupported => exit::UNSUPPORTED,
        RunStatus::Cancelled => exit::CANCELLED,
    }
}

fn cmd_run(cli: &Cli, a: &RunArgs) -> R {
    require_file(&a.file)?;
    if !matches!(
        FileKind::of(&a.file),
        Some(FileKind::Schematic | FileKind::Netlist)
    ) {
        return Err(Fail::new(
            exit::USAGE,
            format!(
                "{}: expected a schematic (.asc) or netlist (.cir/.net/.sp)",
                a.file.display()
            ),
        ));
    }
    let mut cfg = config(cli);
    if let Some(d) = a.dialect {
        cfg.dialect = d;
    }
    let lib = cfg.symbol_library();
    let opts = RunOptions {
        ascii: a.ascii,
        out_dir: a.out.clone(),
        write_files: true,
        native_store: !a.no_store,
        timeout_s: a.timeout,
        analysis: a.analysis.clone(),
        default_lines: a.defaults.clone(),
        ..Default::default()
    };
    let ctl = RunControl {
        progress: a.progress.then(|| {
            let last = std::sync::Mutex::new(-1.0f64);
            let f: tspice_sim::ProgressFn = std::sync::Arc::new(move |p: tspice_sim::Progress| {
                let mut l = last.lock().unwrap();
                if p.fraction - *l >= 0.02 {
                    *l = p.fraction;
                    eprint!("\r{:5.1}%  x={:.4e}", p.fraction * 100.0, p.x);
                }
            });
            f
        }),
        ..Default::default()
    };
    let out = pipeline::run(&a.file, None, &cfg, &lib, &opts, &ctl);
    if a.progress {
        eprintln!();
    }
    let s = &out.summary;
    if cli.json {
        let mut v = serde_json::to_value(s).unwrap_or_default();
        v["ok"] = json!(s.ok());
        print_json(&v);
    } else {
        print_diags(&s.diagnostics);
        let name = a.file.file_name().unwrap_or_default().to_string_lossy();
        match s.status {
            RunStatus::Ok => {
                let warnings = s
                    .diagnostics
                    .iter()
                    .filter(|d| d.severity == tspice_session::Severity::Warning)
                    .count();
                println!(
                    "{name}: {}, {} step{}, {} points, {} signals, {:.1} ms (simulate {:.1} ms){}",
                    s.analysis.as_deref().unwrap_or("?"),
                    s.steps,
                    if s.steps == 1 { "" } else { "s" },
                    s.points,
                    s.variables.saturating_sub(1),
                    s.timing.total_ms,
                    s.timing.simulate_ms,
                    match warnings {
                        0 => String::new(),
                        1 => ", 1 warning (see above)".into(),
                        n => format!(", {n} warnings (see above)"),
                    }
                );
                if let Some(m) = &out.meas {
                    let t = m.log_text().replace("\r\n", "\n");
                    let t = t.trim_matches('\n');
                    if !t.is_empty() {
                        println!("{t}");
                    }
                }
            }
            _ => {
                eprintln!(
                    "{name}: {:?}: {}",
                    s.status,
                    s.error.as_deref().unwrap_or("failed")
                );
            }
        }
        let f = &s.files;
        let written: Vec<String> = [&f.net, &f.raw, &f.op_raw, &f.log, &f.db, &f.store]
            .into_iter()
            .flatten()
            .map(|p| p.display().to_string())
            .collect();
        if !written.is_empty() {
            println!("wrote {}", written.join(", "));
        }
    }
    Ok(status_code(s.status))
}

fn cmd_check(cli: &Cli, file: &Path, dialect: Option<Dialect>) -> R {
    require_file(file)?;
    let mut cfg = config(cli);
    if let Some(d) = dialect {
        cfg.dialect = d;
    }
    let lib = cfg.symbol_library();
    let diags = pipeline::check(file, None, &cfg, &lib)?;
    let errors = diags.iter().filter(|d| d.is_error()).count();
    let warnings = diags.len() - errors;
    if cli.json {
        print_json(
            &json!({"file": file, "ok": errors == 0, "errors": errors, "warnings": warnings, "diagnostics": diags}),
        );
    } else {
        print_diags(&diags);
        println!(
            "{}: {errors} error{}, {warnings} warning{}",
            file.display(),
            if errors == 1 { "" } else { "s" },
            if warnings == 1 { "" } else { "s" }
        );
    }
    Ok(if pipeline::has_unsupported_kicad(&diags) {
        exit::UNSUPPORTED
    } else if errors > 0 {
        exit::FAILED
    } else {
        exit::OK
    })
}

fn cmd_kicad(cli: &Cli, cmd: &KicadCmd) -> R {
    use tspice_session::kicad;
    match cmd {
        KicadCmd::Formats => {
            let f = kicad::formats();
            if cli.json {
                print_json(&serde_json::to_value(&f).unwrap_or_default());
            } else {
                println!("hand-off bundles: {}", f.handoff.join(", "));
                println!("link files:       {}", f.link.join(", "));
                println!("import results:   {}", f.import_result.join(", "));
                println!("stand-ins:        {}", f.standins.join(", "));
                println!("version:          {}", f.version);
            }
            Ok(exit::OK)
        }
        KicadCmd::Import {
            bundle,
            out,
            no_standins,
            refresh_testbench,
        } => {
            require_file(bundle)?;
            let opts = kicad::ImportOptions {
                out_dir: out.clone(),
                standins: !no_standins,
                refresh_testbench: *refresh_testbench,
            };
            let r = kicad::import(bundle, &opts, &config(cli)).map_err(|e| match e {
                kicad::ImportError::Io { .. } => Fail::new(exit::IO, e.to_string()),
                kicad::ImportError::Bundle(_) => Fail::new(exit::FAILED, e.to_string()),
            })?;
            if cli.json {
                print_json(&serde_json::to_value(&r).unwrap_or_default());
            } else {
                print_diags(&r.diagnostics);
                println!(
                    "{}: {} port{}, {} tunable value{}, {} stand-in{}, {} left open",
                    r.dut.display(),
                    r.ports.iter().filter(|p| p.pin).count(),
                    if r.ports.iter().filter(|p| p.pin).count() == 1 {
                        ""
                    } else {
                        "s"
                    },
                    r.tunables.len(),
                    if r.tunables.len() == 1 { "" } else { "s" },
                    r.standins.len(),
                    if r.standins.len() == 1 { "" } else { "s" },
                    r.stubbed.len()
                );
                for p in &r.ports {
                    println!(
                        "  port {:<12} {:<6} {}",
                        p.net,
                        p.role.name(),
                        p.drive.as_deref().or(p.load.as_deref()).unwrap_or("")
                    );
                }
                for s in &r.standins {
                    println!("  stand-in {} -> {}: {}", s.reference, s.standin, s.note);
                }
                for s in &r.stubbed {
                    println!("  open {}: {}", s.reference, s.reason);
                }
                println!(
                    "{}: {}",
                    r.testbench.display(),
                    if r.testbench_written {
                        "written"
                    } else {
                        "kept"
                    }
                );
            }
            Ok(match r.status {
                kicad::ImportStatus::Ok => exit::OK,
                kicad::ImportStatus::Invalid => exit::FAILED,
                kicad::ImportStatus::Unsupported => exit::UNSUPPORTED,
            })
        }
    }
}

fn cmd_netlist(cli: &Cli, file: &Path, output: Option<&Path>) -> R {
    require_file(file)?;
    let cfg = config(cli);
    let lib = cfg.symbol_library();
    let (text, diags) = pipeline::netlist_for(file, None, &lib)?;
    if let Some(o) = output {
        std::fs::write(o, &text)?;
    }
    if cli.json {
        print_json(&json!({"file": file, "text": text, "diagnostics": diags, "output": output}));
    } else {
        print_diags(&diags);
        if output.is_none() {
            print!("{text}");
        }
    }
    Ok(exit::OK)
}

fn cmd_meas(cli: &Cli, results: &Path, script: Option<&Path>, exprs: &[String]) -> R {
    let r = Results::open(results)?;
    let mut stmts: Vec<String> = Vec::new();
    if let Some(s) = script {
        let bytes =
            std::fs::read(s).map_err(|e| Fail::new(exit::IO, format!("{}: {e}", s.display())))?;
        let text = String::from_utf8_lossy(&bytes);
        // keep .meas lines and their continuations; ignore comments
        for l in text.lines() {
            let t = l.trim();
            if t.is_empty() || t.starts_with('*') || t.starts_with(';') {
                continue;
            }
            stmts.push(t.to_string());
        }
    }
    stmts.extend(exprs.iter().cloned());
    if stmts.is_empty() {
        return Err(Fail::new(
            exit::USAGE,
            "no measurements: use --script FILE or -e STATEMENT",
        ));
    }
    let joined = vec![stmts.join("\n")];
    let m = r.measure(&joined);
    let failed = m.measurements.iter().any(|v| !v.ok) || !m.errors.is_empty();
    if cli.json {
        print_json(&serde_json::to_value(&m).unwrap_or_default());
    } else {
        for e in &m.errors {
            eprintln!("error: {e}");
        }
        print!("{}", m.log.trim_start_matches('\n'));
        if !m.log.ends_with('\n') {
            println!();
        }
    }
    Ok(if failed { exit::FAILED } else { exit::OK })
}

fn cmd_query(cli: &Cli, q: &QueryArgs) -> R {
    let r = Results::open(&q.results)?;
    let steps: Vec<usize> = if q.step.is_empty() {
        (0..r.main.runs.len()).collect()
    } else {
        q.step.clone()
    };
    let bad = |e: String| Fail::new(exit::FAILED, e);
    if q.op {
        let op = r
            .op_point()
            .ok_or_else(|| bad("no operating point in these results".into()))?;
        if cli.json {
            print_json(&json!({"steps": op}));
        } else {
            for s in &op {
                if op.len() > 1 {
                    println!("{}", pipeline::step_line(&s.params));
                }
                for v in &s.values {
                    println!("{:<24} {:>16.9e} {}", v.name, v.value, v.unit);
                }
            }
        }
        return Ok(exit::OK);
    }
    if q.digital {
        let want = |name: &str| {
            q.signals.is_empty()
                || q.signals.iter().any(|s| {
                    s.eq_ignore_ascii_case(name) || format!("D({s})").eq_ignore_ascii_case(name)
                })
        };
        let mut found = false;
        let mut out = Vec::new();
        for &s in &steps {
            let Some(run) = r.main.runs.get(s) else {
                continue;
            };
            for t in run.digital.iter().filter(|t| want(&t.name)) {
                found = true;
                if cli.json {
                    out.push(json!({
                        "step": s,
                        "name": t.name,
                        "width": t.width,
                        "changes": t.changes.iter().map(|(x, w)| json!([x, w.to_string_width(t.width)])).collect::<Vec<_>>(),
                    }));
                } else {
                    if steps.len() > 1 {
                        println!("# step {s}");
                    }
                    println!(
                        "{} ({} bit{})",
                        t.name,
                        t.width,
                        if t.width == 1 { "" } else { "s" }
                    );
                    for (x, w) in &t.changes {
                        let v = w
                            .value(t.width)
                            .filter(|_| t.width > 1)
                            .map(|v| format!(" = {v}"))
                            .unwrap_or_default();
                        println!("  {x:>16.9e} {}{v}", w.to_string_width(t.width));
                    }
                }
            }
        }
        if !found {
            return Err(bad(
                "no digital change lists in these results (they are in the .tsw of a run with .digital logic)"
                    .into(),
            ));
        }
        if cli.json {
            print_json(&json!({"digital": out}));
        }
        return Ok(exit::OK);
    }
    if q.signals.is_empty() {
        let info = r.info();
        if cli.json {
            print_json(&serde_json::to_value(&info).unwrap_or_default());
        } else {
            println!(
                "{}: {}, {} points, {} step{}, {} precision",
                info.path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
                info.analysis,
                info.n_points,
                info.n_steps,
                if info.n_steps == 1 { "" } else { "s" },
                info.precision
            );
            for s in &info.steps {
                if info.stepped {
                    println!(
                        "  step {}: {} points {}",
                        s.index,
                        s.n_points,
                        pipeline::step_line(&s.params)
                    );
                }
            }
            println!("x: {}", info.x_name);
            for s in &info.signals {
                println!("  {} ({})", s.name, s.kind);
            }
        }
        return Ok(exit::OK);
    }
    if q.csv {
        let mut out = String::new();
        for (k, &s) in steps.iter().enumerate() {
            let c = r.csv(&q.signals, s).map_err(bad)?;
            if steps.len() > 1 {
                out += &format!("# step {s}\n");
            }
            if k > 0 && steps.len() > 1 {
                out += "\n";
            }
            out += &c;
        }
        if cli.json {
            print_json(&json!({"csv": out}));
        } else {
            print!("{out}");
        }
        return Ok(exit::OK);
    }
    if let Some(x) = q.at {
        let mut rows = Vec::new();
        for sig in &q.signals {
            for &s in &steps {
                let z = r.value_at(sig, x, s).map_err(bad)?;
                rows.push(json!({"signal": sig, "step": s, "x": x, "value": z.re, "imag": if r.main.is_complex() { Some(z.im) } else { None }}));
                if !cli.json {
                    if r.main.is_complex() {
                        println!(
                            "{sig}{} at {x}: {:.9e}{:+.9e}j ({:.6} dB, {:.4} deg)",
                            if steps.len() > 1 {
                                format!(" step {s}")
                            } else {
                                String::new()
                            },
                            z.re,
                            z.im,
                            20.0 * z.norm().log10(),
                            z.arg().to_degrees()
                        );
                    } else {
                        println!(
                            "{sig}{} at {x}: {:.9e}",
                            if steps.len() > 1 {
                                format!(" step {s}")
                            } else {
                                String::new()
                            },
                            z.re
                        );
                    }
                }
            }
        }
        if cli.json {
            print_json(&json!({"values": rows}));
        }
        return Ok(exit::OK);
    }
    if q.stats || !cli.json {
        let mut all = Vec::new();
        for sig in &q.signals {
            for &s in &steps {
                all.push(r.stats(sig, s, q.from, q.to).map_err(bad)?);
            }
        }
        if cli.json {
            print_json(&json!({"stats": all}));
        } else {
            for st in &all {
                println!(
                    "{}{}: min {:.6e} max {:.6e} pp {:.6e} avg {:.6e} rms {:.6e} final {:.6e} {}",
                    st.signal,
                    if steps.len() > 1 {
                        format!(" step {}", st.step)
                    } else {
                        String::new()
                    },
                    st.min,
                    st.max,
                    st.peak_to_peak,
                    st.avg,
                    st.rms,
                    st.final_value,
                    st.unit
                );
                let mut extra = Vec::new();
                if let Some(v) = st.rise_time {
                    extra.push(format!("rise {v:.4e}"));
                }
                if let Some(v) = st.fall_time {
                    extra.push(format!("fall {v:.4e}"));
                }
                if let Some(v) = st.overshoot_pct {
                    extra.push(format!("overshoot {v:.2}%"));
                }
                if let Some(v) = st.settling_time {
                    extra.push(format!("settling {v:.4e}"));
                }
                if !extra.is_empty() {
                    println!("  {}", extra.join(", "));
                }
            }
        }
        return Ok(exit::OK);
    }
    // --json without a mode: the data itself
    let v = r
        .read(&ReadRequest {
            signals: q.signals.clone(),
            steps: (!q.step.is_empty()).then(|| q.step.clone()),
            x_min: q.from,
            x_max: q.to,
            max_points: q.max_points,
            max_values: Some(-1),
            complex_format: if q.polar {
                ComplexFormat::Polar
            } else {
                ComplexFormat::Cartesian
            },
        })
        .map_err(bad)?;
    print_json(&v);
    Ok(exit::OK)
}

fn cmd_convert(cli: &Cli, input: &Path, output: &Path, ascii: bool, signals: &[String]) -> R {
    let r = Results::open(input)?;
    let lower = output.to_string_lossy().to_ascii_lowercase();
    let mut ds = r.main.clone();
    if !signals.is_empty() {
        let mut keep = vec![0usize];
        for s in signals {
            let i = ds
                .var_index(s)
                .or_else(|| ds.var_index(&format!("V({s})")))
                .ok_or_else(|| Fail::new(exit::FAILED, format!("no signal {s}")))?;
            if !keep.contains(&i) {
                keep.push(i);
            }
        }
        ds.variables = keep.iter().map(|&i| ds.variables[i].clone()).collect();
        for run in ds.runs.iter_mut() {
            run.columns = match &run.columns {
                tspice_wave::dataset::Columns::Real(c) => tspice_wave::dataset::Columns::Real(
                    keep.iter().map(|&i| c[i].clone()).collect(),
                ),
                tspice_wave::dataset::Columns::Complex(c) => {
                    tspice_wave::dataset::Columns::Complex(
                        keep.iter().map(|&i| c[i].clone()).collect(),
                    )
                }
            };
        }
    }

    let rows = if lower.ends_with(".raw") {
        let opts = tspice_wave::raw::RawWriteOptions {
            format: if ascii {
                tspice_wave::raw::RawFormat::Ascii
            } else {
                tspice_wave::raw::RawFormat::Binary
            },
            double: Some(r.double),
            ..Default::default()
        };
        tspice_wave::raw::write_raw_file(output, &ds, &opts)
            .map_err(|e| Fail::new(exit::IO, e.to_string()))?;
        ds.total_points()
    } else if lower.ends_with(".tsw") {
        tspice_wave::store::write_dataset(output, &ds)
            .map_err(|e| Fail::new(exit::IO, e.to_string()))?;
        ds.total_points()
    } else if lower.ends_with(".csv") {
        let rr = Results::from_run(r.path.clone(), ds.clone(), None, None, r.double);
        let mut out = String::new();
        let stepped = ds.runs.len() > 1;
        for s in 0..ds.runs.len() {
            let c = rr.csv(&[], s).map_err(|e| Fail::new(exit::FAILED, e))?;
            if stepped {
                let mut lines = c.lines();
                let head = lines.next().unwrap_or("");
                if s == 0 {
                    out += &format!("step,{head}\n");
                }
                for l in lines {
                    out += &format!("{s},{l}\n");
                }
            } else {
                out += &c;
            }
        }
        std::fs::write(output, out)?;
        ds.total_points()
    } else if lower.ends_with(".sqlite") || lower.ends_with(".db") || lower.ends_with(".sqlite3") {
        let abs = std::path::absolute(output).unwrap_or_else(|_| output.to_path_buf());
        let v = r
            .export_sqlite(&ExportRequest {
                signals: signals.to_vec(),
                db_path: abs,
                no_overwrite: false,
                steps: None,
                x_min: None,
                x_max: None,
                complex_format: ComplexFormat::Cartesian,
            })
            .map_err(|e| Fail::new(exit::FAILED, e))?;
        v["n_rows"].as_u64().unwrap_or(0) as usize
    } else if lower.ends_with(".json") {
        let rr = Results::from_run(r.path.clone(), ds.clone(), None, None, r.double);
        let sigs = rr.signals();
        let v = rr
            .read(&ReadRequest {
                signals: sigs,
                max_values: Some(-1),
                ..Default::default()
            })
            .map_err(|e| Fail::new(exit::FAILED, e))?;
        std::fs::write(output, serde_json::to_string(&v).unwrap_or_default())?;
        ds.total_points()
    } else {
        return Err(Fail::new(
            exit::USAGE,
            "output must end in .raw, .csv, .sqlite/.db, .tsw or .json",
        ));
    };
    if cli.json {
        print_json(
            &json!({"input": input, "output": output, "points": rows, "signals": ds.variables.len() - 1}),
        );
    } else {
        println!(
            "{} -> {} ({rows} points)",
            input.display(),
            output.display()
        );
    }
    Ok(exit::OK)
}

fn cmd_fmt(cli: &Cli, file: &Path, write: bool, check: bool) -> R {
    require_file(file)?;
    let bytes = std::fs::read(file)?;
    let lower = file.to_string_lossy().to_ascii_lowercase();
    let canonical: Vec<u8> = if lower.ends_with(".asc") {
        tspice_schematic::Schematic::parse(&bytes).to_canonical_bytes()
    } else if lower.ends_with(".asy") {
        let sym = tspice_schematic::Symbol::parse(&bytes);
        tspice_schematic::text::encode(
            &sym.to_canonical_text(),
            tspice_schematic::text::Encoding::Ascii,
        )
        .0
    } else {
        return Err(Fail::new(
            exit::UNSUPPORTED,
            "fmt supports .asc and .asy files",
        ));
    };
    let changed = canonical != bytes;
    if write && changed {
        std::fs::write(file, &canonical)?;
    }
    if cli.json {
        print_json(&json!({"file": file, "canonical": !changed, "written": write && changed}));
    } else if check || write {
        println!(
            "{}: {}",
            file.display(),
            match (changed, write) {
                (false, _) => "already canonical",
                (true, true) => "reformatted",
                (true, false) => "not canonical",
            }
        );
    } else {
        std::io::stdout().write_all(&canonical)?;
    }
    Ok(if check && changed && !write {
        exit::FAILED
    } else {
        exit::OK
    })
}

fn cmd_lib(cli: &Cli, cmd: &LibCmd) -> R {
    let session = Session::new(config(cli));
    match cmd {
        LibCmd::Search { query, limit } => {
            let hits = session.search_symbols(query, *limit);
            if cli.json {
                print_json(&json!({"symbols": hits}));
            } else {
                for h in &hits {
                    println!("{:<40} {}", h.name.replace("\\\\", "\\"), h.path.display());
                }
            }
            Ok(if hits.is_empty() {
                exit::FAILED
            } else {
                exit::OK
            })
        }
        LibCmd::Show { name } => {
            let s = session.symbol_info(name)?;
            if cli.json {
                print_json(&serde_json::to_value(&s).unwrap_or_default());
            } else {
                println!("{} ({})", s.name, s.path.display());
                if let Some(d) = &s.description {
                    println!("  {d}");
                }
                for (k, v) in &s.attributes {
                    println!("  {k} = {v}");
                }
                for (i, (n, x, y)) in s.pins.iter().enumerate() {
                    println!("  pin {}: {n} at ({x}, {y})", i + 1);
                }
            }
            Ok(exit::OK)
        }
    }
}

fn cmd_mcp(
    cli: &Cli,
    headless: bool,
    attach: Option<&Path>,
    token: Option<&str>,
    open: &[PathBuf],
) -> R {
    use tspice_mcp::discovery;
    if let Some(sock) = attach {
        let mut stream = discovery::connect_socket(sock)
            .map_err(|e| Fail::new(exit::IO, format!("{}: {e}", sock.display())))?;
        let token = token
            .map(str::to_string)
            .or_else(|| std::env::var("TSPICE_TOKEN").ok())
            .or_else(|| discovery::dir().and_then(|d| discovery::token_for_socket(&d, sock)));
        if let Some(t) = token {
            discovery::authenticate(&mut stream, &t)
                .map_err(|e| Fail::new(exit::IO, format!("{}: {e}", sock.display())))?;
        }
        return attach_stdio(stream, open);
    }
    // The app is running: work on its live documents.
    if !headless
        && let Some((_, stream)) = discovery::dir().and_then(|d| discovery::connect_live(&d))
    {
        return attach_stdio(stream, open);
    }
    let mut session = Session::new(config(cli));
    for p in open {
        session.open(p)?;
    }
    let mut backend = tspice_mcp::backend::SessionBackend::new(session);
    let stdin = std::io::stdin();
    tspice_mcp::serve(&mut backend, stdin.lock(), std::io::stdout())
        .map_err(|e| Fail::new(exit::IO, e.to_string()))?;
    Ok(exit::OK)
}

/// Pipe stdio to an attached server, after opening `open` there.
fn attach_stdio(mut stream: tspice_mcp::discovery::Stream, open: &[PathBuf]) -> R {
    use std::io::{BufRead, BufReader};
    if !open.is_empty() {
        let mut reader = BufReader::new(stream.try_clone()?);
        for (k, p) in open.iter().enumerate() {
            let id = format!("tspice-open-{k}");
            let abs = std::path::absolute(p).unwrap_or_else(|_| p.clone());
            writeln!(
                stream,
                "{}",
                json!({"jsonrpc": "2.0", "id": id, "method": "open_design", "params": {"path": abs}})
            )?;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line)? == 0 {
                    return Err(Fail::new(exit::IO, "the server closed the connection"));
                }
                let v: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
                if v["id"] == json!(id) {
                    if let Some(e) = v.get("error") {
                        let msg = e["message"].as_str().unwrap_or("failed");
                        return Err(Fail::new(exit::IO, format!("{}: {msg}", p.display())));
                    }
                    break;
                }
            }
        }
    }
    let stdin = std::io::stdin();
    tspice_mcp::discovery::proxy(stream, stdin.lock(), std::io::stdout())?;
    Ok(exit::OK)
}

fn cmd_serve(cli: &Cli, socket: Option<&Path>, tcp: Option<&str>) -> R {
    let backend = std::sync::Arc::new(std::sync::Mutex::new(
        tspice_mcp::backend::SessionBackend::new(Session::new(config(cli))),
    ));
    match (socket, tcp) {
        (_, Some(addr)) => {
            eprintln!("tspice: serving JSON-RPC on tcp://{addr}");
            tspice_mcp::rpc::serve_tcp(addr, backend)?;
        }
        #[cfg(unix)]
        (Some(p), None) => {
            eprintln!("tspice: serving JSON-RPC on {}", p.display());
            tspice_mcp::rpc::serve_unix(p, backend)?;
        }
        _ => {
            return Err(Fail::new(exit::USAGE, "use --socket PATH or --tcp ADDR"));
        }
    }
    Ok(exit::OK)
}
