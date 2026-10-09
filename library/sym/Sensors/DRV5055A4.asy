Version 4
SymbolType CELL
RECTANGLE Normal -48 -48 48 48
RECTANGLE Normal -24 -16 8 16
LINE Normal -40 0 -24 0
LINE Normal 8 0 16 0
LINE Normal 0 -64 0 -48
LINE Normal 64 0 48 0
LINE Normal 0 64 0 48
LINE Normal -64 0 -48 0
TEXT -20 -32 Left 1 H
WINDOW 0 56 -56 Left 2
WINDOW 3 56 56 Left 2
SYMATTR Value DRV5055A4
SYMATTR Prefix X
SYMATTR SpiceModel DRV5055A4.sub
SYMATTR Value2 DRV5055A4
SYMATTR Description Ratiometric linear Hall sensor, 12.5 mV/mT at 5 V, 20 kHz (DRV5055-class); pin B is the field, 1 V = 1 mT
PIN 0 -64 TOP 18
PINATTR PinName VCC
PINATTR SpiceOrder 1
PIN 64 0 RIGHT 20
PINATTR PinName OUT
PINATTR SpiceOrder 2
PIN 0 64 BOTTOM 18
PINATTR PinName GND
PINATTR SpiceOrder 3
PIN -64 0 LEFT 20
PINATTR PinName B
PINATTR SpiceOrder 4
