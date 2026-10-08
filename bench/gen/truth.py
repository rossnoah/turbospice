"""Exact (analytic) references for the benchmark generator.

Everything here is plain Python (no numpy) so the generator runs anywhere.

Representation used in the case metadata (evaluated by the Rust runner, see
bench/runner/src/truth.rs):

  modes   M(x) = a0 + a1*x + sum_k Re(r_k * exp(p_k * x))           (x >= 0, else 0)
  y(t)    = offset + sum_j scale_j * M_{m_j}(t - t_j)

A linear circuit H(s) driven by a piecewise-linear source is exactly
  y(t) = H(0)*v0 + sum_j dslope_j * G(t - t_j),   G = L^-1{ H(s) / s^2 }
so a PWL step is two kinks. Pure delays (transmission lines) shift t_j.

AC references are rational functions in z = s / w0 (ascending coefficients).
"""
import cmath
import math

KB = 1.380649e-23
QE = 1.602176634e-19
T300 = 300.15  # 27 C


# ---------------------------------------------------------------- polynomials (ascending)
def padd(a, b):
    n = max(len(a), len(b))
    return [(a[i] if i < len(a) else 0) + (b[i] if i < len(b) else 0) for i in range(n)]


def pmul(a, b):
    out = [0.0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += x * y
    return out


def pscale(a, k):
    return [k * x for x in a]


def ptrim(a):
    a = list(a)
    while len(a) > 1 and a[-1] == 0:
        a.pop()
    return a


def peval(a, s):
    acc = 0
    for c in reversed(a):
        acc = acc * s + c
    return acc


def pderiv(a):
    return [i * a[i] for i in range(1, len(a))] or [0.0]


def roots(c):
    """All roots of the polynomial with ascending real coefficients c (Durand-Kerner + Newton polish)."""
    c = ptrim(c)
    n = len(c) - 1
    if n == 0:
        return []
    if n == 1:
        return [complex(-c[0] / c[1])]
    a = [x / c[n] for x in c]
    # scale s = w*z so the roots have magnitude ~1
    w = abs(a[0]) ** (1.0 / n) if a[0] != 0 else 1.0
    b = [a[k] * w ** k / w ** n for k in range(n + 1)]
    z = [complex(0.4, 0.9) ** k for k in range(n)]
    for _ in range(2000):
        moved = 0.0
        for i in range(n):
            num = peval(b, z[i])
            den = 1.0
            for j in range(n):
                if j != i:
                    den *= z[i] - z[j]
            d = num / den
            z[i] -= d
            moved = max(moved, abs(d))
        if moved < 1e-15:
            break
    r = [x * w for x in z]
    da = pderiv(a)
    out = []
    for x in r:
        for _ in range(8):
            f = peval(a, x)
            fp = peval(da, x)
            if fp == 0:
                break
            x2 = x - f / fp
            if abs(x2 - x) <= 1e-16 * abs(x):
                x = x2
                break
            x = x2
        if abs(x.imag) < 1e-12 * abs(x):
            x = complex(x.real, 0.0)
        out.append(x)
    return out


def ramp_modes(num, den):
    """G(x) = L^-1{ N(s) / (D(s) s^2) } as a modes dict (distinct non-zero poles of D required)."""
    num, den = ptrim(num), ptrim(den)
    assert len(num) < len(den), "H must be strictly proper"
    p = roots(den)
    for i in range(len(p)):
        assert abs(p[i]) > 0, "pole at the origin"
        for j in range(i):
            assert abs(p[i] - p[j]) > 1e-7 * abs(p[i]), "repeated pole"
    dd = pderiv(den)
    res = [peval(num, pk) / (peval(dd, pk) * pk * pk) for pk in p]
    h0 = num[0] / den[0]
    # H'(0) = (N'(0) D(0) - N(0) D'(0)) / D(0)^2
    n1 = num[1] if len(num) > 1 else 0.0
    d1 = den[1] if len(den) > 1 else 0.0
    h1 = (n1 * den[0] - num[0] * d1) / den[0] ** 2
    m = {"a0": h1, "a1": h0, "poles": [[x.real, x.imag] for x in p], "res": [[x.real, x.imag] for x in res]}
    g0 = eval_mode(m, 0.0)
    assert abs(g0) < 1e-6 * max(1.0, abs(h1)), ("G(0) != 0", g0, h1)
    return m


def eval_mode(m, x):
    if x < 0:
        return 0.0
    y = m["a0"] + m["a1"] * x
    for (pr, pi), (rr, ri) in zip(m["poles"], m["res"]):
        y += (complex(rr, ri) * cmath.exp(complex(pr, pi) * x)).real
    return y


def pwl_kinks(points):
    """PWL source points [(t, v), ...] -> (v0, [(t_j, dslope_j)])."""
    kinks = []
    prev = 0.0
    for (t0, v0), (t1, v1) in zip(points, points[1:]):
        s = (v1 - v0) / (t1 - t0) if t1 > t0 else 0.0
        if s != prev:
            kinks.append((t0, s - prev))
        prev = s
    if prev != 0.0:
        kinks.append((points[-1][0], -prev))
    return points[0][1], kinks


def lti_pwl_truth(num, den, points, signal, scale=1.0):
    """Exact response of H = num/den (in s) to a PWL source (scaled)."""
    v0, kinks = pwl_kinks(points)
    m = ramp_modes(num, den)
    h0 = num[0] / den[0]
    return {
        "kind": "modes",
        "signal": signal,
        "offset": scale * h0 * v0,
        "modes": [m],
        "terms": [[t, scale * ds, 0] for t, ds in kinks],
    }


def eval_truth(tr, t):
    y = tr["offset"]
    for t0, sc, mi in tr["terms"]:
        y += sc * eval_mode(tr["modes"][mi], t - t0)
    return y


def ac_truth(num, den, signal, w0=None):
    """Rational AC reference in z = s/w0."""
    num, den = ptrim(num), ptrim(den)
    if w0 is None:
        n = len(den) - 1
        w0 = abs(den[0] / den[n]) ** (1.0 / n) if n > 0 else 1.0
    nz = [c * w0 ** k for k, c in enumerate(num)]
    dz = [c * w0 ** k for k, c in enumerate(den)]
    k = max(abs(x) for x in dz)
    return {"kind": "rational", "signal": signal, "w0": w0, "num": [x / k for x in nz], "den": [x / k for x in dz]}


# ---------------------------------------------------------------- ABCD chains (polynomial entries)
def abcd_series(z_num, z_den=None):
    """Series impedance Z = z_num/z_den. Only polynomial impedances (z_den None) are used."""
    assert z_den is None
    return [[[1.0], list(z_num)], [[0.0], [1.0]]]


def abcd_shunt_y(y):
    return [[[1.0], [0.0]], [list(y), [1.0]]]


def abcd_mul(m1, m2):
    return [[ptrim(padd(pmul(m1[i][0], m2[0][j]), pmul(m1[i][1], m2[1][j]))) for j in range(2)] for i in range(2)]


def chain(mats):
    out = [[[1.0], [0.0]], [[0.0], [1.0]]]
    for m in mats:
        out = abcd_mul(out, m)
    return out


def chain_tf(m, rs, rl):
    """V_load / V_source for an ABCD chain with source resistance rs and load rl (None = open)."""
    a, b, c, d = m[0][0], m[0][1], m[1][0], m[1][1]
    if rl is None:
        return [1.0], ptrim(padd(a, pscale(c, rs)))
    den = padd(padd(pscale(a, rl), b), padd(pscale(c, rs * rl), pscale(d, rs)))
    return [rl], ptrim(den)


# ---------------------------------------------------------------- filter prototypes
def butterworth_g(n):
    return [2 * math.sin((2 * k - 1) * math.pi / (2 * n)) for k in range(1, n + 1)]


def chebyshev_g(n, ripple_db):
    beta = math.log(1 / math.tanh(ripple_db / 17.37))
    gam = math.sinh(beta / (2 * n))
    a = [math.sin((2 * k - 1) * math.pi / (2 * n)) for k in range(1, n + 1)]
    b = [gam ** 2 + math.sin(k * math.pi / n) ** 2 for k in range(1, n + 1)]
    g = [2 * a[0] / gam]
    for k in range(1, n):
        g.append(4 * a[k - 1] * a[k] / (b[k - 1] * g[k - 1]))
    return g


# ---------------------------------------------------------------- linear solves
def solve_dense(a, b):
    """Gaussian elimination with partial pivoting (works for complex too)."""
    n = len(a)
    m = [list(r) + [b[i]] for i, r in enumerate(a)]
    for k in range(n):
        p = max(range(k, n), key=lambda i: abs(m[i][k]))
        m[k], m[p] = m[p], m[k]
        piv = m[k][k]
        for i in range(k + 1, n):
            f = m[i][k] / piv
            if f != 0:
                row_i, row_k = m[i], m[k]
                for j in range(k, n + 1):
                    row_i[j] -= f * row_k[j]
    x = [0] * n
    for i in range(n - 1, -1, -1):
        s = m[i][n] - sum(m[i][j] * x[j] for j in range(i + 1, n))
        x[i] = s / m[i][i]
    return x


def solve_banded(a_rows, b, bw):
    """Symmetric-pattern banded solve without pivoting (diagonally dominant matrices).
    a_rows: list of dicts col->value."""
    n = len(b)
    rows = [dict(r) for r in a_rows]
    b = list(b)
    for k in range(n):
        piv = rows[k][k]
        for i in range(k + 1, min(n, k + bw + 1)):
            f = rows[i].get(k)
            if not f:
                continue
            f /= piv
            for j, v in rows[k].items():
                if j >= k:
                    rows[i][j] = rows[i].get(j, 0) - f * v
            b[i] -= f * b[k]
    x = [0] * n
    for i in range(n - 1, -1, -1):
        s = b[i] - sum(v * x[j] for j, v in rows[i].items() if j > i)
        x[i] = s / rows[i][i]
    return x


def diode_v(i, is_, n, rs, temp_k=T300, gmin=1e-12):
    """Voltage across a SPICE diode carrying current i (includes gmin across the junction)."""
    vt = KB * temp_k / QE * n
    lo, hi = -5.0, 5.0
    for _ in range(200):
        vj = 0.5 * (lo + hi)
        f = is_ * math.expm1(vj / vt) + gmin * vj - i
        if f > 0:
            hi = vj
        else:
            lo = vj
    vj = 0.5 * (lo + hi)
    return vj + i * rs


def diode_series_v(vs, r, is_, n, rs, temp_k=T300, gmin=1e-12):
    """Source vs -> resistor r -> diode to ground. Returns (vd, i)."""
    vt = KB * temp_k / QE * n
    lo, hi = -abs(vs) - 1, abs(vs) + 1
    # unknown: junction voltage vj; current i(vj); node v = vj + i*rs; vs = v + i*r
    for _ in range(300):
        vj = 0.5 * (lo + hi)
        i = is_ * math.expm1(min(vj / vt, 700)) + gmin * vj
        f = vj + i * (rs + r) - vs
        if f > 0:
            hi = vj
        else:
            lo = vj
    vj = 0.5 * (lo + hi)
    i = is_ * math.expm1(vj / vt) + gmin * vj
    return vj + i * rs, i
