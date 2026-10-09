Version 4
SymbolType CELL
RECTANGLE Normal -16 -40 80 32
LINE Normal -32 -16 -16 -16
LINE Normal -32 16 -16 16
LINE Normal 80 0 96 0
LINE Normal -32 48 0 48
LINE Normal 0 48 0 32
TEXT -10 -16 Left 0 a
TEXT -10 16 Left 0 b
TEXT 32 -24 Center 0 PFD
TEXT 74 0 Right 0 Q
WINDOW 0 8 -64 Center 2
WINDOW 3 0 64 Left 2
SYMATTR Prefix A
SYMATTR SpiceModel PHASEDET
SYMATTR Description Behavioural phase/frequency detector (charge-pump output); keep input edges finite
PIN -32 -16 NONE 0
PINATTR PinName a
PINATTR SpiceOrder 1
PIN -32 16 NONE 0
PINATTR PinName b
PINATTR SpiceOrder 2
PIN 96 0 NONE 0
PINATTR PinName Q
PINATTR SpiceOrder 7
PIN -32 48 NONE 0
PINATTR PinName com
PINATTR SpiceOrder 8
