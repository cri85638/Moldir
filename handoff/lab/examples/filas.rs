use sculta_anime::parts::{base, Arg, Part};
fn main() {
    for who in ["man", "woman"] {
        let mut c = base(who).unwrap(); c.apply(&Part::new("body", Some("muscular".into()), Vec::<(String, Arg)>::new()).unwrap()).unwrap();
        let f = sculta_anime::body::Figure::new(c.shape); let m = c.mannequin(); let b = &m.parts.iter().find(|p| p.name == "body").unwrap().mesh;
        let mut v: Vec<[f64; 3]> = b.pos.iter().filter(|p| p.x > -1e-6 && p.z > 0.0 && p.x < f.g(0.06)).map(|p| [f.share(p.y), p.x / f.girth, p.z / f.girth]).filter(|p| (0.63..0.86).contains(&p[0])).collect();
        v.sort_by(|a, b| b[0].total_cmp(&a[0])); println!("{who} g={:.3}", f.girth);
        for p in v { println!("{:.4} x{:.4} z{:.4}", p[0], p[1], p[2]); }
    }
}
