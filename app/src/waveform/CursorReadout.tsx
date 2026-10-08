/**
 * Cursor readout: a compact grid like LTspice's cursor window. Rows are
 * cursor 1, cursor 2 and their difference (Δ, plus 1/Δt and Slope
 * for time data); columns follow the data: Time | Value for transients,
 * Freq | Mag | Phase for AC (group delay optional, from the readout menu).
 * Each cursor shows its trace name in the trace colour over its values. Docked
 * in a column right of the plot or floating; stepped datasets get a run switcher per
 * cursor. Every plot style uses the same grid; the LTspice style only
 * changes its colours and font.
 */
import { ChevronLeft, ChevronRight, Copy, Ellipsis, GripHorizontal, PanelRight, PanelRightClose, Timer, X } from "lucide-react";
import { useStore } from "../util/store";
import { notify } from "../ui/toast";
import { formatEngLabel } from "./axes";
import { openWaveMenu } from "./ContextMenu";
import type { CursorReading, WaveformController } from "./controller";
import { useFloating } from "./floating";
import { plotColors, updateWavePrefs, wavePrefs } from "./prefs";

const DIGITS = 5;
const GROUP_DELAY = "Group delay";

export interface ReadoutRow {
  kind: "cursor" | "delta" | "freq" | "slope";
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
 * A readout value: 5 significant digits with a thin space before the unit
 * ("666.67 Hz", "−0.511 dB"); degrees stay attached ("−19.46°").
 */
export function fmtReadout(v: number | undefined, unit: string): string {
  if (v === undefined || !Number.isFinite(v)) return "";
  const s = formatEngLabel(v, unit, DIGITS);
  const m = /^([−-]?[\d.]+(?:e[-+]?\d+)?)(.+)$/.exec(s);
  if (!m || m[2] === "°") return s;
  return `${m[1]}\u2009${m[2]}`;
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
  const f = fmtReadout;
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
      // LTspice's Freq (1/Δt) under Time and Slope (Δ/Δt) under each value, on their own labelled rows.
      const blank = labels.map(() => "");
      rows.push({ kind: "freq", label: "Freq", cells: [f(1 / Math.abs(dx), "Hz"), ...blank] });
      rows.push({
        kind: "slope",
        label: "Slope",
        cells: [
          "",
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
    const label = row.kind === "cursor" ? `Cursor ${row.label}` : row.kind === "delta" ? "Diff" : row.label;
    lines.push([label, row.kind === "cursor" ? name(row.index) : "", ...row.cells.map((c) => c.replace(/\u2009/g, " "))].join("\t"));
  }
  return lines.join("\n");
}

/** `docked`: shown in the plot's rail (default: the dock preference; a narrow plot floats it, G-06). */
export function CursorReadout({ doc, docked: dockedProp }: { doc: WaveformController; docked?: boolean }) {
  const prefs = useStore(wavePrefs);
  const a = doc.cursorReading(0);
  const b = doc.cursorReading(1);
  // The stored value "right" means docked in the column right of the plot.
  const docked = dockedProp ?? prefs.readoutDock === "right";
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
                label: docked ? "Float Readout" : "Dock Right of Plot",
                icon: docked ? PanelRightClose : PanelRight,
                onClick: () => updateWavePrefs({ readoutDock: docked ? "float" : "right" }),
              },
            ]);
          }}
        >
          <Ellipsis size={14} />
        </button>
        {docked && (
          <button className="wv-readout-close" title="Fold the readout" aria-label="Fold the readout" onClick={() => updateWavePrefs({ readoutCollapsed: true })}>
            <PanelRightClose size={13} />
          </button>
        )}
        <button className="wv-readout-close" title="Clear cursors" aria-label="Clear cursors" onClick={() => doc.clearCursors()}>
          <X size={13} />
        </button>
      </div>
      <ReadoutTable grid={grid} readings={readings} doc={doc} />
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

const DERIVED: Record<string, string> = { freq: "1/Δt", slope: "Slope" };

/**
 * The grid: a header row of quantities; each cursor as its chip with the
 * trace name (in the trace colour) over its values; Δ; then the derived
 * values (1/Δt, slope) as one small group.
 */
function ReadoutTable({ grid, readings, doc }: { grid: ReadoutGrid; readings: CursorReading[]; doc: WaveformController }) {
  const C = plotColors();
  const stepped = doc.isStepped();
  const n = grid.cols.length;
  const main = grid.rows.filter((r) => r.kind === "cursor" || r.kind === "delta");
  const derived = grid.rows.filter((r) => r.kind === "freq" || r.kind === "slope");
  return (
    <table className="wv-readout-grid" data-testid="readout-grid">
      <thead>
        <tr>
          <th className="wv-rg-tag" />
          {grid.cols.map((c) => (
            <th key={c}>{c}</th>
          ))}
        </tr>
      </thead>
      {main.map((row) => {
        const r = row.kind === "cursor" ? readings.find((x) => x.index === row.index) : undefined;
        return (
          <tbody key={row.kind + row.label} className={`wv-rg-${row.kind}`}>
            {r && (
              <tr className="wv-rg-name">
                <th className="wv-rg-tag" rowSpan={2}>
                  <span className="wv-readout-tag" style={{ background: C.cursor[r.index] }} title={`Cursor ${row.label}`}>
                    {row.label}
                  </span>
                </th>
                <td className="wv-rg-trace" colSpan={n}>
                  <span className="wv-readout-trace" style={{ color: stepped && !r.rgb ? C.step(r.run) : C.trace(r.color, r.rgb) }} title={r.traceName}>
                    {r.traceName}
                  </span>
                  <RunSwitch r={r} doc={doc} />
                </td>
              </tr>
            )}
            <tr className="wv-rg-values">
              {!r && <th className="wv-rg-tag">{row.label}</th>}
              {row.cells.map((c, i) => (
                <td key={i}>{c}</td>
              ))}
            </tr>
          </tbody>
        );
      })}
      {derived.length > 0 && (
        <tbody className="wv-rg-derived">
          {derived.map((row) => (
            <tr key={row.kind} className={`wv-rg-${row.kind}`} title={row.kind === "freq" ? "1/Δt" : "Δ/Δt"}>
              <th className="wv-rg-tag">{DERIVED[row.kind]}</th>
              {row.cells.map((c, i) => (
                <td key={i}>{c}</td>
              ))}
            </tr>
          ))}
        </tbody>
      )}
    </table>
  );
}
