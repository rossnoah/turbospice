# TurboSpice and Cathode integration

Status: design proposal, 2026-10-07. It covers TODO item 3: "Move circuits, or parts of them, into
the simulator, and let cathode's agent use the simulator tools."

Slice 1 on the TurboSpice side (the `kicad` dialect, `tspice kicad import`, `import_kicad`, the
schemas in `schemas/`) is implemented; what the Cathode side calls is in
[`CATHODE-SLICE-1.md`](CATHODE-SLICE-1.md).

Snapshots read: cathode `108f75d` (desktop submodule `5485965bf5`), turbo-spice `bad49cd`.
Nothing in either repository was changed. The probes in §1.7 were run in `/tmp` copies.

---

## 0. Summary

- **Cathode** is a KiCad fork with a TypeScript AI agent beside it. The agent writes `.circuit`
  files that compile live into the open KiCad schematic, and it drives KiCad over KiCad's IPC API
  (NNG + protobuf). Its tools are registered in-process (pi SDK) and never go through MCP, and the
  agent's `bash` is sandboxed so it cannot reach local sockets.
- **The cheapest working bridge:**
  1. Cathode exports a *hand-off bundle* (JSON). The bundle holds KiCad's own SPICE netlist, the
     full KiCad connectivity, the parts in scope and the inferred ports.
  2. TurboSpice turns the bundle into a *DUT subcircuit plus testbench*, in its own dialect.
  3. Cathode's agent gets a handful of native `sim_*` tools that shell out to the `tspice` CLI,
     which is already JSON-first.
- **Recommendation:** do (a) file hand-off and (b) agent tools together, as one pipeline, first.
  Add (d) back-annotation next, which is cheap once the DUT's values are parameters. Defer
  (c), embedding the engine in KiCad's simulator, until the first three show value.

---

## 1. Cathode: what it is

### 1.1 Product and architecture

Cathode is "an AI agent for circuit board design, built into a fork of KiCad". The user chats
with the agent in a **Cathode Agent** panel, a web view docked in eeschema and pcbnew. The agent
does the following:

- picks real parts (from a parts DB with JLCPCB/LCSC/DigiKey/Mouser sources) and reads datasheets;
- writes the design as `.circuit` files, which compile into the open schematic;
- places and routes the board, runs ERC/DRC and exports fab files.

```
KiCad fork (desktop/, C++/wx, GPLv3)
  └─ PANEL_AI_CHAT (common/widgets/panel_ai_chat.cpp): a web view that shows apps/web
        │ http/ws
        ▼
apps/server (Node 24, TS): coordinator/standalone server, chats, attachments
  └─ packages/agent: pi SDK session + tools (in-process)
        ├─ packages/kicad-ipc   NNG req0 client + protobuf bindings from desktop/api/proto
        ├─ packages/circuit     .circuit parser, elaboration, layout, 3-way sync with KiCad
        ├─ packages/parts       parts DB (~/.cathode/parts.db), datasheets, EasyEDA CAD import
        ├─ packages/constraints design intent, power tree, fab rules
        └─ packages/placer      placement, router, DRC, board review
apps/cloud (Cloudflare Worker): accounts, the model gateway, limits, shared parts library
packages/agent-spec (server-only): system prompt, skills, every tool's description
```

**Languages and build**

- **TypeScript:** an npm workspace, Node ≥ 24, `vitest` for tests and `tsx` scripts. The repo
  uses **npm**, not pnpm.
- **C++:** KiCad is built with CMake. The `build-mac-app` skill builds it into
  `/Applications/Cathode.app`.
- **Running the backend:** the panel starts `~/.cathode/bin/cathode-server` from the checkout, so
  TS changes don't need an app rebuild.
- **Headless:** `npx tsx packages/circuit/src/cli.ts build <project>` starts
  `kicad-cli api-server`, syncs, and saves the `.kicad_sch`.

Related directories: `~/Code/cathode-server`, `cathode-local` and `cathode-hosted` are clones or
branches of the same `rossnoah/cathode` repo, for other server modes. `~/Code/cathode-desktop` is
the KiCad fork (the submodule).

### 1.2 The agent and its tool system

| What | Where |
|---|---|
| Session creation, tool list (`KICAD_TOOLS`, `FILE_TOOLS`), model | `packages/agent/src/session.ts` (`createKicadSession`) |
| Tool registration entry point | `packages/agent/src/tools.ts` (`registerKicadTools`) |
| Tools registered without descriptions | `packages/agent/src/tool-api.ts` (`toolAPI`) |
| Tool descriptions and parameter docs (server-only, injected by the gateway) | `packages/agent-spec/src/tools.ts` (`TOOL_TEXT`) |
| Ask/Agent modes; read-only allowlist | `packages/agent/src/modes.ts` (`READ_ONLY`, `isReadOnlyCall`) |
| Board-edit serialization; strict params (`additionalProperties:false`) | `tools.ts` (`serializeBoardEdits`, `BOARD_EDITS`) |
| KiCad connection, sync, human edits, locks | `packages/agent/src/kicad-link.ts` (`KicadLink`) |
| Sandboxed bash (Seatbelt/bubblewrap): no unix sockets or localhost | `packages/agent/src/sandbox.ts` |
| Opening files for the user | `packages/agent/src/open-file.ts` (`openForUser`) |
| Per-message context (mode, selection, human edits, locks) | `apps/server/src/chats.ts` (`withContext`) |
| Skills (task guides) | `packages/agent-spec/skills/*`, served by the `skill` tool (`spec-tools.ts`) |

**How a tool is defined.** `pi.registerTool({ name, label, parameters: Type.Object(...),
execute })` uses TypeBox schemas. Results are `{content:[{type:"text"|"image",...}], details}`.
Tools are grouped by file: `parts-tools.ts`, `pcb-tools.ts`, `pcb-edit-tools.ts` (1.4k lines),
`fab-tools.ts`, `document-tools.ts`, `cad-tools.ts`, `library-tools.ts` and so on. There are
about 55 tools today. The schematic-side tools are `symbol_search`, `symbol_pins`,
`footprint_*`, `circuit_check`, `schematic_view`, `schematic_inspect`, `erc_run` and
`design_check`, plus the file tools `read/write/edit/ls/find/grep/bash`.

**Constraints that shape the integration**

1. **No MCP client.** pi (`@earendil-works/pi-coding-agent` 0.99.1) has no MCP support, so
   TurboSpice's tools have to be wrapped as native pi tools.
2. **`bash` can't reach TurboSpice.** It can't run a binary outside the allowed toolchain paths
   or talk to a socket. Simulator access must be a first-class tool that runs in the agent host
   process.
3. **New tools touch three places:**
   - `KICAD_TOOLS` in `session.ts`;
   - a `TOOL_TEXT` entry in `agent-spec`, without which the model sees an empty description;
   - `READ_ONLY` in `modes.ts`, or the tool is refused in Ask mode.

   The tool list is the same in every mode (this keeps the prompt cache warm), so register the
   tools even when TurboSpice is missing, and fail softly.
4. **Selection context already exists.** `PANEL_AI_CHAT::onSelectionTimer` posts
   `{type:"selection", items:[refs]}` every 500 ms. The composer shows the refs as chips, and they
   reach the agent as `[KiCad context: …]`. "Simulate this selection" needs no new C++ plumbing.

### 1.3 Schematic data model and the routes out of it

The `.circuit` files and the KiCad schematic are two views of one design, which
`packages/circuit` keeps in sync with a three-way merge:

- **Design model:** `packages/circuit/src/model.ts`, `ModelComponent {ref, lib, value,
  footprint, props, pins: pin→net, block, locked}`. The last synced state is kept in
  `.cathode/sync-base.json`. Human (KiCad) edits win conflicts.
- **Elaborated design:** `packages/circuit/src/elaborate.ts`, `Design {blocks[{name, refs}],
  components: ResolvedComponent[], nets: ResolvedNet[], instances, intent}`. Modules are
  instantiated as frames on one sheet, with local nets like `main.FB`.
- **Extra fields:** any `key=value` prop on a part becomes a KiCad user field (`sync.ts`
  `fieldProps`), so `"Sim.Device"=SPICE "Sim.Params"="…"` can be written in `.circuit` today.
- **Power intent:** `packages/constraints/src/powertree.ts`, `powerTree(parts, nets, specs)`,
  built from `rail NET: 3.3V max=…` statements. It gives the voltage of each supply net, which
  we need to drive cut supply ports.

**KiCad IPC (`packages/kicad-ipc/src/schematic.ts`, class `KiCadSchematic`)**

| Method | Returns |
|---|---|
| `symbols()` | `SymbolInfo` (ref, libId, value, all `fields` including `Sim.*`, pins with electrical `type` and instance UUIDs, `power` flag) |
| `netlist()` / `netlistRaw()` | net to pins / item KIIDs |
| `erc()` | ERC violations |
| `export("png"/"svg")` | plotted sheet images |
| `contents()` | the sheet as text |

The protocol (`desktop/api/proto/...`) also has these, all handled in
`desktop/eeschema/api/api_handler_sch.cpp`:

- `GetSelection`, `AddToSelection`, `SaveSelectionToString` and `FocusOnItems`;
- `GetSchematicHierarchy`;
- **`RunSchematicJobExportNetlist` with `SNF_SPICE` / `SNF_SPICE_MODEL`**.

The netlist job loads `m_context->GetCurrentFileName()`, so **save before exporting**, the same
save-and-retry pattern `schematic_view` uses.

### 1.4 Existing simulation in the fork (stock KiCad, untouched by Cathode)

| Piece | Location |
|---|---|
| ngspice shared-lib simulator, Inspect → Simulator | `desktop/eeschema/sim/ngspice.cpp`, `simulator_frame*.cpp`, `sim_plot_tab.cpp` |
| Abstract simulator interface | `desktop/eeschema/sim/spice_simulator.h` (`SPICE_SIMULATOR`: `Init/LoadNetlist/Command/AllVectors/GetRealVector/GetComplexVector/...`) |
| Sim model system | `desktop/eeschema/sim/sim_model*.cpp`, `sim_library_spice.cpp`, `sim_lib_mgr.cpp` |
| Sim fields | `sim_model.h`: `Sim.Device`, `Sim.Type`, `Sim.Pins`, `Sim.Params`, `Sim.Library`, `Sim.Name`, `Sim.NodesFormat`, `Sim.Decomposition`; legacy `Spice_*` / `Sim.Enable` |
| SPICE exporter | `desktop/eeschema/netlist_exporters/netlist_exporter_spice.cpp` (`ReadSchematicAndLibraries`, `readModel`, `GenerateItemPinNetName`, `ConvertToSpiceMarkup`, `WriteDirectives`; option `OPTION_CUR_SHEET_AS_ROOT`) |
| Job path used by CLI and IPC | `desktop/eeschema/eeschema_jobs_handler.cpp` (the SPICE format uses **only** `OPTION_SIM_COMMAND`: no `.save all`, no `.probe`) |
| LTspice importer (.asc → KiCad) | `desktop/eeschema/sch_io/ltspice/` (`SCH_IO_LTSPICE_PARSER::CreateFields` maps LTspice attributes to `Sim.Device/Type/Params/Library/Name`). Also reachable via `kicad-cli sch import`. |

How the SPICE exporter behaves:

- It flattens the hierarchy. Net names keep sheet paths (`/sheet/NET`); power nets are bare
  (`+3V3`, `GND`).
- It replaces `%(),[]<>~ ` with `_`, and leaves `GND`/`gnd` as written. ngspice treats both as
  ground, and so does TurboSpice: `GND` is a synonym for node 0 (`re/docs/spec/lexical.md`).
- It skips symbols excluded from simulation.
- R/C/L models are inferred from the reference prefix and the value.
- Anything without a model is reported and emitted as a **pinless placeholder line `REF __REF`**
  (§1.7).

The stock `Device` library has `Sim.*` fields on only about 25 of 1833 symbols. Most real parts,
including ICs imported from EasyEDA by `packages/parts`, have no model at all.

### 1.5 Hierarchy

- **`.circuit` designs:** a single sheet. Blocks and module instances are frames, and module
  parts get numbered refs (`U101`, `U201`). A *block* is therefore the natural "part of a
  circuit" unit: `Design.blocks[].refs`.
- **Hand-made hierarchical KiCad designs:** the SPICE export flattens them with unique annotated
  refs, so ref-based selection still works. Sheet paths appear in net names.

### 1.6 Licences

- **Cathode desktop:** GPLv3 (KiCad). The TS side is the user's own code.
- **TurboSpice:** proprietary (all rights reserved); its third-party device models keep their
  own terms.
- **Consequences:**
  - Talking over files and processes keeps the licences separate. This is the only allowed way
    to integrate.
  - Never link tspice *into* the KiCad fork. Shipping that build would require releasing tspice
    under the GPL.
  - **KiCad source must never be copied into turbo-spice.** Read it for behaviour only, the same
    way the clean-room rule treats LTspice. Nothing LTspice- or ADI-derived travels either way.

### 1.7 Probes (verified 2026-10-07)

**Probe 1: a real export.** I built a copy of `examples/usb-ldo` in `/tmp` with
`circuit build`, then ran `kicad-cli sch export netlist --format spice`:

```
.title KiCad schematic
R2 /CC2 GND 5.1k
J1 __J1                 <- connector: no model, pins dropped
U1 __U1                 <- AMS1117: no model, pins dropped
C1 VBUS GND 10u
D1 __D1                 <- Device:LED has no Sim fields
R10 +3V3 /T1 1Meg       <- KiCad value "1M" normalised to SPICE "Meg"
R11 /T1 GND 4.7k        <- KiCad "4k7" normalised
.end
```

**Probe 2: `tspice check` on KiCad / ngspice dialect.**

| Input | Result |
|---|---|
| `.title`, `/net` and `+3V3` node names, `GND` as ground, `.probe alli`, `.probe p(R1)` | OK |
| `.save all` | error: "not supported by LTspice". Only present in netlists from KiCad's simulator frame, not from the job export. |
| `REF __REF` placeholders | error `node-count` |
| XSPICE `A1 in out buf` | error `node-count`, because LTspice's `A` devices are different |

TurboSpice lower-cases node names in its results (`V(+3v3)`, `V(/sub/n~1)`). The tools must map
names case-insensitively, and flag KiCad nets that differ only in case.

**Implications.** The SPICE netlist alone can't drive a selection export: it loses the pins of
unmodeled parts. The bundle must also carry KiCad's connectivity (`netlist()` + `symbols()`).

---

## 2. TurboSpice surfaces that matter here

- **CLI (`crates/tspice-cli`):** `run`, `check`, `netlist`, `meas -e`, `query --stats/--op/--at`,
  `plot -o`, `convert`, `lib`, `mcp [--attach SOCK]`, `serve --socket|--tcp`. Every command
  takes `--json` and returns stable exit codes, including 4 for unsupported constructs.
- **MCP (`crates/tspice-mcp/src/backend.rs`, `tool_defs`):** 31 tools, covering:
  - design CRUD and `edit_schematic`;
  - `run_simulation` (jobs, progress), `get_raw_info`, `read_waveforms` (decimated),
    `get_signal_stats`, `evaluate_meas`, `plot_waveforms` (PNG), `get_operating_point`,
    `export_waveforms_sqlite`;
  - the reference docs.
- **`tspice serve` (`rpc.rs`):** newline-delimited JSON-RPC. Every MCP tool is a method,
  `rpc.discover` lists them, and `session.subscribe` streams events.
- **App:**
  - Tauri, single-instance. A second launch or `open` with a file queues it (`queue_opens`).
    Openable extensions are `.asc/.cir/.net/.sp/.raw/...`.
  - The bundle ships `tspice` as a sidecar (`externalBin`).
  - The app does **not** host a `serve` socket yet, so the agent can't attach to the live app.
    That is PLAN M5's "attach to the app".
- **Gaps for this integration:**
  - no KiCad/ngspice compatibility pass;
  - no subcircuit extraction;
  - no netlist-to-`.asc` schematic generation (no auto-layout);
  - no back-annotation surface.

---

## 3. Integration options

### (a) Export a circuit or selection from Cathode and open it in TurboSpice

**a1. SPICE netlist plus bundle (recommended).**

- **Cathode side:**
  1. Save, then run the IPC job `RunSchematicJobExportNetlist(SNF_SPICE)`, or `kicad-cli` when
     headless.
  2. Read `symbols()` and `netlist()`.
  3. Resolve the scope: the selection's refs, a `.circuit` block, a sheet, or the whole design.
  4. Infer ports.
  5. Write `handoff.json` (§5.1).
- **TurboSpice side (`tspice kicad import`):**
  1. Lower the ngspice-isms.
  2. Keep only the in-scope item lines.
  3. Rebuild unmodeled parts from bundle pins, using stand-ins or open stubs.
  4. Wrap the result as `.subckt DUT <ports> params: <tunables>`.
  5. Write a testbench that instantiates it with sources and loads.

- Pros:
  - KiCad does the model resolution (Sim.* fields, libraries, multi-unit merging, value
    normalisation);
  - TurboSpice does the SPICE parsing;
  - each side does what it is good at, and the result is deterministic and testable.
- Cons:
  - the user gets a netlist, not a drawn schematic;
  - the TurboSpice app opens `.cir` fine (text editor, run, plots), but there's no picture.

**a2. LTspice `.asc` export.**

- Option 1: Cathode converts KiCad geometry to `.asc`. KiCad symbols don't match TurboSpice
  primitive pin geometry, so every wire would have to be re-routed.
- Option 2: TurboSpice gains a generic "schematic from netlist" placer and router.

- Pros: an editable schematic in TurboSpice; LTspice users can open it too.
- Cons:
  - a large job (2–4 weeks);
  - layout quality risk;
  - option 1 would drag KiCad-specific geometry into the wrong repo.
- Verdict: do it later, on the TurboSpice side, as a general feature (`tspice draw
  netlist.cir -o x.asc`) that also serves plain-netlist users. Do not do it in Cathode.

**Transport for (a)**

| Transport | Pros | Cons |
|---|---|---|
| Files in `<project>/.cathode/sim/<name>/`, opened with `open -a TurboSpice testbench.cir` (single-instance focuses the running app) | Zero new IPC; works on all platforms through `openForUser`-style launching; files can be inspected and versioned | One-way; the app can't tell Cathode anything |
| A local socket to a live app session | Live updates, two-way | Needs the app to host a session (M5); the discovery file, auth secret and lifecycle all still need building |

### (b) Cathode's agent calls TurboSpice's tools

| Variant | How | Pros | Cons |
|---|---|---|---|
| b1. One-shot CLI per call (recommended first) | `execFile(tspice, ["--json", "run", tb])`, `query --stats`, `meas -e`, `plot -o` | Stateless, no lifecycle, easy to sandbox and time out, JSON already stable | Re-reads results each call (fast; files are small); no progress stream; cancellation means killing the process |
| b2. Persistent `tspice mcp --headless` child per project over stdio | A ~150-line MCP/JSON-RPC client in `packages/agent` | Jobs, progress notifications, `cancel_simulation`, cached results, all 31 tools reachable | Process lifecycle, restart on crash, one more moving part |
| b3. Proxy every MCP tool into pi automatically | Generic adapter from `rpc.discover` | No per-tool work | ~31 more tool schemas in every request (descriptions are injected server-side and the list can't vary by mode); overlaps confusingly with Cathode's own schematic tools (`open_design`, `edit_schematic` on `.asc`); weakens prompt quality |
| b4. Expose Cathode to TurboSpice instead (TurboSpice's agent drives KiCad) | — | — | Wrong direction for this TODO; Cathode's agent owns the design |

**Choice: curated `sim_*` tools** (§5.4), built on b1 first, with b2 behind the same tool
interface once runs get long.

**Tool count.** Five tools cover the loop: export, run, read/measure, plot, open. The agent edits
testbenches with its normal `write`/`edit` tools; `.cathode/` is inside the project, so this is
allowed.

### (c) Embed the tspice engine in Cathode for in-app simulation

**c1. A `TSPICE_SIMULATOR : SPICE_SIMULATOR` implementation in `desktop/eeschema/sim/`.** It
would talk to a sidecar `tspice serve` (JSON-RPC), or to a `tspice-ffi` C ABI crate, with a
Preferences switch between ngspice and TurboSpice.

- Pros: KiCad's own simulator UI, probes and tuners work unchanged.
- Cons:
  - `SIMULATOR_FRAME` is tightly bound to ngspice: interactive `Command()` strings, `@r1[i]`
    vector names, `.save`/`.probe` conventions, XSPICE `A` devices, `.control` blocks;
  - it lives in the GPL fork, which is rebased on upstream regularly (merge pain);
  - the C++ build has to ship the engine;
  - 4–8 weeks.

**c2. The agent-only engine.** This is just (b), with no KiCad UI change.

- Verdict: complement ngspice; don't replace it. Revisit c1 only if users want TurboSpice
  results inside KiCad's plot UI. The sidecar beats FFI: no `unsafe`, crash isolation, and the
  same binary as the CLI.

### (d) Back-annotation of tuned values

The DUT subcircuit exposes each tunable passive or source value as a subckt parameter named after
its ref:

```
.subckt DUT VBUS +3V3 GND params: R3=1k C2=22u
```

A testbench tunes values by instance override (`Xdut ... DUT R3=820`), `.param`, or
`.step param R3 list 470 1k 2.2k`. Back-annotation is then a mechanical diff: the effective value
of each parameter against the bundle's original value. It produces `backanno.json` (§5.2), and
there are two ways to apply it in Cathode:

1. **By the agent (default in chat):** the agent edits the `.circuit` value (`R3 = res 820 0402
   …`). That is its normal workflow, and the compiler and sync do the rest.
2. **By the user (from the TurboSpice app):** "Send values to Cathode" writes `backanno.json`.
   Cathode watches `.cathode/sim/*/backanno.json`, shows a chip ("TurboSpice proposes 2
   changes · Apply"), and applies it as one undoable KiCad commit. Changes to `Value`, or the
   `Sim.Params` key that held the value, go through `updateSymbol`. The next sync merges them
   into `.circuit` as human edits.

The rules:

- **Locked parts** (`ai.lock`) are reported, never changed.
- **Unit conversion:** TurboSpice parses with LTspice rules, where `M` means milli and `Meg`
  means mega. KiCad values use SI. The back-annotator must emit SI strings (`820`, `4.7k`,
  `1M`, `2.2u`), never `Meg` or a bare SPICE `M`. A round-trip test pins this down.

### Cross-cutting design points

**Symbol and model mapping (`Sim.*` ↔ SPICE)**

| KiCad state | Cathode bundle `status` | TurboSpice action |
|---|---|---|
| R/C/L, value inferred (no Sim fields) | `inferred` | Keep KiCad's line; parametrise the value |
| `Sim.Device` = R/C/L/D/NPN/PNP/NMOS/PMOS/NJFET/V/I/SW/TLINE with `Sim.Type`/`Sim.Params` | `modeled` | Keep KiCad's line and `.model`; parameter names are mostly SPICE-standard. Device levels are a dialect risk (§7). |
| `Sim.Device=SPICE`/`SUBCKT` plus `Sim.Library`/`Sim.Name` | `modeled` | Keep `.include` (KiCad makes the paths absolute) and the `X` line; check with `tspice check` and report dialect errors |
| XSPICE (`Sim.Device=XSPICE`, `A` lines), IBIS (`Sim.Library=*.ibs`) | `unsupported` | Replace with a stand-in if one fits, otherwise stub it and report |
| No model (`REF __REF`), e.g. connectors, ICs, LEDs | `unmodeled` | A **stand-in** chosen by symbol class, or an **open stub**, or the scope is rejected (see below) |
| Excluded from sim | `excluded` | Dropped; its nets become ports if they connect to kept parts |

**Stand-ins** are a TurboSpice-owned, MIT library of *generic behavioural models we write
ourselves*. No vendor files are shipped.

- **LED:** a diode with Vf by colour from `value` (red 1.9 V, green 2.1 V, blue/white 3.0 V).
- **Linear regulator** (`Regulator_Linear:*` and parts whose `pins` include VI/VO/GND): a
  behavioural dropout limiter. Vout comes from the value or name (`AMS1117-3.3` gives 3.3),
  dropout defaults to 1 V.
- **Op-amp:** single-pole, GBW 1 MHz, rail-limited.
- **Connector/test point:** removed. Its nets become ports.
- **Ferrite bead:** an R-L model.

Each stand-in is listed in the testbench header and in the tool result, so the agent knows what
was approximated. If a vendor model is needed, the agent (or the user) adds `Sim.*` fields
pointing at a downloaded library. The parts DB could later cache model URLs next to datasheets.

**Net naming**

- Pass KiCad's SPICE names through unchanged (`/LED_A`, `+3V3`, `GND`) and keep a
  `nets[].kicad ↔ nets[].spice` map in the bundle. KiCad already substitutes `_` for the
  characters SPICE can't take.
- Ground is any net KiCad emits as `GND`/`0` (matched on its last path component, any case),
  plus nets driven only by `power:GND*` symbols. Those map to `0`. Other ground names (`GNDA`,
  `AGND`) are flagged and tied to `0` through 0 Ω only if the user or agent agrees.
- The `sim_*` tools accept KiCad names (`VOUT`, `/LED_A`), rewrite them to SPICE vectors
  (`V(/led_a)`), and print the mapping. Names that collide when lower-cased become an export
  error with a rename hint.

**Hierarchy.** Flattening by KiCad is fine. The DUT is a single flat `.subckt`. Scopes:

- `design` (everything);
- `sheet` (via `OPTION_CUR_SHEET_AS_ROOT`, a later C++ job option, or filtered by sheet path);
- `block` (`Design.blocks[name].refs`, or module instance refs);
- `selection` (refs).

Multi-unit parts (U1A/U1B) are kept or dropped as a whole symbol: KiCad merges the units into one
item.

**Partial selection: ports from cut nets.** Let K be the kept refs.

1. A net is **internal** if all its pins are in K. It is **cut** if it has pins both in K and
   outside K. Nets entirely outside K are dropped.
2. Every cut net becomes a DUT port. Its **role** is inferred in this order, from what lies
   outside K:

| Order | Condition | Role and default drive |
|---|---|---|
| 1 | ground net | `ground`: tied to 0, not exposed as a source |
| 2 | supply rail: `rail` statement voltage, or a net name like `+3V3`/`VBUS`/`+12V`, or an outside pin of type `power_out` | `supply`: `V <net> 0 DC <V>` with a 10 mΩ series R (avoids ideal-source loops with caps). Unknown voltage is an export error asking for `ports`. |
| 3 | an outside pin of type `output`/`tri_state`/`bidirectional` | `input`: a source the agent sets. Default `DC 0 AC 1`, and the tool says so. |
| 4 | outside pins only `input`/`passive` | `output`: an optional load (default none, plus a 1 GΩ to 0 for DC convergence) |

3. **Overrides:** an explicit `ports[]` entry in `sim_export` always wins.
4. **Edge cases:** a no-connect pin (`nc`) becomes a dangling node, which TurboSpice already
   handles like LTspice. A cut net through an unmodeled in-scope part is treated as internal,
   wired through its stand-in.

---

## 4. Recommended phased plan

Estimates are for one engineer who knows both codebases ("d" means working days). Phase 0 and the
first slice are the minimum useful product.

| Phase | Deliverables | Effort |
|---|---|---|
| **P0 Compat and contracts** | TurboSpice: `kicad` netlist dialect pass. Contracts §5.1/§5.2 committed as JSON Schema under `docs/integration/schemas/`. | 3–4 d |
| **P1 First slice** (§6) | `tspice kicad import`; MCP tool `import_kicad`; Cathode `sim_export`, `sim_run`, `sim_read`, `sim_plot`; agent-spec text and a `simulation` skill | 6–8 d |
| **P2 Fidelity** | Stand-in library; supply/input/output inference with `rail` voltages; block/sheet scopes; `sim_open` (hand-off to the app); persistent `tspice mcp` child (b2) with progress and cancellation; Ask mode; generic MCP `extract_subcircuit` | 8–10 d |
| **P3 App experience** | TurboSpice app reads `*.tspice-link.json` ("From Cathode: usb-ldo · block ldo", re-export button); app-hosted session socket plus discovery file (PLAN M5) so the agent's runs appear live; *optional* `tspice draw` (netlist → `.asc` auto-layout) | 5 d (+10–15 d for `draw`) |
| **P4 Back-annotation** | `tspice kicad backanno` plus MCP `get_backannotation`; app "Send values to Cathode"; Cathode watcher, chip and one-commit apply; SI/SPICE unit round-trip tests | 5–6 d |
| **P5 (optional) Engine in KiCad's simulator** | `TSPICE_SIMULATOR` sidecar adapter, preference switch | 20–40 d; decide after P4 |

### P0 details: the `kicad` dialect pass (TurboSpice, `tspice-netlist`, additive)

**Detection.** The first line is `.title KiCad schematic`, or the caller passes `--dialect kicad`
(CLI) or `dialect: "kicad"` (MCP), or it comes from `import_kicad`.

**Lowering**

| Input | Action |
|---|---|
| `.save all` | drop, with an info diagnostic. The default saves everything. |
| `.probe alli`, `.probe p(X)` | drop, with an info diagnostic (already accepted) |
| `.control … .endc` | skip the block, with a warning |
| `REF __REF` | structured diagnostic, code `unmodeled-part`, data `{ref}`, exit 4 when not imported through a bundle |
| XSPICE `A` lines whose model is a known XSPICE code model (`adc_buffer`, `d_*`, …) | code `unsupported-xspice`, exit 4 |

**Tests:**

- unit tests in `tspice-netlist` with **our own** KiCad exports, made with `circuit build` and
  `kicad-cli` from circuits we write;
- one `conformance/` case comparing `tspice run` of a lowered KiCad RC/LDO testbench with the
  LTspice oracle on the equivalent `.cir`.

### Risks

| Risk | Impact | Mitigation |
|---|---|---|
| **Model coverage.** Most real parts have no SPICE model. | Exports full of stubs; users disappointed | Stand-ins, clear `unmodeled` reporting, encourage block-level scopes (analog sub-blocks); later, vendor model lookup in `packages/parts` |
| **Dialect drift.** ngspice models (`level=` numbering, `.model` params, B-source functions, `if()`/ternaries) differ from LTspice's. | Wrong results that look plausible | `tspice check` on import; a list of known differences in `re/docs/spec/answers.md`-style notes (from oracle and black-box behaviour, not code); flag non-LTspice levels |
| **Value units.** LTspice `M` is milli; KiCad `M` is mega. | Values off by 10⁹ when written back | KiCad already normalises to `Meg` on export (verified); back-annotation emits SI; round-trip tests |
| **Case folding of node names.** | Collisions, wrong probes | Fail on collision, map names in tools |
| **Stale exports.** The schematic changes after export. | Agent analyses an old circuit | `handoff.json` stores the `sync-base` hash and per-part values; `sim_run` warns when the design moved on, and `sim_export` regenerates the DUT without touching the testbench |
| **Netlist job reads from disk.** | Unsaved KiCad edits missing | Save first; `circuit_check` already syncs before agent turns |
| **Licence leakage.** | GPL code in the MIT repo | Contracts are formats only; no KiCad code is copied into turbo-spice. Stand-ins are written from first principles. |
| **Prompt bloat and caching.** | Agent quality and cost | Five curated tools, descriptions in agent-spec, a `simulation` skill for the long guidance |
| **Binary discovery and versioning.** | Tools broken on user machines | Resolution order: `CATHODE_TSPICE` → `~/.cathode/config.json` `tspice` → `/Applications/TurboSpice.app/Contents/MacOS/tspice` (Windows/Linux equivalents) → `PATH`. Check with `tspice kicad formats --json`. |
| **Long runs block the agent.** | Timeouts | `timeout_s` (default 120) in `sim_run`; b2 adds progress and cancellation |

---

## 5. API contracts

All JSON uses `snake_case`. Formats carry a major version; readers reject unknown majors and
ignore unknown fields.

### 5.1 Hand-off bundle `tspice.kicad-handoff/1` (Cathode → TurboSpice)

Written to `<project>/.cathode/sim/<name>/handoff.json`.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://turbospice.dev/schemas/kicad-handoff-1.json",
  "type": "object",
  "required": ["format", "id", "source", "spice", "parts", "nets", "ports"],
  "properties": {
    "format": { "const": "tspice.kicad-handoff/1" },
    "id": { "type": "string", "description": "Random id; echoed in the testbench and in backanno.json." },
    "source": {
      "type": "object",
      "required": ["tool", "project", "scope"],
      "properties": {
        "tool": { "enum": ["cathode", "kicad"] },
        "tool_version": { "type": "string" },
        "project": { "type": "string", "description": "Absolute project directory." },
        "schematic": { "type": "string" },
        "variant": { "type": "string" },
        "scope": { "enum": ["design", "sheet", "block", "selection"] },
        "scope_label": { "type": "string", "description": "e.g. 'block ldo' or 'R3, C2, U1'." },
        "design_hash": { "type": "string", "description": "Hash of .cathode/sync-base.json at export." },
        "created": { "type": "string", "format": "date-time" }
      }
    },
    "spice": {
      "type": "object",
      "required": ["dialect"],
      "properties": {
        "dialect": { "const": "kicad-ngspice" },
        "path": { "type": "string", "description": "KiCad's SPICE export of the whole design (job export, OPTION_SIM_COMMAND)." },
        "text": { "type": "string", "description": "Inline alternative to path." }
      },
      "oneOf": [{ "required": ["path"] }, { "required": ["text"] }]
    },
    "parts": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["ref", "in_scope", "status", "pins"],
        "properties": {
          "ref": { "type": "string" },
          "uuid": { "type": "string", "description": "KiCad symbol KIID." },
          "lib_id": { "type": "string" },
          "value": { "type": "string", "description": "KiCad Value field as shown (SI notation)." },
          "in_scope": { "type": "boolean" },
          "status": { "enum": ["inferred", "modeled", "unmodeled", "unsupported", "excluded"] },
          "locked": { "type": "boolean", "description": "Locked for AI in Cathode." },
          "sim": {
            "type": "object",
            "description": "Raw Sim.* field text, unparsed.",
            "properties": {
              "device": { "type": "string" }, "type": { "type": "string" }, "pins": { "type": "string" },
              "params": { "type": "string" }, "library": { "type": "string" }, "name": { "type": "string" }
            }
          },
          "pins": {
            "type": "array",
            "items": {
              "type": "object",
              "required": ["number", "net"],
              "properties": {
                "number": { "type": "string" }, "name": { "type": "string" },
                "type": { "type": "string", "description": "KiCad electrical type: input, output, bidirectional, tri_state, passive, power_in, power_out, open_collector, open_emitter, no_connect, unspecified, free." },
                "net": { "type": ["string", "null"], "description": "SPICE net name; null for no-connect." }
              }
            }
          },
          "tunable": { "type": "string", "description": "Where the value lives, if it may be back-annotated: 'Value' or 'Sim.Params:<key>'." },
          "standin": { "type": "string", "description": "Requested stand-in id (e.g. 'led', 'ldo', 'opamp'); TurboSpice picks one if absent." }
        }
      }
    },
    "nets": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["kicad", "spice", "kind"],
        "properties": {
          "kicad": { "type": "string" },
          "spice": { "type": "string" },
          "kind": { "enum": ["ground", "power", "signal"] },
          "cut": { "type": "boolean" },
          "rail": { "type": "object", "properties": { "voltage": { "type": "number" }, "max_current": { "type": "number" } } }
        }
      }
    },
    "ports": {
      "type": "array",
      "description": "One per cut net (ground included), in DUT pin order.",
      "items": {
        "type": "object",
        "required": ["net", "role"],
        "properties": {
          "net": { "type": "string", "description": "SPICE net name." },
          "role": { "enum": ["ground", "supply", "input", "output", "bidir"] },
          "why": { "type": "string", "description": "Inference rationale, shown to the agent." },
          "drive": { "type": "string", "description": "Source spec for supply/input, e.g. 'DC 3.3', 'PULSE(0 3.3 0 1n 1n 5u 10u)', 'DC 0 AC 1'." },
          "series_r": { "type": "string", "description": "Source resistance (default '10m' for supply)." },
          "load": { "type": "string", "description": "Load for outputs, e.g. 'R=10k', 'C=10p', 'R=100 C=1u'." }
        }
      }
    },
    "analyses": { "type": "array", "items": { "type": "string" }, "description": "e.g. ['.tran 1m'], ['.ac dec 50 10 10meg']." },
    "directives": { "type": "array", "items": { "type": "string" }, "description": "Extra lines for the testbench (.param, .step, .meas, .options)." },
    "probes": { "type": "array", "items": { "type": "string" }, "description": "Signals of interest, SPICE names." }
  }
}
```

### 5.2 Back-annotation `tspice.backanno/1` (TurboSpice → Cathode)

Written to `<project>/.cathode/sim/<name>/backanno.json`, and returned by `get_backannotation`.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://turbospice.dev/schemas/backanno-1.json",
  "type": "object",
  "required": ["format", "handoff_id", "changes"],
  "properties": {
    "format": { "const": "tspice.backanno/1" },
    "handoff_id": { "type": "string" },
    "testbench": { "type": "string", "description": "Absolute path of the testbench the values come from." },
    "created": { "type": "string", "format": "date-time" },
    "changes": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["ref", "field", "from", "to"],
        "properties": {
          "ref": { "type": "string" },
          "uuid": { "type": "string" },
          "field": { "type": "string", "description": "'Value' or 'Sim.Params:<key>' (from parts[].tunable)." },
          "from": { "type": "string", "description": "Original KiCad text (SI)." },
          "to": { "type": "string", "description": "New KiCad text (SI notation; never 'Meg')." },
          "to_si": { "type": "number", "description": "Numeric value, for checking." },
          "note": { "type": "string", "description": "e.g. 'chosen from .step R3 list 470 1k 2.2k by .meas vripple'." }
        }
      }
    },
    "skipped": {
      "type": "array",
      "items": { "type": "object", "properties": { "ref": { "type": "string" }, "reason": { "type": "string" } } }
    }
  }
}
```

### 5.3 TurboSpice side: CLI and MCP additions

**Generated files**, written next to `-o` (the default directory is the bundle's):

| File | Owner | Contents |
|---|---|---|
| `dut.sub` | TurboSpice, regenerated on every import | `.subckt DUT <ports…> params: <tunables…>`, kept item lines, stand-ins, includes, models |
| `testbench.cir` | Created once, then owned by the user and agent | `.include dut.sub`, `Xdut … DUT`, port sources and loads, analyses, directives. Header comment `* tspice-handoff <id>`. On re-import with changed ports it is left alone, and a diagnostic suggests `--refresh-testbench`. |
| `testbench.tspice-link.json` | TurboSpice | `{handoff, dut, parts: {spice_name → {ref, uuid, tunable, original}}, nets: {spice → kicad}}` |

**CLI**

```
tspice kicad formats [--json]
    -> {"handoff": ["tspice.kicad-handoff/1"], "backanno": ["tspice.backanno/1"], "version": "x.y.z"}

tspice kicad import BUNDLE.json [-o DIR] [--no-standins] [--refresh-testbench] [--json]
    -> {"ok", "dut", "testbench", "link", "ports": [...], "standins": [{ref, standin, note}],
        "stubbed": [{ref, reason}], "tunables": [{param, ref, original}], "diagnostics": [...]}
    exit 0 ok; 1 circuit errors; 4 unsupported constructs left (listed); 3 missing files

tspice kicad backanno TESTBENCH.cir [--write] [--json]
    -> tspice.backanno/1 (written to backanno.json beside the testbench with --write)

tspice check|run FILE --dialect kicad      # P0 lowering on a raw KiCad export
tspice extract NETLIST --keep R1,C2,XU1 --port NET=ROLE[:DRIVE] ... -o OUT.sub     # P2, generic
```

**MCP tools** (in `tool_defs`; `serve` exposes them automatically)

```json
[
  {
    "name": "import_kicad",
    "description": "Builds a simulation from a KiCad/Cathode hand-off bundle (tspice.kicad-handoff/1): writes dut.sub (the in-scope circuit as a subcircuit whose ports are the cut nets and whose tunable values are parameters named after their references), a testbench.cir that drives the ports (created once; never overwritten unless refresh_testbench), and a link file. Unmodeled parts get generic stand-ins or stubs, all listed in the result. Opens the testbench as the active design.",
    "annotations": { "title": "Import from KiCad", "readOnlyHint": false, "destructiveHint": false },
    "inputSchema": {
      "type": "object",
      "properties": {
        "bundle_path": { "type": "string", "description": "Absolute path of handoff.json." },
        "out_dir": { "type": "string", "description": "Directory for dut.sub/testbench.cir (default: the bundle's)." },
        "standins": { "type": "boolean", "description": "Use generic stand-ins for unmodeled parts (default true)." },
        "refresh_testbench": { "type": "boolean", "description": "Regenerate testbench.cir even if it exists (default false)." }
      },
      "required": ["bundle_path"]
    }
  },
  {
    "name": "get_backannotation",
    "description": "Compares a KiCad-derived testbench's effective DUT parameter values (instance overrides and .param) with the values in its hand-off bundle and returns the changes as tspice.backanno/1, in KiCad SI notation. With write=true also writes backanno.json beside the testbench for Cathode to pick up.",
    "annotations": { "title": "Back-annotation", "readOnlyHint": false, "destructiveHint": false },
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string", "description": "Testbench path, or '#<id>'. Defaults to the active design." },
        "write": { "type": "boolean" }
      }
    }
  },
  {
    "name": "extract_subcircuit",
    "description": "P2. Cuts any netlist down to the named instances, turning nets that cross the cut into subcircuit ports with the given roles.",
    "annotations": { "title": "Extract a subcircuit", "readOnlyHint": false, "destructiveHint": false },
    "inputSchema": {
      "type": "object",
      "properties": {
        "path": { "type": "string" },
        "keep": { "type": "array", "items": { "type": "string" } },
        "ports": { "type": "array", "items": { "type": "object", "properties": { "net": { "type": "string" }, "role": { "enum": ["ground", "supply", "input", "output", "bidir"] }, "drive": { "type": "string" } }, "required": ["net", "role"] } },
        "out_path": { "type": "string" }
      },
      "required": ["path", "keep", "out_path"]
    }
  }
]
```

`open_design`, `run_simulation`, `get_netlist` and `get_diagnostics` gain an optional
`"dialect": {"enum": ["ltspice", "kicad"]}`. This is additive.

**Contracts in `circuit.rs` / `dataset.rs`.** None are needed for P0 and P1. Diagnostics get new
codes (`unmodeled-part`, `unsupported-xspice`, `kicad-lowered`), which is additive.

### 5.4 Cathode side: agent tools (`packages/agent/src/sim-tools.ts`, `registerSimTools(pi, link)`)

All five tools are added to `KICAD_TOOLS` and to `READ_ONLY`: they only write under
`.cathode/sim/`, never the design. Each gets a `TOOL_TEXT` entry. A `simulation` skill in
`packages/agent-spec/skills/` covers the workflow:

1. Choose the scope.
2. Check the ports and stand-ins.
3. Write analyses and `.meas`.
4. Read statistics before plots.
5. Tune with `.step param`.
6. Apply values via `.circuit`.

The TypeBox shapes:

```ts
sim_export: {
  scope: Optional(Union([Literal("selection"), Literal("block"), Literal("design")])), // default: selection if any, else design
  block: Optional(String()),                 // for scope "block"
  refs: Optional(Array(String())),           // explicit refs, overrides the selection
  name: Optional(String()),                  // folder under .cathode/sim/ (default derived from the scope)
  ports: Optional(Array(Object({ net: String(), role: Union([...]), drive: Optional(String()), load: Optional(String()) }))),
  analysis: Optional(String()),              // e.g. ".tran 2m", ".ac dec 50 10 1meg"
  directives: Optional(Array(String())),
}
// -> text: testbench path, the DUT port table (net, role, drive, why), stand-ins and stubs,
//    the KiCad->SPICE net map, diagnostics. Implementation: link.sch.save(); job export
//    (SNF_SPICE) to .cathode/sim/<name>/kicad.cir; symbols(); netlist(); powerTree for rails;
//    write handoff.json; execFile(tspice, ["--json","kicad","import",bundle]).

sim_run: { path: String(), analysis: Optional(String()), directives: Optional(Array(String())), timeout_s: Optional(Number()) }
// -> status, analysis, steps, points, timing, .meas values, warnings/errors (tspice --json run).
//    With directives: runs a derived copy (<name>.run.cir) so Ask mode never edits the testbench.

sim_read: { path: String(), signals: Optional(Array(String())), meas: Optional(Array(String())),
            at: Optional(Number()), x_min: Optional(Number()), x_max: Optional(Number()), op: Optional(Boolean()) }
// -> per signal and step: min/max/avg/rms/pp/rise/overshoot/settling (query --stats --json);
//    .meas results (meas -e); value at x; operating point. Signal names are KiCad net names or
//    SPICE vectors, mapped and echoed.

sim_plot: { path: String(), signals: Array(String()), x_min: Optional(Number()), x_max: Optional(Number()), title: Optional(String()) }
// -> image content (tspice plot -o <tmp>.png).

sim_open: { path: String() }   // P2: open the testbench in the TurboSpice app for the user
```

The user-facing entry points need no new C++:

- the composer's selection chips already reach the agent ("simulate the selected parts"); and
- a later "Simulate in TurboSpice" button in `apps/web` runs `sim_export` then `sim_open` with no
  agent turn.

A KiCad menu action (`sch_actions.cpp`, next to "Lock for AI") is optional polish.

---

## 6. Minimal first slice (build next)

**Goal.** In Cathode chat, the user selects R3, C2 and U1 (or names a block) and asks "how much
ripple on +3V3 at 100 mA?". The agent then:

1. calls `sim_export`;
2. sees the ports (`VBUS` supply 5 V, `+3V3` output, `GND`) and that U1 became the `ldo`
   stand-in;
3. adds a load and `.tran`;
4. calls `sim_run`, then `sim_read` with `.meas`, then `sim_plot`; and
5. answers with numbers and a plot.

**TurboSpice (about 4 days)**

1. The `kicad` dialect lowering of §P0 in `tspice-netlist`, with unit tests from our own KiCad
   exports.
2. `tspice kicad formats` and `tspice kicad import`:
   - bundle parsing (serde structs mirroring §5.1, kept in `tspice-session`);
   - item filtering by in-scope ref (instance name equals the ref, or the ref with one device
     prefix letter, e.g. `XU1`);
   - port and ground handling;
   - the DUT `.subckt` with value parameters for simple R/C/L lines;
   - testbench creation and the link file.

   **Stand-ins in this slice:** only `led`, `ldo` and `remove` (connectors and test points).
   Everything else is an open stub, reported in the result.
3. MCP `import_kicad` (thin over 2). Tests: the round trip bundle → `run`, and an `.op` check on
   the LDO and LED example.

**Cathode (about 3–4 days; npm workspace)**

1. `packages/agent/src/sim-tools.ts`:
   - binary discovery;
   - `sim_export`, built on the existing `KiCadSchematic` methods plus one new
     `exportNetlist(format, outPath)` wrapper over `RunSchematicJobExportNetlist`, and
     `powerTree` for rail voltages;
   - port inference rules 1–4;
   - `sim_run`, `sim_read` and `sim_plot` over the CLI.
2. Registration in `tools.ts`; `KICAD_TOOLS` in `session.ts`; `READ_ONLY` in `modes.ts`;
   `TOOL_TEXT` entries; a short `simulation` skill.
3. Tests:
   - vitest for port inference (pure function over `SymbolInfo[]` plus `NetInfo[]`);
   - a script `packages/agent/scripts/sim-e2e.ts` that builds `examples/usb-ldo` headless,
     exports block `ldo`, runs, and asserts V(+3V3) ≈ 3.3 V.

**Out of scope for the slice:** the app hand-off (`sim_open`), back-annotation, the persistent
MCP child, `.asc` generation, XSPICE/IBIS, and multi-sheet scope.

**Done when:** `cargo test --workspace` passes in turbo-spice; `npm test` and `npm run typecheck`
pass in cathode; and the e2e script prints the ripple `.meas` for the usb-ldo `ldo` block.
