/**
 * Settings panes owned by the schematic renderer:
 *  - Colors: palette (Modern / Classic) with import/export, a swatch and
 *    hex value per colour role, and a live sample schematic and plot (click
 *    an item to pick its colour). Changes apply live and persist
 *    (renderSettings).
 *  - Drafting: schematic font (face, size, bold) and pen thickness.
 */
import { Download, Upload } from "lucide-react";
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
import { modOf, optionLabel, PrefChecks, PrefGroup, PrefRow, PrefSelect, type PrefOption } from "../settings/prefs";
import { clampPen, DEFAULT_FONT, DEFAULT_RENDER_SETTINGS, renderSettings, updateRenderSettings, type PaletteId } from "./renderSettings";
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
      title="Click an item to choose its color"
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
      title="Click an item to choose its color"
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
  if (v.kind !== "turbospice-colors" || typeof v.colors !== "object" || !v.colors) throw new Error("not a TurboSpice colors file");
  const known = new Set(COLOR_ROLES.map((r) => r.name));
  const colors: Record<string, string> = {};
  for (const [k, c] of Object.entries(v.colors)) if (known.has(k) && typeof c === "string" && parseColor(c)) colors[k] = c;
  return { kind: "turbospice-colors", version: 1, palette: v.palette === "classic" ? "classic" : "modern", colors };
}

const PALETTES: PrefOption<PaletteId>[] = [
  { value: "modern", label: "Modern", tip: "Follows the light or dark theme" },
  { value: "classic", label: "Classic", tip: "Grey page, blue wires, navy parts, black bold text" },
];

async function exportColors(): Promise<void> {
  const s = renderSettings.get();
  const file: ColorsFile = { kind: "turbospice-colors", version: 1, palette: s.palette, colors: Object.fromEntries(COLOR_ROLES.map((r) => [r.name, exportedRoleColor(r.name)])) };
  const path = await bridge.saveDialog({ title: "Export colors", defaultPath: "colors.json", filters: [{ name: "Colors", extensions: ["json"] }], export: true });
  if (!path) return;
  await bridge.writeFile(path, new TextEncoder().encode(JSON.stringify(file, null, 2)));
  notify("Colors exported", "info");
}

async function importColors(): Promise<void> {
  const paths = await bridge.openDialog({ title: "Import colors", filters: [{ name: "Colors", extensions: ["json"] }] });
  if (!paths?.length) return;
  try {
    const f = parseColorsFile(new TextDecoder().decode(await bridge.readFile(paths[0])));
    const k = overrideKey(f.palette, resolvedTheme());
    updateRenderSettings({ palette: f.palette, overrides: { ...renderSettings.get().overrides, [k]: f.colors } });
    notify("Colors imported", "info");
  } catch (e) {
    notify(`Couldn't import colors: ${String(e)}`, "warn");
  }
}

/** The palette row with the colours file's Import and Export. */
function PaletteGroup({ title }: { title?: string }): JSX.Element {
  const s = useStore(renderSettings);
  const d = DEFAULT_RENDER_SETTINGS.palette;
  return (
    <PrefGroup title={title}>
      <PrefRow label="Palette" keywords="modern classic scheme colors file import export" mod={{ changed: s.palette !== d, reset: () => updateRenderSettings({ palette: d }), def: optionLabel(PALETTES, d) }}>
        <PrefSelect<PaletteId> label="Palette" value={s.palette} options={PALETTES} onChange={(palette) => updateRenderSettings({ palette })} />
        <button className="ts-btn" title="Read a colors file" onClick={() => void importColors()}>
          <Upload size={13} /> Import…
        </button>
        <button className="ts-btn" title="Save these colors to a file" onClick={() => void exportColors()}>
          <Download size={13} /> Export…
        </button>
      </PrefRow>
    </PrefGroup>
  );
}

/** A hex field that commits on Enter or when it loses focus. */
function HexField({ value, label, onCommit }: { value: string; label: string; onCommit: (hex: string) => void }): JSX.Element {
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    if (draft !== null && parseColor(draft)) onCommit(draft);
    setDraft(null);
  };
  return (
    <input
      className={`ts-input mono pf-hex${draft !== null && !parseColor(draft) ? " invalid" : ""}`}
      value={draft ?? value}
      aria-label={label}
      spellCheck={false}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === "Enter") commit();
        else if (e.key === "Escape" && draft !== null) {
          e.preventDefault();
          setDraft(null);
        }
      }}
    />
  );
}

function RoleRow({ role, active, onSelect }: { role: ColorRole; active?: boolean; onSelect?: (name: string) => void }): JSX.Element {
  const s = useStore(renderSettings);
  const overridden = !!s.overrides[overrideKey(s.palette, resolvedTheme())]?.[role.name];
  const hex = roleHex(role.name);
  return (
    <PrefRow label={role.label} keywords={`color colour ${role.group}`} className={active ? "active" : undefined} mod={{ changed: overridden, reset: () => setRole(role.name, null) }}>
      <input type="color" className="pf-swatch" data-role={role.name} value={hex} aria-label={`${role.label} color`} onFocus={() => onSelect?.(role.name)} onChange={(e) => setRole(role.name, e.target.value)} />
      <HexField value={hex} label={`${role.label} hex color`} onCommit={(v) => setRole(role.name, v)} />
    </PrefRow>
  );
}

function RoleGroups({ active, onSelect }: { active?: string; onSelect?: (name: string) => void }): JSX.Element {
  useEmitter(themeChanged);
  return (
    <>
      {(["schematic", "waveform"] as const).map((g) => (
        <PrefGroup key={g} title={g === "schematic" ? "Schematic" : "Waveform"}>
          {COLOR_ROLES.filter((r) => r.group === g).map((r) => (
            <RoleRow key={r.name} role={r} active={active === r.name} onSelect={onSelect} />
          ))}
        </PrefGroup>
      ))}
    </>
  );
}

/** The Colors settings as plain rows (search and the Changed view). */
export function ColorRows(): JSX.Element {
  return (
    <>
      <PaletteGroup title="Palette" />
      <RoleGroups />
    </>
  );
}

/**
 * Settings › Colors: the palette, every colour role with its swatch, and a
 * live sample schematic and plot; clicking an item in a sample picks its colour.
 */
export function ColorsPane(): JSX.Element {
  const [role, setRoleSel] = useState("sch-wire");
  const listRef = useRef<HTMLDivElement>(null);
  const pick = (name: string) => {
    setRoleSel(name);
    const input = listRef.current?.querySelector<HTMLInputElement>(`input[data-role="${name}"]`);
    input?.closest(".pf-row")?.scrollIntoView({ block: "nearest" });
    input?.click();
  };
  return (
    <div className="pf cp-pane">
      <PaletteGroup />
      <div className="cp-split">
        <div className="cp-roles" ref={listRef}>
          <RoleGroups active={role} onSelect={setRoleSel} />
        </div>
        <div className="cp-preview">
          <h4 className="pf-head">Preview</h4>
          <SampleSchematic onPick={pick} active={role} />
          <SamplePlot onPick={pick} />
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------- drafting pane

const FONT_FACES = ["Arial", "Helvetica", "Liberation Sans", "Segoe UI", "Verdana", "Tahoma", "DejaVu Sans"];

const FONT_SCALES = [0.75, 0.9, 1, 1.15, 1.25, 1.5, 1.75, 2];

/** Text size choices as percentages of the file's sizes; an odd stored value stays listed. */
function fontScaleOptions(cur: number): { value: number; label: string }[] {
  const list = FONT_SCALES.includes(cur) ? FONT_SCALES : [...FONT_SCALES, cur].sort((a, b) => a - b);
  return list.map((v) => ({ value: v, label: `${Math.round(v * 100)}%${v === 1 ? " (default)" : ""}` }));
}

const PENS: PrefOption<number>[] = Array.from({ length: 10 }, (_, i) => ({ value: i + 1, label: `${i + 1} px` }));

/** Schematic text and line drawing, in Settings › Drafting. */
export function DraftingPane(): JSX.Element {
  const s = useStore(renderSettings);
  const f = s.font;
  const m = modOf(f, DEFAULT_FONT, (p) => updateRenderSettings({ font: { ...renderSettings.get().font, ...p } }));
  const faces = FONT_FACES.includes(f.family) ? FONT_FACES : [...FONT_FACES, f.family];
  return (
    <PrefGroup title="Text and lines">
      <PrefRow label="Font" keywords="drawing font face family" mod={m("family", DEFAULT_FONT.family)}>
        <PrefSelect<string> label="Font face" value={f.family} options={faces.map((n) => ({ value: n, label: n }))} onChange={(family) => updateRenderSettings({ font: { ...f, family } })} />
      </PrefRow>
      <PrefRow label="Text size" tip="Scale of the file's text sizes" keywords="drawing font size" mod={m("sizeScale", "100%")}>
        <PrefSelect<number> label="Font size" value={f.sizeScale} onChange={(sizeScale) => updateRenderSettings({ font: { ...f, sizeScale } })} options={fontScaleOptions(f.sizeScale)} />
      </PrefRow>
      <PrefChecks items={[{ label: "Bold text", keywords: "drawing font", checked: f.bold, onChange: (bold) => updateRenderSettings({ font: { ...f, bold } }), mod: m("bold") }]} />
      <PrefRow
        label="Pen thickness"
        tip="Wide shapes are drawn twice as thick"
        keywords="drawing line width"
        mod={{ changed: s.penThickness !== DEFAULT_RENDER_SETTINGS.penThickness, reset: () => updateRenderSettings({ penThickness: DEFAULT_RENDER_SETTINGS.penThickness }), def: `${DEFAULT_RENDER_SETTINGS.penThickness} px` }}
      >
        <PrefSelect<number> label="Pen thickness" value={s.penThickness} onChange={(n) => updateRenderSettings({ penThickness: clampPen(n) })} options={PENS} />
      </PrefRow>
    </PrefGroup>
  );
}
