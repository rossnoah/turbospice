# LTspice 26.1.1 Dot Commands — Specification

Scope: every simulator directive ("dot command") documented by LTspice 26.1.1, written as an implementation spec for turbo-spice.

Source abbreviations used below:
- `LTspice Help: <page>`: a page of the LTspice 26.1.1 Help. This is the **primary** source.
- `LTspice assistant reference: <page>`: ADI "AI reference" pages. **Secondary**. Where it conflicts with the Help, the Help wins and the conflict is noted.
- `changelog`: `re/docs/spec/changelog-notes.md`, plus the LTspice program changelog where quoted.

Notation (from LTspice Help: generalstructureandconventions): `<x>` is a required field, `[x]` is optional, `a|b` are alternatives. `<string expression>` means an expression in curly braces that yields a string.

Items marked **UNCERTAIN:** are not settled by the documentation and need empirical testing against LTspice.

---

## 0. General rules for all dot commands

Sources: LTspice Help: dotcommands, LTspice Help: generalstructureandconventions, LTspice assistant reference: SCHEMATIC-REFERENCE, LTspice assistant reference: SPICE-SYNTAX-REFERENCE.

- A line whose first non-blank character is `.` is a directive. Case is ignored (Unicode case folding). `+` at the start of a line continues the previous line (the `+` is removed). `*` at line start is a comment; `;` starts a comment mid-line.
- The first line of a netlist is a title/comment. Line order between title and `.end` is irrelevant (with the in-block ordering exceptions noted for `.machine` and `.meas` dependencies).
- **Analyses**: there are seven analysis types: `.ac`, `.dc`, `.noise`, `.op`, `.tf`, `.tran`, `.fra`. Each simulation runs exactly one of them (LTspice Help: dotcommands). LTspice assistant reference: SCHEMATIC-REFERENCE: a schematic with no analysis directive will not simulate; only one analysis should be active (others commented out with `;`).
  - UNCERTAIN: behavior when two analysis directives are present in a netlist (error vs. last-wins vs. first-wins).
- Since 24.1, parameter substitution generally does not require `{}` or `'...'` except where omission would be syntactically ambiguous (LTspice Help: param--user-definedparameters). This applies to dot-command arguments that accept expressions.
- Directive name abbreviations explicitly documented: `.meas` for `.measure`, `.mach`/`.endmach` for `.machine`/`.endmachine`, `.inc` (used in LTspice Help: mosfetmodels) for `.include`, `.option` / `.options` (both forms appear in help text and changelog).
  - UNCERTAIN: general prefix-abbreviation rules (e.g. whether `.opt`, `.para`, `.subc` are accepted).
- The help index lists the following documented dot commands: `.ac .backanno .dc .end .ends .four .fra .func .global .ic .include .keepnode .lib .loadbias .loadstate .machine .measure .model .net .nodeset .noise .op .options .param .save .savebias .savestate .step .subckt .temp .tf .tran .wave` (LTspice Help: dotcommands). Additional block keywords: `.endl` (inside `.lib` files), `.state .rule .output .endmachine` (inside `.machine`). `.text` exists per changelog only.
- Not documented anywhere in the sources: `.mc`, `.ferret`, `.print`, `.plot`, `.width`, `.sens`, `.disto`, `.pz`, `.alter`, `.data`, `.if/.else`. They are out of scope unless empirically found. (Note: `.data` appears in LTspice Help: savedefaults only as a file name, not a directive.)
- Note on doc defects: LTspice Help: dotcommands links ".STEP" to the `.ac` page (link bug); help index titles the keepnode page ".KEEP" while the page title is ".KEEPNODE".

---

## 1. Analysis commands

### 1.1 `.ac` — Small-signal AC analysis
Sources: LTspice Help: ac--performansmallsignalacanalys, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: SCHEMATIC-REFERENCE.

Syntax (three forms):
```
.ac <oct|dec|lin> <Nsteps> <StartFreq> <EndFreq>
.ac list <FirstFreq> [<NextFreq> [<NextFreq> ...]]
.ac file=<Filename>
```
| Keyword | Meaning of Nsteps |
|---|---|
| oct | number of steps per octave |
| dec | number of steps per decade |
| lin | total number of linearly spaced steps between StartFreq and EndFreq |

Semantics:
1. Find the DC operating point (subject to `.ic`, `.nodeset`, device `ic=`; see §5).
2. Linearize all nonlinear devices at that point.
3. Using independent voltage/current sources as drivers (only sources declaring an `AC <mag> [phase]` amplitude excite the circuit — LTspice assistant reference: SCHEMATIC-REFERENCE), solve the complex linear system at each frequency.
- `list` may contain a single entry (useful with `.step` to plot complex data vs a stepped parameter). Note: this is a frequency list; the `.step` at-least-two-steps rule does not apply here.
- `file=`: frequencies read from a file. The file may contain comments like a netlist; numbers separated by whitespace and/or commas, e.g. `1µHz, 1k` / `100` / `1e3 1meg`. Engineering suffixes and trailing unit letters are accepted (example shows `1µHz`).
- Output data is complex. The `.net` directive (§4.4) piggybacks on `.ac`.
- UNCERTAIN: exact frequency-point generation for `oct`/`dec` (whether EndFreq is always included; rounding of points-per-decade grid; whether points are anchored at StartFreq or at decade boundaries). `lin` with Nsteps: whether Nsteps counts points or intervals (the help calls it the total number of evenly spaced steps).
- UNCERTAIN: resolution of relative paths in `file=` (presumably netlist directory as for `.include`).

### 1.2 `.dc` — DC source sweep
Sources: LTspice Help: dc--performadcsourcesweepanalysi, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: TROUBLESHOOTING-GUIDE.

Syntax:
```
.dc <sweep1> [<sweep2> [<sweep3>]]
```
each `<sweepN>` is one of:
```
[<oct|dec|lin>] <srcnam> <start> <stop> <incr>
<srcnam> list <value1> [<value2> [<value3> [...]]]
<srcnam> file=<Filename>
```
| Keyword | incr meaning |
|---|---|
| oct | number of steps per octave |
| dec | number of steps per decade |
| lin (default) | step size |

- `<srcnam>` must be an independent voltage or current source (Help). LTspice assistant reference: TROUBLESHOOTING-GUIDE additionally says `temp` can be swept and that `.dc` has **no** `param` or model-parameter form (use `.step` for those). UNCERTAIN: `temp` as a `.dc` sweep item (not in the Help).
- Nesting: up to three sweeps on one line. As in standard SPICE, sweep1 is the innermost (fastest) loop. Example from help: `.dc Vds 3.5 0 -0.05 Vgs 0 3.5 0.5` (Vds swept inner, downward with negative increment; Vgs outer). UNCERTAIN: inner/outer ordering is inferred from SPICE convention and the characteristic-curve example; confirm.
- Negative increments with start > stop are allowed (example above).
- `.ic` and device `ic=` initial conditions are **ignored** for `.dc` (LTspice Help: ic--setinitialconditions, ccapacitor.md, linductor.md).
- `file=`: same file format as `.ac file=`.
- Errors (LTspice assistant reference: TROUBLESHOOTING-GUIDE; reported before simulating, run abandoned, no .raw written):
  | Message | Cause |
  |---|---|
  | `This sweep spec results in only one point.` | single `list` value, or start == stop |
  | `Only duplicate values listed.` | all list values identical |
  | `Increment must not be zero.` | zero increment |
  | `Expected list of expressions/numbers here.` | `list` with no values |
  | `DC sweep source must be an independent source.` | e.g. `.dc R1 1k 3k 1k` |
  | `Expected expression or literal here.` | `param`/model form, or `oct|dec|lin` after source name |
  | `syntax error` | more than 3 nested sweeps |
  Note: the `.dc list` error text says "expressions/numbers", hinting `.dc list` may accept expressions whereas `.step list` does not (UNCERTAIN).
- Changelog XVII 02/07/19 fixed a bug in how .dc sweep solutions were reported (no spec impact).
- UNCERTAIN: whether the endpoint `stop` is included when `(stop-start)/incr` is not an integer; floating-point tolerance on endpoint inclusion.

### 1.3 `.noise` — Noise analysis
Sources: LTspice Help: noise--performanoiseanalysis, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: MEAS-REFERENCE.

Syntax:
```
.noise V(<out>[,<ref>]) <src> <oct|dec|lin> <Nsteps> <StartFreq> <EndFreq>
.noise V(<out>[,<ref>]) <src> list <FirstFreq> [<NextFreq> ...]
.noise V(<out>[,<ref>]) <src> file=<Filename>
```
- Frequency stepping identical to `.ac` (Nsteps semantics, list, file format).
- `V(<out>[,<ref>])`: output node, optionally differential `V(n1,n2)`.
- `<src>`: independent source to which input noise is referred; treated as the noiseless input signal.
- Computes Johnson (thermal), shot and flicker noise. Output is spectral density per root Hz.
- Output traces:
  - `V(onoise)`: output noise spectral voltage density.
  - `V(inoise)`: input-referred noise voltage density if `<src>` is a voltage source; if `<src>` is a current source, the trace `inoise` is input-referred current noise. UNCERTAIN: exact trace name in the current-source case (`inoise` vs `I(inoise)`).
  - Per-component contributions referenced to the output (the assistant reference shows they are named `V(<instname>)`, e.g. `V(R1)`).
  - `gain` trace: divide contributions by it to refer them to the input.
- `.meas NOISE` with AVG/RMS/INTEG integrates in quadrature (§3.1).
- `.keepnode` matters mainly for `.noise` (§6.6).

### 1.4 `.op` — DC operating point
Sources: LTspice Help: op--findthedcoperatingpoint, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE.

Syntax: `.op` (no arguments).
- Capacitors open, inductors shorted. Results shown in a dialog (GUI); status bar shows OP values on hover.
- Operating-point strategy, tried in order (each can be disabled):
  | Method | Disable with |
  |---|---|
  | Direct Newton iteration | `.options noopiter` |
  | Adaptive gmin stepping | `.options gminsteps=0` |
  | Adaptive source stepping | `.options srcsteps=0` (alias `itl6=0`) |
  | Pseudo transient | `.options ptrantau=0` |
- `.options logopinfo` adds semiconductor OP info to the log.
- `.ic` conditions act as constraints for the OP (LTspice Help: ic--setinitialconditions).
- Changelog XVII: `smallsig()` B-source function returns 1 if `.ac`/`.noise` follows the `.op`.

### 1.5 `.tf` — DC small-signal transfer function
Sources: LTspice Help: tf--findthedcsmall-signaltransfe.

Syntax:
```
.tf V(<node>[,<ref>]) <source>
.tf I(<voltage source>) <source>
```
Examples: `.TF V(out) Vin`, `.TF V(5,3) Vin`, `.TF I(Vload) Vin`.
- Finds DC small-signal transfer function of a node voltage or a voltage-source branch current with respect to small variations of independent source `<source>`.
- UNCERTAIN: the output quantities (SPICE convention: transfer function, input impedance at `<source>`, output impedance) and their names in the log/raw file are not documented.

### 1.6 `.tran` — Nonlinear transient analysis
Sources: LTspice Help: tran--doanonlineartransientanaly, LTspice Help: transientanalysisoptions, LTspice Help: uic, LTspice Help: steady, LTspice Help: nodiscard, LTspice Help: startup, LTspice Help: step, LTspice Help: efficiencycalculation, LTspice Help: efficiencyreport, LTspice Help: convergence, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, changelog (24.1.0, 26.0.0, 26.0.2).

Syntax (the Help 26.1.1):
```
.tran <Tstep> <Tstop> [Tstart [dTmax]] [modifiers] [loadstate[=<filename>]] [savestate[=<filename>]] [savestatetime=<time>]
.tran <Tstop> [modifiers] [loadstate[=<filename>]] [savestate[=<filename>]] [savestatetime=<time>]
```
Positional parameters:
| Param | Default | Meaning |
|---|---|---|
| Tstep | 0 / omitted | Plotting increment and initial step-size guess. Matters little because of waveform compression; may be omitted or 0. |
| Tstop | required | Duration of simulation. |
| Tstart | 0 | Simulation always starts at t=0; data between 0 and Tstart is not saved. |
| dTmax | (see `.options maxstep`) | Maximum internal time step. |
- Rule: giving Tstart or dTmax requires Tstep as well (i.e. the one-number form is `Tstop` alone; with 2+ numbers the first is Tstep).
- One-number form: `.tran 5u` means Tstop=5u.
- Default max step when no dTmax and no `.options maxstep`: LTspice Help: convergence and the assistant reference say `Tstop/1024`; options table says maxstep default "Infin." See options.md. UNCERTAIN.

Modifiers (LTspice Help: transientanalysisoptions; order-free keywords after the numbers):
| Modifier | Meaning |
|---|---|
| `UIC` | Skip the DC operating point solution; use user-specified initial conditions (device `ic=`, `.ic`). Unspecified node voltages taken as zero. Highly discouraged; not a workaround for OP convergence. |
| `steady` | Stop the simulation when steady state has been reached (detected by SMPS macromodels). Required for efficiency report. Tuned via `.options sstol`, `ststdelay`, `ststclocks`. |
| `nodiscard` | Do not delete the part of the transient before steady state is reached (used with `steady`/`step`). |
| `startup` | Solve the initial OP with independent sources off, then ramp **top-level** independent V and I sources from zero during the first 20 µs. Sources inside subcircuits are not ramped. `.ic` conditions are applied during the initial OP. |
| `step` | Compute the step response with a current-source load having a list of step currents (procedure below). |
| `convreport` | Add a convergence-difficulty report (device and node scores) to the log. Slows simulation. Equivalent to `.options debugtran`. Added to `.tran` line in 26.0.0. |
| `loadstate[=<file>]` | Restore state from a state file (26.0.0). Equivalent to `.loadstate`. |
| `savestate[=<file>]` | Save complete simulator state (26.0.0). Equivalent to `.savestate`. |
| `savestatetime=<time>` | Time at which `savestate` writes the state file; if absent, the final state is saved at completion or user cancel. |

State file defaults (the Help/tran, loadstate.md, savestate.md, changelog 26.0.2):
- No filename: same base name as the schematic with extension `.state`. Existing file is overwritten.
- `loadstate` with no filename and no default file found: simulation starts at t=0 with a warning (26.0.2).
- UNCERTAIN: whether filenames after `loadstate=`/`savestate=` must be quoted on the `.tran` line (the standalone `.loadstate`/`.savestate` require quotes).

`step` modifier procedure (LTspice Help: step):
1. Compute to steady state and discard history unless `nodiscard`.
2. Ramp the step load (current source) to the next value in its list of currents at 20 A/µs.
3. Compute to steady state.
4. Move to the next value or quit if none.
- UNCERTAIN: how the list of step currents is specified on the current source (not documented in the sources reviewed; see elements spec / icurrentsource).

`steady` and efficiency (LTspice Help: steady, efficiencycalculation.md, efficiencyreport.md):
- Steady-state detection is implemented inside SMPS macromodels (typically error-amp output current averaged over a clock cycle approaching zero; fraction of peak treated as zero = `sstol`). Without such a model it does not work.
- After detection, at a clock edge the energy in each reactance is recorded, then the simulation runs `ststclocks` (default 10) more clock cycles integrating dissipation in every device; at the last clock edge the reactance energy is recorded again and simulation stops.
- Efficiency report requires exactly one voltage source (input) and exactly one current source (load), or a resistor named `Rload` as the load. Efficiency = Pout/Pin adjusted for change in stored reactance energy.
- GUI: Simulate > Efficiency Calculation > Mark Start / Mark End (manual limits; Mark Start clears waveform history).
- Changelog XVII 03/22/21: steady-state analysis start is user-controllable (`ststdelay`).

Other notes:
- Integration method default: trapezoidal since 24.1.0 (was modified trap) — see options.md `method`.
- Interactive: pressing `0` during a transient discards past data and re-triggers time display to t=0 (LTspice Help: memoryproblems) — GUI-only.
- `.four`, `.wave`, `.savebias time=`, `.meas TRAN` operate on transient data.

### 1.7 `.fra` — Time-domain frequency response analysis
Sources: LTspice Help: dotfra, LTspice Help: fra_device, LTspice Help: howtogetabodeplotfromasmps, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: TROUBLESHOOTING-GUIDE.

Syntax:
```
.fra [Tstart=<val>] [dTmax=<val>] [Tstep=<val>] [Tstop=<val>] [uic] [startup] [convreport] [loadstate[=<filename>]] [savestate[=<filename>]] [savestatetime=<time>]
```
- All parameters optional, keyword-specified (`name=value`), any order. Minimal form: `.fra`.
- Requires at least one FRA device instance (prefix `@`); the frequency sweep, stimulus amplitude, delay, settling and averaging are parameters of the `@` device, not of `.fra`. Optional FRA probes (prefix `&`).
- `Tstart`: data before Tstart not saved; simulation still starts at t=0.
- `Tstop`: optional early termination; if absent the analysis stops automatically when all FRA devices finish.
- `dTmax`: maximum time step. `Tstep`: plot increment / initial step guess (help text calls it "dTstep" in one bullet — same parameter).
- `uic`, `startup`, `convreport`: as for `.tran`. (`convreport` is listed in the help bullet text but not in the syntax line.)
- State save/load keywords as for `.tran`; `.loadstate` also supports FRA (LTspice Help: loadstate).
- Output: the `.raw` is a transient dataset (`Transient Analysis`, x = time); Bode results in `<circuit>.fra_<fra_instance_name>.raw` (LTspice assistant reference: TROUBLESHOOTING-GUIDE). FRA plot settings file `.fra_*.plt` (changelog 26.0.2).
- `.meas TRAN` statements work on FRA runs; `.meas AC` statements are **silently discarded** (no result, no warning) (LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE).
- UNCERTAIN: whether `steady`, `nodiscard`, `step` modifiers are accepted on `.fra`.

---

## 2. Sweeps and repetition

### 2.1 `.step` — Parameter sweeps
Sources: LTspice Help: step--parametersweeps, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: TROUBLESHOOTING-GUIDE, changelog (XVII 05/16/18, 02/05/19).

Syntax:
```
.step [<oct|dec|lin>] <item> <start> <end> <incr>
.step <item> list <value1> [<value2> [<value3> ...]]
.step <item> file=<filename>
```
| Keyword | incr meaning |
|---|---|
| oct | number of steps per octave |
| dec | number of steps per decade |
| lin (default) | step size |

`<item>` forms:
| Item | Syntax | Example |
|---|---|---|
| Independent source | `<Vname>` / `<Iname>` | `.step I1 10u 100u 10u` |
| Global parameter | `param <name>` | `.step param RLOAD list 5 10 15` |
| Model parameter | `<modeltype> <modelname>(<param>)` | `.step NPN 2N2222(VAF) 50 100 25` |
| Temperature | `temp` | `.step temp -55 125 10` |

Semantics:
- The analysis is repeated for each value.
- Multiple `.step` directives nest; up to **three** levels deep (the help attributes the limit to the waveform viewer, not the simulator).
- The values of the first `.step` dimension are run in increasing order, for the waveform viewer's sake (the Help; changelog XVII 05/16/18). E.g. `.step param x 10 1 -1` or `list 3 1 2` is executed in increasing order. UNCERTAIN: which `.step` line is "first" (textual order?), and whether non-first dimensions are left in given order.
- UNCERTAIN: nesting order — which `.step` line is the outer vs inner loop, and the step numbering in the log / `.db` Steps table.
- `.step` statements inside `.lib`'ed files are ignored (changelog XVII 02/05/19).
- `oct|dec|lin` must precede the item.
- Example `.step oct v1 1 20 5` = 5 points per octave from 1 to 20.
- `.temp T1 T2 ...` is equivalent to `.step temp list T1 T2 ...` (§2.2).
- A `.step` produces `.meas` result tables per step (§3.1) and multiple plots ("runs") in the raw file.

Additional rules from the assistant reference (secondary; consistent with the Help, not stated there):
- At least two steps are required; otherwise the run is abandoned before simulating (no .raw):
  | Message | Cause |
  |---|---|
  | `This results in only one step.` | single list value, or start == end |
  | `Only duplicate values listed.` | all list values identical |
  | `Increment must not be zero.` | zero increment |
  | `Expected list numbers here.` | `list` with no values or with `{}` expressions |
  | `Expected "(" here.` | missing `param` keyword (`.step Rx 1k 3k 1k` is parsed as a model-type item expecting `name(`) |
  | `Expected number here.` | `oct|dec|lin` placed after the item |
  Error format: `<path>(<line>): <message>` then the directive line, then a caret underline.
- `list` and `file=` values are plain numbers (suffixes and scientific notation fine, `{}` expressions not allowed). `file=` list may be newline- or whitespace-separated (help: whitespace or commas; comments allowed).
- `dec`/`oct` third argument is points per decade/octave.
- UNCERTAIN: endpoint inclusion rules for lin/oct/dec and floating-point tolerance; whether `start`/`end`/`incr` may be expressions (contrast with `list`).
- UNCERTAIN: whether stepping a source name that is also a param, or stepping a parameter defined in a subcircuit, is allowed. The help speaks of global parameters.
- GUI: right-clicking `.step temp ...` opens the step editor (changelog 24.0.x) — GUI only.

### 2.2 `.temp` — Temperature sweep (archaic)
Sources: LTspice Help: temp--temperaturesweeps, LTspice assistant reference: TROUBLESHOOTING-GUIDE.

Syntax: `.temp <T1> [<T2> ...]` (degrees C).
- Equivalent to `.step temp list <T1> <T2> ...`.
- LTspice assistant reference: TROUBLESHOOTING-GUIDE recommends `.temp` for running once at a non-default temperature, implying a single value is accepted by `.temp` even though a one-value `.step` is rejected. UNCERTAIN: single-value `.temp` (probably sets the circuit temperature without a sweep).
- Related: `.options temp=` sets the default instance temperature; `temp` is a reserved parameter name at top level (current temperature in °C).

---

## 3. Measurement and output

### 3.1 `.meas` / `.measure` — User-defined measurements
Sources: LTspice Help: measure--evaluateuser-definedele (primary), LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: MEAS-REFERENCE, LTspice assistant reference: MEASURE-DATABASE-REFERENCE, LTspice assistant reference: SCHEMATIC-REFERENCE, changelog 24.1.9.

#### 3.1.1 General
- Name: `.MEAS` or `.MEASURE`.
- Optional analysis selector right after the keyword: `AC | DC | OP | TRAN | TF | NOISE` (Help). The statement only applies to that analysis type. (the assistant reference lists only TRAN|AC|DC|NOISE; the Help wins.) UNCERTAIN: behavior when omitted (applies to whatever analysis ran, presumably).
- `<name>` is required; becomes a parameter usable in later `.meas` expressions (e.g. `PARAM`, `TRIG ... =tmp/sqrt(2)`). Names are case-insensitive; the log and DB print them lower-case (casefolded) — the assistant reference outputs show `voltage_amplitude_1khz` for `voltage_amplitude_1kHz`.
- Evaluated in **post-processing** after the simulation completes, on the saved (possibly compressed) waveform data. Accuracy limited by compression (`.options plotwinsize=0` disables compression).
- Dependency: one measurement may reference results of others. UNCERTAIN: whether evaluation is in textual order or dependency order (the help examples always define before use).
- Expressions in `.meas` use waveform-viewer expression semantics: `V(n)`, `V(a,b)`, `I(dev)`, `Ix(dev)`, functions `mag() ph() re() im() db()`, etc. (see expressions spec). For AC, data are complex.
- With `.step`, each `.meas` is executed per step and results printed as tables (§3.1.6).
- "File > Execute .MEAS Script" (GUI) re-runs `.meas` statements against an existing dataset; the script may be an ordinary netlist — everything but `.meas` lines is ignored (the assistant reference).
- In FRA circuits `.meas AC` is silently discarded (§1.7).
- Syntax errors in `.meas` are only detected at the end of a run (LTspice assistant reference: SCHEMATIC-REFERENCE).

#### 3.1.2 Point measurements (single abscissa point)
the Help grammar:
```
.MEAS[URE] [AC|DC|OP|TRAN|TF|NOISE] <name>
+ [<FIND|DERIV|PARAM> <expr>]
+ [WHEN <expr> | AT=<expr>]
+ [TD=<val1>] [<RISE|FALL|CROSS>=[<count1>|LAST]]
```
Forms:
| Form | Result |
|---|---|
| `FIND <expr> AT=<x>` | value of expr at abscissa x (interpolated) |
| `FIND <expr> WHEN <lhs>=<rhs> [TD=] [RISE|FALL|CROSS=n|LAST]` | value of expr at the n-th time the condition is met |
| `WHEN <lhs>=<rhs> [TD=] [RISE|FALL|CROSS=]` (no FIND) | abscissa value at which the condition is met |
| `DERIV <expr> AT=<x>` / `DERIV <expr> WHEN ...` | derivative of expr w.r.t. the abscissa at that point. UNCERTAIN: DERIV semantics only implied by grammar (no help example). |
| `PARAM <expr>` | evaluate expression of other `.meas` results / `.param`s. Simulation data it refers to (e.g. V(3)) is read at the last simulated point. |

Details:
- `AT=<x>`: the assistant reference examples also use `AT <x>` without `=` (e.g. `FIND V(out) AT 1kHz`). Both should be accepted. Unit-letter suffixes allowed (`1kHz`).
- `WHEN <lhs>=<rhs>`: the condition is satisfied when `lhs-rhs` **passes through** zero (a crossing), not mere equality. Interpolate the abscissa between the bracketing samples.
- `RISE=n`: n-th crossing where lhs is increasing w.r.t. rhs. `FALL=n`: decreasing. `CROSS=n`: either direction. `=LAST`: last such crossing. Default when none given: the first crossing (as `CROSS=1`).
- `TD=<val>`: do not start counting crossings until the abscissa has reached `val`.
- AC: conditions on complex data use only the real part: `mag(V(out))=tmp/sqrt(2)` is `Re(mag(V(out)))=Re(tmp/sqrt(2))`.
- Example from help: `.MEAS TRAN res5 FIND V(out) WHEN V(x)=3*V(y) cross=3 TD=1m`.

#### 3.1.3 Range measurements (interval)
the Help grammar:
```
.MEAS [AC|DC|OP|TRAN|TF|NOISE] <name>
+ [<AVG|MAX|MIN|PP|RMS|INTEG> <expr>]
+ [TRIG <lhs1> [[VAL]=]<rhs1>] [TD=<val1>] [<RISE|FALL|CROSS>=<count1>]
+ [TARG <lhs2> [[VAL]=]<rhs2>] [TD=<val2>] [<RISE|FALL|CROSS>=<count2>]
```
| Op | Over interval |
|---|---|
| AVG | average of expr (integral / interval width) |
| MAX | maximum |
| MIN | minimum |
| PP | peak-to-peak (max - min) |
| RMS | root mean square |
| INTEG | integral of expr w.r.t. abscissa |
- Interval start: TRIG point (default: start of simulation data). Interval end: TARG point (default: end of data). If TRIG, TARG and WHEN are all omitted, operate over the entire data range.
- `TRIG <lhs> VAL=<rhs>` or `TRIG <lhs>=<rhs>`: both spellings valid (`[[VAL]=]`). Help example: `TRIG V(NS05) VAL=1.5 TD=1.1u FALL=1`.
- TRIG/TARG each have their own TD and RISE/FALL/CROSS (count may be `LAST`; help example `fall=last` on TARG).
- **No operation keyword** with TRIG/TARG: result is the abscissa distance TARG - TRIG (e.g. rise time, bandwidth). Example: `.MEAS AC BW trig mag(V(out))=tmp/sqrt(2) rise=1 targ mag(V(out))=tmp/sqrt(2) fall=last`.
- `FROM <x1> TO <x2>`: not in the the Help grammar, but used in the assistant reference examples (`INTEG V(onoise) FROM 10 TO 100k`, `PP V(out) FROM 0 TO 100u`) and in the log output of every range measurement (`... FROM 10 TO 100000`). Implement `FROM`/`TO` (optionally `FROM=`/`TO=`, UNCERTAIN) as fixed interval bounds. UNCERTAIN: interaction of FROM/TO with TRIG/TARG when both given.
- NOISE analysis: AVG and RMS both give the RMS noise (integrated in quadrature over frequency), INTEG gives the integrated total noise: `INTEG V(onoise)` = sqrt(∫ V(onoise)^2 df) (the assistant reference example: kT/C noise ~161 nV for an RC). UNCERTAIN: exact AVG definition for noise (the help says AVG and RMS give the same RMS noise).
- AC: range measurement results are complex. UNCERTAIN: how MAX/MIN of complex data are defined (the assistant reference shows `MAX mag(V(out))` reported as `(-0.000111dB,0°)`, i.e. magnitude of a real-valued expression).
- UNCERTAIN: AVG/RMS/INTEG integration rule (trapezoidal on the stored points is expected), and handling of interval endpoints that fall between samples (interpolation).

#### 3.1.4 Result formatting in the `.log`
Help: output goes to the `.log` (View > SPICE Error Log / SPICE Output Log). Formats observed in LTspice assistant reference: MEAS-REFERENCE (non-stepped):
| Kind | Format example |
|---|---|
| FIND ... AT (real) | `noise_1hz: V(onoise) =1.28741728389e-08 at 1` |
| FIND ... AT (AC, default bode) | `voltage_amplitude_1khz: V(out) =(-3.00607194349dB,-44.9720966632°) at 1000` |
| FIND (polar) | `amplitude_1khz: V(out) =(0.707451061927,-44.9720966632°) at 1000` |
| FIND (cartesian) | `amplitude_1khz: V(out) =(0.500487005022,-0.499999762826) at 1000` |
| WHEN (no FIND) | `cutoff_freq: mag(V(out)) =1/sqrt(2) AT 1000.97471156` (lhs and rhs echoed as typed; uppercase `AT`) |
| range op | `vout_max: MAX(mag(V(out)))=(-0.000111442946874dB,0°) FROM 10 TO 100000` ; `integrated_noise: INTEG(V(onoise) )=1.60413860951e-07 FROM 10 TO 100000` |
| PARAM | `rolloff: {gain_100kHz/gain_10kHz}=(-19.957137537dB,0°)` ; `ratio_1khz_to_10khz: {noise_1kHz/noise_10kHz}=9.95077374649` |
- Name printed lowercased; expression text echoed as written.
- Numbers printed with ~12 significant digits in these examples (despite `measdgt` default 6 in the options table; see options.md).
- AC results are always complex, even for `mag()`/`ph()`/`re()`/`im()` expressions; `meascplxfmt` controls display: `bode` (default) `(<dB>dB,<deg>°)`, `polar` `(<mag>,<deg>°)`, `cartesian` `(<re>,<im>)`. A real negative value in bode/polar shows phase 180° (e.g. `ph(V(out))` = -44.97 printed as `(44.97,180°)` in polar or `(33.0588627093dB,180°)` in bode).
- `°` is U+00B0; one example shows mojibake `Â°`, indicating the log is UTF-8 (or Latin-1 confusion). UNCERTAIN: exact log encoding (LTspice logs historically UTF-16LE on Windows).
- Spacing quirks: FIND outputs have a space before `=` (`V(out) =`); WHEN outputs echo the source text including spaces (`mag(V(out))=1/sqrt(2)  AT` with two spaces in some lines); INTEG output shows `INTEG(V(onoise) )` with a space. Changelog XVII 03/13/19 "Removed some extraneous characters from .meas output". UNCERTAIN: exact whitespace rules — derive empirically.
- Failure: UNCERTAIN: log text when a condition is never met (SPICE convention `<name>: FAIL` / "Measurement failed"); DB stores Success=0.
- The `PARAM` example in the assistant reference uses `PARAM {expr}`; curly braces allowed and echoed.

#### 3.1.5 Stepped output
With `.step`, each measurement prints a table:
```
Measurement: noise_1hz
  step	V(onoise) 	at
     1	4.07137212832e-09	1
     2	9.1037559713e-09	1
     3	1.28741728389e-08	1
```
- Header `Measurement: <name>`; column headers tab-separated: `step`, the expression (e.g. `V(onoise) `, `INTEG(V(onoise))`, or for PARAM the expression text, e.g. `Rval`), then `at` or `FROM	TO` columns as applicable.
- GUI: right-click in log > "Plot .step'ed .meas data".

#### 3.1.6 SQLite `.db` output (24.1.9+)
Sources: the Help/measure (four tables), LTspice assistant reference: MEASURE-DATABASE-REFERENCE (five tables incl. `schema`).
- File: `<basename>.db` next to the schematic/netlist. Written whenever `.meas` statements exist.
- Tables:
  - `schema(version TEXT)` e.g. "1.0" (the assistant reference only).
  - `Parameters(Key INTEGER PK, Name TEXT)` — `.step` items, name casefolded.
  - `Steps(Step INTEGER, Key INTEGER, Value REAL)` — 1-based step number, PK (Step,Key), FK Key->Parameters.
  - `Measurements(ID INTEGER PK, Name TEXT, Expression TEXT, Type INTEGER, Complex INTEGER, Format INTEGER, Digits INTEGER)`; Type: 0 PARAM, 1 point FIND, 2 range, 3 WHEN; Complex 0/1; Format 1 polar, 2 cartesian, 3 bode; Digits unused.
  - `Results(ID, Step, Re, Im, FROM, TO, AT, Success)` — no `Value` column. WHEN-only result in `AT`; FIND/range/PARAM in `Re`(+`Im` if complex); range bounds in FROM/TO; TRIG/TARG distance in `Re`; Success 0/1.
- Parameters and Steps empty when nothing is stepped. UNCERTAIN: what `Step` value Results rows use when there is no `.step` (likely 1 or 0); classification of DERIV and TRIG/TARG-only into Type values.

### 3.2 `.four` — Fourier component after `.tran`
Sources: LTspice Help: four--computeafouriercomponent, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice Help: compression.

Syntax: `.four <frequency> [Nharmonics] [Nperiods] <data trace1> [<data trace2> ...]`
| Param | Default | Meaning |
|---|---|---|
| frequency | required | fundamental |
| Nharmonics | 9 | number of harmonics (integer) |
| Nperiods | 1 (last period) | number of periods ending at Tend to analyze; `-1` = entire simulation data range. Only recognized if Nharmonics is given. |
- Output printed to the `.log`.
- Window: from Tend back one period (or Nperiods periods).
- Quirk: a zero-phase sine fundamental is reported with a phase of 90°, because phases are measured against cosine terms of the Fourier series. Oracle (answers.md): phase is atan2 of the sine and cosine coefficients.
- Compression should be disabled for `.four` (LTspice Help: compression).
- UNCERTAIN: log output format (columns, THD line), interpolation onto a uniform grid (SPICE2 uses 200 points per period?), and how integer vs trace arguments are disambiguated (a trace arg starts with `V(`/`I(`).

### 3.3 `.save` — Limit saved data
Sources: LTspice Help: save--limitthequantityofsaveddat, LTspice Help: savedefaults, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, LTspice assistant reference: TROUBLESHOOTING-GUIDE.

Syntax: `.save V(out) [V(in) [I(L1) [I(S2)]]]` (any number of traces).
- If any `.save` is present, only the listed quantities are written to the .raw. UNCERTAIN: whether multiple `.save` lines accumulate (expected yes) and whether the independent variable and `.meas`-needed traces are always kept.
- `I(Q2)` saves all terminal currents of a multi-terminal device (base, collector, emitter); `Ic(Q2)` saves a single terminal current.
- Wildcards: `*` and `?` match data-trace names. `.save V(*) Id(*)` saves all voltages and all drain currents.
- Hierarchy separator `:` — `.save V(x23:*)` saves every voltage within instance x23; `V(x23:node1)`.
- `.meas` operates on saved data, so unsaved traces are unavailable to `.meas`. UNCERTAIN.
- GUI "Save Defaults" (applied when no `.save` is given): Save Device Currents; Save Subcircuit Node Voltages; Save Subcircuit Device Currents; "Don't save Ib(), Ie(), Is(), Ig()" (only collector/drain currents); device voltages and internal device voltages (internal development only). Defaults of these checkboxes UNCERTAIN.
- No `internal` keyword is documented for `.save` (only for `.savebias`). UNCERTAIN.

### 3.4 `.wave` — Write `.wav` file
Sources: LTspice Help: wave--writeselectednodestoawavfi, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, changelog 24.1.6.

Syntax: `.wave <filename.wav>|<string expression> <Nbits> <SampleRate> V(out) [V(out2) ...]`
Example: `.wave C:\output.wav 16 44.1K V(left) V(right)`
| Field | Range / meaning |
|---|---|
| filename | absolute path, or relative to the directory containing the schematic/netlist; double quotes allowed for paths with spaces; or a `{}` string expression |
| Nbits | 1..32 |
| SampleRate | samples per simulated second, 1..4294967295 |
| channels | one per listed trace, 1..65535 |
- Traces may be node voltages or device currents (e.g. `Ib(Q1)`).
- Full scale of the ADC is -1..+1 V or A (clipping presumably beyond). UNCERTAIN: clipping vs wrap, rounding, and sample-time interpolation of the transient data.
- Applies to transient results. `.wav` files can be used as inputs to V/I sources (`wavefile=`).
- The 24.1.6 changelog mentions an enhanced .wave directive without details; the `<string expression>` filename form and/or current traces are likely the enhancement. UNCERTAIN.

### 3.5 `.net` — Network parameters in `.ac`
Sources: LTspice Help: net--computenetworkparametersina, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE.

Syntax: `.net [V(out[,ref])|I(Rout)] <Vin|Iin> [Rin=<val>] [Rout=<val>]`
- Must be used with `.ac`. Computes input/output admittance and impedance, Y, Z, H and S parameters of a 2-port (or input Y/Z of a 1-port if no output port given).
- Input port: independent voltage source `<Vin>` or current source `<Iin>`. Output port: node `V(out[,ref])` or resistor `I(Rout)`.
- Termination defaults: 1 Ω, except: a voltage source with `Rser` → Rin defaults to its Rser; an output specified as a resistor → Rout defaults to that resistance.
- Rin/Rout given on `.net` override device impedances **only for the .net computation**; normal `.ac` node voltages/currents are not affected.
- Example: `.net I(Rout) V4` (Educational/S-param.asc).
- UNCERTAIN: names of output traces (e.g. `S11(v4)`, `Zin(v4)`, ...), and S-parameter reference impedance conventions.

### 3.6 `.backanno`
Sources: LTspice Help: backanno--annotatethesubcircuitp.

Syntax: `.backanno` (no arguments).
- Added automatically by the netlister to every netlist generated from a schematic. Tells LTspice to include in the `.raw` file information mapping port currents to subcircuit pin names (for cross-probing pin currents). No effect on simulation results. Related: netlister `;§pnba` comments on X lines list symbol pin names (LTspice assistant reference: SPICE-SYNTAX-REFERENCE).

---

## 4. Parameters, functions, models, structure

### 4.1 `.param` — User-defined parameters
Sources: LTspice Help: param--user-definedparameters, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, changelog (24.1.0, 24.1.2).

Syntax:
```
.param <name>=<expr> [<name2>=<expr2> ...]
.param <name> = "<string>"
```
(spaces around `=` allowed: `.param length = 20µ`). Multiple assignments on one line (`.param x=y y=z z=1k*tan(pi/4+.1)`, `.param u=100 v=600`).
- Scope: top level = global. Inside `.subckt` ... `.ends`: local to that subcircuit (and visible to subcircuits it invokes — by analogy with `.func`; UNCERTAIN for `.param`). Instance parameters on an X line override (LTspice Help: xsubcircuit).
- **Order of definition is irrelevant**; circular dependencies are not permitted (error). Every referenced name must be defined, except built-ins:
  | Name | Value |
  |---|---|
  | PI | 3.14159265358979323846 |
  | BOLTZ | 1.3806503e-23 |
  | ECHARGE | 1.602176462e-19 |
  | PLANCK | 6.62620e-34 |
  | KELVIN | -273.15 |
  | GMIN | 1e-12 (help table renders "10-12") |
  These can be redefined.
- `temp` is reserved at top level, always defined (temperature in °C).
- All parameter evaluation is done **before** the simulation begins (static).
- Since 24.1, `{}`/`''` not required except for syntactic ambiguity (e.g. a bare resistor value must still use `{x}`).
- String parameters (24.1.0): value is a text string. Numeric values implicitly convert to strings when combined with strings; conversion happens before operations: `1 + 3 + "text"` yields `"13text"`. Conversion format of non-integers is unspecified. String ops: only `+` (concatenation); string functions `select(x,a,b,...)` (round x, 0-based index) and `table(x,a,b,c,d,...)` (exact match, returns b if x==a ...; no interpolation). Use: model names (`D1 N1 N2 {diode}`), subcircuit names (`X1 ... {name}`, `{"U125D" + variant}`), `.model <string expression>`, `.wave` filename, PWL SCOPEDATA file names (24.1.10), node names in `V({param})` (24.1.10).
- Numeric functions and operators: full list in the Help/param (see expressions spec). Operator precedence listed in the Help (lowest first): `& | ^` (boolean; the caret's meaning is context dependent, re-enabled 24.1.2), then `> < >= <=`, then `+ -`, then `* / %`, then `**`. the assistant reference also lists `== !=` at comparison level (not in the Help; UNCERTAIN).
- Duplicate `.param` definitions: accepted if they come from the same location in the same file (24.1.2), e.g. a file included twice. Otherwise UNCERTAIN (probably error or last-wins).
- `.options logparams` dumps all parameters to the log.
- Same `.param`/`.func` syntax is used in the waveform viewer `plot.defs` file (LTspice Help: user-definedfunctions).

### 4.2 `.func` — User-defined functions
Sources: LTspice Help: func--userdefinedfunctions, LTspice Help: user-definedfunctions, the assistant reference.

Syntax: `.func <name>([args]) {<expression>}`; example `.func Pythag(x,y) {sqrt(x*x+y*y)}`. Zero-argument functions allowed (`.func doubled() { 2 * voltage }`).
- Usable in parameter expressions and behavioral sources.
- Scope: inside `.subckt` limits the function to that subcircuit and the subcircuits it invokes.
- **Dynamic scoping**: free names in the body are resolved where the function is *used*. Help example: `.param voltage=1`, `.func doubled() {2*voltage}`, inside subckt `.param voltage=10` and `V1 out 0 {doubled()}` → 20 V.
- Evaluated before simulation for parameter use. UNCERTAIN: whether braces around the body are mandatory post-24.1.
- Duplicate `.func` from same file location accepted (24.1.2).

### 4.3 `.subckt` / `.ends` — Subcircuit definition
Sources: LTspice Help: subckt--defineasubcircuit, LTspice Help: ends--endofsubcircuitdefinition, LTspice Help: xsubcircuit, LTspice assistant reference: SIMULATION-COMMANDS-REFERENCE, changelog.

Syntax:
```
.subckt <name> <port1> [<port2> ...] [params: <p1>=<v1> [<p2>=<v2> ...]]
  ... elements, .param, .func, .model, nested definitions ...
.ends [<name>]
```
Instance: `Xxxx n1 n2 n3... <subckt name>|<string expression> [<parameter>=<expression> ...]`.
- Expanded to a flat netlist before simulation; unlimited size and hierarchy depth.
- Must be terminated by `.ends`. `.ends <name>` form appears in LTspice Help: xsubcircuit example (`.ends divider`).
- `params:` default-parameter list: documented only in the assistant reference (secondary). the Help shows defaults supplied via `.param` inside the subckt and instance overrides `top=9K bot=1K`. UNCERTAIN: exact `params:` grammar (with/without colon, `=` spacing), and precedence instance-param > params: default > internal `.param`.
- Instance node count must equal port count (implied; error UNCERTAIN).
- Node names inside are local except `0`, nodes declared `.global`, and names beginning `$G_`.
- Hierarchical name separator `:` (e.g. `x23:node`); `?:` ternary was adjusted not to conflict (changelog XVII 09/11/19).
- Syntax errors inside unused subcircuit definitions in libraries are silently ignored if not instantiated (24.1.10).
- Duplicate `.subckt` from same file location accepted (24.1.2).
- UNCERTAIN: nested `.subckt` definitions inside `.subckt` (scoping).

### 4.4 `.model` — Define a SPICE model (brief; see models.md)
Sources: LTspice Help: model--defineaspicemodel, changelog.

Syntax:
```
.model <modname>|<string expression> <type>[(<parameter list>)]
.model <modname>|<string expression> ako: <modname>|<string expression> [<type>] [(<parameter list>)]
```
Types: SW, CSW, URC, LTRA, D, NPN, PNP, NJF, PJF, NMOS, PMOS, NMF, PMF, NIGBT, PIGBT, VDMOS.
- Multiple models with the same name allowed if types differ (not recommended). Duplicate identical `.model` cards accepted (24.1.2). A model in use with more than one definition is an error unless `.options allow_ambiguous_models`.
- `ako:` ("a kind of") copies a source model and overrides listed params; if type given it must match.
- Unknown model parameters are silent warnings (24.1.8). Example from help shows no space in `ako:NORMAL`.
- Netlister adds default `.model D D` etc. ("Default Devices" netlist option).

### 4.5 `.include` / `.inc`
Sources: LTspice Help: include--includeanotherfile, LTspice Help: mosfetmodels, LTspice Help: third-partymodels.

Syntax: `.include <filename>` (also `.inc`). Quotes allow spaces: `.include "mypath to\myfile.txt"`.
- Textual inclusion as if typed in place.
- Relative paths are resolved against the folder containing the **including** file.
- No extension is assumed.
- UNCERTAIN: whether `.include` also uses the `.lib` search path list when the file is not found relative to the includer.

### 4.6 `.lib`
Sources: LTspice Help: lib--includealibrary, LTspice Help: netlistoptions, changelog.

Syntax:
```
.lib <filename>
.lib "<filename>" <entryname>      (also single quotes)
```
- Includes only **model and subcircuit definitions** (and presumably `.param`/`.func`); circuit elements at global scope in the file are ignored. `.step` statements in `.lib`'ed files are ignored (changelog XVII).
- Search order for non-absolute names: (1) directory of the calling netlist, (2) user libraries directory, (3) user-specified library search paths, (4) `%LOCALAPPDATA%\LTspice\lib\cmp`, (5) `%LOCALAPPDATA%\LTspice\lib\sub`. No extension assumed.
- Section form: loads only the section between `.lib <entryname>` and `.endl` inside the file. Note the dual use of `.lib`: with a filename it includes; inside a library file, `.lib <entryname>` opens a section. UNCERTAIN: how the parser distinguishes them (context: inside a file being searched for sections).
- Encrypted libraries: produced by `ltspice -encrypt <file>`; header of 9 fixed comment lines; extra `*` comment lines may be added above `* Begin:`. Reading encrypted libraries is out of scope for turbo-spice unless needed.
- Netlister auto-adds `.lib` of standard libraries (e.g. `standard.dio`) when "Default Libraries" is enabled.
- Lazy validation: syntax errors in unused subckts silently ignored (24.1.10).

### 4.7 `.global`
Sources: LTspice Help: global--declareglobalnodes.

Syntax: `.global <node1> [<node2> ...]`.
- Declares nodes referenced within subcircuits to be global, not local.
- Node `0` (and `GND`, synonym) is always global. Node names beginning with `$G_` are global without declaration.

### 4.8 `.end`
Sources: LTspice Help: end--endofnetlist, LTspice Help: generalstructureandconventions.
- Marks the end of the netlist; all following lines are ignored. Optional. Do not place on schematics (netlister adds it).

### 4.9 `.ends`
See §4.3.

### 4.10 `.text` (undocumented in 26.1.1 help)
Source: changelog XVII 10/08/19 (user-defined strings via `.text`).
- UNCERTAIN: syntax probably `.text <name>="<string>"`; superseded by string `.param` (24.1.0). Low priority; test empirically.

---

## 5. Initial conditions and state

### 5.1 `.ic`
Sources: LTspice Help: ic--setinitialconditions, LTspice Help: ccapacitor, LTspice Help: linductor, LTspice Help: startup, LTspice Help: uic, changelog (06/13/22 IC behavior update; XVII autognd).

Syntax: `.ic [V(<n1>)=<voltage>] [I(<inductor>)=<current>] ...`
Example: `.ic V(in)=2 V(out)=5 V(vc)=1.8 I(L1)=300m`
- Node voltages and inductor currents.
- For `.op`, `.tran`, `.ac`, `.noise`, `.tf`: the initial operating point is solved **with the initial conditions as constraints** (i.e. the nodes are held at the specified values during the OP; the OP is not skipped unless `uic`).
- Ignored for `.dc` sweeps.
- An inductor with an initial current is treated as an infinite-impedance current source (during the OP).
- With `uic`: OP skipped; `.ic` values and device `ic=` used as the initial state, others zero.
- With `startup`: conditions are applied during the initial OP.
- UNCERTAIN: whether constraints are released at t=0+ via a large conductance (SPICE3 style) or an ideal source; `V(a,b)` differential form support; `.ic` on nodes inside subcircuits (`V(x1:n)`).

### 5.2 `.nodeset`
Sources: LTspice Help: nodeset--supplyhintsforinitialdc.

Syntax: `.nodeset V(node1)=<voltage> [V(node2)=<voltage> ...]`
- Hints only: one solution pass is done with the specified voltages imposed, then the constraint is removed for subsequent iterations. Used to select a state of a multistable circuit.

### 5.3 `.savebias`
Sources: LTspice Help: savebias--saveoperatingpointtodi.

Syntax:
```
.savebias <filename> [internal]
+ [temp=<value>] [time=<value> [repeat]] [step=<value>]
+ [DC1=<value>] [DC2=<value>] [DC3=<value>]
```
- Writes the DC solution to a text file in `.nodeset` format for `.loadbias`.
- `internal`: also save internal nodes of devices.
- `time=<t>`: from `.tran`, write the first solved time point after t. `repeat`: rewrite every `t` period; file holds only the most recent point.
- `DC1/DC2/DC3=`: select one point of a `.dc` sweep (value of sweep 1/2/3).
- `temp=`, `step=`: select a temperature / `.step` index. UNCERTAIN: exact meaning of `step=` (step number vs stepped value).
- Superseded for transient by `.savestate`/`.loadstate` (24.1).

### 5.4 `.loadbias`
Sources: LTspice Help: loadbias--loadapreviouslysolvedd.

Syntax: `.loadbias <filename>` — loads a file written by `.savebias` (i.e. `.nodeset` statements). Users may edit `.nodeset` to `.ic` in the file to force the state.

### 5.5 `.savestate`
Sources: LTspice Help: savestate, the Help/tran, changelog 24.1.0 / 26.0.2.

Syntax: `.savestate [<statefilename>] [time=<value>]`
- Saves the complete state of all components (proprietary format) for `.loadstate`.
- No filename: `<schematic basename>.state`. A provided filename must be quoted. Overwrites.
- `time=`: save at that time; absent: save final state at completion or cancel.
- Multiple `.savestate` commands allowed (different times).
- turbo-spice need not be byte-compatible with LTspice's proprietary format.

### 5.6 `.loadstate`
Sources: LTspice Help: loadstate.

Syntax: `.loadstate [<statefilename>] [reset]`
- Restores complete state of a `.tran` or `.fra` simulation. Simulation time continues at the saved time.
- `reset`: plot output starting at time zero relative to saved time (same effect as `.tran` Tstart = saved time). UNCERTAIN: the help's description of this is ambiguous.
- Filename default and quoting as `.savestate`. Missing default file → start at t=0 with warning (26.0.2).
- The circuit must be identical (components, models, nodes, solver type, integration method). With differing values/tolerances LTspice still attempts to load (may improve speed or fail to converge).

---

## 6. Miscellaneous

### 6.1 `.options` (brief; see options.md)
Sources: LTspice Help: options--setsimulatoroptions.

Syntax: `.options <name>[=<value>] [<name>[=<value>] ...]` (also `.option`). Boolean flags may be given without a value (e.g. `.options debugtran`, `.options logopinfo`, `.options noopiter`). String values like `method=gear`, `solver=alt`, `meascplxfmt=polar`. Options in the netlist override GUI settings ("has priority over the corresponding choice in the Settings window").

### 6.2 `.machine` — Arbitrary state machine
Sources: LTspice Help: machine--arbitrarystatemachine, the assistant reference, changelog XVII 04/04/17, 04/13/17.

Block syntax:
```
.mach[ine] [<tripdt>]          ; tripdt: optional temporal tolerance
.state <name> <value>
.rule <old state> <new state> <condition>
.output (<posnode>[, <negnode>]) <expression>
.endmach[ine]
```
- Order of statements inside the block is irrelevant except: the **first declared state is the initial state**, and **rules are checked in order**.
- States have numeric values; used in output expressions. Multiple states may share a value.
- Rule fires when the machine is in `<old state>` and `<condition>` evaluates to > 0.5; machine advances to `<new state>`. Only **one rule executes per timestep**. `*` as old state matches any state; such wildcard rules are **checked first**.
- `.output` statements implement **current sources** (from posnode to negnode, or to ground) whose value is `<expression>`; an external load (e.g. 1 kΩ to ground) is needed to read them as voltages. Expressions may use the special name `state` (current state value) and any state name (its numeric value), plus node voltages, comparisons, etc. No-state machines are allowed (pure combinational outputs).
- `tripdt`: UNCERTAIN semantics (probably the timestep refinement tolerance for locating rule-trigger times).
- UNCERTAIN: current direction convention for `.output (2)` (help examples imply positive expression drives node 2 positive through a resistor to ground, i.e. current is injected into posnode); evaluation timing (rules evaluated after each accepted timestep?); whether outputs change instantaneously.
- `.machine` blocks are not culled from hierarchical schematics (XVII 04/13/17).

### 6.3 `.keepnode`
Sources: LTspice Help: dotkeep.

Syntax: `.keepnode <node1> [, <node2> [, ...]]` (comma-separated per help).
- LTspice removes nodes that contribute nothing to the simulation but could cause convergence problems (circuit compiler optimization, changelog XVII 05/25/17). `.keepnode` prevents removal. Mostly useful for `.noise`.
- UNCERTAIN: whether whitespace-separated lists also work; which nodes LTspice removes.

### 6.4 `.endl`
Terminates a `.lib <entryname>` section inside a library file (§4.6).

---

## 7. Cross-reference: GUI-only behaviors mentioned in dot-command pages (non-normative)
- `.op` results dialog; status-bar OP display.
- "Plot .step'ed .meas data" in log context menu.
- File > Execute .MEAS Script.
- Simulate > Efficiency Calculation > Mark Start / Mark End; View > Efficiency Report.
- Ctrl+left-click on a noise trace label integrates noise over the bandwidth.
- Pressing `0` during transient discards history.
