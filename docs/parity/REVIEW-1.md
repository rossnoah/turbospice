# Parity review 1: whole app after the 13-branch merge (2026-10-07)

**Scope.** `main` at `f503530`, after the ea4-2..7 and fd9-1..7 merges. I restarted the desktop app with `pnpm tauri dev` so the merged Rust loaded; it built and opened (`00-desktop-window.png`). I drove the UI in browser mode on port 1499 with Playwright, using the real dev bridge and engine. No input was sent to the desktop.

**Walkthrough.**
- Drew an op-amp inverting amplifier from scratch using only the ribbon: an `opamp` part, two resistors, V1, wires, grounds and net labels.
- Set the values in the part dialogs and added `.param` and `.lib opamp.sub`.
- Configured `.tran 5m` and `.ac dec 20 10 10Meg` in the analysis dialog and ran both.
- Probed `out`, added cursor 1, used Ctrl+click integrate, the axis dialog and FFT.
- Stepped `Rf` (`.step param Rf list 10k 47k 100k`) and read two `.meas`.
- Opened the generated netlist, opened and edited the op-amp symbol, and pushed into a hierarchical block (`hier_top`/`hier_div` fixtures).

**Judged against.** `docs/parity/REQUIREMENTS.md` and local window captures of LTspice 26 (not committed).

Screenshots are in `app/docs/screenshots/review-1/` and are referenced by file name below.

## Verdict

The core loop works end to end, and much of it is already better than LTspice:
- draw, edit values, configure, run, probe, cursor, `.step`, `.meas`, netlist, symbol, hierarchy;
- the ribbon with coloured, labelled icons and rich tooltips (REQUIREMENTS 1);
- the analysis and `.step` dialogs with live directive previews;
- the source dialog with its waveform preview;
- the Problems panel, the Measurements table, the integrate popup, the FFT dialog, and the hierarchy breadcrumb.

Simulation results were correct. Gain was 1, 4.7 and 10 for the three `Rf` steps, and the AC gain was 20 dB with 180° phase.

The blockers are two **value-entry traps in the part dialogs**: both silently produce a broken or wrong netlist the first time a user types a value.

---

## P0: blockers

### R1-01 The resistor value field isn't pre-selected, so typing appends to the default
- **Repro:** right-click a freshly placed resistor. The Resistance field has focus with the caret after `R`. Typing `10k` and pressing Enter stores **`R10k`**, which then fails in SPICE.
- LTspice pre-selects the value, so typing replaces it.
- **Affects:** every part editor whose default value is the symbol placeholder (`R`, `C`, `L`, ...).
- **Fix:** select all on open, or open with an empty field when the value equals the symbol default.
- **Screenshot:** `09-rightclick-resistor.png`.

### R1-02 The voltage-source dialog keeps the placeholder `V` as an "Other option"
- **Repro:**
  1. Open a new `voltage` source. The value is `V`, and the dialog shows `V` under *Other options* on the DC tab.
  2. Choose **Sine** and fill in the offset, amplitude and frequency.
- **Result:** the value is saved as **`SINE(0 1 1k) V`**, and the preview line already shows `V1 n+ n- SINE(0 1 1k) V AC 1`.
- The stray `V` is an invalid token. The user has to find and clear *Other options* by hand.
- The same check is needed for `current` (`I`).
- **Screenshots:** `10-voltage-source-dialog.png`, `11-vsource-sine.png`.

## P1: major

### R1-03 Every run auto-plots an arbitrary node
- After each run a waveform tab opens with `V(n001)` already plotted. In this circuit that's the op-amp summing node, which is meaningless to the user (`22-ac-run.png`, `33-tran-stepped.png`).
- With no `.plt`, LTspice opens an empty plot and waits for the user to probe (reference captures 07 and 10).
- **Fix:** either plot nothing, or plot something chosen on purpose (for example a labelled `out` net) and say why.
- The auto-plotted trace is also lower-case (`V(n001)`) while probed ones are upper-case (`V(N002)`). The same net could appear twice under different names.
- **Status: fixed** (waveform branch). Results open with nothing plotted, as in LTspice. An opt-in Settings › Waveforms option, "plot the nets you labelled", plots the schematic's labelled nets (FLAGs). Constant rails are skipped. Without a schematic, generated (`N001`) and numeric nodes are skipped. Checked by `plot-visual-test` and `themes.test`.

### R1-04 Stepped traces are hard to tell apart
- With one trace, each step gets its own colour (green, pink, blue).
- With two or more traces, each trace's steps are drawn in shades of that trace's colour. For example, the three `V(out)` steps are three near-identical maroons in `36-tran-probe-out.png` and `29-stepped-ac.png`.
- No legend says which line is which step. The only way to tell is the cursor's `rf=10k (1/3)` selector.
- LTspice gives every step a distinct colour (reference captures 08, 09 and 13).
- **Fix:** add a step legend or a step colour key, and use clearly distinct hues.
- **Status: fixed** (waveform branch, after review round 2):
  - Every step has its own hue from a dedicated step palette that never wraps. The first 12 steps are distinct OKLCH hues at alternating lightness, and there are 36 distinct colours before the palette goes to golden-angle hues.
  - A step's colour depends on the run number alone. It keeps its colour in every trace and when other steps are hidden, even when only one is left.
  - A one-row step key outside the plot shows the steps. Click a chip to hide or show a step, and Alt+click to show only that step. Steps that don't fit go under "+N more".
  - In a stepped plot, traces are told apart by line style, and every magnitude and phase pattern is different. Trace names are neutral, so they never look like a step's colour.
  - A cursor no longer dims the other steps.

### R1-05 The cursor readout covers the data
- The *Cursors* card is docked inside the plot, top right, over the traces (`25-cursor1.png`, `29-stepped-ac.png`). In this AC plot it hides the roll-off region the user is measuring.
- The integrate popup does the same over the left half (`48-integrate.png`).
- **Fix:** move it outside the plot area, or make it auto-avoid the traces under it and remember a dragged position.
- **Status: fixed** (waveform branch). By default the readout and the integrate card dock in a rail beside the plot. When floating, the card goes to the spot inside one pane's plot area that covers the least data, so it never sits on axes, tick labels or a pane divider. A dragged position is remembered.

### R1-06 The schematic tile is framed too small after a run
- After the run tiles the window into waveform plus schematic, the schematic sits at 54%. The circuit fills about a quarter of the tile and the text is tiny (`22-ac-run.png`, `36-tran-probe-out.png`).
- LTspice fills its schematic tile (reference capture 03).
- A new sheet created with ⌘N in a short tile opened at 33%, with a resistor a few pixels tall.
- This is P0-07 regressing in the tiled layout. Fit-to-content should apply to the tile's own size and cap the zoom-out.

### R1-07 Internal `§` markers reach the UI
- The Operating Point pane lists `Ix(x§x1:in)` and `Ix(x§x1:out)` (`45-hier-op-run.png`).
- The generated-netlist view shows `X§X1 … ;§pnba invin)noninvin)out` (`37-netlist-view.png`).
- Even if the `.net` file has to keep LTspice's back-annotation form, these labels should show `Ix(X1:in)`. The netlist view should hide or explain the `;§` annotation comment.

### R1-08 Clean-room: the dev bridge loads ADI's extracted library from `re/`
- `.lib opamp.sub` resolved to `/Users/noah/Code/turbo-spice/re/extract/lib/lib/sub/opamp.sub` (SPICE log, `35-spice-log.png`). That is ADI's extracted file.
- Even in dev mode, library auto-detection must not point at `re/extract`. Tests and screenshots could otherwise silently depend on vendor models. Use the user's installed LTspice library or our own fixtures.
- We also don't ship an `opamp` subcircuit of our own. A user without LTspice installed gets an undefined-subcircuit error from the turbo-spice `opamp` symbol, whose description says it "needs a .subckt named by Value".
- **Fix:** ship a clean-room ideal op-amp `.sub`, or have the bundled `opamp` symbol default to one.

### R1-09 `docs/parity/ACTIONS.md` is stale
- It lists 96 actions as *planned*, but many of them work today, including:
  - clicking a trace name to attach cursor 1;
  - Ctrl+click a trace name for average/RMS;
  - clicking an axis to open the axis dialog;
  - the right-click trace and pane menus;
  - the right-click schematic menu (Shift+right-click on parts);
  - Paste;
  - Execute .MEAS script ("Run .meas file…" in Measurements).
- **Fix:** update `app/src/commands/ltspiceActions.ts`, then regenerate the file so the table can be trusted again.
- The rows that are still missing after that are the real gap list. From the table, they include:
  - Copy bitmap / EMF export;
  - Bill of Materials and Efficiency Report;
  - Eye Diagram;
  - phase and gain margin annotations;
  - Visible Traces;
  - Set Probe Reference;
  - the Waveforms, Compression, SPICE and Netlist Options settings pages.

### R1-10 Engine: `bjt/pushpull_tran` conformance fails after the merge
- The worst error is 0.255 against a 0.08 tolerance, in a ringing stretch around 23.7 µs. The ea4-7 transient predictor accepts a step there that LTspice rejects.
- It passes with `TSPICE_NO_PREDICT=1`.
- **Fix:** tighten the predictor's LTE acceptance, or reject on predictor/corrector disagreement, then re-run the full conformance suite.

## P2: minor and polish

- **Pending directive lost.** In the SPICE-directive dialog, Enter accepts and Shift+Enter adds a line, which is fine. But typing `.` while a directive is waiting to be placed opens a new directive dialog and silently drops the one being placed: `.lib opamp.sub` was lost (`14b-directive-typed.png`). The new dialog should ask first, or the old directive should be placed first.
- **Symbol Attributes dialog:** the Prefix text box is squashed to about 20 px beside the prefix drop-down, so it's unreadable (`43-symbol-attributes.png`).
- **Symbols open in place in the shipped library.** "Open Symbol" on a bundled part opens `library/sym/OpAmps/opamp.asy` and makes it editable, so Save changes the shipped library. Offer "Save a copy to my symbols" instead.
- **Block labels overlap.** On the hierarchical block body, the pin labels overlap the block name ("individe**out**") (`44-hier-top.png`).
- **AC value hidden.** A source's `AC 1` (Value2) is hidden on the schematic by default. LTspice shows it (reference capture 03 shows `AC 1.`).
- **Measurement formatting:** 0.99998 shows as **`1000m`** in the Measurements table. It should read `999.98m` or `1` (`34-measurements.png`).
- **SPICE log:**
  - `Start Time` is printed in UTC rather than local time.
  - `.OP point found by inspection.` is printed twice per step.
  - The status bar says "Done in 0.00 s" (fine, but it reads as a failure).
- **Generated netlist view:** it says "Location: Not saved yet" even though `inverting.net` was written next to the schematic.
- **FFT Properties:** the FFT result's Properties panel says "Analysis: ac".
- **Run with no analysis:** the dialog → OK runs at once while the `.op` directive is still waiting to be placed. The sheet then stays in "Place directive" mode with the result already on screen (`58-run-error.png`). Place the directive first, then run.
- **Duplicate component tile:** the Components panel shows two "Ferrite bead" tiles (`01-startup.png`, `00-desktop-window.png`).
- **Desktop title bar shown twice:** the macOS title bar ("TurboSpice") sits above an in-app blue title bar that says "TurboSpice" again (`00-desktop-window.png`). Use an overlay or transparent title bar, or drop the in-app title, to get back about 40 px.
- **File backstage is sparse.** The Info page is mostly white with small 16 px icons (`51-file-backstage.png`). It's thin next to the dense Office look the user asked for (REQUIREMENTS 1).
- **Analysis dialog tab strip:** a stray vertical scrollbar thumb appears at its right edge (`18-analysis-dialog-tran.png`).
- **Console error:** a dev-bridge request returned HTTP 500 during the first run, logged in the browser console. It had no visible effect, but it should be found and fixed.

## Checked and fine

| Area | Result |
|---|---|
| Ribbon (REQUIREMENTS 1, 5) | Colour icons with labels, rich tooltips with key chips, a subtle gradient and shadow, and contextual Waveform and Symbol tabs (`03`, `17`, `40`, `41`, `50`). |
| Earlier REQUIREMENTS observations | Icons are coloured with no document open. The res thumbnails are zigzag. The title is TurboSpice. The American/European symbol style setting exists (`52-settings.png`). |
| Ground symbols | Drawn the LTspice way round (P0-09) (`08-wired.png`). |
| Analysis dialog | Remembers the commented-out alternative. Switching `.ac` → `.tran` comments out the other analysis (`20`, `33`). |
| `.step` dialog | Pre-fills the `.param` name, has a live point list, and accepts a list sweep (`28`, `28b`). |
| Probing and cursors | Click a wire to probe it. Hover readout in the status bar. Cursor 1 by clicking a trace name, with readout of magnitude, phase and group delay. Ctrl+click integrate per step. Axis dialog on click. Trace and pane menus. FFT (`24`–`27`, `48`, `49`, `55`, `56`). |
| Symbol editor | Opens from Shift+right-click → Open Symbol. Has its own ribbon, context menu and Attributes dialog (`38`–`43`). |
| Hierarchy | Push in from the part menu (Open Sheet). Breadcrumb in Project. Hovering inside the child reports the parent net's voltage (`V(vout) = 3.333V`) (`46`). |
| Run failures | A toast with a hint, Problems and Show log, plus pin-level warnings (`58-run-error.png`). |
