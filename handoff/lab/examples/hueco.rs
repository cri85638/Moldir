use sculta_anime::parts::{base, Arg, Part};
fn main() {
    for (n, who, a) in [("chica","girl",""),("hombre","man",""),("aoi","girl","width=1.03 chin=0.88 point=0.30 cheeks=1.05"),("yuki","girl","width=0.965 chin=1.05 point=0.30 cheeks=0.96"),("mio","girl","jaw=1.05 cheeks=1.02 chin=0.96"),("sora","woman","width=0.98 jaw=0.97 chin=1.07 point=0.30 cheeks=0.95"),("rei","woman","width=0.98 chin=1.04 point=0.25"),("mujer","woman",""),("ryu","boy",""),
        ("redonda","girl","point=0"),("bulbo","girl","point=0 chin=1.26 jaw=0.87 cheeks=1.1"),("concava","girl","point=1 chin=1.26 jaw=0.87 cheeks=1.13"),("bulboh","man","point=0 chin=1.26 jaw=0.87 cheeks=1.1"),("larga","girl","chin=1.26"),("estrecha","girl","jaw=0.87")] {
        let mut c = base(who).unwrap(); if !a.is_empty() { c.apply(&Part::new("head", None, a.split(' ').map(|k| { let (k, v) = k.split_once('=').unwrap(); (k.to_string(), Arg::Num(v.parse().unwrap())) }).collect()).unwrap()).unwrap(); }
        let h = c.face.hollows(); let s = c.face.settled(); println!("{n:9} llana {:.4} cara {:.4}  | tras asentar: jaw {:.3} cheeks {:.3} chin {:.3} point {:.3} width {:.3} hueco {:.4}", h[0], h[1], s.jaw, s.cheeks, s.chin, s.point, s.width, s.hollows()[1]);
    }
}
