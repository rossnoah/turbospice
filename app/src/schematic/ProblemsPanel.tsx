/**
 * Problems list (the bottom panel's Problems tab) and the status bar
 * indicator that toggles it. Both read the active schematic's live
 * diagnostics; clicking a problem pans to it and flashes the items.
 */
import { ChevronDown, ChevronRight, CircleCheck, CircleX, Info, TriangleAlert } from "lucide-react";
import { useState, type JSX } from "react";
import { settings, updateSettings } from "../settings/settings";
import { notify } from "../ui/toast";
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

/** The problems list of a schematic (shown in the bottom panel's Problems tab). */
export function ProblemsList(props: { doc: SchematicController }): JSX.Element {
  const { doc } = props;
  const s = useStore(settings);
  useEmitter(doc.diagnostics.changed);
  const [collapsed, setCollapsed] = useState<Set<Severity>>(new Set());
  const [selected, setSelected] = useState<string | null>(null);

  const problems = doc.diagnostics.problems();
  const counts = countBySeverity(problems);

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

  if (!s.liveDiagnostics) {
    return (
      <div className="sch-prob-empty">
        Live checks are off.
        <button className="ts-btn" onClick={() => updateSettings({ liveDiagnostics: true })}>
          Turn on
        </button>
      </div>
    );
  }
  if (!problems.length) {
    return (
      <div className="sch-prob-empty">
        <CircleCheck size={15} className="sch-prob-ic ok" /> No problems found in this {doc.kind === "symbol" ? "symbol" : "schematic"}.
      </div>
    );
  }
  return (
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
                    {p.fix && (
                      <button
                        className="ts-btn sch-prob-fix"
                        onClick={(e) => {
                          e.stopPropagation();
                          void Promise.resolve()
                            .then(() => p.fix!.run())
                            .catch((err: unknown) => notify(`${p.fix!.label} failed: ${err instanceof Error ? err.message : String(err)}`, "error"));
                        }}
                      >
                        {p.fix.label}
                      </button>
                    )}
                    <span className="sch-prob-cat">{problemCategory(p.kind)}</span>
                  </div>
                ))}
          </div>
        );
      })}
    </div>
  );
}

/** Error/warning/note counts (for the Problems tab label). */
export function ProblemCounts(props: { doc: SchematicController }): JSX.Element | null {
  useEmitter(props.doc.diagnostics.changed);
  const s = useStore(settings);
  if (!s.liveDiagnostics) return null;
  const c = countBySeverity(props.doc.diagnostics.problems());
  return (
    <span className="sch-prob-summary">
      <span className={c.error ? "error" : ""}>
        <CircleX size={12} /> {c.error}
      </span>
      <span className={c.warning ? "warning" : ""}>
        <TriangleAlert size={12} /> {c.warning}
      </span>
    </span>
  );
}

/**
 * Status bar item: error/warning counts of the active schematic. Clicking it
 * runs `onOpen` (the status bar's problems menu), or toggles the panel.
 */
export function ProblemsIndicator(props: { doc: SchematicController; onOpen?: (el: HTMLElement) => void; menuOpen?: boolean }): JSX.Element | null {
  const { doc, onOpen, menuOpen } = props;
  useEmitter(doc.diagnostics.changed);
  const s = useStore(settings);
  const open = useStore(problemsPanelOpen);
  if (!s.liveDiagnostics) return null;
  const c = countBySeverity(doc.diagnostics.problems());
  const label = `${c.error} error${c.error === 1 ? "" : "s"}, ${c.warning} warning${c.warning === 1 ? "" : "s"}`;
  return (
    <span
      className={`ts-status-item link sch-prob-status${open ? " open" : ""}${menuOpen ? " menu-open" : ""}`}
      onClick={(e) => (onOpen ? onOpen(e.currentTarget) : toggleProblemsPanel())}
      title={onOpen ? `${label}: click for the list` : `${label} · click to ${open ? "hide" : "show"} problems`}
      aria-haspopup={onOpen ? "menu" : undefined}
    >
      <CircleX size={13} className={c.error ? "sch-prob-ic error" : "sch-prob-ic"} /> {c.error}
      <TriangleAlert size={13} className={c.warning ? "sch-prob-ic warning" : "sch-prob-ic"} /> {c.warning}
    </span>
  );
}
