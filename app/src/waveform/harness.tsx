/**
 * DEV-ONLY harness (app/harness/waveform.html): mounts a WaveformView
 * full-window for `?path=<abs .raw>` or `?synthetic=5e6`, with a minimal
 * key → command dispatcher. `&theme=light|dark` picks the theme.
 * Exposes `window.__wave` for Playwright scripts.
 */
import { createRoot } from "react-dom/client";
import { useEffect, useState } from "react";
import { executeCommand, registerCommands } from "../commands/registry";
import { eventToKey, lookupKey } from "../commands/keymap";
import { updateSettings } from "../settings/settings";
import { applyTheme } from "../styles/theme";
import "../styles/theme.css";
import { anyModalOpen, ModalHost } from "../ui/modal";
import { ToastHost } from "../ui/toast";
import { useEmitter } from "../util/store";
import { WaveformController, WaveformView, makeSyntheticDataset, waveCommands } from "./index";
import "./harness.css";

const params = new URLSearchParams(location.search);
const theme = params.get("theme");
if (theme === "light" || theme === "dark") updateSettings({ theme });
applyTheme();

let active: WaveformController | null = null;
registerCommands(waveCommands(() => active));

window.addEventListener("keydown", (e) => {
  if (anyModalOpen()) return;
  const t = e.target as HTMLElement | null;
  if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA")) return;
  const key = eventToKey(e);
  if (!key) return;
  const id = lookupKey("waveform", key);
  if (id && executeCommand(id)) e.preventDefault();
});

declare global {
  interface Window {
    __wave?: WaveformController;
  }
}

function StatusBar({ doc }: { doc: WaveformController }) {
  useEmitter(doc.changed);
  return (
    <div className="hx-status">
      <span>{doc.title()}</span>
      <span className="hx-status-text">{doc.statusText()}</span>
    </div>
  );
}

function App() {
  const [doc, setDoc] = useState<WaveformController | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    const syn = params.get("synthetic");
    const path = params.get("path");
    const p = syn
      ? Promise.resolve(WaveformController.fromDataset(makeSyntheticDataset(Number(syn) || 5e6), null))
      : path
        ? WaveformController.open(path)
        : Promise.reject(new Error("Pass ?path=/abs/file.raw or ?synthetic=5e6"));
    p.then((d) => {
      // Results open empty (as in LTspice): `&plot=V(a),V(b)` probes traces; synthetic data plots its first.
      const plot = params.get("plot");
      if (plot) d.addTraces(plot.split(","));
      else if (syn && !d.hasTraces()) d.addTraces([d.ds.variables[1].name]);
      active = d;
      window.__wave = d;
      setDoc(d);
      setTimeout(() => d.focus(), 0);
    }).catch((e: unknown) => setError(String(e)));
  }, []);
  if (error) return <div className="hx-error">{error}</div>;
  if (!doc) return <div className="hx-error">Loading…</div>;
  return (
    <div className="hx-app">
      <div className="hx-main">
        <WaveformView doc={doc} />
      </div>
      <StatusBar doc={doc} />
      <ModalHost />
      <ToastHost />
    </div>
  );
}

createRoot(document.getElementById("root")!).render(<App />);
