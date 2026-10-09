# TurboSpice benchmark report

Generated 2026-10-09 02:54 PDT on Apple M5 Max (18 threads), macos by `cargo run --release -p tspice-bench`. Methodology: [METHODOLOGY.md](METHODOLOGY.md). Engine issues found: [ISSUES.md](ISSUES.md). Raw results: [REPORT.json](REPORT.json).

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
| ltspice | 181 | 23 / 152 / 6 | 97% | **better** (W/T/L 23/152/6, sign test p=0.001) | **less robust** (2 vs 0 failures) | 6/38/1 | 0.10 / 0.15 (189 cases; engine-reported time 0.02 / 0.03) | 100% |
| ngspice | 158 | 51 / 95 / 12 | 92% | **better** (W/T/L 51/95/12, sign test p=0.000) | **more robust** (1 vs 2 failures) | 15/24/3 | 0.56 (164 cases; engine-reported time 1.00) | 90% |
| qspice | 155 | 32 / 116 / 7 | 95% | **better** (W/T/L 32/116/7, sign test p=0.000) | **equal** (1 vs 1 failures) | 15/25/2 | 0.09 / 0.14 (164 cases; engine-reported time 0.02 / 0.03) | 99% |

**Good enough (absolute)**: **no**. TurboSpice is within tolerance on 146 of 184 scored cases (79%), within 10x tolerance on 172 (93%), and silently wrong (>10x tolerance while reporting success) on 3 analytic cases. Criteria: >=80% within tol, >=95% within 10x tol, 0 wrong on analytic cases.

## Per-category scorecards

Per engine: runs OK / supported, scored cases within tolerance, median error/tol, mean accuracy rank (1 = best). Then TurboSpice vs each engine: W/T/L and speed ratio (geometric mean of time ratios, <1 = TurboSpice faster; for LTspice "as run / native x86 estimate", see Speed).

| category | cases | tspice ok | tspice good | tspice med err/tol | tspice rank | ltspice ok | ltspice good | ltspice med err/tol | ltspice rank | ngspice ok | ngspice good | ngspice med err/tol | ngspice rank | qspice ok | qspice good | qspice med err/tol | qspice rank | vs ltspice W/T/L | vs ltspice speed | vs ngspice W/T/L | vs ngspice speed | vs qspice W/T/L | vs qspice speed |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| acnoise | 19 | 19/19 | 19/19 | 2.89e-8 | 1.00 | 19/19 | 19/19 | 7.68e-6 | 1.05 | 15/15 | 14/15 | 3.25e-3 | 1.27 | 15/15 | 13/15 | 2.97e-3 | 1.67 | 1/18/0 | 0.08 / 0.12 | 2/13/0 | 0.48 | 4/11/0 | 0.06 / 0.09 |
| analog | 29 | 29/29 | 24/28 | 7.18e-4 | 1.07 | 29/29 | 22/28 | 2.62e-3 | 1.18 | 29/29 | 20/28 | 1.58e-1 | 2.29 | 29/29 | 20/28 | 1.44e-2 | 1.57 | 3/24/1 | 0.06 / 0.10 | 14/14/0 | 0.60 | 7/20/1 | 0.08 / 0.12 |
| analytic | 59 | 59/59 | 55/59 | 8.98e-4 | 1.00 | 59/59 | 55/59 | 8.98e-4 | 1.10 | 59/59 | 53/59 | 1.46e-2 | 1.63 | 59/59 | 55/59 | 2.44e-3 | 1.03 | 3/56/0 | 0.08 / 0.12 | 13/46/0 | 0.51 | 1/58/0 | 0.06 / 0.09 |
| digital | 28 | 28/28 | 12/27 | 1.79e0 | 1.15 | 28/28 | 11/24 | 2.26e0 | 1.12 | 20/20 | 6/19 | 5.19e0 | 2.05 | 20/20 | 6/16 | 3.26e0 | 1.94 | 2/19/3 | 0.19 / 0.29 | 9/9/1 | 1.10 | 7/9/0 | 0.20 / 0.30 |
| power | 28 | 27/28 | 15/25 | 6.01e-1 | 1.56 | 28/28 | 16/26 | 7.61e-1 | 1.81 | 20/21 | 14/18 | 3.01e-1 | 1.78 | 21/21 | 9/19 | 1.07e0 | 2.53 | 8/16/1 | 0.22 / 0.33 | 6/4/8 | 0.60 | 11/3/5 | 0.26 / 0.40 |
| stiff | 28 | 27/28 | 21/26 | 4.65e-2 | 1.19 | 28/28 | 21/27 | 1.46e-1 | 1.41 | 21/22 | 14/19 | 1.39e-1 | 2.00 | 20/21 | 15/18 | 6.29e-2 | 1.44 | 6/19/1 | 0.06 / 0.10 | 7/9/3 | 0.34 | 2/15/1 | 0.10 / 0.16 |
| **all** | 191 | 189/191 | 146/184 | 6.44e-3 | 1.14 | 191/191 | 144/183 | 1.94e-2 | 1.26 | 164/166 | 121/158 | 5.16e-2 | 1.82 | 164/165 | 118/155 | 1.70e-2 | 1.52 | 23/152/6 | 0.10 / 0.15 | 51/95/12 | 0.56 | 32/116/7 | 0.09 / 0.14 |

## Speed

TurboSpice and ngspice run natively (arm64) and are timed by the wall time of the whole process (parse, simulate, write the .raw). LTspice is a Windows x86-64 program; here it runs under Wine (CrossOver) with Rosetta 2 translating its code. It is timed by its own "Total elapsed time" from the .log, which leaves out the Wine and process start-up (about a second per run). What is left is still slowed down by the x86 emulation, so each LTspice ratio is given as a bracket: **as run** on this Mac, and the **native x86 estimate**, with LTspice's times divided by the emulation factor measured below (what LTspice would take natively on an x86 machine as fast as this one). Timed runs are made one at a time, interleaved case by case across the engines; the median 1-minute load average while they ran was 4.1 (90th percentile 4.8) on 18 hardware threads, because the machine was shared with other jobs. QSPICE (QSPICE64.exe) is also a Windows x86-64 program run the same way (Wine + Rosetta 2, timed by its own "Total elapsed time"); its ratios get the same bracket with the same emulation factor, which assumes its code suffers from Rosetta like the calibration code does.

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

Wine overhead on the 191 LTspice runs of this report (process wall time minus LTspice's elapsed time): median 1.00 s, 10th to 90th percentile 0.98 to 1.03 s. A least-squares fit over these runs gives process wall time = 0.99 s + 1.024 x elapsed time (the slope above 1 is the copy of the .raw out of the bottle).

Wine overhead on the 164 QSPICE runs of this report (process wall time minus QSPICE's elapsed time): median 0.61 s, 10th to 90th percentile 0.60 to 0.63 s. A least-squares fit over these runs gives process wall time = 0.61 s + 1.004 x elapsed time (the slope above 1 is the copy of the .qraw out of the bottle).

| TurboSpice vs | cases | geomean time ratio (as run / native x86 est.) | heavy cases: slower engine >= 0.1 s (as run / native x86 est.) | engine-reported time ratio | vs whole-process wall time (incl. Wine start-up) | TurboSpice faster in (as run) |
|---|---|---|---|---|---|---|
| ltspice | 189 | 0.10 / 0.15 | 0.12 / 0.19 (61 cases) | 0.02 / 0.03 | 0.01 | 100% |
| ngspice | 164 | 0.56 | 0.51 (20 cases) | 1.00 | 0.56 | 90% |
| qspice | 164 | 0.09 / 0.14 | 0.23 / 0.35 (44 cases) | 0.02 / 0.03 | 0.01 | 99% |

The engine-reported ratio compares TurboSpice's `simulate_ms` (simulation only) with the other engine's own clock. LTspice's elapsed time has a floor of several tens of milliseconds even for a one-resistor circuit, so on the many small cases the ratios mostly measure fixed per-run costs; the heavy-case column is the better measure of solver speed.

| case (15 longest) | tspice s | ltspice s | tspice / ltspice | ngspice s | tspice / ngspice | qspice s | tspice / qspice |
|---|---|---|---|---|---|---|---|
| rc_mesh_100 | 1.478 | 65.431 | 0.02 / 0.03 | 101.250 | 0.01 | 15.603 | 0.09 / 0.15 |
| rc_mesh_71 | 0.639 | 18.220 | 0.04 / 0.05 | 24.415 | 0.03 | 4.702 | 0.14 / 0.21 |
| ring_l1_51 | 4.595 | 4.597 | 1.00 / 1.53 | 1.734 | 2.65 | 10.962 | 0.42 / 0.64 |
| flyback_k0999 | 5.123 | 7.508 | 0.68 / 1.05 | 5.498 | 0.93 | 0.623 | 8.22 / 12.60 |
| flyback_k098_snub | 4.609 | 6.694 | 0.69 / 1.06 | 3.260 | 1.41 | 4.435 | 1.04 / 1.59 |
| pfc_boost | 2.558 | 3.898 | 0.66 / 1.01 | - | - | 6.588 | 0.39 / 0.60 |
| step_rlc_500 | 0.062 | 4.134 | 0.01 / 0.02 | - | - | - | - |
| rgrid_op_30 | 0.012 | 1.112 | 0.01 / 0.02 | 0.021 | 0.57 | 2.011 | 0.01 / 0.01 |
| boost_ideal_dcm | 1.105 | 1.996 | 0.55 / 0.85 | 0.836 | 1.32 | 1.363 | 0.81 / 1.24 |
| ring_l1_21 | 0.863 | 1.106 | 0.78 / 1.20 | 0.295 | 2.92 | 1.906 | 0.45 / 0.69 |
| mc_divider | 0.009 | 1.762 | 0.00 / 0.01 | - | - | - | - |
| rc_mesh_32 | 0.102 | 1.197 | 0.08 / 0.13 | 1.051 | 0.10 | 1.690 | 0.06 / 0.09 |
| ltra_pulse | 0.038 | 1.617 | 0.02 / 0.04 | 0.173 | 0.22 | 0.208 | 0.18 / 0.28 |
| buck_ideal_dcm | 0.582 | 1.336 | 0.44 / 0.67 | 0.479 | 1.21 | 0.797 | 0.73 / 1.12 |
| rc_line_5000 | 0.435 | 0.676 | 0.64 / 0.99 | 0.399 | 1.09 | 0.920 | 0.47 / 0.72 |

<!-- pareto:begin -->
## Error vs runtime (Pareto)

The tables above score every engine at its default settings, so they partly compare the defaults. Here each engine is run on a ladder of 17 accuracy settings (`reltol` 1e-2 to 1e-6, a max-step cap of span/100 to span/30 000, and both together) on 23 transient cases (1418 runs), and engines are compared by the **time each needs to reach a given error** on its own error-vs-runtime front. A setting counts as reaching an error only if every tighter setting of the same ladder stays within it too, so lucky points don't count. Ratios are TurboSpice time / other engine's time (<1 = TurboSpice faster), geometric mean over the cases both reached; for the Wine engines "as run / native x86 estimate" as in Speed. The ladder runs were made on a heavily loaded machine (median load average 101), which inflated the engines' times unevenly, so each engine's times on a case are **anchored**: scaled so that its default-settings point matches its timed default run in this report (same netlist). The anchored ratios rest on each engine's *relative* cost of tighter settings, measured here, and on the absolute default-run times above; the last column gives the unanchored ratio as measured. Details, per-case curves and the subset: [PARETO.md](PARETO.md). Method: [METHODOLOGY.md](METHODOLOGY.md#9-error-vs-runtime-pareto).

**Provisional speed numbers.** The ladder ran at a median load average of 101 on 18 hardware threads (the machine was shared with other jobs), so every engine's times were inflated several-fold and unevenly (see the load check in PARETO.md). Which errors each engine reaches, and at which settings, does not depend on load; the time ratios do, even anchored. Re-time on a quiet machine with `cargo run --release -p tspice-bench -- --pareto --force all` (the reference runs stay cached).

**Incomplete:** the ltspice ladder was not run on 4 of the cases (dickson_pump, rc_mesh_32, schmitt_bjt, stiff_two_tau); they are left out of every comparison with ltspice. Rerunning `--pareto` fills them in from the cache.

| TurboSpice vs | error target | eligible (left out: timeouts) | both reached | only TurboSpice | only other | neither | time ratio (as run / native x86 est.) | heavy cases | TurboSpice first | as measured under load (unanchored) |
|---|---|---|---|---|---|---|---|---|---|---|
| ltspice | 1% | 15 | 15 | 0 | 0 | 0 | 0.20 / 0.31 | 0.08 / 0.13 (5 cases) | 13/15 | 0.06 / 0.09 (15 cases) |
| ltspice | 0.1% | 15 | 14 | 0 | 0 | 1 | 0.14 / 0.22 | 0.08 / 0.12 (6 cases) | 14/14 | 0.04 / 0.05 (14 cases) |
| ltspice | 0.01% | 14 (1) | 13 | 0 | 0 | 1 | 0.15 / 0.23 | 0.08 / 0.12 (6 cases) | 13/13 | 0.05 / 0.08 (13 cases) |
| ltspice | 0.001% | 13 (1) | 11 | 0 | 0 | 2 | 0.17 / 0.26 | 0.07 / 0.11 (5 cases) | 11/11 | 0.06 / 0.09 (11 cases) |
| ngspice | 1% | 22 | 22 | 0 | 0 | 0 | 0.69 | 0.14 (1 cases) | 14/22 | 0.45 (22 cases) |
| ngspice | 0.1% | 22 | 21 | 0 | 0 | 1 | 0.76 | 0.63 (2 cases) | 14/21 | 0.50 (21 cases) |
| ngspice | 0.01% | 22 | 19 | 1 | 0 | 2 | 0.59 | 0.54 (4 cases) | 16/19 | 0.37 (19 cases) |
| ngspice | 0.001% | 20 | 16 | 0 | 2 | 2 | 0.76 | 1.40 (4 cases) | 11/16 | 0.46 (16 cases) |
| qspice | 1% | 22 | 22 | 0 | 0 | 0 | 0.15 / 0.23 | 0.09 / 0.13 (6 cases) | 22/22 | 0.07 / 0.11 (22 cases) |
| qspice | 0.1% | 22 | 20 | 1 | 0 | 1 | 0.18 / 0.27 | 0.16 / 0.24 (7 cases) | 20/20 | 0.08 / 0.12 (20 cases) |
| qspice | 0.01% | 22 | 18 | 2 | 0 | 2 | 0.15 / 0.23 | 0.11 / 0.17 (7 cases) | 18/18 | 0.06 / 0.10 (18 cases) |
| qspice | 0.001% | 19 (1) | 12 | 3 | 0 | 4 | 0.15 / 0.23 | 0.05 / 0.08 (3 cases) | 11/12 | 0.05 / 0.08 (12 cases) |

![Time to reach an error target, TurboSpice / other](plots/pareto/time_ratio_vs_error.png)
<!-- pareto:end -->

## Reference validation

On the analytic cases, each engine's own high-precision reference run (tight tolerances, capped step, Richardson-refined) is compared with the exact answer. This measures how trustworthy the converged-reference method is on the cases where we *cannot* check it.

| engine | analytic cases | median ref error/tol | worst ref error/tol | ref within tol/10 | Richardson-converged (all cases with a reference) |
|---|---|---|---|---|---|
| tspice | 65 | 1.65e-6 | 5.34e0 | 97% | 163/183 |
| ltspice | 65 | 6.09e-7 | 5.34e0 | 97% | 157/170 |
| ngspice | 60 | 4.47e-7 | 4.44e0 | 97% | 138/144 |
| qspice | 0 | - | - | - | 0/0 |

## Where TurboSpice loses on accuracy (25 case-engine pairs)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| buck_mos1 | power | qspice | 5.89e-1 | 2.05e-3 | single:ltspice |
| buck_pmos1 | power | ngspice | 7.04e-1 | 1.12e-2 | single:ltspice |
| long_sine_rc | stiff | ngspice | 1.01e1 | 2.64e-1 | consensus:ngspice+ltspice |
| buck_ideal_ccm_100k | power | ngspice | 4.21e0 | 1.66e-1 | consensus:ltspice+ngspice (unconverged) |
| buck_ideal_ccm_500k | power | ngspice | 3.30e0 | 1.42e-1 | single:ltspice |
| ltra_pulse | stiff | ngspice | 8.19e-1 | 8.82e-2 | single:ngspice (step-capped fallback) |
| adev_schmitt_relax | digital | ltspice | 1.99e1 | 2.26e0 | single:ltspice (unconverged) |
| buck_vdmos | power | ngspice | 1.40e0 | 1.60e-1 | single:ltspice |
| boost_vdmos | power | ngspice | 5.48e-1 | 8.30e-2 | consensus:ltspice+ngspice |
| long_sine_rc | stiff | qspice | 1.01e1 | 1.53e0 | consensus:ngspice+ltspice |
| buck_mos1 | power | ngspice | 5.89e-1 | 9.20e-2 | single:ltspice |
| urc_pulse | stiff | ngspice | 1.04e0 | 1.69e-1 | consensus:ngspice+ltspice |
| osc_wien | analog | qspice | 2.17e0 | 4.46e-1 | consensus:ngspice+ltspice |
| boost_vdmos | power | ltspice | 5.48e-1 | 1.16e-1 | consensus:ltspice+ngspice |
| adev_full_adder | digital | ltspice | 3.24e-1 | 8.32e-2 | single:ltspice |
| boost_vdmos | power | qspice | 5.48e-1 | 1.52e-1 | consensus:ltspice+ngspice |
| mc_divider | stiff | ltspice | 4.87e-1 | 1.46e-1 | analytic distribution |
| dickson_pump | power | qspice | 1.13e-1 | 3.40e-2 | consensus:ngspice+ltspice |
| buck_vdmos | power | qspice | 1.40e0 | 4.25e-1 | single:ltspice |
| buck_pmos1 | power | qspice | 7.04e-1 | 2.26e-1 | single:ltspice |
| adev_ripple_counter4 | digital | ltspice | 8.73e-1 | 3.03e-1 | single:ltspice (unconverged) |
| buck_sync | power | ngspice | 9.92e-1 | 3.65e-1 | consensus:ltspice+ngspice (unconverged) |
| rtl_ring3 | analog | ltspice | 1.96e-1 | 8.52e-2 | consensus:ltspice+ngspice |
| invchain_bsim3_20 | digital | ngspice | 3.43e0 | 1.58e0 | consensus:ngspice+ltspice |
| buck_ideal_dcm | power | ngspice | 2.89e1 | 1.38e1 | single:ltspice |

## Where TurboSpice wins on accuracy (106 case-engine pairs, top 25)

| case | category | vs | TurboSpice err/tol | other err/tol | reference |
|---|---|---|---|---|---|
| cmos_opamp_openloop_ac | analog | qspice | 5.88e-11 | 8.92e-1 | consensus:tspice+ltspice (incl. self) |
| cmos_opamp_openloop_ac | analog | ngspice | 5.88e-11 | 8.92e-1 | consensus:tspice+ltspice (incl. self) |
| bandgap_brokaw | analog | qspice | 1.04e-3 | 1.28e4 | consensus:ltspice+ngspice |
| bridge_tiny_rs_1m | stiff | ngspice | 4.65e-2 | 8.17e4 | consensus:ltspice+ngspice (step-capped fallback) |
| cmos_opamp_noise | acnoise | ngspice | 5.42e-6 | 8.24e-1 | consensus:tspice+ltspice (incl. self) |
| cmos_opamp_noise | acnoise | qspice | 5.42e-6 | 7.81e-1 | consensus:tspice+ltspice (incl. self) |
| vbic_ce_noise | acnoise | qspice | 7.51e-3 | 4.12e2 | consensus:ltspice+ngspice |
| cmos_opamp_noise | acnoise | ltspice | 5.42e-6 | 2.58e-1 | consensus:tspice+ltspice (incl. self) |
| mos3_cs_ac | analog | ngspice | 6.44e-3 | 9.97e1 | consensus:tspice+ltspice (incl. self) |
| mos3_cs_ac | analog | qspice | 6.44e-3 | 9.97e1 | consensus:tspice+ltspice (incl. self) |
| inductive_kick_clamped | stiff | qspice | 8.32e-3 | 1.22e2 | single:tspice (incl. self) |
| inductive_kick_clamped | stiff | ngspice | 8.32e-3 | 1.08e2 | single:tspice (incl. self) |
| lna_mos_noise | acnoise | qspice | 2.18e-2 | 2.45e2 | consensus:tspice+ltspice (incl. self) |
| lna_mos_noise | acnoise | ngspice | 2.18e-2 | 2.45e2 | consensus:tspice+ltspice (incl. self) |
| op_bjt_chain | stiff | ngspice | 5.00e-5 | 1.39e-1 | consensus:ltspice+ngspice (default runs) |
| inductive_kick_clamped | stiff | ltspice | 8.32e-3 | 1.36e1 | single:tspice (incl. self) |
| bjt_cascode_ac | analog | ngspice | 1.06e-4 | 1.58e-1 | consensus:ltspice+ngspice |
| voltage_doubler | power | ngspice | 1.47e1 | 1.45e4 | consensus:ngspice+ltspice |
| osc_astable_bjt | analog | ngspice | 2.19e-1 | 2.07e2 | consensus:ngspice+ltspice |
| osc_relaxation | analog | ngspice | 1.50e-1 | 1.25e2 | consensus:ltspice+ngspice |
| bandgap_diode | analog | ngspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| bandgap_diode | analog | ltspice | 1.48e-3 | 1.08e0 | consensus:ltspice+ngspice |
| adev_ring5 | digital | ltspice | 1.24e-1 | 8.28e1 | single:ltspice (unconverged) |
| bandgap_brokaw | analog | ngspice | 1.04e-3 | 5.79e-1 | consensus:ltspice+ngspice |
| buck_sync | power | qspice | 9.92e-1 | 4.49e2 | consensus:ltspice+ngspice (unconverged) |

## Failures (default runs)

| case | engine | status | message |
|---|---|---|---|
| buck_adev_loop | tspice | Fail |       "message": "operating point: failed to converge (direct Newton, gmin stepping, source stepping and pseudo-transient all failed)", /       "severity": "err |
| pfc_boost | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102262, timestep = 5e-19: trouble with dmod-instance d3 / run simulation(s) aborted |
| bridge_tiny_rs_1u | tspice | Timeout | timeout |
| bridge_tiny_rs_1u | ngspice | Timestep | doAnalyses: TRAN:  Timestep too small; time = 0.0102923, timestep = 6.25e-16: trouble with node "v1#branch" / run simulation(s) aborted |
| bridge_tiny_rs_1u | qspice | Timeout | timeout |

## Physics checks (default runs, residual; 0 = exact)

| case | check | tspice | ltspice | ngspice | qspice |
|---|---|---|---|---|---|
| osc_astable_bjt | periodicity | 5.75e-4 | 8.05e-4 | 4.06e-1 | 5.51e-2 |
| osc_colpitts | periodicity | 4.06e-3 | 4.89e-3 | 1.60e-2 | 6.22e-3 |
| osc_phase_shift | periodicity | 1.39e-2 | 1.39e-2 | 1.72e-2 | 1.39e-2 |
| osc_relaxation | periodicity | 8.58e-5 | 2.62e-3 | 7.25e-3 | 1.29e-4 |
| osc_wien | periodicity | 2.57e-4 | 4.79e-4 | 3.20e-2 | 1.27e-3 |
| rtl_ring3 | periodicity | 5.82e-4 | 3.14e-4 | 8.41e-3 | 5.03e-4 |
| lc_tank_1000per | lc_energy | 1.70e-1 | 1.70e-1 | 1.80e-12 | 2.90e-1 |
| lc_tank_100per | lc_energy | 1.82e-2 | 1.82e-2 | 3.31e-13 | 5.86e-2 |
| rc_step_0 | charge | 1.22e-7 | 1.22e-7 | 5.00e-6 | 6.95e-6 |
| rc_step_1 | charge | 2.87e-7 | 2.87e-7 | 6.16e-6 | 5.71e-5 |
| rc_step_2 | charge | 2.64e-7 | 2.64e-7 | 5.00e-6 | 8.02e-6 |
| rc_step_3 | charge | 5.80e-6 | 5.80e-6 | 1.57e-4 | 1.14e-4 |
| rc_step_4 | charge | 2.76e-7 | 2.76e-7 | 6.92e-6 | 2.82e-4 |
| adev_ring5 | periodicity | 1.06e-5 | 1.47e-7 | - | - |
| adev_schmitt_relax | periodicity | 1.90e-5 | 3.48e-5 | - | - |
| adev_schmitt_relax_trise | periodicity | 6.38e-6 | 1.93e-6 | - | - |
| ring_bsim3_11 | periodicity | 1.56e-3 | 1.56e-3 | 1.66e-3 | 2.04e-3 |
| ring_bsim4_11 | periodicity | 5.75e-4 | 5.75e-4 | 5.43e-4 | 5.56e-4 |
| ring_l1_11 | periodicity | 5.87e-3 | 4.19e-3 | 1.21e-1 | 1.72e-3 |
| ring_l1_21 | periodicity | 6.01e-3 | 4.52e-3 | 2.39e-1 | 6.46e-3 |
| ring_l1_5 | periodicity | 1.70e-4 | 1.55e-4 | 4.75e-2 | 2.18e-3 |
| ring_l1_51 | periodicity | 9.12e-3 | 6.45e-3 | 2.52e-1 | 8.88e-3 |
| ring_l3_11 | periodicity | 1.67e-3 | 3.97e-3 | 3.11e-2 | 7.03e-3 |
| ring_l3_5 | periodicity | 3.34e-3 | 2.02e-3 | 8.08e-3 | 2.52e-3 |
| ring_mesfet_5 | periodicity | - | - | - | - |
| boost_ideal_ccm | energy | 1.17e-4 | 4.85e-5 | 2.23e-4 | 3.24e-2 |
| boost_ideal_ccm | kcl | 1.61e-16 | 1.65e-14 | 9.85e-16 | 1.33e-16 |
| boost_ideal_ccm | periodicity | 4.09e-4 | 4.07e-4 | 4.09e-4 | 4.26e-4 |
| boost_ideal_dcm | energy | 4.19e-3 | 3.03e-3 | 2.44e-3 | 9.39e-3 |
| boost_ideal_dcm | kcl | 8.13e-17 | 1.73e-14 | 1.22e-15 | 1.10e-16 |
| boost_ideal_dcm | periodicity | 5.64e-2 | 5.30e-2 | 1.85e-1 | 2.05e-2 |
| buck_ideal_ccm_100k | energy | 2.36e-5 | 4.65e-5 | 5.42e-7 | 6.46e-3 |
| buck_ideal_ccm_100k | kcl | 2.51e-13 | 2.89e-10 | 2.17e-11 | 1.61e-10 |
| buck_ideal_ccm_100k | periodicity | 3.41e-11 | 3.81e-11 | 1.37e-10 | 6.20e-7 |
| buck_ideal_ccm_500k | energy | 1.09e-5 | 2.18e-4 | 8.15e-6 | 3.01e-3 |
| buck_ideal_ccm_500k | kcl | 2.57e-14 | 4.13e-10 | 5.80e-12 | 4.99e-11 |
| buck_ideal_ccm_500k | periodicity | 4.84e-9 | 7.40e-8 | 5.52e-10 | 5.37e-7 |
| buck_ideal_dcm | energy | 8.99e-4 | 1.17e-3 | 2.17e-3 | 2.90e-2 |
| buck_ideal_dcm | kcl | 4.56e-9 | 1.06e-9 | 3.54e-11 | 1.67e-10 |
| buck_ideal_dcm | periodicity | 6.32e-3 | 5.70e-3 | 1.63e-3 | 3.29e-1 |
| buck_ideal_long | energy | 2.71e-5 | 1.15e-4 | 8.29e-7 | 3.96e-3 |
| buck_ideal_long | kcl | 1.59e-9 | 2.80e-9 | 2.46e-11 | 5.19e-10 |
| buck_ideal_long | periodicity | 2.31e-13 | 2.49e-8 | 8.74e-9 | 2.25e-6 |
| buck_sync | kcl | 1.93e-14 | 1.09e-10 | 1.88e-10 | 4.10e-9 |
| buck_sync | periodicity | 1.89e-7 | 5.97e-4 | 1.92e-7 | 1.85e-6 |
| relax_hardcomp | periodicity | 7.43e-6 | 1.07e-4 | 2.95e-1 | 2.40e-4 |

## Worst cases (plots)

### invchain_l3_20

![invchain_l3_20](plots/invchain_l3_20.png)

### rlc_series_q20p0

![rlc_series_q20p0](plots/rlc_series_q20p0.png)

### buck_ideal_dcm

![buck_ideal_dcm](plots/buck_ideal_dcm.png)

### ring_l3_5

![ring_l3_5](plots/ring_l3_5.png)

### ring_l3_11

![ring_l3_11](plots/ring_l3_11.png)

### buck_ideal_diode

![buck_ideal_diode](plots/buck_ideal_diode.png)

### adev_schmitt_relax

![adev_schmitt_relax](plots/adev_schmitt_relax.png)

### lc_tank_1000per

![lc_tank_1000per](plots/lc_tank_1000per.png)


## All cases

Error columns are error/tol (primary metric; <=1 is within tolerance). Time columns are seconds: wall time of the process for TurboSpice and ngspice, LTspice's own "Total elapsed time" (as run, emulated) for LTspice.

| case | cat | analysis | tol | reference (tspice) | tspice err/tol | tspice s | tspice pts | ltspice err/tol | ltspice s | ltspice pts | ngspice err/tol | ngspice s | ngspice pts | qspice err/tol | qspice s | qspice pts |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cmos_opamp_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 5.42e-6 | 0.005 | 71 | 2.58e-1 | 0.080 | 71 | 8.24e-1 | 0.011 | 71 | 7.81e-1 | 0.075 | 70 |
| diffpair_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 4.68e-5 | 0.005 | 81 | 4.68e-5 | 0.070 | 81 | 4.22e-2 | 0.010 | 81 | 7.46e-4 | 0.083 | 80 |
| gyrator_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.03e-13 | 0.005 | 401 | 1.85e-13 | 0.061 | 401 | 3.69e-13 | 0.011 | 401 | 4.26e-13 | 0.080 | 401 |
| jfet_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.63e-5 | 0.005 | 81 | 3.63e-5 | 0.066 | 81 | 6.71e-2 | 0.011 | 81 | 5.96e-2 | 0.083 | 80 |
| laplace_lp2_ac | acnoise | Ac | 1e-3 | analytic | 5.09e-10 | 0.005 | 161 | 5.09e-10 | 0.063 | 161 | n/a | | | n/a | | |
| lc_lossy_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.28e-12 | 0.005 | 201 | 1.30e-12 | 0.062 | 201 | 1.29e-12 | 0.010 | 201 | 2.97e-3 | 0.081 | 200 |
| lna_bjt_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.65e-3 | 0.005 | 101 | 2.65e-3 | 0.070 | 101 | 6.79e-2 | 0.011 | 101 | 2.19e-1 | 0.084 | 101 |
| lna_bjt_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 2.47e-3 | 0.005 | 101 | 2.47e-3 | 0.070 | 101 | 6.30e-2 | 0.011 | 101 | 6.27e-2 | 0.089 | 101 |
| lna_mos_noise | acnoise | Noise | 1e-3 | consensus:tspice+ltspice (incl. self) | 2.18e-2 | 0.005 | 121 | 2.18e-2 | 0.070 | 121 | 2.45e2 | 0.011 | 121 | 2.45e2 | 0.084 | 121 |
| ltra_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.23e-11 | 0.005 | 401 | 1.05e-11 | 0.063 | 401 | 2.39e-11 | 0.010 | 401 | 2.95e-12 | 0.083 | 401 |
| mesfet_cs_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.29e-11 | 0.005 | 121 | 2.39e-7 | 0.066 | 121 | 2.38e-7 | 0.010 | 121 | 1.18e-6 | 0.086 | 121 |
| mesfet_cs_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.005 | 71 | 3.60e-5 | 0.066 | 71 | 6.81e-4 | 0.010 | 71 | 5.14e-4 | 0.088 | 70 |
| ota_gmc_biquad_ac | acnoise | Ac | 1e-3 | analytic | 1.84e-13 | 0.005 | 241 | 6.29e-7 | 0.063 | 241 | n/a | | | n/a | | |
| ota_gmc_lowpass_ac | acnoise | Ac | 1e-3 | analytic | 1.06e-13 | 0.005 | 121 | 6.07e-7 | 0.063 | 121 | n/a | | | n/a | | |
| ota_noise | acnoise | Noise | 1e-3 | single:ltspice | 7.68e-6 | 0.005 | 71 | 7.68e-6 | 0.066 | 71 | n/a | | | n/a | | |
| twin_t_notch | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.06e-12 | 0.005 | 401 | 2.02e-12 | 0.061 | 401 | 1.44e-12 | 0.010 | 401 | 1.50e-12 | 0.072 | 401 |
| urc_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 1.15e-11 | 0.005 | 141 | 1.15e-11 | 0.065 | 141 | 1.15e-11 | 0.011 | 141 | 1.15e-11 | 0.083 | 141 |
| vbic_ce_ac | acnoise | Ac | 1e-3 | consensus:ltspice+ngspice | 2.89e-8 | 0.005 | 141 | 1.39e-3 | 0.069 | 141 | 2.09e-2 | 0.010 | 141 | 2.08e-2 | 0.086 | 141 |
| vbic_ce_noise | acnoise | Noise | 1e-3 | consensus:ltspice+ngspice | 7.51e-3 | 0.005 | 71 | 7.40e-3 | 0.071 | 71 | 3.25e-3 | 0.011 | 71 | 4.12e2 | 0.087 | 70 |
| bandgap_brokaw | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.04e-3 | 0.005 | 34 | 1.88e-3 | 0.066 | 34 | 5.79e-1 | 0.011 | 34 | 1.28e4 | 0.085 | 34 |
| bandgap_diode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.48e-3 | 0.005 | 34 | 1.08e0 | 0.216 | 34 | 1.08e0 | 0.010 | 34 | 2.88e-2 | 0.084 | 34 |
| bjt_cascode_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.06e-4 | 0.005 | 161 | 1.06e-4 | 0.070 | 161 | 1.58e-1 | 0.010 | 161 | 2.11e-3 | 0.075 | 161 |
| bjt_ce_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 0 | 0.005 | 181 | 0 | 0.067 | 181 | 0 | 0.010 | 181 | 0 | 0.082 | 181 |
| bjt_ce_tran | analog | Tran | 1e-3 | contested | - | 0.005 | 1042 | - | 0.071 | 1042 | - | 0.016 | 208 | - | 0.088 | 1051 |
| bjt_classab | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 9.53e-3 | 0.009 | 1050 | 8.78e-3 | 0.081 | 1050 | 2.52e-1 | 0.013 | 213 | 6.23e-2 | 0.092 | 1050 |
| bjt_diffpair_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 5.83e-6 | 0.008 | 301 | 1.03e-5 | 0.067 | 301 | 1.44e-4 | 0.010 | 301 | 1.08e-4 | 0.086 | 301 |
| bjt_follower | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.02e-5 | 0.005 | 1042 | 1.03e-5 | 0.072 | 1042 | 2.23e-4 | 0.010 | 208 | 2.85e-4 | 0.091 | 1042 |
| cmos_opamp_follower | analog | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 1.67e0 | 0.010 | 1090 | 1.88e0 | 0.088 | 1089 | 5.73e0 | 0.011 | 266 | 1.89e0 | 0.094 | 1121 |
| cmos_opamp_openloop_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 5.88e-11 | 0.005 | 181 | 3.55e-11 | 0.081 | 181 | 8.92e-1 | 0.011 | 181 | 8.92e-1 | 0.085 | 181 |
| jfet_follower | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 5.17e-3 | 0.008 | 1042 | 5.17e-3 | 0.070 | 1042 | 4.03e-2 | 0.010 | 208 | 1.44e-2 | 0.087 | 1042 |
| mfb_bandpass_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 4.71e-13 | 0.005 | 251 | 4.61e-13 | 0.235 | 251 | 6.19e-13 | 0.011 | 251 | 3.42e-12 | 0.088 | 250 |
| mirror_bjt_simple | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-6 | 0.007 | 201 | 1.44e-6 | 0.066 | 201 | 2.65e-3 | 0.011 | 201 | 2.79e-5 | 0.083 | 201 |
| mirror_bjt_widlar | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.22e-5 | 0.007 | 201 | 1.22e-5 | 0.067 | 201 | 1.61e-3 | 0.011 | 201 | 2.37e-4 | 0.090 | 201 |
| mirror_bjt_wilson | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 3.62e-5 | 0.008 | 201 | 3.62e-5 | 0.069 | 201 | 2.44e-2 | 0.010 | 201 | 7.04e-4 | 0.084 | 201 |
| mirror_mos_cascode | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 4.25e-10 | 0.005 | 201 | 6.53e-9 | 0.068 | 201 | 4.21e-4 | 0.011 | 201 | 2.37e-6 | 0.083 | 201 |
| mos1_cs_dc | analog | Dc | 1e-3 | consensus:ltspice+ngspice | 1.44e-5 | 0.005 | 501 | 2.62e-3 | 0.065 | 501 | 2.62e-3 | 0.011 | 501 | 9.21e-8 | 0.087 | 501 |
| mos3_cs_ac | analog | Ac | 1e-3 | consensus:tspice+ltspice (incl. self) | 6.44e-3 | 0.005 | 141 | 6.44e-3 | 0.068 | 141 | 9.97e1 | 0.011 | 141 | 9.97e1 | 0.088 | 141 |
| opamp_integrator | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.03e-2 | 0.005 | 1053 | 2.03e-2 | 0.231 | 1053 | 3.50e-1 | 0.010 | 325 | 5.52e-1 | 0.089 | 1159 |
| opamp_noninv_g11 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 7.18e-4 | 0.007 | 1445 | 4.50e-3 | 0.230 | 1445 | 1.72e-2 | 0.010 | 212 | 8.08e-4 | 0.083 | 1048 |
| opamp_noninv_g2 | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 1.52e-4 | 0.005 | 1108 | 1.57e-4 | 0.231 | 1108 | 6.84e-3 | 0.010 | 211 | 1.42e-4 | 0.085 | 1048 |
| osc_astable_bjt | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 2.19e-1 | 0.013 | 1789 | 4.83e-1 | 0.081 | 1767 | 2.07e2 | 0.013 | 388 | 3.92e0 | 0.095 | 1590 |
| osc_colpitts | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.47e1 | 0.025 | 5344 | 1.32e1 | 0.102 | 5124 | 5.22e1 | 0.016 | 1711 | 1.82e1 | 0.104 | 4019 |
| osc_phase_shift | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e0 | 0.008 | 1063 | 2.06e0 | 0.231 | 1063 | 5.20e1 | 0.010 | 239 | 2.06e0 | 0.086 | 1093 |
| osc_relaxation | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.50e-1 | 0.008 | 2406 | 3.05e0 | 0.234 | 1578 | 1.25e2 | 0.011 | 275 | 1.81e1 | 0.091 | 1151 |
| osc_wien | analog | Tran | 1e-3 | consensus:ngspice+ltspice | 2.17e0 | 0.012 | 5358 | 2.05e0 | 0.253 | 5221 | 1.54e1 | 0.033 | 2327 | 4.46e-1 | 0.100 | 4020 |
| rtl_ring3 | analog | Tran | 1e-3 | consensus:ltspice+ngspice | 1.96e-1 | 0.010 | 1054 | 8.52e-2 | 0.078 | 1050 | 8.19e-1 | 0.010 | 216 | 2.36e1 | 0.090 | 1035 |
| sallenkey_macro_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 1.69e-11 | 0.005 | 241 | 1.69e-11 | 0.225 | 241 | 1.70e-11 | 0.011 | 241 | 1.70e-11 | 0.089 | 240 |
| state_variable_ac | analog | Ac | 1e-3 | consensus:ltspice+ngspice | 5.01e-9 | 0.005 | 161 | 5.01e-9 | 0.230 | 161 | 3.37e-9 | 0.010 | 161 | 3.81e-9 | 0.080 | 160 |
| ac_rc_highpass | analytic | Ac | 1e-3 | analytic | 9.33e-14 | 0.005 | 181 | 1.23e-13 | 0.063 | 181 | 1.21e-13 | 0.011 | 181 | 2.22e-11 | 0.082 | 181 |
| ac_rc_lowpass | analytic | Ac | 1e-3 | analytic | 9.85e-14 | 0.005 | 181 | 1.26e-13 | 0.060 | 181 | 9.77e-14 | 0.010 | 181 | 9.73e-14 | 0.081 | 181 |
| ac_rlc_bandpass_q1 | analytic | Ac | 1e-3 | analytic | 3.59e-13 | 0.005 | 401 | 2.69e-13 | 0.061 | 401 | 2.50e-13 | 0.011 | 401 | 3.38e-4 | 0.089 | 400 |
| ac_rlc_bandpass_q10 | analytic | Ac | 1e-3 | analytic | 1.27e-12 | 0.005 | 401 | 4.13e-13 | 0.060 | 401 | 3.67e-13 | 0.010 | 401 | 4.58e-4 | 0.084 | 400 |
| ac_rlc_bandpass_q300 | analytic | Ac | 1e-3 | analytic | 8.57e-10 | 0.005 | 401 | 8.57e-10 | 0.061 | 401 | 8.57e-10 | 0.011 | 401 | 1.17e-3 | 0.086 | 400 |
| ctrl_sources_op | analytic | Op | 1e-6 | analytic | 0 | 0.005 | 1 | 0 | 0.060 | 1 | 0 | 0.010 | 1 | 0 | 0.085 | 1 |
| diode_iv_0 | analytic | Dc | 1e-4 | analytic | 1.07e-2 | 0.005 | 201 | 1.95e-1 | 0.062 | 201 | 7.20e-1 | 0.010 | 201 | 6.17e-7 | 0.095 | 201 |
| diode_iv_1 | analytic | Dc | 1e-4 | analytic | 1.03e-2 | 0.005 | 201 | 5.58e-1 | 0.063 | 201 | 3.84e-1 | 0.010 | 201 | 4.59e-8 | 0.087 | 201 |
| diode_iv_2 | analytic | Dc | 1e-4 | analytic | 1.02e-2 | 0.005 | 201 | 2.21e-1 | 0.063 | 201 | 1.66e-1 | 0.010 | 201 | 1.36e-6 | 0.086 | 201 |
| diode_res_0 | analytic | Dc | 1e-4 | analytic | 3.66e-3 | 0.005 | 121 | 4.29e-2 | 0.063 | 121 | 4.19e-2 | 0.010 | 121 | 2.44e-8 | 0.084 | 121 |
| diode_res_1 | analytic | Dc | 1e-4 | analytic | 4.12e-3 | 0.005 | 121 | 5.04e-2 | 0.062 | 121 | 4.94e-2 | 0.011 | 121 | 6.26e-9 | 0.083 | 121 |
| lc_butter3_ac | analytic | Ac | 1e-3 | analytic | 1.12e-9 | 0.005 | 201 | 1.12e-9 | 0.060 | 201 | 1.12e-9 | 0.011 | 201 | 2.95e-3 | 0.085 | 200 |
| lc_butter3_step | analytic | Tran | 1e-3 | analytic | 2.23e-2 | 0.005 | 1066 | 2.23e-2 | 0.068 | 1066 | 5.26e-1 | 0.010 | 223 | 2.80e-2 | 0.087 | 1060 |
| lc_butter5_ac | analytic | Ac | 1e-3 | analytic | 7.08e-10 | 0.005 | 201 | 7.08e-10 | 0.060 | 201 | 7.08e-10 | 0.010 | 201 | 2.44e-3 | 0.083 | 200 |
| lc_butter5_step | analytic | Tran | 1e-3 | analytic | 3.41e-2 | 0.005 | 1069 | 3.41e-2 | 0.067 | 1069 | 7.92e-1 | 0.011 | 226 | 3.51e-2 | 0.085 | 1064 |
| lc_butter7_ac | analytic | Ac | 1e-3 | analytic | 1.16e-9 | 0.005 | 201 | 1.16e-9 | 0.062 | 201 | 1.16e-9 | 0.010 | 201 | 2.58e-3 | 0.082 | 200 |
| lc_butter9_ac | analytic | Ac | 1e-3 | analytic | 1.27e-9 | 0.005 | 201 | 1.27e-9 | 0.062 | 201 | 1.27e-9 | 0.010 | 201 | 2.67e-3 | 0.083 | 200 |
| lc_cheby3_ac | analytic | Ac | 1e-3 | analytic | 7.97e-10 | 0.005 | 201 | 7.97e-10 | 0.060 | 201 | 7.97e-10 | 0.011 | 201 | 2.70e-3 | 0.080 | 200 |
| lc_cheby5_ac | analytic | Ac | 1e-3 | analytic | 5.20e-10 | 0.005 | 201 | 5.20e-10 | 0.061 | 201 | 5.20e-10 | 0.011 | 201 | 2.02e-3 | 0.084 | 200 |
| lc_cheby5_step | analytic | Tran | 1e-3 | analytic | 6.04e-2 | 0.005 | 1068 | 6.04e-2 | 0.068 | 1068 | 1.45e0 | 0.011 | 226 | 5.86e-2 | 0.087 | 1061 |
| lc_cheby7_ac | analytic | Ac | 1e-3 | analytic | 3.11e-10 | 0.005 | 201 | 3.11e-10 | 0.061 | 201 | 3.11e-10 | 0.010 | 201 | 2.33e-3 | 0.085 | 200 |
| lc_tank_1000per | analytic | Tran | 1e-2 | analytic | 1.87e1 | 0.013 | 12916 | 2.05e1 | 0.107 | 12912 | 5.82e1 | 0.083 | 50017 | 1.12e1 | 0.091 | 11472 |
| lc_tank_100per | analytic | Tran | 1e-2 | analytic | 1.58e1 | 0.005 | 1359 | 1.58e1 | 0.068 | 1357 | 2.74e1 | 0.018 | 5018 | 4.79e1 | 0.088 | 1241 |
| lossy_integrator_step | analytic | Tran | 1e-3 | analytic | 4.26e-4 | 0.005 | 1054 | 4.26e-4 | 0.066 | 1054 | 1.46e-2 | 0.011 | 221 | 1.74e-2 | 0.085 | 1067 |
| noise_inv_amp | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 31 | 4.71e-4 | 0.060 | 31 | 1.74e-4 | 0.010 | 31 | 0 | 0.084 | 30 |
| noise_rc | analytic | Noise | 1e-3 | analytic | 4.84e-4 | 0.005 | 71 | 4.49e-4 | 0.061 | 71 | 1.66e-4 | 0.011 | 71 | 1.55e-13 | 0.083 | 70 |
| noise_rc_network | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.005 | 61 | 4.71e-4 | 0.063 | 61 | 1.74e-4 | 0.011 | 61 | 9.64e-13 | 0.081 | 60 |
| noise_rdivider | analytic | Noise | 1e-3 | analytic | 5.07e-4 | 0.006 | 31 | 4.71e-4 | 0.060 | 31 | 1.74e-4 | 0.009 | 31 | 0 | 0.076 | 30 |
| opamp_1pole_noninv_ac | analytic | Ac | 1e-3 | analytic | 1.98e-13 | 0.006 | 161 | 1.31e-13 | 0.061 | 161 | 1.65e-13 | 0.009 | 161 | 1.31e-13 | 0.082 | 161 |
| opamp_1pole_noninv_step | analytic | Tran | 1e-3 | analytic | 4.88e-5 | 0.005 | 1051 | 4.88e-5 | 0.068 | 1051 | 1.42e-3 | 0.010 | 218 | 2.68e-2 | 0.092 | 1054 |
| rc_ladder_ac_16 | analytic | Ac | 1e-3 | analytic | 1.95e-12 | 0.006 | 121 | 1.87e-12 | 0.064 | 121 | 1.84e-12 | 0.009 | 121 | 1.91e-12 | 0.087 | 121 |
| rc_ladder_ac_4 | analytic | Ac | 1e-3 | analytic | 3.82e-13 | 0.005 | 121 | 4.07e-13 | 0.061 | 121 | 3.95e-13 | 0.009 | 121 | 3.83e-13 | 0.083 | 121 |
| rc_ladder_tran_2 | analytic | Tran | 1e-3 | analytic | 1.67e-3 | 0.006 | 1055 | 1.67e-3 | 0.066 | 1055 | 3.68e-2 | 0.010 | 220 | 2.10e-2 | 0.085 | 1058 |
| rc_ladder_tran_3 | analytic | Tran | 1e-3 | analytic | 2.51e-3 | 0.006 | 1059 | 2.51e-3 | 0.067 | 1059 | 5.53e-2 | 0.009 | 221 | 1.14e-2 | 0.081 | 1056 |
| rc_ladder_tran_5 | analytic | Tran | 1e-3 | analytic | 3.52e-3 | 0.006 | 1065 | 3.52e-3 | 0.069 | 1065 | 6.95e-2 | 0.012 | 224 | 5.56e-3 | 0.102 | 1065 |
| rc_ladder_tran_8 | analytic | Tran | 1e-3 | analytic | 4.10e-3 | 0.005 | 1071 | 4.10e-3 | 0.069 | 1071 | 7.49e-2 | 0.012 | 229 | 3.48e-3 | 0.084 | 1068 |
| rc_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.006 | 1057 | 8.98e-4 | 0.065 | 1057 | 2.24e-2 | 0.010 | 222 | 1.47e-3 | 0.089 | 1065 |
| rc_step_1 | analytic | Tran | 1e-3 | analytic | 6.96e-4 | 0.005 | 1054 | 6.96e-4 | 0.066 | 1054 | 2.25e-2 | 0.012 | 220 | 1.70e-2 | 0.081 | 1055 |
| rc_step_2 | analytic | Tran | 1e-3 | analytic | 9.22e-4 | 0.006 | 1062 | 9.22e-4 | 0.066 | 1062 | 2.24e-2 | 0.012 | 222 | 1.56e-3 | 0.083 | 1080 |
| rc_step_3 | analytic | Tran | 1e-3 | analytic | 1.23e-3 | 0.005 | 1048 | 1.23e-3 | 0.066 | 1048 | 5.73e-2 | 0.009 | 216 | 3.12e-2 | 0.085 | 1053 |
| rc_step_4 | analytic | Tran | 1e-3 | analytic | 8.64e-4 | 0.006 | 1056 | 8.64e-4 | 0.065 | 1056 | 1.92e-2 | 0.012 | 218 | 7.43e-2 | 0.084 | 1055 |
| rgrid_op_10 | analytic | Op | 1e-6 | analytic | 6.25e-9 | 0.006 | 1 | 4.71e-9 | 0.104 | 1 | 1.39e-8 | 0.010 | 1 | 1.39e-8 | 0.109 | 1 |
| rgrid_op_30 | analytic | Op | 1e-6 | analytic | 1.31e-7 | 0.012 | 1 | 1.68e-7 | 1.112 | 1 | 1.56e-7 | 0.021 | 1 | 2.09e-7 | 2.011 | 1 |
| rl_step_0 | analytic | Tran | 1e-3 | analytic | 8.98e-4 | 0.006 | 1057 | 8.98e-4 | 0.066 | 1057 | 2.24e-2 | 0.009 | 222 | 1.57e-3 | 0.089 | 1066 |
| rl_step_1 | analytic | Tran | 1e-3 | analytic | 1.93e-2 | 0.006 | 1057 | 1.93e-2 | 0.066 | 1057 | 2.24e-2 | 0.009 | 222 | 3.21e-2 | 0.080 | 1035 |
| rl_step_2 | analytic | Tran | 1e-3 | analytic | 8.99e-4 | 0.005 | 1057 | 8.99e-4 | 0.066 | 1057 | 2.24e-2 | 0.012 | 222 | 1.59e-3 | 0.093 | 1057 |
| rlc_parallel_0 | analytic | Tran | 1e-3 | analytic | 2.45e-2 | 0.006 | 1063 | 2.45e-2 | 0.067 | 1063 | 5.98e-1 | 0.009 | 220 | 4.97e-2 | 0.088 | 1068 |
| rlc_parallel_1 | analytic | Tran | 1e-3 | analytic | 2.35e0 | 0.005 | 1072 | 2.35e0 | 0.066 | 1072 | 5.47e1 | 0.010 | 223 | 2.33e0 | 0.089 | 1075 |
| rlc_series_q0p1 | analytic | Tran | 1e-3 | analytic | 1.81e-3 | 0.005 | 1063 | 1.81e-3 | 0.067 | 1063 | 1.38e-2 | 0.009 | 221 | 4.15e-3 | 0.088 | 1053 |
| rlc_series_q0p49 | analytic | Tran | 1e-3 | analytic | 9.15e-3 | 0.006 | 1062 | 9.15e-3 | 0.068 | 1062 | 1.95e-1 | 0.012 | 221 | 1.13e-2 | 0.082 | 1054 |
| rlc_series_q0p7071 | analytic | Tran | 1e-3 | analytic | 1.40e-2 | 0.006 | 1060 | 1.40e-2 | 0.067 | 1060 | 3.17e-1 | 0.009 | 221 | 1.69e-2 | 0.090 | 1054 |
| rlc_series_q20p0 | analytic | Tran | 1e-3 | analytic | 3.81e1 | 0.006 | 1233 | 3.81e1 | 0.070 | 1233 | 7.57e1 | 0.012 | 693 | 4.02e1 | 0.085 | 1157 |
| rlc_series_q2p0 | analytic | Tran | 1e-3 | analytic | 5.10e-2 | 0.006 | 1063 | 5.10e-2 | 0.067 | 1063 | 1.25e0 | 0.011 | 220 | 5.34e-2 | 0.086 | 1055 |
| sallenkey_ac | analytic | Ac | 1e-3 | analytic | 6.41e-11 | 0.006 | 241 | 8.83e-11 | 0.061 | 241 | 2.03e-13 | 0.010 | 241 | 1.98e-13 | 0.094 | 240 |
| sallenkey_step | analytic | Tran | 1e-3 | analytic | 4.70e-3 | 0.006 | 1057 | 4.70e-3 | 0.066 | 1057 | 1.16e-1 | 0.011 | 221 | 2.28e-2 | 0.087 | 1058 |
| tline_lowz | analytic | Tran | 3e-3 | analytic | 4.42e-2 | 0.005 | 1047 | 4.42e-2 | 0.067 | 1047 | 5.48e-13 | 0.009 | 214 | 4.53e-2 | 0.091 | 1032 |
| tline_matched | analytic | Tran | 3e-3 | analytic | 1.07e-12 | 0.005 | 1047 | 1.07e-12 | 0.067 | 1047 | 9.92e-13 | 0.009 | 214 | 9.25e-13 | 0.092 | 1032 |
| tline_mismatch | analytic | Tran | 3e-3 | analytic | 2.21e-2 | 0.005 | 1047 | 2.21e-2 | 0.067 | 1047 | 7.57e-13 | 0.010 | 214 | 2.38e-2 | 0.087 | 1032 |
| tline_open | analytic | Tran | 3e-3 | analytic | 1.09e-12 | 0.005 | 1047 | 1.06e-12 | 0.068 | 1047 | 9.31e-13 | 0.009 | 214 | 9.52e-13 | 0.081 | 1032 |
| adev_counter_div6 | digital | Tran | 1e-3 | single:ltspice | 4.61e-3 | 0.006 | 1099 | 4.41e-3 | 0.071 | 1099 | n/a | | | n/a | | |
| adev_full_adder | digital | Tran | 3e-3 | single:ltspice | 3.24e-1 | 0.005 | 1341 | 8.32e-2 | 0.074 | 1256 | n/a | | | n/a | | |
| adev_ring5 | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.24e-1 | 0.008 | 2021 | 8.28e1 | 0.076 | 1486 | n/a | | | n/a | | |
| adev_ripple_counter4 | digital | Tran | 3e-3 | single:ltspice (unconverged) | 8.73e-1 | 0.006 | 1645 | 3.03e-1 | 0.077 | 1691 | n/a | | | n/a | | |
| adev_schmitt_relax | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.99e1 | 0.006 | 1108 | 2.26e0 | 0.068 | 1150 | n/a | | | n/a | | |
| adev_schmitt_relax_trise | digital | Tran | 1e-3 | single:ltspice (unconverged) | 4.42e0 | 0.006 | 1253 | 3.22e0 | 0.069 | 1146 | n/a | | | n/a | | |
| adev_sigma_delta | digital | Tran | 1e-3 | single:ltspice | 1.94e-2 | 0.006 | 2935 | 1.94e-2 | 0.078 | 2935 | n/a | | | n/a | | |
| adev_xor_phase | digital | Tran | 1e-3 | single:ltspice (unconverged) | 1.14e0 | 0.009 | 6232 | 3.19e0 | 0.080 | 4619 | n/a | | | n/a | | |
| inv_vtc_bsim3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.02e-5 | 0.006 | 501 | 2.95e-2 | 0.071 | 501 | 2.95e-2 | 0.012 | 501 | 4.75e-3 | 0.095 | 501 |
| inv_vtc_l1 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 6.68e-5 | 0.006 | 501 | 3.20e-2 | 0.070 | 501 | 3.20e-2 | 0.010 | 501 | 4.85e-8 | 0.087 | 501 |
| inv_vtc_l3 | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.14e-2 | 0.006 | 501 | 9.72e-2 | 0.069 | 501 | 1.52e-2 | 0.009 | 501 | 3.97e-5 | 0.090 | 501 |
| invchain_bsim3_20 | digital | Tran | 3e-3 | consensus:ngspice+ltspice | 3.43e0 | 0.035 | 1047 | 3.43e0 | 0.102 | 1047 | 1.58e0 | 0.046 | 1544 | 3.01e0 | 0.138 | 1094 |
| invchain_bsim4_20 | digital | Tran | 3e-3 | consensus:ltspice+ngspice | 4.51e-1 | 0.068 | 1047 | 4.57e-1 | 0.120 | 1047 | 2.57e-1 | 0.067 | 1544 | 6.20e-1 | 0.184 | 1079 |
| invchain_l1_100 | digital | Tran | 3e-3 | consensus:ltspice+tspice (incl. self) | 6.15e0 | 0.321 | 2874 | 6.38e0 | 0.441 | 2865 | 5.38e1 | 0.108 | 1549 | 4.77e1 | 0.652 | 2253 |
| invchain_l1_20 | digital | Tran | 3e-3 | consensus:tspice+ltspice (incl. self) | 1.79e0 | 0.030 | 1512 | 1.77e0 | 0.115 | 1504 | 1.86e1 | 0.024 | 1550 | 1.87e1 | 0.141 | 1407 |
| invchain_l1_5 | digital | Tran | 3e-3 | consensus:tspice+ltspice (incl. self) | 3.00e-1 | 0.009 | 1195 | 3.20e-1 | 0.083 | 1199 | 3.14e0 | 0.015 | 1547 | 3.26e0 | 0.097 | 1175 |
| invchain_l3_20 | digital | Tran | 3e-3 | single:ngspice | 3.98e1 | 0.027 | 1168 | - | 0.100 | 1176 | 4.29e1 | 0.028 | 1544 | - | 0.126 | 1110 |
| nand2_vtc | digital | Dc | 1e-3 | consensus:ltspice+ngspice | 4.65e-5 | 0.006 | 501 | 2.19e-2 | 0.071 | 501 | 2.12e-2 | 0.010 | 501 | 1.28e-7 | 0.080 | 501 |
| ring_bsim3_11 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 5.30e0 | 0.024 | 1042 | 5.29e0 | 0.095 | 1042 | 5.19e0 | 0.026 | 1008 | 5.30e0 | 0.120 | 1033 |
| ring_bsim4_11 | digital | Tran | 1e-3 | consensus:ltspice+ngspice | 2.38e0 | 0.038 | 1042 | 2.37e0 | 0.103 | 1042 | 2.23e0 | 0.034 | 1008 | 2.11e0 | 0.153 | 1031 |
| ring_l1_11 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 3.51e0 | 0.236 | 18484 | 2.95e0 | 0.390 | 19011 | 5.44e1 | 0.104 | 6673 | 1.80e1 | 0.586 | 17676 |
| ring_l1_21 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 2.74e0 | 0.863 | 37016 | 2.89e0 | 1.106 | 36637 | 5.96e1 | 0.295 | 12540 | 1.82e1 | 1.906 | 33852 |
| ring_l1_5 | digital | Tran | 1e-3 | consensus:ltspice+tspice (incl. self) | 3.23e0 | 0.060 | 9731 | 2.66e0 | 0.163 | 9731 | 5.05e1 | 0.031 | 3135 | 1.84e1 | 0.197 | 7908 |
| ring_l1_51 | digital | Tran | 1e-3 | consensus:tspice+ltspice (incl. self) | 3.79e0 | 4.595 | 80235 | 4.02e0 | 4.597 | 78148 | 5.68e1 | 1.734 | 30842 | 1.82e1 | 10.962 | 82101 |
| ring_l3_11 | digital | Tran | 1e-3 | single:ngspice | 2.80e1 | 0.097 | 6511 | - | 0.197 | 7017 | 7.83e1 | 0.042 | 2292 | - | 0.197 | 3725 |
| ring_l3_5 | digital | Tran | 1e-3 | single:ngspice | 2.89e1 | 0.026 | 3010 | - | 0.103 | 2988 | 8.11e1 | 0.018 | 1080 | - | 0.115 | 1694 |
| ring_mesfet_5 | digital | Tran | 1e-3 | consensus:ngspice+ltspice | 8.12e-4 | 0.009 | 1042 | 3.40e-3 | 0.075 | 1042 | 4.01e-3 | 0.015 | 2008 | 8.60e-2 | 0.084 | 1025 |
| sr_latch | digital | Tran | 3e-3 | contested | - | 0.009 | 1268 | - | 0.087 | 1267 | - | 0.025 | 6080 | - | 0.091 | 1323 |
| boost_ideal_ccm | power | Tran | 3e-3 | single:ltspice | 5.55e-1 | 0.050 | 21716 | 6.89e-1 | 0.180 | 23678 | 3.01e-1 | 0.108 | 44675 | 1.36e1 | 0.227 | 41542 |
| boost_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 4.36e-1 | 1.105 | 495169 | 9.03e-1 | 1.996 | 500505 | 9.59e-1 | 0.836 | 298695 | 1.81e0 | 1.363 | 461649 |
| boost_vdmos | power | Tran | 5e-3 | consensus:ltspice+ngspice | 5.48e-1 | 0.063 | 28248 | 1.16e-1 | 0.231 | 29384 | 8.30e-2 | 0.150 | 40779 | 1.52e-1 | 0.338 | 56957 |
| bridge_ideal_diode_lc | power | Tran | 1e-3 | single:ltspice | 1.74e0 | 0.006 | 1733 | 5.70e0 | 0.076 | 1629 | n/a | | | n/a | | |
| bridge_rectifier | power | Tran | 1e-3 | consensus:ltspice+ngspice | 1.65e0 | 0.009 | 1599 | 1.75e0 | 0.075 | 1419 | 2.29e2 | 0.010 | 249 | 2.30e0 | 0.102 | 1368 |
| buck_adev_loop | power | Tran | 3e-3 | none | Fail | 0.724 | | 1.40e-2 | 0.402 | 57343 | n/a | | | n/a | | |
| buck_ideal_ccm_100k | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 4.21e0 | 0.027 | 12922 | 2.01e1 | 0.128 | 13791 | 1.66e-1 | 0.071 | 30689 | 9.90e1 | 0.132 | 20230 |
| buck_ideal_ccm_500k | power | Tran | 3e-3 | single:ltspice | 3.30e0 | 0.021 | 10037 | 4.99e0 | 0.134 | 14074 | 1.42e-1 | 0.076 | 31456 | 2.67e2 | 0.150 | 23649 |
| buck_ideal_dcm | power | Tran | 3e-3 | single:ltspice | 2.89e1 | 0.582 | 305316 | 3.21e1 | 1.336 | 307733 | 1.38e1 | 0.479 | 185581 | 6.11e1 | 0.797 | 280853 |
| buck_ideal_diode | power | Tran | 3e-3 | single:ltspice (unconverged) | 1.99e1 | 0.012 | 9237 | 5.25e1 | 0.108 | 10931 | n/a | | | n/a | | |
| buck_ideal_long | power | Tran | 3e-3 | contested | - | 0.164 | 84969 | - | 0.488 | 95001 | - | 0.434 | 203179 | - | 0.395 | 132226 |
| buck_mos1 | power | Tran | 5e-3 | single:ltspice | 5.89e-1 | 0.024 | 9472 | 5.85e-1 | 0.122 | 9535 | 9.20e-2 | 0.061 | 23587 | 2.05e-3 | 0.179 | 24768 |
| buck_pmos1 | power | Tran | 5e-3 | single:ltspice | 7.04e-1 | 0.023 | 8813 | 7.03e-1 | 0.123 | 9228 | 1.12e-2 | 0.057 | 23548 | 2.26e-1 | 0.183 | 26594 |
| buck_sat_inductor | power | Tran | 3e-3 | single:ltspice (unconverged) | 5.07e-1 | 0.036 | 15486 | 6.01e-1 | 0.144 | 15985 | n/a | | | n/a | | |
| buck_sync | power | Tran | 3e-3 | consensus:ltspice+ngspice (unconverged) | 9.92e-1 | 0.030 | 12724 | 1.24e0 | 0.131 | 12471 | 3.65e-1 | 0.081 | 32649 | 4.49e2 | 0.145 | 21903 |
| buck_vdmos | power | Tran | 5e-3 | single:ltspice | 1.40e0 | 0.050 | 22914 | 8.79e-1 | 0.196 | 22960 | 1.60e-1 | 0.119 | 30047 | 4.25e-1 | 0.274 | 38698 |
| buckboost_inv | power | Tran | 3e-3 | single:ltspice | 4.66e-2 | 0.036 | 23953 | 1.33e-1 | 0.171 | 24933 | 2.13e-3 | 0.097 | 45309 | 2.59e-1 | 0.170 | 35584 |
| chan_core_inrush | power | Tran | 5e-3 | single:ltspice (step-capped fallback) | 2.89e0 | 0.005 | 1054 | 4.90e1 | 0.066 | 1054 | n/a | | | n/a | | |
| cuk | power | Tran | 5e-3 | single:ltspice | 1.20e-3 | 0.051 | 27561 | 3.21e-2 | 0.195 | 29310 | 5.55e-3 | 0.157 | 61554 | 3.85e-1 | 0.187 | 40964 |
| dickson_pump | power | Tran | 1e-3 | consensus:ngspice+ltspice | 1.13e-1 | 0.126 | 33894 | 2.53e-1 | 0.215 | 25202 | 3.15e-1 | 0.075 | 25302 | 3.40e-2 | 0.524 | 55367 |
| flyback_k098_snub | power | Tran | 5e-3 | single:ltspice | 6.01e-1 | 4.609 | 1529403 | 7.61e-1 | 6.694 | 1576839 | 7.41e0 | 3.260 | 914015 | 5.96e-1 | 4.435 | 853874 |
| flyback_k0999 | power | Tran | 5e-3 | contested | - | 5.123 | 2272438 | - | 7.508 | 2157903 | - | 5.498 | 1664415 | - | 0.623 | 193707 |
| igbt_chopper | power | Tran | 5e-3 | single:ltspice (step-capped fallback) | 1.91e-2 | 0.062 | 2454 | 5.72e-2 | 0.104 | 2195 | n/a | | | n/a | | |
| igbt_resistive | power | Tran | 1e-3 | single:ltspice | 4.91e-1 | 0.020 | 1323 | 3.63e-1 | 0.096 | 1194 | n/a | | | n/a | | |
| ldo_10u | power | Tran | 1e-3 | single:ngspice | 1.26e-1 | 0.009 | 1067 | 1.25e-1 | 0.272 | 1067 | 2.90e-1 | 0.013 | 622 | 3.29e-1 | 0.098 | 1071 |
| ldo_1u | power | Tran | 1e-3 | single:ngspice | 1.88e0 | 0.008 | 1383 | 1.87e0 | 0.271 | 1173 | 9.87e-1 | 0.012 | 697 | 1.07e0 | 0.096 | 1174 |
| pfc_boost | power | Tran | 5e-3 | single:ltspice (unconverged) | 4.94e-1 | 2.558 | 708637 | 7.08e-1 | 3.898 | 716984 | Timestep | 0.369 | | 4.02e0 | 6.588 | 710932 |
| voltage_doubler | power | Tran | 1e-3 | consensus:ngspice+ltspice | 1.47e1 | 0.009 | 2834 | 7.87e1 | 0.077 | 1916 | 1.45e4 | 0.010 | 224 | 3.48e2 | 0.092 | 1750 |
| bridge_tiny_rs_1m | stiff | Tran | 5e-3 | consensus:ltspice+ngspice (step-capped fallback) | 4.65e-2 | 0.008 | 1677 | 4.80e-2 | 0.074 | 1331 | 8.17e4 | 0.011 | 263 | 8.22e-2 | 0.101 | 1362 |
| bridge_tiny_rs_1u | stiff | Tran | 5e-3 | none | Timeout | 310.597 | | 4.72e-2 | 0.245 | 6381 | Timestep | 0.031 | | Timeout | 300.415 | |
| bsrc_exp | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 2.06e-3 | 0.006 | 1573 | 1.79e-1 | 0.238 | 1573 | 3.05e-1 | 0.013 | 309 | 9.11e-2 | 0.081 | 1074 |
| inductive_kick_clamped | stiff | Tran | 1e-3 | single:tspice (incl. self) | 8.32e-3 | 0.005 | 1057 | 1.36e1 | 0.073 | 1066 | 1.08e2 | 0.010 | 246 | 1.22e2 | 0.090 | 1067 |
| inductive_kick_snubber | stiff | Tran | 1e-3 | single:ltspice | 2.21e-1 | 0.005 | 1057 | 2.05e-1 | 0.072 | 1061 | 7.10e0 | 0.010 | 244 | 1.09e0 | 0.088 | 1059 |
| laplace_lp2_step | stiff | Tran | 1e-3 | analytic | 3.57e-2 | 0.005 | 1064 | 5.88e-1 | 0.097 | 1048 | n/a | | | n/a | | |
| long_sine_rc | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.01e1 | 0.020 | 36015 | 1.01e1 | 0.171 | 36015 | 2.64e-1 | 0.249 | 200012 | 1.53e0 | 0.124 | 65462 |
| ltra_pulse | stiff | Tran | 3e-3 | single:ngspice (step-capped fallback) | 8.19e-1 | 0.038 | 1122 | 8.24e-1 | 1.617 | 1122 | 8.82e-2 | 0.173 | 4202 | 5.52e-1 | 0.208 | 1775 |
| mc_divider | stiff | Op | 1e0 | analytic distribution | 4.87e-1 | 0.009 | 400 | 1.46e-1 | 1.762 | 400 | n/a | | | n/a | | |
| mc_rc | stiff | Tran | 1e0 | analytic distribution | 1.42e-1 | 0.015 | 105000 | 3.02e-1 | 0.850 | 105000 | n/a | | | n/a | | |
| op_bjt_chain | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.00e-5 | 0.006 | 1 | 5.00e-5 | 0.069 | 1 | 1.39e-1 | 0.015 | 1 | 9.73e-4 | 0.087 | 1 |
| op_bjt_flipflop | stiff | Op | 1e-3 | consensus:ltspice+ngspice (default runs) | 5.62e-5 | 0.006 | 1 | 5.62e-5 | 0.064 | 1 | 7.79e-4 | 0.010 | 1 | 1.09e-3 | 0.091 | 1 |
| pnpn_latch | stiff | Tran | 1e-3 | contested | - | 0.009 | 1083 | - | 0.074 | 1083 | - | 0.010 | 246 | - | 0.088 | 1090 |
| qcap_tank | stiff | Tran | 1e-3 | single:ltspice | 2.17e0 | 0.006 | 1059 | 6.21e0 | 0.069 | 1059 | n/a | | | n/a | | |
| rc_line_1000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.74e-3 | 0.084 | 1055 | 4.74e-3 | 0.174 | 1055 | 5.16e-3 | 0.087 | 1021 | 1.70e-2 | 0.183 | 1054 |
| rc_line_5000 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 4.98e-3 | 0.435 | 1062 | 4.98e-3 | 0.676 | 1062 | 5.48e-3 | 0.399 | 1030 | 4.92e-3 | 0.920 | 1061 |
| rc_mesh_100 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 9.21e-4 | 1.478 | 1056 | 9.21e-4 | 65.431 | 1056 | 1.01e-3 | 101.250 | 1024 | 2.40e-3 | 15.603 | 1059 |
| rc_mesh_32 | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.02e-3 | 0.102 | 1049 | 1.02e-3 | 1.197 | 1049 | 1.10e-3 | 1.051 | 1019 | 1.44e-2 | 1.690 | 1050 |
| rc_mesh_71 | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 9.95e-4 | 0.639 | 1053 | 9.96e-4 | 18.220 | 1053 | 1.10e-3 | 24.415 | 1022 | 4.25e-3 | 4.702 | 1057 |
| relax_hardcomp | stiff | Tran | 1e-3 | single:ltspice | 1.56e0 | 0.006 | 2246 | 2.02e1 | 0.227 | 1133 | - | 0.013 | 489 | - | 0.080 | 1106 |
| schmitt_bjt | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 3.26e-2 | 0.009 | 1230 | 2.78e-2 | 0.075 | 1221 | 2.77e0 | 0.012 | 274 | 6.29e-2 | 0.081 | 1186 |
| step_rc_50 | stiff | Tran | 1e-3 | analytic | 2.13e-1 | 0.012 | 52900 | 2.13e-1 | 0.460 | 52900 | n/a | | | n/a | | |
| step_rlc_500 | stiff | Tran | 1e-3 | single:ltspice (unconverged) | 3.98e0 | 0.062 | 543607 | 3.98e0 | 4.134 | 543578 | n/a | | | n/a | | |
| stiff_two_tau | stiff | Tran | 1e-3 | analytic | 2.07e-4 | 0.006 | 1067 | 2.07e-4 | 0.067 | 1067 | 5.06e-3 | 0.010 | 231 | 3.53e-4 | 0.083 | 1072 |
| switch_hyst | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 1.62e-2 | 0.006 | 1278 | 3.90e-3 | 0.071 | 1274 | 1.14e0 | 0.011 | 286 | 2.96e-3 | 0.084 | 1624 |
| txl_pulse | stiff | Tran | 3e-3 | consensus:ltspice+ngspice | 3.89e-1 | 0.006 | 1046 | 3.85e-1 | 0.064 | 1046 | 3.08e-1 | 0.012 | 1232 | n/a | | |
| urc_pulse | stiff | Tran | 1e-3 | consensus:ngspice+ltspice | 1.04e0 | 0.005 | 1135 | 1.04e0 | 0.075 | 1135 | 1.69e-1 | 0.022 | 6055 | 7.21e-1 | 0.089 | 1195 |
| vbic_switch | stiff | Tran | 1e-3 | consensus:ltspice+ngspice | 8.64e-2 | 0.009 | 1069 | 1.23e-1 | 0.075 | 1064 | 5.16e-2 | 0.018 | 3044 | 1.24e-1 | 0.086 | 1120 |
