Version 4
SymbolType CELL
RECTANGLE Normal 0 -32 64 32
LINE Normal 10 12 22 12
LINE Normal 22 12 22 -12
LINE Normal 22 -12 38 -12
LINE Normal 38 -12 38 12
LINE Normal 38 12 54 12
LINE Normal 54 12 54 -12
LINE Normal 64 0 96 0
WINDOW 0 0 -48 Left 2
WINDOW 3 0 48 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_clock
SYMATTR SpiceLine period=1u duty=0.5 delay=0
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description Clock (event-driven logic): low until `delay`, then high for duty*period at the start of each period
PIN 96 0 NONE 0
PINATTR PinName Y
PINATTR SpiceOrder 1
