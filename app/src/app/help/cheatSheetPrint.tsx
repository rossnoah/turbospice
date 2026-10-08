/**
 * The printable keyboard cheat sheet: every editor's keys for the active
 * profile (with the user's overrides) on one dense landscape page, previewed
 * in a dialog and printed through the browser's print (the shell is hidden
 * by a print-only layer, as in print.tsx).
 */
import { Printer } from "lucide-react";
import type { JSX } from "react";
import { currentPlatform, effectiveBindings, formatKey } from "../../commands/keymap";
import { profileInfo } from "../../commands/presets";
import { CONTEXT_LABELS, CONTEXTS, getCommand, type Context } from "../../commands/registry";
import { settings } from "../../settings/settings";
import { Dialog, openModal } from "../../ui/modal";
import "../keyboard.css";

export interface CheatGroup {
  context: Context;
  category: string;
  rows: { command: string; title: string; keys: string[] }[];
}

const PLATFORM_LABEL = { mac: "macOS", windows: "Windows", linux: "Linux" } as const;

/** Every bound, registered command of the active keymap, by editor and category. */
export function allCheatGroups(): CheatGroup[] {
  const s = settings.get();
  const bindings = effectiveBindings(s.keymapPreset, s.keyOverrides);
  const out: CheatGroup[] = [];
  for (const ctx of CONTEXTS) {
    const byCat = new Map<string, CheatGroup>();
    for (const b of bindings) {
      if (b.context !== ctx || !b.keys.length) continue;
      const cmd = getCommand(b.command);
      if (!cmd || cmd.hidden) continue;
      const g = byCat.get(cmd.category) ?? { context: ctx, category: cmd.category, rows: [] };
      byCat.set(cmd.category, g);
      if (!g.rows.some((r) => r.command === b.command)) g.rows.push({ command: b.command, title: cmd.title.replace(/…$/, ""), keys: b.keys });
    }
    out.push(...byCat.values());
  }
  return out;
}

export function CheatSheetPage(): JSX.Element {
  const s = settings.get();
  const groups = allCheatGroups();
  return (
    <div className="ts-cheatprint">
      <header>
        <b>TurboSpice keyboard shortcuts</b>
        <span>
          {profileInfo(s.keymapPreset).label} profile · {PLATFORM_LABEL[currentPlatform]}
          {s.keyOverrides.length ? ` · ${s.keyOverrides.length} custom` : ""}
        </span>
      </header>
      <div className="ts-cheatprint-cols">
        {CONTEXTS.map((ctx) => {
          const gs = groups.filter((g) => g.context === ctx);
          if (!gs.length) return null;
          return (
            <section key={ctx} data-context={ctx}>
              <h3>{CONTEXT_LABELS[ctx]}</h3>
              {gs.map((g) => (
                <div key={g.category} className="grp">
                  <h4>{g.category}</h4>
                  {g.rows.map((r) => (
                    <div key={r.command} className="row" data-command={r.command}>
                      <span>{r.title}</span>
                      <span>
                        {r.keys.map((k) => (
                          <kbd key={k}>{formatKey(k)}</kbd>
                        ))}
                      </span>
                    </div>
                  ))}
                </div>
              ))}
            </section>
          );
        })}
      </div>
    </div>
  );
}

/** Print the sheet's DOM (a clone) in a print-only layer. */
export function printCheatSheetElement(el: HTMLElement): void {
  const layer = document.createElement("div");
  layer.className = "ts-print-layer ts-cheatprint-layer";
  const style = document.createElement("style");
  style.textContent = `@media print {
  @page { size: letter landscape; margin: 8mm; }
  body > *:not(.ts-print-layer) { display: none !important; }
  .ts-print-layer { display: block !important; }
}
@media screen { .ts-print-layer { display: none; } }`;
  layer.appendChild(style);
  layer.appendChild(el.cloneNode(true));
  document.body.appendChild(layer);
  const cleanup = () => {
    layer.remove();
    window.removeEventListener("afterprint", cleanup);
  };
  window.addEventListener("afterprint", cleanup);
  requestAnimationFrame(() => {
    window.print();
    setTimeout(cleanup, 60_000);
  });
}

/** Preview of the printable cheat sheet with a Print button. */
export function openPrintableCheatSheet(): Promise<void> {
  return openModal<void>((close) => (
    <Dialog
      title="Keyboard Cheat Sheet"
      onClose={() => close()}
      width={1080}
      className="ts-cheatprint-dialog"
      footer={
        <>
          <span className="ts-dim grow">One landscape page with every editor&apos;s keys.</span>
          <button
            className="ts-btn primary"
            data-action="print-cheat-sheet"
            onClick={() => {
              const el = document.querySelector<HTMLElement>(".ts-cheatprint-dialog .ts-cheatprint");
              if (el) printCheatSheetElement(el);
            }}
          >
            <Printer size={14} /> Print…
          </button>
          <button className="ts-btn" onClick={() => close()}>
            Close
          </button>
        </>
      }
    >
      <CheatSheetPage />
    </Dialog>
  ));
}
