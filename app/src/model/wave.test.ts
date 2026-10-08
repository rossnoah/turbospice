import { describe, expect, it } from "vitest";
import { cleanVariableNames, cleanVectorName, resultElementName } from "./wave";

describe("vector names", () => {
  it("drops the netlister's X§ marker from instance paths", () => {
    expect(cleanVectorName("Ix(x§x1:in)")).toBe("Ix(x1:in)");
    expect(cleanVectorName("Ix(X§U1:OUT)")).toBe("Ix(U1:OUT)");
    expect(cleanVectorName("V(x§x1:x§u2:n001)")).toBe("V(x1:u2:n001)");
    expect(cleanVectorName("I(x§x1:R1)")).toBe("I(x1:R1)");
  });

  it("drops every prefix marker, as LTspice's .raw does", () => {
    // Oracle (LTspice 26.1.1): R§Load, L§T1 → I(Load), I(T1), T1:flux.
    expect(cleanVectorName("I(R§Load)")).toBe("I(Load)");
    expect(cleanVectorName("I(L§T1)")).toBe("I(T1)");
    expect(cleanVectorName("L§T1:flux")).toBe("T1:flux");
    expect(cleanVectorName("Ic(Q§amp)")).toBe("Ic(amp)");
    expect(cleanVectorName("I(x§x1:R§Load)")).toBe("I(x1:Load)");
    expect(resultElementName("R§Load")).toBe("Load");
    expect(resultElementName("X§U1")).toBe("U1");
    expect(resultElementName("R1")).toBe("R1");
  });

  it("leaves other names alone", () => {
    expect(cleanVectorName("V(out)")).toBe("V(out)");
    expect(cleanVectorName("Ix(u1:OUT)")).toBe("Ix(u1:OUT)");
    expect(cleanVectorName("V(box§x1)")).toBe("V(box§x1)");
  });

  it("cleans a dataset's variables in place", () => {
    const ds = { variables: [{ name: "time", kind: "time" as const }, { name: "Ix(x§x1:in)", kind: "device_current" as const }] };
    expect(cleanVariableNames(ds).variables.map((v) => v.name)).toEqual(["time", "Ix(x1:in)"]);
  });
});
