# UX ideas from QSPICE (QUX schematic editor, symbol editor, waveform viewer)

Sources: the QSPICE help pages on schematic capture, symbol editing, shortcuts, hierarchy,
programmable attributes, the Ø-device, waveform viewing and expressions, test gear and
inter-process communication, read for **behaviour** and paraphrased. Also our own format probes
([qsch-format.md](qsch-format.md)). We could not run the QUX GUI (it needs Direct3D 12, see
[oracle.md](oracle.md)), so everything about interaction is as documented, not as observed.
Nothing below copies QSPICE text, artwork or code.

TurboSpice context: a React/Tauri app with an Office-style ribbon, persistent panels
(part browser, properties, problems, netlist, measurements), dense UI, and full LTspice action
parity. LTspice parity comes first. These ideas are **additions** that must not change
LTspice-profile behaviour.

Each idea has a verdict: **Adopt** (clearly good, cheap enough), **Consider** (good, costly or
needs design), or **Avoid**.

---

## A. Schematic editor

### 1. Remove wires that a part drops across ("shorted pins") — Adopt

**QSPICE:** every symbol has a "shorted pins allowed" flag, off by default. Drop a two-pin part
onto an existing wire, or draw a wire straight through a part, and the wire segment between the
part's pins is removed. The part is spliced into the line. The netlister applies the same rule:
in our probe, a wire through a resistor did not short it ([qsch-format.md §4.2](qsch-format.md#42-symbol-name-and-its-keyword-children)).

**Why good:** the most common edit is "put a resistor in this wire". LTspice makes you delete
a segment and rewire.

**TurboSpice:** when a placed or moved part lands with two or more pins on one wire, split the
wire at the pins and delete the inside piece, as one undoable operation with a toast ("wire
split at R3"). Add a per-symbol opt-out for parts whose pins may legitimately share a net
(jumpers, test points). The LTspice profile keeps LTspice behaviour, unless the user turns it
on in Settings → Drafting.

### 2. One-key comment / exclude toggles ("stuff" status) — Adopt

**QSPICE:** one key toggles a text between directive and comment, and the same key toggles a
component between fitted and not fitted. A separate command fits a part as a jumper. Not-fitted
parts stay on the sheet but are left out of the netlist (component flag ≠ 0 in the file).

**Why good:** what-if edits (remove the snubber, try without C5) without deleting anything
and with no `.step` tricks. LTspice can only comment out text.

**TurboSpice:** add an `excluded` (and later `jumpered`) state to the instance model. Draw
excluded parts greyed and dashed, and list them in the Problems panel as info items. Put
Include/Exclude on the ribbon (Home → Edit group) and in the context menu. The `;` key does it
in the TurboSpice profile only (`;` has no meaning in LTspice's schematic). Netlisting skips
excluded parts. A jumpered part merges its pins' nets.

### 3. Programmable attributes: typed, bounded, choice-list, inherited — Adopt (1–4), Consider (5)

**QSPICE:** a symbol attribute can declare how it is edited on the schematic:
1. a *named value*: the name is locked and only the value is editable;
2. an *integer* with a min/max range;
3. a *float* with a min/max range (engineering suffixes accepted);
4. a *multiple choice* list with a default, shown as a drop-down in the properties pane;
5. a *lookup*: when chosen options change, the symbol inherits pins, graphics and attributes
   from a repository symbol picked by those options (one symbol covers a family of variants);
6. anything else is free text.

The text appears on the sheet and in the netlist as `name=value`. The schema lives only in the
symbol.

**Why good:** it turns the properties pane into a real form, with validation at entry time
instead of at simulation time. Choice lists make vendor families (package, grade, voltage)
usable without a dialog per symbol.

**TurboSpice:** extend our symbol model (a sidecar section in `.asy` that LTspice ignores, or
our own attribute prefix) with `{type: int|float|enum|text, min, max, choices, unit, help}`.
The properties pane renders a spin box with unit, a drop-down, or a validated text field, and
shows out-of-range values in red inline (no dialog). Lookup inheritance is powerful but is
effectively a template language. Do it later as "variant sets" built on our symbol library, not
as string syntax inside attributes.

### 4. Edit text in place, with justification handles — Consider

**QSPICE:** double-clicking a text edits it on the canvas. Small handles around the editor set
the justification, and the mouse wheel changes the font size. No modal dialog. Directives get
completion hints as you type.

**Why good:** fast, and you see the result. **Why careful:** LTspice users expect the
Ctrl+right-click and attribute dialogs, and parity requires them.

**TurboSpice:** keep the dialogs and add in-place editing as the default for plain text and
directives in the TurboSpice profile. The justification handles are a nice touch (nine dots
around the edit box). Directive completion should come from `tspice-netlist`'s grammar plus the
reference docs (`list_reference_docs`) so hints match what the engine accepts. Our
`DirectiveEditor` is the place for this.

### 5. Directives are just sheet text; prose must be marked as comment — Avoid

**QSPICE:** every top-level text that isn't flagged as a comment is copied into the netlist.
In our probe a plain sentence went in and broke the run.

**Why bad:** easy to break a simulation with a note. **TurboSpice:** keep LTspice's explicit
directive/comment kinds, colour them differently (we do), and lint any directive that doesn't
start with `.` or `+` as a likely mistake.

### 6. Embedded symbols (schematic is self-contained) — Consider, as a hybrid

**QSPICE:** each placed component carries a full copy of its symbol. A schematic opens and
netlists anywhere, with no library. Editing the library symbol never changes existing designs.

**Why good:** sharing designs, archiving, reproducible results, no "symbol not found". **Why
bad:** library fixes don't propagate, files are larger, and copies drift apart silently.

**TurboSpice:** stay `.asc`-compatible (symbols referenced by name), but:
- **Pack for sharing**: put every non-built-in `.asy`, `.lib` and child `.asc` into a zip or a
  folder next to the design (Backstage → Export → Package);
- a **symbol snapshot cache** in our own sidecar (hash + content), so a missing library falls
  back to the snapshot with a Problems warning instead of an empty box;
- a "symbol differs from library" indicator with **Update from library** / **Keep local**
  actions, which QSPICE does not offer.

### 7. Pins tied to a net by name, overridable per instance — Adopt

**QSPICE:** a symbol pin can be bound to a named net (supply pins, for example). The pin needs
no wire, and on the sheet it can stay hidden. Overriding the binding on an instance makes the
pin appear so it can be wired. Our probe confirmed that a pin bound to `vcc` lands on net
`vcc`.

**Why good:** clean logic and IC symbols without power-pin clutter, and the hidden connection
can still be escaped, unlike LTspice's fixed hidden pins. **TurboSpice:** model it as a
`defaultNet` on the symbol pin and an `overrideNet` / `exposed` flag on the instance. Show
implicit connections in the properties pane and in net highlighting ("vcc: 12 pins, 4
implicit").

### 8. Hierarchy, top-down and bottom-up — Adopt

**QSPICE:** *top-down*: draw a block, add ports from the context menu, then "Enter
schematic", which offers to create the child sheet with those ports already labelled.
*Bottom-up*: mark labels in a sheet as ports, then "Open parent", which offers to generate a
parent that uses the sheet as a block. Ports are matched by **name**, not pin order. When a
port net also has a local label, the port name wins and the netlist says so in a comment.

**TurboSpice:** the same two flows in the Hierarchy ribbon group: **Create Block from
Selection**, **Create Child Sheet**, **Generate Symbol from Sheet Ports** (our
`symbol/hierarchy.ts` already has the pieces). Show the "label X merged into port Y" note in
the Problems panel, not only in the netlist.

### 9. A user-code block whose ports drive code generation (Ø-device) — Consider (with our own mixed-signal design)

**QSPICE:** draw a block and set its type to "DLL". Add ports, and give each one a direction
(in/out/common) and a C data type (bool, 8/16/32/64-bit signed or unsigned, float, double,
string, bytes) from the context menu. The schematic stores these as a code on each pin. Typed
parameters (`int n=3 float tol=1n`) are texts on the block. A context command **generates a
C++ template** whose signature binds those ports and parameters (also printable with
`QUX -DLLvariables`). Another command compiles it with a bundled compiler. A Verilog path runs
Verilator first. So the ports define the code. The block isn't generated from the code.

**Why good:** zero boilerplate, and the types are visible on the schematic. **Why bad:**
regenerating can clobber user code. A port edit after the code is written needs manual sync.
Native DLLs are a security and portability problem (Windows-only, and the help itself has a
section on DLL sideloading).

**TurboSpice:** our design is in `docs/ideas/MIXED-SIGNAL.md`. UX to take:
- typed ports: direction + type in the properties pane, drawn as a small glyph or colour on the
  pin (bool ▸, int #, real ~);
- a **two-way sync**: an inline code panel (Monaco) next to the schematic, where port and
  parameter declarations live in a guarded header region that we regenerate. Editing ports on
  the block updates the header; editing the header offers to update the block's pins;
- build errors go to the Problems panel with jump-to-line. Sandbox the code (WASM, not native
  DLLs).

### 10. Shortcut ideas — Adopt selectively (TurboSpice profile only)

- **Repeat a part key to cycle variants**: pressing R again cycles through resistor symbol
  variants, and G cycles through ground styles and then the G-source. Cheap and discoverable;
  show the variant name in the mode hint.
- **Paste with or without renaming nets**: plain paste increments net-label names (out1 →
  out2), and Shift+Ctrl+V keeps them. Useful for repeated channels.
- **Space = zoom to fit** in both editors. In the viewer, Space reloads the saved plot setup
  and F zooms to fit.
- **45° rotation** (Alt+Ctrl+R). Rarely needed. Skip unless users ask, because it breaks
  orthogonal-grid assumptions everywhere.
- **Toggle panes on F-keys** (browser, properties, console) and **F9 = view netlist**. We
  already have the panes; give them F-key toggles in the TurboSpice profile.
- **One key to suspend cross-probing** (P), so clicking around after a run doesn't keep adding
  traces. Worth having as a ribbon toggle ("Probe on click").
- `.` as a synonym for the text tool. Trivial.

### 11. Native drafting primitives (zigzag, coil, triangle, 3-point arc, images) — Adopt for symbols

**QSPICE:** the symbol editor has resistor zigzags and inductor coils as single shapes
between two points, plus filled triangles and arcs. Schematics and symbols can hold images.

**Why good:** publication-quality symbols without hand-drawn polylines, and they scale cleanly.
**TurboSpice:** add zigzag/coil/triangle as symbol-editor tools that export to `.asy` lines and
arcs (LTspice compatible on save) but keep the parametric form in our sidecar for re-editing.
Images: place them on the canvas only, stored as sidecar data, never in the `.asc`.

### 12. Selection guides computed from models — Consider

**QSPICE:** the part browser shows derived figures, e.g. a MOSFET's on-resistance evaluated
from its SPICE model at the gate voltage you enter.

**TurboSpice:** the part browser runs a tiny bias-point sim per candidate model (cached) and
shows sortable columns: Rds(on)@Vgs, Vth, Qg; for diodes Vf@If. That is a real differentiator
over LTspice's static component database.

### 13. Automated model import — Adopt (we have most of it)

**QSPICE:** importing a third-party model creates the symbol automatically.
**TurboSpice:** `symbol/fromSubckt.ts` already exists. Make it a drop target: drop a
`.lib`/`.sub`/`.txt` onto the canvas → choose the subckt → place it with an auto-generated
symbol.

### 14. Drafting guidance — Adopt, as lint not as a document

**QSPICE:** the help links to an external PDF of the author's drafting habits rather than
building them in.

**TurboSpice:** turn good habits into on-canvas checks we already partly have
(`declutter.ts`, diagnostics overlay): labels on every probed net, no 4-way junctions, no wire
through a symbol body, text not overlapping parts, consistent ground symbol, directives
grouped. Show each as a quick-fix in the Problems panel, off by default for LTspice profiles.

---

## B. Waveform viewer

### 15. Cursor UX — Adopt

**QSPICE:** double-click a trace label to attach a cursor. Double-click the cursor readout to
**type** a position and jump there. Arrow keys move the cursor along the data, and **up/down
moves it to the next/previous `.step` run**. The cursor offers functions such as peak,
average, max, min, peak-to-peak, RMS and integral.

**TurboSpice:** our `CursorReadout` is the compact table the user prefers. Make its X cells
editable, map ↑/↓ to step runs (LTspice has no equivalent), and add a per-cursor-pair function
row (avg/RMS/p-p/∫ between cursors) as extra columns, not a separate dialog.

### 16. Overlay datasets — Adopt

**QSPICE:** one key toggles overlay data, and a manager chooses which other datasets
(previous runs, measured files) to overlay on the current plot.

**TurboSpice:** we have `compare.ts`. Expose it as **Overlay** on the Waveform ribbon: a
dataset list with checkboxes, each with its own line style (dashed = previous run), and
"pin current run as reference" with one click.

### 17. Pause/resume a running transient, marching waveforms — Adopt

**QSPICE:** the viewer plots while the sim runs and can pause and resume the transient
analysis.

**TurboSpice:** we stream data already. Add **Pause** next to Cancel in the status bar and on
the Simulate ribbon. The engine needs a cooperative pause point per accepted timestep (cheap).

### 18. Plot setup as a file plus `.plot` suggestions — Adopt

**QSPICE:** the viewer saves its pane/trace setup to a configuration file (Ctrl+S) and reloads
it (Space). If none exists, `.plot` directives in the netlist say what to show: one pane per
directive, an optional analysis filter, log/lin/dB, and an `.abscissa` directive for X-Y
plots.

**TurboSpice:** we read and write `.plt`. Add `.plot`-style **plot hints** as a TurboSpice
directive, used only when no `.plt` exists, so a fresh run of a shared design opens with
sensible panes. Also handy for agents (MCP), which can then state their intended plots in the
netlist.

### 19. Rich waveform expressions — Adopt the gaps

**QSPICE:** the viewer compiles trace expressions with a large function set. Beyond the usual
math: Bessel functions J0/J1/Jn/Y0/Y1/Yn, gamma and log-gamma, erf/erfc, first and second
derivatives `D()`/`DD()`, group delay `TG()`, magnitude-based min/max, `limit`, table
interpolation, boolean XOR as `^^`, and constants for k and q.

**TurboSpice:** `tspice-expr` is shared by everything, so each function added helps params,
B-sources, `.meas` and plots at once. Gaps worth closing: group delay, second derivative,
Bessel/gamma, `minmag`/`maxmag`. Keep LTspice's meaning where the two disagree (e.g. what `^`
means) and offer the alternative only in the TurboSpice dialect.

### 20. Right-click an axis to configure it, drag labels — Already have / keep

QSPICE: right-click an axis area for its settings, drag a trace label to move it, and
shift-drag to multi-select labels for delete/copy. Ours matches LTspice here. Shift-select of
labels is worth adding.

### 21. Export by expression from the CLI — Adopt

**QSPICE:** `QUX -Export file.qraw expr1,expr2 [N|all] [CSV|ASCII|…]` evaluates expressions on
a dataset and writes CSV or a reduced dataset, resampled to N points or raw.

**TurboSpice:** `tspice export --expr 'V(out)/V(in)' --points 1000 --format csv` on top of
`tspice-expr` + `tspice-wave`, mirrored as an MCP tool (`read_waveforms` already does part of
this). It keeps scripts away from our raw internals.

---

## C. Instruments and measured data

### 22. Test gear: measured data in, stimulus out — Consider (later)

**QSPICE:** talks to oscilloscopes, VNAs and LCR meters over SCPI/VISA (plus one popular VNA
natively). Uses: overlay measured traces on simulated ones, make a component model from a
measurement, and use a captured oscillogram as a stimulus. A netlist that starts with a
`#!SCPI` line is an instrument script (open, write, read, query, sleep, run a command)
instead of a circuit.

**Why good:** it closes the loop between bench and sim, which is rare in free simulators.
**Why careful:** it needs native VISA drivers and a per-instrument support burden.

**TurboSpice:** first step with no drivers: **import measured data** (scope CSV, Touchstone
`.s2p`) as an overlay dataset (idea 16), and **use as stimulus**: CSV → PWL source with
optional decimation. A later step is a Rust SCPI-over-TCP (LXI) client, which needs no VISA
for networked scopes. Use a separate document type for scripts, not a magic first line in a
netlist.

---

## D. Things to avoid

| QSPICE behaviour | why avoid | TurboSpice stance |
|---|---|---|
| GUI requires Direct3D 12 and a physical Windows install | locks out VMs, Wine, Macs and remote desktops | our WebView/Canvas renderer needs a software fallback, and must stay that way |
| separate schematic/viewer/simulator processes glued by window messages and a polled data file | fragile, platform-bound | single session layer (`tspice-session`), streamed results |
| junction dots stored in the file but ignored for connectivity; crossing wires never join even under a dot | what you see isn't what you simulate | dots are always derived from connectivity, never stored as truth |
| wires store a cached net name that the netlister ignores | stale data in files | don't store derived data in design files |
| mixed encodings (cp1252 bytes plus UTF-8 strings marked by a BOM) and device letters outside ASCII (`Ø ¥ € £`) | hard to type, grep and diff | UTF-8 files, ASCII keywords |
| any unflagged sheet text becomes netlist text | silent breakage | explicit directive vs comment (idea 5) |
| case-sensitive command-line switches | user error | case-insensitive long options |
| user code as native DLLs from a bundled compiler | Windows-only, security | sandboxed WASM (idea 9) |
| drafting advice in an external PDF | not discoverable | built-in lint with quick-fixes (idea 14) |

---

## Top five to do first

1. **Wire splitting on part drop** (idea 1): the biggest everyday time saver.
2. **Exclude/include parts** (idea 2): what-if editing without deleting.
3. **Typed, bounded, drop-down attributes in the properties pane** (idea 3): fits the dense,
   form-based UI the user wants.
4. **Cursor ↑/↓ across `.step` runs, typed cursor positions, functions between cursors** (idea 15).
5. **Overlay datasets and pin-as-reference** (idea 16), which then carries measured-data import
   (idea 22).
