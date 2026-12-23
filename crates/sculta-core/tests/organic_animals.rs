//! Every ready-made animal must come out as one closed piece, at size, with its legs and wings.

use sculta_core::organic::quadruped::{Markings, Pose};
use sculta_core::organic::{bird, fish, quadruped, sculpt, Bird, Figure, Fish, Quadruped, SculptOptions, Sculpted};
use sculta_core::MeshInvariants;

fn make(fig: Result<Figure, String>, detail: f64) -> Sculpted {
    let opts = SculptOptions { detail, blend: 0.01, color: [0.5; 3], max_faces: 200_000, op_id: 1 };
    sculpt(&fig.expect("settings in range").clay, &opts).expect("figure")
}

fn assert_sound(what: &str, s: &Sculpted) {
    let inv = MeshInvariants::compute(&s.mesh);
    assert!(inv.watertight && inv.non_manifold_edges + inv.non_manifold_verts == 0, "{what}: {inv:?}");
    assert_eq!(s.islands.len(), 1, "{what}: {:?}", s.islands);
}

/// Run every case on a few threads, since each one sculpts a whole figure.
fn all(cases: Vec<(String, Result<Figure, String>)>, check: impl Fn(&str, &Sculpted) + Sync) {
    std::thread::scope(|scope| {
        for lane in cases.chunks(cases.len().div_ceil(3)) {
            let check = &check;
            scope.spawn(move || {
                for (name, fig) in lane {
                    let s = make(fig.clone(), 0.6);
                    assert_sound(name, &s);
                    check(name, &s);
                }
            });
        }
    });
}

/// How many separate patches the feet leave on a plane at height `z`.
fn footprints(s: &Sculpted, z: f64) -> usize {
    let m = &s.mesh;
    let mut parent: Vec<usize> = (0..m.verts.len()).collect();
    fn top(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    // Join everything below the plane; what stays apart is a separate leg.
    for f in &m.faces {
        if f.verts.iter().all(|&v| m.verts[v].z < z) {
            for &v in &f.verts[1..] {
                let (a, b) = (top(&mut parent, f.verts[0]), top(&mut parent, v));
                parent[a] = b;
            }
        }
    }
    let mut tops: Vec<usize> = (0..m.verts.len())
        .filter(|&v| m.verts[v].z < z * 0.8)
        .map(|v| top(&mut parent, v))
        .collect();
    tops.sort_unstable();
    tops.dedup();
    tops.len()
}

#[test]
fn four_legged_animals_stand_on_four_feet_at_their_height() {
    for name in quadruped::SPECIES {
        let mut q = Quadruped::species(name).unwrap();
        q.height = 1.0;
        let s = make(q.build(), 0.6);
        assert_sound(name, &s);
        assert_eq!(footprints(&s, 0.25), 4, "{name}");
        assert!(s.mesh.aabb().min.z.abs() < 0.01, "{name}");
        // The withers: the top line above the front legs, clear of the neck.
        let withers = s
            .mesh
            .verts
            .iter()
            .filter(|v| v.x.abs() < 0.05 && (-0.12..0.0).contains(&v.y))
            .map(|v| v.z)
            .fold(0.0, f64::max);
        assert!((withers - 0.96).abs() < 0.06, "{name}: {withers}");
    }
}

#[test]
fn every_animal_pose_marking_and_proportion_is_one_closed_piece() {
    let mut cases = Vec::new();
    let markings = [Markings::Plain, Markings::Belly, Markings::Stripes, Markings::Patches, Markings::Socks];
    for (i, name) in quadruped::SPECIES.iter().enumerate() {
        for (j, pose) in [Pose::Stand, Pose::Walk, Pose::Run, Pose::Sit].into_iter().enumerate() {
            let mut q = Quadruped::species(name).unwrap();
            if pose == Pose::Sit && q.build().is_ok() && *name == "horse" {
                continue;
            }
            q.pose = pose;
            q.markings = markings[(i + j) % 5];
            q.floppy = (i + j) % 2 == 0;
            let k = [0.6, 1.0, 1.7][(i + 2 * j) % 3];
            (q.leg, q.neck, q.ear) = (k, 2.3 - k, k);
            (q.body, q.snout, q.tail) = (1.6 - 0.4 * k, k, 2.2 - k);
            q.build = [0.0, 0.5, 1.0][(i + j) % 3];
            cases.push((format!("{name} {pose:?}"), q.build()));
        }
    }
    all(cases, |_, _| {});
}

#[test]
fn a_horse_is_not_asked_to_sit() {
    let mut q = Quadruped::species("horse").unwrap();
    q.pose = Pose::Sit;
    assert!(q.build().unwrap_err().contains("cannot sit"));
}

#[test]
fn birds_stand_on_two_feet_with_wings_open_or_closed() {
    let mut cases = Vec::new();
    for name in bird::SPECIES {
        for wings in [0.0, 0.4, 1.0] {
            let mut b = Bird::species(name).unwrap();
            (b.height, b.wings) = (1.0, wings);
            cases.push((format!("{name} wings {wings}"), b.build()));
        }
        let mut b = Bird::species(name).unwrap();
        (b.height, b.neck, b.leg, b.beak, b.tail, b.head) = (1.0, 2.6, 2.2, 1.8, 0.5, 0.8);
        cases.push((format!("{name} stretched"), b.build()));
    }
    all(cases, |name, s| {
        let bb = s.mesh.aabb();
        assert_eq!(footprints(s, 0.08), 2, "{name}");
        if name.contains("wings 0") && !name.contains("0.4") {
            assert!((bb.size().z - 1.0).abs() < 0.03, "{name}: {:?}", bb.size());
        }
        if name.contains("wings 1") {
            assert!(bb.size().x > 1.8, "{name}: {:?}", bb.size());
        }
    });
}

#[test]
fn fish_keep_their_length_straight_or_curved() {
    let mut cases = Vec::new();
    for name in fish::SPECIES {
        for (bend, fins) in [(0.0, 1.0), (15.0, 1.0), (25.0, 1.6), (-40.0, 0.6)] {
            let mut f = Fish::species(name).unwrap();
            (f.length, f.bend, f.fins) = (1.0, bend, fins);
            cases.push((format!("{name} bend {bend}"), f.build()));
        }
    }
    all(cases, |name, s| {
        let len = s.mesh.aabb().size().y;
        assert!((len - 1.0).abs() < 0.06, "{name}: {len}");
    });
}

/// Regression: a big cell shared an edge with two small ones and only the first was measured.
#[test]
fn a_curved_trout_closes_at_full_detail() {
    for bend in [15.0, 25.0] {
        let mut f = Fish::species("trout").unwrap();
        f.bend = bend;
        assert_sound("trout", &make(f.build(), 1.0));
    }
}

#[test]
fn unknown_species_and_bad_measures_are_explained() {
    assert!(Quadruped::species("dragon").unwrap_err().contains("dog, cat, horse, bear"));
    assert!(Bird::species("dog").unwrap_err().contains("eagle"));
    assert!(Fish::species("cat").unwrap_err().contains("shark"));
    let mut q = Quadruped::species("dog").unwrap();
    q.neck = 9.0;
    assert!(q.build().unwrap_err().contains("neck"));
    let mut b = Bird::species("duck").unwrap();
    b.wings = -1.0;
    assert!(b.build().unwrap_err().contains("wings"));
    let mut f = Fish::species("shark").unwrap();
    f.length = 0.0;
    assert!(f.build().unwrap_err().contains("length"));
}
