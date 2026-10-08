import math
Vt = 0.025865  # kT/q at 27 C (simulator default temperature)
Ns = 36
Voc, Isc, Vmp, Imp = 22.0, 6.0, 18.0, 5.56
Rsh = 300.0

def solve_i(V, Iph, Is, n, Rs):
    # Newton on I
    I = Iph
    for _ in range(200):
        a = (V + I * Rs) / (n * Ns * Vt)
        e = math.exp(min(a, 700))
        f = Iph - Is * (e - 1) - (V + I * Rs) / Rsh - I
        df = -Is * e * Rs / (n * Ns * Vt) - Rs / Rsh - 1
        dI = -f / df
        I += dI
        if abs(dI) < 1e-12:
            break
    return I

def model(n, Rs):
    Iph = Isc * (1 + Rs / Rsh)
    # Is from Voc (I=0)
    Is = (Iph - Voc / Rsh) / (math.exp(Voc / (n * Ns * Vt)) - 1)
    return Iph, Is

best = None
for n100 in range(100, 200):
    n = n100 / 100
    for rs1000 in range(0, 1000, 2):
        Rs = rs1000 / 1000
        Iph, Is = model(n, Rs)
        # find mpp
        pm, vm = 0, 0
        V = 15.0
        while V < 21:
            p = V * solve_i(V, Iph, Is, n, Rs)
            if p > pm:
                pm, vm = p, V
            V += 0.05
        err = (vm - Vmp) ** 2 / Vmp ** 2 + (pm / vm - Imp) ** 2 / Imp ** 2
        if best is None or err < best[0]:
            best = (err, n, Rs, Iph, Is, vm, pm)
print(best)
