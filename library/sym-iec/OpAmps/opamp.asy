Version 4
SymbolType CELL
LINE Normal -16 28 24 64
LINE Normal 24 64 -16 100
LINE Normal -16 100 -16 28
LINE Normal -32 48 -16 48
LINE Normal -32 80 -16 80
LINE Normal 24 64 32 64
TEXT -10 48 Left 1 -
TEXT -10 80 Left 1 +
WINDOW 0 4 20 Left 2
SYMATTR Prefix X
SYMATTR Value opamp
SYMATTR SpiceLine Aol=100K
SYMATTR SpiceLine2 GBW=10Meg
SYMATTR Description Single-pole op amp (Aol, GBW). Uses the bundled ideal model library/sub/opamp.sub unless a .subckt named by Value is included
PIN -32 48 NONE 0
PINATTR PinName invin
PINATTR SpiceOrder 1
PIN -32 80 NONE 0
PINATTR PinName noninvin
PINATTR SpiceOrder 2
PIN 32 64 NONE 0
PINATTR PinName out
PINATTR SpiceOrder 3
