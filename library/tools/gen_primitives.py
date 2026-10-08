#!/usr/bin/env python3
"""Generate turbo-spice's primitive symbols in library/sym/.

The artwork is our own. Pin positions, pin names, SpiceOrder, the Prefix and
the netlisting attributes match LTspice's standard symbols of the same name,
so existing .asc files connect and netlist the same way (interoperability
facts). Run: python3 library/tools/gen_primitives.py
"""
from pathlib import Path

import sys

# Symbol drawing style: "ansi" (American zigzag resistors, the LTspice look; default)
# or "iec" (box resistors). `--iec` writes the alternate set to library/sym-iec/.
STYLE = "iec" if "--iec" in sys.argv else "ansi"
OUT = Path(__file__).resolve().parent.parent / ("sym-iec" if STYLE == "iec" else "sym")


class Sym:
    def __init__(self, kind="CELL"):
        self.kind = kind
        self.g = []        # graphics
        self.t = []        # body text
        self.w = []        # attribute windows
        self.a = []        # attributes
        self.p = []        # pins

    def line(self, x1, y1, x2, y2, style=None):
        self.g.append(f"LINE Normal {x1} {y1} {x2} {y2}" + (f" {style}" if style is not None else ""))
        return self

    def poly(self, *pts):
        for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
            self.line(x1, y1, x2, y2)
        return self

    def rect(self, x1, y1, x2, y2):
        self.g.append(f"RECTANGLE Normal {x1} {y1} {x2} {y2}")
        return self

    def circle(self, x1, y1, x2, y2):
        self.g.append(f"CIRCLE Normal {x1} {y1} {x2} {y2}")
        return self

    def arc(self, x1, y1, x2, y2, sx, sy, ex, ey):
        self.g.append(f"ARC Normal {x1} {y1} {x2} {y2} {sx} {sy} {ex} {ey}")
        return self

    def text(self, x, y, just, s, size=2):
        self.t.append(f"TEXT {x} {y} {just} {size} {s}")
        return self

    def win(self, i, x, y, just="Left", size=2):
        self.w.append(f"WINDOW {i} {x} {y} {just} {size}")
        return self

    def attr(self, k, v):
        self.a.append(f"SYMATTR {k} {v}")
        return self

    def pin(self, x, y, name, order, just="NONE", off=0):
        self.p += [f"PIN {x} {y} {just} {off}", f"PINATTR PinName {name}", f"PINATTR SpiceOrder {order}"]
        return self

    def save(self, name):
        lines = ["Version 4", f"SymbolType {self.kind}"] + self.g + self.t + self.w + self.a + self.p
        path = OUT / f"{name}.asy"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(("\r\n".join(lines) + "\r\n").encode("ascii"))


def two_pin_v(s, top, bot, body_top, body_bot, x=16):
    """Vertical leads from the pins to a body."""
    s.line(x, top, x, body_top)
    s.line(x, body_bot, x, bot)


# ---------------------------------------------------------------- passives
def resistor(name, top, bot):
    s = Sym()
    mid = (top + bot) // 2
    if STYLE == "iec":
        two_pin_v(s, top, bot, mid - 22, mid + 22)
        s.rect(7, mid - 22, 25, mid + 22)          # IEC-style box
    else:
        # ANSI/American zigzag: six legs between the leads, peaks at x=16+-9
        y0, y1 = mid - 24, mid + 24
        two_pin_v(s, top, bot, y0, y1)
        pts = [(16, y0), (25, y0 + 4)]
        for k in range(1, 6):
            pts.append((7 if k % 2 else 25, y0 + 4 + 8 * k))
        pts.append((16, y1))
        for (xa, ya), (xb, yb) in zip(pts, pts[1:]):
            s.line(xa, ya, xb, yb)
    s.win(0, 32, mid - 18).win(3, 32, mid + 18)
    s.attr("Value", "R").attr("Prefix", "R").attr("Description", "Resistor")
    s.pin(16, top, "A", 1).pin(16, bot, "B", 2)
    s.save(name)


def capacitor(name, polar=False):
    s = Sym()
    two_pin_v(s, 0, 64, 26, 38)
    s.line(1, 26, 31, 26)
    if polar:
        s.arc(-4, 38, 36, 70, 33, 44, -1, 44)      # curved negative plate
        s.line(4, 12, 4, 20).line(0, 16, 8, 16)    # plus sign
    else:
        s.line(1, 38, 31, 38)
    s.win(0, 36, 8).win(3, 36, 56)
    s.attr("Value", "C").attr("Prefix", "C").attr("Description", "Polarized capacitor" if polar else "Capacitor")
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save(name)


def inductor(name, dot=False):
    s = Sym()
    two_pin_v(s, 16, 96, 32, 80)
    for k in range(3):                                # three loops
        y = 32 + 16 * k
        s.arc(8, y, 24, y + 16, 16, y + 16, 16, y)
    if dot:
        s.circle(-4, 30, 4, 38)
    s.win(0, 32, 40).win(3, 32, 76)
    s.attr("Value", "L").attr("Prefix", "L").attr("Description", "Inductor")
    s.pin(16, 16, "A", 1).pin(16, 96, "B", 2)
    s.save(name)


# ---------------------------------------------------------------- diodes
def diode(name, kind):
    s = Sym()
    two_pin_v(s, 0, 64, 22, 42)
    s.poly((2, 22), (30, 22), (16, 42), (2, 22))      # triangle, anode on top
    if kind == "schottky":
        s.poly((4, 46), (4, 42), (28, 42), (28, 38))
    elif kind == "zener":
        s.poly((0, 46), (4, 42), (28, 42), (32, 38))
    elif kind == "varactor":
        s.line(2, 42, 30, 42).line(2, 48, 30, 48)
    elif kind == "tvs":
        s.line(2, 42, 30, 42).poly((2, 62), (30, 62), (16, 42))
    else:
        s.line(2, 42, 30, 42)
    if kind == "led":
        s.poly((34, 26), (46, 18)).poly((40, 18), (46, 18), (44, 24))
        s.poly((34, 36), (46, 28)).poly((40, 28), (46, 28), (44, 34))
    s.win(0, 36, 0).win(3, 36, 56)
    desc = {"diode": "Diode", "schottky": "Schottky diode", "zener": "Zener diode", "led": "Light-emitting diode",
            "varactor": "Varactor diode", "tvs": "Transient voltage suppressor"}[kind]
    s.attr("Value", "D").attr("Prefix", "D").attr("Description", desc)
    s.pin(16, 0, "+", 1).pin(16, 64, "-", 2)
    s.save(name)


# ---------------------------------------------------------------- sources
def round_source(s, top, bot, r=22):
    mid = (top + bot) // 2
    s.line(0, top, 0, mid - r).line(0, mid + r, 0, bot)
    s.circle(-r, mid - r, r, mid + r)
    return mid


def voltage(name):
    s = Sym()
    mid = round_source(s, 16, 96)
    s.line(0, mid - 14, 0, mid - 6).line(-4, mid - 10, 4, mid - 10)   # +
    s.line(-4, mid + 10, 4, mid + 10)                                 # -
    s.win(0, 28, 24).win(3, 28, 92).win(123, 28, 120).win(39, 28, 148)   # AC (Value2) and Rser shown, as LTspice
    s.attr("Value", "V").attr("Prefix", "V").attr("Description", "Independent voltage source (DC, AC, PULSE, SINE, PWL, EXP, SFFM)")
    s.pin(0, 16, "+", 1).pin(0, 96, "-", 2)
    s.save(name)


def current(name, desc="Independent current source (DC, AC, PULSE, SINE, PWL, EXP, SFFM)", value="I", prefix="I", extra_windows=True):
    s = Sym()
    mid = round_source(s, 0, 80)
    s.line(0, mid - 12, 0, mid + 12).poly((-5, mid + 4), (0, mid + 12), (5, mid + 4))
    s.win(0, 28, 8).win(3, 28, 76)
    if extra_windows:
        s.win(123, 28, 104).win(39, 28, 132)   # AC (Value2) and Rser shown, as LTspice
    s.attr("Value", value).attr("Prefix", prefix).attr("Description", desc)
    s.pin(0, 0, "+", 1).pin(0, 80, "-", 2)
    s.save(name)


def diamond(s, top, bot, h=20):
    mid = (top + bot) // 2
    s.line(0, top, 0, mid - 24).line(0, mid + 24, 0, bot)
    s.poly((0, mid - 24), (h, mid), (0, mid + 24), (-h, mid), (0, mid - 24))
    return mid


def controlled(name, prefix, desc, pins, kind):
    s = Sym()
    top = min(y for x, y, *_ in pins if x == 0)
    bot = max(y for x, y, *_ in pins if x == 0)
    mid = diamond(s, top, bot)
    if kind == "v":
        s.line(0, mid - 14, 0, mid - 8).line(-3, mid - 11, 3, mid - 11).line(-3, mid + 11, 3, mid + 11)
    else:
        s.line(0, mid - 12, 0, mid + 12).poly((-4, mid + 6), (0, mid + 12), (4, mid + 6))
    ctl = [p for p in pins if p[0] != 0]
    for x, y, n, _ in ctl:
        s.line(x, y, x + 24, y)
        s.text(x + 28, y, "Left", "+" if n in ("P", "NC+") else "-", 1)
    s.win(0, 28, top + 8).win(3, 28, bot - 4)
    s.attr("Value", prefix).attr("Prefix", prefix).attr("Description", desc)
    for x, y, n, o in pins:
        s.pin(x, y, n, o)
    s.save(name)


def behavioral(name, kind):
    s = Sym()
    if kind == "v":
        mid = round_source(s, 16, 96)
        s.text(0, mid, "Center", "B")
        s.line(-4, mid - 16, 4, mid - 16).line(0, mid - 20, 0, mid - 12)
        s.win(0, 28, 24).win(3, 28, 92)
        s.attr("Value", "V=F(...)").attr("Prefix", "B").attr("Description", "Behavioral voltage source")
        s.pin(0, 16, "+", 1).pin(0, 96, "-", 2)
    else:
        top, bot = (0, 80) if kind == "i" else (80, 0)
        mid = diamond(s, 0, 80)
        s.text(-6, mid, "Center", "B", 1)
        if kind == "i":
            s.line(6, mid - 10, 6, mid + 10).poly((3, mid + 5), (6, mid + 10), (9, mid + 5))
        else:
            s.line(6, mid - 10, 6, mid + 10).poly((3, mid - 5), (6, mid - 10), (9, mid - 5))
        s.win(0, 28, 8).win(3, 28, 76)
        s.attr("Value", "I=F(...)").attr("Prefix", "B").attr("Description", "Behavioral current source")
        s.pin(0, top, "+", 1).pin(0, bot, "-", 2)
    s.save(name)


def vswitch(name):
    s = Sym()
    s.line(0, 16, 0, 36).line(0, 76, 0, 96)
    s.line(0, 76, 14, 40)                         # blade
    s.circle(-3, 73, 3, 79)
    s.rect(-36, 24, 24, 88)
    s.line(-48, 32, -36, 32).line(-48, 80, -36, 80)
    s.text(-32, 32, "Left", "-", 1).text(-32, 80, "Left", "+", 1)
    s.win(0, 32, 24).win(3, 32, 92)
    s.attr("Value", "SW").attr("Prefix", "S").attr("Description", "Voltage-controlled switch")
    s.pin(0, 16, "A", 1).pin(0, 96, "B", 2).pin(-48, 80, "NC+", 3).pin(-48, 32, "NC-", 4)
    s.save(name)


def iswitch(name):
    s = Sym()
    s.line(0, 0, 0, 24).line(0, 56, 0, 80)
    s.line(0, 56, 14, 26)
    s.circle(-3, 53, 3, 59)
    s.arc(-24, 16, 24, 64, -20, 52, -20, 28)      # "current-sensing" loop mark
    s.win(0, 28, 8).win(3, 28, 84)
    s.attr("Value", "CSW").attr("Prefix", "W").attr("Description", "Current-controlled switch")
    s.pin(0, 0, "+", 1).pin(0, 80, "-", 2)
    s.save(name)


# ---------------------------------------------------------------- transistors
def mosfet(name, pol, four=False, prefix=None, value=None, desc=None):
    s = Sym()
    s.line(0, 80, 14, 80).line(14, 80, 14, 24)              # gate
    for y0, y1 in ((20, 36), (40, 56), (60, 76)):           # split channel
        s.line(22, y0, 22, y1)
    s.line(22, 28, 48, 28).line(48, 28, 48, 0)              # drain
    s.line(22, 68, 48, 68).line(48, 68, 48, 96)             # source
    s.line(22, 48, 40, 48)
    if four:
        s.line(40, 48, 48, 48)
    else:
        s.line(40, 48, 40, 68)                              # body tied to source
    if pol == "n":
        s.poly((28, 44), (22, 48), (28, 52))
    else:
        s.poly((34, 44), (40, 48), (34, 52))
    s.win(0, 56, 28).win(3, 56, 68)
    p = prefix or ("MN" if pol == "n" else "MP")
    v = value or ("NMOS" if pol == "n" else "PMOS")
    s.attr("Value", v).attr("Prefix", p)
    s.attr("Description", desc or f"{'N' if pol == 'n' else 'P'}-channel MOSFET" + (" with bulk terminal" if four else ""))
    s.pin(48, 0, "D", 1).pin(0, 80, "G", 2).pin(48, 96, "S", 3)
    if four:
        s.pin(48, 48, "B", 4)
    s.save(name)


def bjt(name, pol, four=False, value=None, desc=None):
    s = Sym()
    s.line(0, 48, 20, 48)
    s.line(20, 24, 20, 72)                                  # base bar
    s.line(20, 36, 64, 12).line(64, 12, 64, 0)              # collector
    s.line(20, 60, 64, 84).line(64, 84, 64, 96)             # emitter
    if pol == "n":
        s.poly((48, 68), (58, 80), (44, 79))
    else:
        s.poly((36, 64), (26, 63), (32, 74))
    s.circle(6, 8, 74, 88)
    if four:
        s.line(48, 48, 64, 48).text(44, 48, "Right", "S", 0)
    s.win(0, 80 if four else 76, 28).win(3, 80 if four else 76, 64)
    s.attr("Value", value or ("NPN" if pol == "n" else "PNP")).attr("Prefix", "QN" if pol == "n" else "QP")
    s.attr("Description", desc or (f"{pol.upper()}PN bipolar transistor" + (" with substrate terminal" if four else "")))
    s.pin(64, 0, "C", 1).pin(0, 48, "B", 2).pin(64, 96, "E", 3)
    if four:
        s.pin(64, 48, "S", 4)
    s.save(name)


def jfet(name, pol):
    s = Sym()
    s.line(0, 64, 22, 64)
    s.line(22, 16, 22, 80)
    s.line(22, 28, 48, 28).line(48, 28, 48, 0)
    s.line(22, 68, 48, 68).line(48, 68, 48, 96)
    if pol == "n":
        s.poly((12, 59), (21, 64), (12, 69))
    else:
        s.poly((14, 59), (5, 64), (14, 69))
    s.win(0, 56, 28).win(3, 56, 68)
    s.attr("Value", "NJF" if pol == "n" else "PJF").attr("Prefix", "JN" if pol == "n" else "JP")
    s.attr("Description", f"{pol.upper()}-channel JFET")
    s.pin(48, 0, "D", 1).pin(0, 64, "G", 2).pin(48, 96, "S", 3)
    s.save(name)


def mesfet(name, value, desc, pins=("D", "G", "S")):
    s = Sym()
    s.line(0, 80, 22, 80).line(22, 80, 22, 60)
    s.rect(18, 20, 26, 60)
    s.line(26, 28, 48, 28).line(48, 28, 48, 0)
    s.line(26, 52, 48, 52).line(48, 52, 48, 96)
    s.win(0, 56, 28).win(3, 56, 68)
    s.attr("Value", value).attr("Prefix", "Z").attr("Description", desc)
    s.pin(48, 0, pins[0], 1).pin(0, 80, pins[1], 2).pin(48, 96, pins[2], 3)
    return s


# ---------------------------------------------------------------- lines
def tline(name, value, prefix, desc, lossy=False):
    s = Sym()
    s.line(-48, -16, -32, -16).line(32, -16, 48, -16)
    s.line(-48, 16, 48, 16)
    s.rect(-32, -24, 32, -8)
    if lossy:
        s.line(-24, -16, 24, -16, 2)
    s.win(0, 0, -32, "Bottom").win(3, 0, 24, "Top")
    s.attr("Value", value).attr("Prefix", prefix).attr("Description", desc)
    s.pin(-48, -16, "I1", 1).pin(-48, 16, "R1", 2).pin(48, -16, "I2", 3).pin(48, 16, "R2", 4)
    s.save(name)


# ---------------------------------------------------------------- op amps
def triangle(s, left, right, top, bot):
    mid = (top + bot) // 2
    s.poly((left, top), (right, mid), (left, bot), (left, top))


def opamp_ideal():
    s = Sym()
    triangle(s, -16, 24, 28, 100)
    s.line(-32, 48, -16, 48).line(-32, 80, -16, 80).line(24, 64, 32, 64)
    s.text(-10, 48, "Left", "-", 1).text(-10, 80, "Left", "+", 1)
    s.win(0, 4, 20)
    s.attr("Prefix", "X").attr("Value", "opamp").attr("SpiceLine", "Aol=100K").attr("SpiceLine2", "GBW=10Meg")
    s.attr("Description", "Single-pole op amp (Aol, GBW). Uses the bundled ideal model library/sub/opamp.sub unless a .subckt named by Value is included")
    s.pin(-32, 48, "invin", 1).pin(-32, 80, "noninvin", 2).pin(32, 64, "out", 3)
    s.save("OpAmps/opamp")


def opamp5(name, cy, attrs, desc, win3=True):
    """5-pin op amp: In+, In-, V+, V-, OUT around centre (0, cy)."""
    s = Sym()
    triangle(s, -20, 28, cy - 40, cy + 40)
    s.line(-32, cy + 16, -20, cy + 16).line(-32, cy - 16, -20, cy - 16).line(28, cy, 32, cy)
    s.line(0, cy - 32, 0, cy - 30).line(0, cy + 30, 0, cy + 32)
    s.text(-14, cy - 16, "Left", "-", 1).text(-14, cy + 16, "Left", "+", 1)
    s.win(0, 20, cy - 44)
    if win3:
        s.win(3, 20, cy + 40)
    for k, v in attrs:
        s.attr(k, v)
    s.attr("Description", desc)
    s.pin(-32, cy + 16, "In+", 1).pin(-32, cy - 16, "In-", 2).pin(0, cy - 32, "V+", 3).pin(0, cy + 32, "V-", 4)
    s.pin(32, cy, "OUT", 5)
    s.save(name)


def load():
    s = Sym()
    s.line(16, 0, 16, 12).line(16, 52, 16, 64)
    s.rect(0, 12, 32, 52)
    s.line(16, 20, 16, 44).poly((11, 36), (16, 44), (21, 36))
    s.win(0, 40, 8).win(3, 40, 56)
    s.attr("Value", "I").attr("Prefix", "I").attr("Description", "Current-sink load")
    s.pin(16, 0, "A", 1).pin(16, 64, "B", 2)
    s.save("load")


def jumper():
    s = Sym()
    s.line(-32, 64, -20, 64).line(20, 64, 32, 64)
    s.circle(-20, 60, -12, 68).circle(12, 60, 20, 68)
    s.arc(-16, 48, 16, 80, 16, 64, -16, 64)
    s.win(0, 0, 44, "Bottom")
    s.attr("Prefix", "J").attr("Description", "Jumper: joins two nets so one net can carry two names")
    s.pin(-32, 64, "+", 1).pin(32, 64, "-", 2)
    s.save("Misc/jumper")


def main():
    jumper()
    resistor("res", 16, 96)
    resistor("res2", 0, 64)
    capacitor("cap")
    capacitor("polcap", polar=True)
    inductor("ind")
    inductor("ind2", dot=True)
    for n, k in (("diode", "diode"), ("schottky", "schottky"), ("zener", "zener"), ("LED", "led"),
                 ("varactor", "varactor"), ("TVSdiode", "tvs")):
        diode(n, k)
    voltage("voltage")
    current("current")
    controlled("e", "E", "Voltage-controlled voltage source",
               [(0, 16, "+", 1), (0, 96, "-", 2), (-48, 32, "P", 3), (-48, 80, "N", 4)], "v")
    controlled("e2", "E", "Voltage-controlled voltage source (control pins swapped)",
               [(0, 16, "+", 1), (0, 96, "-", 2), (-48, 80, "P", 3), (-48, 32, "N", 4)], "v")
    controlled("g", "G", "Voltage-controlled current source",
               [(0, 96, "+", 1), (0, 16, "-", 2), (-48, 32, "NC+", 3), (-48, 80, "NC-", 4)], "i")
    controlled("g2", "G", "Voltage-controlled current source (control pins swapped)",
               [(0, 96, "+", 1), (0, 16, "-", 2), (-48, 80, "NC+", 3), (-48, 32, "NC-", 4)], "i")
    controlled("f", "F", "Current-controlled current source", [(0, 0, "+", 1), (0, 80, "-", 2)], "i")
    controlled("h", "H", "Current-controlled voltage source", [(0, 16, "+", 1), (0, 96, "-", 2)], "v")
    behavioral("bv", "v")
    behavioral("bi", "i")
    behavioral("bi2", "i2")
    vswitch("sw")
    iswitch("csw")
    mosfet("nmos", "n")
    mosfet("pmos", "p")
    mosfet("nmos4", "n", four=True)
    mosfet("pmos4", "p", four=True)
    bjt("npn", "n")
    bjt("pnp", "p")
    bjt("npn2", "n")
    bjt("pnp2", "p")
    bjt("npn4", "n", four=True)
    bjt("pnp4", "p", four=True)
    bjt("lpnp", "p", four=True, value="LPNP", desc="Lateral PNP transistor with substrate terminal")
    jfet("njf", "n")
    jfet("pjf", "p")
    mesfet("mesfet", "NMF", "GaAs MESFET (supply a .model)").save("mesfet")
    mesfet("nigbt", "NIGBT", "N-channel IGBT (supply a .model)", ("C", "G", "E")).save("Misc/nigbt")
    tline("tline", "Td=50n Z0=50", "T", "Lossless transmission line")
    tline("ltline", "LTRA", "O", "Lossy transmission line (supply a .model)", lossy=True)
    load()
    current("load2", "Current-source load", "I", "I", extra_windows=False)
    opamp_ideal()
    opamp5("OpAmps/opamp2", 64, [("Value", "opamp2"), ("Prefix", "X")],
           "Five-terminal op amp symbol for a subcircuit you supply")
    opamp5("OpAmps/UniversalOpAmp2", 0,
           [("SpiceModel", "level2"), ("Prefix", "X"), ("Value2", "Avol=1Meg GBW=10Meg Slew=10Meg"),
            ("SpiceLine", "Ilimit=25m Rail=0 Vos=0"), ("SpiceLine2", "En=0 Enk=0 In=0 Ink=0 Rin=500Meg"),
            ("ModelFile", "UniversalOpAmp2.lib")],
           "Op amp symbol compatible with the UniversalOpAmp2 macromodel interface", win3=False)


if __name__ == "__main__":
    main()
