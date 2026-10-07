/**
 * Decoder for the TSWV binary dataset format produced by
 * `app/src-tauri/src/wave.rs` (see that file for the layout).
 */
import type { AnalysisKind, VarKind, WaveDataset, WaveRun } from "../model/wave";

interface Header {
  title: string;
  analysis: AnalysisKind;
  complex: boolean;
  variables: { name: string; kind: VarKind }[];
  runs: { params: [string, number][]; points: number }[];
  meta: [string, string][];
}

export function decodeWaveBin(buf: ArrayBuffer, path?: string): WaveDataset {
  const dv = new DataView(buf);
  const magic = String.fromCharCode(dv.getUint8(0), dv.getUint8(1), dv.getUint8(2), dv.getUint8(3));
  if (magic !== "TSWV") throw new Error("not a TSWV buffer");
  const version = dv.getUint32(4, true);
  if (version !== 1) throw new Error(`unsupported TSWV version ${version}`);
  const jsonLen = dv.getUint32(8, true);
  const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 12, jsonLen))) as Header;
  let off = Math.ceil((12 + jsonLen) / 8) * 8;
  const nv = header.variables.length;
  const runs: WaveRun[] = header.runs.map((r) => {
    const re: Float64Array[] = [];
    const im: Float64Array[] = [];
    for (let v = 0; v < nv; v++) {
      re.push(new Float64Array(buf, off, r.points));
      off += r.points * 8;
      if (header.complex) {
        im.push(new Float64Array(buf, off, r.points));
        off += r.points * 8;
      }
    }
    return { params: r.params, points: r.points, re, im: header.complex ? im : undefined };
  });
  const meta = Object.fromEntries(header.meta);
  const flags = (meta["Flags"] ?? "").split(/\s+/);
  return {
    title: header.title,
    analysis: header.analysis,
    complex: header.complex,
    logX: flags.includes("log"),
    variables: header.variables,
    runs,
    meta,
    path,
  };
}
