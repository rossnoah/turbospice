/**
 * Symbol resolution and caching. Symbols are resolved and parsed by the Rust
 * engine (`tspice-schematic`'s library: schematic folder, then the configured
 * search paths), in batches, and the schematic renders progressively as they
 * arrive. Built-in symbols are the fallback when the library has no match.
 */
import { loadSymbols } from "../bridge/engine";
import type { SymbolDef } from "../model/schematic";
import { libArgs } from "../settings/settings";
import { Emitter } from "../util/store";
import { builtinSymbol } from "./builtinSymbols";

/** `undefined` = still loading, `null` = unresolved. */
export type SymbolLookup = (name: string) => SymbolDef | null | undefined;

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

  private batch: { names: string[]; waiters: ((d: SymbolDef | null) => void)[] } | null = null;

  /** Queue a name for the next batched engine call. */
  private resolve(name: string): Promise<SymbolDef | null> {
    return new Promise((resolve) => {
      if (!this.batch) {
        const batch = { names: [] as string[], waiters: [] as ((d: SymbolDef | null) => void)[] };
        this.batch = batch;
        queueMicrotask(() => {
          if (this.batch === batch) this.batch = null;
          void this.flush(batch.names, batch.waiters);
        });
      }
      this.batch.names.push(name);
      this.batch.waiters.push(resolve);
    });
  }

  private async flush(names: string[], waiters: ((d: SymbolDef | null) => void)[]): Promise<void> {
    let defs: (SymbolDef | null)[] = [];
    try {
      defs = await loadSymbols(names, this.schematicDir(), libArgs());
    } catch (e) {
      console.warn("symbol resolution failed", e);
    }
    names.forEach((n, i) => waiters[i](defs[i] ?? builtinSymbol(n)));
  }

  /** Symbols already resolved elsewhere (the first-run example's, resolved at build time). */
  seed(defs: SymbolDef[]): void {
    for (const d of defs) this.entries.set(normalizeSymbolName(d.name), d);
    this.queueEmit();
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
