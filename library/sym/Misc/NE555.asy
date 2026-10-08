Version 4
SymbolType CELL
RECTANGLE Normal -96 -128 96 128
ARC Normal -16 -144 16 -112 16 -128 -16 -128
LINE Normal -112 -96 -96 -96
LINE Normal -112 -32 -96 -32
LINE Normal -112 32 -96 32
LINE Normal -112 96 -96 96
LINE Normal 112 96 96 96
LINE Normal 112 32 96 32
LINE Normal 112 -32 96 -32
LINE Normal 112 -96 96 -96
TEXT 0 0 Center 2 555
WINDOW 0 0 -152 Center 2
WINDOW 3 0 152 Center 2
SYMATTR Value NE555
SYMATTR Prefix X
SYMATTR SpiceModel NE555.sub
SYMATTR Value2 NE555
SYMATTR Description 555 timer (bipolar NE555, behavioural): thresholds 2/3 and 1/3 VCC, reset, open-collector discharge, 200 mA output
PIN -112 -96 LEFT 20
PINATTR PinName GND
PINATTR SpiceOrder 1
PIN -112 -32 LEFT 20
PINATTR PinName TRIG
PINATTR SpiceOrder 2
PIN -112 32 LEFT 20
PINATTR PinName OUT
PINATTR SpiceOrder 3
PIN -112 96 LEFT 20
PINATTR PinName RST
PINATTR SpiceOrder 4
PIN 112 96 RIGHT 20
PINATTR PinName CV
PINATTR SpiceOrder 5
PIN 112 32 RIGHT 20
PINATTR PinName THRS
PINATTR SpiceOrder 6
PIN 112 -32 RIGHT 20
PINATTR PinName DIS
PINATTR SpiceOrder 7
PIN 112 -96 RIGHT 20
PINATTR PinName Vcc
PINATTR SpiceOrder 8
