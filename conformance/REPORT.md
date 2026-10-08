# TurboSpice conformance report

Simulator: `tspice-session`

| Feature | Tests | Pass | Fail | Known-diff | Error | Skipped | Pass % |
|---|---:|---:|---:|---:|---:|---:|---:|
| analysis | 19 | 19 | 0 | 0 | 0 | 0 | 100% |
| behavioral | 16 | 16 | 0 | 0 | 0 | 0 | 100% |
| bjt | 10 | 9 | 1 | 0 | 0 | 0 | 90% |
| bsim3 | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| bsim4 | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| controlled | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| devices | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| diode | 5 | 4 | 0 | 1 | 0 | 0 | 80% |
| fra | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| ic | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| jfet | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| ltra | 10 | 8 | 0 | 2 | 0 | 0 | 80% |
| magnetics | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| meas | 18 | 18 | 0 | 0 | 0 | 0 | 100% |
| mesfet | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| mos | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| net | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| opamp | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| output | 16 | 16 | 0 | 0 | 0 | 0 | 100% |
| param | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| rcmodel | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| sim | 21 | 21 | 0 | 0 | 0 | 0 | 100% |
| sim2 | 21 | 20 | 0 | 1 | 0 | 0 | 95% |
| sources | 14 | 14 | 0 | 0 | 0 | 0 | 100% |
| state | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| step | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| subckt | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| switches | 13 | 12 | 0 | 1 | 0 | 0 | 92% |
| temp | 1 | 1 | 0 | 0 | 0 | 0 | 100% |
| timestep | 10 | 10 | 0 | 0 | 0 | 0 | 100% |
| tline | 8 | 7 | 0 | 1 | 0 | 0 | 88% |
| urc | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| vbic | 7 | 6 | 0 | 1 | 0 | 0 | 86% |
| vdmos | 19 | 19 | 0 | 0 | 0 | 0 | 100% |
| **total** | 313 | 305 | 1 | 7 | 0 | 0 | 97% |

## Failures and known differences

### `bjt/pushpull_tran` (Tolerance, **FAIL**)

- wave `I(D1) nrms`: error 6.770e-3 > limit 5.0e-3. nrms 6.770e-3, max 2.472e-1 (scale 3.6221e-3, 2080 pts)
- wave `I(D1) max`: error 2.472e-1 > limit 8.0e-2. nrms 6.770e-3, max 2.472e-1 (scale 3.6221e-3, 2080 pts)
- wave `I(D2) nrms`: error 5.111e-3 > limit 5.0e-3. nrms 5.111e-3, max 1.465e-1 (scale 1.1657e-2, 2080 pts)
- wave `I(D2) max`: error 1.465e-1 > limit 8.0e-2. nrms 5.111e-3, max 1.465e-1 (scale 1.1657e-2, 2080 pts)
- wave `I(Rm) nrms`: error 5.729e-3 > limit 5.0e-3. nrms 5.729e-3, max 1.474e-1 (scale 1.1655e-2, 2080 pts)
- wave `I(Rm) max`: error 1.474e-1 > limit 8.0e-2. nrms 5.729e-3, max 1.474e-1 (scale 1.1655e-2, 2080 pts)
- wave `I(Vee) nrms`: error 5.910e-3 > limit 5.0e-3. nrms 5.910e-3, max 1.564e-1 (scale 3.9036e-1, 2080 pts)
- wave `I(Vee) max`: error 1.564e-1 > limit 8.0e-2. nrms 5.910e-3, max 1.564e-1 (scale 3.9036e-1, 2080 pts)
- wave `Ib(Q1) nrms`: error 6.530e-3 > limit 5.0e-3. nrms 6.530e-3, max 1.913e-1 (scale 9.0126e-3, 2080 pts)
- wave `Ib(Q1) max`: error 1.913e-1 > limit 8.0e-2. nrms 6.530e-3, max 1.913e-1 (scale 9.0126e-3, 2080 pts)
- wave `Ib(Q2) nrms`: error 8.764e-3 > limit 5.0e-3. nrms 8.764e-3, max 2.551e-1 (scale 6.8740e-3, 2080 pts)
- wave `Ib(Q2) max`: error 2.551e-1 > limit 8.0e-2. nrms 8.764e-3, max 2.551e-1 (scale 6.8740e-3, 2080 pts)

### `diode/extras_tran` (KnownDiff, known-diff)

Known difference: reverse-recovery snap edge timing; the plain Berkeley diode (no extras) differs the same way

- wave `V(a) nrms`: error 9.221e-3 > limit 5.0e-3. nrms 9.221e-3, max 7.927e-1 (scale 6.1310e0, 1118 pts)
- wave `V(a) max`: error 7.927e-1 > limit 5.0e-2. nrms 9.221e-3, max 7.927e-1 (scale 6.1310e0, 1118 pts)
- wave `I(D1) nrms`: error 6.627e-3 > limit 5.0e-3. nrms 6.627e-3, max 5.697e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(D1) max`: error 5.697e-1 > limit 5.0e-2. nrms 6.627e-3, max 5.697e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(R1) nrms`: error 6.626e-3 > limit 5.0e-3. nrms 6.626e-3, max 5.697e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(R1) max`: error 5.697e-1 > limit 5.0e-2. nrms 6.626e-3, max 5.697e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) nrms`: error 6.626e-3 > limit 5.0e-3. nrms 6.626e-3, max 5.697e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) max`: error 5.697e-1 > limit 5.0e-2. nrms 6.626e-3, max 5.697e-1 (scale 1.7064e-1, 1118 pts)

### `ltra/ltra_rc` (KnownDiff, known-diff)

Known difference: LTspice 26.1.1 diverges on every RC LTRA transient tried (values grow to 1e294, also with trytocompact=0); tspice settles to the DC divider 0.4878 V

- struct `run 1 time span`: error 9.990e2 > limit 1.0e-3. ours 0e0..1e-4 vs LTspice 0e0..1.0000000000000001e-7
- wave `V(e) nrms`: error inf > limit 5.0e-3. nrms inf, max 1.000e0 (scale 1.5746e308, 1049 pts)
- wave `V(e) max`: error 1.000e0 > limit 5.0e-2. nrms inf, max 1.000e0 (scale 1.5746e308, 1049 pts)
- wave `V(f) nrms`: error inf > limit 5.0e-3. nrms inf, max 1.000e0 (scale 1.6746e308, 1049 pts)
- wave `V(f) max`: error 1.000e0 > limit 5.0e-2. nrms inf, max 1.000e0 (scale 1.6746e308, 1049 pts)
- wave `V(in) nrms`: error 6.430e-1 > limit 5.0e-3. nrms 6.430e-1, max 1.000e0 (scale 1.0000e0, 1049 pts)
- wave `V(in) max`: error 1.000e0 > limit 5.0e-2. nrms 6.430e-1, max 1.000e0 (scale 1.0000e0, 1049 pts)
- wave `I(R5) nrms`: error inf > limit 5.0e-3. nrms inf, max 1.000e0 (scale 3.1493e306, 1049 pts)
- wave `I(R5) max`: error 1.000e0 > limit 5.0e-2. nrms inf, max 1.000e0 (scale 3.1493e306, 1049 pts)
- wave `I(R6) nrms`: error inf > limit 5.0e-3. nrms inf, max 1.000e0 (scale 1.6746e305, 1049 pts)
- wave `I(R6) max`: error 1.000e0 > limit 5.0e-2. nrms inf, max 1.000e0 (scale 1.6746e305, 1049 pts)
- wave `I(V1) nrms`: error inf > limit 5.0e-3. nrms inf, max 1.000e0 (scale 3.1493e306, 1049 pts)

### `ltra/txl_rlc` (KnownDiff, known-diff)

Known difference: tspice solves Y with the exact LTRA convolution; LTspice's TXL algorithm is an approximation that differs by ~4% after the first reflection (the same line as O/LTRA in LTspice matches tspice)

- wave `V(a) nrms`: error 1.047e-2 > limit 5.0e-3. nrms 1.047e-2, max 1.762e-2 (scale 8.5595e-1, 1046 pts)
- wave `V(b) nrms`: error 4.116e-2 > limit 5.0e-3. nrms 4.116e-2, max 6.615e-2 (scale 1.8113e-1, 1046 pts)
- wave `V(b) max`: error 6.615e-2 > limit 5.0e-2. nrms 4.116e-2, max 6.615e-2 (scale 1.8113e-1, 1046 pts)
- wave `I(R1) nrms`: error 4.247e-2 > limit 5.0e-3. nrms 4.247e-2, max 7.146e-2 (scale 4.2200e-3, 1046 pts)
- wave `I(R1) max`: error 7.146e-2 > limit 5.0e-2. nrms 4.247e-2, max 7.146e-2 (scale 4.2200e-3, 1046 pts)
- wave `I(R2) nrms`: error 4.116e-2 > limit 5.0e-3. nrms 4.116e-2, max 6.615e-2 (scale 3.6226e-3, 1046 pts)
- wave `I(R2) max`: error 6.615e-2 > limit 5.0e-2. nrms 4.116e-2, max 6.615e-2 (scale 3.6226e-3, 1046 pts)
- wave `I(V1) nrms`: error 4.247e-2 > limit 5.0e-3. nrms 4.247e-2, max 7.146e-2 (scale 4.2200e-3, 1046 pts)
- wave `I(V1) max`: error 7.146e-2 > limit 5.0e-2. nrms 4.247e-2, max 7.146e-2 (scale 4.2200e-3, 1046 pts)

### `sim2/sw_ilimit` (KnownDiff, known-diff)

Known difference: Ilimit statics and settling match; the turn-on edges are offset by the landing point (LTspice lands 0.39 ns before the S1 trip, tspice on it) and LTspice cuts the step to 8 ns in the S2 transition where tspice doubles; max error on the edge

- wave `V(out) max`: error 3.855e-1 > limit 5.0e-2. nrms 9.832e-4, max 3.855e-1 (scale 3.0000e0, 1052 pts)
- wave `I(R1) max`: error 3.855e-1 > limit 5.0e-2. nrms 9.832e-4, max 3.855e-1 (scale 3.0000e-1, 1052 pts)
- wave `I(S1) max`: error 3.855e-1 > limit 5.0e-2. nrms 9.831e-4, max 3.855e-1 (scale 3.0000e-1, 1052 pts)
- wave `I(V1) max`: error 1.446e-1 > limit 5.0e-2. nrms 3.792e-4, max 1.446e-1 (scale 8.0043e-1, 1052 pts)

### `switches/adv_csw_hyst` (KnownDiff, known-diff)

Known difference: switch edges land differently: LTspice lands just before a hysteretic trip and sometimes switches at the landing point (control 0.49999997 for a 0.5 trip); tspice lands on the estimated crossing and crosses with a 1 ns step. Levels between edges match (nrms < 5e-3)

- wave `V(d) max`: error 6.898e-2 > limit 5.0e-2. nrms 1.936e-4, max 6.898e-2 (scale 4.9950e0, 637 pts)
- wave `I(R3) max`: error 6.898e-2 > limit 5.0e-2. nrms 1.936e-4, max 6.898e-2 (scale 4.9950e-3, 637 pts)
- wave `I(S1) max`: error 6.898e-2 > limit 5.0e-2. nrms 1.936e-4, max 6.898e-2 (scale 4.9950e-3, 637 pts)

### `tline/adv_tline_zero` (KnownDiff, known-diff)

Known difference: LTspice runs a Td=0 line with lagging delayed values during edges (V(b) starts 0.26 ns late and lags by about a step); tspice treats it as a wire. Flat portions match exactly

- wave `V(a) nrms`: error 2.794e-2 > limit 5.0e-3. nrms 2.794e-2, max 1.260e-1 (scale 6.6754e-1, 1044 pts)
- wave `V(a) max`: error 1.260e-1 > limit 5.0e-2. nrms 2.794e-2, max 1.260e-1 (scale 6.6754e-1, 1044 pts)
- wave `V(b) nrms`: error 5.846e-2 > limit 5.0e-3. nrms 5.846e-2, max 2.525e-1 (scale 6.6961e-1, 1044 pts)
- wave `V(b) max`: error 2.525e-1 > limit 5.0e-2. nrms 5.846e-2, max 2.525e-1 (scale 6.6961e-1, 1044 pts)
- wave `V(c) nrms`: error 1.392e-2 > limit 5.0e-3. nrms 1.392e-2, max 6.972e-2 (scale 6.4627e-1, 1044 pts)
- wave `V(c) max`: error 6.972e-2 > limit 5.0e-2. nrms 1.392e-2, max 6.972e-2 (scale 6.4627e-1, 1044 pts)
- wave `V(d) nrms`: error 1.077e-1 > limit 5.0e-3. nrms 1.077e-1, max 4.926e-1 (scale 6.6217e-1, 1044 pts)
- wave `V(d) max`: error 4.926e-1 > limit 5.0e-2. nrms 1.077e-1, max 4.926e-1 (scale 6.6217e-1, 1044 pts)
- wave `I(R1) nrms`: error 4.476e-2 > limit 5.0e-3. nrms 4.476e-2, max 2.018e-1 (scale 8.3333e-3, 1044 pts)
- wave `I(R1) max`: error 2.018e-1 > limit 5.0e-2. nrms 4.476e-2, max 2.018e-1 (scale 8.3333e-3, 1044 pts)
- wave `I(R2) nrms`: error 5.846e-2 > limit 5.0e-3. nrms 5.846e-2, max 2.525e-1 (scale 6.6961e-3, 1044 pts)
- wave `I(R2) max`: error 2.525e-1 > limit 5.0e-2. nrms 5.846e-2, max 2.525e-1 (scale 6.6961e-3, 1044 pts)

### `vbic/qco_tran` (KnownDiff, known-diff)

Known difference: LTspice transient with Qco>0 settles away from its own DC solution (V(c) 0.33 V vs .op 0.05 V; independent of the time step); tspice settles to the DC solution

- struct `run 1 time span`: error 1.568e2 > limit 1.0e-3. ours 0e0..1e-6 vs LTspice 0e0..6.3367082242037625e-9
- wave `Ib(Q1) nrms`: error 1.290e-1 > limit 5.0e-3. nrms 1.290e-1, max 8.518e-1 (scale 2.2707e-4, 29 pts)
- wave `Ib(Q1) max`: error 8.518e-1 > limit 5.0e-2. nrms 1.290e-1, max 8.518e-1 (scale 2.2707e-4, 29 pts)
- wave `Ic(Q1) nrms`: error 5.324e-3 > limit 5.0e-3. nrms 5.324e-3, max 3.242e-2 (scale 4.8663e-3, 29 pts)


## All tests

| Test | Tier | Status | Checks | Worst check |
|---|---|---|---:|---|
| `analysis/ac_lin` | Tolerance | pass | 39 | meas `gmin` 1.84e-11 (limit 1e-3) |
| `analysis/ac_rlc` | Tolerance | pass | 27 | meas `bw` 1.14e-15 (limit 1e-3) |
| `analysis/dc_nested` | Tolerance | pass | 65 | wave `run 4 I(V2) nrms` 1.93e-16 (limit 5e-3) |
| `analysis/dc_temp_diode` | Tolerance | pass | 8 | wave `V(a) nrms` 1.48e-5 (limit 5e-3) |
| `analysis/four_clip` | Tolerance | pass | 27 | four `V(in) THD` 5.89e-4 (limit 2e-3) |
| `analysis/four_stepped` | Tolerance | pass | 37 | four `I(R1) harmonics` 2.68e-4 (limit 2e-3) |
| `analysis/noise_amp` | Tolerance | pass | 24 | meas `nin` 2.90e-8 (limit 1e-3) |
| `analysis/noise_behavioral` | Tolerance | pass | 42 | wave `v(B3) nrms` 4.16e-8 (limit 5e-3) |
| `analysis/noise_bsrc_rpar` | Tolerance | pass | 26 | wave `v(B3) nrms` 5.04e-6 (limit 5e-3) |
| `analysis/noise_diode_bias` | Tolerance | pass | 24 | wave `v(onoise) nrms` 3.17e-8 (limit 5e-3) |
| `analysis/noise_diode_n2` | Tolerance | pass | 24 | wave `v(D1) nrms` 3.54e-6 (limit 5e-3) |
| `analysis/noise_misc` | Tolerance | pass | 48 | wave `i(inoise) nrms` 3.05e-8 (limit 5e-3) |
| `analysis/noise_model_order` | Tolerance | pass | 91 | op `Ie(Q2)` 1.70e-7 (limit 1e-3) |
| `analysis/noise_order` | Tolerance | pass | 61 | wave `v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `analysis/noise_rc` | Tolerance | pass | 21 | meas `ntot` 3.62e-8 (limit 1e-3) |
| `analysis/tf_current` | Exact | pass | 13 | tf `transfer_function` 5.65e-16 (limit 1e-9) |
| `analysis/tf_divider` | Exact | pass | 15 | op `I(Vin)` 1.62e-16 (limit 1e-9) |
| `analysis/tran_steady` | Tolerance | pass | 30 | wave `V(fb) nrms` 4.51e-9 (limit 5e-3) |
| `analysis/tran_steady_nodiscard` | Tolerance | pass | 25 | op `V(comp)` 1.00e-9 (limit 1e-3) |
| `behavioral/adev_counter` | Tolerance | pass | 44 | wave `V(p2) nrms` 3.97e-2 (limit 5e-2) |
| `behavioral/adev_ota_limits` | Tolerance | pass | 9 | wave `V(o3) nrms` 6.32e-5 (limit 5e-3) |
| `behavioral/adev_ota_noise` | Tolerance | pass | 45 | wave `v(R2) nrms` 3.72e-8 (limit 5e-3) |
| `behavioral/adev_phasedet` | Tolerance | pass | 81 | wave `V(q4) nrms` 1.48e-2 (limit 3e-2) |
| `behavioral/adev_srflop_schmitt` | Tolerance | pass | 59 | wave `V(db) nrms` 1.31e-2 (limit 3e-2) |
| `behavioral/adev_threshold` | Tolerance | pass | 44 | op `V(o6)` 4.75e-8 (limit 1e-3) |
| `behavioral/bsrc_ac_dynamic` | Tolerance | pass | 65 | wave `V(dl) nrms` 3.89e-15 (limit 5e-3) |
| `behavioral/bsrc_dc` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.59e-4 (limit 5e-3) |
| `behavioral/bsrc_idtmod` | Tolerance | pass | 16 | wave `V(f) nrms` 1.74e-4 (limit 5e-3) |
| `behavioral/bsrc_power` | Tolerance | pass | 27 | wave `V(c) nrms` 1.34e-5 (limit 5e-3) |
| `behavioral/bsrc_quasistatic` | Tolerance | pass | 45 | wave `I(R3) max` 4.40e-3 (limit 5e-2) |
| `behavioral/bsrc_timefuncs` | Tolerance | pass | 71 | wave `V(y) max` 1.50e-4 (limit 5e-2) |
| `behavioral/bsrc_tran` | Tolerance | pass | 38 | meas `cavg` 2.67e-5 (limit 1e-3) |
| `behavioral/laplace_bsrc_ac` | Tolerance | pass | 44 | wave `I(R5) nrms` 1.56e-16 (limit 5e-3) |
| `behavioral/laplace_fft_tran` | Tolerance | pass | 30 | wave `V(c) max` 4.29e-3 (limit 5e-2) |
| `behavioral/unicode_ops_exp_limit` | Tolerance | pass | 19 | op `I(R5)` 3.28e-14 (limit 1e-3) |
| `bjt/breakdown_dc` | Tolerance | pass | 97 | wave `run 2 Ic(Q1) nrms` 9.60e-5 (limit 5e-3) |
| `bjt/excess_phase_ac` | Tolerance | pass | 38 | wave `V(vcc) nrms` 1.85e-3 (limit 5e-3) |
| `bjt/excess_phase_tran` | Tolerance | pass | 39 | op `Ie(Q1)` 1.32e-6 (limit 1e-3) |
| `bjt/parasitic_pnp_dc` | Tolerance | pass | 61 | wave `Ie(Q2) nrms` 1.54e-6 (limit 5e-3) |
| `bjt/pushpull_tran` | Tolerance | **FAIL** | 90 | wave `Ib(Q2) max` 2.55e-1 (limit 8e-2) |
| `bjt/quasisat_dc` | Tolerance | pass | 41 | wave `V(b2) nrms` 7.49e-8 (limit 5e-3) |
| `bjt/quasisat_tran` | Tolerance | pass | 23 | wave `V(b) max` 8.65e-3 (limit 5e-2) |
| `bjt/substrate_ac` | Tolerance | pass | 128 | op `Is(Q1)` 2.04e-5 (limit 1e-3) |
| `bjt/tempco_op` | Tolerance | pass | 265 | op `run 1 Ib(Q1)` 2.30e-6 (limit 1e-3) |
| `bjt/xcjc2_ibe_ac` | Tolerance | pass | 44 | op `Ib(Q2)` 1.34e-6 (limit 1e-3) |
| `bsim3/ac_caps` | Tolerance | pass | 6190 | wave `run 44 V(d5) nrms` 5.55e-5 (limit 5e-3) |
| `bsim3/binning` | Tolerance | pass | 573 | wave `run 2 Is(M3) nrms` 8.49e-15 (limit 5e-3) |
| `bsim3/dc_basic` | Tolerance | pass | 785 | wave `run 4 I(Edp) max` 4.92e-4 (limit 5e-2) |
| `bsim3/dc_mobmod` | Tolerance | pass | 265 | wave `run 5 Id(M1) nrms` 1.17e-15 (limit 5e-3) |
| `bsim3/noise` | Tolerance | pass | 86 | wave `v(M2.1overf) nrms` 1.03e-6 (limit 5e-3) |
| `bsim3/series_res` | Tolerance | pass | 113 | wave `run 1 Is(M6) nrms` 7.61e-14 (limit 5e-3) |
| `bsim3/temp` | Tolerance | pass | 321 | wave `run 7 I(Edp) nrms` 1.67e-12 (limit 5e-3) |
| `bsim3/tran` | Tolerance | pass | 72 | wave `Ib(MP2) nrms` 5.94e-5 (limit 5e-3) |
| `bsim4/ac_caps` | Tolerance | pass | 3694 | wave `run 29 V(d6) nrms` 1.57e-4 (limit 5e-3) |
| `bsim4/binning_stress` | Tolerance | pass | 193 | wave `run 1 Is(M2) nrms` 6.59e-16 (limit 5e-3) |
| `bsim4/dc_basic` | Tolerance | pass | 785 | wave `run 14 Ib(M4) nrms` 1.39e-3 (limit 5e-3) |
| `bsim4/gate_tunnel` | Tolerance | pass | 145 | wave `run 4 Is(M2) max` 9.18e-3 (limit 5e-2) |
| `bsim4/noise` | Tolerance | pass | 122 | wave `v(M3.1overf) nrms` 2.02e-6 (limit 5e-3) |
| `bsim4/nqs_tran` | Tolerance | pass | 87 | wave `Id(M1) max` 1.29e-2 (limit 5e-2) |
| `bsim4/rgate_rbody` | Tolerance | pass | 105 | wave `Ib(M1) max` 6.16e-3 (limit 5e-2) |
| `bsim4/rgate_rbody_ac` | Tolerance | pass | 104 | op `I(Vdd)` 5.16e-11 (limit 1e-3) |
| `bsim4/tran` | Tolerance | pass | 99 | wave `Ib(MN3) max` 4.41e-3 (limit 5e-2) |
| `controlled/efgh_op` | Exact | pass | 18 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `controlled/g_table_forms` | Tolerance | pass | 54 | wave `V(e2) max` 6.49e-3 (limit 5e-2) |
| `controlled/transformer` | Tolerance | pass | 34 | meas `vs` 1.96e-13 (limit 1e-3) |
| `devices/bjt_ce` | Tolerance | pass | 14 | op `Ib(Q1)` 3.18e-8 (limit 1e-3) |
| `devices/buck_ideal` | Tolerance | pass | 17 | wave `V(sw) nrms` 8.13e-3 (limit 1e-2) |
| `devices/cap_parallel_xn` | Tolerance | pass | 59 | wave `I(R5) max` 1.39e-8 (limit 5e-2) |
| `devices/cmos_inverter` | Tolerance | pass | 28 | wave `Is(M2) max` 1.38e-3 (limit 5e-2) |
| `devices/ind_hysteretic` | Tolerance | pass | 21 | wave `V(a) max` 7.75e-4 (limit 5e-2) |
| `devices/model_name_two_types` | Tolerance | pass | 14 | op `I(R2)` 1.38e-7 (limit 1e-3) |
| `devices/rectifier` | Tolerance | pass | 23 | wave `I(D1) max` 9.78e-4 (limit 5e-2) |
| `diode/breakdown_dc` | Tolerance | pass | 67 | wave `run 1 I(D2) max` 2.81e-5 (limit 5e-2) |
| `diode/extras_tran` | KnownDiff | known-diff | 18 | wave `V(a) max` 7.93e-1 (limit 5e-2) |
| `diode/recomb_ikf_dc` | Tolerance | pass | 31 | wave `run 1 I(D1) nrms` 2.70e-6 (limit 5e-3) |
| `diode/sidewall_ac` | Tolerance | pass | 32 | wave `V(b) nrms` 1.15e-5 (limit 5e-3) |
| `diode/sidewall_dc` | Tolerance | pass | 25 | wave `run 1 I(D3) nrms` 2.11e-6 (limit 5e-3) |
| `fra/fra_buck` | Tolerance | pass | 73 | meas `GainMargin_1` 1.14e-1 (limit 1e-1) |
| `fra/fra_loop` | Tolerance | pass | 36 | fra `fra_loop.fra_1.raw gain_1 (first group)` 6.49e-2 (limit 1e-1) |
| `fra/fra_margin` | Tolerance | pass | 33 | wave `V(a) nrms` 2.42e-2 (limit 5e-2) |
| `fra/fra_multitone` | Tolerance | pass | 34 | wave `I(C1) max` 3.72e-1 (limit 4e-1) |
| `fra/fra_tstop` | Tolerance | pass | 30 | fra `fra_tstop.fra_1.raw gain_1 (first group)` 6.51e-2 (limit 1e-1) |
| `fra/fra_two` | Tolerance | pass | 62 | wave `V(a) nrms` 4.04e-2 (limit 5e-2) |
| `fra/fra_zm` | Tolerance | pass | 23 | wave `I(@1) nrms` 4.53e-3 (limit 5e-3) |
| `ic/ic_diff_op` | Tolerance | pass | 33 | op `run 1 I(R2)` 4.33e-15 (limit 1e-3) |
| `ic/ic_hold_ac` | Tolerance | pass | 13 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `ic/ic_hold_op` | Tolerance | pass | 19 | op `run 2 I(V1)` 1.85e-16 (limit 1e-3) |
| `ic/ic_hold_tran` | Tolerance | pass | 18 | wave `I(R2) max` 7.99e-10 (limit 5e-2) |
| `ic/ic_mixed_tran` | Tolerance | pass | 39 | op `V(b)` 2.25e-10 (limit 1e-3) |
| `ic/ic_op` | Tolerance | pass | 23 | wave `I(C1) max` 5.30e-8 (limit 5e-2) |
| `ic/nodeset_latch` | Tolerance | pass | 19 | op `V(c1)` 6.01e-8 (limit 1e-3) |
| `ic/uic_discharge` | Tolerance | pass | 17 | wave `I(R1) max` 5.60e-8 (limit 5e-2) |
| `jfet/caps_temp_ac` | Tolerance | pass | 107 | wave `run 1 V(d2) nrms` 2.98e-4 (limit 5e-3) |
| `jfet/diffpair_tran` | Tolerance | pass | 78 | wave `Ig(J3) nrms` 2.27e-6 (limit 5e-3) |
| `jfet/ionization_dc` | Tolerance | pass | 35 | wave `Is(J2) nrms` 3.12e-9 (limit 5e-3) |
| `jfet/noise_nlev` | Tolerance | pass | 81 | wave `v(J1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `jfet/temp_dc` | Tolerance | pass | 91 | wave `run 1 Is(J1) nrms` 1.21e-6 (limit 5e-3) |
| `ltra/adv_ltra_flags` | Tolerance | pass | 81 | wave `Id(O1) max` 2.07e-2 (limit 5e-2) |
| `ltra/adv_ltra_floating` | Tolerance | pass | 75 | wave `V(s) nrms` 1.23e-4 (limit 5e-3) |
| `ltra/adv_ltra_step` | Tolerance | pass | 54 | wave `run 2 I(R2) nrms` 5.17e-5 (limit 5e-3) |
| `ltra/ltra_ac` | Tolerance | pass | 80 | wave `Id(O2) nrms` 5.38e-13 (limit 5e-3) |
| `ltra/ltra_lc` | Tolerance | pass | 33 | wave `Id(O4) nrms` 9.27e-15 (limit 5e-3) |
| `ltra/ltra_rc` | KnownDiff | known-diff | 33 | struct `op.raw vectors` inf (limit 0e0) |
| `ltra/ltra_rg` | Tolerance | pass | 33 | wave `I(R4) nrms` 7.14e-14 (limit 5e-3) |
| `ltra/ltra_rlc` | Tolerance | pass | 33 | wave `V(b) nrms` 4.35e-5 (limit 5e-3) |
| `ltra/ltra_rlc_lossy` | Tolerance | pass | 66 | wave `I(C2) max` 8.11e-3 (limit 5e-2) |
| `ltra/txl_rlc` | KnownDiff | known-diff | 21 | wave `I(V1) max` 7.15e-2 (limit 5e-2) |
| `magnetics/adv_chan_ac_sub` | Tolerance | pass | 53 | op `V(a)` 2.81e-13 (limit 1e-3) |
| `magnetics/adv_chan_dc` | Tolerance | pass | 17 | wave `L2:flux nrms` 7.97e-13 (limit 5e-3) |
| `magnetics/adv_chan_tran_k` | Tolerance | pass | 33 | wave `V(a) nrms` 1.17e-7 (limit 5e-3) |
| `magnetics/adv_k_clamp` | Tolerance | pass | 57 | wave `V(c) nrms` 8.54e-8 (limit 5e-3) |
| `magnetics/adv_nl_flux_op` | Tolerance | pass | 29 | wave `V(b) nrms` 3.04e-4 (limit 5e-3) |
| `magnetics/chan_gapped` | Tolerance | pass | 39 | wave `L1:flux nrms` 2.57e-4 (limit 5e-3) |
| `magnetics/chan_loops` | Tolerance | pass | 11 | wave `L1:flux max` 3.16e-13 (limit 5e-2) |
| `magnetics/chan_reversals` | Tolerance | pass | 11 | wave `L1:flux nrms` 2.31e-17 (limit 5e-3) |
| `meas/ac_bode` | Tolerance | pass | 27 | meas `gavg` 1.53e-14 (limit 1e-3) |
| `meas/ac_cartesian` | Tolerance | pass | 20 | meas `g1k` 1.47e-16 (limit 1e-3) |
| `meas/ac_polar` | Tolerance | pass | 21 | meas `g1k` 1.47e-16 (limit 1e-3) |
| `meas/ac_stepped` | Tolerance | pass | 33 | meas `f3db step 2` 2.86e-16 (limit 1e-3) |
| `meas/dc` | Tolerance | pass | 15 | wave `I(R1) nrms` 3.20e-8 (limit 5e-3) |
| `meas/edge_cases` | Tolerance | pass | 52 | meas `f21` 1.17e-8 (limit 1e-3) |
| `meas/measdgt15` | Tolerance | pass | 45 | meas `dv2` 1.20e-10 (limit 1e-3) |
| `meas/measdgt3` | Tolerance | pass | 45 | wave `V(out) nrms` 1.26e-8 (limit 5e-3) |
| `meas/noise` | Tolerance | pass | 20 | meas `nmax` 8.77e-8 (limit 1e-3) |
| `meas/op` | Tolerance | pass | 8 | meas `vop2` 0.00e0 (limit 1e-3) |
| `meas/single_precision` | Tolerance | pass | 12 | wave `V(a) nrms` 2.98e-8 (limit 5e-3) |
| `meas/stepped` | Tolerance | pass | 121 | wave `run 3 V(out) nrms` 1.75e-8 (limit 5e-3) |
| `meas/stepped_2d` | Tolerance | pass | 59 | wave `run 4 V(out) nrms` 1.37e-8 (limit 5e-3) |
| `meas/stepped_op_plot` | Tolerance | pass | 45 | meas `z step 2` 2.78e-16 (limit 1e-3) |
| `meas/subinterval_probe` | Tolerance | pass | 31 | meas `p` 2.46e-9 (limit 1e-3) |
| `meas/tran_all` | Tolerance | pass | 45 | wave `V(out) nrms` 1.26e-8 (limit 5e-3) |
| `meas/tran_all_double` | Tolerance | pass | 45 | meas `dv2` 1.20e-10 (limit 1e-3) |
| `meas/trig_targ_variants` | Tolerance | pass | 25 | wave `V(out) nrms` 1.26e-8 (limit 5e-3) |
| `mesfet/statz_ac` | Tolerance | pass | 80 | op `I(Vg)` 1.00e-6 (limit 1e-3) |
| `mesfet/statz_dc` | Tolerance | pass | 211 | wave `run 6 V(g) nrms` 1.11e-4 (limit 5e-3) |
| `mesfet/statz_noise` | Tolerance | pass | 29 | wave `v(Z1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `mesfet/statz_temp` | Tolerance | pass | 40 | op `run 3 Ig(Z1)` 1.10e-6 (limit 1e-3) |
| `mesfet/statz_tran` | Tolerance | pass | 72 | wave `I(Cl) max` 1.43e-3 (limit 5e-2) |
| `mos/charge_ac` | Tolerance | pass | 4002 | wave `run 53 V(d2) nrms` 3.12e-5 (limit 5e-3) |
| `mos/charge_tran` | Tolerance | pass | 51 | wave `I(Vin) max` 5.51e-4 (limit 5e-2) |
| `mos/l1_charge_ac` | Tolerance | pass | 18194 | wave `run 72 Is(Ms) nrms` 1.16e-6 (limit 5e-3) |
| `mos/l23_dc` | Tolerance | pass | 1585 | wave `run 18 Ib(M9) max` 6.59e-7 (limit 5e-2) |
| `mos/l6_dc` | Tolerance | pass | 601 | wave `run 1 Is(M5) nrms` 5.68e-8 (limit 5e-3) |
| `mos/mos_temp` | Tolerance | pass | 373 | wave `run 3 I(Vbf) nrms` 1.41e-6 (limit 5e-3) |
| `mos/noise_nlev0` | Tolerance | pass | 80 | op `Ib(M2)` 7.42e-4 (limit 1e-3) |
| `mos/noise_nlev3` | Tolerance | pass | 80 | op `Ib(M2)` 7.42e-4 (limit 1e-3) |
| `net/net_bjt_amp` | Tolerance | pass | 102 | op `V(c)` 2.69e-8 (limit 1e-3) |
| `net/net_isrc_1port` | Tolerance | pass | 26 | wave `Zin(I1) nrms` 1.19e-14 (limit 5e-3) |
| `net/net_multi` | Tolerance | pass | 137 | wave `Z12(V1) nrms` 2.01e-15 (limit 5e-3) |
| `net/net_vnode_rinrout` | Tolerance | pass | 66 | wave `I(R3) nrms` 2.65e-15 (limit 5e-3) |
| `net/net_vsrc_rout` | Tolerance | pass | 67 | wave `Z12(V1) nrms` 2.08e-15 (limit 5e-3) |
| `opamp/comparator_limit` | Tolerance | pass | 31 | op `V(in)` 4.55e-8 (limit 1e-3) |
| `opamp/integrator` | Tolerance | pass | 34 | wave `Ix(x1:inn) max` 1.26e-7 (limit 5e-2) |
| `opamp/inverting_ac` | Tolerance | pass | 31 | wave `Ix(x1:out) nrms` 1.19e-14 (limit 5e-3) |
| `opamp/inverting_tran` | Tolerance | pass | 32 | wave `Ix(x1:inp) max` 3.43e-11 (limit 5e-2) |
| `output/dc_axis_case` | Tolerance | pass | 17 | wave `Ix(x1:p) nrms` 1.05e-16 (limit 5e-3) |
| `output/flux_by_analysis` | Tolerance | pass | 36 | op `L1:flux` 1.62e-10 (limit 1e-3) |
| `output/pin_aliases` | Tolerance | pass | 42 | meas `m3` 9.35e-14 (limit 1e-3) |
| `output/pin_currents_control_only` | Tolerance | pass | 33 | wave `Ix(x1:o) nrms` 8.25e-7 (limit 5e-3) |
| `output/save_pin_currents` | Tolerance | pass | 21 | wave `Ix(x1:p) nrms` 1.06e-13 (limit 5e-3) |
| `output/save_pin_currents_nested` | Tolerance | pass | 21 | wave `Ix(u1:q) nrms` 2.19e-13 (limit 5e-3) |
| `output/save_terminals` | Tolerance | pass | 24 | op `V(x1:n1)` 5.69e-8 (limit 1e-3) |
| `output/save_wildcards` | Tolerance | pass | 45 | op `V(b)` 5.69e-8 (limit 1e-3) |
| `output/section_sign_names` | Tolerance | pass | 96 | wave `Ix(x3:q) nrms` 7.16e-4 (limit 5e-3) |
| `output/section_sign_refs` | Tolerance | pass | 33 | wave `V(b1) nrms` 1.85e-4 (limit 5e-3) |
| `output/stepped_op_raw` | Tolerance | pass | 45 | wave `run 2 V(a) nrms` 9.55e-14 (limit 5e-3) |
| `output/tf_name_case` | Tolerance | pass | 14 | tf `transfer_function` 2.05e-11 (limit 1e-3) |
| `output/tf_types` | Tolerance | pass | 12 | op `I(R1)` 3.25e-16 (limit 1e-3) |
| `output/wave_bits` | Tolerance | pass | 24 | wav `wave_bits.b32.wav ch1` 4.66e-10 (limit 5e-3) |
| `output/wave_stereo` | Tolerance | pass | 23 | wave `I(V2) nrms` 7.31e-14 (limit 5e-3) |
| `output/wave_tstart` | Tolerance | pass | 24 | wav `wave_tstart.sin.wav ch1` 4.67e-5 (limit 5e-3) |
| `param/expressions` | Exact | pass | 7 | op `I(R3)` 2.31e-16 (limit 1e-9) |
| `param/func` | Exact | pass | 9 | op `I(V1)` 2.17e-16 (limit 1e-9) |
| `param/units` | Exact | pass | 12 | op `I(R6)` 8.61e-16 (limit 1e-9) |
| `rcmodel/geom2_ac` | Tolerance | pass | 42 | op `I(R1)` 2.31e-16 (limit 1e-3) |
| `rcmodel/geom_cap_ac` | Tolerance | pass | 57 | op `I(R1)` 3.47e-16 (limit 1e-3) |
| `rcmodel/res_geom_op` | Tolerance | pass | 31 | op `run 2 I(R4)` 3.47e-16 (limit 1e-3) |
| `rcmodel/res_tempco_op` | Tolerance | pass | 25 | op `run 1 I(V1)` 2.26e-16 (limit 1e-3) |
| `rcmodel/tnom_cap_ac` | Tolerance | pass | 52 | wave `run 2 I(R4) nrms` 1.54e-16 (limit 5e-3) |
| `sim/adevice_no_inspection` | Tolerance | pass | 30 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `sim/bjt_ac` | Tolerance | pass | 62 | op `V(c)` 2.95e-8 (limit 1e-3) |
| `sim/bjt_op` | Tolerance | pass | 20 | op `Ie(Q2)` 1.13e-4 (limit 1e-3) |
| `sim/bjt_switch` | Tolerance | pass | 24 | wave `V(b) max` 2.05e-2 (limit 5e-2) |
| `sim/buck` | Tolerance | pass | 21 | wave `V(sw) max` 1.03e0 (limit 1e0) |
| `sim/ctrl_op` | Tolerance | pass | 32 | op `I(Rh)` 3.79e-16 (limit 1e-3) |
| `sim/diode_op` | Tolerance | pass | 19 | op `V(b)` 8.98e-8 (limit 1e-3) |
| `sim/diode_rect` | Tolerance | pass | 21 | wave `I(C1) max` 3.77e-3 (limit 5e-2) |
| `sim/jfet_op` | Tolerance | pass | 21 | op `Id(J1)` 5.85e-9 (limit 1e-3) |
| `sim/mos_inv_dc` | Tolerance | pass | 29 | wave `Is(M1) nrms` 5.14e-5 (limit 5e-3) |
| `sim/mos_tran` | Tolerance | pass | 22 | wave `I(Rd) max` 9.77e-3 (limit 5e-2) |
| `sim/rc_tran` | Tolerance | pass | 18 | wave `V(out) max` 6.41e-12 (limit 5e-2) |
| `sim/rl_tran` | Tolerance | pass | 21 | wave `L1:flux max` 6.38e-11 (limit 5e-2) |
| `sim/rlc_ac` | Tolerance | pass | 36 | wave `I(R2) nrms` 1.50e-14 (limit 5e-3) |
| `sim/rlc_tran` | Tolerance | pass | 30 | wave `I(C1) nrms` 9.23e-11 (limit 5e-3) |
| `sim/switch_hyst` | Tolerance | pass | 25 | edge `V(out)` 2.95e-4 (limit 5e-4) |
| `sim/tf_i` | Tolerance | pass | 12 | tf `I1#input_impedance` 3.10e-5 (limit 1e-3) |
| `sim/tf_v` | Tolerance | pass | 15 | op `I(E1)` 2.28e-15 (limit 1e-3) |
| `sim/vdmos_dc` | Tolerance | pass | 169 | wave `run 1 Is(M1) max` 7.17e-5 (limit 5e-2) |
| `sim/vdmos_switch` | Tolerance | pass | 24 | wave `V(g) max` 2.89e-2 (limit 5e-2) |
| `sim/xfmr_tran` | Tolerance | pass | 39 | wave `L2:flux max` 4.82e-9 (limit 5e-2) |
| `sim2/adev_gates` | Tolerance | pass | 118 | wave `V(o6n) nrms` 2.25e-2 (limit 3e-2) |
| `sim2/adev_misc` | Tolerance | pass | 71 | wave `V(q1n) nrms` 7.87e-3 (limit 3e-2) |
| `sim2/adev_ota` | Tolerance | pass | 165 | wave `I8(A10) max` 8.82e-3 (limit 5e-2) |
| `sim2/bsrc_limits` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.99e-5 (limit 5e-3) |
| `sim2/cap_q_flux` | Tolerance | pass | 30 | wave `I(C1) max` 3.97e-6 (limit 5e-2) |
| `sim2/eg_poly_table` | Tolerance | pass | 45 | wave `I(R1) nrms` 1.14e-4 (limit 5e-3) |
| `sim2/laplace_ac` | Tolerance | pass | 44 | wave `I(R2) max` 2.66e-14 (limit 5e-2) |
| `sim2/laplace_delay` | Tolerance | pass | 27 | wave `I(R2) nrms` 6.95e-3 (limit 1e-2) |
| `sim2/laplace_tran` | Tolerance | pass | 27 | wave `I(R2) nrms` 1.09e-3 (limit 5e-3) |
| `sim2/mos23_dc` | Tolerance | pass | 129 | wave `run 1 Is(M3) nrms` 4.08e-9 (limit 5e-3) |
| `sim2/mos23_tran` | Tolerance | pass | 31 | wave `I(R1) max` 1.74e-2 (limit 5e-2) |
| `sim2/noise_bjt` | Tolerance | pass | 51 | meas `nin1k` 8.84e-8 (limit 1e-3) |
| `sim2/noise_diode` | Tolerance | pass | 30 | meas `n10` 3.56e-6 (limit 1e-3) |
| `sim2/noise_jfet` | Tolerance | pass | 34 | wave `v(J1.sig) nrms` 1.80e-6 (limit 5e-3) |
| `sim2/noise_mix` | Tolerance | pass | 121 | op `Ic(Q5)` 3.89e-8 (limit 1e-3) |
| `sim2/noise_mos` | Tolerance | pass | 38 | wave `v(M1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `sim2/noise_passive` | Tolerance | pass | 30 | wave `v(R3) nrms` 3.61e-8 (limit 5e-3) |
| `sim2/sw_ilimit` | KnownDiff | known-diff | 33 | wave `I(S1) max` 3.86e-1 (limit 5e-2) |
| `sim2/sw_ilimit_ring` | Tolerance | pass | 27 | wave `I(S2) max` 8.10e-4 (limit 5e-2) |
| `sim2/tline` | Tolerance | pass | 51 | wave `V(c) max` 2.27e-11 (limit 5e-2) |
| `sim2/tran_startup` | Tolerance | pass | 27 | wave `I(I1) max` 2.83e-8 (limit 5e-2) |
| `sources/ac_phase` | Tolerance | pass | 28 | meas `g10k` 2.22e-16 (limit 1e-3) |
| `sources/exp_rc` | Tolerance | pass | 20 | op `I(V1)` 1.00e-11 (limit 1e-3) |
| `sources/isrc_load_dc` | Tolerance | pass | 25 | wave `I(R1) nrms` 9.80e-6 (limit 5e-3) |
| `sources/isrc_load_tran` | Tolerance | pass | 21 | wave `I(C1) nrms` 9.58e-5 (limit 5e-3) |
| `sources/isrc_pulse` | Tolerance | pass | 29 | wave `I(C1) max` 9.98e-11 (limit 5e-2) |
| `sources/isrc_step_list` | Tolerance | pass | 24 | wave `I(C1) max` 2.17e-9 (limit 5e-2) |
| `sources/isrc_table` | Tolerance | pass | 30 | wave `I(V2) nrms` 2.60e-4 (limit 5e-3) |
| `sources/pulse_ncycles` | Tolerance | pass | 22 | meas `ilast` 3.08e-13 (limit 1e-3) |
| `sources/pulse_rc` | Tolerance | pass | 20 | wave `I(R1) max` 3.81e-11 (limit 5e-2) |
| `sources/pwl_rc` | Tolerance | pass | 20 | meas `vavg` 5.46e-13 (limit 1e-3) |
| `sources/sffm_r` | Tolerance | pass | 14 | wave `I(R1) nrms` 6.75e-12 (limit 5e-3) |
| `sources/sine_rl` | Tolerance | pass | 23 | meas `vrms` 2.04e-13 (limit 1e-3) |
| `sources/vsrc_trigger` | Tolerance | pass | 51 | op `I(V3)` 2.00e-12 (limit 1e-3) |
| `sources/wavefile` | Tolerance | pass | 45 | wave `I(R1) nrms` 1.34e-4 (limit 5e-3) |
| `state/load_missing` | Tolerance | pass | 30 | wave `V(out) nrms` 3.38e-11 (limit 5e-3) |
| `state/save_mid` | Tolerance | pass | 30 | wave `V(out) nrms` 3.35e-11 (limit 5e-3) |
| `step/dec_op` | Exact | pass | 61 | op `run 1 I(V1)` 1.14e-15 (limit 1e-9) |
| `step/descending_sign` | Exact | pass | 19 | op `run 2 I(V1)` 1.30e-16 (limit 1e-9) |
| `step/nested_temp` | Tolerance | pass | 37 | op `run 2 I(D1)` 3.56e-7 (limit 1e-3) |
| `step/oct_dc` | Tolerance | pass | 41 | wave `run 4 I(V1) nrms` 1.41e-15 (limit 5e-3) |
| `step/param_lin_ac` | Tolerance | pass | 51 | meas `f3db step 1` 3.66e-16 (limit 1e-3) |
| `step/param_list` | Tolerance | pass | 59 | meas `t50 step 1` 3.15e-12 (limit 1e-3) |
| `step/source_value` | Exact | pass | 36 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `step/wrong_sign_incr` | Tolerance | pass | 51 | wave `run 4 I(D1) nrms` 1.31e-3 (limit 5e-3) |
| `step/wrong_sign_param` | Tolerance | pass | 56 | meas `vo step 3` 1.39e-16 (limit 1e-3) |
| `subckt/adv_lines_sub` | Tolerance | pass | 39 | wave `Ix(x2:a) nrms` 1.88e-5 (limit 5e-3) |
| `subckt/adv_sw_sub` | Tolerance | pass | 33 | wave `Ix(x4:b) max` 1.19e-8 (limit 5e-2) |
| `subckt/hier_tran` | Tolerance | pass | 37 | wave `Ix(x3:b) nrms` 5.05e-6 (limit 5e-3) |
| `subckt/params` | Exact | pass | 14 | op `V(o3)` 1.97e-16 (limit 1e-9) |
| `switches/adv_csw_hyst` | KnownDiff | known-diff | 63 | wave `I(S1) max` 6.90e-2 (limit 5e-2) |
| `switches/adv_sw_ac` | Tolerance | pass | 50 | op `I(S2)` 1.86e-15 (limit 1e-3) |
| `switches/adv_sw_lser_l2` | Tolerance | pass | 36 | wave `I(V1) max` 1.37e-4 (limit 5e-2) |
| `switches/iswitch` | Tolerance | pass | 34 | wave `V(b) max` 1.08e-4 (limit 5e-2) |
| `switches/sw_epsilon_dc` | Tolerance | pass | 21 | wave `I(S1) max` 3.33e-15 (limit 5e-2) |
| `switches/sw_ilimit_settle` | Tolerance | pass | 33 | wave `I(S2) max` 8.10e-4 (limit 5e-2) |
| `switches/sw_init` | Tolerance | pass | 78 | op `I(S1)` 1.11e-13 (limit 1e-3) |
| `switches/sw_laws_dc` | Tolerance | pass | 25 | wave `I(S1) max` 2.96e-15 (limit 5e-2) |
| `switches/sw_level2_tran` | Tolerance | pass | 42 | wave `I(V1) max` 1.91e-4 (limit 5e-2) |
| `switches/sw_lser` | Tolerance | pass | 42 | wave `V(m) nrms` 4.52e-5 (limit 5e-3) |
| `switches/sw_sense_bsrc` | Tolerance | pass | 72 | wave `I(R4) nrms` 1.85e-4 (limit 5e-3) |
| `switches/sw_vser_dc` | Tolerance | pass | 31 | wave `I(S6) nrms` 2.18e-15 (limit 5e-3) |
| `switches/vswitch` | Tolerance | pass | 26 | wave `I(V2) nrms` 3.66e-4 (limit 5e-3) |
| `temp/temp_list` | Tolerance | pass | 28 | op `run 3 I(D1)` 4.60e-5 (limit 1e-3) |
| `timestep/bsrc_trip_fast` | Tolerance | pass | 13 | meas `sq` 6.25e-15 (limit 1e-8) |
| `timestep/bsrc_trip_ramp` | Tolerance | pass | 13 | meas `sq` 3.14e-16 (limit 1e-8) |
| `timestep/bsrc_trip_sine` | Tolerance | pass | 29 | meas `sq` 4.60e-13 (limit 1e-8) |
| `timestep/first_step` | Tolerance | pass | 14 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `timestep/inductor_rser_lte` | Tolerance | pass | 36 | meas `amin` 1.14e-9 (limit 1e-3) |
| `timestep/sffm_exp_steps` | Tolerance | pass | 26 | wave `I(V1) nrms` 1.03e-10 (limit 5e-3) |
| `timestep/sine_steps` | Tolerance | pass | 36 | meas `cmax` 1.02e-9 (limit 1e-3) |
| `timestep/trigger_sine_hint` | Tolerance | pass | 26 | meas `tfire` 3.50e-10 (limit 1e-6) |
| `timestep/trigger_trip_bool` | Tolerance | pass | 20 | meas `tfire` 1.37e-11 (limit 1e-8) |
| `timestep/trigger_trip_ramp` | Tolerance | pass | 20 | meas `tfire` 1.37e-11 (limit 1e-8) |
| `tline/adv_tline_step` | Tolerance | pass | 59 | wave `run 2 I(C1) max` 2.15e-10 (limit 5e-2) |
| `tline/adv_tline_zero` | KnownDiff | known-diff | 60 | wave `Id(T2) max` 4.93e-1 (limit 5e-2) |
| `tline/tline_ac` | Tolerance | pass | 50 | op `I(R2)` 4.71e-13 (limit 1e-3) |
| `tline/tline_floating` | Tolerance | pass | 69 | wave `V(s) max` 1.11e-4 (limit 5e-2) |
| `tline/tline_freq` | Tolerance | pass | 57 | wave `Id(T2) max` 6.55e-11 (limit 5e-2) |
| `tline/tline_ic` | Tolerance | pass | 24 | wave `V(a) max` 2.81e-7 (limit 5e-2) |
| `tline/tline_inverter` | Tolerance | pass | 36 | wave `Ic(T2) max` 1.44e-14 (limit 5e-2) |
| `tline/tline_reflect` | Tolerance | pass | 93 | wave `I(C1) max` 8.33e-8 (limit 5e-2) |
| `urc/adv_urc_dc` | Tolerance | pass | 133 | wave `I(Vb) nrms` 5.97e-13 (limit 5e-3) |
| `urc/urc_ac` | Tolerance | pass | 179 | wave `I(U1#rhi1) nrms` 2.24e-13 (limit 5e-3) |
| `urc/urc_isperl` | Tolerance | pass | 141 | wave `I(U1#dlo1) max` 2.05e-2 (limit 5e-2) |
| `urc/urc_isperl_ac` | Tolerance | pass | 140 | op `V(b)` 3.11e-11 (limit 1e-3) |
| `urc/urc_tran` | Tolerance | pass | 180 | wave `I(U1#clo1) max` 2.71e-8 (limit 5e-2) |
| `vbic/caps_ac` | Tolerance | pass | 50 | op `I(Vsub)` 1.36e-6 (limit 1e-3) |
| `vbic/noise` | Tolerance | pass | 52 | wave `v(Q1.rs) nrms` 3.96e-8 (limit 5e-3) |
| `vbic/output_dc` | Tolerance | pass | 617 | wave `run 3 Ib(Q5) nrms` 2.18e-4 (limit 5e-3) |
| `vbic/pnp_dc` | Tolerance | pass | 145 | wave `run 1 V(e) nrms` 8.69e-5 (limit 5e-3) |
| `vbic/qco_tran` | KnownDiff | known-diff | 39 | struct `run 1 time span` 1.57e2 (limit 1e-3) |
| `vbic/switch_tran` | Tolerance | pass | 42 | wave `Is(Q1) max` 1.97e-2 (limit 5e-2) |
| `vbic/temp_dc` | Tolerance | pass | 97 | wave `run 3 Ib(Q1) max` 2.95e-4 (limit 5e-2) |
| `vdmos/ac` | Tolerance | pass | 56 | op `Ig(M2)` 1.89e-4 (limit 1e-3) |
| `vdmos/binning` | Tolerance | pass | 14 | op `I(Vd)` 1.78e-16 (limit 1e-3) |
| `vdmos/breakdown` | Tolerance | pass | 79 | wave `run 3 Is(M3) max` 5.13e-4 (limit 5e-2) |
| `vdmos/breakdown_limit` | Tolerance | pass | 27 | wave `Is(M2) nrms` 7.50e-8 (limit 5e-3) |
| `vdmos/caps_temp_ac` | Tolerance | pass | 121 | op `Is(M3)` 4.22e-4 (limit 1e-3) |
| `vdmos/geometry` | Tolerance | pass | 39 | wave `Is(M1) nrms` 3.37e-9 (limit 5e-3) |
| `vdmos/noise` | Tolerance | pass | 96 | op `Ig(M2)` 1.89e-4 (limit 1e-3) |
| `vdmos/noise_flicker_wl` | Tolerance | pass | 33 | wave `v(R1) nrms` 3.62e-8 (limit 5e-3) |
| `vdmos/noise_nlev0` | Tolerance | pass | 33 | wave `v(R1) nrms` 3.62e-8 (limit 5e-3) |
| `vdmos/noise_nlev0_af` | Tolerance | pass | 33 | wave `v(R1) nrms` 3.62e-8 (limit 5e-3) |
| `vdmos/noise_nlev3` | Tolerance | pass | 33 | wave `v(R1) nrms` 3.62e-8 (limit 5e-3) |
| `vdmos/noise_nlev3_triode` | Tolerance | pass | 33 | wave `v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `vdmos/oneway` | Tolerance | pass | 103 | wave `run 3 Is(M1) nrms` 3.37e-6 (limit 5e-3) |
| `vdmos/pchan` | Tolerance | pass | 105 | wave `run 4 Is(M3) nrms` 1.84e-7 (limit 5e-3) |
| `vdmos/resistors_temp` | Tolerance | pass | 61 | wave `run 3 Is(M1) nrms` 2.44e-6 (limit 5e-3) |
| `vdmos/subthres` | Tolerance | pass | 297 | wave `Is(M20) nrms` 2.82e-8 (limit 5e-3) |
| `vdmos/temp` | Tolerance | pass | 115 | wave `run 2 Is(M5) nrms` 5.79e-9 (limit 5e-3) |
| `vdmos/thermal_params` | Tolerance | pass | 51 | op `I(Vd)` 2.02e-16 (limit 1e-3) |
| `vdmos/theta` | Tolerance | pass | 209 | wave `run 2 Is(M3) nrms` 7.50e-7 (limit 5e-3) |
