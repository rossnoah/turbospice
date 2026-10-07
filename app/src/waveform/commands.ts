/**
 * Command definitions for every `wave.*` command. The shell maps keys, menus
 * and toolbar buttons to these ids; `getActive` returns the focused waveform
 * document (or null).
 */
import {
  ArrowDown,
  ArrowUp,
  BetweenHorizontalEnd,
  BetweenHorizontalStart,
  CircleDot,
  Copy,
  Crosshair,
  Eraser,
  FileSpreadsheet,
  FolderOpen,
  Grid3x3,
  Layers,
  Link2,
  ListPlus,
  Maximize,
  Move,
  MoveDiagonal,
  MoveVertical,
  PanelTopClose,
  PenLine,
  Redo2,
  RefreshCw,
  RotateCcw,
  SlidersHorizontal,
  Square,
  Tag,
  Trash,
  Type,
  Undo2,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { bridge } from "../bridge";
import type { CommandDef } from "../commands/registry";
import { notify } from "../ui/toast";
import { openAddTraceDialog } from "./AddTraceDialog";
import type { WaveformController } from "./controller";
import { openManualLimitsDialog, openSelectStepsDialog } from "./dialogs";
import { exportCsv } from "./export";
import { paneIndex } from "./state";

export function waveCommands(getActive: () => WaveformController | null): CommandDef[] {
  const plot = () => {
    const d = getActive();
    return d && !d.isOp() ? d : null;
  };
  const has = () => plot() !== null;
  const run = (fn: (d: WaveformController) => void) => () => {
    const d = plot();
    if (d) fn(d);
  };
  const stub = (what: string) => () => notify(`${what}: not yet implemented`, "info");

  const cmd = (
    id: string,
    title: string,
    category: string,
    icon: CommandDef["icon"],
    runFn: () => void | Promise<void>,
    extra: Partial<CommandDef> = {},
  ): CommandDef => ({ id, title, category, context: "waveform", icon, run: runFn, enabled: has, ...extra });

  return [
    // ---- View
    cmd("wave.zoomFit", "Zoom to Fit", "View", Maximize, run((d) => d.zoomFit()), { keywords: "extents autorange fit all" }),
    cmd("wave.zoomArea", "Zoom Area", "View", ZoomIn, run((d) => d.setMode(d.mode === "zoomArea" ? "normal" : "zoomArea")), {
      checked: () => plot()?.mode === "zoomArea",
      keywords: "box rectangle",
    }),
    cmd("wave.zoomBack", "Zoom Back", "View", ZoomOut, run((d) => d.zoomBack()), { keywords: "zoom out previous" }),
    cmd("wave.autorangeY", "Autorange Y Axis", "View", MoveVertical, run((d) => d.autorangeY()), { keywords: "vertical autoscale" }),
    cmd("wave.redraw", "Redraw", "View", RefreshCw, run((d) => d.repaint.emit())),
    cmd("wave.escape", "Cancel Mode", "View", X, run((d) => d.escape()), { hidden: true }),

    // ---- Plot Settings
    cmd("wave.addTrace", "Add Traces…", "Plot Settings", ListPlus, run((d) => void openAddTraceDialog(d)), { keywords: "plot signal variable" }),
    cmd("wave.deleteMode", "Delete Traces", "Plot Settings", Eraser, run((d) => d.setMode(d.mode === "delete" ? "normal" : "delete")), {
      checked: () => plot()?.mode === "delete",
      keywords: "remove trace",
    }),
    cmd("wave.selectSteps", "Select Steps…", "Plot Settings", Layers, run((d) => void openSelectStepsDialog(d)), {
      enabled: () => !!plot()?.isStepped(),
      keywords: "step runs",
    }),
    cmd("wave.addPaneAbove", "Add Pane Above", "Plot Settings", BetweenHorizontalStart, run((d) => d.addPane("above"))),
    cmd("wave.addPaneBelow", "Add Pane Below", "Plot Settings", BetweenHorizontalEnd, run((d) => d.addPane("below"))),
    cmd("wave.movePaneUp", "Move Pane Up", "Plot Settings", ArrowUp, run((d) => d.movePane(-1)), {
      enabled: () => {
        const d = plot();
        return !!d && paneIndex(d.state) > 0;
      },
    }),
    cmd("wave.movePaneDown", "Move Pane Down", "Plot Settings", ArrowDown, run((d) => d.movePane(1)), {
      enabled: () => {
        const d = plot();
        return !!d && paneIndex(d.state) < d.state.panes.length - 1;
      },
    }),
    cmd("wave.deletePane", "Delete Pane", "Plot Settings", PanelTopClose, run((d) => d.deletePane()), {
      enabled: () => {
        const d = plot();
        return !!d && (d.state.panes.length > 1 || d.state.panes[0].traces.length > 0);
      },
    }),
    cmd("wave.syncX", "Synchronize X Axes", "Plot Settings", Link2, run((d) => d.toggleSyncX()), {
      checked: () => !!plot()?.state.syncX,
      keywords: "lock horizontal axes panes",
    }),
    cmd("wave.grid", "Grid", "Plot Settings", Grid3x3, run((d) => d.toggleGrid()), { checked: () => !!plot()?.state.grid }),
    cmd("wave.markPoints", "Mark Data Points", "Plot Settings", CircleDot, run((d) => d.toggleMarkPoints()), {
      checked: () => !!plot()?.state.markPoints,
      keywords: "dots samples",
    }),
    cmd("wave.manualLimits", "Manual Limits…", "Plot Settings", SlidersHorizontal, run((d) => void openManualLimitsDialog(d)), {
      keywords: "axis range limits",
    }),
    cmd("wave.undo", "Undo Plot Change", "Plot Settings", Undo2, run((d) => d.undo()), { enabled: () => !!plot()?.canUndo() }),
    cmd("wave.redo", "Redo Plot Change", "Plot Settings", Redo2, run((d) => d.redo()), { enabled: () => !!plot()?.canRedo() }),
    cmd("wave.openPlt", "Open Plot Settings File…", "Plot Settings", FolderOpen, stub("Plot settings files")),
    cmd("wave.reloadPlt", "Reload Plot Settings File", "Plot Settings", RotateCcw, stub("Plot settings files")),
    cmd("wave.exportCsv", "Export Data as Text…", "Plot Settings", FileSpreadsheet, run((d) => void exportCsvCommand(d)), {
      keywords: "csv export text data",
    }),

    // ---- Cursors
    cmd("wave.placeCursor", "Place Cursor on Active Trace", "Cursors", Crosshair, run((d) => d.placeCursor()), {
      enabled: () => !!plot()?.hasTraces(),
    }),
    cmd("wave.clearCursors", "Clear All Cursors", "Cursors", Trash, run((d) => d.clearCursors()), { enabled: () => !!plot()?.hasCursors() }),
    cmd("wave.labelCursor", "Label Cursor Position", "Cursors", Tag, stub("Cursor labels")),

    // ---- Annotations (later)
    cmd("wave.placeText", "Place Text", "Annotations", Type, stub("Plot annotations")),
    cmd("wave.drawLine", "Draw Line", "Annotations", PenLine, stub("Plot annotations")),
    cmd("wave.drawBox", "Draw Box", "Annotations", Square, stub("Plot annotations")),
    cmd("wave.duplicate", "Duplicate Annotation", "Annotations", Copy, stub("Plot annotations")),
    cmd("wave.move", "Move Annotation", "Annotations", Move, stub("Plot annotations")),
    cmd("wave.stretch", "Stretch Annotation", "Annotations", MoveDiagonal, stub("Plot annotations")),
  ];
}

/** Command ids for the waveform toolbar (null = separator is not supported; order matters). */
export function waveToolbar(): string[] {
  return [
    "wave.zoomFit",
    "wave.zoomArea",
    "wave.zoomBack",
    "wave.autorangeY",
    "wave.addTrace",
    "wave.addPaneBelow",
    "wave.placeCursor",
    "wave.clearCursors",
    "wave.grid",
    "wave.undo",
    "wave.redo",
  ];
}

async function exportCsvCommand(d: WaveformController): Promise<void> {
  const def = d.path ? d.path.replace(/\.raw$/i, ".txt") : "waveform.txt";
  const path = await bridge.saveDialog({ title: "Export data as text", defaultPath: def, filters: [{ name: "Text", extensions: ["txt", "csv"] }] });
  if (!path) return;
  const text = exportCsv(d.ds, d.state, path.toLowerCase().endsWith(".csv") ? "," : "\t");
  await bridge.writeFile(path, new TextEncoder().encode(text));
  notify(`Exported ${path}`, "success");
}
