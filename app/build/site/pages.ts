/**
 * The site's hand-written pages: what TurboSpice is, what it opens, where to
 * get it. Every claim here is one the repo backs (README, library/INDEX.md,
 * conformance/REPORT.md, the app's own text); keep it that way, and keep
 * speed and benchmark figures out until they are final.
 */
import { DOWNLOAD_URL, INSTALLERS, installerUrl } from "../../src/app/downloads";
import { esc, TRADEMARKS, type Page, type SiteInfo } from "./html";

const SRC = ["app/build/site/pages.ts"];

/** The MCP server's tools, by what they are for (crates/tspice-mcp). */
const MCP_TOOLS: [string, string[]][] = [
  ["Designs", ["open_design", "create_design", "save_design", "close_design", "list_designs", "get_active_design", "get_design_content", "set_design_content"]],
  ["Schematic editing", ["edit_schematic", "list_schematic_items", "get_connectivity", "get_netlist", "get_diagnostics", "search_symbols", "get_symbol", "undo", "redo", "get_operation_log"]],
  ["Simulation", ["run_simulation", "get_simulation_status", "cancel_simulation", "get_log", "get_operating_point"]],
  ["Results", ["get_raw_info", "read_waveforms", "get_signal_stats", "evaluate_meas", "plot_waveforms", "export_waveforms_sqlite"]],
  ["Reference and import", ["list_reference_docs", "get_reference_doc", "import_kicad"]],
];

export const FAQ: [string, string][] = [
  ["What is TurboSpice?", "TurboSpice is a SPICE circuit simulator with a schematic editor and a waveform viewer. Its engine is written in Rust. It runs as a desktop app on Windows, macOS and Linux, and the same engine runs in your browser as WebAssembly."],
  ["Is TurboSpice free?", "Yes. The browser version is free to use with no account, and the desktop app is a free download."],
  ["Do I need to install anything or sign up?", "No. Open turbospice.net and the simulator loads in the page. There is no account. The desktop app is an optional download."],
  ["Can TurboSpice open LTspice files?", "Yes. It reads LTspice schematics (.asc), symbols (.asy), plot settings (.plt) and waveform files (.raw), and it simulates netlists written in the LTspice dialect. An unedited schematic saves back byte for byte."],
  ["Is TurboSpice related to LTspice or Analog Devices?", "No. TurboSpice is an independent simulator written from scratch. It is compatible with LTspice's file formats and netlist dialect, but it contains no LTspice code and ships none of Analog Devices' symbols, models or examples."],
  ["Will every LTspice circuit work?", "Most circuits built from standard parts work. TurboSpice ships its own library, whose basic symbols are pin-compatible with LTspice's standard symbols of the same name. Circuits that depend on vendor-encrypted models are not supported, and a schematic that uses a symbol or model TurboSpice doesn't have needs that file alongside it. The desktop app can also use the library of an LTspice installation on your computer."],
  ["Are the results the same as LTspice?", "TurboSpice is tested differentially against LTspice on more than 3,400 circuits, and its results agree within tolerance on almost all of them. The known differences are documented. As with any two simulators, expect small numerical differences rather than bit-identical output."],
  ["Where are my circuits stored? Are they uploaded?", "No. In the browser the simulation runs on your own computer, and your files are kept in your browser's storage. Open and Save load and download files. In the desktop app they are ordinary files on your disk."],
  ["Which analyses are supported?", "Transient (.tran), AC (.ac), DC sweep (.dc), operating point (.op), noise (.noise), DC transfer function (.tf) and Fourier (.four), with parameter stepping (.step) and measurements (.meas)."],
  ["Does it work with KiCad?", "Yes. TurboSpice opens the SPICE netlists that KiCad exports, and there is a KiCad keyboard profile so the editor's keys feel familiar."],
  ["What does the desktop app add over the browser version?", "The desktop app works with files on your disk, shows waveforms while a simulation is still running, can use an installed LTspice library, and includes the MCP server that lets AI assistants drive it."],
  ["Can an AI assistant use TurboSpice?", "Yes. The desktop app includes an MCP server. Claude Code, Claude Desktop, Codex and other MCP clients can open and edit schematics, run simulations and read the results."],
  ["Which browsers are supported?", "A current desktop browser with WebAssembly: Chrome, Edge, Firefox or Safari. A keyboard and mouse are recommended for drawing schematics."],
  ["Which device models are included?", "Diodes, BJTs (Gummel-Poon, VBIC, Mextram), JFETs, MOSFETs (levels 1 to 3, BSIM1 to BSIM4, BSIMSOI, EKV, HiSIM_HV and the VDMOS power model), switches, transmission lines and behavioral sources, plus a library of more than 2,000 modelled parts."],
];

const cta = (extra = "") => `<div class="cta"><a class="btn" href="/">Open TurboSpice in your browser</a><a class="btn ghost" href="/download/">Download the desktop app</a>${extra}</div>`;
const cards = (items: [string, string][]) => `<ul class="grid">${items.map(([h, p]) => `<li class="card"><h3>${h}</h3><p>${p}</p></li>`).join("")}</ul>`;

const ANALYSES: [string, string][] = [
  ["Transient", "Voltages and currents over time, with <code>.tran</code>. Initial conditions with <code>.ic</code>."],
  ["AC", "Small-signal gain and phase against frequency, with <code>.ac</code>: Bode plots, filters, loop responses."],
  ["DC sweep", "Sweep up to three sources or parameters with <code>.dc</code> and plot the transfer curve."],
  ["Operating point", "The DC bias of every node and branch, with <code>.op</code>, shown on the schematic."],
  ["Noise", "Output and input-referred noise density with <code>.noise</code>."],
  ["Transfer function and Fourier", "<code>.tf</code> for DC gain and port resistances; <code>.four</code> for harmonics and THD."],
  ["Parameter stepping", "<code>.step</code> repeats any analysis over a list or range of values, temperatures or models."],
  ["Measurements", "<code>.meas</code> extracts numbers from a run: averages, peaks, rise times, crossings, efficiency."],
];

function softwareLd(site: SiteInfo): object {
  return {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "TurboSpice",
    url: `${site.url}/download/`,
    image: `${site.url}/og-image.png`,
    description: "SPICE circuit simulator and schematic editor for Windows, macOS and Linux. Opens LTspice schematics and KiCad netlists.",
    applicationCategory: "DesignApplication",
    applicationSubCategory: "Circuit simulator",
    operatingSystem: "Windows 10+, macOS 11+, Linux",
    softwareVersion: site.version,
    downloadUrl: `${site.url}/download/`,
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
    publisher: { "@id": `${site.url}/#organization` },
  };
}

export function contentPages(site: SiteInfo): Page[] {
  const features: Page = {
    path: "/features/",
    title: "TurboSpice Features: Schematic Editor, SPICE Engine, Waveforms",
    description: "What TurboSpice does: a schematic editor, a Rust SPICE engine with transient, AC, DC, noise and .step analyses, a waveform viewer, LTspice and KiCad compatibility.",
    h1: "TurboSpice features",
    lead: "A schematic editor, a SPICE engine and a waveform viewer in one app, in your browser or on your desktop.",
    sources: SRC,
    priority: 0.9,
    body: `${cta()}
<h2>Schematic editor</h2>
<p>Draw a circuit, wire it and run it without leaving the sheet.</p>
${cards([
  ["One-key tools", "Place resistors, capacitors, inductors, diodes and sources with single letters. Wire with <kbd>W</kbd>, label nets with <kbd>N</kbd>."],
  ["Keyboard profiles", "Four key maps: TurboSpice, LTspice 26, LTspice classic and KiCad. Every key can be changed."],
  ["Part library", "More than 2,000 modelled parts: diodes, transistors, MOSFETs, op amps, regulators, references and passives, each with a test circuit."],
  ["Directives on the sheet", "Type SPICE directives straight onto the schematic, with autocomplete and inline help for every command."],
  ["American or IEC symbols", "Zigzag or box resistors: pick the symbol style you read fastest."],
  ["Print and PDF", "Print preview with a title block, and export to PDF or SVG."],
])}
<h2>Simulation</h2>
<p>The engine is written in Rust and reads the LTspice netlist dialect, including its number suffixes and expression language.</p>
${cards(ANALYSES)}
<h3>Device models</h3>
<p>Diodes; bipolar transistors (Gummel-Poon, VBIC, Mextram 504); JFETs and MESFETs; MOSFETs (levels 1, 2 and 3, BSIM1, BSIM2, BSIM3, BSIM4, BSIMSOI, EKV 2.6, HiSIM_HV and the VDMOS power MOSFET); IGBTs; voltage and current controlled switches; lossless, lossy and RC transmission lines; coupled inductors and nonlinear cores; behavioral sources with Laplace transfer functions; and subcircuits.</p>
<h3>Mixed-signal</h3>
<p>Event-driven logic parts (gates, flip-flops, counters, DACs) simulate alongside the analog circuit. See the <a href="/examples/counter-dac-rc/">counter and DAC example</a>.</p>
<h2>Waveform viewer</h2>
${cards([
  ["Click to probe", "After a run, click a wire for its voltage or a part for its current. Drag between two nets for a differential voltage."],
  ["Trace math", "Plot expressions such as <code>V(out)/V(in)</code> or <code>V(d)*I(R1)</code>, with the same functions as the netlist."],
  ["Cursors and panes", "Two cursors with difference readouts, stacked panes, log axes, and digital traces and buses."],
  ["FFT and measurements", "Spectrum of any trace, and <code>.meas</code> results in the log."],
])}
<h2>Compatibility</h2>
<ul>
<li><a href="/ltspice-alternative/">LTspice</a>: opens <code>.asc</code>, <code>.asy</code>, <code>.plt</code> and <code>.raw</code> files, and writes <code>.raw</code> and <code>.log</code> files in the same format.</li>
<li><a href="/kicad/">KiCad</a>: opens the SPICE netlists KiCad exports.</li>
<li><a href="/ai/">AI assistants</a>: an MCP server lets Claude, Codex and other agents edit and simulate circuits.</li>
</ul>
<h2>Browser and desktop</h2>
<table><thead><tr><th></th><th>In the browser</th><th>Desktop app</th></tr></thead><tbody>
<tr><td>Install</td><td>Nothing: open the page</td><td>Windows, macOS, Linux</td></tr>
<tr><td>Engine</td><td>The same engine, as WebAssembly, on your computer</td><td>Native</td></tr>
<tr><td>Files</td><td>Kept in the browser; open and save by upload and download</td><td>Files on your disk</td></tr>
<tr><td>Waveforms during a run</td><td>Shown when the run ends</td><td>Drawn live</td></tr>
<tr><td>Installed LTspice library</td><td>No</td><td>Yes, optional</td></tr>
<tr><td>AI assistants (MCP)</td><td>No</td><td>Yes</td></tr>
</tbody></table>
<p>See the <a href="/examples/">example circuits</a> or read the <a href="/docs/user-guide/">user guide</a>.</p>`,
  };

  const download: Page = {
    path: "/download/",
    title: "Download TurboSpice for Windows, macOS and Linux",
    description: "Free download of the TurboSpice desktop app: a SPICE circuit simulator and schematic editor for Windows 10+, macOS 11+ (Apple silicon and Intel) and Linux.",
    h1: "Download TurboSpice",
    lead: `The desktop app for Windows, macOS and Linux. Free. Current version: ${site.version}.`,
    sources: [...SRC, "app/src/app/downloads.ts", "app/package.json"],
    priority: 0.9,
    jsonLd: [softwareLd(site)],
    body: `<ul class="grid">${INSTALLERS.map((i) => `<li><a class="card" href="${installerUrl(i)}" rel="nofollow"><span class="tag">${esc(i.format)}</span><h3>${esc(i.title)}</h3><p>${esc(i.detail)}</p></a></li>`).join("")}</ul>
<p>Or use it without installing: <a href="/">open TurboSpice in your browser</a>.</p>
<h2>Installing</h2>
<h3>macOS</h3>
<p>Open the <code>.dmg</code> and drag TurboSpice to Applications. One download runs on Apple silicon and Intel Macs, on macOS 11 or later.</p>
<h3>Windows</h3>
<p>Run the installer, on 64-bit Windows 10 or later. The installer isn't code-signed yet, so Windows SmartScreen may warn about an unrecognized app: choose More info, then Run anyway.</p>
<h3>Linux</h3>
<p>The AppImage runs on most x86-64 distributions: make it executable (<code>chmod +x TurboSpice-linux-x86_64.AppImage</code>) and run it. On Debian and Ubuntu, install the package with <code>sudo apt install ./TurboSpice-linux-amd64.deb</code>.</p>
<h2>Updates</h2>
<p>The app checks for new versions and updates itself. The newest installers are always at these addresses on <code>${esc(DOWNLOAD_URL.replace("https://", ""))}</code>.</p>
<h2>What the desktop app adds</h2>
<ul>
<li>Works with files and folders on your disk.</li>
<li>Draws waveforms while the simulation is still running.</li>
<li>Can use the symbol and model library of an LTspice installation.</li>
<li>Includes the <a href="/ai/">MCP server</a> for AI assistants.</li>
</ul>
<p>Everything else is the same as the browser version. See <a href="/features/">all features</a>.</p>`,
  };

  const ltspice: Page = {
    path: "/ltspice-alternative/",
    title: "LTspice Alternative That Opens .asc Files | TurboSpice",
    description: "TurboSpice is a modern LTspice alternative: it opens .asc schematics and LTspice netlists unchanged, runs in the browser or on Windows, macOS and Linux, and is free.",
    h1: "A modern LTspice alternative",
    lead: "TurboSpice reads LTspice's files and netlist dialect, so the circuits you already have open and run as they are. It works in a browser, on a Mac, on Linux and on Windows.",
    sources: SRC,
    priority: 0.9,
    body: `${cta()}
<h2>Your existing designs open as they are</h2>
<ul>
<li><strong>Schematics:</strong> reads and writes <code>.asc</code>. A schematic you open and save without editing is written back byte for byte.</li>
<li><strong>Symbols and plots:</strong> reads <code>.asy</code> symbols and <code>.plt</code> plot settings.</li>
<li><strong>Netlists:</strong> the same dialect, with its conventions: <code>M</code> is milli and <code>Meg</code> is mega, <code>3k4</code> is 3.4 k, curly-brace expressions, <code>.step</code>, <code>.meas</code>, <code>.func</code>, behavioral sources.</li>
<li><strong>Results:</strong> writes <code>.raw</code> waveform files and <code>.log</code> files in the same format, and reads <code>.raw</code> files back.</li>
<li><strong>Keys:</strong> LTspice 26 and LTspice classic keyboard profiles (<kbd>F2</kbd> component, <kbd>F3</kbd> wire…), so your hands already know the editor.</li>
</ul>
<h2>What is different</h2>
${cards([
  ["Runs in a browser", "Nothing to install, on any desktop operating system. The simulation runs on your own computer, not on a server."],
  ["Native on macOS and Linux", "The same app and the same features on Windows, macOS (Apple silicon and Intel) and Linux."],
  ["A current interface", "Ribbon toolbar, command palette, tabs, undo for everything, dark and light themes, and help for each directive."],
  ["Built for AI assistants", "An <a href=\"/ai/\">MCP server</a> lets Claude, Codex and other agents edit schematics, run simulations and read results."],
  ["Mixed-signal parts", "Event-driven logic (gates, flip-flops, counters, DACs) simulated together with the analog circuit."],
  ["Tested against LTspice", "Checked differentially against LTspice on more than 3,400 circuits, with the known differences documented."],
])}
<h2>What to expect</h2>
<p>TurboSpice is a separate simulator, written from scratch. It is honest to say where that shows:</p>
<ul>
<li><strong>Library:</strong> TurboSpice ships its own library of more than 2,000 modelled parts. Its basic symbols are pin-compatible with LTspice's standard symbols of the same name, so most schematics resolve. Analog Devices' own IC models and symbols are not included. The desktop app can use the library of an LTspice installation on your computer.</li>
<li><strong>Encrypted models:</strong> vendor-encrypted model files are not supported.</li>
<li><strong>Numbers:</strong> two simulators never agree to the last digit. Results match within tolerance on almost all of our comparison circuits; the remaining known differences (for example in some older MOSFET capacitance models and in <code>rand()</code>) are documented.</li>
</ul>
<h2>Try it with a circuit</h2>
<p>Open TurboSpice, choose File ▸ Open and pick an <code>.asc</code> file, or start from one of the <a href="/examples/">example circuits</a>. More detail: <a href="/open-asc-file-online/">opening .asc files online</a>, the <a href="/docs/spice-directives/">directive reference</a>, and the <a href="/faq/">FAQ</a>.</p>
<p class="note">${TRADEMARKS}</p>`,
  };

  const asc: Page = {
    path: "/open-asc-file-online/",
    title: "Open and Simulate LTspice .asc Files Online | TurboSpice",
    description: "Open an LTspice .asc schematic in your browser, view it, run the simulation and plot the waveforms. No install or account; the file stays on your computer.",
    h1: "Open LTspice .asc files online",
    lead: "View, edit and simulate an .asc schematic in your browser. Nothing to install, no account, and the file isn't uploaded anywhere.",
    sources: SRC,
    priority: 0.8,
    body: `<div class="cta"><a class="btn" href="/">Open TurboSpice</a></div>
<h2>How to open an .asc file</h2>
<ol>
<li><a href="/">Open TurboSpice</a> in a desktop browser.</li>
<li>Choose File ▸ Open and pick your <code>.asc</code> file, or drag the file onto the window.</li>
<li>The schematic appears as drawn. Choose Simulate ▸ Run to simulate it.</li>
<li>Click a wire to plot its voltage, or a part to plot its current.</li>
</ol>
<h2>What is an .asc file?</h2>
<p>An <code>.asc</code> file is an LTspice schematic: a text file listing wires, component symbols, their values, net labels and SPICE directives. The related files are <code>.asy</code> (a symbol), <code>.plt</code> (plot settings), <code>.raw</code> (simulation results), <code>.net</code> or <code>.cir</code> (a netlist) and <code>.log</code> (the run's log and measurements). TurboSpice reads all of them.</p>
<h2>If a symbol or model is missing</h2>
<p>A schematic refers to its symbols and models by name. TurboSpice has its own library with the standard parts. When a schematic uses a custom symbol (<code>.asy</code>) or model file (<code>.lib</code>, <code>.sub</code>), open that file too so it sits next to the schematic. Vendor-encrypted models can't be read.</p>
<h2>Your file stays with you</h2>
<p>The simulator runs inside the page, on your own computer, as WebAssembly. Your schematic is kept in your browser's storage and is not sent to a server. Use File ▸ Save to download the result.</p>
<h2>On a Mac or Linux</h2>
<p>The browser version works on any desktop operating system, and there are <a href="/download/">native desktop apps</a> for macOS, Linux and Windows.</p>
<p>Related: <a href="/ltspice-alternative/">TurboSpice as an LTspice alternative</a> and the <a href="/examples/">example circuits</a>.</p>
<p class="note">${TRADEMARKS}</p>`,
  };

  const online: Page = {
    path: "/online-circuit-simulator/",
    title: "Free Online Circuit Simulator: Real SPICE in Your Browser",
    description: "A free online circuit simulator with a real SPICE engine: draw a schematic, run transient, AC or DC analysis and plot waveforms in your browser. No sign-up.",
    h1: "Online circuit simulator",
    lead: "A full SPICE simulator that runs in a browser tab: draw a schematic, press Run, read the waveforms. Free, with no account.",
    sources: SRC,
    priority: 0.9,
    body: `<div class="cta"><a class="btn" href="/">Start simulating</a><a class="btn ghost" href="/examples/">See example circuits</a></div>
<h2>Real SPICE, not a simplified model</h2>
<p>TurboSpice solves the circuit's equations with the same methods as desktop SPICE simulators: nonlinear device models, adaptive time steps, and a sparse matrix solver. The engine is compiled to WebAssembly and runs on your computer, so there is no queue, no server limit and no upload.</p>
${cards(ANALYSES)}
<h2>A first circuit in a minute</h2>
<ol>
<li><a href="/">Open TurboSpice</a>. The first visit opens a series RLC circuit ready to run.</li>
<li>Press Run. The capacitor voltage is plotted against frequency, peaking near 5 kHz.</li>
<li>Right-click a part to change its value and run again.</li>
<li>Start your own: place parts with <kbd>R</kbd>, <kbd>C</kbd>, <kbd>L</kbd>, <kbd>D</kbd> and <kbd>V</kbd>, wire with <kbd>W</kbd>, add ground with <kbd>G</kbd>.</li>
</ol>
<h2>What people use it for</h2>
<ul>
<li><strong>Analog design:</strong> filters, amplifiers, oscillators, bias networks.</li>
<li><strong>Power electronics:</strong> buck and boost converters, rectifiers, gate drive, switching loss. See the <a href="/examples/sync-buck-showcase/">synchronous buck</a> and <a href="/examples/double-pulse-test/">double-pulse test</a> examples.</li>
<li><strong>Learning and teaching:</strong> RC and RLC responses, diode and transistor circuits, with nothing for students to install.</li>
<li><strong>Checking a design from another tool:</strong> open an <a href="/open-asc-file-online/">LTspice schematic</a> or a <a href="/kicad/">KiCad netlist</a>.</li>
</ul>
<h2>What you need</h2>
<p>A current desktop browser (Chrome, Edge, Firefox or Safari). A keyboard and mouse are recommended. For work with many files, the <a href="/download/">desktop app</a> is the same program with direct access to your disk.</p>`,
  };

  const kicad: Page = {
    path: "/kicad/",
    title: "Simulate KiCad Circuits with SPICE | TurboSpice",
    description: "Run SPICE simulations of KiCad designs in TurboSpice: export a SPICE netlist from KiCad's schematic editor, open it, and plot the results. KiCad key map included.",
    h1: "SPICE simulation for KiCad designs",
    lead: "Take a circuit from KiCad's schematic editor into TurboSpice to simulate it and explore the waveforms.",
    sources: SRC,
    priority: 0.7,
    body: `${cta()}
<h2>From KiCad to a simulation</h2>
<ol>
<li>In KiCad's schematic editor, give the parts you want simulated their SPICE models and add your sources, as for KiCad's own simulator.</li>
<li>Export the netlist in SPICE format (File ▸ Export ▸ Netlist, SPICE tab).</li>
<li><a href="/">Open TurboSpice</a> and open the exported netlist file. TurboSpice recognises KiCad's SPICE output and reads it as it is.</li>
<li>Add an analysis line if the netlist has none (for example <code>.tran 10m</code>), then run and add traces.</li>
</ol>
<h2>What carries over</h2>
<p>KiCad writes its SPICE netlists for ngspice. TurboSpice detects a KiCad export by its first line and adapts it:</p>
<ul>
<li><strong>Read as written:</strong> components, sources, <code>.model</code> and <code>.subckt</code> definitions, <code>.include</code> and <code>.lib</code> lines, and the analysis commands.</li>
<li><strong>Dropped with a note:</strong> <code>.save</code> and <code>.probe</code> lines (every signal is saved anyway) and <code>.control</code> blocks, which are ngspice scripts.</li>
<li><strong>Reported as errors:</strong> parts that have no SPICE model in KiCad, and XSPICE code models (<code>A</code> devices), which are specific to ngspice. Give the part a model, or replace it with an equivalent subcircuit.</li>
</ul>
<h2>Why simulate in TurboSpice</h2>
<ul>
<li><strong>Waveform viewer:</strong> click-to-probe, cursors, trace math, FFT and stacked panes.</li>
<li><strong>Measurements and sweeps:</strong> <code>.meas</code> and <code>.step</code> in the LTspice dialect, with help for every <a href="/docs/spice-directives/">directive</a>.</li>
<li><strong>Models:</strong> a library of more than 2,000 modelled parts, and the device models that manufacturer libraries use.</li>
<li><strong>Familiar keys:</strong> a KiCad keyboard profile, in Settings ▸ Keyboard.</li>
</ul>
<h2>With an AI assistant</h2>
<p>The <a href="/ai/">MCP server</a> has an <code>import_kicad</code> tool: it turns a design hand-off into a subcircuit and a testbench, using generic stand-ins for parts that have no model, so an assistant can set up and run the simulation.</p>
<p class="note">${TRADEMARKS}</p>`,
  };

  const ai: Page = {
    path: "/ai/",
    title: "SPICE Simulation for AI Agents: TurboSpice MCP Server",
    description: "TurboSpice includes an MCP server, so Claude Code, Claude Desktop, Codex and other AI agents can edit schematics, run SPICE simulations and read results.",
    h1: "A circuit simulator AI assistants can drive",
    lead: "TurboSpice includes a Model Context Protocol (MCP) server. An AI assistant can open a design, edit the schematic, run the simulation and read the waveforms, in the same app you are looking at.",
    sources: SRC,
    priority: 0.8,
    body: `<div class="cta"><a class="btn" href="/download/">Download the desktop app</a></div>
<h2>What an assistant can do</h2>
<p>A typical session: open or create a design, edit it, run it, then read numbers back instead of guessing.</p>
<table><thead><tr><th>Area</th><th>Tools</th></tr></thead><tbody>
${MCP_TOOLS.map(([h, t]) => `<tr><td>${h}</td><td>${t.map((x) => `<code>${x}</code>`).join(" ")}</td></tr>`).join("\n")}
</tbody></table>
<ul>
<li><strong>It works on the live app.</strong> Edits appear on your schematic as the assistant makes them, and each one can be undone.</li>
<li><strong>It reads results as data.</strong> Signal statistics, <code>.meas</code> evaluations and waveform samples, plus rendered plots when a picture helps.</li>
<li><strong>It has the reference built in.</strong> The assistant can look up directive, element and model syntax instead of relying on memory.</li>
</ul>
<h2>Connecting a client</h2>
<p>In the desktop app, choose Tools ▸ Connect AI Assistant. It shows the exact command or configuration for your computer, and can add itself to some clients for you. The server speaks MCP over stdio.</p>
<table><thead><tr><th>Client</th><th>How</th></tr></thead><tbody>
<tr><td>Claude Code</td><td>A <code>claude mcp add</code> command, or a <code>.mcp.json</code> file in a project.</td></tr>
<tr><td>Claude Desktop</td><td>An entry under <code>mcpServers</code> in <code>claude_desktop_config.json</code>.</td></tr>
<tr><td>Codex CLI and Codex app</td><td>A <code>codex mcp add</code> command, or a table in <code>~/.codex/config.toml</code>.</td></tr>
<tr><td>Other MCP clients</td><td>An <code>mcpServers</code> entry with the command the dialog shows and the argument <code>mcp</code>.</td></tr>
</tbody></table>
<h2>Things to ask</h2>
<ul>
<li>"Open my buck converter and measure the output ripple at 1 A and 3 A load."</li>
<li>"Change the compensation so the phase margin is above 60 degrees, and show me the before and after."</li>
<li>"Sweep R1 from 1 k to 10 k and tell me where the gain peaks."</li>
<li>"Why doesn't this circuit converge? Check the diagnostics and the log."</li>
</ul>
<p>The MCP server is part of the <a href="/download/">desktop app</a>; the browser version doesn't include it.</p>`,
  };

  const faq: Page = {
    path: "/faq/",
    title: "TurboSpice FAQ: Files, LTspice Compatibility, Browser and Desktop",
    description: "Answers to common questions about TurboSpice: price, LTspice and KiCad compatibility, where files are stored, supported analyses and the desktop app.",
    h1: "Frequently asked questions",
    sources: SRC,
    priority: 0.7,
    jsonLd: [
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        mainEntity: FAQ.map(([q, a]) => ({ "@type": "Question", name: q, acceptedAnswer: { "@type": "Answer", text: a } })),
      },
    ],
    body: `${FAQ.map(([q, a]) => `<h2>${esc(q)}</h2>\n<p>${esc(a)}</p>`).join("\n")}
<h2>Where can I ask something else?</h2>
<p>Join the <a href="${site.discord}" rel="noopener">TurboSpice Discord</a>, or find the source and report bugs on <a href="${site.github}" rel="noopener">GitHub</a>.</p>
<p class="note">${TRADEMARKS}</p>`,
  };

  const mac: Page = {
    path: "/spice-simulator-for-mac/",
    title: "SPICE Simulator for Mac: Native on Apple Silicon | TurboSpice",
    description: "TurboSpice is a free SPICE circuit simulator for macOS: a native app for Apple silicon and Intel Macs that opens LTspice .asc schematics. Also runs in Safari and Chrome.",
    h1: "A SPICE simulator for the Mac",
    lead: "A native macOS app for Apple silicon and Intel, with the same features as on Windows and Linux. It opens LTspice schematics as they are.",
    sources: [...SRC, "app/src/app/downloads.ts"],
    priority: 0.8,
    jsonLd: [softwareLd(site)],
    body: `<div class="cta"><a class="btn" href="${installerUrl(INSTALLERS[0])}" rel="nofollow">Download for macOS (.dmg)</a><a class="btn ghost" href="/">Open in your browser</a></div>
<h2>Made for macOS</h2>
${cards([
  ["Apple silicon and Intel", "One download runs natively on both, on macOS 11 or later. No emulation layer and no Windows compatibility software."],
  ["Signed and notarized", "The app is signed and notarized with Apple, so it opens without a security warning. Drag it to Applications and run it."],
  ["Mac keys and menus", "A real menu bar and ⌘ shortcuts: ⌘Z undoes, ⌘S saves, ⌘K opens the command palette. Every key can be changed."],
  ["The same on every system", "The Mac app has every feature of the Windows and Linux apps, and files move between them unchanged."],
  ["Updates itself", "The app checks for new versions and installs them."],
  ["Or no install at all", "The <a href=\"/online-circuit-simulator/\">browser version</a> runs in Safari, Chrome and Firefox, with the simulation on your own Mac."],
])}
<h2>What it does</h2>
<ul>
<li><strong>Schematic editor:</strong> place parts, wire, label nets and add SPICE directives, with undo for everything.</li>
<li><strong>Simulator:</strong> transient, AC, DC sweep, operating point, noise and transfer-function analyses, with <code>.step</code> sweeps and <code>.meas</code> measurements.</li>
<li><strong>Waveform viewer:</strong> click a net to plot it, with cursors, math on traces and FFT.</li>
<li><strong>Parts:</strong> a library of more than 2,000 modelled parts, and your own <code>.model</code> and <code>.subckt</code> files.</li>
</ul>
<p>See <a href="/features/">all features</a>.</p>
<h2>Coming from LTspice</h2>
<p>TurboSpice reads LTspice's <code>.asc</code> schematics, <code>.asy</code> symbols and netlist dialect, so circuits made on any system open on the Mac. If you know the Windows version's keys, pick the LTspice keyboard profile and they work here too. If LTspice is installed on your Mac, the desktop app can use its symbol and model library. More in <a href="/ltspice-alternative/">TurboSpice as an LTspice alternative</a>.</p>
<h2>Installing</h2>
<ol>
<li><a href="${installerUrl(INSTALLERS[0])}" rel="nofollow">Download TurboSpice-mac.dmg</a>.</li>
<li>Open it and drag TurboSpice to Applications.</li>
<li>Open TurboSpice. The first launch shows an example circuit: press Run.</li>
</ol>
<p>Next: the <a href="/docs/user-guide/">user guide</a>, the <a href="/examples/">example circuits</a>, and <a href="/download/">downloads for other systems</a>.</p>
<p class="note">${TRADEMARKS}</p>`,
  };

  const linux: Page = {
    path: "/spice-simulator-for-linux/",
    title: "SPICE Simulator for Linux with a Schematic Editor | TurboSpice",
    description: "TurboSpice is a free SPICE circuit simulator for Linux with a schematic editor and waveform viewer: a native AppImage and .deb that open LTspice .asc files without Wine.",
    h1: "A SPICE simulator for Linux",
    lead: "A native Linux app with a schematic editor, simulator and waveform viewer in one window. It opens LTspice schematics without Wine.",
    sources: [...SRC, "app/src/app/downloads.ts"],
    priority: 0.8,
    jsonLd: [softwareLd(site)],
    body: `<div class="cta"><a class="btn" href="${installerUrl(INSTALLERS[2])}" rel="nofollow">Download AppImage</a><a class="btn ghost" href="${installerUrl(INSTALLERS[3])}" rel="nofollow">Download .deb</a><a class="btn ghost" href="/">Open in your browser</a></div>
<h2>Native on Linux</h2>
${cards([
  ["AppImage or .deb", "An AppImage that runs on most x86-64 distributions, and a package for Debian and Ubuntu."],
  ["No Wine", "TurboSpice is a Linux program. LTspice schematics open in it directly, with no Windows compatibility layer to set up."],
  ["Drawing and simulation together", "Draw the schematic, run it and probe the result in one app, instead of a netlist in an editor and a separate plotting tool."],
  ["Works with AI assistants", "The desktop app includes an <a href=\"/ai/\">MCP server</a>, so Claude Code, Codex and other agents can edit schematics and run simulations."],
  ["The same on every system", "Every feature of the Windows and macOS apps. Files move between them unchanged."],
  ["Or no install at all", "The <a href=\"/online-circuit-simulator/\">browser version</a> runs in Firefox and Chrome, with the simulation on your own computer."],
])}
<h2>Installing</h2>
<h3>AppImage</h3>
<pre><code>chmod +x TurboSpice-linux-x86_64.AppImage
./TurboSpice-linux-x86_64.AppImage</code></pre>
<h3>Debian and Ubuntu</h3>
<pre><code>sudo apt install ./TurboSpice-linux-amd64.deb</code></pre>
<p>Both are for x86-64. The app checks for new versions itself.</p>
<h2>What it does</h2>
<ul>
<li><strong>Schematic editor:</strong> place parts, wire, label nets and add SPICE directives, with undo for everything.</li>
<li><strong>Simulator:</strong> transient, AC, DC sweep, operating point, noise and transfer-function analyses, with <code>.step</code> sweeps and <code>.meas</code> measurements.</li>
<li><strong>Waveform viewer:</strong> click a net to plot it, with cursors, math on traces and FFT.</li>
<li><strong>Parts:</strong> a library of more than 2,000 modelled parts, and your own <code>.model</code> and <code>.subckt</code> files.</li>
</ul>
<h2>Files from other tools</h2>
<p>TurboSpice reads LTspice's <code>.asc</code> schematics and netlist dialect (see <a href="/ltspice-alternative/">TurboSpice as an LTspice alternative</a>), and SPICE netlists exported from <a href="/kicad/">KiCad</a>. It writes standard <code>.raw</code> waveform files.</p>
<p>Next: the <a href="/docs/user-guide/">user guide</a>, the <a href="/examples/">example circuits</a>, and <a href="/download/">downloads for other systems</a>.</p>
<p class="note">${TRADEMARKS}</p>`,
  };

  return [features, online, download, mac, linux, ltspice, asc, kicad, ai, faq];
}

export function notFoundPage(): Page {
  return {
    path: "/404.html",
    title: "Page not found | TurboSpice",
    description: "This page doesn't exist.",
    h1: "Page not found",
    lead: "There is nothing at this address.",
    sources: SRC,
    noindex: true,
    body: `<div class="cta"><a class="btn" href="/">Open TurboSpice</a></div>
<ul><li><a href="/features/">Features</a></li><li><a href="/examples/">Example circuits</a></li><li><a href="/docs/">Documentation</a></li><li><a href="/download/">Download</a></li><li><a href="/faq/">FAQ</a></li></ul>`,
  };
}
