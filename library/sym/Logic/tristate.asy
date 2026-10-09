Version 4
SymbolType CELL
LINE Normal 16 8 16 56
LINE Normal 16 56 64 32
LINE Normal 64 32 16 8
LINE Normal 64 32 96 32
LINE Normal 0 32 16 32
LINE Normal 32 48 32 80
TEXT 36 66 Left 0 EN
WINDOW 0 24 -16 Left 2
WINDOW 3 56 72 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_tristate
SYMATTR SpiceLine tpd=0
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description Tri-state buffer (event-driven logic): Y = A while EN = 1, high impedance (Z) while EN = 0
PIN 0 32 NONE 0
PINATTR PinName A
PINATTR SpiceOrder 1
PIN 32 80 NONE 0
PINATTR PinName EN
PINATTR SpiceOrder 2
PIN 96 32 NONE 0
PINATTR PinName Y
PINATTR SpiceOrder 3
