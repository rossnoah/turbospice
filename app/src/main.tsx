import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App, initApp } from "./app/App";
import "./commands/platformText";
import { FloatApp } from "./app/WorkspaceView";
import { floatParam } from "./workspace/float";
import "./styles/theme.css";
import "./styles/app.css";
import "./styles/shell.css";

initApp();

// WKWebView/WebView2 autocorrect, autocapitalize and spellcheck mangle part
// names, node names and directives; turn them off for every text field.
document.addEventListener(
  "focusin",
  (e) => {
    const t = e.target;
    if (!(t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement) && !(t instanceof HTMLElement && t.isContentEditable)) return;
    const el = t as HTMLElement;
    if (!el.hasAttribute("spellcheck")) el.spellcheck = false;
    if (!el.hasAttribute("autocorrect")) el.setAttribute("autocorrect", "off");
    if (!el.hasAttribute("autocapitalize")) el.setAttribute("autocapitalize", "off");
    if (!el.hasAttribute("autocomplete") && t instanceof HTMLInputElement) el.setAttribute("autocomplete", "off");
  },
  true,
);

// A floating document window (Window > Float Window) shows one document.
const floatPath = floatParam();

createRoot(document.getElementById("root")!).render(<StrictMode>{floatPath ? <FloatApp path={floatPath} /> : <App />}</StrictMode>);
