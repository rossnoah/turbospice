Version 4
SymbolType CELL
RECTANGLE Normal -64 -80 64 80
LINE Normal -80 -48 -64 -48
LINE Normal -80 48 -64 48
LINE Normal 80 48 64 48
LINE Normal 16 96 16 80
LINE Normal -32 -96 -32 -80
LINE Normal 32 -96 32 -80
LINE Normal 80 -48 64 -48
LINE Normal -32 96 -32 80
WINDOW 0 0 -112 Bottom 2
WINDOW 3 0 120 Top 2
SYMATTR Value GenericBuckBoost
SYMATTR Prefix X
SYMATTR SpiceModel GenericBuckBoost.sub
SYMATTR Value2 GenericBuckBoost
SYMATTR SpiceLine Fsw=1Meg Vref=0.5 Ilim=2 Tss=0.5m
SYMATTR Description Four-switch synchronous buck-boost regulator, 1 MHz, 2 A, peak current mode (generic, behavioural; inductor from SW1 to SW2)
PIN -80 -48 LEFT 20
PINATTR PinName VIN
PINATTR SpiceOrder 1
PIN -80 48 LEFT 20
PINATTR PinName EN
PINATTR SpiceOrder 2
PIN 80 48 RIGHT 20
PINATTR PinName FB
PINATTR SpiceOrder 3
PIN 16 96 BOTTOM 18
PINATTR PinName COMP
PINATTR SpiceOrder 4
PIN -32 -96 TOP 18
PINATTR PinName SW1
PINATTR SpiceOrder 5
PIN 32 -96 TOP 18
PINATTR PinName SW2
PINATTR SpiceOrder 6
PIN 80 -48 RIGHT 20
PINATTR PinName VOUT
PINATTR SpiceOrder 7
PIN -32 96 BOTTOM 18
PINATTR PinName GND
PINATTR SpiceOrder 8
