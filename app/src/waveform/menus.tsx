/**
 * The waveform viewer's right-click menus: the trace-label menu (Edit
 * Expression, Colour, Attach Cursor, Move to Pane, Integrate, Highlight in
 * Schematic, Delete) and the plot-area menu (Add Traces, Autorange, Zoom,
 * Panes, Grid, Cursors, FFT, Annotate, Export).
 */
import {
  AudioWaveform,
  BetweenHorizontalEnd,
  BetweenHorizontalStart,
  ChartSpline,
  Copy,
  ChevronsUpDown,
  Crosshair,
  Eraser,
  FileSpreadsheet,
  Grid3x3,
  Highlighter,
  Image,
  Layers,
  ListPlus,
  Maximize,
  MoveVertical,
  PanelTopClose,
  PenLine,
  Pencil,
  Ruler,
  Sigma,
  Square,
  Tag,
  Trash2,
  Type,
  ZoomIn,
  ZoomOut,
  ArrowUp,
  ArrowDown,
  Palette,
  Columns2,
  MoveRight,
  Circle,
  Save,
  Binary,
  ListTree,
} from "lucide-react";
import { executeCommand } from "../commands/registry";
import { commandKeyText, platformText } from "../commands/platformText";
import { openAddTraceDialog } from "./AddTraceDialog";
import { openXAxisDialog, openYAxisDialog } from "./AxisDialogs";
import type { WaveformController } from "./controller";
import type { MenuItem } from "./ContextMenu";
import { openFftDialog } from "./FftDialog";
import { digitalFor, RADIXES } from "./logic";
import { plotColors } from "./prefs";
import { findTrace } from "./state";
import { openTraceEditDialog } from "./TraceEditDialog";

/** A waveform command's key in the active profile (the menus follow the user's keys). */
const wk = (command: string) => commandKeyText(command, "waveform") || undefined;

/** Office-style icon colours. */
export const IC = {
  blue: "#2b7cd3",
  green: "#2e9b48",
  red: "#d13438",
  orange: "#e3730b",
  purple: "#8a53c9",
  teal: "#0f9aa6",
  gray: "#6b7685",
  gold: "#c19100",
};

function paletteGrid(doc: WaveformController, traceId: string, close: () => void) {
  const C = plotColors();
  const hit = findTrace(doc.state, traceId);
  return (
    <div className="wv-menu-palette" role="group" aria-label="Trace colour">
      {Array.from({ length: 10 }, (_, i) => (
        <button
          key={i}
          className={`wv-menu-color${hit && !hit.trace.rgb && hit.trace.color === i ? " on" : ""}`}
          style={{ background: C.trace(i) }}
          aria-label={`Colour ${i + 1}`}
          onClick={() => {
            close();
            doc.setTraceColor(traceId, i);
          }}
        />
      ))}
    </div>
  );
}

/** Menu for a trace label. */
export function traceMenu(doc: WaveformController, traceId: string): MenuItem[] {
  const s = doc.state;
  const hit = findTrace(s, traceId);
  if (!hit) return [];
  const c0 = s.cursors[0]?.traceId === traceId;
  const c1 = s.cursors[1]?.traceId === traceId;
  const others = s.panes.filter((p) => p.id !== hit.pane.id);
  const C = plotColors();
  // A digital bus: how its values are written, and its bits.
  const bus = doc.paneModel(hit.pane).logic ? digitalFor(doc.ds, doc.runs(hit.pane.id)[0] ?? 0, hit.trace.name) : null;
  const busItems: MenuItem[] =
    bus && bus.width > 1
      ? [
          {
            id: "radix",
            label: "Bus Values",
            icon: Binary,
            iconColor: IC.blue,
            submenu: RADIXES.map((r) => ({ label: r.label, checked: (hit.trace.radix ?? "hex") === r.id, onClick: () => doc.setRadix(traceId, r.id) })),
          },
          { id: "expandBus", label: "Expand Bus Bits", icon: ListTree, iconColor: IC.green, disabled: !bus.bits.length, onClick: () => doc.expandBus(traceId) },
        ]
      : [];
  return [
    { id: "edit", label: "Edit Expression…", icon: Pencil, iconColor: IC.blue, onClick: () => void openTraceEditDialog(doc, traceId) },
    {
      id: "colour",
      label: "Colour",
      icon: Palette,
      iconColor: IC.orange,
      submenu: [
        { render: (close) => paletteGrid(doc, traceId, close) },
        { separator: true },
        { label: "Custom Colour…", swatch: hit.trace.rgb ?? C.trace(hit.trace.color), onClick: () => void openTraceEditDialog(doc, traceId, "colour") },
      ],
    },
    {
      id: "cursor",
      label: "Attach Cursor",
      icon: Crosshair,
      iconColor: IC.gold,
      submenu: [
        { id: "cursor1", label: "1st", checked: c0 && !c1, onClick: () => doc.attachCursor(traceId, 0) },
        { id: "cursor2", label: "2nd", checked: c1 && !c0, onClick: () => doc.attachCursor(traceId, 1) },
        { id: "cursorBoth", label: "1st & 2nd", checked: c0 && c1, onClick: () => doc.attachCursor(traceId, "both") },
        { separator: true },
        { label: "None", disabled: !c0 && !c1, onClick: () => doc.attachCursor(traceId, "none") },
      ],
    },
    {
      id: "move",
      label: "Move to Pane",
      icon: Columns2,
      iconColor: IC.purple,
      submenu: [
        ...others.map((p) => ({
          label: `Pane ${s.panes.indexOf(p) + 1}${p.traces.length ? ` (${p.traces.map((t) => t.name).slice(0, 2).join(", ")}${p.traces.length > 2 ? ", …" : ""})` : " (empty)"}`,
          onClick: () => doc.moveTrace(traceId, p.id),
        })),
        ...(others.length ? [{ separator: true } as MenuItem] : []),
        { label: "New Pane Below", icon: BetweenHorizontalEnd, onClick: () => doc.moveTrace(traceId, "new") },
        { label: "Copy to New Pane", icon: Copy, onClick: () => doc.moveTrace(traceId, "new", true) },
      ],
    },
    ...busItems,
    { separator: true },
    { id: "integrate", label: "Integrate (Average, RMS)", icon: Sigma, iconColor: IC.teal, shortcut: platformText("Ctrl+Click"), onClick: () => void doc.integrate(traceId) },
    { id: "probe", label: "Highlight in Schematic", icon: Highlighter, iconColor: IC.gold, shortcut: platformText("Alt+Click"), onClick: () => doc.requestCrossProbe(traceId) },
    { id: "fft", label: "FFT of This Trace…", icon: AudioWaveform, iconColor: IC.purple, disabled: doc.ds.analysis !== "tran", onClick: () => void openFftDialog(doc, [traceId]) },
    { separator: true },
    { id: "delete", label: "Delete", icon: Trash2, iconColor: IC.red, onClick: () => doc.removeTrace(traceId) },
  ];
}

/** Menu for the plot area of a pane (`at`: data x under the mouse, for Recenter). */
export function paneMenu(doc: WaveformController, paneId: string, at?: number): MenuItem[] {
  const s = doc.state;
  const pane = s.panes.find((p) => p.id === paneId);
  if (!pane) return [];
  const i = s.panes.indexOf(pane);
  const cmd = (id: string) => () => void executeCommand(id);
  return [
    { id: "addTraces", label: "Add Traces…", icon: ListPlus, iconColor: IC.green, shortcut: wk("wave.addTrace"), onClick: () => void openAddTraceDialog(doc) },
    { id: "autorange", label: "Autorange Y", icon: MoveVertical, iconColor: IC.blue, shortcut: wk("wave.autorangeY"), onClick: () => doc.autorangeY() },
    {
      label: "Zoom",
      icon: ZoomIn,
      iconColor: IC.blue,
      submenu: [
        { label: "Zoom to Fit", icon: Maximize, shortcut: wk("wave.zoomFit"), onClick: () => doc.zoomFit() },
        { label: "Zoom Area", icon: ZoomIn, shortcut: wk("wave.zoomArea"), onClick: () => doc.setMode("zoomArea") },
        { label: "Zoom Back", icon: ZoomOut, shortcut: wk("wave.zoomBack"), onClick: () => doc.zoomBack() },
        { label: "Recenter Here", icon: Crosshair, disabled: at === undefined, onClick: () => doc.recenter(at) },
        { separator: true },
        { label: "Autorange on Zoom", checked: s.autorange, onClick: () => doc.toggleAutorange() },
      ],
    },
    {
      label: "Panes",
      icon: Columns2,
      iconColor: IC.purple,
      submenu: [
        { label: "Add Pane Above", icon: BetweenHorizontalStart, shortcut: wk("wave.addPaneAbove"), onClick: () => doc.addPane("above") },
        { label: "Add Pane Below", icon: BetweenHorizontalEnd, shortcut: wk("wave.addPaneBelow"), onClick: () => doc.addPane("below") },
        { label: "Move Pane Up", icon: ArrowUp, shortcut: wk("wave.movePaneUp"), disabled: i === 0, onClick: () => doc.movePane(-1) },
        { label: "Move Pane Down", icon: ArrowDown, shortcut: wk("wave.movePaneDown"), disabled: i === s.panes.length - 1, onClick: () => doc.movePane(1) },
        { separator: true },
        { label: "Delete Pane", icon: PanelTopClose, disabled: s.panes.length === 1 && pane.traces.length === 0, onClick: () => doc.deletePane() },
        { label: "Synchronize X Axes", checked: s.syncX, onClick: () => doc.toggleSyncX() },
      ],
    },
    { label: "Grid", icon: Grid3x3, iconColor: IC.gray, checked: s.grid, shortcut: wk("wave.grid"), onClick: () => doc.toggleGrid() },
    {
      label: "Axes",
      icon: Ruler,
      iconColor: IC.teal,
      submenu: [
        { label: "Horizontal Axis…", onClick: () => void openXAxisDialog(doc, paneId) },
        { label: doc.ds.complex ? "Magnitude Axis…" : "Left Vertical Axis…", onClick: () => void openYAxisDialog(doc, paneId, 0) },
        { label: doc.ds.complex ? "Phase Axis…" : "Right Vertical Axis…", disabled: !doc.ds.complex && !doc.paneModel(pane).axes[1], onClick: () => void openYAxisDialog(doc, paneId, 1) },
        { separator: true },
        { label: "Logarithmic X", checked: doc.xLog(), onClick: () => doc.toggleLogX() },
      ],
    },
    {
      label: "Cursors",
      icon: Crosshair,
      iconColor: IC.gold,
      submenu: [
        { label: "Place Cursor", shortcut: wk("wave.placeCursor"), disabled: !pane.traces.length, onClick: () => doc.placeCursor() },
        { label: "Min/Max Cursors", icon: ChevronsUpDown, shortcut: wk("wave.minMaxCursors"), disabled: !pane.traces.length, onClick: () => doc.setMode("minmax") },
        { label: "Clear Cursors", shortcut: wk("wave.clearCursors"), disabled: !doc.hasCursors(), onClick: () => doc.clearCursors() },
        { label: "Label Cursor Position", icon: Tag, shortcut: wk("wave.labelCursor"), disabled: !doc.hasCursors(), onClick: () => doc.labelCursor() },
      ],
    },
    {
      label: "Annotate",
      icon: PenLine,
      iconColor: IC.orange,
      submenu: [
        { label: "Place Text", icon: Type, shortcut: wk("wave.placeText"), onClick: () => doc.setMode("text") },
        { label: "Draw Line", icon: PenLine, onClick: () => doc.setMode("line") },
        { label: "Draw Arrow", icon: MoveRight, onClick: () => doc.setMode("arrow") },
        { label: "Draw Box", icon: Square, onClick: () => doc.setMode("box") },
        { label: "Draw Ellipse", icon: Circle, onClick: () => doc.setMode("ellipse") },
        { separator: true },
        { label: "Gain/Phase Margins", disabled: !doc.ds.complex, onClick: cmd("wave.margins") },
        { label: "Annotate Steps", icon: Layers, disabled: !doc.isStepped(), checked: s.annotateSteps, onClick: () => doc.toggleAnnotateSteps() },
      ],
    },
    { separator: true },
    { id: "fft", label: "FFT…", icon: AudioWaveform, iconColor: IC.purple, disabled: doc.ds.analysis !== "tran" || !pane.traces.length, onClick: () => void openFftDialog(doc) },
    { label: "Delete Traces", icon: Eraser, iconColor: IC.red, onClick: () => doc.setMode("delete") },
    {
      label: "Export",
      icon: Image,
      iconColor: IC.green,
      submenu: [
        { label: "Data as Text…", icon: FileSpreadsheet, onClick: cmd("wave.exportCsv") },
        { label: "Image (PNG)…", icon: Image, onClick: cmd("wave.exportPng") },
        { label: "Image (SVG)…", icon: ChartSpline, onClick: cmd("wave.exportSvg") },
        { label: "Copy Image", icon: Copy, onClick: cmd("wave.copyImage") },
        { separator: true },
        { label: "Save Plot Settings…", icon: Save, onClick: cmd("wave.savePlt") },
      ],
    },
  ];
}
