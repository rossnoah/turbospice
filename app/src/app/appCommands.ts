/** Global (app-level) commands: files, windows, simulation, view, help. */
import {
  Columns2,
  Command as CommandIcon,
  FilePlus2,
  FileText,
  FolderOpen,
  Info,
  Keyboard,
  LayoutGrid,
  Moon,
  Play,
  Rows2,
  Save,
  ScrollText,
  Settings,
  Square,
  SquareStack,
  X,
} from "lucide-react";
import type { CommandDef } from "../commands/registry";
import { NetlistController } from "../netlist";
import { settings, updateSettings } from "../settings/settings";
import { resolvedTheme } from "../styles/theme";
import { notify } from "../ui/toast";
import { workspace } from "../workspace/workspace";
import { closeAll, closeDoc, newNetlist, newSchematic, openWithDialog, saveDoc } from "./documents";
import { openAbout, openSettings } from "./settingsDialogs";
import { canRun, runActive, showLog, simState, stopSimulation, viewNetlist } from "./simulate";
import { SchematicController } from "../schematic";
import { paletteOpen } from "./palette";

const hasDoc = () => workspace.activeDoc() !== null;
const saveable = () => workspace.activeDoc()?.saveFilters() !== undefined;

export function appCommands(): CommandDef[] {
  return [
    { id: "file.new", title: "New Schematic", category: "File", context: "global", icon: FilePlus2, run: newSchematic },
    { id: "file.newNetlist", title: "New Netlist", category: "File", context: "global", icon: FileText, run: newNetlist },
    { id: "file.open", title: "Open…", category: "File", context: "global", icon: FolderOpen, run: openWithDialog },
    {
      id: "file.save",
      title: "Save",
      category: "File",
      context: "global",
      icon: Save,
      enabled: saveable,
      run: async () => {
        const d = workspace.activeDoc();
        if (d) await saveDoc(d);
      },
    },
    {
      id: "file.saveAs",
      title: "Save As…",
      category: "File",
      context: "global",
      enabled: saveable,
      run: async () => {
        const d = workspace.activeDoc();
        if (d) await saveDoc(d, true);
      },
    },
    {
      id: "file.close",
      title: "Close",
      category: "File",
      context: "global",
      icon: X,
      enabled: hasDoc,
      run: async () => {
        const d = workspace.activeDoc();
        if (d) await closeDoc(d);
      },
    },
    {
      id: "file.print",
      title: "Print…",
      category: "File",
      context: "global",
      enabled: hasDoc,
      run: () => window.print(),
    },
    {
      id: "edit.find",
      title: "Find…",
      category: "Edit",
      context: "global",
      run: () => {
        const d = workspace.activeDoc();
        if (d instanceof NetlistController) d.find();
        else notify("Search in schematics is not implemented yet", "info");
      },
    },
    {
      id: "app.commandPalette",
      title: "Command Palette…",
      category: "View",
      context: "global",
      icon: CommandIcon,
      keywords: "commands search actions",
      run: () => paletteOpen.set(true),
    },
    { id: "app.settings", title: "Settings…", category: "Tools", context: "global", icon: Settings, keywords: "preferences options", run: () => openSettings() },
    { id: "app.keymap", title: "Keyboard Shortcuts…", category: "Tools", context: "global", icon: Keyboard, keywords: "keymap bindings classic", run: () => openSettings("keyboard") },
    { id: "sim.settings", title: "Simulator Settings…", category: "Simulate", context: "global", run: () => openSettings("simulator") },
    {
      id: "sim.useExternal",
      title: "Use LTspice as Simulator (A/B)",
      category: "Simulate",
      context: "global",
      keywords: "external oracle compare engine",
      checked: () => !!settings.get().simulator.useExternal,
      run: () => {
        const s = settings.get().simulator;
        if (!s.command.trim()) return openSettings("simulator");
        updateSettings({ simulator: { ...s, useExternal: !s.useExternal } });
      },
    },
    {
      id: "view.toggleTheme",
      title: "Toggle Dark/Light Theme",
      category: "View",
      context: "global",
      icon: Moon,
      keywords: "dark light color",
      run: () => updateSettings({ theme: resolvedTheme() === "dark" ? "light" : "dark" }),
    },
    {
      id: "view.toolbar",
      title: "Toolbar",
      category: "View",
      context: "global",
      checked: () => settings.get().showToolbar,
      run: () => updateSettings({ showToolbar: !settings.get().showToolbar }),
    },
    {
      id: "view.statusbar",
      title: "Status Bar",
      category: "View",
      context: "global",
      checked: () => settings.get().showStatusBar,
      run: () => updateSettings({ showStatusBar: !settings.get().showStatusBar }),
    },
    {
      id: "view.netlist",
      title: "View SPICE Netlist",
      category: "View",
      context: "global",
      icon: FileText,
      keywords: "netlist spice export",
      enabled: () => workspace.activeDoc()?.kind === "schematic" && workspace.activeDoc() instanceof SchematicController,
      run: () => viewNetlist(),
    },
    { id: "view.log", title: "SPICE Output Log", category: "View", context: "global", icon: ScrollText, enabled: hasDoc, run: () => showLog() },
    {
      id: "sim.run",
      title: "Run Simulation",
      category: "Simulate",
      context: "global",
      icon: Play,
      keywords: "simulate go",
      enabled: canRun,
      run: runActive,
    },
    {
      id: "sim.stop",
      title: "Stop Simulation",
      category: "Simulate",
      context: "global",
      icon: Square,
      keywords: "halt abort",
      enabled: () => simState.get().running,
      run: stopSimulation,
    },
    { id: "window.tileH", title: "Tile Horizontally", category: "Window", context: "global", icon: Rows2, run: () => workspace.tile("column") },
    { id: "window.tileV", title: "Tile Vertically", category: "Window", context: "global", icon: Columns2, run: () => workspace.tile("row") },
    { id: "window.cascade", title: "Merge into Tabs", category: "Window", context: "global", icon: SquareStack, keywords: "cascade", run: () => workspace.mergeAll() },
    { id: "window.splitRight", title: "Split Right", category: "Window", context: "global", icon: Columns2, enabled: hasDoc, run: () => workspace.splitActive("row") },
    { id: "window.splitDown", title: "Split Down", category: "Window", context: "global", icon: Rows2, enabled: hasDoc, run: () => workspace.splitActive("column") },
    { id: "window.nextTab", title: "Next Tab", category: "Window", context: "global", enabled: hasDoc, run: () => workspace.nextTab() },
    { id: "window.closeAll", title: "Close Everything", category: "Window", context: "global", icon: LayoutGrid, enabled: hasDoc, run: closeAll },
    { id: "help.about", title: "About turbo-spice", category: "Help", context: "global", icon: Info, run: openAbout },
  ];
}
