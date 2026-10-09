import { describe, expect, it } from "vitest";
import { completionsAt, hoverDocAt, resolveCommand, scanSymbols, spiceCatalog } from "./spiceAssist";
import { DOT_COMMAND_DOCS, FUNCTION_DOCS, MODEL_TYPE_DOCS, OPTION_DOCS } from "./spiceDocText";

/** Completions with the cursor at `|` in `src`. */
function at(src: string, ctx: Parameters<typeof completionsAt>[2] = {}): string[] {
  const pos = src.indexOf("|");
  return completionsAt(src.replace("|", ""), pos, ctx);
}

function hover(src: string) {
  const pos = src.indexOf("|");
  return hoverDocAt(src.replace("|", ""), pos);
}

describe("spice catalog", () => {
  it("has the core dot commands", () => {
    const names = spiceCatalog.dotCommands.map((c) => c.name);
    for (const c of [".tran", ".ac", ".step", ".meas", ".options", ".param", ".dc", ".noise"]) expect(names).toContain(c);
  });

  it("has common options with defaults", () => {
    const opts = new Map(spiceCatalog.options.map((o) => [o.name, o]));
    for (const o of ["reltol", "abstol", "gmin", "plotwinsize", "vntol", "method"]) expect(opts.has(o)).toBe(true);
    expect(opts.get("reltol")?.default).toBe("0.001");
  });

  it("carries no description prose", () => {
    expect(JSON.stringify(spiceCatalog)).not.toMatch(/"description"|"notes"|"meaning"/);
  });

  it("has our own docs for every command, option and model type", () => {
    for (const c of spiceCatalog.dotCommands) expect(DOT_COMMAND_DOCS[c.name], c.name).toBeTruthy();
    for (const o of spiceCatalog.options) expect(OPTION_DOCS[o.name], o.name).toBeTruthy();
    for (const m of spiceCatalog.modelTypes) expect(MODEL_TYPE_DOCS[m.type], m.type).toBeTruthy();
    for (const f of ["sin", "exp", "if", "limit", "table", "sqrt", "abs", "min", "max"]) expect(FUNCTION_DOCS[f], f).toBeTruthy();
  });

  it("resolves aliases and abbreviations", () => {
    expect(resolveCommand(".opt")?.name).toBe(".options");
    expect(resolveCommand(".option")?.name).toBe(".options");
    expect(resolveCommand(".MEASURE")?.name).toBe(".meas");
    expect(resolveCommand(".inc")?.name).toBe(".include");
    expect(resolveCommand(".xyz")).toBeUndefined();
  });
});

describe("completionsAt", () => {
  it("offers dot commands at the start of a line", () => {
    expect(at(".tr|")).toEqual([".tran"]);
    expect(at(".|")).toEqual(expect.arrayContaining([".ac", ".tran", ".step", ".meas", ".measure"]));
    expect(at("R1 a b 1k\n.st|")).toContain(".step");
  });

  it("offers nothing in comments or plain positions", () => {
    expect(at("* .tr|")).toEqual([]);
    expect(at(".tran 1m ; st|")).toEqual([]);
    expect(at(".tran 1|")).toEqual([]);
  });

  it("offers option names after .options/.opt and skips ones already set", () => {
    expect(at(".options rel|")).toEqual(["reltol"]);
    expect(at(".opt plotw|")).toEqual(["plotwinsize"]);
    const l = at(".options reltol=1e-4 |", { explicit: true });
    expect(l).toContain("abstol");
    expect(l).not.toContain("reltol");
  });

  it("offers enum values after an option's =", () => {
    expect(at(".options method=|")).toEqual(expect.arrayContaining(["trap", "gear", "modtrap"]));
  });

  it("offers per-command keywords", () => {
    expect(at(".ac |", { explicit: true })).toEqual(expect.arrayContaining(["oct", "dec", "lin", "list"]));
    expect(at(".tran 1m st|")).toEqual(expect.arrayContaining(["startup", "steady"]));
    expect(at(".tran 1m |", { explicit: true })).toEqual(expect.arrayContaining(["uic", "nodiscard"]));
    expect(at(".step |", { explicit: true })).toEqual(expect.arrayContaining(["param", "oct", "dec", "lin", "list"]));
    const meas = at(".meas |", { explicit: true });
    for (const k of ["tran", "ac", "dc", "find", "when", "trig", "targ", "avg", "rms", "max", "min", "pp", "integ", "deriv", "param"]) {
      expect(meas).toContain(k);
    }
  });

  it("offers .param names defined in the document and from options", () => {
    const doc = ".param Rload=1k Cout={10u}\n.param gain=2\n.step param |";
    const l = at(doc, { explicit: true, params: () => ["Vext"] });
    expect(l).toEqual(expect.arrayContaining(["Rload", "Cout", "gain", "Vext"]));
  });

  it("offers functions and params inside braces and after =", () => {
    const doc = ".param Rload=1k\nR1 a b {Rl|}";
    expect(at(doc)).toEqual(["Rload"]);
    expect(at(".param x={sq|}")).toContain("sqrt");
    expect(at(".param x=li|")).toContain("limit");
    // no unprompted popup right after "=" or "{"
    expect(at(".options reltol=|")).toEqual([]);
    expect(at(".param x={|")).toEqual([]);
    expect(at(".param x={|", { explicit: true })).toContain("sqrt");
  });

  it("offers nets inside V( and I(", () => {
    const nets = () => ["out", "in", "R1"];
    expect(at(".meas tran x find V(|", { nets })).toEqual(nets());
    expect(at(".meas tran x find V(o|", { nets })).toEqual(["out"]);
    expect(at(".save V(in,|", { nets })).toEqual(nets());
    expect(at(".meas tran y find I(R|", { nets })).toEqual(["R1"]);
  });

  it("offers models at model positions", () => {
    const models = () => ["1N4148", "2N3904"];
    expect(at("D1 a k 1N|", { models })).toEqual(["1N4148"]);
    expect(at("Q1 c b e |", { explicit: true, models })).toEqual(expect.arrayContaining(["2N3904"]));
    expect(at(".model Dfast ako: 1|", { models })).toEqual(["1N4148"]);
    expect(at(".model Q2 NP|")).toEqual(expect.arrayContaining(["NPN"]));
    expect(at(".step NPN 2N|", { models })).toEqual(["2N3904"]);
  });

  it("handles + continuation lines", () => {
    expect(at(".options reltol=1e-3\n+ abs|")).toEqual(["abstol"]);
  });
});

describe("hoverDocAt", () => {
  it("explains LTspice's section-sign instance names (G-03)", () => {
    const d = hover("X§X|1 N001 0 out opamp");
    expect(d?.title).toBe("X§X1");
    expect(d?.text).toMatch(/V\(x1:node\)/);
    expect(hover("R§LO|AD a b 1k")?.text).toMatch(/I\(LOAD\)/);
    expect(hover("R1| a b 1k")).toBeNull();
  });
  it("documents dot commands, including aliases", () => {
    const d = hover(".tr|an 1m");
    expect(d?.title).toBe(".tran");
    expect(d?.syntax?.[0]).toMatch(/^\.tran /);
    expect(d?.text).toBe(DOT_COMMAND_DOCS[".tran"]);
    expect(hover(".meas|ure tran x avg V(out)")?.title).toMatch(/^\.meas/);
  });

  it("documents option names in name=value", () => {
    const d = hover(".options rel|tol=1e-4");
    expect(d?.title).toBe("reltol (option)");
    expect(d?.syntax?.[0]).toContain("default 0.001");
    expect(d?.text).toBe(OPTION_DOCS.reltol);
  });

  it("documents functions and keywords", () => {
    expect(hover(".param x={li|mit(a,0,1)}")?.title).toBe("limit()");
    expect(hover(".ac de|c 10 1 1meg")?.title).toBe(".ac dec");
    expect(hover(".tran 1m startu|p")?.text).toMatch(/ramp/i);
    // MAX as a .meas keyword, not the max() function
    expect(hover(".meas tran pk ma|x V(out)")?.title).toBe(".meas max");
  });

  it("documents source waveforms and model types", () => {
    expect(hover("V1 in 0 PUL|SE(0 1 0 1n 1n 5u 10u)")?.title).toBe("PULSE");
    expect(hover(".model Q1 PN|P(BF=100)")?.title).toMatch(/NPN \/ PNP/);
  });

  it("returns null elsewhere", () => {
    expect(hover("R1 a| b 1k")).toBeNull();
    expect(hover("* .tr|an")).toBeNull();
    expect(hover(".tran 1|m")).toBeNull();
  });
});

describe("scanSymbols", () => {
  it("finds params, subckt params and funcs", () => {
    const s = scanSymbols(".param a=1 b={a*2} ; c=3\n.subckt amp in out params: gain=10\n.func f(x) {x*x}\n+ d=4");
    expect(s.params).toEqual(expect.arrayContaining(["a", "b", "gain"]));
    expect(s.params).not.toContain("c");
    expect(s.funcs).toEqual(["f"]);
  });
});

describe(".digital blocks", () => {
  const block = (line: string) => `* t\n.digital\n${line}\n.enddigital\n.tran 1u\n`;
  it("completes primitives, parameters and the block's commands", () => {
    expect(at(block("u1 cou|"))).toEqual(["counter"]);
    expect(at(block("u1 d2|"))).toEqual(["d2a"]);
    expect(at(block("u1 counter q[3:0] clk mod|"))).toContain("modulus");
    expect(at(block("u1 d2a out a tr|"))).toEqual(["trise"]);
    expect(at(block(".end|"))).toEqual([".enddigital"]);
    expect(at(block(".model cmos lo|"))).toEqual(["logic"]);
    // outside the block, element lines complete as usual (no primitives)
    expect(at("* t\n.digital\n.enddigital\nu1 cou|\n")).not.toContain("counter");
    expect(at("* t\n.dig|\n")).toContain(".digital");
  });
  it("documents primitives, parameters and .digital itself", () => {
    expect(hover(block("u1 coun|ter q[3:0] clk"))?.title).toBe("counter (logic primitive)");
    expect(hover(block("u1 d2a out a tri|se=1n"))?.title).toBe("trise (logic parameter)");
    expect(hover("* t\n.digi|tal\n.enddigital\n")?.text).toMatch(/event-driven/);
  });
});
