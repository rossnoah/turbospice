import { describe, expect, it } from "vitest";
import {
  analysisKindOf,
  defaultAnalysis,
  defaultStep,
  formatAnalysis,
  formatStep,
  frequencyValues,
  parseAnalysis,
  parseSpiceNumber,
  parseStep,
  sweepValues,
  getOption,
  hasFlag,
  setFlag,
  setOption,
  type DcAnalysis,
  type FraAnalysis,
  type TranAnalysis,
} from "./analysis";

const ROUND_TRIP = [
  ".tran 1m",
  ".tran 5u",
  ".tran 0 10m 0 1u startup",
  ".tran 1u 10m",
  ".tran 1u 10m 2m",
  ".tran 0 1 0 10u uic",
  ".tran 10m steady nodiscard",
  ".tran 1m step",
  ".tran 1m convreport",
  ".tran 1m startup savestate=foo.state",
  ".tran 1m loadstate savestatetime=500u",
  ".tran {tstop}",
  ".TRAN 1m UIC",
  ".Tran 2m",
  ".ac dec 100 1 1meg",
  ".ac oct 10 10 100k",
  ".ac lin 1001 1k 2k",
  ".ac list 1k 2k",
  ".ac list 1k",
  ".AC DEC 10 1 1MEG",
  ".dc V1 0 5 0.1",
  ".dc V1 0 5 0.1 V2 0 1 0.5",
  ".dc Vds 3.5 0 -0.05 Vgs 0 3.5 0.5",
  ".dc V1 0 5 0.1 V2 0 1 0.5 I1 1m 2m 0.1m",
  ".dc lin V1 0 5 0.1",
  ".dc dec V1 1 100 10",
  ".dc oct I1 1u 1m 3",
  ".dc V1 list 1 2 3",
  ".dc V1 list 1 2 3 V2 0 1 0.5",
  ".dc V2 0 1 0.5 V1 list 1 2 3",
  ".DC LIN V1 0 5 0.1",
  ".noise V(out) V1 dec 100 1 1meg",
  ".noise V(out,ref) Vin oct 10 10 100k",
  ".noise V(out) V1 list 1k 10k",
  ".noise V(out, ref) V1 dec 10 1 1k",
  ".tf V(out) Vin",
  ".tf V(5,3) Vin",
  ".tf I(Vload) Vin",
  ".TF V(out) Vin",
  ".op",
  ".OP",
  ".tran 1m ; quick look",
  ".ac dec 100 1 1meg ;fast",
];

describe("parseAnalysis / formatAnalysis", () => {
  it.each(ROUND_TRIP)("round-trips %s", (line) => {
    const a = parseAnalysis(line);
    expect(a).not.toBeNull();
    expect(formatAnalysis(a!)).toBe(line);
  });

  it("parses .tran forms", () => {
    expect(parseAnalysis(".tran 1m")).toMatchObject({ kind: "tran", stop: "1m" });
    expect((parseAnalysis(".tran 1m") as TranAnalysis).tstep).toBeUndefined();
    expect(parseAnalysis(".tran 1u 10m")).toMatchObject({ kind: "tran", tstep: "1u", stop: "10m" });
    const t = parseAnalysis(".tran 0 10m 0 1u startup") as TranAnalysis;
    expect(t).toMatchObject({ tstep: "0", stop: "10m", start: "0", maxStep: "1u" });
    expect(t.flags.startup).toBe(true);
    expect(t.flags.uic).toBe(false);
    const u = parseAnalysis(".tran 1m startup savestate=x") as TranAnalysis;
    expect(u.extra).toEqual(["savestate=x"]);
  });

  it("formats edited .tran fields", () => {
    const t = parseAnalysis(".tran 1m") as TranAnalysis;
    expect(formatAnalysis({ ...t, maxStep: "1u" })).toBe(".tran 0 1m 0 1u");
    expect(formatAnalysis({ ...t, start: "200u" })).toBe(".tran 0 1m 200u");
    expect(formatAnalysis({ ...t, flags: { ...t.flags, uic: true, startup: true } })).toBe(".tran 1m startup uic");
    const v = parseAnalysis(".tran 0 1m 0 1u UIC startup") as TranAnalysis;
    expect(formatAnalysis({ ...v, start: "", maxStep: "", tstep: "" })).toBe(".tran 1m UIC startup");
    expect(formatAnalysis({ ...v, flags: { ...v.flags, uic: false, steady: true } })).toBe(".tran 0 1m 0 1u startup steady");
  });

  it("parses .ac/.dc/.noise/.tf", () => {
    expect(parseAnalysis(".ac dec 100 1 1meg")).toMatchObject({ kind: "ac", sweep: "dec", points: "100", fstart: "1", fstop: "1meg" });
    expect(parseAnalysis(".ac list 1k 2k")).toMatchObject({ kind: "ac", sweep: "list", list: ["1k", "2k"] });
    const d = parseAnalysis(".dc V1 0 5 0.1 V2 0 1 0.5") as DcAnalysis;
    expect(d.sweeps).toHaveLength(2);
    expect(d.sweeps[1]).toMatchObject({ source: "V2", sweep: "lin", start: "0", stop: "1", incr: "0.5" });
    expect(parseAnalysis(".dc dec V1 1 100 10")).toMatchObject({ sweeps: [{ source: "V1", sweep: "dec", incr: "10" }] });
    expect(parseAnalysis(".noise V(out,ref) V1 dec 100 1 1meg")).toMatchObject({ kind: "noise", output: "V(out,ref)", input: "V1" });
    expect(parseAnalysis(".tf I(Vload) Vin")).toMatchObject({ kind: "tf", output: "I(Vload)", source: "Vin" });
    expect(parseAnalysis(".op")).toMatchObject({ kind: "op" });
  });

  it("normalises whitespace", () => {
    expect(formatAnalysis(parseAnalysis("  .tran   0  1m\t0 1u  ")!)).toBe(".tran 0 1m 0 1u");
  });

  it.each([
    "",
    ".tran",
    ".ac dec 100 1",
    ".ac file=freqs.txt",
    ".ac foo 1 2 3",
    ".dc",
    ".dc V1 0 5",
    ".dc V1 file=x.txt",
    ".dc V1 0 1 1 V2 0 1 1 V3 0 1 1 V4 0 1 1",
    ".dc lin V1 list 1 2",
    ".noise out V1 dec 10 1 1k",
    ".noise V(out) V1 dec 10 1",
    ".tf V(out)",
    ".tf out Vin",
    ".op foo",
    ".step param R 1 2 1",
    "R1 a b 1k",
    ".fra foo=1",
    ".fra 1m",
  ])("rejects %j", (line) => {
    expect(parseAnalysis(line)).toBeNull();
  });

  it("parses .fra keyword arguments verbatim", () => {
    for (const l of [".fra", ".fra Tstop=10m", ".FRA Tstart=1m dTmax=10n uic savestate=a.state savestatetime=2m", ".fra loadstate startup"]) {
      expect(formatAnalysis(parseAnalysis(l)!)).toBe(l);
    }
    const a = parseAnalysis(".fra Tstop=10m uic") as FraAnalysis;
    expect(getOption(a.tokens, "tstop")).toBe("10m");
    expect(getOption(a.tokens, "tstart")).toBeUndefined();
    expect(hasFlag(a.tokens, "UIC")).toBe(true);
    let t = setOption(a.tokens, "tstop", "20m");
    t = setOption(t, "dTmax", "1u");
    t = setFlag(t, "uic", false);
    t = setOption(t, "savestate", "");
    expect(formatAnalysis({ ...a, tokens: t })).toBe(".fra Tstop=20m dTmax=1u savestate");
    expect(formatAnalysis({ ...a, tokens: setOption(t, "tstop", undefined) })).toBe(".fra dTmax=1u savestate");
    expect(formatAnalysis(defaultAnalysis("fra"))).toBe(".fra");
  });

  it("knows the kind of unparseable lines", () => {
    expect(analysisKindOf(".TRAN foo bar baz qux quux")).toBe("tran");
    expect(analysisKindOf(".ac file=x")).toBe("ac");
    expect(analysisKindOf(".step x")).toBeNull();
  });

  it("formats defaults", () => {
    expect(formatAnalysis(defaultAnalysis("tran"))).toBe(".tran 1m");
    expect(formatAnalysis(defaultAnalysis("ac"))).toBe(".ac dec 10000 1 1meg");
    expect(formatAnalysis(defaultAnalysis("dc", { sources: ["Vin"] }))).toBe(".dc Vin 0 5 0.001");
    expect(formatAnalysis(defaultAnalysis("noise", { sources: ["Vin"], nets: ["0", "out"] }))).toBe(".noise V(out) Vin dec 10000 1 1meg");
    expect(formatAnalysis(defaultAnalysis("tf"))).toBe(".tf V(out) V1");
    expect(formatAnalysis(defaultAnalysis("op"))).toBe(".op");
  });

  it("re-emits parse output after editing a dc sweep type", () => {
    const d = parseAnalysis(".dc V1 0 5 0.1") as DcAnalysis;
    expect(formatAnalysis({ ...d, sweeps: [{ ...d.sweeps[0], sweep: "list", list: ["1", "2"] }] })).toBe(".dc V1 list 1 2");
    expect(formatAnalysis({ ...d, sweeps: [{ ...d.sweeps[0], sweep: "oct" }] })).toBe(".dc oct V1 0 5 0.1");
  });
});

const STEP_ROUND_TRIP = [
  ".step param R 1k 10k 1k",
  ".step oct param x 1 16 3",
  ".step dec param f 1 1meg 10",
  ".step lin param x 0 1 0.1",
  ".step V1 list 1 2 3",
  ".step param RLOAD list 5 10 15",
  ".step temp -40 85 25",
  ".step temp list -40 25 85",
  ".step NPN 2N2222(VAF) 50 100 25",
  ".step NMOS mymos(VTO) list 0.5 0.7",
  ".step I1 10u 100u 10u",
  ".step oct v1 1 20 5",
  ".STEP PARAM R LIST 1 2",
  ".step param x 10 1 -1",
];

describe("parseStep / formatStep", () => {
  it.each(STEP_ROUND_TRIP)("round-trips %s", (line) => {
    const s = parseStep(line);
    expect(s).not.toBeNull();
    expect(formatStep(s!)).toBe(line);
  });

  it("parses targets", () => {
    expect(parseStep(".step param R 1k 10k 1k")).toMatchObject({ target: "param", name: "R", sweep: "lin", start: "1k", stop: "10k", incr: "1k" });
    expect(parseStep(".step oct param x 1 16 3")).toMatchObject({ target: "param", name: "x", sweep: "oct", incr: "3" });
    expect(parseStep(".step V1 list 1 2 3")).toMatchObject({ target: "source", name: "V1", sweep: "list", list: ["1", "2", "3"] });
    expect(parseStep(".step temp -40 85 25")).toMatchObject({ target: "temp", start: "-40" });
    expect(parseStep(".step NPN 2N2222(VAF) 50 100 25")).toMatchObject({ target: "model", modelType: "NPN", name: "2N2222", modelParam: "VAF" });
  });

  it.each([".step", ".step param", ".step param R 1 2", ".step param R list", ".step R1 1k", ".step file=x", ".step lin param x list 1 2", ".tran 1m"])(
    "rejects %j",
    (line) => {
      expect(parseStep(line)).toBeNull();
    },
  );

  it("formats edits", () => {
    const s = parseStep(".step param R 1k 10k 1k")!;
    expect(formatStep({ ...s, target: "temp" })).toBe(".step temp 1k 10k 1k");
    expect(formatStep({ ...s, sweep: "dec", incr: "5" })).toBe(".step dec param R 1k 10k 5");
    expect(formatStep({ ...s, target: "model", modelType: "D", name: "1N4148", modelParam: "IS" })).toBe(".step D 1N4148(IS) 1k 10k 1k");
    expect(formatStep(defaultStep())).toBe(".step param R 1k 10k 1k");
  });
});

describe("numbers and sweep values", () => {
  it.each([
    ["1k", 1e3],
    ["1meg", 1e6],
    ["1MEG", 1e6],
    ["1M", 1e-3],
    ["10ms", 10e-3],
    ["2.2u", 2.2e-6],
    ["1µ", 1e-6],
    ["3k3", 3300],
    ["1e-3", 1e-3],
    ["-40", -40],
    [".5", 0.5],
    ["1Hz", 1],
    ["5V", 5],
    ["10mil", 254e-6],
  ])("parses %s", (s, v) => {
    expect(parseSpiceNumber(s)).toBeCloseTo(v, 15);
  });

  it.each(["", "abc", "1.2.3", "k1", "{x}"])("rejects %j", (s) => {
    expect(parseSpiceNumber(s)).toBeNull();
  });

  it("computes lin sweeps", () => {
    expect(sweepValues("lin", "1k", "10k", "1k")).toMatchObject({ count: 10, first: [1e3, 2e3, 3e3, 4e3, 5e3, 6e3], last: 1e4 });
    expect(sweepValues("lin", "0", "1", "0.1").count).toBe(11);
    expect(sweepValues("lin", "10", "1", "-1").count).toBe(10);
    expect(sweepValues("lin", "0", "1", "0").error).toBeTruthy();
    expect(sweepValues("lin", "0", "1", "-1").error).toBeTruthy();
    expect(sweepValues("lin", "0", "x", "1").count).toBeNull();
  });

  it("computes log sweeps", () => {
    const o = sweepValues("oct", "1", "16", "1");
    expect(o.count).toBe(5);
    expect(o.first).toEqual([1, 2, 4, 8, 16]);
    const d = sweepValues("dec", "1", "1meg", "10");
    expect(d.count).toBe(61);
    expect(d.last).toBeCloseTo(1e6);
    expect(sweepValues("dec", "0", "1", "10").error).toBeTruthy();
  });

  it("treats .ac lin points as a total count", () => {
    expect(frequencyValues("lin", "5", "1k", "2k")).toMatchObject({ count: 5, first: [1000, 1250, 1500, 1750, 2000] });
    expect(frequencyValues("dec", "10", "1", "1meg").count).toBe(61);
    expect(frequencyValues("lin", "0", "1", "2").error).toBeTruthy();
  });

  it("computes list sweeps", () => {
    expect(sweepValues("list", "", "", "", ["1", "2k"])).toMatchObject({ count: 2, first: [1, 2000] });
    expect(sweepValues("list", "", "", "", ["1", "x"]).error).toBeTruthy();
  });
});
