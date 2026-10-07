/** Operating-point (and .tf) results: a filterable table instead of plots. */
import { useMemo, useState } from "react";
import { unitForVar } from "../util/units";
import { formatEngLabel } from "./axes";
import type { WaveformController } from "./controller";
import { fileVariables, runLabel } from "./data";

const GROUPS: { title: string; test: (kind: string, name: string) => boolean }[] = [
  { title: "Node voltages", test: (k, n) => k === "voltage" || /^V\(/i.test(n) },
  { title: "Currents", test: (k, n) => k.includes("current") || /^I[a-z]?\(/i.test(n) },
  { title: "Other", test: () => true },
];

export function OpTable({ doc }: { doc: WaveformController }) {
  const ds = doc.ds;
  const [filter, setFilter] = useState("");
  // .op data has no axis variable in LTspice raw files, but be tolerant of one.
  const start = ds.variables[0] && (ds.variables[0].kind === "time" || ds.variables[0].kind === "frequency") ? 1 : 0;
  const rows = useMemo(() => {
    const f = filter.trim().toLowerCase();
    return fileVariables(ds)
      .map((v, i) => ({ v, i }))
      .slice(start)
      .filter(({ v }) => !f || v.name.toLowerCase().includes(f));
  }, [ds, filter, start]);
  const grouped = GROUPS.map((g, gi) => ({
    title: g.title,
    rows: rows.filter(({ v }) => g.test(v.kind, v.name) && !GROUPS.slice(0, gi).some((p) => p.test(v.kind, v.name))),
  })).filter((g) => g.rows.length > 0);
  const runs = ds.runs;

  return (
    <div className="wv-op">
      <div className="wv-op-head">
        <div>
          <div className="wv-op-title">{ds.analysis === "tf" ? "Transfer function" : "Operating point"}</div>
          <div className="wv-op-sub">{ds.title || doc.title()}</div>
        </div>
        <input className="ts-input wv-op-filter" placeholder="Filter" value={filter} onChange={(e) => setFilter(e.target.value)} />
      </div>
      <div className="wv-op-scroll">
        <table className="wv-op-table">
          <thead>
            <tr>
              <th>Name</th>
              {runs.map((r, i) => (
                <th key={i} className="num">
                  {runs.length > 1 ? runLabel(r.params, i) : "Value"}
                </th>
              ))}
            </tr>
          </thead>
          {grouped.map((g) => (
            <tbody key={g.title}>
              <tr className="wv-op-group">
                <td colSpan={runs.length + 1}>{g.title}</td>
              </tr>
              {g.rows.map(({ v, i }) => (
                <tr key={v.name}>
                  <td className="name">{v.name}</td>
                  {runs.map((r, k) => (
                    <td key={k} className="num">
                      {r.points > 0 ? formatEngLabel(r.re[i][0], unitForVar(v.name, v.kind), 6) : "—"}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          ))}
        </table>
        {rows.length === 0 && <div className="wv-varlist-empty">No matching values</div>}
      </div>
    </div>
  );
}
