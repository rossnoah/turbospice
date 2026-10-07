# Open questions: behaviors to determine empirically against LTspice 26.1.1

Each entry: ID, question, why it matters, and a proposed minimal test netlist for the differential
harness (run LTspice in batch mode, e.g. `LTspice -b file.cir` / `-Run -b`, then compare `.log`
(.meas/.op output, errors, warnings) and `.raw`). Unless noted, a netlist's first line is the title.
Use `.op` + `.meas`/`.print`-style probes so results land in the log. Suggested convention: every
test prints values via `.meas op <name> find <expr>` (for `.op`) or `.meas tran ... at=...`.

Status markers (oracle runs against LTspice 26.1.1; evidence in `oracle-answers.md`): ANSWERED / PARTIAL / OPEN / NEEDS GUI.

Priority: **P1** = affects parsing of common real-world netlists/models; **P2** = numerical semantics;
**P3** = corner cases.

---

## L. Lexical / parsing

**OQ-L1 [ANSWERED: see oracle-answers.md] (P1) Comment characters.** Are `$` and `//` inline comments? Does `;` inside `"..."` or `{...}`
end the line? Does a `*` line break a `+` continuation run?
```spice
title
V1 a 0 1 $ hspice comment
R1 a 0 1k ; normal
.param s="a;b"
R2 a 0 {1k
* interleaved comment
+ *2}
.op
.meas op ia find I(R2)
.end
```
Expect: errors/warnings text and whether R2 = 2k.

**OQ-L2 [ANSWERED: see oracle-answers.md] (P1) Continuation joining.** Is a space inserted when joining `+` lines?
```spice
title
V1 a 0 1
R1 a 0 1
+k
.op
.meas op i find I(R1)
.end
```
If `I(R1)`=1mA, no space (`1k`); if 1A then a space was inserted and `k` was a separate (ignored?) token or error.

**OQ-L3 [ANSWERED: see oracle-answers.md] (P1) Commas as whitespace** in positional fields: `R1 a,0,1k`, `V1 a 0 PULSE(0,1,0,1n,1n,1u,2u)`, `.tran 0,1m`.

**OQ-L4 [ANSWERED: see oracle-answers.md] (P2) Apostrophe expressions.** `R1 a 0 '2*x'`, `.param y='x*2'`, `C1 a 0 'x' ic='1'`.

**OQ-L5 [PARTIAL: see oracle-answers.md] (P3) Undocumented element letters** `N`, `P`, `Y`: error, warning, or ignored? Netlist with `N1 a 0 1k` and `Y1 a 0 1`.

**OQ-L6 [NEEDS GUI: not run] (P2) Element names not starting with their letter.** In netlists produced from schematics, what prefixing happens (`LT1`?) and do `I(T1)`/`K1 T1 T2 1` resolve? Test via GUI netlister (`-netlist`) on a schematic with an inductor named `T1`.

**OQ-L7 [ANSWERED: see oracle-answers.md] (P1) Multiplier edge cases.** Values of: `1a`, `1atto`, `1x`, `1mil`, `1mils`, `1milli`, `1min`, `1mega`, `1megohm`, `1MEGHz`, `1Mohm`, `1g`, `1t`, `1ff`, `1uF`, `1µ`, `1μ`, `1e3k`, `1e-3meg`, `.5`, `5.`, `+5`, `−5` (U+2212).
```spice
title
.param a1=1a a2=1x a3=1mils a4=1min a5=1mega a6=1megohm a7=1e3k a8=1e-3meg a9=1ff
V1 n 0 1
B1 o1 0 V=a1
... (one B per param)
.op
.meas op r1 find V(o1)
.end
```
Also repeat with `.options reject_number_tails` to see which are errors. Also test the same literals as positional element values (`R1 a 0 1megohm`) since param and element-value lexers may differ.

**OQ-L8 [ANSWERED: see oracle-answers.md] (P1) Embedded multiplier ("3k4") forms.** `1k5`, `4u7`, `2Meg2`, `1m5`, `1mil5`, `6K34e3`, `1k5V`, `1.2k3`, `1k05`, `1k5k`.

**OQ-L9 [ANSWERED: see oracle-answers.md] (P2) Number tails with non-letters.** `10_`, `10Ω`, `10°`, `10V2`, `10%`, `1k-`.

**OQ-L10 [ANSWERED: see oracle-answers.md] (P3) Numeric param as node name.** `.param n=3` then `R1 {n} 0 1k` -> node "3"? `.param n=2.5`?

**OQ-L11 [ANSWERED: see oracle-answers.md] (P2) Legal node-name characters.** Nodes named `a-b`, `a+b`, `a/b`, `a.b`, `a:b`, `a#b`, `a%b`, `a"b`, `a=b`, unicode `Ω1`, `ä` vs `Ä` (case folding), `ﬃ` ligature (case fold to "ffi").

**OQ-L12 [ANSWERED: see oracle-answers.md] (P1) Bare identifiers as positional values.** `.param r=1k` then `R1 a 0 r` (no braces). Error, 0, or 1k? Also `V1 a 0 PULSE(0 vhi 0 1n 1n 1u 2u)` with bare `vhi`.

**OQ-L13 [PARTIAL: see oracle-answers.md] (P3) Path separators** on Mac build: `.include sub/dir/file.lib` vs `sub\dir\file.lib`.

**OQ-L14 [ANSWERED: see oracle-answers.md] (P2) Title line.** Confirm an element on line 1 is ignored even if it looks like an element; also with a UTF-8 BOM before it.

**OQ-L15 [ANSWERED: see oracle-answers.md] (P2) Case folding across Unicode.** `.param Straße=1` referenced as `STRASSE`; `µ` vs `μ` node names (`nµ` and `nμ` same node?).

**OQ-L16 [ANSWERED: see oracle-answers.md] (P1) Duplicate definitions.** Two different `.model D1 D(...)` cards (error text; with `allow_ambiguous_models` which wins); duplicate `.param x=1` / `.param x=2` at top level in the same file (error? last wins?); duplicate element names `R1`/`r1`.

## H. Hierarchy / naming

**OQ-H1 [ANSWERED: see oracle-answers.md] (P1) Name mangling.** Exact hierarchical names in `.raw`/`.log` for nested subckts: `V(x1:x2:n1)` vs `V(X1:X2:N1)`, devices `I(x1:R1)` vs `I(R:x1:1)` (SPICE3 style). Run a 2-level hierarchy, list variables in raw header.

**OQ-H2 [ANSWERED: see oracle-answers.md] (P2) Subcircuit pin currents** `Ix(x1:A)` naming in raw and in `.meas`.

**OQ-H3 [ANSWERED: see oracle-answers.md] (P1) Parameter precedence.** For `.subckt sub a b params: p=1` with local `.param p=2` and instance `X1 a b sub p=3`, and a global `.param p=4`: which value is used? Repeat with each omitted.

**OQ-H4 [ANSWERED: see oracle-answers.md] (P2) Subckt scoping of `.model` and nested `.subckt` definitions** (model defined inside subckt shadows global?).

**OQ-H5 [ANSWERED: see oracle-answers.md] (P2) Global nodes inside subckts**: `$G_VDD`, `.global VDD`, and `GND`/`0` inside subckt; node `COM` not special.

## E. Expressions

**OQ-E1 [ANSWERED: see oracle-answers.md] (P2) Number suffixes inside expressions.** `.param a={2*1k5}`, `{10V*2}`, `{1meg/2}`.

**OQ-E2 [ANSWERED: see oracle-answers.md] (P3) `π` identifier** in `.param` and B-source.

**OQ-E3 [ANSWERED: see oracle-answers.md] (P1) Ternary operator** precedence and nesting: `{1 ? 2 : 3 + 10}` (=2 or 2?), `{0 ? 1 : 0 ? 2 : 3}`, `{1 > 0 ? 5 : 6}`, `{x1:y}` colon ambiguity in subckt context.

**OQ-E4 [ANSWERED: see oracle-answers.md] (P1) Unary minus vs `**`.**
```spice
title
.param x=2
.param a=-2**2 b=-x**2 c=0-2**2 d=2**-1 e=-(2)**2
B1 a 0 V=a
B2 b 0 V=b
B3 c 0 V=c
B4 d 0 V=d
B5 e 0 V=e
.op
.meas op ra find V(a)
.meas op rb find V(b)
.meas op rc find V(c)
.meas op rd find V(d)
.meas op re find V(e)
.end
```
Repeat with the same expressions directly in B-source `V=` (behavioral evaluator may differ from param evaluator).

**OQ-E5 [ANSWERED: see oracle-answers.md] (P2) `==`, `!=`, `<>`, `≠`, `≥` in `.param`** context.

**OQ-E6 [ANSWERED: see oracle-answers.md] (P1) `**` associativity.** `2**3**2` -> 64 (left) or 512 (right).

**OQ-E7 [ANSWERED: see oracle-answers.md] (P1) Boolean operator precedence grouping.** `1 | 0 & 0` (left-to-right same level -> 0; C-like -> 1); `1 ^ 1 & 0`; `0 & 1 | 1`; `2 > 1 & 1`; `1 + 1 > 1` (comparison below arithmetic).

**OQ-E8 [PARTIAL: see oracle-answers.md] (P3) Number->string formatting.** `.param s = "" + 1.5`, `"" + 1e-9`, `"" + 1/3`, `"" + 1000000` used as node names or `.meas` text; observe in log with `.options logparams`.

**OQ-E9 [ANSWERED: see oracle-answers.md] (P1) Caret.** In `.param`, B-source, E `value=`, model card params, `.meas`, and Laplace: `2^3` -> 0 if Boolean XOR (both operands > 0.5, XOR(1,1) = 0) vs 8 if power; also `0^1` (XOR -> 1, power -> 0). Capture warnings in log; check `.options no_caret_warning` silences them.
```spice
title
.param p=2^3
B1 a 0 V=2^3
B2 b 0 V=p
E1 c 0 value={2^3}
.op
.meas op ra find V(a)
.meas op rb find V(b)
.meas op rc find V(c)
.end
```

**OQ-E10 [ANSWERED: see oracle-answers.md] (P2) Negative base power.** `(-8)**(1/3)`, `(-2)**3`, `(-2)**2.5`, `pow(-8,1/3)`, `pwr(-8,1/3)`, `(-1)**0.25`, `0**0`, `0**-1`, `sqrt(-4)` in param vs B vs waveform viewer.

**OQ-E11 [ANSWERED: see oracle-answers.md] (P1) Rounding/remainder conventions.** `int(-2.5)`, `int(2.7)`, `round(2.5)`, `round(-2.5)`, `round(0.5)`, `floor(-0.5)`, `mod(-7,3)`, `-7%3`, `mod(7,-3)`, `mod(5.5,2)`, `sgn(0)`, `select(1.5,"a","b","c")`, `select(-1,...)`, `select(5,...)` (out of range).

**OQ-E12 [ANSWERED: see oracle-answers.md] (P2) Smooth limiters.** Sample `dnlim(x,0,1)` and `uplim(x,0,1)` for x in [-3,3] with a `.dc` sweep of a source feeding a B-source; fit the transition polynomial. Same for `P=` source vprx smoothing.

**OQ-E13 [PARTIAL: see oracle-answers.md] (P1) `if()` and ternary evaluation/derivatives.** Does `if(V(a)>0, 1/V(a), 0)` blow up at V(a)=0 (eager evaluation)? Newton derivative through `if`, `u()`, `min/max`, `limit`, `abs`: check convergence behavior with a B-source diode `I=if(V(a)>0, 1e-14*(exp(V(a)/0.025)-1), 0)` (compare iteration counts printed in log).

**OQ-E14 [PARTIAL: see oracle-answers.md] (P2) Random functions.** Is `rand(x)` deterministic across runs and platforms? Values of `rand(0..10)`, `random(0.5)`, `white(1.3)`; `gauss(1)`/`mc(1,0.1)`/`flat(1)` per `.step` run: reproducible between invocations? Seed option? Same value for two instances using the same `.param` (evaluated once) vs inline `{mc(1k,0.1)}` per instance?

**OQ-E15 [ANSWERED: see oracle-answers.md] (P1) table() semantics.** Extrapolation beyond ends; unsorted x; duplicate x (step); odd number of args; behavior in B vs param vs E/G `table=`; file form `table(x, .include "t.txt")` delimiters (whitespace/commas/newlines).
```spice
title
V1 x 0 0
B1 y 0 V=table(V(x), 0,0, 1,10, 2,15)
.dc V1 -1 3 0.25
.end
```
Compare with `E1 y2 0 x 0 table=(0,0,1,10,2,15)`.

**OQ-E16 [ANSWERED: see oracle-answers.md] (P2) ddt/idt numerics.** Is `ddt()` computed with the active integration formula (trap/gear) or backward difference? `idt` reset semantics (`a` level vs edge). Test: B1 with `V=ddt(sin(2*pi*1k*time))` vs analytic; `idt(1, 0, V(r)>0.5)` with a pulse reset.

**OQ-E17 [ANSWERED: see oracle-answers.md] (P2) .meas function set.** Which of `db()`, `mag()`, `ph()`, `re()`, `im()`, `d()`, `conj()`, `real()`, `imag()` are accepted in `.meas` and in which analyses; phase units (degrees).

**OQ-E18 [ANSWERED: see oracle-answers.md] (P3) Recursive `.func`**; `.func` with same name as a builtin (e.g. `.func sqrt(x) {x}`); arity overloading.

**OQ-E19 [ANSWERED: see oracle-answers.md] (P1) Param evaluation timing with `.step`.** `.param a=b*2` `.step param b list 1 2 3`: a recomputed each step (expected yes). `.step param` of a parameter defined inside a subckt.

**OQ-E20 [ANSWERED: see oracle-answers.md] (P2) `freq`/`omega`/`temp`/`time` availability** in B-source during `.ac`/`.op`/`.dc`; `temp` inside B-source; `time` in `.param` (error?).

**OQ-E21 [ANSWERED: see oracle-answers.md] (P1) Device current access exactness.** Compare `B1 o 0 V=I(R1)` vs `V=I(V1)` vs `V=I(L1)` vs `V=I(E1)` in `.ac` (documented: device currents have zero AC component; V-source currents exact). Test circuit: V1 (AC 1) -> R1 1k -> L1 1m -> 0; plot V(o) magnitude in .ac.

**OQ-E22 [OPEN: not yet run] (P2) B-source small-signal model** of `time`, `ddt`, `delay`, `idt` terms in `.ac`.

**OQ-E23 [PARTIAL: see oracle-answers.md] (P2) Laplace expression grammar.** `exp(-s*1u)`, `sqrt(s)`, params, `^`, nested `(s/w0)^2`, non-proper transfer functions (error text), and log-reported window/nfft choices for a few standard filters.

**OQ-E24 [ANSWERED: see oracle-answers.md] (P1) Boolean threshold.** `if(0.5,1,0)` (=0 per docs, strict >), `buf(0.5000001)`, `!0.5`, `u(0)` (=0 per docs).

**OQ-E25 [PARTIAL: see oracle-answers.md] (P2) String param operations.** `"a"+"b"` ok; `"a"*2` error text; `select(1,"a",2)` mixing types; `table("x","x",1)`.

## A. Analysis semantics (from analysis-semantics.md)

**OQ-A1 [OPEN: not yet run] (P2) Newton convergence test and junction limiting.** Compare iteration counts (`.options list`/log statistics) and OP results for a diode string and a BJT amplifier at reltol 1e-3 vs 1e-6; check whether a circuit that converges in SPICE3 with pnjlim also converges in one pass in LTspice.

**OQ-A2 [ANSWERED: see oracle-answers.md] (P2) gmin default in transient.** RC + diode reverse-biased at 10 V: measure the diode current in `.op` and in `.tran` with/without `.options gmin=0`; leakage of 1e-12*V reveals gmin.

**OQ-A3 [PARTIAL: see oracle-answers.md] (P2) OP fallback chain and log messages.** Bistable latch (cross-coupled inverters with no nodeset) and a "hard" circuit (ideal-gate feedback from help:convergence); record log lines for direct Newton, gmin stepping, source stepping, pseudo-transient; repeat with `noopiter`, `gminsteps=0`, `srcsteps=0`, `ptrantau=0` to force each path.

**OQ-A4 [ANSWERED: see oracle-answers.md] (P1) Instance ic= without uic.** `C1 a 0 1u ic=2` with `R1 a 0 1k`, `.tran 1m` (no uic): does V(a) start at 0 (OP) or 2? Same for `L1 ... ic=1m`.
```spice
title
R1 a 0 1k
C1 a 0 1u ic=2
.tran 0 5m
.meas tran v0 find V(a) at=0
.end
```

**OQ-A5 [ANSWERED: see oracle-answers.md] (P2) `startup` ramp shape.** `V1 a 0 5` into `R1 a 0 1k`, `.tran 0 50u 0 10n startup`: sample V(a) at 0, 5u, 10u, 15u, 20u, 25u to determine ramp (linear? smooth?) and exact 20 us duration.

**OQ-A6 [ANSWERED: see oracle-answers.md] (P1) Default max timestep.** `V1 a 0 SINE(0 1 1k)`, `R1 a 0 1`, `.tran 10m` with compression off; count time points in the raw file and the largest dt; compare with Tstop/1024, Tstop/50 (SPICE3), Tstep-based limits; repeat with Tstep given.

**OQ-A7 [OPEN: not yet run] (P1) Integration methods.** LC tank with initial current and Rser=0 (`.options thev_induc=1`): energy drift with trap vs gear vs modtrap; detect Gear order from amplitude decay vs step size; dump raw data for modtrap to fit the 3-point averaging; check which vectors get modtrap correction (V source outputs not).

**OQ-A8 [PARTIAL: see oracle-answers.md] (P2) Timestep control.** RC step response: number of accepted/rejected steps for trtol 1,2,7 and reltol 1e-3,1e-4; time points around PULSE corners (breakpoints hit exactly?).

**OQ-A9 [ANSWERED: see oracle-answers.md] (P1) Inductor implicit parasitics.** `L1 a 0 1m` driven by `I1 0 a PULSE(0 1 0 1n 1n 1u 2u)` (+ `.op` with `V1` in series): measure V(a) DC (reveals Rser=1 mOhm) and ringing/damping (reveals any implicit Rpar). Repeat with `Rser=0`, with `.options thev_induc=1`, and with L1 in a K statement.

**OQ-A10 [ANSWERED: see oracle-answers.md] (P2) Capacitor default parallel resistance.** `I1 0 a 1n`, `C1 a 0 1` -> `.op` V(a) reveals parallel conductance (gfarad*C = 1e-12 S -> 1 kV?). Also C=2kF (warning text), gfarad=0, explicit Rpar.

**OQ-A11 [PARTIAL: see oracle-answers.md] (P1) Topology checks.** Floating node (`C1 a b 1p` only), V-source loop, parallel V sources, L loop with V source, current-source cutset, transformer winding issues: record errors/warnings; with `topologycheck=0`; `autognd=1` on a circuit without node 0.

**OQ-A12 [ANSWERED: see oracle-answers.md] (P2) `.four` algorithm.** `V1 a 0 SINE(0 1 1k)` plus 0.1 V 3rd harmonic: compare `.four 1k 9 V(a)` output (format, phase convention 90 deg, THD line) with exact values; check sensitivity to timestep (interpolation grid).

**OQ-A13 [ANSWERED: see oracle-answers.md] (P2) `.noise` naming and integration.** Current-source input: trace name `inoise` vs `I(inoise)`; `.meas NOISE x INTEG V(onoise)` vs analytic kT/C for an RC.

**OQ-A14 [ANSWERED: see oracle-answers.md] (P3) Solver `alt` differences.** Run a set of reference circuits with `.options solver=alt` and compare to normal (expect ~1e-9 relative differences).

## X. Circuit elements (from elements.md)

**OQ-X1 [ANSWERED: see oracle-answers.md] (P1) Source current/sign conventions.** `I1 a 0 1m` with `R1 a 0 1k`: V(a) = -1 V (current flows from n+ through source to n-) expected; same for G, F, B `I=`, B `R=`, B `P=` (sign of P vs V), `.machine .output`.

**OQ-X2 [ANSWERED: see oracle-answers.md] (P1) PULSE parameter defaults and minimum arity.** `PULSE(0 1)`, `PULSE(0 1 0 1n 1n)` (5 params minimum per CL), `PULSE(0 1 0 0 0 1u)` (Tperiod omitted), Ton/Tperiod 0, Trise=0 (default rise time?), Ncycles, and the "ambiguous PULSE" resolution (CL XVII 05/06-07/19); also the 24.1.10 smoothed half-sine transition option syntax (discover via the source dialog/netlister).

**OQ-X3 [ANSWERED: see oracle-answers.md] (P1) SINE/EXP/SFFM defaults.** Omitted Freq (1/Tstop?), Td, Theta, Phi, Ncycles behavior after last cycle (holds Voffset?), `SIN(` alias; EXP default taus; SFFM phase.

**OQ-X4 [PARTIAL: see oracle-answers.md] (P1) PWL details.** Equal consecutive time points, first time > 0 (value before), `REPEAT FOR n`/`FOREVER` with first point > 0, `TIME_SCALE_FACTOR`/`VALUE_SCALE_FACTOR`, file form with comments/commas, non-monotonic file fallback to SCOPEDATA (warning text), `Trigger=` restart semantics and value when false for SINE/EXP.

**OQ-X5 [ANSWERED: see oracle-answers.md] (P1) DC/AC keyword forms.** `V1 a 0 DC 1 AC 1 0`, `V1 a 0 1 AC 1 90`, `AC=1`, AC phase support, combination of AC with PULSE/SINE on the same line, `Rser`/`Cpar` with time-dependent forms; I-source `load`/table-load forms and the "0.25 Ohm/A" load characteristic.

**OQ-X6 [OPEN: not yet run] (P2) B-source details.** `ic=` meaning; `mtol`; default `vprx`; `Rpar` on `V=` and `P=`; Laplace window/nfft log output; behavior when Laplace response does not fall off (error text).

**OQ-X7 [ANSWERED: see oracle-answers.md] (P1) E/G/F/H forms.** `table=` extrapolation (constant per docs), `tbl=` file format, `value=` vs `V=` on E (B-style params accepted?), `POLY(N)` coefficient ordering for N=2 (cross terms order), F/H controlling element other than V sources (CL XVII 07/16/18), `Laplace=` on F/H.

**OQ-X8 [PARTIAL: see oracle-answers.md] (P1) C/L/R extensions.** C: Rser/Lser/Rpar/Cpar/RLshunt equivalent circuit (measure impedance vs frequency in `.ac`); Q= with x polarity; `m=` scaling; `tc1/tc2` for L/C relative to tnom; R: `tc=` list length, `noiseless`, `m=`, expression-valued resistance with `time` or `V()` (allowed?), negative/zero R error text.

**OQ-X9 [OPEN: not yet run] (P2) Hysteretic core inductor (Chan model).** `L1 N001 0 Hc=16 Bs=.44 Br=.10 A=0.0000251 Lm=0.0198 Lg=0.0006858 N=1000`: B-H loop shape, defaults of Lm/Lg/A/N, minor loops; K coupling with nonlinear inductors.

**OQ-X10 [ANSWERED: see oracle-answers.md] (P1) Node-count disambiguation.** `M1 d g s b model` vs VDMOS `M1 d g s model`; `Q1 c b e [sub] model`; how token 4/5 is classified when a node and a model share a name.

**OQ-X11 [PARTIAL: see oracle-answers.md] (P2) A-device pinouts and defaults.** Map pins for SCHMITT/SCHMTBUF/SCHMTINV, DFLOP (D, CLK, PRE, CLR, Q, Qbar), VARISTOR, MODULATE (FM, AM, outputs), OTA/MOTA variants; defaults of Vt/Vh, rclamp, mark/space; behavior when both Trise and Tau specified; input tied to terminal 8 = removed (AND gate acts as fewer-input gate). Test each with `.dc` sweeps and `.tran` pulses.

**OQ-X12 [ANSWERED: see oracle-answers.md] (P2) Switches.** S/W: Vh>0 hysteresis vs Vh<0 smooth transition polynomial (sample conductance vs control in `.dc`), `on`/`off` initial state, Ilimit, Lser/Vser, level 2, `oneway`, `epsilon`; whether CSW supports the same.

**OQ-X13 [PARTIAL: see oracle-answers.md] (P2) Transmission lines.** T with `F=`/`NL=` (accepted?), T `IC=`; LTRA defaults/flags; URC lump count when N omitted (compare to SPICE3 formula).

**OQ-X14 [OPEN: not yet run] (P2) FRA device.** `pp0/pp1` vs `vpp0/vpp1` parameter names; association of `&` probes when names do not match; defaults (oct=4, tsettle=10/fend).

**OQ-X15 [PARTIAL: see oracle-answers.md] (P2) Instance params on semiconductors.** `m=` on Q/J, `IC=` on J/Q/Z, `area` vs `M`/`m` on VDMOS (case-insensitive collision), MOS `temp=` on BSIM levels (ignored or error), NRD/NRS default (0 vs 1) with Rsh set.

## M. Models (from models.md)

**OQ-M1 [ANSWERED: see oracle-answers.md] (P1) Duplicate and ambiguous models.** Two different `.model X D(...)`: error text; with `allow_ambiguous_models` which wins; identical duplicates (byte vs semantic identity); same name different types (D vs NPN) chosen by instance letter?

**OQ-M2 [ANSWERED: see oracle-answers.md] (P1) Missing model / default models.** `D1 a 0 nomodel` with and without `.model D D`; default model names emitted by netlister; error vs warning-with-defaults.

**OQ-M3 [ANSWERED: see oracle-answers.md] (P1) Unknown and cross-level parameters.** `.model D1 D(IS=1e-14 FOO=3)` (silent warning per 24.1.8; log text); level-3-only parameters on a level-1 MOS card; PSpice aliases (`VA`, `IK`, `Cj0`, `U0`, `Mj`, `T_ABS`, `subthres`) honored or ignored -- compare outputs with/without the alias.

**OQ-M4 [ANSWERED: see oracle-answers.md] (P1) AKO and binning.** AKO chains, forward references, subckt-local models; MOS binning `.model N1.1 NMOS(lmin= lmax= wmin= wmax=)` selection, single-member set, out-of-range error text; full-name reference skipping range check.

**OQ-M5 [ANSWERED: see oracle-answers.md] (P1) Ideal diode.** `Ron` unit/default (1 ohm vs 1 mOhm), `Roff` = 1/gmin tracking `.options gmin`, `Vfwd/Vrev/Ilimit/Revilimit/Epsilon/Revepsilon` transition shapes (`.dc` sweep and fit), coexistence with Cjo/Tt/Kf.

**OQ-M6 [ANSWERED: see oracle-answers.md] (P2) Model types not documented.** `LPNP`, `VSWITCH`, `ISWITCH`, `RES`, `R`, `CAP`, `IND`, `CORE`, A-device `.model` (`.model g AND(...)`): accepted? semantics? Instance `R17 0 62A REXP 1.09904` form.

**OQ-M7 [PARTIAL: see oracle-answers.md] (P2) Level coverage.** Diode `level=1`, BJT levels other than 1/4/9/504 (error or GP fallback), MOS levels not documented (e.g. 10, 47, 61, 62, 68, 69, 103) and BSIM `VERSION` handling; VBIC rth/Cth/Td honored?; VBIC resistance clamp at 1 mOhm.

**OQ-M8 [OPEN: not yet run] (P2) Temperature behavior.** BJT Cjc/Cje temperature (CL XVII 07/03/18), VDMOS temperature params (Bex, VtoTc, Tksubthres1/2, Trs1/2...), MESFET (no temperature params?), `TNOM` defaults; compare `.step temp` sweeps against SPICE3 formulas.

**OQ-M9 [OPEN: not yet run] (P2) Noise flags.** `Noiseless` flag on D and SW models; `Nlev`/`Gdsnoi` for JFET/VDMOS; diode flicker singularity trap (XVII 12/06/16).

**OQ-M10 [OPEN: not yet run] (P3) Polarity-dependent BJT defaults** (`Cn`, `D`, `subs` differ for NPN/PNP) and PIGBT polarity mirror.

## D. Dot commands (from dot-commands.md)

**OQ-D1 [ANSWERED: see oracle-answers.md] (P1) Multiple analyses / abbreviations.** Netlist containing both `.tran` and `.ac` (error, first, last, or both?); abbreviations `.opt`, `.para`, `.subc`, `.meas` vs `.measure`, `.mach`, `.inc` accepted?

**OQ-D2 [ANSWERED: see oracle-answers.md] (P1) Sweep point generation.** `.ac dec 10 1 1k` (exact points, endpoint inclusion, anchoring), `.ac oct 3 1 10`, `.ac lin 10 1 10` (10 points or 11?), `.dc V1 0 1 0.3` (is 0.9 last? 1.0 included?), `.step param x 0 1 0.1` floating-point endpoint inclusion; `.step dec`; `.dc` with negative increment.

**OQ-D3 [ANSWERED: see oracle-answers.md] (P1) `.dc`/`.step` nesting order and numbering.** `.dc V1 0 1 .5 V2 0 2 1` loop order in raw data; multiple `.step` lines -> which is inner/outer, step numbering in log and `.db`; first-dimension reordering (`.step param x 3 1 -1`, `list 3 1 2`); `.dc temp ...`, `.dc param ...` acceptance; single-value `.step`/`.temp`.

**OQ-D4 [ANSWERED: see oracle-answers.md] (P1) `.meas` grammar and output.** All forms (FIND/WHEN/AT, DERIV, TRIG/TARG with TD/RISE/FALL/CROSS/LAST, AVG/RMS/MIN/MAX/PP/INTEG with FROM/TO), omitted analysis type, evaluation order with dependencies, failure text, AC complex MAX/MIN, noise AVG/RMS/INTEG, integration rule and interpolation at interval ends, log formatting (spacing, digits: measdgt 6 vs observed 12), `.db` schema values (Step when no `.step`).
```spice
title
V1 a 0 SINE(0 1 1k)
R1 a b 1k
C1 b 0 100n
.tran 0 5m 0 1u
.meas tran tmax MAX V(b)
.meas tran t1 WHEN V(b)=0.5 RISE=2
.meas tran f1 FIND V(a) AT=1.1m
.meas tran avg1 AVG V(b) FROM 1m TO 3m
.meas tran rms1 RMS V(b) TRIG V(a) VAL=0 RISE=1 TARG V(a) VAL=0 RISE=3
.meas tran d1 DERIV V(b) AT=2m
.meas tran p1 PARAM tmax*2
.meas tran bad WHEN V(b)=5
.end
```

**OQ-D5 [ANSWERED: see oracle-answers.md] (P2) `.save` semantics.** Multiple `.save` lines accumulate? Independent variable always saved? `.meas` on unsaved traces; wildcard matching case; `internal` keyword; Save Defaults default states.

**OQ-D6 [OPEN: not yet run] (P2) `.tran` keyword forms.** Quoted vs unquoted filenames in `loadstate=`/`savestate=`; `savestatetime`; `.fra` accepting `steady`/`nodiscard`; `step` modifier load list syntax.

**OQ-D7 [ANSWERED: see oracle-answers.md] (P2) `.subckt params:` grammar** and default/instance precedence (see OQ-H3); node-count mismatch error text; nested `.subckt` scoping.

**OQ-D8 [PARTIAL: see oracle-answers.md] (P2) `.include`/`.lib` resolution.** `.include` fallback to library search paths; `.lib` file vs section disambiguation; `.endl` handling; relative path roots; encrypted library handling (ignore or reject).

**OQ-D9 [ANSWERED: see oracle-answers.md] (P2) `.ic`/`.nodeset` details.** Constraint mechanism (large conductance vs ideal source) visible via source currents at t=0; `V(a,b)` differential form; `.ic V(x1:n)` inside subckts.

**OQ-D10 [OPEN: not yet run] (P2) `.machine`.** `.output` current direction, rule evaluation timing (one rule per timestep), `tripdt` meaning; `*` wildcard rule priority.

**OQ-D11 [OPEN: not yet run] (P2) `.wave`.** Bits/sample rate limits, full scale -1..+1 clipping, interpolation, multi-channel; 24.1.6 enhancements.

**OQ-D12 [PARTIAL: see oracle-answers.md] (P3) `.net` output trace names** (S11, Zin...) and reference impedances; `.tf` output names in log/raw; `.text` syntax; `.savebias step=` meaning; `.loadstate reset` semantics.

## O. Options (from options.md)

**OQ-O1 [ANSWERED: see oracle-answers.md] (P1) Option defaults conflicts.** `maxstep` (Infin. vs Tstop/1024), `measdgt` (6 vs observed 12 digits), `plotwinsize` (1024 vs 300; compression disabled by default 26.0.0): observe via `.options list`/log "non-default tolerances" report and output digit counts.

**OQ-O2 [ANSWERED: see oracle-answers.md] (P1) Unknown option names.** `.options itl3=5 trapdamp=1 maxord=2 foo=1`: silently ignored, warning, or error? Which SPICE3/HSPICE names are aliases?

**OQ-O3 [PARTIAL: see oracle-answers.md] (P2) Semantics of minor options.** `flagloads`, `maxclocks`/`minclocks`/`ststclocks`, `srcstepmethod` values, `referencenode`/`autognd`, `trytocompact`, `cshuntintern`, `baudrate`/`delay` (eye diagram), `no_caret_warning`, `allow_ambiguous_models`, `reject_number_tails`, `numdgt>6` effect on raw file precision.

**OQ-O4 [ANSWERED: see oracle-answers.md] (P2) Option value syntax.** `.options reltol 1e-4` (no `=`), flags with `=0` (`.options debugtran=0`), `.option` vs `.options`, multiple `.options` lines (last wins?), options inside subckts.
