# TurboSpice status (stopping point, 2026-10-09)

## Where things stand
- **Conformance vs LTspice 26.1.1:** 1,570 tests, 1,535 pass, 0 fail, 35 documented known-diffs (`conformance/REPORT.md`).
- **Spec-wide coverage sweep:** 778/809 (96.2%) at the last full regeneration (`docs/parity/COVERAGE.md`). Round 7 explained the remaining items rather than fixing them.
- **ADI examples:** 80/82 Educational; 16/16 Applications that don't need ADI's encrypted models (`docs/parity/ENGINE-STATUS.md`).
- **Benchmark** (191 circuits; `docs/bench/REPORT.md`), accuracy W/T/L:
  - vs LTspice 23/152/6 (at least as good);
  - vs ngspice and vs QSPICE, better (p<0.001).
- **Error vs runtime** (`docs/bench/PARETO.md`, provisional; timed under load): TurboSpice reaches every error target first in nearly all cases.
  - vs LTspice: ~0.15-0.2× the time as run (~0.22-0.31× est. native x86).
  - vs ngspice: ~0.6-0.75×.
  - vs QSPICE: ~0.15-0.18×.
- **Real-world validation** (`docs/validation/REPORT.md`): 152/282 held-out datasheet and measured-data checks inside limits (54%). This exposes MODEL errors to fix: diode leakage, op-amp output stages, regulator loop dynamics, and others.
- **Library:** 318 parts with datasheet tests (`library/INDEX.md`).
- **Mixed-signal:** milestone 1 is merged (event-driven 0/1/X/Z kernel, exact-time A/D boundaries, digital primitives; `docs/spec/digital.md`). The app shows digital traces and buses.
- **App:**
  - Office-style ribbon; command targeting by pane; tools finish after one action (Shift repeats).
  - LTspice and modern cursor readouts; 3 plot styles; start page; live MCP attach to the running app.
- **Installed:** `~/.local/bin/tspice` plus library; Claude Code MCP server `tspice` (32 tools). Update with `scripts/install-local.sh`.

## Open items (next rounds)
1. **Model quality from validation:** diode leakage and grading, rectifier Rs, zener tempco, op-amp output and CMRR, regulator loops, NE555 timing, LM393 falling edge, TL431 gain. Fix by re-fitting on FITTING data only.
2. **Validation coverage:** most library parts have no held-out checks yet. Add regulator efficiency and measured filter responses.
3. **Known-diffs (35):**
   - MOS2/3/6 Meyer transients;
   - `rand()`;
   - BSIM3 nqsmod;
   - switch and A-device event timing;
   - IGBT off-state;
   - diode tt ringing rule;
   - some LTspice artefacts.
4. **Pareto re-time:** re-time on a quiet machine (`cargo run --release -p tspice-bench -- --pareto --force all`); fill the 4 missing LTspice cases.
5. **Mixed-signal milestone 2:** the WASM user-block ABI, Verilog subset (`docs/ideas/MIXED-SIGNAL.md`).
6. **QSPICE oracle:** its bottle was deleted with `re/runtime` and must be reinstalled from ~/Downloads/InstallQSPICE.exe if needed. It is dev-only; no QSPICE code ships.
7. **Speed:** MC1648 and the IGBT `.dc` sweep are still slower than LTspice.
8. **Cathode:** the TurboSpice-side slice is done (`tspice kicad import`, `import_kicad` MCP tool). The cathode side is not started (`docs/integration/CATHODE-SLICE-1.md`).

## Oracle
`re/scripts/setup-oracle.sh` rebuilds the LTspice 26.1.1 runtime (`re/runtime`, gitignored) if it's ever missing or reports 26.0.2.
