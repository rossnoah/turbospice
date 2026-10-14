// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";
import { modOf, PrefChecks, PrefFilterContext, PrefGroup, PrefRow, rowMatches, type PrefFilter } from "./prefs";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe("settings rows", () => {
  it("tracks a store's changed settings and resets them", () => {
    let cur = { a: 1, b: [2], c: "x" };
    const defaults = { a: 1, b: [2], c: "y" };
    const apply = (p: Partial<typeof cur>) => (cur = { ...cur, ...p });
    expect(modOf(cur, defaults, apply)("a").changed).toBe(false);
    expect(modOf(cur, defaults, apply)("b").changed).toBe(false);
    const m = modOf(cur, defaults, apply)(["a", "c"], "y");
    expect(m).toMatchObject({ changed: true, def: "y" });
    m.reset();
    expect(cur.c).toBe("y");
  });

  it("matches every search word against the page, section, label and keywords", () => {
    const f: PrefFilter = { words: ["wire", "ortho"], changedOnly: false, pane: "Drafting" };
    expect(rowMatches(f, "Wires", ["Orthogonal wires"])).toBe(true);
    expect(rowMatches(f, "Mouse", ["Cursor"])).toBe(false);
    expect(rowMatches({ ...f, words: ["drafting"] }, "Mouse", ["Cursor"])).toBe(true);
    expect(rowMatches({ ...f, words: ["drawing"] }, "", ["Orthogonal wires", "drawing ortho"])).toBe(true);
    expect(rowMatches({ ...f, changedOnly: true }, "", ["x"], false)).toBe(false);
    expect(rowMatches({ ...f, changedOnly: true }, "", ["x"], true)).toBe(true);
    expect(rowMatches(null, "", [])).toBe(true);
  });
});

describe("filtered rows", () => {
  let root: Root | null = null;
  let host: HTMLDivElement;
  afterEach(() => {
    act(() => root?.unmount());
    host?.remove();
    root = null;
  });
  const show = (filter: PrefFilter | null, el: React.ReactNode) => {
    host = document.createElement("div");
    document.body.append(host);
    root = createRoot(host);
    act(() => root!.render(<PrefFilterContext.Provider value={filter}>{el}</PrefFilterContext.Provider>));
    return host;
  };
  const changed = { changed: true, reset: () => {} };
  const same = { changed: false, reset: () => {} };
  const page = (
    <PrefGroup title="Window">
      <PrefRow label="Commands" keywords="ribbon toolbar" mod={changed}>
        <select />
      </PrefRow>
      <PrefChecks
        label="Show"
        items={[
          { label: "Document tabs", checked: true, onChange: () => {}, mod: same },
          { label: "Status bar", checked: false, onChange: () => {}, mod: changed },
        ]}
      />
    </PrefGroup>
  );

  it("shows every row without a filter, with the changed ones marked", () => {
    const el = show(null, page);
    expect(el.querySelectorAll(".pf-row")).toHaveLength(2);
    expect(el.querySelectorAll(".pf-row.mod")).toHaveLength(2);
    expect(el.querySelectorAll(".pf-reset")).toHaveLength(2);
    expect(el.querySelectorAll(".pf-check")).toHaveLength(2);
  });

  it("keeps the rows a search matches, by label, keyword or checkbox, and marks the words", () => {
    const el = show({ words: ["toolbar"], changedOnly: false, pane: "General" }, page);
    expect([...el.querySelectorAll(".pf-label-text")].map((e) => e.textContent)).toEqual(["Commands"]);
    expect(el.querySelector(".pf-crumb")?.textContent).toBe("General ›");
    act(() => root!.unmount());
    const tabs = show({ words: ["tabs"], changedOnly: false, pane: "General" }, page);
    expect([...tabs.querySelectorAll(".pf-label-text")].map((e) => e.textContent)).toEqual(["Show"]);
    expect(tabs.querySelector("mark")?.textContent).toBe("tabs");
  });

  it("lists only changed settings, with their defaults, in the Changed view", () => {
    const el = show({ words: [], changedOnly: true, pane: "General" }, page);
    expect(el.querySelectorAll(".pf-row")).toHaveLength(2);
    // Of the checkboxes, only the changed one, and its default is the other state.
    expect([...el.querySelectorAll(".pf-check")].map((e) => e.textContent)).toEqual(["Status bar"]);
    expect(el.querySelector(".pf-default")?.textContent).toBe("Default: on");
  });
});
