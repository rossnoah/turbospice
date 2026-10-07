/**
 * Platform pieces mounted once by the app shell: right-click menus, the help
 * panel, the keyboard cheat sheet and (in the browser with the ribbon) the
 * keyboard-driven menu bar; plus startup wiring (settings file, library
 * location for the symbol style, docking floated windows).
 */
import { useEffect, type JSX } from "react";
import { bridge, isTauri } from "../../bridge";
import { installSettingsFile } from "../../settings/persist";
import { pathEnv, setBundledSymDir, settings, updateSettings } from "../../settings/settings";
import { useStore } from "../../util/store";
import { ContextMenuHost } from "../../workspace/ContextMenu";
import { isFloatWindow, listenForDock } from "../../workspace/float";
import { openPath } from "../documents";
import { MenuBar } from "../MenuBar";
import { CheatSheet, HelpPanel } from "./HelpPanel";

let started = false;

/** One-time platform setup; returns a cleanup. */
export function startPlatform(): () => void {
  if (started) return () => undefined;
  started = true;
  const offs: (() => void)[] = [];
  // Where our bundled library lives (the IEC symbol set sits next to it).
  void bridge
    .engine<{ bundled: string | null }>("library_info", { searchPaths: [], libRoot: null })
    .then((info) => {
      setBundledSymDir(info.bundled);
      // Symbols resolved before we knew the IEC folder: reload them.
      if (settings.get().symbolStyle === "iec") updateSettings({ symbolPaths: [...settings.get().symbolPaths] });
    })
    .catch(() => undefined);
  void bridge
    .defaultPaths()
    .then((d) => {
      if (d.home) pathEnv.HOME = d.home;
    })
    .catch(() => undefined);
  if (isTauri && !isFloatWindow) void installSettingsFile().then((off) => offs.push(off));
  if (!isFloatWindow) offs.push(listenForDock(openPath));
  return () => offs.forEach((o) => o());
}

export function PlatformHosts(): JSX.Element {
  const s = useStore(settings);
  // Once per window (StrictMode runs effects twice; the setup must survive that).
  useEffect(() => void startPlatform(), []);
  useEffect(() => {
    document.documentElement.dataset.iconSize = s.iconSize;
  }, [s.iconSize]);
  return (
    <>
      {/* The browser has no native menus: with the ribbon, F10 brings up the menu bar. */}
      {!isTauri && s.uiMode === "ribbon" && <MenuBar transient />}
      <HelpPanel />
      <CheatSheet />
      <ContextMenuHost />
    </>
  );
}
