//! Physical -> logical lines: title, comments, `+` continuation.
//!
//! Rules (lexical.md §1-4, oracle-confirmed in answers.md):
//! * `*` as the first non-blank character comments out the line, and does
//!   not interrupt a `+` continuation run;
//! * `;` starts a comment that runs to the end of the line (not inside a
//!   double-quoted string);
//! * a line starting with `+` continues the previous one; the joint is a
//!   space (`1` / `+k` is two tokens, not `1k`).

use crate::source::{FileId, Span};

/// One statement's text after continuation joining, with a map back to file
/// offsets.
#[derive(Debug, Clone, PartialEq)]
pub struct LogicalLine {
    pub file: FileId,
    pub text: String,
    /// `(text offset, file offset)` at the start of each joined piece.
    pub map: Vec<(u32, u32)>,
    /// 1-based physical line number of the first piece.
    pub line_no: usize,
}

impl LogicalLine {
    /// File offset for a byte offset in [`LogicalLine::text`].
    pub fn file_offset(&self, text_off: usize) -> usize {
        let t = text_off as u32;
        let i = self
            .map
            .partition_point(|&(to, _)| to <= t)
            .saturating_sub(1);
        let (to, fo) = self.map[i];
        (fo + (t - to)) as usize
    }

    /// Span for a byte range of [`LogicalLine::text`].
    pub fn span(&self, start: usize, end: usize) -> Span {
        let s = self.file_offset(start);
        let e = if end > start {
            self.file_offset(end - 1) + 1
        } else {
            s
        };
        Span::new(self.file, s, e.max(s))
    }

    pub fn full_span(&self) -> Span {
        self.span(0, self.text.len())
    }
}

/// Result of splitting a file.
#[derive(Debug, Clone, Default)]
pub struct Split {
    pub title: Option<(String, Span)>,
    pub lines: Vec<LogicalLine>,
}

/// Find a `;` or `$` comment (outside double quotes). Returns the kept
/// prefix length. Oracle: `$` starts a comment both as ` $ text` and inside
/// a token (`1k$nospace`), but a token *starting* with `$` is a name
/// (`$G_VDD` global nodes), unless the `$` stands alone.
fn comment_start(s: &str) -> usize {
    let mut in_quote = false;
    let mut prev: Option<char> = None;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        match c {
            '"' => in_quote = !in_quote,
            ';' if !in_quote => return i,
            '$' if !in_quote => {
                let next = it.peek().map(|x| x.1);
                let at_token_start = prev.is_none_or(|p| p.is_whitespace());
                let alone = next.is_none_or(char::is_whitespace);
                if !at_token_start || alone {
                    return i;
                }
            }
            _ => {}
        }
        prev = Some(c);
    }
    s.len()
}

/// Split file text into logical lines. With `has_title`, the first physical
/// line is the title and never a statement.
pub fn split(file: FileId, text: &str, has_title: bool) -> Split {
    let mut out = Split::default();
    let mut offset = 0usize;
    let mut first = true;
    for (idx, raw) in text.split('\n').enumerate() {
        let line_start = offset;
        offset += raw.len() + 1;
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if first && has_title {
            first = false;
            let t = raw.strip_prefix('\u{feff}').unwrap_or(raw);
            out.title = Some((
                t.trim().to_string(),
                Span::new(file, line_start, line_start + raw.len()),
            ));
            continue;
        }
        first = false;
        let lead = raw.len() - raw.trim_start().len();
        let content = &raw[lead..];
        let content = content.strip_prefix('\u{feff}').unwrap_or(content);
        if content.starts_with('*') {
            continue;
        }
        let content = &content[..comment_start(content)];
        let content = content.trim_end();
        if content.is_empty() {
            continue;
        }
        let content_off = line_start + (raw.len() - raw.trim_start().len());
        if let Some(rest) = content.strip_prefix('+')
            && let Some(prev) = out.lines.last_mut()
        {
            prev.text.push(' ');
            let to = prev.text.len() as u32;
            prev.map.push((to, (content_off + 1) as u32));
            prev.text.push_str(rest);
            continue;
        }
        out.lines.push(LogicalLine {
            file,
            text: content.to_string(),
            map: vec![(0, content_off as u32)],
            line_no: idx + 1,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_comments_continuations() {
        let src = "My title R1 a b 1\n* comment\nR1 a b\n+ 1k ; tail comment\n\n  R2 a 0 {1k\n* interleaved\n+ *2}\n.param s=\"a;b\" ; c\n";
        let s = split(FileId(0), src, true);
        assert_eq!(s.title.as_ref().unwrap().0, "My title R1 a b 1");
        let texts: Vec<_> = s.lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            vec!["R1 a b  1k", "R2 a 0 {1k  *2}", ".param s=\"a;b\""]
        );
        assert_eq!(s.lines[0].line_no, 3);
        // map back: "1k" in the joined text points at line 4
        let l = &s.lines[0];
        let pos = l.text.find("1k").unwrap();
        let off = l.file_offset(pos);
        assert_eq!(&src[off..off + 2], "1k");
        let sp = l.span(pos, pos + 2);
        assert_eq!(&src[sp.start as usize..sp.end as usize], "1k");
    }

    #[test]
    fn dollar_comments() {
        let s = split(
            FileId(0),
            "t\nV1 a 0 1 $ hspice comment\nR4 a 0 1k$nospace\nV2 $G_VDD 0 1\nX1 a $\n",
            true,
        );
        let texts: Vec<_> = s.lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            vec!["V1 a 0 1", "R4 a 0 1k", "V2 $G_VDD 0 1", "X1 a"]
        );
    }

    #[test]
    fn no_title_for_includes() {
        let s = split(FileId(1), ".model d d\n", false);
        assert!(s.title.is_none());
        assert_eq!(s.lines.len(), 1);
    }

    #[test]
    fn crlf_and_bom() {
        let s = split(FileId(0), "\u{feff}title\r\nV1 a 0 1\r\n+ AC 1\r\n", true);
        assert_eq!(s.title.unwrap().0, "title");
        assert_eq!(s.lines[0].text, "V1 a 0 1  AC 1");
    }
}
