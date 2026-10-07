/**
 * Floating readout for the two attached cursors: x and y (or magnitude and
 * phase) at each cursor, plus differences, 1/Δx and slope. Draggable by its
 * header; stepped datasets get a run switcher per cursor.
 */
import { useRef, useState } from "react";
import { ChevronLeft, ChevronRight, GripHorizontal, X } from "lucide-react";
import { cssVar } from "../styles/theme";
import { formatEngLabel } from "./axes";
import type { CursorReading, WaveformController } from "./controller";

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
  const n = Math.min(a.values.length, b.values.length);
  for (let i = 0; i < n; i++) {
    const va = a.values[i];
    const vb = b.values[i];
    if (va.unit !== vb.unit) continue;
    const dy = vb.value - va.value;
    const name = a.values.length > 1 ? `Δ${va.label}` : "Δy";
    out.push({ label: name, text: formatEngLabel(dy, va.unit, 5) });
    if (a.values.length === 1 && dx !== 0) {
      const unit = va.unit && a.xUnit ? `${va.unit}/${a.xUnit}` : "";
      out.push({ label: "Slope", text: formatEngLabel(dy / dx, unit, 5) });
    }
  }
  return out;
}

export function CursorReadout({ doc }: { doc: WaveformController }) {
  const a = doc.cursorReading(0);
  const b = doc.cursorReading(1);
  const [pos, setPos] = useState<{ right: number; top: number }>({ right: 14, top: 40 });
  const drag = useRef<{ sx: number; sy: number; right: number; top: number } | null>(null);
  if (!a && !b) return null;
  const readings = [a, b].filter((r): r is CursorReading => !!r);
  const diffs = a && b ? cursorDiffs(a, b) : [];

  return (
    <div className="wv-readout" style={{ right: pos.right, top: pos.top }} onPointerDown={(e) => e.stopPropagation()}>
      <div
        className="wv-readout-head"
        onPointerDown={(e) => {
          (e.target as HTMLElement).setPointerCapture(e.pointerId);
          drag.current = { sx: e.clientX, sy: e.clientY, ...pos };
        }}
        onPointerMove={(e) => {
          const d = drag.current;
          if (!d) return;
          setPos({ right: Math.max(0, d.right - (e.clientX - d.sx)), top: Math.max(0, d.top + (e.clientY - d.sy)) });
        }}
        onPointerUp={() => (drag.current = null)}
      >
        <GripHorizontal size={13} className="wv-readout-grip" />
        <span>Cursors</span>
        <button className="wv-readout-close" title="Clear cursors" aria-label="Clear cursors" onClick={() => doc.clearCursors()}>
          <X size={13} />
        </button>
      </div>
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
    </div>
  );
}

function ReadingRows({ r, doc }: { r: CursorReading; doc: WaveformController }) {
  const color = cssVar(r.index === 0 ? "--wave-cursor-1" : "--wave-cursor-2");
  return (
    <>
      <tr className="wv-readout-cursor">
        <td colSpan={2}>
          <span className="wv-readout-tag" style={{ background: color }}>
            {r.index + 1}
          </span>
          <span className="wv-readout-trace">{r.traceName}</span>
          {r.runLabel && (
            <span className="wv-readout-run">
              <button aria-label="Previous step" onClick={() => doc.cursorRun(r.index, -1)}>
                <ChevronLeft size={12} />
              </button>
              <span>{r.runLabel}</span>
              <button aria-label="Next step" onClick={() => doc.cursorRun(r.index, 1)}>
                <ChevronRight size={12} />
              </button>
            </span>
          )}
        </td>
      </tr>
      <tr>
        <th>x</th>
        <td>{formatEngLabel(r.x, r.xUnit, 5)}</td>
      </tr>
      {r.values.map((v) => (
        <tr key={v.label}>
          <th>{v.label}</th>
          <td>{formatEngLabel(v.value, v.unit, 5)}</td>
        </tr>
      ))}
    </>
  );
}
