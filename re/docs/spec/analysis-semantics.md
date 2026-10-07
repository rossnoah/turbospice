# LTspice simulator semantics

Target: LTspice 26.1.1. Sources: the LTspice Help (`help:<page>`),
assistant reference (`ref:<file>`), changelog (`CL:` -> `changelog-notes.md`). Items marked
**UNCERTAIN** are not settled by the docs; see `open-questions.md` (OQ-Ax). Statements labelled
"(background)" are standard SPICE3/Berkeley knowledge, not LTspice documentation.

The LTspice docs are thin on numerical algorithms. Where they are silent we say so explicitly.

---

## 1. Solver cores and arithmetic

| Item | Documented behavior | Source |
|---|---|---|
| Two solver cores | **Normal**: IEEE double (64-bit). **Alternate**: x87 80-bit extended precision ("three more decimal digits"). Recommended: always Normal; Alternate as diagnostic or for convergence. | help:spice |
| Selection precedence | `.options solver=norm|alt` > command-line `-alt`/`-norm` > Settings. | help:options--setsimulatoroptions, help:commandlineswitches |
| ARM | Alternate solver not available on ARM (26.0.0 added ARM support). Slower; "generally, not more accurate"; impractical for SMPS. | help:convergence |
| Matrix compiler | Defaults to "object code": LTspice JIT-generates machine code tailored to the circuit's matrix. | help:spice |
| Threads | Max threads = HW concurrency; actual number chosen per circuit. | help:spice |
| Pivoting | `pivrel` (1e-3) relative pivot threshold, `pivtol` (1e-13) absolute pivot minimum. | help:options |
| Number parsing | 64-bit accurate `strtod` (CL: XVII 07/17/18). | CL |

Implication: bit-exact matching is not a goal; differential tests need reltol-scaled tolerances.

## 2. Convergence criteria and tolerances (Newton-Raphson)

Documented defaults (help:options--setsimulatoroptions):

| Option | Default | Meaning |
|---|---|---|
| `reltol` | 0.001 | relative error tolerance |
| `abstol` | 1 pA | absolute current tolerance |
| `vntol` | 1 uV | absolute voltage tolerance |
| `chgtol` | 10 fC | absolute charge tolerance |
| `gmin` | 1e-12 | conductance added across every PN junction |
| `itl1` | 100 | DC iteration limit |
| `itl2` | 50 | DC transfer curve (`.dc`) iteration limit |
| `itl4` | 10 | transient per-timepoint iteration limit ("only works properly in version 24.1 and beyond", help:convergence) |
| `gshunt` | 0 | conductance from every node to ground (incl. subckt internals) |
| `cshunt` | 0 | capacitance from every node to ground; `cshuntintern` (default = cshunt) for device-internal nodes |
| `gfarad` | 1e-12 | leakage conductance per farad of every capacitor (limited by gmin, CL: XVII 07/06/18) |
| `gfloat` | 1e-12 | conductance to ground from every floating node when topology checking is on |

The convergence test itself is undocumented. (background) SPICE3: node voltage converged when
`|v_k - v_{k-1}| <= reltol*max(|v_k|,|v_{k-1}|) + vntol`, currents with abstol, plus device current
checks. **UNCERTAIN** (OQ-A1).

Conflict: help:convergence lists transient `gmin` "Default=0" in one bullet, 1e-12 elsewhere; the
options table says 1e-12. Treat 1e-12 as default (**UNCERTAIN**, OQ-A2). Ideal diodes receive a reduced
gmin (CL: XVII 06/13/19).

## 3. DC operating point

`.op`: capacitors open, inductors short (help:op--findthedcoperatingpoint). An OP is also computed
before `.tran` (unless `uic`), `.ac`, `.noise`, `.tf`.

Fallback chain (help:op), each step disableable:

| Order | Method | Disable with |
|---|---|---|
| 1 | Direct Newton iteration | `.options noopiter` (go directly to gmin stepping) |
| 2 | Adaptive gmin stepping | `.options gminsteps=0` (default 25) |
| 3 | Adaptive source stepping | `.options srcsteps=0` / `itl6=0` (default 25) |
| 4 | Damped pseudo-transient | `.options ptrantau=0` |

Related: `mindeltagmin` (1e-4) terminates adaptive gmin stepping; `srcstepmethod` (0) selects the
initial source-stepping algorithm (algorithms undocumented); `ptrantau` (0.1) characteristic source
start-up time of the pseudo-transient; `ptranmax` (0): if non-zero, the pseudo-transient state at
that time is used as the OP whether settled or not. gmin-stepping conductance scales with global gmin
(CL: XVII 08/01/18). Pseudo-transient OP interacts with `.tran startup` (fixed 24.0.6) and
transmission lines (fixed XVII 09/18/19).

**UNCERTAIN** (OQ-A3): gmin/source stepping schedules, pseudo-transient formulation, switching
conditions, and the exact `.log` messages (e.g. which method succeeded).

`.options logopinfo` writes semiconductor OP info to the log.

### Initial conditions and hints

| Mechanism | Semantics | Source |
|---|---|---|
| `.ic V(n)=v I(L)=i` | For `.op`, `.tran`, `.ac`, `.noise`, `.tf` the OP is solved **with the ICs as constraints**. Ignored for `.dc`. An inductor with an IC current is treated as an infinite-impedance current source. | help:ic--setinitialconditions |
| `.nodeset V(n)=v` | One solution pass with the voltages imposed, then the constraint is removed and iteration continues. | help:nodeset |
| Instance `ic=` | Used with `uic`; whether it constrains the OP without uic is **UNCERTAIN** (OQ-A4). | help:uic |
| `uic` | Skip the DC OP entirely; unspecified node voltages start at 0. Strongly discouraged (V source parallel to C -> "time step too small"). | help:uic |
| `startup` | Solve the OP with independent V and I sources **off**, then ramp them on during the first 20 us. Only top-level independent sources are ramped. `.ic` constraints apply to the initial OP. Ramp shape **UNCERTAIN** (OQ-A5). | help:startup |
| `.savebias`/`.loadbias` | Write/read OP as a `.nodeset`-format text file; options `internal`, `temp=`, `time= [repeat]`, `step=`, `DC1..3=`. Superseded for transient by savestate/loadstate (24.1). | help:savebias, help:loadbias |
| `.savestate`/`.loadstate` | Complete transient state (proprietary format; default `<base>.state`; file names quoted). `.savestate [file] [time=t]` (multiple allowed); `.loadstate [file] [reset]`: time continues from saved time, `reset` plots from t=0. Circuit should be identical; mismatches are attempted anyway. Missing default file -> start at t=0 with warning (26.0.2). Also `.tran ... loadstate[=f] savestate[=f] savestatetime=t`. Works for `.fra` too. | help:savestate, help:loadstate, help:tran |

## 4. Transient analysis

`.TRAN <Tstep> <Tstop> [Tstart [dTmax]] [modifiers] [loadstate[=f]] [savestate[=f]] [savestatetime=t]`
or `.TRAN <Tstop> [modifiers] ...` (help:tran).

- Always starts at t=0; data before `Tstart` is not saved.
- `Tstep`: plotting increment and **initial step-size guess**; may be 0. If Tstart or dTmax is given,
  Tstep must be given.
- `dTmax`: maximum time step (= `.options maxstep`). Default: options table says "Infin.", while
  help:convergence says "Default=tstop/1024" -- conflict, **UNCERTAIN** (OQ-A6).
- Modifiers: `uic`, `steady`, `nodiscard`, `startup`, `step`, `convreport`.

### 4.1 Integration methods (help:integrationmethods)

| Method | `.options method=` | Notes |
|---|---|---|
| Trapezoidal | `trap` | **Default since 24.1.0** (was modified trap). Faster/more accurate than Gear but can show "trap ringing" (step-to-step oscillation about the true solution). |
| Modified trap | `modtrap` | Same solution as trap, plus **post-processing of saved data only**: using 3 points at a time, compute an upper and a lower interpolating line and save their average. Removes ringing but slightly perturbs non-ringing waveforms; not applied to all waveforms (e.g. independent-source outputs are not corrected), so `V(a,b)` can mix corrected and uncorrected data. |
| Gear | `gear` | More steps for same accuracy; numerical damping can make unstable circuits look stable. |

`method` overrides the Settings choice. **UNCERTAIN** (OQ-A7): Gear order (maxord), first-step
method, exact modtrap formula and which vectors it is applied to.

### 4.2 Timestep control

- `trtol` default **2.0** (was 1 before 24.0.0): "estimate of the factor by which the actual
  truncation error is overestimated"; affects step strategy more than accuracy (help:spice).
- (background) SPICE3 LTE control: `dt_new = dt*(trtol*tol/LTE)^(1/(order+1))`. LTspice's exact
  formula, breakpoint handling, and growth limits are undocumented (**UNCERTAIN** OQ-A8).
- Step rejection hooks: `tripdv`/`tripdt` on B-sources and independent-source `Trigger=`; A-device
  gates supply timestep info when trise/tfall given (otherwise `tripdt` caps step across state
  changes); `.machine [tripdt]`; LTRA `NoControl` disables its step control.
- Failure messages (help:convergence): `Convergence Failure: Time step too small; time = ..., timestep = ...: trouble with instance "A2"`, `Simulation Failed: Iteration limit reached`.
- `.options debugtran` / `.tran ... convreport`: log "Device Convergence Difficulty Score" and
  "Node Convergence Difficulty Score" tables (e.g. `m5:gcapgd : 55.27`, `s3#current : 76.88`);
  <1 negligible, >~50 problematic.

### 4.3 Steady state and step response (ADI SMPS-specific)

- `steady`: stop when steady state detected. Detection is implemented inside ADI SMPS macromodels
  (zero error-amp output current averaged over a clock cycle, considering compliance range). Options:
  `sstol` (0.001), `ststdelay` (0), `ststclocks` (10), `minclocks` (10), `maxclocks` (infinite).
  History before steady state is discarded unless `nodiscard`. Needed for the efficiency report.
  Manual Mark Start/End via Simulate > Efficiency Calculation (help:steady).
- `step`: step-load response with a current-source load list: reach steady state, ramp load to next
  value at 20 A/us, reach steady state, repeat (help:step).
- OTA A-device `EAclk`/`Ibuck` parameters feed the steady-state detector (help:aspecialfunctions).

### 4.4 Implicit element parasitics affecting the matrix

- Inductors not referenced by a K statement get default **Rser = 1 mOhm** so they can be integrated
  as a Norton equivalent (smaller matrix). Explicit `Rser=0` or `.options thev_induc=1` (26.0.0)
  disables this (help:linductor, help:options).
- help:linductor still mentions a Hacks setting "Supply a min. inductor damping if no Rpar is given";
  26.0.0 removed the Hacks inductor setting. Whether an implicit Rpar is still added, and its value,
  is **UNCERTAIN** (OQ-A9).
- Capacitors have a "default parallel resistance" (26.0.0 warning for C > 1 kF); presumably
  `gfarad` (1e-12 S/F) -> Rpar = 1/(gfarad*C). **UNCERTAIN** (OQ-A10).

## 5. Topology checks

`topologycheck=1` (default) checks for floating nodes, loops of voltage sources, and non-physical
transformer winding topology; floating nodes get `gfloat` to ground (help:options). Errors for
dangling nodes / current cutsets (CL: XVII 07/06/18); parallel voltage sources reported. `.options
autognd=1` lets LTspice choose another internal reference node; `.options referencenode=<node>` picks
it; output always referred to node 0 (CL: XVII 04/14/17). Exact rules **UNCERTAIN** (OQ-A11).
The circuit compiler may eliminate circuit parts (CL: XVII 05/25/17); A-device terminals tied to the
device common are removed (help:aspecialfunctions).

## 6. Small-signal analyses

| Analysis | Semantics | Source |
|---|---|---|
| `.ac <oct|dec|lin> N f1 f2` / `.ac list f...` / `.ac file=f` | OP, then linearized small-signal solve; complex node voltages vs frequency; excitation from `AC` specs. File: netlist-style comments; numbers separated by whitespace or commas. | help:ac |
| `.noise V(out[,ref]) src <sweep>` | Johnson, shot, flicker noise; `V(onoise)` output density per sqrt(Hz); `V(inoise)` if src is V source, `inoise` if I source; per-component contributions referred to output; trace `gain`. | help:noise |
| `.tf V(n[,ref])|I(Vsrc) src` | DC small-signal transfer function (background: also input/output resistance). | help:tf |
| `.net` | Network parameters in `.ac`; see dot-commands.md. | help:net |
| B-source device-current references | AC component assumed zero. | help:barb |
| Laplace sources | Exact in AC with s = j*2*pi*f. | help:evolt |

Noise source formulas are not given in the docs (background SPICE models assumed). Resistors etc.
accept `noiseless` (elements.md).

## 7. DC sweep, `.step`, temperature, Monte Carlo

- `.dc` up to 3 nested sweeps: `[oct|dec|lin] src start stop incr` (lin default), `src list ...`,
  `src file=...`. `.ic` ignored for `.dc`.
- `.step` up to 3 dimensions over params, `temp`, model params, sources; first dimension reordered to
  increasing (CL: XVII 05/16/18). Parameters re-evaluated and analysis rerun per step; `.meas` per
  step; tables in log and SQLite db (24.1.9). `.step` inside `.lib` files ignored.
- `.temp T1 T2 ...` == `.step temp list ...`.
- Temperatures: `.options temp=27` (circuit), `tnom=27` (model nominal), instance `temp=`.
- Monte-Carlo: no dedicated analysis; use `mc()`, `gauss()`, `flat()` in params plus a dummy
  `.step param run 1 N 1`. Random semantics **UNCERTAIN** (OQ-E14).

## 8. Fourier and FRA

- `.four <freq> [Nharmonics] [Nperiods] <traces...>` after `.tran`; Nharmonics default 9; window is
  the last period before Tend unless Nperiods given; `-1` = whole data range. A zero-phase sine
  fundamental is reported with 90 degree phase. Compression should be disabled. Sampling/
  interpolation method **UNCERTAIN** (OQ-A12).
- Waveform-viewer FFT: proprietary arbitrary-length FFT on data interpolated to equal steps; claimed
  >300 dB noise floor.
- `.fra`: specialized transient driven by `@` analyzer devices (voltage-only Middlebrook method;
  sinusoidal injection, Fourier extraction). Output `<circuit>.fra_<instance>.raw` (complex); `&`
  probes add `probe_<name>` signals. Stops automatically when all FRA devices finish. Defaults:
  `tsettle = 10/fend`, `oct=4`, `nmax=1`, `pp0` 1 mV (gain) / 10 mA (impedance `zm`), `rpar` 1 mOhm
  (gain) / 1 TOhm (impedance). Probe-to-analyzer association by instance name (`&1` <-> `@1`).

## 9. Output data

- `.raw` binary by default (`-ascii` for ASCII). Waveform data on disk, plotted traces in RAM.
- Waveform compression **disabled by default since 26.0.0**; when enabled: `plotwinsize` (1024),
  `plotreltol` (0.0025), `plotvntol` (10 uV), `plotabstol` (1 nA). Algorithm undocumented.
- `numdgt > 6` -> double precision dependent-variable data.
- `.save` with wildcards; Save Defaults settings (device currents, subckt voltages/currents, skip
  Ib/Ie/Is/Ig).
- Fast Access format (real data only), `.options fastaccess`, `-FastAccess`.
- Marching waveforms (`nomarch` disables). Pressing `0` during transient discards history and resets
  time to 0.
- `.meas` is post-processing on saved (possibly compressed) data; results in log and `.db` SQLite.
- `.options list` (expanded netlist in log), `logparams`, `logopinfo`.

## 10. Command line (help:commandlineswitches)

| Switch | Meaning |
|---|---|
| `-b` | batch mode: `ltspice -b deck.cir` -> `deck.raw`, `deck.log` |
| `-Run` | start simulating the opened schematic |
| `-ascii` | ASCII raw files |
| `-alt` / `-norm` | solver selection (netlist `.options solver` overrides) |
| `-netlist` / `-PCBnetlist` | batch schematic -> netlist / PCB netlist |
| `-FastAccess <file>` | convert raw file to Fast Access |
| `-encrypt <file>` | encrypt library in place |
| `-ini <path>` | alternate .ini |
| `-I<path>` | insert search path (must be last option) |
| `-big` / `-max` | start maximized |
| `-sync` | update libraries (`-b -sync` prints to stdout) |
| `-version` | print version |
| `-FixUpSchematicFonts`, `-FixUpSymbolFonts` | legacy font fix-ups |

## 11. Documentation gaps (to characterize empirically)

Newton convergence test and junction limiting (background: SPICE3 pnjlim/fetlim), LTE formula and
step growth, breakpoints, Gear order, gmin/source-stepping schedules, pseudo-transient formulation,
modtrap formula, compression algorithm, Laplace FFT windowing, `.four` sampling, implicit
L/C parasitics. See OQ-A* in `open-questions.md`.
