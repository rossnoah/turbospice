import { describe, expect, it } from "vitest";
import { netMapFrom } from "../bridge/engine";
import { emptySchematic, type Schematic } from "../model/schematic";
import { builtinSymbol } from "./builtinSymbols";
import { currentExpr, powerExpr, probeExpr, probeTargetAt, voltageExpr } from "./probe";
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
    expect(wire).toEqual({ kind: "net", net: "in" });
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
    expect(currentExpr("R§load", "load", ["A", "B"], 0)).toBe("I(R§load)");
    expect(powerExpr("Q1", "Q1", ["C", "B", "E"], ["c", "b", "0"])).toBe("V(c)*Ic(Q1)+V(b)*Ib(Q1)");
    expect(powerExpr("R2", "R2", ["A", "B"], ["0", "x"])).toBe("(-V(x))*I(R2)");
  });
});
