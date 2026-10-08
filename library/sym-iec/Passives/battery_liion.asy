Version 4
SymbolType CELL
LINE Normal 0 16 0 40
LINE Normal 0 70 0 96
LINE Normal -16 40 16 40
LINE Normal -8 46 8 46
LINE Normal 0 46 0 56
LINE Normal -16 56 16 56
LINE Normal -8 62 8 62
LINE Normal 0 62 0 70
RECTANGLE Normal -24 32 24 72
LINE Normal 12 20 20 20
LINE Normal 16 16 16 24
WINDOW 0 32 40 Left 2
WINDOW 3 32 72 Left 2
SYMATTR Prefix X
SYMATTR Value NCR18650B
SYMATTR SpiceLine SOC0=1
SYMATTR ModelFile battery.sub
SYMATTR Description Li-ion cell: SOC-dependent OCV, R0 and an RC branch (library/sub/battery.sub). SpiceLine SOC0= sets the initial charge
PIN 0 16 NONE 0
PINATTR PinName +
PINATTR SpiceOrder 1
PIN 0 96 NONE 0
PINATTR PinName -
PINATTR SpiceOrder 2
