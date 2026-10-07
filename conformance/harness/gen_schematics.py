#!/usr/bin/env python3
"""Generate turbo-spice's own netlist-conformance schematics.

Writes conformance/circuits/schematic/*.asc (plus block symbols/sub-sheets).
Every schematic only uses symbols that library/sym also ships, so the golden
netlists made by LTspice (conformance/harness/netlist_oracle.py) must be
reproduced by our netlister with *our* library.

usage: python3 conformance/harness/gen_schematics.py
"""
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "circuits/schematic"

PINS = {
    "res": [(16, 16), (16, 96)], "cap": [(16, 0), (16, 64)], "ind": [(16, 16), (16, 96)],
    "diode": [(16, 0), (16, 64)], "zener": [(16, 0), (16, 64)], "schottky": [(16, 0), (16, 64)],
    "voltage": [(0, 16), (0, 96)], "current": [(0, 0), (0, 80)],
    "npn": [(64, 0), (0, 48), (64, 96)], "pnp": [(64, 0), (0, 48), (64, 96)],
    "npn4": [(64, 0), (0, 48), (64, 96), (64, 48)], "pnp4": [(64, 0), (0, 48), (64, 96), (64, 48)],
    "nmos": [(48, 0), (0, 80), (48, 96)], "pmos": [(48, 0), (0, 80), (48, 96)],
    "nmos4": [(48, 0), (0, 80), (48, 96), (48, 48)], "pmos4": [(48, 0), (0, 80), (48, 96), (48, 48)],
    "njf": [(48, 0), (0, 64), (48, 96)], "pjf": [(48, 0), (0, 64), (48, 96)],
    "mesfet": [(48, 0), (0, 80), (48, 96)],
    "e": [(0, 16), (0, 96), (-48, 32), (-48, 80)], "g": [(0, 96), (0, 16), (-48, 32), (-48, 80)],
    "f": [(0, 0), (0, 80)], "h": [(0, 16), (0, 96)],
    "bv": [(0, 16), (0, 96)], "bi": [(0, 0), (0, 80)],
    "sw": [(0, 16), (0, 96), (-48, 80), (-48, 32)], "csw": [(0, 0), (0, 80)],
    "tline": [(-48, -16), (-48, 16), (48, -16), (48, 16)], "ltline": [(-48, -16), (-48, 16), (48, -16), (48, 16)],
    "load": [(16, 0), (16, 64)],
    "OpAmps\\\\opamp": [(-32, 48), (-32, 80), (32, 64)],
    "OpAmps\\\\opamp2": [(-32, 80), (-32, 48), (0, 32), (0, 96), (32, 64)],
    "OpAmps\\\\UniversalOpAmp2": [(-32, 16), (-32, -16), (0, -32), (0, 32), (32, 0)],
    "Misc\\\\jumper": [(-32, 64), (32, 64)],
    "ts_hamp": [(-48, 0), (48, 0)],
    "ts_hfilt": [(-48, 0), (48, 0)],
}

ORIENT = {
    "R0": lambda x, y: (x, y), "R90": lambda x, y: (-y, x), "R180": lambda x, y: (-x, -y),
    "R270": lambda x, y: (y, -x), "M0": lambda x, y: (-x, y), "M90": lambda x, y: (y, x),
    "M180": lambda x, y: (x, -y), "M270": lambda x, y: (-y, -x),
}


class Sch:
    def __init__(self, w=2000, h=1200):
        self.sheet = f"SHEET 1 {w} {h}"
        self.wires, self.flags, self.syms, self.texts = [], [], [], []

    def wire(self, x1, y1, x2, y2):
        self.wires.append(f"WIRE {x1} {y1} {x2} {y2}")
        return self

    def flag(self, x, y, name, iopin=None):
        self.flags.append(f"FLAG {x} {y} {name}" + (f"\nIOPIN {x} {y} {iopin}" if iopin else ""))
        return self

    def sym(self, name, x, y, inst, orient="R0", attrs=(), nets=None, pins=None):
        """Place a symbol; `nets` (one per pin, None = leave open) adds a FLAG on each pin."""
        s = f"SYMBOL {name} {x} {y} {orient}\nSYMATTR InstName {inst}"
        for k, v in attrs:
            s += f"\nSYMATTR {k} {v}"
        self.syms.append(s)
        pts = [(x + px, y + py) for px, py in (ORIENT[orient](*p) for p in (pins or PINS[name]))]
        for p, n in zip(pts, nets or []):
            if n is not None:
                self.flag(p[0], p[1], n)
        return pts

    def text(self, x, y, s, just="Left", size=2):
        self.texts.append(f"TEXT {x} {y} {just} {size} {s}")
        return self

    def save(self, name, encoding="cp1252", newline="\n"):
        lines = ["Version 4", self.sheet] + self.wires + self.flags + self.syms + self.texts
        text = "\n".join(lines) + "\n"
        text = text.replace("\n", newline)
        data = text.encode("utf-16le") if encoding == "utf-16le" else text.encode(encoding)
        (OUT / f"{name}.asc").write_bytes(data)


def rc_lowpass():
    s = Sch()
    s.sym("voltage", 0, 0, "V1", attrs=[("Value", "PULSE(0 1 0 1n 1n 5u 10u)")], nets=[None, "0"])
    s.wire(0, 16, 0, -64).wire(0, -64, 96, -64)
    s.sym("res", 80, -80, "R1", "R270", attrs=[("Value", "1k")])
    s.wire(176, -64, 256, -64).flag(256, -64, "out")
    s.sym("cap", 240, -64, "C1", attrs=[("Value", "10n")], nets=[None, "0"])
    s.text(0, 300, "!.tran 50u")
    s.text(0, 340, ";A plain RC low-pass")
    s.save("ts_rc_lowpass")


def tjunction():
    s = Sch()
    # T: R1.A at the left end of a wire; a second wire ends on its middle.
    s.wire(0, 0, 160, 0).wire(80, 0, 80, -96)
    s.sym("res", -16, -16, "R1", nets=[None, "0"])
    s.sym("res", 64, -192, "R2", nets=["0", None])
    # Pin on the interior of a wire.
    s.wire(224, 0, 384, 0)
    s.sym("res", 288, -16, "R3", nets=[None, "0"])
    s.sym("res", 208, -16, "R4", nets=[None, "0"])
    # Crossing wires do not connect.
    s.wire(480, -48, 480, 48).wire(432, 0, 528, 0)
    s.sym("res", 464, 32, "R5", nets=[None, "0"])
    s.sym("res", 512, -16, "R6", nets=[None, "0"])
    # Flag on the interior of a wire.
    s.wire(608, 0, 768, 0).flag(688, 0, "mid")
    s.sym("res", 592, -16, "R7", nets=[None, "0"])
    # Pin on pin, no wire (P###), and an open pin (NC_##).
    s.sym("res", 896, -16, "R8", nets=["pp", None])
    s.sym("res", 896, 64, "R9", nets=[None, "0"])
    s.sym("res", 1000, -16, "R10")
    # Wire endpoint on a vertical wire's interior, plus a dangling wire.
    s.wire(1824, -96, 1824, 96).wire(1824, 0, 1904, 0)
    s.sym("res", 1888, -16, "R11", nets=[None, "0"])
    s.sym("res", 1808, 80, "R12", nets=[None, "0"])
    s.wire(1200, 300, 1300, 300)
    s.text(0, 400, "!.op")
    s.save("ts_tjunction")


def labels():
    s = Sch()
    s.wire(0, 0, 96, 0).flag(96, 0, "FIRST").flag(0, 0, "LAST")
    s.sym("res", -16, -16, "R1", nets=[None, "0"])
    s.wire(200, 0, 296, 0).flag(200, 0, "0").flag(296, 0, "notground")
    s.sym("res", 184, -16, "R2", nets=[None, "0"])
    s.wire(400, 0, 496, 0).flag(496, 0, "foo")
    s.sym("res", 384, -16, "R3", nets=[None, "0"])
    s.wire(600, 0, 696, 0).flag(696, 0, "FOO")
    s.sym("res", 584, -16, "R4", nets=[None, "0"])
    # Two wires: the label on the later wire (by sort order) wins.
    s.wire(928, 32, 400 + 1000, 32).wire(1528, 64, 1528, 32)
    s.flag(1528, 64, "lower").flag(928, 32, "upper")
    s.sym("res", 1512, 48, "R5", nets=[None, "0"])
    s.sym("res", 0, 300, "R6", nets=["COM", "$G_shared"])
    s.text(0, 500, "!.op")
    s.save("ts_labels")


def autonames():
    s = Sch()
    # Nets numbered by each wire's larger endpoint in (y, x) order.
    s.wire(0, 0, 0, 160)
    s.sym("res", -16, 144, "R1", nets=[None, "0"])
    s.wire(96, 128, 96, 32)
    s.sym("res", 80, 112, "R2", nets=[None, "0"])
    s.wire(192, 64, 288, 64)
    s.sym("res", 272, 48, "R3", nets=[None, "0"])
    s.wire(400, 48, 352, 48)
    s.sym("res", 384, 32, "R4", nets=[None, "0"])
    s.wire(480, -32, 480, -16)
    s.sym("res", 464, -32, "R5", nets=[None, "0"])
    # pin-only nets numbered in element order
    s.sym("res", 600, 0, "R6")
    s.sym("res", 600, 80, "R7", nets=[None, "0"])
    s.sym("res", 700, -200, "R8")
    s.sym("res", 700, -120, "R9", nets=[None, "0"])
    s.text(0, 400, "!.op")
    s.save("ts_autonames")


def wire_over_part():
    s = Sch()
    s.wire(0, 0, 0, 160).wire(64, 160, 0, 160).flag(64, 160, "X")
    s.sym("res", -16, -16, "R1")
    s.wire(200, 0, 200, 96).flag(200, 80, "0").flag(200, 0, "A").flag(200, 96, "B")
    s.sym("res", 184, -16, "R2")
    s.text(0, 400, "!.op")
    s.save("ts_wire_over_part")


def shorts():
    s = Sch()
    # 0-ohm resistor and jumpers merge nets; numbers are allocated before the merge.
    s.wire(0, 0, 96, 0)
    s.sym("res", -16, -16, "R1", nets=[None, "0"])
    a, b = s.sym("res", 80, -16, "R2", attrs=[("Value", "0")])
    s.wire(96, 80, 160, 80)
    s.sym("res", 144, 64, "R3", nets=[None, "0"])
    s.wire(300, 0, 400, 0).flag(300, 0, "six")
    s.sym("Misc\\\\jumper", 432, -64, "J1")
    s.wire(464, 0, 560, 0)
    s.sym("res", 544, -16, "R4", nets=[None, "0"])
    s.wire(300, 200, 400, 200).flag(300, 200, "two")
    s.sym("Misc\\\\jumper", 432, 136, "J2")
    s.wire(464, 200, 560, 200).wire(560, 200, 560, 0)
    s.sym("res", 700, 0, "R5", attrs=[("Value", "0.0")], nets=["q", "0"])
    s.text(0, 400, "!.op")
    s.save("ts_shorts")


def devices():
    s = Sch(4000, 1200)
    x = 0

    def place(name, inst, attrs=(), nets=None, orient="R0"):
        nonlocal x
        x += 192
        return s.sym(name, x, 0, inst, orient, attrs, nets)

    place("diode", "D1", nets=["a", "0"])
    place("zener", "D2", nets=["a", "b"])
    place("schottky", "D3", [("Value", "MBR0520L")], nets=["b", "0"])
    place("npn", "Q1", nets=["c", "b", "0"])
    place("pnp", "Q2", nets=["c", "b", None])
    place("npn4", "Q3", nets=["c", "b", "0", "sub"])
    place("nmos", "M1", nets=["d", "g", "0"])
    place("pmos", "M2", nets=["d", "g", None])
    place("nmos4", "M3", nets=["d", "g", "0", "0"])
    place("njf", "J1", nets=["d", "g", "0"])
    place("pjf", "J2", nets=["d", "g", "0"])
    place("mesfet", "Z1", nets=["d", "g", "0"])
    place("e", "E1", [("Value", "10")], nets=["e", "0", "a", "0"])
    place("g", "G1", [("Value", "1m")], nets=["0", "e", "a", "0"])
    place("f", "F1", [("Value", "V1 2")], nets=["f", "0"])
    place("h", "H1", [("Value", "V1 100")], nets=["h", "0"])
    place("bv", "B1", [("Value", "V=V(a)*2")], nets=["bv", "0"])
    place("bi", "B2", [("Value", "I=1m*V(a)")], nets=["bi", "0"])
    place("sw", "S1", [("Value", "MYSW")], nets=["s", "0", "a", "0"])
    place("csw", "W1", [("Value", "V1 MYCSW")], nets=["w", "0"])
    place("tline", "T1", nets=["t1", "0", "t2", "0"])
    place("ltline", "O1", [("Value", "MYLTRA")], nets=["t1", "0", "t3", "0"])
    place("current", "I1", [("Value", "1m")], nets=["a", "0"])
    place("load", "I2", [("Value", "2m")], nets=["c", "0"])
    place("voltage", "V1", [("Value", "5")], nets=["a", "0"])
    s.text(0, 400, "!.model MYSW SW(Ron=1 Roff=1Meg Vt=0.5)\\n.model MYCSW CSW(It=1m)\\n.model MBR0520L D")
    s.text(0, 460, "!.model MYLTRA LTRA(len=1 R=1 L=1n C=1p)\\n.op")
    s.save("ts_devices")


def values():
    s = Sch()
    y = [0]

    def r(inst, attrs, name="res"):
        y[0] += 128
        s.sym(name, 0, y[0], inst, attrs=attrs)

    r("R1", [("Value", "1u")])
    r("R2", [("Value", "4.7uF")])
    r("R3", [("Value", "{1u}")])
    r("R4", [("Value", "1u Rser=1"), ("SpiceLine", "tc=1u")])
    r("R5", [("Value", "1k"), ("SpiceLine", "a=1   b=2")])
    r("R6", [("Value", "X"), ("Value2", "Y"), ("SpiceModel", "M"), ("SpiceLine", "L1"), ("SpiceLine2", "L2")])
    r("Load", [("Value", "1k")])
    r("r7", [("Value", "1k")])
    r("R8", [("Prefix", "X"), ("Value", "mysub")])
    r("C1", [("Value", '""'), ("SpiceLine", "Rser=1")], "cap")
    r("L1", [("Value", "10µ"), ("SpiceLine", "Rser=0.1 Cpar=1p")], "ind")
    r("V1", [("Value", "SINE(0  1 1k)"), ("Value2", "AC 1")], "voltage")
    r("U1", [], "OpAmps\\\\opamp")
    r("U2", [("Value", "myamp")], "OpAmps\\\\opamp2")
    r("X3", [("Value", "myamp")], "OpAmps\\\\opamp2")
    s.text(400, 0, "!.op")
    s.save("ts_values")


def directives():
    s = Sch()
    s.sym("voltage", 0, 0, "V1", attrs=[("Value", "1")], nets=["a", "0"])
    s.text(0, 200, "!.param r=1k\\n\\n  .param c=1n  \\n \\n.tran 1m")
    s.text(0, 260, ";A comment\\nwith two lines")
    s.text(0, 300, "!.save V(a)")
    s.text(0, 340, ";;double semicolon")
    s.text(0, 380, "!.wave .\\\\out.wav 16 44100 V(a)")
    s.text(0, 420, "!K1 L1 L2 1")
    s.text(0, 460, "!.options numdgt=16 ; trailing comment")
    s.sym("ind", 200, 0, "L1", attrs=[("Value", "1m")], nets=["a", "0"])
    s.sym("ind", 300, 0, "L2", attrs=[("Value", "1m")], nets=["b", "0"])
    s.save("ts_directives")


def orientations():
    s = Sch(3000, 1200)
    for k, o in enumerate(ORIENT):
        x = 160 + 320 * k
        s.sym("res", x, 0, f"R{k + 1}", o, nets=[f"a{k}", f"b{k}"])
        s.sym("npn", x, 300, f"Q{k + 1}", o, nets=[f"c{k}", f"b{k}", "0"])
        s.sym("OpAmps\\\\opamp2", x, 700, f"U{k + 1}", o, nets=[f"p{k}", f"n{k}", "vcc", "0", f"o{k}"])
    s.text(0, 1000, "!.op")
    s.save("ts_orientations")


def opamps():
    s = Sch()
    s.sym("OpAmps\\\\UniversalOpAmp2", 200, 0, "U1", nets=["0", "fb", "vcc", "vee", "out"])
    s.sym("OpAmps\\\\UniversalOpAmp2", 600, 0, "U2", nets=["0", "fb2", "vcc", "vee", "out2"])
    s.sym("OpAmps\\\\opamp", 1000, 0, "U3", nets=["fb3", "0", "out3"])
    s.sym("voltage", 0, 200, "V1", attrs=[("Value", "15")], nets=["vcc", "0"])
    s.sym("voltage", 100, 200, "V2", attrs=[("Value", "-15")], nets=["vee", "0"])
    s.text(0, 400, "!.lib opamp.sub\\n.op")
    s.save("ts_opamps")


def hierarchy():
    blk = ("Version 4\r\nSymbolType BLOCK\r\nRECTANGLE Normal -48 -32 48 32\r\nWINDOW 0 -48 -48 Left 2\r\n"
           "PIN -48 0 LEFT 8\r\nPINATTR PinName IN\r\nPINATTR SpiceOrder 1\r\n"
           "PIN 48 0 RIGHT 8\r\nPINATTR PinName OUT\r\nPINATTR SpiceOrder 2\r\n")
    (OUT / "ts_hamp.asy").write_bytes(blk.encode())
    (OUT / "ts_hfilt.asy").write_bytes(blk.encode())
    amp = Sch()
    amp.flag(0, 0, "IN", "In").flag(400, 0, "OUT", "Out")
    amp.sym("e", 200, -16, "E1", attrs=[("Value", "{gain}")], nets=["OUT", "0", "IN", "0"])
    amp.sym("res", 300, 0, "R1", attrs=[("Value", "1k")], nets=["OUT", None])
    amp.text(0, 200, "!.param gain=2")
    amp.save("ts_hamp")
    filt = Sch()
    filt.flag(0, 0, "IN", "In").flag(400, 0, "OUT", "Out")
    filt.wire(0, 0, 96, 0)
    filt.sym("res", 112, -16, "R1", "R90", attrs=[("Value", "1k")])
    filt.wire(112, 0, 400, 0)
    filt.sym("cap", 384, 0, "C1", attrs=[("Value", "1n")], nets=[None, "0"])
    filt.sym("ts_hamp", 600, 0, "X1", nets=["OUT", "buf"])
    filt.save("ts_hfilt")
    top = Sch()
    top.sym("voltage", 0, 0, "V1", attrs=[("Value", "AC 1")], nets=["in", "0"])
    top.sym("ts_hfilt", 200, 0, "X1", nets=["in", "mid"])
    top.sym("ts_hfilt", 400, 0, "blk", nets=["mid", "out"])
    top.sym("ts_hamp", 600, 0, "A1", nets=["out", "final"])
    top.text(0, 300, "!.ac dec 10 1 1Meg")
    top.save("ts_hier_top")


def hier_params():
    blk = ("Version 4\r\nSymbolType BLOCK\r\nRECTANGLE Normal -48 -32 48 32\r\n"
           "PIN -48 0 LEFT 8\r\nPINATTR PinName in\r\nPINATTR SpiceOrder 1\r\n"
           "PIN 48 0 RIGHT 8\r\nPINATTR PinName OUT\r\nPINATTR SpiceOrder 2\r\n"
           "PIN 0 32 BOTTOM 8\r\nPINATTR PinName NOFLAG\r\nPINATTR SpiceOrder 3\r\n")
    (OUT / "ts_hpb.asy").write_bytes(blk.encode())
    sub = Sch()
    sub.sym("res", -16, -16, "R1", attrs=[("Value", "{rv}")], nets=["IN", None])
    sub.sym("res", 84, 84, "R2", nets=["$G_VDD", None])
    sub.sym("res", 184, -16, "R3", nets=["out", None])
    sub.sym("res", 284, -16, "R4", nets=["local", None])
    sub.text(0, 300, "!.param rv=1k")
    sub.save("ts_hpb")
    top = Sch()
    top.sym("ts_hpb", 48, 0, "X1", attrs=[("SpiceLine", "rv=2k")], nets=["a", "b", "c"],
            pins=[(-48, 0), (48, 0), (0, 32)])
    top.sym("ts_hpb", 248, 200, "X2", attrs=[("Value2", "rv=3k")], pins=[(-48, 0), (48, 0), (0, 32)])
    top.sym("res", 284, -16, "R9", nets=["$G_VDD", None])
    top.text(0, 300, "!.op")
    top.save("ts_hparams")


def bus():
    s = Sch()
    s.sym("cap", 0, 0, "C1[1:3]", attrs=[("Value", "1n")], nets=["a", "0"])
    s.sym("res", 200, 0, "R1[2:0]", attrs=[("Value", "1k")], nets=["a", "b"])
    s.text(0, 300, "!.op")
    s.save("ts_bus")


def utf16():
    s = Sch()
    s.sym("res", 0, 0, "R1", attrs=[("Value", "1k")], nets=["a", "0"])
    s.sym("voltage", 200, 0, "V1", attrs=[("Value", "1")], nets=["a", "0"])
    s.text(0, 300, ";R1 is 1 kΩ (UTF-16 file)")
    s.text(0, 340, "!.op")
    s.save("ts_utf16", encoding="utf-16le")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rc_lowpass()
    tjunction()
    labels()
    autonames()
    wire_over_part()
    shorts()
    devices()
    values()
    directives()
    orientations()
    opamps()
    hierarchy()
    hier_params()
    bus()
    utf16()


if __name__ == "__main__":
    main()
