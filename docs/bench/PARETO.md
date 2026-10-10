# Error vs runtime (Pareto) benchmark

Generated 2026-10-09 08:30 PDT on Apple M5 Max (18 threads), macos by `cargo run --release -p tspice-bench -- --pareto`. Method: [METHODOLOGY.md](METHODOLOGY.md#9-error-vs-runtime-pareto). Raw data: [PARETO.json](PARETO.json). Main report: [REPORT.md](REPORT.md).

23 transient cases, 4 engines, 17 settings per engine, 1418 runs. Timed runs: fastest of 3 for runs under 2 s, at most 2 Wine runs at a time; median 1-minute load average 100.6 (90th percentile 147.5) on 18 hardware threads.

**Provisional speed numbers.** The ladder ran at a median load average of 101 on 18 hardware threads (the machine was shared with other jobs), so every engine's times were inflated several-fold and unevenly (see the load check in PARETO.md). Which errors each engine reaches, and at which settings, does not depend on load; the time ratios do, even anchored. Re-time on a quiet machine with `cargo run --release -p tspice-bench -- --pareto --force all` (the reference runs stay cached).

**Incomplete:** the ltspice ladder was not run on 4 of the cases (dickson_pump, rc_mesh_32, schmitt_bjt, stiff_two_tau); they are left out of every comparison with ltspice. Rerunning `--pareto` fills them in from the cache.

## Time to reach an error target

Per error target X: *eligible* = cases both engines ran where X is above both references' floors, less the cases where an engine that didn't reach X had a timed-out ladder point (in parentheses: the timeout may have hidden the setting that reaches X, so the case is left out rather than counted against it); then how many both reached, only TurboSpice, only the other engine, or neither (within the ladder); the geometric mean of T_TurboSpice(X) / T_other(X) over the cases both reached; the same over the heavy cases (the slower engine needed >= 0.1 s); and the cases where TurboSpice got there first. Times are anchored (see the load check below; cases where either engine has no successful default run in the main report are left out); the last column is the ratio of the times as measured here, over every case both reached.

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

![time ratio vs error target](plots/pareto/time_ratio_vs_error.png)

![aggregate front](plots/pareto/aggregate_front.png)

The aggregate front: per engine and setting, the geometric mean over the cases every engine was scored on of the run time (normalized by TurboSpice's default-settings time on the same case) and of the error (clamped at the case's floor). A setting is shown only if it succeeded on all of those cases. Hollow markers are off the engine's front.

### Load check and anchoring

The default-settings ladder point runs the same netlist as the main report's timed default run (made at a median load average of 4.1). Per engine, over the cases of this subset: the geometric mean of (time here / time in the main report), and the default-settings time ratio TurboSpice / engine here and in the main report. Uneven inflation shifts every as-measured ratio, which is why the headline tables use anchored times (each engine's ladder times on a case scaled by main-report default time / default time here).

| engine | cases | time here / main report | TurboSpice / engine, default settings, here | same, main report |
|---|---|---|---|---|
| tspice | 22 | 5.49 | 1.00 | 1.00 |
| ltspice | 15 | 11.60 | 0.04 | 0.13 |
| ngspice | 23 | 8.33 | 0.40 | 0.60 |
| qspice | 23 | 11.62 | 0.06 | 0.12 |

## Per case

Per engine: error at the default settings, its (anchored) time, and the anchored time to reach 1% / 0.1% / 0.01% / 0.001% error (`-`: not reached on the ladder; `n/a`: below the floor of that engine's reference). Floor: the smallest error the reference resolves (analytic 1e-7; consensus: the Richardson distance of the reference run).

| case | reference (TurboSpice) | floor | tspice default err | tspice default time | tspice T(1%) | tspice T(0.1%) | tspice T(0.01%) | tspice T(0.001%) | ltspice default err | ltspice default time | ltspice T(1%) | ltspice T(0.1%) | ltspice T(0.01%) | ltspice T(0.001%) | ngspice default err | ngspice default time | ngspice T(1%) | ngspice T(0.1%) | ngspice T(0.01%) | ngspice T(0.001%) | qspice default err | qspice default time | qspice T(1%) | qspice T(0.1%) | qspice T(0.01%) | qspice T(0.001%) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bjt_classab | consensus:ngspice+ltspice | 1e-7 | 9.5e-6 | 9.4 ms | 8.0 ms | 8.0 ms | 8.0 ms | 9.4 ms | 8.8e-6 | 81.0 ms | 66.1 ms | 66.1 ms | 66.1 ms | 78.1 ms | 2.5e-4 | 13.2 ms | 6.6 ms | 6.6 ms | 12.1 ms | 12.1 ms | 6.2e-5 | 91.7 ms | 48.4 ms | 48.4 ms | 48.4 ms | 53.0 ms |
| jfet_follower | consensus:ngspice+ltspice | 1e-7 | 5.2e-6 | 7.8 ms | 7.4 ms | 7.4 ms | 7.4 ms | 7.4 ms | 5.2e-6 | 70.0 ms | 59.1 ms | 59.1 ms | 59.1 ms | 59.1 ms | 4.0e-5 | 10.4 ms | 5.7 ms | 5.7 ms | 5.7 ms | 6.6 ms | 1.4e-5 | 87.2 ms | 50.3 ms | 50.3 ms | 50.3 ms | - |
| opamp_noninv_g11 | consensus:ltspice+ngspice | 1e-7 | 7.2e-7 | 7.3 ms | 5.4 ms | 5.4 ms | 5.4 ms | 5.4 ms | 4.5e-6 | 0.23 s | 0.22 s | 0.22 s | 0.22 s | 0.23 s | 1.7e-5 | 10.1 ms | 9.3 ms | 9.3 ms | 9.3 ms | 9.3 ms | 8.1e-7 | 82.5 ms | 59.9 ms | 59.9 ms | 59.9 ms | 59.9 ms |
| osc_colpitts | consensus:ltspice+ngspice | 4e-5 | 1.5e-2 | 25.3 ms | 24.0 ms | 71.1 ms | 0.15 s | n/a | 1.3e-2 | 0.10 s | 0.12 s | 0.21 s | 0.46 s | n/a | 5.2e-2 | 15.6 ms | 20.3 ms | 63.3 ms | - | n/a | 1.8e-2 | 0.10 s | 0.13 s | 0.18 s | 0.31 s | n/a |
| lc_cheby5_step | analytic | 1e-7 | 6.0e-5 | 4.8 ms | 4.5 ms | 4.5 ms | 4.6 ms | 6.4 ms | 6.0e-5 | 68.0 ms | 68.0 ms | 68.0 ms | 68.0 ms | 0.92 s | 1.5e-3 | 10.6 ms | 9.5 ms | 14.8 ms | 14.8 ms | 18.2 ms | 5.9e-5 | 86.6 ms | 86.6 ms | 86.6 ms | 86.6 ms | 0.17 s |
| lc_tank_100per | analytic | 1e-7 | 1.6e-1 | 4.9 ms | 15.5 ms | - | - | - | 1.6e-1 | 68.0 ms | 3.75 s | - | - | - | 2.7e-1 | 17.8 ms | 0.11 s | - | - | - | 4.8e-1 | 88.3 ms | 0.22 s | - | - | - |
| rc_ladder_tran_8 | analytic | 1e-7 | 4.1e-6 | 5.4 ms | 4.7 ms | 4.7 ms | 4.7 ms | 5.1 ms | 4.1e-6 | 69.0 ms | 17.9 ms | 17.9 ms | 17.9 ms | 17.9 ms | 7.5e-5 | 11.6 ms | 10.3 ms | 10.3 ms | 10.7 ms | 12.5 ms | 3.5e-6 | 84.1 ms | 45.9 ms | 45.9 ms | 45.9 ms | 45.9 ms |
| rlc_series_q20p0 | analytic | 1e-7 | 3.8e-2 | 6.1 ms | 7.0 ms | 11.2 ms | 23.6 ms | - | 3.8e-2 | 70.0 ms | 70.1 ms | 0.11 s | 0.51 s | - | 7.6e-2 | 12.4 ms | 24.9 ms | 24.9 ms | 0.15 s | - | 4.0e-2 | 84.7 ms | 98.1 ms | 0.11 s | 0.20 s | - |
| rlc_series_q2p0 | analytic | 1e-7 | 5.1e-5 | 5.6 ms | 5.1 ms | 5.1 ms | 5.1 ms | 6.6 ms | 5.1e-5 | 67.0 ms | 8.8 ms | 8.8 ms | 9.0 ms | 9.1 ms | 1.2e-3 | 11.0 ms | 6.4 ms | 8.8 ms | 9.6 ms | 10.6 ms | 5.3e-5 | 86.1 ms | 27.9 ms | 27.9 ms | 27.9 ms | 34.6 ms |
| sallenkey_step | analytic | 1e-7 | 4.7e-6 | 6.2 ms | 4.8 ms | 4.8 ms | 5.2 ms | 5.2 ms | 4.7e-6 | 66.0 ms | 7.0 ms | 7.0 ms | 7.0 ms | 8.7 ms | 1.2e-4 | 11.2 ms | 11.2 ms | 11.2 ms | 13.6 ms | 14.1 ms | 2.3e-5 | 86.7 ms | 48.9 ms | 48.9 ms | 48.9 ms | 51.4 ms |
| invchain_bsim4_20 | consensus:ltspice+ngspice | 6e-6 | 1.4e-3 | 67.7 ms | 67.7 ms | 0.24 s | 0.52 s | 2.05 s | 1.4e-3 | 0.12 s | 0.11 s | 11.79 s | 11.79 s | 11.79 s | 7.7e-4 | 66.8 ms | 53.1 ms | 0.37 s | 0.37 s | 0.37 s | 1.9e-3 | 0.18 s | 89.8 ms | 0.44 s | - | - |
| ring_bsim4_11 | consensus:ltspice+ngspice | 4e-6 | 2.4e-3 | 38.4 ms | 13.7 ms | 46.2 ms | 85.7 ms | 0.36 s | 2.4e-3 | 0.10 s | 12.0 ms | 1.13 s | 1.97 s | 2.28 s | 2.2e-3 | 33.6 ms | 10.2 ms | 27.0 ms | 0.19 s | 0.19 s | 2.1e-3 | 0.15 s | 23.2 ms | 47.0 ms | 0.77 s | - |
| ring_l1_5 | none (no independent reference) | inf | no ref | | | | | | no ref | | | | | | 5.1e-2 | 30.6 ms | - | - | - | - | 1.8e-2 | 0.20 s | - | - | - | - |
| ring_mesfet_5 | consensus:ngspice+ltspice | 1e-7 | 8.1e-7 | 9.2 ms | 5.6 ms | 5.6 ms | 7.1 ms | 8.6 ms | 3.4e-6 | 75.0 ms | 11.8 ms | 11.8 ms | 11.8 ms | 11.8 ms | 4.0e-6 | 14.7 ms | 9.2 ms | 9.2 ms | 10.1 ms | 10.1 ms | 8.6e-5 | 84.0 ms | 24.3 ms | 24.3 ms | 24.3 ms | 38.6 ms |
| boost_ideal_ccm | single:ltspice | 3e-5 | 1.7e-3 | 50.2 ms | 11.6 ms | 67.4 ms | - | n/a | no ref | | | | | | 9.0e-4 | 0.11 s | 68.8 ms | 0.11 s | - | n/a | 4.1e-2 | 0.23 s | 0.38 s | - | - | n/a |
| bridge_rectifier | consensus:ltspice+ngspice | 4e-6 | 1.6e-3 | 9.1 ms | 8.0 ms | 10.5 ms | 18.5 ms | 0.23 s | 1.7e-3 | 75.0 ms | 4.8 ms | 93.8 ms | - | - | 2.3e-1 | 9.6 ms | 10.0 ms | 12.1 ms | 44.6 ms | 0.74 s | 2.3e-3 | 0.10 s | 67.2 ms | 0.11 s | 0.28 s | 1.06 s |
| buckboost_inv | single:ltspice | 5e-7 | 1.4e-4 | 35.6 ms | 14.2 ms | 14.2 ms | 16.8 ms | - | fail | | | | | | 6.4e-6 | 97.4 ms | 26.5 ms | 26.5 ms | 29.8 ms | 37.8 ms | 7.8e-4 | 0.17 s | 94.8 ms | 94.8 ms | 0.16 s | - |
| cuk | single:ltspice | 1e-6 | 6.0e-6 | 50.7 ms | 19.5 ms | 19.5 ms | 19.5 ms | - | fail | | | | | | 2.8e-5 | 0.16 s | 23.5 ms | 23.5 ms | 80.8 ms | 0.15 s | 1.9e-3 | 0.19 s | 0.15 s | 0.16 s | - | - |
| dickson_pump | consensus:ngspice+ltspice | 1e-6 | 1.1e-4 | 0.13 s | 73.8 ms | 73.8 ms | 99.4 ms | 0.80 s | not run | | | | | | 3.2e-4 | 75.3 ms | 47.2 ms | 47.2 ms | 0.11 s | 0.69 s | 3.4e-5 | 0.52 s | 0.20 s | 0.20 s | 0.42 s | - |
| rc_line_1000 | consensus:ngspice+ltspice | 1e-7 | 4.7e-6 | 83.8 ms | 41.3 ms | 41.3 ms | 41.3 ms | 70.6 ms | 4.7e-6 | 0.17 s | 0.12 s | 0.12 s | 0.12 s | 0.15 s | 5.2e-6 | 87.1 ms | 32.9 ms | 32.9 ms | 42.1 ms | 79.2 ms | 1.7e-5 | 0.18 s | 67.9 ms | 67.9 ms | 67.9 ms | 70.3 ms |
| rc_mesh_32 | consensus:ngspice+ltspice | 1e-7 | 1.0e-6 | 0.10 s | 7.8 ms | 7.8 ms | 7.8 ms | 10.1 ms | not run | | | | | | 1.1e-6 | 1.05 s | 17.4 ms | 17.4 ms | 17.4 ms | 95.9 ms | 1.4e-5 | 1.69 s | 0.34 s | 0.34 s | 0.34 s | 0.67 s |
| schmitt_bjt | consensus:ngspice+ltspice | 2e-7 | 3.3e-5 | 9.2 ms | 7.0 ms | 7.0 ms | 9.2 ms | 12.6 ms | not run | | | | | | 2.8e-3 | 12.2 ms | 3.2 ms | 3.2 ms | 3.2 ms | 3.2 ms | 6.3e-5 | 80.9 ms | 20.9 ms | 20.9 ms | 20.9 ms | 20.9 ms |
| stiff_two_tau | analytic | 1e-7 | 2.1e-7 | 6.2 ms | 5.3 ms | 5.3 ms | 5.3 ms | 5.3 ms | not run | | | | | | 5.1e-6 | 9.6 ms | 7.9 ms | 7.9 ms | 7.9 ms | 7.9 ms | 3.5e-7 | 82.6 ms | 19.6 ms | 19.6 ms | 19.6 ms | 19.6 ms |

## Failed ladder points

Runs that ended in an error, a time-step abort or a timeout (120 s cap per run). A failed point is left off the front; it doesn't count against the looser settings of its ladder.

| engine | failed / run | settings with failures |
|---|---|---|
| tspice | 0 / 374 |  |
| ltspice | 24 / 262 | sw_default (2), sw_n10k (4), sw_n30k (1), sw_n3k (2), sw_rt1e-2 (2), sw_rt1e-4 (1), sw_rt1e-4_n3k (2), sw_rt1e-5 (2), sw_rt1e-5_n10k (2), sw_rt1e-6 (2), sw_rt1e-6_n30k (2), sw_rt3e-3 (1), sw_rt3e-4 (1) |
| ngspice | 22 / 391 | sw_n10k (1), sw_n30k (1), sw_rt1e-2 (1), sw_rt1e-4 (1), sw_rt1e-4_n3k (1), sw_rt1e-5 (3), sw_rt1e-5_n10k (4), sw_rt1e-6 (3), sw_rt1e-6_n30k (4), sw_rt3e-3 (1), sw_rt3e-4 (1), sw_rt3e-5 (1) |
| qspice | 21 / 391 | sw_n10k (1), sw_n30k (1), sw_rt1e-4 (1), sw_rt1e-4_n3k (1), sw_rt1e-5 (2), sw_rt1e-5_n10k (2), sw_rt1e-6 (4), sw_rt1e-6_n30k (5), sw_rt3e-3 (2), sw_rt3e-4 (1), sw_rt3e-5 (1) |

## Settings ladder

| setting | ladder | reltol | max step |
|---|---|---|---|
| `sw_default` | default | default | default |
| `sw_rt1e-2` | reltol | 1e-2 (vntol 1e-6) | default |
| `sw_rt3e-3` | reltol | 3e-3 (vntol 1e-6) | default |
| `sw_rt3e-4` | reltol | 3e-4 (vntol 3e-7) | default |
| `sw_rt1e-4` | reltol | 1e-4 (vntol 1e-7) | default |
| `sw_rt3e-5` | reltol | 3e-5 (vntol 3e-8) | default |
| `sw_rt1e-5` | reltol | 1e-5 (vntol 1e-8) | default |
| `sw_rt1e-6` | reltol | 1e-6 (vntol 1e-9) | default |
| `sw_n100` | maxstep | default | span / 100 |
| `sw_n300` | maxstep | default | span / 300 |
| `sw_n1k` | maxstep | default | span / 1000 |
| `sw_n3k` | maxstep | default | span / 3000 |
| `sw_n10k` | maxstep | default | span / 10000 |
| `sw_n30k` | maxstep | default | span / 30000 |
| `sw_rt1e-4_n3k` | both | 1e-4 (vntol 1e-7) | span / 3000 |
| `sw_rt1e-5_n10k` | both | 1e-5 (vntol 1e-8) | span / 10000 |
| `sw_rt1e-6_n30k` | both | 1e-6 (vntol 1e-9) | span / 30000 |

## Subset

`bjt_classab` (analog), `jfet_follower` (analog), `opamp_noninv_g11` (analog), `osc_colpitts` (analog), `lc_cheby5_step` (analytic, exact), `lc_tank_100per` (analytic, exact), `rc_ladder_tran_8` (analytic, exact), `rlc_series_q20p0` (analytic, exact), `rlc_series_q2p0` (analytic, exact), `sallenkey_step` (analytic, exact), `invchain_bsim4_20` (digital), `ring_bsim4_11` (digital), `ring_l1_5` (digital), `ring_mesfet_5` (digital), `boost_ideal_ccm` (power), `bridge_rectifier` (power), `buckboost_inv` (power), `cuk` (power), `dickson_pump` (power), `rc_line_1000` (stiff), `rc_mesh_32` (stiff), `schmitt_bjt` (stiff), `stiff_two_tau` (stiff, exact)

## Per-case curves

x: run time; y: error vs the reference. Filled markers joined by a line: the engine's front (robust error); hollow: every ladder point's own error; the large ringed marker is the default setting. Grey band: below the reference's floor.

### bjt_classab

![bjt_classab](plots/pareto/bjt_classab.png)

### jfet_follower

![jfet_follower](plots/pareto/jfet_follower.png)

### opamp_noninv_g11

![opamp_noninv_g11](plots/pareto/opamp_noninv_g11.png)

### osc_colpitts

![osc_colpitts](plots/pareto/osc_colpitts.png)

### lc_cheby5_step

![lc_cheby5_step](plots/pareto/lc_cheby5_step.png)

### lc_tank_100per

![lc_tank_100per](plots/pareto/lc_tank_100per.png)

### rc_ladder_tran_8

![rc_ladder_tran_8](plots/pareto/rc_ladder_tran_8.png)

### rlc_series_q20p0

![rlc_series_q20p0](plots/pareto/rlc_series_q20p0.png)

### rlc_series_q2p0

![rlc_series_q2p0](plots/pareto/rlc_series_q2p0.png)

### sallenkey_step

![sallenkey_step](plots/pareto/sallenkey_step.png)

### invchain_bsim4_20

![invchain_bsim4_20](plots/pareto/invchain_bsim4_20.png)

### ring_bsim4_11

![ring_bsim4_11](plots/pareto/ring_bsim4_11.png)

### ring_l1_5

![ring_l1_5](plots/pareto/ring_l1_5.png)

### ring_mesfet_5

![ring_mesfet_5](plots/pareto/ring_mesfet_5.png)

### boost_ideal_ccm

![boost_ideal_ccm](plots/pareto/boost_ideal_ccm.png)

### bridge_rectifier

![bridge_rectifier](plots/pareto/bridge_rectifier.png)

### buckboost_inv

![buckboost_inv](plots/pareto/buckboost_inv.png)

### cuk

![cuk](plots/pareto/cuk.png)

### dickson_pump

![dickson_pump](plots/pareto/dickson_pump.png)

### rc_line_1000

![rc_line_1000](plots/pareto/rc_line_1000.png)

### rc_mesh_32

![rc_mesh_32](plots/pareto/rc_mesh_32.png)

### schmitt_bjt

![schmitt_bjt](plots/pareto/schmitt_bjt.png)

### stiff_two_tau

![stiff_two_tau](plots/pareto/stiff_two_tau.png)

