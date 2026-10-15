# TurboSpice (repo: turbo-spice)

A circuit simulator and schematic editor. It reads LTspice and KiCad designs today. The engine, CLI and MCP server are a Rust workspace (`crates/`). The desktop app is React in Tauri v2 (`app/`). The full design is in `docs/PLAN.md`.

## Clean-room rule (mandatory)

- **Don't port LTspice code.** We reimplement LTspice's *behaviour*, never its code.
- **Implement from these sources only:**
  - `re/docs/` behavioural specs (spec/, formats/, ui/);
  - published literature (SPICE3, Nagel, Kundert, the device model manuals);
  - permissively licensed reference code, with attribution;
  - black-box oracle runs.
- **Never read decompiled or disassembled output** (`*.asm`, Ghidra projects, reverse-engineering notes). None of it is kept in the repo. Never transcribe binary logic into code.
- **Never ship ADI's files:** symbols, models, help text, examples or icons. Our tests use our own circuits.
- **Never decrypt vendor-encrypted models.**

## Layout

| Crate | Role |
|---|---|
| `tspice-units` | Numbers with engineering suffixes, with LTspice quirks: `M`=milli, `MEG`, `3k4`=3.4k, trailing letters ignored |
| `tspice-expr` | Expression AST, parser, evaluator, derivatives. Shared by params, B-sources, `.meas` and waveform math |
| `tspice-netlist` | Lossless parser for the LTspice dialect, plus elaboration into `circuit::FlatCircuit`. **`circuit.rs` is the front-end/simulator contract** |
| `tspice-schematic` | `.asc`/`.asy`/`.plt` read/write (byte-exact round-trip), symbol search, schematic→netlist |
| `tspice-sparse` | Sparse LU with refactorization |
| `tspice-sim` | MNA engine, devices, analyses (`FlatCircuit` → `tspice_wave::dataset::Dataset`) |
| `tspice-wave` | **`dataset.rs` is the results contract.** Also LTspice `.raw` read/write, decimation, FFT, `.meas` |
| `tspice-session` | Documents, operations, undo, jobs. The single API for the app, CLI and MCP |
| `tspice-mcp` | MCP server |
| `tspice-cli` | The `tspice` binary |

Other directories:
- `conformance/`: differential tests against real LTspice. Goldens are generated with `re/scripts/ltspice-run`.
- `app/`: Tauri + React (pnpm).

## Conventions

- **Rust:** edition 2024; `cargo fmt`; `cargo clippy --workspace --all-targets` must be clean; no `unsafe` without a comment explaining why.
- **Errors:** `thiserror` in libraries, `anyhow` only in binaries.
- **Contracts:** extend `circuit.rs` and `dataset.rs` additively (add fields and variants). Coordinate before renaming anything.
- **Tests:** each crate gets unit tests. Cross-crate behaviour is tested in `conformance/`.
- **App state:** anything the app remembers between launches goes in the settings (`defineSettings` or `settingsStore` in `app/src/settings/`), never in `localStorage` directly. That way it is saved to `settings.json`, survives a web view reset, and is covered by Export/Import. A test enforces this.
- **Done means `cargo test --workspace` passes.**
- **Spec ambiguities:** when the spec marks something UNCERTAIN, answer it with the oracle and record the answer in `re/docs/spec/answers.md`, with the circuit and the observed result.

## Oracle (real LTspice, local only)

`re/scripts/ltspice-run path/to/file.cir [flags]` runs LTspice 26.1.1 headless via Wine. It takes about 1.5 s and writes `.log` (UTF-16LE), `.raw`, `.op.raw` and `.db` next to the input. To get netlist output from a schematic, pass `-netlist`.

- Use `.options numdgt=16 plotwinsize=0` in golden circuits so they get full precision and no compression.
- Run many circuits in parallel only in small batches of 4–6.
- Don't `pkill -f LTspice.exe`, because that pattern also matches Ghidra.
- To reset the oracle, run `re/runtime/LTspice.app/Contents/SharedSupport/ltspice/bin/wineserver -k`.
- If a run hangs, a hidden dialog is up. List windows with `bin/wine --bottle=default winedbg --command "info wnd"`.
- If the oracle breaks (missing `re/runtime`, or logs say 26.0.2), rebuild it with `re/scripts/setup-oracle.sh`. Never commit anything under `re/runtime` (a committed symlink once wiped it).

## Toolchain

- **Rust:** run `source ~/.cargo/env` first if `cargo` isn't on PATH.
- **Node:** 24 with pnpm.
