import { ensureSyntaxTree, StringStream } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { describe, expect, it, vi } from "vitest";
import { spiceLanguage, spiceParser } from "./spiceLanguage";

function tokens(line: string): [string, string | null][] {
  return linesTokens([line])[0];
}

/** Tokens of several lines, the state carried from line to line. */
function linesTokens(lines: string[]): [string, string | null][][] {
  const st = spiceParser.startState!(2);
  return lines.map((line) => {
    const s = new StringStream(line, 2, 2);
    const out: [string, string | null][] = [];
    while (!s.eol()) {
      const style = spiceParser.token(s, st);
      if (s.current().trim()) out.push([s.current(), style]);
      s.start = s.pos;
    }
    return out;
  });
}

describe("spice highlighting", () => {
  it("highlights a deck without Lezer tag warnings", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const state = EditorState.create({ doc: "* t\nR§Load in 0 {2*k}\nV1 in 0 PULSE(0 1 0)\n.digital\nu1 d2a in a\n.enddigital\n.tran 1m\n", extensions: [spiceLanguage] });
    expect(ensureSyntaxTree(state, state.doc.length, 5000)).not.toBeNull();
    expect(warn).not.toHaveBeenCalled();
    warn.mockRestore();
  });

  it("marks comment lines", () => {
    expect(tokens("* hello world")).toEqual([["* hello world", "comment"]]);
  });

  it("tokenizes an element line", () => {
    const t = tokens("R1 in out 1k ; load");
    expect(t[0]).toEqual(["R1", "definition"]);
    expect(t).toContainEqual(["1k", "number"]);
    expect(t[t.length - 1]).toEqual(["; load", "comment"]);
  });

  it("tokenizes dot commands, params and expressions", () => {
    const t = tokens(".param R=1k C={2*R}");
    expect(t[0]).toEqual([".param", "keyword"]);
    expect(t).toContainEqual(["R", "propertyName"]);
    expect(t.some(([, s]) => s === "special")).toBe(true);
  });

  it("highlights .digital blocks: primitives, buses, bridge nodes, parameters", () => {
    const [start, counter, d2a, cont, model, end, after] = linesTokens([
      ".digital",
      "u1 counter q[3:0] clk modulus=10 ic=x",
      "u2 d2a out q[0] trise=1n",
      "+ rout=10",
      ".model cmos logic voh=3.3",
      ".enddigital",
      "R1 out 0 1k",
    ]);
    expect(start[0]).toEqual([".digital", "keyword strong"]);
    expect(counter[0]).toEqual(["u1", "definition"]);
    expect(counter).toContainEqual(["counter", "typeName"]);
    expect(counter).toContainEqual(["q", "variableName"]);
    expect(counter).toContainEqual(["[3:0]", "number"]);
    expect(counter).toContainEqual(["clk", "variableName"]);
    expect(counter).toContainEqual(["modulus", "propertyName"]);
    expect(counter).toContainEqual(["10", "number"]);
    expect(counter).toContainEqual(["x", "atom"]);
    // the analog side of a bridge stands out
    expect(d2a).toContainEqual(["out", "labelName"]);
    expect(d2a).toContainEqual(["1n", "number"]);
    expect(cont).toContainEqual(["rout", "propertyName"]);
    expect(model[0]).toEqual([".model", "keyword"]);
    expect(end[0]).toEqual([".enddigital", "keyword strong"]);
    // after the block: plain SPICE again
    expect(after).toContainEqual(["out", "variableName"]);
    expect(after).toContainEqual(["1k", "number"]);
  });

  it("recognizes source functions", () => {
    const t = tokens("V1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m)");
    expect(t).toContainEqual(["PULSE", "function"]);
  });
});
