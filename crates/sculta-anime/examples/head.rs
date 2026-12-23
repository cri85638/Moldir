use sculta_anime::{hair::*, head::*, mesh::*, model::*, paint::*, vrm};
fn main() {
    let f = Face { skin: hex(0xffe3d3), iris: hex(0x3f8fd6), lash: hex(0x33222e), brow: hex(0x6b4a3f), eye_size: 1.0, eye_sharp: 0.0, eye_tilt: 0.3, jaw: 0.0 };
    let a: Vec<f64> = std::env::args().skip(2).map(|s| s.parse().unwrap()).collect();
    let mut e = Expression::CALM;
    if a.len() > 3 { e.eyes = a[0]; e.joy = a[1]; e.mouth = a[2]; e.smile = a[3]; }
    let h = Head { face: &f }.build(&e);
    let mut m = Model { name: "head".into(), ..Default::default() };
    m.bones.push(Bone { name: "hips".into(), parent: None, at: v(0., 0., 0.), human: true });
    for n in ["spine", "head", "leftUpperLeg", "leftLowerLeg", "leftFoot", "rightUpperLeg", "rightLowerLeg", "rightFoot", "leftUpperArm", "leftLowerArm", "leftHand", "rightUpperArm", "rightLowerArm", "rightHand"] {
        let k = m.bones.len();
        let up = match n { "leftUpperLeg" | "rightUpperLeg" => 0, "leftUpperArm" | "rightUpperArm" => 1, _ => k - 1 };
        m.bones.push(Bone { name: n.into(), parent: Some(up), at: v(0., 0., 0.), human: true });
    }
    let ink = hex(0x5a2a2a);
    for (n, mut g, image, shade, line) in [
        ("skin", h.skin, paint_skin(&f), hex(0xf6c3bd), 0.0045), ("white", h.white, paint_white(&f), [1.; 3], 0.), ("iris", h.iris, paint_iris(&f), [1.; 3], 0.),
        ("lash", h.lash, Image::flat(f.lash), [1.; 3], 0.), ("brow", h.brow, Image::flat(f.brow), [1.; 3], 0.), ("line", h.line, Image::flat(hex(0xb9786f)), [1.; 3], 0.), ("mouth", h.mouth, paint_mouth(&f), [1.; 3], 0.)] {
        g.smooth_normals();
        if n == "skin" { g.blend_normals(0.75, egg_normal); }
        m.toons.push(Toon { name: n, image, shade, line, ink, line_mask: (n == "skin").then(line_mask), double_sided: false });
        m.parts.push(Part { name: n, mesh: g, toon: m.toons.len() - 1 });
    }
    let st = std::env::var("HAIR").unwrap_or_default();
    let base = Hair { color: hex(0x7a4a3a), tips: hex(0xa8644a), bangs: Bangs::Straight, sides: 0.62, back: 0.62, tails: Tails::None, tail_length: 1.6, spiky: 0.0, curl: 1.0, wave: 0.0, volume: 0.4, ahoge: false, seed: 1 };
    let hr = match st.as_str() {
        "twin" => Hair { color: hex(0xf2c14e), tips: hex(0xffa58a), bangs: Bangs::Swept, tails: Tails::Twin, tail_length: 1.9, sides: 0.7, ahoge: true, ..base },
        "long" => Hair { color: hex(0x3a3f6b), tips: hex(0x5a66a8), back: 2.2, sides: 0.9, bangs: Bangs::Straight, ..base },
        "spiky" => Hair { color: hex(0x3b3b45), tips: hex(0x54545f), back: 0.42, sides: 0.28, spiky: 1.0, bangs: Bangs::Spiky, volume: 0.9, ..base },
        "pony" => Hair { color: hex(0xc9483f), tips: hex(0xe0705a), tails: Tails::Pony, bangs: Bangs::Parted, ..base },
        "none" => { println!("bald"); std::fs::write(std::env::args().nth(1).unwrap(), vrm::write(&m)).unwrap(); return; }
        _ => base };
    let mut hp = hr.build(&|p| p);
    hp.hair.smooth_normals(); hp.hair.blend_normals(0.35, ball_normal);
    m.toons.push(Toon { name: "hair", image: paint_hair(&hr), shade: [0.74, 0.66, 0.80], line: 0.004, ink: times(hr.color, 0.30), line_mask: None, double_sided: false });
    m.parts.push(Part { name: "hair", mesh: hp.hair, toon: m.toons.len() - 1 });
    if !hp.ties.pos.is_empty() { hp.ties.smooth_normals(); m.toons.push(Toon { name: "tie", image: Image::flat(hex(0xd8344a)), shade: [0.7; 3], line: 0.004, ink, line_mask: None, double_sided: false });
    m.parts.push(Part { name: "tie", mesh: hp.ties, toon: m.toons.len() - 1 }); }
    println!("tris {}", m.triangles());
    std::fs::write(std::env::args().nth(1).unwrap(), vrm::write(&m)).unwrap();
}
