/** Tooltip descriptions of the simulation commands (simCommands.ts), merged into the ribbon's. Pure data. */
export const SIM_DESCRIPTIONS: Record<string, string> = {
  "sim.pause": "Pause the running simulation at its current point, or continue it. Run does the same while simulating.",
  "sim.clearWaveforms": "Forget the waveform history so far; the traces carry on from the current point.",
  "sim.compare": "Run with the built-in engine and with LTspice (into an ltspice-compare folder), overlay LTspice's traces dashed and list the largest differences.",
  "sim.makeActive": "Keep the selected analysis and comment out the others with ;.",
  "sim.nextProblem": "Jump to the next problem the last run found in this netlist (F8).",
  "sim.prevProblem": "Jump to the previous problem in this netlist (Shift+F8).",
  "sim.expandedListing": "Show the flattened circuit: every element with its nodes and evaluated values, subcircuits expanded.",
  "sim.plotMeas": "Plot stepped .meas results against the swept parameter in a new waveform tab.",
  "sim.runMeasFile": "Evaluate the .meas statements of a file against the open results.",
  "net.editAsNetlist": "Save this generated netlist as a .cir file and open it for editing and running.",
  "net.refreshGenerated": "Regenerate this view from its schematic or netlist.",
  "net.openInclude": "Open the file named by an .include or .lib line (the one at the cursor, else the first).",
  "view.logDocument": "Open the SPICE output log in its own tab.",
};
