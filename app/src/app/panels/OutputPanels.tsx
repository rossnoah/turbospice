/** Bottom panel tabs: Problems, SPICE Log, live Netlist, Measurements, Operating point, Comparison. */
import { ChartLine, ClipboardCopy, FileInput, FileText, GitCompareArrows } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename, dirname } from "../../bridge";
import { netlistSchematic } from "../../bridge/engine";
import { NetlistController } from "../../netlist";
import { NetlistProblems } from "../../netlist/NetlistProblems";
import { netlisterMarkers } from "../../netlist/netlistText";
import { SchematicController } from "../../schematic/controller";
import { formatOp, opRows, opText } from "../../schematic/opData";
import { ProblemsList } from "../../schematic/ProblemsPanel";
import { libArgs } from "../../settings/settings";
import { notify } from "../../ui/toast";
import { useEmitter } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { logForDisplay, logLocations, measValueText, steppedMeasNames } from "../simHelpers";
import {
  compareChanged,
  compareWithLtspice,
  comparisonFor,
  formatPct,
  logFor,
  logsChanged,
  measFor,
  opChanged,
  openLocation,
  opResultFor,
  plotComparison,
  plotSteppedMeasurements,
  runMeasFile,
  showLogDocument,
} from "../simulate";
import { parseMeasurements } from "./measLog";
import "../simulate.css";
import { platformText } from "../../commands/platformText";

function activeSchematic(): SchematicController | null {
  const d = workspace.activeDoc();
  if (!(d instanceof SchematicController) || d.kind !== "schematic") return null;
  return d.instance ? d.instance.parent : d;
}

const Note = ({ children }: { children: React.ReactNode }) => <div className="op-note">{children}</div>;

function copy(text: string, what: string): void {
  void navigator.clipboard
    ?.writeText(text)
    .then(() => notify(`${what} copied`, "success", 1500))
    .catch(() => notify("Couldn't copy to the clipboard", "warn"));
}

/** A small bar of actions above a panel's content. */
function PanelBar({ children }: { children: React.ReactNode }) {
  return <div className="op-bar">{children}</div>;
}

export function ProblemsTab(): JSX.Element {
  useEmitter(workspace.changed);
  const d = workspace.activeDoc();
  if (d instanceof NetlistController && !d.readOnly) return <NetlistProblems doc={d} />;
  if (!(d instanceof SchematicController) || (d.kind !== "schematic" && d.kind !== "symbol")) return <Note>Problems are listed for the active schematic, symbol or netlist.</Note>;
  return <ProblemsList doc={d} />;
}

/** Log text with `file(line:col)` locations as links. */
function LogText({ text }: { text: string }): JSX.Element {
  const locs = logLocations(text);
  if (!locs.length) return <>{text}</>;
  const out: (string | JSX.Element)[] = [];
  let at = 0;
  locs.forEach((l, i) => {
    if (l.start > at) out.push(text.slice(at, l.start));
    out.push(
      <a key={i} className="op-loc" href="#" onClick={(e) => (e.preventDefault(), void openLocation(l.file, l.line))} title={`Open ${l.file} at line ${l.line}`}>
        {text.slice(l.start, l.end)}
      </a>,
    );
    at = l.end;
  });
  if (at < text.length) out.push(text.slice(at));
  return <>{out}</>;
}

export function LogTab(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(logsChanged);
  const log = logFor(workspace.activeDoc());
  if (!log) return <Note>{platformText("Run a simulation ([[sim.run]]) to see the SPICE output log here.", undefined, "schematic")}</Note>;
  return (
    <div className="op-wrap" data-testid="log-tab">
      <PanelBar>
        <button className="ts-btn small" onClick={() => copy(log, "Log")}>
          <ClipboardCopy size={12} /> Copy
        </button>
        <button className="ts-btn small" onClick={() => void showLogDocument()}>
          <FileText size={12} /> Open as document
        </button>
      </PanelBar>
      <pre className="op-pre">
        <LogText text={logForDisplay(log)} />
      </pre>
    </div>
  );
}

export function NetlistTab(): JSX.Element {
  useEmitter(workspace.changed);
  const doc = activeSchematic();
  const sch = doc?.schematic;
  const [text, setText] = useState<string>("");
  const [err, setErr] = useState<string | null>(null);
  useEffect(() => {
    if (!doc || !sch) return;
    let live = true;
    const t = setTimeout(() => {
      netlistSchematic(doc.path, sch, libArgs())
        .then((r) => {
          if (!live) return;
          setText(r.text);
          setErr(null);
        })
        .catch((e: unknown) => live && setErr(e instanceof Error ? e.message : String(e)));
    }, 300);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [doc, sch]);
  if (!doc) return <Note>The live netlist follows the active schematic.</Note>;
  if (err) return <Note>Netlisting failed: {err}</Note>;
  const lines = text.split("\n");
  return (
    <pre className="op-pre numbered" title={doc.path ? dirname(doc.path) : undefined}>
      {lines.map((l, i) => (
        <div key={i}>
          <span className="ln">{i + 1}</span>
          <NetlistLine text={l} />
        </div>
      ))}
    </pre>
  );
}

/** A netlist line with LTspice's `§` markers explained: `X§X1` shows as `X1`, `;§pnba` becomes a "pins: …" chip. */
function NetlistLine({ text }: { text: string }): JSX.Element {
  if (!text) return <>{" "}</>;
  if (!text.includes("§")) return <>{text}</>;
  const { section, annotation } = netlisterMarkers(text);
  const end = annotation ? annotation.from : text.length;
  const body = text.slice(0, end);
  // `X§X1` reads as the schematic name `X1`; the file keeps the § for LTspice.
  const head =
    section && section.at < end && !section.elide ? (
      // `R§Load`: keep the prefix (`Load` alone is an inductor in SPICE); just explain the §.
      <>
        {body.slice(0, section.at)}
        <span className="nl-section-sign" title={`The schematic part ${section.inst}, written to the file as ${section.element}: LTspice's netlister marks schematic instance names with §. Results call it ${section.inst}.`}>
          §
        </span>
        {body.slice(section.at + 1)}
      </>
    ) : section && section.at < end ? (
      <>
        {body.slice(0, section.at - 1)}
        <span className="nl-section" title={`The schematic part ${section.inst}, written to the file as ${section.element}: LTspice's netlister marks schematic instance names with §. Results call it ${section.inst}.`}>
          {section.inst}
        </span>
        {body.slice(section.at + 1 + section.inst.length)}
      </>
    ) : (
      body
    );
  return (
    <>
      {head}
      {annotation && (
        <span className="nl-backanno" title={`Back-annotation comment (;§${annotation.kind}): the symbol's pin names in node order. The simulator ignores it.`}>
          {annotation.kind === "pnba" ? `pins: ${annotation.items.join(" · ")}` : `;§${annotation.kind}`}
        </span>
      )}
    </>
  );
}

export function MeasurementsTab(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(logsChanged);
  const doc = workspace.activeDoc();
  const ms = measFor(doc);
  const log = logFor(doc);
  const stepped = steppedMeasNames(ms);
  // Structured results when this session ran it; else what the log says.
  const rows = ms.length
    ? ms.map((m) => ({
        name: m.name,
        step: m.params && Object.keys(m.params).length ? Object.entries(m.params).map(([k, v]) => `${k}=${formatOp("", v)}`).join(" ") : ms.some((x) => x.step > 0) ? String(m.step + 1) : "",
        value: measValueText(m),
        detail: m.at !== undefined ? `at ${formatOp("", m.at)}` : m.from !== undefined && m.to !== undefined ? `from ${formatOp("", m.from)} to ${formatOp("", m.to)}` : "",
      }))
    : log
      ? parseMeasurements(log)
      : [];
  const bar = (
    <PanelBar>
      <button className="ts-btn small" disabled={!stepped.length} onClick={() => plotSteppedMeasurements(doc)} title="Plot stepped results against the swept parameter">
        <ChartLine size={12} /> Plot vs step
      </button>
      <button className="ts-btn small" onClick={() => void runMeasFile(doc)} title="Evaluate .meas statements from a file against the open results">
        <FileInput size={12} /> Run .meas file…
      </button>
      {rows.length > 0 && (
        <button className="ts-btn small" onClick={() => copy(rows.map((r) => [r.name, r.step, r.value, r.detail].join("\t")).join("\n"), "Measurements")}>
          <ClipboardCopy size={12} /> Copy
        </button>
      )}
    </PanelBar>
  );
  if (!rows.length)
    return (
      <div className="op-wrap">
        {bar}
        <Note>{log ? "The last run has no .meas results." : "Add .meas directives and run to see results here."}</Note>
      </div>
    );
  return (
    <div className="op-wrap" data-testid="meas-tab">
      {bar}
      <table className="op-table">
        <thead>
          <tr>
            <th>Name</th>
            <th>Step</th>
            <th className="num">Value</th>
            <th>Detail</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r, i) => (
            <tr key={i}>
              <td className="mono">{r.name}</td>
              <td>{r.step}</td>
              <td className="num mono">{r.value}</td>
              <td className="dim">{r.detail}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function OpTab(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(opChanged);
  const [ltspice, setLtspice] = useState(false);
  const active = workspace.activeDoc();
  const ds = opResultFor(active);
  const doc = activeSchematic();
  const rows = ds ? opRows(ds) : doc?.opData ? [...doc.opData.entries()].map(([name, value]) => ({ name, value, kind: /^v\(/i.test(name) ? "voltage" : "device_current" })).sort((a, b) => a.name.localeCompare(b.name)) : [];
  if (!rows.length) return <Note>Run an .op or .tf analysis (or any run) to see node voltages and device currents here.</Note>;
  const title = ds?.analysis === "tf" ? "Transfer Function" : "Operating Point";
  return (
    <div className="op-wrap" data-testid="op-tab">
      <PanelBar>
        <strong className="op-title">{title}</strong>
        <label className="ts-check small" title="Show the values as LTspice's log lists them">
          <input type="checkbox" checked={ltspice} onChange={(e) => setLtspice(e.target.checked)} /> .op labels as in the log
        </label>
        <button className="ts-btn small" onClick={() => copy(opText(rows, ltspice, title), title)}>
          <ClipboardCopy size={12} /> Copy as text
        </button>
      </PanelBar>
      {ltspice ? (
        <pre className="op-pre">{opText(rows, true, title)}</pre>
      ) : (
        <table className="op-table">
          <thead>
            <tr>
              <th>Quantity</th>
              <th className="num">Value</th>
              <th>Kind</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.name}>
                <td className="mono">{r.name}</td>
                <td className="num mono">{formatOp(r.name, r.value)}</td>
                <td className="dim">{r.kind.replace("_", " ")}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

/** Compare with LTspice: the largest difference per vector, worst first. */
export function CompareTab(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(compareChanged);
  const doc = workspace.activeDoc();
  const c = comparisonFor(doc);
  const bar = (
    <PanelBar>
      <button className="ts-btn small" onClick={() => void compareWithLtspice(doc)} title="Run with both simulators and compare">
        <GitCompareArrows size={12} /> {c ? "Compare again" : "Compare with LTspice"}
      </button>
      {c && (
        <>
          <span className="op-title" title={c.ltspiceRaw}>
            {basename(c.source)} · {c.rows.length} vectors{c.runs > 1 ? ` · ${c.runs} steps` : ""} · LTspice results in {basename(dirname(c.ltspiceRaw))}/
          </span>
          <button className="ts-btn small" onClick={() => copy(compareText(c.rows), "Comparison")}>
            <ClipboardCopy size={12} /> Copy
          </button>
        </>
      )}
    </PanelBar>
  );
  if (!c)
    return (
      <div className="op-wrap">
        {bar}
        <Note>Compare with LTspice runs the circuit with both simulators, draws LTspice&apos;s traces dashed over ours and lists the largest differences here.</Note>
      </div>
    );
  const missing = [...c.onlyOurs.map((n) => `${n} (ours only)`), ...c.onlyTheirs.map((n) => `${n} (LTspice only)`)];
  return (
    <div className="op-wrap" data-testid="compare-tab">
      {bar}
      <table className="op-table">
        <thead>
          <tr>
            <th>Vector</th>
            <th className="num">Max difference</th>
            <th className="num">Relative</th>
            <th className="num">At</th>
            {c.runs > 1 && <th>Step</th>}
          </tr>
        </thead>
        <tbody>
          {c.rows.map((r) => (
            <tr key={r.name} className={`cmp-row${r.rel > 0.01 ? " bad" : r.rel > 1e-3 ? " warn" : ""}`} title="Plot this vector with its LTspice twin" onClick={() => plotComparison(r.name)}>
              <td className="mono">{r.name}</td>
              <td className="num mono">{formatOp(r.name, r.maxAbs)}</td>
              <td className="num mono">{formatPct(r.rel)}</td>
              <td className="num mono">{Number.isFinite(r.at) ? formatOp("", r.at) : ""}</td>
              {c.runs > 1 && <td>{r.run + 1}</td>}
            </tr>
          ))}
        </tbody>
      </table>
      {missing.length > 0 && <Note>Not compared: {missing.join(", ")}</Note>}
    </div>
  );
}

function compareText(rows: { name: string; maxAbs: number; rel: number; at: number }[]): string {
  return ["vector\tmax_abs\trelative\tat", ...rows.map((r) => [r.name, r.maxAbs, r.rel, r.at].join("\t"))].join("\n");
}
