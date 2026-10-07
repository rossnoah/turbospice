# LTspice 26.1.1 model/symbol library inventory (`lib/`)

Source tree: `re/extract/lib/lib/{sym,sub,cmp}` (from `lib.zip`).
Reproduce: `python3 re/scripts/ltformats/analysis/library_inventory.py` (about 4 s).
Raw output (local, untracked) in `re/notes/formats/`:

* `library_files.csv`: one row per file (path, top, subdir, ext, size, encoding, line_ending,
  encrypted_marker, entropy, n_subckt, n_model, n_lib_sections, models_by_type)
* `library_models.csv`: every `.subckt` / `.model` definition found in plain-text files (path, kind, name, type)
* `symbol_refs.csv`: one row per `.asy` (SymbolType, Prefix, SpiceModel, Value, Value2, ModelFile,
  ref_style, effective_model_file, target_subckt, resolved_modelfile, modelfile_dangling,
  definition_found_in_modelfile, attrs, ...)
* `library_inventory.json`: all aggregates quoted below

The discrete component databases in `cmp/` are covered in `component-db.md`.

## 1. Files by directory / extension

| dir | ext | files | bytes |
|---|---|---:|---:|
| sym | .asy | 6673 | 8.19 MB total for sym/ |
| sym | .pdf, .txt | 1 + 1 | |
| sub | .sub | 3006 | 59.38 MB total for sub/ |
| sub | .lib | 2015 | |
| sub | .asc, .plt | 1 + 1 (stray `Contrib/Toshiba/BJT/Draft1.*`) | |
| cmp | standard.{bjt,dio,jft,mos,cap,ind,bead,res} + 8 `standard_*.db` | 16 | 4.92 MB |
| **total** | | **11,714** | 72.5 MB |

`sub/` layout: 3193 files at the root (ADI/LTC/Maxim parts), 1830 under `sub/Contrib/<vendor>/`:
Toshiba 823, CHEMI-CON 654, Wurth 151, Nexperia 149, Wolfspeed 41, Schaffner 11, EPC 1.

## 2. Protected / opaque model files (detection only)

Contents of protected files were not interpreted; only the marker type is counted.

| marker | how detected | files | ext | where | bytes |
|---|---|---:|---|---|---:|
| `ltspice_binary_file` | file starts with `\r\n<Binary File>\r\n\r\n\x1A`, followed by an opaque payload (entropy 6.9-8.0 bits/byte, mean 7.91) | **2990** | 2989 .sub + 1 .lib | all at `sub/` root (ADI/LTC parts) | 16.17 MB |
| `ltspice_encrypted` | text header `* LTspice Encrypted File` / `* This encrypted file has been supplied by a 3rd party vendor ...` / `* Begin:` then lines of hex byte pairs (ASCII, LF) | **840** | .lib | Contrib/Toshiba 821, Contrib/Wurth 8, Contrib/Schaffner 11 | 35.98 MB |
| `$CDNENCSTART`, `BEGIN ENCRYPTED`, `.protect`, PSpice `$ENCRYPTED` | regex | 0 | | | |
| plain text | none of the above | 1193 | 1174 .lib, 17 .sub, 1 .asc, 1 .plt | root 203, Contrib 990 | 7.23 MB |

No opaque file exposes any `.subckt`/`.model` line, so their subcircuit names are only known via
the symbols that reference them.

Usable fraction of `sub/` (files with definitions in plain text):
* by file: 1191 of 5023 = **23.7 %** (76.3 % opaque: 59.5 % `<Binary File>`, 16.7 % 3rd-party encrypted)
* by bytes: 7.23 MB of 59.38 MB = **12.2 %**
* by symbol: of 6566 symbols that point at a model file, 2417 (36.8 %) resolve to a plain file
  that defines the target; 4144 (63.1 %) point at opaque files (3300 `<Binary File>`,
  844 3rd-party encrypted); 5 are dangling.

## 3. Encodings and line endings

| scope | encoding | count |
|---|---|---:|
| sub (plain) | ASCII | 919 |
| sub (plain) | UTF-8 (non-ASCII) | 140 |
| sub (plain) | cp1252 (not valid UTF-8) | 133 |
| sub (plain) | UTF-16LE (no BOM) | 1 (`Draft1.plt`) |
| sub (3rd-party encrypted) | ASCII 832 / UTF-8 8 | 840 |
| sym | ASCII | 5774 |
| sym | cp1252 | 759 (mostly `µ`/`Ω`/`°` in PowerProducts 521, OpAmps 149) |
| sym | UTF-16LE (no BOM) | 126 (Switches 57, PowerProducts 36, OpAmps 20, ADC 7, SpecialFunctions 4, ...) |
| sym | UTF-8 | 14 |

Line endings - sub plain: LF 595, CRLF 556, mixed CRLF+LF 42; sub encrypted: LF; sym: CRLF 6156,
LF 517 (all LF symbols are under `Contrib/`). Readers must accept UTF-16LE-without-BOM
(detect by NUL in odd bytes), then UTF-8, falling back to cp1252, with any EOL style.

## 4. Definitions in plain-text model files

Totals (case-insensitive name/type; `.model NAME [ako:X] TYPE` and `.subckt NAME` at line start):

* `.subckt`: **5674** definitions, **5562** unique names; 87 names appear in more than one file,
  3 duplicated within a single file. 5657 in `.lib`, 17 in `.sub`. 1191 files define a subckt.
  Largest: Contrib/Wurth/WE-KI.lib 314, WCAP-CSGP_50V_DCbias.lib 238, WE-MK.lib 204, LTC.lib 179.
  By vendor: Wurth 3556, CHEMI-CON 942, root 864, Wolfspeed 162, Nexperia 149, EPC 1.
  Cross-file duplicates are mostly generic internal names (`1`, `2`, `3` ... in the Wolfspeed module
  libraries; `MAX44281` in the three MAX44281O/U/V files).
* `.model`: **7256** definitions, only **850** unique names; 303 names in multiple files and 433
  repeated inside one file - these are helper models inside macro-models (`MINT`, `DBD`, `DO`, `DG`,
  `ESDO`, `DI`, `DN1`, `P`, `REXP`, `X`, `NP`, `SOUT`, `SSHUT`, `SCAP` ...). 389 files define models.
  Largest: LTC.lib 1375, ADI.lib 439, LTC2.lib 381, LTC7.lib 309, LTC5/LTC6.lib 302.

`.model` TYPE counts:

| type | count | | type | count |
|---|---:|---|---|---:|
| D | 4144 | | RES | 64 |
| SW | 1145 | | PJF | 36 |
| VDMOS | 723 | | VSWITCH | 15 |
| NPN | 502 | | LTRA | 12 (Wurth) |
| PNP | 290 | | NJF | 5 |
| NMOS | 230 | | R | 1 |
| PMOS | 89 | | CSW, TLINE, URC, LPNP, NMF, C, L, others | 0 |

Only one `.lib`/`.inc` statement exists in plain sub files (`.lib UniversalOpAmp2.lib`, resolves).
No HSPICE-style `.lib <section>` blocks.

The 2565 models in `cmp/standard.{bjt,dio,jft,mos}` do not overlap with any `.model` name in `sub/`.

## 5. Symbols (`sym/`, 6673 `.asy`)

By subdirectory: PowerProducts 2837, Contrib 2255 (Toshiba 821, CHEMI-CON 654, Wurth 535,
Nexperia 149, Wolfspeed 85, Schaffner 10, EPC 1), OpAmps 770, Switches 216, SpecialFunctions 194,
References 86, ADC 66, (root) 53, Comparators 50, DAC 44, Misc 41, FilterProducts 26, Digital 16,
Optos 15, Transceivers 2, CurrentMonitors 1, GeneralPurpose 1.

SymbolType: CELL 5812, BLOCK 491, `Block` 370 (mixed case - parse case-insensitively).

Attribute presence (number of symbols): Prefix 6673, Description 5640, SpiceModel 5409,
Value 5196, Value2 4402, ModelFile 2249, InstName 1185, SpiceLine 270, SpiceLine2 116, Def_Sub 1.

Prefix: `X` 6548, `x` 34 (Wurth BLOCK symbols), `A` 26, `D` 6, `C` 5, `QN` 4, `QP` 4, `V` 4,
`B` 3, `I` 3, `E` 3, `G` 3, `L` 3, `Z` 3, `R` 3, `L_Ferrite_Bead` 2, `MN` 2, `MP` 2, `U` 2,
`Ö` 2, `W`, `F`, `@`, `&`, `H`, `O`, `JN`, `JP`, `S`, `T`, `J` 1 each.

### Built-in device / special prefixes (non-X)

| prefix | symbols | meaning |
|---|---|---|
| `A` (26) | Digital/{and,or,xor,buf,buf1,inv,dflop,srflop,counter,phidet,schmitt,schmtbuf,schmtinv,diffschmitt,diffschmtbuf,diffschmtinv}, SpecialFunctions/{ota,ota2,mota,mota2,mota3,mota8,modulate,modulate2,sample,varistor} | LTspice A-devices; SpiceModel holds the built-in kind: SCHMITT 6, OTA 6, BUF 3, MODULATOR 2, AND, OR, XOR, DFLOP, SRFLOP, COUNTER, PHASEDET, SAMPLEHOLD, VARISTOR |
| `QN`/`QP`, `MN`/`MP`, `JN`/`JP` | npn*, pnp*, lpnp (Value LPNP), nmos/nmos4, pmos/pmos4, njf, pjf | Q/M/J with polarity hint for the pick dialogs (see component-db.md) |
| `D` | diode, schottky, zener, LED, varactor, TVSdiode | default model `D` |
| `R`,`C`,`L` | res, res2, cap, polcap, ind, ind2, Misc/European*, Misc/xtal (C), Misc/fixedind | |
| `L_Ferrite_Bead` | FerriteBead, FerriteBead2 (BLOCK) | special ferrite-bead element |
| `B` | bv, bi, bi2 | behavioral sources |
| `E`,`G`,`F`,`H` | e, e2, g, g2, f, h, Misc/Epoly, Misc/Gpoly (`POLY()`) | controlled sources |
| `V`,`I` | voltage, current, load, load2, Misc/battery, cell, signal | |
| `S`/`W` | sw (Value SW), csw (Value CSW) | switches |
| `T` / `O` / `U` | tline (`Td=50n Z0=50`), ltline (LTRA), Misc/urc, urc2 (URC) | lines |
| `Z` | mesfet (NMF), Misc/NIGBT, Misc/PIGBT | MESFET / IGBT |
| `Ö` (0xD6 in cp1252) | SpecialFunctions/odev, odev2 | "Transconductance Device" (Gm1=..) - undocumented O-umlaut device letter |
| `@` | fra | Frequency Response Analyzer |
| `&` | fraprobe | FRA probe |
| `J` | Misc/jumper | wire jumper (not a JFET) |

### How symbols reference models

Two conventions (from the symbols themselves and `reference/SCHEMATIC-REFERENCE.md`):

1. **SpiceModel = file** (ADI/LTC parts, 4317 symbols): `SpiceModel LTC4216.sub` / `LTC.lib`;
   `Value2` = `<subckt> [params]` (e.g. `ADP2109-x.x Rtop=112K`), `Value` = displayed part number.
   The file is auto-included and the instance netlists as `X... <nodes> <Value2>`.
2. **ModelFile = file** (Contrib vendors and newer ADI parts, 2249 symbols):
   `ModelFile Contrib/Toshiba/LVMOS/TPH3R003PL_G0_00_enc.lib` (2255 refs include a relative path
   component), subckt name in `SpiceModel` or `Value`.
3. **SpiceModel = name** (26, the A-devices) and **none** (81: primitives and 16 `X` symbols that
   rely on the user typing a Value).

Effective model-file extension: .sub 3326, .lib 3240; 5009 distinct files referenced.
Resolution against `sub/` (case-insensitive basename, recursive):

| result | symbols |
|---|---:|
| resolves to plain file and the target subckt is defined there | 2417 |
| resolves to plain file but target not found | 0 |
| resolves to `<Binary File>` (opaque) | 3300 |
| resolves to 3rd-party encrypted file | 844 |
| **dangling (file not present)** | **5** |
| no model file (primitives / A-devices / user-supplied) | 107 |

Dangling references: `Contrib/Wolfspeed/Rectifier/CAR600M12HN6.asy` and `CAR600M17HN6.asy` ->
`Contrib/Wolfspeed/WS_Rectifier.lib`; `PowerProducts/LT1964-5.asy`, `LT1964-BYP.asy`,
`LT1964-SD.asy` -> `LT1964-5.sub`, `LT1964-BYP.sub`, `LT1964-SD.sub`.
Conversely only 18 files in `sub/` are not referenced by any symbol (9 plain, 8 `<Binary File>`,
1 encrypted) - these are reached only via `.lib`/`.inc` or by name.

## 6. Implications for turbo-spice

* Everything under `sym/`, the 1191 plain model files, and all of `cmp/` are directly usable.
* About 62 % of all shipped symbols (4144 of 6673) (essentially every ADI/LTC switching regulator, most op-amps, and the
  Toshiba/Schaffner parts) depend on opaque model files; those parts can be drawn and netlisted
  but not simulated without the vendor's cooperation. Handle them by reporting a clear
  "protected model not supported" diagnostic keyed on the two markers above.
* Name collisions between helper `.model`s are normal (they are scoped inside `.subckt` bodies);
  global `.model` lookup must honour subckt scoping.
