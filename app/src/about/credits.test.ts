import { existsSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
// @ts-expect-error -- plain .mjs build script, no types
import { inputsHash, root } from "../../scripts/licenses-inputs.mjs";
import licenses from "./licenses.json";
import models from "./models.json";

describe("open source credits", () => {
  it("are generated from the current lockfiles and notices (run `node scripts/gen-licenses.mjs`)", () => {
    const hash = inputsHash();
    expect(models.inputs).toBe(hash);
    expect(licenses.inputs).toBe(hash);
  });

  it("give every device model its notice text and existing source", () => {
    for (const m of models.models) {
      expect((models.notices as Record<string, string>)[m.notice], m.id).toBeTruthy();
      for (const s of m.source.split(", ")) {
        const path = s.includes("/") ? s : join(m.source.split(", ")[0], "..", s);
        expect(existsSync(join(root, path)), path).toBe(true);
      }
    }
  });

  it("list what the app and the tspice tool are built from", () => {
    const names = new Set(licenses.packages.map((p) => p.name));
    for (const n of ["tauri", "serde", "react", "@codemirror/view"]) expect(names, n).toContain(n);
    expect([...names].some((n) => n.startsWith("tspice-")), "our own crates aren't third-party").toBe(false);
  });
});
