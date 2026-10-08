/**
 * SPICE (LTspice dialect) syntax highlighting for CodeMirror 6.
 *
 * A stream tokenizer is enough for highlighting; diagnostics, completion and
 * hover will come from the Rust CST parser (tspice-netlist) over IPC.
 */
import { HighlightStyle, StreamLanguage, syntaxHighlighting, type StreamParser } from "@codemirror/language";
import { tags as t } from "@lezer/highlight";

interface State {
  /** Token index on the current logical line (0 = first word). */
  tokenIndex: number;
  /** Inside `{ ... }` expression depth. */
  braces: number;
  /** Line is a dot-command. */
  dot: boolean;
}

const SOURCE_FUNCS = /^(pulse|sin|sine|exp|sffm|pwl|ac|dc|am|fm|table|tbl|value|poly|laplace|freq)\b/i;
const NUMBER = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?(?:meg|mil|[tgkmunpfaµ])?[a-zΩ°]*/i;

export const spiceParser: StreamParser<State> = {
  name: "spice",
  startState: () => ({ tokenIndex: 0, braces: 0, dot: false }),
  token(stream, state) {
    if (stream.sol()) {
      state.tokenIndex = 0;
      state.dot = false;
      if (stream.peek() === "*") {
        stream.skipToEnd();
        return "comment";
      }
      if (stream.peek() === "+") {
        stream.next();
        state.tokenIndex = 1;
        return "operator";
      }
    }
    if (stream.eatSpace()) return null;
    const ch = stream.peek();
    if (ch === ";" || (ch === "$" && state.braces === 0)) {
      stream.skipToEnd();
      return "comment";
    }
    if (state.braces > 0 || ch === "{") {
      if (ch === "{") state.braces++;
      else if (ch === "}") state.braces = Math.max(0, state.braces - 1);
      stream.next();
      return "special";
    }
    if (ch === '"') {
      stream.next();
      while (!stream.eol()) if (stream.next() === '"') break;
      return "string";
    }
    if (state.tokenIndex === 0) {
      state.tokenIndex++;
      if (ch === ".") {
        stream.match(/^\.[\w.]*/); // `*`: a lone "." (while typing) must still advance
        state.dot = true;
        const w = stream.current().toLowerCase();
        return w === ".end" || w === ".ends" || w === ".subckt" ? "keyword strong" : "keyword";
      }
      if (!stream.match(/^[^\s=(),]+/)) stream.next();
      return "definition";
    }
    state.tokenIndex++;
    if (stream.match(/^[A-Za-z_][\w.]*(?=\s*=)/)) return "propertyName";
    if (ch === "=" || ch === "(" || ch === ")" || ch === ",") {
      stream.next();
      return ch === "=" ? "operator" : "bracket";
    }
    if (stream.match(NUMBER)) return "number";
    if (stream.match(SOURCE_FUNCS)) return "function";
    if (!stream.match(/^[^\s=(),{};]+/)) stream.next(); // e.g. a stray "}"
    return state.dot ? "atom" : "variableName";
  },
  languageData: { commentTokens: { line: ";" } },
  // `definition`, `function` and `special` are tag modifiers, not tags: without
  // this table Lezer logs "Modifier … used at start of tag" for each of them.
  tokenTable: {
    definition: t.definition(t.variableName),
    function: t.function(t.variableName),
    special: t.special(t.variableName),
  },
};

export const spiceLanguage = StreamLanguage.define(spiceParser);

export const spiceHighlight = syntaxHighlighting(
  HighlightStyle.define([
    { tag: t.comment, color: "var(--sch-comment)", fontStyle: "italic" },
    { tag: t.keyword, color: "var(--accent-2)", fontWeight: "600" },
    { tag: t.strong, fontWeight: "700" },
    { tag: t.definition(t.variableName), color: "var(--sch-inst)" },
    { tag: t.number, color: "var(--sch-value)" },
    { tag: t.propertyName, color: "var(--accent)" },
    { tag: t.function(t.variableName), color: "var(--trace-2)" },
    { tag: t.special(t.variableName), color: "var(--trace-3)" },
    { tag: t.string, color: "var(--trace-6)" },
    { tag: t.atom, color: "var(--fg-1)" },
    { tag: t.variableName, color: "var(--fg-0)" },
    { tag: t.operator, color: "var(--fg-2)" },
    { tag: t.bracket, color: "var(--fg-2)" },
  ]),
);
