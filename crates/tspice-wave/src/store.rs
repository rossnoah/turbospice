//! Native results store: an append-only, chunked, columnar file.
//!
//! The simulator appends points while it runs; readers (GUI, agents) can open
//! the file at any time, see every complete chunk, and call
//! [`StoreReader::refresh`] to pick up new ones ("marching waveforms").
//!
//! # Layout (little endian, every record 8-byte aligned, so it is mmap-friendly)
//!
//! ```text
//! file header   b"TSPWAVE\0" | version u32 | flags u32 (bit0 = complex) | n_vars u32 | pad u32 | meta_len u64
//! metadata      JSON {title, analysis, variables, meta}, zero-padded to 8
//! records*      tag u32 | run u32 | n_points u32 | pad u32 | payload_len u64 | reserved u64   (32 bytes)
//!               payload (payload_len bytes, a multiple of 8)
//! ```
//!
//! Record tags:
//! - `RUN!`: starts a `.step` run. Payload: JSON `[[name, value], ...]` (padded).
//! - `DIGI`: digital change lists of the current run (`.digital` logic,
//!   [`Run::digital`]). Payload: JSON array of `DigitalTrace` (padded).
//! - `CHNK`: `n_points` points of the current run. Payload: per variable a
//!   `(min, max)` f64 pair (real part for complex data; the chunk summary that
//!   makes coarse zoom levels cheap), then the columns: for each variable
//!   `n_points` f64 values (complex: `re, im` pairs).
//!
//! A record whose payload is not entirely on disk yet is ignored, so a reader
//! racing the writer never sees torn data.

use crate::dataset::{AnalysisKind, Columns, Dataset, DigitalTrace, Run, Variable};
use num_complex::Complex64;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"TSPWAVE\0";
const VERSION: u32 = 1;
const TAG_RUN: u32 = u32::from_le_bytes(*b"RUN!");
const TAG_CHUNK: u32 = u32::from_le_bytes(*b"CHNK");
const TAG_DIGI: u32 = u32::from_le_bytes(*b"DIGI");
const FILE_HEADER: usize = 32;
const REC_HEADER: usize = 32;

/// Default number of points per chunk.
pub const DEFAULT_CHUNK_POINTS: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a TurboSpice results file")]
    BadMagic,
    #[error("unsupported store version {0}")]
    Version(u32),
    #[error("corrupt metadata: {0}")]
    Meta(String),
    #[error("expected {expected} values per point, got {got}")]
    Arity { expected: usize, got: usize },
    #[error("no run started")]
    NoRun,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoreMeta {
    title: String,
    analysis: AnalysisKind,
    variables: Vec<Variable>,
    meta: Vec<(String, String)>,
}

fn pad8(n: usize) -> usize {
    (n + 7) & !7
}

/// Streaming writer.
pub struct StoreWriter {
    out: BufWriter<File>,
    n_vars: usize,
    complex: bool,
    chunk_points: usize,
    run: Option<u32>,
    next_run: u32,
    /// Pending points, row-major: `stride` values per variable (the real
    /// value, or re/im for complex), `n_vars * stride` per point.
    pending: Vec<f64>,
    pending_points: usize,
    /// Scratch for a chunk's payload.
    payload: Vec<u8>,
}

impl StoreWriter {
    pub fn create(
        path: impl AsRef<Path>,
        title: &str,
        analysis: AnalysisKind,
        variables: &[Variable],
        complex: bool,
        meta: &[(String, String)],
    ) -> Result<StoreWriter, StoreError> {
        let mut out = BufWriter::new(File::create(path)?);
        let m = StoreMeta {
            title: title.into(),
            analysis,
            variables: variables.to_vec(),
            meta: meta.to_vec(),
        };
        let json = serde_json::to_vec(&m).map_err(|e| StoreError::Meta(e.to_string()))?;
        let mut head = Vec::with_capacity(FILE_HEADER);
        head.extend_from_slice(MAGIC);
        head.extend_from_slice(&VERSION.to_le_bytes());
        head.extend_from_slice(&u32::from(complex).to_le_bytes());
        head.extend_from_slice(&(variables.len() as u32).to_le_bytes());
        head.extend_from_slice(&0u32.to_le_bytes());
        head.extend_from_slice(&(json.len() as u64).to_le_bytes());
        out.write_all(&head)?;
        out.write_all(&json)?;
        out.write_all(&vec![0u8; pad8(json.len()) - json.len()])?;
        out.flush()?;
        Ok(StoreWriter {
            out,
            n_vars: variables.len(),
            complex,
            chunk_points: DEFAULT_CHUNK_POINTS,
            run: None,
            next_run: 0,
            pending: Vec::new(),
            pending_points: 0,
            payload: Vec::new(),
        })
    }

    /// Points per chunk (applies to chunks written after this call).
    pub fn set_chunk_points(&mut self, n: usize) {
        self.chunk_points = n.max(1);
    }

    fn record(
        &mut self,
        tag: u32,
        run: u32,
        n_points: u32,
        payload: &[u8],
    ) -> Result<(), StoreError> {
        let len = pad8(payload.len());
        let mut h = Vec::with_capacity(REC_HEADER);
        h.extend_from_slice(&tag.to_le_bytes());
        h.extend_from_slice(&run.to_le_bytes());
        h.extend_from_slice(&n_points.to_le_bytes());
        h.extend_from_slice(&0u32.to_le_bytes());
        h.extend_from_slice(&(len as u64).to_le_bytes());
        h.extend_from_slice(&0u64.to_le_bytes());
        self.out.write_all(&h)?;
        self.out.write_all(payload)?;
        self.out.write_all(&vec![0u8; len - payload.len()])?;
        Ok(())
    }

    /// Start a new `.step` run (call once before the first point, too).
    pub fn begin_run(&mut self, params: &[(String, f64)]) -> Result<(), StoreError> {
        self.write_chunk()?;
        let run = self.next_run;
        self.next_run += 1;
        self.run = Some(run);
        let json = serde_json::to_vec(params).map_err(|e| StoreError::Meta(e.to_string()))?;
        self.record(TAG_RUN, run, 0, &json)?;
        Ok(())
    }

    /// Append one real point (`values[0]` is the axis).
    pub fn push(&mut self, values: &[f64]) -> Result<(), StoreError> {
        if values.len() != self.n_vars {
            return Err(StoreError::Arity {
                expected: self.n_vars,
                got: values.len(),
            });
        }
        if self.run.is_none() {
            self.begin_run(&[])?;
        }
        if self.complex {
            for &v in values {
                self.pending.extend_from_slice(&[v, 0.0]);
            }
        } else {
            self.pending.extend_from_slice(values);
        }
        self.after_push()
    }

    /// Append one complex point.
    pub fn push_complex(&mut self, values: &[Complex64]) -> Result<(), StoreError> {
        if values.len() != self.n_vars {
            return Err(StoreError::Arity {
                expected: self.n_vars,
                got: values.len(),
            });
        }
        if self.run.is_none() {
            self.begin_run(&[])?;
        }
        for v in values {
            if self.complex {
                self.pending.extend_from_slice(&[v.re, v.im]);
            } else {
                self.pending.push(v.re);
            }
        }
        self.after_push()
    }

    fn after_push(&mut self) -> Result<(), StoreError> {
        self.pending_points += 1;
        if self.pending_points >= self.chunk_points {
            self.write_chunk()?;
        }
        Ok(())
    }

    fn write_chunk(&mut self) -> Result<(), StoreError> {
        if self.pending_points == 0 {
            return Ok(());
        }
        let run = self.run.ok_or(StoreError::NoRun)?;
        let n = self.pending_points;
        let stride = if self.complex { 2 } else { 1 };
        let width = self.n_vars * stride;
        let mut payload = std::mem::take(&mut self.payload);
        payload.clear();
        payload.reserve(16 * self.n_vars + 8 * stride * n * self.n_vars);
        let rows = &self.pending;
        // per variable (min, max) of the real part, then the columns
        for v in 0..self.n_vars {
            let (mn, mx) = rows[v * stride..]
                .iter()
                .step_by(width)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| {
                    (a.min(x), b.max(x))
                });
            payload.extend_from_slice(&mn.to_le_bytes());
            payload.extend_from_slice(&mx.to_le_bytes());
        }
        for v in 0..self.n_vars {
            for p in 0..n {
                let o = p * width + v * stride;
                for x in &rows[o..o + stride] {
                    payload.extend_from_slice(&x.to_le_bytes());
                }
            }
        }
        self.pending.clear();
        self.pending_points = 0;
        let r = self.record(TAG_CHUNK, run, n as u32, &payload);
        self.payload = payload;
        r
    }

    /// Write points `range` of whole columns as chunks (what pushing them one
    /// by one would write, without the per-point copies).
    fn write_columns(
        &mut self,
        cols: &[Vec<f64>],
        range: std::ops::Range<usize>,
    ) -> Result<(), StoreError> {
        self.write_chunk()?;
        let run = self.run.ok_or(StoreError::NoRun)?;
        let mut payload = std::mem::take(&mut self.payload);
        let mut p0 = range.start;
        while p0 < range.end {
            let p1 = (p0 + self.chunk_points).min(range.end);
            payload.clear();
            payload.reserve(16 * cols.len() + 8 * (p1 - p0) * cols.len());
            for c in cols {
                let (mn, mx) = c[p0..p1]
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| {
                        (a.min(x), b.max(x))
                    });
                payload.extend_from_slice(&mn.to_le_bytes());
                payload.extend_from_slice(&mx.to_le_bytes());
            }
            for c in cols {
                for x in &c[p0..p1] {
                    payload.extend_from_slice(&x.to_le_bytes());
                }
            }
            self.record(TAG_CHUNK, run, (p1 - p0) as u32, &payload)?;
            p0 = p1;
        }
        self.payload = payload;
        Ok(())
    }

    /// Write any pending points as a (short) chunk and flush to the OS, so readers see them.
    /// Digital change lists of the current run (after its points).
    pub fn write_digital(&mut self, traces: &[DigitalTrace]) -> Result<(), StoreError> {
        let run = self.run.ok_or(StoreError::NoRun)?;
        self.write_chunk()?;
        let json = serde_json::to_vec(traces).map_err(|e| StoreError::Meta(e.to_string()))?;
        self.record(TAG_DIGI, run, 0, &json)
    }

    pub fn flush(&mut self) -> Result<(), StoreError> {
        self.write_chunk()?;
        self.out.flush()?;
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), StoreError> {
        self.flush()
    }
}

/// Write a whole dataset to a store file.
pub fn write_dataset(path: impl AsRef<Path>, ds: &Dataset) -> Result<(), StoreError> {
    let complex = ds.is_complex();
    let mut w = StoreWriter::create(
        path,
        &ds.title,
        ds.analysis,
        &ds.variables,
        complex,
        &ds.meta,
    )?;
    for run in &ds.runs {
        w.begin_run(&run.params)?;
        let nv = ds.variables.len();
        match &run.columns {
            Columns::Real(c)
                if !complex && c.len() == nv && c.iter().all(|c| c.len() == run.len()) =>
            {
                w.write_columns(c, 0..run.len())?;
            }
            Columns::Real(c) => {
                let mut row = vec![0.0; nv];
                for p in 0..run.len() {
                    for (r, c) in row.iter_mut().zip(c) {
                        *r = c[p];
                    }
                    w.push(&row)?;
                }
            }
            Columns::Complex(c) => {
                let mut row = vec![Complex64::new(0.0, 0.0); nv];
                for p in 0..run.len() {
                    for (r, c) in row.iter_mut().zip(c) {
                        *r = c[p];
                    }
                    w.push_complex(&row)?;
                }
            }
        }
        if !run.digital.is_empty() {
            w.write_digital(&run.digital)?;
        }
    }
    w.finish()
}

#[derive(Debug, Clone)]
struct ChunkRef {
    /// byte offset of the payload
    offset: usize,
    n_points: usize,
    /// first point index of this chunk within its run
    start: usize,
}

#[derive(Debug, Clone)]
pub struct RunInfo {
    pub params: Vec<(String, f64)>,
    pub len: usize,
    chunks: Vec<ChunkRef>,
    /// Digital change lists (`DIGI` record), if any.
    pub digital: Vec<DigitalTrace>,
}

/// Reader over a (possibly still growing) store file.
pub struct StoreReader {
    path: PathBuf,
    map: Map,
    complex: bool,
    meta: StoreMeta,
    runs: Vec<RunInfo>,
    /// offset of the first unparsed record
    scan_pos: usize,
}

impl StoreReader {
    pub fn open(path: impl AsRef<Path>) -> Result<StoreReader, StoreError> {
        let path = path.as_ref().to_path_buf();
        let map = map_file(&path)?;
        if map.len() < FILE_HEADER || &map[..8] != MAGIC {
            return Err(StoreError::BadMagic);
        }
        let version = u32_at(&map, 8);
        if version != VERSION {
            return Err(StoreError::Version(version));
        }
        let complex = u32_at(&map, 12) & 1 == 1;
        let meta_len = u64_at(&map, 24) as usize;
        let meta_end = FILE_HEADER + meta_len;
        if map.len() < meta_end {
            return Err(StoreError::Meta("truncated".into()));
        }
        let meta: StoreMeta = serde_json::from_slice(&map[FILE_HEADER..meta_end])
            .map_err(|e| StoreError::Meta(e.to_string()))?;
        let mut r = StoreReader {
            path,
            map,
            complex,
            meta,
            runs: Vec::new(),
            scan_pos: FILE_HEADER + pad8(meta_len),
        };
        r.scan();
        Ok(r)
    }

    /// Re-map the file and index records appended since the last scan.
    /// Returns true if new data appeared.
    pub fn refresh(&mut self) -> Result<bool, StoreError> {
        let before = self.scan_pos;
        self.map = map_file(&self.path)?;
        self.scan();
        Ok(self.scan_pos != before)
    }

    fn scan(&mut self) {
        let len = self.map.len();
        let nv = self.meta.variables.len();
        let stride = if self.complex { 2 } else { 1 };
        while self.scan_pos + REC_HEADER <= len {
            let p = self.scan_pos;
            let tag = u32_at(&self.map, p);
            let n_points = u32_at(&self.map, p + 8) as usize;
            let plen = u64_at(&self.map, p + 16) as usize;
            let body = p + REC_HEADER;
            if body + plen > len {
                break; // record still being written
            }
            if tag == TAG_RUN {
                let raw = &self.map[body..body + plen];
                let end = raw.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
                let params: Vec<(String, f64)> =
                    serde_json::from_slice(&raw[..end]).unwrap_or_default();
                self.runs.push(RunInfo {
                    params,
                    len: 0,
                    chunks: Vec::new(),
                    digital: Vec::new(),
                });
            } else if tag == TAG_DIGI {
                let raw = &self.map[body..body + plen];
                let end = raw.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
                if let Some(run) = self.runs.last_mut() {
                    run.digital = serde_json::from_slice(&raw[..end]).unwrap_or_default();
                }
            } else if tag == TAG_CHUNK {
                if plen < 16 * nv + 8 * stride * n_points * nv {
                    break; // malformed
                }
                if self.runs.is_empty() {
                    self.runs.push(RunInfo {
                        params: vec![],
                        len: 0,
                        chunks: vec![],
                        digital: vec![],
                    });
                }
                let run = self.runs.last_mut().expect("run");
                run.chunks.push(ChunkRef {
                    offset: body,
                    n_points,
                    start: run.len,
                });
                run.len += n_points;
            } else {
                break; // unknown record: stop rather than misinterpret
            }
            self.scan_pos = body + plen;
        }
    }

    pub fn title(&self) -> &str {
        &self.meta.title
    }

    pub fn analysis(&self) -> AnalysisKind {
        self.meta.analysis
    }

    pub fn variables(&self) -> &[Variable] {
        &self.meta.variables
    }

    pub fn is_complex(&self) -> bool {
        self.complex
    }

    pub fn runs(&self) -> &[RunInfo] {
        &self.runs
    }

    fn col_offset(&self, c: &ChunkRef, var: usize) -> usize {
        let nv = self.meta.variables.len();
        let stride = if self.complex { 2 } else { 1 };
        c.offset + 16 * nv + 8 * stride * c.n_points * var
    }

    /// Points `[start, end)` of a variable (real part for complex data).
    pub fn read_range(&self, run: usize, var: usize, start: usize, end: usize) -> Vec<f64> {
        let stride = if self.complex { 2 } else { 1 };
        let mut out = Vec::with_capacity(end.saturating_sub(start));
        for c in &self.runs[run].chunks {
            let (cs, ce) = (c.start, c.start + c.n_points);
            if ce <= start || cs >= end {
                continue;
            }
            let base = self.col_offset(c, var);
            for i in start.max(cs)..end.min(ce) {
                out.push(f64_at(&self.map, base + 8 * stride * (i - cs)));
            }
        }
        out
    }

    pub fn read_column(&self, run: usize, var: usize) -> Vec<f64> {
        self.read_range(run, var, 0, self.runs[run].len)
    }

    pub fn read_column_complex(&self, run: usize, var: usize) -> Vec<Complex64> {
        let mut out = Vec::with_capacity(self.runs[run].len);
        for c in &self.runs[run].chunks {
            let base = self.col_offset(c, var);
            for i in 0..c.n_points {
                if self.complex {
                    out.push(Complex64::new(
                        f64_at(&self.map, base + 16 * i),
                        f64_at(&self.map, base + 16 * i + 8),
                    ));
                } else {
                    out.push(Complex64::new(f64_at(&self.map, base + 8 * i), 0.0));
                }
            }
        }
        out
    }

    /// Per-chunk `(first point, n_points, min, max)` of a variable: the coarse LOD level.
    pub fn chunk_summaries(&self, run: usize, var: usize) -> Vec<(usize, usize, f64, f64)> {
        self.runs[run]
            .chunks
            .iter()
            .map(|c| {
                let o = c.offset + 16 * var;
                (
                    c.start,
                    c.n_points,
                    f64_at(&self.map, o),
                    f64_at(&self.map, o + 8),
                )
            })
            .collect()
    }

    /// Min/max decimation of `var` against the run's axis (variable 0) over
    /// `[x0, x1]`, reading only the chunks that intersect the view and using
    /// chunk summaries where a chunk falls inside a single bucket.
    pub fn decimate(
        &self,
        run: usize,
        var: usize,
        x0: f64,
        x1: f64,
        buckets: usize,
    ) -> Vec<crate::decimate::Bucket> {
        let mut out = Vec::new();
        if buckets == 0 || x1 < x0 {
            return out;
        }
        let width = (x1 - x0) / buckets as f64;
        let axis_sum = self.chunk_summaries(run, 0);
        let var_sum = self.chunk_summaries(run, var);
        let bucket_of = |x: f64| (((x - x0) / width).floor().max(0.0) as usize).min(buckets - 1);
        let mut acc: Option<(usize, f64, f64)> = None;
        let mut push =
            |b: usize, mn: f64, mx: f64, out: &mut Vec<crate::decimate::Bucket>| match &mut acc {
                Some((cb, a, z)) if *cb == b => {
                    *a = a.min(mn);
                    *z = z.max(mx);
                }
                _ => {
                    if let Some((cb, a, z)) = acc.take() {
                        out.push((x0 + (cb as f64 + 0.5) * width, a, z));
                    }
                    acc = Some((b, mn, mx));
                }
            };
        for (k, &(start, n, xmin, xmax)) in axis_sum.iter().enumerate() {
            if xmax < x0 || xmin > x1 {
                continue;
            }
            if xmin >= x0 && xmax <= x1 && bucket_of(xmin) == bucket_of(xmax) {
                let (_, _, mn, mx) = var_sum[k];
                push(bucket_of(xmin), mn, mx, &mut out);
                continue;
            }
            let xs = self.read_range(run, 0, start, start + n);
            let ys = self.read_range(run, var, start, start + n);
            for (x, y) in xs.into_iter().zip(ys) {
                if x >= x0 && x <= x1 {
                    push(bucket_of(x), y, y, &mut out);
                }
            }
        }
        if let Some((cb, a, z)) = acc {
            out.push((x0 + (cb as f64 + 0.5) * width, a, z));
        }
        out
    }

    /// Load everything into a [`Dataset`].
    pub fn to_dataset(&self) -> Dataset {
        let nv = self.meta.variables.len();
        let runs = (0..self.runs.len())
            .map(|r| Run {
                params: self.runs[r].params.clone(),
                columns: if self.complex {
                    Columns::Complex((0..nv).map(|v| self.read_column_complex(r, v)).collect())
                } else {
                    Columns::Real((0..nv).map(|v| self.read_column(r, v)).collect())
                },
                digital: self.runs[r].digital.clone(),
            })
            .collect();
        Dataset {
            title: self.meta.title.clone(),
            analysis: self.meta.analysis,
            variables: self.meta.variables.clone(),
            runs,
            meta: self.meta.meta.clone(),
        }
    }
}

/// The store's bytes: memory-mapped, or read whole where there is no `mmap`
/// (the browser build, `wasm32-wasip1`).
#[cfg(not(target_family = "wasm"))]
type Map = memmap2::Mmap;
#[cfg(target_family = "wasm")]
type Map = Vec<u8>;

#[cfg(target_family = "wasm")]
fn map_file(path: &Path) -> Result<Map, StoreError> {
    Ok(std::fs::read(path)?)
}

#[cfg(not(target_family = "wasm"))]
fn map_file(path: &Path) -> Result<Map, StoreError> {
    let f = File::open(path)?;
    // SAFETY: the store is append-only. The writer never rewrites or truncates
    // bytes that are already on disk, and the reader only touches records that
    // were complete when it scanned, so the mapped bytes we read never change.
    // (If another process truncated the file, access could fault; that is the
    // standard caveat of memory-mapped files and outside our protocol.)
    let map = unsafe { memmap2::Mmap::map(&f)? };
    Ok(map)
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().expect("4 bytes"))
}
fn u64_at(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().expect("8 bytes"))
}
fn f64_at(b: &[u8], o: usize) -> f64 {
    f64::from_le_bytes(b[o..o + 8].try_into().expect("8 bytes"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::VarKind;

    fn vars() -> Vec<Variable> {
        vec![
            Variable {
                name: "time".into(),
                kind: VarKind::Time,
            },
            Variable {
                name: "V(out)".into(),
                kind: VarKind::Voltage,
            },
        ]
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-store-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d.join(name)
    }

    #[test]
    fn streaming_write_and_concurrent_read() {
        let path = tmp("stream.tsw");
        let mut w =
            StoreWriter::create(&path, "t", AnalysisKind::Transient, &vars(), false, &[]).unwrap();
        w.set_chunk_points(100);
        w.begin_run(&[("r".into(), 1.0)]).unwrap();
        for i in 0..250 {
            w.push(&[i as f64, (i as f64).sin()]).unwrap();
        }
        w.flush().unwrap(); // 100 + 100 + 50
        let mut r = StoreReader::open(&path).unwrap();
        assert_eq!(r.runs().len(), 1);
        assert_eq!(r.runs()[0].len, 250);
        assert_eq!(r.runs()[0].params, vec![("r".to_string(), 1.0)]);
        // keep writing; the reader catches up after refresh
        w.begin_run(&[("r".into(), 2.0)]).unwrap();
        for i in 0..30 {
            w.push(&[i as f64, -1.0]).unwrap();
        }
        w.flush().unwrap();
        assert!(r.refresh().unwrap());
        assert_eq!(r.runs().len(), 2);
        assert_eq!(r.read_column(1, 1), vec![-1.0; 30]);
        let col = r.read_column(0, 1);
        assert_eq!(col[123], (123f64).sin());
        assert_eq!(
            r.read_range(0, 0, 95, 105),
            (95..105).map(|i| i as f64).collect::<Vec<_>>()
        );
        w.finish().unwrap();
    }

    #[test]
    fn torn_tail_is_ignored() {
        let path = tmp("torn.tsw");
        let mut w =
            StoreWriter::create(&path, "t", AnalysisKind::Transient, &vars(), false, &[]).unwrap();
        w.set_chunk_points(10);
        for i in 0..25 {
            w.push(&[i as f64, 0.0]).unwrap();
        }
        w.finish().unwrap();
        let full = std::fs::read(&path).unwrap();
        std::fs::write(&path, &full[..full.len() - 12]).unwrap();
        let r = StoreReader::open(&path).unwrap();
        assert_eq!(r.runs()[0].len, 20);
    }

    #[test]
    fn dataset_roundtrip_and_decimation() {
        let n = 50_000;
        let t: Vec<f64> = (0..n).map(|i| i as f64 * 1e-6).collect();
        let mut y: Vec<f64> = t.iter().map(|t| (t * 1e4).sin()).collect();
        y[31_337] = 5.0;
        let ds = Dataset {
            title: "x".into(),
            analysis: AnalysisKind::Transient,
            variables: vars(),
            runs: vec![Run {
                params: vec![],
                columns: Columns::Real(vec![t.clone(), y.clone()]),
                digital: Vec::new(),
            }],
            meta: vec![("Offset".into(), "0".into())],
        };
        let path = tmp("ds.tsw");
        write_dataset(&path, &ds).unwrap();
        let r = StoreReader::open(&path).unwrap();
        assert_eq!(r.to_dataset(), ds);
        let d = r.decimate(0, 1, 0.0, t[n - 1], 200);
        assert!(d.len() <= 200);
        assert!(d.iter().any(|b| b.2 == 5.0));
        // agrees with in-memory decimation on bucket extremes
        let mem = crate::decimate::decimate(&t, &y, 0.0, t[n - 1], 200);
        let gmax = |v: &[crate::decimate::Bucket]| v.iter().map(|b| b.2).fold(f64::MIN, f64::max);
        assert_eq!(gmax(&d), gmax(&mem));
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn dataset_write_matches_point_by_point() {
        // write_dataset writes whole columns; it must produce the bytes of
        // pushing the points one by one (chunk boundaries, summaries)
        let n = 2 * DEFAULT_CHUNK_POINTS + 17;
        let t: Vec<f64> = (0..n).map(|i| i as f64 * 1e-6).collect();
        let y: Vec<f64> = t.iter().map(|t| (t * 3e3).cos()).collect();
        let runs: Vec<Run> = (0..2)
            .map(|k| Run {
                params: vec![("k".into(), k as f64)],
                columns: Columns::Real(vec![t.clone(), y.iter().map(|v| v * k as f64).collect()]),
                digital: vec![],
            })
            .collect();
        let ds = Dataset {
            title: "x".into(),
            analysis: AnalysisKind::Transient,
            variables: vars(),
            runs,
            meta: vec![],
        };
        let a = tmp("cols.tsw");
        write_dataset(&a, &ds).unwrap();
        let b = tmp("points.tsw");
        let mut w = StoreWriter::create(&b, "x", ds.analysis, &ds.variables, false, &[]).unwrap();
        for run in &ds.runs {
            w.begin_run(&run.params).unwrap();
            let Columns::Real(c) = &run.columns else {
                unreachable!()
            };
            for p in 0..run.len() {
                w.push(&[c[0][p], c[1][p]]).unwrap();
            }
        }
        w.finish().unwrap();
        assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    }

    #[test]
    fn complex_store() {
        let path = tmp("ac.tsw");
        let v = vec![
            Variable {
                name: "frequency".into(),
                kind: VarKind::Frequency,
            },
            Variable {
                name: "V(out)".into(),
                kind: VarKind::Voltage,
            },
        ];
        let col0: Vec<Complex64> = (1..=10).map(|f| Complex64::new(f as f64, 0.0)).collect();
        let col1: Vec<Complex64> = (1..=10).map(|f| Complex64::new(1.0, -(f as f64))).collect();
        let ds = Dataset {
            title: "ac".into(),
            analysis: AnalysisKind::Ac,
            variables: v,
            runs: vec![Run {
                params: vec![],
                columns: Columns::Complex(vec![col0, col1]),
                digital: Vec::new(),
            }],
            meta: vec![],
        };
        write_dataset(&path, &ds).unwrap();
        assert_eq!(StoreReader::open(&path).unwrap().to_dataset(), ds);
    }

    #[test]
    fn digital_change_lists_roundtrip() {
        use crate::dataset::{Logic, LogicWord};
        let path = tmp("dig.tsw");
        let run = |k: f64| Run {
            params: vec![("k".into(), k)],
            columns: Columns::Real(vec![vec![0.0, 1.0], vec![k, k]]),
            digital: vec![DigitalTrace {
                name: "D(q)".into(),
                width: 2,
                bits: vec!["D(q[1])".into(), "D(q[0])".into()],
                changes: vec![
                    (0.0, LogicWord::from_bits([Logic::Zero, Logic::X])),
                    (0.5 * k, LogicWord::from_bits([Logic::One, Logic::Z])),
                ],
            }],
        };
        let ds = Dataset {
            title: "d".into(),
            analysis: AnalysisKind::Transient,
            variables: vars(),
            runs: vec![run(1.0), run(2.0)],
            meta: vec![],
        };
        write_dataset(&path, &ds).unwrap();
        assert_eq!(StoreReader::open(&path).unwrap().to_dataset(), ds);
    }
}
