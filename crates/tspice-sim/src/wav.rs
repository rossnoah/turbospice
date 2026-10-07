//! Minimal RIFF/WAVE reader for `wavefile=` sources (re/docs/spec/
//! elements.md §20.10). Integer PCM (8/16/24/32 bit) and IEEE float
//! (32/64 bit), plain or WAVE_FORMAT_EXTENSIBLE. Full scale is ±1:
//! 8-bit samples are unsigned `(u-128)/127`, wider integers are divided
//! by 2^(bits-1) (oracle, answers.md "wavefile=").

/// One channel of a `.wav` file: (sample rate, samples).
pub fn read_channel(bytes: &[u8], chan: usize) -> Result<(f64, Vec<f64>), String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE file".into());
    }
    let u16le = |b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
    let u32le = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;
    let mut p = 12;
    while p + 8 <= bytes.len() {
        let id = &bytes[p..p + 4];
        let len = u32le(bytes, p + 4) as usize;
        let body = &bytes[p + 8..(p + 8 + len).min(bytes.len())];
        match id {
            b"fmt " if body.len() >= 16 => {
                let mut tag = u16le(body, 0);
                if tag == 0xFFFE && body.len() >= 26 {
                    tag = u16le(body, 24);
                }
                fmt = Some((tag, u16le(body, 2), u32le(body, 4), u16le(body, 14)));
            }
            b"data" => data = Some(body),
            _ => {}
        }
        p += 8 + len + (len & 1);
    }
    let (tag, nch, rate, bits) = fmt.ok_or("missing fmt chunk")?;
    let data = data.ok_or("missing data chunk")?;
    if nch == 0 || rate == 0 {
        return Err("bad fmt chunk".into());
    }
    if chan >= nch as usize {
        return Err(format!("channel {chan} not present ({nch} channels)"));
    }
    let bps = (bits as usize).div_ceil(8);
    let frame = bps * nch as usize;
    if bps == 0 || frame == 0 {
        return Err("bad sample size".into());
    }
    let n = data.len() / frame;
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let s = &data[k * frame + chan * bps..k * frame + (chan + 1) * bps];
        let v = match (tag, bps) {
            (1, 1) => (s[0] as f64 - 128.0) / 127.0,
            (1, 2) => i16::from_le_bytes([s[0], s[1]]) as f64 / 32768.0,
            (1, 3) => {
                let x = i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8;
                x as f64 / 8388608.0
            }
            (1, 4) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f64 / 2147483648.0,
            (3, 4) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f64,
            (3, 8) => f64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]),
            _ => {
                return Err(format!(
                    "unsupported sample format (tag {tag}, {bits} bits)"
                ));
            }
        };
        out.push(v);
    }
    Ok((rate as f64, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(nch: u16, bits: u16, rate: u32, data: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&nch.to_le_bytes());
        v.extend_from_slice(&rate.to_le_bytes());
        let ba = nch * bits / 8;
        v.extend_from_slice(&(rate * ba as u32).to_le_bytes());
        v.extend_from_slice(&ba.to_le_bytes());
        v.extend_from_slice(&bits.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&(data.len() as u32).to_le_bytes());
        v.extend_from_slice(data);
        v
    }

    #[test]
    fn scales_match_oracle() {
        let mut d = Vec::new();
        for x in [0i16, 16384, -32768] {
            d.extend_from_slice(&x.to_le_bytes());
        }
        let (r, s) = read_channel(&wav(1, 16, 1000, &d), 0).unwrap();
        assert_eq!(r, 1000.0);
        assert_eq!(s, vec![0.0, 0.5, -1.0]);
        let (_, s) = read_channel(&wav(2, 8, 2000, &[128, 255, 144, 225]), 1).unwrap();
        assert_eq!(s, vec![1.0, 97.0 / 127.0]);
        let d24 = [0u8, 0, 0x40, 0, 0, 0x80];
        let (_, s) = read_channel(&wav(1, 24, 1000, &d24), 0).unwrap();
        assert_eq!(s, vec![0.5, -1.0]);
        assert!(read_channel(&wav(1, 16, 1000, &d), 1).is_err());
    }
}
