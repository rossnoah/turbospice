Version 4
SymbolType CELL
RECTANGLE Normal 16 -24 96 24
LINE Normal 0 0 16 0
LINE Normal 96 0 112 0
TEXT 56 0 Center 1 D/A
WINDOW 0 16 -40 Left 2
WINDOW 3 16 40 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_d2a
SYMATTR SpiceLine vol=0 voh=5 rout=1 trise=1n tfall=1n
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description Logic to analog bridge (event-driven logic): drives OUT to vol (0) or voh (1) through rout, with trise/tfall ramps; X drives the midpoint
PIN 0 0 NONE 0
PINATTR PinName D
PINATTR SpiceOrder 1
PIN 112 0 NONE 0
PINATTR PinName OUT
PINATTR SpiceOrder 2
