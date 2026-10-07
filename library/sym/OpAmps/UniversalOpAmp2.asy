Version 4
SymbolType CELL
LINE Normal -20 -40 28 0
LINE Normal 28 0 -20 40
LINE Normal -20 40 -20 -40
LINE Normal -32 16 -20 16
LINE Normal -32 -16 -20 -16
LINE Normal 28 0 32 0
LINE Normal 0 -32 0 -30
LINE Normal 0 30 0 32
TEXT -14 -16 Left 1 -
TEXT -14 16 Left 1 +
WINDOW 0 20 -44 Left 2
SYMATTR SpiceModel level2
SYMATTR Prefix X
SYMATTR Value2 Avol=1Meg GBW=10Meg Slew=10Meg
SYMATTR SpiceLine Ilimit=25m Rail=0 Vos=0
SYMATTR SpiceLine2 En=0 Enk=0 In=0 Ink=0 Rin=500Meg
SYMATTR ModelFile UniversalOpAmp2.lib
SYMATTR Description Op amp symbol compatible with the UniversalOpAmp2 macromodel interface
PIN -32 16 NONE 0
PINATTR PinName In+
PINATTR SpiceOrder 1
PIN -32 -16 NONE 0
PINATTR PinName In-
PINATTR SpiceOrder 2
PIN 0 -32 NONE 0
PINATTR PinName V+
PINATTR SpiceOrder 3
PIN 0 32 NONE 0
PINATTR PinName V-
PINATTR SpiceOrder 4
PIN 32 0 NONE 0
PINATTR PinName OUT
PINATTR SpiceOrder 5
