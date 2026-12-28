// alto: cuanto suben o bajan menton y coronilla con cada cara, en milesimas de cabeza, y el alto que queda
use sculta_anime::{bend::Bend, head::{Expression, Face, Head}, looks::LOOKS};
use sculta_core::math::Vec3;
fn main() { for (look, l) in LOOKS.iter().enumerate() { for kin in [0.0, 1.0] { let f = Face { kin, look, ..Face::default() }; let b = Bend::new(&f); let c = Head::plain(&f).build(&Expression::CALM).skin; let y: Vec<f64> = c.pos.iter().map(|p| p.y).collect(); let (lo, hi) = (y.iter().copied().fold(9.0, f64::min), y.iter().copied().fold(-9.0, f64::max));
  let top = Vec3::new(0.0, 1.0, -0.313); println!("{:8} {kin} coronilla {:+.1} mas baja {:+.1} mas alta {:+.1}", l.name, 1000.0 * (b.skin(top) - top).y, 1000.0 * lo, 1000.0 * (hi - 1.0)); } } }
