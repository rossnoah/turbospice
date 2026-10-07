#!/usr/bin/env python3
"""Generate the benchmark circuits (our own circuits; see README.md).

Usage: conformance/bench/gen.py   (writes the .cir files next to this script)
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def write(name, text):
    with open(os.path.join(HERE, name), "w") as f:
        f.write(text)


# 1. Buck converter, 10 ms (1000 switching cycles, located switch events).
write("buck_10ms.cir", """* Benchmark: buck converter, 10 ms (1000 switching periods)
V1 vin 0 12
V2 g 0 PULSE(0 1 0 10n 10n 4u 10u)
S1 vin sw g 0 SWB
D1 0 sw DB
L1 sw out 47u
C1 out 0 22u
Rl out 0 10
.model SWB SW(Ron=0.05 Roff=1Meg Vt=0.5 Vh=0)
.model DB D(Is=1e-8 N=1.2 Rs=0.02 Cjo=50p)
.tran 10m
.options plotwinsize=0
.meas TRAN vout AVG V(out) FROM 9m TO 10m
.meas TRAN ilpp PP I(L1) FROM 9m TO 10m
.end
""")

# 2. 500-section RC ladder driven by a pulse.
lines = ["* Benchmark: 500-section RC ladder",
         "V1 n0 0 PULSE(0 1 10u 1u 1u 500u 1m)"]
for i in range(1, 501):
    lines.append(f"R{i} n{i-1} n{i} 10")
    lines.append(f"C{i} n{i} 0 1n")
lines += [".tran 2m", ".options plotwinsize=0",
          ".meas TRAN vend MAX V(n500)",
          ".meas TRAN tmid WHEN V(n250)=0.5 CROSS=1",
          ".end", ""]
write("rc_ladder_500.cir", "\n".join(lines))

# 3. 50-transistor circuit: 25-stage CMOS ring oscillator (level 1 MOSFETs).
lines = ["* Benchmark: 25-stage CMOS ring oscillator (50 MOSFETs)",
         "VDD vdd 0 3.3"]
n = 25
for i in range(n):
    a, b = f"s{i}", f"s{(i + 1) % n}"
    lines.append(f"MP{i} {b} {a} vdd vdd pch L=1u W=4u")
    lines.append(f"MN{i} {b} {a} 0 0 nch L=1u W=2u")
    lines.append(f"C{i} {b} 0 20f")
lines += [".model nch NMOS(Level=1 Vto=0.7 Kp=100u Lambda=0.02 Cgso=0.3n Cgdo=0.3n Cbd=5f Cbs=5f Tox=20n)",
          ".model pch PMOS(Level=1 Vto=-0.7 Kp=40u Lambda=0.03 Cgso=0.3n Cgdo=0.3n Cbd=5f Cbs=5f Tox=20n)",
          ".ic V(s0)=0 V(s1)=3.3",
          ".tran 2u",
          ".options plotwinsize=0",
          ".meas TRAN tp1 WHEN V(s0)=1.65 RISE=3",
          ".meas TRAN tp2 WHEN V(s0)=1.65 RISE=6",
          ".meas TRAN period PARAM (tp2-tp1)/3",
          ".end", ""]
write("ring_osc_50.cir", "\n".join(lines))

# 4. Big .step: 200 runs of a diode-bridge rectifier with an RC load.
write("step_200.cir", """* Benchmark: .step of 200 runs (bridge rectifier, swept load)
V1 a b SINE(0 10 1k)
D1 a p dd
D2 b p dd
D3 0 a dd
D4 0 b dd
R0 b 0 1Meg
C1 p 0 {C}
R1 p 0 {R}
.model dd D(Is=1e-14 N=1 Rs=0.1 Cjo=10p Tt=5n)
.param C=10u
.step param R 100 2090 10
.tran 5m
.options plotwinsize=0
.meas TRAN vavg AVG V(p) FROM 3m TO 5m
.meas TRAN vrip PP V(p) FROM 3m TO 5m
.end
""")
print("written")

# 5. Large: 499-stage CMOS ring oscillator (998 MOSFETs, no Meyer caps).
lines = ["* Benchmark: 499-stage CMOS ring oscillator (998 MOSFETs)",
         "VDD vdd 0 3.3"]
n = 499
for i in range(n):
    a, b = f"s{i}", f"s{(i + 1) % n}"
    lines.append(f"MP{i} {b} {a} vdd vdd pch L=1u W=4u")
    lines.append(f"MN{i} {b} {a} 0 0 nch L=1u W=2u")
    lines.append(f"C{i} {b} 0 20f")
lines += [".model nch NMOS(Level=1 Vto=0.7 Kp=100u Lambda=0.02 Cgso=0.3n Cgdo=0.3n Cbd=5f Cbs=5f)",
          ".model pch PMOS(Level=1 Vto=-0.7 Kp=40u Lambda=0.03 Cgso=0.3n Cgdo=0.3n Cbd=5f Cbs=5f)",
          ".ic V(s0)=0 V(s1)=3.3",
          ".tran 100n",
          ".options plotwinsize=0",
          ".meas TRAN tp1 WHEN V(s0)=1.65 RISE=1",
          ".end", ""]
write("ring_osc_998.cir", "\n".join(lines))

# 6. Large linear: 100x100 RC mesh (10k nodes).
lines = ["* Benchmark: 100x100 RC mesh (10k nodes)",
         "V1 in 0 PULSE(0 1 0 1n 1n 1u 2u)",
         "Rin in n0_0 1"]
N = 100
for i in range(N):
    for j in range(N):
        if j + 1 < N:
            lines.append(f"Rh{i}_{j} n{i}_{j} n{i}_{j+1} 10")
        if i + 1 < N:
            lines.append(f"Rv{i}_{j} n{i}_{j} n{i+1}_{j} 10")
        lines.append(f"C{i}_{j} n{i}_{j} 0 1p")
lines += [".tran 2u", ".options plotwinsize=0", ".save V(n99_99) V(n50_50)",
          ".meas TRAN vfar MAX V(n99_99)", ".end", ""]
write("rc_mesh_10k.cir", "\n".join(lines))
print("written large")
