# Benchmark findings and engine issues

From the full run in [REPORT.md](REPORT.md) (191 cases; TurboSpice built from `main` at 39bed01,
LTspice 26.1.1, ngspice 47). The methodology is in [METHODOLOGY.md](METHODOLOGY.md). Every issue
has a self-contained repro netlist in `bench/repros/`. Each repro's header gives the observed
numbers for every engine.

## Summary

**What changed since the 158-case run.** 33 new circuits (A-devices, OTA gm-C filters, IGBT,
VBIC, MESFET, LTRA/TXL/URC lines, Laplace sources, `Flux=`/`Q=`/Chan elements), so the digital,
power, stiff and acnoise categories are no longer thin. LTspice is now timed by its own elapsed
time, and speed against it is a bracket (as run on this Mac / estimated native x86; Rosetta
factor 1.53 from `CALIBRATION.json`). LTspice runs that log "Gmin stepping failed" and then find
the operating point by source stepping are no longer counted as failures (the old issue 9 was
that misclassification and has been dropped).

**Where TurboSpice wins**

- **Accuracy.** At least as accurate as LTspice on 95 % of the 185 cases scored against both:
  17 wins, 158 ties, 10 losses. That meets the "at least as good" bar but not the "better" bar
  (the old run's p = 0.038 does not survive the new cases). Against ngspice it is clearly better:
  50 / 95 / 11, p < 0.001. Most ties with LTspice are exact: TurboSpice reproduces LTspice's
  default stepping point for point on the linear, BJT and level-1 circuits.
- **Speed.** Faster than LTspice in 99 % of cases. Geometric-mean time ratio 0.08 as run, 0.12 as
  a native-x86 estimate; on the 74 heavy cases (slower engine at least 0.1 s) 0.09 / 0.13. Both
  ends of the bracket are far below 1. Faster than ngspice in 92 % of cases (0.47 wall, 0.81 on
  engine-reported time). The 100x100 RC mesh (10k nodes) takes 1.7 s, against 72 s in LTspice and
  113 s in ngspice. A 500-run `.step` takes 0.09 s, against 5.1 s in LTspice.
- **Physics checks.** Against LTspice: 9 wins, 34 ties, 2 losses. Against ngspice: 14 / 24 / 4.
  KCL at the converter switch nodes typically holds to about 1e-14, where LTspice gets about 1e-10.

**Where TurboSpice loses**

- **Robustness against LTspice.** One default-run failure, against none for LTspice: the
  closed-loop buck with an A-device OTA error amplifier and a SCHMITT PWM comparator has no
  operating point in TurboSpice (issue 9). ngspice fails 2 (issue 10 and the PFC boost).
- **Absolute "good enough" verdict: not met.** 77 % of cases are within tolerance (the bar is
  80 %) and 92 % within 10x tolerance (the bar is 95 %). Three analytic cases are more than 10x
  out: the LC tanks over 100 and 1000 periods, and the Q = 20 RLC. In each TurboSpice equals
  LTspice, so this is LTspice-compatible default step control (issue 8). LTspice also fails the
  bar (144 of 186). Most of the out-of-tolerance digital cases are oscillators whose phase drifts
  over many periods in every engine.
- **Hard switching.** Most of the 10 losses to LTspice are switching circuits: the ideal-switch
  buck (issue 1), the snubbed inductive kick, the PFC boost, the VDMOS boost, the saturating
  inductor buck and the hard-comparator relaxation oscillator, plus three A-device cases (SCHMITT
  relaxation oscillator, full adder, ripple counter) whose references are LTspice alone and
  partly unconverged. Most of the 11 losses to ngspice are converter averages: TurboSpice and
  LTspice share a 0.3 % default-stepping bias that ngspice (which caps the step at the print
  step) doesn't have, and the VDMOS buck differs from LTspice too (issue 5).
- **Ring oscillators are slow.** Against ngspice level-1 rings take about 3x as long, and the
  51-stage ring takes 1.14x (as run) to 1.75x (native estimate) as long as LTspice. The cause is
  too many time steps and a high step-rejection rate (issue 3). On the digital category as a
  whole TurboSpice and ngspice are level (ratio 1.00).
- **Tight tolerances.** TurboSpice aborts or times out on 21 of its 429 reference-level runs
  (tight, tight2 and capped), mostly CMOS circuits and switching converters (issues 2, 4, 6 and 7). LTspice and ngspice have the same
  problem, ngspice the most, so this is common, but issue 6 (a stall, not an abort) is
  TurboSpice-only.

**About the method itself.** On the 65 cases with an exact answer, every engine's converged
reference run is within tol/10 of the truth in 97 % of cases. The exceptions are the long LC
tanks, and the Richardson check already flags those as unconverged. Level-3 and level-1 MOSFET
circuits show a model-level disagreement: ngspice's ring periods differ from LTspice and
TurboSpice by 3–7 %, while LTspice and TurboSpice agree to 0.1 %. That is a model-definition
difference, not a numerical one (see the note at the end).

## Status after the engine fixes (2026-10-08)

The TurboSpice-side issues were worked on after this run. "Before" is `main` at 39bed01, "after"
is the fix branch. LTspice is 26.1.1, run in the same session. Each fix has an oracle-golden
conformance circuit (named in the table), and the findings are in `re/docs/spec/answers.md`.

**Repros** (`bench/repros/`, default settings unless the repro sets tolerances):

| # | before | after | LTspice | what changed | conformance |
|---|---|---|---|---|---|
| 1 | tf = 2.49420234 ms (3.1 ns early), 9 965 points | tf = 2.49420546913 ms, 14 096 points | 2.49420546909 ms, 13 791 points | the switch lands just before a crossing that falls exactly on Vt; the step after an event keeps its LTE check | `switches/sw_edge_on_vt`, `timestep/switch_event_lte` |
| 2 | aborts at 1.37 ns, I(Vdd) | completes (1 370 points) | aborts (Mp4) | a run that would abort switches to a smoothed MOS gate charge (the step at threshold under forward body bias fades out over 0.1 V) for the rest of the run, with a warning; runs LTspice completes keep its charge and its ringing | `mos/cmos_ring_tight`, `mos/charge_fwd_body`, `mos/charge_fwd_threshold` |
| 3 | 21 281 points, 96 696 iterations | 21 281 points, 94 768 iterations | 19 011 points, 85 581 iterations | not a controller defect (see below) | |
| 4 | aborts at 1.40 ns, I(Vdd) | completes (8 630 points) | hangs | as 2 | |
| 5 | 4.38596 V | 4.38384 V | 4.38265 V | the rest is LTspice's Newton failure at the turn-on edge (see below) | `vdmos/buck_fine_step` |
| 6 | > 38 M points in 60 s (killed) | 40 178 points, 0.05 s | 40 222 points | one step of iterative refinement once Newton needs a third iteration; a stall guard as a backstop | `timestep/inductor_roundoff_floor` |
| 7 | aborts at 137.6 µs, I(Vs2) | completes (52 420 points) | completes (92 911 points) | as 6 | `timestep/sync_buck_tight` |

**Benchmark** (all 158 cases re-run with TurboSpice; LTspice and ngspice results from the cache):

- Reference-level runs that fail: **15 → 0**. All the `tight`/`tight2` failures listed under
  issues 2, 4, 6 and 7 complete now: ring_l3_5, ring_l3_11, invchain_l3_20, sr_latch, buck_sync,
  boost_ideal_ccm, flyback_k0999, pfc_boost (LTspice times out on pfc_boost `tight2`) and
  inductive_kick_snubber.
- Accuracy against LTspice: W/T/L 12/135/4 (151 scored) → **14/129/5** (148 scored), sign test
  p = 0.038 → 0.032. Physics checks 8/31/3 → **7/35/0**. Within tolerance: 79 % (unchanged).
- Notable cases (error/tol): buck_ideal_ccm_100k 24.1 → **1.02** (LTspice 20.0),
  inductive_kick_snubber 1.38 → **0.10** (LTspice 0.21, point count now equal to LTspice's
  1 061), pfc_boost 0.79 → 0.58 (LTspice 0.70), flyback_k098_snub 0.86 → 0.79 with 1.59 M points
  against LTspice's 1.58 M (was 0.95 M).
- New losses: buck_sync (25.5) and buck_ideal_ccm_500k (11.3) lose only on `vout_ripple`, the
  peak-to-peak of the default output points (see "Peak features" below); their averages are now
  exact to 1e-6 (buck_sync `vout_avg` error 1.4e-4 → 0). bridge_tiny_rs_1u and rtl_ring3 lose
  within tolerance (0.11 and 0.20).

**Two regressions on `main` found and fixed on the way:**

- relax_hardcomp (`capped`) never finished on `main` since e0b9e97: the quadratic predictor through
  a comparator flip (−5, +5, +5) predicts −5, and Newton lands in the other state of the
  bistable loop, so the output flipped at every step. Unknowns whose quadratic term exceeds 0.75 of
  the swing of the three points now extrapolate linearly (20 023 points, as LTspice;
  `timestep/predictor_latch`). At `tight2` Newton then alternated between the saturated and the
  linear branch of the tanh; a detected two-cycle now moves to the midpoint
  (`timestep/latch_newton_cycle`).
- A first version of the stall guard (one slow window) aborted bridge_tiny_rs_1u `tight`; it now
  needs 50 slow windows in a row.

**Costs and open points.** Keeping the truncation-error check on the step after an event moves
most point counts towards LTspice's, at a run-time cost on the flyback cases: flyback_k0999
2.21 M points in 9.0 s (was 0.90 M in 3.35 s; LTspice 2.16 M in 8.45 s), flyback_k098_snub
1.59 M in 8.5 s (0.93 M in 4.6 s), pfc_boost 791 k in 4.7 s (754 k in 3.9 s). voltage_doubler
moved away from LTspice (3 089 points, was 2 754; LTspice 1 916). A fresh tanh-comparator
relaxation oscillator (`B1 o 0 V=5*tanh(1e5*(V(p)-V(n)))`, 10k/10k divider, 10k/1n RC) aborted
at reltol ≤ 2.5e-7 near the comparator's fold (Newton has no nearby solution once the high
state disappears), where LTspice completes (oracle: `tfall` 20 at 475.764 µs, 8 162 iterations).
Fixed 2026-10-08: when the steps collapse on Newton failures, the step at which the failures began
is retried once with gmin stepping, which lands on the surviving branch; the run completes with
half periods of RC ln 3 (`crates/tspice-sim/tests/accuracy.rs`).

**Accuracy workstream (2026-10-08, B-source transition location, capacitor ripple-extremum
landing, gmin rescue at a comparator fold).** Same cache and machine, TurboSpice before/after
(LTspice and ngspice from the cache): within tolerance 144 -> **146** of 184 (78 % -> 79 %),
within 10x 169 -> **173** (92 % -> 94 %), silently wrong on analytic cases 3 -> 3 (the LC tanks and
the Q = 20 RLC, where TurboSpice = LTspice by design). Against LTspice W/T/L 14/128/5 -> **17/127/3**
(sign test p = 0.032 -> 0.001, now "better"). Biggest moves (error/tol): buck_sync 25.5 -> 0.55,
relax_hardcomp 18.0 -> 1.56, buck_ideal_diode 13.6 -> 1.89, buck_ideal_ccm_500k 11.3 -> 1.81,
osc_relaxation 1.44 -> 0.15. osc_colpitts moved 14.7 -> 16.5 (a phase-drifting oscillator).

**Issue 3 (ring step rejections) is not a controller defect.** On the 11-stage ring the two
engines' point densities are identical (805 points per 10 ns) until about 90 ns. Then LTspice's
waveform stops being periodic (its peaks jitter by 2 mV and the period drifts from 1.5023 to
1.5044 ns) and its steps grow to 2.9e-11 s, while TurboSpice stays periodic. The onset is at
85–90 ns whether Tstop is 264 or 528 ns and whether Tstep is 0.264 or 0.1 ns. With Tstop = 88 ns
both engines leave the periodic regime, at 30 and 50 ns. So the extra steps come from LTspice's
solution degrading, not from a difference in step control. The 31 % rejection rate is the SPICE3
rule (retry with exactly h_LTE), which LTspice shares. The 51-stage ring, run in the same
loaded session: TurboSpice 8.7 s (98 608 points, 439 638 iterations; `main` 10.9 s, 449 203),
LTspice 10.8 s (78 148 points, 352 147 iterations).

**Issue 5 (VDMOS buck) is mostly LTspice's Newton failure.** The VDMOS turn-on step from the
PULSE corner needs more than `itl4=10` iterations in LTspice. LTspice then cuts the step to
0.004·h_landing + 0.0005·h_trial and resolves the edge, while TurboSpice converges in 7 and steps
over it. With `itl4=20` LTspice also steps over the edge, and its average moves +0.67 %. With
5 ns or 1 ns caps both engines give 4.3815–4.3818 V. The default (uncapped) case is chaotic in
both engines: 4.4152 V (TurboSpice) against 4.4009 V (LTspice), converged 4.3816 V.

## Top 10 issues

| # | engine | severity | issue | repro |
|---|---|---|---|---|
| 1 | TurboSpice | accuracy | Ideal `SW` (Vh=0) opening an **inductive** load turns off ~3 ns early | `01_sw_inductive_turnoff_early.cir` |
| 2 | TurboSpice (LTspice too) | robustness | CMOS circuits abort "time step too small … I(Vdd)" at `reltol ≤ 1e-5` | `02_mos3_ring_reltol_timestep.cir` |
| 3 | TurboSpice | speed | Ring oscillators: 31 % of steps rejected; 26 % more points than LTspice | `03_ring_step_rejections.cir` |
| 4 | TurboSpice (LTspice hangs) | robustness | Level-1 SR latch aborts at `reltol=1e-6` | `04_sr_latch_tight_reltol.cir` |
| 5 | TurboSpice | accuracy | VDMOS buck output 0.075 % (converged) / 0.23 % (default) above LTspice | `05_vdmos_buck_avg.cir` |
| 6 | TurboSpice | robustness | Time-step collapse **without abort**: >38 M points in 64 s | `06_kick_snubber_step_collapse.cir` |
| 7 | TurboSpice | robustness | Synchronous buck aborts at `reltol=1e-6` (I(Vs2)) where LTspice completes | `07_sync_buck_tight_timestep.cir` |
| 8 | TurboSpice = LTspice | accuracy | Default integrator drifts energy in a lossless LC: 17 % over 1000 periods (ngspice: 1e-12) | `08_lc_tank_energy_drift.cir` |
| 9 | TurboSpice | robustness | No operating point for a closed-loop buck with an A-device OTA (Vhigh/Vlow clamp) and SCHMITT PWM; LTspice finds it by direct Newton | `11_tspice_adev_loop_op.cir` |
| 10 | ngspice | robustness | Mains bridge with 1 µΩ diode Rs aborts at 10.3 ms; TurboSpice and LTspice agree | `10_ngspice_bridge_timestep.cir` |

### 1. Ideal switch turns off early under inductive load (TurboSpice)

In the 100 kHz ideal-switch buck, the switch-node *rising* edge matches LTspice to 1e-14 s, but the
*falling* edge (switch opening while carrying the inductor current) comes 3.1 ns early. The gate
falls 5→0 V in 10 ns, so 3.1 ns corresponds to opening at about 3.5 V instead of Vt = 2.5 V. The
same switch with a resistive load switches at the right time (5.0002 ns vs LTspice 4.9926 ns). With
`Vh=0.1` the engines agree. Effect: converged V(out) is 4.5768 V, against 4.5806 V in both LTspice
and ngspice (−0.08 %). Likely cause: the switch state
is decided from a predicted or previous-iteration control voltage when the step that crosses Vt is
rejected, so the transition isn't located at the threshold.

### 2. CMOS supply-current convergence at tight `reltol` (TurboSpice; LTspice too)

The 5-stage level-3 ring with `.options reltol=1e-5` aborts with "time step too small at
t=5.5e-10: trouble with node I(Vdd)". The 11-stage ring and the 20-stage level-3 inverter chain
do the same. LTspice also aborts (instance Mp4). ngspice completes at `reltol=1e-6`. Removing
junction caps, overlap caps, load caps or the `.ic` doesn't help, and default `reltol` works. The
failure is always reported on the supply-source branch current, which suggests the
branch-current convergence test, or level-3 current derivatives that aren't accurate enough to
converge to 1e-6 relative. This blocks reference-quality runs of CMOS circuits.

### 3. Ring oscillators take too many steps (TurboSpice)

`TSPICE_STATS=1` on the 11-stage level-1 ring shows 21 280 accepted and 9 666 rejected steps (31 %)
and 98 627 Newton iterations. LTspice needs 85 581 iterations and ngspice 46 033. On the 51-stage
ring TurboSpice writes 98 607 points against LTspice's 78 148 and takes 10.0 s against 7.2 s. The
time per iteration is about the same (21.7 µs vs 20.5 µs), so the problem is the step-size
controller, not device evaluation. The accuracy is fine: the period is within about 0.2 % of
the converged reference. The pre-existing note in `conformance/bench/README.md` measured `ring_osc_50`
at 1.2x faster than LTspice; with this circuit's level-1 caps it is slower.

### 4. SR latch at `reltol=1e-6` (TurboSpice aborts; LTspice hangs)

Cross-coupled level-1 NOR gates: TurboSpice aborts at t = 1.42 ns, again on I(Vdd). LTspice runs
past 300 s without finishing. ngspice completes. This is the same family as issue 2, but with
level-1 devices, so the problem is not specific to the level-3 model.

### 5. VDMOS buck differs from LTspice (TurboSpice)

The static VDMOS I-V matches LTspice to 1e-12. In a 100 kHz buck the step-capped V(out) average is
4.38594 V vs LTspice's 4.38265 V (+0.075 %); at default settings it is 4.41104 V vs 4.40090 V
(+0.23 %). The difference has to be dynamic: the nonlinear Cgd (Cgdmax/Cgdmin), the body diode or
the gate resistance in transient. The next step is to compare the gate charge curves.

### 6. Time-step collapse without abort (TurboSpice)

A switch opens a 10 mH inductor into an RC snubber. At reference tolerances (`reltol=2.5e-7`, 30 ns
cap) TurboSpice keeps accepting tiny steps after the switch opens. It wrote 38.2 million points in
64 s before the benchmark stopped it. LTspice finishes in 0.43 s with 40 222 points. ngspice aborts
cleanly with "timestep too small". Two problems: no minimum-step abort fires, and the step doesn't
recover after the event. The default and `reltol=1e-6` runs are fine.

### 7. Synchronous buck at `reltol=1e-6` (TurboSpice)

The run aborts at t = 33.6 µs, "trouble with node I(Vs2)", the current sensor of the low-side
switch. LTspice completes this level and fails only at the next one (`reltol=2.5e-7`). ngspice
fails immediately (2 ns). Related cases at reference tolerances: `pfc_boost` (tight),
`boost_ideal_ccm` and `flyback_k0999` (tight2). Possibly the same mechanism as issue 1: switch
events that the step controller doesn't locate.

### 8. Energy drift in lossless resonators (TurboSpice = LTspice)

A lossless LC tank should keep ½CV² + ½L(I − I_dc)² constant. Over 1000 periods the energy spreads
by 17 % in both TurboSpice and LTspice (bit-identical behaviour), against 1.8e-12 in ngspice, whose
trapezoidal rule conserves it. Against the exact cosine the phase error is NRMSE 0.195 (TurboSpice),
0.205 (LTspice) and 0.58 (ngspice, which takes coarser steps). The Q = 20 series RLC step has the
same pattern (38x tolerance in both). This is LTspice compatibility, so it is a product decision,
not a bug. But it is the main reason TurboSpice fails the absolute "good enough" bar: three
analytic cases are more than 10x out of tolerance. Options to consider are an opt-in pure-trap
(`method=trap` without damping) or a tighter LTE default for high-Q circuits.

### 9. No operating point for an A-device control loop (TurboSpice)

The closed-loop buck (`power/buck_adev_loop`) uses a linear A-device OTA as the error amplifier,
with an output compliance clamp (`Vhigh=1.2 Vlow=-0.2`), driving a SCHMITT comparator that
switches an ideal `SW`. LTspice 26.1.1 finds the operating point by direct Newton (V(out) =
11.88 V, V(comp) = 1.2 V: the loop starts saturated, with the switch on) and runs the transient.
TurboSpice reports "failed to converge (direct Newton, gmin stepping, source stepping and
pseudo-transient all failed)". It converges when the OTA clamp is widened (`Vhigh=100
Vlow=-100`) or the switch is replaced by a resistor; widening the Schmitt hysteresis or using a
B-source comparator does not help. So the likely cause is the OTA's clamp characteristic (its
derivative at the clamp edge, or how it limits) interacting with the switch's discontinuity.
**Fixed 2026-10-09 (robustness workstream):** there is no DC equilibrium (the ramp is at 0 at t = 0; LTspice's reported point violates KCL at `comp` by the 95 uA OTA current). TurboSpice now holds the A-device logic, solves, re-decides and stops on a repeated logic state, keeping the last solution (V(out) = 11.875 V as LTspice) with a warning; 0.6 s. Before the fix this was (The previous issue 9, an LTspice
LDO "failure", was LTspice recovering by source stepping; the runner now counts that as a pass.)

### 10. ngspice aborts on a mains bridge with a 1 µΩ diode Rs

(TurboSpice stalled on the same circuit on main at b48adc2c, a diode charge-current test below the matrix round-off; fixed 2026-10-09, 2249 points in 25 ms.)

ngspice 47 aborts at t = 10.3 ms with default options ("Timestep too small … v1#branch"). It also
aborts on the PFC boost. TurboSpice (1 947 points) and LTspice complete and agree (average 311.506 V
vs 311.508 V). ngspice also fails 38 of its reference-level runs on hard-switching circuits, more
than either other engine.

## Other observations (not counted above)

- **Model-level disagreement on MOSFETs.** On level-1 and level-3 rings and inverter chains, and on
  the level-3 AC and noise cases, ngspice differs from LTspice and TurboSpice by 3–7 % (ring period),
  while LTspice and TurboSpice agree to 0.1 %. With only three engines, the consensus reference
  then sides with the two LTspice-compatible engines. The "wrong" grades ngspice gets there say
  "ngspice disagrees with the LTspice model definition", not "ngspice is numerically wrong".
- **`SW` exactly at threshold.** With the control voltage exactly equal to Vt (Vh = 0), ngspice
  treats the switch as on, while LTspice and TurboSpice treat it as off.
- **Peak features from default output.** On the 2000-period RC sine and the converter ripple,
  TurboSpice and LTspice report peak-to-peak 1 % (sine) and up to 7 % (ripple) low. That is
  because their default output points miss the peaks; ngspice caps the step at the `.tran` print
  step. This is an output-density effect, not a solver error. The waveform metric, which is
  evaluated at each engine's own points, isn't affected.
- **ngspice speed on large meshes.** The Homebrew build uses SPARSE 1.3 by default. On the 10k-node
  mesh it is 60x slower than TurboSpice.
