//! Organic modelling through Sculta-Pipe: what a script can write and what it gets back.

use sculta_core::{MeshInvariants, Observation, Scene};
use sculta_lang::{eval_script, op_usage_hint, spec_topic, Dialect};

fn eval(script: &str) -> (Scene, Observation) {
    let mut s = Scene::new();
    s.strict_manifold = true;
    let obs = eval_script(&mut s, Dialect::Pipe, script)
        .unwrap_or_else(|e| panic!("script failed:\n{script}\nerr: {e}"));
    (s, obs)
}

fn fails(script: &str) -> String {
    let mut s = Scene::new();
    eval_script(&mut s, Dialect::Pipe, script).expect_err(script)
}

#[test]
fn clay_is_fused_by_sculpt_or_by_a_public_name() {
    let (s, obs) = eval("_a = [blob(0.5), limb([(0,0,0.4,0.1),(0,0,1,0.05)])]\nx = sculpt(_a)\ny = _a\n");
    assert_eq!(s.part_names().len(), 2);
    assert!(obs.warnings.is_empty(), "{:?}", obs.warnings);
    let (x, y) = (s.get_part("x").unwrap(), s.get_part("y").unwrap());
    assert_eq!(x.verts.len(), y.verts.len());
    assert!((x.aabb().max.z - 1.05).abs() < 0.01, "{:?}", x.aabb());
}

#[test]
fn sym_copies_off_centre_pieces_only() {
    let (s, _) = eval("a = sculpt([blob(0.3), blob(0.1, at=(0.35,0,0))], sym=\"x\", k=0.02)");
    let bb = s.get_part("a").unwrap().aabb();
    assert!((bb.min.x + bb.max.x).abs() < 1e-6 && bb.max.x > 0.44, "{bb:?}");
    let (s, _) = eval("a = sculpt([blob(0.3), blob(0.1, at=(0.35,0,0))], k=0.02)");
    assert!(s.get_part("a").unwrap().aabb().min.x > -0.31);
}

#[test]
fn sculpted_parts_work_with_the_rest_of_the_language() {
    let (s, _) = eval(
        "a = sculpt([blob(0.3), blob(0.12, at=(0,-0.3,0), tag=\"nose\", color=(1,0,0))])\n\
         | mat(\"skin\", color=(1,1,1), roughness=0.8) | mat(\"shine\", color=(1,1,1), roughness=0.1, faces=\"nose\")\n\
         | cut(box(1,1,1, at=(0,0,-0.7))) | move(0,0,1)",
    );
    let m = s.get_part("a").unwrap();
    assert!(MeshInvariants::compute(m).watertight);
    assert!((m.aabb().min.z - 0.8).abs() < 1e-6, "{:?}", m.aabb());
    let shiny = m.materials.iter().position(|x| x.name == "shine").unwrap();
    let nose = m.faces.iter().filter(|f| f.has_tag("nose")).count();
    assert!(nose > 50);
    assert_eq!(m.faces.iter().filter(|f| f.mat_id as usize == shiny).count(), nose);
}

#[test]
fn figures_take_additions_and_report_their_points() {
    let (s, obs) = eval(
        "_p = human(height=1.6, pose=\"tpose\")\n\
         p = sculpt(_p + [blob(0.09, at=(0,0.02,1.62), k=0.01, color=(0.8,0.1,0.1), tag=\"cap\")], detail=0.5)",
    );
    assert!(s.get_part("p").unwrap().faces.iter().any(|f| f.has_tag("cap")));
    for point in ["head=(", "hand_l=(", "hand_r=(", "foot_l=("] {
        assert!(obs.text.contains(point), "{point} missing in {}", obs.text);
    }
    assert!(obs.warnings.is_empty(), "{:?}", obs.warnings);
}

#[test]
fn default_sizes_follow_the_scene_unit() {
    for (script, axis_len) in [
        ("units(\"mm\")\na = sculpt(human(), detail=0.3)", 1750.0),
        ("units(\"cm\")\na = sculpt(human(height=120), detail=0.3)", 120.0),
        ("a = sculpt(human(), detail=0.3)", 1.75),
    ] {
        let (s, _) = eval(script);
        let z = s.get_part("a").unwrap().aabb().size().z;
        assert!((z / axis_len - 1.0).abs() < 0.03, "{script}: {z}");
    }
    let (s, _) = eval("units(\"mm\")\na = sculpt(fish(\"shark\"), detail=0.3)");
    assert!((s.get_part("a").unwrap().aabb().size().y / 3200.0 - 1.0).abs() < 0.05);
}

#[test]
fn figures_can_be_placed_and_turned() {
    let (s, _) = eval("a = sculpt(place(quadruped(\"dog\", height=1), at=(3,0,0), rot=(0,0,90), scale=2), detail=0.4)");
    let bb = s.get_part("a").unwrap().aabb();
    assert!((bb.center().x - 3.0).abs() < 0.8, "{bb:?}");
    // It was twice as long in y as in x; a quarter turn swaps them.
    assert!(bb.size().x > 2.0 * bb.size().y, "{bb:?}");
}

#[test]
fn loose_pieces_and_lowered_detail_are_reported() {
    let (_, obs) = eval("a = sculpt([blob(0.3), blob(0.1, at=(2,0,0))])");
    let w = obs.warnings.join("\n");
    assert!(w.contains("2 separate pieces") && w.contains("(2.000,0.000,0.000)"), "{w}");

    let mut s = Scene::new();
    s.max_faces_per_part = 4_000;
    let obs = eval_script(&mut s, Dialect::Pipe, "a = sculpt([blob(0.3)], detail=4)").unwrap();
    assert!(obs.warnings.join("\n").contains("detail lowered from 4"), "{:?}", obs.warnings);
    assert!(s.get_part("a").unwrap().faces.len() <= 4_000);
}

#[test]
fn mistakes_get_an_answer_that_says_what_to_write() {
    for (script, words) in [
        ("a = sculpt([])", &["at least one"][..]),
        ("a = sculpt([carve(blob(1))])", &["at least one"]),
        ("a = blob(0)", &["positive"]),
        ("a = blob(1, -2, 1)", &["positive"]),
        ("a = limb([(0,0,0,1)])", &["2 to 64"]),
        ("a = limb([(0,0,0),(0,0,1)])", &["(x, y, z, r)"]),
        ("a = sculpt([box(1,1,1)])", &["finished mesh", "blob()"]),
        ("a = sculpt([blob(1)], sym=\"y\")", &["sym", "\"x\""]),
        ("a = sculpt([blob(1)], detail=99)", &["detail", "0.1 and 8"]),
        ("a = sculpt([blob(1), paint(blob(1))])", &["color="]),
        ("a = human(pose=\"fly\")", &["fly", "walk"]),
        ("a = human(hair=\"mohawk\")", &["hair", "ponytail"]),
        ("a = human(arm_l=(1,2))", &["arm_l", "twist"]),
        ("a = quadruped()", &["species", "dog"]),
        ("a = quadruped(\"dragon\")", &["dragon", "bear"]),
        ("a = quadruped(\"horse\", pose=\"sit\")", &["cannot sit"]),
        ("a = bird(\"duck\", wing=1)", &["wing", "wings"]),
        ("a = fish(\"shark\", length=-1)", &["length"]),
    ] {
        let e = fails(script);
        for w in words {
            assert!(e.contains(w), "{script}\n  gave: {e}\n  without: {w}");
        }
    }
}

#[test]
fn the_topic_examples_run_and_every_function_has_a_usage_line() {
    let topic = spec_topic("organic").unwrap();
    let examples = topic.split_once("EXAMPLES:\n").unwrap().1;
    let (s, obs) = eval(&examples.replace("sculpt(_p", "sculpt(detail=0.4, shapes=_p"));
    assert_eq!(s.part_names(), ["hiker", "snowman"], "{}", obs.text);
    assert!(obs.warnings.is_empty(), "{:?}", obs.warnings);
    for name in ["blob", "limb", "block", "carve", "paint", "place", "sculpt", "human", "quadruped", "bird", "fish"] {
        assert!(op_usage_hint(name).is_some_and(|u| u.starts_with(name)), "{name}");
        assert!(topic.contains(&format!("{name}(")), "{name} is not in the topic");
    }
}

#[test]
fn unchanged_figures_come_from_the_cache() {
    let script = "a = sculpt(quadruped(\"cat\"), detail=0.4)";
    let mut s = Scene::new();
    s.enable_op_cache(64 << 20);
    eval_script(&mut s, Dialect::Pipe, script).unwrap();
    let first = s.get_part("a").unwrap().verts.clone();
    let t = std::time::Instant::now();
    eval_script(&mut s, Dialect::Pipe, script).unwrap();
    let again = t.elapsed();
    assert_eq!(first, s.get_part("a").unwrap().verts);
    let mut fresh = Scene::new();
    let t = std::time::Instant::now();
    eval_script(&mut fresh, Dialect::Pipe, script).unwrap();
    assert!(again * 2 < t.elapsed(), "cached {again:?}, fresh {:?}", t.elapsed());
}

#[test]
fn scripts_with_macros_of_the_same_name_keep_working() {
    let (s, _) = eval(
        "def paint(m) = m | mat(\"red\", color=(1,0,0))\n\
         def block(w) = box(w, w, w)\n\
         def place(m, x) = m | move(x, 0, 0)\n\
         a = block(2) | paint() | place(5)\n\
         human = box(1,1,1, at=(9,0,0))",
    );
    let a = s.get_part("a").unwrap();
    assert_eq!((a.verts.len(), a.materials[0].name.as_str()), (8, "red"));
    assert!((a.aabb().center().x - 5.0).abs() < 1e-9);
    assert_eq!(s.get_part("human").unwrap().verts.len(), 8);
}

#[test]
fn absurd_sizes_are_refused_quickly() {
    let t = std::time::Instant::now();
    for script in [
        "a = blob(1e200)",
        "a = blob(1e-200)",
        "a = human(height=1e-300)",
        "a = human(height=1e300)",
        "a = sculpt(place([blob(1)], scale=1e300))",
        "a = limb([(0,0,0,1),(1e300,0,0,1)])",
    ] {
        let e = fails(script);
        assert!(e.contains("size"), "{script}: {e}");
    }
    let e = fails("a = sculpt([blob(1), paint(blob(1), color=(1,0,0), grow=1e9)])");
    assert!(e.contains("grow"), "{e}");
    assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
    // A softness beyond the figure's own size means no more than "as soft as possible".
    eval("a = sculpt([blob(1), blob(1, at=(1,0,0))], k=1e300)");
}

#[test]
fn pieces_too_small_to_show_are_reported() {
    let (_, obs) = eval("a = sculpt([blob(20), blob(0.004, at=(20,0,0)), blob(0.004, at=(0,20,0))])");
    let w = obs.warnings.join("\n");
    assert!(w.contains("2 pieces are too small"), "{w}");
    let (_, obs) = eval("a = sculpt([blob(1), blob(1, at=(1e6,0,0))])");
    assert!(obs.warnings.join("\n").contains("too small"), "{:?}", obs.warnings);
}

#[test]
fn a_placed_figure_is_not_mirrored_again() {
    let (s, obs) = eval("a = sculpt(place(quadruped(\"dog\"), at=(3,0,0)), sym=\"x\", detail=0.4)");
    assert!(obs.warnings.is_empty(), "{:?}", obs.warnings);
    assert!(s.get_part("a").unwrap().aabb().min.x > 2.0);
}

#[test]
fn sinking_a_painted_area_deeper_than_the_body_still_closes() {
    let (s, _) = eval("a = sculpt([blob(1), paint(blob(0.5, at=(1,0,0)), color=(1,0,0), grow=-1.5)])");
    let inv = MeshInvariants::compute(s.get_part("a").unwrap());
    assert!(inv.watertight && inv.signed_volume < 4.18, "{inv:?}");
}
