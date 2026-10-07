import { useSyncExternalStore } from "react";

/** Minimal observable value. */
export class Emitter {
  private listeners = new Set<() => void>();
  /** Monotonic change counter; handy as a React snapshot. */
  version = 0;

  subscribe = (fn: () => void): (() => void) => {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  };

  emit(): void {
    this.version++;
    for (const l of [...this.listeners]) l();
  }
}

export class Store<T> extends Emitter {
  constructor(private value: T) {
    super();
  }
  get = (): T => this.value;
  set(next: T | ((prev: T) => T)): void {
    const v = typeof next === "function" ? (next as (p: T) => T)(this.value) : next;
    if (Object.is(v, this.value)) return;
    this.value = v;
    this.emit();
  }
}

export function useStore<T>(store: Store<T>): T {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}

/** Re-render when an emitter fires; returns its version. */
export function useEmitter(e: Emitter): number {
  return useSyncExternalStore(
    e.subscribe,
    () => e.version,
    () => e.version,
  );
}
