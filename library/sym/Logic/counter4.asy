Version 4
SymbolType CELL
RECTANGLE Normal 16 0 112 128
LINE Normal 0 64 16 64
LINE Normal 16 56 26 64
LINE Normal 26 64 16 72
LINE Normal 112 16 128 16
LINE Normal 112 48 128 48
LINE Normal 112 80 128 80
LINE Normal 112 112 128 112
TEXT 64 112 Center 1 CTR4
TEXT 106 16 Right 1 Q0
TEXT 106 48 Right 1 Q1
TEXT 106 80 Right 1 Q2
TEXT 106 112 Right 1 Q3
WINDOW 0 24 -16 Left 2
WINDOW 3 24 144 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_counter4
SYMATTR SpiceLine tpd=0 modulus=16 ic=0
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description 4-bit binary counter (event-driven logic): counts rising CLK edges modulo `modulus`; Q0 is the least significant bit
PIN 0 64 NONE 0
PINATTR PinName CLK
PINATTR SpiceOrder 1
PIN 128 16 NONE 0
PINATTR PinName Q0
PINATTR SpiceOrder 2
PIN 128 48 NONE 0
PINATTR PinName Q1
PINATTR SpiceOrder 3
PIN 128 80 NONE 0
PINATTR PinName Q2
PINATTR SpiceOrder 4
PIN 128 112 NONE 0
PINATTR PinName Q3
PINATTR SpiceOrder 5
