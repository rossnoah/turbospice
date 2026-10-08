import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { emptySchematic, type Flag, type Schematic, type SymbolDef, type SymbolInstance, type Wire } from "../model/schematic";
import { CLASSIC_PALETTE, COLOR_ROLES, overrideKey, paletteVars } from "../styles/theme";
import { builtinSymbol } from "./builtinSymbols";
import { parseColorsFile, sampleRoleAt, withRoleAlpha } from "./colorsPane";
import type { Problem } from "./diagnostics";
import { badgePos, badgeVisible, BADGE_R } from "./diagnosticsOverlay";
import { clipboardImageItems, imageLayout, renderSchematicSvg, SvgContext } from "./exportImage";
import { FIT_AUTO_CAP, FIT_OVERLAY_BOTTOM, fitScale, fontHeight, rectIntersects } from "./geometry";
import { hitTest } from "./hit";
import { emptyOverlay, isWide, mixColor, parseColor, penPixels, PRINT_PALETTE, renderScene, toHex } from "./render";
import { DEFAULT_RENDER_SETTINGS, renderCommands, renderSettings, sceneStyleVersion, updateRenderSettings } from "./renderSettings";
import { buildScene, COM_LEAD, GND_DEPTH, GND_HALF_W, type Scene } from "./scene";
import { baselineOffset, blockSize, canvasFont, capHeight, overbarText, unitWidth } from "./text";
import { allRibbonCommands } from "../app/ribbon/ribbonSpec";
import { menuFor, type MenuItemSpec } from "../app/menuSpec";

let seq = 0;
const sym = (name: string, x: number, y: number, inst: string, extra: Partial<SymbolInstance> = {}): SymbolInstance => ({
  id: `s${++seq}`,
  name,
  x,
  y,
  orient: "R0",
  windows: [],
  attrs: [["InstName", inst]],
  ...extra,
});
const wire = (x1: number, y1: number, x2: number, y2: number): Wire => ({ id: `w${++seq}`, x1, y1, x2, y2 });
const flag = (x: number, y: number, name: string, iopin?: Flag["iopin"]): Flag => ({ id: `f${++seq}`, x, y, name, iopin });
const make = (parts: Partial<Schematic>): Schematic => ({ ...emptySchematic(), ...parts });

/** An IC block of our own: a filled rectangle, an overbar pin and a normal one. */
const BLOCK: SymbolDef = {
  name: "blk",
  type: "BLOCK",
  shapes: [{ id: "r", type: "RECTANGLE", width: "Normal", pts: [0, 0, 96, 96] }],
  texts: [],
  windows: [
    { id: 0, x: 48, y: -4, just: "Bottom", size: 2 },
    { id: 3, x: 48, y: 100, just: "Top", size: 2 },
    { id: 38, x: 48, y: 130, just: "Invisible", size: 2 },
  ],
  attrs: [
    ["Value", "BLK"],
    ["SpiceModel", "HIDDENMODEL"],
  ],
  pins: [
    { x: 0, y: 32, just: "LEFT", offset: 8, name: "_SHDN", order: 1 },
    { x: 96, y: 32, just: "RIGHT", offset: 8, name: "OUT", order: 2 },
  ],
  source: "test",
};
const lookup = (n: string) => (n === "blk" ? BLOCK : builtinSymbol(n));

afterEach(() => updateRenderSettings({ ...DEFAULT_RENDER_SETTINGS }));

// ---------------------------------------------------------------- tokens

function themeBlock(theme: "light" | "dark"): Record<string, string> {
  const css = readFileSync(join(__dirname, "../styles/theme.css"), "utf8");
  const start = theme === "light" ? css.indexOf('[data-theme="light"]') : css.indexOf(":root");
  const body = css.slice(css.indexOf("{", start) + 1, css.indexOf("\n}", start));
  const out: Record<string, string> = {};
  for (const m of body.matchAll(/--([\w-]+):\s*([^;]+);/g)) out[m[1]] = m[2].trim();
  return out;
}

const lum = (c: string) => {
  const p = parseColor(c)!;
  return (0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]) / 255;
};
const isBlue = (c: string) => {
  const p = parseColor(c)!;
  return p[2] > p[0] + 40 && p[2] > p[1] + 20;
};

describe("theme tokens (P1-01, P1-04)", () => {
  it("draws directives in the text colour and comments in blue (light)", () => {
    const t = themeBlock("light");
    expect(lum(t["sch-directive"])).toBeLessThan(0.15);
    expect(isBlue(t["sch-comment"])).toBe(true);
  });

  it("draws directives white and comments light blue (dark)", () => {
    const t = themeBlock("dark");
    expect(lum(t["sch-directive"])).toBeGreaterThan(0.85);
    expect(isBlue(t["sch-comment"])).toBe(true);
    expect(lum(t["sch-comment"])).toBeGreaterThan(0.5);
  });

  it("defines every schematic colour role in both themes", () => {
    for (const theme of ["light", "dark"] as const) {
      const t = themeBlock(theme);
      for (const r of COLOR_ROLES) expect(t[r.name], `${theme} ${r.name}`).toBeDefined();
    }
  });

  it("Classic is a grey page with blue wires, navy bodies, black text and pale-yellow fill", () => {
    const c = CLASSIC_PALETTE;
    const bg = parseColor(c["sch-bg"])!;
    expect(Math.abs(bg[0] - bg[2])).toBeLessThan(8);
    expect(lum(c["sch-bg"])).toBeGreaterThan(0.6);
    expect(lum(c["sch-bg"])).toBeLessThan(0.85);
    expect(isBlue(c["sch-wire"])).toBe(true);
    expect(isBlue(c["sch-symbol"])).toBe(true);
    expect(lum(c["sch-symbol"])).toBeLessThan(0.2);
    for (const k of ["sch-inst", "sch-value", "sch-directive", "sch-label"]) expect(lum(c[k])).toBeLessThan(0.05);
    const fill = parseColor(c["sch-fill"])!;
    expect(fill[0]).toBeGreaterThan(240);
    expect(fill[2]).toBeLessThan(fill[0] - 30);
  });

  it("layers overrides per palette and theme", () => {
    const ov = { classic: { "sch-wire": "#123456" }, "modern-light": { "sch-bg": "#fafafa" } };
    expect(paletteVars("modern", "dark", ov)).toEqual({});
    expect(paletteVars("modern", "light", ov)).toEqual({ "sch-bg": "#fafafa" });
    const cl = paletteVars("classic", "light", ov);
    expect(cl["sch-wire"]).toBe("#123456");
    expect(cl["sch-bg"]).toBe(CLASSIC_PALETTE["sch-bg"]);
    expect(overrideKey("classic", "dark")).toBe("classic");
    expect(overrideKey("modern", "dark")).toBe("modern-dark");
  });
});

describe("colour maths", () => {
  it("parses hex and rgb forms", () => {
    expect(parseColor("#fff")).toEqual([255, 255, 255, 1]);
    expect(parseColor("#0f766e")).toEqual([15, 118, 110, 1]);
    expect(parseColor("rgba(2, 132, 199, 0.12)")).toEqual([2, 132, 199, 0.12]);
    expect(parseColor("nonsense")).toBeNull();
    expect(toHex(255, 0, 128)).toBe("#ff0080");
  });

  it("mixes colours for the hover tint", () => {
    expect(mixColor("#000000", "#ffffff", 0.5)).toBe("#808080");
    expect(mixColor("#ff0000", "#0000ff", 0)).toBe("#ff0000");
  });
});

// ---------------------------------------------------------------- text

describe("schematic font (P1-02, P1-06, P2-07)", () => {
  it("is bold Arial by default and measures with the drawn weight", () => {
    expect(canvasFont(16)).toMatch(/^bold 16px Arial/);
    const bold = unitWidth("1.234567k");
    updateRenderSettings({ font: { family: "Arial", sizeScale: 1, bold: false } });
    expect(canvasFont(16)).toMatch(/^16px Arial/);
    // The width cache is cleared when the weight changes.
    expect(unitWidth("1.234567k")).toBeLessThan(bold);
  });

  it("scales text with the size setting and bumps the scene style version", () => {
    const v0 = sceneStyleVersion();
    const sch = make({ symbols: [sym("res", 0, 0, "R1")] });
    const em0 = buildScene(sch, lookup).symbols[0].texts[0].em;
    updateRenderSettings({ font: { family: "Arial", sizeScale: 1.5, bold: true } });
    expect(sceneStyleVersion()).toBeGreaterThan(v0);
    expect(buildScene(sch, lookup).symbols[0].texts[0].em).toBeCloseTo(em0 * 1.5);
  });

  it("draws a leading underscore as an overbar", () => {
    expect(overbarText("_SHDN")).toEqual({ text: "SHDN", overbar: true });
    expect(overbarText("_")).toEqual({ text: "_", overbar: false });
    expect(overbarText("OUT")).toEqual({ text: "OUT", overbar: false });
    const g = buildScene(make({ symbols: [sym("blk", 0, 0, "U1")] }), lookup).symbols[0];
    const shdn = g.texts.find((t) => t.role === "pinname" && t.text === "SHDN")!;
    expect(shdn.overbar).toBe(true);
    // Measured without the underscore.
    expect(shdn.box.x1 - shdn.box.x0).toBeCloseTo(blockSize("SHDN", shdn.em).w);
  });

  it("draws pin names full size", () => {
    const g = buildScene(make({ symbols: [sym("blk", 0, 0, "U1")] }), lookup).symbols[0];
    const out = g.texts.find((t) => t.text === "OUT")!;
    expect(out.em).toBe(fontHeight(2));
  });

  it("hit-tests the whole width of a long bold value", () => {
    const sch = make({ symbols: [{ ...sym("res", 0, 0, "R1"), attrs: [["InstName", "R1"], ["Value", "1.234567k tol=1% pwr=0.25"]] }] });
    const scene = buildScene(sch, lookup);
    const v = scene.symbols[0].texts.find((t) => t.role === "value")!;
    const w = blockSize(v.text, v.em).w;
    expect(v.box.x1 - v.box.x0).toBeCloseTo(w);
    const nearEnd = { x: v.box.x1 - 1, y: (v.box.y0 + v.box.y1) / 2 };
    expect(hitTest(scene, nearEnd, 2)).toMatchObject({ kind: "symbol", attrId: 3 });
  });
});

// ---------------------------------------------------------------- flags and labels

describe("ground, COM and labels (P0-09, P2-01, P2-03)", () => {
  it("ground is a triangle below the point, COM a lead plus arrowhead", () => {
    const scene = buildScene(make({ flags: [flag(0, 0, "0"), flag(100, 0, "COM")] }), lookup);
    const [g, c] = scene.flags;
    expect(g.style).toBe("ground");
    expect(g.box).toEqual({ x0: -GND_HALF_W, y0: 0, x1: GND_HALF_W, y1: GND_DEPTH });
    expect(c.style).toBe("com");
    expect(c.box.y1).toBe(COM_LEAD);
    expect(hitTest(scene, { x: 0, y: GND_DEPTH - 2 }, 2)).toMatchObject({ kind: "flag", id: g.flag.id });
    expect(hitTest(scene, { x: 100, y: COM_LEAD - 2 }, 2)).toMatchObject({ kind: "flag", id: c.flag.id });
    expect(hitTest(scene, { x: 0, y: GND_DEPTH + 12 }, 2)).toBeNull();
  });

  it("knows whether a label is attached", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 96, 0)], flags: [flag(96, 0, "a"), flag(48, 0, "mid"), flag(300, 300, "lonely")] }), lookup);
    expect(scene.flags.map((f) => f.connected)).toEqual([true, true, false]);
  });

  it("puts corner labels above the point", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 96, 0), wire(0, 0, 0, 96)], flags: [flag(0, 0, "corner")] }), lookup);
    const t = scene.flags[0].text!;
    expect(t.place.v).toBe("bottom");
    expect(t.box.y1).toBeLessThan(0);
  });

  it("puts a label between a wire end and a pin beside the line", () => {
    // A resistor pin at (16,16) with a wire going up from it.
    const scene = buildScene(make({ symbols: [sym("res", 0, 0, "R1")], wires: [wire(16, 16, 16, -32)], flags: [flag(16, 16, "n1")] }), lookup);
    const t = scene.flags[0].text!;
    expect(t.box.x0).toBeGreaterThan(16);
  });

  it("nudges a label off an instance name", () => {
    // R1's name sits right of the body at (36,40); a label at the left end of a wire to its right would extend over it.
    const sch = make({ symbols: [sym("res", 0, 0, "R1")], wires: [wire(30, 44, 200, 44)], flags: [flag(30, 44, "NET_WITH_LONG_NAME")] });
    const scene = buildScene(sch, lookup);
    const inst = scene.symbols[0].texts.find((t) => t.role === "inst")!;
    expect(rectIntersects(inst.box, scene.flags[0].text!.box)).toBe(false);
  });
});

// ---------------------------------------------------------------- render output (recorded as SVG)

function svgOf(scene: Scene, prefs: Partial<Parameters<typeof renderScene>[5]> = {}, overlay = emptyOverlay()): string {
  const ctx = new SvgContext(800, 600);
  renderScene(ctx as unknown as CanvasRenderingContext2D, { w: 800, h: 600, dpr: 1 }, scene, { scale: 1, ox: 200, oy: 200 }, overlay, {
    grid: false,
    unconnPins: true,
    anchors: false,
    palette: PRINT_PALETTE,
    ...prefs,
  });
  return ctx.toString("#fff");
}

describe("renderer (P1-05, P2-04, P2-05, P2-06, P2-08, P2-10)", () => {
  it("fills symbol rectangles before drawing outlines", () => {
    const svg = svgOf(buildScene(make({ symbols: [sym("blk", 0, 0, "U1")] }), lookup));
    const fill = svg.indexOf(`fill="${PRINT_PALETTE["sch-fill"]}"`);
    const outline = svg.indexOf(`stroke="${PRINT_PALETTE["sch-symbol"]}"`);
    expect(fill).toBeGreaterThan(0);
    expect(fill).toBeLessThan(outline);
  });

  it("hides wires behind a filled body", () => {
    const svg = svgOf(buildScene(make({ symbols: [sym("blk", 0, 0, "U1")], wires: [wire(-50, 48, 150, 48)] }), lookup));
    expect(svg.indexOf(`stroke="${PRINT_PALETTE["sch-wire"]}"`)).toBeLessThan(svg.indexOf(`fill="${PRINT_PALETTE["sch-fill"]}"`));
  });

  it("draws junctions as 8-unit filled squares after labels", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 96, 0), wire(96, 0, 192, 0), wire(96, 0, 96, 96)], flags: [flag(96, 0, "n")] }), lookup);
    const svg = svgOf(scene);
    const sq = svg.match(new RegExp(`<path d="M292 196L300 196L300 204L292 204Z" fill="${PRINT_PALETTE["sch-junction"]}"`));
    expect(sq).not.toBeNull();
    expect(svg.lastIndexOf(">n</text>")).toBeLessThan(svg.indexOf("M292 196L300 196"));
  });

  it("draws the ground as a closed triangle with no lead", () => {
    const svg = svgOf(buildScene(make({ flags: [flag(0, 0, "0")] }), lookup));
    expect(svg).toContain(`<path d="M184 200L216 200L200 216Z"`);
  });

  it("draws a label's anchor square only when unconnected", () => {
    const sq = (svg: string) => (svg.match(new RegExp(`stroke="${PRINT_PALETTE["sch-flag"]}"`, "g")) ?? []).length;
    const lone = svgOf(buildScene(make({ flags: [flag(0, 0, "x")] }), lookup), { unconnPins: false });
    const tied = svgOf(buildScene(make({ wires: [wire(0, 0, 64, 0)], flags: [flag(0, 0, "x")] }), lookup), { unconnPins: false });
    expect(sq(lone)).toBe(1);
    expect(sq(tied)).toBe(0);
  });

  it("outlines IOPIN ports in the wire colour", () => {
    const svg = svgOf(buildScene(make({ wires: [wire(0, 0, 64, 0)], flags: [flag(0, 0, "IN", "In")] }), lookup));
    expect((svg.match(new RegExp(`stroke="${PRINT_PALETTE["sch-wire"]}"`, "g")) ?? []).length).toBeGreaterThanOrEqual(2);
  });

  it("selection gets the select colour and a dashed box; hover only a tint", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 64, 0)] }), lookup);
    const id = scene.sch.wires[0].id;
    const sel = svgOf(scene, {}, { ...emptyOverlay(), selected: new Set([id]) });
    expect(sel).toContain(`stroke="${PRINT_PALETTE["sch-select"]}"`);
    expect(sel).toContain("stroke-dasharray");
    const hov = svgOf(scene, {}, { ...emptyOverlay(), hover: { kind: "wire", id } });
    expect(hov).not.toContain(`stroke="${PRINT_PALETTE["sch-select"]}"`);
    expect(hov).toContain(`stroke="${mixColor(PRINT_PALETTE["sch-wire"], PRINT_PALETTE["sch-select"], 0.55)}"`);
    expect(hov).not.toContain("stroke-dasharray");
  });

  it("uses the pen thickness and doubles Wide shapes", () => {
    expect(penPixels(1, 1)).toBeCloseTo(1.15);
    expect(penPixels(1, 3)).toBeCloseTo(3.45);
    expect(isWide({ id: "x", type: "LINE", width: "Wide", pts: [0, 0, 1, 1] })).toBe(true);
    const sch = make({ shapes: [{ id: "l1", type: "LINE", width: "Wide", pts: [0, 0, 64, 0] }] });
    const svg = svgOf(buildScene(sch, lookup), { pen: 2 });
    expect(svg).toContain(`stroke-width="${(penPixels(1, 2) * 2).toFixed(1)}"`);
  });

  it("draws anchor marks as rings in the anchor colour", () => {
    const svg = svgOf(buildScene(make({ symbols: [sym("res", 0, 0, "R1")] }), lookup), { anchors: true, palette: { ...PRINT_PALETTE, "sch-anchor": "#000001" } });
    expect(svg).toContain(`fill="none" stroke="#000001"`);
  });

  it("only draws the page in page view", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 64, 0)] }), lookup);
    const sheet = { x0: 0, y0: 0, x1: 100, y1: 100 };
    const desk = `fill="${PRINT_PALETTE["sch-desk"]}"`;
    const pal = { ...PRINT_PALETTE, "sch-desk": "#123123" };
    expect(svgOf(scene, { sheet, palette: pal })).not.toContain(`fill="#123123"`);
    updateRenderSettings({ pageView: true });
    expect(svgOf(scene, { sheet, palette: pal })).toContain(`fill="#123123"`);
    expect(desk).toBeTruthy();
  });

  it("shows hidden attribute windows only on request, dimmed", () => {
    const sch = make({ symbols: [sym("blk", 0, 0, "U1")] });
    expect(buildScene(sch, lookup).symbols[0].texts.some((t) => t.text === "HIDDENMODEL")).toBe(false);
    updateRenderSettings({ showHiddenText: true });
    const t = buildScene(sch, lookup).symbols[0].texts.find((x) => x.text === "HIDDENMODEL");
    expect(t?.hidden).toBe(true);
    expect(svgOf(buildScene(sch, lookup))).toMatch(/fill-opacity="0.5"[^>]*>HIDDENMODEL</);
  });

  it("registers the view toggles and image commands", () => {
    const cmds = renderCommands(() => null);
    const ids = cmds.map((c) => c.id);
    expect(ids).toEqual(expect.arrayContaining(["sch.showHiddenText", "sch.pageView", "sch.copyImage", "sch.exportPng", "sch.exportSvg"]));
    const hidden = cmds.find((c) => c.id === "sch.showHiddenText")!;
    expect(hidden.checked!()).toBe(false);
    void hidden.run();
    expect(renderSettings.get().showHiddenText).toBe(true);
    expect(cmds.find((c) => c.id === "sch.exportPng")!.enabled!()).toBe(false);
  });
});

// ---------------------------------------------------------------- view fit (P0-07)

describe("zoom to fit (P0-07)", () => {
  it("caps automatic fits at 1.25 px per unit, centred", () => {
    const v = fitScale({ x0: 0, y0: 0, x1: 100, y1: 50 }, 1000, 800)!;
    expect(v.scale).toBe(FIT_AUTO_CAP);
    expect(v.ox + 50 * v.scale).toBeCloseTo(500);
    expect(v.oy + 25 * v.scale).toBeCloseTo(400);
  });

  it("shrinks big drawings to fit with a margin, and may go further on request", () => {
    const v = fitScale({ x0: 0, y0: 0, x1: 4000, y1: 1000 }, 1000, 800, { margin: 0.05 })!;
    expect(v.scale).toBeCloseTo(0.9 * 1000 / 4000);
    expect(fitScale({ x0: 0, y0: 0, x1: 100, y1: 50 }, 1000, 800, { cap: 4 })!.scale).toBeGreaterThan(FIT_AUTO_CAP);
    expect(fitScale({ x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity }, 1000, 800)).toBeNull();
  });

  it("keeps a short tile's full height when the drawing sits clear of the zoom control (R1-06)", () => {
    // A wide, short tile: the fit is height-limited, so the drawing is centred well left of the control.
    const r = { x0: 0, y0: 0, x1: 400, y1: 300 };
    const free = fitScale(r, 1000, 250, { bottom: FIT_OVERLAY_BOTTOM, overlayW: 210, cap: 4 })!;
    const reserved = fitScale(r, 1000, 250, { bottom: FIT_OVERLAY_BOTTOM, cap: 4 })!;
    expect(free.scale).toBeGreaterThan(reserved.scale * 1.15);
    expect(free.ox + 400 * free.scale).toBeLessThan(1000 - 210);
    // A drawing that spans the width still keeps the band clear.
    const wide = fitScale({ x0: 0, y0: 0, x1: 4000, y1: 300 }, 1000, 250, { bottom: FIT_OVERLAY_BOTTOM, overlayW: 210, cap: 4 })!;
    expect(wide.oy + 300 * wide.scale).toBeLessThanOrEqual(250 - FIT_OVERLAY_BOTTOM + 1e-9);
  });

  it("puts default attribute text at a 10-16 px cap height at the auto-fit cap", () => {
    const capHeight = fontHeight(2) * 0.716 * FIT_AUTO_CAP;
    expect(capHeight).toBeGreaterThanOrEqual(10);
    expect(capHeight).toBeLessThanOrEqual(16);
  });
});

// ---------------------------------------------------------------- diagnostics badges (P1-03)

describe("diagnostic badges (P1-03, P2-05)", () => {
  const view = { scale: 1, ox: 0, oy: 0 };
  const prob = (p: Partial<Problem>): Problem => ({ key: "k", kind: "missing-model", severity: "warning", message: "", ids: [], at: { x: 0, y: 0 }, ...p });

  it("hides info badges by default and when zoomed out", () => {
    expect(badgeVisible(prob({ severity: "info" }), 1, { unconnPins: true, info: false })).toBe(false);
    expect(badgeVisible(prob({ severity: "info" }), 1, { unconnPins: true, info: true })).toBe(true);
    expect(badgeVisible(prob({ severity: "info" }), 0.3, { unconnPins: true, info: true })).toBe(false);
    expect(badgeVisible(prob({ severity: "warning" }), 0.3, { unconnPins: true, info: false })).toBe(true);
  });

  it("draws one unconnected-pin marker: the square when it's on, else the badge", () => {
    expect(badgeVisible(prob({ kind: "unconnected-pin" }), 1, { unconnPins: true, info: false })).toBe(false);
    expect(badgeVisible(prob({ kind: "unconnected-pin" }), 1, { unconnPins: false, info: false })).toBe(true);
  });

  it("places symbol badges outside the body and clear of every text box", () => {
    const scene = buildScene(make({ symbols: [sym("res", 0, 0, "R1")] }), lookup);
    const g = scene.symbols[0];
    const p = prob({ ids: [g.inst.id], at: { x: g.body.x1, y: g.body.y0 } });
    const m = badgePos(p, view, scene);
    const r = { x0: m.x - BADGE_R, y0: m.y - BADGE_R, x1: m.x + BADGE_R, y1: m.y + BADGE_R };
    expect(rectIntersects(r, g.body)).toBe(false);
    for (const t of g.texts) expect(rectIntersects(r, t.box)).toBe(false);
    expect(2 * BADGE_R).toBeLessThanOrEqual(8);
  });
});

// ---------------------------------------------------------------- image export (P1-07)

describe("image export (P1-07)", () => {
  const sch = make({ symbols: [sym("blk", 0, 0, "U1"), sym("res", 200, 0, "R1")], wires: [wire(96, 32, 216, 16)], flags: [flag(216, 96, "0")] });

  it("lays out the full extent at the requested scale", () => {
    const scene = buildScene(sch, lookup);
    const b = scene.bounds;
    const l = imageLayout(scene, 2, 24);
    expect(l.w).toBe(Math.ceil((b.x1 - b.x0) * 2 + 48));
    expect(l.h).toBe(Math.ceil((b.y1 - b.y0) * 2 + 48));
    expect(l.ox + b.x0 * 2).toBeCloseTo(24);
  });

  it("writes a standalone SVG of the whole drawing", () => {
    const svg = renderSchematicSvg(buildScene(sch, lookup));
    expect(svg.startsWith("<?xml")).toBe(true);
    expect(svg).toContain('xmlns="http://www.w3.org/2000/svg"');
    expect(svg).toContain(">U1</text>");
    expect(svg).toContain(">SHDN</text>");
    expect(svg).toContain('font-weight="bold"');
    expect(svg.trim().endsWith("</svg>")).toBe(true);
  });
});

// ---------------------------------------------------------------- colours pane

describe("Colors pane", () => {
  it("maps clicks on the sample to colour roles", () => {
    const scene = buildScene(
      make({ symbols: [sym("blk", 0, 0, "U1")], wires: [wire(-64, 32, 0, 32)], flags: [flag(-64, 32, "0")], texts: [{ id: "t", x: 0, y: 200, just: "Left", size: 2, kind: "directive", text: ".op" }] }),
      lookup,
    );
    expect(sampleRoleAt(scene, { x: -32, y: 32 }, 3)).toBe("sch-wire");
    expect(sampleRoleAt(scene, { x: 48, y: 60 }, 3)).toBe("sch-fill");
    expect(sampleRoleAt(scene, { x: 96, y: 60 }, 3)).toBe("sch-symbol");
    expect(sampleRoleAt(scene, { x: -64, y: 40 }, 3)).toBe("sch-ground");
    expect(sampleRoleAt(scene, { x: 5, y: 206 }, 3)).toBe("sch-directive");
    expect(sampleRoleAt(scene, { x: 500, y: 500 }, 3)).toBe("sch-bg");
  });

  it("imports only known roles with valid colours", () => {
    const f = parseColorsFile(JSON.stringify({ kind: "turbospice-colors", version: 1, palette: "classic", colors: { "sch-wire": "#0000ff", bogus: "#fff", "sch-bg": "not a colour" } }));
    expect(f.palette).toBe("classic");
    expect(f.colors).toEqual({ "sch-wire": "#0000ff" });
    expect(() => parseColorsFile("{}")).toThrow();
  });
});

// ---------------------------------------------------------------- review fixes

describe("ground and COM orientation (P0-09)", () => {
  const groundOf = (parts: Partial<Schematic>) => buildScene(make(parts), lookup).flags.find((f) => f.style === "ground" || f.style === "com")!;

  it("points away from a single horizontal wire (LTspice draws <| and |>)", () => {
    const left = groundOf({ wires: [wire(0, 0, 64, 0)], flags: [flag(0, 0, "0")] });
    expect(left.dir).toEqual({ x: -1, y: 0 });
    expect(left.box).toEqual({ x0: -GND_DEPTH, y0: -GND_HALF_W, x1: 0, y1: GND_HALF_W });
    const svg = svgOf(buildScene(make({ wires: [wire(0, 0, 64, 0)], flags: [flag(0, 0, "0")] }), lookup));
    // Base edge vertical on the wire end, apex to the left.
    expect(svg).toContain(`M200 184L200 216L184 200Z`);
    const right = groundOf({ wires: [wire(-64, 0, 0, 0)], flags: [flag(0, 0, "0")] });
    expect(right.dir).toEqual({ x: 1, y: 0 });
  });

  it("points down from a wire above, up from a wire below, and down otherwise", () => {
    expect(groundOf({ wires: [wire(0, -64, 0, 0)], flags: [flag(0, 0, "0")] }).dir).toEqual({ x: 0, y: 1 });
    expect(groundOf({ wires: [wire(0, 0, 0, 64)], flags: [flag(0, 0, "0")] }).dir).toEqual({ x: 0, y: -1 });
    expect(groundOf({ flags: [flag(0, 0, "0")] }).dir).toEqual({ x: 0, y: 1 });
    expect(groundOf({ wires: [wire(0, 0, 64, 0), wire(0, -64, 0, 0)], flags: [flag(0, 0, "0")] }).dir).toEqual({ x: 0, y: 1 });
    expect(groundOf({ wires: [wire(-64, 0, 0, 0), wire(0, 0, 64, 0)], flags: [flag(0, 0, "0")] }).dir).toEqual({ x: 0, y: 1 });
  });

  it("points away from a part pin it sits on", () => {
    // Resistor R0: pins at (16,16) and (16,96); ground on the top pin faces up, away from the body.
    const g = groundOf({ symbols: [sym("res", 0, 0, "R1")], flags: [flag(16, 16, "0")] });
    expect(g.dir).toEqual({ x: 0, y: -1 });
    expect(g.box.y1).toBe(16);
  });

  it("turns COM the same way and hit-tests the rotated symbol, not the old down box", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 64, 0)], flags: [flag(0, 0, "COM")] }), lookup);
    const c = scene.flags[0];
    expect(c.style).toBe("com");
    expect(c.dir).toEqual({ x: -1, y: 0 });
    expect(c.box.x0).toBe(-COM_LEAD);
    const id = scene.sch.flags[0].id;
    expect(hitTest(scene, { x: -COM_LEAD + 2, y: 0 }, 2)).toEqual({ kind: "flag", id, part: "body" });
    expect(hitTest(scene, { x: 0, y: COM_LEAD - 2 }, 2)?.kind ?? null).not.toBe("flag");
  });
});

describe("net labels at corners (P2-01)", () => {
  it("go on a side with no wire, so no wire runs through the text", () => {
    // LTspice's LP: wires up, down and left -> the label sits to the right.
    const s = buildScene(make({ wires: [wire(0, -96, 0, 0), wire(0, 0, 0, 96), wire(-96, 0, 0, 0)], flags: [flag(0, 0, "LP")] }), lookup);
    const f = s.flags[0];
    expect(f.dir).toEqual({ x: 1, y: 0 });
    expect(f.text!.box.x0).toBeGreaterThan(0);
  });

  it("still sit above a corner whose top side is free", () => {
    const s = buildScene(make({ wires: [wire(-96, 0, 0, 0), wire(0, 0, 0, 96)], flags: [flag(0, 0, "HP")] }), lookup);
    expect(s.flags[0].dir).toEqual({ x: 0, y: -1 });
    expect(s.flags[0].text!.box.y1).toBeLessThan(0);
  });
});

describe("text vertical placement", () => {
  it("leaves the same clearance above Top-justified and below Bottom-justified capitals", () => {
    const em = fontHeight(2);
    const base = baselineOffset(em);
    const capTopGap = base - capHeight() * em;
    const baselineGap = em - base;
    expect(capTopGap).toBeGreaterThan(0);
    expect(capTopGap).toBeCloseTo(baselineGap);
  });

  it("draws text on an alphabetic baseline inside its hit box", () => {
    const svg = svgOf(buildScene(make({ texts: [{ id: "t", x: 0, y: 0, just: "Left", size: 2, kind: "comment", text: "HELLO" }] }), lookup));
    expect(svg).toContain(`dominant-baseline="alphabetic"`);
  });
});

describe("zoom to fit framing", () => {
  it("keeps fitted content clear of the floating zoom control", () => {
    const r = { x0: 0, y0: 0, x1: 4000, y1: 3000 };
    const v = fitScale(r, 1000, 800, { margin: 0.06, bottom: FIT_OVERLAY_BOTTOM })!;
    const bottom = v.oy + r.y1 * v.scale;
    expect(bottom).toBeLessThanOrEqual(800 - FIT_OVERLAY_BOTTOM);
    expect(v.oy).toBeGreaterThanOrEqual(0);
  });

  it("gives the same view when repeated (idempotent)", () => {
    const r = { x0: 0, y0: 0, x1: 100, y1: 50 };
    const a = fitScale(r, 1000, 800, { bottom: FIT_OVERLAY_BOTTOM })!;
    const b = fitScale(r, 1000, 800, { bottom: FIT_OVERLAY_BOTTOM })!;
    expect(b).toEqual(a);
  });
});

describe("Colors pane coverage", () => {
  it("lists every --sch-* role the theme defines", () => {
    const listed = new Set(COLOR_ROLES.map((r) => r.name));
    const defined = new Set([...Object.keys(themeBlock("light")), ...Object.keys(themeBlock("dark"))].filter((k) => k.startsWith("sch-")));
    expect([...defined].filter((k) => !listed.has(k))).toEqual([]);
  });

  it("keeps a translucent role's opacity when a solid colour is picked", () => {
    // No DOM here: cssVar falls back, so only the pass-through path is exercised.
    expect(withRoleAlpha("sch-wire", "#123456")).toBe("#123456");
  });
});

describe("render commands are reachable", () => {
  const ids = renderCommands(() => null).map((c) => c.id);
  const menuIds = (items: MenuItemSpec[]): string[] => items.flatMap((i) => ("command" in i ? [i.command] : "items" in i ? menuIds(i.items) : []));

  it("from the ribbon", () => {
    const ribbon = new Set(allRibbonCommands());
    expect(ids.filter((id) => !ribbon.has(id))).toEqual([]);
  });

  it("from the schematic menus", () => {
    const menu = new Set(menuFor("schematic").flatMap((m) => menuIds(m.items)));
    expect(ids.filter((id) => !menu.has(id))).toEqual([]);
  });

  it("builds the Copy Image clipboard payload without awaiting (WebKit user gesture)", () => {
    const scene = buildScene(make({ wires: [wire(0, 0, 64, 0)] }), lookup);
    const pngOnly = clipboardImageItems(scene, (t) => t === "image/png");
    expect(Object.keys(pngOnly)).toEqual(["image/png"]);
    expect(pngOnly["image/png"]).toBeInstanceOf(Promise);
    pngOnly["image/png"].catch(() => undefined);
    const both = clipboardImageItems(scene, () => true);
    expect(Object.keys(both).sort()).toEqual(["image/png", "image/svg+xml"]);
    both["image/png"].catch(() => undefined);
  });
});
