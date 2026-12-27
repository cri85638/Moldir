//! Pictures with transparency: reading PNG files of any kind, and writing them.

use crate::codecs::inflate_zlib;

/// Pixels as red, green, blue and opacity, rows from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

/// Most pixels a picture may have.
const MOST: usize = 24_000_000;

/// Offsets and steps of the seven passes of an interlaced file: x, y, step in x, step in y.
const PASSES: [[usize; 4]; 7] = [[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]];

/// Read a PNG file: every colour type and depth, transparent colours and interlacing.
pub fn read_png(data: &[u8]) -> Result<Picture, String> {
    let Some(mut rest) = data.strip_prefix(b"\x89PNG\r\n\x1a\n") else {
        return Err("not a PNG picture".into());
    };
    let word = |b: &[u8]| b.iter().fold(0usize, |a, c| a << 8 | usize::from(*c));
    let (mut head, mut palette, mut clear, mut packed) = (None, Vec::new(), Vec::new(), Vec::new());
    while rest.len() >= 12 {
        let n = word(&rest[..4]);
        if n > rest.len() - 12 {
            return Err("the PNG picture ends too early".into());
        }
        let body = &rest[8..8 + n];
        match &rest[4..8] {
            b"IHDR" if n == 13 => head = Some((word(&body[..4]), word(&body[4..8]), body[8], body[9], body[12])),
            b"PLTE" => palette = body.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
            b"tRNS" => clear = body.to_vec(),
            b"IDAT" => packed.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        rest = &rest[12 + n..];
    }
    let Some((w, h, depth, kind, laced)) = head else { return Err("the PNG picture has no size".into()) };
    if w == 0 || h == 0 || w.checked_mul(h).is_none_or(|n| n > MOST) {
        return Err(format!("a picture of {w} x {h} pixels is not between 1 and {MOST} pixels"));
    }
    let channels = match (kind, depth) {
        (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) => 1,
        (2, 8 | 16) => 3,
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        _ => return Err(format!("a PNG picture of colour type {kind} with {depth} bits does not exist")),
    };
    if kind == 3 && palette.is_empty() {
        return Err("the PNG picture has no colours".into());
    }
    let bits = channels * usize::from(depth);
    let line = |w: usize| (w * bits).div_ceil(8);
    let passes: Vec<[usize; 4]> = if laced == 1 { PASSES.to_vec() } else { vec![[0, 0, 1, 1]] };
    let size = |p: &[usize; 4]| (w.saturating_sub(p[0]).div_ceil(p[2]), h.saturating_sub(p[1]).div_ceil(p[3]));
    let total: usize = passes.iter().map(size).filter(|s| s.0 > 0).map(|(w, h)| h * (1 + line(w))).sum();
    let raw = inflate_zlib(&packed, total).map_err(|e| format!("the PNG picture is damaged: {e}"))?;
    if raw.len() < total {
        return Err("the PNG picture ends too early".into());
    }
    let mut px = vec![[0; 4]; w * h];
    let step = bits.div_ceil(8);
    let mut at = 0;
    for p in &passes {
        let (pw, ph) = size(p);
        if pw == 0 {
            continue;
        }
        let long = line(pw);
        let mut above = vec![0u8; long];
        for y in 0..ph {
            let filter = raw[at];
            let mut row = raw[at + 1..at + 1 + long].to_vec();
            at += 1 + long;
            for i in 0..long {
                let (a, b) = (if i >= step { row[i - step] } else { 0 }, above[i]);
                let c = if i >= step { above[i - step] } else { 0 };
                let guess = match filter {
                    0 => 0,
                    1 => a,
                    2 => b,
                    3 => ((u16::from(a) + u16::from(b)) / 2) as u8,
                    4 => {
                        let (ia, ib, ic) = (i16::from(a), i16::from(b), i16::from(c));
                        let (pa, pb, pc) = ((ib - ic).abs(), (ia - ic).abs(), (ia + ib - 2 * ic).abs());
                        if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c }
                    }
                    f => return Err(format!("the PNG picture is damaged: filter {f}")),
                };
                row[i] = row[i].wrapping_add(guess);
            }
            for x in 0..pw {
                // One channel of a pixel, whole and brought to eight bits.
                let whole = |k: usize| match depth {
                    16 => usize::from(row[2 * (x * channels + k)]) << 8 | usize::from(row[2 * (x * channels + k) + 1]),
                    8 => usize::from(row[x * channels + k]),
                    d => { let d = usize::from(d); usize::from(row[x * d / 8]) >> (8 - d - x * d % 8) & ((1 << d) - 1) }
                };
                let byte = |k: usize| match depth { 16 => (whole(k) >> 8) as u8, 8 => whole(k) as u8, d => (whole(k) * 255 / ((1 << d) - 1)) as u8 };
                // A colour that stands for nothing at all.
                let gone = |n: usize| clear.len() >= 2 * n && (0..n).all(|k| word(&clear[2 * k..2 * k + 2]) == whole(k));
                let c = match kind {
                    0 => [byte(0), byte(0), byte(0), if gone(1) { 0 } else { 255 }],
                    2 => [byte(0), byte(1), byte(2), if gone(3) { 0 } else { 255 }],
                    3 => { let i = whole(0); let c = palette.get(i).copied().unwrap_or([0; 3]); [c[0], c[1], c[2], clear.get(i).copied().unwrap_or(255)] }
                    4 => [byte(0), byte(0), byte(0), byte(1)],
                    _ => [byte(0), byte(1), byte(2), byte(3)],
                };
                px[(p[1] + y * p[3]) * w + p[0] + x * p[2]] = c;
            }
            above = row;
        }
    }
    Ok(Picture { w, h, px })
}

/// Write pixels with opacity as a PNG file.
#[must_use]
pub fn write_png(p: &Picture) -> Vec<u8> {
    crate::render::png_from_rgba(p.w, p.h, &p.px)
}

/// Bytes written as text, as in `data:image/png;base64,...`; the part before the comma is optional.
pub fn from_base64(text: &str) -> Result<Vec<u8>, String> {
    let body = text.rsplit_once(',').map_or(text, |t| t.1);
    let (mut out, mut bits, mut n) = (Vec::with_capacity(body.len() * 3 / 4), 0u32, 0);
    for c in body.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return Err("the picture is not written in base64".into()),
        };
        (bits, n) = (bits << 6 | u32::from(v), n + 6);
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_again() {
        let px = (0..35).map(|i| [(i * 7) as u8, (i * 31) as u8, 200, (i * 53 % 255) as u8 + 1]).collect();
        let p = Picture { w: 7, h: 5, px };
        assert_eq!(read_png(&write_png(&p)).unwrap(), p);
        let rgb = crate::render::png_from_rgb(2, 1, vec![10, 20, 30, 40, 50, 60]);
        assert_eq!(read_png(&rgb).unwrap().px, [[10, 20, 30, 255], [40, 50, 60, 255]]);
    }

    /// Written by another program (Pillow): a palette with a clear colour, grey of one bit, and an
    /// interlaced one.
    #[test]
    fn other_kinds_of_files_are_read() {
        let p = read_png(&from_base64(PALETTE).unwrap()).unwrap();
        assert_eq!((p.w, p.h, &p.px[..]), (3, 1, &[[255, 0, 0, 255], [0, 255, 0, 0], [0, 0, 255, 255]][..]));
        let p = read_png(&from_base64(ONE_BIT).unwrap()).unwrap();
        assert_eq!((p.w, p.h), (9, 2));
        assert!((0..18).all(|i| p.px[i] == if i % 2 == 0 { [255; 4] } else { [0, 0, 0, 255] }));
        let p = read_png(&from_base64(LACED).unwrap()).unwrap();
        assert_eq!((p.w, p.h), (5, 5));
        assert!((0..25).all(|i| p.px[i] == [(i % 5 * 50) as u8, (i / 5 * 50) as u8, 7, 255]), "{:?}", p.px);
    }

    #[test]
    fn damaged_files_are_refused() {
        let good = write_png(&Picture { w: 9, h: 9, px: vec![[1, 2, 3, 4]; 81] });
        assert!(read_png(b"GIF89a").is_err() && read_png(&good[..30]).is_err() && read_png(&good[..good.len() - 40]).is_err());
        let mut huge = good.clone();
        huge[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
        assert!(read_png(&huge).unwrap_err().contains("65536 x 65536"));
        for i in 8..good.len() {
            let mut b = good.clone();
            b[i] ^= 0x55;
            let _ = read_png(&b);
        }
        assert!(from_base64("data:image/png;base64,@@").is_err());
    }

    const PALETTE: &str = "iVBORw0KGgoAAAANSUhEUgAAAAMAAAABAgMAAABmjvwnAAAACVBMVEX/AAAA/wAAAP8tSs2KAAAAAnRSTlP/AOW3MEoAAAAKSURBVHicY5AAAAAaABktiPQ2AAAAAElFTkSuQmCC";
    const ONE_BIT: &str = "iVBORw0KGgoAAAANSUhEUgAAAAkAAAACAQAAAACiLct+AAAADklEQVR4nGNcdY0hlAEAB2AB10NwqrYAAAAASUVORK5CYII=";
    const LACED: &str = "iVBORw0KGgoAAAANSUhEUgAAAAUAAAAFCAIAAAF1CoEkAAAAOElEQVR4nBWJMREAMBDC2OIHTWhCE7L6HbgQkIR20dhQruaokLAgi97o0G+j/zY2MTXzeXFJaVl5GsIUOAgidQcAAAAASUVORK5CYII=";
}
