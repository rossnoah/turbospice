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
  Over six fresh ideal-switch bucks (PULSE gates with 5–30 ns edges, Vt = 2–5 V, 100 µs, edges
  read at V(sw) = 6 V) LTspice had **not** toggled at 117 of 134 exact landings. tspice (Vh = 0)
  therefore always takes the not-toggled case: it
  lands just before and crosses with 1 ns (`switches/sw_edge_on_vt`: a 5 ns step from the
  PULSE corner to the 2.5 V point of a 10 ns gate fall; LTspice's V(sw) falls 0.47 ns after the
  threshold, crossing inside the 5 ns step put it 2.7 ns early with an inductive load). This
  matches 6 of the first 12 V(sw) edges of `sim/buck` to < 1e-11 s (previously 2); in the
  others LTspice's round-off put the state change into the landing step, and tspice's edge is
  2–3 ns late there (`sim/buck` V(sw) nrms 0.080, was 0.032). On the six bucks the summed edge
  error against LTspice is 5.3/27/2.2/5.3/6.8 ns and 941 ns (a DCM case) with this rule, against
  26/76/26/37/13 ns and 33 µs (edges lost) when tspice's own round-off decides, as on `main`
  (`switches/sw_edge_on_vt_multi`: 39 of 40 edges within 0.01 ns, one 1.8 ns late). Hysteretic switches keep landing steps of up to 16 ns as the crossing
  (`switches/adv_csw_hyst`: an 11.3 ns landing step matches LTspice).
  The 16× restart is still subject to the truncation-error check, with divided differences
  that span the jump: when the switch opens an inductor into a clamp (`timestep/switch_event_lte`,
  a flyback with an RCD clamp) LTspice's step after a 0.9 ns crossing is 1.7 ps, then doubles.
  tspice skipped that check for one step and took 2–5 ns over the spike (26001 points against
  LTspice's 40945 in 100 µs); with the check it takes 40711.
- **Current-controlled (W) switches are not event-located:** the state flips at the next time
  point (`switches/iswitch`, edge between two 1 µs points).
- **Newton failure at a hard-switching edge (bench issue 5)**: a VDMOS (`Vto=3 Kp=20`, Rg 2 Ω)
  switching 12 V through 5 Ω, gate `PULSE(0 10 1u 20n …)`, `.tran … 1.5e-7` max step: LTspice
  lands on the 1 µs corner (a 53.392 ns step) and its next point is 0.2235680 ns later, then it
  doubles. The step after the corner is exactly 0.004·h_landing + 0.0005·h_trial (h_trial = the
  distance to the next corner: 10/20/40 ns rise → 0.218568/0.223568/0.233568 ns; a 68.928 ns
  landing → 0.285712 ns). It is a Newton failure: with `.options itl4=20` (or a 50 Ω load,
  Vin = 1 V, or Kp = 0.2) LTspice takes the whole 20 ns edge in one step, as tspice does
  (Newton converges there in 7 iterations). Without Cgd and Cjo the cut is the same, so it is
  not a truncation-error rejection. In the bench's VDMOS buck this cut is what resolves
  LTspice's turn-on edges: V(out) averaged over 2.8–3 ms is 4.38265 V (itl4=10) and 4.41222 V
  (itl4=20) in LTspice, 4.38596 / 4.38693 V in tspice, against 4.3815–4.3818 V for both engines
  at a 5 ns or 1 ns cap. Not reproduced: it depends on LTspice's exact Newton iteration count
  (`vdmos/buck_fine_step` checks the converged waveform instead).
- **B-source step control** is now reproduced (see "B-source step control" below). **Not
  reproduced:** the step shrinking towards a diode
  turn-off (`devices/buck_ideal` DCM onset). tspice-sim restarts with backward Euler after a
  junction turns off/on within one step, which removes trap ringing there; LTspice shows a
  few ringing samples instead.

## A-device and ideal-diode time steps (timestep agent, oracle runs, 2026-10-07)

Our circuits, all with `.options numdgt=16 plotwinsize=0`; the ramps are `V1 in 0 PWL(0 0 1 10)`
(`.tran 1`, hmax 976.5625 µs) into `A1 in 0 0 0 0 0 n1 0 SCHMITT Vt=1.8 Vh=1m`. Kept in
`conformance/circuits/timestep/` and `behavioral/adev_flop_op.cir`.

- **Thresholds of untimed A-devices are not located.** A SCHMITT/BUF without Trise driving
  1k: the step goes 0.179759513 → 0.180736076 (one hmax) straight over the 1.801 V crossing,
  the output jumps at the first point past it. The integration stays trapezoidal: a DFLOP
  output with 10 pF on its 1 Ω Rout rings ±2 mA at every step from the first edge on
  (`adev_clock_edge`, grid equal to the point).
- **Timed devices (Trise/Tfall, no Td) bound the crossing.** `A2 0 n1 0 0 0 0 out 0 AND
  Trise=…`: a trial step in which the gate's output decision flips is rejected while h is
  longer than about 0.465·dur (accepted up to 0.458·dur, rejected from 0.472·dur over
  Trise/Tfall = 10 ns..1 ms) and retried with h·(1 + 0.1·(dur − other)/(dur + other))/6,
  dur the time of the transition being made and other the opposite one (exactly h/6 for
  Trise = Tfall: 976.56 → 162.76 µs; 6.383 for 50 µ/200 µ; 5.546 for 200 µ/20 µ). The step
  after the accepted crossing is dur/8 (25 µs for 200 µs, 2.5 µs for 20 µs), at most the
  opposite transition time (20 µs for Trise=200 µ Tfall=20 µ). The ramp is linear but lags
  the accepted point by half of the step that follows it (0.0625 V after 25 µs with Trise=200 µ
  into 1 MΩ; 0.73 µs when that step is the 1.46 µs step limit, `adev_glitch`), and a breakpoint
  falls at 0.9·dur. The slope is the full swing over Trise/Tfall, also when a transition turns
  back half-way. Near its end LTspice's output rings (±0.5 %) or decays exponentially
  (τ ≈ T/16..T/20), i.e. the ramp carries its own trapezoidal state; the output level into a
  load is 0.5 V into 1 kΩ with Trise=200 µ, 0.1 V with Trise=1 m, 0.227 V into 1 kΩ with
  Trise=40 µ Rout=100. Both follow from the output stage below.
- **A-device outputs with Trise/Tfall** (`behavioral/adev_trise_load`, `adev_trise_ac`). The
  output of a digital device with Trise or Tfall is not a ramp behind Rout but a driver into an
  internal 100 nF capacitance to the common pin (pin 8): the current into the pin is
  `(Vtarget − V)/R`, `R = (Trise·Tfall/(Trise+Tfall))/1 µs` (the parallel combination of the two
  times in µs: 100 Ω for Trise=Tfall=200 µ), and towards a high target it is limited to
  `Irise = 100 nF·|Vhigh−Vlow|/Trise`, towards a low one to `Ifall = 100 nF·swing/Tfall`. The
  target steps at the decision (+Td); the limited current charges the 100 nF at swing/Trise, so
  unloaded the pin ramps in Trise and the end is the RC tail (τ = R·100 nF = T/20 for
  Trise=Tfall), integrated with the trapezoidal rule (the ringing). Into 1 kΩ the limit current
  (0.5 mA for 1 V over 200 µs) sets the level: 0.5 V (0.1 V with Trise=1 m); a load light
  enough for the driver to stay linear gives the divider level Rload/(R+Rload) (Trise=1 m,
  R = 500 Ω, into 20 kΩ: 0.976 V). Only the current towards the
  target is limited: a low pin held below Vlow is pulled up through R alone. A given Rout (or
  Rhigh/Rlow) is a resistance from the pin to pin 8 while the target is at that level (Trise=40 µ
  Rout=100 into 1 kΩ: 0.227 V). `Cout` is ignored; `Tau` together with Trise/Tfall is an error
  ("Time constants and rise/fall times cannot be specified for the same part."). Pin 6 has its
  own identical stage. In `.ac` the output is R ∥ 100 nF (∥ Rout) while the driver is linear,
  100 nF alone while it is current-limited (1 kΩ load), and the plain Rout for a Td-only
  output; the `.ac` raw has no `I1`/`I2` input-pin currents for A-devices. At the knee where
  the driver leaves its limit LTspice's pin current has a one-point spike that is not in the
  node voltages (left out of the comparison).
- **Either of Trise/Tfall defaults to the other** (XOR with only Tfall=5u rises in 5 µs too,
  `adev_tfall_only`).
- **Pin 6 of a timed device ramps on its own**: a BUF with Td=20u Trise=50u Tfall=10u has pin 7
  rising over 50 µs and pin 6 falling over 10 µs, both from 20 µs after the decision
  (`adev_td_pin6`).
- **COUNTER transitions with Trise do not bound the step** and add no breakpoint (stepped over
  at the 1.95 µs step limit with Trise=2u, `adev_counter_trise`); the ramp lag is the same.
- **Flip-flops at the operating point** (DFLOP, SRFLOP) are reset whatever S/PRE say, and /Q is
  the logic complement of 0 V instead of Q: Vhigh=0 Vlow=-5 gives Q = /Q = −5; Vhigh=2 Vlow=−1
  gives −1 / 2; Vhigh=−1 Vlow=−3 gives −3 / −3. Gates (BUF) are not affected. With Trise, /Q
  then ramps from that level from t=0 on; a timed DFLOP reads D (here its own /Q) at the new
  point (`adev_toggle_neg`: toggles at the 5.05 ns clock crossing with /Q at −2.478 V).
- **Ideal diodes (Ron/Roff/Vfwd/Vrev)**: knees are not located and do not restart the
  integration; a rectifier on `SINE(0 5 1k)` and a triangle through Vfwd and Vrev give the
  identical grid (`ideal_kink`, `ideal_breakdown`). When the region change makes the node
  jump (the diode catches or releases a floating node: a bridge into an LC filter,
  `ideal_bridge_dcm`; DCM onset in `sim/buck`) LTspice cuts the step (48.8 → 12.6 → 3.1 µs
  before the bridge diodes catch the node) and the node then rings under the trapezoidal rule
  (31, 19, 29, 22, 26, 25.06 V) while the steps shrink. tspice rejects a trial whose region
  change comes with a jump of more than 1 V with h/8 and keeps the trapezoidal rule; the
  ringing sequence is then nearly the same (32, 18, 32, 19, 30, 22, 26, 25.06 V).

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

## Analyses workstream (oracle runs; circuits in conformance/circuits/net, output/)

### `.net` (dot-commands.md §3.5)

Circuits `net/net_vsrc_rout` (`V1 in 0 AC 1 Rser=50`, R/C/L ladder, `Rout out 0 75`, `.net I(Rout) V1`),
`net/net_isrc_1port` (`I1 0 in`, `.net I1`), `net/net_vnode_rinrout` (`.net V(out) V1 Rin=50 Rout=50`),
`net/net_bjt_amp` (CE amplifier).

| Question | Answer |
|---|---|
| Vector names and order | `S11 S21 S12 S22 Z11 Z21 Z12 Z22 Y11 Y21 Y12 Y22 H11 H21 H12 H22 Zout Yout Zin Yin`, each as `<name>(<source>)` (e.g. `S11(V1)`), before the normal `.ac` vectors. A 1-port has only `S11 Zin Yin`. |
| `.raw` types | S: `S-parameter`; Z, Zin, Zout, H11: `impedance`; Y, Yin, Yout, H22: `conductance`; H21, H12: `H-parameter`. |
| What the network excludes | The input source with its Rser (Z11 = 10 − j159 for R1 + C1 with port 2 open) and the output resistor when the port is `I(Rout)` (Z22 = Rser(L1) + jωL1 + 1/jωC1). With `V(out)` nothing is removed (R4 stays in Z22). |
| Port polarity | V source: n+ is the + terminal. I source: the node it pushes current into (n−) is + (`I1 0 in` gives Zin = V(in)/1). Output resistor: its n+. |
| S-parameter definition | Power waves on real references: S = R^−½ (Z − R)(Z + R)^−1 R^½ with R = diag(Rin, Rout). Matches to 1e−15. |
| Zin / Zout | Input impedance with port 2 terminated in Rout; output impedance with port 1 terminated in Rin. |
| H | H11 = 1/Y11, H12 = −Y12/Y11, H21 = Y21/Y11, H22 = det Y / Y11. |

### `.wave` (dot-commands.md §3.4)

Circuits `output/wave_stereo`, `output/wave_bits`, `output/wave_tstart`, plus a stepped probe.

| Question | Answer |
|---|---|
| Header | RIFF/WAVE, 16-byte PCM `fmt ` chunk (tag 1), container `ceil(bits/8)` bytes per sample, `bits` as given; no pad byte after an odd-sized `data` chunk. |
| Sample times | From Tstart in steps of 1/rate; the time is accumulated (`t += 1/rate`) and a sample is written while `Tstart + t <= Tstop`. `.tran 1m` at 10 kHz gives 10 samples (the 11th time is 1.0000000000000002 ms); Tstart = 0.5 ms gives 6. |
| Interpolation | Linear between the computed time points (checked with dTmax = 0.25 ms on a 1 kHz sine). |
| Scaling and clipping | Clipped to ±1. 1 byte: unsigned `128 + round(127 v)`. 2 bytes: `round(32767 v)`. 4 bytes: `round((2^31−1) v)`. 3 bytes: the 4-byte value shifted right by 8 (−1 gives 0x800000). Bits below the requested depth are cleared (12-bit = 16-bit value & 0xFFF0; 1-bit = 0x00 or 0x80). |
| Traces | `V(node)` and device currents (`I(R1)`, `Ib(Q1)`). `V(a,b)` is a syntax error. |
| `.step` | One file; it holds the last step. |

### `.noise` generators (dot-commands.md §1.3)

Circuits `analysis/noise_misc`, `noise_order`, `noise_behavioral`, `noise_bsrc_rpar`, `noise_diode_bias`,
`noise_diode_n2`.

| Question | Answer |
|---|---|
| Vector order | By device type B, Q, M, C, W, D, L, J, R, S, V, then netlist order (subcircuit devices are flattened in place, `v(x1:D1)`). A semiconductor's mechanisms precede its total. |
| `gain` type | `gain` for a V-source input; `impedance` for an I-source input (with `i(inoise)`). |
| V source | `Rser` is a noisy resistor (`v(V1)`), also for the `.noise` input source itself. |
| Inductor | Explicit `Rser` and `Rpar` are noisy (`v(L1)`); the implicit 1 mΩ Rser is not (no vector at all). |
| B source | `R=` contributes only the thermal noise of gmin (4kT·gmin, *not* of R), plus Rpar. `I=` with Rpar: Rpar noise. `I=`/`V=` without Rpar and E/F/G/H: no vector. `V=` with Rpar is an error: "Parallel resistance is only allowed for behavioral current sources, not voltage sources." |
| Diode shot noise | `2q·|Id + gmin·Vd + 2·Is/N| + 4kT·gmin` (Id excludes gmin). It is 4kT(gd + gmin) at zero bias and 2qId in forward bias. Fitted on bias sweeps from −1 V to forward, N = 1, 1.5, 2, gmin = 1e-12 and 1e-18, to 1e-5. |
| Idealized diode (Ron/Roff) | `rs` is the thermal noise of the present segment's resistance (Ron when conducting); `sid` is 2q|I|. |
| Stepped single-frequency sweep | With `.step` and a one-point `.ac`/`.noise` sweep, the innermost step parameter replaces `frequency` as the axis (type `param`), like a stepped `.op`. |
| Stepped `.noise ... list f1 f2` | LTspice drops the second frequency of the first step (5 points for 3 steps × 2); not reproduced. |

### `.fra` and `@`/`&` devices (dot-commands.md §1.7, elements.md §24)

Circuits `fra/fra_loop`, `fra_zm`, `fra_multitone`, `fra_two`, `fra_tstop`, `fra_margin`, `fra_buck`, plus ~25
probes (frequency lists, `oct`, `fcoarse`, `tavgmin`, `delay`, `nmax`, `pp*`, `intnode`, `refnode`).

| Question | Answer |
|---|---|
| Frequencies | `fstart·2^(k/oct)` below `fend`, plus `fend`; below `fcoarse` only whole octaves; `flist` values are added (duplicates kept, analysed twice). Default `oct` 4, `tsettle` 10/fend, `pp0` 1 m. |
| Groups | Grouped from the lowest frequency: a base plus the next integer multiples, `nmax(f)` tones at most; run from the highest base down. Log line per group: `FRA @1 - Simultaneous frequencies [1000, 2000, 4000] Hz applied from time 0.00026625 to 0.00138625 sec`. |
| Group length | `ramp + tsettle + N·T_base + 0.08·T_top` (N whole base periods ≥ `tavgmin`); the first group has a `sin(π/2·t/Tr)` amplitude ramp, `Tr = min(T_top/4, tsettle)`. `delay` shifts the start; a finished analyzer's stimulus drops to 0. |
| Stimulus | Gain mode: `V(in) − V(out) = Σ a_i sin(w_i(t − o))`, Rpar 1 mΩ. `zm`: current into `in`, Rpar 1 TΩ. Several tones are scaled so the peak of the sum is the base tone's amplitude. Outside `.fra` (e.g. `.tran`) it is 0 and `I(@1)` is still saved. |
| Time steps | `Tstop` = end of the last group (or `Tstop=`); max step `min(Tstop/1024, 0.01/f_top)`; group boundaries restart like breakpoints. |
| Measurement | `gain = V(in,ref)/V(out,ref)` (ref = `refnode`, else ground), `impedance = V(in)/I`; Fourier integral over the last N base periods (matches LTspice to < 1 % on our circuits). The first group is not reproduced: LTspice's value there is neither the steady-state answer nor a plain DFT of any window we tried; we use the window after `tsettle` with its mean removed (within ~1–11 % of LTspice). |
| Result file | `<name>.fra_<inst>.raw` (`@loop` → `fra_loop`), plot `Frequency Response Analysis`, complex, ascending frequency: `gain_1` (`impedance_1`), `V(stimulus_1)` = pp (`I(stimulus_1)`), `gain_1_<intnode>` = V(intnode)/V(out), `probe_<n>` = V(p+,p−)/V(r+,r−). A probe whose name matches no analyzer is attached anyway. |
| Margins | `FRA Instance @1: F(0dB) = 3.519 kHz, Phase Margin = 132.2 degrees, Gain Margin not found (phase does not cross 0 degrees).` (log-frequency interpolation; `inf Megahertz`/`inf` when not found). Also in the `.db` as `PhaseMargin_1`/`GainMargin_1` (value, AT). Analyzers with probes and `zm` analyzers print no margins. |
| `Tstop` too early | `FRA Instance @1: Insufficient number of time points for 2000 Hz; skipping analysis of this frequency.`; the result file holds the finished frequencies. |
| Errors | No `@` device: `.FRA requires at least one enabled fra device.` `.fra steady` / `nodiscard` / `step` / positional numbers: syntax error. |
| Not reproduced | The stimulus phase after a group change: LTspice is close to phase-continuous but differs by up to 1/100 cycle (rule not found). The gain-margin frequency: LTspice does not interpolate the 0° crossing linearly (`fra_buck`: 19.6 dB at 3.754 kHz where linear interpolation gives 17.4 dB at 3.518 kHz). |

### `.tran steady` / `step` (dot-commands.md §1.6)

Circuits in `/tmp` probes (plain RC/Rload, `I1 ... step(1, 2)`).

| Question | Answer |
|---|---|
| `steady` without an SMPS steady-state detector (an OTA with `EAclk`) | Nothing is simulated (0 iterations, empty `.raw`); the log ends with `Don't know how to detect this circuit's steady state.` Same with `nodiscard`, and with `step` when a stepped load exists. |
| `step` without a stepped load | `Step load response simulation requested without defining a stepped load in circuit.` |
| `step(...)` on a current source without `.tran ... step` | Ignored; the source keeps its DC value. |
| Detector present (OTA with `EAclk`) | The log gets `Steady state detection information:`. On detection: `Continuous switching mode steady state detected at time 0.00030000999999999997s. 10/10 clock cycles processed.`, `Time span: ...s`, `Switching frequency: ...Hz`; the run stops `ststclocks` cycles later and (without `nodiscard`) the `.raw` keeps only those cycles, times rebased to 0. A `linear` OTA never detects. The detection criterion is not reproduced (it is scale-invariant, independent of `Iout`, shifts with `ststclocks`, `sstol` and the loop time constant); we run to Tstop. |

### `.options` echo in the log

Probe circuits with each option set.

| Question | Answer |
|---|---|
| Echoed values | After `method = ...`, options that differ from their defaults print as `gmin = 2e-12`, `abstol`, `reltol`, `chgtol`, `trtol` (default 2), `volttol` (= vntol), `sstol`, `MinDeltaGmin`, then `noOpIter = true`, `bypass = true`. |
| `threads=N` | `Maximum thread count: N`. |
| `trapdamp` > 0.1 | `Limiting TrapDamp to .1` three times with no newline, before `solver = Normal`. |
| `noopiter` | `Direct Newton iteration for .op point skipped.` and `Starting Gmin stepping` precede the gmin-stepping line. |
| Trivial OP | All sources zero: `.OP point found by inspection.` twice for .op/.tran/.ac/.fra (per step in stepped runs), once for a .dc. A stepped .dc lists its `.step` lines after that, without blank lines. |
| Accepted, no visible effect | Every option in crates/tspice-netlist/params.json parses (each one confirmed by an oracle run); `loginternals`/`logtiming` add LTspice's internal statistics block (not reproduced). |
## MOSFET levels 1, 2, 3, 6 (MOSFET workstream, oracle runs)

Circuits: `conformance/circuits/mos/` (`l23_dc`, `l6_dc`, `mos_temp`, `l1_charge_ac`,
`charge_ac`, `charge_tran`). Capacitances were measured as small-signal matrices: one device
copy per AC-driven terminal, `.ac list` at 1 MHz, `C_xt = -Im(I(V_xt))/ω`.

**DC equations.** Levels 2 and 3 are the Berkeley SPICE3 `moseq2`/`moseq3` (Nsub/Tox/Tpg/Nss
preprocessing, Xj, Ld, Nfs, Ucrit/Uexp, Delta, Neff, Vmax, Theta, Eta, Kappa) to 1e-9, with:
- level 3 channel-length modulation as in current SPICE3 derivatives (`Kappa` in Emax; the
  `vdsat/8` smoothing below saturation), but SPICE2's *derivative* expressions: gds starts from
  the linear-region form in every region, gmbs has no Theta term, dfdrain/dVds always includes
  `-fd²/vdsc`. The AC conductances match only this way (they are not the exact derivatives of
  the current: `NMOS(Level=3 Vto=.7 Tox=20n Nsub=1e16 Uo=600 Theta=.1 Vmax=1e5)` L=2u W=10u at
  Vgs=Vds=5: Id 1.91046e-3, gm 5.4585e-4, gds 1.8875e-4 (numerical dId/dVd: 5.05e-5));
- level 3 at Vds=0 in weak inversion: gds = β·(Vgsx−Vth) without SPICE's exp factor;
- level 2: when the Grove-Frohman Vdsat is clamped at 0 the derivatives are 0 too.
- `Wd` narrows the channel of levels 1, 2 and 3 (W−2·Wd); `Rds` sits between the internal
  drain and source (in series with Rd and Rs): with Rds=10k Rd=100 Rs=50 the off current at
  3 V is 3/10150.
- Level 6 is SPICE3 MOS6 except: `Sigma` has no effect; the bulk junctions use SPICE2's
  linearized reverse branch (I = Is/Vt·V for V ≤ 0) and their gmin shunts are not counted in
  Id/Ib; no gmin across drain-source; `Is(M)` is reported as −Id−Ig−Ib + 2·I(bulk-source
  junction) (sign error) and Id excludes the gate-capacitance current.
- Levels 1–3 add gmin drain-source in DC but not in the small-signal (AC) gds.
- **Temperature:** SPICE3 `mos{1,2,3}temp` (KP/T^1.5, phi(T), vbi(T) = vto − type·γ√φ +
  ½(Eg(Tnom)−Eg(T)) + type·½(φ(T)−φ), Is/Js with exp(−Eg/vt+Eg1/vtnom), Cj/Pb as SPICE3)
  matches NMOS and PMOS at −40/27/125 °C to 1e-8.

**Charge model (levels 1, 2, 3; same for all three).** Present when Tox is given (levels 2/3:
always, Tox defaults to 1e-7). Cox = Cox'·W·Leff·m (drawn W: `Wd` does not change it).
With vfb = type·(type·vbi − φ) (the polarity is applied twice: for NMOS this is vbi − φ; a PMOS
with Vto=−.7 γ=.4 φ=.65 has vfb = +0.2725 in n-normalized voltages), K1 = model parameter `K1`
(default 0.25, independent of γ):
- vgb ≤ vfb: Qg = Cox(vgb − vfb);
- vgs ≤ vth = vfb + φ + K1√x, x = φ − min(vbs,0): Qg = Cox·K1·(√(K1²/4 + vgb − vfb) − K1/2),
  Qb = −Qg;
- inversion: A = 1 + K1/√x·(1/2 − 1/(3.488 + 1.6728·x)) (fit to 1e-6 over x = 0.01…99),
  vdsat = (vgs−vth)/A; saturation: Qg = Cox(vgs − vfb − φ − vdsat/3), Qb = −Qg + ⅔Cox(vgs−vth),
  Qd = 0; triode (BSIM capMod=0 0/100 form): T1 = 2vdsat−vds, T3 = vds²/(3T1),
  Qg = Cox(vgs−vfb−φ−½(vds−T3)), Qd = ¼CoxA(2vds−T1−3T3), Qs = ¼CoxA(T3−T1−2vds).
- In inversion the body bias is clamped at 0 but the vbs derivatives of the clamped point are
  kept (the AC matrix at vbs>0 equals the one at vbs=0). `Xqc` is ignored.
- **Transient charge under forward body bias** (oracle, `mos/charge_fwd_body`: level 1, bulk
  ramped −0.3 → +0.3 V in 1 µs, gate current read): in depletion and accumulation the gate
  charge follows vgb through vbs = 0 unchanged. In inversion it is linear in vbs > 0 with about
  1/7 (0.142–0.143) of its slope at vbs = 0⁻, for vgs = 2/3/4 V, saturation and triode, K1 =
  0.25/0.5, φ = 0.7/0.9 (`I(Vg)` 2.03e-8 → 2.88e-9 A at Vgs = 3 V). Under forward bias the
  inversion charge therefore no longer meets the depletion charge at threshold: the charge
  steps there. Newton cannot converge on a charge step at small time steps, which is why
  CMOS rings and latches abort at `reltol` ≤ 1e-5 in LTspice (5-stage level-3 ring: "time step
  too small … Mp4"; SR latch at 1e-5: "… instance Mpa1"; at 3e-6 it runs > 90 s) and did in
  tspice (bench issues 2 and 4). The step also sets off trapezoidal ringing in the gate current
  that lasts for the rest of the run (`mos/charge_fwd_threshold`: level 1 NMOS with the bulk at
  +0.3 V and a PMOS mirror, gates ramped 0 → 2 V over 1 µs: I(Vg) rings at ±1.8e-4 A until
  1 µs). tspice keeps LTspice's charge and reproduces that ringing. **Only as a convergence
  fallback** (a run that would otherwise abort with a too-small step, which LTspice does too)
  tspice switches, for the rest of the run, to a smoothed charge: it adds the size of the step,
  cox·k1·(√((√φ + k1/2)² − vbs) − k1/2 − √φ), to qg (and takes it from qb) at vgs = vth, fading
  quadratically to zero 0.1 V into inversion, and differentiates the clamp exactly. It logs a
  warning when it does. A first version used the smoothed charge in every transient: the charge
  values were LTspice's away from threshold, but the ringing was gone (I(Vg) peaks 100× smaller,
  waveform nrms 0.86 against 0.05). An unclamped body bias everywhere in inversion also
  converged, but moved the converged period of an 11-stage level-1 ring by +3.2e-4.
- The 16-element capacitance matrix matches to 1e-9 for NMOS/PMOS, levels 1–3.
- Transient step control uses the gate and drain charges (and the junction charges), not the
  bulk charge: the accepted time points of `charge_tran` match LTspice exactly.
- **Noise (levels 1-3):** `nlev` defaults to 2: flicker Kf·gm²/(f^Af·Cox'·W·Leff); nlev 0/1:
  SPICE2 Kf·Id^Af/(f·Cox'·Leff²); nlev 3: channel noise 8kT/3·β·Vgst·(1+a+a²)/(1+a)·Gdsnoi
  (a = 1 − Vds/Vgst in the linear region) for levels 1 and 2, and no channel noise at all for
  level 3. With `m=2` the densities are those of two parallel devices
  (`conformance/circuits/mos/noise_nlev{0,3}`).
- Level 6 uses Meyer capacitances in transient (C/Cox = 1, 2/3, … as SPICE3) but has **no
  small-signal model at all**: every AC terminal current is 0.

## BSIM3v3 and BSIM4 (levels 7/8/49, 14/54; MOSFET workstream, oracle runs)

Circuits: `conformance/circuits/bsim3/`, `conformance/circuits/bsim4/`.

- LTspice's levels 7, 8 and 49 are the Berkeley BSIM3v3.3.0 code and levels 14 and 54 the
  Berkeley BSIM4.6.1 code: a translation of the reference sources (`third_party/bsim/`)
  reproduces DC sweeps, temperature steps, binning, small-signal capacitance matrices,
  transient and noise to 1e-12 (e.g. `.model N8 NMOS(Level=8)` L=1u W=10u, Vds=1.5:
  Id = 3.1579282051098035e-4 at Vgs=3; `.model N14 NMOS(Level=14)` L=1u W=10u:
  Id = 1.3282800094881774e-3 at Vgs=1). The defaults are Berkeley's, including L = W = 5u for an
  instance without L/W (not `.options defl/defw`): `M1 d g 0 0 N8` at Vgs=Vds=1.5 gives
  Id = 2.234743646e-10, the same as L=W=5u.
- LTspice runs Berkeley's parameter checks: BSIM3 prints `Pd = 0 is less than W.`; BSIM4
  fatal checks stop the run (`Fatal: Vsat at current temperature = ... is not positive.`,
  e.g. `tempMod=1` with the default `At=3.3e4`).
- BSIM3 accepts LTspice's `Rd`/`Rs` model parameters: they replace Rsh·NRD / Rsh·NRS
  (`Rsh=10 Rd=5 Rs=5` gives 5 Ω each). HSPICE extensions `ACM`, `HDIF`, `TLEV`, `TLEVC`, `XL`,
  `XW` are accepted and ignored ("Ignoring BSIM parameter XL" in the log).
- BSIM3/BSIM4 add no gmin across drain-source; the junction gmin shunts are inside the
  reported Id/Ib.
- BSIM4 accepts only its own junction names (`Cjs/Cjd`, not BSIM3's `Cj/Cjsw`).
- BSIM4 internal source/drain nodes for `tnoiMod=1` exist ("Source conductance reset to
  1e3 mho" is printed even without series resistance).
- Noise sources are named `v(M1.rd)`, `.rs`, `.id`, `.1overf` (BSIM3) and additionally
  `.rg`, `.rbps`, `.rbpd`, `.rbpb`, `.rbsb`, `.rbdb`, `.igs`, `.igd`, `.igb` (BSIM4).
- Reported currents of BSIM4 devices with internal gate/body networks (`rgate_rbody`):
  DC currents are the true terminal currents. In transient, Ig of `rgateMod=3` leaves out
  the overlap-charge current on the mid-gate node, Ib with `rbodyMod` leaves out the
  junction-capacitance currents, and Is = -(Id+Ig+Ib). In `.ac`, Ig of a device with
  `rgateMod` 1, 2 or 3 is reported with the opposite sign (= -(current into the gate)).
- **NQS:** the transient NQS models are simulated (BSIM3 `nqsMod=1`, also accepted on the
  model card; BSIM4 `trnqsMod=1`): output waveforms match the Berkeley charge-deficit model.
  The reported terminal currents leave out the channel-charge path through the NQS node (they
  are the quasi-static charge currents). Step control includes the NQS charge for BSIM4 but
  not for BSIM3 (`conformance/bsim4/nqs_tran` time points). BSIM4 `acnqsMod=1` (model or
  instance) is the Berkeley AC NQS model: no effect at low frequency, but at 1-10 GHz the
  drain voltage of a 5 kohm-loaded device differs by up to 7% from the QS model (coverage
  `bsim4_ac4`, `bsim4_ac5`; an earlier note here said it had no effect). BSIM3: not modelled
  (`bsim3_ac3`).
- `.step param vd list ...` combined with `.ac list <one frequency>` produces a .raw whose
  runs cannot be separated (single-point runs); use at least two frequencies.

## VDMOS (MOSFET workstream, oracle runs; circuits in `conformance/circuits/vdmos/`)

- **Vto(T)** without `vtotc` follows SPICE3 MOS1 with gamma = 0: Vto + ½(Eg(Tnom) − Eg(T))
  + type·½(φ(T) − φ) (`Phi`, default 0.6, with SPICE's φ(T)); with `vtotc` it is
  Vto + vtotc·(T − Tnom). Kp(T) = Kp·(T/Tnom)^Bex.
- **P-channel:** Vto is given in the device's own polarity (`Vto=-2 pchan` turns on at
  Vgs = −2; `Vto=2 pchan` conducts at Vgs = 0).
- **Ksubthres** smooths the overdrive: Vgst_eff = k·ln(1 + exp(Vgst/k)), with
  k(T) = Ksubthres·(1 + tksubthres1·ΔT + tksubthres2·ΔT²).
- **`subthres`** (undocumented, used by bundled models) is a different parameter, a current:
  LTspice converts it to a Ksubthres k = f(x), x = subthres/(Kp(T)·W/L·(1 + Lambda/mtriode))
  (independent of Vto, Vds, temperature except through Kp(T), and of `m`). f is smooth with
  k ≈ √(2x) for small x, f(0.01) = 0.125734, f(0.05) = 0.254183, f(0.2) = 0.454866; x is clamped
  to [≈4.0e-4, 0.5] (k between 0.0272206615 and 0.6688948687) and the subthreshold model is off for
  x < 3.75e-6. LTspice evidently solves for k iteratively (results carry ~1e-6 noise and a
  staircase just above the lower clamp); tspice-sim interpolates a 401-point oracle table.
- **Theta:** Id is divided by (1 + Theta·Vgst_eff) in both regions.
- **Body diode:** conductance of its exponentials is limited to 1e12 S, beyond which the
  current continues linearly (breakdown with Ibv=1e-10, Nbv=1, Bv=30 grows by 1e12 A/V above
  ≈31.22 V). Resistor tempcos: R(T) = R·(1 + Tr1·ΔT + Tr2·ΔT²) for Rd, Rs, Rg, Rb.
- **gmin** shunts drain-source but is not part of the reported Id/Is (an off device at
  Vds = 5 V: Id = 6e-12, supply current 1.1e-11).
- **Geometry:** with neither L nor W on the instance, W/L = 1 (Kp used directly); if the
  instance gives one of them the other defaults to `.options defl/defw` (`W=4` alone multiplies
  Kp by 4/100u). Binning selects with L = defl when L is not given.
- **Thermal parameters** (`Rthetaja`, `Cheatsink`, `R1..R6`, `C1..C6`, `Tambient`) and
  `iexponent`/`imult` are accepted but have no effect on a 3-terminal VDMOS (a 4th node must
  equal the source, a 5th is an error).
- **Noise** (`v(M1.rd)`, `.rs`, `.rg`, `.rb`, `.sid`, `.fid`): `nlev` defaults to 2:
  flicker Kf·gm²/(f^Af·Cox'·W·L) with Cox' = εox/100nm and the instance W, L (defw/defl when
  not given); nlev 0/1: Kf·Id^Af/(f·Cox'·L²); nlev 3: channel noise
  8kT/3·β·Vgst·(1+a+a²)/(1+a)·Gdsnoi with a = 1 − Vds/Vgst in the linear region
  (otherwise 8kT·gm/3).
## Resistor and capacitor `.model` cards (models.md §11.2, oracle-answers OQ-M6)

Oracle runs (2026-10-07); the circuits are `conformance/circuits/rcmodel/*.cir`, two temperatures (27, 77 °C) each.

| Question | Answer |
|---|---|
| Instance syntax | The model name comes before the value: `R1 a 0 RM 1k`. `R1 a 0 1k RM` is `Unknown parameter`. |
| Model `R` (alias `scale`) | Multiplies the instance value (`RES(R=2)`: 1k → 2k). Ignored for a geometric (Rsh) resistor. |
| Geometric resistor | Without an instance value, `R = Rsh·Leff/Weff`. `l`/`w` come from the instance, else the model `defl`/`defw` (defw defaults to 10 µm). `Leff = l − 2·dlr` if `dlr` is given, else `l − narrow`; `Weff = w − 2·dw` if `dw` is given, else `w − narrow`. An instance value wins over Rsh. |
| Model tempcos | Factor `(1 + tc1·dt + tc2·dt²)·1.01^(tce·dt)` (tce in %/°C). Model `tc=` is ignored with the warning "Ignoring RES parameter TC". |
| Instance tempcos with a model | The instance factor `(1 + Σ tcN·dtᴺ)·1.01^(tce·dt)` (any length `tc=` list) **multiplies** the model factor. Both use `dt = T − model tnom` (global tnom without one); instance `temp=` fixes T. |
| `m=` | Divides the resistance (parallel copies). |
| Capacitor model (`CAP` or `C`) | `C` and `scale` both multiply the instance value. Geometric: `C = cj·Leff·Weff + cjsw·2·(Leff + Weff)` with the same `narrow` rule. `tc1`/`tc2` relative to the model `tnom`; instance `temp=` honoured. Instance `tc1=` on a capacitor is `Unknown parameter`. |
| Model `short` | Not a parameter ("Ignoring unknown model parameter"). |

## VBIC (BJT level 9 / 4) (models.md §4.3)

Oracle runs (2026-10-07); circuits in `conformance/circuits/vbic/`. tspice ports the VBIC 1.2 equations from ngspice's VBIC (same Spice3 implementation by D. Warning that LTspice credits); LTspice matches it to the convergence tolerance (to 1e-7 with `reltol=1e-7`) with these differences:

| Question | Answer |
|---|---|
| Resistance defaults (`.op`, `.dc`, `.tran`) | Rcx, Rci, Rbx, Rbi, Re, Rs and Rbp all default to 0.1 Ω (as documented). |
| Resistance clamp | Every resistance below 1 mΩ (including 0 and 1 µΩ) is raised to 1 mΩ: `Rci=0`, `Rci=1u` and `Rci=1m` give identical results. |
| Defaults in `.ac` / `.noise` runs | Rcx, Rbx and Re default to 0 (so 1 mΩ) instead of 0.1 Ω, for the operating point as well (`.ac` with `Vb=0.85`: Ic 1.8689 mA default vs 1.7459 mA with explicit 0.1 Ω). Rci, Rbi, Rs, Rbp keep 0.1 Ω. |
| `rth`, `cth` | Ignored (no self-heating): identical results with and without. |
| `Eaic` / `Eais` | Both names set the IBCIP/IBCNP activation energy (ngspice `EAIS`); the IBCI/IBEIP activation energy stays 1.12 (`Eaic=1.0/1.2` leave IBCI unchanged at -40/125 °C; `Eaic=1.2` changes IBCIP exactly like `Eais=1.2`). |
| Overlap caps Cbeo, Cbco | Used in transient, ignored in `.ac` (V(c) has no imaginary part with only Cbeo). |
| Reported currents, DC/transient | `Ic` = Irci − Ibep (gmin terms included), `Ib` = Irbx, `Ie` = Ire, `Is` = Irs, all in the NPN frame: for a PNP the signs are those of the normalized device (Ib(Q1) = −26.788 mA where the base terminal current is +26.786 mA). |
| Reported currents, AC | The true terminal currents (`Ic` equals the current of the collector load), physical sign for PNP. |
| Noise | Sources named `rc rci rb rbi re rbp ic ib ibep 1overfbe 1overfbep rs iccp` (no Ibex term). The `rbp` thermal noise (with Rbp's conductance) sits across Re (E–EI), not across Rbp. The Ibep shot and flicker noise use Ibep including its gmin term. Flicker: `m·Kfn·(|I|/m)^Afn / f^Bfn`. |
| Transient with `Qco > 0` | Not reproduced (an LTspice artifact). Circuit `vbic/qco_tran` (`Vin` ramps 0.6 -> 0.82 V in 1 us through 100 Ohm into the base, 1 kOhm collector load from 5 V, `Qco=1e-13 Gamm=1e-10 Rci=30 Vo=2`): LTspice's `.op` at 0.82 V gives V(c) = 0.29815 V, but its transient settles at a value that depends on the maximum time step (0.3076, 0.3213, 0.3607 V for 100 ns, 10 ns, 1 ns) and on Qco (0.2991, 0.3032, 0.3213, 0.3607 V for 1e-15 ... 1e-12 at 10 ns) and stays there (20 us run). A physical steady state cannot depend on the step, so tspice settles to the `.op` (known-diff). The earlier circuit (10 ns ramp to 1 V) is not a valid golden: LTspice stops with "Time step too small" at 6.34 ns and the `.raw` holds only those 29 points. |
## Hysteretic core (elements.md §12.5; oracle runs, circuit conformance/circuits/devices/ind_hysteretic.cir)

- Lm and A are required; Lg defaults to 0 and N to 1. Rser follows the linear-inductor default.
- Minor loops: after a reversal at (Ht, Bt) the trajectory is the major branch translated
  vertically through the turning point (`Lower(H)+Bd` rising, `Upper(H)-Bd` falling) when
  Bd <= Br (the major-loop half-width at H=0). It rejoins the initial magnetization curve
  `Binit` where the half-width falls to Bd. With Bd > Br the branch is an affine map of the
  Bd=Br loop through the turning point and the tip of the loop it came from, clipped by that loop.
  Probe: Hc=16 Bs=.44 Br=.10, virgin rise to H=101 then fall to H=20: B - Upper(H) = -0.016013.
- The operating point magnetizes a virgin core. The device saves `<name>:flux` = N*A*B.
- With a gap the core field solves N*I = H*Lm + B(H)*Lg/mu0. In the oracle circuit (decaying 1 kHz
  sine current, with and without a gap) V and I agree within 1.2e-3 relative max error.

## Random functions in behavioral expressions (oracle runs)

- `B1 a 0 V=gauss(1)` and `V=flat(2)`: fatal `Function not supported in this context.`
- `V=select(1,10,20,30)`: fatal `This function is not supported in this context.`
- `V=mc(10,0.1)` is accepted and gives a constant draw (9.616 in one run). Instance values such as
  `R4 d 0 {gauss(1k)}` and `V5 e 0 {flat(1)+mc(5,0.2)}` are accepted and drawn once. We draw mc() of
  constants once at elaboration. The draws cannot match LTspice's generator.

## Current-source table= / load / Trigger= (oracle; circuits in conformance/circuits/sources/)

- `I1 n+ n- table=(v1,i1, ...)` / `tbl=`: the input is V(n+,n-). Interpolation is linear and the
  ends are held (`isrc_table`).
- `load` flag: `I = max(I0,0)*f(V)` with V = V(n+,n-). f = 1 for V >= 0.5, `1-(1-2V)^2` for
  0 <= V < 0.5 and `4V` below 0 (an Ohmic 0.25/I0 ohms). It is independent of I0. A negative value
  (constant, or a waveform while negative) gives zero current, not "load ignored"
  (`isrc_load_dc`, `isrc_load_tran`).
- `Trigger=` on a current source is fatal: `Unknown parameter`.
- E with four nodes and `tbl=(...)` is fatal (`Unknown parameter`). `table=(...)` works, as do
  `G n+ n- nc+ nc- table=(...)`, `TABLE {expr} = (x,y) ...` and `value={table(...)}`
  (`controlled/g_table_forms`).

## Source Trigger= (oracle; conformance/circuits/sources/vsrc_trigger.cir)

- The trigger is evaluated at each accepted time point. When it goes false->true at the accepted
  time t0, the waveform restarts as w(t - t0) from the next point on. Example: Vt rises 3u..3.01u;
  the first true point is 3.01u, and a PWL starting at 2 V reads 2.02 V at 3.03u (slope 1 V/us).
- When the trigger becomes false at an accepted point (7.016u, V(t)=0.4), the source returns to
  the sequence's first value w(0) from the next point on. That value is V1 for PULSE/EXP, the
  offset for SINE and the first value for PWL. Each later rising edge restarts the sequence.

## wavefile= (oracle; conformance/circuits/sources/wavefile.cir, our own .wav files)

- Sample k is at time k/fs, with linear interpolation. Before t=0 (and at the operating point) the
  value is the first sample; after the last sample, the last sample is held.
- Scale: 16-bit /32768, 24-bit /8388608, 8-bit unsigned (u-128)/127 (255 -> 1.0). `chan=`
  selects the channel (0-based). Current sources use the same scale in amperes.
- A missing file gives `Could not open wavefile.`

## Step loads (oracle; conformance/circuits/sources/isrc_step_list.cir)

- `I1 a 0 1m step(2m,3m,0.5m)` without the `.tran ... step` modifier simulates with the plain value
  (1m). A step list with fewer than two distinct values is fatal: `There must be at least two
  unique step currents in the step list.`
- `.tran 0 10m step` or `.tran 0 10m steady` on a circuit without an SMPS macromodel stops with
  `Don't know how to detect this circuit's steady state.` We have no steady-state detector, so
  both modifiers always give this error.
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
  edges can be offset by up to one crossing step. In `sim2/sw_ilimit` and
  `switches/adv_csw_hyst` the edges agree in number and land within 0.4 ns (2.5e-6 of the
  span) of LTspice's, with matching levels (nrms < 5e-3); both are compared by edge timing
  (tolerance passes since 2026-10-07, previously known-diffs).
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
- **T without `Td` and `F`** (also with `NL` alone) is accepted: `F` defaults to 1 GHz, so
  `Td = NL/1GHz` = 0.25 ns (0.5 ns with `NL=0.5`). A matched line's far end starts exactly
  0.25 ns after the near end, and the delayed values match `Vin(t - 0.25n)` to 1e-9
  (`tline/adv_tline_zero`, devices workstream 2026-10-07; formerly read as a lagging
  zero-delay line). Missing `Z0` is an error: "T1: transmission line Z0 must be given".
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
  no device currents are saved. LTspice runs the KSPICE TXL algorithm (third-order Pade fits of
  the characteristic admittance and the propagation function, recursive convolution, integer
  picosecond history, lossless shortcut when `R/L < 5e5` and `G < 1e-2`): ngspice's copy of that
  code agrees with LTspice to 0.2%, and tspice's port of it (`devices/txl.rs`) to 3.7e-4 of span
  (`ltra/txl_rlc`) and 1e-12 (`ltra/txl_g_lossless`, a G line). A fit whose elimination finds no
  pivot is an error, "TXL: can not choose a pivot" (`R=5 L=250n G=2m C=100p length=0.3`; with
  `G=0.2m` it runs). The DC operating point is the exact line (series R).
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

Merge note: this is consistent with "Source waveform step limits" above. The SINE limit there,
(0.015 + 0.1·|cos φ|)/Freq, is at least 15 µs at 5 kHz, so in this run the Tstop/1024 = 19.5 µs
cap governs most steps. There is no static period/50 cap; the dynamic limit stays.

## Time step after Tstart (merge lead, oracle runs, 2026-10-07)

`V1 a 0 PWL(0 -1.5 1m 1.5)`, `R1 a 0 1k`, `V2 b 0 SIN(0 0.9 1k)`, `R2 b 0 1k`:

| `.tran` | points | step after Tstart |
|---|---:|---|
| `0 2m 0 0.25m` | 54 | SINE limit, up to 115 µs |
| `0 2m 0.5m 0.25m` | 255 | 6 µs = (2m − 0.5m)/250 |
| `0 2m 1m 0.25m` | 250 | 4 µs = (2m − 1m)/250 |
| `0 2m 0.5m` | 775 | 1.953 µs = Tstop/1024 (the smaller cap) |

With Tstart > 0, from Tstart onward the step is also capped at (Tstop − Tstart)/250.
tspice-sim now does the same: 254, 775 and 251 points. `conformance/circuits/output/wave_tstart`
passes again.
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
## Which symbol shapes LTspice fills (render workstream, P1-05)

Answered from real LTspice 26.1.1 window captures (captured with the local oracle runtime; local, not committed) and the help screenshots (`image11`, `image12`), looking at the drawing only.

| Shape in the `.asy` | Drawn by LTspice |
|---|---|
| `RECTANGLE` (IC and block bodies, e.g. the LT8610 and LT1766 parts in 07 and image11) | Filled with the component fill colour (pale yellow in the default palette), then outlined. Wires that pass behind the body are hidden. |
| Op-amp triangle made of `LINE`s (`opamp.asc` U1 in 02) | Not filled: the grey background shows through. |
| `CIRCLE` (voltage source V1 in image11) | Not filled. |
| `ARC`, `LINE` | Never filled. |

So only `RECTANGLE` shapes are filled. turbo-spice fills them in a first pass over all symbols (`renderScene` in `app/src/schematic/render.ts`, colour role `--sch-fill`), so outlines, pins and labels stay on top. Shapes drawn on the schematic itself (not in a symbol) are not filled.

## Which way ground and COM flags point (render workstream, P0-09)

Answered from the real LTspice 26.1.1 window capture of the 100 W schematic (local, not committed), looking at the drawing only.

| Case | Drawn by LTspice |
|---|---|
| Ground flag with the wire or pin attached from above (the usual case: R22, C6, R23 in 06) | Hollow triangle, base edge on the flag point, apex down. No lead. |
| Ground flag whose only attachment comes from below (the flag on V2's `+` pin, which sits below the flag, in 06) | The same triangle flipped: base on the point, apex up, pointing away from the attachment. |
| Ground attached only from one side (horizontal wire end) | UNCERTAIN: not in any capture. turbo-spice points it away from the wire (sideways), by symmetry with the vertical case. |
| Attachments from several directions, or none | Points down. |

COM uses the same rule (a short lead ending in an open V arrowhead, pointing away from the attachment). turbo-spice: `groundDirection` in `app/src/schematic/scene.ts`.
## Rotation WINDOW overrides (P0-08, edit workstream)

Observed in LTspice-saved schematics (the example corpus shipped with LTspice 26, 8629 `.asc` files; counting the most common `WINDOW` set per symbol and orientation; no files copied). The GUI rotation itself can't be driven headless, so this is the saved-file evidence. Lines are `WINDOW id x y just size`, after `SYMBOL <name> x y <orient>`.

| Symbol | R90 / M90 | R270 / M270 | R180 / M180 | R0 / M0 |
|---|---|---|---|---|
| res (4874/4928 at R90) | `0 0 56 VBottom 2`, `3 32 56 VTop 2` | `0 32 56 VTop 2`, `3 0 56 VBottom 2` | `0 36 76 Left 2`, `3 36 40 Left 2` | none |
| cap | `0 0 32 VBottom 2`, `3 32 32 VTop 2` | `0 32 32 VTop 2`, `3 0 32 VBottom 2` | `0 24 56 Left 2`, `3 24 8 Left 2` | none |
| ind | `0 5 56 VBottom 2`, `3 32 56 VTop 2` | `0 32 56 VTop 2`, `3 5 56 VBottom 2` | `0 36 80 Left 2`, `3 36 40 Left 2` | none |
| diode | `0 0 32 VBottom 2`, `3 32 32 VTop 2` | `0 32 32 VTop 2`, `3 0 32 VBottom 2` | `0 24 64 Left 2`, `3 24 0 Left 2` | none |
| voltage | `0 -32 56 VBottom 2`, `3 32 56 VTop 2` | `0 32 56 VTop 2`, `3 -32 56 VBottom 2` | `0 24 96 Left 2`, `3 24 16 Left 2` | none |
| current | `0 -32 40 VBottom 2`, `3 32 40 VTop 2` | `0 32 40 VTop 2`, `3 -32 40 VBottom 2` | `0 24 80 Left 2`, `3 24 0 Left 2` | none |
| npn, nmos | no consistent set (every rotated instance carries windows, but they vary: users move them) | | | none |

Rule: at quarter turns the name goes above and the value below the body, horizontal, at the body's extent across the pin axis and the pin midpoint; at half turns the two default windows trade their y; R0 and M0 keep the symbol defaults. Hidden `123`/`39` windows written by the source editor follow 0 and 3. turbo-spice (`app/src/schematic/windowOverrides.ts`) writes this table for the standard parts, derives the same rule for other in-line two-pin parts, and uses a generic "horizontal text right of the body" fallback for transistors and anything else. It rewrites the windows only while they still equal what it would have written for the old orientation, so hand-placed text is never moved.

## Wire current sign (P1-17, edit workstream)

Convention, not oracle-verified (LTspice's Alt+click on a wire can't be driven headless): the current of a wire is built from Kirchhoff's current law as the sum of the currents flowing into the part terminals beyond the wire (`I(R1)` into pin 1 of a two-terminal part, `-I(R1)` into pin 2, `Ic(Q1)`/`Ix(U1:OUT)` for others). The arrow on the canvas points left to right (or top to bottom) and positive current flows that way. When the net loops around the wire, or labels carry current out of sight on both sides, no expression is offered.

## Wire merging and pin shorts (P2-16, P2-19, edit workstream)

Behaviour from the LTspice help ("the wire will automatically be cut such that the resistor is now in series", Drafting Options "Allow direct component pin shorts"); not checked against a saved GUI edit. turbo-spice splits wires at the pins of a part placed or moved onto them and drops the piece shorting two pins of that part (kept when pin shorts are allowed), drops zero-length wires and exact duplicates, and merges collinear wires that overlap along a length. Wires that only touch end to end are not merged, so T-junction splits stay.
## PWL options, SCOPEDATA and source TABLE (elements.md §9.4, §20.8)

Ad-hoc oracle run (components work, 2026-10-07). `t.cir`: `V1 a 0 PWL SCOPEDATA=scope.txt` (scope.txt: `0 0`, `0.001 1`, `0.001 3`, `0.002 0`), `V2 b 0 PWL TIME_SCALE_FACTOR=2 VALUE_SCALE_FACTOR=3 file=pts.txt` (pts.txt: `0 0`, `1m 1`, `2m 0`), `V3 c 0 PWL REPEAT FOR 2 (0 0 1m 1 2m 0) ENDREPEAT`, `I1 0 d TABLE(0 0 1 1m 2 1.5m)`, `I2 0 f tbl=(0,0,1,1m,2,1.5m)`, each with a 1k load, `.tran 0 3m 0 10u`, `.meas` FIND at the times below.

| Question | Answer |
|---|---|
| SCOPEDATA syntax | `PWL SCOPEDATA=<file>` is accepted. Points with equal x are averaged: V(a) at 1 ms = 2. |
| SCOPEDATA with decreasing x | Rejected: "Decreasing X-values not permitted." (with points `0 0`, `0.001 1`, `0.002 0`, `0.001 3`). |
| Scale factors with `file=` | Both apply to file points: V(b) at 2 ms = 3 (the file's point at 1 ms, value 1). |
| `REPEAT FOR n (…) ENDREPEAT` | Accepted when the last value equals the first. With `(0 0 1m 1)` LTspice stops: "Conflict: Last value differs from first value." V(c) at 1.5 ms = 0.5. |
| `TABLE(v i …)` and `tbl=(…)` on a current source | Both forms are accepted. |

The Source dialog writes these forms (`app/src/schematic/sources.ts`).
## Descending linear `.step` ranges (dot-commands.md §.step)

Oracle run (simulate workstream, 2026-10-07). `desc.cir`: `V1 a 0 1`, `R1 a 0 {r}`, `.step param r 3k 1k 1k`, `.op` (and `desc2.cir`, the same with `.tran 1u`), with `.options numdgt=16 plotwinsize=0`.

| Question | Answer |
|---|---|
| Is a linear `.step` whose increment points away from the stop value an error? | No. LTspice negates the increment and prints `desc.cir(4): Corrected wrong sign of increment.` followed by the line and a `^^` caret under the increment token, at the top of the log (before the banner). |
| How many runs? | Three: r = 1k, 2k and 3k. |
| In which order? | Ascending (`.step r=1000`, `r=2000`, `r=3000` in the log and the `.raw`), not 3k→1k. |

turbo-spice applies the correction in `tspice-session` (`prep::fix_step_signs`) before elaboration, with a `step-sign` warning located at the increment token; the elaborated steps are already ascending. Covered by `crates/tspice-session/tests/run_control.rs` and the conformance case `conformance/circuits/step/descending_sign.cir`.

## Netlist and output naming parity (engine workstream, 2026-10-07)

Oracle runs with our own circuits; each answer is covered by the conformance case named in brackets. The harness now checks every case's vector names, types and aliases against the golden `.raw`/`.op.raw` (`vars=any` opts out); the only remaining difference is `ltra/ltra_rc`, where LTspice's own output is unstable (a fresh run of the same netlist writes `I(C6)`, which the golden lacks, and sometimes aborts with "Time step too small").

| Question | Answer |
|---|---|
| Capacitor `xN` (`C1 a b 1u x2`) | N capacitors in parallel, a synonym for `m=N`; the later of `xN` and `m=` wins. Only decimal digits count: `x02` is 2; `x2.5`, `x2k`, `x2e1`, `x3abc` are `Unknown parameter` with the caret under the characters after the digits; `x{1+1}` and `X 2` are `Unknown parameter`. `R` and `L` reject `xN`. [`devices/cap_parallel_xn`] |
| Section-sign names (`R§LOAD`, `X§U1`) | The vector names drop the prefix: `I(LOAD)`, `Ix(u1:p)`, `I(u1:u2:RI)`; a plain `X3` stays `Ix(x3:p)`. [`output/section_sign_names`, `output/section_sign_refs`] |
| Which subcircuit pins get `Ix` | By default the pins of top-level instances that carry current; pins that only feed E/G/S controlling inputs or B expressions get none. [`output/pin_currents_control_only`] |
| `.save Ix(...)` | The pattern matches **instance** names, wildcards not crossing `:`. `Ix(*)`, `Ix(u*)`, `Ix(U?)`, `Ix(u1)` keep `u1`'s pins; `Ix(u1:*)`, `Ix(*:*)`, `Ix(u1:u?)` keep the pins of the nested `u1:u2` (`Ix(u1:u2:p)`, never written by default) and not `u1`'s own; `Ix(u1:p)`, `Ix(u1:u2:p)`, `Ix(*:p)` save nothing. `I(u1:*:*)` gives `I(u1:u2:RI)`. [`output/save_pin_currents`, `output/save_pin_currents_nested`] |
| `L:flux` vectors | Written in `.op`, `.dc`, `.tran` raws (and in the `.op.raw` of an `.ac`), not in the `.ac` raw. With `.save`, `L1:flux` comes with a saved `I(L1)`. [`output/flux_by_analysis`] |
| Pin-name aliases (`;§pnba IN+)OUT`) | 4th column of the `Variables:` list: `Ix(u1:p)` … `Ix(u1:in+)`; `.meas` accepts both names. [`output/pin_aliases`] |
| `.meas` on a vector that isn't saved | `Voltage not found.` / `Current not found.` with a caret under the vector, printed after `Files loaded:`; every measurement of the run is suppressed (empty `.db`); the `.raw` is still written. |
| `.tf` vector types | `transfer_function` is `transfer`, `<src>#input_impedance` and `output_impedance_at_v(o)` / `V2#Output_impedance` are `impedance`. The output current must be a voltage source's: `.tf I(Ro) V1` gives `.TF output instance "Ro" must be a voltage source.` and an empty Transfer Function raw. `.tf` prints the OP line (`Direct Newton iteration succeeded…`). [`output/tf_types`] |
| One model name, two types (`.model DX D`, `.model DX NPN`) | Both are kept; the instance letter picks the type (`D1 … DX` is the diode, `Q1 … DX` the NPN). [`devices/model_name_two_types`] |
| Unicode `≠ ≥ ≤` after a number | They end the number: `V=2≠3` is 1, `(3≥2)+(1≤0)*10` is 1. `exp(240)` = 9.51465968657605e100, `log(-1)` = -8.74900289913205e99, `ln(0)` = -231.124863945902. [`behavioral/unicode_ops_exp_limit`] |
| `.meas` precision | Without `numdgt>6` the measurements see the single-precision stored data (the axis stays double): `FIND V(a)` of 1/3 prints 0.333333343267. [`meas/single_precision`] |
| `.meas` on a stepped `.op` | Measured on the stepped "Operating Point" plot: the first `.step` (sorted ascending) is the axis, one result row per outer step. `FIND V(a)` without `AT` reports the first point with `at <axis value>`. [`meas/stepped_op_plot`] |
| Axis vector types | `.dc temp` axis `temperature`; `.dc I1` axis `current` (a V source: `voltage`); a stepped `.op` axis is `param`, `temperature`, or for `.step V1 …` / `.step I1 …` `voltage` / `current` (`.step param v1` stays `param`). [`analysis/dc_temp_diode`, `magnetics/adv_chan_dc`, `step/source_value`] |
| Pins wired only to a URC (`U`) line | No `Ix` vector (pins to `T` or `O` lines do get one). [`subckt/adv_lines_sub`] |
| Level-6 MOSFETs in `.ac` | Their terminal currents are not in the `.ac` raw (no small-signal model); they are in its `.op.raw`. [`mos/charge_ac`] |
| Trivial OP with A-devices | With every source zero, a circuit with an A-device still reports `Direct Newton iteration succeeded in finding operating point.`, never `found by inspection`. [`sim/adevice_no_inspection`] |
| A triggered `SINE` before it fires | Doesn't limit the time step: the grid is the untriggered circuit's until the trigger fires; afterwards the SINE step limit runs in the source's local time. [`timestep/trigger_sine_hint`] |
| `Trigger=` on a current source | Not accepted: `Unknown parameter` under `Trigger=… tripdv=…` (to the end of the line). |

Observed LTspice anomaly, not reproduced: with a descending range as the innermost `.step` and another `.step` outside it (`.step param r 3 1 -1` + `.step param q list 1 2`, `.op`), the stepped OP plot's axis is sorted (1, 2, 3) but the data stay in the written order (the row labelled r=1 holds the r=3 solution), and `.meas` follows the rows. Alone (no outer step), or with `list` values, the data are sorted with the axis. turbo-spice keeps axis and data together.
## How often the log prints ".OP point found by inspection." (flow workstream, REVIEW-1 P2)

Answered from the existing oracle logs (`conformance/golden/**/*.log` and `conformance/circuits/questions/*.log`, LTspice 26.1.1); no new run was needed. REVIEW-1 asked for the line once per step. The oracle says otherwise.

| Analysis | Lines per step | Evidence |
|---|---|---|
| `.tran`, `.ac`, `.noise`, `.op` (unstepped) | 2 | 70 `.tran`, 22 `.ac`, 10 `.noise` and 3 `.op` logs all print it twice |
| the same, stepped | 2 per step | `meas/stepped` (3 steps → 6 lines), `step/param_list` (4 → 8), `analysis/four_stepped` (2 → 4) |
| `.dc` (stepped or not) | 1 in total | `meas/dc`, `step/oct_dc` (4 steps → 1 line) |

`meas/stepped.log` lays it out as `.step r=1000`, the solver header, two inspection lines, a blank line, `.step r=2000`, two inspection lines, and so on. turbo-spice's log already matches this layout, so it stays as it is. Its `Start Time:` is now local time, as in LTspice; it was UTC before.

## IGBT (`NIGBT`/`PIGBT`, models.md §7.2)

Oracle runs (devices workstream, 2026-10-07). Base circuit: `Z1 c g 0 MI`, `V1 c 0`, `V2 g 0`, `.model MI NIGBT(...)`, `.dc V1 0 25 0.01 V2 list ...`, `.options numdgt=16 plotwinsize=0`, with the variations listed. The internal MOS drain voltage was recovered from `Id(m1:Z1)` (LTspice writes the sub-device currents `I(cdg:Z1)`, `Id/Ig/Is(m1:Z1)`) by inverting the triode law. The model is the published Hefner model (Hefner & Diebolt, IEEE TPEL 9(5) 1994, as reproduced in the MathWorks "SPICE NIGBT" reference).

| Question | Answer |
|---|---|
| Channel law | `KF*KP'*(Vgst*Vds - KF*Vds^2/2)` below `Vds = Vgst/KF`, `KP'*Vgst^2/2` above, `KP' = KP/(1+Theta*Vgst)`, plus `gmin*Vds`. Saturation current at Vge = 10, 15, 20 V: 4.8256, 16.714, 34.056 A (defaults). `KF=0.7` (`dc_params`) confirms the KF placement. |
| `subthres` | `Vgst` is replaced by `subthres*ln(1+exp(Vgst/subthres))`: at `Vge = Vt` the channel current is 3.650e-5 A (default 0.02) and 9.116e-4 A (`subthres=0.1`); `subthres=0` gives a hard cut-off. |
| Constants | `eps_si = 1.05e-12 F/cm`, `Vbi = 0.6 V` in `Wbcj = sqrt(2 eps (Vbc+Vbi)/(q NB))` (the fitted built-in voltage is 0.5999-0.6007 over Vbc = 0..14 V); `ni = 1.45e10 cm^-3`. |
| Bipolar part | Hefner's `Ibss = Q/Tau + (Q/QB)^2 4NB^2/ni^2 Isne`, `Icss = IT/(1+b) + b/(1+b) 4Dp Q/W^2` (`Jsne=0` and `Tau=1` runs isolate each term; the ratio `It/Imos - 1` is linear in `1/W^2` with slope `4 Dp Tau` and intercept `1/b` to 2e-5). |
| Emitter-base law | `Veb = vt ln((P0/ni^2 + 1/NB)(NB+P0)) - (Dc/MUN) ln((P0+NB)/NB)` with `P0 = Q/(q A L tanh(W/2L))`, and `Vae = Veb + IT*Rb`, `Rb = W/(q mueff A neff)`, `mueff = MUN + MUP Q/(Q+QB)`, `neff = (W/2L) s / atanh(s tanh(W/2L)/(NB + a tanh(W/2L)))`, `s = sqrt(NB^2+a^2)`, `a = P0 csch(W/L)`. Residual 5e-6 V (`Tau=1`) to 2e-4 V. The low-charge depletion law (`Veb = min(Vebj, Vebd)` for `0 <= Q < Qbi`) is not used in DC: with it the current at `Vce = 0.1 V, Vge = 5 V` would be 4.3e-5 A instead of the observed 2.588e-9 A. |
| Avalanche and generation | `M = 1/(1-(Vbc/BVcb)^BVN)`, `BVcb = BVF*5.34e13*NB^-0.75`, `Imult = (M-1)(Imos+Icss) + M*Igen`, `Igen = q ni A sqrt(2 eps Vbc/(q NB))/Tau` (`BVF=0.06`: matches to 2e-5 up to 50 V with the gate on). With the gate off, LTspice's leakage near open-base breakdown (`BVF=0.06`, 30 V) is 13% below this law and turns negative past the breakdown (38 V); not reproduced. |
| Temperature | Only the thermal voltage, `KP*(300.15/T)^1.5` and `Vt(T) = Vt - 1.2076e-4 (T-300.15) - 1.5 (k/q)(T ln T - 300.15 ln 300.15)` change (fitted at -50..200 degC to 1e-6 V; independent of `Vt` and `NB`). Mobilities, `Tau` and `ni` are constant (the `Jsne=0` regression at 127 degC gives the same `b` and `Dp Tau/vt`; DC currents at 127 degC match to 1e-4 with ni = 1.45e10). `tnom=50` changes nothing. |
| Instance parameters | `m=2` doubles every current. Instance `area` replaces the model's area, in m^2 (`Z1 c g 0 MI 2` behaves like `area=2`, not 2e-5); the channel does not scale with area. `PIGBT` is the polarity mirror (agrees to 1e-6). |
| Capacitances | Small-signal (`.ac` at 1 MHz, Vge = 0): Ciss 6.82e-10 F at Vce = 10 V, which is `Cgs*(area-Agd)` plus the Hefner gate-drain capacitance (so `Cgs` multiplies `area-Agd`, not `area`). Coss 1.23e-10 F and Crss 5.6e-11 F at 10 V need a large emitter-base capacitance: the depletion charge `Qbi - sqrt(2 q NB eps A^2 (Vbi - Veb))` added to the diffusion charge reproduces them within 10-20% (0.01-100 V); the remaining difference is open. With reverse collector voltage LTspice's Coss is a constant 2.35e-10 F (-0.1..-30 V); not reproduced. On-state AC (gate and collector drive) and resistive/inductive switching match (conformance `igbt/`). |

## BSIM1 and BSIM2 MOSFETs (levels 4 and 5, models.md level table)

Oracle runs (eng-models workstream, 2026-10-08), conformance `bsim1/` and `bsim2/` (`dc_iv`, `ac_caps`, `tran`). Our own model cards; the equations are the Berkeley SPICE3 `b1eval.c`/`b2eval.c` ones (BSD).

| Question | Answer |
|---|---|
| Equations | LTspice's levels 4 and 5 are SPICE3's BSIM1 and BSIM2, including the shell (Meyer-free charge model, `B1mosCap` overlaps with drawn width in the load and effective width in `.ac`, `max(js*AD, 1e-15)` junction currents, the SPICE3 limiting). DC currents and `.ac` currents agree to 1e-9. |
| Thermal voltage | `Vt` at 27 degC from the CODATA constants (k/q * 300.15 K), not SPICE3's 1.3806226e-23/1.6021918e-19: BSIM1's subthreshold limit current `4.5 Vt^2 beta0` is 2.9e-5 relatively higher, which `dc_iv` resolves. BSIM2 keeps its own `Vtm = 8.625e-5 (Temp + 273)` (model `temp`). |
| BSIM2 defaults | SPICE3's: `Vbb = 5` clamps `Vbs >= 2*Vbb = 10` with the default card, so a card without `vbb` behaves like a forward-biased body (`N2D` in `bsim2/dc_iv`). |
| Reported currents | `Id = type*(cd - cbd)` where `cd` already holds `-cbd` (the drain junction current is subtracted twice) and without the drain charge current; `Is` closes the sum, so it carries the drain charge current. BSIM1: `Ig`, `Ib` are the gate and bulk charge currents in the n-type frame (not sign-flipped for PMOS); `Ib` has no junction current, so it is 0 in DC. BSIM2: `Ig`, `Ib` are physical (`Ib` includes the junctions). |
| `.ac` raw | No BSIM1 terminal currents at all; BSIM2 writes only `Id` and `Is`. |
| Transient | BSIM1's charge model is discontinuous: an inverter with a capacitive load stops with "Time step too small" in LTspice (and in turbo-spice at the same time, 6.66 ns in our test circuit); resistor-loaded stages run. |
| Noise | Levels 4 and 5 are noiseless: the `.noise` raw has no vectors for them, not even for the RSH*NRD/NRS series resistances, with KF/AF given (`bsim1/noise`, `bsim2/noise`: `onoise` equals the load resistor's noise). |

## BSIMSOI (level 9, models.md level table)

Oracle runs (eng-models workstream, 2026-10-08), conformance `bsimsoi/` (`dc_iv`, `dc_float`, `dc_modes`, `op_selfheat`, `ac_caps`, `ac_capmod3`, `tran`). Our own model cards; the equations are the Berkeley BSIMSOI 3.2 release (02/24/04, `bsimsoi3p2.zip`), translated.

| Question | Answer |
|---|---|
| Version | BSIMSOI 3.2 as released (including its bug-fix list), with the reference's NEWCONV convergence (only limiting marks an iteration unconverged). DC currents of body-tied devices agree to 1e-9; the parameter-check warnings (`Pd = 0 is less than W.`) are b3soicheck.c's. |
| Terminals | `M d g s e` is a floating-body device (`e` is the substrate under the buried oxide); `M d g s e p` ties the body to `p` (ideal tie when `rbody = rbsh = 0`); `M d g s e p b` puts the external body node `b` behind the body resistance. A node reached only through `p`/`b` gets no gfloat. |
| Reported currents | `Id = type*(±cd + cqd)` with `cd` the drain current *including* the drain charge current (b3soild.c line860) and `±` the sign of the mode, so the drain charge current is counted twice in forward mode and cancels in reverse mode; `Ig` is the gate charge current only (the DC gate tunneling current is not in it); `Ib` is the charge current of the substrate node `e`; `Is = -(Id + Ig + Ib - type*cqb)` (body charge current, no DC body current). The `.ac` raw has no level-9 terminal currents. |
| Gate–substrate overlap in forward mode | With Vds >= 0 the Cgeo charge `qge` returns through the source instead of `e` (no `e` current from Cgeo; the reference puts it on `e` in both modes). Reverse mode follows the reference. |
| capMod=3 | The gate capacitance leaves out the `QovCox*dCoxeff/dVg` term (Cgg and Cdg higher by exactly that term otherwise; all biases, partitions and `dtoxcv` values tested). With other level-9 instances of the same L/W (or other instances in accumulation) in the circuit, a capMod=3 instance's small-signal Cgg/Cdg also grows by an amount that depends on those instances' bias and accumulates over the instances evaluated before it (three identical devices: +0, +3.94e-10, +7.88e-10 S at 1 MHz); not reproduced, the tests keep capMod=3 devices alone. capMod=2 has no such effect. |
| Floating body at default tolerances | LTspice stops the Newton iteration earlier: the drain current of a floating-body device differs by up to 1e-4 relatively at reltol=1e-3; with reltol=1e-7 both agree to 1e-8 (`dc_float`). |
| Self-heating | Rth = Rth0*nseg/(Weff+Wth0), Cth = Cth0*(Weff+Wth0)/nseg. Operating points agree to 1e-10 (`op_selfheat`); in a `.dc` sweep LTspice's temperature node falls short of its converged value from the second point on (Id 3e-4 relatively high; the same sweep point evaluated twice gives two values), so the test uses separate operating points. With an unrealistically large Rth (rth0=2e4 at W=2u) LTspice's transient fails ("Time step too small"). |
| Noise | b3soinoi.c's sources in its order and names (`rd`, `rs`, `rg`, `id`, `1overf`, `fb`, `igs`, `igd`, `igb`), TNOIMOD 0/1, FNOIMOD 0/1, NOIF and gate tunneling shot noise; agree to 1e-5 (`bsimsoi/noise`). |

## EKV 2.6 (levels 12, 44, 55, models.md level table)

Oracle runs (eng-models workstream, 2026-10-08), conformance `ekv/` (`dc_iv`, `dc_misc`, `tran`, `ac_gate`, `ac_drain`, `ac_bulk`, `ac_clm`). Our own model cards. The equations are the EPFL report "The EPFL-EKV MOSFET Model Equations for Simulation" (v2.6, revisions I and II) with the revision III formulation of the FOSS EKV2.6 Verilog-A (github.com/ekv26/model, ECL-2.0): smooth VG' (sqrt(VG*^2 + 32 Vt^2)), symmetric charge-sharing substrate factor, Phi limited above 0.2 V, the non-iterative F(v) inversion.

| Question | Answer |
|---|---|
| Levels | 12, 44 and 55 give identical results. |
| Drain current | DC currents agree to 1e-4 in strong inversion and ~2e-3 deep in weak inversion with Vt = kT/q (CODATA). Differences from the published equations: the reverse saturation voltage uses `Vt*(ln(Vc/2Vt) - 1.0)` instead of `- 0.6` (fitted: the argument of the reverse normalized current in saturation is 0.8 higher than with -0.6, at every bias and Ucrit); `UCRIT` defaults to 1e8; `THETA` is not used while `E0` has its (non-zero) default. |
| `EKVINT` | Non-zero selects the simple interpolation function i = ln^2(1 + e^(v/2)) for the forward and reverse normalized currents (coverage `ekv_dcauto1`, `Mekvint1`/`Mekvint2` with ekvint=1e-9 and 1e-7: drain currents agree to 1e-6); 0 (default) is the inverted F(v). |
| `I(Vd)` vs `Id(M)` | In a `.dc` sweep of 121 level-12 devices on one drain source, LTspice's I(Vd) at Vd = 3 V is -1.1e-10 A while its Id(M) sum to 5.9e-10 A (each about 4.9e-12 A, agreeing with turbo-spice to 1e-5); at Vd = 0 the two agree. Not reproduced (`ekv_dcauto1` known-diff). |
| Ignored parameters | `RS`, `RD`, `RSH` (with NRD/NRS), `RSC`, `RDC` and `N` leave the currents unchanged. |
| Junctions | SPICE level 1: saturation current `JS*AD`/`JS*AS` when JS and both areas are given, else `IS`; linear below zero bias (`IS*V/Vt`) plus Gmin; at the external drain/source. Temperature: `IS*(T/Tnom)^XTI*exp(Eg(Tnom)/Vt(Tnom) - Eg(T)/Vt(T))` (XTI = 3); the sidewall capacitance uses PB, not PBSW. |
| Intrinsic capacitances | Only the gate row of the charge model is used: three capacitors g-d, g-s, g-b equal to twice -dQG/dVx (the `.ac` capacitance matrix is symmetric with zero d-s, d-b, s-b entries), integrated Meyer-style in a transient (the average of the present and previous capacitance times the voltage step). The gate current of a ramped gate agrees to 1e-4. |
| Small signal with CLM | With `LAMBDA > 0` and velocity saturation LTspice's gm and gmb are not the derivatives of its DC current (gds is): at Vds = 50 mV gm has the opposite sign (-4.47e-5 vs 4.54e-5 S), in saturation it is 2 % higher. Explained (options workstream): the difference is always proportional to the d(Id)/d(if) vector, and a fit over the freezable intermediate quantities gives exactly the dV^2 = 16 Vt^2 (LAMBDA (sqrt(if) - Vdss/Vt) + 1/64) path scaled by 38.66 = 1/Vt: LTspice's derivative of dV^2 is the true one divided by Vt. With that, `ac_clm` and a second probe (levels 12/44/55, LAMBDA 0.4-1.2, E0=0 with THETA, EKVINT, reverse mode, PMOS) agree to 2e-4. |
| Raw files | The `.ac` raw has no EKV terminal currents. |
| Noise | Not the EKV 2.6 report's noise model but SPICE level-1-style sources, named `rd`, `rs` (always 0: RD/RS have no effect), `sid` and `fid`. Probe: an NMOS with its drain behind a 1 ohm load, so `gain` is gm and the noise is the drain current noise; Vg 0.4/0.8/1.5/1.6 V, Vd 0.05/0.1/2 V, with and without body bias. `sid^2 = 4kT * 2/3 * gm` in weak, strong, linear and saturation (gmb and gds don't count). `fid^2 = KF * |Id|^AF / (COX * Leff^2 * f)`: AF is the current exponent (checked with AF = 1.3), the frequency exponent is 1 (EF = 1.2 is ignored), Leff = L + DL, no width dependence. `ekv/noise` agrees to 2e-3 (the gain, from the LAMBDA > 0 gm difference below). |

## HiSIM_HV (level 73, models.md level table)

Oracle runs (eng-models workstream, 2026-10-08), conformance `hisimhv/` (`dc_iv`, `dc_temp`, `ac`, `ac_drain`, `tran`). Our own model cards. The equations are HiSIM_HV 1.2.1 (Hiroshima University & STARC, as distributed in ngspice under its HiSIM_HV distribution statement), translated with the scripts in `crates/tspice-sim/tools/hisimhv_gen/`.

| Question | Answer |
|---|---|
| Version | HiSIM_HV 1.2.1: DC currents of the default card, of cards with drift resistance (CORSRD=1 and 2), overlap/LDD and substrate-current parameters, of a PMOS, at several temperatures and with self-heating (COSELFHEAT=1) agree to 1e-7 or better. |
| Default card | `.model M NMOS level=73` with L=1u stops with "HiSIM_HV: MOSFET(m) MODEL(M1): effective channel length is negative or 0"; L=3u runs. |
| Raw files | No level-73 terminal currents in the `.op`, `.dc`, `.ac` or `.tran` raw files. |
| Small signal | Gate- and drain-driven `.ac` currents agree to 1e-5 in linear and saturation. Exception: with Vds = 8 V (saturation, drift resistance, body tied to a source) the imaginary part of the bulk current is 0.46 times HiSIM_HV 1.2.1's (C_b ~ 1.2 fF vs 2.6 fF; drain and gate currents agree). Not reproduced; `ac_drain` does not compare I(Vb). |
| Transient | With the default trapezoidal integration LTspice's gate current rings after each gate edge (alternating sign from step to step); with `method=gear` the waveforms agree, except the gate-current spikes at the edges, which depend on the time grid (max error 0.18 of the signal range). |
| NQS | `CONQS=1` is HiSIM_HV 1.2.1's NQS model (the carrier charges `qi_nqs`, `qb_nqs` as two extra unknowns per device). DC is unchanged (`coverage/models/hisimhv/hisimhv_dcauto1`); the transient (`hisimhv/tran_nqs`, gate pulse into a 10u/10u device, Gear) and `.ac` up to 100 GHz (`hisimhv/ac_nqs`, within 0.35%) agree with LTspice. |
| Noise | hsmhvnoi.c's sources (`rd`, `rs`, `id`, `1ovf`, `ign`; drift-resistance noise only with CORSRD=1 or 3). In the `.noise` raw the level-73 vectors come after the resistors (other MOSFETs come before them) (`hisimhv/noise`, agrees to 4e-4). |

## Mextram (BJT level 504 and level 2, models.md level table)

Oracle runs (eng-models workstream, 2026-10-08), conformance `mextram/` (`dc_gummel`, `dc_output`, `dc_reverse`, `dc_temp`, `dc_pnp`, `ac`, `tran`, `noise`, `noise_avl`). Our own model cards. The equations are the Mextram Verilog-A reference code (504.12.1, NXP / Delft University of Technology / Auburn University) taken back to 504.8 with the change notes in that code and the history of the 504.11 definition document.

| Question | Answer |
|---|---|
| Version | Mextram 504.8: LTspice's parameter set has the Zener tunneling (IZEB, NZEB, VGZEB, AVGEB, TVGEB, 504.8) and the buried-layer resistances (RCBLX, RCBLI, ACBL, 504.7) but not ICSS/ASUB (504.9), EXSUB (504.10), XQB/KE/KC (504.12). The pre-504.10 extrinsic currents (`Iex = (0.5 IK nBex - IS)/BRI` with `nBex = g1/(1+sqrt(1+g1))`) match; DC currents agree to 1e-8 with reltol=1e-7 (at the default reltol LTspice stops Newton earlier: up to 1e-3 in V(b) in quasi-saturation). |
| Levels and terminals | `level=2` is the same model as `level=504`; `level=505` is rejected ("Undefined model"). Four terminals (substrate optional); no self-heating: RTH/CTH/ATH are accepted and change nothing, and a fifth node is read as the model name. TNOM replaces TREF (default: the `.options tnom`, 27). |
| Substrate defaults | ISS=0, IKS=1e-12, CJS=0, VDS=0.05, PS=0.01, VGS=0.1, AS=0 (the reference code's lower bounds, not its defaults 48a, 250u, 315f, 0.62, 0.34, 1.20, 1.58). The other defaults are the reference code's. |
| Gmin | gmin in parallel with every nonlinear current branch: B2-E1 (Ib2), B1-E1, C2-E1, B2-C2, B1-C4 (Ib3), B-C3, B1-S, B-S and S-C1 (`.op` with all saturation currents ~0: Ic = 10 gmin, Ib = -6 gmin, Ie = Is = -2 gmin at Vc=2, Vb=Vs=0). |
| Instance parameters | AREA and M both multiply as MULT. The instance TEMP is ignored (`temp=60` gives the 27 °C result); DTA works. |
| Small signal | With EXPHI=1 the capacitance matrix leaves out the derivative of the partitioned charge (1/3 QBE added to QBC) with respect to Vb2e1: base-driven `.ac` currents agree to 1e-4 only that way (collector drive is unaffected; EXPHI=0 agrees to 1e-5). The overlap capacitances CBEO/CBCO are in the `.ac` matrix. |
| Raw files | `Ic`, `Ib`, `Ie`, `Is` per device in `.op`, `.dc`, `.tran` and `.ac`. |
| Noise | Parts `Rcc`, `Rcblx`, `Rcbli`, `Rbc`, `Rbv`, `Re`, `Ic`, `IavlCC`, `IavlBB`, `IavlBC`, `Ib`, `Ibfl`, `Ib3`, `Ib3fl`, `SIb1`, `SIb1fl`, `Iex`, `Iexfl`, `XIex`, `XIexfl`, `Isub`, `XIsub` (definition document §4.13). The Ib2 and Ib3 shot noise leaves out their gmin terms. With KAVL>0, `IavlCC` = 2qIavl(3+2Gem) and `IavlBB` = 2qIavl(1+2Gem), and `IavlBC` is an uncorrelated generator of 2qIavl(2+2Gem) across C2-E1 (its output equals that density through the collector transfer function at every frequency), not the documented B-C correlation. |
## `.subckt` without pins (KiCad hand-off, 2026-10-08)

Oracle runs (LTspice 26.1.1). A self-contained KiCad design imported with `scope: "design"` has no ports, and the importer used to write a pin-less `.subckt DUT`.

| Circuit | Result |
|---|---|
| `.subckt DUT` / `V1 in 0 DC 1` / `R1 in 0 1k` / `.ends DUT` / `Xdut DUT` / `.op` | Rejected: `b.cir(2): Expected device instantiation or directive here.` under `.subckt DUT`, and the same under `.ends DUT`; no simulation. The same with `params: R2=1k` on the header. |
| `.subckt DUT tspice_tie params: R2=1k` with a body that never uses `tspice_tie`, instantiated as `Xdut 0 DUT R2=1k` | Runs; no floating-node warning (the pin is node 0 outside). |

turbo-spice accepts a pin-less `.subckt` but now warns that LTspice rejects it. `tspice kicad import` gives a port-less DUT the placeholder pin `tspice_tie`, tied to node 0 in the testbench.
## Oracle convergence limits seen while making the discrete-library goldens

Oracle runs (library workstream, 2026-10-08, LTspice 26.1.1, `.tran` with `.options numdgt=16 plotwinsize=0`). These are LTspice failures, not behaviour to copy; the datasheet test circuits under `conformance/circuits/library/` avoid them.

| Circuit | Observed |
|---|---|
| p-channel `VDMOS` (`pchan`, `BV=55 Rb=1.6 Is=1.6e-10 N=1.2`) held in body-diode breakdown: `Ibv 0 bv -250u`, `Mbv bv 0 0 M` | No operating point (Gmin, source stepping and pseudo-transient all fail). Feeding it from -80 V through 100 kOhm also fails; ramping the current from 0 in 0.2 us gets past the OP but stops with "Time step too small ... trouble with instance Mbv" at 3.1 us. The n-channel mirror (same model without `pchan`, +250 uA) converges directly. turbo-spice converges in all three. |
| Ideal voltage source straight on a power `VDMOS` drain with the gate tied to the source (`Vda da 0 24`, `Vca g 0 0`, `M da g 0 IRF3205-like`) | "Simulation tolerance relaxed" warnings from t = 2.4 ps on, then no progress until the 300 s run timeout. `Rser=1m` on the source fixes it. |
| Ideal source reverse-biasing a 27 V zener at 18.9 V (`Vlk lk 0 18.9`, `D 0 lk BV=27 IBV=5m NBV=6.9 Cjo=100p`) | The OP converges, then the transient makes no progress until the run timeout. `Rser=1m` fixes it. Other zeners of the same family (other `BV`, `NBV`) run normally. |
## Schematic netlisting of A-device symbols: unconnected and absent pins (library workstream, 2026-10-08)

Oracle: LTspice 26.1.1 `-netlist` on two schematics. (1) `Digital\and` with only pins a, Q and com labelled (`a0`, `q0`, `c0`), and `Digital\buf` with in and Q labelled and com left open. (2) Every Digital and SpecialFunctions A-device symbol with a label on every pin it has.

| Case | LTspice output |
|---|---|
| AND, pins b..e and _Q unconnected, com on `c0` | `A§U0 a0 c0 c0 c0 c0 c0 q0 c0 AND` |
| BUF, com unconnected | `A§U1 a1 0 0 0 0 0 q1 0 BUF` |
| BUF (pins 1, 6, 7, 8 only), all labelled | `A§U1 n_in n_com n_com n_com n_com n_Qb n_Q n_com BUF`: absent SpiceOrder slots 2..5 take the com net |
| diffschmtinv (no Q pin 7) | pin 7 gets the com net |

So every A-device node slot without a connected pin, whether the pin is unconnected or the symbol has no pin with that SpiceOrder, is written as the net of pin 8 (com). When com itself is unconnected, they are written as `0`. turbo-spice's netlister writes `0` for these in all cases (crates/tspice-schematic/src/netlist.rs). This doesn't matter when com is grounded, which is the usual case, but it changes the circuit when com is a separate net.
## `.meas ... AT=tstop` and raw header lines from `.options` (merge of the coverage sweeps, 2026-10-08)

From the LTspice 26.1.1 goldens added by the coverage sweeps (`conformance/golden/coverage/`).

| Circuit | Observed |
|---|---|
| `coverage/elements/b_ic_tran`: `.tran 0 10u 0 10n`, `.meas TRAN c_end FIND V(c) AT 10u` | The last time point in the `.raw` is 9.999999999999999e-6, one ulp short of 10u, and LTspice still reports `c_end: V(c)=3.999999974 at 1e-05`. turbo-spice now accepts an AT within 1e-12 of the sweep span past either end (`crates/tspice-wave/src/meas/mod.rs`). `coverage/elements/l_ic_rser` (`AT 200u` with `.tran 0 200u`) is the same case. |
| `coverage/directives/opt_misc_accepted`: `.options baudrate=1meg delay=0 ...` | The `.raw` header has `Baudrate: 1e+06` and `Eye Diagram delay: 0` right after `Command:`. The raw writer now writes both when the dataset carries them. |
| `coverage/directives/ac_list`: `.ac list 1k 10 2.5kHz 100` | `Flags: complex double forward linear`: a list sweep is "forward" even when its frequencies go down. |
| `coverage/directives/dc_dec`, `dc_oct`: `.dc dec`/`.dc oct` | `Flags: real double forward log`. |

## `gfarad`, `gfloat` and floating nodes (options workstream, 2026-10-08)

Oracle: LTspice 26.1.1, `.op` with `.options numdgt=16`. Circuits are the `coverage/directives/opt_gfarad*`, `opt_gfloat_*` and `coverage/elements/c_floating_isrc` cases plus the probes below.

| Circuit | Observed | Rule |
|---|---|---|
| `I1 0 a 1u; C1 a 0 1k; R1 a 0 1G; I2 0 b 1u; C2 b 0 1m; R2 b 0 1G; .options gfarad=1e-3` | V(a)=500, V(b)=999.999 | The capacitor leakage is `min(gfarad, gmin)*C`: gfarad itself is limited to gmin, not the product (1 kF leaks 1e-9 S) |
| `opt_gfarad_gmin`: gfarad=1e-3, gmin=1e-9, C=1 | V(a)=500 | same rule, leakage 1e-9 S |
| `I1 0 a 1u; C1 a 0 1p; .options gfloat=1e-9 gmin=1e-10` | V(a)=1e4, I(C1)=1e-20 | gfloat is limited to gmin; it is a separate conductance to ground, not part of I(C1) |
| `V1 a 0 1; R1 a b 1k; C1 b c 1n` (c dangling) | V(c)=1, no warning | a group reached only through a capacitor between non-ground nodes gets no gfloat |
| `... C1 b c 1n; R2 c d 1k; C2 d 0 1n` (`opt_gfloat_default`) | `WARNING: Node d is floating.`, V(c)=V(d)=1e-9 | a group with a capacitor straight to ground gets gfloat (1e-12) at one node |
| `... C1 b c 1n; R2 c d 1k; I1 b d 1n` | `ERROR: Node d is floating and connected to current source I1`, V(d)=1000 | a group touching a current source gets gfloat; LTspice still solves |
| `R6 g h 1k; I1 0 g 1n` and `V1 a b 1; R1 a b 1k` (no ground) | gfloat at g (V=1000, not 500) and at b | one gfloat per group, never one per node |
| node named in the warning, from `C1 x 0; R2 x y; C2 y 0` (y), `C1 b z; R2 z y; R3 y x; C2 x 0` (x), `V1 b a 1; R1 b a; R2 a z` (a) | | the last node in the group of the last element touching it, taking capacitors first, then the other elements, then current sources, then voltage sources |

`topologycheck=0` (`opt_topologycheck0`: `C1 b c 1n; R2 c d 1k; C2 d 0 1n`): no gfloat, LTspice solves V(c)=V(d)=0.5 from the 1e-21 S leakages alone.

## `t_abs` and `t_rel_gobal` (options workstream, 2026-10-08)

Oracle: the coverage goldens `bjt_temp5`, `diode_temp3`, `jfet_temp1`, `mos1_temp1`, `mos3_temp1`, `mos6_temp1` (`.step temp list -40 27 125`, one model card per value).

| Parameter | Observed |
|---|---|
| `t_abs` (model) | The device runs at this temperature (degC) whatever `.temp` is; an instance `temp=` wins over it. |
| `t_rel_gobal` (model, LTspice's spelling) | Not a plain offset: the device runs at temp + t_rel_gobal + 273.15 degC. A diode with t_rel_gobal=-10 at temp=-40 has a reverse current of 1.05e-6 A at -10 V (Is=1e-14), which is Is at 496 K; every device and every step agrees with this to 1e-6. |
| `t_rel_local` | No effect at the top level. |
| MOS levels 1/3/6 above ~280 degC | The temperature-scaled surface potential (SPICE `fact2*phio + pbfact`) goes negative; with GAMMA=0 Vto is just Vbi and LTspice's currents are reproduced to 1e-6 (no clamping of phi). |

## BJT `BVcbo` avalanche multiplication above breakdown (options workstream, 2026-10-08)

Oracle: `Q c b 0` with Vb = 0.6 V fixed, Vc swept 0..8 V, models `NPN`, `NPN(bvcbo=5)`, `NPN(bvcbo=5 nbvcbo=1)` (no series resistances). The extra collector current is Ic0*(M-1) with M-1 = r/(1-r), r = (Vcb/BVcbo)^nBVcbo, below BVcbo to 1e-6. At and above BVcbo M-1 is constant: 2.0e6 with nBVcbo=5 and 1.0e7 with nBVcbo=1, i.e. LTspice limits Vcb/BVcbo to 1-1e-7 before raising it to nBVcbo. The extra current leaves through the base.

With Rb=100, Rc=5, Re=1 and Vc=5 V, bvcbo=5 latches (the avalanche current raises the internal base through Rb); in the nested sweep `.dc Vb 0.3 1.3 0.1 Vc -1 5 3` LTspice finds the low branch at Vb=0.3 V and the latched one from 0.4 V, turbo-spice the other way round (`coverage/models/bjt/bjt_dc7`, known-diff).

## `P` element: KSPICE coupled lossy lines (options workstream, 2026-10-08)

Oracle: `P1 in1 in2 0 out1 out2 0 pmod` with `.model pmod CPL R=.. L=.. G=.. C=.. length=..`, 50 ohm terminations, compared with LTspice 26.1.1 and with ngspice 45 (`ngspice -b`), which carries the same KSPICE code (coverage `elements/p_cpl`, `models/cpl/cpl_tran_length`, `cpl_tran_dimension`, and DC probes with R=1 2 3, R=1 0 3, R=4, length=1).

| Question | Answer |
|---|---|
| Syntax | N input nodes, the input reference, N output nodes, the output reference, the model. `R`, `L`, `G`, `C` list the upper triangle of the symmetric N x N matrices (`R=1 0 3` is R11=1, R12=0, R22=3); a matrix with too few values reads the missing ones as 0. `dimension=` on the model card is "Ignoring unknown model parameter". |
| Operating point | Each conductor is its own resistance R_ii*length between input and output, without coupling (R=1 2 3 and R=1 0 3 both give 1 ohm on conductor 1 and no current in conductor 2). |
| Transient | The KSPICE modal Pade algorithm, including its DC offsets: with R=1 2 3, length=1 the settled transient has 0.1193 V across conductor 1 (13.5 ohm) and +-11 mV on conductor 2, not the OP values; ngspice gives 0.1188 V and +-10 mV. turbo-spice ports ngspice's cplsetup.c/cplload.c (`crates/tspice-sim/src/devices/cpl.rs`). |
| Time step | `Reducing max time step to 1.7e-11 for the CPL line(s).`: the maximum step is the shortest modal delay. |
| Raw files | No device currents. |
| Accuracy | `cpl_tran_length` and `cpl_tran_dimension` agree to 2e-3 of the signal; in `p_cpl` the 0.76 mV far-end crosstalk differs by up to 36% of its range at the delay edge (the time grids differ) and the 40 uV residual after the pulse is 19 uV (ngspice: -7 uV), so `p_cpl` stays known-diff. |

## Coverage-sweep answers (options workstream, 2026-10-08)

From the LTspice 26.1.1 goldens of `conformance/circuits/coverage/` (circuit named in each row).

| Question | Answer |
|---|---|
| VBIC `HRCF` default (`vbic_dc6`, `vbic_temp4`) | 1, not infinite: with `vo` set the quasi-saturation current keeps growing with Vrci (derf = Iohm*RCI/VO / (1 + 0.5*sqrt(Vrci^2+0.01)/(VO*HRCF))); with HRCF infinite it would saturate at VO/RCI (0.01 A for vo=0.5, rci=50; LTspice 0.049 A). |
| VBIC `.ac` device currents with `area` (`vbic_ac5`) | Ic, Ib, Ie, Is in the `.ac` raw are the terminal currents divided by the instance area (area=0.1: ten times the collector load current); `m` is not divided out. The node voltages are not affected. |
| MOS level 2 temperature parameters (`mos2_temp1`) | `tnom`/`tref` are honored; `t_measured`, `t_abs` and `t_rel_gobal` are ignored (every such instance equals the base card at every `.temp`). Levels 1, 3 and 6 honor `t_abs`/`t_rel_gobal`. |
| Mextram `exmod=2` (`mextram_dc2`) | Same currents as exmod=1. |
| Diode instance `n=` (`diode_dc5`, `d_series_n`) | A string of n identical diodes: the current at V is one diode's at V/n, gmin and Rs included (n=2 at -10 V gives the base diode's current at -5 V). |
| Diode instance `rpar=` (`diode_dc5`) | A resistance across the junction, behind Rs: with Rs=10, rpar=10 the reverse current at -10 V is 0.5 A. It is part of I(D). |
| `mfact=`, `mfactor=` on R and D (`res_temp4`, `diode_dc5`) | Aliases of `m`. |
| Resistor instance `tc2=` alone (`res_temp3`) | The quadratic coefficient with tc1 = 0: R = R0 (1 + tc2 dt^2). |
| Capacitor instance `tc=` (`cap_ac7`) | C = C0 (1 + tc dt), dt from 27 degC (no model tnom). |
| Capacitor `Rpar` and floating nodes (`c_rpar_gfarad`) | An explicit Rpar is a DC path: a 1 F capacitor with Rpar=1e15 fed by 1 nA sits at 1e6 V (no gfloat). |
| Resistor flicker noise (`res_noise_*`) | With a RES model with `kf` > 0 the noise current density is kf*|I|^af / (f^ef * L^lf * W^wf), I the DC current; af defaults to 2, ef, lf and wf to 1; L is the model `l` (otherwise no length factor), W the model `w` (default 10 um). The `.noise` raw then has `v(R.r)` (thermal), `v(R.fid)` and the total `v(R)`. |
| RES `noise=0` (`res_noise_noise`) | The resistor is noiseless but `v(R)` stays in the raw (zero). An instance `noise=0` is ignored. |
| `.noise` order of resistors with a model | After the resistors without a model (`v(R2)` before `v(R1.r)` when only R1 has a RES card). |
| LTRA maximum time step (`ltra_tran_len`) | Half the shortest line delay: lines with delays 0.25, 1 and 5 ns step every 125 ps. |

## JFET impact ionization `alpha`, `vk` (options workstream, 2026-10-08)

Oracle: coverage `jfet_dc1` (`.dc Vd -1 9 2 Vg -3 0.5 0.5`, rd=rs=1, alpha 1e-5..1e-1, vk 2..50).

| Question | Answer |
|---|---|
| Current | In saturation (Vgs-Vto > 0 and Vdif = Vds - (Vgs - Vto) > 0, at the internal nodes; the source side in reverse mode) the channel current Ich adds Ich*alpha*Vdif*exp(-vk/Vdif) from drain to gate, to 1e-3. |
| Outside saturation | The circuit carries no ionization current, but LTspice keeps reporting the last value computed in saturation in Id and Ig: after Vd=9 V at Vg=-1.5 V the next points (Vg=-1 V, Vd=-1 and 1 V) report Ig = -1.68e-6 A while I(Vg) is 1.4e-10 A. The held value persists through cut-off points (Vg=-2.5 V). |

## More coverage-sweep answers (options workstream, 2026-10-08)

| Question | Answer |
|---|---|
| `.machine` outputs (`machine_min`, `machine_abbrev`) | `.output (n[, m]) expr` is an ideal voltage source (V(o) = 1 mV for `.output (o) 1m` with 1 kohm to ground), not a current source. It is 0 at the operating point. Its value is computed at an accepted point and applied from the next one: `.output (p, q) V(in)*1m` gives V(p) at point k equal to 1m * V(in) at point k-1. |
| `.machine` rules (`machine_counter`, `machine_state_out`) | At most one rule per accepted point, wildcard rules first; the step whose end would fire a rule is cut back by halving to about 1 ps past the condition's crossing (V(clk)=0.5 at 0.5 ms: the state changes at 0.5 ms + 1.09 ps and the output at + 2.59 ps). `.mach`/`.endmach` and a tripdt argument are accepted. |
| `.loadbias file` (`loadbias`) | The `.nodeset` lines of the file are applied (the bistable pair settles on the hinted branch). |
| `.step` inside a `.lib` file (`lib_step`) | Applied by LTspice 26.1.1 (two runs), unlike the changelog XVII 02/05/19 note. |
| Capacitor `Lser`, `RLshunt` (`c_lser_rlshunt`, `cap_ac3`, library `FILM_1U_63V`) | A series inductance (with RLshunt across it) in the capacitor branch; LTspice logs "Increased Cpar to 1e-14" for a 10 nF capacitor, i.e. Cpar is raised to at least C*1e-6. |
| PULSE `halfsine` (`v_pulse_halfsine`) | Edges follow (1 - cos(pi x))/2 over the rise and fall times (0.1465 a quarter into a 0 -> 1 rise). |
| Inductor instance `tc1`/`tc2` with `temp=` (`l_tc_temp`) | L = L0 (1 + tc1 dt + tc2 dt^2), dt = temp - tnom. |
| `Rpar` on a `Flux=` inductor (`l_flux_rpar`) | A resistor across the terminals, as for a linear inductor; I(L) includes it. |
| `m` on a `Q=` capacitor (`c_q_m`) | The charge is multiplied by m. |

## Diode level 2, transit-time charge with gmin (options workstream, 2026-10-08)

| Question | Answer |
|---|---|
| Diode `level=2` (`diode2_*`) | Fowler-Nordheim tunneling (the HSPICE level-2 diode): I = A JF (V/TOX)^2 exp(-EF TOX/V) for V > 0 and -A JR (V/TOX)^2 exp(ER TOX/V) for V < 0, TOX in Angstrom (default 100), EF/ER in V/cm (default 1e8), JF/JR in A/V^2 (default 1e-10), A the instance area (in m^2) times (1 + XW)^2. With the defaults the reverse current at -10 V is -4540 A and at -1 V 3.7e-38 A. Rs, gmin, the temperature and the model `l`/`w` have no effect; the `.noise` raw has only `v(D.sid)` (shot noise) and `v(D)`. |
| Diode transit-time charge in reverse (`diode_ac1`) | The diffusion capacitance tt*g includes gmin: a reverse-biased diode with tt=10u and no cjo has C = 1e-17 F (tt*1e-12). |
| MOS level 1 `tt` (`mos1_ac2`) | The bulk junctions get the same diffusion capacitance tt*(gbd + gmin), tt*(gbs + gmin). |

## BJT `Xcjc2=0` given explicitly (options workstream, 2026-10-08)

Circuit: `conformance/circuits/coverage/models/bjt/bjt_ac2.cir`. The circuit has one NPN per model, each with a 1k collector load and AC on the base, at 1e10 Hz. Observed values:

- `xcjc2=0`: V(c) = 0.98747+0.43177j.
- `xcjc=0`: V(c) = 0.98263+0.42943j.
- `xcjc2=1`: identical to `xcjc=1`.

So a *given* `Xcjc2`, including 0, selects the Xcjc2 split: the `Xcjc2` part goes to the internal base, and the rest goes between the base and collector terminals. `Xcjc` is then unused. When `Xcjc2` is not given, the SPICE `Xcjc` split applies.

## BJT substrate junction with `subs<0`, parasitic substrate PNP, model type aliases (options workstream, 2026-10-08)

Circuits: coverage `bjt_ac3`, `bjt_dc8`/`dc9`/`dc10`, `types_bjt_lateral`, `types_vdmos_np`, plus probes (single NPN/PNP, each terminal through 1k or driven directly; `.ac`, `.dc` and `.tran`).

| Question | Answer |
|---|---|
| `subs=-1` on an NPN/PNP card with `Xcjs` < 1 | Only `Xcjs*Cjs` is in the circuit, between the substrate and the internal base. The `1-Xcjs` part loads nothing (I(Vb) = -sum Ib, the collector loads unchanged) but `.ac` Ic and Is still contain jw(1-Xcjs)Cjs(Vc - Vs), with the external collector voltage and the zero-bias Cjs whatever Mjs and the bias. Not in `.tran` Ic/Is. With `Xcjs=0` at 10 GHz: Is = +0.8977j A where V(c) = -14.29 V AC. |
| `LNPN`/`LPNP` | Lateral devices (substrate junction to the base) that ignore `Xcjs`; a 4-terminal Q with an `LNPN` model is accepted. |
| Substrate capacitance with `Mjs` | SPICE3 form: cjs(1 - v/vjs)^-mjs in reverse, cjs(1 + mjs v/vjs) in forward bias, no Fc (lateral, forward-biased substrate-base junction at 0.75 V: Ib matches only with this form). |
| Parasitic substrate PNP trigger | Any `p_*` parameter, `p_renode` included, adds it with defaults p_is=1e-16, p_bf=100, p_nf=1. |
| Parasitic emitter, `p_renode=0` (default) | The emitter is the base terminal (not the internal base): with Rb=1k the main device's Vbi (from Ie) and Rb's current are unchanged by the parasitic. Its forward current is p_is*exp(veb/(nf vt)) up to vk = nf vt ln(nf vt/(Rb p_is)) and (veb - vk + nf vt)/Rb beyond (Is rises by exactly 2e-5 A per 20 mV with Rb=1k, independent of p_bf). |
| `p_renode` != 0 | The emitter sits on its own node behind a resistor equal to Rb (fitted R = 1000.005 ohm for Rb=1k). |
| Parasitic gmin | gmin across both parasitic junctions, in the base currents only (Vb=0, Vc=1 V, no resistances: Ib=-2e-12, Ic=3e-12, Is=-1e-12). |
| Substrate junction with the parasitic and Rco | It moves from the epi node to the extrinsic collector (the parasitic's base). Without the parasitic it stays on the epi node. |
| LTspice artifact | In a nested `.dc` where the outer step jumps from a strongly forward point to Vb = Vc = 0, LTspice reports a parasitic current of (vk - vt)/Rb at zero bias (the linear branch kept). TurboSpice gives 0 there. |
| `NVDMOS`/`PVDMOS` | VDMOS cards with the channel in the type name (PVDMOS = VDMOS with `pchan`). |

## Directives inside a `.subckt` body (options workstream, 2026-10-08)

Circuits: one subcircuit per directive (`V1 a 0 1`, `X1 a 0 S`, `.subckt S p n` / `R1 p n 1k` / directive / `.ends`, `.op`), plus coverage `subckt_ic` and `subckt_nodeset`.

| Question | Answer |
|---|---|
| Accepted | `.param`, `.func`, `.model`, `.ic`, `.nodeset`, `.include`/`.lib`/`.loadbias` (the file is read), `.backanno`. |
| Rejected | `.options`/`.option`/`.opt`, `.temp`, `.step`, every analysis (`.op`, `.tran`, `.ac`, `.dc`, `.noise`, `.tf`, `.four`), `.meas`, `.save`, `.global`, `.savebias`, `.wave`, `.net`, `.ferret`, `.probe`, `.text`, `.width`, `.plot`, `.print`, `.machine`/`.mach`/`.state`/`.rule`/`.output`, `.tdc`: "Expected a sequence <directive or device instantiation end of line> here." and no simulation. A `.end` inside ends the netlist (`.ends` then errors). |
| `.ic` / `.nodeset` in a subcircuit | Applied to every instance with the instance's node names and parameters: `.ic V(out)={v}` gives 0.7 and 0.3 for instances with v=0.7 and v=0.3, and V(out,mid) and I(L1) forms work in nested instances. `.nodeset` picks the latch state per instance. |

## HiSIM_HV `RD=0` (options workstream, 2026-10-08)

Circuit: coverage `hisimhv_dc` (`Mrd0`), plus a probe with rd = 0, 1e-6, 1e-9 ... 1e-60, rs = 0/5e-3, rdvd = 0 and corsrd = 2 (W=5u L=2u, Vg = 3 V, Vb = -0.5 V, Vd 0..3 V).

| Question | Answer |
|---|---|
| `RD=0` with the default RDVD | Same currents as `RD=1e-50` (1.4198e-3 A at Vd = 1 V; 1.6382e-3 A with `RDVD=0` or `CORSRD=2`). The 1e-50 substitution for a zero RD (when the total drain resistance is positive and CORSRD is 1 or 3) happens before the binned parameters are computed, so the drift-resistance terms that need pParam.rd > 0 stay on. |

## CPL (P element) time handling (options workstream, 2026-10-08)

Circuits: coverage `p_cpl` (two lines, pulse from t=0, .tran 0 20n 0 0.05n) and `cpl_tran_three` (three lines, pulse at 1 ns, 20 ps max step).

| Question | Answer |
|---|---|
| Maximum step | The shortest modal delay in whole picoseconds: 17 ps for a 17.32 ps mode (LTspice's grid steps by exactly 17 ps). |
| First step | dTmax*1e-5 of the user's maximum step (0.5 fs for 0.05 ns), not of the line-limited one. |
| History times | Integer picoseconds truncated as in KSPICE (the first sub-ps steps add no history point: V(in1) keeps the pure instantaneous ratio until 1.024 ps), but times a hair below an integer count as that integer: plain truncation of 1019.9999999 ps leaves a 1e-6 V residual after each edge where LTspice settles to 1e-15 V. With both, the two circuits agree to 1e-10. |
| TXL (Y element) | The same round-off guard on its integer-ps times: coverage `y_txl` goes from 0.7 % (`.meas v1` -1.4247e-3 vs -1.4345e-3 V) to 3e-6. |
