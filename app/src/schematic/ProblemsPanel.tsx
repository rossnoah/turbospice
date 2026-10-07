/**
 * Problems panel (docked under the schematic canvas) and the status bar
 * indicator that toggles it. Both read the active schematic's live
 * diagnostics; clicking a problem pans to it and flashes the items.
 */
import { ChevronDown, ChevronRight, CircleCheck, CircleX, Info, TriangleAlert, X } from "lucide-react";
import { useRef, useState, type JSX, type PointerEvent as ReactPointerEvent } from "react";
import { settings, updateSettings } from "../settings/settings";
import { useEmitter, useStore } from "../util/store";
import type { SchematicController } from "./controller";
import { countBySeverity, problemCategory, type Problem, type Severity } from "./diagnostics";
import { problemsPanelOpen, toggleProblemsPanel } from "./liveDiagnostics";
import "./problems.css";

const GROUPS: { severity: Severity; label: string }[] = [
  { severity: "error", label: "Errors" },
  { severity: "warning", label: "Warnings" },
  { severity: "info", label: "Notes" },
];

export function SeverityIcon(props: { severity: Severity; size?: number }): JSX.Element {
  const size = props.size ?? 14;
  if (props.severity === "error") return <CircleX size={size} className="sch-prob-ic error" />;
  if (props.severity === "warning") return <TriangleAlert size={size} className="sch-prob-ic warning" />;
  return <Info size={size} className="sch-prob-ic info" />;
}

const MIN_H = 90;
let savedHeight = 220;

export function ProblemsPanel(props: { doc: SchematicController }): JSX.Element | null {
  const { doc } = props;
  const open = useStore(problemsPanelOpen);
  const s = useStore(settings);
  useEmitter(doc.diagnostics.changed);
  const [height, setHeight] = useState(savedHeight);
  const [collapsed, setCollapsed] = useState<Set<Severity>>(new Set());
  const [selected, setSelected] = useState<string | null>(null);
  const drag = useRef<{ y: number; h: number } | null>(null);

  if (!open) return null;
  const problems = doc.diagnostics.problems();
  const counts = countBySeverity(problems);

  const onDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    drag.current = { y: e.clientY, h: height };
    e.currentTarget.setPointerCapture(e.pointerId);
  };
  const onMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (!drag.current) return;
    const max = Math.max(MIN_H, (e.currentTarget.parentElement?.parentElement?.clientHeight ?? 600) - 120);
    const h = Math.round(Math.min(max, Math.max(MIN_H, drag.current.h + drag.current.y - e.clientY)));
    savedHeight = h;
    setHeight(h);
  };
  const onUp = () => {
    drag.current = null;
  };

  const reveal = (p: Problem) => {
    setSelected(p.key);
    doc.diagnostics.reveal(p);
  };
  const toggleGroup = (sev: Severity) => {
    const next = new Set(collapsed);
    if (next.has(sev)) next.delete(sev);
    else next.add(sev);
    setCollapsed(next);
  };

  let body: JSX.Element;
  if (!s.liveDiagnostics) {
    body = (
      <div className="sch-prob-empty">
        Live checks are off.
        <button className="ts-btn" onClick={() => updateSettings({ liveDiagnostics: true })}>
          Turn on
        </button>
      </div>
    );
  } else if (!problems.length) {
    body = (
      <div className="sch-prob-empty">
        <CircleCheck size={15} className="sch-prob-ic ok" /> No problems found in this schematic.
      </div>
    );
  } else {
    body = (
      <div className="sch-prob-list" role="tree">
        {GROUPS.filter((g) => counts[g.severity] > 0).map((g) => {
          const shut = collapsed.has(g.severity);
          return (
            <div key={g.severity} role="group">
              <button className="sch-prob-group" onClick={() => toggleGroup(g.severity)} aria-expanded={!shut}>
                {shut ? <ChevronRight size={13} /> : <ChevronDown size={13} />}
                <SeverityIcon severity={g.severity} size={13} />
                {g.label}
                <span className="sch-prob-count">{counts[g.severity]}</span>
              </button>
              {!shut &&
                problems
                  .filter((p) => p.severity === g.severity)
                  .map((p) => (
                    <div
                      key={p.key}
                      role="treeitem"
                      tabIndex={0}
                      className={`sch-prob-row${selected === p.key ? " selected" : ""}${p.at || p.ids.length ? "" : " static"}`}
                      onClick={() => reveal(p)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") {
                          e.preventDefault();
                          reveal(p);
                        }
                      }}
                      title={p.at || p.ids.length ? "Show in schematic" : undefined}
                    >
                      <SeverityIcon severity={p.severity} size={13} />
                      <span className="sch-prob-msg">{p.message}</span>
                      <span className="sch-prob-cat">{problemCategory(p.kind)}</span>
                    </div>
                  ))}
            </div>
          );
        })}
      </div>
    );
  }

  return (
    <div className="sch-prob" style={{ height }}>
      <div className="sch-prob-resize" onPointerDown={onDown} onPointerMove={onMove} onPointerUp={onUp} onPointerCancel={onUp} />
      <div className="sch-prob-head">
        <span className="sch-prob-title">Problems</span>
        {s.liveDiagnostics && (
          <span className="sch-prob-summary">
            <span className={counts.error ? "error" : ""}>
              <CircleX size={12} /> {counts.error}
            </span>
            <span className={counts.warning ? "warning" : ""}>
              <TriangleAlert size={12} /> {counts.warning}
            </span>
            <span className={counts.info ? "info" : ""}>
              <Info size={12} /> {counts.info}
            </span>
          </span>
        )}
        <span className="sch-prob-fill" />
        <button className="ts-icon-btn" title="Hide problems" aria-label="Hide problems" onClick={() => toggleProblemsPanel(false)}>
          <X size={14} />
        </button>
      </div>
      {body}
    </div>
  );
}

/** Status bar item: error/warning counts of the active schematic; toggles the panel. */
export function ProblemsIndicator(props: { doc: SchematicController }): JSX.Element | null {
  const { doc } = props;
  useEmitter(doc.diagnostics.changed);
  const s = useStore(settings);
  const open = useStore(problemsPanelOpen);
  if (!s.liveDiagnostics) return null;
  const c = countBySeverity(doc.diagnostics.problems());
  const label = `${c.error} error${c.error === 1 ? "" : "s"}, ${c.warning} warning${c.warning === 1 ? "" : "s"}`;
  return (
    <span className={`ts-status-item link sch-prob-status${open ? " open" : ""}`} onClick={() => toggleProblemsPanel()} title={`${label} · click to ${open ? "hide" : "show"} problems`}>
      <CircleX size={13} className={c.error ? "sch-prob-ic error" : "sch-prob-ic"} /> {c.error}
      <TriangleAlert size={13} className={c.warning ? "sch-prob-ic warning" : "sch-prob-ic"} /> {c.warning}
    </span>
  );
}
