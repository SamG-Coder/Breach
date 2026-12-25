//! Finding the way: a coarse map of where feet can go on the Marches, a fine one for every place off
//! the map, and the shortest walk on both.

use super::hero::walkable;
use crate::math::*;
use crate::terrain::paths;
use crate::sets::{self, inside, Zone, ZONES};
use crate::world::World;
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::cell::OnceCell;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const CELL: f32 = 7.0;
const X0: f32 = -588.0;
const Z0: f32 = -728.0;
const NX: i32 = 172;
const NZ: i32 = 176;

pub struct Nav {
    /// How hard it is to cross a cell; 0: not at all possible.
    cost: Vec<f32>,
    at: Vec<Vec3>,
    /// Which of the eight neighbours a wall keeps apart from a cell, one bit each.
    shut: Vec<u8>,
    /// The places off the map, each made when somebody first walks in it.
    rooms: [OnceCell<Room>; ZONES.len()],
}

const NEXT: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
/// How many metres someone would rather walk than squeeze through where a wall is in the way.
const DETOUR: f32 = 90.0;

impl Nav {
    pub fn new(w: &World) -> Nav {
        let n = (NX * NZ) as usize;
        let (mut cost, mut at) = (vec![0.0f32; n], vec![Vec3::ZERO; n]);
        for j in 0..NZ {
            for i in 0..NX {
                let (x, z) = (X0 + (i as f32 + 0.5) * CELL, Z0 + (j as f32 + 0.5) * CELL);
                let y = w.floor(Vec3::new(x, 200.0, z));
                let k = (j * NX + i) as usize;
                let p = Vec3::new(x, y, z);
                let q = w.push_out(p, 0.7);
                let up = w.terrain.normal(x, z).y;
                at[k] = Vec3::new(q.x, w.floor(q + Vec3::Y), q.z);
                if y > -0.75 && up > 0.76 && q.distance(p) < 2.6 {
                    let wood = w.terrain.forest_at(Vec2::new(x, z));
                    let wet = if y < 0.0 { 1.5 } else { 0.0 };
                    cost[k] = 1.0 + 7.0 * (1.0 - up) + 0.8 * wood + wet;
                }
            }
        }
        // Roads are easy, and lead over the bridge.
        for r in paths() {
            for q in &r.pts {
                if let Some(k) = Nav::cell(*q) {
                    let p = Vec3::new(q.x, w.floor(Vec3::new(q.x, 200.0, q.y)), q.y);
                    if w.push_out(p, 0.5).distance(p) < 0.4 {
                        cost[k] = 0.5;
                        at[k] = p;
                    }
                }
            }
        }
        let mut shut = vec![0u8; n];
        for wall in &w.walls {
            let reach = wall.half.length() + CELL * 2.0;
            let lo = ((wall.c - reach - Vec2::new(X0, Z0)) / CELL).floor();
            let hi = ((wall.c + reach - Vec2::new(X0, Z0)) / CELL).floor();
            for j in (lo.y as i32).max(0)..=(hi.y as i32).min(NZ - 1) {
                for i in (lo.x as i32).max(0)..=(hi.x as i32).min(NX - 1) {
                    let k = (j * NX + i) as usize;
                    for (bit, (di, dj)) in NEXT.into_iter().enumerate() {
                        let (x, z) = (i + di, j + dj);
                        if (0..NX).contains(&x) && (0..NZ).contains(&z) && wall.bars(at[k], at[(z * NX + x) as usize], 0.25) {
                            shut[k] |= 1 << bit;
                        }
                    }
                }
            }
        }
        Nav { cost, at, shut, rooms: Default::default() }
    }
    fn cell(p: Vec2) -> Option<usize> {
        let (i, j) = (((p.x - X0) / CELL).floor() as i32, ((p.y - Z0) / CELL).floor() as i32);
        ((0..NX).contains(&i) && (0..NZ).contains(&j)).then(|| (j * NX + i) as usize)
    }
    /// The nearest cell someone can stand in, on this side of any wall.
    fn near(&self, w: &World, from: Vec3) -> Option<usize> {
        let p = xz(from);
        let walls: Vec<_> = w.walls.iter().filter(|w| w.c.distance(p) < w.half.length() + CELL * 5.0).collect();
        let c = Nav::cell(p)? as i32;
        let (ci, cj) = (c % NX, c / NX);
        let mut best = (f32::MAX, None);
        for j in cj - 3..=cj + 3 {
            for i in ci - 3..=ci + 3 {
                if (0..NX).contains(&i) && (0..NZ).contains(&j) {
                    let k = (j * NX + i) as usize;
                    let mut d = xz(self.at[k]).distance(p);
                    if self.cost[k] > 0.0 && d < best.0 {
                        if walls.iter().any(|w| w.bars(from, self.at[k], 0.25)) {
                            d += DETOUR;
                        }
                        if d < best.0 {
                            best = (d, Some(k));
                        }
                    }
                }
            }
        }
        best.1
    }

    /// Walkable points from `a` to `b`, a few metres apart.
    pub fn path(&self, w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
        if inside(a) || inside(b) {
            return self.room_path(w, a, b);
        }
        resample(w, &self.way(w, a, b))
    }
    /// The same in a place off the map. From one place to another there is no way on foot.
    fn room_path(&self, w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
        let z = sets::zone(a);
        let Some(i) = ZONES.iter().position(|q| q.0 == z).filter(|_| sets::zone(b) == z) else { return vec![a, b] };
        self.rooms[i].get_or_init(|| Room::new(w, z)).path(w, a, b)
    }
    /// The same as a bent line with as few corners as possible.
    fn way(&self, w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
        let mut pts = vec![a];
        if let (Some(s), Some(g)) = (self.near(w, a), self.near(w, b)) {
            pts.extend(self.search(s, g).into_iter().map(|k| self.at[k]));
        }
        pts.push(b);
        // Pull the string tight wherever one can walk straight.
        let mut out = vec![a];
        let mut i = 0;
        while i + 1 < pts.len() {
            let mut j = i + 1;
            for k in (i + 2..(i + 10).min(pts.len())).rev() {
                if straight(w, pts[i], pts[k]) {
                    j = k;
                    break;
                }
            }
            out.push(pts[j]);
            i = j;
        }
        out
    }

    /// The easiest way from one cell to another, or to the one nearest to it that can be reached.
    fn search(&self, s: usize, mut g: usize) -> Vec<usize> {
        let n = self.cost.len();
        let mut dist = vec![f32::MAX; n];
        let mut from = vec![usize::MAX; n];
        let mut open: BinaryHeap<(Reverse<u32>, usize)> = BinaryHeap::new();
        let h = |k: usize| xz(self.at[k]).distance(xz(self.at[g])) * 0.5;
        dist[s] = 0.0;
        open.push((Reverse(0), s));
        let mut nearest = (h(s), s);
        while let Some((_, k)) = open.pop() {
            if h(k) < nearest.0 {
                nearest = (h(k), k);
            }
            if k == g {
                break;
            }
            let (i, j) = (k as i32 % NX, k as i32 / NX);
            for (bit, (di, dj)) in NEXT.into_iter().enumerate() {
                let (x, z) = (i + di, j + dj);
                if !(0..NX).contains(&x) || !(0..NZ).contains(&z) {
                    continue;
                }
                let q = (z * NX + x) as usize;
                if self.cost[q] <= 0.0 {
                    continue;
                }
                let climb = (self.at[q].y - self.at[k].y).abs();
                let wall = if self.shut[k] & (1 << bit) != 0 { DETOUR } else { 0.0 };
                let d = dist[k] + self.at[k].distance(self.at[q]) * 0.5 * (self.cost[k] + self.cost[q]) + climb * 1.5 + wall;
                if d < dist[q] && climb < CELL * 0.9 {
                    dist[q] = d;
                    from[q] = k;
                    open.push((Reverse(((d + h(q)) * 16.0) as u32), q));
                }
            }
        }
        if s != g && from[g] == usize::MAX {
            g = nearest.1;
        }
        let mut out = vec![g];
        let mut k = g;
        while k != s {
            k = from[k];
            out.push(k);
        }
        out.reverse();
        out
    }
}

/// Is the straight line walkable?
fn straight(w: &World, a: Vec3, b: Vec3) -> bool {
    let n = (flat(b - a).length() / 0.6).ceil().max(1.0) as i32;
    let mut p = a;
    for i in 1..=n {
        let q = a.lerp(b, i as f32 / n as f32);
        let q = Vec3::new(q.x, w.floor(Vec3::new(q.x, p.y + 0.8, q.z)), q.z);
        if q.y < -0.7 || walkable(w, p, q).is_err() || w.push_out(q, 0.45).distance(q) > 0.05 || (q.y - p.y).abs() > 1.1 {
            return false;
        }
        p = q;
    }
    (p.y - b.y).abs() < 1.6
}

/// A place off the map in small squares.
struct Room {
    lo: Vec2,
    nx: i32,
    nz: i32,
    /// Where one stands in each square, if one can.
    at: Vec<Option<Vec3>>,
}

/// How wide a square is, and how much room a body wants.
const SQUARE: f32 = 0.35;
const BODY: f32 = 0.27;

impl Room {
    fn new(w: &World, z: Zone) -> Room {
        // As far as anything goes on there, and a little further.
        let here = w.spots.values().map(|s| s.pos).filter(|p| sets::zone(*p) == z);
        let (lo, hi) = here.fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), p| (lo.min(xz(p)), hi.max(xz(p))));
        let (lo, hi) = (lo - 4.0, hi + 4.0);
        let n = ((hi - lo) / SQUARE).ceil().max(Vec2::ONE).min(Vec2::splat(500.0));
        let (nx, nz) = (n.x as i32, n.y as i32);
        let at = (0..nx * nz)
            .map(|k| {
                let q = lo + (Vec2::new((k % nx) as f32, (k / nx) as f32) + 0.5) * SQUARE;
                let p = Vec3::new(q.x, w.floor(Vec3::new(q.x, sets::ZONES.iter().find(|o| o.0 == z).map_or(0.0, |o| o.2.y) + 2.0, q.y)), q.y);
                let free = w.push_out(p, BODY);
                (free.distance(p) < SQUARE * 0.45).then(|| Vec3::new(free.x, w.floor(free + Vec3::Y * 0.5), free.z))
            })
            .collect();
        Room { lo, nx, nz, at }
    }
    /// The square nearest to `p` that one can stand in, from where one can get there directly.
    fn near(&self, w: &World, p: Vec3) -> Option<usize> {
        let c = ((xz(p) - self.lo) / SQUARE).floor();
        let mut best = (f32::MAX, None);
        for dz in -6..=6 {
            for dx in -6..=6 {
                let (x, z) = (c.x as i32 + dx, c.y as i32 + dz);
                if !(0..self.nx).contains(&x) || !(0..self.nz).contains(&z) {
                    continue;
                }
                let k = (z * self.nx + x) as usize;
                let Some(q) = self.at[k] else { continue };
                // Through a table is further than around it.
                let wall = if w.clear(p + Vec3::Y * 0.9, q + Vec3::Y * 0.9, 0.02) < 1.0 { 3.0 } else { 0.0 };
                let d = xz(q).distance(xz(p)) + wall;
                if d < best.0 {
                    best = (d, Some(k));
                }
            }
        }
        best.1
    }
    fn path(&self, w: &World, a: Vec3, b: Vec3) -> Vec<Vec3> {
        let (Some(s), Some(g)) = (self.near(w, a), self.near(w, b)) else { return vec![a, b] };
        let n = self.at.len();
        let end = self.at[g].unwrap_or(b);
        let h = |k: usize| self.at[k].map_or(1e9, |p| p.distance(end));
        let (mut dist, mut from) = (vec![f32::MAX; n], vec![usize::MAX; n]);
        let mut open: BinaryHeap<(Reverse<u32>, usize)> = BinaryHeap::new();
        dist[s] = 0.0;
        open.push((Reverse(0), s));
        let mut nearest = (h(s), s);
        while let Some((_, k)) = open.pop() {
            if h(k) < nearest.0 {
                nearest = (h(k), k);
            }
            if k == g {
                break;
            }
            let (Some(p), x, z) = (self.at[k], k as i32 % self.nx, k as i32 / self.nx) else { continue };
            for (dx, dz) in NEXT {
                let (i, j) = (x + dx, z + dz);
                if !(0..self.nx).contains(&i) || !(0..self.nz).contains(&j) {
                    continue;
                }
                let q = (j * self.nx + i) as usize;
                let Some(to) = self.at[q].filter(|t| (t.y - p.y).abs() < 0.45) else { continue };
                // Not between two things that touch at a corner.
                if dx != 0 && dz != 0 && (self.at[(z * self.nx + i) as usize].is_none() || self.at[(j * self.nx + x) as usize].is_none()) {
                    continue;
                }
                let d = dist[k] + p.distance(to);
                if d < dist[q] {
                    (dist[q], from[q]) = (d, k);
                    open.push((Reverse(((d + h(q)) * 64.0) as u32), q));
                }
            }
        }
        let mut k = if s != g && from[g] == usize::MAX { nearest.1 } else { g };
        let mut pts = vec![b];
        while k != s {
            pts.extend(self.at[k]);
            k = from[k];
        }
        pts.push(a);
        pts.reverse();
        // Pull the string tight.
        let mut out = vec![a];
        let mut i = 0;
        while i + 1 < pts.len() {
            let far = (i + 60).min(pts.len() - 1);
            let j = (i + 2..=far).rev().find(|j| self.open(w, pts[i], pts[*j])).unwrap_or(i + 1);
            out.push(pts[j]);
            i = j;
        }
        out
    }
    /// Can one walk there in a straight line?
    fn open(&self, w: &World, a: Vec3, b: Vec3) -> bool {
        let n = (a.distance(b) / 0.15).ceil().max(1.0);
        (0..=n as i32).all(|i| {
            let p = a.lerp(b, i as f32 / n);
            w.push_out(p, BODY).distance(p) < 0.03 && (w.floor(p + Vec3::Y * 0.5) - p.y).abs() < 0.4
        })
    }
}

/// Whether a straight walk from `a` to `b` ends on the other bank of the river.
fn across(a: Vec2, b: Vec2) -> bool {
    static RIVER: std::sync::OnceLock<Vec<Vec2>> = std::sync::OnceLock::new();
    let left = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p) > 0.0;
    let river = RIVER.get_or_init(crate::terrain::river);
    river.windows(2).filter(|w| left(a, b, w[0]) != left(a, b, w[1]) && left(w[0], w[1], a) != left(w[0], w[1], b)).count() % 2 == 1
}

/// The bridge that makes the shortest way from `a` to `b`, or what comes after it.
fn over_the_river(w: &World, a: Vec3, b: Vec3) -> Vec3 {
    let (p, q) = (a.xz(), b.xz());
    if !across(p, q) {
        return b;
    }
    let ways = w.decks.iter().filter(|d| across(d.a.xz(), d.b.xz())).map(|d| {
        let (near, far) = if across(p, d.a.xz()) { (d.b, d.a) } else { (d.a, d.b) };
        (p.distance(near.xz()) + far.xz().distance(q), near, far, d.half)
    });
    let Some((_, near, far, half)) = ways.min_by(|x, y| x.0.total_cmp(&y.0)) else { return b };
    let along = (far - near).xz().normalize_or_zero();
    let d = p - near.xz();
    // Between the railings already, and not beside them in the water?
    if d.dot(along) > -3.4 && d.perp_dot(along).abs() < half && a.y > near.y - 0.8 {
        return far;
    }
    // The road in front of it, so that nobody arrives at the outside of the railing.
    let door = near.xz() - along * 2.6;
    Vec3::new(door.x, near.y, door.y)
}

/// Where to head first on the way from `a` to `b`, so that no marker points across deep water: the
/// next bridge.
pub fn first_turn(w: &World, a: Vec3, b: Vec3) -> Vec3 {
    if inside(a) || inside(b) { b } else { over_the_river(w, a, b) }
}

/// Evenly spaced points on the ground along a bent line.
fn resample(w: &World, pts: &[Vec3]) -> Vec<Vec3> {
    let mut out = vec![pts[0]];
    let mut left = 0.0;
    for s in pts.windows(2) {
        let l = flat(s[1] - s[0]).length();
        let mut t = 3.0 - left;
        while t < l {
            let q = s[0].lerp(s[1], t / l);
            out.push(Vec3::new(q.x, w.floor(q + Vec3::Y * 1.5), q.z));
            t += 3.0;
        }
        left = (left + l) % 3.0;
    }
    out.push(*pts.last().unwrap());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sets::spots;
    use crate::terrain::Terrain;

    #[test]
    fn every_road_of_the_week_can_be_walked() {
        let w = World::build(Terrain::generate(), &mut Default::default());
        let nav = Nav::new(&w);
        let trips = [("landfall", "blots 1"), ("blots 3", "toll board"), ("toll far", "west gate"), ("square", "east gate"), ("avenue head", "worlds end"), ("inn bed", "joss"), ("north gate", "cut south"), ("west gate", "paperwood edge"), ("cut north", "archive mouth")];
        for (a, b) in trips {
            let (p, q) = (w.spot(a).pos, w.spot(b).pos);
            let path = nav.path(&w, p, q);
            let len: f32 = path.windows(2).map(|x| x[0].distance(x[1])).sum();
            assert!(len < 3.0 * p.distance(q) + 60.0, "{a} to {b} is {len} m long");
            for q in &path {
                assert!(q.y > -0.95, "{a} to {b} swims at {q}");
            }
        }
    }

    #[test]
    fn nobody_walks_through_a_desk() {
        let w = World::build(Terrain::generate(), &mut Default::default());
        let nav = Nav::new(&w);
        for z in ZONES {
            let here: Vec<_> = spots::promised().filter(|s| s.0 == z.0).map(|s| (s.1, w.spot(s.1).pos)).collect();
            for x in here.windows(2) {
                let path = nav.path(&w, x[0].1, x[1].1);
                assert!(path.len() > 1);
                // Apart from the last step to a chair or a shelf the way is free.
                for s in path.windows(2).rev().skip(1) {
                    let mid = s[0].lerp(s[1], 0.5);
                    assert!(w.push_out(mid, BODY).distance(mid) < 0.12, "{} to {}: something in the way at {mid}", x[0].0, x[1].0);
                }
            }
        }
    }
}
