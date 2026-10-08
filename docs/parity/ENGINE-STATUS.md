# Engine parity status

Measured 2026-10-07 on `main` after the 13-branch merge (ea4-2..7, fd9-1..7), with a release build
(`target/release/tspice`). LTspice 26.1.1 (headless, via `re/scripts/ltspice-run`) is the oracle.

## Summary

| Measure | Result |
|---|---|
| Conformance harness | 289 tests: **281 pass, 7 known-diff, 1 fail**, 0 error (`conformance/REPORT.md`) |
| Educational examples (all 82 top-level `.asc`) | **80 / 82 run** (97.6%) |
| Applications examples (60 chosen at random, seed 20261007) | **15 / 60 run** (25%). 44 of the 45 failures use ADI binary models, which only LTspice can run |
| Applications, not counting binary-model circuits | 15 / 16 run |
| All 142 examples | 95 run (66.9%). Not counting binary models: 95 / 97 (97.9%) |
| Oracle comparisons (10 of the circuits that ran) | 10 / 10 agree on the key waveform or `.meas`. 1 of them, `LT1761-3`, matches but takes about 40x as many time points |

How the examples were run: each `.asc` was copied into a temp folder and run with
`tspice run --no-store --timeout 180 --ltspice-lib re/extract/lib/lib`, 6 at a time.
Exit code 0 counts as success.

## Update: time-step control and performance (2026-10-07, later)

Release build, each circuit run alone; LTspice times are its own "Total elapsed time".

| Example | tspice points | LTspice points | tspice | LTspice | Agreement |
|---|---:|---:|---:|---:|---|
| LT3007-2.5 (was: stalls) | 1,136 | 1,253 | 0.06 s | 0.11 s | V(out) max error 2.7% of span at the 0.18 s start-up edge, rms 0.2% |
| LT1761-3 | 1,109 | 1,115 | 0.04 s | 0.10 s | V(out) max 0.2% |
| ADG5248F | 16,117 | 16,985 | 0.70 s | 1.75 s | median rms 0.04% over all nodes |
| MC1648 | 220,782 | 223,412 | 5.9 s | 6.4 s | oscillation period within 0.02% |
| Electrometer | 807,001 | 818,788 | 30 s | 36 s | V(out) rms 1e-4, median node rms 0.09% |
| P2 | 220,866 | 218,459 | 10.2 s | 12.4 s | period within 0.01% |

What changed (details and oracle circuits in `re/docs/spec/answers.md`, "A-device and
ideal-diode time steps"):

- `bjt/pushpull_tran` passes: the predictor follows the integration order, and the grid around
  23.7 µs matches LTspice's step for step.
- A-devices no longer locate logic thresholds and keep the trapezoidal rule across a decision.
  Gates and flip-flops with Trise/Tfall reject a step that flips them while it is longer than
  about half the transition, restart at dur/8, and lag the ramp by half the next step; pin 6
  ramps on its own; Trise and Tfall default to each other; flip-flops are reset at the operating
  point with /Q the complement of 0 V. This fixed the LT3007-2.5 stall and the Electrometer
  toggle phase.
- Ideal diodes: knees are not located; a region change that makes a node jump by more than 1 V
  is cut with h/8.
- The conformance harness checks transient point counts (`points=` in a circuit header).
  New circuits: `timestep/adev_*`, `timestep/ideal_*`, `timestep/ldo_macro` (an original reduced
  LDO macromodel), `behavioral/adev_flop_op`. 302 tests: 295 pass, 7 known-diff, 0 fail.

Still different: the output of an A-device with Trise/Tfall into a load. LTspice's ramp ends in
trapezoidal ringing or an exponential tail, and its level into a resistive load depends on Trise
and Rout (0.5 V into 1 kΩ with Trise=200u). tspice uses a linear ramp behind Rout.

## Conformance

The only failure is `bjt/pushpull_tran`, worst error `Ib(Q2) max` 0.255 against a limit of 0.08.
The ea4-7 transient predictor causes it: the test passes with `TSPICE_NO_PREDICT=1`. All the error
is in a ringing stretch around 23.7 µs, where tspice accepts a step that LTspice rejects.

Update (devices workstream, 2026-10-07): 297 tests, 293 pass, 1 fail (`bjt/pushpull_tran`), 3
known-diff. Four of the seven known differences are now passes: `ltra/txl_rlc` (Y lines run the
KSPICE TXL algorithm, as LTspice does), `tline/adv_tline_zero` (a T line without Td or F has
F = 1 GHz, so Td = NL/1GHz), and `sim2/sw_ilimit` and `switches/adv_csw_hyst` (switch edges compared
by timing; they land within 0.4 ns). Three remain, each an LTspice numerical artifact:
`diode/extras_tran` (LTspice's stored-charge recovery rings), `ltra/ltra_rc` (LTspice diverges on RC
LTRA lines) and `vbic/qco_tran` (LTspice's transient steady state depends on the time step when
Qco > 0; the previous golden was a failed run). The IGBT (`igbt/`, 7 circuits) passes. The reasons
are in `conformance/REPORT.md` and `re/docs/spec/answers.md`.

## Failure groups (47 of 142 runs)

| # | Cause | Count | Examples | Fixable? |
|---|---|---|---|---|
| 1 | **ADI binary model.** `.lib X.sub` is a `<Binary File>` model, so the subcircuit is unknown | 45 (44 Applications + Educational `Royer`) | AD4022, ADG633, LT1720, LTC3444, LTM4624, MAX6037_ADJ, Royer (LT1184F), ... | No. The clean-room rule says never decrypt vendor-encrypted models. tspice reports the error clearly |
| 2 | **Capacitor `xN` parallel count is not parsed.** `C4 Vout 0 560µ x2 Rser=.1` gives "Unknown parameter" | 2 (LT8312, LTC1553L; both also fail on a binary model) | | Yes. See the oracle finding below |
| 3 | **Z element `nigbt` (IGBT) not supported.** Exit 3 | 1 (Educational `IGBT`) | | Fixed: Hefner IGBT model; Educational/IGBT matches the oracle to 2.3e-5 of span |
| 4 | **Transient stalls.** No result after 180 s; LTspice needs 0.09 s and 3,467 iterations | 1 (Applications `LT3007-2.5`, an LT3008 macromodel from `LT3009.lib` with A-device SCHMITT/AND/VARISTOR, G `table()` sources, `D(Ron/Roff)` and VDMOS) | | Yes. Progress reaches only about 18% of the 1 s `.tran` in 20 s, so the time step collapses |

In group 2, both circuits also need a binary model, so they are counted once, under group 1.

### Oracle finding: capacitor `xN`

Circuit: `V1 in 0 PULSE(0 1 0 1n 1n 1 2)`, `R1 in out 1k`, `C1 out 0 1u x2 Rser=.1`,
`.tran 0 5m 0 1u`, `.meas tran vt FIND V(out) AT 1m`.

LTspice prints `vt: V(out)=0.393484340753 at 0.001`, which is 1 − e^(−0.5). So `1u x2` means two
1 µF capacitors in parallel (C = 2 µF). tspice rejects the line with "Unknown parameter".

## Oracle comparisons

Each `.asc` was also run directly in LTspice, which netlists it itself and uses its own library. The
tspice `.raw` was then read, interpolated onto the LTspice axis (or compared point by point for
`.op` and nested `.dc`), and compared on the signal listed.

| Example | Analysis | Signal / measurement | Result |
|---|---|---|---|
| Educational/MeasureBW | `.ac` + `.meas` | `bw` | 81931.6681 vs LTspice 81931.6687 (7e-9 relative). `MAX(mag(V(out)))` 43.27618 dB in both. Waveform max error 1.8e-6 dB |
| Educational/noise | `.noise` + `.meas` | `INTEG(V(onoise))` | 2.8329906e-5 vs 2.8329910e-5. Waveform max error 5e-6 of span |
| Educational/2ndOrderLowpass | `.ac` | `V(2)` | max error 1e-13 dB |
| Educational/BandGaps | `.dc temp` | `V(a)..V(d)` | max relative error 7e-7 (float32 precision) |
| Educational/curvetrace | nested `.dc V1 ... I1 ...` | `Ic(Q1)` | max relative error 2.3e-7 |
| Educational/DCopPnt | `.op` | every node and current | max relative error 7e-7 |
| Educational/NE555 | `.tran 30m` | `V(3)` rising edges at 7 V | 36 edges in both. Period 711.410 µs vs 711.397 µs (18 ppm). The last edge is 0.48 µs late |
| Educational/TwoTau | `.tran` | `V(c)` | max error 0.12% of span. Final value −0.67166 vs −0.67037 |
| Applications/ADA4627 | `.tran` | `V(out)` | max error 0.024% of span |
| Applications/LT1761-3 | `.tran` | `V(out)` | max error 0.09% of span, final value equal. But tspice writes 44,364 points where LTspice writes 1,115 (see performance) |

## Other differences found

- **Naming of subcircuit pin currents for schematic instances.** LTspice writes `Ix(u1:1)` for
  the netlist instance `X§U1`, but tspice writes `Ix(x§u1:1)`. Seen in ADA4627 and LT1761-3. A
  `.raw` consumer or `.meas` that refers to `Ix(U1:...)` won't find the signal.
- **Extra vector:** in 2ndOrderLowpass, tspice writes an `L1:flux` vector that LTspice doesn't
  have.
- **Performance on long transients.** These times were measured with tspice running alone:

  | Example | tspice | LTspice |
  |---|---|---|
  | ADG5248F `.tran 40m` | 16.7 s | 1.0 s |
  | MC1648 | 7.5 s | 4.1 s |
  | LT1761-3 | 1.07 s | 0.08 s |

  These were measured during the 6-way parallel sweep, so the tspice times are inflated:

  | Example | tspice | LTspice |
  |---|---|---|
  | Electrometer | 29 s | 19 s |
  | P2 | 18 s | 7.6 s |

  For LT1761-3 and ADG5248F, tspice takes many more time steps than LTspice, which points to
  step control in macromodels with behavioural or switch elements. LT3007-2.5 (failure group 4)
  is the extreme case of the same problem.

## Missing features and open work, by priority

1. Done: `bjt/pushpull_tran` (see the update above).
2. Done: the LT3007-2.5 stall and the excess time points (see the update above). Open: the
   output dynamics and load level of A-devices with Trise/Tfall.
3. ~~Accept the passive-component parallel count `xN`~~ Done: capacitors only (R and L reject it on
   the oracle), see `re/docs/spec/answers.md` § Netlist and output naming parity.
4. ~~Add the IGBT Z element (`NIGBT`/`PIGBT` models).~~ Done (Hefner model). Open: off-state
   output and reverse capacitances (Coss/Crss within 10-20%), and the gate-off leakage near
   open-base breakdown.
5. ~~Name subcircuit pin currents of `X§` instances like LTspice~~ Done (`Ix(u1:pin)`, pin-name
   aliases, `.save Ix(...)` instance patterns).
6. ~~Decide whether the `L:flux` vector should be in the `.raw` file~~ Done: not in `.ac` raws,
   like LTspice.
7. Time grid around A-device clock edges (seen with `.tran steady`, ststclocks=20): tspice puts a
   point at the BUF threshold crossing inside a 10 ns PULSE edge and restarts at a ~10 ns step;
   LTspice steps edge-end to edge-end (first step 160 ns, then doubling). Steady state is detected
   on the same cycle, but the reported time is half a rise time earlier and the kept cycles have
   441 points against 281.
8. Out of scope: ADI binary or encrypted models (44 of the 60 circuits in the Applications sample, 73%). tspice
   detects them and reports them clearly.
