# LTspice GUI and waveform-viewer feature catalog (UX reference)

Target: LTspice 26.1.1. Sources: `help:<page>` (a page of the LTspice Help), `ref:<page>`
(the LTspice assistant reference), changelog notes. Brief by design; see the cited pages for details.

## 1. Application structure

- MDI app with schematic (`.asc`), symbol (`.asy`), netlist (`.cir/.net/.sp`) text editor, waveform
  (`.raw`) and log windows; tabs; tile horizontally/vertically (auto-rescaled on resize, 26.0.2).
- "Verb-noun" editing: choose a command (move/drag/delete/duplicate...), then click objects.
- Schematics editable while a simulation runs; edits affect subsequent runs. Simulates the
  in-memory schematic (option to save all files on run).
- Settings (Tools > Settings): Compression, Save Defaults, SPICE, Schematic (drafting), Netlist,
  Search Paths, Waveforms, Operation, Hacks (deprecated), Internet (help:settings).
- Integrated local MCP server (26.1.0) with `ltspice-mcp-bridge.exe` (stdio, loopback only); can read/
  edit schematics and netlists, run simulations, read logs and waveform data; edits go to undo history;
  auto-configures Copilot, Claude Code, Claude Desktop, Cursor (help:Third_Party_AI_Tools).

## 2. Schematic editor

| Feature | Notes | Source |
|---|---|---|
| Commands | Undo/Redo, Text (comment), SPICE Directive (included in netlist), SPICE Analysis (Configure Analysis dialog with tabs per analysis, maps edits to schematic text, toggles comment/directive), Resistor/Capacitor/Inductor/Diode/Component, Rotate, Mirror, Draw Wire, Label Net, Place GND, Delete, Duplicate (cross-schematic paste), Move, Paste, Stretch, Bus tap | help:basicschematicediting, ref:LTSPICE-MENU-REFERENCE |
| Wiring | Click to start; clicks add segments; joins existing wires; drawing a wire through a component auto-cuts it (series insertion) unless "Allow direct component pin shorts"; 26.0.0: clicking an unconnected pin starts a wire; orthogonal snap (Ctrl toggles) | help:basicschematicediting, help:draftingoptions |
| Net labels | Name nodes; port types input/output/bidirectional (graphical only); `$G_` prefix = global; `COM` symbol not special; GND = node 0 | help:labelanodename |
| Comments vs directives | Shift+click toggles text between comment and directive | ref:LTSPICE-KEYBOARD-SHORTCUTS |
| Text overbar | Text starting `_` (e.g. `_FAULT`) is drawn with an overbar | ref:LTSPICE-KEYBOARD-SHORTCUTS |
| Component editing | Expert mode (right-click text), Assisted mode (right-click body: type-specific dialogs, e.g. PWL editor, semiconductor picker), Super Expert (Ctrl+right-click body: all attributes, visibility) | help:editingcomponents |
| Place Component dialog | Symbol browser with search-as-you-type, previews, descriptions, ADI product selector/datasheet links, example-circuit button, "All" directories view, search paths | help:placingcomponents, CL:24.1.0 |
| Hierarchy | Block = schematic + same-named symbol (type "Block", no attributes) found in top-level directory; open instance from right-click; pass parameters per instance; cross-probe in context; unlimited depth; Hierarchy > Generate Subckt Netlist (26.0.0) | help:rulesofhierarchy, help:navigatingthehierarchy |
| Symbols | Draw body (lines, rects, circles, arcs, text), pins (label justification TOP/BOTTOM/LEFT/RIGHT/NONE, netlist order), attributes (Prefix, Value, Value2, SpiceModel, ModelFile, SpiceLine...), attribute window visibility; Prefix override per instance (e.g. M -> X); `Prefix=X` + `SpiceModel` + `Value2` auto-includes library and locks attributes; ModelFile gives subckt drop-list | help:addingattributes, help:addingthepins, help:drawingthebody |
| Auto symbol generation | From a schematic (Hierarchy > Open this Sheet's Symbol) or from a `.subckt` line in a netlist (right-click > Create Symbol); placed in working dir; ModelFile stores base name only (26.0.0) | help:automaticsymbolgeneration |
| Drafting options | pin-short policy, autoscroll, anchor marks, unconnected-pin marks, grid, ortho snap/stretch, cut angled wires, undo history size, pen thickness, thick lines, reverse wheel | help:draftingoptions |
| Netlist options | Convert `μ` to `u`; reverse component order; include default `.model D D` etc.; auto `.lib` standard and `user.*` libraries | help:netlistoptions |
| PCB netlist export | Accel, Algorex, Allegro, Applicon Bravo/Leap, Cadnetix, Calay, Calay90, CBDS, Computervision, EE Designer, ExpressPCB, Intergraph, Mentor, Multiwire, PADS, Scicards, Tango, Telesis, Vectron, Wire List | help:pcbnetlistextraction |
| Search paths | Priority: active schematic folder (+subfolders), Search Paths entries, User Files (Documents\LTspice), ADI library. Environment variables supported; paths act as roots for relative paths; `user.dio/.mos/.res/.cap/.ind/.bead/.jft/.bjt` user libraries | help:symbolandlibrarysearchpaths |
| Colors | Tools > Color Preferences (schematic, waveform, netlist editor) | help:schematiccolors, help:colorcontrol |
| Netlist editor | Syntax colorizing; GUI "help me edit" composers for directives; Create Symbol from `.subckt` | help:externallygeneratednetlists |

## 3. Probing and cross-probing

- Click wire: plot voltage; click 2-terminal component body: current; click pin: pin current
  (positive into pin); drag node-to-node: differential voltage (red/black probes).
- Alt+click component body: instantaneous power (W) as an expression; Alt+click wire: wire current.
- Double-click a probe: plot only that trace. Works at any hierarchy level if subckt data is saved.
- `.op` data labels; after `.op`, hovering shows values on status bar; reverse cross-probing
  (waveform -> schematic highlight, Alt+click trace label).

## 4. Waveform viewer

| Feature | Notes | Source |
|---|---|---|
| Trace selection | Probe, Visible Traces (filter pattern), Add Trace (expression editor, filter); undo/redo of selections | help:datatraceselection |
| Waveform arithmetic | Expressions of traces with dimensional analysis (units on axis, e.g. Ohm); `V(a,b)`; real and complex function sets; `@` step selection; constants `E`, `pi`, `K`, `Q`; `time`, `omega`/`w`; radian vs degree setting for trig | help:waveformarithmetic, help:waveforms |
| User functions | `plot.defs` file (`.func`/`.param`) via Plot Settings > Edit Plot Defs File | help:user-definedfunctions |
| Average/RMS | Ctrl+click trace label integrates over visible range; RMS only for V or A units; for noise traces: integrated noise | help:waveformarithmetic, help:noise |
| FFT | View > FFT; arbitrary point count; interpolates to uniform steps; windows/options in dialog (details **UNCERTAIN**: window list not documented in help) | help:waveformarithmetic |
| Axes | Click outside plot area (ruler cursor) to edit axis range/quantity; parametric plots (change x quantity); log axes for any real data; complex: right axis phase / group delay / none; representation Bode / Nyquist / Cartesian; "Nyquist for Loop" (24.1.7); FRA plots phase margin (phase+180) | help:axiscontrol, CL |
| Panes | Multiple panes; add above/below, move up/down; drag trace label to move (Ctrl to copy) | help:plotpanes |
| Cursors | Up to 2 attached cursors per pane; readout window with difference; arrow keys move; up/down cycles steps; right-click for step info; mouse readout and zoom-box size on status bar (time diff also shown as frequency) | help:attachedcursors |
| Zoom | Drag box; zoom out/pan/autorange; Ctrl+mouse/wheel bitmap zoom for huge files; undo/redo | help:zooming |
| Steps | Select Steps (Shift+S); Annotate Steps legend; `.step`, `.dc`, `.temp` runs | ref:LTSPICE-MENU-REFERENCE |
| Annotations | Label cursor position, phase/gain margin annotations, text, arrow, line, box, ellipse | ref:LTSPICE-MENU-REFERENCE |
| Eye diagram | Plot Settings > Eye Diagram; `.options baudrate`, `delay` | help:options |
| Mark data points | Show raw data points | ref:LTSPICE-MENU-REFERENCE |
| Plot settings files | `.plt` (default name from raw file, stored in schematic dir since 24.0.12); per-analysis-type entries; FRA uses `.fra_*.plt` | help:saveplotconfigurations, CL |
| Export | File > Export ASCII data; copy image; write .wmf/.emf | help:exportingwaveformdata |
| Fast Access | File > Convert to Fast Access | help:fastaccessfileformat |
| .meas scripts | File > Execute .MEAS Script on the active waveform; plot `.step`ed `.meas` data from the log (right-click) | help:measure |
| Efficiency report | View > Efficiency Report after `.tran ... steady` (one V source input, one I source or `Rload` output) | help:efficiencyreport |
| Marching waveforms | Live plotting (Operation setting / `nomarch`) | help:operation |

## 5. Keyboard shortcuts (new defaults since 24.0.0; "Restore LTspice Classic Values" available; programmable, load/save to file; cheat sheet window)

| Context | Shortcut | Action |
|---|---|---|
| Place | W | Wire |
| Place | G / Alt+G | Ground / COM |
| Place | V, I, R, C, L, D | Voltage source, current source (26.0.2), resistor, capacitor, inductor, diode |
| Place | P | Component dialog |
| Place | N | Label net |
| Place | T | Text/comment |
| Place | . | SPICE directive |
| Place | B | Bus tap |
| Edit | Shift+click | Toggle directive/comment |
| Edit | Ctrl+X / Del / Backspace | Delete |
| Edit | Ctrl+C | Duplicate |
| Edit | M / S | Move / Stretch |
| Edit | Ctrl+R / Ctrl+E | Rotate / Mirror |
| View | Z / Shift+Z / Space | Zoom area / zoom out / zoom to fit |
| View | Ctrl+G | Toggle grid |
| Edit | Ctrl+Z / Ctrl+Shift+Z | Undo / Redo |
| File | Ctrl+Shift+S / Ctrl+W | Save As / Close (26.0.2) |
| Schematic | Ctrl+U / Ctrl+A / Ctrl+Shift+Alt+U | Unconnected marks / anchor marks / show hidden text |
| Sim | A | Configure analysis |
| Sim | Alt+R / Alt+S | Run-pause / Stop |
| Sim | Ctrl+L | View SPICE log |
| Sim | 0 | Reset transient waveform to T=0 |
| Waveform | click or C | Add cursor |
| Waveform | L | Label cursor position |
| Waveform | Shift+C or Esc | Clear cursors |
| Waveform | Alt+click label | Highlight net in schematic |
| Waveform | Ctrl+click label | Integrate (avg/RMS) |
| Waveform | A / P / B / U / D | Add trace / pane above / pane below / move pane up / down |
| Waveform | Shift+S | Select steps |
| Waveform | F5, Ctrl+Y, O, Ctrl+Space | Redraw, autorange Y, open plot settings, reload plot settings |
| Waveform | arrows (+Shift/Ctrl) | Move cursor by 1/10/100 points, cycle traces; pan without cursors |
| Waveform | Ctrl / Ctrl+Shift / Ctrl+Alt + mouse | Pan / horizontal pan / vertical pan |
| Help | F1 | Help |

Source: ref:LTSPICE-KEYBOARD-SHORTCUTS, ref:LTSPICE-MENU-REFERENCE, help:keyboardshortcuts, CL:26.0.2.

## 6. Settings panes (summary)

- **Compression**: window size, rel/abs V/I tolerances (disabled by default since 26.0.0).
- **Save Defaults**: device currents, subckt node voltages, subckt device currents, skip Ib/Ie/Is/Ig.
- **SPICE**: default tolerances (only trtol remembered; gmin/abstol/reltol/chgtol/vntol deliberately not
  remembered), solver Normal/Alternate, integration method, threads, matrix compiler, (legacy)
  "Accept 3K4 as 3.4K" (always on since 24.1.0).
- **Schematic**: drafting options (§2). **Netlist**: §2. **Search Paths**: §2.
- **Waveforms**: trace width, cursor width, radian measure in expressions, XOR cursor, raw/log
  directory.
- **Operation**: marching waveforms, expanded listing to log, save files on run, auto-delete .raw,
  background image (`%USERPROFILE%\LTspice.jpg`), toolbar style/size, RAM for Fast Access.
- **Hacks**: deprecated. **Internet**: update/analytics options.

## 7. Files

| Extension | Purpose |
|---|---|
| `.asc` | schematic |
| `.asy` | symbol |
| `.cir`, `.net`, `.sp` | netlists |
| `.raw` | waveform data (binary; ASCII with `-ascii`; Fast Access variant) |
| `.fra_<inst>.raw` | FRA complex results |
| `.log` | SPICE error log (.meas results, OP, warnings) |
| `.db` | SQLite .meas results (tables Parameters, Steps, Measurements, Results) |
| `.plt`, `.fra_*.plt` | plot settings |
| `.state` | savestate file |
| `plot.defs` | waveform viewer user functions (`%LOCALAPPDATA%\LTspice`) |
| `LTspice.ini` | settings (`-ini` override) |
| `standard.*`, `user.*` (`.dio .bjt .mos .jft .res .cap .ind .bead`) | component databases |
| `.lib`, `.sub`, `.inc` | model libraries |
| `.wav` | `.wave` output |

## 8. Environment variables

`PASTE_OMEGA` (paste Ω instead of "Ohm"), `CAPITAL_KILO` (upper-case multipliers for all > 1);
environment variables allowed in search paths (help:commandlineswitches, help:symbolandlibrarysearchpaths).
