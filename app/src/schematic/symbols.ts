/**
 * Symbol resolution and caching. Library symbols are resolved through the
 * bridge (schematic folder, then the configured search paths), read, decoded
 * and parsed lazily; the schematic renders progressively as they arrive.
 * Built-in symbols are the fallback when the library has no match.
 */
import { bridge } from "../bridge";
import type { SymbolDef } from "../model/schematic";
import { settings } from "../settings/settings";
import { parseAsy } from "../temp/asy";
import { decodeText } from "../util/textio";
import { Emitter } from "../util/store";
import { builtinSymbol } from "./builtinSymbols";

/** `undefined` = still loading, `null` = unresolved. */
export type SymbolLookup = (name: string) => SymbolDef | null | undefined;

/** Parsed `.asy` files by absolute path, shared by every open schematic. */
const fileCache = new Map<string, Promise<SymbolDef | null>>();

function loadFile(path: string, name: string): Promise<SymbolDef | null> {
  let p = fileCache.get(path);
  if (!p) {
    p = bridge
      .readFile(path)
      .then((bytes) => parseAsy(decodeText(bytes).text, name, path))
      .catch((e: unknown) => {
        console.warn(`failed to load symbol ${path}`, e);
        fileCache.delete(path);
        return null;
      });
    fileCache.set(path, p);
  }
  return p;
}

export function normalizeSymbolName(name: string): string {
  return name.replace(/[\\/]+/g, "/").toLowerCase();
}

export class SymbolLibrary {
  readonly changed = new Emitter();
  private entries = new Map<string, SymbolDef | null>();
  private pending = new Map<string, Promise<SymbolDef | null>>();
  private generation = 0;
  private emitQueued = false;

  constructor(private readonly schematicDir: () => string | null) {}

  /** Synchronous lookup for rendering; starts loading on a miss. */
  get: SymbolLookup = (name) => {
    const k = normalizeSymbolName(name);
    if (this.entries.has(k)) return this.entries.get(k);
    void this.load(name);
    return undefined;
  };

  /** Resolve a symbol, preferring the library, then the built-ins. */
  load(name: string): Promise<SymbolDef | null> {
    const k = normalizeSymbolName(name);
    if (this.entries.has(k)) return Promise.resolve(this.entries.get(k) ?? null);
    let p = this.pending.get(k);
    if (p) return p;
    const gen = this.generation;
    p = this.resolve(name).then((def) => {
      if (gen === this.generation) {
        this.entries.set(k, def);
        this.pending.delete(k);
        this.queueEmit();
      }
      return def;
    });
    this.pending.set(k, p);
    return p;
  }

  private async resolve(name: string): Promise<SymbolDef | null> {
    let path: string | null = null;
    try {
      path = await bridge.resolveSymbol(name, this.schematicDir(), settings.get().symbolPaths);
    } catch (e) {
      console.warn(`symbol resolution failed for ${name}`, e);
    }
    if (path) {
      const def = await loadFile(path, name);
      if (def) return def;
    }
    return builtinSymbol(name);
  }

  /** Forget everything (search paths or the schematic folder changed). */
  invalidate(): void {
    this.generation++;
    this.entries.clear();
    this.pending.clear();
    this.queueEmit();
  }

  private queueEmit(): void {
    if (this.emitQueued) return;
    this.emitQueued = true;
    queueMicrotask(() => {
      this.emitQueued = false;
      this.changed.emit();
    });
  }
}
