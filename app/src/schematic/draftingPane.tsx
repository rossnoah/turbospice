/**
 * Schematic Drafting settings (P1-14), after LTspice's Drafting Options page:
 * pin shorts, auto-scroll, orthogonal wires and stretch, cutting angled
 * wires, undo depth, wheel direction and cursor style, plus the two
 * Office/LTspice choices (right-click on a part, drag on empty space). The
 * view toggles (grid, anchors, unconnected pins) are on the View ribbon only.
 * Part of Settings › Drafting; Tools > Drafting Options opens that pane.
 */
import type { JSX } from "react";
import { PrefGroup, PrefRow, PrefSelect, PrefSwitch } from "../settings/prefs";
import { repeatToolsOn, settings, updateSettings, type RepeatTools } from "../settings/settings";
import { useStore } from "../util/store";
import { setViewPrefs, viewPrefs, type CursorStyle, type DragEmpty, type RightClickPart, type SchematicViewPrefs } from "./prefs";
import { platformText } from "../commands/platformText";

type BoolKey = { [K in keyof SchematicViewPrefs]: SchematicViewPrefs[K] extends boolean ? K : never }[keyof SchematicViewPrefs];

const CHECKS: { key: BoolKey; label: string; hint: string }[] = [
  { key: "allowPinShorts", label: "Allow direct pin shorts", hint: "A wire drawn through a part stays straight instead of putting the part in series" },
  { key: "autoScroll", label: "Auto-scroll at the edge", hint: "While wiring, moving or selecting" },
  { key: "anchors", label: "Text anchor points", hint: "A small circle at each text's justification point" },
  { key: "unconnPins", label: "Unconnected pins", hint: "A small square on every pin with nothing attached" },
  { key: "orthoWires", label: "Orthogonal wires", hint: "Ctrl toggles while drawing" },
  { key: "orthoStretch", label: "Orthogonal stretch", hint: "Ctrl toggles while dragging" },
  { key: "cutAngledWires", label: "Cut angled wires in Stretch", hint: "Clicking along an angled wire breaks it there" },
  { key: "reverseWheel", label: "Reverse wheel zoom", hint: "Wheel towards you zooms in" },
];

const check = (p: SchematicViewPrefs, i: number) => {
  const c = CHECKS[i];
  return <PrefSwitch key={c.key} label={c.label} tip={platformText(c.hint)} checked={p[c.key]} onChange={(v) => setViewPrefs({ [c.key]: v })} />;
};

/** Schematic editing options (LTspice's Drafting Options), shown in Settings › Drafting. */
export function SchematicDraftingPane(): JSX.Element {
  const p = useStore(viewPrefs);
  const s = useStore(settings);
  return (
    <div className="pf">
      <PrefGroup title="Wires">
        {check(p, 4)}
        {check(p, 5)}
        {check(p, 6)}
        {check(p, 0)}
      </PrefGroup>
      <PrefGroup title="Mouse">
        <PrefRow label="Right-click on a part" tip="Shift+right-click always shows the menu">
          <PrefSelect<RightClickPart>
            label="Right-click on a part"
            value={p.rightClickPart}
            onChange={(rightClickPart) => setViewPrefs({ rightClickPart })}
            options={[
              { value: "ltspice", label: "Edit it" },
              { value: "menu", label: "Show a menu" },
            ]}
          />
        </PrefRow>
        <PrefRow label="Drag on empty space" tip="Shift+drag always draws a selection box">
          <PrefSelect<DragEmpty>
            label="Drag on empty space"
            value={p.dragEmpty}
            onChange={(dragEmpty) => setViewPrefs({ dragEmpty })}
            options={[
              { value: "pan", label: "Pan" },
              { value: "select", label: "Select" },
            ]}
          />
        </PrefRow>
        <PrefRow label="Cursor">
          <PrefSelect<CursorStyle>
            label="Cursor while editing"
            value={p.cursorStyle}
            onChange={(cursorStyle) => setViewPrefs({ cursorStyle })}
            options={[
              { value: "crosshair", label: "Small cross" },
              { value: "fullCrosshair", label: "Full cross-hair" },
              { value: "arrow", label: "Arrow" },
            ]}
          />
        </PrefRow>
        {check(p, 7)}
        {check(p, 1)}
      </PrefGroup>
      <PrefGroup title="Editing">
        <PrefRow label="Repeat tools after use" tip="Off: a tool returns to Select after one action; Shift+click repeats it">
          <PrefSelect<RepeatTools>
            label="Repeat tools after use"
            value={s.repeatTools}
            onChange={(repeatTools) => updateSettings({ repeatTools })}
            options={[
              { value: "profile", label: `Keyboard profile (${repeatToolsOn({ ...s, repeatTools: "profile" }) ? "on" : "off"})` },
              { value: "on", label: "On" },
              { value: "off", label: "Off" },
            ]}
          />
        </PrefRow>
        <PrefRow label="Undo levels">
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
    </div>
  );
}

/** Tools > Drafting Options…: Settings › Drafting. */
export function openDraftingOptions(): Promise<void> {
  return import("../app/settingsDialogs").then((m) => m.openSettings("drafting"));
}
