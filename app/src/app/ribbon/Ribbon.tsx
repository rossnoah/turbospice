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
import { Fragment, useEffect, useLayoutEffect, useRef, useState, type JSX } from "react";
import { createPortal } from "react-dom";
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
import { quickAccess, ribbonTabRequest, ribbonTabs, type RibbonButton, type RibbonGroup, type RibbonTabId } from "./ribbonSpec";
import { DRAG_REGION } from "../titlebar";
import { isTauri } from "../../bridge";
import { DownloadAppButton } from "../DownloadApp";
import { DiscordMark } from "../discordMark";
import { GitHubMark } from "../githubMark";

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

/**
 * A group folded into one drop-down button, as Office does when the window
 * is too narrow for the whole tab (REVIEW-2 G-04). The button opens the
 * group's buttons in a pop-up under it.
 */
function CollapsedGroupView({ g, ctx, tool, onRun }: { g: RibbonGroup; ctx: Context | null; tool: string | null; onRun?: () => void }) {
  const [at, setAt] = useState<{ x: number; y: number } | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!at) return;
    const off = (e: PointerEvent) => {
      if (!ref.current?.contains(e.target as Node)) setAt(null);
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      setAt(null);
    };
    window.addEventListener("pointerdown", off, true);
    window.addEventListener("keydown", esc, true);
    return () => {
      window.removeEventListener("pointerdown", off, true);
      window.removeEventListener("keydown", esc, true);
    };
  }, [at]);
  const first = g.items[0];
  const enabled = g.items.some((b) => !!getCommand(b.command) && isEnabled(b.command));
  return (
    <div ref={ref} className="rb-group collapsed" role="group" aria-label={g.label} data-group={g.id}>
      <div className="rb-group-body">
        <div className="rb-col large">
          <button
            type="button"
            className={`rb-btn large rb-collapsed-btn${at ? " on" : ""}`}
            aria-haspopup="true"
            aria-expanded={!!at}
            disabled={!enabled}
            onClick={(e) => {
              const r = e.currentTarget.getBoundingClientRect();
              setAt(at ? null : { x: Math.max(4, Math.min(r.left, window.innerWidth - 8)), y: r.bottom + 2 });
            }}
            {...tipProps({ title: g.label, description: g.items.map((b) => buttonLabel(b)).join(", ") })}
          >
            <span className="rb-ic">
              <ColorIcon icon={first ? (first.icon ?? getCommand(first.command)?.icon) : undefined} command={first?.command ?? g.id} size={32} />
            </span>
            <span className="rb-label">
              {g.label} <ChevronDown size={10} className="rb-fold-chev" />
            </span>
          </button>
        </div>
      </div>
      {/* The button already carries the group's name. */}
      <div className="rb-group-label" aria-hidden="true" />
      {at && (
        <div className="rb-group-popup" style={{ left: at.x, top: at.y }} role="dialog" aria-label={g.label}>
          <GroupView
            g={g}
            ctx={ctx}
            tool={tool}
            onRun={() => {
              setAt(null);
              onRun?.();
            }}
          />
        </div>
      )}
    </div>
  );
}

/** Width a folded group takes (its drop-down button), before it has been measured. */
const FOLDED_W = 76;

/**
 * How many of the rightmost groups to fold so the tab fits `avail` pixels,
 * from the groups' natural widths (Office folds from the right).
 */
export function groupsToFold(widths: readonly number[], avail: number, folded: number = FOLDED_W): number {
  let k = 0;
  const total = (n: number) => widths.slice(0, widths.length - n).reduce((a, b) => a + b, 0) + n * folded;
  while (k < widths.length && total(k) > avail) k++;
  return k;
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
  const bodyRef = useRef<HTMLDivElement>(null);
  // Natural widths of each group (per editor context and tab), and how many to fold.
  const groupWidths = useRef(new Map<string, number>());
  const foldedWidth = useRef(FOLDED_W);
  const [fold, setFold] = useState(0);
  const [bodyWidth, setBodyWidth] = useState(0);
  const tab = tabs.find((t) => t.id === tabId) ?? tabs[0];
  const tool = activeTool();
  const collapsed = s.ribbonCollapsed;
  const doc = workspace.activeDoc();
  const dark = resolvedTheme() === "dark";

  useEffect(() => {
    sessionStorage.setItem(TAB_KEY, tab.id);
  }, [tab.id]);

  // Other code can ask for a tab (a new schematic opens on Insert).
  useEffect(
    () =>
      ribbonTabRequest.subscribe(() => {
        const r = ribbonTabRequest.get();
        if (r) setTabId(r.tab);
      }),
    [],
  );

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

  const showBodyNow = !collapsed || dropped;
  useEffect(() => {
    const el = bodyRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(() => setBodyWidth(el.clientWidth));
    ro.observe(el);
    return () => ro.disconnect();
  }, [showBodyNow]);

  // Fold the rightmost groups into drop-downs when the tab doesn't fit (G-04).
  useLayoutEffect(() => {
    const el = bodyRef.current;
    if (!el) return;
    const key = (id: string) => `${ctx}|${tab.id}|${id}`;
    for (const n of el.querySelectorAll<HTMLElement>(":scope > .rb-group")) {
      const cs = getComputedStyle(n);
      const w = n.getBoundingClientRect().width + parseFloat(cs.marginLeft) + parseFloat(cs.marginRight);
      if (n.classList.contains("collapsed")) foldedWidth.current = w;
      else if (n.dataset.group) groupWidths.current.set(key(n.dataset.group), w);
    }
    const widths = tab.groups.map((g) => groupWidths.current.get(key(g.id)));
    if (widths.some((w) => w === undefined)) {
      // Measure every group unfolded first (this re-render happens before paint).
      if (fold !== 0) setFold(0);
      return;
    }
    const cs = getComputedStyle(el);
    const avail = el.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    const k = groupsToFold(widths as number[], avail, foldedWidth.current);
    if (k !== fold) setFold(k);
  }, [ctx, tab.id, tab.groups, fold, bodyWidth, showBodyNow]);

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
        <button className="rb-discord" onClick={() => runDeduped("help.discord")} {...tipProps({ title: "Join our Discord", description: describe("help.discord") })}>
          <DiscordMark width={14} height={14} />
          <span>Discord</span>
        </button>
        <button className="rb-github" onClick={() => runDeduped("help.github")} {...tipProps({ title: "TurboSpice on GitHub", description: describe("help.github") })}>
          <GitHubMark width={14} height={14} />
          <span>GitHub</span>
        </button>
        {!isTauri && <DownloadAppButton />}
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
        <div ref={bodyRef} className={`rb-body${collapsed ? " dropdown" : ""}`} role="tabpanel" aria-label={tab.label} data-width={bodyWidth}>
          {tab.groups.map((g, i) => {
            const gctx = (tab.contextual as Context | undefined) ?? ctx;
            const onRun = collapsed ? () => setDropped(false) : undefined;
            return i >= tab.groups.length - fold ? (
              <CollapsedGroupView key={g.id} g={g} ctx={gctx} tool={tool} onRun={onRun} />
            ) : (
              <GroupView key={g.id} g={g} ctx={gctx} tool={tool} onRun={onRun} />
            );
          })}
        </div>
      )}
      {/* At the top of the page, over every floating panel (G-07). */}
      {bs && createPortal(<Backstage />, document.querySelector(".ts-app") ?? document.body)}
    </div>
  );
}
