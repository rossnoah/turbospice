import { devBridge } from "./dev";
import { tauriBridge } from "./tauri";
import type { EngineBridge } from "./types";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** The active engine bridge for this runtime. */
export const bridge: EngineBridge = isTauri ? tauriBridge : devBridge;

export type * from "./types";

export function dirname(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i > 0 ? p.slice(0, i) : p;
}

export function basename(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i >= 0 ? p.slice(i + 1) : p;
}

export function extname(p: string): string {
  const b = basename(p);
  const i = b.lastIndexOf(".");
  return i > 0 ? b.slice(i).toLowerCase() : "";
}

export function withExt(p: string, ext: string): string {
  const b = basename(p);
  const i = b.lastIndexOf(".");
  return i > 0 ? p.slice(0, p.length - (b.length - i)) + ext : p + ext;
}
