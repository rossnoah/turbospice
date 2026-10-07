# LTspice 26.1.1 Circuit Elements Specification

Status: derived from the LTspice 26.1.1 Help, the
ADI "assistant reference" (secondary), and the curated changelog
(`re/docs/spec/changelog-notes.md`). Where the assistant reference conflicts with the help, the
help wins and the conflict is noted. Facts settled by black-box runs of LTspice are marked
"(oracle)"; the circuits and results are in `answers.md` and `oracle-answers.md`. Anything marked
"(background, not from LTspice docs)" is standard SPICE knowledge supplied for context only and must
be verified empirically.

Machine-readable companion: `re/docs/spec/_fragments/elements.json`.

Convention: `UNCERTAIN:` marks items that are ambiguous, contradictory, or undocumented and need
empirical testing against LTspice.

---

## 0. General rules that apply to all elements

Source: LTspice Help: generalstructureandconventions, LTspice Help: circuitelements,
LTspice Help: param--user-definedparameters, LTspice Help: options--setsimulatoroptions

### 0.1 Element identification
- The first non-blank character of a line determines the element type (leading spaces/tabs ignored).
  Case is ignored via Unicode case folding; input is Unicode-normalized; parsing is grapheme-cluster
  based.
- The instance name is the whole first token (e.g. `R1`, `Rload`). The letter is the type.
- Lines starting with `*` are comments; `;` starts an end-of-line comment; `+` at line start is a
  continuation (the `+` is removed and the remainder appended to the previous line).
- Netlister-generated comments starting `;§` (e.g. `;§pnba` on X lines) are ordinary comments
  (LTspice assistant reference: SPICE-SYNTAX-REFERENCE).

### 0.2 Letter map (complete A..Z plus special characters)

| Char | Element | Documented | Section |
|---|---|---|---|
| A | Special function device (gates, Schmitt, DFLOP, VARISTOR, MODULATE, OTA family) | yes | 1 |
| B | Arbitrary behavioral source (V=, I=, R=, P=) | yes | 2 |
| C | Capacitor (linear, Q= nonlinear) | yes | 3 |
| D | Diode | yes | 4 |
| E | Voltage-controlled voltage source | yes | 5 |
| F | Current-controlled current source | yes | 6 |
| G | Voltage-controlled current source | yes | 7 |
| H | Current-controlled voltage source | yes | 8 |
| I | Independent current source | yes | 9 |
| J | JFET | yes | 10 |
| K | Mutual inductance (coupling) | yes | 11 |
| L | Inductor (linear, Flux= nonlinear, hysteretic core) | yes | 12 |
| M | MOSFET (monolithic and VDMOS) | yes | 13 |
| N | (none) | NOT documented | 26 |
| O | Lossy transmission line (LTRA) | yes | 14 |
| P | (none) | NOT documented | 26 |
| Q | Bipolar transistor | yes | 15 |
| R | Resistor | yes | 16 |
| S | Voltage-controlled switch | yes | 17 |
| T | Lossless transmission line | yes | 18 |
| U | Uniform distributed RC line | yes | 19 |
| V | Independent voltage source | yes | 20 |
| W | Current-controlled switch | yes | 21 |
| X | Subcircuit instance | yes | 22 |
| Y | (none) | NOT documented | 26 |
| Z | MESFET or IGBT | yes | 23 |
| @ | Frequency Response Analyzer (FRA) | yes | 24 |
| & | Frequency Response Analysis probe | yes | 25 |
| * | comment | yes | |
| . | directive | yes | |
| + | continuation | yes | |

N, P and Y are not documented in the help or the assistant reference. Oracle runs settle them
(oracle-answers.md OQ-L5, answers.md): an `N` line is rejected ("Expected device instantiation or
directive here."); `P` is the KSPICE coupled lossy line (`.model ... CPL`) and `Y` the KSPICE single
lossy line (`.model ... TXL`), the same devices ngspice puts on those letters. See section 26.

### 0.3 Numbers
- Scientific notation or engineering suffixes (case-insensitive): `T`=1e12, `G`=1e9, `Meg`=1e6,
  `K`=1e3, `mil`=25.4e-6, `m`=1e-3, `u`/`µ`/`μ`=1e-6, `n`=1e-9, `p`=1e-12, `f`=1e-15.
- Unrecognized letters after a number/multiplier are ignored (`10V`, `10Hz` = 10; `1M` = 1e-3;
  `4Farads` = 4e-15). `.options reject_number_tails` turns trailing text into a syntax error.
- `6K34` = 6.34K (any multiplier as decimal point; always on since 24.1.0 per changelog).
- Unicode U+2212 accepted as minus sign (changelog XVII 10/14/19).

### 0.4 Nodes
- Node names are arbitrary strings; `0` is ground; `GND` is a synonym for ground; `0` and `00`
  are distinct.
- Dynamic nodes: a node field may be an expression yielding a string, e.g.
  `.param CONNECT="N001"` then `I1 {CONNECT} 0 2m` (LTspice Help: circuitelements; officially supported
  again since 24.1.5).

### 0.5 Flags
- A flag instance parameter (e.g. `load`, `off`, `oneway`, `linear`, `asym`) is active if present.
  It may also be assigned a value: value >= 0.5 means on, anything else off.
  `I1 N001 0 2m load=1` == `I1 N001 0 2m load`. Setting flags to zero is allowed since 24.1.0.

### 0.6 Model / subcircuit name as string expression
- Wherever syntax shows `<model>|<string expression>`, the model name may be given as a
  curly-brace expression yielding a string, e.g. `D1 N1 N2 {diode}` with
  `.param diode = select(n, "1N4148", "1N4007")` (LTspice Help: param--user-definedparameters).

### 0.7 Curly braces
- Since 24.1, curly braces are needed only where an expression would otherwise be ambiguous, which
  in practice means positional values such as a resistor's resistance
  (LTspice Help: param--user-definedparameters). So positional values (`R1 a b {2*x}`) need braces;
  named parameters (`Rser=2*x`) do not.
  UNCERTAIN: exact ambiguity rules for each positional field.

### 0.8 Initial conditions vs analyses
- Capacitor `ic=` and inductor `ic=` (and `.ic`) are applied as constraints on the initial
  operating point for .tran, .ac, .noise, .tf and .op; ignored for .dc
  (LTspice Help: ccapacitor, LTspice Help: linductor, LTspice Help: ic--setinitialconditions).
- With `.ic I(L)=...` the inductor is treated as an infinite-impedance current source during the
  OP solution.

### 0.9 Global options affecting elements (LTspice Help: options--setsimulatoroptions)
| Option | Default | Effect on elements |
|---|---|---|
| gfarad | 1e-12 | Leak conductance per farad across every capacitor (default parallel conductance C*gfarad, capped at gmin) |
| gmin | 1e-12 | Conductance added to every PN junction |
| thev_induc | 0 | 1 => inductors without explicit Rser get Rser=0; otherwise default Rser=1 mOhm |
| flagloads | false | Flags external current sources as loads (see I `load`) |
| temp | 27 C | Default instance temperature |
| tnom | 27 C | Default model measurement temperature |
| defl/defw | 100 um | Default MOS L/W |
| defad/defas | 0 | Default MOS drain/source areas |
| cshunt / gshunt | 0 | Capacitance / conductance from every node to ground |
| trytocompact | 1 | LTRA history compaction |

- `.tran ... startup`: independent V and I sources at top level are ramped from zero during the
  first 20 us; sources inside subcircuits are not ramped (LTspice Help: startup).

### 0.10 Device currents in expressions
- B-source (and value=) expressions may reference `I(Vxxx)` of independent voltage sources exactly,
  and other device currents (e.g. `I(S1)`, `Ib(Q1)`) only quasi-statically: no instantaneous
  feedback, and their AC component is treated as zero in .ac (LTspice Help: barbitrarybehavioralvoltageorcur).
- Since XVII 07/16/18, B-sources find device currents for devices whose names start with the
  "wrong" letter (changelog).

---

## 1. A - Special Function Devices

Source: LTspice Help: aspecialfunctions; LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE (secondary)

Symbol names: INV, BUF, AND, OR, XOR, SCHMITT, SCHMTBUF, SCHMTINV, DFLOP, VARISTOR, MODULATE;
OTA family: OTA, OTA2, MOTA, MOTA2, MOTA3, MOTA8.

### 1.1 Syntax
```spice
Annn n001 n002 n003 n004 n005 n006 n007 n008 <model> [instance parameters]
Annn n001 n002 n003 n004 n005 n006 n007 n008 OTA [instance parameters]
```
Always exactly 8 nodes. `<model>` is the special-function name (INV, BUF, AND, OR, XOR, SCHMITT,
SCHMTBUF, SCHMTINV, DFLOP, VARISTOR, MODULATE, OTA ...), not a .model name.
These devices are LTspice-specific; some of them, and parts of their behaviour, are not documented.

### 1.2 Gates (INV, BUF, AND, OR, XOR)
Node meaning:
| Pin | Meaning |
|---|---|
| 1..5 | Logic inputs |
| 6 | Output (true) |
| 7 | Complementary output |
| 8 | Device common; current is sourced/sunk from 6 and 7 and returned through 8 |

- No external power required.
- Unused inputs/outputs are connected to terminal 8; LTspice treats such a terminal as unused and
  removes it. Consequence: an AND input tied to node 0 when node 0 is also the common is not
  logic-false but absent. One device covers 2-,3-,4-,5-input gates with true, inverted or
  complementary outputs.
- The schematic netlister connects unconnected terminals to terminal 8, and if terminal 8 is
  unconnected it is connected to node 0.
- Default logic 0 V / 1 V, threshold 0.5 V, no propagation delay, 1 Ohm output impedance.
- XOR with more than two inputs: output true only when exactly one input is true.

Instance parameters (gates and Schmitt devices):
| Name | Default | Unit | Description |
|---|---|---|---|
| Vhigh | 1 | V | Logic high level |
| Vlow | 0 | V | Logic low level |
| Trise | 0 | s | Rise time |
| Tfall | Trise | s | Fall time |
| Tau | 0 | s | Output RC time constant |
| Cout | 0 | F | Output capacitance |
| Rout | 1 | Ohm | Output impedance |
| Rhigh | Rout | Ohm | Logic-high output impedance |
| Rlow | Rout | Ohm | Logic-low output impedance |
| Td | 0 | s | Propagation delay; input hold time equals Td |
| Ref | (Vhigh+Vlow)/2 | V | Input logic threshold |
| tripdt | (none) | s | Step-size cap around output transitions; best left unset when Trise/Tfall are given |
| Vt | (none) | V | Schmitt trip-point centre (Schmitt devices only) |
| Vh | (none) | V | Schmitt half-hysteresis; trips at Vt-Vh and Vt+Vh |

- Some parameters exclude each other on one instance: the output edge is set either by a rise/fall
  time (Trise/Tfall) or by an RC time constant (Tau), not both.
  UNCERTAIN: what LTspice does if both Trise and Tau are given (error vs precedence).
- Gates/Schmitt devices supply time-step information (breakpoints) when Trise/Tfall are given.
- Schmitt Vh: the assistant reference says it must be positive. Defaults of Vt/Vh: UNCERTAIN (undocumented).
- UNCERTAIN: logic input pin usage for SCHMITT/SCHMTBUF/SCHMTINV (presumably input on pin 1).
- UNCERTAIN: DFLOP pin assignment (D, CLK, PRE, CLR, Q, Qbar) is not documented in the help.

### 1.3 VARISTOR
- Voltage-controlled varistor. Breakdown voltage = voltage between terminals 1 and 2. Breakdown
  impedance set by instance parameter `rclamp`.
- UNCERTAIN: which terminals the clamped element connects across; rclamp default. See
  examples/Educational/varistor.asc.

### 1.4 MODULATE (VCO)
- Instantaneous frequency set linearly by the voltage on the FM input: `mark` = frequency at FM=1 V,
  `space` = frequency at FM=0 V. Amplitude set by AM input voltage; defaults to 1 V if the AM input is
  unused (connected to MODULATE common).
- UNCERTAIN: which pins are FM, AM, outputs (sine/cos?), defaults of mark/space. See
  examples/Educational/PLL.asc.

### 1.5 OTA family
Transconductance amplifier that can also multiply (four quadrants); its transfer is a tanh unless
`linear` is set. The input noise densities may be expressions of frequency and bias voltages.

| Name | Default | Unit | Description |
|---|---|---|---|
| G | 1 | S (mho) | Transconductance |
| Vhigh | 2 | V | Upper output voltage clamp |
| Vlow | 0 | V | Lower output voltage clamp |
| Rclamp | 1 | Ohm | Resistance of the output clamps |
| epsilon | 0 | V | Span over which Rclamp is blended in |
| Iout | 10u | A | Largest sourced output current |
| Isink | -Iout | A | Largest sunk output current |
| asym | (flag) | | Scale the tanh so both Iout and Isink are honoured and zero input gives zero output |
| linear | (flag) | | Linear transfer instead of tanh |
| ref | 0 | V | Input offset |
| en | 0 | V/sqrt(Hz) | Input voltage noise density |
| enk | 0 | Hz | Voltage-noise corner frequency |
| in | 0 | A/sqrt(Hz) | Differential input current noise density |
| ink | 0 | Hz | 1/f corner of the differential current noise |
| incm | 0 | A/sqrt(Hz) | Input common-mode current noise density |
| incmk | 0 | Hz | Common-mode current noise corner frequency |
| Rout | infinite | Ohm | Output resistance |
| Cout | 0 | F | Output capacitance |
| EAclk | (none) | string | Name of the gate whose period clocks steady-state detection (steady state: the OTA's current nets to zero over a period) |
| Ibuck | (none) | expression | Current assumed not to take part in slewing the compensation capacitor |

- UNCERTAIN: OTA pin assignment (inputs, multiplier inputs, output, reference) is not documented.
- UNCERTAIN: differences between OTA, OTA2, MOTA, MOTA2, MOTA3, MOTA8 are undocumented.
- The help asks users of this device to characterise it themselves (curve-trace it) before relying on
  it.

---

## 2. B - Arbitrary Behavioral Sources

Source: LTspice Help: barbitrarybehavioralvoltageorcur; LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE

Symbol names: BV, BI

### 2.1 Syntax
```spice
Bnnn n001 n002 V=<expression> [ic=<value>]
      + [tripdv=<value>] [tripdt=<value>]
      + laplace=<expression> [window=<time>]
      + [nfft=<number>] [mtol=<number>]]

Bnnn n001 n002 I=<expression> [ic=<value>]
      + [tripdv=<value>] [tripdt=<value>] [Rpar=<value>]
      + [laplace=<expression> [window=<time>]
      + [nfft=<number>] [mtol=<number>]]

Bnnn n001 n002 R=<expression> [ic=<value>] [tripdv=<value>] [tripdt=<value>] [Rpar=<value>]

Bnnn n001 n002 P=<expression> [vprx=<value>] [ic=<value>] [tripdv=<value>] [tripdt=<value>]
```
UNCERTAIN: the V= syntax line shows `laplace=` without an opening bracket, but has the closing `]`;
it is evidently a documentation typo and `laplace` is optional (as for I=).

Nodes: n001 = n+ (positive), n002 = n- (negative).

### 2.2 Forms
| Form | Behavior |
|---|---|
| V=expr | Voltage source V(n+,n-) = expr |
| I=expr | Current source of value expr between n+ and n- |
| R=expr | Behavioral resistor: current source with I = V(n+,n-)/expr |
| P=expr | Current source with I = expr / V(n+,n-); when V is between 0 and vprx, the power transitions smoothly via a 3rd-order polynomial |

Current direction (I=, R=, P=): UNCERTAIN in docs. Background (not from LTspice docs): SPICE
convention is that a positive current source value flows from n+ through the source to n-, i.e.
current is pulled out of n+ and pushed into n-. For R= this makes it a passive resistor.

### 2.3 Instance parameters
| Name | Default | Unit | Applies to | Description |
|---|---|---|---|---|
| ic | (none) | V or A | V,I,R,P | Initial condition. UNCERTAIN: exact semantics undocumented (likely initial output value for transient/OP) |
| tripdv | (none) | V or A | all | Step rejection: if source value changes by more than tripdv within tripdt, the time step is rejected |
| tripdt | (none) | s | all | See tripdv |
| Rpar | (none, i.e. infinite) | Ohm | I, R | Parallel resistance across the source |
| laplace | (none) | expression of s | V, I | Laplace transfer function applied to the expression result |
| window | (auto) | s | V, I (with laplace) | Impulse-response window length; 1/window = frequency resolution |
| nfft | (auto) | count | V, I (with laplace) | Number of FFT points; nfft/window = highest frequency considered |
| mtol | (auto) | number | V, I (with laplace) | UNCERTAIN: undocumented meaning |
| vprx | (none) | V | P | Voltage range [0, vprx] where power transitions via a cubic polynomial. UNCERTAIN: default |

- UNCERTAIN: whether Rpar is accepted on V= or P= (not shown in syntax).
- UNCERTAIN: the assistant reference shows `R=` and `P=` without ic/tripdv/tripdt/Rpar; help wins.

### 2.4 Laplace
- Must be a function solely of `s`. Frequency response at f by s = j*2*pi*f.
- Time-domain: instantaneous value plus convolution of history with the impulse response; impulse
  response found by FFT of a discrete set of frequency points with a proprietary windowing
  algorithm.
- In Laplace expressions `^` means exponentiation; elsewhere `^` is Boolean XOR.

### 2.5 Expression language
Expressions may contain V(n), V(n1,n2), currents of independent voltage sources, other device
currents (quasi-static, see 0.10), `time`, `pi`, and the functions/operators listed in
LTspice Help: barbitrarybehavioralvoltageorcur (abs, absdelay, acos/arccos, acosh, asin/arcsin, asinh,
atan/arctan, atan2, atanh, buf, cbrt, ceil, cos, cosh, ddt, delay, dnlim, exp, floor, hypot, idt,
idtmod, if, int, inv, limit, ln, log, log10, max, min, mod, noise, pow, pwr, pwrs, rand, random,
round, sdt, sgn, sin, sinh, smallsig, square, sqrt, table, table(x, .include "file"), tan, tanh, u,
uplim, uramp, white, xor, `!`, `~`). Full expression semantics belong in the expressions spec.
Boolean: true = 1, false = 0; conversion to Boolean: >0.5 => 1.
Operator precedence (ascending): `& | ^`; `> < >= <= == != <>`; `+ -`; `* / %`; `**`; unary `! ~`.

---

## 3. C - Capacitor

Source: LTspice Help: ccapacitor; LTspice Help: options--setsimulatoroptions; changelog 26.0.0

Symbol names: CAP, POLCAP

### 3.1 Syntax
```spice
Cnnn n1 n2 <capacitance> [ic=<value>]
      + [Rser=<value>] [Lser=<value>] [Rpar=<value>]
      + [Cpar=<value>] [m=<value>]
      + [RLshunt=<value>] [temp=<value>]

Cnnn n1 n2 Q=<expression> [ic=<value>] [m=<value>]
```
Nodes: n1, n2 (n1 is positive for `ic` and for `x` in Q=). UNCERTAIN: polarity of ic is assumed
V(n1)-V(n2) (background).

### 3.2 Equivalent circuit (from help image Capacitor.gif)
```
 n1 ──┬────────────┬─────────────┐
      │            │             │
     Rpar         Rser          Cpar
      │            │             │
      │       <Capacitance>      │
      │            │             │
      │      ┌─────┴─────┐       │
      │     Lser     RLshunt     │   (Lser in parallel with RLshunt)
      │      └─────┬─────┘       │
 n2 ──┴────────────┴─────────────┘
```
- Main branch: Rser in series with the capacitance in series with (Lser || RLshunt).
- Rpar and Cpar are each connected directly across the external terminals n1-n2 (outside Rser/Lser).

### 3.3 Instance parameters
| Name | Default | Unit | Description |
|---|---|---|---|
| (value) | required | F | Capacitance |
| ic | (none) | V | Initial voltage (OP constraint for .tran/.ac/.noise/.tf/.op; ignored for .dc) |
| Rser | 0 (absent) | Ohm | Equivalent series resistance |
| Lser | 0 (absent) | H | Equivalent series inductance |
| Rpar | see note | Ohm | Equivalent parallel resistance |
| Cpar | 0 (absent) | F | Equivalent parallel capacitance |
| RLshunt | (absent) | Ohm | Shunt resistance across Lser |
| m | 1 | - | Number of parallel units; m=0 removes the capacitor from the simulation |
| temp | (global temp) | C | Instance temperature, used with tempcos from a capacitor .model |

- Default leakage: `.options gfarad` (default 1e-12 S/F) puts an implicit conductance of C*gfarad
  across every capacitor (R = 1/(C*1e-12)). Oracle (answers.md, gfloat row): the leak is
  C*min(gfarad, gmin). Changelog 26.0.0: the log warns about capacitors above 1 kF because of this
  default resistance. UNCERTAIN: whether specifying Rpar replaces or adds to the default leakage.
- Capacitor `.model` (`CAP` or `C`) exists, with tc1/tc2 and instance `tc=` (oracle, answers.md);
  the help documents neither.
- Nonlinear capacitor (Q=): `x` is the voltage across the device; expression gives charge.
  Examples: `Q=100p*x` (constant 100 pF), `Q=x*if(x<0,100p,300p)`. Only ic and m documented;
  `m` multiplies the charge (oracle). UNCERTAIN: whether Rser/Lser/Rpar/Cpar are accepted.
- Changelog 26.0.2: GUI warns about suffix `F` (= femto) on capacitance.

---

## 4. D - Diode

Source: LTspice Help: ddiode

Symbol names: DIODE, ZENER, SCHOTTKY, VARACTOR, LED, TVS

### 4.1 Syntax
```spice
Dnnn anode cathode <model>|<string expression> [area] [off] [m=<val>] [n=<val>] [temp=<value>]
```
Nodes: anode, cathode. Forward current flows anode -> cathode.

### 4.2 Instance parameters
| Name | Default | Unit | Description |
|---|---|---|---|
| area | 1 | - | Area factor: number of equivalent parallel devices (positional) |
| off | (flag) | - | Initial condition hint for DC (background: device starts off in OP iteration) |
| m | 1 | - | Number of parallel devices |
| n | 1 | - | Number of series devices |
| temp | (global) | C | Instance temperature |

- Model type: `D`. Two model families selected by parameters: idealized piecewise-linear model is
  used if any of Ron, Roff, Vfwd, Vrev, Rrev is specified; otherwise extended Berkeley junction
  diode. (Full model parameter tables belong in the models spec; see LTspice Help: ddiode.)
- Model rating annotations Vpk, Ipk, Iave, Irms, diss do not affect simulation.
- UNCERTAIN: the instance param `n` (series count) shares a name with model param N (emission
  coefficient); they are in different namespaces (instance vs .model).

---

## 5. E - Voltage-Dependent Voltage Source (VCVS)

Source: LTspice Help: evoltagedependentvoltagesource

Symbol names: E, E2

### 5.1 Syntax forms
```spice
Exxx n+ n- nc+ nc- <gain>
Exxx n+ n- nc+ nc- tbl|table=(<voltage, voltage>, <voltage, voltage>, ...)
Exxx n+ n- nc+ nc- tbl=<filename>
Exxx n+ n- nc+ nc- Laplace=<func(s)> [window=<time>] [nfft=<number>] [mtol=<number>]
Exxx n+ n- value={<expression>}
Exxx n+ n- POLY(<N>) <(node1+,node1-) (node2+,node2-)+ ... (nodeN+,nodeN-)> <c0 c1 c2 c3 c4 ...>
```
Nodes: n+, n- output; nc+, nc- controlling voltage V(nc+,nc-).

### 5.2 Semantics
- Linear: V(n+,n-) = gain * V(nc+,nc-).
- Table: list of (input, output) pairs; linear interpolation; beyond the table range the output is
  held constant at the end-point value. `tbl` and `table` are synonyms.
- Table file: `tbl="path"` (quotes required, no extension assumed), `table={string_param}` or
  `tbl=string_param`. UNCERTAIN: the file format (presumably pairs of numbers like the inline form).
- Laplace: transfer function of s applied to V(nc+,nc-); response must drop at high frequencies or an
  error is reported; `^` = exponentiation within Laplace. window/nfft as for B-source; mtol
  undocumented.
- value={expr}: alternative syntax for a B voltage source (`B n+ n- V=expr`). Note no control nodes.
- POLY(N): legacy polynomial in N controlling voltages (SPICE2 polynomial convention: background).
  Changelog: POLY with parameters fixed in 24.0.5; parameters allowed in subcircuits (XVII).
  UNCERTAIN: the `+` after `(node2+,node2-)` in the help syntax is a typo.
- The help suggests a G source with a resistor across its output instead of an E, for speed and
  convergence.

---

## 6. F - Current-Dependent Current Source (CCCS)

Source: LTspice Help: fcurrentdependentcurrentsource

Symbol name: F

```spice
Fxxx n+ n- <Vnam> <gain>
Fxxx n+ n- value={<expression>}
Fxxx n+ n- POLY(<N>) <V1 V2 ... VN> <c0 c1 c2 c3 c4 ...>
```
- Output current between n+ and n- = gain * I(Vnam), where Vnam is a voltage source.
- A voltage source with Rser specified cannot be used as a sense element for F, H or W
  (LTspice Help: vvoltagesource).
- UNCERTAIN: the help describes value= as another way of writing a B voltage source (on the E, F, G
  and H pages alike); for F (and G) the output is a current, so it is presumably equivalent to
  `B n+ n- I=expr`.
- UNCERTAIN: whether Vnam may be any device (changelog XVII 07/16/18 mentions B-sources only).
- Current direction (background, not from LTspice docs): positive current flows from n+ through
  the source to n-; I(Vnam) is the current flowing into Vnam's n+ terminal through the source.

---

## 7. G - Voltage-Dependent Current Source (VCCS)

Source: LTspice Help: gvoltagedependentcurrentsource

Symbol names: G, G2

```spice
Gxxx n+ n- nc+ nc- <gain>
Gxxx n+ n- nc+ nc- tbl|table=(<voltage, current>, <voltage, current>, ...)
Gxxx n+ n- nc+ nc- tbl=<filename>
Gxxx n+ n- nc+ nc- Laplace=<func(s)> [window=<time>] [nfft=<number>] [mtol=<number>]
Gxxx n+ n- value={<expression>}
Gxxx n+ n- POLY(<N>) <(node1+,node1-) (node2+,node2-) ... (nodeN+,nodeN-)> <c0 c1 c2 c3 c4 ...>
```
- Linear: I = gain * V(nc+,nc-) (transconductance).
- Table, file table, Laplace, value=, POLY: as for E but output is current. Beyond table range:
  constant end-point current.
- Current direction: UNCERTAIN in docs (background: current flows from n+ through source to n-).
- UNCERTAIN: G-source `Rpar=` and other B-style params on value= forms are not documented.

---

## 8. H - Current-Dependent Voltage Source (CCVS)

Source: LTspice Help: hcurrentdependentvoltagesource

Symbol name: H

```spice
Hxxx n+ n- <Vnam> <transresistance>
Hxxx n+ n- value={<expression>}
Hxxx n+ n- POLY(<N>) <V1 V2 ... V3> <c0 c1 c2 c3 c4 ...>
```
- V(n+,n-) = transresistance * I(Vnam).
- UNCERTAIN: POLY syntax in help shows `<V1 V2 ... V3>` (typo for `... VN`).

---

## 9. I - Independent Current Source

Source: LTspice Help: icurrentsource; LTspice Help: step; LTspice Help: options--setsimulatoroptions

Symbol name: CURRENT

### 9.1 Syntax forms
```spice
Ixxx n+ n- <current> [AC=<amplitude>] [load]
Ixxx n+ n- PULSE(Ioff Ion Tdelay Trise Tfall Ton Tperiod Ncycles)
Ixxx n+ n- SINE(Ioffset Iamp Freq Td Theta Phi Ncycles)
Ixxx n+ n- EXP(I1 I2 Td1 Tau1 Td2 Tau2)
Ixxx n+ n- SFFM(Ioff Iamp Fcar MDI Fsig)
Ixxx n+ n- tbl|table=(<voltage, current>, <voltage, current>, ...)
Ixxx n+ n- tbl=<filename>
Ixxx n+ n- <value> step(<value1>, [<value2>], [<value3>, ...]) [load]
Ixxx n+ n- R=<value>
Ixxx n+ n- PWL [TIME_SCALE_FACTOR= ] [VALUE_SCALE_FACTOR= ] PwlSpec [ PwlSpec [ ... ] ]
Ixxx n+ n- wavefile=<filename> [chan=<nnn>]
```
Nodes: n+, n-. A constant current flows between n+ and n-. Direction: UNCERTAIN in docs.
Background (not from LTspice docs): SPICE convention, positive current flows from n+ through the
source to n- (out of n+ externally into n-); hence the example `I1 0 N001 PWL(0 0 1 1)` in
LTspice Help: linductor drives positive current into N001.

### 9.2 Instance parameters
| Name | Default | Unit | Description |
|---|---|---|---|
| (value) | 0 | A | DC current |
| AC | 0 | A | AC analysis amplitude. UNCERTAIN: AC phase argument not documented |
| load | off (flag) | - | Force source to be dissipative (see below) |
| step(...) | - | A | Step-load list (see below) |
| R | - | Ohm | Resistive-load form: element is a resistor, not a source |
| tbl / table | - | pairs | Lookup table current vs voltage across device |
| wavefile | - | path | .wav file input |
| chan | 0 | - | .wav channel, 0..65535 |

### 9.3 load flag
- The source is forced to be dissipative: the current goes to zero if V(n+,n-) goes to zero.
- Ignored if a negative current is specified.
- Starts deviating from constant current when the voltage across it drops to 0.5 V; impedance
  eventually drops to a resistance equal to 0.25 Ohm/A times the value of the current source.
  Oracle (answers.md, current sources): I = max(I0,0)*f(V) with V = V(n+,n-), f = 1 for V >= 0.5
  and 1-(1-2V)^2 below that.
- UNCERTAIN: sign convention of the voltage across a load (presumably V(n+,n-) > 0 when the source
  absorbs power).
- `.options flagloads` makes external current sources loads. UNCERTAIN: what counts as external
  (presumably top-level current sources).

### 9.4 Lookup table
- Current as a function of voltage across the device; linear interpolation; constant extrapolation
  at ends. File forms as for E/G (`tbl="path"`, `table={strparam}`, `tbl=strparam`).
- UNCERTAIN: which voltage polarity is the table input (presumably V(n+,n-)).

### 9.5 Step load
- `Ixxx n+ n- <value> step(<value1>, [<value2>], ...) [load]`
- Only active if `.tran` has the `step` modifier; otherwise `<value>` is used.
- Procedure: simulate to steady state at value1 (history discarded unless `nodiscard`), ramp to next
  value at 20 A/us, simulate to steady state, repeat until list exhausted (LTspice Help: step).

### 9.6 Time-dependent forms
PULSE, SINE, EXP, SFFM, PWL, wavefile as described for V (section 20), with currents.
- PWL behaves as for the voltage source, but a current source takes no Trigger expression.
- Oracle: `Trigger=` on any current source is an error ("Unknown parameter"; answers.md), although
  the assistant reference claims every time-dependent source supports it.
- I wavefile full-scale range is -1 A to +1 A; only meaningful in .tran.

---

## 10. J - JFET

Source: LTspice Help: jjfet; LTspice Help: circuitelements

Symbol names: NJF, PJF

```spice
Jxxx D G S <model>|<string expression> [area] [off] [temp=T]
```
circuitelements.md summary: `Jxx D G S <model> [area] [off] +[IC=<Vds,Vgs>] [temp=<T>]`

| Name | Default | Unit | Description |
|---|---|---|---|
| area | 1 | - | Number of equivalent parallel devices |
| off | flag | - | Initial-condition hint for DC |
| IC | - | V,V | `IC=Vds,Vgs` initial conditions (only in circuitelements.md summary) |
| temp | global | C | Instance temperature |

- Model types: NJF, PJF (polarity). Parker-Skellern extension of Shichman-Hodges.
- UNCERTAIN: IC= appears only in circuitelements.md, not jjfet.md. m= not documented for J.
- Note jjfet.md model table lists `mfg` default "3.0" (copy error; it is an annotation string).

---

## 11. K - Mutual Inductance

Source: LTspice Help: kmutualinductance; LTspice Help: linductor; LTspice Help: simulatingtransformers

Symbol: none (placed as SPICE directive text).

```spice
Kxxx L1 L2 [L3 ...] <coefficient>
```
- L1, L2, ... are inductor instance names. Coefficient must be in [-1, 1].
- More than two inductors: equivalent to K statements for every pair, e.g. `K1 L1 L2 L3 L4 1.` ==
  six pairwise couplings all with the same coefficient.
- Recommended start at k=1 (no leakage inductance).
- Inductors mentioned in a K statement do NOT get the default 1 mOhm Rser (section 12).
- Changelog XVII 07/16/18: K statements work with inductor names not starting with L.
- Leakage helpers (simulatingtransformers.md): K = sqrt(1 - Lleak/sqrt(L1*L2)); Lleak =
  sqrt(L1*L2)*(1-K*K).
- Background (not from LTspice docs): M = k*sqrt(L1*L2); dot convention = first node of each
  inductor.
- UNCERTAIN: whether K accepts nonlinear (Flux=/hysteretic) inductors. Topology check covers
  physically impossible transformer windings (options topologycheck).

---

## 12. L - Inductor

Source: LTspice Help: linductor; LTspice Help: inductormodels; LTspice Help: options--setsimulatoroptions;
changelog 26.0.0, XVII 05/20/19

Symbol names: IND, IND2

### 12.1 Syntax
```spice
Lxxx n+ n- <inductance> [ic=<value>]
      + [Rser=<value>] [Rpar=<value>]
      + [Cpar=<value>] [m=<value>] [temp=<value>]

Lxxx n+ n- Flux=<expression> ...            ; behavioral, x = inductor current
Lxxx n+ n- Hc=<val> Bs=<val> Br=<val> A=<val> Lm=<val> Lg=<val> N=<val>   ; hysteretic core
```
Nodes: n+, n-. Background: positive current flows into n+ through the inductor to n-.

### 12.2 Equivalent circuit (from help image Inductor.gif)
```
 n+ ──┬─────────┬─────────┐
      │         │         │
     Rpar      Rser      Cpar
      │         │         │
      │    <Inductance>   │
 n- ──┴─────────┴─────────┘
```
Rser in series with the inductance; Rpar and Cpar each directly across the external terminals.

### 12.3 Instance parameters
| Name | Default | Unit | Description |
|---|---|---|---|
| (value) | required | H | Inductance |
| ic | (none) | A | Initial current (OP constraint for .tran/.ac/.noise/.tf/.op; ignored for .dc) |
| Rser | 1 mOhm if not in any K statement and thev_induc=0; else 0 | Ohm | Series resistance |
| Rpar | see note | Ohm | Parallel resistance |
| Cpar | 0 | F | Parallel capacitance |
| m | 1 | - | Number of parallel units |
| tc1 | 0 | 1/C | Linear inductance tempco |
| tc2 | 0 | 1/C^2 | Quadratic inductance tempco (the help's table names this row Tc1 too; a slip) |
| temp | global | C | Instance temperature |

- Default Rser: inductors not named in any K statement get 1 mOhm of series resistance, which lets
  them be integrated in Norton form. Explicit `Rser=0` forces the
  Thevenin form. `.options thev_induc=1` makes Rser=0 the default for all inductors without
  explicit Rser (26.0.0; replaces the Hacks setting).
- Default damping: the help says LTspice adds some loss to inductors without Rpar to help switching
  regulator transients, controlled by a Hacks setting that 26.1.1 marks deprecated. Oracle
  (oracle-answers.md OQ-A9): the implicit shunt is a conductance of 1e-12/L (Rpar = L*1e12) in `.op`
  and `.tran`, absent in `.ac`; an explicit Rpar replaces it.
- UNCERTAIN: the help's introduction speaks of series inductance, but inductors have no Lser.
- UNCERTAIN: whether tc1/tc2 use (T - tnom) like resistors.

### 12.4 Behavioral (Flux=) inductor
- `L1 N001 0 Flux=1m*tanh(5*x)` where `x` is the inductor current; expression gives flux linkage.
  V = d(Flux)/dt (background).
- Rpar supported for flux inductors (changelog XVII 05/20/19).

### 12.5 Hysteretic core (Chan model, extended per US 7,502,723)
| Name | Unit | Description |
|---|---|---|
| Hc | A-turns/m | Coercive field |
| Br | T | Remanent flux density |
| Bs | T | Saturation flux density |
| Lm | m | Magnetic length excluding gap |
| Lg | m | Gap length |
| A | m^2 | Cross-sectional area |
| N | - | Number of turns |

Major loop (from help images Dupform.gif / Ddnform.gif):
```
Bup(H) = Bs * (H + Hc) / (|H + Hc| + Hc*(Bs/Br - 1)) + mu0*H
Bdn(H) = Bs * (H - Hc) / (|H - Hc| + Hc*(Bs/Br - 1)) + mu0*H
Bmag(H) = 0.5*(Bup(H) + Bdn(H))     ; initial magnetization curve
```
Minor loops via translations per the Chan reference. With a non-zero gap, H is solved for core and
gap assuming uniform cross section. UNCERTAIN: defaults of Lm, Lg, A, N; exact minor-loop algorithm
(proprietary, needs RE).

---

## 13. M - MOSFET

Source: LTspice Help: mmosfet; LTspice Help: circuitelements; LTspice Help: options--setsimulatoroptions

Symbol names: NMOS, NMOS3, PMOS, PMOS3

### 13.1 Monolithic MOSFET
```spice
Mxxx Nd Ng Ns Nb <model>|<string expression> [m=<value>] [L=<len>]
      + [W=<width>] [AD=<area>] [AS=<area>]
      + [PD=<perim>] [PS=<perim>] [NRD=<value>]
      + [NRS=<value>] [off] [IC=<Vds, Vgs, Vbs>]
      + [temp=<T>]
```
| Name | Default | Unit | Description |
|---|---|---|---|
| m | 1 | - | Parallel multiplier |
| L | model L, else .options defl (100 um) | m | Channel length |
| W | model W, else .options defw (100 um) | m | Channel width |
| AD | model Ad, else defad (0) | m^2 | Drain diffusion area |
| AS | model As, else defas (0) | m^2 | Source diffusion area |
| PD | 0 | m | Drain junction perimeter |
| PS | 0 | m | Source junction perimeter |
| NRD | 1 (text) / 0 (model table) | squares | Drain squares (multiplies RSH) |
| NRS | 1 (text) / 0 (model table) | squares | Source squares |
| off | flag | - | Initial condition for DC analysis |
| IC | - | V,V,V | `IC=Vds,Vgs,Vbs`, for use with UIC |
| temp | global | C | Instance temperature; ONLY valid for levels 1,2,3,6 (not BSIM levels 4,5,8) |

UNCERTAIN: NRD/NRS default: the help text says 1, its model-parameter table says 0.

Model types NMOS / PMOS; LEVEL selects model (1 default, 2, 3, 4, 5, 6, 7/8/49 BSIM3v3.3.0,
9 BSIMSOI3.2, 12/44/55 EKV 2.6, 14/54 BSIM4.6.1, 73 HiSIMHV 1.2).
Model binning: models named `basename.id` selected by Lmin/Lmax/Wmin/Wmax in netlist order;
naming the full name suppresses binning; AKO cannot alias a whole bin set.
Changelog 24.1.10: binning silently ignored if only one model.

### 13.2 VDMOS (vertical double-diffused power MOSFET)
```spice
Mxxx Nd Ng Ns <model>|<string expression> [L=<len>] [W=<width>]
      + [M=<area>] [m=<value>] [off]
      + [IC=<Vds, Vgs, Vbs>] [temp=<T>]
```
- 3 nodes; model type VDMOS (N-channel default, `pchan` flag for P-channel).
- L, W default to 1 (scaling, unitless per model table).
- Oracle (answers.md, VDMOS): a 4th node must be the source node; a 5th node is an error.
- UNCERTAIN: syntax lists both `M=<area>` and `m=<value>`; LTspice is case-insensitive, so these are
  the same keyword. Probably both mean the parallel multiplier. Test.
- Body diode connected across source-drain outside Rs/Rd. Cgd model: Vgd>0 tanh, Vgd<0 atan, between
  Cgdmin and Cgdmax with parameter a.
- Node-count resolution (oracle, OQ-X10): the first token that names a defined model is the model;
  `M1 d g 0 NM` with an NMOS model is an error ("Node or model name expected.").

---

## 14. O - Lossy Transmission Line (LTRA)

Source: LTspice Help: olossytransmissionline

Symbol name: LTLINE

```spice
Oxxx L+ L- R+ R- <model>|<string expression>
```
- Port 1: L+, L-; port 2: R+, R-. (Text refers to them as N1..N4.)
- Model type `LTRA`, required. Single-conductor lossy line.
- Model parameters: R, L, G, C (per unit length, default 0), Len (number of unit lengths, default 0),
  Rel (1), Abs (1), flags NoStepLimit, NoControl, LinInterp, MixedInterp, TruncNr, TruncDontCut;
  CompactRel (RELTOL), CompactAbs (ABSTOL). `.options trytocompact` controls history compaction.
- No instance parameters documented.

---

## 15. Q - Bipolar Transistor

Source: LTspice Help: qbipolartransistor; LTspice Help: circuitelements

Symbol names: NPN, PNP, NPN2, PNP2

```spice
Qxxx Collector Base Emitter [Substrate Node] <model>|<string expression> [area] [off] [temp=<T>]
```
circuitelements.md summary: `Qxx C B E [S] <model> [area] [off] [IC=Vbe,Vce][temp=<T>]`

| Name | Default | Unit | Description |
|---|---|---|---|
| area | 1 | - | Area factor |
| off | flag | - | DC initial-condition hint |
| IC | - | V,V | `IC=Vbe,Vce` (only in circuitelements.md summary) |
| temp | global | C | Instance temperature |

- Model types NPN, PNP. Level selects: default modified Gummel-Poon; level=9 (or 4) VBIC 1.2;
  level=504 MEXTRAM 504. VBIC model also has `dtemp` (Local temperature difference) as a MODEL
  parameter.
- UNCERTAIN: optional substrate node vs model name is resolved positionally (4 vs 5 tokens before
  params); for a string-expression model name the rule is unclear. Default substrate connection when
  omitted is undocumented (background: ground).
- UNCERTAIN: m= is not documented for Q.

---

## 16. R - Resistor

Source: LTspice Help: rresistor

Symbol names: RES, RES2

```spice
Rxxx n1 n2 <value> [tc=tc1, tc2, ...] [temp=<value>]
```
| Name | Default | Unit | Description |
|---|---|---|---|
| (value) | required | Ohm | Resistance R0 at nominal temperature |
| tc | 0 | 1/C, 1/C^2, ... | Comma-separated list of polynomial tempcos (any length) |
| temp | global | C | Instance temperature |

- R = R0 * (1 + dt*tc1 + dt^2*tc2 + dt^3*tc3 + ...), dt = instance temperature - nominal
  temperature (the model tnom, else the global tnom; oracle, answers.md).
- Oracle: `tc1=` and `tc2=` are also accepted as separate instance keywords (`tc2=` alone gives a
  pure quadratic tempco; answers.md).
- UNCERTAIN: `m=`, `noiseless`, `dtemp`, `R=` keyword form, expression-valued resistance (e.g.
  `R=V(a)*1k`) are NOT documented for R in LTspice help. Do not assume support without testing.
- Background: positional value expressions require braces (`{...}`) per section 0.7.

---

## 17. S - Voltage-Controlled Switch

Source: LTspice Help: svoltagecontrolledswitch

Symbol name: SW

```spice
Sxxx n1 n2 nc+ nc- <model>|<string expression> [on,off]
```
- Switch between n1 and n2; control voltage V(nc+,nc-).
- `on`/`off`: initial state flag. UNCERTAIN: exact semantics (background: initial state for the
  hysteretic switch during OP).
- Model type `SW`: Vt (0), Vh (0), Ron (1), Roff (1/Gmin), Lser (0), Vser (0), Ilimit (infinite);
  level 2 adds oneway flag, epsilon, Ilimit default 10 A.
- Vh=0: hard switch at Vt; Vh>0: hysteresis with trips at Vt-Vh and Vt+Vh (Vh is half the
  hysteresis width); Vh<0: smooth transition between Vt-|Vh| and Vt+|Vh| via a low-order polynomial
  fit to log conductance.
- Level 2: g(Vc) = exp(A*atan((Vc-Vt)/|Vh|) + B), A = ln(Roff/Ron)/pi, B = ln(1/(Roff*Ron))/2;
  I(V) = Ilimit*tanh(g(Vc)*V).

---

## 18. T - Lossless Transmission Line

Source: LTspice Help: tlosslesstransmissionline

Symbol name: TLINE

```spice
Txxx L+ L- R+ R- Zo=<value> Td=<value>
```
| Name | Default | Unit | Description |
|---|---|---|---|
| Zo | required | Ohm | Characteristic impedance |
| Td | required | s | Propagation delay (defines the length) |

- Models only one propagation mode. If all four nodes are distinct, two modes may be excited; use two
  T elements (examples/Educational/TransmissionLineInverter.asc).
- UNCERTAIN: SPICE `F=`/`NL=` alternative length spec and `IC=` are not documented (background:
  Berkeley SPICE supports them).

---

## 19. U - Uniform RC Line

Source: LTspice Help: uuniformrc-line

Symbol name: URC

```spice
Uxxx N1 N2 Ncom <model>|<string expression> L=<len> [N=<lumps>]
```
| Name | Default | Unit | Description |
|---|---|---|---|
| L | required | m | Length of RC line |
| N | auto | - | Number of lumped segments (guessed if omitted) |

- N1, N2: line ends; Ncom: node to which capacitances connect.
- Model type `URC`: K (2.0), Fmax (1G), Rperl (1K), Cperl (1e-15), Isperl (0), Rsperl (0). Expanded
  into RC segments in geometric progression (ratio K) increasing toward the middle; with Isperl != 0
  capacitors become reverse-biased diodes.

---

## 20. V - Independent Voltage Source

Source: LTspice Help: vvoltagesource; LTspice Help: convergence; LTspice Help: net--computenetworkparametersina;
changelog

Symbol names: VOLTAGE, BATTERY

### 20.1 Syntax forms
```spice
Vxxx n+ n- <voltage> [AC=<amplitude>] [Rser=<value>] [Cpar=<value>]
Vxxx n+ n- PULSE(V1 V2 Tdelay Trise Tfall Ton Tperiod Ncycles) [Trigger=<expression> [tripdv=<value>] [tripdt=<value>]]
Vxxx n+ n- SINE(Voffset Vamp Freq Td Theta Phi Ncycles) [Trigger=<expression> [tripdv=<value>] [tripdt=<value>]]
Vxxx n+ n- EXP(V1 V2 Td1 Tau1 Td2 Tau2) [Trigger=<expression> [tripdv=<value>] [tripdt=<value>]]
Vxxx n+ n- SFFM(Voff Vamp Fcar MDI Fsig) [Trigger=<expression> [tripdv=<value>] [tripdt=<value>]]
Vxxx n+ n- PWL [TIME_SCALE_FACTOR=<time_factor>] [VALUE_SCALE_FACTOR=<value_factor>] PwlSpec [ PwlSpec [ ... ] ]
      + [Trigger=<expression> [tripdv=<value>] [tripdt=<value>]]
Vxxx n+ n- wavefile=<filename> [chan=<nnn>]
```
Nodes: n+ (positive), n- (negative); V(n+) - V(n-) = value.
Current I(Vxxx): background (not from LTspice docs) SPICE convention is positive current flowing
into n+ through the source and out of n-. This is the current used by F/H/W sensing and `I(V)` in
expressions.

### 20.2 Equivalent circuit (from help image Voltage.gif)
```
 n+ ──┬───────────┐
      │           │
     Rser        Cpar
      │           │
    (+V-)         │
 n- ──┴───────────┘
```
Rser in series with the ideal source; Cpar directly across the external terminals.

### 20.3 Instance parameters
| Name | Default | Unit | Description |
|---|---|---|---|
| (value) | 0 | V | DC value |
| AC | 0 | V | AC-analysis amplitude. UNCERTAIN: optional AC phase not documented |
| Rser | 0 | Ohm | Series resistance |
| Cpar | 0 | F | Parallel capacitance |
| Trigger | (none) | expression | Restart trigger for time-dependent forms |
| tripdv | (none) | - | Step rejection for Trigger expression |
| tripdt | (none) | s | Step rejection for Trigger expression |
| wavefile | - | path | .wav input |
| chan | 0 | - | .wav channel 0..65535 |

- If Rser is specified, the source cannot be used as a sense element for F, H or W (its current can
  still be plotted).
- `.net` uses Rser of the input voltage source as default port termination.
- Convergence tip: add `rser` and `cpar` to signal sources (not to power-supply inputs).
- UNCERTAIN: whether `AC=` / `Rser` / `Cpar` may be combined with time-dependent forms on one line
  (the assistant reference TROUBLESHOOTING shows `PULSE(...) Rser=1 Cpar=1p`, so Rser/Cpar yes; oracle:
  I(V) includes the Cpar current).
- UNCERTAIN: the classic SPICE `DC <val>` keyword and `AC <mag> [<phase>]` (space-separated) forms
  are not documented in the LTspice help (background: widely used in third-party netlists).

### 20.4 PULSE
```
PULSE(V1 V2 Tdelay Trise Tfall Ton Tperiod Ncycles)
```
| Pos | Name (table) | Unit | Description |
|---|---|---|---|
| 1 | Voff | V | Initial value |
| 2 | Von | V | Pulsed value |
| 3 | Tdelay | s | Delay |
| 4 | Tr (Trise) | s | Rise time |
| 5 | Tf (Tfall) | s | Fall time |
| 6 | Ton | s | On time |
| 7 | Tperiod | s | Period |
| 8 | Ncycles | cycles | Number of cycles; omit for free-running |

- The syntax line uses V1/V2 but the table names them Voff/Von.
- Changelog XVII 05/24/19: PULSE() with fewer than five required coefficients is an error (use PWL
  for steps). UNCERTAIN: so V1..Trise..Tfall (5) are the required minimum; defaults of omitted
  Ton/Tperiod are undocumented (background: SPICE defaults PW=TSTOP, PER=TSTOP; zero Tr/Tf replaced
  by TSTEP in Berkeley SPICE; LTspice behavior unknown).
- Changelog XVII 05/06-07/19 resolved some ambiguous PULSE() parameter combinations. Oracle
  (answers.md): when Trise+Ton+Tfall exceeds Tperiod, the period becomes Trise+Ton+Tfall.
- Background: Ton is the time at Von, excluding rise and fall (SPICE PW); after Ncycles the output
  presumably returns to/holds Voff. UNCERTAIN.
- Half-sine edges: the changelog (24.1.10) adds optional smoothed half-sine transitions for PULSE;
  the help does not document them. Oracle (answers.md): `PULSE(0 1 1u 1u 1u 2u 6u) halfsine` makes
  each edge follow (1-cos(pi*x))/2 over the rise or fall time (0.1465 a quarter into a 0 -> 1 rise).
  UNCERTAIN: whether current sources accept it.

### 20.5 SINE
```
SINE(Voffset Vamp Freq Td Theta Phi Ncycles)
```
| Pos | Name | Unit | Description |
|---|---|---|---|
| 1 | Voffset | V | DC offset |
| 2 | Vamp | V | Amplitude |
| 3 | Freq | Hz | Frequency |
| 4 | Td | s | Delay |
| 5 | Theta | 1/s | Damping factor (reciprocal of decay time constant) |
| 6 | Phi | degrees | Phase |
| 7 | Ncycles | cycles | Number of cycles; omit for free-running |

- t < Td: V = Voffset + Vamp*sin(pi*Phi/180)
- Td <= t, before Ncycles complete: V = Voffset + Vamp*exp(-(t-Td)*Theta)*sin(2*pi*Freq*(t-Td) + pi*Phi/180)
- After Ncycles: holds the last value at the moment Ncycles completed. Ncycles need not be integer.
  (Changelog XVII 04/24/18: SINE Ncycles behavior corrected.)
- UNCERTAIN: defaults of omitted trailing params (background: 0) and Freq default (background:
  1/TSTOP). UNCERTAIN: whether `SIN(` is accepted as alias (background: standard SPICE keyword);
  GUI emits `SINE(`.

### 20.6 EXP
```
EXP(V1 V2 Td1 Tau1 Td2 Tau2)
```
- t < Td1: V1
- Td1 <= t < Td2: V1 + (V2-V1)*(1-exp(-(t-Td1)/Tau1))
- t >= Td2: V1 + (V2-V1)*(1-exp(-(t-Td1)/Tau1)) - (V2-V1)*(1-exp(-(t-Td2)/Tau2))
- UNCERTAIN: defaults for omitted params (background SPICE: Td1=0, Tau1=TSTEP, Td2=Td1+TSTEP,
  Tau2=TSTEP).

### 20.7 SFFM
```
SFFM(Voff Vamp Fcar MDI Fsig)
```
- V = Voff + Vamp*sin(2*pi*Fcar*t + MDI*sin(2*pi*Fsig*t)).
- UNCERTAIN: defaults; no delay or phase parameters documented.

### 20.8 PWL
```
PWL [TIME_SCALE_FACTOR=<time_factor>] [VALUE_SCALE_FACTOR=<value_factor>] PwlSpec [ PwlSpec [ ... ] ]
```
PwlSpec is any of:
- `(<time>, <value> [, <time>, <value> [, ...]])` - data points, linearly interpolated.
  Commas or whitespace separate numbers (LTspice Help: step example `PWL(0 0.5 1m 0.5 ...)`).
- `REPEAT FOR <n> PwlSpec ENDREPEAT` - repeat n times.
- `REPEAT FOREVER PwlSpec ENDREPEAT` - repeat until end of simulation.
- `FILE=<filename>` - points from a file (absolute or relative to the netlist directory; double quotes
  for spaces). Whitespace/comma separated, multiple lines, SPICE engineering notation and comments
  allowed. Files > 2 GiB: high-speed parser accepting only plain floats separated by whitespace,
  comma or newline, no comments.
- `SCOPEDATA=<filename>` - points from a file; only plain floats, no comments; leading `+` has no
  special meaning; negative x values discarded; pairs with identical x are averaged.
  Since 24.1.10 the filename may be a string parameter.

Rules:
- TIME_SCALE_FACTOR scales all times; VALUE_SCALE_FACTOR scales all values.
- All variants combine and nest indefinitely.
- A time value starting with `+` is relative to the previous time point; works for expressions
  (`+10u`, `+{PARAM/23+1n}`).
- Points shifted by REPEAT or Trigger are relative to their respective start time. Example
  `REPEAT FOR 3 (1,10,3,30) ENDREPEAT` gives (1,10),(3,30),(4,10),(6,30),(7,10),(9,30) - each repetition
  starts at the end time of the previous one (3, then 6).
- `REPEAT FOR 3 (0,0,1,10) ENDREPEAT` is ill-formed (error): first time is 0 but its value differs
  from the last value.
- Before the first time point: first value; after the last: last value.
- Changelog 24.1.10: if FILE= data is non-monotonic, automatic fallback to SCOPEDATA behavior with
  a log warning.
- UNCERTAIN: how REPEAT handles a first time point > 0 (example implies offset = end of previous
  repetition, not start + period). UNCERTAIN: equal consecutive times (step) handling in plain PWL.
- Current-source PWL: identical except no Trigger.

### 20.9 Trigger
- Optional expression, continuously evaluated and converted to Boolean (>0.5 => true). Each
  false->true transition restarts the entire sequence. While false, the source outputs the first value
  of the sequence. tripdv/tripdt reject a step if the trigger expression changes by more than tripdv in
  tripdt seconds.
- Documented on V PULSE, SINE, EXP, SFFM, PWL. Not for wavefile. Not for I sources (PWL explicitly; others
  by omission).
- UNCERTAIN: what the held first value is for SINE/EXP/SFFM (presumably the value at local t=0).

### 20.10 wavefile
- `wavefile=<filename> [chan=<nnn>]`; path absolute or relative to the schematic/netlist directory;
  double quotes for spaces; up to 65536 channels (0..65535), default 0; full scale -1 V..+1 V.
  Only meaningful in .tran. UNCERTAIN: value outside .tran (presumably 0 / first sample).

---

## 21. W - Current-Controlled Switch

Source: LTspice Help: wcurrentcontrolledswitch

Symbol name: CSW

```spice
Wxxx n1 n2 Vnam <model>|<string expression> [on,off]
```
- Switch between n1 and n2 controlled by the current through voltage source Vnam (Vnam must not have
  Rser).
- Model type `CSW`: It (0), Ih (0), Ron (1), Roff (1/Gmin). Same three hysteresis modes as S, using
  currents (It-Ih, It+Ih).
- UNCERTAIN: Lser, Vser, Ilimit, level 2 for CSW are not documented.

---

## 22. X - Subcircuit Instance

Source: LTspice Help: xsubcircuit; LTspice Help: subckt--defineasubcircuit; LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE

```spice
Xxxx n1 n2 n3... <subckt name>|<string expression> [<parameter>=<expression>]
```
- Nodes map positionally to the .subckt ports. Parameters override subcircuit defaults.
- Subcircuit name may be a string expression: `.param name="divider"` then `X1 in out 0 {name} top=9K bot=1K`.
- Flattened before simulation; no size limit.
- Oracle (oracle-answers.md): a node/pin count mismatch is fatal, e.g. `Number of nodes (2) does
  not match number of pins (1) of sub-circuit "sub".`
- Changelog 24.1.10: syntax errors inside unused subckt definitions in libraries are ignored unless
  instantiated.
- UNCERTAIN: `params:` keyword (PSpice style) acceptance and instance `m=` multiplier are not
  documented.
- `;§pnba` trailing comment lists pin names (comment only, the assistant reference).

---

## 23. Z - MESFET and IGBT

Source: LTspice Help: zmesfetandigbt

Symbol names: MESFET, NIGBT, PIGBT

```spice
Zxxx D G S <model>|<string expression> [area] [m=<value>] [off] [temp=<value>]
Zxxx C G E MNAME [area] [m=<value>] [off] [temp=<value>]
      .model MNAME NIGBT
```
| Name | Default | Unit | Description |
|---|---|---|---|
| area | 1 | - | Area factor |
| m | 1 | - | Parallel multiplier |
| off | flag | - | DC initial condition hint |
| temp | global | C | Instance temperature |

- Disambiguation between MESFET and IGBT is by model type: NMF/PMF (Statz MESFET), NIGBT/PIGBT
  (Hefner-based IGBT).
- UNCERTAIN: circuitelements.md lists `[IC=<Vds,Vgs>]` for Z; zmesfetandigbt.md does not.
- UNCERTAIN: IGBT model param `area` (default 1e-5 m^2) vs instance `area` factor interaction.

---

## 24. @ - Frequency Response Analyzer (FRA)

Source: LTspice Help: fra_device; LTspice Help: dotfra; LTspice Help: circuitelements;
LTspice assistant reference: CIRCUIT-ELEMENTS-REFERENCE, LTspice assistant reference: FAQ-AND-TIPS

Symbol name: FRA

```spice
@xxx in out [zm] fstart=<val> fend=<val> [delay=<val>] [oct=<val>] [fcoarse=<val>] [nmax=<val>] [[pp0=<val>] [[pp1=<val>] [f0=<val>f1=<val>]]] [tavgmin=<val>] [tsettle=<val>] [rpar=<val>] [flist=<values>] [acmag=<val>] [acphase=<val>] [refnode=<netname>] [intnode=<netname>]
```
Nodes: in, out. Assistant-ref: OUT goes to the low-impedance side of the loop break, IN to the
high-impedance side.
Modes: default gain analysis (voltage stimulus, absolute voltage at each terminal); `zm` keyword =>
impedance analysis (current stimulus, voltage across terminals).

| Name | Default | Unit | Description |
|---|---|---|---|
| zm | flag | - | Impedance analysis mode |
| delay | 0 | s | Stimulus start time |
| fstart | required | Hz | Sweep start |
| fend | required | Hz | Sweep end |
| oct | 4 | points/octave | Supported: 0.25, 0.5, 1, 2, 3, 4 |
| fcoarse | (none) | Hz | Below fcoarse at most one point per octave |
| flist | (none) | Hz | List of specific frequencies (applied individually) |
| nmax | 1 | - | Max simultaneously injected harmonics; integer or freq-value pairs |
| pp0 | 1 mV (gain) / 10 mA (impedance) | V or A | Amplitude (below f0 if f0 given) |
| pp1 | (none) | V or A | Amplitude above f1 |
| f0 | (none) | Hz | Max frequency for pp0 |
| f1 | (none) | Hz | Min frequency for pp1 |
| pp | (none) | Hz,V pairs | Piecewise-log amplitude vs frequency, e.g. `pp=1k 10m 10k 1m` |
| tavgmin | 0 | s | Minimum analysis time per frequency (integer periods) |
| tsettle | 10/fend | s | Settling time before analysis at each frequency |
| rpar | 1m (gain) / 1T (impedance) | Ohm | Parallel resistance |
| acmag | 0 | A | AC magnitude (.ac only) |
| acphase | 0 | deg | AC phase (.ac only; the help table labels it as a magnitude, a slip) |
| ac | 0,0 | A,deg | AC magnitude,phase pair (.ac only) |
| enabled | 1 | 0/1 | Analyzer enable |
| refnode | 0 | node | Reference node for gain analysis (not for impedance) |
| intnode | (none) | node | Intermediate node for additional gain analysis |

- pp0/pp1/f0/f1 amplitude interpolated logarithmically between (f0,pp0) and (f1,pp1).
- With nmax>1, total amplitude scaled to the specified pp. The help puts the point of diminishing
  returns at nmax above 8, the assistant reference at 4. Conflict noted; help wins.
- UNCERTAIN / conflict: LTspice Help: circuitelements summary names amplitude params `vpp0`/`vpp1`;
  fra_device.md uses `pp0`/`pp1`. Possibly both accepted. Test.
- Results: `<circuit>.fra_<fra_instance_name>.raw`.

---

## 25. & - Frequency Response Analysis Probe

Source: LTspice Help: fra_probe

Symbol name: FRAPROBE

```spice
&xxx o+ o- i+ i-
```
- No parameters. Result = V(o+,o-)/V(i+,i-) vs frequency, saved as signal `probe_<fraprobe_instance_name>`
  in the FRA raw file.
- Associated with FRA device by instance name suffix: `&1` <-> `@1`, `&2` <-> `@2`.
- UNCERTAIN: association when there is exactly one @ device and the probe name does not match
  (likely associated with the single device).

---

## 26. N, P, Y - Unused / undocumented letters

Source: LTspice Help: generalstructureandconventions (letter table omits them),
LTspice Help: circuitelements, oracle runs

- Not documented; not in either letter table.
- Oracle: `N` is rejected ("Expected device instantiation or directive here."); `P` (CPL) and `Y`
  (TXL) are the KSPICE coupled and single lossy lines (answers.md). See 0.2.

---

## 27. Cross-element conflicts and errata summary

| Item | Help | assistant reference / other | Resolution |
|---|---|---|---|
| Schmitt Vh sign | not stated | must be positive | Vh > 0 required |
| Trigger on I sources | I PWL explicitly not supported | claims every time-dependent source supports it (V section) | Not supported on I (oracle: "Unknown parameter") |
| B R=/P= params | ic, tripdv, tripdt, Rpar (R=), vprx (P=) | R=/P= shown without them | help wins |
| FRA nmax saturation | >8 little benefit | >4 little benefit | help wins (advisory only) |
| FRA amplitude names | pp0/pp1 (fra_device) vs vpp0/vpp1 (circuitelements) | pp0/pp1 | UNCERTAIN |
| L tempcos | table lists Tc1 twice | tc1, tc2 | treat second as tc2 |
| F/G value= | likened to a B voltage source | - | F/G produce currents |
| MOS NRD/NRS default | prose 1, table 0 | - | UNCERTAIN |
| J/Q/Z IC= | only in circuitelements.md | - | UNCERTAIN; accept |
| VDMOS M= vs m= | both listed | - | case-insensitive duplicate |
| Inductor min damping | Hacks setting | Hacks deprecated in 26.1.1; thev_induc option | UNCERTAIN |
