# Oracle answers to UNCERTAIN spec items

Each entry gives the question, the circuit used and what LTspice 26.1.1 did. Goldens for the circuits are in
`conformance/golden/<path>/`.

## `.meas` (dot-commands.md §3.1) and `.raw` (formats/raw.md)

These were answered by the results/waveform work. The detailed formats are in formats/netlist-and-log.md §B.3.0 and formats/raw.md §3.

| Question | Circuit | Answer |
|---|---|---|
| Evaluation order / forward references | `meas/edge_cases` | `PARAM vmaxx*2` placed before `vmaxx` works: results are resolved on demand. |
| What `PARAM V(out)` reads | `meas/edge_cases` | V(out) at the abscissa of the previous point measurement (`FIND … AT 2m`), not the last point. |
| `FROM`/`TO` combined with `TRIG`/`TARG` | ad-hoc run: `.meas TRAN ft MAX V(out) FROM 1m TO 3m TRIG V(in) VAL=0.5 RISE=3` | Syntax error. `MAX … TD=` without TRIG is a syntax error too. |
| `FROM=`/`TO=` spelling | `meas/edge_cases` | Accepted. |
| `TD` on TRIG applies to TARG? | `meas/trig_targ_variants` | No. TARG can fall before TRIG; the range op then runs over the swapped interval and `FROM` > `TO` is printed. |
| Range partly outside the data | `meas/edge_cases` (`f15`) | Clipped to the data for the computation; requested bounds are printed. |
| AVG/RMS/INTEG integration rule | `meas/subinterval_probe`, `meas/tran_all` | Midpoint rule over m sub-intervals per data interval on linearly interpolated traces; m = 100 below 1000 points in the range, else 10. |
| MAX/MIN of nonlinear expressions | `meas/subinterval_probe` | Evaluated at samples and sub-interval midpoints (`MIN(V(a)*V(b))` is below every sample product). |
| Interpolation of AC data | `meas/ac_bode` | Real and imaginary parts are interpolated linearly in frequency (also for `dec` sweeps), then the expression is applied. |
| MAX/MIN of AC data | `meas/ac_bode` | Results are complex; reported as bode/polar/cartesian. AVG/RMS/INTEG of AC data are reported as reals. |
| NOISE AVG vs RMS vs INTEG | `meas/noise` | INTEG = sqrt(∫v²df); AVG = RMS = sqrt(∫v²df / Δf). |
| Failure text | `meas/tran_all` | `Measurement "<name>" FAIL'ed`; stepped tables print `failed` per step. |
| `measdgt` default and range | `meas/measdgt3`, `meas/measdgt15` | Default 12 significant digits; values above 16 behave as 16; the abscissas use the same precision. |
| `.db` `Step` when unstepped; Type of DERIV and TRIG/TARG | `meas/tran_all` | `Step = 1`; DERIV is Type 1 (like FIND); TRIG/TARG without an operator is Type 2 with NULL `Expression`. |
| Log encoding | all | UTF-8, `°` = C2 B0; `.meas` lines end in CRLF, other lines in LF. |
| `.raw` `Offset:` | formats/raw.md §3 | The `.tran` Tstart; stored times are relative to it. |
| Negative-time sign flag | all transient goldens | Never observed in 26.1.1 batch runs. |
| `.four` THD definitions | `analysis/four_clip` | Partial = over the printed harmonics; Total = from the signal variance; phase is atan2(sine, cosine) coefficients. |


# Oracle answers (netlist front end)

Answers to UNCERTAIN spec items found while building `tspice-units`, `tspice-expr` and
`tspice-netlist`. Each was run with `re/scripts/ltspice-run` (LTspice 26.1.1, batch mode);
the circuit and the observed `.log` result are given. See also the coordinator's broader
`oracle-answers.md` on main (OQ-xx numbering); where both cover an item they agree.

Parameter values were read with `.options logparams` ("Effective Parameter Values" in the log).

## 1. Expressions in `.param` (circuit t1/t2)

```spice
test
.param x=2
.param a=-2**2 b=-x**2 c=0-2**2 d=2**-1 e=-(2)**2 f=2**3**2 g=1|0&0 h=0&1|1 i=2^3 j=0^1 k=1+1>1 l=1?2:3+10 m=0?1:0?2:3
.param n=int(-2.5) o=round(2.5) p=round(-2.5) q=mod(-7,3) r=-7%3 s=mod(7,-3) t=sgn(0) u=(-8)**(1/3) v=pow(-8,1/3) w=sqrt(-4)
V1 1 0 1
R1 1 0 1k
.options logparams
.op
.end
```

| expr | value | conclusion |
|---|---|---|
| `-2**2`, `-x**2`, `-(2)**2` | 4 | unary minus binds tighter than `**` |
| `0-2**2` | -4 | |
| `2**-1` | 0.5 | exponent operand may be unary |
| `2**3**2` | 512 | `**` right-associative |
| `1\|0&0` / `0&1\|1` | 0 / 1 | `& \| ^` one level, left to right |
| `2^3` / `0^1` | 0 / 1 | `^` is XOR in `.param` (no warning printed) |
| `1+1>1` | 1 | comparison below arithmetic |
| `1?2:3+10` / `0?1:0?2:3` | 2 / 3 | ternary lowest, right-nested |
| `int(-2.5)` `round(2.5)` `round(-2.5)` | -2, 3, -3 | trunc; half away from zero |
| `mod(-7,3)` `-7%3` `mod(7,-3)` `mod(5.5,2)` | -1, -1, 1, 1.5 | C `fmod` |
| `sgn(0)` | 0 | |
| `(-8)**(1/3)`, `pow(-8,1/3)`, `(-2)**2.5`, `sqrt(-4)` | 0 | negative base, non-integer exponent -> 0 |
| `(-2)**3`, `(-2)**2`, `0**0` | -8, 4, 1 | |
| `pwr(-8,1/3)` / `pwrs(-8,1/3)` | 2 / -2 | |
| `round(0.5)` `floor(-0.5)` `ceil(-0.5)` | 1, -1, -0 | |
| `select(1.5,10,20,30)` / `select(0.4,...)` | 30 / 10 | round, 0-based |
| `table(-1,0,0,1,10,2,15)` / `table(3,...)` / `table(0.5,...)` | 0 / 15 / 5 | clamps, linear |
| `table(0.5,2,15,0,0,1,10)` | **error** `x-values must be monotonically increasing.` | in `.param` |
| `limit(5,1,3)` / `limit(1,5,3)` | 3 / 3 | median |
| `buf(0.5)`, `if(0.5,1,0)` | 1, 1 | **Boolean threshold is inclusive (>= 0.5)**, contrary to the help |
| `!0.5`, `u(0)`, `~0`, `inv(0.7)`, `uramp(-1)` | 0, 0, 1, 0, 0 | |
| `1==1`, `1!=2`, `1<>2`, `1>=1`, `1<2<3` | 1 | |
| `acos(-5)`, `asin(-5)`, `acosh(0.5)` | pi, -pi/2, 0 | real part |
| `boltz echarge planck kelvin gmin temp` | 1.3806503e-23, 1.602176462e-19, 6.6262e-34, -273.15, 1e-12, 27 | |
| `1 + 2 * 3` (spaces) | 7 | `.param` values may contain spaces |

### `xor()` in `.param` is not XOR (circuit t8)

```spice
.param x1=xor(0,1) x2=xor(1,1) x3=xor(0,0) x4=xor(1,0) x5=xor(0.7,0.2)
```
Result: 1, 0, **1**, **0**, 0, i.e. `xor(a,b)` = `!a` in `.param` context. In a B-source
`V=xor(1,0)` gives 1 (a real XOR). Implemented as observed (Param profile only).

## 2. B-source and E `value=` (circuit t8)

```spice
B1 a 0 V=2^3            -> 0, log: "Note: The caret character means XOR in this context..."
B2 b 0 V=buf(0.5)       -> 1
B3 c 0 V=if(0.5,1,0)    -> 1
B4 d 0 V=-2**2          -> 4
B5 e 0 V=2**3**2        -> 512
B6 f 0 V=1|0&0          -> 0
B9 i 0 V=0.5>0.4?7:8    -> 7
B10 j 0 V=round(-2.5)+int(-2.7)*10 -> -23
B13 m 0 V=table(5,0,0,1,10,2,15)   -> 15
E1 p 0 value={2^3}      -> 8, log: "Note: The caret character means exponentiation in this context..."
```
So `^` is XOR in B-sources but **power in E/G `value={}`** (profile `Profile::VALUE`).

## 3. Numbers (circuits num00..num36: `.param x=<lit>` plus `R2 1 0 <lit>`)

| literal | value | literal | value |
|---|---|---|---|
| 1a, 1x | 1 | 1mils | 2.54e-5 |
| 1min | 1e-3 | 1mega, 1megohm, 1MEGHz | 1e6 |
| 1e3k | 1e6 | 1e-3meg | 1e3 |
| 1ff | 1e-15 | 1k5 / 4u7 / 2meg2 / 1m5 / 1k05 / 1G5 | 1500 / 4.7e-6 / 2.2e6 / 1.5e-3 / 1050 / 1.5e9 |
| 1mil5 | 3.81e-5 (1.5 mil) | **1.2k3** | **1500** = (1.2 + 0.3) k |
| 1Mohm | 1e-3 | 10Farad | 1e-14 |
| 10Volts, 10_, 10Ω | 10 | 1.5e-3k | 1.5 |
| **1k5v, 1k5k, 6K34e3** | **error** | 1k- | error (expression `1k -`) |

Rule implemented in `tspice-units`: after an embedded-multiplier form only a non-identifier
character may follow; after a plain number any identifier tail is ignored.

POLY coefficient `-2.128+00` (circuit t10, from ADI.lib):
```spice
V1 a 0 10
E1 o 0 POLY(1) (a,0) -2.128+00 0.133E+00
```
`V(o)` = 11.172 = -2.128 + 0*10 + 0.133*10^2: the word is read as two numbers `-2.128` and
`+00` (not a Fortran exponent).

## 4. Parameter precedence in subcircuits (circuit t4)

```spice
.param p=4
.subckt sa a b params: p=1
.param p=2
R1 a b {p}
.ends sa
.subckt sb a b params: p=1      ; no local .param
.subckt sc a b                  ; local .param p=2 only
.subckt sd a b                  ; neither
X1 1 0 sa p=3 / X2 1 0 sa / X3 sb p=3 / X4 sb / X5 sc p=3 / X6 sc / X7 sd p=3 / X8 sd
```
R values: 3, **1**, 3, 1, 3, 2, 3, 4. Precedence: instance > `params:` default > local
`.param` > global. An instance may set a param the subckt never declares (X7).

## 5. Hierarchical names (circuit t5)

`.save V(xtop:n1) V(xtop:xu1:mid) I(xtop:xu1:R1) ...` gives raw variables
`V(xtop:n1)`, `V(xtop:x2:mid)`, `I(xtop:Rz)`, `I(xtop:x2:Rq)`, `I(xtop:xu1:C1)` for instances
written `XTop`, `XU1`, `X2`: the **instance path is lower-cased, the leaf device keeps its
case**, nodes are lower-case. `.global vcc` -> `V(vcc)`; `$G_BUS` -> `V($g_bus)`.
Subcircuit internals are not saved by default; `V(*)`/`I(*)` do not match them.
Implemented as `FlatCircuit::display_names`.

## 6. `.step` order (circuits t6, t6b, t6c)

```spice
V1 1 0 {a*100+b*10+c}
.step param b list 3 1 2
.step param a 1 2 1
.step param c list 5 4
.tran 1u
```
Log: `.step b=1 a=1 c=5`, `b=2 a=1 c=5`, `b=3 a=1 c=5`, `b=1 a=2 c=5`, ... `b=3 a=2 c=4`
(12 runs). The **first `.step` line is the innermost loop and is sorted ascending**; later
dimensions keep their written order (`c` runs 5 then 4). With `.op` the innermost dimension
becomes the x axis of one stepped OP plot instead of separate runs.

## 7. Lines and comments (circuit t7)

- `R1 a 0 1` followed by `+k` gives `Unknown parameter` at `k`: continuation inserts a space.
- `R2 a 0 {1k` / `* comment` / `+ *2}` gives 2k: a `*` line inside a continuation run is skipped.
- `V2 b 0 1 $ hspice comment` is accepted.
- `R4 a 0 r` with `.param r=1k`: `Undefined model "r".` A bare word in the value position of R
  is a model name.

## 8. `.lib` sections and string params (circuit t9)

```spice
.lib "t9lib.lib" fast            ; t9lib.lib has .lib slow/.endl and .lib fast/.endl sections
.include t9inc.inc
.param s="x" + 1 + 2 t=1 + 2 + "y" u="v"+1.5 w="w"+1e-9 z="z"+1/3 q="q"+1000000 qq=select(1,"a","b")
```
- With a **quoted** file name the section form works (`libp = 2` from section `fast`).
  Unquoted `.lib t9lib.lib fast` fails: the whole rest of the line is taken as the file name
  ("File not found.").
- `s = "x12"`, `t = "12y"` (numbers become strings before `+` is applied), `u = "v1.5"`,
  `w = "w1e-09"`, `z = "z0.3333333333333333"` (`%.16g`), `q = "q1000000"`, `qq = "b"`.
- `.param s="x" & 1` gives `Numeric value expected.`

## 9. Behaviour adopted from corpus files without an oracle run

LTspice ships these spellings in its own libraries, so they are accepted (warnings at most):
`.param X table(...)` without `=`; `.param K1 = (a)/(b)`; a missing `)` at the end of a
`.model` line; a stray `)`; stray `.ends`; `.ENDSS`; `.timedomain`; `VALUE {expr}` without
`=` on E/G; node groups `(a,b)` / `(a b)` on S/E/G; `TABLE {expr} = (x,y) ...` and
`TABLE {expr} ((x,y)(x,y))`; `tc = 0 -.25u 0 30p`; `tbl()` as a synonym of `table()`;
bare flags such as `NoJacob` on B-sources; ADI's proprietary `Ö§...` elements (parsed,
reported as unsupported only when instantiated).

## Simulator-engine findings (tspice-sim agent, oracle runs; circuits in conformance/circuits/sim/)

- **Thermal voltage:** k/q fits CODATA-2006 (8.6173433e-5 V/K, T = °C + 273.15) to within Newton noise. A diode with Is=1e-14 at 1 mA and 27 °C gives 0.6551189 V.
- **Diode Is(T):** `Is·exp((T/Tnom−1)·Eg/(N·Vt) + Xti/N·ln(T/Tnom))`, with Eg clamped to ≥ 0.1 eV (`Eg=0` behaves like 0.1).
- **Reported device currents** (e.g. `I(D1)`) come from the linearization at the last Newton iterate. In strongly nonlinear OPs they can differ from KCL by about 1e-4 relative (`sim/bjt_op`, Q2).
- **MOSFET level 1** adds gmin between drain and source. An off NMOS at Vds=5 V draws 1.0e-11 A = 5 V·(gmin d-s + gmin bulk-drain). The bulk diodes are true exponentials: the reverse current is −Is, not SPICE3's linearized −Is/Vt·V.
- **BJT substrate junction:** when Cjs (or Iss) is given, a gmin-shunted substrate junction exists. At DC, `Is(Q1)` = gmin·V(s,c') (`sim/bjt_ac`).
- **VDMOS Cgd(Vgd)** = Cgdmin + (Cgdmax−Cgdmin)·f, where f0 = π/(π+2) and:
  - for Vgd > 0: f = f0 + (1−f0)·tanh(a·Vgd);
  - for Vgd ≤ 0: f = f0·(1 + (2/π)·atan(a·Vgd)).

  This is continuous in value and slope, and matches the oracle's AC measurements to 1e-6. VDMOS vectors are `Id`, `Ig` and `Is` (there is no `Ib`).
- **Switch current sign:** `I(S1)` is reported as the current from n2 to n1, so it is negative when conducting from n1 to n2. `I(W1)` uses the n1→n2 convention.
- **SINE with Ncycles** holds its final value after the last cycle (damped, phase-shifted case `sources/sine_rl`). That final value equals Voffset only when Phi=0 and the cycles are whole.
- **Inductor flux vector `L1:flux`:** at the OP it is reported as 0 for Thevenin inductors (Rser=0, e.g. in a K statement); otherwise it is L·I. In tran the mutual flux is included.
- **.tf vectors:** `transfer_function`, `<src>#input_impedance`, `output_impedance_at_v(node)`. For a current output the last one is `<Vsrc>#Output_impedance` = 1e20.
- **Stepped .op:** the first vector of each run is the innermost step value (`temperature` for `.temp`/`.step temp`).

## Result names inside subcircuits (app agent, oracle run)

- Circuit: `V1 in 0 1; X1 in out sub; R2 out 0 1k; .subckt sub a b / R1 a n1 1k / C1 n1 b 1n / R3 n1 b 2k / .ends; .op` with `.save V(x1:n1) I(R1:x1) I(x1:R1) Ix(x1:a)`.
- By default only top-level nodes, top-level device currents and `Ix(x1:a)`/`Ix(x1:b)` (type `subckt_current`) are saved; internal nodes and devices are not.
- When saved, an internal node is `V(x1:n1)` and an internal device current is `I(x1:R1)`: the instance path comes first, lower-case (`X1` → `x1`), then the local name. `I(R1:x1)` is not a valid name. Port nodes inside the subcircuit carry the parent net name.

## Transient time points (tspice-sim agent, oracle runs)

Black-box study of the accepted time points (`numdgt=16`, `plotwinsize=0`) on R-C, resistive
and switch circuits: `V1 PULSE(0 1 0 1u 1u 0.5m 1m)` → 1k → 100n (`.tran 5m`); resistive
PULSE/PWL loads with corners during the initial step doubling; PWL with uic; sine-driven
S and W switches at several dTmax. tspice-sim now reproduces the R-C/PULSE/PWL grids exactly
(same point count, times equal to 1e-12 relative).

- **Start:** the first step is hmax·1e-5 and the *same* step is taken again (the first point is
  accepted without a truncation-error check). Both steps are backward Euler; trapezoidal from
  the third step. hmax = dTmax, else Tstop/1024.
- **Growth / LTE:** the SPICE3 rule. After an accepted point the next step is
  min(2h, h_LTE), h_LTE = sqrt(trtol·tol / max(abstol, |Δ³q|/12)) for trap (divided
  differences of the capacitor charge over the last 4 points; tol = max(abstol + reltol·max|i|,
  reltol·max(|q|, chgtol)/h); trtol = 2). The LTspice next steps equal this to 9 digits.
- **Rejection:** a trial whose estimate is below 0.9h is rejected and retried with exactly
  h_LTE (no further reduction factor).
- **PWL corners (and Tstart)** are SPICE3 breakpoints: the step is clipped to land on them,
  the next step is backward Euler with h = 0.1·min(interrupted step capped at hmax, distance to
  the next breakpoint), then doubling (respwl: 1.95e-8 after a 1.95e-7 step; 5e-10 when the next
  corner is 5 ns away).
- **PULSE corners are not breakpoints:** they are landed on, but the integration stays
  trapezoidal and is not cut. The step after the corner is min(max(2h, rest of the step that
  the corner interrupted), h_LTE), the interrupted step being uncapped by hmax (e.g. at 0.8 µs
  the planned step 0.8 µs is cut to 0.2 µs by the 1 µs corner; the next trial is 0.6 µs).
  A pulse edge of 1 µs is therefore often taken in a single step.
- **Voltage-controlled switch events** are located: the crossing step is rejected and the time
  of the threshold crossing estimated from the control voltage; LTspice lands on (or just
  before) the crossing, then takes a 1 ns step across, then restarts with 16× that step
  (1.6e-8 after 1e-9; 1.339e-7 after an 8.37e-9 crossing step) and doubles. A control exactly
  on Vt after landing is decided by round-off (`sim/buck`: ON at 20.005 µs, OFF at 10.005 µs).
- **Current-controlled (W) switches are not event-located:** the state flips at the next time
  point (`switches/iswitch`, edge between two 1 µs points).
- **Not reproduced:** step selection in purely resistive circuits driven by SINE sources and
  B-sources (steps vary between 18 µs and 89 µs with no reactive element, `meas/subinterval_probe`;
  every 3-4 steps a halved step in `behavioral/bsrc_tran`); the step shrinking towards a diode
  turn-off (`devices/buck_ideal` DCM onset). tspice-sim restarts with backward Euler after a
  junction turns off/on within one step, which removes trap ringing there; LTspice shows a
  few ringing samples instead.

## `.end` (lexical.md, dot-commands.md §4.8)

Ad-hoc oracle run (agent-feedback work, 2026-10-07). `t.cir`: `V1 a 0 1`, `R1 a 0 1k`, `.include endinc.inc`, `R3 c 0 1k`, `.op`, three `.meas op` lines, `.end`, then `.meas op after FIND V(a)`. `endinc.inc`: `R2 a b 1k`, `Rb b 0 1k`, `V3 c 0 2`, `.meas op inc_before FIND V(c)`, `.end`, `R4 a d 1k`, `Rd d 0 1k`, `.meas op inc_after FIND V(a)`.

| Question | Answer |
|---|---|
| Lines after `.end` in the top-level file | Ignored: `after` is not measured. |
| `.end` inside an included file | Ends that file only. `R4`/`inc_after` don't exist (`.meas … FIND I(R4)` gives "Current not found"), but `R3` and the includer's later `.meas` lines work. |
| `.meas` inside an included file | Honoured; it is printed first (in netlist expansion order). |

turbo-spice also adds a `note` diagnostic ("N statements after .end ignored"), which LTspice doesn't print.

## Hysteretic core inductor (Chan model; elements.md §12.5, models.md §11.1)

Oracle runs (transmission-lines/magnetics agent). Circuits: `conformance/circuits/magnetics/`
(`chan_loops`, `chan_reversals`: gapless core with `A=1 N=1 Lm=1`, so `L1:flux` = B and `I(L1)` = H,
driven by a PWL current through many reversals; `chan_gapped`: voltage-driven, gapped core).

- **Required parameters:** `A`, `Lm` and `N` must be given and non-zero ("Missing(or zero) cross
  sectional area / length of magnetic of core / number of turns for non-linear inductor."). `Lg`
  defaults to 0. No default series resistance (V = dflux/dt exactly). `Rser`/`Rpar` work; `I(L)`
  includes the Rpar current like a linear inductor.
- **Output:** `L1:flux` is the flux linkage `N·A·B`.
- **Major loop:** exactly `Upper(H) = Bs(H+Hc)/(|H+Hc| + Hc(Bs/Br-1)) + mu0·H` (falling branch),
  `Lower(H)` with `H-Hc` (rising branch); the virgin curve is `Binit = (Upper+Lower)/2`, in both
  directions from H = 0.
- **Gap:** `N·I = H·Lm + B·Lg/mu0`, solved for H (matches to 1e-15).
- **Symmetric minor loops:** after a reversal at (Hr, Bt) the branch is the major branch translated
  vertically: rising `Lower(H) + Bd`, `Bd = Bt - Lower(Hr)`; falling `Upper(H) - Bd`,
  `Bd = Upper(Hr) - Bt`. This applies whenever `Bd <= Br` (a symmetric loop with that offset exists);
  its tips lie on `Binit`, and past a tip (H >= 0 rising, H <= 0 falling) the trajectory follows
  `Binit`.
- **Asymmetric reversals** (`Bd > Br`): the new branch is `scale·basis(H) + offset`, basis
  `H < 0 ? Lower(H) + Br : Binit(H)` (rising) or `H > 0 ? Upper(H) - Br : Binit(H)` (falling),
  with scale/offset making it pass through the turning point and through the tip `Ho` of the loop
  the trajectory came from (`(Upper(Ho)-Lower(Ho))/2 = Bd_old`, on `Binit`). It is bounded by that
  loop's branch (`min(·, Upper(H) - Bd_old)` rising, `max(·, Lower(H) + Bd_old)` falling) and
  follows `Binit` beyond `Ho`. This is the construction of US patent 7,502,723 (Table 1); with it
  tspice reproduces `chan_reversals` to 1e-10.
- **Flux output at the operating point:** `L1:flux` of a hysteretic-core or `Flux=` inductor is
  reported as 0 in `.op` and at t = 0 of a transient, even with DC current (a linear inductor
  reports `L·I`). From the first time step on it is the real flux (`magnetics/adv_nl_flux_op`).
- **`Flux=` inductors have no default Rser** (5 mA DC through `Flux=1m*tanh(x/10m)` gives exactly
  0 V; a linear inductor gives 5 µV).
- `K` with a hysteretic (or `Flux=`) inductor is an error: "Mutual inductance statements aren't
  supported between non-linear inductors: L1."
- `K` accepts the InstName of a schematic inductor netlisted as `L§T1a` (`K1 T1a T1b 1`,
  examples/Educational/Electrometer).

## Switches (models.md §8)

Oracle runs; circuits in `conformance/circuits/switches/` (`sw_laws_dc`, `sw_epsilon_dc`,
`sw_vser_dc`: `.dc` sweeps of the switch voltage with the control fixed; `sw_sense_bsrc`,
`sw_lser`, `sw_ilimit_settle`, `sw_level2_tran`).

- **gmin:** every S switch has gmin (1e-12) in parallel; for level 1 it acts on `V + Vser`. W has none.
- **CSW** only knows `It`, `Ih`, `Ron`, `Roff`; `Ilimit`, `Vser`, `level`, `epsilon` give "Ignoring
  unknown model parameter". `oneway` on a level-1 SW is a syntax error.
- **Level 1 Ilimit is a hard clamp** of `g·(V+Vser)` at ±Ilimit (DC sweep exact, no tanh).
  In a transient the clamp lags: once limited, LTspice's current settles as
  `e[n+1] = e[n] - e[n-1]/2` (R load with `Ilimit·R/V = 1`) or `0.3(2e[n] - e[n-1])`
  (`Ilimit·R/V = 3/7`), i.e. `I = Ilimit·V/V_pred`, `V_pred` the linear extrapolation of the switch
  voltage from the two previous time points. tspice uses this when the two previous points were
  limited and the exact clamp otherwise (the entry overshoot, 0.16 %, is not reproduced).
- **Level 1 Vser:** `I = g·(V + Vser)`. Hard and hysteretic switches conduct both ways. A smooth
  switch (`Vh < 0`) with `Vser != 0` is one-way: it conducts with g only when
  `(V + Vser)·Vser < 0` and has Roff otherwise. `epsilon` has no effect on level 1.
- **Level 2:** bidirectional `Ilimit·tanh(g·V/Ilimit)` (default Ilimit 10 A) unless `oneway` or
  `Vser != 0` (`Vser=0` stays bidirectional). One-way: only n2 -> n1 conduction, for
  `d = -(V + Vser) > 0`; otherwise only gmin. With `epsilon`, `F(d) = Ilimit·tanh(k(d - eps + z))`
  for `d >= eps` and `a·d²` below, with `k = g/Ilimit`, `z = asinh(k·eps)/(2k)`,
  `a = Ilimit·tanh(k·z)/eps²` (continuous in value and slope; matches to 1e-11). Level 2 with
  Ilimit shows no settling lag in a transient.
- **Lser** behaves as an inductor in series with a level-1 switch. Level-2 switches ignore it
  (identical waveforms with and without `Lser=1u`, `switches/adv_sw_lser_l2`); W reports it as an
  unknown model parameter.
- **`I(S)` in a B-source** is the reported value (n2 -> n1 for S, n1 -> n2 for W).
- **`on` / `off` instance flags** (S and W): the initial state of a hysteretic switch for the
  operating point; the default is off. With the control inside the hysteresis band the state
  persists into the transient (`switches/sw_init`: `S1 ... on` conducts from t = 0 with
  `V(c) = 0.5` in a `Vt=0.5 Vh=0.2` band; `off` and no flag stay off; same for W).
- **Event location timing (not fully reproduced):** for hysteretic switches LTspice lands just
  before the trip point and crosses with a step that is not always 1 ns (`sim/switch_hyst`:
  1.73e-8 at the 1.4 V trip, then 16x); for a slow ramp it sometimes steps straight past the
  trip without landing first (control 0.70007 V after a 4.56 ns step for a 0.7 V trip). tspice
  always lands on the estimated crossing and crosses with a 1 ns step (LTspice uses 1 ns
  also with dTmax = 0.2 µs and 0.5 µs; tspice shortens it only for dTmax below 100 ns), so
  edges can be offset by up to one crossing step (known-diff `sim2/sw_ilimit`,
  `switches/adv_csw_hyst`).
- **Step control through a smooth transition (not reproduced):** with a level-2 switch driven
  by a 10 ns edge, LTspice takes steps of 0.32, 0.64, 0.16, 0.32, 0.64, 1.28 ns through the
  transition (cut, then doubled) where tspice doubles straight through (2.56 -> 5.12 -> 10 ns);
  levels match once the edge is resolved (`switches/adv_sw_lser_l2` uses 1 µs edges).

## Transmission lines (elements.md §14, §18, §19; models.md §9, §10)

Oracle runs; circuits in `conformance/circuits/tline/`, `ltra/`, `urc/`.

- **T (lossless):** the delayed port values are interpolated quadratically through the
  bracketing pair of history points and the point before them (`tline/tline_reflect`: the first
  samples of a delayed ramp match to 1e-9 only with this choice; linear interpolation gives
  7.41e-5 instead of 6.59e-5). With it `sim2/tline` and `tline_inverter` match to 1e-11.
  LTspice puts no breakpoint at `t + Td` for delayed corners.
- **T delayed-value refresh:** LTspice recomputes the delayed values for a new trial time only
  when the delayed time `t - Td` lies in a different history interval (between consecutive
  stored points) than the delayed time of the last accepted point. Otherwise it keeps the values
  it computed last, including those of a rejected trial at a later time. Accepted points
  therefore often repeat the previous point's delayed contribution exactly (`tline/tline_ic`:
  `V(a)` = -0.2546 at both 10.0336 ns and 10.0450 ns). With this rule `tline_freq`, `tline_ic` and
  `tline_reflect` match (1e-10, 3e-7 and 1.2e-3 nrms; the remaining `tline_reflect` difference
  is one step choice at the first delayed corner of T3).
- **T `F=` / `NL=`:** `Td = NL/F`, NL defaults to 0.25 (`tline/tline_freq`).
- **T `IC=v1,i1,v2,i2`:** used only with `.tran ... uic`; before `t = Td` the delayed port
  values are the IC values (`V1 - Z0 I1 = v2 + Z0 i2`, `V2 - Z0 I2 = v1 + Z0 i1`). Without uic
  they are ignored (all-zero response). `tline/tline_ic`.
- **T without `Td` and `F`** (also with `NL` alone) is accepted: a zero-delay line. With resistive
  terminations it settles like a wire, but during edges LTspice's delayed values lag (`V(b)` of a
  matched line starts 0.26 ns after `V(a)`); tspice simulates it as a wire (known-diff
  `tline/adv_tline_zero`). Missing `Z0` is an error: "T1: transmission line Z0 must be given".
- **K coefficient outside [-1, 1]** is accepted silently and clamped: `K1 L1 L2 1.5` gives the
  same waveforms as `K1 L1 L2 1` (`magnetics/adv_k_clamp`, also -2 -> -1). tspice warns.
- **URC without `L=`**: "URC instance U1: Length must be positive definite."
- **LTRA without `len`** runs in LTspice with meaningless results; tspice reports an error.
- **T with four distinct nodes** and a DC path through the line: one mode, as for the grounded
  line (`tline/tline_floating`).
- **O (LTRA):** only the SPICE3 cases are accepted: RLC, RC, LC and RG; any other G != 0 gives
  "Nonzero G (except RG) line not supported yet". LTspice logs "using linear interpolation
  because trytocompact option specified" (history compaction is on by default) and notes
  missing L/R/C as "assumed zero". RLC and LC transients match an exact piecewise-linear
  convolution with the analytic impulse responses to 1e-5 (`ltra_rlc`, `ltra_rlc_lossy`); AC
  matches the chain matrix exactly. **RC transients diverge in LTspice** (values grow to 1e294,
  also with `trytocompact=0`) and **RG in `.ac` fails** with "Matrix is singular"; RG transient
  and DC work (algebraic line). Output currents `Ia..Id(O1)` as for T.
- **Y (KSPICE TXL)** lines are accepted (`Y1 a 0 b 0 m`, `.model m txl R= L= G= C= length=`);
  no device currents are saved. LTspice's TXL is an approximate algorithm: the same line as
  O/LTRA differs from Y by ~4% after the first reflection. tspice simulates Y with the exact
  LTRA solver (known-diff `ltra/txl_rlc`).
- **U (URC):** the SPICE3 expansion. Model defaults are K = 1.5 (not 2.0 as in the help
  table), Fmax = 1G, Rperl = 1k, Cperl = 1p. The lump count is
  `max(3, int(ln(2 pi Fmax R C ((K-1)/K)^2)/ln K))`, 3 when `2 pi Fmax R C < 35`; `N=` overrides
  it. LTspice saves the parts as `I(U1#rlo1)`, `I(U1#rhi1)`, `I(U1#clo1)`, `I(U1#chi1)`
  (`rlo`: n1 side, `rhi`: n2 side, `clo`/`chi` to Ncom, no `chi` in the middle lump). tspice
  matches `urc_ac`/`urc_tran` to 1e-13.
- **Subcircuit pin currents and U:** LTspice leaves URC lines out of `Ix(x1:pin)`. A pin that
  reaches only a U element has no `Ix` vector, and a pin that also reaches a resistor reports
  only the resistor's current (`.op`, `X4 in o4 UR2` with `U1 a b 0` and `Ra a 0 1k` inside:
  `Ix(x4:a)` = 1.000e-3 A while the pin carries 1.091e-3 A). tspice reports the full pin current
  (intentional difference; `subckt/adv_lines_sub` compares only the common vectors).
- **U with `Isperl != 0`:** the capacitors are replaced by junction diodes `U1#dlo<i>`/`U1#dhi<i>`
  (same positions as `clo`/`chi`), anode on the line node, cathode on Ncom (a line above Ncom
  is forward biased). Each is a standard diode with area `K^(i-1)` and model `IS = s·Isperl·L`,
  `CJO = c1 = s·Cperl·L`, `RS = N·Rsperl·L` (N = lump count), `s = (K-1)/(K^(N-1)(K+1)-2)`,
  other parameters default (VJ = 1, M = 0.5). Fitted from `.op` runs with K = 1.5/N = 4,
  K = 2/N = 3 and K = 3/N = 6 (RS factor 4, 3, 6 = N); `urc/urc_isperl_ac` matches to 1e-10 and
  `urc/urc_isperl` (transient, reverse- and forward-biased lines) to 1e-3 nrms.

## Time step: no limit from SINE/SFFM sources

Oracle runs (2026-10-07). `V1 in 0 SINE(0 1 5k)`, `R1 in a 1`, `L1 a 0 100u`, `.tran 0 20m`: the
largest step is Tstop/1024 = 19.5 µs (ten points per period); an SFFM with 6.5 kHz content steps up
to 11.5 µs. LTspice does not cap the step at a fraction of the source period; the steps come from
the LTE alone. tspice-sim no longer caps it at period/50.
