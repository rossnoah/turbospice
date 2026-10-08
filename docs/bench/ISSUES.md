# Benchmark findings and engine issues

From the full run in [REPORT.md](REPORT.md) (158 cases; TurboSpice built from `main` at 8c2d0d9,
LTspice 26.1.1, ngspice 47). The methodology is in [METHODOLOGY.md](METHODOLOGY.md). Every issue
has a self-contained repro netlist in `bench/repros/`. Each repro's header gives the observed
numbers for every engine.

## Summary

**Where TurboSpice wins**

- **Accuracy.** It is at least as accurate as LTspice on 97 % of the 151 cases scored against
  both: 12 wins, 135 ties and 4 losses. The sign test (p = 0.038) passes the pre-registered "better"
  bar, but only just. Against ngspice it is clearly better: 50 / 87 / 8, p < 0.001. Most ties with
  LTspice are exact: TurboSpice reproduces LTspice's default stepping point for point on the
  linear, BJT and level-1 circuits.
- **Robustness.** All 158 default runs succeed. LTspice fails 2 (the LDO operating point, issue 9)
  and ngspice fails 2 (issue 10 and the PFC boost).
- **Speed.** TurboSpice is faster than LTspice in 99 % of cases. The geometric-mean wall-time ratio
  is 0.07 (0.02 on the engines' own reported times, which for small circuits is mostly LTspice's
  fixed cost). It is faster than ngspice in 90 % of cases (ratio 0.55 wall, 0.88 engine time). The
  scaling cases show the sparse solver: the 100×100 RC mesh (10k nodes) takes 2.2 s, against 106 s
  in LTspice and 136 s in ngspice. A 500-run `.step` takes 0.13 s, against 4.7 s in LTspice.
- **Physics checks.** Against LTspice: 8 wins, 31 ties, 3 losses. Against ngspice: 14 / 24 / 4.
  KCL at the converter switch nodes typically holds to about 1e-14, where LTspice gets about 1e-10.

**Where TurboSpice loses**

- **Absolute "good enough" verdict: not yet met.** 79 % of cases are within tolerance (the bar is
  80 %) and 92 % within 10x tolerance (the bar is 95 %). Three analytic cases are more than 10x
  out: the LC tanks over 100 and 1000 periods, and the Q = 20 RLC. In every one of these
  TurboSpice's numbers equal LTspice's, so this is LTspice-compatible default step control rather
  than a TurboSpice-only defect (issue 8). LTspice fails the same bar (119 of 151).
- **Hard switching.** The 4 losses to LTspice are an ideal-switch buck (issue 1), the snubbed
  inductive kick, the PFC boost and a step-capped fallback reference. Most of the 8 losses to
  ngspice are converter averages: on buck_mos1/pmos1/vdmos TurboSpice and LTspice share a 0.3 %
  default-stepping bias that ngspice (which caps the step at the print step) doesn't have, and the
  VDMOS buck differs from LTspice too (issue 5).
- **Ring oscillators are slow.** Against ngspice they take 2–4x as long, and the 51-stage ring
  takes 1.39x as long as in LTspice. The cause is too many time steps and a 31 % step-rejection
  rate (issue 3). The PFC boost is 4.3x slower than ngspice.
- **Tight tolerances.** TurboSpice aborts or stalls on 15 of its reference-level runs, mostly CMOS
  circuits and switching converters (issues 2, 4, 6 and 7). LTspice has the same problem on 22 and
  ngspice on 38, so this is common, but issue 6 (a stall, not an abort) is TurboSpice-only.

**About the method itself.** On the 61 cases with an exact answer, every engine's converged
reference run is within tol/10 of the truth in 97 % of cases. The exceptions are the long LC
tanks, and the Richardson check already flags those as unconverged. Three cases are *contested*:
the other engines' references disagree, so they are not scored (sr_latch, buck_ideal_long,
flyback_k0999). Level-3 and level-1 MOSFET circuits show a model-level disagreement: ngspice's
ring periods differ from LTspice and TurboSpice by 3–7 %, while LTspice and TurboSpice agree
to 0.1 %. That is a model-definition difference, not a numerical one (see the note at the end).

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
| 9 | LTspice | robustness | LDO operating point fails (Newton and gmin stepping); TurboSpice and ngspice solve it | `09_ltspice_ldo_op_failure.cir` |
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

### 9. LTspice can't find the LDO operating point

A PMOS pass device with a behavioral (tanh) error amplifier. LTspice 26.1.1 reports "Direct Newton
iteration failed … Gmin stepping failed" at default and at every reference setting. TurboSpice and
ngspice both converge to V(out) = 3.000 V and agree on the load-step response (final value within
2e-4). TurboSpice is *more* robust than the engine it emulates here. This is worth keeping as a
regression test.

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
