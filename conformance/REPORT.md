# TurboSpice conformance report

Simulator: `tspice-session`

| Feature | Tests | Pass | Fail | Known-diff | Error | Skipped | Pass % |
|---|---:|---:|---:|---:|---:|---:|---:|
| analysis | 19 | 19 | 0 | 0 | 0 | 0 | 100% |
| behavioral | 21 | 19 | 0 | 2 | 0 | 0 | 90% |
| bjt | 10 | 10 | 0 | 0 | 0 | 0 | 100% |
| bsim1 | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| bsim2 | 4 | 4 | 0 | 0 | 0 | 0 | 100% |
| bsim3 | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| bsim4 | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| bsimsoi | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| controlled | 3 | 3 | 0 | 0 | 0 | 0 | 100% |
| coverage | 802 | 766 | 0 | 36 | 0 | 0 | 96% |
| devices | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| diode | 8 | 7 | 0 | 1 | 0 | 0 | 88% |
| ekv | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| fra | 7 | 7 | 0 | 0 | 0 | 0 | 100% |
| hisimhv | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| ic | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| igbt | 9 | 9 | 0 | 0 | 0 | 0 | 100% |
| jfet | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| kicad | 2 | 2 | 0 | 0 | 0 | 0 | 100% |
| library | 344 | 337 | 0 | 7 | 0 | 0 | 98% |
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
| timestep | 27 | 27 | 0 | 0 | 0 | 0 | 100% |
| tline | 8 | 8 | 0 | 0 | 0 | 0 | 100% |
| urc | 5 | 5 | 0 | 0 | 0 | 0 | 100% |
| vbic | 7 | 6 | 0 | 1 | 0 | 0 | 86% |
| vdmos | 20 | 20 | 0 | 0 | 0 | 0 | 100% |
| **total** | 1555 | 1507 | 0 | 48 | 0 | 0 | 97% |

## Failures and known differences

### `behavioral/adev_trise_inertial` (KnownDiff, known-diff)

Known difference: LTspice rejects output pulses shorter than Td (inertial delay) also when Trise is given: the 0.5 and 1.5 ns overlaps give no output pulse, 2.5 and 4 ns do; tspice passes all four with Trise (without Trise both engines reject the short ones). See re/docs/spec/answers.md

- wave `V(y1) nrms`: error 2.354e11 > limit 5.0e-3. nrms 2.354e11, max 1.000e12 (scale 1.0000e-12, 3057 pts)
- wave `V(y1) max`: error 1.000e12 > limit 5.0e-2. nrms 2.354e11, max 1.000e12 (scale 1.0000e-12, 3057 pts)
- wave `V(y2) nrms`: error 2.354e11 > limit 5.0e-3. nrms 2.354e11, max 1.000e12 (scale 1.0000e-12, 3057 pts)
- wave `V(y2) max`: error 1.000e12 > limit 5.0e-2. nrms 2.354e11, max 1.000e12 (scale 1.0000e-12, 3057 pts)
- meas `m1`: error 1.000e9 > limit 1.0e-3. ours 0.9999999999632929+0i vs LTspice 0+0i
- meas `m2`: error 1.000e9 > limit 1.0e-3. ours 0.9999999999633185+0i vs LTspice 0+0i

### `behavioral/bsrc_noise_sense_only` (KnownDiff, known-diff)

Known difference: LTspice leaves out the thermal noise of Rn, whose node nz is connected to nothing but Rn and is only read inside the B-source expression (V(onoise) 4.07e-9 = Rf alone); turbo-spice includes it (5.76e-9). With an E source on nz both include it (see re/docs/spec/answers.md)

- wave `v(onoise) nrms`: error 4.142e-1 > limit 5.0e-3. nrms 4.142e-1, max 4.142e-1 (scale 4.0714e-9, 11 pts)
- wave `v(onoise) max`: error 4.142e-1 > limit 5.0e-2. nrms 4.142e-1, max 4.142e-1 (scale 4.0714e-9, 11 pts)
- struct `raw vectors`: error inf > limit 0.0e0. ours [frequency:frequency gain:gain v(Rn):voltage v(Rf):voltage v(onoise):voltage v(inoise):voltage] vs LTspice [frequency:frequency gain:gain v(Rf):voltage v(onoise):voltage v(inoise):voltage]
- meas `on`: error 3.325e-1 > limit 1.0e-3. ours 0.000000005757792754589211+0i vs LTspice 0.000000004071374153992728+0i

### `coverage/directives/expr_bsrc_random` (KnownDiff, known-diff)

Known difference: rand()/random()/white() generator differs from LTspice (rand(0)=0.5 in LTspice)

- wave `V(r1) nrms`: error 3.504e-1 > limit 5.0e-3. nrms 3.504e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r1) max`: error 5.421e-1 > limit 5.0e-2. nrms 3.504e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r2) nrms`: error 3.233e-1 > limit 5.0e-3. nrms 3.233e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r2) max`: error 5.421e-1 > limit 5.0e-2. nrms 3.233e-1, max 5.421e-1 (scale 8.4561e-1, 269 pts)
- wave `V(r3) nrms`: error 6.103e-1 > limit 5.0e-3. nrms 6.103e-1, max 1.042e0 (scale 4.3953e-1, 269 pts)
- wave `V(r3) max`: error 1.042e0 > limit 5.0e-2. nrms 6.103e-1, max 1.042e0 (scale 4.3953e-1, 269 pts)
- op `V(r1)`: error 7.666e-1 > limit 1.0e-3. ours 0.8833108082136426+0i vs LTspice 0.5+0i
- op `V(r2)`: error 7.666e-1 > limit 1.0e-3. ours 0.8833108082136426+0i vs LTspice 0.5+0i
- op `V(r3)`: error 3.833e8 > limit 1.0e-3. ours 0.3833108082136426+0i vs LTspice 0+0i

### `coverage/directives/machine_counter` (KnownDiff, known-diff)

Known difference: small-diff: .machine runs, but the time point that first sees a rule condition true lands a few ps from LTspice's (its step-rejection threshold near a rule crossing grows with t and is not reproduced), so the output edge is one point off

- wave `V(o) nrms`: error 5.591e-3 > limit 5.0e-3. nrms 5.591e-3, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `V(o) max`: error 1.000e0 > limit 5.0e-2. nrms 5.591e-3, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `V(s) max`: error 1.000e0 > limit 5.0e-2. nrms 8.224e-5, max 1.000e0 (scale 2.0000e-3, 1536 pts)
- wave `I(R1) nrms`: error 5.591e-3 > limit 5.0e-3. nrms 5.591e-3, max 1.000e0 (scale 2.0000e-6, 1536 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 5.591e-3, max 1.000e0 (scale 2.0000e-6, 1536 pts)
- wave `I(R2) max`: error 1.000e0 > limit 5.0e-2. nrms 8.224e-5, max 1.000e0 (scale 2.0000e-6, 1536 pts)

### `coverage/directives/machine_state_out` (KnownDiff, known-diff)

Known difference: small-diff: .machine runs, but the time point that first sees a rule condition true lands a few ps from LTspice's (its step-rejection threshold near a rule crossing grows with t and is not reproduced), so the output edge is one point off

- wave `V(o) max`: error 1.000e0 > limit 5.0e-2. nrms 3.631e-5, max 1.000e0 (scale 1.0000e-3, 168 pts)
- wave `I(R1) max`: error 1.000e0 > limit 5.0e-2. nrms 3.631e-5, max 1.000e0 (scale 1.0000e-6, 168 pts)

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

Known difference: wrong-result: one B3SOI parameter group of the sweep differs (I(Vd) up to 100% at the 0.5 uA scale)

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

Known difference: wrong-result: one BSIM1 parameter group of the sweep differs (bulk current I(Vb) 6% at the nA scale)

- wave `run 1 I(Vb) nrms`: error 3.040e-2 > limit 5.0e-3. nrms 3.040e-2, max 6.081e-2 (scale 9.8671e-10, 4 pts)
- wave `run 1 I(Vb) max`: error 6.081e-2 > limit 5.0e-2. nrms 3.040e-2, max 6.081e-2 (scale 9.8671e-10, 4 pts)
- wave `run 1 I(Vd) nrms`: error 5.728e-1 > limit 5.0e-3. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)
- wave `run 1 I(Vd) max`: error 1.000e0 > limit 5.0e-2. nrms 5.728e-1, max 1.000e0 (scale 4.7684e-7, 4 pts)

### `coverage/models/bsim2/bsim2_ac` (KnownDiff, known-diff)

Known difference: wrong-result: BSIM2 bulk AC current I(Vb) 72% off (fA scale)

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
- op `I(Rc)`: error 1.063e-3 > limit 1.0e-3. ours 0.0000002487219676794439+0i vs LTspice 0.00000024898778075765906+0i
- op `I(Vcc)`: error 1.063e-3 > limit 1.0e-3. ours -0.0000002487219676715266+0i vs LTspice -0.00000024898778075432837+0i
- op `Ic(Z1)`: error 1.063e-3 > limit 1.0e-3. ours 0.000000248721969115343+0i vs LTspice 0.00000024898778197477955+0i
- op `Id(m1:Z1)`: error 4.429e-2 > limit 1.0e-3. ours 0.000000000019786039171000316+0i vs LTspice -0.00000000002563656931367564+0i
- op `Ie(Z1)`: error 1.063e-3 > limit 1.0e-3. ours -0.0000002487219691107311+0i vs LTspice -0.0000002489877819747795+0i
- op `Is(m1:Z1)`: error 4.429e-2 > limit 1.0e-3. ours -0.000000000019786039171000316+0i vs LTspice 0.00000000002563656931367564+0i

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

- wave `V(dbase) nrms`: error 2.808e-2 > limit 2.0e-2. nrms 2.808e-2, max 4.500e-2 (scale 5.0155e0, 1063 pts)
- wave `V(dtox0) nrms`: error 7.425e-2 > limit 2.0e-2. nrms 7.425e-2, max 3.680e-1 (scale 6.1182e0, 1063 pts)
- wave `V(dtox1) nrms`: error 2.595e-2 > limit 2.0e-2. nrms 2.595e-2, max 1.779e-1 (scale 5.6183e0, 1063 pts)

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

- wave `V(dbase) nrms`: error 2.808e-2 > limit 2.0e-2. nrms 2.808e-2, max 4.500e-2 (scale 5.0155e0, 1063 pts)
- wave `V(dtox0) nrms`: error 7.425e-2 > limit 2.0e-2. nrms 7.425e-2, max 3.680e-1 (scale 6.1182e0, 1063 pts)
- wave `V(dtox1) nrms`: error 2.595e-2 > limit 2.0e-2. nrms 2.595e-2, max 1.779e-1 (scale 5.6183e0, 1063 pts)

### `coverage/models/mos6/mos6_tran_tox` (KnownDiff, known-diff)

Known difference: wrong-result: MOS6 Meyer transient with tox: a single device leaves LTspice's grid at the first edge step (h 5.524492e-11 vs 5.524474e-11, then V 1e-5 apart) whatever the predictor or the set of charges in the step control; the four-device bench then drifts

- wave `V(dtox0) nrms`: error 2.640e-1 > limit 2.0e-2. nrms 2.640e-1, max 5.677e-1 (scale 6.9501e0, 1088 pts)
- wave `V(dtox1) nrms`: error 1.220e-1 > limit 2.0e-2. nrms 1.220e-1, max 2.618e-1 (scale 5.8691e0, 1088 pts)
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

Known difference: small-diff: source current Is(J1)/Is(Z1) at exactly Vds=0 differs (LTspice 2.9 mA/7.7 mA, ours 0)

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
- wave `I(V1) nrms`: error 7.724e-3 > limit 5.0e-3. nrms 7.724e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)
- wave `I(V1) max`: error 5.787e-1 > limit 5.0e-2. nrms 7.724e-3, max 5.787e-1 (scale 1.7064e-1, 1118 pts)

### `library/BSS123` (KnownDiff, known-diff)

Known difference: VDMOS capacitance ramps: with Cgd, Cgs and the series resistances together the drain and gate currents differ from LTspice's by 0.3-9 % (each capacitance alone agrees; docs/parity/engine-todo.md)

- wave `I(Vgi) nrms`: error 5.791e-3 > limit 5.0e-3. nrms 5.791e-3, max 1.091e-1 (scale 8.0608e-5, 1096 pts)
- wave `I(Vgi) max`: error 1.091e-1 > limit 5.0e-2. nrms 5.791e-3, max 1.091e-1 (scale 8.0608e-5, 1096 pts)
- meas `igr`: error 6.845e-3 > limit 1.0e-3. ours 0.000003402751637906426+0i vs LTspice 0.0000034262111815979135+0i
- meas `idr`: error 3.405e-3 > limit 1.0e-3. ours -0.000007006003998618648+0i vs LTspice -0.000007029945577622685+0i
- meas `igi`: error 6.819e-3 > limit 1.0e-3. ours -0.0000730641048222545+0i vs LTspice -0.00007356578612601385+0i

### `library/C3M0065090D` (KnownDiff, known-diff)

Known difference: VDMOS capacitance ramps: with Cgd, Cgs and the series resistances together the drain and gate currents differ from LTspice's by 0.3-9 % (each capacitance alone agrees; docs/parity/engine-todo.md)

- meas `idr`: error 6.352e-3 > limit 1.0e-3. ours -0.00006552855977385791+0i vs LTspice -0.00006511497081560183+0i

### `library/C3M0280090D` (KnownDiff, known-diff)

Known difference: VDMOS capacitance ramps: with Cgd, Cgs and the series resistances together the drain and gate currents differ from LTspice's by 0.3-9 % (each capacitance alone agrees; docs/parity/engine-todo.md)

- meas `idr`: error 8.666e-2 > limit 1.0e-3. ours -0.0000265258870511568+0i vs LTspice -0.00002904292606538256+0i
- meas `coss`: error 2.446e-3 > limit 1.0e-3. ours 0.0000000000265258870511568+0i vs LTspice 0.00000000002904292606538256+0i

### `library/EPC2001C` (KnownDiff, known-diff)

Known difference: VDMOS capacitance ramps: with Cgd, Cgs and the series resistances together the drain and gate currents differ from LTspice's by 0.3-9 % (each capacitance alone agrees; docs/parity/engine-todo.md)

- wave `I(Vgi) max`: error 3.989e-1 > limit 5.0e-2. nrms 2.293e-3, max 3.989e-1 (scale 7.7013e-4, 1101 pts)

### `library/LM4040-2.5` (KnownDiff, known-diff)

Known difference: between 1 and 40 uA tspice stops Newton on the voltage test while the steep B-source currents still miss KCL by up to 60 uA (V(k) 2.4999 V at 1 uA, LTspice 2.11 V); docs/parity/engine-todo.md

- wave `V(k) max`: error 1.551e-1 > limit 5.0e-2. nrms 4.536e-3, max 1.551e-1 (scale 2.5037e0, 20001 pts)

### `library/LM4040-4.1` (KnownDiff, known-diff)

Known difference: between 1 and 40 uA tspice stops Newton on the voltage test while the steep B-source currents still miss KCL by up to 60 uA (V(k) 2.4999 V at 1 uA, LTspice 2.11 V); docs/parity/engine-todo.md

- wave `V(k) max`: error 1.571e-1 > limit 5.0e-2. nrms 4.823e-3, max 1.571e-1 (scale 4.1003e0, 20001 pts)

### `library/LM4040-5.0` (KnownDiff, known-diff)

Known difference: between 1 and 40 uA tspice stops Newton on the voltage test while the steep B-source currents still miss KCL by up to 60 uA (V(k) 2.4999 V at 1 uA, LTspice 2.11 V); docs/parity/engine-todo.md

- wave `V(k) max`: error 1.616e-1 > limit 5.0e-2. nrms 2.954e-3, max 1.616e-1 (scale 5.0050e0, 20001 pts)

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
| `behavioral/adev_counter` | Tolerance | pass | 21 | wave `V(p2) nrms` 3.74e-2 (limit 5e-2) |
| `behavioral/adev_flop_op` | Tolerance | pass | 75 | op `I7(A6)` 2.22e-7 (limit 1e-3) |
| `behavioral/adev_ota_limits` | Tolerance | pass | 9 | wave `V(o3) nrms` 6.32e-5 (limit 5e-3) |
| `behavioral/adev_ota_noise` | Tolerance | pass | 45 | wave `v(R2) nrms` 3.72e-8 (limit 5e-3) |
| `behavioral/adev_phasedet` | Tolerance | pass | 27 | wave `V(r) max` 8.39e-5 (limit 5e-2) |
| `behavioral/adev_srflop_schmitt` | Tolerance | pass | 24 | wave `V(e) nrms` 3.64e-10 (limit 3e-2) |
| `behavioral/adev_threshold` | Tolerance | pass | 44 | op `V(o6)` 4.75e-8 (limit 1e-3) |
| `behavioral/adev_trise_ac` | Tolerance | pass | 88 | op `V(o3)` 1.00e-9 (limit 1e-3) |
| `behavioral/adev_trise_inertial` | KnownDiff | known-diff | 19 | wave `V(y1) max` 1.00e12 (limit 5e-2) |
| `behavioral/adev_trise_load` | Tolerance | pass | 84 | wave `I(R6) max` 1.84e-2 (limit 5e-2) |
| `behavioral/bsrc_ac_dynamic` | Tolerance | pass | 65 | wave `V(dl) nrms` 3.89e-15 (limit 5e-3) |
| `behavioral/bsrc_dc` | Tolerance | pass | 17 | wave `I(R1) nrms` 1.59e-4 (limit 5e-3) |
| `behavioral/bsrc_idtmod` | Tolerance | pass | 12 | wave `V(f) nrms` 1.74e-4 (limit 5e-3) |
| `behavioral/bsrc_noise_sense_only` | KnownDiff | known-diff | 5 | struct `raw vectors` inf (limit 0e0) |
| `behavioral/bsrc_power` | Tolerance | pass | 27 | wave `V(c) nrms` 1.34e-5 (limit 5e-3) |
| `behavioral/bsrc_quasistatic` | Tolerance | pass | 45 | wave `I(R3) max` 4.40e-3 (limit 5e-2) |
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
| `controlled/g_table_forms` | Tolerance | pass | 54 | wave `V(g2) nrms` 8.52e-4 (limit 5e-3) |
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
| `coverage/directives/expr_bsrc_idtmod` | Tolerance | pass | 9 | wave `V(im) max` 7.86e-9 (limit 5e-2) |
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
| `coverage/directives/expr_meas_table` | Tolerance | pass | 14 | wave `V(in) nrms` 5.89e-17 (limit 5e-3) |
| `coverage/directives/expr_meas_trig` | Tolerance | pass | 23 | meas `t1` 1.99e-16 (limit 1e-3) |
| `coverage/directives/expr_meas_wave` | Tolerance | pass | 31 | wave `V(in) nrms` 5.89e-17 (limit 5e-3) |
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
| `coverage/directives/ic_op` | Tolerance | pass | 30 | wave `I(C1) max` 3.42e-9 (limit 5e-2) |
| `coverage/directives/ic_subckt_node` | Tolerance | pass | 12 | wave `I(V1) nrms` 3.24e-13 (limit 5e-3) |
| `coverage/directives/ic_vdiff` | Tolerance | pass | 36 | wave `I(C1) max` 1.69e-8 (limit 5e-2) |
| `coverage/directives/include_lib` | Tolerance | pass | 9 | op `I(D1)` 2.24e-7 (limit 1e-3) |
| `coverage/directives/ind_flux_rser` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/keepnode_backanno` | Tolerance | pass | 17 | op `V(b)` 1.67e-16 (limit 1e-3) |
| `coverage/directives/lib_squote` | Tolerance | pass | 4 | op `I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/lib_step` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/loadbias` | Tolerance | pass | 10 | op `I(B1)` 6.80e-14 (limit 1e-3) |
| `coverage/directives/machine_abbrev` | Tolerance | pass | 27 | wave `V(q) nrms` 1.78e-8 (limit 5e-3) |
| `coverage/directives/machine_counter` | KnownDiff | known-diff | 27 | wave `I(R2) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/machine_min` | Tolerance | pass | 9 | wave `V(o) max` 5.60e-8 (limit 5e-2) |
| `coverage/directives/machine_state_out` | KnownDiff | known-diff | 15 | wave `I(R1) max` 1.00e0 (limit 5e-2) |
| `coverage/directives/meas_dc` | Tolerance | pass | 17 | meas `ig` 5.26e-7 (limit 1e-3) |
| `coverage/directives/meas_op` | Tolerance | pass | 9 | meas `pp` 0.00e0 (limit 1e-3) |
| `coverage/directives/meas_td_exact` | Tolerance | pass | 15 | wave `I(V1) nrms` 2.56e-11 (limit 5e-3) |
| `coverage/directives/meas_tf` | Tolerance | pass | 11 | meas `g` 0.00e0 (limit 1e-3) |
| `coverage/directives/meas_tf_hash` | Tolerance | pass | 10 | struct `op.raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/meas_tran_forms` | Tolerance | pass | 31 | meas `d1` 1.47e-9 (limit 1e-3) |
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
| `coverage/directives/opt_cshunt` | Tolerance | pass | 18 | wave `I(V1) nrms` 2.76e-8 (limit 5e-3) |
| `coverage/directives/opt_cshuntintern` | Tolerance | pass | 18 | wave `I(R1) nrms` 4.87e-5 (limit 5e-3) |
| `coverage/directives/opt_defwl` | Tolerance | pass | 15 | op `I(V3)` 5.90e-16 (limit 1e-3) |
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
| `coverage/directives/opt_thev_induc` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/opt_tolerances` | Tolerance | pass | 27 | wave `I(C1) max` 3.32e-3 (limit 5e-2) |
| `coverage/directives/opt_topologycheck0` | Tolerance | pass | 10 | op `I(V1)` 5.00e-13 (limit 1e-3) |
| `coverage/directives/opt_topologycheck0_isrc` | Tolerance | pass | 18 | op `I(V2)` 1.50e-12 (limit 1e-3) |
| `coverage/directives/param_step_expr` | Tolerance | pass | 13 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/save_multi` | Tolerance | pass | 12 | wave `I(C1) nrms` 2.61e-12 (limit 5e-3) |
| `coverage/directives/savebias_run` | Tolerance | pass | 6 | op `V(b)` 5.57e-8 (limit 1e-3) |
| `coverage/directives/step_dc` | Tolerance | pass | 21 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/step_dec` | Tolerance | pass | 43 | op `run 1 I(V1)` 1.19e-15 (limit 1e-3) |
| `coverage/directives/step_file` | Tolerance | pass | 25 | op `run 2 I(V1)` 1.45e-13 (limit 1e-3) |
| `coverage/directives/step_lin` | Tolerance | pass | 25 | op `run 4 V(out)` 1.94e-16 (limit 1e-3) |
| `coverage/directives/step_list_sorted` | Tolerance | pass | 40 | wave `run 2 I(V1) max` 1.63e-16 (limit 5e-2) |
| `coverage/directives/step_meas` | Tolerance | pass | 49 | meas `t50 step 1` 1.34e-12 (limit 1e-3) |
| `coverage/directives/step_model` | Tolerance | pass | 13 | op `run 1 I(D1)` 5.33e-6 (limit 1e-3) |
| `coverage/directives/step_nested3` | Tolerance | pass | 61 | wave `run 5 V(in) nrms` 1.38e-16 (limit 5e-3) |
| `coverage/directives/step_oct` | Tolerance | pass | 49 | op `run 4 V(out)` 2.13e-16 (limit 1e-3) |
| `coverage/directives/step_source` | Tolerance | pass | 22 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/directives/step_temp` | Tolerance | pass | 17 | op `run 4 I(D1)` 3.38e-5 (limit 1e-3) |
| `coverage/directives/subckt_ic` | Tolerance | pass | 36 | wave `Ix(x2:out) max` 5.65e-8 (limit 5e-2) |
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
| `coverage/directives/tran_convreport` | Tolerance | pass | 18 | wave `I(C1) max` 4.85e-10 (limit 5e-2) |
| `coverage/directives/tran_meas_tstart` | Tolerance | pass | 21 | meas `av` 5.97e-13 (limit 1e-3) |
| `coverage/directives/tran_modifiers_mixed` | Tolerance | pass | 12 | wave `I(V1) max` 4.00e-9 (limit 5e-2) |
| `coverage/directives/tran_onearg` | Tolerance | pass | 18 | wave `I(C1) max` 1.82e-11 (limit 5e-2) |
| `coverage/directives/tran_startup` | Tolerance | pass | 27 | wave `I(I1) max` 4.00e-9 (limit 5e-2) |
| `coverage/directives/tran_tstart` | Tolerance | pass | 18 | wave `I(C1) nrms` 1.92e-14 (limit 5e-3) |
| `coverage/directives/tran_tstep0` | Tolerance | pass | 18 | wave `I(C1) nrms` 5.98e-11 (limit 5e-3) |
| `coverage/directives/tran_uic` | Tolerance | pass | 26 | wave `I(L1) nrms` 4.88e-5 (limit 5e-3) |
| `coverage/directives/tran_uic_vsrc` | Tolerance | pass | 12 | wave `I(V1) max` 4.00e-9 (limit 5e-2) |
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
| `coverage/elements/b_ic_ddt` | Tolerance | pass | 19 | wave `I(R1) max` 4.39e-9 (limit 5e-2) |
| `coverage/elements/b_ic_tran` | Tolerance | pass | 29 | wave `I(R1) nrms` 2.46e-10 (limit 5e-3) |
| `coverage/elements/b_laplace_ac` | Tolerance | pass | 25 | meas `m1` 1.57e-16 (limit 1e-3) |
| `coverage/elements/b_laplace_tran` | Tolerance | pass | 24 | meas `v3` 9.45e-4 (limit 1e-3) |
| `coverage/elements/b_p_sweep` | Tolerance | pass | 7 | wave `I(V1) nrms` 4.28e-17 (limit 5e-3) |
| `coverage/elements/b_p_sweep2` | Tolerance | pass | 7 | wave `I(V1) nrms` 4.30e-17 (limit 5e-3) |
| `coverage/elements/b_tripdv` | Tolerance | pass | 19 | wave `V(o) max` 7.34e-8 (limit 5e-2) |
| `coverage/elements/c_floating_isrc` | Tolerance | pass | 4 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/c_ic_tran` | Tolerance | pass | 42 | meas `a1` 1.00e-6 (limit 1e-3) |
| `coverage/elements/c_lser_rlshunt` | Tolerance | pass | 29 | meas `b2` 2.02e-4 (limit 1e-3) |
| `coverage/elements/c_parasitics_ac` | Tolerance | pass | 25 | wave `V(b) nrms` 5.37e-15 (limit 5e-3) |
| `coverage/elements/c_q_expr` | Tolerance | pass | 30 | wave `I(R1) max` 8.69e-10 (limit 5e-2) |
| `coverage/elements/c_q_m` | Tolerance | pass | 29 | wave `I(C3) max` 2.06e-10 (limit 5e-2) |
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
| `coverage/elements/i_waveforms` | Tolerance | pass | 57 | wave `V(f) max` 4.41e-4 (limit 5e-2) |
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
| `coverage/elements/p_cpl` | Tolerance | pass | 35 | meas `v1` 2.93e-9 (limit 1e-3) |
| `coverage/elements/q_instance` | Tolerance | pass | 45 | op `Ic(Q5)` 1.39e-6 (limit 1e-3) |
| `coverage/elements/q_mult` | Tolerance | pass | 11 | op `V(e1)` 1.15e-6 (limit 1e-3) |
| `coverage/elements/r_tc_temp` | Tolerance | pass | 7 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/r_values` | Tolerance | pass | 9 | struct `raw vectors` 0.00e0 (limit 0e0) |
| `coverage/elements/s_switch` | KnownDiff | known-diff | 62 | wave `V(o1) nrms` 1.87e-2 (limit 5e-3) |
| `coverage/elements/t_tline` | Tolerance | pass | 36 | wave `I(R2) max` 1.82e-14 (limit 5e-2) |
| `coverage/elements/t_tline_fnl` | Tolerance | pass | 34 | wave `Id(T1) nrms` 6.52e-17 (limit 5e-3) |
| `coverage/elements/u_urc` | Tolerance | pass | 125 | wave `I(U1#rhi1) nrms` 1.00e-8 (limit 5e-3) |
| `coverage/elements/uic_vsrc_current` | Tolerance | pass | 12 | meas `i1` 2.91e-7 (limit 1e-3) |
| `coverage/elements/v_exp_defaults` | Tolerance | pass | 14 | wave `V(b) max` 2.22e-3 (limit 5e-2) |
| `coverage/elements/v_exp_sffm` | Tolerance | pass | 24 | wave `V(c) nrms` 2.65e-11 (limit 5e-3) |
| `coverage/elements/v_pulse_forms` | Tolerance | pass | 46 | meas `a2` 2.16e-15 (limit 1e-3) |
| `coverage/elements/v_pulse_halfsine` | Tolerance | pass | 14 | meas `a1` 2.56e-4 (limit 1e-3) |
| `coverage/elements/v_pulse_overlap` | Tolerance | pass | 15 | wave `V(a) nrms` 7.30e-15 (limit 5e-3) |
| `coverage/elements/v_pwl_file` | Tolerance | pass | 23 | meas `b1` 1.67e-15 (limit 1e-3) |
| `coverage/elements/v_pwl_forms` | Tolerance | pass | 66 | meas `d1` 7.77e-16 (limit 1e-3) |
| `coverage/elements/v_pwl_repeat0` | Tolerance | pass | 24 | meas `e1` 6.55e-15 (limit 1e-3) |
| `coverage/elements/v_rser_cpar_ac` | Tolerance | pass | 23 | meas `m1` 1.11e-16 (limit 1e-3) |
| `coverage/elements/v_rser_cpar_tran` | Tolerance | pass | 14 | meas `a1` 1.11e-13 (limit 1e-3) |
| `coverage/elements/v_sine_forms` | Tolerance | pass | 44 | meas `a1` 2.61e-12 (limit 1e-3) |
| `coverage/elements/v_startup` | Tolerance | pass | 14 | meas `a1` 1.78e-16 (limit 1e-3) |
| `coverage/elements/v_trigger` | Tolerance | pass | 31 | wave `V(b) max` 1.27e-13 (limit 5e-2) |
| `coverage/elements/v_wavefile` | Tolerance | pass | 33 | wave `V(a) nrms` 1.58e-15 (limit 5e-3) |
| `coverage/elements/w_csw` | Tolerance | pass | 29 | wave `I(W1) max` 5.23e-9 (limit 5e-2) |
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
| `coverage/models/b3soi/b3soi_dcauto2` | Tolerance | pass | 3921 | wave `run 1 Is(Mdvt10) nrms` 1.25e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto3` | Tolerance | pass | 3921 | wave `run 2 Is(Mlalpha01) nrms` 3.81e-4 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto4` | Tolerance | pass | 3921 | wave `run 2 Is(Mlbjt02) nrms` 4.94e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto5` | Tolerance | pass | 3921 | wave `run 2 Is(Mlisdif2) nrms` 4.52e-6 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto6` | Tolerance | pass | 3921 | wave `run 3 Is(Mluc2) nrms` 6.40e-5 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto7` | Tolerance | pass | 3921 | wave `run 2 Is(Mndiode0) nrms` 4.33e-7 (limit 5e-3) |
| `coverage/models/b3soi/b3soi_dcauto8` | Tolerance | pass | 3921 | wave `run 2 Is(Mpalpha01) nrms` 8.97e-4 (limit 5e-3) |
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
| `coverage/models/bsim3/bsim3_temp1` | Tolerance | pass | 925 | wave `run 2 I(Vd) nrms` 9.54e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp2` | Tolerance | pass | 853 | wave `run 2 I(Vd) nrms` 8.33e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_temp3` | Tolerance | pass | 205 | wave `run 3 I(Vd) nrms` 3.02e-16 (limit 5e-3) |
| `coverage/models/bsim3/bsim3_tran_capmod` | Tolerance | pass | 27 | wave `V(gcapmod1) max` 1.12e-4 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_cgso` | Tolerance | pass | 27 | wave `V(gcgso2) max` 6.64e-5 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_cj` | Tolerance | pass | 27 | wave `V(gcj2) max` 2.23e-4 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_nqsmod` | Tolerance | pass | 27 | wave `V(gnqsmod1) max` 1.66e-6 (limit 5e-2) |
| `coverage/models/bsim3/bsim3_tran_xpart` | Tolerance | pass | 27 | wave `V(gxpart2) max` 1.42e-6 (limit 5e-2) |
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
| `coverage/models/cap/cap_tran_c` | Tolerance | pass | 15 | wave `V(nc0) nrms` 5.06e-13 (limit 5e-3) |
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
| `coverage/models/csw/csw_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ipon` | Tolerance | pass | 9 | wave `V(nipon0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_it` | Tolerance | pass | 15 | wave `V(nit0) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_roff` | Tolerance | pass | 15 | wave `V(nroff2) nrms` 1.17e-10 (limit 2e-2) |
| `coverage/models/csw/csw_tran_ron` | Tolerance | pass | 15 | wave `V(nron0) nrms` 1.17e-10 (limit 2e-2) |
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
| `coverage/models/diode/diode_tran_ipic` | Tolerance | pass | 15 | wave `V(nipic1) max` 1.57e-3 (limit 5e-2) |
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
| `coverage/models/ekv/ekv_dcauto2` | Tolerance | pass | 1137 | wave `run 2 Is(Mtnom1) nrms` 2.50e-4 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_ac` | Tolerance | pass | 62 | wave `I(Vb) nrms` 1.79e-3 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dc` | Tolerance | pass | 61 | wave `run 3 I(Vd) nrms` 8.69e-9 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto1` | Tolerance | pass | 49 | wave `run 2 I(Vg) nrms` 2.76e-4 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto10` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 7.12e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto11` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.21e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto12` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 3.22e-11 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto13` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.18e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto14` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.12e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto15` | Tolerance | pass | 49 | wave `run 4 I(Vd) nrms` 1.26e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto2` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.25e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto3` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 2.91e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto4` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.10e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto5` | Tolerance | pass | 49 | wave `run 4 I(Vd) nrms` 1.24e-8 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto6` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.13e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto7` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.26e-7 (limit 5e-3) |
| `coverage/models/hisimhv/hisimhv_dcauto8` | Tolerance | pass | 49 | wave `run 1 I(Vd) nrms` 1.16e-7 (limit 5e-3) |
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
| `coverage/models/igbt/igbt_tran_agd` | Tolerance | pass | 27 | wave `V(gagd2) max` 1.03e-2 (limit 5e-2) |
| `coverage/models/igbt/igbt_tran_cgs` | Tolerance | pass | 27 | wave `V(gbase) max` 4.12e-3 (limit 5e-2) |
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
| `coverage/models/ltra/ltra_tran_len` | Tolerance | pass | 15 | wave `V(olen0) nrms` 2.56e-7 (limit 5e-3) |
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
| `coverage/models/mos1/mos1_tran_tox` | Tolerance | pass | 27 | wave `V(dtox0) nrms` 2.68e-3 (limit 2e-2) |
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
| `coverage/models/mos2/mos2_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 7.43e-2 (limit 2e-2) |
| `coverage/models/mos2/mos2_tran_xqc` | Tolerance | pass | 27 | wave `V(dxqc2) nrms` 2.67e-6 (limit 2e-2) |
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
| `coverage/models/mos3/mos3_tran_theta` | Tolerance | pass | 27 | wave `V(dtheta2) nrms` 1.66e-8 (limit 2e-2) |
| `coverage/models/mos3/mos3_tran_tox` | KnownDiff | known-diff | 27 | wave `V(dtox0) nrms` 7.43e-2 (limit 2e-2) |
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
| `coverage/models/sw_oneway/sw_oneway_tran_epsilon` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ilimit` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ipmtol` | Tolerance | pass | 15 | wave `V(nipmtol1) nrms` 5.47e-5 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ipoff` | Tolerance | pass | 9 | wave `V(nipoff0) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_level` | Tolerance | pass | 15 | wave `V(nlevel1) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_roff` | Tolerance | pass | 15 | wave `V(nroff2) nrms` 1.23e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_ron` | Tolerance | pass | 15 | wave `V(nron0) nrms` 1.40e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vh` | Tolerance | pass | 15 | wave `V(nvh2) nrms` 1.86e-10 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vser` | Tolerance | pass | 15 | wave `V(nbase) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/sw_oneway/sw_oneway_tran_vt` | Tolerance | pass | 15 | wave `V(nvt0) nrms` 1.11e-12 (limit 2e-2) |
| `coverage/models/txl/txl_tran_c` | Tolerance | pass | 15 | wave `V(oc2) nrms` 8.91e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_g` | Tolerance | pass | 15 | wave `V(og2) nrms` 3.64e-9 (limit 5e-3) |
| `coverage/models/txl/txl_tran_iplength` | Tolerance | pass | 15 | wave `V(oiplength2) nrms` 1.55e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_l` | Tolerance | pass | 15 | wave `V(ol2) nrms` 7.11e-6 (limit 5e-3) |
| `coverage/models/txl/txl_tran_len` | Tolerance | pass | 15 | wave `V(olen2) nrms` 1.55e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_length` | Tolerance | pass | 15 | wave `V(olength2) nrms` 1.55e-7 (limit 5e-3) |
| `coverage/models/txl/txl_tran_r` | Tolerance | pass | 15 | wave `V(or2) nrms` 8.13e-10 (limit 5e-3) |
| `coverage/models/types/mesfet_vds0` | Tolerance | pass | 29 | wave `run 2 I(Vg) nrms` 4.85e-7 (limit 5e-3) |
| `coverage/models/types/types_bjt` | Tolerance | pass | 181 | wave `run 3 Ie(Q2) nrms` 5.31e-8 (limit 5e-3) |
| `coverage/models/types/types_bjt_lateral` | Tolerance | pass | 141 | wave `run 3 I(Vs) nrms` 6.13e-8 (limit 5e-3) |
| `coverage/models/types/types_bsim` | Tolerance | pass | 561 | wave `run 1 I(Vd) nrms` 6.88e-16 (limit 5e-3) |
| `coverage/models/types/types_diode` | Tolerance | pass | 9 | wave `I(D2) nrms` 1.83e-5 (limit 5e-3) |
| `coverage/models/types/types_igbt` | KnownDiff | known-diff | 351 | wave `run 4 Is(m1:Z1) max` 1.00e0 (limit 5e-2) |
| `coverage/models/types/types_jfet_mesfet` | KnownDiff | known-diff | 225 | wave `run 4 Is(Z1) max` 7.49e-1 (limit 5e-2) |
| `coverage/models/types/types_mos` | Tolerance | pass | 481 | wave `run 1 Id(MP6) nrms` 3.17e-7 (limit 5e-3) |
| `coverage/models/types/types_switch` | Tolerance | pass | 69 | wave `V(n4) nrms` 1.31e-2 (limit 2e-2) |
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
| `diode/trr_snap` | Tolerance | pass | 7 | wave `I(D1) max` 4.41e-2 (limit 5e-2) |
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
| `ic/ic_hold_tran` | Tolerance | pass | 18 | wave `I(R2) max` 7.99e-10 (limit 5e-2) |
| `ic/ic_mixed_tran` | Tolerance | pass | 39 | op `V(b)` 2.25e-10 (limit 1e-3) |
| `ic/ic_op` | Tolerance | pass | 23 | wave `I(C1) max` 5.30e-8 (limit 5e-2) |
| `ic/nodeset_latch` | Tolerance | pass | 19 | op `V(c1)` 6.01e-8 (limit 1e-3) |
| `ic/uic_discharge` | Tolerance | pass | 17 | wave `I(R1) max` 5.60e-8 (limit 5e-2) |
| `igbt/ac_on` | Tolerance | pass | 16 | op `Ic(Z1)` 4.33e-4 (limit 1e-3) |
| `igbt/crss_off` | Tolerance | pass | 10 | wave `run 1 I(Vg1) max` 4.00e-2 (limit 5e-2) |
| `igbt/dc_default` | Tolerance | pass | 21 | wave `run 1 Ic(Z1) max` 1.62e-2 (limit 5e-2) |
| `igbt/dc_params` | Tolerance | pass | 17 | wave `run 2 Ic(Z1) nrms` 7.22e-5 (limit 5e-3) |
| `igbt/gate_charge` | Tolerance | pass | 9 | meas `tq` 6.23e-5 (limit 1e-3) |
| `igbt/pigbt_area` | Tolerance | pass | 13 | wave `run 1 Ic(Z1) nrms` 1.77e-5 (limit 5e-3) |
| `igbt/temp` | Tolerance | pass | 19 | wave `run 1 Ic(Z1) max` 7.91e-4 (limit 5e-2) |
| `igbt/tran_inductive` | Tolerance | pass | 13 | op `I(L1)` 2.20e-3 (limit 5e-3) |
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
| `library/1N4732A` | Tolerance | pass | 29 | meas `ir` 7.04e-7 (limit 1e-3) |
| `library/1N4733A` | Tolerance | pass | 29 | op `V(ka)` 2.67e-7 (limit 1e-3) |
| `library/1N4734A` | Tolerance | pass | 29 | meas `ir` 3.05e-7 (limit 1e-3) |
| `library/1N4735A` | Tolerance | pass | 29 | op `V(ka)` 6.18e-8 (limit 1e-3) |
| `library/1N4736A` | Tolerance | pass | 29 | meas `ir` 8.85e-7 (limit 1e-3) |
| `library/1N4737A` | Tolerance | pass | 29 | meas `zzk` 5.65e-8 (limit 1e-3) |
| `library/1N4738A` | Tolerance | pass | 29 | meas `zzk` 5.65e-8 (limit 1e-3) |
| `library/1N4739A` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/1N4740A` | Tolerance | pass | 29 | meas `ir` 1.76e-6 (limit 1e-3) |
| `library/1N4741A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4742A` | Tolerance | pass | 29 | meas `ir` 2.97e-6 (limit 1e-3) |
| `library/1N4743A` | Tolerance | pass | 29 | meas `ir` 5.47e-7 (limit 1e-3) |
| `library/1N4744A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4745A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4746A` | Tolerance | pass | 29 | meas `ir` 1.75e-6 (limit 1e-3) |
| `library/1N4747A` | Tolerance | pass | 29 | meas `ir` 3.50e-6 (limit 1e-3) |
| `library/1N4748A` | Tolerance | pass | 29 | meas `ir` 3.49e-6 (limit 1e-3) |
| `library/1N4749A` | Tolerance | pass | 29 | meas `ir` 2.37e-7 (limit 1e-3) |
| `library/1N4750A` | Tolerance | pass | 29 | meas `zzk` 5.67e-8 (limit 1e-3) |
| `library/1N4751A` | Tolerance | pass | 29 | meas `ir` 2.39e-6 (limit 1e-3) |
| `library/1N4752A` | Tolerance | pass | 29 | meas `ir` 1.08e-6 (limit 1e-3) |
| `library/1N5408` | Tolerance | pass | 30 | meas `trr` 1.92e-4 (limit 1e-3) |
| `library/1N5711` | Tolerance | pass | 29 | wave `I(Vct) max` 3.03e-5 (limit 5e-2) |
| `library/1N5817` | Tolerance | pass | 31 | meas `ict` 1.10e-7 (limit 1e-3) |
| `library/1N5818` | Tolerance | pass | 31 | meas `ict` 1.25e-7 (limit 1e-3) |
| `library/1N5819` | Tolerance | pass | 31 | meas `ict` 1.13e-7 (limit 1e-3) |
| `library/1N5820` | Tolerance | pass | 32 | op `V(kb)` 2.14e-7 (limit 1e-3) |
| `library/1N5821` | Tolerance | pass | 32 | op `V(kb)` 1.43e-7 (limit 1e-3) |
| `library/1N5822` | Tolerance | pass | 29 | meas `ict` 1.30e-7 (limit 1e-3) |
| `library/1N914` | Tolerance | pass | 30 | meas `trr` 1.20e-4 (limit 1e-3) |
| `library/2N2222A` | Tolerance | pass | 78 | wave `V(cw) max` 2.26e-2 (limit 5e-2) |
| `library/2N2907A` | Tolerance | pass | 78 | wave `V(cw) max` 1.11e-2 (limit 5e-2) |
| `library/2N3055` | Tolerance | pass | 44 | meas `vbe` 5.16e-8 (limit 1e-3) |
| `library/2N3819` | Tolerance | pass | 21 | op `V(s3)` 8.86e-12 (limit 1e-3) |
| `library/2N3904` | Tolerance | pass | 78 | wave `V(cw) nrms` 4.81e-4 (limit 5e-3) |
| `library/2N3906` | Tolerance | pass | 78 | wave `V(cw) max` 8.40e-4 (limit 5e-2) |
| `library/2N4401` | Tolerance | pass | 78 | wave `V(cw) max` 1.06e-2 (limit 5e-2) |
| `library/2N4403` | Tolerance | pass | 78 | wave `V(cw) max` 6.75e-3 (limit 5e-2) |
| `library/2N4416` | Tolerance | pass | 21 | meas `gfs` 8.99e-11 (limit 1e-3) |
| `library/2N5401` | Tolerance | pass | 53 | op `V(ev)` 5.66e-8 (limit 1e-3) |
| `library/2N5457` | Tolerance | pass | 21 | op `V(s3)` 1.06e-10 (limit 1e-3) |
| `library/2N5458` | Tolerance | pass | 21 | op `V(s3)` 8.42e-11 (limit 1e-3) |
| `library/2N5459` | Tolerance | pass | 21 | op `V(s3)` 1.89e-11 (limit 1e-3) |
| `library/2N5460` | Tolerance | pass | 21 | meas `gfs` 9.63e-11 (limit 1e-3) |
| `library/2N5484` | Tolerance | pass | 21 | op `V(s3)` 1.44e-10 (limit 1e-3) |
| `library/2N5551` | Tolerance | pass | 53 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/2N7000` | Tolerance | pass | 56 | wave `I(Vgi) max` 4.62e-3 (limit 5e-2) |
| `library/2N7002` | Tolerance | pass | 56 | wave `I(Vgi) max` 3.81e-3 (limit 5e-2) |
| `library/4N35` | Tolerance | pass | 14 | meas `ton` 4.26e-6 (limit 1e-3) |
| `library/6N137` | Tolerance | pass | 22 | meas `tplh` 1.85e-3 (limit 1e-2) |
| `library/74HC00` | Tolerance | pass | 17 | edge `V(y)` 1.04e-4 (limit 5e-4) |
| `library/74HC02` | Tolerance | pass | 17 | edge `V(y)` 1.12e-4 (limit 5e-4) |
| `library/74HC04` | Tolerance | pass | 28 | edge `V(outd)` 2.50e-5 (limit 5e-4) |
| `library/74HC14` | Tolerance | pass | 17 | wave `V(outb) nrms` 1.44e-3 (limit 3e-2) |
| `library/74HC4051` | Tolerance | pass | 16 | edge `V(z)` 1.25e-6 (limit 5e-4) |
| `library/74HC4066` | Tolerance | pass | 16 | edge `V(zd)` 3.35e-5 (limit 5e-4) |
| `library/74HC74` | Tolerance | pass | 18 | meas `qrd` 1.90e-3 (limit 1e-2) |
| `library/74LVC1G00` | Tolerance | pass | 19 | edge `V(yt)` 4.04e-5 (limit 5e-4) |
| `library/74LVC1G04` | Tolerance | pass | 17 | edge `V(yt)` 6.42e-5 (limit 5e-4) |
| `library/74LVC1G08` | Tolerance | pass | 19 | edge `V(yt)` 2.94e-5 (limit 5e-4) |
| `library/74LVC1G14` | Tolerance | pass | 21 | wave `V(yt) nrms` 2.24e-3 (limit 3e-2) |
| `library/74LVC1G32` | Tolerance | pass | 19 | edge `V(yt)` 2.94e-5 (limit 5e-4) |
| `library/74LVC1G74` | Tolerance | pass | 18 | edge `V(q)` 1.88e-5 (limit 5e-4) |
| `library/ALU_1000U_16V` | Tolerance | pass | 17 | wave `Ix(x1:a) nrms` 8.37e-14 (limit 5e-3) |
| `library/AMS1117-3.3` | Tolerance | pass | 20 | meas `iq` 1.59e-12 (limit 1e-3) |
| `library/AMS1117-5.0` | Tolerance | pass | 20 | meas `iq` 7.93e-12 (limit 1e-3) |
| `library/AO3400` | Tolerance | pass | 66 | meas `tq` 1.32e-6 (limit 1e-3) |
| `library/AO3400A` | Tolerance | pass | 66 | meas `tq` 1.32e-6 (limit 1e-3) |
| `library/AO3401A` | Tolerance | pass | 61 | wave `I(Vgi) max` 4.15e-4 (limit 5e-2) |
| `library/B140` | Tolerance | pass | 31 | meas `ict` 1.10e-7 (limit 1e-3) |
| `library/BAT43` | Tolerance | pass | 31 | meas `ict` 3.80e-7 (limit 1e-3) |
| `library/BAT54` | Tolerance | pass | 31 | meas `ict` 3.30e-7 (limit 1e-3) |
| `library/BAT85` | Tolerance | pass | 29 | meas `ict` 2.28e-7 (limit 1e-3) |
| `library/BAV99` | Tolerance | pass | 30 | meas `trr` 8.32e-5 (limit 1e-3) |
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
| `library/BFR92P` | Tolerance | pass | 15 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/BLM18AG601SN1` | Tolerance | pass | 27 | meas `rdc` 8.68e-13 (limit 1e-3) |
| `library/BLM18PG221SN1` | Tolerance | pass | 28 | meas `rdc` 1.15e-12 (limit 1e-3) |
| `library/BS170` | Tolerance | pass | 51 | wave `I(Vgi) max` 8.14e-5 (limit 5e-2) |
| `library/BSS123` | KnownDiff | known-diff | 61 | wave `I(Vgi) max` 1.09e-1 (limit 5e-2) |
| `library/BSS138` | Tolerance | pass | 61 | meas `idr` 5.11e-5 (limit 1e-3) |
| `library/BSS84` | Tolerance | pass | 46 | wave `I(Vda) max` 2.99e-5 (limit 5e-2) |
| `library/BZX84C10` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C11` | Tolerance | pass | 29 | meas `ir` 1.07e-6 (limit 1e-3) |
| `library/BZX84C12` | Tolerance | pass | 29 | meas `ir` 1.07e-6 (limit 1e-3) |
| `library/BZX84C13` | Tolerance | pass | 29 | meas `ir` 1.07e-6 (limit 1e-3) |
| `library/BZX84C15` | Tolerance | pass | 29 | meas `zzk` 5.64e-8 (limit 1e-3) |
| `library/BZX84C16` | Tolerance | pass | 29 | meas `ir` 1.07e-6 (limit 1e-3) |
| `library/BZX84C18` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/BZX84C20` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/BZX84C22` | Tolerance | pass | 29 | meas `ir` 9.61e-7 (limit 1e-3) |
| `library/BZX84C24` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/BZX84C27` | Tolerance | pass | 29 | op `V(ka)` 5.71e-8 (limit 1e-3) |
| `library/BZX84C2V4` | Tolerance | pass | 29 | meas `ir` 3.40e-7 (limit 1e-3) |
| `library/BZX84C2V7` | Tolerance | pass | 29 | op `V(za)` 5.04e-7 (limit 1e-3) |
| `library/BZX84C30` | Tolerance | pass | 29 | meas `ir` 1.91e-6 (limit 1e-3) |
| `library/BZX84C33` | Tolerance | pass | 29 | op `V(ka)` 9.83e-8 (limit 1e-3) |
| `library/BZX84C36` | Tolerance | pass | 29 | meas `ir` 4.02e-6 (limit 1e-3) |
| `library/BZX84C39` | Tolerance | pass | 29 | meas `ir` 4.64e-6 (limit 1e-3) |
| `library/BZX84C3V0` | Tolerance | pass | 29 | op `V(za)` 4.68e-7 (limit 1e-3) |
| `library/BZX84C3V3` | Tolerance | pass | 29 | meas `ir` 4.70e-7 (limit 1e-3) |
| `library/BZX84C3V6` | Tolerance | pass | 29 | meas `ir` 5.51e-7 (limit 1e-3) |
| `library/BZX84C3V9` | Tolerance | pass | 29 | meas `ir` 6.10e-7 (limit 1e-3) |
| `library/BZX84C4V3` | Tolerance | pass | 29 | meas `ir` 6.75e-7 (limit 1e-3) |
| `library/BZX84C4V7` | Tolerance | pass | 29 | meas `ir` 6.39e-7 (limit 1e-3) |
| `library/BZX84C5V1` | Tolerance | pass | 29 | meas `zzk` 5.66e-8 (limit 1e-3) |
| `library/BZX84C5V6` | Tolerance | pass | 29 | meas `ir` 1.96e-7 (limit 1e-3) |
| `library/BZX84C6V2` | Tolerance | pass | 29 | meas `ir` 3.91e-7 (limit 1e-3) |
| `library/BZX84C6V8` | Tolerance | pass | 29 | meas `ir` 3.91e-7 (limit 1e-3) |
| `library/BZX84C7V5` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C8V2` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/BZX84C9V1` | Tolerance | pass | 29 | meas `vf` 5.64e-8 (limit 1e-3) |
| `library/C3M0065090D` | KnownDiff | known-diff | 56 | meas `idr` 6.35e-3 (limit 1e-3) |
| `library/C3M0280090D` | KnownDiff | known-diff | 56 | meas `idr` 8.67e-2 (limit 1e-3) |
| `library/CERRES_4M` | Tolerance | pass | 17 | wave `Ix(x1:b) max` 6.68e-13 (limit 5e-2) |
| `library/D44H11` | Tolerance | pass | 52 | meas `vbe` 5.67e-8 (limit 1e-3) |
| `library/D45H11` | Tolerance | pass | 52 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/DC_motor` | Tolerance | pass | 29 | meas `iss` 1.06e-12 (limit 1e-3) |
| `library/DMG2302U` | Tolerance | pass | 61 | wave `I(Vgi) max` 2.57e-4 (limit 5e-2) |
| `library/DMP2305U` | Tolerance | pass | 61 | wave `I(Vda) max` 1.93e-4 (limit 5e-2) |
| `library/DRV5023AJ` | Tolerance | pass | 18 | meas `td` 3.32e-4 (limit 1e-2) |
| `library/DRV5023BI` | Tolerance | pass | 18 | meas `td` 2.28e-4 (limit 1e-2) |
| `library/DRV5023FA` | Tolerance | pass | 18 | meas `td` 2.72e-4 (limit 1e-2) |
| `library/DRV5055A1` | Tolerance | pass | 13 | meas `s5` 2.78e-16 (limit 1e-3) |
| `library/DRV5055A1_ac` | Tolerance | pass | 7 | meas `bw` 3.64e-16 (limit 1e-3) |
| `library/DRV5055A1_noise` | Tolerance | pass | 5 | meas `bn` 3.62e-8 (limit 1e-3) |
| `library/DRV5055A2` | Tolerance | pass | 13 | meas `s33` 1.04e-15 (limit 1e-3) |
| `library/DRV5055A3` | Tolerance | pass | 13 | meas `s33` 2.20e-15 (limit 1e-3) |
| `library/DRV5055A4` | Tolerance | pass | 13 | meas `s5` 1.81e-15 (limit 1e-3) |
| `library/EE25_N87_50T` | Tolerance | pass | 20 | meas `b8` 3.23e-7 (limit 1e-3) |
| `library/EPC2001C` | KnownDiff | known-diff | 57 | wave `I(Vgi) max` 3.99e-1 (limit 5e-2) |
| `library/EPC2036` | Tolerance | pass | 57 | meas `tq` 1.61e-5 (limit 1e-3) |
| `library/EPC2045` | Tolerance | pass | 57 | wave `I(Vgi) max` 2.38e-2 (limit 5e-2) |
| `library/FC135_32K768` | Tolerance | pass | 37 | meas `esr` 1.29e-13 (limit 1e-3) |
| `library/FILM_1U_63V` | Tolerance | pass | 26 | meas `fsrf2` 4.55e-7 (limit 1e-3) |
| `library/FQP30N06L` | Tolerance | pass | 61 | wave `I(Vgi) max` 7.17e-3 (limit 5e-2) |
| `library/FUSE_F1A` | Tolerance | pass | 74 | wave `Ix(x3:b) nrms` 3.04e-4 (limit 5e-3) |
| `library/G5V_1_DC5` | Tolerance | pass | 88 | meas `top` 3.92e-3 (limit 5e-3) |
| `library/GRM188R71H104K` | Tolerance | pass | 42 | meas `imax step 3` 3.14e-15 (limit 1e-3) |
| `library/GRM31CR71E106K` | Tolerance | pass | 42 | meas `imax step 3` 2.27e-15 (limit 1e-3) |
| `library/GenericBoost` | Tolerance | pass | 21 | wave `V(cc) nrms` 3.23e-3 (limit 5e-3) |
| `library/GenericBuck` | Tolerance | pass | 24 | wave `V(cc) nrms` 4.54e-3 (limit 5e-3) |
| `library/GenericBuckBoost` | Tolerance | pass | 19 | meas `ripplea` 7.69e-2 (limit 4e-1) |
| `library/GenericOpAmp` | Tolerance | pass | 19 | op `V(outd)` 4.06e-10 (limit 1e-3) |
| `library/GenericOpAmp_ac` | Tolerance | pass | 17 | meas `aol` 2.20e-12 (limit 1e-3) |
| `library/INA128` | Tolerance | pass | 30 | wave `V(osr) nrms` 4.20e-4 (limit 5e-3) |
| `library/INA128_ac` | Tolerance | pass | 17 | meas `bw1` 3.53e-10 (limit 1e-3) |
| `library/INA128_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/INA128_noise` | Tolerance | pass | 5 | meas `en` 3.22e-8 (limit 1e-3) |
| `library/INA180A1` | Tolerance | pass | 28 | meas `t1` 8.18e-5 (limit 1e-3) |
| `library/INA180A1_ac` | Tolerance | pass | 7 | op `V(out)` 1.82e-14 (limit 1e-3) |
| `library/INA180A1_noise` | Tolerance | pass | 5 | meas `en` 3.53e-8 (limit 1e-3) |
| `library/INA180A2` | Tolerance | pass | 28 | meas `t1` 7.47e-5 (limit 1e-3) |
| `library/INA180A2_ac` | Tolerance | pass | 7 | op `V(out)` 7.58e-14 (limit 1e-3) |
| `library/INA180A3` | Tolerance | pass | 28 | meas `t1` 6.74e-5 (limit 1e-3) |
| `library/INA180A3_ac` | Tolerance | pass | 7 | op `V(out)` 1.28e-14 (limit 1e-3) |
| `library/INA180A4` | Tolerance | pass | 28 | meas `t1` 7.25e-5 (limit 1e-3) |
| `library/INA180A4_ac` | Tolerance | pass | 7 | op `V(out)` 7.69e-14 (limit 1e-3) |
| `library/INA333` | Tolerance | pass | 30 | wave `V(osr) nrms` 1.75e-4 (limit 5e-3) |
| `library/INA333_ac` | Tolerance | pass | 22 | meas `bw1000` 1.25e-10 (limit 1e-3) |
| `library/INA333_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/INA333_noise` | Tolerance | pass | 5 | meas `en` 3.55e-8 (limit 1e-3) |
| `library/IRF3205` | Tolerance | pass | 56 | wave `I(Vgi) max` 9.21e-3 (limit 5e-2) |
| `library/IRF4905` | Tolerance | pass | 51 | wave `I(Vca) max` 9.27e-4 (limit 5e-2) |
| `library/IRF530N` | Tolerance | pass | 56 | meas `tq` 6.05e-4 (limit 1e-3) |
| `library/IRF540N` | Tolerance | pass | 56 | meas `tq` 5.96e-4 (limit 1e-3) |
| `library/IRF9540N` | Tolerance | pass | 51 | wave `I(Vgi) max` 8.86e-3 (limit 5e-2) |
| `library/IRFZ44N` | Tolerance | pass | 56 | wave `I(Vgi) max` 2.04e-3 (limit 5e-2) |
| `library/IRGB4062` | Tolerance | pass | 14 | meas `vceon` 9.80e-4 (limit 1e-3) |
| `library/IRLML2502` | Tolerance | pass | 61 | meas `tq` 9.50e-7 (limit 1e-3) |
| `library/IRLML6344` | Tolerance | pass | 61 | wave `I(Vgi) max` 2.97e-4 (limit 5e-2) |
| `library/IRLML6402` | Tolerance | pass | 56 | wave `I(Vda) max` 2.68e-5 (limit 5e-2) |
| `library/IRLZ44N` | Tolerance | pass | 66 | wave `I(Vgi) max` 5.69e-3 (limit 5e-2) |
| `library/J111` | Tolerance | pass | 21 | meas `vgsoff` 1.66e-11 (limit 1e-3) |
| `library/J112` | Tolerance | pass | 21 | meas `vgsoff` 1.37e-11 (limit 1e-3) |
| `library/J113` | Tolerance | pass | 21 | op `V(s3)` 9.21e-11 (limit 1e-3) |
| `library/J175` | Tolerance | pass | 21 | op `V(s3)` 1.22e-10 (limit 1e-3) |
| `library/J270` | Tolerance | pass | 21 | op `V(s3)` 2.38e-11 (limit 1e-3) |
| `library/J310` | Tolerance | pass | 21 | meas `vgsoff` 3.37e-11 (limit 1e-3) |
| `library/LED_Blue` | Tolerance | pass | 29 | wave `I(Vct) max` 8.23e-6 (limit 5e-2) |
| `library/LED_Green` | Tolerance | pass | 29 | wave `I(Vct) max` 6.38e-6 (limit 5e-2) |
| `library/LED_Red` | Tolerance | pass | 29 | wave `I(Vct) max` 5.10e-6 (limit 5e-2) |
| `library/LED_White` | Tolerance | pass | 29 | wave `I(Vct) max` 8.23e-6 (limit 5e-2) |
| `library/LM1117-3.3` | Tolerance | pass | 18 | meas `iq` 6.16e-13 (limit 1e-3) |
| `library/LM1117-5.0` | Tolerance | pass | 13 | wave `V(outa) nrms` 9.73e-17 (limit 5e-3) |
| `library/LM2903` | Tolerance | pass | 27 | wave `V(outa) nrms` 4.34e-3 (limit 3e-2) |
| `library/LM311` | Tolerance | pass | 28 | meas `thl` 2.71e-3 (limit 1e-2) |
| `library/LM317` | Tolerance | pass | 21 | wave `V(outa) nrms` 3.26e-9 (limit 5e-3) |
| `library/LM324` | Tolerance | pass | 27 | wave `V(outa) max` 3.40e-3 (limit 5e-2) |
| `library/LM324_ac` | Tolerance | pass | 13 | meas `aol` 1.09e-13 (limit 1e-3) |
| `library/LM324_noise` | Tolerance | pass | 5 | meas `en` 3.52e-8 (limit 1e-3) |
| `library/LM339` | Tolerance | pass | 27 | wave `V(outa) nrms` 4.34e-3 (limit 3e-2) |
| `library/LM358` | Tolerance | pass | 29 | meas `t1` 1.69e-4 (limit 1e-3) |
| `library/LM358_ac` | Tolerance | pass | 13 | meas `aol` 4.22e-13 (limit 1e-3) |
| `library/LM393` | Tolerance | pass | 27 | wave `V(outa) nrms` 4.34e-3 (limit 3e-2) |
| `library/LM4040-2.5` | KnownDiff | known-diff | 11 | wave `V(k) max` 1.55e-1 (limit 5e-2) |
| `library/LM4040-2.5_ac` | Tolerance | pass | 6 | meas `zz` 4.03e-11 (limit 1e-3) |
| `library/LM4040-4.1` | KnownDiff | known-diff | 11 | wave `V(k) max` 1.57e-1 (limit 5e-2) |
| `library/LM4040-4.1_ac` | Tolerance | pass | 6 | meas `zz` 6.08e-13 (limit 1e-3) |
| `library/LM4040-5.0` | KnownDiff | known-diff | 11 | wave `V(k) max` 1.62e-1 (limit 5e-2) |
| `library/LM4040-5.0_ac` | Tolerance | pass | 6 | meas `zz` 5.11e-15 (limit 1e-3) |
| `library/LM7805` | Tolerance | pass | 21 | meas `iq` 7.93e-12 (limit 1e-3) |
| `library/LM7812` | Tolerance | pass | 21 | wave `V(oa) max` 4.89e-5 (limit 5e-2) |
| `library/LM7815` | Tolerance | pass | 21 | wave `V(oa) max` 3.83e-6 (limit 5e-2) |
| `library/LM7905` | Tolerance | pass | 20 | wave `V(oa) max` 7.56e-5 (limit 5e-2) |
| `library/LM7912` | Tolerance | pass | 20 | wave `V(oa) max` 1.46e-5 (limit 5e-2) |
| `library/LM7915` | Tolerance | pass | 20 | wave `V(oa) max` 7.71e-7 (limit 5e-2) |
| `library/LTV817` | Tolerance | pass | 25 | meas `trise` 1.97e-6 (limit 1e-3) |
| `library/MBR0520L` | Tolerance | pass | 32 | meas `ict` 7.40e-8 (limit 1e-3) |
| `library/MCP6002` | Tolerance | pass | 33 | meas `t1` 1.40e-4 (limit 1e-3) |
| `library/MCP6002_ac` | Tolerance | pass | 10 | meas `aol` 8.06e-15 (limit 1e-3) |
| `library/MF_R050` | Tolerance | pass | 49 | wave `Ix(x2:b) max` 2.17e-3 (limit 5e-2) |
| `library/MJE13005` | Tolerance | pass | 61 | wave `V(cw) max` 2.00e-2 (limit 5e-2) |
| `library/MJL1302A` | Tolerance | pass | 43 | op `V(ev)` 5.57e-8 (limit 1e-3) |
| `library/MJL3281A` | Tolerance | pass | 43 | op `V(ev)` 5.57e-8 (limit 1e-3) |
| `library/MMBF4416` | Tolerance | pass | 21 | meas `gfs` 8.99e-11 (limit 1e-3) |
| `library/MMBFJ310` | Tolerance | pass | 21 | meas `vgsoff` 3.37e-11 (limit 1e-3) |
| `library/MMBT2222A` | Tolerance | pass | 78 | wave `V(cw) max` 2.26e-2 (limit 5e-2) |
| `library/MMBT2907A` | Tolerance | pass | 78 | wave `V(cw) max` 1.11e-2 (limit 5e-2) |
| `library/MMBT3904` | Tolerance | pass | 78 | wave `V(cw) nrms` 4.81e-4 (limit 5e-3) |
| `library/MMBT3906` | Tolerance | pass | 78 | wave `V(cw) max` 8.40e-4 (limit 5e-2) |
| `library/MMBTH10` | Tolerance | pass | 52 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/MMBV109` | Tolerance | pass | 26 | meas `ic1` 2.80e-7 (limit 1e-3) |
| `library/MMBV2101` | Tolerance | pass | 26 | meas `ic1` 1.73e-7 (limit 1e-3) |
| `library/MMBV2109` | Tolerance | pass | 26 | meas `ic1` 9.37e-8 (limit 1e-3) |
| `library/MPF102` | Tolerance | pass | 21 | op `V(s3)` 8.86e-12 (limit 1e-3) |
| `library/MPSA06` | Tolerance | pass | 34 | meas `vbe` 5.63e-8 (limit 1e-3) |
| `library/MPSA13` | Tolerance | pass | 34 | op `V(cs0)` 2.45e-7 (limit 1e-3) |
| `library/MPSA14` | Tolerance | pass | 34 | op `V(cs0)` 2.46e-6 (limit 1e-3) |
| `library/MPSA42` | Tolerance | pass | 43 | op `V(ev)` 5.64e-8 (limit 1e-3) |
| `library/MPSA92` | Tolerance | pass | 43 | op `V(ev)` 5.64e-8 (limit 1e-3) |
| `library/MPSH10` | Tolerance | pass | 52 | meas `vbe` 5.66e-8 (limit 1e-3) |
| `library/MUR120` | Tolerance | pass | 30 | meas `trr` 1.86e-4 (limit 1e-3) |
| `library/MUR160` | Tolerance | pass | 30 | meas `trr` 8.07e-5 (limit 1e-3) |
| `library/NCR18650B` | Tolerance | pass | 33 | op `Ix(x2:-)` 2.84e-5 (limit 1e-3) |
| `library/NE5532` | Tolerance | pass | 19 | wave `V(outa) max` 4.45e-3 (limit 5e-2) |
| `library/NE5532_ac` | Tolerance | pass | 13 | meas `aol` 3.30e-13 (limit 1e-3) |
| `library/NE5532_inoise` | Tolerance | pass | 6 | meas `vni` 3.61e-8 (limit 1e-3) |
| `library/NE5532_noise` | Tolerance | pass | 5 | meas `en` 3.02e-8 (limit 1e-3) |
| `library/NE555` | Tolerance | pass | 39 | wave `V(outa) nrms` 3.04e-2 (limit 5e-2) |
| `library/NTCLE100E3103` | Tolerance | pass | 84 | op `Ix(x1:a)` 3.39e-8 (limit 1e-3) |
| `library/NTR4101P` | Tolerance | pass | 61 | wave `I(Vgi) max` 6.25e-5 (limit 5e-2) |
| `library/OPA100M` | Tolerance | pass | 23 | wave `V(outa) max` 1.40e-2 (limit 5e-2) |
| `library/OPA100M_ac` | Tolerance | pass | 10 | meas `aol` 1.56e-14 (limit 1e-3) |
| `library/OPA211` | Tolerance | pass | 31 | wave `V(outa) max` 1.37e-2 (limit 5e-2) |
| `library/OPA211_ac` | Tolerance | pass | 11 | meas `aol` 1.05e-11 (limit 1e-3) |
| `library/OPA211_inoise` | Tolerance | pass | 6 | meas `vni` 3.59e-8 (limit 1e-3) |
| `library/OPA211_noise` | Tolerance | pass | 5 | meas `en` 1.90e-8 (limit 1e-3) |
| `library/OPA2134` | Tolerance | pass | 31 | wave `V(outa) max` 1.42e-2 (limit 5e-2) |
| `library/OPA2134_ac` | Tolerance | pass | 13 | meas `aol` 2.19e-12 (limit 1e-3) |
| `library/OPA2134_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/OPA2134_noise` | Tolerance | pass | 5 | meas `en` 3.22e-8 (limit 1e-3) |
| `library/OPA350` | Tolerance | pass | 31 | wave `V(outa) nrms` 1.25e-3 (limit 5e-3) |
| `library/OPA350_ac` | Tolerance | pass | 13 | meas `aol` 6.92e-12 (limit 1e-3) |
| `library/OPA350_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/OPA350_noise` | Tolerance | pass | 5 | meas `en` 3.17e-8 (limit 1e-3) |
| `library/OPA376` | Tolerance | pass | 31 | wave `V(outa) max` 2.76e-3 (limit 5e-2) |
| `library/OPA376_ac` | Tolerance | pass | 13 | meas `aol` 1.64e-11 (limit 1e-3) |
| `library/OPA376_inoise` | Tolerance | pass | 6 | meas `vni` 3.62e-8 (limit 1e-3) |
| `library/OPA376_noise` | Tolerance | pass | 5 | meas `en` 3.20e-8 (limit 1e-3) |
| `library/PIEZO_7BB_20_6` | Tolerance | pass | 18 | wave `Ix(x1:+) max` 4.68e-14 (limit 5e-2) |
| `library/PMBT2222A` | Tolerance | pass | 78 | wave `V(cw) max` 2.26e-2 (limit 5e-2) |
| `library/PMBT2907A` | Tolerance | pass | 78 | wave `V(cw) max` 1.11e-2 (limit 5e-2) |
| `library/PMBT3904` | Tolerance | pass | 78 | wave `V(cw) nrms` 4.81e-4 (limit 5e-3) |
| `library/PMBT3906` | Tolerance | pass | 78 | wave `V(cw) max` 8.40e-4 (limit 5e-2) |
| `library/PN2222A` | Tolerance | pass | 78 | wave `V(cw) max` 2.26e-2 (limit 5e-2) |
| `library/REF3025` | Tolerance | pass | 11 | wave `V(outa) max` 5.00e-5 (limit 5e-2) |
| `library/S14K275` | Tolerance | pass | 11 | wave `V(a) max` 1.52e-4 (limit 5e-2) |
| `library/SMBJ12A` | Tolerance | pass | 15 | wave `V(br) max` 8.96e-6 (limit 5e-2) |
| `library/SMBJ15A` | Tolerance | pass | 15 | wave `V(br) max` 6.70e-6 (limit 5e-2) |
| `library/SMBJ24A` | Tolerance | pass | 15 | wave `V(br) max` 1.94e-6 (limit 5e-2) |
| `library/SMBJ33A` | Tolerance | pass | 15 | wave `V(br) max` 7.16e-7 (limit 5e-2) |
| `library/SMBJ5.0A` | Tolerance | pass | 15 | wave `V(br) max` 7.70e-8 (limit 5e-2) |
| `library/SMBJ58A` | Tolerance | pass | 15 | wave `V(br) max` 5.81e-8 (limit 5e-2) |
| `library/SOLAR_36C_100W` | Tolerance | pass | 21 | meas `pmax` 5.85e-8 (limit 1e-3) |
| `library/SPK_8R_WOOFER` | Tolerance | pass | 17 | meas `fres` 2.96e-15 (limit 1e-3) |
| `library/SS14` | Tolerance | pass | 29 | meas `ict` 1.22e-7 (limit 1e-3) |
| `library/SS34` | Tolerance | pass | 31 | meas `irv` 2.00e-7 (limit 1e-3) |
| `library/TIP120` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP122` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP125` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP127` | Tolerance | pass | 53 | op `V(ev)` 5.49e-8 (limit 1e-3) |
| `library/TIP31A` | Tolerance | pass | 34 | meas `vbe` 5.11e-8 (limit 1e-3) |
| `library/TIP31C` | Tolerance | pass | 34 | meas `vbe` 5.11e-8 (limit 1e-3) |
| `library/TIP32A` | Tolerance | pass | 34 | op `V(ev)` 5.11e-8 (limit 1e-3) |
| `library/TIP32C` | Tolerance | pass | 34 | op `V(ev)` 5.11e-8 (limit 1e-3) |
| `library/TIP41C` | Tolerance | pass | 52 | wave `I(Vb1) max` 4.16e-6 (limit 5e-2) |
| `library/TIP42C` | Tolerance | pass | 52 | wave `I(Vb1) max` 4.16e-6 (limit 5e-2) |
| `library/TL072` | Tolerance | pass | 32 | meas `t1` 2.60e-6 (limit 1e-3) |
| `library/TL072_ac` | Tolerance | pass | 10 | meas `aol` 4.24e-13 (limit 1e-3) |
| `library/TL431` | Tolerance | pass | 15 | meas `dvmin` 7.43e-10 (limit 1e-3) |
| `library/TLV3201` | Tolerance | pass | 29 | edge `V(oc)` 1.51e-6 (limit 5e-4) |
| `library/TLV3201_hyst` | Tolerance | pass | 11 | wave `V(oh) nrms` 3.48e-3 (limit 3e-2) |
| `library/TLV3501` | Tolerance | pass | 16 | edge `V(outa)` 2.71e-5 (limit 5e-4) |
| `library/TLV3501_hyst` | Tolerance | pass | 11 | wave `V(outb) nrms` 1.06e-3 (limit 3e-2) |
| `library/UC3843` | Tolerance | pass | 36 | meas `ac105` 1.73e-1 (limit 2e-1) |
| `library/UC3843_flyback` | Tolerance | pass | 20 | wave `V(out) nrms` 4.38e-3 (limit 5e-3) |
| `library/UCC27517` | Tolerance | pass | 28 | meas `tdon` 1.51e-4 (limit 1e-2) |
| `library/UF4001` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4002` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4003` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4004` | Tolerance | pass | 30 | meas `trr` 9.31e-5 (limit 1e-3) |
| `library/UF4005` | Tolerance | pass | 30 | meas `trr` 1.04e-4 (limit 1e-3) |
| `library/UF4006` | Tolerance | pass | 30 | meas `trr` 1.04e-4 (limit 1e-3) |
| `library/UF4007` | Tolerance | pass | 30 | meas `trr` 1.04e-4 (limit 1e-3) |
| `library/XAL5050_103` | Tolerance | pass | 28 | wave `run 2 Ix(x1:b) max` 1.42e-14 (limit 5e-2) |
| `library/XFMR_FLYBACK_3W` | Tolerance | pass | 78 | wave `Ix(x1:s2) nrms` 1.79e-6 (limit 5e-3) |
| `library/XFMR_GDT_1T1` | Tolerance | pass | 53 | wave `V(p2) max` 3.04e-9 (limit 5e-2) |
| `library/XFMR_MAINS_230_12` | Tolerance | pass | 54 | wave `Ix(x1:s2) nrms` 5.88e-12 (limit 5e-3) |
| `library/XGL5050_103` | Tolerance | pass | 50 | meas `l10k step 4` 3.63e-16 (limit 1e-3) |
| `library/XTAL4` | Tolerance | pass | 13 | wave `V(xc) max` 5.03e-11 (limit 5e-2) |
| `library/XTAL_16M_HC49` | Tolerance | pass | 38 | wave `Ix(x2:b) max` 1.19e-11 (limit 5e-2) |
| `library/ind_hardsat` | Tolerance | pass | 26 | meas `l10k step 2` 2.40e-16 (limit 1e-3) |
| `library/neonbulb` | Tolerance | pass | 26 | wave `I(C1) nrms` 1.66e-2 (limit 3e-2) |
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
| `ltra/txl_g_lossless` | Tolerance | pass | 45 | wave `I(C2) max` 8.39e-3 (limit 5e-2) |
| `ltra/txl_rlc` | Tolerance | pass | 21 | wave `I(V1) max` 3.06e-4 (limit 5e-2) |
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
| `meas/dc` | Tolerance | pass | 15 | wave `I(R1) nrms` 3.15e-8 (limit 5e-3) |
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
| `mos/charge_fwd_body` | Tolerance | pass | 12 | wave `I(Vg2) nrms` 2.52e-6 (limit 5e-3) |
| `mos/charge_fwd_threshold` | Tolerance | pass | 9 | wave `I(Vg) max` 1.91e-8 (limit 1e-1) |
| `mos/charge_tran` | Tolerance | pass | 51 | wave `I(Vin) max` 5.51e-4 (limit 5e-2) |
| `mos/cmos_ring_tight` | Tolerance | pass | 12 | meas `t1` 6.06e-6 (limit 1e-3) |
| `mos/l1_charge_ac` | Tolerance | pass | 18194 | wave `run 72 Is(Ms) nrms` 1.16e-6 (limit 5e-3) |
| `mos/l23_dc` | Tolerance | pass | 1585 | wave `run 18 Ib(M9) max` 6.59e-7 (limit 5e-2) |
| `mos/l2_punch` | Tolerance | pass | 205 | wave `run 1 Is(M3) nrms` 1.61e-8 (limit 5e-3) |
| `mos/l6_dc` | Tolerance | pass | 601 | wave `run 1 Is(M5) nrms` 5.68e-8 (limit 5e-3) |
| `mos/mos_temp` | Tolerance | pass | 373 | wave `run 3 I(Vbf) nrms` 1.41e-6 (limit 5e-3) |
| `mos/noise_nlev0` | Tolerance | pass | 80 | wave `v(M2.sid) nrms` 4.25e-8 (limit 5e-3) |
| `mos/noise_nlev3` | Tolerance | pass | 80 | wave `v(R2) nrms` 3.99e-8 (limit 5e-3) |
| `mos/noise_nlev3_l3` | Tolerance | pass | 296 | wave `run 2 v(M2.sid) nrms` 7.17e-8 (limit 5e-3) |
| `mos/tran_edge_l1tox` | Tolerance | pass | 45 | wave `Id(M1) nrms` 7.10e-5 (limit 5e-3) |
| `mos/tran_edge_l2` | Tolerance | pass | 45 | wave `Id(M1) max` 9.86e-4 (limit 5e-2) |
| `net/floating_groups_ac` | Tolerance | pass | 58 | wave `I(Rm2) nrms` 5.27e-12 (limit 5e-3) |
| `net/floating_groups_op` | Tolerance | pass | 49 | op `V(sh)` 5.25e-9 (limit 1e-3) |
| `net/net_bjt_amp` | Tolerance | pass | 102 | op `V(c)` 2.69e-8 (limit 1e-3) |
| `net/net_isrc_1port` | Tolerance | pass | 26 | wave `Zin(I1) nrms` 1.19e-14 (limit 5e-3) |
| `net/net_multi` | Tolerance | pass | 137 | wave `Z12(V1) nrms` 2.01e-15 (limit 5e-3) |
| `net/net_vnode_rinrout` | Tolerance | pass | 66 | wave `I(R3) nrms` 2.65e-15 (limit 5e-3) |
| `net/net_vsrc_rout` | Tolerance | pass | 67 | wave `Z12(V1) nrms` 2.08e-15 (limit 5e-3) |
| `opamp/comparator_limit` | Tolerance | pass | 31 | wave `V(out) nrms` 3.85e-2 (limit 4e-2) |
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
| `sim/rc_tran` | Tolerance | pass | 18 | wave `V(out) max` 6.41e-12 (limit 5e-2) |
| `sim/rl_tran` | Tolerance | pass | 21 | wave `L1:flux max` 6.38e-11 (limit 5e-2) |
| `sim/rlc_ac` | Tolerance | pass | 36 | wave `I(R2) nrms` 1.50e-14 (limit 5e-3) |
| `sim/rlc_tran` | Tolerance | pass | 30 | wave `I(C1) nrms` 9.23e-11 (limit 5e-3) |
| `sim/switch_hyst` | Tolerance | pass | 15 | edge `V(out)` 2.95e-4 (limit 5e-4) |
| `sim/tf_i` | Tolerance | pass | 12 | tf `I1#input_impedance` 3.10e-5 (limit 1e-3) |
| `sim/tf_v` | Tolerance | pass | 15 | op `I(E1)` 2.28e-15 (limit 1e-3) |
| `sim/vdmos_dc` | Tolerance | pass | 169 | wave `run 1 Is(M1) max` 7.17e-5 (limit 5e-2) |
| `sim/vdmos_switch` | Tolerance | pass | 12 | wave `V(g) max` 2.96e-2 (limit 5e-2) |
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
| `sim2/mos23_tran` | Tolerance | pass | 18 | wave `I(R1) max` 1.74e-2 (limit 5e-2) |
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
| `sources/isrc_table` | Tolerance | pass | 30 | wave `I(V2) nrms` 2.89e-4 (limit 5e-3) |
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
| `step/oct_dc` | Tolerance | pass | 41 | wave `run 4 I(V1) nrms` 1.40e-15 (limit 5e-3) |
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
| `switches/sw_lser` | Tolerance | pass | 42 | wave `V(m) nrms` 3.97e-13 (limit 5e-3) |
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
| `timestep/inductor_roundoff_floor` | Tolerance | pass | 12 | points `time points` 1.12e-2 (limit 5e-2) |
| `timestep/inductor_rser_lte` | Tolerance | pass | 36 | meas `amin` 1.14e-9 (limit 1e-3) |
| `timestep/latch_newton_cycle` | Tolerance | pass | 8 | meas `tfall` 1.93e-3 (limit 3e-3) |
| `timestep/ldo_macro` | Tolerance | pass | 13 | wave `V(on) max` 2.39e-2 (limit 5e-2) |
| `timestep/predictor_latch` | Tolerance | pass | 9 | wave `V(a) nrms` 1.96e-2 (limit 2e-2) |
| `timestep/sffm_exp_steps` | Tolerance | pass | 26 | wave `I(V1) nrms` 1.03e-10 (limit 5e-3) |
| `timestep/sine_steps` | Tolerance | pass | 36 | meas `cmax` 1.02e-9 (limit 1e-3) |
| `timestep/switch_event_lte` | Tolerance | pass | 8 | points `time points` 2.95e-2 (limit 5e-2) |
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
| `urc/urc_isperl` | Tolerance | pass | 141 | wave `I(U1#dlo1) max` 1.42e-2 (limit 5e-2) |
| `urc/urc_isperl_ac` | Tolerance | pass | 140 | op `V(b)` 3.93e-11 (limit 1e-3) |
| `urc/urc_tran` | Tolerance | pass | 180 | wave `I(U1#clo1) max` 2.71e-8 (limit 5e-2) |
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
| `vdmos/buck_fine_step` | Tolerance | pass | 12 | wave `V(sw) nrms` 2.13e-3 (limit 2e-2) |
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
