# tspice-perf: performance regression suite

```
cargo run --release -p tspice-perf                 # default suite, compare with baseline.json
cargo run --release -p tspice-perf -- --heavy      # plus the 5 longest bench cases
cargo run --release -p tspice-perf -- --only ring  # cases whose name contains "ring"
cargo run --release -p tspice-perf -- --update-baseline
```

Each case runs through the same pipeline as `tspice run` (in process, by
default without writing output files; `--write-files <dir>` includes the
`.raw`/`.tsw`/`.log` writing). For every case the suite records:

| metric | stable? | checked |
|---|---|---|
| Newton iterations, LU factorizations, refactorizations (and how many found the matrix unchanged), accepted and rejected time steps, output points | exact for a given build (from `tspice_sim::stats`) | must equal the baseline; exit 1 otherwise |
| wall time of the whole run, and of the simulation alone (best of `--repeat`, default 3) | depends on the machine and its load | reported as a ratio to the baseline, and as that ratio divided by the geometric mean ratio of all the cases ("relative"); with `--strict-time`, exit 1 when a case's relative ratio is more than `--time-tol` (default 25 %) and 20 ms above 1 |
| heap allocations of the run | nearly exact | reported only |
| peak memory | not measured (in process, the cases share one heap) | see below |

The counters are the point: an optimization that is meant to leave the
numerics alone (the usual kind: data layout, fewer copies, cheaper loops)
must leave every counter equal. A changed counter means the simulator took a
different path (different steps, iterations or pivots), which needs a
conformance run and an explanation. Rerun with `--allow-changed` to see the
timings anyway, and `--update-baseline` once the change is accepted.

Wall times in `baseline.json` are from the machine named in it. On a shared
machine they move by 2x with the load, which scales every case about alike,
so the slower-case check compares each case with the rest of the suite rather
than with its baseline time: it catches one case getting slower, on any
machine and at any load. It cannot see a change that slows every case alike
(that only moves the geometric mean). For that, and for any claim about
speed, compare two binaries back to back, preferably by the instruction
counts of `/usr/bin/time -l` (macOS), which do not depend on the load.
Re-record the baseline (`--update-baseline --repeat 5`) on a quiet machine
when a change makes some cases faster, or they will hide later regressions.

## Memory

The suite does not measure memory. Measure the peak of a whole run per
binary with `/usr/bin/time -l tspice run x.asc` (macOS: "peak memory
footprint"). Freed memory is not always given back: macOS keeps freed
multi-megabyte blocks resident in its allocator cache, so a buffer that is
freed while its replacement is filled still counts toward the peak.
Long transients with a moderate number of saved signals (the Educational
examples P2, MC1648, Pierce) are where the output path's memory shows; see
[docs/bench/PERF.md](../../docs/bench/PERF.md#memory).

## Cases

The suite reuses bench circuits (`bench/circuits/`, our own) chosen to cover
the hot paths, plus two generated ones:

| case | what it exercises |
|---|---|
| rc_mesh_71, rc_line_5000 | large linear networks: sparse LU solve, refactorization skipping, output collection with thousands of variables |
| ring_l1_21, invchain_l1_100, ring_l3_11 | MOSFET level 1/3 evaluation |
| invchain_bsim4_20, ring_bsim3_11 | BSIM evaluation |
| boost_ideal_dcm, buck_vdmos, cuk, igbt_chopper | converters: tiny matrices, many steps (per-iteration overhead) |
| osc_colpitts | BJT (dual-number kernel) |
| step_rlc_500, mc_divider | `.step` runs on the rayon pool |
| cmos_opamp_noise | `.noise` |
| ac_ladder_2000 (generated) | `.ac`, complex LU, n = 2000 |
| dc_invchain_l1_10 (generated) | `.dc` sweep, 5001 points |
| `--heavy`: rc_mesh_100, ring_l1_51, pfc_boost, flyback_k0999, flyback_k098_snub | the longest bench cases |

`--extra <file or folder>` adds circuits (for example a local copy of the
LTspice Educational examples, which are not in the repository); they are
compared with the baseline only if it has them.

## Profiling

On macOS without Xcode, `/usr/bin/sample <pid> <seconds> -file out.txt`
samples a running `tspice run` (release builds carry line tables:
`debug = 1` in the workspace profile). `TSPICE_STATS=1 tspice run x.cir`
prints the transient's counters and the load/solve time split.
`cargo run --release -p tspice-sparse --example lu_micro` times the LU
refactor+solve kernels alone.
