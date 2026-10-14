/**
 * The phone layout (phone.ts decides when): an app bar (File, the document
 * switcher, Undo/Redo, Run), the document full-bleed, and a bottom tool bar
 * whose buttons follow what you're doing: the editor's main tools, the
 * selection's verbs while something is selected, Done while a tool is on.
 *
 * Everything else the desktop shows around the document lives in sheets:
 * "More" has every ribbon tab, "Panels" every dock panel (Components,
 * Properties, Problems, Log…), and the title opens the list of documents.
 */
import {
  ChevronDown,
  CircuitBoard,
  Command as CommandIcon,
  Cpu,
  Crosshair,
  FileText,
  FlipHorizontal2,
  Home,
  LayoutGrid,
  LineChart,
  ListPlus,
  Loader2,
  Maximize,
  Menu,
  Moon,
  PanelsTopLeft,
  Rows2,
  Pencil,
  Play,
  Redo2,
  RotateCw,
  ScrollText,
  Shapes,
  Spline,
  Square,
  Sun,
  Tag,
  Trash2,
  Undo2,
  X,
  Copy,
  Check,
  ZoomOut,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useRef, useState, type JSX, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { commandRan, commandsChanged, getCommand, isEnabled, type Context } from "../../commands/registry";
import { NetlistController } from "../../netlist";
import { SchematicController } from "../../schematic/controller";
import type { ModeInfo } from "../../schematic/editor";
import { GroundIcon } from "../ribbon/eeIcons";
import { resolvedTheme } from "../../styles/theme";
import { settings } from "../../settings/settings";
import { useEmitter, useStore } from "../../util/store";
import { WaveformController } from "../../waveform";
import type { DocController } from "../../workspace/types";
import { workspace } from "../../workspace/workspace";
import { closeDoc } from "../documents";
import { runDeduped } from "../keyboard";
import { panelLayout, panelRequest } from "../layout/panelLayout";
import { panelsChanged, panelsIn, getPanel, type PanelDef } from "../layout/panelRegistry";
import { Backstage, backstageOpen } from "../ribbon/Backstage";
import { RibbonButtonView } from "../ribbon/Ribbon";
import { activeToolCommand } from "../ribbon/activeTool";
import { ribbonTabs, undoRedoFor, type RibbonTabId } from "../ribbon/ribbonSpec";
import { simState } from "../simulate";
import { WorkspaceView } from "../WorkspaceView";
import { closePhoneSheet, openPhoneSheet, phoneSheet, phoneSplit } from "./phone";
import { Sheet } from "./Sheet";
import "./phone.css";
import "./surfaces.css";

// ---------------------------------------------------------------- helpers

/** The schematic or symbol editor in front, if that's what's showing. */
function activeSchematic(): SchematicController | null {
  const d = workspace.activeDoc();
  return d instanceof SchematicController ? d : null;
}

/** Re-render when the active editor's mode or selection changes (not on every repaint). */
function useModeInfo(doc: SchematicController | null): ModeInfo | null {
  const key = (d: SchematicController | null) => {
    if (!d) return "";
    const m = d.editor.modeInfo();
    return `${m.kind}|${m.label}|${m.floating}|${m.started}|${m.selected ?? 0}|${m.placeName ?? ""}`;
  };
  const [, setKey] = useState(() => key(doc));
  useEffect(() => {
    if (!doc) return;
    const update = () => setKey(key(doc));
    update();
    const a = doc.changed.subscribe(update);
    const b = doc.repaintRequested.subscribe(update);
    return () => {
      a();
      b();
    };
  }, [doc]);
  return doc ? doc.editor.modeInfo() : null;
}

function docIcon(d: DocController, size = 16): JSX.Element {
  if (d.kind === "symbol") return <Shapes size={size} />;
  if (d instanceof SchematicController) return <CircuitBoard size={size} />;
  if (d instanceof WaveformController) return <LineChart size={size} />;
  if (d instanceof NetlistController && d.readOnly) return <ScrollText size={size} />;
  return <FileText size={size} />;
}

// ---------------------------------------------------------------- app bar

function RunButton(): JSX.Element {
  const sim = useStore(simState);
  useEmitter(commandsChanged);
  const running = sim.running;
  const cmd = running ? "sim.stop" : "sim.run";
  const enabled = !!getCommand(cmd) && isEnabled(cmd);
  return (
    <button className={`ph-run${running ? " running" : ""}`} disabled={!enabled} onClick={() => runDeduped(cmd)} aria-label={running ? "Stop the simulation" : "Run the simulation"} data-command={cmd}>
      {running ? <Square size={14} fill="currentColor" /> : <Play size={16} fill="currentColor" />}
      <span>{running ? (sim.progress != null ? `${Math.round(sim.progress * 100)}%` : "Stop") : "Run"}</span>
      {running && <Loader2 size={14} className="spin ph-run-spin" aria-hidden />}
    </button>
  );
}

function AppBar(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(commandRan);
  useEmitter(commandsChanged);
  useStore(settings);
  const doc = workspace.activeDoc();
  const ctx = doc?.context ?? null;
  const [undo, redo] = undoRedoFor(ctx);
  const count = workspace.allDocs().length;
  const dark = resolvedTheme() === "dark";
  const icon = (id: string, Icon: LucideIcon, label: string) => (
    <button className="ph-icon-btn" disabled={!getCommand(id) || !isEnabled(id)} onClick={() => runDeduped(id)} aria-label={label} data-command={id}>
      <Icon size={20} />
    </button>
  );
  return (
    <header className="ph-appbar">
      <button className="ph-icon-btn" onClick={() => backstageOpen.set(true)} aria-label="File menu" aria-haspopup="dialog">
        <Menu size={21} />
      </button>
      {doc ? (
        <button className="ph-title" onClick={() => openPhoneSheet({ kind: "docs" })} aria-label={`${doc.title()}: switch document`} aria-haspopup="dialog">
          <span className="ph-title-text">
            {doc.isDirty() && <span className="ph-dirty" aria-label="Edited" />}
            {doc.title()}
          </span>
          {count > 1 && <span className="ph-count">{count}</span>}
          <ChevronDown size={15} className="ph-title-chev" />
        </button>
      ) : (
        <div className="ph-title ph-brand">
          <span className="ph-brand-mark" aria-hidden />
          <b>TurboSpice</b>
        </div>
      )}
      {doc ? (
        <>
          {icon(undo, Undo2, "Undo")}
          {icon(redo, Redo2, "Redo")}
          {ctx !== "symbol" && <RunButton />}
        </>
      ) : (
        <>
          <button className="ph-icon-btn" onClick={() => runDeduped("app.commandPalette")} aria-label="Search commands">
            <CommandIcon size={19} />
          </button>
          <button className="ph-icon-btn" onClick={() => runDeduped("view.toggleTheme")} aria-label={dark ? "Light theme" : "Dark theme"}>
            {dark ? <Sun size={19} /> : <Moon size={19} />}
          </button>
        </>
      )}
    </header>
  );
}

// ---------------------------------------------------------------- tool bar

interface BarItem {
  key: string;
  label: string;
  icon: LucideIcon | ((p: { size?: number }) => JSX.Element);
  run: () => void;
  /** A command: its enabled state applies. */
  command?: string;
  on?: boolean;
  primary?: boolean;
}

const cmdItem = (command: string, label: string, icon: BarItem["icon"], on = false): BarItem => ({ key: command, label, icon, command, on, run: () => runDeduped(command) });
const panelsItem: BarItem = { key: "panels", label: "Panels", icon: PanelsTopLeft, run: () => openPhoneSheet({ kind: "panel", id: lastPanel() }) };
const moreItem: BarItem = { key: "more", label: "More", icon: LayoutGrid, run: () => openPhoneSheet({ kind: "tools" }) };

let lastPanelId = "";
/** The panel the Panels button opens: the last one shown, else the first that has something for this document. */
function lastPanel(): string {
  const all = allPanels();
  if (lastPanelId && all.some((p) => p.id === lastPanelId)) return lastPanelId;
  return (all.find((p) => p.id === "properties" && !p.idle?.()) ?? all.find((p) => !p.idle?.()) ?? all[0])?.id ?? "";
}

/** Every dock panel, in the order the sheet lists them: left, right, then the bottom tabs. */
function allPanels(): PanelDef[] {
  return [...panelsIn("left"), ...panelsIn("right"), ...panelsIn("bottom")];
}

/** What the tool bar offers for the editor in front. */
function barItems(doc: DocController | null, mode: ModeInfo | null): { items: BarItem[]; banner?: { title: string; hint: string } } {
  if (doc instanceof SchematicController && mode) {
    const p = doc.kind === "symbol" ? "sym" : "sch";
    const done: BarItem = { key: "done", label: "Done", icon: Check, primary: true, run: () => doc.editor.reset() };
    if (mode.kind !== "none") {
      const items: BarItem[] = [];
      if (mode.floating || mode.kind === "place") items.push(cmdItem(`${p}.rotate`, "Rotate", RotateCw), cmdItem(`${p}.mirror`, "Mirror", FlipHorizontal2));
      items.push(done);
      return { items, banner: { title: mode.label.replace(/^Place /, "Place "), hint: touchHint(mode) } };
    }
    if ((mode.selected ?? 0) > 0) {
      return {
        items: [
          cmdItem(`${p}.editSelection`, "Edit", Pencil),
          cmdItem(`${p}.rotate`, "Rotate", RotateCw),
          cmdItem(`${p}.mirror`, "Mirror", FlipHorizontal2),
          cmdItem(`${p}.duplicate`, "Copy", Copy),
          cmdItem(`${p}.delete`, "Delete", Trash2),
          { key: "deselect", label: "Done", icon: Check, primary: true, run: () => doc.editor.select(null) },
        ],
      };
    }
    if (doc.kind === "symbol") {
      return { items: [cmdItem("sym.drawLine", "Line", Spline), cmdItem("sym.drawRect", "Rect", Square), cmdItem("sym.addPin", "Pin", Crosshair), panelsItem, moreItem] };
    }
    const tool = activeToolCommand(mode, "sch");
    return {
      items: [
        cmdItem("sch.wire", "Wire", Spline, tool === "sch.wire"),
        { key: "parts", label: "Parts", icon: Cpu, run: () => openPhoneSheet({ kind: "panel", id: "components" }) },
        cmdItem("sch.ground", "Ground", GroundIcon as unknown as LucideIcon),
        cmdItem("sch.netname", "Label", Tag),
        panelsItem,
        moreItem,
      ],
    };
  }
  if (doc instanceof WaveformController) {
    return { items: [cmdItem("wave.addTrace", "Trace", ListPlus), cmdItem("wave.zoomFit", "Fit", Maximize), cmdItem("wave.zoomBack", "Back", ZoomOut), cmdItem("wave.placeCursor", "Cursor", Crosshair), panelsItem, moreItem] };
  }
  if (doc) return { items: [panelsItem, moreItem] };
  return { items: [] };
}

/** What a finger does in each tool (the desktop hint bar talks about clicks and keys). */
function touchHint(m: ModeInfo): string {
  switch (m.kind) {
    case "wire":
      return m.started ? "Tap to add a corner · double-tap to end the wire" : "Tap where the wire starts";
    case "place":
      return m.place === "text" ? "Tap where it goes" : "Tap to place · tap again for another";
    case "move":
    case "drag":
    case "duplicate":
      return m.floating ? "Tap where it goes" : "Tap or drag over what to pick up";
    case "delete":
      return "Tap what to delete";
    case "draw":
      return m.started ? "Tap the next point" : "Tap the first point";
    case "zoomArea":
      return "Drag over the area to zoom to";
    default:
      return "";
  }
}

function ToolBar(): JSX.Element | null {
  useEmitter(workspace.changed);
  useEmitter(commandRan);
  useEmitter(commandsChanged);
  const doc = workspace.activeDoc();
  const sch = activeSchematic();
  const mode = useModeInfo(sch);
  const { items, banner } = barItems(doc, mode);
  if (!items.length) return null;
  return (
    <>
      {banner && (
        <div className="ph-banner" role="status" aria-live="polite">
          <b>{banner.title}</b>
          {banner.hint && <span>{banner.hint}</span>}
        </div>
      )}
      <nav className="ph-toolbar" aria-label="Tools">
        {items.map((it) => {
          const disabled = !!it.command && (!getCommand(it.command) || !isEnabled(it.command));
          const Icon = it.icon;
          return (
            <button key={it.key} className={`ph-tool${it.on ? " on" : ""}${it.primary ? " primary" : ""}`} disabled={disabled} onClick={it.run} data-command={it.command} data-tool={it.key}>
              <Icon size={22} />
              <span>{it.label}</span>
            </button>
          );
        })}
      </nav>
    </>
  );
}

// ---------------------------------------------------------------- sheets

const TOOLS_TAB_KEY = "tspice.phoneToolsTab";

/** Every ribbon tab, as sections of big buttons. */
function ToolsSheet(): JSX.Element {
  useEmitter(workspace.changed);
  useEmitter(commandRan);
  useEmitter(commandsChanged);
  useStore(panelLayout);
  const ctx = workspace.activeDoc()?.context ?? null;
  const tabs = ribbonTabs(ctx, workspace.visibleContexts());
  const [tabId, setTabId] = useState<RibbonTabId>(() => (sessionStorage.getItem(TOOLS_TAB_KEY) as RibbonTabId) || "home");
  const tab = tabs.find((t) => t.id === tabId) ?? tabs[0];
  const sch = activeSchematic();
  const mode = sch?.editor.modeInfo();
  const tool = mode ? activeToolCommand(mode, sch?.kind === "symbol" ? "sym" : "sch") : null;
  useEffect(() => sessionStorage.setItem(TOOLS_TAB_KEY, tab.id), [tab.id]);
  return (
    <Sheet
      title="Tools"
      onClose={closePhoneSheet}
      className="ph-tools-sheet"
      head={
        <>
          <button
            className="ph-search"
            onClick={() => {
              closePhoneSheet();
              runDeduped("app.commandPalette");
            }}
          >
            <CommandIcon size={16} />
            <span>Search commands and parts</span>
          </button>
          <div className="ph-chips" role="tablist">
            {tabs.map((t) => (
              <button key={t.id} role="tab" aria-selected={t.id === tab.id} className={`ph-chip${t.id === tab.id ? " on" : ""}`} onClick={() => setTabId(t.id)} data-tab={t.id}>
                {t.label}
              </button>
            ))}
          </div>
        </>
      }
    >
      {tab.groups.map((g) => (
        <section key={g.id} className="ph-group" aria-label={g.label}>
          <h3>{g.label}</h3>
          <div className="ph-grid">
            {g.items.map((b) => (
              <RibbonButtonView key={b.command + (b.label ?? "")} b={b} ctx={(g.companion ?? (tab.contextual as Context | undefined) ?? ctx) as Context | null} tool={tool} onRun={() => !b.menu && closePhoneSheet()} />
            ))}
          </div>
        </section>
      ))}
    </Sheet>
  );
}

/** One dock panel at a time, picked from a row of chips. */
function PanelSheet({ id }: { id: string }): JSX.Element {
  useEmitter(panelsChanged);
  useEmitter(workspace.changed);
  const list = allPanels();
  const cur = getPanel(id) ?? list[0];
  useEffect(() => {
    if (cur) lastPanelId = cur.id;
  }, [cur]);
  const chips = useRef<HTMLDivElement>(null);
  useEffect(() => {
    chips.current?.querySelector(".on")?.scrollIntoView({ block: "nearest", inline: "center" });
  }, [cur?.id]);
  return (
    <Sheet
      title={cur?.title ?? "Panels"}
      onClose={closePhoneSheet}
      className={`ph-panel-sheet panel-${cur?.id ?? ""}`}
      tall
      head={
        <div ref={chips} className="ph-chips" role="tablist">
          {list.map((p) => {
            const Icon = p.icon;
            return (
              <button key={p.id} role="tab" aria-selected={p.id === cur?.id} className={`ph-chip${p.id === cur?.id ? " on" : ""}`} onClick={() => openPhoneSheet({ kind: "panel", id: p.id })} data-panel={p.id}>
                {Icon && <Icon size={14} />}
                {p.title}
                {p.badge?.()}
              </button>
            );
          })}
        </div>
      }
    >
      <div className="ph-panel-body">{cur?.render()}</div>
    </Sheet>
  );
}

/** The open documents (the desktop's tabs) and the way home. */
function DocsSheet(): JSX.Element {
  useEmitter(workspace.changed);
  const active = workspace.activeDoc();
  const docs = workspace.allDocs();
  return (
    <Sheet title="Documents" onClose={closePhoneSheet} className="ph-docs-sheet">
      <ul className="ph-doc-list">
        {docs.map((d) => (
          <li key={d.id} className={d === active ? "on" : undefined}>
            <button
              className="ph-doc"
              onClick={() => {
                workspace.activate(d.id);
                closePhoneSheet();
              }}
            >
              <span className="ph-doc-ic">{docIcon(d, 18)}</span>
              <span className="ph-doc-name">
                {d.title()}
                {d.isDirty() && <small> · Edited</small>}
                {d.path && <small className="ph-doc-path">{d.path}</small>}
              </span>
            </button>
            <button className="ph-icon-btn" onClick={() => void closeDoc(d)} aria-label={`Close ${d.title()}`}>
              <X size={18} />
            </button>
          </li>
        ))}
      </ul>
      <div className="ph-sheet-actions">
        <button
          className="ts-btn"
          onClick={() => {
            closePhoneSheet();
            backstageOpen.set(true);
          }}
        >
          <Home size={15} /> New or open…
        </button>
      </div>
    </Sheet>
  );
}

function Sheets(): JSX.Element | null {
  const s = useStore(phoneSheet);
  if (!s) return null;
  if (s.kind === "tools") return <ToolsSheet />;
  if (s.kind === "panel") return <PanelSheet id={s.id} />;
  return <DocsSheet />;
}

// ---------------------------------------------------------------- split switch

/** With documents side by side (a schematic and its plot): show both, or one of them full size. */
function SplitSwitch(): JSX.Element | null {
  useEmitter(workspace.changed);
  const mode = useStore(phoneSplit);
  const { groups, activeGroup } = workspace.layout;
  if (groups.length < 2) return null;
  return (
    <div className="ph-split" role="tablist" aria-label="Show">
      <button role="tab" aria-selected={mode === "all"} className={`ph-seg${mode === "all" ? " on" : ""}`} onClick={() => phoneSplit.set("all")} data-split="all">
        <Rows2 size={15} />
        Both
      </button>
      {groups.map((g) => {
        const d = g.active ? workspace.docs.get(g.active) : undefined;
        if (!d) return null;
        const on = mode === "one" && g.id === activeGroup;
        return (
          <button
            key={g.id}
            role="tab"
            aria-selected={on}
            className={`ph-seg${on ? " on" : ""}`}
            onClick={() => {
              workspace.focusGroup(g.id);
              phoneSplit.set("one");
            }}
            data-split={d.kind}
          >
            {docIcon(d, 15)}
            <span>{d instanceof WaveformController ? "Plot" : d.title()}</span>
          </button>
        );
      })}
    </div>
  );
}

// ---------------------------------------------------------------- shell

export function PhoneShell({ children }: { children?: ReactNode }): JSX.Element {
  const bs = useStore(backstageOpen);
  const split = useStore(phoneSplit);
  useEmitter(workspace.changed);
  const tiled = workspace.layout.groups.length > 1;

  // iOS Safari zooms the whole page on a pinch outside the canvases (it ignores touch-action there).
  useEffect(() => {
    const stop = (e: Event) => e.preventDefault();
    document.addEventListener("gesturestart", stop);
    return () => document.removeEventListener("gesturestart", stop);
  }, []);

  // Panels asked for elsewhere (Show Log, a toast's Measurements button…) open in the sheet.
  useEffect(() => panelRequest.subscribe(() => {
    const id = panelRequest.get();
    if (id) openPhoneSheet({ kind: "panel", id });
  }), []);

  // Picking a part (or any tool) from a sheet gets the sheet out of the way of the canvas.
  const sch = activeSchematic();
  useEffect(() => {
    if (!sch) return;
    return sch.changed.subscribe(() => {
      if (sch.editor.modeKind !== "none" && phoneSheet.get()) closePhoneSheet();
    });
  }, [sch]);

  // Switching documents or opening the File menu closes the sheet.
  const docId = workspace.activeDoc()?.id;
  useEffect(() => closePhoneSheet(), [docId]);
  useEffect(() => {
    if (bs) closePhoneSheet();
  }, [bs]);

  return (
    <div className="ph-shell">
      <AppBar />
      <main className={`ph-main${tiled ? " tiled" : ""}${tiled && split === "all" ? " all" : ""}`}>
        <SplitSwitch />
        <WorkspaceView />
      </main>
      <ToolBar />
      <Sheets />
      {children}
      {bs && createPortal(<Backstage />, document.querySelector(".ts-app") ?? document.body)}
    </div>
  );
}

