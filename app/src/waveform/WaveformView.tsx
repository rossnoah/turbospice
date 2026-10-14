/**
 * The waveform document view: stacked plot panes (with resizable splits),
 * the cursor readout (floating or docked), the integration card, the mode
 * chip and the right-click menus — or an operating-point table for .op data.
 */
import { phoneLayout } from "../app/phone/phone";
import { useEffect, useRef, useState } from "react";
import { PanelRightOpen, Pause, Play } from "lucide-react";
import { useEmitter, useStore } from "../util/store";
import { WaveMenuHost, waveMenuOpen } from "./ContextMenu";
import type { WaveformController, WaveMode } from "./controller";
import { CursorReadout } from "./CursorReadout";
import { IntegrateCard } from "./IntegrateCard";
import { OpTable } from "./OpTable";
import { PlotPane } from "./PlotPane";
import { PlotStrip } from "./PlotStrip";
import { plotColors, updateWavePrefs, wavePrefs } from "./prefs";
import { railFits } from "./railFit";
import "./waveform.css";
import "./waveform-tools.css";

const CHIPS: Partial<Record<WaveMode, string>> = {
  zoomArea: "Zoom area: drag a rectangle",
  delete: "Delete: click a trace or annotation",
  text: "Place text: click in the plot",
  line: "Draw line: drag",
  arrow: "Draw arrow: drag",
  box: "Draw box: drag",
  ellipse: "Draw ellipse: drag",
  move: "Move: drag an annotation",
  stretch: "Stretch: drag an end point",
  duplicate: "Duplicate: drag an annotation",
  pan: "Pan: drag the plot",
  minmax: "Min/Max: drag across a range",
};

export function WaveformView({ doc }: { doc: WaveformController }) {
  useEmitter(doc.view);
  const prefs = useStore(wavePrefs);
  const phone = useStore(phoneLayout);
  const rootRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState<number | null>(null);

  useEffect(() => {
    const el = rootRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(() => setWidth(el.clientWidth));
    ro.observe(el);
    return () => ro.disconnect();
  }, [doc]);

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
  // Docked: the readout and integrate card live in a rail beside the plot, never over the data.
  // In a narrow plot the rail would squeeze the data away, so the cards float there instead.
  const dockPref = prefs.readoutDock === "right" && railFits(width);
  // Phones have no room for the rail or the strip: the readout floats, the tool bar has the actions.
  const docked = !phone && dockPref && (doc.hasCursors() || !!doc.integration);
  const C = plotColors();
  // Panes whose horizontal axis differs from the one below show their own labels.
  const xLabelsFor = (i: number) => !s.syncX || i === s.panes.length - 1 || models[i].xKind === "nyquist" || models[i + 1]?.xKind === "nyquist";

  return (
    <div
      ref={rootRef}
      className={`${cls}${docked ? " docked" : ""}`}
      style={{ background: C.bg, "--plot-bg": C.bg, "--plot-fg": C.fg, "--plot-text": C.text, "--plot-axis": C.axis } as React.CSSProperties}
      data-plot-theme={C.style.theme}
      tabIndex={-1}
      data-testid="waveform-view"
      onKeyDown={(e) => {
        // Arrow keys move the cursors (pan without cursors) unless a binding handled them.
        if (e.defaultPrevented || waveMenuOpen()) return;
        const t = e.target as HTMLElement;
        if (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT") return;
        const key = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" }[e.key] as "left" | "right" | "up" | "down" | undefined;
        if (!key) return;
        e.preventDefault();
        doc.arrowKey(key, { shift: e.shiftKey, ctrl: e.ctrlKey || e.metaKey });
      }}
    >
      {!phone && <PlotStrip doc={doc} rail={docked} />}
      <div className="wv-body">
        <div className="wv-panes">
          {s.panes.map((p, i) => (
            <PaneSlot key={p.id} weight={p.weight / total} fit={!!models[i].logic}>
              {i > 0 && <Splitter doc={doc} upper={s.panes[i - 1].id} lower={p.id} />}
              <PlotPane doc={doc} pane={p} xLabels={xLabelsFor(i)} rightAxis={rightAxis} active={s.panes.length > 1 && p.id === s.activePane} activeTrace={s.activeTrace} peers={models} />
            </PaneSlot>
          ))}
        </div>
        {docked && <ReadoutRail doc={doc} classic={C.style.theme === "classic"} />}
      </div>
      {!docked && (
        <>
          <CursorReadout doc={doc} docked={dockPref} />
          <IntegrateCard doc={doc} docked={dockPref} />
        </>
      )}
      {doc.live && (
        <button className={`wv-live-chip${doc.livePaused ? " paused" : ""}`} onClick={() => doc.setLivePaused(!doc.livePaused)} title={doc.livePaused ? "Resume plot updates" : "Pause plot updates (the simulation keeps running)"}>
          {doc.livePaused ? <Play size={12} /> : <Pause size={12} />}
          {doc.livePaused ? "Updates paused" : "Live"}
        </button>
      )}
      {CHIPS[doc.mode] && (
        <div className="wv-mode-chip">
          {CHIPS[doc.mode]}
          <span className="wv-mode-esc">Esc</span>
        </div>
      )}
      <WaveMenuHost />
    </div>
  );
}

const RAIL_MIN = 180;
const RAIL_MAX = 520;

/**
 * The docked readout column right of the plot: the cursor card and the
 * integrate card, resizable from its left edge and foldable to a thin strip
 * (both remembered). Only shown while there are cursors or an integration.
 */
function ReadoutRail({ doc, classic }: { doc: WaveformController; classic: boolean }) {
  const prefs = useStore(wavePrefs);
  const drag = useRef<{ sx: number; w: number } | null>(null);
  // The column only grows while it is open: values that get narrower (Bode
  // dB → phase, a cursor moved) must not shift the plot. Reset on resize.
  const rail = useRef<HTMLDivElement>(null);
  const [floor, setFloor] = useState(0);
  useEffect(() => setFloor(0), [classic, prefs.readoutCollapsed]);
  useEffect(() => {
    const el = rail.current;
    if (!el) return;
    const ro = new ResizeObserver(() => {
      if (!drag.current) setFloor((f) => Math.max(f, el.clientWidth));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, [prefs.readoutCollapsed]);
  if (prefs.readoutCollapsed) {
    return (
      <div className={`wv-rail collapsed${classic ? " classic" : ""}`} data-testid="readout-rail">
        <button className="wv-rail-expand" onClick={() => updateWavePrefs({ readoutCollapsed: false })} title="Show the cursor readout" aria-label="Show the cursor readout">
          <PanelRightOpen size={14} />
          <span>Cursors</span>
        </button>
      </div>
    );
  }
  const width = Math.max(RAIL_MIN, Math.min(RAIL_MAX, prefs.readoutWidth));
  const minWidth = Math.max(width, floor);
  return (
    // The column is at least the chosen width and grows to fit its table (AC has three columns), up to the CSS cap.
    <div ref={rail} className={`wv-rail${classic ? " classic" : ""}`} data-testid="readout-rail" style={{ "--rail-w": `${minWidth}px` } as React.CSSProperties}>
      <div
        className="wv-rail-resize"
        title="Drag to resize"
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = { sx: e.clientX, w: width };
          setFloor(0);
        }}
        onPointerMove={(e) => {
          const d = drag.current;
          if (d) updateWavePrefs({ readoutWidth: Math.round(Math.max(RAIL_MIN, Math.min(RAIL_MAX, d.w - (e.clientX - d.sx)))) });
        }}
        onPointerUp={() => {
          drag.current = null;
          setFloor(rail.current?.clientWidth ?? 0);
        }}
        onDoubleClick={() => {
          setFloor(0);
          updateWavePrefs({ readoutWidth: 256 });
        }}
      />
      <div className="wv-rail-cards">
        <CursorReadout doc={doc} />
        <IntegrateCard doc={doc} />
      </div>
    </div>
  );
}

/** `fit`: at least as tall as the pane's content needs (a logic pane's lanes). */
function PaneSlot({ weight, fit, children }: { weight: number; fit?: boolean; children: React.ReactNode }) {
  return (
    <div className="wv-pane-slot" style={{ flex: `${weight} 1 0px`, ...(fit ? { minHeight: "auto" } : null) }}>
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
