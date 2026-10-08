/**
 * Snapshot undo/redo. Snapshots are treated as immutable, so dirty tracking
 * is an identity comparison against the snapshot that was last saved.
 *
 * Each step can carry a label naming the change (agent edits are labelled
 * `Agent: place R1`); `undoLabel()` / `redoLabel()` name the step Undo or
 * Redo would revert or reapply.
 */
export class History<T> {
  private past: T[] = [];
  private future: T[] = [];
  /** Label of the change from `past[i]` to the state after it. */
  private pastLabels: string[] = [];
  private futureLabels: string[] = [];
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
    this.trim();
  }

  private trim(): void {
    while (this.past.length > this.limit) {
      this.past.shift();
      this.pastLabels.shift();
    }
  }

  push(next: T, label = ""): void {
    if (next === this.current) return;
    this.past.push(this.current);
    this.pastLabels.push(label);
    this.trim();
    this.future = [];
    this.futureLabels = [];
    this.current = next;
  }

  undo(): boolean {
    const prev = this.past.pop();
    if (prev === undefined) return false;
    this.future.push(this.current);
    this.futureLabels.push(this.pastLabels.pop() ?? "");
    this.current = prev;
    return true;
  }

  redo(): boolean {
    const next = this.future.pop();
    if (next === undefined) return false;
    this.past.push(this.current);
    this.pastLabels.push(this.futureLabels.pop() ?? "");
    this.current = next;
    return true;
  }

  canUndo(): boolean {
    return this.past.length > 0;
  }

  canRedo(): boolean {
    return this.future.length > 0;
  }

  /** Label of the step Undo would revert ("" if unlabelled or none). */
  undoLabel(): string {
    return this.pastLabels.at(-1) ?? "";
  }

  /** Label of the step Redo would reapply. */
  redoLabel(): string {
    return this.futureLabels.at(-1) ?? "";
  }

  markSaved(): void {
    this.saved = this.current;
  }

  isDirty(): boolean {
    return this.saved !== this.current;
  }
}
