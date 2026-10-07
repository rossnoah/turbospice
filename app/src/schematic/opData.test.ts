import { describe, expect, it } from "vitest";
import type { NetMap } from "../bridge/engine";
import { emptySchematic, type Schematic } from "../model/schematic";
import type { WaveDataset } from "../model/wave";
import { prefixNetMap } from "./controller";
import { dataflagText, opHoverText, opRows, opText, opValuesFrom } from "./opData";
import { buildScene } from "./scene";

const ds: WaveDataset = {
  title: "t",
  analysis: "op",
  complex: false,
  logX: false,
  variables: [
    { name: "V(out)", kind: "voltage" },
    { name: "V(in)", kind: "voltage" },
    { name: "I(R1)", kind: "device_current" },
  ],
  runs: [{ params: [], points: 1, re: [new Float64Array([2.5]), new Float64Array([5]), new Float64Array([0.0025])] }],
  meta: {},
};

const sch: Schematic = {
  ...emptySchematic(),
  wires: [{ id: "w1", x1: 0, y1: 0, x2: 64, y2: 0 }],
  dataflags: [{ id: "d1", x: 32, y: 0, expr: "" }],
};
const nets: NetMap = {
  itemNet: new Map([["w1", "out"]]),
  pinNets: new Map([["s1", ["in", "out"]]]),
  pinNames: new Map([["s1", ["A", "B"]]]),
  elements: new Map([["s1", "R1"]]),
  netItems: new Map([["out", ["w1"]]]),
};

describe("operating point on the schematic", () => {
  const op = opValuesFrom(ds)!;
  const scene = buildScene(sch, () => null);
  it("reads values case-insensitively", () => {
    expect(op.get("v(out)")).toBe(2.5);
  });
  it("labels a data flag with its net voltage", () => {
    expect(dataflagText(op, scene, nets, sch.dataflags[0])).toBe("2.5V");
    expect(dataflagText(op, scene, nets, { ...sch.dataflags[0], expr: "I(R1)" })).toBe("I(R1) = 2.5mA");
    expect(dataflagText(null, scene, nets, sch.dataflags[0])).toBe("◇");
  });
  it("describes hovered nets and parts", () => {
    expect(opHoverText(op, { kind: "net", net: "out" }, nets, scene)).toBe("V(out) = 2.5V");
    expect(opHoverText(op, { kind: "part", symbolId: "s1", element: "R1", pin: 0 }, nets, scene)).toBe("I(R1) = 2.5mA   V = 2.5V   P = 6.25mW");
  });
  it("lists rows and copies them as text", () => {
    const rows = opRows(ds);
    expect(rows[0].name).toMatch(/^V\(/);
    expect(opText(rows, true)).toContain("--- Operating Point ---");
    expect(opText(rows, true)).toContain("V(out):\t 2.5\t voltage");
    expect(opText(rows, false)).toMatch(/V\(out\)\s+2.5V/);
  });
  it("prefixes names inside a block instance", () => {
    const p = prefixNetMap(nets, "x1");
    expect(p.itemNet.get("w1")).toBe("x1:out");
    expect(p.elements.get("s1")).toBe("x1:R1");
  });
});
