# QSPICE file types, compared with LTspice

Sources: our oracle runs (see [oracle.md](oracle.md)), a listing of the QSPICE install by
extension, the help's command-line and inter-process pages (read for behaviour), and our own
probes in `scratch/qspice-qsch/`. Clean-room: no QSPICE content is reproduced.

## Inventory

| QSPICE | holds | written by | LTspice counterpart | notes |
|---|---|---|---|---|
| `.qsch` | schematic. Nested `«…»` blocks, cp1252 with UTF-8 strings, every symbol embedded | QUX | `.asc` | see [qsch-format.md](qsch-format.md). Self-contained: no library is needed to open or netlist it |
| `.qsym` | one symbol: graphics, attribute texts (possibly programmable), pins, device type, optional model file | QUX symbol editor | `.asy` | same syntax as `.qsch` with a `«symbol` root ([qsch-format.md §8](qsch-format.md#8-qsym-symbol-files)). Used for browsing, placing and `LOOKUP<>` inheritance; never re-read for a placed component. The install ships about 200, grouped by vendor and in `Behavioral/` |
| `.cir` (also `.net`, `.sp`, any text) | SPICE netlist in QSPICE's dialect (`Ø`/`¥`/… devices, `«»` port groups, `´type` suffixes, `//` comments), cp1252 | `QUX -Netlist` writes `<stem>.cir` | `.net` / `.cir` | first line `* <schematic path>`, LF. The simulator takes any file name; by convention the first line is a title. A netlist whose first line is `#!SCPI` is not a circuit but an instrument script ([ux-ideas.md](ux-ideas.md) idea 22) |
| `.qraw` | waveform data: UTF-8 text header plus binary or ASCII data, all float64 | QSPICE64/80 (`-r`) | `.raw` | see [qraw-format.md](qraw-format.md). Can contain *procedures* (data replaced by a formula to save space), so third-party tools should go through `QUX -Export` |
| `.qopraw` | the DC operating point as a one-point `.qraw` (`Plotname: Operating Point`, a `.param temp` line, `.alias I(R…)` lines expressing resistor currents as formulas of node voltages) | simulator with `-Op` (QUX always passes it) | `.op.raw` | used to annotate the schematic with bias values. The help calls it `.opraw`; the build we ran wrote `<stem>.qopraw` [probe] |
| console text (`-o <file>`) | the netlist path, warnings, `.step` progress, fatal errors, elapsed time | simulator | `.log` | QSPICE writes no `.log` of its own. Under QUX this text goes to the docked console pane, and our runner saves it as `<stem>.log` |
| `.meas` / `.four` results | QPOST prints `.meas` and `.four` results as text, one line per step | QPOST (`-o`) | the `.log` (LTspice puts `.meas` results in the log) | our runner saves them as `<stem>.meas`. QPOST takes a netlist plus a `.qraw`, so measurements can be rerun without simulating |
| `.csv` / ASCII / reduced `.qraw` / `.s2p` | traces extracted by expression, resampled to N points or `all` | `QUX -Export` | Export data as text (`.txt`) | exposes the waveform expression compiler to scripts |
| plot configuration | the waveform viewer's panes, traces and axes for a dataset | waveform viewer (Ctrl+S; Space reloads) | `.plt` | the install ships none, and the GUI does not run under Wine, so its extension and format are **unknown**. If none exists, `.plot` directives say what to plot (one pane per directive, optional analysis filter, LOG/LIN/DB, `.abscissa` for X-Y plots) |
| `<module>.cpp`, `<module>.dll` | Ø-device user code and its compiled DLL, named after the block's module, next to the schematic | QUX template generator + bundled Digital Mars C++ compiler | none (LTspice has no user code blocks) | the simulator loads the DLL by full path. the shipped Rust, Python and Java examples seem to run as separate programs (source files plus an exe) that a C++ DLL stub talks to [inferred from file names] |
| `<module>.v` plus the Verilator output (`V<module>*.cpp/.h`) | Verilog source for an Ø block, translated to C++ and then compiled into the same DLL | Verilator via QUX | none | |
| `*.txt`, `*.lib` model files | `.model` / `.subckt` libraries named by `library file:` | user / vendor | `.lib`, `.sub`, `.mod` | the netlister appends `.lib <file>` |
| FFT file | the result of an FFT in the viewer | waveform viewer | none (LTspice computes FFTs in memory) | named in the inter-process message table only. Format unknown |
| `.qsch` siblings for hierarchy | each hierarchical block's child sheet, in the same directory, named after the symbol | QUX | `.asc` + `.asy` pairs | the netlister emits one `.subckt` per child; ports are matched by **name**, not pin order |

## Process model (for reference)

QUX (schematic), a second QUX process (waveform viewer), QSPICE64/80 (simulator) and QPOST
(post-processor) are separate programs. They talk through Windows messages and through the
`.qraw` file, which the viewer polls while it grows ("marching waveforms"). The netlist is
piped to the simulator on stdin. LTspice is one process. TurboSpice's session layer is closer
to LTspice, but our CLI split (`tspice` netlist/run/measure) mirrors the QSPICE batch switches
closely enough that the oracle scripts map one-to-one.

## What this means for TurboSpice

- We read `.qraw` already (bench runner, `re/scripts/qraw.py`). A `.qsch` importer
  ([qsch-format.md §10](qsch-format.md#10-notes-for-a-turbospice-readerwriter)) would let QSPICE users bring
  schematics over. `.qsym` import comes almost free, since it is the same parser.
- Keeping `.meas` evaluation separate from simulation (QPOST) is worth copying: rerunning
  measurements on an existing dataset should not need a simulation (`tspice meas` / the
  `evaluate_meas` MCP tool already do this).
- The operating point as its own small dataset (`.qopraw`) is a clean split. TurboSpice's
  `Dataset` contract can hold it as a separate dataset in the same results bundle.
