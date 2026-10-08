# Oracle answers to open-questions.md (LTspice 26.1.1, batch mode `-b`)

All circuits are in `conformance/circuits/questions/`. Each was run with `re/scripts/ltspice-run`.
The `.log` files next to each `.cir` hold the evidence. (`.raw`/`.db` outputs were deleted; re-run to get them back.)
The oracle is the **Windows** LTspice.exe 26.1.1 running under Wine, in batch mode.

General observations that apply everywhere:

- **Any parse error is fatal.** All errors in the file are listed, then the run stops with no `.raw`.
  The error format is `<path>(<line>): <message>`, then the source line, then a `^^^` caret line under the offending span.
- **A `.meas` that names a missing vector** ("Voltage not found." / "Current not found.") suppresses **all** `.meas` output in that run, including earlier measurements (`q017d_meas_continue`).
  A measurement that fails at evaluation time only prints `Measurement "x" FAIL'ed`, and the others still print.
- **`.meas` works on the stored data.** With the default `numdgt`, `.raw` holds float32 values (time and frequency are f64), so measured values have float32 precision (for example `0.0010000000475`).
  With `numdgt>6`, the raw flags gain `double` and every vector is f64 (`q098_numdgt`).
- **The log header always has these lines:** `solver = Normal`, `Maximum thread count: N`, `tnom = 27`, `temp = 27`, `method = trap`.
  Options that are set echo as `Options:<text as written>`, and some echo extra lines (`gmin = 1e-13`, `reltol = 0.0001`, `noOpIter = true`, `method = Gear` / `modified trap`, `trtol = 1`).
- **`.meas op` prints `name: EXPR=value at X`.** X is the value of the first vector of the `.op` plot (the alphabetically first node voltage), not a sweep value.
- **Variable order in `.raw`:** the axis comes first, then node voltages sorted alphabetically (lower-cased), then device currents sorted by name (`I(B..)`, `I(R..)`, `I(V..)`), then `Ix(sub:pin)`.
  Inductors also produce an `L1:flux` vector in `.tran` raws.

---

## L. Lexical / parsing

**OQ-L1 Comment characters** (`q001_comments.cir`, `q001b_slash.cir`)
- `$` (with or without a preceding space, e.g. `1k$nospace`) and `;` start inline comments.
- `//` is **not** a comment. `R3 a 0 1k //c` gives `Unknown parameter`.
- `;` inside `"a;b"` is kept (logparams shows `s = "a;b"`). Inside `{2;3}` it gives `Expected "}" here.`, so `;` ends the line inside braces.
- A `*` comment line between `+` continuation lines is skipped, and the continuation still joins: R2 = `{1k *2}` = 2k (I = 0.5 mA).

**OQ-L2 Continuation joining** (`q002_continuation.cir`)
- A **space is inserted** when joining a `+` line: `R1 a 0 1` + `+k` gives `Unknown parameter` at `k`.

**OQ-L3 Commas** (`q003_commas.cir`, `q003b_commas.cir`)
- Commas are separators inside `PULSE(0,1,0,1n,1n,1u,2u)`, which works.
- Commas are **errors** in node lists (`R1 a,0,1k` and `R1 a, 0, 1k` give `Expected node name here.`).
- `.tran 0,3u` gives `Expected end of line here.`

**OQ-L4 Apostrophe expressions** (`q004_apostrophe.cir`)
- `'2*x'` as a value, `.param y='x*2'` and `ic='1'` all work, and are equivalent to `{}`.

**OQ-L5 Element letters N, P, Y** (`q005*.cir`)
- `N1 ...` gives `Expected device instantiation or directive here.` (N is unknown).
- `Y1 a 0 1` and `P1 a 0` give `Expected nodes here.`, so Y and P are recognised letters that need more nodes. All three are fatal.

**OQ-L6** Not run. It needs the schematic netlister (`-netlist` on an `.asc`).

**OQ-L7 Multiplier edge cases** (`q007_mult_param.cir`, `q007_mult_bsrc.cir`, `q007_mult_elem.cir`)
- The `.param`, B-source and element-value lexers give identical results:

| literal | value | literal | value |
|---|---|---|---|
| 1a / 1atto / 1x | **1** (no atto, x≠meg) | 1mil / 1mils / **1milli** | 2.54e-5 |
| **1min** | 1e-3 | 1mega / 1megohm / 1MEGHz | 1e6 |
| **1Mohm** | 1e-3 (M = milli) | 1g / 1t | 1e9 / 1e12 |
| 1ff / 1f | 1e-15 | 1uF / 1µ (U+00B5) / 1μ (U+03BC) | 1e-6 |
| 1e3k | 1e6 | 1e-3meg | 1e3 |
| .5 / 5. / +5 | 0.5 / 5 / 5 | 1kΩ / 10Ω / 10° / 10_ / 10V2 / 1e3x | 1000 / 10 / 10 / 10 / 10 / 1000 |

- **Rule:** the suffix is matched by prefix, case-insensitively, in this order: `meg` → `mil` → `m`. Anything after a recognised multiplier, or after an unrecognised letter, is ignored. `2e` and `1e` (bare exponent marker) mean 2 and 1.

**OQ-L8 Embedded multiplier** (`q008_embedded_*.cir`, `q008d_decimal_embedded.cir`)
- Accepted forms: `1k5`=1500, `4u7`=4.7e-6, `2Meg2`=2.2e6, `1m5`=1.5e-3, `1mil5`=3.81e-5, `1k05`=1050, `1meg5`=1.5e6.
- **With a decimal mantissa, the digits after the multiplier are added as a fraction:** value = (mantissa + 0.digits) × mult.
  So `1.2k3`=1500, `1.25k3`=1550, `12.5k3`=12800, `1.2k34`=1540, `3.3u3`=3.6e-6, `1.0k5`=1500, `1.2k0`=1200.
- **Errors** (fatal; `.param` gives "Expected expression here."/"syntax error", element values give "Unknown parameter"): `6K34e3`, `1k5V`, `1k5k`, `10Meg5k`, `1.5.5`, `2e+`, `1e1.5`.
  So after an embedded multiplier, only digits may follow.

**OQ-L9 Number tails** (same files, plus `q008c_rejecttails.cir`)
- `10_`, `10Ω`, `10°`, `10V2` = 10. `10%` and `1k-` are errors.
- With `.options reject_number_tails`, `1kohm` is fatal: `Syntax error. (Note: option "reject_number_tails" is set.)`. Plain multipliers, `1k5` and `2mil` are still accepted.

**OQ-L10 Numeric param as node name** (`q010_param_node.cir`)
- `R1 {n} 0` with n=3 connects to node `3`. With n=2.5 the node is named `2.5` (`V(2.5)` is valid).

**OQ-L11 Node-name characters** (`q011_nodechars.cir`)
- `a-b a+b a/b a.b a:b a#b a%b Ω1` are all legal. `a=b` is an error ("Expected node name here.").
- Node names are lower-cased with Unicode folding (`Ω1` → `ω1`, `ä`≡`Ä`).

**OQ-L12 Bare identifiers** (`q012_bare_ident.cir`, `q012b_bare_pulse.cir`)
- `R1 a 0 r` (where `r` is a param) is read as a **model name**: `Undefined model "r".`
- A bare `vhi` inside `PULSE(...)` gives `Expected ")" here.` Braces are required.

**OQ-L13 Path separators** (`q103*_pathsep*.cir`)
- `/`, `\` and Unix absolute paths all resolve (Windows exe under Wine). The native Mac build was not tested.

**OQ-L14 Title line** (`q014_titleline.cir`, `q014b_bom.cir`)
- Line 1 is always the title, even if it looks like an element and even after a UTF-8 BOM. The `R1` on line 1 is ignored.

**OQ-L15 Unicode case folding** (`q015_unicode.cir`, `q015b_sharp_s.cir`)
- `ä`≡`Ä` in params. `nµ` (U+00B5) and `nμ` (U+03BC) are the same node, shown as `V(nμ)`.
- `Straße` is the same identifier as `STRASSE` (full case folding, ß→ss).

**OQ-L16 Duplicates** (`q016_dup_param.cir`, `q016b_dup_elem.cir`)
- A duplicate top-level `.param x` is fatal: `A parameter with this name is already defined elsewhere.`
- Duplicate `R1`/`r1` is fatal: `Instance with that name already defined.`
- For models, see M1.

## H. Hierarchy

**OQ-H1 Name mangling** (`q017_hier_names.cir`, `q017c_hier_save.cir`)
- **By default, subcircuit-internal node voltages and device currents are not saved** in batch mode. Only top-level nodes and `Ix(x1:pin)` are saved.
- When saved explicitly, they appear as `V(x1:x2:n1)` and `I(x1:x2:R2)`: the path is lower-case and the device name keeps its case.
- `.save all` is a syntax error.

**OQ-H2 Subckt pin currents** (`q017`, `q021_global.cir`)
- Pin currents appear as `Ix(x1:a)` (pin names lower-cased). The sign is positive for current flowing into the subcircuit pin.

**OQ-H3 Parameter precedence** (`q019_param_prec.cir`, `q019b_param_prec.cir`)
- **instance `p=3` > `params:` default > local `.param` inside subckt > global `.param`**.
- With `params: p=1` and a local `.param p=2`, the result is **1**.

**OQ-H4 Model scoping** (`q020_model_scope.cir`)
- A `.model DX` inside a subckt shadows a global `DX` for instances in that subckt. Top-level instances use the global one.

**OQ-H5 Global nodes** (`q021_global.cir`)
- `.global VDD`, `$G_X` and `GND` inside a subckt all bind to the global or ground node. `COM` is not special.

## E. Expressions

These were run in both the `.param` and B-source contexts (`q022_expr_param.cir`, `q022_expr_bsrc.cir`). The results are identical in both, except `1/0`.

**OQ-E1 Suffixes in expressions:** `2*1k5`=3000, `10V*2`=20, `1meg/2`=5e5.

**OQ-E2 π** (`q023_pi_select.cir`)
- `π` is `No such parameter defined.`. `pi` = 3.14159265358979.

**OQ-E3 Ternary**
- `1 ? 2 : 3 + 10` = 2.
- `0 ? 1 : 0 ? 2 : 3` = 3 (right-nested).
- `1 > 0 ? 5 : 6` = 5.

**OQ-E4 Unary minus vs `**`**
- **Unary minus binds tighter than `**`**: `-2**2` = **4**, `-x**2` = 4, `-(2)**2` = 4.
- `0-2**2` = -4 and `2**-1` = 0.5.

**OQ-E5 Comparisons**
- `==`, `!=`, `<>`, `>=` work, and so do Unicode `≠ ≥ ≤` (`q026_unicode_ops.cir`).
- `&&`, `||` and `!!3` are syntax errors.

**OQ-E6 `**` associativity:** `2**3**2` = **512** (right-associative). `2**0.5**2` = 1.189.

**OQ-E7 Boolean precedence**
- `1 | 0 & 0` = **0**, so `|` and `&` share one level and evaluate left to right (not C precedence).
- `0 & 1 | 1` = 1, `2 > 1 & 1` = 1, `1 + 1 > 1` = 1, `1<2<3` = 1.

**OQ-E8 Number → string** (`q032_strings.cir`)
- `""+1.5` → `"1.5"`.
- logparams prints numbers as `%.15e` (`k = 1.000000000000000e-09`).

**OQ-E9 Caret** (`q022*`, `q030_caret_contexts.cir`, `q044_laplace.cir`)
- **`^` is XOR** (operands are true when > 0.5) in `.param`, B-source, `.func` bodies, model-card expressions and `.meas PARAM`.
  - Examples: `2^3`=0, `0^1`=1, `0.4^0.6`=1, `-2^2`=1.
  - `^` has lower precedence than `*`: `Is={1e-14*2^3}` gives Is=1.
- **`^` is power** in E-source `value={2^3}` (= 8) and in `Laplace=`. Laplace also prints a note: "The caret character means exponentiation in this context".
- B-sources print `Note: The caret character means XOR in this context...` once per caret. `.param` prints nothing.
- `.options no_caret_warning` silences the notes.

**OQ-E10 Negative base**
- `(-8)**(1/3)`, `(-2)**2.5`, `pow(-8,1/3)`, `(-1)**0.25` and `sqrt(-4)` all give **0**.
- `(-2)**3` = -8, `pwr(-8,1/3)` = 2 (uses |x|), `pwrs(-8,1/3)` = -2.
- `0**0` = 1, `0**-1` = **1e200**.
- B-source `1/0` = **1e200**. In `.param` it is fatal: `Division by zero.`
- `log(-1)` = -8.749e99, `ln(0)` = `ln(1e-300)` = -231.1249 (input clamped).
- `exp(x)` is exact up to x≈230 and then **grows linearly**: exp(240)=9.5147e100, exp(710)=4.2072e102.
  The fit is e^a·(1+x−a) with a≈230.1. `exp(-300)` is exact.

**OQ-E11 Rounding / remainder**
- `int(-2.5)`=-2, `int(2.7)`=2 (truncation).
- `round(±2.5)`=±3 and `round(0.5)`=1 (half away from zero).
- `floor(-0.5)`=-1, `ceil(-0.5)`=0.
- `-7%3`=-1, `7%-3`=1, `5.5%2`=1.5 (fmod).
- `sgn(0)`=0.
- `select()` is **0-based and rounds the index**: `select(1.4,10,20,30)`=20, `select(1.5,…)`=30, `select(0.6,…)`=20.
  An index below 0 is fatal: `Value out of range.`
  `select()` is not allowed in a B-source ("This function is not supported in this context.").

**OQ-E12 dnlim/uplim** (`q033_limiters.cir`)
- `dnlim(x,y,z)` = x for x ≥ y+z, else y + z·exp((x−y−z)/z). The value and slope are continuous at y+z.
- `uplim(x,y,z)` = x for x ≤ y−z, else y − z·exp((y−z−x)/z).

**OQ-E13 if() eagerness** (`q034_ifeager.cir`)
- `if(V(a)>0, 1/V(a), 0)` at V(a)=0 gives 0 with no error, so the untaken branch does no harm.
- A B-source diode written with `if()` converges in a normal OP. Iteration counts were not compared.

**OQ-E14 Random** (`q035_random.cir`, `q035b_random_rerun.cir`)
- `rand`, `random`, `white`, `gauss`, `mc` and `flat` give identical values on reruns (deterministic, fixed seed).
- Examples: `rand(1)`=0.311812602216378, `rand(2)`=0.513337169075385, `random(0.5)`=0.405906301108189, `white(1.3)`=-0.144658091342077.

**OQ-E15 table()** (`q036_table.cir`, `q067_poly.cir`)
- Outside the table's x range, the result holds the end value (B `table()` and E `table=`).
- The x values are **not sorted**: an unsorted list gives y0 below and y_last above, with no interpolation.
- With duplicate x, the first pair wins at that exact x, which gives a step.

**OQ-E16 ddt/idt** (`q037_ddt_idt.cir`)
- `ddt()` is a **backward difference**: d/dt sin at the zero-slope point shows ω²·dt/2 = 19.74 at dt=1 µs.
- `idt(x, ic, reset)` resets while the reset expression is true (level-sensitive) and holds 0. `ic` is the starting value.

**OQ-E17 .meas functions in AC** (`q038_meas_funcs.cir`)
- `mag`, `db`, `ph`, `re`, `im` and `conj` exist. `real()` and `imag()` give "No such function defined."
- `ph()` is in **degrees**.
- **`db()` of a complex value is the complex log** 20·log10(V) (imaginary part = 8.686·arg).
- AC `.meas` values print as `(XdB,Y°)`.

**OQ-E18 .func** (`q039_func.cir`)
- Redefining a builtin (`sqrt`) is fatal: "This is the name of a built-in function and may not be used here."
- A second `.func f` with a different arity is fatal: "A function with this name is already defined elsewhere."
- A recursive `.func` **aborts LTspice silently**: the log stops after its header.

**OQ-E19 Param timing with .step** (`q040_param_step.cir`, `q040b_step_subparam.cir`)
- `.param a=b*2` is re-evaluated at every step (2, 4, 6).
- `.step param q` on a parameter that is defined only inside a subckt (as a local `.param`) has **no effect** on that subckt, because the local value wins.

**OQ-E20 time/freq/temp** (`q041*.cir`)
- `time` is 0 in `.op` and in `.ac`.
- `temp` works in a B-source (27, and follows `.temp`).
- **`freq` in a B-source is fatal** even under `.ac`: "No such parameter defined."
- `time` in `.param` is fatal.

**OQ-E21 Device currents in AC** (`q042_ac_devcurrent.cir`)
- `B V=I(R1)` gives **0** in AC (no AC component).
- `I(V1)` and `I(L1)` give the exact AC current.

**OQ-E23 Laplace** (`q044_laplace.cir`)
- `exp(-s*1u)` is accepted (−0.36° at 1 kHz). `^` is power. `**` works.
- Window/nfft logging and the non-proper-function error were not checked.

**OQ-E24 Boolean threshold**
- **`if(0.5,1,0)` = 1**, which contradicts the docs.
- `buf(0.5000001)`=1, `!0.5`=0, `u(0)`=0, `u(1e-30)`=1, `!2`=0, `~0`=1, `inv(0.6)`=0, `xor(1,1)`=0.

**OQ-E25 Strings** (`q032_strings.cir`)
- `"a"+"b"` = `"ab"`. Error texts for invalid mixes were not tested.

## A. Analysis

**OQ-A2 gmin** (`q048_gmin.cir`, `q048b_gmin_tran.cir`)
- A reverse-biased diode at −10 V with Is=1e-20 carries −1.000000001e-11 A in both `.op` and `.tran`.
- So **gmin = 1e-12 S across the junction** in both analyses.

**OQ-A3 OP fallback chain** (`q096b_topology_check0.cir`, `q099_opt_noopiter.cir`)
- The order is: Direct Newton → "Starting Gmin stepping" → "Starting source stepping with srcstepmethod=0" → "…srcstepmethod=1" → "Starting Gmin stepping level 2" → "…srcstepmethod=1, level 2" → "…srcstepmethod=0, level 2".
- Failure texts: `Gmin stepping failed to find operating point. Use".option gminsteps=0" to skip all Gmin stepping.` and `Could not converge to DC with sources off!`.
- A singular matrix prints `Singular matrix:  Check node v2#branch` followed by `   Iteration No. 1`.
- `noopiter` gives `noOpIter = true`, then Gmin stepping, then "Gmin stepping succeeded in finding the operating point."
- Trivial circuits print `.OP point found by inspection.`

**OQ-A4 Instance ic= without uic** (`q050_ic_nouic.cir`, `q050b_ic_uic.cir`)
- **Without `uic`, `C ic=2` is enforced during the OP**: V(a)(0)=1.999998 with a 1k load.
  The constraint behaves like a source with about 1 mΩ in series. `L ic=1m` gives I(L)=0.999999999 mA.
- **With `uic`, the raw sample at t=0 shows 0 for every vector**, but the ic is still applied: V(a)(1 ms) = 2·e⁻¹.
  The log says `Per .tran options, skipping operating point for transient analysis.`

**OQ-A5 startup** (`q051_startup.cir`)
- The ramp is **linear from 0 to full over exactly 20 µs**: 0.5 V at 2 µs, 2.5 V at 10 µs, 4.75 V at 19 µs, 5 V at 20 µs.

**OQ-A6 Default max timestep** (`q_defaults_options.cir`, `q052*.cir`)
- **maxstep = Tstop/1024**, whether Tstep is 0 or given (`.tran 1u 10m` still steps at 9.765625 µs).
- With Tstart, it is still Tstop/1024, not (Tstop−Tstart)/1024.
- The first step is maxstep·1e-5 (9.765625e-11 for 10 ms), then it doubles.
- **With Tstart>0, the raw stores time relative to Tstart** and the header gets `Offset: 5.0000000000000001e-03`.
  After Tstart the step restarts at maxstep/10 and doubles again.

**OQ-A8 Breakpoints** (`q064_pwl.cir`)
- PWL corners land exactly on time points (difference 0.0).

**OQ-A9 Inductor parasitics** (`q056*.cir`)
- **Default Rser = 1 mΩ**: 1 A DC gives 1.000e-3 V. `Rser=0` gives an exact 0.
- **There is also an implicit parallel conductance of 1e-12/L S** (Rpar = L·1e12 Ω; 1e9 Ω for 1 mH) in `.op` and `.tran`.
  - Measured with Rser=1k: L=1µ → 1e-6 S, L=1 → 1e-12 S, L=1k → 1e-15 S.
  - `.tran` results with the default are bit-identical to an explicit `Rpar=1e9`.
  - The shunt is **not present in `.ac`**: |Z| = ωL at 1e15 Hz, while an explicit Rpar=1e9 caps it at 180 dB.
  - `gmin=0` does not change it.
- A bare L driven by a current step shows sustained trapezoidal ringing (alternating sign every step, ~0.4%/step decay).
- With `thev_induc=1` (and with L in a K statement), the DC V across L is 0.

**OQ-A10 Capacitor leakage** (`q057*.cir`)
- **Implicit parallel conductance = C × 1e-12 S/F** in DC: 1 F → 1e-12 S, 1 kF → 1e-9 S, 1 µF → 1e-18 S.
- An explicit `Rpar` replaces it. It is not present in AC.
- A floating cap node driven by a current source prints `ERROR: Node a is floating and connected to current source I1`, but still solves (V=500 for 1 nA into 1 F).

**OQ-A11 Topology** (`q096*.cir`)
- Parallel V sources are fatal before solving: `Voltage source V2 and voltage source V1 are paralleled making an over-defined circuit matrix.` / `You will need to correct the circuit or add some series resistance.`
- With `topologycheck=0`, the run goes to the solver, which fails with singular-matrix messages.
- A circuit without ground prints `WARNING: Node b is floating.` and still solves.

**OQ-A12 .four** (`q058_four.cir`)
- Output layout: `Fourier components of V(b)`, `N-Period=1`, `DC component:-4.24185e-12`, then a tab-separated table with `°` units.
- A sine has **phase +90.00°** (cosine reference).
- The table is followed by `Partial Harmonic Distortion: 9.999732%` and `Total Harmonic Distortion:   9.999732%`.

**OQ-A13 Noise** (`q059*.cir`)
- Vectors are `gain`, `v(R1)` (per-device contributions), `v(onoise)`, and either `v(inoise)` (V-source input) or **`i(inoise)`** (I-source input), all lower-case.
- `.meas noise INTEG V(onoise)` returns **sqrt(∫V²df)**: 2.0359e-6 V, which matches √(kT/C) for 1 nF.

**OQ-A14 solver=alt** (`q060_solver_alt.cir`)
- The log prints `solver = Alternate`. The diode OP is identical to 15 digits.

**Not run:** A1, A7.

## X. Elements

**OQ-X1 Signs** (`q061_source_signs.cir`)
- `I1 a 0 1m` into 1k gives V(a)=−1. The same holds for `G` and `B I=`.
- `I(V)` and `I(B V=)` are negative when the source delivers power (current into the + terminal).
- `F1 k 0 V5 2` gives I_F = 2·I(V5).
- `B P=1m` converges to the trivial solution 0 V.

**OQ-X2 PULSE** (`q062_pulse_defaults.cir`, `q062b_pulse_rise_default.cir`)
- **At least 4 parameters** are required: `Minimum of 4 parameters required. Only 2 specified.` (fatal).
- **Trise/Tfall = 0 is replaced by a default**, and the log says `Limiting rise time to X.`:
  - X = min(Ton, Tperiod)/10 over the ones that are given and non-zero;
  - X = **10 ns** if neither is given (independent of Tstop).
- **When Tfall is omitted (4 params), the pulse stays high forever.** When Tfall is given but Ton is omitted, Ton=0.
- Without Tperiod the pulse fires once. Ncycles is honoured.

**OQ-X3 SINE/EXP/SFFM** (`q063_sine_defaults.cir`)
- An omitted freq means **0**: `SINE(0 1)` gives 0 at all times.
- Td, Theta (exponential damping), Phi (degrees; 90 gives a cosine) and Ncycles behave as documented. After the last cycle the output holds Voffset.
- `SIN(` is accepted as an alias.
- `EXP(0 1)` and `EXP(0 1 1m)` with omitted taus give 0 at all times.
- SFFM = Voff + Vamp·sin(2πFc·t + MDI·sin(2πFs·t)).

**OQ-X4 PWL** (`q064_pwl.cir`)
- Before the first time point, the value is the first value.
- Equal consecutive times are fatal: `Monotonically increasing value expected.`
- `REPEAT FOR 2 (1u 1 2u 0) ENDREPEAT`: the period is the last time value (2u), there are 2 passes, and then the last value holds.
  Each pass interpolates from the previous end value to the first point.
- `TIME_SCALE_FACTOR` and `VALUE_SCALE_FACTOR` work.

**OQ-X5 DC/AC forms** (`q065*.cir`)
- `DC 1 AC 1 0`, `1 AC 1 90` (phase in degrees), `AC=2` (DC 0), `PULSE(...) AC 3` and `SINE(...) AC 1 45` all work. The DC value of a SINE source is Voffset.
- `Rser=` on a V source works in DC.

**OQ-X7 E/G/F/H** (`q067_poly.cir`)
- `POLY(2)` uses SPICE order: p0 + p1·x + p2·y + p3·x² + p4·x·y + p5·y² (gives 964321).
- `table=` holds the end value outside its range (constant extrapolation).
- `E ... value={}` works. `E ... V=` is fatal: `Expected 2 node names here.`
- `G ... value={}` works.

**OQ-X8 R/C/L extensions** (`q068*.cir`)
- C `m=2` doubles C.
- C/L Rser/Lser/Rpar/Cpar take effect in AC (values recorded in the log).
- A negative R is allowed. `R=0` is fatal: `R1: Resistance must not be zero.`

**OQ-X10 Node/model disambiguation** (`q070_nodecount.cir`)
- **The first token that matches a defined model name is taken as the model.**
  - `M1 d g 0 NM` (NMOS) is fatal: `Node or model name expected.`
  - `Q2 d g 0 QN QN` is fatal: `Unknown parameter`.
  - `M2 d g 0 NM NM` is valid (4th token = node `nm`).
- A VDMOS takes 3 nodes.

**OQ-X11 A-devices** (`q071_ad_devices.cir`)
- AND/BUF/SCHMITT inputs tied to ground are ignored, so an AND with one live input behaves as a 2-input gate. The default logic high is 1 V.
- Pin maps were not fully explored.

**OQ-X12 Switches** (`q072_switch.cir`)
- **Vh>0:** a true hysteresis switch. It turns on at Vt+Vh and off at Vt−Vh.
- **Vh<0:** a smooth transition over Vt±|Vh|. **ln R is interpolated between ln Roff and ln Ron with smoothstep 3u²−2u³**, where u=(V−(Vt−|Vh|))/(2|Vh|). At Vt, R = √(Ron·Roff).
- **Vh=0:** an abrupt switch at Vt.

**OQ-X13 T-line** (`q074_tline.cir`)
- `F=10Meg NL=0.25` is accepted, giving Td = NL/F = 25 ns.

**OQ-X15 Instance params** (`q075_nrd.cir`)
- **The default NRD/NRS is 0**: with Rsh=1k the default matches NRD=NRS=0, and NRD=1 lowers Id.
- Q `m=3` triples Ic.
- Level-1 MOS gives the warnings "Length shorter than recommended…" and "Width narrower…" for L=1µ and W=10µ.

**Not run:** X6, X9, X14.

## M. Models

**OQ-M1 Duplicate models** (`q076*.cir`)
- Different duplicates are fatal: `This model has multiple definitions. (Note: If you wish to allow this, add ".OPTIONS ALLOW_AMBIGUOUS_MODELS" to your netlist.)`
- With the option, the run continues with `...Choosing one for you, unwisely.` and **the first definition wins**.
- Duplicates that are only textually different (whitespace) are accepted silently.
- The same name with a different type (D vs NPN) is accepted. The instance letter picks the type.

**OQ-M2 Missing / default models** (`q077*.cir`)
- **There are no built-in default models**: `D1 b 0 D` gives `Undefined model "d".`. NPN and NJF behave the same way.
- `M ... NMOS` gives `Node or model name expected.`

**OQ-M3 Unknown params** (`q078_unknown_param.cir`)
- An unknown parameter is not fatal: `Ignoring unknown model parameter. This may or may not be a problem.` (caret under `FOO=3`).
- The PSpice aliases `Cj0`, `Mj` and `IK` are accepted silently, and `IK` takes effect.

**OQ-M4 AKO and binning** (`q079*.cir`)
- `AKO:` works with forward references.
- MOS binning `NB.1`/`NB.2` selects by L/W.
- Out of range is fatal: `Node or model name expected.` followed by `Note: Models "nb.1" and "nb.2" are defined, but length (…) and/or width (…) don't match.`

**OQ-M5 Ideal diode** (`q080_ideal_diode.cir`, `q080b–d`)
- **Ron is in ohms.** If only Vfwd is given, the default Ron is **1 mΩ**.
- **The default Roff is 1/gmin**, and it tracks `.options gmin`. There is an extra shunt of gmin/1000 (reverse leakage = 1.001·gmin·V).
- The characteristic is piecewise linear:
  - I = V/Roff below Vfwd;
  - I = Vfwd/Roff + (V−Vfwd)/Ron above Vfwd;
  - the mirror image beyond −Vrev.
- With `epsilon`/`revepsilon`, the conductance blends **linearly** from goff to gon over [Vfwd, Vfwd+eps]: I = Vfwd·goff + goff·x + (gon−goff)·x²/(2·eps), with x = V−Vfwd. Verified to 4 digits.

**OQ-M6 Undocumented types** (`q080_modeltypes.cir`, `q080b_modeltypes_vals.cir`)
- `RES`, `CAP`, `VSWITCH`, `LPNP` are accepted.
- **A `RES(R=2)` model multiplies the instance value**: 1k becomes 2k.
- `VSWITCH(Ron Roff Von Voff)` works in the PSpice style.

**OQ-M7 Levels** (`q082*.cir`)
- Diode `level=1` and NPN `level=2` are accepted silently.
- NMOS `level=10` is fatal: `Invalid level parameter.`

**Not run:** M8, M9, M10.

## D. Dot commands

**OQ-D1 Multiple analyses / abbreviations** (`q086*.cir`)
- `.tran` with `.ac` (also `.ac` + `.op` + `.tran`) is fatal: `More than one analysis specified.`
- `.opt`, `.option` and `.measure` are accepted. `.para` and `.subc` are errors ("Expected device instantiation or directive here.").

**OQ-D2 Sweep points** (`q087*.cir`)
- `.ac dec 10 1 1k`: 31 points. Values are accumulated by multiplication, and the last point is forced to exactly 1000.
- `.ac oct 3 1 10`: 11 points. **Stop is appended** (…, 8, 10).
- `.ac lin 10 1 10`: 10 points.
- `.dc V1 0 1 0.3`: 0, .3, .6, .8999999999999999, **1.0**. Values accumulate by addition, and stop is appended.
- Negative increments work.
- `.step param x 0 1 0.1`: 11 points (accumulated, 0.30000000000000004).
- Correction (power-devices workstream, 2026-10-08): linear points are `start + i*step`, not
  accumulated (the two cases above can't tell them apart). `.dc Vc -2 3 0.05`
  (`coverage/models/sw/sw_dc`) and `.step param x -2 0.6 0.05` with `.op` give 0.25,
  0.30000000000000027, 0.3500000000000001, ..., 0.5 exactly, i.e. `-2 + i*0.05`; accumulation would
  give 0.5000000000000012. The appended stop is exact (0.6).
- `.step dec param x 1 100 3`: 7 points.

**OQ-D3 Nesting** (`q088*.cir`)
- `.dc V1 … V2 …`: **the first source is the inner loop.** The log prints `.step V2=0` and so on.
- Multiple `.step` lines: **the first `.step` is innermost**, up to 3 at least. Step numbering runs fastest over the first.
- The log shows `.step x=1 y=7`, and the `.db` Steps table has one row per (step, param).
- With `.op`, the innermost `.step` becomes the **axis of a stepped "Operating Point" plot**, and its values are **sorted ascending**.
  `.meas op` then reports only the first point, or one row per outer step.

**OQ-D4 .meas formats** (`q089_meas_forms.cir`)
- The default precision is **12 significant digits** (`.db` Digits=12). `measdgt=N` overrides it.
- Output formats:

| form | output |
|---|---|
| FIND / DERIV | `f1: V(a)=0.587782770088 at 0.0011` |
| WHEN | `t1: V(b)=0.5 AT 0.00118981896587` (upper-case AT) |
| MAX / MIN / PP / AVG / INTEG / RMS | `tmax: MAX(V(b))=… FROM 0 TO 0.005` |
| TRIG/TARG | `dly=8.83557923654e-05 FROM … TO …` |
| PARAM | `p1: tmax*2=1.72446513176` |
| evaluation failure | `Measurement "bad" FAIL'ed` (dependants also fail) |

- PARAM may reference a measurement defined later.
- TD applies only to TRIG.
- A crossing at exactly t=0 counts as RISE=1.
- `.meas` without an analysis type works.
- With `.step`, the output becomes a `Measurement: m` header followed by a `step\tV(a)\tat` table.
- `.db` tables: `schema(version)` = 1.0, `Parameters(Key,Name)`, `Steps(Step,Key,Value)`, `Measurements(ID,Name,Expression,Type,Complex,Format,Digits)` and `Results(ID,Step,Re,Im,FROM,TO,AT,Success)`.
  - Type codes: 0=PARAM, 1=FIND/DERIV, 2=range, 3=WHEN.
  - Without `.step`, Step = 1 and the Parameters table is empty.

**OQ-D5 .save** (`q090_save.cir`)
- Multiple `.save` lines accumulate. Matching is case-insensitive, and `I(r*)` wildcards work.
- The axis is always saved.
- `.meas` on an unsaved vector is fatal to all `.meas` output ("Voltage not found.").

**OQ-D7 Subckt pin count** (`q105_subckt_errors.cir`)
- A mismatch is fatal: `Number of nodes (2) does not match number of pins (1) of sub-circuit "sub".`

**OQ-D8 .lib** (`q095*.cir`)
- **`.lib file SECTION` is not supported**: the whole rest of the line is taken as the filename ("File not found.").
- Inside a library, `.lib SEC1` is read as an include of a file named `SEC1`, and `.endl` gives "This directive requires a preceding ".lib"".

**OQ-D9 .ic** (`q094*.cir`)
- A node `.ic V(b)=0.5` holds exactly at t=0.
- The differential form `V(d,e)=0.3` holds only approximately (0.3000007 with 0.35 mA flowing).
- `.ic V(x1:n)` reaches a node inside a subckt.

**OQ-D12 .tf** (`q097_tf.cir`)
- Vectors are `transfer_function`, `V1#input_impedance` and `output_impedance_at_v(b)`.

**Not run:** D6, D10, D11.

## O. Options

**OQ-O1 Defaults** (`q_defaults_options.cir`, `q098*.cir`)
- maxstep = Tstop/1024.
- measdgt defaults to **12 digits**.
- **There is no waveform compression in batch mode.** A pure linear ramp keeps all 1042 points even with explicit `plotwinsize=300` or `plotwinsize=1024 plotreltol=…`.
- `numdgt>6` produces a double-precision raw.

**OQ-O2 Unknown options** (`q099_opt_*.cir`)
- **Unknown option names are fatal** (`syntax error`, caret under the whole option list): `foo`, `itl3`, `warn`, and `sstol` without a value.
- `method=euler` is fatal: `Unknown integration method`.
- Accepted: abstol, acct, chgtol, cshunt, debugtran, gfarad, gmin, gminsteps, itl1, itl4, list, maxord, maxstep, measdgt, method=gear|modtrap, node, nomarch, noopiter, nopage, numdgt, opts, pivrel, pivtol, ptrantau, reltol, srcstepmethod, srcsteps, temp, tnom, topologycheck, trapdamp, trtol, vntol.

**OQ-O3 Minor options:**
- `reject_number_tails`: see L9.
- `no_caret_warning`: see E9.
- `allow_ambiguous_models`: see M1.
- `numdgt>6` makes the raw double.
- `solver=alt`: see A14.
- The other options listed were not explored.

**OQ-O4 Syntax** (`q101_opt_syntax.cir`, `q099_opt_reltol_1e_4.cir`)
- `.option reltol 1e-4` (no `=`) works.
- **A flag with `=0` is a syntax error** (`.options debugtran=0`).
- `.opt`, `.option` and `.options` are all accepted.
