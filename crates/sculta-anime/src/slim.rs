//! Lighter files for programs with tight limits: skin that no one sees is left out, everything is
//! painted on one picture, and pictures are made smaller.

use crate::canvas;
use crate::file::FileOptions;
use crate::mesh::Mesh;
use crate::model::{Model, Part, Shape, Toon};
use crate::paint::Image;
use sculta_core::math::Vec3;

pub fn slimmed(mut m: Model, o: &FileOptions) -> Model {
    if o.hidden {
        unseen(&mut m);
    }
    if o.atlas > 0 {
        m = merged(&m, o.atlas);
    }
    if o.texture > 0 {
        for t in &mut m.toons {
            t.image = smaller(&t.image, o.texture);
        }
        for k in m.baked.iter_mut().flatten() {
            for i in [&mut k.normal, &mut k.height, &mut k.occlusion] { *i = smaller(i, o.texture) }
        }
    }
    m
}

/// A picture no longer than `most` on its longer side.
fn smaller(i: &Image, most: usize) -> Image {
    let long = i.w.max(i.h);
    if long <= most {
        return i.clone();
    }
    let k = long.div_ceil(most);
    let px = i.pixels();
    let (w, h) = (i.w / k, i.h / k);
    let out = (0..w * h)
        .map(|n| {
            let (x, y) = (n % w * k, n / w * k);
            let mut sum = [0usize; 4];
            (0..k * k).for_each(|j| { let p = px[(y + j / k) * i.w + x + j % k]; let a = usize::from(p[3]); (0..3).for_each(|c| sum[c] += usize::from(p[c]) * a); sum[3] += a });
            let a = sum[3].max(1);
            [(sum[0] / a) as u8, (sum[1] / a) as u8, (sum[2] / a) as u8, (sum[3] / (k * k)) as u8]
        })
        .collect();
    Image::from_rgba(w, h, out)
}

/// Leaves out the skin of the body that lies well under cloth.
fn unseen(m: &mut Model) {
    let Some(b) = m.parts.iter().position(|p| p.name == "body") else { return };
    let over: Vec<&Mesh> = m.parts.iter().filter(|p| matches!(p.name, "top" | "shirt" | "trousers" | "skirt" | "socks" | "coat" | "jacket" | "vest" | "shoe_tops" | "shoes" | "gloves")).filter(|p| m.toons[p.toon].image.holes().is_none()).map(|p| &p.mesh).collect();
    let g = &m.parts[b].mesh;
    let met = crate::fit::over(g, &over, 0.004);
    // Only where all around is covered too, so no edge ever shows.
    let mut covered: Vec<bool> = met.iter().map(Option::is_some).collect();
    let old = covered.clone();
    for q in &g.quads {
        if q.iter().any(|i| !old[*i as usize]) {
            q.iter().for_each(|i| covered[*i as usize] = false);
        }
    }
    let quads: Vec<[u32; 4]> = g.quads.iter().filter(|q| !q.iter().all(|i| covered[*i as usize])).copied().collect();
    cut(m, b, quads);
}

/// Keeps some of the faces of a piece, and only the points they use.
fn cut(m: &mut Model, k: usize, quads: Vec<[u32; 4]>) {
    let g = &m.parts[k].mesh;
    let mut new = vec![u32::MAX; g.pos.len()];
    let mut from = Vec::new();
    for i in quads.iter().flatten() {
        if new[*i as usize] == u32::MAX {
            new[*i as usize] = from.len() as u32;
            from.push(*i as usize);
        }
    }
    let of = |i: &usize| *i;
    m.parts[k].mesh = Mesh {
        pos: from.iter().map(|i| g.pos[of(i)]).collect(),
        nrm: from.iter().map(|i| g.nrm[of(i)]).collect(),
        uv: from.iter().map(|i| g.uv[of(i)]).collect(),
        skin: from.iter().map(|i| g.skin[of(i)]).collect(),
        quads: quads.iter().map(|q| q.map(|i| new[i as usize])).collect(),
    };
    for s in m.shapes.iter_mut().flat_map(|s| s.moves.iter_mut()).filter(|s| s.0 == k) {
        s.1 = from.iter().map(|i| s.1[*i]).collect();
    }
}

/// The last strip round a tube runs back over all of the picture to where it began, which shows as a line once
/// others lie beside it. It gets corners of its own at the far edge.
fn closed(g: &Mesh) -> (Mesh, Option<Vec<u32>>) {
    let wide = |q: &[u32; 4]| { let u = q.map(|i| g.uv[i as usize][0]); u.iter().copied().fold(f32::MIN, f32::max) - u.iter().copied().fold(f32::MAX, f32::min) > 0.6 };
    if !g.quads.iter().any(wide) {
        return (g.clone(), None);
    }
    let mut out = g.clone();
    let mut from: Vec<u32> = (0..g.pos.len() as u32).collect();
    let mut twin = std::collections::HashMap::new();
    for q in out.quads.iter_mut().filter(|q| wide(q)) {
        for i in q.iter_mut().filter(|i| g.uv[**i as usize][0] < 0.4) {
            let old = *i as usize;
            *i = *twin.entry(old).or_insert_with(|| {
                out.pos.push(g.pos[old]);
                out.nrm.push(g.nrm[old]);
                out.skin.push(g.skin[old]);
                out.uv.push([1.0, g.uv[old][1]]);
                from.push(old as u32);
                (from.len() - 1) as u32
            });
        }
    }
    (out, Some(from))
}

/// How pieces may share a material: holes, half clear, or solid.
fn kind(t: &Toon) -> usize {
    match t.image.holes() { None => 0, Some(false) => 1, Some(true) => 2 }
}

/// Everything painted on one picture `side` pixels wide, with a second one for the shade, and as few
/// materials as solid, cut and clear pieces need.
fn merged(m: &Model, side: usize) -> Model {
    const GAP: usize = 4;
    // Every piece with its picture; what repeats its picture is spread out first.
    let mut own: Vec<(usize, Mesh, Image, Option<Vec<u32>>)> = m
        .parts
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let image = &m.toons[p.toon].image;
            let off = p.mesh.uv.iter().flatten().any(|c| !(-0.001..=1.001).contains(c));
            if off { let (g, i, from) = canvas::spread(&p.mesh, image); (k, g, i, Some(from)) } else { let (g, from) = closed(&p.mesh); (k, g, image.clone(), from) }
        })
        .collect();
    // The largest first, shelf by shelf, all smaller by the same share until they fit.
    let size = |i: &Image, k: f64| if i.w.max(i.h) <= 8 { [4, 4] } else { [((i.w as f64 * k).ceil() as usize).max(4), ((i.h as f64 * k).ceil() as usize).max(4)] };
    let mut order: Vec<usize> = (0..own.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse((own[*i].2.h, own[*i].2.w)));
    let mut k = 1.0;
    let at = loop {
        let (mut x, mut y, mut row) = (GAP, GAP, 0);
        let mut at = vec![[0usize; 2]; own.len()];
        let mut fits = true;
        for i in &order {
            let [w, h] = size(&own[*i].2, k);
            if x + w + GAP > side {
                (x, y, row) = (GAP, y + row + 2 * GAP, 0);
            }
            at[*i] = [x, y];
            (x, row) = (x + w + 2 * GAP, row.max(h));
            fits &= w + 2 * GAP <= side && y + h + GAP <= side;
        }
        if fits || k < 0.02 {
            break at;
        }
        k *= 0.94;
    };
    let mut px = vec![[128u8, 128, 128, 255]; side * side];
    let mut dark = px.clone();
    let mut wide = vec![[0u8; 4]; side * side];
    let line = m.toons.iter().map(|t| t.line).fold(0.0, f64::max);
    for ((part, g, image, _), [x0, y0]) in own.iter_mut().zip(&at) {
        let t = &m.toons[m.parts[*part].toon];
        let [w, h] = size(image, k);
        for y in y0 - GAP..(y0 + h + GAP).min(side) {
            for x in x0 - GAP..(x0 + w + GAP).min(side) {
                let u = ((x as f64 + 0.5 - *x0 as f64) / w as f64).clamp(0.5 / w as f64, 1.0 - 0.5 / w as f64);
                let v = 1.0 - ((y as f64 + 0.5 - *y0 as f64) / h as f64).clamp(0.5 / h as f64, 1.0 - 0.5 / h as f64);
                let c = image.at(u, v);
                let n = y * side + x;
                px[n] = c;
                let s = [0, 1, 2].map(|i| (f64::from(c[i]) * t.shade[i]).round() as u8);
                dark[n] = [s[0], s[1], s[2], 255];
                let on = t.line_mask.as_ref().map_or(1.0, |m| m.sample(u, v)[1]) * t.line / line.max(1e-9);
                wide[n] = [(on * 255.0).round() as u8; 3].into_iter().chain([255]).collect::<Vec<u8>>().try_into().unwrap_or([0; 4]);
            }
        }
        for c in &mut g.uv {
            let u = (*x0 as f64 + f64::from(c[0]) * w as f64) / side as f64;
            let v = 1.0 - (*y0 as f64 + (1.0 - f64::from(c[1])) * h as f64) / side as f64;
            *c = [u as f32, v as f32];
        }
    }
    let solid: Vec<[u8; 4]> = px.iter().map(|p| [p[0], p[1], p[2], 255]).collect();
    let pictures = [Image::from_rgba(side, side, solid), Image::from_rgba(side, side, px)];
    // Shade and lines need less detail.
    let (dark, wide) = (smaller(&Image::from_rgba(side, side, dark), side / 2), smaller(&Image::from_rgba(side, side, wide), side / 4));
    let mut out = Model { name: m.name.clone(), bones: m.bones.clone(), springs: m.springs.clone(), balls: m.balls.clone(), ..Default::default() };
    let mut shapes: Vec<Shape> = m.shapes.iter().map(|s| Shape { moves: Vec::new(), ..s.clone() }).collect();
    // Cloth is seen from inside; closed pieces are not.
    for (name, clear, both) in [("figure", 0, false), ("clothing", 0, true), ("cut_out", 1, true), ("see_through", 2, true)] {
        let some: Vec<&(usize, Mesh, Image, Option<Vec<u32>>)> = own.iter().filter(|o| { let t = &m.toons[m.parts[o.0].toon]; kind(t) == clear && (clear > 0 || t.double_sided == both) }).collect();
        if some.is_empty() {
            continue;
        }
        let mut mesh = Mesh::default();
        let mut starts = Vec::new();
        for o in &some {
            starts.push(mesh.pos.len());
            mesh.append(&o.1);
        }
        for (s, old) in shapes.iter_mut().zip(&m.shapes) {
            let mut all = vec![Vec3::ZERO; mesh.pos.len()];
            let mut any = false;
            for (o, start) in some.iter().zip(&starts) {
                if let Some((_, d)) = old.moves.iter().find(|x| x.0 == o.0) {
                    any = true;
                    for n in 0..o.1.pos.len() {
                        all[start + n] = d[o.3.as_ref().map_or(n, |f| f[n] as usize)];
                    }
                }
            }
            if any {
                s.moves.push((out.parts.len(), all));
            }
        }
        out.toons.push(Toon { name, image: pictures[usize::from(clear > 0)].clone(), shade: [1.0; 3], line, ink: [0.40, 0.33, 0.38], line_mask: Some(wide.clone()), double_sided: both });
        out.shades.push(dark.clone());
        out.parts.push(Part { name, mesh, toon: out.toons.len() - 1 });
    }
    // What was asked for light on all pieces stays; what one piece had of its own does not fit in.
    if !m.lights.is_empty() {
        let first = m.lights.iter().copied().max_by_key(|l| m.lights.iter().filter(|o| *o == l).count()).unwrap_or_default();
        out.lights = vec![first; out.toons.len()];
    }
    out.shapes = shapes;
    out
}
