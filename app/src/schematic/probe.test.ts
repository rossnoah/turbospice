import { describe, expect, it } from "vitest";
import { netMapFrom } from "../bridge/engine";
import { emptySchematic, type Schematic } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { currentExpr, currentInto, powerExpr, probeExpr, probeTargetAt, voltageExpr, wireCurrent } from "./probe";
import { buildScene } from "./scene";

// V1 (pins (0,16)+ / (0,96)-) and R1 (pins (16,16)/(16,96)) in a loop:
// in --wire--> R1.A, R1.B --wire--> ground.
function circuit(): Schematic {
  const s = emptySchematic();
  s.wires = [
    { id: "w1", x1: 0, y1: 16, x2: 112, y2: 16 },
    { id: "w2", x1: 112, y1: 96, x2: 0, y2: 96 },
  ];
  s.flags = [
    { id: "f1", x: 0, y: 96, name: "0" },
    { id: "f2", x: 0, y: 16, name: "in" },
  ];
  s.symbols = [
    { id: "v", name: "voltage", x: 0, y: 0, orient: "R0", windows: [], attrs: [["InstName", "V1"]] },
    { id: "r", name: "res", x: 96, y: 0, orient: "R0", windows: [], attrs: [["InstName", "R1"]] },
  ];
  return s;
}

// What the engine returns for `circuit()` (items: w1 w2 f1 f2 v r).
const nets = netMapFrom(
  {
    nets: [
      { name: "in", kind: "label", wires: [0], flags: [3], pins: [
        [4, 0],
        [5, 0],
      ] },
      { name: "0", kind: "ground", wires: [1], flags: [2], pins: [
        [4, 1],
        [5, 1],
      ] },
    ],
    elements: [
      [4, "V1"],
      [5, "R1"],
    ],
    pin_names: [
      [4, ["+", "-"]],
      [5, ["A", "B"]],
    ],
  },
  ["w1", "w2", "f1", "f2", "v", "r"],
);

describe("schematic probing", () => {
  const scene = buildScene(circuit(), (n) => builtinSymbol(n));

  it("maps engine connectivity to ids", () => {
    expect(nets.itemNet.get("w1")).toBe("in");
    expect(nets.pinNets.get("r")).toEqual(["in", "0"]);
    expect(nets.elements.get("r")).toBe("R1");
    expect(nets.netItems.get("0")).toEqual(["w2", "f1"]);
  });

  it("wire -> V(net), part -> I(part), Alt+part -> power", () => {
    const wire = probeTargetAt(scene, nets, { x: 60, y: 17 }, 4)!;
    expect(wire).toMatchObject({ kind: "net", net: "in", wireId: "w1" });
    expect(probeExpr(wire, false, nets, scene)).toBe("V(in)");
    const body = probeTargetAt(scene, nets, { x: 112, y: 56 }, 4)!;
    expect(body).toMatchObject({ kind: "part", symbolId: "r", element: "R1" });
    expect(probeExpr(body, false, nets, scene)).toBe("I(R1)");
    expect(probeExpr(body, true, nets, scene)).toBe("V(in)*I(R1)");
    // Ground has nothing to plot.
    expect(probeExpr(probeTargetAt(scene, nets, { x: 60, y: 96 }, 4)!, false, nets, scene)).toBeNull();
  });

  it("builds differential and terminal expressions", () => {
    expect(voltageExpr("a", "b")).toBe("V(a,b)");
    expect(voltageExpr("a", "0")).toBe("V(a)");
    expect(voltageExpr("0", "b")).toBe("-V(b)");
    expect(voltageExpr("a", "a")).toBeNull();
    expect(currentExpr("Q1", "Q1", ["C", "B", "E"], 1)).toBe("Ib(Q1)");
    expect(currentExpr("M1", "M1", ["D", "G", "S"], 0)).toBe("Id(M1)");
    expect(currentExpr("X§U1", "U1", ["IN+", "IN-", "OUT"], 2)).toBe("Ix(U1:OUT)");
    expect(currentExpr("R§load", "load", ["A", "B"], 0)).toBe("I(load)");
    // LTspice's .raw drops the netlister's § marker (oracle: R§Load → I(Load)).
    expect(currentExpr("Q§amp", "amp", ["C", "B", "E"], 0)).toBe("Ic(amp)");
    expect(currentInto("R§load", "load", ["A", "B"], 1, 2)).toBe("-I(load)");
    expect(powerExpr("Q1", "Q1", ["C", "B", "E"], ["c", "b", "0"])).toBe("V(c)*Ic(Q1)+V(b)*Ib(Q1)");
    expect(powerExpr("R2", "R2", ["A", "B"], ["0", "x"])).toBe("(-V(x))*I(R2)");
  });

  it("probes against a reference net", () => {
    const wire = probeTargetAt(scene, nets, { x: 60, y: 17 }, 4)!;
    expect(probeExpr(wire, false, nets, scene, "ref")).toBe("V(in,ref)");
  });
});

describe("wire current (Alt+click on a wire)", () => {
  it("terminal currents flowing out of the net", () => {
    expect(currentInto("R1", "R1", ["A", "B"], 0, 2)).toBe("I(R1)");
    expect(currentInto("R1", "R1", ["A", "B"], 1, 2)).toBe("-I(R1)");
    expect(currentInto("Q1", "Q1", ["C", "B", "E"], 0, 3)).toBe("Ic(Q1)");
    expect(currentInto("X§U1", "U1", ["IN+", "IN-", "OUT"], 2, 3)).toBe("Ix(U1:OUT)");
    expect(currentInto("E1", "E1", ["a", "b", "c", "d"], 0, 4)).toBeNull();
  });

  it("sums the part currents beyond the wire, arrow left to right", () => {
    const scene = buildScene(circuit(), (n) => builtinSymbol(n));
    const top = wireCurrent(scene.sch, scene, nets, "w1")!;
    expect(top).toEqual({ expr: "I(R1)", from: { x: 0, y: 16 }, to: { x: 112, y: 16 } });
    // The return wire: current flows from R1 back to V1, against the arrow.
    expect(wireCurrent(scene.sch, scene, nets, "w2")!.expr).toBe("-I(R1)");
    // Through the probe API: Alt on a wire.
    const t = probeTargetAt(scene, nets, { x: 60, y: 17 }, 4)!;
    expect(probeExpr(t, true, nets, scene)).toBe("I(R1)");
  });

  it("takes the wire piece nearest the click when another part joins mid-wire", () => {
    const s = circuit();
    s.symbols.push({ id: "r2", name: "res", x: 32, y: 0, orient: "R0", windows: [], attrs: [["InstName", "R2"]] });
    const scene = buildScene(s, (n) => builtinSymbol(n));
    const nets2 = netMapFrom(
      {
        nets: [
          { name: "in", kind: "label", wires: [0], flags: [3], pins: [[4, 0], [5, 0], [6, 0]] },
          { name: "0", kind: "ground", wires: [1], flags: [2], pins: [[4, 1], [5, 1], [6, 1]] },
        ],
        elements: [
          [4, "V1"],
          [5, "R1"],
          [6, "R2"],
        ],
        pin_names: [
          [4, ["+", "-"]],
          [5, ["A", "B"]],
          [6, ["A", "B"]],
        ],
      },
      ["w1", "w2", "f1", "f2", "v", "r", "r2"],
    );
    expect(wireCurrent(scene.sch, scene, nets2, "w1", { x: 80, y: 16 })!.expr).toBe("I(R1)");
    expect(wireCurrent(scene.sch, scene, nets2, "w1", { x: 20, y: 16 })!.expr).toBe("I(R1)+I(R2)");
  });

  it("gives up when the net loops around the wire", () => {
    const s = circuit();
    // A second path from V1+ to R1.A makes w1's current indeterminate from the drawing alone.
    s.wires.push({ id: "w3", x1: 0, y1: 16, x2: 0, y2: -32 }, { id: "w4", x1: 0, y1: -32, x2: 112, y2: -32 }, { id: "w5", x1: 112, y1: -32, x2: 112, y2: 16 });
    const scene = buildScene(s, (n) => builtinSymbol(n));
    expect(wireCurrent(scene.sch, scene, nets, "w1")).toBeNull();
  });
});
