Version 4
SymbolType CELL
LINE Normal 0 -48 0 -14
LINE Normal 0 14 0 48
CIRCLE Normal -20 -20 20 20
LINE Normal -10 -14 10 -14
LINE Normal -10 14 10 14
CIRCLE Normal -12 -4 -8 0
CIRCLE Normal 6 2 10 6
WINDOW 0 24 -32 Left 2
WINDOW 123 24 32 Left 2
SYMATTR Prefix X
SYMATTR Value2 Vstrike=100 Vhold=50
SYMATTR SpiceModel neonbulb
SYMATTR SpiceLine Zon=2K Ihold=200u
SYMATTR SpiceLine2 Tau=100u
SYMATTR ModelFile neonbulb.sub
SYMATTR Description Neon glow lamp (parameterized: strike/hold voltage, on-impedance, hold current)
PIN 0 -48 NONE 0
PINATTR PinName V+
PINATTR SpiceOrder 1
PIN 0 48 NONE 0
PINATTR PinName V-
PINATTR SpiceOrder 2
