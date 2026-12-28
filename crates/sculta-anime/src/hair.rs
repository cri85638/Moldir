//! Hair as artists build it: a cap close to the skull and over it tapered locks that start at the
//! crown, follow the head, then fall. Each lock is made with the curve it hangs in and swings as
//! that curve: it is bound to a chain of bones that only bends it from there. Lengths are in head
//! heights, like the head.

use crate::mesh::Far;
use crate::head::Head;
use crate::mesh::{lookup, mix, ramp, smooth, spline3, v, Mesh};
use crate::paint::{deeper, edge, hash, lighter, mix3, noise, Image, Rgb};
use sculta_core::math::Vec3;
use std::f64::consts::PI;

mod drawn;
pub mod free;
mod plaits;
pub use drawn::{shown, Drawn, Strand};
pub use free::{Bounce, Comb, Form, Section, Tress};
pub use plaits::Plait;
use plaits::Plaited;

/// The rounded volume the hair lies on, a little larger than the skull.
pub(crate) const MID: Vec3 = Vec3 { x: 0.0, y: 0.60, z: -0.335 };
const RADII: [f64; 4] = [0.371, 0.402, 0.447, 0.441];
/// Head heights per unit of `d` below the widest line of the head.
const DROP: f64 = 0.5;

/// Where hair grows: over the forehead, in front of the ear, behind it and across the nape.
/// Degrees from the front, and the loop of the head.
const HAIRLINE: [[f64; 2]; 10] = [[0.0, 14.6], [28.0, 14.0], [44.0, 12.2], [58.0, 10.4], [78.0, 9.2], [94.0, 9.8], [106.0, 7.6], [122.0, 5.7], [145.0, 4.4], [180.0, 3.9]];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bangs {
    None,
    /// Even locks down to the brows.
    Straight,
    /// Combed to one side.
    Swept,
    /// Open in the middle.
    Parted,
    /// Separate sharp points of uneven length.
    Spiky,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tails {
    None,
    Twin,
    /// Twin tails low, resting on the shoulders.
    LowTwin,
    Pony,
    /// One tail at the nape.
    Low,
    /// The hair of the temples drawn to a small tail behind, the rest loose.
    HalfUp,
    Buns,
    /// Two in front of the shoulders.
    Front,
    /// One on the right temple.
    Side,
    /// A single bun at the nape with a braid round it.
    Bun,
    /// Braids coiled over the ears.
    Horns,
    /// Hair over the ears in nets of gold.
    Nets,
    /// Braids looped beside the cheeks.
    Temples,
    /// Braids looped from the nape to the ears.
    Loops,
    /// All drawn up under a braid that goes round the head.
    Crown,
}

/// What is done to the hair of the head before it falls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    Natural,
    /// Shorn at the sides and the nape, long on top.
    Under,
    /// Combed back from the brow.
    Slick,
    /// One straight edge all round above the ears, shorn below it.
    Bowl,
    /// The back of the head shorn, the rest combed forward.
    Norman,
    /// The crown shorn bare, a ring of hair round it.
    Tonsure,
}

/// Hair in parts that change on their own: fringe, sides, back, tied hair, and any extra locks.
/// Lengths are in head heights below the middle of the head.
#[derive(Debug, Clone)]
pub struct Hair {
    pub color: Rgb,
    /// Colour the tips fade to.
    pub tips: Rgb,
    /// Colours one after the other down the hair in place of the tips: height over the chin in head
    /// heights and the colour from there on, the highest first.
    pub dye: Vec<(f64, Rgb)>,
    /// Strength of the painted ring of light, 0 to 1.
    pub shine: f64,
    /// Extra room between skull and hair.
    pub volume: f64,
    pub bangs: Bangs,
    /// Length and width of the fringe locks, and degrees they are combed to the character's left.
    pub bang_length: f64,
    pub bang_width: f64,
    pub bang_sweep: f64,
    /// How far the locks beside the face fall, and how wide they are.
    pub sides: f64,
    pub side_width: f64,
    /// The back: 0.45 is a short cut, 0.75 a bob, 2.5 reaches the waist.
    pub back: f64,
    pub back_width: f64,
    pub tails: Tails,
    pub tail_length: f64,
    pub tail_width: f64,
    /// Up or down on the head, in head heights.
    pub tail_y: f64,
    /// A tail on the side sits on the left instead of the right.
    pub mirrored: bool,
    /// How far round to the back of the head it sits, 0 to 1.
    pub tail_back: f64,
    /// The band round tied hair, when it is not as the rest of the ribbons.
    pub tie: Option<Rgb>,
    /// 0 smooth and combed, 1 wild and spiky.
    pub spiky: f64,
    /// 0 all one length, 1 cut in steps that lie over each other like shingles.
    pub layers: f64,
    /// 0 locks end in points, 1 they are cut straight.
    pub blunt: f64,
    /// Degrees the parting and the fuller side are moved to the character's left.
    pub part: f64,
    /// Tips turn in (positive) or out (negative).
    pub curl: f64,
    /// Waves along long locks, 0 to 1.
    pub wave: f64,
    /// Ringlets, 0 to 1.
    pub curls: f64,
    /// Tails are plaited.
    pub braided: bool,
    /// Tails are wound with ribbon, or come out of a knot of hair instead of a tie.
    pub wrapped: bool,
    pub knotted: bool,
    /// Braids over the style, and their thickness.
    pub plaits: Vec<Plait>,
    pub plait_width: f64,
    /// A band of metal round the head, and the colour of all metal in the hair.
    pub fillet: bool,
    pub metal: Rgb,
    pub pearls: bool,
    pub cut: Cut,
    /// A single stray lock standing on the crown.
    pub ahoge: bool,
    pub seed: i64,
    /// The picture this hair is made after, and its locks.
    pub drawn: Option<Drawn>,
    pub strands: Vec<Strand>,
    pub extra: Vec<Extra>,
    /// Whether the locks of the style grow, or only the hair close to the head is left of it.
    pub own: bool,
    /// The head is looked at without it, so it throws no shade either.
    pub unseen: bool,
    /// Locks and groups of locks made by hand, and how they move.
    pub free: Vec<Tress>,
    pub combs: Vec<Comb>,
    pub bounce: Vec<Bounce>,
    /// Rings and sides of every lock against the usual, and most joints to swing on, for light files.
    pub detail: f64,
    pub most_joints: usize,
}

impl Default for Hair {
    fn default() -> Self {
        Self {
            color: crate::paint::hex(0x7a4a3a),
            tips: crate::paint::hex(0x9a6450),
            dye: Vec::new(),
            shine: 0.75,
            volume: 0.35,
            bangs: Bangs::Straight,
            bang_length: 1.0,
            bang_width: 1.0,
            bang_sweep: 0.0,
            sides: 0.66,
            side_width: 1.0,
            back: 0.66,
            back_width: 1.0,
            tails: Tails::None,
            tail_length: 1.8,
            tail_width: 1.0,
            mirrored: false, tail_back: 0.0, tie: None, tail_y: 0.0,
            spiky: 0.0,
            layers: 0.25,
            blunt: 0.0,
            part: 0.0,
            curl: 1.0,
            wave: 0.0,
            curls: 0.0,
            braided: false,
            wrapped: false,
            knotted: false,
            plaits: Vec::new(),
            plait_width: 1.0,
            fillet: false,
            metal: crate::paint::hex(0xd8a83c),
            pearls: false,
            cut: Cut::Natural,
            ahoge: false,
            seed: 1,
            drawn: None,
            strands: Vec::new(),
            extra: Vec::new(),
            own: true,
            unseen: false,
            free: Vec::new(),
            combs: Vec::new(),
            bounce: Vec::new(),
            detail: 1.0,
            most_joints: MOST_JOINTS,
        }
    }
}

/// One lock placed by hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extra {
    /// Degrees around the head at the forehead line, 0 front, 90 the character's left, 180 back.
    pub angle: f64,
    /// How far it falls below the middle of the head.
    pub length: f64,
    pub width: f64,
    /// Degrees it drifts sideways on its way down.
    pub sweep: f64,
    /// How far it stands off the hair below it.
    pub lift: f64,
    /// Its tip turns in (positive) or out (negative).
    pub curl: f64,
}

/// A lock: its middle line, the direction it faces and its size.
#[derive(Debug, Clone)]
struct Lock {
    path: Vec<Vec3>,
    /// How far along the lock each point lies, 0 to 1; none for even steps.
    steps: Vec<f64>,
    /// Distance from the crown at both ends, for the painted shine.
    d: [f64; 2],
    width: f64,
    thick: f64,
    /// Width along the lock at the root, relative to the widest place.
    root: f64,
    /// Where the lock starts to narrow, 0 to 1, and how wide it still is at the end.
    taper: f64,
    end: f64,
    id: i64,
    /// 0 lies under others and is darkest, 1 in the middle, 2 on top.
    layer: usize,
    zone: Zone,
    /// Swings with the lock of this number instead of a chain of its own.
    with: Option<i64>,
    /// Half the width at every point, where a picture gave it.
    wide: Vec<f64>,
    /// Its section, twist and colour, when it was made by hand.
    made: Option<std::rc::Rc<free::Made>>,
}

/// Where a lock grows, which decides how it moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Fringe,
    Side,
    Back,
    /// Wild hair standing off the crown.
    Spike,
    /// A single lock on the crown.
    Stray,
    Tail,
    /// Combed flat: it does not move.
    Fixed,
}

/// The curve a lock hangs in once it has left the head.
#[derive(Debug, Clone, Copy, Default)]
struct Fall {
    /// How far it stands out at its fullest place.
    bell: f64,
    /// How much of that the tip gives back: 1 all of it, more turns it in.
    tuck: f64,
    /// The tip turned out.
    flick: f64,
    /// Distance the whole lock moves backwards on its way down, negative forwards.
    back: f64,
    /// A bow to the character's left.
    bend: f64,
    /// Rise off the head before it falls.
    arch: f64,
}

/// How far the back of the head draws in below its widest line: height, share of the width there.
const NAPE: [[f64; 2]; 7] = [[-0.10, 0.36], [0.075, 0.44], [0.170, 0.58], [0.255, 0.75], [0.335, 0.88], [0.415, 0.955], [0.600, 1.0]];

/// Lengths of neighbouring locks. A rhythm of long, short and middling ones reads as cut hair,
/// equal ones as a brush.
const BEAT: [f64; 8] = [1.0, 0.84, 1.07, 0.91, 0.78, 1.03, 0.88, 0.97];
/// Their widths: few large ones lead, small ones fill in.
const WIDTHS: [f64; 8] = [1.25, 0.78, 1.05, 0.66, 1.30, 0.85, 1.10, 0.72];

/// A chain of joints for bones, from where a lock leaves the head to its tip.
#[derive(Debug, Clone)]
pub struct Chain {
    pub zone: Zone,
    pub joints: Vec<Vec3>,
    /// Half the thickness of the lock.
    pub thick: f64,
}

/// Bones all chains together may have: a file knows 255, the body takes seventy.
const MOST_JOINTS: usize = 184;

/// With what each point of a mesh swings: a chain, and how far along it.
pub type Swing = Vec<Option<(usize, f64)>>;

#[derive(Debug, Clone, Default)]
pub struct HairParts {
    pub hair: Mesh,
    /// Per vertex: which chain it swings with and how far along it is in joints, below 0 where it
    /// comes off the head, or none.
    pub swing: Swing,
    pub chains: Vec<Chain>,
    /// Ties and ribbons, metal, pearls; with what each point swings.
    pub trims: [(Mesh, Swing); 3],
    /// Locks with colours of their own, by the number of the colour.
    pub dyed: Vec<(Mesh, Swing)>,
}

fn rad(deg: f64) -> f64 {
    deg.to_radians()
}

impl Hair {
    /// Whether loose long hair lies over the ears, 0 to 1.
    pub fn over_ears(&self) -> f64 {
        if self.drawn.is_some() && self.hides_the_ears() {
            return 0.9;
        }
        if self.loose() && self.cut == Cut::Natural { crate::mesh::ramp(0.60, 0.95, self.back) } else { 0.0 }
    }

    /// Shorn hair: at the sides and the nape, or all over the back.
    fn shorn(&self, a: f64, d: f64) -> bool {
        match self.cut {
            Cut::Under | Cut::Bowl => d > 0.66,
            Cut::Norman => d > mix(0.84, 0.34, ramp(0.05, -0.55, a.cos())),
            _ => false,
        }
    }

    /// Whether the back of the hair falls free.
    fn loose(&self) -> bool {
        matches!(self.tails, Tails::None | Tails::HalfUp)
    }

    /// Point of the hair volume at angle `a` around the head (0 front, positive left), `d` from
    /// the crown (0) over the widest line (1) downwards, `lift` above the skull.
    fn shell(&self, a: f64, d: f64, lift: f64) -> Vec3 {
        // A crop is full on top and lies close from the temples down.
        let crop = (1.0 - ramp(0.46, 0.64, self.back)) * ramp(0.95, 0.45, self.spiky);
        let g = 0.012 + 0.045 * self.volume * mix(1.0, 0.30, crop * ramp(0.62, 1.05, d)) + 0.022 * crop * ramp(0.75, 0.30, d) + lift;
        let (s, c) = a.sin_cos();
        let rz = if c > 0.0 { RADII[2] } else { RADII[3] };
        let t = d.min(1.0) * PI / 2.0;
        // Hair stands highest over the crown, wild hair most of all.
        let up = self.drawn.as_ref().and_then(Drawn::top).map_or(RADII[1] + g + 0.020 + 0.055 * self.spiky + 0.010 * ramp(0.30, 0.0, d), |y| y - MID.y + lift);
        let y = if d <= 1.0 { up * t.cos() } else { -(d - 1.0) * DROP };
        // Short hair follows the back of the head into the nape, long hair falls clear of it.
        let hug = 0.94 - 0.80 * ramp(0.46, 0.64, self.back);
        let draw = mix(1.0, lookup(&NAPE, MID.y + y)[1], hug * ramp(0.30, -0.35, c));
        let out = t.sin() * if d > 1.0 { draw } else { 1.0 };
        let (x, z) = ((RADII[0] + g) * s * out, (rz + g) * c * out);
        // As wide as in the picture it is made after.
        let (x, z) = self.drawn.as_ref().map_or((x, z), |p| p.fitted(x, z, MID.y + y, [RADII[0], RADII[2], RADII[3]].map(|r| (r + g) * t.sin())));
        MID + v(x, y, z)
    }

    /// Angle around the head and distance from the crown of a point, as `shell` takes them.
    fn on_shell(&self, p: Vec3) -> (f64, f64) {
        let q = p - MID;
        let q = v(q.x / RADII[0], q.y / RADII[1], q.z / if q.z > 0.0 { RADII[2] } else { RADII[3] });
        (q.x.atan2(q.z), (q.y / q.len().max(1e-9)).clamp(-1.0, 1.0).acos() / (PI / 2.0))
    }

    fn rnd(&self, k: i64) -> f64 {
        hash(self.seed * 1009 + k) * 2.0 - 1.0
    }

    /// A lock lying on the volume from angle `a[0]` to `a[1]` and from `d[0]` to `d[1]`, then hanging
    /// in the curve `fall`. `hook` degrees bend its last stretch sideways.
    #[expect(clippy::too_many_arguments, reason = "the measures of one lock")]
    fn draped(&self, id: i64, a: [f64; 2], d: [f64; 2], lift: f64, width: f64, fall: Fall, hook: f64) -> Lock {
        // Long locks keep enough points for the round of the head.
        let round = ((1.15 - d[0]) / (d[1] - d[0])).clamp(0.0, 1.0);
        let (near, far) = if self.curls > 0.0 { (9, 7 + (self.curls * 34.0 * (d[1] - 0.7).clamp(0.35, 1.6)).round() as usize) } else if round > 0.80 { (18, 0) } else { (11, 12 + (self.wave.min(1.0) * 8.0).round() as usize) };
        let steps: Vec<f64> = if far == 0 { (0..near).map(|i| i as f64 / (near - 1) as f64).collect() } else { (0..near).map(|i| round * i as f64 / near as f64).chain((0..far).map(|i| mix(round, 1.0, i as f64 / (far - 1) as f64))).collect() };
        let long = ((d[1] - 1.0) * DROP).max(0.12);
        let path = steps
            .iter()
            .map(|t| {
                let t = *t;
                let k = mix(d[0], d[1], t);
                let ang = mix(a[0], a[1], t.raised(1.35)) + rad(hook) * ((t - 0.45) / 0.55).max(0.0).powi(2);
                // The root comes out from under its neighbours.
                let arch = fall.arch * (PI * (1.1 * t).min(1.0)).sin() * smooth(t * 2.6);
                let dive = mix(0.010, 0.034, ramp(0.06, 0.20, d[0]));
                let p = self.shell(ang, k, lift * smooth(t * 3.0) + arch - dive * (1.0 - smooth(t * 7.0)));
                let drop = (k - 1.0).max(0.0) * DROP;
                let u = drop / long;
                // Close at the neck, full further down, the tip in or out.
                let full = ramp(-0.12, 0.66, u) - ramp(-0.12, 0.66, 0.0);
                let out = fall.bell * full * (1.0 - fall.tuck * ramp(0.62, 1.0, u)) + fall.flick * ramp(0.74, 1.0, u).raised(1.4);
                let radial = v(ang.sin(), 0.0, ang.cos());
                let w = self.wave * 0.045 * (drop / DROP * 5.0 + a[0] * 1.6 + 0.5 * self.rnd(id + 11)).sin() * (drop / DROP).min(1.0);
                let side = v(ang.cos(), 0.0, -ang.sin());
                // Round and round, wider as it leaves the head.
                let (turn, coil) = ((k * DROP) * 27.0 + 6.3 * hash(id * 17 + 3), self.curls * 0.030 * ramp(0.10, 0.85, k) * (1.0 - 0.45 * ramp(0.85, 1.0, t)));
                let p = p + radial * (coil * turn.cos() + 0.6 * coil) + side * (coil * turn.sin());
                p + radial * (out + 0.6 * w) + side * (w + fall.bend * (PI * u * 1.25).sin()) - Vec3::Z * (fall.back * if fall.back < 0.0 { smooth(ramp(0.34, 0.88, drop)) } else { 1.05 * (1.0 - (-1.7 * drop).exp()) })
            })
            .collect();
        Lock { path, steps, d, width, thick: 0.30, root: 0.0, taper: 0.50, end: 0.0, id, layer: 2, zone: Zone::Back, with: None, wide: Vec::new(), made: None }
    }

    /// A lock with company: slimmer ones lie on it and part from it towards the tips, `n` of them,
    /// the first to the side `s`.
    #[expect(clippy::too_many_arguments, reason = "the measures of one lock")]
    fn clump(&self, out: &mut Vec<Lock>, id: i64, a: [f64; 2], d: [f64; 2], lift: f64, width: f64, fall: Fall, hook: f64, n: usize, s: f64, like: &dyn Fn(Lock) -> Lock) {
        out.push(like(self.draped(id, a, d, lift, width, fall, hook)));
        let main = out.last().map_or(0.5, |l| l.taper);
        if width < 0.045 || self.curls > 0.0 {
            return;
        }
        for i in 0..n as i64 {
            let k = id * 10 + 500 + i;
            let r = |j: i64| 0.5 + 0.5 * self.rnd(k * 7 + j);
            let s = s * if i % 2 == 0 { 1.0 } else { -1.0 };
            let turn = rad(mix(2.5, 5.0, r(1))) * s;
            let fall = Fall { bend: fall.bend + s * mix(0.008, 0.026, r(2)) * (1.0 - 0.7 * self.spiky), flick: fall.flick + mix(-0.02, 0.04, r(3)), ..fall };
            let len = d[0] + (d[1] - d[0]) * mix(0.80, 0.95, r(4));
            let child = like(self.draped(k, [a[0] + turn * 0.6, a[1] + turn * mix(1.0, 1.6, r(5))], [d[0], len], lift + mix(0.009, 0.015, r(6)), width * mix(0.34, 0.52, r(7)) * mix(1.0, 1.35, ramp(0.35, 0.6, self.spiky)), fall, hook + s * (3.0 + 6.0 * self.spiky)));
            out.push(Lock { taper: (main - 0.10).max(0.25), layer: (child.layer + 1).min(2), with: Some(id), end: 0.0, ..child });
        }
    }

    /// Fringe locks: angle at the root and at the tip in degrees, fall, half width, lift, hook, and
    /// how far from the crown the root lies. Each has one lock that leads, and gaps beside it.
    fn fringe(&self) -> Vec<[f64; 7]> {
        match self.bangs {
            Bangs::None => vec![],
            // Cut in one line, with narrow slits.
            Bangs::Straight if self.blunt > 0.5 => vec![
                [-46.0, -47.0, 0.128, 0.078, 0.012, 0.0, 0.02],
                [-29.0, -29.0, 0.118, 0.076, 0.022, 0.0, 0.02],
                [-12.0, -12.0, 0.124, 0.078, 0.012, 0.0, 0.02],
                [5.0, 5.0, 0.116, 0.074, 0.024, 0.0, 0.02],
                [21.0, 21.0, 0.126, 0.076, 0.012, 0.0, 0.02],
                [36.0, 37.0, 0.118, 0.074, 0.022, 0.0, 0.02],
                [49.0, 50.0, 0.132, 0.064, 0.012, 0.0, 0.02],
            ],
            // Soft and full, the longest lock between the eyes but not in the middle.
            Bangs::Straight => vec![
                [-49.0, -53.0, 0.265, 0.062, 0.012, -6.0, 0.02],
                [-35.0, -38.0, 0.172, 0.088, 0.026, 7.0, 0.02],
                [-20.0, -21.0, 0.114, 0.066, 0.012, 9.0, 0.02],
                [-4.0, -6.0, 0.222, 0.088, 0.032, 9.0, 0.02],
                [13.0, 15.0, 0.112, 0.062, 0.014, -8.0, 0.02],
                [27.0, 31.0, 0.170, 0.092, 0.028, -9.0, 0.02],
                [44.0, 49.0, 0.245, 0.066, 0.012, 6.0, 0.02],
                [-12.0, -16.0, 0.160, 0.017, 0.042, -11.0, 0.05],
                [20.0, 18.0, 0.156, 0.016, 0.042, 9.0, 0.05],
            ],
            // Thrown over from a parting on the right, in long arcs.
            Bangs::Swept => vec![
                [44.0, 57.0, 0.345, 0.070, 0.004, 5.0, 0.03],
                [22.0, 50.0, 0.290, 0.090, 0.018, 8.0, 0.04],
                [-2.0, 42.0, 0.235, 0.094, 0.030, 11.0, 0.08],
                [-18.0, 29.0, 0.188, 0.092, 0.016, 13.0, 0.20],
                [-21.0, 12.0, 0.150, 0.082, 0.032, 13.0, 0.38],
                [-21.0, -5.0, 0.172, 0.066, 0.018, 11.0, 0.46],
                [-44.0, -56.0, 0.330, 0.066, 0.004, -4.0, 0.03],
                [-27.0, -49.0, 0.270, 0.074, 0.016, -6.0, 0.10],
                [-23.0, -38.0, 0.185, 0.070, 0.030, -8.0, 0.34],
                [-21.0, 20.0, 0.168, 0.018, 0.046, 14.0, 0.34],
                [-22.0, -29.0, 0.166, 0.016, 0.044, -10.0, 0.42],
                [-21.0, 3.0, 0.190, 0.015, 0.044, 12.0, 0.45],
            ],
            // A curtain, open over the brow and long beside the cheeks.
            Bangs::Parted => vec![
                [46.0, 62.0, 0.460, 0.060, 0.006, 3.0, 0.03],
                [24.0, 52.0, 0.350, 0.084, 0.024, 7.0, 0.06],
                [5.0, 37.0, 0.215, 0.078, 0.014, 11.0, 0.32],
                [6.0, 22.0, 0.118, 0.060, 0.032, 15.0, 0.46],
                [-42.0, -60.0, 0.430, 0.062, 0.008, -3.0, 0.03],
                [-20.0, -50.0, 0.310, 0.086, 0.022, -8.0, 0.06],
                [3.0, -34.0, 0.190, 0.078, 0.012, -11.0, 0.32],
                [2.0, -18.0, 0.128, 0.056, 0.034, -14.0, 0.46],
                [2.0, -7.0, 0.205, 0.026, 0.042, -10.0, 0.40],
                [6.0, 13.0, 0.175, 0.016, 0.044, 9.0, 0.45],
            ],
            // Few large points of very different length.
            Bangs::Spiky => vec![
                [-51.0, -57.0, 0.285, 0.066, 0.012, -8.0, 0.02],
                [-33.0, -43.0, 0.150, 0.090, 0.034, -11.0, 0.02],
                [-15.0, -15.0, 0.240, 0.088, 0.016, 10.0, 0.02],
                [4.0, 10.0, 0.128, 0.084, 0.036, 12.0, 0.02],
                [19.0, 21.0, 0.226, 0.080, 0.018, -10.0, 0.02],
                [37.0, 47.0, 0.160, 0.084, 0.034, 10.0, 0.02],
                [53.0, 60.0, 0.275, 0.058, 0.012, 7.0, 0.02],
                [-5.0, -7.0, 0.225, 0.019, 0.046, -12.0, 0.05],
                [28.0, 35.0, 0.176, 0.019, 0.046, 11.0, 0.05],
            ],
        }
    }

    fn locks(&self, head: &Head) -> Vec<Lock> {
        let mut out = if self.own { self.grown(head) } else { Vec::new() };
        if let Some(d) = &self.drawn {
            // What the picture shows comes from the picture; the rest is made up in the same style.
            let keep: Vec<i64> = out.iter().filter(|l| l.with.is_none() && self.unseen(d, l)).map(|l| l.id).collect();
            out.retain(|l| keep.contains(&l.with.unwrap_or(l.id)));
            out.iter_mut().for_each(|l| l.path.iter_mut().for_each(|p| *p = d.held(*p)));
        }
        out.extend(self.strands());
        out.extend(self.by_hand());
        out
    }

    /// The locks of the style, made by its measures.
    fn grown(&self, head: &Head) -> Vec<Lock> {
        let mut out: Vec<Lock> = Vec::new();
        let end = |fall: f64| 1.0 + fall / DROP;
        let sp = self.spiky;
        let mut id = 0;
        let mut next = || {
            id += 1;
            id
        };
        let tied = !self.loose();
        // Loose long hair is full over the shoulder blades, a bob over the nape, a crop hugs it.
        let far = ramp(0.80, 1.35, self.back);
        let crop = 1.0 - ramp(0.46, 0.64, self.back);
        let full = (0.60 + 0.90 * self.volume) * mix(1.0, 0.25, crop);

        // Tousled hair: few broad locks below, so that the life is on top and not in frayed ends.
        let wild = ramp(0.35, 0.55, sp) * (1.0 - ramp(0.75, 1.0, sp));

        // Back. The lowest step has the full length and closes the outline; the steps above it are
        // shorter, fewer, fuller and lighter.
        let steps = if tied || !matches!(self.cut, Cut::Natural | Cut::Under) { 0 } else { 3 };
        let under = self.cut == Cut::Under;
        for step in if under { 1 } else { 0 }..steps {
            let count = if wild > 0.3 { [12, 8, 6][step] } else { [12, 10, 8][step] };
            let short = [1.0, mix(0.95, 0.88, self.layers), mix(0.86, 0.46, self.layers)][step];
            for i in 0..count {
                let k = next();
                let beat = (i + 3 * step + self.seed.rem_euclid(8) as usize) % 8;
                let f = (i as f64 + 0.5) / count as f64;
                let a = rad(if under { mix(54.0, 306.0, f) } else { mix(77.0, 283.0, f) }) + rad(3.0) * self.rnd(k) * (1.0 - self.blunt);
                let uneven = mix(mix(0.16, 1.0, self.layers.max(sp)), 0.08, self.blunt);
                // The hem hangs lowest in the middle.
                let arc = 1.0 - 0.10 * ramp(0.9, 2.0, self.back) * (2.0 * f - 1.0).powi(2);
                // A crop is cut round the ear.
                let arc = arc - 0.42 * crop * ramp(0.95, 0.45, sp) * ramp(0.62, 0.95, (2.0 * f - 1.0).abs());
                let len = self.back * short * arc * mix(1.0, BEAT[beat], uneven) * (1.0 + 0.02 * self.rnd(k + 50) * (1.0 - self.blunt));
                let len = if under { [0.02, -0.10][step - 1] + 0.05 * (BEAT[beat] - 0.92) * 3.0 } else { len };
                let lift = [-0.010 + 0.022 * wild, 0.014, 0.038][step] + 0.010 * sp;
                // The ones over the ears turn back, behind the shoulders.
                let deg = a.to_degrees();
                let behind = rad(0.72 * far * ((112.0 - deg).max(0.0) - (deg - 248.0).max(0.0)));
                let drift = rad((3.0 + 10.0 * sp) * self.rnd(k + 20) * (1.0 - self.blunt));
                // From behind the hair is wide, from the side it lies close to the back.
                let rear = ramp(-0.15, -0.85, a.cos()) * far;
                let lift = lift * mix(1.0, 0.80, rear);
                let fall = Fall {
                    bell: full.min(1.15) * mix([0.050, 0.105, 0.085][step], [0.120, 0.205, 0.175][step], far) * mix(1.0, 0.22, rear) * mix(1.0, 0.45, wild),
                    tuck: self.curl.max(0.0) * mix(1.0, [1.25, 1.0, 0.25][step], far) * mix(1.0, 0.45, self.blunt * far),
                    flick: -0.05 * self.curl.min(0.0) + 0.055 * sp * (0.7 + 0.3 * self.rnd(k + 90)) + [0.0, 0.0, 0.02][step] * (1.0 - self.blunt),
                    back: mix(0.03, mix(0.13, 0.015, rear), far) * (1.0 - crop),
                    bend: 0.024 * self.rnd(k + 60) * (1.0 - self.blunt) * (1.0 - 0.7 * sp),
                    arch: 0.0,
                };
                let w = [0.128, 0.124, 0.108][step] * mix(1.0, WIDTHS[beat], [0.2, 0.35, 0.35][step] * (1.0 - self.blunt)) * self.back_width * mix(1.0, 1.22, wild);
                // Roots lie spread over the top of the head: from one point hair looks like a cap.
                let root = [0.03, 0.03, 0.05][step] + [0.02, 0.05, 0.10][step] * hash(self.seed * 71 + k * 3 + 1);
                let taper = [0.60, 0.50, 0.40][step] + 0.06 * self.rnd(k + 70);
                let like = |l: Lock| Lock { layer: step, taper: mix(taper, 0.92, self.blunt), end: 0.55 * self.blunt, thick: mix(mix(0.34, 0.28, self.blunt), 0.52, wild), ..l };
                let company = if self.blunt > 0.5 { 0 } else { if sp > 0.35 { [0, 1, 0][step] } else { [0, 2, 1][step] } };
                self.clump(&mut out, k, [a, a + drift + behind], [root, end(len)], lift, w, fall, (4.0 + 12.0 * sp) * self.rnd(k + 30) * (1.0 - self.blunt), company, if i % 2 == 0 { 1.0 } else { -1.0 }, &like);
            }
        }
        // Behind the temple, over the top of the ear, where front and back part.
        if !tied && self.cut == Cut::Natural {
            for s in [1.0, -1.0] {
                for (deg, len, w) in [(75.0, mix(0.30, 0.80, far), mix(0.085, 0.110, far)), (84.0, mix(0.36, 0.86, far), mix(0.085, 0.120, far)), (96.0, mix(0.42, 0.90, far), mix(0.085, 0.120, far))] {
                    let k = next();
                    // Beside a straight cut they end level with it.
                    let len = mix(len * mix(1.0, 0.62, crop), self.sides * 0.99, self.blunt);
                    let l = self.draped(k, [rad(deg) * s, rad(deg + 5.0 * far) * s], [0.07, end(len)], -0.012, w, Fall { tuck: 1.0, bell: 0.01, back: 0.03 * far, ..Fall::default() }, 0.0);
                    out.push(Lock { layer: 0, taper: mix(0.55, 0.95, self.blunt), end: 0.86 * self.blunt, zone: if far > 0.5 { Zone::Back } else { Zone::Fixed }, ..l });
                }
            }
        }

        // Wild hair stands off the crown in a few large spikes, thrown over to one side: angle,
        // root, tip, reach, half width, turn.
        const SPIKES: [[f64; 6]; 10] = [
            [150.0, 0.08, 1.04, 0.165, 0.135, 17.0],
            [210.0, 0.07, 0.98, 0.190, 0.140, -10.0],
            [100.0, 0.10, 1.12, 0.120, 0.118, -13.0],
            [262.0, 0.10, 1.14, 0.130, 0.122, 17.0],
            [182.0, 0.09, 0.80, 0.120, 0.130, 24.0],
            [128.0, 0.10, 0.84, 0.090, 0.112, -18.0],
            [236.0, 0.10, 0.82, 0.105, 0.118, 21.0],
            [60.0, 0.10, 0.98, 0.060, 0.106, 15.0],
            [302.0, 0.10, 1.00, 0.070, 0.110, -13.0],
            [336.0, 0.12, 0.74, 0.045, 0.080, 22.0],
        ];
        if !tied && sp > 0.05 {
            let some = (SPIKES.len() as f64 * (0.45 + 0.55 * sp)).round() as usize;
            for [a, d0, d1, reach, w, turn] in SPIKES.into_iter().take(some) {
                let k = next();
                let (a, turn) = (rad(a + 7.0 * self.rnd(k)), rad(turn + 8.0 * self.rnd(k + 7)));
                let reach = reach * sp * (1.0 + 0.18 * self.rnd(k + 5));
                let path: Vec<Vec3> = (0..20)
                    .map(|j| {
                        let t = f64::from(j) / 19.0;
                        let p = self.shell(a + turn * t * t, mix(d0, d1, t), 0.034 * smooth(t * 3.0) - 0.040 * (1.0 - smooth(t * 6.0)));
                        let off = (p - MID).normalized();
                        p + (off + Vec3::Y * 0.06) * (reach * t.raised(2.4))
                    })
                    .collect();
                out.push(Lock { path, steps: Vec::new(), d: [d0, d1 + 0.05], width: w, thick: 0.34, root: 0.0, taper: 0.40, end: 0.0, id: k, layer: 2, zone: Zone::Spike, with: None, wide: Vec::new(), made: None });
            }
        }

        // Tousled: short locks thrown over each other on top, so that the crown is no smooth bowl.
        // Angle, root, tip, reach, half width, turn.
        const TUFTS: [[f64; 6]; 15] = [
            [14.0, 0.26, 0.84, 0.070, 0.080, 26.0],
            [-22.0, 0.20, 0.74, 0.090, 0.090, -24.0],
            [44.0, 0.16, 0.86, 0.100, 0.092, -22.0],
            [-54.0, 0.20, 0.92, 0.095, 0.092, 24.0],
            [84.0, 0.20, 0.74, 0.150, 0.092, 12.0],
            [-80.0, 0.16, 0.82, 0.160, 0.096, -14.0],
            [100.0, 0.18, 1.08, 0.140, 0.100, -12.0],
            [-104.0, 0.18, 1.12, 0.130, 0.100, 14.0],
            [136.0, 0.20, 0.80, 0.150, 0.100, 24.0],
            [-140.0, 0.16, 0.92, 0.155, 0.104, -24.0],
            [166.0, 0.14, 1.10, 0.130, 0.106, -20.0],
            [-168.0, 0.20, 0.72, 0.140, 0.096, 22.0],
            [30.0, 0.16, 0.56, 0.085, 0.074, -42.0],
            [-120.0, 0.16, 0.56, 0.100, 0.078, 38.0],
            [178.0, 0.16, 0.54, 0.095, 0.078, 30.0],
        ];
        if !tied && wild > 0.05 {
            for [a, d0, d1, reach, w, turn] in TUFTS {
                let k = next();
                let (a, turn) = (rad(a + 9.0 * self.rnd(k)), rad(turn + 9.0 * self.rnd(k + 7)));
                let reach = reach * wild * (1.0 + 0.20 * self.rnd(k + 5));
                let path: Vec<Vec3> = (0..16)
                    .map(|j| {
                        let t = f64::from(j) / 15.0;
                        let p = self.shell(a + turn * t.raised(1.5), mix(d0, d1, t), 0.026 * smooth(t * 3.0) - 0.040 * (1.0 - smooth(t * 5.0)));
                        p + (p - MID).normalized() * (reach * t.raised(2.3))
                    })
                    .collect();
                out.push(Lock { path, steps: Vec::new(), d: [d0, d1 + 0.05], width: w, thick: 0.36, root: 0.0, taper: 0.42, end: 0.0, id: k, layer: 2 - (k % 3 == 0) as usize, zone: Zone::Spike, with: None, wide: Vec::new(), made: None });
            }
        }

        // And below them, out of the side and the back: angle, root, tip, reach, half width, turn.
        const FLICKS: [[f64; 6]; 11] = [
            [86.0, 0.40, 1.34, 0.085, 0.082, 16.0],
            [-88.0, 0.44, 1.28, 0.095, 0.084, -18.0],
            [106.0, 0.52, 1.58, 0.115, 0.088, 15.0],
            [-110.0, 0.48, 1.62, 0.105, 0.090, -13.0],
            [124.0, 0.36, 1.26, 0.135, 0.092, -16.0],
            [-128.0, 0.40, 1.22, 0.125, 0.090, 18.0],
            [145.0, 0.52, 1.60, 0.110, 0.090, 14.0],
            [-148.0, 0.50, 1.54, 0.120, 0.092, -15.0],
            [168.0, 0.44, 1.32, 0.130, 0.092, 15.0],
            [-170.0, 0.56, 1.66, 0.100, 0.088, -12.0],
            [98.0, 0.30, 0.98, 0.125, 0.078, -20.0],
        ];
        if !tied && wild > 0.05 {
            for [a, d0, d1, reach, w, turn] in FLICKS {
                let k = next();
                let (a, turn) = (rad(a + 6.0 * self.rnd(k)), rad(turn + 6.0 * self.rnd(k + 7)));
                let reach = reach * wild * (1.0 + 0.20 * self.rnd(k + 5));
                let path: Vec<Vec3> = (0..16)
                    .map(|j| {
                        let t = f64::from(j) / 15.0;
                        let ang = a + turn * t.raised(1.5);
                        let p = self.shell(ang, mix(d0, d1, t), 0.036 * smooth(t * 2.5) - 0.036 * (1.0 - smooth(t * 5.0)));
                        p + v(ang.sin(), 0.10, ang.cos()) * (reach * t.raised(2.2))
                    })
                    .collect();
                out.push(Lock { path, steps: Vec::new(), d: [d0, d1], width: w, thick: 0.38, root: 0.0, taper: 0.40, end: 0.0, id: k, layer: 2 - (k % 3 == 0) as usize, zone: Zone::Spike, with: None, wide: Vec::new(), made: None });
            }
        }

        if self.cut == Cut::Slick && !tied && self.own {
            self.swept_back(head, &mut out, &mut next);
        }
        if matches!(self.cut, Cut::Bowl | Cut::Norman | Cut::Tonsure) && !tied {
            self.curtain(&mut out, &mut next);
            return out;
        }

        // Beside the face: one leading lock, a shorter one over it and a loose strand. The two
        // sides differ, as they do on people.
        for s in if self.cut == Cut::Natural && self.sides > 0.15 { &[1.0, -1.0][..] } else { &[] } {
            let s = *s;
            let k = next();
            let under = self.draped(k, [rad(52.0) * s, rad(57.0) * s], [0.07, end(0.235 + 0.02 * self.rnd(k))], 0.0, 0.070, Fall { bell: 0.02, tuck: 2.0, ..Fall::default() }, 0.0);
            out.push(Lock { layer: 0, zone: Zone::Fixed, ..under });
            let fuller = if s * (self.part + 1.0) > 0.0 { 1.0 } else { 0.0 };
            let long = ramp(0.5, 1.0, self.sides);
            for (deg, len, w, lift, layer) in [(mix(70.0, 64.0, self.blunt), 1.0, mix(0.084, 0.092, self.blunt), 0.006, 1), (58.0, mix(0.74, 0.86, fuller), 0.080, 0.020, 2), (51.0, mix(0.56, 0.48, fuller), 0.050, 0.030, 2)] {
                let k = next();
                // Loose strands have no place beside a straight cut.
                if (self.blunt > 0.5 && layer == 2) || (wild > 0.3 && w < 0.06) {
                    continue;
                }
                let l = self.sides * mix(len, 0.98, self.blunt) * (1.0 + 0.04 * self.rnd(k) * (1.0 - self.blunt));
                let a = rad(deg) * s;
                // Round the cheek, in at the chin, forward over the collar.
                let fall = Fall { bell: 0.075 * full.max(0.5) * (1.0 - self.blunt), tuck: 1.3 * self.curl.max(0.0), flick: -0.05 * self.curl.min(0.0) + 0.04 * sp, back: -0.12 * long * (1.0 - self.blunt), bend: -0.012 * s, arch: 0.0 };
                let like = |l: Lock| Lock { zone: Zone::Side, layer, taper: mix(0.46, 0.95, self.blunt), end: 0.86 * self.blunt, thick: mix(0.34, 0.46, self.blunt), ..l };
                self.clump(&mut out, k, [a * 0.94, a + 0.08 * s], [0.05 + 0.10 * hash(self.seed * 37 + k), end(l)], lift, w * self.side_width, fall, -4.0 * s * (1.0 - self.blunt), if self.blunt > 0.5 || wild > 0.3 || layer == 2 && w < 0.06 { 0 } else { 1 }, s, &like);
            }
        }

        // The fringe: a low row that closes it, and over it the shaped locks, each on an arch.
        // Only a straight one is cut straight: what is swept or parted ends in points.
        let cut = if self.bangs == Bangs::Straight { self.blunt } else { 0.0 };
        if cut <= 0.5 && matches!(self.bangs, Bangs::Straight | Bangs::Swept | Bangs::Spiky) {
            let lean = if self.bangs == Bangs::Swept { 9.0 } else { 0.0 } + self.bang_sweep;
            for [a, fall, w] in [[-47.0, 0.215, 0.076], [-31.0, 0.140, 0.080], [-15.0, 0.104, 0.082], [1.0, 0.096, 0.082], [17.0, 0.110, 0.082], [33.0, 0.150, 0.080], [48.0, 0.225, 0.074]] {
                let k = next();
                let fall = 0.104 + (fall - 0.104) * self.bang_length + 0.008 * self.rnd(k);
                let l = self.draped(k, [rad(a) * 0.9, rad(a * 1.12 + lean)], [0.10, end(fall)], -0.004, w * self.bang_width, Fall { bell: 0.012, arch: 0.010, ..Fall::default() }, 0.0);
                out.push(Lock { zone: Zone::Fringe, layer: usize::from(under), taper: 0.66, ..l });
            }
        }
        for [a0, a1, fall, w, lift, hook, root] in self.fringe() {
            let k = next();
            // Thrown over to one side it stays clear of the shorn one.
            let fall = if under && a1 < -30.0 { 0.02 + 0.10 * (fall - 0.15) } else { fall };
            let fall = (0.60 - 0.496) + (fall - (0.60 - 0.496)) * self.bang_length + 0.008 * self.rnd(k) * (1.0 - cut);
            // Moving the parting carries the roots with it and the tips half the way.
            let (a0, a1) = (a0 + self.part * ramp(0.05, 0.12, root), a1 + 0.35 * self.part * ramp(0.05, 0.12, root) + self.bang_sweep);
            let deep = if root < 0.06 { 0.01 + 0.07 * hash(self.seed * 53 + k * 7) } else { 0.0 };
            let taper = if self.bangs == Bangs::Spiky { 0.24 } else if w < 0.03 { 0.25 } else { 0.42 };
            let like = |l: Lock| Lock { zone: Zone::Fringe, taper: mix(taper, 0.95, cut), end: 0.90 * cut, thick: 0.36, layer: if lift < 0.020 { 1 } else { 2 }, ..l };
            let bow = Fall { bell: 0.020, tuck: 1.2, arch: 0.016 + 0.014 * self.volume, ..Fall::default() };
            let company = usize::from(w > 0.055 && cut <= 0.5);
            self.clump(&mut out, k, [rad(a0) * if root < 0.06 { 0.85 } else { 1.0 }, rad(a1)], [root + deep, end(fall)], lift, w * self.bang_width, bow, hook, company, if hook > 0.0 { 1.0 } else { -1.0 }, &like);
        }

        for x in &self.extra {
            let k = next();
            let zone = match x.angle.rem_euclid(360.0) { a if !(48.0..=312.0).contains(&a) => Zone::Fringe, a if !(80.0..=280.0).contains(&a) => Zone::Side, _ => Zone::Back };
            let l = self.draped(k, [rad(x.angle), rad(x.angle + x.sweep)], [0.06, end(x.length)], 0.020 + x.lift, x.width, Fall { bell: 0.05, tuck: x.curl, ..Fall::default() }, 0.0);
            out.push(Lock { zone, ..l });
        }

        if self.ahoge {
            let k = next();
            let y = 0.045 * self.volume;
            let bend = [v(-0.01, 0.99 + y, -0.30), v(0.0, 1.07 + y, -0.29), v(0.03, 1.135 + y, -0.24), v(0.09, 1.16 + y, -0.15), v(0.15, 1.14 + y, -0.07), v(0.185, 1.09 + y, -0.03)];
            let path: Vec<Vec3> = (0..14).map(|i| spline3(&bend, f64::from(i) / 13.0 * 5.0)).collect();
            out.push(Lock { path, steps: Vec::new(), d: [0.8, 1.3], width: 0.030, thick: 0.45, root: 0.5, taper: 0.30, end: 0.0, id: k, layer: 2, zone: Zone::Stray, with: None, wide: Vec::new(), made: None });
        }
        out
    }

    /// Hair cut to one edge round the head: a bowl, the long fringe of the Normans, or the ring
    /// round a shorn crown.
    fn curtain(&self, out: &mut Vec<Lock>, next: &mut dyn FnMut() -> i64) {
        // From the crown or the ring, and how far down at the front, the side and the back.
        let (root, falls, half) = match self.cut {
            Cut::Bowl => (0.03, [0.115, 0.115, 0.100], 180.0),
            Cut::Norman => (0.04, [0.150, 0.120, 0.010], 124.0),
            _ => (0.46, [0.075, 0.110, 0.170], 180.0),
        };
        for (step, count) in [(0usize, 24), (1, 22), (2, 18)] {
            for i in 0..count {
                let k = next();
                let f = (f64::from(i) + 0.5) / f64::from(count) * 2.0 - 1.0;
                let deg = f * half + 2.0 * self.rnd(k);
                let far = deg.abs();
                let fall = if far < 80.0 { mix(falls[0], falls[1], ramp(35.0, 80.0, far)) } else { mix(falls[1], falls[2], ramp(80.0, half, far)) };
                let beat = BEAT[((i + 3 * step as i32) % 8) as usize] - 0.93;
                let fall = fall - [0.0, 0.004, 0.030][step] + beat * mix([0.05, 0.09, 0.13][step], 0.012, self.blunt);
                let lift = [-0.006, 0.008, 0.022][step] - if self.cut == Cut::Tonsure { 0.010 } else { 0.0 };
                let start = root + [0.0, 0.02, 0.05][step] * (1.0 + hash(k * 5));
                let bow = Fall { bell: 0.030, tuck: 1.0 + self.curl.max(0.0), arch: if self.cut == Cut::Tonsure { 0.030 } else { 0.010 }, ..Fall::default() };
                let lean = (6.0 + 5.0 * self.spiky) * self.rnd(k + 3) * (1.0 - self.blunt);
                let l = self.draped(k, [rad(deg), rad(deg + lean)], [start, 1.0 + fall / DROP], lift, [0.082, 0.084, 0.080][step] * WIDTHS[((k * 3) % 8) as usize].clamp(0.8, 1.2), bow, lean);
                let zone = if far < 50.0 { Zone::Fringe } else if far < 85.0 { Zone::Side } else { Zone::Back };
                out.push(Lock { zone, layer: step.max(1), taper: mix(0.46, 0.94, self.blunt), end: 0.88 * self.blunt, thick: 0.32, ..l });
            }
        }
    }

    /// How high hair combed back stands over the brow.
    fn quiff(&self, a: f64, d: f64) -> f64 {
        if self.cut != Cut::Slick {
            return 0.0;
        }
        (0.030 + 0.060 * self.volume) * ramp(0.15, 0.80, a.cos()) * ramp(0.05, 0.40, d) * ramp(0.86, 0.60, d)
    }

    /// The way of hair combed back from the brow: `f` from -1 over 0 at the front to 1, `g` 0 at the
    /// hairline and 1 at the back of the head, from where it falls to `low`.
    fn back_way(&self, root: Vec3, f: f64, g: f64, low: f64, lift: f64) -> Vec3 {
        let from = (root - MID).normalized();
        let to = PI - f * rad(mix(62.0, 74.0, ramp(1.10, 0.55, self.back)));
        let top = (self.shell(to, 0.92, 0.0) - MID).normalized();
        let (a, d) = self.on_shell(MID + from.lerp(top, g.min(1.0)).normalized() * 0.45);
        // Past the back of the head it falls.
        let d = mix(d, low.max(d), ((g - 0.78) / 0.67).clamp(0.0, 1.0).raised(1.5));
        root.lerp(self.shell(a, d, lift + self.quiff(a, d)), smooth(g * 6.0))
    }

    /// Combed back from the brow over the top and round the sides, all of it in one sweep.
    fn slick(&self, parts: &mut HairParts, head: &Head) {
        let root = |deg: f64| head.at(rad(deg), lookup(&HAIRLINE, deg.abs())[1] - 0.12);
        let rim: Vec<Vec3> = (0..=90).map(|i| root(mix(-112.0, 112.0, f64::from(i) / 90.0))).collect();
        self.ridged(parts, &rim, 24, false, &|p0, at, t| {
            let p = self.back_way(p0, at * 2.0 - 1.0, t * 1.30, 1.18, 0.010);
            (p, v(p.x, (p.y - MID.y).max(0.0), p.z - MID.z).normalized())
        });
    }

    /// The loose ends of hair combed back: two rows of locks over the sweep, down to the nape.
    fn swept_back(&self, head: &Head, out: &mut Vec<Lock>, next: &mut dyn FnMut() -> i64) {
        for (row, count) in [(0usize, 15), (1, 9)] {
            for i in 0..count {
                let k = next();
                let f = (f64::from(i) + 0.5) / f64::from(count) * 2.0 - 1.0;
                let a0 = f * [104.0, 88.0][row] + 2.0 * self.rnd(k);
                let root = head.at(rad(a0), lookup(&HAIRLINE, a0.abs())[1] - 0.12);
                let far = ramp(0.8, 1.4, self.back);
                let low = 1.0 + (0.18 * (1.0 - far) + mix(0.42, 0.92, far) * self.back * mix(1.0, 0.82, f.abs()) * BEAT[((i + 3 * row as i32) % 8) as usize]) * [1.0, 0.70][row] / DROP;
                let start = [0.62, 0.46][row] + 0.10 * self.rnd(k + 3);
                let n = if far > 0.0 { 34 } else { 22 };
                let mut path: Vec<Vec3> = (0..n)
                    .map(|j| {
                        let t = f64::from(j) / f64::from(n - 1);
                        let p = self.back_way(root, f, mix(start, 1.45, t), low, [0.014, 0.024][row] - 0.050 * (1.0 - smooth(t * 3.2)));
                        let down = (MID.y - 0.1 - p.y).max(0.0);
                        let w = self.wave * 0.040 * (down * 9.0 + 1.7 * f64::from(i)).sin() * down.min(1.0);
                        let side = v(p.z - MID.z, 0.0, -p.x).normalized();
                        p + v(p.x, 0.0, p.z - MID.z).normalized() * (0.030 * ramp(0.80, 1.0, t) * -self.curl.min(0.0) + 0.5 * w - 0.12 * far * smooth(down)) + side * w
                    })
                    .collect();
                // It turns down in a round, not at an edge.
                for _ in 0..4 {
                    for j in 1..path.len() - 1 {
                        path[j] = path[j].lerp((path[j - 1] + path[j + 1]) * 0.5, 0.6);
                    }
                }
                let w = [mix(0.080, 0.130, far), mix(0.076, 0.112, far)][row] * WIDTHS[((k * 3) % 8) as usize].clamp(0.8, 1.15) * self.back_width;
                out.push(Lock { path, steps: Vec::new(), d: [0.62, low.max(1.2)], width: w, thick: mix(0.22, 0.30, far), root: 0.35, taper: 0.55, end: 0.0, id: k, layer: 1 + row, zone: Zone::Back, with: None, wide: Vec::new(), made: None });
            }
        }
        // Two strands that got away.
        for (a, sweep, w, len) in [(9.0, 24.0, 0.018, 0.17), (15.0, 40.0, 0.012, 0.22), (-13.0, -34.0, 0.014, 0.12)] {
            let k = next();
            let l = self.draped(k, [rad(a), rad(a + sweep)], [0.60, 1.0 + len / DROP], 0.040, w, Fall { bell: 0.008, tuck: 1.6, arch: 0.022, ..Fall::default() }, 10.0);
            out.push(Lock { zone: Zone::Fringe, taper: 0.30, thick: 0.45, ..l });
        }
    }

    /// How far the cap stands off the skull: tied hair is the cap, loose hair covers it.
    fn cap_lift(&self) -> f64 {
        if self.loose() { 0.010 } else { 0.022 + 0.030 * self.volume }
    }

    /// Fine short tufts along the hairline of the neck, where the hair above does not hide it.
    fn nape(&self, head: &Head) -> Vec<Lock> {
        if self.loose() && self.back > 0.60 || matches!(self.cut, Cut::Under | Cut::Bowl | Cut::Norman) {
            return vec![];
        }
        (0..17i64)
            .map(|i| {
                let k = 700 + i;
                let deg = mix(110.0, 250.0, i as f64 / 16.0) + 3.0 * self.rnd(k);
                let row = lookup(&HAIRLINE, 180.0 - (deg - 180.0).abs())[1];
                let long = 0.55 + 0.75 * (BEAT[(i % 8) as usize] - 0.6) + 0.15 * self.rnd(k + 40);
                let path: Vec<Vec3> = (0..10)
                    .map(|j| {
                        let t = f64::from(j) / 9.0;
                        let a = rad(deg + (deg - 180.0) * -0.10 * t + 5.0 * self.rnd(k + 20) * t * t);
                        let p = head.at(a, (row + 1.9 - (1.9 + long) * t).max(0.8));
                        p + v(p.x, 0.0, p.z - MID.z).normalized() * (0.010 * (PI * mix(0.15, 0.95, t)).sin() - 0.018 * (1.0 - smooth(t * 3.0)))
                    })
                    .collect();
                Lock { path, steps: Vec::new(), d: [1.0, 1.5], width: 0.034 + 0.008 * self.rnd(k + 60), thick: 0.22, root: 0.60, taper: 0.46, end: 0.0, id: k, layer: 1, zone: Zone::Fixed, with: None, wide: Vec::new(), made: None }
            })
            .collect()
    }

    /// Hair combed to a knot: one ridged surface from the hairline to where it is drawn to, over the
    /// whole head, or over the half on the side `s` with a clean parting from the brow to the nape.
    fn combed(&self, parts: &mut HairParts, head: &Head, knot: Vec3, s: Option<f64>) {
        let low = knot.y < 0.45;
        // To a low knot from a line without the dip of the temples, or the locks in front of the
        // ear would cross those behind it.
        const EVEN: [[f64; 2]; 6] = [[0.0, 14.5], [44.0, 12.15], [62.0, 10.9], [94.0, 10.3], [110.0, 8.0], [180.0, 3.9]];
        let line = |deg: f64| {
            let deg = 180.0 - (deg.rem_euclid(360.0) - 180.0).abs();
            let row = lookup(&HAIRLINE, deg)[1] - 0.10;
            // Over shorn sides only the hair on top is there to comb.
            const TOP: [[f64; 2]; 5] = [[0.0, 14.5], [40.0, 14.3], [90.0, 13.9], [130.0, 13.2], [180.0, 12.8]];
            if self.cut == Cut::Under {
                return row.max(lookup(&TOP, deg)[1]);
            }
            match self.tails {
                // Over the ear on the way to the temple.
                Tails::Temples | Tails::Nets => row + 1.3 * ramp(78.0, 92.0, deg) * ramp(114.0, 100.0, deg),
                _ if low => row.max(lookup(&EVEN, deg)[1]),
                _ => row,
            }
        };
        let side = s.unwrap_or(1.0);
        let around = if s.is_some() { 180.0 } else { 360.0 };
        let mut rim: Vec<Vec3> = (0..=90).map(|i| f64::from(i) / 90.0 * around * side).map(|deg| head.at(rad(deg), line(deg))).collect();
        let cap = self.cap_lift() + if matches!(self.tails, Tails::LowTwin | Tails::Low) { 0.020 } else { 0.010 };
        if s.is_some() {
            // Up the back and over the crown to the brow, on the cap.
            let (nape, brow) = (line(180.0), line(0.0));
            let up = |r: f64, deg: f64| {
                let p = head.at(rad(deg), r);
                let out = v(0.0, (p.y - 0.45).max(0.0), p.z + 0.335).normalized();
                v(0.0, p.y, p.z) + out * (cap * 0.55) - Vec3::X * (0.004 * side)
            };
            rim.extend((1..=24).map(|i| up(mix(nape, 18.9, f64::from(i) / 24.0), 180.0)));
            rim.extend((0..=8).map(|i| up(mix(18.9, brow, f64::from(i) / 8.0), 0.0)));
        }
        let to = (knot - MID).normalized();
        let reach = (knot - MID).len();
        let skin = Skin::new(head);
        self.ridged(parts, &rim, 14, side < 0.0, &|p0: Vec3, _: f64, t: f64| {
            let p0 = p0 - MID;
            // To a low knot it goes round above the ear, not across it.
            let over = if low { 1.5 * ramp(0.75, -0.45, p0.normalized().dot(to)) * ramp(1.0, 0.15, p0.normalized().y) } else { 0.0 };
            let sx = if s.is_some() { side } else { (p0.x / 0.20).clamp(-1.0, 1.0) };
            let dir = (p0.normalized().lerp(to, t) + v(0.66 * sx, 0.42 + 1.1 * (1.0 - sx.abs()), -0.35) * (over * 2.0 * t * (1.0 - t))).normalized();
            // As far out as the skull is on the way, a little fuller in the middle.
            let depth = RADII[if dir.z > 0.0 { 2 } else { 3 }];
            let skull = 1.0 / ((dir.x / RADII[0]).powi(2) + (dir.y / RADII[1]).powi(2) + (dir.z / depth).powi(2)).sqrt();
            let r = mix(p0.len(), skull, ramp(0.0, 0.45, t)).max(mix(p0.len(), reach, t).min(skull));
            let r = r + mix(-0.006, cap, smooth(t * 4.0));
            // Down there the skull is no ball any more: over the skin all the way, and out to the knot.
            let r = r.max(skin.radius(dir) + mix(-0.002, if low { 0.026 } else { 0.018 }, smooth(t * 9.0)));
            let r = if low { r.max(reach * ramp(0.45, 1.0, t)) } else { r };
            (MID + dir * r, dir)
        });
    }

    /// Combed hair as one surface with a groove between the locks: from the line `rim` along the
    /// way `lead` gives for a point of it, its place on the line and how far along, with the
    /// direction that faces out.
    fn ridged(&self, parts: &mut HairParts, rim: &[Vec3], steps: usize, flip: bool, lead: &dyn Fn(Vec3, f64, f64) -> (Vec3, Vec3)) {
        // Columns to a lock.
        const EACH: usize = 6;
        let far = even_table(rim);
        let long: f64 = rim.windows(2).map(|w| (w[1] - w[0]).len()).sum();
        let locks = (long / 0.100).round() as usize;
        // Locks of uneven width, each with its columns.
        let wide: Vec<f64> = (0..locks as i64).map(|i| 0.62 + 0.76 * hash(self.seed * 91 + i * 7)).collect();
        let all: f64 = wide.iter().sum();
        let mut places = Vec::new();
        let mut from = 0.0;
        for (i, w) in wide.iter().enumerate() {
            // Both edges, so that the picture can jump from one lock to the next.
            places.extend((0..=EACH).map(|k| (i, k as f64 / EACH as f64, ((from + w * k as f64 / EACH as f64) / all).min(1.0))));
            from += w;
        }
        let rows: Vec<Vec<Vec3>> = (0..steps)
            .map(|j| {
                let t = j as f64 / (steps - 1) as f64;
                // How wide each lock is by now: where they run together the grooves get shallow.
                let now: Vec<f64> = (0..locks).map(|i| (lead(along(rim, &far, places[i * (EACH + 1)].2), places[i * (EACH + 1)].2, t).0 - lead(along(rim, &far, places[i * (EACH + 1) + EACH].2), places[i * (EACH + 1) + EACH].2, t).0).len()).collect();
                let col = |(i, x, at): &(usize, f64, f64)| {
                    let (p, out) = lead(along(rim, &far, *at), *at, t);
                    // Rounded locks with grooves between them, deepest half way.
                    let round = (4.0 * x * (1.0 - x)).raised(0.55);
                    p + out * ((0.017 + 0.007 * hash(*i as i64 * 13 + 5)).min(0.30 * now[*i]) * (round - 0.75) * (PI * mix(0.12, 0.80, t)).sin())
                };
                places.iter().map(col).collect()
            })
            .collect();
        // Rows run upwards and to the viewer's right when seen from outside.
        let rows: Vec<Vec<Vec3>> = if flip { rows.into_iter().map(|r| r.into_iter().rev().collect()).collect() } else { rows };
        let n = places.len();
        let m = Mesh::grid(&rows, |j, i| {
            let (lock, x, _) = places[if flip { n - 1 - i } else { i }];
            let strip = 1 + (lock * 5 + lock / 7) % 7;
            let (_, d) = self.on_shell(rows[j][i]);
            [((strip as f64 + 0.03 + 0.94 * x) / 8.0) as f32, shine_v(d.min(1.15)) as f32]
        });
        parts.swing.extend(m.pos.iter().map(|_| None));
        parts.hair.append(&m);
    }

    /// Tied hair: bundles of locks from a knot, each bundle on a chain that can swing.
    fn tails(&self, parts: &mut HairParts, head: &Head, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) {
        let len = self.tail_length;
        // Knot, way out of the head, sideways reach of the fall.
        let up = self.tail_y;
        let knots: Vec<(Vec3, Vec3)> = match self.tails {
            Tails::None => vec![],
            Tails::Twin => [1.0, -1.0].map(|s| (v(0.335 * s, 0.80 + up, -0.40), v(0.90 * s, 0.40, -0.25))).to_vec(),
            Tails::LowTwin => [1.0, -1.0].map(|s| (v(0.232 * s, 0.215 + up, -0.565), v(0.62 * s, -0.62, 0.20))).to_vec(),
            Tails::Pony => vec![(v(0.0, 0.86 + up, -0.735), v(0.0, 0.42, -0.95))],
            Tails::Low => vec![(v(0.0, 0.250 + up, -0.690), v(0.0, -0.45, -0.80))],
            Tails::HalfUp => vec![(self.shell(PI, 0.70, 0.030) + Vec3::Y * up, v(0.0, 0.10, -0.95))],
            Tails::Front => [1.0, -1.0].map(|s| (v(0.240 * s, 0.225 + up, -0.555), v(0.62 * s, -0.62, 0.20))).to_vec(),
            Tails::Side => { let (s, b) = (if self.mirrored { 1.0 } else { -1.0 }, self.tail_back); vec![(v(0.305 * s * (1.0 - 0.35 * b * b), 0.875 + up, -0.250 - 0.36 * b), v(0.80 * s * (1.0 - 0.45 * b), 0.42, 0.16 - 0.90 * b))] },
            Tails::Bun => {
                let c = v(0.0, 0.290 + up, -0.745);
                self.combed(parts, head, v(0.0, 0.290 + up, -0.660), None);
                self.bun(parts, c, 0.118 * self.tail_width, 0.0);
                let ring: Vec<Vec3> = (0..=48).map(|i| { let (s, q) = (f64::from(i) / 48.0 * 2.0 * PI).sin_cos(); c + v(0.122 * s, 0.116 * q, -0.018 + 0.03 * q) * self.tail_width }).collect();
                self.plait(parts, &ring, &Plaited { chain: None, size: 0.72 * self.tail_width, thin: 1.0, tuft: 0.0, closed: true, drawn: &[], d: [1.0, 1.15], id: 460, out: &|p| (p - c).normalized() - Vec3::Z * 0.9 });
                return;
            }
            Tails::Crown => {
                self.combed(parts, head, v(0.0, 0.985, -0.40), None);
                return;
            }
            Tails::Horns | Tails::Nets | Tails::Temples | Tails::Loops => {
                for s in [1.0, -1.0] {
                    let knot = match self.tails {
                        Tails::Horns => v(0.345 * s, 0.50 + up, -0.320),
                        Tails::Nets => v(0.335 * s, 0.56 + up, -0.260),
                        Tails::Temples => v(0.335 * s, 0.70 + up, -0.180),
                        _ => v(0.232 * s, 0.235, -0.565),
                    };
                    self.combed(parts, head, knot, Some(s));
                    self.at_the_ears(parts, knot, s, 460 + 40 * i64::from(s > 0.0));
                }
                return;
            }
            Tails::Buns => {
                for s in [1.0, -1.0] {
                    let knot = v(0.262 * s, 0.985 + 0.045 * self.volume + up, -0.335);
                    self.combed(parts, head, knot - Vec3::Y * 0.05, Some(s));
                    self.bun(parts, v(0.262 * s, 0.985 + 0.045 * self.volume + up, -0.335), 0.140 * self.tail_width, s);
                }
                return;
            }
        };
        for (side, (knot, out)) in knots.into_iter().enumerate() {
            if self.tails == Tails::HalfUp {
                self.half_up(parts, clear);
            } else {
                self.combed(parts, head, knot - out.normalized() * 0.03, matches!(self.tails, Tails::Twin | Tails::LowTwin | Tails::Front).then_some(out.x.signum()));
            }
            let out = out.normalized();
            let reach = 0.19;
            let level = v(out.x, 0.0, out.z).normalized();
            let line: Vec<Vec3> = if matches!(self.tails, Tails::Low | Tails::HalfUp) {
                // Down the back, close to what lies below.
                let off = if self.tails == Tails::Low { [0.060, 0.075, 0.070, 0.055, 0.060] } else { [0.085, 0.115, 0.095, 0.075, 0.090] };
                let mut line = vec![knot - out * 0.05, knot + out * 0.05];
                line.extend([0.06, 0.24, 0.48, 0.74, 1.0].iter().zip(off).map(|(f, o)| knot + level * o - Vec3::Y * (f * len)));
                line
            } else if self.tails == Tails::Front {
                // Forward under the ear and down over the chest.
                let s = out.x.signum();
                let at = |x: f64, down: f64, z: f64| v(x * s, knot.y - down, z);
                vec![knot - out * 0.05, knot + out * 0.05, at(0.330, 0.10, -0.440), at(0.352, 0.10 + 0.14 * len, -0.280), at(0.335, 0.06 + 0.42 * len, -0.140), at(0.300, 0.03 + 0.70 * len, -0.100), at(0.290, len, -0.090)]
            } else if self.tails == Tails::LowTwin {
                // Down at once and forward over the shoulder.
                vec![
                    knot - out * 0.05,
                    knot + out * 0.05,
                    knot + level * 0.075 + v(0.0, -0.10 * len, 0.02),
                    knot + level * 0.115 + v(0.0, -0.28 * len, 0.06),
                    knot + level * 0.120 + v(0.0, -0.50 * len, 0.10),
                    knot + level * 0.080 + v(0.0, -0.75 * len, 0.13),
                    knot + level * 0.105 + v(0.0, -len, 0.15),
                ]
            } else {
                // Up and out of the knot, over in an arc, and down in a long S.
                vec![
                    knot - out * 0.05,
                    knot + out * 0.06,
                    knot + level * (reach * 0.95) + v(0.0, 0.040, 0.0),
                    knot + level * (reach * 1.42) + v(0.0, -0.14 * len, 0.0),
                    knot + level * (reach * 1.50) + v(0.0, -0.40 * len, 0.0),
                    knot + level * (reach * 0.98) + v(0.0, -0.70 * len, 0.0),
                    knot + level * (reach * 1.35) + v(0.0, -len, 0.0),
                ]
            };
            let n = {
                // Even steps along the line, more of them for a longer tail.
                let fine: Vec<Vec3> = (10..=60).map(|i| clear(spline3(&line, f64::from(i) / 10.0), line[4].z > MID.z + 0.08, false)).collect();
                parts.chains.push(Chain { zone: Zone::Tail, joints: even(&fine, (4.0 + 1.5 * len).round().clamp(4.0, 9.0) as usize), thick: 0.085 * self.tail_width });
                parts.chains.len() - 1
            };
            let id = 460 + 40 * side as i64;
            // On the temple the knot is all, with a tuft that got away.
            let slim: f64 = if self.tails == Tails::Side && self.knotted { 0.42 } else { 1.0 };
            let ends = |parts: &mut HairParts, r: f64, thick: f64| {
                if self.knotted {
                    self.knot(parts, knot + out * 0.020, out, 0.105 / slim.sqrt() * self.tail_width);
                } else {
                    parts.tie(&torus(knot + out * 0.040, out, r, thick), None);
                }
            };
            if self.braided || self.wrapped {
                let fine: Vec<Vec3> = (6..=60).map(|i| clear(spline3(&line, f64::from(i) / 10.0), line[4].z > MID.z + 0.08, false)).collect();
                if self.braided {
                    let drawn = if self.wrapped { Self::drawn(&fine) } else { vec![] };
                    self.plait(parts, &fine, &Plaited { chain: Some(n), size: 0.98 * self.tail_width, thin: 0.66, tuft: 0.20, closed: false, drawn: &drawn, d: [1.05, 1.05 + len / DROP], id, out: &plaits::level_out });
                    Self::bands(parts, &fine, n, 0.98 * self.tail_width, 0.66, &drawn);
                } else {
                    self.wound(parts, &fine, n, id);
                }
                let r = 0.016 + 0.046 * self.tail_width;
                if !self.knotted {
                    self.gathered(parts, knot + out * 0.030, out, r);
                }
                ends(parts, r, 0.019);
                continue;
            }
            self.bundle(parts, &line, n, 460 + 20 * side as i64, out, len, self.tail_width, slim, clear);
            // The tie, a ring around the knot.
            ends(parts, 0.066 + 0.022 * self.tail_width, 0.028);
        }
    }

    /// Loose hair out of a tie, along a line of seven points.
    #[expect(clippy::too_many_arguments, reason = "the measures of one bundle")]
    fn bundle(&self, parts: &mut HairParts, line: &[Vec3], n: usize, id: i64, out: Vec3, len: f64, width: f64, slim: f64, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) {
        let across = if out.x.abs() < 0.1 { Vec3::X } else { Vec3::Z };
        // A few broad locks laid round the tail like petals, each with a hollow that follows its round,
        // slimmer ones over the gaps between them, a core that closes it and two strands that got away:
        // turn, length, width, distance from the middle, thickness.
        const TAIL: [[f64; 5]; 14] = [
            [0.02, 0.98, 1.62, 1.00, 0.30], [0.22, 0.84, 1.40, 1.02, 0.30], [0.41, 1.03, 1.66, 1.00, 0.30], [0.61, 0.78, 1.45, 1.02, 0.30], [0.81, 0.93, 1.56, 1.00, 0.30],
            [0.12, 0.70, 0.86, 1.13, 0.40], [0.52, 0.90, 0.92, 1.12, 0.40], [0.71, 1.00, 0.80, 1.13, 0.40], [0.93, 0.62, 0.74, 1.14, 0.40], [0.31, 0.95, 0.72, 1.14, 0.40],
            [0.10, 1.07, 1.35, 0.40, 0.62], [0.60, 1.00, 1.35, 0.40, 0.62],
            [0.27, 1.05, 0.30, 1.30, 0.62], [0.77, 0.86, 0.26, 1.34, 0.62],
        ];
        for (i, [around, l, wide, away, thick]) in TAIL.into_iter().enumerate() {
            let k = id + i as i64;
            // Beside a wide tail from a picture a loose strand would swing out in front of the shoulder.
            let away = if self.drawn.is_some() { away.min(1.05) } else { away };
            let spread = 0.076 * away * slim * width;
            let l = l * (1.0 + 0.05 * self.rnd(k));
            let steps: Vec<f64> = (0..24).map(|j| (f64::from(j) / 23.0).raised(1.30)).collect();
            let path: Vec<Vec3> = steps
                .iter()
                .map(|f| {
                    let f = *f;
                    let t = (around + 0.16 * f) * 2.0 * PI;
                    // Round about the line, wherever it leads.
                    let way = (spline3(line, f * 6.0 + 0.05) - spline3(line, f * 6.0 - 0.05)).normalized();
                    let off = across * (t.cos() * spread) + way.cross(across).normalized() * (t.sin() * spread);
                    let p = spline3(line, f * 6.0 * l.min(1.0)) - Vec3::Y * (len * (l - 1.0).max(0.0) * f.powi(4));
                    // Tight at the knot, fullest above the middle, then drawn together.
                    let open = 0.20 + 1.15 * ramp(0.13, 0.42, f) * (1.0 - 0.72 * ramp(0.50, 1.0, f));
                    let w = self.wave * 0.055 * (f * 9.0 + 0.5 * i as f64).sin() * ramp(0.2, 0.6, f);
                    // Tips part, each its own way.
                    let part = off * (0.55 * ramp(0.72, 1.0, f).raised(1.6)) + across * (0.034 * self.rnd(k + 9) * ramp(0.60, 1.0, f).raised(1.4));
                    p + off * open + part + across * w - out * (self.curl * 0.10 * ramp(0.7, 1.0, f))
                })
                .collect();
            let broad = thick < 0.35;
            let (full, taper) = (0.070 * wide * slim * width, if broad { 0.52 } else { 0.46 });
            // Gathered by the tie they are narrow, and spread below it.
            let wide: Vec<f64> = steps.iter().map(|f| full * mix(0.26, 1.0, smooth((f - 0.14) / 0.26)) * (1.0 - ((f - taper) / (1.0 - taper)).max(0.0).raised(1.45)).max(0.015)).collect();
            self.add(parts, &Lock { path, steps, d: [0.62, 1.0 + len * l.min(1.0) / DROP], width: full, thick, root: 0.24, taper, end: 0.0, id: k, layer: if away < 0.5 { 0 } else if broad { 1 + usize::from(i % 2 == 0) } else { 2 }, zone: Zone::Tail, with: None, wide, made: None }, Some(n), clear);
        }
    }

    /// The temples drawn back over the loose hair to the knot behind, and the crown with them.
    fn half_up(&self, parts: &mut HairParts, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) {
        const FROM: [[f64; 3]; 7] = [[50.0, 0.74, 0.070], [60.0, 0.84, 0.066], [72.0, 0.90, 0.070], [70.0, 0.62, 0.080], [96.0, 0.46, 0.086], [128.0, 0.34, 0.090], [160.0, 0.26, 0.090]];
        for s in [1.0, -1.0] {
            for (i, [deg, d0, w]) in FROM.into_iter().enumerate() {
                let k = 640 + 10 * i as i64 + i64::from(s > 0.0);
                let path: Vec<Vec3> = (0..18)
                    .map(|j| {
                        let t = f64::from(j) / 17.0;
                        let a = rad(mix(deg, 180.0, t.raised(0.92))) * s;
                        // A little sag on the way, and up to the knot.
                        let d = mix(d0, 0.70, smooth(t)) + 0.05 * (PI * t).sin() * ramp(0.5, 0.9, d0);
                        self.shell(a, d, mix(if i > 3 { 0.012 } else { 0.028 }, 0.046, smooth(t)) + 0.004 * (i % 2) as f64 - 0.050 * (1.0 - smooth(t * 5.0)))
                    })
                    .collect();
                self.add(parts, &Lock { path, steps: Vec::new(), d: [d0, 0.72], width: w, thick: 0.26, root: 0.55, taper: 0.45, end: 0.42, id: k, layer: 1 + i % 2, zone: Zone::Fixed, with: None, wide: Vec::new(), made: None }, None, clear);
            }
        }
    }

    /// A ball of coiled hair: grooves spiral from its foot to the top.
    fn bun(&self, parts: &mut HairParts, c: Vec3, r: f64, s: f64) {
        let rows: Vec<Vec<Vec3>> = (0..=16)
            .map(|j| {
                let up = PI * (f64::from(j) / 16.0 - 0.5);
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI;
                        let coil = (a * 2.0 + s * up * 3.4).sin().abs().raised(0.55);
                        let k = r * (1.0 - 0.13 * (1.0 - coil) * up.cos());
                        c + v(k * up.cos() * a.sin(), k * 0.90 * up.sin(), k * up.cos() * a.cos())
                    })
                    .collect()
            })
            .collect();
        let m = Mesh::grid(&rows, |j, i| [(i as f64 / 40.0 + j as f64 * 0.012) as f32, shine_v(0.95 - 0.045 * j as f64) as f32]);
        parts.swing.extend(m.pos.iter().map(|_| None));
        parts.hair.append(&m);
        if s != 0.0 {
            parts.tie(&torus(c - v(0.03 * s, r * 0.80, 0.0), v(0.15 * s, 1.0, 0.0).normalized(), 0.100, 0.022), None);
        }
    }

    /// Sweep a leaf-shaped section along the lock.
    fn add(&self, parts: &mut HairParts, l: &Lock, chain: Option<usize>, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) {
        // Ringlets turn all the way: they do with fewer for every turn.
        let l = l.turned(if self.curls > 0.0 { 19.0 } else if l.with.is_some() || l.layer == 0 { 11.0 } else { 7.0 });
        if self.detail < 1.0 && l.path.len() > 4 {
            return Self { detail: 1.0, ..Self::default() }.add_plain(parts, &l.thinned(self.detail), chain, clear, self.detail < 0.75);
        }
        self.add_plain(parts, &l, chain, clear, false);
    }

    /// `few` takes fewer sides for all locks.
    fn add_plain(&self, parts: &mut HairParts, l: &Lock, chain: Option<usize>, clear: &dyn Fn(Vec3, bool, bool) -> Vec3, few: bool) {
        // Across and outwards, as shares of half the width; the outside is rounder.
        const FULL: [[f64; 2]; 8] = [[1.0, 0.0], [0.72, 0.62], [0.26, 0.95], [-0.26, 0.95], [-0.72, 0.62], [-1.0, 0.0], [-0.45, -0.35], [0.45, -0.35]];
        const LEAN: [[f64; 2]; 5] = [[1.0, 0.0], [0.45, 0.85], [-0.45, 0.85], [-1.0, 0.0], [0.0, -0.35]];
        // What lies under others or is slim needs fewer sides.
        let lean = few || l.with.is_some() || l.layer == 0 || l.width < 0.030;
        let section: &[[f64; 2]] = match &l.made { Some(m) => m.section.edge(lean), None if lean => &LEAN, None => &FULL };
        let n = l.path.len();
        let l = &Lock { path: free::lain(l, clear), ..l.clone() };
        let along_lock = |i: usize| l.steps.get(i).copied().unwrap_or(i as f64 / (n - 1) as f64);
        let mut rings: Vec<Vec<Vec3>> = Vec::new();
        for i in 0..n {
            let t = along_lock(i);
            let along = (l.path[(i + 1).min(n - 1)] - l.path[i.saturating_sub(1)]).normalized();
            let face = l.path[i] - v(MID.x, l.path[i].y.min(MID.y + 0.1), MID.z);
            let out = match chain {
                Some(_) if l.zone == Zone::Tail => (l.path[i] - spline_mid(&l.path, t)).lerp(face, 0.6),
                _ => face,
            };
            let across = out.cross(along).normalized();
            let out = along.cross(across).normalized();
            let (across, out) = match &l.made {
                Some(m) if m.twist != 0.0 => { let (s, c) = rad(m.twist * t).sin_cos(); (across * c + out * s, out * c - across * s) }
                _ => (across, out),
            };
            // Grow out of the crown, stay full, then run to a point.
            let grow = if l.root > 0.0 { mix(l.root, 1.0, smooth(t * 3.0)) } else { (mix(l.d[0], l.d[1], t).min(1.0) * PI / 2.0).sin().max(0.12) * mix(0.30, 1.0, smooth((t + 0.02) * 6.0)) };
            let tip = mix(1.0, l.end, ((t - l.taper) / (1.0 - l.taper)).max(0.0).raised(1.45)).max(0.015);
            let w = l.wide.get(i).copied().unwrap_or(l.width * grow * tip);
            let h = w * l.thick;
            // A wide lock bends around the head with its edges.
            let flat = l.made.as_ref().is_none_or(|m| m.twist == 0.0 && matches!(m.section, Section::Leaf | Section::Flat));
            let bend = if !flat { 0.0 } else if l.zone == Zone::Tail { if l.thick < 0.45 { (w * w * 4.6).min(0.8 * w) } else { 0.0 } } else { w * w / 0.95 };
            rings.push(section.iter().map(|s| l.path[i] + across * (s[0] * w) + out * (s[1] * h - s[0] * s[0] * bend)).collect());
        }
        // Eight strips in the picture, each with its own strands and darker edges: one for the locks
        // underneath, three for the middle, four for the top.
        let strip = match l.layer { 0 => 0, 1 => 1 + l.id.rem_euclid(3), _ => 4 + (l.id * 5).rem_euclid(4) } as f64 / 8.0;
        let m = crate::mesh::tube(
            &rings,
            |u, j| {
                let d = mix(l.d[0], l.d[1], along_lock(j.min(n - 1)));
                // From edge to edge, the same strands on both faces.
                let k = (u * section.len() as f64).round() as usize % section.len();
                let x = 0.004 + 0.496 * (1.0 - section[k][0]);
                [(strip + 0.125 * x) as f32, shine_v(d) as f32]
            },
            false,
            l.end > 0.0,
        );
        let per = section.len() + 1;
        // Bound by where the middle line of the lock runs beside the chain.
        let place: Vec<Option<(usize, f64)>> = (0..n).map(|i| chain.map(|c| (c, beside(&parts.chains[c].joints, l.path[i])))).collect();
        let place = (0..m.pos.len()).map(|i| place[(i / per).min(n - 1)]);
        match l.made.as_ref().and_then(|m| m.dyed) {
            None => {
                parts.swing.extend(place);
                parts.hair.append(&m);
            }
            Some(k) => {
                if parts.dyed.len() <= k {
                    parts.dyed.resize(k + 1, Default::default());
                }
                parts.dyed[k].1.extend(place);
                parts.dyed[k].0.append(&m);
            }
        }
    }

    /// `clear` moves a point of a lock out of whatever is in its way, such as the shoulders; it is
    /// told whether the lock falls in front.
    pub fn build(&self, head: &Head, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> HairParts {
        let mut parts = HairParts::default();
        let lift = self.cap_lift() * match self.tails { Tails::None | Tails::HalfUp => 1.0, Tails::LowTwin | Tails::Low | Tails::Front | Tails::Bun | Tails::Loops => 0.30, _ => 0.25 };
        // A shorn crown is skin: the cap ends in a ring.
        let highest = if self.cut == Cut::Tonsure { 16.3 } else { 19.0 };
        let stubble = matches!(self.cut, Cut::Under | Cut::Bowl | Cut::Norman);
        let tied = !self.loose();
        let mut rows: Vec<Vec<Vec3>> = (0..=12)
            .map(|j| {
                let t = f64::from(j) / 12.0;
                (0..=40)
                    .map(|i| {
                        let a = f64::from(i) / 40.0 * 2.0 * PI - PI;
                        let r = mix(lookup(&HAIRLINE, a.abs().to_degrees())[1], highest, t);
                        let p = head.at(a, r);
                        let out = v(p.x, (p.y - 0.45).max(0.0), p.z + 0.335).normalized();
                        // The edge sinks into the skin, so it reads as growing hair.
                        let low = p + out * mix(if stubble { 0.004 } else if self.bangs == Bangs::None { 0.0015 } else { -0.003 }, lift, smooth(t * 5.0));
                        if tied {
                            return low;
                        }
                        // Higher up it is the surface the locks lie on, so none of them bridges a gap.
                        let (around, d) = self.on_shell(p);
                        let front = ramp(0.2, 0.8, around.cos()) * ramp(0.10, 0.45, d);
                        // Shorn hair lies close up to where the long hair starts.
                        let high = if stubble {
                            if self.shorn(around, d) { 0.0 } else { ramp(0.74, 0.60, d) }
                        } else if highest < 19.0 {
                            // Down to the skin again at the shorn crown.
                            0.8 * smooth(t * 2.4) * ramp(1.02, 0.80, d) * ramp(1.0, 0.75, t)
                        } else { smooth(t * 2.4) * ramp(1.02, 0.80, d) };
                        let on = low.lerp(self.shell(around, d, -0.006 + 0.012 * front + self.quiff(around, d)), high);
                        // The outline of a picture may lie closer than this skull allows.
                        let (far, skin) = ((on - MID).len(), (low - MID).len());
                        if self.drawn.is_some() && far < skin { MID + (on - MID) * (skin / far.max(1e-6)) } else { on }
                    })
                    .collect()
            })
            .collect();
        // Closed over the crown.
        let top = rows[12].iter().fold(Vec3::ZERO, |a, p| a + *p) / rows[12].len() as f64;
        if highest > 18.0 {
            rows.push(vec![top + Vec3::Y * 0.002; rows[12].len()]);
        }
        // To and fro over the bright strips of the picture; the first one is for locks underneath.
        let across = |i: usize| 1.0 - 0.125 * ((i % 14) as f64 - 7.0).abs();
        let cap = Mesh::grid(&rows, |j, i| [if stubble && { let (a, d) = self.on_shell(rows[j][i]); self.shorn(a, d) } { 0.0625 * across(i) as f32 + 0.03 } else { mix(across(i), 0.56, ramp(9.0, 12.0, j as f64)) as f32 }, shine_v(1.35 * (1.0 - (j as f64 / 12.0).min(1.0))) as f32]);
        parts.swing.extend(cap.pos.iter().map(|_| None));
        parts.hair.append(&cap);
        self.tails(&mut parts, head, clear);
        self.bundles(&mut parts, clear);
        if self.cut == Cut::Slick && !tied && self.own {
            self.slick(&mut parts, head);
        }
        if self.tails == Tails::Crown {
            Hair { plaits: vec![Plait::Crown], ..self.clone() }.worn(&mut parts, clear);
        }
        self.worn(&mut parts, clear);
        if self.fillet {
            self.fillet_band(&mut parts, head);
        }
        let locks = self.locks(head);
        let of = self.chains(&locks, &mut parts, clear);
        for (l, c) in locks.iter().zip(of) {
            self.add(&mut parts, l, c, clear);
        }
        for l in if self.own { self.nape(head) } else { Vec::new() } {
            self.add(&mut parts, &l, None, clear);
        }
        parts
    }

    /// What was asked for the movement of a zone, the last word on each measure.
    pub(crate) fn moves(&self, zone: Zone) -> Bounce {
        let mut out = Bounce { zone: Some(zone), stiff: None, drag: None, gravity: None, limit: None, bones: None, fixed: None, room: None };
        for s in self.bounce.iter().filter(|s| s.zone.is_none_or(|z| z == zone)) {
            out = Bounce { zone: out.zone, stiff: s.stiff.or(out.stiff), drag: s.drag.or(out.drag), gravity: s.gravity.or(out.gravity), limit: s.limit.or(out.limit), bones: s.bones.or(out.bones), fixed: s.fixed.or(out.fixed), room: s.room.or(out.room) };
        }
        out
    }

    /// Give every leading lock a chain; its company and the locks underneath swing with it. Returns
    /// the chain of each lock.
    fn chains(&self, locks: &[Lock], parts: &mut HairParts, clear: &dyn Fn(Vec3, bool, bool) -> Vec3) -> Vec<Option<usize>> {
        let first = parts.chains.len();
        let mut lead: Vec<(i64, usize)> = Vec::new();
        let mut fine: Vec<Vec<Vec3>> = Vec::new();
        for l in locks.iter().filter(|l| l.with.is_none() && l.zone != Zone::Fixed && !(l.layer == 0 && matches!(l.zone, Zone::Back | Zone::Fringe))) {
            let path: Vec<Vec3> = free::lain(l, clear);
            // It lies on the head down to here.
            let start = match l.zone {
                Zone::Fringe => path.iter().position(|p| p.y < 0.82 && p.z > 0.0),
                // What ends above the ears swings with its lower half.
                Zone::Back | Zone::Side if matches!(self.cut, Cut::Under | Cut::Bowl | Cut::Norman | Cut::Tonsure) => Some(path.len() / 2),
                Zone::Side => path.iter().position(|p| p.y < 0.64),
                Zone::Back => path.iter().position(|p| p.y < 0.62),
                Zone::Spike => Some(path.len() / 2),
                _ => Some(1),
            };
            let of = self.moves(l.zone);
            let start = of.fixed.map_or(start, |f| Some(start.unwrap_or(0).max((f * (path.len() - 1) as f64) as usize)));
            let Some(path) = start.map(|i| &path[i.min(path.len() - 1)..]).filter(|p| p.len() > 1) else { continue };
            let long: f64 = path.windows(2).map(|w| (w[1] - w[0]).len()).sum();
            if long < 0.06 {
                continue;
            }
            let n = match l.zone {
                Zone::Fringe => 2,
                Zone::Side => (long / 0.24).round().clamp(2.0, 5.0) as usize,
                Zone::Back => (long / 0.28).round().clamp(1.0, 7.0) as usize,
                Zone::Spike => 1,
                _ => 3,
            };
            let n = of.bones.unwrap_or(n);
            lead.push((l.id, parts.chains.len()));
            parts.chains.push(Chain { zone: l.zone, joints: vec![Vec3::ZERO; n + 1], thick: 0.40 * l.width });
            fine.push(path.to_vec());
        }
        // Within the bones a file can have: the longest chains give up joints first, then the last
        // locks added go without.
        let mut total: usize = parts.chains.iter().map(|c| c.joints.len()).sum();
        while total > self.most_joints {
            let i = (first..parts.chains.len()).max_by_key(|i| (parts.chains[*i].joints.len(), *i)).unwrap_or(0);
            if i < first || parts.chains[i].joints.len() <= 2 {
                break;
            }
            parts.chains[i].joints.pop();
            total -= 1;
        }
        while total > self.most_joints && parts.chains.len() > first {
            total -= parts.chains.pop().map_or(0, |c| c.joints.len());
            lead.pop();
            fine.pop();
        }
        for (c, f) in parts.chains[first..].iter_mut().zip(&fine) {
            c.joints = even(f, c.joints.len());
        }
        locks
            .iter()
            .map(|l| {
                let id = l.with.unwrap_or(l.id);
                if let Some((_, c)) = lead.iter().find(|x| x.0 == id) {
                    return Some(*c);
                }
                if l.zone == Zone::Fixed || l.with.is_some() {
                    return None;
                }
                // Underneath: with the nearest one of its zone, seen where both have left the head.
                let at = |p: &[Vec3]| p[p.len() * 3 / 4];
                let q = at(&l.path);
                (first..parts.chains.len()).filter(|c| parts.chains[*c].zone == l.zone).map(|c| (c, parts.chains[c].joints.iter().map(|j| (*j - q).len()).fold(9.0, f64::min))).filter(|x| x.1 < 0.30).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
            })
            .collect()
    }
}

impl Lock {
    /// The same line with its points where it bends: none turns by more than `most` degrees, and
    /// straight stretches do with few.
    fn turned(&self, most: f64) -> Self {
        const FINE: usize = 5;
        /// The longest stretch without a point: hair still has to swing in it.
        const FAR: f64 = 0.11;
        let n = self.path.len();
        if n < 4 {
            return self.clone();
        }
        let share = |i: usize| self.steps.get(i).copied().unwrap_or(i as f64 / (n - 1) as f64);
        let rows: Vec<[f64; 5]> = (0..n).map(|i| { let p = self.path[i]; [p.x, p.y, p.z, share(i), self.wide.get(i).copied().unwrap_or(0.0)] }).collect();
        let all: Vec<[f64; 5]> = (0..=(n - 1) * FINE).map(|i| crate::mesh::spline(&rows, i as f64 / FINE as f64)).collect();
        let at = |i: usize| v(all[i][0], all[i][1], all[i][2]);
        let mut keep = vec![0];
        // A lock that twists needs them for that as well.
        let spin = 0.6 * self.made.as_ref().map_or(0.0, |m| m.twist.abs()) / (all.len() - 1) as f64;
        let (mut turn, mut long) = (0.0, 0.0);
        for i in 1..all.len() - 1 {
            let (a, b) = (at(i) - at(i - 1), at(i + 1) - at(i));
            turn += a.normalized().dot(b.normalized()).clamp(-1.0, 1.0).acos().to_degrees() + spin;
            long += a.len();
            if turn >= most || long >= FAR {
                keep.push(i);
                (turn, long) = (0.0, 0.0);
            }
        }
        keep.push(all.len() - 1);
        Self { path: keep.iter().map(|i| at(*i)).collect(), steps: keep.iter().map(|i| all[*i][3]).collect(), wide: if self.wide.is_empty() { Vec::new() } else { keep.iter().map(|i| all[*i][4].max(0.0)).collect() }, ..self.clone() }
    }

    /// The same lock with fewer points.
    fn thinned(&self, share: f64) -> Self {
        let n = self.path.len();
        let m = ((n as f64 * share).round() as usize).clamp(4, n);
        let pick: Vec<usize> = (0..m).map(|i| (i * (n - 1) + (m - 1) / 2) / (m - 1)).collect();
        let steps = pick.iter().map(|i| self.steps.get(*i).copied().unwrap_or(*i as f64 / (n - 1) as f64)).collect();
        Self { path: pick.iter().map(|i| self.path[*i]).collect(), steps, wide: if self.wide.is_empty() { Vec::new() } else { pick.iter().map(|i| self.wide[*i]).collect() }, ..self.clone() }
    }

    /// A whole lock falls in front of the shoulder or behind it, whatever its waves do.
    fn in_front(&self) -> bool {
        // One from a picture is told by where it ends.
        self.path[self.path.len() * if self.wide.is_empty() || self.zone == Zone::Tail { 2 } else { 3 } / 4].z > MID.z + 0.08
    }
}

/// How far out the skin is in every direction from the middle of the hair.
struct Skin(Vec<[f64; 24]>);

impl Skin {
    /// Steps of 6 degrees around and 7.5 up.
    fn place(dir: Vec3) -> (f64, f64) {
        (dir.x.atan2(dir.z).to_degrees().rem_euclid(360.0) / 6.0, (dir.y.clamp(-1.0, 1.0).asin().to_degrees() + 90.0) / 7.5)
    }

    fn new(head: &Head) -> Self {
        let mut far = vec![[0.0f64; 24]; 60];
        for i in 0..120 {
            for j in 0..40 {
                let p = head.at(rad(f64::from(i) * 3.0), 3.0 + 0.4 * f64::from(j)) - MID;
                let (a, e) = Self::place(p.normalized());
                let slot = &mut far[a as usize % 60][(e as usize).min(23)];
                *slot = slot.max(p.len());
            }
        }
        Self(far)
    }

    fn radius(&self, dir: Vec3) -> f64 {
        let (a, e) = Self::place(dir);
        let (a, e) = (a - 0.5, (e - 0.5).max(0.0));
        let at = |i: i64, j: usize| self.0[i.rem_euclid(60) as usize][j.min(23)];
        let (i, j) = (a.floor() as i64, e as usize);
        let (x, y) = (a - a.floor(), e - e.floor());
        mix(mix(at(i, j), at(i + 1, j), x), mix(at(i, j + 1), at(i + 1, j + 1), x), y)
    }
}

/// How far along a line each of its points lies, 0 to 1.
fn even_table(path: &[Vec3]) -> Vec<f64> {
    let mut far = vec![0.0];
    for w in path.windows(2) {
        far.push(far[far.len() - 1] + (w[1] - w[0]).len());
    }
    let long = far[far.len() - 1];
    far.iter().map(|f| f / long).collect()
}

/// The point at the share `at` of a line with its table.
fn along(path: &[Vec3], far: &[f64], at: f64) -> Vec3 {
    let k = far.windows(2).position(|w| at <= w[1]).unwrap_or(far.len() - 2);
    path[k].lerp(path[k + 1], ((at - far[k]) / (far[k + 1] - far[k]).max(1e-9)).clamp(0.0, 1.0))
}

/// `n` points in even steps along a line.
fn even(path: &[Vec3], n: usize) -> Vec<Vec3> {
    let far = even_table(path);
    (0..n).map(|i| along(path, &far, i as f64 / (n - 1) as f64)).collect()
}

/// Where a point lies beside a chain, counted in joints; from -1 to 0 on the way from the head to
/// the first of them.
fn beside(joints: &[Vec3], p: Vec3) -> f64 {
    const SOFT: f64 = 0.14;
    let first = (joints[1] - joints[0]).normalized();
    let before = (p - joints[0]).dot(first);
    if before <= 0.0 {
        return (before / SOFT).max(-1.0);
    }
    let on = |k: usize| {
        let d = joints[k + 1] - joints[k];
        let t = ((p - joints[k]).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0);
        (k as f64 + t, (joints[k] + d * t - p).len())
    };
    (0..joints.len() - 1).map(on).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0.0, |x| x.0)
}

/// Middle of a tail's locks is not known to one lock; its own chord is close enough for facing.
fn spline_mid(path: &[Vec3], t: f64) -> Vec3 {
    path[0].lerp(path[path.len() - 1], t)
}

fn torus(c: Vec3, axis: Vec3, r: f64, thick: f64) -> Mesh {
    let (around, sides) = (16, 8);
    let side = axis.cross(if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalized();
    let up = side.cross(axis);
    let ring = |k: usize| {
        let (s, cs) = (k as f64 / around as f64 * 2.0 * PI).sin_cos();
        let out = side * cs + up * s;
        (0..sides).map(|i| {
            let (a, b) = (i as f64 / sides as f64 * 2.0 * PI).sin_cos();
            c + out * (r + thick * b) + axis * (thick * 1.3 * a)
        }).collect::<Vec<_>>()
    };
    let rings: Vec<Vec<Vec3>> = (0..=around).map(|k| ring(k % around)).collect();
    crate::mesh::tube(&rings, |_, _| [0.5, 0.5], false, false)
}

/// Texture height of distance `d` from the crown: the first stretch, where the shine is, gets
/// most of the picture.
fn shine_v(d: f64) -> f64 {
    if d < 1.2 { 0.995 - 0.545 * d.max(0.0) / 1.2 } else { (0.45 - 0.45 * (d - 1.2) / 6.0).max(0.02) }
}

fn shine_d(w: f64) -> f64 {
    if w > 0.45 { (0.995 - w).max(0.0) / 0.545 * 1.2 } else { 1.2 + (0.45 - w) / 0.45 * 6.0 }
}

impl Hair {
    /// Its colour at a height over the chin.
    fn dyed(&self, y: f64) -> Rgb {
        let mut last = (f64::MAX, self.color);
        for (at, c) in &self.dye {
            if y >= *at {
                // From the crown to the first place it is all one colour.
                return if last.0 == f64::MAX { self.color } else { mix3(last.1, *c, smooth((last.0 - y) / (last.0 - at).max(1e-6))) };
            }
            last = (*at, *c);
        }
        last.1
    }
}

impl Hair {
    /// Everything its picture depends on.
    pub(crate) fn in_paint(&self, skin: Rgb) -> String {
        format!("hair {:?} {skin:?}", (self.color, self.tips, &self.dye, self.shine, self.back, self.tails, self.tail_length, self.cut, self.spiky))
    }
}

/// One long line between strands: from and to, where it runs across the strip and how it leans,
/// half its width, how deep it is.
struct Parting {
    d: [f64; 2],
    x: f64,
    lean: f64,
    wide: f64,
    deep: f64,
}

/// What is drawn on hair of any colour: how deep, how light and how glossy every place of the picture
/// is. Eight strips, each a lock as an illustrator paints it: few long lines that taper, broad patches
/// of light that end in teeth, one bright band across all of them, and an edge that turns away.
fn drawn_locks(spiky: f64) -> Vec<[u8; 3]> {
    const W: usize = 1024;
    const H: usize = 1024;
    const STRIP: usize = W / 8;
    // Teeth like flames: points of uneven height, large ones and small ones between them.
    let teeth = |x: f64, many: f64, seed: i64| {
        let one = |x: f64, seed: i64| {
            let (i, f) = (x.floor(), x - x.floor());
            let top = 0.30 + 0.40 * hash(i as i64 * 31 + seed);
            (if f < top { f / top } else { (1.0 - f) / (1.0 - top) }).raised(1.5) * mix(0.25, 1.0, hash(i as i64 * 17 + seed + 5))
        };
        0.68 * one(x * many, seed) + 0.32 * one(x * many * 2.7, seed + 99)
    };
    let strip = |n: usize| -> Vec<[u8; 3]> {
        let r = |k: i64| hash(n as i64 * 1013 + k);
        let under = n == 0;
        let mut lines: Vec<Parting> = Vec::new();
        // From the parting down, where the hair is drawn together.
        for k in 0..3 {
            lines.push(Parting { d: [-0.10, 0.20 + 0.34 * r(k)], x: (k as f64 + 0.25 + 0.5 * r(k + 10)) / 3.0, lean: 0.10 * (r(k + 20) - 0.5), wide: mix(0.018, 0.040, r(k + 30)), deep: 0.55 });
        }
        // And all the way down, one taking over from the other.
        for row in 0..6 {
            for k in 0..3 {
                let q = 100 + 10 * row + k;
                let from = 0.46 + 1.15 * row as f64 + 0.90 * r(q);
                let thin = k == 2;
                let long = if row == 0 { mix(0.6, 1.1, r(q + 1000)) } else { mix(1.3, 2.6, r(q + 1000)) };
                lines.push(Parting { d: [from, from + long], x: (k as f64 + 0.20 + 0.6 * r(q + 2000)) / 3.0, lean: 0.20 * (r(q + 3000) - 0.5), wide: if thin { 0.008 } else { mix(0.012, 0.030, r(q + 4000)) }, deep: if thin { 0.34 } else { 0.50 } });
            }
        }
        // Patches of light: middle, half their height, strength. The first lies below the bright band.
        let mut patches = vec![(0.93 + 0.10 * r(50), 0.17, 1.0)];
        let mut at = 1.9 + 0.3 * r(51);
        while at < 7.0 {
            let k = (at * 100.0) as i64;
            patches.push((at, mix(0.40, 0.62, r(k + 1)), mix(0.45, 0.80, r(k + 2))));
            at += mix(1.6, 2.2, r(k + 3));
        }
        let own = r(70) - 0.5;
        // A step in the band where two strands of the lock part.
        let split = mix(0.34, 0.66, r(71));
        // The teeth of every patch stand still all the way down: they are drawn once for each column.
        let combs: Vec<Vec<[f64; 2]>> = (0..patches.len())
            .map(|k| {
                (0..STRIP)
                    .map(|i| {
                        let x = (i as f64 + 0.5) / STRIP as f64;
                        let seed = (n * 40 + 7 * k) as i64 + usize::from(x > split) as i64 * 3;
                        [teeth(x, 6.0, seed), teeth(x, 7.0, seed + 40)]
                    })
                    .collect()
            })
            .collect();
        let band: Vec<[f64; 3]> = (0..STRIP)
            .map(|i| {
                let x = (i as f64 + 0.5) / STRIP as f64;
                let half = usize::from(x > split) as i64;
                let lens = (1.0 - (2.0 * x - 1.0).powi(2)).max(0.0).raised(0.5);
                let at = 0.540 + 0.030 * own + 0.014 * (hash(n as i64 * 7 + half) - 0.5) + 0.020 * (2.0 * x - 1.0).powi(2);
                [at, 0.030 + 0.046 * lens * teeth(x, 6.0, n as i64 * 71 + half), 0.036 + 0.120 * lens * teeth(x, 8.0, n as i64 * 77 + 30 + half)]
            })
            .collect();
        let mut out = Vec::with_capacity(STRIP * H);
        for j in 0..H {
            let d = shine_d(1.0 - (j as f64 + 0.5) / H as f64);
            let on: Vec<(f64, f64, f64)> = lines
                .iter()
                .filter(|l| d > l.d[0] && d < l.d[1])
                .map(|l| {
                    let t = (d - l.d[0]) / (l.d[1] - l.d[0]);
                    (l.x + l.lean * (t - 0.5) + 0.012 * (5.0 * d + 9.0 * l.x).sin(), l.wide * (PI * t.raised(0.8)).sin().max(0.0).raised(0.7), l.deep * ramp(0.0, 0.16, t) * ramp(1.0, 0.70, t))
                })
                .collect();
            // Where the picture is drawn out along the lock its edges need no more than a pixel.
            let grain = if d > 1.2 { 0.045 } else { 0.012 };
            for i in 0..STRIP {
                let x = (i as f64 + 0.5) / STRIP as f64;
                let side = x.min(1.0 - x);
                // Rounder than it is: one edge turns away from the light, the other less.
                let mut deep = 0.55 * (1.0 - ramp(0.0, 0.20, x)).powi(2) + 0.34 * (1.0 - ramp(0.0, 0.11, 1.0 - x)).powi(2);
                for (at, wide, much) in &on {
                    deep = deep.max(much * edge((x - at).abs() - wide, 0.016 + 0.5 * wide));
                }
                let half = usize::from(x > split) as i64;
                let part = 1.0 - 0.75 * edge((x - split).abs() - 0.010, 0.02);
                let mut light: f64 = 0.0;
                for (k, (at, tall, much)) in patches.iter().enumerate() {
                    // Further down everything on a lock is longer.
                    let long = if *at > 1.2 { 2.6 } else { 1.0 };
                    if (d - at).abs() > tall + 0.42 * long {
                        continue;
                    }
                    let seed = (n * 40 + 7 * k) as i64 + half * 3;
                    let shift = 0.07 * (hash(seed + 11) - 0.5);
                    let top = d - (at + shift - tall * 0.55 - 0.20 * long * combs[k][i][0]);
                    let low = (at + shift + tall * 0.55 + 0.26 * long * combs[k][i][1]) - d;
                    light = light.max(much * edge(-top, 0.05 * long) * edge(-low, 0.09 * long) * part);
                }
                light *= ramp(0.05, 0.18, side);
                // The bright band: a lens on every lock, crisp above, fading below.
                let [at, up, down] = band[i];
                let gloss = if under { 0.0 } else { edge(at - up - d, grain) * edge(d - at - down, 0.022) * ramp(0.05, 0.16, side) * part * mix(1.0, 0.62, ramp(-0.4, 1.0, (d - at) / down)) };
                let calm = if under { 0.6 } else { 1.0 - 0.25 * spiky };
                out.push([deep * if under { 0.8 } else { 1.0 }, light * calm, gloss].map(|k| (k.clamp(0.0, 1.0) * 255.0).round() as u8));
            }
        }
        out
    };
    let strips: Vec<Vec<[u8; 3]>> = (0..8).map(strip).collect();
    (0..W * H).map(|i| strips[i % W / STRIP][i / W * STRIP + i % STRIP]).collect()
}

/// Locks as they are drawn, in the colours of this hair: deep at the roots, fuller in the middle and
/// clear at the tips.
pub fn paint_hair(h: &Hair, skin: Rgb) -> Image {
    let marks = crate::cache::made_once(format!("locks {:.2}", h.spiky), || std::sync::Arc::new(drawn_locks(h.spiky)));
    let reach = 1.0 + h.back.max(if h.tails == Tails::None { 0.0 } else { h.tail_length }).max(0.6) / DROP;
    // A colour, the lines on it, what the light finds on it, and the band.
    let shades = |c: Rgb| [c, deeper(c, 0.70), lighter(c, 0.26), lighter(c, 0.95)];
    let shorn = matches!(h.cut, Cut::Under | Cut::Bowl | Cut::Norman);
    // Lower steps lie in the shade of the ones over them. Down the back they draw level, or the ends
    // of the upper one would cut a line across.
    let table = |step: usize| -> Vec<[Rgb; 4]> {
        (0..1024)
            .map(|j| {
                let d = shine_d(1.0 - (f64::from(j) + 0.5) / 1024.0);
                let low = mix([mix(0.42, 0.26, h.spiky), 0.13, 0.0][step], [0.24, 0.07, 0.03][step], ramp(1.0, 1.8, d));
                let c = if h.dye.is_empty() { mix3(h.color, h.tips, 0.90 * ramp(reach * 0.36, reach * 0.97, d)) } else { h.dyed(if d < 1.0 { MID.y + 0.42 * (d * 0.5 * PI).cos() } else { MID.y - (d - 1.0) * DROP }) };
                shades(deeper(c, low + 0.66 * (1.0 - ramp(0.02, 0.66, d)).raised(1.3)))
            })
            .collect()
    };
    let tables = [table(0), table(1), table(2)];
    Image::paint(1024, 1024, |u, w| {
        let (i, j) = ((u * 1024.0) as usize, ((1.0 - w) * 1024.0) as usize);
        let step = if i < 128 { 0 } else { usize::from(i >= 512) + 1 };
        // One strand takes the next colour a little before its neighbour.
        let row = if h.dye.is_empty() || step == 0 { j } else { (j as f64 + 26.0 * (noise(u * 110.0, 17) - 0.5)).clamp(0.0, 1023.0) as usize };
        let [c, deep, light, gloss] = tables[step][row];
        if shorn && i < 128 {
            // Skin shows between the stubble, more of it towards the edge.
            let (d, x) = (shine_d(w), u * 1024.0);
            let grain = noise(x / 2.0 + 40.0 * noise(w * 150.0, 5), 9) * 0.6 + noise(x / 5.0 + w * 90.0, 21) * 0.4;
            return mix3(mix3(c, deep, 0.35), skin, 0.20 + 0.22 * ramp(0.85, 1.30, d) + 0.10 * (grain - 0.5));
        }
        let [a, b, g] = marks[j.min(1023) * 1024 + i.min(1023)].map(|k| f64::from(k) / 255.0);
        mix3(mix3(mix3(c, light, b), deep, a), gloss, h.shine * g)
    })
}

/// Pixels to a side of the picture that tells where hair lies before the face.
const BEFORE: usize = 256;

/// Where hair lies before the face, seen from in front: sideways from -0.5 to 0.5 and up from the chin
/// to the crown, in head heights, 1 where it does.
pub(crate) fn before_the_face(hair: &[&Mesh]) -> Vec<f32> {
    let mut on = vec![0.0_f32; BEFORE * BEFORE];
    for g in hair {
        for t in g.triangles() {
            let p = t.map(|i| g.pos[i as usize]);
            // What hangs behind the ears throws nothing on it.
            if p.iter().any(|p| p.z < -0.24) {
                continue;
            }
            let q = p.map(|p| [(p.x + 0.5) * BEFORE as f64, p.y * BEFORE as f64]);
            let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
            if area.abs() < 1e-9 {
                continue;
            }
            let end = |k: usize, f: fn(f64, f64) -> f64| f(f(q[0][k], q[1][k]), q[2][k]);
            let most = BEFORE as f64 - 1.0;
            for y in end(1, f64::min).floor().clamp(0.0, most) as usize..=end(1, f64::max).ceil().clamp(0.0, most) as usize {
                for x in end(0, f64::min).floor().clamp(0.0, most) as usize..=end(0, f64::max).ceil().clamp(0.0, most) as usize {
                    let c = [x as f64 + 0.5, y as f64 + 0.5];
                    let inside = (0..3).all(|i| { let (a, b) = (q[i], q[(i + 1) % 3]); ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * area.signum() >= -0.4 * area.abs().sqrt().min(2.0) });
                    if inside {
                        on[y * BEFORE + x] = 1.0;
                    }
                }
            }
        }
    }
    // Two soft rounds: the edge of a shade that falls a finger's breadth.
    for _ in 0..2 {
        let old = on.clone();
        for y in 1..BEFORE - 1 {
            for x in 1..BEFORE - 1 {
                let at = |a: usize, b: usize| old[b * BEFORE + a];
                on[y * BEFORE + x] = (4.0 * at(x, y) + 2.0 * (at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1)) + at(x - 1, y - 1) + at(x + 1, y - 1) + at(x - 1, y + 1) + at(x + 1, y + 1)) / 16.0;
            }
        }
    }
    on
}

/// How much of that shade lies on a place of the face: light comes from above, and a little from the side.
pub(crate) fn shaded_by(on: &[f32], x: f64, y: f64) -> f64 {
    let (px, py) = (((x + 0.007 + 0.5) * BEFORE as f64 - 0.5).clamp(0.0, BEFORE as f64 - 1.01), ((y + 0.034) * BEFORE as f64 - 0.5).clamp(0.0, BEFORE as f64 - 1.01));
    let (i, j, fx, fy) = (px as usize, py as usize, px.fract(), py.fract());
    let at = |i: usize, j: usize| f64::from(on[j * BEFORE + i]);
    let k = mix(mix(at(i, j), at(i + 1, j), fx), mix(at(i, j + 1), at(i + 1, j + 1), fx), fy);
    smooth((k - 0.22) / 0.56)
}

/// Directions of a plain ball, mixed into the normals so locks shade as one mass.
pub fn ball_normal(p: Vec3) -> Vec3 {
    let d = p - MID;
    v(d.x, (d.y * 0.8).max(-0.05), d.z)
}
