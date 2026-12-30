//! The Reapers' real shapes, for telling what of a beam's glow they hide.
//!
//! The game only knows the boxes fitted round each part. Those stick out past the legs, so a glow well
//! in view was hidden near them: a quarter of Sovereign's shots started bare (offline check,
//! 2026-12-24). The meshes come from the player's own ME3 LE: the asset builder writes them to
//! `plugins/ReaperVI_assets/` with the models. Without them the boxes and leg capsules are used, as before.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::anim::{self, Pose};
use crate::model::{BodyPart, ReaperModel, CLASSES, CLASS_COUNT};

type V3 = [f32; 3];

/// One file per class, in the order of `CLASSES`.
pub const FILES: [&str; CLASS_COUNT] = ["reaper_sov_shape.bin", "reaper_har_shape.bin", "reaper_des_shape.bin"];
/// Triangles in a leaf of the search tree.
const LEAF: usize = 4;

/// A box round some triangles: `count` of them from `first`, or, with none, the two boxes from `first`.
struct Node {
    lo: V3,
    hi: V3,
    first: u32,
    count: u32,
}

/// One body part's mesh, in the frame of its pose bone (m).
struct Part {
    pose: usize,
    centre: V3,
    radius: f32,
    tris: Vec<[V3; 3]>,
    nodes: Vec<Node>,
}

pub struct Shape(Vec<Part>);

/// A Reaper that is out, as it stands this frame.
struct Placed {
    id: usize,
    shape: &'static Shape,
    pos: V3,
    /// Turns world directions into its own frame.
    inv: [f32; 4],
    pose: Pose,
}

static SHAPES: OnceLock<Vec<Shape>> = OnceLock::new();
static PLACED: Mutex<Vec<Placed>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn conj(q: [f32; 4]) -> [f32; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

/// Reads every class's shape from `assets_dir` (once). Returns the files that are missing or don't
/// match this plugin's part tables; with any of those, none is used.
pub fn load(assets_dir: &Path) -> Vec<&'static str> {
    let mut bad = Vec::new();
    let mut all = Vec::new();
    for (class, file) in CLASSES.iter().zip(FILES) {
        match std::fs::read(assets_dir.join(file)).ok().and_then(|b| Shape::parse(&b, class.model.body_parts)) {
            Some(s) => all.push(s),
            None => bad.push(file),
        }
    }
    if bad.is_empty() {
        let _ = SHAPES.set(all);
    }
    bad
}

/// For each part of `model`, how far the outermost point of the parts whose `anchor` it is lies from
/// its own origin (m). `None` without shapes.
pub fn reaches(model: &ReaperModel, anchor: &[usize]) -> Option<Vec<f32>> {
    let shape = &SHAPES.get()?[CLASSES.iter().position(|c| std::ptr::eq(c.model, model))?];
    let mut out = vec![0.0f32; anchor.len()];
    for (p, &a) in shape.0.iter().zip(anchor) {
        let from = model.body_parts[a].origin;
        let far = p.tris.iter().flatten().map(|v| dot(sub(*v, from), sub(*v, from))).fold(0.0, f32::max).sqrt();
        out[a] = out[a].max(far);
    }
    Some(out)
}

pub fn ready() -> bool {
    SHAPES.get().is_some()
}

/// The points of `model`'s parts on pose bone `slot` that can be its lowest while `down` (in that bone's frame)
/// is within some 60 degrees of straight down. None without shapes.
pub fn soles(model: &ReaperModel, slot: usize, down: V3) -> Vec<V3> {
    let class = CLASSES.iter().position(|c| std::ptr::eq(c.model, model));
    SHAPES.get().zip(class).map_or(Vec::new(), |(s, c)| s[c].soles(slot, down))
}

/// A number for one Reaper, to place and remove it by.
pub fn new_id() -> usize {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// Where Reaper `id`, of class `class` in `CLASSES`, stands this frame.
pub fn place(id: usize, class: usize, pos: V3, yaw: f32, pitch_roll: [f32; 2], pose: &Pose) {
    let Some(shape) = SHAPES.get().and_then(|s| s.get(class)) else { return };
    let Ok(mut all) = PLACED.lock() else { return };
    let now = Placed { id, shape, pos, inv: conj(anim::quat_from_zxy(pitch_roll[0], pitch_roll[1], yaw)), pose: *pose };
    match all.iter_mut().find(|p| p.id == id) {
        Some(p) => *p = now,
        None => all.push(now),
    }
}

pub fn remove(id: usize) {
    if let Ok(mut all) = PLACED.lock() {
        all.retain(|p| p.id != id);
    }
}

/// A Reaper stands between `from` and `to`, leaving out the last `margin` metres before `to`.
pub fn blocks(from: V3, to: V3, margin: f32) -> bool {
    PLACED.lock().is_ok_and(|all| all.iter().any(|p| p.blocks(from, to, margin)))
}

/// Where a line from `from` to `to` first meets a Reaper other than `id`, to within a metre.
pub fn first_other(id: usize, from: V3, to: V3) -> Option<V3> {
    PLACED.lock().ok().and_then(|all| first_of(all.iter().filter(|p| p.id != id), from, to))
}

fn first_of<'a>(all: impl Iterator<Item = &'a Placed>, from: V3, to: V3) -> Option<V3> {
    let mut end = to;
    let mut met = false;
    for p in all.filter(|p| p.shape.0.iter().any(|q| q.radius > 0.0)) {
        if !p.blocks(from, end, 0.0) {
            continue;
        }
        met = true;
        // Halved down to where it is just met: clear up to `near`, met by `end`
        let mut near = from;
        while dot(sub(end, near), sub(end, near)) > 1.0 {
            let mid: V3 = std::array::from_fn(|k| (near[k] + end[k]) / 2.0);
            if p.blocks(from, mid, 0.0) {
                end = mid;
            } else {
                near = mid;
            }
        }
    }
    met.then_some(end)
}

/// Reaper `id`, as last placed, meets any of `lines`.
pub fn touches(id: usize, lines: &[[V3; 2]]) -> bool {
    PLACED.lock().is_ok_and(|all| all.iter().find(|p| p.id == id).is_some_and(|p| lines.iter().any(|[a, b]| p.blocks(*a, *b, 0.0))))
}

/// The skin of Reaper `id`, as last placed, comes this near to `at` (m).
pub fn near(id: usize, at: V3, r: f32) -> bool {
    let d = r * 0.577;
    let line = |v: V3| [std::array::from_fn(|i| at[i] - v[i]), std::array::from_fn(|i| at[i] + v[i])];
    touches(id, &[line([r, 0.0, 0.0]), line([0.0, r, 0.0]), line([0.0, 0.0, r]), line([d, d, d]), line([d, d, -d]), line([d, -d, d]), line([-d, d, d])])
}

/// A spot on a Reaper's skin, which goes where that part of it goes.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub id: usize,
    /// The pose bone, and the spot in its frame.
    pose: usize,
    at: V3,
}

/// How often it looks for a spot, and how much of the way to it may be hidden (m): the plates stand close together.
const MARK_TRIES: usize = 40;
const MARK_CLOSE_M: f32 = 2.0;

/// A spot on Reaper `id` that can be seen from `from`, with none of the balls `clear` on the way to it: a leg may
/// catch what is fired at it. `rand` gives 0..1.
/// `None` when it finds none, or that Reaper isn't there.
pub fn mark(id: usize, from: V3, clear: &[(V3, f32)], rand: &mut dyn FnMut() -> f32) -> Option<Mark> {
    let all = PLACED.lock().ok()?;
    let p = all.iter().find(|p| p.id == id)?;
    let count: usize = p.shape.0.iter().map(|q| q.tris.len()).sum();
    for _ in 0..MARK_TRIES {
        let mut n = ((rand() * count as f32) as usize).min(count.checked_sub(1)?);
        let part = p.shape.0.iter().find(|q| {
            let here = n < q.tris.len();
            if !here {
                n -= q.tris.len();
            }
            here
        })?;
        let t = &part.tris[n];
        let m = Mark { id, pose: part.pose, at: std::array::from_fn(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0) };
        let at = p.world(&m);
        if clear.iter().all(|(c, r)| crate::reaper::seg_seg_dist(*c, *c, from, at) > *r) && !p.blocks(from, at, MARK_CLOSE_M) {
            return Some(m);
        }
    }
    None
}

/// Where that spot is now. `None` once the Reaper is gone.
pub fn whereis(m: &Mark) -> Option<V3> {
    PLACED.lock().ok()?.iter().find(|p| p.id == m.id).map(|p| p.world(m))
}

impl Placed {
    fn world(&self, m: &Mark) -> V3 {
        let own = self.pose[m.pose].point(m.at);
        let out = anim::quat_rot(conj(self.inv), own);
        std::array::from_fn(|k| self.pos[k] + out[k])
    }

    fn blocks(&self, from: V3, to: V3, margin: f32) -> bool {
        let a = anim::quat_rot(self.inv, sub(from, self.pos));
        let b = anim::quat_rot(self.inv, sub(to, self.pos));
        self.shape.blocks(&self.pose, a, b, margin)
    }
}

impl Shape {
    fn soles(&self, slot: usize, down: V3) -> Vec<V3> {
        let points: Vec<V3> = self.0.iter().filter(|p| p.pose == slot).flat_map(|p| p.tris.iter().flatten().copied()).collect();
        // Two directions across `down`, and from it out to 60 degrees all round
        let a = if down[2].abs() < 0.9 { cross(down, [0.0, 0.0, 1.0]) } else { cross(down, [1.0, 0.0, 0.0]) };
        let a = a.map(|v| v / dot(a, a).sqrt());
        let b = cross(down, a);
        let mut out: Vec<V3> = Vec::new();
        for ring in 0..=6 {
            let (st, ct) = (ring as f32 * 0.175).sin_cos();
            for n in 0..if ring == 0 { 1 } else { 16 } {
                let (sn, cn) = (n as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                let d: V3 = std::array::from_fn(|k| down[k] * ct + (a[k] * cn + b[k] * sn) * st);
                if let Some(p) = points.iter().max_by(|p, q| dot(**p, d).total_cmp(&dot(**q, d))) {
                    if !out.contains(p) {
                        out.push(*p);
                    }
                }
            }
        }
        out
    }

    /// (Self-lit parts have no triangles.) "RVS1", the number of parts, then for each its pose bone, its counts of points and triangles,
    /// the points (f32) and the triangles (u16 indices).
    fn parse(b: &[u8], body: &[BodyPart]) -> Option<Shape> {
        fn word(b: &[u8], o: &mut usize) -> Option<u32> {
            let v = b.get(*o..*o + 4)?;
            *o += 4;
            Some(u32::from_le_bytes(v.try_into().ok()?))
        }
        let mut o = 4;
        if b.get(..4)? != b"RVS1" || word(b, &mut o)? as usize != body.len() {
            return None;
        }
        let mut parts = Vec::with_capacity(body.len());
        for bp in body {
            let pose = word(b, &mut o)? as usize;
            if pose != bp.pose_idx || pose >= anim::POSE_SLOTS {
                return None;
            }
            let (nv, nt) = (word(b, &mut o)? as usize, word(b, &mut o)? as usize);
            let mut verts = Vec::new();
            for _ in 0..nv {
                let mut v = [0.0f32; 3];
                for c in &mut v {
                    *c = f32::from_bits(word(b, &mut o)?);
                }
                verts.push(v.iter().all(|c| c.is_finite()).then_some(v)?);
            }
            let mut tris = Vec::new();
            for t in b.get(o..o + nt * 6)?.chunks_exact(6) {
                let at = |k: usize| verts.get(u16::from_le_bytes([t[2 * k], t[2 * k + 1]]) as usize).copied();
                tris.push([at(0)?, at(1)?, at(2)?]);
            }
            o += nt * 6;
            parts.push(Part::new(pose, tris));
        }
        (o == b.len()).then_some(Shape(parts))
    }

    /// `a`, `b`: the sight line in the Reaper's own frame.
    fn blocks(&self, pose: &Pose, a: V3, b: V3, margin: f32) -> bool {
        let d = sub(b, a);
        let len2 = dot(d, d);
        let end = 1.0 - margin / len2.sqrt();
        if !(end > 0.0) {
            return false;
        }
        self.0.iter().filter(|p| p.radius > 0.0).any(|p| {
            let bone = &pose[p.pose];
            // Past the ball round it?
            let c = anim::quat_rot(bone.quat, p.centre);
            let c = [bone.pos[0] + c[0] - a[0], bone.pos[1] + c[1] - a[1], bone.pos[2] + c[2] - a[2]];
            let t = (dot(c, d) / len2).clamp(0.0, end);
            let off = sub(c, [d[0] * t, d[1] * t, d[2] * t]);
            if dot(off, off) > p.radius * p.radius {
                return false;
            }
            let inv = conj(bone.quat);
            p.hit(anim::quat_rot(inv, sub(a, bone.pos)), anim::quat_rot(inv, d), end)
        })
    }
}

impl Part {
    fn new(pose: usize, mut tris: Vec<[V3; 3]>) -> Part {
        if tris.is_empty() {
            return Part { pose, centre: [0.0; 3], radius: -1.0, tris, nodes: Vec::new() };
        }
        let mut nodes = vec![Node { lo: [0.0; 3], hi: [0.0; 3], first: 0, count: tris.len() as u32 }];
        let mut next = 0;
        while next < nodes.len() {
            let (first, count) = (nodes[next].first as usize, nodes[next].count as usize);
            let mine = &mut tris[first..first + count];
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for v in mine.iter().flatten() {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
            nodes[next].lo = lo;
            nodes[next].hi = hi;
            if count > LEAF {
                // In two halves along its longest side
                let k = (0..3).max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b]))).unwrap_or(0);
                let mid = |t: &[V3; 3]| t[0][k] + t[1][k] + t[2][k];
                mine.select_nth_unstable_by(count / 2, |a, b| mid(a).total_cmp(&mid(b)));
                let kids = nodes.len() as u32;
                nodes.push(Node { lo, hi, first: first as u32, count: (count / 2) as u32 });
                nodes.push(Node { lo, hi, first: (first + count / 2) as u32, count: (count - count / 2) as u32 });
                nodes[next].first = kids;
                nodes[next].count = 0;
            }
            next += 1;
        }
        let (lo, hi) = (nodes[0].lo, nodes[0].hi);
        let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
        let radius = tris.iter().flatten().map(|v| dot(sub(*v, centre), sub(*v, centre))).fold(0.0, f32::max).sqrt();
        Part { pose, centre, radius, tris, nodes }
    }

    /// Whether `a + d * t` meets the mesh, from either side, for some t up to `end`.
    fn hit(&self, a: V3, d: V3, end: f32) -> bool {
        let mut todo = [0u32; 48];
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let node = &self.nodes[todo[n] as usize];
            let (mut t0, mut t1) = (0.0f32, end);
            for k in 0..3 {
                // (Along a side, 1/0 is infinite and the comparisons still come out right)
                let (x, y) = ((node.lo[k] - a[k]) / d[k], (node.hi[k] - a[k]) / d[k]);
                t0 = t0.max(x.min(y));
                t1 = t1.min(x.max(y));
            }
            if t0 > t1 {
                continue;
            }
            if node.count == 0 {
                if n + 2 > todo.len() {
                    return true;
                }
                todo[n] = node.first;
                todo[n + 1] = node.first + 1;
                n += 2;
                continue;
            }
            let of = node.first as usize..(node.first + node.count) as usize;
            if self.tris[of].iter().any(|t| meets(a, d, end, t)) {
                return true;
            }
        }
        false
    }
}

/// Moller-Trumbore, both sides.
fn meets(a: V3, d: V3, end: f32, tri: &[V3; 3]) -> bool {
    let (e1, e2) = (sub(tri[1], tri[0]), sub(tri[2], tri[0]));
    let q = cross(d, e2);
    let det = dot(e1, q);
    if det.abs() < 1e-9 {
        return false;
    }
    let s = sub(a, tri[0]);
    let u = dot(s, q) / det;
    let r = cross(s, e1);
    let v = dot(d, r) / det;
    let t = dot(e2, r) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0 && t < end
}

/// A Reaper's legs as the builder shaped them, for telling whether one runs into another in the walk
/// tests. The shapes are git-ignored like the animation banks.
#[cfg(test)]
pub struct Legs {
    shape: Shape,
    /// Each leg's parts, and points spread over them (each with its pose bone).
    of: Vec<(Vec<usize>, Vec<(usize, V3)>)>,
}

#[cfg(test)]
impl Legs {
    /// Of class `class`, from the knee down (above it they meet at the body): the parts named for each of `names` ("fl", "bl"...), about `points` points a leg.
    pub fn new(class: usize, names: &[&str], points: usize) -> Legs {
        let body = CLASSES[class].model.body_parts;
        let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(FILES[class])).unwrap();
        let shape = Shape::parse(&bytes, body).unwrap();
        let of = names
            .iter()
            .map(|n| {
                let tag = format!("_{n}_");
                let parts: Vec<usize> = (0..body.len()).filter(|&i| body[i].name.contains(&tag) && !["plate", "claw", "hip", "clav", "_up", "_mid"].iter().any(|x| body[i].name.contains(x))).collect();
                let all: Vec<(usize, V3)> = parts.iter().map(|&i| &shape.0[i]).flat_map(|p| p.tris.iter().map(|t| (p.pose, t[0]))).collect();
                let step = (all.len() / points).max(1);
                (parts, all.into_iter().step_by(step).collect())
            })
            .collect();
        Legs { shape, of }
    }

    /// See `soles`.
    pub fn soles(&self, slot: usize, down: V3) -> Vec<V3> {
        self.shape.soles(slot, down)
    }

    /// Every corner of the parts on pose bone `slot`, in the Reaper's frame.
    pub fn corners(&self, pose: &Pose, slot: usize) -> Vec<V3> {
        let on = |v: &V3| { let w = anim::quat_rot(pose[slot].quat, *v); std::array::from_fn(|k| pose[slot].pos[k] + w[k]) };
        self.shape.0.iter().filter(|p| p.pose == slot).flat_map(|p| p.tris.iter().flatten().map(on)).collect()
    }

    /// Leg `a`'s points in `pose`, in the Reaper's frame.
    pub fn points(&self, pose: &Pose, a: usize) -> Vec<V3> {
        self.of[a].1.iter().map(|&(i, v)| { let w = anim::quat_rot(pose[i].quat, v); std::array::from_fn(|k| pose[i].pos[k] + w[k]) }).collect()
    }

    /// How close legs `a` and `b` come in `pose` (m, within the spread of the points; 0: one is in the other).
    pub fn gap(&self, pose: &Pose, a: usize, b: usize) -> f32 {
        let place = |&(i, v): &(usize, V3)| {
            let w = anim::quat_rot(pose[i].quat, v);
            [pose[i].pos[0] + w[0], pose[i].pos[1] + w[1], pose[i].pos[2] + w[2]]
        };
        let (pa, pb): (Vec<V3>, Vec<V3>) = (self.of[a].1.iter().map(place).collect(), self.of[b].1.iter().map(place).collect());
        // Far apart as boxes: that will do
        let span = |p: &[V3], k: usize| p.iter().fold((f32::MAX, f32::MIN), |r, v| (r.0.min(v[k]), r.1.max(v[k])));
        let clear = (0..3).map(|k| (span(&pa, k), span(&pb, k))).map(|(p, q)| (q.0 - p.1).max(p.0 - q.1)).fold(f32::MIN, f32::max);
        if clear > 6.0 {
            return clear;
        }
        let gap = pa.iter().flat_map(|x| pb.iter().map(move |y| sub(*x, *y))).map(|d| dot(d, d)).fold(f32::MAX, f32::min).sqrt();
        // Near ones: does a line from inside one leg out to its skin meet the other's skin?
        if gap < 6.0 {
            for (mine, other) in [(a, b), (b, a)] {
                for (n, p) in self.of[mine].1.iter().enumerate() {
                    let q = self.of[mine].1[(n + 1) % self.of[mine].1.len()];
                    if q.0 != p.0 {
                        continue;
                    }
                    let (x, y) = (place(p), place(&q));
                    let d = sub(y, x);
                    if dot(d, d) > 16.0 {
                        continue;
                    }
                    let met = self.of[other].0.iter().any(|&i| {
                        let part = &self.shape.0[i];
                        let bone = &pose[part.pose];
                        let inv = conj(bone.quat);
                        part.radius > 0.0 && part.hit(anim::quat_rot(inv, sub(x, bone.pos)), anim::quat_rot(inv, d), 1.0)
                    });
                    if met {
                        return 0.0;
                    }
                }
            }
        }
        gap
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::PartTransform;

    /// A bumpy ball of `n` x `n` squares, radius about 10, open at one side.
    fn ball(n: usize) -> Vec<[V3; 3]> {
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / n as f32 * 5.0, j as f32 / n as f32 * 3.1 - 1.55);
            let r = 10.0 + (u * 7.0).sin() * (v * 5.0).cos();
            [r * u.cos() * v.cos(), r * u.sin() * v.cos(), r * v.sin()]
        };
        (0..n * n).flat_map(|k| {
            let (i, j) = (k / n, k % n);
            [[at(i, j), at(i + 1, j), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i, j + 1)]]
        }).collect()
    }

    #[test]
    fn finds_what_testing_every_triangle_finds() {
        let tris = ball(24);
        let part = Part::new(3, tris.clone());
        let mut seed = 7u32;
        let mut rnd = |r: f32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * r
        };
        let mut hits = 0;
        for i in 0..4000 {
            let mut a = [rnd(30.0), rnd(30.0), rnd(30.0)];
            let mut b = [rnd(30.0), rnd(30.0), rnd(30.0)];
            if i % 5 == 0 {
                // Along an axis
                b = [a[0], a[1], b[2]];
            }
            if i % 11 == 0 {
                a = [0.0; 3];
            }
            let d = sub(b, a);
            let all = tris.iter().any(|t| meets(a, d, 0.9, t));
            assert_eq!(part.hit(a, d, 0.9), all, "{a:?} {b:?}");
            hits += all as u32;
        }
        assert!((800..3200).contains(&hits), "{hits}");
    }

    #[test]
    fn hides_what_is_behind_it_where_it_stands() {
        static WALL: OnceLock<Shape> = OnceLock::new();
        // A wall 10 m square facing +X on pose bone 1, whose bone is 5 m up and turned a quarter to the left
        let shape = WALL.get_or_init(|| {
            let v = |y: f32, z: f32| [0.0, y, z];
            let tris = vec![[v(-5.0, -5.0), v(5.0, -5.0), v(5.0, 5.0)], [v(-5.0, -5.0), v(5.0, 5.0), v(-5.0, 5.0)]];
            Shape(vec![Part::new(1, tris)])
        });
        let mut pose: Pose = [PartTransform::default(); anim::POSE_SLOTS];
        pose[1] = PartTransform { pos: [0.0, 0.0, 5.0], quat: anim::quat_from_zxy(0.0, 0.0, std::f32::consts::FRAC_PI_2) };
        // It faces +Y now. The Reaper stands at (100, 0) and is turned a quarter too, so it faces -X
        let p = Placed { id: 0, shape, pos: [100.0, 0.0, 0.0], inv: conj(anim::quat_from_zxy(0.0, 0.0, std::f32::consts::FRAC_PI_2)), pose };
        assert!(p.blocks([0.0, 1.0, 5.0], [200.0, 1.0, 5.0], 0.0));
        // A beam along the same line stops on it, and one over it doesn't
        let at = first_of([&p].into_iter(), [0.0, 1.0, 5.0], [200.0, 1.0, 5.0]).unwrap();
        assert!((100.0..101.1).contains(&at[0]) && (at[1] - 1.0).abs() < 0.01, "{at:?}");
        assert_eq!(first_of([&p].into_iter(), [0.0, 1.0, 15.0], [200.0, 1.0, 15.0]), None);
        assert_eq!(first_of([&p].into_iter(), [0.0, 1.0, 5.0], [90.0, 1.0, 5.0]), None);
        assert!(!p.blocks([0.0, 1.0, 12.0], [200.0, 1.0, 12.0], 0.0)); // over it
        assert!(!p.blocks([100.5, -50.0, 5.0], [100.5, 50.0, 5.0], 0.0)); // past its face
        assert!(!p.blocks([0.0, 1.0, 5.0], [99.0, 1.0, 5.0], 0.0)); // in front of it
        assert!(!p.blocks([0.0, 1.0, 5.0], [104.0, 1.0, 5.0], 8.0)); // the point's own housing
        assert!(!p.blocks([0.0, 1.0, 5.0], [4.0, 1.0, 5.0], 8.0));
    }

    /// Puts a box of 20 m on pose bone 1, 5 m up, at `pos`, turned by `yaw`, as Reaper `id`.
    fn put_box(id: usize, pos: V3, yaw: f32) {
        static BOX: OnceLock<Shape> = OnceLock::new();
        let shape = BOX.get_or_init(|| {
            let mut tris = Vec::new();
            for k in 0..3 {
                for side in [-10.0, 10.0] {
                    let v = |a: f32, b: f32| { let mut p = [side; 3]; (p[(k + 1) % 3], p[(k + 2) % 3]) = (a, b); p };
                    // (In small ones, so that there are spots all over it)
                    for i in 0..16 {
                        let (a, b) = ((i % 4) as f32 * 5.0 - 10.0, (i / 4) as f32 * 5.0 - 10.0);
                        tris.push([v(a, b), v(a + 5.0, b), v(a + 5.0, b + 5.0)]);
                        tris.push([v(a, b), v(a + 5.0, b + 5.0), v(a, b + 5.0)]);
                    }
                }
            }
            Shape(vec![Part::new(1, tris)])
        });
        let mut pose: Pose = [PartTransform::default(); anim::POSE_SLOTS];
        pose[1] = PartTransform { pos: [0.0, 0.0, 5.0], quat: anim::quat_from_zxy(0.0, 0.0, 0.0) };
        let mut all = PLACED.lock().unwrap();
        all.retain(|p| p.id != id);
        all.push(Placed { id, shape, pos, inv: conj(anim::quat_from_zxy(0.0, 0.0, yaw)), pose });
    }

    /// How far `at` is from the skin of that box.
    fn off_box(at: V3, pos: V3, yaw: f32) -> f32 {
        let p = anim::quat_rot(conj(anim::quat_from_zxy(0.0, 0.0, yaw)), sub(at, pos));
        (p[0].abs().max(p[1].abs()).max((p[2] - 5.0).abs()) - 10.0).abs()
    }

    fn dice() -> impl FnMut() -> f32 {
        let mut seed = 99u32;
        move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f32 / (1u32 << 24) as f32
        }
    }

    #[test]
    fn a_mark_is_on_the_side_that_is_seen() {
        let (id, pos, from, mut rand) = (new_id(), [90_000.0, 0.0, 0.0], [89_800.0, -150.0, 60.0], dice());
        put_box(id, pos, 0.4);
        for _ in 0..100 {
            let at = whereis(&mark(id, from, &[], &mut rand).unwrap()).unwrap();
            assert!(off_box(at, pos, 0.4) < 0.1, "{at:?}");
            assert!(!blocks(from, at, MARK_CLOSE_M), "{at:?}");
        }
        remove(id);
    }

    #[test]
    fn a_blast_beside_it_is_near_it() {
        // The box is 20 m, its middle 5 m up
        let (id, on) = (new_id(), [95_000.0, 15_000.0, 0.0]);
        put_box(id, on, 0.4);
        let beside = |d: f32| [on[0] - 0.4f32.sin() * (10.0 + d), on[1] + 0.4f32.cos() * (10.0 + d), 5.0];
        assert!(near(id, beside(3.0), 4.0) && near(id, beside(-3.0), 4.0), "on either side of its skin");
        assert!(!near(id, beside(8.0), 4.0) && !near(id, beside(-8.0), 1.0));
        assert!(!near(id + 1, beside(3.0), 4.0));
        remove(id);
    }

    #[test]
    fn a_mark_keeps_clear() {
        let (id, pos, from, mut rand) = (new_id(), [90_000.0, 5_000.0, 0.0], [89_800.0, 5_000.0, 5.0], dice());
        put_box(id, pos, 0.0);
        // It sees one side only, and half of that is taken up
        let port = ([89_990.0, 5_006.0, 5.0], 8.0);
        for _ in 0..100 {
            if let Some(m) = mark(id, from, &[port], &mut rand) {
                let d = sub(whereis(&m).unwrap(), port.0);
                assert!(dot(d, d).sqrt() > port.1);
            }
        }
        assert!(mark(id, from, &[(pos, 60.0)], &mut rand).is_none());
        remove(id);
    }

    /// A leg may catch it on the way, and then it goes off there.
    #[test]
    fn the_way_to_a_mark_keeps_clear() {
        let (id, pos, from, mut rand) = (new_id(), [90_000.0, 15_000.0, 0.0], [89_800.0, 15_000.0, 5.0], dice());
        put_box(id, pos, 0.0);
        // Somebody half way there
        assert!(mark(id, from, &[([89_900.0, 15_000.0, 2.0], 40.0)], &mut rand).is_none());
        assert!(mark(id, from, &[([89_900.0, 15_060.0, 2.0], 40.0)], &mut rand).is_some());
        // Or behind where it is fired from
        assert!(mark(id, from, &[([89_700.0, 15_000.0, 2.0], 60.0)], &mut rand).is_some());
        remove(id);
    }

    #[test]
    fn a_mark_moves_with_it_and_goes_with_it() {
        let (id, pos, from, mut rand) = (new_id(), [90_000.0, 10_000.0, 0.0], [89_800.0, 10_000.0, 5.0], dice());
        put_box(id, pos, 0.0);
        let m = mark(id, from, &[], &mut rand).unwrap();
        let was = whereis(&m).unwrap();
        let on = [pos[0] + 50.0, pos[1], pos[2]];
        put_box(id, on, 1.0);
        let now = whereis(&m).unwrap();
        assert!(off_box(now, on, 1.0) < 0.1 && dot(sub(now, was), sub(now, was)).sqrt() > 30.0, "{was:?} {now:?}");
        remove(id);
        assert!(whereis(&m).is_none() && mark(id, from, &[], &mut rand).is_none());
    }

    /// The shapes the builder wrote to `src/` (git-ignored) match the part tables.
    #[test]
    #[ignore]
    fn built_shapes_match_the_parts() {
        for (class, file) in CLASSES.iter().zip(FILES) {
            let b = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
            let s = Shape::parse(&b, class.model.body_parts).unwrap_or_else(|| panic!("{file} doesn't match"));
            println!("{file}: {} parts, {} triangles, {} boxes", s.0.len(), s.0.iter().map(|p| p.tris.len()).sum::<usize>(), s.0.iter().map(|p| p.nodes.len()).sum::<usize>());
        }
    }
}
