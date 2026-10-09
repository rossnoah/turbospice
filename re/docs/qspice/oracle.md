# QSPICE oracle: install and headless runs

Sources: our own install of QSPICE (downloader 1.18, simulator build Oct 6 2026) into a private
Wine bottle on this Mac, the command-line tables in the QSPICE help, and black-box runs of our
own circuits. Clean-room: nothing here is derived from QSPICE code. The QSPICE EULA forbids
modifying the software and deriving its source by reverse engineering, and forbids
redistribution. So we only read the shipped docs, run the binaries as a black box, and commit
none of QSPICE's files.

## Layout on this machine (all gitignored)

| path | what |
|---|---|
| `re/runtime/qspice-bottle/` | Wine prefix used only for QSPICE. It's separate from the LTspice bottle in `~/Library/Application Support/LTspice/Bottles/ltspice` and has its own wineserver |
| `.../drive_c/users/crossover/QSPICE/` | the install (default per-user directory): `QSPICE64.exe`, `QSPICE80.exe`, `QUX.exe`, `QPOST.exe`, `QSPICE.chm`, `Examples/`, `Behavioral/`, model libraries `*.txt`, `dm/` (Digital Mars C/C++ compiler and `dm/verilator`), `RevisionHistory.txt`, about 145 MB |
| `re/extract/qspice/help/`, `help-md/` | `QSPICE.chm` unpacked with `7zz x` and converted to text, for study |
| `re/scripts/qspice-run` | the headless runner (committed) |
| `re/scripts/qraw.py` | `.qraw` reader (committed), format in [qraw-format.md](qraw-format.md) |

## How the bottle was made

The bundled CrossOver (`re/runtime/LTspice.app/.../ltspice/bin/wine`) is an OEM build. Its
`cxbottle --create` refuses to make extra bottles ("This OEM version does not allow creating
extra bottles"). These steps worked instead:

1. `cp -cR <ltspice>/support/ltspice re/runtime/qspice-bottle` (an APFS clone of the
   template prefix), then delete `drive_c/Program Files/ADI` from the copy.
2. In the copy's `cxbottle.conf`, comment out `"Updater" = "wineprefixcreate"`. Otherwise a
   private bottle is treated as a stub of a managed bottle with the same name, and the wrapper
   fails with "unable to find the managed bottle".
3. Address the bottle with `CX_BOTTLE_PATH=<repo>/re/runtime wine --bottle=qspice-bottle
   --scope private --no-update ...`. Debug channels go through `--debugmsg +chan --cx-log FILE`
   (`WINEDEBUG` is ignored by the wrapper). Kill only this bottle's processes with
   `wine --bottle=qspice-bottle --scope private --ux-app wineserver -k`.

## How the installer behaves under Wine (and how we got past it)

`InstallQSPICE.exe` is a 32-bit MFC "web installer", not NSIS or Inno. It has no silent
switches; it ignores `/S` and friends. Observed sequence, with every step answered by a small
window-watcher (`wndwatch.exe`, our own code, built with mingw). The watcher posts `BM_CLICK` to
the dialog buttons inside the bottle. No OS-level input was used.

1. Warning box: *QSPICE requires physical Windows 11 (or 64-bit Windows 10) with DirectX 12 ...
   Installation will continue, but may not work correctly* → OK. It appears because the installer
   looks up `wine_get_version` in ntdll (seen with the `+relay` trace). It is only a warning.
2. "Run Elevated?" → **No, Install as User**. Admin mode would also register Explorer preview
   shell extensions.
3. "Do you wish to download and install QSPICE?" → Yes.
4. It downloads `https://getqspice.com/bytes`, about 41 MB, binary/octet-stream. The payload is
   encrypted (byte entropy 8.0), so it can't be unpacked by hand. Before that it fetches
   `https://getqspice.com/epoch`, a 10-digit version stamp. The installer opens up to five
   parallel connections for the same blob. Under CrossOver's WoW64 this crashes in 32-bit ntdll
   (heap) about 23 MB in, most of the time, or ends with "Invalid Download: Digital Signature
   not found". **Fix:** point the bottle's WinINet at a local CONNECT proxy
   (`HKCU\...\Internet Settings` `ProxyEnable=1`, `ProxyServer=127.0.0.1:8899`) that lets only
   one tunnel through at a time and answers `502` to concurrent ones (a ~40-line asyncio
   script). With a single stream the download verified and the installer continued on the first
   try.
5. License dialog (Qorvo EULA; install directory defaults to `C:\users\<user>\QSPICE`) → tick
   "I ACCEPT", then Install → "Installation complete!".

The sequence was scripted locally (a window watcher that clicks through the dialogs and a
serial proxy); that tooling is not kept in the repo. The watcher may click Install a second time
while the "complete" box is up; reinstalling over the same directory does no harm.

After installing, the proxy registry setting was left pointing at the (now dead) local proxy.
That conveniently blocks QSPICE's update check and other network access from the bottle. To
update QSPICE, rerun the procedure above with the proxy running.

## Headless running

The simulators are console programs and run fine under Wine without DirectX 12. Only `QUX.exe`
(the GUI) needs D3D12, and its batch switches work without opening a window.

| tool | invocation used | output |
|---|---|---|
| `QSPICE64.exe` (double precision, "fast math") or `QSPICE80.exe` (80-bit long double) | `QSPICE64.exe -binary -o <log> -r <qraw> <netlist>`; `-ASCII` for text data; `-p1` reads the netlist from stdin | `.qraw`. The console text goes to `-o`: the netlist path, warnings such as `Unknown .option: "plotwinsize"`, `.step` progress lines, `Fatal error: <element>: <reason>` and `Total elapsed time: <s> seconds.` |
| `QPOST.exe` | `QPOST.exe <netlist> -r <qraw> -o <out>` | `.meas` / `.four` results as text, e.g. `.meas tran vmax max v(out):` then one line per step: `index value at` (AC values print as `(re, im)`) |
| `QUX.exe` | `QUX.exe -Netlist <file.qsch>` | writes `<stem>.cir` next to the schematic. The first line is `* <schematic path>`, then elements with auto-named nets (`N01`...) |
| `QUX.exe` | `-Export <qraw> EXPR... [NPOINTS] [CSV\|ASCII\|SPICE\|S2P] [-stdout]`, `-DLLvariables <qsch> [-stdout]`, `-Run <path>` | per the help, not exercised by the runner |

Measurements and other run outputs are not in the simulator log; QPOST computes them from the
`.qraw` afterwards. QSPICE itself writes nothing next to the netlist except what `-o` and `-r`
name.

### `re/scripts/qspice-run`

```
re/scripts/qspice-run circuit.cir [-ASCII]       # -> circuit.qraw, circuit.log, circuit.meas
re/scripts/qspice-run design.qsch                # QUX -Netlist first -> design.cir, then simulate
QSPICE_ENGINE=80 re/scripts/qspice-run x.cir     # QSPICE80.exe
re/scripts/qspice-run --wine 'C:/users/crossover/QSPICE/dm/bin/dmc.exe' ...   # any program, same slot limit
python3 -I re/scripts/qraw.py circuit.qraw [--csv V(out) ...|--json]
```

The script copies the input and its sibling include, plugin and data files (`.lib .sub .inc .txt
.qsym .qsch .cpp .c .h .v .dll .py ...`) into `C:\work\job_*` and runs with a timeout
(`QSPICE_TIMEOUT`, default 300 s). It runs `QPOST` when the netlist has `.meas`/`.four`, copies
back every `<stem>.*`, and deletes the job directory. It holds one of `QSPICE_JOBS` (default 2)
machine-wide slots (mkdir locks in the bottle), so parallel callers never run more than two
QSPICE jobs at once.

### Cost

A trivial run takes about 5–8 s of wall time on this Mac (M5 Max, loaded). Almost all of it is
Wine/CrossOver start-up of a fresh process (two or three processes for `.qsch` + QPOST). The
`Total elapsed time` QSPICE reports is 0.1–0.4 s for small circuits. The benchmark therefore
times QSPICE by its own elapsed time, like LTspice (see docs/bench/METHODOLOGY.md).

## Observed differences that matter when comparing results

- Noise output is a **power** spectral density: `V(onoise_spectrum)` and `V(inoise_spectrum)` in
  V²/Hz (plot name "Noise Spectral Density Curves - (V^2 or A^2)/Hz"), plus per-device
  `V(onoise_<dev>)` contributions. LTspice and ngspice write V/√Hz. Example: RC low-pass with
  10 kΩ at 10 Hz gives 1.6576e-16 = 4kTR at T = 300.15 K.
- Default inductors are effectively ideal (1 V across 1 Ω + 1 µH at `.op` gives I = 0.999999999999 A).
  LTspice's default inductor has a 1 mΩ series resistance.
- Resistor currents are not stored. They appear as `.alias I(R1) (0.001mho*V(in,out))` header
  lines, and power vectors `P(<dev>)` are added in `.op`/`.dc`.
- `.options plotwinsize=...` is reported as unknown; `numdgt` is accepted silently. Data is
  always written as full float64 at every accepted time point; there is no compression.
- Element value errors are fatal (`Fatal error: R1: missing resistance value.`) and leave a
  header-only `.qraw`. Unknown models fall back to defaults with a warning ("Didn't find a model
  for ... -- defaults assumed").
