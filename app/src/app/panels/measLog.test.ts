import { describe, expect, it } from "vitest";
import { parseMeasurements } from "./measLog";

describe(".meas log parsing", () => {
  it("reads single results and skips run settings", () => {
    const rows = parseMeasurements("tnom = 27\nvmax: MAX(v(out))=0.993 FROM 0 TO 0.005\ngain=12.5\n");
    expect(rows).toEqual([
      { name: "vmax", step: "", value: "0.993", detail: "MAX(v(out)) FROM 0 TO 0.005" },
      { name: "gain", step: "", value: "12.5", detail: "" },
    ]);
  });
  it("reads stepped tables", () => {
    const rows = parseMeasurements("Measurement: vmax\n  step\tMAX(v(out))\tFROM\tTO\n     1\t0.5\t0\t1\n     2\t0.7\t0\t1\n\nnext");
    expect(rows.map((r) => [r.step, r.value])).toEqual([
      ["1", "0.5"],
      ["2", "0.7"],
    ]);
  });
});
