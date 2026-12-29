//! What is worn at the beach beside the clothes: hats against the sun, a cap for swimming, glasses,
//! goggles and a mask; and on the body flowers, shells, bags and a towel.

use super::limbs::hit;
use super::{ball, bow, brim, cord, leaf, mid, petal, round, same, seat, shell, sphere, tower, turns, Bend, Bit, Head, Thing, Worn, HALF, MID, ROUND};
use crate::body::{pack, Figure, LIMB};
use crate::character::Character;
use crate::cloth::{printed, Weave};
use crate::mesh::{lookup, mix, ramp, smooth, v, Mesh};
use crate::model::Model;
use crate::paint::{edge, hash, hex, mix3, times, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

/// A picture that lets some of what is behind it through.
fn glass(f: impl Fn(f64, f64) -> (Rgb, f64)) -> Image {
    const N: usize = 128;
    Image::from_rgba(N, N, (0..N * N).map(|i| { let (c, a) = f(((i % N) as f64 + 0.5) / N as f64, 1.0 - ((i / N) as f64 + 0.5) / N as f64); let b = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8; [b(c[0]), b(c[1]), b(c[2]), b(a)] }).collect())
}

/// Plaited straw: rows that run round, and strands that cross them.
fn plaited(c: Rgb, u: f64, w: f64, rows: f64) -> Rgb {
    let ring = (w * rows).fract();
    let tick = ((u * 90.0 + 0.5 * (w * rows).floor()).fract() - 0.5).abs();
    mix3(mix3(c, times(c, 0.80), 0.8 * edge(0.42 - (ring - 0.5).abs(), 0.08)), times(c, 0.88), 0.7 * edge(tick - 0.10, 0.10))
}

/// Hats for the sun and the water.
pub(super) fn hat(e: &Worn, [c, trim]: [Rgb; 2]) -> Vec<Bit> {
    let (s, k) = seat(e.what).expect("a hat");
    let rim = |a: f64| ball(a, s.rim(a, k), k);
    let dome = |a: f64, t: f64, k: f64| { let low = s.rim(a, k); ball(a, mix(low, 0.5 * PI, t), k) };
    let base = v(0.0, s.y, MID[2]);
    let tall_path = |tall: f64| -> Vec<Vec3> { [0.0, 0.25, 0.5, 0.75, 1.0].iter().map(|t| base + v(0.0, tall * t, -0.02 * t)).collect() };
    let mut out: Vec<Bit> = Vec::new();
    match e.what {
        Thing::Sun | Thing::Panama => {
            let sun = e.what == Thing::Sun;
            let path = tall_path(if sun { 0.40 } else { 0.41 });
            let r = |t: f64| if sun { lookup(&[[0.0, 1.0], [0.45, 0.985], [0.72, 0.90], [0.90, 0.68], [1.0, 0.36]], t)[1] } else { lookup(&[[0.0, 1.0], [0.55, 0.965], [0.82, 0.90], [0.94, 0.80], [1.0, 0.55]], t)[1] };
            let mut rows = tower(&rim, &path, &r, 0.0, 0.97, 14, 0.0);
            rows.extend(tower(&rim, &path, &r, 0.985, 1.0, 2, 0.0));
            if !sun {
                // Pinched in front, with a furrow along the crown.
                let (low, high) = (path[0].y, path[4].y);
                for p in rows.iter_mut().flatten() {
                    let up = ramp(low + 0.45 * (high - low), high, p.y);
                    let front = ramp(MID[2] - 0.05, MID[2] + 0.42, p.z);
                    p.x *= 1.0 - 0.26 * up * front;
                    p.y -= 0.095 * up * (-(p.x / 0.11).powi(2)).exp() + 0.030 * up * (1.0 - front);
                }
            }
            out.push(("hat", shell(&rows, true, same), Image::paint(1024, 512, |u, w| plaited(c, u, w, 13.0))));
            let m = if sun { brim(&|a| rim(a), 0.70 * e.size, |a, t| t * t * (0.060 * (2.0 * a + 0.5).cos() + 0.030 * (5.0 * a + 1.0).sin() - 0.120)) } else { brim(&|a| rim(a), 0.285 * e.size, |a, t| t * t * (0.050 * a.sin().powi(2) - 0.050 * a.cos().max(0.0))) };
            out.push(("hat_brim", m, Image::paint(1024, 256, |u, w| { let p = plaited(c, u * 1.6, w, if sun { 13.0 } else { 6.0 }); mix3(p, times(c, 0.72), 0.8 * edge((w - 0.985).abs() - 0.010, 0.006)) })));
            out.push(("hat_band", shell(&tower(&rim, &path, &r, 0.015, if sun { 0.26 } else { 0.32 }, 4, 0.020), false, same), Image::flat(trim)));
            // A bow at the side, or a flat one.
            let at = tower(&rim, &path, &r, 0.14, 0.15, 1, 0.05)[0][if sun { ROUND as usize - 13 } else { ROUND as usize * 3 / 4 }];
            let z = v(at.x, 0.0, at.z - MID[2]).normalized();
            let x = Vec3::Y.cross(z);
            let size = if sun { 0.135 } else { 0.060 } * e.size;
            out.push(("hat_bow", bow(Vec3::ZERO, size).mapped(|p| at + x * p.x + Vec3::Y * p.y + z * p.z), Image::flat(trim)));
            if sun {
                // Its ends lie on the brim.
                let mut ends = Mesh::default();
                for side in [1.0, -1.0] {
                    let rows: Vec<Vec<Vec3>> = (0..=5).rev().map(|j| { let t = f64::from(j) / 5.0; [-1.0, 1.0].map(|q| at + x * (side * 0.09 * t + 0.022 * q * (0.6 + 0.5 * t)) + z * (0.010 + 0.26 * t) - Vec3::Y * (0.075 * ramp(0.0, 0.35, t) + 0.045 * t * t)).to_vec() }).collect();
                    let mut one = Mesh::grid(&rows, |j, i| [i as f32, j as f32 / 5.0]);
                    one.thicken(0.008);
                    ends.append(&one);
                }
                out.push(("hat_bow", ends, Image::flat(trim)));
            }
        }
        Thing::Bucket => {
            let path = tall_path(0.40);
            let r = |t: f64| lookup(&[[0.0, 1.0], [0.60, 0.900], [0.88, 0.835], [0.95, 0.80], [1.0, 0.62]], t)[1];
            let mut rows = tower(&rim, &path, &r, 0.0, 0.97, 12, 0.0);
            rows.extend(tower(&rim, &path, &r, 0.985, 1.0, 2, 0.0));
            let print = |u: f64, w: f64, high: f64| if c == trim { c } else { printed(Weave::Palms, [u * 0.70, w * high], c, trim) };
            let ink = times(c, 0.62);
            out.push(("hat", shell(&rows, true, same), Image::paint(1024, 512, |u, w| mix3(print(u, w, 0.115), ink, 0.7 * edge((w - 0.875).abs() - 0.006, 0.006)))));
            let m = brim(&|a| rim(a), 0.30 * e.size, |a, t| -t * (0.150 + 0.018 * (3.0 * a + 0.4).sin() * t));
            out.push(("hat_brim", m, Image::paint(1024, 128, |u, w| { let p = print(u + 0.03, w, 0.075); mix3(p, ink, 0.6 * edge(((w * 6.0).rem_euclid(1.0) - 0.5).abs() - 0.045, 0.05)) })));
        }
        Thing::Visor => {
            let rows: Vec<Vec<Vec3>> = [(0.02, -0.030), (0.0, 0.004), (0.10, 0.014), (0.20, 0.004), (0.18, -0.030)].iter().map(|(t, g)| turns().map(|a| dome(a, t * mix(0.62, 1.0, 0.5 + 0.5 * a.cos()), k + g)).collect()).collect();
            out.push(("hat", shell(&rows, false, same), Image::paint(256, 64, |_, w| mix3(c, times(c, 0.80), 0.6 * edge((w - 0.30).abs().min((w - 0.70).abs()) - 0.02, 0.02)))));
            let rows: Vec<Vec<Vec3>> = (0..=8).map(|j| {
                let t = 1.0 - f64::from(j) / 8.0;
                (0..=32).map(|i| {
                    let x = f64::from(i) / 16.0 - 1.0;
                    let p = dome(x * 1.42, 0.02, k - 0.008);
                    let long = 0.50 * e.size * (1.0 - x.abs().powf(2.6)).max(0.0).powf(0.60);
                    p + v(0.16 * x * t, -0.20 * long * t - 0.065 * x * x * t * t, long * t)
                }).collect()
            }).collect();
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 32.0, 1.0 - j as f32 / 8.0]);
            m.thicken(0.014);
            out.push(("hat_brim", m, Image::paint(256, 128, |_, w| mix3(trim, times(trim, 0.80), 0.7 * edge((w - 0.90).abs() - 0.012, 0.02)))));
        }
        Thing::SwimHood => {
            // Round the head and the neck, with the face left free: at every height it goes from one edge of
            // the opening round behind to the other. Width, front and back about the middle of the skull.
            const SHAPE: [[f64; 4]; 9] = [[-0.30, 0.285, 0.290, 0.330], [-0.20, 0.255, 0.290, 0.320], [-0.10, 0.262, 0.330, 0.318], [0.0, 0.305, 0.400, 0.335], [0.12, 0.385, 0.430, 0.400], [0.28, 0.486, 0.455, 0.478], [0.44, 0.492, 0.480, 0.500], [0.60, 0.446, 0.490, 0.494], [0.70, 0.436, 0.480, 0.484]];
            const LOW: f64 = -0.30;
            const TOP: f64 = 0.60 + 0.475 * 1.04;
            let (mid_y, half, wide) = (0.385, 0.400, 1.02);
            let at = |a: f64, y: f64| {
                let [_, w, f, b] = if y < 0.60 { lookup(&SHAPE, y) } else { let k = (1.0 - ((y - 0.60) / (TOP - 0.60)).powi(2)).max(0.0).sqrt(); [y, 0.446 * k, 0.490 * k, 0.494 * k] };
                let (s, c) = a.sin_cos();
                let z = if c > 0.0 { f } else { b };
                let r = 1.0 / ((s / w.max(1e-6)).powi(2) + (c / z.max(1e-6)).powi(2)).sqrt();
                v(r * s, y, MID[2] + r * c)
            };
            // The edge of the opening, by height.
            let edge_of = |y: f64| { let q = (y - mid_y) / half; if q.abs() >= 1.0 { 0.0 } else { wide * (1.0 - q.abs().powf(2.3)).powf(0.55) } };
            let mut ys: Vec<f64> = (0..=24).map(|i| mix(LOW, mid_y - half, f64::from(i) / 24.0).min(mid_y)).step_by(4).collect();
            // Close together where the edge turns.
            ys.extend((1..40).map(|i| mid_y - half * (PI * f64::from(i) / 40.0).cos()));
            ys.extend((0..=16).map(|i| { let t = f64::from(i) / 16.0; mix(mid_y + half, 0.0, 0.0).max(0.60 + (TOP - 0.60) * (mix(((mid_y + half - 0.60) / (TOP - 0.60)).asin(), 0.5 * PI, t)).sin()) }));
            let rows: Vec<Vec<Vec3>> = ys.iter().map(|y| { let e = edge_of(*y); (0..=56).map(|i| at(mix(e, 2.0 * PI - e, f64::from(i) / 56.0), *y)).collect() }).collect();
            let rows: Vec<Vec<Vec3>> = rows.into_iter().map(|mut r| { r.reverse(); r }).collect();
            let n = rows.len() - 1;
            let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 56.0, j as f32 / n as f32]);
            turn_out(&mut m, mid());
            m.thicken(0.014);
            out.push(("hat", m, Image::paint(512, 512, |u, _| mix3(c, times(c, 0.80), 0.7 * edge((u - 0.5).abs() * 2.6 - 0.006, 0.006)))));
            // Its hem, all round the opening.
            let ring: Vec<Vec3> = (0..=96).map(|i| { let t = 2.0 * PI * f64::from(i) / 96.0; let y = mid_y - 0.995 * half * t.cos(); let e = edge_of(y) * if t < PI { 1.0 } else { -1.0 }; let p = at(e, y); p + v(p.x, 0.0, p.z - MID[2]).normalized() * 0.004 }).collect();
            out.push(("hat_band", cord(&ring, |_| 0.0125), Image::flat(times(c, 0.86))));
        }
        Thing::SwimCap => {
            let mut rows: Vec<Vec<Vec3>> = vec![turns().map(|a| dome(a, 0.01, k - 0.030)).collect()];
            rows.extend((0..=14).map(|j| { let t = f64::from(j) / 14.0 * 0.975; turns().map(|a| dome(a, t, k + 0.004 * ramp(0.04, 0.0, t))).collect() }));
            let ink = times(c, 0.70);
            out.push(("hat", shell(&rows, true, |u, w| same(u, (w * 15.0 - 1.0).max(0.0) / 14.0)), Image::paint(512, 512, |u, w| {
                let p = mix3(c, trim, edge((w - 0.105).abs() - 0.022, 0.006));
                mix3(p, ink, 0.6 * edge(((u - 0.5).abs() - 0.24).abs() * (1.0 - w).max(0.1) - 0.0016, 0.003))
            })));
        }
        _ => {
            // A kerchief: tied behind, with two ends.
            let mut rows: Vec<Vec<Vec3>> = vec![turns().map(|a| dome(a, 0.03, k - 0.045)).collect()];
            rows.extend((0..=12).map(|j| { let t = f64::from(j) / 12.0 * 0.97; turns().map(|a| { let fold = 0.014 * (a * 9.0 + 6.0 * t).sin() * ramp(0.6, 2.6, a.abs()) * ramp(0.75, 0.2, t); dome(a, t, k + 0.018 * (PI * t).sin() + fold) }).collect() }));
            let dot = |u: f64, w: f64| printed(Weave::Bandana, [u * 0.62, w * 0.17], c, trim);
            out.push(("hat", shell(&rows, true, |u, w| same(u, (w * 13.0 - 1.0).max(0.0) / 12.0)), Image::paint(1024, 512, |u, w| mix3(dot(u, w), trim, edge((w - 0.045).abs() - 0.006, 0.004)))));
            let at = rim(PI) + v(0.0, 0.015, -0.035);
            let mut m = sphere(at, 0.050, 0.04);
            for (side, long) in [(1.0, 0.36), (-1.0, 0.30)] {
                let rows: Vec<Vec<Vec3>> = (0..=7).rev().map(|j| {
                    let t = f64::from(j) / 7.0;
                    let half = 0.115 * (PI * (0.10 + 0.86 * t)).sin().max(0.04);
                    (0..=2).map(|i| { let q = f64::from(i) - 1.0; at + v(side * (0.03 + 0.11 * t) + half * q, -long * t, -0.035 * (1.0 + (3.0 * t).sin()) + 0.02 * q * q) }).collect()
                }).collect();
                let mut one = Mesh::grid(&rows, |j, i| [i as f32 / 2.0, j as f32 / 7.0]);
                one.quads.iter_mut().for_each(|q| q.reverse());
                one.thicken(0.008);
                m.append(&one);
            }
            out.push(("hat_bow", m, Image::paint(256, 256, |u, w| printed(Weave::Bandana, [u * 0.055, w * 0.08], c, trim))));
        }
    }
    out
}

impl Character {
    /// Glasses against the sun, goggles for swimming and a mask with its tube, on the eyes or pushed up.
    pub(super) fn before_the_eyes(&self, e: &Worn, [c, trim]: [Rgb; 2], bend: &Bend, out: &dyn Fn(f64, f64) -> f64) -> Vec<Bit> {
        let f = &self.face;
        let h = Head::plain(f);
        let [at, _] = crate::head::eye(f.kin);
        let (ex, ey) = (at[0], at[1] - 0.004);
        let mut bits: Vec<Bit> = Vec::new();
        // The edge of a lens, once round: outwards along x.
        let line = |t: f64| -> [f64; 2] {
            let (sn, cs) = (t * 2.0 * PI).sin_cos();
            let soft = |x: f64, p: f64| x.signum() * x.abs().powf(p);
            match e.what {
                Thing::RoundShades => [0.112 * cs, 0.112 * sn],
                Thing::HeartShades => { let s = (t * 2.0 * PI + 0.5 * PI).sin(); let a = t * 2.0 * PI + 0.5 * PI; [0.122 * s.powi(3), 0.0088 * (13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) + 0.014] }
                Thing::CatShades => { let x = soft(cs, 0.80); [0.128 * x, 0.076 * soft(sn, 0.86) * mix(0.82, 1.0, 0.5 + 0.5 * x) + 0.040 * ramp(0.2, 1.0, x) * ramp(-0.3, 0.8, sn)] }
                _ => { let x = soft(cs, 0.66); [0.122 * x * mix(0.86, 1.0, 0.5 + 0.5 * sn), 0.086 * soft(sn, 0.66)] }
            }
        };
        let front = |x: f64| 0.140 - 1.15 * (x.abs() - 0.04).max(0.0).powi(2);
        match e.what {
            Thing::Goggles => {
                let (mut cups, mut glasses) = (Mesh::default(), Mesh::default());
                const N: usize = 40;
                for s in [1.0, -1.0] {
                    let edge_of = |t: f64, k: f64| { let (sn, cs) = (t * 2.0 * PI).sin_cos(); let soft = |x: f64| x.signum() * x.abs().powf(0.80); [s * (ex + 0.006 + 0.112 * k * soft(cs)), ey + 0.006 + 0.084 * k * soft(sn)] };
                    // From the skin round the eye outwards, over the rim and in to the lens.
                    let rows: Vec<Vec<Vec3>> = [(1.04, 0.004, true), (1.10, 0.030, true), (1.08, 0.052, true), (0.97, 0.060, true), (0.90, 0.052, true)].iter().map(|(k, off, _)| (0..=N).map(|i| { let q = edge_of(i as f64 / N as f64, *k); let p = h.on_face(q[0], q[1]); v(q[0], q[1], p.z.max(-0.03) * 0.75 + 0.022 + off) }).collect()).collect();
                    let rows: Vec<Vec<Vec3>> = if s > 0.0 { rows } else { rows.into_iter().map(|mut r: Vec<Vec3>| { r.reverse(); r }).collect() };
                    let mut m = Mesh::grid(&rows, |j, i| [i as f32 / N as f32, j as f32 / 4.0]);
                    turn_out(&mut m, v(s * ex, ey, -0.05));
                    cups.append(&m);
                    let lens: Vec<Vec<Vec3>> = (0..=5).map(|j| { let k = 0.92 * f64::from(j) / 5.0; (0..=N).map(|i| { let q = edge_of(i as f64 / N as f64, k); let p = h.on_face(edge_of(i as f64 / N as f64, 0.90)[0], q[1]); let deep = p.z.max(-0.03) * 0.75 + 0.022 + 0.052; let mid = h.on_face(s * ex, ey).z * 0.75 + 0.022 + 0.070; v(q[0], q[1], mix(mid, deep, (k / 0.92).powi(2))) }).collect() }).collect();
                    let mut m = Mesh::grid(&lens, |j, i| { let q = edge_of(i as f64 / N as f64, 0.92 * j as f64 / 5.0); [(0.5 + (q[0] - s * ex) / 0.26) as f32, (0.5 + (q[1] - ey) / 0.20) as f32] });
                    turn_out(&mut m, v(s * ex, ey, -0.10));
                    glasses.append(&m);
                }
                let bridge: Vec<Vec3> = (0..=8).map(|i| { let x = f64::from(i) / 4.0 - 1.0; { let q = x * (ex - 0.100); v(q, ey + 0.012 + 0.012 * (1.0 - x * x), h.on_face(ex - 0.100, ey).z * 0.75 + 0.022 + 0.056 + 0.012 * (1.0 - x * x)) } }).collect();
                cups.append(&cord(&bridge, |_| 0.0105));
                bits.push(("glasses", cups, Image::flat(c)));
                bits.push(("lenses", glasses, glass(|u, w| { let shine = edge(((w - 0.62) - 0.55 * (u - 0.5)).abs() - 0.05, 0.02); (mix3(trim, [1.0; 3], 0.75 * shine), mix(0.62, 0.85, shine)) })));
                bits.push(("eyepatch_band", self.strap(ey + 0.020, ex + 0.105, 0.030), Image::paint(256, 32, |_, w| mix3(c, times(c, 0.72), 0.8 * edge((w - 0.5).abs() - 0.05, 0.05)))));
            }
            Thing::Snorkel => {
                const N: usize = 72;
                // One window over both eyes, drawn in over the nose.
                let edge_of = |t: f64, k: f64| { let (sn, cs) = (t * 2.0 * PI).sin_cos(); let soft = |x: f64| x.signum() * x.abs().powf(0.62); let x = 0.330 * k * soft(cs); let low = 0.150 + 0.055 * (-(x / 0.085).powi(2)).exp(); [x, ey + 0.012 + if sn > 0.0 { 0.128 * k * soft(sn) } else { low * k * soft(sn) }] };
                let place = |q: [f64; 2], off: f64| { let p = h.on_face(q[0].clamp(-0.33, 0.33), q[1]); v(q[0], q[1], p.z.max(-0.16) * 0.60 + 0.045 + off) };
                let rows: Vec<Vec<Vec3>> = [(1.05, 0.0), (1.10, 0.045), (1.07, 0.090), (0.97, 0.100), (0.90, 0.088)].iter().map(|(k, off)| (0..=N).map(|i| place(edge_of(i as f64 / N as f64, *k), *off)).collect()).collect();
                let mut m = Mesh::grid(&rows, |j, i| [i as f32 / N as f32, j as f32 / 4.0]);
                turn_out(&mut m, v(0.0, ey, -0.15));
                bits.push(("glasses", m, Image::paint(64, 64, |_, w| mix3(c, times(c, 0.78), 0.8 * edge((w - 0.55).abs() - 0.03, 0.04)))));
                let window: Vec<Vec<Vec3>> = (0..=6).map(|j| { let k = 0.92 * f64::from(j) / 6.0; (0..=N).map(|i| { let q = edge_of(i as f64 / N as f64, k); let p = place(q, 0.0); v(q[0], q[1], mix(0.150 - 0.9 * q[0] * q[0], p.z + 0.086, 0.35)) }).collect() }).collect();
                let mut m = Mesh::grid(&window, |j, i| { let q = edge_of(i as f64 / N as f64, 0.92 * j as f64 / 6.0); [(0.5 + q[0] / 0.68) as f32, (0.5 + (q[1] - ey) / 0.40) as f32] });
                turn_out(&mut m, v(0.0, ey, -0.20));
                bits.push(("lenses", m, glass(|u, w| { let shine = edge(((w - 0.60) - 0.9 * (u - 0.36)).abs() - 0.045, 0.02).max(edge(((w - 0.60) - 0.9 * (u - 0.50)).abs() - 0.018, 0.02)); (mix3([0.80, 0.93, 0.99], [1.0; 3], shine), mix(0.24, 0.62, shine)) })));
                bits.push(("eyepatch_band", self.strap(ey + 0.020, 0.340, 0.034), Image::flat(times(c, 0.70))));
                // From beside the mouth past the cheek and up over the ear.
                let up = e.up;
                let path: Vec<Vec3> = if up { vec![v(0.445, 0.06, -0.12), v(0.470, 0.25, -0.17), v(0.480, 0.55, -0.21), v(0.475, 0.85, -0.27), v(0.455, 1.12, -0.34)] } else { vec![v(0.060, 0.128, 0.105), v(0.170, 0.070, 0.095), v(0.330, 0.085, 0.005), v(0.440, 0.210, -0.105), v(0.475, 0.45, -0.175), v(0.480, 0.72, -0.225), v(0.465, 1.00, -0.290), v(0.445, 1.20, -0.345)] };
                let n = path.len() - 1;
                let fine: Vec<Vec3> = (0..=40).map(|i| crate::mesh::spline3(&path, f64::from(i) / 40.0 * n as f64)).collect();
                bits.push(("headphones", round(&fine, Vec3::Z, 14, |_| [0.027; 2]), Image::flat(trim)));
                let tip = &fine[35..];
                bits.push(("hat_band", round(tip, Vec3::Z, 14, |_| [0.0325; 2]), Image::flat(hex(0xff7566))));
                if !up {
                    // What the mouth holds.
                    bits.push(("hat_brim", round(&[fine[0] + v(-0.055, 0.004, 0.0), fine[0] + v(-0.02, 0.002, 0.004), fine[0] + v(0.03, -0.010, 0.002)], Vec3::Y, 12, |t| [mix(0.034, 0.030, t), mix(0.050, 0.030, t)]), Image::flat(hex(0x2c2f3a))));
                }
            }
            _ => {
                let (mut frame, mut lenses) = (Mesh::default(), Mesh::default());
                const N: usize = 48;
                let at = |s: f64, t: f64, k: f64, off: f64| { let q = line(t); let x = s * (ex + 0.004 + q[0] * k); v(x, ey + q[1] * k, front(x) + off) };
                for s in [1.0, -1.0] {
                    let rim: Vec<Vec3> = (0..=N).map(|i| at(s, i as f64 / N as f64, 1.0, 0.0)).collect();
                    frame.append(&cord(&rim, |_| if e.what == Thing::RoundShades { 0.0050 } else { 0.0085 }));
                    let rows: Vec<Vec<Vec3>> = (0..=5).map(|j| (0..=N).map(|i| at(s, i as f64 / N as f64, f64::from(j) / 5.0, 0.012 * (1.0 - (f64::from(j) / 5.0).powi(2)))).collect()).collect();
                    let mut m = Mesh::grid(&rows, |j, i| { let q = line(i as f64 / N as f64); let k = j as f64 / 5.0; [(0.5 + s * q[0] * k / 0.27) as f32, (0.5 + q[1] * k / 0.24) as f32] });
                    turn_out(&mut m, v(s * ex, ey, -0.20));
                    lenses.append(&m);
                    let far = (0..N).map(|i| line(i as f64 / N as f64)).max_by(|a, b| (a[0] + 0.35 * a[1]).total_cmp(&(b[0] + 0.35 * b[1]))).unwrap_or([0.12, 0.03]);
                    let (ox, oy) = (s * (ex + 0.004 + far[0]), ey + far[1]);
                    let arm = [v(ox, oy, front(ox)), v(s * 0.335, ey + 0.034, 0.0), v(s * 0.360, ey + 0.034, -0.12), v(s * 0.370, ey + 0.030, -0.27), v(s * 0.366, ey - 0.030, -0.36)];
                    frame.append(&cord(&arm, |_| 0.0062));
                }
                let near = (0..N).map(|i| line(i as f64 / N as f64)).filter(|q| q[1] > 0.0).map(|q| q[0]).fold(0.0, f64::min);
                let gap = (ex + 0.004 + near).max(0.02);
                let bridge: Vec<Vec3> = (0..=8).map(|i| { let x = f64::from(i) / 4.0 - 1.0; v(gap * x, ey + 0.030 + 0.012 * (1.0 - x * x), front(0.0) + 0.004) }).collect();
                frame.append(&cord(&bridge, |_| 0.0070));
                bits.push(("glasses", frame, Image::flat(c)));
                // Darker above than below, with the sky in them.
                let light = mix3(trim, [1.0; 3], 0.22);
                bits.push(("lenses", lenses, glass(|u, w| { let shine = edge(((w - 0.66) - 0.7 * (u - 0.40)).abs() - 0.035, 0.02); (mix3(mix3(light, trim, smooth(w)), [1.0; 3], 0.55 * shine), mix(0.80, 0.94, w)) })));
            }
        }
        if e.up {
            // Pushed up into the hair, and turned to lie on it.
            let lift = if e.what == Thing::Snorkel { 0.55 } else { 0.86 };
            let k = out(0.0, lift).max(1.0);
            let to = ball(0.0, lift, k) + (ball(0.0, lift, k) - mid()).normalized() * 0.015;
            let turn: f64 = if e.what == Thing::Snorkel { 0.42 } else { 0.80 };
            let from = v(0.0, ey, front(0.0) - 0.05);
            let (sn, cs) = (-turn).sin_cos();
            for (name, m, _) in bits.iter_mut().filter(|b| !matches!(b.0, "headphones" | "hat_band" | "eyepatch_band")) {
                let _ = &name;
                *m = std::mem::take(m).mapped(|p| { let d = p - from; to + v(d.x * 1.04, d.y * cs - d.z * sn, d.y * sn + d.z * cs) });
            }
            // The strap goes on round the back from there.
            for (_, m, _) in bits.iter_mut().filter(|b| b.0 == "eyepatch_band") {
                *m = std::mem::take(m).mapped(|p| { let own = ramp(-0.55, 0.05, p.z); let r = 1.0 + 0.10 * ramp(-0.10, -0.30, p.z); v(p.x * r * mix(1.0, 1.06, own), p.y + own * (to.y - ey), MID[2] + (p.z - MID[2]) * r + own * (to.z - from.z)) });
            }
            return bits;
        }
        bits.into_iter().map(|(n, m, i)| if n == "headphones" || n == "hat_band" { (n, m, i) } else { (n, m.mapped(|p| bend.worn(p)), i) }).collect()
    }

    /// A band from one side of the face round the back of the head to the other.
    fn strap(&self, y: f64, x: f64, half: f64) -> Mesh {
        let h = Head::plain(&self.face);
        let path: Vec<Vec3> = (0..=48).map(|i| {
            let a = mix(0.30 * PI, 1.70 * PI, f64::from(i) / 48.0);
            let k = (1.0 - ((y - MID[1]) / HALF[1]).powi(2)).max(0.1).sqrt() * 0.965;
            let p = v(HALF[0] * k * a.sin(), y + 0.05 * (1.0 - a.cos()) * 0.5, MID[2] + HALF[2] * k * a.cos());
            // It begins at the frame.
            let own = (ramp(0.10, 0.0, f64::from(i) / 48.0)).max(ramp(0.90, 1.0, f64::from(i) / 48.0));
            let s = if i < 24 { 1.0 } else { -1.0 };
            let q = h.on_face(s * x.min(0.33), y);
            p.lerp(v(s * x, y, q.z.max(-0.10) * 0.6 + 0.05), own)
        }).collect();
        let n = |p: Vec3| v(p.x, 0.0, p.z - MID[2]).normalized();
        let rows: Vec<Vec<Vec3>> = [-1.0, 0.0, 1.0].iter().map(|j| path.iter().map(|p| *p + Vec3::Y * (half * j) + n(*p) * (0.010 - 0.004 * j * j)).collect()).collect();
        let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 48.0, j as f32 / 2.0]);
        turn_out(&mut m, mid());
        m.thicken(0.008);
        m
    }

    /// The outermost place of what is worn, or of the skin, that is met from `from` along `d`.
    fn ground<'a>(m: &'a Model) -> impl Fn(Vec3, Vec3) -> Option<Vec3> + 'a {
        const ON: [&str; 19] = ["top", "body", "shirt", "collar", "dickey", "jacket", "vest", "lapel", "coat", "coat_skirt", "skirt", "trousers", "swimsuit", "swim_top", "swim_bottom", "hood", "cape_yoke", "belt", "flounce"];
        let all: Vec<(&Mesh, Vec<[u32; 3]>)> = m.parts.iter().filter(|p| ON.contains(&p.name)).map(|p| (&p.mesh, p.mesh.triangles().collect())).collect();
        move |from, d| all.iter().flat_map(|(g, t)| t.iter().filter_map(|t| hit(from, d, t.map(|i| g.pos[i as usize])))).min_by(f64::total_cmp).map(|r| from + d * r)
    }

    /// A line round the neck and down the chest, over what is worn.
    fn garland(m: &Model, fig: &Figure, low: f64, wide: f64) -> Vec<Vec3> {
        let seen = Self::ground(m);
        let (wide, mid) = (fig.g(wide), fig.g(-0.024));
        let mut path: Vec<Vec3> = Vec::new();
        for i in 0..=18 {
            let t = f64::from(i) / 18.0;
            let (x, s) = (wide * (0.5 * PI * t).sin(), mix(low, 0.948, 1.0 - (0.5 * PI * t).cos().powf(0.8)));
            path.extend(seen(v(x, fig.y(s), 0.5), v(0.0, 0.0, -1.0)));
        }
        for i in 1..=16 {
            let a = PI * mix(0.36, 1.0, f64::from(i) / 16.0);
            // Behind it lies close to the neck, where the back begins.
            let deep = if a.cos() > 0.0 { 1.06 * wide } else { fig.g(0.0250) };
            // A neckline may stand open there: it goes over that, not into it.
            let back = ramp(0.2, 0.9, -a.cos());
            let o = v(1.06 * wide * a.sin(), fig.y(1.02), mid + deep * a.cos());
            path.extend(seen(o, v(0.0, -1.0, 0.0)).map(|p| v(p.x, p.y.max(mix(f64::MIN_POSITIVE, fig.y(0.950), f64::from(u8::from(back > 0.0)))), p.z - 0.012 * back)));
        }
        if path.len() < 8 { return Vec::new() }
        let given = path.clone();
        for _ in 0..12 {
            for i in 1..path.len() - 1 {
                let p = path[i] * 0.5 + (path[i - 1] + path[i + 1]) * 0.25;
                path[i] = v(p.x, p.y.max(given[i].y - 0.004), p.z.max(if given[i].z > mid { given[i].z } else { f64::MIN }));
            }
        }
        path[0].x = 0.0;
        let last = path.len() - 1;
        path[last].x = 0.0;
        path.iter().rev().copied().chain(path[1..last].iter().map(|p| v(-p.x, p.y, p.z))).collect()
    }

    pub(super) fn at_the_beach(&self, m: &mut Model, fig: &Figure, line: f64, e: &Worn, [c, trim]: [Rgb; 2]) {
        let bones = m.bones.clone();
        let mid_z = fig.g(-0.024);
        let tall = fig.shape.height / 1.65;
        // Pieces that go with the place they lie on, and pieces that go whole with one place.
        let mut loose: Vec<Bit> = Vec::new();
        let mut whole: Vec<(Bit, Vec3)> = Vec::new();
        let out_of = |p: Vec3| v(p.x, 0.45 * fig.g(0.05), p.z - mid_z).normalized();
        match e.what {
            Thing::Lei => {
                let path = Self::garland(m, fig, 0.862 - 0.030 * (e.size - 1.0), 0.0640);
                if path.is_empty() { return }
                let long: f64 = path.windows(2).map(|w| (w[1] - w[0]).len()).sum();
                let step = 0.0215 * tall;
                let many = (long / step).round() as i32;
                let far: Vec<f64> = path.windows(2).fold(vec![0.0], |mut a, w| { a.push(a[a.len() - 1] + (w[1] - w[0]).len()); a });
                let (mut petals, mut hearts, mut leaves) = ([Mesh::default(), Mesh::default(), Mesh::default(), Mesh::default()], Mesh::default(), Mesh::default());
                for i in 0..many {
                    let d = long * (f64::from(i) + 0.5) / f64::from(many);
                    let k = far.windows(2).position(|w| d <= w[1]).unwrap_or(path.len() - 2);
                    let p = path[k].lerp(path[k + 1], ((d - far[k]) / (far[k + 1] - far[k]).max(1e-9)).clamp(0.0, 1.0));
                    let along = (path[k + 1] - path[k]).normalized();
                    let n = out_of(p);
                    let side = along.cross(n).normalized();
                    let h = |q: i64| hash(i64::from(i) * 19 + q);
                    // They look out to both sides in turn.
                    let lean = if i % 2 == 0 { 0.45 } else { -0.45 };
                    let face = (n + side * lean).normalized();
                    let (at, r) = (p + n * (0.0060 * tall) + side * (0.004 * tall * lean.signum()), (0.0205 + 0.0030 * h(1)) * tall * e.size);
                    petals[(i % 4) as usize].append(&blossom(at, face, r, 6.0 * h(2)));
                    hearts.append(&bead(at + face * (0.22 * r), 0.17 * r));
                    leaves.append(&leaf(p + n * 0.002, n, side * -lean.signum() + along * (h(3) - 0.5), 0.026 * tall, 0.0));
                }
                let white = hex(0xfbfbff);
                let [a, b, d, g] = petals;
                for (name, mesh, image) in [("headband", leaves, Image::flat(hex(0x46a06f))), ("flower", a, petal(c)), ("flower_two", b, petal(trim)), ("flower", d, petal(white)), ("flower_two", g, petal(hex(0xa997e0))), ("flower_heart", hearts, Image::flat(hex(0xffc23e)))] { loose.push((name, mesh, image)) }
            }
            Thing::Shells => {
                let path: Vec<Vec3> = Self::garland(m, fig, 0.888 - 0.030 * (e.size - 1.0), 0.0560).into_iter().map(|p| p + out_of(p) * 0.0026).collect();
                if path.is_empty() { return }
                let long: f64 = path.windows(2).map(|w| (w[1] - w[0]).len()).sum();
                let far: Vec<f64> = path.windows(2).fold(vec![0.0], |mut a, w| { a.push(a[a.len() - 1] + (w[1] - w[0]).len()); a });
                let at = |d: f64| { let k = far.windows(2).position(|w| d <= w[1]).unwrap_or(path.len() - 2); path[k].lerp(path[k + 1], ((d - far[k]) / (far[k + 1] - far[k]).max(1e-9)).clamp(0.0, 1.0)) };
                loose.push(("cords", cord(&path, |_| 0.0011), Image::flat(hex(0xb98a58))));
                let (mut shells, mut beads, mut big) = (Mesh::default(), Mesh::default(), Mesh::default());
                let middle = 0.5 * long;
                for i in 0..=10 {
                    for s in [1.0, -1.0] {
                        let d = middle + s * f64::from(i) * 0.0185 * tall;
                        let p = at(d);
                        let n = out_of(p);
                        if i == 0 { if s > 0.0 { big = scallop(p - Vec3::Y * 0.004, n, 0.0175 * tall * e.size) } } else if i % 2 == 1 { beads.append(&bead(p + n * 0.0015, 0.0042 * tall)) } else if i < 9 { shells.append(&scallop(p, n, 0.0105 * tall * e.size)) }
                    }
                }
                let ribs = |c: Rgb| Image::paint(128, 64, move |u, w| mix3(c, times(c, 0.80), 0.8 * edge(((u * 9.0).fract() - 0.5).abs() - 0.10, 0.08) * ramp(0.05, 0.3, w)));
                loose.push(("flower", shells, ribs(hex(0xfff4ea))));
                loose.push(("pendant", beads, Image::flat(trim)));
                let hang = at(middle);
                whole.push((("pendant", big, ribs(c)), hang));
            }
            Thing::Bracelets => {
                // Three at one wrist and one at the other.
                for (k, (t, side, ink)) in [(0.945, 1.0, c), (0.915, 1.0, trim), (0.885, 1.0, hex(0xff7566)), (0.935, -1.0, c)].into_iter().enumerate() {
                    let ring: Vec<Vec3> = (0..=2 * LIMB).map(|i| { let p = fig.arm(t + 0.004 * (i as f64 * 0.7 + k as f64).sin(), i as f64 * 0.5, 0.0030); v(p.x * side, p.y, p.z) }).collect();
                    let mut g = Mesh::default();
                    let n = ring.len() - 1;
                    for (i, w) in ring.windows(2).enumerate() { if (i * 28 / n) % 2 == 0 || k == 3 { g.append(&cord(&[w[0], w[1]], |_| 0.0024 * e.size)) } }
                    loose.push(("cords", cord(&ring, |_| 0.0018 * e.size), Image::flat(times(ink, 0.45))));
                    loose.push(("necklace", g, Image::flat(ink)));
                }
            }
            Thing::Anklet => {
                let y = fig.y(0.066);
                let ring: Vec<Vec3> = (0..=LIMB).map(|k| { let mut p = fig.stocking(y, (k % LIMB) as f64, 0.0030); p.y -= 0.004 * ((k as f64 / LIMB as f64 * 360.0 - 54.0).to_radians()).sin(); p }).collect();
                let mut beads = Mesh::default();
                for k in 0..LIMB { beads.append(&bead(ring[k], 0.0030 * e.size * tall)); beads.append(&bead(ring[k].lerp(ring[k + 1], 0.5), 0.0022 * e.size * tall)) }
                loose.push(("cords", cord(&ring, |_| 0.0012), Image::flat(hex(0xb98a58))));
                loose.push(("necklace", beads, Image::flat(c)));
                let front = ring[..LIMB].iter().copied().max_by(|a, b| (a.z + 0.4 * a.x).total_cmp(&(b.z + 0.4 * b.x))).unwrap_or(ring[0]);
                loose.push(("flower", scallop(front - Vec3::Y * 0.003, v(0.35, 0.0, 0.94), 0.0090 * tall * e.size), Image::flat(trim)));
            }
            Thing::Bag | Thing::Tote => {
                let seen = Self::ground(m);
                let tote = e.what == Thing::Tote;
                if tote {
                    let x_way = |a: f64| v(a.cos(), 0.0, -a.sin());
                    // Of plaited straw, on the left shoulder, a little behind the hip.
                    let (hw, hh, dd) = (0.155 * tall * e.size, 0.145 * tall * e.size, 0.045 * tall);
                    let a = 2.40_f64;
                    let d = v(a.sin(), 0.0, a.cos());
                    let x = v(a.cos(), 0.0, -a.sin());
                    let y0 = fig.y(0.660);
                    let start = v(0.0, y0, mid_z);
                    let near = (0..7).filter_map(|i| seen(start + d * 0.6 + Vec3::Y * (hh * (f64::from(i) / 3.0 - 1.0)), d * -1.0)).map(|p| (p - start).dot(d)).fold(0.10, f64::max);
                    let at = start + d * (near + dd + 0.012);
                    let ring = |t: f64, grow: f64| -> Vec<Vec3> { (0..=40).map(|i| { let (s, k) = (2.0 * PI * f64::from(i) / 40.0).sin_cos(); let soft = |q: f64| q.signum() * q.abs().powf(0.55); let w = mix(0.80, 1.0, t) + 0.05 * (PI * t).sin(); at + x * (hw * w * soft(k) + grow * k.signum() * 0.0) + d * (dd * mix(0.75, 1.0, t) * soft(s)) + Vec3::Y * (hh * (2.0 * t - 1.0) - 0.012 * tall * (1.0 - k * k) * t) }).collect() };
                    let mut rows: Vec<Vec<Vec3>> = vec![ring(0.0, 0.0).iter().map(|p| at - Vec3::Y * hh + (*p - at + Vec3::Y * hh) * 0.02).collect()];
                    rows.extend((0..=8).map(|j| ring(f64::from(j) / 8.0, 0.0)));
                    let mut g = Mesh::grid(&rows, |j, i| [i as f32 / 40.0, (j as f32 - 1.0).max(0.0) / 8.0]);
                    turn_out(&mut g, at);
                    g.thicken(0.004);
                    let band = trim;
                    whole.push((("bag", g, Image::paint(1024, 512, |u, w| { let p = plaited(c, u * 1.4, w, 15.0); if (0.42..0.66).contains(&w) { mix3(band, times(band, 0.82), 0.7 * edge(((w * 60.0).fract() - 0.5).abs() - 0.18, 0.1)) } else { p } })), v(0.10, y0, at.z)));
                    // Two handles over the shoulder: up the back, down before the arm and under it back to the bag.
                    let joint = fig.shoulder();
                    let side = |a: f64, share: f64| { let d = v(a.sin(), 0.0, a.cos()); let o = v(0.0, fig.y(share), mid_z); seen(o + d * 0.6, d * -1.0).unwrap_or(o + d * 0.12) + d * (0.0060 * tall) };
                    let mut straps = Mesh::default();
                    for s in [1.0, -1.0] {
                        let x = (0.70 + 0.055 * s) * joint.x;
                        let face = |share: f64, back: bool| { let d = v(0.0, 0.0, if back { -1.0 } else { 1.0 }); let o = v(x, fig.y(share), mid_z); seen(o + d * 0.6, d * -1.0).unwrap_or(o + d * 0.06) + d * (0.0060 * tall) };
                        let top = |z: f64| seen(v(x, fig.y(1.03), z), v(0.0, -1.0, 0.0)).unwrap_or(v(x, joint.y, z)) + Vec3::Y * (0.0060 * tall);
                        let end = |q: f64| at + x_way(a) * (0.62 * hw * q) + d * (dd * 0.85 * s) + Vec3::Y * (hh * 0.93);
                        // Behind, over, in front, and round the ribs.
                        let mut path = vec![end(1.0), end(1.0).lerp(side(2.55, 0.800), 0.75), side(2.50, 0.850), face(0.885, true), face(0.912, true)];
                        path.extend([-0.030, -0.010, 0.012].map(|z| top(joint.z + z * tall)));
                        path.extend([face(0.912, false), face(0.890, false)]);
                        path.extend([side(1.16, 0.862), side(1.45, 0.838), side(1.72, 0.805)]);
                        path.push(end(-1.0));
                        let n = path.len() - 1;
                        let mut fine: Vec<Vec3> = (0..=64).map(|i| crate::mesh::spline3(&path, f64::from(i) / 64.0 * n as f64)).collect();
                        for _ in 0..9 { let old = fine.clone(); for i in 1..fine.len() - 1 { fine[i] = old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25 } }
                        straps.append(&cord(&fine, |_| 0.0050 * tall));
                    }
                    loose.push(("straps", straps, Image::flat(hex(0xa8744a))));
                } else {
                    // On a belt round the waist, in front.
                    let share = fig.share(fig.y(mix(0.715, 0.690, fig.male)));
                    let y = fig.y(share);
                    let around = |a: f64, y: f64| { let d = v(a.sin(), 0.0, a.cos()); let o = v(0.0, y, mid_z); seen(o + d * 0.6, d * -1.0).unwrap_or(o + d * 0.14) };
                    let rows: Vec<Vec<Vec3>> = [-1.0, 1.0].iter().map(|j| (0..=72).map(|i| { let a = 2.0 * PI * f64::from(i) / 72.0; around(a, y + 0.0115 * tall * j) + v(a.sin(), 0.0, a.cos()) * 0.0030 }).collect()).collect();
                    let mut g = Mesh::grid(&rows, |j, i| [i as f32 / 72.0, j as f32]);
                    turn_out(&mut g, v(0.0, y, mid_z));
                    g.thicken(0.0030);
                    loose.push(("belt", g, Image::flat(trim)));
                    let at = around(0.0, y);
                    let (hw, hh, dd) = (0.086 * tall * e.size, 0.048 * tall * e.size, 0.034 * tall * e.size);
                    let rows: Vec<Vec<Vec3>> = (0..=10).map(|j| { let q = f64::from(j) / 5.0 - 1.0; (0..=20).map(|i| { let p = f64::from(i) / 10.0 - 1.0; let w = hw * mix(0.78, 1.0, 0.5 + 0.5 * q) * (1.0 - 0.10 * q * q); let bulge = ((1.0 - p.abs().powf(3.2)) * (1.0 - q.abs().powf(3.2))).max(0.0).powf(0.42); let x = w * p; let y = at.y - 0.012 * tall + hh * q - 0.012 * tall * (1.0 - p * p) * (0.5 - 0.5 * q); let back = around((x / 0.15).clamp(-1.2, 1.2), y); v(x, y, back.z + 0.004 + dd * bulge) }).collect() }).collect();
                    let mut g = Mesh::grid(&rows, |j, i| [i as f32 / 20.0, j as f32 / 10.0]);
                    turn_out(&mut g, at - Vec3::Z * 0.1);
                    let ink = times(c, 0.45);
                    whole.push((("bag", g, Image::paint(512, 256, |u, w| { let z = (w - 0.70).abs(); let p = mix3(c, times(c, 0.78), 0.8 * edge((z - 0.055).abs() - 0.006, 0.008)); let p = if u > 0.12 && u < 0.88 { mix3(p, ink, edge(z - 0.020, 0.008)) } else { p }; mix3(p, hex(0xe9edf4), edge(z - 0.007, 0.004) * f64::from(u8::from(u > 0.12 && u < 0.88))) })), at));
                    whole.push((("buckle", sphere(v(0.62 * hw, at.y - 0.012 * tall + 0.40 * hh, at.z + 0.004 + 0.86 * dd), 0.0055 * tall, 0.0), Image::flat(hex(0xffca52))), at));
                }
            }
            _ => {
                // A towel over the right shoulder, hanging down in front and behind.
                let still = m.clone();
                let seen = Self::ground(&still);
                let joint = fig.shoulder();
                // From beside the neck to where the arm begins.
                let half = 0.37 * joint.x * e.size.min(1.15);
                let mid_x = -0.88 * joint.x;
                let top_y = fig.y(1.03);
                let (low_f, low_b) = (fig.y(0.735), fig.y(0.755));
                let line_at = |x: f64| -> Vec<Vec3> {
                    let mut p: Vec<Vec3> = Vec::new();
                    // Where there is no trunk below, it hangs on as it does beside it.
                    let held = x.max(-0.78 * joint.x);
                    let over = |o: Vec3, d: Vec3| seen(o, d).map(|q| v(x, q.y, q.z));
                    let shoulder = seen(v(x, top_y, joint.z), v(0.0, -1.0, 0.0)).unwrap_or(v(x, joint.y, joint.z));
                    for i in 0..=14 { let y = mix(low_f, shoulder.y - 0.045 * tall, f64::from(i) / 14.0); p.extend(over(v(held, y, 0.6), v(0.0, 0.0, -1.0))) }
                    let (za, zb) = (p.last().map_or(0.02, |p| p.z), seen(v(held, shoulder.y - 0.045 * tall, -0.8), v(0.0, 0.0, 1.0)).map_or(-0.08, |p| p.z));
                    for i in 1..=7 { let z = mix(za, zb, f64::from(i) / 8.0); p.extend(seen(v(x, top_y, z), v(0.0, -1.0, 0.0)).filter(|q| q.y > shoulder.y - 0.06 * tall)) }
                    for i in 0..=14 { let y = mix(shoulder.y - 0.045 * tall, low_b, f64::from(i) / 14.0); p.extend(over(v(held, y, -0.8), v(0.0, 0.0, 1.0)).map(|q| q - Vec3::Z * (0.012 * ramp(0.0, 0.3, f64::from(i) / 14.0)))) }
                    // Straight down from where it stands out most, and one thickness off what is below.
                    let far: Vec<f64> = p.windows(2).fold(vec![0.0], |mut a, w| { a.push(a[a.len() - 1] + (w[1] - w[0]).len()); a });
                    let long = far[far.len() - 1];
                    let mut q: Vec<Vec3> = (0..=40).map(|i| { let d = long * f64::from(i) / 40.0; let k = far.windows(2).position(|w| d <= w[1]).unwrap_or(p.len() - 2); p[k].lerp(p[k + 1], ((d - far[k]) / (far[k + 1] - far[k]).max(1e-9)).clamp(0.0, 1.0)) }).collect();
                    let turn = q.iter().enumerate().max_by(|a, b| a.1.y.total_cmp(&b.1.y)).map_or(20, |a| a.0);
                    for i in (0..turn).rev() { if q[i].y < shoulder.y - 0.05 * tall { q[i].z = q[i].z.max(q[i + 1].z - 0.004) } }
                    for i in turn + 1..q.len() { if q[i].y < shoulder.y - 0.05 * tall { q[i].z = q[i].z.min(q[i - 1].z + 0.004) } }
                    for _ in 0..4 { let old = q.clone(); for i in 1..q.len() - 1 { q[i] = old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25 } }
                    q
                };
                let columns: Vec<Vec<Vec3>> = (0..=8).map(|i| line_at(mid_x + half * (f64::from(i) / 4.0 - 1.0))).collect();
                let n = |j: usize, i: usize| { let a = columns[(i + 1).min(8)][j] - columns[i.saturating_sub(1)][j]; let b = columns[i][(j + 1).min(40)] - columns[i][j.saturating_sub(1)]; let n = a.cross(b).normalized(); if n.dot(columns[i][j] - v(mid_x * 0.6, fig.y(0.86), joint.z)) < 0.0 { n * -1.0 } else { n } };
                let rows: Vec<Vec<Vec3>> = (0..=40).map(|j| (0..=8).map(|i| { let q = f64::from(i as u32) / 4.0 - 1.0; columns[i][j] + n(j, i) * (0.0085 + 0.0045 * (q * 2.6 * PI).cos().max(0.0)) }).collect()).collect();
                let mut g = Mesh::grid(&rows, |j, i| [i as f32 / 8.0, j as f32 / 40.0]);
                turn_out(&mut g, v(mid_x * 0.6, fig.y(0.86), joint.z));
                g.thicken(0.0065);
                let mut ends = Mesh::default();
                for (j, d) in [(0usize, 1usize), (40, 39)] {
                    for i in 0..26 {
                        let x = f64::from(i) / 25.0 * 8.0;
                        let k = (x.floor() as usize).min(7);
                        let p = rows[j][k].lerp(rows[j][k + 1], x - k as f64);
                        let q = rows[d][k].lerp(rows[d][k + 1], x - k as f64);
                        let along = (p - q).normalized();
                        ends.append(&cord(&[p - n(j, k) * 0.003, p - n(j, k) * 0.003 + along * (0.018 * tall * (0.8 + 0.4 * hash(i64::from(i) * 7 + j as i64)))], |_| 0.0016));
                    }
                }
                let sun = hex(0xffca52);
                let paint = |_: f64, w: f64| { let t = (w * 9.0).rem_euclid(1.0); mix3(mix3(c, trim, edge((t - 0.30).abs() - 0.14, 0.01)), sun, edge((t - 0.68).abs() - 0.07, 0.01)) };
                // Its middle goes with the trunk, whatever the arm does.
                let steady = |p: Vec3| fig.skin_at(&bones, v(p.x * 0.55, p.y.min(fig.y(0.915)), p.z));
                for (name, mut g, image) in [("towel", g, Image::paint(64, 512, paint)), ("fringe", ends, Image::flat(c))] {
                    g.skin = g.pos.iter().map(|p| steady(*p)).collect();
                    self.sewn(m, name, g, image, 0.7 * line);
                }
                return;
            }
        }
        for (name, mut g, image) in loose {
            if g.pos.is_empty() { continue }
            g.skin = g.pos.iter().map(|p| fig.skin_at(&bones, *p)).collect();
            self.sewn(m, name, g, image, 0.6 * line);
        }
        for ((name, mut g, image), at) in whole {
            let skin = fig.skin_at(&bones, at);
            g.skin = vec![pack(skin.iter().map(|e| (e.0, f64::from(e.1))).collect()); g.pos.len()];
            self.sewn(m, name, g, image, 0.7 * line);
        }
    }
}

/// A small ball, of which there are many.
fn bead(at: Vec3, r: f64) -> Mesh {
    let rings: Vec<Vec<Vec3>> = (1..4).map(|j| { let (s, c) = (PI * f64::from(j) / 4.0).sin_cos(); (0..7).map(|i| { let (u, w) = (2.0 * PI * f64::from(i) / 7.0).sin_cos(); at + v(r * s * w, -r * c, r * s * u) }).collect() }).collect();
    let mut m = crate::mesh::tube(&rings, |_, _| [0.5, 0.5], true, true);
    turn_out(&mut m, at);
    m
}

/// A blossom of five petals that opens towards `n`, light enough for a whole garland of them.
fn blossom(at: Vec3, n: Vec3, r: f64, turn: f64) -> Mesh {
    let x = n.cross(if n.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalized();
    let y = n.cross(x);
    let mut m = Mesh::default();
    for k in 0..5 {
        let mid = turn + 2.0 * PI * f64::from(k) / 5.0;
        let rows: Vec<Vec<Vec3>> = [0.10, 0.45, 0.80, 1.0].iter().map(|t| (0..=4).map(|i| {
            let q = f64::from(i) / 2.0 - 1.0;
            // Narrow at the heart, widest before the end, and drawn in a little at its middle there.
            let (s, c) = (mid + q * 0.68 * (PI * (0.16 + 0.62 * t)).sin()).sin_cos();
            let long = r * t * (1.0 - 0.20 * q * q * t - 0.06 * (1.0 - q * q) * ramp(0.7, 1.0, *t));
            at + (x * c + y * s) * long + n * (r * (0.34 * t * t - 0.10 * q * q * t + 0.05))
        }).collect()).collect();
        m.append(&Mesh::grid(&rows, |j, i| [i as f32 / 4.0, j as f32 / 3.0]));
    }
    // Seen from both sides.
    let mut back = m.clone();
    back.quads.iter_mut().for_each(|q| q.reverse());
    back.pos.iter_mut().for_each(|p| *p = *p - n * (0.03 * r));
    m.append(&back);
    m
}

/// Turns faces so that they look away from a place.
fn turn_out(m: &mut Mesh, from: Vec3) {
    let way: f64 = m.quads.iter().map(|q| { let p = q.map(|i| m.pos[i as usize]); (p[2] - p[0]).cross(p[3] - p[1]).dot((p[0] + p[2]) * 0.5 - from) }).sum();
    if way < 0.0 { m.quads.iter_mut().for_each(|q| *q = if q[2] == q[3] { [q[1], q[0], q[2], q[2]] } else { [q[0], q[3], q[2], q[1]] }) }
}

/// The shell of a scallop, its hinge above, facing `n`.
fn scallop(at: Vec3, n: Vec3, r: f64) -> Mesh {
    let n = v(n.x, 0.0, n.z).normalized();
    let x = Vec3::Y.cross(n);
    let rows: Vec<Vec<Vec3>> = (0..=6).map(|j| {
        let t = f64::from(j) / 6.0;
        (0..=36).map(|i| {
            let u = f64::from(i) / 36.0;
            let a = (u - 0.5) * 2.35;
            let rib = (u * 9.0 * 2.0 * PI).cos();
            let rim = 1.0 + 0.045 * rib * t * t;
            at + x * (r * 1.02 * t * rim * a.sin()) - Vec3::Y * (r * (1.55 * t * rim * a.cos() - 0.30)) + n * (r * (0.42 * (PI * (0.10 + 0.86 * t)).sin() * (0.35 + 0.65 * (a * 0.62).cos()) + 0.035 * rib * t))
        }).collect()
    }).collect();
    let mut m = Mesh::grid(&rows, |j, i| [i as f32 / 36.0, j as f32 / 6.0]);
    turn_out(&mut m, at - n * r - Vec3::Y * (0.5 * r));
    m.thicken(0.10 * r);
    m
}
