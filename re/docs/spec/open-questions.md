# Open questions: behaviors to determine empirically against LTspice 26.1.1

Each entry: ID, question, why it matters, and a proposed minimal test netlist for the differential
harness (run LTspice in batch mode, e.g. `LTspice -b file.cir` / `-Run -b`, then compare `.log`
(.meas/.op output, errors, warnings) and `.raw`). Unless noted, a netlist's first line is the title.
Use `.op` + `.meas`/`.print`-style probes so results land in the log. Suggested convention: every
test prints values via `.meas op <name> find <expr>` (for `.op`) or `.meas tran ... at=...`.

Priority: **P1** = affects parsing of common real-world netlists/models; **P2** = numerical semantics;
**P3** = corner cases.

---

## L. Lexical / parsing

**OQ-L1 (P1) Comment characters.** Are `$` and `//` inline comments? Does `;` inside `"..."` or `{...}`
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

**OQ-L2 (P1) Continuation joining.** Is a space inserted when joining `+` lines?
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

**OQ-L3 (P1) Commas as whitespace** in positional fields: `R1 a,0,1k`, `V1 a 0 PULSE(0,1,0,1n,1n,1u,2u)`, `.tran 0,1m`.

**OQ-L4 (P2) Apostrophe expressions.** `R1 a 0 '2*x'`, `.param y='x*2'`, `C1 a 0 'x' ic='1'`.

**OQ-L5 (P3) Undocumented element letters** `N`, `P`, `Y`: error, warning, or ignored? Netlist with `N1 a 0 1k` and `Y1 a 0 1`.

**OQ-L6 (P2) Element names not starting with their letter.** In netlists produced from schematics, what prefixing happens (`LT1`?) and do `I(T1)`/`K1 T1 T2 1` resolve? Test via GUI netlister (`-netlist`) on a schematic with an inductor named `T1`.

**OQ-L7 (P1) Multiplier edge cases.** Values of: `1a`, `1atto`, `1x`, `1mil`, `1mils`, `1milli`, `1min`, `1mega`, `1megohm`, `1MEGHz`, `1Mohm`, `1g`, `1t`, `1ff`, `1uF`, `1µ`, `1μ`, `1e3k`, `1e-3meg`, `.5`, `5.`, `+5`, `−5` (U+2212).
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

**OQ-L8 (P1) Embedded multiplier ("3k4") forms.** `1k5`, `4u7`, `2Meg2`, `1m5`, `1mil5`, `6K34e3`, `1k5V`, `1.2k3`, `1k05`, `1k5k`.

**OQ-L9 (P2) Number tails with non-letters.** `10_`, `10Ω`, `10°`, `10V2`, `10%`, `1k-`.

**OQ-L10 (P3) Numeric param as node name.** `.param n=3` then `R1 {n} 0 1k` -> node "3"? `.param n=2.5`?

**OQ-L11 (P2) Legal node-name characters.** Nodes named `a-b`, `a+b`, `a/b`, `a.b`, `a:b`, `a#b`, `a%b`, `a"b`, `a=b`, unicode `Ω1`, `ä` vs `Ä` (case folding), `ﬃ` ligature (case fold to "ffi").

**OQ-L12 (P1) Bare identifiers as positional values.** `.param r=1k` then `R1 a 0 r` (no braces). Error, 0, or 1k? Also `V1 a 0 PULSE(0 vhi 0 1n 1n 1u 2u)` with bare `vhi`.

**OQ-L13 (P3) Path separators** on Mac build: `.include sub/dir/file.lib` vs `sub\dir\file.lib`.

**OQ-L14 (P2) Title line.** Confirm an element on line 1 is ignored even if it looks like an element; also with a UTF-8 BOM before it.

**OQ-L15 (P2) Case folding across Unicode.** `.param Straße=1` referenced as `STRASSE`; `µ` vs `μ` node names (`nµ` and `nμ` same node?).

**OQ-L16 (P1) Duplicate definitions.** Two different `.model D1 D(...)` cards (error text; with `allow_ambiguous_models` which wins); duplicate `.param x=1` / `.param x=2` at top level in the same file (error? last wins?); duplicate element names `R1`/`r1`.

## H. Hierarchy / naming

**OQ-H1 (P1) Name mangling.** Exact hierarchical names in `.raw`/`.log` for nested subckts: `V(x1:x2:n1)` vs `V(X1:X2:N1)`, devices `I(x1:R1)` vs `I(R:x1:1)` (SPICE3 style). Run a 2-level hierarchy, list variables in raw header.

**OQ-H2 (P2) Subcircuit pin currents** `Ix(x1:A)` naming in raw and in `.meas`.

**OQ-H3 (P1) Parameter precedence.** For `.subckt sub a b params: p=1` with local `.param p=2` and instance `X1 a b sub p=3`, and a global `.param p=4`: which value is used? Repeat with each omitted.

**OQ-H4 (P2) Subckt scoping of `.model` and nested `.subckt` definitions** (model defined inside subckt shadows global?).

**OQ-H5 (P2) Global nodes inside subckts**: `$G_VDD`, `.global VDD`, and `GND`/`0` inside subckt; node `COM` not special.

## E. Expressions

**OQ-E1 (P2) Number suffixes inside expressions.** `.param a={2*1k5}`, `{10V*2}`, `{1meg/2}`.

**OQ-E2 (P3) `π` identifier** in `.param` and B-source.

**OQ-E3 (P1) Ternary operator** precedence and nesting: `{1 ? 2 : 3 + 10}` (=2 or 2?), `{0 ? 1 : 0 ? 2 : 3}`, `{1 > 0 ? 5 : 6}`, `{x1:y}` colon ambiguity in subckt context.

**OQ-E4 (P1) Unary minus vs `**`.**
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

**OQ-E5 (P2) `==`, `!=`, `<>`, `≠`, `≥` in `.param`** context.

**OQ-E6 (P1) `**` associativity.** `2**3**2` -> 64 (left) or 512 (right).

**OQ-E7 (P1) Boolean operator precedence grouping.** `1 | 0 & 0` (left-to-right same level -> 0; C-like -> 1); `1 ^ 1 & 0`; `0 & 1 | 1`; `2 > 1 & 1`; `1 + 1 > 1` (comparison below arithmetic).

**OQ-E8 (P3) Number->string formatting.** `.param s = "" + 1.5`, `"" + 1e-9`, `"" + 1/3`, `"" + 1000000` used as node names or `.meas` text; observe in log with `.options logparams`.

**OQ-E9 (P1) Caret.** In `.param`, B-source, E `value=`, model card params, `.meas`, and Laplace: `2^3` -> 0 if Boolean XOR (both operands > 0.5, XOR(1,1) = 0) vs 8 if power; also `0^1` (XOR -> 1, power -> 0). Capture warnings in log; check `.options no_caret_warning` silences them.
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

**OQ-E10 (P2) Negative base power.** `(-8)**(1/3)`, `(-2)**3`, `(-2)**2.5`, `pow(-8,1/3)`, `pwr(-8,1/3)`, `(-1)**0.25`, `0**0`, `0**-1`, `sqrt(-4)` in param vs B vs waveform viewer.

**OQ-E11 (P1) Rounding/remainder conventions.** `int(-2.5)`, `int(2.7)`, `round(2.5)`, `round(-2.5)`, `round(0.5)`, `floor(-0.5)`, `mod(-7,3)`, `-7%3`, `mod(7,-3)`, `mod(5.5,2)`, `sgn(0)`, `select(1.5,"a","b","c")`, `select(-1,...)`, `select(5,...)` (out of range).

**OQ-E12 (P2) Smooth limiters.** Sample `dnlim(x,0,1)` and `uplim(x,0,1)` for x in [-3,3] with a `.dc` sweep of a source feeding a B-source; fit the transition polynomial. Same for `P=` source vprx smoothing.

**OQ-E13 (P1) `if()` and ternary evaluation/derivatives.** Does `if(V(a)>0, 1/V(a), 0)` blow up at V(a)=0 (eager evaluation)? Newton derivative through `if`, `u()`, `min/max`, `limit`, `abs`: check convergence behavior with a B-source diode `I=if(V(a)>0, 1e-14*(exp(V(a)/0.025)-1), 0)` (compare iteration counts printed in log).

**OQ-E14 (P2) Random functions.** Is `rand(x)` deterministic across runs and platforms? Values of `rand(0..10)`, `random(0.5)`, `white(1.3)`; `gauss(1)`/`mc(1,0.1)`/`flat(1)` per `.step` run: reproducible between invocations? Seed option? Same value for two instances using the same `.param` (evaluated once) vs inline `{mc(1k,0.1)}` per instance?

**OQ-E15 (P1) table() semantics.** Extrapolation beyond ends; unsorted x; duplicate x (step); odd number of args; behavior in B vs param vs E/G `table=`; file form `table(x, .include "t.txt")` delimiters (whitespace/commas/newlines).
```spice
title
V1 x 0 0
B1 y 0 V=table(V(x), 0,0, 1,10, 2,15)
.dc V1 -1 3 0.25
.end
```
Compare with `E1 y2 0 x 0 table=(0,0,1,10,2,15)`.

**OQ-E16 (P2) ddt/idt numerics.** Is `ddt()` computed with the active integration formula (trap/gear) or backward difference? `idt` reset semantics (`a` level vs edge). Test: B1 with `V=ddt(sin(2*pi*1k*time))` vs analytic; `idt(1, 0, V(r)>0.5)` with a pulse reset.

**OQ-E17 (P2) .meas function set.** Which of `db()`, `mag()`, `ph()`, `re()`, `im()`, `d()`, `conj()`, `real()`, `imag()` are accepted in `.meas` and in which analyses; phase units (degrees).

**OQ-E18 (P3) Recursive `.func`**; `.func` with same name as a builtin (e.g. `.func sqrt(x) {x}`); arity overloading.

**OQ-E19 (P1) Param evaluation timing with `.step`.** `.param a=b*2` `.step param b list 1 2 3`: a recomputed each step (expected yes). `.step param` of a parameter defined inside a subckt.

**OQ-E20 (P2) `freq`/`omega`/`temp`/`time` availability** in B-source during `.ac`/`.op`/`.dc`; `temp` inside B-source; `time` in `.param` (error?).

**OQ-E21 (P1) Device current access exactness.** Compare `B1 o 0 V=I(R1)` vs `V=I(V1)` vs `V=I(L1)` vs `V=I(E1)` in `.ac` (documented: device currents have zero AC component; V-source currents exact). Test circuit: V1 (AC 1) -> R1 1k -> L1 1m -> 0; plot V(o) magnitude in .ac.

**OQ-E22 (P2) B-source small-signal model** of `time`, `ddt`, `delay`, `idt` terms in `.ac`.

**OQ-E23 (P2) Laplace expression grammar.** `exp(-s*1u)`, `sqrt(s)`, params, `^`, nested `(s/w0)^2`, non-proper transfer functions (error text), and log-reported window/nfft choices for a few standard filters.

**OQ-E24 (P1) Boolean threshold.** `if(0.5,1,0)` (=0 per docs, strict >), `buf(0.5000001)`, `!0.5`, `u(0)` (=0 per docs).

**OQ-E25 (P2) String param operations.** `"a"+"b"` ok; `"a"*2` error text; `select(1,"a",2)` mixing types; `table("x","x",1)`.
