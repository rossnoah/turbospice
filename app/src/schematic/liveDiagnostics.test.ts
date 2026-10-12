import { describe, expect, it, vi } from "vitest";
import type { CmpKind } from "../bridge/engine";

const componentParts = vi.fn(async (kind: CmpKind, libRoot: string) => ({
  source: libRoot ? "ltspice" : "starter",
  root: libRoot || "/bundled/library",
  parts: kind === "mos" ? [{ name: libRoot ? "IRF530" : "BSC031N06NS3" }] : [],
}));
vi.mock("../bridge/library", () => ({ componentParts }));

const { loadModelDb } = await import("./liveDiagnostics");

describe("loadModelDb", () => {
  it("uses the starter models when no LTspice library is configured", async () => {
    const db = await loadModelDb("");
    expect(componentParts).toHaveBeenCalledWith("mos", "");
    expect([...db.M!]).toEqual(["bsc031n06ns3"]);
    expect(db.D?.size).toBe(0);
  });

  it("uses the LTspice database when a library is configured", async () => {
    const db = await loadModelDb("/lt/lib");
    expect([...db.M!]).toEqual(["irf530"]);
  });
});
