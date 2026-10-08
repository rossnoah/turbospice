# TurboSpice conformance report

Simulator: `tspice-session`

| Feature | Tests | Pass | Fail | Known-diff | Error | Skipped | Pass % |
|---|---:|---:|---:|---:|---:|---:|---:|
| analysis | 19 | 19 | 0 | 0 | 0 | 0 | 100% |
| behavioral | 19 | 19 | 0 | 0 | 0 | 0 | 100% |
| bjt | 10 | 10 | 0 | 0 | 0 | 0 | 100% |
| bsim1 | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| bsim2 | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| bsim3 | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| bsim4 | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| bsimsoi | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| controlled | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| coverage | 796 | 629 | 0 | 154 | 1 | 12 | 80% |
| devices | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| diode | 5 | 4 | 0 | 1 | 0 | 0 | 80% |
| ekv | 8 | 7 | 0 | 1 | 0 | 0 | 88% |
| fra | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| hisimhv | 6 | 6 | 0 | 0 | 0 | 0 | 100% |
| ic | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| igbt | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| jfet | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| kicad | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| library | 231 | 195 | 36 | 0 | 0 | 0 | 84% |
| ltra | 11 | 10 | 0 | 1 | 0 | 0 | 91% |
| magnetics | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| meas | 18 | 18 | 0 | 0 | 0 | 0 | 100% |
| mesfet | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| mextram | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| mos | 11 | 11 | 0 | 0 | 0 | 0 | 100% |
| net | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| opamp | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| output | 16 | 16 | 0 | 0 | 0 | 0 | 100% |
| param | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| rcmodel | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| sim | 21 | 21 | 0 | 0 | 0 | 0 | 100% |
| sim2 | 21 | 21 | 0 | 0 | 0 | 0 | 100% |
| sources | 14 | 14 | 0 | 0 | 0 | 0 | 100% |
| state | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| step | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| subckt | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| switches | 15 | 15 | 0 | 0 | 0 | 0 | 100% |
| temp | 1 | 1 | 0 | 0 | 0 | 0 | 100% |
| timestep | 27 | 27 | 0 | 0 | 0 | 0 | 100% |
| tline | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| urc | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| vbic | 7 | 6 | 0 | 1 | 0 | 0 | 86% |
| vdmos | 20 | 20 | 0 | 0 | 0 | 0 | 100% |
| **total** | 1415 | 1208 | 36 | 158 | 1 | 12 | 86% |

## Failures and known differences

### `coverage/directives/expr_bsrc_half` (KnownDiff, known-diff)

Known difference: behavioral Boolean threshold: LTspice treats exactly 0.5 as true (>=0.5) in buf/inv/!/~/if/&/|/^; we use >0.5

- op `V(b1)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 1+0i
- op `V(b2)`: error 1.000e9 > limit 1.0e-3. ours 1+0i vs LTspice 0+0i
- op `V(b3)`: error 1.000e9 > limit 1.0e-3. ours 1+0i vs LTspice 0+0i
- op `V(b4)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 1+0i
- op `V(b5)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 1+0i
- op `V(b6)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 1+0i
- op `V(b7)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 1+0i
- op `V(b8)`: error 1.000e9 > limit 1.0e-3. ours 1+0i vs LTspice 0+0i

### `coverage/directives/expr_bsrc_random` (KnownDiff, known-diff)

Known difference: rand()/random()/white() generator differs from LTspice (rand(0)=0.5 in LTspice)

- wave `V(r1) nrms`: error 3.492e-1 > limit 5.0e-3. nrms 3.492e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r1) max`: error 5.421e-1 > limit 5.0e-2. nrms 3.492e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r2) nrms`: error 3.233e-1 > limit 5.0e-3. nrms 3.233e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r2) max`: error 5.421e-1 > limit 5.0e-2. nrms 3.233e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r3) nrms`: error 6.103e-1 > limit 5.0e-3. nrms 6.103e-1, max 1.041e0 (scale 4.3953e-1, 269 pts)
- wave `V(r3) max`: error 1.041e0 > limit 5.0e-2. nrms 6.103e-1, max 1.041e0 (scale 4.3953e-1, 269 pts)
- op `V(r1)`: error 7.666e-1 > limit 1.0e-3. ours 0.8833108082136426+0i vs LTspice 0.5+0i
- op `V(r2)`: error 7.666e-1 > limit 1.0e-3. ours 0.8833108082136426+0i vs LTspice 0.5+0i
- op `V(r3)`: error 3.833e8 > limit 1.0e-3. ours 0.3833108082136426+0i vs LTspice 0+0i

### `coverage/directives/expr_meas_table` (KnownDiff, known-diff)

Known difference: table() is not available in our .meas expressions (unknown function)

- meas `t1`: error inf > limit 0.0e0. success false vs LTspice true (unknown function table())
- meas `t2`: error inf > limit 0.0e0. success false vs LTspice true (unknown function table())

### `coverage/directives/expr_meas_trig` (KnownDiff, known-diff)

Known difference: waveform/.meas trig functions sin/cos/tan/asin/acos/atan/atan2 work in degrees in LTspice; we use radians

- meas `s1`: error 4.722e1 > limit 1.0e-3. ours 0.8414709848078965+0i vs LTspice 0.01745240643728351+0i
- meas `c1`: error 4.596e-1 > limit 1.0e-3. ours 0.5403023058681398+0i vs LTspice 0.9998476951563913+0i
- meas `t1`: error 8.822e1 > limit 1.0e-3. ours 1.557407724654902+0i vs LTspice 0.017455064928217585+0i
- meas `a1`: error 9.825e-1 > limit 1.0e-3. ours 0.7853981633974483+0i vs LTspice 45+0i
- meas `a2`: error 9.825e-1 > limit 1.0e-3. ours 0.4636476090008061+0i vs LTspice 26.56505117707799+0i
- meas `a3`: error 9.825e-1 > limit 1.0e-3. ours 0.5235987755982989+0i vs LTspice 30.000000000000004+0i
- meas `a4`: error 9.825e-1 > limit 1.0e-3. ours 1.0471975511965976+0i vs LTspice 59.99999999999999+0i
- meas `s2`: error 5.371e1 > limit 1.0e-3. ours 0.49999999999999994+0i vs LTspice 0.009138395397176044+0i
- meas `m1`: error 2.765e1 > limit 1.0e-3. ours 0.9999999996776243+0i vs LTspice 0.03489949670250097+0i

### `coverage/directives/expr_param_clamp` (KnownDiff, known-diff)

Known difference: LTspice clamps values above 1e200 in magnitude to +-1e200 (1e300*10, 1e250, -1e250); we keep the full double range (exp/log limits match)

- op `V(n01)`: error 1.000e101 > limit 1.0e-3. ours 10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000+0i vs LTspice 100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000+0i
- op `V(n06)`: error 1.000e50 > limit 1.0e-3. ours 10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000+0i vs LTspice 100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000+0i
- op `V(n07)`: error 1.000e50 > limit 1.0e-3. ours -10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000+0i vs LTspice -100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000+0i

### `coverage/directives/lib_step` (KnownDiff, known-diff)

Known difference: .step inside a .lib file is applied by LTspice 26.1.1; we ignore it

- struct `op runs`: error inf > limit 0.0e0. 1 runs vs LTspice 2
- struct `raw vectors`: error inf > limit 0.0e0. ours [V(in):voltage I(R1):device_current I(V1):device_current] vs LTspice [r:param V(in):voltage I(R1):device_current I(V1):device_current]

### `coverage/directives/loadbias` (KnownDiff, known-diff)

Known difference: .loadbias is ignored; LTspice applies the .nodeset lines of the file

- op `V(a)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 5+0i
- op `V(b)`: error 5.000e9 > limit 1.0e-3. ours 5+0i vs LTspice 0+0i
- op `V(x)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 4.9950049950049955+0i
- op `I(B1)`: error 9.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.000004995004995004236+0i
- op `I(R1)`: error 9.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice 0.000004995004995004493+0i
- op `I(R2)`: error 9.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice 0.000004995004995004995+0i

### `coverage/directives/machine_abbrev` (KnownDiff, known-diff)

Known difference: .machine outputs are not driven (always 0)

- wave `V(o) nrms`: error 7.085e-1 > limit 5.0e-3. nrms 7.085e-1, max 1.000e0 (scale 1.0000e-3, 418 pts)
- wave `V(o) max`: error 1.000e0 > limit 5.0e-2. nrms 7.085e-1, max 1.000e0 (scale 1.0000e-3, 418 pts)
- wave `V(p) nrms`: error 7.071e-1 > limit 5.0e-3. nrms 7.071e-1, max 1.000e0 (scale 9.9995e-4, 418 pts)
- wave `V(p) max`: error 1.000e0 > limit 5.0e-2. nrms 7.071e-1, max 1.000e0 (scale 9.9995e-4, 418 pts)
- wave `I(R1) nrms`: error 7.085e-1 > limit 5.0e-3. nrms 7.085e-1, max 1.000e0 (scale 1.0000e-6, 418 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 7.085e-1, max 1.000e0 (scale 1.0000e-6, 418 pts)
- wave `I(R2) nrms`: error 7.071e-1 > limit 5.0e-3. nrms 7.071e-1, max 1.000e0 (scale 9.9995e-7, 418 pts)
- wave `I(R2) max`: error 1.000e0 > limit 5.0e-2. nrms 7.071e-1, max 1.000e0 (scale 9.9995e-7, 418 pts)

### `coverage/directives/machine_counter` (KnownDiff, known-diff)

Known difference: .machine outputs are not driven (always 0)

- wave `V(o) nrms`: error 8.071e-1 > limit 5.0e-3. nrms 8.071e-1, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `V(o) max`: error 1.000e0 > limit 5.0e-2. nrms 8.071e-1, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `V(s) nrms`: error 7.486e-1 > limit 5.0e-3. nrms 7.486e-1, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `V(s) max`: error 1.000e0 > limit 5.0e-2. nrms 7.486e-1, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `I(R1) nrms`: error 8.071e-1 > limit 5.0e-3. nrms 8.071e-1, max 1.000e0 (scale 2.0000e-6, 1536 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 8.071e-1, max 1.000e0 (scale 2.0000e-6, 1536 pts)
- wave `I(R2) nrms`: error 7.486e-1 > limit 5.0e-3. nrms 7.486e-1, max 1.000e0 (scale 2.0000e-6, 1536 pts)
- wave `I(R2) max`: error 1.000e0 > limit 5.0e-2. nrms 7.486e-1, max 1.000e0 (scale 2.0000e-6, 1536 pts)

### `coverage/directives/machine_min` (KnownDiff, known-diff)

Known difference: .machine outputs are not driven (always 0)

- wave `V(o) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.0000e-3, 118 pts)
- wave `V(o) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.0000e-3, 118 pts)
- wave `I(R1) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.0000e-6, 118 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.0000e-6, 118 pts)

### `coverage/directives/machine_state_out` (KnownDiff, known-diff)

Known difference: .machine outputs are not driven (always 0)

- wave `V(o) nrms`: error 7.071e-1 > limit 5.0e-3. nrms 7.071e-1, max 1.000e0 (scale 1.0000e-3, 168 pts)
- wave `V(o) max`: error 1.000e0 > limit 5.0e-2. nrms 7.071e-1, max 1.000e0 (scale 1.0000e-3, 168 pts)
- wave `I(R1) nrms`: error 7.071e-1 > limit 5.0e-3. nrms 7.071e-1, max 1.000e0 (scale 1.0000e-6, 168 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 7.071e-1, max 1.000e0 (scale 1.0000e-6, 168 pts)

### `coverage/directives/meas_td_exact` (KnownDiff, known-diff)

Known difference: a crossing interpolated a hair before TD (2m - 7e-11) on the sample at TD counts in LTspice; we skip it

- meas `tl`: error 2.000e-1 > limit 1.0e-3. ours 0.002+0i vs LTspice 0.0025000000000000005+0i
- meas `tr`: error 2.500e-1 > limit 1.0e-3. ours 0.002499999933314503+0i vs LTspice 0.0019999999333144853+0i

### `coverage/directives/meas_when_endpoint` (KnownDiff, known-diff)

Known difference: WHEN condition met exactly at the last sweep point: LTspice reports it, we report not met

- meas `vx`: error inf > limit 0.0e0. success false vs LTspice true (condition never met)

### `coverage/directives/opt_cshunt` (KnownDiff, known-diff)

Known difference: .options cshunt is ignored

- wave `V(out) nrms`: error 5.164e-1 > limit 5.0e-3. nrms 5.164e-1, max 1.135e0 (scale 4.4021e-1, 633 pts)
- wave `V(out) max`: error 1.135e0 > limit 5.0e-2. nrms 5.164e-1, max 1.135e0 (scale 4.4021e-1, 633 pts)
- wave `I(R1) nrms`: error 2.274e-1 > limit 5.0e-3. nrms 2.274e-1, max 4.998e-1 (scale 9.9950e-4, 633 pts)
- wave `I(R1) max`: error 4.998e-1 > limit 5.0e-2. nrms 2.274e-1, max 4.998e-1 (scale 9.9950e-4, 633 pts)
- wave `I(R2) nrms`: error 5.164e-1 > limit 5.0e-3. nrms 5.164e-1, max 1.135e0 (scale 4.4021e-4, 633 pts)
- wave `I(R2) max`: error 1.135e0 > limit 5.0e-2. nrms 5.164e-1, max 1.135e0 (scale 4.4021e-4, 633 pts)
- wave `I(V1) nrms`: error 5.350e-1 > limit 5.0e-3. nrms 5.350e-1, max 9.999e-1 (scale 5.0009e0, 633 pts)
- wave `I(V1) max`: error 9.999e-1 > limit 5.0e-2. nrms 5.350e-1, max 9.999e-1 (scale 5.0009e0, 633 pts)

### `coverage/directives/opt_cshuntintern` (KnownDiff, known-diff)

Known difference: .options cshuntintern is ignored

- wave `V(a) nrms`: error 1.050e-1 > limit 5.0e-3. nrms 1.050e-1, max 3.991e-1 (scale 8.3411e-1, 626 pts)
- wave `V(a) max`: error 3.991e-1 > limit 5.0e-2. nrms 1.050e-1, max 3.991e-1 (scale 8.3411e-1, 626 pts)
- wave `I(D1) nrms`: error 1.757e-1 > limit 5.0e-3. nrms 1.757e-1, max 6.675e-1 (scale 4.9875e-3, 626 pts)
- wave `I(D1) max`: error 6.675e-1 > limit 5.0e-2. nrms 1.757e-1, max 6.675e-1 (scale 4.9875e-3, 626 pts)
- wave `I(R1) nrms`: error 1.757e-1 > limit 5.0e-3. nrms 1.757e-1, max 6.675e-1 (scale 4.9875e-3, 626 pts)
- wave `I(R1) max`: error 6.675e-1 > limit 5.0e-2. nrms 1.757e-1, max 6.675e-1 (scale 4.9875e-3, 626 pts)
- wave `I(V1) nrms`: error 1.757e-1 > limit 5.0e-3. nrms 1.757e-1, max 6.675e-1 (scale 4.9875e-3, 626 pts)
- wave `I(V1) max`: error 6.675e-1 > limit 5.0e-2. nrms 1.757e-1, max 6.675e-1 (scale 4.9875e-3, 626 pts)

### `coverage/directives/opt_gfarad` (KnownDiff, known-diff)

Known difference: LTspice limits capacitor leakage gfarad*C to gmin; we apply gfarad*C unlimited

- op `V(a)`: error 1.000e0 > limit 1.0e-3. ours 0.000999999000001+0i vs LTspice 999.000999000999+0i
- op `I(C1)`: error 4.997e2 > limit 1.0e-3. ours 0.000000999999000001+0i vs LTspice 0.000000000999000999000999+0i
- op `I(R1)`: error 9.990e-1 > limit 1.0e-3. ours 0.000000000000999999000001+0i vs LTspice 0.000000999000999000999+0i

### `coverage/directives/opt_gfarad_gmin` (KnownDiff, known-diff)

Known difference: LTspice limits capacitor leakage gfarad*C to gmin; we apply gfarad*C unlimited

- op `V(a)`: error 1.000e0 > limit 1.0e-3. ours 0.000999999000001+0i vs LTspice 499.99999999999994+0i
- op `I(C1)`: error 9.980e-1 > limit 1.0e-3. ours 0.000000999999000001+0i vs LTspice 0.0000005+0i
- op `I(R1)`: error 9.980e-1 > limit 1.0e-3. ours 0.000000000000999999000001+0i vs LTspice 0.0000005+0i

### `coverage/directives/opt_gfloat_default` (KnownDiff, known-diff)

Known difference: gfloat (1e-12 to ground on nodes with no DC path) is not added

- op `V(c)`: error 5.000e8 > limit 1.0e-3. ours 1.0000000039958028+0i vs LTspice 0.0000000009999999990000001+0i
- op `V(d)`: error 5.000e8 > limit 1.0e-3. ours 1.0000000039958028+0i vs LTspice 0.0000000009999999980000002+0i

### `coverage/directives/opt_gfloat_isrc` (KnownDiff, known-diff)

Known difference: gfloat (1e-12 to ground on nodes with no DC path) is not added

- op `V(a)`: error 1.000e0 > limit 1.0e-3. ours 1000000+0i vs LTspice 500000+0i
- op `I(C1)`: error 9.980e-1 > limit 1.0e-3. ours 0.000001+0i vs LTspice 0.0000005+0i

### `coverage/directives/opt_gfloat_value` (KnownDiff, known-diff)

Known difference: LTspice limits gfloat to gmin (gfloat=1e-9 acts as 1e-12); we apply 1e-9

- op `V(a)`: error 9.990e-1 > limit 1.0e-3. ours 999.9999999999999+0i vs LTspice 999999.999999+0i
- op `I(C1)`: error 1.000e3 > limit 1.0e-3. ours 0.000001+0i vs LTspice 0.000000000000000000999999999999+0i

### `coverage/directives/opt_thev_induc` (KnownDiff, known-diff)

Known difference: with thev_induc=1 LTspice reports L:flux = 0 for every inductor in .op; we report L*I when Rser>0

- op `L2:flux`: error 1.000e6 > limit 1.0e-3. ours 0.0009999999999950001+0i vs LTspice 0+0i

### `coverage/directives/opt_topologycheck0` (KnownDiff, known-diff)

Known difference: topologycheck=0 with capacitor-only nodes: we produce a singular solution; LTspice solves with capacitor leakage

- op `V(b)`: error 1.000e0 > limit 1.0e-3. ours -0+0i vs LTspice 1+0i
- op `V(c)`: error 2.000e18 > limit 1.0e-3. ours -999999999999999900+0i vs LTspice 0.5+0i
- op `V(d)`: error 2.000e18 > limit 1.0e-3. ours -999999999999999900+0i vs LTspice 0.5+0i
- op `I(C1)`: error 1.000e6 > limit 1.0e-3. ours 0.001+0i vs LTspice 0.00000000000000000000050000000000000005+0i
- op `I(C2)`: error 1.000e6 > limit 1.0e-3. ours -0.001+0i vs LTspice 0.00000000000000000000050000000000000005+0i
- op `I(R1)`: error 1.000e6 > limit 1.0e-3. ours 0.001+0i vs LTspice 0+0i
- op `I(V1)`: error 1.000e6 > limit 1.0e-3. ours -0.001+0i vs LTspice -0.00000000000000000000050000000000000005+0i

### `coverage/directives/step_model` (KnownDiff, known-diff)

Known difference: .step of a model parameter: LTspice names the stepped-OP axis `n` with type `d`; we write `dd(n)` type param

- struct `n`: error inf > limit 0.0e0. op: variable missing
- struct `raw vectors`: error inf > limit 0.0e0. ours [dd(n):param V(a):voltage I(D1):device_current I(I1):device_current] vs LTspice [n:d V(a):voltage I(D1):device_current I(I1):device_current]

### `coverage/directives/subckt_param_scope` (KnownDiff, known-diff)

Known difference: a .param set inside a subckt is not seen by a nested instance of a subckt defined at top level (LTspice: lexical scope, leaf sees v=1); we pass v=5 down

- op `V(n1)`: error 4.000e0 > limit 1.0e-3. ours 10+0i vs LTspice 2+0i

### `coverage/directives/tran_uic` (KnownDiff, known-diff)

Known difference: uic: LTspice's t=0 row holds the V-source value in I(V1); we write 0

- wave `I(V1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.414e-4, max 1.000e0 (scale 1.0000e0, 275 pts)

### `coverage/directives/tran_uic_vsrc` (KnownDiff, known-diff)

Known difference: uic: LTspice's t=0 row holds the V-source value in I(V1); we write 0

- wave `I(V1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.236e-4, max 1.000e0 (scale 2.0000e0, 118 pts)

### `coverage/elements/a_dflop` (KnownDiff, known-diff)

Known difference: A-device Trise ramp lags 0.5-1 ns behind LTspice (ramp starts at a different accepted point)

- wave `V(nq) max`: error 6.186e-2 > limit 5.0e-2. nrms 2.633e-3, max 6.186e-2 (scale 1.0104e0, 401 pts)
- wave `V(q) max`: error 6.186e-2 > limit 5.0e-2. nrms 2.633e-3, max 6.186e-2 (scale 1.0104e0, 401 pts)
- wave `I6(A1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.243e-3, max 1.000e0 (scale 1.6570e-11, 401 pts)
- wave `I7(A1) nrms`: error 2.009e-2 > limit 5.0e-3. nrms 2.009e-2, max 6.928e-2 (scale 1.0000e-12, 401 pts)
- wave `I7(A1) max`: error 6.928e-2 > limit 5.0e-2. nrms 2.009e-2, max 6.928e-2 (scale 1.0000e-12, 401 pts)
- wave `I8(A1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.737e-3, max 1.000e0 (scale 1.6570e-11, 401 pts)

### `coverage/elements/a_gate_timing` (KnownDiff, known-diff)

Known difference: A-device switching lag: LTspice changes a Td/untimed output one accepted point after the threshold crossing and starts Trise ramps from that point; tspice acts at the crossing (timing differs by ~1-6 ns)

- wave `V(o_td) nrms`: error 2.475e-2 > limit 5.0e-3. nrms 2.475e-2, max 1.000e0 (scale 1.0000e0, 1086 pts)
- wave `V(o_td) max`: error 1.000e0 > limit 5.0e-2. nrms 2.475e-2, max 1.000e0 (scale 1.0000e0, 1086 pts)
- wave `I6(A5) max`: error 1.000e0 > limit 5.0e-2. nrms 3.723e-3, max 1.000e0 (scale 3.3090e-11, 1086 pts)
- wave `I7(A2) nrms`: error 2.958e-2 > limit 5.0e-3. nrms 2.958e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I7(A2) max`: error 1.000e0 > limit 5.0e-2. nrms 2.958e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I7(A3) max`: error 6.764e-2 > limit 5.0e-2. nrms 2.881e-3, max 6.764e-2 (scale 1.0000e-12, 1086 pts)
- wave `I8(A2) nrms`: error 2.958e-2 > limit 5.0e-3. nrms 2.958e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I8(A2) max`: error 1.000e0 > limit 5.0e-2. nrms 2.958e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I8(A3) max`: error 6.764e-2 > limit 5.0e-2. nrms 2.881e-3, max 6.764e-2 (scale 1.0000e-12, 1086 pts)
- wave `I8(A5) max`: error 1.000e0 > limit 5.0e-2. nrms 3.723e-3, max 1.000e0 (scale 3.3090e-11, 1086 pts)
- meas `td_fall`: error 1.088e-3 > limit 1.0e-3. ours 0.000005521+0i vs LTspice 0.000005514999999999999+0i
- meas `tr_mid`: error 4.267e-3 > limit 1.0e-3. ours 0.0000015085351946510804+0i vs LTspice 0.0000015150046005589802+0i

### `coverage/elements/a_misc_digital` (KnownDiff, known-diff)

Known difference: A-device switching lag: COUNTER/SCHMITT outputs change one accepted point later in LTspice

- wave `V(p1) nrms`: error 7.071e-2 > limit 5.0e-3. nrms 7.071e-2, max 1.000e0 (scale 1.0000e0, 1019 pts)
- wave `V(p1) max`: error 1.000e0 > limit 5.0e-2. nrms 7.071e-2, max 1.000e0 (scale 1.0000e0, 1019 pts)
- wave `V(p2) nrms`: error 7.071e-2 > limit 5.0e-3. nrms 7.071e-2, max 1.000e0 (scale 1.0000e0, 1019 pts)
- wave `V(p2) max`: error 1.000e0 > limit 5.0e-2. nrms 7.071e-2, max 1.000e0 (scale 1.0000e0, 1019 pts)

### `coverage/elements/b_ic_ddt` (KnownDiff, known-diff)

Known difference: B-source ic= is ignored: LTspice starts ddt() at the ic value (V(d)=0.25 for the first steps)

- wave `V(d) max`: error 2.500e-1 > limit 5.0e-2. nrms 4.273e-4, max 2.500e-1 (scale 1.0000e0, 318 pts)
- wave `I(B1) max`: error 2.500e-1 > limit 5.0e-2. nrms 4.273e-4, max 2.500e-1 (scale 1.0000e-3, 318 pts)
- wave `I(R1) max`: error 2.500e-1 > limit 5.0e-2. nrms 4.273e-4, max 2.500e-1 (scale 1.0000e-3, 318 pts)

### `coverage/elements/c_floating_isrc` (KnownDiff, known-diff)

Known difference: LTspice reports ERROR Node a is floating and connected to current source, then adds 1e12 ohm to ground (V(a)=500 V, half the current); tspice gives 1000 V

- op `V(a)`: error 1.000e0 > limit 1.0e-3. ours 1000.0000000000001+0i vs LTspice 500.00000000000006+0i
- op `I(C1)`: error 3.333e-1 > limit 1.0e-3. ours 0.000000001+0i vs LTspice 0.0000000005+0i

### `coverage/elements/c_lser_rlshunt` (KnownDiff, known-diff)

Known difference: capacitor Lser and RLshunt are ignored by tspice-sim; LTspice also adds Cpar=C*1e-6 when Lser is given (log: Increased Cpar)

- wave `V(b) nrms`: error 2.729e-1 > limit 5.0e-3. nrms 2.729e-1, max 5.502e-1 (scale 9.9803e-1, 5 pts)
- wave `V(b) max`: error 5.502e-1 > limit 5.0e-2. nrms 2.729e-1, max 5.502e-1 (scale 9.9803e-1, 5 pts)
- wave `V(c) nrms`: error 1.321e-1 > limit 5.0e-3. nrms 1.321e-1, max 2.172e-1 (scale 9.9803e-1, 5 pts)
- wave `V(c) max`: error 2.172e-1 > limit 5.0e-2. nrms 1.321e-1, max 2.172e-1 (scale 9.9803e-1, 5 pts)
- wave `I(C1) nrms`: error 2.723e-1 > limit 5.0e-3. nrms 2.723e-1, max 5.491e-1 (scale 1.0000e-1, 5 pts)
- wave `I(C1) max`: error 5.491e-1 > limit 5.0e-2. nrms 2.723e-1, max 5.491e-1 (scale 1.0000e-1, 5 pts)
- wave `I(C2) nrms`: error 1.426e-1 > limit 5.0e-3. nrms 1.426e-1, max 2.346e-1 (scale 9.2399e-2, 5 pts)
- wave `I(C2) max`: error 2.346e-1 > limit 5.0e-2. nrms 1.426e-1, max 2.346e-1 (scale 9.2399e-2, 5 pts)
- wave `I(R0) nrms`: error 2.723e-1 > limit 5.0e-3. nrms 2.723e-1, max 5.491e-1 (scale 1.0000e-1, 5 pts)
- wave `I(R0) max`: error 5.491e-1 > limit 5.0e-2. nrms 2.723e-1, max 5.491e-1 (scale 1.0000e-1, 5 pts)
- wave `I(R1) nrms`: error 1.426e-1 > limit 5.0e-3. nrms 1.426e-1, max 2.346e-1 (scale 9.2399e-2, 5 pts)
- wave `I(R1) max`: error 2.346e-1 > limit 5.0e-2. nrms 1.426e-1, max 2.346e-1 (scale 9.2399e-2, 5 pts)

### `coverage/elements/c_q_m` (KnownDiff, known-diff)

Known difference: m= on a Q= capacitor is ignored by tspice (LTspice scales the charge by m)

- wave `V(c) nrms`: error 4.343e-2 > limit 5.0e-3. nrms 4.343e-2, max 6.271e-2 (scale 1.9843e0, 419 pts)
- wave `V(c) max`: error 6.271e-2 > limit 5.0e-2. nrms 4.343e-2, max 6.271e-2 (scale 1.9843e0, 419 pts)
- wave `I(C2) nrms`: error 3.456e-1 > limit 5.0e-3. nrms 3.456e-1, max 4.990e-1 (scale 2.4937e-4, 419 pts)
- wave `I(C2) max`: error 4.990e-1 > limit 5.0e-2. nrms 3.456e-1, max 4.990e-1 (scale 2.4937e-4, 419 pts)
- wave `I(R2) nrms`: error 3.456e-1 > limit 5.0e-3. nrms 3.456e-1, max 4.990e-1 (scale 2.4937e-4, 419 pts)
- wave `I(R2) max`: error 4.990e-1 > limit 5.0e-2. nrms 3.456e-1, max 4.990e-1 (scale 2.4937e-4, 419 pts)
- wave `I(V1) nrms`: error 2.300e-1 > limit 5.0e-3. nrms 2.300e-1, max 3.322e-1 (scale 3.7464e-4, 419 pts)
- wave `I(V1) max`: error 3.322e-1 > limit 5.0e-2. nrms 2.300e-1, max 3.322e-1 (scale 3.7464e-4, 419 pts)
- meas `cmax`: error 5.875e-3 > limit 1.0e-3. ours 1.9959126471154818+0i vs LTspice 1.9842549224846673+0i

### `coverage/elements/d_series_n` (KnownDiff, known-diff)

Known difference: diode instance n= (series count) is ignored by tspice

- op `V(d)`: error 6.667e-1 > limit 1.0e-3. ours 0.7866426108953278+0i vs LTspice 2.359927698645854+0i
- op `V(g)`: error 5.000e-1 > limit 1.0e-3. ours 0.7432398823969754+0i vs LTspice 1.4864796845135808+0i

### `coverage/elements/i_resistive` (KnownDiff, known-diff)

Known difference: I source R= form: tspice gives zero current, LTspice a 500 ohm resistor

- op `I(I2)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 0.002+0i
- op `I(V2)`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice -0.002+0i

### `coverage/elements/j_mult` (KnownDiff, known-diff)

Known difference: JFET m= does not scale the gate-junction gmin leakage in tspice (Ig 6.4e-12 vs 1.9e-11 A)

- op `I(VG)`: error 1.252e-2 > limit 1.0e-3. ours 0.000000000006437799911498808+0i vs LTspice 0.000000000019193399734181677+0i
- op `Ig(J1)`: error 1.252e-2 > limit 1.0e-3. ours -0.000000000006437799911498808+0i vs LTspice -0.000000000019193399734181673+0i

### `coverage/elements/l_flux_rpar` (KnownDiff, known-diff)

Known difference: Rpar on a Flux= inductor is ignored by tspice

- wave `V(b) nrms`: error 1.791e1 > limit 5.0e-3. nrms 1.791e1, max 3.060e1 (scale 2.0537e0, 418 pts)
- wave `V(b) max`: error 3.060e1 > limit 5.0e-2. nrms 1.791e1, max 3.060e1 (scale 2.0537e0, 418 pts)
- wave `L2:flux nrms`: error 9.474e0 > limit 5.0e-3. nrms 9.474e0, max 1.302e1 (scale 6.0622e-5, 418 pts)
- wave `L2:flux max`: error 1.302e1 > limit 5.0e-2. nrms 9.474e0, max 1.302e1 (scale 6.0622e-5, 418 pts)
- meas `bmax`: error 3.124e1 > limit 1.0e-3. ours 62.84316787417069+0i vs LTspice 1.9493218900002471+0i

### `coverage/elements/l_tc_temp` (KnownDiff, known-diff)

Known difference: inductor tc1/tc2 (with temp=) are ignored by tspice

- op `V(b)`: error 3.629e-1 > limit 1.0e-3. ours 0.28304631065496333+0.45047078397425344i vs LTspice 0.5473114838282176+0.49775204334897405i
- op `I(L1)`: error 3.990e-1 > limit 1.0e-3. ours 0.007169536893450366-0.004504707839742534i vs LTspice 0.004526885161717823-0.00497752043348974i
- op `I(R1)`: error 3.990e-1 > limit 1.0e-3. ours 0.007169536893450366-0.004504707839742534i vs LTspice 0.004526885161717823-0.004977520433489741i
- op `I(V1)`: error 1.783e-1 > limit 1.0e-3. ours -0.014339073786900735+0.009009415679485069i vs LTspice -0.01169642205516819+0.009482228273232276i
- meas `vb`: error 2.809e-1 > limit 1.0e-3. ours 0.5320142302511884+0i vs LTspice 0.73980197146826+0i

### `coverage/elements/m_mult` (KnownDiff, known-diff)

Known difference: MOSFET m= does not scale the bulk-junction gmin leakage in tspice (Ib 3e-12 vs 9e-12 A)

- op `Ib(M2)`: error 5.993e-3 > limit 1.0e-3. ours -0.0000000000030720363261815073+0i vs LTspice -0.000000000009119896338907243+0i

### `coverage/elements/s_switch` (KnownDiff, known-diff)

Known difference: hysteretic S switch: tspice places a time point exactly on the Vt-Vh threshold and switches one point (0.5 ns) later; LTspice lands 8 ps past it and switches there (falling edge 7 ns apart after interpolation)

- wave `V(o1) nrms`: error 1.874e-2 > limit 5.0e-3. nrms 1.874e-2, max 9.824e-1 (scale 9.9900e-1, 424 pts)
- edge `V(o1)`: error 3.498e-4 > limit 1.0e-4. 2 edges vs LTspice 2 at level 0.5000000004990021; max dt 3.498e-4, mean 1.755e-4 of span
- wave `I(R1) nrms`: error 1.874e-2 > limit 5.0e-3. nrms 1.874e-2, max 9.824e-1 (scale 9.9900e-4, 424 pts)
- edge `I(R1)`: error 3.498e-4 > limit 1.0e-4. 2 edges vs LTspice 2 at level 0.000500000000499002; max dt 3.498e-4, mean 1.755e-4 of span
- wave `I(S1) nrms`: error 1.874e-2 > limit 5.0e-3. nrms 1.874e-2, max 9.824e-1 (scale 9.9900e-4, 424 pts)
- edge `I(S1)`: error 3.498e-4 > limit 1.0e-4. 2 edges vs LTspice 2 at level -0.0005000000004989289; max dt 3.498e-4, mean 1.755e-4 of span
- wave `I(V2) nrms`: error 6.262e-3 > limit 5.0e-3. nrms 6.262e-3, max 3.283e-1 (scale 2.9891e-3, 424 pts)
- edge `I(V2)`: error 6.567e-4 > limit 1.0e-4. 2 edges vs LTspice 2 at level -0.0020000000019868053; max dt 6.567e-4, mean 3.337e-4 of span

### `coverage/elements/uic_vsrc_current` (KnownDiff, known-diff)

Known difference: with uic LTspice reports I(V1) at t=0 as the source voltage (3); tspice reports 0

- meas `i0`: error 1.000e0 > limit 1.0e-3. ours 0+0i vs LTspice 3+0i

### `coverage/elements/v_exp_defaults` (KnownDiff, known-diff)

Known difference: EXP with omitted Td2/Tau2: LTspice uses tiny defaults (fit: about 40 ps each with .tran 0 20u 0 40n), so V jumps to 5 V and decays back to 2 V; tspice never starts the second exponential

- wave `V(b) nrms`: error 6.001e-1 > limit 5.0e-3. nrms 6.001e-1, max 6.001e-1 (scale 4.9995e0, 589 pts)
- wave `V(b) max`: error 6.001e-1 > limit 5.0e-2. nrms 6.001e-1, max 6.001e-1 (scale 4.9995e0, 589 pts)
- wave `I(R2) nrms`: error 6.001e-1 > limit 5.0e-3. nrms 6.001e-1, max 6.001e-1 (scale 4.9995e-3, 589 pts)
- wave `I(R2) max`: error 6.001e-1 > limit 5.0e-2. nrms 6.001e-1, max 6.001e-1 (scale 4.9995e-3, 589 pts)
- wave `I(V2) nrms`: error 6.001e-1 > limit 5.0e-3. nrms 6.001e-1, max 6.001e-1 (scale 4.9995e-3, 589 pts)
- wave `I(V2) max`: error 6.001e-1 > limit 5.0e-2. nrms 6.001e-1, max 6.001e-1 (scale 4.9995e-3, 589 pts)
- meas `b1`: error 1.075e0 > limit 1.0e-3. ours -0.2091935054671009+0i vs LTspice 2.7907927000849098+0i
- meas `b2`: error 6.001e-1 > limit 1.0e-3. ours 1.9990001858778808+0i vs LTspice 4.999000166575114+0i

### `coverage/elements/v_pulse_halfsine` (KnownDiff, known-diff)

Known difference: PULSE halfsine flag is ignored by tspice (linear edges)

- wave `V(a) nrms`: error 4.619e-2 > limit 5.0e-3. nrms 4.619e-2, max 1.052e-1 (scale 1.0000e0, 818 pts)
- wave `V(a) max`: error 1.052e-1 > limit 5.0e-2. nrms 4.619e-2, max 1.052e-1 (scale 1.0000e0, 818 pts)
- wave `I(R1) nrms`: error 4.619e-2 > limit 5.0e-3. nrms 4.619e-2, max 1.052e-1 (scale 1.0000e-3, 818 pts)
- wave `I(R1) max`: error 1.052e-1 > limit 5.0e-2. nrms 4.619e-2, max 1.052e-1 (scale 1.0000e-3, 818 pts)
- wave `I(V1) nrms`: error 4.619e-2 > limit 5.0e-3. nrms 4.619e-2, max 1.052e-1 (scale 1.0000e-3, 818 pts)
- wave `I(V1) max`: error 1.052e-1 > limit 5.0e-2. nrms 4.619e-2, max 1.052e-1 (scale 1.0000e-3, 818 pts)
- meas `a1`: error 7.067e-1 > limit 1.0e-3. ours 0.25000000000000017+0i vs LTspice 0.14648412355709228+0i

### `coverage/elements/v_pulse_overlap` (KnownDiff, known-diff)

Known difference: PULSE with Trise+Ton+Tfall > Tperiod: LTspice stretches the period to Trise+Ton+Tfall; tspice restarts at Tperiod and cuts the fall

- wave `V(a) nrms`: error 4.253e-1 > limit 5.0e-3. nrms 4.253e-1, max 1.000e0 (scale 1.0000e0, 418 pts)
- wave `V(a) max`: error 1.000e0 > limit 5.0e-2. nrms 4.253e-1, max 1.000e0 (scale 1.0000e0, 418 pts)
- wave `I(R1) nrms`: error 4.253e-1 > limit 5.0e-3. nrms 4.253e-1, max 1.000e0 (scale 1.0000e-3, 418 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 4.253e-1, max 1.000e0 (scale 1.0000e-3, 418 pts)
- wave `I(V1) nrms`: error 4.253e-1 > limit 5.0e-3. nrms 4.253e-1, max 1.000e0 (scale 1.0000e-3, 418 pts)
- wave `I(V1) max`: error 1.000e0 > limit 5.0e-2. nrms 4.253e-1, max 1.000e0 (scale 1.0000e-3, 418 pts)
- meas `a3`: error 2.500e-1 > limit 1.0e-3. ours 0.7499999999999997+0i vs LTspice 1+0i

### `coverage/elements/v_rser_cpar_tran` (KnownDiff, known-diff)

Known difference: I(V1) with Cpar: LTspice reports the terminal current (Cpar included), tspice only the Rser branch

- wave `I(V1) nrms`: error 6.383e-1 > limit 5.0e-3. nrms 6.383e-1, max 2.035e0 (scale 4.9085e-3, 1025 pts)
- wave `I(V1) max`: error 2.035e0 > limit 5.0e-2. nrms 6.383e-1, max 2.035e0 (scale 4.9085e-3, 1025 pts)

### `coverage/elements/v_trigger` (KnownDiff, known-diff)

Known difference: time grid after a Trigger restart differs; values agree at common points, linear interpolation between them does not

- wave `V(a) nrms`: error 3.750e-2 > limit 5.0e-3. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e0, 446 pts)
- wave `V(a) max`: error 7.500e-1 > limit 5.0e-2. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e0, 446 pts)
- wave `V(b) nrms`: error 3.750e-2 > limit 5.0e-3. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e0, 446 pts)
- wave `V(b) max`: error 7.500e-1 > limit 5.0e-2. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e0, 446 pts)
- wave `I(R1) nrms`: error 3.750e-2 > limit 5.0e-3. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(R1) max`: error 7.500e-1 > limit 5.0e-2. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(R2) nrms`: error 3.750e-2 > limit 5.0e-3. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(R2) max`: error 7.500e-1 > limit 5.0e-2. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(V1) nrms`: error 3.750e-2 > limit 5.0e-3. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(V1) max`: error 7.500e-1 > limit 5.0e-2. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(V2) nrms`: error 3.750e-2 > limit 5.0e-3. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)
- wave `I(V2) max`: error 7.500e-1 > limit 5.0e-2. nrms 3.750e-2, max 7.500e-1 (scale 1.0000e-3, 446 pts)

### `coverage/elements/y_txl` (KnownDiff, known-diff)

Known difference: TXL lossy line: V(out) differs by 0.7% (meas v1 -1.4247e-3 vs -1.4345e-3 V)

- meas `v1`: error 6.872e-3 > limit 1.0e-3. ours -0.001424670097198236+0i vs LTspice -0.0014345278600518534+0i

### `coverage/elements/z_mesfet_m` (KnownDiff, known-diff)

Known difference: MESFET m= does not scale the gate-junction gmin leakage in tspice (Ig 4e-12 vs 1.3e-11 A)

- op `I(VG)`: error 8.262e-3 > limit 1.0e-3. ours 0.0000000000042433400053285186+0i vs LTspice 0.000000000012610020015956738+0i
- op `Ig(Z3)`: error 8.262e-3 > limit 1.0e-3. ours -0.0000000000042433400053285186+0i vs LTspice -0.00000000001261002001595674+0i

### `coverage/models/b3soi/b3soi_dcauto11` (KnownDiff, known-diff)

Known difference: unsupported: B3SOI (level 9) not implemented

- wave `run 1 I(Vd) nrms`: error 5.728e-1 > limit 5.0e-3. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)
- wave `run 1 I(Vd) max`: error 1.000e0 > limit 5.0e-2. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)

### `coverage/models/bjt/bjt_ac2` (KnownDiff, known-diff)

Known difference: wrong-result: xcjc2=0 (Mxcjc20) AC currents differ up to 75% at high f; split of Cjc between internal/external base differs

- wave `V(cxcjc20) nrms`: error 2.400e-1 > limit 5.0e-3. nrms 2.400e-1, max 5.731e-1 (scale 1.3897e1, 19 pts)
- wave `V(cxcjc20) max`: error 5.731e-1 > limit 5.0e-2. nrms 2.400e-1, max 5.731e-1 (scale 1.3897e1, 19 pts)
- wave `I(Rcxcjc20) nrms`: error 2.400e-1 > limit 5.0e-3. nrms 2.400e-1, max 5.731e-1 (scale 1.3897e-2, 19 pts)
- wave `I(Rcxcjc20) max`: error 5.731e-1 > limit 5.0e-2. nrms 2.400e-1, max 5.731e-1 (scale 1.3897e-2, 19 pts)
- wave `I(Vb) nrms`: error 6.215e-2 > limit 5.0e-3. nrms 6.215e-2, max 1.212e-1 (scale 9.2867e-2, 19 pts)
- wave `I(Vb) max`: error 1.212e-1 > limit 5.0e-2. nrms 6.215e-2, max 1.212e-1 (scale 9.2867e-2, 19 pts)
- wave `I(Vcc) nrms`: error 1.819e-2 > limit 5.0e-3. nrms 1.819e-2, max 4.343e-2 (scale 1.8339e-1, 19 pts)
- wave `Ib(Qxcjc20) nrms`: error 3.840e-1 > limit 5.0e-3. nrms 3.840e-1, max 7.488e-1 (scale 1.5029e-2, 19 pts)
- wave `Ib(Qxcjc20) max`: error 7.488e-1 > limit 5.0e-2. nrms 3.840e-1, max 7.488e-1 (scale 1.5029e-2, 19 pts)
- wave `Ic(Qxcjc20) nrms`: error 2.400e-1 > limit 5.0e-3. nrms 2.400e-1, max 5.731e-1 (scale 1.3897e-2, 19 pts)
- wave `Ic(Qxcjc20) max`: error 5.731e-1 > limit 5.0e-2. nrms 2.400e-1, max 5.731e-1 (scale 1.3897e-2, 19 pts)
- wave `Ie(Qxcjc20) nrms`: error 4.515e-1 > limit 5.0e-3. nrms 4.515e-1, max 7.483e-1 (scale 1.4036e-2, 19 pts)

### `coverage/models/bjt/bjt_ac3` (KnownDiff, known-diff)

Known difference: wrong-result: xcjs<1 with subs=-1 (Mxcjs0/1) substrate cap split differs; Is/Ic at 1-10 GHz off

- wave `V(cxcjs0) nrms`: error 3.895e-1 > limit 5.0e-3. nrms 3.895e-1, max 9.872e-1 (scale 1.4287e1, 19 pts)
- wave `V(cxcjs0) max`: error 9.872e-1 > limit 5.0e-2. nrms 3.895e-1, max 9.872e-1 (scale 1.4287e1, 19 pts)
- wave `V(cxcjs1) nrms`: error 1.244e-1 > limit 5.0e-3. nrms 1.244e-1, max 3.328e-1 (scale 1.4287e1, 19 pts)
- wave `V(cxcjs1) max`: error 3.328e-1 > limit 5.0e-2. nrms 1.244e-1, max 3.328e-1 (scale 1.4287e1, 19 pts)
- wave `I(Rcxcjs0) nrms`: error 3.895e-1 > limit 5.0e-3. nrms 3.895e-1, max 9.872e-1 (scale 1.4287e-2, 19 pts)
- wave `I(Rcxcjs0) max`: error 9.872e-1 > limit 5.0e-2. nrms 3.895e-1, max 9.872e-1 (scale 1.4287e-2, 19 pts)
- wave `I(Rcxcjs1) nrms`: error 1.244e-1 > limit 5.0e-3. nrms 1.244e-1, max 3.328e-1 (scale 1.4287e-2, 19 pts)
- wave `I(Rcxcjs1) max`: error 3.328e-1 > limit 5.0e-2. nrms 1.244e-1, max 3.328e-1 (scale 1.4287e-2, 19 pts)
- wave `I(Vb) nrms`: error 9.204e-2 > limit 5.0e-3. nrms 9.204e-2, max 2.155e-1 (scale 5.1261e-2, 19 pts)
- wave `I(Vb) max`: error 2.155e-1 > limit 5.0e-2. nrms 9.204e-2, max 2.155e-1 (scale 5.1261e-2, 19 pts)
- wave `I(Vcc) nrms`: error 1.915e-2 > limit 5.0e-3. nrms 1.915e-2, max 4.482e-2 (scale 3.5717e-1, 19 pts)
- wave `Ib(Qxcjs0) nrms`: error 2.688e1 > limit 5.0e-3. nrms 2.688e1, max 6.811e1 (scale 1.4287e-4, 19 pts)

### `coverage/models/bjt/bjt_dc10` (KnownDiff, known-diff)

Known difference: unsupported: p_tikf2/p_vaf/p_xtb/p_xti parasitic substrate PNP not modelled

- wave `run 1 I(Vb) nrms`: error 4.568e-1 > limit 5.0e-3. nrms 4.568e-1, max 8.617e-1 (scale 2.3938e-1, 11 pts)
- wave `run 1 I(Vb) max`: error 8.617e-1 > limit 5.0e-2. nrms 4.568e-1, max 8.617e-1 (scale 2.3938e-1, 11 pts)
- wave `run 1 I(Vc) nrms`: error 3.762e-2 > limit 5.0e-3. nrms 3.762e-2, max 6.327e-2 (scale 4.3704e-1, 11 pts)
- wave `run 1 I(Vc) max`: error 6.327e-2 > limit 5.0e-2. nrms 3.762e-2, max 6.327e-2 (scale 4.3704e-1, 11 pts)
- wave `run 1 Ib(Qptikf20) nrms`: error 4.863e-1 > limit 5.0e-3. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qptikf20) max`: error 9.174e-1 > limit 5.0e-2. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qptikf21) nrms`: error 4.863e-1 > limit 5.0e-3. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qptikf21) max`: error 9.174e-1 > limit 5.0e-2. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qptikf22) nrms`: error 4.863e-1 > limit 5.0e-3. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qptikf22) max`: error 9.174e-1 > limit 5.0e-2. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qpvaf0) nrms`: error 4.560e-1 > limit 5.0e-3. nrms 4.560e-1, max 8.598e-1 (scale 1.8402e-2, 11 pts)
- wave `run 1 Ib(Qpvaf0) max`: error 8.598e-1 > limit 5.0e-2. nrms 4.560e-1, max 8.598e-1 (scale 1.8402e-2, 11 pts)

### `coverage/models/bjt/bjt_dc7` (KnownDiff, known-diff)

Known difference: unsupported: bvcbo/nbvcbo collector-base breakdown not modelled (Vcb>bvcbo gives 0.3 A in LTspice, uA here)

- wave `run 3 I(Vb) nrms`: error 3.405e-1 > limit 5.0e-3. nrms 3.405e-1, max 5.838e-1 (scale 3.7419e-2, 11 pts)
- wave `run 3 I(Vb) max`: error 5.838e-1 > limit 5.0e-2. nrms 3.405e-1, max 5.838e-1 (scale 3.7419e-2, 11 pts)
- wave `run 3 I(Vc) nrms`: error 1.261e-1 > limit 5.0e-3. nrms 1.261e-1, max 2.535e-1 (scale 5.8750e0, 11 pts)
- wave `run 3 I(Vc) max`: error 2.535e-1 > limit 5.0e-2. nrms 1.261e-1, max 2.535e-1 (scale 5.8750e0, 11 pts)
- wave `run 3 Ib(Qbvcbo0) nrms`: error 3.359e-1 > limit 5.0e-3. nrms 3.359e-1, max 7.816e-1 (scale 8.5551e-3, 11 pts)
- wave `run 3 Ib(Qbvcbo0) max`: error 7.816e-1 > limit 5.0e-2. nrms 3.359e-1, max 7.816e-1 (scale 8.5551e-3, 11 pts)
- wave `run 3 Ib(Qbvcbo1) nrms`: error 4.173e-1 > limit 5.0e-3. nrms 4.173e-1, max 7.687e-1 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ib(Qbvcbo1) max`: error 7.687e-1 > limit 5.0e-2. nrms 4.173e-1, max 7.687e-1 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ib(Qnbvcbo0) nrms`: error 4.073e-1 > limit 5.0e-3. nrms 4.073e-1, max 8.335e-1 (scale 1.1846e-2, 11 pts)
- wave `run 3 Ib(Qnbvcbo0) max`: error 8.335e-1 > limit 5.0e-2. nrms 4.073e-1, max 8.335e-1 (scale 1.1846e-2, 11 pts)
- wave `run 3 Ib(Qnbvcbo1) nrms`: error 4.173e-1 > limit 5.0e-3. nrms 4.173e-1, max 7.687e-1 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ib(Qnbvcbo1) max`: error 7.687e-1 > limit 5.0e-2. nrms 4.173e-1, max 7.687e-1 (scale 7.5040e-3, 11 pts)

### `coverage/models/bjt/bjt_dc8` (KnownDiff, known-diff)

Known difference: unsupported: p_renode (parasitic substrate PNP options) ignored; substrate current Is(Q) is 19 mA in LTspice, 0 here

- wave `run 1 I(Vb) nrms`: error 1.009e-1 > limit 5.0e-3. nrms 1.009e-1, max 1.864e-1 (scale 1.6302e-1, 11 pts)
- wave `run 1 I(Vb) max`: error 1.864e-1 > limit 5.0e-2. nrms 1.009e-1, max 1.864e-1 (scale 1.6302e-1, 11 pts)
- wave `run 1 I(Vc) nrms`: error 1.491e-1 > limit 5.0e-3. nrms 1.491e-1, max 2.112e-1 (scale 2.8836e-1, 11 pts)
- wave `run 1 I(Vc) max`: error 2.112e-1 > limit 5.0e-2. nrms 1.491e-1, max 2.112e-1 (scale 2.8836e-1, 11 pts)
- wave `run 1 Ib(Qprenode0) nrms`: error 5.248e-1 > limit 5.0e-3. nrms 5.248e-1, max 9.863e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qprenode0) max`: error 9.863e-1 > limit 5.0e-2. nrms 5.248e-1, max 9.863e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qprenode1) nrms`: error 3.092e-1 > limit 5.0e-3. nrms 3.092e-1, max 4.828e-1 (scale 2.5646e-2, 11 pts)
- wave `run 1 Ib(Qprenode1) max`: error 4.828e-1 > limit 5.0e-2. nrms 3.092e-1, max 4.828e-1 (scale 2.5646e-2, 11 pts)
- wave `run 1 Ib(Qprenode2) nrms`: error 3.092e-1 > limit 5.0e-3. nrms 3.092e-1, max 4.828e-1 (scale 2.5646e-2, 11 pts)
- wave `run 1 Ib(Qprenode2) max`: error 4.828e-1 > limit 5.0e-2. nrms 3.092e-1, max 4.828e-1 (scale 2.5646e-2, 11 pts)
- wave `run 1 Ic(Qprenode0) nrms`: error 4.184e-1 > limit 5.0e-3. nrms 4.184e-1, max 5.926e-1 (scale 3.4209e-2, 11 pts)
- wave `run 1 Ic(Qprenode0) max`: error 5.926e-1 > limit 5.0e-2. nrms 4.184e-1, max 5.926e-1 (scale 3.4209e-2, 11 pts)

### `coverage/models/bjt/bjt_dc9` (KnownDiff, known-diff)

Known difference: unsupported: p_bf/p_eg/p_ikf/p_is/p_isc/p_nc/p_nf/p_tikf1 parasitic substrate PNP not modelled

- wave `run 1 I(Vb) nrms`: error 4.422e-1 > limit 5.0e-3. nrms 4.422e-1, max 8.416e-1 (scale 4.7267e-1, 11 pts)
- wave `run 1 I(Vb) max`: error 8.416e-1 > limit 5.0e-2. nrms 4.422e-1, max 8.416e-1 (scale 4.7267e-1, 11 pts)
- wave `run 1 I(Vc) nrms`: error 3.941e-2 > limit 5.0e-3. nrms 3.941e-2, max 6.580e-2 (scale 8.5763e-1, 11 pts)
- wave `run 1 I(Vc) max`: error 6.580e-2 > limit 5.0e-2. nrms 3.941e-2, max 6.580e-2 (scale 8.5763e-1, 11 pts)
- wave `run 1 Ib(Qpbf0) nrms`: error 3.714e-1 > limit 5.0e-3. nrms 3.714e-1, max 6.559e-1 (scale 3.7981e-2, 11 pts)
- wave `run 1 Ib(Qpbf0) max`: error 6.559e-1 > limit 5.0e-2. nrms 3.714e-1, max 6.559e-1 (scale 3.7981e-2, 11 pts)
- wave `run 1 Ib(Qpbf1) nrms`: error 4.218e-1 > limit 5.0e-3. nrms 4.218e-1, max 7.978e-1 (scale 2.0852e-2, 11 pts)
- wave `run 1 Ib(Qpbf1) max`: error 7.978e-1 > limit 5.0e-2. nrms 4.218e-1, max 7.978e-1 (scale 2.0852e-2, 11 pts)
- wave `run 1 Ib(Qpbf2) nrms`: error 4.863e-1 > limit 5.0e-3. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qpbf2) max`: error 9.174e-1 > limit 5.0e-2. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qpeg0) nrms`: error 4.863e-1 > limit 5.0e-3. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)
- wave `run 1 Ib(Qpeg0) max`: error 9.174e-1 > limit 5.0e-2. nrms 4.863e-1, max 9.174e-1 (scale 1.8888e-2, 11 pts)

### `coverage/models/bjt/bjt_temp5` (KnownDiff, known-diff)

Known difference: unsupported: t_abs and t_rel_gobal model params (device temperature override) are ignored

- wave `run 1 I(Vb) nrms`: error 1.435e-1 > limit 5.0e-3. nrms 1.435e-1, max 2.301e-1 (scale 2.1764e-2, 19 pts)
- wave `run 1 I(Vb) max`: error 2.301e-1 > limit 5.0e-2. nrms 1.435e-1, max 2.301e-1 (scale 2.1764e-2, 19 pts)
- wave `run 2 I(Vb) nrms`: error 1.227e-1 > limit 5.0e-3. nrms 1.227e-1, max 1.913e-1 (scale 2.4227e-2, 19 pts)
- wave `run 2 I(Vb) max`: error 1.913e-1 > limit 5.0e-2. nrms 1.227e-1, max 1.913e-1 (scale 2.4227e-2, 19 pts)
- wave `run 3 I(Vb) nrms`: error 9.724e-2 > limit 5.0e-3. nrms 9.724e-2, max 1.701e-1 (scale 2.8863e-2, 19 pts)
- wave `run 3 I(Vb) max`: error 1.701e-1 > limit 5.0e-2. nrms 9.724e-2, max 1.701e-1 (scale 2.8863e-2, 19 pts)
- wave `run 1 I(Vc) nrms`: error 1.436e-1 > limit 5.0e-3. nrms 1.436e-1, max 2.295e-1 (scale 2.1717e0, 19 pts)
- wave `run 1 I(Vc) max`: error 2.295e-1 > limit 5.0e-2. nrms 1.436e-1, max 2.295e-1 (scale 2.1717e0, 19 pts)
- wave `run 2 I(Vc) nrms`: error 1.235e-1 > limit 5.0e-3. nrms 1.235e-1, max 1.799e-1 (scale 2.3513e0, 19 pts)
- wave `run 2 I(Vc) max`: error 1.799e-1 > limit 5.0e-2. nrms 1.235e-1, max 1.799e-1 (scale 2.3513e0, 19 pts)
- wave `run 3 I(Vc) nrms`: error 9.589e-2 > limit 5.0e-3. nrms 9.589e-2, max 1.317e-1 (scale 2.5480e0, 19 pts)
- wave `run 3 I(Vc) max`: error 1.317e-1 > limit 5.0e-2. nrms 9.589e-2, max 1.317e-1 (scale 2.5480e0, 19 pts)

### `coverage/models/bsim1/bsim1_dcauto1` (KnownDiff, known-diff)

Known difference: unsupported: BSIM1 (level 4) not implemented

- wave `run 1 I(Vb) nrms`: error 3.040e-2 > limit 5.0e-3. nrms 3.040e-2, max 6.081e-2 (scale 9.8671e-10, 4 pts)
- wave `run 1 I(Vb) max`: error 6.081e-2 > limit 5.0e-2. nrms 3.040e-2, max 6.081e-2 (scale 9.8671e-10, 4 pts)
- wave `run 1 I(Vd) nrms`: error 5.728e-1 > limit 5.0e-3. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)
- wave `run 1 I(Vd) max`: error 1.000e0 > limit 5.0e-2. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)

### `coverage/models/bsim2/bsim2_ac` (KnownDiff, known-diff)

Known difference: unsupported: BSIM2 (level 5) not implemented

- wave `I(Vb) nrms`: error 1.720e-1 > limit 5.0e-3. nrms 1.720e-1, max 7.249e-1 (scale 1.4070e-11, 22 pts)
- wave `I(Vb) max`: error 7.249e-1 > limit 5.0e-2. nrms 1.720e-1, max 7.249e-1 (scale 1.4070e-11, 22 pts)

### `coverage/models/bsim3/bsim3_ac3` (KnownDiff, known-diff)

Known difference: unsupported: nqsmod/acnqsmod (and elm which only acts with nqsmod) non-quasi-static AC model; dtoxcv=1n differs 6% at 10 GHz

- wave `V(dacnqsmod1) nrms`: error 3.586e-2 > limit 5.0e-3. nrms 3.586e-2, max 1.312e-1 (scale 1.7856e0, 22 pts)
- wave `V(dacnqsmod1) max`: error 1.312e-1 > limit 5.0e-2. nrms 3.586e-2, max 1.312e-1 (scale 1.7856e0, 22 pts)
- wave `V(dacnqsmod2) nrms`: error 3.586e-2 > limit 5.0e-3. nrms 3.586e-2, max 1.312e-1 (scale 1.7856e0, 22 pts)
- wave `V(dacnqsmod2) max`: error 1.312e-1 > limit 5.0e-2. nrms 3.586e-2, max 1.312e-1 (scale 1.7856e0, 22 pts)
- wave `V(ddtoxcv2) nrms`: error 6.932e-3 > limit 5.0e-3. nrms 6.932e-3, max 2.486e-2 (scale 1.7856e0, 22 pts)
- wave `V(delm0) nrms`: error 2.340e-2 > limit 5.0e-3. nrms 2.340e-2, max 1.025e-1 (scale 1.7856e0, 22 pts)
- wave `V(delm0) max`: error 1.025e-1 > limit 5.0e-2. nrms 2.340e-2, max 1.025e-1 (scale 1.7856e0, 22 pts)
- wave `V(delm1) nrms`: error 1.090e-2 > limit 5.0e-3. nrms 1.090e-2, max 4.823e-2 (scale 1.7856e0, 22 pts)
- wave `V(delm2) nrms`: error 6.418e-3 > limit 5.0e-3. nrms 6.418e-3, max 2.846e-2 (scale 1.7856e0, 22 pts)
- wave `V(dnqsmod1) nrms`: error 1.090e-2 > limit 5.0e-3. nrms 1.090e-2, max 4.823e-2 (scale 1.7856e0, 22 pts)
- wave `V(dnqsmod2) nrms`: error 1.090e-2 > limit 5.0e-3. nrms 1.090e-2, max 4.823e-2 (scale 1.7856e0, 22 pts)
- wave `I(Racnqsmod1) nrms`: error 3.586e-2 > limit 5.0e-3. nrms 3.586e-2, max 1.312e-1 (scale 3.5711e-4, 22 pts)

### `coverage/models/bsim3/bsim3_dc10` (KnownDiff, known-diff)

Known difference: small-diff: instance nrd with rsh=10 (Mipnrd*) drain current 0.9% low in saturation

- wave `run 3 Id(Mipnrd0) nrms`: error 5.047e-3 > limit 5.0e-3. nrms 5.047e-3, max 6.181e-3 (scale 2.2467e-4, 7 pts)
- wave `run 4 Id(Mipnrd0) nrms`: error 6.727e-3 > limit 5.0e-3. nrms 6.727e-3, max 8.100e-3 (scale 6.7952e-4, 7 pts)
- wave `run 5 Id(Mipnrd0) nrms`: error 7.319e-3 > limit 5.0e-3. nrms 7.319e-3, max 8.721e-3 (scale 1.2095e-3, 7 pts)
- wave `run 3 Id(Mipnrd1) nrms`: error 5.045e-3 > limit 5.0e-3. nrms 5.045e-3, max 6.180e-3 (scale 2.2464e-4, 7 pts)
- wave `run 4 Id(Mipnrd1) nrms`: error 6.715e-3 > limit 5.0e-3. nrms 6.715e-3, max 8.098e-3 (scale 6.7937e-4, 7 pts)
- wave `run 5 Id(Mipnrd1) nrms`: error 7.296e-3 > limit 5.0e-3. nrms 7.296e-3, max 8.717e-3 (scale 1.2091e-3, 7 pts)
- wave `run 3 Id(Mipnrd2) nrms`: error 5.025e-3 > limit 5.0e-3. nrms 5.025e-3, max 6.170e-3 (scale 2.2441e-4, 7 pts)
- wave `run 4 Id(Mipnrd2) nrms`: error 6.613e-3 > limit 5.0e-3. nrms 6.613e-3, max 8.075e-3 (scale 6.7799e-4, 7 pts)
- wave `run 5 Id(Mipnrd2) nrms`: error 7.084e-3 > limit 5.0e-3. nrms 7.084e-3, max 8.680e-3 (scale 1.2050e-3, 7 pts)
- wave `run 3 Is(Mipnrd0) nrms`: error 5.047e-3 > limit 5.0e-3. nrms 5.047e-3, max 6.181e-3 (scale 2.2467e-4, 7 pts)
- wave `run 4 Is(Mipnrd0) nrms`: error 6.727e-3 > limit 5.0e-3. nrms 6.727e-3, max 8.100e-3 (scale 6.7952e-4, 7 pts)
- wave `run 5 Is(Mipnrd0) nrms`: error 7.319e-3 > limit 5.0e-3. nrms 7.319e-3, max 8.721e-3 (scale 1.2095e-3, 7 pts)

### `coverage/models/bsim3/bsim3_noise_nlev` (KnownDiff, known-diff)

Known difference: wrong-result: nlev=1 flicker noise 2.16x (sqrt(10)-1 factor) and nlev=3 1/f noise up to 85x off vs LTspice

- wave `run 3 v(M1.id) nrms`: error 2.747e-2 > limit 5.0e-3. nrms 2.747e-2, max 2.747e-2 (scale 1.2022e-8, 26 pts)
- wave `run 2 v(M1.1overf) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.7762e-4, 26 pts)
- wave `run 2 v(M1.1overf) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.7762e-4, 26 pts)
- wave `run 3 v(M1.1overf) nrms`: error 2.757e1 > limit 5.0e-3. nrms 2.757e1, max 8.540e1 (scale 6.5013e-6, 26 pts)
- wave `run 3 v(M1.1overf) max`: error 8.540e1 > limit 5.0e-2. nrms 2.757e1, max 8.540e1 (scale 6.5013e-6, 26 pts)
- wave `run 2 v(M1) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.7762e-4, 26 pts)
- wave `run 2 v(M1) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.7762e-4, 26 pts)
- wave `run 3 v(M1) nrms`: error 2.757e1 > limit 5.0e-3. nrms 2.757e1, max 8.540e1 (scale 6.5013e-6, 26 pts)
- wave `run 3 v(M1) max`: error 8.540e1 > limit 5.0e-2. nrms 2.757e1, max 8.540e1 (scale 6.5013e-6, 26 pts)
- wave `run 2 v(onoise) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.7762e-4, 26 pts)
- wave `run 2 v(onoise) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.7762e-4, 26 pts)
- wave `run 3 v(onoise) nrms`: error 2.757e1 > limit 5.0e-3. nrms 2.757e1, max 8.540e1 (scale 6.5013e-6, 26 pts)

### `coverage/models/bsim4/bsim4_ac4` (KnownDiff, known-diff)

Known difference: unsupported: acnqsmod=1 (AC NQS) not modelled; up to 15% at 10 GHz

- wave `V(dacnqsmod1) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `V(dacnqsmod1) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `V(dacnqsmod2) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `V(dacnqsmod2) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `I(Racnqsmod1) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `I(Racnqsmod1) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `I(Racnqsmod2) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `I(Racnqsmod2) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `Ib(Macnqsmod1) nrms`: error 2.757e-2 > limit 5.0e-3. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)
- wave `Ib(Macnqsmod1) max`: error 1.241e-1 > limit 5.0e-2. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)
- wave `Ib(Macnqsmod2) nrms`: error 2.757e-2 > limit 5.0e-3. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)
- wave `Ib(Macnqsmod2) max`: error 1.241e-1 > limit 5.0e-2. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)

### `coverage/models/bsim4/bsim4_ac5` (KnownDiff, known-diff)

Known difference: unsupported: instance acnqsmod=1 (AC NQS) not modelled; up to 15% at 10 GHz

- wave `V(dipacnqsmod1) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `V(dipacnqsmod1) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `V(dipacnqsmod2) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `V(dipacnqsmod2) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 4.4762e0, 22 pts)
- wave `I(Ripacnqsmod1) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `I(Ripacnqsmod1) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `I(Ripacnqsmod2) nrms`: error 1.882e-2 > limit 5.0e-3. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `I(Ripacnqsmod2) max`: error 7.233e-2 > limit 5.0e-2. nrms 1.882e-2, max 7.233e-2 (scale 8.9524e-4, 22 pts)
- wave `Ib(Mipacnqsmod1) nrms`: error 2.757e-2 > limit 5.0e-3. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)
- wave `Ib(Mipacnqsmod1) max`: error 1.241e-1 > limit 5.0e-2. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)
- wave `Ib(Mipacnqsmod2) nrms`: error 2.757e-2 > limit 5.0e-3. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)
- wave `Ib(Mipacnqsmod2) max`: error 1.241e-1 > limit 5.0e-2. nrms 2.757e-2, max 1.241e-1 (scale 1.0413e-3, 22 pts)

### `coverage/models/bsim4/bsim4_dc12` (KnownDiff, known-diff)

Known difference: small-diff: rsh>0 with nrd/nrs: off-state leakage Is 13% off (pA level)

- wave `run 1 Id(Mrsh1) nrms`: error 6.900e-3 > limit 5.0e-3. nrms 6.900e-3, max 1.825e-2 (scale 3.5121e-12, 7 pts)
- wave `run 1 Id(Mrsh2) nrms`: error 6.899e-3 > limit 5.0e-3. nrms 6.899e-3, max 1.825e-2 (scale 3.5121e-12, 7 pts)
- wave `run 1 Is(Mrsh1) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mrsh1) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mrsh2) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mrsh2) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)

### `coverage/models/bsim4/bsim4_dc13` (KnownDiff, known-diff)

Known difference: small-diff: instance nrd/nrs with rsh=10: off-state leakage Is 13% off (pA level)

- wave `run 1 Id(Mipnrd1) nrms`: error 6.899e-3 > limit 5.0e-3. nrms 6.899e-3, max 1.825e-2 (scale 3.5122e-12, 7 pts)
- wave `run 1 Id(Mipnrd2) nrms`: error 6.899e-3 > limit 5.0e-3. nrms 6.899e-3, max 1.825e-2 (scale 3.5121e-12, 7 pts)
- wave `run 1 Is(Mipnrd1) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mipnrd1) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mipnrd2) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mipnrd2) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)

### `coverage/models/cap/cap_ac3` (KnownDiff, known-diff)

Known difference: unsupported: capacitor instance lser (and rlshunt, which needs lser) ignored in .ac; 4% at 1 MHz with lser=1u

- wave `run 1 I(Ciplser1) nrms`: error 2.309e-2 > limit 5.0e-3. nrms 2.309e-2, max 3.948e-2 (scale 6.5414e-3, 3 pts)
- wave `run 2 I(Ciplser1) nrms`: error 2.309e-2 > limit 5.0e-3. nrms 2.309e-2, max 3.948e-2 (scale 6.5414e-3, 3 pts)
- wave `run 3 I(Ciplser1) nrms`: error 2.309e-2 > limit 5.0e-3. nrms 2.309e-2, max 3.948e-2 (scale 6.5414e-3, 3 pts)
- wave `run 1 I(Ciplser2) nrms`: error 4.160e0 > limit 5.0e-3. nrms 4.160e0, max 6.209e0 (scale 1.0382e-3, 3 pts)
- wave `run 1 I(Ciplser2) max`: error 6.209e0 > limit 5.0e-2. nrms 4.160e0, max 6.209e0 (scale 1.0382e-3, 3 pts)
- wave `run 2 I(Ciplser2) nrms`: error 4.160e0 > limit 5.0e-3. nrms 4.160e0, max 6.209e0 (scale 1.0382e-3, 3 pts)
- wave `run 2 I(Ciplser2) max`: error 6.209e0 > limit 5.0e-2. nrms 4.160e0, max 6.209e0 (scale 1.0382e-3, 3 pts)
- wave `run 3 I(Ciplser2) nrms`: error 4.160e0 > limit 5.0e-3. nrms 4.160e0, max 6.209e0 (scale 1.0382e-3, 3 pts)
- wave `run 3 I(Ciplser2) max`: error 6.209e0 > limit 5.0e-2. nrms 4.160e0, max 6.209e0 (scale 1.0382e-3, 3 pts)
- wave `run 1 I(Ciprlshunt1) nrms`: error 2.304e-2 > limit 5.0e-3. nrms 2.304e-2, max 3.940e-2 (scale 6.5404e-3, 3 pts)
- wave `run 2 I(Ciprlshunt1) nrms`: error 2.304e-2 > limit 5.0e-3. nrms 2.304e-2, max 3.940e-2 (scale 6.5404e-3, 3 pts)
- wave `run 3 I(Ciprlshunt1) nrms`: error 2.304e-2 > limit 5.0e-3. nrms 2.304e-2, max 3.940e-2 (scale 6.5404e-3, 3 pts)

### `coverage/models/cap/cap_ac7` (KnownDiff, known-diff)

Known difference: unsupported: capacitor instance tc= (temperature coefficient) ignored; only the 27 C run matches

- wave `run 1 I(Ciptc0) nrms`: error 4.750e-2 > limit 5.0e-3. nrms 4.750e-2, max 7.181e-2 (scale 5.8622e-3, 3 pts)
- wave `run 1 I(Ciptc0) max`: error 7.181e-2 > limit 5.0e-2. nrms 4.750e-2, max 7.181e-2 (scale 5.8622e-3, 3 pts)
- wave `run 3 I(Ciptc0) nrms`: error 5.904e-2 > limit 5.0e-3. nrms 5.904e-2, max 8.925e-2 (scale 6.8989e-3, 3 pts)
- wave `run 3 I(Ciptc0) max`: error 8.925e-2 > limit 5.0e-2. nrms 5.904e-2, max 8.925e-2 (scale 6.8989e-3, 3 pts)
- wave `run 1 I(Ciptc1) nrms`: error 1.023e-1 > limit 5.0e-3. nrms 1.023e-1, max 1.547e-1 (scale 5.4412e-3, 3 pts)
- wave `run 1 I(Ciptc1) max`: error 1.547e-1 > limit 5.0e-2. nrms 1.023e-1, max 1.547e-1 (scale 5.4412e-3, 3 pts)
- wave `run 3 I(Ciptc1) nrms`: error 1.084e-1 > limit 5.0e-3. nrms 1.084e-1, max 1.639e-1 (scale 7.5147e-3, 3 pts)
- wave `run 3 I(Ciptc1) max`: error 1.639e-1 > limit 5.0e-2. nrms 1.084e-1, max 1.639e-1 (scale 7.5147e-3, 3 pts)
- wave `run 1 I(Ciptc2) nrms`: error 3.332e-1 > limit 5.0e-3. nrms 3.332e-1, max 5.038e-1 (scale 4.1783e-3, 3 pts)
- wave `run 1 I(Ciptc2) max`: error 5.038e-1 > limit 5.0e-2. nrms 3.332e-1, max 5.038e-1 (scale 4.1783e-3, 3 pts)
- wave `run 3 I(Ciptc2) nrms`: error 2.175e-1 > limit 5.0e-3. nrms 2.175e-1, max 3.289e-1 (scale 9.3619e-3, 3 pts)
- wave `run 3 I(Ciptc2) max`: error 3.289e-1 > limit 5.0e-2. nrms 2.175e-1, max 3.289e-1 (scale 9.3619e-3, 3 pts)

### `coverage/models/cap/cap_tran_vc1` (KnownDiff, known-diff)

Known difference: wrong-result: CAP model vc1 (linear voltage coefficient) charge differs; node voltage off by up to 0.76 V

- wave `V(nvc10) nrms`: error 7.373e-2 > limit 5.0e-3. nrms 7.373e-2, max 1.514e-1 (scale 5.0000e0, 1018 pts)
- wave `V(nvc10) max`: error 1.514e-1 > limit 5.0e-2. nrms 7.373e-2, max 1.514e-1 (scale 5.0000e0, 1018 pts)
- wave `V(nvc11) nrms`: error 3.558e-2 > limit 5.0e-3. nrms 3.558e-2, max 7.878e-2 (scale 5.0000e0, 1018 pts)
- wave `V(nvc11) max`: error 7.878e-2 > limit 5.0e-2. nrms 3.558e-2, max 7.878e-2 (scale 5.0000e0, 1018 pts)
- wave `V(nvc12) nrms`: error 1.503e-1 > limit 5.0e-3. nrms 1.503e-1, max 3.107e-1 (scale 5.0021e0, 1018 pts)
- wave `V(nvc12) max`: error 3.107e-1 > limit 5.0e-2. nrms 1.503e-1, max 3.107e-1 (scale 5.0021e0, 1018 pts)

### `coverage/models/cap/cap_tran_vc2` (KnownDiff, known-diff)

Known difference: wrong-result: CAP model vc2 (quadratic voltage coefficient) charge differs; off by up to 0.27 V

- wave `V(nvc20) nrms`: error 3.187e-2 > limit 5.0e-3. nrms 3.187e-2, max 5.379e-2 (scale 5.0000e0, 1018 pts)
- wave `V(nvc20) max`: error 5.379e-2 > limit 5.0e-2. nrms 3.187e-2, max 5.379e-2 (scale 5.0000e0, 1018 pts)
- wave `V(nvc21) nrms`: error 1.476e-2 > limit 5.0e-3. nrms 1.476e-2, max 2.672e-2 (scale 5.0000e0, 1018 pts)
- wave `V(nvc22) nrms`: error 5.545e-2 > limit 5.0e-3. nrms 5.545e-2, max 1.059e-1 (scale 5.0000e0, 1018 pts)
- wave `V(nvc22) max`: error 1.059e-1 > limit 5.0e-2. nrms 5.545e-2, max 1.059e-1 (scale 5.0000e0, 1018 pts)

### `coverage/models/csw/csw_tran_ioff` (KnownDiff, known-diff)

Known difference: wrong-result: CSW ion/ioff thresholds not honoured: switch stays on where LTspice is off

- wave `V(nioff0) nrms`: error 2.834e-1 > limit 2.0e-2. nrms 2.834e-1, max 9.912e-1 (scale 9.9900e-1, 2021 pts)
- wave `V(nioff1) nrms`: error 6.113e-2 > limit 2.0e-2. nrms 6.113e-2, max 4.914e-1 (scale 9.9900e-1, 2021 pts)
- wave `V(nioff2) nrms`: error 2.123e-1 > limit 2.0e-2. nrms 2.123e-1, max 9.990e-1 (scale 9.9900e-1, 2021 pts)

### `coverage/models/csw/csw_tran_ion` (KnownDiff, known-diff)

Known difference: wrong-result: CSW ion/ioff thresholds (with ioff=0) not honoured: switch stays on where LTspice is off

- wave `V(nion0) nrms`: error 2.118e-1 > limit 2.0e-2. nrms 2.118e-1, max 9.990e-1 (scale 9.9900e-1, 2021 pts)
- wave `V(nion1) nrms`: error 6.113e-2 > limit 2.0e-2. nrms 6.113e-2, max 4.914e-1 (scale 9.9900e-1, 2021 pts)
- wave `V(nion2) nrms`: error 2.838e-1 > limit 2.0e-2. nrms 2.838e-1, max 9.913e-1 (scale 9.9900e-1, 2021 pts)

### `coverage/models/diode/diode_ac1` (KnownDiff, known-diff)

Known difference: small-diff: reverse-biased diode diffusion capacitance tt*gd omitted (LTspice keeps it; fA-level currents at -3 V)

- wave `I(Drtt0) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 9.999e-1 (scale 6.2840e-11, 22 pts)
- wave `I(Drtt0) max`: error 9.999e-1 > limit 5.0e-2. nrms 2.407e-1, max 9.999e-1 (scale 6.2840e-11, 22 pts)
- wave `I(Drtt1) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-9, 22 pts)
- wave `I(Drtt1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-9, 22 pts)
- wave `I(Drtt2) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-7, 22 pts)
- wave `I(Drtt2) max`: error 1.000e0 > limit 5.0e-2. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-7, 22 pts)
- wave `I(Rrtt0) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 9.999e-1 (scale 6.2840e-11, 22 pts)
- wave `I(Rrtt0) max`: error 9.999e-1 > limit 5.0e-2. nrms 2.407e-1, max 9.999e-1 (scale 6.2840e-11, 22 pts)
- wave `I(Rrtt1) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-9, 22 pts)
- wave `I(Rrtt1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-9, 22 pts)
- wave `I(Rrtt2) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-7, 22 pts)
- wave `I(Rrtt2) max`: error 1.000e0 > limit 5.0e-2. nrms 2.407e-1, max 1.000e0 (scale 6.2832e-7, 22 pts)

### `coverage/models/diode/diode_ac2` (KnownDiff, known-diff)

Known difference: unsupported: diode vp (soft-recovery) ignored in .ac (big change at GHz); also ffcs 5%

- wave `V(nffcs0) nrms`: error 1.813e-2 > limit 5.0e-3. nrms 1.813e-2, max 5.044e-2 (scale 2.0749e-1, 22 pts)
- wave `V(nffcs0) max`: error 5.044e-2 > limit 5.0e-2. nrms 1.813e-2, max 5.044e-2 (scale 2.0749e-1, 22 pts)
- wave `V(nfvp0) nrms`: error 2.464e-1 > limit 5.0e-3. nrms 2.464e-1, max 9.900e-1 (scale 5.2224e-1, 22 pts)
- wave `V(nfvp0) max`: error 9.900e-1 > limit 5.0e-2. nrms 2.464e-1, max 9.900e-1 (scale 5.2224e-1, 22 pts)
- wave `V(nfvp1) nrms`: error 3.300e-1 > limit 5.0e-3. nrms 3.300e-1, max 9.901e-1 (scale 9.6640e-1, 22 pts)
- wave `V(nfvp1) max`: error 9.901e-1 > limit 5.0e-2. nrms 3.300e-1, max 9.901e-1 (scale 9.6640e-1, 22 pts)
- wave `V(nfvp2) nrms`: error 4.087e-1 > limit 5.0e-3. nrms 4.087e-1, max 9.901e-1 (scale 9.9586e-1, 22 pts)
- wave `V(nfvp2) max`: error 9.901e-1 > limit 5.0e-2. nrms 4.087e-1, max 9.901e-1 (scale 9.9586e-1, 22 pts)
- wave `V(nrvp0) nrms`: error 1.463e-1 > limit 5.0e-3. nrms 1.463e-1, max 4.794e-1 (scale 1.0000e0, 22 pts)
- wave `V(nrvp0) max`: error 4.794e-1 > limit 5.0e-2. nrms 1.463e-1, max 4.794e-1 (scale 1.0000e0, 22 pts)
- wave `V(nrvp1) nrms`: error 3.876e-1 > limit 5.0e-3. nrms 3.876e-1, max 9.049e-1 (scale 1.0000e0, 22 pts)
- wave `V(nrvp1) max`: error 9.049e-1 > limit 5.0e-2. nrms 3.876e-1, max 9.049e-1 (scale 1.0000e0, 22 pts)

### `coverage/models/diode/diode_dc5` (KnownDiff, known-diff)

Known difference: unsupported: diode instance mfact/mfactor (aliases of m), instance n= and rpar= are ignored

- wave `I(Dipmfact0) nrms`: error 8.339e-2 > limit 5.0e-3. nrms 8.339e-2, max 5.000e-1 (scale 1.4676e-1, 93 pts)
- wave `I(Dipmfact0) max`: error 5.000e-1 > limit 5.0e-2. nrms 8.339e-2, max 5.000e-1 (scale 1.4676e-1, 93 pts)
- wave `I(Dipmfact1) nrms`: error 8.339e-2 > limit 5.0e-3. nrms 8.339e-2, max 5.000e-1 (scale 1.4676e-1, 93 pts)
- wave `I(Dipmfact1) max`: error 5.000e-1 > limit 5.0e-2. nrms 8.339e-2, max 5.000e-1 (scale 1.4676e-1, 93 pts)
- wave `I(Dipmfact2) nrms`: error 8.339e-2 > limit 5.0e-3. nrms 8.339e-2, max 5.000e-1 (scale 1.4676e-1, 93 pts)
- wave `I(Dipmfact2) max`: error 5.000e-1 > limit 5.0e-2. nrms 8.339e-2, max 5.000e-1 (scale 1.4676e-1, 93 pts)
- wave `I(Dipmfactor0) nrms`: error 1.112e-1 > limit 5.0e-3. nrms 1.112e-1, max 6.667e-1 (scale 2.2013e-1, 93 pts)
- wave `I(Dipmfactor0) max`: error 6.667e-1 > limit 5.0e-2. nrms 1.112e-1, max 6.667e-1 (scale 2.2013e-1, 93 pts)
- wave `I(Dipmfactor1) nrms`: error 1.112e-1 > limit 5.0e-3. nrms 1.112e-1, max 6.667e-1 (scale 2.2013e-1, 93 pts)
- wave `I(Dipmfactor1) max`: error 6.667e-1 > limit 5.0e-2. nrms 1.112e-1, max 6.667e-1 (scale 2.2013e-1, 93 pts)
- wave `I(Dipmfactor2) nrms`: error 1.112e-1 > limit 5.0e-3. nrms 1.112e-1, max 6.667e-1 (scale 2.2013e-1, 93 pts)
- wave `I(Dipmfactor2) max`: error 6.667e-1 > limit 5.0e-2. nrms 1.112e-1, max 6.667e-1 (scale 2.2013e-1, 93 pts)

### `coverage/models/diode/diode_temp3` (KnownDiff, known-diff)

Known difference: unsupported: t_abs and t_rel_gobal model params (device temperature override) are ignored

- wave `run 1 I(Dtabs0) nrms`: error 1.010e-2 > limit 5.0e-3. nrms 1.010e-2, max 3.969e-2 (scale 6.7073e-2, 47 pts)
- wave `run 2 I(Dtabs0) nrms`: error 2.546e-2 > limit 5.0e-3. nrms 2.546e-2, max 9.478e-2 (scale 6.7073e-2, 47 pts)
- wave `run 2 I(Dtabs0) max`: error 9.478e-2 > limit 5.0e-2. nrms 2.546e-2, max 9.478e-2 (scale 6.7073e-2, 47 pts)
- wave `run 3 I(Dtabs0) nrms`: error 8.305e-2 > limit 5.0e-3. nrms 8.305e-2, max 2.980e-1 (scale 6.7073e-2, 47 pts)
- wave `run 3 I(Dtabs0) max`: error 2.980e-1 > limit 5.0e-2. nrms 8.305e-2, max 2.980e-1 (scale 6.7073e-2, 47 pts)
- wave `run 1 I(Dtabs1) nrms`: error 4.251e-2 > limit 5.0e-3. nrms 4.251e-2, max 1.591e-1 (scale 7.6512e-2, 47 pts)
- wave `run 1 I(Dtabs1) max`: error 1.591e-1 > limit 5.0e-2. nrms 4.251e-2, max 1.591e-1 (scale 7.6512e-2, 47 pts)
- wave `run 2 I(Dtabs1) nrms`: error 1.153e-2 > limit 5.0e-3. nrms 1.153e-2, max 4.126e-2 (scale 7.6512e-2, 47 pts)
- wave `run 3 I(Dtabs1) nrms`: error 3.910e-2 > limit 5.0e-3. nrms 3.910e-2, max 1.369e-1 (scale 7.6512e-2, 47 pts)
- wave `run 3 I(Dtabs1) max`: error 1.369e-1 > limit 5.0e-2. nrms 3.910e-2, max 1.369e-1 (scale 7.6512e-2, 47 pts)
- wave `run 1 I(Dtabs2) nrms`: error 6.254e-2 > limit 5.0e-3. nrms 6.254e-2, max 2.293e-1 (scale 8.3426e-2, 47 pts)
- wave `run 1 I(Dtabs2) max`: error 2.293e-1 > limit 5.0e-2. nrms 6.254e-2, max 2.293e-1 (scale 8.3426e-2, 47 pts)

### `coverage/models/diode/diode_tran_tt` (KnownDiff, known-diff)

Known difference: wrong-result: tt=1n reverse recovery: LTspice node goes below source during turn-off (-0.73 V vs -1.75 V at 201 ns)

- wave `V(ntt1) max`: error 2.321e-1 > limit 5.0e-2. nrms 3.149e-3, max 2.321e-1 (scale 2.0025e0, 1056 pts)
- wave `V(ntt2) nrms`: error 5.068e-3 > limit 5.0e-3. nrms 5.068e-3, max 1.138e-1 (scale 2.0690e0, 1056 pts)
- wave `V(ntt2) max`: error 1.138e-1 > limit 5.0e-2. nrms 5.068e-3, max 1.138e-1 (scale 2.0690e0, 1056 pts)

### `coverage/models/diode/diode_tran_vp` (KnownDiff, known-diff)

Known difference: unsupported: diode vp (soft-recovery) ignored in transient

- wave `V(nvp0) nrms`: error 2.870e-2 > limit 5.0e-3. nrms 2.870e-2, max 4.853e-1 (scale 2.0000e0, 1069 pts)
- wave `V(nvp0) max`: error 4.853e-1 > limit 5.0e-2. nrms 2.870e-2, max 4.853e-1 (scale 2.0000e0, 1069 pts)
- wave `V(nvp1) nrms`: error 5.392e-2 > limit 5.0e-3. nrms 5.392e-2, max 9.343e-1 (scale 2.0000e0, 1069 pts)
- wave `V(nvp1) max`: error 9.343e-1 > limit 5.0e-2. nrms 5.392e-2, max 9.343e-1 (scale 2.0000e0, 1069 pts)
- wave `V(nvp2) nrms`: error 5.954e-2 > limit 5.0e-3. nrms 5.954e-2, max 1.118e0 (scale 2.0196e0, 1069 pts)
- wave `V(nvp2) max`: error 1.118e0 > limit 5.0e-2. nrms 5.954e-2, max 1.118e0 (scale 2.0196e0, 1069 pts)

### `coverage/models/diode2/diode2_dc1` (KnownDiff, known-diff)

Known difference: unsupported: diode level=2 (tunnelling: jf/jr/ef/er/tox/l/w) treated as level 1; LTspice gives kA-scale reverse current at -10 V

- wave `I(Dbase) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dbase) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Def0) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Def0) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Def1) nrms`: error 1.224e10 > limit 5.0e-3. nrms 1.224e10, max 7.338e10 (scale 1.0000e-12, 93 pts)
- wave `I(Def1) max`: error 7.338e10 > limit 5.0e-2. nrms 1.224e10, max 7.338e10 (scale 1.0000e-12, 93 pts)
- wave `I(Def2) nrms`: error 1.224e10 > limit 5.0e-3. nrms 1.224e10, max 7.338e10 (scale 1.0000e-12, 93 pts)
- wave `I(Def2) max`: error 7.338e10 > limit 5.0e-2. nrms 1.224e10, max 7.338e10 (scale 1.0000e-12, 93 pts)
- wave `I(Der0) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Der0) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Der1) nrms`: error 1.224e10 > limit 5.0e-3. nrms 1.224e10, max 7.338e10 (scale 1.0000e-12, 93 pts)
- wave `I(Der1) max`: error 7.338e10 > limit 5.0e-2. nrms 1.224e10, max 7.338e10 (scale 1.0000e-12, 93 pts)

### `coverage/models/diode2/diode2_dc2` (KnownDiff, known-diff)

Known difference: unsupported: diode level=2 treated as level 1

- wave `I(Dbase) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dbase) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dxw0) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dxw0) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dxw1) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dxw1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dxw2) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dxw2) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(V1) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 1.8160e4, 93 pts)
- wave `I(V1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 1.8160e4, 93 pts)

### `coverage/models/diode2/diode2_dc3` (KnownDiff, known-diff)

Known difference: unsupported: diode level=2 treated as level 1

- wave `I(Dbase) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dbase) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipl0) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipl0) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipl1) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipl1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipl2) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipl2) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipw0) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipw0) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipw1) nrms`: error 1.975e-1 > limit 5.0e-3. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)
- wave `I(Dipw1) max`: error 1.000e0 > limit 5.0e-2. nrms 1.975e-1, max 1.000e0 (scale 4.5400e3, 93 pts)

### `coverage/models/diode2/diode2_noise_af` (KnownDiff, known-diff)

Known difference: unsupported: diode level=2 treated as level 1

- wave `run 1 gain nrms`: error 2.717e0 > limit 5.0e-3. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 1 gain max`: error 2.812e0 > limit 5.0e-2. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 2 gain nrms`: error 2.717e0 > limit 5.0e-3. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 2 gain max`: error 2.812e0 > limit 5.0e-2. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 3 gain nrms`: error 2.717e0 > limit 5.0e-3. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 3 gain max`: error 2.812e0 > limit 5.0e-2. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 1 v(D1.sid) nrms`: error 9.334e2 > limit 5.0e-3. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 1 v(D1.sid) max`: error 9.334e2 > limit 5.0e-2. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 2 v(D1.sid) nrms`: error 9.334e2 > limit 5.0e-3. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 2 v(D1.sid) max`: error 9.334e2 > limit 5.0e-2. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 3 v(D1.sid) nrms`: error 9.334e2 > limit 5.0e-3. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 3 v(D1.sid) max`: error 9.334e2 > limit 5.0e-2. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)

### `coverage/models/diode2/diode2_noise_kf` (KnownDiff, known-diff)

Known difference: unsupported: diode level=2 treated as level 1

- wave `run 1 gain nrms`: error 2.717e0 > limit 5.0e-3. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 1 gain max`: error 2.812e0 > limit 5.0e-2. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 2 gain nrms`: error 2.717e0 > limit 5.0e-3. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 2 gain max`: error 2.812e0 > limit 5.0e-2. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 3 gain nrms`: error 2.717e0 > limit 5.0e-3. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 3 gain max`: error 2.812e0 > limit 5.0e-2. nrms 2.717e0, max 2.812e0 (scale 4.6041e-2, 26 pts)
- wave `run 1 v(D1.sid) nrms`: error 9.334e2 > limit 5.0e-3. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 1 v(D1.sid) max`: error 9.334e2 > limit 5.0e-2. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 2 v(D1.sid) nrms`: error 9.334e2 > limit 5.0e-3. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 2 v(D1.sid) max`: error 9.334e2 > limit 5.0e-2. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 3 v(D1.sid) nrms`: error 9.334e2 > limit 5.0e-3. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)
- wave `run 3 v(D1.sid) max`: error 9.334e2 > limit 5.0e-2. nrms 9.334e2, max 9.334e2 (scale 1.0000e-12, 26 pts)

### `coverage/models/diode_ideal/diode_ideal_ac` (KnownDiff, known-diff)

Known difference: wrong-result: idealized diode (ron set): .ac with cjo/m/vj/vfwd/tt differs; reverse-biased instance conducts 1 mA small-signal here

- wave `V(nfcjo0) nrms`: error 1.509e-2 > limit 5.0e-3. nrms 1.509e-2, max 6.267e-2 (scale 9.9900e-4, 22 pts)
- wave `V(nfcjo0) max`: error 6.267e-2 > limit 5.0e-2. nrms 1.509e-2, max 6.267e-2 (scale 9.9900e-4, 22 pts)
- wave `V(nfcjo1) nrms`: error 1.321e-1 > limit 5.0e-3. nrms 1.321e-1, max 5.318e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfcjo1) max`: error 5.318e-1 > limit 5.0e-2. nrms 1.321e-1, max 5.318e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfcjo2) nrms`: error 3.631e-1 > limit 5.0e-3. nrms 3.631e-1, max 9.876e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfcjo2) max`: error 9.876e-1 > limit 5.0e-2. nrms 3.631e-1, max 9.876e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfm0) nrms`: error 1.321e-1 > limit 5.0e-3. nrms 1.321e-1, max 5.317e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfm0) max`: error 5.317e-1 > limit 5.0e-2. nrms 1.321e-1, max 5.317e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfm1) nrms`: error 1.321e-1 > limit 5.0e-3. nrms 1.321e-1, max 5.318e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfm1) max`: error 5.318e-1 > limit 5.0e-2. nrms 1.321e-1, max 5.318e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfm2) nrms`: error 1.322e-1 > limit 5.0e-3. nrms 1.322e-1, max 5.319e-1 (scale 9.9900e-4, 22 pts)
- wave `V(nfm2) max`: error 5.319e-1 > limit 5.0e-2. nrms 1.322e-1, max 5.319e-1 (scale 9.9900e-4, 22 pts)

### `coverage/models/diode_ideal/diode_ideal_dc2` (KnownDiff, known-diff)

Known difference: wrong-result: idealized diode: instance area (LTspice ignores it), instance n, and rs combine differently

- wave `I(Diparea0) nrms`: error 1.983e-1 > limit 5.0e-3. nrms 1.983e-1, max 9.000e-1 (scale 1.5000e0, 93 pts)
- wave `I(Diparea0) max`: error 9.000e-1 > limit 5.0e-2. nrms 1.983e-1, max 9.000e-1 (scale 1.5000e0, 93 pts)
- wave `I(Diparea1) nrms`: error 2.203e-1 > limit 5.0e-3. nrms 2.203e-1, max 1.000e0 (scale 1.5000e0, 93 pts)
- wave `I(Diparea1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.203e-1, max 1.000e0 (scale 1.5000e0, 93 pts)
- wave `I(Diparea2) nrms`: error 1.983e0 > limit 5.0e-3. nrms 1.983e0, max 9.000e0 (scale 1.5000e0, 93 pts)
- wave `I(Diparea2) max`: error 9.000e0 > limit 5.0e-2. nrms 1.983e0, max 9.000e0 (scale 1.5000e0, 93 pts)
- wave `I(Dipn0) nrms`: error 3.620e-1 > limit 5.0e-3. nrms 3.620e-1, max 1.667e0 (scale 4.5000e-1, 93 pts)
- wave `I(Dipn0) max`: error 1.667e0 > limit 5.0e-2. nrms 3.620e-1, max 1.667e0 (scale 4.5000e-1, 93 pts)
- wave `I(Dipn1) nrms`: error 1.066e0 > limit 5.0e-3. nrms 1.066e0, max 5.000e0 (scale 2.0000e-1, 93 pts)
- wave `I(Dipn1) max`: error 5.000e0 > limit 5.0e-2. nrms 1.066e0, max 5.000e0 (scale 2.0000e-1, 93 pts)
- wave `I(Dipn2) nrms`: error 1.198e11 > limit 5.0e-3. nrms 1.198e11, max 5.994e11 (scale 2.0020e-12, 93 pts)
- wave `I(Dipn2) max`: error 5.994e11 > limit 5.0e-2. nrms 1.198e11, max 5.994e11 (scale 2.0020e-12, 93 pts)

### `coverage/models/diode_ideal/diode_ideal_tran_cjo` (KnownDiff, known-diff)

Known difference: wrong-result: idealized diode with cjo: transient turn-off differs (LTspice 0.51 V, ours -2 V)

- wave `V(ncjo0) nrms`: error 1.502e-2 > limit 5.0e-3. nrms 1.502e-2, max 2.994e-1 (scale 2.0000e0, 1018 pts)
- wave `V(ncjo0) max`: error 2.994e-1 > limit 5.0e-2. nrms 1.502e-2, max 2.994e-1 (scale 2.0000e0, 1018 pts)
- wave `V(ncjo1) nrms`: error 7.086e-2 > limit 5.0e-3. nrms 7.086e-2, max 1.096e0 (scale 2.0000e0, 1018 pts)
- wave `V(ncjo1) max`: error 1.096e0 > limit 5.0e-2. nrms 7.086e-2, max 1.096e0 (scale 2.0000e0, 1018 pts)
- wave `V(ncjo2) nrms`: error 2.373e-1 > limit 5.0e-3. nrms 2.373e-1, max 1.238e0 (scale 2.0000e0, 1018 pts)
- wave `V(ncjo2) max`: error 1.238e0 > limit 5.0e-2. nrms 2.373e-1, max 1.238e0 (scale 2.0000e0, 1018 pts)

### `coverage/models/diode_ideal/diode_ideal_tran_tt` (KnownDiff, known-diff)

Known difference: wrong-result: idealized diode with tt: transient turn-off differs (LTspice 0.51 V, ours -2 V)

- wave `V(ntt0) nrms`: error 9.290e-3 > limit 5.0e-3. nrms 9.290e-3, max 1.951e-1 (scale 2.0000e0, 1018 pts)
- wave `V(ntt0) max`: error 1.951e-1 > limit 5.0e-2. nrms 9.290e-3, max 1.951e-1 (scale 2.0000e0, 1018 pts)
- wave `V(ntt1) nrms`: error 8.827e-2 > limit 5.0e-3. nrms 8.827e-2, max 1.254e0 (scale 2.0000e0, 1018 pts)
- wave `V(ntt1) max`: error 1.254e0 > limit 5.0e-2. nrms 8.827e-2, max 1.254e0 (scale 2.0000e0, 1018 pts)
- wave `V(ntt2) nrms`: error 2.888e-1 > limit 5.0e-3. nrms 2.888e-1, max 1.255e0 (scale 2.0000e0, 1018 pts)
- wave `V(ntt2) max`: error 1.255e0 > limit 5.0e-2. nrms 2.888e-1, max 1.255e0 (scale 2.0000e0, 1018 pts)

### `coverage/models/ekv/ekv_dcauto1` (KnownDiff, known-diff)

Known difference: unsupported: EKV (level 12) not implemented

- wave `run 1 I(Vd) nrms`: error 2.718e0 > limit 5.0e-3. nrms 2.718e0, max 4.360e0 (scale 1.1027e-10, 4 pts)
- wave `run 1 I(Vd) max`: error 4.360e0 > limit 5.0e-2. nrms 2.718e0, max 4.360e0 (scale 1.1027e-10, 4 pts)
- wave `run 2 Id(Mekvint1) nrms`: error 8.998e-2 > limit 5.0e-3. nrms 8.998e-2, max 1.113e-1 (scale 3.0867e-5, 4 pts)
- wave `run 2 Id(Mekvint1) max`: error 1.113e-1 > limit 5.0e-2. nrms 8.998e-2, max 1.113e-1 (scale 3.0867e-5, 4 pts)
- wave `run 3 Id(Mekvint1) nrms`: error 7.712e-2 > limit 5.0e-3. nrms 7.712e-2, max 9.062e-2 (scale 3.7635e-4, 4 pts)
- wave `run 3 Id(Mekvint1) max`: error 9.062e-2 > limit 5.0e-2. nrms 7.712e-2, max 9.062e-2 (scale 3.7635e-4, 4 pts)
- wave `run 4 Id(Mekvint1) nrms`: error 5.244e-2 > limit 5.0e-3. nrms 5.244e-2, max 6.744e-2 (scale 1.0914e-3, 4 pts)
- wave `run 4 Id(Mekvint1) max`: error 6.744e-2 > limit 5.0e-2. nrms 5.244e-2, max 6.744e-2 (scale 1.0914e-3, 4 pts)
- wave `run 2 Id(Mekvint2) nrms`: error 8.998e-2 > limit 5.0e-3. nrms 8.998e-2, max 1.113e-1 (scale 3.0867e-5, 4 pts)
- wave `run 2 Id(Mekvint2) max`: error 1.113e-1 > limit 5.0e-2. nrms 8.998e-2, max 1.113e-1 (scale 3.0867e-5, 4 pts)
- wave `run 3 Id(Mekvint2) nrms`: error 7.712e-2 > limit 5.0e-3. nrms 7.712e-2, max 9.062e-2 (scale 3.7635e-4, 4 pts)
- wave `run 3 Id(Mekvint2) max`: error 9.062e-2 > limit 5.0e-2. nrms 7.712e-2, max 9.062e-2 (scale 3.7635e-4, 4 pts)

### `coverage/models/hisimhv/hisimhv_dc` (KnownDiff, known-diff)

Known difference: unsupported: HiSIM-HV (level 73) not implemented

- wave `run 5 I(Vd) nrms`: error 7.597e-3 > limit 5.0e-3. nrms 7.597e-3, max 1.034e-2 (scale 2.2917e-2, 7 pts)

### `coverage/models/igbt/igbt_dc2` (KnownDiff, known-diff)

Known difference: small-diff: tau=1e-4 off-state leakage 1.3% off

- wave `run 1 Ic(Ztau2) nrms`: error 7.238e-3 > limit 5.0e-3. nrms 7.238e-3, max 1.254e-2 (scale 1.7278e-7, 11 pts)
- wave `run 2 Ic(Ztau2) nrms`: error 7.249e-3 > limit 5.0e-3. nrms 7.249e-3, max 1.256e-2 (scale 1.7278e-7, 11 pts)

### `coverage/models/igbt/igbt_dc3` (KnownDiff, known-diff)

Known difference: wrong-result (oracle anomaly): at Vg=0 LTspice drops the Vc=4.5 V point and continues on a non-physical branch (Ic=-2.8 A, area=2: 1e5 A); ours stays at 1e-7 A

- wave `run 1 Ic(Zbase) nrms`: error 8.079e-1 > limit 5.0e-3. nrms 8.079e-1, max 1.000e0 (scale 2.7648e0, 10 pts)
- wave `run 1 Ic(Zbase) max`: error 1.000e0 > limit 5.0e-2. nrms 8.079e-1, max 1.000e0 (scale 2.7648e0, 10 pts)
- wave `run 2 Ic(Zbase) nrms`: error 5.162e-1 > limit 5.0e-3. nrms 5.162e-1, max 1.000e0 (scale 5.3285e0, 11 pts)
- wave `run 2 Ic(Zbase) max`: error 1.000e0 > limit 5.0e-2. nrms 5.162e-1, max 1.000e0 (scale 5.3285e0, 11 pts)
- wave `run 1 Ic(Zic0) nrms`: error 8.079e-1 > limit 5.0e-3. nrms 8.079e-1, max 1.000e0 (scale 2.7648e0, 10 pts)
- wave `run 1 Ic(Zic0) max`: error 1.000e0 > limit 5.0e-2. nrms 8.079e-1, max 1.000e0 (scale 2.7648e0, 10 pts)
- wave `run 2 Ic(Zic0) nrms`: error 5.162e-1 > limit 5.0e-3. nrms 5.162e-1, max 1.000e0 (scale 5.3285e0, 11 pts)
- wave `run 2 Ic(Zic0) max`: error 1.000e0 > limit 5.0e-2. nrms 5.162e-1, max 1.000e0 (scale 5.3285e0, 11 pts)
- wave `run 1 Ic(Zic1) nrms`: error 8.079e-1 > limit 5.0e-3. nrms 8.079e-1, max 1.000e0 (scale 2.7648e0, 10 pts)
- wave `run 1 Ic(Zic1) max`: error 1.000e0 > limit 5.0e-2. nrms 8.079e-1, max 1.000e0 (scale 2.7648e0, 10 pts)
- wave `run 2 Ic(Zic1) nrms`: error 5.162e-1 > limit 5.0e-3. nrms 5.162e-1, max 1.000e0 (scale 5.3285e0, 11 pts)
- wave `run 2 Ic(Zic1) max`: error 1.000e0 > limit 5.0e-2. nrms 5.162e-1, max 1.000e0 (scale 5.3285e0, 11 pts)

### `coverage/models/igbt/igbt_dc4` (KnownDiff, known-diff)

Known difference: wrong-result: IGBT instance kp= override handled differently (Zipkp0: 1.36 A vs 0.45 A)

- wave `run 3 Ic(Zipkp0) nrms`: error 6.122e-1 > limit 5.0e-3. nrms 6.122e-1, max 6.707e-1 (scale 1.3559e0, 11 pts)
- wave `run 3 Ic(Zipkp0) max`: error 6.707e-1 > limit 5.0e-2. nrms 6.122e-1, max 6.707e-1 (scale 1.3559e0, 11 pts)
- wave `run 4 Ic(Zipkp0) nrms`: error 5.662e-1 > limit 5.0e-3. nrms 5.662e-1, max 6.446e-1 (scale 8.3314e0, 11 pts)
- wave `run 4 Ic(Zipkp0) max`: error 6.446e-1 > limit 5.0e-2. nrms 5.662e-1, max 6.446e-1 (scale 8.3314e0, 11 pts)
- wave `run 5 Ic(Zipkp0) nrms`: error 5.461e-1 > limit 5.0e-3. nrms 5.461e-1, max 6.559e-1 (scale 1.8695e1, 11 pts)
- wave `run 5 Ic(Zipkp0) max`: error 6.559e-1 > limit 5.0e-2. nrms 5.461e-1, max 6.559e-1 (scale 1.8695e1, 11 pts)
- wave `run 6 Ic(Zipkp0) nrms`: error 5.209e-1 > limit 5.0e-3. nrms 5.209e-1, max 6.666e-1 (scale 3.1878e1, 11 pts)
- wave `run 6 Ic(Zipkp0) max`: error 6.666e-1 > limit 5.0e-2. nrms 5.209e-1, max 6.666e-1 (scale 3.1878e1, 11 pts)
- wave `run 3 Ic(Zipkp2) nrms`: error 1.036e0 > limit 5.0e-3. nrms 1.036e0, max 1.129e0 (scale 1.3559e0, 11 pts)
- wave `run 3 Ic(Zipkp2) max`: error 1.129e0 > limit 5.0e-2. nrms 1.036e0, max 1.129e0 (scale 1.3559e0, 11 pts)
- wave `run 4 Ic(Zipkp2) nrms`: error 1.031e0 > limit 5.0e-3. nrms 1.031e0, max 1.176e0 (scale 8.3314e0, 11 pts)
- wave `run 4 Ic(Zipkp2) max`: error 1.176e0 > limit 5.0e-2. nrms 1.031e0, max 1.176e0 (scale 8.3314e0, 11 pts)

### `coverage/models/igbt/igbt_noise_afn` (KnownDiff, known-diff)

Known difference: unsupported: IGBT noise sources (v(Z.sid)/v(Z.fid), kfn/afn) not modelled

- struct `v(Z1.sid)`: error inf > limit 0.0e0. variable missing
- struct `v(Z1.fid)`: error inf > limit 0.0e0. variable missing
- struct `v(Z1)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(onoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.998e-1 (scale 3.5068e-8, 26 pts)
- wave `run 1 v(onoise) max`: error 9.998e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.998e-1 (scale 3.5068e-8, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.997e-1 (scale 2.3243e-8, 26 pts)
- wave `run 2 v(onoise) max`: error 9.997e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.997e-1 (scale 2.3243e-8, 26 pts)
- wave `run 3 v(onoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.993e-1 (scale 1.0211e-8, 26 pts)
- wave `run 3 v(onoise) max`: error 9.993e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.993e-1 (scale 1.0211e-8, 26 pts)
- wave `run 1 v(inoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.998e-1 (scale 1.8442e-6, 26 pts)
- wave `run 1 v(inoise) max`: error 9.998e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.998e-1 (scale 1.8442e-6, 26 pts)
- wave `run 2 v(inoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.997e-1 (scale 1.2223e-6, 26 pts)

### `coverage/models/igbt/igbt_noise_kf` (KnownDiff, known-diff)

Known difference: unsupported: IGBT noise sources (v(Z.sid)/v(Z.fid), kf) not modelled; gain 5% off

- wave `run 1 gain nrms`: error 1.436e-2 > limit 5.0e-3. nrms 1.436e-2, max 5.682e-2 (scale 3.7315e-3, 26 pts)
- wave `run 1 gain max`: error 5.682e-2 > limit 5.0e-2. nrms 1.436e-2, max 5.682e-2 (scale 3.7315e-3, 26 pts)
- wave `run 2 gain nrms`: error 1.436e-2 > limit 5.0e-3. nrms 1.436e-2, max 5.682e-2 (scale 3.7315e-3, 26 pts)
- wave `run 2 gain max`: error 5.682e-2 > limit 5.0e-2. nrms 1.436e-2, max 5.682e-2 (scale 3.7315e-3, 26 pts)
- wave `run 3 gain nrms`: error 1.436e-2 > limit 5.0e-3. nrms 1.436e-2, max 5.682e-2 (scale 3.7315e-3, 26 pts)
- wave `run 3 gain max`: error 5.682e-2 > limit 5.0e-2. nrms 1.436e-2, max 5.682e-2 (scale 3.7315e-3, 26 pts)
- struct `v(Z1.sid)`: error inf > limit 0.0e0. variable missing
- struct `v(Z1.fid)`: error inf > limit 0.0e0. variable missing
- struct `v(Z1)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(inoise) nrms`: error 2.816e-2 > limit 5.0e-3. nrms 2.816e-2, max 1.114e-1 (scale 4.9800e-3, 26 pts)
- wave `run 1 v(inoise) max`: error 1.114e-1 > limit 5.0e-2. nrms 2.816e-2, max 1.114e-1 (scale 4.9800e-3, 26 pts)
- wave `run 2 v(inoise) nrms`: error 2.816e-2 > limit 5.0e-3. nrms 2.816e-2, max 1.114e-1 (scale 4.9800e-3, 26 pts)

### `coverage/models/igbt/igbt_noise_kfn` (KnownDiff, known-diff)

Known difference: unsupported: IGBT noise sources (v(Z.sid)/v(Z.fid), kfn) not modelled

- struct `v(Z1.sid)`: error inf > limit 0.0e0. variable missing
- struct `v(Z1.fid)`: error inf > limit 0.0e0. variable missing
- struct `v(Z1)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(onoise) nrms`: error 3.260e-1 > limit 5.0e-3. nrms 3.260e-1, max 9.971e-1 (scale 2.3280e-9, 26 pts)
- wave `run 1 v(onoise) max`: error 9.971e-1 > limit 5.0e-2. nrms 3.260e-1, max 9.971e-1 (scale 2.3280e-9, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.997e-1 (scale 2.3243e-8, 26 pts)
- wave `run 2 v(onoise) max`: error 9.997e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.997e-1 (scale 2.3243e-8, 26 pts)
- wave `run 3 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 2.3242e-7, 26 pts)
- wave `run 3 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 2.3242e-7, 26 pts)
- wave `run 1 v(inoise) nrms`: error 3.260e-1 > limit 5.0e-3. nrms 3.260e-1, max 9.971e-1 (scale 1.2243e-7, 26 pts)
- wave `run 1 v(inoise) max`: error 9.971e-1 > limit 5.0e-2. nrms 3.260e-1, max 9.971e-1 (scale 1.2243e-7, 26 pts)
- wave `run 2 v(inoise) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.997e-1 (scale 1.2223e-6, 26 pts)

### `coverage/models/jfet/jfet_dc1` (KnownDiff, known-diff)

Known difference: unsupported: JFET impact-ionisation gate current alpha/vk not modelled (Ig nA vs pA); alpha=1e-2 also moves Id 6%

- wave `run 5 Id(Jalpha2) nrms`: error 1.296e-2 > limit 5.0e-3. nrms 1.296e-2, max 2.244e-2 (scale 2.9167e-3, 6 pts)
- wave `run 6 Id(Jalpha2) nrms`: error 3.528e-2 > limit 5.0e-3. nrms 3.528e-2, max 6.111e-2 (scale 3.7417e-3, 6 pts)
- wave `run 6 Id(Jalpha2) max`: error 6.111e-2 > limit 5.0e-2. nrms 3.528e-2, max 6.111e-2 (scale 3.7417e-3, 6 pts)
- wave `run 5 Ig(Jalpha0) nrms`: error 1.652e-1 > limit 5.0e-3. nrms 1.652e-1, max 2.861e-1 (scale 2.2879e-8, 6 pts)
- wave `run 5 Ig(Jalpha0) max`: error 2.861e-1 > limit 5.0e-2. nrms 1.652e-1, max 2.861e-1 (scale 2.2879e-8, 6 pts)
- wave `run 6 Ig(Jalpha0) nrms`: error 6.260e-3 > limit 5.0e-3. nrms 6.260e-3, max 1.084e-2 (scale 2.1090e-6, 6 pts)
- wave `run 5 Ig(Jalpha1) nrms`: error 1.653e-1 > limit 5.0e-3. nrms 1.653e-1, max 2.862e-1 (scale 2.2868e-6, 6 pts)
- wave `run 5 Ig(Jalpha1) max`: error 2.862e-1 > limit 5.0e-2. nrms 1.653e-1, max 2.862e-1 (scale 2.2868e-6, 6 pts)
- wave `run 6 Ig(Jalpha1) nrms`: error 2.979e-1 > limit 5.0e-3. nrms 2.979e-1, max 5.160e-1 (scale 4.4318e-6, 6 pts)
- wave `run 6 Ig(Jalpha1) max`: error 5.160e-1 > limit 5.0e-2. nrms 2.979e-1, max 5.160e-1 (scale 4.4318e-6, 6 pts)
- wave `run 5 Ig(Jalpha2) nrms`: error 1.653e-1 > limit 5.0e-3. nrms 1.653e-1, max 2.863e-1 (scale 2.2867e-4, 6 pts)
- wave `run 5 Ig(Jalpha2) max`: error 2.863e-1 > limit 5.0e-2. nrms 1.653e-1, max 2.863e-1 (scale 2.2867e-4, 6 pts)

### `coverage/models/jfet/jfet_dc3` (KnownDiff, known-diff)

Known difference: wrong-result: instance m does not scale the junction gmin leakage (LTspice scales everything by m)

- wave `run 1 I(Vd) nrms`: error 1.429e-1 > limit 5.0e-3. nrms 1.429e-1, max 2.204e-1 (scale 3.5441e-10, 6 pts)
- wave `run 1 I(Vd) max`: error 2.204e-1 > limit 5.0e-2. nrms 1.429e-1, max 2.204e-1 (scale 3.5441e-10, 6 pts)
- wave `run 1 I(Vg) nrms`: error 1.550e-1 > limit 5.0e-3. nrms 1.550e-1, max 2.200e-1 (scale 4.4327e-10, 6 pts)
- wave `run 1 I(Vg) max`: error 2.200e-1 > limit 5.0e-2. nrms 1.550e-1, max 2.200e-1 (scale 4.4327e-10, 6 pts)
- wave `run 2 I(Vg) nrms`: error 1.512e-1 > limit 5.0e-3. nrms 1.512e-1, max 2.199e-1 (scale 4.1377e-10, 6 pts)
- wave `run 2 I(Vg) max`: error 2.199e-1 > limit 5.0e-2. nrms 1.512e-1, max 2.199e-1 (scale 4.1377e-10, 6 pts)
- wave `run 3 I(Vg) nrms`: error 1.471e-1 > limit 5.0e-3. nrms 1.471e-1, max 2.199e-1 (scale 3.8427e-10, 6 pts)
- wave `run 3 I(Vg) max`: error 2.199e-1 > limit 5.0e-2. nrms 1.471e-1, max 2.199e-1 (scale 3.8427e-10, 6 pts)
- wave `run 4 I(Vg) nrms`: error 1.427e-1 > limit 5.0e-3. nrms 1.427e-1, max 2.199e-1 (scale 3.5477e-10, 6 pts)
- wave `run 4 I(Vg) max`: error 2.199e-1 > limit 5.0e-2. nrms 1.427e-1, max 2.199e-1 (scale 3.5477e-10, 6 pts)
- wave `run 5 I(Vg) nrms`: error 1.380e-1 > limit 5.0e-3. nrms 1.380e-1, max 2.198e-1 (scale 3.2527e-10, 6 pts)
- wave `run 5 I(Vg) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.380e-1, max 2.198e-1 (scale 3.2527e-10, 6 pts)

### `coverage/models/jfet/jfet_temp1` (KnownDiff, known-diff)

Known difference: unsupported: t_abs and t_rel_gobal model params (device temperature override) are ignored

- wave `run 3 I(Vd) nrms`: error 9.096e-2 > limit 5.0e-3. nrms 9.096e-2, max 9.280e-2 (scale 1.6564e-1, 15 pts)
- wave `run 3 I(Vd) max`: error 9.280e-2 > limit 5.0e-2. nrms 9.096e-2, max 9.280e-2 (scale 1.6564e-1, 15 pts)
- wave `run 1 I(Vg) nrms`: error 2.583e-1 > limit 5.0e-3. nrms 2.583e-1, max 1.000e0 (scale 1.9678e-1, 15 pts)
- wave `run 1 I(Vg) max`: error 1.000e0 > limit 5.0e-2. nrms 2.583e-1, max 1.000e0 (scale 1.9678e-1, 15 pts)
- wave `run 2 I(Vg) nrms`: error 2.536e-1 > limit 5.0e-3. nrms 2.536e-1, max 9.778e-1 (scale 4.0944e-1, 15 pts)
- wave `run 2 I(Vg) max`: error 9.778e-1 > limit 5.0e-2. nrms 2.536e-1, max 9.778e-1 (scale 4.0944e-1, 15 pts)
- wave `run 3 I(Vg) nrms`: error 1.702e-1 > limit 5.0e-3. nrms 1.702e-1, max 6.289e-1 (scale 1.1423e0, 15 pts)
- wave `run 3 I(Vg) max`: error 6.289e-1 > limit 5.0e-2. nrms 1.702e-1, max 6.289e-1 (scale 1.1423e0, 15 pts)
- wave `run 1 Id(Jtrelgobal0) nrms`: error 8.704e-3 > limit 5.0e-3. nrms 8.704e-3, max 3.370e-2 (scale 6.0162e-3, 15 pts)
- wave `run 2 Id(Jtrelgobal0) nrms`: error 2.192e-2 > limit 5.0e-3. nrms 2.192e-2, max 8.221e-2 (scale 5.7465e-3, 15 pts)
- wave `run 2 Id(Jtrelgobal0) max`: error 8.221e-2 > limit 5.0e-2. nrms 2.192e-2, max 8.221e-2 (scale 5.7465e-3, 15 pts)
- wave `run 3 Id(Jtrelgobal0) nrms`: error 2.282e-1 > limit 5.0e-3. nrms 2.282e-1, max 2.378e-1 (scale 6.8087e-3, 15 pts)

### `coverage/models/ltra/ltra_tran_len` (KnownDiff, known-diff)

Known difference: wrong-result: LTRA delay/edge timing differs (output rises ~0.05 ns before LTspice's delay)

- wave `V(obase) nrms`: error 1.834e-2 > limit 5.0e-3. nrms 1.834e-2, max 2.140e-1 (scale 1.9998e-1, 178 pts)
- wave `V(obase) max`: error 2.140e-1 > limit 5.0e-2. nrms 1.834e-2, max 2.140e-1 (scale 1.9998e-1, 178 pts)
- wave `V(olen0) nrms`: error 2.247e-2 > limit 5.0e-3. nrms 2.247e-2, max 2.459e-1 (scale 2.0028e-1, 178 pts)
- wave `V(olen0) max`: error 2.459e-1 > limit 5.0e-2. nrms 2.247e-2, max 2.459e-1 (scale 2.0028e-1, 178 pts)
- wave `V(olen1) nrms`: error 1.834e-2 > limit 5.0e-3. nrms 1.834e-2, max 2.140e-1 (scale 1.9998e-1, 178 pts)
- wave `V(olen1) max`: error 2.140e-1 > limit 5.0e-2. nrms 1.834e-2, max 2.140e-1 (scale 1.9998e-1, 178 pts)
- wave `V(olen2) nrms`: error 1.100e-2 > limit 5.0e-3. nrms 1.100e-2, max 9.763e-2 (scale 1.9906e-1, 178 pts)
- wave `V(olen2) max`: error 9.763e-2 > limit 5.0e-2. nrms 1.100e-2, max 9.763e-2 (scale 1.9906e-1, 178 pts)

### `coverage/models/ltra/ltra_tran_ronly` (KnownDiff, known-diff)

Known difference: wrong-result: LTRA RC-only line (L=0): LTspice output stays ~0 for the 20 ns window, ours reaches 0.33 V

- wave `V(obase) nrms`: error 1.008e5 > limit 5.0e-3. nrms 1.008e5, max 2.069e5 (scale 1.6103e-6, 119 pts)
- wave `V(obase) max`: error 2.069e5 > limit 5.0e-2. nrms 1.008e5, max 2.069e5 (scale 1.6103e-6, 119 pts)
- wave `V(oronly0) nrms`: error 4.054e2 > limit 5.0e-3. nrms 4.054e2, max 8.324e2 (scale 4.0021e-4, 119 pts)
- wave `V(oronly0) max`: error 8.324e2 > limit 5.0e-2. nrms 4.054e2, max 8.324e2 (scale 4.0021e-4, 119 pts)

### `coverage/models/mesfet/mesfet_dc1` (KnownDiff, known-diff)

Known difference: small-diff: rd=0: reported source current Is at Vds<0 differs (LTspice 0, ours 16 mA)

- wave `run 8 Is(Zrd0) nrms`: error 3.540e-1 > limit 5.0e-3. nrms 3.540e-1, max 1.416e0 (scale 1.1616e-2, 16 pts)
- wave `run 8 Is(Zrd0) max`: error 1.416e0 > limit 5.0e-2. nrms 3.540e-1, max 1.416e0 (scale 1.1616e-2, 16 pts)

### `coverage/models/mesfet/mesfet_dc3` (KnownDiff, known-diff)

Known difference: wrong-result: instance m does not scale the junction gmin leakage

- wave `run 1 I(Vg) nrms`: error 2.316e-1 > limit 5.0e-3. nrms 2.316e-1, max 3.163e-1 (scale 2.4659e-10, 16 pts)
- wave `run 1 I(Vg) max`: error 3.163e-1 > limit 5.0e-2. nrms 2.316e-1, max 3.163e-1 (scale 2.4659e-10, 16 pts)
- wave `run 2 I(Vg) nrms`: error 2.249e-1 > limit 5.0e-3. nrms 2.249e-1, max 3.162e-1 (scale 2.2609e-10, 16 pts)
- wave `run 2 I(Vg) max`: error 3.162e-1 > limit 5.0e-2. nrms 2.249e-1, max 3.162e-1 (scale 2.2609e-10, 16 pts)
- wave `run 3 I(Vg) nrms`: error 2.173e-1 > limit 5.0e-3. nrms 2.173e-1, max 3.162e-1 (scale 2.0559e-10, 16 pts)
- wave `run 3 I(Vg) max`: error 3.162e-1 > limit 5.0e-2. nrms 2.173e-1, max 3.162e-1 (scale 2.0559e-10, 16 pts)
- wave `run 4 I(Vg) nrms`: error 2.086e-1 > limit 5.0e-3. nrms 2.086e-1, max 3.161e-1 (scale 1.8509e-10, 16 pts)
- wave `run 4 I(Vg) max`: error 3.161e-1 > limit 5.0e-2. nrms 2.086e-1, max 3.161e-1 (scale 1.8509e-10, 16 pts)
- wave `run 5 I(Vg) nrms`: error 9.398e-3 > limit 5.0e-3. nrms 9.398e-3, max 1.494e-2 (scale 3.4795e-9, 16 pts)
- wave `run 1 Ig(Zipm0) nrms`: error 7.309e-1 > limit 5.0e-3. nrms 7.309e-1, max 9.983e-1 (scale 6.0100e-12, 16 pts)
- wave `run 1 Ig(Zipm0) max`: error 9.983e-1 > limit 5.0e-2. nrms 7.309e-1, max 9.983e-1 (scale 6.0100e-12, 16 pts)
- wave `run 2 Ig(Zipm0) nrms`: error 7.100e-1 > limit 5.0e-3. nrms 7.100e-1, max 9.982e-1 (scale 5.5100e-12, 16 pts)

### `coverage/models/mesfet/mesfet_tran_cgs` (KnownDiff, known-diff)

Known difference: wrong-result: MESFET cgs (with large value) transient differs 10x at the switching edge

- wave `V(dcgs1) nrms`: error 2.715e-2 > limit 2.0e-2. nrms 2.715e-2, max 6.609e-2 (scale 5.3221e0, 1033 pts)
- wave `V(dcgs2) nrms`: error 7.920e-2 > limit 2.0e-2. nrms 7.920e-2, max 4.409e-1 (scale 8.8849e0, 1033 pts)
- wave `V(gcgs1) max`: error 8.131e-2 > limit 5.0e-2. nrms 6.770e-3, max 8.131e-2 (scale 3.2061e0, 1033 pts)
- wave `V(gcgs2) max`: error 9.250e-2 > limit 5.0e-2. nrms 3.520e-3, max 9.250e-2 (scale 3.3170e0, 1033 pts)

### `coverage/models/mextram/mextram_dc2` (KnownDiff, known-diff)

Known difference: unsupported: MEXTRAM (BJT level 504) not implemented

- wave `run 1 I(Vb) nrms`: error 2.182e-2 > limit 5.0e-3. nrms 2.182e-2, max 4.471e-2 (scale 7.0361e-1, 11 pts)
- wave `run 1 I(Vc) nrms`: error 1.144e-2 > limit 5.0e-3. nrms 1.144e-2, max 1.430e-2 (scale 9.5700e-1, 11 pts)
- wave `run 1 Ib(Qexmod2) nrms`: error 2.715e-1 > limit 5.0e-3. nrms 2.715e-1, max 5.564e-1 (scale 5.6541e-2, 11 pts)
- wave `run 1 Ib(Qexmod2) max`: error 5.564e-1 > limit 5.0e-2. nrms 2.715e-1, max 5.564e-1 (scale 5.6541e-2, 11 pts)
- wave `run 1 Ic(Qexmod2) nrms`: error 1.469e-1 > limit 5.0e-3. nrms 1.469e-1, max 1.837e-1 (scale 7.4542e-2, 11 pts)
- wave `run 1 Ic(Qexmod2) max`: error 1.837e-1 > limit 5.0e-2. nrms 1.469e-1, max 1.837e-1 (scale 7.4542e-2, 11 pts)
- wave `run 1 Ie(Qexmod2) nrms`: error 2.421e-1 > limit 5.0e-3. nrms 2.421e-1, max 5.391e-1 (scale 3.6050e-2, 11 pts)
- wave `run 1 Ie(Qexmod2) max`: error 5.391e-1 > limit 5.0e-2. nrms 2.421e-1, max 5.391e-1 (scale 3.6050e-2, 11 pts)
- wave `run 1 Is(Qexmod2) nrms`: error 1.328e-1 > limit 5.0e-3. nrms 1.328e-1, max 1.638e-1 (scale 2.0845e-12, 11 pts)
- wave `run 1 Is(Qexmod2) max`: error 1.638e-1 > limit 5.0e-2. nrms 1.328e-1, max 1.638e-1 (scale 2.0845e-12, 11 pts)

### `coverage/models/mextram/mextram_dcauto1` (KnownDiff, **error**)

Known difference: unsupported: MEXTRAM (BJT level 504) not implemented

operating point: failed to converge (direct Newton, gmin stepping, source stepping and pseudo-transient all failed)


### `coverage/models/mos1/mos1_ac2` (KnownDiff, known-diff)

Known difference: unsupported: tt (bulk diode transit time) on MOS1 body diodes ignored in .ac

- wave `Ib(Mtt0) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 9.999e-1 (scale 1.2568e-10, 22 pts)
- wave `Ib(Mtt0) max`: error 9.999e-1 > limit 5.0e-2. nrms 2.407e-1, max 9.999e-1 (scale 1.2568e-10, 22 pts)
- wave `Ib(Mtt1) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 1.000e0 (scale 1.2566e-9, 22 pts)
- wave `Ib(Mtt1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.407e-1, max 1.000e0 (scale 1.2566e-9, 22 pts)
- wave `Ib(Mtt2) nrms`: error 2.407e-1 > limit 5.0e-3. nrms 2.407e-1, max 1.000e0 (scale 1.2566e-8, 22 pts)
- wave `Ib(Mtt2) max`: error 1.000e0 > limit 5.0e-2. nrms 2.407e-1, max 1.000e0 (scale 1.2566e-8, 22 pts)

### `coverage/models/mos1/mos1_dc7` (KnownDiff, known-diff)

Known difference: wrong-result: instance m does not scale the bulk-junction gmin leakage (LTspice: m*1.01e-12, ours 1.0e-12+...)

- wave `run 1 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 1 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 2 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 2 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 3 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 3 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 4 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0708e-10, 6 pts)
- wave `run 4 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0708e-10, 6 pts)
- wave `run 5 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.198e-1 (scale 2.0705e-10, 6 pts)
- wave `run 5 I(Vb) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.198e-1 (scale 2.0705e-10, 6 pts)
- wave `run 6 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.198e-1 (scale 2.0701e-10, 6 pts)
- wave `run 6 I(Vb) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.198e-1 (scale 2.0701e-10, 6 pts)

### `coverage/models/mos1/mos1_noise_af` (KnownDiff, known-diff)

Known difference: wrong-result: MOS1 without tox: flicker noise is 0 here (LTspice uses a nonzero default Cox)

- wave `run 1 v(M1.fid) nrms`: error 4.319e-1 > limit 5.0e-3. nrms 4.319e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 4.319e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1.fid) nrms`: error 2.528e-1 > limit 5.0e-3. nrms 2.528e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 2.528e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1) nrms`: error 4.305e-1 > limit 5.0e-3. nrms 4.305e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1) max`: error 9.983e-1 > limit 5.0e-2. nrms 4.305e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1) nrms`: error 3.218e-1 > limit 5.0e-3. nrms 3.218e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1) max`: error 9.983e-1 > limit 5.0e-2. nrms 3.218e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1) nrms`: error 2.521e-1 > limit 5.0e-3. nrms 2.521e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1) max`: error 9.983e-1 > limit 5.0e-2. nrms 2.521e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)

### `coverage/models/mos1/mos1_noise_gdsnoi` (KnownDiff, known-diff)

Known difference: wrong-result: MOS1 without tox: flicker noise is 0 here (LTspice uses a nonzero default Cox)

- wave `run 1 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1) nrms`: error 3.220e-1 > limit 5.0e-3. nrms 3.220e-1, max 9.986e-1 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1) max`: error 9.986e-1 > limit 5.0e-2. nrms 3.220e-1, max 9.986e-1 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1) nrms`: error 3.217e-1 > limit 5.0e-3. nrms 3.217e-1, max 9.980e-1 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1) max`: error 9.980e-1 > limit 5.0e-2. nrms 3.217e-1, max 9.980e-1 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1) nrms`: error 3.212e-1 > limit 5.0e-3. nrms 3.212e-1, max 9.971e-1 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1) max`: error 9.971e-1 > limit 5.0e-2. nrms 3.212e-1, max 9.971e-1 (scale 5.3814e-6, 26 pts)

### `coverage/models/mos1/mos1_noise_kf` (KnownDiff, known-diff)

Known difference: wrong-result: MOS1 without tox: flicker noise is 0 here (LTspice uses a nonzero default Cox)

- wave `run 1 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.7017e-7, 26 pts)
- wave `run 1 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.7017e-7, 26 pts)
- wave `run 2 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.7017e-4, 26 pts)
- wave `run 3 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.7017e-4, 26 pts)
- wave `run 1 v(M1) nrms`: error 2.944e-1 > limit 5.0e-3. nrms 2.944e-1, max 9.448e-1 (scale 1.7043e-7, 26 pts)
- wave `run 1 v(M1) max`: error 9.448e-1 > limit 5.0e-2. nrms 2.944e-1, max 9.448e-1 (scale 1.7043e-7, 26 pts)
- wave `run 2 v(M1) nrms`: error 3.218e-1 > limit 5.0e-3. nrms 3.218e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 2 v(M1) max`: error 9.983e-1 > limit 5.0e-2. nrms 3.218e-1, max 9.983e-1 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 9.999e-1 (scale 1.7017e-4, 26 pts)
- wave `run 3 v(M1) max`: error 9.999e-1 > limit 5.0e-2. nrms 3.228e-1, max 9.999e-1 (scale 1.7017e-4, 26 pts)

### `coverage/models/mos1/mos1_noise_nlev` (KnownDiff, known-diff)

Known difference: wrong-result: MOS1 without tox: flicker noise is 0 here (LTspice uses a nonzero default Cox)

- wave `run 1 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 6.8070e-4, 26 pts)
- wave `run 1 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 6.8070e-4, 26 pts)
- wave `run 2 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 2.1525e-4, 26 pts)
- wave `run 2 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 2.1525e-4, 26 pts)
- wave `run 3 v(M1.fid) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1.fid) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 5.3814e-6, 26 pts)
- wave `run 1 v(M1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 6.8070e-4, 26 pts)
- wave `run 1 v(M1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 6.8070e-4, 26 pts)
- wave `run 2 v(M1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 2.1525e-4, 26 pts)
- wave `run 2 v(M1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 2.1525e-4, 26 pts)
- wave `run 3 v(M1) nrms`: error 3.217e-1 > limit 5.0e-3. nrms 3.217e-1, max 9.980e-1 (scale 5.3814e-6, 26 pts)
- wave `run 3 v(M1) max`: error 9.980e-1 > limit 5.0e-2. nrms 3.217e-1, max 9.980e-1 (scale 5.3814e-6, 26 pts)

### `coverage/models/mos1/mos1_temp1` (KnownDiff, known-diff)

Known difference: unsupported: t_abs and t_rel_gobal model params (device temperature override) are ignored

- wave `run 1 I(Vb) nrms`: error 9.997e-1 > limit 5.0e-3. nrms 9.997e-1, max 9.997e-1 (scale 5.8772e-5, 21 pts)
- wave `run 1 I(Vb) max`: error 9.997e-1 > limit 5.0e-2. nrms 9.997e-1, max 9.997e-1 (scale 5.8772e-5, 21 pts)
- wave `run 2 I(Vb) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.0649e-3, 21 pts)
- wave `run 2 I(Vb) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.0649e-3, 21 pts)
- wave `run 3 I(Vb) nrms`: error 9.996e-1 > limit 5.0e-3. nrms 9.996e-1, max 9.996e-1 (scale 3.0014e-2, 21 pts)
- wave `run 3 I(Vb) max`: error 9.996e-1 > limit 5.0e-2. nrms 9.996e-1, max 9.996e-1 (scale 3.0014e-2, 21 pts)
- wave `run 1 I(Vd) nrms`: error 6.047e-2 > limit 5.0e-3. nrms 6.047e-2, max 1.368e-1 (scale 1.2973e-1, 21 pts)
- wave `run 1 I(Vd) max`: error 1.368e-1 > limit 5.0e-2. nrms 6.047e-2, max 1.368e-1 (scale 1.2973e-1, 21 pts)
- wave `run 2 I(Vd) nrms`: error 3.179e-2 > limit 5.0e-3. nrms 3.179e-2, max 7.386e-2 (scale 9.9622e-2, 21 pts)
- wave `run 2 I(Vd) max`: error 7.386e-2 > limit 5.0e-2. nrms 3.179e-2, max 7.386e-2 (scale 9.9622e-2, 21 pts)
- wave `run 3 I(Vd) nrms`: error 1.631e-1 > limit 5.0e-3. nrms 1.631e-1, max 1.657e-1 (scale 9.0724e-2, 21 pts)
- wave `run 3 I(Vd) max`: error 1.657e-1 > limit 5.0e-2. nrms 1.631e-1, max 1.657e-1 (scale 9.0724e-2, 21 pts)

### `coverage/models/mos1/mos1_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: tox=5n gate capacitance (Meyer) transient differs (5.3 V vs 0.5 V at edge)

- wave `V(dtox0) nrms`: error 2.380e-1 > limit 2.0e-2. nrms 2.380e-1, max 3.717e-1 (scale 7.1634e0, 1059 pts)
- wave `V(dtox2) nrms`: error 5.012e-2 > limit 2.0e-2. nrms 5.012e-2, max 7.837e-2 (scale 5.2380e0, 1059 pts)

### `coverage/models/mos2/mos2_dc1` (KnownDiff, known-diff)

Known difference: wrong-result: MOS2 lambda=0.3 saturation current 6.5x off

- wave `run 2 I(Vd) nrms`: error 5.168e-2 > limit 5.0e-3. nrms 5.168e-2, max 7.309e-2 (scale 2.4628e-3, 6 pts)
- wave `run 2 I(Vd) max`: error 7.309e-2 > limit 5.0e-2. nrms 5.168e-2, max 7.309e-2 (scale 2.4628e-3, 6 pts)
- wave `run 3 I(Vd) nrms`: error 7.051e-2 > limit 5.0e-3. nrms 7.051e-2, max 9.971e-2 (scale 3.3897e-2, 6 pts)
- wave `run 3 I(Vd) max`: error 9.971e-2 > limit 5.0e-2. nrms 7.051e-2, max 9.971e-2 (scale 3.3897e-2, 6 pts)
- wave `run 4 I(Vd) nrms`: error 7.147e-2 > limit 5.0e-3. nrms 7.147e-2, max 1.011e-1 (scale 1.0468e-1, 6 pts)
- wave `run 4 I(Vd) max`: error 1.011e-1 > limit 5.0e-2. nrms 7.147e-2, max 1.011e-1 (scale 1.0468e-1, 6 pts)
- wave `run 5 I(Vd) nrms`: error 7.155e-2 > limit 5.0e-3. nrms 7.155e-2, max 1.012e-1 (scale 2.1525e-1, 6 pts)
- wave `run 5 I(Vd) max`: error 1.012e-1 > limit 5.0e-2. nrms 7.155e-2, max 1.012e-1 (scale 2.1525e-1, 6 pts)
- wave `run 6 I(Vd) nrms`: error 7.153e-2 > limit 5.0e-3. nrms 7.153e-2, max 1.012e-1 (scale 3.6556e-1, 6 pts)
- wave `run 6 I(Vd) max`: error 1.012e-1 > limit 5.0e-2. nrms 7.153e-2, max 1.012e-1 (scale 3.6556e-1, 6 pts)
- wave `run 2 Id(Mlambda2) nrms`: error 1.179e-1 > limit 5.0e-3. nrms 1.179e-1, max 1.667e-1 (scale 1.0800e-3, 6 pts)
- wave `run 2 Id(Mlambda2) max`: error 1.667e-1 > limit 5.0e-2. nrms 1.179e-1, max 1.667e-1 (scale 1.0800e-3, 6 pts)

### `coverage/models/mos2/mos2_dc2` (KnownDiff, known-diff)

Known difference: wrong-result: MOS2 nsub=1e14 drain current 2x off

- wave `run 2 I(Vd) nrms`: error 6.822e-2 > limit 5.0e-3. nrms 6.822e-2, max 7.473e-2 (scale 1.3159e-4, 6 pts)
- wave `run 2 I(Vd) max`: error 7.473e-2 > limit 5.0e-2. nrms 6.822e-2, max 7.473e-2 (scale 1.3159e-4, 6 pts)
- wave `run 3 I(Vd) nrms`: error 5.144e-2 > limit 5.0e-3. nrms 5.144e-2, max 5.635e-2 (scale 4.2200e-3, 6 pts)
- wave `run 3 I(Vd) max`: error 5.635e-2 > limit 5.0e-2. nrms 5.144e-2, max 5.635e-2 (scale 4.2200e-3, 6 pts)
- wave `run 4 I(Vd) nrms`: error 4.652e-2 > limit 5.0e-3. nrms 4.652e-2, max 5.096e-2 (scale 1.5087e-2, 6 pts)
- wave `run 4 I(Vd) max`: error 5.096e-2 > limit 5.0e-2. nrms 4.652e-2, max 5.096e-2 (scale 1.5087e-2, 6 pts)
- wave `run 5 I(Vd) nrms`: error 4.519e-2 > limit 5.0e-3. nrms 4.519e-2, max 4.950e-2 (scale 3.2407e-2, 6 pts)
- wave `run 6 I(Vd) nrms`: error 4.484e-2 > limit 5.0e-3. nrms 4.484e-2, max 4.912e-2 (scale 5.5867e-2, 6 pts)
- wave `run 2 Id(Mnsub0) nrms`: error 2.158e-1 > limit 5.0e-3. nrms 2.158e-1, max 2.364e-1 (scale 4.1588e-5, 6 pts)
- wave `run 2 Id(Mnsub0) max`: error 2.364e-1 > limit 5.0e-2. nrms 2.158e-1, max 2.364e-1 (scale 4.1588e-5, 6 pts)
- wave `run 3 Id(Mnsub0) nrms`: error 2.237e-1 > limit 5.0e-3. nrms 2.237e-1, max 2.450e-1 (scale 9.7052e-4, 6 pts)
- wave `run 3 Id(Mnsub0) max`: error 2.450e-1 > limit 5.0e-2. nrms 2.237e-1, max 2.450e-1 (scale 9.7052e-4, 6 pts)

### `coverage/models/mos2/mos2_dc9` (KnownDiff, known-diff)

Known difference: wrong-result: instance m does not scale the bulk-junction gmin leakage

- wave `run 1 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 1 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 2 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 2 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 3 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 3 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 4 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0708e-10, 6 pts)
- wave `run 4 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0708e-10, 6 pts)
- wave `run 5 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.198e-1 (scale 2.0705e-10, 6 pts)
- wave `run 5 I(Vb) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.198e-1 (scale 2.0705e-10, 6 pts)
- wave `run 6 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.198e-1 (scale 2.0701e-10, 6 pts)
- wave `run 6 I(Vb) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.198e-1 (scale 2.0701e-10, 6 pts)

### `coverage/models/mos2/mos2_noise_nlev` (KnownDiff, known-diff)

Known difference: wrong-result: nlev=1 flicker noise sqrt(10) factor off

- wave `run 2 v(M1.fid) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(M1.fid) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(M1) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(M1) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(onoise) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(onoise) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(inoise) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 7.6104e-5, 26 pts)
- wave `run 2 v(inoise) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 7.6104e-5, 26 pts)

### `coverage/models/mos2/mos2_temp1` (KnownDiff, known-diff)

Known difference: unsupported: t_measured on MOS2 handled differently (Id 12% off, bulk leakage 94x)

- wave `run 3 I(Vb) nrms`: error 1.585e-2 > limit 5.0e-3. nrms 1.585e-2, max 1.585e-2 (scale 1.1019e-5, 21 pts)
- wave `run 1 I(Vd) nrms`: error 5.422e-3 > limit 5.0e-3. nrms 5.422e-3, max 1.228e-2 (scale 1.4568e-1, 21 pts)
- wave `run 2 I(Vd) nrms`: error 5.140e-3 > limit 5.0e-3. nrms 5.140e-3, max 1.163e-2 (scale 1.0575e-1, 21 pts)
- wave `run 2 Ib(Mtmeasured0) nrms`: error 3.762e-1 > limit 5.0e-3. nrms 3.762e-1, max 3.762e-1 (scale 5.0200e-12, 21 pts)
- wave `run 2 Ib(Mtmeasured0) max`: error 3.762e-1 > limit 5.0e-2. nrms 3.762e-1, max 3.762e-1 (scale 5.0200e-12, 21 pts)
- wave `run 3 Ib(Mtmeasured0) nrms`: error 9.418e1 > limit 5.0e-3. nrms 9.418e1, max 9.418e1 (scale 1.8943e-9, 21 pts)
- wave `run 3 Ib(Mtmeasured0) max`: error 9.418e1 > limit 5.0e-2. nrms 9.418e1, max 9.418e1 (scale 1.8943e-9, 21 pts)
- wave `run 3 Ib(Mtmeasured1) nrms`: error 9.604e-1 > limit 5.0e-3. nrms 9.604e-1, max 9.604e-1 (scale 1.8943e-9, 21 pts)
- wave `run 3 Ib(Mtmeasured1) max`: error 9.604e-1 > limit 5.0e-2. nrms 9.604e-1, max 9.604e-1 (scale 1.8943e-9, 21 pts)
- wave `run 3 Ib(Mtmeasured2) nrms`: error 9.970e-1 > limit 5.0e-3. nrms 9.970e-1, max 9.970e-1 (scale 1.8943e-9, 21 pts)
- wave `run 3 Ib(Mtmeasured2) max`: error 9.970e-1 > limit 5.0e-2. nrms 9.970e-1, max 9.970e-1 (scale 1.8943e-9, 21 pts)
- wave `run 1 Id(Mtmeasured0) nrms`: error 5.513e-2 > limit 5.0e-3. nrms 5.513e-2, max 1.248e-1 (scale 5.9922e-3, 21 pts)

### `coverage/models/mos2/mos2_tran_cgdo` (KnownDiff, known-diff)

Known difference: wrong-result: MOS2 transient (Meyer gate caps) differs even for the base card

- wave `V(dbase) nrms`: error 3.947e-2 > limit 2.0e-2. nrms 3.947e-2, max 6.040e-2 (scale 5.2821e0, 1052 pts)

### `coverage/models/mos2/mos2_tran_cgso` (KnownDiff, known-diff)

Known difference: wrong-result: MOS2 transient (Meyer gate caps) differs even for the base card

- wave `V(dbase) nrms`: error 2.751e-2 > limit 2.0e-2. nrms 2.751e-2, max 5.180e-2 (scale 5.2514e0, 1063 pts)
- wave `V(dcgso1) nrms`: error 2.325e-2 > limit 2.0e-2. nrms 2.325e-2, max 3.757e-2 (scale 5.0239e0, 1063 pts)

### `coverage/models/mos2/mos2_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: MOS2 transient (Meyer gate caps) differs even for the base card

- wave `V(dbase) nrms`: error 2.342e-2 > limit 2.0e-2. nrms 2.342e-2, max 4.632e-2 (scale 5.0155e0, 1063 pts)
- wave `V(dtox0) nrms`: error 1.029e-1 > limit 2.0e-2. nrms 1.029e-1, max 2.238e-1 (scale 6.1182e0, 1063 pts)
- wave `V(dtox1) nrms`: error 4.789e-2 > limit 2.0e-2. nrms 4.789e-2, max 1.711e-1 (scale 5.6183e0, 1063 pts)
- wave `V(dtox2) nrms`: error 2.118e-2 > limit 2.0e-2. nrms 2.118e-2, max 8.272e-2 (scale 5.1824e0, 1063 pts)

### `coverage/models/mos3/mos3_dc9` (KnownDiff, known-diff)

Known difference: wrong-result: instance m does not scale the bulk-junction gmin leakage

- wave `run 1 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 1 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 2 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 2 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 3 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 3 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0709e-10, 6 pts)
- wave `run 4 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.197e-1 (scale 2.0708e-10, 6 pts)
- wave `run 4 I(Vb) max`: error 2.197e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.197e-1 (scale 2.0708e-10, 6 pts)
- wave `run 5 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.198e-1 (scale 2.0705e-10, 6 pts)
- wave `run 5 I(Vb) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.198e-1 (scale 2.0705e-10, 6 pts)
- wave `run 6 I(Vb) nrms`: error 1.511e-1 > limit 5.0e-3. nrms 1.511e-1, max 2.198e-1 (scale 2.0701e-10, 6 pts)
- wave `run 6 I(Vb) max`: error 2.198e-1 > limit 5.0e-2. nrms 1.511e-1, max 2.198e-1 (scale 2.0701e-10, 6 pts)

### `coverage/models/mos3/mos3_noise_gdsnoi` (KnownDiff, known-diff)

Known difference: wrong-result: MOS3 thermal noise sid with gdsnoi differs (different channel-noise formula)

- wave `run 1 v(M1.sid) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 7.7428e-9, 26 pts)
- wave `run 1 v(M1.sid) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 7.7428e-9, 26 pts)
- wave `run 2 v(M1.sid) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.0950e-8, 26 pts)
- wave `run 2 v(M1.sid) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.0950e-8, 26 pts)
- wave `run 3 v(M1.sid) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.5486e-8, 26 pts)
- wave `run 3 v(M1.sid) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.5486e-8, 26 pts)

### `coverage/models/mos3/mos3_noise_nlev` (KnownDiff, known-diff)

Known difference: wrong-result: nlev=1 flicker 2.16x off; nlev=3 thermal sid differs

- wave `run 3 v(M1.sid) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.0950e-8, 26 pts)
- wave `run 3 v(M1.sid) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.0950e-8, 26 pts)
- wave `run 2 v(M1.fid) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(M1.fid) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(M1) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(M1) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(onoise) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(onoise) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 1.5221e-4, 26 pts)
- wave `run 2 v(inoise) nrms`: error 6.980e-1 > limit 5.0e-3. nrms 6.980e-1, max 2.162e0 (scale 7.6104e-5, 26 pts)
- wave `run 2 v(inoise) max`: error 2.162e0 > limit 5.0e-2. nrms 6.980e-1, max 2.162e0 (scale 7.6104e-5, 26 pts)

### `coverage/models/mos3/mos3_temp1` (KnownDiff, known-diff)

Known difference: unsupported: t_abs and t_rel_gobal model params (device temperature override) are ignored

- wave `run 1 I(Vb) nrms`: error 9.997e-1 > limit 5.0e-3. nrms 9.997e-1, max 9.997e-1 (scale 5.8772e-5, 21 pts)
- wave `run 1 I(Vb) max`: error 9.997e-1 > limit 5.0e-2. nrms 9.997e-1, max 9.997e-1 (scale 5.8772e-5, 21 pts)
- wave `run 2 I(Vb) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 1.0649e-3, 21 pts)
- wave `run 2 I(Vb) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 1.0649e-3, 21 pts)
- wave `run 3 I(Vb) nrms`: error 9.996e-1 > limit 5.0e-3. nrms 9.996e-1, max 9.996e-1 (scale 3.0014e-2, 21 pts)
- wave `run 3 I(Vb) max`: error 9.996e-1 > limit 5.0e-2. nrms 9.996e-1, max 9.996e-1 (scale 3.0014e-2, 21 pts)
- wave `run 1 I(Vd) nrms`: error 6.047e-2 > limit 5.0e-3. nrms 6.047e-2, max 1.368e-1 (scale 1.2973e-1, 21 pts)
- wave `run 1 I(Vd) max`: error 1.368e-1 > limit 5.0e-2. nrms 6.047e-2, max 1.368e-1 (scale 1.2973e-1, 21 pts)
- wave `run 2 I(Vd) nrms`: error 3.179e-2 > limit 5.0e-3. nrms 3.179e-2, max 7.386e-2 (scale 9.9622e-2, 21 pts)
- wave `run 2 I(Vd) max`: error 7.386e-2 > limit 5.0e-2. nrms 3.179e-2, max 7.386e-2 (scale 9.9622e-2, 21 pts)
- wave `run 3 I(Vd) nrms`: error 1.631e-1 > limit 5.0e-3. nrms 1.631e-1, max 1.657e-1 (scale 9.0724e-2, 21 pts)
- wave `run 3 I(Vd) max`: error 1.657e-1 > limit 5.0e-2. nrms 1.631e-1, max 1.657e-1 (scale 9.0724e-2, 21 pts)

### `coverage/models/mos3/mos3_tran_cgdo` (KnownDiff, known-diff)

Known difference: wrong-result: MOS3 transient (Meyer gate caps) differs even for the base card

- wave `V(dbase) nrms`: error 3.947e-2 > limit 2.0e-2. nrms 3.947e-2, max 6.040e-2 (scale 5.2821e0, 1052 pts)

### `coverage/models/mos3/mos3_tran_cgso` (KnownDiff, known-diff)

Known difference: wrong-result: MOS3 transient (Meyer gate caps) differs even for the base card

- wave `V(dbase) nrms`: error 2.751e-2 > limit 2.0e-2. nrms 2.751e-2, max 5.180e-2 (scale 5.2514e0, 1063 pts)
- wave `V(dcgso1) nrms`: error 2.325e-2 > limit 2.0e-2. nrms 2.325e-2, max 3.757e-2 (scale 5.0239e0, 1063 pts)

### `coverage/models/mos3/mos3_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: MOS3 transient (Meyer gate caps) differs even for the base card

- wave `V(dbase) nrms`: error 2.342e-2 > limit 2.0e-2. nrms 2.342e-2, max 4.632e-2 (scale 5.0155e0, 1063 pts)
- wave `V(dtox0) nrms`: error 1.029e-1 > limit 2.0e-2. nrms 1.029e-1, max 2.238e-1 (scale 6.1182e0, 1063 pts)
- wave `V(dtox1) nrms`: error 4.789e-2 > limit 2.0e-2. nrms 4.789e-2, max 1.711e-1 (scale 5.6183e0, 1063 pts)
- wave `V(dtox2) nrms`: error 2.118e-2 > limit 2.0e-2. nrms 2.118e-2, max 8.272e-2 (scale 5.1824e0, 1063 pts)

### `coverage/models/mos6/mos6_temp1` (KnownDiff, known-diff)

Known difference: unsupported: t_abs and t_rel_gobal model params (device temperature override) are ignored

- wave `run 1 I(Vb) nrms`: error 9.997e-1 > limit 5.0e-3. nrms 9.997e-1, max 9.997e-1 (scale 3.1060e-3, 21 pts)
- wave `run 1 I(Vb) max`: error 9.997e-1 > limit 5.0e-2. nrms 9.997e-1, max 9.997e-1 (scale 3.1060e-3, 21 pts)
- wave `run 2 I(Vb) nrms`: error 1.000e0 > limit 5.0e-3. nrms 1.000e0, max 1.000e0 (scale 5.0439e-2, 21 pts)
- wave `run 2 I(Vb) max`: error 1.000e0 > limit 5.0e-2. nrms 1.000e0, max 1.000e0 (scale 5.0439e-2, 21 pts)
- wave `run 3 I(Vb) nrms`: error 9.993e-1 > limit 5.0e-3. nrms 9.993e-1, max 9.993e-1 (scale 1.2339e0, 21 pts)
- wave `run 3 I(Vb) max`: error 9.993e-1 > limit 5.0e-2. nrms 9.993e-1, max 9.993e-1 (scale 1.2339e0, 21 pts)
- wave `run 1 I(Vd) nrms`: error 5.097e-2 > limit 5.0e-3. nrms 5.097e-2, max 9.678e-2 (scale 6.4320e-2, 21 pts)
- wave `run 1 I(Vd) max`: error 9.678e-2 > limit 5.0e-2. nrms 5.097e-2, max 9.678e-2 (scale 6.4320e-2, 21 pts)
- wave `run 2 I(Vd) nrms`: error 4.441e-1 > limit 5.0e-3. nrms 4.441e-1, max 4.644e-1 (scale 8.7143e-2, 21 pts)
- wave `run 2 I(Vd) max`: error 4.644e-1 > limit 5.0e-2. nrms 4.441e-1, max 4.644e-1 (scale 8.7143e-2, 21 pts)
- wave `run 3 I(Vd) nrms`: error 9.646e-1 > limit 5.0e-3. nrms 9.646e-1, max 9.649e-1 (scale 1.0224e0, 21 pts)
- wave `run 3 I(Vd) max`: error 9.649e-1 > limit 5.0e-2. nrms 9.646e-1, max 9.649e-1 (scale 1.0224e0, 21 pts)

### `coverage/models/mos6/mos6_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: MOS6 tox=10n/30n gate-cap transient differs

- wave `V(dtox0) nrms`: error 1.935e-1 > limit 2.0e-2. nrms 1.935e-1, max 5.599e-1 (scale 6.9501e0, 1088 pts)
- wave `V(dtox1) nrms`: error 9.211e-2 > limit 2.0e-2. nrms 9.211e-2, max 2.643e-1 (scale 5.8691e0, 1088 pts)
- wave `V(dtox2) nrms`: error 3.673e-2 > limit 2.0e-2. nrms 3.673e-2, max 1.089e-1 (scale 5.2824e0, 1088 pts)

### `coverage/models/res/res_noise_af` (KnownDiff, known-diff)

Known difference: unsupported: resistor flicker noise (kf/af, v(R.fid)) not modelled; noise vectors v(R.r)/v(R.fid) missing

- struct `v(R1.r)`: error inf > limit 0.0e0. variable missing
- struct `v(R1.fid)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 3.5355e-3, 26 pts)
- wave `run 1 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 3.5355e-3, 26 pts)
- wave `run 2 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 3 v(R1) nrms`: error 3.222e-1 > limit 5.0e-3. nrms 3.222e-1, max 9.988e-1 (scale 1.7678e-6, 26 pts)
- wave `run 3 v(R1) max`: error 9.988e-1 > limit 5.0e-2. nrms 3.222e-1, max 9.988e-1 (scale 1.7678e-6, 26 pts)
- wave `run 1 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 3.5355e-3, 26 pts)
- wave `run 1 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 3.5355e-3, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)

### `coverage/models/res/res_noise_ef` (KnownDiff, known-diff)

Known difference: unsupported: resistor flicker noise (ef) not modelled

- struct `v(R1.r)`: error inf > limit 0.0e0. variable missing
- struct `v(R1.fid)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(R1) nrms`: error 4.319e-1 > limit 5.0e-3. nrms 4.319e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 1 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 4.319e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 3 v(R1) nrms`: error 2.528e-1 > limit 5.0e-3. nrms 2.528e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 3 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 2.528e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 1 v(onoise) nrms`: error 4.319e-1 > limit 5.0e-3. nrms 4.319e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 1 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 4.319e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)

### `coverage/models/res/res_noise_ipnoise` (KnownDiff, known-diff)

Known difference: small-diff: instance noise=0: noise vector set differs (LTspice drops v(R1))

- struct `raw vectors`: error inf > limit 0.0e0. ours [frequency:frequency gain:gain v(R1):voltage v(R2):voltage v(onoise):voltage v(inoise):voltage] vs LTspice [frequency:frequency gain:gain v(R2):voltage v(R1):voltage v(onoise):voltage v(inoise):voltage]

### `coverage/models/res/res_noise_kf` (KnownDiff, known-diff)

Known difference: unsupported: resistor flicker noise (kf) not modelled

- struct `v(R1.r)`: error inf > limit 0.0e0. variable missing
- struct `v(R1.fid)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(R1) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.997e-1 (scale 7.9057e-6, 26 pts)
- wave `run 1 v(R1) max`: error 9.997e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.997e-1 (scale 7.9057e-6, 26 pts)
- wave `run 2 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 3 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-4, 26 pts)
- wave `run 3 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-4, 26 pts)
- wave `run 1 v(onoise) nrms`: error 3.226e-1 > limit 5.0e-3. nrms 3.226e-1, max 9.996e-1 (scale 7.9057e-6, 26 pts)
- wave `run 1 v(onoise) max`: error 9.996e-1 > limit 5.0e-2. nrms 3.226e-1, max 9.996e-1 (scale 7.9057e-6, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)
- wave `run 2 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e-5, 26 pts)

### `coverage/models/res/res_noise_lf` (KnownDiff, known-diff)

Known difference: unsupported: resistor flicker noise (lf) not modelled

- struct `v(R1.r)`: error inf > limit 0.0e0. variable missing
- struct `v(R1.fid)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.4059e-3, 26 pts)
- wave `run 1 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.4059e-3, 26 pts)
- wave `run 2 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 2.5000e-2, 26 pts)
- wave `run 2 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 2.5000e-2, 26 pts)
- wave `run 3 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 7.9057e0, 26 pts)
- wave `run 3 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 7.9057e0, 26 pts)
- wave `run 1 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.4059e-3, 26 pts)
- wave `run 1 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.4059e-3, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 2.5000e-2, 26 pts)
- wave `run 2 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 2.5000e-2, 26 pts)

### `coverage/models/res/res_noise_noise` (KnownDiff, known-diff)

Known difference: unsupported: RES model noise=0 (noiseless) ignored; vector set differs

- wave `run 1 v(R1) nrms`: error 2.036e3 > limit 5.0e-3. nrms 2.036e3, max 2.036e3 (scale 1.0000e-12, 26 pts)
- wave `run 1 v(R1) max`: error 2.036e3 > limit 5.0e-2. nrms 2.036e3, max 2.036e3 (scale 1.0000e-12, 26 pts)
- wave `run 1 v(onoise) nrms`: error 4.142e-1 > limit 5.0e-3. nrms 4.142e-1, max 4.142e-1 (scale 2.0357e-9, 26 pts)
- wave `run 1 v(onoise) max`: error 4.142e-1 > limit 5.0e-2. nrms 4.142e-1, max 4.142e-1 (scale 2.0357e-9, 26 pts)
- wave `run 1 v(inoise) nrms`: error 4.142e-1 > limit 5.0e-3. nrms 4.142e-1, max 4.142e-1 (scale 4.0714e-9, 26 pts)
- wave `run 1 v(inoise) max`: error 4.142e-1 > limit 5.0e-2. nrms 4.142e-1, max 4.142e-1 (scale 4.0714e-9, 26 pts)
- struct `raw vectors`: error inf > limit 0.0e0. ours [frequency:frequency gain:gain v(R1):voltage v(R2):voltage v(onoise):voltage v(inoise):voltage] vs LTspice [frequency:frequency gain:gain v(R2):voltage v(R1):voltage v(onoise):voltage v(inoise):voltage]

### `coverage/models/res/res_noise_wf` (KnownDiff, known-diff)

Known difference: unsupported: resistor flicker noise (wf) not modelled

- struct `v(R1.r)`: error inf > limit 0.0e0. variable missing
- struct `v(R1.fid)`: error inf > limit 0.0e0. variable missing
- wave `run 1 v(R1) nrms`: error 3.227e-1 > limit 5.0e-3. nrms 3.227e-1, max 9.997e-1 (scale 6.6479e-6, 26 pts)
- wave `run 1 v(R1) max`: error 9.997e-1 > limit 5.0e-2. nrms 3.227e-1, max 9.997e-1 (scale 6.6479e-6, 26 pts)
- wave `run 2 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.7678e-4, 26 pts)
- wave `run 2 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.7678e-4, 26 pts)
- wave `run 3 v(R1) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.2500e-1, 26 pts)
- wave `run 3 v(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.2500e-1, 26 pts)
- wave `run 1 v(onoise) nrms`: error 3.226e-1 > limit 5.0e-3. nrms 3.226e-1, max 9.996e-1 (scale 6.6479e-6, 26 pts)
- wave `run 1 v(onoise) max`: error 9.996e-1 > limit 5.0e-2. nrms 3.226e-1, max 9.996e-1 (scale 6.6479e-6, 26 pts)
- wave `run 2 v(onoise) nrms`: error 3.228e-1 > limit 5.0e-3. nrms 3.228e-1, max 1.000e0 (scale 1.7678e-4, 26 pts)
- wave `run 2 v(onoise) max`: error 1.000e0 > limit 5.0e-2. nrms 3.228e-1, max 1.000e0 (scale 1.7678e-4, 26 pts)

### `coverage/models/res/res_temp3` (KnownDiff, known-diff)

Known difference: unsupported: resistor instance tc2= (without tc1) ignored

- wave `run 1 I(Riptc20) nrms`: error 3.549e-1 > limit 5.0e-3. nrms 3.549e-1, max 4.489e-1 (scale 3.6291e-3, 2 pts)
- wave `run 1 I(Riptc20) max`: error 4.489e-1 > limit 5.0e-2. nrms 3.549e-1, max 4.489e-1 (scale 3.6291e-3, 2 pts)
- wave `run 3 I(Riptc20) nrms`: error 7.593e-1 > limit 5.0e-3. nrms 7.593e-1, max 9.604e-1 (scale 5.0505e-2, 2 pts)
- wave `run 3 I(Riptc20) max`: error 9.604e-1 > limit 5.0e-2. nrms 7.593e-1, max 9.604e-1 (scale 5.0505e-2, 2 pts)
- wave `run 1 I(Riptc21) nrms`: error 3.549e-2 > limit 5.0e-3. nrms 3.549e-2, max 4.489e-2 (scale 1.9141e-3, 2 pts)
- wave `run 3 I(Riptc21) nrms`: error 7.593e-2 > limit 5.0e-3. nrms 7.593e-2, max 9.604e-2 (scale 1.8248e-3, 2 pts)
- wave `run 3 I(Riptc21) max`: error 9.604e-2 > limit 5.0e-2. nrms 7.593e-2, max 9.604e-2 (scale 1.8248e-3, 2 pts)
- wave `run 1 I(Riptc22) nrms`: error 3.549e-1 > limit 5.0e-3. nrms 3.549e-1, max 4.489e-1 (scale 1.3804e-3, 2 pts)
- wave `run 1 I(Riptc22) max`: error 4.489e-1 > limit 5.0e-2. nrms 3.549e-1, max 4.489e-1 (scale 1.3804e-3, 2 pts)
- wave `run 3 I(Riptc22) nrms`: error 7.593e-1 > limit 5.0e-3. nrms 7.593e-1, max 9.604e-1 (scale 1.0202e-3, 2 pts)
- wave `run 3 I(Riptc22) max`: error 9.604e-1 > limit 5.0e-2. nrms 7.593e-1, max 9.604e-1 (scale 1.0202e-3, 2 pts)
- wave `run 1 I(V1) nrms`: error 9.752e-3 > limit 5.0e-3. nrms 9.752e-3, max 1.234e-2 (scale 7.4867e-2, 2 pts)

### `coverage/models/res/res_temp4` (KnownDiff, known-diff)

Known difference: unsupported: resistor instance mfact/mfactor (aliases of m) ignored

- wave `run 1 I(Ripmfact0) nrms`: error 3.953e-1 > limit 5.0e-3. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 1 I(Ripmfact0) max`: error 5.000e-1 > limit 5.0e-2. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 2 I(Ripmfact0) nrms`: error 3.953e-1 > limit 5.0e-3. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 2 I(Ripmfact0) max`: error 5.000e-1 > limit 5.0e-2. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 3 I(Ripmfact0) nrms`: error 3.953e-1 > limit 5.0e-3. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 3 I(Ripmfact0) max`: error 5.000e-1 > limit 5.0e-2. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 1 I(Ripmfact1) nrms`: error 3.953e-1 > limit 5.0e-3. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 1 I(Ripmfact1) max`: error 5.000e-1 > limit 5.0e-2. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 2 I(Ripmfact1) nrms`: error 3.953e-1 > limit 5.0e-3. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 2 I(Ripmfact1) max`: error 5.000e-1 > limit 5.0e-2. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 3 I(Ripmfact1) nrms`: error 3.953e-1 > limit 5.0e-3. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)
- wave `run 3 I(Ripmfact1) max`: error 5.000e-1 > limit 5.0e-2. nrms 3.953e-1, max 5.000e-1 (scale 4.0000e-3, 2 pts)

### `coverage/models/sw/sw_dc` (KnownDiff, known-diff)

Known difference: small-diff: in .dc the SW switch is on at exactly V=vt (sweep point 0.5 with vt=0.5); LTspice keeps it off (strict >)

- wave `V(nbase) nrms`: error 9.940e-2 > limit 5.0e-3. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nbase) max`: error 9.990e-1 > limit 5.0e-2. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nilimit0) nrms`: error 9.861e-3 > limit 5.0e-3. nrms 9.861e-3, max 9.910e-2 (scale 9.9900e-1, 101 pts)
- wave `V(nilimit0) max`: error 9.910e-2 > limit 5.0e-2. nrms 9.861e-3, max 9.910e-2 (scale 9.9900e-1, 101 pts)
- wave `V(nilimit1) nrms`: error 9.940e-2 > limit 5.0e-3. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nilimit1) max`: error 9.990e-1 > limit 5.0e-2. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nilimit2) nrms`: error 9.940e-2 > limit 5.0e-3. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nilimit2) max`: error 9.990e-1 > limit 5.0e-2. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nron0) nrms`: error 9.950e-2 > limit 5.0e-3. nrms 9.950e-2, max 1.000e0 (scale 9.9900e-1, 101 pts)
- wave `V(nron0) max`: error 1.000e0 > limit 5.0e-2. nrms 9.950e-2, max 1.000e0 (scale 9.9900e-1, 101 pts)
- wave `V(nron1) nrms`: error 9.940e-2 > limit 5.0e-3. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)
- wave `V(nron1) max`: error 9.990e-1 > limit 5.0e-2. nrms 9.940e-2, max 9.990e-1 (scale 9.9900e-1, 101 pts)

### `coverage/models/sw/sw_tran_lser` (KnownDiff, known-diff)

Known difference: unsupported: SW lser=1m series inductance: LTspice output rings to 1.5 V at turn-off, ours ignores lser

- wave `V(nlser2) nrms`: error 5.404e-2 > limit 2.0e-2. nrms 5.404e-2, max 3.412e-1 (scale 1.5164e0, 2027 pts)

### `coverage/models/sw/sw_tran_vh` (KnownDiff, known-diff)

Known difference: small-diff: SW vh=0.5: control reaches exactly vt+vh=1 V at 0.6 ms; LTspice turns on there, ours a step later

- wave `V(nvh2) nrms`: error 2.225e-2 > limit 2.0e-2. nrms 2.225e-2, max 9.632e-1 (scale 9.9900e-1, 2027 pts)

### `coverage/models/sw_oneway/sw_oneway_tran_epsilon` (KnownDiff, known-diff)

Known difference: wrong-result: SW level=2 epsilon=1e-3: ours sits half-on (0.48 V) for 1 ms where LTspice is fully off (1 V)

- wave `V(nepsilon0) nrms`: error 7.021e-1 > limit 2.0e-2. nrms 7.021e-1, max 9.988e-1 (scale 1.0000e0, 2021 pts)
- wave `V(nepsilon1) nrms`: error 7.021e-1 > limit 2.0e-2. nrms 7.021e-1, max 9.988e-1 (scale 1.0000e0, 2021 pts)
- wave `V(nepsilon2) nrms`: error 7.021e-1 > limit 2.0e-2. nrms 7.021e-1, max 9.988e-1 (scale 1.0000e0, 2021 pts)
- op `V(nepsilon0)`: error 1.191e-3 > limit 1.0e-3. ours 0.9988092061883552+0i vs LTspice 0.999999999+0i
- op `V(nepsilon1)`: error 1.191e-3 > limit 1.0e-3. ours 0.9988092061883552+0i vs LTspice 0.999999999+0i
- op `V(nepsilon2)`: error 1.191e-3 > limit 1.0e-3. ours 0.9988092061883552+0i vs LTspice 0.999999999+0i

### `coverage/models/types/types_igbt` (KnownDiff, known-diff)

Known difference: wrong-result: IGBT reverse conduction (Vc=-15 V) and PIGBT differ: LTspice 9.5 A, ours ~0

- wave `run 1 I(Vc) nrms`: error 2.505e-1 > limit 5.0e-3. nrms 2.505e-1, max 6.026e-1 (scale 8.0218e1, 31 pts)
- wave `run 1 I(Vc) max`: error 6.026e-1 > limit 5.0e-2. nrms 2.505e-1, max 6.026e-1 (scale 8.0218e1, 31 pts)
- wave `run 2 I(Vc) nrms`: error 3.812e-1 > limit 5.0e-3. nrms 3.812e-1, max 7.931e-1 (scale 5.5310e1, 31 pts)
- wave `run 2 I(Vc) max`: error 7.931e-1 > limit 5.0e-2. nrms 3.812e-1, max 7.931e-1 (scale 5.5310e1, 31 pts)
- wave `run 3 I(Vc) nrms`: error 5.700e-1 > limit 5.0e-3. nrms 5.700e-1, max 9.964e-1 (scale 2.9037e1, 31 pts)
- wave `run 3 I(Vc) max`: error 9.964e-1 > limit 5.0e-2. nrms 5.700e-1, max 9.964e-1 (scale 2.9037e1, 31 pts)
- wave `run 4 I(Vc) nrms`: error 6.288e-1 > limit 5.0e-3. nrms 6.288e-1, max 1.000e0 (scale 9.5328e0, 31 pts)
- wave `run 4 I(Vc) max`: error 1.000e0 > limit 5.0e-2. nrms 6.288e-1, max 1.000e0 (scale 9.5328e0, 31 pts)
- struct `I(cdg:Z1)`: error inf > limit 0.0e0. variable missing
- struct `I(cdg:Z2)`: error inf > limit 0.0e0. variable missing
- struct `I(cdg:Z3)`: error inf > limit 0.0e0. variable missing
- wave `run 1 Ic(Z1) nrms`: error 3.354e-2 > limit 5.0e-3. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)

### `coverage/models/types/types_jfet_mesfet` (KnownDiff, known-diff)

Known difference: small-diff: source current Is(J1)/Is(Z1) at exactly Vds=0 differs (LTspice 2.9 mA/7.7 mA, ours 0)

- wave `run 4 Is(J1) nrms`: error 1.351e-1 > limit 5.0e-3. nrms 1.351e-1, max 6.754e-1 (scale 4.2545e-3, 25 pts)
- wave `run 4 Is(J1) max`: error 6.754e-1 > limit 5.0e-2. nrms 1.351e-1, max 6.754e-1 (scale 4.2545e-3, 25 pts)
- wave `run 4 Is(Z1) nrms`: error 1.498e-1 > limit 5.0e-3. nrms 1.498e-1, max 7.491e-1 (scale 1.0261e-2, 25 pts)
- wave `run 4 Is(Z1) max`: error 7.491e-1 > limit 5.0e-2. nrms 1.498e-1, max 7.491e-1 (scale 1.0261e-2, 25 pts)

### `coverage/models/types/types_switch` (KnownDiff, known-diff)

Known difference: wrong-result: ISWITCH(ion=1m ioff=0) stays on where LTspice is off (same as csw_tran_ion)

- wave `V(n5) nrms`: error 2.997e-1 > limit 2.0e-2. nrms 2.997e-1, max 9.990e-1 (scale 9.9900e-1, 2027 pts)
- wave `I(R5) nrms`: error 2.997e-1 > limit 2.0e-2. nrms 2.997e-1, max 9.990e-1 (scale 9.9900e-4, 2027 pts)
- wave `I(V1) nrms`: error 6.027e-2 > limit 2.0e-2. nrms 6.027e-2, max 2.119e-1 (scale 4.9950e-3, 2027 pts)
- wave `I(W5) nrms`: error 2.997e-1 > limit 2.0e-2. nrms 2.997e-1, max 9.990e-1 (scale 9.9900e-4, 2027 pts)

### `coverage/models/types/types_vdmos` (KnownDiff, known-diff)

Known difference: wrong-result: VDMOS(pchannel ...) treated as p-channel here and blows up (8.6e12 A); LTspice does not recognise pchannel

- wave `run 1 I(Edp) nrms`: error 8.729e12 > limit 5.0e-3. nrms 8.729e12, max 1.583e13 (scale 5.4164e-1, 15 pts)
- wave `run 1 I(Edp) max`: error 1.583e13 > limit 5.0e-2. nrms 8.729e12, max 1.583e13 (scale 5.4164e-1, 15 pts)
- wave `run 2 I(Edp) nrms`: error 4.800e12 > limit 5.0e-3. nrms 4.800e12, max 8.702e12 (scale 9.8501e-1, 15 pts)
- wave `run 2 I(Edp) max`: error 8.702e12 > limit 5.0e-2. nrms 4.800e12, max 8.702e12 (scale 9.8501e-1, 15 pts)
- wave `run 3 I(Edp) nrms`: error 2.481e11 > limit 5.0e-3. nrms 2.481e11, max 4.498e11 (scale 1.9058e1, 15 pts)
- wave `run 3 I(Edp) max`: error 4.498e11 > limit 5.0e-2. nrms 2.481e11, max 4.498e11 (scale 1.9058e1, 15 pts)
- wave `run 4 I(Edp) nrms`: error 5.182e10 > limit 5.0e-3. nrms 5.182e10, max 9.394e10 (scale 9.1245e1, 15 pts)
- wave `run 4 I(Edp) max`: error 9.394e10 > limit 5.0e-2. nrms 5.182e10, max 9.394e10 (scale 9.1245e1, 15 pts)
- wave `run 5 I(Edp) nrms`: error 2.255e10 > limit 5.0e-3. nrms 2.255e10, max 4.088e10 (scale 2.0968e2, 15 pts)
- wave `run 5 I(Edp) max`: error 4.088e10 > limit 5.0e-2. nrms 2.255e10, max 4.088e10 (scale 2.0968e2, 15 pts)
- wave `run 1 Id(MV6) nrms`: error 1.746e13 > limit 5.0e-3. nrms 1.746e13, max 3.165e13 (scale 2.7082e-1, 15 pts)
- wave `run 1 Id(MV6) max`: error 3.165e13 > limit 5.0e-2. nrms 1.746e13, max 3.165e13 (scale 2.7082e-1, 15 pts)

### `coverage/models/vbic/vbic_ac5` (KnownDiff, known-diff)

Known difference: wrong-result: VBIC instance area=0.1 in .ac: LTspice small-signal currents 10x ours (area not applied in AC there?)

- wave `Ib(Qiparea0) nrms`: error 4.322e-1 > limit 5.0e-3. nrms 4.322e-1, max 9.000e-1 (scale 1.6300e-2, 19 pts)
- wave `Ib(Qiparea0) max`: error 9.000e-1 > limit 5.0e-2. nrms 4.322e-1, max 9.000e-1 (scale 1.6300e-2, 19 pts)
- wave `Ib(Qiparea1) nrms`: error 4.854e-1 > limit 5.0e-3. nrms 4.854e-1, max 1.000e0 (scale 1.6309e-2, 19 pts)
- wave `Ib(Qiparea1) max`: error 1.000e0 > limit 5.0e-2. nrms 4.854e-1, max 1.000e0 (scale 1.6309e-2, 19 pts)
- wave `Ib(Qiparea2) nrms`: error 4.548e0 > limit 5.0e-3. nrms 4.548e0, max 9.000e0 (scale 1.6310e-2, 19 pts)
- wave `Ib(Qiparea2) max`: error 9.000e0 > limit 5.0e-2. nrms 4.548e0, max 9.000e0 (scale 1.6310e-2, 19 pts)
- wave `Ic(Qiparea0) nrms`: error 7.843e-1 > limit 5.0e-3. nrms 7.843e-1, max 9.000e-1 (scale 1.4449e-2, 19 pts)
- wave `Ic(Qiparea0) max`: error 9.000e-1 > limit 5.0e-2. nrms 7.843e-1, max 9.000e-1 (scale 1.4449e-2, 19 pts)
- wave `Ic(Qiparea1) nrms`: error 7.953e-1 > limit 5.0e-3. nrms 7.953e-1, max 1.000e0 (scale 1.4449e-2, 19 pts)
- wave `Ic(Qiparea1) max`: error 1.000e0 > limit 5.0e-2. nrms 7.953e-1, max 1.000e0 (scale 1.4449e-2, 19 pts)
- wave `Ic(Qiparea2) nrms`: error 6.353e0 > limit 5.0e-3. nrms 6.353e0, max 9.000e0 (scale 1.4449e-2, 19 pts)
- wave `Ic(Qiparea2) max`: error 9.000e0 > limit 5.0e-2. nrms 6.353e0, max 9.000e0 (scale 1.4449e-2, 19 pts)

### `coverage/models/vbic/vbic_dc1` (KnownDiff, known-diff)

Known difference: small-diff: VBIC is=1e-14 high-injection current 2% off

- wave `run 3 Ic(Qis2) nrms`: error 6.711e-3 > limit 5.0e-3. nrms 6.711e-3, max 2.100e-2 (scale 3.1215e-1, 11 pts)
- wave `run 3 Ie(Qis2) nrms`: error 6.640e-3 > limit 5.0e-3. nrms 6.640e-3, max 2.078e-2 (scale 3.1515e-1, 11 pts)

### `coverage/models/vbic/vbic_dc6` (KnownDiff, known-diff)

Known difference: wrong-result: VBIC quasi-saturation (vo/gamm with rci) collector current up to 80% off

- wave `run 1 I(Vb) nrms`: error 9.896e-3 > limit 5.0e-3. nrms 9.896e-3, max 1.453e-2 (scale 2.1064e-1, 11 pts)
- wave `run 3 I(Vb) nrms`: error 1.665e-2 > limit 5.0e-3. nrms 1.665e-2, max 2.762e-2 (scale 6.4621e-2, 11 pts)
- wave `run 1 I(Vc) nrms`: error 1.268e-2 > limit 5.0e-3. nrms 1.268e-2, max 2.041e-2 (scale 4.1811e-1, 11 pts)
- wave `run 2 I(Vc) nrms`: error 1.819e-2 > limit 5.0e-3. nrms 1.819e-2, max 3.023e-2 (scale 6.5327e-1, 11 pts)
- wave `run 3 I(Vc) nrms`: error 3.076e-2 > limit 5.0e-3. nrms 3.076e-2, max 5.232e-2 (scale 1.3312e0, 11 pts)
- wave `run 3 I(Vc) max`: error 5.232e-2 > limit 5.0e-2. nrms 3.076e-2, max 5.232e-2 (scale 1.3312e0, 11 pts)
- wave `run 1 Ib(Qvo0) nrms`: error 2.210e-1 > limit 5.0e-3. nrms 2.210e-1, max 3.264e-1 (scale 9.3180e-3, 11 pts)
- wave `run 1 Ib(Qvo0) max`: error 3.264e-1 > limit 5.0e-2. nrms 2.210e-1, max 3.264e-1 (scale 9.3180e-3, 11 pts)
- wave `run 2 Ib(Qvo0) nrms`: error 4.597e-2 > limit 5.0e-3. nrms 4.597e-2, max 7.270e-2 (scale 6.6952e-3, 11 pts)
- wave `run 2 Ib(Qvo0) max`: error 7.270e-2 > limit 5.0e-2. nrms 4.597e-2, max 7.270e-2 (scale 6.6952e-3, 11 pts)
- wave `run 3 Ib(Qvo0) nrms`: error 1.129e-1 > limit 5.0e-3. nrms 1.129e-1, max 1.898e-1 (scale 6.0705e-3, 11 pts)
- wave `run 3 Ib(Qvo0) max`: error 1.898e-1 > limit 5.0e-2. nrms 1.129e-1, max 1.898e-1 (scale 6.0705e-3, 11 pts)

### `coverage/models/vbic/vbic_temp4` (KnownDiff, known-diff)

Known difference: wrong-result: VBIC xvo temperature scaling of vo differs (Ic 24%)

- wave `run 1 I(Vb) nrms`: error 5.672e-3 > limit 5.0e-3. nrms 5.672e-3, max 1.167e-2 (scale 3.4091e-2, 19 pts)
- wave `run 1 I(Vc) nrms`: error 6.628e-3 > limit 5.0e-3. nrms 6.628e-3, max 1.420e-2 (scale 1.1134e0, 19 pts)
- wave `run 2 I(Vc) nrms`: error 6.031e-3 > limit 5.0e-3. nrms 6.031e-3, max 1.219e-2 (scale 1.2214e0, 19 pts)
- wave `run 3 I(Vc) nrms`: error 7.719e-3 > limit 5.0e-3. nrms 7.719e-3, max 1.364e-2 (scale 1.1782e0, 19 pts)
- wave `run 1 Ib(Qxvo0) nrms`: error 8.741e-3 > limit 5.0e-3. nrms 8.741e-3, max 1.883e-2 (scale 3.6639e-3, 19 pts)
- wave `run 2 Ib(Qxvo0) nrms`: error 1.381e-2 > limit 5.0e-3. nrms 1.381e-2, max 2.680e-2 (scale 4.8114e-3, 19 pts)
- wave `run 3 Ib(Qxvo0) nrms`: error 2.237e-2 > limit 5.0e-3. nrms 2.237e-2, max 3.545e-2 (scale 6.5920e-3, 19 pts)
- wave `run 1 Ib(Qxvo1) nrms`: error 1.408e-2 > limit 5.0e-3. nrms 1.408e-2, max 2.966e-2 (scale 3.7037e-3, 19 pts)
- wave `run 2 Ib(Qxvo1) nrms`: error 1.381e-2 > limit 5.0e-3. nrms 1.381e-2, max 2.680e-2 (scale 4.8114e-3, 19 pts)
- wave `run 3 Ib(Qxvo1) nrms`: error 1.473e-2 > limit 5.0e-3. nrms 1.473e-2, max 2.463e-2 (scale 6.5136e-3, 19 pts)
- wave `run 1 Ib(Qxvo2) nrms`: error 2.876e-2 > limit 5.0e-3. nrms 2.876e-2, max 5.763e-2 (scale 3.7975e-3, 19 pts)
- wave `run 1 Ib(Qxvo2) max`: error 5.763e-2 > limit 5.0e-2. nrms 2.876e-2, max 5.763e-2 (scale 3.7975e-3, 19 pts)

### `coverage/models/vdmos/vdmos_ac1` (KnownDiff, known-diff)

Known difference: wrong-result: VDMOS cgdmax/cgdmin/a gate-drain capacitance in .ac: Ig off up to 90%

- op `Ig(Ma0)`: error 4.770e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009119224546812863+0i
- op `Ig(Ma1)`: error 4.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009991628101807059+0i
- op `Ig(Ma2)`: error 5.000e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009999999990075852+0i
- op `Ig(Mcgdmax0)`: error 9.085e-2 > limit 1.0e-3. ours 0+0i vs LTspice -0.00000000009992389183460963+0i
- op `Ig(Mcgdmax1)`: error 4.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009991628101807059+0i
- op `Ig(Mcgdmax2)`: error 9.090e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.000000009991551993641668+0i
- op `Ig(Mcgdmin0)`: error 4.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009991551993641667+0i
- op `Ig(Mcgdmin1)`: error 4.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009991628101807059+0i
- op `Ig(Mcgdmin2)`: error 4.998e-1 > limit 1.0e-3. ours 0+0i vs LTspice -0.0000000009992389183460963+0i

### `coverage/models/vdmos/vdmos_ac2` (KnownDiff, known-diff)

Known difference: wrong-result: VDMOS instance m=0.5: LTspice scales capacitances/currents differently (body diode ~m^2?)

- wave `V(dipm0) nrms`: error 1.236e-1 > limit 5.0e-3. nrms 1.236e-1, max 3.309e-1 (scale 6.4976e-1, 19 pts)
- wave `V(dipm0) max`: error 3.309e-1 > limit 5.0e-2. nrms 1.236e-1, max 3.309e-1 (scale 6.4976e-1, 19 pts)
- wave `V(dipm1) nrms`: error 1.255e-1 > limit 5.0e-3. nrms 1.255e-1, max 3.305e-1 (scale 9.0784e-2, 19 pts)
- wave `V(dipm1) max`: error 3.305e-1 > limit 5.0e-2. nrms 1.255e-1, max 3.305e-1 (scale 9.0784e-2, 19 pts)
- wave `V(dipm2) nrms`: error 3.230e-1 > limit 5.0e-3. nrms 3.230e-1, max 7.397e-1 (scale 2.3651e-2, 19 pts)
- wave `V(dipm2) max`: error 7.397e-1 > limit 5.0e-2. nrms 3.230e-1, max 7.397e-1 (scale 2.3651e-2, 19 pts)
- wave `I(Ripm0) nrms`: error 1.236e-1 > limit 5.0e-3. nrms 1.236e-1, max 3.309e-1 (scale 6.4976e-3, 19 pts)
- wave `I(Ripm0) max`: error 3.309e-1 > limit 5.0e-2. nrms 1.236e-1, max 3.309e-1 (scale 6.4976e-3, 19 pts)
- wave `I(Ripm1) nrms`: error 1.255e-1 > limit 5.0e-3. nrms 1.255e-1, max 3.305e-1 (scale 9.0784e-4, 19 pts)
- wave `I(Ripm1) max`: error 3.305e-1 > limit 5.0e-2. nrms 1.255e-1, max 3.305e-1 (scale 9.0784e-4, 19 pts)
- wave `I(Ripm2) nrms`: error 3.230e-1 > limit 5.0e-3. nrms 3.230e-1, max 7.397e-1 (scale 2.3651e-4, 19 pts)
- wave `I(Ripm2) max`: error 7.397e-1 > limit 5.0e-2. nrms 3.230e-1, max 7.397e-1 (scale 2.3651e-4, 19 pts)

### `coverage/models/vdmos/vdmos_dc4` (KnownDiff, known-diff)

Known difference: wrong-result: VDMOS model l/w scale the body diode here (1/l); LTspice ignores l/w for VDMOS

- wave `run 1 I(Vd) nrms`: error 2.846e4 > limit 5.0e-3. nrms 2.846e4, max 8.538e4 (scale 3.5206e0, 9 pts)
- wave `run 1 I(Vd) max`: error 8.538e4 > limit 5.0e-2. nrms 2.846e4, max 8.538e4 (scale 3.5206e0, 9 pts)
- wave `run 2 I(Vd) nrms`: error 1.041e4 > limit 5.0e-3. nrms 1.041e4, max 3.123e4 (scale 1.7567e1, 9 pts)
- wave `run 2 I(Vd) max`: error 3.123e4 > limit 5.0e-2. nrms 1.041e4, max 3.123e4 (scale 1.7567e1, 9 pts)
- wave `run 3 I(Vd) nrms`: error 2.817e4 > limit 5.0e-3. nrms 2.817e4, max 3.101e4 (scale 4.0498e2, 9 pts)
- wave `run 3 I(Vd) max`: error 3.101e4 > limit 5.0e-2. nrms 2.817e4, max 3.101e4 (scale 4.0498e2, 9 pts)
- wave `run 4 I(Vd) nrms`: error 3.676e4 > limit 5.0e-3. nrms 3.676e4, max 4.323e4 (scale 1.3709e3, 9 pts)
- wave `run 4 I(Vd) max`: error 4.323e4 > limit 5.0e-2. nrms 3.676e4, max 4.323e4 (scale 1.3709e3, 9 pts)
- wave `run 5 I(Vd) nrms`: error 4.151e4 > limit 5.0e-3. nrms 4.151e4, max 5.079e4 (scale 2.6415e3, 9 pts)
- wave `run 5 I(Vd) max`: error 5.079e4 > limit 5.0e-2. nrms 4.151e4, max 5.079e4 (scale 2.6415e3, 9 pts)
- wave `run 1 Id(Ml0) nrms`: error 3.333e5 > limit 5.0e-3. nrms 3.333e5, max 1.000e6 (scale 2.7082e-1, 9 pts)
- wave `run 1 Id(Ml0) max`: error 1.000e6 > limit 5.0e-2. nrms 3.333e5, max 1.000e6 (scale 2.7082e-1, 9 pts)

### `coverage/models/vdmos/vdmos_dc6` (KnownDiff, known-diff)

Known difference: wrong-result: VDMOS instance l/w/m: LTspice ignores l/w; m=0.5 gives 0.25x body-diode current there

- wave `run 1 I(Vd) nrms`: error 1.725e0 > limit 5.0e-3. nrms 1.725e0, max 5.176e0 (scale 5.5518e0, 9 pts)
- wave `run 1 I(Vd) max`: error 5.176e0 > limit 5.0e-2. nrms 1.725e0, max 5.176e0 (scale 5.5518e0, 9 pts)
- wave `run 2 I(Vd) nrms`: error 6.472e-1 > limit 5.0e-3. nrms 6.472e-1, max 1.941e0 (scale 2.1274e1, 9 pts)
- wave `run 2 I(Vd) max`: error 1.941e0 > limit 5.0e-2. nrms 6.472e-1, max 1.941e0 (scale 2.1274e1, 9 pts)
- wave `run 3 I(Vd) nrms`: error 1.778e0 > limit 5.0e-3. nrms 1.778e0, max 1.925e0 (scale 4.8984e2, 9 pts)
- wave `run 3 I(Vd) max`: error 1.925e0 > limit 5.0e-2. nrms 1.778e0, max 1.925e0 (scale 4.8984e2, 9 pts)
- wave `run 4 I(Vd) nrms`: error 2.426e0 > limit 5.0e-3. nrms 2.426e0, max 2.817e0 (scale 1.7714e3, 9 pts)
- wave `run 4 I(Vd) max`: error 2.817e0 > limit 5.0e-2. nrms 2.426e0, max 2.817e0 (scale 1.7714e3, 9 pts)
- wave `run 5 I(Vd) nrms`: error 2.764e0 > limit 5.0e-3. nrms 2.764e0, max 3.313e0 (scale 3.5480e3, 9 pts)
- wave `run 5 I(Vd) max`: error 3.313e0 > limit 5.0e-2. nrms 2.764e0, max 3.313e0 (scale 3.5480e3, 9 pts)
- wave `run 1 Id(Mipl0) nrms`: error 3.300e1 > limit 5.0e-3. nrms 3.300e1, max 9.900e1 (scale 2.7082e-1, 9 pts)
- wave `run 1 Id(Mipl0) max`: error 9.900e1 > limit 5.0e-2. nrms 3.300e1, max 9.900e1 (scale 2.7082e-1, 9 pts)

### `coverage/models/vdmos/vdmos_temp1` (KnownDiff, known-diff)

Known difference: small-diff: gate current I(Vg) at fA noise level (1e-14) differs

- wave `run 2 I(Vg) nrms`: error 6.021e-3 > limit 5.0e-3. nrms 6.021e-3, max 1.732e-2 (scale 1.0000e-12, 21 pts)

### `diode/extras_tran` (KnownDiff, known-diff)

Known difference: reverse-recovery snap: edges agree in count but V(a) lands 0.7 ns (8.9e-5 of span) apart and nrms is 9e-3. Not inferable: LTspice's stored-charge recovery is itself unstable here (the same diode without Cjo rings after the snap, V(a) swinging -6..-9 V, and with 0.1 ns steps sits at -12.4 V with +88 mA forward current), so its edge timing depends on numerical ringing

- wave `V(a) nrms`: error 1.125e-2 > limit 5.0e-3. nrms 1.125e-2, max 7.987e-1 (scale 6.1310e0, 1118 pts)
- wave `V(a) max`: error 7.987e-1 > limit 5.0e-2. nrms 1.125e-2, max 7.987e-1 (scale 6.1310e0, 1118 pts)
- wave `I(D1) nrms`: error 8.083e-3 > limit 5.0e-3. nrms 8.083e-3, max 5.739e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(D1) max`: error 5.739e-1 > limit 5.0e-2. nrms 8.083e-3, max 5.739e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(R1) nrms`: error 8.082e-3 > limit 5.0e-3. nrms 8.082e-3, max 5.739e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(R1) max`: error 5.739e-1 > limit 5.0e-2. nrms 8.082e-3, max 5.739e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) nrms`: error 8.082e-3 > limit 5.0e-3. nrms 8.082e-3, max 5.739e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) max`: error 5.739e-1 > limit 5.0e-2. nrms 8.082e-3, max 5.739e-1 (scale 1.7064e-1, 1118 pts)

### `ekv/ac_clm` (KnownDiff, known-diff)

Known difference: LTspice's small-signal gm/gmb with LAMBDA>0 and velocity saturation differ from the derivative of its DC current (sign flip in the linear region)

- wave `run 2 I(Vd10) nrms`: error 1.520e-2 > limit 5.0e-3. nrms 1.520e-2, max 1.520e-2 (scale 5.2866e-5, 11 pts)
- wave `run 2 I(Vd11) nrms`: error 1.059e-1 > limit 5.0e-3. nrms 1.059e-1, max 1.059e-1 (scale 2.0828e-4, 11 pts)
- wave `run 2 I(Vd11) max`: error 1.059e-1 > limit 5.0e-2. nrms 1.059e-1, max 1.059e-1 (scale 2.0828e-4, 11 pts)
- wave `run 2 I(Vd12) nrms`: error 1.138e-2 > limit 5.0e-3. nrms 1.138e-2, max 1.138e-2 (scale 2.5197e-4, 11 pts)
- wave `run 2 I(Vd3) nrms`: error 4.220e-2 > limit 5.0e-3. nrms 4.220e-2, max 4.220e-2 (scale 1.0080e-4, 11 pts)
- wave `run 2 I(Vd4) nrms`: error 4.003e-2 > limit 5.0e-3. nrms 4.003e-2, max 4.003e-2 (scale 7.7936e-5, 11 pts)
- wave `run 2 I(Vd5) nrms`: error 5.583e-1 > limit 5.0e-3. nrms 5.583e-1, max 5.583e-1 (scale 2.2234e-4, 11 pts)
- wave `run 2 I(Vd5) max`: error 5.583e-1 > limit 5.0e-2. nrms 5.583e-1, max 5.583e-1 (scale 2.2234e-4, 11 pts)
- wave `run 2 I(Vd6) nrms`: error 4.431e-2 > limit 5.0e-3. nrms 4.431e-2, max 4.431e-2 (scale 5.7820e-4, 11 pts)
- wave `run 2 I(Vd9) nrms`: error 2.806e-2 > limit 5.0e-3. nrms 2.806e-2, max 2.806e-2 (scale 1.4486e-4, 11 pts)
- wave `run 2 I(Vs11) nrms`: error 1.005e-1 > limit 5.0e-3. nrms 1.005e-1, max 1.005e-1 (scale 2.1964e-4, 11 pts)
- wave `run 2 I(Vs11) max`: error 1.005e-1 > limit 5.0e-2. nrms 1.005e-1, max 1.005e-1 (scale 2.1964e-4, 11 pts)

### `library/1N4001` (Tolerance, **FAIL**)

- meas `trr`: error 8.716e-3 > limit 1.0e-3. ours 0.000002127299536465647+0i vs LTspice 0.0000021460130400378837+0i

### `library/1N4002` (Tolerance, **FAIL**)

- meas `trr`: error 8.716e-3 > limit 1.0e-3. ours 0.000002127299536465647+0i vs LTspice 0.0000021460130400378837+0i

### `library/1N4003` (Tolerance, **FAIL**)

- meas `trr`: error 8.716e-3 > limit 1.0e-3. ours 0.000002127299536465647+0i vs LTspice 0.0000021460130400378837+0i

### `library/1N4004` (Tolerance, **FAIL**)

- meas `trr`: error 8.716e-3 > limit 1.0e-3. ours 0.000002127299536465647+0i vs LTspice 0.0000021460130400378837+0i

### `library/1N4005` (Tolerance, **FAIL**)

- meas `trr`: error 8.708e-3 > limit 1.0e-3. ours 0.0000021272300142364734+0i vs LTspice 0.0000021459245823824173+0i

### `library/1N4006` (Tolerance, **FAIL**)

- meas `trr`: error 8.708e-3 > limit 1.0e-3. ours 0.0000021272300142364734+0i vs LTspice 0.0000021459245823824173+0i

### `library/1N4007` (Tolerance, **FAIL**)

- meas `trr`: error 5.951e-3 > limit 1.0e-3. ours 0.0000021483601640284776+0i vs LTspice 0.0000021612274284060724+0i

### `library/1N4148` (Tolerance, **FAIL**)

- meas `trr`: error 1.397e-2 > limit 1.0e-3. ours 0.000000003061795554641861+0i vs LTspice 0.0000000030058150282843735+0i

### `library/1N4745A` (Tolerance, **FAIL**)

- meas `ilk`: error 1.504e-3 > limit 1.0e-3. ours -0.000000000012434497875801753+0i vs LTspice -0.000000000010913936421275139+0i
- meas `ir`: error 1.504e-3 > limit 1.0e-3. ours 0.000000000012434497875801753+0i vs LTspice 0.000000000010913936421275139+0i

### `library/1N4747A` (Tolerance, **FAIL**)

- meas `ilk`: error 2.163e-3 > limit 1.0e-3. ours -0.000000000015987211554602254+0i vs LTspice -0.000000000018189894035458565+0i
- meas `ir`: error 2.163e-3 > limit 1.0e-3. ours 0.000000000015987211554602254+0i vs LTspice 0.000000000018189894035458565+0i

### `library/1N4750A` (Tolerance, **FAIL**)

- meas `ilk`: error 3.071e-3 > limit 1.0e-3. ours -0.000000000021316282072803006+0i vs LTspice -0.000000000018189894035458565+0i
- meas `ir`: error 3.071e-3 > limit 1.0e-3. ours 0.000000000021316282072803006+0i vs LTspice 0.000000000018189894035458565+0i

### `library/1N5408` (Tolerance, **FAIL**)

- meas `trr`: error 2.278e-3 > limit 1.0e-3. ours 0.000002114567205550893+0i vs LTspice 0.0000021193983628625245+0i

### `library/1N914` (Tolerance, **FAIL**)

- meas `trr`: error 1.422e-2 > limit 1.0e-3. ours 0.000000003058874729716046+0i vs LTspice 0.000000003001954145407507+0i

### `library/2N2907A` (Tolerance, **FAIL**)

- meas `ts`: error 1.653e-3 > limit 1.0e-3. ours 0.00000004813805392995989+0i vs LTspice 0.00000004805694504322198+0i

### `library/2N3904` (Tolerance, **FAIL**)

- meas `ts`: error 4.435e-3 > limit 1.0e-3. ours 0.00000012561851959630618+0i vs LTspice 0.0000001250593946927033+0i

### `library/2N4401` (Tolerance, **FAIL**)

- meas `ts`: error 1.317e-2 > limit 1.0e-3. ours 0.0000001356627760731395+0i vs LTspice 0.00000013388689935815318+0i

### `library/2N7000` (Tolerance, **FAIL**)

- op `I(Vda)`: error 1.956e-3 > limit 1.0e-3. ours -0.00000000011495426722777838+0i vs LTspice -0.0000000001127773430198431+0i

### `library/2N7002` (Tolerance, **FAIL**)

- op `I(Vda)`: error 1.956e-3 > limit 1.0e-3. ours -0.00000000011495426722777838+0i vs LTspice -0.0000000001127773430198431+0i

### `library/BAV99` (Tolerance, **FAIL**)

- meas `trr`: error 1.602e-3 > limit 1.0e-3. ours 0.000000003519850412420613+0i vs LTspice 0.0000000035271018107134432+0i

### `library/BSS138` (Tolerance, **FAIL**)

- op `I(Vda)`: error 1.488e-3 > limit 1.0e-3. ours -0.0000000005107042672271061+0i vs LTspice -0.0000000005129550117999315+0i

### `library/BSS84` (Tolerance, **FAIL**)

- op `I(Vda)`: error 5.531e-3 > limit 1.0e-3. ours 0.00000000020430426722765757+0i vs LTspice 0.00000000021100277081131935+0i

### `library/BZX84C15` (Tolerance, **FAIL**)

- meas `ilk`: error 1.427e-3 > limit 1.0e-3. ours -0.0000000001438849039914203+0i vs LTspice -0.00000000014551915228366852+0i
- meas `ir`: error 1.427e-3 > limit 1.0e-3. ours 0.0000000001438849039914203+0i vs LTspice 0.00000000014551915228366852+0i

### `library/BZX84C18` (Tolerance, **FAIL**)

- meas `ilk`: error 1.715e-3 > limit 1.0e-3. ours -0.00000000014566126083082054+0i vs LTspice -0.00000000014370016288012266+0i
- meas `ir`: error 1.715e-3 > limit 1.0e-3. ours 0.00000000014566126083082054+0i vs LTspice 0.00000000014370016288012266+0i

### `library/BZX84C27` (Tolerance, **FAIL**)

- meas `ilk`: error 3.106e-3 > limit 1.0e-3. ours -0.00000000014921397450962104+0i vs LTspice -0.00000000015279510989785194+0i
- meas `ir`: error 3.106e-3 > limit 1.0e-3. ours 0.00000000014921397450962104+0i vs LTspice 0.00000000015279510989785194+0i

### `library/EPC2045` (Tolerance, **FAIL**)

- op `I(Vda)`: error 6.603e-3 > limit 1.0e-3. ours -0.00000000011646341036396494+0i vs LTspice -0.00000000010913936421275139+0i

### `library/FILM_1U_63V` (Tolerance, **FAIL**)

- wave `I(C2) nrms`: error 4.431e-1 > limit 5.0e-3. nrms 4.431e-1, max 1.014e0 (scale 6.5696e1, 301 pts)
- wave `I(C2) max`: error 1.014e0 > limit 5.0e-2. nrms 4.431e-1, max 1.014e0 (scale 6.5696e1, 301 pts)
- wave `I(V2) nrms`: error 4.431e-1 > limit 5.0e-3. nrms 4.431e-1, max 1.014e0 (scale 6.5696e1, 301 pts)
- wave `I(V2) max`: error 1.014e0 > limit 5.0e-2. nrms 4.431e-1, max 1.014e0 (scale 6.5696e1, 301 pts)
- meas `fsrf2`: error inf > limit 0.0e0. success false vs LTspice true (condition never met)

### `library/FQP30N06L` (Tolerance, **FAIL**)

- op `I(Vda)`: error 1.871e-3 > limit 1.0e-3. ours -0.000000000056228110646812876+0i vs LTspice -0.00000000005820766091346741+0i

### `library/IRF9540N` (Tolerance, **FAIL**)

- op `I(Vda)`: error 2.372e-3 > limit 1.0e-3. ours 0.00000000004843888893738207+0i vs LTspice 0.00000000005093170329928398+0i

### `library/IRGB4062` (Tolerance, **FAIL**)

- struct `run 1 time span`: error 1.055e-2 > limit 1.0e-3. ours 0e0..2.5e-5 vs LTspice 0e0..2.473905035155896e-5
- wave `V(gq) nrms`: error 3.217e-2 > limit 5.0e-3. nrms 3.217e-2, max 3.914e-2 (scale 4.0595e1, 1067 pts)
- op `V(gq)`: error 9.970e-1 > limit 1.0e-3. ours 0+0i vs LTspice 0.0000003354268116595449+0i
- meas `tq`: error 7.835e-2 > limit 1.0e-3. ours 0.000009687938059747854+0i vs LTspice 0.000010511597038914697+0i
- meas `qg`: error 7.689e-2 > limit 1.0e-3. ours 0.00000004843969029873927+0i vs LTspice 0.000000052557985194573485+0i

### `library/MJE13005` (Tolerance, **FAIL**)

- meas `ts`: error 1.507e-3 > limit 1.0e-3. ours 0.0000015745007927288687+0i vs LTspice 0.0000015721303892817195+0i

### `library/MMBT2907A` (Tolerance, **FAIL**)

- meas `ts`: error 1.653e-3 > limit 1.0e-3. ours 0.00000004813805392995989+0i vs LTspice 0.00000004805694504322198+0i

### `library/MMBT3904` (Tolerance, **FAIL**)

- meas `ts`: error 4.435e-3 > limit 1.0e-3. ours 0.00000012561851959630618+0i vs LTspice 0.0000001250593946927033+0i

### `library/MUR160` (Tolerance, **FAIL**)

- meas `trr`: error 4.129e-3 > limit 1.0e-3. ours 0.00000003818553084677009+0i vs LTspice 0.000000038348006330224254+0i

### `library/PMBT2907A` (Tolerance, **FAIL**)

- meas `ts`: error 1.653e-3 > limit 1.0e-3. ours 0.00000004813805392995989+0i vs LTspice 0.00000004805694504322198+0i

### `library/PMBT3904` (Tolerance, **FAIL**)

- meas `ts`: error 4.435e-3 > limit 1.0e-3. ours 0.00000012561851959630618+0i vs LTspice 0.0000001250593946927033+0i

### `library/UF4007` (Tolerance, **FAIL**)

- meas `trr`: error 2.622e-3 > limit 1.0e-3. ours 0.00000006165849787689031+0i vs LTspice 0.00000006182319723739428+0i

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

### `vbic/qco_tran` (KnownDiff, known-diff)

Known difference: LTspice artifact: with Qco>0 its transient settles to a steady state that depends on the time step and on Qco (V(c) 0.3076/0.3213/0.3607 V at 100n/10n/1n max step; Qco=1e-15/1e-14/1e-13/1e-12 give 0.2991/0.3032/0.3213/0.3607 V) while its own .op gives 0.2982 V; tspice settles to the .op. (The former circuit, a 10 ns ramp to 1 V, makes LTspice fail with time step too small at 6.3 ns.)

- wave `I(Rb) nrms`: error 1.931e-2 > limit 5.0e-3. nrms 1.931e-2, max 2.551e-2 (scale 5.5697e-5, 321 pts)
- wave `I(Vin) nrms`: error 1.932e-2 > limit 5.0e-3. nrms 1.932e-2, max 2.573e-2 (scale 5.5689e-5, 321 pts)
- wave `Ib(Q1) nrms`: error 3.561e-2 > limit 5.0e-3. nrms 3.561e-2, max 7.719e-2 (scale 5.4767e-5, 321 pts)
- wave `Ib(Q1) max`: error 7.719e-2 > limit 5.0e-2. nrms 3.561e-2, max 7.719e-2 (scale 5.4767e-5, 321 pts)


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
| `analysis/tran_steady` | Tolerance | pass | 12 | wave `V(fb) nrms` 1.16e-9 (limit 5e-3) |
| `analysis/tran_steady_nodiscard` | Tolerance | pass | 9 | wave `V(fb) max` 5.16e-5 (limit 5e-2) |
| `behavioral/adev_counter` | Tolerance | pass | 21 | wave `V(p2) nrms` 3.74e-2 (limit 5e-2) |
| `behavioral/adev_flop_op` | Tolerance | pass | 75 | op `I7(A6)` 2.22e-7 (limit 1e-3) |
| `behavioral/adev_ota_limits` | Tolerance | pass | 9 | wave `V(o3) nrms` 6.32e-5 (limit 5e-3) |
| `behavioral/adev_ota_noise` | Tolerance | pass | 45 | wave `v(R2) nrms` 3.72e-8 (limit 5e-3) |
| `behavioral/adev_phasedet` | Tolerance | pass | 27 | wave `V(r) max` 8.39e-5 (limit 5e-2) |
| `behavioral/adev_srflop_schmitt` | Tolerance | pass | 24 | wave `V(e) nrms` 3.64e-10 (limit 3e-2) |
| `behavioral/adev_threshold` | Tolerance | pass | 44 | op `V(o6)` 4.75e-8 (limit 1e-3) |
| `behavioral/adev_trise_ac` | Tolerance | pass | 88 | op `V(o3)` 1.00e-9 (limit 1e-3) |
| `behavioral/adev_trise_load` | Tolerance | pass | 84 | wave `I(R6) max` 1.84e-2 (limit 5e-2) |
| `behavioral/bsrc_ac_dynamic` | Tolerance | pass | 65 | wave `V(dl) nrms` 3.89e-15 (limit 5e-3) |
| `behavioral/bsrc_dc` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.59e-4 (limit 5e-3) |
| `behavioral/bsrc_idtmod` | Tolerance | pass | 12 | wave `V(f) nrms` 1.74e-4 (limit 5e-3) |
| `behavioral/bsrc_power` | Tolerance | pass | 27 | wave `V(c) nrms` 1.34e-5 (limit 5e-3) |
| `behavioral/bsrc_quasistatic` | Tolerance | pass | 45 | wave `I(R3) max` 4.40e-3 (limit 5e-2) |
| `behavioral/bsrc_timefuncs` | Tolerance | pass | 71 | wave `V(y) max` 1.50e-4 (limit 5e-2) |
| `behavioral/bsrc_tran` | Tolerance | pass | 38 | meas `cavg` 2.67e-5 (limit 1e-3) |
| `behavioral/laplace_bsrc_ac` | Tolerance | pass | 44 | wave `I(R5) nrms` 1.56e-16 (limit 5e-3) |
| `behavioral/laplace_fft_tran` | Tolerance | pass | 18 | wave `V(c) max` 4.29e-3 (limit 5e-2) |
| `behavioral/unicode_ops_exp_limit` | Tolerance | pass | 19 | op `I(R5)` 3.28e-14 (limit 1e-3) |
| `bjt/breakdown_dc` | Tolerance | pass | 97 | wave `run 2 Ic(Q1) nrms` 9.60e-5 (limit 5e-3) |
| `bjt/excess_phase_ac` | Tolerance | pass | 38 | wave `V(vcc) nrms` 1.85e-3 (limit 5e-3) |
| `bjt/excess_phase_tran` | Tolerance | pass | 39 | op `Ie(Q1)` 1.32e-6 (limit 1e-3) |
| `bjt/parasitic_pnp_dc` | Tolerance | pass | 61 | wave `Ie(Q2) nrms` 1.54e-6 (limit 5e-3) |
| `bjt/pushpull_tran` | Tolerance | pass | 90 | wave `Ib(Q2) max` 7.64e-2 (limit 8e-2) |
| `bjt/quasisat_dc` | Tolerance | pass | 41 | wave `V(b2) nrms` 7.49e-8 (limit 5e-3) |
| `bjt/quasisat_tran` | Tolerance | pass | 15 | wave `V(b) max` 8.82e-3 (limit 5e-2) |
| `bjt/substrate_ac` | Tolerance | pass | 128 | op `Is(Q1)` 2.04e-5 (limit 1e-3) |
| `bjt/tempco_op` | Tolerance | pass | 265 | op `run 1 Ib(Q1)` 2.30e-6 (limit 1e-3) |
| `bjt/xcjc2_ibe_ac` | Tolerance | pass | 32 | op `Ib(Q2)` 1.34e-6 (limit 1e-3) |
| `bsim1/ac_caps` | Tolerance | pass | 364 | wave `run 6 I(Vd3) nrms` 5.61e-10 (limit 5e-3) |
| `bsim1/dc_iv` | Tolerance | pass | 289 | wave `run 6 I(Vd2) nrms` 1.98e-9 (limit 5e-3) |
| `bsim1/noise` | Tolerance | pass | 20 | wave `v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `bsim1/tran` | Tolerance | pass | 63 | wave `Ib(M1) nrms` 1.07e-3 (limit 5e-3) |
| `bsim2/ac_caps` | Tolerance | pass | 690 | op `I(Vd3)` 5.40e-6 (limit 1e-3) |
| `bsim2/dc_iv` | Tolerance | pass | 281 | wave `run 3 Ib(M1) nrms` 4.08e-9 (limit 5e-3) |
| `bsim2/noise` | Tolerance | pass | 22 | op `I(Rd)` 9.49e-8 (limit 1e-3) |
| `bsim2/tran` | Tolerance | pass | 27 | wave `I(Vin) max` 4.62e-2 (limit 5e-2) |
| `bsim3/ac_caps` | Tolerance | pass | 6190 | wave `run 44 V(d5) nrms` 5.55e-5 (limit 5e-3) |
| `bsim3/binning` | Tolerance | pass | 573 | wave `run 2 Is(M3) nrms` 8.49e-15 (limit 5e-3) |
| `bsim3/dc_basic` | Tolerance | pass | 785 | wave `run 4 I(Edp) max` 4.92e-4 (limit 5e-2) |
| `bsim3/dc_mobmod` | Tolerance | pass | 265 | wave `run 5 Id(M1) nrms` 1.17e-15 (limit 5e-3) |
| `bsim3/noise` | Tolerance | pass | 86 | wave `v(M2.1overf) nrms` 1.03e-6 (limit 5e-3) |
| `bsim3/series_res` | Tolerance | pass | 113 | wave `run 1 Is(M6) nrms` 7.61e-14 (limit 5e-3) |
| `bsim3/temp` | Tolerance | pass | 321 | wave `run 7 I(Edp) nrms` 1.67e-12 (limit 5e-3) |
| `bsim3/tran` | Tolerance | pass | 72 | wave `Ib(MP2) nrms` 6.49e-5 (limit 5e-3) |
| `bsim4/ac_caps` | Tolerance | pass | 3694 | wave `run 29 V(d6) nrms` 1.57e-4 (limit 5e-3) |
| `bsim4/binning_stress` | Tolerance | pass | 193 | wave `run 1 Is(M2) nrms` 6.59e-16 (limit 5e-3) |
| `bsim4/dc_basic` | Tolerance | pass | 785 | wave `run 14 Ib(M4) nrms` 1.39e-3 (limit 5e-3) |
| `bsim4/gate_tunnel` | Tolerance | pass | 145 | wave `run 4 Is(M2) max` 9.18e-3 (limit 5e-2) |
| `bsim4/noise` | Tolerance | pass | 122 | wave `v(M3.1overf) nrms` 2.02e-6 (limit 5e-3) |
| `bsim4/nqs_tran` | Tolerance | pass | 87 | wave `Ib(M1) nrms` 2.64e-3 (limit 5e-3) |
| `bsim4/rgate_rbody` | Tolerance | pass | 105 | wave `Ib(M1) max` 6.16e-3 (limit 5e-2) |
| `bsim4/rgate_rbody_ac` | Tolerance | pass | 104 | op `I(Vdd)` 7.92e-11 (limit 1e-3) |
| `bsim4/tran` | Tolerance | pass | 99 | wave `Ib(MP2) nrms` 4.80e-4 (limit 5e-3) |
| `bsimsoi/ac_capmod3` | Tolerance | pass | 78 | wave `run 1 I(Vd3) nrms` 9.44e-12 (limit 5e-3) |
| `bsimsoi/ac_caps` | Tolerance | pass | 82 | op `Is(M7)` 1.06e-8 (limit 1e-3) |
| `bsimsoi/dc_float` | Tolerance | pass | 97 | wave `run 2 Is(M2) nrms` 1.64e-8 (limit 5e-3) |
| `bsimsoi/dc_iv` | Tolerance | pass | 193 | wave `run 1 Is(M1) nrms` 9.22e-10 (limit 5e-3) |
| `bsimsoi/dc_modes` | Tolerance | pass | 301 | wave `run 5 I(Vp) nrms` 9.57e-11 (limit 5e-3) |
| `bsimsoi/noise` | Tolerance | pass | 74 | wave `v(M1.1overf) nrms` 1.99e-6 (limit 5e-3) |
| `bsimsoi/op_selfheat` | Tolerance | pass | 77 | op `run 1 Is(M2)` 1.39e-10 (limit 1e-3) |
| `bsimsoi/tran` | Tolerance | pass | 111 | wave `Ib(Mh) max` 1.67e-2 (limit 5e-2) |
| `controlled/efgh_op` | Exact | pass | 18 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `controlled/g_table_forms` | Tolerance | pass | 54 | wave `V(e2) max` 6.49e-3 (limit 5e-2) |
| `controlled/transformer` | Tolerance | pass | 34 | meas `vs` 2.11e-13 (limit 1e-3) |
| `coverage/directives/ac_dec` | Tolerance | pass | 17 | wave `I(C1) nrms` 1.28e-16 (limit 5e-3) |
| `coverage/directives/ac_file` | Tolerance | pass | 17 | wave `I(V1) nrms` 1.08e-16 (limit 5e-3) |
| `coverage/directives/ac_lin` | Tolerance | pass | 17 | wave `I(C1) nrms` 1.54e-16 (limit 5e-3) |
| `coverage/directives/ac_list` | Tolerance | pass | 17 | wave `I(V1) nrms` 1.88e-16 (limit 5e-3) |
| `coverage/directives/ac_list1` | Tolerance | pass | 13 | op `I(C1)` 2.37e-16 (limit 1e-3) |
| `coverage/directives/ac_oct` | Tolerance | pass | 17 | wave `I(V1) nrms` 1.59e-16 (limit 5e-3) |
| `coverage/directives/ac_stepped` | Tolerance | pass | 27 | wave `run 1 I(V1) nrms` 1.06e-16 (limit 5e-3) |
| `coverage/directives/dc_dec` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.15e-16 (limit 5e-3) |
| `coverage/directives/dc_file` | Tolerance | pass | 17 | wave `I(V1) nrms` 1.53e-16 (limit 5e-3) |
| `coverage/directives/dc_isrc` | Tolerance | pass | 17 | wave `I(V1) nrms` 2.42e-17 (limit 5e-3) |
| `coverage/directives/dc_lin` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.45e-16 (limit 5e-3) |
| `coverage/directives/dc_list` | Tolerance | pass | 17 | wave `I(V1) nrms` 8.13e-17 (limit 5e-3) |
| `coverage/directives/dc_meas_when_stepped` | Tolerance | pass | 25 | wave `run 2 I(V1) nrms` 6.02e-17 (limit 5e-3) |
| `coverage/directives/dc_mixed` | Tolerance | pass | 65 | wave `run 3 I(R1) nrms` 2.90e-16 (limit 5e-3) |
| `coverage/directives/dc_neg` | Tolerance | pass | 17 | wave `I(R1) nrms` 3.45e-16 (limit 5e-3) |
| `coverage/directives/dc_nested2` | Tolerance | pass | 49 | wave `run 2 I(V1) nrms` 9.39e-17 (limit 5e-3) |
| `coverage/directives/dc_nested3` | Tolerance | pass | 89 | wave `run 2 I(V2) nrms` 8.49e-16 (limit 5e-3) |
| `coverage/directives/dc_oct` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.25e-16 (limit 5e-3) |
| `coverage/directives/dc_temp` | Tolerance | pass | 9 | wave `I(D1) nrms` 8.28e-4 (limit 5e-3) |
| `coverage/directives/end_ignored` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_brace_quote` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/directives/expr_bsrc_half` | KnownDiff | known-diff | 19 | op `V(b8)` 1.00e9 (limit 1e-3) |
| `coverage/directives/expr_bsrc_idtmod` | Tolerance | pass | 9 | wave `V(im) max` 7.86e-9 (limit 5e-2) |
| `coverage/directives/expr_bsrc_math` | Exact | pass | 79 | op `V(b06)` 2.12e-16 (limit 1e-9) |
| `coverage/directives/expr_bsrc_prec` | Exact | pass | 59 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_bsrc_random` | KnownDiff | known-diff | 21 | op `V(r3)` 3.83e8 (limit 1e-3) |
| `coverage/directives/expr_bsrc_round` | Exact | pass | 73 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_bsrc_smallsig` | Tolerance | pass | 21 | op `V(a)` 2.22e-16 (limit 1e-3) |
| `coverage/directives/expr_bsrc_time` | Tolerance | pass | 63 | wave `V(dd) nrms` 1.48e-4 (limit 2e-3) |
| `coverage/directives/expr_e_table` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/directives/expr_func` | Exact | pass | 17 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_laplace_caret` | Tolerance | pass | 20 | wave `V(o2) nrms` 1.29e-16 (limit 5e-3) |
| `coverage/directives/expr_meas_ac` | Tolerance | pass | 29 | meas `mn` 8.59e-15 (limit 1e-3) |
| `coverage/directives/expr_meas_table` | KnownDiff | known-diff | 14 | meas `t2` inf (limit 0e0) |
| `coverage/directives/expr_meas_trig` | KnownDiff | known-diff | 23 | meas `t1` 8.82e1 (limit 1e-3) |
| `coverage/directives/expr_meas_wave` | Tolerance | pass | 31 | wave `V(in) nrms` 5.89e-17 (limit 5e-3) |
| `coverage/directives/expr_param_clamp` | KnownDiff | known-diff | 15 | op `V(n01)` 1.00e101 (limit 1e-3) |
| `coverage/directives/expr_param_const` | Exact | pass | 19 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_param_edge` | Exact | pass | 21 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_param_math` | Exact | pass | 73 | op `V(n09)` 2.01e-16 (limit 1e-9) |
| `coverage/directives/expr_param_order` | Exact | pass | 15 | op `V(n04)` 1.86e-16 (limit 1e-9) |
| `coverage/directives/expr_param_prec` | Exact | pass | 77 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_param_redef` | Exact | pass | 7 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_param_round` | Exact | pass | 97 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_param_string` | Tolerance | pass | 16 | op `I(D4)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/expr_param_temp` | Exact | pass | 5 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_param_units` | Exact | pass | 23 | op `V(n05)` 1.11e-16 (limit 1e-9) |
| `coverage/directives/expr_unicode` | Exact | pass | 11 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_value_caret` | Exact | pass | 14 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/four_forms` | Tolerance | pass | 31 | four `V(in) THD` 1.47e-4 (limit 2e-3) |
| `coverage/directives/global_nodes` | Tolerance | pass | 9 | op `I(V1)` 8.67e-10 (limit 1e-3) |
| `coverage/directives/ic_dc_ignored` | Tolerance | pass | 11 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/ic_dot_op` | Tolerance | pass | 6 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/ic_op` | Tolerance | pass | 30 | wave `I(C1) max` 3.42e-9 (limit 5e-2) |
| `coverage/directives/ic_subckt_node` | Tolerance | pass | 12 | wave `I(V1) nrms` 3.24e-13 (limit 5e-3) |
| `coverage/directives/ic_vdiff` | Tolerance | pass | 36 | wave `I(C1) max` 1.69e-8 (limit 5e-2) |
| `coverage/directives/include_lib` | Tolerance | pass | 9 | op `I(D1)` 2.24e-7 (limit 1e-3) |
| `coverage/directives/ind_flux_rser` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/keepnode_backanno` | Tolerance | pass | 17 | op `V(b)` 1.67e-16 (limit 1e-3) |
| `coverage/directives/lib_squote` | Tolerance | pass | 4 | op `I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/lib_step` | KnownDiff | known-diff | 2 | struct `raw vectors` inf (limit 0e0) |
| `coverage/directives/loadbias` | KnownDiff | known-diff | 10 | op `V(b)` 5.00e9 (limit 1e-3) |
| `coverage/directives/machine_abbrev` | KnownDiff | known-diff | 27 | wave `I(R2) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/machine_counter` | KnownDiff | known-diff | 27 | wave `I(R2) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/machine_min` | KnownDiff | known-diff | 9 | wave `I(R1) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/machine_state_out` | KnownDiff | known-diff | 15 | wave `I(R1) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/meas_dc` | Tolerance | pass | 17 | meas `ig` 5.26e-7 (limit 1e-3) |
| `coverage/directives/meas_op` | Tolerance | pass | 9 | meas `pp` 0.00e0 (limit 1e-3) |
| `coverage/directives/meas_td_exact` | KnownDiff | known-diff | 15 | meas `tr` 2.50e-1 (limit 1e-3) |
| `coverage/directives/meas_tf` | Tolerance | pass | 11 | meas `g` 0.00e0 (limit 1e-3) |
| `coverage/directives/meas_tf_hash` | KnownDiff | skipped | 0 | elaboration: .meas syntax errors |
| `coverage/directives/meas_tran_forms` | Tolerance | pass | 31 | meas `d1` 1.47e-9 (limit 1e-3) |
| `coverage/directives/meas_when_endpoint` | KnownDiff | known-diff | 8 | meas `vx` inf (limit 0e0) |
| `coverage/directives/model_ako` | Tolerance | pass | 10 | op `I(D2)` 3.04e-7 (limit 1e-3) |
| `coverage/directives/model_strexpr` | Tolerance | pass | 4 | op `I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/net_oneport` | Tolerance | pass | 23 | wave `Zin(V1) nrms` 1.70e-13 (limit 5e-3) |
| `coverage/directives/net_twoport` | Tolerance | pass | 60 | wave `Z21(V1) nrms` 2.09e-15 (limit 5e-3) |
| `coverage/directives/nodeset_bistable` | Tolerance | pass | 10 | op `I(B1)` 6.80e-14 (limit 1e-3) |
| `coverage/directives/noise_dec` | Tolerance | pass | 25 | wave `v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/directives/noise_file` | Tolerance | pass | 25 | wave `v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/directives/noise_isrc` | Tolerance | pass | 20 | wave `v(R2) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/directives/noise_lin_diff` | Tolerance | pass | 25 | wave `v(onoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/directives/noise_list` | Tolerance | pass | 25 | wave `v(onoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/directives/noise_meas` | Tolerance | pass | 30 | meas `ni` 3.62e-8 (limit 1e-3) |
| `coverage/directives/noise_oct` | Tolerance | pass | 25 | wave `v(onoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/directives/op_basic` | Tolerance | pass | 9 | op `V(b)` 5.57e-8 (limit 1e-3) |
| `coverage/directives/opt_autognd` | Tolerance | pass | 6 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_cshunt` | KnownDiff | known-diff | 18 | wave `I(R2) max` 1.13e0 (limit 5e-2) |
| `coverage/directives/opt_cshuntintern` | KnownDiff | known-diff | 18 | wave `I(R1) max` 6.67e-1 (limit 5e-2) |
| `coverage/directives/opt_defwl` | Tolerance | pass | 15 | op `I(V3)` 5.90e-16 (limit 1e-3) |
| `coverage/directives/opt_gfarad` | KnownDiff | known-diff | 5 | op `I(C1)` 5.00e2 (limit 1e-3) |
| `coverage/directives/opt_gfarad_default` | Tolerance | pass | 9 | op `I(R1)` 2.12e-16 (limit 1e-3) |
| `coverage/directives/opt_gfarad_gmin` | KnownDiff | known-diff | 5 | op `V(a)` 1.00e0 (limit 1e-3) |
| `coverage/directives/opt_gfarad_small` | Tolerance | pass | 5 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_gfloat_default` | KnownDiff | known-diff | 10 | op `V(d)` 5.00e8 (limit 1e-3) |
| `coverage/directives/opt_gfloat_isrc` | KnownDiff | known-diff | 4 | op `V(a)` 1.00e0 (limit 1e-3) |
| `coverage/directives/opt_gfloat_value` | KnownDiff | known-diff | 4 | op `I(C1)` 1.00e3 (limit 1e-3) |
| `coverage/directives/opt_gmin` | Tolerance | pass | 14 | op `I(D1)` 1.25e-6 (limit 1e-3) |
| `coverage/directives/opt_gminsteps_dc` | Tolerance | pass | 11 | wave `I(D1) nrms` 3.30e-4 (limit 5e-3) |
| `coverage/directives/opt_gshunt` | Tolerance | pass | 9 | op `V(c)` 1.11e-16 (limit 1e-3) |
| `coverage/directives/opt_induc_default` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_log_flags` | Tolerance | pass | 21 | wave `I(D1) nrms` 8.43e-4 (limit 5e-3) |
| `coverage/directives/opt_maxstep` | Tolerance | pass | 19 | wave `I(R1) nrms` 1.25e-10 (limit 5e-3) |
| `coverage/directives/opt_meascplxfmt` | Tolerance | pass | 19 | meas `gm` 1.31e-16 (limit 1e-3) |
| `coverage/directives/opt_method_gear` | Tolerance | pass | 30 | wave `I(C1) nrms` 8.31e-13 (limit 2e-2) |
| `coverage/directives/opt_method_modtrap` | Tolerance | pass | 30 | wave `V(a) max` 5.81e-2 (limit 1e-1) |
| `coverage/directives/opt_method_trap` | Tolerance | pass | 30 | wave `I(C1) nrms` 2.79e-12 (limit 2e-2) |
| `coverage/directives/opt_misc_accepted` | Tolerance | pass | 21 | wave `I(C1) nrms` 1.76e-11 (limit 5e-3) |
| `coverage/directives/opt_extra_defaults` | Tolerance | pass | 21 | wave `I(D1) nrms` 8.43e-4 (limit 5e-3) |
| `coverage/directives/opt_noopiter` | Tolerance | pass | 6 | op `V(b)` 5.65e-8 (limit 1e-3) |
| `coverage/directives/opt_numdgt_low` | Tolerance | pass | 19 | op `I(V1)` 3.57e-8 (limit 1e-3) |
| `coverage/directives/opt_op_flags` | Tolerance | pass | 14 | op `V(e)` 5.93e-8 (limit 1e-3) |
| `coverage/directives/opt_option_singular` | Tolerance | pass | 4 | op `I(D1)` 7.82e-6 (limit 1e-3) |
| `coverage/directives/opt_plotwinsize` | Tolerance | pass | 18 | wave `I(C1) nrms` 9.19e-14 (limit 1e-2) |
| `coverage/directives/opt_recovered_accepted` | Tolerance | pass | 21 | wave `I(C1) nrms` 1.76e-11 (limit 5e-3) |
| `coverage/directives/opt_referencenode` | Tolerance | pass | 6 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_spaced` | Tolerance | pass | 4 | op `I(D1)` 1.34e-5 (limit 1e-3) |
| `coverage/directives/opt_temp_tnom` | Tolerance | pass | 7 | op `I(D2)` 2.18e-5 (limit 1e-3) |
| `coverage/directives/opt_thev_induc` | KnownDiff | known-diff | 9 | op `L2:flux` 1.00e6 (limit 1e-3) |
| `coverage/directives/opt_tolerances` | Tolerance | pass | 27 | wave `I(C1) max` 6.97e-3 (limit 5e-2) |
| `coverage/directives/opt_topologycheck0` | KnownDiff | known-diff | 10 | op `V(d)` 2.00e18 (limit 1e-3) |
| `coverage/directives/param_step_expr` | Tolerance | pass | 13 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/save_multi` | Tolerance | pass | 12 | wave `I(C1) nrms` 2.61e-12 (limit 5e-3) |
| `coverage/directives/savebias_run` | Tolerance | pass | 6 | op `V(b)` 5.57e-8 (limit 1e-3) |
| `coverage/directives/step_dc` | Tolerance | pass | 21 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/step_dec` | Tolerance | pass | 43 | op `run 1 I(V1)` 1.19e-15 (limit 1e-3) |
| `coverage/directives/step_file` | Tolerance | pass | 25 | op `run 2 I(V1)` 1.45e-13 (limit 1e-3) |
| `coverage/directives/step_lin` | Tolerance | pass | 25 | op `run 4 V(out)` 1.94e-16 (limit 1e-3) |
| `coverage/directives/step_list_sorted` | Tolerance | pass | 40 | wave `run 2 I(V1) max` 1.63e-16 (limit 5e-2) |
| `coverage/directives/step_meas` | Tolerance | pass | 49 | meas `t50 step 1` 1.34e-12 (limit 1e-3) |
| `coverage/directives/step_model` | KnownDiff | known-diff | 11 | struct `raw vectors` inf (limit 0e0) |
| `coverage/directives/step_nested3` | Tolerance | pass | 61 | wave `run 5 V(in) nrms` 1.38e-16 (limit 5e-3) |
| `coverage/directives/step_oct` | Tolerance | pass | 49 | op `run 4 V(out)` 2.13e-16 (limit 1e-3) |
| `coverage/directives/step_source` | Tolerance | pass | 22 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/step_temp` | Tolerance | pass | 17 | op `run 4 I(D1)` 3.38e-5 (limit 1e-3) |
| `coverage/directives/subckt_nested_def` | Tolerance | pass | 6 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/subckt_param_scope` | KnownDiff | known-diff | 9 | op `V(n1)` 4.00e0 (limit 1e-3) |
| `coverage/directives/subckt_params` | Tolerance | pass | 15 | op `Ix(x4:out)` 1.08e-10 (limit 1e-3) |
| `coverage/directives/subckt_strname` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/temp_list` | Tolerance | pass | 19 | op `run 3 I(D1)` 3.38e-5 (limit 1e-3) |
| `coverage/directives/temp_single` | Tolerance | pass | 6 | op `I(D1)` 1.94e-5 (limit 1e-3) |
| `coverage/directives/temp_tran` | Tolerance | pass | 29 | wave `run 2 I(D1) max` 2.44e-5 (limit 5e-2) |
| `coverage/directives/tf_isrc` | Tolerance | pass | 11 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/tf_nonlin` | Tolerance | pass | 13 | tf `transfer_function` 3.03e-6 (limit 1e-3) |
| `coverage/directives/tf_vdiff` | Tolerance | pass | 13 | tf `V1#input_impedance` 4.23e-16 (limit 1e-3) |
| `coverage/directives/tran_convreport` | Tolerance | pass | 18 | wave `I(C1) max` 4.85e-10 (limit 5e-2) |
| `coverage/directives/tran_meas_tstart` | Tolerance | pass | 21 | meas `av` 5.97e-13 (limit 1e-3) |
| `coverage/directives/tran_modifiers_mixed` | Tolerance | pass | 12 | wave `I(V1) max` 4.00e-9 (limit 5e-2) |
| `coverage/directives/tran_onearg` | Tolerance | pass | 18 | wave `I(C1) max` 1.82e-11 (limit 5e-2) |
| `coverage/directives/tran_startup` | Tolerance | pass | 27 | wave `I(I1) max` 4.00e-9 (limit 5e-2) |
| `coverage/directives/tran_tstart` | Tolerance | pass | 18 | wave `I(C1) nrms` 1.92e-14 (limit 5e-3) |
| `coverage/directives/tran_tstep0` | Tolerance | pass | 18 | wave `I(C1) nrms` 5.98e-11 (limit 5e-3) |
| `coverage/directives/tran_uic` | KnownDiff | known-diff | 26 | wave `I(V1) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/tran_uic_vsrc` | KnownDiff | known-diff | 12 | wave `I(V1) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/wave_basic` | Tolerance | pass | 13 | wave `I(R1) nrms` 1.03e-10 (limit 5e-3) |
| `coverage/elements/a_buf_tripdt` | Tolerance | pass | 31 | wave `I8(A1) max` 7.34e-8 (limit 5e-2) |
| `coverage/elements/a_dflop` | KnownDiff | known-diff | 33 | wave `I8(A1) max` 1.00e0 (limit 5e-2) |
| `coverage/elements/a_gate_timing` | KnownDiff | known-diff | 106 | wave `I8(A5) max` 1.00e0 (limit 5e-2) |
| `coverage/elements/a_gates_op` | Tolerance | pass | 71 | op `V(buf4)` 1.67e-16 (limit 1e-3) |
| `coverage/elements/a_misc_digital` | KnownDiff | known-diff | 154 | wave `V(p2) max` 1.00e0 (limit 5e-2) |
| `coverage/elements/a_modulate` | Tolerance | pass | 33 | wave `V(out) nrms` 3.77e-5 (limit 5e-3) |
| `coverage/elements/a_ota` | Tolerance | pass | 11 | wave `V(o3) max` 1.94e-6 (limit 5e-2) |
| `coverage/elements/a_ota_clamp_dc` | Tolerance | pass | 3 | wave `V(o1) nrms` 6.61e-5 (limit 5e-3) |
| `coverage/elements/a_ota_extra` | Tolerance | pass | 36 | wave `I8(A2) nrms` 1.38e-7 (limit 5e-3) |
| `coverage/elements/a_ota_noise` | Tolerance | pass | 29 | meas `n1k` 1.26e-8 (limit 1e-3) |
| `coverage/elements/a_schmitt` | Tolerance | pass | 72 | wave `V(qi) max` 5.24e-9 (limit 5e-2) |
| `coverage/elements/a_varistor` | Tolerance | pass | 23 | wave `I8(A1) nrms` 1.78e-15 (limit 5e-3) |
| `coverage/elements/b_forms_op` | Tolerance | pass | 26 | op `V(br)` 1.80e-10 (limit 1e-3) |
| `coverage/elements/b_ic_ddt` | KnownDiff | known-diff | 19 | wave `I(R1) max` 2.50e-1 (limit 5e-2) |
| `coverage/elements/b_ic_tran` | Tolerance | pass | 29 | meas `c_end` 6.50e-9 (limit 1e-3) |
| `coverage/elements/b_laplace_ac` | Tolerance | pass | 25 | meas `m1` 1.57e-16 (limit 1e-3) |
| `coverage/elements/b_laplace_tran` | Tolerance | pass | 24 | meas `v3` 9.45e-4 (limit 1e-3) |
| `coverage/elements/b_p_sweep` | Tolerance | pass | 7 | wave `I(V1) nrms` 1.19e-16 (limit 5e-3) |
| `coverage/elements/b_p_sweep2` | Tolerance | pass | 7 | wave `I(V1) nrms` 2.12e-16 (limit 5e-3) |
| `coverage/elements/b_tripdv` | Tolerance | pass | 19 | wave `V(o) max` 7.34e-8 (limit 5e-2) |
| `coverage/elements/c_floating_isrc` | KnownDiff | known-diff | 4 | op `V(a)` 1.00e0 (limit 1e-3) |
| `coverage/elements/c_ic_tran` | Tolerance | pass | 42 | meas `a1` 1.00e-6 (limit 1e-3) |
| `coverage/elements/c_lser_rlshunt` | KnownDiff | known-diff | 29 | meas `b2` 1.96e2 (limit 1e-3) |
| `coverage/elements/c_parasitics_ac` | Tolerance | pass | 25 | wave `V(b) nrms` 5.37e-15 (limit 5e-3) |
| `coverage/elements/c_q_expr` | Tolerance | pass | 30 | wave `I(R1) max` 8.69e-10 (limit 5e-2) |
| `coverage/elements/c_q_m` | KnownDiff | known-diff | 29 | wave `I(R2) max` 4.99e-1 (limit 5e-2) |
| `coverage/elements/c_rpar_gfarad` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/c_temp_model` | Tolerance | pass | 21 | meas `vc` 1.57e-16 (limit 1e-3) |
| `coverage/elements/d_instance` | Tolerance | pass | 19 | op `V(f)` 4.12e-5 (limit 1e-3) |
| `coverage/elements/d_series_n` | KnownDiff | known-diff | 7 | op `V(d)` 6.67e-1 (limit 1e-3) |
| `coverage/elements/e_forms_dc` | Tolerance | pass | 29 | wave `V(o2) nrms` 1.27e-16 (limit 5e-3) |
| `coverage/elements/e_laplace` | Tolerance | pass | 22 | meas `m1` 8.88e-16 (limit 1e-3) |
| `coverage/elements/f_forms` | Tolerance | pass | 39 | wave `I(R5) nrms` 7.62e-17 (limit 5e-3) |
| `coverage/elements/fra_probe` | Tolerance | pass | 31 | fra `fra_probe.fra_1.raw probe_1 (first group)` 6.82e-2 (limit 1e-1) |
| `coverage/elements/g_forms` | Tolerance | pass | 39 | wave `V(o2) nrms` 1.35e-16 (limit 5e-3) |
| `coverage/elements/g_laplace_ac` | Tolerance | pass | 18 | meas `m1` 3.14e-16 (limit 1e-3) |
| `coverage/elements/gen_dynamic_node` | Tolerance | pass | 14 | op `I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/elements/h_forms` | Tolerance | pass | 33 | wave `V(o3) nrms` 1.73e-4 (limit 5e-3) |
| `coverage/elements/i_dc_ac_r` | Tolerance | pass | 34 | meas `va` 0.00e0 (limit 1e-3) |
| `coverage/elements/i_flagloads` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/i_load_op` | Tolerance | pass | 10 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/i_resistive` | KnownDiff | known-diff | 4 | op `I(V2)` 1.00e0 (limit 1e-3) |
| `coverage/elements/i_table` | Tolerance | pass | 13 | wave `I(V1) nrms` 4.74e-17 (limit 5e-3) |
| `coverage/elements/i_waveforms` | Tolerance | pass | 57 | wave `V(f) max` 4.41e-4 (limit 5e-2) |
| `coverage/elements/j_instance` | Tolerance | pass | 34 | op `Ig(J3)` 7.28e-9 (limit 1e-3) |
| `coverage/elements/j_mult` | KnownDiff | known-diff | 10 | op `I(VG)` 1.25e-2 (limit 1e-3) |
| `coverage/elements/jq_ic_uic` | Tolerance | pass | 36 | struct `run 1 time span` 1.32e-16 (limit 1e-3) |
| `coverage/elements/k_multi_ac` | Tolerance | pass | 61 | wave `I(L2) nrms` 3.05e-15 (limit 5e-3) |
| `coverage/elements/l_default_rser_op` | Tolerance | pass | 17 | op `I(V1)` 2.17e-16 (limit 1e-3) |
| `coverage/elements/l_flux` | Tolerance | pass | 19 | wave `I(R1) nrms` 1.24e-5 (limit 5e-3) |
| `coverage/elements/l_flux_rpar` | KnownDiff | known-diff | 32 | meas `bmax` 3.12e1 (limit 1e-3) |
| `coverage/elements/l_hysteretic` | Tolerance | pass | 20 | wave `V(a) nrms` 2.35e-8 (limit 5e-3) |
| `coverage/elements/l_ic_rser` | Tolerance | pass | 55 | op `V(d)` 5.00e-5 (limit 1e-3) |
| `coverage/elements/l_parasitics_ac` | Tolerance | pass | 42 | meas `ve` 7.32e-6 (limit 1e-3) |
| `coverage/elements/l_tc_temp` | KnownDiff | known-diff | 23 | op `I(L1)` 3.99e-1 (limit 1e-3) |
| `coverage/elements/l_thev_induc` | Tolerance | pass | 7 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/m_defl_defw` | Tolerance | pass | 11 | op `Ib(M1)` 6.15e-14 (limit 1e-3) |
| `coverage/elements/m_ic_uic` | Tolerance | pass | 8 | wave `V(g) max` 6.37e-3 (limit 5e-2) |
| `coverage/elements/m_instance_op` | Tolerance | pass | 45 | op `Ib(M5)` 1.70e-8 (limit 1e-3) |
| `coverage/elements/m_mult` | KnownDiff | known-diff | 11 | op `Ib(M2)` 5.99e-3 (limit 1e-3) |
| `coverage/elements/m_vdmos_instance` | Tolerance | pass | 20 | op `Is(M2)` 9.91e-10 (limit 1e-3) |
| `coverage/elements/o_ltra` | Tolerance | pass | 35 | meas `vout` 4.86e-5 (limit 1e-3) |
| `coverage/elements/p_cpl` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/elements/q_instance` | Tolerance | pass | 45 | op `Ic(Q5)` 1.39e-6 (limit 1e-3) |
| `coverage/elements/q_mult` | Tolerance | pass | 11 | op `V(e1)` 1.15e-6 (limit 1e-3) |
| `coverage/elements/r_tc_temp` | Tolerance | pass | 7 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/r_values` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/s_switch` | KnownDiff | known-diff | 62 | wave `V(o1) nrms` 1.87e-2 (limit 5e-3) |
| `coverage/elements/t_tline` | Tolerance | pass | 36 | wave `I(R2) max` 1.82e-14 (limit 5e-2) |
| `coverage/elements/t_tline_fnl` | Tolerance | pass | 34 | wave `Id(T1) nrms` 6.52e-17 (limit 5e-3) |
| `coverage/elements/u_urc` | Tolerance | pass | 125 | wave `I(U1#rhi1) nrms` 1.00e-8 (limit 5e-3) |
| `coverage/elements/uic_vsrc_current` | KnownDiff | known-diff | 12 | meas `i0` 1.00e0 (limit 1e-3) |
| `coverage/elements/v_exp_defaults` | KnownDiff | known-diff | 14 | meas `b1` 1.07e0 (limit 1e-3) |
| `coverage/elements/v_exp_sffm` | Tolerance | pass | 24 | wave `V(c) nrms` 2.65e-11 (limit 5e-3) |
| `coverage/elements/v_pulse_forms` | Tolerance | pass | 46 | meas `a2` 2.16e-15 (limit 1e-3) |
| `coverage/elements/v_pulse_halfsine` | KnownDiff | known-diff | 14 | meas `a1` 7.07e-1 (limit 1e-3) |
| `coverage/elements/v_pulse_overlap` | KnownDiff | known-diff | 15 | wave `I(V1) max` 1.00e0 (limit 5e-2) |
| `coverage/elements/v_pwl_file` | Tolerance | pass | 23 | meas `b1` 1.67e-15 (limit 1e-3) |
| `coverage/elements/v_pwl_forms` | Tolerance | pass | 66 | meas `d1` 7.77e-16 (limit 1e-3) |
| `coverage/elements/v_pwl_repeat0` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/elements/v_rser_cpar_ac` | Tolerance | pass | 23 | meas `m1` 1.11e-16 (limit 1e-3) |
| `coverage/elements/v_rser_cpar_tran` | KnownDiff | known-diff | 14 | wave `I(V1) max` 2.04e0 (limit 5e-2) |
| `coverage/elements/v_sine_forms` | Tolerance | pass | 44 | meas `a1` 2.61e-12 (limit 1e-3) |
| `coverage/elements/v_startup` | Tolerance | pass | 14 | meas `a1` 1.78e-16 (limit 1e-3) |
| `coverage/elements/v_trigger` | KnownDiff | known-diff | 31 | wave `I(V2) max` 7.50e-1 (limit 5e-2) |
| `coverage/elements/v_wavefile` | Tolerance | pass | 33 | wave `V(a) nrms` 1.58e-15 (limit 5e-3) |
| `coverage/elements/w_csw` | Tolerance | pass | 29 | wave `I(W1) max` 5.23e-9 (limit 5e-2) |
| `coverage/elements/x_params_m` | Tolerance | pass | 10 | op `Ix(x2:out)` 2.60e-16 (limit 1e-3) |
| `coverage/elements/x_subckt` | Tolerance | pass | 18 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/y_txl` | KnownDiff | known-diff | 23 | meas `v1` 6.87e-3 (limit 1e-3) |
| `coverage/elements/z_igbt` | Tolerance | pass | 12 | wave `Ig(Z2) nrms` 9.76e-6 (limit 5e-3) |
| `coverage/elements/z_mesfet` | Tolerance | pass | 20 | op `V(s5)` 5.93e-4 (limit 1e-3) |
| `coverage/elements/z_mesfet_m` | KnownDiff | known-diff | 10 | op `Ig(Z3)` 8.26e-3 (limit 1e-3) |
| `coverage/models/b3soi/b3soi_ac` | KnownDiff | pass | 90 | wave `I(Rcgdo0) nrms` 4.58e-12 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dc` | KnownDiff | pass | 1061 | wave `run 3 Is(Mnch2) nrms` 1.58e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto1` | KnownDiff | pass | 3921 | wave `run 2 Is(Malpha01) nrms` 6.04e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto10` | KnownDiff | pass | 3921 | wave `run 4 Is(Mpuc2) nrms` 2.19e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto11` | KnownDiff | known-diff | 3921 | wave `run 1 I(Vd) max` 1.00e0 (limit 5e-2) |
| `coverage/models/b3soi/b3soi_dcauto12` | KnownDiff | pass | 3921 | wave `run 2 Is(Mwalpha01) nrms` 1.46e-3 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto13` | KnownDiff | pass | 3921 | wave `run 2 Is(Mwisdif2) nrms` 5.50e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto14` | KnownDiff | pass | 3921 | wave `run 2 Is(Mwr2) nrms` 3.73e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto15` | KnownDiff | pass | 3921 | wave `run 4 Is(Mwuc2) nrms` 1.19e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto16` | KnownDiff | pass | 657 | wave `run 2 Is(Mxt2) nrms` 1.17e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto2` | KnownDiff | pass | 3921 | wave `run 1 Is(Mdvt10) nrms` 1.25e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto3` | KnownDiff | pass | 3921 | wave `run 2 Is(Mlalpha01) nrms` 3.81e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto4` | KnownDiff | pass | 3921 | wave `run 2 Is(Mlbjt02) nrms` 4.94e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto5` | KnownDiff | pass | 3921 | wave `run 2 Is(Mlisdif2) nrms` 4.52e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto6` | KnownDiff | pass | 3921 | wave `run 3 Is(Mluc2) nrms` 6.40e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto7` | KnownDiff | pass | 3921 | wave `run 2 Is(Mndiode0) nrms` 4.33e-7 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto8` | KnownDiff | pass | 3921 | wave `run 2 Is(Mpalpha01) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto9` | KnownDiff | pass | 3921 | wave `run 2 Is(Mpisdif2) nrms` 9.20e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_ac1` | Tolerance | pass | 464 | op `I(Vcc)` 1.60e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac2` | KnownDiff | known-diff | 248 | wave `Ib(Qxcjc20) max` 7.49e-1 (limit 5e-2) |
| `coverage/models/bjt/bjt_ac3` | KnownDiff | known-diff | 464 | wave `Ib(Qxcjs0) max` 6.81e1 (limit 5e-2) |
| `coverage/models/bjt/bjt_ac4` | Tolerance | pass | 302 | op `I(Vcc)` 1.60e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac5` | Tolerance | pass | 356 | op `V(ciparea2)` 5.09e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_dc1` | Tolerance | pass | 625 | wave `run 3 Ib(Qnf2) nrms` 4.34e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc10` | KnownDiff | known-diff | 337 | wave `run 3 Is(Qpvaf0) max` 1.50e0 (limit 5e-2) |
| `coverage/models/bjt/bjt_dc11` | Tolerance | pass | 361 | wave `run 2 Ib(Qipm1) nrms` 7.47e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc12` | Tolerance | pass | 193 | wave `run 2 Ib(Qibc2) nrms` 7.47e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc2` | Tolerance | pass | 265 | wave `run 3 Ib(Qisc2) nrms` 7.47e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc3` | Tolerance | pass | 625 | wave `run 3 Ic(Qvar0) nrms` 8.82e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc4` | Tolerance | pass | 265 | wave `run 1 Ie(Qirb1) nrms` 1.10e-4 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc5` | Tolerance | pass | 625 | wave `run 1 Is(Qiss0) nrms` 5.93e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc6` | Tolerance | pass | 265 | wave `run 2 Ic(Qrco2) nrms` 2.53e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc7` | KnownDiff | known-diff | 625 | wave `run 3 Ic(Qnbvcbo0) max` 9.88e-1 (limit 5e-2) |
| `coverage/models/bjt/bjt_dc8` | KnownDiff | known-diff | 265 | wave `run 3 Is(Qprenode2) max` 1.00e0 (limit 5e-2) |
| `coverage/models/bjt/bjt_dc9` | KnownDiff | known-diff | 625 | wave `run 1 Ib(Qpnf2) max` 1.16e0 (limit 5e-2) |
| `coverage/models/bjt/bjt_noise_af` | Tolerance | pass | 86 | op `Ie(Q1)` 1.29e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_noise_kf` | Tolerance | pass | 86 | op `Ie(Q1)` 1.29e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_temp1` | Tolerance | pass | 625 | wave `run 3 Ic(Qvg0) nrms` 1.92e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp2` | Tolerance | pass | 625 | wave `run 2 Ic(Qtrm22) nrms` 2.44e-5 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp3` | Tolerance | pass | 193 | wave `run 3 Ib(Qbase) nrms` 9.90e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp4` | Tolerance | pass | 625 | wave `run 3 Ib(Qtbvcbo10) nrms` 1.85e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp5` | KnownDiff | known-diff | 337 | wave `run 3 Ic(Qtrelgobal2) max` 5.62e-1 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_cjc` | Tolerance | pass | 27 | wave `V(bbase) max` 1.69e-3 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_cje` | Tolerance | pass | 27 | wave `V(bcje1) max` 4.13e-4 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_ipicvbe` | Tolerance | pass | 27 | wave `V(bipicvbe2) max` 4.62e-4 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_ipicvce` | Tolerance | pass | 27 | wave `V(bipicvce2) max` 4.62e-4 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_ptf` | Tolerance | pass | 27 | wave `V(bptf2) max` 1.35e-2 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_quasimod` | Tolerance | pass | 27 | wave `V(bquasimod1) max` 7.33e-3 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_tf` | Tolerance | pass | 27 | wave `V(btf2) max` 2.02e-2 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_tr` | Tolerance | pass | 27 | wave `V(btr0) max` 1.76e-2 (limit 5e-2) |
| `coverage/models/bsim1/bsim1_ac` | KnownDiff | pass | 90 | op `I(Vdd)` 1.57e-9 (limit 1e-3) |
| `coverage/models/bsim1/bsim1_dc1` | KnownDiff | pass | 1061 | wave `run 1 Is(Mphi0) nrms` 6.20e-7 (limit 5e-3) |
| `coverage/models/bsim1/bsim1_dc2` | KnownDiff | pass | 341 | wave `run 1 Is(Mn02) nrms` 6.09e-7 (limit 5e-3) |
| `coverage/models/bsim1/bsim1_dcauto1` | KnownDiff | known-diff | 3921 | wave `run 1 I(Vd) max` 1.00e0 (limit 5e-2) |
| `coverage/models/bsim1/bsim1_dcauto2` | KnownDiff | pass | 2865 | wave `run 2 Is(Mwphi2) nrms` 2.67e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_ac` | KnownDiff | known-diff | 118 | wave `I(Vb) max` 7.25e-1 (limit 5e-2) |
| `coverage/models/bsim2/bsim2_dc1` | KnownDiff | pass | 1061 | wave `run 5 Ib(Mvfb2) nrms` 1.42e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dc2` | KnownDiff | pass | 341 | wave `run 5 Ib(Mvglow2) nrms` 1.42e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto1` | KnownDiff | pass | 3921 | wave `run 4 Ib(Mlu1d2) nrms` 1.45e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto2` | KnownDiff | pass | 3921 | wave `run 1 I(Vd) nrms` 1.50e-3 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto3` | KnownDiff | pass | 3921 | wave `run 4 Ib(Mwvghigh2) nrms` 1.45e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto4` | KnownDiff | pass | 561 | wave `run 4 Ib(Mxpart2) nrms` 1.45e-9 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_ac1` | Tolerance | pass | 686 | wave `Ig(Mdlc2) nrms` 4.08e-12 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_ac2` | Tolerance | pass | 686 | wave `Id(Mcj0) nrms` 3.53e-12 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_ac3` | KnownDiff | known-diff | 686 | wave `Ig(Melm0) max` 4.26e-1 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_ac4` | Tolerance | pass | 254 | wave `Ig(Mllc2) nrms` 3.15e-12 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc1` | Tolerance | pass | 1421 | wave `run 2 Is(Mnlx1) nrms` 3.50e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc10` | KnownDiff | known-diff | 1461 | wave `run 5 Is(Mipnrd0) nrms` 7.32e-3 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc2` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 4.67e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc3` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 7.43e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc4` | Tolerance | pass | 1541 | wave `run 2 Is(Mdrout2) nrms` 2.27e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc5` | Tolerance | pass | 1541 | wave `run 4 Ib(Mbeta01) nrms` 5.17e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc6` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 5.08e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc7` | Tolerance | pass | 1541 | wave `run 2 Is(Mgamma20) nrms` 4.85e-14 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc8` | Tolerance | pass | 1541 | wave `run 4 Is(Mrsh2) nrms` 4.67e-5 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc9` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 6.74e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin1` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 5.06e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin10` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 3.99e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin11` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 1.76e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin12` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 6.71e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin13` | Tolerance | pass | 221 | wave `run 2 Is(Mwxt2) nrms` 1.31e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin2` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 3.99e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin3` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 2.28e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin4` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 5.37e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin5` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 6.82e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin6` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 5.76e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin7` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 2.97e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin8` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 6.06e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcbin9` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 5.06e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcx1` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 1.04e-14 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dcx2` | Tolerance | pass | 461 | wave `run 2 I(Vd) nrms` 2.17e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_af` | Tolerance | pass | 68 | wave `run 3 v(M1.id) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_ef` | Tolerance | pass | 68 | wave `run 3 v(M1.id) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_em` | Tolerance | pass | 68 | wave `run 1 v(M1.1overf) nrms` 2.14e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_gdsnoi` | Tolerance | pass | 68 | wave `run 3 v(M1) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_kf` | Tolerance | pass | 68 | wave `run 3 v(M1.id) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_nlev` | KnownDiff | known-diff | 68 | wave `run 3 v(M1.1overf) max` 8.54e1 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_noise_noia` | Tolerance | pass | 68 | wave `run 3 v(M1.1overf) nrms` 2.65e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noib` | Tolerance | pass | 68 | wave `run 1 v(M1.1overf) nrms` 2.78e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noic` | Tolerance | pass | 68 | wave `run 1 v(M1.1overf) nrms` 2.13e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noimod` | Tolerance | pass | 68 | wave `run 3 v(M1.1overf) nrms` 2.13e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp1` | Tolerance | pass | 925 | wave `run 2 I(Vd) nrms` 8.71e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp2` | Tolerance | pass | 853 | wave `run 1 I(Vd) nrms` 7.97e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp3` | Tolerance | pass | 205 | wave `run 3 I(Vd) nrms` 2.91e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_tran_capmod` | Tolerance | pass | 27 | wave `V(gcapmod1) max` 1.12e-4 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_cgso` | Tolerance | pass | 27 | wave `V(gcgso2) max` 6.64e-5 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_cj` | Tolerance | pass | 27 | wave `V(gcj2) max` 2.23e-4 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_nqsmod` | Tolerance | pass | 27 | wave `V(gnqsmod1) max` 1.66e-6 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_xpart` | Tolerance | pass | 27 | wave `V(gxpart2) max` 1.42e-6 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_ac1` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.40e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac10` | Tolerance | pass | 146 | op `I(Vb)` 1.26e-5 (limit 1e-3) |
| `coverage/models/bsim4/bsim4_ac2` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.97e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac3` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.57e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac4` | KnownDiff | known-diff | 686 | wave `Is(Macnqsmod2) max` 1.47e-1 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_ac5` | KnownDiff | known-diff | 686 | wave `Is(Mipacnqsmod2) max` 1.47e-1 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_ac6` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.43e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac7` | Tolerance | pass | 308 | op `I(Vg)` 4.44e-7 (limit 1e-3) |
| `coverage/models/bsim4/bsim4_ac8` | Tolerance | pass | 686 | op `I(Vb)` 3.61e-4 (limit 1e-3) |
| `coverage/models/bsim4/bsim4_ac9` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.90e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc1` | Tolerance | pass | 1541 | wave `run 2 Is(Mvtho2) nrms` 3.14e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc10` | Tolerance | pass | 1541 | wave `run 2 Is(Mlw1) nrms` 1.09e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc11` | Tolerance | pass | 1541 | wave `run 5 I(Vg) nrms` 1.56e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc12` | KnownDiff | known-diff | 1541 | wave `run 1 Is(Mrsh1) max` 6.41e-2 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_dc13` | KnownDiff | known-diff | 1461 | wave `run 1 Is(Mipnrd2) max` 6.41e-2 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_dc14` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 1.94e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc2` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 9.85e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc3` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 1.22e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc4` | Tolerance | pass | 1541 | wave `run 4 Is(Mrdw2) nrms` 3.40e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc5` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 2.00e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc6` | Tolerance | pass | 1541 | wave `run 4 Is(Mpscbe10) nrms` 1.52e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc7` | Tolerance | pass | 1541 | wave `run 1 Is(Mbgidl0) nrms` 8.07e-11 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc8` | Tolerance | pass | 1541 | wave `run 4 Ig(Mcigc2) nrms` 8.03e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dc9` | Tolerance | pass | 1541 | wave `run 2 Is(Mngate1) nrms` 1.90e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin1` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.12e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin10` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 1.38e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin11` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.34e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin12` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 1.27e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin13` | Tolerance | pass | 2501 | wave `run 2 Is(Mppscbe21) nrms` 8.92e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin14` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.42e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin15` | Tolerance | pass | 2501 | wave `run 2 I(Vd) nrms` 1.79e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin16` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.74e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin17` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.14e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin18` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin19` | Tolerance | pass | 2501 | wave `run 2 Is(Mwlpeb2) nrms` 1.21e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin2` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.53e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin20` | Tolerance | pass | 2501 | wave `run 2 Is(Mwphin1) nrms` 2.00e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin21` | Tolerance | pass | 2501 | wave `run 2 Is(Mwprwg1) nrms` 1.45e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin22` | Tolerance | pass | 2501 | wave `run 2 Is(Mwwr0) nrms` 1.48e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin3` | Tolerance | pass | 2501 | wave `run 2 Is(Mldwg2) nrms` 1.05e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin4` | Tolerance | pass | 2501 | wave `run 2 Is(Mletab0) nrms` 1.14e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin5` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.46e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin6` | Tolerance | pass | 2501 | wave `run 2 Is(Mlphin1) nrms` 2.00e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin7` | Tolerance | pass | 2501 | wave `run 2 Is(Mlvoff1) nrms` 1.00e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin8` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.63e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcbin9` | Tolerance | pass | 2501 | wave `run 3 I(Vd) nrms` 1.34e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx1` | Tolerance | pass | 1541 | wave `run 1 I(Vd) nrms` 7.26e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx10` | Tolerance | pass | 701 | wave `run 2 Is(Mwwn1) nrms` 9.93e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx11` | Tolerance | pass | 461 | wave `run 5 Is(Mipscc1) nrms` 6.78e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx2` | Tolerance | pass | 1541 | wave `run 1 Is(Mtbgbsub0) nrms` 3.12e-15 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx3` | Tolerance | pass | 221 | wave `run 2 I(Vd) nrms` 6.21e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx4` | Tolerance | pass | 1541 | wave `run 5 I(Vg) nrms` 1.71e-14 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx5` | Tolerance | pass | 461 | wave `run 3 Is(Mbigbinv1) nrms` 1.01e-9 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx6` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 6.93e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx7` | Tolerance | pass | 221 | wave `run 1 Is(Mjtsswd1) nrms` 8.08e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx8` | Tolerance | pass | 1301 | wave `run 1 Is(Mnjtsswg0) nrms` 5.29e-10 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_dcx9` | Tolerance | pass | 1541 | wave `run 2 I(Vd) nrms` 8.99e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_af` | Tolerance | pass | 122 | wave `run 3 v(M1.1overf) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_ef` | Tolerance | pass | 122 | wave `run 1 v(M1.1overf) nrms` 3.36e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_fnoimod` | Tolerance | pass | 86 | wave `run 2 v(M1.1overf) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_kf` | Tolerance | pass | 122 | wave `run 3 v(M1.1overf) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_noia` | Tolerance | pass | 122 | wave `run 1 v(M1.1overf) nrms` 3.15e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_noib` | Tolerance | pass | 122 | wave `run 1 v(M1.1overf) nrms` 3.09e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_noic` | Tolerance | pass | 122 | wave `run 3 v(M1.1overf) nrms` 2.56e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_ntnoi` | Tolerance | pass | 122 | wave `run 3 v(M1.1overf) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_rnoia` | Tolerance | pass | 122 | wave `run 1 v(inoise) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_rnoib` | Tolerance | pass | 122 | wave `run 2 v(inoise) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_tnoia` | Tolerance | pass | 122 | wave `run 2 v(inoise) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_tnoib` | Tolerance | pass | 122 | wave `run 3 v(inoise) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_noise_tnoimod` | Tolerance | pass | 122 | wave `run 2 v(inoise) nrms` 2.51e-6 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp1` | Tolerance | pass | 925 | wave `run 2 I(Vd) nrms` 3.77e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp2` | Tolerance | pass | 781 | wave `run 2 I(Vd) nrms` 4.38e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp3` | Tolerance | pass | 925 | wave `run 3 I(Vd) nrms` 3.58e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp4` | Tolerance | pass | 133 | wave `run 1 I(Vd) nrms` 2.78e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_tran_capmod` | Tolerance | pass | 27 | wave `V(gcapmod1) max` 1.06e-2 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_cgso` | Tolerance | pass | 27 | wave `V(gcgso0) max` 2.18e-5 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_cjs` | Tolerance | pass | 27 | wave `V(gcjs2) max` 6.21e-4 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_rgatemod` | Tolerance | pass | 27 | wave `V(grgatemod0) max` 1.09e-2 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_trnqsmod` | Tolerance | pass | 27 | wave `V(gtrnqsmod2) max` 3.30e-4 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_xpart` | Tolerance | pass | 27 | wave `V(gxpart2) max` 1.98e-4 (limit 5e-2) |
| `coverage/models/cap/cap_ac1` | Tolerance | pass | 191 | wave `run 3 I(Ctc20) nrms` 1.86e-15 (limit 5e-3) |
| `coverage/models/cap/cap_ac2` | Tolerance | pass | 86 | wave `run 3 I(Ctrellocal2) nrms` 3.99e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac3` | KnownDiff | known-diff | 191 | wave `run 3 I(Ciplser2) max` 6.21e0 (limit 5e-2) |
| `coverage/models/cap/cap_ac4` | Tolerance | pass | 44 | wave `run 3 I(V1) nrms` 8.91e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac5` | Tolerance | pass | 93 | wave `run 3 I(Ciptrtol2) nrms` 3.99e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac6` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/models/cap/cap_ac7` | KnownDiff | known-diff | 44 | wave `run 1 I(Ciptc2) max` 5.04e-1 (limit 5e-2) |
| `coverage/models/cap/cap_tran_c` | Tolerance | pass | 15 | wave `V(nc0) nrms` 5.06e-13 (limit 5e-3) |
| `coverage/models/cap/cap_tran_ipic` | Tolerance | pass | 15 | wave `V(nipic2) nrms` 1.77e-6 (limit 5e-3) |
| `coverage/models/cap/cap_tran_vc1` | KnownDiff | known-diff | 15 | wave `V(nvc12) max` 3.11e-1 (limit 5e-2) |
| `coverage/models/cap/cap_tran_vc2` | KnownDiff | known-diff | 15 | wave `V(nvc22) max` 1.06e-1 (limit 5e-2) |
| `coverage/models/capgeo/capgeo_geo` | Tolerance | pass | 65 | wave `I(Cipw2) nrms` 3.51e-16 (limit 5e-3) |
| `coverage/models/cmodel/cmodel_ac` | Tolerance | pass | 86 | wave `run 1 I(V1) nrms` 1.98e-16 (limit 5e-3) |
| `coverage/models/cpl/cpl_tran_dimension` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/models/cpl/cpl_tran_length` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/models/csw/csw_tran_ih` | Tolerance | pass | 15 | wave `V(nih0) nrms` 5.27e-5 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ioff` | KnownDiff | known-diff | 15 | wave `V(nioff0) nrms` 2.83e-1 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ion` | KnownDiff | known-diff | 15 | wave `V(nion2) nrms` 2.84e-1 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ipon` | Tolerance | pass | 9 | wave `V(nipon0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_it` | Tolerance | pass | 15 | wave `V(nit0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_roff` | Tolerance | pass | 15 | wave `V(nroff2) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ron` | Tolerance | pass | 15 | wave `V(nron0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/diode/diode_ac1` | KnownDiff | known-diff | 464 | wave `I(Drtt2) max` 1.00e0 (limit 5e-2) |
| `coverage/models/diode/diode_ac2` | KnownDiff | known-diff | 302 | wave `I(Rrvp2) max` 4.84e0 (limit 5e-2) |
| `coverage/models/diode/diode_ac3` | Tolerance | pass | 248 | wave `I(Drrs0) nrms` 3.11e-4 (limit 5e-3) |
| `coverage/models/diode/diode_dc1` | Tolerance | pass | 55 | wave `I(Dnbv2) nrms` 2.86e-5 (limit 5e-3) |
| `coverage/models/diode/diode_dc2` | Tolerance | pass | 55 | wave `I(Dikf0) nrms` 1.18e-4 (limit 5e-3) |
| `coverage/models/diode/diode_dc3` | Tolerance | pass | 25 | wave `I(Dvb2) nrms` 4.18e-5 (limit 5e-3) |
| `coverage/models/diode/diode_dc4` | Tolerance | pass | 55 | wave `I(Dvpk2) nrms` 2.32e-5 (limit 5e-3) |
| `coverage/models/diode/diode_dc5` | KnownDiff | known-diff | 51 | wave `I(Dipn2) max` 6.73e7 (limit 5e-2) |
| `coverage/models/diode/diode_noise_af` | Tolerance | pass | 55 | op `I(V1)` 1.62e-7 (limit 1e-3) |
| `coverage/models/diode/diode_noise_iparea` | Tolerance | pass | 55 | op `I(V1)` 2.19e-7 (limit 1e-3) |
| `coverage/models/diode/diode_noise_kf` | Tolerance | pass | 55 | op `I(V1)` 1.62e-7 (limit 1e-3) |
| `coverage/models/diode/diode_temp1` | Tolerance | pass | 163 | wave `run 1 I(Dtref2) nrms` 3.98e-5 (limit 5e-3) |
| `coverage/models/diode/diode_temp2` | Tolerance | pass | 55 | wave `run 1 I(Dtikf2) nrms` 5.82e-5 (limit 5e-3) |
| `coverage/models/diode/diode_temp3` | KnownDiff | known-diff | 97 | wave `run 1 I(Dtrelgobal2) max` 4.15e-1 (limit 5e-2) |
| `coverage/models/diode/diode_tran_cjo` | Tolerance | pass | 15 | wave `V(nbase) max` 3.23e-2 (limit 5e-2) |
| `coverage/models/diode/diode_tran_fc` | Tolerance | pass | 15 | wave `V(nbase) max` 2.07e-2 (limit 5e-2) |
| `coverage/models/diode/diode_tran_ipic` | Tolerance | pass | 15 | wave `V(nipic2) max` 2.05e-2 (limit 5e-2) |
| `coverage/models/diode/diode_tran_m` | Tolerance | pass | 15 | wave `V(nbase) max` 2.07e-2 (limit 5e-2) |
| `coverage/models/diode/diode_tran_tt` | KnownDiff | known-diff | 15 | wave `V(ntt1) max` 2.32e-1 (limit 5e-2) |
| `coverage/models/diode/diode_tran_vj` | Tolerance | pass | 15 | wave `V(nbase) max` 2.06e-2 (limit 5e-2) |
| `coverage/models/diode/diode_tran_vp` | KnownDiff | known-diff | 15 | wave `V(nvp2) max` 1.12e0 (limit 5e-2) |
| `coverage/models/diode2/diode2_dc1` | KnownDiff | known-diff | 55 | wave `I(Der2) max` 7.34e10 (limit 5e-2) |
| `coverage/models/diode2/diode2_dc2` | KnownDiff | known-diff | 13 | wave `I(V1) max` 1.00e0 (limit 5e-2) |
| `coverage/models/diode2/diode2_dc3` | KnownDiff | known-diff | 55 | wave `I(V1) max` 1.00e0 (limit 5e-2) |
| `coverage/models/diode2/diode2_noise_af` | KnownDiff | known-diff | 43 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/diode2/diode2_noise_kf` | KnownDiff | known-diff | 43 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/diode_ideal/diode_ideal_ac` | KnownDiff | known-diff | 356 | wave `I(Drcjo2) max` 9.99e8 (limit 5e-2) |
| `coverage/models/diode_ideal/diode_ideal_dc1` | Tolerance | pass | 55 | wave `I(Dilimit0) nrms` 2.40e-10 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_dc2` | KnownDiff | known-diff | 49 | wave `I(Dipn2) max` 5.99e11 (limit 5e-2) |
| `coverage/models/diode_ideal/diode_ideal_temp` | Tolerance | pass | 91 | wave `run 3 I(Dron2) nrms` 2.34e-15 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_tran_cjo` | KnownDiff | known-diff | 15 | wave `V(ncjo2) max` 1.24e0 (limit 5e-2) |
| `coverage/models/diode_ideal/diode_ideal_tran_tt` | KnownDiff | known-diff | 15 | wave `V(ntt2) max` 1.25e0 (limit 5e-2) |
| `coverage/models/ekv/ekv_ac` | KnownDiff | pass | 90 | op `I(Vdd)` 1.87e-4 (limit 1e-3) |
| `coverage/models/ekv/ekv_dc1` | KnownDiff | pass | 1061 | wave `run 2 Is(Mphi0) nrms` 1.03e-3 (limit 5e-3) |
| `coverage/models/ekv/ekv_dc2` | KnownDiff | pass | 341 | wave `run 2 Is(Mxj0) nrms` 4.19e-4 (limit 5e-3) |
| `coverage/models/ekv/ekv_dcauto1` | KnownDiff | known-diff | 3921 | wave `run 1 I(Vd) max` 4.36e0 (limit 5e-2) |
| `coverage/models/ekv/ekv_dcauto2` | KnownDiff | pass | 1137 | wave `run 2 Is(Mtnom1) nrms` 2.50e-4 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_ac` | KnownDiff | pass | 62 | wave `I(Vb) nrms` 1.79e-3 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dc` | KnownDiff | known-diff | 61 | wave `run 5 I(Vd) nrms` 7.60e-3 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto1` | KnownDiff | skipped | 0 | unsupported: Mconqs1: HiSIM_HV NQS model (CONQS=1) |
| `coverage/models/hisimhv/hisimhv_dcauto10` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 7.12e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto11` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.21e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto12` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 3.22e-11 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto13` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.18e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto14` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.12e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto15` | KnownDiff | pass | 49 | wave `run 4 I(Vd) nrms` 1.26e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto2` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.25e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto3` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 2.91e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto4` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.10e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto5` | KnownDiff | pass | 49 | wave `run 4 I(Vd) nrms` 1.24e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto6` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.13e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto7` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.26e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto8` | KnownDiff | pass | 49 | wave `run 1 I(Vd) nrms` 1.16e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto9` | KnownDiff | pass | 49 | wave `run 4 I(Vd) nrms` 1.24e-8 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc1` | Tolerance | pass | 300 | wave `run 2 Ic(Zarea0) nrms` 2.63e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc2` | KnownDiff | known-diff | 156 | wave `run 2 Ic(Ztau2) nrms` 7.25e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc3` | KnownDiff | known-diff | 300 | wave `run 1 Ic(Zwb0) max` 1.00e0 (limit 5e-2) |
| `coverage/models/igbt/igbt_dc4` | KnownDiff | known-diff | 132 | wave `run 6 Ic(Zipkp2) max` 1.32e0 (limit 5e-2) |
| `coverage/models/igbt/igbt_dc5` | Tolerance | pass | 156 | wave `run 6 Ic(Ziptau0) nrms` 1.72e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_noise_afn` | KnownDiff | known-diff | 42 | struct `op.raw vectors` inf (limit 0e0) |
| `coverage/models/igbt/igbt_noise_kf` | KnownDiff | known-diff | 42 | struct `op.raw vectors` inf (limit 0e0) |
| `coverage/models/igbt/igbt_noise_kfn` | KnownDiff | known-diff | 42 | struct `op.raw vectors` inf (limit 0e0) |
| `coverage/models/igbt/igbt_temp` | Tolerance | pass | 60 | wave `run 3 Ic(Ziptemp2) nrms` 2.05e-4 (limit 5e-3) |
| `coverage/models/igbt/igbt_tran_agd` | Tolerance | pass | 27 | wave `V(gagd0) max` 1.39e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_cgs` | Tolerance | pass | 27 | wave `V(gcgs2) max` 1.66e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_coxd` | Tolerance | pass | 27 | wave `V(gcoxd0) max` 1.53e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_tau` | Tolerance | pass | 27 | wave `V(gtau2) max` 1.21e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_wb` | Tolerance | pass | 27 | wave `V(gwb2) max` 1.69e-2 (limit 5e-2) |
| `coverage/models/jfet/jfet_ac` | Tolerance | pass | 389 | wave `Ig(Jbase) nrms` 1.91e-5 (limit 5e-3) |
| `coverage/models/jfet/jfet_dc1` | KnownDiff | known-diff | 1265 | wave `run 3 Ig(Jvk0) max` 9.99e-1 (limit 5e-2) |
| `coverage/models/jfet/jfet_dc2` | Tolerance | pass | 833 | wave `run 8 Is(Jrd0) nrms` 9.48e-4 (limit 5e-3) |
| `coverage/models/jfet/jfet_dc3` | KnownDiff | known-diff | 1169 | wave `run 1 Id(Jipm0) max` 9.99e-1 (limit 5e-2) |
| `coverage/models/jfet/jfet_noise_af` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_gdsnoi` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_kf` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_nlev` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_temp1` | KnownDiff | known-diff | 475 | wave `run 3 Ig(Jtabs0) max` 1.09e5 (limit 5e-2) |
| `coverage/models/jfet/jfet_temp2` | Tolerance | pass | 151 | wave `run 3 Ig(Jiptemp2) nrms` 3.56e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_tran_beta` | Tolerance | pass | 27 | wave `V(dbeta2) nrms` 1.11e-7 (limit 2e-2) |
| `coverage/models/ltra/ltra_tran_abs` | Tolerance | pass | 15 | wave `V(oabs0) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_c` | Tolerance | pass | 15 | wave `V(oc2) nrms` 1.86e-9 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_chopabs` | Tolerance | pass | 15 | wave `V(ochopabs0) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_choprel` | Tolerance | pass | 15 | wave `V(ochoprel0) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_compactabs` | Tolerance | pass | 15 | wave `V(ocompactabs2) nrms` 4.61e-5 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_compactrel` | Tolerance | pass | 15 | wave `V(obase) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_fullcontrol` | Tolerance | pass | 9 | wave `V(ofullcontrol0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_halfcontrol` | Tolerance | pass | 9 | wave `V(ohalfcontrol0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipi1` | Tolerance | pass | 15 | wave `V(oipi10) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipi2` | Tolerance | pass | 15 | wave `V(oipi20) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipv1` | Tolerance | pass | 15 | wave `V(oipv10) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipv2` | Tolerance | pass | 15 | wave `V(oipv20) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_l` | Tolerance | pass | 15 | wave `V(ol2) nrms` 2.90e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_len` | KnownDiff | known-diff | 15 | wave `V(olen0) max` 2.46e-1 (limit 5e-2) |
| `coverage/models/ltra/ltra_tran_lininterp` | Tolerance | pass | 9 | wave `V(olininterp0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_mixedinterp` | Tolerance | pass | 9 | wave `V(omixedinterp0) nrms` 7.58e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_nl` | Tolerance | pass | 15 | wave `V(onl0) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_nocontrol` | Tolerance | pass | 9 | wave `V(onocontrol0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_noprint` | Tolerance | pass | 9 | wave `V(onoprint0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_nosteplimit` | Tolerance | pass | 9 | wave `V(onosteplimit0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_print` | Tolerance | pass | 9 | wave `V(oprint0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_quadinterp` | Tolerance | pass | 9 | wave `V(oquadinterp0) nrms` 7.58e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_r` | Tolerance | pass | 15 | wave `V(or2) nrms` 2.64e-6 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_rel` | Tolerance | pass | 15 | wave `V(orel0) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ronly` | KnownDiff | known-diff | 9 | wave `V(obase) max` 2.07e5 (limit 5e-2) |
| `coverage/models/ltra/ltra_tran_steplimit` | Tolerance | pass | 9 | wave `V(osteplimit0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_truncdontcut` | Tolerance | pass | 9 | wave `V(otruncdontcut0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_truncnr` | Tolerance | pass | 9 | wave `V(otruncnr0) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_ac` | Tolerance | pass | 254 | wave `V(vdd) nrms` 3.28e-3 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_dc1` | KnownDiff | known-diff | 1265 | wave `run 8 Is(Zrd0) max` 1.42e0 (limit 5e-2) |
| `coverage/models/mesfet/mesfet_dc2` | Tolerance | pass | 257 | wave `run 8 Ig(Zis0) nrms` 7.14e-5 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_dc3` | KnownDiff | known-diff | 737 | wave `run 1 Ig(Zipm0) max` 9.98e-1 (limit 5e-2) |
| `coverage/models/mesfet/mesfet_noise_af` | Tolerance | pass | 65 | wave `run 3 v(Z1.rs) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_noise_kf` | Tolerance | pass | 65 | wave `run 3 v(Z1.rs) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_tran_beta` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.84e-6 (limit 2e-2) |
| `coverage/models/mesfet/mesfet_tran_cgs` | KnownDiff | known-diff | 27 | wave `V(gcgs2) max` 9.25e-2 (limit 5e-2) |
| `coverage/models/mextram/mextram_ac` | KnownDiff | pass | 248 | wave `I(Rctaub2) nrms` 8.32e-5 (limit 5e-3) |
| `coverage/models/mextram/mextram_dc1` | KnownDiff | pass | 625 | wave `run 1 Ie(Qbf0) nrms` 5.62e-8 (limit 5e-3) |
| `coverage/models/mextram/mextram_dc2` | KnownDiff | known-diff | 337 | wave `run 1 Ib(Qexmod2) max` 5.56e-1 (limit 5e-2) |
| `coverage/models/mextram/mextram_dcauto1` | KnownDiff | **error** | 0 | operating point: failed to converge (direct Newton, gmin stepping, source stepping and pseudo-transient all failed) |
| `coverage/models/mextram/mextram_dcauto2` | KnownDiff | pass | 1777 | wave `run 2 Ic(Qvdc2) nrms` 8.42e-6 (limit 5e-3) |
| `coverage/models/mextram/mextram_temp` | KnownDiff | pass | 265 | wave `run 3 Ib(Qtref2) nrms` 8.71e-9 (limit 5e-3) |
| `coverage/models/mos1/mos1_ac1` | Tolerance | pass | 470 | wave `V(vdd) nrms` 3.84e-4 (limit 5e-3) |
| `coverage/models/mos1/mos1_ac2` | KnownDiff | known-diff | 308 | wave `Ib(Mtt2) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos1/mos1_dc1` | Tolerance | pass | 1273 | wave `run 2 Is(Mu02) nrms` 2.06e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc2` | Tolerance | pass | 697 | wave `run 4 Is(Mnsub2) nrms` 3.49e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc3` | Tolerance | pass | 1273 | wave `run 5 Is(Mrd2) nrms` 2.65e-4 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc4` | Tolerance | pass | 985 | wave `run 6 I(Vg) nrms` 4.34e-6 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc5` | Tolerance | pass | 1273 | wave `run 4 I(Vd) nrms` 6.24e-16 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc6` | Tolerance | pass | 1129 | wave `run 2 I(Vd) nrms` 1.18e-15 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc7` | KnownDiff | known-diff | 1177 | wave `run 1 Is(Mipm0) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos1/mos1_dc8` | Tolerance | pass | 841 | wave `run 2 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/mos1/mos1_noise_af` | KnownDiff | known-diff | 80 | wave `run 3 v(M1.fid) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos1/mos1_noise_gdsnoi` | KnownDiff | known-diff | 80 | wave `run 3 v(M1.fid) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos1/mos1_noise_kf` | KnownDiff | known-diff | 80 | wave `run 3 v(M1.fid) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos1/mos1_noise_nlev` | KnownDiff | known-diff | 80 | wave `run 3 v(M1.fid) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos1/mos1_temp1` | KnownDiff | known-diff | 637 | wave `run 3 Ib(Mtabs0) max` 3.78e2 (limit 5e-2) |
| `coverage/models/mos1/mos1_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkp2) nrms` 6.49e-7 (limit 5e-3) |
| `coverage/models/mos1/mos1_tran_cbd` | Tolerance | pass | 27 | wave `V(dbase) nrms` 1.18e-4 (limit 2e-2) |
| `coverage/models/mos1/mos1_tran_cgdo` | Tolerance | pass | 27 | wave `V(gcgdo2) max` 5.10e-5 (limit 5e-2) |
| `coverage/models/mos1/mos1_tran_cgso` | Tolerance | pass | 27 | wave `V(dcgso2) nrms` 7.83e-6 (limit 2e-2) |
| `coverage/models/mos1/mos1_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 2.38e-1 (limit 2e-2) |
| `coverage/models/mos2/mos2_ac1` | Tolerance | pass | 470 | wave `V(vdd) nrms` 2.69e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_ac2` | Tolerance | pass | 362 | wave `V(vdd) nrms` 2.69e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc1` | KnownDiff | known-diff | 1273 | wave `run 6 Is(Mlambda2) max` 1.67e-1 (limit 5e-2) |
| `coverage/models/mos2/mos2_dc10` | Tolerance | pass | 841 | wave `run 2 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc2` | KnownDiff | known-diff | 697 | wave `run 6 Is(Mnsub0) max` 2.76e-1 (limit 5e-2) |
| `coverage/models/mos2/mos2_dc3` | Tolerance | pass | 1273 | wave `run 6 Is(Mvmax0) nrms` 1.69e-3 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc4` | Tolerance | pass | 553 | wave `run 3 I(Vd) nrms` 1.62e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc5` | Tolerance | pass | 1273 | wave `run 5 Is(Mrd2) nrms` 2.65e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc6` | Tolerance | pass | 985 | wave `run 6 I(Vg) nrms` 4.34e-6 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc7` | Tolerance | pass | 1273 | wave `run 2 I(Vd) nrms` 9.14e-16 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc8` | Tolerance | pass | 985 | wave `run 2 I(Vd) nrms` 1.03e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc9` | KnownDiff | known-diff | 1177 | wave `run 1 Is(Mipm0) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos2/mos2_noise_af` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_gdsnoi` | Tolerance | pass | 80 | wave `run 2 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_kf` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_nlev` | KnownDiff | known-diff | 80 | wave `run 2 v(M1.fid) max` 2.16e0 (limit 5e-2) |
| `coverage/models/mos2/mos2_temp1` | KnownDiff | known-diff | 637 | wave `run 3 Ib(Mtmeasured0) max` 9.42e1 (limit 5e-2) |
| `coverage/models/mos2/mos2_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkp2) nrms` 6.49e-7 (limit 5e-3) |
| `coverage/models/mos2/mos2_tran_cgdo` | KnownDiff | known-diff | 27 | wave `V(dbase) nrms` 3.95e-2 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_cgso` | KnownDiff | known-diff | 27 | wave `V(dbase) nrms` 2.75e-2 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 1.03e-1 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_xqc` | Tolerance | pass | 27 | wave `V(dxqc2) nrms` 2.76e-4 (limit 2e-2) |
| `coverage/models/mos3/mos3_ac1` | Tolerance | pass | 470 | wave `V(vdd) nrms` 2.69e-4 (limit 5e-3) |
| `coverage/models/mos3/mos3_ac2` | Tolerance | pass | 362 | wave `V(vdd) nrms` 2.69e-4 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc1` | Tolerance | pass | 1273 | wave `run 6 Is(Mnsub2) nrms` 1.04e-7 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc10` | Tolerance | pass | 841 | wave `run 2 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc2` | Tolerance | pass | 697 | wave `run 3 Is(Mtpg2) nrms` 7.13e-9 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc3` | Tolerance | pass | 1273 | wave `run 1 Is(Mnfs2) nrms` 6.15e-7 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc4` | Tolerance | pass | 697 | wave `run 2 I(Vd) nrms` 1.36e-15 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc5` | Tolerance | pass | 1273 | wave `run 5 Is(Mrd2) nrms` 2.65e-4 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc6` | Tolerance | pass | 985 | wave `run 6 I(Vg) nrms` 4.34e-6 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc7` | Tolerance | pass | 1273 | wave `run 2 I(Vd) nrms` 9.14e-16 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc8` | Tolerance | pass | 841 | wave `run 2 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/mos3/mos3_dc9` | KnownDiff | known-diff | 1177 | wave `run 1 Is(Mipm0) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos3/mos3_noise_af` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos3/mos3_noise_gdsnoi` | KnownDiff | known-diff | 80 | wave `run 3 v(M1.sid) max` 1.00e0 (limit 5e-2) |
| `coverage/models/mos3/mos3_noise_kf` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos3/mos3_noise_nlev` | KnownDiff | known-diff | 80 | wave `run 2 v(M1.fid) max` 2.16e0 (limit 5e-2) |
| `coverage/models/mos3/mos3_temp1` | KnownDiff | known-diff | 637 | wave `run 3 Ib(Mtabs0) max` 3.78e2 (limit 5e-2) |
| `coverage/models/mos3/mos3_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkp2) nrms` 6.49e-7 (limit 5e-3) |
| `coverage/models/mos3/mos3_tran_cgdo` | KnownDiff | known-diff | 27 | wave `V(dbase) nrms` 3.95e-2 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_cgso` | KnownDiff | known-diff | 27 | wave `V(dbase) nrms` 2.75e-2 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_theta` | Tolerance | pass | 27 | wave `V(dtheta1) nrms` 1.52e-3 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 1.03e-1 (limit 2e-2) |
| `coverage/models/mos6/mos6_ac1` | Tolerance | pass | 270 | op `I(Vb)` 1.45e-9 (limit 1e-3) |
| `coverage/models/mos6/mos6_ac2` | Tolerance | pass | 150 | op `I(Vb)` 7.86e-10 (limit 1e-3) |
| `coverage/models/mos6/mos6_dc1` | Tolerance | pass | 1273 | wave `run 6 Ib(Mvto2) nrms` 3.91e-8 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc2` | Tolerance | pass | 553 | wave `run 6 Ib(Msigma2) nrms` 3.91e-8 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc3` | Tolerance | pass | 1273 | wave `run 6 Ib(Muo2) nrms` 3.91e-8 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc4` | Tolerance | pass | 697 | wave `run 3 Is(Mrs2) nrms` 1.89e-4 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc5` | Tolerance | pass | 1273 | wave `run 5 Is(Mrsh2) nrms` 1.64e-5 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc6` | Tolerance | pass | 697 | wave `run 6 Ib(Mron2) nrms` 3.91e-8 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc7` | Tolerance | pass | 1177 | wave `run 4 Is(Mipnrd2) nrms` 1.15e-4 (limit 5e-3) |
| `coverage/models/mos6/mos6_dc8` | Tolerance | pass | 409 | wave `run 6 Ib(Mipicvgs2) nrms` 3.91e-8 (limit 5e-3) |
| `coverage/models/mos6/mos6_temp1` | KnownDiff | known-diff | 637 | wave `run 3 Ib(Mtabs0) nrms` 1.38e5 (limit 5e-3) |
| `coverage/models/mos6/mos6_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkc2) nrms` 7.08e-7 (limit 5e-3) |
| `coverage/models/mos6/mos6_tran_cgdo` | Tolerance | pass | 27 | wave `V(gcgdo1) max` 1.44e-4 (limit 5e-2) |
| `coverage/models/mos6/mos6_tran_cgso` | Tolerance | pass | 27 | wave `V(dcgso2) nrms` 5.35e-6 (limit 2e-2) |
| `coverage/models/mos6/mos6_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 1.93e-1 (limit 2e-2) |
| `coverage/models/res/res_noise_af` | KnownDiff | known-diff | 39 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_noise_ef` | KnownDiff | known-diff | 39 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_noise_ipnoise` | KnownDiff | known-diff | 27 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_noise_kf` | KnownDiff | known-diff | 39 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_noise_lf` | KnownDiff | known-diff | 39 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_noise_noise` | KnownDiff | known-diff | 27 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_noise_wf` | KnownDiff | known-diff | 39 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/res/res_temp1` | Tolerance | pass | 163 | wave `run 3 I(Rtc20) nrms` 2.17e-15 (limit 5e-3) |
| `coverage/models/res/res_temp2` | Tolerance | pass | 91 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/res/res_temp3` | KnownDiff | known-diff | 163 | wave `run 3 I(Riptc20) max` 9.60e-1 (limit 5e-2) |
| `coverage/models/res/res_temp4` | KnownDiff | known-diff | 55 | wave `run 3 I(Ripmfactor2) max` 6.67e-1 (limit 5e-2) |
| `coverage/models/res/res_temp5` | Tolerance | pass | 163 | wave `run 3 I(Rkf2) nrms` 1.71e-16 (limit 5e-3) |
| `coverage/models/res/res_temp6` | Tolerance | pass | 91 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/res/res_temp7` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/models/resgeo/resgeo_geo1` | Tolerance | pass | 28 | op `I(Rdlr2)` 6.94e-16 (limit 1e-3) |
| `coverage/models/resgeo/resgeo_geo2` | Tolerance | pass | 10 | op `I(Ripw2)` 1.73e-16 (limit 1e-3) |
| `coverage/models/rmodel/rmodel_temp` | Tolerance | pass | 73 | wave `run 3 I(Rtnom2) nrms` 1.71e-16 (limit 5e-3) |
| `coverage/models/sw/sw_dc` | KnownDiff | known-diff | 123 | wave `V(nron0) max` 1.00e0 (limit 5e-2) |
| `coverage/models/sw/sw_tran_ilimit` | Tolerance | pass | 15 | wave `V(nilimit2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ipon` | Tolerance | pass | 9 | wave `V(nipon0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_level` | Tolerance | pass | 15 | wave `V(nlevel2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_lser` | KnownDiff | known-diff | 15 | wave `V(nlser2) nrms` 5.40e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_roff` | Tolerance | pass | 15 | wave `V(nroff2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ron` | Tolerance | pass | 15 | wave `V(nron0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ttol` | Tolerance | pass | 15 | wave `V(nttol2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vh` | KnownDiff | known-diff | 15 | wave `V(nvh2) nrms` 2.22e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_voff` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_von` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vser` | Tolerance | pass | 15 | wave `V(nvser1) nrms` 1.97e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vt` | Tolerance | pass | 15 | wave `V(nvt0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vtol` | Tolerance | pass | 15 | wave `V(nvtol2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_epsilon` | KnownDiff | known-diff | 15 | wave `V(nepsilon2) nrms` 7.02e-1 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ilimit` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ipmtol` | Tolerance | pass | 15 | wave `V(nipmtol1) nrms` 5.47e-5 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_level` | Tolerance | pass | 15 | wave `V(nlevel1) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_roff` | Tolerance | pass | 15 | wave `V(nroff2) nrms` 1.23e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ron` | Tolerance | pass | 15 | wave `V(nron0) nrms` 1.40e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vh` | Tolerance | pass | 15 | wave `V(nvh2) nrms` 1.86e-10 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vser` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vt` | Tolerance | pass | 15 | wave `V(nvt0) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/txl/txl_tran_c` | Tolerance | pass | 15 | wave `V(oc0) nrms` 4.98e-4 (limit 5e-3) |
| `coverage/models/txl/txl_tran_g` | Tolerance | pass | 15 | wave `V(og2) nrms` 8.30e-4 (limit 5e-3) |
| `coverage/models/txl/txl_tran_iplength` | Tolerance | pass | 15 | wave `V(oiplength0) nrms` 4.90e-4 (limit 5e-3) |
| `coverage/models/txl/txl_tran_l` | Tolerance | pass | 15 | wave `V(ol2) nrms` 4.71e-4 (limit 5e-3) |
| `coverage/models/txl/txl_tran_len` | Tolerance | pass | 15 | wave `V(obase) nrms` 4.88e-4 (limit 5e-3) |
| `coverage/models/txl/txl_tran_length` | Tolerance | pass | 15 | wave `V(olength1) nrms` 4.88e-4 (limit 5e-3) |
| `coverage/models/txl/txl_tran_r` | Tolerance | pass | 15 | wave `V(or0) nrms` 9.06e-4 (limit 5e-3) |
| `coverage/models/types/mesfet_vds0` | Tolerance | pass | 29 | wave `run 2 I(Vg) nrms` 4.85e-7 (limit 5e-3) |
| `coverage/models/types/types_bjt` | Tolerance | pass | 181 | wave `run 3 Ie(Q2) nrms` 5.31e-8 (limit 5e-3) |
| `coverage/models/types/types_bjt_lateral` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/models/types/types_bsim` | Tolerance | pass | 561 | wave `run 1 I(Vd) nrms` 6.88e-16 (limit 5e-3) |
| `coverage/models/types/types_diode` | Tolerance | pass | 9 | wave `I(D2) nrms` 1.83e-5 (limit 5e-3) |
| `coverage/models/types/types_igbt` | KnownDiff | known-diff | 195 | struct `raw vectors` inf (limit 0e0) |
| `coverage/models/types/types_jfet_mesfet` | KnownDiff | known-diff | 225 | wave `run 4 Is(Z1) max` 7.49e-1 (limit 5e-2) |
| `coverage/models/types/types_mos` | Tolerance | pass | 481 | wave `run 1 Id(MP6) nrms` 3.17e-7 (limit 5e-3) |
| `coverage/models/types/types_switch` | KnownDiff | known-diff | 69 | wave `I(W5) nrms` 3.00e-1 (limit 2e-2) |
| `coverage/models/types/types_vdmos` | KnownDiff | known-diff | 291 | wave `run 1 Is(MV6) max` 3.17e13 (limit 5e-2) |
| `coverage/models/types/types_vdmos_np` | KnownDiff | skipped | 0 | elaboration: netlist errors |
| `coverage/models/urc/urc_ac` | Tolerance | pass | 1199 | wave `I(Uipn2#rlo2) nrms` 4.40e-9 (limit 5e-3) |
| `coverage/models/urc/urc_tran_cperl` | Tolerance | pass | 15 | struct `run 1 time span` 2.25e-14 (limit 1e-3) |
| `coverage/models/urc/urc_tran_ipn` | Tolerance | pass | 15 | wave `V(oipn2) nrms` 2.94e-13 (limit 5e-3) |
| `coverage/models/urc/urc_tran_k` | Tolerance | pass | 15 | struct `run 1 time span` 2.25e-14 (limit 1e-3) |
| `coverage/models/urc/urc_tran_rperl` | Tolerance | pass | 15 | struct `run 1 time span` 2.25e-14 (limit 1e-3) |
| `coverage/models/vbic/vbic_ac1` | Tolerance | pass | 464 | wave `Is(Qbase) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac2` | Tolerance | pass | 248 | wave `Is(Qbase) nrms` 8.96e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac3` | Tolerance | pass | 464 | wave `Is(Qcbeo2) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac4` | Tolerance | pass | 248 | wave `Is(Qtr0) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac5` | KnownDiff | known-diff | 248 | wave `Ib(Qiparea2) max` 9.00e0 (limit 5e-2) |
| `coverage/models/vbic/vbic_dc1` | KnownDiff | known-diff | 625 | wave `run 3 Ic(Qis2) nrms` 6.71e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc10` | Tolerance | pass | 193 | wave `run 2 Ib(Qbase) nrms` 1.33e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc2` | Tolerance | pass | 409 | wave `run 1 Ie(Qnci2) nrms` 3.75e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc3` | Tolerance | pass | 625 | wave `run 2 Ib(Qrcx0) nrms` 1.88e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc4` | Tolerance | pass | 193 | wave `run 2 Ib(Qbase) nrms` 1.33e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc5` | Tolerance | pass | 625 | wave `run 2 Is(Qwsp1) nrms` 1.35e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc6` | KnownDiff | known-diff | 337 | wave `run 3 Ic(Qvo0) max` 7.99e-1 (limit 5e-2) |
| `coverage/models/vbic/vbic_dc7` | Tolerance | pass | 625 | wave `run 2 Ib(Qebbe2) nrms` 1.36e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc8` | Tolerance | pass | 409 | wave `run 2 Ib(Qlevel0) nrms` 1.33e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc9` | Tolerance | pass | 361 | wave `run 2 Ib(Qiparea0) nrms` 1.34e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_noise_afn` | Tolerance | pass | 128 | wave `run 3 v(Q1.rs) nrms` 4.07e-8 (limit 5e-3) |
| `coverage/models/vbic/vbic_noise_bfn` | Tolerance | pass | 128 | wave `run 3 v(Q1.rs) nrms` 4.07e-8 (limit 5e-3) |
| `coverage/models/vbic/vbic_noise_kfn` | Tolerance | pass | 128 | wave `run 3 v(Q1.rs) nrms` 4.07e-8 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp1` | Tolerance | pass | 625 | wave `run 3 Ib(Qeane2) nrms` 8.35e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp2` | Tolerance | pass | 337 | wave `run 3 Ib(Qxis0) nrms` 1.99e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp3` | Tolerance | pass | 625 | wave `run 1 Ib(Qxrbi2) nrms` 1.31e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp4` | KnownDiff | known-diff | 337 | wave `run 1 Ic(Qxvo2) max` 2.87e-1 (limit 5e-2) |
| `coverage/models/vbic/vbic_temp5` | Tolerance | pass | 625 | wave `run 2 Ib(Qdtemp0) nrms` 5.68e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp6` | Tolerance | pass | 121 | wave `run 1 Ib(Qiptemp0) nrms` 4.28e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_tran_cjc` | Tolerance | pass | 27 | wave `V(bcjc1) max` 6.75e-4 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_cje` | Tolerance | pass | 27 | wave `V(bcje0) max` 1.38e-3 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_qtf` | Tolerance | pass | 27 | wave `V(bqtf1) max` 6.86e-3 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_rth` | Tolerance | pass | 27 | wave `V(brth1) max` 9.84e-4 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_td` | Tolerance | pass | 27 | wave `V(btd0) max` 1.24e-2 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_tf` | Tolerance | pass | 27 | wave `V(btf1) max` 1.52e-2 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_tr` | Tolerance | pass | 27 | wave `V(btr2) max` 1.04e-2 (limit 5e-2) |
| `coverage/models/vdmos/vdmos_ac1` | KnownDiff | known-diff | 389 | op `Ig(Mcgdmax2)` 9.09e-1 (limit 1e-3) |
| `coverage/models/vdmos/vdmos_ac2` | KnownDiff | known-diff | 209 | wave `Is(Mipm0) max` 9.44e-1 (limit 5e-2) |
| `coverage/models/vdmos/vdmos_dc1` | Tolerance | pass | 791 | wave `run 3 Is(Mkp2) nrms` 1.04e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc2` | Tolerance | pass | 431 | wave `run 3 Is(Mrs2) nrms` 1.70e-4 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc3` | Tolerance | pass | 791 | wave `run 3 Is(Mrds0) nrms` 6.84e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc4` | KnownDiff | known-diff | 431 | wave `run 1 Is(Ml0) max` 1.00e6 (limit 5e-2) |
| `coverage/models/vdmos/vdmos_dc5` | Tolerance | pass | 791 | wave `run 5 Is(Mwmax2) nrms` 2.60e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc6` | KnownDiff | known-diff | 461 | wave `run 1 Is(Mipl0) max` 9.90e1 (limit 5e-2) |
| `coverage/models/vdmos/vdmos_dc7` | Tolerance | pass | 251 | wave `run 5 Is(Mipicvgs2) nrms` 2.60e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_noise_af` | Tolerance | pass | 77 | wave `run 3 v(M1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_noise_gdsnoi` | Tolerance | pass | 77 | wave `run 3 v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_noise_kf` | Tolerance | pass | 77 | wave `run 3 v(M1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_noise_nlev` | Tolerance | pass | 77 | wave `run 3 v(M1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_temp1` | KnownDiff | known-diff | 475 | wave `run 2 I(Vg) nrms` 6.02e-3 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_temp2` | Tolerance | pass | 259 | wave `run 1 Is(Mtrb21) nrms` 1.37e-7 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_temp3` | Tolerance | pass | 313 | wave `run 1 Is(Mtnom2) nrms` 2.83e-7 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_tran_cgdmax` | Tolerance | pass | 27 | wave `V(gcgdmax0) max` 3.29e-2 (limit 5e-2) |
| `coverage/models/vdmos/vdmos_tran_cgs` | Tolerance | pass | 27 | wave `V(dbase) nrms` 1.09e-2 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_cjo` | Tolerance | pass | 27 | wave `V(dbase) nrms` 3.27e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_rg` | Tolerance | pass | 27 | wave `V(drg2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c1` | Tolerance | pass | 27 | wave `V(dc12) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c2` | Tolerance | pass | 27 | wave `V(dc22) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c3` | Tolerance | pass | 27 | wave `V(dc32) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c4` | Tolerance | pass | 27 | wave `V(dc42) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c5` | Tolerance | pass | 27 | wave `V(dc52) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c6` | Tolerance | pass | 27 | wave `V(dc62) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_cheatsink` | Tolerance | pass | 27 | wave `V(dcheatsink2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_iexponent` | Tolerance | pass | 27 | wave `V(diexponent2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_imult` | Tolerance | pass | 27 | wave `V(dimult2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_iprthetaja` | Tolerance | pass | 27 | wave `V(diprthetaja2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_iptambient` | Tolerance | pass | 27 | wave `V(diptambient2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r1` | Tolerance | pass | 27 | wave `V(dr12) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r2` | Tolerance | pass | 27 | wave `V(dr22) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r3` | Tolerance | pass | 27 | wave `V(dr32) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r4` | Tolerance | pass | 27 | wave `V(dr42) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r5` | Tolerance | pass | 27 | wave `V(dr52) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r6` | Tolerance | pass | 27 | wave `V(dr62) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_rthetaja` | Tolerance | pass | 27 | wave `V(drthetaja2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_tambient` | Tolerance | pass | 27 | wave `V(dtambient2) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_tt` | Tolerance | pass | 27 | wave `V(dtt2) nrms` 6.63e-3 (limit 2e-2) |
| `devices/bjt_ce` | Tolerance | pass | 14 | op `Ib(Q1)` 3.18e-8 (limit 1e-3) |
| `devices/buck_ideal` | Tolerance | pass | 17 | wave `V(sw) nrms` 7.15e-3 (limit 1e-2) |
| `devices/cap_parallel_xn` | Tolerance | pass | 59 | wave `I(R5) max` 1.39e-8 (limit 5e-2) |
| `devices/cmos_inverter` | Tolerance | pass | 28 | wave `Is(M2) max` 1.38e-3 (limit 5e-2) |
| `devices/ind_hysteretic` | Tolerance | pass | 15 | wave `V(a) max` 9.23e-4 (limit 5e-2) |
| `devices/model_name_two_types` | Tolerance | pass | 14 | op `I(R2)` 1.38e-7 (limit 1e-3) |
| `devices/rectifier` | Tolerance | pass | 23 | wave `I(C1) max` 5.46e-4 (limit 5e-2) |
| `diode/breakdown_dc` | Tolerance | pass | 67 | wave `run 1 I(R3) max` 2.81e-5 (limit 5e-2) |
| `diode/extras_tran` | KnownDiff | known-diff | 18 | wave `V(a) max` 7.99e-1 (limit 5e-2) |
| `diode/recomb_ikf_dc` | Tolerance | pass | 31 | wave `run 1 I(D1) nrms` 2.70e-6 (limit 5e-3) |
| `diode/sidewall_ac` | Tolerance | pass | 32 | wave `V(b) nrms` 1.15e-5 (limit 5e-3) |
| `diode/sidewall_dc` | Tolerance | pass | 25 | wave `run 1 I(D3) nrms` 2.11e-6 (limit 5e-3) |
| `ekv/ac_bulk` | Tolerance | pass | 530 | op `I(Vs4)` 2.93e-4 (limit 1e-3) |
| `ekv/ac_clm` | KnownDiff | known-diff | 530 | wave `run 2 I(Vd5) max` 5.58e-1 (limit 5e-2) |
| `ekv/ac_drain` | Tolerance | pass | 530 | op `I(Vs4)` 2.93e-4 (limit 1e-3) |
| `ekv/ac_gate` | Tolerance | pass | 530 | op `I(Vs4)` 2.93e-4 (limit 1e-3) |
| `ekv/dc_iv` | Tolerance | pass | 761 | wave `run 3 Is(M1) nrms` 7.19e-5 (limit 5e-3) |
| `ekv/dc_misc` | Tolerance | pass | 181 | wave `run 3 I(Vd2) nrms` 6.30e-5 (limit 5e-3) |
| `ekv/noise` | Tolerance | pass | 52 | wave `gain nrms` 1.87e-3 (limit 5e-3) |
| `ekv/tran` | Tolerance | pass | 51 | wave `Is(M2) nrms` 6.90e-4 (limit 5e-3) |
| `fra/fra_buck` | Tolerance | pass | 73 | meas `GainMargin_1` 1.14e-1 (limit 1e-1) |
| `fra/fra_loop` | Tolerance | pass | 36 | fra `fra_loop.fra_1.raw gain_1 (first group)` 6.49e-2 (limit 1e-1) |
| `fra/fra_margin` | Tolerance | pass | 33 | wave `V(a) nrms` 2.42e-2 (limit 5e-2) |
| `fra/fra_multitone` | Tolerance | pass | 34 | wave `I(C1) max` 3.72e-1 (limit 4e-1) |
| `fra/fra_tstop` | Tolerance | pass | 25 | fra `fra_tstop.fra_1.raw gain_1 (first group)` 6.51e-2 (limit 1e-1) |
| `fra/fra_two` | Tolerance | pass | 62 | wave `V(a) nrms` 4.04e-2 (limit 5e-2) |
| `fra/fra_zm` | Tolerance | pass | 23 | wave `I(@1) nrms` 4.53e-3 (limit 5e-3) |
| `hisimhv/ac` | Tolerance | pass | 52 | wave `run 2 I(Vb) nrms` 4.70e-4 (limit 5e-3) |
| `hisimhv/ac_drain` | Tolerance | pass | 42 | wave `run 2 I(Vd2) nrms` 1.53e-4 (limit 5e-3) |
| `hisimhv/dc_iv` | Tolerance | pass | 241 | wave `run 6 I(Vd) nrms` 9.07e-8 (limit 5e-3) |
| `hisimhv/dc_temp` | Tolerance | pass | 73 | wave `run 3 I(Vd) nrms` 1.54e-7 (limit 5e-3) |
| `hisimhv/noise` | Tolerance | pass | 48 | wave `v(M2.rd) nrms` 3.33e-4 (limit 5e-3) |
| `hisimhv/tran` | Tolerance | pass | 42 | wave `I(Vin2) max` 1.73e-1 (limit 2e-1) |
| `ic/ic_diff_op` | Tolerance | pass | 33 | op `run 1 I(R2)` 4.33e-15 (limit 1e-3) |
| `ic/ic_hold_ac` | Tolerance | pass | 13 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `ic/ic_hold_op` | Tolerance | pass | 19 | op `run 2 I(V1)` 1.85e-16 (limit 1e-3) |
| `ic/ic_hold_tran` | Tolerance | pass | 18 | wave `I(R2) max` 7.99e-10 (limit 5e-2) |
| `ic/ic_mixed_tran` | Tolerance | pass | 39 | op `V(b)` 2.25e-10 (limit 1e-3) |
| `ic/ic_op` | Tolerance | pass | 23 | wave `I(C1) max` 5.30e-8 (limit 5e-2) |
| `ic/nodeset_latch` | Tolerance | pass | 19 | op `V(c1)` 6.01e-8 (limit 1e-3) |
| `ic/uic_discharge` | Tolerance | pass | 17 | wave `I(R1) max` 5.60e-8 (limit 5e-2) |
| `igbt/ac_on` | Tolerance | pass | 14 | op `Ic(Z1)` 4.33e-4 (limit 1e-3) |
| `igbt/dc_default` | Tolerance | pass | 20 | wave `run 1 Ic(Z1) max` 1.62e-2 (limit 5e-2) |
| `igbt/dc_params` | Tolerance | pass | 16 | wave `run 2 Ic(Z1) nrms` 7.22e-5 (limit 5e-3) |
| `igbt/pigbt_area` | Tolerance | pass | 12 | wave `run 1 Ic(Z1) nrms` 1.77e-5 (limit 5e-3) |
| `igbt/temp` | Tolerance | pass | 18 | wave `run 1 Ic(Z1) max` 7.91e-4 (limit 5e-2) |
| `igbt/tran_inductive` | Tolerance | pass | 13 | edge `Ic(Z1)` 6.44e-5 (limit 1e-4) |
| `igbt/tran_resistive` | Tolerance | pass | 13 | wave `Ic(Z1) max` 3.97e-2 (limit 5e-2) |
| `jfet/caps_temp_ac` | Tolerance | pass | 107 | wave `run 1 V(d2) nrms` 2.98e-4 (limit 5e-3) |
| `jfet/diffpair_tran` | Tolerance | pass | 78 | wave `Ig(J3) max` 1.30e-5 (limit 5e-2) |
| `jfet/ionization_dc` | Tolerance | pass | 35 | wave `Is(J2) nrms` 3.12e-9 (limit 5e-3) |
| `jfet/noise_nlev` | Tolerance | pass | 81 | wave `v(J1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `jfet/temp_dc` | Tolerance | pass | 91 | wave `run 1 Is(J1) nrms` 1.21e-6 (limit 5e-3) |
| `kicad/import_amp_design` | Tolerance | pass | 17 | op `I(Vsup1)` 2.27e-5 (limit 1e-3) |
| `kicad/import_ldo_design` | Tolerance | pass | 20 | op `I(xdut:R3)` 6.30e-8 (limit 1e-3) |
| `library/1N4001` | Tolerance | **FAIL** | 30 | meas `trr` 8.72e-3 (limit 1e-3) |
| `library/1N4002` | Tolerance | **FAIL** | 30 | meas `trr` 8.72e-3 (limit 1e-3) |
| `library/1N4003` | Tolerance | **FAIL** | 30 | meas `trr` 8.72e-3 (limit 1e-3) |
| `library/1N4004` | Tolerance | **FAIL** | 30 | meas `trr` 8.72e-3 (limit 1e-3) |
| `library/1N4005` | Tolerance | **FAIL** | 30 | meas `trr` 8.71e-3 (limit 1e-3) |
| `library/1N4006` | Tolerance | **FAIL** | 30 | meas `trr` 8.71e-3 (limit 1e-3) |
| `library/1N4007` | Tolerance | **FAIL** | 30 | meas `trr` 5.95e-3 (limit 1e-3) |
| `library/1N4148` | Tolerance | **FAIL** | 30 | meas `trr` 1.40e-2 (limit 1e-3) |
| `library/1N4728A` | Tolerance | pass | 29 | meas `ir` 5.71e-7 (limit 1e-3) |
| `library/1N4729A` | Tolerance | pass | 29 | meas `ir` 7.28e-7 (limit 1e-3) |
| `library/1N4730A` | Tolerance | pass | 29 | meas `ir` 5.95e-7 (limit 1e-3) |
| `library/1N4731A` | Tolerance | pass | 29 | meas `ir` 3.63e-6 (limit 1e-3) |
| `library/1N4732A` | Tolerance | pass | 29 | meas `ir` 1.95e-6 (limit 1e-3) |
| `library/1N4733A` | Tolerance | pass | 29 | meas `ir` 1.20e-4 (limit 1e-3) |
| `library/1N4734A` | Tolerance | pass | 29 | meas `ir` 4.79e-5 (limit 1e-3) |
| `library/1N4735A` | Tolerance | pass | 29 | meas `ir` 6.38e-5 (limit 1e-3) |
| `library/1N4736A` | Tolerance | pass | 29 | meas `ir` 9.55e-5 (limit 1e-3) |
| `library/1N4737A` | Tolerance | pass | 29 | meas `ir` 1.27e-4 (limit 1e-3) |
| `library/1N4738A` | Tolerance | pass | 29 | meas `ir` 1.69e-4 (limit 1e-3) |
| `library/1N4739A` | Tolerance | pass | 29 | meas `ir` 1.69e-4 (limit 1e-3) |
| `library/1N4740A` | Tolerance | pass | 29 | meas `ir` 7.34e-4 (limit 1e-3) |
| `library/1N4741A` | Tolerance | pass | 29 | meas `ir` 2.53e-4 (limit 1e-3) |
| `library/1N4742A` | Tolerance | pass | 29 | meas `ir` 2.11e-4 (limit 1e-3) |
| `library/1N4743A` | Tolerance | pass | 29 | meas `ir` 2.11e-4 (limit 1e-3) |
| `library/1N4744A` | Tolerance | pass | 29 | meas `ir` 2.95e-4 (limit 1e-3) |
| `library/1N4745A` | Tolerance | **FAIL** | 29 | meas `ir` 1.50e-3 (limit 1e-3) |
| `library/1N4746A` | Tolerance | pass | 29 | meas `ir` 3.36e-4 (limit 1e-3) |
| `library/1N4747A` | Tolerance | **FAIL** | 29 | meas `ir` 2.16e-3 (limit 1e-3) |
| `library/1N4748A` | Tolerance | pass | 29 | meas `ir` 4.19e-4 (limit 1e-3) |
| `library/1N4749A` | Tolerance | pass | 29 | meas `ir` 4.19e-4 (limit 1e-3) |
| `library/1N4750A` | Tolerance | **FAIL** | 29 | meas `ir` 3.07e-3 (limit 1e-3) |
| `library/1N4751A` | Tolerance | pass | 29 | meas `ir` 5.82e-4 (limit 1e-3) |
| `library/1N4752A` | Tolerance | pass | 29 | meas `ir` 5.82e-4 (limit 1e-3) |
| `library/1N5408` | Tolerance | **FAIL** | 30 | meas `trr` 2.28e-3 (limit 1e-3) |
| `library/1N5711` | Tolerance | pass | 29 | wave `I(Vct) max` 7.27e-5 (limit 5e-2) |
| `library/1N5817` | Tolerance | pass | 31 | wave `I(Vct) max` 1.03e-5 (limit 5e-2) |
| `library/1N5818` | Tolerance | pass | 31 | wave `I(Vct) max` 9.28e-6 (limit 5e-2) |
| `library/1N5819` | Tolerance | pass | 31 | wave `I(Vct) max` 8.93e-6 (limit 5e-2) |
| `library/1N5822` | Tolerance | pass | 29 | wave `I(Vct) max` 9.80e-6 (limit 5e-2) |
| `library/1N914` | Tolerance | **FAIL** | 30 | meas `trr` 1.42e-2 (limit 1e-3) |
| `library/2N2222A` | Tolerance | pass | 78 | meas `ts` 8.17e-4 (limit 1e-3) |
| `library/2N2907A` | Tolerance | **FAIL** | 78 | meas `ts` 1.65e-3 (limit 1e-3) |
| `library/2N3055` | Tolerance | pass | 44 | meas `vbe` 5.16e-8 (limit 1e-3) |
| `library/2N3819` | Tolerance | pass | 21 | op `V(s3)` 8.86e-12 (limit 1e-3) |
| `library/2N3904` | Tolerance | **FAIL** | 78 | meas `ts` 4.44e-3 (limit 1e-3) |
| `library/2N3906` | Tolerance | pass | 78 | meas `ts` 7.38e-4 (limit 1e-3) |
| `library/2N4401` | Tolerance | **FAIL** | 78 | meas `ts` 1.32e-2 (limit 1e-3) |
| `library/2N4403` | Tolerance | pass | 78 | meas `ts` 4.86e-4 (limit 1e-3) |
| `library/2N4416` | Tolerance | pass | 21 | meas `gfs` 8.99e-11 (limit 1e-3) |
| `library/2N5401` | Tolerance | pass | 53 | op `V(ev)` 5.66e-8 (limit 1e-3) |
| `library/2N5457` | Tolerance | pass | 21 | op `V(s3)` 1.06e-10 (limit 1e-3) |
| `library/2N5458` | Tolerance | pass | 21 | op `V(s3)` 8.42e-11 (limit 1e-3) |
| `library/2N5459` | Tolerance | pass | 21 | op `V(s3)` 1.89e-11 (limit 1e-3) |
| `library/2N5460` | Tolerance | pass | 21 | meas `gfs` 9.63e-11 (limit 1e-3) |
| `library/2N5484` | Tolerance | pass | 21 | op `V(s3)` 1.44e-10 (limit 1e-3) |
| `library/2N5551` | Tolerance | pass | 53 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2N7000` | Tolerance | **FAIL** | 56 | op `I(Vda)` 1.96e-3 (limit 1e-3) |
| `library/2N7002` | Tolerance | **FAIL** | 56 | op `I(Vda)` 1.96e-3 (limit 1e-3) |
| `library/74HC00` | Tolerance | pass | 17 | edge `V(y)` 1.04e-4 (limit 5e-4) |
| `library/74HC02` | Tolerance | pass | 17 | edge `V(y)` 1.12e-4 (limit 5e-4) |
| `library/74HC04` | Tolerance | pass | 28 | edge `V(outd)` 2.50e-5 (limit 5e-4) |
| `library/74HC14` | Tolerance | pass | 17 | wave `V(outb) nrms` 1.44e-3 (limit 3e-2) |
| `library/74HC4051` | Tolerance | pass | 16 | edge `V(z)` 3.91e-7 (limit 5e-4) |
| `library/74HC4066` | Tolerance | pass | 16 | wave `V(zd) nrms` 3.80e-6 (limit 3e-2) |
| `library/74HC74` | Tolerance | pass | 18 | meas `qrd` 1.90e-3 (limit 1e-2) |
| `library/ALU_1000U_16V` | Tolerance | pass | 17 | wave `Ix(x1:a) nrms` 8.37e-14 (limit 5e-3) |
| `library/AO3400` | Tolerance | pass | 66 | op `I(Vda)` 7.12e-5 (limit 1e-3) |
| `library/AO3400A` | Tolerance | pass | 66 | op `I(Vda)` 7.12e-5 (limit 1e-3) |
| `library/BAT54` | Tolerance | pass | 31 | wave `I(Vct) max` 2.77e-5 (limit 5e-2) |
| `library/BAT85` | Tolerance | pass | 29 | wave `I(Vct) max` 2.58e-5 (limit 5e-2) |
| `library/BAV99` | Tolerance | **FAIL** | 30 | meas `trr` 1.60e-3 (limit 1e-3) |
| `library/BC327-25` | Tolerance | pass | 34 | op `V(ev)` 5.54e-8 (limit 1e-3) |
| `library/BC337-25` | Tolerance | pass | 34 | meas `vbe` 5.54e-8 (limit 1e-3) |
| `library/BC517` | Tolerance | pass | 25 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC546B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC547A` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC547B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC547C` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC548B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC557A` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC557B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC557C` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC807-25` | Tolerance | pass | 34 | op `V(ev)` 5.34e-8 (limit 1e-3) |
| `library/BC817-25` | Tolerance | pass | 34 | meas `vbe` 5.48e-8 (limit 1e-3) |
| `library/BC847B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC857B` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BD139` | Tolerance | pass | 43 | op `V(ev)` 5.65e-8 (limit 1e-3) |
| `library/BD140` | Tolerance | pass | 43 | op `V(ev)` 5.65e-8 (limit 1e-3) |
| `library/BF245A` | Tolerance | pass | 21 | meas `gfs` 2.40e-11 (limit 1e-3) |
| `library/BLM18AG601SN1` | Tolerance | pass | 27 | meas `rdc` 8.68e-13 (limit 1e-3) |
| `library/BLM18PG221SN1` | Tolerance | pass | 28 | meas `rdc` 1.15e-12 (limit 1e-3) |
| `library/BS170` | Tolerance | pass | 51 | op `I(Vda)` 9.67e-5 (limit 1e-3) |
| `library/BSS138` | Tolerance | **FAIL** | 61 | op `I(Vda)` 1.49e-3 (limit 1e-3) |
| `library/BSS84` | Tolerance | **FAIL** | 46 | op `I(Vda)` 5.53e-3 (limit 1e-3) |
| `library/BZX84C10` | Tolerance | pass | 29 | meas `ir` 2.37e-4 (limit 1e-3) |
| `library/BZX84C11` | Tolerance | pass | 29 | meas `ir` 2.18e-4 (limit 1e-3) |
| `library/BZX84C12` | Tolerance | pass | 29 | meas `ir` 2.18e-4 (limit 1e-3) |
| `library/BZX84C13` | Tolerance | pass | 29 | meas `ir` 2.18e-4 (limit 1e-3) |
| `library/BZX84C15` | Tolerance | **FAIL** | 29 | meas `ir` 1.43e-3 (limit 1e-3) |
| `library/BZX84C16` | Tolerance | pass | 29 | meas `ir` 1.62e-4 (limit 1e-3) |
| `library/BZX84C18` | Tolerance | **FAIL** | 29 | meas `ir` 1.71e-3 (limit 1e-3) |
| `library/BZX84C20` | Tolerance | pass | 29 | meas `ir` 1.24e-4 (limit 1e-3) |
| `library/BZX84C22` | Tolerance | pass | 29 | meas `ir` 4.95e-5 (limit 1e-3) |
| `library/BZX84C24` | Tolerance | pass | 29 | meas `ir` 4.95e-5 (limit 1e-3) |
| `library/BZX84C27` | Tolerance | **FAIL** | 29 | meas `ir` 3.11e-3 (limit 1e-3) |
| `library/BZX84C2V4` | Tolerance | pass | 29 | meas `ir` 3.46e-7 (limit 1e-3) |
| `library/BZX84C2V7` | Tolerance | pass | 29 | op `V(za)` 5.04e-7 (limit 1e-3) |
| `library/BZX84C30` | Tolerance | pass | 29 | meas `ir` 2.47e-5 (limit 1e-3) |
| `library/BZX84C33` | Tolerance | pass | 29 | meas `ir` 9.83e-5 (limit 1e-3) |
| `library/BZX84C36` | Tolerance | pass | 29 | meas `ir` 1.71e-4 (limit 1e-3) |
| `library/BZX84C39` | Tolerance | pass | 29 | meas `ir` 1.71e-4 (limit 1e-3) |
| `library/BZX84C3V0` | Tolerance | pass | 29 | op `V(za)` 4.68e-7 (limit 1e-3) |
| `library/BZX84C3V3` | Tolerance | pass | 29 | meas `ir` 3.24e-7 (limit 1e-3) |
| `library/BZX84C3V6` | Tolerance | pass | 29 | meas `ir` 5.44e-7 (limit 1e-3) |
| `library/BZX84C3V9` | Tolerance | pass | 29 | meas `ir` 4.63e-7 (limit 1e-3) |
| `library/BZX84C4V3` | Tolerance | pass | 29 | meas `ir` 1.95e-6 (limit 1e-3) |
| `library/BZX84C4V7` | Tolerance | pass | 29 | meas `ir` 5.75e-6 (limit 1e-3) |
| `library/BZX84C5V1` | Tolerance | pass | 29 | meas `ir` 2.57e-4 (limit 1e-3) |
| `library/BZX84C5V6` | Tolerance | pass | 29 | meas `ir` 2.50e-4 (limit 1e-3) |
| `library/BZX84C6V2` | Tolerance | pass | 29 | meas `ir` 8.75e-5 (limit 1e-3) |
| `library/BZX84C6V8` | Tolerance | pass | 29 | meas `ir` 8.75e-5 (limit 1e-3) |
| `library/BZX84C7V5` | Tolerance | pass | 29 | meas `ir` 2.75e-4 (limit 1e-3) |
| `library/BZX84C8V2` | Tolerance | pass | 29 | meas `ir` 2.75e-4 (limit 1e-3) |
| `library/BZX84C9V1` | Tolerance | pass | 29 | meas `ir` 2.75e-4 (limit 1e-3) |
| `library/CERRES_4M` | Tolerance | pass | 17 | wave `Ix(x1:b) max` 6.68e-13 (limit 5e-2) |
| `library/DC_motor` | Tolerance | pass | 29 | meas `iss` 1.06e-12 (limit 1e-3) |
| `library/EE25_N87_50T` | Tolerance | pass | 20 | meas `b8` 3.23e-7 (limit 1e-3) |
| `library/EPC2045` | Tolerance | **FAIL** | 57 | op `I(Vda)` 6.60e-3 (limit 1e-3) |
| `library/FC135_32K768` | Tolerance | pass | 37 | meas `esr` 5.13e-11 (limit 1e-3) |
| `library/FILM_1U_63V` | Tolerance | **FAIL** | 26 | meas `fsrf2` inf (limit 0e0) |
| `library/FQP30N06L` | Tolerance | **FAIL** | 61 | op `I(Vda)` 1.87e-3 (limit 1e-3) |
| `library/FUSE_F1A` | Tolerance | pass | 74 | wave `Ix(x2:b) nrms` 2.63e-4 (limit 5e-3) |
| `library/G5V_1_DC5` | Tolerance | pass | 88 | meas `top` 3.92e-3 (limit 5e-3) |
| `library/GRM188R71H104K` | Tolerance | pass | 42 | meas `imax step 3` 3.14e-15 (limit 1e-3) |
| `library/GRM31CR71E106K` | Tolerance | pass | 42 | meas `imax step 3` 2.27e-15 (limit 1e-3) |
| `library/GenericBuck` | Tolerance | pass | 24 | wave `V(cc) nrms` 4.80e-3 (limit 5e-3) |
| `library/GenericOpAmp` | Tolerance | pass | 19 | op `V(outd)` 4.06e-10 (limit 1e-3) |
| `library/GenericOpAmp_ac` | Tolerance | pass | 17 | meas `aol` 2.20e-12 (limit 1e-3) |
| `library/IRF3205` | Tolerance | pass | 56 | op `I(Vda)` 8.64e-4 (limit 1e-3) |
| `library/IRF4905` | Tolerance | pass | 51 | op `I(Vda)` 6.66e-4 (limit 1e-3) |
| `library/IRF530N` | Tolerance | pass | 56 | op `I(Vda)` 9.76e-4 (limit 1e-3) |
| `library/IRF540N` | Tolerance | pass | 56 | meas `tq` 5.97e-4 (limit 1e-3) |
| `library/IRF9540N` | Tolerance | **FAIL** | 51 | op `I(Vda)` 2.37e-3 (limit 1e-3) |
| `library/IRFZ44N` | Tolerance | pass | 56 | op `I(Vda)` 1.75e-4 (limit 1e-3) |
| `library/IRGB4062` | Tolerance | **FAIL** | 14 | op `V(gq)` 9.97e-1 (limit 1e-3) |
| `library/IRLML6344` | Tolerance | pass | 61 | op `I(Vda)` 2.19e-4 (limit 1e-3) |
| `library/IRLZ44N` | Tolerance | pass | 66 | op `I(Vda)` 3.43e-4 (limit 1e-3) |
| `library/J111` | Tolerance | pass | 21 | meas `vgsoff` 1.66e-11 (limit 1e-3) |
| `library/J112` | Tolerance | pass | 21 | meas `vgsoff` 1.37e-11 (limit 1e-3) |
| `library/J113` | Tolerance | pass | 21 | op `V(s3)` 9.21e-11 (limit 1e-3) |
| `library/J175` | Tolerance | pass | 21 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/J270` | Tolerance | pass | 21 | op `V(s3)` 2.38e-11 (limit 1e-3) |
| `library/J310` | Tolerance | pass | 21 | meas `vgsoff` 3.37e-11 (limit 1e-3) |
| `library/LED_Blue` | Tolerance | pass | 29 | wave `I(Vct) max` 8.20e-6 (limit 5e-2) |
| `library/LED_Green` | Tolerance | pass | 29 | wave `I(Vct) max` 8.30e-6 (limit 5e-2) |
| `library/LED_Red` | Tolerance | pass | 29 | wave `I(Vct) max` 7.87e-6 (limit 5e-2) |
| `library/LED_White` | Tolerance | pass | 29 | wave `I(Vct) max` 8.20e-6 (limit 5e-2) |
| `library/LM1117-3.3` | Tolerance | pass | 18 | meas `iq` 6.59e-10 (limit 1e-3) |
| `library/LM1117-5.0` | Tolerance | pass | 13 | meas `vdo800` 5.90e-13 (limit 1e-3) |
| `library/LM317` | Tolerance | pass | 21 | wave `V(outa) nrms` 3.26e-9 (limit 5e-3) |
| `library/LM358` | Tolerance | pass | 29 | meas `vol` 3.33e-7 (limit 1e-3) |
| `library/LM358_ac` | Tolerance | pass | 13 | meas `aol` 4.22e-13 (limit 1e-3) |
| `library/LM393` | Tolerance | pass | 27 | meas `tttl` 6.06e-3 (limit 1e-2) |
| `library/LTV817` | Tolerance | pass | 25 | meas `trise` 1.97e-6 (limit 1e-3) |
| `library/MCP6002` | Tolerance | pass | 33 | op `V(outd)` 1.49e-7 (limit 1e-3) |
| `library/MCP6002_ac` | Tolerance | pass | 10 | meas `aol` 8.06e-15 (limit 1e-3) |
| `library/MF_R050` | Tolerance | pass | 49 | wave `Ix(x2:b) max` 2.17e-3 (limit 5e-2) |
| `library/MJE13005` | Tolerance | **FAIL** | 61 | meas `ts` 1.51e-3 (limit 1e-3) |
| `library/MMBF4416` | Tolerance | pass | 21 | meas `gfs` 8.99e-11 (limit 1e-3) |
| `library/MMBFJ310` | Tolerance | pass | 21 | meas `vgsoff` 3.37e-11 (limit 1e-3) |
| `library/MMBT2222A` | Tolerance | pass | 78 | meas `ts` 8.17e-4 (limit 1e-3) |
| `library/MMBT2907A` | Tolerance | **FAIL** | 78 | meas `ts` 1.65e-3 (limit 1e-3) |
| `library/MMBT3904` | Tolerance | **FAIL** | 78 | meas `ts` 4.44e-3 (limit 1e-3) |
| `library/MMBT3906` | Tolerance | pass | 78 | meas `ts` 7.38e-4 (limit 1e-3) |
| `library/MMBV109` | Tolerance | pass | 26 | wave `I(Vcn) max` 2.13e-5 (limit 5e-2) |
| `library/MMBV2101` | Tolerance | pass | 26 | wave `I(Vc1) max` 1.27e-5 (limit 5e-2) |
| `library/MMBV2109` | Tolerance | pass | 26 | wave `I(Vc1) max` 1.15e-5 (limit 5e-2) |
| `library/MPF102` | Tolerance | pass | 21 | op `V(s3)` 8.86e-12 (limit 1e-3) |
| `library/MPSA06` | Tolerance | pass | 34 | meas `vbe` 5.63e-8 (limit 1e-3) |
| `library/MPSA13` | Tolerance | pass | 34 | op `V(cs0)` 2.45e-7 (limit 1e-3) |
| `library/MPSA14` | Tolerance | pass | 34 | op `V(cs0)` 2.46e-6 (limit 1e-3) |
| `library/MPSA42` | Tolerance | pass | 43 | op `V(ev)` 5.64e-8 (limit 1e-3) |
| `library/MPSA92` | Tolerance | pass | 43 | op `V(ev)` 5.64e-8 (limit 1e-3) |
| `library/MUR160` | Tolerance | **FAIL** | 30 | meas `trr` 4.13e-3 (limit 1e-3) |
| `library/NCR18650B` | Tolerance | pass | 33 | op `Ix(x2:-)` 2.84e-5 (limit 1e-3) |
| `library/NE555` | Tolerance | pass | 39 | wave `V(outa) nrms` 2.89e-2 (limit 5e-2) |
| `library/NTCLE100E3103` | Tolerance | pass | 84 | op `V(a)` 3.39e-8 (limit 1e-3) |
| `library/OPA100M` | Tolerance | pass | 23 | wave `V(outa) nrms` 2.49e-6 (limit 5e-3) |
| `library/OPA100M_ac` | Tolerance | pass | 10 | meas `aol` 1.56e-14 (limit 1e-3) |
| `library/PIEZO_7BB_20_6` | Tolerance | pass | 18 | wave `Ix(x1:+) max` 4.68e-14 (limit 5e-2) |
| `library/PMBT2222A` | Tolerance | pass | 78 | meas `ts` 8.17e-4 (limit 1e-3) |
| `library/PMBT2907A` | Tolerance | **FAIL** | 78 | meas `ts` 1.65e-3 (limit 1e-3) |
| `library/PMBT3904` | Tolerance | **FAIL** | 78 | meas `ts` 4.44e-3 (limit 1e-3) |
| `library/PMBT3906` | Tolerance | pass | 78 | meas `ts` 7.38e-4 (limit 1e-3) |
| `library/PN2222A` | Tolerance | pass | 78 | meas `ts` 8.17e-4 (limit 1e-3) |
| `library/REF3025` | Tolerance | pass | 11 | wave `V(outa) max` 5.00e-5 (limit 5e-2) |
| `library/S14K275` | Tolerance | pass | 11 | wave `V(a) max` 1.52e-4 (limit 5e-2) |
| `library/SMBJ12A` | Tolerance | pass | 15 | wave `V(br) max` 1.50e-4 (limit 5e-2) |
| `library/SMBJ15A` | Tolerance | pass | 15 | wave `V(br) max` 1.32e-4 (limit 5e-2) |
| `library/SMBJ24A` | Tolerance | pass | 15 | meas `ir` 6.00e-4 (limit 1e-3) |
| `library/SMBJ33A` | Tolerance | pass | 15 | meas `ir` 1.19e-4 (limit 1e-3) |
| `library/SMBJ5.0A` | Tolerance | pass | 15 | wave `V(br) max` 1.84e-5 (limit 5e-2) |
| `library/SMBJ58A` | Tolerance | pass | 15 | meas `ir` 2.44e-5 (limit 1e-3) |
| `library/SOLAR_36C_100W` | Tolerance | pass | 21 | meas `pmax` 5.85e-8 (limit 1e-3) |
| `library/SPK_8R_WOOFER` | Tolerance | pass | 17 | meas `fres` 2.96e-15 (limit 1e-3) |
| `library/SS14` | Tolerance | pass | 29 | wave `I(Vct) max` 1.00e-5 (limit 5e-2) |
| `library/TIP120` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP122` | Tolerance | pass | 53 | meas `vbe` 5.49e-8 (limit 1e-3) |
| `library/TIP125` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP127` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP31A` | Tolerance | pass | 34 | meas `vbe` 5.11e-8 (limit 1e-3) |
| `library/TIP31C` | Tolerance | pass | 34 | meas `vbe` 5.11e-8 (limit 1e-3) |
| `library/TIP32A` | Tolerance | pass | 34 | op `V(ev)` 5.11e-8 (limit 1e-3) |
| `library/TIP32C` | Tolerance | pass | 34 | op `V(ev)` 5.11e-8 (limit 1e-3) |
| `library/TL072` | Tolerance | pass | 32 | meas `t1` 4.68e-6 (limit 1e-3) |
| `library/TL072_ac` | Tolerance | pass | 10 | meas `aol` 4.24e-13 (limit 1e-3) |
| `library/TL431` | Tolerance | pass | 15 | meas `dvmin` 7.43e-10 (limit 1e-3) |
| `library/TLV3501` | Tolerance | pass | 16 | wave `V(outa) nrms` 1.33e-5 (limit 3e-2) |
| `library/TLV3501_hyst` | Tolerance | pass | 11 | wave `V(outb) nrms` 1.06e-3 (limit 3e-2) |
| `library/UCC27517` | Tolerance | pass | 28 | edge `V(outa)` 2.28e-6 (limit 5e-4) |
| `library/UF4007` | Tolerance | **FAIL** | 30 | meas `trr` 2.62e-3 (limit 1e-3) |
| `library/XAL5050_103` | Tolerance | pass | 28 | wave `run 2 Ix(x1:b) max` 1.42e-14 (limit 5e-2) |
| `library/XFMR_FLYBACK_3W` | Tolerance | pass | 78 | wave `Ix(x1:s2) nrms` 1.79e-6 (limit 5e-3) |
| `library/XFMR_GDT_1T1` | Tolerance | pass | 53 | wave `V(p2) max` 3.04e-9 (limit 5e-2) |
| `library/XFMR_MAINS_230_12` | Tolerance | pass | 54 | wave `Ix(x1:s2) nrms` 5.88e-12 (limit 5e-3) |
| `library/XGL5050_103` | Tolerance | pass | 50 | meas `l10k step 4` 3.63e-16 (limit 1e-3) |
| `library/XTAL4` | Tolerance | pass | 13 | wave `V(xc) max` 5.03e-11 (limit 5e-2) |
| `library/XTAL_16M_HC49` | Tolerance | pass | 38 | wave `Ix(x2:b) max` 1.19e-11 (limit 5e-2) |
| `library/ind_hardsat` | Tolerance | pass | 26 | meas `l10k step 2` 2.40e-16 (limit 1e-3) |
| `library/neonbulb` | Tolerance | pass | 26 | wave `I(C1) nrms` 1.85e-2 (limit 3e-2) |
| `library/potentiometer` | Tolerance | pass | 68 | wave `run 2 Ix(x2:w) nrms` 1.28e-7 (limit 5e-3) |
| `ltra/adv_ltra_flags` | Tolerance | pass | 81 | wave `Id(O1) max` 2.07e-2 (limit 5e-2) |
| `ltra/adv_ltra_floating` | Tolerance | pass | 75 | wave `V(s) nrms` 1.52e-4 (limit 5e-3) |
| `ltra/adv_ltra_step` | Tolerance | pass | 54 | wave `run 2 I(R2) nrms` 5.17e-5 (limit 5e-3) |
| `ltra/ltra_ac` | Tolerance | pass | 80 | wave `Id(O2) nrms` 5.38e-13 (limit 5e-3) |
| `ltra/ltra_lc` | Tolerance | pass | 33 | wave `Id(O4) nrms` 9.27e-15 (limit 5e-3) |
| `ltra/ltra_rc` | KnownDiff | known-diff | 33 | struct `op.raw vectors` inf (limit 0e0) |
| `ltra/ltra_rg` | Tolerance | pass | 33 | wave `I(R4) nrms` 7.14e-14 (limit 5e-3) |
| `ltra/ltra_rlc` | Tolerance | pass | 33 | wave `V(b) nrms` 4.35e-5 (limit 5e-3) |
| `ltra/ltra_rlc_lossy` | Tolerance | pass | 66 | wave `I(C2) max` 8.11e-3 (limit 5e-2) |
| `ltra/txl_g_lossless` | Tolerance | pass | 45 | wave `V(d) max` 1.36e-8 (limit 5e-2) |
| `ltra/txl_rlc` | Tolerance | pass | 21 | wave `V(b) max` 3.74e-4 (limit 5e-2) |
| `magnetics/adv_chan_ac_sub` | Tolerance | pass | 53 | op `V(a)` 2.81e-13 (limit 1e-3) |
| `magnetics/adv_chan_dc` | Tolerance | pass | 17 | wave `L2:flux nrms` 7.97e-13 (limit 5e-3) |
| `magnetics/adv_chan_tran_k` | Tolerance | pass | 33 | wave `V(a) max` 2.63e-6 (limit 5e-2) |
| `magnetics/adv_k_clamp` | Tolerance | pass | 57 | wave `V(c) nrms` 8.54e-8 (limit 5e-3) |
| `magnetics/adv_nl_flux_op` | Tolerance | pass | 24 | wave `V(b) nrms` 3.04e-4 (limit 5e-3) |
| `magnetics/chan_gapped` | Tolerance | pass | 39 | wave `L1:flux nrms` 2.57e-4 (limit 5e-3) |
| `magnetics/chan_loops` | Tolerance | pass | 9 | wave `L1:flux max` 3.16e-13 (limit 5e-2) |
| `magnetics/chan_reversals` | Tolerance | pass | 9 | wave `L1:flux nrms` 2.31e-17 (limit 5e-3) |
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
| `mextram/ac` | Tolerance | pass | 184 | wave `run 2 Ic(Q4) nrms` 5.15e-5 (limit 5e-3) |
| `mextram/dc_gummel` | Tolerance | pass | 105 | wave `run 2 Ib(Q1) nrms` 1.30e-11 (limit 5e-3) |
| `mextram/dc_output` | Tolerance | pass | 129 | wave `run 1 V(b) max` 9.10e-8 (limit 5e-2) |
| `mextram/dc_pnp` | Tolerance | pass | 109 | wave `run 1 Ib(Q1) nrms` 6.08e-12 (limit 5e-3) |
| `mextram/dc_reverse` | Tolerance | pass | 97 | wave `run 2 Ib(Q4) nrms` 2.37e-12 (limit 5e-3) |
| `mextram/dc_temp` | Tolerance | pass | 133 | wave `run 3 Ib(Q4) nrms` 1.86e-11 (limit 5e-3) |
| `mextram/noise` | Tolerance | pass | 70 | wave `v(Q1.Rbv) nrms` 9.51e-6 (limit 5e-3) |
| `mextram/noise_avl` | Tolerance | pass | 70 | wave `v(Q1.Rbv) nrms` 9.83e-6 (limit 5e-3) |
| `mextram/tran` | Tolerance | pass | 72 | wave `Is(Q2) nrms` 8.43e-4 (limit 5e-3) |
| `mos/charge_ac` | Tolerance | pass | 4002 | wave `run 53 V(d2) nrms` 3.12e-5 (limit 5e-3) |
| `mos/charge_fwd_body` | Tolerance | pass | 12 | wave `I(Vg2) nrms` 2.52e-6 (limit 5e-3) |
| `mos/charge_fwd_threshold` | Tolerance | pass | 9 | wave `I(Vg) max` 6.11e-2 (limit 1e-1) |
| `mos/charge_tran` | Tolerance | pass | 51 | wave `Ig(M3) nrms` 6.29e-4 (limit 5e-3) |
| `mos/cmos_ring_tight` | Tolerance | pass | 12 | meas `t1` 3.38e-6 (limit 1e-3) |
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
| `opamp/comparator_limit` | Tolerance | pass | 31 | wave `I(R1) max` 1.05e-8 (limit 5e-2) |
| `opamp/integrator` | Tolerance | pass | 34 | wave `Ix(x1:inn) max` 1.08e-7 (limit 5e-2) |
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
| `output/stepped_op_raw` | Tolerance | pass | 40 | wave `run 2 Ix(x1:p) nrms` 8.37e-14 (limit 5e-3) |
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
| `sim/bjt_switch` | Tolerance | pass | 15 | wave `V(b) max` 1.48e-2 (limit 5e-2) |
| `sim/buck` | Tolerance | pass | 12 | wave `V(sw) max` 1.02e0 (limit 1e0) |
| `sim/ctrl_op` | Tolerance | pass | 32 | op `I(R2)` 1.90e-16 (limit 1e-3) |
| `sim/diode_op` | Tolerance | pass | 19 | op `V(b)` 8.98e-8 (limit 1e-3) |
| `sim/diode_rect` | Tolerance | pass | 21 | wave `I(C1) max` 4.38e-3 (limit 5e-2) |
| `sim/jfet_op` | Tolerance | pass | 21 | op `Is(J1)` 5.85e-9 (limit 1e-3) |
| `sim/mos_inv_dc` | Tolerance | pass | 29 | wave `Is(M1) nrms` 5.14e-5 (limit 5e-3) |
| `sim/mos_tran` | Tolerance | pass | 12 | wave `I(Rd) max` 1.81e-2 (limit 5e-2) |
| `sim/rc_tran` | Tolerance | pass | 18 | wave `V(out) max` 6.41e-12 (limit 5e-2) |
| `sim/rl_tran` | Tolerance | pass | 21 | wave `L1:flux max` 6.38e-11 (limit 5e-2) |
| `sim/rlc_ac` | Tolerance | pass | 36 | wave `I(R2) nrms` 1.50e-14 (limit 5e-3) |
| `sim/rlc_tran` | Tolerance | pass | 30 | wave `I(C1) nrms` 9.23e-11 (limit 5e-3) |
| `sim/switch_hyst` | Tolerance | pass | 15 | edge `V(out)` 2.95e-4 (limit 5e-4) |
| `sim/tf_i` | Tolerance | pass | 12 | tf `I1#input_impedance` 3.10e-5 (limit 1e-3) |
| `sim/tf_v` | Tolerance | pass | 15 | op `I(E1)` 2.28e-15 (limit 1e-3) |
| `sim/vdmos_dc` | Tolerance | pass | 169 | wave `run 1 Is(M1) max` 7.17e-5 (limit 5e-2) |
| `sim/vdmos_switch` | Tolerance | pass | 12 | wave `V(g) max` 2.97e-2 (limit 5e-2) |
| `sim/xfmr_tran` | Tolerance | pass | 39 | wave `L2:flux max` 4.82e-9 (limit 5e-2) |
| `sim2/adev_gates` | Tolerance | pass | 51 | wave `V(o7) nrms` 1.64e-2 (limit 3e-2) |
| `sim2/adev_misc` | Tolerance | pass | 24 | wave `V(m7) max` 2.51e-3 (limit 5e-2) |
| `sim2/adev_ota` | Tolerance | pass | 165 | wave `I8(A10) max` 8.82e-3 (limit 5e-2) |
| `sim2/bsrc_limits` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.99e-5 (limit 5e-3) |
| `sim2/cap_q_flux` | Tolerance | pass | 30 | wave `I(R1) nrms` 2.88e-6 (limit 5e-3) |
| `sim2/eg_poly_table` | Tolerance | pass | 45 | wave `I(R1) nrms` 1.14e-4 (limit 5e-3) |
| `sim2/laplace_ac` | Tolerance | pass | 44 | wave `I(R2) max` 2.66e-14 (limit 5e-2) |
| `sim2/laplace_delay` | Tolerance | pass | 27 | wave `V(g) nrms` 6.95e-3 (limit 1e-2) |
| `sim2/laplace_tran` | Tolerance | pass | 27 | wave `V(bp) nrms` 1.09e-3 (limit 5e-3) |
| `sim2/mos23_dc` | Tolerance | pass | 129 | wave `run 1 Is(M3) nrms` 4.08e-9 (limit 5e-3) |
| `sim2/mos23_tran` | Tolerance | pass | 18 | wave `I(R1) max` 2.20e-2 (limit 5e-2) |
| `sim2/noise_bjt` | Tolerance | pass | 51 | meas `nin1k` 8.84e-8 (limit 1e-3) |
| `sim2/noise_diode` | Tolerance | pass | 30 | meas `n10` 3.56e-6 (limit 1e-3) |
| `sim2/noise_jfet` | Tolerance | pass | 34 | wave `v(J1.sig) nrms` 1.80e-6 (limit 5e-3) |
| `sim2/noise_mix` | Tolerance | pass | 121 | op `Ic(Q5)` 3.89e-8 (limit 1e-3) |
| `sim2/noise_mos` | Tolerance | pass | 38 | wave `v(M1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `sim2/noise_passive` | Tolerance | pass | 30 | wave `v(R3) nrms` 3.61e-8 (limit 5e-3) |
| `sim2/sw_ilimit` | Tolerance | pass | 33 | wave `I(S1) nrms` 9.83e-4 (limit 5e-3) |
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
| `sources/pulse_ncycles` | Tolerance | pass | 22 | meas `ilast` 2.99e-13 (limit 1e-3) |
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
| `switches/adv_csw_hyst` | Tolerance | pass | 63 | wave `I(W2) nrms` 3.89e-3 (limit 5e-3) |
| `switches/adv_sw_ac` | Tolerance | pass | 50 | op `I(S2)` 1.86e-15 (limit 1e-3) |
| `switches/adv_sw_lser_l2` | Tolerance | pass | 36 | wave `I(V1) max` 1.37e-4 (limit 5e-2) |
| `switches/iswitch` | Tolerance | pass | 34 | wave `V(b) max` 1.08e-4 (limit 5e-2) |
| `switches/sw_edge_on_vt` | Tolerance | pass | 16 | edge `V(sw)` 9.49e-6 (limit 2e-5) |
| `switches/sw_edge_on_vt_multi` | Tolerance | pass | 12 | edge `V(sw)` 1.77e-5 (limit 2e-5) |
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
| `timestep/adev_clock_edge` | Tolerance | pass | 10 | wave `V(q) nrms` 6.45e-5 (limit 5e-3) |
| `timestep/adev_counter_trise` | Tolerance | pass | 13 | wave `V(clk) max` 1.88e-8 (limit 1e-2) |
| `timestep/adev_glitch` | Tolerance | pass | 7 | points `time points` 4.68e-3 (limit 5e-2) |
| `timestep/adev_schmitt_step` | Tolerance | pass | 37 | wave `I(C1) max` 1.08e-3 (limit 5e-2) |
| `timestep/adev_td_pin6` | Tolerance | pass | 10 | wave `V(yb) max` 1.73e-2 (limit 5e-2) |
| `timestep/adev_tfall_only` | Tolerance | pass | 10 | wave `V(y) max` 9.81e-2 (limit 1e-1) |
| `timestep/adev_toggle_neg` | Tolerance | pass | 10 | wave `V(qb) max` 9.40e-2 (limit 1e-1) |
| `timestep/adev_trise_edge` | Tolerance | pass | 7 | wave `V(out) max` 4.68e-2 (limit 1e-1) |
| `timestep/bsrc_trip_fast` | Tolerance | pass | 13 | meas `sq` 6.25e-15 (limit 1e-8) |
| `timestep/bsrc_trip_ramp` | Tolerance | pass | 13 | meas `sq` 3.14e-16 (limit 1e-8) |
| `timestep/bsrc_trip_sine` | Tolerance | pass | 29 | meas `sq` 4.60e-13 (limit 1e-8) |
| `timestep/first_step` | Tolerance | pass | 14 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `timestep/ideal_breakdown` | Tolerance | pass | 19 | wave `I(V1) max` 2.79e-11 (limit 5e-2) |
| `timestep/ideal_bridge_dcm` | Tolerance | pass | 10 | points `time points` 2.31e-2 (limit 1e-1) |
| `timestep/ideal_kink` | Tolerance | pass | 22 | wave `I(C1) max` 1.78e-6 (limit 5e-2) |
| `timestep/inductor_roundoff_floor` | Tolerance | pass | 12 | points `time points` 9.27e-3 (limit 5e-2) |
| `timestep/inductor_rser_lte` | Tolerance | pass | 36 | meas `amin` 1.14e-9 (limit 1e-3) |
| `timestep/latch_newton_cycle` | Tolerance | pass | 8 | wave `V(a) nrms` 9.67e-2 (limit 1e-1) |
| `timestep/ldo_macro` | Tolerance | pass | 13 | wave `V(on) max` 2.39e-2 (limit 5e-2) |
| `timestep/predictor_latch` | Tolerance | pass | 9 | wave `V(a) max` 1.99e-2 (limit 5e-2) |
| `timestep/sffm_exp_steps` | Tolerance | pass | 26 | wave `I(V1) nrms` 1.03e-10 (limit 5e-3) |
| `timestep/sine_steps` | Tolerance | pass | 36 | meas `cmax` 1.02e-9 (limit 1e-3) |
| `timestep/switch_event_lte` | Tolerance | pass | 8 | meas `vdmax` 3.64e-3 (limit 1e-2) |
| `timestep/sync_buck_tight` | Tolerance | pass | 13 | wave `V(sw) nrms` 1.01e-2 (limit 2e-2) |
| `timestep/trigger_sine_hint` | Tolerance | pass | 26 | meas `tfire` 3.50e-10 (limit 1e-6) |
| `timestep/trigger_trip_bool` | Tolerance | pass | 20 | meas `tfire` 1.37e-11 (limit 1e-8) |
| `timestep/trigger_trip_ramp` | Tolerance | pass | 20 | meas `tfire` 1.37e-11 (limit 1e-8) |
| `tline/adv_tline_step` | Tolerance | pass | 59 | wave `run 2 I(C1) max` 2.15e-10 (limit 5e-2) |
| `tline/adv_tline_zero` | Tolerance | pass | 60 | wave `Id(T2) max` 2.54e-10 (limit 5e-2) |
| `tline/tline_ac` | Tolerance | pass | 50 | op `I(R2)` 4.71e-13 (limit 1e-3) |
| `tline/tline_floating` | Tolerance | pass | 69 | wave `V(s) max` 1.11e-4 (limit 5e-2) |
| `tline/tline_freq` | Tolerance | pass | 57 | wave `Id(T2) max` 6.55e-11 (limit 5e-2) |
| `tline/tline_ic` | Tolerance | pass | 24 | wave `V(a) max` 2.81e-7 (limit 5e-2) |
| `tline/tline_inverter` | Tolerance | pass | 36 | wave `Ic(T2) max` 1.44e-14 (limit 5e-2) |
| `tline/tline_reflect` | Tolerance | pass | 93 | wave `I(C1) max` 8.33e-8 (limit 5e-2) |
| `urc/adv_urc_dc` | Tolerance | pass | 133 | wave `I(Vb) nrms` 5.97e-13 (limit 5e-3) |
| `urc/urc_ac` | Tolerance | pass | 179 | wave `I(U1#rhi1) nrms` 2.24e-13 (limit 5e-3) |
| `urc/urc_isperl` | Tolerance | pass | 141 | wave `I(U1#dlo1) max` 1.32e-2 (limit 5e-2) |
| `urc/urc_isperl_ac` | Tolerance | pass | 140 | op `V(b)` 3.93e-11 (limit 1e-3) |
| `urc/urc_tran` | Tolerance | pass | 180 | wave `I(U1#clo1) max` 2.71e-8 (limit 5e-2) |
| `vbic/caps_ac` | Tolerance | pass | 38 | op `Is(Q1)` 8.51e-7 (limit 1e-3) |
| `vbic/noise` | Tolerance | pass | 52 | wave `v(Q1.rs) nrms` 3.96e-8 (limit 5e-3) |
| `vbic/output_dc` | Tolerance | pass | 617 | wave `run 3 Ib(Q5) nrms` 2.18e-4 (limit 5e-3) |
| `vbic/pnp_dc` | Tolerance | pass | 145 | wave `run 2 Ib(Q1) nrms` 3.49e-5 (limit 5e-3) |
| `vbic/qco_tran` | KnownDiff | known-diff | 39 | wave `Ib(Q1) max` 7.72e-2 (limit 5e-2) |
| `vbic/switch_tran` | Tolerance | pass | 42 | wave `Is(Q1) max` 1.48e-2 (limit 5e-2) |
| `vbic/temp_dc` | Tolerance | pass | 97 | wave `run 3 Ib(Q1) max` 2.95e-4 (limit 5e-2) |
| `vdmos/ac` | Tolerance | pass | 47 | op `Ig(M2)` 1.89e-4 (limit 1e-3) |
| `vdmos/binning` | Tolerance | pass | 14 | op `I(Vd)` 1.78e-16 (limit 1e-3) |
| `vdmos/breakdown` | Tolerance | pass | 79 | wave `run 3 Is(M3) max` 5.13e-4 (limit 5e-2) |
| `vdmos/breakdown_limit` | Tolerance | pass | 27 | wave `Is(M2) nrms` 7.50e-8 (limit 5e-3) |
| `vdmos/buck_fine_step` | Tolerance | pass | 12 | wave `V(sw) nrms` 2.04e-3 (limit 2e-2) |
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
