import { Redo2, Undo2 } from "lucide-react";
import type { CommandDef } from "../commands/registry";
import { promptDialog } from "../ui/modal";
import type { NetlistController } from "./NetlistController";

export function netlistCommands(getActive: () => NetlistController | null): CommandDef[] {
  const enabled = () => getActive() !== null;
  return [
    {
      id: "net.gotoLine",
      title: "Go to Line…",
      category: "Edit",
      context: "netlist",
      enabled,
      run: async () => {
        const doc = getActive();
        if (!doc) return;
        const v = await promptDialog("Go to line", `Line number (1–${doc.view.state.doc.lines})`);
        const n = v ? parseInt(v, 10) : NaN;
        if (Number.isFinite(n)) doc.gotoLine(n);
      },
    },
    { id: "net.undo", title: "Undo", category: "Edit", context: "netlist", icon: Undo2, enabled, run: () => getActive()?.undo() },
    { id: "net.redo", title: "Redo", category: "Edit", context: "netlist", icon: Redo2, enabled, run: () => getActive()?.redo() },
    { id: "net.find", title: "Find…", category: "Edit", context: "netlist", enabled, run: () => getActive()?.find() },
  ];
}
