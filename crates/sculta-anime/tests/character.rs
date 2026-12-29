//! Characters from parts: sound meshes in every style, professional proportions, clothes that do
//! not cut through each other, parts that change nothing but themselves, and a file others read.

use sculta_anime::body::Figure;
use sculta_anime::character::Character;
use sculta_anime::head::eye;
use sculta_anime::mesh::Mesh;
use sculta_anime::model::Model;
use sculta_anime::parts::{base, keep, looking, shown, Arg, Part, BASES, FACES, KINDS, SHOWS};
use sculta_anime::{pose, vrm};
use std::f64::consts::PI;

/// A part from its call: `eyes cat gap=1.05`.
fn part(call: &str) -> Part {
    let mut words = call.split_whitespace();
    let name = words.next().expect("a name");
    let (keys, word): (Vec<&str>, Vec<&str>) = words.partition(|w| w.contains('='));
    let args = keys.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| {
        let arg = match v {
            "true" | "false" => Arg::Flag(v == "true"),
            t if k == "at" && t.contains(',') => {
                let mut place = [0.0; 3];
                place.iter_mut().zip(t.split(',')).for_each(|(c, t)| *c = t.parse().expect("a number"));
                Arg::Points(vec![place])
            }
            t => t.parse().map_or_else(|_| Arg::Text(t.into()), Arg::Num),
        };
        (k.to_string(), arg)
    });
    Part::new(name, word.first().map(|w| (*w).to_string()), args.collect()).unwrap_or_else(|e| panic!("{call}: {e}"))
}

fn design(who: &str, parts: &[&str]) -> Character {
    let mut c = base(who).expect("base");
    for p in parts {
        c.apply(&part(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    }
    c
}

fn piece<'a>(m: &'a Model, name: &str) -> &'a Mesh {
    &m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")).mesh
}

fn bone(m: &Model, name: &str) -> [f64; 3] {
    m.bones.iter().find(|b| b.name == name).unwrap_or_else(|| panic!("no {name}")).at.to_array()
}

fn check(m: &Model, what: &str) {
    assert!((15_000..90_000).contains(&m.triangles()), "{what}: {} triangles", m.triangles());
    sound(m, what);
}

fn sound(m: &Model, what: &str) {
    for p in &m.parts {
        let (g, what) = (&p.mesh, format!("{what}, {}", p.name));
        let n = g.pos.len();
        assert_eq!((g.nrm.len(), g.uv.len(), g.skin.len()), (n, n, n), "{what}: attributes");
        assert!(g.quads.iter().flatten().all(|i| (*i as usize) < n), "{what}: index out of range");
        assert!(g.pos.iter().all(|p| p.to_array().iter().all(|c| c.is_finite())), "{what}: bad position");
        assert!(g.nrm.iter().all(|n| (n.len() - 1.0).abs() < 1e-6), "{what}: bad normal");
        for s in &g.skin {
            let sum: f32 = s.iter().map(|e| e.1).sum();
            assert!((sum - 1.0).abs() < 1e-4, "{what}: weights add up to {sum}");
            assert!(s.iter().all(|e| (e.0 as usize) < m.bones.len()), "{what}: unknown bone");
        }
    }
}

#[test]
fn every_word_gives_sound_meshes() {
    // Each word of each part once, spread over the bases. Those of eyes and brows, of which there
    // are most, need no more than a head.
    const FACE: [&str; 4] = ["eyes", "lashes", "iris", "brows"];
    for i in 0..FACE.iter().map(|k| words(k).len()).max().expect("words") {
        let calls = FACE.map(|k| format!("{k} {}", words(k)[i % words(k).len()]));
        let who = BASES[i % BASES.len()];
        sound(&head(who, &calls.each_ref().map(String::as_str)), &format!("{who} {calls:?}"));
    }
    let longest = KINDS.iter().filter(|k| !FACE.contains(&k.0)).map(|k| k.1.len()).max().expect("kinds");
    // Four at a time.
    let one = |i: usize| {
        let call = |k: &(&str, &[&str], &[&str])| match (k.0, k.1[i % k.1.len()]) {
            // These need a place, and a sticker something to lie on.
            ("sticker", w) => format!("sticker {w} at=0.5,0.5"),
            ("reach", w) => format!("reach {w} at=0.3,-0.3,1"),
            ("layer", "none") => "layer top".into(),
            (name, w) => format!("{name} {w}"),
        };
        let calls: Vec<String> = KINDS.iter().filter(|k| !k.1.is_empty() && !matches!(k.0, "strand" | "strands" | "print")).map(call).collect();
        let mut calls: Vec<&str> = calls.iter().map(String::as_str).collect();
        // Some builds and clothes are for grown-ups, and one of them for women only.
        let takes = |calls: &[&str]| [BASES[i % BASES.len()], "woman", "man"].into_iter().find(|who| { let mut c = base(who).expect("base"); calls.iter().all(|w| c.apply(&part(w)).is_ok()) });
        let who = takes(&calls).unwrap_or_else(|| {
            // And one face is that of a child.
            calls.retain(|c| *c != "head little");
            takes(&calls).unwrap_or_else(|| panic!("nobody takes {calls:?}"))
        });
        check(&design(who, &calls).build(), &format!("{who} {calls:?}"));
    };
    std::thread::scope(|s| {
        for k in 0..4 {
            s.spawn(move || (k..longest).step_by(4).for_each(one));
        }
    });
}

/// What is worn on the head and the body at the beach, in all its kinds.
#[test]
fn things_for_the_beach_are_sound() {
    let mut calls: Vec<String> = ["sun", "bucket", "panama", "visor", "bandana", "swim_cap", "swim_hood"].iter().map(|k| format!("wear hat kind={k}")).collect();
    for at in ["eyes", "head"] {
        calls.extend(["classic", "round", "heart", "cat"].iter().map(|k| format!("wear sunglasses kind={k} at={at}")));
        calls.extend(["goggles", "snorkel"].iter().map(|w| format!("wear {w} at={at}")));
    }
    for (i, call) in calls.iter().enumerate() {
        let m = design(["girl", "man"][i % 2], &[call]).build();
        sound(&m, call);
        assert!(m.parts.iter().any(|p| p.name.starts_with("hat") || p.name == "lenses"), "{call}: nothing is worn");
        // No hair is seen under a cap for swimming.
        assert_eq!(m.parts.iter().any(|p| p.name == "hair"), !call.contains("swim_"), "{call}");
    }
    let all = ["wear necklace kind=lei", "wear bracelets", "wear anklet", "wear beach_bag", "wear towel", "wear waist_bag", "wear flip_flops"];
    for who in BASES {
        let m = design(who, &all).build();
        check(&m, who);
        for name in ["flower", "necklace", "bag", "towel", "straps"] { assert!(!piece(&m, name).pos.is_empty(), "{who}: no {name}") }
    }
    // Only one thing is worn before the eyes.
    let m = design("girl", &["wear glasses", "wear goggles", "wear sunglasses"]).build();
    assert_eq!(m.parts.iter().filter(|p| p.name == "glasses").count(), 1);
}

/// Suits are for grown-ups alone, whatever they are called; loose clothes for the beach are for everybody.
#[test]
fn beach_clothes_know_who_wears_them() {
    let grown = ["wear bikini_top", "wear bikini_bottom", "wear rash_guard", "wear wetsuit", "wear burkini", "wear crochet_dress", "wear pareo kind=dress", "wear swimsuit kind=sport"];
    let all = ["wear trunks kind=board", "wear camp_shirt", "wear beach_shirt", "wear tank", "wear towel_poncho", "wear life_vest", "wear pareo", "wear shorts kind=cutoff", "wear pants kind=linen", "wear kaftan", "wear beach_robe", "wear maxi_dress"];
    for who in ["girl", "boy"] {
        for call in grown { assert!(base(who).expect("base").apply(&part(call)).is_err(), "{who}: {call}") }
        for call in all {
            let m = design(who, &[call]).build();
            assert!(m.parts.iter().any(|p| matches!(p.name, "top" | "shirt" | "coat" | "jacket")), "{who} stays dressed: {call}");
            assert!(design(who, &[call]).uncovered(&m).is_empty(), "{who}: {call}");
        }
        assert!(base(who).expect("base").apply(&part("wear trunks kind=brief")).is_err());
    }
    // Put on a grown-up who is then made younger, they go.
    let mut c = design("woman", &["wear bikini_top", "wear bikini_bottom kind=pleated"]);
    c.shape = base("girl").expect("base").shape;
    let m = c.build();
    assert!(!m.parts.iter().any(|p| p.name.starts_with("swim")) && c.uncovered(&m).is_empty(), "{:?}", m.parts.iter().map(|p| p.name).collect::<Vec<_>>());
    // A man wears trunks.
    assert!(base("man").expect("base").apply(&part("wear bikini_top")).is_err());
}

/// A swimsuit and the light skin under one are for grown-ups alone, in whatever order it is asked.
#[test]
fn swimwear_is_for_grown_ups() {
    let parts = ["wear swimsuit pattern=window", "tan_lines bikini", "wear choker", "wear rubber_boots"];
    let m = design("woman", &parts).build();
    check(&m, "swimsuit");
    for name in ["swimsuit", "tan_lines", "choker", "shoe_tops"] {
        assert!(!piece(&m, name).pos.is_empty(), "no {name}");
    }
    assert!(!m.parts.iter().any(|p| matches!(p.name, "top" | "skirt")), "a swimsuit comes in place of top and skirt");
    for who in ["girl", "boy"] {
        for call in &parts[..2] {
            assert!(base(who).expect("base").apply(&part(call)).is_err(), "{who}: {call}");
        }
        // Put on a grown-up who is then made younger, it goes.
        let mut c = design("woman", &parts);
        c.shape = base(who).expect("base").shape;
        let m = c.build();
        assert!(!m.parts.iter().any(|p| matches!(p.name, "swimsuit" | "tan_lines")) && m.parts.iter().any(|p| p.name == "top"), "{who} stays dressed");
    }
}

/// Whatever cut is asked for, the suit is sound and goes on covering bust, seat and crotch.
#[test]
fn every_cut_of_a_swimsuit_covers() {
    const LOW: &str = "wear swimsuit pattern=window neck=0 back=0 straps=0.6 legs=0 window_width=0.4 window_height=0.4 window_drop=1 seam=0.5";
    const HIGH: &str = "wear swimsuit pattern=window neck=1 back=1 straps=1.6 legs=1 window_width=1.15 window_height=1.15 window_drop=0 seam=2.5";
    for call in [LOW, HIGH] {
        let c = design("woman", &[call]);
        let (f, m) = (Figure::new(c.shape), c.build());
        check(&m, call);
        let suit = piece(&m, "swimsuit");
        let near = |x: f64, share: f64, front: bool| suit.pos.iter().any(|p| (p.x - x).abs() < 0.012 && (p.y - f.y(share)).abs() < 0.012 && (p.z > 0.0) == front);
        let joint = f.shoulder().x;
        for (x, share) in [(0.0, 0.850), (0.45 * joint, 0.845), (0.75 * joint, 0.845)] {
            assert!(near(x, share, true), "{call}: bare at {x:.3}, {share} in front");
        }
        for x in [0.0, 0.35 * joint, 0.60 * joint] {
            assert!(near(x, 0.620, false), "{call}: bare at {x:.3} behind");
        }
    }
    for bad in ["legs=1.2", "window_height=1.5", "window_drop=-1", "straps=0.1"] {
        assert!(base("woman").expect("base").apply(&part(&format!("wear swimsuit {bad}"))).is_err(), "{bad}");
    }
}

/// A pose can be written out bone by bone.
#[test]
fn poses_take_single_bones() {
    let m = design("woman", &[]).build();
    let (rest, up) = (shown(&m, "t", "calm", &[]).expect("t"), shown(&m, "t; leftUpperArm 0 0 60", "calm", &[]).expect("bones"));
    assert!(bone(&up, "leftHand")[1] > bone(&rest, "leftHand")[1] + 0.2);
    assert_eq!(bone(&up, "rightHand"), bone(&rest, "rightHand"));
    for bad in ["nowhere", "t; leftWing 0 0 1", "t; head 0 0", "t; head 0 0 x", "t; head 0 0 999"] {
        assert!(shown(&m, bad, "calm", &[]).is_err(), "{bad}");
    }
}

#[test]
fn extreme_measures_still_build() {
    for parts in [
        ["body heads=5 height=0.3 legs=0.6 waist=1.5 bust=3 glutes=3 muscle=2", "head width=1.2 crown=1.25 chin=1.5", "eyes height=1.9 width=1.5 tilt=15", "hair wavy spiky=1 volume=2 wave=1.5", "hairback length=4.5", "wear hoodie fit=2.5"],
        ["body heads=8.5 height=2.5 legs=1.25 waist=0.7", "head width=0.8 crown=0.8 chin=0.6", "eyes height=0.5 width=0.6 lid=0.7", "hair short spiky=0 volume=0", "lock angle=180 length=4.5 width=0.25 lift=0.3", "wear skirt flare=2 hem=0.08"],
    ] {
        check(&design("girl", &parts).build(), &format!("{parts:?}"));
    }
}

/// The measures finished avatars share; the bases must keep them.
#[test]
fn bases_have_professional_proportions() {
    for who in ["girl", "boy", "woman", "man"] {
        let c = design(who, &[]);
        let (m, h) = (c.build(), c.shape.height);
        for (name, low, high) in [("leftUpperLeg", 0.52, 0.56), ("leftLowerLeg", 0.30, 0.34), ("leftFoot", 0.05, 0.08), ("leftUpperArm", 0.78, 0.82)] {
            let y = bone(&m, name)[1] / h;
            assert!((low..=high).contains(&y), "{who}: {name} at {y:.3} of the height");
        }
        assert!((6.5..=7.4).contains(&c.shape.heads) && c.odd_proportions().is_empty(), "{who}: {:?}", c.odd_proportions());
        // The skull is almost as deep as it is high, the nose left out.
        let face = piece(&m, "face");
        let head = h / c.shape.heads;
        let (front, back) = face.pos.iter().filter(|p| p.y > h - 0.45 * head).fold((f64::MIN, f64::MAX), |r, p| (r.0.max(p.z), r.1.min(p.z)));
        assert!((0.82..0.95).contains(&((front - back) / head)), "{who}: skull depth {:.2}", (front - back) / head);
        // Eyes wider than high.
        let [wide, high] = opening(&m);
        assert!(wide / high > 1.2, "{who}: startled eyes, {:.3} x {:.3}", wide / head, high / head);
    }
    let odd = design("girl", &["body legs=0.8", "eyes height=1.6"]).odd_proportions();
    assert!(odd.iter().any(|w| w.contains("legs=")) && odd.iter().any(|w| w.contains("eyes(")), "{odd:?}");
}

/// Limbs, shoulders, hands and feet as on the bodies character artists make: a shin a little longer
/// than the thigh, both halves of the arm alike, fingertips down to the thigh, a foot nearly as
/// long as the forearm.
#[test]
fn bodies_have_human_anatomy() {
    for who in BASES {
        let c = design(who, &[]);
        let (f, h, m) = (Figure::new(c.shape), c.shape.height, c.mannequin());
        let at = |n: &str| { let [x, y, z] = bone(&m, n); sculta_core::math::Vec3::new(x, y, z) };
        let far = |a: &str, b: &str| (at(a) - at(b)).len() / h;
        let (thigh, shin) = (far("leftUpperLeg", "leftLowerLeg"), far("leftLowerLeg", "leftFoot"));
        assert!((0.78..1.02).contains(&(thigh / shin)), "{who}: thigh {thigh:.3}, shin {shin:.3}");
        let (upper, fore) = (far("leftUpperArm", "leftLowerArm"), far("leftLowerArm", "leftHand"));
        assert!((0.90..1.15).contains(&(upper / fore)), "{who}: upper arm {upper:.3}, forearm {fore:.3}");
        let skin = piece(&m, "body");
        let tip = skin.pos.iter().map(|p| p.x).fold(0.0, f64::max);
        let (reach, crotch, knee) = ((at("leftUpperArm").y - (tip - f.shoulder().x)) / h, f.y(0.550) / h, f.y(0.367) / h);
        assert!(reach < crotch - 0.02 && reach > knee + 0.06, "{who}: fingertips at {reach:.3}");
        assert!((0.095..0.125).contains(&((tip - at("leftHand").x) / h)), "{who}: hand {:.3}", (tip - at("leftHand").x) / h);
        // Over the arms the shoulders are as wide as the hips, wider on men.
        let shoulders = f.shoulder().x + 0.028 * f.girth;
        let hips = (0..=90).map(|d| f.torso(0.0).at(f64::from(d).to_radians() * 2.0, f.y(0.600)).x).fold(0.0, f64::max);
        let least = if who == "man" || who == "boy" { 1.08 } else { 0.96 };
        assert!(shoulders / hips > least, "{who}: shoulders to hips {:.2}", shoulders / hips);
        // With shoes off the same feet show below trousers.
        let bare = design(who, &["wear pants", "wear barefoot"]).build();
        assert!(!bare.parts.iter().any(|p| ["shoes", "soles", "feet", "socks"].contains(&p.name)), "{who}: still in shoes");
        assert!(piece(&bare, "body").pos.iter().any(|p| p.z > at("leftFoot").z + 0.08 * h && p.y < 0.03 * h), "{who}: no toes");
        // Bare feet stand flat on the ground, heel behind the ankle and toes well ahead of it.
        let low = skin.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let foot: Vec<_> = skin.pos.iter().filter(|p| p.y < low + 0.03 * h && p.x > 0.0).collect();
        let (heel, toe) = foot.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.z), r.1.max(p.z)));
        assert!((0.115..0.160).contains(&((toe - heel) / h)) && heel < at("leftFoot").z - 0.01 * h, "{who}: foot {:.3}", (toe - heel) / h);
    }
}

/// Lowest skin of the head above a place under it, in head heights over the chin, or none.
fn underside(m: &Model, c: &Character, x: f64, z: f64) -> Option<f64> {
    let head = c.shape.height / c.shape.heads;
    let chin = c.shape.height - head;
    let at = bone(m, "head");
    let (px, pz) = (x * head, at[2] + z * head);
    ["face", "neck"]
        .into_iter()
        .flat_map(|n| { let g = piece(m, n); g.triangles().map(|t| t.map(|i| g.pos[i as usize])) })
        .filter_map(|[a, b, c]| {
            let d = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            if d.abs() < 1e-14 {
                return None;
            }
            let u = ((px - a.x) * (c.z - a.z) - (c.x - a.x) * (pz - a.z)) / d;
            let v = ((b.x - a.x) * (pz - a.z) - (px - a.x) * (b.z - a.z)) / d;
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then(|| (a.y + u * (b.y - a.y) + v * (c.y - a.y) - chin) / head)
        })
        .reduce(f64::min)
}

/// From the chin the jaw runs back almost level and meets the neck low, as finished avatars do.
/// When its underside rises right behind the chin, the jaw looks pushed in at 45 degrees.
#[test]
fn the_jaw_is_not_pushed_up_behind_the_chin() {
    for who in BASES {
        let c = design(who, &[]);
        let m = c.build();
        for (x, z, most) in [(0.03, 0.22, 0.035), (0.10, 0.20, 0.070), (0.10, 0.27, 0.065), (0.15, 0.17, 0.095), (0.18, 0.12, 0.13)] {
            let y = underside(&m, &c, x, z).unwrap_or_else(|| panic!("{who}: nothing above {x}, {z}"));
            assert!((-0.02..=most).contains(&y), "{who}: the jaw at x={x} z={z} is {y:.3} above the chin, at most {most} is usual");
        }
    }
}

/// The chin of a woman ends in a curve, not in a point: a little above its tip the face already has
/// some width, also when the chin is long.
#[test]
fn chins_of_women_are_round() {
    for parts in [&["nose"][..], &["head chin=1.05 point=0.3"], &["head chin=1.15"], &["head chin=1.07 point=0.3 jaw=0.97 cheeks=0.95"]] {
        let c = design("woman", parts);
        let m = head("woman", parts);
        let unit = c.shape.height / c.shape.heads;
        let face = &piece(&m, "face").pos;
        let tip = face.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let wide = |h: f64| face.iter().filter(|p| (p.y - tip) / unit < h).map(|p| p.x).fold(0.0, f64::max) / unit;
        assert!(wide(0.02) > 0.050, "{parts:?}: the chin is {:.3} wide", wide(0.02));
    }
}

/// `tip` rounds off the tip of the chin of every face, and nothing else: the face stays as long as it is, and
/// from the mouth up as wide.
#[test]
fn any_chin_can_be_rounded_off() {
    for (who, look) in [("girl", "soft"), ("girl", "elegant"), ("woman", "sharp"), ("man", "mature"), ("boy", "keen")] {
        let [low, usual, high] = ["tip=0", "", "tip=1"].map(|t| {
            let c = design(who, &[&format!("head {look} {t}")]);
            let unit = c.shape.height / c.shape.heads;
            let m = c.build();
            let face = &piece(&m, "face").pos;
            let tip = face.iter().map(|p| p.y).fold(f64::MAX, f64::min);
            let wide = |a: f64, b: f64| face.iter().filter(|p| (a..b).contains(&((p.y - tip) / unit))).map(|p| p.x).fold(0.0, f64::max) / unit;
            [wide(-0.001, 0.025), wide(0.24, 0.30), tip / unit]
        });
        assert!(usual[0] > low[0] * 1.10 && high[0] > usual[0] * 1.10, "{who} {look}: the chin is {:.3}, {:.3} and {:.3} wide", low[0], usual[0], high[0]);
        assert!((low[1] - high[1]).abs() < 0.004 && (low[2] - high[2]).abs() < 0.004, "{who} {look}: {low:?} became {high:?}");
    }
}

/// Eyes stay a modest share of the face: about a fifth of its width each.
#[test]
fn eyes_are_not_oversized() {
    for who in BASES {
        let c = design(who, &[]);
        let m = c.build();
        let head = c.shape.height / c.shape.heads;
        // The opening is where the lids are: the iris is seen between lash and lower lid.
        let half = eye(c.face.kin)[1];
        let (w, h) = (2.0 * half[0] * c.face.eye_width, 2.0 * half[1] * c.face.eye_height * (1.0 - 0.3 * c.face.lid));
        let face = piece(&m, "face");
        let level = c.shape.height - head * 0.62;
        let wide = face.pos.iter().filter(|p| (p.y - level).abs() < 0.03 * head && p.z > bone(&m, "head")[2]).map(|p| p.x).fold(0.0, f64::max) / head * 2.0;
        assert!((0.13..=0.165).contains(&w) && (0.055..=0.122).contains(&h), "{who}: eye opening {w:.3} x {h:.3} head heights");
        assert!(w / wide < 0.225, "{who}: one eye takes {:.2} of the face", w / wide);
    }
}

/// Outline of the torso at a share of the height: half width, and how far the front stands out at
/// `x` from the middle, over the middle of the back.
fn torso(c: &Character, share: f64, x: f64) -> [f64; 2] {
    let f = Figure::new(c.shape);
    let form = f.torso(0.0);
    let y = share * c.shape.height;
    let wide = (0..=90).map(|d| form.at(f64::from(d).to_radians() * 2.0, y).x).fold(0.0, f64::max);
    let front = form.at(form.angle(x * c.shape.height, y), y).z;
    [wide / c.shape.height, front / c.shape.height]
}

/// Women are not men with other clothes: bust, waist, hips and shoulders differ, and it can be
/// seen from the side through every top.
#[test]
fn women_and_men_have_their_own_bodies() {
    let [girl, woman] = ["girl", "woman"].map(|w| design(w, &[]));
    let [boy, man] = ["boy", "man"].map(|w| design(w, &["body muscle=0"]));
    for (her, him, bust) in [(&girl, &boy, 0.006), (&woman, &man, 0.013)] {
        let ratio = |c: &Character| (torso(c, 0.66, 0.0)[0] / torso(c, 0.51, 0.0)[0], c.shape.height);
        assert!(ratio(her).0 < 0.66 && ratio(him).0 > 0.70, "waist to hips {:.2} and {:.2}", ratio(her).0, ratio(him).0);
        assert!(Figure::new(him.shape).shoulder().x / him.shape.height > 1.15 * Figure::new(her.shape).shoulder().x / her.shape.height, "shoulders");
        // The chest stands out from the ribs below it.
        let out = |c: &Character| (0..12).map(|i| torso(c, 0.70 + 0.005 * f64::from(i), 0.036)[1]).fold(0.0, f64::max) - torso(c, 0.665, 0.036)[1];
        assert!(out(her) > bust && out(him) < 0.006, "bust {:.4} and {:.4}", out(her), out(him));
    }
    let full = |c: &Character| (0..20).map(|i| torso(c, 0.70 + 0.005 * f64::from(i), 0.036)[1]).fold(0.0, f64::max);
    assert!(full(&woman) > full(&girl) + 0.003, "a grown woman has the fuller figure");
    for top in ["sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer"] {
        // Side view: how far the cloth stands out at the chest over the same place at the waist.
        let shape = |who: &str| {
            let c = design(who, &[&format!("wear {top}"), if who == "man" { "body muscle=0" } else { "nose" }]);
            let m = c.build();
            let at = |low: f64, high: f64| piece(&m, "top").pos.iter().filter(|p| p.x.abs() < 0.05 * c.shape.height && (low..high).contains(&(p.y / c.shape.height))).map(|p| p.z).fold(f64::MIN, f64::max) / c.shape.height;
            at(0.72, 0.75) - at(0.645, 0.685)
        };
        assert!(shape("woman") > shape("man") + 0.005, "{top}: {:.4} on her, {:.4} on him", shape("woman"), shape("man"));
    }
}

/// Full figures are for grown women only; whatever is asked of a teenager changes little.
#[test]
fn full_figures_are_for_grown_women() {
    let chest = |who: &str, body: &str| {
        let c = design(who, &[body]);
        (0..12).map(|i| torso(&c, 0.70 + 0.005 * f64::from(i), 0.036)[1]).fold(0.0, f64::max) - torso(&c, 0.665, 0.036)[1]
    };
    let seat = |who: &str, body: &str| {
        let c = design(who, &[body]);
        let (f, h) = (Figure::new(c.shape), c.shape.height);
        -(f.torso(0.0).at(PI * 0.86, 0.53 * h).z) / h
    };
    assert!(chest("woman", "body bust=3") > 2.0 * chest("woman", "body bust=1"));
    assert!(seat("woman", "body glutes=3") > seat("woman", "body glutes=1") + 0.015);
    for small in ["girl", "woman"] {
        // Asked of a girl, or of a woman shrunk to the size and proportions of one.
        let child = if small == "girl" { "" } else { " heads=6 height=1.4" };
        let (much, usual) = (format!("body bust=3 glutes=3{child}"), format!("body bust=0.7 glutes=0.7{child}"));
        assert!((chest(small, &much) - chest(small, &usual)).abs() < 1e-9 && (seat(small, &much) - seat(small, &usual)).abs() < 1e-9, "{small}");
        assert!(design(small, &[&much]).odd_proportions().iter().any(|w| w.contains("grown-up")), "{small}: no word about it");
    }
}

/// Training shows on the chest and the arms of a man, also through a T-shirt.
#[test]
fn muscles_show_on_chest_and_arms() {
    let man = |m: f64| design("man", &[&format!("body muscle={m}"), "wear tshirt"]);
    let (soft, strong) = (man(0.0), man(2.0));
    let [f, g] = [&soft, &strong].map(|c| Figure::new(c.shape));
    let round = |f: &Figure, t: f64| (0..20).map(|k| f.arm(t, f64::from(k), 0.0)).map(|p| p - f.shoulder()).map(|p| p.y.hypot(p.z)).sum::<f64>() / 20.0;
    assert!(round(&g, 0.35) > 1.3 * round(&f, 0.35), "upper arm {:.3} and {:.3}", round(&g, 0.35), round(&f, 0.35));
    assert!(round(&g, 0.62) > 1.2 * round(&f, 0.62) && round(&g, 0.98) < 1.05 * round(&f, 0.98), "the forearm swells, the wrist does not");
    // How far a piece stands out on the chest, over the whole of it: nets differ from piece to piece.
    let chest = |c: &Character, g: &sculta_anime::mesh::Mesh| {
        let all: Vec<f64> = (0..=10).flat_map(|i| (0..=6).map(move |j| (0.04 + 0.005 * f64::from(i), 0.735 + 0.005 * f64::from(j)))).map(|(x, y)| front(g, x, y * c.shape.height)).collect();
        1000.0 * all.iter().sum::<f64>() / all.len() as f64
    };
    let shirt = |c: &Character| chest(c, piece(&c.build(), "top"));
    let bare = |c: &Character| chest(c, piece(&c.mannequin(), "body"));
    let (cloth, skin) = (shirt(&strong) - shirt(&soft), bare(&strong) - bare(&soft));
    assert!(skin > 5.0 && cloth > 0.75 * skin, "the chest stands out {skin:.1} mm further and the shirt over it {cloth:.1}");
}

/// How far to the front a piece reaches at this place of a figure seen from there.
fn front(g: &sculta_anime::mesh::Mesh, x: f64, y: f64) -> f64 {
    g.triangles()
        .filter_map(|t| {
            let p = t.map(|i| g.pos[i as usize]);
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            let k = [(1, 2), (2, 0), (0, 1)].map(|(a, b): (usize, usize)| ((p[b].x - p[a].x) * (y - p[a].y) - (x - p[a].x) * (p[b].y - p[a].y)) / area);
            (area.abs() > 1e-12 && k.iter().all(|k| *k >= 0.0)).then(|| k[0] * p[0].z + k[1] * p[1].z + k[2] * p[2].z)
        })
        .fold(f64::MIN, f64::max)
}

/// From the side: the neck leans forward out of a rounded upper back into a head that sits over
/// the shoulders, as people stand. An upright post under a head pushed forward looks odd.
#[test]
fn the_neck_leans_forward_and_the_head_sits_over_the_shoulders() {
    for who in BASES {
        let c = design(who, &[]);
        let (f, h) = (Figure::new(c.shape), c.shape.height);
        let form = f.torso(0.0);
        let mid = |share: f64| { let y = f.y(share); 0.5 * (form.at(0.0, y).z + form.at(PI, y).z) };
        let (base, top) = (mid(0.950), mid(1.040));
        let lean = ((top - base) / (f.y(1.040) - f.y(0.950))).atan().to_degrees();
        assert!((6.0..=22.0).contains(&lean), "{who}: the neck leans {lean:.0} degrees");
        // Upper back behind the small of the back, seat behind both.
        let back = |share: f64| form.at(PI, f.y(share)).z;
        assert!(back(0.885) < back(0.740) - 0.008 * h && back(0.600) < back(0.740) - 0.008 * h, "{who}: a straight back");
        // Ear over shoulder.
        let m = c.build();
        let ear = f.head_at(sculta_core::math::Vec3::new(0.34, 0.37, -0.33)).z;
        assert!((ear - bone(&m, "leftUpperArm")[2]).abs() < 0.030 * h, "{who}: the ear is {:.3} off the shoulder", ear - bone(&m, "leftUpperArm")[2]);
    }
}

/// Highest surface of a piece over a place, or none.
fn over(m: &Model, name: &str, x: f64, z: f64) -> Option<f64> {
    let g = piece(m, name);
    g.triangles()
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| g.pos[i as usize]);
            let d = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            let u = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / d;
            let v = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / d;
            (d.abs() > 1e-14 && u >= 0.0 && v >= 0.0 && u + v <= 1.0).then_some(a.y + u * (b.y - a.y) + v * (c.y - a.y))
        })
        .reduce(f64::max)
}

/// No skin shows through from above, whatever the hairstyle.
#[test]
fn the_crown_is_covered_by_hair() {
    let styles = KINDS.iter().find(|k| k.0 == "hair").expect("hair").1;
    // But for the one that shaves it.
    for style in styles.iter().filter(|s| **s != "tonsure") {
        let c = design("girl", &[&format!("hair {style}")]);
        let m = c.build();
        let (head, at) = (c.shape.height / c.shape.heads, bone(&m, "head"));
        for i in -8..=8 {
            for j in -8..=8 {
                let (x, z) = (f64::from(i) * 0.03 + 0.0007, f64::from(j) * 0.03 - 0.0191);
                if x.hypot(z) > 0.24 {
                    continue;
                }
                let (hair, skin) = (over(&m, "hair", x * head, at[2] + z * head), over(&m, "face", x * head, at[2] + z * head).expect("skull"));
                assert!(hair.is_some_and(|h| h > skin), "{style}: bald at {x:.2}, {z:.2}");
            }
        }
    }
}

/// Adjusting one part leaves the others exactly as they were.
#[test]
fn parts_are_independent() {
    let same = |a: &Model, b: &Model, names: &[&str]| {
        for n in names {
            assert!(piece(a, n).pos.iter().zip(&piece(b, n).pos).all(|(p, q)| (*p - *q).len() < 1e-12), "{n} moved");
        }
    };
    let moved = |a: &Model, b: &Model, n: &str| assert!(piece(a, n).pos.iter().zip(&piece(b, n).pos).any(|(p, q)| (*p - *q).len() > 1e-5), "{n} did not move");
    let clothes = ["top", "skirt", "socks", "shoes", "bow"];
    let plain = design("girl", &[]).build();
    let eyes = design("girl", &["eyes gap=1.06 height=0.9"]).build();
    same(&plain, &eyes, &clothes);
    same(&plain, &eyes, &["hair", "body", "mouth"]);
    moved(&plain, &eyes, "iris");
    let bangs = design("girl", &["bangs length=1.4"]).build();
    same(&plain, &bangs, &["face", "iris", "body"]);
    same(&plain, &bangs, &clothes);
    moved(&plain, &bangs, "hair");
    let skirt = design("girl", &["wear skirt hem=0.42"]).build();
    same(&plain, &skirt, &["face", "hair", "socks", "shoes"]);
    moved(&plain, &skirt, "skirt");
    // Naming a garment again adjusts it, and a later part keeps what an earlier one set.
    let c = design("girl", &["wear hoodie color=#112233", "wear hoodie fit=1.3", "eyes cat", "eyes gap=1.05"]);
    assert!((c.outfit.top_color[2] - 0.2).abs() < 1e-9 && (c.outfit.fit - 1.3).abs() < 1e-9);
    assert!(c.face.eye_tilt > 5.0 && (c.face.eye_gap - 1.05).abs() < 1e-9);
}

/// Only the head of a design, which is all that eyes and brows are about.
fn head(who: &str, parts: &[&str]) -> Model {
    let c = design(who, parts);
    let f = Figure::new(c.shape);
    let mut m = Model { bones: f.bones(), ..Default::default() };
    c.head(&mut m, &f, 0.001, [0.2; 3]);
    m
}

fn words(part: &str) -> &'static [&'static str] {
    KINDS.iter().find(|k| k.0 == part).unwrap_or_else(|| panic!("no {part}")).1
}

/// How far apart two pictures are at most, looked at in a net of places.
fn unlike(a: &Model, b: &Model, name: &str) -> f64 {
    let image = |m: &Model| m.toons.iter().find(|t| t.name == name).expect("picture").image.clone();
    let (a, b) = (image(a), image(b));
    (0..32 * 32).map(|i| { let (u, w) = ((f64::from(i % 32) + 0.5) / 32.0, (f64::from(i / 32) + 0.5) / 32.0); let (p, q) = (a.sample(u, w), b.sample(u, w)); (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0, f64::max) }).fold(0.0, f64::max)
}

/// Whether two models have the same shape in a part, down to the last point.
fn alike(a: &Model, b: &Model, name: &str) -> bool {
    let (p, q) = (&piece(a, name).pos, &piece(b, name).pos);
    p.len() == q.len() && p.iter().zip(q).all(|(p, q)| (*p - *q).len() < 1e-12)
}

/// Eyes are made of layers: the cut of the lids, the drawing of the lashes, the colour of the iris,
/// and the brows. Each word of one layer changes that layer and leaves the others alone.
#[test]
fn a_shape_of_the_eyes_leaves_their_colour_and_the_brows_alone() {
    let first = ["iris galaxy light=sparkle pupil=star left=amber", "brows slash"];
    for (i, w) in words("eyes").iter().enumerate() {
        let who = BASES[i % BASES.len()];
        let (before, after) = (design(who, &first), design(who, &[first[0], first[1], &format!("eyes {w}")]));
        assert_eq!(before.face.gaze, after.face.gaze, "eyes {w} touched the colour");
        assert_eq!(before.face.brow_cut, after.face.brow_cut, "eyes {w} touched the brows");
        let (plain, m) = (head(who, &[]), head(who, &[&format!("eyes {w}")]));
        assert!(alike(&plain, &m, "brow") && alike(&plain, &m, "mouth") && alike(&plain, &m, "neck"), "{who}: eyes {w}");
    }
}

#[test]
fn a_colour_of_the_eyes_moves_nothing() {
    for who in ["girl", "man"] {
        let plain = head(who, &[]);
        for w in words("iris") {
            let m = head(who, &[&format!("iris {w}")]);
            assert!(plain.parts.iter().all(|p| alike(&plain, &m, p.name)), "{who}: iris {w} moved something");
            assert!(unlike(&plain, &m, "iris") > 0.05 && unlike(&plain, &m, "face") == 0.0 && unlike(&plain, &m, "eye_white") == 0.0, "{who}: iris {w}");
        }
    }
    // One eye of another colour leaves the other as it was: the right one has the left half.
    let (a, b) = (head("girl", &["iris sky"]), head("girl", &["iris sky left=ruby"]));
    let at = |m: &Model, u: f64| m.toons.iter().find(|t| t.name == "iris").expect("iris").image.sample(u, 0.3);
    assert!(at(&a, 0.25) == at(&b, 0.25) && at(&a, 0.75) != at(&b, 0.75));
}

#[test]
fn lashes_and_brows_move_only_themselves() {
    for (part, own) in [("lashes", "lash"), ("brows", "brow")] {
        for who in ["girl", "man"] {
            let plain = head(who, &[]);
            for w in words(part) {
                let m = head(who, &[&format!("{part} {w}")]);
                assert!(plain.parts.iter().filter(|p| p.name != own).all(|p| alike(&plain, &m, p.name)), "{who}: {part} {w} moved something");
                assert!(alike(&plain, &m, own) == (*w == "natural") && unlike(&plain, &m, "iris") == 0.0, "{who}: {part} {w}");
            }
        }
    }
}

/// A part seen from the front as a coarse picture: where there is some of it.
fn mask(m: &Model, name: &str) -> Vec<bool> {
    const N: usize = 72;
    let at = bone(m, "head");
    let mut out = vec![false; N * N];
    let g = piece(m, name);
    // The left half of the face, 0.17 m wide and high.
    let place = |i: usize, low: f64| low + (i as f64 + 0.5) / N as f64 * 0.12;
    for t in g.triangles() {
        let [a, b, c] = t.map(|i| g.pos[i as usize]);
        let d = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if d.abs() < 1e-14 || a.x < 0.0 {
            continue;
        }
        for j in 0..N {
            let y = place(j, at[1] + 0.02);
            if y < a.y.min(b.y).min(c.y) || y > a.y.max(b.y).max(c.y) {
                continue;
            }
            for i in 0..N {
                let x = place(i, -0.01);
                let u = ((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / d;
                let v = ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / d;
                out[j * N + i] |= u >= 0.0 && v >= 0.0 && u + v <= 1.0;
            }
        }
    }
    out
}

/// Every word earns its place: no two shapes, drawings, colours or brows look the same.
#[test]
fn no_two_eyes_or_brows_are_alike() {
    for (part, seen, least) in [("eyes", "lash", 0.20), ("lashes", "lash", 0.08), ("brows", "brow", 0.24)] {
        let all: Vec<_> = words(part).iter().map(|w| (w, mask(&head("girl", &[&format!("{part} {w}")]), seen))).collect();
        for (i, (v, a)) in all.iter().enumerate() {
            assert!(a.iter().filter(|x| **x).count() > 8, "{part} {v}: nothing to see");
            for (w, b) in &all[..i] {
                let (both, any) = a.iter().zip(b).fold((0.0, 0.0), |n, (a, b)| (n.0 + f64::from(u8::from(*a && *b)), n.1 + f64::from(u8::from(*a || *b))));
                assert!(1.0 - both / any > least, "{part}: {v} and {w} differ by only {:.2}", 1.0 - both / any);
            }
        }
    }
}

#[test]
fn no_two_colours_are_alike() {
    let all: Vec<_> = words("iris").iter().map(|w| (w, head("girl", &[&format!("iris {w}")]))).collect();
    for (i, (v, a)) in all.iter().enumerate() {
        for (w, b) in &all[..i] {
            assert!(unlike(a, b, "iris") > 0.16, "iris: {v} and {w} differ by only {:.2}", unlike(a, b, "iris"));
        }
    }
}

/// The eye is not a flat picture: the ball lies behind the lids, the iris is a bowl in it, and the
/// light floats in front of the iris.
#[test]
fn eyes_have_depth() {
    for who in BASES {
        for w in ["round", "siren", "blade", "magical"] {
            let c = design(who, &[&format!("eyes {w}")]);
            let m = head(who, &[&format!("eyes {w}")]);
            let unit = c.shape.height / c.shape.heads;
            let iris: Vec<_> = piece(&m, "iris").pos.iter().filter(|p| p.x > 0.0).collect();
            let n = iris.len() as f64;
            let (x, y) = (iris.iter().map(|p| p.x).sum::<f64>() / n, iris.iter().map(|p| p.y).sum::<f64>() / n);
            let wide = iris.iter().map(|p| (p.x - x).abs()).fold(0.0, f64::max);
            let mean = |low: f64, high: f64| { let l: Vec<f64> = iris.iter().filter(|p| (low..high).contains(&((p.x - x).abs() / wide)) && (p.y - y).abs() < 0.3 * wide).map(|p| p.z).collect(); l.iter().sum::<f64>() / l.len() as f64 };
            assert!((mean(0.85, 1.01) - mean(0.0, 0.25)) / unit > 0.012, "{who}, {w}: the iris is flat");
            let light = piece(&m, "eye_shine").pos.iter().filter(|p| p.x > 0.0).map(|p| p.z).fold(f64::MIN, f64::max);
            assert!((light - mean(0.0, 0.25)) / unit > 0.012, "{who}, {w}: the light sticks to the iris");
            let lash = piece(&m, "lash").pos.iter().filter(|p| p.x > 0.0 && (p.x - x).abs() < 0.4 * wide).map(|p| p.z).fold(f64::MIN, f64::max);
            assert!(lash > light, "{who}, {w}: the lashes lie behind the eye");
        }
    }
}

/// Whether the face lies in front of a place, seen from the front.
fn hidden(face: &Mesh, p: sculta_core::math::Vec3) -> bool {
    face.triangles().any(|t| {
        let [a, b, c] = t.map(|i| face.pos[i as usize]);
        let d = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        let u = ((p.x - a.x) * (c.y - a.y) - (c.x - a.x) * (p.y - a.y)) / d;
        let v = ((b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y)) / d;
        d.abs() > 1e-14 && u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 && a.z + u * (b.z - a.z) + v * (c.z - a.z) > p.z
    })
}

/// Width and height of the opening of the left eye: where nothing of the face is before the ball.
fn opening(m: &Model) -> [f64; 2] {
    let (face, iris) = (piece(m, "face"), &piece(m, "iris").pos);
    let left: Vec<_> = iris.iter().filter(|p| p.x > 0.0).collect();
    let n = left.len() as f64;
    let mid = left.iter().fold(sculta_core::math::Vec3::ZERO, |a, p| a + **p) * (1.0 / n);
    let deep = left.iter().map(|p| p.z).fold(f64::MAX, f64::min) - 0.030;
    let size = left.iter().map(|p| (**p - mid).len()).fold(0.0, f64::max);
    // From the middle of the iris outwards until the skin begins.
    let step = 0.01 * size;
    let reach = |x: f64, y: f64| (0..400).map(f64::from).find(|i| hidden(face, sculta_core::math::Vec3::new(mid.x + x * i * step, mid.y + y * i * step, deep))).expect("skin around the eye") * step;
    [reach(1.0, 0.0) + reach(-1.0, 0.0), reach(0.0, 1.0) + reach(0.0, -1.0)]
}

/// Eyes turn on bones of their own: the iris goes where they look, both the same way, and nothing
/// of the ball comes through the skin beside the lids.
#[test]
fn eyes_look_around_under_the_lids() {
    for (i, w) in words("eyes").iter().enumerate() {
        let who = BASES[i % BASES.len()];
        let m = head(who, &[&format!("eyes {w}")]);
        let mid = |m: &Model, left: bool| { let l: Vec<_> = piece(m, "iris").pos.iter().filter(|p| (p.x > 0.0) == left).collect(); l.iter().fold(sculta_core::math::Vec3::ZERO, |a, p| a + **p) * (1.0 / l.len() as f64) };
        let ahead = shown(&m, "t", "calm", &[]).expect("ahead");
        for to in [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]] {
            let p = looking(&m, "t", "calm", &[], to).expect("look");
            for left in [true, false] {
                let d = mid(&p, left) - mid(&ahead, left);
                assert!((d.x - 0.004 * to[0]) * to[0] >= 0.0 && (d.y - 0.002 * to[1]) * to[1] >= 0.0, "{who}, {w}, {to:?}: moved {d:?}");
            }
            let face = piece(&p, "face");
            for part in ["eye_white", "iris"] {
                let g = piece(&p, part);
                for q in &g.quads {
                    let c = q.iter().fold(sculta_core::math::Vec3::ZERO, |a, i| a + g.pos[*i as usize]) * 0.25;
                    // Skin a little behind it means that it has come through.
                    let deeper = c - sculta_core::math::Vec3::Z * 0.012;
                    assert!(hidden(face, c) || !hidden(face, deeper), "{who}, {w}, {to:?}: the {part} comes through the skin at {c:?}");
                }
            }
        }
    }
}

/// Shut eyes are shut in every shape: hardly anything of the iris is left between the lids, and
/// open ones show most of it.
#[test]
fn every_shape_opens_and_closes() {
    for (i, w) in words("eyes").iter().enumerate() {
        let who = BASES[i % BASES.len()];
        let m = head(who, &[&format!("eyes {w}")]);
        let seen = |m: &Model| {
            let (face, iris) = (piece(m, "face"), &piece(m, "iris").pos);
            iris.iter().filter(|p| p.x > 0.0 && !hidden(face, **p)).count() as f64 / iris.iter().filter(|p| p.x > 0.0).count() as f64
        };
        assert!(seen(&m) > 0.40, "{who}, {w}: only {:.2} of the iris shows", seen(&m));
        for face in ["blink", "happy"] {
            let shut = seen(&m.posed(&Vec::new(), &[(face, 1.0)]));
            assert!(shut < 0.08, "{who}, {w}: {shut:.2} of the iris shows with {face}");
        }
    }
}

/// Painting is skipped when nothing it depends on changed; the result must not differ.
#[test]
fn reused_pictures_are_the_same_pictures() {
    let first = vrm::write(&design("girl", &["wear blazer"]).build());
    let _ = design("girl", &["wear blazer color=#883322"]).build();
    assert!(first == vrm::write(&design("girl", &["wear blazer"]).build()));
}

/// Faces point outwards: a piece that encloses space has a positive volume.
#[test]
fn closed_pieces_face_outwards() {
    let m = design("girl", &["hair twin_tails", "wear glasses", "wear cat_ears", "wear scarf", "wear hair_bow"]).build();
    for name in ["hair", "hair_ties", "glasses", "cat_ears", "feet", "shoes", "soles", "scarf", "hair_bow"] {
        let g = piece(&m, name);
        let volume: f64 = g.triangles().map(|t| t.map(|i| g.pos[i as usize])).map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum();
        assert!(volume > 0.0, "{name} is inside out ({volume})");
    }
}

/// What is worn below stays under what hangs over it.
#[test]
fn skirts_and_trousers_stay_under_the_top() {
    // The ends of the body shapes; the others lie in between.
    for who in ["girl", "woman", "man"] {
        for top in ["sailor", "shirt", "tshirt", "sweater", "hoodie", "blazer"] {
            for (bottom, part) in [("skirt", "skirt"), ("pants", "trousers")] {
                // A shirt is tucked in; with a hem of its own it hangs over like the others.
                let hem = if top == "shirt" { " hem=0.7" } else { "" };
                let m = design(who, &[&format!("wear {top}{hem}"), &format!("wear {bottom}")]).build();
                let (over, under) = (piece(&m, "top"), piece(&m, part));
                // Torso only: the arms are straight out.
                let side = bone(&m, "leftUpperArm")[0];
                let hem = over.pos.iter().filter(|p| p.x.abs() < side).map(|p| p.y).fold(f64::MAX, f64::min);
                let (mut cut, mut seen) = (0, 0);
                for p in under.pos.iter().filter(|p| p.y > hem + 0.012) {
                    let a = p.x.atan2(p.z);
                    // The outermost cloth of the top near this place.
                    let near = |q: &&sculta_core::math::Vec3| (q.y - p.y).abs() < 0.03 && ((q.x.atan2(q.z) - a + 3.0 * PI).rem_euclid(2.0 * PI) - PI).abs() < 0.16;
                    let out = over.pos.iter().filter(near).map(|q| q.x.hypot(q.z)).fold(0.0, f64::max);
                    // An open blazer shows what is behind its front edges.
                    if out > 0.0 && !(top == "blazer" && a.abs() < 0.5) {
                        seen += 1;
                        cut += usize::from(!covered(over, *p));
                    }
                }
                assert!(seen > 20 && cut == 0, "{who}: {cut} of {seen} points of the {part} stick out of the {top}");
            }
        }
    }
}

/// Whether cloth lies straight outwards of a place, away from the middle line of the body.
fn covered(cloth: &Mesh, p: sculta_core::math::Vec3) -> bool {
    let away = sculta_core::math::Vec3::new(p.x, 0.0, p.z).normalized();
    cloth.triangles().any(|t| {
        let [a, b, c] = t.map(|i| cloth.pos[i as usize]);
        let (e, f) = (b - a, c - a);
        let q = away.cross(f);
        let d = e.dot(q);
        let (u, r) = ((p - a).dot(q) / d, (p - a).cross(e));
        let (v, reach) = (away.dot(r) / d, f.dot(r) / d);
        d.abs() > 1e-14 && u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 && reach > -1e-5
    })
}

/// However full the hips, a skirt lies over them.
#[test]
fn a_skirt_covers_the_fullest_hips() {
    for body in ["body glutes=1", "body glutes=3 bust=3", "body glutes=3 hips=1.2 leg_width=1.1"] {
        let c = design("woman", &[body, "wear skirt", "wear socks height=none"]);
        let m = c.build();
        let (skirt, skin) = (piece(&m, "skirt"), piece(&m, "body"));
        let hem = skirt.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        // The outer half of the thighs and the seat, not the inner sides of the legs.
        let outer: Vec<_> = skin.pos.iter().zip(&skin.nrm).filter(|(p, n)| p.y > hem + 0.02 && p.y < 0.52 * c.shape.height && p.x.abs() < 0.3 && n.x * p.x + n.z * p.z > 0.0).map(|(p, _)| *p).collect();
        assert!(outer.len() > 40, "{body}: {} points", outer.len());
        let out = outer.iter().filter(|p| !covered(skirt, **p)).count();
        assert!(out == 0, "{body}: {out} of {} points of the hips come through the skirt", outer.len());
    }
}

/// Boots and long socks end inside long trousers and do not come through at the calf.
#[test]
fn trousers_cover_boots_and_socks() {
    for who in BASES {
        let m = design(who, &["wear pants", "wear boots", "wear socks height=knee"]).build();
        let trousers = piece(&m, "trousers");
        let hem = trousers.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        for name in ["shoe_tops", "socks"] {
            let g = piece(&m, name);
            let mid = |x: f64| if x > 0.0 { bone(&m, "leftLowerLeg") } else { bone(&m, "rightLowerLeg") };
            for p in g.pos.iter().filter(|p| p.y > hem + 0.02) {
                // Seen from the middle of the shin.
                let c = mid(p.x);
                let near = trousers.pos.iter().filter(|q| q.x * p.x > 0.0 && (q.y - p.y).abs() < 0.03 && ((q.x - c[0]) * (p.x - c[0]) + (q.z - c[2]) * (p.z - c[2])) > 0.95 * (q.x - c[0]).hypot(q.z - c[2]) * (p.x - c[0]).hypot(p.z - c[2]));
                let out = near.map(|q| (q.x - c[0]).hypot(q.z - c[2])).fold(0.0, f64::max);
                assert!(out == 0.0 || (p.x - c[0]).hypot(p.z - c[2]) < out, "{who}: the {name} come through the trousers at {p:?}");
            }
        }
    }
}

/// A shirt without a hem of its own goes into the waistband and does not come through it.
#[test]
fn a_shirt_is_tucked_in() {
    for who in BASES {
        for (bottom, part) in [("skirt", "skirt"), ("pants", "trousers")] {
            let m = design(who, &["wear shirt", &format!("wear {bottom}")]).build();
            let (shirt, over) = (piece(&m, "top"), piece(&m, part));
            let side = bone(&m, "leftUpperArm")[0];
            let band = over.pos.iter().map(|p| p.y).fold(f64::MIN, f64::max);
            let low = shirt.pos.iter().filter(|p| p.x.abs() < side).map(|p| p.y).fold(f64::MAX, f64::min);
            assert!(low < band - 0.015, "{who}: the shirt ends above the {part}");
            let inside: Vec<_> = shirt.pos.iter().filter(|p| p.x.abs() < side && p.y < band - 0.006).collect();
            assert!(inside.len() > 20, "{who}: nothing of the shirt is in the {part}");
            for p in inside {
                let covered = covered(over, *p);
                assert!(covered, "{who}: the shirt comes through the {part} at {p:?}");
            }
        }
    }
}

/// A walking leg pushes the skirt along instead of coming through it.
#[test]
fn legs_stay_under_the_skirt_in_every_pose() {
    let m = design("girl", &[]).build();
    for name in pose::POSES {
        let p = shown(&m, name, "calm", &[]).expect("pose");
        let (skirt, body) = (piece(&p, "skirt"), piece(&p, "body"));
        let hem = skirt.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let (mut out, mut seen) = (0, 0);
        // Legs only: a hand may hang in front of the skirt.
        let leg = |s: &[(u8, f32); 4]| p.bones[s[0].0 as usize].name.contains("Leg");
        for (q, _) in body.pos.iter().zip(&body.skin).filter(|(q, s)| leg(s) && q.y > hem + 0.05 && q.y < hem + 0.20 && q.x.abs() < 0.16) {
            // In front: the skirt near this place must reach further forward.
            let front = skirt.pos.iter().filter(|s| (s.y - q.y).abs() < 0.03 && (s.x - q.x).abs() < 0.03).map(|s| s.z).fold(f64::MIN, f64::max);
            if front > f64::MIN {
                seen += 1;
                out += usize::from(q.z > front + 0.002);
            }
        }
        assert!(seen > 20 && out == 0, "{name}: {out} of {seen} points of the legs come through the skirt");
    }
}

#[test]
fn expressions_move_the_face_and_nothing_else() {
    let m = design("girl", &[]).build();
    assert_eq!(m.shapes.len(), 23);
    for s in &m.shapes {
        assert!(!s.moves.is_empty(), "{} does nothing", s.name);
        for (part, d) in &s.moves {
            let p = &m.parts[*part];
            // Only a fright makes the iris smaller.
            let eye = matches!(s.name, "startled" | "shock") && ["eye_white", "iris", "eye_shine"].contains(&p.name);
            assert!(eye || ["face", "lash", "brow", "lid_line", "mouth"].contains(&p.name), "{} moves {}", s.name, p.name);
            assert_eq!(d.len(), p.mesh.pos.len());
        }
    }
    // A wink leaves the other eye as it is.
    for (name, side) in [("blinkLeft", 1.0), ("blinkRight", -1.0)] {
        let s = m.shapes.iter().find(|s| s.name == name).expect(name);
        for (part, d) in &s.moves {
            let p = &m.parts[*part].mesh;
            assert!(d.iter().zip(&p.pos).all(|(d, p)| d.len() < 1e-6 || p.x * side > 0.0), "{name} moves the other eye");
        }
    }
    // Shut eyes: the lashes come down over the iris.
    let height = |m: &Model| piece(m, "lash").pos.iter().map(|p| p.y).fold(0.0, f64::max);
    assert!(height(&m) - height(&m.posed(&Vec::new(), &[("blink", 1.0)])) > 0.010);
}

#[test]
fn poses_keep_the_feet_on_the_ground() {
    let m = design("girl", &[]).build();
    for name in pose::POSES {
        let p = shown(&m, name, "calm", &[]).expect("pose");
        assert!(p.bounds()[0].y.abs() < 1e-9, "{name}");
        check(&p, name);
        let hand = |m: &Model| bone(m, "rightHand")[1];
        if name == "stand" {
            assert!(hand(&m) - hand(&p) > 0.3, "arms hang down");
        }
        if name == "wave" {
            assert!(hand(&p) > hand(&m), "the hand is up");
        }
    }
}

#[test]
fn one_part_can_be_looked_at_alone() {
    let m = design("girl", &[]).build();
    let left = |show: &str| {
        let mut m = m.clone();
        keep(&mut m, show).expect(show);
        m.parts.iter().map(|p| p.name).collect::<Vec<_>>()
    };
    assert!(SHOWS.iter().all(|s| !left(s).is_empty()));
    assert!(left("bald").contains(&"face") && !left("bald").contains(&"hair"));
    assert!(left("head").contains(&"hair") && !left("head").contains(&"top"));
    // The head fills the picture: no hands or feet far below it.
    let mut head = shown(&m, "stand", "calm", &[]).expect("pose");
    keep(&mut head, "bald").expect("bald");
    let [low, high] = head.bounds();
    assert!((high.y - low.y) < 1.5 * 1.58 / 6.6, "{} high", high.y - low.y);
    assert!(left("clothes").contains(&"top") && !left("clothes").contains(&"face"));
}

/// Without hair there is nothing to throw a shade: no edge of one crosses the forehead.
#[test]
fn a_bald_head_lies_in_no_shade() {
    for base in ["woman", "man"] {
        let step = |c: &Character| {
            let m = c.build();
            let face = &m.toons.iter().find(|t| t.name == "face").expect("face").image;
            let up: Vec<_> = (0..40).map(|i| face.sample(0.5, 0.58 + 0.01 * f64::from(i))).collect();
            up.windows(2).flat_map(|w| (0..3).map(move |i| (w[1][i] - w[0][i]).abs())).fold(0.0, f64::max)
        };
        let c = design(base, &["hair bare"]);
        let [with, without] = [step(&c), step(&c.without_hair())];
        assert!(with > 0.05 && without < 0.02, "{base}: {with:.3} with hair, {without:.3} without");
    }
}

#[test]
fn the_file_is_a_valid_vrm() {
    let m = design("girl", &["hair twin_tails"]).build();
    let b = vrm::write(&m);
    let word = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().expect("four bytes")) as usize;
    assert_eq!((&b[..4], word(4), word(8)), (&b"glTF"[..], 2, b.len()));
    let text = word(12);
    let j: serde_json::Value = serde_json::from_slice(&b[20..20 + text]).expect("JSON");
    let bin = word(20 + text);
    assert_eq!(28 + text + bin, b.len());
    let size = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
    for v in j["bufferViews"].as_array().expect("views") {
        assert!(size(&v["byteOffset"]) + size(&v["byteLength"]) <= bin);
    }
    for a in j["accessors"].as_array().expect("accessors") {
        // Of a face that moves only the points are written that do.
        if a["sparse"].is_object() {
            let (s, long) = (&a["sparse"], |v: &serde_json::Value| size(&j["bufferViews"][size(&v["bufferView"])]["byteLength"]));
            let wide = if size(&s["indices"]["componentType"]) == 5123 { 2 } else { 4 };
            assert_eq!((long(&s["indices"]), long(&s["values"])), (size(&s["count"]) * wide, size(&s["count"]) * 12));
            assert!(size(&s["count"]) > 0 && size(&s["count"]) < size(&a["count"]) && a["min"].is_array() && a["max"].is_array());
            continue;
        }
        let parts = match a["type"].as_str() { Some("SCALAR") => 1, Some("VEC2") => 2, Some("VEC3") => 3, Some("VEC4") => 4, _ => 16 };
        let width = if size(&a["componentType"]) == 5121 { 1 } else { 4 };
        assert_eq!(size(&a["count"]) * parts * width, size(&j["bufferViews"][size(&a["bufferView"])]["byteLength"]));
    }
    // VRM 1.0 asks for these bones.
    let human = &j["extensions"]["VRMC_vrm"]["humanoid"]["humanBones"];
    for bone in ["hips", "spine", "head", "UpperLeg", "LowerLeg", "Foot", "UpperArm", "LowerArm", "Hand"] {
        let names = if bone.starts_with(char::is_uppercase) { vec![format!("left{bone}"), format!("right{bone}")] } else { vec![bone.into()] };
        assert!(names.iter().all(|n| human[n]["node"].is_u64()), "missing {bone}");
    }
    // Hair swings in chains that name real bones and real pieces of the body.
    let hair = &j["extensions"]["VRMC_springBone"];
    let list = |v: &serde_json::Value| v.as_array().cloned().expect("a list");
    let springs = list(&hair["springs"]);
    assert_eq!(springs.iter().filter(|s| s["name"].as_str().is_some_and(|n| n.starts_with("tail"))).count(), 2);
    let (nodes, balls, groups) = (list(&j["nodes"]).len(), list(&hair["colliders"]).len(), list(&hair["colliderGroups"]).len());
    assert!(balls > 10 && groups == balls && list(&hair["colliders"]).iter().all(|c| size(&c["node"]) < nodes && c["shape"]["capsule"]["radius"].as_f64().is_some_and(|r| r > 0.01)));
    for s in &springs {
        assert!(list(&s["joints"]).len() > 1 && list(&s["joints"]).iter().all(|n| size(&n["node"]) < nodes && n["hitRadius"].as_f64().is_some_and(|r| r >= 0.0)));
        assert!(list(&s["colliderGroups"]).iter().all(|g| size(g) < groups));
    }
    let used = list(&j["extensionsUsed"]);
    assert!(["VRMC_springBone", "VRMC_springBone_limit"].iter().all(|n| used.iter().any(|u| u == n)));
}

/// Programs that follow a real face find all they look for, each side of it moves by itself, and lips,
/// chin and neck stay together.
#[test]
fn face_tracking_finds_all_its_movements() {
    for (who, parts) in [("girl", vec![]), ("man", vec!["head chin=1.2 jaw=1.1", "mouth y=1 width=1.2"]), ("woman", vec!["mouth lips=#b03048 full=1.4", "eyes siren"])] {
        let c = design(who, &parts);
        let mut m = c.build();
        let own = m.shapes.len();
        c.track(&mut m);
        assert_eq!(m.shapes.len(), own + 52);
        let find = |name: &str| m.shapes.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("{name}"));
        let at = |name: &str| m.parts.iter().position(|p| p.name == name).expect("part");
        for s in &m.shapes {
            for (k, d) in &s.moves {
                assert_eq!(d.len(), m.parts[*k].mesh.pos.len(), "{}", s.name);
                assert!(d.iter().all(|d| d.len() < 0.04), "{} tears {}", s.name, m.parts[*k].name);
                // The character's own left is where x grows.
                let side = if s.name.ends_with("Left") { 1.0 } else if s.name.ends_with("Right") { -1.0 } else { continue };
                if ["jawLeft", "jawRight", "mouthLeft", "mouthRight"].contains(&s.name) {
                    assert!(d.iter().map(|d| d.x * side).sum::<f64>() > 0.0, "{} goes the wrong way", s.name);
                    continue;
                }
                let far = |s: f64| m.parts[*k].mesh.pos.iter().zip(d).filter(|(p, _)| p.x * s > 0.012).map(|(_, d)| d.len()).sum::<f64>();
                assert!(far(-side) < 0.06 * far(side) + 1e-6, "{} moves the other side of {} as well", s.name, m.parts[*k].name);
            }
        }
        // Points where neck and face meet go together.
        let (face, neck) = (at("face"), at("neck"));
        for name in ["jawOpen", "jawForward", "jawLeft"] {
            let of = |k: usize| &find(name).moves.iter().find(|x| x.0 == k).unwrap_or_else(|| panic!("{name} leaves {k}")).1;
            let mut met = 0;
            for (p, d) in m.parts[neck].mesh.pos.iter().zip(of(neck)) {
                if let Some(i) = m.parts[face].mesh.pos.iter().position(|q| (*q - *p).len() < 1e-7) {
                    met += 1;
                    assert!((of(face)[i] - *d).len() < 1e-6, "{who}: {name} parts the chin from the neck");
                }
            }
            assert!(met > 20, "{who}: only {met} points meet");
        }
        // An open jaw with closed lips is a closed mouth, lower down.
        let mouth = at("mouth");
        let high = |of: &[&str]| {
            let mut p = m.parts[mouth].mesh.pos.clone();
            for n in of {
                find(n).moves.iter().filter(|x| x.0 == mouth).for_each(|x| p.iter_mut().zip(&x.1).for_each(|(p, d)| *p += *d));
            }
            // The first rows are the opening itself, 17 points each.
            (p[4 * 17 + 8].y - p[8].y) * 1000.0
        };
        assert!(high(&[]) < 1.6 && high(&["jawOpen"]) > 9.0 && high(&["jawOpen", "mouthClose"]) < high(&[]) + 0.6, "{who}: {:.1} {:.1} {:.1} mm", high(&[]), high(&["jawOpen"]), high(&["jawOpen", "mouthClose"]));
        let b = vrm::write(&m);
        let text = u32::from_le_bytes(b[12..16].try_into().expect("four bytes")) as usize;
        let j: serde_json::Value = serde_json::from_slice(&b[20..20 + text]).expect("JSON");
        let e = &j["extensions"]["VRMC_vrm"]["expressions"];
        assert!(["aa", "ih", "ou", "ee", "oh", "happy", "blink", "blinkLeft"].iter().all(|n| e["preset"][n]["morphTargetBinds"].is_array()));
        assert!(["BrowDownLeft", "JawOpen", "MouthClose", "EyeLookInRight", "TongueOut", "smile", "wink"].iter().all(|n| e["custom"][n]["morphTargetBinds"].is_array()));
        // Shut eyes are not shut once more by a blink.
        assert_eq!((&e["preset"]["happy"]["overrideBlink"], &e["preset"]["angry"]["overrideBlink"]), (&"block".into(), &"none".into()));
        // Every bind names a picture of the right mesh.
        for x in e["preset"].as_object().into_iter().chain(e["custom"].as_object()).flat_map(|m| m.values()) {
            for bind in x["morphTargetBinds"].as_array().expect("binds") {
                let mesh = &j["meshes"][j["nodes"][bind["node"].as_u64().expect("node") as usize]["mesh"].as_u64().expect("mesh") as usize];
                assert!((bind["index"].as_u64().expect("index") as usize) < mesh["primitives"][0]["targets"].as_array().expect("targets").len());
            }
        }
    }
}

/// Everything loose swings, the fringe too, and no hairstyle needs more bones than a file can have.
#[test]
fn all_hair_hangs_on_chains() {
    let many: Vec<String> = (0..64).map(|i| format!("lock angle={} length=2", i * 5)).collect();
    for style in words("hair") {
        // Its locks come from a picture, or are drawn by hand.
        if ["drawn", "bare"].contains(style) {
            continue;
        }
        let m = design("girl", &[&format!("hair {style}")]).build();
        let has = |zone: &str| m.springs.iter().filter(|s| s.name.starts_with(zone)).count();
        // Combed back or shorn there is little beside the face.
        let bare = ["undercut", "slick", "shieldmaiden", "tonsure", "bowl", "norman"].contains(style);
        // These draw all of it to the back or the ears.
        let drawn = ["temple_braids", "ram_horns", "long_braids", "crespine", "coazzone", "loop_braids", "viking", "suebian"].contains(style);
        assert!(drawn || has("fringe") >= if ["slick", "shieldmaiden"].contains(style) { 2 } else { 5 } && (bare || has("side") >= 2), "{style}: {} in the fringe, {} beside the face", has("fringe"), has("side"));
        let still = ["buns", "crown_braid", "braided_bun", "temple_braids", "ram_horns", "crespine", "loop_braids"].contains(style);
        let tied = still || drawn || ["twin_tails", "low_twin", "ponytail", "braid", "twin_braids", "valkyrie"].contains(style);
        assert!(if tied { still || has("tail") > 0 } else { has("back") > 10 }, "{style}: the back hangs stiff");
        assert!(m.bones.len() <= 255, "{style}: {} bones", m.bones.len());
        // Most of the hair is bound to them.
        let hair = piece(&m, "hair");
        let head = m.bones.iter().position(|b| b.name == "head").expect("head");
        let loose = hair.skin.iter().filter(|s| s.iter().any(|(b, w)| usize::from(*b) != head && *w > 0.5)).count();
        assert!(tied || loose * if bare { 6 } else { 3 } > hair.pos.len(), "{style}: only {loose} of {} points swing", hair.pos.len());
        let mut parts = vec![format!("hair {style}")];
        parts.extend(many.iter().cloned());
        let m = design("girl", &parts.iter().map(String::as_str).collect::<Vec<_>>()).build();
        assert!(m.bones.len() <= 255, "{style} with 64 more locks: {} bones", m.bones.len());
        sound(&m, style);
    }
}

/// The round pieces that hair slides off follow the body: skin and cloth lie close to them.
#[test]
fn the_balls_follow_the_body() {
    for (who, parts) in [("girl", vec!["wear sailor"]), ("woman", vec!["body bust=2.5", "wear shirt"]), ("man", vec!["body muscle=2", "wear tshirt"]), ("boy", vec!["wear hoodie"])] {
        let c = design(who, &parts);
        // Of the body, not of the hair on top.
        let (m, h) = (c.build(), c.shape.height);
        let off = |p: sculta_core::math::Vec3| m.balls.iter().map(|b| b.off(p)).fold(f64::MAX, f64::min);
        for (name, low, high) in [("top", 0.62, 0.79), ("face", 0.89, 0.97)] {
            let all: Vec<f64> = piece(&m, name).pos.iter().filter(|p| (low..high).contains(&(p.y / h)) && p.x.abs() < 0.14 * h).map(|p| off(*p)).collect();
            assert!(all.len() > 30, "{who}: {name}");
            let out = all.iter().filter(|d| **d > 0.022).count();
            assert!(out * 12 < all.len(), "{who}: {out} of {} points of the {name} stand out of the balls, up to {:.3}", all.len(), all.iter().copied().fold(0.0, f64::max));
            assert!(all.iter().all(|d| *d > -0.075), "{who}: a ball reaches {:.3} out of the {name}", -all.iter().copied().fold(0.0, f64::min));
        }
    }
}

/// Turning the head: the chains run as every VRM viewer runs them. Hair lags behind and swings, the
/// fringe a little, and no joint ends up inside the body.
#[test]
fn hair_swings_and_stays_out_of_the_body() {
    use sculta_core::math::Vec3;
    for (who, style) in [("woman", "long"), ("girl", "hime"), ("girl", "bob"), ("girl", "twin_tails"), ("man", "short"), ("woman", "wavy")] {
        let m = design(who, &[&format!("hair {style}")]).build();
        let at: Vec<Vec3> = m.bones.iter().map(|b| b.at).collect();
        let head = m.bones.iter().position(|b| b.name == "head").expect("head");
        // Everything on the head turns with it.
        let on_head = |mut b: usize| loop { if b == head { return true; } match m.bones[b].parent { Some(p) => b = p, None => return false } };
        let spin = |p: Vec3, a: f64| { let (s, c) = a.sin_cos(); let d = p - at[head]; at[head] + Vec3::new(d.x * c + d.z * s, d.y, d.z * c - d.x * s) };
        // The arms hang down, as they do on a figure that turns its head.
        let mut balls = m.balls.clone();
        for b in &mut balls {
            let name = &m.bones[b.bone].name;
            if name.ends_with("Arm") {
                let joint = at[m.bones.iter().position(|x| x.name == if name.starts_with("left") { "leftUpperArm" } else { "rightUpperArm" }).expect("arm")];
                let down = |p: Vec3| { let d = p - joint; let (s, c) = (70f64.to_radians() * -joint.x.signum()).sin_cos(); joint + Vec3::new(d.x * c - d.y * s, d.x * s + d.y * c, d.z) };
                (b.a, b.b) = (down(b.a), down(b.b));
            }
        }
        let (mut deepest, mut inside, mut all, mut swing) = (0.0f64, 0usize, 0usize, std::collections::HashMap::<String, f64>::new());
        for s in m.springs.iter().filter(|s| !s.name.starts_with("bust")) {
            let rest: Vec<Vec3> = s.bones.iter().map(|b| at[*b]).collect();
            let (mut tail, mut before) = (rest.clone(), rest.clone());
            for f in 0..240 {
                let turn = 0.6 * (f as f64 / 60.0 * 4.2).sin();
                // The way each stretch wants to point: its rest direction, turned as the one above it is.
                let mut last = spin(rest[0], turn);
                let (mut from, mut to) = (Vec3::Y, Vec3::Y);
                for k in 1..rest.len() {
                    let long = (rest[k] - rest[k - 1]).len();
                    let mut want = spin(rest[k] - rest[k - 1] + at[head], turn) - at[head];
                    if k > 1 {
                        // The shortest turn that takes `from` to `to`.
                        let (axis, c) = (from.cross(to), from.dot(to));
                        want = want * c + axis.cross(want) + axis * (axis.dot(want) / (1.0 + c).max(1e-6));
                    }
                    let want = want.normalized();
                    let limited = |p: Vec3| {
                        let d = (p - last).normalized();
                        let (c, most) = (d.dot(want), s.limit.to_radians());
                        if c >= most.cos() { d } else { want * most.cos() + (d - want * c).normalized() * most.sin() }
                    };
                    let mut next = tail[k] + (tail[k] - before[k]) * (1.0 - s.drag) + want * (s.stiffness / 60.0) - Vec3::Y * (s.gravity / 60.0);
                    next = last + limited(next) * long;
                    for b in &s.meets {
                        let mut b = balls[*b];
                        if on_head(b.bone) {
                            (b.a, b.b) = (spin(b.a, turn), spin(b.b, turn));
                        }
                        b.r += s.room[k - 1];
                        let d = b.off(next);
                        if d < 0.0 {
                            let line = b.b - b.a;
                            let t = ((next - b.a).dot(line) / line.dot(line).max(1e-12)).clamp(0.0, 1.0);
                            next += (next - b.a - line * t).normalized() * -d;
                            next = last + limited(next) * long;
                        }
                    }
                    (before[k], tail[k]) = (tail[k], next);
                    let deep = s.meets.iter().map(|b| {
                        let mut b = balls[*b];
                        if on_head(b.bone) {
                            (b.a, b.b) = (spin(b.a, turn), spin(b.b, turn));
                        }
                        -b.off(next)
                    }).fold(0.0, f64::max);
                    deepest = deepest.max(deep);
                    inside += usize::from(deep > 0.005);
                    all += 1;
                    (from, to, last) = (want, (next - last).normalized(), next);
                }
                let far = (last - spin(rest[rest.len() - 1], turn)).len();
                let e = swing.entry(s.name.trim_end_matches(char::is_numeric).to_string()).or_default();
                *e = e.max(far);
            }
        }
        // Viewers push each joint out once per step, so one may graze a second piece for a moment.
        assert!(inside * 100 < all && deepest < 0.030, "{who}, {style}: {inside} of {all} joints in the body, up to {deepest:.3}");
        let moved = |zone: &str| swing.get(zone).copied().unwrap_or(0.0);
        assert!((0.004..0.060).contains(&moved("fringe")), "{who}, {style}: the fringe swings {:.3}", moved("fringe"));
        // A crop lies close and only trembles.
        let least = if style == "short" { 0.004 } else { 0.010 };
        assert!(moved("back").max(moved("tail")) > least, "{who}, {style}: the back swings {:.3}", moved("back"));
    }
}

#[test]
fn bodies_come_in_named_builds() {
    let of = |who: &str, word: &str| design(who, &[&format!("body {word}")]).shape;
    for who in BASES {
        let own = base(who).expect("base").shape;
        for word in ["slim", "athletic", "muscular", "stout", "petite"] {
            let s = of(who, word);
            assert!(s != own && (5.0..=8.5).contains(&s.heads) && (0.0..=2.0).contains(&s.muscle), "{who} {word}: {s:?}");
            // Only the frame of a teenager changes.
            assert!(s.adult || (s.bust, s.glutes) == (own.bust, own.glutes), "{who} {word}: {s:?}");
        }
        assert!(of(who, "slim").waist < own.waist && of(who, "stout").waist > own.waist && of(who, "petite").height < own.height);
        assert_eq!(base(who).expect("base").apply(&Part::new("body", Some("curvy".into()), vec![]).expect("part")).is_ok(), who == "woman");
    }
    // A measure in the same call has the last word.
    assert_eq!(design("man", &["body stout height=1.6"]).shape.height, 1.6);
    // A stout body is round in front and has no step over the hips.
    for who in ["man", "woman"] {
        let (own, stout) = (Figure::new(base(who).expect("base").shape), Figure::new(of(who, "stout")));
        let (a, b) = (own.torso(0.0), stout.torso(0.0));
        assert!(b.at(0.0, stout.y(0.71)).z / stout.girth > a.at(0.0, own.y(0.71)).z / own.girth + 0.02, "{who}");
        let side = |y: f64| b.at(std::f64::consts::FRAC_PI_2, stout.y(y)).x / stout.girth;
        for k in 0..20 {
            let y = 0.60 + 0.01 * f64::from(k);
            assert!((side(y + 0.01) - side(y)).abs() < 0.0085, "{who}: the side steps by {:.4} at {y:.2}", side(y + 0.01) - side(y));
        }
    }
}

#[test]
fn only_a_grown_womans_bust_hangs_on_bones() {
    use sculta_core::math::Vec3;
    let bones = |m: &Model| m.bones.iter().filter(|b| b.name.contains("Bust")).count();
    for (who, parts) in [("girl", "body bust=3"), ("girl", "body petite"), ("woman", "body heads=6"), ("woman", "body sway=0"), ("boy", "body athletic"), ("man", "body muscular")] {
        let m = design(who, &[parts]).build();
        assert!(bones(&m) == 0 && !m.springs.iter().any(|s| s.name.starts_with("bust")), "{who}, {parts}");
    }
    for parts in ["body bust=1", "body curvy", "body slim", "body stout", "body bust=3"] {
        for m in [design("woman", &[parts, "wear sweater"]).build(), design("woman", &[parts]).mannequin()] {
            assert_eq!((bones(&m), m.springs.iter().filter(|s| s.name.starts_with("bust")).count()), (4, 2), "{parts}");
            let at = |n: &str| m.bones.iter().find(|b| b.name == n).expect("bone").at;
            for (l, r) in [("leftBust", "rightBust"), ("leftBustEnd", "rightBustEnd")] {
                assert!((at(l) - Vec3::new(-at(r).x, at(r).y, at(r).z)).len() < 1e-9 && at(l).x > 0.0, "{parts}");
            }
            for s in m.springs.iter().filter(|s| s.name.starts_with("bust")) {
                assert!((0.2..4.0).contains(&s.stiffness) && s.limit <= 18.0 && s.gravity == 0.0, "{parts}: {s:?}");
            }
            // They pull the front of the chest, on their own side, and nothing on the back or the arms.
            let (hold, tip) = (m.bones.iter().position(|b| b.name == "leftBust").expect("bone") as u8, at("leftBustEnd"));
            let mut most = 0.0f32;
            for p in &m.parts {
                for (q, skin) in p.mesh.pos.iter().zip(&p.mesh.skin) {
                    let own: f32 = skin.iter().filter(|e| e.0 == hold).map(|e| e.1).sum();
                    most = most.max(own);
                    assert!(own < 0.03 || (q.x > -0.02 && q.z > 0.0 && (*q - tip).len() < 0.20), "{parts}, {}: {own:.2} at {q:?}", p.name);
                }
            }
            assert!(most > 0.6, "{parts}: pulls {most:.2} at most");
        }
    }
}

#[test]
fn mistakes_are_answered_with_the_choices() {
    let word = |name: &str, w: &str| Part::new(name, Some(w.into()), vec![]).expect_err("should fail");
    assert!(word("hair", "mohawk").contains("twin_tails") && word("wear", "armor").contains("hoodie") && word("body", "tall").contains("athletic") && word("nose", "tall").contains("size"));
    let key = Part::new("eyes", None, vec![("colour".into(), Arg::Num(1.0))]).expect_err("key");
    assert!(key.contains("color") && key.contains("gap"));
    let bad = |call: &str| base("girl").expect("girl").apply(&part(call)).expect_err("should fail");
    assert!(bad("body heads=20").contains("5..8.5"));
    assert!(bad("eyes color=blue").contains("#3f8fd6"));
    assert!(bad("wear socks fit=1").contains("height"));
    assert!(base("robot").expect_err("base").contains("woman") && base("chibi").is_err());
    let m = design("girl", &[]).build();
    assert!(shown(&m, "dance", "calm", &[]).expect_err("pose").contains("walk") && shown(&m, "t", "dreamy", &[]).expect_err("face").contains("happy"));
    assert!(FACES.iter().all(|f| *f == "calm" || m.shapes.iter().any(|s| s.name == *f)));
    // Every number a part lists is understood: out of range is an error, never ignored.
    for (name, words, keys) in KINDS.iter().filter(|k| k.0 != "wear") {
        for k in keys.iter() {
            let p = Part::new(name, words.first().map(|w| (*w).to_string()), vec![((*k).to_string(), Arg::Num(-1e9))]).expect("part");
            assert!(base("girl").expect("girl").apply(&p).is_err(), "{name}({k}=) is ignored");
        }
    }
}

/// Bare bodies have the net of a finished character, not a dense one, and its forms: two breasts, a
/// line between the buttocks and the mound over the crotch. Teenagers keep a plain figure. Body and
/// neck are one skin with and without clothes.
#[test]
fn bare_bodies_have_the_forms_of_finished_ones() {
    // How far the skin stands out in front (1) or behind (-1) at a place, in shares of the height.
    let out = |c: &Character, m: &Model, side: f64, x: f64, share: f64| {
        let (g, h) = (piece(m, "body"), c.shape.height);
        let (x, y) = (x * h, Figure::new(c.shape).y(share));
        g.triangles()
            .filter_map(|t| {
                let [a, b, c] = t.map(|i| g.pos[i as usize]);
                let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                let w = |p: sculta_core::math::Vec3, q: sculta_core::math::Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area;
                let k = [w(b, c), w(c, a), w(a, b)];
                (area.abs() > 1e-12 && k.iter().all(|k| *k >= -1e-9)).then(|| side * (k[0] * a.z + k[1] * b.z + k[2] * c.z))
            })
            .fold(f64::MIN, f64::max) / h
    };
    for who in BASES {
        let c = design(who, &[]);
        let bare = c.mannequin();
        let count = piece(&bare, "body").triangles().count();
        assert!((6_000..12_000).contains(&count), "{who}: {count} triangles");
        let valley = out(&c, &bare, 1.0, 0.040, 0.832) - out(&c, &bare, 1.0, 0.001, 0.832);
        let cleft = out(&c, &bare, -1.0, 0.025, 0.635) - out(&c, &bare, -1.0, 0.0005, 0.635);
        let groin = out(&c, &bare, 1.0, 0.055, 0.608) - out(&c, &bare, 1.0, 0.030, 0.608);
        match who {
            "woman" => assert!(valley > 0.006, "{who}: one bulge, {valley:.4}"),
            "girl" => assert!(valley < 0.006, "{who}: {valley:.4}"),
            _ => {}
        }
        if who == "woman" || who == "man" {
            assert!(cleft > 0.005, "{who}: buttocks in one piece, {cleft:.4}");
            assert!(groin > 0.0, "{who}: belly and thigh in one piece, {groin:.4}");
        } else {
            assert!(cleft < 0.006, "{who}: {cleft:.4}");
        }
        for (m, what) in [(bare, "bare"), (design(who, &["wear tshirt"]).build(), "in a T-shirt"), (design(who, &["wear sailor"]).build(), "in a sailor blouse")] {
            let (body, neck) = (piece(&m, "body"), piece(&m, "neck"));
            let foot = neck.uv.iter().map(|u| f64::from(u[1])).fold(1.0, f64::min);
            for ((p, uv), n) in neck.pos.iter().zip(&neck.uv).zip(&neck.nrm) {
                if (f64::from(uv[1]) - foot).abs() < 1e-5 {
                    let met = body.pos.iter().position(|q| (*q - *p).len() < 1e-5).unwrap_or_else(|| panic!("{who} {what}: a gap at the neck, {p:?}"));
                    assert!(body.nrm[met].dot(*n) > 0.999, "{who} {what}: an edge at the neck");
                }
            }
        }
    }
}

/// Builds a grown-up can have, the plain one first.
fn grown_builds(who: &str) -> Vec<String> {
    let words = words("body").iter().filter(|w| who == "woman" || **w != "curvy").map(|w| format!("body {w}"));
    std::iter::once("body".to_string()).chain(words).chain((who == "woman").then(|| "body bust=3 glutes=2.6".to_string())).collect()
}

/// The body of a grown-up is all there under any clothes and stays under them when it moves. Of a
/// teenager only the skin that shows is in the file.
#[test]
fn grown_ups_are_whole_under_their_clothes() {
    const CLOTHES: [&[&str]; 7] = [&["wear tunic", "wear riding_boots"], &["wear gown"], &["wear tshirt", "wear pants"], &["wear shirt", "wear skirt", "wear loafers"], &["wear sweater", "wear pants", "wear boots"], &["wear hoodie", "wear shorts", "wear sneakers"], &["wear blazer", "wear pants", "wear sneakers"]];
    for who in ["woman", "man"] {
        for (i, build) in grown_builds(who).iter().enumerate() {
            let parts: Vec<&str> = std::iter::once(build.as_str()).chain(CLOTHES[i % CLOTHES.len()].iter().copied()).collect();
            let c = design(who, &parts);
            let (bare, m) = (c.mannequin(), c.build());
            assert_eq!(piece(&m, "body").quads.len(), piece(&bare, "body").quads.len(), "{who}, {parts:?}: a part of the body is missing");
            // Every point under cloth stays under the same place of it.
            fn worn(m: &Model) -> Vec<&Mesh> {
                m.parts.iter().filter(|p| matches!(p.name, "top" | "trousers" | "socks")).map(|p| &p.mesh).collect()
            }
            let (c, bones) = (c.settled(), Figure::new(c.settled().shape).bones());
            let tailor = sculta_anime::cloth::Tailor { fig: &Figure::new(c.shape), skin: c.face.skin, bones: &bones, outfit: &c.outfit, bench: Default::default() };
            let mut over = sculta_anime::fit::over(piece(&m, "body"), &worn(&m), 0.010);
            over.iter_mut().zip(&piece(&m, "body").pos).filter(|(_, p)| tailor.shows_skin(**p)).for_each(|(o, _)| *o = None);
            let count = over.iter().flatten().count();
            // Hands have many points, for their fingers, and no clothes: they do not count here.
            let wrist = bones.iter().find(|b| b.name == "leftHand").expect("hand").at.x;
            let whole = piece(&m, "body").pos.iter().filter(|p| p.x.abs() < wrist).count();
            assert!(4 * count > whole, "{who}, {parts:?}: {count} of {whole} under cloth");
            for pose in ["t", "relaxed", "walk", "hips"] {
                let p = shown(&m, pose, "calm", &[]).expect("pose");
                let (body, cloth) = (piece(&p, "body"), worn(&p));
                // Deep in the folds of armpits and elbows, where nobody sees it, cloth and skin may cross.
                let folds = ["leftUpperArm", "rightUpperArm", "leftLowerArm", "rightLowerArm"].map(|n| p.bones.iter().find(|b| b.name == n).expect("bone").at);
                let out: Vec<_> = body.pos.iter().zip(&over).filter(|(q, o)| o.is_some_and(|o| o.above(**q, &cloth) < 0.0) && folds.iter().all(|f| (*f - **q).len() > 0.09)).map(|(q, _)| *q).collect();
                assert!(out.len() * 400 < count, "{who}, {parts:?}, {pose}: skin comes through at {} of {count} places, {:?}", out.len(), &out[..out.len().min(4)]);
            }
        }
    }
    for who in ["girl", "boy"] {
        let c = design(who, &[]);
        let (all, seen) = (piece(&c.mannequin(), "body").quads.len(), piece(&c.build(), "body").quads.len());
        assert!(2 * seen < all, "{who}: {seen} of {all} faces");
    }
}

/// Calls `see` with places all over the skin of `m`: on the body, and their colour in the picture
/// that `painted` wears.
fn over_the_skin(m: &Model, painted: &Model, mut see: impl FnMut(sculta_core::math::Vec3, [f64; 3])) {
    let g = piece(m, "body");
    let picture = &painted.toons[painted.parts.iter().find(|p| p.name == "body").expect("body").toon].image;
    for t in g.triangles() {
        for k in [[0.34, 0.33, 0.33], [0.8, 0.1, 0.1], [0.1, 0.8, 0.1], [0.1, 0.1, 0.8]] {
            let p = t.iter().zip(k).fold(sculta_core::math::Vec3::ZERO, |a, (i, k)| a + g.pos[*i as usize] * k);
            let uv = [0, 1].map(|e| t.iter().zip(k).map(|(i, k)| f64::from(g.uv[*i as usize][e]) * k).sum::<f64>());
            see(p, picture.sample(uv[0], uv[1]));
        }
    }
}

/// The body of a grown-up is of one plain colour from the shoulders to the thighs, on every build,
/// and so are the arms of a man.
#[test]
fn a_grown_up_is_of_one_plain_colour() {
    const SKIN: [f64; 3] = [0.968, 0.851, 0.769];
    for who in ["woman", "man"] {
        for build in grown_builds(who) {
            // A trained body has soft shades on its muscles, see below.
            let c = design(who, &[&build, "body muscle=0.4 skin=#f7d9c4", "wear no_top", "wear no_bottom", "wear barefoot"]);
            let (m, f) = (c.build(), Figure::new(c.settled().shape));
            let mut seen = [0; 2];
            over_the_skin(&m, &m, |p, c| {
                let far = (0..3).map(|i| (c[i] - SKIN[i]).abs()).fold(0.0, f64::max);
                let share = f.share(p.y);
                // Without the navel, and below the collar bones.
                if p.z > 0.0 && (0.58..0.91).contains(&share) && p.x.abs() < f.g(0.075) && (p.x.abs() > f.g(0.012) || !(0.66..0.80).contains(&share)) {
                    seen[0] += 1;
                    assert!(far < 0.012, "{who}, {build}: {c:?} on the trunk at {p:?}");
                }
                let along = (p.x.abs() - f.shoulder().x) / f.arm_length();
                if who == "man" && (0.15..0.93).contains(&along) {
                    seen[1] += 1;
                    assert!(far < 0.075, "{who}, {build}: {c:?} on the arm at {along:.2}");
                }
            });
            assert!(seen[0] > 400 && (who == "woman" || seen[1] > 1000), "{who}, {build}: {seen:?}");
        }
    }
}

/// Medieval clothes hang together: linen shows at neck and wrists, the belt lies over torso and skirt
/// all round, the skirt reaches as low as asked, and hose go into the shoes.
#[test]
fn medieval_clothes_hang_together() {
    for who in ["girl", "boy", "woman", "man"] {
        for (name, hem) in [("tunic", 0.42), ("gown", 0.04), ("tunic", 0.30), ("gown", 0.20)] {
            let c = design(who, &[&format!("wear {name} hem={hem}")]);
            let (m, f) = (c.build(), Figure::new(c.settled().shape));
            check(&m, &format!("{who} in a {name}"));
            for part in ["top", "border", "shirt", "skirt", "belt", "belt_end", "buckle", "trousers", "shoes"] {
                assert!(m.parts.iter().any(|p| p.name == part), "{who}, {name}: no {part}");
            }
            let skirt = piece(&m, "skirt");
            let low = skirt.pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
            assert!((low - f.y(hem)).abs() < 0.012, "{who}, {name}: the hem hangs at {low:.3}, not {:.3}", f.y(hem));
            // In every direction the belt is the outermost at its height.
            let belt = piece(&m, "belt");
            let far = |g: &Mesh, a: f64, low: f64, high: f64| g.pos.iter().filter(|p| (low..high).contains(&p.y) && ((p.x.atan2(p.z + 0.018) - a).abs()) < 0.10).map(|p| p.x.hypot(p.z + 0.018)).fold(0.0, f64::max);
            for k in 0..24 {
                let a = (f64::from(k) / 24.0 - 0.5) * 5.6;
                let here: Vec<f64> = belt.pos.iter().filter(|p| (p.x.atan2(p.z + 0.018) - a).abs() < 0.10).map(|p| p.y).collect();
                let (low, high) = here.iter().fold((f64::MAX, f64::MIN), |r, y| (r.0.min(*y), r.1.max(*y)));
                let mid = 0.5 * (low + high);
                let (out, under) = (far(belt, a, low, high + 1e-6), far(skirt, a, mid - 0.004, mid + 0.02).max(far(piece(&m, "top"), a, mid - 0.004, mid + 0.006)));
                assert!(out > under, "{who}, {name}: the belt sinks in at {:.0} degrees, {:.1} mm", a.to_degrees(), 1000.0 * (under - out));
            }
        }
        // They come off and change places with others.
        let m = design(who, &["wear gown", "wear shirt", "wear pants", "wear sneakers"]).build();
        assert!(!m.parts.iter().any(|p| matches!(p.name, "skirt" | "belt" | "border")), "{who}: something of the gown is left");
    }
}

/// Throat and nape run from the head into the body in one curve, through the ring where the two
/// meshes meet.
#[test]
fn the_neck_grows_out_of_the_body() {
    for who in BASES {
        for face in ["head soft", "head chin=1.2 jaw=1.1", "head doll", "head mature", "head elegant chin=1.15"] {
            let c = design(who, &[face]);
            let (m, f) = (c.build(), Figure::new(c.settled().shape));
            // How far the outline reaches back and forward at a height over the chin, in heads.
            let edge = |h: f64, side: f64| {
                let y = f.chin + h * f.head;
                let mut far = f64::MIN;
                for name in ["neck", "body"] {
                    let g = piece(&m, name);
                    for t in g.triangles() {
                        let p = t.map(|i| g.pos[i as usize]);
                        for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                            if (a.y - y) * (b.y - y) < 0.0 {
                                let q = a.lerp(b, (y - a.y) / (b.y - a.y));
                                if q.x.abs() < 0.02 * f.head { far = far.max(q.z * side); }
                            }
                        }
                    }
                }
                far / f.head
            };
            for (side, high) in [(-1.0, 0.05), (1.0, -0.07)] {
                // Over any stretch of a tenth of a head it strays little from a straight line's bow.
                for k in 0..14 {
                    let h = high - 0.012 * f64::from(k);
                    let [a, b, c] = [h + 0.030, h, h - 0.030].map(|h| edge(h, side));
                    assert!((b - 0.5 * (a + c)).abs() < 0.0065, "{who}, {face}: a step of {:.1} thousandths at {h:.3}, side {side}", 1000.0 * (b - 0.5 * (a + c)));
                }
            }
        }
    }
}

/// The owner had the stylized face taken out. Other looks came later, from finished heads; this one
/// does not come back.
#[test]
fn the_face_that_was_taken_out_stays_out() {
    assert!(Part::new("head", Some("soft".into()), Vec::new()).is_ok());
    assert!(Part::new("head", Some("sleek".into()), Vec::new()).is_err());
    for key in ["sleek", "forward", "maxilla"] {
        assert!(Part::new("head", None, vec![(key.into(), Arg::Num(1.0))]).is_err(), "{key}");
    }
}

/// Clothes rest on the body and fall from it; they do not stand off like a balloon. Measured on the
/// middle of front and back, where the cloth of every garment is held by chest, shoulder blades and seat;
/// what is not tucked in hangs free below them, with air under its hem.
#[test]
fn clothes_are_not_blown_up() {
    let edge = |gs: &[&Mesh], y: f64, side: f64| {
        let mut far = f64::MIN;
        for g in gs {
            for t in g.triangles() {
                let p = t.map(|i| g.pos[i as usize]);
                for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                    if (a.y - y) * (b.y - y) < 0.0 {
                        let q = a.lerp(b, (y - a.y) / (b.y - a.y));
                        if q.x.abs() < 0.13 { far = far.max(q.z * side); }
                    }
                }
            }
        }
        far
    };
    for (who, build) in [("woman", "body curvy"), ("woman", "body bust=3"), ("woman", "body slim"), ("man", "body stout"), ("man", "body athletic")] {
        for wear in [&["wear tunic"][..], &["wear gown"], &["wear shirt", "wear skirt"], &["wear tshirt", "wear pants"], &["wear sweater", "wear pants"], &["wear hoodie", "wear pants"]] {
            let c = design(who, &[&[build], wear].concat());
            let (m, f, bare) = (c.build(), Figure::new(c.settled().shape), c.mannequin());
            let cloth: Vec<&Mesh> = m.parts.iter().filter(|p| matches!(p.name, "top" | "skirt" | "trousers")).map(|p| &p.mesh).collect();
            let body = [piece(&bare, "body")];
            let off = |share: f64, side: f64| 1000.0 * (edge(&cloth, f.y(share), side) - edge(&body, f.y(share), side));
            // Behind: on the shoulder blades, in the small of the back and on the seat.
            for (share, most) in [(0.87, 20.0), (0.83, 26.0), (0.79, 40.0), (0.75, 48.0), (0.65, 32.0), (0.62, 36.0), (0.60, 40.0)] {
                assert!(off(share, -1.0) < most, "{who}, {build}, {wear:?}: {:.0} mm off the back at {share}", off(share, -1.0));
            }
            // In front: from the collar bones to the fullest place it follows the chest.
            for share in [0.88, 0.86, 0.84] {
                assert!(off(share, 1.0) < 24.0, "{who}, {build}, {wear:?}: {:.0} mm off the chest at {share}", off(share, 1.0));
            }
        }
    }
}

/// Shoulder and armpit of every top are cut from the skin: no gap opens there and no face folds over
/// in the rest pose.
#[test]
fn sleeves_grow_out_of_the_torso() {
    for who in ["woman", "man", "girl"] {
        for top in ["shirt", "tshirt", "sweater", "hoodie", "blazer", "sailor", "tunic"] {
            let c = design(who, &[&format!("wear {top}")]);
            let (m, f) = (c.build(), Figure::new(c.settled().shape));
            let g = piece(&m, "top");
            let s = f.shoulder();
            let near = |p: sculta_core::math::Vec3| (p.x - s.x).abs() < f.g(0.040) && (p.y - s.y).abs() < f.g(0.050);
            let key = |i: u32| { let p = g.pos[i as usize]; [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64) };
            let mut open: std::collections::HashMap<_, i32> = std::collections::HashMap::new();
            for t in g.triangles().filter(|t| t.iter().all(|i| near(g.pos[*i as usize]))) {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    *open.entry((key(t[a]), key(t[b]))).or_insert(0) += 1;
                    *open.entry((key(t[b]), key(t[a]))).or_insert(0) -= 1;
                }
            }
            // Edges of one face alone lie at the limit of the region looked at.
            let inner = |k: [i64; 3]| { let p = sculta_core::math::Vec3::from_array(k.map(|c| c as f64 / 1e6)); (p.x - s.x).abs() < f.g(0.018) && (p.y - s.y).abs() < f.g(0.028) };
            // The blouse of a sailor ends under its collar, close to the joint: a neckline with the
            // collar straight above it is no gap.
            let collar = (top == "sailor").then(|| piece(&m, "collar"));
            let covered = |k: [i64; 3]| {
                let [x, y, z] = k.map(|c| c as f64 / 1e6);
                collar.is_some_and(|c| c.triangles().any(|t| {
                    let [a, b, d] = t.map(|i| c.pos[i as usize]);
                    let area = (b.x - a.x) * (d.z - a.z) - (d.x - a.x) * (b.z - a.z);
                    let (u, w) = (((x - a.x) * (d.z - a.z) - (d.x - a.x) * (z - a.z)) / area, ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / area);
                    let high = a.y * (1.0 - u - w) + b.y * u + d.y * w - y;
                    u >= 0.0 && w >= 0.0 && u + w <= 1.0 && (0.0..0.045).contains(&high)
                }))
            };
            let gaps: Vec<_> = open.iter().filter(|((a, b), n)| **n > 0 && inner(*a) && inner(*b) && !(covered(*a) && covered(*b))).map(|(e, _)| *e).collect();
            assert!(gaps.is_empty(), "{who}, {top}: open edges at the shoulder, {gaps:?}");
        }
    }
}

/// The muscles of a trained grown-up lie in soft shades: clear to see, never dark, and without an
/// edge anywhere.
#[test]
fn muscles_lie_in_soft_shades() {
    const SKIN: [f64; 3] = [0.968, 0.851, 0.769];
    for who in ["woman", "man"] {
        let c = design(who, &["body muscle=2 skin=#f7d9c4", "wear no_top", "wear no_bottom", "wear barefoot"]);
        let (m, f) = (c.build(), Figure::new(c.settled().shape));
        let (mut belly, mut chest, mut arm) = (0.0f64, 0.0f64, 0.0f64);
        over_the_skin(&m, &m, |p, c| {
            let (share, dark) = (f.share(p.y), SKIN[1] - c[1]);
            let along = (p.x.abs() - f.shoulder().x) / f.arm_length();
            if p.z > 0.0 && (0.70..0.80).contains(&share) && (f.g(0.012)..f.g(0.060)).contains(&p.x.abs()) {
                belly = belly.max(dark);
            }
            if p.z > 0.0 && (0.805..0.84).contains(&share) && (f.g(0.020)..f.g(0.070)).contains(&p.x.abs()) {
                chest = chest.max(dark);
            }
            if (0.15..0.85).contains(&along) {
                arm = arm.max(dark);
            }
        });
        for (name, dark) in [("belly", belly), ("arm", arm)].into_iter().chain((who == "man").then_some(("chest", chest))) {
            assert!((0.07..0.24).contains(&dark), "{who}: the shade on the {name} is {dark:.3} deep");
        }
        // From one point of the picture to the next the colour changes little.
        let plain = design(who, &["body muscle=0 skin=#f7d9c4", "wear no_top", "wear no_bottom", "wear barefoot"]).build();
        let [with, without] = [&m, &plain].map(|m| &m.toons[m.parts.iter().find(|p| p.name == "body").expect("body").toon].image);
        let shade = |u: f64, w: f64| without.sample(u, w)[1] - with.sample(u, w)[1];
        let mut most = (0.0f64, 0.0, 0.0);
        for i in 0..400 {
            for j in 0..300 {
                // The front of the trunk below the collar bones without the navel, and the upper arm.
                for (u, w) in [(0.02 + 0.12 * f64::from(i) / 400.0, 0.36 + 0.40 * f64::from(j) / 300.0), (0.75 + 0.20 * f64::from(i) / 400.0, 0.52 + 0.30 * f64::from(j) / 300.0)] {
                    if u < 0.05 && (0.30..0.48).contains(&w) {
                        continue;
                    }
                    let step = |x: f64, y: f64| (shade(u, w) - shade(u + x, w + y)).abs();
                    let own = step(1.0 / 2048.0, 0.0).max(step(0.0, 1.0 / 1024.0));
                    most = if own > most.0 { (own, u, w) } else { most };
                }
            }
        }
        assert!(most.0 < 0.035, "{who}: a step in a shade, {most:.3?}");
    }
}

/// The skeleton is whole: every bone of a VRM body but the jaw, every finger with three joints, every
/// toe and a forearm that twists, on both sides alike and each hung on the right one.
#[test]
fn the_skeleton_is_complete() {
    for who in ["girl", "boy", "woman", "man"] {
        let m = design(who, &[]).build();
        let find = |n: &str| m.bones.iter().position(|b| b.name == n).unwrap_or_else(|| panic!("{who} has no {n}"));
        let above = |n: &str| m.bones[find(n)].parent.map_or("", |p| &m.bones[p].name);
        for (bone, parent) in [("hips", ""), ("spine", "hips"), ("chest", "spine"), ("upperChest", "chest"), ("neck", "upperChest"), ("head", "neck"), ("leftEye", "head"), ("rightEye", "head")] {
            assert!(above(bone) == parent && m.bones[find(bone)].human, "{who}: {bone} hangs on {}", above(bone));
        }
        let mut chains: Vec<(String, String)> = [("Shoulder", "upperChest"), ("UpperLeg", "hips")].map(|(a, b)| (a.to_string(), format!("={b}"))).to_vec();
        chains.extend([("UpperArm", "Shoulder"), ("LowerArm", "UpperArm"), ("Hand", "LowerArm"), ("LowerArmTwist", "LowerArm"), ("LowerLeg", "UpperLeg"), ("Foot", "LowerLeg"), ("Toes", "Foot")].map(|(a, b)| (a.to_string(), b.to_string())));
        for f in ["Index", "Middle", "Ring", "Little"] {
            chains.extend([(format!("{f}Proximal"), "Hand".to_string()), (format!("{f}Intermediate"), format!("{f}Proximal")), (format!("{f}Distal"), format!("{f}Intermediate"))]);
        }
        chains.extend([("ThumbMetacarpal", "Hand"), ("ThumbProximal", "ThumbMetacarpal"), ("ThumbDistal", "ThumbProximal")].map(|(a, b)| (a.to_string(), b.to_string())));
        chains.extend(["Big", "Second", "Middle", "Fourth", "Little"].map(|t| (format!("{t}Toe"), "Toes".to_string())));
        for (bone, parent) in &chains {
            for side in ["left", "right"] {
                let on = parent.strip_prefix('=').map_or(format!("{side}{parent}"), str::to_string);
                assert_eq!(above(&format!("{side}{bone}")), on, "{who}");
            }
            let [l, r] = ["left", "right"].map(|s| m.bones[find(&format!("{s}{bone}"))].at);
            assert!(l.x > 0.0 && (l.x + r.x).abs() < 1e-9 && (l.y, l.z) == (r.y, r.z), "{who}: {bone} at {l:?} and {r:?}");
        }
    }
}

/// Every joint of a finger and every toe bends its own piece of skin and leaves the others alone.
#[test]
fn fingers_and_toes_move_one_by_one() {
    let fingers = ["Thumb", "Index", "Middle", "Ring", "Little"];
    let toes = ["Big", "Second", "Middle", "Fourth", "Little"];
    for who in ["woman", "man", "girl", "boy"] {
        let m = design(who, &["wear barefoot"]).build();
        let g = piece(&m, "body");
        let at = |n: &str| m.bones.iter().find(|b| b.name == n).expect("bone").at;
        // How far each point goes when one bone turns.
        let moved = |bone: &str, by: [f64; 3]| -> Vec<f64> {
            let p = m.posed(&vec![(bone.to_string(), by)], &[]);
            // The figure is set on the floor again: undo that.
            let down = p.bones[0].at - m.bones[0].at;
            piece(&p, "body").pos.iter().zip(&g.pos).map(|(a, b)| (*a - down - *b).len()).collect()
        };
        for (i, f) in fingers.iter().enumerate() {
            let joints = if i == 0 { ["Metacarpal", "Proximal", "Distal"] } else { ["Proximal", "Intermediate", "Distal"] };
            let mut last = usize::MAX;
            for j in joints {
                let bone = format!("left{f}{j}");
                let far = moved(&bone, if i == 0 { [0.0, 30.0, 0.0] } else { [0.0, 0.0, -40.0] });
                let count = far.iter().filter(|d| **d > 0.001).count();
                assert!(count > 40 && count < last, "{who}: {bone} moves {count} points after {last}");
                last = count;
                // The tips of the other fingers stay, and so does everything before the hand.
                for other in fingers.iter().filter(|o| *o != f) {
                    let (a, b) = (at(&format!("left{other}{}", if *other == "Thumb" { "Proximal" } else { "Intermediate" })), at(&format!("left{other}Distal")));
                    let tip = b + (b - a) * 0.6;
                    let most = g.pos.iter().zip(&far).filter(|(p, _)| (**p - tip).len() < 0.008).map(|(_, d)| *d).fold(0.0, f64::max);
                    assert!(most < 0.0005, "{who}: {bone} moves the {other} finger by {:.1} mm", 1000.0 * most);
                }
                // The ball of the thumb begins at the wrist.
                let wrist = at("leftHand").x - 0.025;
                assert!(g.pos.iter().zip(&far).all(|(p, d)| p.x > wrist || *d < 1e-6), "{who}: {bone} moves the arm");
            }
        }
        for (i, t) in toes.iter().enumerate() {
            let far = moved(&format!("left{t}Toe"), [-25.0, 0.0, 0.0]);
            let root = |i: usize| at(&format!("left{}Toe", toes[i]));
            // Where the tip of a toe is, and how much of it goes along.
            let tip = |i: usize| g.pos.iter().zip(&far).filter(|(p, _)| p.z > root(i).z + 0.020 && (p.x - root(i).x).abs() < 0.003 && p.y < 0.05).map(|(_, d)| *d).fold(0.0, f64::max);
            assert!(tip(i) > 0.006, "{who}: the {t} toe rises {:.1} mm", 1000.0 * tip(i));
            for o in (0..5usize).filter(|o| o.abs_diff(i) > 1) {
                assert!(tip(o) < 0.0005, "{who}: the {t} toe moves the {} one by {:.1} mm", toes[o], 1000.0 * tip(o));
            }
        }
    }
}

/// A turn of the hand runs evenly up the forearm: none of it reaches the elbow, half of it the
/// middle, and skin and sleeve keep their thickness.
#[test]
fn a_forearm_twists_with_its_hand() {
    for (who, part) in [("man", "body"), ("woman", "body"), ("woman", "top")] {
        let c = design(who, if part == "top" { &["wear shirt"] } else { &["wear tshirt"] });
        let m = c.build();
        let p = m.posed(&vec![("leftHand".to_string(), [70.0, 0.0, 0.0])], &[]);
        let at = |n: &str| m.bones.iter().find(|b| b.name == n).expect("bone").at;
        let (elbow, wrist) = (at("leftLowerArm"), at("leftHand"));
        let (a, b) = (piece(&m, part), piece(&p, part));
        let down = p.bones[0].at - m.bones[0].at;
        let turn = |low: f64, high: f64| {
            let (mut sum, mut n, mut thin) = (0.0, 0.0, f64::MAX);
            for (p, q) in a.pos.iter().zip(&b.pos) {
                let t = (p.x - elbow.x) / (wrist.x - elbow.x);
                if (low..high).contains(&t) && (p.y - elbow.y).abs() < 0.1 {
                    let [u, v] = [*p - elbow, *q - down - elbow].map(|d| [d.y, d.z]);
                    let (r, s) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
                    sum += (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).to_degrees();
                    n += 1.0;
                    thin = f64::min(thin, s / r);
                }
            }
            (sum / n, thin)
        };
        let [near, mid, far] = [turn(0.0, 0.15), turn(0.45, 0.65), turn(0.80, 0.95)];
        assert!(near.0.abs() < 4.0 && (12.0..36.0).contains(&mid.0.abs()) && (30.0..60.0).contains(&far.0.abs()), "{who}, {part}: {near:.1?} {mid:.1?} {far:.1?}");
        assert!([near, mid, far].iter().all(|t| t.1 > 0.80), "{who}, {part}: too thin, {near:.2?} {mid:.2?} {far:.2?}");
    }
}

/// How deep a place lies behind the nearest of these faces, 0 in front of them.
fn depth(p: sculta_core::math::Vec3, g: &Mesh, faces: &[[u32; 3]]) -> f64 {
    let mut best = (0.02, 0.0);
    for t in faces {
        let [a, b, c] = t.map(|i| g.pos[i as usize]);
        let n = (b - a).cross(c - a);
        let l = n.dot(n).max(1e-18);
        let off = (p - a).dot(n) / l;
        let q = p - n * off;
        let (v, w) = ((q - a).cross(c - a).dot(n) / l, (b - a).cross(q - a).dot(n) / l);
        let on = v >= 0.0 && w >= 0.0 && v + w <= 1.0;
        let edge = |a: sculta_core::math::Vec3, b: sculta_core::math::Vec3| {
            let d = b - a;
            (a + d * ((p - a).dot(d) / d.dot(d).max(1e-18)).clamp(0.0, 1.0) - p).len()
        };
        let far = if on { (p - q).len() } else { edge(a, b).min(edge(b, c)).min(edge(c, a)) };
        if far < best.0 {
            best = (far, if on && off < 0.0 { far } else { 0.0 });
        }
    }
    best.1
}

/// In no shape of a hand does a finger go into the palm or into another finger, on any body; the
/// tips of closed ones touch it.
#[test]
fn fingers_do_not_go_into_the_hand() {
    use sculta_anime::parts::handed;
    let fingers = ["Thumb", "Index", "Middle", "Ring", "Little"];
    for who in ["woman", "man", "girl", "boy"] {
        let m = design(who, &[]).build();
        let g = piece(&m, "body");
        let own = |i: u32| &m.bones[g.skin[i as usize].iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("weight").0 as usize].name;
        // 0 to 4 a finger, 5 the palm with the ball of the thumb.
        let piece_of = |n: &str| match n.strip_prefix("left") {
            Some("Hand" | "ThumbMetacarpal") => Some(5),
            Some(n) if !n.ends_with("Toe") => fingers.iter().position(|f| n.starts_with(f)),
            _ => None,
        };
        let mut faces: Vec<Vec<[u32; 3]>> = vec![Vec::new(); 6];
        for t in g.triangles() {
            let k = t.map(|i| piece_of(own(i)));
            if let Some(k0) = k[0].filter(|_| k[0] == k[1] && k[1] == k[2]) {
                faces[k0].push(t);
            }
        }
        let names: Vec<&str> = sculta_anime::pose::HANDS.iter().map(|h| h.0).collect();
        for (pose, name) in names.iter().map(|n| ("t", *n)).chain([("peace", ""), ("strong", ""), ("relaxed", ""), ("casual", "")]) {
            let p = handed(&m, pose, "calm", &[], [name, ""], [0.0; 2]).expect("hand");
            let b = piece(&p, "body");
            let mut touch = f64::MAX;
            for i in 0..b.pos.len() {
                let bone = own(i as u32);
                // The first joint of a finger is the edge of the palm itself.
                let Some(k) = piece_of(bone).filter(|k| *k < 5 && (*k == 0 || !bone.ends_with("Proximal"))) else { continue };
                for (o, f) in faces.iter().enumerate().filter(|(o, _)| *o != k && !(k == 0 && *o == 5 && bone.ends_with("Proximal"))) {
                    let d = depth(b.pos[i], b, f);
                    assert!(d < 0.0015, "{who}, {pose} {name}: {bone} goes {:.1} mm into {}", 1000.0 * d, if o == 5 { "the palm" } else { fingers[o] });
                }
                if name == "fist" && bone == "leftRingDistal" {
                    touch = faces[5].iter().flatten().map(|v| (b.pos[*v as usize] - b.pos[i]).len()).fold(touch, f64::min);
                }
            }
            assert!(name != "fist" || touch < 0.007, "{who}: the fist stays {:.0} mm open", 1000.0 * touch);
        }
    }
}

/// Every shape of a hand is known, closes what it says, and works on either side.
#[test]
fn hands_take_their_shapes() {
    use sculta_anime::pose::HANDS;
    let m = design("man", &[]).build();
    let reach = |name: &str, side: &str, f: &str| {
        let p = sculta_anime::parts::handed(&m, "t", "calm", &[], if side == "left" { [name, ""] } else { ["", name] }, [0.0; 2]).expect("hand");
        let at = |n: &str| p.bones.iter().find(|b| b.name == format!("{side}{n}")).expect("bone").at;
        (at(&format!("{f}Distal")) - at("Hand")).len()
    };
    for (name, closed, ..) in HANDS {
        for (f, k) in ["Index", "Middle", "Ring", "Little"].iter().zip(closed) {
            let [l, r] = ["left", "right"].map(|s| reach(name, s, f));
            assert!((l - r).abs() < 1e-9, "{name}: {f} differs from side to side");
            let straight = reach("open", "left", f);
            assert!(if k == 1.0 { l < 0.80 * straight } else if k == 0.0 { (l - straight).abs() < 0.004 } else { l < straight }, "{name}: {f} reaches {l:.3} of {straight:.3}");
        }
    }
    // A thumb held up stands straight off the hand at the height of the knuckles, not at the wrist;
    // that of a fist lies across the fingers, and in "ok" its tip meets the index finger.
    let bones = |name: &str| {
        let p = sculta_anime::parts::handed(&m, "t", "calm", &[], [name, ""], [0.0; 2]).expect("hand");
        move |n: &str| p.bones.iter().find(|b| b.name == format!("left{n}")).expect("bone").at
    };
    let tip = |at: &dyn Fn(&str) -> sculta_core::math::Vec3, a: &str, b: &str| at(b) + (at(b) - at(a)) * 0.8;
    let up = bones("thumbs_up");
    let (end, root) = (tip(&up, "ThumbProximal", "ThumbDistal"), up("ThumbProximal"));
    let lean = ((end - root).x / (end - root).z).atan().to_degrees();
    assert!(lean.abs() < 25.0 && (end - root).y.abs() < 0.3 * (end - root).z, "the thumb leans {lean:.0} degrees");
    let along = (root.x - up("Hand").x) / (up("IndexProximal").x - up("Hand").x);
    assert!(along > 0.45, "it stands {along:.2} of the way to the knuckles");
    for (shape, finger) in [("fist", "leftIndex"), ("point", "leftMiddle"), ("peace", "leftRing"), ("ok", "leftIndex")] {
        let hand = sculta_anime::parts::handed(&m, "t", "calm", &[], [shape, ""], [0.0; 2]).expect("hand");
        let skin = |n: &str| {
            let b = m.bones.iter().position(|b| b.name == n).expect("bone") as u8;
            let g = piece(&hand, "body");
            g.pos.iter().zip(&g.skin).filter(|(_, s)| s.iter().any(|e| e.0 == b && e.1 > 0.5)).map(|(p, _)| *p).collect::<Vec<_>>()
        };
        let (thumb, mut other) = (skin("leftThumbDistal"), skin(&format!("{finger}Distal")));
        other.extend(skin(&format!("{finger}Intermediate")));
        let gap = thumb.iter().flat_map(|a| other.iter().map(move |b| (*a - *b).len())).fold(f64::MAX, f64::min);
        assert!(gap < 0.007, "{shape}: the thumb is {:.0} mm from {finger}", 1000.0 * gap);
    }
    assert!(sculta_anime::parts::handed(&m, "t", "calm", &[], ["claw", ""], [0.0; 2]).expect_err("unknown").contains("thumbs_up"));
}

/// Whoever is no grown-up has a plain top and shorts in the picture of the skin itself.
#[test]
fn teenagers_have_a_plain_layer_in_their_skin() {
    for who in ["girl", "boy"] {
        let c = design(who, &["body skin=#f7d9c4 under=#203a8f"]);
        let (m, f) = (c.mannequin(), Figure::new(c.settled().shape));
        let mut seen = [0; 2];
        over_the_skin(&m, &c.build(), |p, c| {
            let share = f.share(p.y);
            let chest = who == "girl" && p.z > 0.0 && (0.815..0.858).contains(&share) && p.x.abs() < f.g(0.045);
            if chest || ((0.60..0.66).contains(&share) && p.x.abs() < f.g(0.16)) {
                seen[usize::from(chest)] += 1;
                assert!(c[2] > 1.5 * c[0], "{who}: {c:?} at {p:?}");
            }
        });
        assert!(seen[0] > 200 && (who == "boy" || seen[1] > 100), "{who}: {seen:?}");
    }
}

/// Clothes of grown-ups come off and on again; everybody else stays dressed, in whatever order the
/// parts are given.
#[test]
fn only_grown_ups_take_clothes_off() {
    let has = |m: &Model, name: &str| m.parts.iter().any(|p| p.name == name);
    for who in ["woman", "man"] {
        let m = design(who, &["wear no_top", "wear no_bottom", "wear barefoot"]).build();
        assert!(!["top", "trousers", "skirt", "shoes", "socks", "collar", "tie", "bow"].iter().any(|n| has(&m, n)), "{who} is still dressed");
        sound(&m, who);
        let m = design(who, &["wear no_top", "wear no_bottom", "wear hoodie", "wear pants"]).build();
        assert!(has(&m, "top") && has(&m, "trousers"), "{who} does not get dressed again");
    }
    for (who, parts) in [("girl", vec![]), ("boy", vec![]), ("girl", vec!["body height=1.7 heads=7.4"]), ("woman", vec!["body heads=6"]), ("man", vec!["body height=1.4"])] {
        for word in ["wear no_top", "wear no_bottom"] {
            let e = design(who, &parts).apply(&part(word)).expect_err("stays dressed");
            assert!(e.contains("grown-up"), "{e}");
        }
    }
    // Made smaller afterwards, the clothes are back.
    let m = design("woman", &["wear no_top", "wear no_bottom", "body heads=6"]).build();
    assert!(has(&m, "top") && has(&m, "trousers"));
}

/// Half width of the bare body from the waist to the middle of the thigh, in thousandths of the
/// girth.
fn silhouette(c: &Character) -> Vec<f64> {
    let (m, f) = (c.mannequin(), Figure::new(c.settled().shape));
    let g = piece(&m, "body");
    (0..19)
        .map(|i| {
            let y = f.y(0.74 - 0.015 * f64::from(i));
            let wide = g.triangles().flat_map(|t| {
                let p = t.map(|i| g.pos[i as usize]);
                [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])].into_iter().filter(|(a, b)| (a.y - y) * (b.y - y) < 0.0).map(|(a, b)| a.lerp(b, (y - a.y) / (b.y - a.y)).x).collect::<Vec<_>>()
            });
            1000.0 * wide.fold(0.0, f64::max) / f.girth
        })
        .collect()
}

/// A measure takes its neighbours along: whatever is asked for at once, waist, hips and thighs run
/// into each other without a step, and no part is far from what the others are like.
#[test]
fn measures_take_their_neighbours_along() {
    let extremes = [
        "leg_width=1.6 hips=0.8 waist=0.7",
        "leg_width=0.6 hips=1.3 waist=1.5",
        "leg_width=1.6 hips=1.3 waist=0.7 glutes=3",
        "leg_width=0.6 hips=0.8 waist=1.5 glutes=0",
        "arm_width=1.8 leg_width=0.6 shoulders=0.7 neck=1.5 muscle=2",
        "arm_width=0.6 leg_width=1.6 shoulders=1.4 neck=0.7 chest=1.3 hips=0.8",
    ];
    for who in ["woman", "man"] {
        for measures in std::iter::once("height=1.7").chain(extremes) {
            let c = design(who, &[&format!("body {measures}")]);
            let s = c.settled().shape;
            for (slot, (name, low, high)) in [s.waist, s.hips, s.arm_width, s.leg_width, s.chest].iter().zip(["waist", "hips", "arm_width", "leg_width", "chest"].map(|n| *sculta_anime::body::Shape::LIMITS.iter().find(|l| l.0 == n).expect("limit"))) {
                assert!((low - 0.10..=high + 0.02).contains(slot), "{who}, {measures}: {name} is {slot:.2}");
            }
            assert!((s.arm_width - s.leg_width).abs() < 0.30 && (s.hips - s.leg_width).abs() < 0.19, "{who}, {measures}: {s:?}");
            let line = silhouette(&c);
            for w in line.windows(3) {
                assert!((w[0] - 2.0 * w[1] + w[2]).abs() < 5.5, "{who}, {measures}: a step in the side, {line:.1?}");
            }
        }
    }
}

/// Every measure changes the bare body, and none leaves an edge in it: where two faces met softly
/// they still do, whatever is asked for.
#[test]
fn measures_leave_no_edges() {
    use std::collections::HashMap;
    let bends = |m: &Mesh, ids: &[usize]| {
        let mut edges: HashMap<[usize; 2], Vec<sculta_core::math::Vec3>> = HashMap::new();
        for t in m.triangles() {
            let p = t.map(|i| m.pos[i as usize]);
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            if n.len() > 1e-10 {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let (a, b) = (ids[t[a] as usize], ids[t[b] as usize]);
                    edges.entry([a.min(b), a.max(b)]).or_default().push(n.normalized());
                }
            }
        }
        edges.into_iter().filter(|(_, n)| n.len() == 2).map(|(k, n)| (k, n[0].dot(n[1]).clamp(-1.0, 1.0).acos().to_degrees())).collect::<HashMap<_, _>>()
    };
    for who in ["woman", "man"] {
        let make = |parts: &str| piece(&design(who, &[parts]).mannequin(), "body").clone();
        let rest = make("body height=1.7");
        // Points in one place count as one.
        let mut first = HashMap::new();
        let ids: Vec<usize> = rest.pos.iter().enumerate().map(|(i, p)| *first.entry([p.x, p.y, p.z].map(|c| (c * 1e5).round() as i64)).or_insert(i)).collect();
        let was = bends(&rest, &ids);
        for (measure, most) in [("muscle=2", 9.0), ("waist=1.42", 6.0), ("waist=0.86", 6.0), ("chest=1.14", 6.0), ("shoulders=1.16", 6.0), ("arm_width=1.32", 6.0), ("leg_width=1.3", 6.0), ("hips=1.17", 6.0), ("glutes=2.3", 7.0), ("feet=1.2", 4.0), ("hands=1.2", 4.0), ("neck=1.2", 6.0)] {
            let own = make(&format!("body height=1.7 {measure}"));
            let moved = own.pos.iter().zip(&rest.pos).map(|(a, b)| (*a - *b).len()).fold(0.0, f64::max);
            assert!(moved > 0.003, "{who}, {measure}: nothing happens");
            let mut more: Vec<f64> = bends(&own, &ids).iter().filter_map(|(k, d)| was.get(k).map(|w| d - w)).collect();
            more.sort_by(f64::total_cmp);
            let d = more[more.len() * 99 / 100];
            assert!(d < most, "{who}, {measure}: {d:.1} degrees more");
        }
    }
}

/// Seen from the side the chest runs down to the tip of a full bust on one soft slope that turns
/// over into the round of the tip, without a step where it begins, and the two do not part from each other when they grow.
#[test]
fn a_bust_is_round_from_the_side() {
    // The middle of the rings of the net: the point where most edges meet.
    let bust = |size: f64| piece(&design("woman", &[&format!("body bust={size}")]).mannequin(), "body").clone();
    let rest = bust(1.0);
    let mut meet: std::collections::HashMap<[i64; 3], std::collections::HashSet<[i64; 3]>> = std::collections::HashMap::new();
    let key = |i: u32| { let p = rest.pos[i as usize]; [p.x, p.y, p.z].map(|c| (c * 1e5).round() as i64) };
    for t in rest.triangles() {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            meet.entry(key(t[a])).or_default().insert(key(t[b]));
        }
    }
    let f = Figure::new(design("woman", &[]).settled().shape);
    let near = |i: &u32| { let p = rest.pos[*i as usize]; p.z > 0.05 && (0.03..0.12).contains(&p.x) && (f.y(0.81)..f.y(0.90)).contains(&p.y) };
    let middle = (0..rest.pos.len() as u32).filter(near).max_by_key(|i| meet.get(&key(*i)).map_or(0, |m| m.len())).expect("bust") as usize;
    let usual = rest.pos[middle].x;
    for size in [1.0, 1.3, 1.6, 2.0, 2.5, 3.0] {
        let g = bust(size);
        let tip = g.pos[middle];
        assert!((tip.x - usual).abs() < 0.008, "bust={size}: the tips part, {:.3} from the middle and {usual:.3} at first", tip.x);
        let side = |y: f64| {
            g.triangles()
                .flat_map(|t| {
                    let p = t.map(|i| g.pos[i as usize]);
                    [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])].into_iter().filter(|(a, b)| (a.y - y) * (b.y - y) < 0.0 && (0.0..0.16).contains(&a.x)).map(|(a, b)| a.lerp(b, (y - a.y) / (b.y - a.y)).z).collect::<Vec<_>>()
                })
                .fold(f64::MIN, f64::max)
        };
        let top = tip.y + 0.089;
        let (low, high) = (side(tip.y), side(top));
        for t in [0.2, 0.3, 0.4, 0.5] {
            let over = side(tip.y + 0.089 * t) - (low + (high - low) * t);
            assert!(size < 1.3 || over > 0.003, "bust={size}: {:.1} mm over the straight line at {t}", 1000.0 * over);
        }
        // It leaves the chest on a slope, without a step: four millimetres on, the line turns little.
        let line: Vec<f64> = (0..27).map(|i| side(tip.y + 0.004 * f64::from(i))).collect();
        let slope: Vec<f64> = line.windows(3).map(|w| ((w[0] - w[2]) / 0.008).atan().to_degrees()).collect();
        for (i, w) in slope.windows(5).enumerate() {
            assert!(w[0] - w[4] < 26.0, "bust={size}: a step of {:.0} degrees {} mm over the tip", w[0] - w[4], 4 * i + 12);
        }
    }
}

/// A fuller bust stands out further from the same fold: it neither sinks nor hangs.
#[test]
fn a_full_bust_grows_forwards_from_its_fold() {
    let profile = |size: f64| {
        let c = design("woman", &[&format!("body bust={size}")]);
        let (m, f) = (c.mannequin(), Figure::new(c.settled().shape));
        let g = piece(&m, "body");
        let tip = g.pos.iter().filter(|p| p.x > 0.03 && p.x < 0.14 && (f.y(0.80)..f.y(0.90)).contains(&p.y)).fold(sculta_core::math::Vec3::ZERO, |a, p| if p.z > a.z { *p } else { a });
        // How far the skin stands out straight below the fullest place.
        let below = |down: f64| {
            let (x, y) = (tip.x, tip.y - down);
            g.triangles()
                .filter_map(|t| {
                    let [a, b, c] = t.map(|i| g.pos[i as usize]);
                    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                    let w = |p: sculta_core::math::Vec3, q: sculta_core::math::Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area;
                    let k = [w(b, c), w(c, a), w(a, b)];
                    (area.abs() > 1e-12 && k.iter().all(|k| *k >= -1e-9)).then(|| k[0] * a.z + k[1] * b.z + k[2] * c.z)
                })
                .fold(f64::MIN, f64::max)
        };
        (tip, below(0.065))
    };
    // How much of the box around it the bust fills, cut from top to bottom through its middle: a cone
    // half of it, a half ball four fifths.
    let front = |size: f64| {
        let c = design("woman", &[&format!("body bust={size}")]);
        let (m, f) = (c.mannequin(), Figure::new(c.settled().shape));
        let g = piece(&m, "body").clone();
        move |x: f64, share: f64| {
            let y = f.y(share);
            let cuts = g.triangles().flat_map(|t| {
                let p = t.map(|i| g.pos[i as usize]);
                [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])].into_iter().filter(|(a, b)| a.z.max(b.z) > 0.0 && (a.x - x) * (b.x - x) < 0.0).map(|(a, b)| a.lerp(b, (x - a.x) / (b.x - a.x))).collect::<Vec<_>>()
            });
            cuts.filter(|p| (p.y - y).abs() < 0.004).map(|p| p.z).fold(f64::MIN, f64::max)
        }
    };
    let flat = front(0.0);
    let full = |size: f64| {
        let own = front(size);
        let out: Vec<f64> = (0..60).map(|i| 0.76 + 0.0035 * f64::from(i)).map(|s| own(0.070, s) - flat(0.070, s)).filter(|d| d.is_finite() && d.abs() < 0.5).collect();
        let most = out.iter().fold(0.0, |a: f64, b| a.max(*b));
        let on: Vec<f64> = out.into_iter().filter(|d| *d > 0.08 * most).collect();
        on.iter().sum::<f64>() / (most * on.len() as f64)
    };
    let (tip, fold) = profile(1.0);
    let mut last = tip.z;
    for size in [1.5, 2.0, 2.5, 3.0] {
        let (t, f) = profile(size);
        assert!(t.z > last + 0.003, "bust={size}: {:.3} after {last:.3}", t.z);
        assert!((-0.004..0.020).contains(&(t.y - tip.y)), "bust={size}: its fullest place moves from {:.3} to {:.3}", tip.y, t.y);
        // Round and not a cone: half way up it is far more than half as wide as at its foot.
        assert!(full(size) > 0.62, "bust={size}: filled to {:.2}, a cone has 0.50", full(size));
        assert!(f - fold < 0.30 * (t.z - tip.z), "bust={size}: the fold moves {:.3} with {:.3}", f - fold, t.z - tip.z);
        last = t.z;
    }
}

#[test]
fn a_coat_goes_over_any_top_and_comes_off_again() {
    for top in ["wear tabard", "wear hoodie", "wear shirt", "wear tunic"] {
        let bare = design("boy", &[top]).build();
        let worn = design("boy", &[top, "wear coat", "wear belt"]).build();
        check(&worn, top);
        for n in ["coat", "coat_skirt", "cuffs", "belt"] {
            assert!(!piece(&worn, n).quads.is_empty(), "{n} over {top}");
        }
        // The sleeves of the top are hidden, or they would push through those of the coat.
        assert!(piece(&worn, "top").quads.len() < piece(&bare, "top").quads.len(), "{top}");
        let off = design("boy", &[top, "wear coat", "wear no_coat"]).build();
        assert_eq!(off.parts.len(), bare.parts.len(), "{top}");
    }
}

/// Clothes cut and drawn after a picture: necklines end where they are asked for and never lower than
/// the age allows, sleeves can be left out, and a shape is painted where it was drawn.
#[test]
fn drawn_clothes_follow_their_measures() {
    let points = |p: &[[f64; 2]]| ("points".to_string(), Arg::Points(p.iter().map(|p| [p[0], p[1], 0.0]).collect()));
    for who in BASES {
        let grown = matches!(who, "woman" | "man");
        for (i, neck) in ["crew", "scoop", "v", "boat", "square", "sweetheart", "straps"].iter().enumerate() {
            let sleeves = ["none", "short", "long"][i % 3];
            let c = design(who, &[&format!("wear {} neckline={neck} sleeves={sleeves}", if i % 2 == 0 { "top" } else { "dress" })]);
            let (m, f) = (c.build(), Figure::new(c.settled().shape));
            check(&m, &format!("{who} {neck} {sleeves}"));
            let top = piece(&m, "top");
            // In the middle in front, the highest place of the cloth.
            let high = top.pos.iter().filter(|p| p.x.abs() < 0.004 && p.z > 0.0).map(|p| f.share(p.y)).fold(0.0, f64::max);
            let least = if grown { 0.835 } else { 0.875 };
            assert!((least..0.960).contains(&high), "{who} {neck}: the neckline lies at {high:.3}");
            let reach = top.pos.iter().map(|p| p.x.abs()).fold(0.0, f64::max);
            let (joint, arm) = (f.shoulder().x, f.arm_length());
            let far = (reach - joint) / arm;
            assert!(match sleeves { "none" => far < 0.12, "short" => (0.25..0.45).contains(&far), _ => far > 0.85 }, "{who} {neck}: sleeves={sleeves} reach {far:.2} of the arm");
        }
    }
    // One that is asked lower than it may be is held.
    let mut c = design("girl", &["wear top"]);
    c.apply(&Part::new("wear", Some("top".into()), vec![("neckline".into(), Arg::Points(vec![[0.0, 0.72, 0.0], [0.6, 0.98, 0.0]]))]).expect("wear")).expect("applies");
    let (m, f) = (c.build(), Figure::new(c.settled().shape));
    assert!(piece(&m, "top").pos.iter().filter(|p| p.x.abs() < 0.004 && p.z > 0.0).map(|p| f.share(p.y)).fold(0.0, f64::max) > 0.875);
    // A stripe round the chest: its colour is there, and goes with the garment it is on.
    let stripe = Part::new("print", Some("top".into()), vec![points(&[[-181.0, 0.84], [181.0, 0.84], [181.0, 0.80], [-181.0, 0.80]]), ("color".into(), Arg::Text("#ff0000".into()))]).expect("print");
    let plain = design("woman", &["wear top color=#00ff00"]);
    let red = |c: &Character| {
        let m = c.build();
        let part = m.parts.iter().find(|p| p.name == "top").expect("top");
        let toon = &m.toons[part.toon];
        let image = &toon.image;
        (0..100).flat_map(|i| (0..100).map(move |j| (i, j))).filter(|(i, j)| { let p = image.sample(f64::from(*i) / 100.0, f64::from(*j) / 100.0); p[0] > 0.5 && p[1] < 0.3 }).count()
    };
    let mut striped = plain.clone();
    striped.apply(&stripe).expect("applies");
    assert_eq!(red(&plain), 0);
    assert!(red(&striped) > 100, "the stripe is not on the cloth");
    striped.apply(&part("wear shirt")).expect("applies");
    assert_eq!(striped.outfit.prints.len(), 0);
    let bad = Part::new("print", Some("top".into()), vec![points(&[[0.0, 0.8], [1.0, 0.8]])]).expect("print");
    assert!(plain.clone().apply(&bad).expect_err("two places").contains("3 to 256"));
}

/// A lock made after a picture shows where it was drawn when the head is turned the same way, on the
/// head and beside it, and swings like any other.
#[test]
fn a_drawn_lock_lies_where_the_picture_has_it() {
    use sculta_anime::hair::shown;
    let way = |p: &[[f64; 3]]| ("points".to_string(), Arg::Points(p.to_vec()));
    let mass = Arg::Points(vec![[-0.2, -0.40, 0.40], [0.4, -0.46, 0.46], [0.7, -0.44, 0.44], [0.95, -0.24, 0.24], [1.08, -0.02, 0.02]]);
    // A fringe lock, one beside the face and a point off the outline.
    let locks = [[[0.02, 1.05, 0.02], [0.10, 0.80, 0.05], [0.12, 0.50, 0.0]], [[0.0, 1.05, 0.02], [0.36, 0.70, 0.05], [0.38, 0.02, 0.0]], [[0.0, 1.05, 0.02], [-0.40, 0.82, 0.04], [-0.62, 0.66, 0.0]]];
    for turn in [-30.0, 0.0, 25.0] {
        let shift = -0.385 * f64::to_radians(turn).sin();
        let mut c = design("girl", &["hair short"]);
        let mass = if let Arg::Points(m) = &mass { Arg::Points(m.iter().map(|r| [r[0], r[1] + shift, r[2] + shift]).collect()) } else { unreachable!() };
        c.apply(&Part::new("hair", Some("drawn".into()), vec![("turn".into(), Arg::Num(turn)), ("mass".into(), mass)]).expect("hair")).expect("applies");
        for l in &locks {
            c.apply(&Part::new("strand", None, vec![way(&l.map(|p| [p[0] + shift, p[1], p[2]]))]).expect("strand")).expect("applies");
        }
        let (m, f) = (c.build(), Figure::new(c.settled().shape));
        check(&m, "drawn");
        let [zero, one] = [0.0, 1.0].map(|z| f.head_at(sculta_core::math::Vec3::new(0.0, 0.0, z)));
        let head = |p: sculta_core::math::Vec3| sculta_core::math::Vec3::new(p.x / f.head, (p.y - f.chin) / f.head, (p.z - zero.z) / (one.z - zero.z));
        for l in &locks {
            let tip = [l[2][0] + shift, l[2][1]];
            let off = piece(&m, "hair").pos.iter().map(|p| { let q = shown(turn, head(*p)); (q[0] - tip[0]).hypot(q[1] - tip[1]) }).fold(9.0, f64::min);
            assert!(off < 0.012, "turned {turn}: the tip drawn at {tip:.2?} is {off:.3} heads away");
        }
        assert!(m.springs.len() >= locks.len(), "turned {turn}: only {} locks swing", m.springs.len());
    }
    // Another style takes its place, and the outline belongs to it alone.
    let mut c = design("boy", &["hair drawn"]);
    c.apply(&Part::new("strand", None, vec![way(&locks[0])]).expect("strand")).expect("applies");
    c.apply(&part("hair short")).expect("applies");
    assert!(c.hair.drawn.is_none() && c.hair.strands.is_empty());
    assert!(c.apply(&part("hair turn=10")).is_err());
}

/// How far along a ray from `from` a mesh is hit last.
fn furthest(g: &Mesh, from: sculta_core::math::Vec3, d: sculta_core::math::Vec3) -> Option<f64> {
    g.triangles()
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| g.pos[i as usize]);
            let (e, f) = (b - a, c - a);
            let p = d.cross(f);
            let det = e.dot(p);
            let s = from - a;
            let (u, q) = (s.dot(p) / det, s.cross(e));
            let w = d.dot(q) / det;
            let r = f.dot(q) / det;
            (det.abs() > 1e-14 && u >= -1e-6 && w >= -1e-6 && u + w <= 1.0 + 1e-6 && r > 0.0).then_some(r)
        })
        .reduce(f64::max)
}

#[test]
fn everything_worn_beside_the_clothes_is_sound() {
    use sculta_anime::worn::THINGS;
    let all: Vec<(&str, &str)> = THINGS.iter().flat_map(|(name, kinds)| kinds.iter().map(move |k| (*name, k.0))).collect();
    // A few at a time, never two of one name.
    let most = THINGS.iter().map(|t| t.1.len()).max().expect("kinds");
    for i in 0..most {
        let calls: Vec<String> = THINGS.iter().map(|(name, kinds)| if kinds.len() > 1 { format!("wear {name} kind={} size={}", kinds[i % kinds.len()].0, [0.6, 1.0, 1.5][i % 3]) } else { format!("wear {name}") }).collect();
        // With hair of many locks, which take the bones that are left.
        let hair = format!("hair {}", ["long_braids", "curly", "messy", "wolf", "wavy"][i % 5]);
        let calls: Vec<&str> = std::iter::once(hair.as_str()).chain(calls.iter().map(String::as_str)).collect();
        let who = BASES[i % BASES.len()];
        // Nobody wears fifteen things at once: here only their form counts.
        let m = design(who, &calls).build();
        sound(&m, &format!("{who} {calls:?}"));
        for part in ["gloves", "choker", "tail", "wings"] {
            piece(&m, part);
        }
        assert!(m.bones.len() < 256, "{} bones", m.bones.len());
    }
    assert!(all.len() > 40);
    // The same word again only changes what it names; another kind starts anew; all can go.
    let mut c = design("girl", &["wear hat kind=witch color=#112233", "wear hat size=1.2"]);
    assert_eq!((c.extras.len(), c.extras[0].size, c.extras[0].color.is_some()), (1, 1.2, true));
    c.apply(&part("wear hat kind=beret")).unwrap();
    assert!(c.extras[0].color.is_none() && c.extras[0].size == 1.0);
    c.apply(&part("wear no_extras")).unwrap();
    assert!(c.extras.is_empty());
}

#[test]
fn hair_stays_under_a_hat() {
    for (hat, hair) in [("cap", "messy"), ("witch", "long"), ("beret", "spiky"), ("beanie", "twin_tails"), ("straw", "ponytail"), ("top", "wolf"), ("santa", "buns")] {
        let c = design("girl", &[&format!("hair {hair}"), &format!("wear hat kind={hat}")]);
        let m = c.build();
        let (f, g) = (Figure::new(c.shape), piece(&m, "hat"));
        let mid = f.head_at(sculta_core::math::Vec3::new(0.0, 0.60, -0.335));
        let (mut seen, mut out, mut worst, mut at) = (0, 0, 0.0_f64, [0.0; 3]);
        for p in piece(&m, "hair").pos.iter().filter(|p| p.y > f.chin + 0.93 * f.head).step_by(23) {
            let d = *p - mid;
            seen += 1;
            if furthest(g, mid, d.normalized()).is_none_or(|r| r < d.len()) {
                out += 1;
                worst = worst.max(d.len() - furthest(g, mid, d.normalized()).unwrap_or(0.0));
                at = [p.x / f.head, (p.y - f.chin) / f.head, p.z / f.head];
            }
        }
        assert!(seen > 20 && out * 50 < seen, "{hat} on {hair}: {out} of {seen} places stick out, up to {worst:.4}, at {at:.2?}");
    }
}

#[test]
fn layers_and_trims_are_sound() {
    for (who, parts) in [
        ("girl", vec!["wear dress sleeves=puff pattern=dots", "wear ruffles at=hem", "wear ruffles at=neck", "wear ruffles at=cuffs", "wear sash", "wear apron", "wear ribbon at=chest"]),
        ("boy", vec!["wear tshirt pattern=stripes", "wear jacket kind=varsity", "wear pants pattern=plaid", "wear pockets at=chest"]),
        ("woman", vec!["wear top neckline=v", "wear jacket kind=denim", "wear skirt pattern=flowers", "wear buttons at=double"]),
        ("man", vec!["wear shirt puff=1.6", "wear vest", "wear cape", "wear belt"]),
        ("girl", vec!["wear sailor puff=1", "wear cardigan", "wear skirt pleats=false", "wear ruffles at=tiers"]),
        ("woman", vec!["wear kimono pattern=flowers puff=1.6"]),
        ("girl", vec!["wear kimono", "wear skirt hem=0.09"]),
    ] {
        let mut m = design(who, &parts);
        check(&m.build(), &format!("{who} {parts:?}"));
        for p in ["wear no_layers", "wear no_trims"] {
            m.apply(&part(p)).unwrap();
        }
        assert!(m.outfit.layer.is_none() && m.outfit.trims.is_empty() && m.outfit.apron.is_none() && m.outfit.cape.is_none());
    }
    // A shirt after a kimono takes its wrap away.
    let c = design("girl", &["wear kimono", "wear shirt"]);
    assert_eq!(c.outfit.bottom, sculta_anime::cloth::Bottom::Skirt);
}

#[test]
fn elves_have_pointed_ears() {
    let far = |c: &Character| { let m = c.build(); piece(&m, "face").pos.iter().map(|p| p.x).fold(f64::MIN, f64::max) / Figure::new(c.shape).head };
    let (plain, elf) = (far(&design("girl", &["hair short"])), far(&design("girl", &["hair short", "head elf=1"])));
    assert!(elf > plain + 0.10, "{plain:.3} and {elf:.3}");
    // Nothing else of the face moves.
    let [a, b] = [design("girl", &[]).build(), design("girl", &["head elf=1"]).build()];
    assert!(alike(&a, &b, "iris") && alike(&a, &b, "mouth") && alike(&a, &b, "lash"));
}

/// Every look is a face of its own: far enough from any other in the form of the face or in its
/// lashes and brows, on a woman and on a man.
#[test]
fn no_two_looks_are_alike() {
    for (who, least) in [("girl", 0.0032), ("boy", 0.0024)] {
        let all: Vec<_> = words("head").iter().map(|w| { let c = design(who, &[&format!("head {w}")]); (w, head(who, &[&format!("head {w}")]), c.shape.height / c.shape.heads) }).collect();
        for (i, (v, a, unit)) in all.iter().enumerate() {
            for (w, b, _) in &all[..i] {
                // The front of the face, from the chin to the brows.
                let low = piece(a, "face").pos.iter().map(|p| p.y).fold(f64::MAX, f64::min);
                let d: Vec<f64> = piece(a, "face").pos.iter().zip(&piece(b, "face").pos).filter(|(p, _)| p.y < low + 0.56 * unit && p.z > 0.0).map(|(p, q)| (*p - *q).len() / unit).collect();
                let mean = d.iter().sum::<f64>() / d.len() as f64;
                assert!(mean > least, "{who}: {v} and {w} are only {:.1} thousandths apart", 1000.0 * mean);
            }
        }
    }
}

/// The faces of everyday people say in one word what it takes several parts to say, and whatever is
/// asked for later has the last word.
#[test]
fn everyday_faces_come_whole() {
    for (who, word, said) in [
        ("man", "quiet", &["head plain much=0.8 width=1.02 jaw=1.08", "eyes narrow width=0.92 height=0.95", "brows straight", "nose size=1.3", "mouth width=1.05"][..]),
        ("boy", "kind", &["head gentle width=1.02", "eyes gentle width=0.92 height=0.85", "brows soft", "nose size=1.1"]),
        ("woman", "poised", &["head mature jaw=1.05", "eyes hooded width=0.96 height=0.88", "brows arched", "nose size=1.3", "mouth width=1.1 full=0.9 lips=#c8746a"]),
    ] {
        let [a, b] = [head(who, &[&format!("head {word}")]), head(who, said)];
        for part in ["face", "iris", "lash", "brow", "mouth"] {
            assert!(alike(&a, &b, part), "{who}, {word}: {part}");
        }
    }
    let c = design("man", &["head strong", "head jaw=1", "eyes round", "nose size=0.9"]);
    assert_eq!([c.face.jaw, c.face.nose, c.face.width], [1.0, 0.9, 1.04]);
    // No paint on the lips of a man.
    assert!(design("woman", &["head poised"]).face.lips.is_some() && design("man", &["head poised"]).face.lips.is_none());
}

/// Whatever a look does to the lids, the iris between them stands upright, round or a little higher
/// than wide as in the finished heads, and alike on both sides.
#[test]
fn an_iris_stays_round_in_every_look() {
    let ratio = |m: &Model, left: bool| {
        let l: Vec<_> = piece(m, "iris").pos.iter().filter(|p| (p.x > 0.0) == left).collect();
        let span = |f: &dyn Fn(&sculta_core::math::Vec3) -> f64| l.iter().map(|p| f(p)).fold(f64::MIN, f64::max) - l.iter().map(|p| f(p)).fold(f64::MAX, f64::min);
        // Of an upright oval the highest place lies over the middle.
        let top = l.iter().max_by(|a, b| a.y.total_cmp(&b.y)).expect("iris").x;
        let mid = l.iter().map(|p| p.x).sum::<f64>() / l.len() as f64;
        [span(&|p| p.y) / span(&|p| p.x), (top - mid) / span(&|p| p.x)]
    };
    for who in ["girl", "boy"] {
        for w in words("head") {
            let m = head(who, &[&format!("head {w}")]);
            let [a, b] = [true, false].map(|left| ratio(&m, left));
            // Those who bring eyes of their own have some lower ones, whose lids hide it above and below.
            let least = if sculta_anime::looks::LOOKS[sculta_anime::looks::named(w).expect("a look")].with.is_empty() { 0.97 } else { 0.85 };
            assert!((least..1.50).contains(&a[0]), "{who}, {w}: {:.2} times as high as wide", a[0]);
            assert!(a[1].abs() < 0.13 && (a[0] - b[0]).abs() < 1e-6, "{who}, {w}: leans {:.2}", a[1]);
        }
    }
}

/// The eyes of every look open, shut and turn like those of our heads.
#[test]
fn eyes_work_in_every_look() {
    for who in ["girl", "boy"] {
        // Cheeks come and go close to the eyes.
        for w in words("head").iter().chain(&["soft cheeks=1.12", "soft cheeks=0.9"]) {
            let m = head(who, &[&format!("head {w}")]);
            let seen = |m: &Model| {
                let (face, iris) = (piece(m, "face"), &piece(m, "iris").pos);
                iris.iter().filter(|p| p.x > 0.0 && !hidden(face, **p)).count() as f64 / iris.iter().filter(|p| p.x > 0.0).count() as f64
            };
            assert!(seen(&m) > 0.40, "{who}, {w}: only {:.2} of the iris shows", seen(&m));
            for face in ["blink", "happy"] {
                let shut = seen(&m.posed(&Vec::new(), &[(face, 1.0)]));
                assert!(shut < 0.08, "{who}, {w}: {shut:.2} of the iris shows with {face}");
            }
            for to in [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]] {
                let p = looking(&m, "t", "calm", &[], to).expect("look");
                let face = piece(&p, "face");
                for part in ["eye_white", "iris"] {
                    let g = piece(&p, part);
                    for q in &g.quads {
                        let c = q.iter().fold(sculta_core::math::Vec3::ZERO, |a, i| a + g.pos[*i as usize]) * 0.25;
                        assert!(hidden(face, c) || !hidden(face, c - sculta_core::math::Vec3::Z * 0.012), "{who}, {w}, {to:?}: the {part} comes through the skin at {c:?}");
                    }
                }
            }
        }
    }
}

/// `much` goes from our head to all of a look, colours and measures stay what they were, and the
/// face of a child is not put on a grown-up.
#[test]
fn a_look_can_be_taken_in_part() {
    let of = |s: &str| head("girl", &[s]);
    assert!(alike(&of("head doll much=0"), &of("head soft"), "face"));
    let (none, half, all) = (of("head soft"), of("head doll much=0.5"), of("head doll"));
    for ((a, b), c) in piece(&none, "face").pos.iter().zip(&piece(&half, "face").pos).zip(&piece(&all, "face").pos) {
        // Halfway, but for the rounding of the lids.
        assert!((a.lerp(*c, 0.5) - *b).len() < 2e-3, "{a:?} {b:?} {c:?}");
    }
    assert_eq!(unlike(&none, &all, "face"), 0.0, "a look paints nothing");
    let mut c = design("girl", &["head jaw=1.1", "eyes gap=1.05", "head keen"]);
    assert!((c.face.jaw - 1.1).abs() < 1e-9 && (c.face.eye_gap - 1.05).abs() < 1e-9);
    assert!(c.apply(&part("head little")).is_ok());
    for who in ["woman", "man"] {
        let e = design(who, &[]).apply(&part("head little")).expect_err("not for grown-ups");
        assert!(e.contains("girl"), "{e}");
        // Not even when it comes some other way.
        let mut c = design(who, &[]);
        c.face.look = sculta_anime::looks::named("little").expect("a look");
        assert_eq!(c.settled().face.look, 0);
    }
}
