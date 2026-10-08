Version 4
SymbolType CELL
LINE Normal -24 24 32 64
LINE Normal 32 64 -24 104
LINE Normal -24 104 -24 24
LINE Normal -32 80 -24 80
LINE Normal -32 48 -24 48
LINE Normal 0 32 0 37
LINE Normal 0 91 0 96
TEXT -18 48 Left 1 -
TEXT -18 80 Left 1 +
WINDOW 0 24 16 Left 2
WINDOW 3 24 112 Left 2
SYMATTR Value GenericOpAmp
SYMATTR Prefix X
SYMATTR SpiceModel GenericOpAmp.sub
SYMATTR Value2 GenericOpAmp
SYMATTR SpiceLine Aol=1Meg GBW=10Meg SR=1G
SYMATTR SpiceLine2 Vos=0 Iq=0 Vhi=0 Vlo=0
SYMATTR Description Generic op amp macromodel with supply pins: set Aol, GBW, slew, offset, swing, supply current and output current on the SpiceLines
PIN -32 80 NONE 0
PINATTR PinName In+
PINATTR SpiceOrder 1
PIN -32 48 NONE 0
PINATTR PinName In-
PINATTR SpiceOrder 2
PIN 0 32 NONE 0
PINATTR PinName V+
PINATTR SpiceOrder 3
PIN 0 96 NONE 0
PINATTR PinName V-
PINATTR SpiceOrder 4
PIN 32 64 NONE 0
PINATTR PinName OUT
PINATTR SpiceOrder 5
