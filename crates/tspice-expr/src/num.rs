//! Number types the evaluator is generic over: plain `f64`, and [`Dual`]
//! (value plus sparse gradient) for B-source Jacobians.

/// Variable index for derivatives (e.g. an MNA unknown: node voltage or
/// branch current). The meaning is up to the caller.
pub type VarId = u32;

/// A linear form `value + sum(coeff * d(var))` describing a leaf the
/// environment hands to the evaluator (e.g. `V(a,b)` = `x_a - x_b`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lin {
    pub value: f64,
    /// `(variable, d value / d variable)`; need not be sorted.
    pub terms: Vec<(VarId, f64)>,
}

impl Lin {
    pub fn constant(value: f64) -> Self {
        Lin {
            value,
            terms: Vec::new(),
        }
    }
    pub fn var(value: f64, id: VarId) -> Self {
        Lin {
            value,
            terms: vec![(id, 1.0)],
        }
    }
}

/// Arithmetic needed by the evaluator. Every primitive is expressed through
/// the chain rule ([`Num::map1`], [`Num::map2`]) so that one evaluator serves
/// both plain values and derivatives.
pub trait Num: Clone + std::fmt::Debug {
    /// Whether derivative information is tracked (lets `f64` skip work).
    const TRACKS_DERIVATIVES: bool;
    fn constant(v: f64) -> Self;
    fn from_lin(l: &Lin) -> Self;
    fn value(&self) -> f64;
    /// `f(self)` given the value `f` and derivative `df/dself`.
    fn map1(&self, f: f64, df: f64) -> Self;
    /// `f(a, b)` given the value and partial derivatives.
    fn map2(a: &Self, b: &Self, f: f64, dfa: f64, dfb: f64) -> Self;
    /// Generic n-ary chain rule.
    fn map_n(args: &[Self], f: f64, partials: &[f64]) -> Self;
}

impl Num for f64 {
    const TRACKS_DERIVATIVES: bool = false;
    #[inline]
    fn constant(v: f64) -> Self {
        v
    }
    #[inline]
    fn from_lin(l: &Lin) -> Self {
        l.value
    }
    #[inline]
    fn value(&self) -> f64 {
        *self
    }
    #[inline]
    fn map1(&self, f: f64, _df: f64) -> Self {
        f
    }
    #[inline]
    fn map2(_a: &Self, _b: &Self, f: f64, _dfa: f64, _dfb: f64) -> Self {
        f
    }
    #[inline]
    fn map_n(_args: &[Self], f: f64, _partials: &[f64]) -> Self {
        f
    }
}

/// Value with a sparse gradient, sorted by variable id.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dual {
    pub value: f64,
    pub grad: Vec<(VarId, f64)>,
}

impl Dual {
    pub fn constant(value: f64) -> Self {
        Dual {
            value,
            grad: Vec::new(),
        }
    }

    pub fn var(value: f64, id: VarId) -> Self {
        Dual {
            value,
            grad: vec![(id, 1.0)],
        }
    }

    /// Partial derivative with respect to `id` (0 if absent).
    pub fn d(&self, id: VarId) -> f64 {
        match self.grad.binary_search_by_key(&id, |x| x.0) {
            Ok(i) => self.grad[i].1,
            Err(_) => 0.0,
        }
    }

    fn scaled(&self, k: f64) -> Vec<(VarId, f64)> {
        if k == 0.0 {
            return Vec::new();
        }
        self.grad.iter().map(|&(i, d)| (i, d * k)).collect()
    }

    fn merge(a: &[(VarId, f64)], ka: f64, b: &[(VarId, f64)], kb: f64) -> Vec<(VarId, f64)> {
        if ka == 0.0 || a.is_empty() {
            return b
                .iter()
                .map(|&(i, d)| (i, d * kb))
                .filter(|x| kb != 0.0 || x.1 != 0.0)
                .collect();
        }
        if kb == 0.0 || b.is_empty() {
            return a.iter().map(|&(i, d)| (i, d * ka)).collect();
        }
        let mut out = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            match a[i].0.cmp(&b[j].0) {
                std::cmp::Ordering::Less => {
                    out.push((a[i].0, a[i].1 * ka));
                    i += 1;
                }
                std::cmp::Ordering::Greater => {
                    out.push((b[j].0, b[j].1 * kb));
                    j += 1;
                }
                std::cmp::Ordering::Equal => {
                    out.push((a[i].0, a[i].1 * ka + b[j].1 * kb));
                    i += 1;
                    j += 1;
                }
            }
        }
        out.extend(a[i..].iter().map(|&(v, d)| (v, d * ka)));
        out.extend(b[j..].iter().map(|&(v, d)| (v, d * kb)));
        out
    }
}

impl Num for Dual {
    const TRACKS_DERIVATIVES: bool = true;
    fn constant(v: f64) -> Self {
        Dual::constant(v)
    }
    fn from_lin(l: &Lin) -> Self {
        let mut g = l.terms.clone();
        g.sort_by_key(|x| x.0);
        // combine duplicates
        let mut out: Vec<(VarId, f64)> = Vec::with_capacity(g.len());
        for (i, d) in g {
            match out.last_mut() {
                Some(last) if last.0 == i => last.1 += d,
                _ => out.push((i, d)),
            }
        }
        Dual {
            value: l.value,
            grad: out,
        }
    }
    fn value(&self) -> f64 {
        self.value
    }
    fn map1(&self, f: f64, df: f64) -> Self {
        Dual {
            value: f,
            grad: self.scaled(df),
        }
    }
    fn map2(a: &Self, b: &Self, f: f64, dfa: f64, dfb: f64) -> Self {
        Dual {
            value: f,
            grad: Dual::merge(&a.grad, dfa, &b.grad, dfb),
        }
    }
    fn map_n(args: &[Self], f: f64, partials: &[f64]) -> Self {
        let mut grad: Vec<(VarId, f64)> = Vec::new();
        for (a, &k) in args.iter().zip(partials) {
            if k != 0.0 && !a.grad.is_empty() {
                grad = Dual::merge(&grad, 1.0, &a.grad, k);
            }
        }
        Dual { value: f, grad }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_chain_rule() {
        let x = Dual::var(2.0, 0);
        let y = Dual::var(3.0, 5);
        // f = x*y
        let f = Dual::map2(&x, &y, 6.0, 3.0, 2.0);
        assert_eq!(f.d(0), 3.0);
        assert_eq!(f.d(5), 2.0);
        assert_eq!(f.d(1), 0.0);
        let g = f.map1(36.0, 12.0); // f^2
        assert_eq!(g.d(0), 36.0);
        let s = Dual::map2(&x, &x, 4.0, 1.0, 1.0);
        assert_eq!(s.grad, vec![(0, 2.0)]);
    }

    #[test]
    fn lin_conversion() {
        let l = Lin {
            value: 1.0,
            terms: vec![(3, 1.0), (1, -1.0), (3, 2.0)],
        };
        let d = Dual::from_lin(&l);
        assert_eq!(d.grad, vec![(1, -1.0), (3, 3.0)]);
        assert_eq!(f64::from_lin(&l), 1.0);
    }
}
