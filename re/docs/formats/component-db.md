# LTspice discrete component databases (`lib/cmp/`)

Source: LTspice 26.1.1, `lib.zip` -> `lib/cmp/` (identical copy in `APPDIR:./lib.zip` and
`LocalAppDataFolder/LTspice/lib.zip`; extracted at `re/extract/lib/lib/cmp/`).

Reproduce: `python3 re/scripts/ltformats/analysis/component_db.py`
Raw output (local, untracked): `re/notes/formats/component_db_dump/` (`*.schema.sql`, `component_db_summary.json`,
`standard_{bjt,dio,jft,mos}.models.csv`, `standard_{cap,ind,bead,res}.records.csv`).

## 1. Summary

| file | size | `file(1)` | real format | entries | DB mirror (table, rows) |
|---|---:|---|---|---:|---|
| standard.bjt  | 204,046 | data | UTF-16LE text, no BOM, LF; SPICE `.model` lines | 297 (166 NPN, 131 PNP) | standard_bjt.db `BJT` 297 |
| standard.dio  | 181,805 | ISO-8859 text | cp1252 text, LF; SPICE `.model` lines | 926 (all `D`) | standard_dio.db `Diode` 926 |
| standard.jft  |  54,648 | data | UTF-16LE text, no BOM, LF | 138 (108 NJF, 30 PJF) | standard_jft.db `JFET` 138 |
| standard.mos  | 517,312 | data | UTF-16LE text, no BOM, LF | 1204 (1203 VDMOS, 1 NMOS) | standard_mos.db `MOSFET` 1204 |
| standard.cap  | 743,709 | data | MFC CArchive binary, `CCapacitorRec` | 10,804 | standard_cap.db `Capacitor` 10,804 |
| standard.ind  | 657,847 | data | MFC CArchive binary, `CInductorRec` | 13,368 | standard_ind.db `Inductor` 13,368 |
| standard.bead |  22,709 | data | MFC CArchive binary, `CInductorRec` | 371 | standard_bead.db `FerriteBead` 371 |
| standard.res  |   7,714 | data | MFC CArchive binary, `CResistorRec` | 481 | standard_res.db `Resistor` 481 |
| standard_*.db | 28 KB-942 KB | SQLite 3.x (3053004 = 3.53.4), UTF-8, page 4096 | SQLite | see above | - |

Key findings:

* The eight `standard.*` files are the ones LTspice uses. The netlister references the semiconductor
  files directly (`.lib <...>\lib\cmp\standard.dio` etc., see asc.md §13.4) [oracle]; the
  cap/ind/bead/res files hold the stock-part lists shown by the component pickers [doc].
* The binary files store their record class name in the file itself (`CCapacitorRec`,
  `CInductorRec`, `CResistorRec`; §3), so a writer must reproduce those names.
* The role of the `standard_*.db` files is unknown; nothing observed references them. Treat them
  as a convenient, verified, machine-readable copy - not as LTspice's input.
* `standard_X.db` is an exact 1:1 mirror of `standard.X`: same row count, same order
  (`id` = 1-based position), same model text (continuation lines joined with a space), and for
  the binary files every float equals the float32 in the CArchive (DB REAL = float32 widened
  to double, hence values like `9.99999997475243e-07`). The only transformation is
  "0.0 in binary -> NULL in DB" for optional columns (cap Irms/Rser/Lser, ind Rpar/Cpar).
  `file counter` in each DB header = rows + 1 (one autocommit transaction per INSERT plus
  CREATE). Model-name sets are identical (0 names only in text, 0 only in DB) for all four
  text kinds.
* A ChangeLog entry (09/06/18) about some component database files moving to a more compact
  format corresponds to the cap/ind/bead/res files being CArchive float32 binaries
  (the semiconductor files stayed SPICE text so they can be `.lib`-included by the netlister).
* None of the 2,565 `.model` names in standard.bjt/dio/jft/mos also appear as `.model` in
  `lib/sub/` (overlap 0).

## 2. Text databases: standard.bjt / .dio / .jft / .mos

### Encoding / layout

| file | encoding | BOM | line endings | lines | header comment | continuation `+` lines | non-ASCII |
|---|---|---|---|---:|---|---:|---|
| bjt | UTF-16LE | no | LF only | 366 | 3 `*` lines (a copyright notice) | 41 (one model: 2N2222) | `©` |
| dio | cp1252 | no | LF only | 932 | 4 `*` lines | 0 | `©` (0xA9) |
| jft | UTF-16LE | no | LF only | 143 | 3 | 0 | `©` |
| mos | UTF-16LE | no | LF only | 1207 | 2 | 0 | `©` |

A reader must sniff encoding (`b[1]==0` => UTF-16LE without BOM, else cp1252). Each entry is a
standard SPICE statement:

```
.model <NAME> [ako:<BASE>] <TYPE>(<param>=<value> ... [flags])  [; trailing comment]
```

Quirks seen: `ako:` inheritance (`.model ZTX849 ako:FZT849 NPN(Vceo=30 Icrating=7 mfg=Zetex)`),
2 BJT lines with `; (C) 1993 ZETEX PLC...` trailing comments after `)`, one model (2N2222) split
across `+` continuation lines, parameter-name case varies (`Bf`/`BF`, `Mfg=`/`mfg=`), bare
keyword flags inside the parens for VDMOS polarity (`pchan` x155, `PCHAN` x2). Readers should
also accept spaces around `=`, which SPICE syntax allows.
Manufacturer strings use `_` for spaces (`Linear_Systems`, `International_Rectifier`,
`Alpha_&_Omega`).

### Non-SPICE "catalog" parameters used by the pick dialogs

These parameters are ignored by the simulator; they describe the part for the pick dialogs [doc]:

| file | catalog params in .model | coverage |
|---|---|---|
| bjt | `Vceo`, `Icrating`, `mfg`; polarity = TYPE NPN/PNP | mfg 297/297, Vceo 290, Icrating 290 |
| dio | `Vpk` (breakdown voltage), `Iave`, `type=`, `mfg=` | mfg 925, type 924, Vpk 895, Iave 657 |
| mos | `Vds`, `Ron`, `Qg`, `mfg`; polarity = `pchan` flag / NMOS/PMOS/VDMOS type | Vds 1203, Ron 1203, Qg 1202, mfg 1203 |
| jft | `mfg` (polarity from NJF/PJF) | 138/138 |

Diode `type=` domain: schottky 441, zener 264, silicon 155, LED 41, fastrecovery 19,
varactor 2, TVS 2, missing 2 (case varies: `Schottky`/`schottky`).
MOS thermal extras on 24 models: `RthetaJA Imult Iexponent R1..R6 C1..C6`.

### Manufacturer distribution (`mfg=` value)

* bjt (9): Rohm 232, NXP 29, Linear_Systems 17, Fairchild 12, Zetex 3, STMicro 1, Semicoa 1, On_Semiconductor 1, Analog_Devices 1
* dio (21): Rohm 792, Lumileds 33, OnSemi 30, Vishay 22, NXP 13, Diodes_Inc. 10, Nichia 4, GI 3, Fairchild 3, Central 2, International_Rectifier 2, Zetex 2, Littlefuse 2, Onsemi 1, Toko 1, Microsemi 1, AOT 1, Luminus 1, Seoul_Semiconductor 1, CREE 1, (none) 1
* jft (4): Linear_Systems 129, Siliconix 6, Vishay 2, Fairchild 1
* mos (21): Infineon 413, International_Rectifier 146, Siliconix 135, Rohm 126, Fairchild 81, AOS 79, NXP 72, Alpha_&_Omega 58, Vishay 48, Renesas 15, STMicroelectronics 7, IXYS 6, Onsemi 6, Zetex 2, NEC 2, TI 2, infineon 2, Advanced_Power_Electronics 1, Linear_Systems 1, Nexperia 1, (none) 1

No duplicate model names (case-insensitive) within any file.

## 3. Binary databases: standard.cap / .ind / .bead / .res (MFC CArchive)

All four are a plain MFC `CArchive` serialization of a collection of `CObject`-derived records
(little-endian throughout, no header/magic, no trailer; parser consumes exactly the file size):

```
u16  count                      ; if 0xFFFF then u32 count follows (MFC WriteCount)
record[count]:
  u16  tag
       0xFFFF  -> new class:  u16 schema (=0), u16 nameLen, char name[nameLen] (ASCII)
       0x8001  -> reference to class index 1 (all later records)
  CString  x N                  ; MFC CString: u8 len; 0xFF -> u16 len; 0xFFFF -> u32 len;
                                ;   u8 0xFF + u16 0xFFFE prefix marks a UTF-16 string (not used here)
                                ;   bytes are ANSI/cp1252 ("Würth" = 57 FC 72 74 68)
  float32 x M
```

Only the first record carries the class name; schema is 0 in all four files. No Unicode
CStrings occur.

| file | class | count word | strings | float32 fields (in order) |
|---|---|---:|---|---|
| standard.cap | `CCapacitorRec` | 0x2A34 = 10804 | Mfg, Part No., Type | C [F], Voltage [V], Irms [A], Rser [Ω], f4 (always 0), Lser [H], f6 (always 0) |
| standard.ind | `CInductorRec` | 0x3438 = 13368 | Mfg, Part No. | L [H], Ipk [A], Rser [Ω], Rpar [Ω], Cpar [F] |
| standard.bead | `CInductorRec` | 0x0173 = 371 | Mfg, Part No. | L, Ipk, Rser, Rpar, Cpar (same class as inductors) |
| standard.res | `CResistorRec` | 0x01E1 = 481 | Mfg, Part No. (both empty) | R [Ω], f1 = 0.1, f2 = 0.01 (constant) |

Record size = 2 (tag) + sum(1+len(str)) + 4*M bytes. Made-up example showing the layout of a first
cap record (offset 0x02; manufacturer `Acme`, part `XC100`, type `X7R`, 1 µF, 16 V, Rser 0.05 Ω):
`FF FF 00 00 0D 00 "CCapacitorRec" 04 "Acme" 05 "XC100" 03 "X7R" BD 37 86 35 (1e-6)
00 00 80 41 (16) 00000000 CD CC 4C 3D (0.05) 00000000 00000000 00000000`, then `01 80` starts the
next record.

Notes:

* Capacitor f4/f6 are always 0.0 in the shipped data and have no DB column. Picked capacitors in
  the example schematics can carry `Cpar=` in their SpiceLine (§5), so f4/f6 are probably
  Rpar/Cpar (unconfirmed).
* Resistor f1/f2: the SQLite mirror labels them `Tolerance`=0.1 and `Power`=0.01. Data says
  otherwise: the 481 values are exactly the E96 (1 %) series 10 Ω-1 MΩ, and a shipped example
  picked from this DB writes `SYMATTR SpiceLine tol=1 pwr=0.1` (examples/Applications/LT3761A.asc,
  28.7K). So most likely f1 = Power [W] = 0.1 and f2 = Tolerance as a fraction (0.01 -> `tol=1` %),
  i.e. the DB column names are swapped.
* Beads use the same L/Rser/Rpar/Cpar record as inductors.

Value domains (from the DB, = binary):

| db | column | nulls | distinct | min | max | notes |
|---|---|---:|---:|---|---|---|
| cap | C | 0 | 325 | 1e-13 | 350 | |
| cap | Mfg | 0 | 11 | | | Würth Elektronik 3407, KEMET 3113, Vishay 1864, Murata 1496, Nichicon 497, Panasonic 230, Chemi-Con 80, AVX 53, Rubycon 34, TDK 17, SANYO 13 |
| cap | Part No. | 0 | 10804 | | | unique |
| cap | Type | 0 | 15 | | | X7R 2830, Al electrolytic 2628, Tantalum 1422, C0G 1010, X5R 711, Tantalum Conf Coat 541, NP0 393, Al polymer 310, Tantalum Polymer 269, COG 257, X2 235, Tantalum Wet 94, Box 84, X1Y2 11, Super Capacitor 9 |
| cap | Voltage | 0 | 45 | 2 | 3000 | |
| cap | Irms | 3030 | 1592 | 7e-4 | 25.7 | NULL = 0 in the CArchive file |
| cap | Rser | 1472 | 2554 | 8e-4 | 43 | |
| cap | Lser | 7140 | 2290 | 7e-14 | 1.35e-7 | |
| ind | L | 0 | 489 | 4.5e-10 | 0.12 | |
| ind | Mfg | 0 | 16 | | | Coilcraft 4992, Würth Elektronik 2923, Bourns, Inc. 2766, Murata 1555, Taiyo Yuden 248, Coiltronics 220, Sumida 203, Vishay 146, XFMRS 109, KEMET 71, Gowanda 44, Toko 35, Pulse 21, TDK 20, Hurricane 10, EE Magnetics 5 |
| ind | Ipk | 0 | 959 | 0.017 | 130 | |
| ind | Rser | 0 | 2364 | 1.23e-4 | 350 | |
| ind | Rpar | 2431 | 8831 | 0.066 | 6.59e9 | |
| ind | Cpar | 9492 | 2822 | 3e-14 | 2.21e-10 | |
| bead | all | 0 | | | | Mfg = Würth Elektronik only; L 3e-9..1.4e-5, Ipk 0.05..18, Rser 4e-4..50, Rpar 10.9..7470, Cpar 1e-16..2.4e-10 |
| res | R | 0 | 481 | 10 | 1e6 | E96 decades; Mfg/Part No. NULL (empty strings in the CArchive file) |

## 4. SQLite mirrors (`standard_*.db`)

All: SQLite 3.53.4, UTF-8, page size 4096, user_version 0, application_id 0. Each has one data
table plus `sqlite_sequence`. Full schema (also in `component_db_dump/*.schema.sql`):

```sql
CREATE TABLE BJT        (id INTEGER PRIMARY KEY AUTOINCREMENT, "Model" TEXT);
CREATE TABLE Diode      (id INTEGER PRIMARY KEY AUTOINCREMENT, "Model" TEXT);
CREATE TABLE JFET       (id INTEGER PRIMARY KEY AUTOINCREMENT, "Model" TEXT);
CREATE TABLE MOSFET     (id INTEGER PRIMARY KEY AUTOINCREMENT, "Model" TEXT);
CREATE TABLE Capacitor  (id INTEGER PRIMARY KEY AUTOINCREMENT, "C" REAL, "Mfg" TEXT, "Part No." TEXT,
                         "Type" TEXT, "Voltage" REAL, "Irms" REAL, "Rser" REAL, "Lser" REAL);
CREATE TABLE Inductor   (id INTEGER PRIMARY KEY AUTOINCREMENT, "L" REAL, "Mfg" TEXT, "Part No." TEXT,
                         "Ipk" REAL, "Rser" REAL, "Rpar" REAL, "Cpar" REAL);
CREATE TABLE FerriteBead(id INTEGER PRIMARY KEY AUTOINCREMENT, "L" REAL, "Mfg" TEXT, "Part No." TEXT,
                         "Ipk" REAL, "Rser" REAL, "Rpar" REAL, "Cpar" REAL);
CREATE TABLE Resistor   (id INTEGER PRIMARY KEY AUTOINCREMENT, "R" REAL, "Mfg" TEXT, "Part No." TEXT,
                         "Power" REAL, "Tolerance" REAL);
CREATE TABLE sqlite_sequence(name,seq);   -- one row: (<table>, <rowcount>)
```

| db | rows | pages | file change counter |
|---|---:|---:|---:|
| bjt | 297 | 30 | 298 |
| dio | 926 | 51 | 927 |
| jft | 138 | 11 | 139 |
| mos | 1204 | 71 | 1205 |
| cap | 10804 | 207 | 10805 |
| ind | 13368 | 230 | 13369 |
| bead | 371 | 11 | 372 |
| res | 481 | 7 | 482 |

Sample rows (made up; they show the layout only):

```
BJT    1|.model QX100 NPN(IS=1E-14 BF=150 VAF=80 CJC=5E-12 CJE=20E-12 TF=500E-12 Vceo=40 Icrating=200m mfg=Acme)
Diode  1|.model DX1 D(Is=3n Rs=.5 N=1.8 Cjo=3p tt=10n Iave=150m Vpk=80 mfg=Acme type=silicon)
JFET   1|.model JX5 NJF(Beta=1m Vto=-2 Lambda=2m ... mfg=Acme)
MOSFET 1|.model MX30 VDMOS(Rg=2 Rd=2m Rs=1m ... mfg=Acme Vds=30 Ron=5m Qg=20n)
Capacitor 1|9.99999997475243e-07|Acme|XC100|X7R|16.0||0.0500000007450581|
Inductor  1|9.99999974737875e-06|Acme|XL220-100|1.5|0.100000001490116|20000.0|1.99999999200839e-12
FerriteBead 1|9.99999993922529e-09|Acme|XB0402-600|0.5|0.0500000007450581|60.0|9.99999996004197e-13
Resistor  1|10.0|||0.00999999977648258|0.100000001490116
```

## 5. How LTspice uses the databases

From the help (`assistedmode.htm`, `inductormodels.htm`, `mosfetmodels.htm`, `netlistoptions.htm`,
`programupdates.htm`) and `reference/DEVICE-MODELS-GUIDE.md`, `SPICE-SYNTAX-REFERENCE.md`:

* Right-clicking the body of a R/C/L/D/Q/M/J symbol opens the "assisted mode" component editor,
  which lists stock parts. The list = `standard.X` + `user.X` (user files live in the user folder,
  `Documents\LTspice` by default, configurable in Search Paths).
  `File > New Library > Capacitor/Inductor/Resistor/...` creates a new `.cap/.ind/.res/...`
  document in the same CArchive format (the user DBs for cap/ind/res/bead are binary too; `user.dio`
  / `user.mos` etc. are SPICE text in the same format as standard).
* `standard.*` is overwritten on every update; users must not edit it.
* Netlisting ("Default Libraries" option, on by default): when the schematic contains a D, Q, M or J
  device, the netlister emits `.lib <...>\lib\cmp\standard.dio` (resp. .bjt/.mos/.jft) and
  `.lib user.dio` if present. So semiconductor parts are referenced purely by model name.
  R/C/L databases are never included in the netlist - the picked values are copied into
  the instance attributes.
* Symbol attributes of the base symbols (`sym/*.asy`): `npn.asy` Value=NPN Prefix=QN; `pnp.asy`
  QP; `nmos.asy` MN/NMOS; `pmos.asy` MP/PMOS; `njf.asy` JN/NJF; `pjf.asy` JP/PJF; `diode.asy`,
  `schottky.asy`, `zener.asy`, `LED.asy`, `varactor.asy`, `TVSdiode.asy` Prefix D Value D;
  `cap.asy`/`polcap.asy` C; `ind.asy`/`ind2.asy` L; `res.asy`/`res2.asy` R;
  `FerriteBead.asy`/`FerriteBead2.asy` SymbolType BLOCK, Prefix `L_Ferrite_Bead` (special).
  The two-letter prefixes (QN/QP, MN/MP, JN/JP) are netlisted as Q/M/J; the second letter tells the
  pick dialog which polarity to list.

### What a pick writes into the .asc (observed in `re/extract/examples/**/*.asc`, 4365 files)

| device | attributes written | example |
|---|---|---|
| BJT/MOS/JFET/diode | `SYMATTR Value <model name>` only | `SYMATTR Value 2N3904` (31 files), `Value IRFP240`, `Value 1N5818` |
| capacitor | `SYMATTR Value <C>` + `SYMATTR SpiceLine V=<V> Irms=<Irms> Rser=<Rser> Lser=<Lser> [Cpar=..] mfg="<Mfg>" pn="<Part No.>" type="<Type>"` | `SYMATTR Value 47µ` / `SYMATTR SpiceLine V=10 Irms=0 Rser=0.0027 Lser=800p Cpar=1p mfg="Würth Elektronik" pn="885012108012 WCAP-CSGP 1206" type="X5R"` |
| inductor | `SYMATTR Value <L>` + `SpiceLine Ipk=<Ipk> Rser=<Rser> Rpar=<Rpar> Cpar=<Cpar> mfg="<Mfg>" pn="<Part No.>"` (long lines split into `SpiceLine2`) | `SpiceLine Ipk=1.84 Rser=0.056 Rpar=942 Cpar=0 mfg="Coilcraft" pn="MSS6132-103"`; `SpiceLine Ipk=1.2 Rser=0.28 Rpar=14215.5` + `SpiceLine2 mfg="Würth Elektronik" pn="74438336100 WE-MAPI 3020"` |
| resistor | `SYMATTR Value <R>` + `SpiceLine tol=<%> pwr=<W>` | `SYMATTR Value 28.7K` / `SYMATTR SpiceLine tol=1 pwr=0.1` |

`mfg=`, `pn=`, `type=`, `tol=`, `pwr=`, `Ipk=`, `V=`, `Irms=` are informational instance parameters
(used by the BOM export and the stress report [doc]), while `Rser/Lser/Rpar/Cpar` are real L/C instance parameters. Values are written with
`%g`-style engineering formatting (`800p`, `410m`), strings double-quoted. The .asc files are
cp1252 so `µ` = 0xB5 and `ü` = 0xFC. Counts across examples: cap SpiceLine 1870 (polcap 435),
ind SpiceLine 1155, res SpiceLine 18.

## 6. Implementation notes for turbo-spice

* Read `standard.X` (authoritative) with: encoding sniff (UTF-16LE no BOM vs cp1252), SPICE
  `.model` parser that handles `+` continuations, `;` comments, `ako:`, bare flags, and quoted
  values. For cap/ind/bead/res implement the 30-line CArchive reader above (and a writer for
  `user.*`). The DBs can serve as a test oracle (float32 equality; NULL == 0).
* Polarity: BJT from TYPE, JFET from NJF/PJF, MOS from TYPE NMOS/PMOS or VDMOS + `pchan` flag.
