/**
 * Readout for the two attached cursors: x and y (or magnitude, phase and
 * group delay) at each cursor, plus differences, 1/Δx, slope and — for
 * complex data — the ratio of the two values (dB and Δphase). Floating
 * (draggable by its header, kept off the plot's centre) or docked at the
 * right edge; stepped datasets get a run switcher (run i/N) per cursor.
 * Values can be copied as text.
 */
import { ChevronLeft, ChevronRight, Copy, GripHorizontal, PanelRight, PanelRightClose, X } from "lucide-react";
import { useStore } from "../util/store";
import { notify } from "../ui/toast";
import { asciiMinus, formatEngLabel, formatEngLabel as fmtEng } from "./axes";
import type { CursorReading, WaveformController } from "./controller";
import { useFloating } from "./floating";
import { plotColors, updateWavePrefs, wavePrefs } from "./prefs";

export interface Diff {
  label: string;
  text: string;
}

/** Difference rows between two cursor readings (pure; tested). */
export function cursorDiffs(a: CursorReading, b: CursorReading): Diff[] {
  const out: Diff[] = [];
  const dx = b.x - a.x;
  out.push({ label: "Δx", text: formatEngLabel(dx, a.xUnit, 5) });
  if (a.xUnit === "s" && dx !== 0) out.push({ label: "1/Δx", text: formatEngLabel(1 / Math.abs(dx), "Hz", 5) });
  if (a.xValue && b.xValue && a.xValue.unit === b.xValue.unit) out.push({ label: "Δ" + a.xValue.label, text: formatEngLabel(b.xValue.value - a.xValue.value, a.xValue.unit, 5) });
  const n = Math.min(a.values.length, b.values.length);
  for (let i = 0; i < n; i++) {
    const va = a.values[i];
    const vb = b.values[i];
    if (va.unit !== vb.unit || va.label !== vb.label) continue;
    const dy = vb.value - va.value;
    const name = a.values.length > 1 ? `Δ${va.label}` : "Δy";
    out.push({ label: name, text: formatEngLabel(dy, va.unit, 5) });
    if (a.values.length === 1 && dx !== 0) {
      const unit = va.unit && a.xUnit ? `${va.unit}/${a.xUnit}` : "";
      out.push({ label: "Slope", text: formatEngLabel(dy / dx, unit, 5) });
    }
  }
  if (a.complex && b.complex) {
    // Ratio of the complex values at the two cursors: gain (dB) and phase difference.
    const den = a.complex.re * a.complex.re + a.complex.im * a.complex.im;
    if (den > 0) {
      const re = (b.complex.re * a.complex.re + b.complex.im * a.complex.im) / den;
      const im = (b.complex.im * a.complex.re - b.complex.re * a.complex.im) / den;
      out.push({ label: "Ratio", text: `${formatEngLabel(20 * Math.log10(Math.hypot(re, im)), "dB", 5)} ∠ ${formatEngLabel((Math.atan2(im, re) * 180) / Math.PI, "°", 5)}` });
    }
  }
  return out;
}

/** Plain-text copy of the readout. */
export function readoutText(readings: CursorReading[], diffs: Diff[]): string {
  const lines: string[] = [];
  for (const r of readings) {
    lines.push(`Cursor ${r.index + 1}: ${r.traceName}${r.runLabel ? ` (${r.runLabel}, run ${r.runIndex + 1}/${r.runCount})` : ""}`);
    lines.push(`  x = ${formatEngLabel(r.x, r.xUnit, 6)}`);
    if (r.xValue) lines.push(`  ${r.xValue.label} = ${formatEngLabel(r.xValue.value, r.xValue.unit, 6)}`);
    for (const v of r.values) lines.push(`  ${v.label} = ${formatEngLabel(v.value, v.unit, 6)}`);
  }
  if (diffs.length) {
    lines.push("Difference:");
    for (const d of diffs) lines.push(`  ${d.label} = ${d.text}`);
  }
  return lines.join("\n");
}

/** `docked`: shown in the plot's rail (default: the dock preference; a narrow plot floats it, G-06). */
export function CursorReadout({ doc, docked: dockedProp }: { doc: WaveformController; docked?: boolean }) {
  const prefs = useStore(wavePrefs);
  const a = doc.cursorReading(0);
  const b = doc.cursorReading(1);
  const docked = dockedProp ?? prefs.readoutDock === "right";
  const float = useFloating(doc, "readoutPos", !docked && !!(a || b));
  if (!a && !b) return null;
  const readings = [a, b].filter((r): r is CursorReading => !!r);
  const diffs = a && b ? cursorDiffs(a, b) : [];
  const lt = prefs.plotTheme === "ltspice";
  const pos = float.pos;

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
          title="Copy values"
          aria-label="Copy cursor values"
          onClick={() => void navigator.clipboard?.writeText(readoutText(readings, diffs)).then(() => notify("Cursor values copied", "success", 1200))}
        >
          <Copy size={13} />
        </button>
        <button
          className="wv-readout-close"
          title={docked ? "Float the readout" : "Dock the readout at the right edge"}
          aria-label={docked ? "Float readout" : "Dock readout"}
          onClick={() => updateWavePrefs({ readoutDock: docked ? "float" : "right" })}
        >
          {docked ? <PanelRightClose size={13} /> : <PanelRight size={13} />}
        </button>
        <button className="wv-readout-close" title="Clear cursors" aria-label="Clear cursors" onClick={() => doc.clearCursors()}>
          <X size={13} />
        </button>
      </div>
      {lt ? (
        <LtReadout a={a} b={b} doc={doc} />
      ) : (
      <table className="wv-readout-table">
        <tbody>
          {readings.map((r) => (
            <ReadingRows key={r.index} r={r} doc={doc} />
          ))}
          {diffs.length > 0 && (
            <>
              <tr className="wv-readout-sep">
                <td colSpan={2}>Difference</td>
              </tr>
              {diffs.map((d) => (
                <tr key={d.label}>
                  <th>{d.label}</th>
                  <td>{d.text}</td>
                </tr>
              ))}
            </>
          )}
        </tbody>
      </table>
      )}
    </div>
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

function ReadingRows({ r, doc }: { r: CursorReading; doc: WaveformController }) {
  const C = plotColors();
  const color = C.cursor[r.index];
  return (
    <>
      <tr className="wv-readout-cursor">
        <td colSpan={2}>
          <span className="wv-readout-tag" style={{ background: color }}>
            {r.index + 1}
          </span>
          <span className="wv-readout-trace" style={{ color: doc.isStepped() && !r.rgb ? C.step(r.run) : C.trace(r.color, r.rgb) }}>
            {r.traceName}
          </span>
          {r.runLabel && (
            <span className="wv-readout-run">
              <button aria-label="Previous step" onClick={() => doc.cursorRun(r.index, -1)}>
                <ChevronLeft size={12} />
              </button>
              <span title={`Run ${r.runIndex + 1} of ${r.runCount} shown`}>
                {r.runLabel} <small>
                  ({r.runIndex + 1}/{r.runCount})
                </small>
              </span>
              <button aria-label="Next step" onClick={() => doc.cursorRun(r.index, 1)}>
                <ChevronRight size={12} />
              </button>
            </span>
          )}
        </td>
      </tr>
      <tr>
        <th>{r.xValue ? r.xUnit === "s" ? "time" : "x" : "x"}</th>
        <td>{formatEngLabel(r.x, r.xUnit, 5)}</td>
      </tr>
      {r.xValue && (
        <tr>
          <th>{r.xValue.label}</th>
          <td>{formatEngLabel(r.xValue.value, r.xValue.unit, 5)}</td>
        </tr>
      )}
      {r.values.map((v) => (
        <tr key={v.label}>
          <th>{v.label}</th>
          <td>{formatEngLabel(v.value, v.unit, 5)}</td>
        </tr>
      ))}
    </>
  );
}
