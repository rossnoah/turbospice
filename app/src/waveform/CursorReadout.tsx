/**
 * Cursor readout: a compact grid like LTspice's cursor window. Rows are
 * cursor 1, cursor 2 and their difference (Δ, plus 1/Δt and slope for
 * time data); columns follow the data: Time | Value for transients,
 * Freq | Mag | Phase for AC (group delay optional, from the readout menu).
 * Each cursor row shows its trace name in the trace colour once. Docked at
 * the right edge or floating; stepped datasets get a run switcher per cursor.
 * The LTspice plot style uses LTspice's own field layout.
 */
import { ChevronLeft, ChevronRight, Copy, Ellipsis, GripHorizontal, PanelRight, PanelRightClose, Timer, X } from "lucide-react";
import { useStore } from "../util/store";
import { notify } from "../ui/toast";
import { asciiMinus, formatEngLabel as fmtEng } from "./axes";
import { openWaveMenu } from "./ContextMenu";
import type { CursorReading, WaveformController } from "./controller";
import { useFloating } from "./floating";
import { plotColors, updateWavePrefs, wavePrefs } from "./prefs";

const DIGITS = 5;
const GROUP_DELAY = "Group delay";

export interface ReadoutRow {
  kind: "cursor" | "delta" | "rate";
  /** 0 or 1 for cursor rows. */
  index?: 0 | 1;
  label: string;
  cells: string[];
}

export interface ReadoutGrid {
  cols: string[];
  rows: ReadoutRow[];
}

const COL_NAMES: Record<string, string> = { y: "Value", [GROUP_DELAY]: "Grp delay" };

function xHeader(unit: string): string {
  return unit === "s" ? "Time" : unit === "Hz" ? "Freq" : "X";
}

/**
 * The readout grid for one or two cursor readings (pure; tested). Values
 * that can't be compared (different units, missing) are left blank.
 */
export function readoutGrid(a: CursorReading | null, b: CursorReading | null, opts: { groupDelay?: boolean } = {}): ReadoutGrid {
  const readings = [a, b].filter((r): r is CursorReading => !!r);
  if (!readings.length) return { cols: [], rows: [] };
  const first = readings[0];
  const labels: string[] = [];
  for (const r of readings) for (const v of r.values) if (!labels.includes(v.label) && (opts.groupDelay || v.label !== GROUP_DELAY)) labels.push(v.label);
  const xv = readings.find((r) => r.xValue)?.xValue;
  const cols = [xHeader(first.xUnit), ...(xv ? [xv.label === "x" ? "X value" : xv.label] : []), ...labels.map((l) => COL_NAMES[l] ?? l)];
  const f = (v: number | undefined, unit: string) => (v === undefined || !Number.isFinite(v) ? "" : fmtEng(v, unit, DIGITS));
  const val = (r: CursorReading, l: string) => r.values.find((v) => v.label === l);
  const rows: ReadoutRow[] = readings.map((r) => ({
    kind: "cursor",
    index: r.index,
    label: String(r.index + 1),
    cells: [f(r.x, r.xUnit), ...(xv ? [f(r.xValue?.value, r.xValue?.unit ?? "")] : []), ...labels.map((l) => f(val(r, l)?.value, val(r, l)?.unit ?? ""))],
  }));
  if (a && b) {
    const dx = b.x - a.x;
    const same = (l: string) => {
      const va = val(a, l);
      const vb = val(b, l);
      return va && vb && va.unit === vb.unit ? { d: vb.value - va.value, unit: va.unit } : null;
    };
    const dxv = a.xValue && b.xValue && a.xValue.unit === b.xValue.unit ? b.xValue.value - a.xValue.value : undefined;
    rows.push({
      kind: "delta",
      label: "Δ",
      cells: [f(dx, a.xUnit), ...(xv ? [f(dxv, a.xValue?.unit ?? "")] : []), ...labels.map((l) => f(same(l)?.d, same(l)?.unit ?? ""))],
    });
    if (a.xUnit === "s" && dx !== 0 && !xv) {
      rows.push({
        kind: "rate",
        label: "/Δt",
        cells: [
          f(1 / Math.abs(dx), "Hz"),
          ...labels.map((l) => {
            const d = same(l);
            return d ? f(d.d / dx, d.unit ? `${d.unit}/s` : "") : "";
          }),
        ],
      });
    }
  }
  return { cols, rows };
}

/** Tab-separated copy of the readout grid. */
export function readoutText(readings: CursorReading[], grid: ReadoutGrid): string {
  const name = (i: 0 | 1 | undefined) => readings.find((r) => r.index === i)?.traceName ?? "";
  const lines = [["", "Trace", ...grid.cols].join("\t")];
  for (const row of grid.rows) {
    const label = row.kind === "cursor" ? `Cursor ${row.label}` : row.kind === "delta" ? "Diff" : "1/Δt, slope";
    lines.push([label, row.kind === "cursor" ? name(row.index) : "", ...row.cells].join("\t"));
  }
  return lines.join("\n");
}

export function CursorReadout({ doc }: { doc: WaveformController }) {
  const prefs = useStore(wavePrefs);
  const a = doc.cursorReading(0);
  const b = doc.cursorReading(1);
  const docked = prefs.readoutDock === "right";
  const float = useFloating(doc, "readoutPos", !docked && !!(a || b));
  if (!a && !b) return null;
  const readings = [a, b].filter((r): r is CursorReading => !!r);
  const grid = readoutGrid(a, b, { groupDelay: prefs.readoutGroupDelay });
  const lt = prefs.plotTheme === "ltspice";
  const pos = float.pos;
  const complex = readings.some((r) => r.complex);
  const copy = () => void navigator.clipboard?.writeText(readoutText(readings, grid)).then(() => notify("Cursor values copied", "success", 1200));

  return (
    <div
      ref={float.ref}
      className={`wv-readout${docked ? " docked" : ""}${lt ? " lt" : ""}`}
      style={docked ? undefined : pos ? { right: pos.right, top: pos.top } : { right: 14, top: 40, visibility: "hidden" }}
      onPointerDown={(e) => e.stopPropagation()}
      data-testid="cursor-readout"
    >
      <div className="wv-readout-head" {...(docked ? {} : float.handlers)}>
        {!docked && <GripHorizontal size={13} className="wv-readout-grip" />}
        <span>Cursors</span>
        <button
          className="wv-readout-close"
          title="Readout options"
          aria-label="Readout options"
          data-testid="readout-menu"
          onClick={(e) => {
            const r = e.currentTarget.getBoundingClientRect();
            openWaveMenu(r.left, r.bottom + 2, [
              ...(complex ? [{ id: "gd", label: "Group Delay Column", icon: Timer, checked: prefs.readoutGroupDelay, onClick: () => updateWavePrefs({ readoutGroupDelay: !prefs.readoutGroupDelay }) }] : []),
              { id: "copy", label: "Copy Values", icon: Copy, onClick: copy },
              {
                id: "dock",
                label: docked ? "Float Readout" : "Dock at Right Edge",
                icon: docked ? PanelRightClose : PanelRight,
                onClick: () => updateWavePrefs({ readoutDock: docked ? "float" : "right" }),
              },
            ]);
          }}
        >
          <Ellipsis size={14} />
        </button>
        <button className="wv-readout-close" title="Clear cursors" aria-label="Clear cursors" onClick={() => doc.clearCursors()}>
          <X size={13} />
        </button>
      </div>
      {lt ? <LtReadout a={a} b={b} doc={doc} /> : <ReadoutTable grid={grid} readings={readings} doc={doc} />}
    </div>
  );
}

function RunSwitch({ r, doc }: { r: CursorReading; doc: WaveformController }) {
  if (!r.runLabel) return null;
  return (
    <span className="wv-readout-run" title={`Run ${r.runIndex + 1} of ${r.runCount}`}>
      <button aria-label="Previous step" onClick={() => doc.cursorRun(r.index, -1)}>
        <ChevronLeft size={12} />
      </button>
      {r.runLabel}
      <button aria-label="Next step" onClick={() => doc.cursorRun(r.index, 1)}>
        <ChevronRight size={12} />
      </button>
    </span>
  );
}

/** The grid: a header row of quantities, then cursor 1, cursor 2, Δ (and 1/Δt with slope). */
function ReadoutTable({ grid, readings, doc }: { grid: ReadoutGrid; readings: CursorReading[]; doc: WaveformController }) {
  const C = plotColors();
  const stepped = doc.isStepped();
  return (
    <table className="wv-readout-grid" data-testid="readout-grid">
      <thead>
        <tr>
          <th className="wv-rg-tag" />
          <th className="wv-rg-trace" />
          {grid.cols.map((c) => (
            <th key={c}>{c}</th>
          ))}
        </tr>
      </thead>
      <tbody>
        {grid.rows.map((row) => {
          const r = row.kind === "cursor" ? readings.find((x) => x.index === row.index) : undefined;
          return (
            <tr key={row.kind + row.label} className={`wv-rg-${row.kind}`} title={row.kind === "rate" ? "1/Δt and slope (Δ/Δt)" : undefined}>
              <th className="wv-rg-tag">
                {r ? (
                  <span className="wv-readout-tag" style={{ background: C.cursor[r.index] }}>
                    {row.label}
                  </span>
                ) : (
                  row.label
                )}
              </th>
              <td className="wv-rg-trace">
                {r && (
                  <>
                    <span className="wv-readout-trace" style={{ color: stepped && !r.rgb ? C.step(r.run) : C.trace(r.color, r.rgb) }} title={r.traceName}>
                      {r.traceName}
                    </span>
                    <RunSwitch r={r} doc={doc} />
                  </>
                )}
              </td>
              {row.cells.map((c, i) => (
                <td key={i}>{c}</td>
              ))}
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

/**
 * LTspice-style layout (plot theme "LTspice style"): a group per cursor with
 * the trace name and Horz/Vert fields, then the Cursor2 − Cursor1 group with
 * Horz, Vert, Freq (1/Δx) and Slope.
 */
function LtReadout({ a, b, doc }: { a: CursorReading | null; b: CursorReading | null; doc: WaveformController }) {
  const na = "--  N/A  --";
  const formatEngLabel = (v: number, unit: string, digits: number) => asciiMinus(fmtEng(v, unit, digits));
  const field = (label: string, value: string | null) => (
    <span className="lt-field">
      <span className="lt-label">{label}:</span>
      <span className={`lt-box${value === null ? " na" : ""}`}>{value ?? na}</span>
    </span>
  );
  const group = (r: CursorReading | null, i: 0 | 1) => (
    <div className="lt-group" key={i}>
      <div className="lt-title">Cursor {i + 1}</div>
      <div className="lt-trace">
        {r?.traceName ?? ""}
        {r?.runLabel && (
          <span className="wv-readout-run">
            <button aria-label="Previous step" onClick={() => doc.cursorRun(r.index, -1)}>
              <ChevronLeft size={12} />
            </button>
            {r.runLabel}
            <button aria-label="Next step" onClick={() => doc.cursorRun(r.index, 1)}>
              <ChevronRight size={12} />
            </button>
          </span>
        )}
      </div>
      <div className="lt-row">
        {field("Horz", r ? formatEngLabel(r.x, r.xUnit, 6) : null)}
        {field("Vert", r && r.values[0] ? formatEngLabel(r.values[0].value, r.values[0].unit, 7) : null)}
      </div>
      {r?.values.slice(1).map((v) => (
        <div className="lt-row" key={v.label}>
          {field(v.label, formatEngLabel(v.value, v.unit, 6))}
        </div>
      ))}
    </div>
  );
  const dx = a && b ? b.x - a.x : null;
  const dy = a && b && a.values[0] && b.values[0] && a.values[0].unit === b.values[0].unit ? b.values[0].value - a.values[0].value : null;
  const unit = a?.values[0]?.unit ?? "";
  return (
    <div className="lt-readout">
      {group(a, 0)}
      {group(b, 1)}
      <div className="lt-group">
        <div className="lt-title">Diff (Cursor2 − Cursor1)</div>
        <div className="lt-row">
          {field("Horz", dx !== null && a ? formatEngLabel(dx, a.xUnit, 6) : null)}
          {field("Vert", dy !== null ? formatEngLabel(dy, unit, 6) : null)}
        </div>
        <div className="lt-row">
          {field("Freq", dx && a?.xUnit === "s" ? formatEngLabel(1 / Math.abs(dx), "Hz", 6) : null)}
          {field("Slope", dx && dy !== null ? formatEngLabel(dy / dx, a && unit && a.xUnit ? `${unit}/${a.xUnit}` : "", 4) : null)}
        </div>
      </div>
    </div>
  );
}

