/**
 * The status bar's simulation segment: while running "t = 412µs / 1.2ms ·
 * step 3/22 · 2.9 s" with a progress bar and Pause/Stop buttons; then
 * Paused, "Stopped at t = …" (neutral), Done or Failed.
 */
import { CheckCircle2, CirclePause, CircleStop, Loader2, Pause, Play, Square, XCircle } from "lucide-react";
import { useEffect, useState, type JSX } from "react";
import { basename } from "../bridge";
import { useStore } from "../util/store";
import { runDeduped } from "./keyboard";
import { formatElapsed, progressText } from "./simHelpers";
import { simState, stoppedLabel } from "./simulate";
import "./simulate.css";
import { platformText } from "../commands/platformText";

export function SimStatusSegment(): JSX.Element {
  const s = useStore(simState);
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
      <span className={`ts-status-item running sim-seg${s.paused ? " paused" : ""}`} data-testid="sim-status" title={platformText("Run ([[sim.run]]) pauses or resumes · Stop ([[sim.stop]]) keeps the results so far", undefined, "schematic")}>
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
        <button className="ts-status-stop sim-btn" onClick={() => runDeduped("sim.pause")} aria-label={s.paused ? "Resume simulation" : "Pause simulation"}>
          {s.paused ? <Play size={11} /> : <Pause size={11} />} {s.paused ? "Resume" : "Pause"}
        </button>
        <button className="ts-status-stop sim-btn" onClick={() => runDeduped("sim.stop")} aria-label="Stop simulation">
          <Square size={10} /> Stop
        </button>
      </span>
    );
  }
  if (s.last) {
    const by = s.last.engine === "external" ? " (LTspice)" : "";
    if (s.last.stopped) {
      return (
        <span className="ts-status-item link sim-seg stopped" data-testid="sim-status" onClick={() => runDeduped("view.log")} title="Stopped by you; the results so far are kept. Click for the log.">
          <CircleStop size={13} /> {stoppedLabel(s)}
          {run}
          {more}
        </span>
      );
    }
    return s.last.ok ? (
      <span className="ts-status-item ok link sim-seg" data-testid="sim-status" onClick={() => runDeduped("view.log")} title="Show the log">
        <CheckCircle2 size={13} /> Done in {formatElapsed(s.last.elapsedMs)}{by}
        {s.last.warnings ? <span className="sim-warn">{s.last.warnings} warning{s.last.warnings > 1 ? "s" : ""}</span> : null}
        {run}
        {more}
      </span>
    ) : (
      <span className="ts-status-item err link sim-seg" data-testid="sim-status" onClick={() => runDeduped("view.log")} title={s.last.message ?? "Show the log"}>
        <XCircle size={13} /> Simulation failed{by}
        {s.last.message && <span className="sim-msg">{s.last.message}</span>}
        {more}
      </span>
    );
  }
  return (
    <span className="ts-status-item dim sim-seg" data-testid="sim-status">
      Not simulated{more}
    </span>
  );
}
