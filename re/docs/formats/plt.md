# LTspice plot-settings format (`.plt`)

Status: grammar complete for the corpus. `ltformats/plt.py` parses **117/117** corpus files (58 + 58 examples + 1 lib) with no
unknown keys. Evidence tags: [corpus] (counted over those LTspice-written files), [doc] (LTspice user documentation).
Several numeric fields have unverified semantics, marked **(?)** below.

## 1. Purpose and file naming [doc saveplotconfigurations]

- *Plot Settings › Save/Open Plot Settings*. The default name is the `.raw` name with `.plt` instead.
  If `<name>.plt` exists when `<name>.raw` is opened, the viewer applies it automatically.
- Each analysis type has its own section. A section only applies to a raw file of the same Plotname.
- Related: `plot.defs`, in the user folder, holds user-defined plot functions (`.func`) for waveform arithmetic. [doc]

## 2. Encoding

- cp1252 or ASCII with CRLF line endings: 112 files.
- UTF-16LE without BOM, with LF line endings: 5 files, the newer ones.

[corpus] The section name `Noise Spectral Density - (V/Hz½ or A/Hz½)` contains `½` (0xBD in cp1252).
The UTF-16LE files are the newer ones, so current versions probably write UTF-16LE with LF when non-ASCII text is present. [corpus][inferred]

## 3. Grammar

```
file     := section+
section  := '[' PLOTNAME ']' NL '{' NL sect_kv* pane (',' NL pane)* '}' NL
sect_kv  := '   Npanes: ' INT NL | '   Active Pane: ' INT NL
pane     := '   {' NL pane_kv* '   }'
pane_kv  := '      ' KEY ': ' VALUE NL
```
Indentation is 3 spaces for the section level and 6 for the pane level. It is not significant, because the reader trims lines.
Panes are separated by `},` and the last pane closes with `}`. `Active Pane:` is optional (18 of 117 files). [corpus]

PLOTNAME values seen [corpus]:

| Plotname | count |
|---|---:|
| `Transient Analysis` | 67 |
| `AC Analysis` | 34 |
| `DC transfer characteristic` | 8 |
| `Noise Spectral Density - (V/Hz½ or A/Hz½)` | 6 |
| `Operating Point` | 2 |

A file can contain several sections, one per analysis.

## 4. Pane keys

Keys seen in the corpus, in the order they are written [corpus]. Readers should skip unknown keys.

| Key | Example | Parsed as | Corpus | Meaning |
|---|---|---|---:|---|
| `traces` | `traces: 1 {524290,0,"V(out)"}` | count, then `{id,axis,"expr"}` × n | 165 | Traces in the pane. `expr` is the trace expression (`V(out)`, `I(R1)`, `Ix(U1:V+)`, `-1/(1-1/(2...))`). `id` is a packed integer (§5). The second int is 0 in every case except one, where it is 1 and plausibly selects the right-hand axis **(?)**. |
| `X` | `X: ('m',0,0,0.001,0.01)` | axis | 165 | Horizontal axis: `(prefix, flag, lo, step, hi)`. |
| `Y[0]` / `Y[1]` | `Y[1]: ('_',0,1e+308,0,-1e+308)` | axis | 165 / 165 | Left and right vertical axes. `Y[1]` = `('_',0,1e+308,0,-1e+308)` means the right axis is unused (101 cases). |
| `Volts` / `Amps` | `Volts: (' ',0,0,1,0,0.1,1)` | unit axis | 92 / 19 | Per-quantity left-axis range when the pane mixes quantities: `(prefix, a, b, c, lo, step, hi)`. In `Volts`, `a = b = 0` and `c` is 0/1/4 **(?)**. |
| `Units` | `Units: "V/Hz½" ('n',0,0,1,6e-009,3e-010,9.3e-009)` | (unit string, unit axis) | 8 | Custom-unit axis. |
| `Log` | `Log: 1 2 0` | 3 ints | 165 | Scale of X, Y[0], Y[1]: 0 linear, 1 log, 2 dB (AC magnitude). AC panes use `1 2 0`; transient uses `0 0 0`. |
| `GridStyle` | `GridStyle: 1` | int | 155 | Always 1 in the corpus (grid on) **(?)**. |
| `PltMag` | `PltMag: 1` | int | 48 | Show magnitude (Bode). |
| `PltPhi` | `PltPhi: 1 0` | 2 ints | 48 | Show phase; second int is likely unwrap or units **(?)**. Always `1 0`. |
| `EyeDiagPeriod` / `EyeDiagDelay` | `EyeDiagPeriod: 0.002` | number | 4 / 4 | Eye-diagram timing. |

Other keys an LTspice-compatible `.plt` may carry. None appear in the corpus; readers and writers support them so that the
settings round-trip with LTspice. Shapes follow the conventions above.

| Key | Value | Meaning |
|---|---|---|
| `Parametric` | `"expr"` | X-axis expression for a parametric (X-Y) plot. |
| `LargePixels` | int | Thick trace drawing. |
| `PltReal` / `PltImag` | int | Complex display as real / imaginary parts (Cartesian). |
| `PltDel` | int | Show group delay. |
| `Representation` | int | Complex representation: Bode, Nyquist, Cartesian. `Nyquist` (int) is an older form. |
| `EyeDiagram`, `NeyeDiagPeriods` | int | Eye-diagram mode and number of periods. |
| `Baudrate`, `TeyeStart`, `TeyeEnd` | number | Eye-diagram timing, with `EyeDiagDelay`. |
| `Line` / `Arrow` / `Circle` / `Rectangle` | `"style" int int (x1,y1) (x2,y2)` | Drawn graphics in data coordinates. |
| `Text` | `"style" int (x,y) ;text` | Text annotation. |
| `StepLegend` | `(x,y)` | Position of the `.step` legend. |

### Axis tuple `(c, flag, lo, step, hi)`
- `c` is the SI prefix character used for tick labels: `' '`, `K`, `M` (mega), `m`, `µ` (stored as 0xB5 or U+00B5), `n`, ... `'_'` marks an unused axis.
- `flag` is 0 or 1 (transient Y[0]: 56× 1, 22× 0) **(?)**. The best guess is a manual-range or "autorange off" bit. Probe it by toggling *Manual Limits*.
- `lo`, `hi` are the range in base units. `step` is the tick spacing (linear axes). For log or dB axes it seems to be a tick count or decades.
  For example, AC `Y[0]: (' ',0,0.00158,7,5.01)` is magnitude from -56 dB to +14 dB with step 7, and `X: ('K',0,1,0,100000)` has step 0 on a log axis.
- Numbers use `%.15g`-style formatting, with 3-digit exponents in older files (`6e-009`). [corpus]

## 5. Trace id bit-field (observed; semantics unverified)

`id` = `(hi << 16) | lo`. In the corpus, `lo` is 2..6 and looks like the raw-file variable index of the trace's operand **(?)**. Observed `hi` values:

| hi (hex) | seen with |
|---|---|
| `0x8` | `V(...)` in every analysis |
| `0x9` | `V(...)` |
| `0x1008`, `0x1009` | `V(...)` in transient and noise |
| `0x210`, `0x1210` | `I(...)`, `Ic(...)` |
| `0x1410` | `Ix(...)` (subckt pin current) |
| `0x2000` | `S11(v4)`... (`.net` S-parameters) |
| `0x0` | arbitrary expressions |

The structure suggests bit 19 = voltage, bit 20 or 25 = current, bit 28 = some display attribute (color or dashed?), and bit 29 = network parameter.
On reading, **LTspice must re-resolve `expr` against the new raw file**, so implementations should treat `expr` as authoritative and regenerate `id`.

## 6. Example

```
[AC Analysis]
{
   Npanes: 3
   {
      traces: 1 {524292,0,"V(bp)"}
      X: ('K',0,1,0,100000)
      Y[0]: (' ',0,0.00158489319246111,7,5.01187233627272)
      Y[1]: (' ',0,-100,20,100)
      Log: 1 2 0
      GridStyle: 1
      PltMag: 1
      PltPhi: 1 0
   },
   { ... },
   { ... }
}
```

## 7. Reference parser

```python
from ltformats.plt import read_plt
ps = read_plt('foo.plt')
for sec in ps.sections:
    for pane in sec.panes:
        print(sec.name, [t.expr for t in pane.traces], pane.props['X'], pane.props.get('Log'))
```

## 8. Samples needed

Save a `.plt` from LTspice 26.1.1 for each of the following:
- (a) A transient run with 2 panes, V and I traces on the same pane (so `Volts` and `Amps` are both present), with manual axis limits on one pane.
- (b) An AC run in Bode, then Nyquist, then Cartesian, with group delay on (to find the keys for these modes).
- (c) A parametric (X-Y) plot.
- (d) A plot with drawn annotations (line, arrow, circle, rectangle, text) and a moved step legend.
- (e) A stepped run.
- (f) An eye-diagram setup.

Diff these to pin down the **(?)** fields. Pair each with its `.raw` so the trace-id low bits can be checked against variable indices.
