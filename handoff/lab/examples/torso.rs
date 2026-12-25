use sculta_anime::{body::Figure, parts::base};
fn main() { for who in ["girl", "woman"] { let c = base(who).unwrap(); let f = Figure::new(c.shape); let form = f.torso(0.0); println!("{who} girth/h {:.4} bust {:.2}", f.girth / c.shape.height, c.shape.bust);
    for s in [0.665, 0.69, 0.70, 0.71, 0.72, 0.725, 0.73, 0.735, 0.74, 0.745, 0.75, 0.76, 0.78] { let y = s * c.shape.height; let z = form.at(form.angle(0.036 * c.shape.height, y), y).z / c.shape.height; println!("  {s:.3} share {:.4} z/h {z:.4}", f.share(y)); } } }
