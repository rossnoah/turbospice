/** Bottom panel tabs: Problems, SPICE Log, live Netlist, Measurements, Operating point. */
import { useEffect, useState, type JSX } from "react";
import { dirname } from "../../bridge";
import { netlistSchematic } from "../../bridge/engine";
import { NetlistController } from "../../netlist";
import { NetlistProblems } from "../../netlist/NetlistProblems";
import { SchematicController } from "../../schematic/controller";
import { formatOp } from "../../schematic/opData";
import { ProblemsList } from "../../schematic/ProblemsPanel";
import { libArgs } from "../../settings/settings";
import { useEmitter } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { logFor, logsChanged } from "../simulate";
import { parseMeasurements } from "./measLog";

function activeSchematic(): SchematicController | null {
  const d = workspace.activeDoc();
  if (!(d instanceof SchematicController) || d.kind !== "schematic") return null;
  return d.instance ? d.instance.parent : d;
}

const Note = ({ children }: { children: React.ReactNode }) => <div className="op-note">{children}</div>;

export function ProblemsTab(): JSX.Element {
  useEmitter(workspace.changed);
  const d = workspace.activeDoc();
  if (d instanceof NetlistController && !d.readOnly) return <NetlistProblems doc={d} />;
  if (!(d instanceof SchematicController) || (d.kind !== "schematic" && d.kind !== "symbol")) return <Note>Problems are listed for the active schematic, symbol or netlist.</Note>;
  return <ProblemsList doc={d} />;
}

export function LogTab(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(logsChanged);
  const log = logFor(workspace.activeDoc());
  if (!log) return <Note>Run a simulation (Alt+R) to see the SPICE output log here.</Note>;
  return <pre className="op-pre">{log}</pre>;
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
          {l || " "}
        </div>
      ))}
    </pre>
  );
}

export function MeasurementsTab(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(logsChanged);
  const log = logFor(workspace.activeDoc());
  const rows = log ? parseMeasurements(log) : [];
  if (!rows.length) return <Note>{log ? "The last run has no .meas results." : "Add .meas directives and run to see results here."}</Note>;
  return (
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
  );
}

export function OpTab(): JSX.Element {
  useEmitter(workspace.changed);
  const doc = activeSchematic();
  const op = doc?.opData;
  if (!op || !op.size) return <Note>Run an .op analysis (or any run) to see node voltages and device currents here.</Note>;
  const rows = [...op.entries()].sort((a, b) => a[0].localeCompare(b[0]));
  return (
    <table className="op-table">
      <thead>
        <tr>
          <th>Quantity</th>
          <th className="num">Value</th>
        </tr>
      </thead>
      <tbody>
        {rows.map(([k, v]) => (
          <tr key={k}>
            <td className="mono">{k}</td>
            <td className="num mono">{formatOp(k, v)}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
