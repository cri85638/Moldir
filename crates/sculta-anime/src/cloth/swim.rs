//! A one-piece swimsuit cut from the skin itself: it lies on the body like a second one, with
//! straps, high legs and, when asked for, a window over the belly.

use super::{edge, mix, mix3, ramp, times, Image, Piece, Rgb, Tailor};
use crate::garment::{Cloth, Point};
use crate::mesh::lookup;

/// A swimsuit; only for grown-ups, whose body is whole under their clothes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swim {
    pub color: Rgb,
    /// The seam along its edges.
    pub trim: Rgb,
    /// An opening in front, from under the bust to the navel.
    pub window: bool,
}

/// How far off the skin it lies, in metres, and how thick it is.
const OFF: f64 = 0.0030;
const THICK: f64 = 0.0020;

/// An outline over both halves of the body, seen from the front, in metres.
struct Outline(Vec<[f64; 2]>);

impl Outline {
    /// From places over the left half, the first and the last near the middle line.
    fn new(left: &[[f64; 2]]) -> Self {
        let mut p: Vec<[f64; 2]> = left.to_vec();
        p.extend(left.iter().rev().filter(|q| q[0] > 0.0).map(|q| [-q[0], q[1]]));
        Self(p)
    }

    /// Distance from the outline, above zero inside.
    fn inside(&self, q: [f64; 2]) -> f64 {
        let (mut far, mut within) = (f64::MAX, false);
        for (a, b) in self.0.iter().zip(self.0.iter().cycle().skip(1)) {
            let (d, e) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
            let t = ((d[0] * e[0] + d[1] * e[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
            far = far.min((e[0] - t * d[0]).hypot(e[1] - t * d[1]));
            if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                within = !within;
            }
        }
        if within { far } else { -far }
    }
}

/// A smooth line through some places, eight steps for each.
fn soft(p: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let n = 8 * (p.len() - 1);
    (0..=n).map(|i| crate::mesh::spline(p, i as f64 / 8.0)).collect()
}

impl Tailor<'_> {
    /// The light skin under the straps of a bikini top, from the chest up to the shoulders. It is laid on the skin as
    /// a piece of its own: on the shoulders the picture of the skin has no room for a clean edge.
    pub fn strap_marks(&self) -> crate::mesh::Mesh {
        let f = self.fig;
        let joint = f.shoulder();
        let far = |p: &Point| {
            let d = (0.0066 - (p.skin.x - 0.45 * joint.x).abs()).min(p.skin.z - joint.z + 0.004);
            if d.abs() < 0.0006 { 0.0 } else { d }
        };
        let mut m = Cloth::new(&self.net(), |p| p.share > 0.835 && p.share < 0.985 && p.arm < 0.10);
        m.denser(|p| far(p).abs() < 0.030);
        m.cut(far);
        m.even_edge(6, |p| p.skin.x > 0.0);
        // On the shoulders the skin rises a little towards the neck of the head.
        m.shape(|p| p.at + p.out * (0.0008 + 0.0026 * ramp(0.925, 0.940, p.share)));
        self.both(m.mesh(|_, _| 0, |_, _| [0.5, 0.5]))
    }

    pub(super) fn swimsuit(&self, out: &mut Vec<Piece>) {
        let Some(s) = self.outfit.swim.filter(|_| self.fig.whole()) else { return };
        let f = self.fig;
        let net = self.net();
        let joint = f.shoulder();
        // Where the legs part, and how wide the hips are.
        let low = net.pos.iter().zip(&net.share).filter(|(p, _)| p.x == 0.0).map(|(_, s)| *s).fold(f64::MAX, f64::min);
        let hip = net.pos.iter().zip(&net.share).filter(|(_, s)| (low..low + 0.10).contains(*s)).map(|(p, _)| p.x).fold(0.0, f64::max);
        let up = |x: f64, share: f64| [x * joint.x, f.y(share)];
        let down = |x: f64, over: f64| [x * hip, f.y(low + over)];
        let whole = |neck: &[[f64; 2]], leg: &[[f64; 2]]| {
            let mut o = soft(&neck.iter().map(|p| up(p[0], p[1])).collect::<Vec<_>>());
            o.extend(soft(&[[0.79, 0.990], [0.77, 0.955], [0.785, 0.925], [0.84, 0.900], [0.94, 0.880], [1.05, 0.868], [1.20, 0.862]].map(|p| up(p[0], p[1]))));
            o.extend([up(2.2, 0.862), [2.2 * joint.x, f.y(low + 0.128)]]);
            o.extend(soft(&leg.iter().map(|p| down(p[0], p[1])).collect::<Vec<_>>()));
            o.push(down(0.0, -0.004));
            Outline::new(&o)
        };
        let front = whole(
            &[[0.0, 0.898], [0.26, 0.901], [0.46, 0.914], [0.58, 0.940], [0.62, 0.990]],
            &[[0.76, 0.128], [0.62, 0.112], [0.48, 0.078], [0.36, 0.044], [0.25, 0.018], [0.17, 0.010], [0.09, 0.006]],
        );
        let back = whole(
            &[[0.0, 0.822], [0.20, 0.828], [0.40, 0.856], [0.54, 0.910], [0.60, 0.990]],
            &[[1.00, 0.128], [0.88, 0.086], [0.70, 0.050], [0.48, 0.021], [0.30, 0.009], [0.17, 0.007], [0.09, 0.005]],
        );
        // Flat above, round below.
        let window = Outline::new(&soft(&[[0.0, 0.822], [0.26, 0.821], [0.47, 0.812], [0.55, 0.790], [0.49, 0.764], [0.30, 0.744], [0.13, 0.737], [0.0, 0.736]].map(|p| up(p[0], p[1]))));
        let form = f.torso(0.0);
        let far = |p: &Point| {
            let [_, _, z0, z1, _] = lookup(&form.0, f.y(p.share.clamp(low + 0.03, 0.90)));
            let mid = mix(0.5 * (z0 + z1), joint.z, ramp(0.84, 0.92, p.share));
            let behind = ramp(mid + 0.022, mid - 0.022, p.skin.z);
            let q = [p.skin.x, f.y(p.share)];
            let d = mix(front.inside(q), back.inside(q), behind);
            let d = if s.window && p.skin.z > mid { d.min(-window.inside(q)) } else { d };
            // What the line just misses lies on it, or scraps as thin as a hair would be left.
            if d.abs() < 0.0008 { 0.0 } else { d }
        };
        let mut m = Cloth::new(&net, |p| p.share > low - 0.060 && p.arm < 0.30);
        m.denser(|_| true);
        // It is drawn across the hollow of the chest instead of into it.
        m.iron(14, |p| {
            let (x, front) = (p.skin.x / joint.x, ramp(-0.01, 0.01, p.skin.z));
            let between = ramp(0.795, 0.815, p.share) * ramp(0.905, 0.885, p.share) * ramp(0.42, 0.20, x);
            let below = 0.8 * ramp(0.775, 0.800, p.share) * ramp(0.850, 0.825, p.share) * ramp(1.10, 0.80, x);
            front * between.max(below)
        });
        // Only outwards: up and down it stays where the cut will look for it.
        m.shape(|p| crate::mesh::v(p.skin.x, p.skin.y, if p.skin.z > 0.0 { p.at.z.max(p.skin.z) } else { p.skin.z }));
        m.denser(|p| far(p).abs() < 0.012);
        m.cut(&far);
        m.even_edge(6, |p| p.skin.x > 0.002);
        m.raise(OFF);
        m.hem(THICK, |p| if p.share < low + 0.020 { 0.0010 } else { 0.0035 });
        let mesh = self.both(m.mesh(|_, lining| u8::from(lining), |kind, p| [if kind == 1 { 0.01 } else { (far(p) / 0.05).clamp(0.01, 0.99) as f32 }, ramp(0.55, 0.95, p.share) as f32]));
        let mut mesh = mesh;
        // The picture is the same on both sides.
        let half = mesh.uv.len() / 2;
        mesh.uv[half..].iter_mut().for_each(|u| u[0] = 1.0 - u[0]);
        let dark = times(s.trim, 0.62);
        let image = Image::paint(256, 16, |u, _| {
            let d = 0.05 * u;
            let p = mix3(s.color, s.trim, edge(d - 0.0048, 0.0010));
            mix3(p, dark, 0.75 * edge((d - 0.0052).abs() - 0.0004, 0.0009))
        });
        out.push(Piece { name: "swimsuit", mesh, image, double_sided: true });
    }
}
