/**
 * One guide per analysis and core directive (`.tran`, `.ac`, `.dc`, `.op`,
 * `.step`, `.meas`, `.param`, `.noise`): what it does, its syntax from our
 * catalog, and a complete netlist that the build runs through the engine, so
 * the plot and the measured numbers on the page are what TurboSpice computes.
 * The text is our own writing (clean-room); nothing comes from vendor help.
 */
import catalogJson from "../../src/netlist/spiceCatalog.json";
import { keywordDoc } from "../../src/netlist/spiceDocText";
import { simulate, type Engine } from "./examples";
import { esc, type Crumb, type Page, type SiteInfo } from "./html";
import type { SiteFile } from "./index";

const DOCS: Crumb = { name: "Docs", path: "/docs/" };
const catalog = catalogJson as unknown as { dotCommands: { name: string; syntax: string[]; keywords: { name: string }[] }[] };

export interface Guide {
  /** `/docs/<slug>/`. */
  slug: string;
  directive: string;
  title: string;
  description: string;
  h1: string;
  lead: string;
  /** HTML: what the analysis is for. */
  intro: string;
  /** What each part of the syntax means: [term, explanation (HTML)]. */
  parts: [string, string][];
  /** The example's file name, e.g. `rc-step.cir`. */
  file: string;
  /** What the example circuit is (HTML, one paragraph). */
  about: string;
  netlist: string;
  /** Traces to plot; empty for an operating point. */
  traces: string[];
  /** HTML: how to read the result, checked against theory. */
  reading: string;
  /** Things that go wrong, as HTML list items. */
  pitfalls: string[];
  /** Slugs of related guides. */
  related: string[];
}

export const GUIDES: Guide[] = [
  {
    slug: "transient-analysis",
    directive: ".tran",
    title: "SPICE Transient Analysis (.tran): Syntax and Example",
    description: "How to run a SPICE transient analysis with .tran: stop time, start time, maximum timestep and modifiers, with an RC step response simulated in TurboSpice.",
    h1: "Transient analysis (.tran)",
    lead: "Simulate a circuit over time: the directive behind every waveform that has seconds on its x-axis.",
    intro: `<p>A transient analysis solves the circuit's voltages and currents from time zero to a stop time. The simulator first finds the DC operating point, then steps forward in time, choosing each step from how fast the signals are changing: short steps through an edge, long ones where nothing moves.</p>
<p>Use it for anything that depends on time: step responses, switching converters, oscillators, rectifiers, logic.</p>`,
    parts: [
      ["Tstop", "When the simulation ends. <code>.tran 8m</code> runs from 0 to 8 ms."],
      ["Tstep", "A print step from older SPICE versions. It doesn't set the solver's timestep; write <code>0</code> when you use the four-value form."],
      ["Tstart", "The time from which data is saved. The circuit is still simulated from 0, so this skips a start-up you don't want in the plot."],
      ["dTmax", "The longest step the solver may take. Set it when a waveform looks angular, for example to a fiftieth of a sine's period."],
    ],
    file: "rc-step.cir",
    about: `<p>A 5 V step into a 1 kΩ resistor and a 1 µF capacitor. The time constant is RC = 1 ms, so the output should reach 63% after 1 ms and settle after about five.</p>`,
    netlist: `* RC step response
V1 in 0 PULSE(0 5 1m 1u 1u 10m)
R1 in out 1k
C1 out 0 1u
.tran 8m
.meas tran t_rise TRIG V(out) VAL=0.5 RISE=1 TARG V(out) VAL=4.5 RISE=1
.meas tran v_final FIND V(out) AT=8m
.end`,
    traces: ["V(in)", "V(out)"],
    reading: `<p>The 10% to 90% rise time of a single RC is RC·ln(9) = 2.197 ms, which is what <code>t_rise</code> reports. Seven time constants after the step, the output is within 0.1% of 5 V.</p>`,
    pitfalls: [
      "<strong>Jagged sine waves.</strong> The solver takes long steps where it can. Give <code>dTmax</code> (the fourth value) to force more points.",
      "<strong>Nothing happens at the start.</strong> The run begins from the DC operating point, so a capacitor starts charged to its DC value. Add <code>uic</code> with <code>.ic</code> to start from a state you choose, or <code>startup</code> to ramp the supplies from zero.",
      "<strong>A long start-up hides the detail.</strong> Set <code>Tstart</code> to save only the part you want.",
    ],
    related: ["meas-measurements", "step-parameter-sweep", "ac-analysis"],
  },
  {
    slug: "ac-analysis",
    directive: ".ac",
    title: "SPICE AC Analysis (.ac): Bode Plots and Frequency Sweeps",
    description: "How to run a SPICE AC analysis with .ac: decade, octave and linear sweeps, AC sources, and reading gain and phase, with an RC filter simulated in TurboSpice.",
    h1: "AC analysis (.ac)",
    lead: "Sweep frequency and plot gain and phase: the analysis for filters, amplifiers and control loops.",
    intro: `<p>An AC analysis finds the DC operating point, replaces every nonlinear part by its small-signal model at that point, and solves the resulting linear circuit at each frequency of a sweep. The results are complex numbers: a magnitude and a phase per node.</p>
<p>Because the circuit is linearised, the source amplitude doesn't matter: an AC source of 1 makes every node voltage equal to the gain from that source. It also means AC analysis never shows clipping or slew limiting; use a transient run for those.</p>`,
    parts: [
      ["oct | dec | lin", "How the frequencies are spaced: per octave, per decade, or evenly. <code>dec</code> is the usual choice for a Bode plot."],
      ["Nsteps", "Points per decade or per octave; with <code>lin</code>, the total number of points."],
      ["StartFreq, EndFreq", "The range to sweep, in hertz. The start can't be 0 on a logarithmic sweep."],
      ["list", "Solve only at the frequencies listed."],
    ],
    file: "rc-lowpass.cir",
    about: `<p>A first-order RC low-pass filter with R = 1 kΩ and C = 100 nF. Its corner frequency is 1/(2πRC) = 1.59 kHz. The source needs <code>AC 1</code>: a source without an AC value is zero in this analysis.</p>`,
    netlist: `* RC low-pass filter
V1 in 0 AC 1
R1 in out 1k
C1 out 0 100n
.ac dec 50 10 1Meg
.meas ac f3db WHEN mag(V(out))=0.7071
.meas ac att_100k FIND V(out) AT=100k
.end`,
    traces: ["V(out)"],
    reading: `<p><code>f3db</code> is where the gain falls to 1/√2, and it lands on the calculated 1.59 kHz. Well above the corner a first-order filter falls 20 dB per decade: at 100 kHz, almost two decades up, the output is 36 dB down with the phase near −90°.</p>`,
    pitfalls: [
      "<strong>A flat line at zero.</strong> No source has an AC value. Add <code>AC 1</code> to the input source.",
      "<strong>Gain that looks too good.</strong> The analysis is linear around the bias point. An amplifier that would clip in reality shows its full small-signal gain here.",
      "<strong>A wrong bias point.</strong> Everything depends on the operating point. Check it with <code>.op</code> if the response looks odd.",
    ],
    related: ["operating-point", "noise-analysis", "param-parameters"],
  },
  {
    slug: "dc-sweep",
    directive: ".dc",
    title: "SPICE DC Sweep (.dc): Syntax and I-V Curve Example",
    description: "How to run a SPICE DC sweep with .dc: sweep a source over a range or list, nest sweeps, and plot transfer and I-V curves, with a diode curve simulated in TurboSpice.",
    h1: "DC sweep (.dc)",
    lead: "Step a source through a range and solve the DC circuit at each value: transfer curves and I-V characteristics.",
    intro: `<p>A DC sweep changes the value of a voltage or current source step by step and solves the DC operating point at each one. Capacitors are open and inductors are shorts, so the result shows the circuit's static behaviour: the I-V curve of a device, the transfer curve of an amplifier or logic gate, the dropout of a regulator.</p>
<p>A second and third source can be swept around the first, which gives a family of curves, such as a transistor's collector current against collector voltage for several base currents.</p>`,
    parts: [
      ["srcnam", "The source to sweep, for example <code>V1</code>."],
      ["start, stop, incr", "The range and the step between values."],
      ["oct | dec", "Sweep logarithmically instead; the last value is then the number of points per octave or decade."],
      ["list", "Use the values listed instead of a range."],
    ],
    file: "diode-iv.cir",
    about: `<p>A diode straight across a voltage source, swept from 0 to 0.8 V. The model is a plain junction with a saturation current of 10 fA and 0.5 Ω of series resistance.</p>`,
    netlist: `* Diode I-V curve
V1 a 0 0
D1 a 0 DX
.model DX D(Is=1e-14 Rs=0.5)
.dc V1 0 0.8 0.005
.meas dc i_at_700mV FIND I(D1) AT=0.7
.meas dc v_at_1mA FIND V(a) WHEN I(D1)=1m
.end`,
    traces: ["I(D1)"],
    reading: `<p>The current follows the diode equation I = Is·(e<sup>V/Vt</sup> − 1) with Vt ≈ 25.9 mV at 27 °C: it is 1 mA at about 0.655 V and multiplies by ten for each further 60 mV, until the series resistance starts to flatten the curve.</p>`,
    pitfalls: [
      "<strong>Hysteresis doesn't show.</strong> Each point is an independent DC solution. For a Schmitt trigger or a latch, ramp the source slowly in a transient run instead.",
      "<strong>A coarse curve.</strong> The step is fixed. Make <code>incr</code> smaller where the curve bends sharply.",
    ],
    related: ["operating-point", "step-parameter-sweep", "meas-measurements"],
  },
  {
    slug: "operating-point",
    directive: ".op",
    title: "SPICE Operating Point (.op): DC Bias Analysis Explained",
    description: "What the SPICE .op directive does: it solves the DC bias point with capacitors open and inductors shorted. With a transistor bias example solved in TurboSpice.",
    h1: "Operating point (.op)",
    lead: "Solve the DC bias point: every node voltage and branch current with the circuit at rest.",
    intro: `<p>The operating point is the circuit's DC solution: sources at their DC values, capacitors treated as open circuits and inductors as shorts. It is the first step of nearly every other analysis; <code>.op</code> asks for it alone.</p>
<p>Use it to check a bias network before going further. If a transistor that should be amplifying is saturated or cut off, the AC and transient results built on that point will be wrong too.</p>`,
    parts: [["(no arguments)", "<code>.op</code> takes none. The result is one value per node voltage and device current."]],
    file: "npn-bias.cir",
    about: `<p>An NPN transistor biased by a divider from 12 V, with an emitter resistor to set the current. By hand: the divider gives about 2.1 V at the base, the emitter sits a diode drop below, and that voltage across 470 Ω sets the emitter current.</p>`,
    netlist: `* NPN bias point
VCC vcc 0 12
R1 vcc b 47k
R2 b 0 10k
RC vcc c 2.2k
RE e 0 470
Q1 c b e QX
.model QX NPN(Is=1e-14 Bf=200)
.op
.end`,
    traces: [],
    reading: `<p>The collector sits between the emitter and the supply, so the transistor is in its active region with room to swing both ways. The base voltage is a little below the unloaded divider's 2.1 V because the base current flows through the divider.</p>`,
    pitfalls: [
      "<strong>More than one answer.</strong> A latch or an oscillator has several DC solutions. Steer the solver towards one with <code>.nodeset</code>, or pin a node with <code>.ic</code>.",
      "<strong>A floating node.</strong> A node with no DC path to ground (between two capacitors, say) has no defined DC voltage. Give it a path, such as a large resistor.",
    ],
    related: ["dc-sweep", "ac-analysis", "transient-analysis"],
  },
  {
    slug: "step-parameter-sweep",
    directive: ".step",
    title: "SPICE Parameter Sweep (.step param): Syntax and Example",
    description: "How to sweep a component value in SPICE with .step: step a parameter, source, temperature or model value over a range or list, with an RC example run in TurboSpice.",
    h1: "Parameter sweeps (.step)",
    lead: "Run the same analysis for several values of a component, source or temperature, and compare the curves.",
    intro: `<p><code>.step</code> repeats the circuit's analysis once for each value of something: a parameter, an independent source, the temperature or a model parameter. Each run becomes one curve in the plot, so you can see at a glance how a value changes the behaviour.</p>
<p>To step a component value, give the component a parameter in braces, such as <code>{R}</code>, and step that parameter.</p>`,
    parts: [
      ["param &lt;name&gt;", "Step a parameter. The parameter also needs a <code>.param</code> line giving it a starting value."],
      ["&lt;Vname&gt; | &lt;Iname&gt;", "Step the value of an independent source."],
      ["temp", "Step the circuit temperature, in °C."],
      ["start, end, incr", "A linear range. With <code>oct</code> or <code>dec</code> the last value is points per octave or decade."],
      ["list", "The values to use, one run each."],
    ],
    file: "rc-step-sweep.cir",
    about: `<p>The RC step response again, with the resistor taking three values. The time constant RC is 1 ms, 2 ms and 5 ms in turn.</p>`,
    netlist: `* RC step response for three resistor values
.param R=1k
V1 in 0 PULSE(0 5 1m 1u 1u 20m)
R1 in out {R}
C1 out 0 1u
.step param R list 1k 2k 5k
.tran 15m
.meas tran t_63 WHEN V(out)=3.1606
.end`,
    traces: ["V(out)"],
    reading: `<p>A <code>.meas</code> in a stepped run reports one value per step. The output reaches 63.2% of 5 V one time constant after the step at 1 ms: at 2 ms, 3 ms and 6 ms.</p>`,
    pitfalls: [
      "<strong>The value isn't stepped.</strong> The component must use the parameter in braces: <code>R1 in out {R}</code>, not <code>R1 in out R</code>.",
      "<strong>Too many runs.</strong> Up to three <code>.step</code> lines nest, and the run count is their product.",
    ],
    related: ["param-parameters", "meas-measurements", "transient-analysis"],
  },
  {
    slug: "meas-measurements",
    directive: ".meas",
    title: "SPICE .meas Examples: Rise Time, Overshoot, Average, RMS",
    description: "How to use the SPICE .meas directive: measure rise time, peak, overshoot, average and RMS, values at a point and crossings, with examples run in TurboSpice.",
    h1: "Measurements (.meas)",
    lead: "Turn a waveform into numbers: rise time, overshoot, average, RMS, the time of a crossing.",
    intro: `<p><code>.meas</code> (or <code>.measure</code>) evaluates the results after the run and writes numbers to the log. A measurement is repeatable in a way that reading a cursor isn't, and in a <code>.step</code> run it gives one value per step.</p>
<p>There are two kinds. One reports a value <em>at a point</em>: <code>FIND</code> an expression <code>AT</code> a time, or <code>WHEN</code> a condition becomes true. The other works <em>over an interval</em>: <code>AVG</code>, <code>RMS</code>, <code>MIN</code>, <code>MAX</code>, <code>PP</code> or <code>INTEG</code>, optionally between <code>FROM</code> and <code>TO</code> or between a <code>TRIG</code> and a <code>TARG</code> event.</p>`,
    parts: [
      ["tran | ac | dc | op | noise | tf", "The analysis the measurement belongs to. It is skipped for any other."],
      ["name", "Your name for the result. Later measurements can use it in expressions."],
      ["FIND … AT / WHEN", "The value of an expression at an x value, or when a condition is met."],
      ["TRIG … TARG", "The interval between two events, each a signal crossing a value. With nothing else, the result is the time between them."],
      ["RISE | FALL | CROSS", "Which crossing to use: the Nth rising, falling or either. <code>LAST</code> picks the final one."],
      ["PARAM", "An expression of earlier results."],
    ],
    file: "rlc-step.cir",
    about: `<p>A 1 V step into a series RLC circuit: 20 Ω, 1 mH and 1 µF, with the output across the capacitor. Its damping ratio is (R/2)·√(C/L) = 0.316, so the output overshoots and rings before settling.</p>`,
    netlist: `* Series RLC step response
V1 in 0 PULSE(0 1 0 1u 1u 10m)
R1 in a 20
L1 a out 1m
C1 out 0 1u
.tran 0 3m 0 1u
.meas tran v_peak MAX V(out)
.meas tran overshoot_pct PARAM (v_peak-1)*100
.meas tran t_first WHEN V(out)=1 RISE=1
.meas tran t_rise TRIG V(out) VAL=0.1 RISE=1 TARG V(out) VAL=0.9 RISE=1
.meas tran v_avg AVG V(out) FROM 2m TO 3m
.meas tran i_rms RMS I(L1) FROM 0 TO 1m
.end`,
    traces: ["V(in)", "V(out)"],
    reading: `<p>For a second-order system the overshoot is e<sup>−πζ/√(1−ζ²)</sup>: 35% for ζ = 0.316, which is what <code>overshoot_pct</code> reports. By 2 ms the ringing has died away, so the average over the last millisecond is the final value of 1 V.</p>`,
    pitfalls: [
      "<strong>A measurement fails.</strong> The condition never happened inside the simulated range: the signal didn't cross the value, or there was no Nth edge. The log says which one failed.",
      "<strong>The start-up spoils the average.</strong> Limit the interval with <code>FROM</code> and <code>TO</code>, or skip early events with <code>TD</code>.",
      "<strong>Coarse timing.</strong> Crossing times are interpolated between solved points. For tight timing, limit the timestep in <code>.tran</code>.",
    ],
    related: ["transient-analysis", "step-parameter-sweep", "ac-analysis"],
  },
  {
    slug: "param-parameters",
    directive: ".param",
    title: "SPICE .param: Parameters and Expressions in a Netlist",
    description: "How to use .param in SPICE: define named values, compute component values with expressions in braces, and combine with .step, with an example run in TurboSpice.",
    h1: "Parameters (.param)",
    lead: "Name your values and let the netlist do the arithmetic: component values computed from design targets.",
    intro: `<p><code>.param</code> defines a named value. Anywhere a number is expected, an expression in braces can use it: <code>{R}</code>, <code>{2*R}</code>, <code>{1/(2*pi*fc*C)}</code>. The expression is evaluated before the simulation starts.</p>
<p>Parameters put the design intent in the file. Instead of a resistor of 1.59 kΩ whose reason is lost, the netlist says the corner frequency is 1 kHz and derives the resistor. Change the target and every dependent value follows. A parameter can also be swept with <code>.step</code> or passed into a subcircuit.</p>`,
    parts: [
      ["name=expr", "A parameter and its value. Several can share a line. An expression may use other parameters, in any order."],
      ["{ … }", "Braces mark an expression where a value is expected, in a component value or another directive."],
      ["Functions", `Expressions can use constants such as <code>pi</code> and the functions in the <a href="/docs/spice-functions/">function reference</a>; <code>.func</code> defines your own.`],
    ],
    file: "rc-designed.cir",
    about: `<p>An RC low-pass filter specified by its corner frequency. The resistor is computed from <code>fc</code> and <code>C</code>, so it comes out at 1.59 kΩ without anyone typing that number.</p>`,
    netlist: `* RC low-pass designed from its corner frequency
.param fc=1k C=100n
.param R={1/(2*pi*fc*C)}
V1 in 0 AC 1
R1 in out {R}
C1 out 0 {C}
.ac dec 100 10 100k
.meas ac f3db WHEN mag(V(out))=0.7071
.end`,
    traces: ["V(out)"],
    reading: `<p>The measured −3 dB point is the 1 kHz that was asked for. Change <code>fc</code> to 5k and run again: the resistor follows, and so does the corner.</p>`,
    pitfalls: [
      "<strong>Missing braces.</strong> <code>R1 in out R</code> isn't the parameter; write <code>{R}</code>.",
      "<strong>M is milli.</strong> In SPICE, <code>1M</code> is one milli. Write <code>1Meg</code> for a million.",
    ],
    related: ["step-parameter-sweep", "ac-analysis", "meas-measurements"],
  },
  {
    slug: "noise-analysis",
    directive: ".noise",
    title: "SPICE Noise Analysis (.noise): Syntax and Worked Example",
    description: "How to run a SPICE noise analysis with .noise: output noise density, input-referred noise and total RMS noise, with a resistor example checked against 4kTR in TurboSpice.",
    h1: "Noise analysis (.noise)",
    lead: "Find how much noise a circuit adds: the noise density at an output over frequency, and the same referred to the input.",
    intro: `<p>A noise analysis works on the same linearised circuit as an AC analysis. Every resistor and semiconductor contributes its own noise source; the simulator carries each one to the output you name and adds their powers. The result is a noise voltage density in V/√Hz against frequency.</p>
<p>It also divides the output noise by the gain from the source you name, giving the input-referred noise: the figure to compare with your signal.</p>`,
    parts: [
      ["V(out[,ref])", "The output node where noise is summed, optionally against a reference node."],
      ["src", "The input source. Input-referred noise is the output noise divided by the gain from this source."],
      ["oct | dec | lin, Nsteps, StartFreq, EndFreq", "The frequency sweep, as for <code>.ac</code>."],
    ],
    file: "resistor-noise.cir",
    about: `<p>Two 10 kΩ resistors as a divider. Seen from the output they are in parallel, 5 kΩ, so the output noise density should be √(4kTR) for 5 kΩ: 9.1 nV/√Hz at 27 °C.</p>`,
    netlist: `* Thermal noise of a resistive divider
V1 in 0 0
R1 in out 10k
R2 out 0 10k
.noise V(out) V1 dec 10 1 100k
.meas noise en_1k FIND V(onoise) AT=1k
.meas noise vn_total INTEG V(onoise)
.end`,
    traces: ["V(onoise)", "V(inoise)"],
    reading: `<p><code>V(onoise)</code> is the density at the output, the calculated 9.1 nV/√Hz, and flat because resistor noise is white. <code>V(inoise)</code> is twice that, since the divider's gain is one half. <code>INTEG</code> on a noise result gives the total RMS noise over the band: 9.1 nV/√Hz × √(100 kHz) = 2.9 µV.</p>`,
    pitfalls: [
      "<strong>Total noise needs a band.</strong> A density means little until it is integrated over the bandwidth that follows. Sweep the range your system passes.",
      "<strong>Ideal sources are silent.</strong> A voltage source or a behavioural source adds no noise. Model a noisy reference by giving it a series resistor.",
    ],
    related: ["ac-analysis", "operating-point", "meas-measurements"],
  },
];

/** The `.meas` part of a log: result lines, and a stepped measurement's table. */
export function measureBlock(log: string): string {
  const out: string[] = [];
  let table = false;
  for (const l of log.split(/\r?\n/)) {
    if (/^Measurement: /.test(l)) table = true;
    else if (table && !/^\s+\S/.test(l)) table = false;
    if (table || /^[a-z_]\w*(: .+=|=)/i.test(l)) out.push(l.replace(/\t/g, "    "));
  }
  return out.join("\n");
}

const path = (slug: string) => `/docs/${slug}/`;

/** The guide pages with their netlist and plot files. Throws if a guide's netlist doesn't run. */
export async function buildGuides(engine: Engine, site: SiteInfo): Promise<{ pages: Page[]; files: SiteFile[]; images: Map<string, string[]> }> {
  const pages: Page[] = [];
  const files: SiteFile[] = [];
  const images = new Map<string, string[]>();
  for (const g of GUIDES) {
    const cmd = catalog.dotCommands.find((c) => c.name === g.directive);
    if (!cmd) throw new Error(`guide ${g.slug}: no ${g.directive} in the catalog`);
    const sim = await simulate(engine, g.file, `${g.netlist}\n`, g.traces, `${g.h1}: simulated in TurboSpice`);
    const base = path(g.slug);
    files.push({ fileName: `docs/${g.slug}/${g.file}`, source: `${g.netlist}\n` });
    let result = "";
    if (sim.plot) {
      files.push({ fileName: `docs/${g.slug}/plot.svg`, source: sim.plot.svg });
      images.set(base, [`${site.url}${base}plot.svg`]);
      const [, w, h] = /width="([\d.]+)" height="([\d.]+)"/.exec(sim.plot.svg) ?? ["", "760", "340"];
      const what = sim.plot.traces.join(" and ");
      result += `<figure><img src="${base}plot.svg" width="${w}" height="${h}" loading="lazy" alt="${esc(`${sim.plot.kind}: plot of ${what} for the example netlist`)}"><figcaption>${esc(`${what}, simulated by TurboSpice ${site.version}.`)}</figcaption></figure>\n`;
    } else if (g.traces.length) throw new Error(`guide ${g.slug}: nothing to plot for ${g.traces.join(", ")}`);
    if (sim.op) result += `<table><thead><tr><th>Quantity</th><th>Value</th></tr></thead><tbody>\n${sim.op.map(([n, v]) => `<tr><td><code>${esc(n)}</code></td><td>${esc(v)}</td></tr>`).join("\n")}\n</tbody></table>\n`;
    const meas = measureBlock(sim.log);
    if (meas) result += `<p>The measurements, as TurboSpice writes them to the log:</p>\n<pre><code>${esc(meas)}</code></pre>\n`;
    else if (/^\.meas/m.test(g.netlist)) throw new Error(`guide ${g.slug}: no .meas results in the log`);
    const mods = cmd.keywords.map((k): [string, string | undefined] => [k.name, keywordDoc(g.directive, k.name)]).filter((m): m is [string, string] => !!m[1]);
    const related = g.related.map((s) => {
      const r = GUIDES.find((x) => x.slug === s);
      if (!r) throw new Error(`guide ${g.slug}: no related guide ${s}`);
      return `<li><a href="${path(s)}">${esc(r.h1)}</a>: ${esc(r.lead)}</li>`;
    });
    const body = `<ul class="toc"><li><a href="#what">What it does</a></li><li><a href="#syntax">Syntax</a></li><li><a href="#example">Worked example</a></li><li><a href="#result">Result</a></li><li><a href="#pitfalls">Common problems</a></li><li><a href="#related">Related</a></li></ul>
<h2 id="what">What it does</h2>
${g.intro}
<h2 id="syntax">Syntax</h2>
<pre><code>${esc(cmd.syntax.join("\n"))}</code></pre>
<table><thead><tr><th>Part</th><th>Meaning</th></tr></thead><tbody>
${g.parts.map(([t, d]) => `<tr><td><code>${t}</code></td><td>${d}</td></tr>`).join("\n")}
</tbody></table>
${mods.length ? `<h3>Keywords</h3>\n<table><thead><tr><th>Keyword</th><th>Effect</th></tr></thead><tbody>\n${mods.map(([k, d]) => `<tr><td><code>${esc(k)}</code></td><td>${esc(d)}</td></tr>`).join("\n")}\n</tbody></table>` : ""}
<p>In a schematic, press <kbd>.</kbd> and type the directive; in a netlist, write it on a line of its own. TurboSpice reads the LTspice dialect, so a line that works there works here.</p>
<h2 id="example">Worked example</h2>
${g.about}
<pre><code>${esc(g.netlist)}</code></pre>
<p><a href="${base}${g.file}" download>Download ${esc(g.file)}</a> and open it in <a href="/">TurboSpice</a> (File ▸ Open), or paste the text into a new netlist, then run it.</p>
<h2 id="result">Result</h2>
${result}${g.reading}
<h2 id="pitfalls">Common problems</h2>
<ul>${g.pitfalls.map((p) => `<li>${p}</li>`).join("")}</ul>
<h2 id="related">Related</h2>
<ul>${related.join("")}<li><a href="/docs/spice-directives/#${g.directive.slice(1)}">${esc(g.directive)} in the directive reference</a>, with every other dot command.</li><li><a href="/examples/">Example circuits</a> that use it.</li></ul>`;
    pages.push({
      path: base,
      title: g.title,
      description: g.description,
      h1: g.h1,
      lead: g.lead,
      crumbs: [DOCS],
      sources: ["app/build/site/guides.ts", "app/src/netlist/spiceCatalog.json"],
      priority: 0.8,
      ogType: "article",
      jsonLd: [
        {
          "@context": "https://schema.org",
          "@type": "TechArticle",
          headline: g.h1,
          description: g.description,
          url: site.url + base,
          ...(sim.plot ? { image: [`${site.url}${base}plot.svg`] } : {}),
          about: `SPICE ${g.directive} directive`,
          author: { "@id": `${site.url}/#organization` },
          publisher: { "@id": `${site.url}/#organization` },
        },
      ],
      body,
    });
  }
  return { pages, files, images };
}

/** `[directive, guide path, guide heading]`, for the reference to link each directive to its guide. */
export const GUIDE_LINKS: [string, string, string][] = GUIDES.map((g) => [g.directive, path(g.slug), g.h1]);

/** Cards for the docs index. */
export function guideCards(): string {
  return GUIDES.map((g) => `<li><a class="card" href="${path(g.slug)}"><h3>${esc(g.h1)}</h3><p>${esc(g.lead)}</p></a></li>`).join("");
}
