//! The published organic examples and the skill's snippet must run clean as written.

use sculta_core::Scene;
use sculta_lang::{eval_script, Dialect};

fn runs_clean(name: &str, script: &str) {
    let mut s = Scene::new();
    s.strict_manifold = true;
    let obs = eval_script(&mut s, Dialect::Pipe, script).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(obs.warnings.is_empty(), "{name}: {:?}", obs.warnings);
    assert_eq!(s.part_names().len(), 1, "{name}");
}

#[test]
fn examples_run_without_a_warning() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut found = 0;
    for entry in std::fs::read_dir(format!("{root}/examples/organic")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "sculta") {
            runs_clean(&path.display().to_string(), &std::fs::read_to_string(&path).unwrap());
            found += 1;
        }
    }
    assert!(found >= 4, "{found}");
    let skill = std::fs::read_to_string(format!("{root}/skills/sculta-organic/SKILL.md")).unwrap();
    let snippets: Vec<&str> = skill.split("```sculta\n").skip(1).filter_map(|s| s.split("```").next()).collect();
    assert!(!snippets.is_empty());
    for (i, s) in snippets.iter().enumerate() {
        runs_clean(&format!("skill snippet {i}"), s);
    }
}
