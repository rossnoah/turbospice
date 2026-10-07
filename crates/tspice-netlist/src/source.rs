//! Source files, encoding detection and spans.

use std::path::{Path, PathBuf};

/// Index of a file in a [`SourceMap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct FileId(pub u32);

/// A byte range in one source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub file: FileId,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(file: FileId, start: usize, end: usize) -> Self {
        Span {
            file,
            start: start as u32,
            end: end.max(start) as u32,
        }
    }
    /// Smallest span covering both (same file assumed).
    pub fn to(self, other: Span) -> Span {
        if self.file != other.file {
            return self;
        }
        Span {
            file: self.file,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
    pub fn len(&self) -> usize {
        (self.end - self.start) as usize
    }
    pub fn is_empty(&self) -> bool {
        self.end == self.start
    }
}

/// Text encodings LTspice accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16LeBom,
    /// Latin-1 / Windows-1252 fallback for bytes that are not valid UTF-8.
    Latin1,
}

/// Decode a netlist file. UTF-16LE is detected by a BOM or by NUL bytes in
/// odd positions; UTF-8 (with or without BOM) is preferred; anything that is
/// not valid UTF-8 is decoded as Windows-1252 (a superset of Latin-1).
pub fn decode(bytes: &[u8]) -> (String, Encoding) {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return (decode_utf16le(&bytes[2..]), Encoding::Utf16LeBom);
    }
    if looks_utf16le(bytes) {
        return (decode_utf16le(bytes), Encoding::Utf16Le);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (
            String::from_utf8_lossy(rest).into_owned(),
            Encoding::Utf8Bom,
        );
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => (s.to_string(), Encoding::Utf8),
        Err(_) => {
            let (s, _, _) = encoding_rs::WINDOWS_1252.decode(bytes);
            (s.into_owned(), Encoding::Latin1)
        }
    }
}

fn looks_utf16le(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }
    let n = bytes.len().min(512) & !1;
    let odd_nuls = bytes[..n]
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|&&b| b == 0)
        .count();
    let even_nuls = bytes[..n].iter().step_by(2).filter(|&&b| b == 0).count();
    odd_nuls * 2 >= n / 2 && even_nuls * 8 < n / 2
}

fn decode_utf16le(b: &[u8]) -> String {
    let units: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Kinds of library files that cannot be read as plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protected {
    /// `\r\n<Binary File>\r\n\r\n\x1A` header.
    Binary,
    /// `* LTspice Encrypted File` header.
    Encrypted,
}

/// Detect vendor-protected model files (see library-inventory.md). We never
/// attempt to decode these.
pub fn detect_protected(bytes: &[u8]) -> Option<Protected> {
    let head = &bytes[..bytes.len().min(64)];
    if head.windows(13).any(|w| w == b"<Binary File>") {
        return Some(Protected::Binary);
    }
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    if text
        .lines()
        .take(12)
        .any(|l| l.trim_start().starts_with("* LTspice Encrypted File"))
    {
        return Some(Protected::Encrypted);
    }
    None
}

/// One loaded file.
#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub text: String,
    pub encoding: Encoding,
    /// Byte offsets where each line starts.
    line_starts: Vec<u32>,
}

impl SourceFile {
    pub fn new(path: PathBuf, text: String, encoding: Encoding) -> Self {
        let mut line_starts = vec![0u32];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i as u32 + 1);
            }
        }
        SourceFile {
            path,
            text,
            encoding,
            line_starts,
        }
    }

    /// 1-based line and column (column counted in characters).
    pub fn line_col(&self, offset: u32) -> (usize, usize) {
        let line = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.line_starts[line] as usize;
        let end = (offset as usize).min(self.text.len());
        let col = self
            .text
            .get(start..end)
            .map(|s| s.chars().count())
            .unwrap_or(0);
        (line + 1, col + 1)
    }

    /// Text of a 1-based line without the line terminator.
    pub fn line_text(&self, line: usize) -> &str {
        let Some(&s) = self.line_starts.get(line.wrapping_sub(1)) else {
            return "";
        };
        let e = self
            .line_starts
            .get(line)
            .map(|&e| e as usize)
            .unwrap_or(self.text.len());
        self.text[s as usize..e].trim_end_matches(['\n', '\r'])
    }

    pub fn dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    }
}

/// All files loaded while parsing/elaborating.
#[derive(Debug, Clone, Default)]
pub struct SourceMap {
    pub files: Vec<SourceFile>,
}

impl SourceMap {
    pub fn add(&mut self, file: SourceFile) -> FileId {
        self.files.push(file);
        FileId(self.files.len() as u32 - 1)
    }
    pub fn get(&self, id: FileId) -> &SourceFile {
        &self.files[id.0 as usize]
    }
    pub fn find(&self, path: &Path) -> Option<FileId> {
        self.files
            .iter()
            .position(|f| f.path == path)
            .map(|i| FileId(i as u32))
    }
    /// Source text covered by a span.
    pub fn snippet(&self, span: Span) -> &str {
        let f = self.get(span.file);
        f.text
            .get(span.start as usize..span.end as usize)
            .unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_variants() {
        let s = "R1 a b 1µ\n";
        assert_eq!(decode(s.as_bytes()), (s.to_string(), Encoding::Utf8));
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice(s.as_bytes());
        assert_eq!(decode(&bom), (s.to_string(), Encoding::Utf8Bom));
        let u16: Vec<u8> = s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert_eq!(decode(&u16), (s.to_string(), Encoding::Utf16Le));
        let mut u16b = vec![0xFF, 0xFE];
        u16b.extend_from_slice(&u16);
        assert_eq!(decode(&u16b), (s.to_string(), Encoding::Utf16LeBom));
        // 0xB5 = µ in Latin-1, invalid as UTF-8
        assert_eq!(
            decode(b"C1 a b 1\xB5\n"),
            ("C1 a b 1µ\n".to_string(), Encoding::Latin1)
        );
    }

    #[test]
    fn line_columns() {
        let f = SourceFile::new(
            "x.cir".into(),
            "title\nR1 a b 1k\r\n  µx y\n".into(),
            Encoding::Utf8,
        );
        assert_eq!(f.line_col(0), (1, 1));
        assert_eq!(f.line_col(6), (2, 1));
        assert_eq!(f.line_col(9), (2, 4));
        let off = f.text.find('x').unwrap() as u32;
        assert_eq!(f.line_col(off), (3, 4));
        assert_eq!(f.line_text(2), "R1 a b 1k");
        assert_eq!(f.line_text(3), "  µx y");
        assert_eq!(f.line_text(9), "");
    }

    #[test]
    fn protected_detection() {
        assert_eq!(
            detect_protected(b"\r\n<Binary File>\r\n\r\n\x1a\x00\x01"),
            Some(Protected::Binary)
        );
        assert_eq!(
            detect_protected(b"* LTspice Encrypted File\n*\n* Begin:\n A1 B2\n"),
            Some(Protected::Encrypted)
        );
        assert_eq!(detect_protected(b".model D D\n"), None);
    }
}
