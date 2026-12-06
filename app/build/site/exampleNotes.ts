/**
 * What the site says about each example circuit (repo `examples/`): which
 * traces to plot, how the circuit works and what to try. The figures quoted
 * here follow from the component values; measured results on the page come
 * from the build's own simulation run.
 */

export interface ExampleNote {
  /** Traces drawn in the page's plot. */
  traces: string[];
  /** The page's title and heading. */
  heading: string;
  /** How it works: HTML paragraphs. */
  how: string;
  /** Things to change and run again: plain text items. */
  tryIt: string[];
}

export const EXAMPLE_NOTES: Record<string, ExampleNote> = {
  "sync_buck_showcase.asc": {
    traces: ["V(out)"],
    heading: "Synchronous Buck Converter SPICE Simulation",
    how: `<p>A 12 V to 3.3 V synchronous buck converter switching at 500 kHz, with a voltage-mode control loop and Type-III compensation. The modulator compares the error amplifier's output with a sawtooth ramp; two behavioral gate drivers add dead time so the high-side and low-side MOSFETs never conduct together. The power stage is a 4.7 µH inductor and a 100 µF output capacitor, with the switches modelled as VDMOS power MOSFETs.</p>
<p>The reference ramps to 0.8 V over the first 0.5 ms for a soft start, and the feedback divider sets the output to 3.3 V. At 1.2 ms the load steps from 1 A to 3 A, and back at 1.6 ms, which shows the loop's transient response as a dip and an overshoot on the output.</p>`,
    tryIt: ["Change the load step (Iload) to see how undershoot scales with current.", "Halve Cout and watch the ripple and the transient response change.", "Plot V(sw) and I(L1) to see the switch node and the inductor current ripple.", "Change C1, C2, C3 or R2, R3 to move the compensation's poles and zeros."],
  },
  "rc_lowpass_ac.asc": {
    traces: ["V(out)"],
    heading: "RC Low-Pass Filter: AC Analysis and Bode Plot",
    how: `<p>A first-order RC low-pass filter: a 1 kΩ resistor in series, a 100 nF capacitor to ground. The source is a 1 V AC stimulus, so V(out) is the filter's transfer function directly. The <code>.ac dec 50 10 1Meg</code> directive sweeps from 10 Hz to 1 MHz with 50 points per decade.</p>
<p>The corner frequency is f<sub>c</sub> = 1 / (2π R C) = 1 / (2π × 1 kΩ × 100 nF) ≈ 1.59 kHz. Below it the gain is flat at 0 dB; at the corner it is −3 dB with −45° of phase; above it the gain falls at 20 dB per decade.</p>`,
    tryIt: ["Change R1 to 10k: the corner moves down a decade to 159 Hz.", "Add a second RC stage after the first and compare the slope (40 dB per decade).", "Add .meas ac f3db WHEN mag(V(out))=0.7071 to measure the corner."],
  },
  "lc_resonance.asc": {
    traces: ["V(out)"],
    heading: "Series RLC Resonance: SPICE AC Simulation",
    how: `<p>A series RLC circuit: 10 Ω, 10 mH and 100 nF, driven by a 1 V AC source, with the output taken across the capacitor. The <code>.ac dec 100 1k 100k</code> directive sweeps from 1 kHz to 100 kHz.</p>
<p>The resonant frequency is f<sub>0</sub> = 1 / (2π √(L C)) ≈ 5.03 kHz. The quality factor is Q = (1/R) √(L/C) ≈ 31.6, so at resonance the capacitor voltage is about 31.6 times the source, a peak of about 30 dB. Above resonance the response falls at 40 dB per decade.</p>`,
    tryIt: ["Raise R1 to 100 Ω: Q drops to about 3.2 and the peak flattens.", "Change C1 to 1 µF: the resonance moves down to about 1.59 kHz.", "Take the output across R1 instead to see the band-pass response."],
  },
  "halfwave_rectifier.asc": {
    traces: ["V(out)"],
    heading: "Half-Wave Rectifier SPICE Simulation",
    how: `<p>A half-wave rectifier: a 10 V, 50 Hz sine source, one diode, a 100 µF smoothing capacitor and a 1 kΩ load. The diode conducts only near each positive peak, charging the capacitor to the peak voltage less the diode drop. Between peaks the capacitor discharges into the load with a time constant R C = 100 ms, five times the 20 ms period, which leaves a sawtooth ripple on the output.</p>
<p>The diode has its own <code>.model</code> line, and <code>.tran 100m</code> simulates five mains cycles.</p>`,
    tryIt: ["Increase C1 to 470 µF: the ripple shrinks in proportion.", "Lower R1 to 100 Ω to load the supply harder.", "Plot I(D1) to see the short, tall charging pulses."],
  },
  "double_pulse_test.asc": {
    traces: ["V(d)"],
    heading: "MOSFET Double-Pulse Test SPICE Simulation",
    how: `<p>A double-pulse test, the standard way to measure a power transistor's switching losses. A 48 V bus feeds a 20 µH load inductor; the device under test is the low-side MOSFET, with a matching device as the freewheeling path, 15 nH of loop inductance and a 10 mΩ current shunt.</p>
<p>The first gate pulse ramps the inductor current at V/L = 2.4 A/µs to about 20 A. The device then turns off at that current (the turn-off measurement), the current freewheels for 2 µs, and the second pulse turns it on again into the same current (the turn-on measurement). The <code>.meas</code> lines integrate V × I over each edge to get the turn-off and turn-on energies, and record the peak drain voltage and peak current.</p>`,
    tryIt: ["Raise the gate resistor Rg: slower edges, more switching energy, less overshoot.", "Increase Lloop to see the turn-off voltage spike grow.", "Plot I(Rsh) with V(d) to see current and voltage cross during each edge."],
  },
  "fullbridge_rectifier.asc": {
    traces: ["V(out)"],
    heading: "Full-Bridge Rectifier SPICE Simulation",
    how: `<p>A full-wave bridge rectifier: a 12 V, 60 Hz sine source, four diodes, a 470 µF capacitor and a 100 Ω load. Two diodes conduct on each half cycle, so the capacitor is recharged twice per cycle and the ripple is at 120 Hz. The output peaks at the source amplitude less two diode drops.</p>
<p>Two <code>.meas</code> lines report the average output voltage and the peak-to-peak ripple over the last 40 ms, after the start-up has settled.</p>`,
    tryIt: ["Double C1 and check that the ripple roughly halves.", "Change the source to 50 Hz and compare the ripple.", "Plot I(D1) to see the diode's conduction angle."],
  },
  "divider_op.asc": {
    traces: [],
    heading: "Voltage Divider: DC Operating Point (.op)",
    how: `<p>The simplest useful circuit: two resistors dividing a 10 V source. The <code>.op</code> directive solves the DC operating point, the voltage at every node and the current in every branch, with capacitors open and inductors shorted.</p>
<p>The midpoint voltage is V<sub>mid</sub> = 10 V × 4.7 kΩ / (10 kΩ + 4.7 kΩ) ≈ 3.197 V, and the current through both resistors is 10 V / 14.7 kΩ ≈ 680 µA. After the run, hover a net on the schematic to read its voltage.</p>`,
    tryIt: ["Change R2 and predict the new midpoint before running.", "Add a load resistor from mid to ground and see the voltage sag.", "Replace .op with .dc V1 0 10 0.1 to sweep the source."],
  },
  "rc_step_sweep.asc": {
    traces: ["V(out)"],
    heading: "RC Step Response with a .step Parameter Sweep",
    how: `<p>The step response of an RC circuit, repeated for three resistor values. The resistor's value is the parameter <code>{R}</code>, and <code>.step param R list 500 1k 2k</code> runs the transient analysis once for each value, so the plot shows three curves.</p>
<p>With C = 100 nF the time constants are τ = R C = 50 µs, 100 µs and 200 µs. Each curve reaches 63% of the step after one time constant and is within 1% after about five.</p>`,
    tryIt: ["Use .step dec param R 100 10k 3 for a logarithmic sweep.", "Step C instead of R.", "Add .meas tran t63 WHEN V(out)=0.632 to measure each time constant."],
  },
  "counter_dac_rc.asc": {
    traces: ["V(dac)", "V(out)"],
    heading: "Mixed-Signal Simulation: Counter, DAC and RC Filter",
    how: `<p>A mixed-signal circuit: a 1 MHz clock drives a 4-bit counter, whose outputs feed a 4-bit DAC with a 0 to 3.2 V range. The DAC output is a 16-step staircase that repeats every 16 µs, and an RC filter (1 kΩ, 2 nF, τ = 2 µs) smooths the steps.</p>
<p>The clock, counter and DAC are event-driven logic parts: TurboSpice simulates them with a digital kernel alongside the analog solver, exchanging values at the exact times the logic changes. The <code>.meas</code> lines check the clock period, the counter's wrap time and the filtered output's average.</p>`,
    tryIt: ["Increase C1 to smooth the staircase further.", "Change the counter's modulus to 10 for a decade counter.", "Plot q0 to q3 to see the digital traces."],
  },
  "ce_amplifier.asc": {
    traces: ["V(out)"],
    heading: "Common-Emitter BJT Amplifier SPICE Simulation",
    how: `<p>A common-emitter amplifier with voltage-divider bias. R1 and R2 hold the base near 2 V, which sets about 1.4 V across the 1 kΩ emitter resistor and so a collector current of about 1.4 mA. The collector then rests around 5.5 V, leaving room to swing both ways.</p>
<p>With the emitter resistor unbypassed, the voltage gain is approximately −R<sub>C</sub> / R<sub>E</sub> = −4.7: the 10 mV, 1 kHz input appears at the collector inverted and about 47 mV in amplitude, riding on the DC level.</p>`,
    tryIt: ["Add a 100 µF capacitor across RE: the gain rises sharply.", "Increase the input to 500 mV to see the output clip.", "Run .ac dec 20 10 10Meg (set Vin to AC 1) for the frequency response."],
  },
  "opamp_inverting.asc": {
    traces: ["V(out)"],
    heading: "Inverting Op-Amp Amplifier: Gain and Bandwidth in SPICE",
    how: `<p>The classic inverting amplifier. The op-amp holds its inverting input at the same voltage as the grounded non-inverting input, so the input current V<sub>in</sub> / R<sub>in</sub> has nowhere to go but through R<sub>f</sub>. The output is therefore −V<sub>in</sub> · R<sub>f</sub> / R<sub>in</sub>: a gain of −10, or 20 dB with the phase turned by 180°.</p>
<p>The gain holds only while the op-amp has gain to spare. The TL072 has a gain-bandwidth product of 3 MHz, and the feedback network returns 1/11 of the output, so the closed-loop bandwidth is 3 MHz / 11, about 270 kHz. Above that the response falls 20 dB per decade.</p>`,
    tryIt: ["Change Rf to 100k: the gain rises to 40 dB and the bandwidth falls to about 30 kHz.", "Swap the TL072 for an LM358 (0.7 MHz) and watch the corner move down.", "Replace the AC source with SINE(0 0.5 1k) and run .tran 5m: the output is an inverted 5 V sine."],
  },
  "sallen_key_lowpass.asc": {
    traces: ["V(out)"],
    heading: "Sallen-Key Low-Pass Filter SPICE Simulation",
    how: `<p>A Sallen-Key filter makes a second-order low-pass from two resistors, two capacitors and an op-amp wired as a unity-gain buffer. With equal resistors, the corner is at 1 / (2π·R·√(C1·C2)) and the Q is √(C1/C2) / 2.</p>
<p>Here R is 10 kΩ, C1 is 22 nF and C2 is 11 nF. The capacitor ratio of two gives a Q of 0.707, the Butterworth response: as flat as possible in the passband, with the −3 dB point at the corner frequency, 1.02 kHz. A decade above, the output is 40 dB down, twice the slope of a single RC.</p>`,
    tryIt: ["Make C1 47n: the Q rises and the response peaks before the corner.", "Scale both resistors to 1k to move the corner to 10 kHz.", "Extend the sweep to 10Meg to see how the op-amp's own bandwidth limits the attenuation at high frequency."],
  },
  "zener_regulator.asc": {
    traces: ["V(out)"],
    heading: "Zener Diode Voltage Regulator: DC Sweep in SPICE",
    how: `<p>A zener diode in reverse across the load, fed through a series resistor. While the input is low the zener doesn't conduct and the output is just the divider of R1 and the load. Once the output reaches the zener's 5.1 V breakdown, the diode takes whatever current is needed to hold it there, and R1 drops the rest of the input.</p>
<p>The sweep shows both regions: a ramp, then a nearly flat line. It isn't perfectly flat, because the zener has resistance of its own (5 Ω in this model): the output rises by about 160 mV as the input goes from 9 V to 15 V.</p>`,
    tryIt: ["Lower RL to 100 Ω: the load takes more current than R1 can supply and regulation is lost.", "Set Rs=1 in the model for a stiffer zener and compare the slope.", "Plot I(D1) to see the current the zener has to absorb at 15 V in."],
  },
};
