# LTspice symbol format (`.asy`)

Status: complete for the corpus. `ltformats/asy.py` parses **6699/6699** symbols: 6673 in `lib/sym`, 13 in the examples, and 13 in the user examples.
It also parses 6582/6582 in the macOS package. 6694 of them re-serialise byte-identically. The 5 that don't are malformed files listed in §6.
Evidence tags are as in asc.md: [corpus] [oracle] [doc] [kicad] [inferred].

## 1. File-level properties

| Property | Value |
|---|---|
| Encoding | ASCII 5800, cp1252 759 (mostly `µ`, `Ω`, `°`, `±` in Description/Value), **UTF-16LE without BOM 126**, **UTF-8 14** (`Âµ` mojibake risk: e.g. `LT6650.asy` "µPower", `LTM4702.asy` "μModule", `AD8412A.asy` "−2V") [corpus] |
| Line endings | CRLF 6156. LF 517, all under `sym/Contrib/` and written by third-party generators. [corpus] |
| Final newline | Missing in 26 files (15 ASCII, 11 UTF-8). |
| Blank lines | 50, in 47 files: trailing empty lines, plus 3 Würth files with blank lines in the middle. Ignore them. |
| Duplicate header | 4 Wolfspeed `FullBridge/CBB0*.asy` files repeat `Version 4` / `SymbolType BLOCK` on lines 3–4. The second occurrence is harmless. |
| Binary symbol format | The ChangeLog (08/08/18) mentions a fix to an alternate, binary symbol file format. [doc] No binary `.asy` exists in the corpus. Unknown format. |

LTspice-written symbols (everything outside `sym/Contrib/`) are CRLF. [corpus]

## 2. Record inventory

| Record | Occurrences | Files |
|---|---:|---:|
| `Version` | 6703 | 6699 (always `4`) |
| `SymbolType` | 6703 | 6699 |
| `LINE` | 51855 | 3651 |
| `RECTANGLE` | 3750 | 3689 |
| `CIRCLE` | 7492 | 972 |
| `ARC` | 6239 | 1168 |
| `TEXT` | 10742 | 4670 |
| `WINDOW` | 13086 | 6689 |
| `SYMATTR` | 31208 | 6695 |
| `PIN` | 56745 | 6699 |
| `PINATTR` | 113425 | 6699 |

No other record keywords occur in the corpus.

File order as written: `Version`, `SymbolType`, graphics (`LINE`/`RECTANGLE`/`CIRCLE`/`ARC`), `TEXT`, `WINDOW`, `SYMATTR`, then
`PIN` + `PINATTR` blocks. Readers should accept any order. `PINATTR` attaches to the most recent `PIN`.

## 3. Record grammar

| Record | Syntax / notes |
|---|---|
| `Version 4` | Only version seen. |
| `SymbolType CELL\|BLOCK` | CELL 5834, BLOCK 495, `Block` 370. **Case-insensitive.** BLOCK changes the drawing and selection behaviour, and marks a hierarchical-sheet symbol when the symbol has no attributes (asc.md §9). 859 library BLOCK symbols carry `Prefix X` and are ordinary subcircuits. |
| `LINE <w> x1 y1 x2 y2 [style]` | As in `.asc`. `w` is always `Normal`. Styles: none 41545, 0 9620, 2 643, 1 47. |
| `RECTANGLE <w> x1 y1 x2 y2 [style]` | Opposite corners. No style ever given. |
| `CIRCLE <w> x1 y1 x2 y2 [style]` | Ellipse bounding box. Styles: none 6917, 0 319, 2 256. |
| `ARC <w> x1 y1 x2 y2 sx sy ex ey [style]` | Bounding box plus start and end points, drawn counter-clockwise from start to end. [kicad] Style 1: 6 occurrences. |
| `TEXT x y <just> <size> <text>` | Body text, drawn only. There is no `!`/`;` prefix in symbols. Just: Center 4049, Left 3885, Bottom 1646, Right 1040, VRight 51, VLeft 38, Top 26, VTop 6, VCenter 1. Sizes: 2 9541, 1 822, 0 306, 3 67, 5 6. |
| `WINDOW <id> x y <just> <size>` | Default display position of attribute `id` (ids in asc.md §3). ids: 0 6623, 3 5142, 38 1033, 123 122, 39 115, 40 49, 1 2. Just: Center 7077, Left 5431, Bottom 462, Right 70, Top 38, VCenter 8. Sizes: 2 12843, 1 153, 0 62, 3 14, 4 7, 5 6. One file (`Wurth/.../WL-SIRW.asy`) has `WINDOW 0 17 -44 Left ` with no size. Use the default 2. |
| `SYMATTR <key> <value…>` | Default attribute value (rest of line). See §4. |
| `PIN x y <just> <offset>` | Connection point. It must lie on the 16-grid: 56743/56745 do. [corpus] `just` is where the pin **name label** is drawn relative to the pin: NONE (label hidden) 11664, LEFT 15715 + `Left` 1240, RIGHT 15856 + `Right` 1455, TOP 4753, BOTTOM 5838, VLEFT 92, VRIGHT 123, VTOP 3, VBOTTOM 2, `None` 4. The value is case-insensitive. `offset` is the label distance from the pin: 8 (default) 44663, 0 8309, 6 2748, 4 598, and other values up to 50. [doc addingthepins] |
| `PINATTR PinName <name>` | Pin label. For a hierarchical block it **must** equal the net name in the sub-sheet. Names can contain spaces in 41 files (e.g. `PWR Vin`, `PLL LPF`), so take the rest of the line. Can contain non-ASCII characters (`O–` en-dash in `fraprobe.asy`, UTF-16 file). 56680 occurrences. |
| `PINATTR SpiceOrder <n>` | 1-based position of this pin on the netlist line ("Netlist Order"). 56745 occurrences. Unique within a symbol in the corpus. One file (`CHEMI-CON/.../LDFW027282YJUV0E.asy`) has a pin with no `SpiceOrder`. |

Pin count distribution: 2 pins 941, 3 pins 887, 5 pins 789, 8 pins 711, 6 pins 699, ≥10 pins 1943. Max is in the PowerProducts µModules.

## 4. Symbol attributes (SYMATTR keys)

| key | files | role |
|---|---:|---|
| Prefix | 6695 | SPICE element letter. The first character selects the device. See below. |
| Description | 5662 | Text shown in the component browser. May contain literal `\n`. |
| SpiceModel | 5409 | Model or subcircuit name. With `Prefix X` and a `ModelFile`, the instance editor offers a drop list of subcircuits. [doc addingattributes] |
| Value | 5218 | Default displayed value. With `Prefix X` plus SpiceModel/Value2, this is the visible part name. |
| Value2 | 4402 | The value as netlisted. It must match a subcircuit name in the model file and may append parameters. Such symbols cannot be edited per-instance. [doc addingattributes] |
| ModelFile | 2249 | File auto-included as `.lib <file>` whenever the symbol is used. |
| InstName | 1185 | Default instance-name stem (e.g. `U`). |
| SpiceLine / SpiceLine2 | 270 / 116 | Default extra netlist text (e.g. UniversalOpAmp `En=0 Enk=0 In=0 Ink=0 Rin=500Meg`). |
| Def_Sub | 1 | Default substrate (`Misc/fixedind.asy` uses `noedit`). |

An empty value is written as `""`. Two UniversalOpAmp symbols contain `SYMATTR SpiceLine2 ` with a trailing space, which also means empty.
`Comparators/ADCMP580.asy` defines `Prefix` twice; the last value wins.

The library-model linkage (SpiceModel / Value2 / ModelFile), including dangling references, is analysed in `library-inventory.md`.

**Prefix domain** (first character = SPICE letter; any extra letters choose the default model polarity for the netlister and the "Pick New ..." dialog) [corpus]:

| Prefix | symbols | device |
|---|---|---|
| `X` / `x` | 6548 / 34 | subcircuit |
| `A` | 26 | LTspice behavioural digital/special-function devices: `Digital/*.asy` (and, or, xor, buf, inv, dflop, srflop, counter, schmitt*, phidet) and `SpecialFunctions/*` (ota, mota*, modulate*, sample, varistor). `SpiceModel` gives the device kind (`AND`, `OTA`, `MODULATOR`, `SAMPLEHOLD`, `VARISTOR`, ...). |
| `R` `C` `L` | 7 / 11 / 3 | passives. `L_Ferrite_Bead` (2, `FerriteBead*.asy`) is a special BLOCK prefix that LTspice maps to a bead database entry. [inferred] |
| `D` | 8 | diode, zener, schottky, varactor, LED, TVS |
| `QN` `QP` | 10 / 6 | BJT, with default model NPN or PNP (also `lpnp` uses QP) |
| `MN` `MP` | 2 / 2 | MOSFET (3- and 4-terminal) |
| `JN` `JP` `J` | 3 / 1 / 1 | JFET. `J` is `Misc/jumper.asy`, a wire jumper that the netlister special-cases: its pins are merged into one net (asc.md §13.1). [oracle] |
| `Z` | 3 | MESFET / IGBT |
| `V` `I` `B` `E` `F` `G` `H` | 4/3/3/3/1/3/1 | sources and controlled sources |
| `S` `W` | 1 / 1 | voltage- and current-controlled switch |
| `T` `O` `U` | 1 / 1 / 2 | lossless line, lossy line (LTRA), uniform RC line |
| `@` | 1 | `fra.asy`, the Frequency Response Analyzer |
| `&` | 1 | `fraprobe.asy`, the FRA probe |
| `Ö` (U+00D6) | 2 | `SpecialFunctions/odev.asy`, `odev2.asy`: an undocumented "Transconductance Device" |
| (none) | 4 | |

## 5. Geometry

- Same coordinate system as `.asc`: integer units, y pointing down, origin `(0,0)` at the instance anchor. See asc.md §4–5 for the orientation transforms.
- Pins sit on the 16-unit grid. Body graphics are free-form: 48412 LINE coordinates are off-grid.
- Text and window anchor semantics follow the justification (asc.md §6). `V*` justifications draw text rotated 90°.
- Bounding box: there is no explicit record. Compute it from graphics, pins and windows.

## 6. Malformed or odd files (all parse; reported as warnings)

| file | issue |
|---|---|
| `Contrib/Wolfspeed/FullBridge/CBB0{11,17,21,32}*.asy` | `Version` and `SymbolType` repeated |
| `Contrib/Wurth/Optoelectronics/IR+UV-LED/WL-SIRW.asy` | `WINDOW` without font size, trailing space |
| `Comparators/ADCMP580.asy` | duplicate `SYMATTR Prefix` |
| `Contrib/CHEMI-CON/Inductors/Common-1phase/LDFW027282YJUV0E.asy` | pin without `SpiceOrder` |
| 47 files (Würth, LTM46xx...) | blank lines |
| 41 files (old LTC PowerProducts) | `PinName` containing spaces |

## 7. Reference parser

```python
from ltformats.asy import read_asy
s = read_asy('re/extract/lib/lib/sym/npn.asy')
s.symbol_type, s.is_block, s.attr('Prefix'), [(p.name, p.order, p.x, p.y) for p in s.pins], s.shapes, s.windows
```

## 8. Open questions

1. The alternate binary symbol file format (ChangeLog 2018). Is it still readable, and what is it? It is not needed for the corpus.
2. How `PIN ... NONE` interacts with the `offset` value. Is the label hidden but the offset kept?
3. Rendering of `CIRCLE`/`ARC` line styles and the `Wide` width.
4. Exactly how UTF-8 symbols are decoded (cp1252 mojibake vs UTF-8 detection).

**Samples needed:** save a symbol from LTspice's symbol editor with every primitive, line style, pin justification and attribute window.
Save a second one with a non-ANSI pin name (to see whether the writer emits UTF-16).
Also save a block symbol auto-generated by *Hierarchy › Open this Sheet's Symbol*.
