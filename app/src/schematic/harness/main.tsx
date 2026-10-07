/**
 * DEV-ONLY harness (app/harness/schematic.html): mounts SchematicView
 * full-window for visual and Playwright testing, without the app shell.
 *
 * Query parameters:
 *   ?path=/abs/file.asc  open a schematic (otherwise a new draft)
 *   ?sym=/abs/lib/sym    symbol search path(s), comma separated (default: none)
 *   ?theme=light|dark
 */
import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { eventToKey, lookupKey } from "../../commands/keymap";
import { executeCommand, registerCommands } from "../../commands/registry";
import { updateSettings } from "../../settings/settings";
import "../../styles/theme.css";
import { applyTheme } from "../../styles/theme";
import { anyModalOpen, ModalHost } from "../../ui/modal";
import { ToastHost } from "../../ui/toast";
import { useEmitter } from "../../util/store";
import { SchematicController, SchematicView, schematicCommands } from "../index";
import "./harness.css";

const q = new URLSearchParams(location.search);
const sym = q.get("sym");
updateSettings({
  symbolPaths: sym ? sym.split(",").filter(Boolean) : [],
  ltspiceLib: q.get("lib") ?? "",
  ltspiceLibDetected: true,
  theme: q.get("theme") === "light" ? "light" : "dark",
  showGrid: q.get("grid") !== "0",
});
applyTheme();

let active: SchematicController | null = null;
registerCommands(schematicCommands(() => active));

window.addEventListener("keydown", (e) => {
  if (anyModalOpen()) return;
  const t = e.target as HTMLElement | null;
  if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT")) return;
  const key = eventToKey(e);
  if (!key) return;
  const id = lookupKey("schematic", key);
  if (id && executeCommand(id)) e.preventDefault();
});

function StatusBar({ doc }: { doc: SchematicController }) {
  useEmitter(doc.changed);
  return (
    <div className="harness-status">
      <span>{doc.title()}{doc.isDirty() ? " •" : ""}</span>
      <span>{doc.statusText()}</span>
    </div>
  );
}

function App() {
  const [doc, setDoc] = useState<SchematicController | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    const path = q.get("path");
    (path ? SchematicController.open(path) : Promise.resolve(SchematicController.createNew()))
      .then((d) => {
        active = d;
        (window as unknown as { __sch: SchematicController }).__sch = d;
        setDoc(d);
        d.focus();
      })
      .catch((e: unknown) => setError(String(e)));
  }, []);
  if (error) return <pre className="harness-error">{error}</pre>;
  if (!doc) return null;
  return (
    <div className="harness-root">
      <div className="harness-canvas">
        <SchematicView doc={doc} />
      </div>
      <StatusBar doc={doc} />
      <ModalHost />
      <ToastHost />
    </div>
  );
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
