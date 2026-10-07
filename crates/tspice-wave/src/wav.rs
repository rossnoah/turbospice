//! `.wav` files: LTspice's `.wave` output (PCM from transient results) and
//! reading `.wav` files back (for comparisons and `wavefile=` sources).
//!
//! Behaviour (oracle runs, see `re/docs/spec/answers.md`, ".wave"):
//! * Samples are taken every `1/rate` seconds starting at Tstart. The sample
//!   time is accumulated (`t += 1/rate`) and a sample is written while
//!   `Tstart + t <= Tstop`, so round-off decides whether Tstop itself is
//!   sampled (`.tran 1m`, 10 kHz gives 10 samples, not 11).
//! * Values are linearly interpolated between the computed time points.
//! * Full scale is -1..+1 (volts or amps); values beyond are clipped.
//! * Quantization depends on the container size (`ceil(bits/8)` bytes):
//!   1 byte: unsigned `128 + round(127 v)`; 2 bytes: `round(32767 v)`;
//!   3 bytes: the 4-byte value shifted right by 8; 4 bytes:
//!   `round((2^31-1) v)`. Bits below the requested depth are cleared.
//! * Header: plain 16-byte `fmt ` chunk (PCM, format 1), no pad byte after
//!   an odd-sized `data` chunk.

use std::io::Write;
use std::path::Path;

use crate::dataset::{Dataset, Run};
use crate::meas::expr::{self, EvalEnv, Value};
use num_complex::Complex64;

/// Sample times: Tstart, Tstart + dt, ... while `Tstart + t <= Tstop`, with
/// `t` accumulated in steps of `1/rate`.
pub fn sample_times(tstart: f64, tstop: f64, rate: f64) -> Vec<f64> {
    let mut out = Vec::new();
    if rate.is_nan() || rate <= 0.0 || tstop.is_nan() || tstart.is_nan() || tstop < tstart {
        return out;
    }
    let dt = 1.0 / rate;
    let mut t = 0.0f64;
    while tstart + t <= tstop {
        out.push(tstart + t);
        t += dt;
        if out.len() > 1 << 31 {
            break;
        }
    }
    out
}

/// Bytes per sample for a bit depth (1..=32).
pub fn container_bytes(bits: u32) -> usize {
    bits.clamp(1, 32).div_ceil(8) as usize
}

/// One quantized sample as little-endian bytes (`container_bytes(bits)` long).
pub fn quantize(v: f64, bits: u32) -> Vec<u8> {
    let bits = bits.clamp(1, 32);
    let v = if v.is_nan() { 0.0 } else { v.clamp(-1.0, 1.0) };
    let nb = container_bytes(bits);
    let drop = nb as u32 * 8 - bits;
    let mask = |x: i64| -> i64 { (x >> drop) << drop };
    match nb {
        1 => {
            let u = mask(128 + (127.0 * v).round() as i64);
            vec![u as u8]
        }
        2 => {
            let s = mask((32767.0 * v).round() as i64) as i16;
            s.to_le_bytes().to_vec()
        }
        3 => {
            let s32 = (2147483647.0 * v).round() as i64;
            let s = mask(s32 >> 8) as i32;
            s.to_le_bytes()[..3].to_vec()
        }
        _ => {
            let s = mask((2147483647.0 * v).round() as i64) as i32;
            s.to_le_bytes().to_vec()
        }
    }
}

/// Encode a PCM `.wav` file. `channels[c][k]` is sample `k` of channel `c`.
pub fn encode(bits: u32, rate: u32, channels: &[Vec<f64>]) -> Vec<u8> {
    let bits = bits.clamp(1, 32);
    let nb = container_bytes(bits);
    let nch = channels.len().max(1);
    let frames = channels.iter().map(|c| c.len()).min().unwrap_or(0);
    let align = nb * nch;
    let data_len = frames * align;
    let mut out = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(nch as u16).to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate.wrapping_mul(align as u32)).to_le_bytes());
    out.extend_from_slice(&(align as u16).to_le_bytes());
    out.extend_from_slice(&(bits as u16).to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for k in 0..frames {
        for c in channels {
            out.extend_from_slice(&quantize(c[k], bits));
        }
    }
    out
}

/// Write a PCM `.wav` file.
pub fn write_wav(
    path: impl AsRef<Path>,
    bits: u32,
    rate: u32,
    channels: &[Vec<f64>],
) -> std::io::Result<()> {
    let mut f = std::fs::File::create(path)?;
    f.write_all(&encode(bits, rate, channels))
}

/// A decoded `.wav` file.
#[derive(Debug, Clone, PartialEq)]
pub struct Wav {
    pub rate: u32,
    pub bits: u32,
    /// Raw integer samples per channel (unsigned for 1-byte containers).
    pub raw: Vec<Vec<i64>>,
    /// Samples scaled to -1..+1 per channel.
    pub channels: Vec<Vec<f64>>,
}

/// Decode a PCM `.wav` file.
pub fn decode(bytes: &[u8]) -> Result<Wav, String> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE file".into());
    }
    let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
    let u32_at =
        |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let mut i = 12;
    let mut fmt = None;
    let mut data: Option<&[u8]> = None;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let n = u32_at(i + 4) as usize;
        let body = &bytes[i + 8..(i + 8 + n).min(bytes.len())];
        if id == b"fmt " && body.len() >= 16 {
            fmt = Some((
                u16_at(i + 8),
                u16_at(i + 10),
                u32_at(i + 12),
                u16_at(i + 20),
                u16_at(i + 22),
            ));
        } else if id == b"data" {
            data = Some(body);
        }
        i += 8 + n + (n & 1);
    }
    let (tag, nch, rate, align, bits) = fmt.ok_or("missing fmt chunk")?;
    let data = data.ok_or("missing data chunk")?;
    if tag != 1 && tag != 0xFFFE {
        return Err(format!("unsupported wav format tag {tag}"));
    }
    let nch = nch.max(1) as usize;
    let nb = (align as usize / nch).max(1);
    let mut raw = vec![Vec::new(); nch];
    for (k, frame) in data.chunks_exact(nb * nch).enumerate() {
        let _ = k;
        for c in 0..nch {
            let b = &frame[c * nb..(c + 1) * nb];
            let v = if nb == 1 {
                b[0] as i64
            } else {
                let mut x: i64 = 0;
                for (j, byte) in b.iter().enumerate() {
                    x |= (*byte as i64) << (8 * j);
                }
                let sh = 64 - 8 * nb as u32;
                (x << sh) >> sh
            };
            raw[c].push(v);
        }
    }
    let scale = |v: i64| -> f64 {
        match nb {
            1 => (v as f64 - 128.0) / 127.0,
            2 => v as f64 / 32767.0,
            3 => v as f64 / 8388607.0,
            _ => v as f64 / 2147483647.0,
        }
    };
    let channels = raw
        .iter()
        .map(|c| c.iter().map(|&v| scale(v)).collect())
        .collect();
    Ok(Wav {
        rate,
        bits: bits as u32,
        raw,
        channels,
    })
}

/// Read a PCM `.wav` file.
pub fn read_wav(path: impl AsRef<Path>) -> Result<Wav, String> {
    let bytes = std::fs::read(path.as_ref()).map_err(|e| e.to_string())?;
    decode(&bytes)
}

/// Linear interpolation of `y(x)` at `xq` (`x` ascending; clamped at the ends).
fn interp(x: &[f64], y: &[f64], xq: f64) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    let i = x.partition_point(|&v| v <= xq);
    if i == 0 {
        return y[0];
    }
    if i >= x.len() {
        return y[x.len() - 1];
    }
    let (x0, x1) = (x[i - 1], x[i]);
    if x1 == x0 {
        return y[i];
    }
    y[i - 1] + (xq - x0) / (x1 - x0) * (y[i] - y[i - 1])
}

struct RunEnv<'a> {
    ds: &'a Dataset,
    run: &'a Run,
    axis: Vec<f64>,
}

impl EvalEnv for RunEnv<'_> {
    fn axis(&self) -> &[f64] {
        &self.axis
    }
    fn complex(&self) -> bool {
        false
    }
    fn trace(&self, name: &str) -> Option<Vec<Complex64>> {
        let i = self.ds.var_index(name)?;
        Some(self.run.columns.complex(i))
    }
    fn scalar(&self, name: &str) -> Option<Complex64> {
        self.run
            .params
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| Complex64::new(*v, 0.0))
    }
}

/// Values of a trace (`V(out)`, `I(R1)`, `V(a,b)`, or an expression of
/// saved traces) over one run.
pub fn trace_values(ds: &Dataset, run: usize, trace: &str) -> Result<Vec<f64>, String> {
    let r = ds.runs.get(run).ok_or("no such run")?;
    if let Some(i) = ds.var_index(trace) {
        return Ok(r.columns.real(i));
    }
    let e = expr::parse_expr(trace)?;
    let env = RunEnv {
        ds,
        run: r,
        axis: r.axis(),
    };
    let n = env.axis.len();
    Ok(match expr::eval(&e, &env)? {
        Value::Scalar(c) => vec![c.re; n],
        Value::Series(v) => v.into_iter().map(|c| c.re).collect(),
    })
}

/// Render `.wave` channels from one transient run: each trace sampled at
/// [`sample_times`] (`tstart`..`tstop`) by linear interpolation.
pub fn render(
    ds: &Dataset,
    run: usize,
    traces: &[String],
    tstart: f64,
    tstop: f64,
    rate: f64,
) -> Result<Vec<Vec<f64>>, String> {
    let r = ds.runs.get(run).ok_or("no such run")?;
    let t = r.axis();
    let ts = sample_times(tstart, tstop, rate);
    traces
        .iter()
        .map(|tr| {
            let y = trace_values(ds, run, tr).map_err(|e| format!("{tr}: {e}"))?;
            Ok(ts.iter().map(|&q| interp(&t, &y, q)).collect())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_count_follows_accumulated_time() {
        // oracle: .tran 1m with 10 kHz -> 10 samples; 7 kHz -> 7; Tstart=.5m -> 6
        assert_eq!(sample_times(0.0, 1e-3, 10e3).len(), 10);
        assert_eq!(sample_times(0.0, 1e-3, 7e3).len(), 7);
        assert_eq!(sample_times(0.5e-3, 1e-3, 10e3).len(), 6);
        assert_eq!(sample_times(0.0, 1e-3, 20e3).len(), 20);
        assert_eq!(sample_times(0.0, 2e-3, 10e3).len(), 20);
    }

    #[test]
    fn quantization_matches_oracle() {
        let i = |b: Vec<u8>| -> i64 {
            let mut x = 0i64;
            for (j, v) in b.iter().enumerate() {
                x |= (*v as i64) << (8 * j);
            }
            x
        };
        // 16 bit: round(32767 v), clipped
        assert_eq!(quantize(-0.9, 16), (-29490i16).to_le_bytes().to_vec());
        assert_eq!(quantize(-1.2, 16), (-32767i16).to_le_bytes().to_vec());
        assert_eq!(quantize(-0.945, 16), (-30965i16).to_le_bytes().to_vec());
        // 12 bit: low nibble cleared
        assert_eq!(quantize(0.9, 12), 0x7330i16.to_le_bytes().to_vec());
        // 8 bit unsigned, 4 and 1 bit masks
        assert_eq!(quantize(-0.945, 8), vec![8]);
        assert_eq!(quantize(-0.642857, 8), vec![46]);
        assert_eq!(quantize(-0.735, 4), vec![0x20]);
        assert_eq!(quantize(-0.84, 4), vec![0x10]);
        assert_eq!(quantize(-0.105, 1), vec![0]);
        assert_eq!(quantize(0.0, 1), vec![0x80]);
        // 32 bit and 24 bit (= 32 bit >> 8)
        assert_eq!(quantize(-1.0, 32), (-2147483647i32).to_le_bytes().to_vec());
        assert_eq!(i(quantize(0.9, 24)), 0x733333);
        assert_eq!(i(quantize(-1.05, 24)), 0x800000);
        assert_eq!(i(quantize(-0.945, 24)), 0x870a3d);
        assert_eq!(i(quantize(-0.945, 20)), 0x870a30);
    }

    #[test]
    fn encode_decode_roundtrip() {
        let ch = vec![vec![0.0, 0.5, -0.5, 1.0], vec![0.25, -0.25, 0.75, -1.0]];
        for bits in [8, 16, 24, 32] {
            let bytes = encode(bits, 8000, &ch);
            assert_eq!(bytes.len(), 44 + 4 * 2 * container_bytes(bits));
            let w = decode(&bytes).unwrap();
            assert_eq!((w.rate, w.bits, w.channels.len()), (8000, bits, 2));
            for (got, want) in w.channels.iter().zip(&ch) {
                for (a, b) in got.iter().zip(want) {
                    assert!((a - b).abs() < 0.01);
                }
            }
        }
        // odd data size: no pad byte
        assert_eq!(encode(8, 7000, &[vec![0.0; 7]]).len(), 51);
    }
}
