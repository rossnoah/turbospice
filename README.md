<h1 align="center">TurboSpice</h1>

<p align="center">A modern circuit simulator and schematic editor that opens your <b>LTspice</b> and <b>KiCad</b> designs</p>

<p align="center">
  <a href="https://turbospice.net"><b>Try it in your browser</b></a> ·
  <a href="https://turbospice.net/download/">Download</a> ·
  <a href="https://turbospice.net/docs/">Docs</a> ·
  <a href="https://turbospice.net/examples/">Examples</a> ·
  <a href="https://discord.gg/T6eGTdXq7m">Discord</a>
</p>

<p align="center">
  <a href="https://turbospice.net"><img src="docs/screenshot.png" alt="TurboSpice with a Sallen-Key low-pass filter open: the schematic below, its Bode plot above" width="900"></a>
</p>

TurboSpice is a circuit simulator with a schematic editor. The engine is written in Rust, and the app runs on macOS, Windows and Linux, or right in your browser.

- Opens LTspice schematics and symbols, and runs LTspice netlists.
- Imports SPICE netlists exported from KiCad.
- Comes with 2,000+ part models and symbols.
- Has a CLI (`tspice`) with JSON output, and an MCP server (`tspice mcp`).

## Install

**In the browser**: nothing to install, and your files stay on your machine: <https://turbospice.net>

**Desktop app**

| System            | Download |
| ----------------- | -------- |
| macOS 11+ (Apple silicon and Intel) | [TurboSpice-mac.dmg](https://download.turbospice.net/latest/TurboSpice-mac.dmg) |
| Windows 10+ (64-bit) | [TurboSpice-windows-x64-setup.exe](https://download.turbospice.net/latest/TurboSpice-windows-x64-setup.exe) |
| Linux (AppImage, x86-64) | [TurboSpice-linux-x86_64.AppImage](https://download.turbospice.net/latest/TurboSpice-linux-x86_64.AppImage) |
| Debian and Ubuntu | [TurboSpice-linux-amd64.deb](https://download.turbospice.net/latest/TurboSpice-linux-amd64.deb) |

**From source**

```sh
cargo build --release                      # the tspice CLI and MCP server
cd app && pnpm install && pnpm tauri dev   # the desktop app
cd app && pnpm dev:web                     # the browser build
```

Building for the browser compiles the engine to WebAssembly (`wasm32-wasip1`) and requires the [WASI SDK](https://github.com/WebAssembly/wasi-sdk/releases): set `WASI_SDK_PATH`, or unpack it into `~/.local`.

## Usage

Run a netlist or a schematic, then look at the result:

```sh
tspice run circuit.cir                        # or circuit.asc
tspice query circuit.raw 'V(out)' --stats     # min, max, average, RMS
tspice plot circuit.raw 'V(out)' -o out.png   # a plot as an image
tspice netlist circuit.asc                    # the netlist of a schematic
tspice lib show res                           # look up a symbol
```

Run `tspice --help` or `tspice <subcommand> --help` for full options.

To use LTspice's own symbol and model library with `.asc` files, point at an installed copy with `--ltspice-lib DIR` or `$TSPICE_LTSPICE_LIB`. Vendor-encrypted models are not supported.

### With an AI agent

```sh
claude mcp add tspice -- /path/to/turbo-spice/target/release/tspice mcp
```

In the desktop app, Tools ▸ Connect AI Assistant sets this up for Claude Code, Codex and other MCP clients.

## License

MIT (see `LICENSE`).
The device models translated from third-party reference code (BSIM1/2/3/4, BSIMSOI, HiSIM_HV,
Mextram, VBIC, EKV, TXL/CPL) are under their original licenses; see `THIRD_PARTY_NOTICES.md` and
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
