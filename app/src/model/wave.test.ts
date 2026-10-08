import { describe, expect, it } from "vitest";
import { cleanVariableNames, cleanVectorName } from "./wave";

describe("vector names", () => {
  it("drops the netlister's X§ marker from instance paths", () => {
    expect(cleanVectorName("Ix(x§x1:in)")).toBe("Ix(x1:in)");
    expect(cleanVectorName("Ix(X§U1:OUT)")).toBe("Ix(U1:OUT)");
    expect(cleanVectorName("V(x§x1:x§u2:n001)")).toBe("V(x1:u2:n001)");
    expect(cleanVectorName("I(x§x1:R1)")).toBe("I(x1:R1)");
  });

  it("leaves other names alone", () => {
    expect(cleanVectorName("V(out)")).toBe("V(out)");
    expect(cleanVectorName("Ix(u1:OUT)")).toBe("Ix(u1:OUT)");
    expect(cleanVectorName("I(R§load)")).toBe("I(R§load)");
    expect(cleanVectorName("V(box§x1)")).toBe("V(box§x1)");
  });

  it("cleans a dataset's variables in place", () => {
    const ds = { variables: [{ name: "time", kind: "time" as const }, { name: "Ix(x§x1:in)", kind: "device_current" as const }] };
    expect(cleanVariableNames(ds).variables.map((v) => v.name)).toEqual(["time", "Ix(x1:in)"]);
  });
});
