/**
 * Office-style ribbon: a title row with the Quick Access Toolbar, the tab
 * row (File opens the backstage), and the active tab's labeled groups of
 * large and small buttons. Every button runs a registered command and shows
 * a rich tooltip (name, description, shortcut). Ctrl+F1 collapses it to the
 * tab row; clicking a tab then drops the ribbon down over the document.
 */
import { ChevronDown, ChevronUp, Command as CommandIcon, Moon, Pin, Sun, type LucideIcon } from "lucide-react";
import type { IconComponent } from "./eeIcons";
import { iconStyle } from "./iconColors";
import { officeIcon } from "./officeIcons";
import { Fragment, useEffect, useRef, useState, type JSX } from "react";
import { formatKey, keysFor } from "../../commands/keymap";
import { commandRan, commandsChanged, describe, getCommand, isEnabled, type Context } from "../../commands/registry";
import { wavePrefs } from "../../waveform/prefs";
import { problemsPanelOpen } from "../../schematic/liveDiagnostics";
import { viewPrefs } from "../../schematic/prefs";
import { SchematicController } from "../../schematic/controller";
import { settings, updateSettings } from "../../settings/settings";
import { resolvedTheme } from "../../styles/theme";
import { openContextMenu } from "../../ui/contextMenu";
import { tipProps } from "../../ui/tooltip";
import { useEmitter, useStore } from "../../util/store";
import { workspace } from "../../workspace/workspace";
import { runDeduped } from "../keyboard";
import { panelLayout } from "../layout/panelLayout";
import { simState } from "../simulate";
import { activeToolCommand } from "./activeTool";
import { Backstage, backstageOpen } from "./Backstage";
import { quickAccess, ribbonTabs, type RibbonButton, type RibbonGroup, type RibbonTabId } from "./ribbonSpec";
import { DRAG_REGION } from "../titlebar";

/** Re-render on anything that changes enabled/checked states. */
function useRibbonRefresh(): void {
  useEmitter(workspace.changed);
  useEmitter(commandsChanged);
  useEmitter(commandRan);
  useStore(wavePrefs);
  useStore(simState);
  useStore(settings);
  useStore(panelLayout);
  useStore(problemsPanelOpen);
  useStore(viewPrefs);
}

/** The command of the editor's active tool (lit in the ribbon). */
function activeTool(): string | null {
  const a = workspace.activeDoc();
  // The focused schematic or symbol, else the visible schematic the buttons act on.
  const d = a instanceof SchematicController ? a : workspace.targetDoc("schematic");
  if (!(d instanceof SchematicController)) return null;
  return activeToolCommand(d.editor.modeInfo(), d.kind === "symbol" ? "sym" : "sch");
}

/**
 * A command icon in colour: the command's multi-coloured Office-style picture
 * when it has one (officeIcons.tsx), a schematic glyph with its own colours,
 * or else the lucide glyph in its semantic colour with a second-hue fill.
 */
export function ColorIcon({ icon: Icon, command, size }: { icon?: LucideIcon | IconComponent; command: string; size: number }): JSX.Element | null {
  const own = Icon && (Icon as { multicolor?: boolean }).multicolor;
  const Pic = own ? undefined : officeIcon(command);
  if (Pic || own) {
    const G = (Pic ?? Icon) as IconComponent;
    return (
      <span className="ts-color-ic multi">
        <G size={size} />
      </span>
    );
  }
  if (!Icon) return null;
  const st = iconStyle(command);
  const cmdColor = getCommand(command)?.iconColor;
  const fill = st.fill ? { fill: st.accent, fillOpacity: 0.35 } : {};
  return (
    <span className="ts-color-ic" style={{ color: cmdColor ?? st.color }}>
      <Icon size={size} strokeWidth={size >= 28 ? 1.5 : 1.9} {...fill} />
    </span>
  );
}

const shortLabel = (title: string) => title.replace(/…$/, "").replace(/^Place /, "");

export function buttonLabel(b: RibbonButton): string {
  return b.label ?? shortLabel(getCommand(b.command)?.title ?? b.command);
}

function shortcutFor(command: string, ctx: Context | null): string {
  const k = keysFor(command, ctx ?? undefined)[0];
  return k ? formatKey(k) : "";
}

/** A dropdown button (e.g. Plot Style): shows the checked choice's picture and opens the choices as a menu. */
function RibbonMenuButton({ b, ctx, onRun }: { b: RibbonButton; ctx: Context | null; onRun?: () => void }): JSX.Element {
  const items = b.menu ?? [];
  const current = items.find((id) => getCommand(id)?.checked?.()) ?? b.command;
  const enabled = items.some((id) => isEnabled(id));
  const large = b.size === "large";
  const label = b.label ?? buttonLabel({ command: current });
  const choice = getCommand(current)?.title.replace(/ Plot Style$/, "").replace(/…$/, "") ?? "";
  return (
    <button
      type="button"
      className={`rb-btn ${large ? "large" : "small"} rb-menu-btn`}
      disabled={!enabled}
      aria-haspopup="menu"
      aria-label={label}
      data-command={b.command}
      data-menu={items.join(" ")}
      onClick={(e) => {
        const r = e.currentTarget.getBoundingClientRect();
        openContextMenu(
          { x: r.left, y: r.bottom + 2 },
          items.map((id) => ({
            command: id,
            label: getCommand(id)?.title.replace(/ Plot Style$/, "").replace(/…$/, ""),
            run: () => {
              runDeduped(id);
              onRun?.();
            },
          })),
          { context: ctx ?? undefined, label },
        );
      }}
      {...tipProps({ title: label, description: choice })}
    >
      <span className="rb-ic">
        <ColorIcon icon={getCommand(current)?.icon} command={current} size={large ? 32 : 16} />
      </span>
      <span className="rb-label">
        {label}
        <ChevronDown size={10} className="rb-caret" style={{ verticalAlign: "middle", marginLeft: 2 }} />
      </span>
    </button>
  );
}

export function RibbonButtonView({ b, ctx, tool, onRun }: { b: RibbonButton; ctx: Context | null; tool: string | null; onRun?: () => void }): JSX.Element | null {
  if (b.menu) return <RibbonMenuButton b={b} ctx={ctx} onRun={onRun} />;
  const cmd = getCommand(b.command);
  const Icon = b.icon ?? cmd?.icon;
  const label = buttonLabel(b);
  const enabled = !!cmd && isEnabled(b.command);
  const checked = (cmd?.checked?.() ?? false) || tool === b.command;
  const large = b.size === "large";
  const shortcut = shortcutFor(b.command, ctx);
  return (
    <button
      type="button"
      className={`rb-btn ${large ? "large" : "small"}${checked ? " on" : ""}`}
      disabled={!enabled}
      aria-pressed={cmd?.checked || tool === b.command ? checked : undefined}
      aria-label={label}
      data-command={b.command}
      onClick={() => {
        runDeduped(b.command);
        onRun?.();
      }}
      {...tipProps({
        title: cmd?.title.replace(/…$/, "") ?? label,
        description: describe(b.command),
        shortcut,
        disabledReason: enabled ? undefined : cmd ? "Not available for the current document or state." : "Not available yet.",
      })}
    >
      <span className="rb-ic">
        <ColorIcon icon={Icon} command={b.command} size={large ? 32 : 16} />
      </span>
      <span className="rb-label">{label}</span>
    </button>
  );
}

/** Lay out a group: large buttons as columns, runs of small buttons stacked three high. */
function GroupView({ g, ctx, tool, onRun }: { g: RibbonGroup; ctx: Context | null; tool: string | null; onRun?: () => void }) {
  const cols: RibbonButton[][] = [];
  for (const b of g.items) {
    const last = cols[cols.length - 1];
    if (b.size === "large" || !last || last[0].size === "large" || last.length >= 3) cols.push([b]);
    else last.push(b);
  }
  const bctx = g.companion ?? ctx;
  return (
    <div className={`rb-group${g.companion ? ` rb-companion ${g.companion}` : ""}`} role="group" aria-label={g.label} data-group={g.id} data-companion={g.companion}>
      <div className="rb-group-body">
        {cols.map((c, i) => (
          <div key={i} className={`rb-col${c[0].size === "large" ? " large" : ""}`}>
            {c.map((b) => (
              <RibbonButtonView key={b.command + (b.label ?? "")} b={b} ctx={bctx} tool={tool} onRun={onRun} />
            ))}
          </div>
        ))}
      </div>
      <div className="rb-group-label">{g.label}</div>
    </div>
  );
}

const TAB_KEY = "tspice.ribbonTab";

export function Ribbon(): JSX.Element {
  useRibbonRefresh();
  const s = useStore(settings);
  const bs = useStore(backstageOpen);
  const ctx = workspace.activeDoc()?.context ?? null;
  // Every visible editor keeps its tools on the ribbon; each button acts on its own document.
  const tabs = ribbonTabs(ctx, workspace.visibleContexts());
  const [tabId, setTabId] = useState<RibbonTabId>(() => (sessionStorage.getItem(TAB_KEY) as RibbonTabId) || "home");
  const [dropped, setDropped] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const tab = tabs.find((t) => t.id === tabId) ?? tabs[0];
  const tool = activeTool();
  const collapsed = s.ribbonCollapsed;
  const doc = workspace.activeDoc();
  const dark = resolvedTheme() === "dark";

  useEffect(() => {
    sessionStorage.setItem(TAB_KEY, tab.id);
  }, [tab.id]);

  // The Waveform tab lights up while the pointer is over a plot, and after a
  // run produces new results, until it is opened.
  const hovered = useStore(workspace.hovered);
  const plotHovered = !!hovered && workspace.docs.get(hovered)?.context === "waveform";
  const [fresh, setFresh] = useState(false);
  useEffect(() => {
    let was = simState.get().running;
    return simState.subscribe(() => {
      const s = simState.get();
      if (was && !s.running && s.last?.ok) setFresh(true);
      was = s.running;
    });
  }, []);
  useEffect(() => {
    if (tab.id === "waveform") setFresh(false);
  }, [tab.id]);

  // A collapsed ribbon drops down until you click elsewhere.
  useEffect(() => {
    if (!dropped) return;
    const off = (e: PointerEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setDropped(false);
    };
    window.addEventListener("pointerdown", off, true);
    return () => window.removeEventListener("pointerdown", off, true);
  }, [dropped]);

  const pick = (id: RibbonTabId) => {
    if (collapsed) setDropped(!(dropped && id === tab.id));
    setTabId(id);
  };
  const showBody = !collapsed || dropped;

  return (
    <div ref={rootRef} className={`rb-root${collapsed ? " collapsed" : ""}`}>
      <div className="rb-titlebar" {...DRAG_REGION}>
        <div className="rb-brand" aria-hidden="true" />
        <div className="rb-qat" role="toolbar" aria-label="Quick Access Toolbar">
          {quickAccess(ctx).map((b) => {
            const cmd = getCommand(b.command);
            const Icon = b.icon ?? cmd?.icon;
            return (
              <button
                key={b.command}
                className="rb-qat-btn"
                disabled={!cmd || !isEnabled(b.command)}
                onClick={() => runDeduped(b.command)}
                aria-label={b.label}
                data-command={b.command}
                {...tipProps({ title: b.label ?? cmd?.title ?? "", description: describe(b.command), shortcut: shortcutFor(b.command, ctx) })}
              >
                <ColorIcon icon={Icon} command={b.command} size={16} />
              </button>
            );
          })}
        </div>
        <div className="rb-title">
          {doc ? (
            <>
              <b>{doc.title()}</b>
              {doc.isDirty() && <span className="rb-dirty"> • Edited</span>}
              <span className="rb-app"> - TurboSpice</span>
            </>
          ) : (
            <b>TurboSpice</b>
          )}
        </div>
        <button className="rb-search" onClick={() => runDeduped("app.commandPalette")} {...tipProps({ title: "Search commands", description: describe("app.commandPalette"), shortcut: shortcutFor("app.commandPalette", ctx) })}>
          <CommandIcon size={13} />
          <span>Search commands and parts</span>
          <kbd>{shortcutFor("app.commandPalette", ctx)}</kbd>
        </button>
        <button className="rb-qat-btn" onClick={() => runDeduped("view.toggleTheme")} aria-label="Toggle theme" {...tipProps({ title: dark ? "Light theme" : "Dark theme", description: describe("view.toggleTheme") })}>
          {dark ? <Sun size={15} /> : <Moon size={15} />}
        </button>
      </div>
      <div className="rb-tabs" role="tablist">
        <button className={`rb-file${bs ? " open" : ""}`} onClick={() => backstageOpen.set(true)} aria-haspopup="dialog">
          File
        </button>
        {tabs.map((t) => (
          <Fragment key={t.id}>
            <button
              role="tab"
              aria-selected={t.id === tab.id && showBody}
              className={`rb-tab${t.id === tab.id && showBody ? " active" : ""}${t.contextual ? " contextual" : ""}${t.id === "waveform" && t.id !== tab.id && (plotHovered || fresh) ? " hinted" : ""}${t.id === "waveform" && fresh && t.id !== tab.id ? " fresh" : ""}`}
              onClick={() => pick(t.id)}
              onDoubleClick={() => updateSettings({ ribbonCollapsed: !collapsed })}
              data-tab={t.id}
            >
              {t.contextual && <span className="rb-ctx-band">Plot Tools</span>}
              {t.label}
            </button>
          </Fragment>
        ))}
        <div className="rb-tabs-fill" />
        <button
          className="rb-collapse"
          onClick={() => {
            updateSettings({ ribbonCollapsed: !collapsed });
            setDropped(false);
          }}
          aria-label={collapsed ? "Pin the ribbon" : "Collapse the ribbon"}
          {...tipProps({ title: collapsed ? "Pin the ribbon" : "Collapse the ribbon", description: describe("view.ribbon"), shortcut: shortcutFor("view.ribbon", ctx) })}
        >
          {collapsed ? <Pin size={14} /> : <ChevronUp size={15} />}
          {collapsed && <ChevronDown size={12} />}
        </button>
      </div>
      {showBody && (
        <div className={`rb-body${collapsed ? " dropdown" : ""}`} role="tabpanel" aria-label={tab.label}>
          {tab.groups.map((g) => (
            <GroupView key={g.id} g={g} ctx={(tab.contextual as Context | undefined) ?? ctx} tool={tool} onRun={collapsed ? () => setDropped(false) : undefined} />
          ))}
        </div>
      )}
      {bs && <Backstage />}
    </div>
  );
}
