Version 4
SymbolType CELL
RECTANGLE Normal 16 -24 96 24
LINE Normal 0 0 16 0
LINE Normal 96 0 112 0
TEXT 56 0 Center 1 A/D
WINDOW 0 16 -40 Left 2
WINDOW 3 16 40 Left 2
SYMATTR Prefix X
SYMATTR Value tsd_a2d
SYMATTR SpiceLine vil=1.5 vih=3.5
SYMATTR ModelFile tsd_logic.lib
SYMATTR Description Analog to logic bridge (event-driven logic): D goes to 1 when IN rises above vih and to 0 when it falls below vil; the crossing time is located exactly
PIN 0 0 NONE 0
PINATTR PinName IN
PINATTR SpiceOrder 1
PIN 112 0 NONE 0
PINATTR PinName D
PINATTR SpiceOrder 2
