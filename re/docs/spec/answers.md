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
- **B-source step control** is now reproduced (see "B-source step control" below). **Not
  reproduced:** the step shrinking towards a diode
  turn-off (`devices/buck_ideal` DCM onset). tspice-sim restarts with backward Euler after a
  junction turns off/on within one step, which removes trap ringing there; LTspice shows a
  few ringing samples instead.

## Source waveform step limits and the first step (accuracy agent, oracle runs)

Black-box runs of single sources into a 1 Ω resistor (`numdgt=16 plotwinsize=0`), comparing the
accepted time points. The log's `Total iterations` is exactly 2 per step in all of them, so no
step is rejected: the limits below are applied when the next step is planned, after a point
is accepted at time `t`. tspice-sim now reproduces every one of these grids exactly
(conformance/circuits/timestep/).

- **SINE** limits the next step to `(0.015 + 0.1·|cos φ(t)|) / Freq`, φ(t) = 2π·Freq·(t−Td) +
  Phi. Fitted on 80 steps of `SINE(0 1 1k)`, `.tran 0 5m 0 1m`: the residual of
  `θ = 0.03π + 0.2π·|cos φ|` (θ = 2π·Freq·h) is 1e-14. The same grid comes out with
  amplitude 1 or 100, offset 0 or 5, `reltol=1e-4`, `trtol=1`, damping `Theta=500`, and for an
  I source. The limit applies only from Td (a breakpoint) to the end of the last cycle; the end
  of the cycles is **not** a breakpoint (`SINE(0 1 1k 0 0 0 1.1)` has no point at 1.1 ms).
  Several sources: the minimum. With an R-C load the result is min(this, the LTE step).
- **SFFM** limits the next step to `(0.015 + 0.1·|cos φ(t)|) / (2·Fcar)`, φ the full modulated
  phase. Independent of MDI and Fsig (checked with MDI 2/5 and Fsig 100/300 Hz).
- **EXP** limits the step to a multiple of the active time constant. Between Td1 and Td2, with
  x = (t−Td1)/Tau1: Tau1/10 for x < 5, Tau1/5 for x < 30, then 10·Tau1. After Td2, with
  x = (t−Td2)/Tau2: Tau2/5 for x < 10, Tau2 for x < 30, then 30·Tau2 (one run each for
  the last two values). Td1 and Td2 are breakpoints.
- **First step** = min(hmax·1e-5, 1 ns, Tstep/100): `.tran 0 5m 0 1m` and `.tran 0 1m 0 1m`
  start with 1 ns; `.tran 0 10` with 1 ns (not 9.8e-8); `.tran 1p 10m` with 1e-14; `.tran 50n 1`
  with 5e-10.
- **Newton start point:** LTspice's iteration counts are only reached with a linear
  predictor (Newton starts from the extrapolation of the last two accepted points).
  `bench/ring_osc_50` without Tox: LTspice 47293 steps / 235522 iterations; tspice-sim
  47291 / 305256 without a predictor, 47291 / 249233 with it. The predictor also makes
  `sim2/cap_q_flux` and `devices/rectifier` grid-exact.
- **B-source with `time`** (`B1 a 0 V=sin(2*pi*1k*time)`, hmax 100 µs): steps alternate 1 µs and
  16 µs while the source moves fast, and double (32, 64, 100 µs) near the peaks. This is the
  B-source step control below.

## MOSFET level 1 gate capacitance with Tox (accuracy agent, oracle runs)

`Vg g 0 PWL(0 0 1m 3.3)`, `M1 d g 0 0 nch L=10u W=20u`, `NMOS(Level=1 Vto=0.7 Kp=100u
Tox=50n)`, Cox = 3.9·ε0/Tox·W·L = 138.1 fF, I(Vg) = Cgg·3300 V/s:

| Region | LTspice Cgg | Meyer (SPICE3) |
|---|---|---|
| accumulation (Vg ≈ 0) | 138.1 fF = Cox | Cox |
| depletion, Vg = 0.12 / 0.32 / 0.52 V | 0.54 / 0.15 / 0.08 Cox | 0.97 / 0.64 / 0.31 Cox |
| inversion, Vds = 0 | 206.3 fF = 1.49 Cox | Cox |
| saturation, Vds = 1.65 V | 134.5 fF = 0.97 Cox | 2/3 Cox |

This is models.md §6.1's "Yang-Chatterjee charge-based model, treated slightly differently
for Level=1", not Meyer. tspice-sim uses Meyer (its half-capacitance bookkeeping was off by a
factor of 2 before; fixed). With Meyer the 25-stage ring oscillator `conformance/bench/
ring_osc_50` has a period of 11.31 ns against LTspice's 11.23 ns (it was 9.91 ns with the
halved capacitances). Without Tox the two periods agree to 1e-6.

## `.end` (lexical.md, dot-commands.md §4.8)

Ad-hoc oracle run (agent-feedback work, 2026-10-07). `t.cir`: `V1 a 0 1`, `R1 a 0 1k`, `.include endinc.inc`, `R3 c 0 1k`, `.op`, three `.meas op` lines, `.end`, then `.meas op after FIND V(a)`. `endinc.inc`: `R2 a b 1k`, `Rb b 0 1k`, `V3 c 0 2`, `.meas op inc_before FIND V(c)`, `.end`, `R4 a d 1k`, `Rd d 0 1k`, `.meas op inc_after FIND V(a)`.

| Question | Answer |
|---|---|
| Lines after `.end` in the top-level file | Ignored: `after` is not measured. |
| `.end` inside an included file | Ends that file only. `R4`/`inc_after` don't exist (`.meas … FIND I(R4)` gives "Current not found"), but `R3` and the includer's later `.meas` lines work. |
| `.meas` inside an included file | Honoured; it is printed first (in netlist expansion order). |

turbo-spice also adds a `note` diagnostic ("N statements after .end ignored"), which LTspice doesn't print.

## Increment of the wrong sign in `.step` / `.dc` (oracle runs, 2026-10-07)

Circuits: `conformance/circuits/step/wrong_sign_incr.cir` (`.step D dmod(N) 1 2 -0.25` with
`.dc V1 2 0 0.25`) and `wrong_sign_param.cir` (`.step param r 2k 1k 250` with `.dc V1 0 1 -0.5`).

| Question | Answer |
|---|---|
| Linear range whose increment points away from stop | Not an error: LTspice prints `<file>(<line>): Corrected wrong sign of increment.` with a caret under the increment and flips its sign. `.step param r 1k 2k -250` runs 5 steps (1k..2k); `.dc V1 0 1 -0.25` gives 5 points. |
| Which commands | `.step` (param, model param) and `.dc` alike. For a stepped `.dc`, the `.dc` message is repeated before every step. |
| dec/oct | Not affected (no sign). |

turbo-spice emits a warning with the same text at the increment's span.

## B-source step control (`tripdv`/`tripdt`) (accuracy agent, oracle runs, 2026-10-07)

About 90 black-box runs of `B1 a 0 V=<expr>` into 1 kΩ (ramps `S*time` for S = 1e2..1e7 V/s,
sines through `V(in)`, `V(in)^2`, `abs()`; dTmax 0.2 µs..100 ms; Tstop 20 µs..10 s; explicit
`tripdv`/`tripdt`; two sources in one circuit), comparing the accepted time points. Circuits
kept in the corpus: `conformance/circuits/timestep/bsrc_trip_{ramp,sine,fast}.cir`.

- **Defaults:** tripdv = 1 (V for `V=`, A for `I=`), tripdt = **1 µs**, independent of Tstop
  and dTmax. Explicit `tripdv=1 tripdt=1u` gives identical grids. Everything scales with
  S/tripdv. `.options no_auto_tripdt` changes nothing here. An `I=` source with mA values
  never trips.
- **Planned trips.** Let `I` be the planned step *before* the dTmax cap (it keeps doubling
  while the actual step is capped: 131, 262, 524 µs planned while 100 µs are taken), `dv` the
  source's change over the last accepted step and `h_prev` the actual step before that one.
  After an accepted point, the source trips when `|dv| * I / h_prev >= tripdv / 2`. Then the
  next step is tripdt (only if the step would otherwise be longer), and the step after it is
  `min(I_next - tripdt, 16 tripdt)` (the rest of the step that the trip interrupted, at most
  16x), then the usual doubling. Examples (S = 1e3 V/s, dTmax 100 µs): 100, 100, 100, then
  1, 16, 32, 64, 100, 100, 100, 1, ... For S·tripdt > 1/512 the check after the 16·tripdt
  step trips again: 1, 16, 1, 16, ... (boundary seen between tripdt = 1.95 µs and 1.96 µs at
  S = 1e3).
- **Trial rejection.** A trial step longer than tripdt over which the source value moves by
  more than tripdv is rejected and retried with h/8 (`1e5*time`: a planned 13.384 µs rest is
  retried with 1.673 µs). The comparison is strict; exactly tripdv is accepted.
- **Several sources:** the **first** tripping source in netlist order sets the step. With
  B1 (sine, tripdt 1 µs) before B2 (ramp, tripdt 0.5 µs), the 0.5 µs steps appear only while B1
  does not trip.
- Steps of at most tripdt are never affected (`2e4*time` with dTmax 20 ns takes 20 ns steps
  with 0.4 V changes, no rejection).

tspice-sim reproduces all of these grids exactly (one exception: a 10 µs trial with a change
of exactly 1.0 V is decided by round-off in LTspice).

## Switch current limit (`SW` level 1 `Ilimit`) (accuracy agent, oracle runs, 2026-10-07)

Circuits: `V1 in 0 10`, `S2 in out2 ctl 0 SWL2`, `R2 out2 0 10`,
`SW(Ron=0.1 Roff=1Meg Vt=0.5 Vh=-0.2 Ilimit=0.5)`, control `PULSE(0 1 10u 1u 1u ...)` (or a PWL
ramp), dTmax 0.05/0.1/0.2 µs; also `Vh=0`, `Ilimit=5` (never limiting) and a constant control.
Kept in the corpus: `conformance/circuits/sim2/sw_ilimit.cir`, `sw_ilimit_ring.cir`.

- **Level 1 `Ilimit` is an abrupt clamp**, `|I| = min(g|V|, Ilimit)`: at Vc = Vt (g = 1/√(Ron·Roff))
  the output is exactly the unlimited divider value, where `Ilimit·tanh(gV/Ilimit)` would be
  0.13 % lower.
- **Overshoot and ringing after turn-on**: V(out2) reaches 5.0081 V (limit 5 V) and then
  rings with the per-step recurrence `e(n+1) = e(n) - e(n-1)/2` (e = V - 5 V): a period of 8
  time steps and a decay of 16 per period, whatever the step size. A constant control from
  t = 0 gives exactly 5 V. This is reproduced to 1e-11 by: (1) the clamped switch is stamped
  as its chord conductance `Ilimit/|V|` with no derivative terms, so Newton becomes a
  fixed-point iteration whose error halves each iteration; (2) the transient Newton starts
  from the linear predictor; (3) **on convergence the solution kept is the point of the last
  linearization** (the iterate the devices were loaded at), not the result of the final solve
  (SPICE3 keeps `CKTrhsOld`). In steady state that is one chord step from the predictor:
  e(n+1) = (2e(n) - e(n-1))/2. At the turn-on point the iteration runs until two iterates
  differ by less than reltol·|V| + vntol; the kept value 5.008101905 is the 9th iterate.
- The reported switch current is not the KCL current: it is the chord conductance times the
  switch voltage of the final solve (5.0081 V on 10 Ω reports 0.500405 A). Not reproduced
  (tspice reports the clamped current, 0.5 A).
- **Smooth switches (`Vh < 0`) limit the step** while the control crosses the transition
  window: about a quarter of the window per step (`(Vc - (Vt - |Vh|)) / 2|Vh|` advances by
  0.245-0.28 per step) independent of Ron/Roff, the load and Ilimit; it looks like a
  truncation-error estimate on the smoothstep. Not reproduced: the grids differ by a few
  points around each transition.
