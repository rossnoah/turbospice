# Oracle answers to UNCERTAIN spec items

Each entry gives the question, the circuit used and what LTspice 26.1.1 did. Goldens for the circuits are in
`conformance/golden/<path>/`.

## `.meas` (dot-commands.md §3.1) and `.raw` (formats/raw.md)

These were answered by the results/waveform work. The detailed formats are in formats/netlist-and-log.md §B.3.0 and formats/raw.md §3.

| Question | Circuit | Answer |
|---|---|---|
| Evaluation order / forward references | `meas/edge_cases` | `PARAM vmaxx*2` placed before `vmaxx` works: results are resolved on demand. |
| What `PARAM V(out)` reads | `meas/edge_cases` | V(out) at the abscissa of the previous point measurement (`FIND … AT 2m`), not the last point. |
| `FROM`/`TO` combined with `TRIG`/`TARG` | ad-hoc run: `.meas TRAN ft MAX V(out) FROM 1m TO 3m TRIG V(in) VAL=0.5 RISE=3` | Syntax error. `MAX … TD=` without TRIG is a syntax error too. |
| `FROM=`/`TO=` spelling | `meas/edge_cases` | Accepted. |
| `TD` on TRIG applies to TARG? | `meas/trig_targ_variants` | No. TARG can fall before TRIG; the range op then runs over the swapped interval and `FROM` > `TO` is printed. |
| Range partly outside the data | `meas/edge_cases` (`f15`) | Clipped to the data for the computation; requested bounds are printed. |
| AVG/RMS/INTEG integration rule | `meas/subinterval_probe`, `meas/tran_all` | Midpoint rule over m sub-intervals per data interval on linearly interpolated traces; m = 100 below 1000 points in the range, else 10. |
| MAX/MIN of nonlinear expressions | `meas/subinterval_probe` | Evaluated at samples and sub-interval midpoints (`MIN(V(a)*V(b))` is below every sample product). |
| Interpolation of AC data | `meas/ac_bode` | Real and imaginary parts are interpolated linearly in frequency (also for `dec` sweeps), then the expression is applied. |
| MAX/MIN of AC data | `meas/ac_bode` | Results are complex; reported as bode/polar/cartesian. AVG/RMS/INTEG of AC data are reported as reals. |
| NOISE AVG vs RMS vs INTEG | `meas/noise` | INTEG = sqrt(∫v²df); AVG = RMS = sqrt(∫v²df / Δf). |
| Failure text | `meas/tran_all` | `Measurement "<name>" FAIL'ed`; stepped tables print `failed` per step. |
| `measdgt` default and range | `meas/measdgt3`, `meas/measdgt15` | Default 12 significant digits; values above 16 behave as 16; the abscissas use the same precision. |
| `.db` `Step` when unstepped; Type of DERIV and TRIG/TARG | `meas/tran_all` | `Step = 1`; DERIV is Type 1 (like FIND); TRIG/TARG without an operator is Type 2 with NULL `Expression`. |
| Log encoding | all | UTF-8, `°` = C2 B0; `.meas` lines end in CRLF, other lines in LF. |
| `.raw` `Offset:` | formats/raw.md §3 | The `.tran` Tstart; stored times are relative to it. |
| Negative-time sign flag | all transient goldens | Never observed in 26.1.1 batch runs. |
| `.four` THD definitions | `analysis/four_clip` | Partial = over the printed harmonics; Total = from the signal variance; phase is atan2(sine, cosine) coefficients. |
