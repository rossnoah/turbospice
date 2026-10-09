# QSPICE netlist dialect, compared with LTspice

Sources, marked on each claim:
- **[help]**: the shipped QSPICE help, read for behaviour and paraphrased.
- **[observed]**: black-box runs of our own probe netlists with QSPICE64 (build Oct 6 2026)
  through `re/scripts/qspice-run`. Probes are in `scratch/qspice-dialect/` (gitignored); the
  probe name is given in brackets, e.g. [observed s1].
- **[observed LT]**: the same probe run on LTspice 26.1.1 via `re/scripts/ltspice-run`.

LTspice behaviour without a tag comes from [../spec/lexical.md](../spec/lexical.md),
[../spec/expressions.md](../spec/expressions.md) and
[../formats/netlist-and-log.md](../formats/netlist-and-log.md). The feature-level overview is in
[features.md](features.md). Clean-room: no QSPICE text or examples are reproduced.

## Most important differences at a glance

| Topic | QSPICE | LTspice |
|---|---|---|
| Encoding | 8-bit, Latin-1/Windows-1252; special device letters are single high bytes | UTF-8 / UTF-16 / Latin-1 auto-detected, Unicode-normalised |
| `^` operator | **power** (same as `**`); XOR is `^^` [help, observed s3] | Boolean **XOR** in params and B-sources |
| `G` / `T` suffixes | 1e9 / 1e12 [observed s1] (help table says 1e12 / 1e15, which is wrong) | 1e9 / 1e12 |
| Exponent + suffix `1e3k` | 1000: suffix ignored [observed s1] | 1e6 [observed LT lt1] |
| Hex/binary integers | `0xff` = 255, `0b111` = 7 [help, observed s1] | not supported |
| Undefined parameter | **warning**, the value silently becomes 0 [observed x2] | fatal error "No such parameter defined" [observed LT lt1] |
| Unknown dot command | silently ignored (`.backanno`, `.foo`) [observed x1] | `.backanno` is a real LTspice directive; how LTspice treats unknown ones is not confirmed |
| Unknown `.option` | warning `Unknown .option: "name"`, run continues [observed s4] | not settled (spec/options.md marks it UNCERTAIN) |
| `.step` | `param NAME` or `temp` only; several dimensions on one line need `param` repeated [observed st_*, sm_*] | also steps sources and model parameters; one dimension per line, max 3 |
| Default inductor | no series R; parallel R = L/(1.59·GMIN) [help, observed e1] | Rser = 1 mΩ |
| `GND` | ground [observed l1] | ground |
| `CHASSIS`, `EARTH` | help calls them ground synonyms, but they were **ordinary floating nodes** in this build [observed l1] | ordinary nodes |
| Comments | `*` and `#` at line start; `;`, `//`, `$` inline [help, observed l1] | `*` line, `;` inline |
| `.lib` file | **global-scope elements inside it are ignored**; only models, params and subckts are taken [help, observed l1] | whole file included |

## 1. File level and encoding

- The first line is a title/comment, even if it looks like an element: `R0 a 0 1k` on line 1
  became the `Title:` [observed x1]. `.end` stops reading; lines after it are ignored
  [help, observed l1].
- Netlists are byte-oriented ("8-bit clean") [help]. The netlister (`QUX -Netlist`) writes the
  special characters as single bytes: `Ø` 0xD8, `¥` 0xA5, `«` 0xAB, `»` 0xBB, `´` 0xB4, `µ`
  0xB5 [observed, from QUX-netlisted schematics of ours]. `Ã` is 0xC3, `£` 0xA3 and `×` 0xD7 in
  Latin-1. `€` has no Latin-1 code; it is presumably 0x80 (Windows-1252) — not confirmed.
- Case-insensitive, including Latin-1 accented upper/lower pairs [help]. Element and node names
  are upper-cased in messages (`device VB`, node `CHASSIS`) and lower-cased in `.qraw` vectors
  (`V(chassis)`) [observed].
- UTF-8 input is not decoded as such. A UTF-8 `µ` (C2 B5) still gave 1e-6, but a UTF-8 Greek
  `μ` (CE BC) gave value 1 plus the warning "Ignoring unknown instance parameter" naming byte
  0xBC. UTF-8 `Ω` after a number was ignored as a tail [observed s2]. The micro sign must be
  0xB5; a Greek capital Mu reads as `M` = milli [help].
- Output encodings: `.qraw` header is UTF-8 ([qraw-format.md](qraw-format.md)). The QPOST
  `.meas`/`.four` text writes `°` as a single 0xB0 byte, i.e. Latin-1 [observed m1].

## 2. Line types and special characters

| Item | QSPICE behaviour | Source |
|---|---|---|
| Device letters | Standard SPICE letters `B C D E F G H I J K L M O Q R S T U V W X Y Z`, plus `Ø` (DLL/user code), `¥` (gates/flops), `Ã` (Gm amp/op-amp), `€` (DAC), `£` (64-pin functions), `×` (transformer). There is no `A` device (LTspice's special-function letter) | [help] |
| `´` (0xB4) in names | The netlister puts it between the device letter and a user name that doesn't start with that letter: `R´load`, `S´Load`, `Ø´X1`. It plays the role of LTspice's prefixed-letter convention (`LT1`) | [observed, QUX netlists] |
| `«…»` (0xAB/0xBB) | Pin groups. Ø-device: inputs, outputs, common (an empty `«»` is allowed). × device: all windings in one group | [help, observed] |
| `´` type suffix on Ø pins | Each pin in a group carries `name´type`. Seen: `´b` (bit/bool), `´c` (int8), `´uc` (uint8), `´i` (int32), `´f` (float), `´d` (double). By analogy with the help's type table, `´s`/`´us` (16-bit), `´ui` (uint32), `´i64`/`´ui64`, and string/byte-pointer kinds (`´str`, `´bytes`) are expected; these have not been confirmed | [observed] / unconfirmed |
| Ø parameters | After the module name come typed user parameters (`int id=1 double ttol=1n float delay=.3m`), then the device's own instance parameters (`VHIGH=`, `REF=`, `ROUT=`, `COUT=`, `VLSB=`, `MAXTIMESTEP=`) | [help, observed] |
| `¥` as a pin | A placeholder for an unused pin on the fixed-pin-count devices (¥: 16 pins, Ã: 16, €: 32, £: 64) | [help, observed] |
| Device type keywords | The keyword names the function. Some are spelled oddly and must be used exactly: Schmitt trigger is `HMITT` (`SCHMITT` gives "Didn't find a model" then a fatal "Unrecognized model"), plus `ULATOR`, `ECODER`, `Φ-DET`, `D-FLOP` | [help, observed y1] |
| Comments | `*` or `#` as the first character makes a comment line. `;`, `//` or `$` start an inline comment. `$` is not a comment inside a `$G_` global net name | [help, observed l1] |
| Continuation | A leading `+` continues the previous line (a resistor value on a `+` line worked). Exception: `.system` lines continue only with a trailing backslash | [observed l1], [help] |
| Ground | `0` and `GND` are ground. `$G_*` names and `.global` nets are global | [help, observed l1] |

## 3. Numbers and suffixes

All values come from probe s1 (`.op` of voltage sources), compared with LTspice where it was run.

| Input | QSPICE | LTspice | Note |
|---|---|---|---|
| `1M` | 1e-3 | 1e-3 | M = milli in both |
| `1MEG`, `1Meg` | 1e6 | 1e6 | |
| `1Meg5` | 1.5e6 | 1.5e6 [observed LT] | embedded multiplier as decimal point |
| `3k4` | 3400 | 3400 | |
| `1kohm`, `10V`, `2.5mV`, `1MHz`, `1x` | 1000, 10, 2.5e-3, 1e-3, 1 | same | letters after the number/suffix are ignored |
| `4F` | 4e-15 | 4e-15 | F = femto |
| `1a` | 1 | 1 [observed LT] | no atto |
| `1mil` | 25.4e-6 | 25.4e-6 | |
| `1G` / `1T` | 1e9 / 1e12 | 1e9 / 1e12 | the help's table says 1e12 / 1e15, which is a documentation error [help vs observed] |
| `1u`, `1µ` (0xB5) | 1e-6 | 1e-6 | |
| `1e3k` | **1000** | **1e6** [observed LT] | QSPICE ignores the suffix after an exponent |
| `0xff`, `0b111` | 255, 7 | not numbers | hex/binary integers; the help says they take no multiplier |
| `10_` | 10 | — | ignored tail [observed s2] |

Units can appear inside expressions too: `1s+1` = 2 and `0.001mho*1000` = 1 [observed s3]. The
netlister and the `.alias` lines use this form (`0.001mho*V(a,0)`). No space is allowed between
a number and its multiplier [help].

## 4. Expressions

| Feature | QSPICE | Source |
|---|---|---|
| Delimiters | Optional. `3*x`, `{x}/1k` and `'x/1k'` all evaluate the same | [help, observed s3] |
| Lists | Inside PWL-style number lists, a spaced expression must be quoted or written without spaces (`+3*V`) | [help] |
| Power | `**` and `^` both mean power (`2^3` = 8) | [help, observed s3] |
| Boolean | `!`, `&&`/`&`, `\|\|`/`\|`, `^^` (XOR), comparisons, `==`, `!=`/`<>`. True means > 0.5. `(1>0)^^(1>0)` = 0 | [help, observed s3] |
| Modulo | `%` (`7%4` = 3) | [help, observed s3] |
| Ternary | `c ? a : b` works (`1 ? 2 : 3` = 2) although the help doesn't list it | [observed s3] |
| Constants | `PI`, `E`, `K` = 1.380649e-23, `Q` = 1.602176487e-19 (older CODATA value), `NAN`. A bare `K` is Boltzmann's constant while `1K` is 1000 | [help, observed s3] |
| Order | A `.param` may refer to one defined later (`y=2*z` before `z=3` gives 6) | [observed s3] |
| `.func` | `.func f(a,b) {a*b+1}` and the brace-free `.func g(a) a*a` both work | [help, observed s3] |
| Function sets | Three different sets: preprocessor (params), B-source (adds `ddt`, `idt`, `delay`, `state`, `abortsim`, `resetwave`, `dlim`/`ulim`), and Laplace (complex math + filter prototypes). The waveform viewer has its own set | [help] |

## 5. Element syntax differences

| Element | QSPICE behaviour | LTspice | Source |
|---|---|---|---|
| V/I with DC and PULSE | DC value used at the bias point, PULSE in transient | same: `.op` gave 3 for `DC 3 PULSE(0 1 …)` [observed LT lt1] | [help, observed e1] |
| Source functions | Accept both `PULSE(...)` and `PULSE ...`; `SIN`/`SINE`. PULSE has an Ncycles 8th field. Extra kinds: `GAUSS`, `IGAUSS`, `CHIRP`, PWL `REPEAT FOR n … ENDREPEAT` and PWL from `.wav`/`.qraw`/text/CSV | LTspice has PULSE Ncycles, PWL repeat and files, but not GAUSS/CHIRP | [help, observed e1] |
| E/G `value=`, `POLY(n)` | accepted (`value={V(a)*3}` = 6, `POLY(1) a 0 1 2` = 5 at V(a)=2) | same | [observed r1, r2] |
| E Laplace | Documented as `E … NC+ NC- gain LAPLACE=…`. The LTspice form with no gain (`E1 b 0 a 0 Laplace=1/(1+s)`) is accepted too | gain-less form | [help, observed r3] |
| B-source | Adds `R=` (Norton unless `THEVENIN`), **`P=`** (constant power), `FREQ=` (AC table), `LAPLACE=` | no `P=` or `FREQ=` | [help] |
| Inductor | No default Rser. Default parallel R is L/(1.59·GMIN): for 1 µH with Rser=1 Ω and 1 A this showed as ≈628 kΩ in parallel at `.op` (V = 0.9999984) | Rser = 1 mΩ default | [help, observed e1] |
| `Rser=` on V, C, L | accepted | same | [observed e1] |
| `.model` with parens | `.model DX D(Is=1e-14 N=1)` accepted | same | [observed e1] |
| `VDMOS` model type | Accepted as a model type, and a **3-terminal** `M1 d g 0 MX` instance ran (the help says all four nodes are needed). Id = Kp/2·(Vgs−Vto)² at Kp=1, Vto=2, Vgs=5 → 4.5 A | LTspice VDMOS is 3-terminal | [help, observed r4] |
| Resistor model | `R1 a b MODEL value` (optional `.model … RES`) | not documented for LTspice resistors | [help] |
| `.tran … startup` | accepted silently | LTspice keyword | [observed r5] |
| `.ac` without sweep keyword | linear | error | [help] |

## 6. Dot commands

### `.options`
- Warned as unknown (run continues): `plotwinsize`, `nomarch`, `startup`, `sstol`, `baudrate`,
  `reject_number_tails`, and nonsense names [observed s4]. The warnings come out in reverse order
  of appearance.
- Accepted silently: `numdgt`, `reltol`, `abstol`, `vntol`, `maxstep`, `method=gear`,
  `gminsteps`, `srcsteps`, `itl6` (alias of srcsteps), `noopiter`, `cshunt`, `trtol`, `measdgt`,
  `fastmath`, `temp`, `tnom`, `savepowers`, `listparam` [observed s4]. `listparam` prints a
  "Parameter Evaluations" block, including `TEMP` and `DEGREESKELVIN`, to the log.
- Both `.option` and `.options` are accepted [observed s4].

### `.step` [observed st_*, sm_*]

| Form | Result |
|---|---|
| `.step param r list 1 2 5` | 3 steps |
| `.step dec param r 1 100 2` | 1, 3.16, 10, 31.6, 100 |
| `.step temp 0 50 25` | 3 steps, the abscissa column is `Temp` |
| two `.step param` lines | nested; the **first** line varies fastest (r=1,2 at s=10, then at s=20) |
| `.step param r 1 2 1 param s 10 20 10` | the same nested 2-D sweep on one line |
| `.step param r 1 3 1 s 10 20 10` | fatal `Trouble parsing` (the help's grammar suggests this works) |
| `.step param r 1 2 1 lin s 10 20 10` | fatal |
| `.step r 1 3 1` (no `param`) | fatal |
| `.step V1 1 3 1` (source) | fatal |

The log prints `k of N steps:  .step r=… s=…` for each step. Each stepped parameter becomes a data
column ([qraw-format.md](qraw-format.md)).

### `.meas` and `.four` [observed m1]
- Run by QPOST after the simulation, not by the simulator. The analysis keyword is optional:
  both `.meas tran vmax max v(out)` and `.meas vmin min v(out)` work.
- Accepted: `find … at=1m`; the abbreviated `.meas a2 v(out) at 2m` (no `find`, no `=`); `when
  v(out)=0 cross=last`; `trig … rise=1 targ … rise=2`; `rms … from … to …`; `deriv … at`; `param
  expr`; `four 1k v(out)` (prints a complex pair); `ave`/`avg`; `pp`.
- Output format: the original statement echoed with a colon, then an indented value. `max`/`min`
  add `(at Time=…)`; `find … at` and `deriv` also print the abscissa. One line per step.
  LTspice instead writes `name: MAX(v(out))=… FROM … TO …` into the `.log`.
- `.four FREQ [NHARM] [NPERIODS] expr…` prints a fundamental line (RMS magnitude, phase, DC),
  a harmonic table normalised to the fundamental, and `THD = x%(y%)`, where y covers all FFT
  bins.

### Include and library [observed l1, help]
- `.inc PATH` inserts the file. Its first line is **not** treated as a title. A relative path is
  resolved from the including file's directory. No extension is assumed. Single, double or no
  quotes are all accepted.
- `.lib PATH [ENTRY]` takes only models, parameters and subcircuits. An element at the file's
  global scope (`Rglob z 0 1`) was **ignored**. `ENTRY` selects a `.lib ENTRY … .endl` section.
  An `.endl` with no name gave the odd warning `Missing entry in .endl <ENTRY> while in scope
  ENT2` but worked.
- Search order: absolute path; current directory; `.libpath` directories (the `.libpath` must
  come first in the file); install directory [help].

### Other directives
| Directive | Behaviour | Source |
|---|---|---|
| `.save` | Patterns with `*`/`?`. `.save V(b) I(R1)` stored only `V(b)`; `I(R1)` became an `.alias` formula | [help, observed x1] |
| `.plot`/`.print`/`.probe` | Viewer hints only; commas separate expressions | [help] |
| `.backanno`, `.foo` | Silently ignored, no warning | [observed x1] |
| `.global`, `$G_` | Global nets | [help] |
| `.if/.else/.endif`, `.display`, `.abscissa`, `.libpath`, `.system`, `.prot/.unprot`, `.bode`, `.net` | QSPICE extensions or variants; see features.md | [help] |
| `.tran` | `.tran TSTOP` or the Berkeley form; the first field is ignored unless it exceeds TSTOP | [help] |

## 7. Error and warning behaviour

| Situation | QSPICE | Source |
|---|---|---|
| Element with a missing value (`R1 a b`) | `Fatal error: R1: missing resistance value.`; header-only `.qraw` | [observed, oracle.md] |
| Unparseable directive | `Fatal error: Trouble parsing "<upper-cased line>"`; no data | [observed st_*] |
| Unknown model name | `Didn't find a model for "X" -- defaults assumed.`; runs with a default device | [observed x1] |
| Unknown type keyword on ¥/£/Ã devices | the missing-model warning above, then `Fatal error: Unrecognized model given for "<dev>"` (sic: the message says "Unrecogized") with the line echoed | [observed y1] |
| Unknown instance parameter | `Warning: Ignoring unknown instance parameter "BOGUS" of device R2.`; ignored | [observed x1] |
| Undefined parameter in a value | **Not an error**: `{nope*2}` was treated as an unknown instance parameter, then `Source V1 has no value, 0 assumed.` | [observed x2] |
| Floating nodes | Lists the suspect nodes, warns `Singular matrix. Check node X`, then tries Gmin stepping and adds a `gshunt` until it solves | [observed l1] |
| Unknown `.option` | warning only | [observed s4] |

## 8. Implications for TurboSpice

- A QSPICE import mode would need: Latin-1/CP1252 decoding with the six device bytes,
  `«»`/`´`/`¥` tokenisation, `^` = power, `0x`/`0b` integers, `#`/`//`/`$` comments, and
  multi-`param` `.step`. Mapping ¥ gates onto our A-devices is plausible; Ø devices cannot be
  supported without a plugin ABI.
- Expect value differences on shared syntax: `1e3k`, the inductor's default damping, noise
  units (V²/Hz), and undefined parameters quietly becoming 0.
- QSPICE netlists can't be fed to LTspice unchanged. Most LTspice netlists run in QSPICE, apart
  from `^`-as-XOR expressions, `.step` of sources or model parameters, `A` devices, and `.lib`
  files that rely on global elements.
