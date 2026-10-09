# QSPICE schematic format (`.qsch`) and symbol format (`.qsym`)

Sources, all clean-room:

- **[probe]**: 13 black-box runs of our own generated schematics through `QUX.exe -Netlist` (and
  `-DLLvariables`), QUX build shipped with the simulator of Oct 6 2026, via
  `re/scripts/qspice-run` (see [oracle.md](oracle.md)). Generators and outputs are in
  `scratch/qspice-qsch/` (gitignored).
- **[corpus]**: field-shape statistics (counts of block kinds and of the values seen in each
  numeric field) over the 62 `.qsch` and 200 `.qsym` files of the QSPICE install. We counted
  shapes only. No schematic content from those files is reproduced here.
- **[doc]**: the QSPICE help, read for behaviour (schematic, symbol editor, hierarchy, Ø-device
  and programmable-attribute pages).
- **[inferred]**: deduced from the above and not confirmed by a probe. **UNCERTAIN** marks guesses.

The QUX GUI needs Direct3D 12 and does not run under Wine, so nothing here was checked by
looking at how QUX *draws* a file. Graphics-only fields (colours, line styles, text
justification) are inferred from the corpus. Netlist-relevant fields are confirmed by probes.

Compare with LTspice's [asc.md](../formats/asc.md) and [asy.md](../formats/asy.md).

## 1. Summary of differences from LTspice

| | LTspice `.asc` | QSPICE `.qsch` |
|---|---|---|
| syntax | one record per line, keyword first (`WIRE x1 y1 x2 y2`) | nested blocks delimited by `«` … `»` (0xAB / 0xBB), one block per line, indented two spaces per level |
| symbols | referenced by name; the `.asy` is looked up in the library paths at load and netlist time | **embedded**: every component carries a full copy of its symbol (graphics, attribute texts, pins) |
| coordinates | y grows **down**, wire grid 16 | y grows **up**, coordinates are integers, typical grid 100 |
| rotation | `R0/R90/…/M270` | one integer: 90° steps × 2, plus 8 for mirror; odd values are the 45° rotations |
| net name per wire | not stored | every `wire` stores its net name (a cache; recomputed on netlisting) |
| junction dots | not stored (drawn when computed) | stored as `junction` blocks, but they **do not** create connections |
| directives / comments | `TEXT … !directive` / `TEXT … ;comment` | top-level `text` blocks; a flag field says comment or not. All non-comment top-level text goes into the netlist verbatim |
| encoding | cp1252 or UTF-16LE | cp1252 bytes, except strings starting with the UTF-8 BOM, whose body is UTF-8 |

## 2. File-level properties

| property | value |
|---|---|
| magic | first four bytes `FF D8 FF DB` [corpus]. These are the same bytes that start a JPEG file (SOI marker + DQT marker); presumably a deliberate signature. `-Netlist` accepts a file **without** them [probe] |
| encoding | single byte per character, Windows-1252 (a Latin-1 superset): `«` 0xAB, `»` 0xBB, `µ` 0xB5, `Ø` 0xD8, `¥` 0xA5, `£` 0xA3, `×` 0xD7, `Ã` 0xC3, and `€` **0x80** (only valid in cp1252) all occur [corpus] |
| UTF-8 strings | a quoted string whose first bytes are `EF BB BF` (the UTF-8 BOM; it shows as `ï»¿` when the file is read as Latin-1) holds UTF-8 text. Seen only on top-level `text` blocks [corpus: 170 strings, every one with non-ASCII bytes decodes as UTF-8]. When netlisting, QUX strips the BOM and transcodes the body to the single-byte charset (`3µ` written as `C2 B5` came out as `B5`) [probe]. Strings without the BOM are cp1252 bytes and are copied through. The BOM is **not** what makes a text a directive: a top-level `.op` without it was netlisted too [probe] |
| line ends | LF [corpus]. CRLF is accepted [probe] |
| layout | one block per line. A block that has children puts its header on one line, children on the following lines indented two more spaces, and its closing `»` alone on a line at its own indent [corpus] |
| file end | the root block's `»`, then `\n\n` (every corpus file) [corpus] |
| escapes in strings | a line break inside a text is the two characters `\` `n` [corpus, probe: a directive text `.save V(out)\n.options …` became two netlist lines]. Embedded `"` are not escaped (`char* s="x"` inside a quoted string netlisted fine) [probe]. So a reader should take a string to run from the first `"` to the last `"` before the closing `»` [inferred] |

## 3. Grammar

```ebnf
file        = [ magic ] block "\n" ;                 (* magic = FF D8 FF DB *)
block       = "«" head { child } "»" ;
child       = "\n" indent block ;                    (* children of a multi-line block; the
                                                       closing » then sits on its own line *)
head        = keyword [ ":" ] { " " field } ;
keyword     = "schematic" | "symbol" | "component" | "type" | "description"
            | "library file" | "shorted pins" | "net" | "wire" | "junction"
            | "text" | "pin" | "line" | "rect" | "ellipse" | "arc3p"
            | "triangle" | "zigzag" | "coil" | ... ;
field       = point | integer | real | hexcolor | string | rest-of-line ;
point       = "(" integer "," integer ")" ;
hexcolor    = "0x" hexdigit { hexdigit } ;
string      = '"' { any byte except "»" } '"' ;      (* see escapes above *)
```

Single-line blocks (`«net (…) … "x"»`) open and close on one line. Blocks with children
(`schematic`, `component`, `symbol`) do not. Keyword blocks with a colon (`type:`,
`description:`, `library file:`, `shorted pins:`) take the rest of the line up to `»` as one
unquoted value.

### Document structure

```
«schematic                                   .qsch root (no fields)
  «component (x,y) ORIENT FLAG               placed instance
    «symbol NAME                             embedded copy of the symbol
      «type: LETTER»                         device letter, e.g. R, C, V, X, Ø(.DLL), ¥; empty = hierarchical block
      «description: TEXT»                    optional, free text
      «library file: PATH»                   optional, model file
      «shorted pins: false|true»
      …graphics (line, rect, triangle, ellipse, arc3p, zigzag, coil)…
      …attribute texts (text)…
      …pins (pin)…
    »
  »
  «net (x,y) SIZE JUST PORT "NAME"»           net label
  «junction (x,y)»                           drawn dot
  «wire (x1,y1) (x2,y2) "NETNAME"»
  …free graphics (line, rect, ellipse)…
  «text (x,y) SIZE JUST FLAG COLOR -1 -1 "TEXT"»   directives and comments
»
```

The order is fixed in every corpus file: components, nets, junctions, wires, free graphics,
texts. Inside a symbol: type, description, library file, shorted pins, graphics, texts, pins
[corpus]. QUX does not require this order for netlisting [probe: our files used other orders].

## 4. Block reference

Field positions count the whitespace-separated tokens after the keyword. "Observed" values are
corpus counts.

### 4.1 `component (x,y) ORIENT FLAG`

| field | meaning |
|---|---|
| `(x,y)` | origin of the symbol on the sheet |
| `ORIENT` | `bit 3` = mirror, `bits 1–2` = number of 90° turns, `bit 0` = extra 45° [probe for even values, inferred for odd]. Transform of a symbol point p: rotate p counter-clockwise (y up) by 90°·((ORIENT>>1)&3), then if bit 3 is set negate x. Probe with a pin at (100,200): 0→(100,200), 2→(−200,100), 4→(−100,−200), 6→(200,−100), 8→(−100,200), 10→(200,100), 12→(100,−200), 14→(−200,−100). Odd codes put the pin off the integer grid (it connected to nothing, as expected for a 45° turn). Observed: 0 (1772), 2, 8, 12, 6, 10, 14, 4, 3, 15 |
| `FLAG` | 0 = normal. **1 and 2 both drop the component from the netlist** [probe]. Observed 0 (2849), 1 (3), 2 (2). The help describes a "stuff" toggle (`;` on a component) and a "stuff with jumper" command; these are presumably 1 and 2, but a jumper did not short the pins in our probe. **UNCERTAIN** |

### 4.2 `symbol NAME` and its keyword children

- `NAME` may be empty. For a hierarchical block it is the name of the child schematic, and of the
  `.subckt` [probe].
- `type:` is the SPICE device letter. QSPICE adds Latin-1 letters for its own devices: `Ø(.DLL)`
  user code block, `¥` gate/behavioural digital, `Ã`, `£`, `€`, `×` [corpus]. An **empty**
  type marks a hierarchical block [doc, probe].
- `library file:` names a model file. At netlist time QUX appends `.lib <file>` once, after
  the directives and before `.end` [probe].
- `shorted pins: false` (the default; 3052 of 3054 in the corpus) means a wire drawn straight
  through the symbol is **cut** where the symbol is. In our probe, a vertical wire passing
  through both pins of a resistor connected only the pin at the labelled end; the other pin
  formed its own net. With `true` both pins joined the wire's net [probe].

### 4.3 `text (x,y) SIZE JUST FLAG COLOR -1 -1 "STRING"`

Used both for symbol attributes (inside `symbol`) and for sheet text (top level).

| field | observed | meaning |
|---|---|---|
| `SIZE` | `1` (6017), `0.5`, `1.4`, `1.36`, `0.681`, `0.794` … | font scale relative to the default size. The help says the mouse wheel changes it while you edit [doc][inferred] |
| `JUST` | `7` (3858), `109`, `110`, `11`, `75`, `15`, `0`, `45`, `46`, `14`, `5`, `13` | justification bit set; see §5 |
| `FLAG` | `0` (6538), `1` (141), `2` (137) | `0` = normal, netlisted. `1` = **comment**, never netlisted (top-level or inside a symbol). `2` = still netlisted [probe]; seen on instance-name texts and small labels inside symbols, so probably "hidden on the sheet" **UNCERTAIN** |
| `COLOR` | `0x1000000` (6794), `0x0`, rare RGB | §6 |
| two `-1` | always `-1` | unknown |

Netlisting rules confirmed by probes:

- **Top level:** every text whose FLAG isn't 1 is copied into the netlist, in file order, after
  the element lines. `\n` splits it into lines. This applies whatever the text says: plain
  prose with FLAG 0 went into the netlist and broke the run. So the GUI must set FLAG = 1 on
  everything that isn't a directive.
- **Inside a symbol:** the **first** text in file order is the instance name, and the rest are
  appended to the element line in order, after the nodes. Position on the sheet doesn't
  matter (a value text written before the name text became the name).
- If the instance name does not start with the device letter, QUX prefixes the letter and
  `´` (0xB4): a resistor named `load` netlists as `R´load` [probe].

### 4.4 `pin (x,y) (dx,dy) SIZE JUST CODE COLOR -1 "NAME" ["NET"]`

| field | meaning |
|---|---|
| `(x,y)` | connection point, symbol coordinates |
| `(dx,dy)` | offset of the pin's name label from the point (e.g. `(40,10)` on a left-edge pin, `(-40,10)` on a right-edge pin) [corpus][inferred] |
| `SIZE`, `JUST` | label font scale and justification. JUST `0` (7018 of 8461) is presumably "name not shown" **UNCERTAIN** |
| `CODE` | port attribute, below |
| `COLOR` | `0x0` or `0x1000000` |
| `"NAME"` | pin name. For a hierarchical block it is the port (= net) name in the child sheet |
| `"NET"` | optional (281 corpus pins). It connects the pin to the named net with no wire: our pin `"B" "vcc"` landed on net `vcc` [probe]. The help describes this as a symbol-level net connection that can be overridden at schematic level |

Pins are netlisted **in file order**: swapping the two pin lines swapped the nodes [probe].

**Pin attribute code** (only meaningful for `Ø(.DLL)` blocks; 0 for ordinary devices):
`CODE = (datatype << 4) | direction`.

| direction (low nibble) | meaning |
|---|---|
| 0 | plain analog pin (ordinary devices) |
| 1 | input |
| 2 | output |
| 3 | common / reference node (goes in the third `«»` group) |

| datatype (bits 4–7) | netlist suffix | C type in `-DLLvariables` output |
|---|---|---|
| 0 | — | error on an Ø block: "no data type … specified for port" |
| 1 | `´b` | bool |
| 2 | `´c` | char |
| 3 | `´uc` | unsigned char |
| 4 | `´s` | short |
| 5 | `´us` | unsigned short |
| 6 | `´i` | int |
| 7 | `´ui` | unsigned int |
| 8 | `´f` | float (32-bit) |
| 9 | `´d` | double |
| 10 | `´i64` | long long |
| 11 | `´ui64` | unsigned long long |
| 12 | `´b` | bool (same as 1; its purpose is unknown) |
| 13 | `´str` | const char * |
| 14 | `´bytes` | const unsigned char * |
| 15 | `´` with nothing after it | no type (blank declaration) |

All values were confirmed by one probe block with 16 inputs and 16 outputs [probe]. Corpus Ø
pins mostly use 145/146/147 (double in/out/common). Two corpus pins have bits above 8 set
(`0x300C1`, `0x300C2`); their meaning is unknown. The netlist form of an Ø line
(`Ø´X1 «in´d …» «out´d …» «com» module typed-params…`) is in
[mixed-signal.md](mixed-signal.md).

### 4.5 `net (x,y) SIZE JUST PORT "NAME"`

A net label attached at one point. SIZE is always 1. JUST is 13/14/11/7 (below, above, left
of, right of the point; §5). PORT = 1 marks the label as a port of a hierarchical child sheet
(the "This is a Port" command) [doc][corpus: 80 of 950]. Connectivity [probe]:

- a label connects to any wire, wire end or pin at its point. A point in the **interior** of a
  wire also counts;
- labels with the same name join, wherever they are;
- `GND` (case-insensitive; `gnd` and `Gnd` worked too) is node `0`.

### 4.6 `wire (x1,y1) (x2,y2) "NETNAME"` and `junction (x,y)`

- The stored net name is a **cache**. QUX ignores it and recomputes names (`"ZZZ"` on an
  unlabelled net came out as `N01`) [probe].
- Wires connect where an **end point** of one lies on the other (end-to-end or T, no junction
  needed). Two wires that merely **cross** do not connect, **even if a `junction` block sits at
  the crossing** [probe]. So junction blocks are drawing-only, saved so the file renders
  without recomputing.
- A pin lying in the interior of a wire connects to it [probe].

### 4.7 Graphics

| block | shape [corpus] | inferred meaning |
|---|---|---|
| `line (x1,y1) (x2,y2) A W COLOR -1 STYLE` | A ∈ {0,6,7}, W ∈ {0,1,2}, STYLE ∈ {−1, 2…8} | W = width step, STYLE = dash pattern (−1 solid). A may be an arrowhead/end-cap code **UNCERTAIN** |
| `rect (x1,y1) (x2,y2) 0 0 W COLOR FILL -1 F -1` | W ∈ {0,1,2}; F ∈ {0,1} | two corners, line width, line colour, fill colour, F probably "filled" or rounded corners **UNCERTAIN** |
| `ellipse (x1,y1) (x2,y2) 0 0 W COLOR FILL -1 STYLE` | | bounding box |
| `triangle (x1,y1) (x2,y2) (x3,y3) 0 0 COLOR FILL -1 STYLE` | | filled triangles (arrowheads, diode bodies); a native shape (Ctrl+3) |
| `arc3p (x1,y1) (x2,y2) (xc,yc) 0 0 COLOR -1 -1` | | arc through three points or from two ends and a centre (the help lists a 3-point and a 4-point arc tool) **UNCERTAIN** which |
| `zigzag (x1,y1) (x2,y2) 0 0 0 COLOR -1 -1` | | **native resistor zigzag** between two points |
| `coil (x1,y1) (x2,y2) 0 0 0 COLOR -1 -1` | | **native inductor coil** between two points |

The help also mentions images on schematics and symbols. None occur in the corpus, so their
block form is unknown.

## 5. Text justification (`JUST`)

Low nibble, from the placement of corpus labels relative to their wires and symbol edges
[inferred]. Read the bits as "the text extends this way from the anchor": 8 = left,
4 = right, 2 = up, 1 = down. A cleared pair means "anchored at that side".

| value | anchor | typical use |
|---|---|---|
| 15 | centre | centred labels |
| 7 | left-middle (text to the right) | label at the right end of a wire; pin names on a symbol's left edge |
| 11 | right-middle (text to the left) | label at a left wire end; pin names on a right edge |
| 13 | top-centre (text below) | ground labels, value under a symbol |
| 14 | bottom-centre (text above) | label over a horizontal wire |
| 5 | top-left | |
| 0 | none | probably hidden (most pins) |

Bits 5 (32) and 6 (64) appear on top of these (45 = 32+13, 109 = 64+32+13, 75 = 64+11).
They are common on texts inside rotated components, so they probably control text
orientation, i.e. whether the text turns with the symbol **UNCERTAIN**.

## 6. Colours

`0x1000000`, `0x2000000`, `0x3000000` and `0x4000000` are the common values. Values with byte 3
set are presumably indexes into the user's system-wide colour scheme. The help says object and
fill colours can follow the system defaults or be fixed per object. Values below `0x1000000`
are a fixed 24-bit colour (`0xff0000`, `0xc8c8c8`, `0xe0a100`, `0x42ff` occur). Whether the
byte order is RGB or Windows COLORREF (`0x00BBGGRR`) is **UNCERTAIN**. `-1` in colour position
means "none" (no fill).

## 7. Netlisting (`QUX.exe -Netlist x.qsch` → `x.cir`)

Observed output shape [probe]:

1. `* <absolute Windows path of the .qsch>`
2. element lines, in component file order (dropped components omitted). Hierarchical blocks
   become `X<name> <nodes in pin order> <symbol name>`.
3. one `.subckt <name> <ports in the parent symbol's pin order>` … `.ends <name>` per child
   sheet. If a port net also carries a local label, QUX keeps the port name and writes a
   `// Note: "MID" is connected to "OUT" at this scope.` comment (QSPICE accepts `//`
   comments).
4. the top-level non-comment texts, in file order, `\n` expanded.
5. `.lib <file>` for each distinct `library file:`.
6. `.end`

Net naming: labels win, `GND` → `0`. Unlabelled nets with at least one wire get `N01`, `N02`,
… in order of first appearance as components are visited [inferred from two probes]. A pin that touches nothing gets a
**floating-node name `¥0`, `¥1`, …** (seen on the off-grid pins of the 45° probe). The output is
LF-terminated single-byte cp1252. With `-stdout` the netlist goes to the console instead.

Other batch switches: `-DLLvariables x.qsch [-stdout]` prints, for each Ø block, the C
declarations binding ports and typed parameters to the data array (used to check §4.4).
`-Export` extracts traces from a `.qraw` (see [oracle.md](oracle.md)).

## 8. `.qsym` symbol files

A `.qsym` has the same magic and syntax, with a top-level `«symbol [NAME]` block instead of
`«schematic`. Its children are the same as a component's embedded symbol: `type:`,
`description:`, `library file:`, `shorted pins:`, graphics, texts, pins [corpus]. So placing a
symbol presumably copies the `.qsym` body into a new `component` block.

After placement the `.qsym` is **not consulted**. A component whose `symbol p6ext` block was
empty, next to a valid `p6ext.qsym`, was silently left out of the netlist [probe]. The
schematic is self-contained, which is the opposite of LTspice. Two consequences: an edit to a
library symbol does not reach existing schematics, and a schematic opens correctly on a machine
that lacks the library.

Other uses of `.qsym` [doc]:

- the Device & IP browser lists `.qsym` files from the install and from user-added directories;
- **inheritance**: a symbol attribute of the form `LOOKUP<idx…;sym…>` pulls in the contents of
  `<install>/Repository/<SYMBOLNAME>/<sym>.qsym` (pins, graphics, even more LOOKUPs) whenever
  the referenced multiple-choice attribute changes. See [ux-ideas.md](ux-ideas.md) idea 3.

## 9. Worked example (our own circuit)

An RC low-pass driven by a sine, with an output label, one dropped part and directives. Two of
the four texts are flagged as comments (FLAG 1). Symbols are minimal: a line between the two
pins plus the attribute texts.

```
ÿØÿÛ«schematic
  «component (0,0) 0 0
    «symbol V
      «type: V»
      «shorted pins: false»
      «line (0,200) (0,-200) 0 0 0x1000000 -1 -1»
      «text (150,100) 1 7 0 0x1000000 -1 -1 "Vsig"»
      «text (150,-100) 1 7 0 0x1000000 -1 -1 "SIN 0 1 1k"»
      «pin (0,200) (0,0) 1 0 0 0x0 -1 "+"»
      «pin (0,-200) (0,0) 1 0 0 0x0 -1 "-"»
    »
  »
  «component (1000,400) 0 0
    «symbol R
      «type: R»
      «shorted pins: false»
      «zigzag (0,150) (0,-150) 0 0 0 0x1000000 -1 -1»
      «text (150,100) 1 7 0 0x1000000 -1 -1 "filt"»
      «text (150,-100) 1 7 0 0x1000000 -1 -1 "2k"»
      «pin (0,200) (0,0) 1 0 0 0x0 -1 "A"»
      «pin (0,-200) (0,0) 1 0 0 0x0 -1 "B"»
    »
  »
  «component (2000,-200) 0 0
    «symbol C
      «type: C»
      «shorted pins: false»
      «line (0,200) (0,-200) 0 0 0x1000000 -1 -1»
      «text (150,100) 1 7 0 0x1000000 -1 -1 "C1"»
      «text (150,-100) 1 7 0 0x1000000 -1 -1 "10n"»
      «pin (0,200) (0,0) 1 0 0 0x0 -1 "A"»
      «pin (0,-200) (0,0) 1 0 0 0x0 -1 "B"»
    »
  »
  «component (3000,-200) 0 1
    «symbol R
      «type: R»
      «shorted pins: false»
      «text (150,100) 1 7 0 0x1000000 -1 -1 "Rspare"»
      «text (150,-100) 1 7 0 0x1000000 -1 -1 "1"»
      «pin (0,200) (0,0) 1 0 0 0x0 -1 "A"»
      «pin (0,-200) (0,0) 1 0 0 0x0 -1 "B"»
    »
  »
  «net (2000,200) 1 14 0 "OUT"»
  «net (0,-200) 1 13 0 "GND"»
  «net (2000,-400) 1 13 0 "GND"»
  «net (3000,-400) 1 13 0 "GND"»
  «wire (0,200) (0,600) "N01"»
  «wire (0,600) (1000,600) "N01"»
  «wire (1000,200) (2000,200) "OUT"»
  «wire (2000,0) (2000,200) "OUT"»
  «wire (2000,200) (3000,200) "OUT"»
  «text (-2000,-1000) 1 7 0 0x1000000 -1 -1 "ï»¿.tran 5m\n.save V(out)"»
  «text (-2000,-1300) 1 7 1 0x1000000 -1 -1 "ï»¿.ac dec 10 1 1k"»
  «text (-2000,-1600) 1 7 1 0x1000000 -1 -1 "ï»¿first-order filter, fc ≈ 8 kHz"»
»

```

(Shown decoded as Latin-1, as a hex editor would show it. The first line is the magic bytes
followed by `«schematic`. The `≈` in the last text is stored as UTF-8 after the BOM.)

`QUX -Netlist` gives (the same shape as our probe `p1_rc`):

```
* C:\…\rc.qsch
Vsig N01 0 SIN 0 1 1k
R´filt N01 OUT 2k
C1 OUT 0 10n
.tran 5m
.save V(out)
.end
```

`Rspare` is gone (component FLAG 1). Both FLAG-1 texts are gone. `filt` gained the `R´` prefix.
The unlabelled net is `N01` whatever the wires claim.

## 10. Notes for a TurboSpice reader/writer

- **Reader:** tokenise on `«`/`»` with a depth counter. Split the head on spaces, but take
  quoted strings from the first `"` to the last `"` before `»`. Decode cp1252, except strings
  that start with the BOM, which are UTF-8. Keep the original bytes per block if we ever want
  round-trip.
- **Importer to `.asc`:** flip y (QSPICE y up, LTspice y down). Rescale the coordinates (QSPICE
  grid 100 vs LTspice 16). Map orientation codes to R/M. Turn each distinct embedded symbol
  into an `.asy`, or reuse a matching built-in. Recompute connectivity ourselves: crossings
  don't join, and junction blocks are ignored. Make the `shorted pins: false` cut explicit by
  splitting wires at symbols. FLAG-1 texts become `;` comments, other top-level texts become
  `!` directives. Drop components whose FLAG is non-zero, or keep them as "excluded" parts.
- QSPICE-specific devices (`Ø`, `¥`, `€`, `£`, `Ã`, `×`) have no LTspice equivalent. Import
  them as opaque blocks with a diagnostic.
