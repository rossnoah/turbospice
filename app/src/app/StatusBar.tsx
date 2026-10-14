import { Bot, Grid3x3, Keyboard, MousePointer2, Move3d, Search, SquareDashedMousePointer } from "lucide-react";
import { agentConnections } from "./agent";
import { useSyncExternalStore, type JSX, type ReactNode } from "react";
import { profileInfo } from "../commands/presets";
import { CONTEXT_LABELS } from "../commands/registry";
import { SchematicController } from "../schematic/controller";
import { describeHit } from "../schematic/hit";
import { ProblemsIndicator } from "../schematic/ProblemsPanel";
import { ModeHint } from "../schematic/ViewChrome";
import { settings } from "../settings/settings";
import { useEmitter, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";
import { SimStatusSegment } from "./simStatus";
import { keymapMenu, openDocMenu, openStatusMenu, statusMenuOpen } from "./statusMenus";

/** A status item that pops up a menu (shown pressed while it's open). */
function MenuItem(props: { id: string; title: string; className?: string; onOpen: (el: HTMLElement) => void; children: ReactNode }): JSX.Element {
  const open = useStore(statusMenuOpen) === props.id;
  return (
    <span
      className={`ts-status-item link${props.className ? ` ${props.className}` : ""}${open ? " menu-open" : ""}`}
      title={props.title}
      aria-haspopup="menu"
      onClick={(e) => props.onOpen(e.currentTarget)}
    >
      {props.children}
    </span>
  );
}

/** "No selection", "R1 selected", "3 selected". */
function selectionLabel(doc: SchematicController): string {
  const hits = doc.editor.selectedHits();
  if (!hits.length) return "No selection";
  if (hits.length > 1) return `${hits.length} selected`;
  return `${doc.kind === "symbol" ? hits[0].kind : describeHit(doc.scene(), hits[0])} selected`;
}

function SchematicStatus({ doc }: { doc: SchematicController }) {
  const s = useStore(settings);
  const menuOpen = useStore(statusMenuOpen);
  const zoom = useSyncExternalStore(doc.repaintRequested.subscribe, () => Math.round(doc.view.scale * 100));
  const info = doc.editor.modeInfo();
  const c = doc.editor.cursorPoint();
  const open = (id: Parameters<typeof openDocMenu>[0]) => (el: HTMLElement) => openDocMenu(id, doc, el);
  return (
    <>
      <MenuItem id="tool" className={`mode${info.kind !== "none" ? " active" : ""}`} title="Current tool: click for tools" onOpen={open("tool")}>
        <MousePointer2 size={12} /> {info.kind === "none" ? "Select" : info.label}
      </MenuItem>
      <MenuItem id="coords" className="mono coords" title="Cursor position (schematic units): click to copy it or go to a position" onOpen={open("coords")}>
        <Move3d size={12} /> {c ? `${c.x}, ${c.y}` : "—"}
      </MenuItem>
      <ModeHint doc={doc} />
      <MenuItem id="selection" title="Selection: click for what you can do with it" onOpen={open("selection")}>
        <SquareDashedMousePointer size={12} /> {selectionLabel(doc)}
      </MenuItem>
      <ProblemsIndicator doc={doc} onOpen={open("problems")} menuOpen={menuOpen === "problems"} />
      <MenuItem id="grid" title="Grid and sheet marks: click for options" onOpen={open("grid")}>
        <Grid3x3 size={12} /> Grid {s.showGrid ? "on" : "off"}
      </MenuItem>
      <MenuItem id="zoom" title="Zoom level: click for zoom options" onOpen={open("zoom")}>
        <Search size={12} /> {zoom}%
      </MenuItem>
    </>
  );
}

/** Shown while an agent is attached over MCP (`tspice mcp` working on this app's documents). */
function AgentIndicator() {
  const n = useStore(agentConnections);
  if (n <= 0) return null;
  return (
    <span className="ts-status-item" title={n > 1 ? `${n} agents attached over MCP` : "An agent is attached over MCP"}>
      <Bot size={12} /> Agent connected
    </span>
  );
}

export function StatusBar() {
  useEmitter(workspace.changed);
  const s = useStore(settings);
  const doc = workspace.activeDoc();
  return (
    <div className="ts-statusbar">
      {doc instanceof SchematicController ? (
        <SchematicStatus key={doc.id} doc={doc} />
      ) : (
        <>
          <span className="ts-status-item grow">{doc?.statusText() || (doc ? "" : "Ready")}</span>
          {doc && <span className="ts-status-item">{CONTEXT_LABELS[doc.context]}</span>}
        </>
      )}
      <SimStatusSegment />
      <AgentIndicator />
      <MenuItem id="keymap" title="Keyboard profile: click to switch or customize" onOpen={(el) => openStatusMenu("keymap", el, keymapMenu())}>
        <Keyboard size={13} /> {profileInfo(s.keymapPreset).label} keys
      </MenuItem>
    </div>
  );
}
