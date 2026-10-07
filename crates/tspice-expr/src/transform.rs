//! AST utilities used by elaboration: traversal, substitution, node renaming,
//! `.func` inlining, constant folding and printing.

use std::collections::BTreeSet;
use std::fmt;

use crate::eval::{EvalError, NoEnv, UserFunc, Value, eval_value, is_host_function};
use crate::{BinaryOp, Expr, Profile, UnaryOp};

impl Expr {
    /// Visit every node (pre-order).
    pub fn walk(&self, f: &mut impl FnMut(&Expr)) {
        f(self);
        match self {
            Expr::Unary(_, a) => a.walk(f),
            Expr::Binary(_, a, b) => {
                a.walk(f);
                b.walk(f);
            }
            Expr::Ternary(c, a, b) => {
                c.walk(f);
                a.walk(f);
                b.walk(f);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| a.walk(f)),
            _ => {}
        }
    }

    /// Identifiers referenced (not function names).
    pub fn idents(&self) -> BTreeSet<String> {
        let mut s = BTreeSet::new();
        self.walk(&mut |e| {
            if let Expr::Ident(n) = e {
                s.insert(n.clone());
            }
        });
        s
    }

    /// Names of functions called.
    pub fn calls(&self) -> BTreeSet<String> {
        let mut s = BTreeSet::new();
        self.walk(&mut |e| {
            if let Expr::Call(n, _) = e {
                s.insert(n.clone());
            }
        });
        s
    }

    /// True if the expression reads circuit state: `V()`, `I()`, a simulator
    /// function (`ddt`, `idt`, ...), or an identifier for which `dynamic`
    /// returns true (e.g. `time`, `x`, `s`).
    pub fn depends_on_circuit(&self, dynamic: &impl Fn(&str) -> bool) -> bool {
        let mut found = false;
        self.walk(&mut |e| match e {
            Expr::Voltage(..) | Expr::Current(..) => found = true,
            Expr::Call(n, _) if is_host_function(n) => found = true,
            Expr::Ident(n) if dynamic(n) => found = true,
            _ => {}
        });
        found
    }

    /// Rebuild bottom-up, letting `f` replace any node after its children
    /// were rebuilt.
    pub fn rewrite(&self, f: &mut impl FnMut(Expr) -> Expr) -> Expr {
        let e = match self {
            Expr::Unary(op, a) => Expr::Unary(*op, Box::new(a.rewrite(f))),
            Expr::Binary(op, a, b) => {
                Expr::Binary(*op, Box::new(a.rewrite(f)), Box::new(b.rewrite(f)))
            }
            Expr::Ternary(c, a, b) => Expr::Ternary(
                Box::new(c.rewrite(f)),
                Box::new(a.rewrite(f)),
                Box::new(b.rewrite(f)),
            ),
            Expr::Call(n, args) => {
                Expr::Call(n.clone(), args.iter().map(|a| a.rewrite(f)).collect())
            }
            other => other.clone(),
        };
        f(e)
    }

    /// Replace identifiers for which `f` returns a replacement.
    pub fn substitute(&self, f: &mut impl FnMut(&str) -> Option<Expr>) -> Expr {
        self.rewrite(&mut |e| match &e {
            Expr::Ident(n) => f(n).unwrap_or(e),
            _ => e,
        })
    }

    /// Rename node names in `V()` and device names in `I()` (subcircuit
    /// flattening).
    pub fn map_names(
        &self,
        node: &impl Fn(&str) -> String,
        device: &impl Fn(&str) -> String,
    ) -> Expr {
        self.rewrite(&mut |e| match e {
            Expr::Voltage(a, b) => Expr::Voltage(node(&a), b.as_deref().map(node)),
            Expr::Current(fun, d) => Expr::Current(fun, device(&d)),
            other => other,
        })
    }

    /// Inline calls to user functions. Parameters are substituted by the
    /// argument expressions; free names in the body stay as identifiers and
    /// are resolved where the function is used (LTspice's dynamic scoping).
    pub fn inline_functions(
        &self,
        lookup: &impl Fn(&str) -> Option<UserFunc>,
    ) -> Result<Expr, EvalError> {
        self.inline_rec(lookup, 0)
    }

    fn inline_rec(
        &self,
        lookup: &impl Fn(&str) -> Option<UserFunc>,
        depth: usize,
    ) -> Result<Expr, EvalError> {
        let mut err = None;
        let out = self.rewrite(&mut |e| {
            if err.is_some() {
                return e;
            }
            if let Expr::Call(name, args) = &e
                && let Some(f) = lookup(name)
            {
                if depth > 32 {
                    err = Some(EvalError::Recursion(name.clone()));
                    return e;
                }
                if f.params.len() != args.len() {
                    err = Some(EvalError::Arity {
                        name: name.clone(),
                        expected: f.params.len().to_string(),
                        got: args.len(),
                    });
                    return e;
                }
                let body = f.body.substitute(&mut |n| {
                    f.params
                        .iter()
                        .position(|p| p == n)
                        .map(|i| args[i].clone())
                });
                return match body.inline_rec(lookup, depth + 1) {
                    Ok(b) => b,
                    Err(x) => {
                        err = Some(x);
                        e
                    }
                };
            }
            e
        });
        match err {
            Some(e) => Err(e),
            None => Ok(out),
        }
    }

    /// Evaluate every constant sub-expression (no identifiers, circuit
    /// accesses, simulator or Monte-Carlo functions).
    pub fn fold_constants(&self, profile: Profile) -> Expr {
        self.rewrite(&mut |e| {
            let foldable = match &e {
                Expr::Unary(_, a) => a.as_num().is_some(),
                Expr::Binary(_, a, b) => a.as_num().is_some() && b.as_num().is_some(),
                Expr::Ternary(c, a, b) => {
                    c.as_num().is_some() && a.as_num().is_some() && b.as_num().is_some()
                }
                Expr::Call(n, args) => {
                    !matches!(n.as_str(), "mc" | "gauss" | "flat")
                        && crate::is_builtin(n)
                        && args.iter().all(|a| a.as_num().is_some())
                }
                _ => false,
            };
            if foldable && let Ok(Value::Num(v)) = eval_value(&e, profile, &NoEnv) {
                return Expr::Num(v);
            }
            e
        })
    }
}

/// Binding strength for printing (higher binds tighter).
fn prec(e: &Expr) -> u8 {
    match e {
        Expr::Ternary(..) => 0,
        Expr::Binary(op, ..) => match op {
            BinaryOp::And | BinaryOp::Or | BinaryOp::Xor => 1,
            BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge
            | BinaryOp::Eq
            | BinaryOp::Ne => 2,
            BinaryOp::Add | BinaryOp::Sub => 3,
            BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => 4,
            BinaryOp::Pow => 5,
        },
        Expr::Unary(..) => 6,
        Expr::Num(v) if *v < 0.0 => 6,
        _ => 7,
    }
}

fn op_str(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Pow => "**",
        BinaryOp::Xor => "^",
        BinaryOp::Lt => "<",
        BinaryOp::Le => "<=",
        BinaryOp::Gt => ">",
        BinaryOp::Ge => ">=",
        BinaryOp::Eq => "==",
        BinaryOp::Ne => "!=",
        BinaryOp::And => "&",
        BinaryOp::Or => "|",
        BinaryOp::Mod => "%",
    }
}

struct Paren<'a>(&'a Expr, bool);
impl fmt::Display for Paren<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.1 {
            write!(f, "({})", self.0)
        } else {
            write!(f, "{}", self.0)
        }
    }
}

/// Prints in LTspice syntax (`^` is printed for XOR, `**` for power), so
/// the output re-parses identically under the `.param`/B-source profiles.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(v) => {
                let a = v.abs();
                if a == 0.0 || (1e-4..1e15).contains(&a) {
                    write!(f, "{v}")
                } else {
                    write!(f, "{v:e}")
                }
            }
            Expr::Str(s) => write!(f, "\"{s}\""),
            Expr::Ident(n) => write!(f, "{n}"),
            Expr::Voltage(a, None) => write!(f, "V({a})"),
            Expr::Voltage(a, Some(b)) => write!(f, "V({a},{b})"),
            Expr::Current(fun, d) => {
                let mut c = fun.chars();
                let head: String = c
                    .next()
                    .map(|x| x.to_ascii_uppercase())
                    .into_iter()
                    .chain(c)
                    .collect();
                write!(f, "{head}({d})")
            }
            Expr::Unary(op, a) => {
                let s = match op {
                    UnaryOp::Neg => "-",
                    UnaryOp::Plus => "+",
                    UnaryOp::Not => "!",
                };
                write!(
                    f,
                    "{s}{}",
                    Paren(a, prec(a) < 6 || matches!(**a, Expr::Num(v) if v < 0.0))
                )
            }
            Expr::Binary(op, a, b) => {
                let p = prec(self);
                let (lp, rp) = if *op == BinaryOp::Pow {
                    // right-associative; unary operands need no parens on the left
                    (prec(a) <= p, prec(b) < p)
                } else {
                    (prec(a) < p, prec(b) <= p)
                };
                write!(f, "{}{}{}", Paren(a, lp), op_str(*op), Paren(b, rp))
            }
            Expr::Ternary(c, a, b) => {
                write!(
                    f,
                    "{}?{}:{}",
                    Paren(c, prec(c) == 0),
                    Paren(a, false),
                    Paren(b, false)
                )
            }
            Expr::Call(n, args) => {
                write!(f, "{n}(")?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "{a}")?;
                }
                write!(f, ")")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn p(s: &str) -> Expr {
        parse(s, Profile::BEHAVIORAL).unwrap()
    }

    #[test]
    fn idents_and_calls() {
        let e = p("a*foo(b, V(c)) + time");
        assert_eq!(
            e.idents().into_iter().collect::<Vec<_>>(),
            vec!["a", "b", "time"]
        );
        assert_eq!(e.calls().into_iter().collect::<Vec<_>>(), vec!["foo"]);
        assert!(e.depends_on_circuit(&|_| false));
        assert!(p("time*2").depends_on_circuit(&|n| n == "time"));
        assert!(!p("a*2").depends_on_circuit(&|n| n == "time"));
        assert!(p("ddt(a)").depends_on_circuit(&|_| false));
    }

    #[test]
    fn substitute_and_rename() {
        let e = p("a + V(n1, 0) * I(R1)");
        let e = e.substitute(&mut |n| (n == "a").then_some(Expr::Num(2.0)));
        let e = e.map_names(
            &|n| {
                if n == "0" {
                    "0".into()
                } else {
                    format!("x1:{n}")
                }
            },
            &|d| format!("x1:{d}"),
        );
        assert_eq!(e, p("2 + V(x1:n1, 0) * I(x1:r1)"));
    }

    #[test]
    fn inline_user_functions() {
        let f = UserFunc {
            name: "sq".into(),
            params: vec!["x".into()],
            body: p("x*x*k"),
        };
        let g = UserFunc {
            name: "g".into(),
            params: vec!["y".into()],
            body: p("sq(y)+1"),
        };
        let look = |n: &str| match n {
            "sq" => Some(f.clone()),
            "g" => Some(g.clone()),
            _ => None,
        };
        let e = p("g(V(a))").inline_functions(&look).unwrap();
        assert_eq!(e, p("V(a)*V(a)*k+1"));
        let rec = UserFunc {
            name: "r".into(),
            params: vec![],
            body: p("r()"),
        };
        assert!(
            p("r()")
                .inline_functions(&|n| (n == "r").then(|| rec.clone()))
                .is_err()
        );
        assert!(p("sq(1,2)").inline_functions(&look).is_err());
    }

    #[test]
    fn constant_folding() {
        assert_eq!(p("2*3+x").fold_constants(Profile::BEHAVIORAL), p("6+x"));
        assert_eq!(
            p("sqrt(16)*V(a)").fold_constants(Profile::BEHAVIORAL),
            p("4*V(a)")
        );
        assert_eq!(
            p("mc(1,0.1)").fold_constants(Profile::PARAM),
            p("mc(1,0.1)")
        );
        assert_eq!(p("ddt(2)").fold_constants(Profile::BEHAVIORAL), p("ddt(2)"));
    }
}
