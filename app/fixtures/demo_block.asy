Version 4
SymbolType BLOCK
RECTANGLE Normal -80 -64 80 64
LINE Normal -40 40 40 40 1
LINE Normal -40 40 -40 4 1
LINE Normal -40 14 -8 14
LINE Normal -8 14 24 36
TEXT 0 -20 Center 2 LPF2
WINDOW 0 0 -72 Bottom 2
WINDOW 3 0 72 Top 2
SYMATTR Prefix X
SYMATTR Value lpf2
SYMATTR Description Second-order low-pass filter block (turbo-spice demo)
PIN -80 -16 LEFT 8
PINATTR PinName in
PINATTR SpiceOrder 1
PIN -80 32 LEFT 8
PINATTR PinName ref
PINATTR SpiceOrder 2
PIN 80 0 RIGHT 12
PINATTR PinName out
PINATTR SpiceOrder 3
PIN 0 -64 TOP 8
PINATTR PinName vdd
PINATTR SpiceOrder 4
PIN 0 64 BOTTOM 8
PINATTR PinName gnd
PINATTR SpiceOrder 5
