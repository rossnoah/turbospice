import { Command, LayoutPanelTop, Moon, Settings, Sun } from "lucide-react";
import { formatKey, keysFor } from "../commands/keymap";
import { commandsChanged, getCommand, isEnabled } from "../commands/registry";
import { settings } from "../settings/settings";
import { resolvedTheme } from "../styles/theme";
import { useEmitter, useStore } from "../util/store";
import { workspace } from "../workspace/workspace";
import { runDeduped } from "./keyboard";
import { simState } from "./simulate";
import { ColorIcon } from "./ribbon/Ribbon";

const COMMON = ["file.new", "file.open", "file.save", "|", "sim.run", "sim.stop", "|"];

const BY_CONTEXT: Record<string, string[]> = {
  schematic: [
    "sch.zoomFit", "sch.zoomArea", "sch.zoomBack", "|",
    "sch.wire", "sch.ground", "sch.netname", "|",
    "sch.resistor", "sch.capacitor", "sch.inductor", "sch.diode", "sch.voltage", "sch.component", "|",
    "sch.move", "sch.drag", "sch.duplicate", "sch.delete", "sch.rotate", "sch.mirror", "|",
    "sch.undo", "sch.redo", "|",
    "sch.comment", "sch.directive",
  ],
  waveform: [
    "wave.zoomFit", "wave.zoomArea", "wave.zoomBack", "wave.autorangeY", "|",
    "wave.addTrace", "wave.addPaneAbove", "wave.addPaneBelow", "|",
    "wave.placeCursor", "wave.clearCursors", "|",
    "wave.undo", "wave.redo",
  ],
  netlist: ["net.undo", "net.redo", "|", "net.find", "net.gotoLine"],
  symbol: [
    "sym.zoomFit", "sym.zoomArea", "sym.zoomBack", "|",
    "sym.addPin", "sym.attributes", "|",
    "sym.drawLine", "sym.drawRect", "sym.drawCircle", "sym.drawArc", "sym.text", "|",
    "sym.move", "sym.drag", "sym.duplicate", "sym.delete", "sym.rotate", "sym.mirror", "|",
    "sym.undo", "sym.redo",
  ],
};

const COMPANION: Record<string, string[]> = {
  schematic: ["sch.wire", "sch.component", "sch.ground", "sch.zoomFit"],
  waveform: ["wave.addTrace", "wave.zoomFit", "wave.placeCursor"],
};

function ToolButton({ id, ctx }: { id: string; ctx: string }) {
  const cmd = getCommand(id);
  if (!cmd) return null;
  const Icon = cmd.icon;
  const key = keysFor(id, ctx as never)[0];
  const checked = cmd.checked?.() ?? false;
  return (
    <button
      className={`ts-tool${checked ? " on" : ""}`}
      disabled={!isEnabled(id)}
      onClick={() => runDeduped(id)}
      title={`${cmd.title}${key ? `  (${formatKey(key)})` : ""}`}
      aria-label={cmd.title}
    >
      <ColorIcon icon={Icon} command={id} size={16} />
    </button>
  );
}

export function Toolbar() {
  useEmitter(workspace.changed);
  useEmitter(commandsChanged);
  useStore(simState);
  const s = useStore(settings);
  const ctx = workspace.activeDoc()?.context ?? "global";
  // A few tools of each other visible editor (they act on that editor's document).
  const others = workspace.visibleContexts().filter((c) => c !== ctx && COMPANION[c]);
  const ids = [...COMMON, ...(BY_CONTEXT[ctx] ?? []), ...others.flatMap((c) => ["|", ...COMPANION[c]])];
  const dark = resolvedTheme() === "dark";
  return (
    <div className="ts-toolbar" role="toolbar">
      {ids.map((id, i) => (id === "|" ? <span key={i} className="ts-tool-sep" /> : <ToolButton key={id} id={id} ctx={ctx} />))}
      <div className="ts-toolbar-fill" />
      <BackToRibbon />
      <button className="ts-palette-btn" onClick={() => runDeduped("app.commandPalette")}>
        <Command size={13} />
        <span>Search commands</span>
        <kbd>{formatKey("Ctrl+K")}</kbd>
      </button>
      <button className="ts-tool" title="Toggle theme" onClick={() => runDeduped("view.toggleTheme")} data-theme-pref={s.theme}>
        {dark ? <Sun size={16} strokeWidth={1.75} /> : <Moon size={16} strokeWidth={1.75} />}
      </button>
      <button className="ts-tool" title="Settings" onClick={() => runDeduped("app.settings")}>
        <Settings size={16} strokeWidth={1.75} />
      </button>
    </div>
  );
}

/**
 * Always-visible, labelled way out of the classic layout, so a user who
 * switched by accident can get the ribbon back without knowing the menus.
 */
export function BackToRibbon() {
  return (
    <button
      className="ts-palette-btn ts-back-to-ribbon"
      onClick={() => runDeduped("view.classicToolbar")}
      title="Switch back to the ribbon toolbar (View › Classic Toolbar)"
    >
      <LayoutPanelTop size={14} strokeWidth={1.9} color="#2b6cd4" />
      <span>Show Ribbon</span>
    </button>
  );
}
