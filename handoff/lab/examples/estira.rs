// estira: cuanto estira y encoge la piel cada cara (1 = nada), a much 1 y 1.2
use sculta_anime::{head::{Face, Head}, looks::{Field, LOOKS}};
use sculta_core::math::Vec3;
fn main() {
    for (look, l) in LOOKS.iter().enumerate().skip(1) { for kin in [0.0, 0.82, 1.0] {
        let plain = Face { kin, ..Face::default() }; let head = Head::plain(&plain); print!("{:8} {kin:4}", l.name);
        for much in [1.0, 1.2] { let f = Field::of(look, much, kin).unwrap(); let (mut lo, mut hi) = ((9.0, Vec3::ZERO), (0.0, Vec3::ZERO));
            for i in 0..=22 { for j in 0..=40 { let p = head.on_face(0.0125 * f64::from(i), 0.01 + 0.0225 * f64::from(j)); for d in [Vec3::X, Vec3::Y] { let k = 1.0 + ((f.at(p + d * 1e-4) - f.at(p)) * 1e4).dot(d); if k < lo.0 { lo = (k, p) } if k > hi.0 { hi = (k, p) } } } }
            print!("  | {much}: {:.2} en ({:.2} {:.2})  {:.2} en ({:.2} {:.2})", lo.0, lo.1.x, lo.1.y, hi.0, hi.1.x, hi.1.y); } println!();
    } }
}
