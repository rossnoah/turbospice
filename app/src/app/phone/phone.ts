/**
 * Phone layout: below a tablet's width (or a phone held sideways) the app
 * swaps the ribbon, docks and status bar for an app bar, a bottom tool bar
 * and sheets (PhoneShell.tsx). Desktop and tablet layouts are unchanged.
 *
 * `phoneLayout` follows a media query; `phoneSheet` is the sheet showing
 * (the ribbon's commands, a dock panel, or the open documents).
 */
import { Store } from "../../util/store";

/** Narrow windows, and touch screens too short for the ribbon (a phone in landscape). */
export const PHONE_QUERY = "(max-width: 640px), (max-height: 480px) and (pointer: coarse)";

const mq = typeof window !== "undefined" && typeof window.matchMedia === "function" ? window.matchMedia(PHONE_QUERY) : null;

export const phoneLayout = new Store<boolean>(mq?.matches ?? false);
mq?.addEventListener?.("change", (e) => phoneLayout.set(e.matches));

export function isPhone(): boolean {
  return phoneLayout.get();
}

/** Touch is the primary input (bigger hit areas, long-press menus). */
export function coarsePointer(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(pointer: coarse)").matches;
}

/** Tiled documents (a schematic and its plot): all of them stacked, or only the focused one. */
export const phoneSplit = new Store<"all" | "one">("all");

export type PhoneSheet = { kind: "tools" } | { kind: "panel"; id: string } | { kind: "docs" } | null;

export const phoneSheet = new Store<PhoneSheet>(null);

export function openPhoneSheet(s: PhoneSheet): void {
  phoneSheet.set(s);
}

export function closePhoneSheet(): void {
  phoneSheet.set(null);
}
