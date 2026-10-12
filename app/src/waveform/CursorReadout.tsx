/**
 * Cursor readout. The data is one grid (`readoutGrid`, pure and tested):
 * rows cursor 1, cursor 2 and their difference (Δ, plus 1/Δt and Slope for
 * time data); columns follow the data: Time | Value for transients,
 * Freq | Mag | Phase for AC (group delay optional, from the readout menu).
 *
 * Two layouts of it:
 * - Classic style: LTspice's cursor window. A group per cursor ("Cursor 1",
 *   the trace name, then labelled boxed fields: Horz/Vert, or Freq, Mag,
 *   Phase), then "Diff (Cursor2 − Cursor1)" (Ratio for AC) with the deltas
 *   and, for time data, Freq (1/Δt) and Slope.
 * - TurboSpice and Publication: the same groups, tidied: the trace on the
 *   cursor's title row, one grid so every label and box lines up, plain
 *   quantity names (Time, Value, Freq, …, Δ, 1/Δt) and the readout's number
 *   format; a click on a box copies its value. TurboSpice heads each
 *   cursor's group with its coloured tag, as on the plot; Publication stays
 *   monochrome.
 *
 * Copy Values gives a comparison table (`readoutTable`) in every style.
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
import { lineDash } from "./render";

const DIGITS = 5;
const GROUP_DELAY = "Group delay";

export interface ReadoutRow {
  kind: "cursor" | "delta" | "freq" | "slope";
  /** 0 or 1 for cursor rows. */
  index?: 0 | 1;
  label: string;
  cells: string[];
  /** The unformatted values behind `cells` (null where a cell is blank); `text` replaces the number (logic values). */
  vals: ({ v: number; unit: string; text?: string } | null)[];
}

export interface ReadoutGrid {
  cols: string[];
  rows: ReadoutRow[];
}

const COL_NAMES: Record<string, string> = {
  y: "Value",
  [GROUP_DELAY]: "Grp delay",
};

function xHeader(unit: string): string {
  return unit === "s" ? "Time" : unit === "Hz" ? "Freq" : "X";
}

/**
 * A readout value: 5 significant digits with a thin space before the unit
 * ("666.67 Hz", "−0.511 dB"); degrees stay attached ("−19.46°").
 */
export function fmtReadout(v: number | undefined, unit: string, digits = DIGITS): string {
  if (v === undefined || !Number.isFinite(v)) return "";
  const s = formatEngLabel(v, unit, digits);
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
  const num = (v: number | undefined, unit: string, text?: string) => (text !== undefined ? { v: v ?? NaN, unit, text } : v === undefined || !Number.isFinite(v) ? null : { v, unit });
  /** A row from its values: cells are their formatted text. */
  const row = (kind: ReadoutRow["kind"], label: string, vals: ReadoutRow["vals"], index?: 0 | 1): ReadoutRow => ({
    kind,
    ...(index !== undefined ? { index } : {}),
    label,
    cells: vals.map((n) => (n ? (n.text ?? fmtReadout(n.v, n.unit)) : "")),
    vals,
  });
  const rows: ReadoutRow[] = readings.map((r) =>
    row("cursor", String(r.index + 1), [num(r.x, r.xUnit), ...(xv ? [num(r.xValue?.value, r.xValue?.unit ?? "")] : []), ...labels.map((l) => num(val(r, l)?.value, val(r, l)?.unit ?? "", val(r, l)?.text))], r.index),
  );
  if (a && b) {
    const dx = b.x - a.x;
    const same = (l: string) => {
      const va = val(a, l);
      const vb = val(b, l);
      // logic values have no difference or slope
      return va && vb && va.unit === vb.unit && va.text === undefined && vb.text === undefined ? { d: vb.value - va.value, unit: va.unit } : null;
    };
    const dxv = a.xValue && b.xValue && a.xValue.unit === b.xValue.unit ? b.xValue.value - a.xValue.value : undefined;
    rows.push(row("delta", "Δ", [num(dx, a.xUnit), ...(xv ? [num(dxv, a.xValue?.unit ?? "")] : []), ...labels.map((l) => num(same(l)?.d, same(l)?.unit ?? ""))]));
    if (a.xUnit === "s" && dx !== 0 && !xv) {
      // Freq (1/Δt) under Time and Slope (Δ/Δt) under each value, on their own labelled rows.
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

/**
 * The comparison table of the TurboSpice / Publication readout (pure;
 * tested): one row per quantity, columns cursor 1, cursor 2 (those placed)
 * and Δ (2−1) when both are; 1/Δt and Slope rows have only a Δ value.
 */
export interface ReadoutTable {
  /** The cursors with a column, in order. */
  cursors: (0 | 1)[];
  delta: boolean;
  rows: { label: string; cells: string[]; derived?: boolean }[];
}

export function readoutTable(grid: ReadoutGrid, digits = DIGITS): ReadoutTable {
  const cur = grid.rows.filter((r) => r.kind === "cursor");
  const delta = grid.rows.find((r) => r.kind === "delta");
  // dB and degrees keep a fixed number of decimals so a column lines up
  // ("−21.00 dB" under "−0.51 dB"); one fewer with fewer digits (narrow dock).
  const fmt = (n: { v: number; unit: string; text?: string } | null | undefined) => {
    if (!n) return "";
    if (n.text !== undefined) return n.text;
    if (n.unit !== "dB" && n.unit !== "°") return fmtReadout(n.v, n.unit, digits);
    const t = n.v.toFixed(Math.max(0, Math.min(3, digits - 2)));
    const num = /^-0\.?0*$/.test(t) ? t.slice(1) : t.replace(/^-/, "−");
    return n.unit === "°" ? `${num}°` : `${num}\u2009${n.unit}`;
  };
  const rows: ReadoutTable["rows"] = grid.cols.map((label, k) => ({
    label,
    cells: [...cur.map((r) => fmt(r.vals[k])), ...(delta ? [fmt(delta.vals[k])] : [])],
  }));
  const blank = cur.map(() => "");
  const freq = grid.rows.find((r) => r.kind === "freq");
  if (freq?.vals[0])
    rows.push({
      label: "1/Δt",
      cells: [...blank, fmt(freq.vals[0])],
      derived: true,
    });
  const slope = grid.rows.find((r) => r.kind === "slope");
  if (slope) {
    const valueCols = grid.cols.slice(1);
    valueCols.forEach((c, i) => {
      const v = slope.vals[i + 1];
      if (v)
        rows.push({
          label: valueCols.length > 1 ? `Slope ${c}` : "Slope",
          cells: [...blank, fmt(v)],
          derived: true,
        });
    });
  }
  return { cursors: cur.map((r) => r.index ?? 0), delta: !!delta, rows };
}

export const DELTA_HEAD = "Δ (2−1)";

/** Tab-separated copy of the readout: the same table as the TurboSpice layout. */
export function readoutText(readings: CursorReading[], grid: ReadoutGrid): string {
  const t = readoutTable(grid);
  const name = (i: 0 | 1) => readings.find((r) => r.index === i)?.traceName ?? "";
  const lines = [["", ...t.cursors.map((i) => `Cursor ${i + 1}: ${name(i)}`), ...(t.delta ? [DELTA_HEAD] : [])].join("\t")];
  for (const row of t.rows) lines.push([row.label, ...row.cells.map((c) => c.replace(/\u2009/g, " "))].join("\t"));
  return lines.join("\n");
}

/** The readout's options menu (group delay column, copy, dock or float), from its heading or the plot strip. */
export function openReadoutMenu(doc: WaveformController, x: number, y: number, docked: boolean): void {
  const prefs = wavePrefs.get();
  const a = doc.cursorReading(0);
  const b = doc.cursorReading(1);
  const readings = [a, b].filter((r): r is CursorReading => !!r);
  const complex = readings.some((r) => r.complex);
  const copy = () => void navigator.clipboard?.writeText(readoutText(readings, readoutGrid(a, b, { groupDelay: prefs.readoutGroupDelay }))).then(() => notify("Cursor values copied", "success", 1200));
  openWaveMenu(x, y, [
    ...(complex
      ? [
          {
            id: "gd",
            label: "Group Delay Column",
            icon: Timer,
            checked: prefs.readoutGroupDelay,
            onClick: () => updateWavePrefs({ readoutGroupDelay: !prefs.readoutGroupDelay }),
          },
        ]
      : []),
    {
      id: "copy",
      label: "Copy Values",
      icon: Copy,
      disabled: !readings.length,
      onClick: copy,
    },
    {
      id: "dock",
      label: docked ? "Float Readout" : "Dock Right of Plot",
      icon: docked ? PanelRightClose : PanelRight,
      onClick: () => updateWavePrefs({ readoutDock: docked ? "float" : "right" }),
    },
  ]);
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
  const classic = prefs.plotTheme === "classic";
  const pub = prefs.plotTheme === "publication";
  const pos = float.pos;
  const complex = readings.some((r) => r.complex);
  const shared = classic ? null : sharedTrace(readings);

  return (
    <div
      ref={float.ref}
      className={`wv-readout${docked ? " docked" : ""}${classic ? " classic" : ""}${pub ? " pub" : ""}`}
      style={docked ? undefined : pos ? { right: pos.right, top: pos.top } : { right: 14, top: 40, visibility: "hidden" }}
      onPointerDown={(e) => e.stopPropagation()}
      data-testid="cursor-readout"
    >
      {!docked && (
        // Docked, the heading and its buttons live in the plot strip above the rail (PlotStrip).
        <div className="wv-readout-head" {...float.handlers}>
          <GripHorizontal size={13} className="wv-readout-grip" />
          <span>Cursors</span>
          {shared && <TraceLabel r={shared} doc={doc} className="wv-readout-head-trace" />}
          <button
            className="wv-readout-close"
            title="Readout options"
            aria-label="Readout options"
            data-testid="readout-menu"
            onClick={(e) => {
              const r = e.currentTarget.getBoundingClientRect();
              openReadoutMenu(doc, r.left, r.bottom + 2, false);
            }}
          >
            <Ellipsis size={14} />
          </button>
          <button className="wv-readout-close" title="Clear cursors" aria-label="Clear cursors" onClick={() => doc.clearCursors()}>
            <X size={13} />
          </button>
        </div>
      )}
      {classic ? <ClassicReadout grid={grid} readings={readings} doc={doc} complex={complex} /> : <FigReadout grid={grid} readings={readings} doc={doc} complex={complex} variant={pub ? "figure" : "app"} />}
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

function traceColor(r: CursorReading, doc: WaveformController): string {
  const C = plotColors();
  return doc.isStepped() && !r.rgb ? C.step(r.run) : C.trace(r.color, r.rgb);
}

/** The trace both cursors are on (same name and colour), else null: then it's named once, in the readout's heading. */
export function sharedTrace(readings: CursorReading[]): CursorReading | null {
  return readings.length === 2 && readings[0].traceName === readings[1].traceName && readings[0].rgb === readings[1].rgb ? readings[0] : null;
}

/** A trace's colour sample (figure line style in Publication) and name. */
export function TraceLabel({ r, doc, className = "fr-trace" }: { r: CursorReading; doc: WaveformController; className?: string }) {
  const figure = plotColors().style.theme === "publication";
  return (
    <span className={className} title={r.traceName}>
      {figure ? <FigureSwatch r={r} doc={doc} /> : <span className="wv-rc-swatch" style={{ background: traceColor(r, doc) }} />}
      <span className="fr-trace-name">{r.traceName}</span>
    </span>
  );
}

/** A line sample in the trace's colour and figure line style, as in the plot's legend box. */
function FigureSwatch({ r, doc }: { r: CursorReading; doc: WaveformController }) {
  const dash = doc.isStepped() ? [] : lineDash(r.lineIndex, false, false, plotColors().style);
  return (
    <svg className="wv-fig-swatch" width="20" height="6" aria-hidden>
      <line x1="1" y1="3" x2="19" y2="3" stroke={traceColor(r, doc)} strokeWidth="1.5" strokeDasharray={dash.length ? dash.join(" ") : undefined} />
    </svg>
  );
}

/** LTspice's names for the readout quantities. */
export const CLASSIC_NAMES: Record<string, string> = {
  Time: "Horz",
  Value: "Vert",
  X: "Horz",
  "X value": "X",
  "Grp delay": "Group Delay",
};

/** LTspice-style number: 6 significant digits, no space before the unit, ASCII minus. */
export function classicFmt(n: { v: number; unit: string; text?: string } | null | undefined): string | null {
  return n ? (n.text ?? asciiMinus(formatEngLabel(n.v, n.unit, 6))) : null;
}

/** Fields into LTspice's rows: Horz + Vert on one row; with several values, x alone then values in pairs. */
export function classicRows<T>(fields: T[]): T[][] {
  if (fields.length <= 2) return [fields];
  const out: T[][] = [[fields[0]]];
  for (let i = 1; i < fields.length; i += 2) out.push(fields.slice(i, i + 2));
  return out;
}

/**
 * Classic layout (plot theme "classic"): a group per cursor with
 * the trace name and boxed fields, then the Cursor2 − Cursor1 group. A cursor
 * that isn't placed shows "--  N/A  --" boxes, as in LTspice.
 */
function ClassicReadout({ grid, readings, doc, complex }: { grid: ReadoutGrid; readings: CursorReading[]; doc: WaveformController; complex: boolean }) {
  const names = grid.cols.map((c) => CLASSIC_NAMES[c] ?? c);
  const field = (label: string, value: string | null, key: string) => (
    <span className="classic-field" key={key}>
      <span className="classic-label">{label}:</span>
      <span className={`classic-box${value === null ? " na" : ""}`}>{value ?? "--  N/A  --"}</span>
    </span>
  );
  const rowsOf = (vals: (string | null)[], labels: string[], key: string) =>
    classicRows(vals.map((v, i) => ({ v, l: labels[i], i }))).map((pair, k) => (
      <div className="classic-row" key={`${key}${k}`}>
        {pair.map((f) => field(f.l, f.v, `${key}${f.i}`))}
      </div>
    ));
  const group = (i: 0 | 1) => {
    const r = readings.find((x) => x.index === i);
    const row = grid.rows.find((x) => x.kind === "cursor" && x.index === i);
    return (
      <div className="classic-group" key={i}>
        <div className="classic-title">Cursor {i + 1}</div>
        <div className="classic-trace">
          <span title={r?.traceName}>{r?.traceName ?? ""}</span>
          {r && <RunSwitch r={r} doc={doc} />}
        </div>
        {rowsOf(
          names.map((_, k) => classicFmt(row?.vals[k])),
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
    <div className="classic-readout" data-testid="readout-grid">
      {group(0)}
      {group(1)}
      <div className="classic-group">
        <div className="classic-title">{complex ? "Ratio (Cursor2 / Cursor1)" : "Diff (Cursor2 − Cursor1)"}</div>
        {rowsOf(
          names.map((_, k) => classicFmt(delta?.vals[k])),
          names,
          "d-",
        )}
        {time && (
          <div className="classic-row">
            {field("Freq", classicFmt(freq?.vals[0]), "f")}
            {slopeNames.length === 1 && field("Slope", classicFmt(slopeVals[0]), "s")}
          </div>
        )}
        {time && slopeNames.length > 1 && rowsOf(slopeVals.map(classicFmt), slopeNames, "s-")}
      </div>
    </div>
  );
}

/** Publication number: the readout's 5 significant digits, real minus, thin space before the unit. */
export function figFmt(n: { v: number; unit: string; text?: string } | null | undefined): string | null {
  return n ? (n.text ?? fmtReadout(n.v, n.unit)) : null;
}

/**
 * TurboSpice and Publication layout: a group per cursor, tidied. The
 * trace (line sample + name) is named in the heading when both cursors are
 * on it, else on each cursor's title row; the fields are
 * one grid (label | box | label | box) shared by every group, so they line
 * up down the readout; quantities keep their own names, the difference is
 * Δ (2 − 1) (Ratio for AC) with 1/Δt and Slope, shown once both cursors
 * are placed; a missing value is an empty box; a click on a box copies its
 * value. `app` (TurboSpice) heads each cursor's group with its coloured tag,
 * as on the plot, and a rule of that colour down the group's left; the
 * difference gets a grey Δ tag and rule.
 */
function FigReadout({ grid, readings, doc, complex, variant }: { grid: ReadoutGrid; readings: CursorReading[]; doc: WaveformController; complex: boolean; variant: "app" | "figure" }) {
  const C = plotColors();
  const app = variant === "app";
  const names = grid.cols;
  const copyValue = (label: string, value: string) => void navigator.clipboard?.writeText(value.replace(/\u2009/g, " ")).then(() => notify(`${label} copied`, "success", 1000));
  const field = (label: string, value: string | null, key: string) => (
    <span className="fr-field" key={key}>
      <span className="fr-label">{label}</span>
      {value === null ? (
        <span className="fr-box na" />
      ) : (
        <span className="fr-box" title="Click to copy" onClick={() => copyValue(label, value)}>
          {value}
        </span>
      )}
    </span>
  );
  const rowsOf = (vals: (string | null)[], labels: string[], key: string) =>
    classicRows(vals.map((v, i) => ({ v, l: labels[i], i }))).map((pair, k) => (
      <div className="fr-row" key={`${key}${k}`}>
        {pair.map((f) => field(f.l, f.v, `${key}${f.i}`))}
      </div>
    ));
  // Both cursors on one trace: the heading names it (PlotStrip, or the floating heading), not each title row.
  const shared = sharedTrace(readings);
  const group = (i: 0 | 1) => {
    const r = readings.find((x) => x.index === i);
    const row = grid.rows.find((x) => x.kind === "cursor" && x.index === i);
    // Only placed cursors get a group (LTspice's N/A boxes stay in the classic style).
    if (!r) return null;
    return (
      <div className="fr-group" key={i} style={app ? ({ "--cur": C.cursor[i] } as React.CSSProperties) : undefined}>
        <div className="fr-title">
          {app && (
            <span className="wv-readout-tag" style={{ background: C.cursor[i] }}>
              {i + 1}
            </span>
          )}
          <span>Cursor {i + 1}</span>
          {!shared && <TraceLabel r={r} doc={doc} />}
          <span className="fr-run">
            <RunSwitch r={r} doc={doc} />
          </span>
        </div>
        {rowsOf(
          names.map((_, k) => figFmt(row?.vals[k])),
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
    <div className={`fr-readout ${variant}`} data-testid="readout-grid">
      {group(0)}
      {group(1)}
      {delta && (
        <div className="fr-group delta">
          <div className="fr-title">
            {app && <span className="wv-readout-tag delta">Δ</span>}
            <span>{app ? (complex ? "Ratio 2 / 1" : "2 − 1") : complex ? "Ratio (2 / 1)" : "Δ (2 − 1)"}</span>
          </div>
          {rowsOf(
            names.map((_, k) => figFmt(delta?.vals[k])),
            names,
            "d-",
          )}
          {time && (
            <div className="fr-row">
              {field("1/Δt", figFmt(freq?.vals[0]), "f")}
              {slopeNames.length === 1 && field("Slope", figFmt(slopeVals[0]), "s")}
            </div>
          )}
          {time && slopeNames.length > 1 && rowsOf(slopeVals.map(figFmt), slopeNames, "s-")}
        </div>
      )}
    </div>
  );
}
