/**
 * Schematic Drafting settings (P1-14):
 * pin shorts, auto-scroll, orthogonal wires and stretch, cutting angled
 * wires, undo depth, wheel direction and cursor style, plus the two
 * interaction choices (right-click on a part, drag on empty space). The
 * view toggles (grid, anchors, unconnected pins) are on the View ribbon only.
 * Part of Settings › Drafting; Tools > Drafting Options opens that pane.
 */
import type { JSX } from "react";
import { modOf, optionLabel, PrefChecks, PrefGroup, PrefRow, PrefSelect, type PrefCheckItem, type PrefOption } from "../settings/prefs";
import { DEFAULT_SETTINGS, repeatToolsOn, settings, updateSettings, type RepeatTools } from "../settings/settings";
import { useStore } from "../util/store";
import { DRAFTING_DEFAULTS, setViewPrefs, viewPrefs, type CursorStyle, type DragEmpty, type RightClickPart, type SchematicViewPrefs } from "./prefs";
import { platformText } from "../commands/platformText";

type BoolKey = { [K in keyof SchematicViewPrefs]: SchematicViewPrefs[K] extends boolean ? K : never }[keyof SchematicViewPrefs];

const RIGHT_CLICK: PrefOption<RightClickPart>[] = [
  { value: "ltspice", label: "Edit it" },
  { value: "menu", label: "Show a menu" },
];
const DRAG_EMPTY: PrefOption<DragEmpty>[] = [
  { value: "pan", label: "Pan" },
  { value: "select", label: "Select" },
];
const CURSORS: PrefOption<CursorStyle>[] = [
  { value: "crosshair", label: "Small cross" },
  { value: "fullCrosshair", label: "Full cross-hair" },
  { value: "arrow", label: "Arrow" },
];

/** Schematic editing options, shown in Settings › Drafting. */
export function SchematicDraftingPane(): JSX.Element {
  const p = useStore(viewPrefs);
  const s = useStore(settings);
  const m = modOf(p, DRAFTING_DEFAULTS, setViewPrefs);
  const ms = modOf(s, DEFAULT_SETTINGS, updateSettings);
  const check = (key: BoolKey, label: string, hint: string, keywords?: string): PrefCheckItem => ({
    label,
    tip: platformText(hint),
    keywords,
    checked: p[key],
    onChange: (v) => setViewPrefs({ [key]: v }),
    mod: m(key),
  });
  const repeat: PrefOption<RepeatTools>[] = [
    { value: "profile", label: `Keyboard profile (${repeatToolsOn({ ...s, repeatTools: "profile" }) ? "on" : "off"})` },
    { value: "on", label: "On" },
    { value: "off", label: "Off" },
  ];
  return (
    <>
      <PrefGroup title="Wires">
        <PrefChecks
          label="Drawing"
          keywords="ortho"
          items={[
            check("orthoWires", "Orthogonal wires", "Ctrl toggles while drawing"),
            check("orthoStretch", "Orthogonal stretch", "Ctrl toggles while dragging"),
            check("cutAngledWires", "Cut angled wires in Stretch", "Clicking along an angled wire breaks it there"),
            check("allowPinShorts", "Allow direct pin shorts", "A wire drawn through a part stays straight instead of putting the part in series", "component"),
          ]}
        />
      </PrefGroup>
      <PrefGroup title="Mouse">
        <PrefRow label="Right-click on a part" tip="Shift+right-click always shows the menu" mod={m("rightClickPart", optionLabel(RIGHT_CLICK, DRAFTING_DEFAULTS.rightClickPart))}>
          <PrefSelect<RightClickPart> label="Right-click on a part" value={p.rightClickPart} onChange={(rightClickPart) => setViewPrefs({ rightClickPart })} options={RIGHT_CLICK} />
        </PrefRow>
        <PrefRow label="Drag on empty space" tip="Shift+drag always draws a selection box" mod={m("dragEmpty", optionLabel(DRAG_EMPTY, DRAFTING_DEFAULTS.dragEmpty))}>
          <PrefSelect<DragEmpty> label="Drag on empty space" value={p.dragEmpty} onChange={(dragEmpty) => setViewPrefs({ dragEmpty })} options={DRAG_EMPTY} />
        </PrefRow>
        <PrefRow label="Cursor" keywords="crosshair" mod={m("cursorStyle", optionLabel(CURSORS, DRAFTING_DEFAULTS.cursorStyle))}>
          <PrefSelect<CursorStyle> label="Cursor while editing" value={p.cursorStyle} onChange={(cursorStyle) => setViewPrefs({ cursorStyle })} options={CURSORS} />
        </PrefRow>
        <PrefChecks
          label="Wheel and edges"
          items={[check("reverseWheel", "Reverse wheel zoom", "Wheel towards you zooms in"), check("autoScroll", "Auto-scroll at the edge", "While wiring, moving or selecting")]}
        />
      </PrefGroup>
      <PrefGroup title="Editing">
        <PrefRow
          label="Repeat tools after use"
          tip="Off: a tool returns to Select after one action; Shift+click repeats it"
          keywords="sticky tools escape"
          mod={ms("repeatTools", optionLabel(repeat, DEFAULT_SETTINGS.repeatTools))}
        >
          <PrefSelect<RepeatTools> label="Repeat tools after use" value={s.repeatTools} onChange={(repeatTools) => updateSettings({ repeatTools })} options={repeat} />
        </PrefRow>
        <PrefRow label="Undo levels" keywords="undo history" mod={m("undoDepth", String(DRAFTING_DEFAULTS.undoDepth))}>
          <input
            className="ts-input num"
            type="number"
            min={10}
            max={5000}
            aria-label="Undo history size"
            value={p.undoDepth}
            onChange={(e) => {
              const n = Number(e.target.value);
              if (Number.isFinite(n) && n >= 1) setViewPrefs({ undoDepth: Math.min(5000, Math.round(n)) });
            }}
          />
        </PrefRow>
      </PrefGroup>
    </>
  );
}

/** Tools > Drafting Options…: Settings › Drafting. */
export function openDraftingOptions(): Promise<void> {
  return import("../app/settingsDialogs").then((m) => m.openSettings("drafting"));
}
