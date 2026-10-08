import { describe, expect, it } from "vitest";
import { RAIL_MIN_PLOT_WIDTH, railFits } from "./railFit";

describe("railFits (G-06)", () => {
  it("docks the readout in a wide plot and floats it in a narrow one", () => {
    expect(railFits(null)).toBe(true);
    expect(railFits(1200)).toBe(true);
    expect(railFits(RAIL_MIN_PLOT_WIDTH)).toBe(true);
    // A 464 px tile with a 272 px rail would leave ~190 px of plot.
    expect(railFits(464)).toBe(false);
  });
});
