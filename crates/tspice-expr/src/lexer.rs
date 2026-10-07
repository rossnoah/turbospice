//! Expression tokenizer.

use tspice_units::{is_tail_char, scan_number};

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Num(f64),
    Str(String),
    /// Case-folded identifier.
    Ident(String),
    Op(Op),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Question,
    Colon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,
    Caret,
    Amp,
    Pipe,
    Bang,
    Tilde,
    Lt,
    Le,
    Gt,
    Ge,
    EqEq,
    Ne,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub offset: usize,
    pub len: usize,
}

/// Unicode-aware case folding used for every identifier and node name:
/// lower-case plus `µ` (U+00B5) -> `μ` (U+03BC) and `ß` -> `ss`.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'µ' => out.push('μ'),
            'ß' => out.push_str("ss"),
            c if c.is_ascii() => out.push(c.to_ascii_lowercase()),
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}

pub fn is_ident_start(c: char) -> bool {
    c.is_alphabetic()
        || c == '_'
        || c == '$'
        || (!c.is_ascii() && is_tail_char(c) && !is_op_char(c))
}

pub fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric()
        || c == '_'
        || c == '$'
        || (!c.is_ascii() && is_tail_char(c) && !is_op_char(c))
}

fn is_op_char(c: char) -> bool {
    matches!(c, '≥' | '≤' | '≠' | '\u{2212}')
}

/// A lazy lexer over a source string.
#[derive(Debug, Clone)]
pub struct Lexer<'a> {
    pub src: &'a str,
    pub pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    pub fn skip_ws(&mut self) {
        while let Some(c) = self.src[self.pos..].chars().next() {
            if c.is_whitespace() {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    /// Lex the next token (after whitespace). `Ok(None)` at end of input.
    pub fn next_token(&mut self) -> Result<Option<Token>, LexError> {
        self.skip_ws();
        let rest = &self.src[self.pos..];
        let Some(c) = rest.chars().next() else {
            return Ok(None);
        };
        let start = self.pos;
        let mk = |tok, len: usize| Token {
            tok,
            start,
            end: start + len,
        };
        let two = rest.get(..2).unwrap_or("");
        let t = match c {
            '0'..='9' | '.' => match scan_number(rest, false) {
                Some(Ok(sc)) => mk(Tok::Num(sc.value), sc.len),
                Some(Err(e)) => {
                    return Err(LexError {
                        message: e.to_string(),
                        offset: start,
                        len: 1,
                    });
                }
                None => {
                    return Err(LexError {
                        message: format!("unexpected character `{c}`"),
                        offset: start,
                        len: c.len_utf8(),
                    });
                }
            },
            '"' => {
                let body = &rest[1..];
                match body.find('"') {
                    Some(i) => mk(Tok::Str(body[..i].to_string()), i + 2),
                    None => {
                        return Err(LexError {
                            message: "unterminated string".into(),
                            offset: start,
                            len: rest.len(),
                        });
                    }
                }
            }
            '(' => mk(Tok::LParen, 1),
            ')' => mk(Tok::RParen, 1),
            '{' => mk(Tok::LBrace, 1),
            '}' => mk(Tok::RBrace, 1),
            ',' => mk(Tok::Comma, 1),
            '?' => mk(Tok::Question, 1),
            ':' => mk(Tok::Colon, 1),
            '+' => mk(Tok::Op(Op::Plus), 1),
            '-' => mk(Tok::Op(Op::Minus), 1),
            '\u{2212}' => mk(Tok::Op(Op::Minus), c.len_utf8()),
            '*' if two == "**" => mk(Tok::Op(Op::StarStar), 2),
            '*' => mk(Tok::Op(Op::Star), 1),
            '/' => mk(Tok::Op(Op::Slash), 1),
            '%' => mk(Tok::Op(Op::Percent), 1),
            '^' => mk(Tok::Op(Op::Caret), 1),
            '&' if two == "&&" => mk(Tok::Op(Op::Amp), 2),
            '&' => mk(Tok::Op(Op::Amp), 1),
            '|' if two == "||" => mk(Tok::Op(Op::Pipe), 2),
            '|' => mk(Tok::Op(Op::Pipe), 1),
            '!' if two == "!=" => mk(Tok::Op(Op::Ne), 2),
            '!' => mk(Tok::Op(Op::Bang), 1),
            '~' => mk(Tok::Op(Op::Tilde), 1),
            '<' if two == "<=" => mk(Tok::Op(Op::Le), 2),
            '<' if two == "<>" => mk(Tok::Op(Op::Ne), 2),
            '<' => mk(Tok::Op(Op::Lt), 1),
            '>' if two == ">=" => mk(Tok::Op(Op::Ge), 2),
            '>' => mk(Tok::Op(Op::Gt), 1),
            '=' if two == "==" => mk(Tok::Op(Op::EqEq), 2),
            '≥' => mk(Tok::Op(Op::Ge), c.len_utf8()),
            '≤' => mk(Tok::Op(Op::Le), c.len_utf8()),
            '≠' => mk(Tok::Op(Op::Ne), c.len_utf8()),
            'π' => mk(Tok::Ident("pi".into()), c.len_utf8()),
            c if is_ident_start(c) => {
                let mut len = 0;
                for ch in rest.chars() {
                    if is_ident_char(ch) {
                        len += ch.len_utf8();
                    } else {
                        break;
                    }
                }
                mk(Tok::Ident(fold(&rest[..len])), len)
            }
            _ => {
                return Err(LexError {
                    message: format!("unexpected character `{c}`"),
                    offset: start,
                    len: c.len_utf8(),
                });
            }
        };
        self.pos = t.end;
        Ok(Some(t))
    }

    /// Peek the next token without consuming it.
    pub fn peek(&self) -> Result<Option<Token>, LexError> {
        self.clone().next_token()
    }

    /// Read raw text up to (not including) the `)` that closes the current
    /// parenthesis level, splitting at top-level commas. Used for `V(...)`
    /// and `I(...)`, whose arguments are node/device names, not expressions.
    pub fn raw_args(&mut self) -> Result<Vec<(String, usize)>, LexError> {
        let start = self.pos;
        let mut depth = 0i32;
        let mut args = Vec::new();
        let mut arg_start = self.pos;
        for (off, c) in self.src[start..].char_indices() {
            let at = start + off;
            match c {
                '(' | '{' => depth += 1,
                '}' => depth -= 1,
                ')' if depth > 0 => depth -= 1,
                ')' => {
                    args.push((self.src[arg_start..at].trim().to_string(), arg_start));
                    self.pos = at;
                    return Ok(args);
                }
                ',' if depth == 0 => {
                    args.push((self.src[arg_start..at].trim().to_string(), arg_start));
                    arg_start = at + 1;
                }
                _ => {}
            }
        }
        Err(LexError {
            message: "missing `)`".into(),
            offset: start,
            len: self.src.len() - start,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok> {
        let mut l = Lexer::new(s);
        let mut v = Vec::new();
        while let Some(t) = l.next_token().unwrap() {
            v.push(t.tok);
        }
        v
    }

    #[test]
    fn basic_tokens() {
        assert_eq!(
            toks("1k*Rx + 2**3"),
            vec![
                Tok::Num(1000.0),
                Tok::Op(Op::Star),
                Tok::Ident("rx".into()),
                Tok::Op(Op::Plus),
                Tok::Num(2.0),
                Tok::Op(Op::StarStar),
                Tok::Num(3.0)
            ]
        );
        assert_eq!(toks("a<>b")[1], Tok::Op(Op::Ne));
        assert_eq!(toks("a≥b")[1], Tok::Op(Op::Ge));
        assert_eq!(toks("π"), vec![Tok::Ident("pi".into())]);
        assert_eq!(toks("\"ab c\""), vec![Tok::Str("ab c".into())]);
        assert_eq!(
            toks("10V*2"),
            vec![Tok::Num(10.0), Tok::Op(Op::Star), Tok::Num(2.0)]
        );
    }

    #[test]
    fn folding() {
        assert_eq!(fold("ABC"), "abc");
        assert_eq!(fold("nµ"), fold("nμ"));
        assert_eq!(fold("Straße"), "strasse");
    }

    #[test]
    fn raw_args_split() {
        let mut l = Lexer::new("a, x1:b) + 1");
        let a = l.raw_args().unwrap();
        assert_eq!(
            a.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            vec!["a", "x1:b"]
        );
        assert_eq!(&l.src[l.pos..], ") + 1");
    }

    #[test]
    fn errors() {
        assert!(Lexer::new("\"abc").next_token().is_err());
        assert!(Lexer::new("#").next_token().is_err());
        assert!(Lexer::new("1k5v").next_token().is_err());
    }
}
