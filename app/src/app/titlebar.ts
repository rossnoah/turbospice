/**
 * macOS overlay title bar (REVIEW-1 P2): the main window uses Tauri's
 * `titleBarStyle: "Overlay"` (src-tauri/tauri.macos.conf.json), so the
 * native title bar is transparent and the traffic lights sit on top of our
 * own title row (the ribbon's title bar, or a slim strip in classic mode).
 * The row leaves room for the traffic lights and is a window drag region.
 *
 * `trafficLightPosition.y` is not the buttons' top inset: tao grows the
 * title-bar container to (button height + y) and keeps the buttons' own
 * bottom offset (9 px on macOS 26). Measured with an offscreen NSWindow:
 * y = 19 puts the 14 px buttons' top at 10 px, centred in our 34 px row
 * (y = 16 left them 3 px high). Not yet checked on a launched native window.
 *
 * `?macOverlay` in the URL turns the same layout on in a browser, for
 * screenshots and e2e tests.
 */
import { useEffect, useState } from "react";
import { isTauri } from "../bridge";
import { isMac } from "../commands/keymap";
import { isFloatWindow } from "../workspace/float";
import "./titlebar.css";

const forced = typeof location !== "undefined" && new URLSearchParams(location.search).has("macOverlay");

/** The main window draws its title bar under the macOS traffic lights. */
export const macOverlayTitlebar = forced || (isTauri && isMac && !isFloatWindow);

/** Drag-region attribute for title rows: the whole subtree drags, buttons still click. */
export const DRAG_REGION = macOverlayTitlebar ? { "data-tauri-drag-region": "deep" } : {};

/**
 * True while the window is full screen (macOS hides the traffic lights
 * then, so the title row doesn't need to make room for them).
 */
export function useFullscreen(): boolean {
  const [full, setFull] = useState(false);
  useEffect(() => {
    if (!isTauri || !macOverlayTitlebar) return;
    let off: (() => void) | undefined;
    let live = true;
    void (async () => {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      const win = getCurrentWindow();
      const check = () =>
        win
          .isFullscreen()
          .then((f) => live && setFull(f))
          .catch(() => undefined);
      void check();
      off = await win.onResized(() => void check());
    })();
    return () => {
      live = false;
      off?.();
    };
  }, []);
  return full;
}
