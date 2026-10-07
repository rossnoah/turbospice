# turbo-spice: agent dogfooding feedback

Date: 2026-10-07. Binary: `target/release/tspice` 0.1.0. I used only the CLI (`--json`) and `tspice mcp` (a Python script speaking newline-delimited JSON-RPC). Cross-checks used LTspice 26.1.1 through `re/scripts/ltspice-run`. Repro netlists are in `docs/agent-feedback/`.

## Tasks done, and how they compared with LTspice

| Task | Result | vs LTspice |
|---|---|---|
| RC LPF at 1 kHz, `.ac` + `.meas WHEN mag=0.707` | f3dB 1000.97 Hz | identical to 12 digits, AC `.meas` text quirks included |
| CE amp (2N3904-like), `.tran` gain, `.step` Rc 2.2k/4.7k/6.8k, `.ac` | gain 104.6/208.8/223.5 (step 3 clips); AC 46.50 dB at 1 kHz; fH 11.98 MHz | match to 6 digits |
| Buck 12→5 V 1 A, ideal S + D, `.step` L×C | Vout 5.099 V, eff 95.5 %, ripple 10.9 mV at 22u/47u | **differs** (see P1-4). tspice matches LTspice only once LTspice's tolerances are tightened |
| E-source opamp subckt, inverting ×-10 | 19.9985 dB, f-3dB 89.89 kHz | identical |
| MCP schematic (create_design, edit_schematic, run, read, plot) | worked first try; PNG Bode plots look correct | netlist byte-identical to LTspice `-netlist`; f3dB identical |
| Error netlists | parse errors are good; topology and `.meas` errors are weak | see P1-2, P2 |

Overall, results are accurate and the core agent flow works well. The problems are performance, robustness on degenerate topologies, and JSON ergonomics.

---

## P0: bugs

1. **`.meas` with an expression over two signals is about 0.5 ms per point.** For example, `AVG V(out)*I(RL)` or `AVG V(a)*V(b)`. On a 100k-point run, the simulation takes 30 ms and the meas takes **57 s**. With one signal (`V(a)*2`, `I(RL)*1`) it's instant. Every efficiency measurement (`AVG V*I`) hits this. Repro: `slow-meas-two-signals.cir`. The cost is linear in the point count, so the expression is probably re-resolved or re-compiled for every sample.
2. **Floating nodes cause a hard failure; LTspice simulates them.** Examples are a capacitor to a dangling node, or an isolated resistor. tspice reports `singular matrix: check node c` in both `.op` and `.tran`. LTspice converges, giving V(c)=V(b) and V(d)=V(e)=0. A typical agent-drawn schematic with one stray part (I hit this in the MCP flow) therefore won't simulate at all. Repro: `floating-node-singular.cir`. LTspice probably uses gmin/cshunt to ground; do the same, and add a *warning* naming the dangling nodes.
3. **"time step too small" where LTspice succeeds.** This is a switch-and-diode buck with `.options reltol=1e-4` and `.tran 0 100u 0 50n`. It fails at a switch turn-on edge (t=95.0005 µs); LTspice finishes in 0.085 s. It also fails with reltol=1e-5 and maxstep 5n, which is exactly what you'd do to check convergence. The failure writes no partial `.raw`, and the error doesn't name a node or device. Repro: `reltol-timestep-too-small.cir`.
4. **Lines after `.end` are executed.** LTspice ignores them. A `.meas` after `.end` runs in tspice and silently produces a result that LTspice wouldn't. Repro: `after-end.cir`. Either ignore those lines with a warning, or match LTspice.

## P1: results that differ from LTspice

5. **Buck ripple and Vout differ from LTspice at default tolerances.** At L=10u/C=22u, ripple is 44.8 mV in tspice and 69.0 mV in LTspice; at 22u/47u it is 10.9 vs 21.0 mV, and Vout is 5.0991 vs 5.1028 V. LTspice's default run has a ±5 mV slow wander that tspice doesn't. With `reltol=1e-5` and maxstep 5n, LTspice gives 10.89 mV and 5.0991 V, the same as tspice. So tspice is the more accurate one, but **a <50 mV spec passes in tspice and fails in LTspice**. Since the README promises LTspice conformance, document this or add a conformance case. Repro: `buck-default-tolerance.cir`.

## P1: diagnostics

6. **`.meas` syntax errors aren't caught by `check`, and the run still reports `status: ok`.** The diagnostic has no line number and leaks Rust Debug output: `MeasSyntaxError { msg: "expected a measurement keyword", text: "..." }`. LTspice refuses to run and points at the token: `(6): syntax error` with a caret. Failure reasons such as "unbalanced parentheses" and "AT outside the data" appear only in the JSON; the CLI output and the `.log` print only `Measurement "m4" FAIL'ed`. Repro: `meas-syntax-error.cir`.
7. **Paralleled voltage sources** give `singular matrix: check node I(V2)`, and only at run time; `check` reports 0 errors. LTspice says "Voltage source V2 and voltage source V1 are paralleled ... add some series resistance". Detect V/L loops and C/I cutsets during elaboration. Repro: `vsource-loop-diagnostic.cir`.
8. **Schematic diagnostics point at the generated `.net` file.** For example, "More than one analysis specified" is reported at `sch_rc.net` line 9. Map it back to the `.asc` TEXT item index or the instance name, since that's what `edit_schematic` targets take.
9. **No connectivity warnings while editing a schematic.** I placed a part with both pins unconnected, drew a wire ending 6 units from a pin, and moved C1 off-grid by dx=5. All of these returned `diagnostics: []`. Warn about unconnected pins, dangling wire ends and off-grid symbols in the `edit_schematic` result. That's the cheapest place to catch the problem in P0-2.
10. **Error text needs work in a few places:**
    - `no such item: Instance { name: "R9" }` leaks Debug formatting.
    - `symbol "resistor" not found` should suggest `res`.
    - `.trna` should suggest `.tran`.
    - `2N9999` undefined model: list the models that are defined.
    - `step 9 out of range` should give the valid range. It also exits with code 1, which is documented as a circuit failure; it should be 2, a usage error.
11. **`R1 a b 1kk` is accepted silently.** This is LTspice-compatible, but a `check` *warning* such as "trailing 'k' ignored" would catch real typos.

## P1: JSON and schema confusion

12. **Step indexing differs between tools.** `measurements[].step` is 1-based, but `get_raw_info.steps[].index`, `read_waveforms.steps` and `query --step` are 0-based. Pick one, or give both fields distinct names (`step_index`, `step_number`).
13. **Stepped measurements don't include step parameters.** An agent sweeping Rc or L×C has to call `get_raw_info` and join on the index, and the base differs (item 12). Put `params: {l: 1e-5, c: 2.2e-5}` on each measurement entry. Better still, return a compact table: `{name, params_cols, rows: [[l, c, value], ...]}`.
14. **AC `.meas` `value` is ambiguous.**
    - For `FIND V(out)`, `value` is the *real part* (0.5005) and `imag` is separate.
    - For `FIND db(V(out))`, `value` is dB, `imag` is an odd LTspice artefact, and `text` reads "(34.58dB, -29.7°)", a dB-of-dB quirk.
    - For `FIND ph(V(out))`, `text` reads "(33.06dB,180°)".

    This faithfully matches LTspice, but an agent reading `value` for `FIND V(out)` gets the wrong number. Add explicit `mag`, `db` and `phase_deg` fields for complex results.
15. **The `run` and `meas` JSON use different shapes.** `run --json` uses `measurements[]`; `meas --json` and `evaluate_meas` use `values[]` plus `log` and `errors`. Unify them.
16. **`edit_schematic` `place_symbol` has an untyped `orientation`** (string or null, no enum). Give it the enum `R0..R270, M0..M270` and explain the rotation convention. `place_symbol` effects don't return the *absolute* pin coordinates of the placed part. I had to compute the R90 transform myself from `get_symbol`'s pins in symbol coordinates. Return `pins: [{name, x, y}]` in the effect.
17. **Symbol names have a double backslash in JSON** (`"OpAmps\\\\opamp2"`, meaning a literal `\\`). It's unclear whether `place_symbol` wants one backslash or two. Accept both and `/`, and say so in the schema.
18. **`get_operating_point` error is unclear.** On a stepped `.tran` it says `no operating point (.op, or .tran/.ac without uic)`, which reads as if `uic` were required. It should say "stepped runs don't store the initial OP; add .op" or similar. Ideally, store it.

## P2: token efficiency

19. **Every MCP result is sent twice**, as `content[0].text` and as `structuredContent`. A stepped `run_simulation` is 7.2 KB, about 3.3 KB of it duplicated. Make the text a short summary, or the JSON alone.
20. **Measurement entries are verbose.** Each one repeats `from`, `to`, `ok`, `text` and `value`; 24 meas×step entries came to about 3 KB. Use the table form from item 13, and drop `text` when it equals `value`.
21. **Single-precision data carries 16 digits.** For example, `5.094108581542969`. Round to the stored precision (about 7 significant digits) in `read_waveforms`, `get_signal_stats` and `query`.
22. **Bulky `timing` field.** `timing` is in every run result with 15-digit milliseconds. Round it, or put it behind `verbose`.
23. **`search_symbols` returns full absolute paths** (long Wine-bottle paths) and no description. Return `{name, description, prefix, source: builtin|ltspice}`. Ranking is noisy: `res` returns `fra` and `TVSdiode` in the top 5.
24. **`get_signal_stats` on AC data reports `fall_time`/`settling_time` in Hz.** In the CLI this shows as "fall 6.19e4, settling 9.33e4", which is meaningless. For AC, report the peak, the -3 dB points and the unity-gain crossing instead.

## P2: decimation and plots

25. **`max_points` decimation on a log AC sweep buckets linearly in Hz.** With `max_points: 10`, the x values are 10, 23988, 25118, 47863, … 100k, so the whole 10 Hz–20 kHz region, including the corner, collapses to one point. It also returned 8 points when 10 were asked for. Bucket in log-x for `dec`/`oct` sweeps. Repro: `ac-decimation-linear.cir`.
26. **Plot tick labels are ambiguous.** They are uppercase SPICE suffixes without units: `1M`, `500U`, `2.98M` for milliseconds. "1M" reads as mega to most people and models. Use `1ms`, `500µs`, `10kHz`.
27. **`plot_waveforms` can't do a Bode plot.** It can't show magnitude and phase together or use two y-axes, so mag and phase take two calls and two images.
28. **`plot_waveforms` can't write the PNG to disk.** It returns base64 only, so to save it or show it to a user I had to decode the base64 myself. Add an `output_path`.
29. **CLI `plot` lacks options that MCP has.** It has no `--complex-part`, `--log-x` or `--polar`. Its `RESULTS`, `SIGNALS`, `--output`, `--from`, `--to` and `--step` have no help text, and neither do `query`'s `--from` and `--to`.

## P3: missing tools and features that agents would use

- `sweep_summary`: per-step meas table with params (see items 13 and 20). This is the most common thing I wanted after `.step`.
- `ac_metrics(signal)`: DC gain, f-3dB, unity-gain frequency, phase and gain margin, peaking, in one call. I computed f-3dB with `WHEN db(..)=gdc-3` by hand each time.
- `power_metrics`: average power in/out per source or element and efficiency, without hand-writing `-V(vin)*I(VIN)`, which also hits P0-1.
- `simulate_text`: run netlist text without creating a file first.
- Human `run`/`query` output for stepped runs should show the step params (`step 0 (rcv=2.2k)`), not just the index.
- `check` could add an "agent lint" pass: floating or single-connection nodes, V-loops, unused `.model`s, `.meas` referencing nonexistent nodes, and suspicious values (`1kk`, `1M` used to mean mega).

## What worked well (keep it)

- The numbers match LTspice to 6–12 digits on AC, BJT `.step` transient, the opamp subckt and the schematic netlister, including LTspice's `.meas` text quirks.
- Parse diagnostics: file, line and column, a span, a caret, the `source` line and a stable `code` (`undefined-model`, `undefined-param`, `node-count`, `file-not-found`).
- The `read_waveforms` size cap error explains exactly how to narrow the read. Unknown signals list the available names.
- `edit_schematic` batches with per-op effects, auto InstName, `text_matching` targets and undo all worked first try. Bad op or orientation errors list the valid values.
- Exit codes are as documented (4 for a missing file, 1 for a failure), and `--json` errors include `exit_code`.
