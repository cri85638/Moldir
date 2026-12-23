//! The ready-made person must stay sound and recognisable across its whole range of settings.

use sculta_core::math::Vec3;
use sculta_core::organic::human::{Arm, Hair, Human, Leg, Outfit, POSES};
use sculta_core::organic::{sculpt, Figure, SculptOptions, Sculpted};
use sculta_core::{MeshInvariants, PolyMesh};
use std::collections::HashMap;

fn make(h: &Human, detail: f64) -> (Sculpted, Figure) {
    let fig = h.build().expect("settings in range");
    let opts = SculptOptions { detail, blend: 0.02, color: h.skin, max_faces: 200_000, op_id: 1 };
    (sculpt(&fig.clay, &opts).expect("figure"), fig)
}

/// Outlines of the mesh cut by the plane `axis = at`, keeping only points `keep` accepts.
fn outlines(m: &PolyMesh, axis: usize, at: f64, keep: impl Fn(Vec3) -> bool) -> usize {
    // Every face the plane crosses joins two crossed edges; loops are the connected groups.
    let mut group: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    fn top(g: &mut HashMap<(usize, usize), (usize, usize)>, e: (usize, usize)) -> (usize, usize) {
        let p = *g.entry(e).or_insert(e);
        if p == e { e } else { top(g, p) }
    }
    for f in &m.faces {
        let n = f.verts.len();
        let mut hit = Vec::new();
        for i in 0..n {
            let (a, b) = (f.verts[i], f.verts[(i + 1) % n]);
            let (pa, pb) = (m.verts[a], m.verts[b]);
            if (pa.to_array()[axis] < at) != (pb.to_array()[axis] < at) && keep((pa + pb) * 0.5) {
                hit.push((a.min(b), a.max(b)));
            }
        }
        for w in hit.windows(2) {
            let (a, b) = (top(&mut group, w[0]), top(&mut group, w[1]));
            group.insert(a, b);
        }
    }
    let edges: Vec<_> = group.keys().copied().collect();
    let mut tops: Vec<_> = edges.into_iter().map(|e| top(&mut group, e)).collect();
    tops.sort_unstable();
    tops.dedup();
    tops.len()
}

#[test]
fn stands_on_the_floor_at_the_height_asked_for() {
    for height in [0.9, 1.75, 1750.0] {
        let (s, _) = make(&Human { height, ..Human::default() }, 0.5);
        let bb = s.mesh.aabb();
        assert!((bb.size().z / height - 1.0).abs() < 0.02, "{height}: {:?}", bb.size());
        assert!(bb.min.z.abs() < 0.005 * height, "{height}: {}", bb.min.z);
    }
}

#[test]
fn hands_have_five_separate_fingers() {
    let mut h = Human::default();
    h.pose("tpose").unwrap();
    let (s, fig) = make(&h, 1.0);
    let hand = fig.anchors.iter().find(|a| a.0 == "hand_l").unwrap().1;
    // Across the four fingers, then across the thumb and the palm beside it.
    assert_eq!(outlines(&s.mesh, 0, hand.x + 0.045, |_| true), 4);
    assert_eq!(outlines(&s.mesh, 0, hand.x - 0.011, |_| true), 2);
    assert_eq!(outlines(&s.mesh, 0, -hand.x - 0.045, |_| true), 4);
}

#[test]
fn arms_and_legs_stay_free_of_the_body() {
    let (s, _) = make(&Human::default(), 1.0);
    assert_eq!(outlines(&s.mesh, 2, 0.5, |_| true), 2, "two shins");
    // Forearms, hanging beside the waist.
    assert_eq!(outlines(&s.mesh, 2, 1.02, |_| true), 3, "two forearms and the body");
    // Below the crotch the thighs are apart too.
    let hips = outlines(&s.mesh, 2, 0.72, |p| p.x.abs() < 0.2);
    assert_eq!(hips, 2, "two thighs");
}

#[test]
fn every_pose_hair_and_outfit_is_one_closed_piece() {
    let mut cases: Vec<(String, Human)> = Vec::new();
    for pose in POSES {
        let mut h = Human::default();
        h.pose(pose).unwrap();
        cases.push(((*pose).to_string(), h));
    }
    let hair = [Hair::None, Hair::Bob, Hair::Long, Hair::Ponytail, Hair::Bun];
    let outfits = [Outfit::Sport, Outfit::Bodysuit, Outfit::Casual];
    for (i, hair) in hair.into_iter().enumerate() {
        for (heads, build) in [(3.0, 0.0), (5.5, 1.0), (8.5, 0.5)] {
            let h = Human {
                heads,
                build,
                hair,
                outfit: outfits[i % 3],
                muscle: (i % 2) as f64,
                figure: 1.0 - build,
                head: [40.0, -15.0, 12.0],
                ..Human::default()
            };
            cases.push((format!("{hair:?} heads {heads} build {build}"), h));
        }
    }
    std::thread::scope(|scope| {
        for lane in cases.chunks(cases.len().div_ceil(3)) {
            scope.spawn(move || {
                for (name, h) in lane {
                    let (s, _) = make(h, 0.6);
                    let inv = MeshInvariants::compute(&s.mesh);
                    assert!(inv.watertight && inv.non_manifold_edges == 0, "{name}: {inv:?}");
                    assert_eq!(s.islands.len(), 1, "{name}: {:?}", s.islands);
                }
            });
        }
    });
}

#[test]
fn a_figure_without_a_pose_is_mirror_symmetric() {
    let (s, _) = make(&Human::default(), 0.6);
    let cell = |v: Vec3| [v.x, v.y, v.z].map(|c| (c * 2e4).round() as i64);
    let all: std::collections::HashSet<_> = s.mesh.verts.iter().map(|v| cell(*v)).collect();
    let lost = s
        .mesh
        .verts
        .iter()
        .filter(|v| {
            let m = cell(Vec3::new(-v.x, v.y, v.z));
            // A vertex on the edge of a rounding step may land in the next one.
            !(-1..=1).any(|a| (-1..=1).any(|b| (-1..=1).any(|c| all.contains(&[m[0] + a, m[1] + b, m[2] + c]))))
        })
        .count();
    assert_eq!(lost, 0);
}

#[test]
fn settings_out_of_range_are_named() {
    let base = Human::default();
    let arm = |out| [Arm { swing: 0.0, out, bend: 0.0, twist: 0.0 }; 2];
    for (h, word) in [
        (Human { height: -1.0, ..base.clone() }, "height"),
        (Human { height: f64::NAN, ..base.clone() }, "height"),
        (Human { heads: 1.0, ..base.clone() }, "heads"),
        (Human { build: 1.5, ..base.clone() }, "build"),
        (Human { arms: arm(400.0), ..base.clone() }, "arm out"),
        (Human { legs: [Leg { swing: 0.0, out: 0.0, bend: -5.0 }; 2], ..base.clone() }, "leg bend"),
        (Human { head: [0.0, 90.0, 0.0], ..base }, "nod"),
    ] {
        let e = h.build().unwrap_err();
        assert!(e.contains(word), "{e}");
    }
    assert!(Human::default().pose("fly").unwrap_err().contains("walk"));
}
