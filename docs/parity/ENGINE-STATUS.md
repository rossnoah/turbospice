# Engine parity status

Measured 2026-10-08 on `main` after merging wf_1f3dd872-1c2-1..6 (models: BSIM1/2, BSIMSOI,
EKV, HiSIM_HV, Mextram; A-device Trise/Tfall; library Discretes/ICs/Passives; KiCad import) and
wf_5359824f-a68-1..6 (with the coverage sweep goldens from a68-4..6), with a release build
(`target/release/tspice`). LTspice 26.1.1 (headless, via `re/scripts/ltspice-run`) is the
oracle.

## Summary

| Measure | Result |
|---|---|
| Conformance harness, core suite | 388 tests: **384 pass, 4 known-diff, 0 fail**, 0 error |
| Conformance harness, everything | 1,415 tests: 1,208 pass, 158 known-diff, 36 fail, 1 error, 12 skipped (`conformance/REPORT.md`). All 36 failures are library datasheet circuits; the error and the skips are coverage cases |
| Coverage sweep (`coverage/`, 796 cases) | **629 pass (79.0%)**: elements 69/93, models 434/548, directives 126/155. No crash. Details in `docs/parity/COVERAGE.md` |
| Library test circuits (231) | **231 / 231 run** with tspice; 195 match the LTspice goldens |
| Educational examples (all 82 top-level `.asc`) | **80 / 82 run** (97.6%). The two failures also fail in LTspice: `Royer` (binary model) and `wavein` (`ring.wav` is not shipped) |
| Applications examples (60 chosen at random, seed 20261007) | **16 / 60 run** (26.7%). All 44 failures use ADI binary models, which only LTspice can run |
| Applications, not counting binary-model circuits | **16 / 16 run** |
| All 142 examples | 96 run (67.6%). Not counting binary models: 96 / 97 (99.0%); the one left is `wavein` |
| Oracle comparisons (11 circuits that ran) | **11 / 11 agree** on the key waveform or `.meas` |
| Performance (7 long runs, see below) | tspice faster than LTspice on 7 of 7; transient point counts within 11% of LTspice's |

How the examples were run: each `.asc` was copied alone into a temp folder and run with
`tspice run --no-store --timeout 180 --ltspice-lib re/extract/lib/lib`, 6 at a time. Exit code 0
counts as success. The Applications sample is
`random.Random(20261007).sample(sorted(glob("Applications/*.asc")), 60)`. The harness was run as
`target/release/tspice-conformance --report conformance/REPORT.md --no-fail`.

Changes against the previous measurement (375 tests, 371 pass, 4 known-diff):

- The harness now also runs `coverage/` (796 cases, from a68-4/5/6), `library/` (231 datasheet
  circuits from the Discretes, ICs and Passives-and-misc library work) and `kicad/` (2).
  The core suite grew from 375 to 388 tests (`mos` +3, `switches` +2, `timestep` +5,
  `vdmos` +1, `kicad` +2) and every new core test passes.
- The four core known differences are unchanged: `diode/extras_tran`, `ekv/ac_clm`,
  `ltra/ltra_rc` and `vbic/qco_tran`.
- Examples: unchanged (80/82, 16/60). The 44 Applications failures are all binary models.
- Oracle comparisons: LT1761-3 is closer (max 0.08% of span, was 0.19%), LT3007-2.5 too
  (0.41%, was 2.7%), and the NE555 period is within 6 ppm (was 9 ppm).

## Conformance

The four core known differences are each an LTspice numerical artifact or an LTspice model
inconsistency: `diode/extras_tran` (LTspice's stored-charge recovery rings), `ltra/ltra_rc`
(LTspice diverges on RC LTRA lines), `vbic/qco_tran` (LTspice's transient steady state depends
on the time step when Qco > 0) and `ekv/ac_clm` (LTspice's gm/gmb with LAMBDA > 0 are not the
derivatives of its DC current). The reasons are in `conformance/REPORT.md` and
`re/docs/spec/answers.md`.

The 36 failing `library/` circuits are datasheet test circuits whose `.meas` results differ
from LTspice by more than the harness tolerance: diode trr (1N4148/1N914 12%, 1N400x up to
3.4%), BJT storage time (0.13-0.45%), zener leakage near breakdown (0.14-0.31%), VDMOS sub-nA
currents (0.11-0.7%), IRGB4062 gate charge and `FILM_1U_63V` (capacitor `Lser` ignored in
`.ac`). They are listed with their causes in `docs/parity/COVERAGE.md`.

The coverage error is `coverage/models/mextram/mextram_dcauto1` (the operating point does not
converge); the 12 skipped coverage cases are netlists tspice refuses where LTspice runs them
(CPL P element, instance string values, LNPN/LPNP and NVDMOS/PVDMOS model types, three
expression forms, a PWL REPEAT from 0, HiSIM-HV CONQS=1).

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
| Educational/NE555 | `.tran 30m` | `V(3)` rising edges at 7 V | 36 edges in both. Mean period 707.626 µs vs 707.622 µs (6 ppm). The last edge is 0.16 µs late |
| Educational/TwoTau | `.tran` | `V(c)` | max error 0.12% of span, rms 0.07%. Final value −0.67166 vs −0.67037 |
| Educational/IGBT | nested `.dc` | `Ic(Z1)` | max error 2.3e-5 of span |
| Applications/ADA4627 | `.tran` | `V(out)` | max error 0.024% of span, rms 0.01%; 1,477 points vs 1,474 |
| Applications/LT1761-3 | `.tran` | `V(out)` | max error 0.08% of span, rms 0.009%, final value equal; 1,109 points vs 1,115 |

## Performance

Each circuit was run alone, LTspice first, then tspice. LTspice times are its own "Total elapsed
time"; tspice times are wall-clock for `tspice run` (parse, netlist and write included). **The
machine was very heavily loaded during these runs** (load average 110–170; three hung LTspice
processes from earlier library oracle runs were each using a full core), so both columns are
inflated, LTspice's much more than tspice's (Electrometer took 133 s in LTspice at load 30–40
and 549 s here). Compare the agreement and the point counts; treat the times as an upper bound.

| Example | tspice points | LTspice points | tspice | LTspice | Agreement |
|---|---:|---:|---:|---:|---|
| LT3007-2.5 | 1,125 | 1,253 | 0.08 s | 0.80 s | V(out) max error 0.41% of span, rms 0.05% |
| LT1761-3 | 1,109 | 1,115 | 0.08 s | 0.59 s | V(out) max 0.08%, rms 0.009% |
| ADG5248F | 16,141 | 16,985 | 2.4 s | 25.0 s | median node rms 0.04% |
| MC1648 | 226,265 | 223,412 | 24.3 s | 89.9 s | V(out) period 28.7213 ns vs 28.7242 ns (0.01%) |
| Electrometer | 793,714 | 818,788 | 118 s | 549 s | V(out) max 0.04%, rms 0.01% |
| P2 | 220,240 | 218,459 | 53.7 s | 220.8 s | period 203.148 ns vs 203.167 ns (0.009%) |
| IGBT (Educational, `.dc`) | 125,005 | 125,005 | 7.6 s | 62.0 s | Ic max 2.3e-5 of span |

The IGBT `.dc` sweep was the one case where tspice was slower in the previous (less loaded)
measurement (3.1 s vs 1.9 s); under this load it is faster, so that ranking needs an unloaded
re-run before it is trusted.

## Missing features and open work, by priority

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
4. Coverage sweep mismatches (`docs/parity/COVERAGE.md`, measured before the power-devices
   workstream): first the error-vs-ok cases (Mextram operating point in `mextram_dcauto1`,
   LNPN/LPNP, CPL, three expression forms, PWL REPEAT from 0), then the wrong-result groups
   (junction gmin leakage, `.meas` trig in degrees and `table()`). Switch event location: a
   hysteretic SW lands exactly on its trip point and toggles one 1 ns step later, where LTspice
   steps slightly past it (`sw_tran_vh`, `s_switch`, `sw_tran_lser`). Library-reported:
   A-device unconnected pins netlisted as `0` instead of com, no Ö (odev) element, and `.meas`
   values at the noise floor (VDMOS and zener sub-nA currents that LTspice reports quantized,
   1N4001-6 trr inside the post-snap ringing of both simulators).

   Done in the power-devices workstream (wf_004c347c-8c4-3): VDMOS pchannel/NVDMOS/PVDMOS/l/w/m,
   CSW `ion`/`ioff`, SW level-2 `epsilon`, diode level 2, `Vp`, idealized diode, instance
   n/rpar/mfactor, R/C instance tc and string values, capacitor `Lser`/`RLshunt` and `vc1`/`vc2`,
   resistor flicker noise, IGBT noise and internal vectors; then Q= capacitors scaled by `m`,
   `mfactor`/`mfact` as `m` (last given wins), SW/CSW at exactly Vt in `.dc` (extrapolated first
   iteration), no integration restart at a reverse-recovery snap-off (library 1N4148/1N914 trr
   1.4% -> 0.14%, 1N4007 passes), and LTspice's floating-node rules (gfloat at one node per
   DC-isolated group, limited to gmin, not in `.ac`; capacitor leakage `min(gfarad, gmin)·C`).
5. EKV small signal with `LAMBDA > 0` and velocity saturation: LTspice's gm/gmb are not the
   derivatives of its DC current (`ekv/ac_clm` known-diff; the EKV noise gain inherits it, 2e-3).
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
