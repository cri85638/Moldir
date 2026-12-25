//! A quick look at a character without the language around it, for working on this crate:
//! `cargo run --release -p sculta-anime --example lab -- out.png front 800 girl "eyes cat gap=1.05; hair bob" stand happy bald`

use sculta_anime::avatar::{Design, Figure, Look};
use sculta_anime::parts::{base, Arg, Part};
use sculta_core::math::Vec3;
use sculta_core::scene::Avatar;

fn part(call: &str) -> Part {
    let mut words = call.split_whitespace();
    let name = words.next().expect("a name");
    let (keys, word): (Vec<&str>, Vec<&str>) = words.partition(|w| w.contains('='));
    let args = keys.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| {
        let arg = match v {
            "true" => Arg::Flag(true),
            "false" => Arg::Flag(false),
            t => t.parse().map_or_else(|_| Arg::Text(t.into()), Arg::Num),
        };
        (k.to_string(), arg)
    });
    Part::new(name, word.first().map(|w| (*w).to_string()), args.collect()).unwrap_or_else(|e| panic!("{call}: {e}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |i: usize, d: &str| a.get(i).cloned().unwrap_or_else(|| d.into());
    let mut c = base(&get(3, "girl")).expect("base");
    for p in get(4, "").split(';').filter(|p| !p.trim().is_empty()) {
        c.apply(&part(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    }
    let design = Design { character: c, props: vec![], pose: get(5, "relaxed"), face: get(6, "calm") };
    let start = std::time::Instant::now();
    let f = Figure::new(design, &Look { show: &get(7, "all"), at: Vec3::ZERO, turn: 0.0 }).expect("figure");
    let built = start.elapsed();
    let png = f.picture(&[], &[], &get(1, "front"), get(2, "800").parse().expect("size")).expect("view");
    std::fs::write(get(0, "lab.png"), png).expect("write");
    eprintln!("{} built {built:.0?}, all {:.0?}", f.summary(), start.elapsed());
    if get(0, "").ends_with("keep.png") {
        std::fs::write(get(0, "").replace(".png", ".vrm"), f.file()).expect("write");
    }
}
