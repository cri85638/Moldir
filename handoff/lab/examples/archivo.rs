// archivo : segundos de cada paso al escribir el .vrm
use sculta_anime::{avatar::{Design, Figure, Look}, parts::{base, Arg, Part}}; use sculta_core::scene::Avatar;
fn part(call: &str) -> Part { let mut w = call.split_whitespace(); let name = w.next().unwrap(); let (k, word): (Vec<&str>, Vec<&str>) = w.partition(|w| w.contains('=')); Part::new(name, word.first().map(|w| w.to_string()), k.iter().filter_map(|k| k.split_once('=')).map(|(k, v)| (k.to_string(), v.parse().map_or_else(|_| Arg::Text(v.into()), Arg::Num))).collect()).unwrap() }
fn main() { for l in std::env::args().skip(1) { let mut it = l.split('|').map(str::trim); let mut c = base(it.next().unwrap()).unwrap(); for p in it { c.apply(&part(p)).unwrap(); }
 let mut t = std::time::Instant::now(); let mut say = |n: &str| { print!("{n} {:.2}  ", t.elapsed().as_secs_f64()); t = std::time::Instant::now(); };
 let f = Figure::new(Design { character: c, props: vec![], pose: "relaxed".into(), face: "calm".into(), look: [0.0; 2], hands: Default::default() }, &Look { show: "all", at: sculta_core::math::Vec3::ZERO, turn: 0.0 }).unwrap(); say("figura");
 f.maps(); say("mapas"); f.portrait(512); say("retrato"); let m = f.packed(); say("resto de packed"); let o = sculta_anime::vrm::write_as(&m, &Default::default(), None); say("escribir"); let a = f.file(); say("archivo otra vez"); println!("{} {}", o.len(), a.len()); } }
