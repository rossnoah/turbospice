import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { classifyValue, formatEngSpice, parseSpiceNumber, siText, valueHint } from "./units";

const vectors = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../../crates/tspice-units/tests/vectors.txt"), "utf8")
  .split("\n")
  .filter((l) => l.trim() && !l.startsWith("#"))
  .map((l) => l.split("\t") as [string, string, string]);

describe("shared tspice-units vectors", () => {
  it("has vectors", () => expect(vectors.length).toBeGreaterThan(40));
  it.each(vectors.filter((v) => v[0] === "parse"))("parse %s %j -> %s", (_k, input, want) => {
    const got = parseSpiceNumber(input);
    if (want === "ERR") expect(got).toBeNull();
    else {
      const w = Number(want);
      expect(got).not.toBeNull();
      expect(Math.abs(got! - w)).toBeLessThanOrEqual(1e-12 * Math.max(Math.abs(w), Math.abs(got!)));
    }
  });
  it.each(vectors.filter((v) => v[0] === "eng"))("eng %s %s -> %s", (_k, input, want) => {
    expect(formatEngSpice(Number(input))).toBe(want);
  });
});

describe("value hints", () => {
  it("shows the parsed value", () => {
    expect(valueHint("4k7", "Ω").text).toBe("= 4.7 kΩ");
    expect(valueHint("1m", "H", "ind").warning).toBeNull();
    expect(siText(1e6, "Ω")).toBe("1 MΩ");
  });
  it("warns that M is milli on a resistor, with a fix to Meg", () => {
    const h = valueHint("1M", "Ω", "res");
    expect(h.text).toBe("= 1 mΩ");
    expect(h.warning).toMatch(/M means milli/);
    expect(h.fix).toBe("1Meg");
    expect(valueHint("4M7", "Ω", "res").fix).toBe("4Meg7");
    expect(valueHint("1Meg", "Ω", "res").warning).toBeNull();
    expect(valueHint("1MIL", "Ω", "res").warning).toBeNull();
  });
  it("warns on capacitors only above 1 F", () => {
    expect(valueHint("1M", "F", "cap").warning).toBeNull();
    expect(valueHint("2200M", "F", "cap").warning).not.toBeNull();
  });
  it("classifies behavioural and parameter values", () => {
    expect(classifyValue("R=V(a)*2")).toBe("behavioural");
    expect(classifyValue("Q=1n*x")).toBe("behavioural");
    expect(classifyValue("Flux=1m*tanh(x)")).toBe("behavioural");
    expect(classifyValue("{rval}")).toBe("param");
    expect(classifyValue("10k")).toBe("number");
    expect(classifyValue("")).toBe("empty");
  });
});
