/**
 * The waveform document view: stacked plot panes (with resizable splits),
 * the floating cursor readout, or an operating-point table for .op data.
 */
import { useEffect, useRef } from "react";
import { useEmitter } from "../util/store";
import type { WaveformController } from "./controller";
import { CursorReadout } from "./CursorReadout";
import { OpTable } from "./OpTable";
import { PlotPane } from "./PlotPane";
import "./waveform.css";

export function WaveformView({ doc }: { doc: WaveformController }) {
  useEmitter(doc.view);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = rootRef.current;
    doc.root = el;
    return () => {
      if (doc.root === el) doc.root = null;
    };
  }, [doc]);

  const s = doc.state;
  const cls = `wv-root${doc.mode !== "normal" ? ` mode-${doc.mode}` : ""}`;

  if (doc.isOp()) {
    return (
      <div ref={rootRef} className={cls} tabIndex={-1}>
        <OpTable doc={doc} />
      </div>
    );
  }

  const models = s.panes.map((p) => doc.paneModel(p));
  const rightAxis = models.some((m) => m.axes[1] !== null);
  const total = s.panes.reduce((a, p) => a + p.weight, 0);

  return (
    <div ref={rootRef} className={cls} tabIndex={-1}>
      <div className="wv-panes">
        {s.panes.map((p, i) => (
          <PaneSlot key={p.id} weight={p.weight / total}>
            {i > 0 && <Splitter doc={doc} upper={s.panes[i - 1].id} lower={p.id} />}
            <PlotPane
              doc={doc}
              pane={p}
              xLabels={!s.syncX || i === s.panes.length - 1}
              rightAxis={rightAxis}
              active={s.panes.length > 1 && p.id === s.activePane}
              activeTrace={s.activeTrace}
            />
          </PaneSlot>
        ))}
      </div>
      <CursorReadout doc={doc} />
      {doc.mode !== "normal" && (
        <div className="wv-mode-chip">
          {doc.mode === "zoomArea" ? "Zoom area: drag a rectangle" : "Delete: click a trace"}
          <span className="wv-mode-esc">Esc</span>
        </div>
      )}
    </div>
  );
}

function PaneSlot({ weight, children }: { weight: number; children: React.ReactNode }) {
  return (
    <div className="wv-pane-slot" style={{ flex: `${weight} 1 0px` }}>
      {children}
    </div>
  );
}

/** Drag handle between two panes; redistributes their weights. */
function Splitter({ doc, upper, lower }: { doc: WaveformController; upper: string; lower: string }) {
  const drag = useRef<{ sy: number; hu: number; hl: number; wu: number; wl: number; base: typeof doc.state } | null>(null);
  return (
    <div
      className="wv-splitter"
      onPointerDown={(e) => {
        const el = e.currentTarget;
        const slot = el.parentElement;
        const prev = slot?.previousElementSibling as HTMLElement | null;
        if (!slot || !prev) return;
        el.setPointerCapture(e.pointerId);
        const pu = doc.state.panes.find((p) => p.id === upper)!;
        const pl = doc.state.panes.find((p) => p.id === lower)!;
        drag.current = { sy: e.clientY, hu: prev.offsetHeight, hl: slot.offsetHeight, wu: pu.weight, wl: pl.weight, base: doc.state };
      }}
      onPointerMove={(e) => {
        const d = drag.current;
        if (!d) return;
        const min = 60;
        const dy = Math.max(min - d.hu, Math.min(d.hl - min, e.clientY - d.sy));
        const sum = d.wu + d.wl;
        const hs = d.hu + d.hl;
        doc.setPaneWeights({ [upper]: (sum * (d.hu + dy)) / hs, [lower]: (sum * (d.hl - dy)) / hs }, true);
      }}
      onPointerUp={() => {
        const d = drag.current;
        drag.current = null;
        if (d) doc.endLive(d.base);
      }}
    />
  );
}
