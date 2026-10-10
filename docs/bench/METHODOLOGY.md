# Benchmark methodology

No circuit simulator is ground truth. LTspice, ngspice and TurboSpice all solve the same
differential-algebraic equations with different integrators, step controls, device-model
details and convergence aids, and all of them can be wrong. This document describes how the
benchmark decides whether TurboSpice is *good enough*, and whether it is *better* than another
engine, in a way that doesn't simply assume one of the engines is right.

Everything here is implemented in `bench/` and is reproducible with one command:

```
python3 bench/gen/gen.py                       # regenerate the circuits (deterministic)
cargo build --release -p tspice-cli
cargo build --release -p tspice-cli --target x86_64-apple-darwin   # for the calibration only
python3 bench/calib/calibrate.py               # Rosetta/Wine calibration -> docs/bench/CALIBRATION.json
cargo run --release -p tspice-bench -- \
    --engines tspice,ltspice,ngspice,qspice --timing-reps 3 --report docs/bench/REPORT.md
cargo run --release -p tspice-bench -- --pareto \
    --engines tspice,ltspice,ngspice,qspice     # error vs runtime -> docs/bench/PARETO.md (section 9)
```

Useful flags: `--filter rc_,buck` (substring of `category/name`), `--no-tight` (skip the reference
runs), `--force tspice` (ignore the cache for one engine), `--force-default all` (re-run only the
timed default runs and keep the cached reference runs: re-measures speed), `--timing-reps N` (run
each timed run N times, keep the fastest), `--tspice path/to/binary`, `--jobs N` / `--lt-jobs N`
(parallelism of the reference runs; keep `--lt-jobs` at 2 or less), `--plots N`. From a second
working copy (a worktree without the gitignored `re/runtime`): `--oracle-root <main checkout>`
(where `re/scripts/*-run` and `re/runtime` are) and `--ref-cache <main checkout>/bench/.cache`
(a read-only cache consulted on a miss, so the existing reference runs are reused).

## 1. Engines

| engine | how it is run | status |
|---|---|---|
| TurboSpice | `tspice run --json --no-store --no-ltspice-lib`, `TSPICE_STATS=1` for Newton-iteration counts | used |
| LTspice 26.1.1 | `re/scripts/ltspice-run` (headless, CrossOver/Wine bottle; the Windows x86-64 build, translated by Rosetta 2). At most 2 concurrent runs | used |
| ngspice 47 | `ngspice -b -r out.raw` (Homebrew build, KLU available, SPARSE used by default) | used |
| Xyce | — | **unavailable**: no Homebrew or conda-forge package for macOS arm64, and a source build needs Trilinos. The runner detects a `Xyce` binary on `PATH` and reports it, but has no adapter yet |
| QSPICE (QSPICE64.exe, build Oct 6 2026) | `re/scripts/qspice-run` (headless, in its own Wine prefix `re/runtime/qspice-bottle`, separate from the LTspice bottle; the Windows x86-64 build under Rosetta 2). At most 2 concurrent runs. Install and oracle notes: `re/docs/qspice/oracle.md` | used, **scored only** (see below) |

**QSPICE is scored, not a voter.** It joined after the reference set was established, and every
Wine run costs about 1 s of start-up (0.6 to 1.1 s measured; 5 to 8 s when the machine is
heavily loaded). So it gets only the timed default run (no `tight`/`tight2`/`capped`
reference runs), and it is left out of the leave-one-out consensus (`engine::SCORE_ONLY`). It
is graded against the analytic truth where there is one, else against the consensus of the
other engines' reference runs. Adding it leaves every other engine's score unchanged. The
dialect adapter only renumbers VBIC from LTspice's `level=9` to QSPICE's `level=4` (as for
ngspice). Cases using a model QSPICE doesn't have are counted as unsupported, not as failures
(`dialect::engine_lacks`; today only the `txl` lossy line). Its inductors are already ideal by
default, so no `Rser=0` is needed. It writes full float64 data without compression, so no `numdgt`/`plotwinsize`
(it rejects `plotwinsize` as an unknown option). Its noise output is a power spectral
density (`V(onoise_spectrum)` in V²/Hz). The reader (`wave::read_qspice_raw`) maps it to
`onoise` and takes the square root.

### Timing

What is timed:

- **TurboSpice and ngspice**: wall time of the whole process (parse, simulate, write the .raw).
  Both run natively (arm64).
- **QSPICE**: like LTspice, its own "Total elapsed time" from the console log (`-o`), with the
  same as-run / native-x86 bracket and the same emulation factor (an assumption: QSPICE's code
  is not calibrated separately). The process wall time through `qspice-run` is kept as `proc_s`.
  Its timed runs in the current report were made at a load average of about 20 to 25. A first
  set made at a load of about 200 (while other jobs were running) was discarded with
  `--force-default qspice`: QSPICE's own clock is wall time and was inflated up to 10x.
- **LTspice**: its own "Total elapsed time" from the .log. LTspice is a Windows x86-64 program;
  here it runs under Wine (CrossOver) with Rosetta 2 translating its code. The elapsed time leaves
  out the Wine start-up, the copy of the job into and out of the bottle, and LTspice's process
  start-up (together about 1.5 s per run; see `CALIBRATION.json` and the Speed section of the
  report), but not the emulation of the simulation itself. The process wall time is kept as well
  (`proc_s` in REPORT.json) and the Wine overhead is reported from it.
  (Before this change, LTspice was timed as process wall time minus a once-measured Wine start-up;
  that estimate carried about ±0.1 s of noise, which dominated every small case.)
- TurboSpice's time includes its process start-up and output writing; LTspice's elapsed time
  doesn't include its process start-up. That favours LTspice slightly, and only matters on cases
  of a few milliseconds.

**Emulation calibration** (`bench/calib/calibrate.py`, result in `docs/bench/CALIBRATION.json`).
To estimate what LTspice would take on native x86 hardware as fast as this Mac, the same code is
built for arm64 and for x86-64 and both builds run on this machine, the x86-64 one under Rosetta 2:

1. four C kernels (`bench/calib/kernels.c`): dense LU, banded LU of a mesh matrix, junction-model
   evaluation (exp/log/pow/sqrt/tanh) and branchy integer code (sort, hash, pointer chasing), each
   timed inside the program;
2. TurboSpice itself, built with `--target x86_64-apple-darwin`, on eight benchmark circuits
   (RC mesh and line, level-1 ring and inverter chain, ideal-switch boost, flyback, PFC boost,
   BSIM4 inverter chain).

Ratio = x86-64 time / arm64 time, the fastest of 5 alternating runs each. The **emulation factor**
used in the report is the geometric mean over the TurboSpice circuits: a whole SPICE engine is the
closest available stand-in for LTspice's mix of matrix, device-model and bookkeeping code. The C
kernels give the spread (transcendental-heavy device evaluation suffers most under Rosetta).
Wine itself is not an emulator: Windows code runs as ordinary x86-64 code under Rosetta, so the
per-instruction cost is the same as for a macOS x86-64 binary. Calls into Wine's Windows API
(file I/O for the .raw) may cost more than natively; they are inside LTspice's elapsed time and
are not corrected for.

**The bracket.** Every speed ratio against LTspice is reported twice: *as run* (LTspice's elapsed
time on this Mac) and *native x86 estimate* (LTspice's time divided by the emulation factor, i.e.
the as-run ratio times the factor). A real x86 PC of similar single-thread speed would sit near
the second number. The estimate assumes that LTspice's code suffers from Rosetta as much as
TurboSpice's x86-64 build does; hand-vectorized AVX code or a different mix of transcendental
functions could move it either way.

**Run order and load.** Default-mode runs (the timed ones) run one at a time and are interleaved
case by case (TurboSpice, LTspice, ngspice on one circuit, then the next circuit), so every engine
sees about the same machine load on the same circuit. With `--timing-reps N` each timed run is
repeated N times and the fastest is kept (runs over 30 s are not repeated). The 1-minute load
average at the start of every timed run is recorded and its median is printed in the report: the
machine is shared with other jobs, so absolute times carry noise; ratios are more stable.
Reference runs (untimed) run in parallel afterwards.

**Summaries.** Per pair: the geometric mean of the per-case time ratios over all cases both engines
ran; the same over the *heavy* cases only (the slower engine took at least 0.1 s, where compute
dominates fixed per-run costs such as LTspice's elapsed-time floor of several tens of
milliseconds); the ratio of the engines' self-reported times (TurboSpice `simulate_ms`, LTspice
"Total elapsed time", ngspice "Total analysis time"); the ratio against LTspice's whole-process
wall time (what a user of this Mac waits for); and the share of cases where TurboSpice was faster.

## 2. Circuit set

All circuits are original and generated by `bench/gen/gen.py` (no ADI examples, symbols or
models). Each case is a netlist `bench/circuits/<category>/<name>.cir` and a metadata file
`<name>.json`. The generator is parametrized (ladder order, mesh size, number of stages,
switching frequency, Q, ...), so sizes scale by editing one list.

| category | what is in it |
|---|---|
| `analytic` | RC/RL/RLC steps (ramp-step inputs, exact solution), lossless LC tanks over 100 and 1000 periods, RC ladders (transient and AC), doubly terminated Butterworth/Chebyshev LC ladders (AC and step), Sallen-Key with an exact buffer, finite-gain opamp circuits, lossless transmission lines (lattice-diagram solution), diode I-V (current-driven and through a resistor), random resistor grids (`.op`), E/F/G/H at DC, and noise of resistor and RC networks (generalized Nyquist: S = 4kT Re Z) |
| `analog` | macromodel opamp amplifiers, integrator, active filters (Sallen-Key, MFB, state-variable), two-stage CMOS opamp (level 1) closed- and open-loop, current mirrors (BJT simple/Wilson/Widlar, MOS cascode), bandgaps over temperature, oscillators (Colpitts, Wien, relaxation, phase-shift, astable multivibrator, RTL ring), BJT/JFET/MOS amplifiers |
| `power` | buck (ideal switch, CCM/DCM, 2000 periods, synchronous, level-1 NMOS/PMOS, VDMOS, ideal diode, saturating `Flux=` inductor, closed loop with an A-device OTA error amp and SCHMITT PWM comparator), boost (ideal switch, VDMOS), inverting buck-boost, Cuk, flyback with coupled inductors, LDO load steps, bridge rectifiers (diode; ideal diode into an LC filter), voltage doubler, Dickson pump, PFC-like rectified-sine boost, IGBT chopper and resistive switch, hysteretic (Chan) core inrush |
| `digital` | CMOS inverter chains (5/20/100 stages; level 1, level 3, BSIM3, BSIM4), ring oscillators (5–51 stages, and a MESFET ring), inverter and NAND VTCs, SR latch; A-device circuits: inverter ring, 4-bit DFLOP ripple counter with a DAC, COUNTER divider, SCHMITT relaxation oscillators (Td and Trise), XOR phase detector, first-order sigma-delta modulator, gate-level full adder |
| `stiff` | mains diode bridges with 1 mΩ and 1 µΩ diode Rs, BJT Schmitt trigger, relaxation oscillator with a gain-1e6 comparator, inductive kick (clamped and snubbed), 1 ps + 1 s time constants (exact), RC meshes 32×32 / 71×71 / 100×100 (1k–10k nodes), RC lines (1000 and 5000 sections), 2000-period sine run, PNPN latch, bistable and ring-feedback `.op`, B-source exponential, hysteretic switch, `.step` (50 runs with exact answers, 500 runs), Monte Carlo (400-run divider and 100-run RC against the analytic distribution); LTRA, TXL and URC lines under pulse trains, a Laplace step (exact; LTspice evaluates Laplace sources through an FFT impulse response), an LC tank with a `Q=` nonlinear capacitor, a VBIC saturating inverter |
| `acnoise` | BJT and MOS LNAs (noise and AC), differential pair noise, JFET noise, twin-T notch, gyrator, lossy LC filter, CMOS opamp noise; gm-C low-pass and biquad from linear A-device OTAs (exact), OTA input noise, VBIC and MESFET (Statz) amplifiers (AC and noise), a Laplace E-source (exact), LTRA and URC lines (AC) |

### Portable dialect and the adapter

Circuits are written in a SPICE3 subset that all three engines parse (numbers in plain
exponent notation, `PWL/PULSE/SIN`, `D/Q/M/J/T/S/E/F/G/H/B/K` elements, `.model` cards with
SPICE parameter names). `bench/runner/src/dialect.rs` then applies the per-engine differences:

- **Inductor series resistance.** LTspice (and TurboSpice, which follows it) give every
  inductor a 1 mΩ series resistance unless told otherwise. SPICE3 inductors are ideal, so the
  adapter appends `Rser=0` for the LTspice dialect. Without this the analytic RLC and LC-tank
  cases would differ by design, not by error.
- **Output precision.** LTspice gets `.options numdgt=16 plotwinsize=0`: double-precision
  `.raw` and no waveform compression. With LTspice's defaults the error would be dominated by
  its lossy waveform compression, which measures the file format rather than the solver.
- **Counters.** ngspice gets `.options acct` (iterations, time points, analysis time).
- **`.save`.** For the large meshes and chains only the needed signals are saved.
- **VBIC.** LTspice selects VBIC with `Level=9` on an NPN/PNP card, ngspice with `level=4`; the
  parameter names are the same, so the adapter only renumbers the level for ngspice.
- **Engine-specific features.** `.step`, `mc()`, A-devices, the IGBT (`NIGBT`), ideal diodes
  (`Ron/Roff/Vfwd`), `Flux=` inductors, `Q=` capacitors, Chan cores and Laplace sources aren't
  available in ngspice (or use another syntax). Those cases carry `"engines": ["tspice",
  "ltspice"]` and are not run (and not counted) on ngspice. With two engines the leave-one-out
  reference of each is the other engine's converged run, unless the case has an exact answer.

Everything else is left at each engine's defaults: integration method (LTspice's modified
trapezoidal, ngspice's trapezoidal, TurboSpice's own), `reltol`, `trtol`, `gmin`, time-step
control. This is deliberate: the *default* run is what a user gets, and that is what is scored.

### Case metadata

`<name>.json` holds: `category`, `family`, `analysis` (`tran|ac|dc|noise|op`), `probes`
(`v(n)`, `v(a,b)`, `i(Vx)`, `onoise`), `compare` (`waveform|features|both|stats`), `tol`
(default 1e-3), optional `window`, `features`, `truth`/`truth_runs`, `physics`, `stats`,
`engines`, `tight`, `tight_n`, `timeout`, `save`.

## 3. Runs per case

| mode | settings | purpose |
|---|---|---|
| `default` | engine defaults | what is scored |
| `tight` | `reltol=1e-6 vntol=1e-9 chgtol=1e-16 trtol=1`, `.tran` max step = span / N (N = 20 000 unless the case says otherwise) | reference, level 1 |
| `tight2` | step cap halved, `reltol` and `vntol` divided by 4 | reference, level 2 (Richardson refinement) |
| `capped` | engine-default tolerances, only the step cap of `tight` | fallback reference when both tight runs fail |

`abstol` is deliberately left at its default: with `abstol=1e-14` LTspice stalls indefinitely on
the ideal-switch converters (observed: >12 minutes on a run that takes 2.6 s without it).
Hard-switching circuits also often abort with "time step too small" at `reltol=1e-6` in *every*
engine; for those the `capped` run is the reference candidate and the label says
`(step-capped fallback)`. Reference runs get a timeout of 100x the engine's own default run,
clamped to [120 s, 3x the case timeout].

`tight2` refines both the step cap and the local-truncation-error tolerance by the factor a
second-order integrator needs to cut its error by 4. For non-transient analyses only `tight` is
run (there is no time discretization; the tolerances only affect the nonlinear DC solve).

## 4. The reference

For each case, in this order of preference:

1. **Analytic truth** (65 cases). Exact solutions are evaluated by the runner at any x:
   linear circuits driven by piecewise-linear sources are written as
   `y(t) = offset + Σ_j Δslope_j · G(t − t_j)`, where `G = L⁻¹{H(s)/s²}` is expanded into
   poles and residues by the generator (Durand–Kerner with Newton polishing, checked by
   `G(0) = 0`); transmission lines add pure delays from the lattice diagram; AC responses are
   rational functions; noise is `sqrt(Σ c_k |N_k/D_k|²)` or tabulated `4kT·Re Z_out`; diode
   I-V curves are solved by bisection, including `gmin` across the junction; resistor grids
   are solved by banded Gaussian elimination. Physical constants: CODATA 2018, T = 300.15 K.
2. **Converged consensus**, leave-one-out. When engine E is scored, its reference is built only
   from the *other* engines' reference runs, so **no engine is ever graded against itself**:
   - An engine's reference run is its `tight2` run (else `tight`, else `capped`). It counts as *converged* if
     `distance(tight, tight2) ≤ tol/10` (Richardson check: for a second-order method the
     error of `tight2` is about a third of that distance).
   - If some candidates are converged, only those are used.
   - With several candidates, the pairwise distances are computed; candidates *agree* when
     their distance is ≤ tol/3. The reference is the candidate that agrees with the most
     others (ties broken by the smallest Richardson distance), and the label lists the
     agreeing engines, e.g. `consensus:ltspice+ngspice`.
   - With one candidate it is used alone (`single:ngspice`), flagged *unconverged* if it
     failed the Richardson check.
   - If the other engines disagree with each other, the reference falls back to the majority
     including E (`(incl. self)` in the label); if there is still no agreement the case is
     **contested** and not scored for accuracy.
3. **Monte Carlo cases** are compared with the analytic distribution of the output (mean and
   standard deviation computed by quadrature in the generator).

The reference method is itself validated: on the analytic cases the report shows how far each
engine's reference run is from the exact answer ("Reference validation"). If that error is
small on the cases we can check, the converged consensus is credible on the cases we can't.

## 5. Metrics

### Waveform error (primary for `compare = waveform`)

- Transient and DC sweeps: `nrmse = rms(y_engine(x_i) − y_ref(x_i)) / range(y_ref)` over the
  window, evaluated **at the engine's own output points** (the reference is dense and is
  interpolated; analytic references are exact). The range is floored at 1e-3 of the reference's
  max magnitude. This is the solver's accuracy, independent of how many points it chose to
  write. The maximum error and the error of the engine's linearly interpolated waveform on a
  uniform 2000-point grid (what a plot shows) are reported too.
- AC and noise: point-wise relative error `|H_engine − H_ref| / |H_ref|` (|H_ref| floored at
  1e-3 of its maximum, so a deep notch doesn't dominate), RMS over the frequency points.
- `.op`: relative error per probe.
- `.step`: computed run by run (the run counts must match); the worst run counts.
- Probes: the worst probe counts.

### Features (primary for `compare = features`)

For oscillators, converters and other circuits where small timing differences make a point-wise
comparison meaningless, the case defines scalar features: `period` (mean of the rising-crossing
intervals in a window), `pp`, `avg`, `rms`, `max`, `min`, `value_at`, `cross` (time of the n-th
crossing). Error is `|f − f_ref| / max(|f_ref|, scale)`. `both` takes the worse of the two.

### Physics checks (engine-independent, no reference needed)

Computed from each engine's own default-run output:

- **Charge conservation** (RC steps): `|∫ i_source dt − C ΔV| / |C ΔV|`.
- **Energy balance** (ideal-switch buck and boost converters): source energy minus switch,
  diode and load losses (from sensed currents and node voltages) minus the change of stored
  energy in L and C, divided by the source energy, over the second half of the run.
- **KCL at the switch node** (converters): max |Σ sensed branch currents| / max branch current.
- **LC energy invariant** (lossless tanks): (max − min) of `½CV² + ½L(I − I_dc)²` after the drive (the tank oscillates around the DC drive current),
  relative to its initial value. Trapezoidal integration preserves it; a damped method doesn't.
- **Periodicity** (oscillators, converters): RMS of `v(t) − v(t − T)` over the last period,
  relative to the swing, with T from the measured period or the switching period.

Integrals use the trapezoidal rule on the engine's own points. Head-to-head comparison of
physics residuals uses the same rule as accuracy (factor 2, floor 1e-4).

### Robustness

Each default run is classified as `ok`, `timestep` (time step too small, convergence or
singular-matrix abort), `fail` (any other error, missing output or signals) or `timeout`.
LTspice logs "Direct Newton iteration failed" and "Gmin stepping failed" before it falls back to
source stepping or a pseudo-transient; when the log then says the operating point was found, the
run is not a failure. (The previous report counted two such LDO runs as LTspice failures.)
A run that reports success but is more than 10x tolerance from the reference is graded
**wrong** ("silently wrong"), which is worse than failing loudly.

### Speed

Per case, `t_TurboSpice / t_other` on cases where both succeeded (times as defined in
"Timing" above); summarized as a geometric mean per category and overall, plus the share of
cases where TurboSpice was faster. Against LTspice the ratio is given as a bracket: as run on
this Mac, and the native-x86 estimate (as-run ratio times the emulation factor). Time points and
Newton iterations are reported where the engine prints them.

## 6. Verdict criteria

Fixed in advance (constants in `bench/runner/src/report.rs`):

- **Per-case grade** of an engine: *good* if error ≤ tol, *acceptable* if ≤ 10·tol, *wrong*
  if > 10·tol.
- **Head-to-head on one case** (A vs B, both scored): with floor = tol/10,
  - both errors ≤ floor → tie (both are negligibly small);
  - A's error ≤ B's / 2 → A wins; B's ≤ A's / 2 → A loses;
  - otherwise tie. (A factor of 2 is the smallest difference we treat as real.)
- **TurboSpice is at least as accurate as X** if its non-loss rate (wins + ties) over the
  scored cases is **≥ 90 %** and a one-sided sign test on wins vs losses does *not* show it
  worse at p < 0.05.
- **TurboSpice is more accurate than X** if wins > losses and the one-sided sign test gives
  p < 0.05.
- **Robustness**: TurboSpice is at least as robust as X if it has no more failed default runs
  on the cases both support.
- **Good enough (absolute)**: ≥ 80 % of scored cases within tol, ≥ 95 % within 10·tol, and
  no *wrong* result on an analytic case.
- **Speed**: geometric-mean time ratio < 1 means TurboSpice is faster. Against LTspice the claim
  is made only if both ends of the bracket (as run and native-x86 estimate) are below 1.
- The same tables are produced **per category** (scorecards), so a strong category can't hide a
  weak one.

## 7. Caching and incrementality

Every run is cached in `bench/.cache/<engine>/<case>__<mode>.{json,bin}` (metadata plus the
needed waveforms in a compact binary format). The cache key hashes the engine, its version, a
stamp of the TurboSpice binary (size and mtime), the translated netlist and the requested
signals, so editing a circuit or rebuilding TurboSpice re-runs only what changed. Scoring is
recomputed from the cache on every invocation.

## 8. Known limitations

- The consensus reference can only be as independent as the engines are. Three engines that
  share the same device-model equations (SPICE3 level 1, Gummel-Poon) can agree on a modelling
  choice that differs from silicon; the benchmark measures *numerical* agreement, not model
  fidelity.
- Default-run accuracy partly reflects defaults (e.g. ngspice limits the step to the `.tran`
  print step, LTspice and TurboSpice don't), not just algorithm quality. That is intended:
  defaults are what users get. The reference runs remove that difference for the reference, and
  the error-vs-runtime evaluation (section 9) removes it from the speed and accuracy comparison.
- LTspice runs emulated. Its elapsed time removes the Wine start-up, but the native-x86 figure is
  an *estimate* from TurboSpice's own Rosetta slow-down (see `CALIBRATION.json`); a real x86 PC
  would also have a different clock and memory system. The bracket is the honest answer; neither
  end is a measurement of LTspice on native hardware.
- The machine is shared with other jobs while the suite runs; the load average is recorded and
  printed. Timing repetitions (fastest of 3) reduce, but don't remove, that noise.
- Xyce is not included, and QSPICE is scored only, not part of the reference (see Engines).

## 9. Error vs runtime (Pareto)

The default-settings comparison answers "what does a user get without touching anything". It
can't tell a faster solver from a looser default: an engine that takes larger steps by default is
faster and less accurate at the same time. The Pareto evaluation takes the defaults out of the
comparison. Every engine is run on the same ladder of accuracy settings, each run gives a
(runtime, error) point, and engines are compared by **the time each needs to reach a given
error**, whatever settings it takes to get there.

Run it with `cargo run --release -p tspice-bench -- --pareto` (implemented in
`bench/runner/src/pareto.rs`; the ladder is `dialect::SWEEP`). It writes `docs/bench/PARETO.md`,
`PARETO.json` and `plots/pareto/*.png`, and replaces the section between the
`<!-- pareto:begin -->` / `<!-- pareto:end -->` markers of REPORT.md (the main report generator
re-inserts it from PARETO.json). Flags: `--pareto-reps N` (repeat timed runs under 2 s, keep the
fastest; default 3), `--pareto-lanes N` (cases run concurrently, at most 2), `--pareto-timeout S`
(per run, default 120 s), `--filter` (instead of the default subset), `--force all` (re-time the
ladder runs; the reference runs stay cached). Ladder runs are cached like every other run, except
that a cached timeout is retried on the next invocation (on the shared Wine oracles a timeout is
more often a stalled or overloaded bottle than the engine's own behaviour), so an interrupted
sweep resumes where it stopped.

### Settings ladder

Transient cases only: for AC, noise, DC and `.op` the tolerances only steer the Newton solve, so
there is no error-vs-time trade-off to measure. 17 settings per engine:

| ladder | settings | left at the default |
|---|---|---|
| default | the engine's defaults (the same netlist as the main benchmark) | everything |
| reltol | `reltol` = 1e-2, 3e-3, 3e-4, 1e-4, 3e-5, 1e-5, 1e-6; below 1e-3, `vntol` is scaled with it (`vntol` = 1e-6 V x reltol / 1e-3, the ratio of the `tight` reference mode) | step control |
| maxstep | max step = span/N, N = 100, 300, 1k, 3k, 10k, 30k (the 4th `.tran` argument; the print step is lowered to the cap if it is larger) | tolerances |
| both | (reltol 1e-4, span/3k), (1e-5, span/10k), (1e-6, span/30k) | - |

All four engines default to `reltol=1e-3`, so the default point sits in the reltol ladder between
3e-3 and 3e-4. `abstol`, `chgtol`, `trtol` and the integration method are not changed (`abstol`
for the reason given in section 3). A step cap larger than the engine's own default cap loosens
the engine (ngspice caps the step at the print step by default; an explicit span/100 overrides
that). Those points are kept: loosening is a legitimate way to move along the curve. The same
adapter as in the main benchmark is applied (section 2), so all engines simulate the same circuit.

### Error and reference

The error of each point is the main benchmark's primary metric (section 5: waveform NRMSE at the
engine's own points, feature error, or the worse of both) against the main benchmark's reference
(section 4): the analytic solution, or the leave-one-out consensus of the other engines'
converged reference runs (TurboSpice, LTspice and ngspice `tight`/`tight2`/`capped`; QSPICE gets
none, as in the main benchmark). Unlike the main benchmark there is no "(incl. self)" fallback: an
engine without an independent reference on a case is not scored there.

A reference resolves errors only down to its own accuracy. Each engine's curve on a case has a
**floor**: 1e-7 for analytic references, else the Richardson distance between the reference
engine's `tight` and `tight2` runs (about 3x the reference's own error; tol/3 when that distance
is unknown). Errors below the floor are clamped to it, and an error target below the floor is not
evaluated for that engine on that case (`n/a`).

### Robust error and the front

A loose setting can land close to the reference by luck (a feature error that changes sign as the
step shrinks, for example). A user can't know in advance that a setting was lucky, so a point's
**robust error** is the worst error of that point and of every *tighter* point of the same ladder
that ran successfully. (Failed tighter points, such as time-step aborts at `reltol=1e-6`, are
ignored rather than counted against the looser ones.) The engine's **front** is the set of points
not dominated in (time, robust error), and

> T_E(X) = the shortest time of any point of engine E whose robust error is <= X.

The per-case plots show every point's own error (hollow markers), the front of robust errors
(filled markers, joined as a staircase: the best error reachable within a time budget) and the
default setting (large marker).

### Timing

Times are defined as in section 1: process wall time for TurboSpice and ngspice, the engine's own
"Total elapsed time" for LTspice and QSPICE, with the native-x86 estimate (the Wine engine's time
divided by the emulation factor) next to the as-run ratio. The ladder runs are made case by case,
at most two cases at a time ("lanes", so at most two Wine runs at once); inside a lane one run at
a time, setting by setting and engine by engine, so the engines see about the same load. Runs
under 2 s are repeated (`--pareto-reps`, default 3) and the fastest is kept. The load average at
the start of every run is recorded and its median is printed.

**Anchoring.** The ladder multiplies the number of timed runs by 17, so it can't wait for a quiet
machine the way the single default-run pass can, and machine load inflates the engines unevenly
(the Wine engines' elapsed time is wall time inside a process tree that competes for cores with
everything else). The default-settings ladder point runs exactly the netlist of the main report's
timed default run, so each engine's ladder times on a case are scaled by

> anchor = (main report's default-run time) / (default-setting time in the ladder run).

The anchored time of a setting is then the engine's quiet-machine default time times that
setting's cost *relative to the default*, which is measured within one engine, on one case,
minutes apart, and is far less sensitive to load than a comparison across engines. The headline
ratios use anchored times (cases where either engine has no successful default run in REPORT.json
are left out); the as-measured ratio is reported next to them, and PARETO.md has a load check
table with each engine's inflation (ladder default time / main-report default time). Anchoring
assumes that the load inflates an engine's runs on one case by the same factor at every setting;
for very short runs dominated by a fixed floor (LTspice's tens of milliseconds) that is only
approximately true.

### Comparison and aggregates

For each other engine O and target X in {1%, 0.1%, 0.01%, 0.001%}, over the cases where both
engines were scored and X is above both floors (a case is left out, and counted separately, when an
engine that didn't reach X had a timed-out ladder point: the timeout may have hidden the setting
that reaches X):

- how many cases both engines reached, only TurboSpice, only O, or neither (within the ladder);
- the geometric mean of T_TurboSpice(X) / T_O(X) over the cases both reached (< 1 = TurboSpice
  faster), the same over the *heavy* cases (the slower of the two needed >= 0.1 s), and the
  number of cases TurboSpice reached first.

Two aggregate plots: the time ratio as a function of the target (17 targets from 10% to 0.001%,
shown where at least 3 cases were reached by both), and an aggregate front: per engine and
setting, the geometric mean over the cases scored on every engine of the run time (divided by
TurboSpice's default-settings time on the same case) and of the clamped error. A setting is shown
only if it succeeded on all of those cases.

### Subset

The full set has 110 transient cases, the ladder multiplies the runs by 17 per engine, and every
Wine run carries about a second of start-up. The evaluation therefore uses a representative
subset (`pareto::SUBSET`, 23 cases, 1564 ladder runs):

- 7 analytic cases: RC ladder, series RLC at Q = 2 and 20, a 100-period LC tank, a 5th-order
  Chebyshev LC ladder, Sallen-Key, two-time-constant stiff RC;
- 3 more stiff cases: the 1000-section RC line, the 32x32 RC mesh and a BJT Schmitt trigger;
- 4 analog circuits: class-AB and JFET followers, a macromodel opamp, a Colpitts oscillator;
- 4 digital ones: BSIM4 inverter chain and ring, level-1 and MESFET rings;
- 5 power ones: ideal-switch boost and inverting buck-boost, Cuk, Dickson pump, diode bridge.

The cases cover every category, include exact answers where they exist, run on all four engines
(no A-devices or LTspice-only models) and keep the tightest ladder points within seconds. Cases
that use LTspice-only features are covered only by the default-settings benchmark.

### Limitations

- The ladder is discrete. T_E(X) is the time of the cheapest *tried* setting that reaches X, so an
  engine whose best setting for X falls between two rungs is charged for the next rung.
- Robust errors make the comparison conservative for every engine alike: a front can only move up
  compared with the raw points.
- The Wine engines' elapsed times carry the most load noise. On small cases their elapsed-time
  floor (several tens of milliseconds) dominates, and the heavy-case column is the better speed
  measure.
- With a consensus reference, errors near the floor are as uncertain as the reference. The 0.001%
  target is mostly evaluated on the analytic cases.
