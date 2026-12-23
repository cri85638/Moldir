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

use super::field::{Clay, Field, Finish};
use crate::fasthash::{map_with_capacity, set_with_capacity, FastMap, FastSet};
use crate::invariants::MeshInvariants;
use crate::math::{Aabb, Vec3};
use crate::mesh::{Material, PolyMesh, Tag};
use crate::sdf_blend::MANIFOLD_MASK;
use smallvec::{smallvec, SmallVec};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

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
    /// Volumes too small for the finest cells of a figure this size; they may be missing.
    pub lost: usize,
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
    if detail > 1.0 {
        detail = affordable(&field, detail, opts.max_faces);
    }
    let mut open_left = 4;
    for _ in 0..24 {
        // How much to lower the detail when there are too many cells even to try.
        let mut shrink = 0.6;
        if let Some(tree) = Octree::build(&field, detail, opts.max_faces) {
            match tree.extract(&field, opts.op_id)? {
                Some(mesh) if mesh.faces.len() <= opts.max_faces => {
                    let mut islands: Vec<Aabb> = shells(&mesh).1.into_iter().map(|s| s.bounds).collect();
                    islands.sort_by(|a, b| b.size().len().total_cmp(&a.size().len()));
                    let lost = field.smaller_than(2.4 * tree.unit);
                    return Ok(Sculpted { cells: tree.cell_range(), mesh, detail, lost, islands });
                }
                // Faces go with the square of the detail.
                Some(mesh) => shrink = (opts.max_faces as f64 / mesh.faces.len() as f64).sqrt() * 0.96,
                // Not expected, but an open mesh must never leave here: a grid of another size
                // meets the surface elsewhere.
                None if open_left > 0 => {
                    open_left -= 1;
                    shrink = 0.98;
                }
                None => return Err("sculpt: the surface could not be closed; change detail slightly".into()),
            }
        }
        detail *= shrink;
    }
    Err(format!("sculpt: the figure does not fit in {} faces", opts.max_faces))
}

/// The finest detail up to `wanted` that should fit in `max_faces`, judged from a quick draft:
/// the number of faces goes with the square of the detail.
fn affordable(field: &Field, wanted: f64, max_faces: usize) -> f64 {
    const DRAFT: f64 = 0.6;
    let Some(draft) = Octree::build(field, DRAFT, max_faces) else { return DRAFT };
    let faces = draft.leaves.iter().filter(|l| !matches!(draft.mask(l), 0 | 255)).count() as f64;
    wanted.min(DRAFT * (max_faces as f64 / faces.max(1.0)).sqrt())
}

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
    active: Arc<[u32]>,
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
    /// Hanging nodes, each after the ones it is averaged from.
    hanging: Vec<u64>,
    all: Arc<[u32]>,
}

/// `f` of every item, in order, spread over the processor's cores where there are threads.
fn each<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let cores = std::thread::available_parallelism().map_or(1, usize::from).min(8);
        // Small chunks handed out on demand, because some parts of a figure cost far more.
        let chunk = (items.len() / (cores * 8)).max(1);
        if cores > 1 && items.len() >= 64 {
            let chunks: Vec<&[T]> = items.chunks(chunk).collect();
            let next = AtomicUsize::new(0);
            let mut done: Vec<(usize, Vec<R>)> = std::thread::scope(|scope| {
                let work = || {
                    let mut mine = Vec::new();
                    while let Some((i, c)) = {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        chunks.get(i).map(|c| (i, *c))
                    } {
                        mine.push((i, c.iter().map(&f).collect()));
                    }
                    mine
                };
                let helpers: Vec<_> = (1..cores).map(|_| scope.spawn(work)).collect();
                let mut all = work();
                for h in helpers {
                    // A panic on a worker must not turn into a silently missing piece.
                    all.extend(h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)));
                }
                all
            });
            done.sort_unstable_by_key(|d| d.0);
            return done.into_iter().flat_map(|d| d.1).collect();
        }
    }
    items.iter().map(f).collect()
}

/// What growing the octree needs to know besides the cell.
struct Growth<'a> {
    field: &'a Field,
    origin: Vec3,
    unit: f64,
    share: f64,
    edge: f64,
    /// Leaves made so far by every worker, and how many are too many.
    made: AtomicUsize,
    most: usize,
}

impl Growth<'_> {
    fn grow(&self, at: Pos, level: u32, from: &Arc<[u32]>, out: &mut Vec<Leaf>) {
        // Stopping early keeps a hopeless request from filling the memory.
        if self.made.load(Ordering::Relaxed) > self.most {
            return;
        }
        let s = side(level);
        let half = f64::from(s) * self.unit * 0.5;
        let c = world(self.origin, self.unit, at) + Vec3::splat(half);
        let radius = half * 3f64.sqrt();
        let mut kept = Vec::new();
        let (near, need) = self.field.survey(c, radius, from, self.share, self.edge, &mut kept);
        if level < SKIP && !near {
            return;
        }
        let active: Arc<[u32]> = if kept.len() == from.len() { Arc::clone(from) } else { kept.into() };
        if level < SKIP || level < FINEST && near && need < 2.0 * half * 0.75 {
            for bit in 0..8 {
                self.grow(corner(at, s / 2, bit), level + 1, &active, out);
            }
        } else {
            self.made.fetch_add(1, Ordering::Relaxed);
            out.push(Leaf { at, level, active, quiet: !near });
        }
    }
}

fn world(origin: Vec3, unit: f64, p: Pos) -> Vec3 {
    origin + Vec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])) * unit
}

const fn side(level: u32) -> i32 {
    1 << (FINEST - level)
}

fn corner(at: Pos, s: i32, bit: usize) -> Pos {
    [at[0] + s * (bit & 1) as i32, at[1] + s * (bit >> 1 & 1) as i32, at[2] + s * (bit >> 2 & 1) as i32]
}

impl Octree {
    /// Cover the surface with cells; `None` when that takes more than could fit in `max_faces`.
    fn build(field: &Field, detail: f64, max_faces: usize) -> Option<Self> {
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
            hanging: Vec::new(),
            all: field.all().into(),
        };
        let mut blocks: Vec<Pos> = Vec::new();
        for x in 0..count[0] {
            for y in 0..count[1] {
                blocks.extend((0..count[2]).map(|z| [x, y, z].map(|c| c as i32 * side(0))));
            }
        }
        let growth = Growth {
            field,
            origin,
            unit,
            share: CELL_SHARE / detail,
            edge: longest / (BASE_CELLS * 4.0 * detail),
            made: AtomicUsize::new(0),
            // About one leaf in five meets the surface, so this many cannot fit.
            most: max_faces.saturating_mul(10),
        };
        let grown = each(&blocks, |at| {
            let mut out = Vec::new();
            growth.grow(*at, 0, &tree.all, &mut out);
            out
        });
        if growth.made.load(Ordering::Relaxed) > growth.most {
            return None;
        }
        for leaf in grown.into_iter().flatten() {
            tree.insert(leaf);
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
        Some(tree)
    }

    fn world(&self, p: Pos) -> Vec3 {
        world(self.origin, self.unit, p)
    }

    fn insert(&mut self, leaf: Leaf) {
        self.index[leaf.level as usize].insert(key(leaf.at), self.leaves.len() as u32);
        self.leaves.push(leaf);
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
            // The surface does not reach quiet cells, so what they touch need not match them.
            if dead[i as usize] || self.leaves[i as usize].quiet {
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
                    let (b_at, b_level, active, quiet) = (big.at, big.level, Arc::clone(&big.active), big.quiet);
                    self.index[b_level as usize].remove(&key(b_at));
                    dead[j as usize] = true;
                    for bit in 0..8 {
                        work.push(self.leaves.len() as u32);
                        dead.push(false);
                        let at = corner(b_at, side(b_level + 1), bit);
                        self.insert(Leaf { at, level: b_level + 1, active: Arc::clone(&active), quiet });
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
        // Splitting a cell can free a corner that hung on it, so those are worked out again.
        self.nodes.retain(|_, n| n.from.is_empty());
        self.hanging.clear();
    }

    /// Work out the value at every corner of the leaves near the surface that lacks one.
    fn fill_nodes(&mut self, field: &Field) {
        let mut nodes = std::mem::replace(&mut self.nodes, map_with_capacity(0));
        nodes.reserve(self.leaves.len());
        let mut hanging = std::mem::take(&mut self.hanging);
        let settled = hanging.len();
        let mut measure: Vec<(Pos, u32)> = Vec::new();
        for (i, leaf) in self.leaves.iter().enumerate().filter(|(_, l)| !l.quiet) {
            for bit in 0..8 {
                let p = corner(leaf.at, side(leaf.level), bit);
                self.request(p, leaf.level, i as u32, &mut nodes, &mut hanging, &mut measure);
            }
        }
        let values = each(&measure, |(p, leaf)| field.eval(self.world(*p), &self.leaves[*leaf as usize].active));
        for ((p, _), v) in measure.iter().zip(values) {
            nodes.insert(key(*p), Node { v, from: SmallVec::new() });
        }
        average(&mut nodes, &hanging[settled..]);
        self.nodes = nodes;
        self.hanging = hanging;
    }

    fn request(
        &self,
        p: Pos,
        level: u32,
        leaf: u32,
        nodes: &mut FastMap<u64, Node>,
        hanging: &mut Vec<u64>,
        measure: &mut Vec<(Pos, u32)>,
    ) {
        if nodes.contains_key(&key(p)) {
            return;
        }
        let from = self.hanging_from(p, level);
        if from.is_empty() {
            measure.push((p, leaf));
        }
        nodes.insert(key(p), Node { v: f64::NAN, from: from.clone() });
        if !from.is_empty() {
            // Usually there already; a far-away bigger cell leaves its corners to be asked for here.
            for q in &from {
                self.request(unkey(*q), level - 1, leaf, nodes, hanging, measure);
            }
            hanging.push(key(p));
        }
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

    /// Which corners of a leaf are inside, one bit each.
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
            average(&mut self.nodes, &self.hanging);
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
                    // Smaller cells may share this edge, each with one half of it: look at both.
                    let halves = [0, s / 2].map(|step| around.map(|mut p| {
                        p[axis] += step;
                        p
                    }));
                    for p in halves.into_iter().flatten().filter(|p| p.iter().all(|&c| c >= 0)) {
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
            let active = Arc::clone(&self.all);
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

    /// Turn the cells into a coloured mesh; `None` if it does not come out closed.
    fn extract(&self, field: &Field, op_id: u32) -> Result<Option<PolyMesh>, String> {
        let mut mesh = PolyMesh::new();
        let mut vert_of = vec![u32::MAX; self.leaves.len()];
        let crossed: Vec<(usize, u8)> = self
            .leaves
            .iter()
            .enumerate()
            .map(|(i, leaf)| (i, self.mask(leaf)))
            .filter(|(_, mask)| !matches!(mask, 0 | 255))
            .collect();
        let placed = each(&crossed, |&(i, mask)| {
            let leaf = &self.leaves[i];
            self.place_vertex(field, leaf, mask)
        });
        for (&(i, _), p) in crossed.iter().zip(&placed) {
            vert_of[i] = mesh.add_vert(*p) as u32;
        }
        for &(i, _) in &crossed {
            let leaf = &self.leaves[i];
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
                            return Ok(None);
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
                    if ring.contains(&(u32::MAX as usize)) || ring.len() < 3 {
                        return Ok(None);
                    }
                    mesh.add_face(ring, op_id, None);
                }
            }
        }
        if mesh.faces.is_empty() {
            return Err("sculpt: nothing is left (the carving removes every volume)".into());
        }
        even_out(&mut mesh);
        let spots: Vec<(Vec3, usize)> = mesh.verts.iter().copied().zip(crossed.iter().map(|c| c.0)).collect();
        let finish: Vec<Finish> = each(&spots, |&(p, i)| {
            let leaf = &self.leaves[i];
            field.finish(p, f64::from(side(leaf.level)) * self.unit, &leaf.active)
        });
        let tags: Vec<Tag> = field.tags().iter().map(|t| Tag::from(t.as_str())).collect();
        for f in &mut mesh.faces {
            f.add_tag(&tags[majority(f.verts.iter().map(|&v| finish[v].tag)) as usize]);
            f.colors = f
                .verts
                .iter()
                .map(|&v| {
                    let [r, g, b] = finish[v].color;
                    [r, g, b, 1.0]
                })
                .collect();
        }
        drop_stray_shells(&mut mesh, f64::from(side(SKIP)) * self.unit);
        mesh.materials.push(Material {
            name: "clay".into(),
            color: [1.0; 4],
            metallic: 0.0,
            roughness: 0.75,
            ..Material::default()
        });
        // Skin has no hard edges; keep only real creases such as hems and mouth corners.
        mesh.smooth_angle_deg = Some(80.0);
        let inv = MeshInvariants::compute(&mesh);
        let sound = inv.watertight && inv.non_manifold_edges + inv.non_manifold_verts == 0;
        Ok(sound.then_some(mesh))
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

/// Refresh the hanging nodes in `keys` from the corners they depend on.
fn average(nodes: &mut FastMap<u64, Node>, keys: &[u64]) {
    for k in keys {
        let from = &nodes[k].from;
        let v = from.iter().map(|q| nodes[q].v).sum::<f64>() / from.len() as f64;
        if let Some(n) = nodes.get_mut(k) {
            n.v = v;
        }
    }
}

/// Slide every vertex along the surface towards the middle of its neighbours. Where cell sizes
/// change, vertices can end up almost on one line, and the sliver between them shades as a scratch.
fn even_out(mesh: &mut PolyMesh) {
    let n = mesh.verts.len();
    for _ in 0..2 {
        let mut middle = vec![(Vec3::ZERO, 0.0f64); n];
        let mut normal = vec![Vec3::ZERO; n];
        for f in &mesh.faces {
            let k = f.verts.len();
            for i in 0..k {
                let (a, b, c) = (f.verts[(i + k - 1) % k], f.verts[i], f.verts[(i + 1) % k]);
                let (pa, pb, pc) = (mesh.verts[a], mesh.verts[b], mesh.verts[c]);
                // Each edge is met once from each of its two faces.
                middle[b].0 += pa + pc;
                middle[b].1 += 2.0;
                normal[b] += (pc - pb).cross(pa - pb);
            }
        }
        for (v, ((sum, count), nv)) in mesh.verts.iter_mut().zip(middle.iter().zip(&normal)) {
            let shift = *sum / *count - *v;
            let nv = nv.normalized();
            *v += (shift - nv * shift.dot(nv)) * 0.5;
        }
    }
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

/// Remove closed shells nobody asked for: sealed bubbles inside the clay, and specks smaller than
/// `speck` left where a carving grazes a surface.
fn drop_stray_shells(mesh: &mut PolyMesh, speck: f64) {
    let (shell_of, shells) = shells(mesh);
    if shells.len() < 2 {
        return;
    }
    let largest = shells.iter().map(|s| s.volume).fold(0.0, f64::max);
    let keep: Vec<bool> =
        shells.iter().map(|s| s.volume > 0.0 && (s.bounds.size().len() > speck || s.volume == largest)).collect();
    if keep.iter().all(|k| *k) {
        return;
    }
    let mut new_index = vec![usize::MAX; mesh.verts.len()];
    let mut kept = 0;
    for (v, s) in shell_of.iter().enumerate() {
        if keep[*s] {
            new_index[v] = kept;
            mesh.verts[kept] = mesh.verts[v];
            kept += 1;
        }
    }
    mesh.verts.truncate(kept);
    mesh.faces.retain_mut(|f| {
        f.verts.iter_mut().for_each(|v| *v = new_index[*v]);
        f.verts[0] != usize::MAX
    });
}

struct Shell {
    bounds: Aabb,
    volume: f64,
}

/// The closed pieces of a mesh, and which one every vertex belongs to.
fn shells(mesh: &PolyMesh) -> (Vec<usize>, Vec<Shell>) {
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
    let mut out: Vec<Shell> = Vec::new();
    let mut shell_of = Vec::with_capacity(parent.len());
    for (v, p) in mesh.verts.iter().enumerate() {
        let r = root(&mut parent, v);
        if slot[r] == usize::MAX {
            slot[r] = out.len();
            out.push(Shell { bounds: Aabb::empty(), volume: 0.0 });
        }
        out[slot[r]].bounds.include(*p);
        shell_of.push(slot[r]);
    }
    for f in &mesh.faces {
        let shell = &mut out[shell_of[f.verts[0]]];
        let a = mesh.verts[f.verts[0]];
        for w in f.verts[1..].windows(2) {
            shell.volume += a.dot(mesh.verts[w[0]].cross(mesh.verts[w[1]])) / 6.0;
        }
    }
    (shell_of, out)
}
