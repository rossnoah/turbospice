/** Registers the built-in dock panels. Other modules add theirs with `registerPanel`. */
import { Columns2, Cpu, FileCode2, FolderTree, Gauge, Ruler, ScrollText, SlidersHorizontal, TriangleAlert } from "lucide-react";
import { NetlistController } from "../../netlist";
import { SchematicController } from "../../schematic/controller";
import { ProblemCounts } from "../../schematic/ProblemsPanel";
import { workspace } from "../../workspace/workspace";
import { registerPanel } from "../layout/panelRegistry";
import { ComponentsPanel } from "./ComponentsPanel";
import { CompareTab, LogTab, MeasurementsTab, NetlistTab, OpTab, ProblemsTab } from "./OutputPanels";
import { ProjectPanel } from "./ProjectPanel";
import { PropertiesPanel } from "./PropertiesPanel";

let done = false;

const activeSchematic = () => {
  const d = workspace.activeDoc();
  return d instanceof SchematicController && d.kind === "schematic";
};
/** Problems apply to schematics, symbols and editable netlists. */
const hasProblems = () => {
  const d = workspace.activeDoc();
  return (d instanceof SchematicController && (d.kind === "schematic" || d.kind === "symbol")) || (d instanceof NetlistController && !d.readOnly);
};

export function registerBuiltinPanels(): void {
  if (done) return;
  done = true;
  registerPanel({ id: "components", dock: "left", order: 0, title: "Components", icon: Cpu, render: () => <ComponentsPanel />, idle: () => !activeSchematic() });
  registerPanel({ id: "project", dock: "left", order: 1, title: "Project", icon: FolderTree, render: () => <ProjectPanel /> });
  registerPanel({ id: "properties", dock: "right", order: 0, title: "Properties", icon: SlidersHorizontal, render: () => <PropertiesPanel /> });
  registerPanel({
    id: "problems",
    dock: "bottom",
    order: 0,
    title: "Problems",
    icon: TriangleAlert,
    render: () => <ProblemsTab />,
    idle: () => !hasProblems(),
    badge: () => {
      const d = workspace.activeDoc();
      return d instanceof SchematicController && d.kind === "schematic" ? <ProblemCounts doc={d} /> : null;
    },
  });
  registerPanel({ id: "log", dock: "bottom", order: 1, title: "SPICE Log", icon: ScrollText, render: () => <LogTab /> });
  registerPanel({ id: "netlist", dock: "bottom", order: 2, title: "Netlist", icon: FileCode2, render: () => <NetlistTab /> });
  registerPanel({ id: "measurements", dock: "bottom", order: 3, title: "Measurements", icon: Ruler, render: () => <MeasurementsTab /> });
  registerPanel({ id: "op", dock: "bottom", order: 4, title: "Operating Point", icon: Gauge, render: () => <OpTab /> });
  registerPanel({ id: "compare", dock: "bottom", order: 5, title: "Comparison", icon: Columns2, render: () => <CompareTab /> });
}
