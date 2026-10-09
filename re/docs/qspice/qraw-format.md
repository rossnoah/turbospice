# QSPICE `.qraw` waveform format

Sources: black-box observation of `.qraw` files that QSPICE64/QSPICE80 (build Oct 6 2026) wrote
for our own circuits (transient, AC, DC sweep, `.op`, noise, `.step` with one and two parameters,
`.net` two-port, binary and `-ASCII`). Readers: `re/scripts/qraw.py` (Python, stdlib) and
`read_qspice_raw` in `bench/runner/src/wave.rs` (Rust). Compare with LTspice's `.raw` in
[../formats/](../formats/).

## Summary

`.qraw` is a close relative of the SPICE3/LTspice raw format: a line-oriented text header and
then the data. The differences from LTspice's `.raw`:

| | LTspice `.raw` | QSPICE `.qraw` |
|---|---|---|
| header encoding | UTF-16LE | **UTF-8** (`\n` line ends) |
| transient time column | float64; sign bit used as a flag in compressed files | plain float64 |
| other real columns | float32 by default (`numdgt` > 7 gives float64) | **always float64** |
| complex analyses | every column complex128 | abscissa (frequency) is **one float64**; the other columns are (re, im) float64 pairs |
| `.step` | runs concatenated; offsets in a separate `.log`/`Offset:` scheme | runs concatenated, `Flags: ... stepped`, each stepped parameter is an extra **data column** of kind `parameter` |
| extra header lines | `Offset:`, `Backannotation:` ... | `Abscissa:`, `.param name=value`, `.alias NAME EXPR`, `Source Angle: ...` |
| derived traces | stored | often **not stored**: written as `.alias` expressions (e.g. resistor currents) |
| `.op` together with `.tran` | separate `.op.raw` | the operating point is not written; only the analysis plot |
| compression | on by default (`plotwinsize`) | none observed; every accepted time point is stored |

## Header

Lines are `Key: value`, in this order:

```
Title: * <first line of the netlist>
Date: Thu Oct  8 17:48:43 2026
Plotname: <Transient Analysis | AC Analysis | DC Transfer Characteristic | Operating Point |
           Noise Spectral Density Curves - (V^2 or A^2)/Hz>
[Source Angle: <source> <phase> <freq>]          (seen with a SIN source in .tran)
Flags: <real|complex> [stepped]
[Abscissa: <start> <stop> <scale>]               (scale: dec/oct/lin/list or blank; absent for a plain .op)
No. Variables: <n>
No. Points: <p>                                  (padded with spaces to a fixed width)
Command: QSPICE64, Build Oct  6 2026 12:09:27     (or QSPICE80)
.param temp=27                                   (zero or more)
.alias <NAME> <expression>                       (zero or more)
Variables:
\t<index>\t<name>\t<kind>                         (n lines, TAB separated)
Binary:                                          (or Values: with -ASCII)
```

- `Abscissa` values are printed with 15 decimals and padded. For a stepped `.op` it carries the
  first stepped parameter's range and `list`.
- `.alias` lines define traces from stored ones in QSPICE's expression syntax with units:
  `.alias I(R1) (0.001mho*V(in,out))`, `.alias Freq Frequency`,
  `.alias Omega (2*pi*Frequency*1s)`, `.alias Gain (V(Onoise)/V(Inoise))`,
  `.alias p(C1) (0.)`. A reader that wants `I(R1)` has to evaluate the alias.
- Variable kinds seen: `time`, `frequency`, `voltage`, `current`, `power` (`P(<dev>)` in `.op`, DC
  and transient), `parameter` (stepped parameters, and also `.net` results such as `S11(V1)`,
  `Z11(V1)`, `Zin(V1)`, `Yout(V1)`).
- DC sweep: column 0 is the swept source by name (`V1`, kind `voltage`).
- Noise: `V(onoise_spectrum)`, `V(inoise_spectrum)` and per-device `V(onoise_<dev>)`, all **power**
  spectral densities (V²/Hz or A²/Hz). Take the square root to compare with LTspice/ngspice
  V/√Hz. The noise plot is `real`.

## Data

`No. Points` × one record per point, **point-major** (all variables of point 0, then point 1, ...),
little-endian:

| Flags | record layout |
|---|---|
| `real` | `n` × float64 |
| `complex` | float64 abscissa (when column 0 is `frequency`/`time`), then `n-1` × (float64 re, float64 im) |

With `-ASCII` (`Values:`), each point is `<index>\t<v0>` and then one value per line, indented by
a TAB. Complex values are written `re,im` (the AC abscissa is written as a single number); values
use 16 significant digits. ASCII and binary agree to about 4e-12 relative (AC) and 1 ulp (real).

### Stepped runs

`Flags: real stepped` (or `complex stepped`). All runs are concatenated in one block, and
`No. Points` is the total. Every stepped parameter is a column of kind `parameter` holding its
value at each point. It may be the first column (stepped `.op`: `v`, ..., `R`) or a trailing one
(stepped transient: `Time, ..., R`). Readers split runs where any parameter column changes or the
abscissa decreases. For a stepped `.op` there is one point per run.

### Truncated files

Element errors (`Fatal error: ...`) leave a header-only file. Readers should use
`min(No. Points, bytes available / record size)`.

## Example decode (transient, 5 variables)

```
Variables: 0 Time time / 1 V(in) voltage / 2 V(out) voltage / 3 I(V1) current / 4 I(C1) current
Binary: 1084 points × 5 × 8 bytes = 43 360 bytes; point 1 = (3.2e-12, 3.2e-06, 5.36e-15, -3.2e-09, 3.2e-09)
```

Current sign: `I(V1)` is the current into the source's + terminal (SPICE convention, the same as
LTspice); `I(C1)` flows from the first node to the second.
