Version 4
SymbolType CELL
RECTANGLE Normal 16 0 96 96
LINE Normal 0 16 16 16
LINE Normal 0 64 16 64
LINE Normal 96 16 112 16
LINE Normal 96 64 112 64
LINE Normal 16 56 26 64
LINE Normal 26 64 16 72
LINE Normal 80 54 90 54
TEXT 22 16 Left 1 T
TEXT 90 16 Right 1 Q
TEXT 90 64 Right 1 Q
WINDOW 0 24 -16 Left 2
WINDOW 3 24 112 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_tff
SYMATTR SpiceLine tpd=0 ic=0
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description Toggle flip-flop (event-driven logic): Q toggles on the rising CLK edge while T = 1
PIN 0 16 NONE 0
PINATTR PinName T
PINATTR SpiceOrder 1
PIN 0 64 NONE 0
PINATTR PinName CLK
PINATTR SpiceOrder 2
PIN 112 16 NONE 0
PINATTR PinName Q
PINATTR SpiceOrder 3
PIN 112 64 NONE 0
PINATTR PinName QB
PINATTR SpiceOrder 4
