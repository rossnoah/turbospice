//! Forward-mode automatic differentiation with a fixed number of partial
//! derivatives (dual numbers). Device models with many coupled branches
//! (VBIC, IGBT, MESFET, the extended Gummel-Poon) evaluate their equations
//! once in `Dual` arithmetic and get the exact Jacobian with respect to
//! their controlling voltages, instead of hand-written derivatives.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

/// A value with its partial derivatives with respect to `N` variables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dual<const N: usize> {
    pub v: f64,
    pub d: [f64; N],
}

impl<const N: usize> Default for Dual<N> {
    fn default() -> Self {
        Self::cst(0.0)
    }
}

impl<const N: usize> Dual<N> {
    /// A constant (all derivatives zero).
    #[inline]
    pub fn cst(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    /// Independent variable number `i` with value `v`.
    #[inline]
    pub fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        d[i] = 1.0;
        Self { v, d }
    }
    /// Apply a scalar function with value `f` and derivative `df` at `self.v`.
    #[inline]
    fn chain(self, f: f64, df: f64) -> Self {
        let mut d = self.d;
        for x in d.iter_mut() {
            *x *= df;
        }
        Self { v: f, d }
    }
    #[inline]
    pub fn exp(self) -> Self {
        let e = self.v.exp();
        self.chain(e, e)
    }
    /// `exp` with the argument clamped at `lim` and continued linearly
    /// beyond it (avoids overflow, keeps the derivative continuous).
    #[inline]
    pub fn exp_lim(self, lim: f64) -> Self {
        if self.v <= lim {
            self.exp()
        } else {
            let e = lim.exp();
            self.chain(e * (1.0 + self.v - lim), e)
        }
    }
    #[inline]
    pub fn ln(self) -> Self {
        self.chain(self.v.ln(), 1.0 / self.v)
    }
    #[inline]
    pub fn sqrt(self) -> Self {
        let s = self.v.sqrt();
        self.chain(s, if s > 0.0 { 0.5 / s } else { 0.0 })
    }
    #[inline]
    pub fn powf(self, p: f64) -> Self {
        if self.v == 0.0 {
            return self.chain(0.0f64.powf(p), if p == 1.0 { 1.0 } else { 0.0 });
        }
        let f = self.v.powf(p);
        self.chain(f, p * f / self.v)
    }
    /// `self ^ e` with a dual exponent (`self > 0`).
    #[inline]
    pub fn powd(self, e: Self) -> Self {
        (e * self.ln()).exp()
    }
    #[inline]
    pub fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    #[inline]
    pub fn tanh(self) -> Self {
        let t = self.v.tanh();
        self.chain(t, 1.0 - t * t)
    }
    #[inline]
    pub fn atan(self) -> Self {
        self.chain(self.v.atan(), 1.0 / (1.0 + self.v * self.v))
    }
    #[inline]
    pub fn sin(self) -> Self {
        self.chain(self.v.sin(), self.v.cos())
    }
    #[inline]
    pub fn cos(self) -> Self {
        self.chain(self.v.cos(), -self.v.sin())
    }
    #[inline]
    pub fn tan(self) -> Self {
        let t = self.v.tan();
        self.chain(t, 1.0 + t * t)
    }
    #[inline]
    pub fn recip(self) -> Self {
        self.chain(1.0 / self.v, -1.0 / (self.v * self.v))
    }
    #[inline]
    pub fn max(self, o: Self) -> Self {
        if self.v >= o.v { self } else { o }
    }
    #[inline]
    pub fn min(self, o: Self) -> Self {
        if self.v <= o.v { self } else { o }
    }
    #[inline]
    pub fn maxf(self, o: f64) -> Self {
        if self.v >= o { self } else { Self::cst(o) }
    }
    #[inline]
    pub fn minf(self, o: f64) -> Self {
        if self.v <= o { self } else { Self::cst(o) }
    }
    /// Smooth, everywhere-differentiable `sqrt(x^2 + eps)`.
    #[inline]
    pub fn hypot_eps(self, eps: f64) -> Self {
        (self * self + eps).sqrt()
    }
}

macro_rules! binop {
    ($tr:ident, $f:ident, $body:expr, $fbody:expr, $rbody:expr) => {
        impl<const N: usize> $tr for Dual<N> {
            type Output = Self;
            #[inline]
            fn $f(self, o: Self) -> Self {
                let f: fn(Self, Self) -> Self = $body;
                f(self, o)
            }
        }
        impl<const N: usize> $tr<f64> for Dual<N> {
            type Output = Self;
            #[inline]
            fn $f(self, o: f64) -> Self {
                let f: fn(Self, f64) -> Self = $fbody;
                f(self, o)
            }
        }
        impl<const N: usize> $tr<Dual<N>> for f64 {
            type Output = Dual<N>;
            #[inline]
            fn $f(self, o: Dual<N>) -> Dual<N> {
                let f: fn(f64, Dual<N>) -> Dual<N> = $rbody;
                f(self, o)
            }
        }
    };
}

binop!(
    Add,
    add,
    |a, b| {
        let mut d = a.d;
        for (x, y) in d.iter_mut().zip(b.d.iter()) {
            *x += y;
        }
        Dual { v: a.v + b.v, d }
    },
    |a, b| Dual { v: a.v + b, d: a.d },
    |a, b| Dual { v: a + b.v, d: b.d }
);
binop!(
    Sub,
    sub,
    |a, b| {
        let mut d = a.d;
        for (x, y) in d.iter_mut().zip(b.d.iter()) {
            *x -= y;
        }
        Dual { v: a.v - b.v, d }
    },
    |a, b| Dual { v: a.v - b, d: a.d },
    |a, b| {
        let mut d = b.d;
        for x in d.iter_mut() {
            *x = -*x;
        }
        Dual { v: a - b.v, d }
    }
);
binop!(
    Mul,
    mul,
    |a, b| {
        let mut d = a.d;
        for (x, y) in d.iter_mut().zip(b.d.iter()) {
            *x = *x * b.v + a.v * y;
        }
        Dual { v: a.v * b.v, d }
    },
    |a, b| {
        let mut d = a.d;
        for x in d.iter_mut() {
            *x *= b;
        }
        Dual { v: a.v * b, d }
    },
    |a, b| {
        let mut d = b.d;
        for x in d.iter_mut() {
            *x *= a;
        }
        Dual { v: a * b.v, d }
    }
);
binop!(
    Div,
    div,
    |a, b| {
        let inv = 1.0 / b.v;
        let q = a.v * inv;
        let mut d = a.d;
        for (x, y) in d.iter_mut().zip(b.d.iter()) {
            *x = (*x - q * y) * inv;
        }
        Dual { v: q, d }
    },
    |a, b| {
        let inv = 1.0 / b;
        let mut d = a.d;
        for x in d.iter_mut() {
            *x *= inv;
        }
        Dual { v: a.v * inv, d }
    },
    |a, b| {
        let q = a / b.v;
        let k = -q / b.v;
        let mut d = b.d;
        for x in d.iter_mut() {
            *x *= k;
        }
        Dual { v: q, d }
    }
);

impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        let mut d = self.d;
        for x in d.iter_mut() {
            *x = -*x;
        }
        Self { v: -self.v, d }
    }
}

impl<const N: usize> AddAssign for Dual<N> {
    #[inline]
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl<const N: usize> AddAssign<f64> for Dual<N> {
    #[inline]
    fn add_assign(&mut self, o: f64) {
        self.v += o;
    }
}
impl<const N: usize> SubAssign for Dual<N> {
    #[inline]
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}
impl<const N: usize> MulAssign<f64> for Dual<N> {
    #[inline]
    fn mul_assign(&mut self, o: f64) {
        *self = *self * o;
    }
}
impl<const N: usize> MulAssign for Dual<N> {
    #[inline]
    fn mul_assign(&mut self, o: Self) {
        *self = *self * o;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    type D = Dual<2>;

    fn fd(f: impl Fn(f64, f64) -> f64, x: f64, y: f64) -> (f64, f64) {
        let h = 1e-6;
        (
            (f(x + h, y) - f(x - h, y)) / (2.0 * h),
            (f(x, y + h) - f(x, y - h)) / (2.0 * h),
        )
    }

    #[test]
    fn derivatives_match_finite_differences() {
        let (x, y) = (0.7, 1.3);
        let a = D::var(x, 0);
        let b = D::var(y, 1);
        let r = (a * b).exp() / (b + a.powf(1.5)) - (a / b).ln() * a.sqrt() + (a - b).tanh();
        let f = |x: f64, y: f64| {
            (x * y).exp() / (y + x.powf(1.5)) - (x / y).ln() * x.sqrt() + (x - y).tanh()
        };
        let (dx, dy) = fd(f, x, y);
        assert!((r.v - f(x, y)).abs() < 1e-12);
        assert!((r.d[0] - dx).abs() < 1e-6, "{} {}", r.d[0], dx);
        assert!((r.d[1] - dy).abs() < 1e-6, "{} {}", r.d[1], dy);
        let r2 = 2.0 / a - 3.0 - b * 2.0 + a.powd(b);
        let f2 = |x: f64, y: f64| 2.0 / x - 3.0 - y * 2.0 + x.powf(y);
        let (dx, dy) = fd(f2, x, y);
        assert!((r2.d[0] - dx).abs() < 1e-6 && (r2.d[1] - dy).abs() < 1e-6);
    }
}
