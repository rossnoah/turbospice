# UX requirements from the user (2026-10-07)

1. **Word/Excel-style ribbon.** Every toolbar control has a colored icon and a text label explaining it. The UI is dense and discoverable ("more Microsoft Word, less white piece of paper").
2. **At least as good as LTspice** in every area.
3. **Clicks always hit the right thing.** Precise hit-testing for wires, wire endpoints, pins, part bodies, attribute text, net labels, text/directives and junctions, with LTspice's priority when they overlap. Hovering shows exactly what a click will act on. Verified by automated click tests over every object type and orientation.
4. **The same actions as LTspice.** Every LTspice menu item, toolbar button, keyboard shortcut, mouse gesture and right-click behaviour has an equivalent, tracked in `docs/parity/ACTIONS.md` (LTspice action → our command → test).
5. **Not too flat.** Subtle depth in the style of Office 2010–2016: gradient ribbon and panel title bars, raised and pressed button states, soft shadows between docked panels and the canvas. Crisp, with no gloss.
