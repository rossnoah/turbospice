/**
 * Cursor readout. The data is one grid (`readoutGrid`, pure and tested):
 * rows cursor 1, cursor 2 and their difference (Δ, plus 1/Δt and Slope for
 * time data); columns follow the data: Time | Value for transients,
 * Freq | Mag | Phase for AC (group delay optional, from the readout menu).
 *
 * Two layouts of it:
 * - LTspice style: LTspice's cursor window. A group per cursor ("Cursor 1",
 *   the trace name, then labelled boxed fields: Horz/Vert, or Freq, Mag,
 *   Phase), then "Diff (Cursor2 − Cursor1)" (Ratio for AC) with the deltas
 *   and, for time data, Freq (1/Δt) and Slope.
 * - TurboSpice and Publication: a section per cursor headed by its number and
 *   the trace name with a colour swatch, then label / value / unit rows, and a
 *   Δ section; one grid for all sections so values and units line up.
 *
 * Docked in a column right of the plot or floating; stepped datasets get a
 * run switcher per cursor; values can be copied as a table.
 */
import { ChevronLeft, ChevronRight, Copy, Ellipsis, GripHorizontal, PanelRight, PanelRightClose, Timer, X } from "lucide-react";
import { useStore } from "../util/store";
import { notify } from "../ui/toast";
import { asciiMinus, formatEngLabel } from "./axes";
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
  /** The unformatted values behind `cells` (null where a cell is blank). */
  vals: ({ v: number; unit: string } | null)[];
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
  const val = (r: CursorReading, l: string) => r.values.find((v) => v.label === l);
  const num = (v: number | undefined, unit: string) => (v === undefined || !Number.isFinite(v) ? null : { v, unit });
  /** A row from its values: cells are their formatted text. */
  const row = (kind: ReadoutRow["kind"], label: string, vals: ReadoutRow["vals"], index?: 0 | 1): ReadoutRow => ({
    kind,
    ...(index !== undefined ? { index } : {}),
    label,
    cells: vals.map((n) => (n ? fmtReadout(n.v, n.unit) : "")),
    vals,
  });
  const rows: ReadoutRow[] = readings.map((r) =>
    row("cursor", String(r.index + 1), [num(r.x, r.xUnit), ...(xv ? [num(r.xValue?.value, r.xValue?.unit ?? "")] : []), ...labels.map((l) => num(val(r, l)?.value, val(r, l)?.unit ?? ""))], r.index),
  );
  if (a && b) {
    const dx = b.x - a.x;
    const same = (l: string) => {
      const va = val(a, l);
      const vb = val(b, l);
      return va && vb && va.unit === vb.unit ? { d: vb.value - va.value, unit: va.unit } : null;
    };
    const dxv = a.xValue && b.xValue && a.xValue.unit === b.xValue.unit ? b.xValue.value - a.xValue.value : undefined;
    rows.push(row("delta", "Δ", [num(dx, a.xUnit), ...(xv ? [num(dxv, a.xValue?.unit ?? "")] : []), ...labels.map((l) => num(same(l)?.d, same(l)?.unit ?? ""))]));
    if (a.xUnit === "s" && dx !== 0 && !xv) {
      // LTspice's Freq (1/Δt) under Time and Slope (Δ/Δt) under each value, on their own labelled rows.
      const blank = labels.map(() => null);
      rows.push(row("freq", "Freq", [num(1 / Math.abs(dx), "Hz"), ...blank]));
      rows.push(
        row("slope", "Slope", [
          null,
          ...labels.map((l) => {
            const d = same(l);
            return d ? num(d.d / dx, d.unit ? `${d.unit}/s` : "") : null;
          }),
        ]),
      );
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
      {lt ? <LtReadout grid={grid} readings={readings} doc={doc} complex={complex} /> : <CardReadout grid={grid} readings={readings} doc={doc} />}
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

/** "562.34 Hz" → ["562.34", "Hz"]; "−19.46°" → ["−19.46", "°"]. */
export function splitUnit(text: string): [string, string] {
  const m = /^([−-]?[\d.]+(?:e[-+]?\d+)?)\u2009?(.*)$/.exec(text);
  return m ? [m[1], m[2]] : [text, ""];
}

function traceColor(r: CursorReading, doc: WaveformController): string {
  const C = plotColors();
  return doc.isStepped() && !r.rgb ? C.step(r.run) : C.trace(r.color, r.rgb);
}

/**
 * TurboSpice / Publication layout: one grid of label | number | unit for all
 * sections, so the numbers of both cursors and Δ line up.
 */
function CardReadout({ grid, readings, doc }: { grid: ReadoutGrid; readings: CursorReading[]; doc: WaveformController }) {
  const C = plotColors();
  const fields = (labels: string[], cells: string[], keyBase: string) =>
    cells.map((c, i) => {
      if (!c) return null;
      const [n, u] = splitUnit(c);
      return (
        <div className="wv-rc-row" key={`${keyBase}-${i}`}>
          <span className="wv-rc-label">{labels[i]}</span>
          <span className="wv-rc-num">{n}</span>
          <span className={`wv-rc-unit${u === "°" ? " deg" : ""}`}>{u}</span>
        </div>
      );
    });
  const delta = grid.rows.find((r) => r.kind === "delta");
  const freq = grid.rows.find((r) => r.kind === "freq");
  const slope = grid.rows.find((r) => r.kind === "slope");
  const valueCols = grid.cols.slice(1);
  return (
    <div className="wv-rc" data-testid="readout-grid">
      {grid.rows
        .filter((row) => row.kind === "cursor")
        .map((row) => {
          const r = readings.find((x) => x.index === row.index);
          if (!r) return null;
          return (
            <section className="wv-rc-sec" key={`c${r.index}`} data-cursor={r.index + 1}>
              <div className="wv-rc-head">
                <span className="wv-readout-tag" style={{ background: C.cursor[r.index] }} title={`Cursor ${row.label}`}>
                  {row.label}
                </span>
                <span className="wv-rc-swatch" style={{ background: traceColor(r, doc) }} />
                <span className="wv-rc-trace" title={r.traceName}>
                  {r.traceName}
                </span>
                <RunSwitch r={r} doc={doc} />
              </div>
              {fields(grid.cols, row.cells, `c${r.index}`)}
            </section>
          );
        })}
      {delta && (
        <section className="wv-rc-sec wv-rc-delta">
          <div className="wv-rc-head">
            <span className="wv-rc-dtag">Δ</span>
            <span className="wv-rc-dtitle">Cursor 2 − Cursor 1</span>
          </div>
          {fields(grid.cols, delta.cells, "d")}
          {freq?.cells[0] && fields(["1/Δt"], [freq.cells[0]], "f")}
          {slope && fields(valueCols.map((c) => (valueCols.length > 1 ? `Slope ${c}` : "Slope")), slope.cells.slice(1), "s")}
        </section>
      )}
    </div>
  );
}

/** LTspice's names for the readout quantities. */
const LT_NAMES: Record<string, string> = { Time: "Horz", Value: "Vert", X: "Horz", "X value": "X", "Grp delay": "Group Delay" };

/** LTspice-style number: 6 significant digits, no space before the unit, ASCII minus. */
function ltFmt(n: { v: number; unit: string } | null | undefined): string | null {
  return n ? asciiMinus(formatEngLabel(n.v, n.unit, 6)) : null;
}

/** Fields into LTspice's rows: Horz + Vert on one row; with several values, x alone then values in pairs. */
function ltRows<T>(fields: T[]): T[][] {
  if (fields.length <= 2) return [fields];
  const out: T[][] = [[fields[0]]];
  for (let i = 1; i < fields.length; i += 2) out.push(fields.slice(i, i + 2));
  return out;
}

/**
 * LTspice-style layout (plot theme "LTspice style"): a group per cursor with
 * the trace name and boxed fields, then the Cursor2 − Cursor1 group. A cursor
 * that isn't placed shows "--  N/A  --" boxes, as in LTspice.
 */
function LtReadout({ grid, readings, doc, complex }: { grid: ReadoutGrid; readings: CursorReading[]; doc: WaveformController; complex: boolean }) {
  const names = grid.cols.map((c) => LT_NAMES[c] ?? c);
  const field = (label: string, value: string | null, key: string) => (
    <span className="lt-field" key={key}>
      <span className="lt-label">{label}:</span>
      <span className={`lt-box${value === null ? " na" : ""}`}>{value ?? "--  N/A  --"}</span>
    </span>
  );
  const rowsOf = (vals: (string | null)[], labels: string[], key: string) =>
    ltRows(vals.map((v, i) => ({ v, l: labels[i], i }))).map((pair, k) => (
      <div className="lt-row" key={`${key}${k}`}>
        {pair.map((f) => field(f.l, f.v, `${key}${f.i}`))}
      </div>
    ));
  const group = (i: 0 | 1) => {
    const r = readings.find((x) => x.index === i);
    const row = grid.rows.find((x) => x.kind === "cursor" && x.index === i);
    return (
      <div className="lt-group" key={i}>
        <div className="lt-title">Cursor {i + 1}</div>
        <div className="lt-trace">
          <span title={r?.traceName}>{r?.traceName ?? ""}</span>
          {r && <RunSwitch r={r} doc={doc} />}
        </div>
        {rowsOf(
          names.map((_, k) => ltFmt(row?.vals[k])),
          names,
          `c${i}-`,
        )}
      </div>
    );
  };
  const delta = grid.rows.find((r) => r.kind === "delta");
  const freq = grid.rows.find((r) => r.kind === "freq");
  const slope = grid.rows.find((r) => r.kind === "slope");
  const time = grid.cols[0] === "Time";
  const slopeVals = slope ? slope.vals.slice(1) : names.slice(1).map(() => null);
  const slopeNames = names.length > 2 ? names.slice(1).map((n) => `Slope ${n}`) : ["Slope"];
  return (
    <div className="lt-readout" data-testid="readout-grid">
      {group(0)}
      {group(1)}
      <div className="lt-group">
        <div className="lt-title">{complex ? "Ratio (Cursor2 / Cursor1)" : "Diff (Cursor2 − Cursor1)"}</div>
        {rowsOf(
          names.map((_, k) => ltFmt(delta?.vals[k])),
          names,
          "d-",
        )}
        {time && (
          <div className="lt-row">
            {field("Freq", ltFmt(freq?.vals[0]), "f")}
            {slopeNames.length === 1 && field("Slope", ltFmt(slopeVals[0]), "s")}
          </div>
        )}
        {time && slopeNames.length > 1 && rowsOf(slopeVals.map(ltFmt), slopeNames, "s-")}
      </div>
    </div>
  );
}
