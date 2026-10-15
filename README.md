# TurboSpice

A modern circuit simulator and schematic editor. The engine is written in Rust. The desktop app is React, running in Tauri on Windows, macOS and Linux, and the same engine runs in the browser as WebAssembly. It is built to be driven by AI agents as well as people.

TurboSpice brings in designs from the tools engineers already use. LTspice and KiCad are supported today.

- **Opens LTspice files directly.** Reads `.asc`, `.asy` and `.plt`. Unedited schematics save back byte-for-byte, and the netlister matches LTspice's `-netlist` output.
- **Same netlist dialect as LTspice**, including its quirks (`M` means milli, `3k4`, `^` as XOR, hidden inductor and capacitor parasitics, and so on). See `re/docs/spec/`.
- **Writes LTspice-compatible output:** `.raw` (binary and ASCII), `.log`, `.meas` results and the `.db` file.
- **Measured, not claimed.** Every circuit under `conformance/` is checked differentially against a reference simulator (currently LTspice 26.1.1); the results are in `conformance/REPORT.md`.
- **Agent-first.** The `tspice` CLI has JSON output and stable exit codes. `tspice mcp` is an MCP server with 32 tools, and `tspice serve` is a JSON-RPC daemon.
- **Takes circuits from KiCad.** KiCad's SPICE exports are recognised and lowered, and `tspice kicad import` turns a KiCad/Cathode hand-off bundle into a subcircuit plus testbench, with generic stand-ins for parts that have no model (`docs/integration/`).

## Quick start

```sh
cargo build --release
./target/release/tspice run circuit.cir            # or .asc
./target/release/tspice query circuit.raw 'V(out)' --stats
./target/release/tspice plot circuit.raw 'V(out)' -o out.png
./target/release/tspice mcp                         # MCP server over stdio

cd app && pnpm install && pnpm tauri dev            # desktop app
cd app && pnpm dev:web                              # browser build, no server needed
```

### In the browser

`pnpm build:web` (in `app/`) builds a static site in `app/dist-web/`. The engine is compiled to WebAssembly (`wasm32-wasip1`) and runs in Web Workers. Files live in the browser (IndexedDB), and Open/Save upload and download them. Building it needs the [WASI SDK](https://github.com/WebAssembly/wasi-sdk/releases) for bundled SQLite: set `WASI_SDK_PATH`, or unpack it into `~/.local`. Serve the site with `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`. A `_headers` file is included for Netlify and Cloudflare Pages. Without these headers it still runs, but Stop discards partial results and Pause is unavailable. Not available in the browser: live waveforms during a run, an installed LTspice library, and the agent (MCP) attach.

To use LTspice's own symbol and model library for `.asc` files, point at it with `--ltspice-lib DIR` or `$TSPICE_LTSPICE_LIB`. TurboSpice ships its own open primitive symbols in `library/sym`. Vendor-encrypted models are not supported.

### Using it from an AI agent (Claude Code etc.)

```sh
claude mcp add tspice -- /path/to/turbo-spice/target/release/tspice mcp
```

## Layout

| Path | What |
|---|---|
| `crates/tspice-units`, `tspice-expr` | numbers with engineering suffixes (including LTspice's quirks); the expression language and its derivatives |
| `crates/tspice-netlist` | parser and elaboration into a flat circuit |
| `crates/tspice-schematic` | `.asc`/`.asy`/`.plt` files, connectivity, netlister |
| `crates/tspice-sparse`, `tspice-sim` | sparse LU; MNA simulator, devices, analyses |
| `crates/tspice-wave` | `.raw` I/O, results store, FFT, `.meas` |
| `crates/tspice-session` | the single API used by the CLI, MCP and the app |
| `crates/tspice-cli`, `tspice-mcp` | the `tspice` binary and the MCP server |
| `app/` | Tauri + React desktop app |
| `conformance/` | differential tests against reference simulators (LTspice today) |
| `re/docs/` | behavioural specs from the reverse engineering (see `CLAUDE.md` for the clean-room rules) |
| `docs/PLAN.md` | architecture and roadmap |

## License

Proprietary: Copyright (c) TurboSpice contributors. All rights reserved (see `LICENSE`).
The device models translated from third-party reference code (BSIM1/2/3/4, BSIMSOI, HiSIM_HV,
Mextram, VBIC, EKV, TXL/CPL) keep their own terms; see `THIRD_PARTY_NOTICES.md` and
`third_party/notices/`.

## Acknowledgments

The BSIM3 and BSIM4 MOSFET models are translations of the Berkeley reference
implementations developed by the UC Berkeley BSIM Research Group (Copyright
Regents of the University of California). They are used under the BSIM terms
of use; see `third_party/bsim/README.md`.

The BSIM1 and BSIM2 MOSFET models are translations of the Berkeley SPICE3 sources
(Copyright 1990 Regents of the University of California; BSD license).

The BSIMSOI MOSFET model (level 9) is a translation of the BSIMSOI 3.2 reference
implementation developed by the UC Berkeley BSIM Research Group (Copyright Regents of the
University of California), used under the BSIM terms of use.

The HiSIM_HV MOSFET model (level 73) is a translation of HiSIM_HV 1.2.1, developed by
Hiroshima University and STARC (Semiconductor Technology Academic Research Center).
HiSIM (Hiroshima University STARC IGFET Model) Copyright (C) 2010 Hiroshima University &
STARC. Used under the HiSIM_HV Distribution Statement and Copyright Notice.

The Mextram bipolar transistor model (level 504) was developed by NXP Semiconductors,
Delft University of Technology and Auburn University (Copyright (c) 2000-2007 NXP
Semiconductors, (c) 2007-2014 Delft University of Technology, (c) 2015 Auburn University).
TurboSpice's implementation is a translation of the Mextram Verilog-A reference code, used
under the Mextram intellectual property notice, disclaimer and license.

The EKV 2.6 MOSFET model (levels 12, 44, 55) follows the EPFL-EKV model equations (EPFL) and
the FOSS EKV 2.6 Verilog-A model (Educational Community License 2.0).
