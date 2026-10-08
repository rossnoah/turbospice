import { ensureSyntaxTree, StringStream } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { describe, expect, it, vi } from "vitest";
import { spiceLanguage, spiceParser } from "./spiceLanguage";

function tokens(line: string): [string, string | null][] {
  const st = spiceParser.startState!(2);
  const s = new StringStream(line, 2, 2);
  const out: [string, string | null][] = [];
  while (!s.eol()) {
    const style = spiceParser.token(s, st);
    if (s.current().trim()) out.push([s.current(), style]);
    s.start = s.pos;
  }
  return out;
}

describe("spice highlighting", () => {
  it("highlights a deck without Lezer tag warnings", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    const state = EditorState.create({ doc: "* t\nR§Load in 0 {2*k}\nV1 in 0 PULSE(0 1 0)\n.tran 1m\n", extensions: [spiceLanguage] });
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

  it("recognizes source functions", () => {
    const t = tokens("V1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m)");
    expect(t).toContainEqual(["PULSE", "function"]);
  });
});
