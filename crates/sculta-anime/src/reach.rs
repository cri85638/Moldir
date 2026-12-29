//! Posing by hand: a hand, a foot, an elbow or the head is taken somewhere and the joints before it
//! follow, elbows and knees as hinges. Places are in metres, on the character as it stands.

use crate::model::Model;
use crate::pose::{apply, mul, turn, Pose, M3};
use sculta_core::math::Vec3;

/// What can be taken by the hand.
pub const GRIPS: [&str; 11] = ["hand_l", "hand_r", "foot_l", "foot_r", "elbow_l", "elbow_r", "knee_l", "knee_r", "head", "chest", "hips"];

/// The most an arm turns about its own length for the sake of its elbow, in degrees.
const WRING: f64 = 30.0;

fn back(m: &M3) -> M3 {
    let mut o = [[0.0; 3]; 3];
    (0..9).for_each(|i| o[i / 3][i % 3] = m[i % 3][i / 3]);
    o
}

/// The turns about X, Y and Z, in degrees, that make a rotation.
pub fn degrees(m: &M3) -> [f64; 3] {
    let y = (-m[2][0]).clamp(-1.0, 1.0).asin();
    let (x, z) = if m[2][0].abs() < 0.999_999 { (m[2][1].atan2(m[2][2]), m[1][0].atan2(m[0][0])) } else { ((-m[1][2]).atan2(m[1][1]), 0.0) };
    [x, y, z].map(f64::to_degrees)
}

/// Axes of a limb: along it, its hinge, and across both.
fn frame(along: Vec3, hinge: Vec3) -> M3 {
    let x = along.normalized();
    let y = (hinge - x * x.dot(hinge)).normalized();
    let z = x.cross(y);
    [[x.x, y.x, z.x], [x.y, y.y, z.y], [x.z, y.z, z.z]]
}

/// The smallest turn from one way to another, as far as `share` of it.
fn arc(from: Vec3, to: Vec3, share: f64) -> M3 {
    let (a, b) = (from.normalized(), to.normalized());
    let axis = a.cross(b);
    if axis.len() < 1e-9 {
        return turn([0.0; 3]);
    }
    about(axis.normalized(), axis.len().atan2(a.dot(b)) * share)
}

/// The turn about an axis of length one.
fn about(k: Vec3, angle: f64) -> M3 {
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    [[t * k.x * k.x + c, t * k.x * k.y - s * k.z, t * k.x * k.z + s * k.y], [t * k.x * k.y + s * k.z, t * k.y * k.y + c, t * k.y * k.z - s * k.x], [t * k.x * k.z - s * k.y, t * k.y * k.z + s * k.x, t * k.z * k.z + c]]
}

/// The pose with the grip taken to `goal`, as far as arms and legs reach; every bone it moves is set anew.
pub fn solve(m: &Model, pose: &Pose, grip: &str, goal: Vec3) -> Result<Pose, String> {
    if !goal.len().is_finite() {
        return Err("a place is made of three numbers".into());
    }
    let mut out = pose.clone();
    let (what, side) = match grip.split_once('_') {
        Some((w, "l")) => (w, "left"),
        Some((w, "r")) => (w, "right"),
        _ => (grip, ""),
    };
    match what {
        "hand" | "elbow" => limb(m, &mut out, [&format!("{side}UpperArm"), &format!("{side}LowerArm"), &format!("{side}Hand")], Vec3::Y * if side == "left" { 1.0 } else { -1.0 }, what == "elbow", goal),
        "foot" | "knee" => limb(m, &mut out, [&format!("{side}UpperLeg"), &format!("{side}LowerLeg"), &format!("{side}Foot")], -Vec3::X, what == "knee", goal),
        "head" => chain(m, &mut out, &["spine", "chest", "upperChest", "neck"], "head", goal),
        "chest" => chain(m, &mut out, &["hips", "spine", "chest"], "upperChest", goal),
        // The feet stay where they are and the knees give way.
        "hips" => {
            let (_, at) = m.stance(pose);
            let bone = |n: &str| m.bones.iter().position(|b| b.name == n).map(|i| at[i]);
            let Some(hips) = bone("hips") else { return Ok(out) };
            let shift = goal - hips;
            for side in ["left", "right"] {
                if let Some(foot) = bone(&format!("{side}Foot")) {
                    limb(m, &mut out, [&format!("{side}UpperLeg"), &format!("{side}LowerLeg"), &format!("{side}Foot")], -Vec3::X, false, foot - shift);
                }
            }
        }
        _ => return Err(format!("\"{grip}\" is not one of {}", GRIPS.join("|"))),
    }
    Ok(out)
}

fn set(pose: &mut Pose, bone: &str, turns: [f64; 3]) {
    pose.retain(|(n, _)| n != bone);
    pose.push((bone.into(), turns));
}

/// Two bones and the joint between them, which bends about `hinge` on the body at rest.
fn limb(m: &Model, pose: &mut Pose, names: [&str; 3], hinge: Vec3, middle: bool, goal: Vec3) {
    let ids = names.map(|n| m.bones.iter().position(|b| b.name == n));
    let [Some(a), Some(b), Some(c)] = ids else { return };
    let (spin, at) = m.stance(pose);
    let rest = [a, b, c].map(|i| m.bones[i].at);
    let (long, short) = ((rest[1] - rest[0]).len(), (rest[2] - rest[1]).len());
    let root = at[a];
    let kept = spin[c];
    let to = if middle { at[c] } else { goal };
    let way = to - root;
    let far = way.len().clamp((long - short).abs() + 0.02 * long, 0.9985 * (long + short));
    let dir = if way.len() < 1e-6 { (at[c] - root).normalized() } else { way.normalized() };
    let end = root + dir * far;
    // The joint points where it did, or to the place it is taken to.
    let hint = if middle { goal } else { at[b] };
    let aside = |p: Vec3| { let d = p - root; d - dir * d.dot(dir) };
    let mut out = aside(hint);
    let arm = names[0].ends_with("Arm");
    // Elbows hang down and back; knees point to the front of the hips, or up from a leg held out.
    let turned = m.bones[a].parent.map_or(turn([0.0; 3]), |p| spin[p]);
    let usual = aside(root + apply(&turned, if arm { Vec3::new(0.0, -1.0, -0.6) } else { Vec3::new(0.0, 0.45, 1.0) }));
    if out.len() < 0.03 * long {
        out = usual;
    }
    if !arm && usual.len() > 1e-6 {
        let front = usual.normalized();
        let to = out.normalized().dot(front);
        if to < 0.5 {
            // Only as far to the side as a leg turns.
            let side = out.normalized() - front * to;
            out = front * 0.5 + if side.len() > 1e-6 { side.normalized() * (0.866 * (to + 1.0).clamp(0.0, 1.0)) } else { Vec3::ZERO };
        }
    }
    if out.len() < 1e-6 {
        out = aside(root + Vec3::X);
    }
    let along = (long * long + far * far - short * short) / (2.0 * far);
    let high = (long * long - along * along).max(0.0).sqrt();
    let joint = root + dir * along + out.normalized() * high;
    let (up, low) = (joint - root, end - joint);
    // On the body at rest the limb bends about its hinge from straight; which way tells the sign.
    let axis = up.cross(low);
    let axis = if axis.len() < 1e-6 * long * short { up.cross(-out) } else { axis };
    let bent = hinge * if arm { -1.0 } else { 1.0 };
    let mut first = mul(&frame(up, axis), &back(&frame(rest[1] - rest[0], -bent)));
    let mut second = mul(&frame(low, axis), &back(&frame(rest[2] - rest[1], -bent)));
    let parent = m.bones[a].parent.map_or(turn([0.0; 3]), |p| spin[p]);
    if arm {
        // Skin at a shoulder does not bear to be wrung. So an arm goes the shortest way from where it is at rest and
        // turns about itself only a little towards what its elbow asks for, the more the further that is bent; the
        // forearm goes the shortest way from there.
        let straight = mul(&arc(apply(&parent, rest[1] - rest[0]), up, 1.0), &parent);
        let asked = mul(&first, &back(&straight));
        let e = up.normalized();
        let side = (if e.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).cross(e).normalized();
        let to = apply(&asked, side);
        let bend = up.cross(low).len().atan2(up.dot(low)).to_degrees();
        let much = WRING * to.dot(e.cross(side)).atan2(to.dot(side)).sin() * crate::mesh::ramp(12.0, 60.0, bend);
        first = mul(&about(e, much.to_radians()), &straight);
        second = mul(&arc(apply(&first, rest[2] - rest[1]), low, 1.0), &first);
    }
    set(pose, names[0], degrees(&mul(&back(&parent), &first)));
    set(pose, names[1], degrees(&mul(&back(&first), &second)));
    // A foot stays as it stands on the floor; a hand goes with the forearm.
    if !arm {
        set(pose, names[2], degrees(&mul(&back(&second), &kept)));
    }
}

/// A row of joints that each turn a little until the last one is there.
fn chain(m: &Model, pose: &mut Pose, names: &[&str], tip: &str, goal: Vec3) {
    let id = |n: &str| m.bones.iter().position(|b| b.name == n);
    let Some(tip) = id(tip) else { return };
    let kept = m.stance(pose).0[tip];
    for _ in 0..6 {
        for (k, n) in names.iter().enumerate() {
            let Some(i) = id(n) else { continue };
            let (spin, at) = m.stance(pose);
            let by = arc(at[tip] - at[i], goal - at[i], 1.0 / (names.len() - k) as f64 * 0.8);
            let parent = m.bones[i].parent.map_or(turn([0.0; 3]), |p| spin[p]);
            let t = degrees(&mul(&back(&parent), &mul(&by, &spin[i])));
            // A back bends only so far.
            set(pose, n, [t[0].clamp(-28.0, 42.0), t[1].clamp(-40.0, 40.0), t[2].clamp(-26.0, 26.0)]);
        }
    }
    let (spin, _) = m.stance(pose);
    let parent = m.bones[tip].parent.map_or(turn([0.0; 3]), |p| spin[p]);
    set(pose, &m.bones[tip].name.clone(), degrees(&mul(&back(&parent), &kept)).map(|d| d.clamp(-50.0, 50.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a bone is turned about its own length, in degrees, by the way it runs at rest.
    fn twist(m: &Model, pose: &Pose, bone: &str, next: &str) -> f64 {
        let id = |n: &str| m.bones.iter().position(|b| b.name == n).expect("a bone");
        let (spin, _) = m.stance(pose);
        let own = mul(&back(&spin[m.bones[id(bone)].parent.expect("a parent")]), &spin[id(bone)]);
        let along = m.bones[id(next)].at - m.bones[id(bone)].at;
        let left = mul(&back(&arc(along, apply(&own, along), 1.0)), &own);
        (0.5 * (left[0][0] + left[1][1] + left[2][2] - 1.0)).clamp(-1.0, 1.0).acos().to_degrees()
    }

    #[test]
    fn an_arm_that_is_taken_somewhere_does_not_wring_its_shoulder() {
        let m = crate::parts::base("woman").expect("a base").build();
        let start: Pose = vec![("leftUpperArm".into(), [4.0, 0.0, -68.0]), ("rightUpperArm".into(), [4.0, 0.0, 68.0])];
        let id = |n: &str| m.bones.iter().position(|b| b.name == n).expect("a bone");
        for goal in [[0.42, 1.0, 0.30], [0.22, 1.25, 0.45], [0.40, 1.65, 0.10], [0.05, 1.15, 0.36], [0.35, 0.95, -0.28], [0.70, 1.30, 0.05], [0.20, 1.45, 0.25], [0.25, 0.95, 0.20]] {
            for side in ["left", "right"] {
                let f = if side == "left" { 1.0 } else { -1.0 };
                let to = Vec3::new(f * goal[0], goal[1], goal[2]);
                // As a finger takes it there: in small steps, each from the last.
                let mut pose = start.clone();
                let grip = if side == "left" { "hand_l" } else { "hand_r" };
                let from = m.stance(&pose).1[id(&format!("{side}Hand"))];
                for k in 1..=8 {
                    pose = solve(&m, &pose, grip, from + (to - from) * (f64::from(k) / 8.0)).expect("a pose");
                }
                let end = m.stance(&pose).1[id(&format!("{side}Hand"))];
                let long = m.bones[id(&format!("{side}Hand"))].at.x.abs() - m.bones[id(&format!("{side}UpperArm"))].at.x.abs();
                if (to - m.bones[id(&format!("{side}UpperArm"))].at).len() < 0.98 * long {
                    assert!((end - to).len() < 0.02, "{side} {goal:?}: the hand came to {end:?}");
                }
                let (up, low) = (twist(&m, &pose, &format!("{side}UpperArm"), &format!("{side}LowerArm")), twist(&m, &pose, &format!("{side}LowerArm"), &format!("{side}Hand")));
                assert!(up < 40.0 && low < 40.0, "{side} {goal:?}: the arm is wrung by {up:.0} at the shoulder and {low:.0} at the elbow");
            }
        }
    }
}
