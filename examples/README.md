# TurboSpice examples

Small circuits written for TurboSpice. Open them from **File > Open Examples…**
or **Help > Open Examples…**. The gallery opens a copy, so the originals stay
unchanged. The drawings and models are our own and are licensed like the rest of
the repository (MIT OR Apache-2.0).

| File | Shows |
|---|---|
| `sync_buck_showcase.asc` | Closed-loop 12 V to 3.3 V / 3 A synchronous buck (VDMOS switches, dead-time drive, Type-III compensation, soft-start, load step) with `.meas` of ripple, undershoot/overshoot, recovery time and efficiency |
| `rc_lowpass_ac.asc` | AC sweep of an RC low-pass filter (Bode plot) |
| `halfwave_rectifier.asc` | Transient of a rectifier with a smoothing capacitor |
| `fullbridge_rectifier.asc` | Full-bridge (four-diode) rectifier with `.meas` of average output and ripple |
| `double_pulse_test.asc` | MOSFET double pulse test at 48 V / 20 A: `.meas` integrates Vds × Id across the turn-off and turn-on edges for Eoff and Eon, with notes on shunt placement and scope grounding |
| `divider_op.asc` | DC operating point of a voltage divider |
| `lc_resonance.asc` | Series RLC resonance |
| `rc_step_sweep.asc` | `.step` sweep of an RC step response |
| `ce_amplifier.asc` | Common-emitter BJT amplifier |
| `counter_dac_rc.asc` | Mixed signal: event-driven clock, 4-bit counter and DAC (`library/sym/Logic`) into an RC filter; logic traces and `.meas` on digital edges |

`index.json` lists the gallery entries (title, file, description).
