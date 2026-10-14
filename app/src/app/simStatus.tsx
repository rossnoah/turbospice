/**
 * The status bar's simulation segment: while running "t = 412µs / 1.2ms ·
 * step 3/22 · 2.9 s" with a progress bar and Pause/Stop buttons; then
 * Paused, "Stopped at t = …" (neutral), Done or Failed.
 */
import { CheckCircle2, CirclePause, CircleStop, Loader2, Pause, Play, Square, XCircle } from "lucide-react";
import { useEffect, useState, type JSX, type MouseEvent } from "react";
import { basename } from "../bridge";
import { useStore } from "../util/store";
import { runDeduped } from "./keyboard";
import { formatElapsed, progressText } from "./simHelpers";
import { simState, stoppedLabel } from "./simulate";
import { openStatusMenu, simMenu, statusMenuOpen } from "./statusMenus";
import { workspace } from "../workspace/workspace";
import "./simulate.css";
import { platformText } from "../commands/platformText";

export function SimStatusSegment(): JSX.Element {
  const s = useStore(simState);
  const menuOpen = useStore(statusMenuOpen) === "sim" ? " menu-open" : "";
  const menu = (e: MouseEvent<HTMLElement>) => openStatusMenu("sim", e.currentTarget, simMenu(s), workspace.activeDoc()?.context);
  const [, tick] = useState(0);
  useEffect(() => {
    if (!s.running) return;
    const iv = setInterval(() => tick((x) => x + 1), 250);
    return () => clearInterval(iv);
  }, [s.running]);
  const others = Math.max(0, (s.jobs ?? 0) - (s.running ? 1 : 0));
  const more = others > 0 ? <span className="sim-more" title="Other documents are simulating too">+{others} running</span> : null;
  const run = s.runNumber && s.runNumber > 1 ? <span className="sim-runno" title="Runs of this document in this session">run {s.runNumber}</span> : null;
  if (s.running) {
    const pct = s.progress === null ? null : Math.round(Math.max(0, Math.min(1, s.progress)) * 100);
    const elapsed = s.elapsedMs ?? Date.now() - s.startedAt;
    const text = progressText({ kind: s.kind ?? null, x: s.x ?? null, xEnd: s.xEnd ?? null, step: s.step ?? 0, steps: s.steps ?? 0, elapsedMs: elapsed, fraction: s.progress });
    return (
      <span className={`ts-status-item running link sim-seg${s.paused ? " paused" : ""}${menuOpen}`} data-testid="sim-status" aria-haspopup="menu" onClick={menu} title={platformText("Run ([[sim.run]]) pauses or resumes · Stop ([[sim.stop]]) keeps the results so far", undefined, "schematic")}>
        {s.paused ? <CirclePause size={13} /> : <Loader2 size={13} className="spin" />}
        <span className="sim-label">{s.paused ? "Paused" : "Simulating"}</span>
        <span className="sim-file">{s.source ? basename(s.source) : ""}</span>
        {pct !== null && (
          <span className="ts-progress" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
            <span style={{ width: `${pct}%` }} />
          </span>
        )}
        <span className="sim-detail mono">{text}</span>
        {run}
        {more}
        <button className="ts-status-stop sim-btn" onClick={(e) => (e.stopPropagation(), runDeduped("sim.pause"))} aria-label={s.paused ? "Resume simulation" : "Pause simulation"}>
          {s.paused ? <Play size={11} /> : <Pause size={11} />} {s.paused ? "Resume" : "Pause"}
        </button>
        <button className="ts-status-stop sim-btn" onClick={(e) => (e.stopPropagation(), runDeduped("sim.stop"))} aria-label="Stop simulation">
          <Square size={10} /> Stop
        </button>
      </span>
    );
  }
  if (s.last) {
    if (s.last.stopped) {
      return (
        <span className={`ts-status-item link sim-seg stopped${menuOpen}`} data-testid="sim-status" aria-haspopup="menu" onClick={menu} title="Stopped by you; the results so far are kept. Click for the log and results.">
          <CircleStop size={13} /> {stoppedLabel(s)}
          {run}
          {more}
        </span>
      );
    }
    return s.last.ok ? (
      <span className={`ts-status-item ok link sim-seg${menuOpen}`} data-testid="sim-status" aria-haspopup="menu" onClick={menu} title="Click for the log and results">
        <CheckCircle2 size={13} /> Done in {formatElapsed(s.last.elapsedMs)}
        {s.last.warnings ? <span className="sim-warn">{s.last.warnings} warning{s.last.warnings > 1 ? "s" : ""}</span> : null}
        {run}
        {more}
      </span>
    ) : (
      <span className={`ts-status-item err link sim-seg${menuOpen}`} data-testid="sim-status" aria-haspopup="menu" onClick={menu} title={s.last.message ? `${s.last.message} (click for the log)` : "Click for the log"}>
        <XCircle size={13} /> Simulation failed
        {s.last.message && <span className="sim-msg">{s.last.message}</span>}
        {more}
      </span>
    );
  }
  return (
    <span className={`ts-status-item dim link sim-seg${menuOpen}`} data-testid="sim-status" aria-haspopup="menu" onClick={menu} title="Click to run or set up the simulation">
      Not simulated{more}
    </span>
  );
}
