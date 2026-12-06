# TurboSpice conformance report

Simulator: `tspice-session`

| Feature | Tests | Pass | Fail | Known-diff | Error | Skipped | Pass % |
|---|---:|---:|---:|---:|---:|---:|---:|
| analysis | 19 | 19 | 0 | 0 | 0 | 0 | 100% |
| behavioral | 22 | 21 | 0 | 1 | 0 | 0 | 95% |
| bjt | 10 | 10 | 0 | 0 | 0 | 0 | 100% |
| bsim1 | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| bsim2 | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| bsim3 | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| bsim4 | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| bsimsoi | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| controlled | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| coverage | 809 | 778 | 0 | 31 | 0 | 0 | 96% |
| devices | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| diode | 8 | 7 | 0 | 1 | 0 | 0 | 88% |
| ekv | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| fra | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| hisimhv | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| ic | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| igbt | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| jfet | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| kicad | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| library | 2228 | 2226 | 0 | 2 | 0 | 0 | 100% |
| ltra | 11 | 10 | 0 | 1 | 0 | 0 | 91% |
| magnetics | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| meas | 18 | 18 | 0 | 0 | 0 | 0 | 100% |
| mesfet | 6 | 6 | 0 | 0 | 0 | 0 | 100% |
| mextram | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| mos | 15 | 15 | 0 | 0 | 0 | 0 | 100% |
| net | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| opamp | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| output | 16 | 16 | 0 | 0 | 0 | 0 | 100% |
| param | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| rcmodel | 6 | 6 | 0 | 0 | 0 | 0 | 100% |
| sim | 21 | 21 | 0 | 0 | 0 | 0 | 100% |
| sim2 | 21 | 21 | 0 | 0 | 0 | 0 | 100% |
| sources | 14 | 14 | 0 | 0 | 0 | 0 | 100% |
| state | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| step | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| subckt | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| switches | 18 | 18 | 0 | 0 | 0 | 0 | 100% |
| temp | 1 | 1 | 0 | 0 | 0 | 0 | 100% |
| timestep | 31 | 31 | 0 | 0 | 0 | 0 | 100% |
| tline | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| urc | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| vbic | 7 | 6 | 0 | 1 | 0 | 0 | 86% |
| vdmos | 20 | 20 | 0 | 0 | 0 | 0 | 100% |
| **total** | 3451 | 3414 | 0 | 37 | 0 | 0 | 99% |

## Failures and known differences

### `behavioral/bsrc_noise_sense_only` (KnownDiff, known-diff)

Known difference: LTspice leaves out the thermal noise of Rn, whose node nz is connected to nothing but Rn and is only read inside the B-source expression (V(onoise) 4.07e-9 = Rf alone); turbo-spice includes it (5.76e-9). With an E source on nz both include it (see re/docs/spec/answers.md)

- wave `v(onoise) nrms`: error 4.142e-1 > limit 5.0e-3. nrms 4.142e-1, max 4.142e-1 (scale 4.0714e-9, 11 pts)
- wave `v(onoise) max`: error 4.142e-1 > limit 5.0e-2. nrms 4.142e-1, max 4.142e-1 (scale 4.0714e-9, 11 pts)
- struct `raw vectors`: error inf > limit 0.0e0. ours [frequency:frequency gain:gain v(Rn):voltage v(Rf):voltage v(onoise):voltage v(inoise):voltage] vs LTspice [frequency:frequency gain:gain v(Rf):voltage v(onoise):voltage v(inoise):voltage]
- meas `on`: error 3.325e-1 > limit 1.0e-3. ours 0.000000005757792754589211+0i vs LTspice 0.000000004071374153992728+0i

### `coverage/directives/expr_bsrc_random` (KnownDiff, known-diff)

Known difference: rand()/random()/white() generator differs from LTspice (rand(0)=0.5 in LTspice)

- wave `V(r1) nrms`: error 3.506e-1 > limit 5.0e-3. nrms 3.506e-1, max 5.778e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r1) max`: error 5.778e-1 > limit 5.0e-2. nrms 3.506e-1, max 5.778e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r2) nrms`: error 3.233e-1 > limit 5.0e-3. nrms 3.233e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r2) max`: error 5.421e-1 > limit 5.0e-2. nrms 3.233e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r3) nrms`: error 6.103e-1 > limit 5.0e-3. nrms 6.103e-1, max 1.042e0 (scale 4.3953e-1, 269 pts)
- wave `V(r3) max`: error 1.042e0 > limit 5.0e-2. nrms 6.103e-1, max 1.042e0 (scale 4.3953e-1, 269 pts)
- op `V(r1)`: error 7.666e-1 > limit 1.0e-3. ours 0.8833108082136426+0i vs LTspice 0.5+0i
- op `V(r2)`: error 7.666e-1 > limit 1.0e-3. ours 0.8833108082136426+0i vs LTspice 0.5+0i
- op `V(r3)`: error 3.833e8 > limit 1.0e-3. ours 0.3833108082136426+0i vs LTspice 0+0i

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

- wave `V(o_inv) max`: error 8.950e-2 > limit 5.0e-2. nrms 3.936e-3, max 8.950e-2 (scale 1.0013e0, 1086 pts)
- wave `V(o_td) nrms`: error 2.071e-2 > limit 5.0e-3. nrms 2.071e-2, max 6.875e-1 (scale 1.0000e0, 1086 pts)
- wave `V(o_td) max`: error 6.875e-1 > limit 5.0e-2. nrms 2.071e-2, max 6.875e-1 (scale 1.0000e0, 1086 pts)
- wave `I6(A5) max`: error 1.000e0 > limit 5.0e-2. nrms 3.821e-3, max 1.000e0 (scale 3.3090e-11, 1086 pts)
- wave `I7(A2) nrms`: error 3.162e-2 > limit 5.0e-3. nrms 3.162e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I7(A2) max`: error 1.000e0 > limit 5.0e-2. nrms 3.162e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I7(A3) max`: error 7.217e-2 > limit 5.0e-2. nrms 2.819e-3, max 7.217e-2 (scale 1.0000e-12, 1086 pts)
- wave `I8(A2) nrms`: error 3.162e-2 > limit 5.0e-3. nrms 3.162e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I8(A2) max`: error 1.000e0 > limit 5.0e-2. nrms 3.162e-2, max 1.000e0 (scale 3.7396e-3, 1086 pts)
- wave `I8(A3) max`: error 7.217e-2 > limit 5.0e-2. nrms 2.819e-3, max 7.217e-2 (scale 1.0000e-12, 1086 pts)
- wave `I8(A5) max`: error 1.000e0 > limit 5.0e-2. nrms 3.821e-3, max 1.000e0 (scale 3.3090e-11, 1086 pts)
- meas `td_rise`: error 3.646e-3 > limit 1.0e-3. ours 0.000001502+0i vs LTspice 0.0000015075000000000002+0i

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

### `coverage/models/b3soi/b3soi_dcauto11` (KnownDiff, known-diff)

Known difference: round-off (both simulators): the rsh=1e-9 (and rbody=1e-9) instances put a 1e9 S conductance on node d, so I(Vd) is one ulp of V(d) times 1e9 (LTspice -2^-23..-2^-21 A, ours a few pA); every device current agrees (same as bsim1_dcauto1, checked there with the oracle)

- wave `run 1 I(Vd) nrms`: error 5.728e-1 > limit 5.0e-3. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)
- wave `run 1 I(Vd) max`: error 1.000e0 > limit 5.0e-2. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)

### `coverage/models/bjt/bjt_dc7` (KnownDiff, known-diff)

Known difference: wrong-result: bvcbo=5 at Vc=5 V is bistable (avalanche latch through Rb): at Vb=0.3..0.7 LTspice and tspice settle on different branches of the nested .dc sweep (LTspice low at 0.3 then high from 0.4, tspice the other way); the multiplication itself agrees (bvcbo=4/20, nbvcbo=10 within 0.4%)

- wave `run 3 I(Vb) nrms`: error 3.691e-1 > limit 5.0e-3. nrms 3.691e-1, max 7.176e-1 (scale 3.7419e-2, 11 pts)
- wave `run 3 I(Vb) max`: error 7.176e-1 > limit 5.0e-2. nrms 3.691e-1, max 7.176e-1 (scale 3.7419e-2, 11 pts)
- wave `run 3 I(Vc) nrms`: error 1.072e-1 > limit 5.0e-3. nrms 1.072e-1, max 2.020e-1 (scale 5.8750e0, 11 pts)
- wave `run 3 I(Vc) max`: error 2.020e-1 > limit 5.0e-2. nrms 1.072e-1, max 2.020e-1 (scale 5.8750e0, 11 pts)
- wave `run 3 Ib(Qbvcbo1) nrms`: error 5.488e-1 > limit 5.0e-3. nrms 5.488e-1, max 1.000e0 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ib(Qbvcbo1) max`: error 1.000e0 > limit 5.0e-2. nrms 5.488e-1, max 1.000e0 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ib(Qnbvcbo0) nrms`: error 4.949e-1 > limit 5.0e-3. nrms 4.949e-1, max 1.000e0 (scale 1.1846e-2, 11 pts)
- wave `run 3 Ib(Qnbvcbo0) max`: error 1.000e0 > limit 5.0e-2. nrms 4.949e-1, max 1.000e0 (scale 1.1846e-2, 11 pts)
- wave `run 3 Ib(Qnbvcbo1) nrms`: error 5.488e-1 > limit 5.0e-3. nrms 5.488e-1, max 1.000e0 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ib(Qnbvcbo1) max`: error 1.000e0 > limit 5.0e-2. nrms 5.488e-1, max 1.000e0 (scale 7.5040e-3, 11 pts)
- wave `run 3 Ic(Qbvcbo1) nrms`: error 4.451e-1 > limit 5.0e-3. nrms 4.451e-1, max 7.824e-1 (scale 3.5187e-1, 11 pts)
- wave `run 3 Ic(Qbvcbo1) max`: error 7.824e-1 > limit 5.0e-2. nrms 4.451e-1, max 7.824e-1 (scale 3.5187e-1, 11 pts)

### `coverage/models/bsim1/bsim1_dcauto1` (KnownDiff, known-diff)

Known difference: round-off (both simulators): the rsh=1e-9 instance puts a 1e9 S drain conductance on node d, so I(Vd) and I(Vb) carry one ulp of V(d) times 1e9 (LTspice -2^-23..-2^-21 A, ours 0); without Mrsh1/Mrsh2 both agree to 1e-9 (oracle); every device current agrees

- wave `run 1 I(Vb) nrms`: error 3.040e-2 > limit 5.0e-3. nrms 3.040e-2, max 6.081e-2 (scale 9.8671e-10, 4 pts)
- wave `run 1 I(Vb) max`: error 6.081e-2 > limit 5.0e-2. nrms 3.040e-2, max 6.081e-2 (scale 9.8671e-10, 4 pts)
- wave `run 1 I(Vd) nrms`: error 5.728e-1 > limit 5.0e-3. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)
- wave `run 1 I(Vd) max`: error 1.000e0 > limit 5.0e-2. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)

### `coverage/models/bsim2/bsim2_ac` (KnownDiff, known-diff)

Known difference: unsupported: LTspice BSIM2 small-signal currents have terms a quasi-static charge model does not: the real parts of I(Vg) and I(Vb) grow as f^2 (-1.9e-11 A and +3.7e-13 A per device at 1 GHz) and Im I(Vb) is -2.2e-23 F x w with the drain held, where the BSIM2 charge model has Cbg = Cbd = 0 in saturation (eta=0); see answers.md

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

### `coverage/models/bsim4/bsim4_dc12` (KnownDiff, known-diff)

Known difference: small-diff (LTspice convergence): only at Vd=0.5 V, Vg=0 does LTspice give Is(Mrsh1/2) 4.311e-13 A (ours 4.952e-13, the other 6 points agree to 1e-17 A); the same device in an .op at Vd=0.5 V, or swept in 0.25 V steps, gives 4.952e-13 in LTspice too (oracle, answers.md), so its 0.5 V step from Vd=0 stops on an unconverged point

- wave `run 1 Id(Mrsh1) nrms`: error 6.900e-3 > limit 5.0e-3. nrms 6.900e-3, max 1.825e-2 (scale 3.5121e-12, 7 pts)
- wave `run 1 Id(Mrsh2) nrms`: error 6.899e-3 > limit 5.0e-3. nrms 6.899e-3, max 1.825e-2 (scale 3.5121e-12, 7 pts)
- wave `run 1 Is(Mrsh1) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mrsh1) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mrsh2) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mrsh2) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)

### `coverage/models/bsim4/bsim4_dc13` (KnownDiff, known-diff)

Known difference: small-diff (LTspice convergence): only at Vd=0.5 V, Vg=0 does LTspice give Is(Mipnrd2) 4.311e-13 A (ours 4.952e-13); its own .op at that point, or a sweep in 0.25 V steps, gives 4.952e-13 (oracle, answers.md); same as bsim4_dc12

- wave `run 1 Id(Mipnrd1) nrms`: error 6.899e-3 > limit 5.0e-3. nrms 6.899e-3, max 1.825e-2 (scale 3.5122e-12, 7 pts)
- wave `run 1 Id(Mipnrd2) nrms`: error 6.899e-3 > limit 5.0e-3. nrms 6.899e-3, max 1.825e-2 (scale 3.5121e-12, 7 pts)
- wave `run 1 Is(Mipnrd1) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mipnrd1) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mipnrd2) nrms`: error 2.423e-2 > limit 5.0e-3. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)
- wave `run 1 Is(Mipnrd2) max`: error 6.411e-2 > limit 5.0e-2. nrms 2.423e-2, max 6.411e-2 (scale 1.0000e-12, 7 pts)

### `coverage/models/diode/diode_tran_tt` (KnownDiff, known-diff)

Known difference: small-diff: reverse-recovery snap-off, compared by edge timing; V(ntt2) nrms 7.9e-3 (limit 5e-3) since the backward-Euler restart on charge-current ringing (diode/trr_ring) also fires on the tt=1n diode just after the 200 ns edge (decaying ringing of 0.9 mA). Without that restart this case passes and trr_ring fails

- wave `V(ntt2) nrms`: error 7.942e-3 > limit 5.0e-3. nrms 7.942e-3, max 2.963e-1 (scale 2.0690e0, 1056 pts)

### `coverage/models/ekv/ekv_dcauto1` (KnownDiff, known-diff)

Known difference: wrong-result: I(Vd) is not minus the sum of the reported Id(M) in LTspice (1.1e-10 vs 5.9e-10 A at Vd=3 V, 121 devices; every Id(M) agrees): its drain-junction gmin is in Id but not in the circuit

- wave `run 1 I(Vd) nrms`: error 2.718e0 > limit 5.0e-3. nrms 2.718e0, max 4.360e0 (scale 1.1027e-10, 4 pts)
- wave `run 1 I(Vd) max`: error 4.360e0 > limit 5.0e-2. nrms 2.718e0, max 4.360e0 (scale 1.1027e-10, 4 pts)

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

### `coverage/models/igbt/igbt_noise_kf` (KnownDiff, known-diff)

Known difference: small-diff: kf=1e-16 (near-off device): small-signal gain 10% low below 1 kHz and 5% high above 10 kHz (off-state capacitances, see ENGINE-STATUS); the noise vectors match

- wave `run 1 gain nrms`: error 4.171e-2 > limit 5.0e-3. nrms 4.171e-2, max 1.654e-1 (scale 3.7315e-3, 26 pts)
- wave `run 1 gain max`: error 1.654e-1 > limit 5.0e-2. nrms 4.171e-2, max 1.654e-1 (scale 3.7315e-3, 26 pts)
- wave `run 2 gain nrms`: error 4.171e-2 > limit 5.0e-3. nrms 4.171e-2, max 1.654e-1 (scale 3.7315e-3, 26 pts)
- wave `run 2 gain max`: error 1.654e-1 > limit 5.0e-2. nrms 4.171e-2, max 1.654e-1 (scale 3.7315e-3, 26 pts)
- wave `run 3 gain nrms`: error 4.171e-2 > limit 5.0e-3. nrms 4.171e-2, max 1.654e-1 (scale 3.7315e-3, 26 pts)
- wave `run 3 gain max`: error 1.654e-1 > limit 5.0e-2. nrms 4.171e-2, max 1.654e-1 (scale 3.7315e-3, 26 pts)
- op `I(Rc)`: error 1.063e-3 > limit 1.0e-3. ours 0.00000024872197073477765+0i vs LTspice 0.00000024898778075765906+0i
- op `I(Vcc)`: error 1.063e-3 > limit 1.0e-3. ours -0.00000024872197075965776+0i vs LTspice -0.00000024898778075432837+0i
- op `Ic(Z1)`: error 1.063e-3 > limit 1.0e-3. ours 0.0000002487219691153427+0i vs LTspice 0.00000024898778197477955+0i
- op `Id(m1:Z1)`: error 4.429e-2 > limit 1.0e-3. ours 0.000000000019786039171000002+0i vs LTspice -0.00000000002563656931367564+0i
- op `Ie(Z1)`: error 1.063e-3 > limit 1.0e-3. ours -0.00000024872196911079404+0i vs LTspice -0.0000002489877819747795+0i
- op `Is(m1:Z1)`: error 4.429e-2 > limit 1.0e-3. ours -0.000000000019786039171000002+0i vs LTspice 0.00000000002563656931367564+0i

### `coverage/models/ltra/ltra_tran_ronly` (KnownDiff, known-diff)

Known difference: wrong-result (LTspice anomaly): with an RC-only LTRA line (L=0) on the shared input node LTspice holds every output near 0 (1e-6 V, the RLC base line too), as if the RC line shorted the input; LTspice also diverges on RC lines alone (ltra/ltra_rc); tspice gives the RLC line its normal 0.2 V

- wave `V(obase) nrms`: error 1.008e5 > limit 5.0e-3. nrms 1.008e5, max 2.069e5 (scale 1.6103e-6, 119 pts)
- wave `V(obase) max`: error 2.069e5 > limit 5.0e-2. nrms 1.008e5, max 2.069e5 (scale 1.6103e-6, 119 pts)
- wave `V(oronly0) nrms`: error 4.054e2 > limit 5.0e-3. nrms 4.054e2, max 8.324e2 (scale 4.0021e-4, 119 pts)
- wave `V(oronly0) max`: error 8.324e2 > limit 5.0e-2. nrms 4.054e2, max 8.324e2 (scale 4.0021e-4, 119 pts)

### `coverage/models/mos2/mos2_tran_cgdo` (KnownDiff, known-diff)

Known difference: wrong-result: trapezoidal ringing on the drain after turn-off (Qd constant, the companion current alternates); its amplitude and the 0.5 ns grid it is sampled on depend on the Newton iterates at the edge, so a few-ps time shift fails the interpolated nrms. A single device (one MOS per circuit) follows LTspice's grid exactly

- wave `V(dbase) nrms`: error 4.363e-2 > limit 2.0e-2. nrms 4.363e-2, max 6.349e-2 (scale 5.2821e0, 1052 pts)

### `coverage/models/mos2/mos2_tran_cgso` (KnownDiff, known-diff)

Known difference: wrong-result: trapezoidal ringing on the drain after turn-off (Qd constant, the companion current alternates); its amplitude and the 0.5 ns grid it is sampled on depend on the Newton iterates at the edge, so a few-ps time shift fails the interpolated nrms. A single device (one MOS per circuit) follows LTspice's grid exactly

- wave `V(dbase) nrms`: error 2.429e-2 > limit 2.0e-2. nrms 2.429e-2, max 5.335e-2 (scale 5.2514e0, 1063 pts)
- wave `V(dcgso0) nrms`: error 4.858e-2 > limit 2.0e-2. nrms 4.858e-2, max 1.276e-1 (scale 5.4120e0, 1063 pts)
- wave `V(dcgso1) nrms`: error 3.340e-2 > limit 2.0e-2. nrms 3.340e-2, max 6.765e-2 (scale 5.0239e0, 1063 pts)

### `coverage/models/mos2/mos2_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: trapezoidal ringing on the drain after turn-off (Qd constant, the companion current alternates); its amplitude and the 0.5 ns grid it is sampled on depend on the Newton iterates at the edge, so a few-ps time shift fails the interpolated nrms. A single device (one MOS per circuit) follows LTspice's grid exactly

- wave `V(dbase) nrms`: error 2.809e-2 > limit 2.0e-2. nrms 2.809e-2, max 4.500e-2 (scale 5.0155e0, 1063 pts)
- wave `V(dtox0) nrms`: error 7.424e-2 > limit 2.0e-2. nrms 7.424e-2, max 3.682e-1 (scale 6.1182e0, 1063 pts)
- wave `V(dtox1) nrms`: error 2.592e-2 > limit 2.0e-2. nrms 2.592e-2, max 1.779e-1 (scale 5.6183e0, 1063 pts)

### `coverage/models/mos3/mos3_tran_cgdo` (KnownDiff, known-diff)

Known difference: wrong-result: trapezoidal ringing on the drain after turn-off (Qd constant, the companion current alternates); its amplitude and the 0.5 ns grid it is sampled on depend on the Newton iterates at the edge, so a few-ps time shift fails the interpolated nrms. A single device (one MOS per circuit) follows LTspice's grid exactly

- wave `V(dbase) nrms`: error 4.363e-2 > limit 2.0e-2. nrms 4.363e-2, max 6.349e-2 (scale 5.2821e0, 1052 pts)

### `coverage/models/mos3/mos3_tran_cgso` (KnownDiff, known-diff)

Known difference: wrong-result: trapezoidal ringing on the drain after turn-off (Qd constant, the companion current alternates); its amplitude and the 0.5 ns grid it is sampled on depend on the Newton iterates at the edge, so a few-ps time shift fails the interpolated nrms. A single device (one MOS per circuit) follows LTspice's grid exactly

- wave `V(dbase) nrms`: error 2.429e-2 > limit 2.0e-2. nrms 2.429e-2, max 5.335e-2 (scale 5.2514e0, 1063 pts)
- wave `V(dcgso0) nrms`: error 4.858e-2 > limit 2.0e-2. nrms 4.858e-2, max 1.276e-1 (scale 5.4120e0, 1063 pts)
- wave `V(dcgso1) nrms`: error 3.340e-2 > limit 2.0e-2. nrms 3.340e-2, max 6.765e-2 (scale 5.0239e0, 1063 pts)

### `coverage/models/mos3/mos3_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: trapezoidal ringing on the drain after turn-off (Qd constant, the companion current alternates); its amplitude and the 0.5 ns grid it is sampled on depend on the Newton iterates at the edge, so a few-ps time shift fails the interpolated nrms. A single device (one MOS per circuit) follows LTspice's grid exactly

- wave `V(dbase) nrms`: error 2.809e-2 > limit 2.0e-2. nrms 2.809e-2, max 4.500e-2 (scale 5.0155e0, 1063 pts)
- wave `V(dtox0) nrms`: error 7.424e-2 > limit 2.0e-2. nrms 7.424e-2, max 3.682e-1 (scale 6.1182e0, 1063 pts)
- wave `V(dtox1) nrms`: error 2.592e-2 > limit 2.0e-2. nrms 2.592e-2, max 1.779e-1 (scale 5.6183e0, 1063 pts)

### `coverage/models/mos6/mos6_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: MOS6 Meyer transient with tox: a single device leaves LTspice's grid at the first edge step (h 5.524492e-11 vs 5.524474e-11, then V 1e-5 apart) whatever the predictor or the set of charges in the step control; the four-device bench then drifts

- wave `V(dtox0) nrms`: error 2.640e-1 > limit 2.0e-2. nrms 2.640e-1, max 5.677e-1 (scale 6.9501e0, 1088 pts)
- wave `V(dtox1) nrms`: error 1.221e-1 > limit 2.0e-2. nrms 1.221e-1, max 2.618e-1 (scale 5.8691e0, 1088 pts)
- wave `V(dtox2) nrms`: error 2.274e-2 > limit 2.0e-2. nrms 2.274e-2, max 1.093e-1 (scale 5.2824e0, 1088 pts)

### `coverage/models/sw/sw_tran_lser` (KnownDiff, known-diff)

Known difference: small-diff: SW Lser: LTspice steps over the rising Vt crossing at 0.5 ms without locating it (point 0.48 ns past it), so its Lser=1u rings 100x less than ours after turn-on; the turn-off ringing matches

- wave `V(nlser1) nrms`: error 1.017e-1 > limit 2.0e-2. nrms 1.017e-1, max 8.346e-1 (scale 1.0010e0, 2027 pts)
- edge `V(nlser1)`: error inf > limit 0.0e0. 506 edges vs LTspice 0 at level 0; max dt 0.000e0, mean 0.000e0 of span

### `coverage/models/sw/sw_tran_vh` (KnownDiff, known-diff)

Known difference: small-diff: SW vh=0.5: control reaches exactly vt+vh=1 V at 0.6 ms; LTspice turns on there, ours a step later

- wave `V(nvh2) nrms`: error 2.225e-2 > limit 2.0e-2. nrms 2.225e-2, max 9.632e-1 (scale 9.9900e-1, 2027 pts)

### `coverage/models/types/types_igbt` (KnownDiff, known-diff)

Known difference: small-diff: reverse-biased IGBT leakage (Vc<0 for NIGBT, Vc>0 for PIGBT): LTspice draws about 1.1e-9 S x V (proportional to area, Nb, Mun/Wb; not gmin), ours about 1e-12 S

- wave `run 1 Ic(Z1) nrms`: error 3.354e-2 > limit 5.0e-3. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 1 Ic(Z1) max`: error 7.948e-2 > limit 5.0e-2. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 2 Ic(Z1) nrms`: error 3.354e-2 > limit 5.0e-3. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 2 Ic(Z1) max`: error 7.948e-2 > limit 5.0e-2. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 3 Ic(Z1) nrms`: error 3.354e-2 > limit 5.0e-3. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 3 Ic(Z1) max`: error 7.948e-2 > limit 5.0e-2. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 4 Ic(Z1) nrms`: error 3.354e-2 > limit 5.0e-3. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 4 Ic(Z1) max`: error 7.948e-2 > limit 5.0e-2. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 5 Ic(Z2) nrms`: error 5.237e-2 > limit 5.0e-3. nrms 5.237e-2, max 2.239e-1 (scale 2.0871e-7, 31 pts)
- wave `run 5 Ic(Z2) max`: error 2.239e-1 > limit 5.0e-2. nrms 5.237e-2, max 2.239e-1 (scale 2.0871e-7, 31 pts)
- wave `run 6 Ic(Z2) nrms`: error 3.354e-2 > limit 5.0e-3. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)
- wave `run 6 Ic(Z2) max`: error 7.948e-2 > limit 5.0e-2. nrms 3.354e-2, max 7.948e-2 (scale 2.0871e-7, 31 pts)

### `coverage/models/types/types_jfet_mesfet` (KnownDiff, known-diff)

Known difference: small-diff (LTspice convergence): at Vg=0, Vds=0 (every terminal at 0 V) LTspice reports Is(J1)=2.9 mA, Id=-3.1 mA, Ig=0.27 mA (Is(Z1) 7.7 mA), ours 0; LTspice's own .op of the same circuit at that point gives 0 for all of them (oracle, answers.md)

- wave `run 4 Is(J1) nrms`: error 1.351e-1 > limit 5.0e-3. nrms 1.351e-1, max 6.754e-1 (scale 4.2545e-3, 25 pts)
- wave `run 4 Is(J1) max`: error 6.754e-1 > limit 5.0e-2. nrms 1.351e-1, max 6.754e-1 (scale 4.2545e-3, 25 pts)
- wave `run 4 Is(Z1) nrms`: error 1.498e-1 > limit 5.0e-3. nrms 1.498e-1, max 7.491e-1 (scale 1.0261e-2, 25 pts)
- wave `run 4 Is(Z1) max`: error 7.491e-1 > limit 5.0e-2. nrms 1.498e-1, max 7.491e-1 (scale 1.0261e-2, 25 pts)

### `coverage/models/vbic/vbic_ac5` (KnownDiff, known-diff)

Known difference: small-diff: the .ac substrate current Is (gmin across the reverse-biased substrate junction, 1e-10 A) of the m=7 instance is 1.7% lower in LTspice (m=2: 0.2%); the other currents, including those of area instances, agree

- wave `Is(Qipm2) nrms`: error 1.472e-2 > limit 5.0e-3. nrms 1.472e-2, max 1.682e-2 (scale 9.9577e-11, 19 pts)

### `coverage/models/vbic/vbic_dc1` (KnownDiff, known-diff)

Known difference: small-diff (LTspice convergence): is=1e-13 at Vc=5 V, Vb=1.1 and 1.2 V: LTspice Ic is not monotonic (0.3092, 0.3056, 0.3121 A) where tspice gives 0.3115, 0.3121, 0.3121 A; the points before and after agree to 1e-14

- wave `run 3 Ic(Qis2) nrms`: error 6.711e-3 > limit 5.0e-3. nrms 6.711e-3, max 2.100e-2 (scale 3.1215e-1, 11 pts)
- wave `run 3 Ie(Qis2) nrms`: error 6.640e-3 > limit 5.0e-3. nrms 6.640e-3, max 2.078e-2 (scale 3.1515e-1, 11 pts)

### `coverage/models/vdmos/vdmos_temp1` (KnownDiff, known-diff)

Known difference: small-diff: gate current I(Vg) at fA noise level (1e-14) differs

- wave `run 2 I(Vg) nrms`: error 6.021e-3 > limit 5.0e-3. nrms 6.021e-3, max 1.732e-2 (scale 1.0000e-12, 21 pts)

### `diode/extras_tran` (KnownDiff, known-diff)

Known difference: reverse-recovery snap: edges agree in count but V(a) lands 0.7 ns (8.9e-5 of span) apart and nrms is 9e-3. Not inferable: LTspice's stored-charge recovery is itself unstable here (the same diode without Cjo rings after the snap, V(a) swinging -6..-9 V, and with 0.1 ns steps sits at -12.4 V with +88 mA forward current), so its edge timing depends on numerical ringing

- wave `V(a) nrms`: error 1.075e-2 > limit 5.0e-3. nrms 1.075e-2, max 8.054e-1 (scale 6.1310e0, 1118 pts)
- wave `V(a) max`: error 8.054e-1 > limit 5.0e-2. nrms 1.075e-2, max 8.054e-1 (scale 6.1310e0, 1118 pts)
- wave `I(D1) nrms`: error 7.725e-3 > limit 5.0e-3. nrms 7.725e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(D1) max`: error 5.787e-1 > limit 5.0e-2. nrms 7.725e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(R1) nrms`: error 7.725e-3 > limit 5.0e-3. nrms 7.725e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(R1) max`: error 5.787e-1 > limit 5.0e-2. nrms 7.725e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) nrms`: error 7.725e-3 > limit 5.0e-3. nrms 7.725e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) max`: error 5.787e-1 > limit 5.0e-2. nrms 7.725e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)

### `library/RB085BM-90` (KnownDiff, known-diff)

Known difference: capacitance-ramp current I(Vct): trapezoidal ringing, nrms 5.04e-3 vs 5e-3; .meas agree

- wave `I(Vct) nrms`: error 5.045e-3 > limit 5.0e-3. nrms 5.045e-3, max 2.506e-2 (scale 9.4913e-5, 2050 pts)

### `library/RRD20TJ10S` (KnownDiff, known-diff)

Known difference: leakage at VR = 1000 V, 0.9 x BV: 2.4% difference in the breakdown tail (docs/parity/engine-todo.md)

- meas `ir`: error 2.419e-2 > limit 1.0e-3. ours -0.0000000010483098833447002+0i vs LTspice -0.0000000010990950163098735+0i
- meas `irv`: error 2.419e-2 > limit 1.0e-3. ours 0.0000000010483098833447002+0i vs LTspice 0.0000000010990950163098735+0i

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

- wave `I(Rb) nrms`: error 1.933e-2 > limit 5.0e-3. nrms 1.933e-2, max 2.552e-2 (scale 5.5697e-5, 321 pts)
- wave `I(Vin) nrms`: error 1.933e-2 > limit 5.0e-3. nrms 1.933e-2, max 2.574e-2 (scale 5.5689e-5, 321 pts)
- wave `Ib(Q1) nrms`: error 3.560e-2 > limit 5.0e-3. nrms 3.560e-2, max 7.717e-2 (scale 5.4767e-5, 321 pts)
- wave `Ib(Q1) max`: error 7.717e-2 > limit 5.0e-2. nrms 3.560e-2, max 7.717e-2 (scale 5.4767e-5, 321 pts)


## All tests

| Test | Tier | Status | Checks | Worst check |
|---|---|---|---:|---|
| `analysis/ac_lin` | Tolerance | pass | 39 | meas `gmin` 2.12e-12 (limit 1e-3) |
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
| `behavioral/adev_counter` | Tolerance | pass | 21 | wave `V(p2) nrms` 2.26e-11 (limit 5e-2) |
| `behavioral/adev_flop_op` | Tolerance | pass | 75 | op `I7(A6)` 2.22e-7 (limit 1e-3) |
| `behavioral/adev_ota_limits` | Tolerance | pass | 9 | wave `V(o3) nrms` 6.32e-5 (limit 5e-3) |
| `behavioral/adev_ota_noise` | Tolerance | pass | 45 | wave `v(R2) nrms` 3.72e-8 (limit 5e-3) |
| `behavioral/adev_phasedet` | Tolerance | pass | 27 | wave `V(r) max` 8.39e-5 (limit 5e-2) |
| `behavioral/adev_srflop_schmitt` | Tolerance | pass | 24 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `behavioral/adev_threshold` | Tolerance | pass | 44 | op `V(o6)` 4.75e-8 (limit 1e-3) |
| `behavioral/adev_trise_ac` | Tolerance | pass | 88 | op `V(o3)` 9.78e-4 (limit 1e-3) |
| `behavioral/adev_trise_inertial` | Tolerance | pass | 19 | wave `V(y3) nrms` 6.44e-4 (limit 5e-3) |
| `behavioral/adev_trise_load` | Tolerance | pass | 84 | op `V(o11)` 9.74e-4 (limit 1e-3) |
| `behavioral/bsrc_ac_dynamic` | Tolerance | pass | 65 | wave `V(dl) nrms` 3.89e-15 (limit 5e-3) |
| `behavioral/bsrc_dc` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.59e-4 (limit 5e-3) |
| `behavioral/bsrc_idtmod` | Tolerance | pass | 12 | wave `V(f) nrms` 1.74e-4 (limit 5e-3) |
| `behavioral/bsrc_kcl_steep` | Tolerance | pass | 9 | wave `I(Bsh) nrms` 6.88e-4 (limit 5e-3) |
| `behavioral/bsrc_noise_sense_only` | KnownDiff | known-diff | 5 | struct `raw vectors` inf (limit 0e0) |
| `behavioral/bsrc_power` | Tolerance | pass | 27 | wave `V(c) nrms` 1.34e-5 (limit 5e-3) |
| `behavioral/bsrc_quasistatic` | Tolerance | pass | 45 | wave `V(c) max` 4.40e-3 (limit 5e-2) |
| `behavioral/bsrc_timefuncs` | Tolerance | pass | 71 | wave `V(y) max` 1.50e-4 (limit 5e-2) |
| `behavioral/bsrc_tran` | Tolerance | pass | 38 | wave `I(B2) max` 2.73e-2 (limit 5e-2) |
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
| `bsim3/dc_mobmod` | Tolerance | pass | 265 | wave `run 5 Id(M1) nrms` 1.10e-15 (limit 5e-3) |
| `bsim3/noise` | Tolerance | pass | 86 | wave `v(M2.1overf) nrms` 1.03e-6 (limit 5e-3) |
| `bsim3/series_res` | Tolerance | pass | 113 | wave `run 1 Is(M6) nrms` 7.61e-14 (limit 5e-3) |
| `bsim3/temp` | Tolerance | pass | 321 | wave `run 7 I(Edp) nrms` 1.67e-12 (limit 5e-3) |
| `bsim3/tran` | Tolerance | pass | 72 | wave `Ib(MP2) nrms` 6.49e-5 (limit 5e-3) |
| `bsim4/ac_caps` | Tolerance | pass | 3694 | wave `run 29 V(d6) nrms` 1.57e-4 (limit 5e-3) |
| `bsim4/binning_stress` | Tolerance | pass | 193 | wave `run 5 Is(M3) nrms` 4.81e-16 (limit 5e-3) |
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
| `controlled/transformer` | Tolerance | pass | 34 | meas `vs` 5.63e-14 (limit 1e-3) |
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
| `coverage/directives/dc_meas_when_stepped` | Tolerance | pass | 25 | wave `run 2 I(V1) nrms` 6.14e-17 (limit 5e-3) |
| `coverage/directives/dc_mixed` | Tolerance | pass | 65 | wave `run 3 I(R1) nrms` 2.90e-16 (limit 5e-3) |
| `coverage/directives/dc_neg` | Tolerance | pass | 17 | wave `I(R1) nrms` 3.45e-16 (limit 5e-3) |
| `coverage/directives/dc_nested2` | Tolerance | pass | 49 | wave `run 2 I(V1) nrms` 9.39e-17 (limit 5e-3) |
| `coverage/directives/dc_nested3` | Tolerance | pass | 89 | wave `run 2 I(V2) nrms` 8.49e-16 (limit 5e-3) |
| `coverage/directives/dc_oct` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.25e-16 (limit 5e-3) |
| `coverage/directives/dc_temp` | Tolerance | pass | 9 | wave `I(D1) nrms` 8.28e-4 (limit 5e-3) |
| `coverage/directives/end_ignored` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_brace_quote` | Tolerance | pass | 3 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_bsrc_half` | Tolerance | pass | 19 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_bsrc_idtmod` | Tolerance | pass | 9 | wave `V(im) nrms` 8.76e-15 (limit 5e-3) |
| `coverage/directives/expr_bsrc_math` | Exact | pass | 79 | op `V(b06)` 2.12e-16 (limit 1e-9) |
| `coverage/directives/expr_bsrc_prec` | Exact | pass | 59 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_bsrc_random` | KnownDiff | known-diff | 21 | op `V(r3)` 3.83e8 (limit 1e-3) |
| `coverage/directives/expr_bsrc_round` | Exact | pass | 73 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_bsrc_smallsig` | Tolerance | pass | 21 | op `V(a)` 2.22e-16 (limit 1e-3) |
| `coverage/directives/expr_bsrc_time` | Tolerance | pass | 63 | wave `V(dd) nrms` 1.48e-4 (limit 2e-3) |
| `coverage/directives/expr_e_table` | Tolerance | pass | 5 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_func` | Exact | pass | 17 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/expr_laplace_caret` | Tolerance | pass | 20 | wave `V(o2) nrms` 1.29e-16 (limit 5e-3) |
| `coverage/directives/expr_meas_ac` | Tolerance | pass | 29 | meas `mn` 8.59e-15 (limit 1e-3) |
| `coverage/directives/expr_meas_table` | Tolerance | pass | 14 | wave `I(V1) nrms` 3.28e-17 (limit 5e-3) |
| `coverage/directives/expr_meas_trig` | Tolerance | pass | 23 | meas `t1` 1.99e-16 (limit 1e-3) |
| `coverage/directives/expr_meas_wave` | Tolerance | pass | 31 | wave `I(V1) nrms` 3.28e-17 (limit 5e-3) |
| `coverage/directives/expr_param_clamp` | Tolerance | pass | 15 | op `V(n05)` 6.88e-15 (limit 1e-3) |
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
| `coverage/directives/ic_op` | Tolerance | pass | 30 | wave `I(C1) max` 7.21e-10 (limit 5e-2) |
| `coverage/directives/ic_subckt_node` | Tolerance | pass | 12 | wave `Ix(x1:in) nrms` 2.98e-15 (limit 5e-3) |
| `coverage/directives/ic_vdiff` | Tolerance | pass | 36 | wave `I(C1) max` 1.20e-8 (limit 5e-2) |
| `coverage/directives/include_lib` | Tolerance | pass | 9 | op `I(D1)` 2.24e-7 (limit 1e-3) |
| `coverage/directives/ind_flux_rser` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/keepnode_backanno` | Tolerance | pass | 17 | op `V(b)` 1.67e-16 (limit 1e-3) |
| `coverage/directives/lib_squote` | Tolerance | pass | 4 | op `I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/lib_step` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/loadbias` | Tolerance | pass | 10 | op `I(B1)` 6.80e-14 (limit 1e-3) |
| `coverage/directives/machine_abbrev` | Tolerance | pass | 27 | wave `V(q) nrms` 1.78e-8 (limit 5e-3) |
| `coverage/directives/machine_counter` | Tolerance | pass | 27 | wave `I(R2) max` 4.28e-7 (limit 5e-2) |
| `coverage/directives/machine_min` | Tolerance | pass | 9 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/machine_selfloop` | Tolerance | pass | 24 | wave `I(R1) max` 6.99e-8 (limit 5e-2) |
| `coverage/directives/machine_state_out` | Tolerance | pass | 15 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/meas_dc` | Tolerance | pass | 17 | meas `ig` 5.26e-7 (limit 1e-3) |
| `coverage/directives/meas_op` | Tolerance | pass | 9 | meas `pp` 0.00e0 (limit 1e-3) |
| `coverage/directives/meas_td_exact` | Tolerance | pass | 15 | wave `V(in) nrms` 1.28e-15 (limit 5e-3) |
| `coverage/directives/meas_tf` | Tolerance | pass | 11 | meas `g` 0.00e0 (limit 1e-3) |
| `coverage/directives/meas_tf_hash` | Tolerance | pass | 10 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/meas_tran_forms` | Tolerance | pass | 31 | meas `r1` 2.58e-13 (limit 1e-3) |
| `coverage/directives/meas_when_endpoint` | Tolerance | pass | 8 | meas `vx` 0.00e0 (limit 1e-3) |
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
| `coverage/directives/opt_cshunt` | Tolerance | pass | 18 | wave `I(R2) nrms` 3.28e-12 (limit 5e-3) |
| `coverage/directives/opt_cshuntintern` | Tolerance | pass | 18 | wave `I(R1) nrms` 4.87e-5 (limit 5e-3) |
| `coverage/directives/opt_cshuntintern_dev_ac` | Tolerance | pass | 77 | wave `V(vcc) nrms` 5.06e-6 (limit 5e-3) |
| `coverage/directives/opt_cshuntintern_dev_tran` | Tolerance | pass | 78 | wave `I(Rc) nrms` 8.34e-5 (limit 5e-3) |
| `coverage/directives/opt_cshuntintern_dev_tran2` | Tolerance | pass | 183 | wave `Ig(M1) nrms` 9.35e-6 (limit 5e-3) |
| `coverage/directives/opt_defwl` | Tolerance | pass | 15 | op `I(V3)` 5.90e-16 (limit 1e-3) |
| `coverage/directives/opt_extra_accepted` | Tolerance | pass | 21 | wave `I(C1) nrms` 2.78e-15 (limit 5e-3) |
| `coverage/directives/opt_extra_defaults` | Tolerance | pass | 21 | wave `I(D1) nrms` 8.43e-4 (limit 5e-3) |
| `coverage/directives/opt_gfarad` | Tolerance | pass | 5 | op `I(R1)` 2.12e-16 (limit 1e-3) |
| `coverage/directives/opt_gfarad_default` | Tolerance | pass | 9 | op `I(R1)` 2.12e-16 (limit 1e-3) |
| `coverage/directives/opt_gfarad_gmin` | Tolerance | pass | 5 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_gfarad_small` | Tolerance | pass | 5 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_gfloat_default` | Tolerance | pass | 10 | op `V(d)` 2.50e-9 (limit 1e-3) |
| `coverage/directives/opt_gfloat_isrc` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_gfloat_value` | Tolerance | pass | 4 | op `V(a)` 1.16e-16 (limit 1e-3) |
| `coverage/directives/opt_gmin` | Tolerance | pass | 14 | op `I(D1)` 1.25e-6 (limit 1e-3) |
| `coverage/directives/opt_gminsteps_dc` | Tolerance | pass | 11 | wave `I(D1) nrms` 3.30e-4 (limit 5e-3) |
| `coverage/directives/opt_gshunt` | Tolerance | pass | 9 | op `V(c)` 1.11e-16 (limit 1e-3) |
| `coverage/directives/opt_induc_default` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_log_flags` | Tolerance | pass | 21 | wave `I(D1) nrms` 8.43e-4 (limit 5e-3) |
| `coverage/directives/opt_maxstep` | Tolerance | pass | 19 | wave `I(C1) nrms` 3.54e-15 (limit 5e-3) |
| `coverage/directives/opt_meascplxfmt` | Tolerance | pass | 19 | meas `gm` 1.31e-16 (limit 1e-3) |
| `coverage/directives/opt_method_gear` | Tolerance | pass | 30 | wave `I(C1) nrms` 5.40e-15 (limit 2e-2) |
| `coverage/directives/opt_method_modtrap` | Tolerance | pass | 30 | wave `V(a) max` 5.81e-2 (limit 1e-1) |
| `coverage/directives/opt_method_trap` | Tolerance | pass | 30 | wave `I(C1) max` 3.79e-14 (limit 1e-1) |
| `coverage/directives/opt_misc_accepted` | Tolerance | pass | 21 | wave `I(C1) nrms` 2.78e-15 (limit 5e-3) |
| `coverage/directives/opt_noopiter` | Tolerance | pass | 6 | op `V(b)` 5.65e-8 (limit 1e-3) |
| `coverage/directives/opt_numdgt_low` | Tolerance | pass | 19 | op `I(V1)` 3.57e-8 (limit 1e-3) |
| `coverage/directives/opt_op_flags` | Tolerance | pass | 14 | op `V(e)` 5.93e-8 (limit 1e-3) |
| `coverage/directives/opt_option_singular` | Tolerance | pass | 4 | op `I(D1)` 7.82e-6 (limit 1e-3) |
| `coverage/directives/opt_plotwinsize` | Tolerance | pass | 18 | wave `I(C1) nrms` 3.03e-14 (limit 1e-2) |
| `coverage/directives/opt_referencenode` | Tolerance | pass | 6 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_spaced` | Tolerance | pass | 4 | op `I(D1)` 1.34e-5 (limit 1e-3) |
| `coverage/directives/opt_temp_tnom` | Tolerance | pass | 7 | op `I(D2)` 2.18e-5 (limit 1e-3) |
| `coverage/directives/opt_thev_induc` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_tolerances` | Tolerance | pass | 27 | wave `I(C1) max` 3.32e-3 (limit 5e-2) |
| `coverage/directives/opt_topologycheck0` | Tolerance | pass | 10 | op `I(V1)` 5.00e-13 (limit 1e-3) |
| `coverage/directives/opt_topologycheck0_isrc` | Tolerance | pass | 18 | op `I(V2)` 1.50e-12 (limit 1e-3) |
| `coverage/directives/param_step_expr` | Tolerance | pass | 13 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/save_multi` | Tolerance | pass | 12 | wave `I(C1) nrms` 9.66e-15 (limit 5e-3) |
| `coverage/directives/savebias_run` | Tolerance | pass | 6 | op `V(b)` 5.57e-8 (limit 1e-3) |
| `coverage/directives/step_dc` | Tolerance | pass | 21 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/step_dec` | Tolerance | pass | 43 | op `run 1 I(V1)` 1.19e-15 (limit 1e-3) |
| `coverage/directives/step_file` | Tolerance | pass | 25 | op `run 2 I(V1)` 1.45e-13 (limit 1e-3) |
| `coverage/directives/step_lin` | Tolerance | pass | 25 | op `run 4 V(out)` 1.94e-16 (limit 1e-3) |
| `coverage/directives/step_list_sorted` | Tolerance | pass | 40 | wave `run 2 I(V1) max` 1.63e-16 (limit 5e-2) |
| `coverage/directives/step_meas` | Tolerance | pass | 49 | meas `t50 step 3` 2.14e-14 (limit 1e-3) |
| `coverage/directives/step_model` | Tolerance | pass | 13 | op `run 1 I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/step_nested3` | Tolerance | pass | 61 | wave `run 5 V(in) nrms` 1.38e-16 (limit 5e-3) |
| `coverage/directives/step_oct` | Tolerance | pass | 49 | op `run 4 V(out)` 2.13e-16 (limit 1e-3) |
| `coverage/directives/step_source` | Tolerance | pass | 22 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/step_temp` | Tolerance | pass | 17 | op `run 4 I(D1)` 3.38e-5 (limit 1e-3) |
| `coverage/directives/subckt_ic` | Tolerance | pass | 36 | wave `Ix(x3:out) max` 1.28e-9 (limit 5e-2) |
| `coverage/directives/subckt_nested_def` | Tolerance | pass | 6 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/subckt_nodeset` | Tolerance | pass | 13 | op `V(q2)` 6.01e-8 (limit 1e-3) |
| `coverage/directives/subckt_param_scope` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/subckt_params` | Tolerance | pass | 15 | op `Ix(x4:out)` 1.08e-10 (limit 1e-3) |
| `coverage/directives/subckt_strname` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/temp_list` | Tolerance | pass | 19 | op `run 3 I(D1)` 3.38e-5 (limit 1e-3) |
| `coverage/directives/temp_single` | Tolerance | pass | 6 | op `I(D1)` 1.94e-5 (limit 1e-3) |
| `coverage/directives/temp_tran` | Tolerance | pass | 29 | wave `run 2 I(D1) max` 2.44e-5 (limit 5e-2) |
| `coverage/directives/tf_isrc` | Tolerance | pass | 11 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/tf_nonlin` | Tolerance | pass | 13 | tf `transfer_function` 3.03e-6 (limit 1e-3) |
| `coverage/directives/tf_vdiff` | Tolerance | pass | 13 | tf `V1#input_impedance` 4.23e-16 (limit 1e-3) |
| `coverage/directives/tran_convreport` | Tolerance | pass | 18 | wave `I(C1) nrms` 1.47e-15 (limit 5e-3) |
| `coverage/directives/tran_meas_tstart` | Tolerance | pass | 21 | meas `av` 5.97e-13 (limit 1e-3) |
| `coverage/directives/tran_modifiers_mixed` | Tolerance | pass | 12 | wave `I(C1) max` 2.69e-10 (limit 5e-2) |
| `coverage/directives/tran_onearg` | Tolerance | pass | 18 | wave `I(C1) max` 8.09e-14 (limit 5e-2) |
| `coverage/directives/tran_startup` | Tolerance | pass | 27 | wave `I(C1) nrms` 3.00e-14 (limit 5e-3) |
| `coverage/directives/tran_tstart` | Tolerance | pass | 18 | wave `I(C1) nrms` 3.38e-15 (limit 5e-3) |
| `coverage/directives/tran_tstep0` | Tolerance | pass | 18 | wave `I(C1) nrms` 1.60e-15 (limit 5e-3) |
| `coverage/directives/tran_uic` | Tolerance | pass | 26 | wave `V(o3) nrms` 4.88e-5 (limit 5e-3) |
| `coverage/directives/tran_uic_vsrc` | Tolerance | pass | 12 | wave `V(out) nrms` 4.72e-14 (limit 5e-3) |
| `coverage/directives/wave_basic` | Tolerance | pass | 13 | wave `V(in) nrms` 7.53e-16 (limit 5e-3) |
| `coverage/elements/a_buf_tripdt` | Tolerance | pass | 31 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `coverage/elements/a_counter_op_high` | Tolerance | pass | 59 | wave `V(q1) max` 1.70e-2 (limit 5e-2) |
| `coverage/elements/a_dflop` | KnownDiff | known-diff | 33 | wave `I8(A1) max` 1.00e0 (limit 5e-2) |
| `coverage/elements/a_dflop_edge` | Tolerance | pass | 88 | wave `V(d) max` 1.13e-12 (limit 5e-2) |
| `coverage/elements/a_gate_timing` | KnownDiff | known-diff | 106 | wave `I8(A2) max` 1.00e0 (limit 5e-2) |
| `coverage/elements/a_gates_op` | Tolerance | pass | 71 | op `V(buf4)` 1.67e-16 (limit 1e-3) |
| `coverage/elements/a_misc_digital` | Tolerance | pass | 154 | wave `I8(A4) nrms` 3.83e-8 (limit 5e-3) |
| `coverage/elements/a_modulate` | Tolerance | pass | 33 | wave `V(out) nrms` 3.77e-5 (limit 5e-3) |
| `coverage/elements/a_ota` | Tolerance | pass | 11 | wave `V(o3) max` 1.94e-6 (limit 5e-2) |
| `coverage/elements/a_ota_clamp_dc` | Tolerance | pass | 3 | wave `V(o1) nrms` 6.61e-5 (limit 5e-3) |
| `coverage/elements/a_ota_extra` | Tolerance | pass | 36 | wave `I8(A2) nrms` 1.38e-7 (limit 5e-3) |
| `coverage/elements/a_ota_noise` | Tolerance | pass | 29 | meas `n1k` 1.26e-8 (limit 1e-3) |
| `coverage/elements/a_schmitt` | Tolerance | pass | 72 | wave `V(qb) max` 3.39e-14 (limit 5e-2) |
| `coverage/elements/a_varistor` | Tolerance | pass | 23 | wave `I8(A1) nrms` 1.78e-15 (limit 5e-3) |
| `coverage/elements/b_forms_op` | Tolerance | pass | 26 | op `V(br)` 1.80e-10 (limit 1e-3) |
| `coverage/elements/b_ic_ddt` | Tolerance | pass | 19 | wave `I(R1) nrms` 5.28e-14 (limit 5e-3) |
| `coverage/elements/b_ic_tran` | Tolerance | pass | 29 | wave `V(d) nrms` 1.48e-13 (limit 5e-3) |
| `coverage/elements/b_laplace_ac` | Tolerance | pass | 25 | meas `m1` 1.57e-16 (limit 1e-3) |
| `coverage/elements/b_laplace_tran` | Tolerance | pass | 24 | meas `v3` 9.45e-4 (limit 1e-3) |
| `coverage/elements/b_p_sweep` | Tolerance | pass | 7 | wave `I(V1) nrms` 4.28e-17 (limit 5e-3) |
| `coverage/elements/b_p_sweep2` | Tolerance | pass | 7 | wave `I(V1) nrms` 4.30e-17 (limit 5e-3) |
| `coverage/elements/b_tripdv` | Tolerance | pass | 19 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `coverage/elements/c_floating_isrc` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/c_ic_tran` | Tolerance | pass | 42 | meas `a1` 1.00e-6 (limit 1e-3) |
| `coverage/elements/c_lser_rlshunt` | Tolerance | pass | 29 | meas `b2` 2.02e-4 (limit 1e-3) |
| `coverage/elements/c_parasitics_ac` | Tolerance | pass | 25 | wave `V(b) nrms` 5.37e-15 (limit 5e-3) |
| `coverage/elements/c_q_expr` | Tolerance | pass | 30 | wave `I(C1) nrms` 6.57e-15 (limit 5e-3) |
| `coverage/elements/c_q_m` | Tolerance | pass | 29 | wave `I(C3) nrms` 9.65e-15 (limit 5e-3) |
| `coverage/elements/c_rpar_gfarad` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/c_temp_model` | Tolerance | pass | 21 | meas `vc` 1.57e-16 (limit 1e-3) |
| `coverage/elements/d_instance` | Tolerance | pass | 19 | op `V(f)` 4.12e-5 (limit 1e-3) |
| `coverage/elements/d_series_n` | Tolerance | pass | 7 | op `V(d)` 5.68e-8 (limit 1e-3) |
| `coverage/elements/e_forms_dc` | Tolerance | pass | 29 | wave `V(o5) nrms` 3.45e-17 (limit 5e-3) |
| `coverage/elements/e_laplace` | Tolerance | pass | 22 | meas `m1` 8.88e-16 (limit 1e-3) |
| `coverage/elements/f_forms` | Tolerance | pass | 39 | wave `V(o3) nrms` 8.51e-17 (limit 5e-3) |
| `coverage/elements/fra_probe` | Tolerance | pass | 31 | fra `fra_probe.fra_1.raw probe_1 (first group)` 6.82e-2 (limit 1e-1) |
| `coverage/elements/g_forms` | Tolerance | pass | 39 | wave `I(R4) nrms` 5.62e-17 (limit 5e-3) |
| `coverage/elements/g_laplace_ac` | Tolerance | pass | 18 | meas `m1` 3.14e-16 (limit 1e-3) |
| `coverage/elements/gen_dynamic_node` | Tolerance | pass | 14 | op `I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/elements/h_forms` | Tolerance | pass | 33 | wave `V(o3) nrms` 1.73e-4 (limit 5e-3) |
| `coverage/elements/i_dc_ac_r` | Tolerance | pass | 34 | meas `va` 0.00e0 (limit 1e-3) |
| `coverage/elements/i_flagloads` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/i_load_op` | Tolerance | pass | 10 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/i_resistive` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/i_table` | Tolerance | pass | 13 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/i_waveforms` | Tolerance | pass | 57 | wave `I(I4) nrms` 7.98e-5 (limit 5e-3) |
| `coverage/elements/j_instance` | Tolerance | pass | 34 | op `Ig(J3)` 7.28e-9 (limit 1e-3) |
| `coverage/elements/j_mult` | Tolerance | pass | 10 | op `I(VD)` 3.44e-16 (limit 1e-3) |
| `coverage/elements/jq_ic_uic` | Tolerance | pass | 36 | struct `run 1 time span` 1.32e-16 (limit 1e-3) |
| `coverage/elements/k_multi_ac` | Tolerance | pass | 61 | wave `I(L2) nrms` 3.05e-15 (limit 5e-3) |
| `coverage/elements/l_default_rser_op` | Tolerance | pass | 17 | op `I(V1)` 2.17e-16 (limit 1e-3) |
| `coverage/elements/l_flux` | Tolerance | pass | 19 | wave `I(R1) nrms` 1.24e-5 (limit 5e-3) |
| `coverage/elements/l_flux_rpar` | Tolerance | pass | 32 | wave `L3:flux nrms` 9.23e-8 (limit 5e-3) |
| `coverage/elements/l_hysteretic` | Tolerance | pass | 20 | wave `V(a) nrms` 2.35e-8 (limit 5e-3) |
| `coverage/elements/l_ic_rser` | Tolerance | pass | 55 | op `V(d)` 5.00e-5 (limit 1e-3) |
| `coverage/elements/l_parasitics_ac` | Tolerance | pass | 42 | meas `ve` 7.32e-6 (limit 1e-3) |
| `coverage/elements/l_tc_temp` | Tolerance | pass | 23 | op `I(R1)` 2.88e-16 (limit 1e-3) |
| `coverage/elements/l_thev_induc` | Tolerance | pass | 7 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/m_defl_defw` | Tolerance | pass | 11 | op `Ib(M1)` 6.15e-14 (limit 1e-3) |
| `coverage/elements/m_ic_uic` | Tolerance | pass | 8 | wave `V(g) max` 6.37e-3 (limit 5e-2) |
| `coverage/elements/m_instance_op` | Tolerance | pass | 45 | op `Ib(M5)` 1.70e-8 (limit 1e-3) |
| `coverage/elements/m_mult` | Tolerance | pass | 11 | op `Ib(M2)` 6.20e-13 (limit 1e-3) |
| `coverage/elements/m_vdmos_instance` | Tolerance | pass | 20 | op `Is(M2)` 1.01e-9 (limit 1e-3) |
| `coverage/elements/o_ltra` | Tolerance | pass | 35 | meas `vout` 4.86e-5 (limit 1e-3) |
| `coverage/elements/p_cpl` | Tolerance | pass | 35 | meas `v2` 2.98e-11 (limit 1e-3) |
| `coverage/elements/q_instance` | Tolerance | pass | 45 | op `Ic(Q5)` 1.39e-6 (limit 1e-3) |
| `coverage/elements/q_mult` | Tolerance | pass | 11 | op `V(e1)` 1.15e-6 (limit 1e-3) |
| `coverage/elements/r_tc_temp` | Tolerance | pass | 7 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/r_values` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/s_switch` | KnownDiff | known-diff | 62 | wave `V(o1) nrms` 1.87e-2 (limit 5e-3) |
| `coverage/elements/t_tline` | Tolerance | pass | 36 | wave `I(R2) max` 1.82e-14 (limit 5e-2) |
| `coverage/elements/t_tline_fnl` | Tolerance | pass | 34 | meas `tout` 1.42e-16 (limit 1e-3) |
| `coverage/elements/u_urc` | Tolerance | pass | 125 | wave `I(U1#rhi1) nrms` 1.01e-8 (limit 5e-3) |
| `coverage/elements/uic_vsrc_current` | Tolerance | pass | 12 | meas `i1` 2.00e-11 (limit 1e-3) |
| `coverage/elements/v_exp_defaults` | Tolerance | pass | 14 | wave `V(b) max` 2.22e-3 (limit 5e-2) |
| `coverage/elements/v_exp_sffm` | Tolerance | pass | 24 | meas `a2` 2.01e-15 (limit 1e-3) |
| `coverage/elements/v_pulse_forms` | Tolerance | pass | 46 | meas `a2` 2.16e-15 (limit 1e-3) |
| `coverage/elements/v_pulse_halfsine` | Tolerance | pass | 14 | meas `a1` 2.56e-4 (limit 1e-3) |
| `coverage/elements/v_pulse_overlap` | Tolerance | pass | 15 | wave `V(a) nrms` 7.30e-15 (limit 5e-3) |
| `coverage/elements/v_pwl_file` | Tolerance | pass | 23 | meas `b1` 1.67e-15 (limit 1e-3) |
| `coverage/elements/v_pwl_forms` | Tolerance | pass | 66 | meas `d1` 7.77e-16 (limit 1e-3) |
| `coverage/elements/v_pwl_repeat0` | Tolerance | pass | 24 | meas `e1` 6.55e-15 (limit 1e-3) |
| `coverage/elements/v_rser_cpar_ac` | Tolerance | pass | 23 | meas `m1` 1.11e-16 (limit 1e-3) |
| `coverage/elements/v_rser_cpar_tran` | Tolerance | pass | 14 | wave `I(V1) max` 6.31e-12 (limit 5e-2) |
| `coverage/elements/v_sine_forms` | Tolerance | pass | 44 | meas `b1` 1.00e-15 (limit 1e-3) |
| `coverage/elements/v_startup` | Tolerance | pass | 14 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `coverage/elements/v_trigger` | Tolerance | pass | 31 | wave `V(b) max` 1.27e-13 (limit 5e-2) |
| `coverage/elements/v_wavefile` | Tolerance | pass | 33 | wave `V(a) nrms` 1.58e-15 (limit 5e-3) |
| `coverage/elements/w_csw` | Tolerance | pass | 29 | wave `V(o) max` 3.38e-14 (limit 5e-2) |
| `coverage/elements/x_params_m` | Tolerance | pass | 10 | op `Ix(x2:out)` 2.60e-16 (limit 1e-3) |
| `coverage/elements/x_subckt` | Tolerance | pass | 18 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/y_txl` | Tolerance | pass | 23 | meas `v1` 3.07e-6 (limit 1e-3) |
| `coverage/elements/z_igbt` | Tolerance | pass | 12 | wave `Ig(Z2) nrms` 9.76e-6 (limit 5e-3) |
| `coverage/elements/z_mesfet` | Tolerance | pass | 20 | op `V(s5)` 5.93e-4 (limit 1e-3) |
| `coverage/elements/z_mesfet_m` | Tolerance | pass | 10 | op `I(VDD)` 3.78e-16 (limit 1e-3) |
| `coverage/models/b3soi/b3soi_ac` | Tolerance | pass | 90 | wave `I(Rcgdo0) nrms` 4.58e-12 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dc` | Tolerance | pass | 1061 | wave `run 3 Is(Mnch2) nrms` 1.58e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto1` | Tolerance | pass | 3921 | wave `run 2 Is(Malpha01) nrms` 6.04e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto10` | Tolerance | pass | 3921 | wave `run 4 Is(Mpuc2) nrms` 2.19e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto11` | KnownDiff | known-diff | 3921 | wave `run 1 I(Vd) max` 1.00e0 (limit 5e-2) |
| `coverage/models/b3soi/b3soi_dcauto12` | Tolerance | pass | 3921 | wave `run 2 Is(Mwalpha01) nrms` 1.46e-3 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto13` | Tolerance | pass | 3921 | wave `run 2 Is(Mwisdif2) nrms` 5.50e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto14` | Tolerance | pass | 3921 | wave `run 2 Is(Mwr2) nrms` 3.73e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto15` | Tolerance | pass | 3921 | wave `run 4 Is(Mwuc2) nrms` 1.19e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto16` | Tolerance | pass | 657 | wave `run 2 Is(Mxt2) nrms` 1.17e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto2` | Tolerance | pass | 3921 | wave `run 2 Is(Mgamma12) nrms` 5.69e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto3` | Tolerance | pass | 3921 | wave `run 2 Is(Mlalpha01) nrms` 3.81e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto4` | Tolerance | pass | 3921 | wave `run 2 Is(Mlisdif2) nrms` 4.52e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto5` | Tolerance | pass | 3921 | wave `run 2 Is(Mln0) nrms` 1.35e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto6` | Tolerance | pass | 3921 | wave `run 3 Is(Mluc2) nrms` 6.40e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto7` | Tolerance | pass | 3921 | wave `run 2 Is(Mpalpha01) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto8` | Tolerance | pass | 3921 | wave `run 2 Is(Mpdiblc20) nrms` 3.87e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto9` | Tolerance | pass | 3921 | wave `run 2 Is(Mpisdif2) nrms` 9.20e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_ac1` | Tolerance | pass | 464 | op `I(Vcc)` 1.60e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac2` | Tolerance | pass | 248 | op `Ic(Qmjc2)` 1.60e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac3` | Tolerance | pass | 464 | op `I(Vcc)` 1.60e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac4` | Tolerance | pass | 302 | op `I(Vcc)` 1.60e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac5` | Tolerance | pass | 356 | op `V(ciparea2)` 5.09e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_ac_xcjs_lateral` | Tolerance | pass | 128 | op `I(Vee)` 1.58e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_dc1` | Tolerance | pass | 625 | wave `run 3 Ib(Qnf2) nrms` 4.34e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc10` | Tolerance | pass | 337 | wave `run 2 Is(Qpvaf0) nrms` 1.22e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc11` | Tolerance | pass | 361 | wave `run 2 Ib(Qipm1) nrms` 7.47e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc12` | Tolerance | pass | 193 | wave `run 2 Ib(Qibc2) nrms` 7.47e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc2` | Tolerance | pass | 265 | wave `run 3 Ib(Qisc2) nrms` 7.47e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc3` | Tolerance | pass | 625 | wave `run 3 Ic(Qvar0) nrms` 8.82e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc4` | Tolerance | pass | 265 | wave `run 1 Ie(Qirb1) nrms` 1.10e-4 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc5` | Tolerance | pass | 625 | wave `run 1 Is(Qiss0) nrms` 5.93e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc6` | Tolerance | pass | 265 | wave `run 2 Ic(Qrco2) nrms` 2.53e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc7` | KnownDiff | known-diff | 625 | wave `run 3 Ib(Qnbvcbo1) max` 1.00e0 (limit 5e-2) |
| `coverage/models/bjt/bjt_dc8` | Tolerance | pass | 265 | wave `run 2 Is(Qprenode0) nrms` 1.20e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc9` | Tolerance | pass | 625 | wave `run 2 Is(Qpis2) nrms` 1.54e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_dc_parasitic` | Tolerance | pass | 49 | wave `Ie(Q4) nrms` 1.20e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_noise_af` | Tolerance | pass | 86 | op `Ie(Q1)` 1.29e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_noise_kf` | Tolerance | pass | 86 | op `Ie(Q1)` 1.29e-6 (limit 1e-3) |
| `coverage/models/bjt/bjt_temp1` | Tolerance | pass | 625 | wave `run 3 Ic(Qvg0) nrms` 1.92e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp2` | Tolerance | pass | 625 | wave `run 2 Ic(Qtrm22) nrms` 2.44e-5 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp3` | Tolerance | pass | 193 | wave `run 3 Ib(Qbase) nrms` 9.90e-8 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp4` | Tolerance | pass | 625 | wave `run 3 Ib(Qtbvcbo10) nrms` 1.85e-6 (limit 5e-3) |
| `coverage/models/bjt/bjt_temp5` | Tolerance | pass | 337 | wave `run 3 Ic(Qtrelgobal2) nrms` 1.46e-7 (limit 5e-3) |
| `coverage/models/bjt/bjt_tran_cjc` | Tolerance | pass | 27 | wave `V(bbase) max` 1.69e-3 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_cje` | Tolerance | pass | 27 | wave `V(bcje1) max` 4.13e-4 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_ipicvbe` | Tolerance | pass | 27 | wave `V(bipicvbe2) max` 4.62e-4 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_ipicvce` | Tolerance | pass | 27 | wave `V(bipicvce2) max` 4.62e-4 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_ptf` | Tolerance | pass | 27 | wave `V(bptf2) max` 1.35e-2 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_quasimod` | Tolerance | pass | 27 | wave `V(bquasimod1) max` 7.33e-3 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_tf` | Tolerance | pass | 27 | wave `V(btf2) max` 2.02e-2 (limit 5e-2) |
| `coverage/models/bjt/bjt_tran_tr` | Tolerance | pass | 27 | wave `V(btr0) max` 1.76e-2 (limit 5e-2) |
| `coverage/models/bsim1/bsim1_ac` | Tolerance | pass | 90 | op `I(Vdd)` 1.57e-9 (limit 1e-3) |
| `coverage/models/bsim1/bsim1_dc1` | Tolerance | pass | 1061 | wave `run 1 Is(Mphi0) nrms` 6.20e-7 (limit 5e-3) |
| `coverage/models/bsim1/bsim1_dc2` | Tolerance | pass | 341 | wave `run 1 Is(Mn02) nrms` 6.09e-7 (limit 5e-3) |
| `coverage/models/bsim1/bsim1_dcauto1` | KnownDiff | known-diff | 3921 | wave `run 1 I(Vd) max` 1.00e0 (limit 5e-2) |
| `coverage/models/bsim1/bsim1_dcauto2` | Tolerance | pass | 2865 | wave `run 2 Is(Mwphi2) nrms` 2.67e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_ac` | KnownDiff | known-diff | 118 | wave `I(Vb) max` 7.25e-1 (limit 5e-2) |
| `coverage/models/bsim2/bsim2_dc1` | Tolerance | pass | 1061 | wave `run 5 Ib(Mvfb2) nrms` 1.42e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dc2` | Tolerance | pass | 341 | wave `run 5 Ib(Mvglow2) nrms` 1.42e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto1` | Tolerance | pass | 3921 | wave `run 4 Ib(Mlu1d2) nrms` 1.45e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto2` | Tolerance | pass | 3921 | wave `run 1 I(Vd) nrms` 1.50e-3 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto3` | Tolerance | pass | 3921 | wave `run 4 Ib(Mwvghigh2) nrms` 1.45e-9 (limit 5e-3) |
| `coverage/models/bsim2/bsim2_dcauto4` | Tolerance | pass | 561 | wave `run 4 Ib(Mxpart2) nrms` 1.45e-9 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_ac1` | Tolerance | pass | 686 | wave `Ig(Mdlc2) nrms` 4.08e-12 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_ac2` | Tolerance | pass | 686 | wave `Id(Mcj0) nrms` 3.53e-12 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_ac3` | KnownDiff | known-diff | 686 | wave `Ig(Melm0) max` 4.26e-1 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_ac4` | Tolerance | pass | 254 | wave `Ig(Mllc2) nrms` 3.15e-12 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc1` | Tolerance | pass | 1421 | wave `run 2 Is(Mnlx1) nrms` 3.50e-15 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_dc10` | Tolerance | pass | 1461 | wave `run 3 Is(Mipnrs2) nrms` 8.07e-6 (limit 5e-3) |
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
| `coverage/models/bsim3/bsim3_noise_nlev` | Tolerance | pass | 68 | wave `run 2 v(M1.id) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_nlev_afef` | Tolerance | pass | 138 | wave `run 4 v(M1.id) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noia` | Tolerance | pass | 68 | wave `run 3 v(M1.1overf) nrms` 2.65e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noib` | Tolerance | pass | 68 | wave `run 1 v(M1.1overf) nrms` 2.78e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noic` | Tolerance | pass | 68 | wave `run 1 v(M1.1overf) nrms` 2.13e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_noise_noimod` | Tolerance | pass | 68 | wave `run 3 v(M1.1overf) nrms` 2.13e-6 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp1` | Tolerance | pass | 925 | wave `run 2 I(Vd) nrms` 9.54e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp2` | Tolerance | pass | 853 | wave `run 2 I(Vd) nrms` 8.33e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp3` | Tolerance | pass | 205 | wave `run 3 I(Vd) nrms` 3.02e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_tran_capmod` | Tolerance | pass | 27 | wave `V(gcapmod1) max` 1.12e-4 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_cgso` | Tolerance | pass | 27 | wave `V(gcgso2) max` 6.64e-5 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_cj` | Tolerance | pass | 27 | wave `V(gcj2) max` 2.23e-4 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_nqsmod` | Tolerance | pass | 27 | wave `V(gnqsmod2) max` 1.66e-6 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_xpart` | Tolerance | pass | 27 | wave `V(gxpart2) max` 1.41e-6 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_ac1` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.40e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac10` | Tolerance | pass | 146 | op `I(Vb)` 1.26e-5 (limit 1e-3) |
| `coverage/models/bsim4/bsim4_ac2` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.97e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac3` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.57e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac4` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.72e-3 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_ac5` | Tolerance | pass | 686 | wave `V(vdd) nrms` 1.34e-3 (limit 5e-3) |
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
| `coverage/models/bsim4/bsim4_temp1` | Tolerance | pass | 925 | wave `run 1 Is(Mute0) nrms` 3.36e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp2` | Tolerance | pass | 781 | wave `run 3 I(Vd) nrms` 4.54e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp3` | Tolerance | pass | 925 | wave `run 1 I(Vd) nrms` 3.99e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_temp4` | Tolerance | pass | 133 | wave `run 1 I(Vd) nrms` 2.84e-16 (limit 5e-3) |
| `coverage/models/bsim4/bsim4_tran_capmod` | Tolerance | pass | 27 | wave `V(gcapmod1) max` 1.06e-2 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_cgso` | Tolerance | pass | 27 | wave `V(gcgso0) max` 2.18e-5 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_cjs` | Tolerance | pass | 27 | wave `V(gcjs2) max` 6.21e-4 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_rgatemod` | Tolerance | pass | 27 | wave `V(grgatemod0) max` 1.09e-2 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_trnqsmod` | Tolerance | pass | 27 | wave `V(gtrnqsmod2) max` 3.30e-4 (limit 5e-2) |
| `coverage/models/bsim4/bsim4_tran_xpart` | Tolerance | pass | 27 | wave `V(gxpart2) max` 1.98e-4 (limit 5e-2) |
| `coverage/models/cap/cap_ac1` | Tolerance | pass | 191 | wave `run 3 I(Ctc20) nrms` 1.86e-15 (limit 5e-3) |
| `coverage/models/cap/cap_ac2` | Tolerance | pass | 86 | wave `run 3 I(Ctrellocal2) nrms` 3.99e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac3` | Tolerance | pass | 191 | wave `run 3 I(Ciplser2) nrms` 9.54e-7 (limit 5e-3) |
| `coverage/models/cap/cap_ac4` | Tolerance | pass | 44 | wave `run 3 I(V1) nrms` 8.91e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac5` | Tolerance | pass | 93 | wave `run 3 I(Ciptrtol2) nrms` 3.99e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac6` | Tolerance | pass | 86 | wave `run 3 I(Ciptype2) nrms` 3.99e-17 (limit 5e-3) |
| `coverage/models/cap/cap_ac7` | Tolerance | pass | 44 | wave `run 3 I(Cbase) nrms` 1.64e-16 (limit 5e-3) |
| `coverage/models/cap/cap_tran_c` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.50e-14 (limit 5e-3) |
| `coverage/models/cap/cap_tran_ipic` | Tolerance | pass | 15 | wave `V(nipic2) nrms` 1.77e-6 (limit 5e-3) |
| `coverage/models/cap/cap_tran_vc1` | Tolerance | pass | 15 | wave `V(nvc12) nrms` 4.98e-3 (limit 5e-3) |
| `coverage/models/cap/cap_tran_vc2` | Tolerance | pass | 15 | wave `V(nvc22) nrms` 8.24e-4 (limit 5e-3) |
| `coverage/models/capgeo/capgeo_geo` | Tolerance | pass | 65 | wave `I(Cipw2) nrms` 3.51e-16 (limit 5e-3) |
| `coverage/models/cmodel/cmodel_ac` | Tolerance | pass | 86 | wave `run 1 I(V1) nrms` 1.98e-16 (limit 5e-3) |
| `coverage/models/cpl/cpl_tran_dimension` | Tolerance | pass | 27 | wave `V(pdimension1) max` 7.65e-3 (limit 5e-2) |
| `coverage/models/cpl/cpl_tran_length` | Tolerance | pass | 27 | wave `V(plength0) nrms` 2.17e-3 (limit 5e-3) |
| `coverage/models/cpl/cpl_tran_three` | Tolerance | pass | 45 | wave `I(R5) nrms` 8.99e-12 (limit 5e-3) |
| `coverage/models/csw/csw_tran_ih` | Tolerance | pass | 15 | wave `V(nih0) nrms` 5.27e-5 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ioff` | Tolerance | pass | 15 | wave `V(nioff0) nrms` 1.89e-7 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ion` | Tolerance | pass | 15 | wave `V(nion2) nrms` 6.36e-8 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ipoff` | Tolerance | pass | 9 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/csw/csw_tran_ipon` | Tolerance | pass | 9 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/csw/csw_tran_it` | Tolerance | pass | 15 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/csw/csw_tran_roff` | Tolerance | pass | 15 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/csw/csw_tran_ron` | Tolerance | pass | 15 | wave `V(nron2) nrms` 9.82e-18 (limit 2e-2) |
| `coverage/models/diode/diode_ac1` | Tolerance | pass | 464 | wave `I(Drvj2) nrms` 1.12e-5 (limit 5e-3) |
| `coverage/models/diode/diode_ac2` | Tolerance | pass | 302 | wave `I(Drbase) nrms` 1.12e-5 (limit 5e-3) |
| `coverage/models/diode/diode_ac3` | Tolerance | pass | 248 | wave `I(Drrs0) nrms` 3.11e-4 (limit 5e-3) |
| `coverage/models/diode/diode_dc1` | Tolerance | pass | 55 | wave `I(Dnbv2) nrms` 2.86e-5 (limit 5e-3) |
| `coverage/models/diode/diode_dc2` | Tolerance | pass | 55 | wave `I(Dikf0) nrms` 1.18e-4 (limit 5e-3) |
| `coverage/models/diode/diode_dc3` | Tolerance | pass | 25 | wave `I(Dvb2) nrms` 4.18e-5 (limit 5e-3) |
| `coverage/models/diode/diode_dc4` | Tolerance | pass | 55 | wave `I(Dvpk2) nrms` 2.32e-5 (limit 5e-3) |
| `coverage/models/diode/diode_dc5` | Tolerance | pass | 51 | wave `I(Dipn0) nrms` 5.89e-4 (limit 5e-3) |
| `coverage/models/diode/diode_noise_af` | Tolerance | pass | 55 | op `I(V1)` 1.62e-7 (limit 1e-3) |
| `coverage/models/diode/diode_noise_iparea` | Tolerance | pass | 55 | op `I(V1)` 2.19e-7 (limit 1e-3) |
| `coverage/models/diode/diode_noise_kf` | Tolerance | pass | 55 | op `I(V1)` 1.62e-7 (limit 1e-3) |
| `coverage/models/diode/diode_temp1` | Tolerance | pass | 163 | wave `run 1 I(Dtref2) nrms` 3.98e-5 (limit 5e-3) |
| `coverage/models/diode/diode_temp2` | Tolerance | pass | 55 | wave `run 1 I(Dtikf2) nrms` 5.82e-5 (limit 5e-3) |
| `coverage/models/diode/diode_temp3` | Tolerance | pass | 97 | wave `run 1 I(Dtrellocal2) nrms` 4.52e-5 (limit 5e-3) |
| `coverage/models/diode/diode_tran_cjo` | Tolerance | pass | 15 | wave `V(ncjo0) max` 8.11e-3 (limit 5e-2) |
| `coverage/models/diode/diode_tran_fc` | Tolerance | pass | 15 | wave `V(nbase) max` 2.63e-3 (limit 5e-2) |
| `coverage/models/diode/diode_tran_ipic` | Tolerance | pass | 15 | wave `V(nipic2) max` 1.57e-3 (limit 5e-2) |
| `coverage/models/diode/diode_tran_m` | Tolerance | pass | 15 | wave `V(nm2) max` 4.30e-3 (limit 5e-2) |
| `coverage/models/diode/diode_tran_tt` | KnownDiff | known-diff | 15 | wave `V(ntt2) nrms` 7.94e-3 (limit 5e-3) |
| `coverage/models/diode/diode_tran_vj` | Tolerance | pass | 15 | wave `V(nvj0) max` 5.15e-3 (limit 5e-2) |
| `coverage/models/diode/diode_tran_vp` | Tolerance | pass | 15 | wave `V(nvp0) max` 1.74e-2 (limit 5e-2) |
| `coverage/models/diode2/diode2_dc1` | Tolerance | pass | 55 | wave `I(Dlevel0) nrms` 1.72e-5 (limit 5e-3) |
| `coverage/models/diode2/diode2_dc2` | Tolerance | pass | 13 | wave `I(V1) nrms` 3.47e-16 (limit 5e-3) |
| `coverage/models/diode2/diode2_dc3` | Tolerance | pass | 55 | wave `I(V1) nrms` 1.53e-15 (limit 5e-3) |
| `coverage/models/diode2/diode2_noise_af` | Tolerance | pass | 43 | wave `run 3 gain nrms` 7.90e-7 (limit 5e-3) |
| `coverage/models/diode2/diode2_noise_kf` | Tolerance | pass | 43 | wave `run 3 gain nrms` 7.90e-7 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_ac` | Tolerance | pass | 356 | op `I(Vr)` 1.87e-8 (limit 1e-3) |
| `coverage/models/diode_ideal/diode_ideal_dc1` | Tolerance | pass | 55 | wave `I(Dilimit0) nrms` 2.40e-10 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_dc2` | Tolerance | pass | 49 | wave `I(Dipn2) nrms` 3.67e-6 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_temp` | Tolerance | pass | 91 | wave `run 3 I(Dron2) nrms` 2.34e-15 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_tran_cjo` | Tolerance | pass | 15 | wave `V(nbase) nrms` 3.78e-3 (limit 5e-3) |
| `coverage/models/diode_ideal/diode_ideal_tran_tt` | Tolerance | pass | 15 | wave `V(nbase) nrms` 3.78e-3 (limit 5e-3) |
| `coverage/models/ekv/ekv_ac` | Tolerance | pass | 90 | op `I(Vdd)` 1.87e-4 (limit 1e-3) |
| `coverage/models/ekv/ekv_dc1` | Tolerance | pass | 1061 | wave `run 2 Is(Mphi0) nrms` 1.03e-3 (limit 5e-3) |
| `coverage/models/ekv/ekv_dc2` | Tolerance | pass | 341 | wave `run 2 Is(Mxj0) nrms` 4.19e-4 (limit 5e-3) |
| `coverage/models/ekv/ekv_dcauto1` | KnownDiff | known-diff | 3921 | wave `run 1 I(Vd) max` 4.36e0 (limit 5e-2) |
| `coverage/models/ekv/ekv_dcauto2` | Tolerance | pass | 1041 | wave `run 2 Is(Mweta0) nrms` 2.24e-4 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_ac` | Tolerance | pass | 62 | wave `I(Vb) nrms` 1.79e-3 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dc` | Tolerance | pass | 61 | wave `run 3 I(Vd) nrms` 8.69e-9 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto1` | Tolerance | pass | 49 | wave `run 2 I(Vg) nrms` 2.76e-4 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto10` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 6.49e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto11` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.21e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto12` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 3.12e-11 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto13` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.19e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto14` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.12e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto15` | Tolerance | pass | 49 | wave `run 4 I(Vd) nrms` 1.26e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto2` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.25e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto3` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 2.86e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto4` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.10e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto5` | Tolerance | pass | 49 | wave `run 4 I(Vd) nrms` 1.24e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto6` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.17e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto7` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.26e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto8` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.07e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto9` | Tolerance | pass | 49 | wave `run 4 I(Vd) nrms` 1.24e-8 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc1` | Tolerance | pass | 300 | wave `run 2 Ic(Zarea0) nrms` 2.63e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc2` | KnownDiff | known-diff | 156 | wave `run 2 Ic(Ztau2) nrms` 7.25e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc3` | KnownDiff | known-diff | 300 | wave `run 1 Ic(Zwb0) max` 1.00e0 (limit 5e-2) |
| `coverage/models/igbt/igbt_dc4` | Tolerance | pass | 132 | wave `run 2 Ic(Zipm0) nrms` 1.15e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_dc5` | Tolerance | pass | 156 | wave `run 6 Ic(Ziptau0) nrms` 1.72e-3 (limit 5e-3) |
| `coverage/models/igbt/igbt_noise_afn` | Tolerance | pass | 57 | op `V(c)` 1.24e-4 (limit 1e-3) |
| `coverage/models/igbt/igbt_noise_kf` | KnownDiff | known-diff | 57 | wave `run 3 gain max` 1.65e-1 (limit 5e-2) |
| `coverage/models/igbt/igbt_noise_kfn` | Tolerance | pass | 57 | op `V(c)` 1.24e-4 (limit 1e-3) |
| `coverage/models/igbt/igbt_temp` | Tolerance | pass | 60 | wave `run 3 Ic(Ziptemp2) nrms` 2.05e-4 (limit 5e-3) |
| `coverage/models/igbt/igbt_tran_agd` | Tolerance | pass | 27 | wave `V(gbase) max` 8.12e-3 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_cgs` | Tolerance | pass | 27 | wave `V(gcgs0) max` 9.19e-3 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_coxd` | Tolerance | pass | 27 | wave `V(gcoxd0) max` 1.20e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_tau` | Tolerance | pass | 27 | wave `V(gtau2) max` 1.81e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_wb` | Tolerance | pass | 27 | wave `V(gwb2) max` 1.19e-2 (limit 5e-2) |
| `coverage/models/jfet/jfet_ac` | Tolerance | pass | 389 | wave `Ig(Jbase) nrms` 1.91e-5 (limit 5e-3) |
| `coverage/models/jfet/jfet_dc1` | Tolerance | pass | 1265 | wave `run 5 Id(Jvto2) nrms` 7.12e-5 (limit 5e-3) |
| `coverage/models/jfet/jfet_dc2` | Tolerance | pass | 833 | wave `run 8 Is(Jrd0) nrms` 9.48e-4 (limit 5e-3) |
| `coverage/models/jfet/jfet_dc3` | Tolerance | pass | 1169 | wave `run 1 I(Vd) nrms` 1.54e-4 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_af` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_gdsnoi` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_kf` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_noise_nlev` | Tolerance | pass | 71 | wave `run 3 v(J1.sig) nrms` 2.09e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_temp1` | Tolerance | pass | 475 | wave `run 3 Ig(Jtnom0) nrms` 1.15e-4 (limit 5e-3) |
| `coverage/models/jfet/jfet_temp2` | Tolerance | pass | 151 | wave `run 3 Ig(Jiptemp2) nrms` 3.56e-7 (limit 5e-3) |
| `coverage/models/jfet/jfet_tran_beta` | Tolerance | pass | 27 | wave `V(dbeta2) nrms` 1.11e-7 (limit 2e-2) |
| `coverage/models/ltra/ltra_tran_abs` | Tolerance | pass | 15 | wave `V(oabs1) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_c` | Tolerance | pass | 15 | wave `V(oc2) nrms` 1.80e-9 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_chopabs` | Tolerance | pass | 15 | wave `V(ochopabs1) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_choprel` | Tolerance | pass | 15 | wave `V(ochoprel1) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_compactabs` | Tolerance | pass | 15 | wave `V(ocompactabs2) nrms` 4.61e-5 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_compactrel` | Tolerance | pass | 15 | wave `V(obase) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_fullcontrol` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_halfcontrol` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipi1` | Tolerance | pass | 15 | wave `V(oipi11) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipi2` | Tolerance | pass | 15 | wave `V(oipi21) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipv1` | Tolerance | pass | 15 | wave `V(oipv11) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ipv2` | Tolerance | pass | 15 | wave `V(oipv21) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_l` | Tolerance | pass | 15 | wave `V(ol2) nrms` 2.89e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_len` | Tolerance | pass | 15 | wave `V(olen0) nrms` 2.56e-7 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_lininterp` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_mixedinterp` | Tolerance | pass | 9 | wave `V(omixedinterp0) nrms` 7.57e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_nl` | Tolerance | pass | 15 | wave `V(onl1) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_nocontrol` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_noprint` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_nosteplimit` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_print` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_quadinterp` | Tolerance | pass | 9 | wave `V(oquadinterp0) nrms` 7.57e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_r` | Tolerance | pass | 15 | wave `V(or2) nrms` 2.64e-6 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_rel` | Tolerance | pass | 15 | wave `V(orel1) nrms` 4.94e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_ronly` | KnownDiff | known-diff | 9 | wave `V(obase) max` 2.07e5 (limit 5e-2) |
| `coverage/models/ltra/ltra_tran_steplimit` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_truncdontcut` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/ltra/ltra_tran_truncnr` | Tolerance | pass | 9 | wave `V(obase) nrms` 7.37e-8 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_ac` | Tolerance | pass | 254 | wave `V(vdd) nrms` 3.28e-3 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_dc1` | Tolerance | pass | 1265 | wave `run 5 Is(Zvto2) nrms` 3.19e-4 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_dc2` | Tolerance | pass | 257 | wave `run 8 Ig(Zis0) nrms` 7.14e-5 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_dc3` | Tolerance | pass | 737 | wave `run 8 Ig(Ziparea0) nrms` 2.32e-5 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_noise_af` | Tolerance | pass | 65 | wave `run 3 v(Z1.rs) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_noise_kf` | Tolerance | pass | 65 | wave `run 3 v(Z1.rs) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mesfet/mesfet_tran_beta` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.84e-6 (limit 2e-2) |
| `coverage/models/mesfet/mesfet_tran_cgs` | Tolerance | pass | 27 | wave `V(gcgs1) max` 2.47e-2 (limit 5e-2) |
| `coverage/models/mextram/mextram_ac` | Tolerance | pass | 248 | wave `V(ctaub2) nrms` 8.32e-5 (limit 5e-3) |
| `coverage/models/mextram/mextram_dc1` | Tolerance | pass | 625 | wave `run 1 Ie(Qik2) nrms` 1.07e-7 (limit 5e-3) |
| `coverage/models/mextram/mextram_dc2` | Tolerance | pass | 337 | wave `run 1 Ie(Qre2) nrms` 1.30e-6 (limit 5e-3) |
| `coverage/models/mextram/mextram_dcauto1` | Tolerance | pass | 2929 | wave `run 3 Ic(Qrcbli1) nrms` 1.82e-5 (limit 5e-3) |
| `coverage/models/mextram/mextram_dcauto2` | Tolerance | pass | 1777 | wave `run 2 Ic(Qvdc2) nrms` 2.24e-3 (limit 5e-3) |
| `coverage/models/mextram/mextram_temp` | Tolerance | pass | 265 | wave `run 2 Ib(Qtref2) nrms` 9.50e-9 (limit 5e-3) |
| `coverage/models/mos1/mos1_ac1` | Tolerance | pass | 470 | wave `V(vdd) nrms` 3.84e-4 (limit 5e-3) |
| `coverage/models/mos1/mos1_ac2` | Tolerance | pass | 308 | wave `Ib(Mbase) nrms` 9.02e-9 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc1` | Tolerance | pass | 1273 | wave `run 2 Is(Mu02) nrms` 2.06e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc2` | Tolerance | pass | 697 | wave `run 4 Is(Mnsub2) nrms` 3.49e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc3` | Tolerance | pass | 1273 | wave `run 5 Is(Mrd2) nrms` 2.65e-4 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc4` | Tolerance | pass | 985 | wave `run 6 I(Vg) nrms` 4.34e-6 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc5` | Tolerance | pass | 1273 | wave `run 4 I(Vd) nrms` 6.24e-16 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc6` | Tolerance | pass | 1129 | wave `run 2 I(Vd) nrms` 1.18e-15 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc7` | Tolerance | pass | 1177 | wave `run 3 Is(Mipnrs2) nrms` 3.05e-4 (limit 5e-3) |
| `coverage/models/mos1/mos1_dc8` | Tolerance | pass | 841 | wave `run 2 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/mos1/mos1_noise_af` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_noise_gdsnoi` | Tolerance | pass | 80 | wave `run 2 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_noise_kf` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_noise_nlev` | Tolerance | pass | 80 | wave `run 3 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos1/mos1_temp1` | Tolerance | pass | 637 | wave `run 3 Is(Mtrelgobal2) nrms` 1.57e-6 (limit 5e-3) |
| `coverage/models/mos1/mos1_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkp2) nrms` 6.49e-7 (limit 5e-3) |
| `coverage/models/mos1/mos1_tran_cbd` | Tolerance | pass | 27 | wave `V(dbase) nrms` 1.45e-6 (limit 2e-2) |
| `coverage/models/mos1/mos1_tran_cgdo` | Tolerance | pass | 27 | wave `V(gcgdo2) max` 5.16e-5 (limit 5e-2) |
| `coverage/models/mos1/mos1_tran_cgso` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.78e-7 (limit 2e-2) |
| `coverage/models/mos1/mos1_tran_tox` | Tolerance | pass | 27 | wave `V(dtox0) nrms` 2.66e-3 (limit 2e-2) |
| `coverage/models/mos2/mos2_ac1` | Tolerance | pass | 470 | wave `V(vdd) nrms` 2.69e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_ac2` | Tolerance | pass | 362 | wave `V(vdd) nrms` 2.69e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc1` | Tolerance | pass | 1273 | wave `run 3 I(Vd) nrms` 1.97e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc10` | Tolerance | pass | 841 | wave `run 2 I(Vd) nrms` 1.20e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc2` | Tolerance | pass | 697 | wave `run 6 Is(Mnsub2) nrms` 1.05e-7 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc3` | Tolerance | pass | 1273 | wave `run 6 Is(Mvmax0) nrms` 1.69e-3 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc4` | Tolerance | pass | 553 | wave `run 3 I(Vd) nrms` 1.62e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc5` | Tolerance | pass | 1273 | wave `run 5 Is(Mrd2) nrms` 2.65e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc6` | Tolerance | pass | 985 | wave `run 6 I(Vg) nrms` 4.34e-6 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc7` | Tolerance | pass | 1273 | wave `run 2 I(Vd) nrms` 9.14e-16 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc8` | Tolerance | pass | 985 | wave `run 2 I(Vd) nrms` 1.03e-15 (limit 5e-3) |
| `coverage/models/mos2/mos2_dc9` | Tolerance | pass | 1177 | wave `run 3 Is(Mipnrs2) nrms` 3.05e-4 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_af` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_gdsnoi` | Tolerance | pass | 80 | wave `run 2 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_kf` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_noise_nlev` | Tolerance | pass | 80 | wave `run 3 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos2/mos2_temp1` | Tolerance | pass | 637 | wave `run 3 Ib(Mtnom0) nrms` 1.14e-6 (limit 5e-3) |
| `coverage/models/mos2/mos2_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkp2) nrms` 6.49e-7 (limit 5e-3) |
| `coverage/models/mos2/mos2_tran_cgdo` | KnownDiff | known-diff | 27 | wave `V(dbase) nrms` 4.36e-2 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_cgso` | KnownDiff | known-diff | 27 | wave `V(dcgso0) nrms` 4.86e-2 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 7.42e-2 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_xqc` | Tolerance | pass | 27 | wave `V(dxqc1) nrms` 2.66e-6 (limit 2e-2) |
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
| `coverage/models/mos3/mos3_dc9` | Tolerance | pass | 1177 | wave `run 3 Is(Mipnrs2) nrms` 3.05e-4 (limit 5e-3) |
| `coverage/models/mos3/mos3_noise_af` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos3/mos3_noise_gdsnoi` | Tolerance | pass | 80 | wave `run 2 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos3/mos3_noise_kf` | Tolerance | pass | 80 | wave `run 3 v(Rd) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos3/mos3_noise_nlev` | Tolerance | pass | 80 | wave `run 3 v(M1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/mos3/mos3_temp1` | Tolerance | pass | 637 | wave `run 3 Is(Mtrelgobal2) nrms` 1.57e-6 (limit 5e-3) |
| `coverage/models/mos3/mos3_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkp2) nrms` 6.49e-7 (limit 5e-3) |
| `coverage/models/mos3/mos3_tran_cgdo` | KnownDiff | known-diff | 27 | wave `V(dbase) nrms` 4.36e-2 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_cgso` | KnownDiff | known-diff | 27 | wave `V(dcgso0) nrms` 4.86e-2 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_theta` | Tolerance | pass | 27 | wave `V(dtheta2) nrms` 3.72e-9 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 7.42e-2 (limit 2e-2) |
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
| `coverage/models/mos6/mos6_temp1` | Tolerance | pass | 637 | wave `run 3 Ib(Mtrelgobal2) nrms` 1.63e-6 (limit 5e-3) |
| `coverage/models/mos6/mos6_temp2` | Tolerance | pass | 133 | wave `run 3 Ib(Mkc2) nrms` 7.08e-7 (limit 5e-3) |
| `coverage/models/mos6/mos6_tran_cgdo` | Tolerance | pass | 27 | wave `V(gcgdo1) max` 1.96e-4 (limit 5e-2) |
| `coverage/models/mos6/mos6_tran_cgso` | Tolerance | pass | 27 | wave `V(dcgso0) nrms` 3.56e-6 (limit 2e-2) |
| `coverage/models/mos6/mos6_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 2.64e-1 (limit 2e-2) |
| `coverage/models/res/res_noise_af` | Tolerance | pass | 49 | wave `run 3 v(R1.r) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_noise_ef` | Tolerance | pass | 49 | wave `run 3 v(R1.r) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_noise_ipnoise` | Tolerance | pass | 27 | wave `run 2 v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_noise_kf` | Tolerance | pass | 49 | wave `run 3 v(R1.r) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_noise_lf` | Tolerance | pass | 49 | wave `run 3 v(R1.r) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_noise_noise` | Tolerance | pass | 27 | wave `run 2 v(inoise) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_noise_wf` | Tolerance | pass | 49 | wave `run 3 v(R1.r) nrms` 3.62e-8 (limit 5e-3) |
| `coverage/models/res/res_temp1` | Tolerance | pass | 163 | wave `run 3 I(Rtc20) nrms` 2.17e-15 (limit 5e-3) |
| `coverage/models/res/res_temp2` | Tolerance | pass | 91 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/res/res_temp3` | Tolerance | pass | 163 | wave `run 1 I(Riptc10) nrms` 1.34e-16 (limit 5e-3) |
| `coverage/models/res/res_temp4` | Tolerance | pass | 55 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/res/res_temp5` | Tolerance | pass | 163 | wave `run 3 I(Rkf2) nrms` 1.71e-16 (limit 5e-3) |
| `coverage/models/res/res_temp6` | Tolerance | pass | 91 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/res/res_temp7` | Tolerance | pass | 55 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/models/resgeo/resgeo_geo1` | Tolerance | pass | 28 | op `I(Rdlr2)` 6.94e-16 (limit 1e-3) |
| `coverage/models/resgeo/resgeo_geo2` | Tolerance | pass | 10 | op `I(Ripw2)` 1.73e-16 (limit 1e-3) |
| `coverage/models/rmodel/rmodel_temp` | Tolerance | pass | 73 | wave `run 3 I(Rtnom2) nrms` 1.71e-16 (limit 5e-3) |
| `coverage/models/sw/sw_dc` | Tolerance | pass | 123 | wave `I(Rilimit0) nrms` 1.45e-12 (limit 5e-3) |
| `coverage/models/sw/sw_tran_ilimit` | Tolerance | pass | 15 | wave `V(nilimit2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ipon` | Tolerance | pass | 9 | wave `V(nipon0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_level` | Tolerance | pass | 15 | wave `V(nlevel2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_lser` | KnownDiff | known-diff | 15 | edge `V(nlser1)` inf (limit 0e0) |
| `coverage/models/sw/sw_tran_roff` | Tolerance | pass | 15 | wave `V(nroff2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ron` | Tolerance | pass | 15 | wave `V(nron0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_ttol` | Tolerance | pass | 15 | wave `V(nttol2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vh` | KnownDiff | known-diff | 15 | wave `V(nvh2) nrms` 2.22e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_voff` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_von` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vser` | Tolerance | pass | 15 | wave `V(nvser1) nrms` 1.97e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vt` | Tolerance | pass | 15 | wave `V(nvt0) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw/sw_tran_vtol` | Tolerance | pass | 15 | wave `V(nvtol2) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_epsilon` | Tolerance | pass | 15 | wave `V(nbase) nrms` 3.57e-16 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ilimit` | Tolerance | pass | 15 | op `V(nilimit0)` 1.11e-16 (limit 1e-3) |
| `coverage/models/sw_oneway/sw_oneway_tran_ipmtol` | Tolerance | pass | 15 | wave `V(nipmtol1) nrms` 5.47e-5 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 3.58e-16 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_level` | Tolerance | pass | 15 | wave `V(nlevel2) nrms` 3.58e-16 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_roff` | Tolerance | pass | 15 | op `V(nroff0)` 3.48e-16 (limit 1e-3) |
| `coverage/models/sw_oneway/sw_oneway_tran_ron` | Tolerance | pass | 15 | op `V(nron2)` 1.11e-16 (limit 1e-3) |
| `coverage/models/sw_oneway/sw_oneway_tran_vh` | Tolerance | pass | 15 | wave `V(nvh2) nrms` 1.76e-10 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vser` | Tolerance | pass | 15 | wave `V(nbase) nrms` 3.57e-16 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vt` | Tolerance | pass | 15 | op `V(nvt2)` 2.22e-16 (limit 1e-3) |
| `coverage/models/txl/txl_tran_c` | Tolerance | pass | 15 | wave `V(oc2) nrms` 8.91e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_g` | Tolerance | pass | 15 | wave `V(og2) nrms` 3.60e-9 (limit 5e-3) |
| `coverage/models/txl/txl_tran_iplength` | Tolerance | pass | 15 | wave `V(oiplength2) nrms` 1.54e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_l` | Tolerance | pass | 15 | wave `V(ol2) nrms` 7.11e-6 (limit 5e-3) |
| `coverage/models/txl/txl_tran_len` | Tolerance | pass | 15 | wave `V(olen2) nrms` 1.54e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_length` | Tolerance | pass | 15 | wave `V(olength2) nrms` 1.54e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_r` | Tolerance | pass | 15 | wave `V(or2) nrms` 6.23e-10 (limit 5e-3) |
| `coverage/models/types/mesfet_vds0` | Tolerance | pass | 29 | wave `run 2 I(Vg) nrms` 4.85e-7 (limit 5e-3) |
| `coverage/models/types/types_bjt` | Tolerance | pass | 181 | wave `run 3 Ie(Q2) nrms` 5.31e-8 (limit 5e-3) |
| `coverage/models/types/types_bjt_lateral` | Tolerance | pass | 141 | wave `run 3 I(Vs) nrms` 6.13e-8 (limit 5e-3) |
| `coverage/models/types/types_bsim` | Tolerance | pass | 561 | wave `run 1 I(Vd) nrms` 6.88e-16 (limit 5e-3) |
| `coverage/models/types/types_diode` | Tolerance | pass | 9 | wave `I(D2) nrms` 1.83e-5 (limit 5e-3) |
| `coverage/models/types/types_igbt` | KnownDiff | known-diff | 351 | wave `run 4 Is(m1:Z1) max` 1.00e0 (limit 5e-2) |
| `coverage/models/types/types_jfet_mesfet` | KnownDiff | known-diff | 225 | wave `run 4 Is(Z1) max` 7.49e-1 (limit 5e-2) |
| `coverage/models/types/types_mos` | Tolerance | pass | 481 | wave `run 1 Id(MP6) nrms` 3.17e-7 (limit 5e-3) |
| `coverage/models/types/types_switch` | Tolerance | pass | 69 | wave `I(W4) nrms` 1.31e-2 (limit 2e-2) |
| `coverage/models/types/types_vdmos` | Tolerance | pass | 291 | wave `run 4 I(Edp) nrms` 1.34e-4 (limit 5e-3) |
| `coverage/models/types/types_vdmos_np` | Tolerance | pass | 141 | wave `run 4 I(Edp) nrms` 1.34e-4 (limit 5e-3) |
| `coverage/models/urc/urc_ac` | Tolerance | pass | 1199 | wave `I(Uipn2#rlo2) nrms` 4.40e-9 (limit 5e-3) |
| `coverage/models/urc/urc_tran_cperl` | Tolerance | pass | 15 | struct `run 1 time span` 2.25e-14 (limit 1e-3) |
| `coverage/models/urc/urc_tran_ipn` | Tolerance | pass | 15 | wave `V(oipn2) nrms` 2.94e-13 (limit 5e-3) |
| `coverage/models/urc/urc_tran_k` | Tolerance | pass | 15 | struct `run 1 time span` 2.25e-14 (limit 1e-3) |
| `coverage/models/urc/urc_tran_rperl` | Tolerance | pass | 15 | struct `run 1 time span` 2.25e-14 (limit 1e-3) |
| `coverage/models/vbic/vbic_ac1` | Tolerance | pass | 464 | wave `Is(Qbase) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac2` | Tolerance | pass | 248 | wave `Is(Qbase) nrms` 8.96e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac3` | Tolerance | pass | 464 | wave `Is(Qcbeo2) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac4` | Tolerance | pass | 248 | wave `Is(Qtr0) nrms` 8.97e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_ac5` | KnownDiff | known-diff | 248 | wave `Is(Qipm2) nrms` 1.47e-2 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc1` | KnownDiff | known-diff | 625 | wave `run 3 Ic(Qis2) nrms` 6.71e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc10` | Tolerance | pass | 193 | wave `run 2 Ib(Qbase) nrms` 1.33e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc2` | Tolerance | pass | 409 | wave `run 1 Ie(Qnci2) nrms` 3.75e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc3` | Tolerance | pass | 625 | wave `run 2 Ib(Qrcx0) nrms` 1.88e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc4` | Tolerance | pass | 193 | wave `run 2 Ib(Qbase) nrms` 1.33e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc5` | Tolerance | pass | 625 | wave `run 2 Is(Qwsp1) nrms` 1.35e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc6` | Tolerance | pass | 337 | wave `run 3 Ib(Qgamm2) nrms` 1.65e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc7` | Tolerance | pass | 625 | wave `run 2 Ib(Qebbe2) nrms` 1.36e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc8` | Tolerance | pass | 409 | wave `run 2 Ib(Qlevel0) nrms` 1.33e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_dc9` | Tolerance | pass | 361 | wave `run 2 Ib(Qiparea0) nrms` 1.34e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_noise_afn` | Tolerance | pass | 128 | wave `run 3 v(Q1.rs) nrms` 4.07e-8 (limit 5e-3) |
| `coverage/models/vbic/vbic_noise_bfn` | Tolerance | pass | 128 | wave `run 3 v(Q1.rs) nrms` 4.07e-8 (limit 5e-3) |
| `coverage/models/vbic/vbic_noise_kfn` | Tolerance | pass | 128 | wave `run 3 v(Q1.rs) nrms` 4.07e-8 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp1` | Tolerance | pass | 625 | wave `run 3 Ib(Qeane2) nrms` 8.35e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp2` | Tolerance | pass | 337 | wave `run 3 Ib(Qxis0) nrms` 1.99e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp3` | Tolerance | pass | 625 | wave `run 1 Ib(Qxrbi2) nrms` 1.31e-3 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp4` | Tolerance | pass | 337 | wave `run 1 Ic(Qtnf2) nrms` 8.92e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp5` | Tolerance | pass | 625 | wave `run 2 Ib(Qdtemp0) nrms` 5.68e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_temp6` | Tolerance | pass | 121 | wave `run 1 Ib(Qiptemp0) nrms` 4.28e-4 (limit 5e-3) |
| `coverage/models/vbic/vbic_tran_cjc` | Tolerance | pass | 27 | wave `V(bcjc1) max` 6.75e-4 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_cje` | Tolerance | pass | 27 | wave `V(bcje0) max` 1.38e-3 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_qtf` | Tolerance | pass | 27 | wave `V(bqtf1) max` 6.86e-3 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_rth` | Tolerance | pass | 27 | wave `V(brth1) max` 9.84e-4 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_td` | Tolerance | pass | 27 | wave `V(btd2) max` 1.24e-2 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_tf` | Tolerance | pass | 27 | wave `V(btf1) max` 1.52e-2 (limit 5e-2) |
| `coverage/models/vbic/vbic_tran_tr` | Tolerance | pass | 27 | wave `V(btr2) max` 1.04e-2 (limit 5e-2) |
| `coverage/models/vdmos/vdmos_ac1` | Tolerance | pass | 389 | wave `V(vdd) nrms` 2.01e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_ac2` | Tolerance | pass | 209 | wave `V(vdd) nrms` 2.14e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc1` | Tolerance | pass | 791 | wave `run 3 Is(Mkp2) nrms` 1.04e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc2` | Tolerance | pass | 431 | wave `run 3 Is(Mrs2) nrms` 1.70e-4 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc3` | Tolerance | pass | 791 | wave `run 3 Is(Mrds0) nrms` 6.84e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc4` | Tolerance | pass | 431 | wave `run 5 Is(Ml0) nrms` 1.56e-4 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc5` | Tolerance | pass | 791 | wave `run 5 Is(Mwmax2) nrms` 2.60e-5 (limit 5e-3) |
| `coverage/models/vdmos/vdmos_dc6` | Tolerance | pass | 461 | wave `run 5 Is(Mipl0) nrms` 1.56e-4 (limit 5e-3) |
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
| `coverage/models/vdmos/vdmos_tran_cjo` | Tolerance | pass | 27 | wave `V(dbase) nrms` 3.26e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_rg` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c1` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c2` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c3` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c4` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c5` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_c6` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_cheatsink` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_iexponent` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_imult` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_iprthetaja` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_iptambient` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r1` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r2` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r3` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r4` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r5` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_r6` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_rthetaja` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_th_tambient` | Tolerance | pass | 27 | wave `V(dbase) nrms` 2.75e-3 (limit 2e-2) |
| `coverage/models/vdmos/vdmos_tran_tt` | Tolerance | pass | 27 | wave `V(dtt2) nrms` 6.63e-3 (limit 2e-2) |
| `devices/bjt_ce` | Tolerance | pass | 14 | op `Ib(Q1)` 3.18e-8 (limit 1e-3) |
| `devices/buck_ideal` | Tolerance | pass | 17 | wave `V(sw) nrms` 7.21e-3 (limit 1e-2) |
| `devices/cap_lser_tran` | Tolerance | pass | 24 | wave `I(C3) nrms` 1.49e-7 (limit 5e-3) |
| `devices/cap_parallel_xn` | Tolerance | pass | 59 | wave `I(R5) max` 1.39e-8 (limit 5e-2) |
| `devices/cmos_inverter` | Tolerance | pass | 28 | wave `Is(M2) max` 1.38e-3 (limit 5e-2) |
| `devices/ind_hysteretic` | Tolerance | pass | 15 | wave `V(a) max` 9.23e-4 (limit 5e-2) |
| `devices/model_name_two_types` | Tolerance | pass | 14 | op `I(R2)` 1.38e-7 (limit 1e-3) |
| `devices/rectifier` | Tolerance | pass | 23 | wave `I(C1) max` 5.46e-4 (limit 5e-2) |
| `diode/breakdown_dc` | Tolerance | pass | 67 | wave `run 1 I(R3) max` 2.81e-5 (limit 5e-2) |
| `diode/extras_tran` | KnownDiff | known-diff | 18 | wave `V(a) max` 8.05e-1 (limit 5e-2) |
| `diode/recomb_ikf_dc` | Tolerance | pass | 31 | wave `run 1 I(D1) nrms` 2.70e-6 (limit 5e-3) |
| `diode/sidewall_ac` | Tolerance | pass | 32 | wave `V(b) nrms` 1.15e-5 (limit 5e-3) |
| `diode/sidewall_dc` | Tolerance | pass | 25 | wave `run 1 I(D3) nrms` 2.11e-6 (limit 5e-3) |
| `diode/trr_kcl` | Tolerance | pass | 14 | wave `V(a) max` 2.85e-2 (limit 5e-2) |
| `diode/trr_ring` | Tolerance | pass | 9 | meas `ilavg` 2.69e-4 (limit 1e-3) |
| `diode/trr_snap` | Tolerance | pass | 7 | wave `I(D1) max` 3.18e-2 (limit 5e-2) |
| `ekv/ac_bulk` | Tolerance | pass | 530 | op `I(Vs4)` 2.93e-4 (limit 1e-3) |
| `ekv/ac_clm` | Tolerance | pass | 530 | op `I(Vs4)` 2.92e-4 (limit 1e-3) |
| `ekv/ac_drain` | Tolerance | pass | 530 | op `I(Vs4)` 2.93e-4 (limit 1e-3) |
| `ekv/ac_gate` | Tolerance | pass | 530 | op `I(Vs4)` 2.93e-4 (limit 1e-3) |
| `ekv/dc_iv` | Tolerance | pass | 761 | wave `run 3 Is(M1) nrms` 7.19e-5 (limit 5e-3) |
| `ekv/dc_misc` | Tolerance | pass | 181 | wave `run 3 I(Vd2) nrms` 6.30e-5 (limit 5e-3) |
| `ekv/noise` | Tolerance | pass | 52 | op `Is(M1)` 6.21e-5 (limit 1e-3) |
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
| `hisimhv/ac_nqs` | Tolerance | pass | 26 | wave `V(dd2) nrms` 1.33e-3 (limit 5e-3) |
| `hisimhv/dc_iv` | Tolerance | pass | 241 | wave `run 6 I(Vd) nrms` 9.07e-8 (limit 5e-3) |
| `hisimhv/dc_temp` | Tolerance | pass | 73 | wave `run 3 I(Vd) nrms` 1.54e-7 (limit 5e-3) |
| `hisimhv/noise` | Tolerance | pass | 48 | wave `v(M2.rd) nrms` 3.33e-4 (limit 5e-3) |
| `hisimhv/tran` | Tolerance | pass | 42 | wave `I(Vin2) max` 1.73e-1 (limit 2e-1) |
| `hisimhv/tran_nqs` | Tolerance | pass | 27 | wave `I(Vg) max` 1.70e-1 (limit 2e-1) |
| `ic/ic_diff_op` | Tolerance | pass | 33 | op `run 1 I(R2)` 4.33e-15 (limit 1e-3) |
| `ic/ic_hold_ac` | Tolerance | pass | 13 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `ic/ic_hold_op` | Tolerance | pass | 19 | op `run 2 I(V1)` 1.85e-16 (limit 1e-3) |
| `ic/ic_hold_tran` | Tolerance | pass | 18 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `ic/ic_mixed_tran` | Tolerance | pass | 39 | op `V(b)` 2.25e-10 (limit 1e-3) |
| `ic/ic_op` | Tolerance | pass | 23 | wave `I(C1) max` 2.58e-9 (limit 5e-2) |
| `ic/nodeset_latch` | Tolerance | pass | 19 | op `V(c1)` 6.01e-8 (limit 1e-3) |
| `ic/uic_discharge` | Tolerance | pass | 17 | wave `I(C1) max` 4.37e-10 (limit 5e-2) |
| `igbt/ac_on` | Tolerance | pass | 16 | op `Ic(Z1)` 4.33e-4 (limit 1e-3) |
| `igbt/crss_off` | Tolerance | pass | 10 | wave `run 1 I(Vg1) max` 4.00e-2 (limit 5e-2) |
| `igbt/dc_default` | Tolerance | pass | 21 | wave `run 1 Ic(Z1) max` 1.62e-2 (limit 5e-2) |
| `igbt/dc_params` | Tolerance | pass | 17 | wave `run 2 Ic(Z1) nrms` 7.22e-5 (limit 5e-3) |
| `igbt/gate_charge` | Tolerance | pass | 9 | meas `tq` 6.23e-5 (limit 1e-3) |
| `igbt/pigbt_area` | Tolerance | pass | 13 | wave `run 1 Ic(Z1) nrms` 1.77e-5 (limit 5e-3) |
| `igbt/temp` | Tolerance | pass | 19 | wave `run 1 Ic(Z1) max` 7.91e-4 (limit 5e-2) |
| `igbt/tran_inductive` | Tolerance | pass | 13 | op `I(L1)` 2.21e-3 (limit 5e-3) |
| `igbt/tran_resistive` | Tolerance | pass | 15 | op `Ic(Z1)` 2.18e-3 (limit 5e-3) |
| `jfet/caps_temp_ac` | Tolerance | pass | 107 | wave `run 1 V(d2) nrms` 2.98e-4 (limit 5e-3) |
| `jfet/diffpair_tran` | Tolerance | pass | 78 | wave `Ig(J3) max` 1.30e-5 (limit 5e-2) |
| `jfet/ionization_dc` | Tolerance | pass | 35 | wave `Is(J2) nrms` 3.12e-9 (limit 5e-3) |
| `jfet/noise_nlev` | Tolerance | pass | 81 | wave `v(J1.sid) nrms` 3.62e-8 (limit 5e-3) |
| `jfet/temp_dc` | Tolerance | pass | 91 | wave `run 1 Is(J1) nrms` 1.21e-6 (limit 5e-3) |
| `kicad/import_amp_design` | Tolerance | pass | 17 | op `I(Vsup1)` 2.27e-5 (limit 1e-3) |
| `kicad/import_ldo_design` | Tolerance | pass | 20 | op `I(xdut:R3)` 6.30e-8 (limit 1e-3) |
| `library/1N4001` | Tolerance | pass | 30 | meas `trr` 8.82e-5 (limit 1e-3) |
| `library/1N4002` | Tolerance | pass | 30 | meas `trr` 8.82e-5 (limit 1e-3) |
| `library/1N4003` | Tolerance | pass | 30 | meas `trr` 8.82e-5 (limit 1e-3) |
| `library/1N4004` | Tolerance | pass | 30 | meas `trr` 8.82e-5 (limit 1e-3) |
| `library/1N4005` | Tolerance | pass | 30 | meas `trr` 8.57e-5 (limit 1e-3) |
| `library/1N4006` | Tolerance | pass | 30 | meas `trr` 8.57e-5 (limit 1e-3) |
| `library/1N4007` | Tolerance | pass | 30 | meas `trr` 1.53e-4 (limit 1e-3) |
| `library/1N4148` | Tolerance | pass | 30 | meas `trr` 1.17e-4 (limit 1e-3) |
| `library/1N4728A` | Tolerance | pass | 29 | meas `ir` 5.34e-7 (limit 1e-3) |
| `library/1N4729A` | Tolerance | pass | 29 | meas `ir` 6.06e-7 (limit 1e-3) |
| `library/1N4730A` | Tolerance | pass | 29 | meas `ir` 6.77e-7 (limit 1e-3) |
| `library/1N4731A` | Tolerance | pass | 29 | op `V(kb)` 7.70e-7 (limit 1e-3) |
| `library/1N4732A` | Tolerance | pass | 29 | meas `ir` 7.21e-7 (limit 1e-3) |
| `library/1N4733A` | Tolerance | pass | 29 | op `V(ka)` 2.67e-7 (limit 1e-3) |
| `library/1N4734A` | Tolerance | pass | 29 | meas `zzk` 5.65e-8 (limit 1e-3) |
| `library/1N4735A` | Tolerance | pass | 29 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/1N4736A` | Tolerance | pass | 29 | meas `ir` 2.75e-7 (limit 1e-3) |
| `library/1N4737A` | Tolerance | pass | 29 | meas `ir` 2.75e-7 (limit 1e-3) |
| `library/1N4738A` | Tolerance | pass | 29 | meas `zzk` 5.65e-8 (limit 1e-3) |
| `library/1N4739A` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/1N4740A` | Tolerance | pass | 29 | meas `ir` 1.76e-6 (limit 1e-3) |
| `library/1N4741A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4742A` | Tolerance | pass | 29 | meas `ir` 2.97e-6 (limit 1e-3) |
| `library/1N4743A` | Tolerance | pass | 29 | meas `ir` 5.47e-7 (limit 1e-3) |
| `library/1N4744A` | Tolerance | pass | 29 | meas `ir` 1.21e-6 (limit 1e-3) |
| `library/1N4745A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4746A` | Tolerance | pass | 29 | meas `ir` 1.09e-6 (limit 1e-3) |
| `library/1N4747A` | Tolerance | pass | 29 | meas `ir` 3.50e-6 (limit 1e-3) |
| `library/1N4748A` | Tolerance | pass | 29 | meas `ir` 2.41e-6 (limit 1e-3) |
| `library/1N4749A` | Tolerance | pass | 29 | meas `ir` 2.37e-7 (limit 1e-3) |
| `library/1N4750A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4751A` | Tolerance | pass | 29 | meas `ir` 2.39e-6 (limit 1e-3) |
| `library/1N4752A` | Tolerance | pass | 29 | meas `ir` 2.39e-6 (limit 1e-3) |
| `library/1N5408` | Tolerance | pass | 30 | meas `trr` 1.92e-4 (limit 1e-3) |
| `library/1N5711` | Tolerance | pass | 30 | wave `I(Vct) max` 3.03e-5 (limit 5e-2) |
| `library/1N5817` | Tolerance | pass | 32 | meas `ict` 1.10e-7 (limit 1e-3) |
| `library/1N5818` | Tolerance | pass | 32 | meas `ict` 1.25e-7 (limit 1e-3) |
| `library/1N5819` | Tolerance | pass | 32 | meas `ict` 1.13e-7 (limit 1e-3) |
| `library/1N5820` | Tolerance | pass | 32 | op `V(kb)` 2.14e-7 (limit 1e-3) |
| `library/1N5821` | Tolerance | pass | 32 | op `V(kb)` 1.43e-7 (limit 1e-3) |
| `library/1N5822` | Tolerance | pass | 30 | meas `ict` 1.30e-7 (limit 1e-3) |
| `library/1N914` | Tolerance | pass | 30 | meas `trr` 1.20e-4 (limit 1e-3) |
| `library/1SS355VM` | Tolerance | pass | 31 | meas `ict` 9.15e-8 (limit 1e-3) |
| `library/1SS380VM` | Tolerance | pass | 31 | meas `ict` 8.89e-8 (limit 1e-3) |
| `library/1SS390SM` | Tolerance | pass | 31 | meas `irv` 2.24e-6 (limit 1e-3) |
| `library/1SS400SM` | Tolerance | pass | 31 | meas `irv` 1.87e-7 (limit 1e-3) |
| `library/2N2222A` | Tolerance | pass | 78 | wave `V(cw) nrms` 6.62e-4 (limit 5e-3) |
| `library/2N2907A` | Tolerance | pass | 78 | wave `V(cw) nrms` 5.43e-4 (limit 5e-3) |
| `library/2N3055` | Tolerance | pass | 44 | meas `vbe` 5.16e-8 (limit 1e-3) |
| `library/2N3819` | Tolerance | pass | 12 | meas `gfs` 2.47e-11 (limit 1e-3) |
| `library/2N3904` | Tolerance | pass | 78 | wave `V(cw) nrms` 4.81e-4 (limit 5e-3) |
| `library/2N3906` | Tolerance | pass | 78 | wave `V(cw) nrms` 3.23e-5 (limit 5e-3) |
| `library/2N4124` | Tolerance | pass | 87 | wave `V(cw) nrms` 3.07e-4 (limit 5e-3) |
| `library/2N4126` | Tolerance | pass | 90 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2N4401` | Tolerance | pass | 78 | wave `V(cw) nrms` 3.00e-4 (limit 5e-3) |
| `library/2N4403` | Tolerance | pass | 78 | meas `ts` 1.29e-4 (limit 1e-3) |
| `library/2N4416` | Tolerance | pass | 12 | meas `gfs` 8.53e-11 (limit 1e-3) |
| `library/2N5089` | Tolerance | pass | 89 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2N5210` | Tolerance | pass | 72 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2N5401` | Tolerance | pass | 53 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/2N5432` | Tolerance | pass | 12 | op `V(s3)` 4.72e-11 (limit 1e-3) |
| `library/2N5434` | Tolerance | pass | 12 | op `V(s3)` 5.15e-11 (limit 1e-3) |
| `library/2N5457` | Tolerance | pass | 12 | op `V(s3)` 1.06e-10 (limit 1e-3) |
| `library/2N5458` | Tolerance | pass | 12 | op `V(s3)` 8.42e-11 (limit 1e-3) |
| `library/2N5459` | Tolerance | pass | 12 | meas `gfs` 2.00e-11 (limit 1e-3) |
| `library/2N5460` | Tolerance | pass | 12 | meas `gfs` 1.10e-10 (limit 1e-3) |
| `library/2N5461` | Tolerance | pass | 12 | op `V(s3)` 1.67e-10 (limit 1e-3) |
| `library/2N5484` | Tolerance | pass | 12 | op `V(s3)` 1.44e-10 (limit 1e-3) |
| `library/2N5485` | Tolerance | pass | 12 | op `V(s3)` 1.32e-10 (limit 1e-3) |
| `library/2N5486` | Tolerance | pass | 12 | op `V(s3)` 1.40e-10 (limit 1e-3) |
| `library/2N5551` | Tolerance | pass | 53 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2N7000` | Tolerance | pass | 41 | op `V(sd)` 4.26e-8 (limit 1e-3) |
| `library/2N7002` | Tolerance | pass | 41 | op `V(sd)` 4.26e-8 (limit 1e-3) |
| `library/2SA1037AK` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SA1514K` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SA1576U3` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SA1576UB` | Tolerance | pass | 71 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SA1579U3` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SA1774` | Tolerance | pass | 99 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SA1774EB` | Tolerance | pass | 99 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SA2018` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SA2029` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SA2030` | Tolerance | pass | 131 | meas `vbelow` 5.67e-8 (limit 1e-3) |
| `library/2SA2119K` | Tolerance | pass | 66 | meas `vbelow` 5.68e-8 (limit 1e-3) |
| `library/2SAR372P5` | Tolerance | pass | 103 | meas `vbelow` 5.68e-8 (limit 1e-3) |
| `library/2SAR512P` | Tolerance | pass | 111 | wave `V(cw) nrms` 3.79e-4 (limit 5e-3) |
| `library/2SAR512P5` | Tolerance | pass | 82 | wave `V(cw) nrms` 4.05e-4 (limit 5e-3) |
| `library/2SAR512R` | Tolerance | pass | 92 | wave `V(cw) nrms` 1.89e-4 (limit 5e-3) |
| `library/2SAR513R` | Tolerance | pass | 106 | wave `V(cw) nrms` 9.22e-5 (limit 5e-3) |
| `library/2SAR514P` | Tolerance | pass | 88 | meas `ts` 4.68e-5 (limit 1e-3) |
| `library/2SAR514P5` | Tolerance | pass | 92 | wave `V(cw) nrms` 1.39e-4 (limit 5e-3) |
| `library/2SAR522M` | Tolerance | pass | 109 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SAR522UB` | Tolerance | pass | 100 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SAR523EB` | Tolerance | pass | 90 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SAR523M` | Tolerance | pass | 91 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SAR523UB` | Tolerance | pass | 100 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SAR533P5` | Tolerance | pass | 113 | meas `ts` 9.51e-5 (limit 1e-3) |
| `library/2SAR542F3` | Tolerance | pass | 106 | wave `V(cw) nrms` 2.32e-4 (limit 5e-3) |
| `library/2SAR542P` | Tolerance | pass | 129 | meas `ts` 5.26e-5 (limit 1e-3) |
| `library/2SAR543R` | Tolerance | pass | 134 | meas `ts` 5.32e-5 (limit 1e-3) |
| `library/2SAR544P` | Tolerance | pass | 77 | meas `ts` 1.10e-5 (limit 1e-3) |
| `library/2SAR544P5` | Tolerance | pass | 111 | meas `ts` 8.97e-5 (limit 1e-3) |
| `library/2SAR544R` | Tolerance | pass | 134 | meas `ts` 5.11e-5 (limit 1e-3) |
| `library/2SAR552P` | Tolerance | pass | 86 | meas `ts` 5.58e-5 (limit 1e-3) |
| `library/2SAR552P5` | Tolerance | pass | 91 | wave `V(cw) nrms` 2.51e-4 (limit 5e-3) |
| `library/2SAR553R` | Tolerance | pass | 98 | meas `ts` 5.36e-5 (limit 1e-3) |
| `library/2SAR554P` | Tolerance | pass | 102 | wave `V(cw) nrms` 2.44e-4 (limit 5e-3) |
| `library/2SAR562F3` | Tolerance | pass | 95 | wave `V(cw) nrms` 1.28e-4 (limit 5e-3) |
| `library/2SAR564F3` | Tolerance | pass | 116 | meas `ts` 4.70e-5 (limit 1e-3) |
| `library/2SAR567F3` | Tolerance | pass | 88 | meas `ts` 1.95e-5 (limit 1e-3) |
| `library/2SAR573D3` | Tolerance | pass | 114 | wave `V(cw) nrms` 3.43e-4 (limit 5e-3) |
| `library/2SAR583D3` | Tolerance | pass | 95 | wave `V(cw) nrms` 3.78e-4 (limit 5e-3) |
| `library/2SAR586D3` | Tolerance | pass | 109 | wave `V(cw) nrms` 8.92e-5 (limit 5e-3) |
| `library/2SAR586J` | Tolerance | pass | 96 | wave `V(cw) nrms` 1.55e-4 (limit 5e-3) |
| `library/2SAR587D3` | Tolerance | pass | 70 | op `V(ev)` 5.67e-8 (limit 1e-3) |
| `library/2SB1197K` | Tolerance | pass | 80 | op `V(ev)` 5.67e-8 (limit 1e-3) |
| `library/2SB1198K` | Tolerance | pass | 80 | meas `vbe` 5.64e-8 (limit 1e-3) |
| `library/2SB1590K` | Tolerance | pass | 80 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SB1689` | Tolerance | pass | 80 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2SB1697` | Tolerance | pass | 79 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SB1705` | Tolerance | pass | 89 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SB1708` | Tolerance | pass | 79 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2SB1709` | Tolerance | pass | 70 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2SC2411K` | Tolerance | pass | 89 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2SC2412K` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SC4081U3` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SC4081UB` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SC4097` | Tolerance | pass | 71 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SC4098` | Tolerance | pass | 80 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SC4617` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SC4617EB` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SC4618` | Tolerance | pass | 71 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2SC5585` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SC5658` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SC5663` | Tolerance | pass | 90 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SCR502U3` | Tolerance | pass | 82 | op `V(ev)` 5.67e-8 (limit 1e-3) |
| `library/2SCR502UB` | Tolerance | pass | 91 | op `V(ev)` 5.67e-8 (limit 1e-3) |
| `library/2SCR513R` | Tolerance | pass | 88 | meas `ts` 1.86e-5 (limit 1e-3) |
| `library/2SCR514P` | Tolerance | pass | 79 | wave `V(cw) nrms` 4.75e-4 (limit 5e-3) |
| `library/2SCR522M` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SCR522UB` | Tolerance | pass | 90 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SCR523EB` | Tolerance | pass | 81 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SCR523M` | Tolerance | pass | 91 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SCR523UB` | Tolerance | pass | 91 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SCR533P` | Tolerance | pass | 97 | meas `ts` 1.85e-4 (limit 1e-3) |
| `library/2SCR542F3` | Tolerance | pass | 88 | wave `V(cw) nrms` 9.04e-5 (limit 5e-3) |
| `library/2SCR542P` | Tolerance | pass | 91 | meas `ts` 4.27e-5 (limit 1e-3) |
| `library/2SCR543R` | Tolerance | pass | 125 | wave `V(cw) nrms` 8.15e-5 (limit 5e-3) |
| `library/2SCR552P5` | Tolerance | pass | 144 | meas `ts` 4.87e-5 (limit 1e-3) |
| `library/2SCR554P` | Tolerance | pass | 79 | wave `V(cw) nrms` 1.75e-4 (limit 5e-3) |
| `library/2SCR563F3` | Tolerance | pass | 115 | meas `ts` 3.46e-5 (limit 1e-3) |
| `library/2SCR572D3` | Tolerance | pass | 111 | meas `ts` 2.19e-5 (limit 1e-3) |
| `library/2SCR582D3` | Tolerance | pass | 86 | meas `ts` 5.09e-4 (limit 1e-3) |
| `library/2SD1757K` | Tolerance | pass | 89 | op `V(ev)` 5.66e-8 (limit 1e-3) |
| `library/2SD1782K` | Tolerance | pass | 80 | meas `vbe` 5.65e-8 (limit 1e-3) |
| `library/2SD2114K` | Tolerance | pass | 71 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SD2153` | Tolerance | pass | 70 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/2SD2652` | Tolerance | pass | 90 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SD2653` | Tolerance | pass | 98 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SD2653K` | Tolerance | pass | 89 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/2SD2657` | Tolerance | pass | 104 | op `V(el)` 5.68e-8 (limit 1e-3) |
| `library/2SD2657K` | Tolerance | pass | 80 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SD2671` | Tolerance | pass | 109 | op `V(ev)` 5.67e-8 (limit 1e-3) |
| `library/2SD2673` | Tolerance | pass | 102 | meas `vbelow` 5.68e-8 (limit 1e-3) |
| `library/2SD2674` | Tolerance | pass | 90 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2SD2675` | Tolerance | pass | 81 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/2SD2700` | Tolerance | pass | 70 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/2SD2702` | Tolerance | pass | 102 | op `V(el)` 5.67e-8 (limit 1e-3) |
| `library/2SD2707` | Tolerance | pass | 99 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/30BQ060` | Tolerance | pass | 32 | meas `ict` 9.56e-8 (limit 1e-3) |
| `library/4N35` | Tolerance | pass | 14 | meas `ton` 4.26e-6 (limit 1e-3) |
| `library/6N137` | Tolerance | pass | 22 | meas `tplh` 1.89e-3 (limit 1e-2) |
| `library/74HC00` | Tolerance | pass | 17 | edge `V(y)` 1.04e-4 (limit 5e-4) |
| `library/74HC02` | Tolerance | pass | 17 | edge `V(y)` 1.12e-4 (limit 5e-4) |
| `library/74HC04` | Tolerance | pass | 28 | edge `V(outd)` 2.50e-5 (limit 5e-4) |
| `library/74HC14` | Tolerance | pass | 17 | wave `V(outb) nrms` 1.44e-3 (limit 3e-2) |
| `library/74HC4051` | Tolerance | pass | 16 | edge `V(z)` 1.28e-6 (limit 5e-4) |
| `library/74HC4066` | Tolerance | pass | 16 | edge `V(zd)` 3.53e-5 (limit 5e-4) |
| `library/74HC74` | Tolerance | pass | 18 | meas `qrd` 1.90e-3 (limit 1e-2) |
| `library/74LVC1G00` | Tolerance | pass | 19 | edge `V(yt)` 4.04e-5 (limit 5e-4) |
| `library/74LVC1G04` | Tolerance | pass | 17 | edge `V(yt)` 6.42e-5 (limit 5e-4) |
| `library/74LVC1G04_chain` | Tolerance | pass | 16 | wave `V(n100) nrms` 1.36e-1 (limit 2e-1) |
| `library/74LVC1G08` | Tolerance | pass | 19 | edge `V(yt)` 2.94e-5 (limit 5e-4) |
| `library/74LVC1G14` | Tolerance | pass | 21 | wave `V(yt) nrms` 2.23e-3 (limit 3e-2) |
| `library/74LVC1G32` | Tolerance | pass | 19 | edge `V(yt)` 2.94e-5 (limit 5e-4) |
| `library/74LVC1G74` | Tolerance | pass | 18 | edge `V(q)` 1.88e-5 (limit 5e-4) |
| `library/ALU_1000U_16V` | Tolerance | pass | 17 | wave `Ix(x1:a) nrms` 8.37e-14 (limit 5e-3) |
| `library/AMS1117-3.3` | Tolerance | pass | 20 | meas `iq` 1.59e-12 (limit 1e-3) |
| `library/AMS1117-5.0` | Tolerance | pass | 20 | meas `iq` 7.93e-12 (limit 1e-3) |
| `library/AO3400` | Tolerance | pass | 51 | meas `tq` 1.04e-6 (limit 1e-3) |
| `library/AO3400A` | Tolerance | pass | 51 | meas `tq` 1.04e-6 (limit 1e-3) |
| `library/AO3401A` | Tolerance | pass | 46 | meas `tq` 5.16e-6 (limit 1e-3) |
| `library/AO3423` | Tolerance | pass | 46 | meas `tq` 1.05e-6 (limit 1e-3) |
| `library/AO4614B_N` | Tolerance | pass | 46 | wave `V(gq) max` 4.56e-5 (limit 5e-2) |
| `library/AO4614B_P` | Tolerance | pass | 41 | meas `tq` 1.78e-6 (limit 1e-3) |
| `library/AO4630_N` | Tolerance | pass | 51 | meas `tq` 5.47e-6 (limit 1e-3) |
| `library/AO4630_P` | Tolerance | pass | 46 | meas `tq` 3.78e-6 (limit 1e-3) |
| `library/AO6407` | Tolerance | pass | 46 | meas `tq` 9.01e-7 (limit 1e-3) |
| `library/AO6408` | Tolerance | pass | 56 | meas `tq` 1.07e-6 (limit 1e-3) |
| `library/AO6608_N` | Tolerance | pass | 51 | meas `tq` 7.22e-6 (limit 1e-3) |
| `library/AO6608_P` | Tolerance | pass | 46 | meas `tq` 3.09e-6 (limit 1e-3) |
| `library/AOB2140L` | Tolerance | pass | 46 | meas `tq` 8.30e-5 (limit 1e-3) |
| `library/AOB2144L` | Tolerance | pass | 46 | meas `tq` 6.17e-5 (limit 1e-3) |
| `library/AOB2146L` | Tolerance | pass | 46 | meas `tq` 4.54e-5 (limit 1e-3) |
| `library/AOB2500L` | Tolerance | pass | 46 | meas `tq` 2.24e-4 (limit 1e-3) |
| `library/AOB66613L` | Tolerance | pass | 46 | meas `tq` 8.72e-5 (limit 1e-3) |
| `library/AOB66616L` | Tolerance | pass | 46 | meas `tq` 3.54e-5 (limit 1e-3) |
| `library/AOB66914L` | Tolerance | pass | 46 | meas `tq` 5.55e-5 (limit 1e-3) |
| `library/AOB66916L` | Tolerance | pass | 46 | meas `tq` 5.08e-5 (limit 1e-3) |
| `library/AOB66919L` | Tolerance | pass | 46 | meas `tq` 2.03e-4 (limit 1e-3) |
| `library/AOD280A60` | Tolerance | pass | 41 | meas `idr` 3.44e-4 (limit 1e-3) |
| `library/AOD4184A` | Tolerance | pass | 46 | meas `tq` 5.75e-7 (limit 1e-3) |
| `library/AOD4185` | Tolerance | pass | 41 | meas `tq` 1.42e-6 (limit 1e-3) |
| `library/AOD450` | Tolerance | pass | 41 | meas `tq` 7.91e-6 (limit 1e-3) |
| `library/AOD4504` | Tolerance | pass | 41 | meas `tq` 2.79e-4 (limit 1e-3) |
| `library/AOD536` | Tolerance | pass | 46 | meas `tq` 1.20e-6 (limit 1e-3) |
| `library/AOD66406` | Tolerance | pass | 46 | meas `tq` 8.65e-5 (limit 1e-3) |
| `library/AOE66410` | Tolerance | pass | 46 | meas `tq` 5.66e-5 (limit 1e-3) |
| `library/AOL1454` | Tolerance | pass | 46 | meas `idr` 9.65e-7 (limit 1e-3) |
| `library/AON2392` | Tolerance | pass | 46 | meas `tq` 1.99e-4 (limit 1e-3) |
| `library/AON6144` | Tolerance | pass | 46 | meas `tq` 2.29e-5 (limit 1e-3) |
| `library/AON6154` | Tolerance | pass | 46 | meas `tq` 3.70e-5 (limit 1e-3) |
| `library/AON6160` | Tolerance | pass | 41 | meas `tq` 2.71e-4 (limit 1e-3) |
| `library/AON6162` | Tolerance | pass | 46 | meas `tq` 4.48e-6 (limit 1e-3) |
| `library/AON6236` | Tolerance | pass | 46 | meas `tq` 1.98e-5 (limit 1e-3) |
| `library/AON6242` | Tolerance | pass | 46 | meas `tq` 1.27e-4 (limit 1e-3) |
| `library/AON6264E` | Tolerance | pass | 46 | meas `tq` 1.80e-6 (limit 1e-3) |
| `library/AON6266E` | Tolerance | pass | 46 | meas `tq` 9.49e-6 (limit 1e-3) |
| `library/AON6276` | Tolerance | pass | 46 | meas `tq` 6.09e-5 (limit 1e-3) |
| `library/AON6278` | Tolerance | pass | 46 | meas `tq` 6.84e-5 (limit 1e-3) |
| `library/AON6280` | Tolerance | pass | 46 | meas `tq` 8.88e-6 (limit 1e-3) |
| `library/AON6284A` | Tolerance | pass | 46 | meas `tq` 8.46e-5 (limit 1e-3) |
| `library/AON6290` | Tolerance | pass | 46 | meas `tq` 5.43e-5 (limit 1e-3) |
| `library/AON6312` | Tolerance | pass | 46 | meas `tq` 7.17e-6 (limit 1e-3) |
| `library/AON6314` | Tolerance | pass | 46 | meas `tq` 2.05e-5 (limit 1e-3) |
| `library/AON6358` | Tolerance | pass | 46 | meas `tq` 4.73e-6 (limit 1e-3) |
| `library/AON6500` | Tolerance | pass | 46 | meas `tq` 3.29e-6 (limit 1e-3) |
| `library/AON6512` | Tolerance | pass | 46 | meas `tq` 4.11e-6 (limit 1e-3) |
| `library/AON6560` | Tolerance | pass | 46 | wave `V(gq) max` 3.43e-5 (limit 5e-2) |
| `library/AON6590A` | Tolerance | pass | 46 | meas `tq` 3.46e-5 (limit 1e-3) |
| `library/AON6667_N` | Tolerance | pass | 46 | meas `tq` 1.16e-6 (limit 1e-3) |
| `library/AON6667_P` | Tolerance | pass | 41 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/AON6884` | Tolerance | pass | 46 | meas `tq` 8.98e-7 (limit 1e-3) |
| `library/AON6992_Bottom` | Tolerance | pass | 46 | meas `tq` 1.77e-5 (limit 1e-3) |
| `library/AON6992_Top` | Tolerance | pass | 46 | meas `tq` 5.11e-6 (limit 1e-3) |
| `library/AON6994_Bottom` | Tolerance | pass | 46 | meas `tq` 3.53e-5 (limit 1e-3) |
| `library/AON6994_Top` | Tolerance | pass | 46 | meas `tq` 5.11e-6 (limit 1e-3) |
| `library/AON7140` | Tolerance | pass | 46 | meas `tq` 9.66e-6 (limit 1e-3) |
| `library/AON7262E` | Tolerance | pass | 46 | meas `tq` 1.01e-5 (limit 1e-3) |
| `library/AON7407` | Tolerance | pass | 46 | meas `tq` 1.78e-6 (limit 1e-3) |
| `library/AON7422G` | Tolerance | pass | 46 | meas `tq` 1.65e-6 (limit 1e-3) |
| `library/AON7423` | Tolerance | pass | 51 | meas `igi` 2.11e-6 (limit 1e-3) |
| `library/AON7522E` | Tolerance | pass | 46 | meas `tq` 2.06e-7 (limit 1e-3) |
| `library/AONE36132_Q1` | Tolerance | pass | 46 | meas `tq` 5.70e-6 (limit 1e-3) |
| `library/AONE36132_Q2` | Tolerance | pass | 46 | meas `tq` 6.30e-6 (limit 1e-3) |
| `library/AONP36320_Q1` | Tolerance | pass | 46 | meas `tq` 6.98e-6 (limit 1e-3) |
| `library/AONP36320_Q2` | Tolerance | pass | 46 | meas `tq` 1.91e-6 (limit 1e-3) |
| `library/AONP36332_Q1` | Tolerance | pass | 46 | meas `tq` 2.55e-5 (limit 1e-3) |
| `library/AONP36332_Q2` | Tolerance | pass | 46 | meas `tq` 2.08e-5 (limit 1e-3) |
| `library/AONP36336_Q1` | Tolerance | pass | 46 | meas `tq` 1.70e-5 (limit 1e-3) |
| `library/AONP36336_Q2` | Tolerance | pass | 46 | meas `tq` 1.48e-5 (limit 1e-3) |
| `library/AONR21117` | Tolerance | pass | 41 | meas `tq` 5.39e-7 (limit 1e-3) |
| `library/AONR21305C` | Tolerance | pass | 41 | meas `tq` 1.33e-6 (limit 1e-3) |
| `library/AONR21307` | Tolerance | pass | 41 | meas `tq` 2.96e-7 (limit 1e-3) |
| `library/AONR21311C` | Tolerance | pass | 41 | meas `tq` 1.24e-6 (limit 1e-3) |
| `library/AONR21321` | Tolerance | pass | 41 | meas `tq` 7.36e-7 (limit 1e-3) |
| `library/AONR21357` | Tolerance | pass | 41 | meas `tq` 9.06e-7 (limit 1e-3) |
| `library/AONR32314` | Tolerance | pass | 46 | meas `tq` 2.27e-6 (limit 1e-3) |
| `library/AONR32320C` | Tolerance | pass | 46 | meas `tq` 2.84e-6 (limit 1e-3) |
| `library/AONR36328` | Tolerance | pass | 46 | meas `tq` 1.16e-5 (limit 1e-3) |
| `library/AONR62818` | Tolerance | pass | 46 | meas `tq` 1.05e-4 (limit 1e-3) |
| `library/AONR66406` | Tolerance | pass | 46 | meas `tq` 8.65e-5 (limit 1e-3) |
| `library/AONR66922` | Tolerance | pass | 46 | meas `tq` 1.00e-4 (limit 1e-3) |
| `library/AONR66924` | Tolerance | pass | 46 | meas `tq` 4.68e-5 (limit 1e-3) |
| `library/AONS21303C` | Tolerance | pass | 41 | meas `tq` 1.19e-6 (limit 1e-3) |
| `library/AONS21309C` | Tolerance | pass | 41 | meas `tq` 1.33e-6 (limit 1e-3) |
| `library/AONS32100` | Tolerance | pass | 46 | meas `tq` 1.17e-6 (limit 1e-3) |
| `library/AONS32302` | Tolerance | pass | 46 | meas `tq` 2.00e-6 (limit 1e-3) |
| `library/AONS32303` | Tolerance | pass | 46 | meas `tq` 1.21e-6 (limit 1e-3) |
| `library/AONS32304` | Tolerance | pass | 46 | meas `tq` 8.14e-7 (limit 1e-3) |
| `library/AONS32306` | Tolerance | pass | 46 | meas `tq` 2.39e-6 (limit 1e-3) |
| `library/AONS32310` | Tolerance | pass | 46 | meas `tq` 1.65e-6 (limit 1e-3) |
| `library/AONS36303` | Tolerance | pass | 46 | meas `tq` 5.70e-6 (limit 1e-3) |
| `library/AONS36304` | Tolerance | pass | 46 | meas `tq` 2.70e-5 (limit 1e-3) |
| `library/AONS36306` | Tolerance | pass | 46 | meas `tq` 4.86e-6 (limit 1e-3) |
| `library/AONS36308` | Tolerance | pass | 46 | meas `tq` 4.55e-6 (limit 1e-3) |
| `library/AONS36314` | Tolerance | pass | 46 | meas `tq` 1.20e-5 (limit 1e-3) |
| `library/AONS62602` | Tolerance | pass | 46 | meas `tq` 1.57e-5 (limit 1e-3) |
| `library/AONS62614` | Tolerance | pass | 46 | meas `tq` 7.13e-6 (limit 1e-3) |
| `library/AONS62618` | Tolerance | pass | 46 | meas `tq` 1.49e-5 (limit 1e-3) |
| `library/AONS62814T` | Tolerance | pass | 46 | meas `tq` 6.09e-5 (limit 1e-3) |
| `library/AONS62920` | Tolerance | pass | 46 | meas `tq` 1.88e-4 (limit 1e-3) |
| `library/AONS66402` | Tolerance | pass | 46 | meas `tq` 4.35e-5 (limit 1e-3) |
| `library/AONS66406` | Tolerance | pass | 46 | meas `tq` 8.65e-5 (limit 1e-3) |
| `library/AONS66521` | Tolerance | pass | 46 | meas `tq` 1.13e-4 (limit 1e-3) |
| `library/AONS66524` | Tolerance | pass | 46 | meas `tq` 1.80e-4 (limit 1e-3) |
| `library/AONS66612` | Tolerance | pass | 46 | meas `tq` 8.54e-5 (limit 1e-3) |
| `library/AONS66614` | Tolerance | pass | 46 | meas `tq` 1.29e-4 (limit 1e-3) |
| `library/AONS66615` | Tolerance | pass | 46 | meas `tq` 8.33e-5 (limit 1e-3) |
| `library/AONS66620` | Tolerance | pass | 46 | meas `tq` 3.56e-5 (limit 1e-3) |
| `library/AONS66641` | Tolerance | pass | 46 | meas `tq` 7.37e-5 (limit 1e-3) |
| `library/AONS66811` | Tolerance | pass | 46 | meas `tq` 8.68e-5 (limit 1e-3) |
| `library/AONS66908` | Tolerance | pass | 46 | meas `tq` 2.50e-4 (limit 1e-3) |
| `library/AONS66909` | Tolerance | pass | 46 | meas `tq` 1.35e-4 (limit 1e-3) |
| `library/AONS66916` | Tolerance | pass | 46 | meas `tq` 2.28e-4 (limit 1e-3) |
| `library/AONS66917` | Tolerance | pass | 46 | meas `tq` 1.98e-4 (limit 1e-3) |
| `library/AONS66919` | Tolerance | pass | 46 | meas `tq` 1.99e-4 (limit 1e-3) |
| `library/AONS66920` | Tolerance | pass | 46 | meas `tq` 8.72e-5 (limit 1e-3) |
| `library/AONS66923` | Tolerance | pass | 46 | meas `tq` 1.36e-4 (limit 1e-3) |
| `library/AONX36322_Q1` | Tolerance | pass | 46 | meas `tq` 2.24e-6 (limit 1e-3) |
| `library/AONX36322_Q2` | Tolerance | pass | 46 | meas `tq` 2.55e-5 (limit 1e-3) |
| `library/AONX36324_Q1` | Tolerance | pass | 46 | meas `tq` 2.24e-6 (limit 1e-3) |
| `library/AONX36324_Q2` | Tolerance | pass | 46 | meas `tq` 5.33e-6 (limit 1e-3) |
| `library/AONY36352_Bottom` | Tolerance | pass | 46 | meas `tq` 1.61e-5 (limit 1e-3) |
| `library/AONY36352_Top` | Tolerance | pass | 46 | meas `tq` 2.49e-6 (limit 1e-3) |
| `library/AONY36354_Bottom` | Tolerance | pass | 46 | meas `tq` 1.67e-5 (limit 1e-3) |
| `library/AONY36354_Top` | Tolerance | pass | 46 | meas `tq` 2.49e-6 (limit 1e-3) |
| `library/AOSP62530` | Tolerance | pass | 46 | meas `tq` 6.66e-5 (limit 1e-3) |
| `library/AOT2142L` | Tolerance | pass | 46 | meas `tq` 3.50e-5 (limit 1e-3) |
| `library/AOT66616L` | Tolerance | pass | 46 | meas `tq` 3.54e-5 (limit 1e-3) |
| `library/AOTL66401` | Tolerance | pass | 46 | meas `tq` 6.74e-5 (limit 1e-3) |
| `library/AOTL66912` | Tolerance | pass | 46 | meas `tq` 5.35e-5 (limit 1e-3) |
| `library/AOUS66414` | Tolerance | pass | 46 | meas `tq` 6.92e-5 (limit 1e-3) |
| `library/AOUS66416` | Tolerance | pass | 46 | meas `tq` 3.33e-5 (limit 1e-3) |
| `library/AP9465GEM` | Tolerance | pass | 46 | meas `tq` 4.17e-7 (limit 1e-3) |
| `library/B140` | Tolerance | pass | 32 | meas `ict` 1.10e-7 (limit 1e-3) |
| `library/B520C` | Tolerance | pass | 32 | meas `ict` 1.25e-7 (limit 1e-3) |
| `library/B530C` | Tolerance | pass | 32 | meas `ict` 1.09e-7 (limit 1e-3) |
| `library/B540C` | Tolerance | pass | 32 | meas `ict` 1.03e-7 (limit 1e-3) |
| `library/B550C` | Tolerance | pass | 32 | meas `ict` 1.21e-7 (limit 1e-3) |
| `library/B560C` | Tolerance | pass | 32 | meas `ict` 1.29e-7 (limit 1e-3) |
| `library/BAS116HY` | Tolerance | pass | 31 | meas `irv` 1.41e-5 (limit 1e-3) |
| `library/BAS16HY` | Tolerance | pass | 31 | meas `irv` 2.17e-6 (limit 1e-3) |
| `library/BAS21HY` | Tolerance | pass | 31 | wave `I(Vct) max` 5.60e-5 (limit 5e-2) |
| `library/BAS40-04HY` | Tolerance | pass | 32 | meas `ict` 2.16e-7 (limit 1e-3) |
| `library/BAS40-05HY` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/BAS40-06HY` | Tolerance | pass | 32 | meas `ict` 4.21e-7 (limit 1e-3) |
| `library/BAS40HY` | Tolerance | pass | 32 | meas `ict` 2.67e-7 (limit 1e-3) |
| `library/BAT43` | Tolerance | pass | 32 | meas `ict` 3.80e-7 (limit 1e-3) |
| `library/BAT46WJ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/BAT54` | Tolerance | pass | 32 | meas `ict` 3.30e-7 (limit 1e-3) |
| `library/BAT54AHY` | Tolerance | pass | 32 | meas `ict` 4.45e-7 (limit 1e-3) |
| `library/BAT54CHY` | Tolerance | pass | 32 | meas `ict` 4.45e-7 (limit 1e-3) |
| `library/BAT54HY` | Tolerance | pass | 32 | meas `ict` 4.44e-7 (limit 1e-3) |
| `library/BAT54SHY` | Tolerance | pass | 32 | meas `ict` 4.45e-7 (limit 1e-3) |
| `library/BAT85` | Tolerance | pass | 30 | meas `ict` 2.28e-7 (limit 1e-3) |
| `library/BAV170HY` | Tolerance | pass | 31 | meas `ict` 1.72e-7 (limit 1e-3) |
| `library/BAV199HY` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/BAV199UM` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/BAV70HY` | Tolerance | pass | 31 | meas `irv` 1.27e-7 (limit 1e-3) |
| `library/BAV99` | Tolerance | pass | 30 | meas `trr` 8.32e-5 (limit 1e-3) |
| `library/BAV99HY` | Tolerance | pass | 31 | meas `ict` 1.78e-7 (limit 1e-3) |
| `library/BAW156HY` | Tolerance | pass | 31 | meas `ict` 8.43e-8 (limit 1e-3) |
| `library/BAW56HY` | Tolerance | pass | 31 | meas `ict` 1.91e-7 (limit 1e-3) |
| `library/BC327-25` | Tolerance | pass | 34 | op `V(ev)` 5.54e-8 (limit 1e-3) |
| `library/BC337-25` | Tolerance | pass | 34 | meas `vbe` 5.54e-8 (limit 1e-3) |
| `library/BC517` | Tolerance | pass | 25 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC546B` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC547A` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC547B` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC547C` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC548B` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC556B` | Tolerance | pass | 71 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC557A` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC557B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC557C` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC807-25` | Tolerance | pass | 34 | op `V(ev)` 5.34e-8 (limit 1e-3) |
| `library/BC817-25` | Tolerance | pass | 34 | meas `vbe` 5.48e-8 (limit 1e-3) |
| `library/BC847B` | Tolerance | pass | 53 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BC847BT116` | Tolerance | pass | 71 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC848B` | Tolerance | pass | 71 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC857B` | Tolerance | pass | 53 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BC858B` | Tolerance | pass | 71 | meas `vbe` 5.68e-8 (limit 1e-3) |
| `library/BCX17` | Tolerance | pass | 104 | op `V(el)` 5.67e-8 (limit 1e-3) |
| `library/BD139` | Tolerance | pass | 43 | op `V(ev)` 5.65e-8 (limit 1e-3) |
| `library/BD140` | Tolerance | pass | 43 | op `V(ev)` 5.65e-8 (limit 1e-3) |
| `library/BF245A` | Tolerance | pass | 12 | op `V(s3)` 1.96e-11 (limit 1e-3) |
| `library/BFR92P` | Tolerance | pass | 15 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/BLM18AG601SN1` | Tolerance | pass | 27 | meas `rdc` 8.68e-13 (limit 1e-3) |
| `library/BLM18PG221SN1` | Tolerance | pass | 28 | meas `rdc` 1.15e-12 (limit 1e-3) |
| `library/BS170` | Tolerance | pass | 36 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/BSB012N03MX3` | Tolerance | pass | 46 | meas `tq` 4.61e-6 (limit 1e-3) |
| `library/BSB012NE2LX` | Tolerance | pass | 46 | meas `tq` 1.21e-6 (limit 1e-3) |
| `library/BSB013NE2LXI` | Tolerance | pass | 46 | wave `V(gq) max` 6.85e-5 (limit 5e-2) |
| `library/BSB014N04LX3` | Tolerance | pass | 46 | meas `tq` 1.48e-5 (limit 1e-3) |
| `library/BSB015N04NX3` | Tolerance | pass | 41 | meas `tq` 1.86e-5 (limit 1e-3) |
| `library/BSB017N03LX3` | Tolerance | pass | 46 | meas `tq` 3.65e-6 (limit 1e-3) |
| `library/BSC009NE2LS5I` | Tolerance | pass | 46 | meas `tq` 1.08e-6 (limit 1e-3) |
| `library/BSC010N04LSI` | Tolerance | pass | 46 | meas `tq` 1.44e-5 (limit 1e-3) |
| `library/BSC010NE2LS` | Tolerance | pass | 46 | meas `tq` 3.35e-6 (limit 1e-3) |
| `library/BSC010NE2LSI` | Tolerance | pass | 46 | wave `V(gq) max` 1.00e-4 (limit 5e-2) |
| `library/BSC011N03LS` | Tolerance | pass | 46 | meas `tq` 1.04e-6 (limit 1e-3) |
| `library/BSC014N03LS` | Tolerance | pass | 46 | meas `tq` 3.24e-6 (limit 1e-3) |
| `library/BSC014N03MS` | Tolerance | pass | 46 | meas `tq` 3.56e-6 (limit 1e-3) |
| `library/BSC014N04LSI` | Tolerance | pass | 46 | meas `tq` 1.18e-5 (limit 1e-3) |
| `library/BSC015NE2LS5I` | Tolerance | pass | 46 | meas `tq` 1.69e-6 (limit 1e-3) |
| `library/BSC016N03LS` | Tolerance | pass | 46 | meas `tq` 1.04e-5 (limit 1e-3) |
| `library/BSC016N03MS` | Tolerance | pass | 46 | meas `tq` 1.55e-5 (limit 1e-3) |
| `library/BSC016N04LS` | Tolerance | pass | 46 | meas `tq` 4.27e-5 (limit 1e-3) |
| `library/BSC018N04LS` | Tolerance | pass | 46 | meas `tq` 3.53e-5 (limit 1e-3) |
| `library/BSC018NE2LS` | Tolerance | pass | 46 | meas `tq` 4.92e-6 (limit 1e-3) |
| `library/BSC019N04NS` | Tolerance | pass | 41 | meas `tq` 1.61e-5 (limit 1e-3) |
| `library/BSC020N03LS` | Tolerance | pass | 46 | meas `tq` 1.33e-5 (limit 1e-3) |
| `library/BSC020N03MS` | Tolerance | pass | 46 | meas `tq` 3.08e-6 (limit 1e-3) |
| `library/BSC022N04LS6` | Tolerance | pass | 46 | meas `tq` 9.22e-5 (limit 1e-3) |
| `library/BSC024NE2LS` | Tolerance | pass | 46 | meas `tq` 2.75e-6 (limit 1e-3) |
| `library/BSC025N03LS` | Tolerance | pass | 46 | meas `tq` 6.85e-6 (limit 1e-3) |
| `library/BSC025N03MS` | Tolerance | pass | 46 | meas `tq` 2.91e-6 (limit 1e-3) |
| `library/BSC026N08NS5` | Tolerance | pass | 46 | meas `tq` 3.59e-5 (limit 1e-3) |
| `library/BSC027N04LS` | Tolerance | pass | 46 | meas `tq` 2.97e-5 (limit 1e-3) |
| `library/BSC028N06LS3` | Tolerance | pass | 46 | meas `tq` 6.15e-5 (limit 1e-3) |
| `library/BSC030N03LS` | Tolerance | pass | 46 | meas `tq` 1.15e-5 (limit 1e-3) |
| `library/BSC030N03MS` | Tolerance | pass | 46 | meas `tq` 8.86e-6 (limit 1e-3) |
| `library/BSC030N04NS` | Tolerance | pass | 41 | meas `tq` 1.55e-5 (limit 1e-3) |
| `library/BSC031N06NS3` | Tolerance | pass | 41 | meas `tq` 1.97e-5 (limit 1e-3) |
| `library/BSC032NE2LS` | Tolerance | pass | 46 | meas `tq` 2.00e-6 (limit 1e-3) |
| `library/BSC034N03LS` | Tolerance | pass | 46 | meas `tq` 5.21e-6 (limit 1e-3) |
| `library/BSC035N04LS` | Tolerance | pass | 46 | meas `tq` 2.51e-5 (limit 1e-3) |
| `library/BSC042N03LS` | Tolerance | pass | 46 | meas `tq` 4.15e-6 (limit 1e-3) |
| `library/BSC042N03MS` | Tolerance | pass | 46 | meas `tq` 7.12e-6 (limit 1e-3) |
| `library/BSC042NE7NS3` | Tolerance | pass | 41 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/BSC047N08NS3` | Tolerance | pass | 46 | meas `tq` 1.94e-5 (limit 1e-3) |
| `library/BSC050N03LS` | Tolerance | pass | 46 | meas `tq` 4.65e-6 (limit 1e-3) |
| `library/BSC050N03MS` | Tolerance | pass | 46 | meas `tq` 4.81e-6 (limit 1e-3) |
| `library/BSC050N04LS` | Tolerance | pass | 46 | meas `tq` 2.18e-5 (limit 1e-3) |
| `library/BSC050NE2LS` | Tolerance | pass | 46 | meas `tq` 1.88e-6 (limit 1e-3) |
| `library/BSC052N03LS` | Tolerance | pass | 46 | meas `tq` 2.06e-6 (limit 1e-3) |
| `library/BSC054N04NS` | Tolerance | pass | 41 | meas `tq` 9.48e-6 (limit 1e-3) |
| `library/BSC057N03LS` | Tolerance | pass | 46 | meas `tq` 3.54e-6 (limit 1e-3) |
| `library/BSC057N03MS` | Tolerance | pass | 46 | meas `tq` 6.98e-6 (limit 1e-3) |
| `library/BSC057N08NS3` | Tolerance | pass | 46 | meas `tq` 1.93e-5 (limit 1e-3) |
| `library/BSC059N04LS` | Tolerance | pass | 46 | meas `tq` 1.59e-5 (limit 1e-3) |
| `library/BSC059N04LS6` | Tolerance | pass | 46 | meas `tq` 1.59e-5 (limit 1e-3) |
| `library/BSC060N10NS3` | Tolerance | pass | 46 | meas `tq` 2.58e-5 (limit 1e-3) |
| `library/BSC067N06LS3` | Tolerance | pass | 46 | meas `tq` 2.18e-5 (limit 1e-3) |
| `library/BSC072N03LD` | Tolerance | pass | 46 | meas `tq` 3.72e-6 (limit 1e-3) |
| `library/BSC076N06NS3` | Tolerance | pass | 41 | meas `tq` 6.91e-6 (limit 1e-3) |
| `library/BSC077N12NS3` | Tolerance | pass | 41 | meas `tq` 4.15e-5 (limit 1e-3) |
| `library/BSC079N10NS` | Tolerance | pass | 41 | meas `tq` 2.15e-5 (limit 1e-3) |
| `library/BSC080N03LS` | Tolerance | pass | 46 | meas `tq` 3.21e-6 (limit 1e-3) |
| `library/BSC080N03MS` | Tolerance | pass | 46 | meas `tq` 5.41e-6 (limit 1e-3) |
| `library/BSC082N10LS` | Tolerance | pass | 46 | meas `tq` 4.94e-5 (limit 1e-3) |
| `library/BSC0901NS` | Tolerance | pass | 46 | meas `tq` 4.82e-6 (limit 1e-3) |
| `library/BSC0901NSI` | Tolerance | pass | 46 | meas `tq` 6.74e-7 (limit 1e-3) |
| `library/BSC0902NS` | Tolerance | pass | 46 | meas `tq` 6.78e-7 (limit 1e-3) |
| `library/BSC0902NSI` | Tolerance | pass | 46 | meas `tq` 8.93e-7 (limit 1e-3) |
| `library/BSC0904NSI` | Tolerance | pass | 46 | meas `tq` 1.49e-6 (limit 1e-3) |
| `library/BSC0906NS` | Tolerance | pass | 46 | meas `tq` 1.01e-6 (limit 1e-3) |
| `library/BSC090N03LS` | Tolerance | pass | 46 | meas `tq` 4.05e-6 (limit 1e-3) |
| `library/BSC090N03MS` | Tolerance | pass | 46 | meas `tq` 3.81e-6 (limit 1e-3) |
| `library/BSC093N04LS` | Tolerance | pass | 46 | meas `tq` 1.81e-5 (limit 1e-3) |
| `library/BSC100N03LS` | Tolerance | pass | 46 | meas `tq` 1.29e-6 (limit 1e-3) |
| `library/BSC100N03MS` | Tolerance | pass | 46 | meas `tq` 4.69e-6 (limit 1e-3) |
| `library/BSC100N06LS3` | Tolerance | pass | 46 | meas `tq` 9.68e-6 (limit 1e-3) |
| `library/BSC100N10NSF` | Tolerance | pass | 41 | meas `tq` 1.67e-5 (limit 1e-3) |
| `library/BSC105N10LSF` | Tolerance | pass | 46 | meas `tq` 8.41e-5 (limit 1e-3) |
| `library/BSC110N06NS3` | Tolerance | pass | 41 | meas `tq` 5.44e-6 (limit 1e-3) |
| `library/BSC118N10NS` | Tolerance | pass | 41 | meas `tq` 2.15e-5 (limit 1e-3) |
| `library/BSC120N03LS` | Tolerance | pass | 46 | meas `tq` 1.42e-6 (limit 1e-3) |
| `library/BSC120N03MS` | Tolerance | pass | 46 | meas `tq` 5.64e-6 (limit 1e-3) |
| `library/BSC123N08NS3` | Tolerance | pass | 46 | meas `tq` 1.01e-5 (limit 1e-3) |
| `library/BSC123N10LS` | Tolerance | pass | 46 | meas `tq` 4.23e-5 (limit 1e-3) |
| `library/BSC12DN20NS3` | Tolerance | pass | 41 | meas `tq` 3.75e-6 (limit 1e-3) |
| `library/BSC150N03LD` | Tolerance | pass | 46 | meas `tq` 1.27e-6 (limit 1e-3) |
| `library/BSC152N10NSF` | Tolerance | pass | 41 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/BSC159N10LSF` | Tolerance | pass | 46 | meas `tq` 3.40e-5 (limit 1e-3) |
| `library/BSC160N10NS3` | Tolerance | pass | 46 | meas `tq` 2.10e-5 (limit 1e-3) |
| `library/BSC16DN25NS3` | Tolerance | pass | 41 | meas `tq` 5.14e-6 (limit 1e-3) |
| `library/BSC190N12NS3` | Tolerance | pass | 41 | meas `tq` 2.51e-5 (limit 1e-3) |
| `library/BSC190N15NS3` | Tolerance | pass | 41 | meas `tq` 4.25e-5 (limit 1e-3) |
| `library/BSC196N10NS` | Tolerance | pass | 41 | meas `tq` 1.20e-5 (limit 1e-3) |
| `library/BSC205N10LS` | Tolerance | pass | 46 | meas `tq` 2.74e-5 (limit 1e-3) |
| `library/BSC22DN20NS3` | Tolerance | pass | 41 | meas `idr` 5.48e-6 (limit 1e-3) |
| `library/BSC240N12NS3` | Tolerance | pass | 41 | meas `tq` 1.64e-5 (limit 1e-3) |
| `library/BSC252N10NSF` | Tolerance | pass | 41 | meas `tq` 8.73e-6 (limit 1e-3) |
| `library/BSC265N10LSF` | Tolerance | pass | 46 | meas `tq` 1.43e-5 (limit 1e-3) |
| `library/BSC320N20NS3` | Tolerance | pass | 41 | meas `tq` 1.01e-4 (limit 1e-3) |
| `library/BSC340N08NS3` | Tolerance | pass | 46 | meas `tq` 1.20e-6 (limit 1e-3) |
| `library/BSC360N15NS3` | Tolerance | pass | 41 | meas `tq` 2.97e-5 (limit 1e-3) |
| `library/BSC440N10NS3` | Tolerance | pass | 46 | meas `idr` 1.62e-5 (limit 1e-3) |
| `library/BSC520N15NS3` | Tolerance | pass | 41 | meas `tq` 1.86e-5 (limit 1e-3) |
| `library/BSC600N25NS3` | Tolerance | pass | 41 | meas `tq` 2.17e-4 (limit 1e-3) |
| `library/BSC750N10ND` | Tolerance | pass | 41 | meas `tq` 3.90e-6 (limit 1e-3) |
| `library/BSC900N20NS3` | Tolerance | pass | 41 | meas `tq` 5.00e-6 (limit 1e-3) |
| `library/BSF024N03LT3` | Tolerance | pass | 46 | meas `tq` 1.22e-5 (limit 1e-3) |
| `library/BSF030NE2LQ` | Tolerance | pass | 46 | meas `tq` 3.83e-6 (limit 1e-3) |
| `library/BSF045N03LQ3` | Tolerance | pass | 46 | meas `tq` 1.17e-5 (limit 1e-3) |
| `library/BSF045N03MQ3` | Tolerance | pass | 46 | meas `tq` 2.21e-6 (limit 1e-3) |
| `library/BSF050N03LQ3` | Tolerance | pass | 46 | meas `tq` 1.55e-6 (limit 1e-3) |
| `library/BSG0811NDQ1` | Tolerance | pass | 46 | meas `tq` 1.74e-6 (limit 1e-3) |
| `library/BSG0811NDQ2` | Tolerance | pass | 46 | meas `tq` 7.48e-7 (limit 1e-3) |
| `library/BSH114` | Tolerance | pass | 56 | meas `idr` 2.06e-5 (limit 1e-3) |
| `library/BSO033N03MS` | Tolerance | pass | 46 | meas `tq` 3.36e-6 (limit 1e-3) |
| `library/BSO040N03MS` | Tolerance | pass | 46 | meas `tq` 1.01e-5 (limit 1e-3) |
| `library/BSO051N03MS` | Tolerance | pass | 46 | meas `tq` 9.36e-6 (limit 1e-3) |
| `library/BSO065N03MS` | Tolerance | pass | 46 | meas `tq` 1.02e-5 (limit 1e-3) |
| `library/BSO083N03MS` | Tolerance | pass | 46 | meas `tq` 9.10e-6 (limit 1e-3) |
| `library/BSO110N03MS` | Tolerance | pass | 46 | meas `tq` 1.02e-5 (limit 1e-3) |
| `library/BSO130N03MS` | Tolerance | pass | 46 | meas `tq` 9.46e-6 (limit 1e-3) |
| `library/BSO150N03MD` | Tolerance | pass | 46 | meas `tq` 7.96e-6 (limit 1e-3) |
| `library/BSO220N03MD` | Tolerance | pass | 46 | meas `tq` 2.00e-6 (limit 1e-3) |
| `library/BSO220N03MS` | Tolerance | pass | 46 | meas `tq` 8.37e-6 (limit 1e-3) |
| `library/BSP89` | Tolerance | pass | 46 | meas `tq` 8.33e-5 (limit 1e-3) |
| `library/BSS123` | Tolerance | pass | 46 | meas `igi` 1.19e-4 (limit 1e-3) |
| `library/BSS138` | Tolerance | pass | 46 | meas `tq` 3.99e-6 (limit 1e-3) |
| `library/BSS4130A` | Tolerance | pass | 76 | op `V(el)` 5.68e-8 (limit 1e-3) |
| `library/BSS5130A` | Tolerance | pass | 81 | op `V(ev)` 5.68e-8 (limit 1e-3) |
| `library/BSS84` | Tolerance | pass | 31 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/BSZ018NE2LS` | Tolerance | pass | 46 | meas `tq` 1.69e-6 (limit 1e-3) |
| `library/BSZ019N03LS` | Tolerance | pass | 46 | meas `tq` 4.27e-6 (limit 1e-3) |
| `library/BSZ031NE2LS5` | Tolerance | pass | 46 | meas `tq` 1.58e-6 (limit 1e-3) |
| `library/BSZ035N03LS` | Tolerance | pass | 46 | meas `tq` 8.32e-6 (limit 1e-3) |
| `library/BSZ035N03MS` | Tolerance | pass | 46 | meas `tq` 2.46e-6 (limit 1e-3) |
| `library/BSZ036NE2LS` | Tolerance | pass | 46 | meas `tq` 2.57e-6 (limit 1e-3) |
| `library/BSZ040N04LS` | Tolerance | pass | 46 | meas `tq` 6.70e-6 (limit 1e-3) |
| `library/BSZ042N04NS` | Tolerance | pass | 41 | meas `tq` 1.68e-5 (limit 1e-3) |
| `library/BSZ050N03LS` | Tolerance | pass | 46 | meas `tq` 5.47e-6 (limit 1e-3) |
| `library/BSZ050N03MS` | Tolerance | pass | 46 | meas `tq` 4.96e-6 (limit 1e-3) |
| `library/BSZ058N03LS` | Tolerance | pass | 46 | meas `tq` 3.96e-6 (limit 1e-3) |
| `library/BSZ058N03MS` | Tolerance | pass | 46 | meas `tq` 6.97e-6 (limit 1e-3) |
| `library/BSZ060NE2LS` | Tolerance | pass | 46 | meas `tq` 1.98e-7 (limit 1e-3) |
| `library/BSZ065N03LS` | Tolerance | pass | 46 | meas `tq` 1.23e-6 (limit 1e-3) |
| `library/BSZ065N06LS5` | Tolerance | pass | 46 | meas `tq` 8.12e-6 (limit 1e-3) |
| `library/BSZ067N06LS3` | Tolerance | pass | 46 | meas `tq` 3.56e-5 (limit 1e-3) |
| `library/BSZ076N06NS3` | Tolerance | pass | 41 | meas `tq` 1.38e-5 (limit 1e-3) |
| `library/BSZ088N03LS` | Tolerance | pass | 46 | meas `tq` 3.05e-6 (limit 1e-3) |
| `library/BSZ088N03MS` | Tolerance | pass | 46 | meas `tq` 5.22e-6 (limit 1e-3) |
| `library/BSZ0901NS` | Tolerance | pass | 46 | meas `tq` 4.07e-6 (limit 1e-3) |
| `library/BSZ0901NSI` | Tolerance | pass | 46 | wave `V(gq) max` 6.98e-5 (limit 5e-2) |
| `library/BSZ0902NS` | Tolerance | pass | 46 | meas `tq` 1.87e-6 (limit 1e-3) |
| `library/BSZ0902NSI` | Tolerance | pass | 46 | meas `tq` 2.07e-6 (limit 1e-3) |
| `library/BSZ0904NSI` | Tolerance | pass | 46 | meas `tq` 1.56e-6 (limit 1e-3) |
| `library/BSZ097N04LS` | Tolerance | pass | 46 | meas `tq` 2.30e-5 (limit 1e-3) |
| `library/BSZ100N03LS` | Tolerance | pass | 46 | meas `tq` 1.45e-6 (limit 1e-3) |
| `library/BSZ100N03MS` | Tolerance | pass | 46 | meas `tq` 1.46e-6 (limit 1e-3) |
| `library/BSZ100N06LS3` | Tolerance | pass | 46 | meas `tq` 1.81e-5 (limit 1e-3) |
| `library/BSZ105N04NS` | Tolerance | pass | 41 | meas `tq` 1.30e-5 (limit 1e-3) |
| `library/BSZ110N06NS3` | Tolerance | pass | 41 | meas `tq` 1.14e-5 (limit 1e-3) |
| `library/BSZ123N08NS3` | Tolerance | pass | 46 | meas `tq` 1.29e-5 (limit 1e-3) |
| `library/BSZ12DN20NS3` | Tolerance | pass | 41 | meas `tq` 3.50e-6 (limit 1e-3) |
| `library/BSZ130N03LS` | Tolerance | pass | 46 | meas `tq` 4.70e-6 (limit 1e-3) |
| `library/BSZ130N03MS` | Tolerance | pass | 46 | meas `tq` 4.59e-6 (limit 1e-3) |
| `library/BSZ160N10NS3` | Tolerance | pass | 46 | meas `tq` 2.49e-5 (limit 1e-3) |
| `library/BSZ165N04NS` | Tolerance | pass | 41 | meas `tq` 5.03e-6 (limit 1e-3) |
| `library/BSZ16DN25NS3` | Tolerance | pass | 41 | meas `tq` 5.14e-6 (limit 1e-3) |
| `library/BSZ22DN20NS3` | Tolerance | pass | 41 | meas `idr` 5.48e-6 (limit 1e-3) |
| `library/BSZ240N12NS3` | Tolerance | pass | 41 | meas `tq` 1.68e-5 (limit 1e-3) |
| `library/BSZ340N08NS3` | Tolerance | pass | 46 | meas `tq` 5.50e-6 (limit 1e-3) |
| `library/BSZ42DN25NS3` | Tolerance | pass | 41 | meas `idr` 1.94e-5 (limit 1e-3) |
| `library/BSZ440N10NS3` | Tolerance | pass | 46 | meas `tq` 6.11e-6 (limit 1e-3) |
| `library/BSZ520N15NS3` | Tolerance | pass | 41 | meas `tq` 1.86e-5 (limit 1e-3) |
| `library/BSZ900N15NS3` | Tolerance | pass | 46 | meas `tq` 7.20e-6 (limit 1e-3) |
| `library/BSZ900N20NS3` | Tolerance | pass | 41 | meas `tq` 4.36e-6 (limit 1e-3) |
| `library/BUK9219-55A` | Tolerance | pass | 51 | meas `tq` 2.19e-6 (limit 1e-3) |
| `library/BUK960940B` | Tolerance | pass | 46 | meas `tq` 8.55e-7 (limit 1e-3) |
| `library/BUK9K3560E` | Tolerance | pass | 46 | meas `tq` 2.81e-7 (limit 1e-3) |
| `library/BUK9K5260E` | Tolerance | pass | 46 | meas `tq` 8.56e-7 (limit 1e-3) |
| `library/BUK9Y38100E` | Tolerance | pass | 37 | meas `tq` 1.98e-6 (limit 1e-3) |
| `library/BUK9Y3R040E` | Tolerance | pass | 37 | wave `V(gq) max` 3.42e-5 (limit 5e-2) |
| `library/BUK9Y5960E` | Tolerance | pass | 37 | meas `tq` 4.00e-7 (limit 1e-3) |
| `library/BZX84B10VLY` | Tolerance | pass | 25 | meas `ir` 6.08e-7 (limit 1e-3) |
| `library/BZX84B11VLY` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/BZX84B12VLY` | Tolerance | pass | 25 | meas `ir` 3.34e-7 (limit 1e-3) |
| `library/BZX84B13VLY` | Tolerance | pass | 25 | op `V(ka)` 1.52e-7 (limit 1e-3) |
| `library/BZX84B15VLY` | Tolerance | pass | 25 | op `V(ka)` 1.79e-7 (limit 1e-3) |
| `library/BZX84B16VLY` | Tolerance | pass | 25 | meas `ir` 3.21e-6 (limit 1e-3) |
| `library/BZX84B18VLY` | Tolerance | pass | 25 | op `V(ka)` 7.08e-8 (limit 1e-3) |
| `library/BZX84B20VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84B22VLY` | Tolerance | pass | 25 | meas `ir` 6.63e-7 (limit 1e-3) |
| `library/BZX84B24VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84B27VLY` | Tolerance | pass | 25 | meas `ir` 1.32e-6 (limit 1e-3) |
| `library/BZX84B30VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84B33VLY` | Tolerance | pass | 25 | meas `ir` 1.08e-6 (limit 1e-3) |
| `library/BZX84B36VLY` | Tolerance | pass | 25 | meas `ir` 6.09e-6 (limit 1e-3) |
| `library/BZX84B6V8LY` | Tolerance | pass | 25 | meas `ir` 4.42e-7 (limit 1e-3) |
| `library/BZX84B7V5LY` | Tolerance | pass | 25 | meas `ir` 8.84e-7 (limit 1e-3) |
| `library/BZX84B8V2LY` | Tolerance | pass | 25 | meas `zzk` 5.60e-8 (limit 1e-3) |
| `library/BZX84B9V1LY` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/BZX84C10` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C10VLY` | Tolerance | pass | 25 | meas `ir` 2.74e-7 (limit 1e-3) |
| `library/BZX84C11` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C11VLY` | Tolerance | pass | 25 | meas `ir` 8.81e-7 (limit 1e-3) |
| `library/BZX84C12` | Tolerance | pass | 29 | op `V(ka)` 1.05e-7 (limit 1e-3) |
| `library/BZX84C12VLY` | Tolerance | pass | 25 | meas `ir` 8.81e-7 (limit 1e-3) |
| `library/BZX84C13` | Tolerance | pass | 29 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/BZX84C13VLY` | Tolerance | pass | 25 | meas `ir` 8.81e-7 (limit 1e-3) |
| `library/BZX84C15` | Tolerance | pass | 29 | meas `ir` 1.07e-6 (limit 1e-3) |
| `library/BZX84C15VLY` | Tolerance | pass | 25 | op `V(ka)` 1.80e-7 (limit 1e-3) |
| `library/BZX84C16` | Tolerance | pass | 29 | meas `zzk` 5.65e-8 (limit 1e-3) |
| `library/BZX84C16VLY` | Tolerance | pass | 25 | meas `ir` 5.46e-7 (limit 1e-3) |
| `library/BZX84C18` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/BZX84C18VLY` | Tolerance | pass | 25 | op `V(ka)` 7.11e-8 (limit 1e-3) |
| `library/BZX84C20` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/BZX84C20VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84C22` | Tolerance | pass | 29 | meas `ir` 9.61e-7 (limit 1e-3) |
| `library/BZX84C22VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84C24` | Tolerance | pass | 29 | meas `ir` 2.34e-6 (limit 1e-3) |
| `library/BZX84C24VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84C27` | Tolerance | pass | 29 | meas `ir` 2.13e-6 (limit 1e-3) |
| `library/BZX84C27VLY` | Tolerance | pass | 25 | meas `ir` 3.49e-6 (limit 1e-3) |
| `library/BZX84C2V4` | Tolerance | pass | 29 | meas `ir` 3.40e-7 (limit 1e-3) |
| `library/BZX84C2V7` | Tolerance | pass | 29 | op `V(za)` 5.04e-7 (limit 1e-3) |
| `library/BZX84C30` | Tolerance | pass | 29 | meas `ir` 2.12e-6 (limit 1e-3) |
| `library/BZX84C30VLY` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/BZX84C33` | Tolerance | pass | 29 | op `V(ka)` 9.83e-8 (limit 1e-3) |
| `library/BZX84C33VLY` | Tolerance | pass | 25 | op `V(ka)` 6.19e-8 (limit 1e-3) |
| `library/BZX84C36` | Tolerance | pass | 29 | meas `ir` 7.45e-7 (limit 1e-3) |
| `library/BZX84C36VLY` | Tolerance | pass | 25 | meas `ir` 3.70e-6 (limit 1e-3) |
| `library/BZX84C39` | Tolerance | pass | 29 | meas `ir` 2.11e-6 (limit 1e-3) |
| `library/BZX84C3V0` | Tolerance | pass | 29 | op `V(za)` 4.68e-7 (limit 1e-3) |
| `library/BZX84C3V3` | Tolerance | pass | 29 | meas `ir` 4.70e-7 (limit 1e-3) |
| `library/BZX84C3V6` | Tolerance | pass | 29 | meas `ir` 5.51e-7 (limit 1e-3) |
| `library/BZX84C3V9` | Tolerance | pass | 29 | meas `ir` 6.10e-7 (limit 1e-3) |
| `library/BZX84C4V3` | Tolerance | pass | 29 | meas `ir` 6.75e-7 (limit 1e-3) |
| `library/BZX84C4V7` | Tolerance | pass | 29 | meas `ir` 6.39e-7 (limit 1e-3) |
| `library/BZX84C5V1` | Tolerance | pass | 29 | meas `ir` 2.98e-7 (limit 1e-3) |
| `library/BZX84C5V6` | Tolerance | pass | 29 | meas `ir` 1.96e-7 (limit 1e-3) |
| `library/BZX84C6V2` | Tolerance | pass | 29 | meas `ir` 3.91e-7 (limit 1e-3) |
| `library/BZX84C6V8` | Tolerance | pass | 29 | meas `ir` 3.91e-7 (limit 1e-3) |
| `library/BZX84C6V8LY` | Tolerance | pass | 25 | meas `ir` 4.42e-7 (limit 1e-3) |
| `library/BZX84C7V5` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C7V5LY` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/BZX84C8V2` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C8V2LY` | Tolerance | pass | 25 | meas `ir` 8.84e-7 (limit 1e-3) |
| `library/BZX84C9V1` | Tolerance | pass | 29 | meas `ir` 2.95e-7 (limit 1e-3) |
| `library/BZX84C9V1LY` | Tolerance | pass | 25 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/C3M0065090D` | Tolerance | pass | 41 | meas `tq` 8.11e-5 (limit 1e-3) |
| `library/C3M0280090D` | Tolerance | pass | 41 | meas `idr` 1.59e-4 (limit 1e-3) |
| `library/CDZV10B` | Tolerance | pass | 25 | meas `ir` 5.48e-7 (limit 1e-3) |
| `library/CDZV11B` | Tolerance | pass | 25 | meas `zzk` 5.61e-8 (limit 1e-3) |
| `library/CDZV12B` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/CDZV13B` | Tolerance | pass | 25 | meas `ir` 1.21e-6 (limit 1e-3) |
| `library/CDZV15B` | Tolerance | pass | 25 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/CDZV16B` | Tolerance | pass | 25 | meas `ir` 1.76e-6 (limit 1e-3) |
| `library/CDZV18B` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/CDZV20B` | Tolerance | pass | 25 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/CDZV22B` | Tolerance | pass | 25 | meas `ir` 4.58e-6 (limit 1e-3) |
| `library/CDZV24B` | Tolerance | pass | 25 | meas `ir` 3.49e-6 (limit 1e-3) |
| `library/CDZV27B` | Tolerance | pass | 25 | meas `ir` 4.56e-6 (limit 1e-3) |
| `library/CDZV30B` | Tolerance | pass | 25 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/CDZV33B` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/CDZV36B` | Tolerance | pass | 25 | meas `ir` 2.38e-6 (limit 1e-3) |
| `library/CDZV6_2B` | Tolerance | pass | 25 | meas `ir` 4.43e-7 (limit 1e-3) |
| `library/CDZV6_8B` | Tolerance | pass | 25 | meas `ir` 4.43e-7 (limit 1e-3) |
| `library/CDZV7_5B` | Tolerance | pass | 25 | meas `ir` 1.05e-6 (limit 1e-3) |
| `library/CDZV8_2B` | Tolerance | pass | 25 | meas `ir` 2.75e-7 (limit 1e-3) |
| `library/CDZV9_1B` | Tolerance | pass | 25 | meas `zzk` 5.62e-8 (limit 1e-3) |
| `library/CERRES_4M` | Tolerance | pass | 17 | wave `Ix(x1:b) max` 6.68e-13 (limit 5e-2) |
| `library/CMDSH-4E` | Tolerance | pass | 32 | meas `ict` 4.28e-7 (limit 1e-3) |
| `library/CMDSH2-3` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/CSD17506Q5A` | Tolerance | pass | 46 | meas `tq` 1.03e-6 (limit 1e-3) |
| `library/CSD17556Q5B` | Tolerance | pass | 46 | meas `tq` 4.80e-6 (limit 1e-3) |
| `library/D44H11` | Tolerance | pass | 52 | op `V(ev)` 5.67e-8 (limit 1e-3) |
| `library/D45H11` | Tolerance | pass | 52 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/DAN202K` | Tolerance | pass | 31 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/DAN202UM` | Tolerance | pass | 31 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/DAN217` | Tolerance | pass | 31 | meas `irv` 3.38e-7 (limit 1e-3) |
| `library/DAN217UM` | Tolerance | pass | 31 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/DAN222WM` | Tolerance | pass | 31 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/DAP202K` | Tolerance | pass | 31 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/DAP202UM` | Tolerance | pass | 31 | meas `irv` 1.67e-7 (limit 1e-3) |
| `library/DAP222WM` | Tolerance | pass | 31 | meas `irv` 1.67e-7 (limit 1e-3) |
| `library/DC_motor` | Tolerance | pass | 29 | meas `tau` 9.50e-13 (limit 1e-3) |
| `library/DFLS160` | Tolerance | pass | 32 | meas `irv` 4.01e-7 (limit 1e-3) |
| `library/DFLS220L` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/DMG2302U` | Tolerance | pass | 46 | meas `tq` 3.20e-6 (limit 1e-3) |
| `library/DMP2305U` | Tolerance | pass | 46 | meas `tq` 2.32e-7 (limit 1e-3) |
| `library/DRV5023AJ` | Tolerance | pass | 18 | meas `td` 3.32e-4 (limit 1e-2) |
| `library/DRV5023BI` | Tolerance | pass | 18 | meas `td` 2.28e-4 (limit 1e-2) |
| `library/DRV5023FA` | Tolerance | pass | 18 | meas `td` 2.72e-4 (limit 1e-2) |
| `library/DRV5055A1` | Tolerance | pass | 13 | meas `s5` 2.78e-16 (limit 1e-3) |
| `library/DRV5055A1_ac` | Tolerance | pass | 7 | meas `bw` 3.64e-16 (limit 1e-3) |
| `library/DRV5055A1_noise` | Tolerance | pass | 5 | meas `bn` 3.62e-8 (limit 1e-3) |
| `library/DRV5055A2` | Tolerance | pass | 13 | meas `s33` 1.04e-15 (limit 1e-3) |
| `library/DRV5055A3` | Tolerance | pass | 13 | meas `s33` 2.20e-15 (limit 1e-3) |
| `library/DRV5055A4` | Tolerance | pass | 13 | meas `s5` 1.81e-15 (limit 1e-3) |
| `library/EDZV10B` | Tolerance | pass | 25 | meas `ir` 5.48e-7 (limit 1e-3) |
| `library/EDZV11B` | Tolerance | pass | 25 | meas `ir` 1.55e-6 (limit 1e-3) |
| `library/EDZV12B` | Tolerance | pass | 25 | meas `ir` 1.21e-6 (limit 1e-3) |
| `library/EDZV13B` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/EDZV15B` | Tolerance | pass | 25 | meas `ir` 1.76e-6 (limit 1e-3) |
| `library/EDZV16B` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/EDZV18B` | Tolerance | pass | 25 | meas `ir` 1.21e-6 (limit 1e-3) |
| `library/EDZV20B` | Tolerance | pass | 25 | meas `ir` 7.81e-7 (limit 1e-3) |
| `library/EDZV22B` | Tolerance | pass | 25 | meas `ir` 1.09e-6 (limit 1e-3) |
| `library/EDZV24B` | Tolerance | pass | 25 | meas `ir` 2.40e-6 (limit 1e-3) |
| `library/EDZV27B` | Tolerance | pass | 25 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/EDZV30B` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/EDZV33B` | Tolerance | pass | 25 | meas `ir` 1.31e-6 (limit 1e-3) |
| `library/EDZV36B` | Tolerance | pass | 25 | meas `ir` 5.84e-6 (limit 1e-3) |
| `library/EDZV6_2B` | Tolerance | pass | 25 | meas `ir` 1.38e-7 (limit 1e-3) |
| `library/EDZV6_8B` | Tolerance | pass | 25 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/EDZV7_5B` | Tolerance | pass | 25 | meas `ir` 1.05e-6 (limit 1e-3) |
| `library/EDZV8_2B` | Tolerance | pass | 25 | meas `zzk` 5.62e-8 (limit 1e-3) |
| `library/EDZV9_1B` | Tolerance | pass | 25 | meas `ir` 8.83e-7 (limit 1e-3) |
| `library/EE25_N87_50T` | Tolerance | pass | 20 | meas `b8` 3.23e-7 (limit 1e-3) |
| `library/EMN11` | Tolerance | pass | 31 | meas `irv` 5.63e-7 (limit 1e-3) |
| `library/EMP11` | Tolerance | pass | 31 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/EPC2001C` | Tolerance | pass | 42 | meas `igi` 1.16e-5 (limit 1e-3) |
| `library/EPC2036` | Tolerance | pass | 42 | meas `tq` 1.61e-5 (limit 1e-3) |
| `library/EPC2045` | Tolerance | pass | 42 | meas `tq` 5.26e-5 (limit 1e-3) |
| `library/ES1D` | Tolerance | pass | 31 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/FC135_32K768` | Tolerance | pass | 37 | meas `esr` 1.29e-13 (limit 1e-3) |
| `library/FDB045AN08A0` | Tolerance | pass | 37 | meas `tq` 2.17e-6 (limit 1e-3) |
| `library/FDB2532` | Tolerance | pass | 37 | meas `tq` 7.30e-6 (limit 1e-3) |
| `library/FDB3682` | Tolerance | pass | 37 | meas `tq` 2.53e-6 (limit 1e-3) |
| `library/FDB8030L` | Tolerance | pass | 46 | wave `V(gq) max` 1.05e-5 (limit 5e-2) |
| `library/FDC2512` | Tolerance | pass | 46 | meas `tq` 5.95e-6 (limit 1e-3) |
| `library/FDC5614P` | Tolerance | pass | 41 | meas `tq` 1.98e-6 (limit 1e-3) |
| `library/FDC638P` | Tolerance | pass | 41 | meas `tq` 7.94e-7 (limit 1e-3) |
| `library/FDD4141` | Tolerance | pass | 41 | wave `V(gq) max` 2.33e-5 (limit 5e-2) |
| `library/FDH210N08` | Tolerance | pass | 41 | meas `tq` 6.61e-5 (limit 1e-3) |
| `library/FDMC3612` | Tolerance | pass | 46 | meas `tq` 5.78e-6 (limit 1e-3) |
| `library/FDMC8462` | Tolerance | pass | 46 | meas `tq` 4.35e-6 (limit 1e-3) |
| `library/FDMS3615SQ1` | Tolerance | pass | 46 | meas `tq` 1.94e-6 (limit 1e-3) |
| `library/FDMS3615SQ2` | Tolerance | pass | 46 | meas `tq` 2.38e-6 (limit 1e-3) |
| `library/FDMS3622SQ1` | Tolerance | pass | 46 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/FDMS3622SQ2` | Tolerance | pass | 46 | meas `tq` 1.51e-5 (limit 1e-3) |
| `library/FDMS8027S` | Tolerance | pass | 46 | meas `tq` 7.62e-6 (limit 1e-3) |
| `library/FDMS86500DC` | Tolerance | pass | 46 | meas `tq` 4.54e-5 (limit 1e-3) |
| `library/FDPC8014SQ1` | Tolerance | pass | 46 | meas `tq` 2.05e-5 (limit 1e-3) |
| `library/FDR4420A` | Tolerance | pass | 46 | meas `tq` 2.07e-7 (limit 1e-3) |
| `library/FDR6580` | Tolerance | pass | 46 | meas `tq` 7.80e-7 (limit 1e-3) |
| `library/FDR840P` | Tolerance | pass | 41 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/FDS2734` | Tolerance | pass | 46 | meas `tq` 4.89e-6 (limit 1e-3) |
| `library/FDS3570` | Tolerance | pass | 46 | meas `tq` 5.62e-6 (limit 1e-3) |
| `library/FDS3580` | Tolerance | pass | 46 | meas `tq` 4.41e-6 (limit 1e-3) |
| `library/FDS3812` | Tolerance | pass | 46 | meas `tq` 3.98e-6 (limit 1e-3) |
| `library/FDS4072N3` | Tolerance | pass | 46 | meas `tq` 2.56e-6 (limit 1e-3) |
| `library/FDS4410` | Tolerance | pass | 46 | meas `tq` 4.87e-7 (limit 1e-3) |
| `library/FDS4435A` | Tolerance | pass | 41 | meas `tq` 5.12e-7 (limit 1e-3) |
| `library/FDS4465` | Tolerance | pass | 46 | meas `tq` 1.91e-6 (limit 1e-3) |
| `library/FDS4559_N` | Tolerance | pass | 46 | meas `tq` 3.90e-6 (limit 1e-3) |
| `library/FDS4559_P` | Tolerance | pass | 41 | meas `tq` 2.00e-6 (limit 1e-3) |
| `library/FDS4685` | Tolerance | pass | 41 | meas `tq` 9.76e-7 (limit 1e-3) |
| `library/FDS4885C_N` | Tolerance | pass | 46 | meas `tq` 5.48e-7 (limit 1e-3) |
| `library/FDS4885C_P` | Tolerance | pass | 41 | meas `tq` 1.59e-6 (limit 1e-3) |
| `library/FDS4953` | Tolerance | pass | 41 | meas `tq` 5.10e-7 (limit 1e-3) |
| `library/FDS5670` | Tolerance | pass | 46 | meas `tq` 4.38e-6 (limit 1e-3) |
| `library/FDS5680` | Tolerance | pass | 46 | meas `tq` 3.94e-6 (limit 1e-3) |
| `library/FDS5690` | Tolerance | pass | 46 | meas `tq` 2.43e-6 (limit 1e-3) |
| `library/FDS6294` | Tolerance | pass | 46 | meas `tq` 2.92e-7 (limit 1e-3) |
| `library/FDS6375` | Tolerance | pass | 41 | meas `tq` 1.51e-6 (limit 1e-3) |
| `library/FDS6570A` | Tolerance | pass | 46 | meas `tq` 2.51e-6 (limit 1e-3) |
| `library/FDS6574A` | Tolerance | pass | 51 | meas `tq` 1.35e-6 (limit 1e-3) |
| `library/FDS6575` | Tolerance | pass | 41 | meas `tq` 2.50e-6 (limit 1e-3) |
| `library/FDS6576` | Tolerance | pass | 41 | wave `V(gq) max` 5.37e-6 (limit 5e-2) |
| `library/FDS6612A` | Tolerance | pass | 46 | meas `tq` 5.52e-7 (limit 1e-3) |
| `library/FDS6614A` | Tolerance | pass | 46 | meas `tq` 6.70e-7 (limit 1e-3) |
| `library/FDS6630A` | Tolerance | pass | 46 | meas `tq` 2.87e-7 (limit 1e-3) |
| `library/FDS6670A` | Tolerance | pass | 46 | wave `V(gq) max` 5.92e-6 (limit 5e-2) |
| `library/FDS6675` | Tolerance | pass | 41 | meas `tq` 4.44e-7 (limit 1e-3) |
| `library/FDS6680` | Tolerance | pass | 46 | meas `tq` 4.66e-7 (limit 1e-3) |
| `library/FDS6680A` | Tolerance | pass | 46 | meas `tq` 5.96e-7 (limit 1e-3) |
| `library/FDS6685` | Tolerance | pass | 41 | meas `tq` 4.35e-7 (limit 1e-3) |
| `library/FDS6690A` | Tolerance | pass | 46 | meas `tq` 7.28e-7 (limit 1e-3) |
| `library/FDS6875` | Tolerance | pass | 41 | meas `tq` 1.25e-6 (limit 1e-3) |
| `library/FDS6890A` | Tolerance | pass | 46 | meas `tq` 1.23e-6 (limit 1e-3) |
| `library/FDS6911` | Tolerance | pass | 46 | meas `tq` 9.17e-7 (limit 1e-3) |
| `library/FDS6912` | Tolerance | pass | 46 | meas `tq` 4.00e-7 (limit 1e-3) |
| `library/FDS6912A` | Tolerance | pass | 46 | meas `tq` 5.33e-7 (limit 1e-3) |
| `library/FDS6930A` | Tolerance | pass | 46 | meas `tq` 2.87e-7 (limit 1e-3) |
| `library/FDS6961A` | Tolerance | pass | 46 | meas `tq` 5.28e-7 (limit 1e-3) |
| `library/FDS6975` | Tolerance | pass | 41 | meas `tq` 1.74e-7 (limit 1e-3) |
| `library/FDS8962C_N` | Tolerance | pass | 46 | meas `tq` 1.24e-6 (limit 1e-3) |
| `library/FDS8962C_P` | Tolerance | pass | 41 | meas `tq` 6.74e-7 (limit 1e-3) |
| `library/FDS9933A` | Tolerance | pass | 41 | meas `tq` 7.36e-7 (limit 1e-3) |
| `library/FDS9934_N` | Tolerance | pass | 46 | meas `tq` 7.04e-7 (limit 1e-3) |
| `library/FDS9934_P` | Tolerance | pass | 41 | meas `tq` 3.03e-7 (limit 1e-3) |
| `library/FDW2503NZ` | Tolerance | pass | 46 | meas `tq` 7.44e-7 (limit 1e-3) |
| `library/FDZ5047N` | Tolerance | pass | 46 | meas `tq` 8.65e-7 (limit 1e-3) |
| `library/FDZ7064N` | Tolerance | pass | 46 | wave `V(gq) max` 7.88e-6 (limit 5e-2) |
| `library/FILM_1U_63V` | Tolerance | pass | 26 | meas `fsrf2` 4.55e-7 (limit 1e-3) |
| `library/FMN1` | Tolerance | pass | 31 | meas `irv` 5.66e-7 (limit 1e-3) |
| `library/FMP1` | Tolerance | pass | 31 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/FQB11P06` | Tolerance | pass | 41 | meas `tq` 2.36e-6 (limit 1e-3) |
| `library/FQB55N10` | Tolerance | pass | 41 | meas `tq` 2.23e-5 (limit 1e-3) |
| `library/FQP30N06L` | Tolerance | pass | 46 | meas `tq` 9.19e-6 (limit 1e-3) |
| `library/FUSE_F1A` | Tolerance | pass | 74 | wave `Ix(x2:b) nrms` 3.45e-4 (limit 5e-3) |
| `library/G5V_1_DC5` | Tolerance | pass | 88 | meas `top` 3.92e-3 (limit 5e-3) |
| `library/GRM188R71H104K` | Tolerance | pass | 42 | meas `imax step 3` 3.14e-15 (limit 1e-3) |
| `library/GRM31CR71E106K` | Tolerance | pass | 42 | meas `imax step 3` 2.27e-15 (limit 1e-3) |
| `library/GenericBoost` | Tolerance | pass | 21 | wave `V(cc) nrms` 3.26e-3 (limit 5e-3) |
| `library/GenericBuck` | Tolerance | pass | 24 | wave `V(cc) nrms` 4.54e-3 (limit 5e-3) |
| `library/GenericBuckBoost` | Tolerance | pass | 19 | meas `ripplea` 7.68e-2 (limit 4e-1) |
| `library/GenericOpAmp` | Tolerance | pass | 19 | meas `vol` 4.06e-10 (limit 1e-3) |
| `library/GenericOpAmp_ac` | Tolerance | pass | 17 | meas `aol` 2.20e-12 (limit 1e-3) |
| `library/HAT1023R` | Tolerance | pass | 41 | meas `tq` 9.66e-6 (limit 1e-3) |
| `library/HAT1072H` | Tolerance | pass | 41 | meas `tq` 2.83e-6 (limit 1e-3) |
| `library/HAT2044R` | Tolerance | pass | 46 | meas `tq` 1.13e-6 (limit 1e-3) |
| `library/HAT2160H` | Tolerance | pass | 46 | meas `tq` 1.01e-6 (limit 1e-3) |
| `library/HAT2164H` | Tolerance | pass | 46 | meas `tq` 1.31e-7 (limit 1e-3) |
| `library/HAT2165H` | Tolerance | pass | 46 | meas `tq` 2.73e-7 (limit 1e-3) |
| `library/HAT2166H` | Tolerance | pass | 46 | meas `tq` 5.18e-7 (limit 1e-3) |
| `library/HAT2167H` | Tolerance | pass | 46 | meas `tq` 5.31e-7 (limit 1e-3) |
| `library/HAT2168H` | Tolerance | pass | 46 | meas `tq` 4.88e-7 (limit 1e-3) |
| `library/HAT2244WP` | Tolerance | pass | 46 | meas `tq` 3.01e-5 (limit 1e-3) |
| `library/HUFA76413DK8T` | Tolerance | pass | 47 | meas `tq` 2.14e-5 (limit 1e-3) |
| `library/HUFA76645` | Tolerance | pass | 42 | meas `tq` 1.13e-5 (limit 1e-3) |
| `library/IMN10` | Tolerance | pass | 31 | meas `irv` 1.65e-6 (limit 1e-3) |
| `library/INA128` | Tolerance | pass | 30 | wave `V(osr) nrms` 3.94e-4 (limit 5e-3) |
| `library/INA128_ac` | Tolerance | pass | 17 | meas `bw1` 3.53e-10 (limit 1e-3) |
| `library/INA128_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/INA128_noise` | Tolerance | pass | 5 | meas `en` 3.22e-8 (limit 1e-3) |
| `library/INA180A1` | Tolerance | pass | 28 | meas `t1` 8.18e-5 (limit 1e-3) |
| `library/INA180A1_ac` | Tolerance | pass | 7 | op `V(out)` 1.82e-14 (limit 1e-3) |
| `library/INA180A1_noise` | Tolerance | pass | 5 | meas `en` 3.53e-8 (limit 1e-3) |
| `library/INA180A2` | Tolerance | pass | 28 | meas `t1` 7.44e-5 (limit 1e-3) |
| `library/INA180A2_ac` | Tolerance | pass | 7 | op `V(out)` 7.58e-14 (limit 1e-3) |
| `library/INA180A3` | Tolerance | pass | 28 | meas `t1` 6.37e-5 (limit 1e-3) |
| `library/INA180A3_ac` | Tolerance | pass | 7 | op `V(out)` 1.28e-14 (limit 1e-3) |
| `library/INA180A4` | Tolerance | pass | 28 | meas `t1` 4.66e-5 (limit 1e-3) |
| `library/INA180A4_ac` | Tolerance | pass | 7 | op `V(out)` 7.69e-14 (limit 1e-3) |
| `library/INA333` | Tolerance | pass | 30 | wave `V(osr) nrms` 1.46e-4 (limit 5e-3) |
| `library/INA333_ac` | Tolerance | pass | 22 | meas `bw1000` 1.25e-10 (limit 1e-3) |
| `library/INA333_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/INA333_noise` | Tolerance | pass | 5 | meas `en` 3.55e-8 (limit 1e-3) |
| `library/IPA028N08N3` | Tolerance | pass | 46 | meas `tq` 1.37e-5 (limit 1e-3) |
| `library/IPA030N10N3` | Tolerance | pass | 46 | meas `tq` 2.21e-5 (limit 1e-3) |
| `library/IPA032N06N3` | Tolerance | pass | 41 | meas `tq` 1.56e-5 (limit 1e-3) |
| `library/IPA037N08N3` | Tolerance | pass | 46 | meas `tq` 1.52e-5 (limit 1e-3) |
| `library/IPA045N10N3` | Tolerance | pass | 46 | meas `tq` 2.90e-5 (limit 1e-3) |
| `library/IPA057N06N3` | Tolerance | pass | 41 | meas `tq` 7.13e-6 (limit 1e-3) |
| `library/IPA057N08N3` | Tolerance | pass | 46 | meas `tq` 1.47e-5 (limit 1e-3) |
| `library/IPA086N10N3` | Tolerance | pass | 46 | meas `tq` 2.29e-5 (limit 1e-3) |
| `library/IPA093N06N3` | Tolerance | pass | 41 | meas `tq` 7.57e-6 (limit 1e-3) |
| `library/IPA100N08N3` | Tolerance | pass | 46 | meas `tq` 1.09e-5 (limit 1e-3) |
| `library/IPA105N15N3` | Tolerance | pass | 46 | meas `tq` 1.17e-4 (limit 1e-3) |
| `library/IPA126N10N3` | Tolerance | pass | 46 | meas `tq` 1.57e-5 (limit 1e-3) |
| `library/IPA180N10N3` | Tolerance | pass | 46 | meas `tq` 1.42e-5 (limit 1e-3) |
| `library/IPB009N03L` | Tolerance | pass | 46 | meas `tq` 7.02e-6 (limit 1e-3) |
| `library/IPB011N04L` | Tolerance | pass | 46 | meas `tq` 1.52e-5 (limit 1e-3) |
| `library/IPB015N04L` | Tolerance | pass | 46 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/IPB015N04N` | Tolerance | pass | 41 | meas `tq` 1.50e-5 (limit 1e-3) |
| `library/IPB016N06L3` | Tolerance | pass | 46 | meas `tq` 8.86e-6 (limit 1e-3) |
| `library/IPB017N06N3` | Tolerance | pass | 41 | meas `tq` 1.58e-5 (limit 1e-3) |
| `library/IPB019N06L3` | Tolerance | pass | 46 | meas `tq` 8.04e-6 (limit 1e-3) |
| `library/IPB019N08N3` | Tolerance | pass | 46 | meas `tq` 1.49e-5 (limit 1e-3) |
| `library/IPB020N04N` | Tolerance | pass | 41 | meas `tq` 2.06e-5 (limit 1e-3) |
| `library/IPB020NE7N3` | Tolerance | pass | 41 | meas `tq` 1.72e-5 (limit 1e-3) |
| `library/IPB021N06N3` | Tolerance | pass | 41 | meas `tq` 1.42e-5 (limit 1e-3) |
| `library/IPB022N04L` | Tolerance | pass | 46 | meas `tq` 2.60e-5 (limit 1e-3) |
| `library/IPB023N04N` | Tolerance | pass | 41 | meas `tq` 1.74e-5 (limit 1e-3) |
| `library/IPB023N06N3` | Tolerance | pass | 41 | meas `tq` 1.57e-5 (limit 1e-3) |
| `library/IPB025N08N3` | Tolerance | pass | 46 | meas `tq` 1.32e-5 (limit 1e-3) |
| `library/IPB025N10N3` | Tolerance | pass | 46 | meas `tq` 2.09e-5 (limit 1e-3) |
| `library/IPB027N10N3` | Tolerance | pass | 46 | meas `tq` 2.17e-5 (limit 1e-3) |
| `library/IPB029N06N3` | Tolerance | pass | 41 | meas `tq` 1.29e-5 (limit 1e-3) |
| `library/IPB030N08N3` | Tolerance | pass | 46 | meas `tq` 1.62e-5 (limit 1e-3) |
| `library/IPB031NE7N3` | Tolerance | pass | 41 | meas `tq` 1.55e-5 (limit 1e-3) |
| `library/IPB034N03L` | Tolerance | pass | 46 | meas `tq` 8.94e-6 (limit 1e-3) |
| `library/IPB034N06L3` | Tolerance | pass | 46 | meas `tq` 4.20e-6 (limit 1e-3) |
| `library/IPB034N06N3` | Tolerance | pass | 41 | meas `tq` 1.12e-5 (limit 1e-3) |
| `library/IPB035N08N3` | Tolerance | pass | 46 | meas `tq` 1.45e-5 (limit 1e-3) |
| `library/IPB036N12N3` | Tolerance | pass | 41 | meas `tq` 4.09e-5 (limit 1e-3) |
| `library/IPB037N06N3` | Tolerance | pass | 41 | meas `tq` 1.11e-5 (limit 1e-3) |
| `library/IPB039N04L` | Tolerance | pass | 46 | meas `tq` 3.93e-5 (limit 1e-3) |
| `library/IPB039N10N3` | Tolerance | pass | 46 | meas `tq` 2.85e-5 (limit 1e-3) |
| `library/IPB041N04N` | Tolerance | pass | 41 | meas `tq` 1.27e-5 (limit 1e-3) |
| `library/IPB042N03L` | Tolerance | pass | 46 | meas `tq` 9.38e-6 (limit 1e-3) |
| `library/IPB042N10N3` | Tolerance | pass | 46 | meas `tq` 2.47e-5 (limit 1e-3) |
| `library/IPB049N06L3` | Tolerance | pass | 46 | meas `tq` 3.00e-6 (limit 1e-3) |
| `library/IPB049NE7N3` | Tolerance | pass | 41 | meas `tq` 1.07e-5 (limit 1e-3) |
| `library/IPB052N04N` | Tolerance | pass | 41 | meas `tq` 1.05e-5 (limit 1e-3) |
| `library/IPB054N06N3` | Tolerance | pass | 41 | meas `tq` 7.13e-6 (limit 1e-3) |
| `library/IPB054N08N3` | Tolerance | pass | 46 | meas `tq` 1.41e-5 (limit 1e-3) |
| `library/IPB055N03L` | Tolerance | pass | 46 | meas `tq` 7.66e-6 (limit 1e-3) |
| `library/IPB065N03L` | Tolerance | pass | 46 | meas `tq` 5.53e-6 (limit 1e-3) |
| `library/IPB065N15N3` | Tolerance | pass | 46 | meas `tq` 1.46e-4 (limit 1e-3) |
| `library/IPB067N08N3` | Tolerance | pass | 46 | meas `tq` 1.29e-5 (limit 1e-3) |
| `library/IPB072N15N3` | Tolerance | pass | 46 | meas `tq` 1.66e-4 (limit 1e-3) |
| `library/IPB075N04L` | Tolerance | pass | 46 | meas `tq` 2.43e-5 (limit 1e-3) |
| `library/IPB080N03L` | Tolerance | pass | 46 | meas `tq` 4.23e-6 (limit 1e-3) |
| `library/IPB081N06L3` | Tolerance | pass | 46 | meas `tq` 1.85e-6 (limit 1e-3) |
| `library/IPB083N10N3` | Tolerance | pass | 46 | meas `tq` 1.57e-5 (limit 1e-3) |
| `library/IPB090N06N3` | Tolerance | pass | 41 | meas `tq` 6.44e-6 (limit 1e-3) |
| `library/IPB093N04L` | Tolerance | pass | 46 | meas `tq` 3.48e-5 (limit 1e-3) |
| `library/IPB096N03L` | Tolerance | pass | 46 | meas `tq` 2.62e-6 (limit 1e-3) |
| `library/IPB097N08N3` | Tolerance | pass | 46 | meas `tq` 1.12e-5 (limit 1e-3) |
| `library/IPB107N20N3` | Tolerance | pass | 41 | meas `tq` 6.92e-5 (limit 1e-3) |
| `library/IPB108N15N3` | Tolerance | pass | 46 | meas `tq` 9.27e-5 (limit 1e-3) |
| `library/IPB114N03L` | Tolerance | pass | 46 | meas `tq` 3.04e-6 (limit 1e-3) |
| `library/IPB123N10N3` | Tolerance | pass | 46 | meas `tq` 1.33e-5 (limit 1e-3) |
| `library/IPB136N08N3` | Tolerance | pass | 46 | meas `tq` 9.15e-6 (limit 1e-3) |
| `library/IPB144N12N3` | Tolerance | pass | 41 | meas `tq` 2.35e-5 (limit 1e-3) |
| `library/IPB147N03L` | Tolerance | pass | 46 | meas `tq` 4.12e-6 (limit 1e-3) |
| `library/IPB200N25N3` | Tolerance | pass | 41 | meas `tq` 2.95e-5 (limit 1e-3) |
| `library/IPB230N06L3` | Tolerance | pass | 46 | meas `tq` 3.60e-7 (limit 1e-3) |
| `library/IPB260N06N3` | Tolerance | pass | 41 | meas `tq` 2.06e-6 (limit 1e-3) |
| `library/IPB320N20N3` | Tolerance | pass | 41 | meas `tq` 8.65e-5 (limit 1e-3) |
| `library/IPB530N15N3` | Tolerance | pass | 41 | meas `tq` 1.15e-5 (limit 1e-3) |
| `library/IPB600N25N3` | Tolerance | pass | 41 | meas `tq` 2.17e-4 (limit 1e-3) |
| `library/IPD031N03L` | Tolerance | pass | 46 | meas `tq` 9.10e-6 (limit 1e-3) |
| `library/IPD031N06L3` | Tolerance | pass | 46 | meas `tq` 4.23e-6 (limit 1e-3) |
| `library/IPD034N06N3` | Tolerance | pass | 41 | meas `tq` 1.26e-5 (limit 1e-3) |
| `library/IPD035N06L3` | Tolerance | pass | 46 | meas `tq` 6.52e-6 (limit 1e-3) |
| `library/IPD036N04L` | Tolerance | pass | 46 | meas `tq` 2.49e-5 (limit 1e-3) |
| `library/IPD038N04N` | Tolerance | pass | 41 | meas `tq` 1.33e-5 (limit 1e-3) |
| `library/IPD038N06N3` | Tolerance | pass | 41 | meas `tq` 1.10e-5 (limit 1e-3) |
| `library/IPD040N03L` | Tolerance | pass | 46 | meas `tq` 1.14e-5 (limit 1e-3) |
| `library/IPD048N06L3` | Tolerance | pass | 46 | meas `tq` 2.37e-6 (limit 1e-3) |
| `library/IPD050N03L` | Tolerance | pass | 46 | meas `tq` 7.70e-6 (limit 1e-3) |
| `library/IPD053N06N3` | Tolerance | pass | 41 | meas `tq` 6.41e-6 (limit 1e-3) |
| `library/IPD053N08N3` | Tolerance | pass | 46 | meas `tq` 1.35e-5 (limit 1e-3) |
| `library/IPD060N03L` | Tolerance | pass | 46 | meas `tq` 6.03e-6 (limit 1e-3) |
| `library/IPD068N10N3` | Tolerance | pass | 46 | meas `tq` 1.85e-5 (limit 1e-3) |
| `library/IPD075N03L` | Tolerance | pass | 46 | meas `tq` 5.01e-6 (limit 1e-3) |
| `library/IPD079N06L3` | Tolerance | pass | 46 | meas `tq` 2.17e-6 (limit 1e-3) |
| `library/IPD082N10N3` | Tolerance | pass | 46 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/IPD088N04L` | Tolerance | pass | 46 | meas `tq` 1.65e-5 (limit 1e-3) |
| `library/IPD088N06N3` | Tolerance | pass | 41 | meas `tq` 6.87e-6 (limit 1e-3) |
| `library/IPD090N03L` | Tolerance | pass | 46 | meas `tq` 2.68e-6 (limit 1e-3) |
| `library/IPD096N08N3` | Tolerance | pass | 46 | meas `tq` 1.13e-5 (limit 1e-3) |
| `library/IPD105N03L` | Tolerance | pass | 46 | meas `tq` 3.62e-6 (limit 1e-3) |
| `library/IPD105N04L` | Tolerance | pass | 46 | meas `tq` 1.42e-5 (limit 1e-3) |
| `library/IPD110N12N3` | Tolerance | pass | 41 | meas `tq` 2.12e-5 (limit 1e-3) |
| `library/IPD122N10N3` | Tolerance | pass | 46 | meas `tq` 1.49e-5 (limit 1e-3) |
| `library/IPD135N03L` | Tolerance | pass | 46 | meas `tq` 2.97e-6 (limit 1e-3) |
| `library/IPD135N08N3` | Tolerance | pass | 46 | meas `tq` 9.15e-6 (limit 1e-3) |
| `library/IPD160N04L` | Tolerance | pass | 46 | meas `tq` 4.83e-6 (limit 1e-3) |
| `library/IPD180N10N3` | Tolerance | pass | 46 | meas `tq` 1.43e-5 (limit 1e-3) |
| `library/IPD200N15N3` | Tolerance | pass | 46 | meas `tq` 3.44e-5 (limit 1e-3) |
| `library/IPD220N06L3` | Tolerance | pass | 46 | meas `tq` 5.53e-7 (limit 1e-3) |
| `library/IPD250N06N3` | Tolerance | pass | 41 | meas `tq` 2.01e-6 (limit 1e-3) |
| `library/IPD320N20N3` | Tolerance | pass | 41 | meas `tq` 1.01e-4 (limit 1e-3) |
| `library/IPD530N15N3` | Tolerance | pass | 41 | meas `tq` 1.35e-5 (limit 1e-3) |
| `library/IPD600N25N3` | Tolerance | pass | 41 | meas `tq` 2.19e-4 (limit 1e-3) |
| `library/IPF050N03L` | Tolerance | pass | 46 | meas `tq` 7.70e-6 (limit 1e-3) |
| `library/IPF060N03L` | Tolerance | pass | 46 | meas `tq` 6.10e-6 (limit 1e-3) |
| `library/IPF075N03L` | Tolerance | pass | 46 | meas `tq` 5.01e-6 (limit 1e-3) |
| `library/IPF090N03L` | Tolerance | pass | 46 | meas `tq` 3.05e-6 (limit 1e-3) |
| `library/IPF105N03L` | Tolerance | pass | 46 | meas `tq` 3.62e-6 (limit 1e-3) |
| `library/IPF135N03L` | Tolerance | pass | 46 | meas `tq` 2.97e-6 (limit 1e-3) |
| `library/IPI023NE7N3` | Tolerance | pass | 41 | meas `tq` 1.72e-5 (limit 1e-3) |
| `library/IPI024N06N3` | Tolerance | pass | 41 | meas `tq` 1.43e-5 (limit 1e-3) |
| `library/IPI028N08N3` | Tolerance | pass | 46 | meas `tq` 1.39e-5 (limit 1e-3) |
| `library/IPI030N10N3` | Tolerance | pass | 46 | meas `tq` 2.17e-5 (limit 1e-3) |
| `library/IPI032N06N3` | Tolerance | pass | 41 | meas `tq` 1.28e-5 (limit 1e-3) |
| `library/IPI034NE7N3` | Tolerance | pass | 41 | meas `tq` 1.55e-5 (limit 1e-3) |
| `library/IPI037N06L3` | Tolerance | pass | 46 | meas `tq` 4.22e-6 (limit 1e-3) |
| `library/IPI037N08N3` | Tolerance | pass | 46 | meas `tq` 1.46e-5 (limit 1e-3) |
| `library/IPI040N06N3` | Tolerance | pass | 41 | meas `tq` 1.11e-5 (limit 1e-3) |
| `library/IPI045N10N3` | Tolerance | pass | 46 | meas `tq` 2.77e-5 (limit 1e-3) |
| `library/IPI052NE7N3` | Tolerance | pass | 41 | meas `tq` 1.07e-5 (limit 1e-3) |
| `library/IPI057N08N3` | Tolerance | pass | 46 | meas `tq` 1.42e-5 (limit 1e-3) |
| `library/IPI070N08N3` | Tolerance | pass | 46 | meas `tq` 1.30e-5 (limit 1e-3) |
| `library/IPI072N10N3` | Tolerance | pass | 46 | meas `tq` 1.92e-5 (limit 1e-3) |
| `library/IPI075N15N3` | Tolerance | pass | 46 | meas `tq` 2.10e-4 (limit 1e-3) |
| `library/IPI076N12N3` | Tolerance | pass | 41 | meas `tq` 3.12e-5 (limit 1e-3) |
| `library/IPI086N10N3` | Tolerance | pass | 46 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/IPI100N08N3` | Tolerance | pass | 46 | meas `tq` 1.02e-5 (limit 1e-3) |
| `library/IPI110N20N3` | Tolerance | pass | 41 | meas `tq` 5.36e-5 (limit 1e-3) |
| `library/IPI111N15N3` | Tolerance | pass | 46 | meas `tq` 9.41e-5 (limit 1e-3) |
| `library/IPI126N10N3` | Tolerance | pass | 46 | meas `tq` 1.33e-5 (limit 1e-3) |
| `library/IPI139N08N3` | Tolerance | pass | 46 | meas `tq` 9.15e-6 (limit 1e-3) |
| `library/IPI147N12N3` | Tolerance | pass | 41 | meas `tq` 2.09e-5 (limit 1e-3) |
| `library/IPI180N10N3` | Tolerance | pass | 46 | meas `tq` 1.26e-5 (limit 1e-3) |
| `library/IPI200N25N3` | Tolerance | pass | 41 | meas `tq` 2.95e-5 (limit 1e-3) |
| `library/IPI320N20N3` | Tolerance | pass | 41 | meas `tq` 8.65e-5 (limit 1e-3) |
| `library/IPI530N15N3` | Tolerance | pass | 41 | meas `tq` 1.35e-5 (limit 1e-3) |
| `library/IPI600N25N3` | Tolerance | pass | 41 | meas `tq` 2.17e-4 (limit 1e-3) |
| `library/IPP015N04N` | Tolerance | pass | 46 | meas `tq` 1.26e-5 (limit 1e-3) |
| `library/IPP023N04N` | Tolerance | pass | 41 | meas `tq` 1.99e-5 (limit 1e-3) |
| `library/IPP023NE7N3` | Tolerance | pass | 41 | meas `tq` 1.72e-5 (limit 1e-3) |
| `library/IPP024N06N3` | Tolerance | pass | 41 | meas `tq` 1.43e-5 (limit 1e-3) |
| `library/IPP028N08N3` | Tolerance | pass | 46 | meas `tq` 1.39e-5 (limit 1e-3) |
| `library/IPP030N10N3` | Tolerance | pass | 46 | meas `tq` 2.17e-5 (limit 1e-3) |
| `library/IPP032N06N3` | Tolerance | pass | 41 | meas `tq` 1.28e-5 (limit 1e-3) |
| `library/IPP034N03L` | Tolerance | pass | 46 | meas `tq` 9.08e-6 (limit 1e-3) |
| `library/IPP034NE7N3` | Tolerance | pass | 41 | meas `tq` 1.55e-5 (limit 1e-3) |
| `library/IPP037N06L3` | Tolerance | pass | 46 | meas `tq` 4.22e-6 (limit 1e-3) |
| `library/IPP037N08N3` | Tolerance | pass | 46 | meas `tq` 1.59e-5 (limit 1e-3) |
| `library/IPP039N04L` | Tolerance | pass | 46 | meas `tq` 3.93e-5 (limit 1e-3) |
| `library/IPP040N06N3` | Tolerance | pass | 41 | meas `tq` 1.11e-5 (limit 1e-3) |
| `library/IPP041N04N` | Tolerance | pass | 41 | meas `tq` 1.27e-5 (limit 1e-3) |
| `library/IPP042N03L` | Tolerance | pass | 46 | meas `tq` 9.38e-6 (limit 1e-3) |
| `library/IPP045N10N3` | Tolerance | pass | 46 | meas `tq` 2.77e-5 (limit 1e-3) |
| `library/IPP048N04N` | Tolerance | pass | 41 | meas `tq` 1.10e-5 (limit 1e-3) |
| `library/IPP048N12N3` | Tolerance | pass | 41 | meas `tq` 4.58e-5 (limit 1e-3) |
| `library/IPP052N06L3` | Tolerance | pass | 46 | meas `tq` 3.04e-6 (limit 1e-3) |
| `library/IPP052NE7N3` | Tolerance | pass | 41 | meas `tq` 1.07e-5 (limit 1e-3) |
| `library/IPP055N03L` | Tolerance | pass | 46 | meas `tq` 1.83e-6 (limit 1e-3) |
| `library/IPP057N06N3` | Tolerance | pass | 41 | meas `tq` 7.00e-6 (limit 1e-3) |
| `library/IPP057N08N3` | Tolerance | pass | 46 | meas `tq` 1.42e-5 (limit 1e-3) |
| `library/IPP05CN10L` | Tolerance | pass | 46 | meas `tq` 4.55e-5 (limit 1e-3) |
| `library/IPP065N03L` | Tolerance | pass | 46 | meas `tq` 5.53e-6 (limit 1e-3) |
| `library/IPP065N04N` | Tolerance | pass | 41 | meas `tq` 8.93e-6 (limit 1e-3) |
| `library/IPP06CN10L` | Tolerance | pass | 46 | meas `tq` 4.65e-5 (limit 1e-3) |
| `library/IPP070N08N3` | Tolerance | pass | 46 | meas `tq` 1.30e-5 (limit 1e-3) |
| `library/IPP072N10N3` | Tolerance | pass | 46 | meas `tq` 1.92e-5 (limit 1e-3) |
| `library/IPP075N15N3` | Tolerance | pass | 46 | meas `tq` 2.10e-4 (limit 1e-3) |
| `library/IPP076N12N3` | Tolerance | pass | 41 | meas `tq` 3.12e-5 (limit 1e-3) |
| `library/IPP080N03L` | Tolerance | pass | 46 | meas `tq` 4.31e-6 (limit 1e-3) |
| `library/IPP084N06L3` | Tolerance | pass | 46 | meas `tq` 2.02e-6 (limit 1e-3) |
| `library/IPP086N10N3` | Tolerance | pass | 46 | meas `tq` 1.78e-5 (limit 1e-3) |
| `library/IPP093N06N3` | Tolerance | pass | 41 | meas `tq` 6.43e-6 (limit 1e-3) |
| `library/IPP096N03L` | Tolerance | pass | 46 | meas `tq` 2.62e-6 (limit 1e-3) |
| `library/IPP100N08N3` | Tolerance | pass | 46 | meas `tq` 1.02e-5 (limit 1e-3) |
| `library/IPP110N20N3` | Tolerance | pass | 41 | meas `tq` 3.05e-5 (limit 1e-3) |
| `library/IPP111N15N3` | Tolerance | pass | 46 | meas `tq` 9.41e-5 (limit 1e-3) |
| `library/IPP114N03L` | Tolerance | pass | 46 | meas `tq` 3.26e-6 (limit 1e-3) |
| `library/IPP114N12N3` | Tolerance | pass | 41 | meas `tq` 2.30e-5 (limit 1e-3) |
| `library/IPP126N10N3` | Tolerance | pass | 46 | meas `tq` 1.51e-5 (limit 1e-3) |
| `library/IPP12CN10L` | Tolerance | pass | 46 | meas `tq` 3.45e-5 (limit 1e-3) |
| `library/IPP139N08N3` | Tolerance | pass | 46 | meas `tq` 9.15e-6 (limit 1e-3) |
| `library/IPP147N03L` | Tolerance | pass | 46 | meas `tq` 4.12e-6 (limit 1e-3) |
| `library/IPP147N12N3` | Tolerance | pass | 41 | meas `tq` 2.35e-5 (limit 1e-3) |
| `library/IPP180N10N3` | Tolerance | pass | 46 | meas `tq` 1.26e-5 (limit 1e-3) |
| `library/IPP200N25N3` | Tolerance | pass | 41 | meas `tq` 2.95e-5 (limit 1e-3) |
| `library/IPP230N06L3` | Tolerance | pass | 46 | meas `tq` 3.36e-7 (limit 1e-3) |
| `library/IPP260N06N3` | Tolerance | pass | 41 | meas `tq` 2.06e-6 (limit 1e-3) |
| `library/IPP320N20N3` | Tolerance | pass | 41 | meas `tq` 8.65e-5 (limit 1e-3) |
| `library/IPP530N15N3` | Tolerance | pass | 41 | meas `tq` 1.15e-5 (limit 1e-3) |
| `library/IPP600N25N3` | Tolerance | pass | 41 | meas `tq` 2.17e-4 (limit 1e-3) |
| `library/IPS031N03L` | Tolerance | pass | 46 | meas `tq` 9.14e-6 (limit 1e-3) |
| `library/IPS040N03L` | Tolerance | pass | 46 | meas `tq` 1.07e-5 (limit 1e-3) |
| `library/IPS050N03L` | Tolerance | pass | 46 | meas `tq` 7.70e-6 (limit 1e-3) |
| `library/IPS060N03L` | Tolerance | pass | 46 | meas `tq` 6.03e-6 (limit 1e-3) |
| `library/IPS075N03L` | Tolerance | pass | 46 | meas `tq` 5.01e-6 (limit 1e-3) |
| `library/IPS090N03L` | Tolerance | pass | 46 | meas `tq` 3.05e-6 (limit 1e-3) |
| `library/IPS105N03L` | Tolerance | pass | 46 | meas `tq` 3.25e-6 (limit 1e-3) |
| `library/IPS110N12N3` | Tolerance | pass | 46 | meas `tq` 2.11e-5 (limit 1e-3) |
| `library/IPS12CN10L` | Tolerance | pass | 46 | meas `tq` 3.45e-5 (limit 1e-3) |
| `library/IPS135N03L` | Tolerance | pass | 46 | meas `tq` 2.97e-6 (limit 1e-3) |
| `library/IPT004N03L` | Tolerance | pass | 46 | meas `tq` 1.09e-5 (limit 1e-3) |
| `library/IPT015N10N5` | Tolerance | pass | 46 | meas `tq` 2.74e-5 (limit 1e-3) |
| `library/IPT020N10N3` | Tolerance | pass | 46 | meas `tq` 1.96e-5 (limit 1e-3) |
| `library/IPU039N03L` | Tolerance | pass | 46 | meas `tq` 8.59e-6 (limit 1e-3) |
| `library/IPU050N03L` | Tolerance | pass | 46 | meas `tq` 7.70e-6 (limit 1e-3) |
| `library/IPU060N03L` | Tolerance | pass | 46 | meas `tq` 6.03e-6 (limit 1e-3) |
| `library/IPU075N03L` | Tolerance | pass | 46 | meas `tq` 5.01e-6 (limit 1e-3) |
| `library/IPU090N03L` | Tolerance | pass | 46 | meas `tq` 3.05e-6 (limit 1e-3) |
| `library/IPU103N08N3` | Tolerance | pass | 46 | meas `tq` 1.09e-5 (limit 1e-3) |
| `library/IPU105N03L` | Tolerance | pass | 46 | meas `tq` 3.62e-6 (limit 1e-3) |
| `library/IPU135N03L` | Tolerance | pass | 46 | meas `tq` 2.97e-6 (limit 1e-3) |
| `library/IPU135N08N3` | Tolerance | pass | 46 | meas `tq` 8.68e-6 (limit 1e-3) |
| `library/IRF1010E` | Tolerance | pass | 41 | meas `tq` 2.67e-5 (limit 1e-3) |
| `library/IRF1010EZ` | Tolerance | pass | 41 | meas `tq` 2.71e-6 (limit 1e-3) |
| `library/IRF1010N` | Tolerance | pass | 41 | meas `tq` 1.27e-5 (limit 1e-3) |
| `library/IRF1312S` | Tolerance | pass | 41 | meas `tq` 1.59e-6 (limit 1e-3) |
| `library/IRF1404` | Tolerance | pass | 41 | meas `tq` 8.21e-6 (limit 1e-3) |
| `library/IRF1404Z` | Tolerance | pass | 41 | meas `tq` 7.59e-7 (limit 1e-3) |
| `library/IRF1405` | Tolerance | pass | 41 | meas `tq` 1.99e-5 (limit 1e-3) |
| `library/IRF1407` | Tolerance | pass | 41 | meas `tq` 5.86e-5 (limit 1e-3) |
| `library/IRF1503` | Tolerance | pass | 41 | meas `tq` 3.82e-6 (limit 1e-3) |
| `library/IRF1503S` | Tolerance | pass | 41 | meas `tq` 3.78e-6 (limit 1e-3) |
| `library/IRF2204` | Tolerance | pass | 41 | meas `tq` 4.73e-5 (limit 1e-3) |
| `library/IRF2204S` | Tolerance | pass | 41 | meas `tq` 4.74e-5 (limit 1e-3) |
| `library/IRF2804` | Tolerance | pass | 41 | meas `tq` 9.20e-7 (limit 1e-3) |
| `library/IRF2804S` | Tolerance | pass | 41 | meas `tq` 8.40e-7 (limit 1e-3) |
| `library/IRF2805` | Tolerance | pass | 41 | meas `tq` 3.06e-5 (limit 1e-3) |
| `library/IRF2805S` | Tolerance | pass | 41 | meas `tq` 3.06e-5 (limit 1e-3) |
| `library/IRF2807` | Tolerance | pass | 41 | meas `tq` 4.60e-5 (limit 1e-3) |
| `library/IRF2807Z` | Tolerance | pass | 41 | meas `tq` 2.64e-6 (limit 1e-3) |
| `library/IRF2903ZS` | Tolerance | pass | 41 | meas `tq` 4.48e-7 (limit 1e-3) |
| `library/IRF2907Z` | Tolerance | pass | 41 | meas `tq` 4.65e-6 (limit 1e-3) |
| `library/IRF3205` | Tolerance | pass | 41 | meas `tq` 3.80e-5 (limit 1e-3) |
| `library/IRF3717` | Tolerance | pass | 46 | meas `tq` 4.02e-7 (limit 1e-3) |
| `library/IRF4905` | Tolerance | pass | 36 | meas `tq` 3.16e-6 (limit 1e-3) |
| `library/IRF510` | Tolerance | pass | 41 | meas `tq` 1.77e-5 (limit 1e-3) |
| `library/IRF530` | Tolerance | pass | 41 | meas `tq` 2.05e-6 (limit 1e-3) |
| `library/IRF530N` | Tolerance | pass | 41 | meas `tq` 6.05e-4 (limit 1e-3) |
| `library/IRF540N` | Tolerance | pass | 41 | meas `tq` 5.96e-4 (limit 1e-3) |
| `library/IRF6201` | Tolerance | pass | 37 | meas `tq` 7.48e-7 (limit 1e-3) |
| `library/IRF6609` | Tolerance | pass | 46 | meas `tq` 1.35e-7 (limit 1e-3) |
| `library/IRF6617` | Tolerance | pass | 46 | meas `tq` 2.15e-7 (limit 1e-3) |
| `library/IRF6618` | Tolerance | pass | 46 | meas `tq` 9.49e-8 (limit 1e-3) |
| `library/IRF6620` | Tolerance | pass | 46 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/IRF6623` | Tolerance | pass | 46 | meas `tq` 2.16e-7 (limit 1e-3) |
| `library/IRF6635` | Tolerance | pass | 46 | meas `tq` 7.59e-7 (limit 1e-3) |
| `library/IRF6644` | Tolerance | pass | 41 | meas `tq` 1.36e-6 (limit 1e-3) |
| `library/IRF6691` | Tolerance | pass | 46 | wave `V(gq) max` 1.34e-5 (limit 5e-2) |
| `library/IRF7204` | Tolerance | pass | 41 | meas `tq` 7.67e-7 (limit 1e-3) |
| `library/IRF7205` | Tolerance | pass | 41 | meas `tq` 1.50e-6 (limit 1e-3) |
| `library/IRF7413` | Tolerance | pass | 46 | meas `tq` 1.51e-6 (limit 1e-3) |
| `library/IRF7455` | Tolerance | pass | 51 | meas `tq` 6.40e-6 (limit 1e-3) |
| `library/IRF7468` | Tolerance | pass | 46 | meas `tq` 4.56e-5 (limit 1e-3) |
| `library/IRF7821` | Tolerance | pass | 46 | meas `tq` 5.13e-7 (limit 1e-3) |
| `library/IRF7831` | Tolerance | pass | 46 | meas `tq` 4.17e-7 (limit 1e-3) |
| `library/IRF7832` | Tolerance | pass | 46 | meas `tq` 3.52e-7 (limit 1e-3) |
| `library/IRF8721` | Tolerance | pass | 46 | meas `tq` 4.26e-7 (limit 1e-3) |
| `library/IRF8910` | Tolerance | pass | 46 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/IRF9540N` | Tolerance | pass | 36 | meas `tq` 1.01e-5 (limit 1e-3) |
| `library/IRF9Z24S_L` | Tolerance | pass | 36 | meas `tq` 1.38e-6 (limit 1e-3) |
| `library/IRFB4410Z` | Tolerance | pass | 41 | meas `tq` 1.72e-6 (limit 1e-3) |
| `library/IRFH3702` | Tolerance | pass | 46 | wave `V(gq) max` 3.40e-6 (limit 5e-2) |
| `library/IRFH3707` | Tolerance | pass | 46 | wave `V(gq) max` 1.35e-5 (limit 5e-2) |
| `library/IRFH5004` | Tolerance | pass | 41 | wave `V(gq) max` 2.74e-5 (limit 5e-2) |
| `library/IRFH5007` | Tolerance | pass | 41 | meas `tq` 1.78e-6 (limit 1e-3) |
| `library/IRFH5015` | Tolerance | pass | 41 | meas `tq` 4.37e-6 (limit 1e-3) |
| `library/IRFH5020` | Tolerance | pass | 41 | meas `tq` 2.89e-6 (limit 1e-3) |
| `library/IRFH5053` | Tolerance | pass | 41 | meas `tq` 1.10e-6 (limit 1e-3) |
| `library/IRFH5104` | Tolerance | pass | 41 | wave `V(gq) max` 2.44e-5 (limit 5e-2) |
| `library/IRFH5204` | Tolerance | pass | 41 | meas `tq` 7.70e-7 (limit 1e-3) |
| `library/IRFH5207` | Tolerance | pass | 41 | meas `tq` 2.11e-6 (limit 1e-3) |
| `library/IRFH5215` | Tolerance | pass | 41 | meas `tq` 3.31e-6 (limit 1e-3) |
| `library/IRFH5220` | Tolerance | pass | 41 | meas `tq` 6.59e-6 (limit 1e-3) |
| `library/IRFH5250` | Tolerance | pass | 46 | wave `V(gq) max` 1.13e-5 (limit 5e-2) |
| `library/IRFH5300` | Tolerance | pass | 46 | meas `tq` 2.32e-6 (limit 1e-3) |
| `library/IRFH5302D` | Tolerance | pass | 46 | meas `tq` 5.59e-7 (limit 1e-3) |
| `library/IRFH5306` | Tolerance | pass | 46 | meas `tq` 4.84e-7 (limit 1e-3) |
| `library/IRFH7921` | Tolerance | pass | 46 | meas `tq` 2.90e-7 (limit 1e-3) |
| `library/IRFH7932` | Tolerance | pass | 46 | meas `tq` 4.81e-7 (limit 1e-3) |
| `library/IRFH7936` | Tolerance | pass | 46 | meas `tq` 7.74e-8 (limit 1e-3) |
| `library/IRFHM830` | Tolerance | pass | 46 | wave `V(gq) max` 6.65e-6 (limit 5e-2) |
| `library/IRFHS8242` | Tolerance | pass | 46 | meas `tq` 2.99e-7 (limit 1e-3) |
| `library/IRFHS8342` | Tolerance | pass | 46 | meas `tq` 4.11e-7 (limit 1e-3) |
| `library/IRFL014` | Tolerance | pass | 41 | meas `tq` 4.74e-6 (limit 1e-3) |
| `library/IRFL4310` | Tolerance | pass | 41 | meas `tq` 5.31e-6 (limit 1e-3) |
| `library/IRFML8244` | Tolerance | pass | 46 | meas `tq` 4.14e-7 (limit 1e-3) |
| `library/IRFP054V` | Tolerance | pass | 41 | meas `tq` 9.92e-5 (limit 1e-3) |
| `library/IRFP240` | Tolerance | pass | 41 | meas `tq` 5.20e-6 (limit 1e-3) |
| `library/IRFP250N` | Tolerance | pass | 41 | meas `tq` 1.20e-4 (limit 1e-3) |
| `library/IRFP2907` | Tolerance | pass | 41 | meas `tq` 5.78e-5 (limit 1e-3) |
| `library/IRFP4668` | Tolerance | pass | 41 | meas `tq` 9.80e-6 (limit 1e-3) |
| `library/IRFP90N20D` | Tolerance | pass | 41 | meas `tq` 7.07e-5 (limit 1e-3) |
| `library/IRFR2307Z` | Tolerance | pass | 41 | meas `tq` 2.91e-6 (limit 1e-3) |
| `library/IRFR2607Z` | Tolerance | pass | 41 | meas `tq` 2.59e-6 (limit 1e-3) |
| `library/IRFR2905Z` | Tolerance | pass | 41 | meas `tq` 1.20e-6 (limit 1e-3) |
| `library/IRFS4010` | Tolerance | pass | 41 | wave `V(gq) max` 6.57e-5 (limit 5e-2) |
| `library/IRFZ24` | Tolerance | pass | 41 | meas `tq` 1.51e-6 (limit 1e-3) |
| `library/IRFZ44N` | Tolerance | pass | 41 | meas `tq` 3.86e-5 (limit 1e-3) |
| `library/IRFZ44V` | Tolerance | pass | 41 | meas `tq` 1.44e-5 (limit 1e-3) |
| `library/IRFZ46N` | Tolerance | pass | 41 | meas `tq` 7.12e-6 (limit 1e-3) |
| `library/IRFZ46NL` | Tolerance | pass | 41 | meas `tq` 3.74e-6 (limit 1e-3) |
| `library/IRFZ46NS` | Tolerance | pass | 41 | meas `tq` 3.07e-6 (limit 1e-3) |
| `library/IRFZ46Z` | Tolerance | pass | 41 | meas `tq` 1.07e-6 (limit 1e-3) |
| `library/IRFZ48N` | Tolerance | pass | 41 | meas `tq` 7.99e-6 (limit 1e-3) |
| `library/IRFZ48Z` | Tolerance | pass | 41 | meas `tq` 1.74e-6 (limit 1e-3) |
| `library/IRGB4062` | Tolerance | pass | 14 | meas `vceon` 9.80e-4 (limit 1e-3) |
| `library/IRL3915` | Tolerance | pass | 46 | meas `tq` 5.70e-5 (limit 1e-3) |
| `library/IRL530NS_L` | Tolerance | pass | 51 | meas `tq` 4.50e-6 (limit 1e-3) |
| `library/IRLH5036` | Tolerance | pass | 46 | meas `tq` 9.12e-7 (limit 1e-3) |
| `library/IRLHM620` | Tolerance | pass | 51 | meas `tq` 1.22e-6 (limit 1e-3) |
| `library/IRLHS6242` | Tolerance | pass | 46 | meas `tq` 3.83e-7 (limit 1e-3) |
| `library/IRLHS6376` | Tolerance | pass | 46 | meas `tq` 7.26e-7 (limit 1e-3) |
| `library/IRLML0040` | Tolerance | pass | 46 | meas `tq` 3.05e-7 (limit 1e-3) |
| `library/IRLML2502` | Tolerance | pass | 46 | meas `tq` 9.50e-7 (limit 1e-3) |
| `library/IRLML6244` | Tolerance | pass | 46 | meas `tq` 5.67e-7 (limit 1e-3) |
| `library/IRLML6246` | Tolerance | pass | 46 | meas `tq` 4.69e-7 (limit 1e-3) |
| `library/IRLML6344` | Tolerance | pass | 46 | meas `tq` 9.01e-7 (limit 1e-3) |
| `library/IRLML6346` | Tolerance | pass | 46 | meas `tq` 8.05e-7 (limit 1e-3) |
| `library/IRLML6402` | Tolerance | pass | 41 | meas `tq` 3.50e-7 (limit 1e-3) |
| `library/IRLR2908` | Tolerance | pass | 46 | meas `tq` 3.26e-5 (limit 1e-3) |
| `library/IRLR3802` | Tolerance | pass | 46 | meas `tq` 3.93e-7 (limit 1e-3) |
| `library/IRLZ44N` | Tolerance | pass | 51 | meas `tq` 8.76e-6 (limit 1e-3) |
| `library/IXFB300N10P` | Tolerance | pass | 61 | meas `tq` 1.25e-6 (limit 1e-3) |
| `library/IXTH500N04T2` | Tolerance | pass | 41 | meas `tq` 1.14e-6 (limit 1e-3) |
| `library/J111` | Tolerance | pass | 12 | meas `vgsoff` 1.50e-11 (limit 1e-3) |
| `library/J112` | Tolerance | pass | 12 | meas `vgsoff` 1.31e-11 (limit 1e-3) |
| `library/J113` | Tolerance | pass | 12 | op `V(s3)` 9.21e-11 (limit 1e-3) |
| `library/J175` | Tolerance | pass | 12 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/J177` | Tolerance | pass | 12 | op `V(s3)` 4.24e-11 (limit 1e-3) |
| `library/J201` | Tolerance | pass | 12 | op `V(s3)` 9.42e-11 (limit 1e-3) |
| `library/J202` | Tolerance | pass | 12 | meas `gfs` 1.63e-10 (limit 1e-3) |
| `library/J270` | Tolerance | pass | 12 | meas `gfs` 2.85e-11 (limit 1e-3) |
| `library/J310` | Tolerance | pass | 12 | meas `vgsoff` 3.32e-11 (limit 1e-3) |
| `library/KDZLV100` | Tolerance | pass | 25 | meas `ir` 1.82e-5 (limit 1e-3) |
| `library/KDZLV110` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZLV120` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZLV130` | Tolerance | pass | 25 | meas `ir` 8.01e-6 (limit 1e-3) |
| `library/KDZLV150` | Tolerance | pass | 25 | meas `ir` 1.66e-5 (limit 1e-3) |
| `library/KDZLV51` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZLV56` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/KDZLV62` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/KDZLV68` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZLV75` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZLV82` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZLV91` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZV10B` | Tolerance | pass | 25 | meas `ir` 5.98e-8 (limit 1e-3) |
| `library/KDZV11B` | Tolerance | pass | 25 | meas `ir` 6.07e-7 (limit 1e-3) |
| `library/KDZV12B` | Tolerance | pass | 25 | meas `ir` 6.66e-7 (limit 1e-3) |
| `library/KDZV13B` | Tolerance | pass | 25 | meas `ir` 6.66e-7 (limit 1e-3) |
| `library/KDZV15B` | Tolerance | pass | 25 | meas `ir` 5.46e-7 (limit 1e-3) |
| `library/KDZV16B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/KDZV18B` | Tolerance | pass | 25 | meas `ir` 1.21e-6 (limit 1e-3) |
| `library/KDZV22B` | Tolerance | pass | 25 | meas `ir` 2.41e-6 (limit 1e-3) |
| `library/KDZV24B` | Tolerance | pass | 25 | meas `ir` 8.53e-6 (limit 1e-3) |
| `library/KDZV27B` | Tolerance | pass | 25 | meas `ir` 5.88e-6 (limit 1e-3) |
| `library/KDZV30B` | Tolerance | pass | 25 | meas `ir` 3.47e-6 (limit 1e-3) |
| `library/KDZV33B` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/KDZV36B` | Tolerance | pass | 25 | meas `ir` 6.08e-6 (limit 1e-3) |
| `library/KDZV6_2B` | Tolerance | pass | 25 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/KDZV6_8B` | Tolerance | pass | 25 | meas `ir` 1.05e-6 (limit 1e-3) |
| `library/KDZV7_5B` | Tolerance | pass | 25 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/KDZV8_2B` | Tolerance | pass | 25 | meas `ir` 6.09e-7 (limit 1e-3) |
| `library/KDZV9_1B` | Tolerance | pass | 25 | meas `ir` 1.16e-6 (limit 1e-3) |
| `library/KV1471` | Tolerance | pass | 26 | meas `ic2` 2.75e-7 (limit 1e-3) |
| `library/LED_Blue` | Tolerance | pass | 29 | wave `I(Vct) max` 8.23e-6 (limit 5e-2) |
| `library/LED_Green` | Tolerance | pass | 29 | wave `I(Vct) max` 6.38e-6 (limit 5e-2) |
| `library/LED_Red` | Tolerance | pass | 29 | wave `I(Vct) max` 5.10e-6 (limit 5e-2) |
| `library/LED_White` | Tolerance | pass | 29 | wave `I(Vct) max` 8.23e-6 (limit 5e-2) |
| `library/LM1117-3.3` | Tolerance | pass | 18 | meas `iq` 6.16e-13 (limit 1e-3) |
| `library/LM1117-5.0` | Tolerance | pass | 13 | wave `V(outa) nrms` 9.73e-17 (limit 5e-3) |
| `library/LM2903` | Tolerance | pass | 27 | meas `tresp5` 1.44e-3 (limit 1e-2) |
| `library/LM311` | Tolerance | pass | 28 | meas `thl` 2.71e-3 (limit 1e-2) |
| `library/LM317` | Tolerance | pass | 21 | wave `V(outa) nrms` 3.26e-9 (limit 5e-3) |
| `library/LM324` | Tolerance | pass | 27 | wave `V(outa) max` 3.40e-3 (limit 5e-2) |
| `library/LM324_ac` | Tolerance | pass | 13 | meas `aol` 1.09e-13 (limit 1e-3) |
| `library/LM324_noise` | Tolerance | pass | 5 | meas `en` 3.52e-8 (limit 1e-3) |
| `library/LM339` | Tolerance | pass | 27 | meas `tresp5` 1.44e-3 (limit 1e-2) |
| `library/LM358` | Tolerance | pass | 29 | wave `V(outa) max` 7.52e-3 (limit 5e-2) |
| `library/LM358_ac` | Tolerance | pass | 13 | meas `aol` 4.22e-13 (limit 1e-3) |
| `library/LM393` | Tolerance | pass | 27 | meas `tresp5` 1.44e-3 (limit 1e-2) |
| `library/LM4040-2.5` | Tolerance | pass | 11 | meas `dv1` 3.60e-5 (limit 1e-3) |
| `library/LM4040-2.5_ac` | Tolerance | pass | 6 | meas `zz` 5.38e-15 (limit 1e-3) |
| `library/LM4040-4.1` | Tolerance | pass | 11 | meas `dv1` 3.33e-5 (limit 1e-3) |
| `library/LM4040-4.1_ac` | Tolerance | pass | 6 | meas `zz` 1.66e-14 (limit 1e-3) |
| `library/LM4040-5.0` | Tolerance | pass | 11 | meas `dv1` 2.99e-5 (limit 1e-3) |
| `library/LM4040-5.0_ac` | Tolerance | pass | 6 | meas `zz` 1.69e-14 (limit 1e-3) |
| `library/LM7805` | Tolerance | pass | 21 | meas `iq` 7.93e-12 (limit 1e-3) |
| `library/LM7812` | Tolerance | pass | 21 | wave `V(oa) max` 4.89e-5 (limit 5e-2) |
| `library/LM7815` | Tolerance | pass | 21 | wave `V(oa) max` 3.83e-6 (limit 5e-2) |
| `library/LM7905` | Tolerance | pass | 20 | wave `V(oa) max` 7.56e-5 (limit 5e-2) |
| `library/LM7912` | Tolerance | pass | 20 | wave `V(oa) max` 1.46e-5 (limit 5e-2) |
| `library/LM7915` | Tolerance | pass | 20 | wave `V(oa) max` 7.71e-7 (limit 5e-2) |
| `library/LS3958` | Tolerance | pass | 12 | op `V(s3)` 1.76e-10 (limit 1e-3) |
| `library/LS5907` | Tolerance | pass | 12 | meas `gfs` 1.13e-10 (limit 1e-3) |
| `library/LS840` | Tolerance | pass | 12 | meas `gfs` 1.23e-10 (limit 1e-3) |
| `library/LS841` | Tolerance | pass | 12 | meas `gfs` 1.23e-10 (limit 1e-3) |
| `library/LS842` | Tolerance | pass | 12 | meas `gfs` 1.23e-10 (limit 1e-3) |
| `library/LS843` | Tolerance | pass | 12 | op `V(s3)` 2.56e-10 (limit 1e-3) |
| `library/LS844` | Tolerance | pass | 12 | op `V(s3)` 2.56e-10 (limit 1e-3) |
| `library/LS845` | Tolerance | pass | 12 | op `V(s3)` 2.56e-10 (limit 1e-3) |
| `library/LSJ289A` | Tolerance | pass | 12 | op `V(s3)` 2.28e-11 (limit 1e-3) |
| `library/LSJ689A` | Tolerance | pass | 12 | op `V(s3)` 2.72e-11 (limit 1e-3) |
| `library/LSJ74A` | Tolerance | pass | 12 | op `V(s3)` 1.11e-11 (limit 1e-3) |
| `library/LSK170A` | Tolerance | pass | 12 | meas `gfs` 6.52e-12 (limit 1e-3) |
| `library/LSK170B` | Tolerance | pass | 12 | op `V(s3)` 6.76e-11 (limit 1e-3) |
| `library/LSK189` | Tolerance | pass | 12 | op `V(s3)` 1.00e-10 (limit 1e-3) |
| `library/LSK189A` | Tolerance | pass | 12 | op `V(s3)` 5.65e-11 (limit 1e-3) |
| `library/LSK389A` | Tolerance | pass | 12 | meas `id2` 1.35e-5 (limit 1e-3) |
| `library/LSK389B` | Tolerance | pass | 12 | meas `gfs` 4.71e-12 (limit 1e-3) |
| `library/LSK389C` | Tolerance | pass | 12 | op `V(s3)` 1.48e-11 (limit 1e-3) |
| `library/LSK489A` | Tolerance | pass | 12 | op `V(s3)` 1.75e-10 (limit 1e-3) |
| `library/LSK489B` | Tolerance | pass | 12 | op `V(s3)` 2.60e-11 (limit 1e-3) |
| `library/LTV817` | Tolerance | pass | 25 | meas `trise` 1.97e-6 (limit 1e-3) |
| `library/MAT-02` | Tolerance | pass | 52 | wave `I(Vb0) max` 1.47e-3 (limit 5e-2) |
| `library/MBR0520L` | Tolerance | pass | 32 | meas `ict` 7.40e-8 (limit 1e-3) |
| `library/MBR0540` | Tolerance | pass | 32 | meas `irv` 1.03e-7 (limit 1e-3) |
| `library/MBR735` | Tolerance | pass | 32 | meas `irv` 2.54e-7 (limit 1e-3) |
| `library/MBR745` | Tolerance | pass | 32 | meas `ict` 1.26e-7 (limit 1e-3) |
| `library/MBRS1100` | Tolerance | pass | 32 | meas `ict` 6.64e-8 (limit 1e-3) |
| `library/MBRS130L` | Tolerance | pass | 32 | meas `irv` 1.45e-7 (limit 1e-3) |
| `library/MBRS140` | Tolerance | pass | 32 | meas `ict` 1.09e-7 (limit 1e-3) |
| `library/MBRS340` | Tolerance | pass | 32 | meas `irv` 1.40e-7 (limit 1e-3) |
| `library/MBRS360` | Tolerance | pass | 32 | meas `ict` 1.12e-7 (limit 1e-3) |
| `library/MCP6002` | Tolerance | pass | 33 | meas `t1` 1.20e-4 (limit 1e-3) |
| `library/MCP6002_ac` | Tolerance | pass | 10 | meas `aol` 8.06e-15 (limit 1e-3) |
| `library/MF_R050` | Tolerance | pass | 49 | wave `Ix(x2:b) max` 2.17e-3 (limit 5e-2) |
| `library/MJE13005` | Tolerance | pass | 61 | wave `V(cw) nrms` 1.05e-3 (limit 5e-3) |
| `library/MJL1302A` | Tolerance | pass | 43 | meas `vbe` 5.57e-8 (limit 1e-3) |
| `library/MJL3281A` | Tolerance | pass | 43 | meas `vbe` 5.57e-8 (limit 1e-3) |
| `library/MMBF4416` | Tolerance | pass | 12 | meas `gfs` 8.53e-11 (limit 1e-3) |
| `library/MMBFJ310` | Tolerance | pass | 12 | meas `vgsoff` 3.32e-11 (limit 1e-3) |
| `library/MMBT2222A` | Tolerance | pass | 78 | wave `V(cw) nrms` 6.62e-4 (limit 5e-3) |
| `library/MMBT2907A` | Tolerance | pass | 78 | wave `V(cw) nrms` 5.43e-4 (limit 5e-3) |
| `library/MMBT3904` | Tolerance | pass | 78 | wave `V(cw) nrms` 4.81e-4 (limit 5e-3) |
| `library/MMBT3906` | Tolerance | pass | 78 | wave `V(cw) nrms` 3.23e-5 (limit 5e-3) |
| `library/MMBTH10` | Tolerance | pass | 52 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/MMBV109` | Tolerance | pass | 26 | meas `ic1` 2.80e-7 (limit 1e-3) |
| `library/MMBV2101` | Tolerance | pass | 26 | meas `ic1` 1.73e-7 (limit 1e-3) |
| `library/MMBV2109` | Tolerance | pass | 26 | meas `ic1` 9.37e-8 (limit 1e-3) |
| `library/MMBZ10VALY` | Tolerance | pass | 15 | wave `V(br) max` 7.26e-8 (limit 5e-2) |
| `library/MMBZ12VALY` | Tolerance | pass | 15 | wave `V(br) max` 3.75e-7 (limit 5e-2) |
| `library/MMBZ15VALY` | Tolerance | pass | 15 | wave `V(br) max` 1.66e-7 (limit 5e-2) |
| `library/MMBZ16VALY` | Tolerance | pass | 15 | wave `V(br) max` 5.80e-8 (limit 5e-2) |
| `library/MMBZ18VALY` | Tolerance | pass | 15 | wave `V(br) max` 7.92e-8 (limit 5e-2) |
| `library/MMBZ20VALY` | Tolerance | pass | 15 | wave `V(br) max` 3.19e-8 (limit 5e-2) |
| `library/MMBZ24VALY` | Tolerance | pass | 15 | wave `V(br) max` 4.75e-8 (limit 5e-2) |
| `library/MMBZ27VALY` | Tolerance | pass | 15 | wave `V(br) max` 9.13e-10 (limit 5e-2) |
| `library/MMBZ27VCLY` | Tolerance | pass | 15 | wave `V(br) max` 3.19e-9 (limit 5e-2) |
| `library/MMBZ30VALY` | Tolerance | pass | 15 | wave `V(br) max` 1.39e-9 (limit 5e-2) |
| `library/MMBZ33VALY` | Tolerance | pass | 15 | wave `V(br) max` 1.46e-9 (limit 5e-2) |
| `library/MMBZ36VALY` | Tolerance | pass | 15 | wave `V(br) max` 3.94e-10 (limit 5e-2) |
| `library/MMBZ6V8ALY` | Tolerance | pass | 15 | wave `V(br) max` 5.19e-7 (limit 5e-2) |
| `library/MMBZ9V1ALY` | Tolerance | pass | 15 | wave `V(br) max` 1.73e-8 (limit 5e-2) |
| `library/MPF102` | Tolerance | pass | 12 | meas `gfs` 2.47e-11 (limit 1e-3) |
| `library/MPSA06` | Tolerance | pass | 34 | op `V(ev)` 5.63e-8 (limit 1e-3) |
| `library/MPSA13` | Tolerance | pass | 34 | op `V(cs0)` 2.45e-7 (limit 1e-3) |
| `library/MPSA14` | Tolerance | pass | 34 | op `V(cs0)` 2.46e-6 (limit 1e-3) |
| `library/MPSA42` | Tolerance | pass | 43 | op `V(ev)` 5.64e-8 (limit 1e-3) |
| `library/MPSA92` | Tolerance | pass | 43 | op `V(ev)` 5.64e-8 (limit 1e-3) |
| `library/MPSH10` | Tolerance | pass | 52 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/MUR120` | Tolerance | pass | 30 | meas `trr` 1.86e-4 (limit 1e-3) |
| `library/MUR160` | Tolerance | pass | 30 | meas `trr` 8.07e-5 (limit 1e-3) |
| `library/MUR460` | Tolerance | pass | 32 | meas `trr` 1.40e-4 (limit 1e-3) |
| `library/MURS120` | Tolerance | pass | 31 | meas `irv` 7.98e-6 (limit 1e-3) |
| `library/MURS320` | Tolerance | pass | 32 | meas `irv` 2.73e-4 (limit 1e-3) |
| `library/MV2201` | Tolerance | pass | 26 | meas `ic1` 1.93e-7 (limit 1e-3) |
| `library/NCR18650B` | Tolerance | pass | 33 | op `Ix(x2:-)` 2.84e-5 (limit 1e-3) |
| `library/NDS9410A` | Tolerance | pass | 46 | meas `tq` 1.10e-6 (limit 1e-3) |
| `library/NE5532` | Tolerance | pass | 19 | wave `V(outa) max` 4.45e-3 (limit 5e-2) |
| `library/NE5532_ac` | Tolerance | pass | 13 | meas `aol` 3.30e-13 (limit 1e-3) |
| `library/NE5532_inoise` | Tolerance | pass | 6 | meas `vni` 3.61e-8 (limit 1e-3) |
| `library/NE5532_noise` | Tolerance | pass | 5 | meas `en` 3.02e-8 (limit 1e-3) |
| `library/NE555` | Tolerance | pass | 39 | wave `V(outa) nrms` 3.07e-2 (limit 5e-2) |
| `library/NSR20F30NXT5G` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/NTB52N10` | Tolerance | pass | 41 | meas `tq` 1.64e-5 (limit 1e-3) |
| `library/NTCLE100E3103` | Tolerance | pass | 84 | op `Ix(x1:a)` 3.39e-8 (limit 1e-3) |
| `library/NTLMS4502N` | Tolerance | pass | 46 | wave `V(gq) max` 1.11e-5 (limit 5e-2) |
| `library/NTMD4N03R2` | Tolerance | pass | 46 | meas `tq` 1.58e-6 (limit 1e-3) |
| `library/NTMFS5832NL` | Tolerance | pass | 46 | meas `tq` 4.18e-7 (limit 1e-3) |
| `library/NTMFS5C646NL` | Tolerance | pass | 46 | meas `tq` 2.42e-4 (limit 1e-3) |
| `library/NTR4101P` | Tolerance | pass | 46 | meas `tq` 7.22e-7 (limit 1e-3) |
| `library/OPA100M` | Tolerance | pass | 23 | wave `V(outa) max` 1.82e-2 (limit 5e-2) |
| `library/OPA100M_ac` | Tolerance | pass | 10 | meas `aol` 1.56e-14 (limit 1e-3) |
| `library/OPA211` | Tolerance | pass | 31 | wave `V(outa) max` 1.37e-2 (limit 5e-2) |
| `library/OPA211_ac` | Tolerance | pass | 11 | meas `aol` 1.05e-11 (limit 1e-3) |
| `library/OPA211_inoise` | Tolerance | pass | 6 | meas `vni` 3.59e-8 (limit 1e-3) |
| `library/OPA211_noise` | Tolerance | pass | 5 | meas `en` 1.90e-8 (limit 1e-3) |
| `library/OPA2134` | Tolerance | pass | 31 | wave `V(outa) max` 1.42e-2 (limit 5e-2) |
| `library/OPA2134_ac` | Tolerance | pass | 13 | meas `aol` 2.19e-12 (limit 1e-3) |
| `library/OPA2134_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/OPA2134_noise` | Tolerance | pass | 5 | meas `en` 3.22e-8 (limit 1e-3) |
| `library/OPA350` | Tolerance | pass | 31 | wave `V(outa) nrms` 1.22e-3 (limit 5e-3) |
| `library/OPA350_ac` | Tolerance | pass | 13 | meas `aol` 6.92e-12 (limit 1e-3) |
| `library/OPA350_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/OPA350_noise` | Tolerance | pass | 5 | meas `en` 3.17e-8 (limit 1e-3) |
| `library/OPA376` | Tolerance | pass | 31 | wave `V(outa) max` 2.76e-3 (limit 5e-2) |
| `library/OPA376_ac` | Tolerance | pass | 13 | meas `aol` 1.64e-11 (limit 1e-3) |
| `library/OPA376_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/OPA376_noise` | Tolerance | pass | 5 | meas `en` 3.20e-8 (limit 1e-3) |
| `library/PDS5100` | Tolerance | pass | 32 | meas `ict` 1.00e-7 (limit 1e-3) |
| `library/PDS760` | Tolerance | pass | 32 | meas `ict` 1.29e-7 (limit 1e-3) |
| `library/PDZV10B` | Tolerance | pass | 25 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/PDZV11B` | Tolerance | pass | 25 | meas `ir` 8.81e-7 (limit 1e-3) |
| `library/PDZV12B` | Tolerance | pass | 25 | meas `ir` 6.66e-7 (limit 1e-3) |
| `library/PDZV13B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/PDZV15B` | Tolerance | pass | 25 | meas `ir` 2.30e-6 (limit 1e-3) |
| `library/PDZV16B` | Tolerance | pass | 25 | meas `ir` 1.76e-6 (limit 1e-3) |
| `library/PDZV18B` | Tolerance | pass | 25 | meas `zzk` 5.69e-8 (limit 1e-3) |
| `library/PDZV20B` | Tolerance | pass | 25 | meas `ir` 1.21e-6 (limit 1e-3) |
| `library/PDZV22B` | Tolerance | pass | 25 | meas `ir` 3.49e-6 (limit 1e-3) |
| `library/PDZV24B` | Tolerance | pass | 25 | meas `ir` 2.40e-6 (limit 1e-3) |
| `library/PDZV27B` | Tolerance | pass | 25 | meas `ir` 3.48e-6 (limit 1e-3) |
| `library/PDZV30B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/PDZV33B` | Tolerance | pass | 25 | meas `ir` 3.70e-6 (limit 1e-3) |
| `library/PDZV36B` | Tolerance | pass | 25 | meas `ir` 3.69e-6 (limit 1e-3) |
| `library/PDZV6_2B` | Tolerance | pass | 25 | meas `ir` 7.18e-7 (limit 1e-3) |
| `library/PDZV6_8B` | Tolerance | pass | 25 | meas `ir` 4.43e-7 (limit 1e-3) |
| `library/PDZV7_5B` | Tolerance | pass | 25 | meas `ir` 1.02e-6 (limit 1e-3) |
| `library/PDZV8_2B` | Tolerance | pass | 25 | meas `ir` 2.10e-6 (limit 1e-3) |
| `library/PDZV9_1B` | Tolerance | pass | 25 | meas `zzk` 5.62e-8 (limit 1e-3) |
| `library/PH2625L` | Tolerance | pass | 37 | meas `tq` 3.08e-7 (limit 1e-3) |
| `library/PH6325L` | Tolerance | pass | 37 | meas `tq` 4.83e-7 (limit 1e-3) |
| `library/PIEZO_7BB_20_6` | Tolerance | pass | 18 | wave `Ix(x1:+) max` 4.68e-14 (limit 5e-2) |
| `library/PMBT2222A` | Tolerance | pass | 78 | wave `V(cw) nrms` 6.62e-4 (limit 5e-3) |
| `library/PMBT2907A` | Tolerance | pass | 78 | wave `V(cw) nrms` 5.43e-4 (limit 5e-3) |
| `library/PMBT3904` | Tolerance | pass | 78 | wave `V(cw) nrms` 4.81e-4 (limit 5e-3) |
| `library/PMBT3906` | Tolerance | pass | 78 | wave `V(cw) nrms` 3.23e-5 (limit 5e-3) |
| `library/PMEG2005AEA` | Tolerance | pass | 32 | meas `ict` 4.06e-7 (limit 1e-3) |
| `library/PMEG2005EB` | Tolerance | pass | 32 | meas `ict` 3.64e-7 (limit 1e-3) |
| `library/PMEG2010BEA` | Tolerance | pass | 32 | meas `ict` 4.15e-7 (limit 1e-3) |
| `library/PMEG2010EA` | Tolerance | pass | 32 | meas `ict` 6.31e-8 (limit 1e-3) |
| `library/PMEG2020AEA` | Tolerance | pass | 32 | meas `ict` 7.24e-8 (limit 1e-3) |
| `library/PMEG3005AEA` | Tolerance | pass | 32 | meas `ict` 4.21e-7 (limit 1e-3) |
| `library/PMEG3010BEA` | Tolerance | pass | 32 | meas `ict` 4.15e-7 (limit 1e-3) |
| `library/PMEG4005AEA` | Tolerance | pass | 32 | meas `ict` 4.15e-7 (limit 1e-3) |
| `library/PMEG4010BEA` | Tolerance | pass | 32 | meas `ict` 4.15e-7 (limit 1e-3) |
| `library/PMEG6010AED` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/PN2222A` | Tolerance | pass | 78 | wave `V(cw) nrms` 6.62e-4 (limit 5e-3) |
| `library/PRLL5817` | Tolerance | pass | 32 | meas `ict` 1.25e-7 (limit 1e-3) |
| `library/PSMN040100MSE` | Tolerance | pass | 66 | meas `tq` 7.05e-7 (limit 1e-3) |
| `library/PSMN075100MSE` | Tolerance | pass | 57 | meas `tq` 6.64e-7 (limit 1e-3) |
| `library/PSMN0R725YLD` | Tolerance | pass | 37 | meas `tq` 1.16e-6 (limit 1e-3) |
| `library/PSMN0R925YLC` | Tolerance | pass | 37 | meas `tq` 2.11e-6 (limit 1e-3) |
| `library/PSMN0R925YLD` | Tolerance | pass | 37 | meas `tq` 1.22e-6 (limit 1e-3) |
| `library/PSMN1R025YLD` | Tolerance | pass | 37 | meas `tq` 1.41e-6 (limit 1e-3) |
| `library/PSMN1R030YLC` | Tolerance | pass | 37 | meas `tq` 1.87e-6 (limit 1e-3) |
| `library/PSMN1R030YLD` | Tolerance | pass | 37 | meas `tq` 1.64e-6 (limit 1e-3) |
| `library/PSMN1R040YLD` | Tolerance | pass | 37 | meas `tq` 2.95e-6 (limit 1e-3) |
| `library/PSMN1R140BS` | Tolerance | pass | 41 | wave `V(gq) max` 1.68e-5 (limit 5e-2) |
| `library/PSMN1R230YLD` | Tolerance | pass | 37 | meas `tq` 1.71e-6 (limit 1e-3) |
| `library/PSMN1R330YL` | Tolerance | pass | 37 | meas `tq` 1.23e-6 (limit 1e-3) |
| `library/PSMN1R430YLD` | Tolerance | pass | 37 | meas `tq` 1.14e-6 (limit 1e-3) |
| `library/PSMN1R440YLD` | Tolerance | pass | 37 | meas `tq` 2.56e-6 (limit 1e-3) |
| `library/PSMN1R530YLC` | Tolerance | pass | 37 | meas `tq` 2.38e-6 (limit 1e-3) |
| `library/PSMN1R640YLC` | Tolerance | pass | 37 | meas `tq` 3.14e-6 (limit 1e-3) |
| `library/PSMN1R725YLD` | Tolerance | pass | 37 | meas `tq` 1.63e-6 (limit 1e-3) |
| `library/PSMN1R940PL` | Tolerance | pass | 37 | meas `tq` 2.84e-6 (limit 1e-3) |
| `library/PSMN2R025MLD` | Tolerance | pass | 37 | meas `tq` 1.13e-6 (limit 1e-3) |
| `library/PSMN2R025YLD` | Tolerance | pass | 37 | meas `tq` 1.45e-6 (limit 1e-3) |
| `library/PSMN2R030YLE` | Tolerance | pass | 37 | meas `tq` 1.96e-6 (limit 1e-3) |
| `library/PSMN2R430MLD` | Tolerance | pass | 37 | meas `tq` 1.41e-6 (limit 1e-3) |
| `library/PSMN2R430YLD` | Tolerance | pass | 37 | meas `tq` 7.13e-7 (limit 1e-3) |
| `library/PSMN2R630YLC` | Tolerance | pass | 37 | meas `tq` 1.85e-6 (limit 1e-3) |
| `library/PSMN2R825MLC` | Tolerance | pass | 46 | meas `tq` 1.18e-6 (limit 1e-3) |
| `library/PSMN3R030YLD` | Tolerance | pass | 37 | meas `tq` 1.60e-6 (limit 1e-3) |
| `library/PSMN3R225YLC` | Tolerance | pass | 37 | meas `tq` 2.48e-6 (limit 1e-3) |
| `library/PSMN3R525MLD` | Tolerance | pass | 37 | meas `tq` 1.38e-6 (limit 1e-3) |
| `library/PSMN4R030YL` | Tolerance | pass | 37 | meas `tq` 1.39e-6 (limit 1e-3) |
| `library/PSMN4R030YLD` | Tolerance | pass | 37 | meas `tq` 1.12e-6 (limit 1e-3) |
| `library/PSMN4R230MLD` | Tolerance | pass | 37 | meas `tq` 1.75e-6 (limit 1e-3) |
| `library/PSMN5R425YLD` | Tolerance | pass | 37 | meas `tq` 2.37e-6 (limit 1e-3) |
| `library/PSMN6R025YLD` | Tolerance | pass | 37 | meas `tq` 1.86e-6 (limit 1e-3) |
| `library/PSMN6R030YLD` | Tolerance | pass | 37 | meas `tq` 7.29e-8 (limit 1e-3) |
| `library/PSMN6R125MLD` | Tolerance | pass | 37 | meas `tq` 1.94e-6 (limit 1e-3) |
| `library/PSMN6R130YLD` | Tolerance | pass | 37 | meas `tq` 3.04e-6 (limit 1e-3) |
| `library/PSMN7R530MLD` | Tolerance | pass | 37 | meas `tq` 2.70e-6 (limit 1e-3) |
| `library/PSMN7R530YLD` | Tolerance | pass | 37 | meas `tq` 2.67e-6 (limit 1e-3) |
| `library/QS6K1` | Tolerance | pass | 51 | meas `tq` 3.19e-6 (limit 1e-3) |
| `library/QS6K21` | Tolerance | pass | 51 | meas `tq` 6.07e-6 (limit 1e-3) |
| `library/QS8J4` | Tolerance | pass | 46 | meas `tq` 6.31e-7 (limit 1e-3) |
| `library/QS8K2` | Tolerance | pass | 51 | meas `tq` 1.16e-6 (limit 1e-3) |
| `library/QS8M51_N` | Tolerance | pass | 51 | meas `tq` 2.94e-6 (limit 1e-3) |
| `library/QS8M51_P` | Tolerance | pass | 46 | meas `tq` 1.02e-4 (limit 1e-3) |
| `library/QST3` | Tolerance | pass | 84 | meas `vbelow` 5.68e-8 (limit 1e-3) |
| `library/QSX1` | Tolerance | pass | 111 | op `V(el)` 5.68e-8 (limit 1e-3) |
| `library/R6020PNJ` | Tolerance | pass | 41 | meas `tq` 6.08e-5 (limit 1e-3) |
| `library/RB021VAM90` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB050LAM-30` | Tolerance | pass | 32 | meas `irv` 1.94e-7 (limit 1e-3) |
| `library/RB050LAM-40` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB050LAM-60` | Tolerance | pass | 32 | meas `ict` 1.27e-7 (limit 1e-3) |
| `library/RB051LAM-40` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB051MM-2Y` | Tolerance | pass | 33 | meas `trr` 4.19e-5 (limit 1e-3) |
| `library/RB055LAM-30` | Tolerance | pass | 32 | meas `irv` 6.01e-8 (limit 1e-3) |
| `library/RB055LAM-40` | Tolerance | pass | 32 | meas `irv` 9.27e-8 (limit 1e-3) |
| `library/RB055LAM-60` | Tolerance | pass | 32 | meas `irv` 1.32e-7 (limit 1e-3) |
| `library/RB056LAM-40` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB058LAM-30` | Tolerance | pass | 32 | meas `irv` 5.60e-6 (limit 1e-3) |
| `library/RB058LAM-40` | Tolerance | pass | 32 | meas `irv` 6.49e-6 (limit 1e-3) |
| `library/RB058LAM-60` | Tolerance | pass | 32 | meas `irv` 2.66e-5 (limit 1e-3) |
| `library/RB058LAM100` | Tolerance | pass | 32 | meas `irv` 1.05e-7 (limit 1e-3) |
| `library/RB058LAM150` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB060LAM-40` | Tolerance | pass | 32 | meas `ict` 4.19e-7 (limit 1e-3) |
| `library/RB060MM-30` | Tolerance | pass | 33 | meas `trr` 4.20e-5 (limit 1e-3) |
| `library/RB060MM-40` | Tolerance | pass | 33 | wave `I(Vct) nrms` 3.96e-3 (limit 5e-3) |
| `library/RB060MM-60` | Tolerance | pass | 33 | meas `trr` 4.02e-5 (limit 1e-3) |
| `library/RB061QS-20` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB061US-30` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB068LAM-30` | Tolerance | pass | 32 | meas `irv` 1.08e-5 (limit 1e-3) |
| `library/RB068LAM-40` | Tolerance | pass | 32 | meas `irv` 4.42e-6 (limit 1e-3) |
| `library/RB068LAM-60` | Tolerance | pass | 32 | meas `ict0` 1.38e-6 (limit 1e-3) |
| `library/RB068LAM100` | Tolerance | pass | 33 | wave `I(Vct) nrms` 4.54e-3 (limit 5e-3) |
| `library/RB068LAM150` | Tolerance | pass | 32 | meas `ict` 1.05e-7 (limit 1e-3) |
| `library/RB068M-40` | Tolerance | pass | 32 | meas `irv` 6.94e-6 (limit 1e-3) |
| `library/RB068M-60` | Tolerance | pass | 32 | meas `irv` 4.87e-6 (limit 1e-3) |
| `library/RB068MM-30` | Tolerance | pass | 33 | meas `trr` 2.49e-5 (limit 1e-3) |
| `library/RB068MM100` | Tolerance | pass | 32 | meas `irv` 4.13e-7 (limit 1e-3) |
| `library/RB070MM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB075BGE40S` | Tolerance | pass | 32 | meas `irv` 2.15e-5 (limit 1e-3) |
| `library/RB075BM40S` | Tolerance | pass | 32 | meas `irv` 5.18e-6 (limit 1e-3) |
| `library/RB078BGE30S` | Tolerance | pass | 32 | meas `ict0` 2.99e-6 (limit 1e-3) |
| `library/RB078BM30S` | Tolerance | pass | 32 | meas `irv` 1.33e-5 (limit 1e-3) |
| `library/RB080LAM-30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB081LAM-20` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB085BGE-30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB085BGE-40` | Tolerance | pass | 32 | meas `irv` 1.04e-7 (limit 1e-3) |
| `library/RB085BM-60` | Tolerance | pass | 33 | wave `I(Vct) nrms` 4.11e-3 (limit 5e-3) |
| `library/RB085BM-90` | KnownDiff | known-diff | 33 | wave `I(Vct) nrms` 5.04e-3 (limit 5e-3) |
| `library/RB085T-40NZ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB085T-60NZ` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB085T-90NZ` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RB088BGE150` | Tolerance | pass | 32 | meas `irv` 3.61e-7 (limit 1e-3) |
| `library/RB088BM-30` | Tolerance | pass | 32 | meas `irv` 1.31e-5 (limit 1e-3) |
| `library/RB088BM-40` | Tolerance | pass | 32 | meas `irv` 1.36e-5 (limit 1e-3) |
| `library/RB088BM-60` | Tolerance | pass | 32 | meas `irv` 2.80e-6 (limit 1e-3) |
| `library/RB088BM100` | Tolerance | pass | 32 | meas `irv` 8.94e-7 (limit 1e-3) |
| `library/RB088LAM-30` | Tolerance | pass | 32 | meas `irv` 3.75e-5 (limit 1e-3) |
| `library/RB088LAM-40` | Tolerance | pass | 32 | meas `irv` 1.05e-5 (limit 1e-3) |
| `library/RB088LAM-60` | Tolerance | pass | 32 | meas `irv` 5.11e-6 (limit 1e-3) |
| `library/RB088LAM100` | Tolerance | pass | 32 | meas `irv` 1.26e-6 (limit 1e-3) |
| `library/RB088LAM150` | Tolerance | pass | 32 | meas `irv` 8.45e-8 (limit 1e-3) |
| `library/RB088NS-30` | Tolerance | pass | 32 | meas `irv` 1.95e-6 (limit 1e-3) |
| `library/RB088NS-40` | Tolerance | pass | 32 | meas `irv` 1.24e-6 (limit 1e-3) |
| `library/RB088NS-60` | Tolerance | pass | 32 | meas `irv` 1.48e-5 (limit 1e-3) |
| `library/RB088NS100` | Tolerance | pass | 32 | meas `irv` 3.43e-6 (limit 1e-3) |
| `library/RB088NS150` | Tolerance | pass | 32 | meas `irv` 8.13e-7 (limit 1e-3) |
| `library/RB088T-60NZ` | Tolerance | pass | 32 | meas `irv` 2.31e-6 (limit 1e-3) |
| `library/RB088T100NZ` | Tolerance | pass | 32 | meas `irv` 1.99e-6 (limit 1e-3) |
| `library/RB088T150NZ` | Tolerance | pass | 32 | meas `irv` 6.43e-7 (limit 1e-3) |
| `library/RB095BGE-30` | Tolerance | pass | 32 | meas `irv` 1.48e-7 (limit 1e-3) |
| `library/RB095BGE-40` | Tolerance | pass | 32 | meas `irv` 9.05e-8 (limit 1e-3) |
| `library/RB095BGE-60` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RB095BGE-90` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RB095T-40NZ` | Tolerance | pass | 32 | meas `irv` 1.23e-7 (limit 1e-3) |
| `library/RB095T-60NZ` | Tolerance | pass | 32 | op `V(f0)` 5.60e-8 (limit 1e-3) |
| `library/RB095T-90NZ` | Tolerance | pass | 32 | meas `ict` 9.86e-8 (limit 1e-3) |
| `library/RB098BGE-30` | Tolerance | pass | 32 | meas `irv` 1.02e-5 (limit 1e-3) |
| `library/RB098BGE-40` | Tolerance | pass | 32 | meas `irv` 1.20e-6 (limit 1e-3) |
| `library/RB098BGE-60` | Tolerance | pass | 32 | meas `irv` 2.42e-5 (limit 1e-3) |
| `library/RB098BM-30` | Tolerance | pass | 32 | meas `irv` 1.21e-5 (limit 1e-3) |
| `library/RB098BM-40` | Tolerance | pass | 32 | meas `irv` 7.94e-6 (limit 1e-3) |
| `library/RB098BM-60` | Tolerance | pass | 32 | meas `irv` 5.92e-6 (limit 1e-3) |
| `library/RB098BM100` | Tolerance | pass | 32 | meas `irv` 5.98e-6 (limit 1e-3) |
| `library/RB098BM150` | Tolerance | pass | 32 | meas `irv` 7.37e-6 (limit 1e-3) |
| `library/RB160LAM-40` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB160LAM-90` | Tolerance | pass | 32 | meas `ict` 1.18e-7 (limit 1e-3) |
| `library/RB160MM-30` | Tolerance | pass | 33 | meas `trr` 2.60e-5 (limit 1e-3) |
| `library/RB160MM-40` | Tolerance | pass | 33 | meas `trr` 2.99e-5 (limit 1e-3) |
| `library/RB160MM-50` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB160MM-60` | Tolerance | pass | 32 | meas `irv` 8.53e-8 (limit 1e-3) |
| `library/RB160MM-90` | Tolerance | pass | 33 | meas `trr` 3.78e-5 (limit 1e-3) |
| `library/RB160VAM-40` | Tolerance | pass | 32 | meas `irv` 1.18e-7 (limit 1e-3) |
| `library/RB160VAM-60` | Tolerance | pass | 32 | op `V(f0)` 5.64e-8 (limit 1e-3) |
| `library/RB161MM-20` | Tolerance | pass | 33 | meas `trr` 3.65e-5 (limit 1e-3) |
| `library/RB161QS-40` | Tolerance | pass | 32 | op `V(f0)` 5.63e-8 (limit 1e-3) |
| `library/RB161VAM-20` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB162LAM-40` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RB162LAM-60` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB162MM-30` | Tolerance | pass | 33 | meas `trr` 3.85e-5 (limit 1e-3) |
| `library/RB162MM-40` | Tolerance | pass | 33 | meas `trr` 5.16e-5 (limit 1e-3) |
| `library/RB162MM-60` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB162VAM-20` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB168LAM-30` | Tolerance | pass | 32 | meas `irv` 6.25e-6 (limit 1e-3) |
| `library/RB168LAM-40` | Tolerance | pass | 32 | meas `irv` 1.10e-6 (limit 1e-3) |
| `library/RB168LAM-60` | Tolerance | pass | 32 | meas `ict` 1.29e-7 (limit 1e-3) |
| `library/RB168LAM100` | Tolerance | pass | 32 | meas `irv` 2.25e-6 (limit 1e-3) |
| `library/RB168LAM150` | Tolerance | pass | 32 | meas `irv` 1.87e-7 (limit 1e-3) |
| `library/RB168MM-30` | Tolerance | pass | 33 | meas `trr` 1.48e-5 (limit 1e-3) |
| `library/RB168MM-40` | Tolerance | pass | 33 | meas `trr` 1.62e-5 (limit 1e-3) |
| `library/RB168MM-60` | Tolerance | pass | 32 | meas `irv` 2.03e-5 (limit 1e-3) |
| `library/RB168MM100` | Tolerance | pass | 32 | meas `irv` 2.23e-7 (limit 1e-3) |
| `library/RB168MM150` | Tolerance | pass | 32 | meas `irv` 7.48e-8 (limit 1e-3) |
| `library/RB168VAM-30` | Tolerance | pass | 32 | meas `irv` 7.94e-7 (limit 1e-3) |
| `library/RB168VAM-40` | Tolerance | pass | 32 | meas `irv` 1.43e-6 (limit 1e-3) |
| `library/RB168VAM-60` | Tolerance | pass | 32 | meas `irv` 4.95e-6 (limit 1e-3) |
| `library/RB168VAM150` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB168VYM-30` | Tolerance | pass | 33 | meas `irv` 1.19e-5 (limit 1e-3) |
| `library/RB205T-40NZ` | Tolerance | pass | 32 | meas `irv` 1.05e-7 (limit 1e-3) |
| `library/RB205T-60NZ` | Tolerance | pass | 32 | meas `ict` 1.28e-7 (limit 1e-3) |
| `library/RB205T-90NZ` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RB215T-40NZ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB215T-60NZ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB215T-90NZ` | Tolerance | pass | 32 | meas `ict` 9.74e-8 (limit 1e-3) |
| `library/RB218NS-30` | Tolerance | pass | 32 | meas `irv` 1.36e-5 (limit 1e-3) |
| `library/RB218NS-40` | Tolerance | pass | 32 | meas `irv` 5.97e-7 (limit 1e-3) |
| `library/RB218NS-60` | Tolerance | pass | 32 | meas `irv` 1.61e-5 (limit 1e-3) |
| `library/RB218NS100` | Tolerance | pass | 32 | meas `irv` 6.09e-6 (limit 1e-3) |
| `library/RB218NS150` | Tolerance | pass | 32 | meas `irv` 1.70e-5 (limit 1e-3) |
| `library/RB218T-60NZ` | Tolerance | pass | 32 | meas `irv` 1.55e-5 (limit 1e-3) |
| `library/RB218T100NZ` | Tolerance | pass | 32 | meas `irv` 5.00e-6 (limit 1e-3) |
| `library/RB218T150NZ` | Tolerance | pass | 32 | meas `irv` 5.20e-7 (limit 1e-3) |
| `library/RB225NS-40` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB225T-40NZ` | Tolerance | pass | 32 | meas `irv` 1.14e-7 (limit 1e-3) |
| `library/RB225T-60NZ` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB228NS-30` | Tolerance | pass | 32 | meas `irv` 4.90e-6 (limit 1e-3) |
| `library/RB228NS-40` | Tolerance | pass | 32 | meas `ict0` 1.35e-6 (limit 1e-3) |
| `library/RB228NS-60` | Tolerance | pass | 32 | meas `irv` 8.97e-6 (limit 1e-3) |
| `library/RB228NS100` | Tolerance | pass | 32 | meas `irv` 8.94e-7 (limit 1e-3) |
| `library/RB228NS150` | Tolerance | pass | 32 | meas `irv` 3.16e-6 (limit 1e-3) |
| `library/RB228T-60NZ` | Tolerance | pass | 32 | meas `irv` 9.45e-6 (limit 1e-3) |
| `library/RB228T100NZ` | Tolerance | pass | 32 | meas `irv` 2.19e-6 (limit 1e-3) |
| `library/RB228T150NZ` | Tolerance | pass | 32 | meas `irv` 1.31e-6 (limit 1e-3) |
| `library/RB238NS-30` | Tolerance | pass | 32 | meas `ict0` 3.56e-6 (limit 1e-3) |
| `library/RB238NS-40` | Tolerance | pass | 32 | meas `irv` 6.50e-7 (limit 1e-3) |
| `library/RB238NS-60` | Tolerance | pass | 32 | meas `irv` 5.30e-7 (limit 1e-3) |
| `library/RB238NS100` | Tolerance | pass | 32 | meas `irv` 1.14e-5 (limit 1e-3) |
| `library/RB238NS150` | Tolerance | pass | 33 | wave `I(Vct) nrms` 3.83e-3 (limit 5e-3) |
| `library/RB238T100NZ` | Tolerance | pass | 32 | meas `irv` 5.61e-6 (limit 1e-3) |
| `library/RB238T150NZ` | Tolerance | pass | 32 | meas `irv` 1.49e-6 (limit 1e-3) |
| `library/RB298NS100` | Tolerance | pass | 32 | meas `irv` 9.48e-6 (limit 1e-3) |
| `library/RB400D` | Tolerance | pass | 33 | meas `trr` 4.69e-5 (limit 1e-3) |
| `library/RB400VAM-50` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB411D` | Tolerance | pass | 33 | meas `trr` 6.39e-5 (limit 1e-3) |
| `library/RB411VAM-50` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB420D` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RB421D` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB425D` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB450F` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB450UM` | Tolerance | pass | 32 | meas `irv` 9.14e-8 (limit 1e-3) |
| `library/RB451UM` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB461F` | Tolerance | pass | 33 | meas `trr` 5.98e-5 (limit 1e-3) |
| `library/RB471E` | Tolerance | pass | 32 | op `V(f0)` 5.65e-8 (limit 1e-3) |
| `library/RB491D` | Tolerance | pass | 33 | meas `trr` 6.70e-5 (limit 1e-3) |
| `library/RB495D` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB496EA` | Tolerance | pass | 33 | meas `trr` 5.19e-5 (limit 1e-3) |
| `library/RB496KA` | Tolerance | pass | 33 | meas `trr` 4.23e-5 (limit 1e-3) |
| `library/RB500SM-30` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB500VM-40` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB501SM-30` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB501VM-40` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB510SM-30` | Tolerance | pass | 32 | meas `ict` 4.44e-7 (limit 1e-3) |
| `library/RB510SM-40` | Tolerance | pass | 32 | op `V(f0)` 5.63e-8 (limit 1e-3) |
| `library/RB510VM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB510VM-40` | Tolerance | pass | 32 | op `V(f0)` 5.65e-8 (limit 1e-3) |
| `library/RB511SM-30` | Tolerance | pass | 32 | meas `vf0` 5.63e-8 (limit 1e-3) |
| `library/RB511SM-40` | Tolerance | pass | 32 | meas `vf0` 5.61e-8 (limit 1e-3) |
| `library/RB511VM-30` | Tolerance | pass | 32 | op `V(f0)` 5.63e-8 (limit 1e-3) |
| `library/RB511VM-40` | Tolerance | pass | 32 | meas `vf0` 5.61e-8 (limit 1e-3) |
| `library/RB520CM-30` | Tolerance | pass | 32 | meas `irv` 6.76e-8 (limit 1e-3) |
| `library/RB520CM-40` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB520CM-60` | Tolerance | pass | 32 | op `V(f0)` 5.65e-8 (limit 1e-3) |
| `library/RB520HS-30` | Tolerance | pass | 32 | meas `irv` 7.20e-8 (limit 1e-3) |
| `library/RB520SM-30` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB520SM-40` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB520VM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB520VM-40` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB521CM-30` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RB521CM-40` | Tolerance | pass | 32 | meas `vf0` 5.63e-8 (limit 1e-3) |
| `library/RB521SM-30` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB521SM-40` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RB521SM-60` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB521VM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB521VM-40` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB522ES-30` | Tolerance | pass | 32 | meas `vf0` 5.61e-8 (limit 1e-3) |
| `library/RB522FS-30` | Tolerance | pass | 32 | meas `vf0` 5.53e-8 (limit 1e-3) |
| `library/RB530CM-30` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB530CM-40` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB530SM-30` | Tolerance | pass | 32 | meas `ict` 4.45e-7 (limit 1e-3) |
| `library/RB530SM-40` | Tolerance | pass | 32 | meas `irv` 7.33e-8 (limit 1e-3) |
| `library/RB530VM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB530VM-40` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB530XN` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB531CM-30` | Tolerance | pass | 32 | op `V(f0)` 5.62e-8 (limit 1e-3) |
| `library/RB531CM-40` | Tolerance | pass | 32 | meas `vf0` 5.60e-8 (limit 1e-3) |
| `library/RB531SM-30` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB531SM-40` | Tolerance | pass | 32 | meas `vf0` 5.64e-8 (limit 1e-3) |
| `library/RB531VM-30` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RB531VM-40` | Tolerance | pass | 32 | op `V(f0)` 5.63e-8 (limit 1e-3) |
| `library/RB531XN` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB532HS-30` | Tolerance | pass | 32 | meas `vf0` 5.64e-8 (limit 1e-3) |
| `library/RB540SM-40` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RB540VM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RB540VM-40` | Tolerance | pass | 32 | meas `irv` 1.19e-7 (limit 1e-3) |
| `library/RB541SM-40` | Tolerance | pass | 32 | meas `vf0` 5.64e-8 (limit 1e-3) |
| `library/RB541VM-30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB541VM-40` | Tolerance | pass | 32 | meas `vf0` 5.64e-8 (limit 1e-3) |
| `library/RB541XN` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB548W` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB548WM` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RB550EA` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB550VAM-30` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RB550VM-30` | Tolerance | pass | 33 | meas `trr` 7.55e-5 (limit 1e-3) |
| `library/RB550VM-40` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RB551VM-30` | Tolerance | pass | 33 | meas `trr` 7.87e-5 (limit 1e-3) |
| `library/RB551VM-40` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RB552EA` | Tolerance | pass | 33 | meas `trr` 7.72e-5 (limit 1e-3) |
| `library/RB557W` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB557WM` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB558WM` | Tolerance | pass | 32 | op `V(f0)` 5.66e-8 (limit 1e-3) |
| `library/RB560VM-40` | Tolerance | pass | 33 | meas `trr` 9.28e-5 (limit 1e-3) |
| `library/RB561VM-40` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RB578VAM100` | Tolerance | pass | 32 | meas `irv` 1.53e-5 (limit 1e-3) |
| `library/RB705D` | Tolerance | pass | 32 | meas `ict` 2.27e-7 (limit 1e-3) |
| `library/RB706D-40` | Tolerance | pass | 32 | meas `ict` 2.29e-7 (limit 1e-3) |
| `library/RB706F-40` | Tolerance | pass | 32 | meas `ict` 2.28e-7 (limit 1e-3) |
| `library/RB706W-40` | Tolerance | pass | 32 | meas `ict` 3.39e-7 (limit 1e-3) |
| `library/RB706WM-40` | Tolerance | pass | 32 | meas `ict` 3.64e-7 (limit 1e-3) |
| `library/RB715F` | Tolerance | pass | 32 | meas `ict` 2.25e-7 (limit 1e-3) |
| `library/RB715UM` | Tolerance | pass | 32 | meas `ict` 2.24e-7 (limit 1e-3) |
| `library/RB715W` | Tolerance | pass | 32 | meas `ict` 2.27e-7 (limit 1e-3) |
| `library/RB715WM` | Tolerance | pass | 32 | meas `ict` 2.44e-7 (limit 1e-3) |
| `library/RB717F` | Tolerance | pass | 32 | meas `ict` 2.26e-7 (limit 1e-3) |
| `library/RB731XN` | Tolerance | pass | 32 | meas `ict` 1.74e-7 (limit 1e-3) |
| `library/RB751CM-40` | Tolerance | pass | 32 | meas `ict` 3.65e-7 (limit 1e-3) |
| `library/RB751SM-40` | Tolerance | pass | 32 | meas `ict` 2.35e-7 (limit 1e-3) |
| `library/RB751VM-40` | Tolerance | pass | 32 | meas `ict` 4.16e-7 (limit 1e-3) |
| `library/RB876W` | Tolerance | pass | 32 | op `V(f0)` 5.59e-8 (limit 1e-3) |
| `library/RB886CM` | Tolerance | pass | 32 | meas `vf0` 5.52e-8 (limit 1e-3) |
| `library/RBE1KA20A` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBE1VAM20A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBE2EA20A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBE2VAM20A` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RBLQ10RSM10` | Tolerance | pass | 32 | meas `irv` 1.30e-6 (limit 1e-3) |
| `library/RBLQ20BGE10` | Tolerance | pass | 32 | meas `irv` 1.61e-7 (limit 1e-3) |
| `library/RBLQ2MM10` | Tolerance | pass | 32 | meas `ict` 1.29e-7 (limit 1e-3) |
| `library/RBLQ2VWM10` | Tolerance | pass | 32 | meas `irv` 2.16e-7 (limit 1e-3) |
| `library/RBLQ3LAM10` | Tolerance | pass | 32 | meas `irv` 5.30e-7 (limit 1e-3) |
| `library/RBQ10BGE10A` | Tolerance | pass | 32 | meas `ict` 1.03e-7 (limit 1e-3) |
| `library/RBQ10BGE45A` | Tolerance | pass | 32 | meas `irv` 1.15e-6 (limit 1e-3) |
| `library/RBQ10BGE65A` | Tolerance | pass | 32 | meas `irv` 3.48e-7 (limit 1e-3) |
| `library/RBQ10NS100A` | Tolerance | pass | 32 | meas `irv` 3.16e-7 (limit 1e-3) |
| `library/RBQ10NS45A` | Tolerance | pass | 32 | meas `irv` 1.24e-7 (limit 1e-3) |
| `library/RBQ10NS65A` | Tolerance | pass | 32 | meas `ict0` 8.01e-8 (limit 1e-3) |
| `library/RBQ10T45ANZ` | Tolerance | pass | 32 | meas `ict0` 1.28e-7 (limit 1e-3) |
| `library/RBQ10T65ANZ` | Tolerance | pass | 32 | meas `ict` 1.13e-7 (limit 1e-3) |
| `library/RBQ15BGE10A` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBQ15BGE45A` | Tolerance | pass | 32 | meas `irv` 2.54e-7 (limit 1e-3) |
| `library/RBQ15BGE65A` | Tolerance | pass | 32 | meas `irv` 4.96e-7 (limit 1e-3) |
| `library/RBQ20BGE45A` | Tolerance | pass | 32 | meas `irv` 2.73e-7 (limit 1e-3) |
| `library/RBQ20BGE65A` | Tolerance | pass | 32 | meas `irv` 3.66e-7 (limit 1e-3) |
| `library/RBQ20BM100A` | Tolerance | pass | 32 | meas `irv` 6.98e-8 (limit 1e-3) |
| `library/RBQ20NS100A` | Tolerance | pass | 32 | meas `irv` 6.43e-8 (limit 1e-3) |
| `library/RBQ20NS45A` | Tolerance | pass | 32 | meas `irv` 1.41e-7 (limit 1e-3) |
| `library/RBQ20NS65A` | Tolerance | pass | 32 | meas `irv` 6.15e-7 (limit 1e-3) |
| `library/RBQ20T45ANZ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBQ20T65ANZ` | Tolerance | pass | 32 | op `V(f0)` 5.65e-8 (limit 1e-3) |
| `library/RBQ30NS100A` | Tolerance | pass | 32 | meas `irv` 1.87e-7 (limit 1e-3) |
| `library/RBQ30NS45A` | Tolerance | pass | 32 | meas `irv` 1.49e-6 (limit 1e-3) |
| `library/RBQ30NS45B` | Tolerance | pass | 32 | meas `irv` 1.20e-7 (limit 1e-3) |
| `library/RBQ30NS65A` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RBQ30T45ANZ` | Tolerance | pass | 33 | wave `I(Vct) nrms` 2.99e-3 (limit 5e-3) |
| `library/RBQ30T65ANZ` | Tolerance | pass | 32 | meas `irv` 1.55e-7 (limit 1e-3) |
| `library/RBQ30TB45BNZ` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR10BGE30A` | Tolerance | pass | 32 | meas `irv` 2.11e-7 (limit 1e-3) |
| `library/RBR10BGE40A` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RBR10BGE60A` | Tolerance | pass | 32 | meas `irv` 9.48e-8 (limit 1e-3) |
| `library/RBR10NS30A` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBR10NS40A` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBR10NS60A` | Tolerance | pass | 32 | meas `ict` 1.23e-7 (limit 1e-3) |
| `library/RBR10T30ANZ` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR10T40ANZ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBR10T60ANZ` | Tolerance | pass | 32 | meas `ict` 1.21e-7 (limit 1e-3) |
| `library/RBR15BGE30A` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBR15BGE40A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR15BGE60A` | Tolerance | pass | 32 | meas `irv` 2.94e-7 (limit 1e-3) |
| `library/RBR1LAM30A` | Tolerance | pass | 32 | meas `irv` 2.58e-7 (limit 1e-3) |
| `library/RBR1LAM40A` | Tolerance | pass | 32 | meas `ict` 1.09e-7 (limit 1e-3) |
| `library/RBR1LAM60A` | Tolerance | pass | 32 | meas `irv` 1.14e-7 (limit 1e-3) |
| `library/RBR1MM30A` | Tolerance | pass | 33 | meas `trr` 3.78e-5 (limit 1e-3) |
| `library/RBR1MM40A` | Tolerance | pass | 32 | meas `irv` 2.00e-7 (limit 1e-3) |
| `library/RBR1MM60A` | Tolerance | pass | 32 | meas `ict` 1.23e-7 (limit 1e-3) |
| `library/RBR1VWM30A` | Tolerance | pass | 32 | meas `irv` 1.66e-7 (limit 1e-3) |
| `library/RBR1VWM40A` | Tolerance | pass | 32 | meas `irv` 2.10e-7 (limit 1e-3) |
| `library/RBR1VWM60A` | Tolerance | pass | 32 | meas `ict` 1.22e-7 (limit 1e-3) |
| `library/RBR20BGE30A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR20BGE40A` | Tolerance | pass | 32 | meas `irv` 6.31e-8 (limit 1e-3) |
| `library/RBR20BGE60A` | Tolerance | pass | 32 | meas `ict` 1.21e-7 (limit 1e-3) |
| `library/RBR20NS30A` | Tolerance | pass | 32 | meas `irv` 1.45e-7 (limit 1e-3) |
| `library/RBR20NS40A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR20NS60A` | Tolerance | pass | 32 | meas `ict` 1.20e-7 (limit 1e-3) |
| `library/RBR20T30ANZ` | Tolerance | pass | 32 | meas `irv` 1.02e-7 (limit 1e-3) |
| `library/RBR20T40ANZ` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RBR20T60ANZ` | Tolerance | pass | 32 | op `V(f0)` 5.65e-8 (limit 1e-3) |
| `library/RBR2LAM30A` | Tolerance | pass | 32 | meas `irv` 2.31e-7 (limit 1e-3) |
| `library/RBR2LAM40A` | Tolerance | pass | 32 | meas `ict` 1.04e-7 (limit 1e-3) |
| `library/RBR2LAM60A` | Tolerance | pass | 32 | meas `vf0` 5.66e-8 (limit 1e-3) |
| `library/RBR2LAM60B` | Tolerance | pass | 32 | meas `irv` 1.89e-7 (limit 1e-3) |
| `library/RBR2MM30A` | Tolerance | pass | 32 | meas `irv` 2.48e-7 (limit 1e-3) |
| `library/RBR2MM30B` | Tolerance | pass | 33 | meas `trr` 2.45e-5 (limit 1e-3) |
| `library/RBR2MM40A` | Tolerance | pass | 33 | meas `trr` 4.84e-5 (limit 1e-3) |
| `library/RBR2MM40B` | Tolerance | pass | 32 | meas `vf0` 5.67e-8 (limit 1e-3) |
| `library/RBR2MM40C` | Tolerance | pass | 32 | meas `irv` 9.63e-8 (limit 1e-3) |
| `library/RBR2MM60A` | Tolerance | pass | 32 | meas `ict` 1.18e-7 (limit 1e-3) |
| `library/RBR2MM60B` | Tolerance | pass | 33 | meas `trr` 4.18e-5 (limit 1e-3) |
| `library/RBR2MM60C` | Tolerance | pass | 32 | meas `ict` 1.19e-7 (limit 1e-3) |
| `library/RBR2VWM30A` | Tolerance | pass | 32 | meas `irv` 2.66e-7 (limit 1e-3) |
| `library/RBR2VWM40A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR2VWM60A` | Tolerance | pass | 32 | meas `ict` 1.20e-7 (limit 1e-3) |
| `library/RBR30NS30A` | Tolerance | pass | 32 | meas `irv` 9.50e-8 (limit 1e-3) |
| `library/RBR30NS40A` | Tolerance | pass | 32 | meas `irv` 9.73e-8 (limit 1e-3) |
| `library/RBR30NS60A` | Tolerance | pass | 32 | meas `ict` 1.24e-7 (limit 1e-3) |
| `library/RBR30T30ANZ` | Tolerance | pass | 32 | meas `irv` 6.54e-8 (limit 1e-3) |
| `library/RBR30T40ANZ` | Tolerance | pass | 32 | meas `irv` 9.01e-8 (limit 1e-3) |
| `library/RBR30T60ANZ` | Tolerance | pass | 32 | meas `ict` 1.24e-7 (limit 1e-3) |
| `library/RBR3LAM30A` | Tolerance | pass | 32 | meas `irv` 1.16e-7 (limit 1e-3) |
| `library/RBR3LAM30B` | Tolerance | pass | 32 | meas `irv` 1.66e-7 (limit 1e-3) |
| `library/RBR3LAM40A` | Tolerance | pass | 32 | meas `irv` 1.95e-7 (limit 1e-3) |
| `library/RBR3LAM40B` | Tolerance | pass | 32 | meas `irv` 6.28e-8 (limit 1e-3) |
| `library/RBR3LAM40C` | Tolerance | pass | 32 | meas `irv` 1.74e-7 (limit 1e-3) |
| `library/RBR3LAM60A` | Tolerance | pass | 32 | meas `irv` 6.94e-8 (limit 1e-3) |
| `library/RBR3LAM60B` | Tolerance | pass | 32 | meas `ict` 1.20e-7 (limit 1e-3) |
| `library/RBR3MM30A` | Tolerance | pass | 33 | meas `trr` 4.10e-5 (limit 1e-3) |
| `library/RBR3MM40A` | Tolerance | pass | 33 | meas `trr` 2.73e-5 (limit 1e-3) |
| `library/RBR3MM40B` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RBR3MM60A` | Tolerance | pass | 32 | meas `ict` 1.19e-7 (limit 1e-3) |
| `library/RBR3MM60B` | Tolerance | pass | 32 | meas `ict` 1.22e-7 (limit 1e-3) |
| `library/RBR40NS30A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR40NS40A` | Tolerance | pass | 32 | meas `irv` 1.24e-7 (limit 1e-3) |
| `library/RBR40NS60A` | Tolerance | pass | 32 | meas `irv` 1.68e-7 (limit 1e-3) |
| `library/RBR5LAM30A` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RBR5LAM30B` | Tolerance | pass | 32 | meas `irv` 2.72e-7 (limit 1e-3) |
| `library/RBR5LAM40A` | Tolerance | pass | 32 | meas `irv` 1.21e-7 (limit 1e-3) |
| `library/RBR5LAM60A` | Tolerance | pass | 32 | meas `irv` 1.60e-7 (limit 1e-3) |
| `library/RBS1LAM40A` | Tolerance | pass | 32 | meas `ict` 6.70e-8 (limit 1e-3) |
| `library/RBS1MM40A` | Tolerance | pass | 33 | meas `trr` 5.05e-5 (limit 1e-3) |
| `library/RBS2LAM40A` | Tolerance | pass | 32 | meas `ict` 7.07e-8 (limit 1e-3) |
| `library/RBS2LAM40B` | Tolerance | pass | 32 | meas `ict` 6.86e-8 (limit 1e-3) |
| `library/RBS2LAM40C` | Tolerance | pass | 32 | op `V(kb)` 4.52e-7 (limit 1e-3) |
| `library/RBS2MM40A` | Tolerance | pass | 33 | meas `trr` 5.39e-5 (limit 1e-3) |
| `library/RBS2MM40B` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RBS2MM40C` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RBS3LAM40A` | Tolerance | pass | 32 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RBS3LAM40B` | Tolerance | pass | 33 | meas `trr` 4.40e-5 (limit 1e-3) |
| `library/RBS3LAM40C` | Tolerance | pass | 33 | meas `trr` 4.39e-5 (limit 1e-3) |
| `library/RBS3MM40A` | Tolerance | pass | 33 | meas `trr` 5.43e-5 (limit 1e-3) |
| `library/RBS3MM40B` | Tolerance | pass | 33 | meas `trr` 4.23e-5 (limit 1e-3) |
| `library/RBS5LAM40A` | Tolerance | pass | 33 | meas `trr` 4.54e-5 (limit 1e-3) |
| `library/REF3025` | Tolerance | pass | 11 | wave `V(outa) max` 5.00e-5 (limit 5e-2) |
| `library/RF04UA2D` | Tolerance | pass | 32 | meas `trr` 1.66e-4 (limit 1e-3) |
| `library/RF05VAM1S` | Tolerance | pass | 32 | meas `trr` 1.11e-4 (limit 1e-3) |
| `library/RF05VAM2S` | Tolerance | pass | 32 | meas `trr` 7.14e-5 (limit 1e-3) |
| `library/RF071MM2S` | Tolerance | pass | 32 | meas `trr` 2.27e-4 (limit 1e-3) |
| `library/RF081LAM2S` | Tolerance | pass | 32 | meas `trr` 1.56e-4 (limit 1e-3) |
| `library/RF081MM2S` | Tolerance | pass | 32 | meas `trr` 1.40e-4 (limit 1e-3) |
| `library/RF1001NS2D` | Tolerance | pass | 32 | meas `trr` 1.33e-4 (limit 1e-3) |
| `library/RF1005TF6S` | Tolerance | pass | 32 | meas `trr` 1.72e-4 (limit 1e-3) |
| `library/RF101LAM2S` | Tolerance | pass | 32 | meas `trr` 1.02e-4 (limit 1e-3) |
| `library/RF101LAM4S` | Tolerance | pass | 32 | meas `trr` 1.14e-4 (limit 1e-3) |
| `library/RF1501TF3S` | Tolerance | pass | 32 | meas `trr` 1.78e-4 (limit 1e-3) |
| `library/RF1601NS2D` | Tolerance | pass | 32 | meas `trr` 1.30e-4 (limit 1e-3) |
| `library/RF2001NS2D` | Tolerance | pass | 32 | meas `trr` 1.05e-4 (limit 1e-3) |
| `library/RF2001NS3D` | Tolerance | pass | 32 | meas `trr` 1.30e-4 (limit 1e-3) |
| `library/RF201LAM2S` | Tolerance | pass | 32 | meas `trr` 8.93e-5 (limit 1e-3) |
| `library/RF201LAM4S` | Tolerance | pass | 32 | meas `trr` 9.26e-5 (limit 1e-3) |
| `library/RF302LAM2S` | Tolerance | pass | 32 | meas `trr` 1.33e-4 (limit 1e-3) |
| `library/RF305BGE6S` | Tolerance | pass | 32 | meas `trr` 1.57e-4 (limit 1e-3) |
| `library/RF305BM6S` | Tolerance | pass | 32 | meas `trr` 5.51e-5 (limit 1e-3) |
| `library/RF501BGE2S` | Tolerance | pass | 32 | meas `trr` 1.39e-4 (limit 1e-3) |
| `library/RF501BM2S` | Tolerance | pass | 32 | meas `trr` 1.76e-4 (limit 1e-3) |
| `library/RF505BGE6S` | Tolerance | pass | 32 | meas `trr` 4.70e-5 (limit 1e-3) |
| `library/RF505BM6S` | Tolerance | pass | 32 | meas `trr` 1.24e-4 (limit 1e-3) |
| `library/RF505TF6S` | Tolerance | pass | 32 | meas `trr` 1.39e-4 (limit 1e-3) |
| `library/RF601BGE2D` | Tolerance | pass | 32 | meas `trr` 2.44e-5 (limit 1e-3) |
| `library/RF601BM2D` | Tolerance | pass | 32 | meas `trr` 1.12e-4 (limit 1e-3) |
| `library/RFC02MM2S` | Tolerance | pass | 32 | meas `trr` 2.86e-4 (limit 1e-3) |
| `library/RFL30TZ6S` | Tolerance | pass | 32 | meas `trr` 1.08e-4 (limit 1e-3) |
| `library/RFL60TZ6S` | Tolerance | pass | 32 | meas `trr` 9.90e-5 (limit 1e-3) |
| `library/RFN10BGE3S` | Tolerance | pass | 32 | meas `trr` 8.32e-5 (limit 1e-3) |
| `library/RFN10BGE6S` | Tolerance | pass | 32 | meas `trr` 1.71e-4 (limit 1e-3) |
| `library/RFN10BM3S` | Tolerance | pass | 32 | meas `trr` 1.03e-4 (limit 1e-3) |
| `library/RFN10BM6S` | Tolerance | pass | 32 | meas `trr` 2.48e-4 (limit 1e-3) |
| `library/RFN10NS3S` | Tolerance | pass | 32 | meas `trr` 2.13e-4 (limit 1e-3) |
| `library/RFN10NS4S` | Tolerance | pass | 32 | meas `trr` 1.64e-4 (limit 1e-3) |
| `library/RFN10NS6S` | Tolerance | pass | 32 | meas `trr` 2.04e-4 (limit 1e-3) |
| `library/RFN10NS8D` | Tolerance | pass | 32 | meas `trr` 8.24e-5 (limit 1e-3) |
| `library/RFN10TF6S` | Tolerance | pass | 32 | meas `trr` 1.08e-4 (limit 1e-3) |
| `library/RFN1LAM6S` | Tolerance | pass | 32 | meas `trr` 2.89e-4 (limit 1e-3) |
| `library/RFN1LAM7S` | Tolerance | pass | 32 | meas `trr` 7.09e-5 (limit 1e-3) |
| `library/RFN20NS3S` | Tolerance | pass | 32 | meas `trr` 8.52e-5 (limit 1e-3) |
| `library/RFN20NS4S` | Tolerance | pass | 32 | meas `trr` 1.78e-4 (limit 1e-3) |
| `library/RFN20NS6S` | Tolerance | pass | 32 | meas `trr` 1.16e-4 (limit 1e-3) |
| `library/RFN20TF6S` | Tolerance | pass | 32 | meas `trr` 1.19e-4 (limit 1e-3) |
| `library/RFN20TJ6S` | Tolerance | pass | 32 | meas `trr` 2.49e-4 (limit 1e-3) |
| `library/RFN2LAM6S` | Tolerance | pass | 32 | meas `trr` 7.36e-5 (limit 1e-3) |
| `library/RFN3BGE2S` | Tolerance | pass | 32 | meas `trr` 7.62e-5 (limit 1e-3) |
| `library/RFN3BGE6S` | Tolerance | pass | 32 | meas `trr` 9.85e-5 (limit 1e-3) |
| `library/RFN3BM2S` | Tolerance | pass | 32 | meas `trr` 9.54e-5 (limit 1e-3) |
| `library/RFN3BM6S` | Tolerance | pass | 32 | meas `trr` 7.30e-5 (limit 1e-3) |
| `library/RFN5BGE2S` | Tolerance | pass | 32 | meas `trr` 1.11e-4 (limit 1e-3) |
| `library/RFN5BGE3S` | Tolerance | pass | 32 | meas `trr` 7.23e-5 (limit 1e-3) |
| `library/RFN5BGE6S` | Tolerance | pass | 32 | meas `trr` 5.96e-5 (limit 1e-3) |
| `library/RFN5BM2S` | Tolerance | pass | 32 | meas `trr` 1.10e-4 (limit 1e-3) |
| `library/RFN5BM3S` | Tolerance | pass | 32 | meas `trr` 7.96e-5 (limit 1e-3) |
| `library/RFN5BM6S` | Tolerance | pass | 32 | meas `trr` 1.49e-4 (limit 1e-3) |
| `library/RFN5TF8S` | Tolerance | pass | 32 | meas `trr` 4.27e-5 (limit 1e-3) |
| `library/RFN6BGE2D` | Tolerance | pass | 32 | meas `trr` 1.24e-4 (limit 1e-3) |
| `library/RFN6BM2D` | Tolerance | pass | 32 | meas `trr` 9.73e-5 (limit 1e-3) |
| `library/RFNL10TJ6S` | Tolerance | pass | 32 | meas `trr` 1.03e-4 (limit 1e-3) |
| `library/RFNL15TJ6S` | Tolerance | pass | 32 | meas `trr` 7.25e-5 (limit 1e-3) |
| `library/RFNL20TJ6S` | Tolerance | pass | 32 | meas `irv` 1.03e-5 (limit 1e-3) |
| `library/RFNL5BGE6S` | Tolerance | pass | 32 | meas `trr` 1.15e-4 (limit 1e-3) |
| `library/RFS30TZ6S` | Tolerance | pass | 32 | meas `trr` 2.40e-4 (limit 1e-3) |
| `library/RFS60TZ6S` | Tolerance | pass | 32 | wave `I(Vct) nrms` 2.83e-3 (limit 5e-3) |
| `library/RFU01SM4S` | Tolerance | pass | 32 | meas `trr` 3.48e-4 (limit 1e-3) |
| `library/RFUH10NS4S` | Tolerance | pass | 32 | meas `trr` 1.30e-4 (limit 1e-3) |
| `library/RFUH10NS6S` | Tolerance | pass | 32 | meas `trr` 9.57e-5 (limit 1e-3) |
| `library/RFUH10TF6S` | Tolerance | pass | 32 | meas `trr` 1.03e-4 (limit 1e-3) |
| `library/RFUH20NS3S` | Tolerance | pass | 32 | meas `trr` 1.09e-4 (limit 1e-3) |
| `library/RFUH20NS4S` | Tolerance | pass | 32 | meas `trr` 1.23e-4 (limit 1e-3) |
| `library/RFUH20NS6S` | Tolerance | pass | 32 | meas `trr` 9.03e-5 (limit 1e-3) |
| `library/RFUH20TF6S` | Tolerance | pass | 32 | wave `I(Vct) nrms` 4.24e-3 (limit 5e-3) |
| `library/RFUH20TJ6S` | Tolerance | pass | 32 | meas `trr` 1.54e-4 (limit 1e-3) |
| `library/RFUH25NS3S` | Tolerance | pass | 32 | meas `trr` 9.39e-5 (limit 1e-3) |
| `library/RHK003N06` | Tolerance | pass | 46 | meas `tq` 5.03e-5 (limit 1e-3) |
| `library/RHK005N03` | Tolerance | pass | 46 | op `V(sd)` 4.26e-8 (limit 1e-3) |
| `library/RHP020N06` | Tolerance | pass | 51 | meas `tq` 7.81e-6 (limit 1e-3) |
| `library/RHP030N03` | Tolerance | pass | 46 | meas `tq` 1.27e-5 (limit 1e-3) |
| `library/RHU003N03` | Tolerance | pass | 46 | op `V(sd)` 4.26e-8 (limit 1e-3) |
| `library/RJK005N03` | Tolerance | pass | 51 | meas `tq` 1.45e-5 (limit 1e-3) |
| `library/RJK0301DPB` | Tolerance | pass | 46 | meas `tq` 5.65e-7 (limit 1e-3) |
| `library/RJK0305DPB` | Tolerance | pass | 46 | meas `tq` 5.36e-7 (limit 1e-3) |
| `library/RJK0451DPB` | Tolerance | pass | 46 | wave `V(gq) max` 1.31e-5 (limit 5e-2) |
| `library/RJK0651DPB` | Tolerance | pass | 46 | meas `tq` 2.05e-6 (limit 1e-3) |
| `library/RJK1051DPB` | Tolerance | pass | 46 | meas `tq` 4.51e-6 (limit 1e-3) |
| `library/RJP020N06` | Tolerance | pass | 51 | meas `idr` 7.49e-6 (limit 1e-3) |
| `library/RK7002A` | Tolerance | pass | 46 | meas `igr` 5.08e-4 (limit 1e-3) |
| `library/RN142SM` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RN731V` | Tolerance | pass | 31 | meas `irv` 5.30e-7 (limit 1e-3) |
| `library/RN739F` | Tolerance | pass | 31 | meas `irv` 6.51e-7 (limit 1e-3) |
| `library/RN779D` | Tolerance | pass | 31 | meas `irv` 9.15e-7 (limit 1e-3) |
| `library/RN779F` | Tolerance | pass | 31 | meas `irv` 1.13e-6 (limit 1e-3) |
| `library/RQ1A070ZP` | Tolerance | pass | 51 | meas `tq` 6.04e-7 (limit 1e-3) |
| `library/RQ1C075UN` | Tolerance | pass | 56 | meas `tq` 8.16e-7 (limit 1e-3) |
| `library/RQ1E050RP` | Tolerance | pass | 46 | meas `tq` 4.17e-7 (limit 1e-3) |
| `library/RQ1E070RP` | Tolerance | pass | 46 | meas `tq` 2.02e-7 (limit 1e-3) |
| `library/RR1LAM4S` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RR1LAM6S` | Tolerance | pass | 31 | meas `irv` 2.61e-4 (limit 1e-3) |
| `library/RR1VWM4S` | Tolerance | pass | 31 | meas `irv` 6.35e-5 (limit 1e-3) |
| `library/RR1VWM6S` | Tolerance | pass | 31 | meas `irv` 7.12e-5 (limit 1e-3) |
| `library/RR264MM-400` | Tolerance | pass | 31 | meas `irv` 5.20e-5 (limit 1e-3) |
| `library/RR268MM-600` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RR274EA-400` | Tolerance | pass | 32 | meas `trr` 7.95e-5 (limit 1e-3) |
| `library/RR2LAM4S` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RR2LAM6S` | Tolerance | pass | 31 | meas `irv` 1.27e-4 (limit 1e-3) |
| `library/RR601BM4S` | Tolerance | pass | 31 | meas `irv` 1.99e-4 (limit 1e-3) |
| `library/RRD20TJ10S` | KnownDiff | known-diff | 31 | meas `irv` 2.42e-2 (limit 1e-3) |
| `library/RRE02VSM4S` | Tolerance | pass | 31 | meas `irv` 3.98e-5 (limit 1e-3) |
| `library/RRE02VSM6S` | Tolerance | pass | 31 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RRE04EA4D` | Tolerance | pass | 31 | meas `irv` 1.43e-5 (limit 1e-3) |
| `library/RRE07VSM4S` | Tolerance | pass | 31 | meas `irv` 9.52e-5 (limit 1e-3) |
| `library/RRE07VSM6S` | Tolerance | pass | 31 | op `V(f0)` 5.67e-8 (limit 1e-3) |
| `library/RRL035P03` | Tolerance | pass | 46 | meas `tq` 2.73e-7 (limit 1e-3) |
| `library/RRQ030P03` | Tolerance | pass | 46 | meas `tq` 2.82e-6 (limit 1e-3) |
| `library/RRQ045P03` | Tolerance | pass | 46 | meas `tq` 5.47e-7 (limit 1e-3) |
| `library/RRR030P03` | Tolerance | pass | 46 | meas `tq` 4.25e-7 (limit 1e-3) |
| `library/RRR040P03` | Tolerance | pass | 46 | meas `tq` 4.00e-7 (limit 1e-3) |
| `library/RRS040P03` | Tolerance | pass | 46 | meas `tq` 4.43e-7 (limit 1e-3) |
| `library/RRS050P03` | Tolerance | pass | 46 | meas `tq` 4.74e-7 (limit 1e-3) |
| `library/RRS075P03` | Tolerance | pass | 46 | meas `tq` 5.72e-7 (limit 1e-3) |
| `library/RRS090P03` | Tolerance | pass | 46 | meas `tq` 4.78e-7 (limit 1e-3) |
| `library/RRS100P03` | Tolerance | pass | 46 | meas `tq` 6.21e-7 (limit 1e-3) |
| `library/RRS140P03` | Tolerance | pass | 46 | meas `tq` 2.55e-7 (limit 1e-3) |
| `library/RRU1LAM4S` | Tolerance | pass | 31 | meas `irv` 1.86e-6 (limit 1e-3) |
| `library/RSF015N06` | Tolerance | pass | 51 | meas `tq` 6.99e-6 (limit 1e-3) |
| `library/RSJ250P10` | Tolerance | pass | 46 | meas `tq` 1.47e-6 (limit 1e-3) |
| `library/RSJ400N06` | Tolerance | pass | 51 | meas `tq` 5.19e-6 (limit 1e-3) |
| `library/RSJ400N10` | Tolerance | pass | 46 | meas `tq` 1.37e-5 (limit 1e-3) |
| `library/RSJ451N04` | Tolerance | pass | 46 | meas `tq` 6.74e-7 (limit 1e-3) |
| `library/RSJ550N10` | Tolerance | pass | 46 | meas `tq` 1.09e-5 (limit 1e-3) |
| `library/RSJ650N10` | Tolerance | pass | 46 | meas `tq` 1.10e-5 (limit 1e-3) |
| `library/RSL020P03` | Tolerance | pass | 46 | meas `tq` 4.08e-7 (limit 1e-3) |
| `library/RSQ015N06` | Tolerance | pass | 51 | meas `tq` 6.81e-6 (limit 1e-3) |
| `library/RSQ015P10` | Tolerance | pass | 46 | meas `tq` 1.02e-4 (limit 1e-3) |
| `library/RSQ020N03` | Tolerance | pass | 51 | meas `tq` 1.08e-6 (limit 1e-3) |
| `library/RSQ025P03` | Tolerance | pass | 46 | meas `tq` 6.93e-7 (limit 1e-3) |
| `library/RSQ035N03` | Tolerance | pass | 51 | meas `tq` 1.70e-6 (limit 1e-3) |
| `library/RSQ035N06` | Tolerance | pass | 51 | meas `tq` 2.58e-6 (limit 1e-3) |
| `library/RSQ035P03` | Tolerance | pass | 46 | meas `tq` 2.20e-7 (limit 1e-3) |
| `library/RSQ045N03` | Tolerance | pass | 51 | meas `tq` 4.10e-7 (limit 1e-3) |
| `library/RSR010N10` | Tolerance | pass | 51 | meas `tq` 6.17e-6 (limit 1e-3) |
| `library/RSR015P06` | Tolerance | pass | 46 | meas `tq` 2.27e-5 (limit 1e-3) |
| `library/RSR020N06` | Tolerance | pass | 51 | meas `tq` 2.69e-6 (limit 1e-3) |
| `library/RSR020P05` | Tolerance | pass | 46 | meas `tq` 1.32e-6 (limit 1e-3) |
| `library/RSR025N03` | Tolerance | pass | 51 | meas `tq` 7.00e-7 (limit 1e-3) |
| `library/RSR025N05` | Tolerance | pass | 51 | meas `tq` 2.48e-6 (limit 1e-3) |
| `library/RSR025P03` | Tolerance | pass | 46 | meas `tq` 4.42e-7 (limit 1e-3) |
| `library/RSR030N06` | Tolerance | pass | 51 | meas `tq` 6.48e-6 (limit 1e-3) |
| `library/RSS060P05` | Tolerance | pass | 46 | meas `tq` 1.07e-6 (limit 1e-3) |
| `library/RSS065N06` | Tolerance | pass | 51 | meas `tq` 1.74e-6 (limit 1e-3) |
| `library/RSS070N05` | Tolerance | pass | 51 | meas `tq` 8.62e-7 (limit 1e-3) |
| `library/RSS070P05` | Tolerance | pass | 46 | meas `tq` 9.39e-7 (limit 1e-3) |
| `library/RSS085N05` | Tolerance | pass | 51 | meas `tq` 1.09e-6 (limit 1e-3) |
| `library/RSS090N03` | Tolerance | pass | 51 | meas `tq` 5.25e-7 (limit 1e-3) |
| `library/RSS095N05` | Tolerance | pass | 51 | meas `tq` 6.08e-7 (limit 1e-3) |
| `library/RSS100N03` | Tolerance | pass | 51 | meas `tq` 3.74e-7 (limit 1e-3) |
| `library/RSS130N03` | Tolerance | pass | 51 | meas `tq` 5.17e-7 (limit 1e-3) |
| `library/RSX051VAM30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RSX071VAM30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RSX071VYM-30` | Tolerance | pass | 32 | meas `vf0` 5.65e-8 (limit 1e-3) |
| `library/RSX101MM-30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RSX101VAM30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RSX201LAM30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RSX201VAM30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RSX205LAM30` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RSX301LAM30` | Tolerance | pass | 32 | meas `vf0` 5.68e-8 (limit 1e-3) |
| `library/RSX501LAM20` | Tolerance | pass | 32 | op `V(f0)` 5.68e-8 (limit 1e-3) |
| `library/RTF025N03` | Tolerance | pass | 51 | meas `tq` 1.40e-6 (limit 1e-3) |
| `library/RTL035N03` | Tolerance | pass | 51 | meas `tq` 1.23e-6 (limit 1e-3) |
| `library/RTQ025P02` | Tolerance | pass | 46 | meas `tq` 5.68e-7 (limit 1e-3) |
| `library/RTQ035N03` | Tolerance | pass | 51 | meas `tq` 1.14e-6 (limit 1e-3) |
| `library/RTR020N05` | Tolerance | pass | 51 | meas `tq` 2.58e-6 (limit 1e-3) |
| `library/RTR025N03` | Tolerance | pass | 51 | meas `tq` 1.29e-6 (limit 1e-3) |
| `library/RTR025P02` | Tolerance | pass | 46 | meas `tq` 9.21e-7 (limit 1e-3) |
| `library/RTR030P02` | Tolerance | pass | 46 | meas `tq` 1.37e-6 (limit 1e-3) |
| `library/RTR040N03` | Tolerance | pass | 51 | meas `tq` 1.09e-6 (limit 1e-3) |
| `library/RUC002N05` | Tolerance | pass | 56 | meas `vsd` 4.17e-8 (limit 1e-3) |
| `library/RUF025N02` | Tolerance | pass | 56 | meas `tq` 1.95e-6 (limit 1e-3) |
| `library/RUQ050N02` | Tolerance | pass | 56 | meas `tq` 1.44e-6 (limit 1e-3) |
| `library/RUR040N02` | Tolerance | pass | 56 | meas `tq` 1.24e-6 (limit 1e-3) |
| `library/RVQ040N05` | Tolerance | pass | 51 | meas `tq` 9.61e-7 (limit 1e-3) |
| `library/S14K275` | Tolerance | pass | 11 | wave `V(a) max` 1.53e-4 (limit 5e-2) |
| `library/SI3443DV` | Tolerance | pass | 46 | meas `tq` 2.65e-7 (limit 1e-3) |
| `library/SI3445DV` | Tolerance | pass | 46 | meas `tq` 5.15e-7 (limit 1e-3) |
| `library/SI4174DY` | Tolerance | pass | 46 | meas `tq` 2.29e-6 (limit 1e-3) |
| `library/SI4467DY` | Tolerance | pass | 46 | meas `tq` 1.91e-6 (limit 1e-3) |
| `library/SI7454DP` | Tolerance | pass | 46 | wave `V(gq) max` 7.47e-5 (limit 5e-2) |
| `library/SI7658ADP` | Tolerance | pass | 46 | meas `tq` 2.00e-6 (limit 1e-3) |
| `library/SIJA72ADP` | Tolerance | pass | 46 | meas `tq` 1.35e-4 (limit 1e-3) |
| `library/SMBJ12A` | Tolerance | pass | 15 | wave `V(br) max` 8.96e-6 (limit 5e-2) |
| `library/SMBJ15A` | Tolerance | pass | 15 | wave `V(br) max` 6.70e-6 (limit 5e-2) |
| `library/SMBJ24A` | Tolerance | pass | 15 | wave `V(br) max` 1.94e-6 (limit 5e-2) |
| `library/SMBJ33A` | Tolerance | pass | 15 | wave `V(br) max` 7.16e-7 (limit 5e-2) |
| `library/SMBJ5.0A` | Tolerance | pass | 15 | wave `V(br) max` 7.70e-8 (limit 5e-2) |
| `library/SMBJ58A` | Tolerance | pass | 15 | wave `V(br) max` 5.81e-8 (limit 5e-2) |
| `library/SMCJ33A` | Tolerance | pass | 15 | wave `V(br) max` 9.20e-6 (limit 5e-2) |
| `library/SOLAR_36C_100W` | Tolerance | pass | 21 | meas `pmax` 5.85e-8 (limit 1e-3) |
| `library/SP8J5` | Tolerance | pass | 46 | meas `vsd` 4.26e-8 (limit 1e-3) |
| `library/SP8J66` | Tolerance | pass | 46 | meas `tq` 6.54e-7 (limit 1e-3) |
| `library/SP8K1` | Tolerance | pass | 51 | meas `tq` 6.58e-7 (limit 1e-3) |
| `library/SP8K2` | Tolerance | pass | 51 | meas `tq` 5.81e-7 (limit 1e-3) |
| `library/SP8K22` | Tolerance | pass | 51 | meas `tq` 9.65e-7 (limit 1e-3) |
| `library/SP8K24` | Tolerance | pass | 51 | meas `tq` 1.01e-6 (limit 1e-3) |
| `library/SP8K31` | Tolerance | pass | 51 | meas `tq` 2.66e-6 (limit 1e-3) |
| `library/SP8K32` | Tolerance | pass | 51 | meas `tq` 3.00e-6 (limit 1e-3) |
| `library/SP8K33` | Tolerance | pass | 51 | meas `tq` 1.59e-6 (limit 1e-3) |
| `library/SP8K5` | Tolerance | pass | 51 | meas `tq` 5.33e-7 (limit 1e-3) |
| `library/SP8K52` | Tolerance | pass | 51 | meas `tq` 2.89e-6 (limit 1e-3) |
| `library/SP8M10_N` | Tolerance | pass | 51 | meas `tq` 6.70e-7 (limit 1e-3) |
| `library/SP8M10_P` | Tolerance | pass | 46 | meas `tq` 3.16e-7 (limit 1e-3) |
| `library/SP8M21_P` | Tolerance | pass | 46 | meas `tq` 9.11e-7 (limit 1e-3) |
| `library/SP8M24_N` | Tolerance | pass | 51 | meas `tq` 9.27e-7 (limit 1e-3) |
| `library/SP8M24_P` | Tolerance | pass | 46 | meas `tq` 3.17e-7 (limit 1e-3) |
| `library/SP8M3_N` | Tolerance | pass | 51 | meas `tq` 8.86e-7 (limit 1e-3) |
| `library/SP8M3_P` | Tolerance | pass | 46 | meas `tq` 4.34e-7 (limit 1e-3) |
| `library/SP8M41_N` | Tolerance | pass | 51 | meas `tq` 5.01e-6 (limit 1e-3) |
| `library/SP8M41_P` | Tolerance | pass | 46 | meas `tq` 4.86e-6 (limit 1e-3) |
| `library/SP8M4_N` | Tolerance | pass | 51 | meas `tq` 5.17e-7 (limit 1e-3) |
| `library/SP8M4_P` | Tolerance | pass | 46 | meas `tq` 1.14e-7 (limit 1e-3) |
| `library/SP8M51_N` | Tolerance | pass | 51 | meas `tq` 2.86e-6 (limit 1e-3) |
| `library/SP8M51_P` | Tolerance | pass | 46 | meas `tq` 3.20e-6 (limit 1e-3) |
| `library/SP8M5_N` | Tolerance | pass | 51 | meas `tq` 2.13e-7 (limit 1e-3) |
| `library/SP8M5_P` | Tolerance | pass | 46 | meas `tq` 5.20e-7 (limit 1e-3) |
| `library/SP8M6_N` | Tolerance | pass | 51 | meas `tq` 2.87e-7 (limit 1e-3) |
| `library/SP8M6_P` | Tolerance | pass | 46 | meas `tq` 6.05e-7 (limit 1e-3) |
| `library/SP8M8_N` | Tolerance | pass | 51 | meas `tq` 7.36e-7 (limit 1e-3) |
| `library/SP8M8_P` | Tolerance | pass | 46 | meas `tq` 5.06e-7 (limit 1e-3) |
| `library/SPA11N60C3` | Tolerance | pass | 41 | meas `tq` 3.33e-4 (limit 1e-3) |
| `library/SPK_8R_WOOFER` | Tolerance | pass | 17 | meas `fres` 2.96e-15 (limit 1e-3) |
| `library/SQ4401EY` | Tolerance | pass | 41 | meas `tq` 1.49e-6 (limit 1e-3) |
| `library/SQ4410EY` | Tolerance | pass | 46 | wave `V(gq) max` 4.19e-5 (limit 5e-2) |
| `library/SQ4425EY` | Tolerance | pass | 41 | meas `tq` 2.01e-7 (limit 1e-3) |
| `library/SQ4431EY` | Tolerance | pass | 41 | meas `tq` 1.12e-6 (limit 1e-3) |
| `library/SQ4435EY` | Tolerance | pass | 41 | meas `tq` 1.27e-6 (limit 1e-3) |
| `library/SQ4917EY_Q1` | Tolerance | pass | 41 | meas `tq` 4.45e-6 (limit 1e-3) |
| `library/SQ4917EY_Q2` | Tolerance | pass | 41 | meas `tq` 4.45e-6 (limit 1e-3) |
| `library/SQ4920EY_Q1` | Tolerance | pass | 46 | meas `tq` 2.76e-6 (limit 1e-3) |
| `library/SQ4920EY_Q2` | Tolerance | pass | 46 | meas `tq` 2.76e-6 (limit 1e-3) |
| `library/SQ4937EY_Q1` | Tolerance | pass | 41 | meas `tq` 7.80e-8 (limit 1e-3) |
| `library/SQ4937EY_Q2` | Tolerance | pass | 41 | meas `tq` 1.71e-7 (limit 1e-3) |
| `library/SQ4949EY_Q1` | Tolerance | pass | 41 | meas `tq` 4.44e-7 (limit 1e-3) |
| `library/SQ4949EY_Q2` | Tolerance | pass | 41 | meas `tq` 4.44e-7 (limit 1e-3) |
| `library/SQ9407EY` | Tolerance | pass | 41 | meas `tq` 6.61e-6 (limit 1e-3) |
| `library/SQJ422EP` | Tolerance | pass | 46 | meas `tq` 4.11e-6 (limit 1e-3) |
| `library/SQJ469EP` | Tolerance | pass | 41 | meas `tq` 4.23e-6 (limit 1e-3) |
| `library/SQJ840EP` | Tolerance | pass | 46 | op `V(sd)` 4.26e-8 (limit 1e-3) |
| `library/SQJ844AEP_Q1` | Tolerance | pass | 46 | meas `tq` 1.40e-6 (limit 1e-3) |
| `library/SQJ844AEP_Q2` | Tolerance | pass | 46 | meas `tq` 1.40e-6 (limit 1e-3) |
| `library/SQJ910AEP_Q1` | Tolerance | pass | 46 | meas `tq` 1.61e-6 (limit 1e-3) |
| `library/SQJ910AEP_Q2` | Tolerance | pass | 46 | meas `tq` 1.61e-6 (limit 1e-3) |
| `library/SQJ942EP_1` | Tolerance | pass | 46 | meas `tq` 1.13e-6 (limit 1e-3) |
| `library/SQJ942EP_2` | Tolerance | pass | 46 | meas `tq` 6.84e-6 (limit 1e-3) |
| `library/SQJ951EP_Q1` | Tolerance | pass | 41 | meas `tq` 1.83e-6 (limit 1e-3) |
| `library/SQJ951EP_Q2` | Tolerance | pass | 41 | meas `tq` 1.83e-6 (limit 1e-3) |
| `library/SQJ963EP_Q1` | Tolerance | pass | 41 | meas `tq` 6.63e-6 (limit 1e-3) |
| `library/SQJ963EP_Q2` | Tolerance | pass | 41 | meas `tq` 6.63e-6 (limit 1e-3) |
| `library/SQS405EN` | Tolerance | pass | 41 | meas `tq` 1.09e-6 (limit 1e-3) |
| `library/SQS482EN` | Tolerance | pass | 46 | meas `tq` 2.45e-6 (limit 1e-3) |
| `library/SS14` | Tolerance | pass | 30 | meas `ict` 1.22e-7 (limit 1e-3) |
| `library/SS34` | Tolerance | pass | 32 | meas `irv` 3.79e-7 (limit 1e-3) |
| `library/SS3P5` | Tolerance | pass | 32 | meas `irv` 1.89e-7 (limit 1e-3) |
| `library/SST175` | Tolerance | pass | 12 | op `V(s3)` 8.00e-11 (limit 1e-3) |
| `library/SST201` | Tolerance | pass | 12 | op `V(s3)` 9.42e-11 (limit 1e-3) |
| `library/SST202` | Tolerance | pass | 12 | meas `gfs` 1.63e-10 (limit 1e-3) |
| `library/SST2907A` | Tolerance | pass | 87 | wave `V(cw) nrms` 5.83e-4 (limit 5e-3) |
| `library/SST440` | Tolerance | pass | 12 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/SST441` | Tolerance | pass | 12 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/STP8NM60` | Tolerance | pass | 41 | meas `tq` 2.07e-4 (limit 1e-3) |
| `library/SUD40N04-10A` | Tolerance | pass | 46 | meas `tq` 7.15e-7 (limit 1e-3) |
| `library/SUD40N10-25` | Tolerance | pass | 46 | meas `tq` 2.30e-6 (limit 1e-3) |
| `library/SUM75N06-09L` | Tolerance | pass | 46 | meas `tq` 1.27e-6 (limit 1e-3) |
| `library/SUM85N03-06P` | Tolerance | pass | 46 | meas `tq` 5.58e-7 (limit 1e-3) |
| `library/Si1555DL_N` | Tolerance | pass | 46 | meas `tq` 5.47e-7 (limit 1e-3) |
| `library/Si1555DL_P` | Tolerance | pass | 46 | meas `tq` 3.02e-6 (limit 1e-3) |
| `library/Si2318CDS` | Tolerance | pass | 46 | meas `tq` 3.41e-7 (limit 1e-3) |
| `library/Si3440DV` | Tolerance | pass | 46 | meas `tq` 1.75e-6 (limit 1e-3) |
| `library/Si4228DY_Q1` | Tolerance | pass | 51 | meas `tq` 5.42e-6 (limit 1e-3) |
| `library/Si4228DY_Q2` | Tolerance | pass | 51 | meas `tq` 5.38e-6 (limit 1e-3) |
| `library/Si4336DY` | Tolerance | pass | 46 | meas `tq` 1.90e-7 (limit 1e-3) |
| `library/Si4364DY` | Tolerance | pass | 46 | wave `V(gq) max` 2.17e-6 (limit 5e-2) |
| `library/Si4404DY` | Tolerance | pass | 66 | meas `tq` 2.93e-7 (limit 1e-3) |
| `library/Si4420DY` | Tolerance | pass | 46 | meas `tq` 7.49e-7 (limit 1e-3) |
| `library/Si4425BDY` | Tolerance | pass | 41 | meas `tq` 8.24e-7 (limit 1e-3) |
| `library/Si4425DY` | Tolerance | pass | 41 | meas `tq` 4.15e-7 (limit 1e-3) |
| `library/Si4426DY` | Tolerance | pass | 46 | meas `tq` 3.83e-7 (limit 1e-3) |
| `library/Si4433DY` | Tolerance | pass | 46 | meas `tq` 1.30e-6 (limit 1e-3) |
| `library/Si4442DY` | Tolerance | pass | 51 | wave `V(gq) max` 4.94e-6 (limit 5e-2) |
| `library/Si4451DY` | Tolerance | pass | 46 | meas `tq` 2.59e-7 (limit 1e-3) |
| `library/Si4465DY` | Tolerance | pass | 46 | meas `tq` 7.47e-7 (limit 1e-3) |
| `library/Si4466DY` | Tolerance | pass | 46 | meas `tq` 5.57e-7 (limit 1e-3) |
| `library/Si4630DY` | Tolerance | pass | 46 | meas `tq` 1.62e-6 (limit 1e-3) |
| `library/Si4816BDY_1` | Tolerance | pass | 46 | meas `idr` 9.33e-7 (limit 1e-3) |
| `library/Si4816BDY_2` | Tolerance | pass | 46 | meas `tq` 1.08e-7 (limit 1e-3) |
| `library/Si4816BDY_Q1` | Tolerance | pass | 46 | wave `V(gq) max` 4.09e-5 (limit 5e-2) |
| `library/Si4816BDY_Q2` | Tolerance | pass | 46 | wave `V(gq) max` 1.15e-5 (limit 5e-2) |
| `library/Si4825DY` | Tolerance | pass | 41 | wave `V(gq) max` 1.27e-5 (limit 5e-2) |
| `library/Si4840DY` | Tolerance | pass | 46 | wave `V(gq) max` 1.97e-5 (limit 5e-2) |
| `library/Si4850EY` | Tolerance | pass | 46 | meas `tq` 9.22e-7 (limit 1e-3) |
| `library/Si4864DY` | Tolerance | pass | 46 | meas `tq` 3.59e-7 (limit 1e-3) |
| `library/Si4888DY` | Tolerance | pass | 46 | meas `tq` 4.80e-7 (limit 1e-3) |
| `library/Si4894DY` | Tolerance | pass | 46 | meas `tq` 6.94e-7 (limit 1e-3) |
| `library/Si5410DU` | Tolerance | pass | 46 | meas `tq` 5.89e-7 (limit 1e-3) |
| `library/Si5515_N` | Tolerance | pass | 51 | meas `tq` 1.08e-6 (limit 1e-3) |
| `library/Si5515_P` | Tolerance | pass | 46 | meas `tq` 9.60e-7 (limit 1e-3) |
| `library/Si7106DN` | Tolerance | pass | 46 | meas `tq` 8.19e-7 (limit 1e-3) |
| `library/Si7113DN` | Tolerance | pass | 41 | meas `tq` 5.66e-6 (limit 1e-3) |
| `library/Si7143DP` | Tolerance | pass | 41 | meas `tq` 9.43e-7 (limit 1e-3) |
| `library/Si7164DP` | Tolerance | pass | 46 | meas `tq` 1.44e-6 (limit 1e-3) |
| `library/Si7218DN` | Tolerance | pass | 46 | meas `tq` 3.91e-7 (limit 1e-3) |
| `library/Si7224DN_2` | Tolerance | pass | 46 | meas `tq` 5.67e-7 (limit 1e-3) |
| `library/Si7234DP` | Tolerance | pass | 46 | meas `tq` 9.08e-8 (limit 1e-3) |
| `library/Si7336ADP` | Tolerance | pass | 46 | meas `tq` 1.64e-7 (limit 1e-3) |
| `library/Si7370DP` | Tolerance | pass | 46 | meas `tq` 1.12e-6 (limit 1e-3) |
| `library/Si7386DP` | Tolerance | pass | 46 | meas `tq` 1.43e-7 (limit 1e-3) |
| `library/Si7461DP` | Tolerance | pass | 41 | meas `tq` 1.49e-6 (limit 1e-3) |
| `library/Si7465DP` | Tolerance | pass | 41 | meas `tq` 3.05e-6 (limit 1e-3) |
| `library/Si7469DP` | Tolerance | pass | 41 | meas `tq` 3.97e-6 (limit 1e-3) |
| `library/Si7540DP_N` | Tolerance | pass | 46 | meas `tq` 3.98e-7 (limit 1e-3) |
| `library/Si7540DP_P` | Tolerance | pass | 41 | meas `tq` 6.23e-7 (limit 1e-3) |
| `library/Si7634BDP` | Tolerance | pass | 46 | meas `tq` 3.97e-7 (limit 1e-3) |
| `library/Si7802DN` | Tolerance | pass | 46 | meas `tq` 5.32e-6 (limit 1e-3) |
| `library/Si7810DN` | Tolerance | pass | 46 | meas `tq` 7.94e-7 (limit 1e-3) |
| `library/Si7850DP` | Tolerance | pass | 46 | meas `tq` 1.16e-6 (limit 1e-3) |
| `library/Si7884DP` | Tolerance | pass | 46 | meas `tq` 2.47e-7 (limit 1e-3) |
| `library/Si7998DP_1` | Tolerance | pass | 46 | meas `tq` 1.76e-7 (limit 1e-3) |
| `library/Si7998DP_2` | Tolerance | pass | 46 | wave `V(gq) max` 3.39e-5 (limit 5e-2) |
| `library/SiR158DP` | Tolerance | pass | 46 | meas `tq` 2.51e-7 (limit 1e-3) |
| `library/SiR166DP` | Tolerance | pass | 46 | meas `tq` 8.23e-7 (limit 1e-3) |
| `library/SiR402DP` | Tolerance | pass | 46 | meas `tq` 7.67e-7 (limit 1e-3) |
| `library/SiR416DP` | Tolerance | pass | 46 | meas `tq` 3.20e-6 (limit 1e-3) |
| `library/SiR800DP` | Tolerance | pass | 51 | meas `tq` 4.35e-7 (limit 1e-3) |
| `library/SiR802DP` | Tolerance | pass | 51 | meas `tq` 4.35e-7 (limit 1e-3) |
| `library/SiR818DP` | Tolerance | pass | 46 | meas `tq` 1.97e-6 (limit 1e-3) |
| `library/SiR820DP` | Tolerance | pass | 46 | meas `tq` 2.22e-6 (limit 1e-3) |
| `library/SiR870ADP` | Tolerance | pass | 51 | meas `tq` 8.87e-6 (limit 1e-3) |
| `library/SiZ300DT_1` | Tolerance | pass | 46 | meas `tq` 5.17e-6 (limit 1e-3) |
| `library/SiZ300DT_2` | Tolerance | pass | 46 | meas `tq` 6.77e-7 (limit 1e-3) |
| `library/TDZV10` | Tolerance | pass | 25 | meas `ir` 6.09e-7 (limit 1e-3) |
| `library/TDZV11` | Tolerance | pass | 25 | meas `ir` 2.10e-6 (limit 1e-3) |
| `library/TDZV12` | Tolerance | pass | 25 | meas `ir` 2.04e-6 (limit 1e-3) |
| `library/TDZV13` | Tolerance | pass | 25 | meas `ir` 6.66e-7 (limit 1e-3) |
| `library/TDZV15` | Tolerance | pass | 25 | meas `zzk` 5.62e-8 (limit 1e-3) |
| `library/TDZV16` | Tolerance | pass | 25 | meas `ir` 3.51e-6 (limit 1e-3) |
| `library/TDZV18` | Tolerance | pass | 25 | meas `ir` 1.75e-6 (limit 1e-3) |
| `library/TDZV20` | Tolerance | pass | 25 | meas `zzk` 5.61e-8 (limit 1e-3) |
| `library/TDZV22` | Tolerance | pass | 25 | meas `ir` 6.62e-7 (limit 1e-3) |
| `library/TDZV24` | Tolerance | pass | 25 | meas `ir` 2.41e-6 (limit 1e-3) |
| `library/TDZV27` | Tolerance | pass | 25 | meas `zzk` 5.58e-8 (limit 1e-3) |
| `library/TDZV30` | Tolerance | pass | 25 | meas `ir` 1.08e-6 (limit 1e-3) |
| `library/TDZV6_2` | Tolerance | pass | 25 | meas `zzk` 5.62e-8 (limit 1e-3) |
| `library/TDZV6_8` | Tolerance | pass | 25 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/TDZV7_5` | Tolerance | pass | 25 | meas `zzk` 5.55e-8 (limit 1e-3) |
| `library/TDZV8_2` | Tolerance | pass | 25 | meas `ir` 1.16e-6 (limit 1e-3) |
| `library/TDZV9_1` | Tolerance | pass | 25 | meas `zzk` 5.55e-8 (limit 1e-3) |
| `library/TFZV6_8B` | Tolerance | pass | 25 | meas `ir` 1.02e-6 (limit 1e-3) |
| `library/TIP120` | Tolerance | pass | 53 | meas `vbe` 5.49e-8 (limit 1e-3) |
| `library/TIP122` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP125` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP127` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP31A` | Tolerance | pass | 34 | meas `vbe` 5.11e-8 (limit 1e-3) |
| `library/TIP31C` | Tolerance | pass | 34 | meas `vbe` 5.11e-8 (limit 1e-3) |
| `library/TIP32A` | Tolerance | pass | 34 | op `V(ev)` 5.11e-8 (limit 1e-3) |
| `library/TIP32C` | Tolerance | pass | 34 | op `V(ev)` 5.11e-8 (limit 1e-3) |
| `library/TIP41C` | Tolerance | pass | 57 | meas `vbelow` 5.59e-8 (limit 1e-3) |
| `library/TIP42C` | Tolerance | pass | 57 | meas `vbelow` 5.59e-8 (limit 1e-3) |
| `library/TL072` | Tolerance | pass | 32 | meas `t1` 4.68e-6 (limit 1e-3) |
| `library/TL072_ac` | Tolerance | pass | 10 | meas `aol` 4.24e-13 (limit 1e-3) |
| `library/TL431` | Tolerance | pass | 15 | meas `dvmin` 7.43e-10 (limit 1e-3) |
| `library/TLV3201` | Tolerance | pass | 29 | edge `V(oc)` 1.84e-6 (limit 5e-4) |
| `library/TLV3201_hyst` | Tolerance | pass | 11 | wave `V(oh) nrms` 3.48e-3 (limit 3e-2) |
| `library/TLV3501` | Tolerance | pass | 16 | edge `V(outa)` 2.71e-5 (limit 5e-4) |
| `library/TLV3501_hyst` | Tolerance | pass | 11 | wave `V(outb) nrms` 1.06e-3 (limit 3e-2) |
| `library/U440` | Tolerance | pass | 12 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/U441` | Tolerance | pass | 12 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/UC3843` | Tolerance | pass | 36 | wave `V(oa) nrms` 5.93e-2 (limit 1e-1) |
| `library/UC3843_flyback` | Tolerance | pass | 20 | wave `V(out) nrms` 4.39e-3 (limit 5e-3) |
| `library/UCC27517` | Tolerance | pass | 28 | meas `tdon` 1.51e-4 (limit 1e-2) |
| `library/UDZV10B` | Tolerance | pass | 25 | meas `ir` 8.82e-7 (limit 1e-3) |
| `library/UDZV11B` | Tolerance | pass | 25 | meas `ir` 8.81e-7 (limit 1e-3) |
| `library/UDZV12B` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/UDZV13B` | Tolerance | pass | 25 | meas `ir` 6.66e-7 (limit 1e-3) |
| `library/UDZV15B` | Tolerance | pass | 25 | meas `ir` 5.46e-7 (limit 1e-3) |
| `library/UDZV16B` | Tolerance | pass | 25 | meas `ir` 6.64e-7 (limit 1e-3) |
| `library/UDZV18B` | Tolerance | pass | 25 | meas `ir` 1.75e-6 (limit 1e-3) |
| `library/UDZV20B` | Tolerance | pass | 25 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/UDZV22B` | Tolerance | pass | 25 | meas `ir` 2.41e-6 (limit 1e-3) |
| `library/UDZV24B` | Tolerance | pass | 25 | meas `zzk` 5.65e-8 (limit 1e-3) |
| `library/UDZV27B` | Tolerance | pass | 25 | meas `ir` 1.08e-6 (limit 1e-3) |
| `library/UDZV30B` | Tolerance | pass | 25 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/UDZV33B` | Tolerance | pass | 25 | meas `ir` 2.39e-6 (limit 1e-3) |
| `library/UDZV36B` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/UDZV39B` | Tolerance | pass | 25 | meas `ir` 1.31e-6 (limit 1e-3) |
| `library/UDZV43` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/UDZV47` | Tolerance | pass | 25 | meas `ir` 5.19e-6 (limit 1e-3) |
| `library/UDZV6_2B` | Tolerance | pass | 25 | meas `ir` 4.43e-7 (limit 1e-3) |
| `library/UDZV6_8B` | Tolerance | pass | 25 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/UDZV7_5B` | Tolerance | pass | 25 | meas `ir` 3.35e-7 (limit 1e-3) |
| `library/UDZV8_2B` | Tolerance | pass | 25 | meas `zzk` 5.62e-8 (limit 1e-3) |
| `library/UDZV9_1B` | Tolerance | pass | 25 | meas `zzk` 5.61e-8 (limit 1e-3) |
| `library/UF4001` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4002` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4003` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4004` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4005` | Tolerance | pass | 30 | meas `trr` 8.72e-5 (limit 1e-3) |
| `library/UF4006` | Tolerance | pass | 30 | meas `trr` 8.72e-5 (limit 1e-3) |
| `library/UF4007` | Tolerance | pass | 30 | meas `trr` 8.72e-5 (limit 1e-3) |
| `library/UFZV10B` | Tolerance | pass | 25 | meas `ir` 8.82e-7 (limit 1e-3) |
| `library/UFZV11B` | Tolerance | pass | 25 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/UFZV12B` | Tolerance | pass | 25 | meas `ir` 5.47e-7 (limit 1e-3) |
| `library/UFZV13B` | Tolerance | pass | 25 | meas `ir` 6.66e-7 (limit 1e-3) |
| `library/UFZV15B` | Tolerance | pass | 25 | meas `ir` 1.76e-6 (limit 1e-3) |
| `library/UFZV16B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/UFZV18B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/UFZV20B` | Tolerance | pass | 25 | meas `ir` 2.96e-6 (limit 1e-3) |
| `library/UFZV22B` | Tolerance | pass | 25 | op `V(ka)` 9.69e-8 (limit 1e-3) |
| `library/UFZV24B` | Tolerance | pass | 25 | meas `ir` 1.08e-6 (limit 1e-3) |
| `library/UFZV27B` | Tolerance | pass | 25 | meas `ir` 2.40e-6 (limit 1e-3) |
| `library/UFZV30B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/UFZV33B` | Tolerance | pass | 25 | meas `ir` 3.47e-6 (limit 1e-3) |
| `library/UFZV36B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/UFZV39B` | Tolerance | pass | 25 | meas `ir` 3.45e-6 (limit 1e-3) |
| `library/UFZV6_2B` | Tolerance | pass | 25 | meas `ir` 8.86e-7 (limit 1e-3) |
| `library/UFZV6_8B` | Tolerance | pass | 25 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/UFZV7_5B` | Tolerance | pass | 25 | meas `zzk` 5.68e-8 (limit 1e-3) |
| `library/UFZV8_2B` | Tolerance | pass | 25 | meas `zzk` 5.63e-8 (limit 1e-3) |
| `library/UFZV9_1B` | Tolerance | pass | 25 | meas `ir` 6.09e-7 (limit 1e-3) |
| `library/UMN10N` | Tolerance | pass | 31 | meas `irv` 3.85e-7 (limit 1e-3) |
| `library/UMN11N` | Tolerance | pass | 31 | meas `irv` 3.59e-6 (limit 1e-3) |
| `library/UMN1N` | Tolerance | pass | 31 | meas `irv` 5.23e-7 (limit 1e-3) |
| `library/UMN20N` | Tolerance | pass | 31 | meas `irv` 3.69e-6 (limit 1e-3) |
| `library/UMP11N` | Tolerance | pass | 31 | meas `irv` 1.72e-6 (limit 1e-3) |
| `library/UMP1N` | Tolerance | pass | 31 | meas `irv` 8.30e-8 (limit 1e-3) |
| `library/UPSC600` | Tolerance | pass | 32 | meas `irv` 5.94e-5 (limit 1e-3) |
| `library/VS-E5PH3012` | Tolerance | pass | 31 | meas `irv` 6.13e-6 (limit 1e-3) |
| `library/VS-E5PH6006` | Tolerance | pass | 31 | meas `irv` 4.12e-6 (limit 1e-3) |
| `library/VS-E5PH6012` | Tolerance | pass | 31 | meas `irv` 3.63e-6 (limit 1e-3) |
| `library/VS-E5PH7506` | Tolerance | pass | 31 | meas `irv` 1.99e-6 (limit 1e-3) |
| `library/VS-E5PX7506` | Tolerance | pass | 31 | meas `irv` 1.47e-6 (limit 1e-3) |
| `library/VS-E5TH1506` | Tolerance | pass | 31 | meas `irv` 6.52e-7 (limit 1e-3) |
| `library/VS-E5TX1512` | Tolerance | pass | 31 | meas `irv` 4.41e-6 (limit 1e-3) |
| `library/XAL5050_103` | Tolerance | pass | 28 | wave `run 2 Ix(x1:b) max` 1.42e-14 (limit 5e-2) |
| `library/XFMR_FLYBACK_3W` | Tolerance | pass | 78 | wave `Ix(x1:s2) nrms` 1.79e-6 (limit 5e-3) |
| `library/XFMR_GDT_1T1` | Tolerance | pass | 53 | wave `Ix(x2:s2) nrms` 3.16e-12 (limit 5e-3) |
| `library/XFMR_MAINS_230_12` | Tolerance | pass | 54 | wave `Ix(x1:s2) nrms` 6.09e-12 (limit 5e-3) |
| `library/XGL5050_103` | Tolerance | pass | 50 | meas `l10k step 4` 3.63e-16 (limit 1e-3) |
| `library/XTAL4` | Tolerance | pass | 13 | wave `V(xc) max` 5.03e-11 (limit 5e-2) |
| `library/XTAL_16M_HC49` | Tolerance | pass | 38 | wave `Ix(x2:b) max` 1.19e-11 (limit 5e-2) |
| `library/ZLLS1000` | Tolerance | pass | 32 | meas `irv` 1.64e-7 (limit 1e-3) |
| `library/ZLLS2000` | Tolerance | pass | 32 | meas `irv` 1.06e-7 (limit 1e-3) |
| `library/glitch_DRV5023` | Tolerance | pass | 11 | wave `V(ol) nrms` 3.18e-3 (limit 3e-2) |
| `library/glitch_LVC_6N137` | Tolerance | pass | 31 | edge `V(vol)` 1.17e-4 (limit 1e-3) |
| `library/ind_hardsat` | Tolerance | pass | 26 | meas `l10k step 2` 2.40e-16 (limit 1e-3) |
| `library/neonbulb` | Tolerance | pass | 26 | wave `I(C1) nrms` 1.66e-2 (limit 3e-2) |
| `library/potentiometer` | Tolerance | pass | 68 | wave `run 2 Ix(x2:w) nrms` 1.28e-7 (limit 5e-3) |
| `library/uPA1706` | Tolerance | pass | 51 | meas `tq` 1.52e-6 (limit 1e-3) |
| `library/uPA1707` | Tolerance | pass | 51 | meas `tq` 1.13e-6 (limit 1e-3) |
| `ltra/adv_ltra_flags` | Tolerance | pass | 81 | wave `Id(O1) max` 2.07e-2 (limit 5e-2) |
| `ltra/adv_ltra_floating` | Tolerance | pass | 75 | wave `V(s) nrms` 1.16e-4 (limit 5e-3) |
| `ltra/adv_ltra_step` | Tolerance | pass | 54 | wave `run 2 I(R2) nrms` 5.17e-5 (limit 5e-3) |
| `ltra/ltra_ac` | Tolerance | pass | 80 | wave `Id(O2) nrms` 5.38e-13 (limit 5e-3) |
| `ltra/ltra_lc` | Tolerance | pass | 33 | wave `Id(O4) nrms` 9.27e-15 (limit 5e-3) |
| `ltra/ltra_rc` | KnownDiff | known-diff | 33 | struct `op.raw vectors` inf (limit 0e0) |
| `ltra/ltra_rg` | Tolerance | pass | 33 | wave `I(R4) nrms` 7.14e-14 (limit 5e-3) |
| `ltra/ltra_rlc` | Tolerance | pass | 33 | wave `V(b) nrms` 4.35e-5 (limit 5e-3) |
| `ltra/ltra_rlc_lossy` | Tolerance | pass | 66 | wave `I(C2) max` 8.11e-3 (limit 5e-2) |
| `ltra/txl_g_lossless` | Tolerance | pass | 45 | wave `I(C2) max` 8.39e-3 (limit 5e-2) |
| `ltra/txl_rlc` | Tolerance | pass | 21 | wave `I(V1) max` 3.06e-4 (limit 5e-2) |
| `magnetics/adv_chan_ac_sub` | Tolerance | pass | 53 | op `V(a)` 2.81e-13 (limit 1e-3) |
| `magnetics/adv_chan_dc` | Tolerance | pass | 17 | wave `L2:flux nrms` 7.97e-13 (limit 5e-3) |
| `magnetics/adv_chan_tran_k` | Tolerance | pass | 33 | wave `V(a) max` 2.68e-6 (limit 5e-2) |
| `magnetics/adv_k_clamp` | Tolerance | pass | 57 | wave `V(c) nrms` 8.54e-8 (limit 5e-3) |
| `magnetics/adv_nl_flux_op` | Tolerance | pass | 24 | wave `V(b) nrms` 1.59e-4 (limit 5e-3) |
| `magnetics/chan_gapped` | Tolerance | pass | 39 | wave `L1:flux nrms` 2.57e-4 (limit 5e-3) |
| `magnetics/chan_loops` | Tolerance | pass | 9 | wave `L1:flux nrms` 5.82e-17 (limit 5e-3) |
| `magnetics/chan_reversals` | Tolerance | pass | 9 | wave `L1:flux nrms` 1.50e-17 (limit 5e-3) |
| `meas/ac_bode` | Tolerance | pass | 27 | meas `gavg` 1.53e-14 (limit 1e-3) |
| `meas/ac_cartesian` | Tolerance | pass | 20 | meas `g1k` 1.47e-16 (limit 1e-3) |
| `meas/ac_polar` | Tolerance | pass | 21 | meas `g1k` 1.47e-16 (limit 1e-3) |
| `meas/ac_stepped` | Tolerance | pass | 33 | meas `f3db step 2` 2.86e-16 (limit 1e-3) |
| `meas/dc` | Tolerance | pass | 15 | wave `I(R1) nrms` 3.15e-8 (limit 5e-3) |
| `meas/edge_cases` | Tolerance | pass | 52 | meas `f21` 3.44e-9 (limit 1e-3) |
| `meas/measdgt15` | Tolerance | pass | 45 | meas `dv` 7.32e-10 (limit 1e-3) |
| `meas/measdgt3` | Tolerance | pass | 45 | meas `tcross` 3.21e-9 (limit 1e-3) |
| `meas/noise` | Tolerance | pass | 20 | meas `nmax` 8.77e-8 (limit 1e-3) |
| `meas/op` | Tolerance | pass | 8 | meas `vop2` 0.00e0 (limit 1e-3) |
| `meas/single_precision` | Tolerance | pass | 12 | wave `V(a) nrms` 2.98e-8 (limit 5e-3) |
| `meas/stepped` | Tolerance | pass | 121 | wave `run 3 V(out) nrms` 1.75e-8 (limit 5e-3) |
| `meas/stepped_2d` | Tolerance | pass | 59 | wave `run 4 V(out) nrms` 1.37e-8 (limit 5e-3) |
| `meas/stepped_op_plot` | Tolerance | pass | 45 | meas `z step 2` 2.78e-16 (limit 1e-3) |
| `meas/subinterval_probe` | Tolerance | pass | 31 | meas `avg` 9.85e-15 (limit 1e-3) |
| `meas/tran_all` | Tolerance | pass | 45 | meas `tcross` 3.21e-9 (limit 1e-3) |
| `meas/tran_all_double` | Tolerance | pass | 45 | meas `dv` 7.32e-10 (limit 1e-3) |
| `meas/trig_targ_variants` | Tolerance | pass | 25 | wave `V(out) nrms` 1.26e-8 (limit 5e-3) |
| `mesfet/statz_ac` | Tolerance | pass | 80 | op `I(Vg)` 1.00e-6 (limit 1e-3) |
| `mesfet/statz_dc` | Tolerance | pass | 211 | wave `run 7 Ig(Z3) max` 1.87e-4 (limit 5e-2) |
| `mesfet/statz_gate_edge` | Tolerance | pass | 79 | wave `Is(Z2) max` 2.61e-3 (limit 5e-2) |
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
| `mos/charge_fwd_body` | Tolerance | pass | 12 | wave `I(Vg2) max` 4.78e-6 (limit 5e-2) |
| `mos/charge_fwd_threshold` | Tolerance | pass | 9 | wave `I(Vg) max` 4.13e-10 (limit 1e-1) |
| `mos/charge_tran` | Tolerance | pass | 51 | wave `I(Vin) max` 5.51e-4 (limit 5e-2) |
| `mos/cmos_ring_tight` | Tolerance | pass | 12 | wave `V(n2) nrms` 1.81e-4 (limit 1e-1) |
| `mos/l1_charge_ac` | Tolerance | pass | 18194 | wave `run 72 Is(Ms) nrms` 1.16e-6 (limit 5e-3) |
| `mos/l23_dc` | Tolerance | pass | 1585 | wave `run 18 Ib(M9) max` 6.59e-7 (limit 5e-2) |
| `mos/l2_punch` | Tolerance | pass | 205 | wave `run 1 Is(M3) nrms` 1.61e-8 (limit 5e-3) |
| `mos/l6_dc` | Tolerance | pass | 601 | wave `run 1 Is(M5) nrms` 5.68e-8 (limit 5e-3) |
| `mos/mos_temp` | Tolerance | pass | 373 | wave `run 3 I(Vbf) nrms` 1.41e-6 (limit 5e-3) |
| `mos/noise_nlev0` | Tolerance | pass | 80 | wave `v(M2.sid) nrms` 4.25e-8 (limit 5e-3) |
| `mos/noise_nlev3` | Tolerance | pass | 80 | wave `v(R2) nrms` 3.99e-8 (limit 5e-3) |
| `mos/noise_nlev3_l3` | Tolerance | pass | 296 | wave `run 2 v(M2.sid) nrms` 7.17e-8 (limit 5e-3) |
| `mos/tran_edge_l1tox` | Tolerance | pass | 45 | wave `Id(M1) nrms` 7.08e-5 (limit 5e-3) |
| `mos/tran_edge_l2` | Tolerance | pass | 45 | wave `Id(M1) max` 9.86e-4 (limit 5e-2) |
| `net/floating_groups_ac` | Tolerance | pass | 58 | wave `I(Rm2) nrms` 5.27e-12 (limit 5e-3) |
| `net/floating_groups_op` | Tolerance | pass | 49 | op `V(sh)` 5.25e-9 (limit 1e-3) |
| `net/net_bjt_amp` | Tolerance | pass | 102 | op `V(c)` 2.69e-8 (limit 1e-3) |
| `net/net_isrc_1port` | Tolerance | pass | 26 | wave `Zin(I1) nrms` 1.19e-14 (limit 5e-3) |
| `net/net_multi` | Tolerance | pass | 137 | wave `Z12(V1) nrms` 2.01e-15 (limit 5e-3) |
| `net/net_vnode_rinrout` | Tolerance | pass | 66 | wave `I(R3) nrms` 2.65e-15 (limit 5e-3) |
| `net/net_vsrc_rout` | Tolerance | pass | 67 | wave `Z12(V1) nrms` 2.08e-15 (limit 5e-3) |
| `opamp/comparator_limit` | Tolerance | pass | 31 | wave `I(R1) nrms` 3.85e-2 (limit 4e-2) |
| `opamp/integrator` | Tolerance | pass | 34 | wave `Ix(x1:inn) max` 1.10e-7 (limit 5e-2) |
| `opamp/inverting_ac` | Tolerance | pass | 31 | wave `Ix(x1:out) nrms` 1.19e-14 (limit 5e-3) |
| `opamp/inverting_tran` | Tolerance | pass | 32 | wave `V(in) max` 6.78e-13 (limit 5e-2) |
| `output/dc_axis_case` | Tolerance | pass | 17 | wave `Ix(x1:p) nrms` 1.05e-16 (limit 5e-3) |
| `output/flux_by_analysis` | Tolerance | pass | 36 | op `L1:flux` 1.62e-10 (limit 1e-3) |
| `output/pin_aliases` | Tolerance | pass | 42 | meas `m3` 2.17e-16 (limit 1e-3) |
| `output/pin_currents_control_only` | Tolerance | pass | 33 | wave `Ix(x1:o) nrms` 8.25e-7 (limit 5e-3) |
| `output/save_pin_currents` | Tolerance | pass | 21 | wave `Ix(x1:p) nrms` 4.69e-16 (limit 5e-3) |
| `output/save_pin_currents_nested` | Tolerance | pass | 21 | wave `Ix(u1:q) nrms` 2.35e-14 (limit 5e-3) |
| `output/save_terminals` | Tolerance | pass | 24 | op `V(x1:n1)` 5.69e-8 (limit 1e-3) |
| `output/save_wildcards` | Tolerance | pass | 45 | op `V(b)` 5.69e-8 (limit 1e-3) |
| `output/section_sign_names` | Tolerance | pass | 96 | wave `Ix(x3:q) nrms` 7.16e-4 (limit 5e-3) |
| `output/section_sign_refs` | Tolerance | pass | 33 | wave `V(b1) nrms` 1.85e-4 (limit 5e-3) |
| `output/stepped_op_raw` | Tolerance | pass | 40 | wave `run 2 Ix(x1:p) nrms` 8.37e-14 (limit 5e-3) |
| `output/tf_name_case` | Tolerance | pass | 14 | tf `transfer_function` 2.05e-11 (limit 1e-3) |
| `output/tf_types` | Tolerance | pass | 12 | op `I(R1)` 3.25e-16 (limit 1e-3) |
| `output/wave_bits` | Tolerance | pass | 24 | wav `wave_bits.b32.wav ch1` 4.66e-10 (limit 5e-3) |
| `output/wave_stereo` | Tolerance | pass | 23 | wave `I(R2) nrms` 2.65e-16 (limit 5e-3) |
| `output/wave_tstart` | Tolerance | pass | 24 | wav `wave_tstart.sin.wav ch1` 4.67e-5 (limit 5e-3) |
| `param/expressions` | Exact | pass | 7 | op `I(R3)` 2.31e-16 (limit 1e-9) |
| `param/func` | Exact | pass | 9 | op `I(V1)` 2.17e-16 (limit 1e-9) |
| `param/units` | Exact | pass | 12 | op `I(R6)` 8.61e-16 (limit 1e-9) |
| `rcmodel/geom2_ac` | Tolerance | pass | 42 | op `I(R1)` 2.31e-16 (limit 1e-3) |
| `rcmodel/geom_cap_ac` | Tolerance | pass | 57 | op `I(R1)` 3.47e-16 (limit 1e-3) |
| `rcmodel/m_alias_tran` | Tolerance | pass | 72 | wave `V(g) nrms` 3.33e-5 (limit 5e-3) |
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
| `sim/diode_rect` | Tolerance | pass | 21 | wave `I(C1) max` 5.27e-3 (limit 5e-2) |
| `sim/jfet_op` | Tolerance | pass | 21 | op `Is(J1)` 5.85e-9 (limit 1e-3) |
| `sim/mos_inv_dc` | Tolerance | pass | 29 | wave `Is(M1) nrms` 5.14e-5 (limit 5e-3) |
| `sim/mos_tran` | Tolerance | pass | 12 | wave `I(Rd) max` 1.70e-2 (limit 5e-2) |
| `sim/rc_tran` | Tolerance | pass | 18 | wave `I(C1) max` 7.09e-13 (limit 5e-2) |
| `sim/rl_tran` | Tolerance | pass | 21 | wave `L1:flux max` 7.24e-11 (limit 5e-2) |
| `sim/rlc_ac` | Tolerance | pass | 36 | wave `I(R2) nrms` 1.50e-14 (limit 5e-3) |
| `sim/rlc_tran` | Tolerance | pass | 30 | wave `I(C1) nrms` 3.04e-13 (limit 5e-3) |
| `sim/switch_hyst` | Tolerance | pass | 15 | edge `V(out)` 2.95e-4 (limit 5e-4) |
| `sim/tf_i` | Tolerance | pass | 12 | tf `I1#input_impedance` 3.10e-5 (limit 1e-3) |
| `sim/tf_v` | Tolerance | pass | 15 | op `I(E1)` 2.28e-15 (limit 1e-3) |
| `sim/vdmos_dc` | Tolerance | pass | 169 | wave `run 1 Is(M1) max` 7.17e-5 (limit 5e-2) |
| `sim/vdmos_switch` | Tolerance | pass | 12 | wave `V(g) max` 3.37e-2 (limit 5e-2) |
| `sim/xfmr_tran` | Tolerance | pass | 39 | wave `V(a) max` 1.86e-12 (limit 5e-2) |
| `sim2/adev_gates` | Tolerance | pass | 51 | wave `V(o4n) nrms` 2.59e-2 (limit 3e-2) |
| `sim2/adev_misc` | Tolerance | pass | 24 | wave `V(m7) max` 2.51e-3 (limit 5e-2) |
| `sim2/adev_ota` | Tolerance | pass | 165 | wave `I8(A10) max` 8.82e-3 (limit 5e-2) |
| `sim2/bsrc_limits` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.99e-5 (limit 5e-3) |
| `sim2/cap_q_flux` | Tolerance | pass | 30 | wave `I(R1) nrms` 2.88e-6 (limit 5e-3) |
| `sim2/eg_poly_table` | Tolerance | pass | 45 | wave `I(R1) nrms` 1.14e-4 (limit 5e-3) |
| `sim2/laplace_ac` | Tolerance | pass | 44 | wave `I(R2) max` 2.66e-14 (limit 5e-2) |
| `sim2/laplace_delay` | Tolerance | pass | 27 | wave `I(R2) nrms` 6.95e-3 (limit 1e-2) |
| `sim2/laplace_tran` | Tolerance | pass | 27 | wave `I(R2) nrms` 1.09e-3 (limit 5e-3) |
| `sim2/mos23_dc` | Tolerance | pass | 129 | wave `run 1 Is(M3) nrms` 4.08e-9 (limit 5e-3) |
| `sim2/mos23_tran` | Tolerance | pass | 18 | wave `I(R1) max` 1.74e-2 (limit 5e-2) |
| `sim2/noise_bjt` | Tolerance | pass | 51 | meas `nin1k` 8.84e-8 (limit 1e-3) |
| `sim2/noise_diode` | Tolerance | pass | 30 | meas `n10` 3.56e-6 (limit 1e-3) |
| `sim2/noise_jfet` | Tolerance | pass | 34 | wave `v(J1.sig) nrms` 1.80e-6 (limit 5e-3) |
| `sim2/noise_mix` | Tolerance | pass | 121 | op `Ic(Q5)` 3.89e-8 (limit 1e-3) |
| `sim2/noise_mos` | Tolerance | pass | 38 | wave `v(M1.rd) nrms` 3.62e-8 (limit 5e-3) |
| `sim2/noise_passive` | Tolerance | pass | 30 | wave `v(R3) nrms` 3.61e-8 (limit 5e-3) |
| `sim2/sw_ilimit` | Tolerance | pass | 33 | wave `I(S1) nrms` 9.83e-4 (limit 5e-3) |
| `sim2/sw_ilimit_ring` | Tolerance | pass | 27 | wave `I(S2) max` 8.10e-4 (limit 5e-2) |
| `sim2/tline` | Tolerance | pass | 51 | struct `run 1 time span` 1.32e-16 (limit 1e-3) |
| `sim2/tran_startup` | Tolerance | pass | 27 | wave `I(C1) nrms` 5.38e-14 (limit 5e-3) |
| `sources/ac_phase` | Tolerance | pass | 28 | meas `g10k` 2.22e-16 (limit 1e-3) |
| `sources/exp_rc` | Tolerance | pass | 20 | op `I(V1)` 1.00e-11 (limit 1e-3) |
| `sources/isrc_load_dc` | Tolerance | pass | 25 | wave `I(R1) nrms` 9.80e-6 (limit 5e-3) |
| `sources/isrc_load_tran` | Tolerance | pass | 21 | wave `I(C1) nrms` 9.58e-5 (limit 5e-3) |
| `sources/isrc_pulse` | Tolerance | pass | 29 | wave `I(C1) nrms` 6.61e-15 (limit 5e-3) |
| `sources/isrc_step_list` | Tolerance | pass | 24 | wave `I(C1) max` 2.17e-9 (limit 5e-2) |
| `sources/isrc_table` | Tolerance | pass | 30 | wave `I(V2) nrms` 2.89e-4 (limit 5e-3) |
| `sources/pulse_ncycles` | Tolerance | pass | 22 | meas `ilast` 3.08e-13 (limit 1e-3) |
| `sources/pulse_rc` | Tolerance | pass | 20 | meas `trise` 8.35e-15 (limit 1e-3) |
| `sources/pwl_rc` | Tolerance | pass | 20 | meas `vavg` 5.46e-13 (limit 1e-3) |
| `sources/sffm_r` | Tolerance | pass | 14 | wave `I(R1) nrms` 3.05e-15 (limit 5e-3) |
| `sources/sine_rl` | Tolerance | pass | 23 | meas `vrms` 2.04e-13 (limit 1e-3) |
| `sources/vsrc_trigger` | Tolerance | pass | 51 | op `I(V3)` 2.00e-12 (limit 1e-3) |
| `sources/wavefile` | Tolerance | pass | 45 | wave `I(R1) nrms` 1.34e-4 (limit 5e-3) |
| `state/load_missing` | Tolerance | pass | 30 | wave `I(C1) max` 1.09e-13 (limit 5e-2) |
| `state/save_mid` | Tolerance | pass | 30 | wave `V(in) max` 1.08e-13 (limit 5e-2) |
| `step/dec_op` | Exact | pass | 61 | op `run 1 I(V1)` 1.14e-15 (limit 1e-9) |
| `step/descending_sign` | Exact | pass | 19 | op `run 2 I(V1)` 1.30e-16 (limit 1e-9) |
| `step/nested_temp` | Tolerance | pass | 37 | op `run 2 I(D1)` 3.56e-7 (limit 1e-3) |
| `step/oct_dc` | Tolerance | pass | 41 | wave `run 4 I(V1) nrms` 1.40e-15 (limit 5e-3) |
| `step/param_lin_ac` | Tolerance | pass | 51 | meas `f3db step 1` 3.66e-16 (limit 1e-3) |
| `step/param_list` | Tolerance | pass | 59 | meas `vmax step 3` 1.01e-14 (limit 1e-3) |
| `step/source_value` | Exact | pass | 36 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `step/wrong_sign_incr` | Tolerance | pass | 51 | wave `run 4 I(D1) nrms` 1.31e-3 (limit 5e-3) |
| `step/wrong_sign_param` | Tolerance | pass | 56 | meas `vo step 3` 1.39e-16 (limit 1e-3) |
| `subckt/adv_lines_sub` | Tolerance | pass | 39 | wave `Ix(x2:a) nrms` 1.88e-5 (limit 5e-3) |
| `subckt/adv_sw_sub` | Tolerance | pass | 33 | wave `Ix(x4:b) max` 9.89e-13 (limit 5e-2) |
| `subckt/hier_tran` | Tolerance | pass | 37 | wave `Ix(x3:b) nrms` 5.05e-6 (limit 5e-3) |
| `subckt/params` | Exact | pass | 14 | op `V(o3)` 1.97e-16 (limit 1e-9) |
| `switches/adv_csw_hyst` | Tolerance | pass | 63 | wave `I(W2) nrms` 3.89e-3 (limit 5e-3) |
| `switches/adv_sw_ac` | Tolerance | pass | 50 | op `I(S2)` 1.86e-15 (limit 1e-3) |
| `switches/adv_sw_lser_l2` | Tolerance | pass | 36 | wave `I(V1) max` 1.37e-4 (limit 5e-2) |
| `switches/iswitch` | Tolerance | pass | 34 | wave `V(b) max` 1.08e-4 (limit 5e-2) |
| `switches/sw_dc_exact_trip_nested` | Tolerance | pass | 925 | wave `run 5 I(V1) nrms` 1.86e-16 (limit 5e-3) |
| `switches/sw_dc_exact_vt_down` | Tolerance | pass | 57 | wave `I(V1) nrms` 3.02e-16 (limit 5e-3) |
| `switches/sw_dc_exact_vt_up` | Tolerance | pass | 57 | wave `I(V1) nrms` 3.02e-16 (limit 5e-3) |
| `switches/sw_edge_on_vt` | Tolerance | pass | 16 | edge `V(sw)` 9.49e-6 (limit 2e-5) |
| `switches/sw_edge_on_vt_multi` | Tolerance | pass | 12 | edge `V(sw)` 1.77e-5 (limit 2e-5) |
| `switches/sw_epsilon_dc` | Tolerance | pass | 21 | wave `I(S6) nrms` 1.89e-16 (limit 5e-3) |
| `switches/sw_ilimit_settle` | Tolerance | pass | 33 | wave `I(S2) max` 8.10e-4 (limit 5e-2) |
| `switches/sw_init` | Tolerance | pass | 78 | op `I(S1)` 1.11e-13 (limit 1e-3) |
| `switches/sw_laws_dc` | Tolerance | pass | 25 | wave `I(S8) nrms` 2.15e-16 (limit 5e-3) |
| `switches/sw_level2_tran` | Tolerance | pass | 42 | wave `I(V1) max` 1.91e-4 (limit 5e-2) |
| `switches/sw_lser` | Tolerance | pass | 42 | wave `V(m) nrms` 1.15e-13 (limit 5e-3) |
| `switches/sw_sense_bsrc` | Tolerance | pass | 72 | wave `I(R4) nrms` 1.85e-4 (limit 5e-3) |
| `switches/sw_vser_dc` | Tolerance | pass | 31 | wave `I(S6) nrms` 2.18e-15 (limit 5e-3) |
| `switches/vswitch` | Tolerance | pass | 26 | wave `I(V2) nrms` 3.66e-4 (limit 5e-3) |
| `temp/temp_list` | Tolerance | pass | 28 | op `run 3 I(D1)` 4.60e-5 (limit 1e-3) |
| `timestep/adev_clock_edge` | Tolerance | pass | 10 | wave `V(q) nrms` 6.45e-5 (limit 5e-3) |
| `timestep/adev_counter_trise` | Tolerance | pass | 13 | op `V(c)` 1.00e-12 (limit 1e-3) |
| `timestep/adev_glitch` | Tolerance | pass | 7 | points `time points` 4.68e-3 (limit 5e-2) |
| `timestep/adev_schmitt_step` | Tolerance | pass | 37 | wave `I(C1) max` 1.08e-3 (limit 5e-2) |
| `timestep/adev_td_pin6` | Tolerance | pass | 10 | wave `V(yb) max` 1.73e-2 (limit 5e-2) |
| `timestep/adev_td_soft` | Tolerance | pass | 10 | points `time points` 1.27e-2 (limit 2e-2) |
| `timestep/adev_tfall_only` | Tolerance | pass | 10 | wave `V(y) max` 9.81e-2 (limit 1e-1) |
| `timestep/adev_toggle_neg` | Tolerance | pass | 10 | wave `V(qb) max` 9.40e-2 (limit 1e-1) |
| `timestep/adev_trise_edge` | Tolerance | pass | 7 | wave `V(out) max` 4.68e-2 (limit 1e-1) |
| `timestep/bsrc_trip_fast` | Tolerance | pass | 13 | meas `sq` 1.36e-16 (limit 1e-8) |
| `timestep/bsrc_trip_ramp` | Tolerance | pass | 13 | meas `sq` 1.57e-16 (limit 1e-8) |
| `timestep/bsrc_trip_sine` | Tolerance | pass | 29 | meas `sq` 2.12e-16 (limit 1e-8) |
| `timestep/first_step` | Tolerance | pass | 14 | struct `run 1 time span` 1.69e-16 (limit 1e-3) |
| `timestep/ideal_breakdown` | Tolerance | pass | 19 | op `I(D1)` 7.10e-14 (limit 1e-3) |
| `timestep/ideal_bridge_dcm` | Tolerance | pass | 10 | points `time points` 2.15e-2 (limit 1e-1) |
| `timestep/ideal_kink` | Tolerance | pass | 22 | wave `I(C1) max` 2.55e-6 (limit 5e-2) |
| `timestep/inductor_roundoff_floor` | Tolerance | pass | 12 | points `time points` 1.34e-2 (limit 5e-2) |
| `timestep/inductor_rser_lte` | Tolerance | pass | 36 | meas `pa` 2.64e-13 (limit 1e-3) |
| `timestep/latch_newton_cycle` | Tolerance | pass | 8 | meas `tfall` 1.93e-3 (limit 3e-3) |
| `timestep/ldo_macro` | Tolerance | pass | 13 | wave `V(on) max` 2.39e-2 (limit 5e-2) |
| `timestep/predictor_latch` | Tolerance | pass | 9 | wave `V(a) nrms` 1.96e-2 (limit 2e-2) |
| `timestep/pwl_corner_after_pulse` | Tolerance | pass | 10 | wave `V(b) nrms` 9.95e-16 (limit 5e-3) |
| `timestep/pwl_corner_after_pulse_3n` | Tolerance | pass | 10 | wave `V(b) nrms` 1.14e-15 (limit 5e-3) |
| `timestep/pwl_corner_after_pulse_40n` | Tolerance | pass | 10 | wave `V(b) nrms` 9.38e-16 (limit 5e-3) |
| `timestep/sffm_exp_steps` | Tolerance | pass | 26 | wave `I(V1) nrms` 1.15e-15 (limit 5e-3) |
| `timestep/sine_steps` | Tolerance | pass | 36 | wave `I(V1) nrms` 2.86e-15 (limit 5e-3) |
| `timestep/switch_event_lte` | Tolerance | pass | 8 | points `time points` 2.04e-2 (limit 5e-2) |
| `timestep/sync_buck_tight` | Tolerance | pass | 13 | wave `V(sw) nrms` 1.01e-2 (limit 2e-2) |
| `timestep/trigger_sine_hint` | Tolerance | pass | 26 | meas `integ1` 8.48e-16 (limit 1e-6) |
| `timestep/trigger_trip_bool` | Tolerance | pass | 20 | meas `integ1` 1.05e-18 (limit 1e-8) |
| `timestep/trigger_trip_ramp` | Tolerance | pass | 20 | meas `integ1` 1.49e-17 (limit 1e-8) |
| `tline/adv_tline_step` | Tolerance | pass | 59 | wave `run 2 I(C1) max` 1.09e-13 (limit 5e-2) |
| `tline/adv_tline_zero` | Tolerance | pass | 60 | struct `run 1 time span` 1.32e-16 (limit 1e-3) |
| `tline/tline_ac` | Tolerance | pass | 50 | op `I(R2)` 4.71e-13 (limit 1e-3) |
| `tline/tline_floating` | Tolerance | pass | 69 | wave `V(s) max` 1.11e-4 (limit 5e-2) |
| `tline/tline_freq` | Tolerance | pass | 57 | wave `Ic(T1) max` 1.69e-14 (limit 5e-2) |
| `tline/tline_ic` | Tolerance | pass | 24 | struct `run 1 time span` 2.21e-16 (limit 1e-3) |
| `tline/tline_inverter` | Tolerance | pass | 36 | wave `Ic(T2) max` 1.44e-14 (limit 5e-2) |
| `tline/tline_reflect` | Tolerance | pass | 93 | wave `I(C1) max` 8.36e-8 (limit 5e-2) |
| `urc/adv_urc_dc` | Tolerance | pass | 133 | wave `I(Vb) nrms` 5.97e-13 (limit 5e-3) |
| `urc/urc_ac` | Tolerance | pass | 179 | wave `I(U1#rhi1) nrms` 2.24e-13 (limit 5e-3) |
| `urc/urc_isperl` | Tolerance | pass | 141 | wave `I(U1#dlo1) max` 1.42e-2 (limit 5e-2) |
| `urc/urc_isperl_ac` | Tolerance | pass | 140 | op `V(b)` 3.93e-11 (limit 1e-3) |
| `urc/urc_tran` | Tolerance | pass | 180 | wave `I(U1#clo1) max` 6.48e-12 (limit 5e-2) |
| `vbic/caps_ac` | Tolerance | pass | 38 | op `Is(Q1)` 8.51e-7 (limit 1e-3) |
| `vbic/noise` | Tolerance | pass | 52 | wave `v(Q1.rs) nrms` 3.96e-8 (limit 5e-3) |
| `vbic/output_dc` | Tolerance | pass | 617 | wave `run 3 Ib(Q5) nrms` 2.18e-4 (limit 5e-3) |
| `vbic/pnp_dc` | Tolerance | pass | 145 | wave `run 2 Ib(Q1) nrms` 3.49e-5 (limit 5e-3) |
| `vbic/qco_tran` | KnownDiff | known-diff | 39 | wave `Ib(Q1) max` 7.72e-2 (limit 5e-2) |
| `vbic/switch_tran` | Tolerance | pass | 42 | wave `Is(Q1) max` 1.48e-2 (limit 5e-2) |
| `vbic/temp_dc` | Tolerance | pass | 97 | wave `run 3 Ib(Q1) max` 2.95e-4 (limit 5e-2) |
| `vdmos/ac` | Tolerance | pass | 47 | op `Id(M2)` 2.37e-10 (limit 1e-3) |
| `vdmos/binning` | Tolerance | pass | 14 | op `I(Vd)` 1.78e-16 (limit 1e-3) |
| `vdmos/breakdown` | Tolerance | pass | 79 | wave `run 3 Is(M3) max` 5.13e-4 (limit 5e-2) |
| `vdmos/breakdown_limit` | Tolerance | pass | 27 | wave `Is(M2) nrms` 7.50e-8 (limit 5e-3) |
| `vdmos/buck_fine_step` | Tolerance | pass | 12 | wave `V(sw) nrms` 2.17e-3 (limit 2e-2) |
| `vdmos/caps_temp_ac` | Tolerance | pass | 121 | op `Id(M3)` 4.22e-4 (limit 1e-3) |
| `vdmos/geometry` | Tolerance | pass | 39 | wave `Is(M1) nrms` 3.37e-9 (limit 5e-3) |
| `vdmos/noise` | Tolerance | pass | 96 | wave `run 2 v(M1.rg) nrms` 3.50e-8 (limit 5e-3) |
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
