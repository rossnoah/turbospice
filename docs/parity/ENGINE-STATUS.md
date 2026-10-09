# Engine parity status

Measured 2026-10-09 on `main` after merging wf_bf86a224-06d-1..4 (`.digital` event-driven
logic kernel, coverage tail, performance, library-2), with a release
build (`target/release/tspice`). LTspice 26.1.1 (headless, via `re/scripts/ltspice-run`) is the
oracle.

## Summary

| Measure | Result |
|---|---|
| Conformance harness, core suite | 412 tests: **408 pass, 4 known-diff, 0 fail**, 0 error (was 407: 404 pass, 3 known-diff). The new known-diff is `behavioral/bsrc_noise_sense_only` (LTspice drops the noise of a resistor that only B-sources read; library-2) |
| Conformance harness, everything | 1,569 tests: **1,534 pass, 35 known-diff, 0 fail** (coverage-tail branch, 2026-10-09; was 1,568: 1,526 pass, 42 known-diff). On a machine at load average 150 the three `library/Generic{Buck,Boost,BuckBoost}` cases (10-50 s each) hit the harness's 60 s timeout, with main's binary as well |
| Coverage sweep (`coverage/`, 809 cases) | **778 pass (96.2%)**, was 766 of 802 (95.5%): elements 92/95, models 525/552, directives 161/162. No crash, no error-vs-ok left. Details in `docs/parity/COVERAGE.md` |
| Library test circuits (347) | **347 / 347 run** with tspice; **347 match the LTspice goldens** (coverage-tail: B-source current convergence test; VDMOS capacitance-ramp currents averaged). Was 340, 7 known-diff |
| Educational examples (all 82 top-level `.asc`) | **80 / 82 run** (97.6%). The two failures also fail in LTspice: `Royer` (binary model) and `wavein` (`ring.wav` is not shipped) |
| Applications examples (60 chosen at random, seed 20261007) | **16 / 60 run** (26.7%). All 44 failures use ADI binary models, which only LTspice can run |
| Applications, not counting binary-model circuits | **16 / 16 run** |
| All 142 examples | 96 run (67.6%). Not counting binary models: 96 / 97 (99.0%); the one left is `wavein` |
| Oracle comparisons (11 circuits that ran) | **11 / 11 agree** on the key waveform or `.meas` (re-run 2026-10-09) |
| Benchmark (`docs/bench/REPORT.md`, 191 cases, re-run 2026-10-09 at load 4) | Accuracy better than LTspice (W/T/L 23/152/6, was 19/151/10), ngspice (51/95/12) and QSPICE (32/116/7). Speed, geometric mean time ratio: 0.10 of LTspice as run (0.15 native x86 estimate), 0.56 of ngspice, 0.09 of QSPICE. Failures: tspice 2 (`buck_adev_loop` operating point, as before; `bridge_tiny_rs_1u` timeout, the stall in engine-todo), LTspice 0 (its two `ldo_*` failures of the previous run did not recur) |
| Performance (7 long runs, see below) | Load average 3-5. tspice faster than LTspice on 5 of 7; slower on MC1648 (6.1 s vs 3.5 s) and the IGBT `.dc` sweep (1.23 s vs 0.46 s). Transient point counts within 10% of LTspice's |

How the examples were run: each `.asc` was copied alone into a temp folder and run with
`tspice run --no-store --timeout 180 --ltspice-lib re/extract/lib/lib`, 6 at a time. Exit code 0
counts as success. The Applications sample is
`random.Random(20261007).sample(sorted(glob("Applications/*.asc")), 60)`. The harness was run as
`target/release/tspice-conformance --report conformance/REPORT.md --no-fail`.

Changes against the previous measurement (2026-10-08, 1,440 tests, 1,401 pass, 39 known-diff):

- 128 tests are new, all from the merged branches: 116 library-2 circuits (340 of the 347
  library circuits pass; the 7 known differences are engine differences listed in
  `docs/parity/engine-todo.md`), 7 coverage cases (all pass) and 5 core tests
  (`behavioral/adev_trise_inertial`, three `timestep/pwl_corner_after_pulse*` cases, all pass;
  `behavioral/bsrc_noise_sense_only`, a known difference).
- Five known differences now pass (coverage tail): `a_misc_digital`, `machine_counter`,
  `machine_state_out`, `bsim3_noise_nlev`, `bsim3_dc10`. No test got worse.
- New: `.digital` blocks, a TurboSpice extension (event-driven 4-state logic with A/D and D/A
  bridges; `docs/spec/digital.md`). Not an LTspice feature, so it has no oracle tests; it is
  tested in `crates/tspice-sim/tests/digital.rs`.
- Performance workstream: outputs byte-identical, 15-25% fewer instructions on the long runs
  (`docs/bench/PERF.md`); the `tspice-perf` counters moved with the coverage-tail changes
  (LTspice's single-precision first step, the PULSE-corner restart) and the baseline was
  re-recorded.
- Examples: unchanged (80/82, 16/60). Oracle comparisons: unchanged within the measurement
  except NE555 (period 6.5 ppm against 3.6 ppm, the last of 36 edges 0.16 µs late against
  0.09 µs) and ADA4627 (1,493 points against 1,456; error unchanged).

Earlier (2026-10-08, 8c4 merges, against 1,415 tests and 1,208 pass): 168 tests changed to
pass; the 36 `library/` failures, the coverage error and the 12 skipped coverage cases went;
`ekv/ac_clm` passes. The six 8c4 branches had implemented several features twice; the merge
kept one implementation of each.

## Conformance

Three of the four core known differences are LTspice numerical artifacts:
`diode/extras_tran` (LTspice's stored-charge recovery rings), `ltra/ltra_rc` (LTspice diverges
on RC LTRA lines) and `vbic/qco_tran` (LTspice's transient steady state depends on the time step
when Qco > 0). The fourth, `behavioral/bsrc_noise_sense_only`, is LTspice leaving out the
thermal noise of a resistor whose node only B-source expressions read. The reasons are in
`conformance/REPORT.md` and `re/docs/spec/answers.md`. The seven library known differences
of the library-2 merge are fixed: `LM4040-*` by a B-source current convergence test (engine),
`BSS123`, `EPC2001C`, `C3M0065090D`, `C3M0280090D` by averaging the capacitance-ramp currents
(both engines ring alike on them; `docs/parity/engine-todo.md`).

The 31 coverage known differences are listed and grouped in `docs/parity/COVERAGE.md`: 15
wrong-result (six of them LTspice artefacts, round-off or a bistable circuit), 2 unsupported
(BSIM3 `nqsmod`/`acnqsmod`, BSIM2 small-signal terms beyond the charge model), 15 small-diff
(four of them unconverged LTspice sweep points, checked with LTspice `.op` runs).

## Failure groups (46 of 142 runs)

| # | Cause | Count | Examples | Fixable? |
|---|---|---|---|---|
| 1 | **ADI binary model.** `.lib X.sub` is a `<Binary File>` model, so the subcircuit is unknown | 45 (44 Applications + Educational `Royer`) | AD4022, ADG633, LT1720, LTC3444, LTM4624, MAX6037_ADJ, Royer (LT1184F), ... | No. The clean-room rule says never decrypt vendor-encrypted models. tspice reports the error clearly |
| 2 | **Data file not shipped.** `wavefile=.\ring.wav` | 1 (Educational `wavein`) | | No. LTspice fails the same way |

`LT1786F` also needs `SMBus.vector` next to the schematic (the sweep copies only the `.asc`);
with it, it stops on its binary model, so it is counted in group 1.

## Oracle comparisons

Each `.asc` was also run directly in LTspice, which netlists it itself and uses its own library. The
tspice `.raw` was then read, interpolated onto the LTspice axis (or compared point by point for
`.op` and `.dc`), and compared on the signal listed. All 11 have the same vector names, in the
same order, as LTspice, except the four IGBT internal vectors.

| Example | Analysis | Signal / measurement | Result |
|---|---|---|---|
| Educational/MeasureBW | `.ac` + `.meas` | `bw` | 81931.6681 vs LTspice 81931.6687 (7e-9 relative). `MAX(mag(V(out)))` 43.276179 vs 43.276181 dB. Waveform max error 1.8e-6 dB |
| Educational/noise | `.noise` + `.meas` | `INTEG(V(onoise))` | 2.8329906e-5 vs 2.8329910e-5. `V(onoise)` max relative error 2.2e-7 |
| Educational/2ndOrderLowpass | `.ac` | `V(2)` | max error 1.2e-13 dB |
| Educational/BandGaps | `.dc temp` | `V(a)..V(d)` | max relative error 7.2e-7 (float32 precision) |
| Educational/curvetrace | nested `.dc V1 ... I1 ...` | `Ic(Q1)` | max relative error 2.3e-7 |
| Educational/DCopPnt | `.op` | every node and current | max relative error 1.6e-6 |
| Educational/NE555 | `.tran 30m` | `V(3)` rising edges at 7 V | 36 edges in both. Mean period 707.626 µs vs 707.622 µs (6.5 ppm). The last edge is 0.16 µs late |
| Educational/TwoTau | `.tran` | `V(c)` | max error 0.12% of span, rms 0.07%. Final value −0.67166 vs −0.67037 |
| Educational/IGBT | nested `.dc` | `Ic(Z1)` | max error 2.3e-5 of span |
| Applications/ADA4627 | `.tran` | `V(out)` | max error 0.023% of span, rms 0.010%; 1,493 points vs 1,474 |
| Applications/LT1761-3 | `.tran` | `V(out)` | max error 0.17% of span, rms 0.011%, final value equal; 1,110 points vs 1,115 |

## Performance

Each circuit was run alone, LTspice first, then tspice (2026-10-09, after the 06d merges, so
with the performance workstream's changes). LTspice times are its own "Total elapsed time";
tspice times are wall-clock for `tspice run` (parse, netlist and write included), run twice.
The load average was 3-5 (LTspice's times move a lot with the load: the IGBT sweep took 0.80 s
at load 6-15 and 0.46 s now; MC1648 4.2 s and 3.5 s). MC1648 and P2 save a compressed
waveform with only a few points per oscillation, so their periods are the median spacing of
the rising mid-level crossings in the second half of the run (the previous table used
another estimate; the two are not comparable).

| Example | tspice points | LTspice points | tspice | LTspice | Agreement |
|---|---:|---:|---:|---:|---|
| LT3007-2.5 | 1,133 | 1,253 | 0.04 / 0.03 s | 0.08 s | The start-up edge of V(out) is 30 µs late (crosses 1.25 V at 180.3576 ms, LTspice 180.3274 ms), so the interpolated error peaks at 41% of span on the edge (rms 4.4%). Before the 8c4-6 merge it was 0.2 µs (0.41% max): the B-source transition location causes it (`TSPICE_NO_TRANSITION=1` restores it). See engine-todo |
| LT1761-3 | 1,110 | 1,115 | 0.02 / 0.02 s | 0.08 s | V(out) max 0.17%, rms 0.011% |
| ADG5248F | 16,292 | 16,985 | 0.47 / 0.48 s | 1.00 s | median node rms 0.035% |
| MC1648 | 238,889 | 223,412 | 6.1 / 6.2 s | 3.5 s | V(out) median period 28.802 ns vs 28.807 ns (0.02%) |
| Electrometer | 793,738 | 818,788 | 17.5 / 18.1 s | 19.2 s | V(out) max 0.039%, rms 0.013% |
| P2 | 221,840 | 218,459 | 7.1 / 7.1 s | 8.2 s | V(n010) median period 203.07 ns vs 203.09 ns (0.01%) |
| IGBT (Educational, `.dc`) | 125,005 | 125,005 | 1.24 / 1.23 s | 0.46 s | Ic max 2.3e-5 of span |

## Missing features and open work, by priority

0. Regressions found while merging (see `docs/parity/engine-todo.md`): the B-source transition
   location (8c4-6) moves the LT3007-2.5 start-up edge 34 µs late against LTspice (0.2 µs
   without it); the backward-Euler restart on diode charge-current ringing (8c4-5) makes
   `coverage/models/diode/diode_tran_tt` a known-diff again (it passed on 8c4-3).
1. IGBT internal vectors (`I(cdg:Z1)`, `Id/Ig/Is(m1:Z1)`): tspice writes them since the
   power-devices workstream (exact at the operating point and in `.ac`; in a transient LTspice's
   values ring from step to step, tspice's don't), and the `igbt/` tests check vector names again.
   Still open: the nA-level reverse leakage (`types_igbt`, about 1.1e-9 S in LTspice).
2. IGBT: off-state output and reverse capacitances (Coss/Crss within 10–20%; at 1 MHz and
   Vge = 0 LTspice's Crss falls as V^-0.36 from 10 to 100 V and exceeds the Hefner Cgd at 100 V,
   2.44e-11 against 2.03e-11 F; doubling Agd raises it only 1.55x and 4x Nb only 1.75x, where
   the Hefner Cgd gives 2x for both, so part of LTspice's Crss does not scale with Agd), the gate-off
   leakage near open-base breakdown, and on-state trapezoidal ringing in the inductive chopper
   (about ±0.1% of Ic with tspice, less with LTspice; it grew with the quadratic predictor).
   Also the `.dc` sweep speed (see performance).
3. Time grid around A-device clock edges (seen with `.tran steady`, ststclocks=20): tspice puts a
   point at the BUF threshold crossing inside a 10 ns PULSE edge and restarts at a ~10 ns step;
   LTspice steps edge-end to edge-end (first step 160 ns, then doubling). Steady state is detected
   on the same cycle, but the reported time is half a rise time earlier and the kept cycles have
   441 points against 281.
4. Coverage sweep mismatches (`docs/parity/COVERAGE.md`, 31 left): MOS2/MOS3/MOS6 Meyer
   transients on multi-device benches (Newton stopping point, engine-todo), the `rand()`
   generator, BSIM2 small-signal terms, then small-diffs: switch and A-device event timing,
   IGBT off-state leakage and capacitances. The `bridge_tiny_rs_1u` bench stall (engine-todo).
   No Ö (odev) element (no spec documents it). Fixed in coverage-tail: the library-2 known
   differences and A-device unconnected pins netlisted as com.

   Done in the 8c4 workstreams: front end (string values, `{'expr'}`, `E table=`, PWL REPEAT
   from 0, EXP/PULSE defaults, `.meas` trig in degrees and `table()`, Boolean threshold,
   lexical `.param` scope, directives in `.subckt`), devices (instance `m` gmin scaling, MOS
   noise/`nsub`/`lambda`/`tt`/`t_abs`, JFET ionisation, MESFET gate charge, VDMOS, diode level
   2/`vp`/idealized/`n`/`rpar`, CAP `vc1`/`vc2`, `Lser`, resistor flicker noise, CSW/SW, IGBT
   noise and gate-drain coupling, BJT `bvcbo`/`xcjc2`/`xcjs`/parasitic PNP, VBIC, EKV, HiSIM-HV,
   Mextram, CPL, TXL, LTRA), options (`gfarad`/`gfloat`/floating nodes, `topologycheck=0`,
   `cshunt`/`cshuntintern`, `thev_induc`), diode recovery (charge-current convergence test,
   restart only on ringing) and transient accuracy (comparator transition location, ripple
   extrema).
5. EKV small signal: LTspice's derivative of dV^2 is the true one divided by Vt (fitted to about
   2e-4 from the oracle), and `ekv/ac_clm` passes with it; the rule is a fit, not a derivation.
   BSIMSOI capMod=3 cross-instance Cgg growth and HiSIM_HV's bulk capacitance at high Vds are
   not reproduced (re/docs/spec/answers.md).
6. Out of scope: ADI binary or encrypted models (44 of the 60 circuits in the Applications sample,
   73%). tspice detects them and reports them clearly.

Done in the models workstream (wf_1f3dd872-1c2-2): MOSFET levels 4 and 5 (BSIM1, BSIM2; noiseless
like LTspice), 9 (BSIMSOI 3.2, with noise), 12/44/55 (EKV 2.6, with LTspice's SPICE-style noise),
73 (HiSIM_HV 1.2.1, with noise; its `.noise` vectors come after the resistors) and BJT 504/2
(Mextram 504.8); the A-device Trise/Tfall output stage (a slew-limited driver into 100 nF,
`behavioral/adev_trise_load`, `adev_trise_ac`); the stepped `.log` lines (a nested `.dc` lists
its outer sweep, `.step Vd=0.5 `; one-point analyses such as `.op` fold the first `.step`
dimension and list only the outer ones). The conformance harness then had 375 tests: 371 pass,
4 known-diff (the three above plus `ekv/ac_clm`), 0 fail. Sources and licences of the
translated models are acknowledged in `README.md` (and module headers).

Done since the last status: `bjt/pushpull_tran`; the LT3007-2.5 stall and excess time points;
the capacitor parallel count `xN` (capacitors only; R and L reject it on the oracle); the IGBT Z
element; `Ix(u1:pin)` names for `X§` instances, pin-name aliases and `.save Ix(...)` patterns; no
`L:flux` vector in `.ac` raws.
