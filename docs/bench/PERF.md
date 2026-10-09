# Performance work (2026-10-08)

This round optimized the hot paths without changing the numerical results.
Every output is **byte-identical** to main at b48adc2c:

- 190 of the 191 bench circuits (`.raw`, `.op.raw`, `.tsw`, `.log`, exit
  codes); `bridge_tiny_rs_1u` was left out because it stalls on main (see
  [Found on the way](#found-on-the-way));
- all 82 LTspice Educational examples (local copies; not in the repository);
- the conformance harness report (1440 tests: 1401 pass, 39 known-diff, 0
  fail, the same as before);
- the solver counters of the `tspice-perf` suite (iterations, steps,
  factorizations) are the same before and after.

The new regression suite is in [`bench/perf/`](../../bench/perf/README.md).

## How it was measured

Apple M5 Max, 18 threads. Other agents were using the machine at the same
time: the 1-minute load average was between 13 and 100 during the
measurements, so wall times moved by up to 2x between identical runs.
Each table runs the old binary (A, main at b48adc2c) and the new one (B)
alternately on identical copies of the circuits. The **instructions
retired** column (from `/usr/bin/time -l`) is the dependable measure: it does
not depend on the load. Wall time is the best of the runs (process wall, as
in the bench speed table). Cycles also shift with cache contention from other
processes.

## Bench speed table: the 15 longest cases (best of 3)

| case | before s | after s | ratio | instructions before | after | ratio | cycles ratio |
|---|---:|---:|---:|---:|---:|---:|---:|
| flyback_k0999 | 8.310 | 8.060 | 0.97 | 126.18 G | 94.77 G | 0.75 | 0.83 |
| ring_l1_51 | 8.140 | 7.760 | 0.95 | 111.15 G | 103.13 G | 0.93 | 0.90 |
| flyback_k098_snub | 7.440 | 6.420 | 0.86 | 112.65 G | 85.17 G | 0.76 | 0.86 |
| rc_mesh_100 | 4.700 | 2.830 | 0.60 | 46.98 G | 36.49 G | 0.78 | 0.60 |
| pfc_boost | 4.300 | 3.890 | 0.90 | 71.89 G | 55.14 G | 0.77 | 0.88 |
| boost_ideal_dcm | 1.990 | 2.000 | 1.01 | 31.13 G | 22.69 G | 0.73 | 0.87 |
| rc_mesh_71 | 1.980 | 1.380 | 0.70 | 20.80 G | 16.03 G | 0.77 | 0.64 |
| ring_l1_21 | 1.530 | 1.350 | 0.88 | 21.59 G | 20.01 G | 0.93 | 0.89 |
| step_rlc_500 | 0.500 | 0.280 | 0.56 | 5.96 G | 4.85 G | 0.81 | 0.74 |
| rc_mesh_32 | 0.320 | 0.210 | 0.66 | 3.47 G | 2.65 G | 0.76 | 0.64 |
| cuk | 0.110 | 0.080 | 0.73 | 1.25 G | 0.98 G | 0.78 | 0.81 |
| osc_phase_shift | 0.020 | 0.010 | 0.50 | 0.10 G | 0.10 G | 0.98 | 0.91 |
| rgrid_op_30 | 0.010 | 0.010 | 1.00 | 0.22 G | 0.22 G | 0.99 | 1.02 |
| sr_latch | 0.010 | 0.010 | 1.00 | 0.18 G | 0.17 G | 0.93 | 0.96 |
| mc_divider | 0.010 | 0.010 | 1.00 | 0.18 G | 0.18 G | 1.02 | 1.08 |
| **geometric mean** (15 cases) | | | **0.80** | | | **0.84** | **0.83** |

Total wall time: 39.4 s before, 34.3 s after. The converters do about a
quarter less work. The large RC meshes gain most in wall time (0.6-0.7), mostly
from the output path. The MOS level-1 rings gain least (0.93): their time is in
the MOSFET equations and the matrix stamps, which this round left alone.

The tiny cases (10-20 ms) are dominated by process start-up and are within
the 10 ms resolution of the timer.

## LTspice Educational examples (all 82, best of 2)

The ten longest, then the totals:

| example | before s | after s | ratio | instructions before | after | ratio | cycles ratio |
|---|---:|---:|---:|---:|---:|---:|---:|
| Electrometer | 39.120 | 45.480 | 1.16 | 446.88 G | 368.56 G | 0.82 | 0.92 |
| MC1648 | 17.200 | 10.520 | 0.61 | 160.74 G | 137.99 G | 0.86 | 0.85 |
| P2 | 16.700 | 18.030 | 1.08 | 186.71 G | 149.92 G | 0.80 | 0.90 |
| Pierce | 5.480 | 4.090 | 0.75 | 65.07 G | 49.46 G | 0.76 | 0.91 |
| Fc | 2.660 | 1.990 | 0.75 | 11.52 G | 10.53 G | 0.91 | 0.93 |
| IGBT (`.dc`) | 1.900 | 1.900 | 1.00 | 21.61 G | 21.35 G | 0.99 | 0.99 |
| NE555 | 1.710 | 1.480 | 0.87 | 16.33 G | 14.34 G | 0.88 | 0.92 |
| dimmer | 1.680 | 1.620 | 0.96 | 52.94 G | 46.63 G | 0.88 | 0.98 |
| Wien | 0.970 | 0.440 | 0.45 | 6.89 G | 5.89 G | 0.85 | 0.89 |
| HalfSlope | 0.360 | 0.400 | 1.11 | 6.08 G | 6.07 G | 1.00 | 1.15 |
| **geometric mean** (82 examples) | | | 0.95 | | | **0.94** | 0.96 |

The wall times in this table are the noisiest of the report: the load average
peaked near 100 during it. Electrometer and P2 do 18-20% fewer instructions
but took longer by the clock. Earlier A/B runs at a lower load measured
P2 at 10.5 s against 14.3 s and MC1648 at 6.4 s against 8.2 s (simulate time).
The IGBT `.dc` sweep is unchanged: its time is in the IGBT model's inner
solves (`p0_of`, `project`: many `ln` calls per evaluation).

## Memory

Peak memory footprint (`/usr/bin/time -l`, macOS) of `tspice run`, main at
b48adc2c against this branch: first as the collector was first written (all
row blocks kept until the end), then as it is now (one staging block,
transposed as it fills). The outputs of all three are identical.

| circuit | points x signals | main | first version | now |
|---|---|---:|---:|---:|
| P2 | 221,709 x 186 | 569 MB | 858 MB | 568 MB |
| MC1648 | 237,393 x 80 | 270 MB | 405 MB | 271 MB |
| Pierce | 515,099 x 31 | 285 MB | 341 MB | 288 MB |
| NE555 | 9,423 x 177 | 50 MB | 45 MB | 47 MB |
| dimmer | 206,172 x 19 | 68 MB | 65 MB | 67 MB |
| rc_mesh_100 | 1,056 x 39,804 | 1.70 GB | 1.42 GB | 1.73 GB |
| 200k points, 1 signal | 200,018 x 2 | 12.2 MB | 11.8 MB | 12.1 MB |

The first version needed the rows and the columns at once: it freed each
row block as it transposed it, but macOS's allocator keeps freed 8 MB blocks
resident (with `MallocLargeCache=0` the same binary peaked at 507 MB on P2),
so the peak was about twice the data. Now the columns grow as on main and
the rows never take more than one block, so the peak is main's on every
case. rc_mesh_100 gave up the first version's 15% saving there: its 40k
short columns, grown by doubling, leave freed small buffers behind, as on
main; transposing at the end into exactly sized columns avoided that but
cost the doubling everywhere else. The wall times did not change with the
fix (P2 10.7 s, MC1648 9.1 s, rc_mesh_100 2.9 s for both versions, run back
to back).

## What changed

All of these keep the floating-point operations and their order. The
counters and outputs above show it.

| change | where | effect |
|---|---|---|
| Transient output staged row by row in one block of up to 8 MB, which is transposed onto the end of the columns each time it fills and then reused (was: one push per variable per point). The first version kept every block until the end of the run and transposed them all at once, which doubled the peak memory of long runs (see [Memory](#memory)) | `tspice-sim/src/output.rs` | large circuits: 40k-variable mesh output no longer dominates |
| Native store: chunks written straight from whole columns (`write_dataset` had transposed each point twice and allocated a row per point); pending points kept row-major | `tspice-wave/src/store.rs` | the `.tsw` rewrite at the end of a run |
| `.raw` binary rows written in 64-point x 256-variable tiles | `tspice-wave/src/raw.rs` | same |
| Live store reads the flush clock about every 5 ms of simulation (up to every 32 fast points), not on every point. The stride follows the measured time per point, so a slow simulation (a point every 100 ms) still updates the live view on every point. A fixed stride of 32, as first written, would update it every 3.2 s | `tspice-session/src/pipeline.rs` | converters (1-2M points) |
| LU refactor: one pass over the matrix entries to find the first changed one; refactor, solve and the refinement matvec index without bounds checks (the structure invariants are a `debug_assert!`, so they are checked only by debug builds: `cargo test` without `--release` for `tspice-sparse`, `tspice-sim` and `tspice-wave` passes with them on) | `tspice-sparse/src/lib.rs` | 15-20% per refactor+solve (`lu_micro` example) |
| Device kernel (BJT, JFET, MESFET, IGBT, VBIC, Mextram): the Jacobian scratch persists between loads; the small-signal charge matrix (two 16x13 arrays cleared per device per iteration) is built only at an operating point; stamp handles per (terminal, control) precomputed; BJT applies the polarity in place instead of copying 16 dual numbers | `devices/kernel.rs`, `devices/bjt.rs` | BJT circuits (MC1648, P2, Electrometer) |
| Diode: the DC evaluation at the unlimited voltage (for the convergence test) is reused when limiting leaves the voltage unchanged (the usual case), saving an `exp` per diode per iteration | `devices/diode.rs` | rectifiers and converters |
| Process-wide solver counters (`tspice_sim::stats`) | `tspice-sim/src/stats.rs` | for `tspice-perf`; zero cost in the loops |

The Newton loop already allocated nothing per iteration. The perf suite now
counts heap allocations: flyback_k098_snub makes about 4,000 in total over 9.9 M
iterations. The large linear cases allocate about 2 M times, all at setup (one
`String` and a few small vectors per element).

## Evaluated and not kept

- **Reusing the last solution when the matrix and right-hand side are
  unchanged** (the second Newton iteration of a linear circuit at a constant
  step). The right-hand side is never bitwise equal: the companion currents
  are recomputed as `G*v - (G*v - i)` at the new iterate. So it never hit.
- **Skipping refactorization columns that depend on no changed column**
  (propagating "dirty" columns through the U pattern). On the Educational
  BJT circuits and the converters it skipped nothing: every column after the
  first changed one depends on it through fill. Reverted.
- **Parallel device evaluation (rayon).** It cannot be bitwise-identical with
  the current device code. Each device adds its stamps straight into the
  shared matrix, so a parallel evaluation would have to buffer the stamps
  per device and replay them in order, which means rewriting every model's
  `load`. The gain would also be small for the circuits we have. A Newton
  iteration of the 102-MOSFET ring takes about 13 µs, of the 40-device BSIM4
  chain about 23 µs, and waking the rayon pool costs several µs. `.step`
  runs are already parallel.
- **SIMD in device evaluation.** The models are scalar code with
  data-dependent branches. The dual-number kernel's 13-wide arrays are already
  auto-vectorized.
- **A different fill-reducing ordering for large circuits** (nested
  dissection or AMD instead of the current minimum degree). On the 100x100
  mesh the LU has 432k nonzeros, and nested dissection would roughly halve
  that. A different elimination order changes the rounding of every solve,
  though, and this round's rule was identical results. It is the next
  candidate for large linear circuits, behind an option or with a conformance
  review.

## Found on the way

`bench/circuits/stiff/bridge_tiny_rs_1u` (13 ms in the 39bed01 bench run)
stalls on current main: after 300 s it has written an 11 GB `.tsw`, with the
step pinned near 1e-10 s by the diode charge-current convergence test. The
details are in `docs/parity/engine-todo.md`. It is not a performance-code
issue, and the comparisons above leave it out.

## Tools

- `cargo run --release -p tspice-perf [-- --heavy]`: regression suite (see
  its README).
- `cargo run --release -p tspice-sparse --example lu_micro`: LU kernels alone.
- `TSPICE_STATS=1 tspice run x.cir`: the transient's counters and load/solve
  split.
- `/usr/bin/sample <pid> 5 -file out.txt` (macOS): call-graph profile of a
  running simulation.
