/**
 * Settings panes owned by the schematic renderer:
 *  - Colors: palette (Modern / Classic), a clickable sample schematic and
 *    sample plot, a picker and red/green/blue sliders per colour role, Reset
 *    and import/export. Changes apply live and persist (renderSettings).
 *  - Drafting: schematic font (face, size, bold), pen thickness, page view,
 *    hidden attribute text and info badges.
 */
import { Download, Palette, RotateCcw, Upload } from "lucide-react";
import { useEffect, useMemo, useRef, useState, type JSX } from "react";
import { bridge } from "../bridge";
import { emptySchematic, newId, type Schematic, type SymbolDef } from "../model/schematic";
import { COLOR_ROLES, cssVar, overrideKey, resolvedTheme, themeChanged, type ColorRole } from "../styles/theme";
import { notify } from "../ui/toast";
import { useEmitter, useStore } from "../util/store";
import { builtinSymbol } from "./builtinSymbols";
import { distToSegment, fitScale, rectContainsPoint } from "./geometry";
import { hitTest } from "./hit";
import { emptyOverlay, parseColor, renderScene, toHex } from "./render";
import { clampPen, DEFAULT_FONT, renderSettings, updateRenderSettings, type PaletteId } from "./renderSettings";
import { buildScene, type Scene } from "./scene";
import "./schematic.css";

// ---------------------------------------------------------------- sample schematic

const SAMPLE_BLOCK: SymbolDef = {
  name: "sample-block",
  type: "BLOCK",
  shapes: [{ id: "sb-r", type: "RECTANGLE", width: "Normal", pts: [0, 0, 96, 96] }],
  texts: [],
  windows: [
    { id: 0, x: 48, y: -4, just: "Bottom", size: 2 },
    { id: 3, x: 48, y: 100, just: "Top", size: 2 },
  ],
  attrs: [
    ["Value", "REG"],
    ["Prefix", "X"],
  ],
  pins: [
    { x: 0, y: 32, just: "LEFT", offset: 8, name: "IN", order: 1 },
    { x: 0, y: 64, just: "LEFT", offset: 8, name: "_EN", order: 2 },
    { x: 96, y: 48, just: "RIGHT", offset: 8, name: "OUT", order: 3 },
  ],
  source: "sample",
};

function sampleSchematic(): Schematic {
  const s = emptySchematic();
  const w = (x1: number, y1: number, x2: number, y2: number) => s.wires.push({ id: newId("w"), x1, y1, x2, y2 });
  const sym = (name: string, x: number, y: number, inst: string, value?: string) =>
    s.symbols.push({ id: newId("s"), name, x, y, orient: "R0", windows: [], attrs: [["InstName", inst], ...(value ? [["Value", value] as [string, string]] : [])] });
  sym("voltage", 64, 32, "V1", "5");
  sym("res", 160, 32, "R1", "1k");
  sym("sample-block", 288, -16, "U1");
  w(64, 48, 64, 16);
  w(64, 16, 176, 16);
  w(176, 16, 176, 48);
  w(176, 16, 288, 16);
  w(384, 32, 448, 32);
  s.flags.push({ id: newId("f"), x: 64, y: 128, name: "0" }, { id: newId("f"), x: 176, y: 128, name: "0" }, { id: newId("f"), x: 448, y: 32, name: "out" });
  s.texts.push(
    { id: newId("t"), x: 16, y: 184, just: "Left", size: 2, kind: "directive", text: ".tran 1m" },
    { id: newId("t"), x: 16, y: -48, just: "Left", size: 2, kind: "comment", text: "Comment text" },
  );
  return s;
}

const lookup = (name: string) => (name === "sample-block" ? SAMPLE_BLOCK : builtinSymbol(name));

/** Colour role under a world point of the sample schematic. */
export function sampleRoleAt(scene: Scene, p: { x: number; y: number }, tol: number): string {
  for (const j of scene.conn.junctions) if (Math.abs(j.x - p.x) <= 6 && Math.abs(j.y - p.y) <= 6) return "sch-junction";
  for (const u of scene.conn.unconnectedPins) if (Math.abs(u.x - p.x) <= 6 && Math.abs(u.y - p.y) <= 6) return "sch-flag";
  const hit = hitTest(scene, p, tol);
  if (!hit) return "sch-bg";
  switch (hit.kind) {
    case "wire":
    case "bustap":
      return "sch-wire";
    case "flag": {
      const f = scene.flags.find((x) => x.flag.id === hit.id);
      return f && (f.style === "ground" || f.style === "com") ? "sch-ground" : "sch-label";
    }
    case "text": {
      const t = scene.texts.find((x) => x.item.id === hit.id);
      return t?.item.kind === "directive" ? "sch-directive" : "sch-comment";
    }
    case "symbol": {
      if (hit.attrId === 0) return "sch-inst";
      if (hit.attrId === 3) return "sch-value";
      if (hit.attrId !== undefined) return "sch-attr";
      const g = scene.symbolById.get(hit.id);
      if (g?.def?.type === "BLOCK") {
        const r = g.body;
        const edge = Math.min(distToSegment(p, r.x0, r.y0, r.x1, r.y0), distToSegment(p, r.x1, r.y0, r.x1, r.y1), distToSegment(p, r.x1, r.y1, r.x0, r.y1), distToSegment(p, r.x0, r.y1, r.x0, r.y0));
        if (edge > tol && rectContainsPoint(r, p)) return "sch-fill";
      }
      return "sch-symbol";
    }
    default:
      return "sch-shape";
  }
}

function SampleSchematic({ onPick, active }: { onPick: (role: string) => void; active: string }): JSX.Element {
  const ref = useRef<HTMLCanvasElement>(null);
  const scene = useMemo(() => buildScene(sampleSchematic(), lookup), []);
  const tick = useEmitter(themeChanged);
  const W = 380;
  const H = 210;
  const view = useMemo(() => fitScale(scene.bounds, W, H, { margin: 0.05, cap: 2 })!, [scene]);
  useEffect(() => {
    const c = ref.current;
    const ctx = c?.getContext("2d");
    if (!c || !ctx) return;
    const dpr = window.devicePixelRatio || 1;
    c.width = W * dpr;
    c.height = H * dpr;
    renderScene(ctx, { w: W, h: H, dpr }, scene, view, emptyOverlay(), { grid: true, unconnPins: true, anchors: false });
  }, [scene, view, tick]);
  return (
    <canvas
      ref={ref}
      className="cp-sample"
      style={{ width: W, height: H }}
      title="Click an item to choose its colour"
      data-active={active}
      onClick={(e) => {
        const r = e.currentTarget.getBoundingClientRect();
        const p = { x: (e.clientX - r.left - view.ox) / view.scale, y: (e.clientY - r.top - view.oy) / view.scale };
        onPick(sampleRoleAt(scene, p, 5 / view.scale));
      }}
    />
  );
}

// ---------------------------------------------------------------- sample plot

const PLOT = { w: 380, h: 210, l: 44, t: 14, r: 12, b: 28 };

function tracePoint(i: number, u: number): number {
  return 0.5 - 0.36 * Math.sin(u * Math.PI * (2 + i * 0.6) + i * 1.1) * Math.exp(-u * 0.5 * i);
}

function SamplePlot({ onPick }: { onPick: (role: string) => void }): JSX.Element {
  const ref = useRef<HTMLCanvasElement>(null);
  const tick = useEmitter(themeChanged);
  const n = 4;
  useEffect(() => {
    const c = ref.current;
    const ctx = c?.getContext("2d");
    if (!c || !ctx) return;
    const dpr = window.devicePixelRatio || 1;
    c.width = PLOT.w * dpr;
    c.height = PLOT.h * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const { w, h, l, t, r, b } = PLOT;
    const pw = w - l - r;
    const ph = h - t - b;
    ctx.fillStyle = cssVar("--wave-bg");
    ctx.fillRect(0, 0, w, h);
    ctx.strokeStyle = cssVar("--wave-grid");
    ctx.lineWidth = 1;
    for (let i = 1; i < 10; i++) {
      ctx.beginPath();
      ctx.moveTo(l + (pw * i) / 10 + 0.5, t);
      ctx.lineTo(l + (pw * i) / 10 + 0.5, t + ph);
      ctx.stroke();
    }
    for (let i = 1; i < 6; i++) {
      ctx.beginPath();
      ctx.moveTo(l, t + (ph * i) / 6 + 0.5);
      ctx.lineTo(l + pw, t + (ph * i) / 6 + 0.5);
      ctx.stroke();
    }
    ctx.strokeStyle = cssVar("--wave-axis");
    ctx.strokeRect(l + 0.5, t + 0.5, pw, ph);
    ctx.fillStyle = cssVar("--wave-text");
    ctx.font = `11px ${cssVar("--font-ui")}`;
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";
    ["1V", "0V", "-1V"].forEach((s, i) => ctx.fillText(s, l - 4, t + (ph * i) / 2));
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    ["0ms", "0.5ms", "1ms"].forEach((s, i) => ctx.fillText(s, l + (pw * i) / 2, t + ph + 6));
    for (let k = 0; k < n; k++) {
      ctx.strokeStyle = cssVar(`--trace-${k}`);
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      for (let i = 0; i <= 120; i++) {
        const u = i / 120;
        const x = l + u * pw;
        const y = t + tracePoint(k, u) * ph;
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      ctx.stroke();
    }
    for (const [k, x] of [
      ["--wave-cursor-1", 0.3],
      ["--wave-cursor-2", 0.72],
    ] as const) {
      ctx.strokeStyle = cssVar(k);
      ctx.setLineDash([4, 3]);
      ctx.beginPath();
      ctx.moveTo(l + x * pw + 0.5, t);
      ctx.lineTo(l + x * pw + 0.5, t + ph);
      ctx.stroke();
      ctx.setLineDash([]);
    }
  }, [tick]);
  return (
    <canvas
      ref={ref}
      className="cp-sample"
      style={{ width: PLOT.w, height: PLOT.h }}
      title="Click an item to choose its colour"
      onClick={(e) => {
        const rc = e.currentTarget.getBoundingClientRect();
        const x = e.clientX - rc.left;
        const y = e.clientY - rc.top;
        const { l, t, r, b, w, h } = PLOT;
        const pw = w - l - r;
        const ph = h - t - b;
        if (x < l - 2 || y > t + ph + 2) return onPick("wave-text");
        if (Math.abs(x - l) < 3 || Math.abs(x - l - pw) < 3 || Math.abs(y - t) < 3 || Math.abs(y - t - ph) < 3) return onPick("wave-axis");
        const u = (x - l) / pw;
        for (let k = 0; k < n; k++) if (Math.abs(t + tracePoint(k, u) * ph - y) < 5) return onPick(`trace-${k}`);
        if (Math.abs(u - 0.3) * pw < 3) return onPick("wave-cursor-1");
        if (Math.abs(u - 0.72) * pw < 3) return onPick("wave-cursor-2");
        const gx = ((x - l) / pw) * 10;
        const gy = ((y - t) / ph) * 6;
        if (Math.abs(gx - Math.round(gx)) * (pw / 10) < 2 || Math.abs(gy - Math.round(gy)) * (ph / 6) < 2) return onPick("wave-grid");
        onPick("wave-bg");
      }}
    />
  );
}

// ---------------------------------------------------------------- colours pane

/** `#rrggbb` for a role's current colour (alpha dropped). */
export function roleHex(name: string): string {
  const c = parseColor(cssVar(`--${name}`));
  return c ? toHex(c[0], c[1], c[2]) : "#000000";
}

/** A role's colour for the colours file: `#rrggbb`, or `rgba()` when translucent. */
function exportedRoleColor(name: string): string {
  const v = cssVar(`--${name}`);
  const c = parseColor(v);
  return c && c[3] < 1 ? `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${c[3]})` : roleHex(name);
}

/**
 * Colour to store for a role picked as `#rrggbb`: translucent roles (the
 * selection-rectangle fill, page shadow) keep their current opacity.
 */
export function withRoleAlpha(name: string, color: string): string {
  const cur = parseColor(cssVar(`--${name}`));
  const c = parseColor(color);
  if (!cur || !c || cur[3] >= 1 || c[3] < 1) return color;
  return `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${Math.round(cur[3] * 1000) / 1000})`;
}

function setRole(name: string, color0: string | null): void {
  const color = color0 === null ? null : withRoleAlpha(name, color0);
  const s = renderSettings.get();
  const key = overrideKey(s.palette, resolvedTheme());
  const cur = { ...(s.overrides[key] ?? {}) };
  if (color === null) delete cur[name];
  else cur[name] = color;
  updateRenderSettings({ overrides: { ...s.overrides, [key]: cur } });
}

/** The colours file written by Export and read by Import. */
export interface ColorsFile {
  kind: "turbospice-colors";
  version: 1;
  palette: PaletteId;
  colors: Record<string, string>;
}

export function parseColorsFile(text: string): ColorsFile {
  const v = JSON.parse(text) as Partial<ColorsFile>;
  if (v.kind !== "turbospice-colors" || typeof v.colors !== "object" || !v.colors) throw new Error("not a TurboSpice colours file");
  const known = new Set(COLOR_ROLES.map((r) => r.name));
  const colors: Record<string, string> = {};
  for (const [k, c] of Object.entries(v.colors)) if (known.has(k) && typeof c === "string" && parseColor(c)) colors[k] = c;
  return { kind: "turbospice-colors", version: 1, palette: v.palette === "classic" ? "classic" : "modern", colors };
}

export function ColorsPane(): JSX.Element {
  const s = useStore(renderSettings);
  useEmitter(themeChanged);
  const [group, setGroup] = useState<ColorRole["group"]>("schematic");
  const [role, setRoleSel] = useState("sch-wire");
  const roles = COLOR_ROLES.filter((r) => r.group === group);
  const current = COLOR_ROLES.find((r) => r.name === role) ?? roles[0];
  const hex = roleHex(current.name);
  const rgb = parseColor(hex) ?? [0, 0, 0, 1];
  const key = overrideKey(s.palette, resolvedTheme());
  const overridden = !!s.overrides[key]?.[current.name];
  const pick = (r: string) => {
    setRoleSel(r);
    setGroup(r.startsWith("sch-") ? "schematic" : "waveform");
  };
  const palettes: { id: PaletteId; label: string; hint: string }[] = [
    { id: "modern", label: "Modern", hint: "Follows the light or dark theme" },
    { id: "classic", label: "Classic", hint: "Grey page, blue wires, navy parts, black bold text" },
  ];

  const exportFile = async () => {
    const file: ColorsFile = { kind: "turbospice-colors", version: 1, palette: s.palette, colors: Object.fromEntries(COLOR_ROLES.map((r) => [r.name, exportedRoleColor(r.name)])) };
    const path = await bridge.saveDialog({ title: "Export colours", defaultPath: "colors.json", filters: [{ name: "Colours", extensions: ["json"] }] });
    if (!path) return;
    await bridge.writeFile(path, new TextEncoder().encode(JSON.stringify(file, null, 2)));
    notify("Colours exported", "info");
  };
  const importFile = async () => {
    const paths = await bridge.openDialog({ title: "Import colours", filters: [{ name: "Colours", extensions: ["json"] }] });
    if (!paths?.length) return;
    try {
      const f = parseColorsFile(new TextDecoder().decode(await bridge.readFile(paths[0])));
      const k = overrideKey(f.palette, resolvedTheme());
      updateRenderSettings({ palette: f.palette, overrides: { ...renderSettings.get().overrides, [k]: f.colors } });
      notify("Colours imported", "info");
    } catch (e) {
      notify(`Couldn't import colours: ${String(e)}`, "warn");
    }
  };

  return (
    <div className="cp-pane">
      <h3>Palette</h3>
      <div className="ts-segmented" role="radiogroup" aria-label="Palette">
        {palettes.map((p) => (
          <button key={p.id} role="radio" aria-checked={s.palette === p.id} className={s.palette === p.id ? "active" : ""} title={p.hint} onClick={() => updateRenderSettings({ palette: p.id })}>
            <Palette size={14} /> {p.label}
          </button>
        ))}
      </div>
      <div className="cp-tabs" role="tablist">
        {(["schematic", "waveform"] as const).map((g) => (
          <button
            key={g}
            role="tab"
            aria-selected={group === g}
            className={group === g ? "active" : ""}
            onClick={() => {
              setGroup(g);
              setRoleSel(COLOR_ROLES.find((r) => r.group === g)!.name);
            }}
          >
            {g === "schematic" ? "Schematic" : "Waveform"}
          </button>
        ))}
      </div>
      <div className="cp-body">
        <div className="cp-left">
          {group === "schematic" ? <SampleSchematic onPick={pick} active={current.name} /> : <SamplePlot onPick={pick} />}
          <div className="cp-caption">Click an item in the sample to pick its colour.</div>
        </div>
        <div className="cp-right">
          <label className="ts-field">
            <span>Item</span>
            <select className="ts-input" value={current.name} onChange={(e) => setRoleSel(e.target.value)} aria-label="Colour item">
              {roles.map((r) => (
                <option key={r.name} value={r.name}>
                  {r.label}
                  {s.overrides[key]?.[r.name] ? " •" : ""}
                </option>
              ))}
            </select>
          </label>
          <div className="cp-pick">
            <input type="color" value={hex} aria-label={`${current.label} colour`} onChange={(e) => setRole(current.name, e.target.value)} />
            <input className="ts-input mono cp-hex" value={hex} aria-label="Hex colour" onChange={(e) => parseColor(e.target.value) && setRole(current.name, e.target.value)} />
          </div>
          <fieldset className="cp-mix">
            <legend>Colour mix</legend>
            {(["Red", "Green", "Blue"] as const).map((n, i) => (
              <label key={n} className="cp-slider">
                <span>{n}</span>
                <input
                  type="range"
                  min={0}
                  max={255}
                  value={rgb[i]}
                  aria-label={n}
                  onChange={(e) => {
                    const c = [rgb[0], rgb[1], rgb[2]];
                    c[i] = Number(e.target.value);
                    setRole(current.name, toHex(c[0], c[1], c[2]));
                  }}
                />
                <span className="mono">{rgb[i]}</span>
              </label>
            ))}
          </fieldset>
          <div className="cp-buttons">
            <button className="ts-btn" disabled={!overridden} onClick={() => setRole(current.name, null)} title="Back to the palette's colour for this item">
              <RotateCcw size={14} /> Reset item
            </button>
            <button className="ts-btn" onClick={() => updateRenderSettings({ overrides: { ...s.overrides, [key]: {} } })} title="Back to the palette's colours">
              <RotateCcw size={14} /> Reset all
            </button>
            <button className="ts-btn" onClick={() => void importFile()}>
              <Upload size={14} /> Import…
            </button>
            <button className="ts-btn" onClick={() => void exportFile()}>
              <Download size={14} /> Export…
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------- drafting pane

const FONT_FACES = ["Arial", "Helvetica", "Liberation Sans", "Segoe UI", "Verdana", "Tahoma", "DejaVu Sans"];

export function DraftingPane(): JSX.Element {
  const s = useStore(renderSettings);
  const f = s.font;
  return (
    <div className="cp-pane">
      <h3>Schematic font</h3>
      <div className="cp-row">
        <label className="ts-field">
          <span>Face</span>
          <select className="ts-input" value={FONT_FACES.includes(f.family) ? f.family : ""} onChange={(e) => updateRenderSettings({ font: { ...f, family: e.target.value || f.family } })}>
            {FONT_FACES.map((n) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
            {!FONT_FACES.includes(f.family) && <option value="">{f.family}</option>}
          </select>
        </label>
        <label className="ts-field">
          <span>Size</span>
          <input
            className="ts-input"
            type="number"
            min={0.5}
            max={2}
            step={0.05}
            value={f.sizeScale}
            onChange={(e) => {
              const v = Number(e.target.value);
              if (v >= 0.5 && v <= 2) updateRenderSettings({ font: { ...f, sizeScale: v } });
            }}
          />
        </label>
        <label className="ts-check cp-bold">
          <input type="checkbox" checked={f.bold} onChange={(e) => updateRenderSettings({ font: { ...f, bold: e.target.checked } })} />
          Bold
        </label>
        <button className="ts-btn" onClick={() => updateRenderSettings({ font: DEFAULT_FONT })} title="Arial, size 1.0, bold">
          <RotateCcw size={14} /> Default
        </button>
      </div>
      <h3>Lines</h3>
      <label className="ts-field cp-narrow">
        <span>Pen thickness (pixels)</span>
        <select className="ts-input" value={s.penThickness} onChange={(e) => updateRenderSettings({ penThickness: clampPen(Number(e.target.value)) })}>
          {Array.from({ length: 10 }, (_, i) => i + 1).map((n) => (
            <option key={n} value={n}>
              {n}
            </option>
          ))}
        </select>
      </label>
      <p className="ts-hint">Shapes drawn with the Wide style are twice as thick.</p>
      <h3>View</h3>
      <label className="ts-check">
        <input type="checkbox" checked={s.pageView} onChange={(e) => updateRenderSettings({ pageView: e.target.checked })} />
        Page view: draw the sheet as a page on a desk
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.showHiddenText} onChange={(e) => updateRenderSettings({ showHiddenText: e.target.checked })} />
        Show hidden attribute text (dimmed)
      </label>
      <label className="ts-check">
        <input type="checkbox" checked={s.infoBadges} onChange={(e) => updateRenderSettings({ infoBadges: e.target.checked })} />
        Show info-level problem badges on the schematic
      </label>
    </div>
  );
}
