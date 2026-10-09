//! On-demand access to big binary `.raw` files.
//!
//! [`LazyRaw::open`] maps the file and reads only the header and the axis
//! column (to find the `.step` runs); [`LazyRaw::column`] extracts one
//! variable when the viewer first plots it. A 500 MB transient file opens in
//! well under a second and each trace costs one strided pass over the map.
//!
//! ASCII files, operating-point data and files whose size doesn't match the
//! header are not handled here (`open` fails); read them with
//! [`crate::raw::read_raw_file`].

use crate::dataset::{AnalysisKind, VarKind, Variable};
use crate::raw::{RawError, RawHeader, analysis_of, header_meta, parse_log_steps, read_header};
use std::path::Path;

/// A memory-mapped binary `.raw` file.
pub struct LazyRaw {
    map: memmap2::Mmap,
    pub header: RawHeader,
    pub variables: Vec<Variable>,
    pub analysis: AnalysisKind,
    pub complex: bool,
    pub meta: Vec<(String, String)>,
    /// `(start, end)` point ranges of the `.step` runs.
    pub runs: Vec<(usize, usize)>,
    /// `.step` parameters per run (from the sibling `.log`, if any).
    pub params: Vec<Vec<(String, f64)>>,
    /// Byte width of each variable in a point record.
    widths: Vec<usize>,
    /// Byte offset of each variable inside a record.
    offs: Vec<usize>,
    /// Record size (bytes per point).
    rec: usize,
    npts: usize,
    /// Fast-access layout (column-major).
    fast: bool,
    /// The axis column (time fix-ups applied).
    axis: Vec<f64>,
}

#[derive(Debug, thiserror::Error)]
pub enum LazyError {
    #[error(transparent)]
    Raw(#[from] RawError),
    #[error("{0}")]
    Unsupported(&'static str),
}

impl LazyRaw {
    /// Map `path` and index it. `log` is the sibling `.log` text (for `.step` values).
    pub fn open(path: impl AsRef<Path>, log: Option<&str>) -> Result<LazyRaw, LazyError> {
        let f = std::fs::File::open(path).map_err(RawError::from)?;
        // SAFETY: the file is opened read-only and only read through the map;
        // a concurrent writer could change the bytes under us, which yields
        // wrong numbers but no undefined behaviour for plain-old-data reads
        // (the same contract as `store::StoreReader`).
        let map = unsafe { memmap2::Mmap::map(&f) }.map_err(RawError::from)?;
        let (header, variables, _warnings) = read_header(&map)?;
        if !header.binary {
            return Err(LazyError::Unsupported("ASCII .raw files are read whole"));
        }
        let analysis = analysis_of(&header, &variables)?;
        if matches!(
            analysis,
            AnalysisKind::Operating | AnalysisKind::TransferFunction
        ) {
            return Err(LazyError::Unsupported("operating-point data is read whole"));
        }
        let complex = header.has_flag("complex");
        let double = header.has_flag("double");
        let fast = header.has_flag("fastaccess");
        let nv = header.n_vars;
        let widths: Vec<usize> = (0..nv)
            .map(|v| {
                if complex {
                    16
                } else if double || v == 0 {
                    8
                } else {
                    4
                }
            })
            .collect();
        let rec: usize = widths.iter().sum();
        let body = map.len().saturating_sub(header.data_offset);
        if rec == 0 || rec * header.n_points > body {
            return Err(LazyError::Unsupported("data size doesn't match the header"));
        }
        let mut offs = Vec::with_capacity(nv);
        let mut o = 0;
        for &w in &widths {
            offs.push(o);
            o += w;
        }
        let meta = header_meta(&header, &variables);
        let mut me = LazyRaw {
            map,
            npts: header.n_points,
            header,
            variables,
            analysis,
            complex,
            meta,
            runs: Vec::new(),
            params: Vec::new(),
            widths,
            offs,
            rec,
            fast,
            axis: Vec::new(),
        };
        let mut axis = me.read_real(0);
        if me
            .variables
            .first()
            .is_some_and(|v| v.kind == VarKind::Time)
        {
            let off = me.header.offset;
            axis.iter_mut().for_each(|t| *t = t.abs() + off);
        }
        // runs restart at the first axis value
        let mut starts = vec![0usize];
        if me.header.has_flag("stepped") && !axis.is_empty() {
            let first = axis[0];
            for i in 1..axis.len() {
                if axis[i] == first && axis[i - 1] != first {
                    starts.push(i);
                }
            }
        }
        let mut ends: Vec<usize> = starts[1..].to_vec();
        ends.push(axis.len());
        me.runs = starts.into_iter().zip(ends).collect();
        let steps = log.map(parse_log_steps).unwrap_or_default();
        me.params = if steps.len() == me.runs.len() {
            steps
        } else {
            vec![Vec::new(); me.runs.len()]
        };
        me.axis = axis;
        Ok(me)
    }

    pub fn n_points(&self) -> usize {
        self.npts
    }

    /// The axis column over all runs.
    pub fn axis(&self) -> &[f64] {
        &self.axis
    }

    fn body(&self) -> &[u8] {
        &self.map[self.header.data_offset..]
    }

    fn read_at(&self, off: usize, w: usize) -> f64 {
        let b = self.body();
        if w == 8 {
            f64::from_le_bytes(b[off..off + 8].try_into().expect("8 bytes"))
        } else {
            f64::from(f32::from_le_bytes(
                b[off..off + 4].try_into().expect("4 bytes"),
            ))
        }
    }

    fn read_real(&self, var: usize) -> Vec<f64> {
        let w = self.widths[var];
        if self.fast {
            let base: usize = self.widths[..var].iter().map(|w| w * self.npts).sum();
            return (0..self.npts)
                .map(|p| self.read_at(base + p * w, w))
                .collect();
        }
        let o = self.offs[var];
        let b = self.body();
        let mut out = Vec::with_capacity(self.npts);
        if w == 4 {
            for p in 0..self.npts {
                let i = p * self.rec + o;
                out.push(f64::from(f32::from_le_bytes([
                    b[i],
                    b[i + 1],
                    b[i + 2],
                    b[i + 3],
                ])));
            }
        } else {
            for p in 0..self.npts {
                let i = p * self.rec + o;
                out.push(f64::from_le_bytes(b[i..i + 8].try_into().expect("8 bytes")));
            }
        }
        out
    }

    /// Variable `var` over all points (real part for complex data).
    /// Variable 0 is the axis.
    pub fn column(&self, var: usize) -> Vec<f64> {
        if var == 0 {
            return self.axis.clone();
        }
        if self.complex {
            return self.column_complex(var).0;
        }
        self.read_real(var)
    }

    /// Real and imaginary parts of variable `var` (complex files).
    pub fn column_complex(&self, var: usize) -> (Vec<f64>, Vec<f64>) {
        let mut re = Vec::with_capacity(self.npts);
        let mut im = Vec::with_capacity(self.npts);
        for p in 0..self.npts {
            let off = if self.fast {
                16 * (var * self.npts + p)
            } else {
                p * self.rec + self.offs[var]
            };
            re.push(self.read_at(off, 8));
            im.push(self.read_at(off + 8, 8));
        }
        (re, im)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::{Columns, Dataset, Run};
    use crate::raw::{RawWriteOptions, read_raw_file, write_raw};

    fn ds(stepped: bool) -> Dataset {
        let run = |k: f64| {
            let t: Vec<f64> = (0..50).map(|i| i as f64 * 1e-6).collect();
            let a: Vec<f64> = t.iter().map(|t| (t * 1e5 + k).sin()).collect();
            let b: Vec<f64> = t.iter().map(|t| t * 1e3 * k).collect();
            Run {
                params: vec![],
                columns: Columns::Real(vec![t, a, b]),
                digital: Vec::new(),
            }
        };
        Dataset {
            title: "lazy".into(),
            analysis: AnalysisKind::Transient,
            variables: vec![
                Variable {
                    name: "time".into(),
                    kind: VarKind::Time,
                },
                Variable {
                    name: "V(a)".into(),
                    kind: VarKind::Voltage,
                },
                Variable {
                    name: "I(R1)".into(),
                    kind: VarKind::DeviceCurrent,
                },
            ],
            runs: if stepped {
                vec![run(1.0), run(2.0), run(3.0)]
            } else {
                vec![run(1.0)]
            },
            meta: vec![],
        }
    }

    #[test]
    fn columns_match_the_full_reader() {
        for stepped in [false, true] {
            let p = std::env::temp_dir().join(format!("lazy-{}-{stepped}.raw", std::process::id()));
            std::fs::write(&p, write_raw(&ds(stepped), &RawWriteOptions::default())).unwrap();
            let full = read_raw_file(&p).unwrap().dataset;
            let lazy = LazyRaw::open(&p, None).unwrap();
            assert_eq!(lazy.runs.len(), full.runs.len());
            assert_eq!(lazy.variables, full.variables);
            for v in 0..3 {
                let col = lazy.column(v);
                let mut k = 0;
                for (ri, run) in full.runs.iter().enumerate() {
                    let (s, e) = lazy.runs[ri];
                    assert_eq!(e - s, run.len());
                    assert_eq!(&col[s..e], &run.columns.real(v)[..], "var {v} run {ri}");
                    k += run.len();
                }
                assert_eq!(k, lazy.n_points());
            }
            let _ = std::fs::remove_file(&p);
        }
    }
}
