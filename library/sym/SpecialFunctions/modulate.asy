Version 4
SymbolType CELL
RECTANGLE Normal 16 -24 128 88
LINE Normal 0 0 16 0
LINE Normal 0 64 16 64
LINE Normal 0 96 32 96
LINE Normal 32 96 32 88
ARC Normal 52 20 72 44 72 32 52 32
ARC Normal 72 20 92 44 72 32 92 32
LINE Normal 128 32 144 32
TEXT 22 0 Left 0 FM
TEXT 22 64 Left 0 AM
WINDOW 0 16 -48 Left 2
WINDOW 3 16 120 Left 2
SYMATTR Prefix A
SYMATTR SpiceModel MODULATOR
SYMATTR Description Behavioural VCO / modulator: sine output with AM and FM inputs
PIN 0 0 NONE 0
PINATTR PinName FM
PINATTR SpiceOrder 1
PIN 0 64 NONE 0
PINATTR PinName AM
PINATTR SpiceOrder 2
PIN 144 32 NONE 0
PINATTR PinName Q
PINATTR SpiceOrder 7
PIN 0 96 NONE 0
PINATTR PinName com
PINATTR SpiceOrder 8
