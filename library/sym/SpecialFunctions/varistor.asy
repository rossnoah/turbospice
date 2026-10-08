Version 4
SymbolType CELL
LINE Normal -16 32 8 32
LINE Normal 8 32 8 44
RECTANGLE Normal 0 44 16 84
LINE Normal -4 88 20 40
LINE Normal 8 84 8 96
LINE Normal 8 96 -16 96
LINE Normal -32 48 -20 48
LINE Normal -32 80 -20 80
TEXT -18 48 Left 0 +
TEXT -18 80 Left 0 -
WINDOW 0 24 32 Left 2
WINDOW 3 24 104 Left 2
SYMATTR Prefix A
SYMATTR SpiceModel VARISTOR
SYMATTR Description Voltage-controlled varistor: out-com clamps at the voltage between the control inputs
PIN -32 48 NONE 0
PINATTR PinName invin
PINATTR SpiceOrder 1
PIN -32 80 NONE 0
PINATTR PinName noninvin
PINATTR SpiceOrder 2
PIN -16 32 NONE 0
PINATTR PinName out
PINATTR SpiceOrder 7
PIN -16 96 NONE 0
PINATTR PinName com
PINATTR SpiceOrder 8
