//! Text-file encoding and line handling shared by `.asc`, `.asy` and `.plt`.
//!
//! LTspice writes 8-bit "ANSI" text (Windows-1252) when every character is
//! representable and UTF-16LE without a byte-order mark otherwise. Third-party
//! tools occasionally produce UTF-8. Line endings are CRLF or LF.
//!
//! Detection order (format spec, asc.md §1):
//! 1. `FF FE` BOM: UTF-16LE. 2. `EF BB BF` BOM: UTF-8.
//! 3. NUL bytes at most odd offsets of the first 512 bytes: UTF-16LE.
//! 4. Pure ASCII. 5. Valid UTF-8. 6. Otherwise Windows-1252.

use serde::{Deserialize, Serialize};

/// The byte encoding of a text file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Encoding {
    /// 7-bit ASCII (written as Windows-1252, which is a superset).
    #[default]
    Ascii,
    /// Windows-1252 ("ANSI").
    Windows1252,
    /// UTF-8 without BOM.
    Utf8,
    /// UTF-8 with a BOM.
    Utf8Bom,
    /// UTF-16 little-endian without BOM (what LTspice writes).
    Utf16Le,
    /// UTF-16 little-endian with a BOM.
    Utf16LeBom,
}

/// A line terminator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Newline {
    #[default]
    Lf,
    CrLf,
    Cr,
}

impl Newline {
    pub fn as_str(self) -> &'static str {
        match self {
            Newline::Lf => "\n",
            Newline::CrLf => "\r\n",
            Newline::Cr => "\r",
        }
    }
}

/// How a document was stored on disk. Used to write it back the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceInfo {
    pub encoding: Encoding,
    /// Dominant line terminator (used for lines that have no original text).
    pub newline: Newline,
    /// Whether the original ended with a line terminator.
    pub final_newline: bool,
}

impl Default for SourceInfo {
    /// LTspice 26 writer defaults: ANSI, LF, final newline.
    fn default() -> Self {
        SourceInfo {
            encoding: Encoding::Ascii,
            newline: Newline::Lf,
            final_newline: true,
        }
    }
}

impl SourceInfo {
    /// Symbol files written by LTspice use CRLF.
    pub fn crlf() -> Self {
        SourceInfo {
            newline: Newline::CrLf,
            ..Self::default()
        }
    }
}

fn looks_utf16le(b: &[u8]) -> bool {
    if b.len() < 4 {
        return false;
    }
    let probe = &b[..b.len().min(512)];
    let odd: Vec<u8> = probe.iter().skip(1).step_by(2).copied().collect();
    let zeros = odd.iter().filter(|&&x| x == 0).count();
    zeros >= ((odd.len() as f64 * 0.6) as usize).max(1)
}

fn decode_utf16(b: &[u8]) -> String {
    let units: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Decode a Windows-1252 byte string. The five undefined bytes map to the
/// matching C1 control characters, as Windows does, so decoding is lossless.
pub fn decode_cp1252(b: &[u8]) -> String {
    let (s, _, _) = encoding_rs::WINDOWS_1252.decode(b);
    s.into_owned()
}

/// Encode as Windows-1252; `None` if a character is not representable.
pub fn encode_cp1252(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        let u = c as u32;
        if u < 0x80 || (0xA0..=0xFF).contains(&u) || matches!(u, 0x81 | 0x8D | 0x8F | 0x90 | 0x9D) {
            out.push(u as u8);
            continue;
        }
        let mut buf = [0u8; 4];
        let (bytes, _, had_errors) = encoding_rs::WINDOWS_1252.encode(c.encode_utf8(&mut buf));
        if had_errors || bytes.len() != 1 {
            return None;
        }
        out.push(bytes[0]);
    }
    Some(out)
}

/// Decode bytes, detecting the encoding and dominant line terminator.
pub fn decode(b: &[u8]) -> (String, SourceInfo) {
    let (text, encoding) = if b.starts_with(&[0xFF, 0xFE]) {
        (decode_utf16(&b[2..]), Encoding::Utf16LeBom)
    } else if b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        (
            String::from_utf8_lossy(&b[3..]).into_owned(),
            Encoding::Utf8Bom,
        )
    } else if looks_utf16le(b) {
        (decode_utf16(b), Encoding::Utf16Le)
    } else if b.is_ascii() {
        (
            String::from_utf8(b.to_vec()).unwrap_or_default(),
            Encoding::Ascii,
        )
    } else if let Ok(s) = std::str::from_utf8(b) {
        (s.to_string(), Encoding::Utf8)
    } else {
        (decode_cp1252(b), Encoding::Windows1252)
    };
    let crlf = text.matches("\r\n").count();
    let lf = text.matches('\n').count() - crlf;
    let cr = text.matches('\r').count() - crlf;
    let newline = if crlf >= lf && crlf >= cr && crlf > 0 {
        Newline::CrLf
    } else if cr > lf {
        Newline::Cr
    } else {
        Newline::Lf
    };
    let final_newline = text.ends_with('\n') || text.ends_with('\r');
    (
        text,
        SourceInfo {
            encoding,
            newline,
            final_newline,
        },
    )
}

/// Encode text with the given encoding. If the text cannot be represented in an
/// 8-bit encoding, fall back to UTF-16LE without BOM, as LTspice does.
pub fn encode(text: &str, encoding: Encoding) -> (Vec<u8>, Encoding) {
    match encoding {
        Encoding::Ascii | Encoding::Windows1252 => match encode_cp1252(text) {
            Some(b) => {
                let enc = if b.is_ascii() {
                    encoding
                } else {
                    Encoding::Windows1252
                };
                (b, enc)
            }
            None => (encode_utf16(text, false), Encoding::Utf16Le),
        },
        Encoding::Utf8 => (text.as_bytes().to_vec(), Encoding::Utf8),
        Encoding::Utf8Bom => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend_from_slice(text.as_bytes());
            (v, Encoding::Utf8Bom)
        }
        Encoding::Utf16Le => (encode_utf16(text, false), Encoding::Utf16Le),
        Encoding::Utf16LeBom => (encode_utf16(text, true), Encoding::Utf16LeBom),
    }
}

fn encode_utf16(text: &str, bom: bool) -> Vec<u8> {
    let mut v = Vec::with_capacity(text.len() * 2 + 2);
    if bom {
        v.extend_from_slice(&[0xFF, 0xFE]);
    }
    for u in text.encode_utf16() {
        v.extend_from_slice(&u.to_le_bytes());
    }
    v
}

/// One physical line: its content and its terminator (empty for a final line
/// without a newline).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawLine<'a> {
    pub content: &'a str,
    pub terminator: &'a str,
}

impl<'a> RawLine<'a> {
    pub fn full(&self) -> String {
        format!("{}{}", self.content, self.terminator)
    }
}

/// Split text into lines, keeping each terminator (CRLF, LF or CR).
pub fn split_lines_raw(text: &str) -> Vec<RawLine<'_>> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                out.push(RawLine {
                    content: &text[start..i],
                    terminator: &text[i..i + 1],
                });
                i += 1;
                start = i;
            }
            b'\r' => {
                let end = if bytes.get(i + 1) == Some(&b'\n') {
                    i + 2
                } else {
                    i + 1
                };
                out.push(RawLine {
                    content: &text[start..i],
                    terminator: &text[i..end],
                });
                i = end;
                start = i;
            }
            _ => i += 1,
        }
    }
    if start < bytes.len() {
        out.push(RawLine {
            content: &text[start..],
            terminator: "",
        });
    }
    out
}

/// Original source text attached to a record, for byte-exact writing.
///
/// It holds the record's physical line *including its terminator*, preceded by
/// any blank lines that came before it. Two `Raw` values always compare equal,
/// so `PartialEq` on records compares only their meaning.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Raw(pub Option<String>);

impl PartialEq for Raw {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Raw {
    pub fn none() -> Self {
        Raw(None)
    }
    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }
    pub fn text(&self) -> Option<&str> {
        self.0.as_deref()
    }
    /// The record line itself without leading blank lines or the terminator.
    pub fn line(&self) -> Option<&str> {
        let t = self.0.as_deref()?;
        let lines = split_lines_raw(t);
        lines.last().map(|l| l.content)
    }
}

/// Accumulates output lines, reusing original text for unchanged records.
pub(crate) struct Writer {
    pub out: String,
    pub newline: Newline,
    /// Whether the previous chunk ended without a terminator.
    open_line: bool,
}

impl Writer {
    pub fn new(newline: Newline) -> Self {
        Writer {
            out: String::new(),
            newline,
            open_line: false,
        }
    }

    fn close_open(&mut self) {
        if self.open_line {
            self.out.push_str(self.newline.as_str());
            self.open_line = false;
        }
    }

    /// Write a record: the original text when `unchanged` and available, else
    /// the canonical form followed by the document newline.
    pub fn record(&mut self, raw: &Raw, canonical: &str, unchanged: bool) {
        self.close_open();
        match raw.text() {
            Some(t) if unchanged => {
                self.out.push_str(t);
                self.open_line = !(t.ends_with('\n') || t.ends_with('\r'));
            }
            Some(t) => {
                // Keep the leading blank lines and the original terminator.
                let lines = split_lines_raw(t);
                let n = lines.len();
                for l in &lines[..n.saturating_sub(1)] {
                    self.out.push_str(&l.full());
                }
                let term = lines.last().map(|l| l.terminator).unwrap_or("");
                self.out.push_str(canonical);
                if term.is_empty() {
                    self.open_line = true;
                } else {
                    self.out.push_str(term);
                }
            }
            None => {
                self.out.push_str(canonical);
                self.out.push_str(self.newline.as_str());
            }
        }
    }

    /// Write trailing material verbatim (blank lines at the end of a file).
    pub fn trailing(&mut self, raw: &Raw) {
        if let Some(t) = raw.text() {
            self.close_open();
            self.out.push_str(t);
            self.open_line = !(t.is_empty() || t.ends_with('\n') || t.ends_with('\r'));
        }
    }

    pub fn finish(self) -> String {
        self.out
    }
}

/// Builds `Raw` values while scanning lines: blank lines are buffered and
/// attached to the next record.
pub(crate) struct RawCollector {
    pending: String,
}

impl RawCollector {
    pub fn new() -> Self {
        RawCollector {
            pending: String::new(),
        }
    }
    pub fn blank(&mut self, l: &RawLine<'_>) {
        self.pending.push_str(l.content);
        self.pending.push_str(l.terminator);
    }
    pub fn take(&mut self, l: &RawLine<'_>) -> Raw {
        let mut s = std::mem::take(&mut self.pending);
        s.push_str(l.content);
        s.push_str(l.terminator);
        Raw(Some(s))
    }
    pub fn rest(&mut self) -> Raw {
        if self.pending.is_empty() {
            Raw(None)
        } else {
            Raw(Some(std::mem::take(&mut self.pending)))
        }
    }
}

/// Split a line on runs of spaces/tabs.
pub(crate) fn tokens(line: &str) -> Vec<&str> {
    line.split([' ', '\t']).filter(|s| !s.is_empty()).collect()
}

/// The raw text after the `n`-th whitespace-separated token, with one
/// separating space removed. `None` if there is nothing after it.
pub(crate) fn rest_after(line: &str, n: usize) -> Option<&str> {
    let mut i = 0;
    let b = line.as_bytes();
    let ws = |c: u8| c == b' ' || c == b'\t';
    for _ in 0..n {
        while i < b.len() && ws(b[i]) {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        while i < b.len() && !ws(b[i]) {
            i += 1;
        }
    }
    if i >= b.len() {
        return None;
    }
    Some(&line[i + 1..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_encodings() {
        assert_eq!(decode(b"Version 4\n").1.encoding, Encoding::Ascii);
        assert_eq!(decode(b"x \xb5\r\n").1.encoding, Encoding::Windows1252);
        assert_eq!(
            decode("x \u{3bc}\r\n".as_bytes()).1.encoding,
            Encoding::Utf8
        );
        let u16: Vec<u8> = "Version 4\n"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let (t, info) = decode(&u16);
        assert_eq!(t, "Version 4\n");
        assert_eq!(info.encoding, Encoding::Utf16Le);
        assert_eq!(decode(b"a\r\nb\r\n").1.newline, Newline::CrLf);
    }

    #[test]
    fn cp1252_lossless() {
        let all: Vec<u8> = (0u8..=255).collect();
        let s = decode_cp1252(&all);
        assert_eq!(encode_cp1252(&s).unwrap(), all);
    }

    #[test]
    fn encode_falls_back_to_utf16() {
        let (b, e) = encode("R=1\u{3a9}\n", Encoding::Ascii);
        assert_eq!(e, Encoding::Utf16Le);
        assert_eq!(b[1], 0);
    }

    #[test]
    fn splits_lines() {
        let l = split_lines_raw("a\r\nb\nc\rd");
        assert_eq!(l.len(), 4);
        assert_eq!(l[0].terminator, "\r\n");
        assert_eq!(l[2].terminator, "\r");
        assert_eq!(l[3].terminator, "");
    }

    #[test]
    fn rest_after_works() {
        assert_eq!(rest_after("SYMATTR Value 10k 5", 2), Some("10k 5"));
        assert_eq!(rest_after("SYMATTR SpiceLine2 ", 2), Some(""));
        assert_eq!(rest_after("SYMATTR Value", 2), None);
        assert_eq!(rest_after("TEXT 1 2 Left 2  !x", 5), Some(" !x"));
    }
}
