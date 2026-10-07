//! Recursive-descent expression parser.
//!
//! Precedence (lowest first), as observed with the oracle (answers.md):
//!
//! 0. `c ? a : b` (right-associative; `0?1:0?2:3` = 3)
//! 1. `&` `|` and `^` when it means XOR: one level, left to right
//!    (`1|0&0` = 0)
//! 2. `>` `<` `>=` `<=` `==` `!=` `<>` (and `≥ ≤ ≠`)
//! 3. `+` `-`
//! 4. `*` `/` `%`
//! 5. `**` (and `^` when it means power), right-associative (`2**3**2` = 512)
//! 6. unary `-` `+` `!` `~`, which bind tighter than `**` (`-2**2` = 4)

use crate::lexer::{LexError, Lexer, Op, Tok, Token, fold};
use crate::{BinaryOp, Expr, Profile, UnaryOp};

/// A parse error with a byte offset into the source text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct ParseError {
    pub message: String,
    pub offset: usize,
    pub len: usize,
}

impl From<LexError> for ParseError {
    fn from(e: LexError) -> Self {
        ParseError {
            message: e.message,
            offset: e.offset,
            len: e.len,
        }
    }
}

/// Names that take a device name argument rather than an expression.
pub fn is_current_func(name: &str) -> bool {
    matches!(
        name,
        "i" | "ib" | "ic" | "ie" | "id" | "ig" | "is" | "ix" | "ip" | "is1" | "ibe"
    )
}

struct Parser<'a> {
    lex: Lexer<'a>,
    profile: Profile,
    /// End offset of the last consumed token.
    last_end: usize,
}

/// Parse a complete expression.
pub fn parse(src: &str, profile: Profile) -> Result<Expr, ParseError> {
    let mut p = Parser {
        lex: Lexer::new(src),
        profile,
        last_end: 0,
    };
    let e = p.ternary()?;
    if let Some(t) = p.lex.peek()? {
        return Err(ParseError {
            message: format!("unexpected `{}` after expression", &src[t.start..t.end]),
            offset: t.start,
            len: t.end - t.start,
        });
    }
    Ok(e)
}

/// Parse the longest expression at the start of `src`; returns the expression
/// and the byte length consumed. Stops before a token that cannot continue
/// the expression (e.g. `2 off` stops after `2`, `1 + 2 x=3` after `2`).
pub fn parse_prefix(src: &str, profile: Profile) -> Result<(Expr, usize), ParseError> {
    let mut p = Parser {
        lex: Lexer::new(src),
        profile,
        last_end: 0,
    };
    let e = p.ternary()?;
    Ok((e, p.last_end))
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        // In prefix mode a lexing error beyond the expression simply ends it.
        self.lex.peek().ok().flatten()
    }

    fn bump(&mut self) -> Result<Token, ParseError> {
        match self.lex.next_token()? {
            Some(t) => {
                self.last_end = t.end;
                Ok(t)
            }
            None => Err(self.eof_err("unexpected end of expression")),
        }
    }

    fn eof_err(&self, msg: &str) -> ParseError {
        ParseError {
            message: msg.into(),
            offset: self.lex.src.len(),
            len: 0,
        }
    }

    fn expect(&mut self, want: Tok, what: &str) -> Result<Token, ParseError> {
        match self.lex.next_token()? {
            Some(t) if t.tok == want => {
                self.last_end = t.end;
                Ok(t)
            }
            Some(t) => Err(ParseError {
                message: format!("expected {what}, found `{}`", &self.lex.src[t.start..t.end]),
                offset: t.start,
                len: t.end - t.start,
            }),
            None => Err(self.eof_err(&format!("expected {what}"))),
        }
    }

    fn peek_op(&self) -> Option<Op> {
        match self.peek()?.tok {
            Tok::Op(o) => Some(o),
            _ => None,
        }
    }

    fn ternary(&mut self) -> Result<Expr, ParseError> {
        let cond = self.boolean()?;
        if matches!(self.peek().map(|t| t.tok), Some(Tok::Question)) {
            self.bump()?;
            let a = self.ternary()?;
            self.expect(Tok::Colon, "`:` in ternary expression")?;
            let b = self.ternary()?;
            return Ok(Expr::Ternary(Box::new(cond), Box::new(a), Box::new(b)));
        }
        Ok(cond)
    }

    fn boolean(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.comparison()?;
        loop {
            let op = match self.peek_op() {
                Some(Op::Amp) => BinaryOp::And,
                Some(Op::Pipe) => BinaryOp::Or,
                Some(Op::Caret) if !self.profile.caret_is_power() => BinaryOp::Xor,
                _ => return Ok(lhs),
            };
            self.bump()?;
            let rhs = self.comparison()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.additive()?;
        loop {
            let op = match self.peek_op() {
                Some(Op::Lt) => BinaryOp::Lt,
                Some(Op::Le) => BinaryOp::Le,
                Some(Op::Gt) => BinaryOp::Gt,
                Some(Op::Ge) => BinaryOp::Ge,
                Some(Op::EqEq) => BinaryOp::Eq,
                Some(Op::Ne) => BinaryOp::Ne,
                _ => return Ok(lhs),
            };
            self.bump()?;
            let rhs = self.additive()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn additive(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.multiplicative()?;
        loop {
            let op = match self.peek_op() {
                Some(Op::Plus) => BinaryOp::Add,
                Some(Op::Minus) => BinaryOp::Sub,
                _ => return Ok(lhs),
            };
            self.bump()?;
            let rhs = self.multiplicative()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn multiplicative(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.power()?;
        loop {
            let op = match self.peek_op() {
                Some(Op::Star) => BinaryOp::Mul,
                Some(Op::Slash) => BinaryOp::Div,
                Some(Op::Percent) => BinaryOp::Mod,
                _ => return Ok(lhs),
            };
            self.bump()?;
            let rhs = self.power()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn power(&mut self) -> Result<Expr, ParseError> {
        let base = self.unary()?;
        let is_pow = match self.peek_op() {
            Some(Op::StarStar) => true,
            Some(Op::Caret) => self.profile.caret_is_power(),
            _ => false,
        };
        if is_pow {
            self.bump()?;
            let exp = self.power()?;
            return Ok(Expr::Binary(BinaryOp::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        let op = match self.peek_op() {
            Some(Op::Minus) => Some(UnaryOp::Neg),
            Some(Op::Plus) => Some(UnaryOp::Plus),
            Some(Op::Bang) | Some(Op::Tilde) => Some(UnaryOp::Not),
            _ => None,
        };
        if let Some(op) = op {
            self.bump()?;
            let e = self.unary()?;
            // Fold negative literals so `-2` is a plain number.
            if let (UnaryOp::Neg, Expr::Num(v)) = (op, &e) {
                return Ok(Expr::Num(-v));
            }
            return Ok(Expr::Unary(op, Box::new(e)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        let t = self.bump()?;
        match t.tok {
            Tok::Num(v) => Ok(Expr::Num(v)),
            Tok::Str(s) => Ok(Expr::Str(s)),
            Tok::LParen => {
                let e = self.ternary()?;
                self.expect(Tok::RParen, "`)`")?;
                Ok(e)
            }
            Tok::LBrace => {
                let e = self.ternary()?;
                self.expect(Tok::RBrace, "`}`")?;
                Ok(e)
            }
            Tok::Ident(name) => {
                if matches!(self.peek().map(|t| t.tok), Some(Tok::LParen)) {
                    self.bump()?;
                    self.call(name, t.start)
                } else {
                    Ok(Expr::Ident(name))
                }
            }
            _ => Err(ParseError {
                message: format!(
                    "unexpected `{}` in expression",
                    &self.lex.src[t.start..t.end]
                ),
                offset: t.start,
                len: t.end - t.start,
            }),
        }
    }

    fn call(&mut self, name: String, start: usize) -> Result<Expr, ParseError> {
        if name == "v" && self.profile.circuit_access() {
            let args = self.lex.raw_args()?;
            self.expect(Tok::RParen, "`)`")?;
            return match args.as_slice() {
                [(a, _)] if !a.is_empty() => Ok(Expr::Voltage(fold(a), None)),
                [(a, _), (b, _)] if !a.is_empty() && !b.is_empty() => {
                    Ok(Expr::Voltage(fold(a), Some(fold(b))))
                }
                _ => Err(ParseError {
                    message: "V() takes one or two node names".into(),
                    offset: start,
                    len: self.last_end - start,
                }),
            };
        }
        if is_current_func(&name) && self.profile.circuit_access() {
            let save = self.lex.clone();
            let args = self.lex.raw_args()?;
            if let [(dev, _)] = args.as_slice()
                && !dev.is_empty()
            {
                self.expect(Tok::RParen, "`)`")?;
                return Ok(Expr::Current(name, fold(dev)));
            }
            self.lex = save;
        }
        let mut args = Vec::new();
        if matches!(self.peek().map(|t| t.tok), Some(Tok::RParen)) {
            self.bump()?;
            return Ok(Expr::Call(name, args));
        }
        loop {
            args.push(self.ternary()?);
            let t = self.bump()?;
            match t.tok {
                Tok::Comma => continue,
                Tok::RParen => break,
                _ => {
                    return Err(ParseError {
                        message: format!(
                            "expected `,` or `)` in call to {name}(), found `{}`",
                            &self.lex.src[t.start..t.end]
                        ),
                        offset: t.start,
                        len: t.end - t.start,
                    });
                }
            }
        }
        Ok(Expr::Call(name, args))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Expr::*;

    fn p(s: &str) -> Expr {
        parse(s, Profile::PARAM).unwrap_or_else(|e| panic!("{s}: {e}"))
    }

    fn b(op: BinaryOp, l: Expr, r: Expr) -> Expr {
        Binary(op, Box::new(l), Box::new(r))
    }

    #[test]
    fn precedence() {
        assert_eq!(
            p("1+2*3"),
            b(
                BinaryOp::Add,
                Num(1.0),
                b(BinaryOp::Mul, Num(2.0), Num(3.0))
            )
        );
        // unary minus binds tighter than **
        assert_eq!(
            p("-x**2"),
            b(
                BinaryOp::Pow,
                Unary(UnaryOp::Neg, Box::new(Ident("x".into()))),
                Num(2.0)
            )
        );
        // ** is right associative
        assert_eq!(
            p("2**3**2"),
            b(
                BinaryOp::Pow,
                Num(2.0),
                b(BinaryOp::Pow, Num(3.0), Num(2.0))
            )
        );
        // & | ^ share a level, left to right
        assert_eq!(
            p("1|0&0"),
            b(BinaryOp::And, b(BinaryOp::Or, Num(1.0), Num(0.0)), Num(0.0))
        );
        assert_eq!(
            p("a^b"),
            b(BinaryOp::Xor, Ident("a".into()), Ident("b".into()))
        );
        // comparison below arithmetic
        assert_eq!(
            p("1+1>1"),
            b(BinaryOp::Gt, b(BinaryOp::Add, Num(1.0), Num(1.0)), Num(1.0))
        );
    }

    #[test]
    fn caret_profiles() {
        let e = parse("a^b", Profile::LAPLACE).unwrap();
        assert_eq!(e, b(BinaryOp::Pow, Ident("a".into()), Ident("b".into())));
        let e = parse("a^b", Profile::VALUE).unwrap();
        assert!(matches!(e, Binary(BinaryOp::Pow, ..)));
        let e = parse("a^b", Profile::BEHAVIORAL).unwrap();
        assert!(matches!(e, Binary(BinaryOp::Xor, ..)));
    }

    #[test]
    fn ternary() {
        assert_eq!(
            p("1?2:3+10"),
            Ternary(
                Box::new(Num(1.0)),
                Box::new(Num(2.0)),
                Box::new(b(BinaryOp::Add, Num(3.0), Num(10.0)))
            )
        );
        let e = p("0?1:0?2:3");
        assert!(matches!(e, Ternary(_, _, ref c) if matches!(**c, Ternary(..))));
    }

    #[test]
    fn calls_and_access() {
        assert_eq!(p("max(1, 2)"), Call("max".into(), vec![Num(1.0), Num(2.0)]));
        assert_eq!(p("Doubled()"), Call("doubled".into(), vec![]));
        let e = parse("V(Out) - v(a, X1:B)", Profile::BEHAVIORAL).unwrap();
        assert_eq!(
            e,
            b(
                BinaryOp::Sub,
                Voltage("out".into(), None),
                Voltage("a".into(), Some("x1:b".into()))
            )
        );
        let e = parse("I(V1)*Ib(x1:Q3)", Profile::BEHAVIORAL).unwrap();
        assert_eq!(
            e,
            b(
                BinaryOp::Mul,
                Current("i".into(), "v1".into()),
                Current("ib".into(), "x1:q3".into())
            )
        );
        // if() is a function, not a current
        assert_eq!(
            p("if(1,2,3)"),
            Call("if".into(), vec![Num(1.0), Num(2.0), Num(3.0)])
        );
        assert_eq!(p("{1+2}"), b(BinaryOp::Add, Num(1.0), Num(2.0)));
        assert_eq!(p("\"a\"+1"), b(BinaryOp::Add, Str("a".into()), Num(1.0)));
        assert_eq!(p("-2"), Num(-2.0));
    }

    #[test]
    fn prefix_parsing() {
        let (e, n) = parse_prefix("2 off", Profile::PARAM).unwrap();
        assert_eq!((e, n), (Num(2.0), 1));
        let (e, n) = parse_prefix("1 + 2 * 3 g2=4", Profile::PARAM).unwrap();
        assert_eq!(n, 9);
        assert!(matches!(e, Binary(BinaryOp::Add, ..)));
        let (_, n) = parse_prefix("x/2 Cpar=1p", Profile::PARAM).unwrap();
        assert_eq!(n, 3);
        let (_, n) = parse_prefix("1u)", Profile::PARAM).unwrap();
        assert_eq!(n, 2);
    }

    #[test]
    fn errors() {
        for s in ["1+", "(1", "max(1,", "1 2", "a ? b", "*3", ""] {
            assert!(parse(s, Profile::PARAM).is_err(), "{s}");
        }
        let e = parse("1 + )", Profile::PARAM).unwrap_err();
        assert_eq!(e.offset, 4);
    }
}
