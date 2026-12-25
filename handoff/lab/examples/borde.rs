use sculta_anime::parts::base;
fn main() { for w in ["girl","boy","man"] { let c = base(w).unwrap(); let f = c.face.settled(); println!("{w}: niveles ceja {:.3}  ojo {:?}  jaw {:.3} cheeks {:.3} chin {:.3} point {:.3} brow_y {:.2}", sculta_anime::kin::level(f.kin), sculta_anime::head::eye(f.kin), f.jaw, f.cheeks, f.chin, f.point, f.brow_y); } }
