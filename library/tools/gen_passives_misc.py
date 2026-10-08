#!/usr/bin/env python3
"""Generate the passives/misc symbols, the passive component databases and
the conformance copies of the passives/misc model files.

* library/sym/ and library/sym-iec/: the LTspice-compatible primitive and
  generic symbols that were still missing (pin names, positions, SpiceOrder
  and netlisting attributes match LTspice's symbols of the same name; the
  artwork is our own), plus our own symbols for the part models in
  library/sub (folder Passives/).
* library/cmp/standard.cap/.ind/.bead/.res: the passive pickers' databases,
  written in LTspice's MFC CArchive record format
  (re/docs/formats/component-db.md section 3), with our own entries.
* conformance/circuits/library/: copies of the model files the library
  test circuits include (the oracle only sees files next to a circuit).

Run: python3 library/tools/gen_passives_misc.py
"""
import shutil
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LIB = HERE.parent
ROOT = LIB.parent
sys.argv = sys.argv[:1]          # gen_primitives reads --iec from argv at import
import gen_primitives as gp  # noqa: E402

class Sym(gp.Sym):
    def save(self, name):
        """As gen_primitives, but UTF-8 when a name is not ASCII (fraprobe's
        en-dash pin names; our symbol reader accepts UTF-8)."""
        lines = ["Version 4", f"SymbolType {self.kind}"] + self.g + self.t + self.w + self.a + self.p
        path = gp.OUT / f"{name}.asy"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(("\r\n".join(lines) + "\r\n").encode("utf-8"))


gp.Sym = Sym          # gp.mesfet() builds its symbol with gp.Sym
STYLE = "ansi"


def out_dirs():
    return [("ansi", LIB / "sym"), ("iec", LIB / "sym-iec")]


def zigzag_or_box(s, x, y0, y1):
    """Resistive body between y0 and y1 centred on x (ANSI zigzag or IEC box)."""
    if STYLE == "iec":
        s.rect(x - 9, y0, x + 9, y1)
        return
    n = 6
    step = (y1 - y0) / n
    pts = [(x, y0)]
    for k in range(n):
        pts.append((x + (9 if k % 2 == 0 else -9), round(y0 + step * (k + 0.5))))
    pts.append((x, y1))
    s.poly(*pts)


def two_pin(s, x, top, bot, b0, b1):
    s.line(x, top, x, b0).line(x, b1, x, bot)


def model_attrs(s, value, modelfile, desc, spiceline=None):
    s.attr("Prefix", "X").attr("Value", value)
    if spiceline:
        s.attr("SpiceLine", spiceline)
    s.attr("ModelFile", modelfile).attr("Description", desc)


# ------------------------------------------------- LTspice-compatible primitives
def ferrite_bead(name, alt):
    s = Sym("BLOCK")
    s.line(0, -32, 0, -16).line(0, 16, 0, 32)
    if alt:
        s.rect(-8, -16, 8, 16).line(-12, -8, 12, 8)
    else:
        s.rect(-10, -16, 10, 16)
        s.line(-10, -16, 10, 16)
    s.win(0, 16, -24).win(3, 16, 24)
    s.attr("Prefix", "L_Ferrite_Bead")
    s.attr("Description", "Ferrite bead (an inductor with Rser/Rpar/Cpar from the bead database)")
    s.pin(0, -32, "A", 1).pin(0, 32, "B", 2)
    s.save(name)


def npn3():
    # Same connections as npn; drawn without the envelope circle.
    s = Sym()
    s.line(0, 48, 24, 48).line(24, 20, 24, 76)
    s.line(24, 36, 64, 12).line(64, 12, 64, 0)
    s.line(24, 60, 64, 84).line(64, 84, 64, 96)
    s.poly((50, 68), (60, 79), (46, 79))
    s.win(0, 72, 28).win(3, 72, 64)
    s.attr("Value", "NPN").attr("Prefix", "QN").attr("Description", "NPN bipolar transistor (no envelope)")
    s.pin(64, 0, "C", 1).pin(0, 48, "B", 2).pin(64, 96, "E", 3)
    s.save("npn3")


def fra():
    s = Sym()
    s.rect(-32, -48, 32, -16)
    s.line(0, -64, 0, -48).line(0, -16, 0, 0)
    s.text(0, -32, "Center", "FRA", 1)
    s.win(0, 40, -40)
    s.attr("Prefix", "@").attr("Description", "Frequency response analyzer injection source (.fra)")
    s.pin(0, -64, "OUT", 1).pin(0, 0, "IN", 2)
    s.save("fra")


def fraprobe():
    s = Sym()
    s.rect(-32, -96, 32, 0)
    s.line(-48, -80, -32, -80).line(-48, -16, -32, -16).line(32, -80, 48, -80).line(32, -16, 48, -16)
    s.text(0, -48, "Center", "PROBE", 1)
    s.win(0, 0, -104, "Bottom")
    s.attr("Prefix", "&").attr("Description", "Frequency response probe (.fra)")
    s.pin(48, -80, "O+", 1, "RIGHT", 8).pin(48, -16, "O–", 2, "RIGHT", 8)
    s.pin(-48, -80, "I+", 3, "LEFT", 8).pin(-48, -16, "I–", 4, "LEFT", 8)
    s.save("fraprobe")


def battery(name, top, bot, cells):
    s = Sym()
    mid = (top + bot) // 2
    h = 8 * cells
    y = mid - h
    s.line(0, top, 0, y)
    for k in range(cells):
        s.line(-16, y, 16, y).line(-8, y + 6, 8, y + 6)
        if k < cells - 1:
            s.line(0, y + 6, 0, y + 16)
        y += 16
    s.line(0, y - 10, 0, bot)
    s.line(12, top + 8, 20, top + 8).line(16, top + 4, 16, top + 12)
    s.win(0, 24, mid - 16).win(3, 24, mid + 24)
    s.attr("Value", "V").attr("Prefix", "V").attr("Description", "Battery: an independent voltage source")
    s.pin(0, top, "+", 1).pin(0, bot, "-", 2)
    s.save(name)


def signal():
    s = Sym()
    mid = gp.round_source(s, 16, 96)
    s.arc(-12, mid - 8, 0, mid + 8, 0, mid, -12, mid)
    s.arc(0, mid - 8, 12, mid + 8, 0, mid, 12, mid)
    s.win(0, 28, 24).win(3, 28, 92)
    s.attr("Value", "SINE(0 1 1K)").attr("Prefix", "V").attr("Description", "Signal source: an independent voltage source preset to a sine")
    s.pin(0, 16, "+", 1).pin(0, 96, "-", 2)
    s.save("Misc/signal")


def xtal():
    s = Sym()
    two_pin(s, 16, 0, 64, 18, 46)
    s.line(0, 18, 32, 18).line(0, 46, 32, 46)
    s.rect(4, 24, 28, 40)
    s.win(0, 36, 8).win(3, 36, 56)
    s.attr("Value", "C").attr("Prefix", "C")
    s.attr("Description", "Quartz crystal: a capacitor (C = motional C) with Lser, Rser and Cpar set")
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save("Misc/xtal")


def fixedind():
    s = Sym()
    two_pin(s, 16, 16, 96, 32, 80)
    for k in range(3):
        y = 32 + 16 * k
        s.arc(8, y, 24, y + 16, 16, y + 16, 16, y)
    s.line(0, 32, 0, 80)
    s.win(0, 32, 40).win(3, 32, 76)
    s.attr("Value", "L").attr("Prefix", "L").attr("Description", "Inductor whose value is fixed by the design (not editable)")
    s.attr("Def_Sub", "noedit")
    s.pin(16, 16, "A", 1).pin(16, 96, "B", 2)
    s.save("Misc/fixedind")


def euro_cap(name, polar):
    s = Sym()
    two_pin(s, 16, 0, 64, 28, 36)
    s.rect(0, 24, 32, 28)
    if polar:
        s.rect(0, 36, 32, 40)
        s.line(4, 12, 4, 20).line(0, 16, 8, 16)
    else:
        s.line(0, 36, 32, 36).line(0, 40, 32, 40)
    s.win(0, 36, 8).win(3, 36, 56)
    s.attr("Value", "C").attr("Prefix", "C").attr("Description", "Polarized capacitor (IEC style)" if polar else "Capacitor (IEC style)")
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save(name)


def euro_res():
    s = Sym()
    two_pin(s, 16, 16, 96, 32, 80)
    s.rect(8, 32, 24, 80)
    s.win(0, 32, 40).win(3, 32, 76)
    s.attr("Value", "R").attr("Prefix", "R").attr("Description", "Resistor (IEC box)")
    s.pin(16, 16, "A", 1).pin(16, 96, "B", 2)
    s.save("Misc/EuropeanResistor")


def poly_src(name, prefix, plus, minus, desc):
    s = Sym()
    top, bot = min(plus, minus), max(plus, minus)
    mid = gp.diamond(s, top, bot)
    s.text(0, mid, "Center", "P", 1)
    s.win(0, 28, top + 8).win(3, 28, bot - 4)
    s.attr("Value", "POLY()").attr("Prefix", prefix).attr("Description", desc)
    s.pin(0, plus, "+", 1).pin(0, minus, "-", 2)
    s.save(name)


def urc(name, top, bot):
    s = Sym()
    mid = (top + bot) // 2
    s.line(16, top, 16, mid - 20).line(16, mid + 20, 16, bot)
    s.rect(8, mid - 20, 24, mid + 20)
    s.line(-16, mid, -4, mid).line(-4, mid - 16, -4, mid + 16).line(2, mid - 16, 2, mid + 16)
    s.win(0, 32, mid - 16).win(3, 32, mid + 16)
    s.attr("Value", "URC").attr("Prefix", "U").attr("Description", "Uniform distributed RC line (supply a .model URC)")
    s.pin(16, top, "A", 1).pin(16, bot, "B", 2).pin(-16, mid, "C", 3)
    s.save(name)


def igbt(name, pol):
    s = gp.mesfet(name, f"{pol}IGBT", f"{'N' if pol == 'N' else 'P'}-channel IGBT symbol for a model you supply", ("C", "G", "E"))
    s.line(14, 24, 14, 80)
    if pol == "N":
        s.poly((40, 76), (48, 90), (34, 86))
    else:
        s.poly((32, 60), (40, 50), (42, 64))
    s.save(f"Misc/{name}")


def neonbulb():
    s = Sym()
    s.line(0, -48, 0, -14).line(0, 14, 0, 48)
    s.circle(-20, -20, 20, 20)
    s.line(-10, -14, 10, -14).line(-10, 14, 10, 14)
    s.circle(-12, -4, -8, 0).circle(6, 2, 10, 6)
    s.win(0, 24, -32).win(123, 24, 32)
    s.attr("Prefix", "X").attr("Value2", "Vstrike=100 Vhold=50").attr("SpiceModel", "neonbulb")
    s.attr("SpiceLine", "Zon=2K Ihold=200u").attr("SpiceLine2", "Tau=100u").attr("ModelFile", "neonbulb.sub")
    s.attr("Description", "Neon glow lamp (parameterized: strike/hold voltage, on-impedance, hold current)")
    s.pin(0, -48, "V+", 1).pin(0, 48, "V-", 2)
    s.save("Misc/neonbulb")


def xvaristor():
    s = Sym()
    two_pin(s, 16, 16, 96, 32, 80)
    s.rect(6, 32, 26, 80)
    s.poly((0, 88), (8, 88), (24, 24), (32, 24))
    s.win(0, 36, 40).win(3, 36, 76)
    s.attr("Value", "varistor").attr("Prefix", "X")
    s.attr("Description", "Varistor (MOV). Value 'varistor' uses the bundled parameterized model (Vn, alpha, C); or name your own subcircuit")
    s.pin(16, 16, "A", 1).pin(16, 96, "B", 2)
    s.save("Misc/xvaristor")


def diac():
    s = Sym()
    s.line(32, 0, 32, 20).line(32, 44, 32, 64)
    s.line(12, 20, 52, 20).line(12, 44, 52, 44)
    s.poly((14, 20), (26, 44), (38, 20)).poly((26, 44), (38, 20), (50, 44))
    s.win(0, 60, 16).win(3, 60, 48)
    s.attr("Value", "DIAC").attr("Prefix", "X").attr("Description", "Bidirectional trigger diode (DIAC) symbol for a subcircuit you supply")
    s.pin(32, 0, "+", 1).pin(32, 64, "-", 2)
    s.save("Misc/DIAC")


def scr():
    s = Sym()
    two_pin(s, 16, 0, 64, 20, 44)
    s.poly((2, 20), (30, 20), (16, 44), (2, 20))
    s.line(2, 44, 30, 44)
    s.line(-32, 64, -16, 64).line(-16, 64, 10, 44)
    s.win(0, 40, 16).win(3, 40, 48)
    s.attr("Value", "SCR").attr("Prefix", "X").attr("Description", "Thyristor (SCR) symbol for a subcircuit you supply")
    s.pin(16, 0, "A", 1).pin(-32, 64, "G", 2).pin(16, 64, "K", 3)
    s.save("Misc/SCR")


def triac():
    s = Sym()
    s.line(32, 0, 32, 20).line(32, 44, 32, 64)
    s.line(12, 20, 52, 20).line(12, 44, 52, 44)
    s.poly((14, 20), (26, 44), (38, 20)).poly((26, 44), (38, 20), (50, 44))
    s.line(-16, 64, 0, 64).line(0, 64, 18, 44)
    s.win(0, 60, 16).win(3, 60, 48)
    s.attr("Value", "TRIAC").attr("Prefix", "X").attr("Description", "TRIAC symbol for a subcircuit you supply")
    s.pin(32, 0, "MT2", 1).pin(-16, 64, "G", 2).pin(32, 64, "MT1", 3)
    s.save("Misc/TRIAC")


def tube(name, value, pins):
    s = Sym()
    s.circle(-40, -40, 40, 40)
    for x, y, n, o in pins:
        s.pin(x, y, n, o)
        # lead from the pin towards the envelope
        if abs(x) >= 40 and abs(y) < 40:
            s.line(x, y, 40 if x > 0 else -40, y)
        elif abs(y) >= 40:
            s.line(x, y, x, 40 if y > 0 else -40)
    s.line(-20, -24, 20, -24)                       # anode plate
    s.line(-24, 24, 20, 24).line(-24, 24, -24, 32)  # cathode
    for k, y in enumerate((-12, 0, 12)[: len(pins) - 2]):
        s.line(-20, y, 20, y, 2)                    # grids (dashed)
    s.win(0, 48, -32).win(3, 48, 32)
    s.attr("Value", value).attr("Prefix", "X").attr("Description", "Vacuum tube symbol for a subcircuit macromodel you supply")
    # pins were added first: re-order so graphics precede pins in the file
    s.save(name)


def dip(n, x):
    s = Sym()
    half = n // 2
    top, bot = -128, -96 + 64 * (half - 1) + 32
    s.rect(-x + 16, top, x - 16, bot)
    s.arc(-12, top - 12, 12, top + 12, 12, top, -12, top)
    for k in range(half):
        y = -96 + 64 * k
        s.line(-x, y, -x + 16, y).line(x - 16, y, x, y)
    s.win(0, 0, top - 8, "Bottom")
    s.attr("Prefix", "X").attr("Description", f"Generic {n}-pin DIP symbol for a subcircuit you supply")
    for k in range(half):
        y = -96 + 64 * k
        s.pin(-x, y, str(k + 1), k + 1, "LEFT", 8)
    for k in range(half):
        y = -96 + 64 * (half - 1 - k)
        s.pin(x, y, str(half + k + 1), half + k + 1, "RIGHT", 8)
    s.save(f"Misc/DIP{n}")


def dc_motor():
    s = Sym()
    s.rect(-128, -112, 160, 112)
    s.circle(-64, -40, 16, 40)
    s.text(-24, 0, "Center", "M", 3)
    s.line(16, 0, 64, 0).line(64, -8, 64, 8)
    s.line(-160, -48, -128, -48).line(-160, 48, -128, 48)
    for y in (-80, -48, -16, 16, 48, 80):
        s.line(160, y, 192, y)
    s.text(-120, -48, "Left", "VIN", 1).text(-120, 48, "Left", "GND", 1)
    for y, t in ((-80, "e_MID"), (-48, "m_MID"), (-16, "w"), (16, "angle"), (48, "torque"), (80, "back_EMF")):
        s.text(152, y, "Right", t, 1)
    s.win(0, 16, -120, "Bottom").win(3, 16, 120, "Top")
    s.attr("Prefix", "X").attr("Value", "DC_motor").attr("ModelFile", "DC_motor.lib")
    s.attr("SpiceLine", "R=0.5 L=1.5m Ke=0.05").attr("SpiceLine2", "J=250u B=0.1m")
    s.attr("Description", "Brushed DC motor: armature R, L, back-EMF constant Ke, inertia J, viscous friction B (bundled model)")
    s.pin(-160, -48, "VIN", 1, "LEFT", 8).pin(192, -80, "e_MID", 2, "RIGHT", 8).pin(192, 80, "back_EMF", 3, "RIGHT", 8)
    s.pin(192, 48, "torque", 4, "RIGHT", 8).pin(192, -48, "m_MID", 5, "RIGHT", 8).pin(192, -16, "w", 6, "RIGHT", 8)
    s.pin(192, 16, "angle", 7, "RIGHT", 8).pin(-160, 48, "GND", 8, "LEFT", 8)
    s.save("GeneralPurpose/Motor/DCMotor/DC_motor")


# ------------------------------------------------- our part symbols (Passives/)
def p_cap(name, value, mf, desc, polar=False):
    s = Sym()
    two_pin(s, 16, 0, 64, 26, 38)
    s.line(1, 26, 31, 26)
    if polar:
        s.arc(-4, 38, 36, 70, 33, 44, -1, 44)
        s.line(4, 12, 4, 20).line(0, 16, 8, 16)
    else:
        s.line(1, 38, 31, 38)
    s.rect(-4, 20, 36, 44)  # box marks "real part (model)"
    s.win(0, 40, 8).win(3, 40, 56)
    model_attrs(s, value, mf, desc)
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save(f"Passives/{name}")


def p_ind():
    s = Sym()
    two_pin(s, 16, 16, 96, 32, 80)
    for k in range(3):
        y = 32 + 16 * k
        s.arc(8, y, 24, y + 16, 16, y + 16, 16, y)
    s.line(30, 32, 30, 80).line(34, 32, 34, 80)     # core bars
    s.win(0, 40, 40).win(3, 40, 76)
    model_attrs(s, "XGL5050_103", "inductors.sub",
                "Power inductor with DCR, winding capacitance and saturation (library/sub/inductors.sub)")
    s.pin(16, 16, "A", 1).pin(16, 96, "B", 2)
    s.save("Passives/inductor_sat")


def p_bead():
    s = Sym()
    two_pin(s, 16, 0, 64, 16, 48)
    s.rect(6, 16, 26, 48)
    s.line(6, 24, 26, 24).line(6, 40, 26, 40)
    s.win(0, 36, 8).win(3, 36, 56)
    model_attrs(s, "BLM18PG221SN1", "beads.sub", "Chip ferrite bead, R-L-C impedance model (library/sub/beads.sub)")
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save("Passives/bead")


def coil(s, x, y0, loops, right):
    for k in range(loops):
        y = y0 + 16 * k
        if right:
            s.arc(x - 8, y, x + 8, y + 16, x, y + 16, x, y)
        else:
            s.arc(x - 8, y, x + 8, y + 16, x, y, x, y + 16)


def p_xfmr(name, value, desc, windings):
    """windings: list of (side, top_pin_y, bottom_pin_y, name1, name2)."""
    s = Sym()
    s.line(-4, -8, -4, max(w[2] for w in windings) + 8).line(4, -8, 4, max(w[2] for w in windings) + 8)
    order = 1
    for side, y1, y2, n1, n2 in windings:
        xl = -48 if side == "L" else 48
        xc = -16 if side == "L" else 16
        s.line(xl, y1, xc, y1).line(xc, y1, xc, y1 + 8)
        loops = (y2 - y1 - 16) // 16
        coil(s, xc, y1 + 8, loops, side == "L")
        s.line(xc, y1 + 8 + 16 * loops, xc, y2).line(xc, y2, xl, y2)
        s.circle(xc + (-14 if side == "L" else 10), y1 + 2, xc + (-10 if side == "L" else 14), y1 + 6)  # dot
        s.pin(xl, y1, n1, order).pin(xl, y2, n2, order + 1)
        order += 2
    s.win(0, 0, -16, "Bottom").win(3, 0, max(w[2] for w in windings) + 16, "Top")
    model_attrs(s, value, "transformers.sub", desc)
    # graphics must precede pins: rebuild order
    s.save(f"Passives/{name}")


def p_fuse(name, value, mf, desc, ptc=False):
    s = Sym()
    two_pin(s, 16, 0, 64, 16, 48)
    s.rect(8, 16, 24, 48)
    if ptc:
        s.poly((0, 56), (8, 56), (24, 8), (32, 8))
    else:
        s.line(16, 16, 16, 48)
    s.win(0, 36, 8).win(3, 36, 56)
    model_attrs(s, value, mf, desc)
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save(f"Passives/{name}")


def p_ntc():
    s = Sym()
    two_pin(s, 16, 16, 96, 32, 80)
    zigzag_or_box(s, 16, 32, 80)
    s.poly((0, 88), (8, 88), (32, 24))
    s.text(28, 88, "Left", "-t", 1)
    s.win(0, 36, 40).win(3, 36, 76)
    model_attrs(s, "NTCLE100E3103", "thermistors.sub",
                "NTC thermistor, beta model with self-heating (library/sub/thermistors.sub). SpiceLine Ta= sets the ambient", "Ta=25")
    s.pin(16, 16, "A", 1).pin(16, 96, "B", 2)
    s.save("Passives/thermistor_ntc")


def p_pot():
    s = Sym()
    two_pin(s, 16, 16, 96, 32, 80)
    zigzag_or_box(s, 16, 32, 80)
    s.line(-16, 64, 4, 56).poly((-2, 52), (6, 55), (0, 61))   # wiper arrow
    s.win(0, 36, 40).win(3, 36, 76)
    model_attrs(s, "potentiometer", "potentiometer.sub",
                "Potentiometer: R total, pos 0..1 (wiper at pin 1 .. pin 2), taper 0 linear / 1 audio", "R=10k pos=0.5 taper=0")
    s.pin(16, 16, "1", 1).pin(-16, 64, "W", 2).pin(16, 96, "2", 3)
    s.save("Passives/potentiometer")


def p_relay():
    s = Sym()
    s.rect(-48, 16, -16, 80)                         # coil
    s.line(-48, 32, -16, 64)
    s.line(-32, 0, -32, 16).line(-32, 80, -32, 96)
    s.line(-12, 48, 8, 48, 2)                        # mechanical link (dashed)
    s.line(32, 96, 32, 72).line(32, 72, 52, 32)      # blade from COM
    s.line(64, 16, 64, 28).line(56, 28, 64, 28)      # NO
    s.line(0, 16, 0, 28).line(0, 28, 16, 28)         # NC
    s.text(68, 28, "Left", "NO", 0).text(-4, 28, "Right", "NC", 0)
    s.win(0, 72, 72).win(3, 72, 104)
    model_attrs(s, "G5V_1_DC5", "relays.sub", "SPDT relay: coil A1-A2, contacts COM/NO/NC with pull-in/drop-out hysteresis (library/sub/relays.sub)")
    s.pin(-32, 0, "A1", 1).pin(-32, 96, "A2", 2).pin(32, 96, "COM", 3).pin(64, 16, "NO", 4).pin(0, 16, "NC", 5)
    s.save("Passives/relay_spdt")


def p_crystal():
    s = Sym()
    two_pin(s, 16, 0, 64, 18, 46)
    s.line(0, 18, 32, 18).line(0, 46, 32, 46)
    s.rect(4, 24, 28, 40)
    s.rect(-4, 12, 36, 52)
    s.win(0, 40, 8).win(3, 40, 56)
    model_attrs(s, "FC135_32K768", "resonators.sub", "Quartz crystal / ceramic resonator, BVD model (library/sub/resonators.sub)")
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save("Passives/crystal")


def p_speaker():
    s = Sym()
    s.line(0, 0, 0, 24).line(0, 72, 0, 96)
    s.line(0, 24, 8, 24).line(0, 72, 8, 72)
    s.rect(8, 24, 24, 72)
    s.poly((24, 24), (48, 0), (48, 96), (24, 72))
    s.text(-4, 12, "Right", "+", 1)
    s.win(0, 56, 32).win(3, 56, 64)
    model_attrs(s, "SPK_8R_WOOFER", "transducers.sub", "Loudspeaker from Thiele-Small parameters (library/sub/transducers.sub)")
    s.pin(0, 0, "+", 1).pin(0, 96, "-", 2)
    s.save("Passives/speaker")


def p_piezo():
    s = Sym()
    two_pin(s, 16, 0, 64, 20, 44)
    s.line(0, 20, 32, 20).line(0, 44, 32, 44)
    s.rect(4, 26, 28, 38)
    s.arc(-12, 16, 44, 48, 40, 18, 40, 46)
    s.win(0, 48, 8).win(3, 48, 56)
    model_attrs(s, "PIEZO_7BB_20_6", "transducers.sub", "Piezo diaphragm / buzzer, BVD model (library/sub/transducers.sub)")
    s.pin(16, 0, "+", 1).pin(16, 64, "-", 2)
    s.save("Passives/piezo")


def p_liion():
    s = Sym()
    s.line(0, 16, 0, 40).line(0, 70, 0, 96)
    s.line(-16, 40, 16, 40).line(-8, 46, 8, 46).line(0, 46, 0, 56)
    s.line(-16, 56, 16, 56).line(-8, 62, 8, 62).line(0, 62, 0, 70)
    s.rect(-24, 32, 24, 72)
    s.line(12, 20, 20, 20).line(16, 16, 16, 24)
    s.win(0, 32, 40).win(3, 32, 72)
    model_attrs(s, "NCR18650B", "battery.sub", "Li-ion cell: SOC-dependent OCV, R0 and an RC branch (library/sub/battery.sub). SpiceLine SOC0= sets the initial charge", "SOC0=1")
    s.pin(0, 16, "+", 1).pin(0, 96, "-", 2)
    s.save("Passives/battery_liion")


def p_solar():
    s = Sym()
    s.line(0, 0, 0, 24).line(0, 72, 0, 96)
    s.rect(-20, 24, 20, 72)
    s.line(-20, 48, 20, 48)
    s.poly((-44, 8), (-28, 24)).poly((-34, 22), (-28, 24), (-30, 18))
    s.poly((-44, 24), (-28, 40)).poly((-34, 38), (-28, 40), (-30, 34))
    s.text(8, 12, "Left", "+", 1)
    s.win(0, 28, 32).win(3, 28, 64)
    model_attrs(s, "SOLAR_36C_100W", "solar.sub", "Photovoltaic panel, single-diode model (library/sub/solar.sub). SpiceLine G= sets the irradiance in W/m^2", "G=1000")
    s.pin(0, 0, "+", 1).pin(0, 96, "-", 2)
    s.save("Passives/solar_panel")


def build_symbols():
    ferrite_bead("FerriteBead", False)
    ferrite_bead("FerriteBead2", True)
    npn3()
    fra()
    fraprobe()
    battery("Misc/battery", 16, 96, 2)
    battery("Misc/cell", 0, 64, 1)
    signal()
    xtal()
    fixedind()
    euro_cap("Misc/EuropeanCap", False)
    euro_cap("Misc/EuropeanPolcap", True)
    euro_res()
    poly_src("Misc/Epoly", "E", 16, 96, "Two-terminal voltage source for archaic POLY() controlled-source syntax")
    poly_src("Misc/Gpoly", "G", 96, 16, "Two-terminal current source for archaic POLY() controlled-source syntax")
    urc("Misc/urc", 16, 80)
    urc("Misc/urc2", 0, 64)
    igbt("PIGBT", "P")
    neonbulb()
    xvaristor()
    diac()
    scr()
    triac()
    tube("Misc/triode", "Triode", [(0, -48, "Plate", 1), (-48, 0, "Grid", 2), (-32, 48, "Cathode", 3)])
    tube("Misc/tetrode", "Tetrode", [(0, -48, "Anode", 1), (48, 0, "Screen", 2), (-48, 16, "Grid", 3), (-32, 64, "Cathode", 4)])
    tube("Misc/pentode", "Pentrode", [(-32, 64, "Cathode", 1), (-48, 16, "G1", 2), (48, 0, "G2", 3), (-48, -16, "G3", 4), (0, -64, "Anode", 5)])
    dip(8, 112)
    for n in (10, 14, 16, 20):
        dip(n, 144)
    dc_motor()
    # our part symbols
    p_cap("cap_dcbias", "GRM31CR71E106K", "capacitors.sub", "MLCC with DC-bias derating, ESR and ESL (library/sub/capacitors.sub)")
    p_cap("cap_film", "FILM_1U_63V", "capacitors.sub", "Film capacitor with ESR, ESL and leakage (library/sub/capacitors.sub)")
    p_cap("polcap_alu", "ALU_1000U_16V", "capacitors.sub", "Aluminium electrolytic with ESR, ESL and leakage (library/sub/capacitors.sub)", polar=True)
    p_ind()
    p_bead()
    p_xfmr("xfmr_1to1", "XFMR_GDT_1T1", "Two-winding transformer (1:1 gate drive by default; library/sub/transformers.sub)",
           [("L", 0, 96, "P1", "P2"), ("R", 0, 96, "S1", "S2")])
    p_xfmr("xfmr_mains", "XFMR_MAINS_230_12", "50/60 Hz mains transformer 230 V : 12 V, 10 VA (library/sub/transformers.sub)",
           [("L", 0, 128, "P1", "P2"), ("R", 32, 96, "S1", "S2")])
    p_xfmr("xfmr_3w", "XFMR_FLYBACK_3W", "Three-winding flyback transformer: primary, secondary, auxiliary (library/sub/transformers.sub)",
           [("L", 0, 128, "P1", "P2"), ("R", 0, 48, "S1", "S2"), ("R", 80, 128, "A1", "A2")])
    p_fuse("fuse", "FUSE_F1A", "protection.sub", "Fuse, I^2t thermal model that latches open (library/sub/protection.sub)")
    p_fuse("ptc_fuse", "MF_R050", "protection.sub", "Resettable PPTC fuse with self-heating (library/sub/protection.sub)", ptc=True)
    p_ntc()
    p_pot()
    p_relay()
    p_crystal()
    p_speaker()
    p_piezo()
    p_liion()
    p_solar()


def sort_sections(path):
    """Sym.save writes graphics, text, windows, attrs, pins in that order;
    the helpers above sometimes add pins first, which Sym already keeps
    separate, so nothing to do. Kept for clarity."""
    return path


def main_symbols():
    global STYLE
    for style, out in out_dirs():
        STYLE = style
        gp.STYLE = style
        gp.OUT = out
        build_symbols()


# ------------------------------------------------- component databases
class Archive:
    """MFC CArchive writer for C*Rec collections (component-db.md, section 3)."""

    def __init__(self, cls, records):
        self.b = bytearray()
        n = len(records)
        if n < 0xFFFF:
            self.b += struct.pack("<H", n)
        else:
            self.b += struct.pack("<HI", 0xFFFF, n)
        for k, (strings, floats) in enumerate(records):
            if k == 0:
                name = cls.encode("ascii")
                self.b += struct.pack("<HHH", 0xFFFF, 0, len(name)) + name
            else:
                self.b += struct.pack("<H", 0x8001)
            for s in strings:
                e = s.encode("cp1252")
                assert len(e) < 0xFF
                self.b += bytes([len(e)]) + e
            for f in floats:
                self.b += struct.pack("<f", f)


# Capacitors: (mfg, part, type, C, V, Irms, Rser, Lser). Our own entries,
# typical datasheet figures (see library/INDEX.md); 0 = not given.
CAPS = [
    ("Murata", "GRM188R71H104KA93", "X7R", 100e-9, 50, 0, 0.025, 0.6e-9),
    ("Murata", "GRM31CR71E106KA12", "X7R", 10e-6, 25, 0, 0.004, 1.0e-9),
    ("Murata", "GRM1885C1H102JA01", "C0G", 1e-9, 50, 0, 0.1, 0.5e-9),
    ("Murata", "GRM1885C1H103JA01", "C0G", 10e-9, 50, 0, 0.05, 0.5e-9),
    ("Murata", "GRM188R61E105KA12", "X5R", 1e-6, 25, 0, 0.01, 0.6e-9),
    ("Murata", "GRM21BR61E106KA73", "X5R", 10e-6, 25, 0, 0.005, 0.8e-9),
    ("Murata", "GRM32ER71H475KA88", "X7R", 4.7e-6, 50, 0, 0.004, 1.0e-9),
    ("Generic", "ALU_1000U_16V", "Al electrolytic", 1000e-6, 16, 1.9, 0.03, 15e-9),
    ("Generic", "ALU_470U_25V", "Al electrolytic", 470e-6, 25, 1.4, 0.05, 12e-9),
    ("Generic", "ALU_100U_50V", "Al electrolytic", 100e-6, 50, 0.6, 0.15, 10e-9),
    ("Generic", "ALU_10U_63V", "Al electrolytic", 10e-6, 63, 0.15, 1.0, 8e-9),
    ("Generic", "FILM_1U_63V", "Box", 1e-6, 63, 0, 0.015, 6e-9),
    ("Generic", "FILM_100N_63V", "Box", 100e-9, 63, 0, 0.03, 5e-9),
    ("Generic", "FILM_X2_470N_275VAC", "X2", 470e-9, 275, 0, 0.02, 10e-9),
]

# Inductors / beads: (mfg, part, L, Ipk, Rser, Rpar, Cpar)
INDS = [
    ("Coilcraft", "XGL5050-103", 10e-6, 4.9, 0.0305, 0, 8.8e-12),
    ("Coilcraft", "XAL5050-103", 10e-6, 4.9, 0.0409, 0, 11.3e-12),
    ("Generic", "IND_4U7_6A", 4.7e-6, 6.0, 0.015, 0, 5e-12),
    ("Generic", "IND_22U_3A", 22e-6, 3.0, 0.06, 0, 6e-12),
    ("Generic", "IND_47U_2A", 47e-6, 2.0, 0.12, 0, 7e-12),
    ("Generic", "IND_100U_1A", 100e-6, 1.0, 0.3, 0, 8e-12),
]
BEADS = [
    ("Murata", "BLM18PG221SN1", 0.47e-6, 1.4, 0.05, 290, 0.65e-12),
    ("Murata", "BLM18AG601SN1", 1.1e-6, 0.5, 0.25, 800, 0.6e-12),
]


def e96():
    """IEC 60063 E96 (1 %) significands."""
    return [x / 100 for x in (
        100, 102, 105, 107, 110, 113, 115, 118, 121, 124, 127, 130, 133, 137, 140, 143, 147, 150, 154, 158,
        162, 165, 169, 174, 178, 182, 187, 191, 196, 200, 205, 210, 215, 221, 226, 232, 237, 243, 249, 255,
        261, 267, 274, 280, 287, 294, 301, 309, 316, 324, 332, 340, 348, 357, 365, 374, 383, 392, 402, 412,
        422, 432, 442, 453, 464, 475, 487, 499, 511, 523, 536, 549, 562, 576, 590, 604, 619, 634, 649, 665,
        681, 698, 715, 732, 750, 768, 787, 806, 825, 845, 866, 887, 909, 931, 953, 976)]


def main_cmp():
    cmp = LIB / "cmp"
    caps = [((m, p, t), (c, v, irms, rs, 0.0, ls, 0.0)) for m, p, t, c, v, irms, rs, ls in CAPS]
    (cmp / "standard.cap").write_bytes(bytes(Archive("CCapacitorRec", caps).b))
    inds = [((m, p), (l, ipk, rs, rp, cp)) for m, p, l, ipk, rs, rp, cp in INDS]
    (cmp / "standard.ind").write_bytes(bytes(Archive("CInductorRec", inds).b))
    beads = [((m, p), (l, ipk, rs, rp, cp)) for m, p, l, ipk, rs, rp, cp in BEADS]
    (cmp / "standard.bead").write_bytes(bytes(Archive("CInductorRec", beads).b))
    res = []
    for dec in (10, 100, 1e3, 10e3, 100e3):
        for x in e96():
            res.append((("", ""), (round(x * dec, 6), 0.1, 0.01)))
    res.append((("", ""), (1e6, 0.1, 0.01)))
    (cmp / "standard.res").write_bytes(bytes(Archive("CResistorRec", res).b))


# ------------------------------------------------- conformance copies
MODEL_FILES = ["capacitors.sub", "inductors.sub", "transformers.sub", "beads.sub", "protection.sub",
               "varistor.sub", "thermistors.sub", "potentiometer.sub", "relays.sub", "resonators.sub",
               "transducers.sub", "battery.sub", "solar.sub", "DC_motor.lib", "neonbulb.sub"]


def main_copies():
    dst = ROOT / "conformance" / "circuits" / "library"
    for f in MODEL_FILES:
        shutil.copy(LIB / "sub" / f, dst / f)


if __name__ == "__main__":
    main_symbols()
    main_cmp()
    main_copies()
