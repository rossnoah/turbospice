/**
 * TEMPORARY: LTspice `.raw` reader in TypeScript.
 *
 * Used only by the browser dev bridge (`bridge/dev.ts`); the desktop app
 * parses on the Rust side (`src-tauri/src/temp_raw.rs`, later tspice-wave).
 * Delete once the dev bridge can call the engine. Format: re/docs/formats/raw.md.
 */
import { analysisFromPlotname, varKindFromType, type WaveDataset, type WaveRun, type WaveVariable } from "../model/wave";

function findHeaderEnd(bytes: Uint8Array): { header: string; dataOff: number; binary: boolean } {
  const utf16 = bytes.length > 1 && bytes[1] === 0;
  const step = utf16 ? 2 : 1;
  let line = "";
  let header = "";
  for (let i = 0; i + step - 1 < bytes.length; i += step) {
    const c = utf16 ? bytes[i] | (bytes[i + 1] << 8) : bytes[i];
    const ch = String.fromCharCode(c);
    header += ch;
    if (c === 10) {
      const l = line.trim().toLowerCase();
      if (l === "binary:") return { header, dataOff: i + step, binary: true };
      if (l === "values:") return { header, dataOff: i + step, binary: false };
      line = "";
    } else line += ch;
  }
  throw new Error("raw: no Binary:/Values: marker");
}

export function parseStepParams(log: string): [string, number][][] {
  const out: [string, number][][] = [];
  for (const line of log.split(/\r?\n/)) {
    const m = /^\s*\.step\s+(.*)$/.exec(line);
    if (!m) continue;
    const params: [string, number][] = [];
    for (const tok of m[1].trim().split(/\s+/)) {
      const [k, v] = tok.split("=");
      if (k && v !== undefined) {
        const n = parseEngNumber(v);
        if (n !== null) params.push([k, n]);
      }
    }
    out.push(params);
  }
  return out;
}

export function parseEngNumber(s: string): number | null {
  const m = /^([+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?)(.*)$/.exec(s.trim());
  if (!m) return null;
  const base = parseFloat(m[1]);
  const suf = m[2].toLowerCase();
  const mult = suf.startsWith("meg")
    ? 1e6
    : ({ t: 1e12, g: 1e9, k: 1e3, m: 1e-3, u: 1e-6, "µ": 1e-6, n: 1e-9, p: 1e-12, f: 1e-15 } as Record<string, number>)[
        suf[0] ?? ""
      ] ?? 1;
  return base * mult;
}

export function parseRaw(bytes: Uint8Array, logText?: string): WaveDataset {
  const { header, dataOff, binary } = findHeaderEnd(bytes);
  const meta: Record<string, string> = {};
  const variables: WaveVariable[] = [];
  let nvars = 0;
  let npoints = 0;
  let inVars = false;
  for (const raw of header.split("\n")) {
    const line = raw.replace(/\r$/, "");
    if (inVars) {
      if (/^[\t ]/.test(line)) {
        const toks = line.split("\t").filter((t) => t.length > 0);
        if (toks.length >= 3) variables.push({ name: toks[1].trim(), kind: varKindFromType(toks[2].trim()) });
        continue;
      }
      inVars = false;
    }
    const c = line.indexOf(":");
    if (c < 0) continue;
    const key = line.slice(0, c).trim();
    const value = line.slice(c + 1).trim();
    if (key === "Variables") inVars = true;
    else if (key === "No. Variables") nvars = parseInt(value, 10);
    else if (key === "No. Points") npoints = parseInt(value, 10);
    else if (key !== "Binary" && key !== "Values") meta[key] = value;
  }
  if (variables.length !== nvars) throw new Error(`raw: expected ${nvars} variables, got ${variables.length}`);
  const flags = (meta["Flags"] ?? "").toLowerCase().split(/\s+/);
  const complex = flags.includes("complex");
  const double = flags.includes("double");
  const fast = flags.includes("fastaccess");
  const stepped = flags.includes("stepped");
  const analysis = analysisFromPlotname(meta["Plotname"] ?? "");

  const re = Array.from({ length: nvars }, () => new Float64Array(npoints));
  const im = complex ? Array.from({ length: nvars }, () => new Float64Array(npoints)) : undefined;
  let n = npoints;
  if (binary) {
    const dv = new DataView(bytes.buffer, bytes.byteOffset + dataOff, bytes.byteLength - dataOff);
    const width = (v: number) => (complex ? 16 : double || v === 0 ? 8 : 4);
    let rec = 0;
    for (let v = 0; v < nvars; v++) rec += width(v);
    n = Math.min(npoints, Math.floor(dv.byteLength / Math.max(rec, 1)));
    let off = 0;
    if (fast && !complex) {
      for (let v = 0; v < nvars; v++) {
        const w = width(v);
        for (let p = 0; p < n; p++, off += w) re[v][p] = w === 8 ? dv.getFloat64(off, true) : dv.getFloat32(off, true);
      }
    } else {
      for (let p = 0; p < n; p++) {
        for (let v = 0; v < nvars; v++) {
          if (complex) {
            re[v][p] = dv.getFloat64(off, true);
            im![v][p] = dv.getFloat64(off + 8, true);
            off += 16;
          } else if (width(v) === 8) {
            re[v][p] = dv.getFloat64(off, true);
            off += 8;
          } else {
            re[v][p] = dv.getFloat32(off, true);
            off += 4;
          }
        }
      }
    }
  } else {
    const body = bytes.subarray(dataOff);
    const text = new TextDecoder(body.length > 1 && body[1] === 0 ? "utf-16le" : "utf-8").decode(body);
    const toks = text.split(/\s+/).filter(Boolean);
    let t = 0;
    let p = 0;
    for (; p < npoints && t < toks.length; p++) {
      t++; // point index
      for (let v = 0; v < nvars; v++) {
        const [a, b] = (toks[t++] ?? "NaN").split(",");
        re[v][p] = parseFloat(a);
        if (im) im[v][p] = parseFloat(b ?? "0");
      }
    }
    n = p;
  }
  if (analysis === "tran") for (let p = 0; p < n; p++) re[0][p] = Math.abs(re[0][p]);

  const hasAxis = analysis !== "op" && analysis !== "tf";
  const bounds = [0];
  if (stepped && hasAxis && n > 1) {
    const first = re[0][0];
    for (let i = 1; i < n; i++) if (re[0][i] === first && re[0][i - 1] !== first) bounds.push(i);
  } else if (stepped && !hasAxis) {
    for (let i = 1; i < n; i++) bounds.push(i);
  }
  bounds.push(n);
  const steps = logText ? parseStepParams(logText) : [];
  const runs: WaveRun[] = [];
  for (let k = 0; k + 1 < bounds.length; k++) {
    const a = bounds[k];
    const b = bounds[k + 1];
    runs.push({
      params: steps.length === bounds.length - 1 ? steps[k] : [],
      points: b - a,
      re: re.map((c) => c.slice(a, b)),
      im: im?.map((c) => c.slice(a, b)),
    });
  }
  return {
    title: meta["Title"] ?? "",
    analysis,
    complex,
    logX: flags.includes("log"),
    variables,
    runs,
    meta,
  };
}
