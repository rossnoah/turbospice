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
This is the only default-run failure of TurboSpice in the suite. (The previous issue 9, an LTspice
LDO "failure", was LTspice recovering by source stepping; the runner now counts that as a pass.)

### 10. ngspice aborts on a mains bridge with a 1 µΩ diode Rs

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
