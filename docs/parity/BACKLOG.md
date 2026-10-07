# LTspice parity backlog

Synthesised on 2026-10-07 from seven area audits: schematic rendering, schematic editing, components and attributes, simulation workflow, waveform viewer, menus/settings/files, and netlist/symbol/hierarchy. It also draws on local window captures of LTspice 26 (not committed) and the user requirements in `docs/parity/REQUIREMENTS.md`.

The audits overlapped a lot, so duplicates are merged here. For example, right-click menus came up in four audits, Paste in two, "Create Symbol" in two, and the Simulation settings page in three.

**Scope.** The app shell is being finished on main by another agent: the ribbon, dock and panel framework, hint bar and status-bar chrome. It is out of scope here and only noted under [Shell notes](#shell-notes-not-in-any-workstream). Panel *contents* (Components, Properties, Problems, Output, Project) are in scope, and so are the commands, descriptions and icons the ribbon shows.

**Clean-room.** Use LTspice's behaviour, dialog field lists and the oracle as references. Never copy ADI artwork, help text, models or symbols. All wording and icons are our own. Anything marked *oracle* must be confirmed with `re/scripts/ltspice-run`, and the answer recorded in `re/docs/spec/answers.md`.

**Priorities**
- **P0, blocker.** It makes us visibly worse than LTspice at a core task, it is a correctness trap, or it is the user's explicit request. Do these first.
- **P1, major.** A feature LTspice users rely on regularly.
- **P2, minor.** Polish, rarely used parity, or chances to beat LTspice.

Each item lists its **workstream** (see `workstreams.json`) and its **acceptance criteria**.

**Definition of done for every item:**
- `pnpm test` and `pnpm typecheck` pass in `app/`.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets` are clean when Rust is touched.
- A Playwright screenshot of the behaviour is attached to the PR. Use `app/scripts/screenshots.mjs` or `render-schematic.mjs`.

---

## P0: blockers

### P0-01 Subcircuit/ModelFile editor: wrong lock, edits silently dropped
*Workstream: components.*
`SubcktEditor` locks any symbol that has `Value2` and `SpiceModel` (for example UniversalOpAmp2). It reads the subckt name from `Value`, hides `SpiceLine2`, and then throws away the Value2 edits the user made.

**Acceptance:**
- The three netlisting rules from superexpertmode.md are implemented, each with a unit test in `instAttrs.test.ts`:
  - X + ModelFile is editable.
  - X + Value + Value2 with no ModelFile is fully read-only, with no editable-looking fields.
  - Anything else uses Value as the subcircuit name.
- UniversalOpAmp2 shows SpiceModel (`level2`) as the subcircuit name and ModelFile as the file. It has separate tables for Value2, SpiceLine and SpiceLine2, each with a visibility toggle.
- Editing GBW and pressing OK changes the instance attribute in the saved `.asc`. A test round-trips this.

### P0-02 Create Symbol from a `.subckt`, and open model libraries
*Workstream: netlist-hier.*
LTspice calls this "the only method you should ever consider" for third-party models. Today it is missing.

**Acceptance:**
- With the cursor on a `.subckt` line in a `.lib`/`.sub`/`.cir`, the context menu, ribbon and palette offer "Create Symbol for Subcircuit". It writes `<name>.asy` (CELL, Prefix X, `SpiceModel`/`Value` = name, `ModelFile` = file basename, one pin per port in order with SpiceOrder 1..n, `SpiceLine` = PARAMS defaults) and opens it in the symbol editor.
- The symbol indexes are refreshed, so the new part shows up in Part Browser search straight away.
- The Open dialog has a "Model libraries (*.lib, *.sub, *.mod, *.inc)" filter and an "All files" filter. Library files open editable, with Run hidden.
- A new engine call `netlist_subckts(path|text)` returns name, ports, params and line. It has a Rust unit test, and components P1-24 reuses it.
- A Playwright test opens a fixture `.lib`, creates the symbol, places it on a new schematic, and runs a `.op` successfully.

### P0-03 Unsaved block sheets and symbols are simulated from disk
*Workstream: netlist-hier.*

**Acceptance:**
- Setting "Save all open files before simulating" (default on) exists.
- When the setting is off, Run passes a `{path: text}` overlay map that the netlister's `block()` and the symbol resolver consult before reading from disk.
- A test edits a child sheet without saving, runs the parent, and gets the changed result. A Rust test covers the overlay path in `tspice-schematic`.

### P0-04 Right-click context menus on the schematic
*Workstream: edit. Also owns the shared `ui/contextMenu.tsx`.*
Right-clicking empty space, a wire or a part opens a menu. Three audits found this independently.

**Acceptance:**
- A reusable `ContextMenu` component is driven by `MenuItemSpec` and command ids. Every item shows its icon, label and shortcut, and the menu supports keyboard navigation.
- **Empty space**, in the default mode only (in any other mode a right-click still exits it). Items: Configure Analysis, Run, Stop, Place ▸ (Wire, Component, Ground, Label, Directive, Text), Edit ▸ (Move, Stretch, Delete, Duplicate, Paste, Undo, Redo), View ▸ (Zoom to fit, Recenter, Grid, Show .op labels, View netlist, View log), Hierarchy ▸.
- **Wire.** Items: Highlight Net (persistent), Label Net…, Set as Probe Reference, Place .op Data Label, Delete Net (one undo step).
- **Part.** Items: Edit Properties… (bold default), All Attributes…, Open Symbol/Sheet, Rotate, Mirror, Move, Delete, Probe Voltage/Current, Copy name.
- **Setting:** "Right-click on a part: edit like LTspice / show menu". The default is LTspice behaviour, which means right-clicking a part body opens its editor.
- Playwright tests right-click each target and assert the menu items. Each Delete Net is undone by a single undo.

### P0-05 Selection-aware verbs, plus Edit Properties by Enter, F2 and double-click
*Workstream: edit.*
Today a click selects an item, but Delete, Rotate, Mirror, Duplicate and Move ignore that selection. This item depends on the component editor already existing.

**Acceptance:**
- With a selection, Delete or Backspace removes it, and Rotate or Mirror transforms it in place. Each of these is one undo step.
- With a selection, Duplicate, Move and Copy (Ctrl+C) put the selection on the cursor.
- With no selection, behaviour is exactly LTspice verb-noun.
- Shift+click adds to the selection. An optional default-mode box drag also selects.
- `sch.editSelection` (Enter, F2, double-click) opens the assisted editor, and `sch.editAllAttributes` opens the attribute table.
- Playwright: click R1, Cmd+R, and the `.asc` shows R1 rotated. Click R1, Backspace, and R1 is gone.

### P0-06 Paste, Cut and copying between schematics
*Workstream: edit.*

**Acceptance:**
- Duplicate/Copy writes an `.asc` fragment to an app-wide clipboard and to the OS clipboard as text.
- `sch.paste` (Ctrl+V and Shift+Insert) floats the parsed fragment with renumbered instance names.
- `sch.cut` (Ctrl+X) copies and then deletes.
- In the schematic and symbol contexts, the Edit-menu Cut/Copy/Paste items run these commands, not the native webview clipboard.
- Playwright: copy two parts from sheet A and paste them into sheet B. B contains them with fresh names, and one undo removes them.

### P0-07 Text is oversized: cap zoom-to-fit and fix auto-fit framing
*Workstream: render.*

**Acceptance:**
- Auto-fit on open is capped at about 1.25 px per unit, centred. An explicit second Zoom-to-fit may go further.
- At default open, `ts_rc_lowpass.asc` and `InvertingAmp.asc` show attribute text cap-height of 10–16 px. Verify by measuring the screenshot.
- Auto-fit always fits content, never the SHEET rectangle (this also covers P2-02).
- The render harness is fixed, with `.sch-host` at full height. A golden-image Playwright test runs over `conformance/circuits/schematic/*.asc`.

### P0-08 Rotating or mirroring writes LTspice-style WINDOW overrides
*Workstream: edit. Owns the transform; `geometry.ts` helpers come from render.*

**Acceptance:**
- Oracle-saved `.asc` files give the override table for res, cap, ind, diode, voltage, current, npn and nmos at R90, R180, R270 and M0–M270. Record the table in `answers.md`.
- `applyXform` and float transforms write instance WINDOWs only when the windows are still at the symbol defaults. Otherwise a generic fallback keeps the text horizontal next to the body.
- Rotating a resistor R0→R90 produces the same WINDOW lines LTspice writes. A unit test checks this per symbol and orientation.
- The screenshot shows horizontal text beside the body that does not cross the wires.

### P0-09 Ground and COM flags drawn the LTspice way round
*Workstream: render.*

**Acceptance:**
- GND is a hollow down-triangle whose top edge sits on the flag point, with no lead.
- COM is a short lead plus an open V arrowhead.
- The `flagGeom` hit boxes are updated, and the hit tests still pass.
- A side-by-side screenshot against help image11's geometry is attached. The drawing is our own and not traced.

### P0-10 Commands carry a description and a colour icon (rich tooltips, status prompts)
*Workstream: platform. Each workstream fills in the descriptions for its own commands.*
The user explicitly asked for this.

**Acceptance:**
- `CommandDef` gains `description` (one sentence in our own words) and an optional `iconColor`.
- A unit test fails if any registered command lacks a description.
- Ribbon and toolbar tooltips show title, shortcut and description.
- Hovering a browser-menu item puts its description in the status bar.
- The palette shows the description as a second line.
- Disabled icons keep their colour and only lose opacity. This addresses REQUIREMENTS observation 1 as far as command metadata can.

### P0-11 Run with no analysis or with several analyses
*Workstream: simulate.*

**Acceptance:**
- **No analysis.** Run on a schematic with no analysis opens Configure Analysis. On OK the directive floats for placement and the run starts, with no error toast. The same applies to a `.cir`: a modal offers to insert the line.
- **More than one active analysis.** A "Choose analysis to run" picker appears. The choice is remembered for the document and passed to the session, and the other analyses are not edited.
- **Make active.** A "Make active" action on an analysis directive comments out the others.
- **Changing analysis type** in Configure Analysis keeps the old line as a `;` comment. The dialog seeds each tab from commented analyses.
- Playwright covers all three paths.

### P0-12 Stop is not a failure; partial results are kept
*Workstream: simulate.*

**Acceptance:**
- Stopping P2-sized transients shows a neutral "Stopped at t=…" in the status bar, with no Problems entry and no red toast.
- The engine flushes a valid partial `.raw` on cancel. A Rust test runs a transient, cancels it, and reads the `.raw`.
- The plot opens with data up to the stop time, even in browser mode.

### P0-13 FFT view
*Workstream: waveform.*

**Acceptance:**
- An `FftDialog` provides the trace list, the number of points, a range (whole run, current zoom, or custom), smoothing, and at least 12 windows with a Kaiser β. The defaults are the current zoom and the active trace.
- A `wave_fft` Tauri command and dev-bridge equivalent call `tspice_wave::fft`.
- The result opens as a new waveform tab, "FFT of …", in dB magnitude with a log-frequency axis.
- **Test:** a 1 kHz sine run, FFT'd, peaks at 1 kHz within one bin, and the Rust windows are unit-tested.
- The FFT command appears in the waveform View menu and ribbon.

### P0-14 Trace context menu and Expression Editor
*Workstream: waveform.*

**Acceptance:**
- Right-clicking a legend label opens a menu with these items:
  - Edit Expression…
  - Colour ▸
  - Attach Cursor ▸ (1st, 2nd, both)
  - Move to Pane ▸
  - Integrate
  - Highlight in Schematic
  - Delete
- `TraceEditDialog` edits the expression in place, keeping the id and colour. It supports a custom colour, which persists in `.plt`, and attaching cursors.
- Left-clicking a label attaches cursor 1.
- Right-clicking empty plot space opens the pane menu: Add Traces, Autorange, Zoom ▸, Panes ▸, Grid, Cursors ▸, FFT, Export ▸.
- Playwright: right-click a label, edit `V(out)` to `V(out)*2`, and the plotted max doubles.

### P0-15 Ctrl+click integrate (average, RMS, bandwidth, total noise)
*Workstream: waveform.*

**Acceptance:**
- Ctrl/⌘+click on a label shows a non-modal card with the interval, Average and RMS (RMS only for V or A).
- Stepped runs get one row per run.
- AC data shows −3 dB BW and power BW. Noise data shows total RMS noise.
- Power traces (Alt-probe) show average dissipation.
- Results match `.meas AVG/RMS` from `tspice-wave` to 1e-9 relative on a fixture. A unit test checks this.

### P0-16 Axis dialogs on click; log and dB axes
*Workstream: waveform.*

**Acceptance:**
- A click without a drag on an axis region opens that axis's dialog. Hovering shows a ruler cursor.
- **X dialog:** quantity plotted (wired in P1-46), left, tick and right, and Logarithmic.
- **Real Y dialog:** top, tick, bottom and Logarithmic.
- **Magnitude dialog:** representation (Bode, Nyquist, Cartesian; P1-45), and Linear/Log/dB.
- **Phase dialog:** phase or group delay, and unwrap.
- `PaneState` gains `xLog` and `yScale` (lin, log or db) and tick steps. Log ticks and autofit use positive values only.
- `.plt` reads and writes the Log flags and ticks. A round-trip test covers this.
- The "Logarithmic Axes" toast stub is removed.

---

## P1: major

### Schematic rendering (workstream: render)

**P1-01 Directive and comment colours swapped to the LTspice convention.**
- Light theme: directives near-black, comments blue.
- Dark theme: directives white, comments light blue.
- Acceptance: screenshot plus a token unit test.

**P1-02 Bold schematic text and a font setting.**
- `schematicFont {family, sizeScale, bold}` defaults to Arial, 1.0, bold.
- Width measurement uses the same weight, and the cache is cleared when the setting changes.
- Pin names use full size and bold. This also covers P2-07.
- Acceptance: hit boxes of bold text match the glyph extents, checked by a hit test on a long Value.

**P1-03 Live-diagnostic badges don't cover text.**
- Badges are 8 px or less, offset outside the item's box and away from text boxes.
- Info-level badges are hidden by default and below a zoom threshold.
- The pin-unconnected X is suppressed when Mark Unconnected Pins is on (P2-05).
- Acceptance: the `ts_labels` and `ts_orientations` screenshots show every label readable.

**P1-04 "Classic" palette and Color Preferences editor.**
- Add a Classic palette: grey background, blue wires, navy bodies, black text, pale-yellow IC fill. Keep "Modern".
- Add a Colors settings pane, registered by render, with a clickable sample schematic and plot, a picker per role, Reset, and import/export.
- The waveform colours tab consumes tokens from waveform.
- Acceptance: Classic is selectable, and every `--sch-*` role is editable and persists.

**P1-05 Filled IC and block bodies.**
- RECTANGLE shapes of symbols are filled with `--sch-fill`, drawn in a first pass.
- Oracle question: are only rectangles filled? Record the answer.
- Acceptance: an LT-style block reads as filled, and wires behind it are hidden.

**P1-06 Overbar pin names.** A leading `_` draws an overline over the measured width. Acceptance: a unit test plus a screenshot of `_SHDN`.

**P1-07 Schematic image export and copy.**
- `renderSchematicImage(doc, {scale, palette:'print'|'theme', format:'png'|'svg'})` renders full extent off-screen. It feeds Copy Image, Export PNG/SVG, and the print pipeline (P1-63).
- Acceptance: the exported PNG of `NE555.asc` contains the full drawing at 2×. The SVG opens in a browser.

### Schematic editing (workstream: edit)

**P1-10 Ortho stretch and "cut angled wires".**
- Stretch keeps horizontal and vertical wires orthogonal by sliding shared bends or inserting an L.
- Ctrl/⌘ during the stretch toggles back to the free angle.
- Settings toggles exist for both.
- Acceptance: a unit test in `ops.ts` stretches R1 80 units down and leaves no diagonal wires.

**P1-11 Clicking an unconnected pin starts a wire** (LTspice 26.0 behaviour).
- A pencil cursor shows on hover.
- Acceptance: Playwright clicks R2's free pin and the mode becomes Wire, starting at the pin.

**P1-12 Move a component's attribute text on its own.**
- Move, Stretch, or a press-drag on attribute text floats only that WINDOW.
- On drop it writes an instance WINDOW override (inverse-oriented, snapped) as one undo step.
- Rotate while floating toggles the text between horizontal and vertical.
- Add an "Attribute Window…" command to place a hidden attribute.
- Acceptance: drag R1's value text, save, and the `.asc` has the expected `WINDOW 3 …` line.

**P1-13 The text dialog accepts on Enter.**
- Enter means OK and Shift+Enter inserts a newline, except while autocomplete is open.
- The placement dialog also shows justification, size, a Vertical option and "(not visible)" (P2-13).
- Acceptance: T, type `hello`, Enter, click places one-line text.

**P1-14 Schematic Drafting settings pane.**
- The pane is registered by edit. It has these settings:
  - pin shorts
  - auto-scroll
  - anchors
  - unconnected pins
  - grid
  - ortho wires
  - ortho stretch
  - cut angled wires
  - undo depth
  - reverse wheel
  - cursor style
- `schematic/prefs.ts` defaults are merged into settings.
- Each setting changes behaviour, with a test per toggle where practical.

**P1-15 Find in schematic (Ctrl+F).**
- A find bar searches instance names, values, net labels and directives.
- It zooms to and highlights each match. Enter and Shift+Enter cycle through matches.
- Acceptance: searching "C1" in `NE555` zooms to C1.

**P1-16 Precise hit-testing with LTspice priority.**
- A symbol beats an attached wire at its pin. Otherwise the nearest item across all kinds wins.
- Hover shows exactly what a click will act on.
- Acceptance: an automated click-test suite covers every object type (wire, wire end, pin, body, attribute text, label, text, junction) in all 8 orientations (REQUIREMENTS 3).

**P1-17 Probe gestures.**
- Clicking the same probe target twice replaces the plot with that trace only.
- Alt+click on a wire plots the wire current with a direction arrow (*oracle* for the sign).
- Acceptance: Playwright, then a unit test of the wire-current expression builder.

### Components and attributes (workstream: components)

**P1-20 Ferrite bead uses its own editor.**
- `componentKind` treats BLOCK as hierarchical only for an X or empty prefix.
- A `BeadEditor` provides Value, Rser, Rpar, Cpar and Ipk, plus a picker from `.bead` lists.
- The Project panel no longer lists beads as child sheets. This is a shared change with netlist-hier: components exports `isHierarchicalBlock()`, which netlist-hier calls.
- Acceptance: a unit test plus a screenshot.

**P1-21 Behavioural values are accepted.**
- `R=`, `Q=` and `Flux=` expressions and parameter text never disable OK. A failed check is a warning.
- A "Behavioural" badge shows, and the E-series and stock helpers are hidden.
- Acceptance: R `R=V(a)*2` saves.

**P1-22 Parsed-value hint and the M/Meg trap.**
- Every numeric field shows "= 1 mΩ". A bare `M` on R or L (or C above 1 F) warns "M means milli…" with a one-click fix to `Meg`.
- The parser comes from `tspice-units` (WASM or bridge), replacing the duplicate in `analysis.ts`.
- Acceptance: a shared test vector set passes in Rust and TypeScript.

**P1-23 Simulation Results card in the editors and the Properties panel.**
- After a transient: RMS and peak current, peak |V|, and average power, with the step noted and a "Plot" link per value.
- After `.op`: the operating point.
- Acceptance: on a fixture RC, the values match `.meas` within 1e-6.

**P1-24 Subcircuit name drop list and parameter editor.**
- The subcircuit name is a combobox of the `.subckt` names in ModelFile, using `netlist_subckts` from P0-02.
- Every declared PARAM is listed with its default (greyed until overridden), its description from comments, and per-row and global "Restore defaults".
- Unknown parameter names are flagged.
- Block instances list the sheet's `.param` values.

**P1-25 Properties panel rebuilt on the editor model.**
- Shows effective values, with symbol defaults greyed.
- Visibility eye per attribute, kind-typed rows, value hint, reset-to-default, and a model combobox.
- Clearing a field reverts to the default. Renames are clash-checked.
- Multi-select shows mixed values as "—" and applies one undo step (P2-27).
- Acceptance: UniversalOpAmp2 shows Value2, SpiceLine and SpiceLine2.

**P1-26 Part-number search.**
- Searching `1N4148` or `2N3904` returns "Parts" hits from the component databases and from model/subckt names in included libraries.
- Placing one uses the generic symbol with Value (and Prefix X if needed) set.
- Acceptance: a unit test in `partSearch.test.ts`, then a Playwright place.

**P1-27 Clean-room starter model library.**
- Our own generic models fitted from public datasheet figures: common diodes, BJTs, MOSFETs and JFETs, and capacitor/inductor series from published tables.
- Stored in our format with provenance. Loaded as a third root in `cmpdb.rs`.
- Acceptance: with no LTspice lib configured, the diode and NPN pickers list at least 10 parts each, and a run with 2N3904 succeeds.

**P1-28 Prefix override to X for subcircuit models on primitives.**
- When a SemiEditor model resolves to a `.subckt`, the editor sets an instance `Prefix=X`, shows a badge, and checks the pin order.
- Acceptance: a vendor MOSFET subckt on `nmos` simulates.

**P1-29 Source dialog completeness.**
- Adds TABLE, a PWL file Browse button (path stored relative), PWL repeat and scale options, SCOPEDATA (*oracle* syntax), a Name field, a preview header, and an "All attributes…" footer.
- Acceptance: each option round-trips to the netlist text. Unit tests in `sources.test.ts`.

### Simulation workflow and engine (workstream: simulate)

**P1-30 Pause/Resume and Clear Waveforms.**
- The session job pauses at accepted timepoints. `sim.run` toggles Pause while running.
- The status bar shows "Paused".
- Clear Waveforms drops stored history before the current t.
- Acceptance: a Rust test pauses, resumes, and gets the same `.raw` as an uninterrupted run.

**P1-31 Run diagnostics linked to the schematic and netlist.**
- Engine errors carry the element name, the netlist line and the origin (symbol or text id).
- Problems rows select and zoom to the item.
- The "setup error:" prefix is stripped, and there is a one-line hint per error code.
- `.cir` errors become CodeMirror lint markers, with F8 for the next error, and the cursor moves to the first error after a failed run.
- `file(line:col)` text in the log view is clickable.
- The log shows in the bottom panel, not a stolen tab.
- Acceptance: running Electrometer-style broken K zooms to K3.

**P1-32 Progress detail.**
- Shows "t = 412 µs / 1.2 ms · step 3/22 · 2.9 s" and a run counter.
- Acceptance: a session progress test checks the step and total fields.

**P1-33 Descending `.step` ranges are auto-corrected.**
- The step sign is negated, with the warning "Corrected wrong sign of increment."
- The `answers.md` entry and a conformance case are added. The `.step` dialog preview matches.

**P1-34 Engine gaps in common examples**, in priority order:
1. `i()` of switches and two-terminal devices in B-sources.
2. K naming inductors inside transformer symbols.
3. `freq` in noise expressions.
4. The Chan hysteretic core.
5. Non-rational Laplace in transient.
6. phasedet.
7. Z (MESFET/IGBT).

Each lands with our own conformance circuit. Acceptance: the Educational pass rate goes from 73/82 to at least 79/82, excluding the encrypted ones.

**P1-35 SPICE solver and save defaults settings.**
- A "Simulation" pane holds integration method, tolerances, gmin/source-stepping toggles, threads, save device currents, save subcircuit node voltages and currents, and compression.
- These become default `.options`/`.save` lines passed to `sessionRun`. The netlist still overrides them.
- A convergence-failure hint links to the pane.
- Probing a missing `V(x1:node)` offers to enable subcircuit saves and re-run, instead of showing a bare toast.
- Acceptance: a Rust test confirms the default options reach the solver. Playwright covers the hierarchical-probe offer.

**P1-36 `.fra` analysis and FRA tab** (from the help pages, clean-room).
- Acceptance: our own buck-like FRA fixture runs and produces a Bode dataset within tolerance of the oracle.

**P1-37 Plot stepped `.meas` results.**
- From the log view and the Measurements panel, build a dataset (x = step parameter) and open it in a waveform tab.
- Also add "Run .meas file…" against the open waveform.
- Acceptance: on our `.step` RC with `.meas`, the plotted points match the log.

**P1-38 Generated-netlist actions.**
- Read-only netlist docs get a header bar with these actions: Edit as Netlist (Save As `.cir`, then open editable), Expanded Listing (flattened FlatCircuit dump), Refresh, and Open include.
- Acceptance: Edit as Netlist produces an editable, runnable `.cir`.

### Waveform viewer (workstream: waveform)

**P1-40 Stepped runs are distinguishable and named.**
- A distinct hue per run when there are few runs.
- An "Annotate steps" legend.
- A hover tooltip names the run.
- The cursor's run is thickened and the others dimmed.
- Select Steps gains Auto Range and Apply to all panes.

**P1-41 Keyboard cursors.**
- Left/Right moves by one sample, Shift by ×10 and Ctrl by ×100.
- Up/Down changes run or trace. With no cursors the arrow keys pan.
- C, C places both cursors.
- Label Cursor Position adds an annotation.
- Acceptance: a controller unit test plus Playwright.

**P1-42 Drag traces between panes.** Ctrl/⌘ while dragging copies. Acceptance: a `state.moveTrace` test plus Playwright.

**P1-43 Expression language unified with `tspice-expr`.**
- Waveform math is evaluated by the Rust `tspice-expr`, through a Tauri command, WASM or the dev bridge. It adds the missing functions, comparisons and booleans, `@run`, `d()`, constants, plot.defs, and a radians setting.
- `^` is XOR for real data (*oracle*).
- Acceptance: a shared vector-test file of expressions passes in Rust and in the app.

**P1-44 Plot annotations.**
- Text, line, arrow, box and ellipse in data coordinates, plus line style and colour, move and stretch, phase/gain-margin markers, and step annotation.
- `.plt` graphic, label and point values round-trip.
- Acceptance: load a `.plt` we wrote with annotations, save it, and the file is byte-identical.

**P1-45 Nyquist, Cartesian, group delay and phase unwrap.** The complex readout adds group delay and a ratio (dB and Δphase).

**P1-46 Parametric X** (the quantity-plotted expression). The cursor snaps along the curve. Acceptance: a B-H-style X-Y plot of our fixture.

**P1-47 Plot image export, copy and print.** The pane renders at 2× with its legend, in a print or theme palette, to PNG, SVG or the clipboard. Print uses the platform print pipeline (P1-63).

**P1-48 Lazy per-trace `.raw` loading.**
- The header and axis load first. Variables are fetched on demand, and visible-window min/max is requested from Rust `decimate.rs`.
- Acceptance: a synthetic 500 MB `.raw` opens in under 2 s, and adding a trace takes under 1 s.

### Netlist, symbol and hierarchy (workstream: netlist-hier)

**P1-50 Netlist editor context menu and Open include.**
- Items: Run, Stop, View Log, Cut, Copy, Paste, Undo, Find, Open .inc/.lib File, Create Symbol, Help me Edit ▸, Expanded Listing.
- Ctrl/⌘+click on an include path opens the file, resolved through the simulator's search order.
- Acceptance: Playwright opens an included file from a fixture.

**P1-51 Live netlist lint.**
- `netlist_check {path,text}` runs debounced on edit and feeds `@codemirror/lint` and the Problems count.
- Acceptance: a typo in `.tran` underlines in less than 1 s.

**P1-52 Block symbol and sheet port check and sync.**
- Live diagnostics for pin without net, port without pin, missing sheet, and spaces in the name.
- An "Update Symbol from Sheet Ports" command, also offered as a quick-fix, keeps the user's geometry.
- The netlister warns as well.
- Acceptance: a unit test per rule.

### Platform: menus, settings, files, output (workstream: platform)

**P1-60 Settings framework and parity panes.**
- A settings-pane registry, so each workstream contributes its pane from its own file, with a search box and a per-pane Reset.
- Settings persist to a JSON file in the app config directory, migrated from localStorage, with Export/Import.
- Search Paths pane: the user-files folder, symbol paths with Browse, simulation library paths passed through `libArgs`, enable checkboxes, and `$VAR` expansion.
- Operation pane: save before run, delete `.raw` on close, and icon size.
- Acceptance: every LTspice Settings tab (dialogs 419–431) maps to a pane or to a noted exclusion. This is tracked in ACTIONS.md.

**P1-61 Menu coverage and ACTIONS.md parity.**
- Implement or route the missing schematic, waveform, netlist and symbol menu items as commands land. This includes Exit on Windows and Linux, FFT and Log Axes in the waveform menus, and a ribbon/menu entry for every new command from the other workstreams.
- `menuSpec.test.ts` asserts against a checked-in list of LTspice menu ids → command ids (`docs/parity/ACTIONS.md`).
- Acceptance: the test lists at most N unmapped ids, and N only goes down.

**P1-62 Native menus show single-key and F-key hints.** Labels get suffixes without registering accelerators; F-keys are real accelerators. Acceptance: a `nativeMenu` unit test.

**P1-63 Print and PDF pipeline.**
- `print.tsx` renders the active document's full extent (schematic, plot or netlist) through each view's image API, with these options: orientation, fit, monochrome, title block, and preview.
- Export PDF is the reliable path.
- The print CSS hides the whole shell.
- Acceptance: the PDF of `NE555` is one page with the full drawing.

**P1-64 Help (F1) and keyboard cheat sheet.**
- F1 and Shift+F1 open our own clean-room docs panel, context-sensitive to the directive or dialog under focus.
- A floating cheat sheet shows the active context's bindings, with an Edit link.
- About moves off F1.

**P1-65 macOS key conflicts.**
- A physical `Control` modifier is added, separate from primary Ctrl.
- Next/previous tab use Control+Tab and Cmd+Shift+] / [.
- reloadPlt and the classic Stop are remapped off Spotlight and Hide.
- The keyboard editor warns about reserved OS chords.
- Acceptance: a `keymap.test.ts` case.

**P1-66 Examples gallery.**
- Our own example circuits are bundled as a Tauri resource.
- File and Help have "Open Examples…", a gallery with rendered thumbnails and "Open a copy".
- An installed LTspice examples folder is offered read-in-place if it is detected.

**P1-67 Float a document to its own window** for multiple monitors.
- `window.float` opens a document in a new Tauri WebviewWindow sharing the session, with Dock back.
- Also adds `window.prevTab` and a window list.

---

## P2: minor and polish

### Render
- **P2-01** Net labels:
  - Draw the anchor square only when the label is unconnected.
  - Bold text in the component colour.
  - Corner labels sit above the point.
  - Add a nudge pass so labels avoid InstName.
  - Draw junctions after labels (the label-at-junction bug).
- **P2-02** The sheet/page view grows to fit its content, and is off by default as a "Page view" toggle.
- **P2-03** IOPIN ports are outlined in the wire colour with bold black text.
- **P2-04** Junctions are filled 8-unit squares with no 3 px minimum blob.
- **P2-05** Only one unconnected-pin marker is drawn (the square). This lands with P1-03.
- **P2-06** Hover and selection look different: hover is a tint, selection gets its colour plus a dashed box.
- **P2-07** Pin names are full size and bold (lands with P1-02).
- **P2-08** Pen thickness setting, and `Wide` shapes drawn at 2× width.
- **P2-09** "Show hidden attribute text" view toggle (Ctrl+Shift+Alt+U).
- **P2-10** Anchor marks are drawn as black rings.

### Edit
- **P2-11** Auto-scroll at the canvas edge while wiring or moving.
- **P2-12** A distinct cursor per mode, plus a text caret over editable attribute text.
- **P2-13** Text dialog gains Vertical, "(not visible)", and size and justification at placement time.
- **P2-14** Configure Analysis and the `.step` dialog get "Edit as text…".
- **P2-15** Net-label dialog: a COM option and graphical previews of each port type.
- **P2-16** After placing or moving a part, wires are split at its pins and pin-short pieces are dropped (*oracle* check).
- **P2-17** Missing shortcuts and a working bus tap:
  - Implement bus taps (B).
  - Add Recenter.
  - On macOS, accept physical Ctrl+R and Ctrl+E while a part floats.
- **P2-18** Undo during placement stays in Place mode.
- **P2-19** Overlapping collinear wires are merged and zero-length stubs removed (*oracle*).
- **P2-20** Inline editing of attribute text by double-click, with Enter to commit and Esc to cancel.

### Components
- **P2-21** Models from included `.lib`/`.inc` files appear in the pickers, grouped by file.
- **P2-22** Inductor "Show phase dot" (swaps ind/ind2), and the Rser default shown as a placeholder plus a banner.
- **P2-23** A resistor stock picker (`res` CmpKind), and "Add to my parts…" record editing.
- **P2-24** `{param}` values are evaluated against `.param` and shown as "= 1 nF", with the stepped state noted.
- **P2-25** Light assisted editors for B, E, G, F, H, S, W, T and O, with consistent titles and footers.
- **P2-26** The MOSFET editor scrolls with a fixed footer, the part table is capped, and geometry is collapsible.
- **P2-27** Multi-select editing in Properties (lands with P1-25).
- **P2-28** The Part Browser's folder tree is collapsible, with "open an example using this part" from a local examples folder and an optional datasheet web search.
- **P2-29** Components panel tile names are friendly and in a curated order, and load and load2 move to Sources. This item covers panel contents only. Ribbon galleries are platform's.

### Simulate
- **P2-30** Run works from log and netlist-view tabs, and from a `.raw` that has a sibling source file.
- **P2-31** Simulations run concurrently per document, each with its own state.
- **P2-32** The dev bridge supports live (marching) waveforms. A "Marching waveforms" setting and pause control are added, and the waveform side is incremental (P2-44).
- **P2-33** `.savestate`/`.loadstate` rows are added to the transient tab and implemented.
- **P2-34** Encrypted-model failures offer "Run this circuit with LTspice" when an external simulator is configured.
- **P2-35** Netlist "Help me Edit" composers: analysis, `.step`, `.meas` (with a Test button), `.inc`/`.lib` (with Browse) and `.ic`/`.param`. Schematic directives get "Open file" for includes. Both are shared with netlist-hier: simulate owns the dialogs and netlist-hier owns the editor hookup.
- **P2-36** The success toast summarises `.meas` results with a link.
- **P2-37** `.op` and `.tf` results go to the bottom panel or right dock rather than a half-window split, with copy-as-text and a ".op labels" toggle.
- **P2-38** The log gets solver progress lines: Newton/Gmin/source-stepping messages and total iterations.
- **P2-39** A/B mode becomes "Compare with LTspice": a separate output folder, stale outputs cleaned, dashed overlay with a max-error readout, and the toggle moved to Settings › Advanced.
- **P2-40** CLI `--out` resolves includes against the source folder.
- **P2-41** *(platform)* Stale run text fixed. The Welcome screen no longer says "no simulator". Tooltips show the real bound key.

### Waveform
- **P2-42** Add Traces gets a separate filter and expression box, globs, click-to-insert, completion, grouping, and a Visible Traces mode.
- **P2-43** Axis titles with units, and a right-axis marker in the legend.
- **P2-44** Marching updates are incremental, with pause and restart.
- **P2-45** Waveforms settings pane: trace and cursor width, grid contrast, plot background (theme, dark or white), palette, and Reset Colors. The default grid contrast is raised.
- **P2-46** Cursor readout:
  - Docked, or kept away from the data.
  - Shows group delay and ratio, run i/N.
  - Values can be copied.
- **P2-47** Export dialog: traces, steps, and polar or cartesian.
- **P2-48** `.plt` round-trips colours, log, ticks, annotations and pane heights (with a test).
- **P2-49** Eye diagram.
- **P2-50** Autoranging toggle, and an off-scale trace badge.
- **P2-51** Ctrl+drag pan with axis locks, Recenter, and Esc keeping the zoom-box Δ measurement.

### Netlist, symbol, hierarchy
- **P2-52** Hierarchy › Export as Subcircuit (`.subckt`).
- **P2-53** Symbol editor context menu, and Line Style for shapes (also used for schematic Draw).
- **P2-54** "New Blank Symbol" is linked to its sheet. "Create sheet" from a symbol with no sheet.
- **P2-55** Symbol validation diagnostics: prefix and pin count, off-grid pins, BLOCK with attributes, and so on.
- **P2-56** Symbol attribute editor gets pickers for Prefix, ModelFile (Browse) and SpiceModel, plus a netlist-line preview.
- **P2-57** Full design tree in the Project panel, Up to Parent, a breadcrumb, and net highlight carried into child sheets.
- **P2-58** Netlist editor font, tab width, wrap and zoom settings.
- **P2-59** Netlist outline panel, go-to-definition, and probing from the text (Alt+click on a node).
- **P2-60** Symbol editor polish: centred origin, grid snap by default, sample attribute text, symbol-specific mode hints.
- **P2-61** *(edit)* The canvas paints fully on first non-zero size and on tab activation, fixing the grey band.

### Platform
- **P2-62** Keyboard editor: Import/Export, a Clear button instead of Backspace, a "Mouse & fixed keys" list, and a confirm when a binding is stolen.
- **P2-63** Recent files: disambiguated names, Remove, Reveal, pinning, a cap of 16, and OS recents.
- **P2-64** Open filters and file associations complete. A `.plt` opens its `.raw`.
- **P2-65** Secondary accelerators, and Alt and F10 keyboard navigation of the browser menu bar.
- **P2-66** "Connect AI Assistant…" dialog for our MCP server.
- **P2-67** Tab and recent-file context menus (Close Others, Reveal, Copy Path, Split Right).

---

## Shell notes (not in any workstream)

These go to the shell agent:
- The ribbon and docks currently render unstyled in the dev server and the desktop app.
- The harness `.sch-host` collapses to 39 px or 0 px. Render (P0-07) fixes the harness CSS it owns, but the shell CSS must not regress it.
- The hint bar shows schematic text in the symbol editor.
- The Components panel says "Open a schematic…" in netlist and symbol contexts; show an outline or the symbol tools instead.
- The netlist Home ribbon has only Undo, Find and Run.
- Waveform contextual ribbon tab with labelled, coloured groups: Zoom, Traces, Panes, Cursors, Analyze, Axes, Export. Platform supplies the commands and descriptions.
- Insert gallery for transistors and op amps.
- `@media print` must hide the ribbon and docks. This coordinates with P1-63.
- The A/B toggle is visible in the Simulate tab (P2-39).
- REQUIREMENTS observations: washed-out disabled icons, a stale res/res2 thumbnail, the window title, and the symbol-style setting.
