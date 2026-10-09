# Engine parity status

Measured 2026-10-08 on `main` after merging wf_004c347c-8c4-1..6 (front end, MOS/JFET/MESFET,
power devices, BJT/EKV/HiSIM-HV/CPL/options, library fixes, transient accuracy), with a release
build (`target/release/tspice`). LTspice 26.1.1 (headless, via `re/scripts/ltspice-run`) is the
oracle.

## Summary

| Measure | Result |
|---|---|
| Conformance harness, core suite | 407 tests: **404 pass, 3 known-diff, 0 fail**, 0 error (was 388: 384 pass, 4 known-diff) |
| Conformance harness, everything | 1,558 tests: **1,511 pass, 47 known-diff, 0 fail, 0 error, 0 skipped** after the library-2 fix round (A-device Trise inertial delay fixed, so `behavioral/adev_trise_inertial` passes; long 74LVC1G04 chains solve their operating point; 3 library circuits added: `74LVC1G04_chain`, `glitch_LVC_6N137`, `glitch_DRV5023`). After library-2: 1,555 tests, 1,507 pass, 48 known-diff. Before library-2: 1,440 tests, 1,401 pass, 39 known-diff |
| Coverage sweep (`coverage/`, 802 cases) | **766 pass (95.5%)**, was 629 of 796 (79.0%): elements 89/93, models 522/551, directives 155/158. No crash, no error-vs-ok left. Details in `docs/parity/COVERAGE.md` |
| Library test circuits (344) | **344 / 344 run** with tspice; **337 match the LTspice goldens**, 7 known-diff (library-2 parts; B-source current convergence and VDMOS capacitance ramps) |
| Educational examples (all 82 top-level `.asc`) | **80 / 82 run** (97.6%). The two failures also fail in LTspice: `Royer` (binary model) and `wavein` (`ring.wav` is not shipped) |
| Applications examples (60 chosen at random, seed 20261007) | **16 / 60 run** (26.7%). All 44 failures use ADI binary models, which only LTspice can run |
| Applications, not counting binary-model circuits | **16 / 16 run** |
| All 142 examples | 96 run (67.6%). Not counting binary models: 96 / 97 (99.0%); the one left is `wavein` |
| Oracle comparisons (11 circuits that ran) | **11 / 11 agree** on the key waveform or `.meas` |
| Performance (7 long runs, see below) | Machine lightly loaded this time (load average 6-15). tspice faster than LTspice on 5 of 7; slower on MC1648 (7.3 s vs 4.2 s) and the IGBT `.dc` sweep (1.26 s vs 0.80 s). Transient point counts within 10% of LTspice's |

How the examples were run: each `.asc` was copied alone into a temp folder and run with
`tspice run --no-store --timeout 180 --ltspice-lib re/extract/lib/lib`, 6 at a time. Exit code 0
counts as success. The Applications sample is
`random.Random(20261007).sample(sorted(glob("Applications/*.asc")), 60)`. The harness was run as
`target/release/tspice-conformance --report conformance/REPORT.md --no-fail`.

Changes against the previous measurement (1,415 tests, 1,208 pass):

- 168 tests changed to pass and none got worse. 25 tests are new (19 conformance circuits with
  oracle goldens from the 8c4 branches, six coverage cases); all pass.
- The 36 `library/` failures, the coverage error (`mextram_dcauto1`) and the 12 skipped
  coverage cases are gone (CPL P element, instance string values, LNPN/LPNP and NVDMOS/PVDMOS,
  `{'expr'}`, `E table={...}`, `.tf` `#` names in `.meas`, PWL REPEAT from 0, HiSIM-HV CONQS=1).
- Core known differences: `ekv/ac_clm` now passes (EKV small signal fitted to LTspice). The three
  left are LTspice artefacts: `diode/extras_tran`, `ltra/ltra_rc`, `vbic/qco_tran`.
- Examples: unchanged (80/82, 16/60). The 44 Applications failures are all binary models.
- Oracle comparisons: NE555 period within 3.6 ppm (was 6 ppm); LT1761-3 max 0.17% of span (was
  0.08%; rms 0.011%). LT3007-2.5 regressed, see Performance.
- Found while merging: the six branches had implemented several features twice (`.machine`,
  capacitor `Lser`, diode `n=`/`rpar=`, `topologycheck=0`, JFET impact ionisation, `t_abs`). The
  merge keeps one implementation of each; every test that passed on any branch passes on `main`
  except `coverage/models/diode/diode_tran_tt` (see COVERAGE.md, #13). `.machine` inside a
  `.subckt` (LTspice accepts it and runs it per instance) was rejected after the merge and is
  restored.

## Conformance

The three core known differences are each an LTspice numerical artifact:
`diode/extras_tran` (LTspice's stored-charge recovery rings), `ltra/ltra_rc` (LTspice diverges
on RC LTRA lines) and `vbic/qco_tran` (LTspice's transient steady state depends on the time step
when Qco > 0). The reasons are in `conformance/REPORT.md` and `re/docs/spec/answers.md`.

The 36 coverage known differences are listed and grouped in `docs/parity/COVERAGE.md`: 16
wrong-result (four of them LTspice artefacts or a bistable circuit), 1 unsupported (BSIM3
`nqsmod`/`acnqsmod`), 19 small-diff.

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
| Educational/NE555 | `.tran 30m` | `V(3)` rising edges at 7 V | 36 edges in both. Mean period 707.624 µs vs 707.622 µs (3.6 ppm). The last edge is 0.09 µs late |
| Educational/TwoTau | `.tran` | `V(c)` | max error 0.12% of span, rms 0.07%. Final value −0.67166 vs −0.67037 |
| Educational/IGBT | nested `.dc` | `Ic(Z1)` | max error 2.3e-5 of span |
| Applications/ADA4627 | `.tran` | `V(out)` | max error 0.023% of span, rms 0.011%; 1,456 points vs 1,474 |
| Applications/LT1761-3 | `.tran` | `V(out)` | max error 0.17% of span, rms 0.011%, final value equal; 1,110 points vs 1,115 |

## Performance

Each circuit was run alone, LTspice first, then tspice. LTspice times are its own "Total elapsed
time"; tspice times are wall-clock for `tspice run` (parse, netlist and write included). The
machine was lightly loaded (load average 6-15; the previous measurement ran at 110-170, which
inflated LTspice's times far more than tspice's, so the old speed-ups do not hold). Where two
tspice times are given, the circuit was run twice.

These tspice times predate the performance workstream of 2026-10-08
([docs/bench/PERF.md](../bench/PERF.md)), which left every output
byte-identical and cut the instructions executed on MC1648 by 14%, on P2 by
20%, on Electrometer by 18% and on Pierce by 24%. The IGBT `.dc` sweep is
unchanged (its time is in the model's inner solves).

| Example | tspice points | LTspice points | tspice | LTspice | Agreement |
|---|---:|---:|---:|---:|---|
| LT3007-2.5 | 1,133 | 1,253 | 0.05 s | 0.08 s | The start-up edge of V(out) is 34 µs late (crosses 1.25 V at 180.3567 ms, LTspice 180.3222 ms), so the interpolated error peaks at 41% of span on the edge (rms 4.4%). Before the 8c4-6 merge it was 0.2 µs (0.41% max): the B-source transition location causes it (`TSPICE_NO_TRANSITION=1` restores it). See engine-todo |
| LT1761-3 | 1,110 | 1,115 | 0.05 s | 0.08 s | V(out) max 0.17%, rms 0.011% |
| ADG5248F | 16,277 | 16,985 | 0.55 s | 1.19 s | median node rms 0.035% |
| MC1648 | 237,393 | 223,412 | 7.3 / 7.8 s | 4.2 s | V(out) period 28.816 ns vs 28.814 ns (0.007%) |
| Electrometer | 793,747 | 818,788 | 22.7 / 23.0 s | 24.2 s | V(out) max 0.039%, rms 0.013% |
| P2 | 221,709 | 218,459 | 11.2 / 8.4 s | 10.8 s | V(n010) period 209.93 ns vs 209.92 ns (0.006%) |
| IGBT (Educational, `.dc`) | 125,005 | 125,005 | 1.27 / 1.26 s | 0.80 s | Ic max 2.3e-5 of span |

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
4. Coverage sweep mismatches (`docs/parity/COVERAGE.md`, 36 left): MOS2/MOS3/MOS6 Meyer
   transients on multi-device benches, BSIM3 `nlev` flicker noise, the `rand()` generator, one
   parameter group each of the B3SOI/BSIM1 sweeps, then small-diffs: switch and A-device event
   timing, `.machine` rule crossing, IGBT off-state leakage and capacitances. Library-reported:
   A-device unconnected pins netlisted as `0` instead of com, no Ö (odev) element.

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
