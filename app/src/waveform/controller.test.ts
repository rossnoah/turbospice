import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { parseRaw } from "../temp/raw";
import { WaveformController } from "./controller";
import { updateWavePrefs } from "./prefs";
import { activePane } from "./state";

const fixtures = join(__dirname, "../../fixtures");
function readLog(name: string): string {
  const b = readFileSync(join(fixtures, name));
  return b[1] === 0 ? b.toString("utf16le") : b.toString("utf8");
}
const load = (name: string, log?: string) => parseRaw(new Uint8Array(readFileSync(join(fixtures, name))), log ? readLog(log) : undefined);
/** A results tab with V(out) probed (results open empty, as in LTspice). */
function probed(name: string, path: string | null = null, log?: string): WaveformController {
  const d = WaveformController.fromDataset(load(name, log), path);
  d.addTraces(["V(out)"]);
  return d;
}

describe("WaveformController", () => {
  it("opens empty like LTspice and titles by file name (R1-03)", () => {
    const d = WaveformController.fromDataset(load("rc_tran.raw"), "/x/rc_tran.raw");
    expect(d.title()).toBe("rc_tran.raw");
    expect(d.hasTraces()).toBe(false);
    expect(d.canUndo()).toBe(false);
  });

  it("optionally plots the labelled nets, never N001-style ones", () => {
    updateWavePrefs({ autoPlot: "labelled" });
    try {
      const d = WaveformController.fromDataset(load("rc_tran.raw"), null);
      const names = d.state.panes[0].traces.map((t) => t.name);
      expect(names).toContain("V(out)");
      expect(names.some((n) => /^V\(n\d+\)$/i.test(n))).toBe(false);
      expect(d.canUndo()).toBe(false);
    } finally {
      updateWavePrefs({ autoPlot: "none" });
    }
  });

  it("setDataset keeps panes and traces whose names still exist", () => {
    const d = probed("rc_tran.raw");
    d.addTraces(["V(in)", "I(R1)", "V(nope)"]);
    d.addPane("below");
    d.addTraces(["I(D1)"]);
    d.zoomX(d.state.panes[0].id, 0.5, 1e-3);
    expect(d.state.x).not.toBeNull();
    const before = d.state.panes.map((p) => p.traces.map((t) => t.name));
    expect(before).toEqual([["V(out)", "V(in)", "I(R1)"], ["I(D1)"]]);
    // Simulate a re-run where I(D1) disappeared.
    const ds2 = load("rc_tran.raw");
    ds2.variables = ds2.variables.map((v) => (v.name === "I(D1)" ? { ...v, name: "I(D9)" } : v));
    d.setDataset(ds2);
    expect(d.state.panes.map((p) => p.traces.map((t) => t.name))).toEqual([["V(out)", "V(in)", "I(R1)"], []]);
    expect(d.state.x).toBeNull(); // zoom reset to fit the new data
  });

  it("undo/redo of view changes; selection is not an undo step", () => {
    const d = probed("rc_tran.raw");
    d.addTraces(["V(in)"]);
    d.toggleGrid();
    const ids = d.state.panes[0].traces.map((t) => t.id);
    d.setActiveTrace(ids[0]);
    d.undo();
    expect(d.state.grid).toBe(true);
    d.undo();
    expect(d.state.panes[0].traces.length).toBe(1);
    d.redo();
    expect(d.state.panes[0].traces.length).toBe(2);
  });

  it("wheel zooms coalesce and zoom back restores", () => {
    const d = WaveformController.fromDataset(load("rc_tran.raw"), null);
    const id = d.state.panes[0].id;
    d.zoomX(id, 0.5, 2.5e-3);
    d.zoomX(id, 0.5, 2.5e-3);
    expect(d.state.x!.max - d.state.x!.min).toBeCloseTo(1.25e-3, 9);
    d.undo();
    expect(d.state.x).toBeNull();
    d.zoomBox(id, { min: 1e-3, max: 2e-3 }, { min: 0, max: 1 }, null);
    d.zoomBack();
    expect(d.state.x).toBeNull();
    expect(d.state.panes[0].y).toBeNull();
  });

  it("places two cursors and reads values", () => {
    const d = probed("rc_tran.raw");
    d.placeCursor();
    d.placeCursor();
    const a = d.cursorReading(0)!;
    const b = d.cursorReading(1)!;
    expect(a.traceName).toBe("V(out)");
    expect(a.x).toBeLessThan(b.x);
    expect(a.xUnit).toBe("s");
    expect(Number.isFinite(a.values[0].value)).toBe(true);
    d.clearCursors();
    expect(d.hasCursors()).toBe(false);
  });

  it("Bode readout for AC data", () => {
    const d = probed("rc_ac.raw");
    const m = d.paneModel(activePane(d.state));
    expect(m.xLog).toBe(true);
    expect(m.axes[0]!.unit).toBe("dB");
    expect(m.axes[1]!.unit).toBe("°");
    d.placeCursor();
    const r = d.cursorReading(0)!;
    expect(r.values.map((v) => v.label)).toEqual(["Mag", "Phase", "Group delay"]);
    // a one-pole RC: group delay is positive and finite
    expect(r.values[2].value).toBeGreaterThan(0);
    expect(r.xUnit).toBe("Hz");
  });

  it("stepped data: select steps and cursor run switching", () => {
    const d = probed("rc_step.raw", null, "rc_step.log");
    expect(d.isStepped()).toBe(true);
    expect(d.ds.runs.length).toBe(3);
    d.setSteps([0, 2]);
    expect(d.runs()).toEqual([0, 2]);
    d.placeCursor();
    expect(d.cursorReading(0)!.runLabel).toMatch(/r=1k/i);
    d.cursorRun(0, 1);
    expect(d.state.cursors[0]!.run).toBe(2);
    d.setSteps([0, 1, 2]);
    expect(d.state.steps).toBeNull();
  });

  it("op datasets don't auto-plot", () => {
    const d = WaveformController.fromDataset(load("rc_tran.op.raw"), null);
    expect(d.isOp()).toBe(true);
    expect(d.hasTraces()).toBe(false);
  });
});
