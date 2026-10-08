# TurboSpice benchmark report

Generated 2026-10-08 00:14 PDT on Apple M5 Max (18 threads), macos by `cargo run --release -p tspice-bench`. Methodology: [METHODOLOGY.md](METHODOLOGY.md). Engine issues found: [ISSUES.md](ISSUES.md). Raw results: [REPORT.json](REPORT.json).

## Engines

| engine | available | version | note |
|---|---|---|---|
| tspice | yes | tspice 0.1.0 |  |
| ltspice | yes | LTspice 26.1.1 (Wine/CrossOver) | Wine start-up of 1.14 s per run subtracted from wall time |
| ngspice | yes | ngspice-47 : Circuit level simulation program |  |
| xyce | no |  | not installable here: no Homebrew/conda package for macOS arm64; a source build needs Trilinos |
| qspice | no | - | Windows-only; not installed in the Wine bottle (see METHODOLOGY.md, Engines) |

158 cases in 6 categories (61 with an analytic reference).

## Headline: TurboSpice vs each engine

| vs | scored cases | W / T / L | non-loss | accuracy verdict | robustness | physics W/T/L | speed (geomean wall ratio, <1 = TurboSpice faster) | TurboSpice faster in |
|---|---|---|---|---|---|---|---|---|
| ltspice | 151 | 12 / 135 / 4 | 97% | **better** (W/T/L 12/135/4, sign test p=0.038) | **more robust** (0 vs 2 failures) | 8/31/3 | 0.07 (156 cases; engine-reported time 0.02) | 99% |
| ngspice | 145 | 50 / 87 / 8 | 94% | **better** (W/T/L 50/87/8, sign test p=0.000) | **more robust** (0 vs 2 failures) | 14/24/4 | 0.55 (152 cases; engine-reported time 0.88) | 90% |

**Good enough (absolute)**: **no**. TurboSpice is within tolerance on 121 of 153 scored cases (79%), within 10x tolerance on 141 (92%), and silently wrong (>10x tolerance while reporting success) on 3 analytic cases. Criteria: >=80% within tol, >=95% within 10x tol, 0 wrong on analytic cases.

## Per-category scorecards

Per engine: runs OK / supported, scored cases within tolerance, median error/tol, mean accuracy rank (1 = best). Then TurboSpice vs each engine: W/T/L and speed ratio.

| category | cases | tspice ok | tspice good | tspice med err/tol | tspice rank | ltspice ok | ltspice good | ltspice med err/tol | ltspice rank | ngspice ok | ngspice good | ngspice med err/tol | ngspice rank | vs ltspice W/T/L | vs ltspice speed | vs ngspice W/T/L | vs ngspice speed |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| acnoise | 9 | 9/9 | 9/9 | 3.63e-5 | 1.00 | 9/9 | 9/9 | 4.68e-5 | 1.11 | 9/9 | 8/9 | 6.30e-2 | 1.44 | 1/8/0 | 0.06 | 2/7/0 | 0.56 |
| analog | 29 | 29/29 | 23/28 | 7.18e-4 | 1.00 | 29/29 | 22/28 | 2.62e-3 | 1.11 | 29/29 | 20/28 | 1.58e-1 | 1.96 | 3/25/0 | 0.05 | 14/14/0 | 0.63 |
| analytic | 59 | 59/59 | 55/59 | 8.98e-4 | 1.00 | 59/59 | 55/59 | 8.98e-4 | 1.05 | 59/59 | 53/59 | 1.46e-2 | 1.41 | 3/56/0 | 0.06 | 13/46/0 | 0.54 |
| digital | 19 | 19/19 | 6/18 | 3.10e0 | 1.06 | 19/19 | 6/18 | 2.89e0 | 1.06 | 19/19 | 5/18 | 1.86e1 | 2.00 | 0/18/0 | 0.17 | 9/8/1 | 0.91 |
| power | 20 | 20/20 | 11/18 | 8.58e-1 | 1.44 | 18/20 | 10/16 | 7.92e-1 | 1.62 | 19/20 | 12/16 | 3.01e-1 | 1.50 | 2/12/2 | 0.07 | 5/5/6 | 0.39 |
| stiff | 22 | 22/22 | 17/21 | 1.63e-2 | 1.14 | 22/22 | 17/21 | 4.80e-2 | 1.19 | 17/18 | 10/15 | 1.39e-1 | 1.87 | 3/16/2 | 0.06 | 7/7/1 | 0.36 |
| **all** | 158 | 158/158 | 121/153 | 4.12e-3 | 1.08 | 156/158 | 119/151 | 9.15e-3 | 1.15 | 152/154 | 108/145 | 6.30e-2 | 1.65 | 12/135/4 | 0.07 | 50/87/8 | 0.55 |

## Reference validation

On the analytic cases, each engine's own high-precision reference run (tight tolerances, capped step, Richardson-refined) is compared with the exact answer. This measures how trustworthy the converged-reference method is on the cases where we *cannot* check it.

| engine | analytic cases | median ref error/tol | worst ref error/tol | ref within tol/10 | Richardson-converged (all cases with a reference) |
|---|---|---|---|---|---|
| tspice | 61 | 2.51e-6 | 5.34e0 | 97% | 135/145 |
| ltspice | 61 | 6.09e-7 | 5.34e0 | 97% | 135/142 |
| ngspice | 60 | 4.47e-7 | 4.44e0 | 97% | 127/133 |

## Where TurboSpice loses on accuracy (12 case-engine pairs)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| buck_ideal_ccm_100k | power | ngspice | 2.41e1 | 2.63e-1 | consensus:ltspice+ngspice (unconverged) |
| buck_pmos1 | power | ngspice | 7.07e-1 | 1.12e-2 | single:ltspice |
| long_sine_rc | stiff | ngspice | 1.01e1 | 2.64e-1 | consensus:ngspice+ltspice |
| buck_vdmos | power | ngspice | 1.34e0 | 1.60e-1 | single:ltspice |
| inductive_kick_snubber | stiff | ltspice | 1.38e0 | 2.05e-1 | single:ltspice |
| buck_mos1 | power | ngspice | 5.99e-1 | 9.20e-2 | single:ltspice |
| buck_ideal_ccm_500k | power | ngspice | 7.73e-1 | 1.42e-1 | single:ltspice |
| buck_sync | power | ngspice | 1.40e0 | 2.74e-1 | consensus:ltspice+ngspice (unconverged) |
| pfc_boost | power | ltspice | 7.92e-1 | 1.66e-1 | single:ltspice (unconverged) |
| mc_divider | stiff | ltspice | 4.87e-1 | 1.46e-1 | analytic distribution |
| invchain_bsim3_20 | digital | ngspice | 3.43e0 | 1.58e0 | consensus:ngspice+ltspice |
| bridge_rectifier | power | ltspice | 3.60e0 | 1.75e0 | consensus:ltspice+ngspice |

## Where TurboSpice wins on accuracy (62 case-engine pairs, top 25)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| cmos_opamp_openloop_ac | analog | ngspice | 1.18e-8 | 8.92e-1 | consensus:tspice+ltspice (incl. self) |
| bridge_tiny_rs_1m | stiff | ngspice | 6.77e-2 | 8.17e4 | consensus:ltspice+ngspice (step-capped fallback) |
| cmos_opamp_noise | acnoise | ngspice | 5.42e-6 | 8.24e-1 | consensus:tspice+ltspice (incl. self) |
| cmos_opamp_noise | acnoise | ltspice | 5.42e-6 | 2.58e-1 | consensus:tspice+ltspice (incl. self) |
| mos3_cs_ac | analog | ngspice | 6.44e-3 | 9.97e1 | consensus:tspice+ltspice (incl. self) |
| lna_mos_noise | acnoise | ngspice | 2.18e-2 | 2.45e2 | consensus:tspice+ltspice (incl. self) |
| inductive_kick_clamped | stiff | ngspice | 1.06e-2 | 1.08e2 | single:tspice (incl. self) |
| op_bjt_chain | stiff | ngspice | 5.00e-5 | 1.39e-1 | consensus:ltspice+ngspice (default runs) |
| bjt_cascode_ac | analog | ngspice | 1.06e-4 | 1.58e-1 | consensus:ltspice+ngspice |
| inductive_kick_clamped | stiff | ltspice | 1.06e-2 | 1.36e1 | single:tspice (incl. self) |
| osc_astable_bjt | analog | ngspice | 1.86e-1 | 2.07e2 | consensus:ngspice+ltspice |
| bandgap_diode | analog | ngspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_diode | analog | ltspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_brokaw | analog | ngspice | 1.04e-3 | 5.79e-1 | consensus:ltspice+ngspice |
| voltage_doubler | power | ngspice | 2.89e1 | 1.45e4 | consensus:ngspice+ltspice |
| rtl_ring3 | analog | ngspice | 3.40e-3 | 8.19e-1 | consensus:ltspice+ngspice |
| bsrc_exp | stiff | ngspice | 2.08e-3 | 3.05e-1 | consensus:ltspice+ngspice |
| osc_relaxation | analog | ngspice | 1.44e0 | 1.25e2 | consensus:ltspice+ngspice |
| bsrc_exp | stiff | ltspice | 2.08e-3 | 1.79e-1 | consensus:ltspice+ngspice |
| switch_hyst | stiff | ngspice | 1.63e-2 | 1.14e0 | consensus:ltspice+ngspice |
| diode_iv_0 | analytic | ngspice | 1.07e-2 | 7.20e-1 | analytic |
| schmitt_bjt | stiff | ngspice | 4.31e-2 | 2.77e0 | consensus:ngspice+ltspice |
| bridge_rectifier | power | ngspice | 3.60e0 | 2.29e2 | consensus:ltspice+ngspice |
| diode_iv_1 | analytic | ltspice | 1.03e-2 | 5.58e-1 | analytic |
| diode_iv_1 | analytic | ngspice | 1.03e-2 | 3.84e-1 | analytic |

## Failures (default runs)

| case | engine | status | message |
|---|---|---|---|
| ldo_10u | ltspice | Timestep | Direct Newton iteration failed to find operating point. / Gmin stepping failed to find operating point. Use".option gminsteps=0" to skip all Gmin stepping. |
| ldo_1u | ltspice | Timestep | Direct Newton iteration failed to find operating point. / Gmin stepping failed to find operating point. Use".option gminsteps=0" to skip all Gmin stepping. |
| pfc_boost | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102262, timestep = 5e-19: trouble with dmod-instance d3 / run simulation(s) aborted |
| bridge_tiny_rs_1u | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102923, timestep = 6.25e-16: trouble with node "v1#branch" / run simulation(s) aborted |

## Physics checks (default runs, residual; 0 = exact)

| case | check | tspice | ltspice | ngspice |
|---|---|---|---|---|
| osc_astable_bjt | periodicity | 5.45e-4 | 8.05e-4 | 4.06e-1 |
| osc_colpitts | periodicity | 2.52e-3 | 4.89e-3 | 1.60e-2 |
| osc_phase_shift | periodicity | 1.39e-2 | 1.39e-2 | 1.72e-2 |
| osc_relaxation | periodicity | 1.74e-5 | 2.62e-3 | 7.25e-3 |
| osc_wien | periodicity | 1.96e-4 | 4.79e-4 | 3.20e-2 |
| rtl_ring3 | periodicity | 3.67e-4 | 3.14e-4 | 8.41e-3 |
| lc_tank_1000per | lc_energy | 1.70e-1 | 1.70e-1 | 1.80e-12 |
| lc_tank_100per | lc_energy | 1.82e-2 | 1.82e-2 | 3.31e-13 |
| rc_step_0 | charge | 1.22e-7 | 1.22e-7 | 5.00e-6 |
| rc_step_1 | charge | 2.87e-7 | 2.87e-7 | 6.16e-6 |
| rc_step_2 | charge | 2.64e-7 | 2.64e-7 | 5.00e-6 |
| rc_step_3 | charge | 5.80e-6 | 5.80e-6 | 1.57e-4 |
| rc_step_4 | charge | 2.76e-7 | 2.76e-7 | 6.92e-6 |
| ring_bsim3_11 | periodicity | 1.56e-3 | 1.56e-3 | 1.66e-3 |
| ring_bsim4_11 | periodicity | 5.76e-4 | 5.75e-4 | 5.43e-4 |
| ring_l1_11 | periodicity | 1.01e-5 | 4.19e-3 | 1.21e-1 |
| ring_l1_21 | periodicity | 1.57e-2 | 4.52e-3 | 2.39e-1 |
| ring_l1_5 | periodicity | 1.25e-4 | 1.55e-4 | 4.75e-2 |
| ring_l1_51 | periodicity | 2.77e-5 | 6.45e-3 | 2.52e-1 |
| ring_l3_11 | periodicity | 5.29e-3 | 3.97e-3 | 3.11e-2 |
| ring_l3_5 | periodicity | 4.98e-3 | 2.02e-3 | 8.08e-3 |
| boost_ideal_ccm | energy | 7.71e-4 | 4.85e-5 | 2.23e-4 |
| boost_ideal_ccm | kcl | 8.06e-17 | 1.65e-14 | 9.85e-16 |
| boost_ideal_ccm | periodicity | 4.01e-4 | 4.07e-4 | 4.09e-4 |
| boost_ideal_dcm | energy | 5.04e-3 | 3.03e-3 | 2.44e-3 |
| boost_ideal_dcm | kcl | 1.00e-16 | 1.73e-14 | 1.22e-15 |
| boost_ideal_dcm | periodicity | 3.90e-2 | 5.30e-2 | 1.85e-1 |
| buck_ideal_ccm_100k | energy | 1.97e-5 | 4.65e-5 | 5.42e-7 |
| buck_ideal_ccm_100k | kcl | 3.51e-14 | 2.89e-10 | 2.17e-11 |
| buck_ideal_ccm_100k | periodicity | 2.92e-9 | 3.81e-11 | 1.37e-10 |
| buck_ideal_ccm_500k | energy | 2.86e-5 | 2.18e-4 | 8.15e-6 |
| buck_ideal_ccm_500k | kcl | 1.74e-14 | 4.13e-10 | 5.80e-12 |
| buck_ideal_ccm_500k | periodicity | 1.43e-7 | 7.40e-8 | 5.52e-10 |
| buck_ideal_dcm | energy | 1.57e-3 | 1.17e-3 | 2.17e-3 |
| buck_ideal_dcm | kcl | 1.12e-9 | 1.06e-9 | 3.54e-11 |
| buck_ideal_dcm | periodicity | 6.31e-4 | 5.70e-3 | 1.63e-3 |
| buck_ideal_long | energy | 2.46e-5 | 1.15e-4 | 8.29e-7 |
| buck_ideal_long | kcl | 8.14e-10 | 2.80e-9 | 2.46e-11 |
| buck_ideal_long | periodicity | 2.01e-7 | 2.49e-8 | 8.74e-9 |
| buck_sync | kcl | 2.08e-14 | 1.09e-10 | 1.88e-10 |
| buck_sync | periodicity | 2.14e-7 | 5.97e-4 | 1.92e-7 |
| relax_hardcomp | periodicity | 8.02e-5 | 1.07e-4 | 2.95e-1 |

## Worst cases (plots)

### invchain_l3_20

![invchain_l3_20](plots/invchain_l3_20.png)

### rlc_series_q20p0

![rlc_series_q20p0](plots/rlc_series_q20p0.png)

### voltage_doubler

![voltage_doubler](plots/voltage_doubler.png)

### ring_l3_11

![ring_l3_11](plots/ring_l3_11.png)

### ring_l3_5

![ring_l3_5](plots/ring_l3_5.png)

### buck_ideal_ccm_100k

![buck_ideal_ccm_100k](plots/buck_ideal_ccm_100k.png)

### lc_tank_1000per

![lc_tank_1000per](plots/lc_tank_1000per.png)

### buck_ideal_dcm

![buck_ideal_dcm](plots/buck_ideal_dcm.png)

### relax_hardcomp

![relax_hardcomp](plots/relax_hardcomp.png)

### lc_tank_100per

![lc_tank_100per](plots/lc_tank_100per.png)


## All cases

Error columns are error/tol (primary metric; <=1 is within tolerance). Time columns are wall seconds.

| case | cat | analysis | tol | reference (tspice) | tspice err/tol | tspice s | tspice pts | ltspice err/tol | ltspice s | ltspice pts | ngspice err/tol | ngspice s | ngspice pts |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cmos_opamp_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 5.42e-6 | 0.015 | 71 | 2.58e-1 | 1.842 | 71 | 8.24e-1 | 0.029 | 71 |
| diffpair_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 4.68e-5 | 0.007 | 81 | 4.68e-5 | 0.080 | 81 | 4.22e-2 | 0.015 | 81 |
| gyrator_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.03e-13 | 0.008 | 401 | 1.85e-13 | 0.077 | 401 | 3.69e-13 | 0.012 | 401 |
| jfet_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.63e-5 | 0.008 | 81 | 3.63e-5 | 0.081 | 81 | 6.71e-2 | 0.013 | 81 |
| lc_lossy_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.28e-12 | 0.010 | 201 | 1.30e-12 | 0.069 | 201 | 1.29e-12 | 0.013 | 201 |
| lna_bjt_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.65e-3 | 0.008 | 101 | 2.65e-3 | 0.077 | 101 | 6.79e-2 | 0.013 | 101 |
| lna_bjt_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 2.47e-3 | 0.005 | 101 | 2.47e-3 | 0.206 | 101 | 6.30e-2 | 0.012 | 101 |
| lna_mos_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 2.18e-2 | 0.005 | 121 | 2.18e-2 | 0.108 | 121 | 2.45e2 | 0.013 | 121 |
| twin_t_notch | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.06e-12 | 0.007 | 401 | 2.02e-12 | 0.198 | 401 | 1.44e-12 | 0.012 | 401 |
| bandgap_brokaw | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.04e-3 | 0.008 | 34 | 1.88e-3 | 0.070 | 34 | 5.79e-1 | 0.013 | 34 |
| bandgap_diode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.48e-3 | 0.009 | 34 | 1.08e0 | 0.260 | 34 | 1.08e0 | 0.013 | 34 |
| bjt_cascode_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.06e-4 | 0.008 | 161 | 1.06e-4 | 0.075 | 161 | 1.58e-1 | 0.012 | 161 |
| bjt_ce_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 0 | 0.006 | 181 | 0 | 0.067 | 181 | 0 | 0.012 | 181 |
| bjt_ce_tran | analog | Tran | 1e-3 | contested | - | 0.008 | 1042 | - | 0.072 | 1042 | - | 0.011 | 208 |
| bjt_classab | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 7.35e-3 | 0.016 | 1050 | 8.78e-3 | 0.081 | 1050 | 2.52e-1 | 0.012 | 213 |
| bjt_diffpair_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 5.83e-6 | 0.008 | 301 | 1.03e-5 | 0.067 | 301 | 1.44e-4 | 0.015 | 301 |
| bjt_follower | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.03e-5 | 0.008 | 1042 | 1.03e-5 | 0.080 | 1042 | 2.23e-4 | 0.012 | 208 |
| cmos_opamp_follower | analog | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 1.77e0 | 0.010 | 1089 | 1.88e0 | 0.094 | 1089 | 5.73e0 | 0.012 | 266 |
| cmos_opamp_openloop_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 1.18e-8 | 0.008 | 181 | 4.00e-11 | 0.100 | 181 | 8.92e-1 | 0.011 | 181 |
| jfet_follower | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 5.17e-3 | 0.008 | 1042 | 5.17e-3 | 0.198 | 1042 | 4.03e-2 | 0.011 | 208 |
| mfb_bandpass_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 4.71e-13 | 0.005 | 251 | 4.61e-13 | 0.261 | 251 | 6.19e-13 | 0.013 | 251 |
| mirror_bjt_simple | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-6 | 0.008 | 201 | 1.44e-6 | 0.102 | 201 | 2.65e-3 | 0.013 | 201 |
| mirror_bjt_widlar | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.22e-5 | 0.011 | 201 | 1.22e-5 | 0.081 | 201 | 1.61e-3 | 0.011 | 201 |
| mirror_bjt_wilson | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.008 | 201 | 3.62e-5 | 0.284 | 201 | 2.44e-2 | 0.012 | 201 |
| mirror_mos_cascode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 4.25e-10 | 0.005 | 201 | 6.53e-9 | 0.079 | 201 | 4.21e-4 | 0.012 | 201 |
| mos1_cs_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-5 | 0.005 | 501 | 2.62e-3 | 0.111 | 501 | 2.62e-3 | 0.014 | 501 |
| mos3_cs_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 6.44e-3 | 0.007 | 141 | 6.44e-3 | 0.235 | 141 | 9.97e1 | 0.014 | 141 |
| opamp_integrator | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.03e-2 | 0.008 | 1053 | 2.03e-2 | 0.404 | 1053 | 3.50e-1 | 0.013 | 325 |
| opamp_noninv_g11 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 7.18e-4 | 0.007 | 1445 | 4.50e-3 | 0.256 | 1445 | 1.72e-2 | 0.015 | 212 |
| opamp_noninv_g2 | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 1.52e-4 | 0.007 | 1108 | 1.57e-4 | 0.381 | 1108 | 6.84e-3 | 0.016 | 211 |
| osc_astable_bjt | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 1.86e-1 | 0.022 | 1795 | 4.83e-1 | 0.313 | 1767 | 2.07e2 | 0.018 | 388 |
| osc_colpitts | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.31e1 | 0.045 | 5653 | 1.32e1 | 0.109 | 5124 | 5.22e1 | 0.038 | 1711 |
| osc_phase_shift | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e0 | 0.030 | 1063 | 2.06e0 | 6.017 | 1063 | 5.20e1 | 0.054 | 239 |
| osc_relaxation | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.44e0 | 0.010 | 1383 | 3.05e0 | 1.139 | 1578 | 1.25e2 | 0.021 | 275 |
| osc_wien | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 2.36e0 | 0.021 | 4916 | 2.05e0 | 1.343 | 5221 | 1.54e1 | 0.073 | 2327 |
| rtl_ring3 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 3.40e-3 | 0.015 | 1057 | 8.50e-2 | 0.617 | 1050 | 8.19e-1 | 0.017 | 216 |
| sallenkey_macro_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.69e-11 | 0.008 | 241 | 1.69e-11 | 0.560 | 241 | 1.70e-11 | 0.015 | 241 |
| state_variable_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 5.01e-9 | 0.008 | 161 | 5.01e-9 | 0.347 | 161 | 3.37e-9 | 0.016 | 161 |
| ac_rc_highpass | analytic | Ac | 1e-3 | analytic | 9.33e-14 | 0.008 | 181 | 1.23e-13 | 0.484 | 181 | 1.21e-13 | 0.023 | 181 |
| ac_rc_lowpass | analytic | Ac | 1e-3 | analytic | 9.85e-14 | 0.005 | 181 | 1.26e-13 | 0.082 | 181 | 9.77e-14 | 0.010 | 181 |
| ac_rlc_bandpass_q1 | analytic | Ac | 1e-3 | analytic | 3.59e-13 | 0.008 | 401 | 2.69e-13 | 0.071 | 401 | 2.50e-13 | 0.011 | 401 |
| ac_rlc_bandpass_q10 | analytic | Ac | 1e-3 | analytic | 1.27e-12 | 0.005 | 401 | 4.13e-13 | 0.078 | 401 | 3.67e-13 | 0.012 | 401 |
| ac_rlc_bandpass_q300 | analytic | Ac | 1e-3 | analytic | 8.57e-10 | 0.005 | 401 | 8.57e-10 | 0.067 | 401 | 8.57e-10 | 0.011 | 401 |
| ctrl_sources_op | analytic | Op | 1e-6 | analytic | 0 | 0.005 | 1 | 0 | 0.067 | 1 | 0 | 0.012 | 1 |
| diode_iv_0 | analytic | Dc | 1e-4 | analytic | 1.07e-2 | 0.008 | 201 | 1.95e-1 | 0.071 | 201 | 7.20e-1 | 0.012 | 201 |
| diode_iv_1 | analytic | Dc | 1e-4 | analytic | 1.03e-2 | 0.005 | 201 | 5.58e-1 | 0.107 | 201 | 3.84e-1 | 0.012 | 201 |
| diode_iv_2 | analytic | Dc | 1e-4 | analytic | 1.02e-2 | 0.005 | 201 | 2.21e-1 | 0.179 | 201 | 1.66e-1 | 0.012 | 201 |
| diode_res_0 | analytic | Dc | 1e-4 | analytic | 3.66e-3 | 0.005 | 121 | 4.29e-2 | 0.065 | 121 | 4.19e-2 | 0.012 | 121 |
| diode_res_1 | analytic | Dc | 1e-4 | analytic | 4.12e-3 | 0.007 | 121 | 5.04e-2 | 0.068 | 121 | 4.94e-2 | 0.011 | 121 |
| lc_butter3_ac | analytic | Ac | 1e-3 | analytic | 1.12e-9 | 0.008 | 201 | 1.12e-9 | 0.068 | 201 | 1.12e-9 | 0.012 | 201 |
| lc_butter3_step | analytic | Tran | 1e-3 | analytic | 2.23e-2 | 0.008 | 1066 | 2.23e-2 | 0.073 | 1066 | 5.26e-1 | 0.011 | 223 |
| lc_butter5_ac | analytic | Ac | 1e-3 | analytic | 7.08e-10 | 0.008 | 201 | 7.08e-10 | 0.067 | 201 | 7.08e-10 | 0.014 | 201 |
| lc_butter5_step | analytic | Tran | 1e-3 | analytic | 3.41e-2 | 0.008 | 1069 | 3.41e-2 | 0.100 | 1069 | 7.92e-1 | 0.015 | 226 |
| lc_butter7_ac | analytic | Ac | 1e-3 | analytic | 1.16e-9 | 0.008 | 201 | 1.16e-9 | 0.302 | 201 | 1.16e-9 | 0.018 | 201 |
| lc_butter9_ac | analytic | Ac | 1e-3 | analytic | 1.27e-9 | 0.008 | 201 | 1.27e-9 | 0.067 | 201 | 1.27e-9 | 0.010 | 201 |
| lc_cheby3_ac | analytic | Ac | 1e-3 | analytic | 7.97e-10 | 0.008 | 201 | 7.97e-10 | 0.065 | 201 | 7.97e-10 | 0.012 | 201 |
| lc_cheby5_ac | analytic | Ac | 1e-3 | analytic | 5.20e-10 | 0.007 | 201 | 5.20e-10 | 0.063 | 201 | 5.20e-10 | 0.012 | 201 |
| lc_cheby5_step | analytic | Tran | 1e-3 | analytic | 6.04e-2 | 0.008 | 1068 | 6.04e-2 | 0.071 | 1068 | 1.45e0 | 0.011 | 226 |
| lc_cheby7_ac | analytic | Ac | 1e-3 | analytic | 3.11e-10 | 0.005 | 201 | 3.11e-10 | 0.065 | 201 | 3.11e-10 | 0.010 | 201 |
| lc_tank_1000per | analytic | Tran | 1e-2 | analytic | 1.95e1 | 0.013 | 12913 | 2.05e1 | 0.109 | 12912 | 5.82e1 | 0.083 | 50017 |
| lc_tank_100per | analytic | Tran | 1e-2 | analytic | 1.58e1 | 0.008 | 1357 | 1.58e1 | 0.072 | 1357 | 2.74e1 | 0.017 | 5018 |
| lossy_integrator_step | analytic | Tran | 1e-3 | analytic | 4.26e-4 | 0.007 | 1054 | 4.26e-4 | 0.069 | 1054 | 1.46e-2 | 0.011 | 221 |
| noise_inv_amp | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 31 | 4.71e-4 | 0.063 | 31 | 1.74e-4 | 0.011 | 31 |
| noise_rc | analytic | Noise | 1e-3 | analytic | 4.84e-4 | 0.005 | 71 | 4.49e-4 | 0.087 | 71 | 1.66e-4 | 0.011 | 71 |
| noise_rc_network | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 61 | 4.71e-4 | 0.178 | 61 | 1.74e-4 | 0.009 | 61 |
| noise_rdivider | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 31 | 4.71e-4 | 0.063 | 31 | 1.74e-4 | 0.011 | 31 |
| opamp_1pole_noninv_ac | analytic | Ac | 1e-3 | analytic | 1.98e-13 | 0.005 | 161 | 1.31e-13 | 0.064 | 161 | 1.65e-13 | 0.011 | 161 |
| opamp_1pole_noninv_step | analytic | Tran | 1e-3 | analytic | 4.88e-5 | 0.008 | 1051 | 4.88e-5 | 0.070 | 1051 | 1.42e-3 | 0.012 | 218 |
| rc_ladder_ac_16 | analytic | Ac | 1e-3 | analytic | 1.95e-12 | 0.005 | 121 | 1.87e-12 | 0.068 | 121 | 1.84e-12 | 0.013 | 121 |
| rc_ladder_ac_4 | analytic | Ac | 1e-3 | analytic | 3.82e-13 | 0.005 | 121 | 4.07e-13 | 0.063 | 121 | 3.95e-13 | 0.012 | 121 |
| rc_ladder_tran_2 | analytic | Tran | 1e-3 | analytic | 1.67e-3 | 0.008 | 1055 | 1.67e-3 | 0.074 | 1055 | 3.68e-2 | 0.013 | 220 |
| rc_ladder_tran_3 | analytic | Tran | 1e-3 | analytic | 2.51e-3 | 0.008 | 1059 | 2.51e-3 | 0.071 | 1059 | 5.53e-2 | 0.012 | 221 |
| rc_ladder_tran_5 | analytic | Tran | 1e-3 | analytic | 3.52e-3 | 0.008 | 1065 | 3.52e-3 | 0.080 | 1065 | 6.95e-2 | 0.013 | 224 |
| rc_ladder_tran_8 | analytic | Tran | 1e-3 | analytic | 4.10e-3 | 0.008 | 1071 | 4.10e-3 | 0.092 | 1071 | 7.49e-2 | 0.013 | 229 |
| rc_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.008 | 1057 | 8.98e-4 | 0.469 | 1057 | 2.24e-2 | 0.011 | 222 |
| rc_step_1 | analytic | Tran | 1e-3 | analytic | 6.96e-4 | 0.008 | 1054 | 6.96e-4 | 0.724 | 1054 | 2.25e-2 | 0.011 | 220 |
| rc_step_2 | analytic | Tran | 1e-3 | analytic | 9.22e-4 | 0.008 | 1062 | 9.22e-4 | 0.766 | 1062 | 2.24e-2 | 0.012 | 222 |
| rc_step_3 | analytic | Tran | 1e-3 | analytic | 1.23e-3 | 0.005 | 1048 | 1.23e-3 | 0.785 | 1048 | 5.73e-2 | 0.014 | 216 |
| rc_step_4 | analytic | Tran | 1e-3 | analytic | 8.64e-4 | 0.007 | 1056 | 8.64e-4 | 0.678 | 1056 | 1.92e-2 | 0.012 | 218 |
| rgrid_op_10 | analytic | Op | 1e-6 | analytic | 6.25e-9 | 0.008 | 1 | 4.71e-9 | 0.190 | 1 | 1.39e-8 | 0.013 | 1 |
| rgrid_op_30 | analytic | Op | 1e-6 | analytic | 1.31e-7 | 0.013 | 1 | 1.68e-7 | 1.233 | 1 | 1.56e-7 | 0.030 | 1 |
| rl_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.005 | 1057 | 8.98e-4 | 0.067 | 1057 | 2.24e-2 | 0.016 | 222 |
| rl_step_1 | analytic | Tran | 1e-3 | analytic | 1.93e-2 | 0.008 | 1057 | 1.93e-2 | 0.095 | 1057 | 2.24e-2 | 0.013 | 222 |
| rl_step_2 | analytic | Tran | 1e-3 | analytic | 8.99e-4 | 0.008 | 1057 | 8.99e-4 | 0.100 | 1057 | 2.24e-2 | 0.012 | 222 |
| rlc_parallel_0 | analytic | Tran | 1e-3 | analytic | 2.45e-2 | 0.008 | 1063 | 2.45e-2 | 0.073 | 1063 | 5.98e-1 | 0.013 | 220 |
| rlc_parallel_1 | analytic | Tran | 1e-3 | analytic | 2.35e0 | 0.005 | 1072 | 2.35e0 | 0.071 | 1072 | 5.47e1 | 0.013 | 223 |
| rlc_series_q0p1 | analytic | Tran | 1e-3 | analytic | 1.81e-3 | 0.005 | 1063 | 1.81e-3 | 0.187 | 1063 | 1.38e-2 | 0.013 | 221 |
| rlc_series_q0p49 | analytic | Tran | 1e-3 | analytic | 9.15e-3 | 0.009 | 1062 | 9.15e-3 | 0.074 | 1062 | 1.95e-1 | 0.012 | 221 |
| rlc_series_q0p7071 | analytic | Tran | 1e-3 | analytic | 1.40e-2 | 0.008 | 1060 | 1.40e-2 | 0.072 | 1060 | 3.17e-1 | 0.011 | 221 |
| rlc_series_q20p0 | analytic | Tran | 1e-3 | analytic | 3.81e1 | 0.008 | 1233 | 3.81e1 | 0.075 | 1233 | 7.57e1 | 0.012 | 693 |
| rlc_series_q2p0 | analytic | Tran | 1e-3 | analytic | 5.10e-2 | 0.008 | 1063 | 5.10e-2 | 0.100 | 1063 | 1.25e0 | 0.011 | 220 |
| sallenkey_ac | analytic | Ac | 1e-3 | analytic | 6.41e-11 | 0.005 | 241 | 8.83e-11 | 0.137 | 241 | 2.03e-13 | 0.011 | 241 |
| sallenkey_step | analytic | Tran | 1e-3 | analytic | 4.70e-3 | 0.008 | 1057 | 4.70e-3 | 0.131 | 1057 | 1.16e-1 | 0.012 | 221 |
| tline_lowz | analytic | Tran | 3e-3 | analytic | 4.42e-2 | 0.008 | 1047 | 4.42e-2 | 0.530 | 1047 | 5.48e-13 | 0.012 | 214 |
| tline_matched | analytic | Tran | 3e-3 | analytic | 1.07e-12 | 0.008 | 1047 | 1.07e-12 | 0.716 | 1047 | 9.92e-13 | 0.013 | 214 |
| tline_mismatch | analytic | Tran | 3e-3 | analytic | 2.21e-2 | 0.008 | 1047 | 2.21e-2 | 0.411 | 1047 | 7.57e-13 | 0.012 | 214 |
| tline_open | analytic | Tran | 3e-3 | analytic | 1.09e-12 | 0.009 | 1047 | 1.06e-12 | 0.073 | 1047 | 9.31e-13 | 0.011 | 214 |
| inv_vtc_bsim3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.02e-5 | 0.009 | 501 | 2.95e-2 | 0.096 | 501 | 2.95e-2 | 0.016 | 501 |
| inv_vtc_l1 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.68e-5 | 0.009 | 501 | 3.20e-2 | 0.076 | 501 | 3.20e-2 | 0.015 | 501 |
| inv_vtc_l3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.14e-2 | 0.009 | 501 | 9.72e-2 | 0.075 | 501 | 1.52e-2 | 0.014 | 501 |
| invchain_bsim3_20 | digital | Tran | 3e-3 | consensus:ngspice+ltspice | 3.43e0 | 0.043 | 1047 | 3.43e0 | 0.118 | 1047 | 1.58e0 | 0.058 | 1544 |
| invchain_bsim4_20 | digital | Tran | 3e-3 | consensus:ltspice+ngspice | 4.58e-1 | 0.086 | 1047 | 4.57e-1 | 0.132 | 1047 | 2.57e-1 | 0.078 | 1544 |
| invchain_l1_100 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 6.61e0 | 0.436 | 2755 | 6.38e0 | 0.602 | 2865 | 5.38e1 | 0.134 | 1549 |
| invchain_l1_20 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 1.87e0 | 0.036 | 1487 | 1.77e0 | 0.125 | 1504 | 1.86e1 | 0.046 | 1550 |
| invchain_l1_5 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 3.56e-1 | 0.010 | 1199 | 3.20e-1 | 0.093 | 1199 | 3.14e0 | 0.036 | 1547 |
| invchain_l3_20 | digital | Tran | 3e-3 | single:ngspice | 3.98e1 | 0.032 | 1169 | 3.95e1 | 0.113 | 1176 | 4.29e1 | 0.050 | 1544 |
| nand2_vtc | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.65e-5 | 0.008 | 501 | 2.19e-2 | 0.264 | 501 | 2.12e-2 | 0.030 | 501 |
| ring_bsim3_11 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 5.29e0 | 0.028 | 1042 | 5.29e0 | 0.181 | 1042 | 5.19e0 | 0.051 | 1008 |
| ring_bsim4_11 | digital | Tran | 1e-3 | consensus:ltspice+ngspice | 2.38e0 | 0.061 | 1042 | 2.37e0 | 0.138 | 1042 | 2.23e0 | 0.062 | 1008 |
| ring_l1_11 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 3.11e0 | 0.462 | 21281 | 2.95e0 | 0.536 | 19011 | 5.44e1 | 0.123 | 6673 |
| ring_l1_21 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 2.98e0 | 1.564 | 37005 | 2.89e0 | 1.425 | 36637 | 5.96e1 | 0.641 | 12540 |
| ring_l1_5 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 3.16e0 | 0.072 | 9732 | 2.66e0 | 0.438 | 9731 | 5.05e1 | 0.057 | 3135 |
| ring_l1_51 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 3.10e0 | 10.034 | 98607 | 4.02e0 | 7.236 | 78148 | 5.68e1 | 5.027 | 30842 |
| ring_l3_11 | digital | Tran | 1e-3 | single:ngspice | 2.80e1 | 0.097 | 6512 | 2.87e1 | 1.404 | 7017 | 7.80e1 | 0.052 | 2292 |
| ring_l3_5 | digital | Tran | 1e-3 | single:ngspice | 2.74e1 | 0.025 | 2774 | 2.85e1 | 1.904 | 2988 | 8.09e1 | 0.021 | 1080 |
| sr_latch | digital | Tran | 3e-3 | contested | - | 0.010 | 1249 | - | 2.567 | 1267 | - | 0.034 | 6080 |
| boost_ideal_ccm | power | Tran | 3e-3 | single:ltspice | 3.97e-1 | 0.040 | 17406 | 6.89e-1 | 1.502 | 23678 | 3.01e-1 | 0.131 | 44675 |
| boost_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 9.38e-1 | 0.848 | 477217 | 7.92e-1 | 4.235 | 500505 | 8.48e-1 | 1.006 | 298695 |
| bridge_rectifier | power | Tran | 1e-3 | consensus:ltspice+ngspice | 3.60e0 | 0.010 | 1565 | 1.75e0 | 0.266 | 1419 | 2.29e2 | 0.015 | 249 |
| buck_ideal_ccm_100k | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 2.41e1 | 0.023 | 9965 | 2.01e1 | 0.172 | 13791 | 2.63e-1 | 0.079 | 30689 |
| buck_ideal_ccm_500k | power | Tran | 3e-3 | single:ltspice | 7.73e-1 | 0.023 | 9484 | 4.96e0 | 0.156 | 14074 | 1.42e-1 | 0.095 | 31456 |
| buck_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 1.86e1 | 0.459 | 302872 | 3.21e1 | 1.785 | 307733 | 1.38e1 | 0.566 | 185581 |
| buck_ideal_long | power | Tran | 3e-3 | contested | - | 0.114 | 70932 | - | 0.610 | 95001 | - | 0.454 | 203179 |
| buck_mos1 | power | Tran | 5e-3 | single:ltspice | 5.99e-1 | 0.015 | 5602 | 5.85e-1 | 0.191 | 9535 | 9.20e-2 | 0.073 | 23587 |
| buck_pmos1 | power | Tran | 5e-3 | single:ltspice | 7.07e-1 | 0.013 | 5756 | 7.03e-1 | 0.308 | 9228 | 1.12e-2 | 0.075 | 23548 |
| buck_sync | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 1.40e0 | 0.023 | 9632 | 1.34e0 | 0.899 | 12471 | 2.74e-1 | 0.084 | 32649 |
| buck_vdmos | power | Tran | 5e-3 | single:ltspice | 1.34e0 | 0.033 | 16243 | 8.79e-1 | 1.315 | 22960 | 1.60e-1 | 0.144 | 30047 |
| buckboost_inv | power | Tran | 3e-3 | single:ltspice | 3.80e-1 | 0.023 | 15994 | 2.06e-1 | 1.162 | 24933 | - | 0.114 | 45309 |
| cuk | power | Tran | 5e-3 | single:ltspice | 1.23e-1 | 0.033 | 18237 | 1.60e-1 | 4.446 | 29310 | 1.33e-1 | 0.152 | 61554 |
| dickson_pump | power | Tran | 1e-3 | consensus:ngspice+ltspice | 1.30e-1 | 0.086 | 26740 | 2.53e-1 | 1.583 | 25202 | 3.15e-1 | 0.087 | 25302 |
| flyback_k098_snub | power | Tran | 5e-3 | single:ltspice | 8.58e-1 | 2.301 | 950791 | 7.61e-1 | 7.679 | 1576839 | 7.41e0 | 3.721 | 914015 |
| flyback_k0999 | power | Tran | 5e-3 | contested | - | 1.542 | 897367 | - | 8.453 | 2157903 | - | 6.851 | 1664415 |
| ldo_10u | power | Tran | 1e-3 | single:ngspice | 1.26e-1 | 0.010 | 1067 | Timestep | 0.287 | | 2.90e-1 | 0.012 | 622 |
| ldo_1u | power | Tran | 1e-3 | single:ngspice | 1.88e0 | 0.010 | 1176 | Timestep | 0.321 | | 9.87e-1 | 0.013 | 697 |
| pfc_boost | power | Tran | 5e-3 | single:ltspice (unconverged) | 7.92e-1 | 1.864 | 681582 | 1.66e-1 | 5.308 | 716984 | Timestep | 0.435 | |
| voltage_doubler | power | Tran | 1e-3 | consensus:ngspice+ltspice | 2.89e1 | 0.010 | 2709 | 7.87e1 | 0.217 | 1916 | 1.45e4 | 0.012 | 224 |
| bridge_tiny_rs_1m | stiff | Tran | 5e-3 | consensus:ltspice+ngspice (step-capped fallback) | 6.77e-2 | 0.008 | 1462 | 4.80e-2 | 0.080 | 1331 | 8.17e4 | 0.012 | 263 |
| bridge_tiny_rs_1u | stiff | Tran | 5e-3 | single:ltspice (step-capped fallback) | 7.95e-2 | 0.010 | 1947 | 4.91e-2 | 0.270 | 6381 | Timestep | 0.012 | |
| bsrc_exp | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 2.08e-3 | 0.008 | 1573 | 1.79e-1 | 0.252 | 1573 | 3.05e-1 | 0.011 | 309 |
| inductive_kick_clamped | stiff | Tran | 1e-3 | single:tspice (incl. self) | 1.06e-2 | 0.008 | 1060 | 1.36e1 | 0.078 | 1066 | 1.08e2 | 0.012 | 246 |
| inductive_kick_snubber | stiff | Tran | 1e-3 | single:ltspice | 1.38e0 | 0.008 | 1058 | 2.05e-1 | 0.080 | 1061 | 7.10e0 | 0.013 | 244 |
| long_sine_rc | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.01e1 | 0.018 | 36015 | 1.01e1 | 0.180 | 36015 | 2.64e-1 | 0.281 | 200012 |
| mc_divider | stiff | Op | 1e0 | analytic distribution | 4.87e-1 | 0.010 | 400 | 1.46e-1 | 2.494 | 400 | n/a | | |
| mc_rc | stiff | Tran | 1e0 | analytic distribution | 1.42e-1 | 0.018 | 105000 | 3.02e-1 | 0.931 | 105000 | n/a | | |
| op_bjt_chain | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.00e-5 | 0.008 | 1 | 5.00e-5 | 0.072 | 1 | 1.39e-1 | 0.017 | 1 |
| op_bjt_flipflop | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.62e-5 | 0.005 | 1 | 5.62e-5 | 0.068 | 1 | 7.79e-4 | 0.015 | 1 |
| pnpn_latch | stiff | Tran | 1e-3 | contested | - | 0.013 | 1080 | - | 0.079 | 1083 | - | 0.012 | 246 |
| rc_line_1000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.74e-3 | 0.098 | 1055 | 4.74e-3 | 0.180 | 1055 | 5.16e-3 | 0.096 | 1021 |
| rc_line_5000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.98e-3 | 0.484 | 1062 | 4.98e-3 | 0.733 | 1062 | 5.48e-3 | 0.436 | 1030 |
| rc_mesh_100 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 9.21e-4 | 2.177 | 1056 | 9.21e-4 | 106.653 | 1056 | 1.01e-3 | 136.079 | 1024 |
| rc_mesh_32 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.02e-3 | 0.123 | 1049 | 1.02e-3 | 2.776 | 1049 | 1.10e-3 | 1.125 | 1019 |
| rc_mesh_71 | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 9.95e-4 | 0.975 | 1053 | 9.96e-4 | 20.541 | 1053 | 1.10e-3 | 30.203 | 1022 |
| relax_hardcomp | stiff | Tran | 1e-3 | single:ltspice | 1.80e1 | 0.011 | 1133 | 2.02e1 | 1.443 | 1133 | - | 0.024 | 489 |
| schmitt_bjt | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.31e-2 | 0.018 | 1227 | 2.79e-2 | 0.079 | 1221 | 2.77e0 | 0.012 | 274 |
| step_rc_50 | stiff | Tran | 1e-3 | analytic | 2.13e-1 | 0.023 | 52900 | 2.13e-1 | 0.575 | 52900 | n/a | | |
| step_rlc_500 | stiff | Tran | 1e-3 | single:ltspice (unconverged) | 3.98e0 | 0.131 | 543607 | 3.98e0 | 4.675 | 543578 | n/a | | |
| stiff_two_tau | stiff | Tran | 1e-3 | analytic | 2.07e-4 | 0.008 | 1067 | 2.07e-4 | 0.089 | 1067 | 5.06e-3 | 0.014 | 231 |
| switch_hyst | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 1.63e-2 | 0.008 | 1248 | 3.80e-3 | 0.075 | 1274 | 1.14e0 | 0.011 | 286 |
