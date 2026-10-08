# Starter model library: provenance

TurboSpice ships a small clean-room library of discrete semiconductor models so the
component pickers and the simulator work without an LTspice installation.

- **What ships:** `library/cmp/standard.dio`, `standard.bjt`, `standard.mos` and
  `standard.jft`. They are SPICE `.model` text, plus the catalog parameters the pickers show
  (`mfg`, `type`, `Vpk`, `Iave`, `Vceo`, `Icrating`, `Vds`, `Ron`, `Qg`). The file names
  follow the netlister's convention: it adds `.lib <library>/cmp/standard.dio` (and the
  others) when a schematic uses D, Q, J or M devices. That is how a part picked by name, such
  as `2N3904`, finds its model.
- **When it's used:** only when no LTspice library is configured. With an LTspice library,
  its own `cmp/` folder takes over, for both the pickers and the netlist.
- **How it was made:** `library/tools/fit_models.py` fits each model from the datasheet figures
  in `datasheet_figures.json`, using first-order textbook relations (below). Nothing is copied
  from vendor SPICE models or from LTspice's component database. These are approximations
  for getting started. For accurate results, use the manufacturer's model.

## Fitting method

| Device | Datasheet figures used | Parameters |
|---|---|---|
| Diode | Forward voltage at three currents, total capacitance, reverse recovery time, VRRM (or Vz, Izt and Zzt for zeners), average current | N and Is from the two low-current points (`I = Is·exp(V/(N·Vt))`), Rs from the high-current point, Cjo = Ct, Tt = trr / ln 2, BV = 1.1·VRRM (zeners: BV = Vz, IBV = Izt, NBV from Zzt) |
| BJT | Typical hFE, VBE(on) at a collector current, fT, Cobo, Cibo, Early voltage (from hoe or output curves), VCE(sat), storage time, VCEO, Ic | Is from VBE(on), Bf = 1.1·hFE, Cjc and Cje referred to zero bias, Tf from fT minus the junction-charging term, Rc from VCE(sat), Tr = ts |
| MOSFET (VDMOS) | Rds(on) at VGS, VGS(th), gfs at ID, Ciss, Coss, Crss, Qg, body-diode VSD | Kp = gfs²/(2·ID), Rd + Rs = Rds(on) − 1/(Kp·(VGS − Vth)), Cgs = Ciss − Crss, Cgdmax = 4·Crss, Cgdmin = Crss/2, body diode from Coss and VSD |
| JFET | VGS(off), IDSS, Ciss, Crss | Vto = VGS(off), Beta = IDSS/Vto², Cgs = Ciss − Crss, Cgd from Crss referred to zero bias |

## Sources

Every part's figures come from the manufacturer's public datasheet, named by vendor and part
number below. "Generic" LEDs use figures typical of 5 mm indicator LEDs, taken from several
vendors' datasheets.

### Diodes (`standard.dio`, 23 parts)

| Part | Datasheet |
|---|---|
| 1N4148, 1N914 | onsemi 1N914/1N4148 small-signal diode datasheet |
| BAV99 | Nexperia BAV99 high-speed switching diode datasheet |
| 1N4001, 1N4004, 1N4007 | Diodes Incorporated 1N4001–1N4007 rectifier datasheet |
| 1N5408 | Diodes Incorporated 1N5400–1N5408 rectifier datasheet |
| UF4007 | Vishay UF4001–UF4007 ultrafast rectifier datasheet |
| MUR160 | onsemi MUR160 ultrafast rectifier datasheet |
| 1N5817, 1N5819 | Diodes Incorporated 1N5817–1N5819 Schottky datasheet |
| 1N5822 | Diodes Incorporated 1N5820–1N5822 Schottky datasheet |
| SS14 | Vishay SS12–SS16 Schottky datasheet |
| BAT54 | Nexperia BAT54 Schottky datasheet |
| BAT85 | Vishay BAT85 Schottky datasheet |
| 1N5711 | Vishay 1N5711 small-signal Schottky datasheet |
| 1N4733A, 1N4742A | Vishay 1N4728A–1N4764A zener datasheet |
| BZX84C3V3, BZX84C5V1 | Nexperia BZX84 series zener datasheet |
| LED_Red, LED_Green, LED_Blue | Typical 5 mm indicator LED datasheets (multiple vendors) |

### Bipolar transistors (`standard.bjt`, 14 NPN and 10 PNP)

| Part | Datasheet |
|---|---|
| 2N3904 / 2N3906 | onsemi 2N3904 and 2N3906 datasheets |
| 2N2222A, PN2222A / 2N2907A | onsemi P2N2222A/PN2222A and 2N2907A datasheets |
| 2N4401 / 2N4403 | onsemi 2N4401 and 2N4403 datasheets |
| BC546B, BC547B / BC557B | onsemi BC546–BC548 and BC556–BC558 datasheets |
| BC337-25 / BC327-25 | onsemi BC337 and BC327 datasheets |
| BC817-25 / BC807-25 | Nexperia BC817 and BC807 datasheets |
| 2N5551 / 2N5401 | onsemi 2N5551 and 2N5401 datasheets |
| MPSA06 | onsemi MPSA05/MPSA06 datasheet |
| MPSA42 / MPSA92 | onsemi MPSA42 and MPSA92 datasheets |
| BD139 / BD140 | STMicroelectronics BD135–BD140 datasheet |
| TIP31C / TIP32C | onsemi TIP31 and TIP32 series datasheets |
| 2N3055 | onsemi 2N3055 datasheet |

### MOSFETs (`standard.mos`, 10 N-channel and 3 P-channel)

| Part | Datasheet |
|---|---|
| 2N7000, 2N7002, BS170 | onsemi 2N7000/2N7002 and BS170 datasheets |
| BSS138, BSS84 | onsemi BSS138 and BSS84 datasheets |
| AO3400 | Alpha & Omega Semiconductor AO3400 datasheet |
| IRF530N, IRF540N, IRLZ44N, IRF3205 | Infineon (International Rectifier) HEXFET datasheets |
| IRF9540N, IRF4905 | Infineon (International Rectifier) P-channel HEXFET datasheets |
| FQP30N06L | onsemi FQP30N06L datasheet |

### JFETs (`standard.jft`, 7 N-channel and 3 P-channel)

| Part | Datasheet |
|---|---|
| J310, J113, J175 | onsemi J309–J310, J111–J113 and J174–J177 datasheets |
| 2N5457, 2N5484, 2N5460 | onsemi 2N5457, 2N5484 and 2N5460 datasheets |
| MPF102 | onsemi MPF102 datasheet |
| 2N4416, J270 | Vishay Siliconix 2N4416 and J270 datasheets |
| BF245A | NXP BF245 series datasheet |

## Regenerating

```
python3 library/tools/fit_models.py
```

Edit the figures in `datasheet_figures.json` (and add a row here for any new part), then
rerun the tool. The app's tests check that each picker lists at least 10 starter parts and
that a 2N3904 circuit simulates.

## Ideal op amp (`library/sub/opamp.sub`)

- **What ships:** one subcircuit, `opamp` (pins `invin noninvin out`, parameters `Aol` and
  `GBW`), matching the bundled `OpAmps/opamp` symbol.
- **When it's used:** `library/sub` is searched by `.lib` after an LTspice library, so
  `.lib opamp.sub` finds it when no LTspice library is configured. If a netlist calls a
  subcircuit that isn't defined and `library/sub/<name>.sub` exists, the session includes it
  and adds a note to the run's diagnostics, so the op amp works without any `.lib` line.
- **How it was made:** written from the textbook single-pole model: a transconductance `Aol`
  into 1 Ω with a capacitor `Aol/(2π·GBW)` (dominant pole at `GBW/Aol`), buffered by a
  unity-gain VCVS. Nothing is copied from LTspice's library.
