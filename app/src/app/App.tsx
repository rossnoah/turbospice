import { useEffect } from "react";
import { bridge, isTauri, isWeb } from "../bridge";
import { installWebPage } from "../bridge/web/page";
import { executeCommand, onCommandRun, registerCommands, type Context } from "../commands/registry";
import { initAnalytics, track, trackCommand } from "./analytics";
import { exampleEntries, FIRST_RUN_EXAMPLE, firstRunOpening, openExampleCopy } from "./help/Examples";
import { exampleFromSearch, withoutExample } from "./help/exampleSlug";
import { modalOpened } from "../ui/modal";
import { setupSchematic, simState } from "./simulate";
import { backstageOpen } from "./ribbon/Backstage";
import { NetlistController, netlistCommands } from "../netlist";
import { SchematicController, schematicCommands } from "../schematic";
import { schematicImageHost } from "../schematic/exportImage";
import { renderCommands } from "../schematic/renderSettings";
import { docOpener } from "../schematic/controller";
import { symbolCommands } from "../symbol/commands";
import { SymbolController } from "../symbol/controller";
import { notify } from "../ui/toast";
import { settings, updateSettings } from "../settings/settings";
import { applyTheme } from "../styles/theme";
import { ModalHost } from "../ui/modal";
import { ToastHost } from "../ui/toast";
import { useEmitter, useStore } from "../util/store";
import { WaveformController, waveCommands } from "../waveform";
import { workspace } from "../workspace/workspace";
import { startAgentBridge } from "./agent";
import { appCommands } from "./appCommands";
import { closeAll, openPath } from "./documents";
import { installKeyboard, runDeduped } from "./keyboard";
import { MenuBar } from "./MenuBar";
import { installNativeMenu } from "./nativeMenu";
import { installUpdateCheck } from "./updater";
import { CommandPalette } from "./palette";
import { StatusBar } from "./StatusBar";
import { BackToRibbon, Toolbar } from "./Toolbar";
import { WorkspaceView } from "./WorkspaceView";
import { DockLayout } from "./layout/DockLayout";
import { registerBuiltinPanels } from "./panels/builtinPanels";
import { Ribbon } from "./ribbon/Ribbon";
import { TooltipHost } from "../ui/tooltip";
import { PlatformHosts } from "./help/PlatformHosts";
import { DRAG_REGION, macOverlayTitlebar, useFullscreen } from "./titlebar";
import { phoneLayout } from "./phone/phone";
import { PhoneShell } from "./phone/PhoneShell";

const imageHostOf = (c: SchematicController | null) => (c ? schematicImageHost(c) : null);

/**
 * The document a `context` command acts on: the focused doc when it is that
 * kind, else the most recently focused visible one (workspace.targetDoc).
 */
function target<T>(cls: abstract new (...a: never[]) => T, context: Context): () => T | null {
  return () => {
    const d = workspace.targetDoc(context);
    return d instanceof cls ? (d as T) : null;
  };
}

let initialized = false;
/** The title last given to the native window (the config default may differ). */
let nativeTitle = "";

/** One-time setup: commands, theme, first-run defaults. */
export function initApp(): void {
  if (initialized) return;
  initialized = true;
  applyTheme();
  initAnalytics();
  onCommandRun(trackCommand);
  registerBuiltinPanels();
  // Before the first render, so the start page doesn't flash.
  openFirstRunExample();
  registerCommands(appCommands());
  const schematic = target(SchematicController, "schematic");
  registerCommands(
    schematicCommands(
      schematic,
      // Setup commands (Configure Analysis, .step, Directive) act on the visible
      // schematic, or the source schematic of the active plot or netlist.
      () => schematic() ?? setupSchematic(),
      (c) => workspace.activate(c.id),
    ),
  );
  registerCommands(renderCommands(() => imageHostOf(schematic())));
  registerCommands(waveCommands(target(WaveformController, "waveform")));
  registerCommands(netlistCommands(target(NetlistController, "netlist")));
  registerCommands(symbolCommands(target(SymbolController, "symbol"), schematic));
  // Opening a dialog or the backstage, or starting a run, ends every tool.
  const endModes = () => workspace.allDocs().forEach((d) => d.endMode());
  modalOpened.subscribe(endModes);
  backstageOpen.subscribe(() => backstageOpen.get() && endModes());
  let wasRunning = false;
  simState.subscribe(() => {
    const running = simState.get().running;
    if (running && !wasRunning) endModes();
    wasRunning = running;
  });
  // Dev builds: let Playwright scripts reach the workspace (scripts/screenshots.mjs).
  if (import.meta.env.DEV) (window as unknown as { __tspice: unknown }).__tspice = { workspace, executeCommand };
  // First run: pick up detected symbol folders and (on dev machines) the oracle.
  bridge
    .defaultPaths()
    .then((d) => {
      const s = settings.get();
      const patch: Partial<typeof s> = {};
      if (!s.ltspiceLibDetected) {
        patch.ltspiceLibDetected = true;
        if (!s.ltspiceLib && d.lib_roots.length) patch.ltspiceLib = d.lib_roots[0];
      }
      // Older settings listed the LTspice `lib/sym` folder as a search path.
      const lib = patch.ltspiceLib ?? s.ltspiceLib;
      if (lib) {
        const sym = `${lib.replace(/[\\/]+$/, "")}/sym`;
        const kept = s.symbolPaths.filter((p) => p.replace(/[\\/]+$/, "") !== sym);
        if (kept.length !== s.symbolPaths.length) patch.symbolPaths = kept;
      }
      if (Object.keys(patch).length) updateSettings(patch);
    })
    .catch(() => undefined);
  window.addEventListener("tspice:open", (e) => void openPath((e as CustomEvent<string>).detail));
  // Hierarchy: blocks open their sheet as an instance of the parent schematic.
  docOpener.openPath = openPath;
  docOpener.openSheet = async (path, ctx) => {
    const existing = workspace.allDocs().find((d) => d instanceof SchematicController && d.path === path && d.instance?.parent === ctx.parent && d.instance.prefix === ctx.prefix);
    if (existing) {
      workspace.activate(existing.id);
      return;
    }
    try {
      const doc = await SchematicController.open(path);
      doc.instance = ctx;
      workspace.open(doc);
    } catch (e) {
      notify(`Couldn't open ${path}: ${e instanceof Error ? e.message : String(e)}`, "error");
    }
  };
}

/** Classic UI on macOS: a slim title strip under the traffic lights (the ribbon has its own). */
function OverlayTitle() {
  useEmitter(workspace.changed);
  const d = workspace.activeDoc();
  return (
    <div className="ts-overlay-title" {...DRAG_REGION}>
      {d ? `${d.isDirty() ? "● " : ""}${d.title()} - TurboSpice` : "TurboSpice"}
    </div>
  );
}

/**
 * A first visit opens an example ready to run (Run plots its output) instead
 * of the empty start page. Once only, and not under automation, whose
 * scripts expect the start page. Waits a moment so a file the desktop app was
 * launched with opens instead.
 */
function openFirstRunExample(): void {
  if (openLinkedExample()) return;
  if (settings.get().firstExampleOpened || navigator.webdriver) return;
  const e = exampleEntries().find((x) => x.file === FIRST_RUN_EXAMPLE);
  if (!e) return;
  // The browser shows "Opening…" instead of the start page while the engine downloads.
  if (!isTauri) firstRunOpening.set(e.title);
  setTimeout(
    () => {
      if (settings.get().firstExampleOpened || workspace.allDocs().length) return firstRunOpening.set(null);
      updateSettings({ firstExampleOpened: true });
      void openExampleCopy(e)
        .then((doc) => {
          if (!doc) return;
          track("first_run_example", { example: e.file });
          doc.focus();
        })
        .catch(() => undefined)
        .finally(() => firstRunOpening.set(null));
    },
    isTauri ? 500 : 0,
  );
}

/**
 * `/?example=<slug>`: the site's example pages link here (build/site). Opens
 * that example and takes the parameter off the address, so a reload doesn't
 * open it again. In place of the first-run example.
 */
function openLinkedExample(): boolean {
  if (isTauri) return false;
  const all = exampleEntries();
  const file = exampleFromSearch(location.search, all.map((x) => x.file));
  const e = all.find((x) => x.file === file);
  if (!e) return false;
  history.replaceState(history.state, "", location.pathname + withoutExample(location.search) + location.hash);
  firstRunOpening.set(e.title);
  updateSettings({ firstExampleOpened: true });
  void openExampleCopy(e)
    .then((doc) => {
      if (!doc) return;
      track("linked_example", { example: e.file });
      doc.focus();
    })
    .catch(() => undefined)
    .finally(() => firstRunOpening.set(null));
  return true;
}

export function App() {
  const s = useStore(settings);
  const fullscreen = useFullscreen();
  const phone = useStore(phoneLayout);

  useEffect(() => installKeyboard(), []);
  useEffect(() => (isTauri ? installNativeMenu() : undefined), []);
  useEffect(() => installUpdateCheck(), []);

  // Window title follows the active document.
  useEffect(() => {
    const update = () => {
      const d = workspace.activeDoc();
      const title = d ? `${d.isDirty() ? "● " : ""}${d.title()} - TurboSpice` : "TurboSpice";
      if (document.title !== title || nativeTitle !== title) {
        document.title = title;
        nativeTitle = title;
        if (isTauri) {
          import("@tauri-apps/api/window").then(({ getCurrentWindow }) => getCurrentWindow().setTitle(title)).catch(() => undefined);
        }
      }
    };
    update();
    return workspace.changed.subscribe(update);
  }, []);

  // Agents attached over MCP work on these documents.
  useEffect(() => {
    let stop: (() => void) | null = null;
    let gone = false;
    void startAgentBridge().then((s) => (gone ? s() : (stop = s)));
    return () => {
      gone = true;
      stop?.();
    };
  }, []);

  // Desktop: drag & drop files, and confirm closing with unsaved changes.
  useEffect(() => {
    if (!isTauri) return;
    const offs: (() => void)[] = [];
    let closing = false;
    void (async () => {
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      offs.push(
        await getCurrentWebview().onDragDropEvent((ev) => {
          if (ev.payload.type === "drop") for (const p of ev.payload.paths) void openPath(p);
        }),
      );
      // Files from the command line, Finder/Explorer, or a second launch.
      const { invoke } = await import("@tauri-apps/api/core");
      const { listen } = await import("@tauri-apps/api/event");
      const drain = () =>
        invoke<string[]>("take_pending_opens")
          .then((ps) => ps.forEach((p) => void openPath(p)))
          .catch(() => undefined);
      offs.push(await listen("open-files", drain));
      void drain();
      const win = getCurrentWindow();
      offs.push(
        await win.onCloseRequested(async (ev) => {
          if (closing || !workspace.allDocs().some((d) => d.isDirty())) return;
          ev.preventDefault();
          if (await closeAll()) {
            closing = true;
            await win.destroy();
          }
        }),
      );
    })();
    return () => offs.forEach((o) => o());
  }, []);

  // Browser build: warn before leaving with unsaved work, open dropped files.
  useEffect(() => (isWeb ? installWebPage({ dirty: () => workspace.allDocs().some((d) => d.isDirty()), openPath, notify }) : undefined), []);

  const hosts = (
    <>
      <CommandPalette onRun={runDeduped} />
      <ModalHost />
      <ToastHost />
      <TooltipHost />
      <PlatformHosts />
    </>
  );

  if (phone)
    return (
      <div className="ts-app ts-phone">
        <PhoneShell />
        {hosts}
      </div>
    );

  return (
    <div className={`ts-app${macOverlayTitlebar ? " ts-mac-overlay" : ""}${fullscreen ? " ts-fullscreen" : ""}`}>
      {s.uiMode === "classic" ? (
        <>
          {macOverlayTitlebar && <OverlayTitle />}
          {!isTauri && <MenuBar />}
          {s.showToolbar ? (
            <Toolbar />
          ) : (
            <div className="ts-toolbar ts-toolbar-min" role="toolbar">
              <div className="ts-toolbar-fill" />
              <BackToRibbon />
            </div>
          )}
        </>
      ) : (
        <Ribbon />
      )}
      <DockLayout>
        <WorkspaceView />
      </DockLayout>
      {s.showStatusBar && <StatusBar />}
      {hosts}
    </div>
  );
}
