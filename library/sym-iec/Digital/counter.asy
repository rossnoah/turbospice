Version 4
SymbolType CELL
RECTANGLE Normal -64 -32 128 112
LINE Normal -80 32 -64 32
LINE Normal -64 24 -52 32
LINE Normal -52 32 -64 40
LINE Normal 128 0 144 0
LINE Normal 128 64 144 64
LINE Normal -80 128 -48 128
LINE Normal -48 128 -48 112
TEXT -48 32 Left 0 CLK
TEXT 122 0 Right 0 Phi1
TEXT 122 64 Right 0 Phi2
TEXT 32 88 Center 0 /N
WINDOW 0 -64 -80 Left 2
WINDOW 3 -64 152 Left 2
SYMATTR Prefix A
SYMATTR SpiceModel COUNTER
SYMATTR Description Behavioural counter / frequency divider (set cycles= and duty=)
PIN -80 32 NONE 0
PINATTR PinName CLK
PINATTR SpiceOrder 1
PIN 144 64 NONE 0
PINATTR PinName Phi2
PINATTR SpiceOrder 6
PIN 144 0 NONE 0
PINATTR PinName Phi1
PINATTR SpiceOrder 7
PIN -80 128 NONE 0
PINATTR PinName com
PINATTR SpiceOrder 8
