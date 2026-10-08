/**
 * A plot view narrower than this many px floats the cursor readout instead of
 * docking it in the 216-272 px rail, which would leave little room for the data (G-06).
 */
export const RAIL_MIN_PLOT_WIDTH = 640;

/** Whether the readout rail fits beside the plot in a view `width` px wide (unknown width: yes). */
export function railFits(width: number | null): boolean {
  return width === null || width >= RAIL_MIN_PLOT_WIDTH;
}
