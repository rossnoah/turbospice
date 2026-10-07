/**
 * `.meas` results from a simulation log: `name: expr=value FROM a TO b`,
 * `name=value` and stepped tables (`Measurement: name` then `step value…`
 * rows). Pure module.
 */
export interface MeasRow {
  name: string;
  /** Step label ("1", "r=1k") for stepped runs, else "". */
  step: string;
  value: string;
  detail: string;
}

export function parseMeasurements(log: string): MeasRow[] {
  const rows: MeasRow[] = [];
  const lines = log.split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const table = /^Measurement:\s*(\S+)/i.exec(line);
    if (table) {
      const name = table[1];
      i++; // header row
      while (i + 1 < lines.length && /^\s+\S/.test(lines[i + 1])) {
        i++;
        const cols = lines[i].trim().split(/\s+/);
        if (cols.length >= 2) rows.push({ name, step: cols[0], value: cols[1], detail: cols.slice(2).join(" ") });
      }
      continue;
    }
    const m = /^([A-Za-z_][\w.]*):\s*(.*?)=\s*(\S+)\s*(.*)$/.exec(line);
    if (m) {
      rows.push({ name: m[1], step: "", value: m[3], detail: `${m[2]}${m[4] ? ` ${m[4]}` : ""}`.trim() });
      continue;
    }
    const p = /^([A-Za-z_]\w*)=\s*(\S+)\s*$/.exec(line);
    if (p && !/^(tnom|temp|method|solver)$/i.test(p[1])) rows.push({ name: p[1], step: "", value: p[2], detail: "" });
  }
  return rows;
}
