use sculta_anime::{character::*, cloth::*, hair::*, head::*, paint::*, pose, vrm};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = Character::default();
    let c = match a[2].as_str() {
        "sailor" => d,
        "blazer" => Character { hair: Hair { color: hex(0x3a3f6b), tips: hex(0x5a66a8), back: 2.1, sides: 0.95, ..d.hair }, face: Face { iris: hex(0x8a5bd0), brow: hex(0x2c3052), ..d.face },
            outfit: Outfit { top: Top::Blazer, top_color: hex(0x2f3a5f), trim: hex(0xb03040), pattern: Pattern::Plaid, bottom_color: hex(0xa8404a), neck: Neck::Tie, neck_color: hex(0xb03040), socks: 0.50, sock_color: hex(0x24242c), ..d.outfit }, ..d },
        "hoodie" => Character { male: 1.0, height: 1.74, heads: 6.7, hair: Hair { color: hex(0x3b3b45), tips: hex(0x54545f), back: 0.42, sides: 0.28, spiky: 1.0, bangs: Bangs::Spiky, volume: 0.9, ..d.hair }, face: Face { iris: hex(0x3f9a72), brow: hex(0x2b2b33), eye_size: 0.78, eye_sharp: 0.7, jaw: 0.7, ..d.face },
            outfit: Outfit { top: Top::Hoodie, top_color: hex(0xe8903a), trim: hex(0xfff3e0), bottom: Bottom::Pants, bottom_color: hex(0x39435c), socks: 0.1, sock_color: hex(0xffffff), shoes: Shoes::Sneakers, shoe_color: hex(0xc7413b), neck: Neck::None, ..d.outfit }, ..d },
        "twin" => Character { hair: Hair { color: hex(0xf2c14e), tips: hex(0xffa58a), bangs: Bangs::Swept, tails: Tails::Twin, tail_length: 2.2, sides: 0.7, ahoge: true, ..d.hair }, face: Face { iris: hex(0x2fa3a8), brow: hex(0xb98a30), eye_tilt: 0.8, ..d.face },
            outfit: Outfit { top: Top::Sweater, top_color: hex(0xf6e3c0), trim: hex(0x7a3b4a), pattern: Pattern::Plaid, bottom_color: hex(0x7a3b4a), socks: 0.5, sock_color: hex(0xffffff), ..d.outfit }, ..d },
        x => panic!("{x}") };
    let t = std::time::Instant::now();
    let m = c.build();
    println!("tris {} in {:?}", m.triangles(), t.elapsed());
    let p = pose::named(&a[3]).unwrap();
    let shapes: Vec<(&str, f64)> = a.get(4).map(|s| vec![(s.as_str(), 1.0)]).unwrap_or_default();
    let mut m = if a[3] == "t" && shapes.is_empty() { m } else { m.posed(&p, &shapes) };
    if a[3] != "t" { m.shapes.clear(); }
    std::fs::write(&a[1], vrm::write(&m)).unwrap();
}
