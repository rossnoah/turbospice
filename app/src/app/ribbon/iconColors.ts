/**
 * Office-style semantic icon colors: Run is green, Stop and Delete red,
 * Undo blue, Save purple… Each command maps to a color, and whether the
 * icon's closed shapes get a light tint of it (duotone). Pure module.
 */
export const PALETTE = {
  blue: "#2b7cd3",
  navy: "#1f4e99",
  green: "#107c10",
  red: "#d13438",
  orange: "#ca5010",
  tan: "#a0703c",
  purple: "#8764b8",
  teal: "#038387",
  gold: "#b58900",
  pink: "#b4009e",
  gray: "#5f6b7a",
} as const;

type Hue = keyof typeof PALETTE;

/** By the part after the dot (`sch.wire` → `wire`); full ids win. */
const BY_NAME: Record<string, [Hue, boolean]> = {
  run: ["green", true],
  stop: ["red", true],
  undo: ["blue", false],
  redo: ["blue", false],
  save: ["purple", true],
  saveAs: ["purple", true],
  open: ["gold", true],
  new: ["blue", true],
  newNetlist: ["blue", true],
  newSymbol: ["purple", true],
  example: ["teal", true],
  duplicate: ["blue", true],
  delete: ["red", true],
  deleteMode: ["red", true],
  deletePane: ["red", true],
  clearCursors: ["red", true],
  move: ["navy", false],
  drag: ["navy", false],
  stretch: ["navy", false],
  rotate: ["teal", false],
  mirror: ["teal", false],
  wire: ["navy", false],
  component: ["purple", true],
  netname: ["gold", true],
  labelCursor: ["gold", true],
  opLabel: ["teal", true],
  comment: ["gray", false],
  text: ["gray", false],
  configureAnalysis: ["teal", true],
  step: ["orange", false],
  netlist: ["navy", true],
  log: ["gray", true],
  panelLog: ["gray", true],
  panelMeas: ["orange", true],
  panelOp: ["teal", true],
  panelNetlist: ["navy", true],
  zoomFit: ["blue", false],
  zoomArea: ["blue", true],
  zoomBack: ["blue", true],
  autorangeY: ["blue", false],
  grid: ["gray", true],
  unconnPins: ["orange", true],
  anchors: ["gray", false],
  problems: ["gold", true],
  toggleTheme: ["purple", true],
  ribbon: ["gray", true],
  classicToolbar: ["gray", true],
  settings: ["gray", true],
  keymap: ["gray", true],
  commandPalette: ["navy", true],
  addTrace: ["green", true],
  selectSteps: ["orange", true],
  placeCursor: ["orange", true],
  addPaneAbove: ["blue", true],
  addPaneBelow: ["blue", true],
  syncX: ["teal", false],
  fft: ["purple", false],
  logAxes: ["teal", false],
  manualLimits: ["gray", true],
  exportCsv: ["green", true],
  savePlt: ["purple", true],
  openPlt: ["gold", true],
  markPoints: ["orange", true],
  componentsPanel: ["blue", true],
  propertiesPanel: ["blue", true],
  bottomPanel: ["blue", true],
  resetLayout: ["gray", true],
  tileH: ["blue", true],
  tileV: ["blue", true],
  cascade: ["blue", true],
  useExternal: ["orange", true],
  addPin: ["red", true],
  attributes: ["gold", true],
  attrWindow: ["gold", true],
  pinTable: ["navy", true],
  openSheet: ["navy", true],
  openSheetSymbol: ["purple", true],
  drawLine: ["gray", false],
  drawRect: ["gray", true],
  drawCircle: ["gray", true],
  drawArc: ["gray", false],
  find: ["navy", true],
  gotoLine: ["navy", false],
};

/** The second hue used to fill a glyph's closed shapes (a two-colour icon, not a tint). */
const ACCENT: Record<Hue, string> = {
  blue: "#f2c14e",
  navy: "#7fb2ea",
  green: "#9be29f",
  red: "#ffb38a",
  orange: "#f8d77e",
  tan: "#f2c14e",
  purple: "#f2c14e",
  teal: "#bfe9a0",
  gold: "#7fb2ea",
  pink: "#f8d77e",
  gray: "#7fb2ea",
};

export interface IconStyle {
  color: string;
  /** Fill colour for closed shapes (a contrasting second hue). */
  accent: string;
  /** Tint closed shapes with the color (duotone). */
  fill: boolean;
}

export function iconStyle(command: string): IconStyle {
  const name = command.slice(command.indexOf(".") + 1);
  const hit = BY_NAME[name];
  return hit ? { color: PALETTE[hit[0]], accent: ACCENT[hit[0]], fill: hit[1] } : { color: PALETTE.navy, accent: ACCENT.navy, fill: true };
}
