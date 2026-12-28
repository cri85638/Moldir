use sculta_anime::{head::{Expression, Head}};
use sculta_anime::{looks::LOOKS, parts::{base, Part}};
fn main() { for who in ["girl", "boy"] { for l in &LOOKS { let mut c = base(who).unwrap(); c.apply(&Part::new("head", Some(l.name.into()), vec![]).unwrap()).unwrap(); let c = c.settled(); let h = Head::plain(&c.face).build(&Expression::CALM);
  let p: Vec<_> = h.iris.pos.iter().filter(|p| p.x > 0.0).collect(); let s = |f: fn(&sculta_core::math::Vec3) -> f64| { let a = p.iter().map(|p| f(p)).fold(f64::MAX, f64::min); let b = p.iter().map(|p| f(p)).fold(f64::MIN, f64::max); (a, b) };
  let (x, y) = (s(|p| p.x), s(|p| p.y)); let top = p.iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap().x; println!("{who} {:8} ancho {:.4} alto {:.4} razon {:.3} inclina {:+.3} centro {:.3} {:.3}", l.name, x.1 - x.0, y.1 - y.0, (y.1 - y.0) / (x.1 - x.0), (top - (x.0 + x.1) / 2.0) / (x.1 - x.0), (x.0 + x.1) / 2.0, (y.0 + y.1) / 2.0); } } }
