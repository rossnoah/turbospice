Version 4
SymbolType CELL
LINE Normal 16 0 64 16
LINE Normal 64 16 64 80
LINE Normal 64 80 16 96
LINE Normal 16 96 16 0
LINE Normal 0 32 16 32
LINE Normal 0 64 16 64
LINE Normal 64 48 96 48
LINE Normal 48 85 48 112
TEXT 22 32 Left 1 0
TEXT 22 64 Left 1 1
TEXT 54 100 Left 0 S
WINDOW 0 24 -16 Left 2
WINDOW 3 72 96 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_mux2
SYMATTR SpiceLine tpd=0
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description 2-to-1 multiplexer (event-driven logic): Y = A while S = 0, B while S = 1
PIN 0 32 NONE 0
PINATTR PinName A
PINATTR SpiceOrder 1
PIN 0 64 NONE 0
PINATTR PinName B
PINATTR SpiceOrder 2
PIN 48 112 NONE 0
PINATTR PinName S
PINATTR SpiceOrder 3
PIN 96 48 NONE 0
PINATTR PinName Y
PINATTR SpiceOrder 4
