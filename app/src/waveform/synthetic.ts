/**
 * Synthetic large datasets for performance testing (no files needed):
 * a linear chirp and a PWM signal with a slowly varying duty cycle.
 */
import type { WaveDataset } from "../model/wave";

export function makeSyntheticDataset(points = 5_000_000, duration = 1): WaveDataset {
  const n = Math.max(2, Math.floor(points));
  const t = new Float64Array(n);
  const chirp = new Float64Array(n);
  const pwm = new Float64Array(n);
  const f0 = 5;
  const f1 = 2000;
  const k = (f1 - f0) / duration;
  const fPwm = 500;
  for (let i = 0; i < n; i++) {
    const ti = (i / (n - 1)) * duration;
    t[i] = ti;
    chirp[i] = Math.sin(2 * Math.PI * (f0 * ti + 0.5 * k * ti * ti)) * (0.8 + 0.2 * Math.cos(2 * Math.PI * 3 * ti));
    const duty = 0.5 + 0.4 * Math.sin(2 * Math.PI * 2 * ti);
    const phase = (ti * fPwm) % 1;
    pwm[i] = (phase < duty ? 3.3 : 0) + 0.02 * Math.sin(i * 0.37);
  }
  return {
    title: `Synthetic ${n.toLocaleString("en-US")} points`,
    analysis: "tran",
    complex: false,
    logX: false,
    variables: [
      { name: "time", kind: "time" },
      { name: "V(chirp)", kind: "voltage" },
      { name: "V(pwm)", kind: "voltage" },
    ],
    runs: [{ params: [], points: n, re: [t, chirp, pwm] }],
    meta: {},
  };
}
