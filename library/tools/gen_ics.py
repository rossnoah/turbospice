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
]

OPAMP_BODY = """\
.param gm={{Aol/1Meg}} Cc={{gm/(2*pi*GBW)}} Isr={{SR*Cc}}
.param Vdc={{0.05*0.025865*ln(Isr/1e-12)}} Cp2={{1/(2*pi*F2*1k)}}
* input: offset at In+, bias and offset currents, differential R and C
Vos ip inp {{Vos}}
Ibp ip 0 {{Ib+Ios/2}}
Ibn inn 0 {{Ib-Ios/2}}
Rin ip inn {{Rin}}
Cin ip inn {{Cin+1e-18}}
* mid-supply reference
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
        f".subckt {name} inp inn vcc vee out params: {params}\n"
        + OPAMP_BODY.format(name=name)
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
]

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
By y 0 V=0.5*(1+tanh(12*(V(x)-0.5)))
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
        f".subckt {name} inp inn vcc vee out params: {c['p']}\n"
        + COMP_BODY.format(name=name, drive=c["drive"], out=c["out"])
        + f".ends {name}\n"
    )
    (SUB / f"{name}.sub").write_text(text)


def main():
    for o in OPAMPS:
        write_opamp(o)
    for c in COMPARATORS:
        write_comparator(c)
    import ic_symbols
    ic_symbols.main()


if __name__ == "__main__":
    main()
