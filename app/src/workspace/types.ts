import type { FileFilter } from "../bridge/types";
import type { Context } from "../commands/registry";
import { Emitter } from "../util/store";

export type DocKind = "schematic" | "symbol" | "waveform" | "netlist" | "log" | "welcome";

/**
 * One open document (tab). Each editor implements this; the shell uses it for
 * tabs, titles, dirty markers, save, the status bar and keyboard context.
 */
export abstract class DocController {
  private static seq = 0;
  readonly id: string;
  abstract readonly kind: DocKind;
  abstract readonly context: Context;
  /** Fires when anything the shell shows (title, dirty, status) changes. */
  readonly changed = new Emitter();
  path: string | null;
  /** Untitled documents (e.g. opened from an example): the file name Save suggests. */
  suggestedName: string | null = null;

  constructor(path: string | null) {
    DocController.seq += 1;
    this.id = `doc${DocController.seq}`;
    this.path = path;
  }

  abstract title(): string;
  isDirty(): boolean {
    return false;
  }
  /** File filters for Save As; undefined = not saveable. */
  saveFilters(): FileFilter[] | undefined {
    return undefined;
  }
  /**
   * A file of the library we ship (e.g. a bundled symbol): Save offers a
   * copy in the user's own folder instead of writing it in place.
   */
  isShippedLibraryFile(): Promise<boolean> {
    return Promise.resolve(false);
  }
  /** Write to `path` (Save / Save As). */
  async save(_path: string): Promise<void> {
    throw new Error("This document can't be saved");
  }
  /** Short status text for the status bar (mode, cursor position...). */
  statusText(): string {
    return "";
  }
  /** Called when the tab gains focus (e.g. to focus a canvas). */
  focus(): void {}
  /**
   * End the current tool mode (wire, place, delete, zoom box…), as when the
   * user switches documents, opens a dialog or starts a run. A floating
   * directive waiting to be placed is kept.
   */
  endMode(): void {}
  dispose(): void {}
}
