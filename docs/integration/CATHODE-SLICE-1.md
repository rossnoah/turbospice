# Cathode integration, slice 1: what Cathode calls

Status: the TurboSpice side of slice 1 (`CATHODE.md` §6, "TurboSpice") is implemented.
This document is the contract for the Cathode side: what to export, which commands to run,
and what comes back. The design and its reasoning are in [`CATHODE.md`](CATHODE.md).

Nothing in this slice needs a change to KiCad's C++ or to the TurboSpice app.

---

## 1. What TurboSpice now provides

| Piece | Where |
|---|---|
| KiCad dialect: KiCad SPICE exports are detected (first line `.title KiCad schematic`) and lowered: `.save`/`.probe` dropped, `.control` blocks skipped, `REF __REF` placeholders reported as `unmodeled-part`, XSPICE `A` lines and code-model `.model`s reported as `unsupported-xspice` | `crates/tspice-netlist/src/kicad.rs`; used by `tspice check`/`run` and every MCP tool |
| `--dialect auto\|ltspice\|kicad` on `tspice check` and `tspice run` | `crates/tspice-cli` |
| `tspice kicad formats` | lists the formats and stand-ins this build knows |
| `tspice kicad import BUNDLE [-o DIR] [--no-standins] [--refresh-testbench]` | `crates/tspice-session/src/kicad/` |
| Stand-ins `led`, `ldo`, `opamp`, `ferrite`, `remove`, plus `stub` (leave the part open) | `crates/tspice-session/src/kicad/standins.rs` |
| MCP tool `import_kicad` (also a `tspice serve` method) | `crates/tspice-mcp/src/backend.rs` |
| JSON Schemas | `docs/integration/schemas/` (below) |
| Tests on bundles from our own KiCad designs | `crates/tspice-session/tests/kicad_import.rs`, `kicad_schemas.rs`, `crates/tspice-cli/tests/{cli,mcp}.rs`, `conformance/circuits/kicad/` (generated testbenches checked against LTspice) |

### Schemas

| File | Format id | Written by | Read by |
|---|---|---|---|
| `schemas/kicad-handoff-1.json` | `tspice.kicad-handoff/1` | **Cathode** (`sim_export`) | `tspice kicad import`, MCP `import_kicad` |
| `schemas/kicad-import-1.json` | `tspice.kicad-import/1` | `tspice --json kicad import`, MCP `import_kicad` | **Cathode** |
| `schemas/kicad-link-1.json` | `tspice.kicad-link/1` | `tspice kicad import` (`testbench.tspice-link.json`) | Cathode (staleness, net map), the later back-annotator |
| `schemas/backanno-1.json` | `tspice.backanno/1` | later slice (P4) | Cathode (P4) |

The hand-off and back-annotation schemas are the hand-written contract (§5.1/§5.2 of
`CATHODE.md`, with clarifications). The import-result and link schemas are generated from the
Rust types and a test keeps them current. All formats carry a major version: readers reject
unknown majors and ignore unknown fields.

---

## 2. The Cathode tools, call by call

All paths are absolute. Every `tspice` call takes the global `--json` flag before the
subcommand and prints one JSON document on stdout.

### 2.1 Finding the binary

Resolution order (from `CATHODE.md` §4 "Risks"): `$CATHODE_TSPICE`, then `tspice` in
`~/.cathode/config.json`, then `/Applications/TurboSpice.app/Contents/MacOS/tspice`
(Windows/Linux equivalents), then `PATH`.

Check it once per session:

```sh
tspice --json kicad formats
```

```json
{
  "handoff": ["tspice.kicad-handoff/1"],
  "backanno": [],
  "link": ["tspice.kicad-link/1"],
  "import_result": ["tspice.kicad-import/1"],
  "standins": ["led", "ldo", "opamp", "ferrite", "remove", "stub"],
  "version": "0.1.0"
}
```

If `handoff` lacks `tspice.kicad-handoff/1`, or the command fails, the `sim_*` tools stay
registered and fail softly ("TurboSpice not found / too old").

### 2.2 `sim_export`

1. **Save** the schematic (`link.sch.save()`): the netlist job reads the file on disk.
2. **Export** KiCad's SPICE netlist of the whole design to `.cathode/sim/<name>/kicad.cir`:
   IPC `RunSchematicJobExportNetlist` with `SNF_SPICE`, or headless
   `kicad-cli sch export netlist --format spice -o kicad.cir <sch>`.
3. **Read** `symbols()` and `netlist()` and resolve the scope (selection refs, a block's
   `Design.blocks[].refs`, or everything).
4. **Write** `.cathode/sim/<name>/handoff.json` (schema `kicad-handoff-1.json`):

   | Bundle field | From |
   |---|---|
   | `id` | random; keep it stable across re-exports of the same `<name>` so the testbench header still matches |
   | `source.tool` | `"cathode"` |
   | `source.project`, `schematic`, `scope`, `scope_label`, `design_hash`, `created` | the project, `.kicad_sch` path, scope kind, a label like `"block ldo"`, the hash of `.cathode/sync-base.json` |
   | `spice.dialect` | required; always `"kicad-ngspice"` (without it the bundle is invalid: `missing field "dialect"`, exit 1) |
   | `spice.path` | `"kicad.cir"` (relative paths resolve against the bundle's folder), or put the text in `spice.text` |
   | `parts[]` | **every** symbol in the design (not just the scope): `ref`, `uuid`, `lib_id`, `value`, `in_scope`, `status`, `locked` (`ai.lock`), `sim` (raw `Sim.*` fields), `pins[]` (`number`, `name`, electrical `type`, SPICE `net` or `null` for no-connect), `tunable` (`"Value"` for R/C/L whose value is the Value field), optional `standin` |
   | `nets[]` | `kicad` name, `spice` name (KiCad's `/sheet/NET`, `+3V3`, `GND` as in `kicad.cir`), `kind` (`ground` for GND/`power:GND*` nets, `power` for other power-symbol nets, else `signal`), `rail.voltage` from `powerTree`. Always send `kind`: it decides whether a net is a supply (see §4, "Ports") |
   | `ports[]` | only ports the agent or user asked for (`sim_export.ports`); may be `[]` |
   | `analyses`, `directives`, `probes` | from `sim_export.analysis` / `directives` |

   **Net names.** KiCad's SPICE exporter rewrites whitespace, `(` and `)` in net names to `_`:
   `netlist()` says `Net-(D1-A)`, `kicad.cir` says `Net-_D1-A_`. Either form may go into
   `pins[].net`, `nets[].spice` and `ports[].net`; the importer applies the same rewrite (note
   `net-name`) and keeps KiCad's name in the net map. Any other difference (a renamed net, a
   stale `kicad.cir`) splits the DUT into two nets: the import warns `net-name-mismatch` for
   every net of a modeled part that `kicad.cir` doesn't contain.

   `status` per part: `excluded` if excluded from simulation; `unmodeled` if `kicad.cir` has
   the placeholder `REF __REF`; `unsupported` for XSPICE/IBIS models; `modeled` when it has
   `Sim.Device`; otherwise `inferred` (R/C/L from the reference and value). Parts outside the
   scope matter: their pins decide which nets are cut and how cut nets are driven.

5. **Import**:

   ```sh
   tspice --json kicad import .cathode/sim/<name>/handoff.json
   ```

   Add `--refresh-testbench` when the user asks to start the testbench over, and
   `--no-standins` to see every unmodeled part as an open stub.

6. **Tell the agent** (from the result, schema `kicad-import-1.json`): the testbench path; the
   port table (`net`, `role`, `drive`/`load`, `why`, `origin`); `standins[]` and `stubbed[]`
   (what was approximated or left open); `tunables[]` (parameter = reference); the net map
   (`nets[]`: KiCad name → `vector` to read); and error/warning `diagnostics`.

Exit codes of `kicad import`:

| Code | Meaning | `status` |
|---:|---|---|
| 0 | files written; the testbench checks clean (notes/warnings possible) | `ok` |
| 1 | files written but the testbench has errors (`port-voltage-unknown`, `net-case-collision`, netlist errors), **or** the bundle is invalid (no files; `{"error": ...}`) | `invalid` |
| 3 | files written but the testbench check reports constructs the simulator does not support (reserved; the current checks report none, see below) | `unsupported` |
| 4 | a file is missing or unreadable (bundle, `spice.path`) or the output folder isn't writable (`{"error": ...}`) | – |

Parts the simulator can't model (XSPICE, IBIS, no model) are not exit 3: they get a stand-in,
or are left open with a `stubbed-part` warning and an entry in `stubbed[]`, and the import
exits 0. Check `stubbed[]` to tell the agent what is missing.

These are the CLI's existing codes (3 = unsupported, 4 = files). `CATHODE.md` §5.3 had 3 and 4
the other way round; the CLI's codes win.

Example result (abridged), for our `ldo` fixture with scope U1, C2, R3, D1:

```json
{
  "format": "tspice.kicad-import/1", "ok": true, "status": "ok", "handoff_id": "ldo-block",
  "dut": "/…/dut.sub", "testbench": "/…/testbench.cir", "link": "/…/testbench.tspice-link.json",
  "testbench_written": true, "subckt": "DUT", "instance": "Xdut",
  "ports": [
    {"net": "/VIN", "kicad": "/VIN", "role": "supply", "pin": true, "origin": "bundle",
     "drive": "DC 5", "series_r": "10m", "vector": "V(/vin)", "why": "given in the bundle"},
    {"net": "+3V3", "kicad": "+3V3", "role": "output", "pin": true, "origin": "inferred",
     "vector": "V(+3v3)", "why": "driven inside the scope; loaded only by 1 GOhm to ground"},
    {"net": "GND", "kicad": "GND", "role": "ground", "pin": false, "origin": "inferred",
     "why": "ground net (node 0)"}
  ],
  "standins": [
    {"ref": "D1", "standin": "led", "elements": ["D1"], "note": "generic red LED: Vf 1.9 V at 10 mA"},
    {"ref": "U1", "standin": "ldo", "elements": ["XU1"], "note": "generic linear regulator: Vout 3.3 V, dropout 1 V, 10 mOhm output, 5 mA quiescent"}
  ],
  "stubbed": [],
  "tunables": [
    {"param": "C2", "ref": "C2", "element": "C2", "original": "22u", "spice_value": "22u", "value": 2.2e-05, "field": "Value"},
    {"param": "R3", "ref": "R3", "element": "R3", "original": "1.5k", "spice_value": "1.5k", "value": 1500.0, "field": "Value"}
  ],
  "nets": [
    {"kicad": "+3V3", "spice": "+3V3", "vector": "V(+3v3)"},
    {"kicad": "/LED_A", "spice": "/LED_A", "vector": "V(xdut:/led_a)"},
    {"kicad": "/VIN", "spice": "/VIN", "vector": "V(/vin)"},
    {"kicad": "GND", "spice": "GND"}
  ],
  "analyses": [".tran 2m"],
  "diagnostics": [{"severity": "note", "code": "standin", "message": "D1: led stand-in, …"}]
}
```

### 2.3 `sim_run`

```sh
tspice --json run <testbench.cir> [--timeout S] [--analysis ".ac"] [--default ".options …"]
```

Returns the run summary: `ok`, `status` (`ok`, `invalid`, `failed`, `unsupported`,
`cancelled`), `analysis`, `steps`, `points`, `timing`, `measurements` (the `.meas` values),
`diagnostics`, and `files` (`raw`, `log`, `op_raw`, `db`, `store`). Exit codes: 0 ok,
1 failed, 3 unsupported, 4 file problems, 5 cancelled or timed out.

When `sim_run` gets extra `directives` (Ask mode must not edit the testbench), write a copy
next to the testbench (`<name>.run.cir`: the testbench with the directives inserted before
`.end`) and run that. `.include dut.sub` resolves relative to the netlist's folder, so the
copy must stay in the same folder.

### 2.4 `sim_read`

| Need | Command |
|---|---|
| statistics (min/max/avg/rms/pp, rise/fall, overshoot, settling) | `tspice --json query <testbench.raw> --stats SIG… [--from X --to Y] [--step N]` |
| value at x | `tspice --json query <raw> SIG… --at X` |
| operating point | `tspice --json query <raw> --op` |
| `.meas` after the fact | `tspice --json meas <raw> -e "tran vripple PP V(+3v3)" [-e …]` |

**Signal names.** Accept KiCad net names and map them with the import result's `nets[]`
(or the link file): ports are top-level nodes, `V(<net>)`; nets inside the DUT are
`V(xdut:<net>)`; everything is lower case (`V(xdut:/led_a)`). Part currents inside the DUT are
`I(xdut:<element>)` (`I(xdut:r3)`, `I(xdut:d1)`); `standins[].elements` gives the element
names of approximated parts. Echo the mapping back to the agent. The generated testbench
`.save`s the DUT's internal nets and two-terminal part currents, which a subcircuit does not
save by default; if the agent rewrites the `.save` line, it decides what is kept.

### 2.5 `sim_plot`

```sh
tspice --json plot <raw> SIG… -o <tmp>.png [--from X --to Y] [--title T] [--width W --height H]
```

Return the PNG as image content.

### 2.6 The MCP route (b2, later)

The same import is the MCP tool `import_kicad` (`bundle_path`, `out_dir`, `standins`,
`refresh_testbench`). It returns the import result plus `design_id` and makes the testbench the
active design, so `run_simulation`, `get_signal_stats`, `evaluate_meas` and `plot_waveforms`
work on it without a path. `tspice serve` exposes it as the JSON-RPC method `import_kicad`.

---

## 3. What the import generates

All three files go into the bundle's folder unless `-o`/`out_dir` says otherwise.

**`dut.sub`, regenerated on every import.** It holds:

- a header listing the ports, stand-ins and parts left open;
- KiCad's `.model`/`.include`/`.lib`/`.param`/`.func`/`.subckt` lines, kept global;
- the stand-in definitions (`TSPICE_LDO`, `TSPICE_LDO_ADJ`, `TSPICE_OPAMP`, `TSPICE_LED_<vf>`);
- `.subckt DUT <port nets…> params: R3=1.5k C2=22u …`, then the in-scope element lines as KiCad
  wrote them. A DUT without ports (a self-contained design with its own sources) gets the
  placeholder pin `tspice_tie`, which the testbench ties to node 0 (`Xdut 0 DUT …`): LTspice
  rejects a subcircuit without pins. Ground nets are rewritten to `0`, and simple R/C/L values become `{<ref>}`.

**`testbench.cir`, created once.** After that it belongs to the user and the agent.

- Its first line is `* tspice-handoff <id>`.
- `.include dut.sub` brings in the DUT.
- `.param R3=1.5k C2=22u …` holds the tunable values, and `Xdut <ports> DUT R3={R3} C2={C2} …`
  passes them to the DUT. To tune a value, edit the `.param` line, sweep it with
  `.step param R3 list 470 1k 2.2k`, or override it on the `Xdut` line.
- Each port gets a drive:
  - supply ports get `V…` behind `series_r` (default 10 mΩ);
  - input ports get `V…` with their `drive` (default `DC 0 AC 1`);
  - output ports get their `load` (`R=`, `C=`, `L=`, `I=` for a current sink), plus 1 GΩ to
    ground when the load has no resistor.
- A `.save` line keeps internal nets.
- Analyses come from the bundle's `analyses`, else from KiCad's sim command in `kicad.cir`, else
  `.op`. The bundle's `directives` follow.

Re-importing keeps an existing testbench. If the ports changed, the result has a
`testbench-stale` warning; `--refresh-testbench` (`refresh_testbench`) rewrites it.

**`testbench.tspice-link.json`, rewritten on every import.** It holds:

- the handoff id and the bundle, DUT and testbench paths;
- the source;
- the ports;
- `parts`: DUT element → `{ref, uuid, tunable, original, param, standin}`;
- `tunables`;
- `nets`: SPICE → KiCad.

Cathode can compare its `handoff_id` and `source.design_hash` to warn when the design has
moved on since the export.

---

## 4. Rules TurboSpice applies (so Cathode doesn't have to)

**Element ownership.** An element line belongs to the part whose reference equals the
instance name, or equals it without one device letter (`XU1` → `U1`). Lines of out-of-scope
parts are dropped. With `scope: "design"`, lines that belong to no listed part are kept;
otherwise they are dropped. Either way there is a warning.

**Ground.** These nets are ground: nets with `kind: "ground"`; nets whose last path component
is `GND` or `0` (any case); and nets with an explicit `ground` port. They become node 0. Other
names (`GNDA`, `AGND`) are ordinary nets unless the bundle marks them ground.

**Ports.** Every explicit `ports[]` entry is used as given, in order. For a supply port without
`drive`, the voltage comes from `nets[].rail.voltage`, then from the name (here any `VBUS_*` is
5 V). If neither gives
one, the import reports error `port-voltage-unknown`. TurboSpice then appends, in net-name
order:

1. every **cut net** (pins both inside and outside the kept parts) not listed explicitly;
2. every **power net with nothing driving it inside the scope**: the net has `kind: "power"`, a
   rail voltage or a rail-like name, and no kept `power_out`/`output` pin or source drives it.
   KiCad schematics rarely draw their supplies, so whole-design imports need these ports.

Roles are inferred in order:

1. **Ground.**
2. **Supply:** a rail voltage, `kind: "power"`, a `power_out` pin outside the scope, or, only
   for nets the bundle gives no `kind`, a rail-like name. An explicit `kind: "signal"` wins
   over the name, so a filtered `/VBUS_F` behind a ferrite stays an internal net. This rule is
   skipped when a kept pin drives the net, so an LDO's `+3V3` output is an *output*, not a
   supply.
   - Rail-like names: `+3V3`, `-12V`, `VCC`, `VDD`, `VBUS`, `VBAT`, ... alone, or with a
     voltage or domain suffix (`VCC_3V3`, `VDD_1V8`, `AVDD_IO`). A rail prefix with another
     suffix (`VCC_EN`, `VBUS_DET`, `VDD_SENSE`) is a signal.
   - Voltage comes from `rail.voltage`, then from the name: `+3V3` is 3.3, `+5V` is 5, `-12V`
     is -12, `VCC_1V8` is 1.8, `VBUS` is 5 (and `VBUS_*` for `kind: "power"` nets).
3. **Input:** an outside pin of type output, tri_state, bidirectional, open-collector or
   open-emitter. The default drive is `DC 0 AC 1`.
4. **Output:** everything else.

Removed parts (connectors) count as outside, so their nets become ports.

**Case.** Net names that differ only in case are an error (`net-case-collision`), because the
simulator folds names to lower case.

**Stand-ins.** These apply to in-scope parts with status `unmodeled` or `unsupported`, or with
no model line in `kicad.cir`. A `standin` field in the bundle wins. `"stub"` leaves the part
open. Otherwise TurboSpice picks one by library and pins:

| id | Picked for | Behaviour |
|---|---|---|
| `remove` | `Connector*:`, `TestPoint`, `MountingHole`, `Mechanical:`, refs J/P/CN/TP/H/MH | removed; its nets become ports |
| `led` | `Device:LED*`, `D` refs whose library or value says LED | Shockley diode, N=2, Rs=2 Ω, Vf at 10 mA by colour in the value: IR 1.3, red 1.9, orange/amber 2.0, yellow 2.05, green 2.1, blue/white/UV 3.0 V; otherwise 2.0 V with a note. Pins A/K by name, else KiCad's 1=K, 2=A. |
| `ldo` | `Regulator_Linear:*`, or parts with input (VI/VIN/IN), output (VO/VOUT/OUT) and ground pins | `Vout = min(Vset, Vin − 1 V)` behind 10 mΩ. The input supplies the load current plus 5 mA. Vset comes from the value or name (`AMS1117-3.3`, `LM7805`, `MCP1700-3302`, `3V3`). Adjustable parts (`ADJ`) regulate `V(ADJ) + 1.25 V`. Enable pins are ignored. An unknown Vset means the part is left open, with the reason. |
| `opamp` | `Amplifier_Operational:*`, or parts with +/− input pins | one section per (+, −, output) triple, paired by pin number: Aol 100 dB, GBW 1 MHz, output clamped to the rails, 50 Ω. No slew limit and no supply current. A section whose inputs are both no-connect is left out (the note says so). |
| `ferrite` | `*Ferrite*`, `FB` refs | 50 mΩ in series with R‖L, which reaches the rated impedance at the rated frequency (`600R@100MHz`; default 100 Ω at 100 MHz). |

Anything else is left open ("stubbed"): it is reported, and its pins stay unconnected.

---

## 5. Things we ran into (for the Cathode side)

- **Save before exporting.** `kicad-cli`/the netlist job read the file on disk.
- **Pin order of `Sim.Device` parts.** If a part has `Sim.Device` but no `Sim.Pins`,
  KiCad emits its pins in symbol-pin order. For `Device:D` that is K then A, so the diode is
  reversed. KiCad's library symbols carry `Sim.Pins` (`1=K 2=A`). Our `.circuit` experiment
  that set `"Sim.Device"=D` on an instance lost the library's `Sim.Pins` from the export.
- **`.circuit` `Sim.*` props were only partly synced.** In our runs, `circuit build` kept some
  of a part's `Sim.*` fields and dropped others, depending on the sync history. We had to patch
  the `.kicad_sch` by hand to get `Sim.Device`, `Sim.Pins` and `Sim.Params` together. Worth
  a test in `packages/circuit`.
- **Nets touched only by unmodeled parts don't appear in `kicad.cir`** (e.g. `VBUS` between a
  connector and a ferrite bead). The bundle's `parts[].pins` carry them, which is why every
  part must be in the bundle.
- **Lower case.** Results use lower-case vectors (`V(+3v3)`, `V(xdut:/led_a)`). Map names
  case-insensitively.
- **Names that look odd still work.** Net names such as `+3V3`, `/LED_A`, `/sheet/NET` and
  `Net-_D1-A_` work as nodes and as subcircuit pins in TurboSpice and in LTspice; names with
  `(`, `)` or spaces do not (see "Net names" in §2.2). The generated files also run unchanged
  in LTspice 26.1.1: `conformance/circuits/kicad/` checks this against the oracle.

---

## 6. Suggested Cathode tests

- **vitest for the bundle builder.** Feed it `SymbolInfo[]` and `NetInfo[]` built from
  `crates/tspice-session/tests/data/kicad/*/design.circuit`. Compare the parts, pins and
  statuses with the fixture bundles there (`gen_bundle.py` shows the field mapping). The
  fixtures are our designs; Cathode can copy them.
- **e2e (`packages/agent/scripts/sim-e2e.ts`).**
  1. Build `examples/usb-ldo` headless.
  2. Export block `ldo` (U1, C1, C2, R3, D1; `VBUS` gets a 5 V rail or port).
  3. Run `tspice --json kicad import`.
  4. Add `I=100m` as the `+3V3` load and `.tran 2m`, then run.
  5. Expect V(+3v3) ≈ 3.3 V. Expect `.meas tran vripple PP V(+3v3)` to be printed.
- **Exit-code handling.** Cover 0 (also with an XSPICE part left open: check `stubbed[]`),
  1 (`port-voltage-unknown` when a supply has no voltage, or a bundle without
  `spice.dialect`) and 4 (missing `kicad.cir`). Handle 3 like 1, but no current input
  produces it.

---

## 7. Not in this slice

- **Back-annotation:** `tspice kicad backanno`, MCP `get_backannotation` (P4). The
  schema is committed and the link file already records `ref`, `uuid`, `tunable`, `original`
  and `param` for every tunable.
- **`dialect` on MCP tools:** an optional `dialect` argument on `open_design`, `run_simulation`,
  `get_netlist` and `get_diagnostics`. Auto-detection covers KiCad exports; the CLI has
  `--dialect`.
- **Generic tools:** `extract_subcircuit` / `tspice extract` (P2).
- **App and stand-in coverage:** the app hand-off (`sim_open`, `*.tspice-link.json` in the app),
  and stand-ins beyond the five models above (`led`, `ldo`, `opamp`, `ferrite`, `remove`; `stub` only leaves a part open): comparators, MOSFET drivers, switching regulators.
- **Tunable values beyond plain R/C/L:** values that live in `Sim.Params`, and source values.
