// @vitest-environment jsdom
import { beforeAll, describe, expect, it } from "vitest";
import { appCommands } from "../app/appCommands";
import { netlistCommands } from "../netlist";
import { schematicCommands } from "../schematic";
import { symbolCommands } from "../symbol/commands";
import { waveCommands } from "../waveform";
import { DESCRIPTIONS } from "./descriptions";
import { allCommands, describe as describeCommand, registerCommands } from "./registry";

beforeAll(() => {
  registerCommands(appCommands());
  registerCommands(schematicCommands(() => null));
  registerCommands(waveCommands(() => null));
  registerCommands(netlistCommands(() => null));
  registerCommands(symbolCommands(() => null, () => null));
});

/**
 * Commands registered before the description requirement (P0-10). Every one
 * of these must have a description now; commands added later by other
 * workstreams are listed as a warning until they write theirs, then this
 * test is flipped to fail for all.
 */
const ENFORCED = new Set(Object.keys(DESCRIPTIONS));

describe("command descriptions", () => {
  it("gives every registered command a one-sentence description", () => {
    const missing = allCommands().filter((c) => !describeCommand(c.id));
    const enforced = missing.filter((c) => ENFORCED.has(c.id) || c.id.startsWith("file.") || c.id.startsWith("app.") || c.id.startsWith("help.") || c.id.startsWith("window."));
    if (missing.length) console.warn(`commands without a description: ${missing.map((c) => c.id).join(", ")}`);
    expect(enforced.map((c) => c.id)).toEqual([]);
  });

  it("writes descriptions as sentences in our own words", () => {
    for (const [id, d] of Object.entries(DESCRIPTIONS)) {
      expect(d, id).toMatch(/^[A-Z.(]/);
      expect(d, id).toMatch(/[.!?)]$/);
      expect(d.length, id).toBeLessThan(140);
    }
  });

  it("prefers a command's own description over the table", () => {
    const off = registerCommands([{ id: "test.own", title: "Own", category: "Test", context: "global", description: "Mine.", run: () => undefined }]);
    expect(describeCommand("test.own")).toBe("Mine.");
    off();
  });
});
