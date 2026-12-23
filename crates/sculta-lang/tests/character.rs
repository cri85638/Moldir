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
    let s = run("hero = character(\"girl\", hair=\"ponytail\")").unwrap();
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
    let s = run("_hat = cone(0.15, 0.02, 0.3, z0=0)\na = character(at=(1,2,0), rot=90, wear=[(\"head\", _hat)])").unwrap();
    let m = s.get_part("a").unwrap();
    let (lo, hi) = m.verts.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.x), r.1.max(p.x)));
    assert!((0.5 * (lo + hi) - 1.0).abs() < 0.2, "stands at x=1, got {lo}..{hi}");
    let top = m.verts.iter().map(|p| p.z).fold(0.0, f64::max);
    assert!(top > 1.8, "the hat is on, top at {top}");
}

#[test]
fn errors_name_the_choices() {
    for (code, hint) in [
        ("a = character(\"girl\", top=\"armor\")", "hoodie"),
        ("a = character(\"girl\", wear=[(\"foot\", box(1,1,1))])", "hand_r"),
        ("a = character(\"girl\", wear=box(1,1,1))", "hand_r"),
        ("a = character(\"girl\", hat=true)", "hat"),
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
    assert_eq!(seen, 5);
}
