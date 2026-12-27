//! Maps that go with the colours of a garment: how high every place of it stands (its bump and
//! displacement map), the way it leans because of that (its normal map), and how much light its
//! furrows keep out (its occlusion map). All of them come from one picture of heights, which is
//! painted by the same hand as the colours.

use crate::mesh::{Far, Mesh};
use crate::paint::Image;

/// Metres between black and white in a picture of heights.
pub const DEEP: f64 = 0.0050;

/// Heights and what they keep dark, as a garment has them.
#[derive(Debug, Clone)]
pub struct Maps {
    /// Grey is the surface itself, white stands [`DEEP`] / 2 above it and black as much below.
    pub height: Image,
    /// White where nothing stands before the light.
    pub occlusion: Image,
}

/// Mean over a square of `r` to each side.
fn soft(z: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut now = z.to_vec();
    for (many, step, lines, jump) in [(w, 1, h, w), (h, w, w, 1)] {
        let old = now.clone();
        for l in 0..lines {
            let at = |k: i64| old[l * jump + k.clamp(0, many as i64 - 1) as usize * step];
            let r = r as i64;
            let mut sum: f32 = (-r..=r).map(at).sum();
            for k in 0..many as i64 {
                now[l * jump + k as usize * step] = sum / (2 * r + 1) as f32;
                sum += at(k + r + 1) - at(k - r);
            }
        }
    }
    now
}

impl Maps {
    /// From a picture that was painted while [`crate::paint::raising`].
    pub fn of(clay: &Image) -> Self {
        let (w, h) = (clay.w, clay.h);
        // Patches of another cloth stand only a thread's breadth above it, however light they are.
        let z: Vec<f32> = clay
            .pixels()
            .iter()
            .map(|p| {
                let d = f32::from(p[0]) / 255.0 - 0.5;
                if d > 0.14 { 0.14 + 0.12 * (d - 0.14) } else if d < -0.24 { -0.24 + 0.15 * (d + 0.24) } else { d }
            })
            .collect();
        let grey = |v: f32| { let b = (v.clamp(0.0, 1.0) * 255.0).round() as u8; [b, b, b, 255] };
        let height = Image::from_rgba(w, h, z.iter().map(|z| grey(0.5 + z)).collect());
        // Where the cloth around lies higher light comes from fewer sides.
        let (near, far) = (soft(&z, w, h, 2), soft(&z, w, h, 6));
        let occlusion = Image::from_rgba(w, h, z.iter().zip(near.iter().zip(&far)).map(|(z, (a, b))| grey(1.0 - 3.2 * (a - z).max(0.0) - 2.2 * (b - z).max(0.0))).collect());
        Self { height, occlusion }
    }

    /// The way the surface leans, as files hold it: red to the right of the picture, green up, blue out
    /// of it. `size` is how many metres a whole picture is wide and high on the garment.
    pub fn normal(&self, size: [f64; 2], much: f64) -> Image {
        let (w, h) = (self.height.w, self.height.h);
        let z: Vec<f64> = self.height.pixels().iter().map(|p| f64::from(p[0]) / 255.0 * DEEP * much).collect();
        let step = [size[0] / w as f64, size[1] / h as f64].map(|s| 2.0 * s.max(1e-6));
        let at = |i: i64, j: i64| z[j.clamp(0, h as i64 - 1) as usize * w + i.rem_euclid(w as i64) as usize];
        let px = (0..w * h)
            .map(|k| {
                let (i, j) = ((k % w) as i64, (k / w) as i64);
                // Rows run down, the picture up.
                let (x, y) = ((at(i + 1, j) - at(i - 1, j)) / step[0], (at(i, j - 1) - at(i, j + 1)) / step[1]);
                let l = (1.0 + x * x + y * y).sqrt();
                let byte = |v: f64| ((0.5 + 0.5 * v) * 255.0).round().clamp(0.0, 255.0) as u8;
                [byte(-x / l), byte(-y / l), byte(1.0 / l), 255]
            })
            .collect();
        Image::from_rgba(w, h, px)
    }
}

/// How many metres of a mesh a whole picture covers, to the right and up: the mean over its faces.
pub fn spread(g: &Mesh) -> [f64; 2] {
    let (mut sum, mut all) = ([0.0; 2], 0.0);
    for t in g.triangles() {
        let p = t.map(|i| g.pos[i as usize]);
        let q = t.map(|i| g.uv[i as usize].map(f64::from));
        let (a, b) = (p[1] - p[0], p[2] - p[0]);
        let n = a.cross(b);
        let area = n.dot(n);
        if area < 1e-18 {
            continue;
        }
        let (x, y) = (b.cross(n) / area, n.cross(a) / area);
        let grow = |k: usize| (x * (q[1][k] - q[0][k]) + y * (q[2][k] - q[0][k])).len();
        let (u, v) = (grow(0), grow(1));
        if u < 1e-6 || v < 1e-6 {
            continue;
        }
        let much = area.sqrt();
        sum[0] += much * u.ln();
        sum[1] += much * v.ln();
        all += much;
    }
    if all == 0.0 { [1.0; 2] } else { sum.map(|s: f64| (-s / all).exp().far(0.0)) }
}
