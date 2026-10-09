Version 4
SymbolType CELL
LINE Normal 16 32 56 64
LINE Normal 56 64 16 96
LINE Normal 16 96 16 32
LINE Normal 0 48 16 48
LINE Normal 0 80 16 80
LINE Normal 22 68 30 68
LINE Normal 30 68 30 60
LINE Normal 26 60 34 60
LINE Normal 26 60 26 68
LINE Normal 36 48 64 48
CIRCLE Normal 36 76 44 84
LINE Normal 44 80 64 80
TEXT 20 48 Left 0 +
TEXT 20 80 Left 0 -
WINDOW 0 8 16 Left 2
WINDOW 3 8 120 Left 2
SYMATTR Prefix A
SYMATTR SpiceModel SCHMITT
SYMATTR Description Behavioural Schmitt trigger, differential input, complementary outputs
PIN 0 48 NONE 0
PINATTR PinName in+
PINATTR SpiceOrder 1
PIN 0 80 NONE 0
PINATTR PinName in-
PINATTR SpiceOrder 2
PIN 64 80 NONE 0
PINATTR PinName _Q
PINATTR SpiceOrder 6
PIN 64 48 NONE 0
PINATTR PinName Q
PINATTR SpiceOrder 7
PIN 0 96 NONE 0
PINATTR PinName com
PINATTR SpiceOrder 8
