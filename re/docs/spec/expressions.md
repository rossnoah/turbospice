# LTspice expression language

Target: LTspice 26.1.1. Sources: `help:barbitrarybehavioralvoltageorcur` (B-source),
`help:param--user-definedparameters` (.param), `help:func--userdefinedfunctions`,
`help:waveformarithmetic` (waveform viewer), `help:evoltagedependentvoltagesource` /
`help:gvoltagedependentcurrentsource` (Laplace), `help:measure--evaluateuser-definedele`,
`help:machine--arbitrarystatemachine`, `help:ccapacitor`, `help:linductor`, `help:user-definedfunctions`,
changelog notes (`CL:`). **UNCERTAIN** items are cross-referenced to `open-questions.md` (OQ-Ex).

LTspice has (at least) four expression evaluators that share most syntax but differ in detail:

| Context | Where | Evaluated | Data type |
|---|---|---|---|
| **param** | `.param`, `{...}` in element values/instance params, `.func` bodies, `.step` values, model params | once, before simulation (per `.step` point) | real double, or string |
| **behavioral** | B-sources (`V=`, `I=`, `R=`, `P=`), E/G `value={}`, C `Q=`, L `Flux=`, source `Trigger=`, `.machine` `.rule`/`.output`, A-device expressions (OTA `en`, `Ibuck` ...) | every Newton iteration / time point; linearized for AC | real double |
| **laplace** | `Laplace=` on B/E/G (also `laplace=` on F/H? see elements.md) | frequency-domain, complex | complex in `s` |
| **waveform** | waveform viewer traces, `.meas` expressions, `plot.defs` | post-processing over stored data | real or complex (AC/noise) |

---

## 1. Lexical elements in expressions

- Numbers: as `lexical.md` §6 (multipliers, `3k4`, tails). **UNCERTAIN** whether trailing-letter
  tails are tolerated inside expressions (`2*10V`) and whether multipliers can follow identifiers
  (OQ-E1).
- Identifiers: parameter names, function names, special variables (`time`, `pi`, `x`, `s`, `state`,
  `temp`, ...); case-insensitive.
- Strings: `"..."` (param context only).
- Node voltage access: `V(n)`, `V(n1,n2)`; current access `I(dev)`, `Ix(dev)` (see §6).
- Unicode operators accepted in B-sources: `≥`, `≤`, `≠` (help:barb). Greek `π` appears in a waveform
  expression example (`-2*π*pow(...)`), so `π` is presumably an identifier for pi in the waveform
  evaluator (**UNCERTAIN** elsewhere, OQ-E2).

## 2. Operators and precedence

### 2.1 Documented tables

All three primary help pages list the operators in groups "in ascending order of precedence" /
"reverse order of precedence" (lowest first). Groups (separated by blank rows in the source):

| Level (low -> high) | B-source (behavioral) | .param | waveform viewer (real data) |
|---|---|---|---|
| 1 | `&` `\|` `^` (Boolean AND, OR, XOR) | `&` `\|` `^` | `&` `\|` `^` |
| 2 | `>` `<` `>=`/`≥` `<=`/`≤` `==` `!=`/`<>`/`≠` | `>` `<` `>=` `<=` | `>` `<` `>=` `<=` |
| 3 | `+` `-` | `+` `-` | `+` `-` |
| 4 | `*` `/` `%` | `*` `/` `%` | `*` `/` |
| 5 | `**` | `**` | `**` |
| 6 | unary `!` `~` (Boolean NOT) | (not listed) | unary `!` |
| 7 | -- | -- | `@` (step selection, waveform only) |

Additional operators **not** in the tables but known to exist:

- **Ternary `c ? a : b`**: exists (CL: XVII 09/11/19 "Ternary operation grammar is now parsed in a
  larger scope ..."; CL: XVII 07/22/17 "highly nested ternary operations"). Precedence presumed lowest
  (C-like), **UNCERTAIN** (OQ-E3).
- **Unary minus/plus**: not listed anywhere. The examples "`-1**1.5` gives zero not i" (B) and
  "`-2**1.5` returns zero, not 2.82843i" (.param) show that the leading minus is applied **before**
  `**`, i.e. `-2**2` evaluates as `(-2)**2 = 4`, unlike mathematical convention / Python (`-4`).
  Whether this is "unary minus binds tighter than `**`" or "`-2` is lexed as a signed literal" is
  **UNCERTAIN** (distinguishable via `-x**2` with `x=2`; OQ-E4).
- `==` and `!=` are listed only for B-sources but used in `.machine` (`state==S1a`); presumably
  available in param context too (**UNCERTAIN**, OQ-E5). `<>` and `≠` likewise.
- `%` absent from the waveform table (maybe unsupported there).

Associativity is not documented. Assume left-associative for binary operators within a group; `**`
associativity (`2**3**2` = 64 or 512) **UNCERTAIN** (OQ-E6). Whether `&`, `|`, `^` really share one
precedence level (so `a | b & c` = `(a|b)&c`) is **UNCERTAIN** (OQ-E7) -- the docs put them in one
group, unlike C.

### 2.2 Boolean semantics

- True = 1.0, False = 0.0.
- Conversion to Boolean: value `> 0.5` -> 1, otherwise 0 (strictly greater; 0.5 is false).
- `&`, `|`, `^`, `!`, `~` convert operands to Boolean first. Comparisons return 0/1.
- `buf(x)` = Boolean(x), `inv(x)` = !x, `if(c,a,b)` uses `c > 0.5`, `xor(x,y)`.
- `u(x)` uses `x > 0` (not 0.5).

### 2.3 The caret `^` (important quirk)

- In param, behavioral and real-waveform contexts, `^` is **Boolean XOR**, not power.
- In **Laplace** expressions `^` means exponentiation (`**`) (help:evolt, help:gvolt, help:barb).
- In the waveform viewer with **complex** data, `^` means exponentiation (help:waveformarithmetic).
- Changelog 24.1.2: "Re-enabled caret operator" (it had been disabled in 24.1.0/24.1.1).
  `.options no_caret_warning` "Suppresses all caret operator warnings" -> LTspice emits a warning when
  `^` is used (presumably because third-party models usually mean power). Whether 24.1.2+ treats `^`
  as XOR or power in each context, and the warning text, must be verified (OQ-E9).
- Docs advise translating third-party `x^y` to `x**y` or `pwr(x,y)`.

### 2.4 Power semantics

- `**` and `pow(x,y)`: "Only the real part is returned": `(-1)**1.5` = 0, `pow(-1,0.5)` = 0,
  `pow(-.5,1.5)` = 0. I.e. computed as Re(exp(y*log(x))) with complex log; for negative x and
  non-integer y this yields `|x|^y * cos(pi*y)` -- for y = 1.5 that is ~0 (cos(1.5pi) = 0), for
  y = 0.5 also 0. **UNCERTAIN** (OQ-E10) whether LTspice returns exactly `|x|^y cos(pi y)` (e.g.
  `(-8)**(1/3)` -> 1.0) or 0 for every negative base with non-integer exponent. Integer exponents
  of negative bases presumably exact (`(-2)**3 = -8`).
- `pwr(x,y)` = `abs(x)**y`; `pwrs(x,y)` = `sgn(x)*abs(x)**y`.
- `sqrt(x)` (param): real part of sqrt -> `sqrt(-1)` = 0.
- `acos/asin/acosh`: real part of the complex result (acos(-5) = pi, asin(-5) = -pi/2,
  acosh(0.5) = 0).
- In the waveform viewer `pow(x,y)` is documented simply as `x**y`.

## 3. Functions

Legend for contexts: **B** = behavioral (B-source etc.), **P** = numeric .param, **S** = string
.param, **W** = waveform viewer (real data). Descriptions quoted/condensed from the docs.

| Function | Contexts | Description / semantics |
|---|---|---|
| `abs(x)` | B P W | absolute value |
| `fabs(x)` | P | same as abs |
| `absdelay(x,t[,tmax])` | B | x delayed by t; optional max delay tmax |
| `delay(x,t[,tmax])` | B | same as absdelay |
| `acos(x)`, `arccos(x)` | B P W | real part of arc cosine |
| `acosh(x)` | B P W | real part of arc hyperbolic cosine |
| `asin(x)`, `arcsin(x)` | B P W | real part of arc sine (W doc typo says "Synonym for sin()") |
| `asinh(x)` | B P W | |
| `atan(x)`, `arctan(x)` | B P W | |
| `atan2(y,x)` | B P W | four-quadrant arctangent of y/x |
| `atanh(x)` | B P W | (improved in XVII 08/16/18) |
| `buf(x)` | B P W | 1 if x > .5 else 0 |
| `inv(x)`, `!(x)`, `~(x)` | B P W | 0 if x > .5 else 1 |
| `cbrt(x)` | B P | cube root |
| `ceil(x)` | B P W | smallest integer >= x |
| `floor(x)` | B P W | largest integer <= x |
| `int(x)` | B P W | convert to integer (truncation toward zero presumed; **UNCERTAIN** OQ-E11) |
| `round(x)` | B P W | nearest integer (tie rule **UNCERTAIN** OQ-E11) |
| `cos(x)`, `sin(x)`, `tan(x)` | B P W | radians |
| `cosh(x)`, `sinh(x)`, `tanh(x)` | B P W | |
| `exp(x)` | B P W | |
| `ln(x)`, `log(x)` | B P W | natural log (`log` = ln, **not** log10) |
| `log10(x)` | B P W | |
| `sqrt(x)` | B P W | (P: real part, sqrt(-1) = 0) |
| `square(x)` | B | x^2 (documented only for B) |
| `hypot(x,y)` | B P W | sqrt(x**2+y**2) |
| `max(x,y)`, `min(x,y)` | B P W | two arguments documented (variadic **UNCERTAIN**) |
| `limit(x,y,z)` | B P W | "intermediate value of x, y and z" = median of three (order-independent) |
| `dnlim(x,A,Δ)` | B | like max(x,A) with continuous 1st derivative over transition width Δ (exact smoothing polynomial **UNCERTAIN** OQ-E12) |
| `uplim(x,A,Δ)` | B | like min(x,A) with smooth transition width Δ (doc signature shows `uplim(x,y,z)`) |
| `mod(x,y)`, `x % y` | B P | remainder of floating-point division (sign convention fmod vs floored **UNCERTAIN** OQ-E11) |
| `pow(x,y)` | B P W | real part of x**y |
| `pwr(x,y)` | B P W | abs(x)**y |
| `pwrs(x,y)` | B P W | sgn(x)*abs(x)**y |
| `sgn(x)` | B P W | sign (sgn(0) = 0 presumed) |
| `u(x)` | B P W | unit step: 1 if x > 0 else 0 |
| `uramp(x)` | B P W | x if x > 0 else 0 |
| `if(x,y,z)` | B P W | y if x > .5 else z (whether both branches are evaluated -- matters for derivatives/divide-by-zero -- **UNCERTAIN** OQ-E13) |
| `xor(x,y)` | B P | Boolean XOR |
| `rand(x)` | B P W | random number in [0,1) determined by integer value of x (piecewise constant). Algorithm/seed **UNCERTAIN** (OQ-E14) |
| `random(x)` | B P W | like rand() but smoothly transitions between values |
| `white(x)` | B W | random in [-0.5,0.5], transitions even more smoothly than random() |
| `flat(x)` | P | uniform random in [-x, x] |
| `gauss(x)` | P | Gaussian random with sigma x |
| `mc(x,y)` | P | uniform random between x*(1-y) and x*(1+y) |
| `select(x,a,b,c,...)` | P S | round x to nearest integer, use as 0-based index into the list; works for strings |
| `table(x,a,b,c,d,...)` | B P W | interpolate y at x from pairs (a,b),(c,d),...; linear interpolation; outside range presumably clamps to end values (as E/G `table=`; **UNCERTAIN** OQ-E15); x-ordering requirements **UNCERTAIN** |
| `table(x, .include "<file>")` | B P | same, pairs read from a numbers file (24.1.6) |
| `table(x,a,b,c,d,...)` | S | string lookup: returns b if x==a, d if x==c ...; no interpolation (use select instead) |
| `ddt(x)` | B | time derivative (uses integration-method derivative; **UNCERTAIN** OQ-E16) |
| `idt(x[,ic[,a]])` | B | integral of x, initial condition ic, reset when a true |
| `sdt(x[,ic[,assert]])` | B | alternate syntax for idt |
| `idtmod(x[,ic[,m[,o]]])` | B | integral with reset on reaching modulus m, output offset o |
| `noise()` | B | 1 if a .noise analysis is being done, else 0 |
| `smallsig()` | B | 1 if a .ac or .noise analysis is being done (after the .op), else 0 (added XVII 04/11/19) |
| `d(x)` | W | finite-difference derivative w.r.t. the x axis |
| `Re(x)`, `Im(x)` | W (complex) | real/imag part, returned as complex with zero imaginary part |
| `Mag(x)`, `Ph(x)` | W (complex) | magnitude/phase (returned as complex, imag = 0) |
| `conj(x)` | W (complex) | complex conjugate |
| `mag()`, `ph()`, `re()`, `im()` | .meas (AC) | used in .meas expressions (help:measure; ref:MEAS-REFERENCE). `db()` appears in ref:SCHEMATIC-REFERENCE examples (**UNCERTAIN** availability list, OQ-E17) |

Complex waveform data: `atan2, sgn, u, buf, inv, uramp, int, floor, ceil, rand, min, limit, if, table`
are **not** available; only `+ - * / ** @` operators; `^` = power.

Machine-readable list: `spec-machine.json` -> `functions`.

### 3.1 User-defined functions (`.func`)

```
.func <name>([args]) {<expression>}
.func Pythag(x,y) {sqrt(x*x+y*y)}
```

- Usable in param and behavioral contexts (help:func) and waveform viewer via `plot.defs`
  (`%LOCALAPPDATA%\LTspice\plot.defs`, help:user-definedfunctions).
- Scope: global, or inside a `.subckt` (visible in that subckt and subckts it invokes).
- **Dynamic scoping**: free names in the body are resolved at the *call site*. Documented example:
  `.param voltage=1`, `.func doubled() {2*voltage}`, inside subckt `.param voltage=10`,
  `V1 out 0 {doubled()}` -> 20 V.
- Zero-argument functions allowed (`doubled()`).
- Recursion: **UNCERTAIN** (presumably disallowed; OQ-E18).

### 3.2 Parameters (`.param`)

- Definitions are order-independent; circular dependencies are errors; every name must be defined.
- Built-in constants (redefinable, provided for backward compatibility):

| Name | Value |
|---|---|
| `PI` | 3.14159265358979323846 |
| `BOLTZ` | 1.3806503e-23 |
| `ECHARGE` | 1.602176462e-19 |
| `PLANCK` | 6.62620e-34 |
| `KELVIN` | -273.15 |
| `GMIN` | 1e-12 (doc renders "10-12") |

- `temp` is reserved at top level: always defined, current temperature in degC (follows `.temp` /
  `.step temp`).
- `.param` inside `.subckt` is local to that subckt. Subckt instance parameters (`X1 ... top=9K`)
  override; precedence between instance params, `.subckt ... params:` defaults and a local `.param` of
  the same name is **UNCERTAIN** (OQ-E19).
- All parameter evaluation is done before the simulation begins (per step).
- Monte-Carlo functions (`mc`, `gauss`, `flat`, `rand`) in params are re-evaluated per `.step` run
  (typical usage `.step param run 1 N 1`); exact re-seeding semantics **UNCERTAIN** (OQ-E14).

### 3.3 String parameters (24.1+)

- `.param name = "U125D"`; string `+` concatenation only; `select()` and `table()` (exact-match).
- Implicit numeric->string conversion happens before evaluating operators (`1 + 3 + "text"` ->
  `"13text"`). Textual form of non-integers unspecified (OQ-E8).
- Uses: model name (`D1 a b {diode}`), subckt name (`X1 ... {name}`), node names (`{CONNECT}`,
  `V({param})`), E/G table file names, PWL/SCOPEDATA file names.

## 4. Special variables

| Name | Context | Meaning | Source |
|---|---|---|---|
| `time` | B, W (tran) | current simulation time | help:barb, help:waveformarithmetic |
| `pi` | all | 3.14159265358979323846 | help:barb, help:param |
| `temp` | P (top-level reserved), B? | circuit temperature degC | help:param |
| `x` | C `Q=`, L `Flux=` | voltage across capacitor / current through inductor | help:ccapacitor, help:linductor |
| `s` | Laplace | Laplace variable; s = j*2*pi*f in AC | help:evolt |
| `state` and state names | `.machine` `.output` | current state value; state names evaluate to their values | help:machine |
| `omega`, `w` | W (AC data) | angular frequency | help:waveformarithmetic |
| `freq`/`frequency` | W (AC) | frequency (x axis); "freq" mixed-case parsing fixed XVII 03/11/19 | CL |
| `E` | W | 2.7182818284590452354 | help:waveformarithmetic |
| `K` | W | 1.3806503e-23 (Boltzmann) | help:waveformarithmetic |
| `Q` | W | 1.602176462e-19 (electron charge) | help:waveformarithmetic |

**UNCERTAIN** (OQ-E20): whether `freq`/`omega` are usable inside B-source expressions during `.ac`
(in LTspice, B-sources are linearized at the OP, so a frequency-dependent B expression is not
documented); whether `temp` and `time` are accessible in `.param` (time-independent by definition).

## 5. Behavioral evaluation semantics

- B-source `V=`/`I=` expressions are differentiated analytically for Newton-Raphson (standard SPICE
  B-source behavior; derivative of non-smooth functions like `u()`, `int()`, `if()` -> 0 or
  discontinuous; **UNCERTAIN** details, OQ-E13).
- `R=` form: current = V/R(expr). `P=` form: current = P/V with cubic smoothing when 0 < V < vprx.
- `tripdv`/`tripdt`: reject a time step if the source value changes by more than tripdv within
  tripdt.
- `ic=` gives initial value (for `idt` or the source; see elements.md).
- **Device currents** in expressions (`I(S1)`, `Ib(Q1)`, `I(R1)`): "assumed to be varying
  quasi-statically" -- no instantaneous feedback; the Jacobian contains no entry for them, i.e. they
  are lagged/explicit; their AC component is assumed **zero** in `.ac`. Currents of **independent
  voltage sources** (and presumably any element with an MNA branch current: V, E, H, L?) are exact
  unknowns and fully coupled (help:barb). Which element currents are "exact" (L? E? H? B-V?) is
  **UNCERTAIN** (OQ-E21).
- AC analysis: B-sources are linearized around the DC operating point; time-varying functions
  (`time`, `ddt`, `idt`, `delay`) -- small-signal behavior **UNCERTAIN** (OQ-E22).
- `smallsig()`/`noise()` let an expression change between OP and AC/noise.

## 6. Accessing circuit quantities

| Syntax | Meaning | Contexts |
|---|---|---|
| `V(n)` | voltage of node n w.r.t. ground | B, W, .meas, .machine |
| `V(n1,n2)` | V(n1) - V(n2) | B, W, .meas |
| `V({strparam})` | node named by string parameter (24.1.10) | B |
| `I(Vxxx)` | current through independent V source (+ to - inside source) | B (exact), W |
| `I(dev)` | current of 2-terminal device (R, C, L, D, S, W, B...) | B (quasi-static), W |
| `Ib(Q)`, `Ic(Q)`, `Ie(Q)` | BJT terminal currents | B (quasi-static), W |
| `Id(M)`, `Ig(M)`, `Is(M)`, `Ib(M)` | MOSFET/JFET terminal currents | W, B? |
| `Ix(Xinst:pin)` | subcircuit pin current (waveform viewer) | W (**UNCERTAIN** exact syntax OQ-H2) |
| `x1:node`, `x1:Q1` | hierarchical references | W, `.save`, `.meas` |
| `trace@n` | data from n-th step run | W |

`.save I(Q2)` saves all terminal currents; wildcards `*` `?` in `.save`.

## 7. Laplace expressions

- Allowed on B (`laplace=`), E and G (`Laplace=`); function solely of `s`. Options `window=<time>`,
  `nfft=<n>`, `mtol=<n>`.
- AC: evaluated exactly with `s = j*2*pi*f`.
- Transient: impulse response computed by FFT of sampled frequency response (proprietary windowing);
  response must fall at high frequency or an error is reported; frequency resolution = 1/window;
  highest frequency = nfft/window; chosen values reported in the .log.
- `^` = power in Laplace expressions.
- Whether parameters, `pi`, and functions (`exp(-s*T)`, `sqrt(s)`) are allowed inside Laplace: params
  yes (common usage), functions **UNCERTAIN** (OQ-E23).

## 8. .meas expression specifics

- Measurements may reference earlier `.meas` results by name (`tmp/sqrt(2)`).
- AC: expressions are complex; conditions (WHEN/TRIG/TARG equality) compare **real parts only**
  (`mag(V(out))=tmp/sqrt(2)` == `Re(mag(V(out)))=Re(tmp/sqrt(2))`).
- Output formatting via `.options meascplxfmt` (bode|polar|cartesian) and `measdgt` (6).
- .meas is post-processing on (possibly compressed) waveform data.

## 9. Implementation checklist / open behaviors

See `open-questions.md` section "Expressions" for test circuits: unary minus vs `**`, `**`
associativity, `^` meaning and warnings, Boolean-op precedence grouping, `round`/`int`/`mod`
conventions, real-part power semantics for negative bases, `table()` extrapolation, `if()` lazy
evaluation, random-function determinism, number->string formatting, parameter override precedence.
