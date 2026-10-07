# LTspice netlist dialect: lexical and line-level specification

Target: LTspice 26.1.1. Primary sources are the LTspice Help
(cited as `help:<page>`), the LTspice assistant reference (`ref:<page>`), oracle runs and the
curated changelog notes `spec/changelog-notes.md` (`CL:<version>`).
Items marked **UNCERTAIN** are not settled by the documentation; most have an entry in
`open-questions.md` (`OQ-xx`).

---

## 1. File level

| Rule | Detail | Source |
|---|---|---|
| Title line | The **first line** of a netlist is always ignored (treated as a comment), whatever it contains. A circuit element on line 1 is silently dropped. | help:generalstructureandconventions |
| End | `.END` marks end of netlist; it is optional; everything after it is ignored. The schematic netlister appends it itself (do not put `.end` on a schematic). | help:generalstructureandconventions, help:end--endofnetlist |
| Line order | Order of lines between title and `.end` is irrelevant (declarative). `.param` definition order is irrelevant too. | help:generalstructureandconventions, help:param--user-definedparameters |
| File extensions | `.cir` (canonical, recognized as netlist), `.net`, `.sp` also understood. `.asc` = schematic. | help:externallygeneratednetlists, help:spicenetlist |
| Encodings | UTF-16LE (with/without BOM), UTF-8 (with/without BOM), Latin-1. Latin-1 is assumed **only** if the file contains byte sequences invalid in UTF-8. Built-in netlister always writes UTF-8 (CL: XVII 01/05/17 says netlists stored as ASCII when possible). | help:generalstructureandconventions |
| Unicode | Conforms to Unicode 14; **all input is normalized**; text elements compared by canonical equivalence; **Unicode case folding** for case-insensitivity; the parser operates on **grapheme clusters**, not code points. | help:generalstructureandconventions |
| Encrypted files | Files beginning `* LTspice Encrypted File` (first 9 lines fixed, `* Begin:` then hex bytes) are vendor-encrypted libraries. Format/cipher undocumented. | help:lib--includealibrary |

Implementation consequence: tokenize after NFC (or NFD; any canonical form works if used consistently)
normalization, and compare identifiers with full Unicode case folding (`str.casefold()`
semantics, not ASCII lowercasing). E.g. `µ` (U+00B5 MICRO SIGN) and `μ` (U+03BC GREEK MU) are
both accepted as micro (CL: XVII 01/27/17). Note U+00B5 casefolds to U+03BC, so case folding alone
makes them equal.

## 2. Line classification

Leading spaces, blanks and tabs are ignored. The **first non-blank character** determines the line
type (help:generalstructureandconventions):

| First char | Line type |
|---|---|
| `*` | Comment (whole line) |
| `A` | Special-function device (digital gates, OTA, etc.) |
| `B` | Arbitrary behavioral source |
| `C` | Capacitor |
| `D` | Diode |
| `E` | VCVS |
| `F` | CCCS |
| `G` | VCCS |
| `H` | CCVS |
| `I` | Independent current source |
| `J` | JFET |
| `K` | Mutual inductance |
| `L` | Inductor |
| `M` | MOSFET |
| `O` | Lossy transmission line (LTRA) |
| `Q` | BJT |
| `R` | Resistor |
| `S` | Voltage-controlled switch |
| `T` | Lossless transmission line |
| `U` | Uniform RC line |
| `V` | Independent voltage source |
| `W` | Current-controlled switch |
| `X` | Subcircuit instance |
| `Z` | MESFET or IGBT |
| `@` | Frequency Response Analyzer (FRA) device |
| `&` | FRA probe |
| `.` | Simulation directive (dot command) |
| `+` | Continuation of previous line |

Letters `N`, `P`, `Y` are **not documented** as element types (no help page). Oracle (OQ-L5,
oracle-answers.md): `N` is rejected; `P` and `Y` are recognised (they are the KSPICE CPL and TXL lossy
lines, answers.md) and need their full node lists.

Element letter matching is case-insensitive (`r1` == `R1`). Element names must be unique per scope
(**UNCERTAIN** whether `R1` and `r1` collide -- case folding implies yes).

Changelog notes on names (CL: XVII 07/16/18): B-sources can reference currents of devices whose names
don't begin with their type letter, and `K` statements accept inductor names not starting with `L`. This
arises with schematic-netlisted names: the netlister prefixes the type letter when an instance name
does not start with it (observed convention: an inductor named `T1` on a schematic is netlisted as
`LT1`; **UNCERTAIN**, OQ-L6).

## 3. Comments

| Syntax | Meaning | Source |
|---|---|---|
| `*` as first non-blank char | Whole-line comment | help:generalstructureandconventions |
| `;` anywhere | Starts a comment that runs to end of line | help:generalstructureandconventions |
| `;§...` | Netlister-generated machine-readable comment (e.g. `;§pnba` lists pin names delimited by `)` on X lines). Still a comment to the simulator. | ref:SPICE-SYNTAX-REFERENCE |

**UNCERTAIN** (OQ-L1): whether `$` (HSPICE/ngspice inline comment) or `//` are comments; whether `;`
inside a quoted string (`"a;b"`) or inside `{...}` terminates the line; whether a `*` comment line
interrupts a `+` continuation sequence (in SPICE3 it does not).

## 4. Continuation lines

A line whose first non-blank character is `+` continues the previous line: the `+` is dropped and the
rest of the line is appended to the line before (help:generalstructureandconventions).
Implement as: join with a single separating space (**UNCERTAIN** whether a space is inserted --
matters for e.g. `1` / `+k`; OQ-L2). Continuation applies to element lines and dot commands alike
(e.g. `.MEAS ... + TARG ...`, B-source `+ laplace=...`). Comments on the previous line (`; ...`) are
stripped before joining (**UNCERTAIN**).

## 5. Tokens and separators

Not formally specified by the docs. Observed from documented syntax:

- Fields separated by whitespace. Commas appear as separators in `tc=tc1, tc2, ...` (R), table pairs
  `(<v, v>, ...)`, `V(n1,n2)`, `POLY(N)` node pairs `(n1+,n1-)`, `.dc` etc. In SPICE3 and most
  derivatives commas outside expressions are whitespace. **UNCERTAIN** (OQ-L3) whether a bare comma
  between positional fields is accepted as whitespace in LTspice.
- `name=value` instance/model parameters; spaces around `=` are permitted in examples
  (`.param x=y y=z`, `.param length = 20µ`).
- Parenthesized source functions: `PULSE(0 1 0 0 0 .5μ 1μ)`; whitespace or parentheses delimit.
- Quoted strings use double quotes `"..."`; `.lib 'filename' entry` also shows single quotes for file
  names (help:lib--includealibrary). Inside expressions, strings use `"..."` (help:param).
- Curly braces `{...}` delimit expressions (optional since 24.1 except where ambiguous, see §9).
- Apostrophes `'...'` are accepted as expression delimiters in parameter contexts ("requires no curly
  braces (nor apostrophes)" -- help:param), i.e. `'expr'` is equivalent to `{expr}` (PSpice/HSPICE
  style). **UNCERTAIN** in which positions apostrophes are accepted (OQ-L4).

## 6. Numbers

### 6.1 Grammar (as documented)

```
number      := mantissa [exponent] [multiplier] [tail]
             | digits multiplier digits [tail]          ; "6K34" form, see 6.3
mantissa    := digits ["." digits*] | "." digits
exponent    := ("e"|"E") ["+"|"-"] digits
multiplier  := "T" | "G" | "Meg" | "K" | "mil" | "m" | "u" | "μ" | "µ" | "n" | "p" | "f"   (case-insensitive)
tail        := letters                                   ; ignored unless reject_number_tails
```

- Leading-dot mantissas are used in the docs (`.5μ`, `.001`).
- Sign: `-` and `+`; Unicode U+2212 MINUS SIGN is accepted as `-` (CL: XVII 10/14/19).
- `strtod` replaced by a 64-bit-accurate implementation (CL: XVII 07/17/18) -> numbers must be parsed
  with correct rounding to IEEE-754 double.

### 6.2 Multipliers (help:generalstructureandconventions)

| Suffix | Multiplier | Notes |
|---|---|---|
| `T` | 1e12 | |
| `G` | 1e9 | |
| `Meg` | 1e6 | case-insensitive: `MEG`, `meg`, `Meg` all 1e6 |
| `K` | 1e3 | |
| `mil` | 25.4e-6 | (one thousandth of an inch, in metres) |
| `m` | 1e-3 | **`M` is milli, not mega** (SPICE convention). `1M` resistor = 1 mOhm. |
| `u`, `μ` (`µ`) | 1e-6 | |
| `n` | 1e-9 | |
| `p` | 1e-12 | |
| `f` | 1e-15 | **`F` is femto**: `4Farads` = 4 fF |

Suffixes are **not case sensitive**. Not in the table and therefore presumably *not* multipliers:
`a` (atto), `x` (HSPICE mega), `g`?? (`g` *is* giga). **UNCERTAIN** (OQ-L7): whether `a`/`atto` is
recognized (if not, `1a` = 1 because `a` is an ignored tail).

Longest-match rule: `Meg` and `mil` must be tested before `m` (e.g. `1meg` = 1e6, `1mil` = 25.4e-6,
`1mA` = 1e-3, `1MSec` = 1e-3, `1MMhos` = 1e-3). **UNCERTAIN** edge cases (OQ-L7): `1mils`, `1milli`,
`1mega`, `1megohm` (presumably 1e6 with tail `a`/`ohm`), `1min`.

### 6.3 Embedded multiplier as decimal point ("3k4")

A multiplier may stand in for the decimal point: `6K34` means 6.34K, and any of the multipliers above
works this way (help:generalstructureandconventions). Since 24.1.0 this is always on (CL:24.1.0).
So `1k5` = 1500, `4u7` = 4.7e-6, `2Meg2` = 2.2e6, `1m5` = 1.5e-3, `3mil5` = 3.5 mil?.
**UNCERTAIN** (OQ-L8): `1mil5`; `6K34e3` (exponent after embedded form); `1k5V` (tail after embedded
form, presumably allowed); `1.2k3` (decimal point plus embedded multiplier).

### 6.4 Tails

Letters right after a number or multiplier that are not a multiplier themselves are ignored: `10`,
`10V`, `10Volts`, `10Hz` are all 10. `M`, `MA`, `MSec`, `MMhos` all = 1e-3.
With `.options reject_number_tails` (default false) any such tail is a syntax error
(help:options--setsimulatoroptions). Note the tail begins at the first character that cannot extend
a multiplier; e.g. `10Volts` is `10` + tail `Volts` (no `V` multiplier), but `10Farad` is `10f` + tail
`arad`. **UNCERTAIN** (OQ-L9): whether non-letter tails (`10_`, `10Ω`, `10°`) are ignored or errors;
whether the tail may contain digits (`10V2`).

### 6.5 GUI-only number warnings (not a parser rule)

26.0.2 GUI fields warn if `M` is used for frequency or resistance or `F` for capacitance (CL:26.0.2).
Environment variable `CAPITAL_KILO`: makes LTspice write upper-case multipliers for every multiplier
above 1 (so `K` rather than `k`), not only for those above 1000. It affects how LTspice *formats*
numbers it writes, not parsing. `PASTE_OMEGA`: clipboard pastes `Ω` instead of `Ohm`
(help:commandlineswitches).

## 7. Identifiers and node names

| Rule | Detail | Source |
|---|---|---|
| Node names | Arbitrary character strings (any graphemes other than separators). | help:generalstructureandconventions |
| Ground | `0` is global ground; `GND` is a special synonym (case-insensitive, so `gnd`). | same |
| Numeric names are strings | `0` and `00` are **distinct** nodes; `01` != `1`. | same |
| Global nodes | `.global n1 n2 ...`; any node whose name starts with `$G_` is global everywhere in the hierarchy. `COM` has no special meaning. | help:global--declareglobalnodes, help:labelanodename |
| Hierarchical names | Subcircuit-internal names are mangled with `:` (e.g. `x1:Q1`, waveform `Ie(x1:Q1)`, nodes `x1:n001`). The ternary `?:` grammar was fixed so that mangling colons are not confused with it (CL: XVII 09/11/19). Exact mangling scheme (`X1:...` vs `x1:...`, nested `x1:x2:n`) **UNCERTAIN** (OQ-H1). | help:waveformarithmetic |
| Expression node names | Node names can be expressions (re-supported 24.1.5): e.g. `I1 {CONNECT} 0 2m` where `CONNECT` is a (string) parameter. B-source `V({param})` with string parameter works (24.1.10). | CL:24.1.5, CL:24.1.10, ref:CIRCUIT-ELEMENTS-REFERENCE |
| Numeric param as node name | Behavior when a numeric parameter is used as a node name (implicit number->string conversion; the help leaves the text form of non-integers unspecified) **UNCERTAIN** (OQ-L10). | help:param |
| Case | Node names case-insensitive (case folding). | ref:SPICE-SYNTAX-REFERENCE |

Characters that cannot appear in node names (whitespace, `,`, `(`, `)`, `=`, `;`, `{`, `}`) are not
documented; **UNCERTAIN** (OQ-L11).

## 8. Parameters, flags and strings

- Instance/model parameters: `name=value`, names case-insensitive.
- **Flags**: some instance parameters are flags (present = on), e.g. `off`, `noiseless`, `linear`,
  `asym`, `NoControl`. Since 24.1.0 flags may be assigned values (`flag=0` disables) so they can be
  driven by parameters (CL:24.1.0). ref:CIRCUIT-ELEMENTS-REFERENCE states assigned flag values >= 0.5 mean
  on, < 0.5 off (consistent with Boolean conversion threshold 0.5).
- **String literals**: `"..."`. String parameters: `.param name = "U125D"`. Strings may name models,
  subcircuits (`X1 a b {name}`), table/PWL files, nodes.
- Implicit number->string conversion happens **before** operators: `1 + 3 + "text"` = `"13text"`
  (help:param). The textual form of non-integer numbers is unspecified (OQ-E8).
- String parameter operators: only `+` (concatenation). String functions: `select()`, `table()` (exact
  match lookup).
- `.text` user-defined strings (CL: XVII 10/08/19) predate string `.param`; current status
  **UNCERTAIN** (not documented in help).

## 9. Braces and expression contexts

Since 24.1, parameter substitution and expression evaluation no longer need curly braces (or
apostrophes), except where leaving them out would make the line ambiguous. In practice that means
positional element values, such as a resistor's resistance (help:param). Oracle (OQ-L4):
apostrophes, where used, act like braces.

So:

| Position | Braces required? |
|---|---|
| Positional element value (`R1 a b {2*x}`) | Yes, if it is an expression (a bare identifier `R1 a b x` is **UNCERTAIN**, OQ-L12) |
| Named parameter (`X1 a b sub top=x`, `.param y=2*x`, `Rser=x/2`) | No |
| `.param` right-hand sides | No |
| `.func f(x) {expr}` body | Shown with braces in the docs; braceless form **UNCERTAIN** |
| B-source `V=` / `I=` | No (expression by definition) |
| Positional args of source functions `PULSE({a} {b} ...)` | Presumably yes (positional) |
| Subckt name position in `X` lines | Expression must be in braces and yield a string |
| Node names | Expression must be in braces |

Expressions in braces that involve only parameters are evaluated once, before the simulation starts. Expression language: see `expressions.md`.

## 10. Duplicate definitions and leniency

| Case | Behavior | Source |
|---|---|---|
| Duplicate identical `.model` | Accepted | CL:24.1.2 |
| Duplicate non-identical `.model` in use | Error, unless `.options allow_ambiguous_models` (then warning, keeps going; which one wins is **UNCERTAIN**, OQ-M1) | help:options |
| Duplicate `.func`/`.param`/`.subckt` | Accepted only if from the same location in the same file (e.g. same file included twice) | CL:24.1.2 |
| `.param` redefinition in subckt scope | Allowed; scoping rules in expressions.md | help:func |
| Unknown `.model` parameter | Silent warning (not an error) | CL:24.1.8 |
| Syntax error inside a library subckt that is never instantiated | Silently ignored | CL:24.1.10 |
| MOS model binning with only one model | Silently ignored | CL:24.1.10 |
| `.step` inside `.lib`'ed file | Ignored | CL: XVII 02/05/19 |
| Circuit elements at global scope of a `.lib` file | Ignored (only models/subckts are loaded) | help:lib--includealibrary |

## 11. File inclusion (lexical aspects)

- `.include <filename>` -- textual inclusion; relative paths resolve against the **including file's**
  directory. No extension assumed. Quotes allow spaces: `.include "mypath to\myfile.txt"`.
- `.lib <filename>` -- loads models/subckts only; search order: directory of calling netlist, user
  library dir, user search paths, `%LOCALAPPDATA%\LTspice\lib\cmp`, `...\lib\sub`.
- `.lib "file" <entry>` / `.lib 'file' <entry>` -- loads only section `.lib <entry>` ... `.endl`.
- Path separators: docs use `\`; on macOS (Wine-based) behaviour with `/` **UNCERTAIN** (OQ-L13).

## 12. Summary of quirks to replicate

1. Line 1 always ignored.
2. `M` = milli; `Meg` = mega; `F` = femto; trailing letters ignored (`1Mohm` = 1e-3).
3. `6K34` = 6340 (embedded multiplier as decimal point), always enabled.
4. `0` != `00`; `GND` == `0`; `$G_*` names global.
5. Unicode normalization + case folding + grapheme-cluster parsing; `µ`/`μ` micro; U+2212 minus.
6. Braces optional except positional values; apostrophes also accepted.
7. String params with implicit number->string conversion before `+`.
8. Lenient handling of unused subckts and unknown model params.
