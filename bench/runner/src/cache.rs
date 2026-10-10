//! Result cache: one metadata JSON plus one compact binary waveform file per
//! (engine, case, mode). A cached result is reused when its key (engine version, engine
//! binary stamp, translated netlist, wanted signals) is unchanged, so reruns are incremental.

use crate::engine::RunResult;
use crate::wave::{Signals, Wave};
use anyhow::{Context, Result, bail};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// FNV-1a 64-bit (stable across Rust versions, unlike `DefaultHasher`).
pub fn fnv64(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for p in parts {
        for &b in *p {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub struct Cache {
    pub dir: PathBuf,
    /// Read-only second cache consulted on a miss (`--ref-cache`), e.g. the main checkout's
    /// cache when running in a separate working copy. New results are written to `dir` only.
    pub fallback: Option<PathBuf>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Entry {
    key: String,
    result: RunResult,
}

impl Cache {
    fn paths(&self, engine: &str, case: &str, mode: &str) -> (PathBuf, PathBuf) {
        paths_in(&self.dir, engine, case, mode)
    }

    pub fn get(&self, engine: &str, case: &str, mode: &str, key: &str) -> Option<RunResult> {
        let (j, b) = self.paths(engine, case, mode);
        get_at(&j, &b, key).or_else(|| {
            let (j, b) = paths_in(self.fallback.as_ref()?, engine, case, mode);
            get_at(&j, &b, key)
        })
    }

    pub fn put(&self, case: &str, key: &str, r: &RunResult) -> Result<()> {
        let (j, b) = self.paths(&r.engine, case, &r.mode);
        std::fs::create_dir_all(j.parent().unwrap())?;
        write_signals(&b, &r.signals)?;
        let mut meta = r.clone();
        meta.signals = Signals::new();
        let e = Entry {
            key: key.into(),
            result: meta,
        };
        std::fs::write(&j, serde_json::to_string(&e)?)?;
        Ok(())
    }
}

fn paths_in(dir: &Path, engine: &str, case: &str, mode: &str) -> (PathBuf, PathBuf) {
    let d = dir.join(engine);
    (
        d.join(format!("{case}__{mode}.json")),
        d.join(format!("{case}__{mode}.bin")),
    )
}

fn get_at(j: &Path, b: &Path, key: &str) -> Option<RunResult> {
    let e: Entry = serde_json::from_str(&std::fs::read_to_string(j).ok()?).ok()?;
    if e.key != key {
        return None;
    }
    let mut r = e.result;
    r.signals = read_signals(b).ok()?;
    Some(r)
}

fn put_u64(w: &mut Vec<u8>, v: u64) {
    w.extend_from_slice(&v.to_le_bytes());
}

fn put_f64s(w: &mut Vec<u8>, v: &[f64]) {
    put_u64(w, v.len() as u64);
    for x in v {
        w.extend_from_slice(&x.to_le_bytes());
    }
}

pub fn write_signals(path: &Path, s: &Signals) -> Result<()> {
    let mut w = Vec::new();
    w.extend_from_slice(b"TSB1");
    put_u64(&mut w, s.len() as u64);
    let mut prev: Option<&Vec<Wave>> = None;
    for (name, runs) in s {
        put_u64(&mut w, name.len() as u64);
        w.extend_from_slice(name.as_bytes());
        put_u64(&mut w, runs.len() as u64);
        for (k, run) in runs.iter().enumerate() {
            let shared = prev.and_then(|p| p.get(k)).is_some_and(|p| p.x == run.x);
            w.push(shared as u8);
            if !shared {
                put_f64s(&mut w, &run.x);
            }
            put_f64s(&mut w, &run.re);
            put_f64s(&mut w, &run.im);
        }
        prev = Some(runs);
    }
    let mut f =
        std::fs::File::create(path).with_context(|| format!("writing {}", path.display()))?;
    f.write_all(&w)?;
    Ok(())
}

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}

impl Rd<'_> {
    fn u64(&mut self) -> Result<u64> {
        let s = self.b.get(self.p..self.p + 8).context("truncated cache")?;
        self.p += 8;
        Ok(u64::from_le_bytes(s.try_into()?))
    }
    fn u8(&mut self) -> Result<u8> {
        let v = *self.b.get(self.p).context("truncated cache")?;
        self.p += 1;
        Ok(v)
    }
    fn f64s(&mut self) -> Result<Vec<f64>> {
        let n = self.u64()? as usize;
        let s = self
            .b
            .get(self.p..self.p + 8 * n)
            .context("truncated cache")?;
        self.p += 8 * n;
        Ok(s.as_chunks::<8>()
            .0
            .iter()
            .map(|c| f64::from_le_bytes(*c))
            .collect())
    }
}

pub fn read_signals(path: &Path) -> Result<Signals> {
    let mut b = Vec::new();
    std::fs::File::open(path)?.read_to_end(&mut b)?;
    if b.get(..4) != Some(b"TSB1") {
        bail!("bad cache file {}", path.display());
    }
    let mut r = Rd { b: &b, p: 4 };
    let mut out = Signals::new();
    let n = r.u64()?;
    let mut prev: Option<String> = None;
    for _ in 0..n {
        let l = r.u64()? as usize;
        let name = String::from_utf8(r.b.get(r.p..r.p + l).context("truncated")?.to_vec())?;
        r.p += l;
        let nr = r.u64()?;
        let mut runs = Vec::new();
        for k in 0..nr as usize {
            let shared = r.u8()? == 1;
            let x = if shared {
                out.get(prev.as_ref().context("bad share")?)
                    .and_then(|p: &Vec<Wave>| p.get(k))
                    .context("bad share")?
                    .x
                    .clone()
            } else {
                r.f64s()?
            };
            let re = r.f64s()?;
            let im = r.f64s()?;
            runs.push(Wave { x, re, im });
        }
        out.insert(name.clone(), runs);
        prev = Some(name);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut s = Signals::new();
        let w = Wave {
            x: vec![0.0, 1.0],
            re: vec![2.0, 3.0],
            im: vec![],
        };
        s.insert("v(a)".into(), vec![w.clone()]);
        let mut w2 = w.clone();
        w2.im = vec![1.0, -1.0];
        s.insert("v(b)".into(), vec![w2]);
        let p = std::env::temp_dir().join(format!("tsb_cache_test_{}.bin", std::process::id()));
        write_signals(&p, &s).unwrap();
        let back = read_signals(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        assert_eq!(back["v(b)"][0].im, vec![1.0, -1.0]);
        assert_eq!(back["v(b)"][0].x, vec![0.0, 1.0]);
        assert_eq!(back["v(a)"][0].re, vec![2.0, 3.0]);
    }

    #[test]
    fn fnv_is_stable() {
        assert_eq!(fnv64(&[b"abc"]), fnv64(&[b"abc"]));
        assert_ne!(fnv64(&[b"ab", b"c"]), fnv64(&[b"a", b"bc"]));
    }
}
