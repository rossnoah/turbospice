# LTspice schematic format (`.asc`)

Status: complete for every record that appears in the corpus. The reference parser
(`re/scripts/ltformats/asc.py`) parses **8327/8327** schematics and re-serialises all of them
**byte-identically** (non-blank lines). That covers the 4365 files in `re/extract/examples`, 1 file in `lib`, and 3961 files in
`~/Documents/LTspice`, an older example set plus 4 user drafts. It also parses the 4263 `.asc` files in the macOS package.

Evidence tags:
- **[corpus]**: counted over the corpus.
- **[oracle]**: confirmed by running LTspice 26.1.1 (`re/scripts/ltspice-run`, usually with `-netlist`) on a schematic written for the purpose.
- **[doc]**: help HTML.
- **[kicad]**: KiCad's importer (`eeschema/sch_io/ltspice`).
- **[inferred]**: deduced from data. It has not been checked against LTspice.

## 1. File-level properties

| Property | Value |
|---|---|
| Encoding | **8-bit ANSI (Windows-1252)** for 8298 files. **UTF-16LE without BOM** for 29 files, including the user draft `Draft3.asc` written by LTspice (Mac 2024). [corpus] LTspice appears to write ANSI if every character is representable, otherwise UTF-16LE; the ChangeLog describes the same policy for netlists and logs. [corpus][doc][inferred] |
| Non-ASCII characters seen | `µ` (0xB5) 11472 times, for example in `100µ` (µ is accepted as the micro multiplier). Also `±` `°` `×` `½` `©` `ü`. [corpus] |
| BOM | Never present in the corpus. Readers should still accept FF FE / EF BB BF. |
| Line endings | CRLF in 5792 files, LF in 2535. Every UTF-16 file uses LF, including the LTspice-written `Draft3.asc`, so new files are probably LF on all platforms. [corpus][inferred] Readers must accept CRLF, LF and CR. |
| Final newline | Always present in the `.asc` corpus. |
| Blank lines | None in the `.asc` corpus. |
| Leading or trailing whitespace | None in the `.asc` corpus. |
| Tokenisation | Split on single spaces. The free-text tail of `SYMATTR` and `TEXT` runs to end of line and is taken verbatim. |
| Case | Keywords are written in a fixed case (`WIRE`, `Version`). Enumerated values such as justifications occur in several cases (`Left`/`LEFT`) and should be matched case-insensitively (§6). |

Detection algorithm used by `textio.decode`, which matches KiCad and LTspice behaviour:
1. If the file starts with `FF FE`, it is UTF-16LE.
2. Else if byte 1 is `00`, it is UTF-16LE.
3. Else if the file decodes as ASCII, it is ASCII.
4. Else if it decodes as UTF-8, it is UTF-8. This never happens for `.asc`.
5. Otherwise it is cp1252.

## 2. Record inventory (corpus counts)

| Record | Occurrences | Files | Notes |
|---|---:|---:|---|
| `Version` | 8327 | 8327 | always line 1 |
| `SHEET` | 8327 | 8327 | always line 2 |
| `WIRE` | 347295 | 8327 | |
| `FLAG` | 96335 | 8326 | |
| `IOPIN` | 18 | 6 | always directly after a `FLAG` at the same point |
| `DATAFLAG` | 17 | 7 | |
| `SYMBOL` | 103389 | 8327 | |
| `WINDOW` | 105036 | 7727 | only directly after `SYMBOL` (before any `SYMATTR`) |
| `SYMATTR` | 213064 | 8327 | only after `SYMBOL` |
| `TEXT` | 13155 | 8324 | |
| `LINE` | 170 | 51 | annotation graphics |
| `RECTANGLE` | 459 | 178 | |
| `CIRCLE` | 26 | 26 | |
| `ARC` | 5 | 3 | |
| `BUSTAP` | **0** | 0 | accepted by the netlister [oracle] |

No other record keywords occur in the corpus.

Writer order (observed in every file) [corpus]:
`Version`, `SHEET`, all `WIRE`, all `FLAG` (each followed by its `IOPIN`), `DATAFLAG`, `BUSTAP`,
`SYMBOL` blocks (`SYMBOL` + `WINDOW*` + `SYMATTR*`), `TEXT`, then the graphics (`LINE`, `RECTANGLE`, `CIRCLE`, `ARC`).
Readers must not depend on this order except for the `SYMBOL`→`WINDOW`/`SYMATTR` grouping.

## 3. Record grammar

All coordinates are signed decimal integers. `<just>` and `<size>` are defined in §6.

### Version
`Version <v>`. Observed values: `4` (7790 files) and `4.1` (537). [corpus] LTspice also accepts `Version 3`, but interprets
coordinates differently: `ts_rc_lowpass.asc` relabelled `Version 3` netlists without error, yet most pins come out unconnected
(`NC_##`). [oracle]
`4.1` appears only in recently edited ADI examples. A file that changed from 4 to 4.1 between the macOS package and the 26.1.1 package
shows only content edits, so the semantic difference is **unknown**. Treat 4.1 like 4. Determine it by saving from LTspice 26.

### SHEET
`SHEET <n> <width> <height>`. `n` is always `1`. Width and height are the drawing extent in schematic units.
`880 680` is the usual value for a fresh schematic (seen in LTspice-written drafts). [corpus]
Values are advisory. 10 files contain garbage such as `5945688 13421568`. Ignore them for rendering and recompute the extent.

### WIRE
`WIRE <x1> <y1> <x2> <y2>`. One straight segment.
Wires connect where an endpoint lands on another wire's endpoint, on a pin, or on a flag. They also connect where an endpoint lies on the interior of another wire
(T-junction), because LTspice splits wires at junctions when editing. In the corpus, 99.998% of endpoints sit on the 16-unit grid. [corpus]
The exact rules, including pins and flags on a wire's interior and wires drawn across a component, are in §13. [oracle]

### FLAG
`FLAG <x> <y> <name>`. A net label, or ground when `name` is `0`.
- `0` (68732 occurrences) is the global ground.
- `COM` (213) has a dedicated graphic but is an ordinary net name. [doc labelanodename]
- Names starting with `$G_` are global nodes across the hierarchy. [doc]
- Bus labels use `name[a:b]` syntax. It is not present in the corpus. A label `D[1:0]` on the net of a bussed instance
  `R2[1:0]` netlists as `R2[1] D[1] 0 1k` / `R2[0] D[0] 0 1k`: each element of the instance array gets the matching bus member. [oracle]

### IOPIN
`IOPIN <x> <y> <In|Out|BiDir>`. Marks the immediately preceding `FLAG` at the same point as a port.
The port type only affects the drawing; the netlister ignores it. [doc] It is used on sub-sheets of a hierarchy.
Corpus counts: Out 8, In 6, BiDir 4.

### DATAFLAG
`DATAFLAG <x> <y> "<expr>"`. A probe label that displays an expression's value, such as the operating point, on the schematic.
The expression is double-quoted and may contain spaces. Corpus: 17 occurrences, all with an empty expression `""`.
KiCad's tokeniser breaks if the expression contains spaces. [kicad]

### BUSTAP
`BUSTAP <x1> <y1> <x2> <y2>`. A bus tap segment. It does not occur in the corpus; a schematic containing one netlists without
error, and the tap adds no element line. [oracle]

### SYMBOL
`SYMBOL <name> <x> <y> <orient>`
- `name` is the symbol name (§8). It may contain sub-directory separators. In the corpus the separator is **double backslash**
  (`OpAmps\\LT1001`, 5340 occurrences), single `\` (4), or `/` (2, the Mac LTspice draft). Normalise any run of `\` or `/` to one separator.
  Names never include `.asy`. Names cannot contain spaces. [doc rulesofhierarchy]
- `x y` is the symbol origin, which is the `(0,0)` of the `.asy` coordinate system.
- `orient` is one of `R0 R90 R180 R270 M0 M90 M180 M270`. Counts: R0 66914, R90 17580, R270 8527, M180 3844, M270 1909, M90 1897,
  M0 1764, R180 954. For the transforms, see §5.

### WINDOW (instance override)
`WINDOW <attrId> <x> <y> <just> <size>`. Overrides where and how attribute `attrId` is displayed for this instance.
The values replace the symbol's own `WINDOW` for that id, or add one. [kicad][inferred]
Coordinates are in the **symbol's local (unrotated) frame**. They are transformed with the instance orientation, and the `V*` justifications rotate with the symbol. [inferred]
For example, `res` placed R90 always carries `WINDOW 0 0 56 VBottom 2` and `WINDOW 3 32 56 VTop 2`.

Attribute-id → name table, from where each window is drawn in the corpus and KiCad's importer [corpus][kicad][inferred]:

| id | attribute | corpus count (asc WINDOW) |
|---:|---|---:|
| 0 | InstName | 39164 |
| 1 | Type | (asy only: 2) |
| 3 | Value | 42042 |
| 38 | SpiceModel | 60 |
| 39 | SpiceLine | 11352 |
| 40 | SpiceLine2 | 300 |
| 123 | Value2 | 12118 |

No other ids occur in the corpus.

`WINDOW 39 0 0 Left 0` and `WINDOW 123 0 0 Left 0` are very common (about 5600 occurrences). They appear to mean "hide this window". See font size 0 in §6.

### SYMATTR (instance attribute)
`SYMATTR <key> <value…>`. The value is the rest of the line after one space and may contain spaces. An empty value is written as
`""`. [corpus] The corpus has 31 occurrences.
Instance attributes override the symbol's defaults. Keys seen in `.asc` files [corpus]:

| key | count | meaning |
|---|---:|---|
| InstName | 103389 | instance name (reference designator). No spaces. A `[a:b]` suffix makes a bussed instance (`U1[3:0]`, §13.3). [corpus][oracle] |
| Value | 93898 | first netlist value (model name, or value such as `10K`, `100µ`) |
| SpiceLine | 7701 | extra netlist text (e.g. `Rser=0.1 Cpar=1p`, `mfg="TDK" pn=...`) |
| Type | 3073 | component sub-type from the "Select Component" databases (e.g. `cap`, `ind`). [inferred] |
| Description | 2408 | free text |
| Value2 | 2312 | second netlist value |
| SpiceLine2 | 204 | more netlist text |
| SpiceModel | 27 | model name |
| Prefix | 22 | per-instance override of the SPICE letter (e.g. turning an `M` into `X`). [doc addingattributes] |
| User1 | 22 | user attribute |
| Def_Sub | 8 | default substrate node (e.g. for `npn4`) |


### TEXT
`TEXT <x> <y> <just> <size> <prefix><text>`
- `prefix` is `!` for a **SPICE directive**, copied into the netlist (9802 occurrences). It is `;` for a **comment** (3353). No other prefix occurs. [corpus]
- Multi-line text is stored on one line, with the two-character sequence `\n` (backslash-n) as the line separator.
  1451 texts are multi-line. A directive such as `!.model A ...\n.model B ...` becomes several netlist lines. [corpus]
- The most common directive keywords (first word) are:
  - `.tran` 7897, `.param(s)` 439, `.model` 376, `.ac` 313, `.meas(ure)` 75, `.dc` 55, `.step` 42, `.options` 22, `.ic` 18, `.noise` 16, `.fra` 13
  - `.include` 10, `.net` 10, `.softstart` 10, `.four(ier)` 10, `.op` 9, `.lib` 4, `.subckt` 4, `.save` 2, `.wave` 2, `.temp` 2
  - 458 directives are bare element lines such as `K1 L1 L2 1`

### LINE / RECTANGLE / CIRCLE / ARC (annotation graphics)

| Record | Syntax |
|---|---|
| `LINE` | `LINE <width> <x1> <y1> <x2> <y2> [<style>]` |
| `RECTANGLE` | `RECTANGLE <width> <x1> <y1> <x2> <y2> [<style>]`: two opposite corners |
| `CIRCLE` | `CIRCLE <width> <x1> <y1> <x2> <y2> [<style>]`: the bounding box of an ellipse |
| `ARC` | `ARC <width> <x1> <y1> <x2> <y2> <sx> <sy> <ex> <ey> [<style>]`: an ellipse bounding box plus start and end points. The arc runs **counter-clockwise** from start to end. [kicad] |

- `width` is always `Normal` in the corpus. KiCad also accepts `Wide`. The writer only emits `Normal`.
- `style` is an integer: 0 Solid (the default when omitted), 1 Dash, 2 Dot, 3 DashDot, 4 DashDotDot. [kicad]
- Observed in `.asc`: RECTANGLE styles 2/4/1/3; records occur with and without the style field. [corpus]
- These records have no electrical meaning. By default they snap to the 16-unit grid. [doc]

## 4. Coordinate system and grid

- Integer units. **x increases to the right, y increases downward** (screen coordinates).
- The electrical grid is **16 units**. 694578 of 694590 wire endpoints, 103386/103389 symbol origins, 96329/96335 flags, and 56743/56745 symbol pins
  are multiples of 16. [corpus]
- KiCad maps 16 LTspice units to 50 mil, so 1 unit is 3.125 mil. [kicad] There is no physical unit in the file.
- Symbol bodies (`.asy` graphics) are free-form and not grid-aligned.

## 5. Orientation transforms (verified on the corpus)

The transform below applies to every symbol-local point `(x, y)` (pins, graphics, windows).
The schematic position is then `(X + x', Y + y')`, where `(X, Y)` is the instance origin.
`Mn` is `Rn` followed by a mirror of x. **R90 is a clockwise rotation on screen.**

| orient | x' | y' |
|---|---|---|
| R0 | x | y |
| R90 | −y | x |
| R180 | −x | −y |
| R270 | y | −x |
| M0 | −x | y |
| M90 | y | x |
| M180 | x | −y |
| M270 | −y | −x |

Verification: for every instance in `re/extract/examples`, the resolved `.asy` pins were transformed with each of the 8 candidate matrices.
The matrices above maximise how many pins land exactly on wire endpoints or flags, for every orientation, by a factor of 2–4 over the runner-up.
For example, R90 gives 18597 hits against 5673 for the next candidate. [corpus] The netlist goldens confirm it
(`ts_orientations`). [oracle]

## 6. Text attributes

**Justification** (`TEXT`, `WINDOW`):

| value | `.asc` WINDOW | `.asc` TEXT | `.asy` WINDOW/TEXT |
|---|---:|---:|---|
| Left | 38464 | 11643 | yes |
| Right | 3602 | 46 | yes |
| Center | 296 | 146 | yes |
| Top | 229 | 221 | yes |
| Bottom | 163 | 1099 | yes |
| VLeft | 992 | – | yes |
| VRight | 889 | – | yes |
| VCenter | 68 | – | yes |
| VTop | 30831 | – | yes |
| VBottom | 29386 | – | – |
| Invisible | 116 | – | – |

`V*` means the text is rotated 90° (vertical). `Invisible` hides the window.
Case variants occur (`Left`/`LEFT` in `.asy` pins), so match case-insensitively. How LTspice renders `Top` and `VCenter` is unverified.

**Font size** is an integer index 0–7. Index 2 is the default (96% of all text). Corpus counts:

| Record | Sizes seen |
|---|---|
| TEXT | 2: 12787, 1: 171, 3: 92, 4: 91, 5: 9, 0: 3, 7: 2 |
| WINDOW | 2: 96228, 0: 8791, 1: 13, 4: 4 |

Size **0 in an instance `WINDOW`** is used overwhelmingly as `WINDOW <id> 0 0 Left 0`, which looks like a "hidden" marker. KiCad treats it as hidden. [kicad]
Treat size 0 in `WINDOW` as invisible. The rendered size of each index is unverified: needs an LTspice render test.
KiCad maps sizes 1..7 to 36/42/50/60/72/88/108 mil text heights.

## 7. Netlisting semantics stored in the schematic

- The symbol's `Prefix` attribute (or an instance override) gives the SPICE letter. See asy.md.
- Netlist line: `<name> <nodes in SpiceOrder> <SpiceModel> <Value> <Value2> <SpiceLine> <SpiceLine2>` (§13.3). [oracle]
  Instance names get the prefix prepended unless they already start with it. Subcircuit and hierarchical instances become `X§<InstName>`. See netlist-and-log.md.
- Directive `TEXT` (`!`) lines are emitted verbatim, with `\n` expanded to separate lines.
- A `ModelFile` attribute on the symbol adds `.lib <file>` to the netlist, with the comment
  `* Library below included based on ModelFile attribute of instance ...` (§13.4). [oracle]

## 8. Symbol resolution (search path)

From the help page "Symbol and Library Search Paths" [doc]:
1. The folder of the active schematic **and its subfolders**. Subfolders can be disabled with "Don't place symbols from schematic subdirectories".
2. Folders listed under Settings › Search Paths. Environment variables are allowed.
3. The user folder, `Documents\LTspice` by default.
4. The installed library `%LOCALAPPDATA%\LTspice\lib\sym`. On macOS 26 it is under the CrossOver bottle:
   `.../drive_c/users/crossover/AppData/Local/LTspice/lib/sym` [kicad].

Name matching rules derived from the corpus (`validate_corpus.SymbolIndex`):
- Matching is case-insensitive (`DIGITAL\\AND` resolves to `Digital/and.asy`).
- The path prefix is a hint. A bare name such as `LTC7050` resolves to `PowerProducts/LTC7050.asy`. LTspice indexes every `.asy` under the library by bare name.
- If the directory part is stale (e.g. `SpecialFunctions\\EPC2204` when the file now lives elsewhere), resolution falls back to the bare name.

Resolution results over all 103389 instances [corpus]:

| result | count |
|---|---:|
| exact `lib/sym/<path>` | 99053 |
| by bare name | 4145 |
| by bare name with a mismatched directory | 32 |
| local (next to the schematic) | 132 |
| **unresolved** | 27 |

All 27 unresolved instances are in the *old* `~/Documents/LTspice/examples` set and refer to removed or renamed parts, plus `externals\\xv` in one example.

Simulation-time model search (for `.lib`/`.include`/`ModelFile`) uses the same roots plus `lib/sub` and `lib/cmp`. [doc]
Every Simulation Library Search Path also acts as a root for relative paths. [doc]

## 9. Hierarchy

[doc rulesofhierarchy / navigatingthehierarchy / addingattributes / automaticsymbolgeneration]
- A sub-sheet `preamp.asc` is instantiated by placing a symbol `preamp.asy`. The symbol and the schematic must have the **same base name**,
  and the name must be a valid file name with no spaces.
- The block symbol should have `SymbolType BLOCK` and **no attributes**, in particular no `Prefix`.
  A `BLOCK` symbol *with* `Prefix X` and `SpiceModel`/`Value` is only a box-shaped library subcircuit.
  701 instances in the corpus are of this kind (lib has 859 such symbols).
- Connectivity: each symbol pin's `PinName` must equal a net name (a `FLAG`) in the sub-sheet. `IOPIN` marks those flags as ports for drawing.
- LTspice looks for the sub-sheet `.asc` and the block `.asy` in the top-level schematic's directory.
- Netlisting: each block becomes `.subckt <name> <pins…>` built from the sub-sheet, and the instance becomes `X§<InstName> … <name>`.
  Parameters can be passed per instance (§13.5). [oracle]
- `Hierarchy > Open this Sheet's Symbol` auto-generates a block symbol (`SymbolType BLOCK`, a rectangle, one pin per port). [doc]
- Corpus coverage is weak. The only attribute-less BLOCK instances are `ndarlington`/`pdarlington` in `Educational/PAsystem/PowerAmp.asc`.
  They have no sub-sheet `.asc`, because the subcircuits come from `.lib TIP121.LIB`. **No example contains a real multi-sheet hierarchy.**
  A sample is needed (see below).

## 10. Comparison with KiCad's importer

KiCad handles the same record set. Gaps and bugs compared with this spec:
- `DATAFLAG` expressions containing spaces are mis-tokenised.
- `TEXT` handling replaces `"! "` with newlines, which is wrong. The real separator is the literal `\n`.
- Symbol names: KiCad only replaces single `\` with `/`, so `\\` becomes `//`.
- Encoding: KiCad decodes UTF-16 only if bytes 1 and 3 are NUL, then UTF-8, then CP1252. This is equivalent in practice.
- `Version 4.1` is parsed into major/minor but has no semantics.

## 11. Reference parser

```python
import sys; sys.path.insert(0, 're/scripts')
from ltformats.asc import read_asc
sch = read_asc('foo.asc')          # strict=True raises ParseError on malformed lines
sch.version, sch.sheet, sch.wires, sch.flags, sch.symbols, sch.texts, sch.shapes, sch.directives
sym = sch.symbols[0]; sym.name, sym.orient, sym.windows, sym.attr('Value')
text = sch.dump()                  # canonical re-serialisation (LF); byte-identical lines for the whole corpus
```
Validation: `cd re/scripts && python3 -m ltformats.validate_corpus [--include-mac]`.

## 12. Open questions (need LTspice 26 to answer)

1. The meaning of `Version 4.1` compared with `4`, and which one LTspice 26.1.1 writes on save.
2. Whether a `WINDOW` with font size 0 means hidden. How `Invisible`, `Top` and `VCenter` are rendered.
3. Line endings written by 26.1.1 on Windows. The ANSI vs UTF-16 decision rule.
4. How UTF-8 multi-byte text is read. LTspice probably decodes it as ANSI, which would produce mojibake.
5. Bus labels on scalar instances and `BUSTAP` connectivity. Bus labels on bussed instances and bussed *instances* (`InstName C1[1:3]`) are answered in §3 FLAG and §13.3.
6. ~~A real multi-sheet hierarchy~~: answered by oracle runs, see §13.5 (nested blocks, port naming, per-instance parameters).

**Samples needed:**
- (a) Save a new schematic containing every record type: WIRE, ground, label, `IOPIN` In/Out/BiDir, `DATAFLAG` with an expression, a bus with `BUSTAP`,
  `TEXT` comment/directive (multi-line), and `LINE`/`RECTANGLE`/`CIRCLE`/`ARC` with each style. Then save once more with a non-ANSI character (e.g. `Ω`) to trigger UTF-16.
- (b) A 2-level hierarchy with `top.asc`, `sub.asc` and the auto-generated `sub.asy`, plus its `.net`.
- (c) The same symbol at all 8 orientations, with a moved and hidden `InstName` window.

## 13. Connectivity and netlisting rules (verified with the oracle)

Every rule below was found by running `LTspice -netlist` (26.1.1, via `re/scripts/ltspice-run`) on small schematics
written for the purpose, and then confirmed on samples of the corpus. The circuits live in
`conformance/circuits/schematic/` (generator: `conformance/harness/gen_schematics.py`) with their LTspice netlists
in `conformance/golden/netlist/`. Implemented in `crates/tspice-schematic` (`connectivity.rs`, `netlist.rs`), which
reproduces LTspice's netlist exactly for all 20 committed circuits and for 546 of 546 sampled ADI examples
(compared below the two header lines). [oracle]

### 13.1 Connections

- Points connect when they coincide: wire endpoints, symbol pins (after the §5 transform) and flags.
- **T-junctions connect.** A wire endpoint, a pin or a flag lying on the *interior* of a wire splits that wire there and
  joins it. Verified for all three (wire endpoint, pin, flag; horizontal and vertical wires).
- **Crossing wires do not connect** (interior meets interior).
- **A wire drawn across a component is cut.** After splitting wires at interior points, a wire piece whose two ends are
  both pins of the *same* symbol instance is dropped. Example: a wire `0,0 → 0,160` over a resistor whose pins are at
  `(0,0)` and `(0,80)` leaves pin A unconnected and joins pin B to the rest of the wire.
- Flags with the same name join their nets anywhere on the sheet. The comparison is **case-sensitive** (`foo` and
  `FOO` give two nodes; SPICE later treats them as one).
- `0` is ground. `COM` and `$G_*` are ordinary names in the netlist text (no `.global` is emitted).
- **Shorts:** a resistor whose Value is exactly `0` (not `0.0`, `0R`, `{0}`, `0 tc=1`) and a jumper
  (Prefix `J`, `Misc/jumper`) are not netlisted; their pins are merged into one net. Capacitors/inductors with value
  `0` are netlisted normally.

### 13.2 Net names

1. A net containing a ground flag is `0`, whatever other labels it has.
2. Otherwise, if it has labels: flags that are not on any wire are taken first (file order); then the wire pieces
   are visited in **wire order** (below) and every flag at either end of a piece overwrites the name, flags at the
   same piece in file order. The last one wins. For a single wire this is simply "the last flag in the file".
3. Otherwise, if it contains a wire: `N###` (`N%03d`). Numbers are given in **wire order**: each net takes the next
   number at its first wire piece.
4. Otherwise, if it joins two or more pins directly (pin on pin, no wire): `P###`, numbered in element order
   (symbols in file order, pins in SpiceOrder).
5. A pin connected to nothing gets a fresh `NC_##` (`NC_%02d`) **each time it is printed**, in netlist order. A
   3-terminal MOSFET whose source is open therefore prints two different `NC_` nodes for source and bulk.

**Wire order.** LTspice keeps each wire with its larger endpoint first and sorts wires by that endpoint, comparing
`(y, x)`; ties are broken by the other endpoint. The order is the same as the saved file's for files written by LTspice
(which is why those files list `WIRE` lines sorted by their first point). The order applies to the pieces produced by
T-junction splitting.

**Shorts and naming.** `N###` numbers are allocated *before* shorts merge nets, so a merged net leaves a gap in the
numbering. The shorts are then applied in file order. When two nets merge, a label beats a number; between two labels
(or two numbers) the net on the side of the short's later pin (higher SpiceOrder) keeps its name. Ground still wins.

### 13.3 Element lines

`<name> <nodes> <SpiceModel> <Value> <Value2> <SpiceLine> <SpiceLine2>`, empty fields skipped, inner runs of
whitespace collapsed to one space. Instance attributes override symbol attributes.

- **Name.** The SPICE letter is the first character of `Prefix` (`QN` → `Q`). If the letter is `X`, the name is
  always `X§<InstName>` (`X1` → `X§X1`). Otherwise the InstName is used as is when it starts with the letter
  (case-insensitive: `r5` stays `r5`), else `<letter>§<InstName>` (`Load` → `R§Load`). A `Prefix` override on the
  instance changes the letter (`res` with `Prefix X` → `X§R9 … ;§pnba A)B`).
- **Nodes** follow `SpiceOrder`. A gap in the SpiceOrder sequence (pins 1,3,4,…) is a "missing pin" node `MP_##`;
  `MP_` and `NC_` share one counter. Prefix `A` devices print gaps and open pins as `0` (gaps still advance the
  counter, open pins do not).
- 3-pin `M` (MOSFET) symbols get a 4th node equal to the source node. 3-pin `Q` symbols get a 4th node `0`. The 4th
  node of a 4-pin `Q` is written in brackets: `Q3 c b 0 [sub] NPN`.
- **`µ`**: if `Value` starts with a number followed by `u`/`U` (`1u`, `4.7uF`, `1U`, `1u5`, `1u Rser=1`), that letter
  is written as `µ`. `{1u}`, `1e-6`, SpiceLine values and other attributes are unchanged.
- **Subcircuits** (`X`) end with ` ;§pnba <pin>)<pin>…` (pin names in node order, `)`-separated; empty for a gap
  and for names containing parentheses). Hierarchical blocks don't get it.
- **Locked library parts.** For `Prefix X` symbols whose Value2 is defined on the symbol:
  - if the symbol also defines `SpiceModel` and there is no `ModelFile`, SpiceModel names a library file: it is not
    printed but included with `.lib` (e.g. `LT1001`: SpiceModel `LTC.lib`, Value2 `LT1001`);
  - Value is not printed when the first word of the symbol's Value2 equals its Value, or in the case above; then
    the instance can't change Value/Value2/SpiceModel (an instance `Value` override is ignored).
  - Otherwise (e.g. `UniversalOpAmp2`: SpiceModel `level2`, Value2 parameters, ModelFile) the normal field order
    applies: `X§U1 … level2 Avol=1Meg … ;§pnba …`.
- Bussed instances `C1[1:3]` expand into `C1[1]`, `C1[2]`, `C1[3]` (in the written order; `R1[2:0]` gives
  `R1[2]`, `R1[1]`, `R1[0]`), each connected to the same scalar nets.

### 13.4 File layout

```
* <full path of the .asc>
* Generated by LTspice 26.1.1 for MacOS.
<element lines, symbols in file order>
[\n* block symbol definitions\n<.subckt … .ends <name>\n\n per block>]
<default models>
<TEXT items in file order>
<ModelFile libraries>
.backanno
.end
```
- The `.net` is UTF-8 with LF line endings (macOS build).
- **Default models**, in this fixed order, for each device letter used anywhere: `D` → `.model D D`,
  `.lib <lib>\cmp\standard.dio`; `Q` → `.model NPN NPN`, `.model PNP PNP`, `standard.bjt`; `J` → `NJF`/`PJF`,
  `standard.jft`; `M` → `NMOS`/`PMOS`, `standard.mos`. Other letters (R, C, L, Z, …) add nothing.
- **TEXT**: directives (`!`) are split at the two-character `\n`; `\\` becomes `\`; each line is trimmed and blank
  lines are dropped. Comments (`;`) become one line `* <text>` with `\n` kept literally.
- **ModelFile/library inclusion** comes after the TEXT lines, one block per file, sorted by file name:
  `* Library below included based on ModelFile attribute of instance X§U1, X§U2 (<symbol path>)` then
  `.lib <file>`. When different symbols use the same file, the instances are grouped per symbol path:
  `X§U4 (<path a>), X§U1, X§U3 (<path b>)`, groups sorted by path.

### 13.5 Hierarchy

- A symbol with `SymbolType BLOCK` and no `Prefix` is a sheet: `<name>.asc` is looked up next to the symbol (then
  next to the top-level schematic).
- Each block is emitted once, as `.subckt <name> <pin names in SpiceOrder>` … `.ends <name>`, outer blocks before the
  blocks they contain (depth-first, pre-order). Inside, element lines, then the sheet's TEXT lines. `NC_##`/`N###`
  numbering restarts in every block.
- Ports are the symbol's pin names as written; the sub-sheet's flags only need to match case-insensitively
  (pin `in`, flag `IN`). A pin with no matching flag still appears in the port list.
- Instance lines are `X§<InstName> <nodes> <block> [params: <Value> <Value2> <SpiceLine> <SpiceLine2>]`.
