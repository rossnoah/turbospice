Version 4
SymbolType CELL
LINE Normal 0 0 0 24
LINE Normal 0 72 0 96
RECTANGLE Normal -20 24 20 72
LINE Normal -20 48 20 48
LINE Normal -44 8 -28 24
LINE Normal -34 22 -28 24
LINE Normal -28 24 -30 18
LINE Normal -44 24 -28 40
LINE Normal -34 38 -28 40
LINE Normal -28 40 -30 34
TEXT 8 12 Left 1 +
WINDOW 0 28 32 Left 2
WINDOW 3 28 64 Left 2
SYMATTR Prefix X
SYMATTR Value SOLAR_36C_100W
SYMATTR SpiceLine G=1000
SYMATTR ModelFile solar.sub
SYMATTR Description Photovoltaic panel, single-diode model (library/sub/solar.sub). SpiceLine G= sets the irradiance in W/m^2
PIN 0 0 NONE 0
PINATTR PinName +
PINATTR SpiceOrder 1
PIN 0 96 NONE 0
PINATTR PinName -
PINATTR SpiceOrder 2
