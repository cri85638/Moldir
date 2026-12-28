// vivo: cuánto tarda un instante de la tela en vivo (un solo hilo con taskset -c 0) y qué tan estable es, con el cuerpo caminando
use sculta_anime::{parts::{base, Arg, Part}, sim::live::Live, pose::{named, Pose}};
use sculta_core::math::Vec3;
fn part(call: &str) -> Part { let mut w = call.split_whitespace(); let name = w.next().unwrap(); let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('=')); Part::new(name, word.first().map(|w| w.to_string()), k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), match v { "true" => Arg::Flag(true), "false" => Arg::Flag(false), v => v.parse().map_or_else(|_| Arg::Text(v.into()), Arg::Num) })).collect()).unwrap() }
fn main() { for l in std::env::args().skip(1) { let mut it = l.split('|').map(str::trim); let mut c = base(it.next().unwrap()).unwrap(); for p in it { c.apply(&part(p)).unwrap(); } let m = c.build(); let t = std::time::Instant::now(); let mut v = Live::new(&m, &c.wall(), &c.feels()).unwrap(); let hang = t.elapsed().as_secs_f64();
  let walk = named("walk").unwrap(); let bones = |k: f64| { let p: Pose = walk.iter().map(|(n, r)| (n.clone(), r.map(|a| a * k))).collect(); sculta_anime::sim::live::bones(&m, &p) };
  let ps = v.pieces(); let mut last: Vec<f32> = Vec::new(); let mut worst: std::collections::BTreeMap<(String,u8), (f32, usize, usize, usize)> = Default::default();
  for f in 0..150 { let b = bones(1.0 - (f as f64 / 60.0 * 5.0).cos().abs() * 0.8); let o = v.step(&b, 1.0 / 60.0, [0.0; 3], -1.0);
    if f > 20 { let mut at = 0; for (p, n) in &ps { for kind in 0..2u8 { for i in 0..3*n { let d = (o[at+i]-last[at+i]).abs(); let e = worst.entry((m.parts[*p].name.to_string(), kind)).or_insert((0.0,0,0,0)); if d > e.0 { *e = (d, i/3, f, 0) } if d > [0.03,0.5][kind as usize] { e.3 += 1 } } at += 3*n; } } }
    last = o; }
  println!("{l} {hang:.2}"); for (k, w) in worst { println!("   {:?} {}: {:.3} punto {} momento {} cuantos {}", k.0, ["lugar","normal"][k.1 as usize], w.0, w.1, w.2, w.3); } let _ = Vec3::ZERO; } }
