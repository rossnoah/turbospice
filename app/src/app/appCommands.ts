/** Global (app-level) commands: files, windows, simulation, view, help. */
import {
  BookOpen,
  ChevronsUp,
  Download,
  FileCode2,
  Gauge,
  LayoutDashboard,
  PanelBottom,
  PanelLeft,
  PanelRight,
  Ruler,
  Columns2,
  Command as CommandIcon,
  FilePlus2,
  FileText,
  FolderOpen,
  HelpCircle,
  Info,
  Keyboard,
  LayoutGrid,
  Moon,
  Play,
  RefreshCw,
  Rows2,
  Save,
  ScrollText,
  Search,
  Settings,
  Square,
  SquareStack,
  X,
} from "lucide-react";
import { isMac } from "../commands/keymap";
import { executeCommand, getCommand, type CommandDef } from "../commands/registry";
import { menuTarget } from "../commands/menuTarget";
import { isTauri, isWeb } from "../bridge";
import { clearRecent, removeRecent, togglePinned } from "../settings/recent";
import { getSettingsPane } from "../settings/panes";
import { floatDoc, isFloatWindow, dockBack, floatParam } from "../workspace/float";
import { openConnectAi } from "./help/ConnectAi";
import { openExamplesGallery } from "./help/Examples";
import { cheatSheetOpen, openHelp } from "./help/HelpPanel";
import { exportPdf, openPrintDialog } from "./print";
import { copyText, openUrl, revealPath, platformOmits } from "./platformOps";
import { NetlistController } from "../netlist";
import { settings, updateSettings } from "../settings/settings";
import { resolvedTheme } from "../styles/theme";
import { notify } from "../ui/toast";
import { workspace } from "../workspace/workspace";
import { closeAll, closeDoc, newNetlist, newSchematic, openExample, openPath, openWithDialog, saveDoc } from "./documents";
import { panelLayout, resetLayout, showBottomTab, toggleDock } from "./layout/panelLayout";
import { openAbout, openSettings } from "./settingsDialogs";
import { canRun, canStop, runActive, setupSchematic, showLog, sourceDocOf, stopSimulation, viewNetlist } from "./simulate";
import { simCommands } from "./simCommands";
import { DISCORD_URL, GITHUB_URL, PROJECT_URL } from "./links";
import { checkForUpdates } from "./updater";
import { openDownloadPicker } from "./DownloadApp";
import { SchematicController } from "../schematic";
import { paletteOpen } from "./palette";

const hasDoc = () => workspace.activeDoc() !== null;
/** The document a tab command acts on (right-clicking a tab activates it first). */
const tabDoc = () => workspace.activeDoc();
const closeIds = async (ids: string[]) => {
  for (const id of ids) {
    const d = workspace.docs.get(id);
    if (d && !(await closeDoc(d))) return;
  }
};
export { DISCORD_URL, PROJECT_URL };
const saveable = () => workspace.activeDoc()?.saveFilters() !== undefined;

export function appCommands(): CommandDef[] {
  return appCommandList().filter((c) => !platformOmits(c.id));
}

function appCommandList(): CommandDef[] {
  return [
    { id: "file.new", title: "New Schematic", category: "File", context: "global", icon: FilePlus2, run: newSchematic },
    {
      id: "file.example",
      title: "Open Example Circuit",
      category: "File",
      context: "global",
      icon: BookOpen,
      keywords: "demo sample rc filter tutorial",
      run: openExample,
    },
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
    { id: "file.print", title: "Print…", category: "File", context: "global", enabled: hasDoc, keywords: "paper printer", run: () => openPrintDialog() },
    { id: "file.printPreview", title: "Print Preview…", category: "File", context: "global", enabled: hasDoc, run: () => openPrintDialog() },
    { id: "file.exportPdf", title: "Export PDF…", category: "File", context: "global", enabled: hasDoc, keywords: "print save pdf", run: () => void exportPdf() },
    {
      id: "file.printMonochrome",
      title: "Print Monochrome",
      category: "File",
      context: "global",
      keywords: "black white print",
      checked: () => settings.get().printMonochrome,
      run: () => updateSettings({ printMonochrome: !settings.get().printMonochrome }),
    },
    {
      id: "file.openExamples",
      title: "Open Examples…",
      category: "File",
      context: "global",
      keywords: "demo sample tutorial gallery",
      run: () => openExamplesGallery(),
    },
    { id: "file.clearRecent", title: "Clear Recent Files", category: "File", context: "global", enabled: () => settings.get().recentFiles.length > 0, run: clearRecent },
    // macOS quits from the app menu (TurboSpice > Quit), so Exit is Windows/Linux only.
    ...(isMac
      ? []
      : [
          {
            id: "file.exit",
            title: "Exit",
            category: "File",
            context: "global" as const,
            keywords: "quit close app",
            enabled: () => isTauri,
            run: async () => {
              const { getCurrentWindow } = await import("@tauri-apps/api/window");
              await getCurrentWindow().close();
            },
          },
        ]),
    {
      id: "edit.find",
      title: "Find…",
      category: "Edit",
      context: "global",
      icon: Search,
      run: () => {
        const d = workspace.activeDoc();
        if (d instanceof NetlistController) d.find();
        else if (d instanceof SchematicController && d.kind === "schematic") d.openFind();
        else notify("Find works in schematics and netlists", "info");
      },
    },
    ...([1, -1] as const).map((dir) => ({
      id: dir === 1 ? "edit.findNext" : "edit.findPrevious",
      title: dir === 1 ? "Find Next" : "Find Previous",
      category: "Edit",
      context: "global" as const,
      keywords: "search again match",
      run: () => {
        const d = workspace.activeDoc();
        if (d instanceof NetlistController) d.findNext(dir);
        else if (d instanceof SchematicController && d.kind === "schematic") {
          if (d.find.get()) d.findStep(dir);
          else d.openFind();
        } else notify("Find works in schematics and netlists", "info");
      },
    })),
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
    {
      id: "app.colorPreferences",
      title: "Color Preferences…",
      category: "Tools",
      context: "global",
      keywords: "colours palette schematic waveform",
      enabled: () => !!getSettingsPane("colors"),
      run: () => openSettings("colors"),
    },
    { id: "app.connectAi", title: "Connect AI Assistant…", category: "Tools", context: "global", keywords: "mcp claude codex agent assistant", run: () => openConnectAi() },
    { id: "app.keymap", title: "Keyboard Shortcuts…", category: "Tools", context: "global", icon: Keyboard, keywords: "keymap bindings classic", run: () => openSettings("keyboard") },
    { id: "sim.settings", title: "Simulator Settings…", category: "Simulate", context: "global", run: () => openSettings("simulator") },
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
      id: "view.ribbon",
      title: "Collapse Ribbon",
      category: "View",
      context: "global",
      icon: ChevronsUp,
      keywords: "ribbon minimize hide toolbar classic",
      checked: () => settings.get().ribbonCollapsed,
      run: () => updateSettings({ ribbonCollapsed: !settings.get().ribbonCollapsed }),
    },
    {
      id: "view.classicToolbar",
      title: "Classic Toolbar (instead of the Ribbon)",
      category: "View",
      context: "global",
      keywords: "ltspice menu toolbar ribbon compact",
      checked: () => settings.get().uiMode === "classic",
      run: () => {
        const toClassic = settings.get().uiMode !== "classic";
        updateSettings({ uiMode: toClassic ? "classic" : "ribbon" });
        if (toClassic) {
          notify("Switched to the classic toolbar. Use “Show Ribbon” at the right of the toolbar to switch back.", "info", 10000, [
            { label: "Undo", run: () => updateSettings({ uiMode: "ribbon" }) },
          ]);
        }
      },
    },
    {
      id: "view.componentsPanel",
      title: "Components Panel",
      category: "View",
      context: "global",
      icon: PanelLeft,
      keywords: "parts library palette project hierarchy sidebar",
      checked: () => panelLayout.get().left.open,
      run: () => toggleDock("left"),
    },
    {
      id: "view.propertiesPanel",
      title: "Properties Panel",
      category: "View",
      context: "global",
      icon: PanelRight,
      keywords: "inspector attributes sidebar",
      checked: () => panelLayout.get().right.open,
      run: () => toggleDock("right"),
    },
    {
      id: "view.bottomPanel",
      title: "Output Panel",
      category: "View",
      context: "global",
      icon: PanelBottom,
      keywords: "problems log netlist measurements operating point",
      checked: () => panelLayout.get().bottom.open,
      run: () => toggleDock("bottom"),
    },
    { id: "view.panelLog", title: "Show SPICE Log Panel", category: "View", context: "global", icon: ScrollText, run: () => showBottomTab("log") },
    { id: "view.panelNetlist", title: "Show Live Netlist Panel", category: "View", context: "global", icon: FileCode2, run: () => showBottomTab("netlist") },
    { id: "view.panelMeas", title: "Show Measurements Panel", category: "View", context: "global", icon: Ruler, keywords: ".meas results", run: () => showBottomTab("measurements") },
    { id: "view.panelOp", title: "Show Operating Point Panel", category: "View", context: "global", icon: Gauge, keywords: ".op bias dc", run: () => showBottomTab("op") },
    { id: "view.resetLayout", title: "Reset Panel Layout", category: "View", context: "global", icon: LayoutDashboard, run: resetLayout },
    {
      id: "view.windowTabs",
      title: "Window Tabs",
      category: "View",
      context: "global",
      checked: () => settings.get().showTabs,
      run: () => updateSettings({ showTabs: !settings.get().showTabs }),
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
      // A plot or generated netlist shows its source schematic's netlist (G-10).
      enabled: () => setupSchematic() !== null,
      run: () => viewNetlist(setupSchematic()),
    },
    // G-10: the plot belongs to a schematic, so its setup commands work from
    // the plot: they bring the schematic forward and run there.
    ...(
      [
        ["wave.configureAnalysis", "Configure Analysis…", "sch.configureAnalysis"],
        ["wave.step", "Parameter Sweep (.step)…", "sch.step"],
        ["wave.directive", "Place SPICE Directive…", "sch.directive"],
      ] as const
    ).map(
      ([id, title, target]): CommandDef => ({
        id,
        title,
        category: "Simulate",
        context: "waveform",
        icon: getCommand(target)?.icon,
        enabled: () => sourceDocOf(workspace.activeDoc()) instanceof SchematicController,
        run: () => {
          const src = sourceDocOf(workspace.activeDoc());
          if (!(src instanceof SchematicController)) return;
          workspace.activate(src.id);
          // The schematic is active on the next tick (its commands check the context).
          setTimeout(() => executeCommand(target), 0);
        },
      }),
    ),
    { id: "view.log", title: "SPICE Output Log", category: "View", context: "global", icon: ScrollText, enabled: hasDoc, run: () => showLog() },
    {
      id: "sim.run",
      title: "Run Simulation",
      category: "Simulate",
      context: "global",
      icon: Play,
      keywords: "simulate go",
      enabled: canRun,
      run: async () => {
        // Settings > Operation: save every modified document that has a file first.
        if (settings.get().saveBeforeRun) for (const d of workspace.allDocs()) if (d.path && d.isDirty() && d.saveFilters()) await saveDoc(d);
        return runActive();
      },
    },
    {
      id: "sim.stop",
      title: "Stop Simulation",
      category: "Simulate",
      context: "global",
      icon: Square,
      keywords: "halt abort",
      enabled: canStop,
      run: stopSimulation,
    },
    { id: "window.tileH", title: "Tile Horizontally", category: "Window", context: "global", icon: Rows2, run: () => workspace.tile("column") },
    { id: "window.tileV", title: "Tile Vertically", category: "Window", context: "global", icon: Columns2, run: () => workspace.tile("row") },
    { id: "window.cascade", title: "Merge into Tabs", category: "Window", context: "global", icon: SquareStack, keywords: "cascade", run: () => workspace.mergeAll() },
    { id: "window.splitRight", title: "Split Right", category: "Window", context: "global", icon: Columns2, enabled: hasDoc, run: () => workspace.splitActive("row") },
    { id: "window.splitDown", title: "Split Down", category: "Window", context: "global", icon: Rows2, enabled: hasDoc, run: () => workspace.splitActive("column") },
    { id: "window.nextTab", title: "Next Tab", category: "Window", context: "global", enabled: hasDoc, run: () => workspace.nextTab() },
    { id: "window.prevTab", title: "Previous Tab", category: "Window", context: "global", enabled: hasDoc, run: () => workspace.prevTab() },
    {
      id: "window.closeOthers",
      title: "Close Other Tabs",
      category: "Window",
      context: "global",
      enabled: () => workspace.allDocs().length > 1,
      run: () => {
        const d = workspace.activeDoc();
        return closeIds(workspace.allDocs().filter((x) => x !== d).map((x) => x.id));
      },
    },
    {
      id: "window.float",
      title: "Float Window",
      category: "Window",
      context: "global",
      keywords: "detach monitor undock separate window",
      enabled: () => hasDoc() && !isFloatWindow,
      run: async () => {
        const d = tabDoc();
        if (d) await floatDoc(d, (x) => saveDoc(x));
      },
    },
    {
      id: "window.dock",
      title: "Dock Back",
      category: "Window",
      context: "global",
      keywords: "float attach main window",
      enabled: () => isFloatWindow,
      run: async () => {
        const d = workspace.activeDoc();
        if (d?.isDirty() && !(await saveDoc(d))) return;
        const p = floatParam();
        if (p) await dockBack(p);
      },
    },
    // Tab right-click menu (acts on the tab clicked).
    { id: "tab.close", title: "Close Tab", category: "Window", context: "global", hidden: true, enabled: hasDoc, run: async () => void (tabDoc() && (await closeDoc(tabDoc()!))) },
    {
      id: "tab.closeOthers",
      title: "Close Other Tabs in Group",
      category: "Window",
      context: "global",
      enabled: () => !!tabDoc() && workspace.othersInGroup(tabDoc()!.id).length > 0,
      run: () => closeIds(workspace.othersInGroup(tabDoc()!.id)),
    },
    {
      id: "tab.closeRight",
      title: "Close Tabs to the Right",
      category: "Window",
      context: "global",
      enabled: () => !!tabDoc() && workspace.tabsRightOf(tabDoc()!.id).length > 0,
      run: () => closeIds(workspace.tabsRightOf(tabDoc()!.id)),
    },
    { id: "tab.copyPath", title: "Copy Path", category: "Window", context: "global", enabled: () => !!tabDoc()?.path, run: () => copyText(tabDoc()!.path!) },
    { id: "tab.reveal", title: isWeb ? "Download" : "Reveal in Folder", category: "Window", context: "global", keywords: "finder explorer show", enabled: () => !!tabDoc()?.path, run: () => revealPath(tabDoc()!.path!) },
    // Recent-file right-click menu (acts on the entry clicked).
    { id: "recent.open", title: "Open Recent File", category: "File", context: "global", hidden: true, enabled: () => !!menuTarget.path, run: () => void openPath(menuTarget.path!) },
    { id: "recent.reveal", title: isWeb ? "Download Recent File" : "Show Recent File in Folder", category: "File", context: "global", hidden: true, enabled: () => !!menuTarget.path, run: () => revealPath(menuTarget.path!) },
    { id: "recent.copyPath", title: "Copy Recent File Path", category: "File", context: "global", hidden: true, enabled: () => !!menuTarget.path, run: () => copyText(menuTarget.path!) },
    {
      id: "recent.pin",
      title: "Pin Recent File",
      category: "File",
      context: "global",
      hidden: true,
      enabled: () => !!menuTarget.path,
      checked: () => !!menuTarget.path && settings.get().pinnedRecent.includes(menuTarget.path),
      run: () => togglePinned(menuTarget.path!),
    },
    { id: "recent.remove", title: "Remove from Recent Files", category: "File", context: "global", hidden: true, enabled: () => !!menuTarget.path, run: () => removeRecent(menuTarget.path!) },
    { id: "window.closeAll", title: "Close Everything", category: "Window", context: "global", icon: LayoutGrid, enabled: hasDoc, run: closeAll },
    { id: "help.contents", title: "TurboSpice Help", category: "Help", context: "global", icon: HelpCircle, keywords: "help manual f1 docs documentation", run: () => openHelp() },
    { id: "help.cheatSheet", title: "Keyboard Cheat Sheet", category: "Help", context: "global", icon: Keyboard, keywords: "keys shortcuts", checked: () => cheatSheetOpen.get(), run: () => cheatSheetOpen.set(!cheatSheetOpen.get()) },
    { id: "help.website", title: "TurboSpice on the Web", category: "Help", context: "global", keywords: "website homepage support", run: () => openUrl(PROJECT_URL) },
    { id: "help.discord", title: "Join the TurboSpice Discord", category: "Help", context: "global", keywords: "discord community chat support feedback", run: () => openUrl(DISCORD_URL) },
    { id: "help.github", title: "TurboSpice on GitHub", category: "Help", context: "global", keywords: "github source code repository issues bugs star", run: () => openUrl(GITHUB_URL) },
    { id: "help.downloadApp", title: "Download the Desktop App", category: "Help", context: "global", icon: Download, keywords: "install desktop mac windows linux offline", run: openDownloadPicker },
    { id: "help.checkUpdates", title: "Check for Updates…", category: "Help", context: "global", icon: RefreshCw, keywords: "update upgrade new version", run: () => checkForUpdates() },
    { id: "help.about", title: "About TurboSpice", category: "Help", context: "global", icon: Info, run: openAbout },
    ...simCommands(),
  ];
}
