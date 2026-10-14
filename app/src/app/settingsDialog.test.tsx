// @vitest-environment jsdom
import { act } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { ModalHost } from "../ui/modal";
import { createRoot, type Root } from "react-dom/client";
import { DEFAULT_SETTINGS, settings, updateSettings } from "../settings/settings";
import { resetSimSettings, simSettings, updateSimSettings } from "./simSettings";
import { openSettings } from "./settingsDialogs";
import "../waveform/WaveSettings";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root | null = null;
let host: HTMLDivElement;

async function open(tab?: string) {
  host = document.createElement("div");
  document.body.append(host);
  root = createRoot(host);
  act(() => root!.render(<ModalHost />));
  await act(async () => {
    void openSettings(tab);
  });
  return host.querySelector<HTMLElement>(".ts-settings-dialog")!;
}

const nav = (d: HTMLElement, id: string) => d.querySelector<HTMLButtonElement>(`.ts-settings-nav [data-pane="${id}"]`)!;
const count = (d: HTMLElement, id: string) => nav(d, id).querySelector(".n")?.textContent ?? "";

async function search(d: HTMLElement, text: string) {
  const input = d.querySelector<HTMLInputElement>('input[aria-label="Search settings"]')!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, text);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

afterEach(() => {
  act(() => root?.unmount());
  host?.remove();
  root = null;
  settings.set(structuredClone(DEFAULT_SETTINGS));
  resetSimSettings();
});

describe("Settings dialog", () => {
  it("searches the rows of every page and counts the hits per page", async () => {
    const d = await open("general");
    await search(d, "status bar");
    const rows = [...d.querySelectorAll(".pf-results .pf-result .pf-label-text")].map((e) => e.textContent);
    expect(rows).toEqual(["Show"]);
    expect(count(d, "general")).toBe("1");
    expect(nav(d, "simulator").className).toBe("dim");
    // A setting is still found by its old name.
    await search(d, "check while editing");
    expect(count(d, "general")).toBe("1");
  });

  it("lists changed settings in the Changed view and resets them from there", async () => {
    updateSettings({ netlistFontSize: 15 });
    updateSimSettings({ method: "gear" });
    const d = await open("changed");
    expect(count(d, "changed")).toBe("2");
    const labels = [...d.querySelectorAll(".pf-results .pf-label-text")].map((e) => e.textContent);
    expect(labels).toEqual(["Netlist font size", "Integration method"]);
    await act(async () => d.querySelector<HTMLButtonElement>('.pf-reset[aria-label="Reset Netlist font size"]')!.click());
    expect(settings.get().netlistFontSize).toBe(DEFAULT_SETTINGS.netlistFontSize);
    expect(count(d, "changed")).toBe("1");
    expect(simSettings.get().method).toBe("gear");
  });

  it("shows the .options line the Simulator page adds", async () => {
    updateSimSettings({ method: "gear", noopiter: true });
    const d = await open("simulator");
    expect(host.querySelector('[data-testid="sim-options-line"]')?.textContent).toBe(".options method=gear noopiter");
    expect(d.querySelector('[data-testid="simulation-pane"]')?.getAttribute("data-options")).toBe(".options method=gear noopiter");
  });
});
