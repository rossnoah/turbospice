Version 4
SymbolType CELL
RECTANGLE Normal 16 0 112 128
LINE Normal 0 16 16 16
LINE Normal 0 48 16 48
LINE Normal 0 80 16 80
LINE Normal 0 112 16 112
LINE Normal 112 64 128 64
TEXT 64 112 Center 1 DAC
TEXT 22 16 Left 1 D0
TEXT 22 48 Left 1 D1
TEXT 22 80 Left 1 D2
TEXT 22 112 Left 1 D3
TEXT 106 64 Right 1 OUT
WINDOW 0 24 -16 Left 2
WINDOW 3 24 144 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_dac4
SYMATTR SpiceLine vol=0 voh=5 rout=1 trise=1n
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description 4-bit DAC (event-driven logic): OUT = vol + code*(voh-vol)/16 behind rout, ramping over trise; D0 is the least significant bit
PIN 0 16 NONE 0
PINATTR PinName D0
PINATTR SpiceOrder 1
PIN 0 48 NONE 0
PINATTR PinName D1
PINATTR SpiceOrder 2
PIN 0 80 NONE 0
PINATTR PinName D2
PINATTR SpiceOrder 3
PIN 0 112 NONE 0
PINATTR PinName D3
PINATTR SpiceOrder 4
PIN 128 64 NONE 0
PINATTR PinName OUT
PINATTR SpiceOrder 5
