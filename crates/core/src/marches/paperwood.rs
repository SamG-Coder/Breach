//! Paperwood: white birches whose leaves are pages. They come down all the time and lie about in
//! drifts, the pools are ink, and every tree has eyes for the road.

use super::{along_road, ground, v2};
use crate::foliage::{self, tree};
use crate::math::*;
use crate::mesh::*;
use crate::scene::{DrawList, Inst, Model, Part};
use crate::terrain::{paths, place, Terrain, WATERS};
use crate::wild::{Post, Wild};
use crate::world::{face, Placer, World};
use glam::{Quat, Vec2, Vec3};

const INK: u32 = 0x231d29;
/// What sheets come in: fresh, old, and very old.
const SHEETS: [u32; 5] = [0xf6eedb, 0xeddfbd, 0xf2e6cc, 0xe0c48e, 0xd2a552];

/// A sheet of paper, `size` wide and long, lying at `at` and turned by `rot`: x across it, z along it. Its
/// ends stand up by `curl`. It is seen from both sides, so it belongs among the leaves of a model.
pub(crate) fn sheet(b: &mut Builder, at: Vec3, rot: Quat, size: Vec2, curl: f32, color: u32, lines: usize, r: &mut Rng) {
    b.at(at, rot);
    let paper = Mat::hex(color, layer::NONE, 0.9).model(model::FOLIAGE);
    let lift = |z: f32| curl * (2.0 * z / size.y).powi(2);
    let n = if curl.abs() > 0.02 { 4 } else { 1 };
    let mut last = [0u32; 2];
    for i in 0..=n {
        let z = (i as f32 / n as f32 - 0.5) * size.y;
        let up = Vec3::new(0.0, 1.0, -8.0 * curl * z / (size.y * size.y)).normalize();
        b.with(paper.tint(if i % 2 == 0 { 1.0 } else { 0.96 }));
        let ids = [-0.5f32, 0.5].map(|x| b.vert(Vec3::new(x * size.x, lift(z), z), up, Vec2::ZERO));
        if i > 0 {
            b.quad_idx(last[0], ids[0], ids[1], last[1]);
        }
        last = ids;
    }
    b.with(Mat::hex(INK, layer::NONE, 0.9).model(model::FOLIAGE));
    for i in 0..lines {
        let z = size.y * (-0.36 + 0.72 * i as f32 / lines.max(2) as f32);
        let (x0, x1) = (-0.38 * size.x, size.x * r.range(-0.05, 0.38));
        let h = size.y * 0.013;
        let ids = [(x0, z + h), (x1, z + h), (x1, z - h), (x0, z - h)].map(|(x, z)| b.vert(Vec3::new(x, lift(z) + 0.004, z), Vec3::Y, Vec2::ZERO));
        b.quad_idx(ids[0], ids[1], ids[2], ids[3]);
    }
    b.pop();
}

/// Sheets that have come to rest together. `heap` makes a drift of them.
fn litter(name: &'static str, count: usize, spread: f32, heap: f32, seed: u64) -> Model {
    let build = |fine: bool| {
        let mut r = Rng::new(seed);
        let mut b = Builder::new();
        for i in 0..count {
            let q = r.in_disc();
            let d = q.length();
            let y = heap * (1.0 - d * d).max(0.0) + 0.012 + 0.004 * (i % 7) as f32;
            let turn = r.f() * TAU;
            // On a heap they lie the way it slopes, and here and there one stands on its edge.
            let lean = if r.chance(0.10) { r.range(0.5, 1.1) } else { r.s() * 0.10 };
            let slope = Quat::from_rotation_arc(Vec3::Y, Vec3::new(q.x * heap * 2.0, spread, q.y * heap * 2.0).normalize());
            let rot = slope * Quat::from_rotation_y(turn) * Quat::from_rotation_x(lean) * Quat::from_rotation_z(r.s() * 0.10);
            let color = SHEETS[(r.f() * r.f() * 5.0) as usize % 5];
            let (curl, lines) = (r.range(-0.01, 0.075), if r.chance(0.55) { 4 + r.below(5) } else { 0 });
            let size = Vec2::new(0.29, 0.41) * r.range(0.86, 1.12);
            if fine || i % 2 == 0 {
                sheet(&mut b, Vec3::new(q.x * spread, y + lean.abs() * 0.16, q.y * spread), rot, size * if fine { 1.0 } else { 1.25 }, if fine { curl } else { 0.0 }, color, if fine { lines } else { 0 }, &mut r);
            }
        }
        let leafy = b.finish();
        let mut b = Builder::new();
        if heap > 0.1 {
            b.with(Mat::new(Vec3::ONE, layer::PAGES, 0.95));
            let from = b.mesh.verts.len();
            b.blob(if fine { 3 } else { 2 }, |d| Vec3::new(d.x * spread * 1.02, (d.y * heap * 0.98).max(-0.1), d.z * spread * 1.02) * (1.0 + 0.10 * noise3(d * 2.6, seed as u32)));
            for v in &mut b.mesh.verts[from..] {
                v.uv = [v.pos[0], v.pos[2]];
            }
        }
        Part { solid: b.finish(), leafy }
    };
    Model { name, lods: vec![(build(true), 17.0), (build(false), 58.0)], impostor: 0.0, shell: false }
}

/// Where the giant lies over the road: the middle of the passage, the way the road goes there, and the
/// yaw of the model.
pub fn giant() -> (Vec2, Vec2, f32) {
    let (q, d) = along_road(2, 296.0);
    // Its X runs from the roots on the left of the road to the crown on the right.
    (q, d, (-d.perp().y).atan2(d.perp().x))
}

/// Which birch stands at `p`, by its number, how it is turned and how big it is. Nothing if something else is
/// already there.
pub fn birch(p: Vec2, roads: &[Vec2], r: &mut Rng) -> Option<(u16, f32, f32)> {
    let (at, way, _) = giant();
    let q = p - at;
    let (along, across) = (q.dot(way), q.dot(way.perp()));
    if along.abs() < 3.6 && (-19.0..28.0).contains(&across) || (p - along_road(2, 226.0).0).length() < 6.0 {
        return None;
    }
    let d = p.distance(place::PAPERWOOD);
    // Young ones at the edge of the wood and of the clearing, old ones in between.
    let young = smoothstep(120.0, 165.0, d) * 0.5 + smoothstep(36.0, 28.0, d) * 0.4;
    let kind = if r.chance(0.16 + young) { 3 } else if r.chance(0.24) { 2 } else { r.below(2) as u16 };
    // Their eyes are on the road, or on whoever stands in the clearing.
    let near = roads.iter().copied().min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).unwrap_or(p);
    let look = if d < 44.0 { place::PAPERWOOD } else { near };
    let yaw = if look.distance(p) < 24.0 { face(look - p) + r.s() * 0.25 } else { r.f() * TAU };
    let s = r.range(0.82, 1.22) * if kind == 3 { r.range(0.6, 1.1) } else { 1.0 };
    Some((tree::PAPER + kind, yaw, s))
}

/// All points of the roads through the wood.
pub fn roads() -> Vec<Vec2> {
    paths()[2..4].iter().flat_map(|p| p.pts.iter().copied()).filter(|q| q.distance(place::PAPERWOOD) < 210.0).collect()
}

pub(crate) fn build(p: &mut Placer, wild: &Wild) {
    let mut r = Rng::new(2207);
    let sheets = [("pages", 15usize, 1.25f32, 0.0f32, 1u64), ("pages", 11, 0.95, 0.0, 2), ("pages", 21, 1.7, 0.0, 3), ("drift", 46, 1.25, 0.42, 4), ("drift", 62, 1.7, 0.60, 5)];
    let sheets = sheets.map(|(name, n, spread, heap, seed)| p.lib.add(litter(name, n, spread, heap, seed)));
    let caps = p.lib.add(foliage::sealcap_model());
    let mut one = Builder::new();
    sheet(&mut one, Vec3::ZERO, Quat::IDENTITY, Vec2::new(0.29, 0.41), 0.045, SHEETS[0], 6, &mut r);
    let one = p.lib.add(Model { name: "falling page", lods: vec![(Part { solid: Mesh::default(), leafy: one.finish() }, 70.0)], impostor: 0.0, shell: false });
    p.w.moving.insert("falling page", one);

    // The giant, two that caught it, and what has begun to grow on its back.
    let (at, way, yaw) = giant();
    let side = way.perp();
    let m = p.lib.add(foliage::fallen_birch());
    let g = p.ground(at);
    p.lib.place(m, Inst::new(g, yaw, 1.0));
    let q = Quat::from_rotation_y(yaw);
    let roots = at + xz(q * foliage::GIANT[0].0);
    let foot = p.ground(roots);
    p.post(foot - Vec3::Y, 2.7, 6.0);
    for (x, z, s) in [(20.4f32, 1.9f32, 1.36f32), (22.2, -1.7, 1.24)] {
        let c = at + side * x + way * z;
        let g = p.ground(c);
        p.lib.place(wild.trees + tree::PAPER + 1, Inst::new(g - Vec3::Y * 0.05, face(-side), s));
        p.post(g, 0.32 * s, 6.0);
    }
    for (x, up, s) in [(-9.0f32, 5.0f32, 0.42f32), (-3.4, 6.05, 0.55), (3.6, 7.25, 0.38), (11.4, 8.25, 0.34)] {
        let top = g + q * Vec3::new(x, up, 0.0);
        p.lib.place(wild.trees + tree::PAPER + 3, Inst::new(top, face(-way) + x, s));
    }
    // The way in: two old ones that have grown together over the road.
    let (gate, d) = along_road(2, 226.0);
    for s in [-1.0f32, 1.0] {
        let c = gate + d.perp() * s * 4.4;
        let g = p.ground(c);
        // They bend towards +X, which here is towards each other.
        let yaw = (d.perp().y * s).atan2(-d.perp().x * s);
        p.lib.place(wild.trees + tree::PAPER + 2, Inst::new(g - Vec3::Y * 0.05, yaw, 1.18));
        p.post(g, 0.44, 6.0);
    }

    // Pages, wherever there are crowns above, thicker beside the road than on it. On the ink they float.
    let cell = 2.7f32;
    let n = (172.0 / cell) as i32;
    for j in -n..=n {
        for i in -n..=n {
            let q = place::PAPERWOOD + (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f())) * cell;
            let d = q.distance(place::PAPERWOOD);
            let thick = smoothstep(172.0, 130.0, d) * lerp(0.30, 0.62, smoothstep(18.0, 40.0, d));
            let (roll, turn, s) = (r.f(), r.f() * TAU, r.range(0.85, 1.25));
            if roll > thick || p.w.terrain.road_near(q.x, q.y) > 0.72 {
                continue;
            }
            let g = p.ground(q);
            let water = p.w.terrain.water(q);
            let kind = if water.is_some() { 1 } else if roll < thick * 0.10 && d > 30.0 { 3 + r.below(2) } else { r.below(3) };
            if water.is_some_and(|y| y - g.y < 0.10) {
                continue;
            }
            let up = p.w.terrain.normal(q.x, q.y);
            let (y, rot) = match water {
                Some(y) => (y - 0.004, Quat::from_rotation_y(turn)),
                None => (g.y, Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(turn)),
            };
            p.lib.place(sheets[kind], Inst::posed(Vec3::new(q.x, y, q.y), rot, s));
        }
    }
    // Quills in the ink, wax at the feet of the trees, fern between them.
    for (a, b, y, _) in &WATERS[1..] {
        for _ in 0..130 {
            let q = Vec2::new(r.range(a.x, b.x), r.range(a.y, b.y));
            let deep = y - p.w.terrain.height(q.x, q.y);
            if (0.05..0.62).contains(&deep) && noise2(q.x / 5.0, q.y / 5.0, 19) > -0.12 {
                p.lib.place(wild.undergrowth + 3, Inst::new(Vec3::new(q.x, y - deep * 0.7 - 0.08, q.y), r.f() * TAU, r.range(0.75, 1.25)));
            }
        }
    }
    let cell = 4.3f32;
    let n = (176.0 / cell) as i32;
    for j in -n..=n {
        for i in -n..=n {
            let q = place::PAPERWOOD + (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f())) * cell;
            let d = q.distance(place::PAPERWOOD);
            let (roll, turn, s) = (r.f(), r.f() * TAU, r.range(0.75, 1.3));
            if !(27.0..176.0).contains(&d) || p.w.terrain.road_near(q.x, q.y) > 0.10 || p.w.terrain.water(q).is_some() {
                continue;
            }
            let m = if roll < 0.34 { wild.undergrowth } else if roll < 0.42 { caps } else { continue };
            p.put(m, q, turn, s);
        }
    }
}

/// Which of the trees near the road stand where, for the planting in `wild.rs`.
pub fn plant(t: &Terrain, wild: &Wild, lib: &mut crate::scene::Library, posts: &mut Vec<Post>) {
    let mut r = Rng::new(909);
    let roads = roads();
    let cell = 6.0f32;
    let n = (196.0 / cell) as i32;
    for j in -n..=n {
        for i in -n..=n {
            let p = place::PAPERWOOD + (Vec2::new(i as f32, j as f32) + Vec2::new(r.f(), r.f()) * 0.84) * cell;
            let wood = t.forest_at(p);
            if !r.chance(wood * 0.92) || p.distance(place::PAPERWOOD) > 196.0 {
                continue;
            }
            let h = t.height(p.x, p.y);
            if t.water(p).is_some() || 1.0 - t.normal(p.x, p.y).y > 0.215 || roads.iter().any(|q| q.distance_squared(p) < 3.4 * 3.4) {
                continue;
            }
            let Some((kind, yaw, s)) = birch(p, &roads, &mut r) else { continue };
            let pos = Vec3::new(p.x, h - 0.05, p.y);
            lib.place(wild.trees + kind, Inst::new(pos, yaw, s).tint(r.range(0.92, 1.06)));
            posts.push(Post { pos, radius: [0.27, 0.32, 0.40, 0.15][(kind - tree::PAPER) as usize] * s, height: 6.0 });
        }
    }
}

/// Pages coming down round whoever looks. Each goes its own way over and over by the clock alone, so that
/// nobody has to remember any of them.
pub(crate) fn fall(w: &World, list: &mut DrawList) {
    let eye = list.view.pos;
    if xz(eye).distance(place::PAPERWOOD) > 215.0 {
        return;
    }
    let Some(&m) = w.moving.get("falling page") else { return };
    const CELL: f32 = 3.6;
    let (cx, cz) = ((eye.x / CELL).floor() as i32, (eye.z / CELL).floor() as i32);
    let t = list.time;
    for j in -8..=8 {
        for i in -8..=8 {
            let (x, z) = (cx + i, cz + j);
            let h = |k: u32| hash01(x, z, 700 + k);
            let p = v2((x as f32 + h(0)) * CELL, (z as f32 + h(1)) * CELL);
            if h(2) > ground::wood(p, 0.0).max(smoothstep(30.0, 20.0, p.distance(place::PAPERWOOD)) * 0.7) * 0.8 {
                continue;
            }
            // Down in about ten seconds, then a while on the ground.
            let (top, long) = (lerp(8.0, 13.0, h(3)), lerp(12.0, 19.0, h(4)));
            let turn = t / long + h(5);
            let (k, n) = (turn.fract(), turn.floor() as i32);
            let air = saturate(k / 0.72);
            let swing = t * lerp(1.5, 2.3, h(6)) + h(7) * TAU;
            let still = smoothstep(1.0, 0.93, air);
            let drift = v2(hash01(n, x, 31) - 0.3, hash01(n, z, 32) - 0.4) * 5.0 * air;
            let q = p + drift + v2(swing.sin(), (swing * 0.7).cos()) * 0.42 * still;
            let foot = w.floor(Vec3::new(q.x, 90.0, q.y)).max(w.terrain.water(q).unwrap_or(-99.0)) + 0.03;
            let rot = Quat::from_rotation_y(h(8) * TAU + t * 0.5 * still) * Quat::from_rotation_z(swing.cos() * 0.85 * still) * Quat::from_rotation_x((swing * 0.7).sin() * 0.5 * still);
            let size = smoothstep(0.0, 0.03, k) * smoothstep(1.0, 0.95, k);
            list.props.push((m, Inst::posed(Vec3::new(q.x, foot + top * (1.0 - air), q.y), rot, 1.05 * size.max(0.01))));
        }
    }
}
