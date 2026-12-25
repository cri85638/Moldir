// Perfil de la linea media delante y detras en los cuerpos base, y si las cartas de mano y pie se pisan. Solo numeros.
fn main() { for (k, b) in sculta_anime::bodies::bodies().two.iter().enumerate() { println!("cuerpo {k} hombro {:?} codo {:?} muneca {:?}", b.arm[0], b.arm[1], b.arm[2]);
    let mut c: Vec<_> = b.points.iter().filter(|p| p.at.x < 0.0005 && p.at.y > 0.56).collect(); c.sort_by(|a, b| a.at.y.total_cmp(&b.at.y));
    println!(" delante {}", c.iter().filter(|p| p.at.z > 0.0).map(|p| format!("{:.3}:{:.4}", p.at.y, p.at.z)).collect::<Vec<_>>().join(" "));
    println!(" detras {}", c.iter().filter(|p| p.at.z < 0.0).map(|p| format!("{:.3}:{:.4}", p.at.y, p.at.z)).collect::<Vec<_>>().join(" "));
    for x in [0.03, 0.045, 0.06, 0.075, 0.09] { let mut v: Vec<_> = b.points.iter().filter(|p| (p.at.x - x).abs() < 0.006 && p.at.y > 0.86).collect(); v.sort_by(|a, b| b.at.y.total_cmp(&a.at.y)); println!(" x {x}: alto {}", v.iter().take(8).map(|p| format!("{:.3}/{:.3}", p.at.y, p.at.z)).collect::<Vec<_>>().join(" ")); } } }
