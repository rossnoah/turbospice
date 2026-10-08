// @vitest-environment jsdom
import { beforeAll, describe, expect, it } from "vitest";
import { appCommands } from "../app/appCommands";
import { netlistCommands } from "../netlist";
import { schematicCommands } from "../schematic";
import { symbolCommands } from "../symbol/commands";
import { renderCommands } from "../schematic/renderSettings";
import { waveCommands } from "../waveform";
import { DESCRIPTIONS } from "./descriptions";
import { allCommands, describe as describeCommand, registerCommands } from "./registry";

beforeAll(() => {
  registerCommands(appCommands());
  registerCommands(schematicCommands(() => null));
  registerCommands(waveCommands(() => null));
  registerCommands(netlistCommands(() => null));
  registerCommands(symbolCommands(() => null, () => null));
  registerCommands(renderCommands(() => null));
});

describe("command descriptions", () => {
  it("gives every registered command a one-sentence description", () => {
    // Enforced for every command (P0-10): new commands must ship a description.
    const missing = allCommands().filter((c) => !describeCommand(c.id));
    expect(missing.map((c) => c.id)).toEqual([]);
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
