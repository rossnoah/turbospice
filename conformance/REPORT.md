# turbo-spice conformance report

Simulator: `tspice-session`

| Feature | Tests | Pass | Fail | Known-diff | Error | Skipped | Pass % |
|---|---:|---:|---:|---:|---:|---:|---:|
| analysis | 9 | 7 | 0 | 0 | 0 | 2 | 100% |
| behavioral | 2 | 0 | 2 | 0 | 0 | 0 | 0% |
| controlled | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| devices | 4 | 3 | 1 | 0 | 0 | 0 | 75% |
| ic | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| meas | 16 | 6 | 9 | 0 | 0 | 1 | 40% |
| opamp | 4 | 1 | 3 | 0 | 0 | 0 | 25% |
| param | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| sim | 20 | 20 | 0 | 0 | 0 | 0 | 100% |
| sources | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| step | 6 | 6 | 0 | 0 | 0 | 0 | 100% |
| subckt | 2 | 0 | 2 | 0 | 0 | 0 | 0% |
| switches | 2 | 0 | 2 | 0 | 0 | 0 | 0% |
| temp | 1 | 0 | 1 | 0 | 0 | 0 | 0% |
| **total** | 81 | 58 | 20 | 0 | 0 | 3 | 74% |

## Failures and known differences

### `behavioral/bsrc_dc` (Exact, **FAIL**)

- wave `V(out) nrms`: error 1.591e-4 > limit 1.0e-9. nrms 1.591e-4, max 5.091e-4 (scale 2.8899e0, 121 pts)
- wave `V(out) max`: error 5.091e-4 > limit 1.0e-8. nrms 1.591e-4, max 5.091e-4 (scale 2.8899e0, 121 pts)
- wave `I(B1) nrms`: error 1.591e-4 > limit 1.0e-9. nrms 1.591e-4, max 5.091e-4 (scale 2.8899e-3, 121 pts)
- wave `I(B1) max`: error 5.091e-4 > limit 1.0e-8. nrms 1.591e-4, max 5.091e-4 (scale 2.8899e-3, 121 pts)
- wave `I(R1) nrms`: error 1.591e-4 > limit 1.0e-9. nrms 1.591e-4, max 5.091e-4 (scale 2.8899e-3, 121 pts)
- wave `I(R1) max`: error 5.091e-4 > limit 1.0e-8. nrms 1.591e-4, max 5.091e-4 (scale 2.8899e-3, 121 pts)

### `behavioral/bsrc_tran` (Tolerance, **FAIL**)

- wave `V(a) max`: error 1.031e-1 > limit 5.0e-2. nrms 3.042e-3, max 1.031e-1 (scale 2.5000e0, 1151 pts)
- wave `I(B1) max`: error 1.031e-1 > limit 5.0e-2. nrms 3.042e-3, max 1.031e-1 (scale 2.5000e-3, 1151 pts)
- wave `I(R1) max`: error 1.031e-1 > limit 5.0e-2. nrms 3.042e-3, max 1.031e-1 (scale 2.5000e-3, 1151 pts)

### `devices/buck_ideal` (Tolerance, **FAIL**)

- wave `V(sw) nrms`: error 1.944e-1 > limit 5.0e-3. nrms 1.944e-1, max 1.045e0 (scale 1.2000e1, 17525 pts)
- edge `V(sw)`: error inf > limit 0.0e0. 1344 edges vs LTspice 84 at level 6; max dt 6.171e-1, mean 2.446e-1 of span

### `meas/dc` (Tolerance, **FAIL**)

- wave `I(R1) nrms`: error 2.883e-1 > limit 5.0e-3. nrms 2.883e-1, max 1.000e0 (scale 1.1102e-19, 101 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.883e-1, max 1.000e0 (scale 1.1102e-19, 101 pts)
- wave `I(V1) nrms`: error 2.840e-1 > limit 5.0e-3. nrms 2.840e-1, max 1.000e0 (scale 1.0842e-19, 101 pts)
- wave `I(V1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.840e-1, max 1.000e0 (scale 1.0842e-19, 101 pts)

### `meas/edge_cases` (Tolerance, **FAIL**)

- meas `f3`: error 1.051e-3 > limit 1.0e-3. ours 0.9919342712256708+0i vs LTspice 0.9908929169178009+0i
- meas `f4`: error 1.127e-1 > limit 1.0e-3. ours 0.00820039058382465+0i vs LTspice 0.009241658728569746+0i

### `meas/measdgt15` (Tolerance, **FAIL**)

- meas `dv`: error 2.240e-3 > limit 1.0e-3. ours 1367.9529254581882+0i vs LTspice 1371.0240468113386+0i
- meas `dv2`: error 2.240e-3 > limit 1.0e-3. ours 6854.900439078543+0i vs LTspice 6870.290026483295+0i

### `meas/measdgt3` (Tolerance, **FAIL**)

- meas `dv`: error 2.237e-3 > limit 1.0e-3. ours 1367.9529254581882+0i vs LTspice 1371.0205078124989+0i
- meas `dv2`: error 2.240e-3 > limit 1.0e-3. ours 6854.900439078543+0i vs LTspice 6870.288085937504+0i

### `meas/stepped` (Tolerance, **FAIL**)

- meas `dv step 1`: error 2.237e-3 > limit 1.0e-3. ours 1367.9529254581882+0i vs LTspice 1371.0205078124989+0i
- meas `dv2 step 1`: error 2.240e-3 > limit 1.0e-3. ours 6854.900439078543+0i vs LTspice 6870.288085937504+0i

### `meas/subinterval_probe` (Tolerance, **FAIL**)

- meas `r`: error 6.045e-3 > limit 1.0e-3. ours 0.7339527462549106+0i vs LTspice 0.7295427497772504+0i
- meas `i2`: error 1.213e-2 > limit 1.0e-3. ours 0.0005386866337351252+0i vs LTspice 0.0005322326237525568+0i
- meas `p`: error 7.567e-3 > limit 1.0e-3. ours 0.923480591381112+0i vs LTspice 0.9165452830858163+0i
- meas `pmin`: error 6.777e-2 > limit 1.0e-3. ours -0.3566387537667941+0i vs LTspice -0.3340035251864889+0i
- meas `ab`: error 1.165e-3 > limit 1.0e-3. ours 0.24935180679321325+0i vs LTspice 0.24906166027970522+0i
- meas `r2`: error 6.217e-3 > limit 1.0e-3. ours 0.8040629059180244+0i vs LTspice 0.7990953099148809+0i
- meas `mn2`: error 1.985e-3 > limit 1.0e-3. ours -0.7997171054393248+0i vs LTspice -0.7981330514907221+0i

### `meas/tran_all` (Tolerance, **FAIL**)

- meas `dv`: error 2.237e-3 > limit 1.0e-3. ours 1367.9529254581882+0i vs LTspice 1371.0205078124989+0i
- meas `dv2`: error 2.240e-3 > limit 1.0e-3. ours 6854.900439078543+0i vs LTspice 6870.288085937504+0i

### `meas/tran_all_double` (Tolerance, **FAIL**)

- meas `dv`: error 2.240e-3 > limit 1.0e-3. ours 1367.9529254581882+0i vs LTspice 1371.0240468113386+0i
- meas `dv2`: error 2.240e-3 > limit 1.0e-3. ours 6854.900439078543+0i vs LTspice 6870.290026483295+0i

### `meas/trig_targ_variants` (Tolerance, **FAIL**)

- meas `x1`: error 1.127e-1 > limit 1.0e-3. ours 0.008200390597789618+0i vs LTspice 0.009241658728571875+0i

### `opamp/integrator` (Tolerance, **FAIL**)

- wave `V(n) nrms`: error 2.843e-2 > limit 5.0e-3. nrms 2.843e-2, max 3.192e-1 (scale 3.7635e-3, 1521 pts)
- wave `V(n) max`: error 3.192e-1 > limit 5.0e-2. nrms 2.843e-2, max 3.192e-1 (scale 3.7635e-3, 1521 pts)
- struct `Ix(x1:inn)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:inp)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:inn)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:inp)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. op: variable missing

### `opamp/inverting_ac` (Tolerance, **FAIL**)

- struct `Ix(x1:inn)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:inp)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:inn)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:inp)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. op: variable missing

### `opamp/inverting_tran` (Tolerance, **FAIL**)

- struct `Ix(x1:inn)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:inp)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:inn)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:inp)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. op: variable missing

### `subckt/hier_tran` (Tolerance, **FAIL**)

- struct `Ix(x1:a)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:b)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x2:a)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x2:b)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x3:a)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x3:b)`: error inf > limit 0.0e0. variable missing
- struct `Ix(x1:a)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:b)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x2:a)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x2:b)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x3:a)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x3:b)`: error inf > limit 0.0e0. op: variable missing

### `subckt/params` (Exact, **FAIL**)

- struct `Ix(x1:gnd)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:in)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x1:out)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x2:gnd)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x2:in)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x2:out)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x3:in)`: error inf > limit 0.0e0. op: variable missing
- struct `Ix(x3:out)`: error inf > limit 0.0e0. op: variable missing

### `switches/iswitch` (Tolerance, **FAIL**)

- wave `V(b) nrms`: error 4.652e12 > limit 5.0e-3. nrms 4.652e12, max 1.084e14 (scale 1.0000e-30, 1518 pts)
- wave `V(b) max`: error 1.084e14 > limit 5.0e-2. nrms 4.652e12, max 1.084e14 (scale 1.0000e-30, 1518 pts)
- wave `V(out) nrms`: error 2.069e-2 > limit 5.0e-3. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e0, 1518 pts)
- wave `V(out) max`: error 4.654e-1 > limit 5.0e-2. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e0, 1518 pts)
- wave `I(R2) nrms`: error 2.069e-2 > limit 5.0e-3. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e-3, 1518 pts)
- wave `I(R2) max`: error 4.654e-1 > limit 5.0e-2. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e-3, 1518 pts)
- wave `I(V2) nrms`: error 2.069e-2 > limit 5.0e-3. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e-3, 1518 pts)
- wave `I(V2) max`: error 4.654e-1 > limit 5.0e-2. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e-3, 1518 pts)
- wave `I(W1) nrms`: error 2.069e-2 > limit 5.0e-3. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e-3, 1518 pts)
- wave `I(W1) max`: error 4.654e-1 > limit 5.0e-2. nrms 2.069e-2, max 4.654e-1 (scale 2.9985e-3, 1518 pts)
- meas `ton`: error 9.474e-3 > limit 1.0e-3. ours 0.00003250004983071001+0i vs LTspice 0.00003281091999477263+0i

### `switches/vswitch` (Tolerance, **FAIL**)

- wave `V(out) nrms`: error 4.384e-2 > limit 5.0e-3. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e0, 1563 pts)
- wave `V(out) max`: error 9.986e-1 > limit 5.0e-2. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e0, 1563 pts)
- wave `I(R1) nrms`: error 4.384e-2 > limit 5.0e-3. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e-3, 1563 pts)
- wave `I(R1) max`: error 9.986e-1 > limit 5.0e-2. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e-3, 1563 pts)
- wave `I(S1) nrms`: error 4.384e-2 > limit 5.0e-3. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e-3, 1563 pts)
- wave `I(S1) max`: error 9.986e-1 > limit 5.0e-2. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e-3, 1563 pts)
- wave `I(V2) nrms`: error 4.384e-2 > limit 5.0e-3. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e-3, 1563 pts)
- wave `I(V2) max`: error 9.986e-1 > limit 5.0e-2. nrms 4.384e-2, max 9.986e-1 (scale 4.9950e-3, 1563 pts)
- meas `ton`: error 2.534e-3 > limit 1.0e-3. ours 0.00005676546213752713+0i vs LTspice 0.000056909690006360785+0i

### `temp/temp_list` (Exact, **FAIL**)

- op `run 1 V(b)`: error 1.125e-7 > limit 1.0e-9. ours 0.7005969900215828+0i vs LTspice 0.7005970688068351+0i
- op `run 2 V(b)`: error 3.426e-7 > limit 1.0e-9. ours 0.653098807909116+0i vs LTspice 0.6530990316340459+0i
- op `run 3 V(b)`: error 2.748e-6 > limit 1.0e-9. ours 0.52193037995092+0i vs LTspice 0.5219318142429044+0i
- op `run 1 I(D1)`: error 4.792e-6 > limit 1.0e-9. ours 0.0009147665978782422+0i vs LTspice 0.0009147709864177414+0i
- op `run 2 I(D1)`: error 1.007e-5 > limit 1.0e-9. ours 0.0009248725941088445+0i vs LTspice 0.0009248819211305388+0i
- op `run 3 I(D1)`: error 4.595e-5 > limit 1.0e-9. ours 0.0009527807712310266+0i vs LTspice 0.0009528246041270293+0i
- op `run 1 I(R3)`: error 1.830e-8 > limit 1.0e-9. ours 0.0009147665978677483+0i vs LTspice 0.0009147665811049287+0i
- op `run 2 I(R3)`: error 5.141e-8 > limit 1.0e-9. ours 0.0009248725940618903+0i vs LTspice 0.0009248725464608413+0i
- op `run 3 I(R3)`: error 3.200e-7 > limit 1.0e-9. ours 0.0009527807702232085+0i vs LTspice 0.0009527804650547011+0i
- op `run 1 I(V1)`: error 6.426e-9 > limit 1.0e-9. ours -0.0026077936964594875+0i vs LTspice -0.002607793679696669+0i
- op `run 2 I(V1)`: error 1.836e-8 > limit 1.0e-9. ours -0.0025915392607285567+0i vs LTspice -0.002591539213127508+0i
- op `run 3 I(V1)`: error 1.213e-7 > limit 1.0e-9. ours -0.0025156275268473343+0i vs LTspice -0.002515627221678827+0i


## All tests

| Test | Tier | Status | Checks | Worst check |
|---|---|---|---:|---|
| `analysis/ac_lin` | Tolerance | pass | 37 | meas `gmin` 1.84e-11 (limit 1e-3) |
| `analysis/ac_rlc` | Tolerance | pass | 25 | meas `bw` 1.14e-15 (limit 1e-3) |
| `analysis/dc_nested` | Tolerance | pass | 64 | wave `run 4 I(V2) nrms` 1.93e-16 (limit 5e-3) |
| `analysis/dc_temp_diode` | Tolerance | pass | 7 | wave `V(a) nrms` 1.48e-5 (limit 5e-3) |
| `analysis/four_clip` | Tolerance | pass | 24 | four `V(in) THD` 5.89e-4 (limit 2e-3) |
| `analysis/noise_amp` | Tolerance | skipped | 0 | unsupported: .noise |
| `analysis/noise_rc` | Tolerance | skipped | 0 | unsupported: .noise |
| `analysis/tf_current` | Exact | pass | 3 | tf `transfer_function` 5.65e-16 (limit 1e-9) |
| `analysis/tf_divider` | Exact | pass | 3 | tf `Vin#input_impedance` 1.52e-16 (limit 1e-9) |
| `behavioral/bsrc_dc` | Exact | **FAIL** | 16 | wave `V(out) max` 5.09e-4 (limit 1e-8) |
| `behavioral/bsrc_tran` | Tolerance | **FAIL** | 35 | wave `V(a) max` 1.03e-1 (limit 5e-2) |
| `controlled/efgh_op` | Exact | pass | 17 | op `I(Vm)` 0.00e0 (limit 1e-9) |
| `controlled/transformer` | Tolerance | pass | 31 | meas `vs` 4.14e-8 (limit 1e-3) |
| `devices/bjt_ce` | Tolerance | pass | 13 | op `Ib(Q1)` 7.32e-8 (limit 1e-3) |
| `devices/buck_ideal` | Tolerance | **FAIL** | 14 | edge `V(sw)` inf (limit 0e0) |
| `devices/cmos_inverter` | Tolerance | pass | 27 | wave `Is(M2) max` 1.38e-3 (limit 5e-2) |
| `devices/rectifier` | Tolerance | pass | 20 | wave `I(D1) max` 5.40e-4 (limit 5e-2) |
| `ic/ic_op` | Tolerance | pass | 20 | meas `vend` 1.90e-6 (limit 1e-3) |
| `ic/uic_discharge` | Tolerance | pass | 15 | wave `L1:flux max` 2.32e-3 (limit 5e-2) |
| `meas/ac_bode` | Tolerance | pass | 25 | meas `gavg` 1.53e-14 (limit 1e-3) |
| `meas/ac_cartesian` | Tolerance | pass | 18 | meas `g1k` 1.47e-16 (limit 1e-3) |
| `meas/ac_polar` | Tolerance | pass | 19 | meas `g1k` 1.47e-16 (limit 1e-3) |
| `meas/ac_stepped` | Tolerance | pass | 26 | meas `f3db step 2` 2.86e-16 (limit 1e-3) |
| `meas/dc` | Tolerance | **FAIL** | 14 | wave `I(V1) max` 1.00e0 (limit 5e-2) |
| `meas/edge_cases` | Tolerance | **FAIL** | 49 | meas `f4` 1.13e-1 (limit 1e-3) |
| `meas/measdgt15` | Tolerance | **FAIL** | 42 | meas `dv` 2.24e-3 (limit 1e-3) |
| `meas/measdgt3` | Tolerance | **FAIL** | 42 | meas `dv2` 2.24e-3 (limit 1e-3) |
| `meas/noise` | Tolerance | skipped | 0 | unsupported: .noise |
| `meas/op` | Tolerance | pass | 7 | meas `vop2` 0.00e0 (limit 1e-3) |
| `meas/stepped` | Tolerance | **FAIL** | 111 | meas `dv2 step 1` 2.24e-3 (limit 1e-3) |
| `meas/stepped_2d` | Tolerance | pass | 48 | meas `t1 step 3` 9.46e-6 (limit 1e-3) |
| `meas/subinterval_probe` | Tolerance | **FAIL** | 28 | meas `pmin` 6.78e-2 (limit 1e-3) |
| `meas/tran_all` | Tolerance | **FAIL** | 42 | meas `dv2` 2.24e-3 (limit 1e-3) |
| `meas/tran_all_double` | Tolerance | **FAIL** | 42 | meas `dv` 2.24e-3 (limit 1e-3) |
| `meas/trig_targ_variants` | Tolerance | **FAIL** | 22 | meas `x1` 1.13e-1 (limit 1e-3) |
| `opamp/comparator_limit` | Tolerance | pass | 28 | wave `I(R1) max` 2.00e-5 (limit 5e-2) |
| `opamp/integrator` | Tolerance | **FAIL** | 28 | struct `Ix(x1:out)` inf (limit 0e0) |
| `opamp/inverting_ac` | Tolerance | **FAIL** | 26 | struct `Ix(x1:out)` inf (limit 0e0) |
| `opamp/inverting_tran` | Tolerance | **FAIL** | 26 | struct `Ix(x1:out)` inf (limit 0e0) |
| `param/expressions` | Exact | pass | 6 | op `I(R3)` 2.31e-16 (limit 1e-9) |
| `param/func` | Exact | pass | 8 | op `I(V1)` 2.17e-16 (limit 1e-9) |
| `param/units` | Exact | pass | 11 | op `I(R6)` 8.61e-16 (limit 1e-9) |
| `sim/bjt_ac` | Tolerance | pass | 60 | op `Ib(Q1)` 2.22e-7 (limit 1e-3) |
| `sim/bjt_op` | Tolerance | pass | 19 | op `Ie(Q2)` 1.10e-4 (limit 1e-3) |
| `sim/bjt_switch` | Tolerance | pass | 21 | wave `V(b) max` 2.05e-2 (limit 5e-2) |
| `sim/buck` | Tolerance | pass | 18 | wave `V(sw) max` 9.47e-1 (limit 1e0) |
| `sim/ctrl_op` | Tolerance | pass | 31 | op `I(Rh)` 3.79e-16 (limit 1e-3) |
| `sim/diode_op` | Tolerance | pass | 18 | op `V(b)` 8.98e-8 (limit 1e-3) |
| `sim/diode_rect` | Tolerance | pass | 18 | wave `I(C1) max` 1.02e-2 (limit 5e-2) |
| `sim/jfet_op` | Tolerance | pass | 20 | op `Is(J1)` 5.85e-9 (limit 1e-3) |
| `sim/mos_inv_dc` | Tolerance | pass | 28 | wave `Is(M1) nrms` 5.14e-5 (limit 5e-3) |
| `sim/mos_tran` | Tolerance | pass | 19 | wave `I(Rd) max` 1.87e-2 (limit 5e-2) |
| `sim/rc_tran` | Tolerance | pass | 15 | wave `V(out) nrms` 2.33e-5 (limit 5e-3) |
| `sim/rl_tran` | Tolerance | pass | 18 | wave `L1:flux nrms` 9.06e-6 (limit 5e-3) |
| `sim/rlc_ac` | Tolerance | pass | 34 | wave `I(R2) nrms` 1.50e-14 (limit 5e-3) |
| `sim/rlc_tran` | Tolerance | pass | 27 | wave `I(C1) nrms` 7.37e-4 (limit 5e-3) |
| `sim/switch_hyst` | Tolerance | pass | 22 | edge `V(out)` 2.95e-4 (limit 5e-4) |
| `sim/tf_i` | Tolerance | pass | 3 | tf `I1#input_impedance` 3.10e-5 (limit 1e-3) |
| `sim/tf_v` | Tolerance | pass | 3 | tf `V1#input_impedance` 1.52e-16 (limit 1e-3) |
| `sim/vdmos_dc` | Tolerance | pass | 168 | wave `run 1 Is(M1) max` 7.17e-5 (limit 5e-2) |
| `sim/vdmos_switch` | Tolerance | pass | 21 | wave `V(g) max` 3.52e-2 (limit 5e-2) |
| `sim/xfmr_tran` | Tolerance | pass | 36 | wave `V(a) max` 1.57e-6 (limit 5e-2) |
| `sources/ac_phase` | Tolerance | pass | 26 | meas `g10k` 2.22e-16 (limit 1e-3) |
| `sources/exp_rc` | Tolerance | pass | 17 | wave `I(V1) nrms` 3.48e-4 (limit 5e-3) |
| `sources/isrc_pulse` | Tolerance | pass | 26 | wave `I(C1) nrms` 1.04e-3 (limit 5e-3) |
| `sources/pulse_ncycles` | Tolerance | pass | 19 | meas `ilast` 7.56e-7 (limit 1e-3) |
| `sources/pulse_rc` | Tolerance | pass | 17 | meas `trise` 1.51e-4 (limit 1e-3) |
| `sources/pwl_rc` | Tolerance | pass | 17 | meas `vavg` 1.35e-4 (limit 1e-3) |
| `sources/sffm_r` | Tolerance | pass | 11 | wave `V(in) nrms` 2.78e-4 (limit 5e-3) |
| `sources/sine_rl` | Tolerance | pass | 20 | wave `V(out) max` 1.24e-3 (limit 5e-2) |
| `step/dec_op` | Exact | pass | 60 | op `run 1 I(V1)` 1.14e-15 (limit 1e-9) |
| `step/nested_temp` | Tolerance | pass | 36 | op `run 2 I(D1)` 3.56e-7 (limit 1e-3) |
| `step/oct_dc` | Tolerance | pass | 40 | wave `run 4 I(V1) nrms` 1.41e-15 (limit 5e-3) |
| `step/param_lin_ac` | Tolerance | pass | 44 | meas `f3db step 1` 3.66e-16 (limit 1e-3) |
| `step/param_list` | Tolerance | pass | 48 | meas `vmax step 3` 6.76e-4 (limit 1e-3) |
| `step/source_value` | Exact | pass | 35 | op `run 5 I(V1)` 0.00e0 (limit 1e-9) |
| `subckt/hier_tran` | Tolerance | **FAIL** | 28 | struct `Ix(x3:b)` inf (limit 0e0) |
| `subckt/params` | Exact | **FAIL** | 13 | struct `Ix(x3:out)` inf (limit 0e0) |
| `switches/iswitch` | Tolerance | **FAIL** | 31 | wave `V(b) max` 1.08e14 (limit 5e-2) |
| `switches/vswitch` | Tolerance | **FAIL** | 23 | wave `I(S1) max` 9.99e-1 (limit 5e-2) |
| `temp/temp_list` | Exact | **FAIL** | 27 | op `run 3 I(D1)` 4.60e-5 (limit 1e-9) |
