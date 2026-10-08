/**
 * The waveform pane's header strip: the most-used plot actions as small
 * coloured buttons, always visible, so the plot's tools don't depend on
 * which tile was clicked last. Each runs the same command as the ribbon;
 * pressing a button focuses this plot first (WorkspaceView's mouse-down),
 * so the command acts on it.
 */
import type { JSX } from "react";
import { describe, executeCommand, getCommand, isEnabled } from "../commands/registry";
import { iconStyle } from "../app/ribbon/iconColors";
import { officeIcon } from "../app/ribbon/officeIcons";
import { tipProps } from "../ui/tooltip";
import { useStore } from "../util/store";
import type { WaveformController } from "./controller";
import { wavePrefs } from "./prefs";

const ACTIONS: { command: string; label: string }[] = [
  { command: "wave.addTrace", label: "Add Trace" },
  { command: "wave.autorangeY", label: "Autoscale" },
  { command: "wave.zoomFit", label: "Fit" },
  { command: "wave.placeCursor", label: "Cursors" },
  { command: "wave.minMaxCursors", label: "Min/Max" },
  { command: "wave.deleteMode", label: "Delete" },
];

const STYLES: { command: string; label: string }[] = [
  { command: "wave.plotTheme.app", label: "TurboSpice" },
  { command: "wave.plotTheme.ltspice", label: "LTspice" },
  { command: "wave.plotTheme.publication", label: "Publication" },
];

function StripIcon({ command }: { command: string }): JSX.Element | null {
  const Pic = officeIcon(command);
  if (Pic) return <Pic size={14} />;
  const Icon = getCommand(command)?.icon;
  if (!Icon) return null;
  const st = iconStyle(command);
  return <Icon size={14} strokeWidth={1.9} color={st.color} {...(st.fill ? { fill: st.accent, fillOpacity: 0.35 } : {})} />;
}

function StripButton({ doc, command, label }: { doc: WaveformController; command: string; label: string }): JSX.Element {
  const cmd = getCommand(command);
  const on = (cmd?.checked?.() ?? false) || (command === "wave.deleteMode" && doc.mode === "delete") || (command === "wave.minMaxCursors" && doc.mode === "minmax");
  return (
    <button
      type="button"
      className={`wv-strip-btn${on ? " on" : ""}`}
      data-command={command}
      aria-pressed={cmd?.checked ? on : undefined}
      disabled={!cmd || !isEnabled(command)}
      onClick={() => executeCommand(command)}
      {...tipProps({ title: cmd?.title.replace(/…$/, "") ?? label, description: describe(command) })}
    >
      <StripIcon command={command} />
      <span>{label}</span>
    </button>
  );
}

export function PlotStrip({ doc }: { doc: WaveformController }): JSX.Element {
  useStore(wavePrefs);
  return (
    <div className="wv-strip" role="toolbar" aria-label="Plot tools" data-testid="plot-strip">
      {ACTIONS.map((a) => (
        <StripButton key={a.command} doc={doc} {...a} />
      ))}
      <span className="wv-strip-sep" />
      <span className="wv-strip-styles" role="group" aria-label="Plot style">
        {STYLES.map((a) => (
          <StripButton key={a.command} doc={doc} {...a} />
        ))}
      </span>
    </div>
  );
}
