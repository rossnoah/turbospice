# Parity review 2: whole app after UI round 2 and the engine merge (2026-10-08)

**Scope.** `main` at `7df9b40`. That includes:
- UI round 2: keyboard profiles, the LTspice and publication plot styles, part-dialog fixes and flow polish;
- the 0f2-1..3 engine merge. Conformance is 334 tests: 331 pass, 3 known-diff, 0 fail.

**Desktop app.** I restarted it with `pnpm tauri dev`. It built and opened (`00-desktop-window.png`). Someone was already using it, with LTspice 26 keys and the Open Examples dialog up, so I only took a screenshot and sent it no input.

**Browser walkthrough.** I drove the app in browser mode on port 1499 with Playwright, against the real dev bridge and engine. It started from a fresh profile, so the first-run screen appeared. The walkthrough repeated REVIEW-1:
- drew an op-amp inverting amplifier using only the ribbon and keys;
- set values in the part dialogs;
- configured `.tran 5m` and `.ac dec 20 10 10Meg` in the analysis dialog;
- ran, probed, placed a cursor, integrated, ran an FFT;
- added `.step param Rf list 10k 47k 100k` and two `.meas`;
- opened the netlist, the symbol editor and the `hier_top`/`hier_div` hierarchy.

New in this round:
- the four keyboard profiles (TurboSpice, LTspice 26, LTspice classic, KiCad), checking keys in each;
- the cheat sheet;
- the LTspice and publication plot styles;
- plot export;
- the native shortcuts on macOS (⌘ keys, ⌃Tab).

**Screenshots** are in `app/docs/screenshots/review-2/`.

## Verdict

Every REVIEW-1 blocker and major item is fixed except one remnant of R1-07: the netlist view still shows `X§X1`.

The core loop now runs cleanly the first time:
- typing a value replaces the default;
- the source dialog writes `SINE(0 1 1k)` plus `AC 1` with no stray `V`;
- results open with nothing plotted;
- stepped runs get distinct colours and a step key;
- the cursor readout sits beside the plot.

Results were correct:
- the gain was 1, 4.7 and 10 for the three steps (`.meas` reads 1, 4.7 and 9.999);
- the AC response was flat at 0, 13.4 and 20 dB with 180° phase.

The keyboard profiles work as advertised:
- LTspice classic: F3 wire, F2 component, F5 delete;
- KiCad: A adds a symbol, W draws a wire;
- LTspice 26: P opens a component, ⌘A toggles anchors.

The status bar shows the active profile, the ribbon tooltips show its keys, and the cheat sheet follows the active editor.

The plot styles are good:
- **LTspice style** gives a black plot, a dotted grid and LTspice's cursor window.
- **Publication style**, exported at 300 DPI, gives a framed plot with a minor grid and a clean legend. It is suitable for a paper (`37-exported-publication.png`).

There are no P0 blockers. What remains is two P1s (one bug, one gap in the native macOS feel) and a set of layout bugs.

---

## REVIEW-1 items: status

| Item | Status | Evidence |
|---|---|---|
| R1-01 value field not pre-selected | **Fixed.** The value is selected on open (`R` selected 0–1), so typing `10k` stores `10k`. | `07-rightclick-resistor.png` |
| R1-02 placeholder `V` kept as an "Other option" | **Fixed.** Other options is empty. The Sine tab is prefilled `0 1 1k`. The result is `Value=SINE(0 1 1k)`, `Value2=AC 1`. | `08`, `09` |
| R1-03 every run auto-plots an arbitrary node | **Fixed.** The plot is empty with "Click a wire or part … to plot it" and **Add traces…**. Auto-plotting labelled nets is opt-in. | `15-tran-run.png` |
| R1-04 stepped traces hard to tell apart | **Fixed.** There is a STEPS key with `rf=10k / 47k / 100k` in distinct hues. Traces are told apart by dash style. | `23-stepped-ac.png`, `25-tran-stepped.png` |
| R1-05 cursor readout covers the data | **Fixed.** The readout and the Σ integrate card dock in a rail beside the plot. | `18-cursor1.png`, `38-integrate.png` |
| R1-06 schematic tile framed too small | **Fixed.** The tile opens at 67–77%, and a run closes the output panel to give the tiles room. It is still smaller than LTspice's when far-away directives widen the drawing's extent. | `15`, `20` |
| R1-07 internal `§` markers in the UI | **Mostly fixed.** The OP pane shows `Ix(x1:in)`. The part menu shows `Plot Ix(X1:invin)`. The `;§pnba` comment is now a `pins: invin · noninvin · out` hint. **The netlist view still shows `X§X1`** on line 3. | `44-hier-op-run.png`, `29-netlist-view.png` |
| R1-08 clean-room: dev bridge loads ADI's extracted `opamp.sub` | **Fixed.** The bundled `library/sub/opamp.sub` is used, and the log lists it under "Files loaded". The part browser describes it. Writes into the shipped library are refused. | `27-spice-log.png`, `03` |
| R1-09 `ACTIONS.md` stale | **Fixed.** It is regenerated: 435 actions (391 done, 3 partial, 24 planned, 17 excluded, 0 unmapped), with a "Remaining gaps" table. | `docs/parity/ACTIONS.md` |
| R1-10 `bjt/pushpull_tran` fails | **Fixed.** It passes: `I(D1) max` 6.7e-2 against a limit of 8e-2. | `conformance/REPORT.md` |
| P2 pending directive lost when typing `.` | **Fixed.** An "Unplaced SPICE directive" dialog offers Keep / Discard / Place it here. | `11-dot-while-pending.png` |
| P2 Symbol Attributes Prefix box squashed | **Fixed.** The box is 88 px wide. | `41-symbol-attributes.png` |
| P2 bundled symbols edited in place | **Fixed.** A toast appears on open, and Save offers **Save a copy to my symbols**. | `40`, `42` |
| P2 block labels overlap | **Fixed.** The block reads `in · divider · out`. | `43-hier-top.png` |
| P2 AC value hidden on the schematic | **Fixed.** `AC 1` shows under `SINE(0 1 1k)`. | `15` |
| P2 measurement formatting `1000m` | **Fixed.** Values read `1`, `4.7`, `9.399`, `20`. | `26-measurements.png` |
| P2 SPICE log in UTC; "Done in 0.00 s" | **Fixed.** Times are local, and the status reads "Done in 18 ms". | `27` |
| P2 SPICE log: `.OP point found by inspection.` printed twice per step | **Open.** It is still printed twice per step. | `27` |
| P2 netlist view says "Not saved yet" | **Fixed.** The location shows the path and "Written by the last run". | `29` |
| P2 FFT Properties says "Analysis: ac" | **Fixed.** It reads "FFT (spectrum of a transient)", with source, window and points. | `54-fft.png` |
| P2 Run while a directive is still unplaced | **Fixed.** It asks "Place it and run / Discard it and run / Keep placing it (don't run)". The dialog clips its buttons (see G-05). | `23a` |
| P2 duplicate Ferrite bead tile | **Fixed.** The tile is renamed "Bead (alt)". | — |
| P2 desktop title bar shown twice | **Fixed.** The traffic lights now sit in the app's own blue bar. | `00-desktop-window.png` |
| P2 File backstage sparse | **Improved.** It has large Location and Print tiles, a recent-files list and shortcut chips. The page is still mostly white below the list. | `55-file-backstage.png` |
| P2 analysis tab strip scrollbar | **Fixed.** | `13-analysis-dialog.png` |
| P2 dev-bridge HTTP 500 in the console | **Not seen.** The whole session logged no console errors. | — |

---

## Remaining gaps

### P1: major

**G-01 The desktop settings file is never created on a fresh install.**
- **Log:** `pnpm tauri dev` logs `settings file unreadable … ~/Library/Application Support/dev.turbospice.app/settings.json: No such file or directory`. After that, every change logs `saving settings failed … No such file or directory`.
- **Cause:** `installSettingsFile` (`app/src/settings/persist.ts`) treats a missing file as unreadable, so it never writes the first copy. The later writes then fail because the app config directory doesn't exist.
- **Effect:** settings (profile, theme, plot style) survive only in WebView localStorage. The settings file, and anything that relies on it, silently does nothing.
- **Fix:**
  - treat ENOENT as "no file";
  - create the parent directory before writing;
  - add a test with a missing directory.

**G-02 In the default TurboSpice profile on macOS, ⌘C is LTspice's Duplicate, not Copy.**
- **Repro:** select R1 and press ⌘C. A floating duplicate ghost follows the mouse and the editor is in Duplicate mode (`53-cmd-c-on-selection.png`). Esc drops the ghost and a second Esc leaves the mode.
- The profile's own blurb promises "your platform's standard shortcuts". On a Mac, ⌘C copies silently and ⌘V pastes. ⌘D is already Duplicate in this profile.
- **Proposal:** in the TurboSpice profile, bind ⌘C to `sch.copy` (plain clipboard copy, no mode) and keep ⌘D for Duplicate. Leave ⌘C = Duplicate in the LTspice 26 and classic profiles.
- **Other non-native choices in this profile:**
  - ⌘G toggles the grid, where macOS uses it for Find Next;
  - ⌘E mirrors, where macOS uses it for "use selection for Find";
  - Collapse Ribbon is ⌘F1, where Office for Mac uses ⌥⌘R.

  These are defensible as LTspice muscle memory, but they should be reviewed against the "feels native" goal in TODO 1.

### P2: minor and polish

- **G-03 The `X§X1` instance name is still in the netlist view.**
  - Line 3 of the generated netlist reads `X§X1 N001 0 out opamp …` (`29-netlist-view.png`).
  - Either show `X1` in the view and keep `§` only in the file written for LTspice compatibility, or add a hover note explaining it.
- **G-04 The waveform ribbon overflows at 1440 px.**
  - "Save .plt" and "Open .plt" end at x = 1462, off the window edge (`57-waveform-ribbon-overflow.png`, `34`).
  - Office collapses the rightmost groups into a single drop-down button as the window narrows. The ribbon needs the same overflow rule.
- **G-05 The "Unplaced SPICE directive" run dialog clips its buttons.**
  - The three buttons are wider than the dialog, so "Keep placing it (don't run)" is cut off on the left (`23a-run-with-unplaced-directive.png`).
  - Either wrap the buttons or widen the dialog.
- **G-06 The cursor rail collapses when another document opens in the lower tile.**
  - After opening `opamp.asy` in the tile below the plot, the CURSORS rail shrank to about 130 px. The x and y values were clipped away (`40-symbol-editor.png`).
  - Give the rail a minimum width, or let it float when the plot is narrow.
- **G-07 The cheat-sheet panel stays on top of everything.**
  - After ⌘/, the "Keys · …" panel ignores Esc and outside clicks, and it floats over the File backstage (`55-file-backstage.png`).
  - Close it with Esc, or at least keep it below the backstage and modal dialogs.
- **G-08 The integrate card footer says "Ctrl+click" on macOS.** The gesture is ⌘+click there, and the tooltip already says so (`38-integrate.png`).
- **G-09 The SPICE log still prints `.OP point found by inspection.` twice per step** (`27-spice-log.png`).
- **G-10 The setup commands are disabled when the plot is active.**
  - With a waveform document active, the Simulate tab greys out Configure Analysis, .step Sweep, Directive and Netlist (`18`, `30`).
  - The plot belongs to a known schematic, so these could act on it, much as LTspice lets you edit the simulation command from the plot window.
- **G-11 Publication export defaults.**
  - The default size is 1200 × 460 px at 300 DPI, which is 12.5 × 4.8 in. A one-column figure is about 3.5 in wide.
  - Tick labels are in ms while the axis title says "Time (s)".
  - Suggestions: offer one-column and two-column size presets, and keep the tick and title units consistent.
- **G-12 LTspice-style screenshots still show the STEPS key** (`34-ltspice-style-larger.png`). LTspice has no step key, so the style could hide it to make screenshots indistinguishable.
- **G-13 The Project panel mixes trees.** After opening `hier_top.asc`, the root row reads `hier_top`, but `inverting.asc`/`.raw` are listed beneath it (`43`). When the waveform is active, the root row disappears (`18`).
- **G-14 The probed net has no highlight.** After probing `out` and then the input, only the input wire stays highlighted on the schematic. LTspice colours each probed net in its trace colour.
- **G-15 First-run screen.** The output panel opens empty under the welcome card on first run, and it pushes "Help" to the bottom edge (`01-first-run.png`). Keep it closed until there is a document.
- **G-16 Labels crowd on the schematic.**
  - The op-amp's `X1` sits on the triangle's top edge, next to R2's `{Rf}` (`15`).
  - In the `hier_top` fixture, `V1` overlaps the data-flag diamond (`43`).
- **G-17 The File backstage is still sparse below the recent-files list.** Office fills this area with pinned files and templates.

### Engine (from ENGINE-STATUS, not re-measured here)

- IGBT:
  - tspice doesn't write the four internal IGBT vectors LTspice does, so those tests use `vars=any`;
  - the off-state capacitances are only within 10–20%;
  - the gate-off leakage near breakdown is off;
  - the on-state ringing in the chopper is larger than LTspice's;
  - the `.dc` sweep is slower than LTspice (3.1 s against 1.9 s).
- A-device outputs with Trise/Tfall into a load: the ramp shape differs. With `.tran steady`, the time grid around the clock edges keeps 441 points against LTspice's 281.
- The stepped-run `.log` doesn't list each step value the way LTspice does (`.step I1=2e-05`).
- The harness now ignores pairs of opposite crossings that stay within 1% of the golden swing, so the `tran_inductive` edge count passes. This changes how every edge test is judged, so it should be reviewed.

### TODO items (docs/TODO.md)

| TODO | State |
|---|---|
| 1 Keybindings | **Done**, apart from G-02 and the native-key review above. Four profiles, a first-run picker, record-key search, conflicts, Import/Export JSON and a printable cheat sheet. |
| 2 Benchmarks | **In progress.** The `bench/` suite (generator, about 158 circuits, a three-engine runner, a report and repros) is on `main`. Xyce and QSPICE aren't in it yet. |
| 3 Cathode integration | **Design only.** `docs/integration/CATHODE.md` is the plan; nothing is implemented. |
| 4 Plots | **Done.** TurboSpice, LTspice and publication styles, plus PNG/SVG/PDF export with a style override, DPI and an include-cursors option. Polish is G-11 and G-12. |

## Checked and fine

| Area | Result |
|---|---|
| First run | A profile picker with four cards and sample keys. The status bar shows the profile ("TurboSpice keys", "LTspice 26 keys", "KiCad (eeschema) keys") (`01`). |
| Ribbon | Coloured, labelled icons. Disabled items keep their colour at lower opacity. There is a contextual Plot Tools › Waveform tab (`02`, `12`, `30`). |
| Part browser | Search, folder tree, preview, description, pins and path (`03`). |
| Wiring, grounds, net labels | The net-label dialog offers Ground, COM, port types and the existing names (`05`, `06`). |
| Analysis dialog | Seven tabs. It replaces the analysis in place and comments out the other one (`.tran 5m` / `;.ac …`). There is a live directive line (`13`, `14`, `19`). |
| `.step` dialog | A live point list and a directive line kept in sync with the fields (`21`, `22`). |
| Probing, cursors, integrate, FFT | All work. The FFT dialog lists windows, smoothing and an any-length point count (`17`, `18`, `38`, `54`). |
| Hierarchy | Right-clicking the block opens a dialog with Open sheet and Open symbol, sheet parameters and the operating point. Pushing in gives the breadcrumb `hier_top › X1 hier_div`, and hovering shows the parent's `V(vout) = 3.333V` (`45`, `46`). |
| Keyboard settings | Profile cards, per-editor tables, Record key, Conflicts, Export/Import and Cheat sheet (`48`–`50`). Tooltips follow the profile (`51`). |
| Plot export | PNG/SVG/PDF with a style override (As on screen / LTspice / Publication / TurboSpice / TurboSpice on white), DPI, size and include cursors. It also copies to the clipboard (`35`, `37`). |
