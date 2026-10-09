#!/usr/bin/env python3
"""Generate turbo-spice's IC macromodels (op amps, comparators) and IC symbols.

Everything here is our own clean-room work: the models are generic behavioural
macromodels whose parameters come from the typical figures in each part's
public datasheet (cited in the generated file), and the symbol artwork is our
own. Nothing is copied from vendor SPICE models or from LTspice's library.

Hand-written models (555, references, regulators, logic, ...) live directly in
library/sub/; this script only writes the table-driven families and the
symbols for every IC.

Run: python3 library/tools/gen_ics.py   (then `tspice fmt --check` passes)
"""
from pathlib import Path

from gen_primitives import Sym

ROOT = Path(__file__).resolve().parent.parent
SUB = ROOT / "sub"

LICENSE = "* Clean-room behavioural macromodel (MIT OR Apache-2.0). Not a vendor model."

# ---------------------------------------------------------------- op amps
#
# One topology for every op amp (pins In+ In- V+ V- OUT, the opamp2 order):
#   input   offset voltage at In+, bias/offset currents, differential R and C
#   gain    transconductor gm*Vd, current-limited to +-Isr (this sets the
#           slew rate), into R1 || Cc referred to mid-supply: DC gain Aol,
#           dominant pole GBW/Aol
#   clamps  ideal-ish diodes hold the gain node inside the output swing
#           limits (V+ - Vhi, V- + Vlo), so the model recovers from
#           saturation at once; the diode drop is compensated
#   pole 2  a unity-gain RC section (F2) for realistic phase margin
#   output  a Norton stage: I = (Vint - Vout)/Ro, limited to +Isrc/-Isnk;
#           the output current is drawn from V+ (sourcing) or V- (sinking),
#           and a constant Iq flows from V+ to V-
OPAMP_PARAMS = ["Aol", "GBW", "SR", "Vos", "Ib", "Ios", "Rin", "Cin", "Iq",
                "Vhi", "Vlo", "Ro", "Isrc", "Isnk", "F2"]

OPAMPS = [
    dict(
        name="GenericOpAmp",
        desc="Generic op amp macromodel with supply pins; every figure is a parameter",
        source="Generic (no datasheet). Defaults are close to ideal: 120 dB gain, 10 MHz GBW,\n"
               "* 1000 V/us slew, outputs swing to the rails, no offset, bias or supply current.",
        p=dict(Aol="1Meg", GBW="10Meg", SR="1G", Vos="0", Ib="0", Ios="0", Rin="1G", Cin="0",
               Iq="0", Vhi="0", Vlo="0", Ro="1", Isrc="1", Isnk="1", F2="1G"),
        notes="Set any parameter on the instance line, e.g. `GBW=1Meg SR=0.5Meg Vhi=1.5`.",
    ),
    dict(
        name="LM358",
        desc="LM358-class dual bipolar op amp, single supply 3-32 V (one amplifier)",
        source="Texas Instruments LM358 datasheet (SLOS068), Electrical Characteristics\n"
               "* table (VCC = 5 V and 30 V, TA = 25 C, typical column):\n"
               "*   AVD 100 V/mV, unity-gain bandwidth 0.7 MHz, SR 0.3 V/us, VIO 3 mV,\n"
               "*   IIB -20 nA (flows out of the inputs), IIO 2 nA, ICC 0.7 mA (both\n"
               "*   amplifiers, VCC = 5 V) -> 0.35 mA per amplifier, VOH = VCC - 1.5 V,\n"
               "*   VOL 5 mV (RL = 10k), VOH 28 V at VCC = 30 V / RL = 10k, and the short-circuit current (set Ro),\n"
               "*   short-circuit source 40 mA, sink 20 mA.",
        p=dict(Aol="100k", GBW="0.7Meg", SR="0.3Meg", Vos="3m", Ib="-20n", Ios="2n", Rin="10Meg",
               Cin="2p", Iq="0.35m", Vhi="1.6", Vlo="5m", Ro="50", Isrc="40m", Isnk="20m",
               F2="2.1Meg"),
        notes="Not modelled: input common-mode limit (0 to VCC-1.5 V), crossover distortion,\n"
              "* phase reversal, noise, temperature drift.",
    ),
    dict(
        name="TL072",
        desc="TL07x-class JFET-input op amp, +-5 to +-18 V (one amplifier)",
        source="Texas Instruments TL07x datasheet (SLOS080), Electrical Characteristics\n"
               "* (VCC = +-15 V, TA = 25 C, typical column):\n"
               "*   AVD 200 V/mV, unity-gain bandwidth 3 MHz, SR 13 V/us, VIO 3 mV,\n"
               "*   IIB 65 pA, IIO 5 pA, ri 1 Tohm, ICC 1.4 mA per amplifier,\n"
               "*   VOM +-13.5 V (RL = 10k) and +-12 V (RL = 2k) -> Vhi/Vlo 1.07 V and Ro 320 ohm.",
        p=dict(Aol="200k", GBW="3Meg", SR="13Meg", Vos="3m", Ib="65p", Ios="5p", Rin="1T",
               Cin="2p", Iq="1.4m", Vhi="1.07", Vlo="1.07", Ro="320", Isrc="30m", Isnk="30m",
               F2="9Meg"),
        notes="Not modelled: phase reversal near the negative rail, noise, drift.",
    ),
    dict(
        name="MCP6002",
        desc="MCP600x-class rail-to-rail input/output CMOS op amp, 1.8-6 V (one amplifier)",
        source="Microchip MCP6001/1R/1U/2/4 datasheet (DS20001733), DC and AC tables\n"
               "* (VDD = 5 V, TA = 25 C, typical): AOL 112 dB, GBWP 1 MHz, SR 0.6 V/us,\n"
               "*   IQ 100 uA per amplifier, VOS +-4.5 mV max (typ not given; model uses 0),\n"
               "*   IB 1 pA, VOL/VOH within 25 mV of the rails (RL = 10k to VDD/2),\n"
               "*   ISC +-23 mA (VDD = 5.5 V). Inputs and output are rail-to-rail.",
        p=dict(Aol="398k", GBW="1Meg", SR="0.6Meg", Vos="0", Ib="1p", Ios="1p", Rin="10T",
               Cin="3p", Iq="100u", Vhi="2m", Vlo="2m", Ro="40", Isrc="23m", Isnk="23m",
               F2="3Meg"),
        notes="Not modelled: input stage crossover, noise, drift.",
    ),
    dict(
        name="OPA100M",
        desc="Generic fast voltage-feedback op amp: 100 MHz GBW, 300 V/us, +-5 V",
        source="Generic (no single datasheet): figures typical of 100 MHz-class\n"
               "* voltage-feedback amplifiers on +-5 V supplies: Aol 80 dB, GBW 100 MHz,\n"
               "* SR 300 V/us, second pole 250 MHz (about 70 deg phase margin at unity\n"
               "* gain), Vos 1 mV, Ib 2 uA, Iq 6 mA, swing to 1.2 V from the rails,\n"
               "* 80 mA output current.",
        p=dict(Aol="10k", GBW="100Meg", SR="300Meg", Vos="1m", Ib="2u", Ios="0.2u", Rin="1Meg",
               Cin="1p", Iq="6m", Vhi="1.2", Vlo="1.2", Ro="10", Isrc="80m", Isnk="80m",
               F2="250Meg"),
        notes="Not modelled: input common-mode limits, noise, distortion.",
    ),
    dict(
        name="LM324",
        desc="LM324-class quad bipolar op amp, single supply 3-32 V (one amplifier)",
        source="Texas Instruments LM324 datasheet (SLOS066AE), Electrical Characteristics\n"
               "* for LM324 (VCC = 5 V, TA = 25 C, typical) and Operating Conditions:\n"
               "*   AVD 100 V/mV (VCC = 15 V, RL >= 2k), unity-gain bandwidth 1.2 MHz,\n"
               "*   SR 0.5 V/us, VIO 3 mV, IIB -20 nA (out of the inputs), IIO 2 nA,\n"
               "*   ICC 0.7 mA for four amplifiers -> 0.175 mA each, VOH 28 V at VCC = 30 V\n"
               "*   (RL >= 10k), VOL 5 mV, IOS +-40 mA, sink 20 mA (VO = 15 V), phase margin\n"
               "*   56 deg (LM324B table, G = +1), input noise 35 nV/rtHz at 1 kHz.",
        p=dict(Aol="100k", GBW="1.2Meg", SR="0.5Meg", Vos="3m", Ib="-20n", Ios="2n", Rin="10Meg",
               Cin="0.1p", Iq="0.175m", Vhi="1.6", Vlo="5m", Ro="50", Isrc="40m", Isnk="20m",
               F2="1.8Meg"),
        noise=dict(En=35e-9),
        notes="Not modelled: input common-mode limit (0 to VCC-1.5 V), crossover distortion,\n"
              "* 1/f noise, current noise, temperature drift.",
    ),
    dict(
        name="OPA2134",
        desc="OPA2134-class FET-input audio op amp, +-2.5 to +-18 V (one amplifier)",
        source="Texas Instruments OPA134/OPA2134/OPA4134 datasheet (SBOS058B), Electrical\n"
               "* Characteristics (VS = +-15 V, RL = 2k, TA = 25 C, typical): GBW 8 MHz,\n"
               "*   SR 20 V/us, AOL 120 dB, VOS +-1 mV, IB 5 pA, IOS 2 pA, input 1e13 ohm || 8 pF,\n"
               "*   IQ 4 mA per amplifier, output (V+) - 1.2 V and (V-) + 0.5 V at RL = 10k,\n"
               "*   (V+) - 1.5 V and (V-) + 1.2 V at 2k (limits; the model sits inside them),\n"
               "*   ISC +36/-30 mA, open-loop output impedance 10 ohm, en 8 nV/rtHz and\n"
               "*   in 3 fA/rtHz at 1 kHz.",
        p=dict(Aol="1Meg", GBW="8Meg", SR="20Meg", Vos="1m", Ib="5p", Ios="2p", Rin="10T",
               Cin="8p", Iq="4m", Vhi="1", Vlo="0.3", Ro="10", Isrc="36m", Isnk="30m",
               F2="20Meg"),
        noise=dict(En=8e-9, In=3e-15),
        notes="Not modelled: input common-mode limits, 1/f noise, distortion, drift.",
    ),
    dict(
        name="OPA350",
        desc="OPA350-class 38 MHz rail-to-rail I/O CMOS op amp, 2.7-5.5 V (one amplifier)",
        source="Texas Instruments OPA350/OPA2350/OPA4350 datasheet (SBOS099D), Electrical\n"
               "* Characteristics (VS = 5 V, RL = 1k to VS/2, TA = 25 C, typical): GBW 38 MHz,\n"
               "*   SR 22 V/us, AOL 122 dB (RL = 10k), VOS +-150 uV, IB 0.5 pA, IOS 0.5 pA,\n"
               "*   input 1e13 ohm || 2.5 pF, IQ 5.2 mA, swing 10 mV from the rails at\n"
               "*   RL = 10k and 25 mV at 1k (-> Vhi/Vlo 8.3 mV, Ro 6.7 ohm), ISC +-80 mA,\n"
               "*   en 7 nV/rtHz at 10 kHz, in 4 fA/rtHz.",
        p=dict(Aol="1.26Meg", GBW="38Meg", SR="22Meg", Vos="150u", Ib="0.5p", Ios="0.5p",
               Rin="10T", Cin="2.5p", Iq="5.2m", Vhi="8.3m", Vlo="8.3m", Ro="6.7", Isrc="80m",
               Isnk="80m", F2="65Meg"),
        noise=dict(En=7e-9, In=4e-15),
        notes="Not modelled: input stage crossover, 1/f noise, drift.",
    ),
    dict(
        name="OPA376",
        desc="OPA376-class precision low-noise rail-to-rail I/O CMOS op amp, 2.2-5.5 V\n"
             "* (the AD8605 class; one amplifier)",
        source="Texas Instruments OPA376/OPA2376/OPA4376 datasheet (SBOS406G), Electrical\n"
               "* Characteristics (RL = 10k to VS/2, TA = 25 C, typical): VOS 5 uV, IB 0.2 pA,\n"
               "*   IOS 0.2 pA, en 7.5 nV/rtHz and in 2 fA/rtHz at 1 kHz, input 6.5 pF\n"
               "*   differential, AOL 134 dB (RL = 10k), GBW 5.5 MHz, SR 2 V/us, swing 10 mV\n"
               "*   from the rails at 10k and 40 mV at 2k (VS = 5.5 V -> Vhi/Vlo 2.6 mV,\n"
               "*   Ro 27 ohm), ISC +30/-50 mA, IQ 760 uA (VS = 5.5 V).",
        p=dict(Aol="5Meg", GBW="5.5Meg", SR="2Meg", Vos="5u", Ib="0.2p", Ios="0.2p", Rin="10T",
               Cin="6.5p", Iq="760u", Vhi="2.6m", Vlo="2.6m", Ro="27", Isrc="30m", Isnk="50m",
               F2="16Meg"),
        noise=dict(En=7.5e-9, In=2e-15),
        notes="Not modelled: input stage crossover (CMRR drop above (V+) - 1.3 V), 1/f noise,\n"
              "* drift.",
    ),
    dict(
        name="OPA211",
        desc="OPA211-class 1.1 nV/rtHz bipolar op amp, +-2.25 to +-18 V (the LT1028 class)",
        source="Texas Instruments OPA211/OPA2211 datasheet (SBOS377L), Electrical\n"
               "* Characteristics, standard grade (TA = 25 C, typical): VOS 30 uV, IB 60 nA,\n"
               "*   IOS 25 nA, en 1.1 nV/rtHz and in 1.7 pA/rtHz at 1 kHz, input 20k || 8 pF\n"
               "*   differential, AOL 130 dB (RL = 10k), GBW 80 MHz (G = 100), SR 27 V/us,\n"
               "*   output to 0.2 V from the rails at 10k and 0.6 V at 600 ohm (limits),\n"
               "*   ISC +30/-45 mA, IQ 3.6 mA.",
        p=dict(Aol="3.16Meg", GBW="80Meg", SR="27Meg", Vos="30u", Ib="60n", Ios="25n", Rin="20k",
               Cin="8p", Iq="3.6m", Vhi="0.1", Vlo="0.1", Ro="10", Isrc="30m", Isnk="45m",
               F2="160Meg"),
        noise=dict(En=1.1e-9, In=1.7e-12),
        notes="The unity-gain bandwidth (45 MHz) is not reproduced: the model has one\n"
              "* 80 MHz gain-bandwidth for every gain. Not modelled: shutdown pin, 1/f noise,\n"
              "* input common-mode limits, drift.",
    ),
    dict(
        name="NE5532",
        desc="NE5532-class low-noise bipolar audio op amp, +-3 to +-20 V (one amplifier)",
        source="Texas Instruments NE5532 datasheet (SLOS075K), Electrical and Operating\n"
               "* Characteristics (VCC = +-15 V, TA = 25 C, typical): VIO 0.5 mV, IIO 10 nA,\n"
               "*   IIB 200 nA, AVD 100 V/mV (RL >= 2k), unity-gain bandwidth 12 MHz, ri 300k,\n"
               "*   IOS 38 mA, ICC 6 mA for both amplifiers -> 3 mA each, SR 5 V/us,\n"
               "*   Vn 5 nV/rtHz and In 0.7 pA/rtHz at 1 kHz.\n"
               "* Assumed (no table): output swing 1 V from the rails plus 15 ohm.",
        p=dict(Aol="100k", GBW="12Meg", SR="5Meg", Vos="0.5m", Ib="200n", Ios="10n", Rin="300k",
               Cin="2p", Iq="3m", Vhi="1", Vlo="1", Ro="15", Isrc="38m", Isnk="38m",
               F2="30Meg"),
        noise=dict(En=5e-9, In=0.7e-12),
        notes="Not modelled: input common-mode limits, 1/f noise, distortion.",
    ),
]

# thermal noise of a resistor at 27 C: 4kT (V^2/Hz per ohm)
FOURKT = 4 * 1.380649e-23 * 300.15
NOISE_RREF = 1e3


def spice_num(s):
    sfx = [("meg", 1e6), ("t", 1e12), ("g", 1e9), ("k", 1e3), ("m", 1e-3), ("u", 1e-6),
           ("n", 1e-9), ("p", 1e-12), ("f", 1e-15)]
    low = s.lower()
    for k, v in sfx:
        if low.endswith(k):
            return float(low[: -len(k)]) * v
    return float(low)


def noise_lines(o):
    """Input voltage and current noise sources (white): the thermal noise of a
    resistor of the right size, buffered so it loads nothing."""
    n = o.get("noise")
    if not n:
        return "Vos ip inp {Vos}\n", ""
    lines = []
    en = n.get("En")
    if en:
        rn = en * en / FOURKT
        lines.append(f"* input voltage noise {en:g} V/rtHz: thermal noise of Rn ({rn:.4g} ohm), buffered")
        lines.append(f"Rn nzv 0 {rn:.6g}")
        lines.append("Vos ipo inp {Vos}")
        lines.append("Ezv ip ipo nzv 0 1")
    else:
        lines.append("Vos ip inp {Vos}")
    cur = n.get("In")
    tail = ""
    if cur:
        # Rin is a resistor too: its thermal noise current 4kT/Rin already
        # flows into the inputs, so the added sources make up the rest
        rin = spice_num(o["p"]["Rin"])
        extra = cur * cur - FOURKT / rin
        assert extra > 0, f"{o['name']}: Rin noise exceeds In"
        gn = (extra / (FOURKT * NOISE_RREF)) ** 0.5
        if n.get("plus_only"):
            tail = (f"* input current noise {cur:g} A/rtHz at In+: the noise of a 1k resistor\n"
                    f"* through a transconductance (plus the noise of Rin)\n"
                    f"Rnp nzp 0 1k\nGnp ip 0 nzp 0 {gn:.6g}\n")
        else:
            tail = (f"* input current noise {cur:g} A/rtHz at each input: the noise of a 1k resistor\n"
                    f"* through a transconductance (plus the noise of Rin)\n"
                    f"Rnp nzp 0 1k\nGnp ip 0 nzp 0 {gn:.6g}\n"
                    f"Rnn nzn 0 1k\nGnn inn 0 nzn 0 {gn:.6g}\n")
    return "\n".join(lines) + "\n", tail


OPAMP_BODY = """\
.param gm={{Aol/1Meg}} Cc={{gm/(2*pi*GBW)}} Isr={{SR*Cc}}
.param Vdc={{0.05*0.025865*ln(Isr/1e-12)}} Cp2={{1/(2*pi*F2*1k)}}
* input: offset at In+, bias and offset currents, differential R and C
{input}Ibp ip 0 {{Ib+Ios/2}}
Ibn inn 0 {{Ib-Ios/2}}
Rin ip inn {{Rin}}
Cin ip inn {{Cin+1e-18}}
{inoise}* mid-supply reference
Bmid mid 0 V=(V(vcc)+V(vee))/2
* gain stage: slew-limited transconductor into the dominant pole
Bg mid p1 I=limit(gm*V(ip,inn),-Isr,Isr)
R1 p1 mid 1Meg
C1 p1 mid {{Cc}}
* output swing clamps (diode drop compensated by Vdc)
Bch chi 0 V=max(V(vcc)-Vhi-Vdc,V(mid))
Bcl clo 0 V=min(V(vee)+Vlo+Vdc,V(mid))
Dh p1 chi {name}_DCL
Dl clo p1 {name}_DCL
* second pole
G2 mid p2 p1 mid 1m
R2 p2 mid 1k
C2 p2 mid {{Cp2}}
* Norton output stage, current-limited
Bo 0 out I=limit((V(p2)-V(out))/Ro,-Isnk,Isrc)
* supply currents: the load current comes from V+ (sourcing) or V- (sinking)
Bsp vcc 0 I=max(limit((V(p2)-V(out))/Ro,-Isnk,Isrc),0)
Bsn 0 vee I=max(-limit((V(p2)-V(out))/Ro,-Isnk,Isrc),0)
Iq vcc vee {{Iq}}
.model {name}_DCL D(Is=1e-12 N=0.05)
"""


def write_opamp(o):
    name = o["name"]
    params = " ".join(f"{k}={o['p'][k]}" for k in OPAMP_PARAMS)
    inp, inoise = noise_lines(o)
    noise_doc = ""
    if o.get("noise"):
        noise_doc = ("*   Noise: white input voltage noise (and current noise where given) from\n"
                     "*   resistor thermal noise at 27 C; fixed by the datasheet, not parameters.\n")
    text = (
        f"* TurboSpice {name}: {o['desc']}.\n"
        f"{LICENSE}\n"
        f"* Generated by library/tools/gen_ics.py; edit the table there.\n"
        f"*\n"
        f"* Source: {o['source']}\n"
        f"* {o['notes']}\n"
        f"*\n"
        f"* Pins: In+ In- V+ V- OUT (the opamp2 symbol order).\n"
        f"* Parameters: Aol open-loop gain, GBW gain-bandwidth (Hz), SR slew rate (V/s),\n"
        f"*   Vos offset, Ib bias current into each input, Ios offset current, Rin/Cin\n"
        f"*   differential input R/C, Iq supply current, Vhi/Vlo output swing limits\n"
        f"*   from V+/V-, Ro output resistance, Isrc/Isnk output current limits, F2 second pole.\n"
        f"{noise_doc}"
        f".subckt {name} inp inn vcc vee out params: {params}\n"
        + OPAMP_BODY.format(name=name, input=inp, inoise=inoise)
        + f".ends {name}\n"
    )
    (SUB / f"{name}.sub").write_text(text)


# ---------------------------------------------------------------- comparators
#
# Decision core shared by the comparators: a slew-limited transconductor
# integrates the input difference onto Cx; the state x (0..1 V, clamped) is
# sharpened into the logic level y. Small overdrive -> the gm*Vod term sets the
# delay; large overdrive -> the Isr limit does (datasheet: response time vs
# overdrive). Positive feedback of y adds the input hysteresis.
COMPARATORS = [
    dict(
        name="LM393",
        desc="LM393-class dual comparator with open-collector output (one comparator)",
        source="Texas Instruments LM393 datasheet (SLCS005), Electrical and Switching\n"
               "* Characteristics (VCC = 5 V, TA = 25 C, typical): VIO 2 mV (5 mV max),\n"
               "*   IIB -25 nA (out of the inputs), ICC 0.4 mA for both comparators ->\n"
               "*   0.2 mA each, output sink 16 mA at VOL = 1.5 V, VOL 150 mV at 4 mA,\n"
               "*   response time 1.3 us (100 mV step, 5 mV overdrive) and 0.3 us\n"
               "*   (TTL-level step), RL = 5.1k to 5 V, CL = 15 pF.",
        pins="In+ In- V+ GND OUT (open collector to GND)",
        p="Vos=2m Ib=-25n Iq=0.2m Gm=95m Isr=1.7m Cx=1n Vhys=0 Imax=16m Vk=0.587",
        out="""\
* open-collector output: sink current Imax*tanh(Vout/Vk) when on
Bo out vee I=V(y)*Imax*tanh(V(out,vee)/Vk)
Roff out vee 1G
Cout out vee 2p
""",
        drive="V(inn,ip)",
        notes="Not modelled: input common-mode limit (0 to VCC-1.5 V), output leakage, noise.",
    ),
    dict(
        name="TLV3501",
        desc="TLV3501-class 4.5 ns push-pull comparator, 2.7-5.5 V, with hysteresis",
        source="Texas Instruments TLV3501 datasheet (SBOS321), Electrical Characteristics\n"
               "* (VS = 5 V, TA = 25 C, typical): propagation delay 4.5 ns (100 mV step,\n"
               "*   20 mV overdrive, CL = 17 pF), rise/fall 1.5 ns, internal hysteresis\n"
               "*   6 mV, VOS +-1 mV, IB +-2 pA, IQ 3.2 mA, push-pull rail-to-rail output.",
        pins="In+ In- V+ V- OUT (push-pull)",
        p="Vos=0 Ib=2p Iq=3.2m Gm=4.2 Isr=0.2 Cx=0.5n Vhys=6m Ro=40",
        out="""\
* push-pull CMOS output stage (output edge rate from the yd filter)
Ryd y yd 1
Cyd yd 0 0.3n
Bup vcc out I=V(yd)*V(vcc,out)/Ro
Bdn out vee I=(1-V(yd))*V(out,vee)/Ro
""",
        drive="V(ip,inn)",
        notes="Not modelled: the shutdown pin, input common-mode limits, noise.",
    ),
    dict(
        name="LM311",
        desc="LM311-class comparator with open-collector output and separate emitter pin",
        source="Texas Instruments LM111/LM211/LM311 datasheet (SLCS007), Electrical and\n"
               "* Switching Characteristics (VCC = +-15 V, TA = 25 C, typical, LM311 column):\n"
               "*   VIO 2 mV (7.5 mV max), IIB 100 nA (into the inputs), IIO 6 nA,\n"
               "*   VOL 0.75 V at IOL = 50 mA and 0.23 V at 8 mA (-> 0.13 V + 12.4 ohm),\n"
               "*   ICC+ 5.1 mA (output low) and ICC- 4.1 mA (output high), response time\n"
               "*   165 ns high-to-low and 115 ns low-to-high (100 mV step, 5 mV overdrive,\n"
               "*   RC = 500 ohm to 5 V, CL = 5 pF, output crossing 1.4 V).",
        pins="In+ In- V+ V- COL EMIT (open collector; EMIT is the output transistor's emitter)",
        ports="inp inn vcc vee col emit",
        p="Vos=2m Ib=100n Iq=4.1m Gm=0.75 Isr=10m Cx=1n Vhys=0 Imax=100m Vsat=0.131 Rsat=12.4",
        out="""\
* open-collector output transistor from COL to EMIT: about Vsat + Rsat*I when on,
* current-limited to Imax; it adds 1 mA to the supply current when on
Bo col emit I=V(y)*min((V(col,emit)-Vsat*tanh(V(col,emit)/Vsat))/Rsat,Imax)
Roff col emit 1G
Cout col emit 4p
Bil vcc vee I=1m*V(y)
""",
        drive="V(inn,ip)",
        notes="Not modelled: BALANCE and STROBE pins, input common-mode limits, noise.",
    ),
    dict(
        name="TLV3201",
        desc="TLV3201-class 40 ns micropower push-pull comparator, 2.7-5.5 V, with hysteresis",
        source="Texas Instruments TLV3201/TLV3202 datasheet (SBOS561C), Electrical and\n"
               "* Switching Characteristics (VCC = 5 V, TA = 25 C, typical): VIO 1 mV,\n"
               "*   hysteresis 1.2 mV, IIB 1 pA, VOL 175 mV at 4 mA sink, VOH 120 mV below\n"
               "*   VCC at 4 mA source (-> Rn 44 ohm, Rp 30 ohm), ISC 48 mA sink and 60 mA\n"
               "*   source, IQ 40 uA, tPD 47 ns (20 mV overdrive) and 43 ns (100 mV),\n"
               "*   CL = 15 pF, rise 2.9 ns and fall 3.7 ns.",
        pins="In+ In- V+ V- OUT (push-pull)",
        p="Vos=1m Ib=1p Iq=40u Gm=0.53 Isr=11.6m Cx=1n Vhys=1.2m Rp=30 Rn=44 Isrc=60m Isnk=48m Tedge=0.6n",
        ksh=80,
        out="""\
* push-pull CMOS output stage: Rp/Rn, current-limited, edges from the yd filter
Ryd y yd 1k
Cyd yd 0 {Tedge/1k}
Bup vcc out I=V(yd)*min(V(vcc,out)/Rp,Isrc)
Bdn out vee I=(1-V(yd))*min(V(out,vee)/Rn,Isnk)
Rout out vee 1G
""",
        drive="V(ip,inn)",
        notes="Not modelled: input common-mode limits, supply-dependent delay, noise.",
    ),
]
# LM339 (quad) and LM2903 (automotive dual) share the LM393 die figures
for _n, _src, _iq in (
    ("LM339", "Texas Instruments LM339 datasheet (SLCS006), Electrical and Switching\n"
              "* Characteristics for LMx39 (VCC = 5 V, TA = 25 C, typical): VIO 2 mV (5 mV max),\n"
              "*   IIB -25 nA (out of the inputs), ICC 0.8 mA for four comparators ->\n"
              "*   0.2 mA each, IOL 16 mA at VOL = 1.5 V, VOL 150 mV at 4 mA,\n"
              "*   response time 1.3 us (100 mV step, 5 mV overdrive) and 0.3 us\n"
              "*   (TTL-level step), RL = 5.1k to 5 V, CL = 15 pF.", "0.2m"),
    ("LM2903", "Texas Instruments LM393/LM2903 datasheet (SLCS005), Electrical Characteristics\n"
               "* for LM2903 and Switching Characteristics (VCC = 5 V, TA = 25 C, typical):\n"
               "*   VIO 2 mV (7 mV max), IIB -25 nA, ICC 0.8 mA for both comparators ->\n"
               "*   0.4 mA each, IOL 6 mA min at VOL = 1.5 V, VOL 150 mV at 4 mA,\n"
               "*   response time 1.3 us (100 mV step, 5 mV overdrive) and 0.3 us\n"
               "*   (TTL-level step), RL = 5.1k to 5 V, CL = 15 pF.", "0.4m"),
):
    _c = dict(COMPARATORS[0])
    _c.update(name=_n, source=_src,
              desc=_c["desc"].replace("LM393-class dual", f"{_n}-class " + ("quad" if _n == "LM339" else "automotive dual")),
              p=_c["p"].replace("Iq=0.2m", f"Iq={_iq}"))
    COMPARATORS.append(_c)

COMP_BODY = """\
.param Vdc={{0.05*0.025865*ln(Isr/1e-12)}}
Vos ip inp {{Vos}}
Ibp ip 0 {{Ib}}
Ibn inn 0 {{Ib}}
Rin ip inn 1T
* decision integrator, state x in 0..1 V
Bx 0 x I=limit(Gm*({drive}+Vhys*(V(y)-0.5)),-Isr,Isr)
Cx x 0 {{Cx}}
Rx x xm 100Meg
Vxm xm 0 0.5
Dh x xh {name}_DCL
Vxh xh 0 {{1-Vdc}}
Dl xl x {name}_DCL
Vxl xl 0 {{Vdc}}
* logic level
By y 0 V=0.5*(1+tanh({ksh}*(V(x)-0.5)))
{out}Iq vcc vee {{Iq}}
.model {name}_DCL D(Is=1e-12 N=0.05)
"""


def write_comparator(c):
    name = c["name"]
    text = (
        f"* TurboSpice {name}: {c['desc']}.\n"
        f"{LICENSE}\n"
        f"* Generated by library/tools/gen_ics.py; edit the table there.\n"
        f"*\n"
        f"* Source: {c['source']}\n"
        f"* {c['notes']}\n"
        f"*\n"
        f"* Pins: {c['pins']}.\n"
        f"* Parameters: Vos offset, Ib input bias current, Iq supply current, Gm/Isr/Cx\n"
        f"*   the decision integrator (delay ~ Cx/2/min(Gm*Vod, Isr)), Vhys hysteresis.\n"
        f".subckt {name} {c.get('ports', 'inp inn vcc vee out')} params: {c['p']}\n"
        + COMP_BODY.format(name=name, drive=c["drive"], out=c["out"], ksh=c.get("ksh", 12))
        + f".ends {name}\n"
    )
    (SUB / f"{name}.sub").write_text(text)


# ---------------------------------------------------------------- instrumentation amps
#
# The classic three-op-amp topology, as the datasheets draw it: input
# amplifiers A1 (IN-) and A2 (IN+) with feedback resistors Rf to the RG pins
# (G = 1 + 2 Rf/RG with RG between RG1 and RG2), and a difference amplifier
# A3 with four Rd resistors referred to REF. The amplifiers are the op amp
# macromodel above (private subcircuits in the same file): the input pair
# carries the input offset (on A2 only), the bias currents (per instance: IN+
# gets Ib + Ios/2, IN- gets Ib - Ios/2, the RG nodes none) and the noise
# (en/sqrt(2) each, so the pair gives en referred to the input); A3 carries the
# output offset (half the datasheet's output term, as A3 runs at a noise gain
# of 2), the swing, the output current limits and the slew rate. A3's GBW is
# twice the datasheet's G = 1 bandwidth for the same reason.
INAMPS = [
    dict(
        name="INA128",
        desc="INA128-class precision instrumentation amplifier, G = 1 + 50k/RG, +-2.25 to +-18 V",
        source="Texas Instruments INA128/INA129 datasheet (SBOS051G), Electrical Characteristics\n"
               "* (VS = +-15 V, RL = 10k, TA = 25 C, typical, SHE chip site): G = 1 + 50k/RG,\n"
               "*   VOS +-(10 + 100/G) uV RTI, IB 2 nA, IOS 1 nA, input 10 Gohm || 2 pF,\n"
               "*   en 8 nV/rtHz RTI (G = 1000), in 0.3 pA/rtHz, bandwidth 1.3 MHz (G = 1),\n"
               "*   200 kHz (G = 100), 20 kHz (G = 1000), SR 4 V/us (G = 5), output swing to\n"
               "*   1.4 V from the rails, ISC +6/-15 mA, IQ 700 uA.",
        rf="25k", rd="40k", iq="700u",
        a1="Vos=0 Ib=0.75n Ios=1.5n", a2="Vos=10u Ib=1.25n Ios=2.5n",
        ain=dict(Aol="1Meg", GBW="20Meg", SR="10Meg", Vos="0", Ib="0", Ios="0", Rin="10G",
                 Cin="2p", Iq="0", Vhi="1.2", Vlo="1.2", Ro="10", Isrc="20m", Isnk="20m", F2="60Meg"),
        aout=dict(Aol="1Meg", GBW="2.6Meg", SR="4Meg", Vos="50u", Ib="0", Ios="0", Rin="1G",
                  Cin="0", Iq="0", Vhi="1.4", Vlo="1.4", Ro="10", Isrc="6m", Isnk="15m", F2="20Meg"),
        noise=dict(En=8e-9 / 2 ** 0.5, In=0.3e-12, plus_only=True),
        notes="Not modelled: input common-mode limits beyond the internal amplifiers' swing,\n"
              "* gain error and drift of the internal resistors, 1/f noise.",
    ),
    dict(
        name="INA333",
        desc="INA333-class micropower zero-drift rail-to-rail instrumentation amplifier,\n"
             "* G = 1 + 100k/RG, 1.8-5.5 V",
        source="Texas Instruments INA333 datasheet (SBOS445C), Electrical Characteristics\n"
               "* (VS = 1.8-5.5 V, RL = 10k, TA = 25 C, typical): G = 1 + 100k/RG,\n"
               "*   VOS +-(10 + 25/G) uV RTI, IB 70 pA, IOS 50 pA, input 100 Gohm || 3 pF,\n"
               "*   en 50 nV/rtHz RTI (G = 100), in 100 fA/rtHz, bandwidth 150 kHz (G = 1),\n"
               "*   35 kHz (G = 10), 3.5 kHz (G = 100), 350 Hz (G = 1000), SR 0.16 V/us\n"
               "*   (G = 1), output swing 50 mV from the rails (max, RL = 10k), ISC -40/+5 mA,\n"
               "*   REF input resistance 300k, IQ 50 uA.",
        rf="50k", rd="150k", iq="50u",
        a1="Vos=0 Ib=22.5p Ios=45p", a2="Vos=10u Ib=47.5p Ios=95p",
        ain=dict(Aol="1Meg", GBW="350k", SR="0.3Meg", Vos="0", Ib="0", Ios="0", Rin="100G",
                 Cin="3p", Iq="0", Vhi="20m", Vlo="20m", Ro="100", Isrc="5m", Isnk="5m", F2="2Meg"),
        aout=dict(Aol="1Meg", GBW="340k", SR="0.16Meg", Vos="12.5u", Ib="0", Ios="0", Rin="1G",
                  Cin="0", Iq="0", Vhi="10m", Vlo="10m", Ro="10", Isrc="5m", Isnk="40m", F2="2Meg"),
        noise=dict(En=50e-9 / 2 ** 0.5, In=0.1e-12, plus_only=True),
        notes="The zero-drift (chopper) behaviour is not modelled; noise is white.\n"
              "* Not modelled: gain error of the internal resistors, input common-mode limits.",
    ),
]


def opamp_subckt(name, o, noise=None):
    """An op amp macromodel as a private subcircuit (text)."""
    params = " ".join(f"{k}={o[k]}" for k in OPAMP_PARAMS)
    inp, inoise = noise_lines(dict(name=name, p=o, noise=noise))
    return (f".subckt {name} inp inn vcc vee out params: {params}\n"
            + OPAMP_BODY.format(name=name, input=inp, inoise=inoise)
            + f".ends {name}\n")


def write_inamp(a):
    name = a["name"]
    text = (
        f"* TurboSpice {name}: {a['desc']}.\n"
        f"{LICENSE}\n"
        f"* Generated by library/tools/gen_ics.py; edit the table there.\n"
        f"*\n"
        f"* Source: {a['source']}\n"
        f"* {a['notes']}\n"
        f"*\n"
        f"* Three-op-amp topology: A1 (IN-) and A2 (IN+) with Rf = {a['rf']} to the RG pins,\n"
        f"* difference amplifier A3 with Rd = {a['rd']}; place the gain resistor between RG1 and RG2.\n"
        f"* Pins: RG1 IN- IN+ V- REF OUT V+ RG2 (the 8-pin package order).\n"
        f".subckt {name} rg1 inn inp vee ref out vcc rg2\n"
        f"XA1 inn rg1 vcc vee a1 {name}_AIN {a['a1']}\n"
        f"XA2 inp rg2 vcc vee a2 {name}_AIN {a['a2']}\n"
        f"Rf1 a1 rg1 {a['rf']}\n"
        f"Rf2 a2 rg2 {a['rf']}\n"
        f"R1 a1 n3 {a['rd']}\n"
        f"R2 n3 out {a['rd']}\n"
        f"R3 a2 p3 {a['rd']}\n"
        f"R4 p3 ref {a['rd']}\n"
        f"XA3 p3 n3 vcc vee out {name}_AOUT\n"
        f"Iq vcc vee {a['iq']}\n"
        f".ends {name}\n"
        f"*\n"
        f"* input amplifiers (input offset, bias currents and noise)\n"
        + opamp_subckt(f"{name}_AIN", a["ain"], a.get("noise"))
        + "* output difference amplifier (output offset, swing, current limits, slew rate)\n"
        + opamp_subckt(f"{name}_AOUT", a["aout"])
    )
    (SUB / f"{name}.sub").write_text(text)


# ---------------------------------------------------------------- current-sense amplifiers
CSAS = [
    dict(name=f"INA180A{k}", g=g, bw=bw)
    for k, g, bw in ((1, 20, "350k"), (2, 50, "210k"), (3, 100, "150k"), (4, 200, "105k"))
]

CSA_TEXT = """\
* TurboSpice {name}: INA180-class current-sense amplifier, gain {g} V/V, -0.2 to +26 V
* common mode, 2.7-5.5 V supply, behavioural.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: Texas Instruments INA180/INA2180/INA4180 datasheet (SBOS741H), Electrical
* Characteristics (VS = 5 V, VIN+ = 12 V, TA = 25 C, typical): gain {g} V/V ({name}),
*   VOS +-100 uV RTI (+-25 uV at VIN+ = 0 V), IIB 80 uA into each input (0.1 uA at
*   VIN+ = 0 V), bandwidth {bw}Hz (CL = 10 pF), SR 2 V/us, swing to VS - 0.02 V and to
*   GND + 0.5 mV (RL = 10k), en 40 nV/rtHz RTI, IQ 197 uA, CMRR 100 dB.
* Model: VOUT = G*(VIN+ - VIN- + VOS) through a single pole at BW and a slew-rate
* limit, clamped to the swing limits, behind Ro. The input bias current flows when
* the common mode is above about 1.5 V (the datasheet's 80 uA at 12 V, 0.1 uA at 0 V).
* Assumed (no table): output resistance 1 ohm, output current limit 8 mA.
* Not modelled: finite CMRR, gain error, 1/f noise, common-mode transients.
*
* Pins: OUT GND IN+ IN- VS (SOT-23 pinout A order: 1 2 3 4 5)
.subckt {name} out gnd inp inn vs params: G={g} BW={bw} SR=2Meg Vos=100u Ib=80u Iq=197u Ro=1
+ Isc=8m
* input bias currents (into the inputs, to GND), on above ~1.5 V common mode
Bibp inp gnd I=Ib*0.5*(1+tanh((V(inp,gnd)-1.5)/0.3))
Bibn inn gnd I=Ib*0.5*(1+tanh((V(inn,gnd)-1.5)/0.3))
* input voltage noise 40 nV/rtHz: thermal noise of Rn ({rn:.4g} ohm), read by the gain stage
Rn nz 0 {rn:.6g}
* (buffered: LTspice drops the noise of a resistor whose node only B-sources read)
Enz nzb 0 nz 0 1
* gain stage: single pole at BW, slew-limited
Bs 0 s I=limit(2*pi*BW*1n*(G*(V(inp,inn)+Vos+V(nzb))-V(s)),-SR*1n,SR*1n)
Cs s 0 1n
Rsl s 0 1G
* output: clamped to the swing limits, Norton stage behind Ro, current-limited
Bt t 0 V=min(max(V(s)+V(gnd),V(gnd)+0.5m),V(vs)-20m)
Bo gnd out I=limit((V(t)-V(out))/Ro,-Isc,Isc)
Bsup vs gnd I=max(limit((V(t)-V(out))/Ro,-Isc,Isc),0)
Bq vs gnd I=Iq*0.5*(1+tanh((V(vs,gnd)-1.5)/0.2))
Cout out gnd 1p
Rout out gnd 100Meg
.ends {name}
"""


def write_csa(c):
    rn = (40e-9) ** 2 / FOURKT
    text = CSA_TEXT.format(lic=LICENSE, rn=rn, **c)
    (SUB / f"{c['name']}.sub").write_text(text)


# ---------------------------------------------------------------- linear regulators
#
# Static (instantaneous) regulation loop, as library/sub/LM1117-3.3.sub: the
# pass current is the smallest of the regulation term G*(Vtarget - Vout), the
# dropout term (Vin - Vout - Vdo)/Rdo and the current limit, which folds back
# by Kf per volt of Vin - Vout above Vk (never below 0.2*Ipk). Vtarget has
# the line regulation Kline per volt of Vin away from Vnom. Negative
# regulators run the same equations on the mirrored voltages. The
# transient response comes from the output capacitor; the output sources
# current only (a weak 1/1000 sink keeps an unloaded output defined).
REG_TEXT = """\
* TurboSpice {name}: {desc}, behavioural.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: {source}
* Not modelled: thermal shutdown and safe-area limits, ripple rejection vs
* frequency, noise, start-up overshoot.
*
* Pins: IN OUT GND
.subckt {name} in out gnd params: Vout={vout} G={g} Kline={kline} Vnom={vnom} Vdo={vdo} Rdo={rdo}
+ Ipk={ipk} Kf={kf} Vk={vk} Iq={iq}
* pass current: regulation, dropout and (folded-back) current-limit terms
Bio io 0 V=min(min(G*(Vout+Kline*({vi}-Vnom)-{vo}),({vd}-Vdo)/Rdo),
+ max(Ipk-Kf*max({vd}-Vk,0),0.2*Ipk))
Bp {bp} I=max(V(io),1m*V(io))
* ground (quiescent) current once |VIN| is above ~2 V
Bq {bq} I=Iq*0.5*(1+tanh(({vi}-2)/0.3))
Cout out gnd 10p
* a DC path for the output node (LTspice reports an output fed only by the
* B-source as floating)
Rout out gnd 100Meg
.ends {name}
"""

_7805 = ("Texas Instruments LM340/LM7805 datasheet (SNOSBT0L), LM340/LM7805 table\n"
         "* (VI = 10 V, TJ = 25 C, typical): VO 5 V, line regulation 3 mV for 7.5-20 V,\n"
         "*   load regulation 10 mV for 5 mA-1.5 A, dropout 2 V at 1 A, short-circuit\n"
         "*   current 2.1 A, peak output current 2.4 A. Assumed: quiescent current 5 mA\n"
         "*   (the table gives 8 mA max), dropout split as 1.6 V + 0.4 ohm.")
_7812 = ("Texas Instruments LM340/LM7812 datasheet (SNOSBT0L), LM7812 table\n"
         "* (VI = 19 V, TJ = 25 C, typical): VO 12 V, line regulation 4 mV for 14.5-30 V,\n"
         "*   load regulation 12 mV for 5 mA-1.5 A, dropout 2 V at 1 A, short-circuit\n"
         "*   current 1.5 A, peak output current 2.4 A. Assumed: quiescent current 5 mA\n"
         "*   (8 mA max), dropout split as 1.6 V + 0.4 ohm.")
_7815 = ("Texas Instruments LM340/LM7815 datasheet (SNOSBT0L), LM7815 table\n"
         "* (VI = 23 V, TJ = 25 C, typical): VO 15 V, line regulation 4 mV, load\n"
         "*   regulation 12 mV for 5 mA-1.5 A, dropout 2 V at 1 A, short-circuit current\n"
         "*   1.2 A, peak output current 2.4 A. Assumed: quiescent current 5 mA (8 mA max),\n"
         "*   dropout split as 1.6 V + 0.4 ohm.")
_79 = ("Texas Instruments LM79xx datasheet (SNOSBQ7C), LM79{v:02d} table (IOUT = 500 mA,\n"
       "* TJ = 25 C, typical): VO -{v} V, line regulation {line} mV, load regulation 15 mV\n"
       "*   for 5 mA-1.5 A, quiescent current {iq} mA, dropout 1.1 V at 1 A, peak output\n"
       "*   current 2.2 A. Assumed: dropout split as 0.8 V + 0.3 ohm, no current foldback.")
_1117 = ("Advanced Monolithic Systems AMS1117 datasheet, Electrical Characteristics\n"
         "* (TJ = 25 C, typical): VOUT {v} V, line regulation {line} mV for 1.5-12 V of\n"
         "*   VIN - VOUT, load regulation {load} mV for 0-0.8 A, dropout 1.1 V at 0.8 A\n"
         "*   (VOUT down 1 %), current limit 1.1 A at VIN - VOUT = 1.5 V, quiescent current\n"
         "*   5 mA. Assumed: dropout slope 0.143 ohm (as the LM1117 class).")

REGULATORS = [
    dict(name="LM7805", desc="LM7805-class 1.5 A positive fixed regulator, 5 V", source=_7805, s=1,
         vout=5, g=150, kline="0.24m", vnom=10, vdo=1.6, rdo=0.4, ipk=2.4, kf=0.06, vk=5, iq="5m"),
    dict(name="LM7812", desc="LM7812-class 1.5 A positive fixed regulator, 12 V", source=_7812, s=1,
         vout=12, g=125, kline="0.26m", vnom=19, vdo=1.6, rdo=0.4, ipk=2.4, kf=0.06, vk=5, iq="5m"),
    dict(name="LM7815", desc="LM7815-class 1.5 A positive fixed regulator, 15 V", source=_7815, s=1,
         vout=15, g=125, kline="0.3m", vnom=23, vdo=1.6, rdo=0.4, ipk=2.4, kf=0.06, vk=5, iq="5m"),
    dict(name="LM7905", desc="LM7905-class 1.5 A negative fixed regulator, -5 V",
         source=_79.format(v=5, line=8, iq=1), s=-1,
         vout=5, g=100, kline="0.44m", vnom=10, vdo=0.8, rdo=0.3, ipk=2.2, kf=0, vk=5, iq="1m"),
    dict(name="LM7912", desc="LM7912-class 1.5 A negative fixed regulator, -12 V",
         source=_79.format(v=12, line=5, iq=1.5), s=-1,
         vout=12, g=100, kline="0.32m", vnom=19, vdo=0.8, rdo=0.3, ipk=2.2, kf=0, vk=5, iq="1.5m"),
    dict(name="LM7915", desc="LM7915-class 1.5 A negative fixed regulator, -15 V",
         source=_79.format(v=15, line=5, iq=1.5), s=-1,
         vout=15, g=100, kline="0.4m", vnom=23, vdo=0.8, rdo=0.3, ipk=2.2, kf=0, vk=5, iq="1.5m"),
    dict(name="AMS1117-3.3", desc="AMS1117-class 1 A low-dropout regulator, fixed 3.3 V",
         source=_1117.format(v=3.3, line=0.5, load=3), s=1,
         vout=3.3, g=267, kline="0.05m", vnom=4.8, vdo=0.986, rdo=0.143, ipk=1.1, kf=0, vk=5, iq="5m"),
    dict(name="AMS1117-5.0", desc="AMS1117-class 1 A low-dropout regulator, fixed 5.0 V",
         source=_1117.format(v=5.0, line=0.5, load=5), s=1,
         vout=5, g=160, kline="0.05m", vnom=6.5, vdo=0.986, rdo=0.143, ipk=1.1, kf=0, vk=5, iq="5m"),
]


def write_regulator(r):
    if r["s"] > 0:
        nodes = dict(vi="V(in,gnd)", vo="V(out,gnd)", vd="V(in,out)", bp="in out", bq="in gnd")
    else:
        nodes = dict(vi="V(gnd,in)", vo="V(gnd,out)", vd="V(out,in)", bp="out in", bq="gnd in")
    text = REG_TEXT.format(lic=LICENSE.replace("macromodel", "model"), **nodes, **r)
    (SUB / f"{r['name']}.sub").write_text(text)


# ---------------------------------------------------------------- shunt references
SHUNT_TEXT = """\
* TurboSpice {name}: LM4040-class {vz} V precision micropower shunt reference, behavioural.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: Texas Instruments LM4040 datasheet (SLOS456Q), LM4040C/D {code}I table
* (TA = 25 C, typical): VZ {vz} V at IZ = 100 uA, minimum cathode current {izmin} uA,
*   VZ change {dv1} mV for IZ,min-1 mA and {dv2} mV for 1-15 mA, dynamic impedance
*   {zz} ohm at 1 mA (120 Hz).
* The impedance is the DC slope Rz (fitted to the 1-15 mA change) at all
* frequencies, so it is below the 120 Hz typical; it stays inside the limit.
* Model: the internal circuits draw Ib once the cathode is near VZ; above that a
*   smooth shunt (softplus of width Vk) with slope resistance Rz holds VZ; a diode
*   conducts in the forward direction.
* Not modelled: noise, temperature drift, the response to large capacitive loads.
*
* Pins: K A (cathode +, anode -)
.subckt {name} k a params: Vz={vz} Rz={rz} Vk=30u Ib={ib}
Bb k a I=Ib*0.5*(1+tanh((V(k,a)-0.9*Vz)/(0.03*Vz)))
Bsh k a I=(max(V(k,a)-Vz-60u,0)+Vk*ln(1+exp(-abs(V(k,a)-Vz-60u)/Vk)))/Rz
Rl k a 100Meg
Ck k a 100p
D1 a k {dname}_DF
.model {dname}_DF D(Is=1e-14 Rs=0.5)
.ends {name}
"""

SHUNTS = [
    dict(name="LM4040-2.5", dname="LM4040_25", vz="2.5", code="25", izmin=45, dv1=0.3, dv2=2.5, zz=0.3,
         rz=0.18, ib="40u"),
    dict(name="LM4040-4.1", dname="LM4040_41", vz="4.096", code="41", izmin=50, dv1=0.5, dv2=3, zz=0.5,
         rz=0.21, ib="45u"),
    dict(name="LM4040-5.0", dname="LM4040_50", vz="5", code="50", izmin=65, dv1=0.5, dv2=3.5, zz=0.5,
         rz=0.25, ib="60u"),
]


def write_shunt(r):
    text = SHUNT_TEXT.format(lic=LICENSE.replace("macromodel", "model"), **r)
    (SUB / f"{r['name']}.sub").write_text(text)


# ---------------------------------------------------------------- Hall-effect sensors
#
# The magnetic flux density is an input pin, B, read as a voltage: 1 V = 1 mT
# (10 G), positive for a south pole facing the marked side (TI's convention).
# B draws no current.
HALL_LIN_TEXT = """\
* TurboSpice {name}: DRV5055-class ratiometric linear Hall-effect sensor,
* {s5} mV/mT at VCC = 5 V, behavioural.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: Texas Instruments DRV5055 datasheet (SBAS640C), Electrical and Magnetic
* Characteristics (TA = 25 C, typical): quiescent output VCC/2 (2.5 V at 5 V,
*   1.65 V at 3.3 V), sensitivity {s5} mV/mT at VCC = 5 V and {s33} mV/mT at 3.3 V
*   (-> S = {s5} mV/mT * (VCC/5 V)^1.23), linear output range 0.2 V to VCC - 0.2 V,
*   sensing bandwidth 20 kHz, ICC 3 mA at 5 V and 2 mA at 3.3 V (-> 0.6 mA/V),
*   input-referred noise density 130 nT/rtHz at 5 V.
* Assumed (no table): output resistance 10 ohm, output current limit 5 mA.
* Not modelled: power-on time, temperature compensation (STC), offset drift,
*   the noise increase at 3.3 V.
*
* Pins: VCC OUT GND B (B: the field in mT as a voltage to ground, 1 V = 1 mT)
.subckt {name} vcc out gnd b params: S5={s5}m Ro=10 Isc=5m
Rb b gnd 1G
* field noise 130 nT/rtHz: thermal noise of Rn ({rn:.4g} ohm), added to B (1 V = 1 mT)
Rn nz 0 {rn:.6g}
* (buffered: LTspice drops the noise of a resistor whose node only B-sources read)
Enz nzb 0 nz 0 1
* sensing bandwidth 20 kHz (single pole), on the field
Bf 0 bf I=(V(b,gnd)+V(nzb))*1m
Rf bf 0 1k
Cf bf 0 {{1/(2*pi*20k*1k)}}
* ratiometric output: VCC/2 + S*B, clamped near the rails
Bt t 0 V=V(gnd)+min(max(V(vcc,gnd)/2+S5*(max(V(vcc,gnd),0.1)/5)**1.23*V(bf),0.05),max(V(vcc,gnd)-0.05,0.1))
Bo gnd out I=limit((V(t)-V(out))/Ro,-Isc,Isc)
Bsup vcc gnd I=max(limit((V(t)-V(out))/Ro,-Isc,Isc),0)
Bq vcc gnd I=0.6m*max(V(vcc,gnd),0)
Cout out gnd 10p
Rout out gnd 100Meg
.ends {name}
"""

HALL_LIN = [dict(name=f"DRV5055A{k}", s5=s5, s33=s33)
            for k, s5, s33 in ((1, 100, 60), (2, 50, 30), (3, 25, 15), (4, 12.5, 7.5))]

HALL_SW_TEXT = """\
* TurboSpice {name}: DRV5023-class unipolar Hall-effect switch with open-drain
* output, BOP {bop} mT / BRP {brp} mT, behavioural.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: Texas Instruments DRV5023 datasheet (SLIS151G), Electrical, Switching and
* Magnetic Characteristics ({ver} version, typical): BOP {bop} mT, BRP {brp} mT
*   (the output turns on, pulling low, when B rises above BOP and releases below
*   BRP), bandwidth 30 kHz, output delay 13 us (B stepped 10 mT past the
*   thresholds in 1 us), open-drain rDS(on) 22 ohm (VCC = 3.3 V, 10 mA),
*   overcurrent limit 30 mA, rise 200 ns and fall 31 ns (1k, 50 pF), ICC 2.7 mA.
* Structure: B through a 30 kHz single pole into an LTspice-compatible SCHMITT
*   A-device (thresholds and delay), which switches the open-drain output.
* Not modelled: power-on time, reverse supply, leakage.
*
* Pins: VCC OUT GND B (B: the field in mT as a voltage to ground, 1 V = 1 mT)
.subckt {name} vcc out gnd b params: Bop={bop} Brp={brp} Td=9u Ron=22 Iocp=30m Icc=2.7m
Rb b gnd 1G
* 30 kHz field bandwidth
Bf 0 bf I=V(b,gnd)*1m
Rf bf 0 1k
Cf bf 0 {{1/(2*pi*30k*1k)}}
* switching point with hysteresis and the output delay
A1 bf 0 0 0 0 0 y 0 SCHMITT Vhigh=1 Vlow=0 Vt={{(Bop+Brp)/2}} Vh={{(Bop-Brp)/2}} Td={{Td}} Trise=20n
* open-drain output (on = low), current-limited; on only with VCC above 2.2 V
Bo out gnd I=V(y)*0.5*(1+tanh((V(vcc,gnd)-2.2)/0.1))*min(V(out,gnd)/Ron,Iocp)
Rlk out gnd 100Meg
Cout out gnd 5p
Bq vcc gnd I=Icc*0.5*(1+tanh((V(vcc,gnd)-2.2)/0.1))
.ends {name}
"""

HALL_SW = [dict(name=f"DRV5023{v}", ver=v, bop=bop, brp=brp)
           for v, bop, brp in (("FA", 3.5, 2), ("AJ", 6.9, 3.2), ("BI", 14.5, 6))]


def write_halls():
    for h in HALL_LIN:
        rn = (130e-6) ** 2 / FOURKT    # 130 nT/rtHz = 130 uV/rtHz at 1 V/mT
        (SUB / f"{h['name']}.sub").write_text(HALL_LIN_TEXT.format(lic=LICENSE, rn=rn, **h))
    for h in HALL_SW:
        (SUB / f"{h['name']}.sub").write_text(HALL_SW_TEXT.format(lic=LICENSE, **h))


# ---------------------------------------------------------------- 74LVC single gates
#
# The TurboSpice 74HC structure (library/sub/74HC04.sub): inputs normalised to
# V(in)/V(VCC) so thresholds track the supply, an LTspice-compatible A-device
# for the logic and the delay, a push-pull output with separate pull-up and
# pull-down resistances drawing from VCC. LVC differences: the inputs are 5.5 V
# tolerant (a clamp diode to GND only, none to VCC), and the outputs are
# 24 mA-class.
LVC_SRC = ("Texas Instruments SN74LVC1G{num} datasheet ({doc}), Electrical and Switching\n"
           "* Characteristics: VOH 2.3 V min at IOH = -24 mA and VOL 0.55 V max at 24 mA\n"
           "*   (VCC = 3 V), input capacitance 3.5 pF, ICC 10 uA max, inputs 5.5 V tolerant;\n"
           "*   tpd {tmin}-{tmax} ns at VCC = 3.3 V, CL = 15 pF (the datasheet gives only limits).\n"
           "* Assumed (no typical in the tables): output resistances at 60 % of the limits\n"
           "*   (Rp = 18 ohm, Rn = 13 ohm), delay set to the middle of the tpd window at 3.3 V,\n"
           "*   switching threshold 0.45*VCC.")

LVC_GATES = [
    dict(num="00", doc="SCES212AC", fn="AND", inv=True, n=2, tmin=0.8, tmax=3.8,
         desc="single 2-input NAND gate"),
    dict(num="04", doc="SCES214AF", fn="BUF", inv=True, n=1, tmin=0.7, tmax=3.3, desc="single inverter"),
    dict(num="08", doc="SCES217AA", fn="AND", inv=False, n=2, tmin=0.8, tmax=3.6,
         desc="single 2-input AND gate"),
    dict(num="32", doc="SCES219W", fn="OR", inv=False, n=2, tmin=0.9, tmax=3.6,
         desc="single 2-input OR gate"),
    dict(num="14", doc="SCES218AA", fn="SCHMITT", inv=True, n=1, tmin=1.5, tmax=4.6,
         desc="single Schmitt-trigger inverter (VT+ 1.5-1.87 V, VT- 0.84-1.14 V at VCC = 3 V; "
              "thresholds 0.562*VCC and 0.330*VCC)"),
]

LVC_TEXT = """\
* TurboSpice {name}: low-voltage CMOS {desc}, 1.65-5.5 V.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: {src}
* Not modelled: supply-dependent delay (fitted at 3.3 V), output current
* saturation, ICC and dynamic (CPD) supply current, Ioff partial power-down.
*
* Pins: {pins} Y VCC GND
.subckt {name} {ports} y vcc gnd params: Td={td}n Tr=1n Rp=18 Rn=13{extra}
{norm}A1 {aslots} {fn} Vhigh=1 Vlow=0{schmitt} Td={{Td}} Trise={{Tr}}
Bup vcc y I=V(l)*V(vcc,y)/Rp
Bdn y gnd I=(1-V(l))*V(y,gnd)/Rn
{caps}D1 y vcc {mname}_DIN
D2 gnd y {mname}_DIN
.model {mname}_DIN D(Is=1e-15 Rs=10)
.ends {name}
"""


def write_lvc(gate):
    name = f"74LVC1G{gate['num']}"
    mname = f"LVC1G{gate['num']}"
    ins = ["a", "b"][: gate["n"]]
    norm = "".join(f"Bn{i} n{i} 0 V=V({i},gnd)/max(V(vcc,gnd),0.5)\n" for i in ins)
    slots = [f"n{i}" for i in ins] + ["0"] * (5 - len(ins))
    out = ["l", "0"] if gate["inv"] else ["0", "l"]
    aslots = " ".join(slots + out + ["0"])
    schmitt = " Vt={Vt} Vh={Vh}" if gate["fn"] == "SCHMITT" else ""
    extra = " Vt=0.446 Vh=0.116" if gate["fn"] == "SCHMITT" else ""
    if gate["fn"] != "SCHMITT":
        norm = norm.replace("/max(V(vcc,gnd),0.5)", "/max(V(vcc,gnd),0.5)/0.9")  # threshold 0.45*VCC
    caps = "".join(f"Ci{i} {i} gnd 3.5p\nDc{i} gnd {i} {mname}_DIN\n" for i in ins)
    td = round((gate["tmin"] + gate["tmax"]) / 2 - 0.5, 2)
    text = LVC_TEXT.format(name=name, desc=gate["desc"], lic=LICENSE,
                           src=LVC_SRC.format(**gate), pins=" ".join(i.upper() for i in ins),
                           ports=" ".join(ins), td=td, extra=extra, norm=norm, aslots=aslots,
                           fn=gate["fn"], schmitt=schmitt, caps=caps, mname=mname)
    (SUB / f"{name}.sub").write_text(text)


LVC74_TEXT = """\
* TurboSpice 74LVC1G74: low-voltage CMOS positive-edge D flip-flop with
* active-low preset and clear, 1.65-5.5 V.
{lic}
* Generated by library/tools/gen_ics.py; edit the table there.
*
* Source: Texas Instruments SN74LVC1G74 datasheet (SCES794G), Timing Requirements
* and Switching Characteristics (VCC = 3.3 V): tpd CLK -> Q 2.2-5.9 ns, PRE or
*   CLR -> Q 2.6-6.2 ns, fmax 175 MHz, setup 1.3 ns, hold 1.2 ns; outputs as the
*   SN74LVC1G04 (24 mA class), inputs 5.5 V tolerant, 3.5 pF.
* Assumed (no typical in the tables): delay set to the middle of the window,
*   output resistances 18/13 ohm, switching threshold 0.45*VCC.
* Structure: as the TurboSpice 74HC74 (normalised inputs, an LTspice-compatible
* DFLOP A-device, push-pull outputs from VCC).
* Not modelled: setup and hold violations (the A-device hold time equals Td),
* supply-dependent delay.
*
* Pins: D CLK PRE CLR Q QN VCC GND (PRE and CLR active low)
.subckt 74LVC1G74 d clk pre clr q qn vcc gnd params: Td=3.5n Tr=1n Rp=18 Rn=13
Bnd nd 0 V=V(d,gnd)/max(V(vcc,gnd),0.5)/0.9
Bnc nc 0 V=V(clk,gnd)/max(V(vcc,gnd),0.5)/0.9
Bns ns 0 V=1-V(pre,gnd)/max(V(vcc,gnd),0.5)/0.9
Bnr nr 0 V=1-V(clr,gnd)/max(V(vcc,gnd),0.5)/0.9
A1 nd 0 nc ns nr lqn lq 0 DFLOP Vhigh=1 Vlow=0 Td={{Td}} Trise={{Tr}}
Bupq vcc q I=V(lq)*V(vcc,q)/Rp
Bdnq q gnd I=(1-V(lq))*V(q,gnd)/Rn
Bupn vcc qn I=V(lqn)*V(vcc,qn)/Rp
Bdnn qn gnd I=(1-V(lqn))*V(qn,gnd)/Rn
Cid d gnd 3.5p
Cic clk gnd 3.5p
Cip pre gnd 3.5p
Cir clr gnd 3.5p
D1 gnd d LVC1G74_DIN
D2 gnd clk LVC1G74_DIN
D3 gnd pre LVC1G74_DIN
D4 gnd clr LVC1G74_DIN
D5 q vcc LVC1G74_DIN
D6 gnd q LVC1G74_DIN
D7 qn vcc LVC1G74_DIN
D8 gnd qn LVC1G74_DIN
.model LVC1G74_DIN D(Is=1e-15 Rs=10)
.ends 74LVC1G74
"""


def main():
    for gate in LVC_GATES:
        write_lvc(gate)
    (SUB / "74LVC1G74.sub").write_text(LVC74_TEXT.format(lic=LICENSE))
    write_halls()
    for r in REGULATORS:
        write_regulator(r)
    for r in SHUNTS:
        write_shunt(r)
    for o in OPAMPS:
        write_opamp(o)
    for c in COMPARATORS:
        write_comparator(c)
    for a in INAMPS:
        write_inamp(a)
    for c in CSAS:
        write_csa(c)
    import ic_symbols
    ic_symbols.main()


if __name__ == "__main__":
    main()
