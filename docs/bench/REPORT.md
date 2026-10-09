# TurboSpice benchmark report

Generated 2026-10-08 20:40 PDT on Apple M5 Max (18 threads), macos by `cargo run --release -p tspice-bench`. Methodology: [METHODOLOGY.md](METHODOLOGY.md). Engine issues found: [ISSUES.md](ISSUES.md). Raw results: [REPORT.json](REPORT.json).

## Engines

| engine | available | version | note |
|---|---|---|---|
| tspice | yes | tspice 0.1.0 |  |
| ltspice | yes | LTspice 26.1.1 (Wine/CrossOver) | x86-64 Windows build under Wine + Rosetta 2. Timed by its own "Total elapsed time" (no Wine start-up); estimated Rosetta slow-down 1.53x (see Speed) |
| ngspice | yes | ngspice-47 : Circuit level simulation program |  |
| qspice | yes | QSPICE64 (Wine/CrossOver) | x86-64 Windows build (QSPICE64.exe) under Wine + Rosetta 2, run by `re/scripts/qspice-run`. Timed by its own "Total elapsed time" (no Wine start-up); the LTspice Rosetta slow-down estimate 1.53x is applied (see Speed). Scored only: it gets no reference runs and does not vote in the reference consensus (see METHODOLOGY.md) |
| xyce | no |  | not installable here: no Homebrew/conda package for macOS arm64; a source build needs Trilinos |

191 cases in 6 categories (65 with an analytic reference).

## Headline: TurboSpice vs each engine

| vs | scored cases | W / T / L | non-loss | accuracy verdict | robustness | physics W/T/L | speed (geomean time ratio, <1 = TurboSpice faster; as run / native x86 estimate) | TurboSpice faster in (as run) |
|---|---|---|---|---|---|---|---|---|
| ltspice | 180 | 19 / 151 / 10 | 94% | **at least as good** (non-loss 94% >= 90%, p_worse=0.97) | **more robust** (1 vs 2 failures) | 8/37/0 | 0.09 / 0.14 (188 cases; engine-reported time 0.02 / 0.04) | 99% |
| ngspice | 158 | 50 / 96 / 12 | 92% | **better** (W/T/L 50/96/12, sign test p=0.000) | **more robust** (0 vs 2 failures) | 15/24/3 | 0.66 (164 cases; engine-reported time 1.04) | 86% |
| qspice | 155 | 32 / 116 / 7 | 95% | **better** (W/T/L 32/116/7, sign test p=0.000) | **more robust** (0 vs 1 failures) | 19/22/1 | 0.11 / 0.18 (164 cases; engine-reported time 0.02 / 0.03) | 99% |

**Good enough (absolute)**: **no**. TurboSpice is within tolerance on 144 of 185 scored cases (78%), within 10x tolerance on 170 (92%), and silently wrong (>10x tolerance while reporting success) on 3 analytic cases. Criteria: >=80% within tol, >=95% within 10x tol, 0 wrong on analytic cases.

## Per-category scorecards

Per engine: runs OK / supported, scored cases within tolerance, median error/tol, mean accuracy rank (1 = best). Then TurboSpice vs each engine: W/T/L and speed ratio (geometric mean of time ratios, <1 = TurboSpice faster; for LTspice "as run / native x86 estimate", see Speed).

| category | cases | tspice ok | tspice good | tspice med err/tol | tspice rank | ltspice ok | ltspice good | ltspice med err/tol | ltspice rank | ngspice ok | ngspice good | ngspice med err/tol | ngspice rank | qspice ok | qspice good | qspice med err/tol | qspice rank | vs ltspice W/T/L | vs ltspice speed | vs ngspice W/T/L | vs ngspice speed | vs qspice W/T/L | vs qspice speed |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| acnoise | 19 | 19/19 | 19/19 | 5.42e-6 | 1.00 | 19/19 | 19/19 | 7.68e-6 | 1.05 | 15/15 | 14/15 | 3.28e-3 | 1.27 | 15/15 | 13/15 | 2.97e-3 | 1.67 | 1/18/0 | 0.08 / 0.13 | 2/13/0 | 0.67 | 4/11/0 | 0.07 / 0.11 |
| analog | 29 | 29/29 | 23/28 | 7.18e-4 | 1.07 | 29/29 | 22/28 | 2.62e-3 | 1.14 | 29/29 | 20/28 | 1.58e-1 | 2.29 | 29/29 | 20/28 | 1.44e-2 | 1.57 | 2/25/1 | 0.05 / 0.08 | 14/14/0 | 0.66 | 7/20/1 | 0.10 / 0.16 |
| analytic | 59 | 59/59 | 55/59 | 8.98e-4 | 1.00 | 59/59 | 55/59 | 8.98e-4 | 1.10 | 59/59 | 53/59 | 1.46e-2 | 1.63 | 59/59 | 55/59 | 2.44e-3 | 1.03 | 3/56/0 | 0.07 / 0.11 | 13/46/0 | 0.68 | 1/58/0 | 0.08 / 0.12 |
| digital | 28 | 28/28 | 11/27 | 2.38e0 | 1.15 | 28/28 | 11/24 | 2.13e0 | 1.08 | 20/20 | 6/19 | 5.19e0 | 2.05 | 20/20 | 6/16 | 3.26e0 | 1.94 | 1/20/3 | 0.16 / 0.24 | 9/9/1 | 0.91 | 7/9/0 | 0.22 / 0.34 |
| power | 28 | 27/28 | 14/25 | 7.87e-1 | 1.68 | 26/28 | 15/24 | 8.79e-1 | 1.83 | 20/21 | 14/18 | 2.90e-1 | 1.67 | 21/21 | 9/19 | 1.07e0 | 2.47 | 7/12/4 | 0.17 / 0.27 | 5/5/8 | 0.75 | 11/3/5 | 0.33 / 0.50 |
| stiff | 28 | 28/28 | 22/27 | 8.37e-2 | 1.22 | 28/28 | 21/27 | 1.79e-1 | 1.33 | 21/22 | 14/19 | 1.69e-1 | 2.00 | 20/21 | 15/18 | 6.29e-2 | 1.39 | 5/20/2 | 0.07 / 0.11 | 7/9/3 | 0.39 | 2/15/1 | 0.12 / 0.18 |
| **all** | 191 | 190/191 | 144/185 | 7.57e-3 | 1.16 | 189/191 | 143/181 | 1.93e-2 | 1.23 | 164/166 | 121/158 | 5.53e-2 | 1.81 | 164/165 | 118/155 | 1.70e-2 | 1.50 | 19/151/10 | 0.09 / 0.14 | 50/96/12 | 0.66 | 32/116/7 | 0.11 / 0.18 |

## Speed

TurboSpice and ngspice run natively (arm64) and are timed by the wall time of the whole process (parse, simulate, write the .raw). LTspice is a Windows x86-64 program; here it runs under Wine (CrossOver) with Rosetta 2 translating its code. It is timed by its own "Total elapsed time" from the .log, which leaves out the Wine and process start-up (about a second per run). What is left is still slowed down by the x86 emulation, so each LTspice ratio is given as a bracket: **as run** on this Mac, and the **native x86 estimate**, with LTspice's times divided by the emulation factor measured below (what LTspice would take natively on an x86 machine as fast as this one). Timed runs are made one at a time, interleaved case by case across the engines; the median 1-minute load average while they ran was 34.4 (90th percentile 46.3) on 18 hardware threads, because the machine was shared with other jobs. QSPICE (QSPICE64.exe) is also a Windows x86-64 program run the same way (Wine + Rosetta 2, timed by its own "Total elapsed time"); its ratios get the same bracket with the same emulation factor, which assumes its code suffers from Rosetta like the calibration code does.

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

Wine overhead on the 33 LTspice runs of this report (process wall time minus LTspice's elapsed time): median 1.03 s, 10th to 90th percentile 0.97 to 1.73 s. A least-squares fit over these runs gives process wall time = 1.20 s + 1.057 x elapsed time (the slope above 1 is the copy of the .raw out of the bottle).

Wine overhead on the 164 QSPICE runs of this report (process wall time minus QSPICE's elapsed time): median 0.81 s, 10th to 90th percentile 0.61 to 1.21 s. A least-squares fit over these runs gives process wall time = 0.89 s + 0.987 x elapsed time (the slope above 1 is the copy of the .qraw out of the bottle).

| TurboSpice vs | cases | geomean time ratio (as run / native x86 est.) | heavy cases: slower engine >= 0.1 s (as run / native x86 est.) | engine-reported time ratio | vs whole-process wall time (incl. Wine start-up) | TurboSpice faster in (as run) |
|---|---|---|---|---|---|---|
| ltspice | 188 | 0.09 / 0.14 | 0.07 / 0.10 (100 cases) | 0.02 / 0.04 | 0.01 | 99% |
| ngspice | 164 | 0.66 | 0.63 (24 cases) | 1.04 | 0.51 | 86% |
| qspice | 164 | 0.11 / 0.18 | 0.12 / 0.18 (108 cases) | 0.02 / 0.03 | 0.02 | 99% |

The engine-reported ratio compares TurboSpice's `simulate_ms` (simulation only) with the other engine's own clock. LTspice's elapsed time has a floor of several tens of milliseconds even for a one-resistor circuit, so on the many small cases the ratios mostly measure fixed per-run costs; the heavy-case column is the better measure of solver speed.

| case (15 longest) | tspice s | ltspice s | tspice / ltspice | ngspice s | tspice / ngspice | qspice s | tspice / qspice |
|---|---|---|---|---|---|---|---|
| rc_mesh_100 | 1.751 | 106.653 | 0.02 / 0.03 | 136.079 | 0.01 | 20.115 | 0.09 / 0.13 |
| rc_mesh_71 | 0.746 | 20.541 | 0.04 / 0.06 | 30.203 | 0.02 | 12.121 | 0.06 / 0.09 |
| flyback_k098_snub | 12.385 | 7.679 | 1.61 / 2.47 | 3.721 | 3.33 | 5.914 | 2.09 / 3.21 |
| ring_l1_51 | 8.346 | 7.236 | 1.15 / 1.77 | 5.027 | 1.66 | 11.152 | 0.75 / 1.15 |
| pfc_boost | 3.736 | 5.308 | 0.70 / 1.08 | - | - | 8.706 | 0.43 / 0.66 |
| flyback_k0999 | 5.115 | 8.453 | 0.61 / 0.93 | 6.851 | 0.75 | 0.924 | 5.53 / 8.48 |
| osc_phase_shift | 0.008 | 6.017 | 0.00 / 0.00 | 0.054 | 0.16 | 0.075 | 0.11 / 0.17 |
| step_rlc_500 | 0.146 | 4.675 | 0.03 / 0.05 | - | - | - | - |
| cuk | 0.133 | 4.446 | 0.03 / 0.05 | 0.152 | 0.88 | 0.244 | 0.55 / 0.84 |
| boost_ideal_dcm | 1.066 | 4.235 | 0.25 / 0.39 | 1.006 | 1.06 | 1.369 | 0.78 / 1.19 |
| rgrid_op_30 | 0.016 | 1.233 | 0.01 / 0.02 | 0.030 | 0.53 | 4.226 | 0.00 / 0.01 |
| rc_mesh_32 | 0.116 | 2.776 | 0.04 / 0.06 | 1.125 | 0.10 | 1.697 | 0.07 / 0.10 |
| sr_latch | 0.012 | 2.567 | 0.00 / 0.01 | 0.034 | 0.34 | 0.086 | 0.13 / 0.21 |
| mc_divider | 0.030 | 2.494 | 0.01 / 0.02 | - | - | - | - |
| ring_l1_21 | 1.273 | 1.425 | 0.89 / 1.37 | 0.641 | 1.99 | 1.929 | 0.66 / 1.01 |

## Reference validation

On the analytic cases, each engine's own high-precision reference run (tight tolerances, capped step, Richardson-refined) is compared with the exact answer. This measures how trustworthy the converged-reference method is on the cases where we *cannot* check it.

| engine | analytic cases | median ref error/tol | worst ref error/tol | ref within tol/10 | Richardson-converged (all cases with a reference) |
|---|---|---|---|---|---|
| tspice | 65 | 1.65e-6 | 5.34e0 | 97% | 167/184 |
| ltspice | 65 | 6.09e-7 | 5.34e0 | 97% | 157/170 |
| ngspice | 60 | 4.47e-7 | 4.44e0 | 97% | 138/144 |
| qspice | 0 | - | - | - | 0/0 |

## Where TurboSpice loses on accuracy (29 case-engine pairs)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| buck_mos1 | power | qspice | 5.89e-1 | 2.06e-3 | single:ltspice |
| buck_sync | power | ngspice | 2.55e1 | 2.37e-1 | consensus:ltspice+ngspice (unconverged) |
| buck_ideal_ccm_500k | power | ngspice | 1.13e1 | 1.42e-1 | single:ltspice |
| buck_pmos1 | power | ngspice | 7.04e-1 | 1.12e-2 | single:ltspice |
| long_sine_rc | stiff | ngspice | 1.01e1 | 2.64e-1 | consensus:ngspice+ltspice |
| buck_sync | power | ltspice | 2.55e1 | 1.37e0 | consensus:ltspice+ngspice (unconverged) |
| buck_ideal_ccm_100k | power | ngspice | 1.02e0 | 6.32e-2 | consensus:ltspice+ngspice (unconverged) |
| buck_vdmos | power | ngspice | 1.53e0 | 1.60e-1 | single:ltspice |
| adev_schmitt_relax | digital | ltspice | 1.99e1 | 2.13e0 | single:ltspice (unconverged) |
| ltra_pulse | stiff | ngspice | 8.19e-1 | 8.82e-2 | single:ngspice (step-capped fallback) |
| boost_vdmos | power | ngspice | 6.27e-1 | 8.30e-2 | consensus:ltspice+ngspice |
| long_sine_rc | stiff | qspice | 1.01e1 | 1.53e0 | consensus:ngspice+ltspice |
| buck_mos1 | power | ngspice | 5.89e-1 | 9.20e-2 | single:ltspice |
| urc_pulse | stiff | ngspice | 1.04e0 | 1.69e-1 | consensus:ngspice+ltspice |
| boost_vdmos | power | ltspice | 6.27e-1 | 1.16e-1 | consensus:ltspice+ngspice |
| dickson_pump | power | qspice | 1.72e-1 | 3.40e-2 | consensus:ngspice+ltspice |
| osc_wien | analog | qspice | 2.16e0 | 4.46e-1 | consensus:ngspice+ltspice |
| boost_vdmos | power | qspice | 6.27e-1 | 1.52e-1 | consensus:ltspice+ngspice |
| adev_full_adder | digital | ltspice | 3.24e-1 | 8.32e-2 | single:ltspice |
| buck_vdmos | power | qspice | 1.53e0 | 4.25e-1 | single:ltspice |
| mc_divider | stiff | ltspice | 4.87e-1 | 1.46e-1 | analytic distribution |
| buck_pmos1 | power | qspice | 7.04e-1 | 2.26e-1 | single:ltspice |
| adev_ripple_counter4 | digital | ltspice | 8.73e-1 | 3.03e-1 | single:ltspice (unconverged) |
| boost_ideal_ccm | power | ngspice | 7.72e-1 | 3.01e-1 | single:ltspice |
| bridge_tiny_rs_1u | stiff | ltspice | 1.14e-1 | 4.90e-2 | single:ltspice (step-capped fallback) |
| rtl_ring3 | analog | ltspice | 1.96e-1 | 8.52e-2 | consensus:ltspice+ngspice |
| buck_ideal_ccm_500k | power | ltspice | 1.13e1 | 4.95e0 | single:ltspice |
| igbt_resistive | power | ltspice | 7.99e-1 | 3.64e-1 | single:ltspice |
| invchain_bsim3_20 | digital | ngspice | 3.43e0 | 1.58e0 | consensus:ngspice+ltspice |

## Where TurboSpice wins on accuracy (101 case-engine pairs, top 25)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| cmos_opamp_openloop_ac | analog | qspice | 5.88e-11 | 8.92e-1 | consensus:tspice+ltspice (incl. self) |
| cmos_opamp_openloop_ac | analog | ngspice | 5.88e-11 | 8.92e-1 | consensus:tspice+ltspice (incl. self) |
| bandgap_brokaw | analog | qspice | 1.04e-3 | 1.28e4 | consensus:ltspice+ngspice |
| bridge_tiny_rs_1m | stiff | ngspice | 8.37e-2 | 8.17e4 | consensus:ltspice+ngspice (step-capped fallback) |
| cmos_opamp_noise | acnoise | ngspice | 5.42e-6 | 8.24e-1 | consensus:tspice+ltspice (incl. self) |
| cmos_opamp_noise | acnoise | qspice | 5.42e-6 | 7.81e-1 | consensus:tspice+ltspice (incl. self) |
| vbic_ce_noise | acnoise | qspice | 7.57e-3 | 4.12e2 | consensus:ltspice+ngspice |
| cmos_opamp_noise | acnoise | ltspice | 5.42e-6 | 2.58e-1 | consensus:tspice+ltspice (incl. self) |
| mos3_cs_ac | analog | ngspice | 6.44e-3 | 9.97e1 | consensus:tspice+ltspice (incl. self) |
| mos3_cs_ac | analog | qspice | 6.44e-3 | 9.97e1 | consensus:tspice+ltspice (incl. self) |
| lna_mos_noise | acnoise | qspice | 2.18e-2 | 2.45e2 | consensus:tspice+ltspice (incl. self) |
| lna_mos_noise | acnoise | ngspice | 2.18e-2 | 2.45e2 | consensus:tspice+ltspice (incl. self) |
| inductive_kick_clamped | stiff | qspice | 1.17e-2 | 1.22e2 | single:tspice (incl. self) |
| inductive_kick_clamped | stiff | ngspice | 1.17e-2 | 1.08e2 | single:tspice (incl. self) |
| op_bjt_chain | stiff | ngspice | 5.00e-5 | 1.39e-1 | consensus:ltspice+ngspice (default runs) |
| bjt_cascode_ac | analog | ngspice | 1.06e-4 | 1.58e-1 | consensus:ltspice+ngspice |
| inductive_kick_clamped | stiff | ltspice | 1.17e-2 | 1.36e1 | single:tspice (incl. self) |
| voltage_doubler | power | ngspice | 1.75e1 | 1.45e4 | consensus:ngspice+ltspice |
| bandgap_diode | analog | ngspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_diode | analog | ltspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_brokaw | analog | ngspice | 1.04e-3 | 5.79e-1 | consensus:ltspice+ngspice |
| osc_astable_bjt | analog | ngspice | 4.06e-1 | 2.07e2 | consensus:ngspice+ltspice |
| bsrc_exp | stiff | ngspice | 2.06e-3 | 3.05e-1 | consensus:ltspice+ngspice |
| bridge_rectifier | power | ngspice | 1.62e0 | 2.29e2 | consensus:ltspice+ngspice |
| switch_hyst | stiff | ngspice | 9.30e-3 | 1.14e0 | consensus:ltspice+ngspice |

## Failures (default runs)

| case | engine | status | message |
|---|---|---|---|
| buck_adev_loop | tspice | Fail |       "message": "operating point: failed to converge (direct Newton, gmin stepping, source stepping and pseudo-transient all failed)", /       "severity": "err |
| ldo_10u | ltspice | Timestep | Direct Newton iteration failed to find operating point. / Gmin stepping failed to find operating point. Use".option gminsteps=0" to skip all Gmin stepping. |
| ldo_1u | ltspice | Timestep | Direct Newton iteration failed to find operating point. / Gmin stepping failed to find operating point. Use".option gminsteps=0" to skip all Gmin stepping. |
| pfc_boost | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102262, timestep = 5e-19: trouble with dmod-instance d3 / run simulation(s) aborted |
| bridge_tiny_rs_1u | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102923, timestep = 6.25e-16: trouble with node "v1#branch" / run simulation(s) aborted |
| bridge_tiny_rs_1u | qspice | Timeout | timeout |

## Physics checks (default runs, residual; 0 = exact)

| case | check | tspice | ltspice | ngspice | qspice |
|---|---|---|---|---|---|
| osc_astable_bjt | periodicity | 6.06e-4 | 8.05e-4 | 4.06e-1 | 5.51e-2 |
| osc_colpitts | periodicity | 1.19e-3 | 4.89e-3 | 1.60e-2 | 6.22e-3 |
| osc_phase_shift | periodicity | 1.39e-2 | 1.39e-2 | 1.72e-2 | 1.39e-2 |
| osc_relaxation | periodicity | 1.73e-5 | 2.62e-3 | 7.25e-3 | 1.29e-4 |
| osc_wien | periodicity | 2.75e-4 | 4.79e-4 | 3.20e-2 | 1.27e-3 |
| rtl_ring3 | periodicity | 5.82e-4 | 3.14e-4 | 8.41e-3 | 5.03e-4 |
| lc_tank_1000per | lc_energy | 1.70e-1 | 1.70e-1 | 1.80e-12 | 2.90e-1 |
| lc_tank_100per | lc_energy | 1.82e-2 | 1.82e-2 | 3.31e-13 | 5.86e-2 |
| rc_step_0 | charge | 1.22e-7 | 1.22e-7 | 5.00e-6 | 6.95e-6 |
| rc_step_1 | charge | 2.87e-7 | 2.87e-7 | 6.16e-6 | 5.71e-5 |
| rc_step_2 | charge | 2.64e-7 | 2.64e-7 | 5.00e-6 | 8.02e-6 |
| rc_step_3 | charge | 5.80e-6 | 5.80e-6 | 1.57e-4 | 1.14e-4 |
| rc_step_4 | charge | 2.76e-7 | 2.76e-7 | 6.92e-6 | 2.82e-4 |
| adev_ring5 | periodicity | 4.81e-5 | 1.47e-7 | - | - |
| adev_schmitt_relax | periodicity | 4.29e-6 | 3.48e-5 | - | - |
| adev_schmitt_relax_trise | periodicity | 6.38e-6 | 1.93e-6 | - | - |
| ring_bsim3_11 | periodicity | 1.56e-3 | 1.56e-3 | 1.66e-3 | 2.04e-3 |
| ring_bsim4_11 | periodicity | 5.75e-4 | 5.75e-4 | 5.43e-4 | 5.56e-4 |
| ring_l1_11 | periodicity | 8.49e-6 | 4.19e-3 | 1.21e-1 | 1.72e-3 |
| ring_l1_21 | periodicity | 7.86e-3 | 4.52e-3 | 2.39e-1 | 6.46e-3 |
| ring_l1_5 | periodicity | 1.21e-4 | 1.55e-4 | 4.75e-2 | 2.18e-3 |
| ring_l1_51 | periodicity | 4.97e-6 | 6.45e-3 | 2.52e-1 | 8.88e-3 |
| ring_l3_11 | periodicity | 1.40e-3 | 3.97e-3 | 3.11e-2 | 7.03e-3 |
| ring_l3_5 | periodicity | 2.81e-3 | 2.02e-3 | 8.08e-3 | 2.52e-3 |
| ring_mesfet_5 | periodicity | - | - | - | - |
| boost_ideal_ccm | energy | 6.01e-5 | 4.85e-5 | 2.23e-4 | 3.24e-2 |
| boost_ideal_ccm | kcl | 8.06e-17 | 1.65e-14 | 9.85e-16 | 1.33e-16 |
| boost_ideal_ccm | periodicity | 4.08e-4 | 4.07e-4 | 4.09e-4 | 4.26e-4 |
| boost_ideal_dcm | energy | 4.18e-3 | 3.03e-3 | 2.44e-3 | 9.39e-3 |
| boost_ideal_dcm | kcl | 8.13e-17 | 1.73e-14 | 1.22e-15 | 1.10e-16 |
| boost_ideal_dcm | periodicity | 8.09e-2 | 5.30e-2 | 1.85e-1 | 2.05e-2 |
| buck_ideal_ccm_100k | energy | 3.23e-5 | 4.65e-5 | 5.42e-7 | 6.46e-3 |
| buck_ideal_ccm_100k | kcl | 2.02e-14 | 2.89e-10 | 2.17e-11 | 1.61e-10 |
| buck_ideal_ccm_100k | periodicity | 3.65e-11 | 3.81e-11 | 1.37e-10 | 6.20e-7 |
| buck_ideal_ccm_500k | energy | 8.74e-6 | 2.18e-4 | 8.15e-6 | 3.01e-3 |
| buck_ideal_ccm_500k | kcl | 4.53e-14 | 4.13e-10 | 5.80e-12 | 4.99e-11 |
| buck_ideal_ccm_500k | periodicity | 5.27e-9 | 7.40e-8 | 5.52e-10 | 5.37e-7 |
| buck_ideal_dcm | energy | 1.56e-3 | 1.17e-3 | 2.17e-3 | 2.90e-2 |
| buck_ideal_dcm | kcl | 4.08e-10 | 1.06e-9 | 3.54e-11 | 1.67e-10 |
| buck_ideal_dcm | periodicity | 1.10e-2 | 5.70e-3 | 1.63e-3 | 3.29e-1 |
| buck_ideal_long | energy | 2.29e-5 | 1.15e-4 | 8.29e-7 | 3.96e-3 |
| buck_ideal_long | kcl | 5.68e-9 | 2.80e-9 | 2.46e-11 | 5.19e-10 |
| buck_ideal_long | periodicity | 2.13e-13 | 2.49e-8 | 8.74e-9 | 2.25e-6 |
| buck_sync | kcl | 1.93e-14 | 1.09e-10 | 1.88e-10 | 4.10e-9 |
| buck_sync | periodicity | 1.92e-7 | 5.97e-4 | 1.92e-7 | 1.85e-6 |
| relax_hardcomp | periodicity | 8.02e-5 | 1.07e-4 | 2.95e-1 | 2.40e-4 |

## Worst cases (plots)

### adev_ring5

![adev_ring5](plots/adev_ring5.png)

### invchain_l3_20

![invchain_l3_20](plots/invchain_l3_20.png)

### rlc_series_q20p0

![rlc_series_q20p0](plots/rlc_series_q20p0.png)

### buck_ideal_diode

![buck_ideal_diode](plots/buck_ideal_diode.png)

### ring_l3_5

![ring_l3_5](plots/ring_l3_5.png)

### ring_l3_11

![ring_l3_11](plots/ring_l3_11.png)

### buck_sync

![buck_sync](plots/buck_sync.png)

### lc_tank_1000per

![lc_tank_1000per](plots/lc_tank_1000per.png)


## All cases

Error columns are error/tol (primary metric; <=1 is within tolerance). Time columns are seconds: wall time of the process for TurboSpice and ngspice, LTspice's own "Total elapsed time" (as run, emulated) for LTspice.

| case | cat | analysis | tol | reference (tspice) | tspice err/tol | tspice s | tspice pts | ltspice err/tol | ltspice s | ltspice pts | ngspice err/tol | ngspice s | ngspice pts | qspice err/tol | qspice s | qspice pts |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cmos_opamp_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 5.42e-6 | 0.015 | 71 | 2.58e-1 | 1.842 | 71 | 8.24e-1 | 0.029 | 71 | 7.81e-1 | 0.099 | 70 |
| diffpair_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 4.68e-5 | 0.013 | 81 | 4.68e-5 | 0.080 | 81 | 4.22e-2 | 0.015 | 81 | 7.46e-4 | 0.100 | 80 |
| gyrator_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.03e-13 | 0.010 | 401 | 1.85e-13 | 0.077 | 401 | 3.69e-13 | 0.012 | 401 | 4.26e-13 | 0.124 | 401 |
| jfet_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.63e-5 | 0.009 | 81 | 3.63e-5 | 0.081 | 81 | 6.71e-2 | 0.013 | 81 | 5.96e-2 | 0.121 | 80 |
| laplace_lp2_ac | acnoise | Ac | 1e-3 | analytic | 5.09e-10 | 0.009 | 161 | 5.09e-10 | 0.112 | 161 | n/a | | | n/a | | |
| lc_lossy_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.28e-12 | 0.007 | 201 | 1.30e-12 | 0.069 | 201 | 1.29e-12 | 0.013 | 201 | 2.97e-3 | 0.125 | 200 |
| lna_bjt_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.65e-3 | 0.010 | 101 | 2.65e-3 | 0.077 | 101 | 6.79e-2 | 0.013 | 101 | 2.19e-1 | 0.122 | 101 |
| lna_bjt_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 2.47e-3 | 0.009 | 101 | 2.47e-3 | 0.206 | 101 | 6.30e-2 | 0.012 | 101 | 6.27e-2 | 0.125 | 101 |
| lna_mos_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 2.18e-2 | 0.006 | 121 | 2.18e-2 | 0.108 | 121 | 2.45e2 | 0.013 | 121 | 2.45e2 | 0.122 | 121 |
| ltra_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.23e-11 | 0.010 | 401 | 1.05e-11 | 0.117 | 401 | 2.39e-11 | 0.031 | 401 | 2.95e-12 | 0.122 | 401 |
| mesfet_cs_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.29e-11 | 0.019 | 121 | 2.39e-7 | 0.128 | 121 | 2.38e-7 | 0.025 | 121 | 1.18e-6 | 0.262 | 121 |
| mesfet_cs_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.010 | 71 | 3.60e-5 | 0.136 | 71 | 6.81e-4 | 0.030 | 71 | 5.14e-4 | 0.125 | 70 |
| ota_gmc_biquad_ac | acnoise | Ac | 1e-3 | analytic | 1.84e-13 | 0.010 | 241 | 6.29e-7 | 0.121 | 241 | n/a | | | n/a | | |
| ota_gmc_lowpass_ac | acnoise | Ac | 1e-3 | analytic | 1.06e-13 | 0.008 | 121 | 6.07e-7 | 0.122 | 121 | n/a | | | n/a | | |
| ota_noise | acnoise | Noise | 1e-3 | single:ltspice | 7.68e-6 | 0.008 | 71 | 7.68e-6 | 0.067 | 71 | n/a | | | n/a | | |
| twin_t_notch | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.06e-12 | 0.010 | 401 | 2.02e-12 | 0.198 | 401 | 1.44e-12 | 0.012 | 401 | 1.50e-12 | 0.720 | 401 |
| urc_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.15e-11 | 0.009 | 141 | 1.15e-11 | 0.066 | 141 | 1.15e-11 | 0.010 | 141 | 1.15e-11 | 0.212 | 141 |
| vbic_ce_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.50e-4 | 0.009 | 141 | 1.44e-3 | 0.069 | 141 | 2.07e-2 | 0.013 | 141 | 2.07e-2 | 0.123 | 141 |
| vbic_ce_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 7.57e-3 | 0.010 | 71 | 7.47e-3 | 0.077 | 71 | 3.28e-3 | 0.010 | 71 | 4.12e2 | 0.078 | 70 |
| bandgap_brokaw | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.04e-3 | 0.010 | 34 | 1.88e-3 | 0.070 | 34 | 5.79e-1 | 0.013 | 34 | 1.28e4 | 0.144 | 34 |
| bandgap_diode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.48e-3 | 0.009 | 34 | 1.08e0 | 0.260 | 34 | 1.08e0 | 0.013 | 34 | 2.88e-2 | 0.140 | 34 |
| bjt_cascode_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.06e-4 | 0.009 | 161 | 1.06e-4 | 0.075 | 161 | 1.58e-1 | 0.012 | 161 | 2.11e-3 | 0.150 | 161 |
| bjt_ce_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 0 | 0.008 | 181 | 0 | 0.067 | 181 | 0 | 0.012 | 181 | 0 | 0.164 | 181 |
| bjt_ce_tran | analog | Tran | 1e-3 | contested | - | 0.009 | 1042 | - | 0.072 | 1042 | - | 0.011 | 208 | - | 0.137 | 1051 |
| bjt_classab | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 9.53e-3 | 0.016 | 1050 | 8.78e-3 | 0.081 | 1050 | 2.52e-1 | 0.012 | 213 | 6.23e-2 | 0.124 | 1050 |
| bjt_diffpair_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 5.83e-6 | 0.012 | 301 | 1.03e-5 | 0.067 | 301 | 1.44e-4 | 0.015 | 301 | 1.08e-4 | 0.100 | 301 |
| bjt_follower | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.02e-5 | 0.010 | 1042 | 1.03e-5 | 0.080 | 1042 | 2.23e-4 | 0.012 | 208 | 2.85e-4 | 0.094 | 1042 |
| cmos_opamp_follower | analog | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 1.77e0 | 0.015 | 1089 | 1.88e0 | 0.094 | 1089 | 5.73e0 | 0.012 | 266 | 1.89e0 | 0.099 | 1121 |
| cmos_opamp_openloop_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 5.88e-11 | 0.009 | 181 | 3.55e-11 | 0.100 | 181 | 8.92e-1 | 0.011 | 181 | 8.92e-1 | 0.095 | 181 |
| jfet_follower | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 5.17e-3 | 0.009 | 1042 | 5.17e-3 | 0.198 | 1042 | 4.03e-2 | 0.011 | 208 | 1.44e-2 | 0.080 | 1042 |
| mfb_bandpass_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 4.71e-13 | 0.008 | 251 | 4.61e-13 | 0.261 | 251 | 6.19e-13 | 0.013 | 251 | 3.42e-12 | 0.086 | 250 |
| mirror_bjt_simple | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-6 | 0.009 | 201 | 1.44e-6 | 0.102 | 201 | 2.65e-3 | 0.013 | 201 | 2.79e-5 | 0.081 | 201 |
| mirror_bjt_widlar | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.22e-5 | 0.009 | 201 | 1.22e-5 | 0.081 | 201 | 1.61e-3 | 0.011 | 201 | 2.37e-4 | 0.089 | 201 |
| mirror_bjt_wilson | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.009 | 201 | 3.62e-5 | 0.284 | 201 | 2.44e-2 | 0.012 | 201 | 7.04e-4 | 0.083 | 201 |
| mirror_mos_cascode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 4.25e-10 | 0.007 | 201 | 6.53e-9 | 0.079 | 201 | 4.21e-4 | 0.012 | 201 | 2.37e-6 | 0.083 | 201 |
| mos1_cs_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-5 | 0.009 | 501 | 2.62e-3 | 0.111 | 501 | 2.62e-3 | 0.014 | 501 | 9.21e-8 | 0.087 | 501 |
| mos3_cs_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 6.44e-3 | 0.006 | 141 | 6.44e-3 | 0.235 | 141 | 9.97e1 | 0.014 | 141 | 9.97e1 | 0.083 | 141 |
| opamp_integrator | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.03e-2 | 0.009 | 1053 | 2.03e-2 | 0.404 | 1053 | 3.50e-1 | 0.013 | 325 | 5.52e-1 | 0.087 | 1159 |
| opamp_noninv_g11 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 7.18e-4 | 0.009 | 1445 | 4.50e-3 | 0.256 | 1445 | 1.72e-2 | 0.015 | 212 | 8.08e-4 | 0.081 | 1048 |
| opamp_noninv_g2 | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 1.52e-4 | 0.009 | 1108 | 1.57e-4 | 0.381 | 1108 | 6.84e-3 | 0.016 | 211 | 1.42e-4 | 0.073 | 1048 |
| osc_astable_bjt | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 4.06e-1 | 0.021 | 1799 | 4.83e-1 | 0.313 | 1767 | 2.07e2 | 0.018 | 388 | 3.92e0 | 0.089 | 1590 |
| osc_colpitts | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.47e1 | 0.035 | 5414 | 1.32e1 | 0.109 | 5124 | 5.22e1 | 0.038 | 1711 | 1.82e1 | 0.089 | 4019 |
| osc_phase_shift | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e0 | 0.008 | 1063 | 2.06e0 | 6.017 | 1063 | 5.20e1 | 0.054 | 239 | 2.06e0 | 0.075 | 1093 |
| osc_relaxation | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.44e0 | 0.009 | 1383 | 3.05e0 | 1.139 | 1578 | 1.25e2 | 0.021 | 275 | 1.81e1 | 0.078 | 1151 |
| osc_wien | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 2.16e0 | 0.016 | 4979 | 2.05e0 | 1.343 | 5221 | 1.54e1 | 0.073 | 2327 | 4.46e-1 | 0.092 | 4020 |
| rtl_ring3 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.96e-1 | 0.014 | 1054 | 8.52e-2 | 0.617 | 1050 | 8.19e-1 | 0.017 | 216 | 2.36e1 | 0.080 | 1035 |
| sallenkey_macro_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.69e-11 | 0.007 | 241 | 1.69e-11 | 0.560 | 241 | 1.70e-11 | 0.015 | 241 | 1.70e-11 | 0.076 | 240 |
| state_variable_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 5.01e-9 | 0.008 | 161 | 5.01e-9 | 0.347 | 161 | 3.37e-9 | 0.016 | 161 | 3.81e-9 | 0.242 | 160 |
| ac_rc_highpass | analytic | Ac | 1e-3 | analytic | 9.33e-14 | 0.006 | 181 | 1.23e-13 | 0.484 | 181 | 1.21e-13 | 0.023 | 181 | 2.22e-11 | 0.073 | 181 |
| ac_rc_lowpass | analytic | Ac | 1e-3 | analytic | 9.85e-14 | 0.009 | 181 | 1.26e-13 | 0.082 | 181 | 9.77e-14 | 0.010 | 181 | 9.73e-14 | 0.068 | 181 |
| ac_rlc_bandpass_q1 | analytic | Ac | 1e-3 | analytic | 3.59e-13 | 0.009 | 401 | 2.69e-13 | 0.071 | 401 | 2.50e-13 | 0.011 | 401 | 3.38e-4 | 0.075 | 400 |
| ac_rlc_bandpass_q10 | analytic | Ac | 1e-3 | analytic | 1.27e-12 | 0.009 | 401 | 4.13e-13 | 0.078 | 401 | 3.67e-13 | 0.012 | 401 | 4.58e-4 | 0.079 | 400 |
| ac_rlc_bandpass_q300 | analytic | Ac | 1e-3 | analytic | 8.57e-10 | 0.006 | 401 | 8.57e-10 | 0.067 | 401 | 8.57e-10 | 0.011 | 401 | 1.17e-3 | 0.079 | 400 |
| ctrl_sources_op | analytic | Op | 1e-6 | analytic | 0 | 0.006 | 1 | 0 | 0.067 | 1 | 0 | 0.012 | 1 | 0 | 0.083 | 1 |
| diode_iv_0 | analytic | Dc | 1e-4 | analytic | 1.07e-2 | 0.007 | 201 | 1.95e-1 | 0.071 | 201 | 7.20e-1 | 0.012 | 201 | 6.17e-7 | 0.098 | 201 |
| diode_iv_1 | analytic | Dc | 1e-4 | analytic | 1.03e-2 | 0.007 | 201 | 5.58e-1 | 0.107 | 201 | 3.84e-1 | 0.012 | 201 | 4.59e-8 | 0.083 | 201 |
| diode_iv_2 | analytic | Dc | 1e-4 | analytic | 1.02e-2 | 0.007 | 201 | 2.21e-1 | 0.179 | 201 | 1.66e-1 | 0.012 | 201 | 1.36e-6 | 0.076 | 201 |
| diode_res_0 | analytic | Dc | 1e-4 | analytic | 3.66e-3 | 0.009 | 121 | 4.29e-2 | 0.065 | 121 | 4.19e-2 | 0.012 | 121 | 2.44e-8 | 0.073 | 121 |
| diode_res_1 | analytic | Dc | 1e-4 | analytic | 4.12e-3 | 0.008 | 121 | 5.04e-2 | 0.068 | 121 | 4.94e-2 | 0.011 | 121 | 6.26e-9 | 0.087 | 121 |
| lc_butter3_ac | analytic | Ac | 1e-3 | analytic | 1.12e-9 | 0.009 | 201 | 1.12e-9 | 0.068 | 201 | 1.12e-9 | 0.012 | 201 | 2.95e-3 | 0.088 | 200 |
| lc_butter3_step | analytic | Tran | 1e-3 | analytic | 2.23e-2 | 0.008 | 1066 | 2.23e-2 | 0.073 | 1066 | 5.26e-1 | 0.011 | 223 | 2.80e-2 | 0.095 | 1060 |
| lc_butter5_ac | analytic | Ac | 1e-3 | analytic | 7.08e-10 | 0.010 | 201 | 7.08e-10 | 0.067 | 201 | 7.08e-10 | 0.014 | 201 | 2.44e-3 | 0.085 | 200 |
| lc_butter5_step | analytic | Tran | 1e-3 | analytic | 3.41e-2 | 0.016 | 1069 | 3.41e-2 | 0.100 | 1069 | 7.92e-1 | 0.015 | 226 | 3.51e-2 | 0.081 | 1064 |
| lc_butter7_ac | analytic | Ac | 1e-3 | analytic | 1.16e-9 | 0.010 | 201 | 1.16e-9 | 0.302 | 201 | 1.16e-9 | 0.018 | 201 | 2.58e-3 | 0.078 | 200 |
| lc_butter9_ac | analytic | Ac | 1e-3 | analytic | 1.27e-9 | 0.009 | 201 | 1.27e-9 | 0.067 | 201 | 1.27e-9 | 0.010 | 201 | 2.67e-3 | 0.071 | 200 |
| lc_cheby3_ac | analytic | Ac | 1e-3 | analytic | 7.97e-10 | 0.009 | 201 | 7.97e-10 | 0.065 | 201 | 7.97e-10 | 0.012 | 201 | 2.70e-3 | 0.094 | 200 |
| lc_cheby5_ac | analytic | Ac | 1e-3 | analytic | 5.20e-10 | 0.007 | 201 | 5.20e-10 | 0.063 | 201 | 5.20e-10 | 0.012 | 201 | 2.02e-3 | 0.094 | 200 |
| lc_cheby5_step | analytic | Tran | 1e-3 | analytic | 6.04e-2 | 0.010 | 1068 | 6.04e-2 | 0.071 | 1068 | 1.45e0 | 0.011 | 226 | 5.86e-2 | 0.228 | 1061 |
| lc_cheby7_ac | analytic | Ac | 1e-3 | analytic | 3.11e-10 | 0.008 | 201 | 3.11e-10 | 0.065 | 201 | 3.11e-10 | 0.010 | 201 | 2.33e-3 | 0.101 | 200 |
| lc_tank_1000per | analytic | Tran | 1e-2 | analytic | 2.04e1 | 0.018 | 12912 | 2.05e1 | 0.109 | 12912 | 5.82e1 | 0.083 | 50017 | 1.12e1 | 0.114 | 11472 |
| lc_tank_100per | analytic | Tran | 1e-2 | analytic | 1.58e1 | 0.009 | 1357 | 1.58e1 | 0.072 | 1357 | 2.74e1 | 0.017 | 5018 | 4.79e1 | 0.108 | 1241 |
| lossy_integrator_step | analytic | Tran | 1e-3 | analytic | 4.26e-4 | 0.007 | 1054 | 4.26e-4 | 0.069 | 1054 | 1.46e-2 | 0.011 | 221 | 1.74e-2 | 0.116 | 1067 |
| noise_inv_amp | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.007 | 31 | 4.71e-4 | 0.063 | 31 | 1.74e-4 | 0.011 | 31 | 0 | 0.116 | 30 |
| noise_rc | analytic | Noise | 1e-3 | analytic | 4.84e-4 | 0.009 | 71 | 4.49e-4 | 0.087 | 71 | 1.66e-4 | 0.011 | 71 | 1.55e-13 | 0.117 | 70 |
| noise_rc_network | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.008 | 61 | 4.71e-4 | 0.178 | 61 | 1.74e-4 | 0.009 | 61 | 9.64e-13 | 0.108 | 60 |
| noise_rdivider | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.007 | 31 | 4.71e-4 | 0.063 | 31 | 1.74e-4 | 0.011 | 31 | 0 | 0.112 | 30 |
| opamp_1pole_noninv_ac | analytic | Ac | 1e-3 | analytic | 1.98e-13 | 0.006 | 161 | 1.31e-13 | 0.064 | 161 | 1.65e-13 | 0.011 | 161 | 1.31e-13 | 0.110 | 161 |
| opamp_1pole_noninv_step | analytic | Tran | 1e-3 | analytic | 4.88e-5 | 0.009 | 1051 | 4.88e-5 | 0.070 | 1051 | 1.42e-3 | 0.012 | 218 | 2.68e-2 | 0.115 | 1054 |
| rc_ladder_ac_16 | analytic | Ac | 1e-3 | analytic | 1.95e-12 | 0.008 | 121 | 1.87e-12 | 0.068 | 121 | 1.84e-12 | 0.013 | 121 | 1.91e-12 | 0.115 | 121 |
| rc_ladder_ac_4 | analytic | Ac | 1e-3 | analytic | 3.82e-13 | 0.010 | 121 | 4.07e-13 | 0.063 | 121 | 3.95e-13 | 0.012 | 121 | 3.83e-13 | 0.122 | 121 |
| rc_ladder_tran_2 | analytic | Tran | 1e-3 | analytic | 1.67e-3 | 0.009 | 1055 | 1.67e-3 | 0.074 | 1055 | 3.68e-2 | 0.013 | 220 | 2.10e-2 | 0.121 | 1058 |
| rc_ladder_tran_3 | analytic | Tran | 1e-3 | analytic | 2.51e-3 | 0.010 | 1059 | 2.51e-3 | 0.071 | 1059 | 5.53e-2 | 0.012 | 221 | 1.14e-2 | 0.117 | 1056 |
| rc_ladder_tran_5 | analytic | Tran | 1e-3 | analytic | 3.52e-3 | 0.009 | 1065 | 3.52e-3 | 0.080 | 1065 | 6.95e-2 | 0.013 | 224 | 5.56e-3 | 0.113 | 1065 |
| rc_ladder_tran_8 | analytic | Tran | 1e-3 | analytic | 4.10e-3 | 0.010 | 1071 | 4.10e-3 | 0.092 | 1071 | 7.49e-2 | 0.013 | 229 | 3.48e-3 | 0.115 | 1068 |
| rc_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.009 | 1057 | 8.98e-4 | 0.469 | 1057 | 2.24e-2 | 0.011 | 222 | 1.47e-3 | 0.217 | 1065 |
| rc_step_1 | analytic | Tran | 1e-3 | analytic | 6.96e-4 | 0.010 | 1054 | 6.96e-4 | 0.724 | 1054 | 2.25e-2 | 0.011 | 220 | 1.70e-2 | 0.116 | 1055 |
| rc_step_2 | analytic | Tran | 1e-3 | analytic | 9.22e-4 | 0.010 | 1062 | 9.22e-4 | 0.766 | 1062 | 2.24e-2 | 0.012 | 222 | 1.56e-3 | 0.109 | 1080 |
| rc_step_3 | analytic | Tran | 1e-3 | analytic | 1.23e-3 | 0.007 | 1048 | 1.23e-3 | 0.785 | 1048 | 5.73e-2 | 0.014 | 216 | 3.12e-2 | 0.115 | 1053 |
| rc_step_4 | analytic | Tran | 1e-3 | analytic | 8.64e-4 | 0.008 | 1056 | 8.64e-4 | 0.678 | 1056 | 1.92e-2 | 0.012 | 218 | 7.43e-2 | 0.115 | 1055 |
| rgrid_op_10 | analytic | Op | 1e-6 | analytic | 6.25e-9 | 0.008 | 1 | 4.71e-9 | 0.190 | 1 | 1.39e-8 | 0.013 | 1 | 1.39e-8 | 0.150 | 1 |
| rgrid_op_30 | analytic | Op | 1e-6 | analytic | 1.31e-7 | 0.016 | 1 | 1.68e-7 | 1.233 | 1 | 1.56e-7 | 0.030 | 1 | 2.09e-7 | 4.226 | 1 |
| rl_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.009 | 1057 | 8.98e-4 | 0.067 | 1057 | 2.24e-2 | 0.016 | 222 | 1.57e-3 | 0.118 | 1066 |
| rl_step_1 | analytic | Tran | 1e-3 | analytic | 1.93e-2 | 0.010 | 1057 | 1.93e-2 | 0.095 | 1057 | 2.24e-2 | 0.013 | 222 | 3.21e-2 | 0.199 | 1035 |
| rl_step_2 | analytic | Tran | 1e-3 | analytic | 8.99e-4 | 0.010 | 1057 | 8.99e-4 | 0.100 | 1057 | 2.24e-2 | 0.012 | 222 | 1.59e-3 | 0.131 | 1057 |
| rlc_parallel_0 | analytic | Tran | 1e-3 | analytic | 2.45e-2 | 0.010 | 1063 | 2.45e-2 | 0.073 | 1063 | 5.98e-1 | 0.013 | 220 | 4.97e-2 | 0.116 | 1068 |
| rlc_parallel_1 | analytic | Tran | 1e-3 | analytic | 2.35e0 | 0.009 | 1072 | 2.35e0 | 0.071 | 1072 | 5.47e1 | 0.013 | 223 | 2.33e0 | 0.114 | 1075 |
| rlc_series_q0p1 | analytic | Tran | 1e-3 | analytic | 1.81e-3 | 0.010 | 1063 | 1.81e-3 | 0.187 | 1063 | 1.38e-2 | 0.013 | 221 | 4.15e-3 | 0.112 | 1053 |
| rlc_series_q0p49 | analytic | Tran | 1e-3 | analytic | 9.15e-3 | 0.009 | 1062 | 9.15e-3 | 0.074 | 1062 | 1.95e-1 | 0.012 | 221 | 1.13e-2 | 0.197 | 1054 |
| rlc_series_q0p7071 | analytic | Tran | 1e-3 | analytic | 1.40e-2 | 0.009 | 1060 | 1.40e-2 | 0.072 | 1060 | 3.17e-1 | 0.011 | 221 | 1.69e-2 | 0.127 | 1054 |
| rlc_series_q20p0 | analytic | Tran | 1e-3 | analytic | 3.81e1 | 0.010 | 1233 | 3.81e1 | 0.075 | 1233 | 7.57e1 | 0.012 | 693 | 4.02e1 | 0.126 | 1157 |
| rlc_series_q2p0 | analytic | Tran | 1e-3 | analytic | 5.10e-2 | 0.010 | 1063 | 5.10e-2 | 0.100 | 1063 | 1.25e0 | 0.011 | 220 | 5.34e-2 | 0.115 | 1055 |
| sallenkey_ac | analytic | Ac | 1e-3 | analytic | 6.41e-11 | 0.007 | 241 | 8.83e-11 | 0.137 | 241 | 2.03e-13 | 0.011 | 241 | 1.98e-13 | 0.113 | 240 |
| sallenkey_step | analytic | Tran | 1e-3 | analytic | 4.70e-3 | 0.010 | 1057 | 4.70e-3 | 0.131 | 1057 | 1.16e-1 | 0.012 | 221 | 2.28e-2 | 0.111 | 1058 |
| tline_lowz | analytic | Tran | 3e-3 | analytic | 4.42e-2 | 0.009 | 1047 | 4.42e-2 | 0.530 | 1047 | 5.48e-13 | 0.012 | 214 | 4.53e-2 | 0.224 | 1032 |
| tline_matched | analytic | Tran | 3e-3 | analytic | 1.07e-12 | 0.007 | 1047 | 1.07e-12 | 0.716 | 1047 | 9.92e-13 | 0.013 | 214 | 9.25e-13 | 0.114 | 1032 |
| tline_mismatch | analytic | Tran | 3e-3 | analytic | 2.21e-2 | 0.010 | 1047 | 2.21e-2 | 0.411 | 1047 | 7.57e-13 | 0.012 | 214 | 2.38e-2 | 0.122 | 1032 |
| tline_open | analytic | Tran | 3e-3 | analytic | 1.09e-12 | 0.009 | 1047 | 1.06e-12 | 0.073 | 1047 | 9.31e-13 | 0.011 | 214 | 9.52e-13 | 0.136 | 1032 |
| adev_counter_div6 | digital | Tran | 1e-3 | single:ltspice | 4.61e-3 | 0.009 | 1099 | 4.41e-3 | 0.077 | 1099 | n/a | | | n/a | | |
| adev_full_adder | digital | Tran | 3e-3 | single:ltspice | 3.24e-1 | 0.010 | 1341 | 8.32e-2 | 0.075 | 1256 | n/a | | | n/a | | |
| adev_ring5 | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.47e2 | 0.013 | 1834 | 8.24e1 | 0.076 | 1486 | n/a | | | n/a | | |
| adev_ripple_counter4 | digital | Tran | 3e-3 | single:ltspice (unconverged) | 8.73e-1 | 0.012 | 1645 | 3.03e-1 | 0.082 | 1691 | n/a | | | n/a | | |
| adev_schmitt_relax | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.99e1 | 0.009 | 1108 | 2.13e0 | 0.070 | 1150 | n/a | | | n/a | | |
| adev_schmitt_relax_trise | digital | Tran | 1e-3 | single:ltspice (unconverged) | 4.42e0 | 0.009 | 1253 | 3.22e0 | 0.102 | 1146 | n/a | | | n/a | | |
| adev_sigma_delta | digital | Tran | 1e-3 | single:ltspice | 1.94e-2 | 0.012 | 2935 | 1.94e-2 | 0.086 | 2935 | n/a | | | n/a | | |
| adev_xor_phase | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.14e0 | 0.012 | 6215 | 3.19e0 | 0.086 | 4619 | n/a | | | n/a | | |
| inv_vtc_bsim3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.02e-5 | 0.009 | 501 | 2.95e-2 | 0.096 | 501 | 2.95e-2 | 0.016 | 501 | 4.75e-3 | 0.120 | 501 |
| inv_vtc_l1 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.68e-5 | 0.009 | 501 | 3.20e-2 | 0.076 | 501 | 3.20e-2 | 0.015 | 501 | 4.85e-8 | 0.121 | 501 |
| inv_vtc_l3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.14e-2 | 0.008 | 501 | 9.72e-2 | 0.075 | 501 | 1.52e-2 | 0.014 | 501 | 3.97e-5 | 0.133 | 501 |
| invchain_bsim3_20 | digital | Tran | 3e-3 | consensus:ngspice+ltspice | 3.43e0 | 0.054 | 1047 | 3.43e0 | 0.118 | 1047 | 1.58e0 | 0.058 | 1544 | 3.01e0 | 0.196 | 1094 |
| invchain_bsim4_20 | digital | Tran | 3e-3 | consensus:ltspice+ngspice | 4.51e-1 | 0.091 | 1047 | 4.57e-1 | 0.132 | 1047 | 2.57e-1 | 0.078 | 1544 | 6.20e-1 | 0.293 | 1079 |
| invchain_l1_100 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 6.72e0 | 0.444 | 2744 | 6.38e0 | 0.602 | 2865 | 5.38e1 | 0.134 | 1549 | 4.77e1 | 1.168 | 2253 |
| invchain_l1_20 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 1.86e0 | 0.044 | 1480 | 1.77e0 | 0.125 | 1504 | 1.86e1 | 0.046 | 1550 | 1.87e1 | 0.198 | 1407 |
| invchain_l1_5 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 3.13e-1 | 0.012 | 1204 | 3.20e-1 | 0.093 | 1199 | 3.14e0 | 0.036 | 1547 | 3.26e0 | 0.130 | 1175 |
| invchain_l3_20 | digital | Tran | 3e-3 | single:ngspice | 3.98e1 | 0.036 | 1162 | - | 0.113 | 1176 | 4.29e1 | 0.050 | 1544 | - | 0.207 | 1110 |
| nand2_vtc | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.65e-5 | 0.006 | 501 | 2.19e-2 | 0.264 | 501 | 2.12e-2 | 0.030 | 501 | 1.28e-7 | 0.101 | 501 |
| ring_bsim3_11 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 5.30e0 | 0.033 | 1042 | 5.29e0 | 0.181 | 1042 | 5.19e0 | 0.051 | 1008 | 5.30e0 | 0.127 | 1033 |
| ring_bsim4_11 | digital | Tran | 1e-3 | consensus:ltspice+ngspice | 2.38e0 | 0.054 | 1042 | 2.37e0 | 0.138 | 1042 | 2.23e0 | 0.062 | 1008 | 2.11e0 | 0.165 | 1031 |
| ring_l1_11 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 3.11e0 | 0.339 | 21281 | 2.95e0 | 0.536 | 19011 | 5.44e1 | 0.123 | 6673 | 1.80e1 | 0.671 | 17676 |
| ring_l1_21 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 2.83e0 | 1.273 | 37475 | 2.89e0 | 1.425 | 36637 | 5.96e1 | 0.641 | 12540 | 1.82e1 | 1.929 | 33852 |
| ring_l1_5 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 3.16e0 | 0.101 | 9732 | 2.66e0 | 0.438 | 9731 | 5.05e1 | 0.057 | 3135 | 1.84e1 | 0.191 | 7908 |
| ring_l1_51 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 3.11e0 | 8.346 | 98607 | 4.02e0 | 7.236 | 78148 | 5.68e1 | 5.027 | 30842 | 1.82e1 | 11.152 | 82101 |
| ring_l3_11 | digital | Tran | 1e-3 | single:ngspice | 2.85e1 | 0.110 | 6714 | - | 1.404 | 7017 | 7.83e1 | 0.052 | 2292 | - | 0.195 | 3725 |
| ring_l3_5 | digital | Tran | 1e-3 | single:ngspice | 2.86e1 | 0.030 | 2947 | - | 1.904 | 2988 | 8.11e1 | 0.021 | 1080 | - | 0.107 | 1694 |
| ring_mesfet_5 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 8.12e-4 | 0.009 | 1042 | 3.57e-4 | 0.085 | 1042 | 4.15e-3 | 0.019 | 2008 | 8.98e-2 | 0.078 | 1025 |
| sr_latch | digital | Tran | 3e-3 | contested | - | 0.012 | 1224 | - | 2.567 | 1267 | - | 0.034 | 6080 | - | 0.086 | 1323 |
| boost_ideal_ccm | power | Tran | 3e-3 | single:ltspice | 7.72e-1 | 0.060 | 25161 | 9.78e-1 | 1.502 | 23678 | 3.01e-1 | 0.131 | 44675 | 1.36e1 | 0.208 | 41542 |
| boost_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 4.33e-1 | 1.066 | 512255 | 8.89e-1 | 4.235 | 500505 | 9.44e-1 | 1.006 | 298695 | 1.81e0 | 1.369 | 461649 |
| boost_vdmos | power | Tran | 5e-3 | consensus:ltspice+ngspice | 6.27e-1 | 0.084 | 28428 | 1.16e-1 | 0.313 | 29384 | 8.30e-2 | 0.209 | 40779 | 1.52e-1 | 0.325 | 56957 |
| bridge_ideal_diode_lc | power | Tran | 1e-3 | single:ltspice | 2.34e0 | 0.011 | 1729 | 5.70e0 | 0.092 | 1629 | n/a | | | n/a | | |
| bridge_rectifier | power | Tran | 1e-3 | consensus:ltspice+ngspice | 1.62e0 | 0.017 | 1573 | 1.75e0 | 0.266 | 1419 | 2.29e2 | 0.015 | 249 | 2.30e0 | 0.108 | 1368 |
| buck_adev_loop | power | Tran | 3e-3 | none | Fail | 1.975 | | 1.40e-2 | 0.453 | 57343 | n/a | | | n/a | | |
| buck_ideal_ccm_100k | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 1.02e0 | 0.040 | 14096 | 2.00e1 | 0.172 | 13791 | 6.32e-2 | 0.079 | 30689 | 9.91e1 | 0.154 | 20230 |
| buck_ideal_ccm_500k | power | Tran | 3e-3 | single:ltspice | 1.13e1 | 0.033 | 11893 | 4.95e0 | 0.156 | 14074 | 1.42e-1 | 0.095 | 31456 | 2.67e2 | 0.142 | 23649 |
| buck_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 7.84e0 | 0.545 | 311509 | 3.21e1 | 1.785 | 307733 | 1.38e1 | 0.566 | 185581 | 6.11e1 | 0.853 | 280853 |
| buck_ideal_diode | power | Tran | 3e-3 | single:ltspice (unconverged) | 3.09e1 | 0.023 | 9047 | 5.25e1 | 0.111 | 10931 | n/a | | | n/a | | |
| buck_ideal_long | power | Tran | 3e-3 | contested | - | 0.236 | 90084 | - | 0.610 | 95001 | - | 0.454 | 203179 | - | 0.625 | 132226 |
| buck_mos1 | power | Tran | 5e-3 | single:ltspice | 5.89e-1 | 0.035 | 10584 | 5.85e-1 | 0.191 | 9535 | 9.20e-2 | 0.073 | 23587 | 2.06e-3 | 0.220 | 24768 |
| buck_pmos1 | power | Tran | 5e-3 | single:ltspice | 7.04e-1 | 0.035 | 10482 | 7.03e-1 | 0.308 | 9228 | 1.12e-2 | 0.075 | 23548 | 2.26e-1 | 0.192 | 26594 |
| buck_sat_inductor | power | Tran | 3e-3 | single:ltspice (unconverged) | 5.88e-1 | 0.055 | 16113 | 6.11e-1 | 0.154 | 15985 | n/a | | | n/a | | |
| buck_sync | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 2.55e1 | 0.049 | 14390 | 1.37e0 | 0.899 | 12471 | 2.37e-1 | 0.084 | 32649 | 4.49e2 | 0.151 | 21903 |
| buck_vdmos | power | Tran | 5e-3 | single:ltspice | 1.53e0 | 0.063 | 19501 | 8.79e-1 | 1.315 | 22960 | 1.60e-1 | 0.144 | 30047 | 4.25e-1 | 0.310 | 38698 |
| buckboost_inv | power | Tran | 3e-3 | single:ltspice | 6.56e-2 | 0.058 | 26456 | 2.06e-1 | 1.162 | 24933 | 2.13e-3 | 0.114 | 45309 | 2.59e-1 | 0.212 | 35584 |
| chan_core_inrush | power | Tran | 5e-3 | single:ltspice (step-capped fallback) | 2.89e0 | 0.009 | 1054 | 4.90e1 | 0.067 | 1054 | n/a | | | n/a | | |
| cuk | power | Tran | 5e-3 | single:ltspice | 1.38e-2 | 0.133 | 28943 | 3.19e-2 | 4.446 | 29310 | 5.33e-3 | 0.152 | 61554 | 3.86e-1 | 0.244 | 40964 |
| dickson_pump | power | Tran | 1e-3 | consensus:ngspice+ltspice | 1.72e-1 | 0.148 | 34639 | 2.53e-1 | 1.583 | 25202 | 3.15e-1 | 0.087 | 25302 | 3.40e-2 | 0.707 | 55367 |
| flyback_k098_snub | power | Tran | 5e-3 | single:ltspice | 7.87e-1 | 12.385 | 1593701 | 7.61e-1 | 7.679 | 1576839 | 7.41e0 | 3.721 | 914015 | 5.96e-1 | 5.914 | 853874 |
| flyback_k0999 | power | Tran | 5e-3 | contested | - | 5.115 | 2210585 | - | 8.453 | 2157903 | - | 6.851 | 1664415 | - | 0.924 | 193707 |
| igbt_chopper | power | Tran | 5e-3 | single:ltspice (step-capped fallback) | 4.04e-2 | 0.076 | 2566 | 3.90e-2 | 0.105 | 2195 | n/a | | | n/a | | |
| igbt_resistive | power | Tran | 1e-3 | single:ltspice | 7.99e-1 | 0.033 | 1324 | 3.64e-1 | 0.096 | 1194 | n/a | | | n/a | | |
| ldo_10u | power | Tran | 1e-3 | single:ngspice | 1.25e-1 | 0.012 | 1066 | Timestep | 0.287 | | 2.90e-1 | 0.012 | 622 | 3.29e-1 | 0.118 | 1071 |
| ldo_1u | power | Tran | 1e-3 | single:ngspice | 1.88e0 | 0.016 | 1176 | Timestep | 0.321 | | 9.87e-1 | 0.013 | 697 | 1.07e0 | 0.112 | 1174 |
| pfc_boost | power | Tran | 5e-3 | single:ltspice (unconverged) | 5.78e-1 | 3.736 | 745014 | 6.97e-1 | 5.308 | 716984 | Timestep | 0.435 | | 4.01e0 | 8.706 | 710932 |
| voltage_doubler | power | Tran | 1e-3 | consensus:ngspice+ltspice | 1.75e1 | 0.013 | 3089 | 7.87e1 | 0.217 | 1916 | 1.45e4 | 0.012 | 224 | 3.48e2 | 0.105 | 1750 |
| bridge_tiny_rs_1m | stiff | Tran | 5e-3 | consensus:ltspice+ngspice (step-capped fallback) | 8.37e-2 | 0.011 | 1493 | 4.80e-2 | 0.080 | 1331 | 8.17e4 | 0.012 | 263 | 8.21e-2 | 0.098 | 1362 |
| bridge_tiny_rs_1u | stiff | Tran | 5e-3 | single:ltspice (step-capped fallback) | 1.14e-1 | 0.013 | 1944 | 4.90e-2 | 0.270 | 6381 | Timestep | 0.012 | | Timeout | 300.800 | |
| bsrc_exp | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e-3 | 0.009 | 1573 | 1.79e-1 | 0.252 | 1573 | 3.05e-1 | 0.011 | 309 | 9.11e-2 | 0.095 | 1074 |
| inductive_kick_clamped | stiff | Tran | 1e-3 | single:tspice (incl. self) | 1.17e-2 | 0.008 | 1064 | 1.36e1 | 0.078 | 1066 | 1.08e2 | 0.012 | 246 | 1.22e2 | 0.095 | 1067 |
| inductive_kick_snubber | stiff | Tran | 1e-3 | single:ltspice | 1.04e-1 | 0.009 | 1061 | 2.05e-1 | 0.080 | 1061 | 7.10e0 | 0.013 | 244 | 1.09e0 | 0.089 | 1059 |
| laplace_lp2_step | stiff | Tran | 1e-3 | analytic | 3.57e-2 | 0.009 | 1064 | 5.88e-1 | 0.097 | 1048 | n/a | | | n/a | | |
| long_sine_rc | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.01e1 | 0.031 | 36015 | 1.01e1 | 0.180 | 36015 | 2.64e-1 | 0.281 | 200012 | 1.53e0 | 0.130 | 65462 |
| ltra_pulse | stiff | Tran | 3e-3 | single:ngspice (step-capped fallback) | 8.19e-1 | 0.066 | 1122 | 8.24e-1 | 1.812 | 1122 | 8.82e-2 | 0.230 | 4202 | 5.52e-1 | 0.238 | 1775 |
| mc_divider | stiff | Op | 1e0 | analytic distribution | 4.87e-1 | 0.030 | 400 | 1.46e-1 | 2.494 | 400 | n/a | | | n/a | | |
| mc_rc | stiff | Tran | 1e0 | analytic distribution | 1.42e-1 | 0.028 | 105000 | 3.02e-1 | 0.931 | 105000 | n/a | | | n/a | | |
| op_bjt_chain | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.00e-5 | 0.010 | 1 | 5.00e-5 | 0.072 | 1 | 1.39e-1 | 0.017 | 1 | 9.73e-4 | 0.092 | 1 |
| op_bjt_flipflop | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.62e-5 | 0.007 | 1 | 5.62e-5 | 0.068 | 1 | 7.79e-4 | 0.015 | 1 | 1.09e-3 | 0.102 | 1 |
| pnpn_latch | stiff | Tran | 1e-3 | contested | - | 0.013 | 1081 | - | 0.079 | 1083 | - | 0.012 | 246 | - | 0.199 | 1090 |
| qcap_tank | stiff | Tran | 1e-3 | single:ltspice | 2.17e0 | 0.008 | 1059 | 6.21e0 | 0.084 | 1059 | n/a | | | n/a | | |
| rc_line_1000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.74e-3 | 0.135 | 1055 | 4.74e-3 | 0.180 | 1055 | 5.16e-3 | 0.096 | 1021 | 1.70e-2 | 0.253 | 1054 |
| rc_line_5000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.98e-3 | 0.499 | 1062 | 4.98e-3 | 0.733 | 1062 | 5.48e-3 | 0.436 | 1030 | 4.92e-3 | 0.934 | 1061 |
| rc_mesh_100 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 9.21e-4 | 1.751 | 1056 | 9.21e-4 | 106.653 | 1056 | 1.01e-3 | 136.079 | 1024 | 2.40e-3 | 20.115 | 1059 |
| rc_mesh_32 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.02e-3 | 0.116 | 1049 | 1.02e-3 | 2.776 | 1049 | 1.10e-3 | 1.125 | 1019 | 1.44e-2 | 1.697 | 1050 |
| rc_mesh_71 | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 9.95e-4 | 0.746 | 1053 | 9.96e-4 | 20.541 | 1053 | 1.10e-3 | 30.203 | 1022 | 4.25e-3 | 12.121 | 1057 |
| relax_hardcomp | stiff | Tran | 1e-3 | single:ltspice | 1.80e1 | 0.008 | 1133 | 2.02e1 | 1.443 | 1133 | - | 0.024 | 489 | - | 0.089 | 1106 |
| schmitt_bjt | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 3.26e-2 | 0.015 | 1232 | 2.78e-2 | 0.079 | 1221 | 2.77e0 | 0.012 | 274 | 6.29e-2 | 0.110 | 1186 |
| step_rc_50 | stiff | Tran | 1e-3 | analytic | 2.13e-1 | 0.016 | 52900 | 2.13e-1 | 0.575 | 52900 | n/a | | | n/a | | |
| step_rlc_500 | stiff | Tran | 1e-3 | single:ltspice (unconverged) | 3.98e0 | 0.146 | 543607 | 3.98e0 | 4.675 | 543578 | n/a | | | n/a | | |
| stiff_two_tau | stiff | Tran | 1e-3 | analytic | 2.07e-4 | 0.006 | 1067 | 2.07e-4 | 0.089 | 1067 | 5.06e-3 | 0.014 | 231 | 3.53e-4 | 0.091 | 1072 |
| switch_hyst | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 9.30e-3 | 0.008 | 1309 | 3.85e-3 | 0.075 | 1274 | 1.14e0 | 0.011 | 286 | 2.60e-3 | 0.095 | 1624 |
| txl_pulse | stiff | Tran | 3e-3 | consensus:ltspice+ngspice | 3.90e-1 | 0.006 | 1046 | 3.81e-1 | 0.069 | 1046 | 3.12e-1 | 0.012 | 1232 | n/a | | |
| urc_pulse | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.04e0 | 0.009 | 1135 | 1.04e0 | 0.076 | 1135 | 1.69e-1 | 0.023 | 6055 | 7.21e-1 | 0.099 | 1195 |
| vbic_switch | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 1.86e-1 | 0.009 | 1069 | 2.24e-1 | 0.076 | 1064 | 2.09e-1 | 0.023 | 3044 | 2.29e-1 | 0.091 | 1120 |
