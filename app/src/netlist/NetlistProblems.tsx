/** Problems tab for a netlist or model library: the live check's results; click a row to go to its line. */
import { CircleCheck } from "lucide-react";
import type { JSX } from "react";
import { SeverityIcon } from "../schematic/ProblemsPanel";
import { useEmitter } from "../util/store";
import type { NetlistController } from "./NetlistController";

export function NetlistProblems({ doc }: { doc: NetlistController }): JSX.Element {
  useEmitter(doc.lintChanged);
  const list = [...doc.problems()].sort((a, b) => ({ error: 0, warning: 1, note: 2 })[a.severity] - ({ error: 0, warning: 1, note: 2 })[b.severity] || (a.line ?? 0) - (b.line ?? 0));
  if (!list.length) {
    return (
      <div className="sch-prob-empty">
        <CircleCheck size={15} className="sch-prob-ic ok" /> No problems found in {doc.title()}.
      </div>
    );
  }
  return (
    <div className="sch-prob-list" role="tree" data-testid="netlist-problems">
      {list.map((d, i) => (
        <div
          key={`${i}:${d.line}:${d.message}`}
          role="treeitem"
          tabIndex={0}
          className={`sch-prob-row${d.line ? "" : " static"}`}
          onClick={() => d.line && doc.gotoLine(d.line)}
          onKeyDown={(e) => {
            if ((e.key === "Enter" || e.key === " ") && d.line) {
              e.preventDefault();
              doc.gotoLine(d.line);
            }
          }}
          title={d.line ? `Go to line ${d.line}` : undefined}
        >
          <SeverityIcon severity={d.severity === "note" ? "info" : d.severity} size={13} />
          <span className="sch-prob-msg">{d.message}</span>
          <span className="sch-prob-cat">{d.line ? `Line ${d.line}` : d.code}</span>
        </div>
      ))}
    </div>
  );
}
