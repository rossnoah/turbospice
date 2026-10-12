/**
 * The waveform pane's header strip: the most-used plot actions as small
 * coloured buttons, always visible, so the plot's tools don't depend on
 * which tile was clicked last. Each runs the same command as the ribbon;
 * pressing a button focuses this plot first (WorkspaceView's mouse-down),
 * so the command acts on it.
 *
 * While the cursor readout is docked in the rail, the strip's right end,
 * above the rail, holds the readout's heading (with the trace, when both
 * cursors are on one) and buttons (options, fold, clear), so the rail
 * itself is only values.
 */
import type { JSX } from "react";
import { Ellipsis, PanelRightClose, PanelRightOpen, X } from "lucide-react";
import { describe, executeCommand, getCommand, isEnabled } from "../commands/registry";
import { iconStyle } from "../app/ribbon/iconColors";
import { officeIcon } from "../app/ribbon/officeIcons";
import { tipProps } from "../ui/tooltip";
import { useStore } from "../util/store";
import type { CursorReading, WaveformController } from "./controller";
import { openReadoutMenu, sharedTrace, TraceLabel } from "./CursorReadout";
import { updateWavePrefs, wavePrefs } from "./prefs";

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
  { command: "wave.plotTheme.classic", label: "Classic" },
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

/** The docked readout's heading and buttons, at the strip's right end above the rail. */
function ReadoutControls({ doc }: { doc: WaveformController }): JSX.Element {
  const prefs = useStore(wavePrefs);
  const folded = prefs.readoutCollapsed;
  const shared = prefs.plotTheme === "classic" ? null : sharedTrace([doc.cursorReading(0), doc.cursorReading(1)].filter((r): r is CursorReading => !!r));
  return (
    <span className="wv-strip-readout" role="group" aria-label="Cursor readout">
      <span className="wv-strip-readout-title">Cursors</span>
      {shared && <TraceLabel r={shared} doc={doc} className="wv-strip-readout-trace" />}
      <button
        type="button"
        className="wv-strip-icon"
        title="Readout options"
        aria-label="Readout options"
        data-testid="readout-menu"
        onClick={(e) => {
          const r = e.currentTarget.getBoundingClientRect();
          openReadoutMenu(doc, r.right - 180, r.bottom + 2, true);
        }}
      >
        <Ellipsis size={14} />
      </button>
      <button
        type="button"
        className="wv-strip-icon"
        title={folded ? "Show the readout" : "Fold the readout"}
        aria-label={folded ? "Show the cursor readout" : "Fold the readout"}
        onClick={() => updateWavePrefs({ readoutCollapsed: !folded })}
      >
        {folded ? <PanelRightOpen size={14} /> : <PanelRightClose size={14} />}
      </button>
      <button type="button" className="wv-strip-icon" title="Clear cursors" aria-label="Clear cursors" disabled={!doc.hasCursors()} onClick={() => doc.clearCursors()}>
        <X size={14} />
      </button>
    </span>
  );
}

/** `rail`: the readout is docked in the rail, so its controls sit at the strip's right end. */
export function PlotStrip({ doc, rail = false }: { doc: WaveformController; rail?: boolean }): JSX.Element {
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
      {rail && <ReadoutControls doc={doc} />}
    </div>
  );
}
