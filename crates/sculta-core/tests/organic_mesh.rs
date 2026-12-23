//! The adaptive mesher must return closed, manifold, faithful meshes for any pile of clay.

use sculta_core::math::Vec3;
use sculta_core::organic::field::Rot;
use sculta_core::organic::{sculpt, Clay, Prim, Role, SculptOptions, Sculpted};
use sculta_core::MeshInvariants;

fn opts() -> SculptOptions {
    SculptOptions { detail: 1.0, blend: 0.03, color: [0.8; 3], max_faces: 200_000, op_id: 1 }
}

fn ball(c: [f64; 3], r: f64) -> Clay {
    Clay::new(Prim::blob(Vec3::from_array(c), Vec3::splat(r), Rot::IDENTITY).expect("ball"))
}

fn rod(a: [f64; 3], b: [f64; 3], r0: f64, r1: f64) -> Clay {
    let ctrl = [(Vec3::from_array(a), r0), (Vec3::from_array(b), r1)];
    Clay::new(Prim::limb(&ctrl, false, Vec3::splat(1.0), Rot::IDENTITY).expect("rod"))
}

fn assert_closed(s: &Sculpted, what: &str) -> MeshInvariants {
    let inv = MeshInvariants::compute(&s.mesh);
    assert_eq!((inv.boundary_edges, inv.non_manifold_edges, inv.non_manifold_verts), (0, 0, 0), "{what}");
    assert!(inv.watertight, "{what}: {inv:?}");
    assert!(inv.signed_volume > 0.0, "{what}");
    inv
}

#[test]
fn ball_keeps_its_volume() {
    let s = sculpt(&[ball([0.0; 3], 1.0)], &opts()).unwrap();
    let inv = assert_closed(&s, "ball");
    let exact = 4.0 / 3.0 * std::f64::consts::PI;
    assert!((inv.signed_volume / exact - 1.0).abs() < 0.01, "{}", inv.signed_volume);
    assert_eq!(s.islands.len(), 1);
}

#[test]
fn a_finger_forty_times_thinner_survives_with_its_thickness() {
    let clay = [ball([0.0; 3], 1.0), rod([0.9, 0.0, 0.0], [1.6, 0.0, 0.0], 0.025, 0.025)];
    let s = sculpt(&clay, &opts()).unwrap();
    assert_closed(&s, "finger");
    assert!(s.cells.0 < 0.025 / 2.0 && s.cells.0 < s.cells.1, "cells should shrink on the finger: {:?}", s.cells);
    let r: Vec<f64> = s
        .mesh
        .verts
        .iter()
        .filter(|v| (1.2..1.5).contains(&v.x))
        .map(|v| v.y.hypot(v.z))
        .collect();
    assert!(r.len() > 50, "{}", r.len());
    assert!(r.iter().all(|r| (r / 0.025 - 1.0).abs() < 0.1), "{r:?}");
}

/// Small deterministic generator, so a failure can be repeated from its seed.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn random_piles_are_always_closed_manifolds() {
    std::thread::scope(|scope| {
        for lane in 0..4u64 {
            scope.spawn(move || (1..=60).filter(|s| s % 4 == lane).for_each(random_pile));
        }
    });
}

fn random_pile(seed: u64) {
    {
        let mut d = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let n = d.roll(2.0, 14.0) as usize;
        let mut clay = Vec::new();
        for i in 0..n {
            let c = Vec3::new(d.roll(-1.0, 1.0), d.roll(-1.0, 1.0), d.roll(-1.0, 1.0));
            let turn = Rot::euler_deg(Vec3::new(d.roll(0.0, 360.0), d.roll(0.0, 360.0), d.roll(0.0, 360.0)));
            let prim = match d.roll(0.0, 3.0) as u32 {
                0 => Prim::blob(c, Vec3::new(d.roll(0.03, 0.5), d.roll(0.03, 0.5), d.roll(0.03, 0.5)), turn),
                1 => {
                    let ctrl: Vec<_> = (0..4)
                        .map(|_| {
                            let p = Vec3::new(d.roll(-0.5, 0.5), d.roll(-0.5, 0.5), d.roll(-0.5, 0.5));
                            (c + p, d.roll(0.01, 0.2))
                        })
                        .collect();
                    Prim::limb(&ctrl, true, Vec3::new(d.roll(0.5, 1.5), 1.0, 1.0), turn)
                }
                _ => Prim::block(c, Vec3::new(d.roll(0.05, 0.9), d.roll(0.05, 0.9), d.roll(0.05, 0.9)), d.roll(0.0, 0.1), turn),
            }
            .expect("measures are in range");
            let mut piece = Clay::new(prim);
            if i > 0 {
                piece.role = match d.roll(0.0, 6.0) as u32 {
                    0 => Role::Carve,
                    1 => Role::Paint,
                    _ => Role::Add,
                };
            }
            if piece.role == Role::Paint {
                piece.grow = d.roll(-0.03, 0.05);
                piece.color = Some([1.0, 0.0, 0.0]);
            }
            clay.push(if seed % 2 == 0 { piece.paired_x() } else { piece });
        }
        let o = SculptOptions { detail: 0.3, blend: d.roll(0.0, 0.15), ..opts() };
        // Carving may legitimately remove everything; a mesh that comes back must be sound.
        match sculpt(&clay, &o) {
            Ok(s) => {
                assert_closed(&s, &format!("seed {seed}"));
                assert_eq!(s.detail, o.detail, "seed {seed} needed a second try");
            }
            Err(e) => assert!(e.contains("nothing is left"), "seed {seed}: {e}"),
        }
    }
}

#[test]
fn paired_clay_gives_a_mirror_symmetric_mesh() {
    let clay = [
        ball([0.0, 0.0, 1.0], 0.4),
        rod([0.2, 0.0, 1.2], [0.9, -0.2, 0.6], 0.12, 0.05).paired_x(),
        ball([0.95, -0.2, 0.55], 0.09).paired_x(),
    ];
    let s = sculpt(&clay, &opts()).unwrap();
    assert_closed(&s, "pair");
    let mut right: Vec<[f64; 3]> = s.mesh.verts.iter().map(|v| [-v.x, v.y, v.z]).collect();
    let mut left: Vec<[f64; 3]> = s.mesh.verts.iter().map(|v| v.to_array()).collect();
    let order = |a: &[f64; 3], b: &[f64; 3]| {
        let q = |v: f64| (v * 1e7).round() as i64;
        (q(a[2]), q(a[1]), q(a[0])).cmp(&(q(b[2]), q(b[1]), q(b[0])))
    };
    right.sort_by(order);
    left.sort_by(order);
    for (a, b) in left.iter().zip(&right) {
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < 1e-6, "{a:?} {b:?}");
        }
    }
}

#[test]
fn face_limit_lowers_detail_instead_of_failing() {
    let clay = [ball([0.0; 3], 1.0), rod([0.9, 0.0, 0.0], [1.6, 0.0, 0.0], 0.02, 0.02)];
    let s = sculpt(&clay, &SculptOptions { detail: 8.0, max_faces: 5_000, ..opts() }).unwrap();
    assert!(s.mesh.faces.len() <= 5_000 && s.detail < 8.0);
    assert_closed(&s, "budget");
}

#[test]
fn separate_pieces_are_counted_and_carving_can_empty_the_figure() {
    let s = sculpt(&[ball([0.0; 3], 0.3), ball([2.0, 0.0, 0.0], 0.3)], &opts()).unwrap();
    assert_eq!(s.islands.len(), 2);
    assert!((s.islands[1].center().x.abs() - 1.0).abs() < 1.1);
    let mut hole = ball([0.0; 3], 2.0);
    hole.role = Role::Carve;
    let e = sculpt(&[ball([0.0; 3], 0.3), hole], &opts()).err().unwrap();
    assert!(e.contains("nothing is left"), "{e}");
}

#[test]
fn a_sealed_bubble_is_filled() {
    let mut hollow = ball([0.0; 3], 0.4);
    hollow.role = Role::Carve;
    let s = sculpt(&[ball([0.0; 3], 1.0), hollow], &opts()).unwrap();
    assert_eq!(s.islands.len(), 1);
    assert!(assert_closed(&s, "bubble").signed_volume > 4.1);
}

#[test]
fn colours_and_tags_follow_the_clay() {
    let mut red = ball([0.0; 3], 1.0);
    red.color = Some([1.0, 0.0, 0.0]);
    red.tag = Some("body".into());
    let mut blue = ball([1.4, 0.0, 0.0], 0.5);
    blue.color = Some([0.0, 0.0, 1.0]);
    blue.tag = Some("knob".into());
    let s = sculpt(&[red, blue], &opts()).unwrap();
    for f in &s.mesh.faces {
        assert_eq!(f.colors.len(), f.verts.len());
        let x = f.verts.iter().map(|&v| s.mesh.verts[v].x).sum::<f64>() / f.verts.len() as f64;
        if x < 0.5 {
            assert!(f.has_tag("body") && f.colors[0] == [1.0, 0.0, 0.0, 1.0]);
        } else if x > 1.5 {
            assert!(f.has_tag("knob") && f.colors[0] == [0.0, 0.0, 1.0, 1.0]);
        }
    }
}

#[test]
fn a_close_up_frames_the_spot_asked_for() {
    use sculta_core::render::{parse_view, render_view_png_bytes};
    let mut dot = ball([0.9, 0.0, 0.0], 0.15);
    dot.color = Some([1.0, 0.0, 0.0]);
    let s = sculpt(&[ball([0.0; 3], 1.0), dot], &opts()).unwrap();
    let whole = render_view_png_bytes(&s.mesh, 256, "front").unwrap();
    let near = render_view_png_bytes(&s.mesh, 256, "front@0.9,0,0,0.3").unwrap();
    let away = render_view_png_bytes(&s.mesh, 256, "front@0.9,0,0,30").unwrap();
    assert!(whole != near && near != away);
    // Far away almost everything is background, which compresses to nothing.
    assert!(away.len() < whole.len());

    assert_eq!(parse_view(" ISO ").unwrap(), ("iso".into(), None));
    assert_eq!(parse_view("front@(1, -2, 3.5, 0.2)").unwrap(), ("front".into(), Some([1.0, -2.0, 3.5, 0.2])));
    for bad in ["front@1,2,3", "front@1,2,3,0", "front@a,b,c,d", "front@1,2,3,4,5", "side", "front@1,2,x,3,4"] {
        assert!(parse_view(bad).is_err(), "{bad}");
    }
}
