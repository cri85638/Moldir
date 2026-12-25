//! Fairing: evens the lower face out and gives it twice the net, so that chin, jaw and cheeks run in
//! curves where a head has corners.
//!
//! The rows of the net round the head stay what they are: a point only moves as far as takes the
//! unevenness out of the curves through it, and new points lie on those curves.

use crate::mesh::{ramp, Mesh, Uv};
use sculta_core::math::Vec3;

/// Columns to each side of the middle that take part, up to the widest place of the head.
const SIDE: i64 = 17;

/// The rows of the net between which the work is done, lowest first.
struct Net {
    n: i64,
    rows: Vec<Vec<Vec3>>,
}

impl Net {
    fn at(&self, j: usize, i: i64) -> Vec3 {
        self.rows[j][i.rem_euclid(self.n) as usize]
    }
}

/// Where `b` would lie on the straight line between its neighbours, as far along as it is.
fn between(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (d, e) = ((b - a).len(), (c - b).len());
    a.lerp(c, d / (d + e).max(1e-12))
}

/// Halfway from `b` to `c` on the curve that also goes through `a` and `d`, however unevenly they
/// are spaced. At an end one of these is missing.
fn halfway(a: Option<Vec3>, b: Vec3, c: Vec3, d: Option<Vec3>) -> Vec3 {
    let long = (c - b).len().max(1e-12);
    let along = (c - b) * (1.0 / long);
    let slope = |p: Vec3, q: Vec3, r: Vec3| {
        let (h, k) = ((q - p).len().max(1e-12), (r - q).len().max(1e-12));
        ((q - p) * (k / h) + (r - q) * (h / k)) * (1.0 / (h + k))
    };
    let from = a.map_or(along, |a| slope(a, b, c));
    let to = d.map_or(along, |d| slope(b, c, d));
    (b + c) * 0.5 + (from - to) * (long / 8.0)
}

/// Rounds of evening out; every other step pushes back, so that nothing shrinks.
fn even(net: &mut Net, rounds: usize, rows: std::ops::Range<usize>, across: bool, soft: impl Fn(usize, Vec3) -> f64) {
    let last = net.rows.len() - 1;
    for step in 0..2 * rounds {
        let by = if step % 2 == 0 { 0.50 } else { -0.52 };
        let old = Net { n: net.n, rows: net.rows.clone() };
        for j in rows.clone() {
            for i in -(SIDE - 1)..SIDE {
                let p = old.at(j, i);
                let mut to = between(old.at(j, i - 1), p, old.at(j, i + 1));
                if across && j > 0 && j < last {
                    to = (to + between(old.at(j - 1, i), p, old.at(j + 1, i))) * 0.5;
                }
                let end = ramp(SIDE as f64, SIDE as f64 - 4.0, i.abs() as f64);
                let q = p + (to - p) * (by * end * soft(j, p));
                net.rows[j][i.rem_euclid(net.n) as usize] = if i == 0 { Vec3::new(0.0, q.y, q.z) } else { q };
            }
        }
    }
}

/// Gives every cell of the net between the rows `cells` and up to `side` columns from the middle
/// four in place of one; the first row of the net is row `from` of the mesh. The sides, and the
/// lowest or highest row where `open` says so, keep their edges whole: there the rest of the head
/// goes on.
fn split(m: &mut Mesh, net: &Net, from: usize, cells: std::ops::Range<usize>, side: i64, open: [bool; 2]) {
    let n = net.n as usize;
    let rows = net.rows.len();
    let id = |j: usize, i: i64| ((from + j) * n) as u32 + i.rem_euclid(net.n) as u32;
    let cell = |j: usize, i: i64| [id(j, i), id(j, i + 1), id(j + 1, i + 1), id(j + 1, i)];
    let uv = |m: &Mesh, c: &[u32]| -> Uv { [0, 1].map(|k| c.iter().map(|i| m.uv[*i as usize][k]).sum::<f32>() / c.len() as f32) };
    let old: std::collections::HashSet<[u32; 4]> = cells.clone().flat_map(|j| (-side..side).map(move |i| (j, i))).map(|(j, i)| cell(j, i)).collect();
    m.quads.retain(|q| !old.contains(q));
    // Halfway along the rows, and halfway between them.
    let on = |j: usize, i: i64| halfway(Some(net.at(j, i - 1)), net.at(j, i), net.at(j, i + 1), Some(net.at(j, i + 2)));
    let up = |j: usize, i: i64| halfway((j > 0).then(|| net.at(j - 1, i)), net.at(j, i), net.at(j + 1, i), (j + 2 < rows).then(|| net.at(j + 2, i)));
    let mut along: Vec<Vec<Option<u32>>> = Vec::new();
    for j in cells.start..=cells.end {
        let whole = (j == cells.start && open[0]) || (j == cells.end && open[1]);
        along.push((-side..side).map(|i| (!whole).then(|| { let t = uv(m, &[id(j, i), id(j, i + 1)]); m.vert(on(j, i), t) })).collect());
    }
    for (row, j) in cells.enumerate() {
        let rise: Vec<Option<u32>> = (-side..=side).map(|i| (i.abs() < side).then(|| { let t = uv(m, &[id(j, i), id(j + 1, i)]); m.vert(up(j, i), t) })).collect();
        for (k, i) in (-side..side).enumerate() {
            let c = cell(j, i);
            let t = uv(m, &c);
            let mid = m.vert(halfway(Some(up(j, i - 1)), up(j, i), up(j, i + 1), Some(up(j, i + 2))), t);
            let e = [along[row][k], rise[k + 1], along[row + 1][k], rise[k]];
            if let [Some(a), Some(b), Some(d), Some(f)] = e {
                m.quads.extend([[c[0], a, mid, f], [a, c[1], b, mid], [mid, b, c[2], d], [f, mid, d, c[3]]]);
            } else {
                let ring: Vec<u32> = (0..4).flat_map(|s| [Some(c[s]), e[s]]).flatten().collect();
                (0..ring.len()).for_each(|s| m.tri(ring[s], ring[(s + 1) % ring.len()], mid));
            }
        }
    }
}

/// The chin along the middle line, from the underside to the hollow below the lips, as height and
/// depth of eleven rows of the net: round, with its lowest place well behind its front. The one of a
/// woman is as its owner drew it, small and short; the one of a man is longer, blunt and further
/// forward.
const CHIN: [[[f64; 2]; 11]; 2] = [
    [[0.0300, -0.190], [0.0185, -0.162], [0.0070, -0.139], [0.0002, -0.116], [-0.0022, -0.099], [-0.0018, -0.088], [0.0010, -0.0770], [0.0085, -0.0683], [0.0220, -0.0618], [0.0600, -0.0575], [0.0880, -0.0488]],
    [[0.0360, -0.188], [0.0230, -0.154], [0.0090, -0.121], [-0.0010, -0.092], [-0.0070, -0.072], [-0.0090, -0.059], [-0.0085, -0.0455], [0.0020, -0.0345], [0.0180, -0.0300], [0.0500, -0.0280], [0.0790, -0.0330]],
];
/// The same where the upper jaw is brought forward: the front of the chin lies in one line with the
/// lips.
const FULL: [[[f64; 2]; 11]; 2] = [
    [[0.0300, -0.184], [0.0190, -0.146], [0.0085, -0.108], [0.0010, -0.070], [-0.0022, -0.043], [-0.0022, -0.024], [0.0000, -0.0060], [0.0070, 0.0065], [0.0220, 0.0165], [0.0600, 0.0365], [0.0880, 0.0495]],
    [[0.0420, -0.194], [0.0345, -0.150], [0.0175, -0.106], [0.0005, -0.069], [-0.0110, -0.040], [-0.0165, -0.019], [-0.0170, -0.0015], [-0.0080, 0.0125], [0.0080, 0.0185], [0.0430, 0.0197], [0.0850, 0.0170]],
];
/// How far to the side that form reaches.
const BROAD: [f64; 2] = [0.052, 0.080];

/// The lower half of a face with the underside of its jaw. `n` points go round the head, `top` is
/// the row of the skin below the eyes; the jaw is the first row of the skin and the last of the
/// neck. `chin` is how much of a woman's and of a man's chin it gets, `forward` how far that lies
/// before its usual place. `follow` moves the skin with the lips, by its place on the plain face.
/// Returns how far forward the skin lies at a place seen from the front, round the mouth. `free` says how far a place of the skin may be evened out: 0 where a feature is.
pub fn lower_face(skin: &mut Mesh, neck: &mut Mesh, n: usize, top: usize, chin: [f64; 2], forward: f64, maxilla: f64, free: impl Fn(Vec3) -> f64, follow: impl Fn(f64, f64) -> [f64; 2]) -> impl Fn(f64, f64) -> Option<f64> {
    let rows = |m: &Mesh, a: usize, b: usize| -> Vec<Vec<Vec3>> { (a..=b).map(|j| m.pos[j * n..(j + 1) * n].to_vec()).collect() };
    let last = neck.pos.len() / n - 1;
    // The skin of the plain face tells what a place is, wherever it went.
    let plain: Vec<Vec3> = skin.uv.iter().map(|u| Vec3::new(f64::from(u[0]) - 0.5, f64::from(u[1]), 0.0)).collect();
    // Two rows more tell the curves how the head goes on.
    let mut face = Net { n: n as i64, rows: rows(skin, 0, top + 6) };
    // First the edge of the jaw, a curve by itself.
    even(&mut face, 14, 0..1, false, |_, _| 1.0);
    // The jaw of a man with a long face turns up to the ear in a corner.
    let corner = maxilla * chin[1];
    let turned: Vec<Vec3> = face.rows[0].iter().map(|p| {
        let k = corner * (-((p.z + 0.284) / 0.038).powi(2)).exp();
        Vec3::new(0.003 * k * p.x.signum(), -0.0095 * k, -0.006 * k)
    }).collect();
    face.rows[0].iter_mut().zip(&turned).for_each(|(p, by)| *p += *by);
    let far: Vec<Vec<f64>> = (0..=top).map(|j| (0..n).map(|i| free(plain[j * n + i])).collect()).collect();
    for _ in 0..8 {
        let old = face.rows.clone();
        // Each point has its own share, which goes with the point and not with its place.
        even(&mut face, 1, 1..top, true, |_, _| 1.0);
        for (j, row) in face.rows.iter_mut().enumerate().take(top).skip(1) {
            for (i, p) in row.iter_mut().enumerate() {
                *p = old[j][i].lerp(*p, far[j][i]);
            }
        }
    }
    // The underside hangs on that edge and leaves the neck alone.
    const LOW: usize = 3;
    let mut under = Net { n: n as i64, rows: rows(neck, LOW, last) };
    let edge = under.rows.len() - 1;
    under.rows[edge] = face.rows[0].clone();
    // The skin below goes along with the corner, or a strip would show between two lines.
    for (k, share) in [(1, 0.95), (2, 0.75), (3, 0.40)] {
        under.rows[edge - k].iter_mut().zip(&turned).for_each(|(p, by)| *p += *by * share);
    }
    even(&mut under, 10, 1..edge, true, |j, _| if j == 1 { 0.5 } else { 1.0 });
    // The chin itself: the middle goes where it is drawn, its neighbours along with it.
    let first = edge - 6;
    // Brought forward, the underside grows longer from the neck on.
    let ahead = |z: f64, k: usize| z + forward * ramp(-0.215, -0.085, z) * [1.0, 0.98, 0.78][k.saturating_sub(8)];
    let drawn = |k: usize| { let of = |c: usize, by: &dyn Fn(f64) -> f64| chin[0] * by(CHIN[0][k][c]) + chin[1] * by(CHIN[1][k][c]); [of(0, &|y| y), of(1, &|z| ahead(z, k))].into_iter().enumerate().map(|(c, set)| set + (chin[0] * FULL[0][k][c] + chin[1] * FULL[1][k][c] - set) * maxilla).collect::<Vec<_>>() };
    let part = chin[0] + chin[1];
    if part > 0.0 {
        let wide = (chin[0] * BROAD[0] + chin[1] * BROAD[1]) / part;
        for k in 0..CHIN[0].len() {
            let row = if first + k <= edge { &mut under.rows[first + k] } else { &mut face.rows[first + k - edge] };
            let to = drawn(k);
            let by = Vec3::new(0.0, to[0] - part * row[0].y, to[1] - part * row[0].z);
            // Below, only the very middle of a broad one hangs lower than the edge.
            let wide = if first + k < edge { wide * (1.0 - 0.36 * chin[1] / part) } else { wide };
            // Only in front: the middle of the row behind is the nape.
            for (_, p) in row.iter_mut().enumerate().filter(|(i, _)| { let i = *i as i64; i.min(n as i64 - i) < SIDE }) {
                *p += by * (-(p.x / wide).powi(2)).exp();
            }
        }
        face.rows[0] = under.rows[edge].clone();
    }
    // Round the mouth the skin follows the lips, with its form: each place goes as far as the even
    // run of its column says.
    let still = face.rows.clone();
    let run = |i: usize, y: f64| {
        let at = |y: f64| {
            let k = (0..top).find(|j| plain[(j + 1) * n + i].y >= y).unwrap_or(top - 1);
            let (a, b) = (plain[k * n + i].y, plain[(k + 1) * n + i].y);
            still[k][i].lerp(still[k + 1][i], ((y - a) / (b - a).max(1e-9)).clamp(0.0, 1.0))
        };
        (at(y - 0.020) + at(y) + at(y + 0.020)) * (1.0 / 3.0)
    };
    for j in 1..top {
        for i in (0..n).filter(|i| { let i = *i as i64; i.min(n as i64 - i) < 12 }) {
            let p = plain[j * n + i];
            let [x, y] = follow(p.x, p.y);
            if x != 0.0 || y != 0.0 {
                let by = run(i, p.y + y) - run(i, p.y);
                let q = &mut face.rows[j][i];
                *q = Vec3::new(if i == 0 { 0.0 } else { q.x + by.x + x }, q.y + by.y, q.z + by.z);
            }
        }
    }
    for (m, net, from) in [(&mut *skin, &face, 0), (&mut *neck, &under, LOW)] {
        for (j, row) in net.rows.iter().enumerate() {
            m.pos[(from + j) * n..(from + j + 1) * n].copy_from_slice(row);
        }
    }
    split(skin, &face, 0, 0..top, SIDE, [false, true]);
    // Between the eyes only the bridge of the nose.
    split(skin, &face, 0, top..top + 5, 3, [true, true]);
    split(neck, &under, LOW, 0..edge, SIDE, [true, false]);
    // The front of the skin round the mouth, seen from the front.
    let near: Vec<[Vec3; 3]> = skin.triangles().map(|t| t.map(|i| skin.pos[i as usize])).filter(|t| t.iter().all(|p| p.x.abs() < 0.125 && (-0.01..0.24).contains(&p.y) && p.z > -0.12)).collect();
    move |x, y| {
        near.iter().filter_map(|[a, b, c]| {
            if x < a.x.min(b.x).min(c.x) || x > a.x.max(b.x).max(c.x) || y < a.y.min(b.y).min(c.y) || y > a.y.max(b.y).max(c.y) {
                return None;
            }
            let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
            let w = |p: &Vec3, q: &Vec3| ((q.x - p.x) * (y - p.y) - (x - p.x) * (q.y - p.y)) / area;
            let k = [w(b, c), w(c, a), w(a, b)];
            (area.abs() > 1e-12 && k.iter().all(|k| *k >= -1e-6)).then(|| k[0] * a.z + k[1] * b.z + k[2] * c.z)
        }).reduce(f64::max)
    }
}

/// Evens out a surface that goes over from one mesh into another: points in the same place move as
/// one. `free` says for a point of either mesh how far it may go.
pub fn across(a: &mut Mesh, b: &mut Mesh, rounds: usize, free: [&dyn Fn(usize) -> f64; 2]) {
    let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 2e5).round() as i64);
    let mut ids: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let (mut pos, mut soft): (Vec<Vec3>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut of: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for (k, m) in [&*a, &*b].into_iter().enumerate() {
        for (i, p) in m.pos.iter().enumerate() {
            let id = *ids.entry(key(*p)).or_insert_with(|| { pos.push(*p); soft.push(f64::MAX); pos.len() - 1 });
            soft[id] = soft[id].min(free[k](i));
            of[k].push(id);
        }
    }
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); pos.len()];
    for (k, m) in [&*a, &*b].into_iter().enumerate() {
        for q in &m.quads {
            for e in 0..4 {
                let (i, j) = (of[k][q[e] as usize], of[k][q[(e + 1) % 4] as usize]);
                if i != j && (soft[i] > 0.0 || soft[j] > 0.0) {
                    if !near[i].contains(&j) { near[i].push(j); }
                    if !near[j].contains(&i) { near[j].push(i); }
                }
            }
        }
    }
    for step in 0..2 * rounds {
        let by = if step % 2 == 0 { 0.50 } else { -0.52 };
        let old = pos.clone();
        for i in (0..pos.len()).filter(|i| soft[*i] > 0.0 && !near[*i].is_empty()) {
            // Near points count for more than far ones.
            let (sum, all) = near[i].iter().fold((Vec3::ZERO, 0.0), |(s, n), j| { let w = 1.0 / (old[*j] - old[i]).len().max(1e-6); (s + old[*j] * w, n + w) });
            pos[i] = old[i] + (sum * (1.0 / all) - old[i]) * (by * soft[i]);
        }
    }
    for (k, m) in [a, b].into_iter().enumerate() {
        for (p, id) in m.pos.iter_mut().zip(&of[k]).filter(|(_, id)| soft[**id] > 0.0) {
            *p = pos[*id];
        }
    }
}

/// Rounds a small closed piece off: every triangle becomes four, and all points move to a smooth
/// surface around the old one (after Loop). An open edge stays where it is. Then all of it grows by
/// `swell` from its middle, for what rounding takes away.
pub fn rounded(m: &mut Mesh, swell: f64) {
    let key = |p: Vec3| [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64);
    let mut ids: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let mut at: Vec<Vec3> = Vec::new();
    let of: Vec<usize> = m.pos.iter().map(|p| *ids.entry(key(*p)).or_insert_with(|| { at.push(*p); at.len() - 1 })).collect();
    let tris: Vec<[u32; 3]> = m.quads.iter().map(|q| [q[0], q[1], q[2]]).collect();
    let name = |a: usize, b: usize| (a.min(b), a.max(b));
    // Edges with the corners that lie across them, in a fixed order.
    let mut edges: std::collections::BTreeMap<(usize, usize), Vec<usize>> = std::collections::BTreeMap::new();
    for t in &tris {
        let c = t.map(|i| of[i as usize]);
        (0..3).for_each(|k| edges.entry(name(c[k], c[(k + 1) % 3])).or_default().push(c[(k + 2) % 3]));
    }
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); at.len()];
    let mut open = vec![false; at.len()];
    for ((a, b), across) in &edges {
        near[*a].push(*b);
        near[*b].push(*a);
        if across.len() != 2 {
            (open[*a], open[*b]) = (true, true);
        }
    }
    let half: std::collections::BTreeMap<(usize, usize), Vec3> = edges.iter().map(|(e, across)| {
        let mid = (at[e.0] + at[e.1]) * 0.5;
        (*e, if let [c, d] = across[..] { mid * 0.75 + (at[c] + at[d]) * 0.125 } else { mid })
    }).collect();
    let moved: Vec<Vec3> = at.iter().enumerate().map(|(i, p)| {
        if open[i] || near[i].is_empty() {
            return *p;
        }
        let n = near[i].len() as f64;
        let k = 0.625 - (0.375 + 0.25 * (2.0 * std::f64::consts::PI / n).cos()).powi(2);
        *p * (1.0 - k) + near[i].iter().fold(Vec3::ZERO, |s, j| s + at[*j]) * (k / n)
    }).collect();
    let mid = moved.iter().fold(Vec3::ZERO, |s, p| s + *p) * (1.0 / moved.len().max(1) as f64);
    let grow = |p: Vec3, fixed: bool| if fixed { p } else { mid + (p - mid) * swell };
    for (p, i) in m.pos.iter_mut().zip(&of) {
        *p = grow(moved[*i], open[*i]);
    }
    m.quads.clear();
    // Points halfway belong to the picture their two ends belong to.
    let mut made: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
    for t in tris {
        let h = [0, 1, 2].map(|k| {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *made.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let e = name(of[a as usize], of[b as usize]);
                let uv: Uv = [0, 1].map(|c| 0.5 * (m.uv[a as usize][c] + m.uv[b as usize][c]));
                let p = grow(half[&e], edges[&e].len() != 2);
                m.vert(p, uv)
            })
        });
        m.tri(t[0], h[0], h[2]);
        m.tri(h[0], t[1], h[1]);
        m.tri(h[2], h[1], t[2]);
        m.tri(h[0], h[1], h[2]);
    }
}
