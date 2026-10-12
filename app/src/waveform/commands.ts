/**
 * Command definitions for every `wave.*` command. The shell maps keys, menus
 * and toolbar buttons to these ids; `getActive` returns the focused waveform
 * document (or null).
 */
import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  AudioWaveform,
  ChevronsUpDown,
  BetweenHorizontalEnd,
  BetweenHorizontalStart,
  ChartSpline,
  Circle,
  CircleDot,
  ClipboardCopy,
  Copy,
  Crosshair,
  Eraser,
  Eye,
  FileDown,
  FileImage,
  Palette,
  Monitor,
  BookOpenText,
  Sparkles,
  FileSpreadsheet,
  FolderOpen,
  Grid3x3,
  Hand,
  Highlighter,
  Image,
  Layers,
  Link2,
  ListChecks,
  ListPlus,
  LocateFixed,
  Maximize,
  Move,
  MoveDiagonal,
  MoveRight,
  MoveVertical,
  PaintBucket,
  PanelTopClose,
  Pause,
  PenLine,
  Pencil,
  Redo2,
  RefreshCw,
  RotateCcw,
  RotateCw,
  Ruler,
  Save,
  ScanLine,
  Settings2,
  Sigma,
  SlidersHorizontal,
  Square,
  Tag,
  Trash,
  TrendingUp,
  Type,
  Undo2,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import { basename, bridge } from "../bridge";
import { executeCommand, getCommand, type CommandDef } from "../commands/registry";
import { notify } from "../ui/toast";
import { openAddTraceDialog } from "./AddTraceDialog";
import { openEyeDialog, openXAxisDialog, openYAxisDialog } from "./AxisDialogs";
import type { WaveformController } from "./controller";
import { openManualLimitsDialog, openSelectStepsDialog } from "./dialogs";
import { openExportDataDialog, openExportImageDialog } from "./ExportDialog";
import { copyPlotImage } from "./exportImage";
import { openFftDialog } from "./FftDialog";
import { activePane, findTrace, paneIndex } from "./state";
import { openTraceEditDialog } from "./TraceEditDialog";
import { openWaveSettingsDialog, resetTraceColors, setWaveSettingsTarget } from "./WaveSettings";
import { updateWavePrefs, wavePrefs, type PlotThemeId } from "./prefs";

/** Modifiers of the key event that triggered a command (arrow keys: 1/10/100 samples). */
function keyMods(): { shift: boolean; ctrl: boolean } {
  const ev = (typeof window !== "undefined" ? (window as unknown as { event?: Event }).event : undefined) as KeyboardEvent | undefined;
  if (ev && "shiftKey" in ev) return { shift: ev.shiftKey, ctrl: ev.ctrlKey || ev.metaKey };
  return { shift: false, ctrl: false };
}

export function waveCommands(getActive: () => WaveformController | null): CommandDef[] {
  const plot = () => {
    const d = getActive();
    return d && !d.isOp() ? d : null;
  };
  setWaveSettingsTarget(plot);
  const has = () => plot() !== null;
  const hasTraces = () => !!plot()?.hasTraces();
  const run = (fn: (d: WaveformController) => void) => () => {
    const d = plot();
    if (d) fn(d);
  };
  const activeTraceId = (d: WaveformController): string | null => {
    const s = d.state;
    if (findTrace(s, s.activeTrace)) return s.activeTrace;
    return activePane(s).traces[0]?.id ?? null;
  };
  const withTrace = (fn: (d: WaveformController, id: string) => void) =>
    run((d) => {
      const id = activeTraceId(d);
      if (id) fn(d, id);
      else notify("Plot a trace first", "info");
    });
  // Tool toggles: starting one replaces the current tool.
  const modeRuns = new WeakSet<() => void>();
  const mode = (m: WaveformController["mode"]) => {
    const fn = run((d) => d.setMode(d.mode === m ? "normal" : m));
    modeRuns.add(fn);
    return fn;
  };
  const inMode = (m: WaveformController["mode"]) => () => plot()?.mode === m;
  /** Commands that work inside a tool without ending it. */
  const keepsMode = new Set(["wave.escape", "wave.undo", "wave.redo"]);

  const cmd = (
    id: string,
    title: string,
    category: string,
    icon: CommandDef["icon"],
    runFn: () => void | Promise<void>,
    extra: Partial<CommandDef> = {},
  ): CommandDef => ({
    id,
    title,
    category,
    context: "waveform",
    icon,
    // Any other command ends the current tool first (no Esc needed).
    run:
      modeRuns.has(runFn) || keepsMode.has(id)
        ? runFn
        : () => {
            plot()?.endMode();
            return runFn();
          },
    enabled: has,
    ...extra,
  });

  return [
    // ---- View
    cmd("wave.zoomFit", "Zoom to Fit", "View", Maximize, run((d) => d.zoomFit()), { keywords: "extents autorange fit all" }),
    cmd("wave.zoomArea", "Zoom Area", "View", ZoomIn, mode("zoomArea"), { checked: inMode("zoomArea"), keywords: "box rectangle" }),
    cmd("wave.zoomBack", "Zoom Back", "View", ZoomOut, run((d) => d.zoomBack()), { keywords: "zoom out previous" }),
    cmd("wave.autorangeY", "Autorange Y Axis", "View", MoveVertical, run((d) => d.autorangeY()), { keywords: "vertical autoscale" }),
    cmd("wave.autorange", "Autoranging", "View", TrendingUp, run((d) => d.toggleAutorange()), {
      checked: () => !!plot()?.state.autorange,
      keywords: "auto range y on zoom pan",
    }),
    cmd("wave.pan", "Pan", "View", Hand, mode("pan"), { checked: inMode("pan"), keywords: "scroll drag move view" }),
    cmd("wave.recenter", "Recenter on Cursor", "View", LocateFixed, run((d) => d.recenter()), { enabled: () => !!plot()?.hasCursors(), keywords: "center cursor" }),
    cmd("wave.redraw", "Redraw", "View", RefreshCw, run((d) => d.repaint.emit())),
    cmd("wave.escape", "Cancel Mode", "View", X, run((d) => d.escape()), { hidden: true }),
    cmd("wave.fft", "FFT…", "View", AudioWaveform, run((d) => void openFftDialog(d)), {
      enabled: () => plot()?.ds.analysis === "tran" && hasTraces(),
      keywords: "spectrum fourier frequency window",
    }),
    cmd("wave.logAxes", "Logarithmic X Axis", "View", ChartSpline, run((d) => d.toggleLogX()), {
      checked: () => !!plot()?.xLog(),
      keywords: "log scale decade horizontal",
    }),
    cmd("wave.axisX", "Horizontal Axis…", "View", Ruler, run((d) => void openXAxisDialog(d, d.state.activePane)), { keywords: "x axis limits quantity plotted parametric log" }),
    cmd("wave.axisY", "Left Vertical Axis…", "View", Ruler, run((d) => void openYAxisDialog(d, d.state.activePane, 0)), { keywords: "y axis limits magnitude log db" }),
    cmd("wave.axisY2", "Right Vertical Axis…", "View", Ruler, run((d) => void openYAxisDialog(d, d.state.activePane, 1)), { keywords: "phase group delay axis" }),
    cmd("wave.eye", "Eye Diagram…", "View", Eye, run((d) => void openEyeDialog(d)), {
      enabled: () => plot()?.ds.analysis === "tran",
      checked: () => !!plot()?.state.eye,
      keywords: "baud unit interval jitter",
    }),
    cmd("wave.pauseLive", "Pause Plot Updates", "View", Pause, run((d) => d.setLivePaused(!d.livePaused)), {
      enabled: () => !!plot()?.live,
      checked: () => !!plot()?.livePaused,
      keywords: "marching freeze live",
    }),
    cmd(
      "wave.restart",
      "Restart Simulation",
      "View",
      RotateCw,
      () => {
        if (getCommand("sim.run")) void executeCommand("sim.run");
      },
      { enabled: () => has() && !!getCommand("sim.run"), keywords: "rerun run again reset t=0" },
    ),

    // ---- Plot Settings
    cmd("wave.addTrace", "Add Traces…", "Plot Settings", ListPlus, run((d) => void openAddTraceDialog(d)), { keywords: "plot signal variable expression" }),
    cmd("wave.visibleTraces", "Visible Traces…", "Plot Settings", ListChecks, run((d) => void openAddTraceDialog(d, "visible")), { keywords: "show hide traces" }),
    cmd("wave.deleteMode", "Delete Traces", "Plot Settings", Eraser, mode("delete"), { checked: inMode("delete"), keywords: "remove trace" }),
    cmd("wave.selectSteps", "Select Steps…", "Plot Settings", Layers, run((d) => void openSelectStepsDialog(d)), {
      enabled: () => !!plot()?.isStepped(),
      keywords: "step runs",
    }),
    cmd("wave.annotateSteps", "Annotate Steps", "Plot Settings", Tag, run((d) => d.toggleAnnotateSteps()), {
      enabled: () => !!plot()?.isStepped(),
      checked: () => !!plot()?.state.annotateSteps,
      keywords: "step legend runs",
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
    cmd("wave.openPlt", "Open Plot Settings File…", "Plot Settings", FolderOpen, run((d) => void openPltCommand(d)), { keywords: "plt load" }),
    cmd("wave.savePlt", "Save Plot Settings As…", "Plot Settings", Save, run((d) => void savePltCommand(d)), { keywords: "plt store" }),
    cmd("wave.reloadPlt", "Reload Plot Settings File", "Plot Settings", RotateCcw, run((d) => void loadPlt(d, d.pltPath ?? d.defaultPltPath()))),
    cmd("wave.exportCsv", "Export Data as Text…", "Plot Settings", FileSpreadsheet, run((d) => void openExportDataDialog(d)), {
      keywords: "csv export text data steps polar cartesian",
    }),
    cmd("wave.exportPng", "Export Image (PNG)…", "Plot Settings", FileImage, run((d) => void openExportImageDialog(d, "png")), { keywords: "picture bitmap save plot" }),
    cmd("wave.exportSvg", "Export Image (SVG)…", "Plot Settings", Image, run((d) => void openExportImageDialog(d, "svg")), { keywords: "vector picture save plot" }),
    cmd("wave.exportPdf", "Export Image (PDF)…", "Plot Settings", FileDown, run((d) => void openExportImageDialog(d, "pdf")), { keywords: "vector document save plot publication" }),
    cmd("wave.exportImage", "Export Plot Image…", "Plot Settings", FileImage, run((d) => void openExportImageDialog(d, "png")), {
      keywords: "png svg pdf dpi picture save plot publication",
    }),
    ...(
      [
        ["app", "TurboSpice Plot Style", Palette, "app theme default"],
        ["classic", "Classic Plot Style", Monitor, "black ltspice screenshot look"],
        ["publication", "Publication Plot Style", BookOpenText, "white paper figure print journal"],
      ] as [PlotThemeId, string, CommandDef["icon"], string][]
    ).map(([id, title, icon, kw]) =>
      cmd(`wave.plotTheme.${id}`, title, "Plot Settings", icon, () => updateWavePrefs({ plotTheme: id }), {
        enabled: () => true,
        checked: () => wavePrefs.get().plotTheme === id,
        keywords: `theme look colours ${kw}`,
      }),
    ),
    cmd("wave.autoPlotLabelled", "Plot Labelled Nets After a Run", "Plot Settings", Sparkles, () => updateWavePrefs({ autoPlot: wavePrefs.get().autoPlot === "labelled" ? "none" : "labelled" }), {
      enabled: () => true,
      checked: () => wavePrefs.get().autoPlot === "labelled",
      keywords: "auto plot default traces empty",
    }),
    cmd(
      "wave.copyImage",
      "Copy Plot Image",
      "Plot Settings",
      ClipboardCopy,
      run(
        (d) =>
          void copyPlotImage(d).then(
            () => notify("Plot copied to the clipboard", "success", 1500),
            (e: unknown) => notify(`Couldn't copy: ${e instanceof Error ? e.message : String(e)}`, "error"),
          ),
      ),
      { keywords: "clipboard bitmap picture" },
    ),
    cmd("wave.settings", "Waveform Settings…", "Plot Settings", Settings2, () => void openWaveSettingsDialog(plot()), {
      enabled: () => true,
      keywords: "trace width grid contrast background palette radians plot.defs",
    }),
    cmd("wave.plotDefs", "Edit Plot Defs…", "Plot Settings", ScanLine, () => void openWaveSettingsDialog(plot()), {
      enabled: () => true,
      keywords: "plot.defs user functions .func .param",
    }),
    cmd("wave.resetColors", "Reset Trace Colours", "Plot Settings", PaintBucket, run((d) => resetTraceColors(d)), { enabled: hasTraces }),

    // ---- Traces
    cmd("wave.editTrace", "Edit Expression…", "Traces", Pencil, withTrace((d, id) => void openTraceEditDialog(d, id)), {
      enabled: hasTraces,
      keywords: "trace expression colour color",
    }),
    cmd("wave.integrate", "Integrate (Average, RMS)", "Traces", Sigma, withTrace((d, id) => void d.integrate(id)), {
      enabled: hasTraces,
      keywords: "average rms bandwidth noise integrate",
    }),
    cmd("wave.crossProbe", "Highlight in Schematic", "Traces", Highlighter, withTrace((d, id) => d.requestCrossProbe(id)), {
      enabled: hasTraces,
      keywords: "cross probe net highlight",
    }),

    // ---- Cursors
    cmd("wave.placeCursor", "Place Cursor on Active Trace", "Cursors", Crosshair, run((d) => d.placeCursor()), { enabled: hasTraces }),
    cmd("wave.minMaxCursors", "Min/Max Cursors", "Cursors", ChevronsUpDown, mode("minmax"), {
      enabled: () => !!plot()?.hasTraces(),
      checked: inMode("minmax"),
      keywords: "peak to peak minimum maximum range extreme pk-pk",
    }),
    cmd("wave.clearCursors", "Clear All Cursors", "Cursors", Trash, run((d) => d.clearCursors()), { enabled: () => !!plot()?.hasCursors() }),
    cmd("wave.labelCursor", "Label Cursor Position", "Cursors", Tag, run((d) => d.labelCursor()), { enabled: () => !!plot()?.hasCursors() }),
    cmd("wave.cursorLeft", "Cursor Left", "Cursors", ArrowLeft, run((d) => d.arrowKey("left", keyMods())), { keywords: "move cursor previous sample pan" }),
    cmd("wave.cursorRight", "Cursor Right", "Cursors", ArrowRight, run((d) => d.arrowKey("right", keyMods())), { keywords: "move cursor next sample pan" }),
    cmd("wave.cursorUp", "Cursor to Next Step/Trace", "Cursors", ArrowUp, run((d) => d.arrowKey("up", keyMods())), { keywords: "step run trace" }),
    cmd("wave.cursorDown", "Cursor to Previous Step/Trace", "Cursors", ArrowDown, run((d) => d.arrowKey("down", keyMods())), { keywords: "step run trace" }),

    // ---- Annotations
    cmd("wave.placeText", "Place Text", "Annotations", Type, mode("text"), { checked: inMode("text") }),
    cmd("wave.drawLine", "Draw Line", "Annotations", PenLine, mode("line"), { checked: inMode("line") }),
    cmd("wave.drawArrow", "Draw Arrow", "Annotations", MoveRight, mode("arrow"), { checked: inMode("arrow") }),
    cmd("wave.drawBox", "Draw Box", "Annotations", Square, mode("box"), { checked: inMode("box") }),
    cmd("wave.drawEllipse", "Draw Ellipse", "Annotations", Circle, mode("ellipse"), { checked: inMode("ellipse") }),
    cmd("wave.duplicate", "Duplicate Annotation", "Annotations", Copy, mode("duplicate"), { checked: inMode("duplicate") }),
    cmd("wave.move", "Move Annotation", "Annotations", Move, mode("move"), { checked: inMode("move") }),
    cmd("wave.stretch", "Stretch Annotation", "Annotations", MoveDiagonal, mode("stretch"), { checked: inMode("stretch") }),
    cmd(
      "wave.margins",
      "Gain and Phase Margins",
      "Annotations",
      Ruler,
      run((d) => {
        const err = d.marginMarkers();
        if (err) notify(err, "info");
      }),
      { enabled: () => !!plot()?.ds.complex && hasTraces(), keywords: "stability loop gain phase margin bode" },
    ),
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

const PLT_FILTERS = [{ name: "LTspice plot settings", extensions: ["plt"] }];

async function loadPlt(d: WaveformController, path: string | null): Promise<void> {
  if (!path) return;
  try {
    if (!(await d.loadPlotSettings(path))) {
      notify(`${basename(path)} has no settings for this analysis`, "warn");
      return;
    }
    if (d.missingTraces.length) notify(`Not in this dataset: ${d.missingTraces.join(", ")}`, "warn");
    else notify(`Applied ${basename(path)}`, "success", 1800);
  } catch (e) {
    notify(`Couldn't read ${basename(path)}: ${e instanceof Error ? e.message : String(e)}`, "error");
  }
}

async function openPltCommand(d: WaveformController): Promise<void> {
  const paths = await bridge.openDialog({ title: "Open plot settings", filters: PLT_FILTERS, defaultPath: d.pltPath ?? d.defaultPltPath() ?? undefined });
  if (paths?.[0]) await loadPlt(d, paths[0]);
}

async function savePltCommand(d: WaveformController): Promise<void> {
  const path = await bridge.saveDialog({ title: "Save plot settings as", filters: PLT_FILTERS, defaultPath: d.pltPath ?? d.defaultPltPath() ?? "plot.plt" });
  if (!path) return;
  try {
    await d.savePlotSettings(path);
    notify(`Saved ${basename(path)}`, "success", 1800);
  } catch (e) {
    notify(`Couldn't save ${basename(path)}: ${e instanceof Error ? e.message : String(e)}`, "error");
  }
}
