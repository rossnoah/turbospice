# LTspice `.raw` waveform file format (LTspice 26.1.1)

This is a black-box description of the files LTspice writes and reads. It was built by running LTspice 26.1.1
(`re/scripts/ltspice-run`) on small circuits written for the purpose, and by inspecting the thousands of `.raw` files
kept as goldens under `conformance/golden/`.

Evidence tags:
- **[oracle]**: confirmed by a run of LTspice 26.1.1 on a circuit written to check that point.
- **[obs]**: seen in LTspice-written files (the conformance goldens, about 6400 `.raw` files).
- **[doc]**: stated in the LTspice user documentation (paraphrased).
- **[known]**: community knowledge (spicelib/PyLTSpice, ltspy, ngspice behaviour), not re-checked here.
- **[unverified]**: inference or hypothesis; check it against a real sample before relying on it.

---

## 1. File family

| File | Producer | Notes |
|---|---|---|
| `<base>.raw` | every analysis | The main waveform file. It holds one plot. [oracle] |
| `<base>.op.raw` | the initial DC operating point solved before `.tran`/`.ac`/`.noise`/`.fra` | Plotname `Operating Point`. [oracle] |
| `<base>.fra_<inst>.raw` | `.fra`, one file per FRA instance (`@1` gives `.fra_1.raw`, `@loop` gives `.fra_loop.raw`) | Plotname `Frequency Response Analysis`, complex (§9). The main `<base>.raw` holds the transient. [oracle] |
| `<base>.log.raw` | a **stepped** run with `.meas` statements | Plot of each measurement against the first step parameter (§10). Not written for unstepped runs. [oracle] |
| `<base>.plt` | plot settings | See plt.md. |
| `.wav` | `.wave` directive | RIFF audio, not a raw file. [doc] |

There is no file-level compression. "Compression" in LTspice means dropping points at write time (§7). [doc]

---

## 2. Text encoding and line endings

- **Binary files:** the header is **UTF-16LE with no BOM and LF line endings**. Data starts right after the `0A 00` that ends
  the `Binary:` line. [oracle]
- **ASCII files written with `-ascii`:** header **and** body are **8-bit (Latin-1/CP1252) with CRLF** line endings. They are not
  UTF-16. The noise plotname's `½` is the single byte `0xBD`. [oracle]
- **`.log.raw` files** (§10) are ASCII-body files but **UTF-16LE with CRLF**, header and body. [oracle]
- Plotnames and variable names can contain non-ASCII characters (`½` in the noise plotname, `µ`/`Ω` in node names). [oracle]
- Robust reader: if byte 1 is `00`, decode as UTF-16LE, otherwise as Latin-1; accept both LF and CRLF.

---

## 3. Header grammar

One `Key: value` per line. Key order as written by the simulator [oracle]:

```
Title, Date, Plotname, [Output], [Output Reference], Flags, No. Variables, No. Points, Offset, Command,
[Baudrate], [Eye Diagram delay], [Backannotation ...], Variables, Binary | Values
```

Example (transient, default options) [oracle]:

```
Title: /Users/.../drive_c/work/x.cir
Date: Wed Oct  7 03:53:01 2026
Plotname: Transient Analysis
Flags: real forward
No. Variables: 4
No. Points:         1087
Offset:    0.0000000000000000e+00
Command: Linear Technology Corporation LTspice
Variables:
	0	time	time
	1	V(out)	voltage
	2	I(R1)	device_current
	3	Ix(x1:a)	subckt_current
Binary:
<data>
```

| Key | Format / meaning |
|---|---|
| `Title:` | The **full path of the netlist file** (not the netlist's first line). `.log.raw` files use `* <path of the .log.raw>`. [oracle] |
| `Date:` | ctime style, day padded to width 2 with a space: `Wed Oct  7 03:53:01 2026`. `.log.raw` files say `Date: N/A`. [oracle] |
| `Plotname:` | See §5. [oracle] |
| `Output:` | Only in `.noise` plots, right after `Plotname`: `Output: out`. [oracle] |
| `Output Reference:` | Only in `.noise` plots with a differential output, after `Output:`: `.noise V(out,in) ...` gives `Output: out` / `Output Reference: in`. `.tf` plots emit neither key. [oracle] |
| `Flags:` | Space-separated words, see §4. [oracle] |
| `No. Variables:` | Integer. Includes var 0. [oracle] |
| `No. Points:` | Right-aligned to width 12 in simulator output (`No. Points:         1087`). FRA and `.log.raw` files write it unpadded (`No. Points: 14`). For stepped runs it is the **total** over all steps. Parsers must trim. [oracle] |
| `Offset:` | Simulator output: `{:25.16e}` with a 2-digit exponent, `Offset:    0.0000000000000000e+00` (4 spaces). FRA and `.log.raw` files: `Offset:   0.0000000000000000e+000` (3 spaces, 3-digit exponent). It is the transient **start-of-saving time** (`.tran 0 5m 2m` gives `2.0000000000000000e-03`); the stored `time` column is relative to it, so absolute time = `time + Offset`. It is 0 for every other analysis. [oracle] |
| `Command:` | `Linear Technology Corporation LTspice` for simulator output; `Linear Technology Corporation LTspice -- Alternate Solver` with `.options solver=alt`. Files rewritten by the FastAccess converter and `.log.raw` files say `Analog Devices Inc. LTspice`. Older versions appended ` XVII`. [oracle][known] |
| `Baudrate:` / `Eye Diagram delay:` | Written after `Command:` when `.options baudrate=` is given: `.options baudrate=1Meg delay=10n` gives `Baudrate: 1e+06` and `Eye Diagram delay: 1e-08` (`%g`). Eye-diagram settings for the viewer. [oracle] |
| `Backannotation:` | `Backannotation: <inst> <port1> <port2> ...`, one line per subcircuit instance, after `Command:`. It lets the viewer name subcircuit port currents by pin name. Store and otherwise ignore. [oracle][doc] |
| `Variables:` | Followed by exactly `No. Variables` lines `\t<idx>\t<name>\t<type>`. Tokenize on TAB. [oracle] |
| `Binary:` / `Values:` | Ends the header. `Binary:` for binary data, `Values:` for ASCII data. [oracle] |

Unknown keys should be skipped; LTspice versions add keys freely. [known]

---

## 4. `Flags:` words

Word order is fixed: `real|complex`, `double`, `forward|reverse`, `linear|log`, `nocompression`, `stepped`, `fastaccess`. [oracle][obs]

| Run | Flags |
|---|---|
| `.tran` default | `real forward` |
| `.tran` + `plotwinsize=0` | `real forward nocompression` |
| `.tran` + `numdgt=16` (any numdgt > 6) | `real double forward [nocompression]` |
| `.tran` stepped | `real forward nocompression stepped` |
| FastAccess-converted | `... fastaccess` appended last |
| `.ac dec`/`oct` | `complex forward log` |
| `.ac lin` stepped | `complex forward linear stepped` |
| `.dc` | `real forward linear`; `real reverse linear` for a descending sweep; 2-D `.dc` and `.step` add `stepped` |
| `.noise` | `real forward log` |
| `.op` / `.op.raw` | `real` (`real double` with numdgt>6; `real nocompression` in ASCII files); stepped `.op` is `real stepped` |
| `.tf` | `real` |
| `.fra` (`.fra_<inst>.raw`) | `complex forward` |
| `.log.raw` | `real forward`, or `complex forward` when a measurement is complex |

[oracle][obs]

| Word | Meaning |
|---|---|
| `real` / `complex` | Data kind. Complex files store every variable, including the axis, as complex. |
| `double` | All real variables stored as float64. Set when `.options numdgt` > 6. [oracle][doc] |
| `forward` / `reverse` | Sweep direction of the axis; `reverse` for a descending `.dc` sweep. [oracle] |
| `log` / `linear` | Axis spacing hint for the viewer. Transient files carry neither. [oracle] |
| `nocompression` | Written iff `plotwinsize=0`. [oracle] |
| `stepped` | `.step` run (§8). [oracle] |
| `fastaccess` | Column-major layout (§6). [oracle] |

---

## 5. Plot names, axis variables, variable types

| Analysis | `Plotname:` | var 0 | other names |
|---|---|---|---|
| `.tran` | `Transient Analysis` | `time time` | `V(n) voltage`, `I(R1) device_current`, `Ix(x1:a) subckt_current` |
| `.ac` | `AC Analysis` | `frequency frequency` | same |
| `.dc V1 ...` | `DC transfer characteristic` | `V1 voltage` (the source name; `I1 current` for a current source) | same |
| `.dc temp ...` | `DC transfer characteristic` | `temperature temperature` | |
| `.op` | `Operating Point` | **no axis**: var 0 is the first unknown (`V(in) voltage`) | |
| stepped `.op` | `Operating Point` | `r param` (the first `.step` parameter, lower-case; `temperature temperature` when stepping temp) | one point per step |
| `.tf` | `Transfer Function` | `transfer_function transfer` | `V1#input_impedance impedance`, `output_impedance_at_v(out) impedance` |
| `.noise` | `Noise Spectral Density - (V/Hz½ or A/Hz½)` | `frequency frequency` | `gain gain`, `v(D1.rs) voltage`, `v(R1) voltage`, `v(onoise) voltage`, `v(inoise) voltage` (lower-case `v`) |
| `.ac` + `.net I(R1) V1` | `AC Analysis` | `frequency frequency` | `S11(V1)`…`S22(V1) S-parameter`, `Z11`…`Z22 impedance`, `Y11`…`Y22 conductance`, `H11 impedance`, `H21`/`H12 H-parameter`, `H22 conductance`, `Zout impedance`, `Yout conductance`, `Zin impedance`, `Yin conductance`, then the usual node voltages and currents |
| `.fra` | `Frequency Response Analysis` | `frequency frequency` | §9 |
| `.log.raw` | `unknown` | `<step param> step` | `<meas> unknown` |

[oracle][obs]

Variable types observed: `time, frequency, voltage, current, device_current, subckt_current, impedance, conductance,
S-parameter, H-parameter, gain, transfer, param, temperature, step, unknown`. [obs]

`.save V(out) I(R1)` limits the file to exactly those variables (plus the axis). [oracle]
Variable names keep their case, but LTspice compares them case-insensitively. [doc]

Naming conventions: `V(node)`, `V(x1:node)` for hierarchical nodes, `I(R1)`, `I(V1)`, `Ib(Q1)`/`Ic`/`Ie`,
`Id(M1)`/`Ig`/`Is`/`Ib`, `Ix(U1:PIN)` (subcircuit pin current, type `subckt_current`). [obs]

---

## 6. Binary data layout

Data is little-endian IEEE-754. There is no padding, record header or trailer. `filesize - data_offset` equals
`NPoints * record_size`. [oracle]

**Row-major (normal) layout**: every point is one record holding all variables in `Variables:` order.

| Condition | var 0 | var 1..N-1 | record size |
|---|---|---|---|
| `complex` | complex128 (re, im); frequency in `re`, `im` = 0 | complex128 | `16*N` |
| `real` + `double` | float64 | float64 | `8*N` |
| `real`, no `double` | **float64** | **float32** | `8 + 4*(N-1)` |

Var 0 takes the float64 slot even when it is not an axis (`.op`, `.tf`): `.op` with 6 variables is 28 bytes per point. [oracle]

**Negative (sign-bit) time values were never observed** in a 26.1.1 binary transient file (stepped, uic, tstart, with or
without compression options). Files from older versions are known to carry them, so readers should still take `fabs(time)`. [oracle][known]

**FastAccess (column-major) layout** (`LTspice -FastAccess file.raw` converts in place; `.options fastaccess` did *not*
convert in `-b` batch mode) [oracle]:
- The header is identical except that ` fastaccess` is appended to `Flags:` and `Command:` becomes `Analog Devices Inc. LTspice`.
  The file grows by 2 bytes (+22 bytes for the flag word, -20 bytes for the shorter Command string).
- Data is `var0[0..N]` (float64), then `var1[0..N]` (float32, or float64 with `double`), and so on. Each column spans **all
  steps** of a stepped file. The total data size equals the row-major size.
- Complex (AC) files are left unchanged.

**Interop test:** a file written by `tspice-wave` is accepted by `LTspice -FastAccess` and converts to the same columns, which
shows LTspice parses our writer's output (see `crates/tspice-wave/tests/oracle_roundtrip.rs`).

---

## 7. Waveform compression (lossy point dropping)

- Controlled by `.options plotwinsize` (0 disables), `plotreltol`, `plotvntol`, `plotabstol`. [doc]
  Within a window of up to `plotwinsize` points, interior points that stay inside the tolerances may be dropped; the file
  simply has fewer points and the format does not change. [doc]
- **In 26.1.1 batch runs no points were dropped:** `plotwinsize=1024` and `plotwinsize=16 plotreltol=0.01` produced point sets
  byte-identical to `plotwinsize=0`. Only the `nocompression` flag differs. [oracle]

---

## 8. Stepped runs (`.step`)

- `Flags:` contains `stepped`. All steps are written into one plot, one after another; `No. Points` is the total. [oracle]
- The header has **no per-step point counts and no step parameter values**. Split where the axis returns to its first value
  (`time` → 0, frequency → fstart, `.dc` sweep → start). Stepped `.op` is one point per step. [oracle]
- 2-D `.dc` sweeps are written as `stepped`, with the second sweep variable acting as the step. [oracle]
- Step parameter values come from the `.log`: `.step r=1000` / `.step r=1000 temp=0°` lines in step order; the first `.step`
  directive is the fastest-varying (innermost). See netlist-and-log.md. [oracle]
- At most 3 nested `.step` dimensions. [doc]

---

## 9. FRA raw (`<base>.fra_<inst>.raw`)

Binary, `Flags: complex forward`, `No. Points` unpadded, `Offset:   0.0000000000000000e+000`. One point per analysed
frequency. Variables [oracle]:

| FRA setup | Variables after `frequency frequency` |
|---|---|
| `@1 out x ...` (gain mode) | `gain_1 gain`, `V(stimulus_1) voltage` |
| `@1 a 0 zm ...` (impedance mode) | `impedance_1 impedance`, `I(stimulus_1) current` |
| with `intnode=c` | adds `gain_1_c gain` |
| with an FRA probe `&1 ...` | adds `probe_1 gain` |

The instance suffix is the FRA instance name without `@` (`@loop` gives `gain_loop`, `V(stimulus_loop)`, `probe_loop`).

---

## 10. ASCII raw files

### 10.1 `-ascii`

- Enabled by the command-line switch `-ascii` (the documentation warns it is slow). [doc]
- Header as in §3 but 8-bit with CRLF, ending in `Values:`. [oracle]
- Body: each point starts with `<index>\t\t<var0>\r\n`, then `\t<value>\r\n` for each other variable. Values are `%.15e`
  (`4.882812557061023e-11`). **ASCII files carry double-precision values even without `numdgt`** (they match the `double`
  binary file, not the float32 one). Complex values are `re,im` with no space (`\t9.999049184247595e-01,-6.282489888375994e-03`).
  The point index **does not restart** at step boundaries. [oracle]
- Robust parse: tokenize on whitespace; the index token is followed by N value tokens; complex tokens split on `,`.

### 10.2 `.log.raw` (stepped `.meas` results)

Written next to the log after a stepped run with `.meas` statements (the viewer's *Plot .step'ed .meas data* reads the same
data). UTF-16LE, CRLF throughout, ASCII body [oracle]:

```
Title: * <path>.log.raw
Date: N/A
Plotname: unknown
Flags: real forward                     (complex forward if any measurement is complex)
No. Variables: 7
No. Points: 3
Offset:   0.0000000000000000e+000
Command: Analog Devices Inc. LTspice
Variables:
	0	r	step                     (first .step parameter, lower-case)
	1	vmax	unknown                  (one per measurement, in .meas order)
	...
Values:
0		1.000000000000000e+03
	8.621894717216492e-01
	...
```

- Measurements that failed in every step are left out. A failed step stores `0.000000000000000e+00`. [oracle]
- Complex form: the axis is written `1.000000000000000e+03,0.000000000000000e+000` (the imaginary part with a 3-digit
  exponent), the values `\t<re>,<im>` with 2-digit exponents. [oracle]
- The data matches the `.meas` database (netlist-and-log.md §B.5). [oracle]

---

## 11. Differences from ngspice rawfiles

| Aspect | LTspice | ngspice |
|---|---|---|
| Header encoding | UTF-16LE (binary files) | 8-bit ASCII |
| Real data width | var 0 float64, others **float32** unless `double` | all float64 |
| Flags | `real/complex`, `double`, `forward/reverse`, `log/linear`, `nocompression`, `stepped`, `fastaccess` | `real` or `complex` (rarely `unpadded`) |
| Plots per file | one (OP goes to a separate `.op.raw`) | several plots concatenated, each with its own header |
| `No. Points` | padded to width 12 | plain integer |
| Extra keys | `Offset`, `Backannotation`, `Baudrate`, `Eye Diagram delay`, `Output`, `Output Reference` | `Command:`/`Option:` lines, `dims` |
| Sweeps | `.step` concatenated, `stepped` flag | no `.step` (`.alter`/control loops write separate plots) |
| Column-major variant | FastAccess | none |
| Names | `V(out)`, `I(R1)`, `Ix(U1:P)`, types `device_current`/`subckt_current` | `v(out)`, `i(v1)`/`v1#branch`, type `current` |

---

## 12. Open questions

1. Whether the waveform viewer's FFT window ever persists a file, and its format (GUI only).
2. The format of the viewer's *File > Export data as text* output (GUI only).
3. Whether compression ever drops points outside batch mode.

---

## Oracle circuits

Base circuit (RC + diode) used for most of the runs above:
```
* base
V1 in 0 PULSE(0 1 0 1u 1u 0.5m 1m) AC 1
R1 in out 1k
C1 out 0 100n
D1 out 0 1N4148
.model 1N4148 D(Is=2.52n Rs=.568 N=1.752 Cjo=4p M=.4 tt=20n)
```

Variants: `.tran 5m` (default, `plotwinsize=0`, `numdgt=16`, `-ascii`, `tstart`, compression options, FastAccess);
stepped transient with `R1 in out {R}` and `.step param R list 1k 2k 5k`; `.ac dec 20 10 1Meg`; stepped `.ac lin`;
`.op`; `.dc V1 0 1 0.01` and 2-D `.dc V1 0 1 0.1 temp 0 100 50`; `.dc temp -40 125 5`; `.tf V(out) V1`;
`.noise V(out) V1 dec 10 10 1Meg` and `.noise V(out,in) V1 ...`; `.net I(R1) V1` with `.ac`; `.options solver=alt`;
`.options baudrate=1Meg delay=10n`; a stepped run with `.meas` (for `.log.raw`). FRA files come from
`conformance/golden/fra/`.
