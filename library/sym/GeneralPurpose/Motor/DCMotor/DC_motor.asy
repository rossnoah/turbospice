Version 4
SymbolType CELL
RECTANGLE Normal -128 -112 160 112
CIRCLE Normal -64 -40 16 40
LINE Normal 16 0 64 0
LINE Normal 64 -8 64 8
LINE Normal -160 -48 -128 -48
LINE Normal -160 48 -128 48
LINE Normal 160 -80 192 -80
LINE Normal 160 -48 192 -48
LINE Normal 160 -16 192 -16
LINE Normal 160 16 192 16
LINE Normal 160 48 192 48
LINE Normal 160 80 192 80
TEXT -24 0 Center 3 M
TEXT -120 -48 Left 1 VIN
TEXT -120 48 Left 1 GND
TEXT 152 -80 Right 1 e_MID
TEXT 152 -48 Right 1 m_MID
TEXT 152 -16 Right 1 w
TEXT 152 16 Right 1 angle
TEXT 152 48 Right 1 torque
TEXT 152 80 Right 1 back_EMF
WINDOW 0 16 -120 Bottom 2
WINDOW 3 16 120 Top 2
SYMATTR Prefix X
SYMATTR Value DC_motor
SYMATTR ModelFile DC_motor.lib
SYMATTR SpiceLine R=0.5 L=1.5m Ke=0.05
SYMATTR SpiceLine2 J=250u B=0.1m
SYMATTR Description Brushed DC motor: armature R, L, back-EMF constant Ke, inertia J, viscous friction B (bundled model)
PIN -160 -48 LEFT 8
PINATTR PinName VIN
PINATTR SpiceOrder 1
PIN 192 -80 RIGHT 8
PINATTR PinName e_MID
PINATTR SpiceOrder 2
PIN 192 80 RIGHT 8
PINATTR PinName back_EMF
PINATTR SpiceOrder 3
PIN 192 48 RIGHT 8
PINATTR PinName torque
PINATTR SpiceOrder 4
PIN 192 -48 RIGHT 8
PINATTR PinName m_MID
PINATTR SpiceOrder 5
PIN 192 -16 RIGHT 8
PINATTR PinName w
PINATTR SpiceOrder 6
PIN 192 16 RIGHT 8
PINATTR PinName angle
PINATTR SpiceOrder 7
PIN -160 48 LEFT 8
PINATTR PinName GND
PINATTR SpiceOrder 8
