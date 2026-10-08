Version 4
SymbolType CELL
RECTANGLE Normal -64 -56 80 80
LINE Normal -80 -32 -64 -32
LINE Normal -80 0 -64 0
LINE Normal -80 32 -64 32
LINE Normal -80 64 -64 64
LINE Normal 80 16 96 16
LINE Normal -80 96 -48 96
LINE Normal -48 96 -48 80
TEXT -58 -32 Left 0 +
TEXT -58 0 Left 0 -
TEXT -58 32 Left 0 CLK
TEXT -58 64 Left 0 S/H
TEXT 8 -40 Center 0 S&H
WINDOW 0 -64 -80 Left 2
WINDOW 3 -64 120 Left 2
SYMATTR Prefix A
SYMATTR SpiceModel SAMPLEHOLD
SYMATTR Description Behavioural sample-and-hold: samples on a CLK edge or tracks while S/H is high
PIN -80 -32 NONE 0
PINATTR PinName in+
PINATTR SpiceOrder 1
PIN -80 0 NONE 0
PINATTR PinName in-
PINATTR SpiceOrder 2
PIN -80 32 NONE 0
PINATTR PinName CLK
PINATTR SpiceOrder 3
PIN -80 64 NONE 0
PINATTR PinName S/H
PINATTR SpiceOrder 4
PIN 96 16 NONE 0
PINATTR PinName out
PINATTR SpiceOrder 7
PIN -80 96 NONE 0
PINATTR PinName com
PINATTR SpiceOrder 8
