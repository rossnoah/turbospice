"""Symbols for turbo-spice's IC models (library/sub/*.sub). Called by gen_ics.py.

The artwork is our own. Where LTspice ships a standard symbol of the same name
(Misc/NE555), the pin positions, names, SpiceOrder and netlisting attributes
match it so existing .asc files connect and netlist the same way. Every other
symbol is new and follows the same conventions: Prefix X, Value = part name,
SpiceModel = <part>.sub (the netlister adds `.lib <part>.sub`, found in
library/sub), Value2 = the subcircuit name; parameters go on SpiceLine.
"""
from gen_primitives import Sym, triangle


def part(s, name, desc, spiceline=None, spiceline2=None):
    s.attr("Value", name).attr("Prefix", "X").attr("SpiceModel", f"{name}.sub").attr("Value2", name)
    if spiceline:
        s.attr("SpiceLine", spiceline)
    if spiceline2:
        s.attr("SpiceLine2", spiceline2)
    s.attr("Description", desc)


def box_pins(s, pins):
    """pins: (x, y, name, order, side); draws a stub from the pin to the box edge."""
    for x, y, name, order, side in pins:
        if side == "L":
            s.line(x, y, x + 16, y)
        elif side == "R":
            s.line(x, y, x - 16, y)
        elif side == "T":
            s.line(x, y, x, y + 16)
        else:
            s.line(x, y, x, y - 16)
    for x, y, name, order, side in pins:
        just = {"L": "LEFT", "R": "RIGHT", "T": "TOP", "B": "BOTTOM"}[side]
        s.pin(x, y, name, order, just, 20 if side in "LR" else 18)


# ---------------------------------------------------------------- op amps, comparators
def amp5(path, name, desc, comparator=False, spiceline=None, spiceline2=None, emitter=False):
    """5-pin amplifier, pins as LTspice's opamp2: In+ In- V+ V- OUT."""
    s = Sym()
    triangle(s, -24, 32, 24, 104)
    s.line(-32, 80, -24, 80).line(-32, 48, -24, 48)
    s.line(0, 32, 0, 37).line(0, 91, 0, 96)
    s.text(-18, 48, "Left", "-", 1).text(-18, 80, "Left", "+", 1)
    if comparator:
        # hysteresis glyph inside the body
        s.poly((-6, 70), (2, 70), (2, 58), (10, 58))
        s.poly((-2, 70), (6, 70), (6, 58), (14, 58))
    s.win(0, 24, 16).win(3, 24, 112)
    part(s, name, desc, spiceline, spiceline2)
    s.pin(-32, 80, "In+", 1).pin(-32, 48, "In-", 2).pin(0, 32, "V+", 3).pin(0, 96, "V-", 4)
    if emitter:
        # open-collector output with its emitter brought out (LM311 style)
        s.line(10, 76, 32, 96)
        s.text(14, 92, "Left", "E", 0)
        s.pin(32, 64, "COL", 5).pin(32, 96, "EMIT", 6)
    else:
        s.pin(32, 64, "OUT", 5)
    s.save(f"{path}/{name}")


# ---------------------------------------------------------------- instrumentation and current-sense amps
def inamp(name, desc):
    """8-pin instrumentation amplifier, pins in package order RG1 IN- IN+ V- REF OUT V+ RG2."""
    s = Sym()
    triangle(s, -32, 48, 0, 128)
    s.line(-48, 16, -32, 16).line(-48, 48, -32, 48).line(-48, 80, -32, 80).line(-48, 112, -32, 112)
    s.line(0, 0, 0, 26).line(0, 128, 0, 102).line(32, 112, 32, 77).line(48, 64, 64, 64)
    s.text(-26, 16, "Left", "-", 1).text(-26, 112, "Left", "+", 1)
    s.text(-26, 48, "Left", "RG", 0).text(-26, 80, "Left", "RG", 0).text(36, 104, "Left", "REF", 0)
    s.win(0, 24, 8).win(3, 24, 136)
    part(s, name, desc)
    s.pin(-48, 48, "RG1", 1).pin(-48, 16, "IN-", 2).pin(-48, 112, "IN+", 3).pin(0, 128, "V-", 4)
    s.pin(32, 112, "REF", 5).pin(64, 64, "OUT", 6).pin(0, 0, "V+", 7).pin(-48, 80, "RG2", 8)
    s.save(f"OpAmps/{name}")


def csa(name, desc):
    """Current-sense amplifier, pins OUT GND IN+ IN- VS."""
    s = Sym()
    s.rect(-48, -32, 48, 32)
    box_pins(s, [(64, 0, "OUT", 1, "R"), (0, 48, "GND", 2, "B"), (-64, -16, "IN+", 3, "L"),
                 (-64, 16, "IN-", 4, "L"), (0, -48, "VS", 5, "T")])
    s.text(-28, -16, "Left", "+", 1).text(-28, 16, "Left", "-", 1)
    s.win(0, 0, -56, "Bottom").win(3, 0, 72, "Top")
    part(s, name, desc)
    s.save(f"CurrentMonitors/{name}")


# ---------------------------------------------------------------- 555 (LTspice-compatible pins)
def ne555():
    s = Sym()
    s.rect(-96, -128, 96, 128)
    s.arc(-16, -144, 16, -112, 16, -128, -16, -128)        # pin-1 notch
    box_pins(s, [(-112, -96, "GND", 1, "L"), (-112, -32, "TRIG", 2, "L"), (-112, 32, "OUT", 3, "L"),
                 (-112, 96, "RST", 4, "L"), (112, 96, "CV", 5, "R"), (112, 32, "THRS", 6, "R"),
                 (112, -32, "DIS", 7, "R"), (112, -96, "Vcc", 8, "R")])
    s.text(0, 0, "Center", "555", 2)
    s.win(0, 0, -152, "Center").win(3, 0, 152, "Center")
    part(s, "NE555", "555 timer (bipolar NE555, behavioural): thresholds 2/3 and 1/3 VCC, "
         "reset, open-collector discharge, 200 mA output")
    s.save("Misc/NE555")


# ---------------------------------------------------------------- crystal
def xtal4():
    s = Sym()
    s.rect(-12, 20, 12, 44)                                # quartz blank
    s.line(-20, 16, -20, 48).line(20, 16, 20, 48)           # electrodes
    s.line(-32, 32, -20, 32).line(20, 32, 32, 32)
    s.rect(-28, 4, 28, 60)                                  # metal lid (dashed would be nicer)
    s.line(-16, 60, -16, 64).line(16, 60, 16, 64)
    s.win(0, 0, -12, "Center").win(3, 0, 88, "Center")
    part(s, "XTAL4", "Quartz crystal, 4-pad SMD package with case pins (Butterworth-Van Dyke)",
         "F=16Meg ESR=30 C1=4f C0=2p Ccase=0.5p")
    s.pin(-32, 32, "X1", 1).pin(-16, 64, "CASE1", 2).pin(32, 32, "X2", 3).pin(16, 64, "CASE2", 4)
    s.save("Misc/XTAL4")


# ---------------------------------------------------------------- references
def tl431():
    s = Sym()
    s.line(0, -48, 0, -10).line(0, 10, 0, 48)
    s.poly((-14, 10), (14, 10), (0, -10), (-14, 10))      # diode, cathode on top
    s.poly((-14, -14), (-14, -10), (14, -10), (14, -6))
    s.line(-48, 0, -7, 0)                                   # reference input
    s.win(0, 24, -24).win(3, 24, 24)
    part(s, "TL431", "Adjustable shunt regulator, 2.495 V reference (TL431-class, behavioural)")
    s.pin(0, -48, "K", 1).pin(0, 48, "A", 2).pin(-48, 0, "REF", 3)
    s.save("References/TL431")


def shunt_ref(name, desc):
    """Two-terminal shunt reference (zener-style), cathode on top."""
    s = Sym()
    s.line(0, -48, 0, -10).line(0, 10, 0, 48)
    s.poly((-14, 10), (14, 10), (0, -10), (-14, 10))
    s.poly((-14, -14), (-14, -10), (14, -10), (14, -6))
    s.rect(-24, -24, 24, 24)
    s.win(0, 32, -24).win(3, 32, 24)
    part(s, name, desc)
    s.pin(0, -48, "K", 1).pin(0, 48, "A", 2)
    s.save(f"References/{name}")


def ref3025():
    s = Sym()
    s.rect(-48, -32, 48, 32)
    box_pins(s, [(-64, 0, "IN", 1, "L"), (64, 0, "OUT", 2, "R"), (0, 48, "GND", 3, "B")])
    s.win(0, 0, -40, "Bottom").win(3, 0, 64, "Top")
    part(s, "REF3025", "2.5 V series voltage reference, 42 uA, 1 mV dropout (REF30xx-class)")
    s.save("References/REF3025")


# ---------------------------------------------------------------- power
def regulator(name, desc, third="GND"):
    s = Sym()
    s.rect(-48, -32, 48, 32)
    pins = [(-64, 0, "IN", 1, "L"), (64, 0, "OUT", 2, "R"), (0, 48, third, 3, "B")]
    if third == "ADJ":                                      # LM317 order: IN ADJ OUT
        pins = [(-64, 0, "IN", 1, "L"), (0, 48, "ADJ", 2, "B"), (64, 0, "OUT", 3, "R")]
    box_pins(s, pins)
    s.win(0, 0, -40, "Bottom").win(3, 0, 64, "Top")
    part(s, name, desc)
    s.save(f"PowerProducts/{name}")


def buck():
    s = Sym()
    s.rect(-64, -64, 64, 64)
    box_pins(s, [(-80, -32, "VIN", 1, "L"), (-80, 32, "EN", 2, "L"), (80, 32, "FB", 3, "R"),
                 (0, 80, "COMP", 4, "B"), (80, -32, "SW", 5, "R"), (-32, 80, "GND", 6, "B")])
    s.win(0, 0, -72, "Bottom").win(3, 0, 104, "Top")
    part(s, "GenericBuck", "Peak-current-mode PWM buck regulator, 500 kHz, 3 A switch (generic, "
         "behavioural; external catch diode)", "Fsw=500k Vref=0.8 Ilim=3 Tss=1m")
    s.save("PowerProducts/GenericBuck")


def boost():
    s = Sym()
    s.rect(-64, -64, 64, 64)
    box_pins(s, [(-80, -32, "VIN", 1, "L"), (-80, 32, "EN", 2, "L"), (80, 32, "FB", 3, "R"),
                 (0, 80, "COMP", 4, "B"), (80, -32, "SW", 5, "R"), (-32, 80, "GND", 6, "B")])
    s.win(0, 0, -72, "Bottom").win(3, 0, 104, "Top")
    part(s, "GenericBoost", "Peak-current-mode PWM boost regulator, 600 kHz, 2.5 A switch (generic, "
         "behavioural; external rectifier diode)", "Fsw=600k Vref=1 Ilim=2.5 Tss=1m")
    s.save("PowerProducts/GenericBoost")


def buck_boost():
    s = Sym()
    s.rect(-64, -80, 64, 80)
    box_pins(s, [(-80, -48, "VIN", 1, "L"), (-80, 48, "EN", 2, "L"), (80, 48, "FB", 3, "R"),
                 (16, 96, "COMP", 4, "B"), (-32, -96, "SW1", 5, "T"), (32, -96, "SW2", 6, "T"),
                 (80, -48, "VOUT", 7, "R"), (-32, 96, "GND", 8, "B")])
    s.win(0, 0, -112, "Bottom").win(3, 0, 120, "Top")
    part(s, "GenericBuckBoost", "Four-switch synchronous buck-boost regulator, 1 MHz, 2 A, peak current "
         "mode (generic, behavioural; inductor from SW1 to SW2)", "Fsw=1Meg Vref=0.5 Ilim=2 Tss=0.5m")
    s.save("PowerProducts/GenericBuckBoost")


def uc3843():
    s = Sym()
    s.rect(-80, -80, 80, 80)
    s.arc(-16, -96, 16, -64, 16, -80, -16, -80)            # pin-1 notch
    box_pins(s, [(-96, -48, "COMP", 1, "L"), (-96, -16, "VFB", 2, "L"), (-96, 16, "ISENSE", 3, "L"),
                 (-96, 48, "RT/CT", 4, "L"), (96, 48, "GND", 5, "R"), (96, 16, "OUTPUT", 6, "R"),
                 (96, -16, "VCC", 7, "R"), (96, -48, "VREF", 8, "R")])
    s.win(0, 0, -104, "Bottom").win(3, 0, 104, "Top")
    part(s, "UC3843", "Current-mode PWM controller for flyback/forward/boost, 8.4/7.6 V UVLO, "
         "1 A gate drive (UC3843-class)")
    s.save("PowerProducts/UC3843")


def gate_driver():
    s = Sym()
    triangle(s, -32, 32, 16, 112)
    s.line(-48, 48, -32, 48).line(-48, 80, -32, 80).line(32, 64, 48, 64)
    s.circle(-40, 76, -32, 84)                              # inverting enable bubble
    s.line(0, 0, 0, 32).line(0, 96, 0, 128)
    s.text(-26, 48, "Left", "+", 1).text(-26, 80, "Left", "-", 1)
    s.win(0, 40, 8).win(3, 40, 120)
    part(s, "UCC27517", "4 A/4 A low-side gate driver, 13 ns, TTL inputs with hysteresis "
         "(UCC27517-class)")
    s.pin(0, 0, "VDD", 1).pin(0, 128, "GND", 2).pin(-48, 48, "IN+", 3).pin(-48, 80, "IN-", 4)
    s.pin(48, 64, "OUT", 5)
    s.save("PowerProducts/UCC27517")


# ---------------------------------------------------------------- optocoupler
def opto():
    s = Sym()
    s.rect(-80, -80, 80, 80)
    s.line(-96, -48, -48, -48).line(-48, -48, -48, -12).line(-48, 12, -48, 48).line(-48, 48, -96, 48)
    s.poly((-62, -12), (-34, -12), (-48, 12), (-62, -12))   # LED, anode on top
    s.line(-62, 12, -34, 12)
    s.poly((-22, -8), (-6, 4)).poly((-22, 4), (-6, 16))     # light
    s.poly((-12, 4), (-6, 4), (-8, -2)).poly((-12, 16), (-6, 16), (-8, 10))
    s.line(24, -24, 24, 24)                                 # phototransistor base bar
    s.poly((24, -8), (48, -32), (48, -48), (96, -48))
    s.poly((24, 8), (48, 32), (48, 48), (96, 48))
    s.poly((38, 30), (48, 32), (44, 22))                    # emitter arrow
    s.win(0, 0, -88, "Bottom").win(3, 0, 88, "Top")
    part(s, "LTV817", "Phototransistor optocoupler, CTR parameter (default 100 %), PC817-class",
         "CTR=1")
    s.pin(-96, -48, "A", 1).pin(-96, 48, "K", 2).pin(96, -48, "C", 3).pin(96, 48, "E", 4)
    s.save("Optos/LTV817")


def opto_base():
    """4N35: phototransistor optocoupler with the base brought out."""
    s = Sym()
    s.rect(-80, -80, 80, 80)
    s.line(-96, -48, -48, -48).line(-48, -48, -48, -12).line(-48, 12, -48, 48).line(-48, 48, -96, 48)
    s.poly((-62, -12), (-34, -12), (-48, 12), (-62, -12))
    s.line(-62, 12, -34, 12)
    s.poly((-22, -8), (-6, 4)).poly((-22, 4), (-6, 16))
    s.poly((-12, 4), (-6, 4), (-8, -2)).poly((-12, 16), (-6, 16), (-8, 10))
    s.line(24, -24, 24, 24)
    s.poly((24, -8), (48, -32), (48, -48), (96, -48))
    s.poly((24, 8), (48, 32), (48, 48), (96, 48))
    s.poly((38, 30), (48, 32), (44, 22))
    s.line(24, 0, 96, 0)                                    # base lead
    s.win(0, 0, -88, "Bottom").win(3, 0, 88, "Top")
    part(s, "4N35", "Phototransistor optocoupler with base pin, CTR parameter (default 150 %), "
         "4N35-class", "CTR=1.5")
    s.pin(-96, -48, "A", 1).pin(-96, 48, "K", 2).pin(96, -48, "C", 3).pin(96, 48, "E", 4)
    s.pin(96, 0, "B", 5)
    s.save("Optos/4N35")


def opto_logic():
    """6N137: logic-output optocoupler with enable."""
    s = Sym()
    s.rect(-80, -96, 80, 96)
    s.line(-96, -48, -48, -48).line(-48, -48, -48, -12).line(-48, 12, -48, 48).line(-48, 48, -96, 48)
    s.poly((-62, -12), (-34, -12), (-48, 12), (-62, -12))
    s.line(-62, 12, -34, 12)
    s.poly((-22, -8), (-6, 4)).poly((-22, 4), (-6, 16))
    s.poly((-12, 4), (-6, 4), (-8, -2)).poly((-12, 16), (-6, 16), (-8, 10))
    s.poly((16, -24), (16, 24), (48, 0), (16, -24))           # output buffer
    s.circle(48, -4, 56, 4)
    box_pins(s, [(0, -112, "VCC", 3, "T"), (96, -48, "VE", 4, "R"), (96, 0, "VO", 5, "R"),
                 (0, 112, "GND", 6, "B")])
    s.line(56, 0, 80, 0)
    s.win(0, 0, -120, "Bottom").win(3, 0, 120, "Top")
    part(s, "6N137", "10 MBd logic-output optocoupler with enable, 2.4 mA threshold, 50 ns (6N137-class)")
    s.pin(-96, -48, "A", 1).pin(-96, 48, "K", 2)
    s.save("Optos/6N137")


def hall(name, desc):
    """Hall-effect sensor; B is the field input (1 V = 1 mT)."""
    s = Sym()
    s.rect(-48, -48, 48, 48)
    s.rect(-24, -16, 8, 16)                                  # Hall plate
    s.line(-40, 0, -24, 0).line(8, 0, 16, 0)
    s.text(-20, -32, "Left", "H", 1)
    box_pins(s, [(0, -64, "VCC", 1, "T"), (64, 0, "OUT", 2, "R"), (0, 64, "GND", 3, "B"),
                 (-64, 0, "B", 4, "L")])
    s.win(0, 56, -56).win(3, 56, 56)
    part(s, name, desc)
    s.save(f"Sensors/{name}")


# ---------------------------------------------------------------- logic
def logic_gate(name, kind, desc):
    """Gate with VCC on top and GND at the bottom; output at (96, 32)."""
    s = Sym()
    if kind in ("inv", "schmitt"):
        triangle(s, 16, 64, 0, 64)
        s.circle(64, 28, 72, 36)
        s.line(0, 32, 16, 32)
        if kind == "schmitt":
            s.poly((26, 38), (34, 38), (34, 26), (42, 26))
            s.poly((30, 38), (38, 38), (38, 26), (46, 26))
        ins = [(0, 32, "A", 1)]
    elif kind in ("nand", "and"):
        s.line(16, 0, 16, 64).line(16, 0, 40, 0).line(16, 64, 40, 64)
        s.arc(8, 0, 72, 64, 40, 64, 40, 0)
        if kind == "nand":
            s.circle(72, 28, 80, 36)
        s.line(0, 16, 16, 16).line(0, 48, 16, 48)
        ins = [(0, 16, "A", 1), (0, 48, "B", 2)]
    else:  # nor, or
        s.arc(-8, 0, 24, 64, 16, 0, 16, 64)
        s.arc(-40, 0, 72, 128, 72, 32, 16, 0)
        s.arc(-40, -64, 72, 64, 16, 64, 72, 32)
        if kind == "nor":
            s.circle(72, 28, 80, 36)
        s.line(0, 16, 21, 16).line(0, 48, 21, 48)
        ins = [(0, 16, "A", 1), (0, 48, "B", 2)]
    out_x = 80 if kind in ("nand", "nor") else 72
    s.line(out_x, 32, 96, 32)
    s.line(48, -16, 48, 8 if kind in ("inv", "schmitt") else 0)
    s.line(48, 80, 48, 56 if kind in ("inv", "schmitt") else 64)
    s.win(0, 64, -16).win(3, 64, 80)
    part(s, name, desc)
    for x, y, n, o in ins:
        s.pin(x, y, n, o)
    k = len(ins)
    s.pin(96, 32, "Y", k + 1).pin(48, -16, "VCC", k + 2).pin(48, 80, "GND", k + 3)
    s.save(f"Digital/{name}")


def dflop(name="74HC74", names=("D", "CP", "SD", "RD"),
          desc="D flip-flop, positive edge, active-low set/reset (74HC74-class, one of two)"):
    s = Sym()
    s.rect(-48, -48, 48, 80)
    s.poly((-48, 24), (-40, 32), (-48, 40))                # clock wedge
    d, cp, sd, rd = names
    box_pins(s, [(-64, 0, d, 1, "L"), (-64, 32, cp, 2, "L"), (0, -64, sd, 3, "T"),
                 (0, 96, rd, 4, "B"), (64, 0, "Q", 5, "R"), (64, 48, "QN", 6, "R"),
                 (-32, -64, "VCC", 7, "T"), (-32, 96, "GND", 8, "B")])
    s.win(0, 56, -56).win(3, 56, 96)
    part(s, name, desc)
    s.save(f"Digital/{name}")


# ---------------------------------------------------------------- analog switches
def switch4066():
    s = Sym()
    s.rect(-48, -32, 48, 48)
    s.circle(-20, -4, -12, 4).circle(12, -4, 20, 4)
    s.line(-12, -2, 14, -14)                                 # open contact
    s.line(0, 32, 0, -6)                                     # actuator (dashed in spirit)
    box_pins(s, [(-64, 0, "Y", 1, "L"), (64, 0, "Z", 2, "R"), (0, 64, "E", 3, "B"),
                 (-32, -48, "VCC", 4, "T"), (32, -48, "GND", 5, "T")])
    s.win(0, 56, -40).win(3, 56, 56)
    part(s, "74HC4066", "Bilateral analog switch, about 54 ohm at 4.5 V (74HC4066-class, one of four)")
    s.save("Switches/74HC4066")


def mux4051():
    s = Sym()
    s.rect(-64, -144, 64, 160)
    pins = [(-80, -128 + 32 * k, f"Y{k}", k + 1, "L") for k in range(8)]
    pins += [(80, -128, "Z", 9, "R"), (80, -32, "S0", 10, "R"), (80, 0, "S1", 11, "R"),
             (80, 32, "S2", 12, "R"), (80, 96, "E", 13, "R"), (-32, -160, "VCC", 14, "T"),
             (32, 176, "VEE", 15, "B"), (-32, 176, "GND", 16, "B")]
    box_pins(s, pins)
    s.win(0, 0, -168, "Bottom").win(3, 72, 176, "Left")
    part(s, "74HC4051", "8-channel analog multiplexer/demultiplexer (74HC4051-class)")
    s.save("Switches/74HC4051")


def main():
    amp5("OpAmps", "GenericOpAmp", "Generic op amp macromodel with supply pins: set Aol, GBW, "
         "slew, offset, swing, supply current and output current on the SpiceLines",
         spiceline="Aol=1Meg GBW=10Meg SR=1G", spiceline2="Vos=0 Iq=0 Vhi=0 Vlo=0")
    amp5("OpAmps", "LM358", "Single-supply bipolar op amp, 0.7 MHz, 0.3 V/us (LM358-class, one of two)")
    amp5("OpAmps", "TL072", "JFET-input op amp, 3 MHz, 13 V/us (TL07x-class, one of two)")
    amp5("OpAmps", "MCP6002", "Rail-to-rail I/O CMOS op amp, 1 MHz, 100 uA, 1.8-6 V "
         "(MCP600x-class, one of two)")
    amp5("OpAmps", "OPA100M", "Fast voltage-feedback op amp, 100 MHz GBW, 300 V/us (generic)")
    amp5("OpAmps", "LM324", "Single-supply bipolar op amp, 1.2 MHz, 0.5 V/us (LM324-class, one of four)")
    amp5("OpAmps", "OPA2134", "FET-input audio op amp, 8 MHz, 20 V/us, 8 nV/rtHz "
         "(OPA2134-class, one of two)")
    amp5("OpAmps", "OPA350", "Rail-to-rail I/O CMOS op amp, 38 MHz, 22 V/us, 2.7-5.5 V (OPA350-class)")
    amp5("OpAmps", "OPA376", "Precision rail-to-rail I/O CMOS op amp, 5 uV, 7.5 nV/rtHz, "
         "5.5 MHz (OPA376-class, AD8605 class)")
    amp5("OpAmps", "OPA211", "Ultra-low-noise bipolar op amp, 1.1 nV/rtHz, 80 MHz (OPA211-class, "
         "LT1028 class)")
    amp5("OpAmps", "NE5532", "Low-noise bipolar audio op amp, 5 nV/rtHz, 12 MHz "
         "(NE5532-class, one of two)")
    amp5("Comparators", "LM393", "Open-collector comparator, 1.3 us at 5 mV overdrive "
         "(LM393-class, one of two)", comparator=True)
    amp5("Comparators", "TLV3501", "Push-pull comparator, 4.5 ns, 6 mV hysteresis "
         "(TLV3501-class)", comparator=True)
    amp5("Comparators", "LM339", "Open-collector comparator, 1.3 us at 5 mV overdrive "
         "(LM339-class, one of four)", comparator=True)
    amp5("Comparators", "LM2903", "Open-collector comparator, 1.3 us at 5 mV overdrive, automotive "
         "(LM2903-class, one of two)", comparator=True)
    amp5("Comparators", "LM311", "Comparator with open-collector output and emitter pin, 165 ns "
         "(LM311-class)", comparator=True, emitter=True)
    amp5("Comparators", "TLV3201", "Micropower push-pull comparator, 40 ns, 40 uA, 1.2 mV "
         "hysteresis (TLV3201-class)", comparator=True)
    inamp("INA128", "Precision instrumentation amplifier, G = 1 + 50k/RG, 8 nV/rtHz, 1.3 MHz "
          "(INA128-class)")
    inamp("INA333", "Micropower rail-to-rail instrumentation amplifier, G = 1 + 100k/RG, 50 uA "
          "(INA333-class)")
    for k, gain in ((1, 20), (2, 50), (3, 100), (4, 200)):
        csa(f"INA180A{k}", f"Current-sense amplifier, gain {gain} V/V, -0.2 to 26 V common mode "
            f"(INA180-class)")
    ne555()
    xtal4()
    tl431()
    ref3025()
    regulator("LM1117-3.3", "800 mA LDO, fixed 3.3 V, 1.2 V dropout (LM1117-class)")
    regulator("LM1117-5.0", "800 mA LDO, fixed 5.0 V, 1.2 V dropout (LM1117-class)")
    regulator("LM317", "1.5 A adjustable regulator, 1.25 V reference (LM317-class)", third="ADJ")
    for v in ("05", "12", "15"):
        regulator(f"LM78{v}", f"1.5 A positive fixed regulator, {int(v)} V, 2 V dropout (LM78{v}-class)")
        regulator(f"LM79{v}", f"1.5 A negative fixed regulator, -{int(v)} V, 1.1 V dropout "
                  f"(LM79{v}-class; IN and OUT are negative)")
    regulator("AMS1117-3.3", "1 A LDO, fixed 3.3 V, 1.1 V dropout (AMS1117-class)")
    regulator("AMS1117-5.0", "1 A LDO, fixed 5.0 V, 1.1 V dropout (AMS1117-class)")
    shunt_ref("LM4040-2.5", "2.5 V precision shunt reference, 45 uA minimum current (LM4040-class)")
    shunt_ref("LM4040-4.1", "4.096 V precision shunt reference, 50 uA minimum current (LM4040-class)")
    shunt_ref("LM4040-5.0", "5.0 V precision shunt reference, 65 uA minimum current (LM4040-class)")
    buck()
    boost()
    buck_boost()
    uc3843()
    gate_driver()
    opto()
    opto_base()
    opto_logic()
    for k, s5 in ((1, 100), (2, 50), (3, 25), (4, 12.5)):
        hall(f"DRV5055A{k}", f"Ratiometric linear Hall sensor, {s5:g} mV/mT at 5 V, 20 kHz "
             f"(DRV5055-class); pin B is the field, 1 V = 1 mT")
    for v, bop, brp in (("FA", 3.5, 2), ("AJ", 6.9, 3.2), ("BI", 14.5, 6)):
        hall(f"DRV5023{v}", f"Unipolar Hall switch, open drain, BOP {bop} mT / BRP {brp} mT "
             f"(DRV5023-class); pin B is the field, 1 V = 1 mT")
    logic_gate("74HC04", "inv", "CMOS inverter (74HC04-class, one of six)")
    logic_gate("74HC14", "schmitt", "CMOS Schmitt-trigger inverter (74HC14-class, one of six)")
    logic_gate("74HC00", "nand", "CMOS 2-input NAND (74HC00-class, one of four)")
    logic_gate("74HC02", "nor", "CMOS 2-input NOR (74HC02-class, one of four)")
    dflop()
    logic_gate("74LVC1G00", "nand", "Low-voltage CMOS 2-input NAND, 1.65-5.5 V, 24 mA, 5 V tolerant inputs "
               "(74LVC1G00-class)")
    logic_gate("74LVC1G04", "inv", "Low-voltage CMOS inverter, 1.65-5.5 V, 24 mA, 5 V tolerant input "
               "(74LVC1G04-class)")
    logic_gate("74LVC1G08", "and", "Low-voltage CMOS 2-input AND, 1.65-5.5 V, 24 mA, 5 V tolerant inputs "
               "(74LVC1G08-class)")
    logic_gate("74LVC1G14", "schmitt", "Low-voltage CMOS Schmitt-trigger inverter, 1.65-5.5 V, 24 mA "
               "(74LVC1G14-class)")
    logic_gate("74LVC1G32", "or", "Low-voltage CMOS 2-input OR, 1.65-5.5 V, 24 mA, 5 V tolerant inputs "
               "(74LVC1G32-class)")
    dflop("74LVC1G74", ("D", "CLK", "PRE", "CLR"), "Low-voltage CMOS D flip-flop, positive edge, "
          "active-low preset/clear, 1.65-5.5 V (74LVC1G74-class)")
    switch4066()
    mux4051()
