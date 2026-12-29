//! A one-piece swimsuit cut from the skin itself: it lies on the body like a second one, with
//! straps, high legs and, when asked for, a window over the belly.

use super::{mix, ramp, Rgb, Tailor};
use crate::garment::{Cloth, Point};

/// A swimsuit; only for grown-ups, whose body is whole under their clothes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swim {
    pub color: Rgb,
    /// The seam along its edges.
    pub trim: Rgb,
    /// An opening in front, from under the bust to the navel.
    pub window: bool,
    pub cut: SwimCut,
    /// What is printed on it.
    pub weave: super::Weave,
    pub ink: Option<Rgb>,
}

/// How a swimsuit is cut. It covers the bust, the seat and the crotch whatever is asked for: every
/// measure ends before one of them would show, see [`SwimCut::settled`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwimCut {
    /// Depth of the neckline in front and behind, 0 high to 1 deep.
    pub neck: f64,
    pub back: f64,
    /// Width of the straps, 1 as usual.
    pub straps: f64,
    /// Height of the leg openings at the hips, 0 low to 1 high.
    pub legs: f64,
    /// The window: width and height, 1 as usual, and how far down it is moved, 0 to 1.
    pub wide: f64,
    pub tall: f64,
    pub drop: f64,
    /// Width of the seam along the edges, 1 as usual.
    pub seam: f64,
}

impl Default for SwimCut {
    fn default() -> Self {
        Self { neck: 0.75, back: 0.80, straps: 1.0, legs: 1.0, wide: 1.0, tall: 1.0, drop: 0.0, seam: 1.0 }
    }
}

impl SwimCut {
    /// Name and ends of every measure.
    pub const ENDS: [(&'static str, f64, f64); 8] = [("neck", 0.0, 1.0), ("back", 0.0, 1.0), ("straps", 0.6, 1.6), ("legs", 0.0, 1.0), ("window_width", 0.4, 1.15), ("window_height", 0.4, 1.15), ("window_drop", 0.0, 1.0), ("seam", 0.5, 2.5)];

    pub fn slots(&mut self) -> [&mut f64; 8] {
        [&mut self.neck, &mut self.back, &mut self.straps, &mut self.legs, &mut self.wide, &mut self.tall, &mut self.drop, &mut self.seam]
    }

    /// The same within its ends.
    pub fn settled(mut self) -> Self {
        for (slot, (_, low, high)) in self.slots().into_iter().zip(Self::ENDS) {
            *slot = slot.clamp(low, high);
        }
        self
    }
}

/// An outline over both halves of the body, seen from the front, in metres.
pub(super) struct Outline(Vec<[f64; 2]>);

impl Outline {
    /// From places over the left half, the first and the last near the middle line.
    pub(super) fn new(left: &[[f64; 2]]) -> Self {
        let mut p: Vec<[f64; 2]> = left.to_vec();
        p.extend(left.iter().rev().filter(|q| q[0] > 0.0).map(|q| [-q[0], q[1]]));
        Self(p)
    }

    /// One that is not the same on both sides, all the way round.
    pub(super) fn whole(all: Vec<[f64; 2]>) -> Self { Self(all) }

    /// Distance from the outline, above zero inside.
    pub(super) fn inside(&self, q: [f64; 2]) -> f64 {
        // Squares until the end, and only of edges that may be nearer than the nearest so far.
        let (mut far, mut within) = (f64::MAX, false);
        let mut a = self.0[self.0.len() - 1];
        for b in self.0.iter().copied() {
            let off = |k: usize| (a[k].min(b[k]) - q[k]).max(q[k] - a[k].max(b[k])).max(0.0);
            let (x, y) = (off(0), off(1));
            if x * x + y * y < far {
                let (d, e) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
                let t = ((d[0] * e[0] + d[1] * e[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
                let (x, y) = (e[0] - t * d[0], e[1] - t * d[1]);
                far = far.min(x * x + y * y);
            }
            if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                within = !within;
            }
            a = b;
        }
        let far = far.sqrt();
        if within { far } else { -far }
    }
}

/// A smooth line through some places, eight steps for each.
pub(super) fn soft(p: &[[f64; 2]]) -> Vec<[f64; 2]> {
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

    /// The lines of the older swimsuit, in front and behind, and its window.
    pub(super) fn deep(&self, s: &Swim, low: f64, hip: f64) -> [Outline; 3] {
        let f = self.fig;
        let joint = f.shoulder();
        let cut = s.cut.settled();
        let up = |x: f64, share: f64| [x * joint.x, f.y(share)];
        let down = |x: f64, over: f64| [x * hip, f.y(low + over)];
        // Low legs run out to the side of the hips, high ones up along the groin.
        let side = mix(0.048, 0.128, cut.legs);
        // Straps grow to both sides of their middle.
        let (inner, outer) = (0.075 * (cut.straps - 1.0), 0.080 * (cut.straps - 1.0));
        let whole = |neck: &[[f64; 2]], leg: &[[f64; 2]]| {
            let leg: Vec<[f64; 2]> = leg.iter().map(|p| [mix(p[0] + 0.45 * p[0] * p[0], p[0], cut.legs).min(1.10), if p[1] > 0.010 { 0.010 + (p[1] - 0.010) * (side - 0.010) / 0.118 } else { p[1] }]).collect();
            let neck: Vec<[f64; 2]> = neck.iter().map(|p| [p[0] - inner * ramp(0.40, 0.58, p[0]), p[1]]).collect();
            let mut o = soft(&neck.iter().map(|p| up(p[0], p[1])).collect::<Vec<_>>());
            o.extend(soft(&[[0.79, 0.990], [0.77, 0.955], [0.785, 0.925], [0.84, 0.900], [0.94, 0.880], [1.05, 0.868], [1.20, 0.862]].map(|p| up(p[0] + outer * ramp(0.880, 0.925, p[1]), p[1]))));
            o.extend([up(2.2, 0.862), [2.2 * joint.x, f.y(low + side)]]);
            o.extend(soft(&leg.iter().map(|p| down(p[0], p[1])).collect::<Vec<_>>()));
            o.push(down(0.0, -0.004));
            Outline::new(&o)
        };
        let front = whole(
            &[[0.0, 0.898], [0.26, 0.901], [0.46, 0.914], [0.58, 0.940], [0.62, 0.990]].map(|p| [p[0], p[1] + (0.75 - cut.neck) * 0.032 * ramp(0.990, 0.914, p[1])]),
            &[[0.76, 0.128], [0.62, 0.112], [0.48, 0.078], [0.36, 0.044], [0.25, 0.018], [0.17, 0.010], [0.09, 0.006]],
        );
        let back = whole(
            &[[0.0, 0.822], [0.20, 0.828], [0.40, 0.856], [0.54, 0.910], [0.60, 0.990]].map(|p| [p[0], p[1] + (0.80 - cut.back) * 0.100 * ramp(0.950, 0.822, p[1])]),
            &[[1.00, 0.128], [0.88, 0.086], [0.70, 0.050], [0.48, 0.021], [0.30, 0.009], [0.17, 0.007], [0.09, 0.005]],
        );
        // Flat above, round below.
        let window = Outline::new(&soft(&[[0.0, 0.822], [0.26, 0.821], [0.47, 0.812], [0.55, 0.790], [0.49, 0.764], [0.30, 0.744], [0.13, 0.737], [0.0, 0.736]].map(|p| up(p[0] * cut.wide, 0.822 - 0.022 * cut.drop - (0.822 - p[1]) * cut.tall))));
        [front, back, window]
    }
}
