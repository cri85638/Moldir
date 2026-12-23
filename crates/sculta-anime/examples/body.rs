use sculta_anime::{body::*, model::*, paint::*, vrm};
fn main() {
    let a: Vec<f64> = std::env::args().skip(2).map(|s| s.parse().unwrap()).collect();
    let f = Figure::new(1.6, a.first().copied().unwrap_or(6.3), a.get(1).copied().unwrap_or(0.0));
    let mut m = Model { name: "body".into(), bones: f.bones(), ..Default::default() };
    let mut g = f.skin(&m.bones, |_| true);
    g.smooth_normals();
    println!("quads {} verts {}", g.quads.len(), g.pos.len());
    m.toons.push(Toon { name: "skin", image: Image::flat(hex(0xb9c4d6)), shade: hex(0xa9b4c8), line: 0.0015, ink: hex(0x303a50), line_mask: None, double_sided: false });
    m.parts.push(Part { name: "skin", mesh: g, toon: 0 });
    std::fs::write(std::env::args().nth(1).unwrap(), vrm::write(&m)).unwrap();
}
