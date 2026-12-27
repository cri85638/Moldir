//! Bending a finished model: bone rotations, face shapes, and a few ready poses.

use crate::mesh::Mesh;
use crate::model::{Bone, Model};
use sculta_core::math::Vec3;

pub(crate) type M3 = [[f64; 3]; 3];

pub(crate) fn mul(a: &M3, b: &M3) -> M3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    o
}

pub(crate) fn apply(m: &M3, p: Vec3) -> Vec3 {
    let p = p.to_array();
    Vec3::from_array([0, 1, 2].map(|i| (0..3).map(|k| m[i][k] * p[k]).sum()))
}

/// Turn about X, then Y, then Z, in degrees.
pub(crate) fn turn(d: [f64; 3]) -> M3 {
    let [(sx, cx), (sy, cy), (sz, cz)] = d.map(|a| a.to_radians().sin_cos());
    let x = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let y = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let z = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    mul(&z, &mul(&y, &x))
}

/// How far a turn goes around the X axis, in degrees: what is left of it without its swing.
fn along(m: &M3) -> f64 {
    (2.0 * (m[2][1] - m[1][2]).atan2(1.0 + m[0][0] + m[1][1] + m[2][2])).to_degrees()
}

/// Bone name and its turn. For the left side the arm hangs down with a negative turn about Z;
/// `both` entries are mirrored to the right.
pub type Pose = Vec<(String, [f64; 3])>;

pub const POSES: [&str; 10] = ["t", "stand", "relaxed", "wave", "hips", "hip", "peace", "walk", "casual", "strong"];

/// A ready pose by name.
pub fn named(name: &str) -> Option<Pose> {
    let mut out: Pose = Vec::new();
    let mut both = |list: &[(&str, [f64; 3])]| {
        for (b, r) in list {
            out.push((format!("left{b}"), *r));
            out.push((format!("right{b}"), [r[0], -r[1], -r[2]]));
        }
    };
    type Both<'a> = dyn FnMut(&[(&str, [f64; 3])]) + 'a;
    let curl = |both: &mut Both, k: f64| {
        for (f, extra) in [("Index", 0.0), ("Middle", 4.0), ("Ring", 8.0), ("Little", 12.0)] {
            for (j, w) in [("Proximal", 0.8), ("Intermediate", 1.2), ("Distal", 0.8)] {
                both(&[(&format!("{f}{j}"), [0.0, 0.0, -(k + extra * k / 20.0) * w])]);
            }
        }
    };
    match name {
        "t" => {}
        // Weight on one leg: the hips sink to the free side, the shoulders the other way.
        "stand" => {
            both(&[("Shoulder", [0.0, 0.0, -9.0])]);
            curl(&mut both, 15.0);
            for (b, r) in [
                ("hips", [0.0, 3.0, 3.0]),
                ("spine", [0.0, -2.0, -4.0]),
                ("upperChest", [0.0, -3.0, -2.0]),
                ("neck", [2.0, 2.0, 1.5]),
                ("head", [-1.0, 5.0, 2.0]),
                ("leftUpperArm", [8.0, 0.0, -71.0]),
                ("leftLowerArm", [0.0, -24.0, -5.0]),
                ("rightUpperArm", [2.0, 0.0, 68.0]),
                ("rightLowerArm", [0.0, 17.0, 6.0]),
                ("leftUpperLeg", [0.0, 3.0, -1.0]),
                ("leftFoot", [0.0, 8.0, -2.0]),
                ("rightUpperLeg", [-7.0, -5.0, -7.5]),
                ("rightLowerLeg", [11.0, 0.0, 0.0]),
                ("rightFoot", [-4.0, -15.0, 4.0]),
            ] {
                out.push((b.into(), r));
            }
        }
        // Loose, elbows bent a little, one foot forward.
        "casual" => {
            both(&[("Shoulder", [0.0, 0.0, -5.0]), ("UpperArm", [18.0, 10.0, -60.0]), ("LowerArm", [0.0, -40.0, -22.0]), ("Hand", [0.0, 10.0, 6.0])]);
            curl(&mut both, 22.0);
            for (b, r) in [
                ("hips", [0.0, -3.0, -3.0]),
                ("spine", [-2.0, 2.0, 4.0]),
                ("upperChest", [0.0, 3.0, 1.5]),
                ("head", [2.0, -7.0, -3.0]),
                ("rightUpperLeg", [0.0, -3.0, 1.0]),
                ("rightFoot", [0.0, -8.0, 2.0]),
                ("leftUpperLeg", [-7.0, 5.0, 7.0]),
                ("leftLowerLeg", [11.0, 0.0, 0.0]),
                ("leftFoot", [-4.0, 15.0, -5.0]),
            ] {
                out.push((b.into(), r));
            }
        }
        // One arm bent up to show it, the other fist at the hip.
        "strong" => {
            both(&[("Shoulder", [0.0, 0.0, 3.0]), ("UpperLeg", [0.0, 3.0, 5.0]), ("Foot", [0.0, 9.0, -5.0])]);
            for (b, r) in [
                ("leftShoulder", [0.0, 0.0, 7.0]),
                ("leftUpperArm", [0.0, -14.0, -5.0]),
                ("leftLowerArm", [90.0, 0.0, 118.0]),
                ("leftHand", [0.0, 0.0, 12.0]),
                ("rightUpperArm", [0.0, -24.0, 42.0]),
                ("rightLowerArm", [0.0, 24.0, 110.0]),
                ("rightHand", [0.0, 30.0, -24.0]),
                ("spine", [-2.0, 0.0, -3.0]),
                ("head", [0.0, 12.0, 4.0]),
            ] {
                out.push((b.into(), r));
            }
            grip(&mut out, "left");
        }
        "relaxed" => {
            both(&[("Shoulder", [0.0, 0.0, -9.0])]);
            curl(&mut both, 16.0);
            for (b, r) in [
                ("leftUpperArm", [6.0, 0.0, -70.0]),
                ("leftLowerArm", [0.0, -18.0, -4.0]),
                ("rightUpperArm", [4.0, 0.0, 68.0]),
                ("rightLowerArm", [0.0, 14.0, 4.0]),
                ("hips", [0.0, 0.0, -2.0]),
                ("spine", [0.0, 0.0, 3.0]),
                ("upperChest", [0.0, 3.0, 1.5]),
                ("head", [2.0, -4.0, -4.0]),
                ("leftUpperLeg", [-4.0, 5.0, 3.5]),
                ("leftLowerLeg", [7.0, 0.0, 0.0]),
                ("leftFoot", [-4.0, 6.0, -1.5]),
                ("rightUpperLeg", [0.0, -5.0, 0.5]),
                ("rightFoot", [0.0, -4.0, 1.5]),
            ] {
                out.push((b.into(), r));
            }
        }
        "wave" => {
            both(&[("Shoulder", [0.0, 0.0, -5.0])]);
            for (b, r) in [
                ("leftUpperArm", [4.0, 0.0, -66.0]),
                ("leftLowerArm", [0.0, -16.0, -4.0]),
                ("rightShoulder", [0.0, 0.0, -8.0]),
                ("rightUpperArm", [0.0, 22.0, 34.0]),
                ("rightLowerArm", [-70.0, 10.0, -122.0]),
                ("rightHand", [0.0, 0.0, 8.0]),
                ("spine", [0.0, 0.0, -3.0]),
                ("head", [0.0, 0.0, 6.0]),
                ("leftUpperLeg", [0.0, 4.0, 2.0]),
                ("rightUpperLeg", [0.0, -4.0, 0.0]),
            ] {
                out.push((b.into(), r));
            }
        }
        "hips" => {
            both(&[("Shoulder", [0.0, 0.0, 3.0]), ("UpperArm", [0.0, 24.0, -42.0]), ("LowerArm", [0.0, -24.0, -110.0]), ("Hand", [0.0, -30.0, 24.0]), ("UpperLeg", [0.0, 2.5, 4.0]), ("Foot", [0.0, 8.0, -4.0])]);
            curl(&mut both, 14.0);
            out.push(("head".into(), [0.0, 0.0, -3.0]));
        }
        "hip" => {
            // The left hand rests on the hip, the right arm hangs.
            curl(&mut both, 18.0);
            for (b, r) in [
                ("leftShoulder", [0.0, 0.0, 3.0]),
                ("leftUpperArm", [0.0, 24.0, -42.0]),
                ("leftLowerArm", [0.0, -24.0, -100.0]),
                ("leftHand", [0.0, -30.0, 24.0]),
                ("rightShoulder", [0.0, 0.0, 3.0]),
                ("rightUpperArm", [4.0, 0.0, 62.0]),
                ("rightLowerArm", [0.0, 12.0, 5.0]),
                ("leftUpperLeg", [0.0, 5.0, 7.0]),
                ("leftFoot", [0.0, 9.0, -7.0]),
                ("rightUpperLeg", [0.0, -5.0, -5.0]),
                ("rightFoot", [0.0, -8.0, 5.0]),
            ] {
                out.push((b.into(), r));
            }
        }
        "peace" => {
            both(&[("Shoulder", [0.0, 0.0, -6.0])]);
            for (b, r) in [
                ("rightUpperArm", [4.0, 0.0, 66.0]),
                ("rightLowerArm", [0.0, 16.0, 4.0]),
                ("leftUpperArm", [0.0, -42.0, -52.0]),
                ("leftLowerArm", [70.0, -20.0, 128.0]),
                ("spine", [0.0, 0.0, 5.0]),
                ("head", [0.0, -4.0, -8.0]),
                ("hips", [0.0, 0.0, -2.5]),
                ("rightUpperLeg", [0.0, -4.0, 1.0]),
                ("rightFoot", [0.0, -5.0, 1.5]),
                ("leftUpperLeg", [-7.0, 5.0, 5.5]),
                ("leftLowerLeg", [11.0, 0.0, 0.0]),
                ("leftFoot", [-4.0, 12.0, -3.0]),
            ] {
                out.push((b.into(), r));
            }
            hand(&mut out, "left", "peace");
        }
        "walk" => {
            for (b, r) in [
                ("leftShoulder", [0.0, 0.0, -7.0]),
                ("rightShoulder", [0.0, 0.0, 7.0]),
                ("leftUpperArm", [4.0, 24.0, -70.0]),
                ("leftLowerArm", [0.0, -16.0, -4.0]),
                ("rightUpperArm", [2.0, 20.0, 72.0]),
                ("rightLowerArm", [0.0, 28.0, 6.0]),
                ("leftUpperLeg", [-18.0, 0.0, 1.0]),
                ("leftLowerLeg", [8.0, 0.0, 0.0]),
                ("leftFoot", [9.0, 0.0, 0.0]),
                ("rightUpperLeg", [15.0, 0.0, -1.0]),
                ("rightLowerLeg", [26.0, 0.0, 0.0]),
                ("rightFoot", [16.0, 0.0, 0.0]),
                ("spine", [3.0, 6.0, 0.0]),
                ("head", [-2.0, -5.0, 0.0]),
            ] {
                out.push((b.into(), r));
            }
        }
        _ => return None,
    }
    Some(out)
}

/// A pose as it is written: a name, and after it, each behind a `;`, bones that are turned another
/// way: `"stand; leftUpperArm 0 0 -40; head 0 10 0"`, degrees about X, Y and Z.
pub fn read<'a>(m: &Model, text: &'a str) -> Result<(&'a str, Pose), String> {
    let mut parts = text.split(';').map(str::trim);
    let name = parts.next().unwrap_or_default();
    let mut p = named(name).ok_or_else(|| format!("pose=\"{name}\" is not one of {}", POSES.join("|")))?;
    for part in parts.filter(|p| !p.is_empty()) {
        let bad = || format!("pose= takes \"name; bone x y z; ...\" in degrees, not \"{part}\"");
        let mut w = part.split_whitespace();
        let bone = w.next().ok_or_else(bad)?;
        let turn: Vec<f64> = w.map(str::parse).collect::<Result<_, _>>().map_err(|_| bad())?;
        let turn = <[f64; 3]>::try_from(turn).map_err(|_| bad())?;
        if !turn.iter().all(|d| d.abs() <= 360.0) {
            return Err(bad());
        }
        if !m.bones.iter().any(|b| b.human && b.name == bone) {
            return Err(format!("pose=: there is no bone \"{bone}\"; they are called hips, spine, chest, upperChest, neck, head and left or right with Shoulder, UpperArm, LowerArm, Hand, UpperLeg, LowerLeg, Foot"));
        }
        p.retain(|(n, _)| n != bone);
        p.push((bone.into(), turn));
    }
    Ok((name, p))
}

/// How far the eyes turn at most, in degrees: sideways, up and down.
pub const LOOK: [f64; 2] = [9.0, 5.5];

/// Turn the eyes: to the character's left (1) or right (-1), up (1) or down (-1).
pub fn look(p: &mut Pose, to: [f64; 2]) {
    for eye in ["leftEye", "rightEye"] {
        p.push((eye.into(), [-LOOK[1] * to[1], LOOK[0] * to[0], 0.0]));
    }
}

/// Fingers and their joints, as their bones are called after the side.
const FINGERS: [&str; 4] = ["Index", "Middle", "Ring", "Little"];
const JOINTS: [&str; 3] = ["Proximal", "Intermediate", "Distal"];

/// How far the three joints of each finger turn when it is closed: until its tip lies on the palm and
/// not into it, on every body. Measured on the skin.
pub const CLOSED: [[f64; 3]; 4] = [[70.0, 75.0, 40.0], [70.0, 79.0, 33.0], [75.0, 96.0, 28.0], [85.0, 98.0, 36.0]];

/// What a hand can do: how far each finger is closed, 0 straight to 1 on the palm, how far they are
/// spread, and how the thumb turns: its root and its middle about Y and Z, its last joint about Y.
pub const HANDS: [(&str, [f64; 4], f64, [f64; 5]); 9] = [
    ("relaxed", [0.17, 0.21, 0.25, 0.29], 0.1, [8.0, -8.0, 8.0, 0.0, 8.0]),
    ("open", [0.0; 4], 1.0, [-16.0, 4.0, 0.0, 0.0, 0.0]),
    ("fist", [1.0; 4], 0.0, [-1.0, -36.0, 64.0, 8.0, 69.0]),
    ("point", [0.0, 1.0, 1.0, 1.0], 0.0, [14.0, -30.0, 59.0, 2.0, 60.0]),
    ("peace", [0.0, 0.0, 1.0, 1.0], 1.3, [27.0, -26.0, 65.0, 6.0, 63.0]),
    ("thumbs_up", [1.0; 4], 0.0, [4.0, -2.0, -34.0, 2.0, -18.0]),
    ("ok", [0.58, 0.16, 0.10, 0.06], 0.6, [10.0, -20.0, 41.0, 8.0, 45.0]),
    ("rock", [0.0, 1.0, 1.0, 0.0], 0.8, [14.0, -30.0, 59.0, 2.0, 60.0]),
    ("grab", [0.50, 0.50, 0.52, 0.55], 0.5, [14.0, -34.0, 10.0, -8.0, 14.0]),
];

/// Give one hand, "left" or "right", a shape of [`HANDS`]; it replaces what the pose does with
/// those fingers. False for an unknown name.
pub fn hand(p: &mut Pose, side: &str, name: &str) -> bool {
    let Some((_, closed, spread, thumb)) = HANDS.iter().find(|h| h.0 == name) else { return false };
    let s = if side == "left" { 1.0 } else { -1.0 };
    p.retain(|(n, _)| !n.strip_prefix(side).is_some_and(|n| n.starts_with("Thumb") || FINGERS.iter().any(|f| n.starts_with(f))));
    for (((f, k), aside), most) in FINGERS.iter().zip(closed).zip([-7.0, 0.0, 6.0, 12.0]).zip(CLOSED) {
        for (j, most) in JOINTS.iter().zip(most) {
            // Closed fingers lie side by side.
            let aside = if *j == "Proximal" { aside * spread * (1.0 - k) } else { 0.0 };
            p.push((format!("{side}{f}{j}"), [0.0, aside * s, -most * k * s]));
        }
    }
    p.push((format!("{side}ThumbMetacarpal"), [0.0, thumb[0] * s, thumb[1] * s]));
    p.push((format!("{side}ThumbProximal"), [0.0, thumb[2] * s, thumb[3] * s]));
    p.push((format!("{side}ThumbDistal"), [0.0, thumb[4] * s, 0.0]));
    true
}

/// Close one hand around something; it replaces what the pose does with those fingers.
pub fn grip(p: &mut Pose, side: &str) {
    hand(p, side, "fist");
}

impl Model {
    /// How every bone is turned in a pose and where it lies.
    pub(crate) fn stance(&self, pose: &Pose) -> (Vec<M3>, Vec<Vec3>) {
        let mut spin: Vec<M3> = Vec::with_capacity(self.bones.len());
        let mut at: Vec<Vec3> = Vec::with_capacity(self.bones.len());
        let asked = |name: &str| pose.iter().filter(|(n, _)| n == name).fold([0.0; 3], |a, (_, r)| [a[0] + r[0], a[1] + r[1], a[2] + r[2]]);
        for b in &self.bones {
            if let Some((name, share)) = &b.follows {
                let p = b.parent.expect("a bone that follows has a parent");
                spin.push(mul(&spin[p], &turn([along(&turn(asked(name))) * share, 0.0, 0.0])));
                at.push(at[p] + apply(&spin[p], b.at - self.bones[p].at));
                continue;
            }
            let own = turn(asked(&b.name));
            match b.parent {
                None => {
                    spin.push(own);
                    at.push(b.at);
                }
                Some(p) => {
                    spin.push(mul(&spin[p], &own));
                    at.push(at[p] + apply(&spin[p], b.at - self.bones[p].at));
                }
            }
        }
        (spin, at)
    }

    /// The model bent by `pose` with the given face shapes mixed in; its skeleton moves along.
    #[must_use]
    pub fn posed(&self, pose: &Pose, shapes: &[(&str, f64)]) -> Self {
        let (spin, at) = self.stance(pose);
        let mut out = self.clone();
        for (k, part) in out.parts.iter_mut().enumerate() {
            let m: &mut Mesh = &mut part.mesh;
            for (name, w) in shapes {
                let moves = self.shapes.iter().find(|s| s.name == *name).and_then(|s| s.moves.iter().find(|(p, _)| *p == k));
                if let Some((_, d)) = moves {
                    m.pos.iter_mut().zip(d).for_each(|(p, d)| *p += *d * *w);
                }
            }
            for i in 0..m.skin.len() {
                let (p, n) = (m.pos[i], m.nrm[i]);
                let (mut q, mut r) = (Vec3::ZERO, Vec3::ZERO);
                for (b, w) in m.skin[i] {
                    if w > 0.0 {
                        let b = b as usize;
                        q += (at[b] + apply(&spin[b], p - self.bones[b].at)) * f64::from(w);
                        r += apply(&spin[b], n) * f64::from(w);
                    }
                }
                m.pos[i] = q;
                m.nrm[i] = r.normalized();
            }
        }
        // Stand on the ground whatever the legs do.
        let low = out.bounds()[0].y;
        out.parts.iter_mut().flat_map(|p| &mut p.mesh.pos).for_each(|p| p.y -= low);
        out.bones = self.bones.iter().zip(at).map(|(b, at)| Bone { at: at - Vec3::Y * low, ..b.clone() }).collect();
        out
    }
}
