use sculta_anime::{body::*, character::*, head::*, mesh::*, hair::*, model::*, paint::*, pose, toon, vrm};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let set: Vec<(String, f64)> = a[3..].iter().filter_map(|s| s.split_once('=')).map(|(k, v)| (k.into(), v.parse().unwrap())).collect();
    let get = |k: &str, d: f64| set.iter().find(|s| s.0 == k).map_or(d, |s| s.1);
    let mut c = Character::default();
    c.shape.heads = get("heads", c.shape.heads); c.shape.male = get("male", 0.0); c.shape.legs = get("legs", 1.0);
    c.face.eye_height = get("eh", c.face.eye_height); c.face.eye_width = get("ew", c.face.eye_width);
    for x in a[3..].iter().filter(|x| !x.contains('=')) { let h = &mut c.hair; match x.as_str() {
        "long" => { h.back = 2.1; h.sides = 1.0; h.color = hex(0x2f3558); h.tips = hex(0x5a66a8); }
        "swept" => h.bangs = Bangs::Swept, "parted" => h.bangs = Bangs::Parted, "spiky" => { h.bangs = Bangs::Spiky; h.spiky = 1.0; h.back = 0.45; h.sides = 0.30; h.color = hex(0x3b3b45); h.tips = hex(0x54545f); h.volume = 0.7; }
        "twin" => { h.tails = Tails::Twin; h.color = hex(0xeec05a); h.tips = hex(0xf0a088); h.bangs = Bangs::Swept; }
        "pony" => { h.tails = Tails::Pony; h.color = hex(0xb8453c); h.tips = hex(0xd8705a); h.bangs = Bangs::Parted; }
        _ => {} }
        use sculta_anime::cloth::*; let o = &mut c.outfit; match x.as_str() {
        "blazer" => { o.top = Top::Blazer; o.neck = Neck::Tie; o.neck_color = hex(0xb03040); o.top_color = hex(0x2f3a5f); o.bottom_color = hex(0x8e3a44); o.pattern = Pattern::Plaid; o.socks = 0.56; o.sock_color = hex(0x26262e); }
        "hoodie" => { o.top = Top::Hoodie; o.neck = Neck::None; o.top_color = hex(0xe8a05a); o.trim = hex(0xfff3e0); }
        "tshirt" => { o.top = Top::TShirt; o.neck = Neck::None; o.top_color = hex(0xf2f2f4); o.trim = hex(0x5a78b8); o.sleeve = 0.30; }
        "sweater" => { o.top = Top::Sweater; o.top_color = hex(0xf2dfc0); o.trim = hex(0x7a3b4a); o.bottom_color = hex(0x7a3b4a); o.pattern = Pattern::Plaid; }
        "pants" => { o.bottom = Bottom::Pants; o.bottom_color = hex(0x39435c); o.shoes = Shoes::Sneakers; o.shoe_color = hex(0xb8443c); o.socks = 0.1; o.sock_color = hex(0xffffff); }
        "shorts" => { o.bottom = Bottom::Shorts; o.bottom_color = hex(0x2a2c36); o.shoes = Shoes::Sneakers; o.hem = 0.50; o.socks = 0.1; o.sock_color = hex(0xffffff); }
        _ => {} } }
    let m = match a[2].as_str() {
        "head" => {
            let f = Figure::new(c.shape);
            let mut m = Model { name: "head".into(), bones: f.bones(), ..Default::default() };
            let mut g = f.skin(&m.bones, |p| p.y > f.y(0.9)); g.smooth_normals();
            m.toons.push(Toon { name: "body", image: Image::flat(c.face.skin), shade: [0.965, 0.80, 0.78], line: 0.0006, ink: hex(0x5a2a2a), line_mask: None, double_sided: false });
            m.parts.push(Part { name: "body", mesh: g, toon: 0 });
            c.head(&mut m, &f, 0.0007, hex(0x5a2a2a), [0.965, 0.80, 0.78]);
            c.hair(&mut m, &f, 0.0007);
            m
        }
        "bare" => {
            let f = Figure::new(c.shape);
            let mut m = Model { name: "bare".into(), bones: f.bones(), ..Default::default() };
            let mut g = f.skin(&m.bones, |_| true); g.smooth_normals();
            m.toons.push(Toon { name: "body", image: Image::flat(hex(0xd8dce8)), shade: [0.8, 0.82, 0.9], line: 0.001, ink: hex(0x303a50), line_mask: None, double_sided: false });
            m.parts.push(Part { name: "body", mesh: g, toon: 0 });
            c.head(&mut m, &f, 0.0006, hex(0x5a2a2a), [0.965, 0.80, 0.78]);
            m
        }
        _ => c.build(),
    };
    let e = Expression::CALM; let _ = (e, v(0., 0., 0.));
    let p = m.posed(&pose::named(if get("t", 0.0) > 0.0 { "t" } else { "stand" }).unwrap(), &[]);
    std::fs::write(&a[1], vrm::write(&m)).unwrap();
    std::fs::write(a[1].replace(".vrm", ".png"), toon::png(&p, "quad", 900, true).unwrap()).unwrap();
    println!("tris {}", m.triangles());
}
