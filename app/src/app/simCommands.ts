/**
 * Simulation workflow commands beyond Run/Stop: Pause/Resume, Clear
 * Waveforms, Make Active, next problem (F8), generated-netlist actions,
 * expanded listing and stepped `.meas` plots. Registered with the app
 * commands; descriptions feed the ribbon tooltips.
 */
import { ChartLine, CircleAlert, Eraser, FileInput, FilePen, FileText, GitCompareArrows, ListChecks, ListTree, Pause, RefreshCw } from "lucide-react";
import type { CommandDef } from "../commands/registry";
import { NetlistController } from "../netlist";
import { SchematicController } from "../schematic";
import { workspace } from "../workspace/workspace";
import {
  canPause,
  canStop,
  clearWaveforms,
  compareWithLtspice,
  editAsNetlist,
  measFor,
  makeSelectedAnalysisActive,
  nextProblem,
  openInclude,
  plotSteppedMeasurements,
  refreshGenerated,
  runMeasFile,
  showExpandedListing,
  showLogDocument,
  simState,
  togglePause,
} from "./simulate";
import { steppedMeasNames } from "./simHelpers";

const readOnlyNetlist = () => {
  const d = workspace.activeDoc();
  return d instanceof NetlistController && d.readOnly;
};
const circuitDoc = () => {
  const d = workspace.activeDoc();
  return d instanceof SchematicController || (d instanceof NetlistController && !!d.path);
};

export function simCommands(): CommandDef[] {
  return [
    {
      id: "sim.pause",
      title: "Pause / Resume Simulation",
      category: "Simulate",
      context: "global",
      icon: Pause,
      keywords: "halt hold continue resume",
      enabled: canPause,
      checked: () => !!simState.get().paused,
      run: () => togglePause(),
    },
    {
      id: "sim.clearWaveforms",
      title: "Clear Waveforms",
      category: "Simulate",
      context: "global",
      icon: Eraser,
      keywords: "reset t=0 history marching",
      enabled: canStop,
      run: clearWaveforms,
    },
    {
      id: "sim.compare",
      title: "Compare with LTspice",
      category: "Simulate",
      context: "global",
      icon: GitCompareArrows,
      keywords: "ltspice oracle a/b difference overlay check",
      enabled: () => !canStop() && (circuitDoc() || readOnlyNetlist()),
      run: () => void compareWithLtspice(),
    },
    {
      id: "sim.makeActive",
      title: "Make Analysis Active",
      category: "Simulate",
      context: "global",
      icon: ListChecks,
      keywords: "comment out other analyses choose analysis",
      enabled: circuitDoc,
      run: () => makeSelectedAnalysisActive(),
    },
    {
      id: "sim.nextProblem",
      title: "Next Problem",
      category: "Simulate",
      context: "netlist",
      icon: CircleAlert,
      keywords: "error lint f8",
      run: () => void nextProblem(false),
    },
    {
      id: "sim.prevProblem",
      title: "Previous Problem",
      category: "Simulate",
      context: "netlist",
      icon: CircleAlert,
      keywords: "error lint",
      run: () => void nextProblem(true),
    },
    {
      id: "sim.expandedListing",
      title: "Expanded Listing",
      category: "Simulate",
      context: "global",
      icon: ListTree,
      keywords: "flattened netlist subcircuits expanded",
      enabled: () => circuitDoc() || readOnlyNetlist(),
      run: () => showExpandedListing(),
    },
    {
      id: "sim.plotMeas",
      title: "Plot .meas Results vs Step",
      category: "Simulate",
      context: "global",
      icon: ChartLine,
      keywords: "measurement stepped plot",
      enabled: () => steppedMeasNames(measFor(workspace.activeDoc())).length > 0,
      run: () => void plotSteppedMeasurements(),
    },
    {
      id: "sim.runMeasFile",
      title: "Run .meas File…",
      category: "Simulate",
      context: "global",
      icon: FileInput,
      keywords: "measurement script results",
      run: () => runMeasFile(),
    },
    {
      id: "net.editAsNetlist",
      title: "Edit as Netlist",
      category: "File",
      context: "netlist",
      icon: FilePen,
      keywords: "save generated netlist cir editable",
      enabled: readOnlyNetlist,
      run: () => editAsNetlist(),
    },
    {
      id: "net.refreshGenerated",
      title: "Refresh from Source",
      category: "View",
      context: "netlist",
      icon: RefreshCw,
      enabled: readOnlyNetlist,
      run: () => refreshGenerated(),
    },
    {
      id: "net.openInclude",
      title: "Open Include File",
      category: "File",
      context: "netlist",
      icon: FileInput,
      keywords: ".include .lib",
      run: () => openInclude(),
    },
    {
      id: "view.logDocument",
      title: "Open SPICE Log as Document",
      category: "View",
      context: "global",
      icon: FileText,
      run: () => showLogDocument(),
    },
  ];
}
