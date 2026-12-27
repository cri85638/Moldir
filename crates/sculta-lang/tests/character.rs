//! `character(...)` in scripts: a part that keeps its rig while it is left alone.

use sculta_core::Scene;
use sculta_lang::{eval_script, spec_topic, Dialect};
use std::path::Path;

fn run(code: &str) -> Result<Scene, String> {
    let mut scene = Scene::new();
    scene.strict_manifold = true;
    eval_script(&mut scene, Dialect::Pipe, code)?;
    Ok(scene)
}

#[test]
fn a_character_draws_itself_and_writes_vrm() {
    let s = run("hero = character(\"girl\", [hair(\"ponytail\")])").unwrap();
    let a = s.avatar(None).expect("a character");
    assert!(a.file().starts_with(b"glTF"));
    assert_eq!(s.export_part_glb_bytes(None).unwrap(), a.file());
    let png = s.render_preview_view_bytes_with_mode(None, 200, "quad", sculta_core::RenderMode::Shaded).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert!(s.strict_manifold, "strict mode is only lifted for the character itself");
    let obs = s.observe(1.0, None);
    assert!(obs.text.starts_with("OK") && obs.text.contains("expressions"), "{}", obs.text);
}

#[test]
fn changing_the_mesh_drops_the_rig() {
    let s = run("a = character()\nb = box(1,1,1)").unwrap();
    assert!(s.avatar(Some("a")).is_some() && s.avatar(Some("b")).is_none());
    let mut s = s;
    s.strict_manifold = false;
    eval_script(&mut s, Dialect::Pipe, "a = a | move(1,0,0)").unwrap();
    assert!(s.avatar(Some("a")).is_none());
    let e = s.export(Path::new("/nonexistent/a.vrm"), Some("a")).unwrap_err().to_string();
    assert!(e.contains("character(...)"), "{e}");
}

#[test]
fn placing_and_wearing() {
    let s = run("_hat = cone(0.15, 0.02, 0.3, z0=0)\na = character(\"girl\", [prop(\"head\", _hat)], at=(1,2,0), rot=90)").unwrap();
    let m = s.get_part("a").unwrap();
    let (lo, hi) = m.verts.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.x), r.1.max(p.x)));
    assert!((0.5 * (lo + hi) - 1.0).abs() < 0.2, "stands at x=1, got {lo}..{hi}");
    let top = m.verts.iter().map(|p| p.z).fold(0.0, f64::max);
    assert!(top > 1.8, "the hat is on, top at {top}");
}

#[test]
fn parts_are_values_that_can_be_kept_and_adjusted() {
    let s = run("_look = [hair(\"bob\"), eyes(\"cat\", gap=1.05)]\na = character(\"girl\", _look)\nb = character(\"girl\", _look + [eyes(gap=0.95)])\nc = character(\"girl\", _look)").unwrap();
    let iris = |n: &str| {
        let m = s.get_part(n).unwrap();
        let k = m.materials.iter().position(|m| m.name == "iris").unwrap();
        m.faces.iter().filter(|f| usize::from(f.mat_id) == k).flat_map(|f| f.verts.iter().map(|v| m.verts[*v].x)).fold(0.0, f64::max)
    };
    assert!(iris("a") - iris("b") > 0.002 && (iris("a") - iris("c")).abs() < 1e-12);
    let said = eval_script(&mut Scene::new(), Dialect::Pipe, "a = character(\"girl\", [body(legs=0.8)])").unwrap();
    assert!(said.warnings.iter().any(|w| w.contains("legs=")), "{:?}", said.warnings);
}

/// The way an agent works: one short call per step, each on top of the last.
#[test]
fn a_finished_character_can_be_changed_part_by_part() {
    let mut s = Scene::new();
    s.strict_manifold = true;
    let mut step = |code: &str| eval_script(&mut s, Dialect::Pipe, code).map(|o| o.text);
    step("_hat = cone(0.15, 0.02, 0.3, z0=0)\na = character(\"girl\", [hair(\"bob\"), wear(\"hoodie\"), prop(\"head\", _hat)], show=\"body\")").unwrap();
    step("a = character(a, show=\"bald\")").unwrap();
    step("a = character(a, [eyes(gap=1.05)], pose=\"wave\")").unwrap();
    step("b = character(a)").unwrap();
    let direct = run("_hat = cone(0.15, 0.02, 0.3, z0=0)\na = character(\"girl\", [hair(\"bob\"), wear(\"hoodie\"), prop(\"head\", _hat), eyes(gap=1.05)], pose=\"wave\")").unwrap();
    assert!(s.avatar(Some("a")).unwrap().file() == direct.avatar(Some("a")).unwrap().file());
    assert_eq!(s.get_part("b").unwrap().verts, direct.get_part("a").unwrap().verts);
    let e = eval_script(&mut s, Dialect::Pipe, "c = character(box(1,1,1))").unwrap_err();
    assert!(e.contains("not a character"), "{e}");
}

#[test]
fn errors_name_the_choices() {
    for (code, hint) in [
        ("a = character(\"girl\", [wear(\"armor\")])", "hoodie"),
        ("a = character(\"girl\", [prop(\"foot\", box(1,1,1))])", "hand_r"),
        ("a = character(\"girl\", [prop(\"head\")])", "mesh"),
        ("a = character(\"girl\", box(1,1,1))", "eyes()"),
        ("a = character(\"girl\", [eyes(size=2)])", "width"),
        ("a = character(\"girl\", hat=true)", "parts"),
        ("a = character(\"girl\", show=\"feet\")", "bald"),
        ("a = character(\"girl\", look=\"back\")", "ahead"),
        ("a = character(\"girl\", look=(2,0))", "-1 to 1"),
        ("a = character(\"girl\", hands=\"claw\")", "thumbs_up"),
        ("a = character(\"girl\", hands=(\"open\",\"claw\"))", "thumbs_up"),
    ] {
        let e = run(code).err().unwrap_or_else(|| panic!("{code} should fail"));
        assert!(e.contains(hint), "{code}: {e}");
    }
}

#[test]
fn the_examples_work() {
    let topic = spec_topic("anime").unwrap();
    let code = topic.split("EXAMPLES:\n").nth(1).expect("examples");
    let s = run(code).unwrap_or_else(|e| panic!("{e}"));
    assert!(s.avatar(Some("aoi")).is_some() && s.avatar(Some("ryu")).is_some());
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/anime");
    let mut seen = 0;
    for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "sculta")) {
        let s = run(&std::fs::read_to_string(&f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        assert!(s.avatar(None).is_some(), "{}", f.display());
        seen += 1;
    }
    assert_eq!(seen, 11);
}

/// The help names every word and key there is, or nobody finds them.
#[test]
fn the_help_names_every_part_word_and_key() {
    let topic = spec_topic("anime").unwrap();
    let has = |w: &str| topic.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|t| t == w);
    for (part, words, keys) in sculta_anime::parts::KINDS {
        for w in [part].iter().chain(words.iter()).chain(keys.iter()) {
            assert!(has(w), "{part}: {w} is not in the topic");
        }
    }
}

/// The eyes turn in pictures; the file keeps them straight and says how far they can go.
#[test]
fn eyes_look_where_they_are_told() {
    let s = run("a = character(\"girl\", look=\"left\")\nb = character(\"girl\")\nc = character(b, [], look=(1, 0))").unwrap();
    let [a, b, c] = ["a", "b", "c"].map(|n| s.avatar(Some(n)).unwrap());
    let quad = |x: &dyn sculta_core::scene::Avatar| x.picture(&[], &[], "front", 300);
    assert!(quad(a) != quad(b) && quad(a) == quad(c));
    let text = String::from_utf8_lossy(&a.file()).into_owned();
    assert!(text.contains("leftEye") && text.contains("rangeMapHorizontalInner"));
}
