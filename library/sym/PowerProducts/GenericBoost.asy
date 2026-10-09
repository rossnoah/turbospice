Version 4
SymbolType CELL
RECTANGLE Normal -64 -64 64 64
LINE Normal -80 -32 -64 -32
LINE Normal -80 32 -64 32
LINE Normal 80 32 64 32
LINE Normal 0 80 0 64
LINE Normal 80 -32 64 -32
LINE Normal -32 80 -32 64
WINDOW 0 0 -72 Bottom 2
WINDOW 3 0 104 Top 2
SYMATTR Value GenericBoost
SYMATTR Prefix X
SYMATTR SpiceModel GenericBoost.sub
SYMATTR Value2 GenericBoost
SYMATTR SpiceLine Fsw=600k Vref=1 Ilim=2.5 Tss=1m
SYMATTR Description Peak-current-mode PWM boost regulator, 600 kHz, 2.5 A switch (generic, behavioural; external rectifier diode)
PIN -80 -32 LEFT 20
PINATTR PinName VIN
PINATTR SpiceOrder 1
PIN -80 32 LEFT 20
PINATTR PinName EN
PINATTR SpiceOrder 2
PIN 80 32 RIGHT 20
PINATTR PinName FB
PINATTR SpiceOrder 3
PIN 0 80 BOTTOM 18
PINATTR PinName COMP
PINATTR SpiceOrder 4
PIN 80 -32 RIGHT 20
PINATTR PinName SW
PINATTR SpiceOrder 5
PIN -32 80 BOTTOM 18
PINATTR PinName GND
PINATTR SpiceOrder 6
