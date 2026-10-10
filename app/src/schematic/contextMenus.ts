/**
 * Right-click menus on the schematic canvas (P0-04): the canvas and wire
 * menus (matching the LTspice equivalents) plus the part,
 * text and label menus an Office user expects. `contextMenuFor` is exported for the shell (Edit menu
 * routing) and for tests; the controller opens it through ui/contextMenu.
 */
import {
  ArrowDownUp,
  Crosshair,
  Eraser,
  FileSymlink,
  Highlighter,
  ListTree,
  Locate,
  MoveDiagonal,
  PencilLine,
  Pin,
  Plug,
  Repeat2,
  Tag,
  TextCursor,
  Thermometer,
  Trash2,
  Type,
} from "lucide-react";
import { getAttr, type Point } from "../model/schematic";
import type { ContextItem } from "../ui/contextMenu";
import type { SchematicController } from "./controller";
import type { Hit } from "./hit";
import { currentExpr, powerExpr } from "./probe";
import { schematicClipboard } from "./clipboard";

const sep: ContextItem = { separator: true };

/** Place ▸, Edit ▸, Draw ▸, View ▸ and Hierarchy ▸ submenus of the empty-space menu. */
function emptySpace(doc: SchematicController, at: Point): ContextItem[] {
  return [
    { command: "sch.configureAnalysis", label: "Configure Analysis…" },
    { command: "sim.run", label: "Run" },
    { command: "sim.stop", label: "Stop" },
    sep,
    ...(schematicClipboard.get() ? [{ command: "sch.paste", label: "Paste Here", run: () => doc.paste(at) } as ContextItem, sep] : []),
    {
      submenu: "Place",
      iconCommand: "sch.component",
      items: [
        { command: "sch.wire", label: "Wire" },
        { command: "sch.component", label: "Component…" },
        { command: "sch.resistor", label: "Resistor" },
        { command: "sch.capacitor", label: "Capacitor" },
        { command: "sch.inductor", label: "Inductor" },
        { command: "sch.diode", label: "Diode" },
        sep,
        { command: "sch.ground", label: "Ground" },
        { command: "sch.netname", label: "Net Label…" },
        { command: "sch.busTap", label: "Bus Tap" },
        sep,
        { command: "sch.directive", label: "SPICE Directive…" },
        { command: "sch.comment", label: "Comment Text…" },
        { command: "sch.opLabel", label: ".op Data Label" },
      ],
    },
    {
      submenu: "Edit",
      iconCommand: "sch.move",
      items: [
        { command: "sch.move", label: "Move" },
        { command: "sch.drag", label: "Stretch" },
        { command: "sch.delete", label: "Delete" },
        { command: "sch.duplicate", label: "Duplicate" },
        { command: "sch.paste", label: "Paste" },
        sep,
        { command: "sch.selectAll", label: "Select All" },
        sep,
        { command: "sch.undo", label: "Undo" },
        { command: "sch.redo", label: "Redo" },
      ],
    },
    {
      submenu: "Draw",
      iconCommand: "sch.drawRect",
      items: [
        { command: "sch.drawLine", label: "Line" },
        { command: "sch.drawRect", label: "Rectangle" },
        { command: "sch.drawCircle", label: "Ellipse" },
        { command: "sch.drawArc", label: "Arc" },
      ],
    },
    {
      submenu: "View",
      iconCommand: "sch.zoomFit",
      items: [
        { command: "sch.zoomFit", label: "Zoom to Fit" },
        { label: "Recenter Here", icon: Locate, iconCommand: "sch.zoomFit", run: () => doc.recenterAt(at) },
        { command: "sch.zoomBack", label: "Zoom Back" },
        sep,
        { command: "sch.grid", label: "Show Grid" },
        { command: "sch.unconnPins", label: "Mark Unconnected Pins" },
        { command: "sch.anchors", label: "Mark Text Anchors" },
        { command: "sch.showHiddenText" },
        { command: "sch.opLabels" },
        sep,
        { command: "view.netlist", label: "View SPICE Netlist" },
        { command: "view.log", label: "View SPICE Log" },
      ],
    },
    { submenu: "Hierarchy", iconCommand: "sch.openSheetSymbol", items: [{ command: "sch.openSheetSymbol", label: "Open This Sheet's Symbol" }] },
    sep,
    { command: "edit.find", label: "Find…" },
    { command: "sch.draftingOptions", label: "Drafting Options…" },
  ];
}

/** The wire menu: right-click on a wire. */
function wireMenu(doc: SchematicController, hit: Hit, at: Point): ContextItem[] {
  const net = doc.netMap()?.itemNet.get(hit.id) ?? null;
  const ref = doc.editor.probeReference();
  const probing = doc.probing();
  return [
    { label: "Highlight Net", icon: Highlighter, iconCommand: "sch.opLabel", bold: true, run: () => doc.highlightNet(hit.id) },
    { label: "Label Net…", icon: Tag, iconCommand: "sch.netname", run: () => void doc.labelNetOf(hit.id) },
    ref && ref === net
      ? { label: "Clear Probe Reference", icon: Crosshair, iconCommand: "sch.delete", run: () => doc.editor.setProbeReference(null) }
      : {
          label: "Set as Probe Reference",
          icon: Crosshair,
          iconCommand: "sch.step",
          disabled: !net,
          description: "Voltage probes plot against this net instead of ground",
          run: () => net && doc.editor.setProbeReference(net),
        },
    { label: "Place .op Data Label", icon: Pin, iconCommand: "sch.opLabel", run: () => doc.placeOpLabelAt(hit.id, at) },
    ...(probing && net ? [{ label: `Plot V(${net})`, icon: Plug, iconCommand: "sim.run", run: () => doc.probe(`V(${net})`) } as ContextItem] : []),
    sep,
    { command: "sch.drag", label: "Stretch" },
    { label: "Delete Wire", icon: Eraser, iconCommand: "sch.delete", run: () => doc.deleteItem(hit.id) },
    { label: "Delete Net", icon: Trash2, iconCommand: "sch.delete", description: "Remove every wire and label of this net", run: () => doc.editor.deleteNet(hit.id) },
  ];
}

/** Common verbs on a selection (one or more items). */
function verbs(): ContextItem[] {
  return [
    { command: "sch.rotate" },
    { command: "sch.mirror" },
    sep,
    { command: "sch.move" },
    { command: "sch.drag", label: "Stretch" },
    { command: "sch.duplicate" },
    sep,
    { command: "sch.cut" },
    { command: "sch.copy" },
    { command: "sch.delete" },
  ];
}

function partMenu(doc: SchematicController, hit: Hit): ContextItem[] {
  const inst = doc.schematic.symbols.find((s) => s.id === hit.id);
  if (!inst) return [];
  const def = doc.symbols.get(inst.name);
  const name = getAttr(inst.attrs, "InstName") ?? "";
  const nets = doc.probing() ? doc.probeNets() : null;
  const element = nets?.elements.get(inst.id);
  const pinNames = nets?.pinNames.get(inst.id) ?? [];
  const cur = element ? currentExpr(element, name, pinNames, 0) : null;
  const pow = element ? powerExpr(element, name, pinNames, nets?.pinNets.get(inst.id) ?? []) : null;
  const isBlock = def?.type === "BLOCK";
  const symFile = def?.source && !def.source.startsWith("builtin:") ? def.source : null;
  const attrItems: ContextItem[] =
    hit.part === "attr" && hit.attrId !== undefined
      ? [
          { label: "Edit This Text…", icon: Type, iconCommand: "sch.comment", run: () => doc.editSymbol(inst.id, false, hit.attrId) },
          { label: "Edit In Place", icon: TextCursor, iconCommand: "sch.comment", run: () => doc.inlineEditAttr(inst.id, hit.attrId!) },
          { label: "Move Text", icon: MoveDiagonal, iconCommand: "sch.move", run: () => doc.editor.startMoveWindow(inst.id, hit.attrId!) },
          sep,
        ]
      : [];
  return [
    ...attrItems,
    { command: "sch.editSelection", label: "Edit Properties…", bold: hit.part !== "attr" },
    { command: "sch.editAllAttributes", label: "All Attributes…" },
    { command: "sch.attrWindow", label: "Show Attribute…" },
    ...(isBlock ? [{ label: "Open Sheet", icon: ListTree, iconCommand: "sch.openSheetSymbol", run: () => void doc.openBlock(inst.id) } as ContextItem] : []),
    ...(symFile ? [{ label: "Open Symbol", icon: FileSymlink, iconCommand: "sch.openSheetSymbol", run: () => void doc.openSymbolFile(symFile) } as ContextItem] : []),
    sep,
    ...verbs(),
    ...(cur || pow
      ? [
          sep,
          ...(cur ? [{ label: `Plot ${cur}`, icon: Plug, iconCommand: "sim.run", run: () => doc.probe(cur) } as ContextItem] : []),
          ...(pow ? [{ label: "Plot Power", icon: Thermometer, iconCommand: "sch.delete", run: () => doc.probe(pow) } as ContextItem] : []),
        ]
      : []),
    sep,
    { label: `Copy Name${name ? ` (${name})` : ""}`, icon: Repeat2, iconCommand: "sch.duplicate", disabled: !name, run: () => void navigator.clipboard?.writeText(name).catch(() => undefined) },
  ];
}

function textMenu(doc: SchematicController, hit: Hit): ContextItem[] {
  const t = doc.schematic.texts.find((x) => x.id === hit.id);
  if (!t) return [];
  return [
    { command: "sch.editSelection", label: t.kind === "directive" ? "Edit Directive…" : "Edit Text…", bold: true },
    {
      label: t.kind === "directive" ? "Convert to Comment" : "Convert to SPICE Directive",
      icon: ArrowDownUp,
      iconCommand: "sch.directive",
      run: () => doc.toggleTextKind(t.id),
    },
    sep,
    ...verbs(),
  ];
}

function flagMenu(doc: SchematicController, hit: Hit): ContextItem[] {
  const f = doc.schematic.flags.find((x) => x.id === hit.id);
  if (!f) return [];
  return [
    { command: "sch.editSelection", label: f.name === "0" ? "Change to Label…" : "Edit Label…", bold: true },
    { label: "Highlight Net", icon: Highlighter, iconCommand: "sch.opLabel", run: () => doc.highlightNet(f.id) },
    { label: "Delete Net", icon: Trash2, iconCommand: "sch.delete", run: () => doc.editor.deleteNet(f.id) },
    sep,
    ...verbs(),
  ];
}

/**
 * The menu for a right-click: on empty space, a wire, a part (or one of its
 * attribute texts), a text or directive, or a net label. A right-click on an
 * item that's part of a multi-selection shows the selection verbs.
 */
export function contextMenuFor(doc: SchematicController, hit: Hit | null, at: Point): ContextItem[] {
  if (!hit) return emptySpace(doc, at);
  const selected = doc.editor.selectedIds();
  if (selected.size > 1 && selected.has(hit.id)) return [{ label: `${selected.size} items selected`, icon: PencilLine, disabled: true, run: () => undefined }, sep, ...verbs()];
  switch (hit.kind) {
    case "wire":
      return wireMenu(doc, hit, at);
    case "symbol":
      return partMenu(doc, hit);
    case "text":
      return textMenu(doc, hit);
    case "flag":
      return flagMenu(doc, hit);
    default:
      return verbs();
  }
}
