//! Adaptive surface nets: one watertight mesh from a [`Field`], fine only where the clay is thin.
//!
//! The surface is covered by an octree whose touching cells differ by at most one level. Every
//! cell the surface crosses gets one vertex and every crossed edge joins the vertices around it,
//! so the result is the dual of the octree and has no cracks or T-junctions. Three rules keep it
//! a clean 2-manifold:
//!
//! 1. A corner of a small cell that lies on the edge or face of a bigger one takes its value from
//!    the bigger cell's corners, so both sides agree on where the surface crosses.
//! 2. A cell whose inside and outside corners do not each form one connected group is filled in
//!    until they do (the same test `smooth_boolean` uses).
//! 3. Space the search skipped is added back if a crossed edge turns out to touch it.

use super::field::{Clay, Field};
use crate::fasthash::{map_with_capacity, set_with_capacity, FastMap, FastSet};
use crate::invariants::MeshInvariants;
use crate::math::{Aabb, Vec3};
use crate::mesh::{Material, PolyMesh, Tag};
use crate::sdf_blend::MANIFOLD_MASK;
use smallvec::{smallvec, SmallVec};
use std::rc::Rc;

/// Levels above the coarsest leaf used to skip empty space.
const SKIP: u32 = 3;
/// Finest level a leaf can reach (`SKIP` is the coarsest).
const FINEST: u32 = SKIP + 5;
/// Cells along the longest side of the figure at `detail = 1`, before any refinement.
const BASE_CELLS: f64 = 130.0;
/// Cell size as a share of the local thickness (radius) of the clay.
const CELL_SHARE: f64 = 0.34;
/// Sweeps allowed for filling ambiguous cells and for adding skipped space back.
const MAX_ROUNDS: usize = 48;
const NOT_CLOSED: &str = "sculpt: the surface could not be closed; change detail slightly";

/// Settings of [`sculpt`].
#[derive(Debug, Clone, Copy)]
pub struct SculptOptions {
    /// `1` is the normal resolution, `2` halves every cell, `0.5` doubles it.
    pub detail: f64,
    /// Default softness of joints, as a distance.
    pub blend: f64,
    pub color: [f32; 3],
    /// Detail is lowered until the mesh has at most this many faces.
    pub max_faces: usize,
    pub op_id: u32,
}

/// A finished figure.
pub struct Sculpted {
    pub mesh: PolyMesh,
    /// Smallest and largest cell the surface was sampled with.
    pub cells: (f64, f64),
    /// The detail used, below the requested one when `max_faces` was in the way.
    pub detail: f64,
    /// Bounds of every separate closed piece, largest first; a finished figure has one.
    pub islands: Vec<Aabb>,
}

/// Fuse `clay` into one closed mesh with a colour on every corner and the pieces' tags on faces.
///
/// # Errors
/// Fails on unusable settings, when nothing adds volume, or when the pieces cancel out.
pub fn sculpt(clay: &[Clay], opts: &SculptOptions) -> Result<Sculpted, String> {
    if !opts.detail.is_finite() || !(0.1..=8.0).contains(&opts.detail) {
        return Err(format!("sculpt: detail must be between 0.1 and 8 (got {})", opts.detail));
    }
    let field = Field::new(clay, opts.blend, opts.color)?;
    let mut detail = opts.detail;
    for _ in 0..24 {
        // A budget overrun is noticed from the leaf count, before the expensive steps.
        match Octree::build(&field, detail, opts.max_faces) {
            Ok(tree) => {
                let mesh = tree.extract(&field, opts.op_id)?;
                if mesh.faces.len() <= opts.max_faces {
                    let inv = MeshInvariants::compute(&mesh);
                    if !inv.watertight || inv.non_manifold_edges + inv.non_manifold_verts > 0 {
                        return Err(NOT_CLOSED.into());
                    }
                    let islands = if inv.components > 1 { islands(&mesh) } else { vec![mesh.aabb()] };
                    return Ok(Sculpted { cells: tree.cell_range(), mesh, detail, islands });
                }
            }
            Err(TooMany) => {}
        }
        detail *= 0.8;
    }
    Err(format!("sculpt: the figure does not fit in {} faces", opts.max_faces))
}

struct TooMany;

/// Integer position in units of the finest cell.
type Pos = [i32; 3];

fn key(p: Pos) -> u64 {
    debug_assert!(p.iter().all(|c| (0..1 << 20).contains(c)));
    (p[0] as u64) << 40 | (p[1] as u64) << 20 | p[2] as u64
}

fn unkey(k: u64) -> Pos {
    const M: u64 = (1 << 20) - 1;
    [(k >> 40 & M) as i32, (k >> 20 & M) as i32, (k & M) as i32]
}

struct Leaf {
    at: Pos,
    level: u32,
    active: Rc<[u32]>,
    /// Too far from the surface to be crossed by it, so its corners are not worth measuring.
    quiet: bool,
}

struct Node {
    v: f64,
    /// Corners of the bigger neighbour this value is averaged from (empty for a free node).
    from: SmallVec<[u64; 4]>,
}

struct Octree {
    origin: Vec3,
    /// Side of the finest cell.
    unit: f64,
    leaves: Vec<Leaf>,
    /// Leaf by corner position, one map per level.
    index: Vec<FastMap<u64, u32>>,
    nodes: FastMap<u64, Node>,
    all: Rc<[u32]>,
}

const fn side(level: u32) -> i32 {
    1 << (FINEST - level)
}

fn corner(at: Pos, s: i32, bit: usize) -> Pos {
    [at[0] + s * (bit & 1) as i32, at[1] + s * (bit >> 1 & 1) as i32, at[2] + s * (bit >> 2 & 1) as i32]
}

impl Octree {
    fn build(field: &Field, detail: f64, max_faces: usize) -> Result<Self, TooMany> {
        let bb = field.bounds();
        let size = bb.size();
        let longest = size.x.max(size.y).max(size.z);
        // Coarsest leaf, finest cell, and the block that skips empty space.
        let coarse = longest / (BASE_CELLS * detail);
        let unit = coarse / f64::from(side(SKIP));
        let block = coarse * f64::from(1 << SKIP);
        let lo = |v: f64| (v / block - 0.51).floor() as i64;
        let hi = |v: f64| (v / block + 0.51).ceil() as i64;
        // Whole blocks from the world origin keep the mirror plane on a cell boundary.
        let first = [lo(bb.min.x), lo(bb.min.y), lo(bb.min.z)];
        let count = [
            hi(bb.max.x) - first[0],
            hi(bb.max.y) - first[1],
            hi(bb.max.z) - first[2],
        ];
        let origin = Vec3::new(first[0] as f64, first[1] as f64, first[2] as f64) * block;
        let mut tree = Self {
            origin,
            unit,
            leaves: Vec::new(),
            index: (0..=FINEST).map(|_| map_with_capacity(0)).collect(),
            nodes: map_with_capacity(0),
            all: field.all().into(),
        };
        let edge = longest / (BASE_CELLS * 4.0 * detail);
        let all = Rc::clone(&tree.all);
        for x in 0..count[0] {
            for y in 0..count[1] {
                for z in 0..count[2] {
                    let at = [x, y, z].map(|c| c as i32 * side(0));
                    tree.grow(field, at, 0, &all, CELL_SHARE / detail, edge);
                }
            }
        }
        // Surface cells are about half of the leaves; this only stops hopeless requests early.
        if tree.leaves.len() > max_faces.saturating_mul(6) {
            return Err(TooMany);
        }
        tree.balance();
        tree.fill_nodes(field);
        for _ in 0..MAX_ROUNDS {
            tree.repair();
            if !tree.add_missing() {
                break;
            }
            tree.balance();
            tree.fill_nodes(field);
        }
        Ok(tree)
    }

    fn world(&self, p: Pos) -> Vec3 {
        self.origin + Vec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])) * self.unit
    }

    fn insert(&mut self, leaf: Leaf) {
        self.index[leaf.level as usize].insert(key(leaf.at), self.leaves.len() as u32);
        self.leaves.push(leaf);
    }

    fn grow(&mut self, field: &Field, at: Pos, level: u32, from: &Rc<[u32]>, share: f64, edge: f64) {
        let s = side(level);
        let half = f64::from(s) * self.unit * 0.5;
        let c = self.world(at) + Vec3::splat(half);
        let radius = half * 3f64.sqrt();
        let mut kept = Vec::new();
        let (f, need) = field.survey(c, radius, from, share, edge, &mut kept);
        let far = f.abs() > radius * 2.0;
        if level < SKIP && far {
            return;
        }
        let active: Rc<[u32]> = if kept.len() == from.len() { Rc::clone(from) } else { kept.into() };
        let split = level < SKIP
            || level < FINEST && !far && need < 2.0 * half * 0.75;
        if split {
            for bit in 0..8 {
                self.grow(field, corner(at, s / 2, bit), level + 1, &active, share, edge);
            }
        } else {
            self.insert(Leaf { at, level, active, quiet: far });
        }
    }

    /// The leaf containing the unit cell at `p`.
    fn leaf_at(&self, p: Pos) -> Option<u32> {
        if p.iter().any(|&c| c < 0) {
            return None;
        }
        (SKIP..=FINEST).find_map(|level| {
            let m = !(side(level) - 1);
            self.index[level as usize].get(&key(p.map(|c| c & m))).copied()
        })
    }

    /// Split leaves until cells that touch, even at a corner, are at most one level apart.
    fn balance(&mut self) {
        let mut work: Vec<u32> = (0..self.leaves.len() as u32).collect();
        let mut dead = vec![false; self.leaves.len()];
        while let Some(i) = work.pop() {
            if dead[i as usize] {
                continue;
            }
            let (at, level) = (self.leaves[i as usize].at, self.leaves[i as usize].level);
            let s = side(level);
            for n in 0..27 {
                if n == 13 {
                    continue;
                }
                let p = [at[0] + s * (n % 3 - 1), at[1] + s * (n / 3 % 3 - 1), at[2] + s * (n / 9 - 1)];
                while let Some(j) = self.leaf_at(p) {
                    let big = &self.leaves[j as usize];
                    if big.level + 1 >= level {
                        break;
                    }
                    let (b_at, b_level, active, quiet) = (big.at, big.level, Rc::clone(&big.active), big.quiet);
                    self.index[b_level as usize].remove(&key(b_at));
                    dead[j as usize] = true;
                    for bit in 0..8 {
                        work.push(self.leaves.len() as u32);
                        dead.push(false);
                        let at = corner(b_at, side(b_level + 1), bit);
                        self.insert(Leaf { at, level: b_level + 1, active: Rc::clone(&active), quiet });
                    }
                }
            }
        }
        let mut alive = dead.iter().map(|d| !d);
        self.leaves.retain(|_| alive.next().unwrap_or(true));
        // Big cells first, so a hanging node always finds its corners already filled in.
        self.leaves.sort_by_key(|l| (l.level, key(l.at)));
        for m in &mut self.index {
            m.clear();
        }
        for (i, l) in self.leaves.iter().enumerate() {
            self.index[l.level as usize].insert(key(l.at), i as u32);
        }
    }

    fn fill_nodes(&mut self, field: &Field) {
        let mut nodes: FastMap<u64, Node> = map_with_capacity(self.leaves.len());
        for leaf in self.leaves.iter().filter(|l| !l.quiet) {
            for bit in 0..8 {
                self.fill_node(field, &mut nodes, corner(leaf.at, side(leaf.level), bit), leaf);
            }
        }
        self.nodes = nodes;
    }

    fn fill_node(&self, field: &Field, nodes: &mut FastMap<u64, Node>, p: Pos, leaf: &Leaf) {
        if nodes.contains_key(&key(p)) {
            return;
        }
        let from = self.hanging_from(p, leaf.level);
        for q in &from {
            // Usually there already; a far-away bigger cell leaves its corners to be filled here.
            let (at, up) = (unkey(*q), Leaf { level: leaf.level - 1, active: Rc::clone(&leaf.active), ..*leaf });
            self.fill_node(field, nodes, at, &up);
        }
        let v = if from.is_empty() { field.eval(self.world(p), &leaf.active) } else { mean(nodes, &from) };
        nodes.insert(key(p), Node { v, from });
    }

    /// Corners of a bigger leaf that decide the value at `p`, if `p` lies on its edge or face.
    fn hanging_from(&self, p: Pos, level: u32) -> SmallVec<[u64; 4]> {
        let big = side(level) * 2;
        let odd = p.map(|c| c & (big - 1) != 0);
        if level == SKIP || odd == [false; 3] {
            return SmallVec::new();
        }
        let touches_bigger = (0..8).any(|bit| {
            let q = corner([p[0] - 1, p[1] - 1, p[2] - 1], 1, bit);
            self.leaf_at(q).is_some_and(|j| self.leaves[j as usize].level < level)
        });
        if !touches_bigger {
            return SmallVec::new();
        }
        let mut out: SmallVec<[Pos; 4]> = smallvec![p];
        for axis in 0..3 {
            if odd[axis] {
                out = out
                    .iter()
                    .flat_map(|q| {
                        let (mut a, mut b) = (*q, *q);
                        a[axis] -= big / 2;
                        b[axis] += big / 2;
                        [a, b]
                    })
                    .collect();
            }
        }
        out.iter().map(|q| key(*q)).collect()
    }

    fn mask(&self, leaf: &Leaf) -> u8 {
        if leaf.quiet {
            return 0;
        }
        let s = side(leaf.level);
        (0..8).fold(0, |m, bit| m | u8::from(self.nodes[&key(corner(leaf.at, s, bit))].v < 0.0) << bit)
    }

    /// Fill ambiguous cells until each has one connected inside and one connected outside.
    fn repair(&mut self) {
        for _ in 0..MAX_ROUNDS {
            let mut fill: Vec<u64> = Vec::new();
            for leaf in &self.leaves {
                let mask = self.mask(leaf);
                if MANIFOLD_MASK[mask as usize] {
                    continue;
                }
                let s = side(leaf.level);
                // Fewest corners to add; ties go to the ones closest to being inside already.
                let cost = |sub: u8| {
                    (0..8)
                        .filter(|b| sub >> b & 1 == 1)
                        .map(|b| self.nodes[&key(corner(leaf.at, s, b))].v)
                        .sum::<f64>()
                };
                let open = !mask;
                let best = (1..=255u8)
                    .filter(|sub| sub & !open == 0 && MANIFOLD_MASK[(mask | sub) as usize])
                    .min_by(|a, b| a.count_ones().cmp(&b.count_ones()).then(cost(*a).total_cmp(&cost(*b))));
                if let Some(sub) = best {
                    fill.extend((0..8).filter(|b| sub >> b & 1 == 1).map(|b| key(corner(leaf.at, s, b))));
                }
            }
            if fill.is_empty() {
                return;
            }
            let tiny = -self.unit * 1e-3;
            while let Some(k) = fill.pop() {
                let node = self.nodes.get_mut(&k).filter(|n| n.v >= 0.0);
                if let Some(n) = node {
                    if n.from.is_empty() {
                        n.v = tiny;
                    } else {
                        fill.extend(n.from.iter().copied());
                    }
                }
            }
            // Hanging nodes follow their corners, big cells first.
            for i in 0..self.leaves.len() {
                let (at, s) = (self.leaves[i].at, side(self.leaves[i].level));
                if self.leaves[i].quiet {
                    continue;
                }
                for bit in 0..8 {
                    let k = key(corner(at, s, bit));
                    if !self.nodes[&k].from.is_empty() {
                        let v = mean(&self.nodes, &self.nodes[&k].from);
                        if let Some(n) = self.nodes.get_mut(&k) {
                            n.v = v;
                        }
                    }
                }
            }
        }
    }

    /// Add back skipped cells and wake quiet ones that a crossed edge touches. Returns whether
    /// there were any.
    fn add_missing(&mut self) -> bool {
        let mut missing: FastSet<u64> = set_with_capacity(0);
        let mut found: Vec<Pos> = Vec::new();
        let mut woken: Vec<u32> = Vec::new();
        let block = !(side(SKIP) - 1);
        for leaf in &self.leaves {
            let mask = self.mask(leaf);
            if mask == 0 || mask == 255 {
                continue;
            }
            let s = side(leaf.level);
            for axis in 0..3 {
                for q in 0..4 {
                    let (start, around) = edge(leaf.at, s, axis, q);
                    if !self.crosses(start, axis, s) {
                        continue;
                    }
                    for p in around.into_iter().filter(|p| p.iter().all(|&c| c >= 0)) {
                        match self.leaf_at(p) {
                            Some(j) if self.leaves[j as usize].quiet => woken.push(j),
                            Some(_) => {}
                            None => {
                                let at = p.map(|c| c & block);
                                if missing.insert(key(at)) {
                                    found.push(at);
                                }
                            }
                        }
                    }
                }
            }
        }
        for j in &woken {
            self.leaves[*j as usize].quiet = false;
        }
        for at in &found {
            let active = Rc::clone(&self.all);
            self.insert(Leaf { at: *at, level: SKIP, active, quiet: false });
        }
        !found.is_empty() || !woken.is_empty()
    }

    fn crosses(&self, start: Pos, axis: usize, s: i32) -> bool {
        let mut end = start;
        end[axis] += s;
        (self.nodes[&key(start)].v < 0.0) != (self.nodes[&key(end)].v < 0.0)
    }

    fn cell_range(&self) -> (f64, f64) {
        self.leaves
            .iter()
            .filter(|l| !matches!(self.mask(l), 0 | 255))
            .map(|l| f64::from(side(l.level)) * self.unit)
            .fold((f64::INFINITY, 0.0), |(a, b), c| (a.min(c), b.max(c)))
    }

    fn extract(&self, field: &Field, op_id: u32) -> Result<PolyMesh, String> {
        let mut mesh = PolyMesh::new();
        let mut vert_of = vec![u32::MAX; self.leaves.len()];
        let mut finish = Vec::new();
        for (i, leaf) in self.leaves.iter().enumerate() {
            let mask = self.mask(leaf);
            if mask == 0 || mask == 255 {
                continue;
            }
            let p = self.place_vertex(field, leaf, mask);
            vert_of[i] = mesh.add_vert(p) as u32;
            finish.push(field.finish(p, &leaf.active));
        }
        let tags: Vec<Tag> = field.tags().iter().map(|t| Tag::from(t.as_str())).collect();
        for leaf in &self.leaves {
            let mask = self.mask(leaf);
            if mask == 0 || mask == 255 {
                continue;
            }
            let s = side(leaf.level);
            for axis in 0..3 {
                for q in 0..4 {
                    let (start, around) = edge(leaf.at, s, axis, q);
                    if !self.crosses(start, axis, s) {
                        continue;
                    }
                    let mut ring: SmallVec<[usize; 4]> = SmallVec::new();
                    let mut owner = None;
                    let mut smallest = true;
                    for (slot, p) in around.into_iter().enumerate() {
                        let Some(j) = self.leaf_at(p) else {
                            return Err(NOT_CLOSED.into());
                        };
                        let level = self.leaves[j as usize].level;
                        // A finer neighbour owns the two halves of this edge.
                        smallest &= level <= leaf.level;
                        if level == leaf.level && owner.is_none() {
                            owner = Some(slot);
                        }
                        let v = vert_of[j as usize] as usize;
                        if ring.last() != Some(&v) && ring.first() != Some(&v) {
                            ring.push(v);
                        }
                    }
                    if !smallest || owner != Some(q) {
                        continue;
                    }
                    if self.nodes[&key(start)].v >= 0.0 {
                        ring.reverse();
                    }
                    if ring.iter().any(|&v| v == u32::MAX as usize) || ring.len() < 3 {
                        return Err(NOT_CLOSED.into());
                    }
                    let tag = majority(ring.iter().map(|&v| finish[v].tag));
                    let colors = ring
                        .iter()
                        .map(|&v| {
                            let c = finish[v].color;
                            [c[0], c[1], c[2], 1.0]
                        })
                        .collect();
                    let fi = mesh.add_face_with_tags(ring, op_id, None, std::slice::from_ref(&tags[tag as usize]));
                    mesh.faces[fi].colors = colors;
                }
            }
        }
        if mesh.faces.is_empty() {
            return Err("sculpt: nothing is left (the carving removes every volume)".into());
        }
        mesh.materials.push(Material {
            name: "clay".into(),
            color: [1.0; 4],
            metallic: 0.0,
            roughness: 0.75,
            ..Material::default()
        });
        // Skin has no hard edges; keep only real creases such as hems and mouth corners.
        mesh.smooth_angle_deg = Some(80.0);
        Ok(mesh)
    }

    /// Mean of the edge crossings, then two Newton steps onto the surface, kept in the cell.
    fn place_vertex(&self, field: &Field, leaf: &Leaf, mask: u8) -> Vec3 {
        let s = side(leaf.level);
        let h = f64::from(s) * self.unit;
        let (mut sum, mut n) = (Vec3::ZERO, 0.0);
        for a in 0..8usize {
            for axis in 0..3 {
                let b = a | 1 << axis;
                if b == a || (mask >> a & 1) == (mask >> b & 1) {
                    continue;
                }
                let (pa, pb) = (corner(leaf.at, s, a), corner(leaf.at, s, b));
                let (fa, fb) = (self.nodes[&key(pa)].v, self.nodes[&key(pb)].v);
                let t = (fa / (fa - fb)).clamp(0.05, 0.95);
                sum += self.world(pa).lerp(self.world(pb), t);
                n += 1.0;
            }
        }
        let lo = self.world(leaf.at) + Vec3::splat(h * 0.02);
        let hi = lo + Vec3::splat(h * 0.96);
        let mut p = sum / n;
        let e = h * 0.05;
        for _ in 0..2 {
            let f = field.eval(p, &leaf.active);
            if f.abs() < h * 1e-4 {
                break;
            }
            let slope = |d: Vec3| (field.eval(p + d * e, &leaf.active) - f) / e;
            // Stepping away from the mirror plane on both sides keeps the halves identical.
            let away = 1f64.copysign(p.x);
            let g = Vec3::new(away * slope(Vec3::X * away), slope(Vec3::Y), slope(Vec3::Z));
            let g2 = g.len_sq();
            if g2 < 1e-12 {
                break;
            }
            let step = g * (f / g2);
            let len = step.len();
            let step = if len > h * 0.45 { step * (h * 0.45 / len) } else { step };
            p = (p - step).max(lo).min(hi);
        }
        p
    }
}

fn mean(nodes: &FastMap<u64, Node>, from: &[u64]) -> f64 {
    from.iter().map(|k| nodes[k].v).sum::<f64>() / from.len() as f64
}

/// Edge `q` of a cell along `axis`: its first corner, and a unit cell in each of the four
/// quadrants around it, counter-clockwise seen from the end of the axis. Slot `q` is the cell
/// the edge was asked from.
fn edge(at: Pos, s: i32, axis: usize, q: usize) -> (Pos, [Pos; 4]) {
    const TURN: [(i32, i32); 4] = [(-1, -1), (0, -1), (0, 0), (-1, 0)];
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut start = at;
    // In slot (0, 0) the cell lies past the edge on both sides, so the edge is its first one.
    start[u] -= s * TURN[q].0;
    start[v] -= s * TURN[q].1;
    let around = TURN.map(|(du, dv)| {
        let mut p = start;
        p[u] += du;
        p[v] += dv;
        p
    });
    (start, around)
}

fn majority(tags: impl Iterator<Item = u16>) -> u16 {
    let mut seen: SmallVec<[(u16, u8); 4]> = SmallVec::new();
    for t in tags {
        match seen.iter_mut().find(|s| s.0 == t) {
            Some(s) => s.1 += 1,
            None => seen.push((t, 1)),
        }
    }
    seen.iter().rev().max_by_key(|s| s.1).map_or(0, |s| s.0)
}

fn islands(mesh: &PolyMesh) -> Vec<Aabb> {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut parent: Vec<usize> = (0..mesh.verts.len()).collect();
    for f in &mesh.faces {
        for &v in &f.verts[1..] {
            let (a, b) = (root(&mut parent, f.verts[0]), root(&mut parent, v));
            parent[a] = b;
        }
    }
    let mut slot = vec![usize::MAX; parent.len()];
    let mut out: Vec<Aabb> = Vec::new();
    for (v, p) in mesh.verts.iter().enumerate() {
        let r = root(&mut parent, v);
        if slot[r] == usize::MAX {
            slot[r] = out.len();
            out.push(Aabb::empty());
        }
        out[slot[r]].include(*p);
    }
    out.sort_by(|a, b| b.size().len().total_cmp(&a.size().len()));
    out
}
