/**
 * The site's documentation pages, built from what the app itself ships: the
 * Help panel's guide topics (src/app/help/guide.ts), our directive, function
 * and option notes (src/netlist/spiceDocText.ts) and the syntax catalog
 * (src/netlist/spiceCatalog.json). All of it is our own writing (clean-room).
 */
import { GUIDE } from "../../src/app/help/guide";
import { PROFILE_TABLES, PROFILES } from "../../src/commands/presets";
import catalogJson from "../../src/netlist/spiceCatalog.json";
import { DOT_COMMAND_DOCS, FUNCTION_DOCS, MODEL_TYPE_DOCS, OPTION_DOCS, SOURCE_FUNCTION_DOCS } from "../../src/netlist/spiceDocText";
import { GUIDE_LINKS, guideCards } from "./guides";
import { esc, type Crumb, type Page } from "./html";

interface Catalog {
  dotCommands: { name: string; aliases: string[]; syntax: string[] }[];
  options: { name: string; default?: string; type: string; unit?: string }[];
  functions: { name: string; signatures: string[]; contexts: string[] }[];
  elements: { letter: string; kind: string; syntax: string[] }[];
  modelTypes: { type: string; aliases?: string[]; letters: string[]; levels?: string[] }[];
  specialVariables: { name: string; contexts: string[]; value?: string }[];
}
const catalog = catalogJson as unknown as Catalog;

const DOCS: Crumb = { name: "Docs", path: "/docs/" };
const SRC = ["app/src/netlist/spiceCatalog.json", "app/src/netlist/spiceDocText.ts", "app/build/site/docs.ts"];
const anchor = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "x";
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const pick = (docs: Readonly<Record<string, string>>, key: string): string => docs[key] ?? docs[key.toLowerCase()] ?? docs[key.toUpperCase()] ?? "";

/** One worked line per common directive (ours; standard SPICE syntax). */
const DIRECTIVE_EXAMPLES: Record<string, string[]> = {
  ".ac": [".ac dec 50 10 1Meg"],
  ".dc": [".dc V1 0 5 0.1"],
  ".four": [".four 1k V(out)"],
  ".func": [".func par(a,b) {a*b/(a+b)}"],
  ".global": [".global VCC"],
  ".ic": [".ic V(out)=0 I(L1)=0"],
  ".include": [".include models.lib"],
  ".lib": [".lib opamps.lib"],
  ".meas": [".meas tran vavg AVG V(out) FROM 60m TO 100m", ".meas tran trise TRIG V(out) VAL=0.1 RISE=1 TARG V(out) VAL=0.9 RISE=1", ".meas ac f3db WHEN mag(V(out))=0.7071"],
  ".model": [".model DR D(Is=1n Rs=0.1 N=1.8 Cjo=20p)"],
  ".nodeset": [".nodeset V(out)=2.5"],
  ".noise": [".noise V(out) V1 dec 10 1 1Meg"],
  ".op": [".op"],
  ".options": [".options reltol=1e-4 maxstep=1u"],
  ".param": [".param R=1k C=100n fc=1/(2*pi*R*C)"],
  ".save": [".save V(out) I(R1)"],
  ".step": [".step param R list 500 1k 2k", ".step dec param C 1n 1u 3", ".step temp -40 125 55"],
  ".subckt": [".subckt divider in out gnd\nR1 in out 10k\nR2 out gnd 10k\n.ends divider"],
  ".temp": [".temp 25 85"],
  ".tf": [".tf V(out) V1"],
  ".tran": [".tran 10m", ".tran 0 2m 0 40n"],
};

/** Help text → HTML, with `[[command.id]]` filled from the TurboSpice keyboard profile (PC keys). */
function guideHtml(body: string[]): string {
  const keys = new Map<string, string>();
  for (const b of PROFILE_TABLES.turbospice("windows")) if (b.keys.length && !keys.has(b.command)) keys.set(b.command, b.keys[0]);
  const text = (raw: string) =>
    esc(raw.replace(/\[\[([a-z]+\.[A-Za-z]+)\]\]/g, (_, c: string) => keys.get(c) ?? "its key in Settings ▸ Keyboard")).replace(
      /\b((?:(?:Ctrl|Alt|Shift)\+)+(?:[A-Z0-9]|F\d{1,2}|Backspace|Insert|Space)|F\d{1,2})(?![\w+])/g,
      "<kbd>$1</kbd>",
    );
  const out: string[] = [];
  let list: string[] = [];
  const flush = () => {
    if (list.length) out.push(`<ul>${list.map((l) => `<li>${text(l)}</li>`).join("")}</ul>`);
    list = [];
  };
  for (const p of body) {
    if (p.startsWith("- ")) {
      list.push(p.slice(2));
      continue;
    }
    flush();
    out.push(p.startsWith("`") && p.endsWith("`") ? `<pre><code>${esc(p.slice(1, -1))}</code></pre>` : `<p>${text(p)}</p>`);
  }
  flush();
  return out.join("\n");
}

function userGuide(): Page {
  const toc = GUIDE.map((t) => `<li><a href="#${anchor(t.id)}">${esc(t.title)}</a></li>`).join("");
  const sections = GUIDE.map((t) => `<h2 id="${anchor(t.id)}">${esc(t.title)}</h2>\n${guideHtml(t.body)}`).join("\n");
  const profiles = PROFILES.map((p) => `<tr><td>${esc(p.label)}</td><td>${esc(p.blurb)}</td><td>${p.sample.map((s) => `${esc(s.label)} <kbd>${esc(s.key)}</kbd>`).join(", ")}</td></tr>`).join("");
  return {
    path: "/docs/user-guide/",
    title: "TurboSpice User Guide: Schematics, Simulation and Waveforms",
    description: "How to use TurboSpice: draw a schematic, place and wire parts, add SPICE directives, run a simulation, probe results and read the waveform viewer.",
    h1: "TurboSpice user guide",
    lead: "From an empty sheet to a plotted waveform: drawing, wiring, running and probing. The same guide is in the app under Help.",
    crumbs: [DOCS],
    sources: ["app/src/app/help/guide.ts", "app/src/commands/presets.ts", "app/build/site/docs.ts"],
    priority: 0.8,
    ogType: "article",
    body: `<p class="note">Keys are written as on Windows and Linux, in the default TurboSpice keyboard profile. On macOS, <kbd>Ctrl</kbd> is ⌘ and <kbd>Alt</kbd> is ⌥.</p>
<ul class="toc">${toc}<li><a href="#profiles">Keyboard profiles</a></li></ul>
${sections}
<h2 id="profiles">Keyboard profiles</h2>
<p>Pick the profile that matches the editor you know. Every key can be changed in Settings ▸ Keyboard.</p>
<table><thead><tr><th>Profile</th><th>What it is</th><th>Sample keys</th></tr></thead><tbody>${profiles}</tbody></table>
<h2>Next</h2>
<ul><li><a href="/docs/spice-directives/">SPICE directives</a>: <code>.tran</code>, <code>.ac</code>, <code>.step</code>, <code>.meas</code> and the rest.</li><li><a href="/examples/">Example circuits</a> you can open and run.</li><li><a href="/">Open TurboSpice</a> in your browser.</li></ul>`,
  };
}

function directives(): Page {
  const cmds = catalog.dotCommands;
  const toc = cmds.map((c) => `<li><a href="#${anchor(c.name)}"><code>${esc(c.name)}</code></a></li>`).join("");
  const body = cmds
    .map((c) => {
      const ex = DIRECTIVE_EXAMPLES[c.name];
      const guide = GUIDE_LINKS.find(([d]) => d === c.name);
      return `<h2 id="${anchor(c.name)}"><code>${esc(c.name)}</code>${c.aliases.length ? ` <small>(also ${c.aliases.map((a) => `<code>${esc(a)}</code>`).join(", ")})</small>` : ""}</h2>
<p>${esc(pick(DOT_COMMAND_DOCS, c.name))}</p>
${c.syntax.length ? `<h3>Syntax</h3>\n<pre><code>${esc(c.syntax.join("\n"))}</code></pre>` : ""}
${ex ? `<h3>Example</h3>\n<pre><code>${esc(ex.join("\n"))}</code></pre>` : ""}
${guide ? `<p>Guide with a worked example: <a href="${guide[1]}">${esc(guide[2])}</a>.</p>` : ""}`;
    })
    .join("\n");
  return {
    path: "/docs/spice-directives/",
    title: "SPICE Directives Reference: .tran, .ac, .dc, .step, .meas, .param",
    description: `Syntax and examples for ${cmds.length} SPICE dot commands in the LTspice dialect that TurboSpice reads: .tran, .ac, .dc, .op, .noise, .step, .meas, .param, .model, .subckt and more.`,
    h1: "SPICE directives reference",
    lead: "The dot commands of the LTspice netlist dialect that TurboSpice reads: what each one does, its syntax, and an example line.",
    crumbs: [DOCS],
    sources: SRC,
    priority: 0.8,
    ogType: "article",
    body: `<p>A directive is a line starting with a dot. In a schematic, place one with the <kbd>.</kbd> key; in a netlist, write it on its own line. Square brackets mark optional parts and angle brackets mark values you supply. Numbers take engineering suffixes (<code>k</code>, <code>Meg</code>, <code>m</code>, <code>u</code>, <code>n</code>, <code>p</code>, <code>f</code>); note that <code>M</code> means milli, not mega.</p>
<ul class="toc">${toc}</ul>
${body}`,
  };
}

const CONTEXT: Record<string, string> = { behavioral: "B-source expressions", param: ".param and {…} expressions", waveform: "waveform math" };

function functions(): Page {
  const rows = catalog.functions
    .map((f) => `<tr id="${anchor(f.name)}"><td>${f.signatures.map((s) => `<code>${esc(s)}</code>`).join("<br>")}</td><td>${esc(pick(FUNCTION_DOCS, f.name))}</td><td>${esc(f.contexts.map((c) => CONTEXT[c] ?? c).join("; "))}</td></tr>`)
    .join("\n");
  const vars = catalog.specialVariables.map((v) => `<tr><td><code>${esc(v.name)}</code></td><td>${v.value ? `<code>${esc(v.value)}</code>` : ""}</td><td>${esc(v.contexts.map((c) => CONTEXT[c] ?? c).join("; "))}</td></tr>`).join("\n");
  return {
    path: "/docs/spice-functions/",
    title: "SPICE Expression Functions: B-Sources, .param and Waveform Math",
    description: `The ${catalog.functions.length} functions TurboSpice accepts in behavioral sources, .param expressions and waveform math: abs, limit, if, table, delay, sqrt, pwr and more.`,
    h1: "SPICE expression functions",
    lead: "Functions you can use in behavioral (B) sources, in .param and curly-brace expressions, and in the waveform viewer's trace math.",
    crumbs: [DOCS],
    sources: SRC,
    priority: 0.7,
    ogType: "article",
    body: `<p>The same expression language is used in three places, and not every function is available in each: the last column says where. An example behavioral source: <code>B1 out 0 V=limit(V(in)*10, -5, 5)</code>.</p>
<h2 id="functions">Functions</h2>
<table><thead><tr><th>Function</th><th>What it returns</th><th>Where</th></tr></thead><tbody>
${rows}
</tbody></table>
<h2 id="constants">Constants and special variables</h2>
<table><thead><tr><th>Name</th><th>Value</th><th>Where</th></tr></thead><tbody>
${vars}
</tbody></table>
<p>See also the <a href="/docs/spice-directives/#param"><code>.param</code></a> and <a href="/docs/spice-directives/#func"><code>.func</code></a> directives.</p>`,
  };
}

function options(): Page {
  const rows = catalog.options
    .map((o) => `<tr id="${anchor(o.name)}"><td><code>${esc(o.name)}</code></td><td>${esc(pick(OPTION_DOCS, o.name))}</td><td>${o.default !== undefined ? `<code>${esc(o.default)}</code>${o.unit ? ` ${esc(o.unit)}` : ""}` : ""}</td></tr>`)
    .join("\n");
  return {
    path: "/docs/spice-options/",
    title: "SPICE .options Reference: reltol, abstol, gmin, method, maxstep",
    description: `The ${catalog.options.length} simulator options of the LTspice dialect that TurboSpice reads on a .options line, with what each one controls and its default value.`,
    h1: "Simulator options (.options)",
    lead: "Tolerances, integration settings and output controls set with a .options line, with their defaults.",
    crumbs: [DOCS],
    sources: SRC,
    priority: 0.6,
    ogType: "article",
    body: `<p>Set options on a directive line, several at a time: <code>.options reltol=1e-4 abstol=1p</code>. A flag option is turned on by naming it. Most circuits need none of these; tightening <code>reltol</code> is the usual first step when a result looks noisy.</p>
<table><thead><tr><th>Option</th><th>What it controls</th><th>Default</th></tr></thead><tbody>
${rows}
</tbody></table>
<p>See the <a href="/docs/spice-directives/#options"><code>.options</code></a> directive.</p>`,
  };
}

function elements(): Page {
  const els = catalog.elements.filter((e) => /^[A-Z]$/.test(e.letter));
  const toc = els.map((e) => `<li><a href="#${anchor(`element-${e.letter}`)}"><code>${e.letter}</code> ${esc(cap(e.kind))}</a></li>`).join("");
  const body = els.map((e) => `<h3 id="${anchor(`element-${e.letter}`)}"><code>${e.letter}</code>: ${esc(cap(e.kind))}</h3>\n${e.syntax.length ? `<pre><code>${esc(e.syntax.join("\n"))}</code></pre>` : ""}`).join("\n");
  const models = catalog.modelTypes
    .map(
      (m) =>
        `<tr><td><code>${esc(m.type)}</code>${m.aliases?.length ? `, ${m.aliases.map((a) => `<code>${esc(a)}</code>`).join(", ")}` : ""}</td><td>${m.letters.map((l) => `<code>${esc(l)}</code>`).join(", ")}</td><td>${esc(pick(MODEL_TYPE_DOCS, m.type))}</td><td>${esc((m.levels ?? []).join(", "))}</td></tr>`,
    )
    .join("\n");
  const sources = Object.entries(SOURCE_FUNCTION_DOCS)
    .map(([k, v]) => `<tr><td><code>${esc(k)}</code></td><td>${esc(v)}</td></tr>`)
    .join("\n");
  return {
    path: "/docs/spice-elements/",
    title: "SPICE Netlist Elements, Source Waveforms and Model Types",
    description: "Netlist syntax for every circuit element letter (R, C, L, D, Q, M, V, I, B, X…), the source waveforms PULSE, SINE, PWL and EXP, and the .model types TurboSpice reads.",
    h1: "Circuit elements, sources and model types",
    lead: "How each line of a SPICE netlist is written: the element letters, the waveforms of voltage and current sources, and the device types a .model line can define.",
    crumbs: [DOCS],
    sources: SRC,
    priority: 0.7,
    ogType: "article",
    body: `<p>The first letter of a netlist line names the kind of element. After the name come its nodes, then its value or model. For example, <code>R1 out 0 1k</code> is a 1 kΩ resistor from <code>out</code> to ground.</p>
<h2 id="elements">Elements</h2>
<ul class="toc">${toc}</ul>
${body}
<h2 id="sources">Source waveforms</h2>
<p>A <code>V</code> or <code>I</code> source can be a constant, or one of these time functions. For example, <code>V1 in 0 PULSE(0 5 0 1n 1n 5u 10u)</code> is a 100 kHz square wave, and <code>V2 in 0 SINE(0 1 1k)</code> is a 1 V, 1 kHz sine. Add <code>AC 1</code> to make it the stimulus of an AC analysis.</p>
<table><thead><tr><th>Waveform</th><th>What it does</th></tr></thead><tbody>
${sources}
</tbody></table>
<h2 id="models">Model types</h2>
<p>A <a href="/docs/spice-directives/#model"><code>.model</code></a> line names a set of device parameters. These are the types it can define, the element letters that use them, and the model levels available.</p>
<table><thead><tr><th>Type</th><th>Element</th><th>Device</th><th>Levels</th></tr></thead><tbody>
${models}
</tbody></table>`,
  };
}

export function docsPages(): Page[] {
  const pages = [userGuide(), directives(), elements(), functions(), options()];
  const index: Page = {
    path: "/docs/",
    title: "TurboSpice Documentation: User Guide and SPICE Reference",
    description: "TurboSpice documentation: the user guide for the schematic editor and waveform viewer, and a SPICE reference for directives, elements, functions and options.",
    h1: "TurboSpice documentation",
    lead: "A guide to the app and a reference for the SPICE netlist language it simulates.",
    sources: ["app/build/site/docs.ts"],
    priority: 0.8,
    body: `<h2>The app and the language</h2>
<ul class="grid">${pages.map((p) => `<li><a class="card" href="${p.path}"><h3>${esc(p.h1)}</h3><p>${esc(p.lead ?? p.description)}</p></a></li>`).join("")}
<li><a class="card" href="/examples/"><h3>Example circuits</h3><p>Circuits with schematics, netlists and simulated results, each one click from running in your browser.</p></a></li>
<li><a class="card" href="/ai/"><h3>AI assistants (MCP)</h3><p>Connect Claude, Codex or another MCP client so it can edit schematics, run simulations and read results.</p></a></li>
<li><a class="card" href="/faq/"><h3>FAQ</h3><p>Short answers about files, compatibility, the browser version and the desktop app.</p></a></li></ul>
<h2>Analysis guides</h2>
<p>One guide per analysis and core directive. Each has the syntax, a complete netlist to run, and the result TurboSpice computes for it.</p>
<ul class="grid">${guideCards()}</ul>`,
  };
  return [index, ...pages];
}
