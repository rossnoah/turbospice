/** The symbol editor's right-click menu (empty space, default mode), after LTspice's symbol window menu. */
import { showContextMenu, type MenuItemSpec } from "../netlist/ContextMenu";
import type { SymbolController } from "./controller";

export function symbolMenuItems(_c: SymbolController): MenuItemSpec[] {
  return [
    { command: "sym.move", label: "Move" },
    { command: "sym.drag", label: "Stretch" },
    { command: "sym.delete", label: "Delete" },
    { command: "sym.duplicate", label: "Duplicate" },
    { command: "sym.addPin", label: "Add Pin/Port…", bold: true },
    {
      label: "Attributes",
      id: "sym.attributesMenu",
      submenu: [
        { command: "sym.attributes", label: "Edit Attributes…" },
        { command: "sym.attrWindow", label: "Attribute Window…" },
      ],
    },
    {
      label: "View",
      id: "sym.viewMenu",
      submenu: [{ command: "sym.zoomFit", label: "Zoom to Fit" }, { command: "sym.pinTable", label: "Pin Order…" }, { command: "sym.anchors", label: "Anchor Points" }, { command: "sym.grid", label: "Grid" }],
    },
    {
      label: "Draw",
      id: "sym.drawMenu",
      submenu: [
        { command: "sym.drawLine", label: "Line" },
        { command: "sym.drawRect", label: "Rectangle" },
        { command: "sym.drawCircle", label: "Ellipse" },
        { command: "sym.drawArc", label: "Arc" },
        { command: "sym.lineStyle", label: "Line Style…" },
        { command: "sym.text", label: "Text…" },
      ],
    },
    { command: "sym.undo", label: "Undo" },
    { command: "sym.redo", label: "Redo" },
    {
      label: "Hierarchy",
      id: "sym.hierMenu",
      submenu: [
        { command: "sym.openSheet", label: "Open This Symbol's Schematic" },
        { command: "sym.createSheet", label: "Create Schematic for This Symbol" },
      ],
    },
    { separator: true },
    { command: "file.save", label: "Save" },
  ];
}

export function showSymbolMenu(c: SymbolController, x: number, y: number): void {
  showContextMenu(x, y, symbolMenuItems(c), { label: "Symbol editor" });
}
