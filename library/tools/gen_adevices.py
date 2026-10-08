#!/usr/bin/env python3
"""Generate the symbols for LTspice's built-in behavioural devices:
the A-device gates, flip-flops and special functions (Digital/,
SpecialFunctions/) and the O-umlaut transconductance device (odev, odev2).

Pin names, pin positions, SpiceOrder, the Prefix and SpiceModel (the
built-in device kind) match LTspice's symbols of the same name, so existing
.asc files connect and netlist the same way (interoperability facts, listed
in re/docs/formats/library-inventory.md section 5). The artwork and the
descriptions are our own.

Writes library/sym/ and library/sym-iec/ (identical: these symbols have no
resistor or capacitor bodies). Run: python3 library/tools/gen_adevices.py

By default only odev/odev2 are written. The A-device symbols, like LTspice's,
have gaps in SpiceOrder (pins 1..8 with only the used ones present), which
crates/tspice-schematic/tests/library_symbols.rs currently rejects; pass
--with-adevices to write them once that check allows gaps for Prefix A.
"""
import sys
from pathlib import Path

ARGV = list(sys.argv)            # gen_passives_misc clears sys.argv on import

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import gen_passives_misc as gpm  # noqa: E402
import gen_primitives as gp  # noqa: E402

Sym = gpm.Sym


class AnsiSym(Sym):
    def save(self, name):
        """Windows-1252, as LTspice writes symbols whose text is all 8-bit
        (the odev prefix is U+00D6)."""
        lines = ["Version 4", f"SymbolType {self.kind}"] + self.g + self.t + self.w + self.a + self.p
        path = gp.OUT / f"{name}.asy"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(("\r\n".join(lines) + "\r\n").encode("cp1252"))


def label(s, x, y, txt, just="Left"):
    s.text(x, y, just, txt, 0)


def bubble(s, x, y):
    """Inversion bubble whose left edge is at (x, y)."""
    s.circle(x, y - 4, x + 8, y + 4)


def adev(s, kind, desc):
    s.attr("Prefix", "A").attr("SpiceModel", kind).attr("Description", desc)


# ------------------------------------------------------------------ gates
def gate(name, kind):
    """AND / OR / XOR with five inputs, complementary outputs and com."""
    s = Sym()
    x0 = -16 if kind == "and" else -24 if kind == "or" else -32
    xin = -32 if kind != "xor" else -48
    if kind == "and":
        s.line(-16, 24, -16, 104).line(-16, 24, 0, 24).line(-16, 104, 0, 104)
        s.arc(-24, 24, 24, 104, 0, 104, 0, 24)
        q_edge = 22
    else:
        # OR body: concave back, two curved sides meeting at the tip,
        # drawn as short segments (quadratic Bezier sides).
        def bez(p0, p1, p2, n=8):
            return [(round((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0]),
                     round((1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]))
                    for t in (k / n for k in range(n + 1))]
        tip = (x0 + 48, 64)
        s.poly(*bez((x0, 24), (x0 + 12, 64), (x0, 104), 6))
        s.poly(*bez((x0, 24), (x0 + 36, 24), tip))
        s.poly(*bez((x0, 104), (x0 + 36, 104), tip))
        if kind == "xor":
            s.poly(*bez((x0 - 8, 24), (x0 + 4, 64), (x0 - 8, 104), 6))
        q_edge = x0 + 40
    # inputs a..e; e only gets a stub so it does not run into com
    for k, y in enumerate((32, 48, 64, 80, 96)):
        end = x0 + 2 if k < 4 else xin + 8
        s.line(xin, y, end, y)
    # outputs
    qx = 32 if kind != "xor" else 16
    s.line(min(q_edge, qx), 48, qx, 48)
    bubble(s, q_edge, 80)
    s.line(q_edge + 8, 80, 32, 80)
    label(s, x0 + 6, 64, kind.upper())
    s.win(0, 16, 8).win(3, 16, 120)
    descs = {
        "and": "Behavioural AND gate: up to five inputs, Q and inverted output",
        "or": "Behavioural OR gate: up to five inputs, Q and inverted output",
        "xor": "Behavioural XOR gate: up to five inputs, Q and inverted output",
    }
    adev(s, kind.upper(), descs[kind])
    for k, (n, y) in enumerate(zip("abcde", (32, 48, 64, 80, 96))):
        s.pin(xin, y, n, k + 1)
    s.pin(32, 80, "_Q", 6).pin(qx, 48, "Q", 7).pin(-16, 96, "com", 8)
    s.save(f"Digital/{name}")


def hysteresis(s, x, y):
    """Small Schmitt loop glyph centred on (x, y)."""
    s.line(x - 6, y + 4, x + 2, y + 4).line(x + 2, y + 4, x + 2, y - 4)
    s.line(x - 2, y - 4, x + 6, y - 4).line(x - 2, y - 4, x - 2, y + 4)


def buffer(name, kind, desc, schmitt=False, outs=("Q",), diff=False):
    """Triangle buffers. Single-output forms: in (0,64), out (64,64),
    com (0,80). Complementary or differential forms: triangle 32..96."""
    s = Sym()
    wide = len(outs) == 2 or diff
    if wide:
        s.poly((16, 32), (56, 64), (16, 96), (16, 32))
        tip, bot = 56, 96
    else:
        s.poly((16, 40), (48, 64), (16, 88), (16, 40))
        tip, bot = 48, 88
    if diff:
        s.line(0, 48, 16, 48).line(0, 80, 16, 80)
        label(s, 20, 48, "+")
        label(s, 20, 80, "-")
    else:
        s.line(0, 64, 16, 64)
    com_y = 96 if wide else 80
    if com_y < bot:
        s.line(0, com_y, 16, com_y)
    if schmitt:
        hysteresis(s, 28, 64)
    if len(outs) == 2:
        # Q above, inverted below, leaving the slanted faces at y=48 / y=80
        s.line(36, 48, 64, 48)
        bubble(s, 36, 80)
        s.line(44, 80, 64, 80)
    elif outs[0] == "_Q":
        bubble(s, tip, 64)
        s.line(tip + 8, 64, 64, 64)
    else:
        s.line(tip, 64, 64, 64)
    s.win(0, 8, 16 if wide else 32).win(3, 8, 120 if wide else 104)
    adev(s, kind, desc)
    if diff:
        s.pin(0, 48, "in+", 1).pin(0, 80, "in-", 2)
    else:
        s.pin(0, 64, "in", 1)
    if len(outs) == 2:
        s.pin(64, 80, "_Q", 6).pin(64, 48, "Q", 7)
    elif outs[0] == "_Q":
        s.pin(64, 64, "_Q", 6)
    else:
        s.pin(64, 64, "Q", 7)
    s.pin(0, com_y, "com", 8)
    s.save(f"Digital/{name}")


def dflop():
    s = Sym()
    s.rect(-64, 16, 64, 128)
    s.line(-80, 48, -64, 48).line(-80, 96, -64, 96)
    s.poly((-64, 88), (-52, 96), (-64, 104))          # clock wedge
    s.line(0, 0, 0, 16).line(0, 128, 0, 144)
    s.line(64, 48, 80, 48).line(64, 96, 96, 96)
    s.line(-80, 144, -48, 144).line(-48, 144, -48, 128)
    label(s, -58, 48, "D")
    label(s, -48, 96, "CLK")
    label(s, 0, 28, "PRE", "Center")
    label(s, 0, 116, "CLR", "Center")
    label(s, 58, 48, "Q", "Right")
    label(s, 58, 96, "Q̅".encode("ascii", "ignore").decode() or "Q", "Right")
    s.line(50, 88, 58, 88)                             # overbar on the second Q
    s.win(0, 8, -16).win(3, 8, 168)
    adev(s, "DFLOP", "Behavioural D flip-flop, rising-edge clock, asynchronous preset and clear")
    s.pin(-80, 48, "D", 1).pin(-80, 96, "CLK", 3).pin(0, 0, "PRE", 4).pin(0, 144, "CLR", 5)
    s.pin(96, 96, "_Q", 6).pin(80, 48, "Q", 7).pin(-80, 144, "com", 8)
    s.save("Digital/dflop")


def srflop():
    s = Sym()
    s.rect(-32, 16, 32, 112)
    s.line(-48, 48, -32, 48).line(-48, 96, -32, 96)
    s.line(32, 48, 48, 48).line(32, 96, 64, 96)
    s.line(-48, 128, -16, 128).line(-16, 128, -16, 112)
    label(s, -26, 48, "S")
    label(s, -26, 96, "R")
    label(s, 26, 48, "Q", "Right")
    label(s, 26, 96, "Q", "Right")
    s.line(14, 88, 22, 88)
    s.win(0, -40, 0).win(3, -40, 152)
    adev(s, "SRFLOP", "Behavioural set-reset flip-flop (level sensitive)")
    s.pin(-48, 48, "S", 1).pin(-48, 96, "R", 2).pin(64, 96, "_Q", 6).pin(48, 48, "Q", 7).pin(-48, 128, "com", 8)
    s.save("Digital/srflop")


def counter():
    s = Sym()
    s.rect(-64, -32, 128, 112)
    s.line(-80, 32, -64, 32)
    s.poly((-64, 24), (-52, 32), (-64, 40))
    s.line(128, 0, 144, 0).line(128, 64, 144, 64)
    s.line(-80, 128, -48, 128).line(-48, 128, -48, 112)
    label(s, -48, 32, "CLK")
    label(s, 122, 0, "Phi1", "Right")
    label(s, 122, 64, "Phi2", "Right")
    label(s, 32, 88, "/N", "Center")
    s.win(0, -64, -80).win(3, -64, 152)
    adev(s, "COUNTER", "Behavioural counter / frequency divider (set cycles= and duty=)")
    s.pin(-80, 32, "CLK", 1).pin(144, 64, "Phi2", 6).pin(144, 0, "Phi1", 7).pin(-80, 128, "com", 8)
    s.save("Digital/counter")


def phidet():
    s = Sym()
    s.rect(-16, -40, 80, 32)
    s.line(-32, -16, -16, -16).line(-32, 16, -16, 16).line(80, 0, 96, 0)
    s.line(-32, 48, 0, 48).line(0, 48, 0, 32)
    label(s, -10, -16, "a")
    label(s, -10, 16, "b")
    label(s, 32, -24, "PFD", "Center")
    label(s, 74, 0, "Q", "Right")
    s.win(0, 8, -64, "Center").win(3, 0, 64)
    adev(s, "PHASEDET", "Behavioural phase/frequency detector (charge-pump output); keep input edges finite")
    s.pin(-32, -16, "a", 1).pin(-32, 16, "b", 2).pin(96, 0, "Q", 7).pin(-32, 48, "com", 8)
    s.save("Digital/phidet")


# --------------------------------------------------------- special functions
def ota(name, inv_y, non_y, mult=None, supplies=False):
    """Transconductance amplifier. Triangle back at x=-16, tip at (40, 64)."""
    s = Sym()
    s.poly((-16, 24), (40, 64), (-16, 104), (-16, 24))
    s.line(-32, inv_y, -16, inv_y).line(-32, non_y, -16, non_y)
    label(s, -12, inv_y, "-")
    label(s, -12, non_y, "+")
    s.line(40, 64, 48, 64)
    com_y = 96 if mult in (None, "single") else 112
    if com_y == 96:
        s.line(-32, 96, -16, 96)
    else:
        s.line(-32, 112, -24, 112).line(-24, 112, -24, 98).line(-24, 98, -16, 98)
    if mult == "single":
        s.line(32, 96, 32, 70)
        label(s, 30, 82, "x", "Right")
    elif mult == "diff":
        s.line(0, 112, 0, 93)
        s.line(48, 112, 48, 88).line(48, 88, 24, 76)
        label(s, 4, 104, "-")
        label(s, 44, 104, "+", "Right")
    if supplies:
        s.line(-48, 16, 0, 16).line(0, 16, 0, 36)
        s.line(-48, 112, -40, 112).line(-40, 112, -40, 120)
        label(s, -44, 8, "+V")
        label(s, -48, 128, "-V")
    s.win(0, 0, 32).win(3, 0 if mult is None else 40 if mult == "single" else 56, 104 if mult in (None, "single") else 120)
    adev(s, "OTA", "Behavioural operational transconductance amplifier" + (
        "" if mult is None else " with multiplying input" if mult == "single" else " with differential multiplying input"))
    s.pin(-32, inv_y, "invin", 1).pin(-32, non_y, "noninvin", 2)
    if mult == "single":
        s.pin(32, 96, "mult", 3)
    elif mult == "diff":
        s.pin(48, 112, "mult+", 3).pin(0, 112, "mult-", 4)
    if supplies:
        s.pin(-48, 112, "-V", 5).pin(-48, 16, "+V", 6)
    s.pin(48, 64, "out", 7).pin(-32, com_y, "com", 8)
    s.save(f"SpecialFunctions/{name}")


def modulate(name, quad):
    s = Sym()
    s.rect(16, -24, 128, 88)
    s.line(0, 0, 16, 0).line(0, 64, 16, 64)
    s.line(0, 96, 32, 96).line(32, 96, 32, 88)
    label(s, 22, 0, "FM")
    label(s, 22, 64, "AM")
    # a sine glyph
    s.arc(52, 20, 72, 44, 72, 32, 52, 32).arc(72, 20, 92, 44, 72, 32, 92, 32)
    if quad:
        s.line(128, 0, 144, 0).line(128, 64, 144, 64)
        label(s, 122, 0, "SIN", "Right")
        label(s, 122, 64, "COS", "Right")
    else:
        s.line(128, 32, 144, 32)
    s.win(0, 16, -48).win(3, 16, 120)
    adev(s, "MODULATOR", "Behavioural VCO / modulator: sine output with AM and FM inputs" + (
        ", plus a quadrature (cosine) output" if quad else ""))
    s.pin(0, 0, "FM", 1).pin(0, 64, "AM", 2)
    if quad:
        s.pin(144, 64, "COS", 6).pin(144, 0, "SIN", 7)
    else:
        s.pin(144, 32, "Q", 7)
    s.pin(0, 96, "com", 8)
    s.save(f"SpecialFunctions/{name}")


def sample():
    s = Sym()
    s.rect(-64, -56, 80, 80)
    for y in (-32, 0, 32, 64):
        s.line(-80, y, -64, y)
    s.line(80, 16, 96, 16)
    s.line(-80, 96, -48, 96).line(-48, 96, -48, 80)
    label(s, -58, -32, "+")
    label(s, -58, 0, "-")
    label(s, -58, 32, "CLK")
    label(s, -58, 64, "S/H")
    label(s, 8, -40, "S&H", "Center")
    s.win(0, -64, -80).win(3, -64, 120)
    adev(s, "SAMPLEHOLD", "Behavioural sample-and-hold: samples on a CLK edge or tracks while S/H is high")
    s.pin(-80, -32, "in+", 1).pin(-80, 0, "in-", 2).pin(-80, 32, "CLK", 3).pin(-80, 64, "S/H", 4)
    s.pin(96, 16, "out", 7).pin(-80, 96, "com", 8)
    s.save("SpecialFunctions/sample")


def varistor():
    s = Sym()
    s.line(-16, 32, 8, 32).line(8, 32, 8, 44)
    s.rect(0, 44, 16, 84)
    s.line(-4, 88, 20, 40)
    s.line(8, 84, 8, 96).line(8, 96, -16, 96)
    s.line(-32, 48, -20, 48).line(-32, 80, -20, 80)
    label(s, -18, 48, "+")
    label(s, -18, 80, "-")
    s.win(0, 24, 32).win(3, 24, 104)
    adev(s, "VARISTOR", "Voltage-controlled varistor: out-com clamps at the voltage between the control inputs")
    s.pin(-32, 48, "invin", 1).pin(-32, 80, "noninvin", 2).pin(-16, 32, "out", 7).pin(-16, 96, "com", 8)
    s.save("SpecialFunctions/varistor")


def odev(name, minus_y):
    s = AnsiSym()
    s.poly((-16, -28), (32, 0), (-16, 28), (-16, -28))
    s.line(0, -32, 0, -19).line(0, 32, 0, 19)
    s.line(32, 0, 48, 0)
    s.line(-32, -16, -16, -16).line(-32, 16, -16, 16)
    label(s, -12, minus_y, "-")
    label(s, -12, -minus_y, "+")
    label(s, 4, 0, "gm")
    s.win(0, 16, -32).win(3, 16, 32)
    s.attr("Prefix", "Ö")
    s.attr("Description", "Transconductance device. Parameters: Gm1 (linear transconductance), "
                          "Gm2 (second-order term), Ibias (quiescent supply current)")
    s.pin(48, 0, "OUT", 1).pin(0, -32, "+V", 2).pin(0, 32, "-V", 3)
    s.pin(-32, minus_y, "-IN", 4).pin(-32, -minus_y, "+IN", 5)
    s.save(f"SpecialFunctions/{name}")


def build(adevices):
    odev("odev", -16)
    odev("odev2", 16)
    if not adevices:
        return
    for g in ("and", "or", "xor"):
        gate(g, g)
    buffer("buf", "BUF", "Behavioural buffer with complementary outputs", outs=("Q", "_Q"))
    buffer("buf1", "BUF", "Behavioural buffer")
    buffer("inv", "BUF", "Behavioural inverter", outs=("_Q",))
    buffer("schmitt", "SCHMITT", "Behavioural Schmitt-trigger buffer with complementary outputs",
           schmitt=True, outs=("Q", "_Q"))
    buffer("schmtbuf", "SCHMITT", "Behavioural Schmitt-trigger buffer", schmitt=True)
    buffer("schmtinv", "SCHMITT", "Behavioural Schmitt-trigger inverter", schmitt=True, outs=("_Q",))
    buffer("diffschmitt", "SCHMITT", "Behavioural Schmitt trigger, differential input, complementary outputs",
           schmitt=True, outs=("Q", "_Q"), diff=True)
    buffer("diffschmtbuf", "SCHMITT", "Behavioural Schmitt-trigger buffer with differential input",
           schmitt=True, diff=True)
    buffer("diffschmtinv", "SCHMITT", "Behavioural Schmitt-trigger inverter with differential input",
           schmitt=True, outs=("_Q",), diff=True)
    dflop()
    srflop()
    counter()
    phidet()
    ota("ota", 48, 80)
    ota("ota2", 80, 48)
    ota("mota", 48, 80, "single")
    ota("mota2", 80, 48, "single")
    ota("mota3", 48, 80, "diff")
    ota("mota8", 48, 80, "diff", supplies=True)
    modulate("modulate", False)
    modulate("modulate2", True)
    sample()
    varistor()


def main():
    adevices = "--with-adevices" in ARGV
    for _style, out in gpm.out_dirs():
        gp.OUT = out
        build(adevices)


if __name__ == "__main__":
    main()
