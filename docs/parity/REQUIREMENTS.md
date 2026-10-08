# UX requirements from the user (2026-10-07)

1. **Word/Excel-style ribbon.** Every toolbar control has a colored icon and a text label explaining it. The UI is dense and discoverable ("more Microsoft Word, less white piece of paper").
2. **At least as good as LTspice** in every area.
3. **Clicks always hit the right thing.** Precise hit-testing for wires, wire endpoints, pins, part bodies, attribute text, net labels, text/directives and junctions, with LTspice's priority when they overlap. Hovering shows exactly what a click will act on. Verified by automated click tests over every object type and orientation.
4. **The same actions as LTspice.** Every LTspice menu item, toolbar button, keyboard shortcut, mouse gesture and right-click behaviour has an equivalent, tracked in `docs/parity/ACTIONS.md` (LTspice action → our command → test).
5. **Not too flat.** Subtle depth in the style of Office 2010–2016: gradient ribbon and panel title bars, raised and pressed button states, soft shadows between docked panels and the canvas. Crisp, with no gloss.

## Observed after the shell redesign (2026-10-07)
- With no document open, the ribbon icons render grey and washed out, so they don't read as coloured Office icons. Icons need to be clearly multi-coloured, and the disabled state shouldn't erase the colour (lower opacity at most).
- The Components panel thumbnails for res/res2 still show the IEC box; the zigzag symbols are on main, so a stale library is being cached or resolved.
- The macOS title bar shows "turbo-spice" (the dev binary or bundle name). Set the window title and productName so it shows TurboSpice.
- The settings toggle for symbol style (American/European, library/sym-iec) isn't done yet.

## De-slop rules (user, 2026-10-08)
6. **No explanatory filler.** No tip lines explaining what the app is, no blurbs on option cards, no paragraphs under settings. Hints are a few words; details go in tooltips.
7. **One control over many.** Use a dropdown, not cards or a group of toggles. Settings look like a macOS pane: a label and a control per row. Cut options with no real use.
8. **Compact data tables.** Readouts are grids (rows = cursors/Δ, columns = quantities), as in LTspice's cursor window. Never long vertical label/value lists.
9. **Plot styles follow the LTspice structure,** the one the user finds readable. The Publication style is a standard journal figure.
10. **De-slop means removing text, never actions.** Keep every ribbon/menu action. Consolidating related toggles into one dropdown is fine; deleting buttons for real actions (Add Trace, Directive, Grid, Zoom, theme, settings, colors…) is not. The user wants the UI dense with actions and light on prose. "Way sparser" is a regression.
11. **Commands hit the window you mean.** Schematic commands target the visible schematic and waveform commands the visible plot, whatever was clicked last. Shortcuts go to the pane under the mouse. The focused pane is clearly marked.
12. **No Esc treadmill.** In the TurboSpice profile tools finish after one action (Shift repeats). Starting a new tool replaces the current one, and modes end when the context changes. Sticky LTspice-style tools are a setting, on in the LTspice profiles.
13. **Cursor readout sits to the RIGHT of the plot,** never under it. It is a readable, modern compact table (Cur 1 / Cur 2 / Δ rows, quantity columns, tabular numbers) and is hidden when there are no cursors.
