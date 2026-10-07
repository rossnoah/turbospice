/**
 * Snapshot undo/redo. Snapshots are treated as immutable, so dirty tracking
 * is an identity comparison against the snapshot that was last saved.
 */
export class History<T> {
  private past: T[] = [];
  private future: T[] = [];
  private saved: T;

  constructor(
    private current: T,
    private limit = 500,
  ) {
    this.saved = current;
  }

  get present(): T {
    return this.current;
  }

  /** Undo depth (Drafting options); older steps are dropped. */
  setLimit(n: number): void {
    this.limit = Math.max(1, Math.floor(n));
    while (this.past.length > this.limit) this.past.shift();
  }

  push(next: T): void {
    if (next === this.current) return;
    this.past.push(this.current);
    while (this.past.length > this.limit) this.past.shift();
    this.future = [];
    this.current = next;
  }

  undo(): boolean {
    const prev = this.past.pop();
    if (prev === undefined) return false;
    this.future.push(this.current);
    this.current = prev;
    return true;
  }

  redo(): boolean {
    const next = this.future.pop();
    if (next === undefined) return false;
    this.past.push(this.current);
    this.current = next;
    return true;
  }

  canUndo(): boolean {
    return this.past.length > 0;
  }

  canRedo(): boolean {
    return this.future.length > 0;
  }

  markSaved(): void {
    this.saved = this.current;
  }

  isDirty(): boolean {
    return this.saved !== this.current;
  }
}
