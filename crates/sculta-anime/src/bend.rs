//! Everything that changes the form of a head.
//!
//! The head is always built as the finished one it comes from. Each measure then takes hold of one
//! place of it and pulls the surroundings along, less and less with the distance, the way an
//! artist bends a model with a soft brush. All that sits on the head goes through the same field:
//! skin with its colours, ears, eyes, brows, mouth, hair and what is worn. So nothing comes loose
//! from anything else, and no measure leaves a step at the edge of what it moves.
//!
//! How far each measure may go was taken from ten finished anime heads: beyond that a face stops
//! looking like one. [`Face::settled`] keeps every measure, and all of them together, inside.

use crate::mesh::Far;
use crate::eyes::{BrowCut, Cut};
use crate::head::{eye, Face, Head};
use crate::looks::{brows, Field, Front};
use crate::mesh::{mix, ramp, v};
use sculta_core::math::Vec3;

/// The field for one face, in head heights.
pub struct Bend {
    f: Face,
    eye: [f64; 2],
    lip: f64,
    /// Another face than that of our heads.
    look: Option<std::rc::Rc<Field>>,
    /// Where the skin around the eyes lies, if the cheeks beside them move.
    front: Option<std::rc::Rc<Front>>,
    /// Nothing is changed, so nothing needs to be worked out.
    still: bool,
}

/// How much a place belongs to a pull: all within `inner` of its middle, nothing beyond `outer`.
fn pull(p: Vec3, at: [f64; 3], inner: f64, outer: f64) -> f64 {
    let d = p - v(at[0], at[1], at[2]);
    ramp(outer, inner, d.len())
}

/// What lies beyond zero, without a corner at zero.
fn beyond(t: f64) -> f64 {
    0.5 * (t + (t * t + 0.0036).sqrt())
}

impl Bend {
    pub fn new(f: &Face) -> Self {
        let plain = Face::default();
        let forms = |f: &Face| [f.width, f.depth, f.crown, f.cheeks, f.jaw, f.chin, f.nose, f.nose_y, f.mouth, f.mouth_y, f.eye_gap, f.eye_y, f.point];
        let look = Field::of(f.look, f.much, f.kin);
        Self { f: *f, eye: eye(f.kin)[0], lip: mix(0.1345, 0.1565, f.kin), still: look.is_none() && forms(f) == forms(&plain), look, front: (f.cheeks != 1.0).then(|| Front::of(f.kin)) }
    }

    /// How far a place moves to have the look of another head.
    fn other(&self, p: Vec3) -> Vec3 {
        self.look.as_ref().map_or(Vec3::ZERO, |l| l.at(p))
    }

    /// How far the skull and the cheeks move: this takes the hair along.
    fn skull(&self, p: Vec3) -> Vec3 {
        let f = &self.f;
        let (s, q) = (p.x.signum(), v(p.x.abs(), p.y, p.z));
        // Sideways everything a little, the sides of the head most: the features stay together.
        let wide = (f.width - 1.0) * q.x * mix(0.62, 1.0, ramp(0.08, 0.34, q.x)) * ramp(-0.10, 0.16, p.y);
        // The back of the skull, from the ears on.
        let deep = -(f.depth - 1.0) * beyond(-0.30 - p.z) * ramp(-0.02, 0.26, p.y);
        // The crown, from the brows up.
        let high = (f.crown - 1.0) * beyond(p.y - 0.50);
        // The cheeks stand out forwards and to the side, the corner of the jaw to the side and, on
        // a strong one, down. An eye goes with the skin before it, or it would come through.
        let beside = v(q.x, q.y, self.front.as_ref().map_or(q.z, |d| d.depth(q.x, q.y, q.z).max(q.z)));
        let cheek = 0.36 * (f.cheeks - 1.0) * pull(beside, [0.285, 0.225, -0.070], 0.02, 0.27);
        // A strong one widens all of the lower face, a slender one is drawn in below the ears.
        let jaw = if f.jaw > 1.0 { 0.30 * (f.jaw - 1.0) * pull(q, [0.250, 0.115, -0.190], 0.03, 0.26) } else { 0.27 * (f.jaw - 1.0) * pull(q, [0.275, 0.160, -0.200], 0.02, 0.215) };
        v(s * (wide + 0.93 * cheek + jaw), high - 0.22 * jaw, deep + 0.36 * cheek)
    }

    /// How far chin, nose, mouth and eyes move: the skin and what lies on it.
    fn features(&self, p: Vec3) -> Vec3 {
        let f = &self.f;
        let (s, q) = (p.x.signum(), v(p.x.abs(), p.y, p.z));
        let mut d = Vec3::ZERO;
        // The chin, down and a little forwards, and its tip, round or pointed.
        // The lips are wide: they rise and fall with their middle, or the corners would hang.
        let flat = v(0.42 * q.x, q.y, q.z);
        let long = 0.130 * (f.chin - 1.0) * pull(flat, [0.0, 0.005, -0.010], 0.035, 0.27);
        d += v(0.0, -long, 0.16 * long);
        // The lips keep their width whatever the chin does.
        let lips = 1.0 - 0.9 * pull(q, [0.0, self.lip, 0.090], 0.070, 0.140);
        // A long one, or one under a slender jaw or wide cheeks, stays as round as any.
        let round = (0.5 - f.point).max(0.0) + 0.6 * (f.chin - 1.0).max(0.0) + 0.9 * (1.0 - f.jaw).max(0.0) + 0.5 * (f.cheeks - 1.0).max(0.0);
        let thin = (f.point - 0.5).max(0.0);
        // Round is a U: broad from the tip up into the jaw, whose edge hangs lower beside it. The
        // numbers give back the outline of the round chins this head has had from the start.
        // It ends below the eyes.
        d.x += 0.96 * round * p.x * pull(q, [0.0, 0.108, -0.010], 0.076, 0.340) * lips * ramp(0.33, 0.25, p.y);
        d.y -= 0.0694 * round * pull(q, [0.1715, 0.0462, -0.050], 0.006, 0.203);
        // Pointed is a V with a slightly longer tip, which stays round itself.
        let tip = pull(q, [0.0, 0.030, -0.010], 0.05, 0.215);
        d += v(-0.30 * thin * p.x * tip * lips, -0.012 * thin * tip, 0.0);
        // The nose, out of the face, and up or down with its bridge.
        let nose = pull(q, [0.0, 0.234, 0.120], 0.012, 0.105);
        d += v(0.22 * (f.nose - 1.0) * p.x * nose, 0.0, 0.036 * (f.nose - 1.0) * nose);
        d.y += 0.01 * f.nose_y * pull(if p.y < 0.2 { flat } else { q }, [0.0, 0.250, 0.100], 0.050, 0.170);
        // The mouth with its lips.
        d.x += (f.mouth - 1.0) * p.x * pull(q, [0.0, self.lip, 0.090], 0.075, 0.165);
        d.y += 0.01 * f.mouth_y * pull(flat, [0.0, self.lip, 0.090], 0.055, 0.145);
        // Each eye goes as a whole, whatever its depth, and the brow over it with it.
        let near = |x: f64| ramp(0.225, 0.110, (x - self.eye[0]).far(0.92 * (p.y - self.eye[1] - 0.02))) * ramp(-0.16, -0.06, p.z);
        d.x += s * (f.eye_gap - 1.0) * self.eye[0] * near(q.x) * ramp(0.0, 0.07, q.x);
        d.y += 0.01 * f.eye_y * (near(p.x) + near(-p.x)).min(1.0);
        d
    }

    /// Which way the tip of the chin goes when it is rounded off: out to both sides, and nothing further along the
    /// jaw. The face stays as long as it was.
    fn blunt(&self, p: Vec3) -> Vec3 {
        let q = v(p.x.abs(), p.y, p.z);
        let lips = 1.0 - 0.9 * pull(q, [0.0, self.lip, 0.090], 0.060, 0.120);
        let beside = pull(v(0.50 * q.x, q.y, 0.7 * q.z), [0.0, 0.034, -0.010], 0.010, 0.165);
        v(0.60 * p.x * beside * lips, 0.0, 0.0)
    }

    /// Where a place of the skin goes, and with it all that lies on it.
    pub fn skin(&self, p: Vec3) -> Vec3 {
        // The neck stays where the body holds it.
        let free = ramp(-0.060, 0.045, p.y).max(ramp(-0.150, -0.060, p.z));
        let q = if self.still { p } else { p + (self.other(p) + self.skull(p) + self.features(p)) * free };
        // A chin that is broad already has little to be rounded off.
        let tip = self.f.tip * (1.0 - 1.4 * (0.5 - self.f.point).max(0.0));
        if tip > 0.0 { q + self.blunt(p) * (tip * free) } else { q }
    }

    /// Where a place in the hair goes. What stands or hangs off the head goes along with the place
    /// of the head beside it, and what lies on the shoulders stays there.
    pub fn hair(&self, p: Vec3) -> Vec3 {
        if self.still {
            return p;
        }
        let mid = v(0.0, 0.52, -0.33);
        let d = p - mid;
        let far = v(d.x / 0.43, d.y / 0.60, d.z / 0.52).len();
        let by = if far > 1.0 { mid + d / far } else { p };
        p + (self.other(by) + self.skull(by)) * ramp(-0.55, 0.02, p.y)
    }

    /// Where glasses go: with the eyes, whole.
    pub fn worn(&self, p: Vec3) -> Vec3 {
        if self.still {
            return p;
        }
        let (s, f) = (p.x.signum(), &self.f);
        let lens = v(s * self.eye[0], self.eye[1], 0.10);
        let own = self.other(lens) + self.skull(lens) + v(s * (f.eye_gap - 1.0) * self.eye[0], 0.01 * f.eye_y, 0.0);
        let front = ramp(-0.10, 0.02, p.z);
        p + v(own.x * ramp(0.0, 0.06, p.x.abs()), own.y, own.z) * front + (self.other(p) + self.skull(p)) * (1.0 - front)
    }
}

/// How the eyes and brows were before single measures changed them: those of the base, or of the
/// shape that was named.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Home {
    /// Width, height, tilt, lid, lashes, their flick, and iris.
    pub eye: [f64; 7],
    pub cut: Cut,
    /// Size, height and tilt.
    pub brow: [f64; 3],
    pub line: BrowCut,
}

/// One measure of a face: the part and key that set it, where it rests, and how far it may go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limit {
    pub part: &'static str,
    pub key: &'static str,
    pub home: f64,
    pub low: f64,
    pub high: f64,
}

/// The measures that share one room: how far they may go all together, 1 being as far as each
/// alone.
const HEAD: std::ops::Range<usize> = 0..7;
const FEATURES: std::ops::Range<usize> = 8..14;
const EYES: std::ops::Range<usize> = 14..23;
const BROWS: std::ops::Range<usize> = 33..41;

/// How far a line from chin to cheek falls inwards of a straight one, at its deepest place.
fn hollow(edge: &[Vec3]) -> f64 {
    let mut most = 0.0f64;
    for far in [3, 5] {
        for i in far..edge.len() - far {
            let (a, b, p) = (edge[i - far], edge[i + far], edge[i]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            // Left of the way up is inside the face.
            most = most.max(((p.y - a.y) * dx - (p.x - a.x) * dy) / dx.far(dy).max(1e-9));
        }
    }
    most
}

impl Face {
    /// How hollow the outline of the plain head is, and that of this face.
    pub fn hollows(&self) -> [f64; 2] {
        let bare = self.bare();
        let edge = Head::plain(&bare).outline();
        [bare.hollow_along(&edge), self.hollow_along(&edge)]
    }

    fn hollow_along(&self, edge: &[Vec3]) -> f64 {
        let b = Bend::new(self);
        hollow(&edge.iter().map(|p| b.skin(*p)).collect::<Vec<_>>())
    }

    /// The head it comes from, with its look and no measure of its own but how round its chin is.
    fn bare(&self) -> Self {
        Self { kin: self.kin, look: self.look, much: self.much, tip: self.tip, ..Self::default() }
    }

    /// What of a face its pictures show: without its look and the measures that bend skin and
    /// picture alike, without the colours of the iris, and without the brows, which are a piece of
    /// their own.
    pub fn in_paint(&self) -> Self {
        let p = Self::default();
        let home = Home { brow: p.home.brow, line: p.home.line, ..self.home };
        Self {
            home,
            look: p.look,
            much: p.much,
            gaze: p.gaze,
            brow: p.brow,
            brow_cut: p.brow_cut,
            brow_y: p.brow_y,
            brow_size: p.brow_size,
            brow_tilt: p.brow_tilt,
            width: p.width,
            depth: p.depth,
            crown: p.crown,
            cheeks: p.cheeks,
            jaw: p.jaw,
            chin: p.chin,
            point: p.point,
            tip: 0.0,
            ears: p.ears,
            elf: p.elf,
            nose_y: p.nose_y,
            mouth: p.mouth,
            mouth_y: p.mouth_y,
            lips: p.lips,
            full: p.full,
            eye_gap: p.eye_gap,
            eye_y: p.eye_y,
            ..*self
        }
    }

    /// What of a face its form depends on: all but its colours. Painted lips have a form of their own.
    pub fn in_form(&self) -> Self {
        let p = Self::default();
        Self { skin: p.skin, lash: p.lash, brow: p.brow, blush: p.blush, shadow: p.shadow, lips: self.lips.map(|_| [0.0; 3]), gaze: crate::eyes::Gaze { light: self.gaze.light, ..p.gaze }, ..*self }
    }

    /// Note the present eyes and brows as where they rest.
    pub fn at_home(mut self) -> Self {
        self.home = Home {
            eye: [self.eye_width, self.eye_height, self.eye_tilt, self.lid, self.lash_size, self.flick, self.iris_size],
            cut: self.cut,
            brow: [self.brow_size, self.brow_y, self.brow_tilt],
            line: self.brow_cut,
        };
        self
    }

    /// Every measure with its limits. Those of the head lie around the finished heads; eyes and
    /// brows may go a way from the shape that was chosen.
    pub fn limits(&self) -> [Limit; 43] {
        let h = &self.home;
        let at = |part, key, home: f64, low: f64, high: f64| Limit { part, key, home: home.clamp(low, high), low, high };
        // A share of the chosen shape, or a way from it, but never past what suits any eye.
        let by = |part, key, home: f64, [a, b]: [f64; 2], [low, high]: [f64; 2]| at(part, key, home, (home * a).max(low.min(home)), (home * b).min(high.max(home)));
        let off = |part, key, home: f64, [a, b]: [f64; 2], [low, high]: [f64; 2]| at(part, key, home, (home + a).max(low.min(home)), (home + b).min(high.max(home)));
        let ([wide, tall, tilt, lid, lash, flick, iris], [size, y, slant], c, b) = (h.eye, h.brow, &h.cut, &h.line);
        [
            at("head", "width", 1.0, 0.90, 1.10),
            at("head", "depth", 1.0, 0.87, 1.13),
            at("head", "crown", 1.0, 0.91, 1.12),
            at("head", "cheeks", 1.0, 0.87, 1.13),
            at("head", "jaw", 1.0, 0.86, 1.15),
            at("head", "chin", 1.0, 0.76, 1.26),
            at("head", "point", 0.5, 0.0, 1.0),
            at("head", "ears", 1.0, 0.78, 1.25),
            at("nose", "size", 1.0, 0.40, 1.50),
            at("nose", "y", 0.0, -2.0, 2.0),
            at("mouth", "width", 1.0, 0.68, 1.45),
            at("mouth", "y", 0.0, -1.7, 1.8),
            at("eyes", "gap", 1.0, 0.92, 1.09),
            at("eyes", "y", 0.0, -2.0, 2.0),
            by("eyes", "width", wide, [0.88, 1.12], [0.76, 1.20]),
            by("eyes", "height", tall, [0.82, 1.18], [0.55, 1.42]),
            off("eyes", "tilt", tilt, [-5.0, 5.0], [-11.0, 10.0]),
            off("eyes", "lid", lid, [-0.20, 0.30], [0.0, 0.46]),
            off("eyes", "peak", c.peak, [-0.45, 0.45], [-0.60, 0.70]),
            off("eyes", "top", c.top, [-0.55, 0.55], [-0.75, 1.0]),
            off("eyes", "bottom", c.bottom, [-0.45, 0.45], [-0.70, 0.60]),
            off("eyes", "inner", c.inner, [-0.22, 0.22], [-0.38, 0.28]),
            off("eyes", "outer", c.outer, [-0.24, 0.24], [-0.38, 0.40]),
            by("eyes", "iris", iris, [0.74, 1.14], [0.70, 1.18]),
            at("eyes", "pupil", 1.0, 0.60, 1.45),
            at("eyes", "shine", 1.0, 0.0, 1.50),
            at("eyes", "fold", self.fold.min(1.9), 0.0, 1.9),
            by("lashes", "size", lash, [0.60, 1.35], [0.50, 1.45]),
            off("lashes", "flick", flick, [-0.35, 0.35], [-0.50, 0.60]),
            at("lashes", "band", 1.0, 0.50, 1.60),
            at("lashes", "wing", 1.0, 0.0, 1.50),
            at("lashes", "long", 1.0, 0.30, 1.50),
            at("lashes", "lower", 1.0, 0.0, 1.40),
            by("brows", "size", size, [0.50, 1.60], [0.35, 2.60]),
            off("brows", "y", y, [-8.0, 2.2], [-8.0, 3.0]),
            off("brows", "tilt", slant, [-10.0, 10.0], [-20.0, 18.0]),
            off("brows", "arch", b.arch, [-0.90, 0.70], [-0.60, 1.80]),
            off("brows", "peak", b.peak, [-0.20, 0.20], [0.30, 0.84]),
            by("brows", "length", b.length, [0.82, 1.14], [0.15, 1.26]),
            off("brows", "inner", b.inner, [-0.45, 0.45], [0.0, 2.0]),
            off("brows", "outer", b.outer, [-0.45, 0.45], [0.0, 1.4]),
            at("brows", "corner", b.corner, 0.0, 1.0),
            at("head", "tip", 0.5, 0.0, 1.0),
        ]
    }

    /// The same measures, to be set.
    fn slots(&mut self) -> [&mut f64; 43] {
        let [band, wing, long, lower] = &mut self.lash_cut;
        let (c, b) = (&mut self.cut, &mut self.brow_cut);
        [
            &mut self.width, &mut self.depth, &mut self.crown, &mut self.cheeks, &mut self.jaw, &mut self.chin, &mut self.point, &mut self.ears,
            &mut self.nose, &mut self.nose_y, &mut self.mouth, &mut self.mouth_y, &mut self.eye_gap, &mut self.eye_y,
            &mut self.eye_width, &mut self.eye_height, &mut self.eye_tilt, &mut self.lid, &mut c.peak, &mut c.top, &mut c.bottom, &mut c.inner, &mut c.outer,
            &mut self.iris_size, &mut self.pupil, &mut self.shine, &mut self.fold, &mut self.lash_size, &mut self.flick, band, wing, long, lower,
            &mut self.brow_size, &mut self.brow_y, &mut self.brow_tilt, &mut b.arch, &mut b.peak, &mut b.length, &mut b.inner, &mut b.outer, &mut b.corner, &mut self.tip,
        ]
    }

    /// The measures in the order of their limits.
    pub fn values(&self) -> [f64; 43] {
        let mut f = *self;
        f.slots().map(|x| *x)
    }

    /// The nearest good-looking face: every measure within its limits, no crowd of extreme ones at
    /// once, and the features clear of each other.
    pub fn settled(&self) -> Self {
        self.eased().filled().cleared()
    }

    /// Every measure within its limits, and no crowd of extreme ones at once.
    pub(crate) fn eased(&self) -> Self {
        let mut f = *self;
        let limits = f.limits();
        let mut slots = f.slots();
        for (x, l) in slots.iter_mut().zip(&limits) {
            **x = x.clamp(l.low, l.high);
        }
        // One measure may go all the way, and two; the more there are, the less of each.
        for (group, most) in [(HEAD, 1.40), (FEATURES, 1.60), (EYES, 1.50), (BROWS, 1.60)] {
            let way = |x: f64, l: &Limit| if x > l.home { (x - l.home) / (l.high - l.home).max(1e-9) } else { (x - l.home) / (l.home - l.low).max(1e-9) };
            let far = group.clone().map(|i| way(*slots[i], &limits[i]).powi(2)).sum::<f64>().sqrt();
            if far > most {
                for i in group {
                    *slots[i] = limits[i].home + (*slots[i] - limits[i].home) * most / far;
                }
            }
        }
        f
    }

    /// From the cheeks to the chin a face is full: what would make a hollow in its outline, or a
    /// knob of the chin, goes back until there is none.
    fn filled(&self) -> Self {
        let mut f = *self;
        let limits = f.limits();
        let bare = f.bare();
        let edge = Head::plain(&bare).outline();
        // As much as the finished faces of the cast have.
        let most = bare.hollow_along(&edge) + 0.0095;
        for _ in 0..12 {
            if f.hollow_along(&edge) <= most {
                break;
            }
            for (x, l) in [&mut f.cheeks, &mut f.jaw, &mut f.chin, &mut f.point].into_iter().zip(&limits[3..7]) {
                *x = l.home + (*x - l.home) * 0.87;
            }
        }
        f
    }

    /// The features clear of each other.
    pub(crate) fn cleared(&self) -> Self {
        let mut f = *self;
        // Lips keep clear of the nose and of the edge of the chin.
        let (lip, nose) = (mix(0.1345, 0.1565, f.kin), mix(0.232, 0.250, f.kin));
        let gap = (nose + 0.01 * f.nose_y) - (lip + 0.01 * f.mouth_y);
        let short = (0.082 - gap).max(0.0);
        f.nose_y += 50.0 * short;
        f.mouth_y -= 50.0 * short;
        let rest = lip + 0.01 * f.mouth_y + 0.075 * (f.chin - 1.0);
        f.mouth_y += 100.0 * (0.108 - rest).max(0.0);
        // An eye is never taller than round, small ones do not drift apart, and the brow lies over
        // the lashes.
        f.eye_height = f.eye_height.min(1.46 * f.eye_width);
        // A face that has large eyes of its own takes less of what a shape adds to them, and one with
        // narrow eyes less of what it takes away.
        if let Some(l) = Field::of(f.look, f.much, f.kin) {
            f.eye_width = f.eye_width.min((1.20 / l.eyes[0]).max(1.0));
            f.eye_height = f.eye_height.clamp((0.62 / l.eyes[1]).min(1.0), (1.42 / l.eyes[1]).max(1.0));
        }
        f.eye_gap = f.eye_gap.min(1.09 - 0.60 * (0.95 - f.eye_width).max(0.0));
        let [at, half] = eye(f.kin);
        let over = f.ink.map_or(0.030 * f.lash_size, |d| half[0] * f.lash_size * (f.lash_cut[0] * d.thick(0.5) + if d.bumps { 1.15 } else { 0.62 } * f.lash_cut[2] * d.tallest()));
        let lid = at[1] + half[1] * f.eye_height * (1.0 - 0.45 * f.lid) + over;
        let low = brows(f.look, f.kin).map_or_else(|| crate::kin::level(f.kin), |b| b.middle()) + 0.01 * f.brow_y - 0.0060 * f.brow_size;
        f.brow_y += 100.0 * (lid + 0.008 - low).clamp(0.0, 0.045);
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_face_is_left_alone_and_the_neck_always() {
        let plain = Bend::new(&Face { tip: 0.0, ..Default::default() });
        let odd = Bend::new(&Face { width: 1.08, depth: 0.9, crown: 1.09, jaw: 1.14, chin: 1.2, point: 0.0, mouth: 1.3, ..Default::default() });
        for i in 0..60 {
            let a = f64::from(i) / 60.0 * std::f64::consts::TAU;
            let p = v(0.36 * a.sin(), 0.5 + 0.4 * (3.0 * a).cos(), -0.33 + 0.4 * a.cos());
            assert_eq!((plain.skin(p), plain.hair(p)), (p, p));
            // Where the skin of the body begins nothing may move, or a gap would open.
            let ring = v(0.14 * a.sin(), -0.066, -0.39 + 0.145 * a.cos());
            assert!((odd.skin(ring) - ring).len() < 1e-12, "{ring:?}");
        }
    }

    #[test]
    fn no_measure_folds_the_skin() {
        // Neighbouring places keep their order: the field never squeezes a stretch to nothing.
        let all = Face::default().limits();
        for (i, l) in all.iter().enumerate().filter(|(i, _)| *i < 14 || *i == 42) {
            for x in [l.low, l.high] {
                let mut f = Face::default();
                *f.slots()[i] = x;
                let b = Bend::new(&f);
                for k in 0..4000 {
                    let r = |n: u32| f64::from((k * 7919 + n * 104_729) % 10_007) / 10_007.0;
                    let p = v(0.8 * r(1) - 0.4, 1.1 * r(2) - 0.05, 0.95 * r(3) - 0.80);
                    for d in [Vec3::X, Vec3::Y, Vec3::Z] {
                        let k = ((b.skin(p + d * 1e-4) - b.skin(p)) * 1e4).dot(d);
                        assert!((0.45..1.7).contains(&k), "{} {} = {x}: a stretch of {k:.2} at {p:?}", l.part, l.key);
                    }
                }
            }
        }
    }
}
