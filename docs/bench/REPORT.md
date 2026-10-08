# TurboSpice benchmark report

Generated 2026-10-08 02:48 PDT on Apple M5 Max (18 threads), macos by `cargo run --release -p tspice-bench`. Methodology: [METHODOLOGY.md](METHODOLOGY.md). Engine issues found: [ISSUES.md](ISSUES.md). Raw results: [REPORT.json](REPORT.json).

## Engines

| engine | available | version | note |
|---|---|---|---|
| tspice | yes | tspice 0.1.0 |  |
| ltspice | yes | LTspice 26.1.1 (Wine/CrossOver) | x86-64 Windows build under Wine + Rosetta 2. Timed by its own "Total elapsed time" (no Wine start-up); estimated Rosetta slow-down 1.53x (see Speed) |
| ngspice | yes | ngspice-47 : Circuit level simulation program |  |
| xyce | no |  | not installable here: no Homebrew/conda package for macOS arm64; a source build needs Trilinos |
| qspice | no | - | Windows-only; not installed in the Wine bottle (see METHODOLOGY.md, Engines) |

191 cases in 6 categories (65 with an analytic reference).

## Headline: TurboSpice vs each engine

| vs | scored cases | W / T / L | non-loss | accuracy verdict | robustness | physics W/T/L | speed (geomean time ratio, <1 = TurboSpice faster; as run / native x86 estimate) | TurboSpice faster in (as run) |
|---|---|---|---|---|---|---|---|---|
| ltspice | 185 | 17 / 158 / 10 | 95% | **at least as good** (non-loss 95% >= 90%, p_worse=0.94) | **less robust** (1 vs 0 failures) | 9/34/2 | 0.08 / 0.12 (190 cases; engine-reported time 0.02 / 0.03) | 99% |
| ngspice | 156 | 50 / 95 / 11 | 93% | **better** (W/T/L 50/95/11, sign test p=0.000) | **more robust** (0 vs 2 failures) | 14/24/4 | 0.47 (164 cases; engine-reported time 0.81) | 92% |

**Good enough (absolute)**: **no**. TurboSpice is within tolerance on 143 of 185 scored cases (77%), within 10x tolerance on 171 (92%), and silently wrong (>10x tolerance while reporting success) on 3 analytic cases. Criteria: >=80% within tol, >=95% within 10x tol, 0 wrong on analytic cases.

## Per-category scorecards

Per engine: runs OK / supported, scored cases within tolerance, median error/tol, mean accuracy rank (1 = best). Then TurboSpice vs each engine: W/T/L and speed ratio (geometric mean of time ratios, <1 = TurboSpice faster; for LTspice "as run / native x86 estimate", see Speed).

| category | cases | tspice ok | tspice good | tspice med err/tol | tspice rank | ltspice ok | ltspice good | ltspice med err/tol | ltspice rank | ngspice ok | ngspice good | ngspice med err/tol | ngspice rank | vs ltspice W/T/L | vs ltspice speed | vs ngspice W/T/L | vs ngspice speed |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| acnoise | 19 | 19/19 | 19/19 | 5.42e-6 | 1.00 | 19/19 | 19/19 | 7.68e-6 | 1.05 | 15/15 | 14/15 | 3.28e-3 | 1.27 | 1/18/0 | 0.07 / 0.10 | 2/13/0 | 0.45 |
| analog | 29 | 29/29 | 23/28 | 7.18e-4 | 1.04 | 29/29 | 22/28 | 2.62e-3 | 1.07 | 29/29 | 20/28 | 1.58e-1 | 1.96 | 2/25/1 | 0.05 / 0.07 | 14/14/0 | 0.48 |
| analytic | 59 | 59/59 | 55/59 | 8.98e-4 | 1.00 | 59/59 | 55/59 | 8.98e-4 | 1.05 | 59/59 | 53/59 | 1.46e-2 | 1.41 | 3/56/0 | 0.07 / 0.11 | 13/46/0 | 0.46 |
| digital | 28 | 28/28 | 11/27 | 2.38e0 | 1.15 | 28/28 | 11/27 | 2.37e0 | 1.07 | 20/20 | 6/19 | 5.19e0 | 1.95 | 1/23/3 | 0.17 / 0.26 | 9/9/1 | 1.00 |
| power | 28 | 27/28 | 14/25 | 8.52e-1 | 1.40 | 28/28 | 16/26 | 7.61e-1 | 1.46 | 20/21 | 12/16 | 2.90e-1 | 1.56 | 5/17/3 | 0.14 / 0.21 | 5/4/7 | 0.38 |
| stiff | 28 | 28/28 | 21/27 | 4.78e-2 | 1.22 | 28/28 | 21/27 | 1.79e-1 | 1.30 | 21/22 | 14/19 | 1.69e-1 | 1.68 | 5/19/3 | 0.05 / 0.08 | 7/9/3 | 0.28 |
| **all** | 191 | 190/191 | 143/185 | 9.15e-3 | 1.11 | 191/191 | 144/186 | 2.19e-2 | 1.15 | 164/166 | 119/156 | 5.73e-2 | 1.61 | 17/158/10 | 0.08 / 0.12 | 50/95/11 | 0.47 |

## Speed

TurboSpice and ngspice run natively (arm64) and are timed by the wall time of the whole process (parse, simulate, write the .raw). LTspice is a Windows x86-64 program; here it runs under Wine (CrossOver) with Rosetta 2 translating its code. It is timed by its own "Total elapsed time" from the .log, which leaves out the Wine and process start-up (about a second per run). What is left is still slowed down by the x86 emulation, so each LTspice ratio is given as a bracket: **as run** on this Mac, and the **native x86 estimate**, with LTspice's times divided by the emulation factor measured below (what LTspice would take natively on an x86 machine as fast as this one). Timed runs are made one at a time, interleaved case by case across the engines; the median 1-minute load average while they ran was 9.7 (90th percentile 31.6) on 18 hardware threads, because the machine was shared with other jobs.

### Calibration (`bench/calib/calibrate.py` -> `CALIBRATION.json`)

The same code compiled for arm64 and for x86-64, the x86-64 build running under Rosetta 2, on Apple M5 Max, macOS 26.6 (2026-10-08). Ratio = x86-64 time / arm64 time, best of 5 runs each.

| workload | x86-64 / arm64 |
|---|---|
| C kernel `branchy` | 1.25 |
| C kernel `dense_lu` | 1.21 |
| C kernel `device_eval` | 1.98 |
| C kernel `sparse_band` | 1.15 |
| TurboSpice simulating `rc_mesh_71` (1.768 s on arm64) | 1.44 |
| TurboSpice simulating `rc_line_5000` (1.170 s on arm64) | 1.42 |
| TurboSpice simulating `ring_l1_21` (1.422 s on arm64) | 1.66 |
| TurboSpice simulating `invchain_l1_100` (0.514 s on arm64) | 1.53 |
| TurboSpice simulating `boost_ideal_dcm` (1.034 s on arm64) | 1.56 |
| TurboSpice simulating `flyback_k098_snub` (2.798 s on arm64) | 1.49 |
| TurboSpice simulating `pfc_boost` (2.370 s on arm64) | 1.54 |
| TurboSpice simulating `invchain_bsim4_20` (0.108 s on arm64) | 1.64 |
| **emulation factor used**: geometric mean over the TurboSpice circuits (a whole SPICE engine is the closest stand-in for LTspice's mix of matrix, device and bookkeeping code) | **1.53** (C kernels 1.15 to 1.98) |

Wine start-up: a one-resistor `.op` circuit takes 1.53 s of process wall time through `ltspice-run` (median of 7 runs), of which LTspice reports 0.088 s as its elapsed time.

Wine overhead on the 191 LTspice runs of this report (process wall time minus LTspice's elapsed time): median 1.13 s, 10th to 90th percentile 1.09 to 1.50 s. A least-squares fit over these runs gives process wall time = 1.23 s + 1.008 x elapsed time (the slope above 1 is the copy of the .raw out of the bottle).

| TurboSpice vs | cases | geomean time ratio (as run / native x86 est.) | heavy cases: slower engine >= 0.1 s (as run / native x86 est.) | engine-reported time ratio | vs whole-process wall time (incl. Wine start-up) | TurboSpice faster in (as run) |
|---|---|---|---|---|---|---|
| ltspice | 190 | 0.08 / 0.12 | 0.09 / 0.13 (74 cases) | 0.02 / 0.03 | 0.01 | 99% |
| ngspice | 164 | 0.47 | 0.33 (21 cases) | 0.81 | 0.47 | 92% |

The engine-reported ratio compares TurboSpice's `simulate_ms` (simulation only) with the other engine's own clock. LTspice's elapsed time has a floor of several tens of milliseconds even for a one-resistor circuit, so on the many small cases the ratios mostly measure fixed per-run costs; the heavy-case column is the better measure of solver speed.

| case (15 longest) | tspice s | ltspice s | tspice / ltspice | ngspice s | tspice / ngspice |
|---|---|---|---|---|---|
| rc_mesh_100 | 1.663 | 72.007 | 0.02 / 0.04 | 113.407 | 0.01 |
| rc_mesh_71 | 0.635 | 18.999 | 0.03 / 0.05 | 29.755 | 0.02 |
| flyback_k0999 | 1.482 | 7.608 | 0.19 / 0.30 | 5.586 | 0.27 |
| flyback_k098_snub | 2.111 | 6.717 | 0.31 / 0.48 | 3.254 | 0.65 |
| ring_l1_51 | 5.294 | 4.645 | 1.14 / 1.75 | 1.766 | 3.00 |
| step_rlc_500 | 0.094 | 5.050 | 0.02 / 0.03 | - | - |
| pfc_boost | 1.503 | 3.892 | 0.39 / 0.59 | - | - |
| mc_divider | 0.008 | 2.197 | 0.00 / 0.01 | - | - |
| buck_ideal_dcm | 0.457 | 2.126 | 0.21 / 0.33 | 0.663 | 0.69 |
| boost_ideal_dcm | 0.634 | 2.024 | 0.31 / 0.48 | 0.894 | 0.71 |
| buck_ideal_long | 0.131 | 1.830 | 0.07 / 0.11 | 0.597 | 0.22 |
| ltra_pulse | 0.037 | 1.625 | 0.02 / 0.04 | 0.178 | 0.21 |
| rc_mesh_32 | 0.100 | 1.207 | 0.08 / 0.13 | 1.096 | 0.09 |
| ring_l1_21 | 0.832 | 1.122 | 0.74 / 1.14 | 0.286 | 2.90 |
| rgrid_op_30 | 0.010 | 1.093 | 0.01 / 0.01 | 0.018 | 0.56 |

## Reference validation

On the analytic cases, each engine's own high-precision reference run (tight tolerances, capped step, Richardson-refined) is compared with the exact answer. This measures how trustworthy the converged-reference method is on the cases where we *cannot* check it.

| engine | analytic cases | median ref error/tol | worst ref error/tol | ref within tol/10 | Richardson-converged (all cases with a reference) |
|---|---|---|---|---|---|
| tspice | 65 | 1.65e-6 | 5.34e0 | 97% | 161/176 |
| ltspice | 65 | 6.09e-7 | 5.34e0 | 97% | 160/173 |
| ngspice | 60 | 4.47e-7 | 4.44e0 | 97% | 138/144 |

## Where TurboSpice loses on accuracy (21 case-engine pairs)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| buck_ideal_ccm_100k | power | ngspice | 2.41e1 | 2.63e-1 | consensus:ltspice+ngspice (unconverged) |
| buck_pmos1 | power | ngspice | 7.07e-1 | 1.12e-2 | single:ltspice |
| long_sine_rc | stiff | ngspice | 1.01e1 | 2.64e-1 | consensus:ngspice+ltspice |
| buck_ideal_ccm_500k | power | ngspice | 1.38e0 | 1.42e-1 | single:ltspice |
| adev_schmitt_relax | digital | ltspice | 1.99e1 | 2.13e0 | single:ltspice (unconverged) |
| ltra_pulse | stiff | ngspice | 8.19e-1 | 8.82e-2 | single:ngspice (step-capped fallback) |
| buck_vdmos | power | ngspice | 1.34e0 | 1.60e-1 | single:ltspice |
| boost_vdmos | power | ngspice | 6.33e-1 | 8.30e-2 | consensus:ltspice+ngspice |
| inductive_kick_snubber | stiff | ltspice | 1.38e0 | 2.04e-1 | single:ltspice |
| buck_mos1 | power | ngspice | 5.95e-1 | 9.20e-2 | single:ltspice |
| urc_pulse | stiff | ngspice | 1.04e0 | 1.69e-1 | consensus:ngspice+ltspice |
| boost_vdmos | power | ltspice | 6.33e-1 | 1.16e-1 | consensus:ltspice+ngspice |
| buck_sync | power | ngspice | 1.40e0 | 2.74e-1 | consensus:ltspice+ngspice (unconverged) |
| pfc_boost | power | ltspice | 6.96e-1 | 1.65e-1 | single:ltspice (unconverged) |
| adev_full_adder | digital | ltspice | 3.25e-1 | 8.34e-2 | single:ltspice |
| mc_divider | stiff | ltspice | 4.87e-1 | 1.46e-1 | analytic distribution |
| adev_ripple_counter4 | digital | ltspice | 8.73e-1 | 3.03e-1 | single:ltspice (unconverged) |
| relax_hardcomp | stiff | ltspice | 4.55e1 | 2.02e1 | single:ltspice |
| invchain_bsim3_20 | digital | ngspice | 3.43e0 | 1.58e0 | consensus:ngspice+ltspice |
| buck_sat_inductor | power | ltspice | 7.41e-1 | 3.47e-1 | single:ltspice |
| rtl_ring3 | analog | ltspice | 1.80e-1 | 8.52e-2 | consensus:ltspice+ngspice |

## Where TurboSpice wins on accuracy (67 case-engine pairs, top 25)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| cmos_opamp_openloop_ac | analog | ngspice | 1.18e-8 | 8.92e-1 | consensus:tspice+ltspice (incl. self) |
| bridge_tiny_rs_1m | stiff | ngspice | 4.78e-2 | 8.17e4 | consensus:ltspice+ngspice (step-capped fallback) |
| cmos_opamp_noise | acnoise | ngspice | 5.42e-6 | 8.24e-1 | consensus:tspice+ltspice (incl. self) |
| cmos_opamp_noise | acnoise | ltspice | 5.42e-6 | 2.58e-1 | consensus:tspice+ltspice (incl. self) |
| mos3_cs_ac | analog | ngspice | 6.44e-3 | 9.97e1 | consensus:tspice+ltspice (incl. self) |
| lna_mos_noise | acnoise | ngspice | 2.18e-2 | 2.45e2 | consensus:tspice+ltspice (incl. self) |
| inductive_kick_clamped | stiff | ngspice | 1.06e-2 | 1.08e2 | single:tspice (incl. self) |
| op_bjt_chain | stiff | ngspice | 5.00e-5 | 1.39e-1 | consensus:ltspice+ngspice (default runs) |
| bjt_cascode_ac | analog | ngspice | 1.06e-4 | 1.58e-1 | consensus:ltspice+ngspice |
| inductive_kick_clamped | stiff | ltspice | 1.06e-2 | 1.36e1 | single:tspice (incl. self) |
| bandgap_diode | analog | ngspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_diode | analog | ltspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_brokaw | analog | ngspice | 1.04e-3 | 5.79e-1 | consensus:ltspice+ngspice |
| voltage_doubler | power | ngspice | 2.76e1 | 1.45e4 | consensus:ngspice+ltspice |
| osc_astable_bjt | analog | ngspice | 4.64e-1 | 2.07e2 | consensus:ngspice+ltspice |
| bsrc_exp | stiff | ngspice | 2.06e-3 | 3.05e-1 | consensus:ltspice+ngspice |
| osc_relaxation | analog | ngspice | 1.44e0 | 1.25e2 | consensus:ltspice+ngspice |
| bsrc_exp | stiff | ltspice | 2.06e-3 | 1.79e-1 | consensus:ltspice+ngspice |
| bridge_rectifier | power | ngspice | 2.93e0 | 2.29e2 | consensus:ltspice+ngspice |
| switch_hyst | stiff | ngspice | 1.63e-2 | 1.14e0 | consensus:ltspice+ngspice |
| diode_iv_0 | analytic | ngspice | 1.07e-2 | 7.20e-1 | analytic |
| diode_iv_1 | analytic | ltspice | 1.03e-2 | 5.58e-1 | analytic |
| schmitt_bjt | stiff | ngspice | 6.67e-2 | 2.77e0 | consensus:ngspice+ltspice |
| diode_iv_1 | analytic | ngspice | 1.03e-2 | 3.84e-1 | analytic |
| buck_ideal_diode | power | ltspice | 8.52e-1 | 2.46e1 | single:ltspice (unconverged) |

## Failures (default runs)

| case | engine | status | message |
|---|---|---|---|
| buck_adev_loop | tspice | Fail |       "message": "operating point: failed to converge (direct Newton, gmin stepping, source stepping and pseudo-transient all failed)", /       "severity": "err |
| pfc_boost | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102262, timestep = 5e-19: trouble with dmod-instance d3 / run simulation(s) aborted |
| bridge_tiny_rs_1u | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102923, timestep = 6.25e-16: trouble with node "v1#branch" / run simulation(s) aborted |

## Physics checks (default runs, residual; 0 = exact)

| case | check | tspice | ltspice | ngspice |
|---|---|---|---|---|
| osc_astable_bjt | periodicity | 6.37e-4 | 8.05e-4 | 4.06e-1 |
| osc_colpitts | periodicity | 3.02e-3 | 4.89e-3 | 1.60e-2 |
| osc_phase_shift | periodicity | 1.39e-2 | 1.39e-2 | 1.72e-2 |
| osc_relaxation | periodicity | 1.73e-5 | 2.62e-3 | 7.25e-3 |
| osc_wien | periodicity | 2.11e-4 | 4.79e-4 | 3.20e-2 |
| rtl_ring3 | periodicity | 6.06e-4 | 3.14e-4 | 8.41e-3 |
| lc_tank_1000per | lc_energy | 1.70e-1 | 1.70e-1 | 1.80e-12 |
| lc_tank_100per | lc_energy | 1.82e-2 | 1.82e-2 | 3.31e-13 |
| rc_step_0 | charge | 1.22e-7 | 1.22e-7 | 5.00e-6 |
| rc_step_1 | charge | 2.87e-7 | 2.87e-7 | 6.16e-6 |
| rc_step_2 | charge | 2.64e-7 | 2.64e-7 | 5.00e-6 |
| rc_step_3 | charge | 5.80e-6 | 5.80e-6 | 1.57e-4 |
| rc_step_4 | charge | 2.76e-7 | 2.76e-7 | 6.92e-6 |
| adev_ring5 | periodicity | 4.81e-5 | 1.47e-7 | - |
| adev_schmitt_relax | periodicity | 4.29e-6 | 3.48e-5 | - |
| adev_schmitt_relax_trise | periodicity | 6.08e-6 | 1.93e-6 | - |
| ring_bsim3_11 | periodicity | 1.56e-3 | 1.56e-3 | 1.66e-3 |
| ring_bsim4_11 | periodicity | 5.75e-4 | 5.75e-4 | 5.43e-4 |
| ring_l1_11 | periodicity | 8.48e-6 | 4.19e-3 | 1.21e-1 |
| ring_l1_21 | periodicity | 9.37e-3 | 4.52e-3 | 2.39e-1 |
| ring_l1_5 | periodicity | 1.10e-4 | 1.55e-4 | 4.75e-2 |
| ring_l1_51 | periodicity | 8.01e-6 | 6.45e-3 | 2.52e-1 |
| ring_l3_11 | periodicity | 7.18e-3 | 3.97e-3 | 3.11e-2 |
| ring_l3_5 | periodicity | 2.12e-3 | 2.02e-3 | 8.08e-3 |
| ring_mesfet_5 | periodicity | - | - | - |
| boost_ideal_ccm | energy | 7.71e-4 | 4.85e-5 | 2.23e-4 |
| boost_ideal_ccm | kcl | 8.06e-17 | 1.65e-14 | 9.85e-16 |
| boost_ideal_ccm | periodicity | 4.01e-4 | 4.07e-4 | 4.09e-4 |
| boost_ideal_dcm | energy | 5.39e-3 | 3.03e-3 | 2.44e-3 |
| boost_ideal_dcm | kcl | 1.00e-16 | 1.73e-14 | 1.22e-15 |
| boost_ideal_dcm | periodicity | 1.29e-3 | 5.30e-2 | 1.85e-1 |
| buck_ideal_ccm_100k | energy | 1.87e-5 | 4.65e-5 | 5.42e-7 |
| buck_ideal_ccm_100k | kcl | 3.07e-14 | 2.89e-10 | 2.17e-11 |
| buck_ideal_ccm_100k | periodicity | 2.81e-9 | 3.81e-11 | 1.37e-10 |
| buck_ideal_ccm_500k | energy | 2.91e-5 | 2.18e-4 | 8.15e-6 |
| buck_ideal_ccm_500k | kcl | 6.97e-14 | 4.13e-10 | 5.80e-12 |
| buck_ideal_ccm_500k | periodicity | 2.13e-7 | 7.40e-8 | 5.52e-10 |
| buck_ideal_dcm | energy | 1.49e-3 | 1.17e-3 | 2.17e-3 |
| buck_ideal_dcm | kcl | 8.55e-10 | 1.06e-9 | 3.54e-11 |
| buck_ideal_dcm | periodicity | 1.28e-3 | 5.70e-3 | 1.63e-3 |
| buck_ideal_long | energy | 2.40e-5 | 1.15e-4 | 8.29e-7 |
| buck_ideal_long | kcl | 7.70e-10 | 2.80e-9 | 2.46e-11 |
| buck_ideal_long | periodicity | 2.01e-7 | 2.49e-8 | 8.74e-9 |
| buck_sync | kcl | 2.00e-14 | 1.09e-10 | 1.88e-10 |
| buck_sync | periodicity | 2.14e-7 | 5.97e-4 | 1.92e-7 |
| relax_hardcomp | periodicity | 6.19e-5 | 1.07e-4 | 2.95e-1 |

## Worst cases (plots)

### adev_ring5

![adev_ring5](plots/adev_ring5.png)

### relax_hardcomp

![relax_hardcomp](plots/relax_hardcomp.png)

### invchain_l3_20

![invchain_l3_20](plots/invchain_l3_20.png)

### rlc_series_q20p0

![rlc_series_q20p0](plots/rlc_series_q20p0.png)

### ring_l3_5

![ring_l3_5](plots/ring_l3_5.png)

### ring_l3_11

![ring_l3_11](plots/ring_l3_11.png)

### voltage_doubler

![voltage_doubler](plots/voltage_doubler.png)

### buck_ideal_ccm_100k

![buck_ideal_ccm_100k](plots/buck_ideal_ccm_100k.png)


## All cases

Error columns are error/tol (primary metric; <=1 is within tolerance). Time columns are seconds: wall time of the process for TurboSpice and ngspice, LTspice's own "Total elapsed time" (as run, emulated) for LTspice.

| case | cat | analysis | tol | reference (tspice) | tspice err/tol | tspice s | tspice pts | ltspice err/tol | ltspice s | ltspice pts | ngspice err/tol | ngspice s | ngspice pts |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cmos_opamp_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 5.42e-6 | 0.008 | 71 | 2.58e-1 | 0.114 | 71 | 8.24e-1 | 0.013 | 71 |
| diffpair_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 4.68e-5 | 0.008 | 81 | 4.68e-5 | 0.119 | 81 | 4.22e-2 | 0.018 | 81 |
| gyrator_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.03e-13 | 0.008 | 401 | 1.85e-13 | 0.182 | 401 | 3.69e-13 | 0.019 | 401 |
| jfet_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.63e-5 | 0.007 | 81 | 3.63e-5 | 0.113 | 81 | 6.71e-2 | 0.020 | 81 |
| laplace_lp2_ac | acnoise | Ac | 1e-3 | analytic | 5.09e-10 | 0.008 | 161 | 5.09e-10 | 0.101 | 161 | n/a | | |
| lc_lossy_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.28e-12 | 0.008 | 201 | 1.30e-12 | 0.093 | 201 | 1.29e-12 | 0.016 | 201 |
| lna_bjt_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.65e-3 | 0.008 | 101 | 2.65e-3 | 0.091 | 101 | 6.79e-2 | 0.011 | 101 |
| lna_bjt_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 2.47e-3 | 0.005 | 101 | 2.47e-3 | 0.085 | 101 | 6.30e-2 | 0.011 | 101 |
| lna_mos_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 2.18e-2 | 0.005 | 121 | 2.18e-2 | 0.086 | 121 | 2.45e2 | 0.013 | 121 |
| ltra_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.23e-11 | 0.007 | 401 | 1.05e-11 | 0.081 | 401 | 2.39e-11 | 0.014 | 401 |
| mesfet_cs_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.24e-11 | 0.005 | 121 | 2.39e-7 | 0.077 | 121 | 2.38e-7 | 0.010 | 121 |
| mesfet_cs_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.005 | 71 | 3.60e-5 | 0.081 | 71 | 6.81e-4 | 0.013 | 71 |
| ota_gmc_biquad_ac | acnoise | Ac | 1e-3 | analytic | 1.84e-13 | 0.005 | 241 | 6.29e-7 | 0.077 | 241 | n/a | | |
| ota_gmc_lowpass_ac | acnoise | Ac | 1e-3 | analytic | 1.06e-13 | 0.005 | 121 | 6.07e-7 | 0.070 | 121 | n/a | | |
| ota_noise | acnoise | Noise | 1e-3 | single:ltspice | 7.68e-6 | 0.005 | 71 | 7.68e-6 | 0.076 | 71 | n/a | | |
| twin_t_notch | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.06e-12 | 0.005 | 401 | 2.02e-12 | 0.087 | 401 | 1.44e-12 | 0.013 | 401 |
| urc_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.15e-11 | 0.005 | 141 | 1.15e-11 | 0.084 | 141 | 1.15e-11 | 0.013 | 141 |
| vbic_ce_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.50e-4 | 0.005 | 141 | 1.44e-3 | 0.099 | 141 | 2.07e-2 | 0.014 | 141 |
| vbic_ce_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 7.57e-3 | 0.005 | 71 | 7.47e-3 | 0.084 | 71 | 3.28e-3 | 0.011 | 71 |
| bandgap_brokaw | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.04e-3 | 0.005 | 34 | 1.88e-3 | 0.071 | 34 | 5.79e-1 | 0.010 | 34 |
| bandgap_diode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.48e-3 | 0.005 | 34 | 1.08e0 | 0.249 | 34 | 1.08e0 | 0.011 | 34 |
| bjt_cascode_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.06e-4 | 0.005 | 161 | 1.06e-4 | 0.074 | 161 | 1.58e-1 | 0.011 | 161 |
| bjt_ce_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 0 | 0.005 | 181 | 0 | 0.069 | 181 | 0 | 0.011 | 181 |
| bjt_ce_tran | analog | Tran | 1e-3 | contested | - | 0.005 | 1042 | - | 0.074 | 1042 | - | 0.011 | 208 |
| bjt_classab | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 9.53e-3 | 0.008 | 1050 | 8.78e-3 | 0.083 | 1050 | 2.52e-1 | 0.013 | 213 |
| bjt_diffpair_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 5.83e-6 | 0.005 | 301 | 1.03e-5 | 0.070 | 301 | 1.44e-4 | 0.011 | 301 |
| bjt_follower | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.02e-5 | 0.005 | 1042 | 1.03e-5 | 0.075 | 1042 | 2.23e-4 | 0.011 | 208 |
| cmos_opamp_follower | analog | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 1.77e0 | 0.008 | 1089 | 1.88e0 | 0.092 | 1089 | 5.73e0 | 0.010 | 266 |
| cmos_opamp_openloop_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 1.18e-8 | 0.005 | 181 | 4.00e-11 | 0.084 | 181 | 8.92e-1 | 0.011 | 181 |
| jfet_follower | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 5.17e-3 | 0.005 | 1042 | 5.17e-3 | 0.073 | 1042 | 4.03e-2 | 0.011 | 208 |
| mfb_bandpass_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 4.71e-13 | 0.005 | 251 | 4.61e-13 | 0.229 | 251 | 6.19e-13 | 0.010 | 251 |
| mirror_bjt_simple | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-6 | 0.005 | 201 | 1.44e-6 | 0.068 | 201 | 2.65e-3 | 0.011 | 201 |
| mirror_bjt_widlar | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.22e-5 | 0.005 | 201 | 1.22e-5 | 0.070 | 201 | 1.61e-3 | 0.015 | 201 |
| mirror_bjt_wilson | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.008 | 201 | 3.62e-5 | 0.092 | 201 | 2.44e-2 | 0.032 | 201 |
| mirror_mos_cascode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 4.25e-10 | 0.008 | 201 | 6.53e-9 | 0.201 | 201 | 4.21e-4 | 0.028 | 201 |
| mos1_cs_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-5 | 0.008 | 501 | 2.62e-3 | 0.264 | 501 | 2.62e-3 | 0.022 | 501 |
| mos3_cs_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 6.44e-3 | 0.008 | 141 | 6.44e-3 | 0.201 | 141 | 9.97e1 | 0.033 | 141 |
| opamp_integrator | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.03e-2 | 0.009 | 1053 | 2.03e-2 | 0.433 | 1053 | 3.50e-1 | 0.023 | 325 |
| opamp_noninv_g11 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 7.18e-4 | 0.010 | 1445 | 4.50e-3 | 0.402 | 1445 | 1.72e-2 | 0.029 | 212 |
| opamp_noninv_g2 | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 1.52e-4 | 0.011 | 1108 | 1.57e-4 | 0.758 | 1108 | 6.84e-3 | 0.024 | 211 |
| osc_astable_bjt | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 4.64e-1 | 0.022 | 1772 | 4.83e-1 | 0.156 | 1767 | 2.07e2 | 0.021 | 388 |
| osc_colpitts | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.41e1 | 0.033 | 5230 | 1.32e1 | 0.123 | 5124 | 5.22e1 | 0.018 | 1711 |
| osc_phase_shift | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e0 | 0.005 | 1063 | 2.06e0 | 0.429 | 1063 | 5.20e1 | 0.016 | 239 |
| osc_relaxation | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.44e0 | 0.008 | 1383 | 3.05e0 | 0.393 | 1578 | 1.25e2 | 0.023 | 275 |
| osc_wien | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 2.18e0 | 0.022 | 4997 | 2.05e0 | 0.342 | 5221 | 1.54e1 | 0.033 | 2327 |
| rtl_ring3 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.80e-1 | 0.010 | 1059 | 8.52e-2 | 0.084 | 1050 | 8.19e-1 | 0.011 | 216 |
| sallenkey_macro_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.69e-11 | 0.005 | 241 | 1.69e-11 | 0.239 | 241 | 1.70e-11 | 0.011 | 241 |
| state_variable_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 5.01e-9 | 0.005 | 161 | 5.01e-9 | 0.247 | 161 | 3.37e-9 | 0.011 | 161 |
| ac_rc_highpass | analytic | Ac | 1e-3 | analytic | 9.33e-14 | 0.005 | 181 | 1.23e-13 | 0.063 | 181 | 1.21e-13 | 0.011 | 181 |
| ac_rc_lowpass | analytic | Ac | 1e-3 | analytic | 9.85e-14 | 0.005 | 181 | 1.26e-13 | 0.063 | 181 | 9.77e-14 | 0.011 | 181 |
| ac_rlc_bandpass_q1 | analytic | Ac | 1e-3 | analytic | 3.59e-13 | 0.005 | 401 | 2.69e-13 | 0.065 | 401 | 2.50e-13 | 0.013 | 401 |
| ac_rlc_bandpass_q10 | analytic | Ac | 1e-3 | analytic | 1.27e-12 | 0.005 | 401 | 4.13e-13 | 0.073 | 401 | 3.67e-13 | 0.011 | 401 |
| ac_rlc_bandpass_q300 | analytic | Ac | 1e-3 | analytic | 8.57e-10 | 0.005 | 401 | 8.57e-10 | 0.075 | 401 | 8.57e-10 | 0.011 | 401 |
| ctrl_sources_op | analytic | Op | 1e-6 | analytic | 0 | 0.005 | 1 | 0 | 0.071 | 1 | 0 | 0.013 | 1 |
| diode_iv_0 | analytic | Dc | 1e-4 | analytic | 1.07e-2 | 0.005 | 201 | 1.95e-1 | 0.071 | 201 | 7.20e-1 | 0.014 | 201 |
| diode_iv_1 | analytic | Dc | 1e-4 | analytic | 1.03e-2 | 0.005 | 201 | 5.58e-1 | 0.081 | 201 | 3.84e-1 | 0.013 | 201 |
| diode_iv_2 | analytic | Dc | 1e-4 | analytic | 1.02e-2 | 0.005 | 201 | 2.21e-1 | 0.089 | 201 | 1.66e-1 | 0.018 | 201 |
| diode_res_0 | analytic | Dc | 1e-4 | analytic | 3.66e-3 | 0.008 | 121 | 4.29e-2 | 0.071 | 121 | 4.19e-2 | 0.011 | 121 |
| diode_res_1 | analytic | Dc | 1e-4 | analytic | 4.12e-3 | 0.006 | 121 | 5.04e-2 | 0.089 | 121 | 4.94e-2 | 0.016 | 121 |
| lc_butter3_ac | analytic | Ac | 1e-3 | analytic | 1.12e-9 | 0.008 | 201 | 1.12e-9 | 0.065 | 201 | 1.12e-9 | 0.011 | 201 |
| lc_butter3_step | analytic | Tran | 1e-3 | analytic | 2.23e-2 | 0.005 | 1066 | 2.23e-2 | 0.071 | 1066 | 5.26e-1 | 0.011 | 223 |
| lc_butter5_ac | analytic | Ac | 1e-3 | analytic | 7.08e-10 | 0.005 | 201 | 7.08e-10 | 0.069 | 201 | 7.08e-10 | 0.010 | 201 |
| lc_butter5_step | analytic | Tran | 1e-3 | analytic | 3.41e-2 | 0.005 | 1069 | 3.41e-2 | 0.073 | 1069 | 7.92e-1 | 0.013 | 226 |
| lc_butter7_ac | analytic | Ac | 1e-3 | analytic | 1.16e-9 | 0.005 | 201 | 1.16e-9 | 0.074 | 201 | 1.16e-9 | 0.023 | 201 |
| lc_butter9_ac | analytic | Ac | 1e-3 | analytic | 1.27e-9 | 0.009 | 201 | 1.27e-9 | 0.067 | 201 | 1.27e-9 | 0.010 | 201 |
| lc_cheby3_ac | analytic | Ac | 1e-3 | analytic | 7.97e-10 | 0.005 | 201 | 7.97e-10 | 0.066 | 201 | 7.97e-10 | 0.011 | 201 |
| lc_cheby5_ac | analytic | Ac | 1e-3 | analytic | 5.20e-10 | 0.005 | 201 | 5.20e-10 | 0.068 | 201 | 5.20e-10 | 0.021 | 201 |
| lc_cheby5_step | analytic | Tran | 1e-3 | analytic | 6.04e-2 | 0.010 | 1068 | 6.04e-2 | 0.093 | 1068 | 1.45e0 | 0.013 | 226 |
| lc_cheby7_ac | analytic | Ac | 1e-3 | analytic | 3.11e-10 | 0.005 | 201 | 3.11e-10 | 0.112 | 201 | 3.11e-10 | 0.024 | 201 |
| lc_tank_1000per | analytic | Tran | 1e-2 | analytic | 2.03e1 | 0.020 | 12912 | 2.05e1 | 0.112 | 12912 | 5.82e1 | 0.082 | 50017 |
| lc_tank_100per | analytic | Tran | 1e-2 | analytic | 1.58e1 | 0.005 | 1357 | 1.58e1 | 0.071 | 1357 | 2.74e1 | 0.018 | 5018 |
| lossy_integrator_step | analytic | Tran | 1e-3 | analytic | 4.26e-4 | 0.005 | 1054 | 4.26e-4 | 0.070 | 1054 | 1.46e-2 | 0.010 | 221 |
| noise_inv_amp | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 31 | 4.71e-4 | 0.063 | 31 | 1.74e-4 | 0.010 | 31 |
| noise_rc | analytic | Noise | 1e-3 | analytic | 4.84e-4 | 0.005 | 71 | 4.49e-4 | 0.063 | 71 | 1.66e-4 | 0.011 | 71 |
| noise_rc_network | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 61 | 4.71e-4 | 0.065 | 61 | 1.74e-4 | 0.011 | 61 |
| noise_rdivider | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 31 | 4.71e-4 | 0.061 | 31 | 1.74e-4 | 0.011 | 31 |
| opamp_1pole_noninv_ac | analytic | Ac | 1e-3 | analytic | 1.98e-13 | 0.005 | 161 | 1.31e-13 | 0.063 | 161 | 1.65e-13 | 0.011 | 161 |
| opamp_1pole_noninv_step | analytic | Tran | 1e-3 | analytic | 4.88e-5 | 0.005 | 1051 | 4.88e-5 | 0.070 | 1051 | 1.42e-3 | 0.011 | 218 |
| rc_ladder_ac_16 | analytic | Ac | 1e-3 | analytic | 1.95e-12 | 0.005 | 121 | 1.87e-12 | 0.067 | 121 | 1.84e-12 | 0.011 | 121 |
| rc_ladder_ac_4 | analytic | Ac | 1e-3 | analytic | 3.82e-13 | 0.005 | 121 | 4.07e-13 | 0.063 | 121 | 3.95e-13 | 0.011 | 121 |
| rc_ladder_tran_2 | analytic | Tran | 1e-3 | analytic | 1.67e-3 | 0.005 | 1055 | 1.67e-3 | 0.069 | 1055 | 3.68e-2 | 0.011 | 220 |
| rc_ladder_tran_3 | analytic | Tran | 1e-3 | analytic | 2.51e-3 | 0.005 | 1059 | 2.51e-3 | 0.068 | 1059 | 5.53e-2 | 0.011 | 221 |
| rc_ladder_tran_5 | analytic | Tran | 1e-3 | analytic | 3.52e-3 | 0.005 | 1065 | 3.52e-3 | 0.070 | 1065 | 6.95e-2 | 0.010 | 224 |
| rc_ladder_tran_8 | analytic | Tran | 1e-3 | analytic | 4.10e-3 | 0.005 | 1071 | 4.10e-3 | 0.071 | 1071 | 7.49e-2 | 0.010 | 229 |
| rc_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.005 | 1057 | 8.98e-4 | 0.068 | 1057 | 2.24e-2 | 0.011 | 222 |
| rc_step_1 | analytic | Tran | 1e-3 | analytic | 6.96e-4 | 0.005 | 1054 | 6.96e-4 | 0.067 | 1054 | 2.25e-2 | 0.011 | 220 |
| rc_step_2 | analytic | Tran | 1e-3 | analytic | 9.22e-4 | 0.005 | 1062 | 9.22e-4 | 0.068 | 1062 | 2.24e-2 | 0.011 | 222 |
| rc_step_3 | analytic | Tran | 1e-3 | analytic | 1.23e-3 | 0.005 | 1048 | 1.23e-3 | 0.068 | 1048 | 5.73e-2 | 0.011 | 216 |
| rc_step_4 | analytic | Tran | 1e-3 | analytic | 8.64e-4 | 0.005 | 1056 | 8.64e-4 | 0.068 | 1056 | 1.92e-2 | 0.010 | 218 |
| rgrid_op_10 | analytic | Op | 1e-6 | analytic | 6.25e-9 | 0.005 | 1 | 4.71e-9 | 0.105 | 1 | 1.39e-8 | 0.011 | 1 |
| rgrid_op_30 | analytic | Op | 1e-6 | analytic | 1.31e-7 | 0.010 | 1 | 1.68e-7 | 1.093 | 1 | 1.56e-7 | 0.018 | 1 |
| rl_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.005 | 1057 | 8.98e-4 | 0.068 | 1057 | 2.24e-2 | 0.011 | 222 |
| rl_step_1 | analytic | Tran | 1e-3 | analytic | 1.93e-2 | 0.005 | 1057 | 1.93e-2 | 0.069 | 1057 | 2.24e-2 | 0.011 | 222 |
| rl_step_2 | analytic | Tran | 1e-3 | analytic | 8.99e-4 | 0.005 | 1057 | 8.99e-4 | 0.069 | 1057 | 2.24e-2 | 0.011 | 222 |
| rlc_parallel_0 | analytic | Tran | 1e-3 | analytic | 2.45e-2 | 0.005 | 1063 | 2.45e-2 | 0.067 | 1063 | 5.98e-1 | 0.010 | 220 |
| rlc_parallel_1 | analytic | Tran | 1e-3 | analytic | 2.35e0 | 0.005 | 1072 | 2.35e0 | 0.069 | 1072 | 5.47e1 | 0.011 | 223 |
| rlc_series_q0p1 | analytic | Tran | 1e-3 | analytic | 1.81e-3 | 0.005 | 1063 | 1.81e-3 | 0.069 | 1063 | 1.38e-2 | 0.011 | 221 |
| rlc_series_q0p49 | analytic | Tran | 1e-3 | analytic | 9.15e-3 | 0.005 | 1062 | 9.15e-3 | 0.070 | 1062 | 1.95e-1 | 0.011 | 221 |
| rlc_series_q0p7071 | analytic | Tran | 1e-3 | analytic | 1.40e-2 | 0.005 | 1060 | 1.40e-2 | 0.069 | 1060 | 3.17e-1 | 0.011 | 221 |
| rlc_series_q20p0 | analytic | Tran | 1e-3 | analytic | 3.81e1 | 0.005 | 1233 | 3.81e1 | 0.071 | 1233 | 7.57e1 | 0.010 | 693 |
| rlc_series_q2p0 | analytic | Tran | 1e-3 | analytic | 5.10e-2 | 0.005 | 1063 | 5.10e-2 | 0.070 | 1063 | 1.25e0 | 0.010 | 220 |
| sallenkey_ac | analytic | Ac | 1e-3 | analytic | 6.41e-11 | 0.005 | 241 | 8.83e-11 | 0.061 | 241 | 2.03e-13 | 0.011 | 241 |
| sallenkey_step | analytic | Tran | 1e-3 | analytic | 4.70e-3 | 0.005 | 1057 | 4.70e-3 | 0.070 | 1057 | 1.16e-1 | 0.011 | 221 |
| tline_lowz | analytic | Tran | 3e-3 | analytic | 4.42e-2 | 0.005 | 1047 | 4.42e-2 | 0.069 | 1047 | 5.48e-13 | 0.010 | 214 |
| tline_matched | analytic | Tran | 3e-3 | analytic | 1.07e-12 | 0.005 | 1047 | 1.07e-12 | 0.067 | 1047 | 9.92e-13 | 0.013 | 214 |
| tline_mismatch | analytic | Tran | 3e-3 | analytic | 2.21e-2 | 0.007 | 1047 | 2.21e-2 | 0.069 | 1047 | 7.57e-13 | 0.011 | 214 |
| tline_open | analytic | Tran | 3e-3 | analytic | 1.09e-12 | 0.005 | 1047 | 1.06e-12 | 0.069 | 1047 | 9.31e-13 | 0.011 | 214 |
| adev_counter_div6 | digital | Tran | 1e-3 | single:ltspice | 9.47e-2 | 0.005 | 1099 | 1.04e-1 | 0.074 | 1099 | n/a | | |
| adev_full_adder | digital | Tran | 3e-3 | single:ltspice | 3.25e-1 | 0.005 | 1318 | 8.34e-2 | 0.076 | 1256 | n/a | | |
| adev_ring5 | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.47e2 | 0.008 | 1834 | 8.24e1 | 0.074 | 1486 | n/a | | |
| adev_ripple_counter4 | digital | Tran | 3e-3 | single:ltspice (unconverged) | 8.73e-1 | 0.008 | 1645 | 3.03e-1 | 0.079 | 1691 | n/a | | |
| adev_schmitt_relax | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.99e1 | 0.005 | 1108 | 2.13e0 | 0.070 | 1150 | n/a | | |
| adev_schmitt_relax_trise | digital | Tran | 1e-3 | single:ltspice (unconverged) | 4.42e0 | 0.005 | 1253 | 3.25e0 | 0.071 | 1146 | n/a | | |
| adev_sigma_delta | digital | Tran | 1e-3 | single:ltspice | 1.94e-2 | 0.008 | 2935 | 1.94e-2 | 0.080 | 2935 | n/a | | |
| adev_xor_phase | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.17e0 | 0.008 | 6215 | 3.08e0 | 0.082 | 4619 | n/a | | |
| inv_vtc_bsim3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.02e-5 | 0.005 | 501 | 2.95e-2 | 0.074 | 501 | 2.95e-2 | 0.010 | 501 |
| inv_vtc_l1 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.68e-5 | 0.005 | 501 | 3.20e-2 | 0.072 | 501 | 3.20e-2 | 0.011 | 501 |
| inv_vtc_l3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.14e-2 | 0.005 | 501 | 9.72e-2 | 0.072 | 501 | 1.52e-2 | 0.011 | 501 |
| invchain_bsim3_20 | digital | Tran | 3e-3 | consensus:ngspice+ltspice | 3.43e0 | 0.033 | 1047 | 3.43e0 | 0.105 | 1047 | 1.58e0 | 0.046 | 1544 |
| invchain_bsim4_20 | digital | Tran | 3e-3 | consensus:ltspice+ngspice | 4.49e-1 | 0.065 | 1047 | 4.57e-1 | 0.121 | 1047 | 2.57e-1 | 0.066 | 1544 |
| invchain_l1_100 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 6.83e0 | 0.301 | 2737 | 6.38e0 | 0.449 | 2865 | 5.38e1 | 0.110 | 1549 |
| invchain_l1_20 | digital | Tran | 3e-3 | consensus:tspice+ltspice (incl. self) | 1.88e0 | 0.030 | 1487 | 1.77e0 | 0.128 | 1504 | 1.86e1 | 0.023 | 1550 |
| invchain_l1_5 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 3.29e-1 | 0.008 | 1206 | 3.20e-1 | 0.088 | 1199 | 3.14e0 | 0.013 | 1547 |
| invchain_l3_20 | digital | Tran | 3e-3 | single:ngspice | 4.00e1 | 0.022 | 1165 | 3.95e1 | 0.103 | 1176 | 4.29e1 | 0.033 | 1544 |
| nand2_vtc | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.65e-5 | 0.005 | 501 | 2.19e-2 | 0.075 | 501 | 2.12e-2 | 0.011 | 501 |
| ring_bsim3_11 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 5.30e0 | 0.023 | 1042 | 5.29e0 | 0.097 | 1042 | 5.19e0 | 0.026 | 1008 |
| ring_bsim4_11 | digital | Tran | 1e-3 | consensus:ltspice+ngspice | 2.38e0 | 0.037 | 1042 | 2.37e0 | 0.107 | 1042 | 2.23e0 | 0.033 | 1008 |
| ring_l1_11 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 3.11e0 | 0.248 | 21281 | 2.95e0 | 0.382 | 19011 | 5.44e1 | 0.091 | 6673 |
| ring_l1_21 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 2.71e0 | 0.832 | 37877 | 2.89e0 | 1.122 | 36637 | 5.96e1 | 0.286 | 12540 |
| ring_l1_5 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 3.16e0 | 0.058 | 9732 | 2.66e0 | 0.164 | 9731 | 5.05e1 | 0.033 | 3135 |
| ring_l1_51 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 3.11e0 | 5.294 | 98607 | 4.02e0 | 4.645 | 78148 | 5.68e1 | 1.766 | 30842 |
| ring_l3_11 | digital | Tran | 1e-3 | single:ngspice | 2.78e1 | 0.085 | 6246 | 2.87e1 | 0.200 | 7017 | 7.80e1 | 0.043 | 2292 |
| ring_l3_5 | digital | Tran | 1e-3 | single:ngspice | 2.88e1 | 0.022 | 3041 | 2.85e1 | 0.104 | 2988 | 8.10e1 | 0.018 | 1080 |
| ring_mesfet_5 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 8.12e-4 | 0.007 | 1042 | 3.57e-4 | 0.081 | 1042 | 4.15e-3 | 0.016 | 2008 |
| sr_latch | digital | Tran | 3e-3 | contested | - | 0.010 | 1234 | - | 0.096 | 1267 | - | 0.025 | 6080 |
| boost_ideal_ccm | power | Tran | 3e-3 | single:ltspice | 4.03e-1 | 0.033 | 17592 | 6.89e-1 | 0.191 | 23678 | 3.01e-1 | 0.118 | 44675 |
| boost_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 9.24e-1 | 0.634 | 478109 | 9.98e-1 | 2.024 | 500505 | 1.05e0 | 0.894 | 298695 |
| boost_vdmos | power | Tran | 5e-3 | consensus:ltspice+ngspice | 6.33e-1 | 0.038 | 21665 | 1.16e-1 | 0.240 | 29384 | 8.30e-2 | 0.155 | 40779 |
| bridge_ideal_diode_lc | power | Tran | 1e-3 | single:ltspice | 1.84e0 | 0.008 | 1798 | 5.70e0 | 0.092 | 1629 | n/a | | |
| bridge_rectifier | power | Tran | 1e-3 | consensus:ltspice+ngspice | 2.93e0 | 0.008 | 1543 | 1.75e0 | 0.092 | 1419 | 2.29e2 | 0.015 | 249 |
| buck_adev_loop | power | Tran | 3e-3 | none | Fail | 0.972 | | 1.40e-2 | 0.856 | 57343 | n/a | | |
| buck_ideal_ccm_100k | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 2.41e1 | 0.022 | 9965 | 2.01e1 | 0.225 | 13791 | 2.63e-1 | 0.101 | 30689 |
| buck_ideal_ccm_500k | power | Tran | 3e-3 | single:ltspice | 1.38e0 | 0.025 | 9610 | 4.96e0 | 0.197 | 14074 | 1.42e-1 | 0.099 | 31456 |
| buck_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 1.75e1 | 0.457 | 303394 | 3.17e1 | 2.126 | 307733 | - | 0.663 | 185581 |
| buck_ideal_diode | power | Tran | 3e-3 | single:ltspice (unconverged) | 8.52e-1 | 0.018 | 8506 | 2.46e1 | 0.143 | 10931 | n/a | | |
| buck_ideal_long | power | Tran | 3e-3 | contested | - | 0.131 | 70917 | - | 1.830 | 95001 | - | 0.597 | 203179 |
| buck_mos1 | power | Tran | 5e-3 | single:ltspice | 5.95e-1 | 0.020 | 6848 | 5.85e-1 | 0.150 | 9535 | 9.20e-2 | 0.076 | 23587 |
| buck_pmos1 | power | Tran | 5e-3 | single:ltspice | 7.07e-1 | 0.018 | 6791 | 7.03e-1 | 0.163 | 9228 | 1.12e-2 | 0.071 | 23548 |
| buck_sat_inductor | power | Tran | 3e-3 | single:ltspice | 7.41e-1 | 0.028 | 12176 | 3.47e-1 | 0.195 | 15985 | n/a | | |
| buck_sync | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 1.40e0 | 0.025 | 9632 | 1.34e0 | 0.171 | 12471 | 2.74e-1 | 0.098 | 32649 |
| buck_vdmos | power | Tran | 5e-3 | single:ltspice | 1.34e0 | 0.035 | 16178 | 8.79e-1 | 0.240 | 22960 | 1.60e-1 | 0.134 | 30047 |
| buckboost_inv | power | Tran | 3e-3 | single:ltspice | 3.80e-1 | 0.025 | 15980 | 2.03e-1 | 0.212 | 24933 | - | 0.113 | 45309 |
| chan_core_inrush | power | Tran | 5e-3 | single:ltspice (step-capped fallback) | 2.89e0 | 0.005 | 1054 | 4.90e1 | 0.080 | 1054 | n/a | | |
| cuk | power | Tran | 5e-3 | single:ltspice | 1.24e-1 | 0.032 | 18233 | 1.60e-1 | 0.241 | 29310 | 1.33e-1 | 0.194 | 61554 |
| dickson_pump | power | Tran | 1e-3 | consensus:ngspice+ltspice | 1.48e-1 | 0.077 | 26920 | 2.53e-1 | 0.241 | 25202 | 3.15e-1 | 0.083 | 25302 |
| flyback_k098_snub | power | Tran | 5e-3 | single:ltspice | 1.14e0 | 2.111 | 925626 | 7.61e-1 | 6.717 | 1576839 | 7.41e0 | 3.254 | 914015 |
| flyback_k0999 | power | Tran | 5e-3 | contested | - | 1.482 | 901514 | - | 7.608 | 2157903 | - | 5.586 | 1664415 |
| igbt_chopper | power | Tran | 5e-3 | single:ltspice (step-capped fallback) | 7.18e-2 | 0.050 | 2541 | 3.89e-2 | 0.108 | 2195 | n/a | | |
| igbt_resistive | power | Tran | 1e-3 | single:ltspice | 4.15e-1 | 0.020 | 1337 | 3.64e-1 | 0.100 | 1194 | n/a | | |
| ldo_10u | power | Tran | 1e-3 | consensus:ltspice+ngspice | 1.25e-1 | 0.010 | 1066 | 1.25e-1 | 0.275 | 1067 | 2.90e-1 | 0.010 | 622 |
| ldo_1u | power | Tran | 1e-3 | consensus:ltspice+ngspice | 1.88e0 | 0.010 | 1170 | 1.87e0 | 0.276 | 1173 | 9.87e-1 | 0.011 | 697 |
| pfc_boost | power | Tran | 5e-3 | single:ltspice (unconverged) | 6.96e-1 | 1.503 | 680752 | 1.65e-1 | 3.892 | 716984 | Timestep | 0.377 | |
| voltage_doubler | power | Tran | 1e-3 | consensus:ngspice+ltspice | 2.76e1 | 0.008 | 2754 | 7.87e1 | 0.082 | 1916 | 1.45e4 | 0.010 | 224 |
| bridge_tiny_rs_1m | stiff | Tran | 5e-3 | consensus:ltspice+ngspice (step-capped fallback) | 4.78e-2 | 0.005 | 1457 | 4.80e-2 | 0.075 | 1331 | 8.17e4 | 0.010 | 263 |
| bridge_tiny_rs_1u | stiff | Tran | 5e-3 | single:ltspice (step-capped fallback) | 2.77e-2 | 0.008 | 1861 | 4.91e-2 | 0.282 | 6381 | Timestep | 0.011 | |
| bsrc_exp | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e-3 | 0.005 | 1573 | 1.79e-1 | 0.242 | 1573 | 3.05e-1 | 0.010 | 309 |
| inductive_kick_clamped | stiff | Tran | 1e-3 | single:tspice (incl. self) | 1.06e-2 | 0.005 | 1060 | 1.36e1 | 0.075 | 1066 | 1.08e2 | 0.011 | 246 |
| inductive_kick_snubber | stiff | Tran | 1e-3 | single:ltspice | 1.38e0 | 0.005 | 1058 | 2.04e-1 | 0.075 | 1061 | 7.09e0 | 0.011 | 244 |
| laplace_lp2_step | stiff | Tran | 1e-3 | analytic | 3.57e-2 | 0.005 | 1064 | 5.88e-1 | 0.100 | 1048 | n/a | | |
| long_sine_rc | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.01e1 | 0.018 | 36015 | 1.01e1 | 0.178 | 36015 | 2.64e-1 | 0.252 | 200012 |
| ltra_pulse | stiff | Tran | 3e-3 | single:ngspice (step-capped fallback) | 8.19e-1 | 0.037 | 1122 | 8.24e-1 | 1.625 | 1122 | 8.82e-2 | 0.178 | 4202 |
| mc_divider | stiff | Op | 1e0 | analytic distribution | 4.87e-1 | 0.008 | 400 | 1.46e-1 | 2.197 | 400 | n/a | | |
| mc_rc | stiff | Tran | 1e0 | analytic distribution | 1.42e-1 | 0.015 | 105000 | 3.02e-1 | 0.973 | 105000 | n/a | | |
| op_bjt_chain | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.00e-5 | 0.005 | 1 | 5.00e-5 | 0.075 | 1 | 1.39e-1 | 0.018 | 1 |
| op_bjt_flipflop | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.62e-5 | 0.005 | 1 | 5.62e-5 | 0.085 | 1 | 7.79e-4 | 0.027 | 1 |
| pnpn_latch | stiff | Tran | 1e-3 | contested | - | 0.011 | 1091 | - | 0.079 | 1083 | - | 0.010 | 246 |
| qcap_tank | stiff | Tran | 1e-3 | single:ltspice | 2.17e0 | 0.005 | 1059 | 6.21e0 | 0.074 | 1059 | n/a | | |
| rc_line_1000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.74e-3 | 0.083 | 1055 | 4.74e-3 | 0.197 | 1055 | 5.16e-3 | 0.090 | 1021 |
| rc_line_5000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.98e-3 | 0.440 | 1062 | 4.98e-3 | 0.754 | 1062 | 5.48e-3 | 0.424 | 1030 |
| rc_mesh_100 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 9.21e-4 | 1.663 | 1056 | 9.21e-4 | 72.007 | 1056 | 1.01e-3 | 113.407 | 1024 |
| rc_mesh_32 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.02e-3 | 0.100 | 1049 | 1.02e-3 | 1.207 | 1049 | 1.10e-3 | 1.096 | 1019 |
| rc_mesh_71 | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 9.95e-4 | 0.635 | 1053 | 9.96e-4 | 18.999 | 1053 | 1.10e-3 | 29.755 | 1022 |
| relax_hardcomp | stiff | Tran | 1e-3 | single:ltspice | 4.55e1 | 0.005 | 1151 | 2.02e1 | 0.237 | 1133 | - | 0.011 | 489 |
| schmitt_bjt | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 6.67e-2 | 0.008 | 1224 | 2.78e-2 | 0.081 | 1221 | 2.77e0 | 0.013 | 274 |
| step_rc_50 | stiff | Tran | 1e-3 | analytic | 2.13e-1 | 0.010 | 52900 | 2.13e-1 | 0.538 | 52900 | n/a | | |
| step_rlc_500 | stiff | Tran | 1e-3 | single:ltspice (unconverged) | 3.98e0 | 0.094 | 543607 | 3.98e0 | 5.050 | 543578 | n/a | | |
| stiff_two_tau | stiff | Tran | 1e-3 | analytic | 2.07e-4 | 0.005 | 1067 | 2.07e-4 | 0.071 | 1067 | 5.06e-3 | 0.011 | 231 |
| switch_hyst | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 1.63e-2 | 0.005 | 1248 | 3.80e-3 | 0.074 | 1274 | 1.14e0 | 0.011 | 286 |
| txl_pulse | stiff | Tran | 3e-3 | consensus:ltspice+ngspice | 3.90e-1 | 0.005 | 1046 | 3.81e-1 | 0.068 | 1046 | 3.12e-1 | 0.011 | 1232 |
| urc_pulse | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.04e0 | 0.005 | 1135 | 1.04e0 | 0.078 | 1135 | 1.69e-1 | 0.023 | 6055 |
| vbic_switch | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 1.84e-1 | 0.008 | 1069 | 2.24e-1 | 0.081 | 1064 | 2.09e-1 | 0.020 | 3044 |
