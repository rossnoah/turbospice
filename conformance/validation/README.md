# Held-out real-world validation dataset

The conformance harness (`conformance/circuits`, `conformance/golden`) asks whether TurboSpice
computes what LTspice computes. This dataset asks a different question: **does a TurboSpice
library model, simulated by TurboSpice, behave like the real part?** It compares simulations
with datasheet specifications and published measurements that the model was *not* fitted to.

```sh
cargo build --release -p tspice-cli
python3 conformance/validation/score.py            # all subjects; writes docs/validation/REPORT.md
python3 conformance/validation/score.py 1N4148     # subjects whose name contains a filter
python3 conformance/validation/score.py --json /tmp/v.json --report /tmp/v.md
```

The scorer prints the fraction of checks inside their real-world limits, per subject and in
total, and lists every check that falls outside. `docs/validation/REPORT.md` is the generated
report, with `findings.md` (the model errors the dataset exposed, and what was done) included
at its top.

## Layout

| Path | What |
|---|---|
| `parts/<part>.json` | One library part: what its model was fitted to, the held-out checks, their sources |
| `apps/<name>.json` | One application circuit with published measured performance |
| `circuits/<subject>/*.cir` | The circuits the checks run. They load models with a relative `.lib` from `library/` (discretes) or by name from `library/sub` (ICs), so they always test the current library |
| `score.py` | Runs every circuit once with `target/release/tspice` and scores the checks |
| `findings.md` | Model errors found with this dataset, with the fix or the reason there is none |

## The split: fitting targets vs held-out checks

Every library model was made from a stated list of datasheet figures (for discretes,
`library/models/datasheet_figures.json`; for ICs, the source block at the top of each
`library/sub/<part>.sub`). Each subject file copies that list into `fit.targets`. A quantity
is a **held-out check** only if it is not in that list and cannot be computed from it by the
fitting relations in `library/models/PROVENANCE.md`. Typical held-out quantities:

- **Temperature behaviour.** Every model was fitted at 25 C. Checks at -55 to 150 C test the
  temperature parameters (EG, XTI, XTB, TCs) that the fits left at defaults.
- **Other operating regions.** Forward voltage 10x above the highest fitted current, leakage,
  capacitance across the bias range when only one bias point was fitted, output
  characteristics.
- **Dynamic behaviour not fitted.** Switching delay, rise and fall times when only storage
  time or capacitances were fitted; slew-limited and small-signal transient responses; gain
  and phase vs frequency away from the fitted GBW.
- **Second-vendor data.** Where a datasheet from another manufacturer of the same JEDEC part
  is available, its data is held out from a model fitted to the first vendor (1N4148,
  PMBT3904), which is how the model will be used.
- **Application circuits.** Published measured behaviour of a whole circuit (regulator
  ripple rejection and load-step response, comparator response with overdrive, op-amp pulse
  response) built around the part.

Rules for the data:

1. Datasheet numbers and curves are facts; they are recorded as numbers with a citation
   (document, revision, table or figure). No vendor model file is used, read or copied, and
   no vendor model text is stored here.
2. Nothing in a `fit.targets` list is scored.
3. Limits come from the real-world data only; a check's interval is never adjusted after
   seeing the simulated value. The tolerance classes below were fixed before the first scoring
   run and are the same for every part.
4. A library model is changed only when a check exposes a **clear model error** (a fitting
   input that contradicts the datasheet it cites, or a parameter that contradicts the device
   physics in the published literature), never to move a held-out check inside its limits.
   Each such change is recorded in `findings.md`. After a fix the check stays in the
   dataset; it is no longer independent evidence for that parameter, and `findings.md` says so.

## Check types and limits

A check is one simulated quantity (a `.meas` result, or a Python expression over the
circuit's `.meas` results, such as a difference between two temperatures) with a real-world
interval:

- **`"type": "table"` with `min` / `max`:** a datasheet limit, used exactly as printed. A
  model is a typical part, so it must lie inside the guaranteed limits.
- **`typ` with a `class`:** a typical value from a table or a curve. The interval is
  `typ ± (max(rel·|typ|, abs) + dig)`, or `typ ×/÷ factor·(1 + dig)` for the logarithmic
  classes, where `dig` is the stated digitization error of that reading.

| Class | Band | Used for |
|---|---|---|
| `voltage` | ±5 % or ±20 mV, whichever is larger | junction and output voltages |
| `drift` | ±25 % | change of a quantity with temperature (a difference, so the 25 C fit cancels) |
| `ratio` | ±20 % | ratios of the same quantity (hFE at 150 C / hFE at 25 C) |
| `gain` | ±35 % | current gain, transconductance, open-loop gain |
| `time` | ±35 % | switching, delay, response and recovery times |
| `cap` | ±25 % | capacitance and charge |
| `current` | ±20 % | forward and operating currents |
| `resistance` | ±25 % | on-resistance, impedance |
| `freq` | ±30 % | bandwidths, corner and oscillator frequencies |
| `db` | ±3 dB | gains and rejection ratios in dB |
| `phase` | ±10° | phase |
| `eff` | ±3 points | efficiency |
| `overshoot` | ±0.10 | step overshoot or undershoot as a fraction of the step (added with the first op-amp subject, before it was scored) |
| `transient` | ±35 % | peak deviation of a load- or line-step response (added with the first regulator transient, before it was scored) |
| `leak` | ×/÷ 3 | leakage currents |
| `decade` | ×/÷ 3.16 | quantities that spread over decades (distortion, noise) |

A check marked `"modelled": false` measures an effect that the model's own header says it
does not model (for example op-amp distortion). It is scored like any other check; the report
also gives the fraction without those checks.

## Digitization

Curves were read from the vendor PDF rendered at 250-300 dpi, on the figure's own grid. Each
subject's `notes` give the scale (pixels per volt or per decade) and the reading error, which
is the `dig` of its checks: typically ±0.005-0.01 V on a linear voltage axis, ±2-3 % on a
log-log capacitance plot, ±10 % on a leakage plot. Where a curve is a straight line on its
axes (for example 1N4148 VF vs temperature), it was read at its two ends and interpolated.

## Circuits

- Simulations run at 25 C with `TNOM = 25` (`.options tnom=25` and `.temp 25`), so the models'
  fitted parameters apply at the datasheet's 25 C. Other temperatures use the instance
  parameter `temp=`, so one circuit can hold every temperature.
- Every circuit is self-contained apart from the library; run one by hand with
  `TSPICE_LIBRARY=$PWD/library target/release/tspice --no-ltspice-lib run <circuit>`.
- Capacitance is |I|/(2πf) of a 1 V AC source on the DC reverse bias, at the datasheet's 1 MHz
  (the imaginary part of I for a Schottky, whose leakage conductance is not negligible).

## Adding a subject

1. Collect the datasheet or application note; note its revision and URL.
2. List the model's fitting targets (`fit.targets`).
3. Choose held-out quantities, read them (state the scale and reading error in `notes`), and
   write the circuit(s) that measure them.
4. Run `score.py <name>` and record the result without changing any limit. If a check exposes
   a clear model error, fix the model's *fitting* inputs or physics, note it in `findings.md`,
   and regenerate the library (see `library/INDEX.md`).
