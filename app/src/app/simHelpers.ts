/**
 * Pure helpers of the simulation workflow (simulate.ts): progress text,
 * Clear Waveforms clipping, `.meas` summaries and stepped-measurement
 * datasets, log locations and sibling source files. No I/O, so they are
 * unit-tested directly.
 */
import type { MeasValue } from "../bridge/engine";
import type { AnalysisKind, WaveDataset, WaveRun } from "../model/wave";
import { formatEng } from "../util/units";
import { clipDigital } from "../waveform/logic";

// ---------------------------------------------------------------- progress

/**
 * A run's wall time for people: "3 ms" under a second ("under 1 ms" when it
 * rounds to nothing), else seconds with two decimals ("1.25 s").
 */
export function formatElapsed(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return "—";
  if (ms < 1) return "under 1 ms";
  if (Math.round(ms) < 1000) return `${Math.round(ms)} ms`;
  return `${(ms / 1000).toFixed(2)} s`;
}

/** Name and unit of an analysis's independent variable. */
export function axisOf(kind: AnalysisKind | null | undefined): { name: string; unit: string } {
  switch (kind) {
    case "tran":
      return { name: "t", unit: "s" };
    case "ac":
    case "noise":
      return { name: "f", unit: "Hz" };
    case "dc":
      return { name: "x", unit: "" };
    default:
      return { name: "x", unit: "" };
  }
}

/** The analysis kind of a directive line (`.tran 1m` → tran). */
export function kindOfDirective(line: string | null | undefined): AnalysisKind | null {
  const m = /^\s*\.(tran|ac|dc|op|noise|tf)\b/i.exec(line ?? "");
  return m ? (m[1].toLowerCase() as AnalysisKind) : null;
}

export interface ProgressParts {
  kind: AnalysisKind | null;
  x: number | null;
  xEnd: number | null;
  step: number;
  steps: number;
  elapsedMs: number;
  fraction: number | null;
}

/** "t = 412µs / 1.2ms · step 3/22 · 2.9 s" (parts that are unknown are left out). */
export function progressText(p: ProgressParts): string {
  const parts: string[] = [];
  const ax = axisOf(p.kind);
  if (p.x !== null && Number.isFinite(p.x) && p.kind !== "op" && p.kind !== "tf") {
    const end = p.xEnd !== null && Number.isFinite(p.xEnd) ? ` / ${formatEng(p.xEnd, ax.unit, 3)}` : "";
    parts.push(`${ax.name} = ${formatEng(p.x, ax.unit, 3)}${end}`);
  } else if (p.fraction !== null) parts.push(`${Math.round(Math.max(0, Math.min(1, p.fraction)) * 100)}%`);
  if (p.steps > 1) parts.push(`step ${Math.max(1, p.step)}/${p.steps}`);
  parts.push(`${(p.elapsedMs / 1000).toFixed(1)} s`);
  return parts.join(" · ");
}

/** "Stopped at t = 5.02ms" for a stopped run. */
export function stoppedText(kind: AnalysisKind | null, at: number | null | undefined): string {
  if (at === null || at === undefined || !Number.isFinite(at)) return "Stopped";
  const ax = axisOf(kind);
  return `Stopped at ${ax.name} = ${formatEng(at, ax.unit, 4)}`;
}

// ---------------------------------------------------------------- Clear Waveforms

/**
 * Drop every point before `x0` (Clear Waveforms while running): runs that
 * ended before it disappear, the current one keeps its tail.
 */
export function clipBefore(ds: WaveDataset, x0: number): WaveDataset {
  const runs: WaveRun[] = [];
  for (const r of ds.runs) {
    const axis = r.re[0];
    let i = 0;
    while (i < r.points && axis[i] < x0) i++;
    if (i >= r.points) continue;
    if (i === 0) {
      runs.push(r);
      continue;
    }
    runs.push({
      params: r.params,
      points: r.points - i,
      re: r.re.map((c) => c.subarray(i, r.points)),
      im: r.im?.map((c) => c.subarray(i, r.points)),
      digital: r.digital?.map((d) => clipDigital(d, x0)),
    });
  }
  return { ...ds, runs, xSpan: ds.xSpan ? { min: Math.max(ds.xSpan.min, x0), max: ds.xSpan.max } : ds.xSpan };
}

// ---------------------------------------------------------------- .meas

/** The display value of one measurement. */
export function measValueText(m: MeasValue): string {
  if (!m.ok) return "FAILED";
  if (m.text) return m.text;
  if (m.value !== undefined) return formatEng(m.value, "", 4);
  if (m.mag_db !== undefined) return `${m.mag_db.toFixed(2)} dB, ${(m.phase_deg ?? 0).toFixed(1)}°`;
  return "?";
}

/** "vmax=992.3m, trise=1.2µ (+3 more)" for the success toast; null without measurements. */
export function measSummary(ms: readonly MeasValue[], max = 2): string | null {
  if (!ms.length) return null;
  const names = [...new Set(ms.map((m) => m.name))];
  const stepped = ms.some((m) => m.step > 0);
  const shown = names.slice(0, max).map((n) => {
    const rows = ms.filter((m) => m.name === n);
    if (stepped && rows.length > 1) return `${n}: ${rows.length} steps`;
    return `${n}=${measValueText(rows[0])}`;
  });
  const more = names.length > max ? ` (+${names.length - max} more)` : "";
  return `${shown.join(", ")}${more}`;
}

/** Names of measurements with a numeric value in more than one step. */
export function steppedMeasNames(ms: readonly MeasValue[]): string[] {
  const count = new Map<string, number>();
  for (const m of ms) if (m.ok && numeric(m) !== null) count.set(m.name, (count.get(m.name) ?? 0) + 1);
  return [...count].filter(([, n]) => n > 1).map(([k]) => k);
}

function numeric(m: MeasValue): number | null {
  if (m.value !== undefined) return m.value;
  if (m.mag_db !== undefined) return m.mag_db;
  if (m.re !== undefined) return m.re;
  return null;
}

/**
 * A dataset of stepped `.meas` results against the step parameter (the
 * first one that varies), one variable per measurement, for plotting.
 * Null when there is nothing stepped to plot.
 */
export function measDataset(ms: readonly MeasValue[], names = steppedMeasNames(ms), title = "Measurements"): WaveDataset | null {
  if (!names.length) return null;
  const steps = [...new Set(ms.map((m) => m.step))].sort((a, b) => a - b);
  const paramsOf = (s: number) => ms.find((m) => m.step === s)?.params ?? {};
  // the first parameter that changes between steps
  const keys = Object.keys(paramsOf(steps[0]));
  const xKey = keys.find((k) => new Set(steps.map((s) => paramsOf(s)[k])).size > 1) ?? keys[0] ?? null;
  const xs = steps.map((s) => (xKey ? (paramsOf(s)[xKey] ?? s + 1) : s + 1));
  const order = xs.map((_, i) => i).sort((a, b) => xs[a] - xs[b]);
  const re: Float64Array[] = [Float64Array.from(order.map((i) => xs[i]))];
  for (const n of names) {
    re.push(
      Float64Array.from(
        order.map((i) => {
          const m = ms.find((x) => x.name === n && x.step === steps[i]);
          const v = m && m.ok ? numeric(m) : null;
          return v === null ? NaN : v;
        }),
      ),
    );
  }
  return {
    title,
    analysis: "dc",
    complex: false,
    logX: false,
    variables: [{ name: xKey ?? "step", kind: "other" }, ...names.map((n) => ({ name: n, kind: "other" as const }))],
    runs: [{ params: [], points: steps.length, re }],
    meta: { "Measurement plot": names.join(", ") },
  };
}

// ---------------------------------------------------------------- log locations

export interface LogLocation {
  /** Character range of `file(line:col)` in the text. */
  start: number;
  end: number;
  file: string;
  line: number;
  col?: number;
}

/** `file(12:3)` and `file(12)` references in log text (compiler-style locations). */
export function logLocations(text: string): LogLocation[] {
  const out: LogLocation[] = [];
  const re = /((?:[A-Za-z]:)?[^\s():]*[^\s():.][^\s():]*\.[A-Za-z0-9]+)\((\d+)(?::(\d+))?\)/g;
  for (const m of text.matchAll(re)) {
    out.push({ start: m.index!, end: m.index! + m[0].length, file: m[1], line: Number(m[2]), col: m[3] ? Number(m[3]) : undefined });
  }
  return out;
}

// ---------------------------------------------------------------- files

/** Strip the extension (`/a/b.op.raw` → `/a/b`, `/a/b.log` → `/a/b`). */
export function stemOf(path: string): string {
  return path.replace(/(\.op)?\.[^./\\]+$/i, "");
}

/** Source files a results/log/netlist file may belong to, most likely first. */
export function siblingSources(path: string): string[] {
  const stem = stemOf(path);
  const ext = path.slice(stem.length).toLowerCase();
  const out = [`${stem}.asc`, `${stem}.cir`, `${stem}.net`, `${stem}.sp`];
  return out.filter((p) => p.toLowerCase() !== path.toLowerCase() || ext === "");
}

/** `.include`/`.inc`/`.lib` file names in netlist text, in order. */
export function includeFiles(text: string): string[] {
  const out: string[] = [];
  for (const l of text.split("\n")) {
    const m = /^\s*\.(?:include|inc|lib)\s+(?:"([^"]+)"|(\S+))/i.exec(l);
    if (m) out.push(m[1] ?? m[2]);
  }
  return out;
}

/** Resolve `name` against `dir` (absolute names are kept). */
export function resolveAgainst(dir: string, name: string): string {
  if (/^([A-Za-z]:)?[\\/]/.test(name)) return name;
  const sep = dir.includes("\\") && !dir.includes("/") ? "\\" : "/";
  return `${dir.replace(/[\\/]$/, "")}${sep}${name}`;
}

/**
 * The SPICE log as the log panel shows it. LTspice writes
 * `.OP point found by inspection.` twice per solve (re/docs/spec/answers.md,
 * "How often the log prints…"), and the `.log` file keeps that for
 * compatibility; the panel shows the line once. Other lines are untouched.
 */
export function logForDisplay(text: string): string {
  return text.replace(/^(\.OP point found by inspection\.)(\r?\n\1)+$/gm, "$1");
}
