import { describe, expect, it } from "vitest";
import {
  commentedAnalyses,
  commentOutLine,
  insertNetlistLine,
  makeAnalysisActive,
  makeNetlistAnalysisActive,
  netlistAnalyses,
  replaceAnalysisLine,
  schematicAnalyses,
  STEP_SIGN_NOTE,
  stepValues,
} from "./analysis";

const t = (id: string, text: string, kind = "directive") => ({ id, kind, text });

describe("analysis directives in documents", () => {
  it("finds active analyses in schematic directives", () => {
    const texts = [t("a", ".tran 1m\n.step param r list 1 2"), t("b", ";.ac dec 10 1 1k\n.ac dec 20 1 1meg"), t("c", ".op", "comment")];
    expect(schematicAnalyses(texts)).toEqual([
      { id: "a", line: 0, text: ".tran 1m" },
      { id: "b", line: 1, text: ".ac dec 20 1 1meg" },
    ]);
    expect(commentedAnalyses(texts[1].text)).toEqual([".ac dec 10 1 1k"]);
  });

  it("makes one analysis the only active one", () => {
    const texts = [t("a", ".tran 1m\n.noise V(out) V1 dec 10 1 1k"), t("b", ".ac dec 20 1 1meg")];
    const changes = makeAnalysisActive(texts, { id: "b", line: 0 });
    expect(changes.get("a")).toBe(";.tran 1m\n;.noise V(out) V1 dec 10 1 1k");
    expect(changes.has("b")).toBe(false);
    expect(commentOutLine(";x", 0)).toBe(";x");
  });

  it("keeps the old analysis as a comment when the type changes", () => {
    expect(replaceAnalysisLine(".tran 1m\n.step param r 1 2 1", ".tran 1m", ".tran 2m")).toBe(".tran 2m\n.step param r 1 2 1");
    const a = replaceAnalysisLine(".tran 1m", ".tran 1m", ".ac dec 10 1 1k");
    expect(a).toBe(".ac dec 10 1 1k\n;.tran 1m");
    // switching back reactivates and drops the commented copy of the new kind
    expect(replaceAnalysisLine(a, ".ac dec 10 1 1k", ".tran 1m")).toBe(".tran 1m\n;.ac dec 10 1 1k");
  });

  it("works on netlists too", () => {
    const net = "* title\n.subckt x a b\n.op\n.ends\n.tran 1m\n.ac dec 10 1 1k\n.end\n.dc v1 0 1 1";
    expect(netlistAnalyses(net)).toEqual([
      { line: 4, text: ".tran 1m" },
      { line: 5, text: ".ac dec 10 1 1k" },
    ]);
    expect(makeNetlistAnalysisActive(net, 5)).toBe("* title\n.subckt x a b\n.op\n.ends\n;.tran 1m\n.ac dec 10 1 1k\n.end\n.dc v1 0 1 1");
    expect(insertNetlistLine("* t\nR1 a 0 1\n.end\n", ".op")).toBe("* t\nR1 a 0 1\n.op\n.end\n");
    expect(insertNetlistLine("* t\nR1 a 0 1\n", ".op")).toBe("* t\nR1 a 0 1\n.op\n");
  });
});

describe(".step preview", () => {
  it("corrects a wrong increment sign and runs ascending, as LTspice", () => {
    const p = stepValues({ sweep: "lin", start: "3k", stop: "1k", incr: "1k" });
    expect(p.count).toBe(3);
    expect(p.first).toEqual([1000, 2000, 3000]);
    expect(p.note).toBe(STEP_SIGN_NOTE);
    // a correct negative increment: no note, still ascending
    const q = stepValues({ sweep: "lin", start: "3k", stop: "1k", incr: "-1k" });
    expect(q.first).toEqual([1000, 2000, 3000]);
    expect(q.note).toBeUndefined();
    expect(stepValues({ sweep: "list", start: "", stop: "", incr: "", list: ["5", "1"] }).first).toEqual([5, 1]);
  });
});
