#!/usr/bin/env python3
"""Generate the event-driven logic parts: symbols in library/sym/Logic/ and
their subcircuits in library/sub/tsd_logic.lib.

These are TurboSpice parts (LTspice has no equivalent): each symbol is a
subcircuit (Prefix X, ModelFile tsd_logic.lib) whose body is a `.digital`
block (docs/spec/digital.md). A subcircuit's ports are digital nets, so wires
between these parts are digital nets (plotted as D(net), no analog unknowns).
The bridges (D->A, A->D, DAC, ADC) connect them to analog circuitry.

Artwork, names and subcircuits are our own. Run:
    python3 library/tools/gen_logic.py
"""
from pathlib import Path

LIB = Path(__file__).resolve().parent.parent
SYM = LIB / "sym" / "Logic"
SUB = LIB / "sub" / "tsd_logic.lib"
MODEL_FILE = "tsd_logic.lib"


class Sym:
    def __init__(self):
        self.g, self.t, self.w, self.a, self.p = [], [], [], [], []

    def line(self, x1, y1, x2, y2):
        self.g.append(f"LINE Normal {x1} {y1} {x2} {y2}")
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

    def text(self, x, y, just, s, size=1):
        self.t.append(f"TEXT {x} {y} {just} {size} {s}")
        return self

    def win(self, i, x, y, just="Left", size=2):
        self.w.append(f"WINDOW {i} {x} {y} {just} {size}")
        return self

    def attr(self, k, v):
        self.a.append(f"SYMATTR {k} {v}")
        return self

    def pin(self, x, y, name, order):
        assert x % 16 == 0 and y % 16 == 0, (name, x, y)
        self.p += [f"PIN {x} {y} NONE 0", f"PINATTR PinName {name}", f"PINATTR SpiceOrder {order}"]
        return self

    def save(self, name):
        lines = ["Version 4", "SymbolType CELL"] + self.g + self.t + self.w + self.a + self.p
        SYM.mkdir(parents=True, exist_ok=True)
        (SYM / f"{name}.asy").write_bytes(("\r\n".join(lines) + "\r\n").encode("ascii"))


SUBCKTS = []


def part(s, value, desc, spiceline=None):
    s.attr("Prefix", "X").attr("Value", value)
    if spiceline:
        s.attr("SpiceLine", spiceline)
    s.attr("ModelFile", MODEL_FILE).attr("Description", desc)


def subckt(name, ports, params, body, doc):
    SUBCKTS.append((name, ports, params, body, doc))


def bubble(s, x, y):
    """Inversion bubble with its left edge at (x, y)."""
    s.circle(x, y - 5, x + 10, y + 5)


# ------------------------------------------------------------------ gates
def and_body(s):
    s.line(16, 0, 16, 64).line(16, 0, 44, 0).line(16, 64, 44, 64)
    s.arc(12, 0, 76, 64, 44, 64, 44, 0)
    return 76


def or_back(s, dx=0):
    s.poly((12 + dx, 0), (19 + dx, 16), (21 + dx, 32), (19 + dx, 48), (12 + dx, 64))


def or_body(s):
    or_back(s)
    s.poly((12, 0), (40, 2), (60, 12), (76, 32))
    s.poly((12, 64), (40, 62), (60, 52), (76, 32))
    return 76


def gate2(name, op, desc):
    s = Sym()
    if op in ("and", "nand"):
        tip = and_body(s)
        lead = 16
    else:
        tip = or_body(s)
        lead = 19
        if op == "xor":
            or_back(s, -8)
    if op in ("nand", "nor"):
        bubble(s, tip, 32)
        s.line(tip + 10, 32, 112, 32)
        out = 112
    else:
        s.line(tip, 32, 96, 32)
        out = 96
    s.line(0, 16, lead, 16).line(0, 48, lead, 48)
    s.win(0, 24, -16).win(3, 24, 80)
    part(s, f"tsd_{name}", desc, "tpd=0")
    s.pin(0, 16, "A", 1).pin(0, 48, "B", 2).pin(out, 32, "Y", 3)
    s.save(name)
    prim = {"and": "and", "nand": "nand", "or": "or", "nor": "nor", "xor": "xor"}[op]
    subckt(f"tsd_{name}", "a b y", "tpd=0", [f"u1 {prim} y a b tpd={{tpd}}"], desc)


def inverter(name, inv, desc):
    s = Sym()
    s.poly((16, 8), (16, 56), (64, 32), (16, 8))
    if inv:
        bubble(s, 64, 32)
        s.line(74, 32, 96, 32)
    else:
        s.line(64, 32, 96, 32)
    s.line(0, 32, 16, 32)
    s.win(0, 24, -16).win(3, 24, 72)
    part(s, f"tsd_{name}", desc, "tpd=0")
    s.pin(0, 32, "A", 1).pin(96, 32, "Y", 2)
    s.save(name)
    subckt(f"tsd_{name}", "a y", "tpd=0", [f"u1 {'inv' if inv else 'buf'} y a tpd={{tpd}}"], desc)


def tristate():
    s = Sym()
    s.poly((16, 8), (16, 56), (64, 32), (16, 8))
    s.line(64, 32, 96, 32).line(0, 32, 16, 32)
    s.line(32, 48, 32, 80)
    s.text(36, 66, "Left", "EN", 0)
    s.win(0, 24, -16).win(3, 56, 72)
    desc = "Tri-state buffer (event-driven logic): Y = A while EN = 1, high impedance (Z) while EN = 0"
    part(s, "tsd_tristate", desc, "tpd=0")
    s.pin(0, 32, "A", 1).pin(32, 80, "EN", 2).pin(96, 32, "Y", 3)
    s.save("tristate")
    subckt("tsd_tristate", "a en y", "tpd=0", ["u1 tbuf y a en tpd={tpd}"], desc)


# ------------------------------------------------------------- sequential
def clock_wedge(s, x, y):
    s.poly((x, y - 8), (x + 10, y), (x, y + 8))


def dff_reset():
    """D flip-flop with an active-high asynchronous reset at the bottom."""
    s = Sym()
    s.rect(16, 0, 96, 96)
    s.line(0, 16, 16, 16).line(0, 64, 16, 64)
    s.line(96, 16, 112, 16).line(96, 64, 112, 64)
    s.line(64, 96, 64, 112)
    clock_wedge(s, 16, 64)
    s.text(22, 16, "Left", "D", 1)
    s.text(90, 16, "Right", "Q", 1)
    s.text(90, 64, "Right", "Q", 1)
    s.line(80, 54, 90, 54)
    s.text(64, 86, "Center", "RST", 0)
    s.win(0, 24, -16).win(3, 24, 128)
    desc = "D flip-flop (event-driven logic): Q takes D on the rising CLK edge; RST = 1 clears it at once"
    part(s, "tsd_dffr", desc, "tpd=0 ic=0")
    s.pin(0, 16, "D", 1).pin(0, 64, "CLK", 2).pin(112, 16, "Q", 3).pin(112, 64, "QB", 4).pin(64, 112, "RST", 5)
    s.save("dffr")
    subckt("tsd_dffr", "d clk q qb rst", "tpd=0 ic=0", ["u1 dff q qb d clk rst tpd={tpd} ic={ic}"], desc)


def counter4():
    s = Sym()
    s.rect(16, 0, 112, 128)
    s.line(0, 64, 16, 64)
    clock_wedge(s, 16, 64)
    s.text(64, 112, "Center", "CTR4", 1)
    pins = [(0, 64, "CLK")]
    for k in range(4):
        y = 16 + 32 * k
        s.line(112, y, 128, y)
        s.text(106, y, "Right", f"Q{k}", 1)
        pins.append((128, y, f"Q{k}"))
    s.win(0, 24, -16).win(3, 24, 144)
    desc = "4-bit binary counter (event-driven logic): counts rising CLK edges modulo `modulus`; Q0 is the least significant bit"
    part(s, "tsd_counter4", desc, "tpd=0 modulus=16 ic=0")
    for k, (x, y, n) in enumerate(pins):
        s.pin(x, y, n, k + 1)
    s.save("counter4")
    body = ["u1 counter c[3:0] clk tpd={tpd} modulus={modulus} ic={ic}"]
    body += [f"b{k} buf q{k} c[{k}]" for k in range(4)]
    subckt("tsd_counter4", "clk q0 q1 q2 q3", "tpd=0 modulus=16 ic=0", body, desc)


def clock():
    s = Sym()
    s.rect(0, -32, 64, 32)
    s.poly((10, 12), (22, 12), (22, -12), (38, -12), (38, 12), (54, 12), (54, -12))
    s.line(64, 0, 96, 0)
    s.win(0, 0, -48).win(3, 0, 48)
    desc = "Clock (event-driven logic): low until `delay`, then high for duty*period at the start of each period"
    part(s, "tsd_clock", desc, "period=1u duty=0.5 delay=0")
    s.pin(96, 0, "Y", 1)
    s.save("clock")
    subckt("tsd_clock", "y", "period=1u duty=0.5 delay=0", ["u1 clock y period={period} duty={duty} delay={delay}"], desc)


def mux2():
    s = Sym()
    s.poly((16, 0), (64, 16), (64, 80), (16, 96), (16, 0))
    s.line(0, 32, 16, 32).line(0, 64, 16, 64).line(64, 48, 96, 48)
    s.line(48, 85, 48, 112)
    s.text(22, 32, "Left", "0", 1)
    s.text(22, 64, "Left", "1", 1)
    s.text(54, 100, "Left", "S", 0)
    s.win(0, 24, -16).win(3, 72, 96)
    desc = "2-to-1 multiplexer (event-driven logic): Y = A while S = 0, B while S = 1"
    part(s, "tsd_mux2", desc, "tpd=0")
    s.pin(0, 32, "A", 1).pin(0, 64, "B", 2).pin(48, 112, "S", 3).pin(96, 48, "Y", 4)
    s.save("mux2")
    subckt("tsd_mux2", "a b s y", "tpd=0", ["u1 mux y s a b tpd={tpd}"], desc)


def tie(level):
    s = Sym()
    s.rect(0, -16, 32, 16)
    s.text(16, 0, "Center", str(level), 2)
    s.line(32, 0, 64, 0)
    s.win(0, 0, -32)
    desc = f"Constant logic {level} (event-driven logic), for unused inputs and enables"
    part(s, f"tsd_tie{level}", desc)
    s.pin(64, 0, "Y", 1)
    s.save(f"tie{level}")
    subckt(f"tsd_tie{level}", "y", "", [f"u1 const y value={level}"], desc)


# ---------------------------------------------------------------- bridges
BRIDGE_OUT = "vol=0 voh=5 rout=1 trise=1n tfall=1n"


def d2a():
    s = Sym()
    s.rect(16, -24, 96, 24)
    s.text(56, 0, "Center", "D/A", 1)
    s.line(0, 0, 16, 0).line(96, 0, 112, 0)
    s.win(0, 16, -40).win(3, 16, 40)
    desc = "Logic to analog bridge (event-driven logic): drives OUT to vol (0) or voh (1) through rout, with trise/tfall ramps; X drives the midpoint"
    part(s, "tsd_d2a", desc, BRIDGE_OUT)
    s.pin(0, 0, "D", 1).pin(112, 0, "OUT", 2)
    s.save("d2a")
    subckt("tsd_d2a", "d out", BRIDGE_OUT,
           ["u1 d2a out d vol={vol} voh={voh} rout={rout} trise={trise} tfall={tfall}"], desc)


def a2d():
    s = Sym()
    s.rect(16, -24, 96, 24)
    s.text(56, 0, "Center", "A/D", 1)
    s.line(0, 0, 16, 0).line(96, 0, 112, 0)
    s.win(0, 16, -40).win(3, 16, 40)
    desc = "Analog to logic bridge (event-driven logic): D goes to 1 when IN rises above vih and to 0 when it falls below vil; the crossing time is located exactly"
    part(s, "tsd_a2d", desc, "vil=1.5 vih=3.5")
    s.pin(0, 0, "IN", 1).pin(112, 0, "D", 2)
    s.save("a2d")
    subckt("tsd_a2d", "in d", "vil=1.5 vih=3.5", ["u1 a2d d in vil={vil} vih={vih}"], desc)


def dac4():
    s = Sym()
    s.rect(16, 0, 112, 128)
    s.text(64, 112, "Center", "DAC", 1)
    for k in range(4):
        y = 16 + 32 * k
        s.line(0, y, 16, y)
        s.text(22, y, "Left", f"D{k}", 1)
    s.line(112, 64, 128, 64)
    s.text(106, 64, "Right", "OUT", 1)
    s.win(0, 24, -16).win(3, 24, 144)
    desc = "4-bit DAC (event-driven logic): OUT = vol + code*(voh-vol)/16 behind rout, ramping over trise; D0 is the least significant bit"
    part(s, "tsd_dac4", desc, "vol=0 voh=5 rout=1 trise=1n")
    for k in range(4):
        s.pin(0, 16 + 32 * k, f"D{k}", k + 1)
    s.pin(128, 64, "OUT", 5)
    s.save("dac4")
    body = [f"b{k} buf c[{k}] d{k}" for k in range(4)]
    body.append("u1 dac out c[3:0] vol={vol} voh={voh} rout={rout} trise={trise}")
    subckt("tsd_dac4", "d0 d1 d2 d3 out", "vol=0 voh=5 rout=1 trise=1n", body, desc)


def adc4():
    s = Sym()
    s.rect(16, 0, 112, 128)
    s.text(64, 112, "Center", "ADC", 1)
    s.line(0, 64, 16, 64)
    s.text(22, 64, "Left", "IN", 1)
    for k in range(4):
        y = 16 + 32 * k
        s.line(112, y, 128, y)
        s.text(106, y, "Right", f"Q{k}", 1)
    s.win(0, 24, -16).win(3, 24, 144)
    desc = "4-bit ADC (event-driven logic): Q = round((IN-vol)/((voh-vol)/16)), saturated; each code change is located in time"
    part(s, "tsd_adc4", desc, "vol=0 voh=5")
    s.pin(0, 64, "IN", 1)
    for k in range(4):
        s.pin(128, 16 + 32 * k, f"Q{k}", k + 2)
    s.save("adc4")
    body = ["u1 adc c[3:0] in vol={vol} voh={voh}"]
    body += [f"b{k} buf q{k} c[{k}]" for k in range(4)]
    subckt("tsd_adc4", "in q0 q1 q2 q3", "vol=0 voh=5", body, desc)


def tff():
    s = Sym()
    s.rect(16, 0, 96, 96)
    s.line(0, 16, 16, 16).line(0, 64, 16, 64)
    s.line(96, 16, 112, 16).line(96, 64, 112, 64)
    clock_wedge(s, 16, 64)
    s.text(22, 16, "Left", "T", 1)
    s.text(90, 16, "Right", "Q", 1)
    s.text(90, 64, "Right", "Q", 1)
    s.line(80, 54, 90, 54)
    s.win(0, 24, -16).win(3, 24, 112)
    desc = "Toggle flip-flop (event-driven logic): Q toggles on the rising CLK edge while T = 1"
    part(s, "tsd_tff", desc, "tpd=0 ic=0")
    s.pin(0, 16, "T", 1).pin(0, 64, "CLK", 2).pin(112, 16, "Q", 3).pin(112, 64, "QB", 4)
    s.save("tff")
    subckt("tsd_tff", "t clk q qb", "tpd=0 ic=0", ["u1 tff q qb t clk tpd={tpd} ic={ic}"], desc)


def dff():
    s = Sym()
    s.rect(16, 0, 96, 96)
    s.line(0, 16, 16, 16).line(0, 64, 16, 64)
    s.line(96, 16, 112, 16).line(96, 64, 112, 64)
    clock_wedge(s, 16, 64)
    s.text(22, 16, "Left", "D", 1)
    s.text(90, 16, "Right", "Q", 1)
    s.text(90, 64, "Right", "Q", 1)
    s.line(80, 54, 90, 54)
    s.win(0, 24, -16).win(3, 24, 112)
    desc = "D flip-flop (event-driven logic): Q takes D on the rising CLK edge"
    part(s, "tsd_dff", desc, "tpd=0 ic=0")
    s.pin(0, 16, "D", 1).pin(0, 64, "CLK", 2).pin(112, 16, "Q", 3).pin(112, 64, "QB", 4)
    s.save("dff")
    subckt("tsd_dff", "d clk q qb", "tpd=0 ic=0", ["u1 dff q qb d clk tpd={tpd} ic={ic}"], desc)


def write_lib():
    out = [
        "* TurboSpice event-driven logic parts (library/sym/Logic/).",
        "* Each subcircuit's body is a .digital block (docs/spec/digital.md), a",
        "* TurboSpice extension: these parts do not run in LTspice.",
        "* Generated by library/tools/gen_logic.py; edit it there. MIT OR Apache-2.0.",
        "",
    ]
    for name, ports, params, body, doc in SUBCKTS:
        out.append(f"* {doc}")
        out.append(f".subckt {name} {ports}" + (f" params: {params}" if params else ""))
        out.append(".digital")
        out += body
        out.append(".enddigital")
        out.append(f".ends {name}")
        out.append("")
    SUB.write_bytes(("\n".join(out)).encode("ascii"))


def main():
    gate2("and2", "and", "2-input AND gate (event-driven logic)")
    gate2("nand2", "nand", "2-input NAND gate (event-driven logic)")
    gate2("or2", "or", "2-input OR gate (event-driven logic)")
    gate2("nor2", "nor", "2-input NOR gate (event-driven logic)")
    gate2("xor2", "xor", "2-input XOR gate (event-driven logic)")
    inverter("not", True, "Inverter (event-driven logic)")
    inverter("buffer", False, "Buffer (event-driven logic)")
    tristate()
    dff()
    dff_reset()
    tff()
    counter4()
    clock()
    mux2()
    tie(0)
    tie(1)
    d2a()
    a2d()
    dac4()
    adc4()
    write_lib()


if __name__ == "__main__":
    main()
