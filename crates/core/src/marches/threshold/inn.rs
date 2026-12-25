//! The Level Best. It is one stone of the great arch, which lies crooked, and in it are the only beds in town
//! that do not. Mother Quince sees to that herself, with a glass tube and a bubble.
//!
//! Its front looks along +Z, with the porch before it; the origin lies on the ground in the middle of the
//! front. Everything one can walk on is level.

use super::parts::*;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// How crooked it lies, in radians.
const TILT: f32 = 0.105;
/// The stone: half its width, height and length, and where its middle is.
const HALF: Vec3 = Vec3::new(5.9, 4.45, 8.0);
const MIDDLE: Vec3 = Vec3::new(0.0, 3.55, -8.0);
/// The inside: half its width, how far it goes back, how thick the front wall is.
const IN: f32 = 4.6;
const BACK: f32 = -10.4;
const SKIN: f32 = 0.85;
/// The floors.
pub const DOWN: f32 = 0.14;
pub const UP: f32 = 3.44;
/// Where the floor upstairs ends and the stairs come up.
const WELL: f32 = 3.0;
const STAIRS: [f32; 2] = [-8.7, -3.5];

/// The door and the windows in the front, which go all the way through.
fn openings() -> [Hole; 6] {
    let see = |x: f32, y: f32, w: f32, h: f32| Hole { fill: Fill::Air, deep: SKIN, ..Hole::window(x, y).size(w, h) };
    [
        Hole { sill: false, head: 0.45, ..see(2.35, DOWN, 1.55, 2.45) },
        see(-0.70, 1.02, 1.35, 1.30),
        see(-3.10, 1.02, 1.35, 1.30),
        // The bed stands under this one.
        see(-2.75, UP + 0.72, 1.75, 1.55),
        see(0.55, UP + 0.86, 1.15, 1.35),
        see(3.75, UP + 0.86, 0.85, 1.35),
    ]
}
/// Towards the street: how far along the side, and how high.
const STREET: [(f32, f32, f32, f32); 5] = [(-2.6, 1.10, 1.15, 1.25), (-6.4, 1.10, 1.15, 1.25), (-3.6, 4.35, 1.05, 1.25), (-7.6, 4.35, 1.05, 1.25), (-12.6, 3.9, 0.9, 1.1)];

/// A corner of the stone, as if it had never been thrown.
fn corner(u: f32, v: f32, w: f32) -> Vec3 {
    MIDDLE + tip(TILT) * (v3(u, v, w) * HALF)
}

/// Wall between two sets of four corners: the four sides of a hole that goes through crooked stone.
fn tunnel(b: &mut Builder, outer: [Vec3; 4], inner: [Vec3; 4]) {
    for k in 0..4 {
        let j = (k + 1) % 4;
        quad_ao(b, [outer[k], inner[k], inner[j], outer[j]], [0.95, 0.6, 0.6, 0.95]);
    }
}

pub fn outside() -> Thing {
    let mut s = Site::new();
    let stone = giant(1.0);
    let cut = 0.035;
    // ---- The stone. The front is upright, only its outline is not.
    let k = 1.0 - cut;
    let front: Vec<Vec2> = [(-k, -k), (k, -k), (k, k), (-k, k)].iter().map(|p| corner(p.0, p.1, 1.0).truncate()).collect();
    let mut bends: Vec<f32> = front.iter().map(|p| p.x).collect();
    bends.sort_by(f32::total_cmp);
    let holes = openings();
    s.b.with(stone);
    pierced(&mut s.b, &bends, 0.0, &|x| between(&front, x)[0], &|x| between(&front, x)[1], &holes);
    for (i, h) in holes.iter().enumerate() {
        fitted(&mut s, h, lime(LIME));
        if i > 0 {
            glazing(&mut s.b, h, -0.26, 5.6, CREAM);
            let b = &mut s.b;
            b.with(lime(LIME));
            // A white frame round each, dead level, which is how one notices.
            for e in [-1.0f32, 1.0] {
                b.cube(v3(h.x + e * (h.w * 0.5 + 0.09), h.y + h.h * 0.5, 0.02), v3(0.09, h.h * 0.5 + 0.18, 0.05), 0.0);
                b.cube(v3(h.x, h.y + h.h * 0.5 + e * (h.h * 0.5 + 0.09), 0.02), v3(h.w * 0.5, 0.09, 0.05), 0.0);
            }
        }
    }
    // The four other sides one can see, and the edges between them, where a hundred years have been at it.
    let face = |b: &mut Builder, p: [Vec3; 4], tone: f32| {
        b.with(giant(tone));
        b.quad(p[0], p[1], p[2], p[3]);
    };
    let b = &mut s.b;
    face(b, [corner(1.0, -k, k), corner(1.0, -k, -k), corner(1.0, k, -k), corner(1.0, k, k)], 0.98);
    face(b, [corner(-k, 1.0, k), corner(k, 1.0, k), corner(k, 1.0, -k), corner(-k, 1.0, -k)], 1.04);
    face(b, [corner(k, -k, -1.0), corner(-k, -k, -1.0), corner(-k, k, -1.0), corner(k, k, -1.0)], 0.94);
    face(b, [corner(-k, k, 1.0), corner(k, k, 1.0), corner(k, 1.0, k), corner(-k, 1.0, k)], 1.10);
    face(b, [corner(k, -k, 1.0), corner(1.0, -k, k), corner(1.0, k, k), corner(k, k, 1.0)], 1.08);
    face(b, [corner(-1.0, -k, k), corner(-k, -k, 1.0), corner(-k, k, 1.0), corner(-1.0, k, k)], 1.08);
    face(b, [corner(1.0, k, k), corner(1.0, k, -k), corner(k, 1.0, -k), corner(k, 1.0, k)], 1.10);
    face(b, [corner(-1.0, k, -k), corner(-1.0, k, k), corner(-k, 1.0, k), corner(-k, 1.0, -k)], 1.10);
    b.with(giant(1.12));
    b.tri3(corner(-k, k, 1.0), corner(-k, 1.0, k), corner(-1.0, k, k));
    b.tri3(corner(k, k, 1.0), corner(1.0, k, k), corner(k, 1.0, k));
    // Towards the street it leans over the people who go by.
    let foot = corner(-1.0, -1.0, 0.0);
    let long = HALF.z * k;
    s.b.at(v3(foot.x, foot.y, MIDDLE.z), tip(TILT) * turn(-PI * 0.5));
    let side: Vec<Hole> = STREET.iter().map(|h| Hole { fill: Fill::Air, deep: 0.02, ..Hole::window(h.0 - MIDDLE.z, h.1 - foot.y).size(h.2, h.3) }).collect();
    s.b.with(giant(0.99));
    let (lo, hi) = (HALF.y * cut, HALF.y * (2.0 - cut));
    pierced(&mut s.b, &[-long, long], -foot.y, &|_| lo, &|_| hi, &side);
    for h in &side {
        glazing(&mut s.b, h, -0.26, 5.0, CREAM);
        s.b.with(lime(LIME));
        for e in [-1.0f32, 1.0] {
            s.b.cube(v3(h.x + e * (h.w * 0.5 + 0.09), h.y + h.h * 0.5, 0.02), v3(0.09, h.h * 0.5 + 0.18, 0.05), 0.0);
            s.b.cube(v3(h.x, h.y + h.h * 0.5 + e * (h.h * 0.5 + 0.09), 0.02), v3(h.w * 0.5, 0.09, 0.05), 0.0);
        }
    }
    for h in &side[..4] {
        s.flower_box(v3(h.x, h.y - 0.10, 0.14), h.w * 1.1, 7);
    }
    let out: Vec<[Vec3; 4]> = side.iter().map(|h| [(-0.5f32, 0.0f32), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)].map(|(x, y)| s.here(v3(h.x + x * h.w, h.y + y * h.h, 0.0)))).collect();
    s.b.pop();
    // Those, too, go all the way through.
    s.b.with(lime(LIME));
    for (o, h) in out.iter().zip(&STREET[..4]) {
        let inner = [(-0.5f32, 0.0f32), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)].map(|(z, y)| v3(-IN, h.1 + y * h.3, h.0 + z * h.2));
        tunnel(&mut s.b, *o, inner);
    }

    // ---- The porch, level.
    let b = &mut s.b;
    let (x0, x1, z1) = (-5.3, 4.6, 3.1);
    b.with(plank_mat(PLANK));
    b.cube(v3((x0 + x1) * 0.5, DOWN - 0.06, z1 * 0.5), v3((x1 - x0) * 0.5, 0.06, z1 * 0.5), 0.0);
    b.with(stone_mat(BONE));
    b.cube(v3((x0 + x1) * 0.5, -0.25, z1 * 0.5), v3((x1 - x0) * 0.5 - 0.1, 0.32, z1 * 0.5 - 0.1), 0.0);
    b.with(beam_mat(POST));
    let posts = [x0 + 0.12, -2.05, 1.10, x1 - 0.12];
    for x in posts {
        b.timber(v3(x, DOWN, z1 - 0.14), v3(x, 2.92, z1 - 0.14), 0.17);
        for e in [-1.0f32, 1.0] {
            if (x + e * 0.6) > x0 && (x + e * 0.6) < x1 {
                b.timber(v3(x, 2.25, z1 - 0.14), v3(x + e * 0.62, 2.85, z1 - 0.14), 0.10);
            }
        }
    }
    b.timber(v3(x0 - 0.25, 2.98, z1 - 0.14), v3(x1 + 0.25, 2.98, z1 - 0.14), 0.19);
    for i in 0..9 {
        let x = lerp(x0, x1, i as f32 / 8.0);
        b.beam(v3(x, 3.02, z1 + 0.22), v3(x, 3.58, -0.05), 0.10, 0.12, Vec3::Y, 0.0);
    }
    // Tiles, in four rows.
    let (low, high) = (v2(z1 + 0.42, 3.04), v2(-0.02, 3.72));
    for i in 0..4 {
        let (p, q) = (low.lerp(high, i as f32 / 4.0), low.lerp(high, (i + 1) as f32 / 4.0));
        let n = v3(0.0, low.x - high.x, high.y - low.y).normalize();
        let l = low.distance(high);
        b.with(Mat::hex(0xc9654a, layer::ROOF, 0.85).tint(1.5));
        let id = [(x0 - 0.3, p, 0.0f32, 0.05f32), (x1 + 0.3, p, 0.0, 0.05), (x1 + 0.3, q, 1.0, 0.0), (x0 - 0.3, q, 1.0, 0.0)].map(|(x, w, t, up)| b.vert(v3(x, w.y + 0.09 + up, w.x), n, v2(x, (i as f32 + t) * l * 0.25)));
        b.quad_idx(id[0], id[1], id[2], id[3]);
        b.with(dab(0x7a3a2a));
        let y = p.y + if i == 0 { 0.0 } else { 0.09 };
        b.quad(v3(x0 - 0.3, y, p.x), v3(x1 + 0.3, y, p.x), v3(x1 + 0.3, p.y + 0.14, p.x), v3(x0 - 0.3, p.y + 0.14, p.x));
    }
    b.with(plank_mat(POST));
    quad_ao(b, [v3(x1 + 0.3, low.y, low.x), v3(x0 - 0.3, low.y, low.x), v3(x0 - 0.3, high.y, high.x), v3(x1 + 0.3, high.y, high.x)], [0.85, 0.85, 0.5, 0.5]);
    for w in [(posts[0], posts[1]), (posts[1], posts[2])] {
        railing(b, v3(w.0 + 0.1, DOWN, z1 - 0.14), v3(w.1 - 0.1, DOWN, z1 - 0.14), 0.86);
    }
    railing(b, v3(x0 + 0.12, DOWN, z1 - 0.14), v3(x0 + 0.12, DOWN, 0.25), 0.86);
    // Two steps down to the square.
    b.with(stone_mat(BONE));
    b.cube(v3(2.8, -0.02, z1 + 0.26), v3(1.55, 0.09, 0.30), 0.02);
    // A bench under the windows, a barrel with a lid, pots.
    b.with(plank_mat(PLANK));
    b.cube(v3(-1.9, DOWN + 0.46, 0.36), v3(1.5, 0.035, 0.20), 0.0);
    b.cube(v3(-1.9, DOWN + 0.84, 0.12), v3(1.5, 0.16, 0.025), 0.0);
    b.with(beam_mat(POST));
    for x in [-3.2f32, -1.9, -0.6] {
        b.cube(v3(x, DOWN + 0.22, 0.34), v3(0.05, 0.22, 0.17), 0.0);
    }
    s.pot(v3(1.15, DOWN, 0.44), 0.46, 2, 201);
    s.pot(v3(3.62, DOWN, 0.44), 0.46, 2, 202);
    s.pot(v3(4.2, DOWN, 1.35), 0.38, 1, 203);
    s.pot(v3(-4.85, DOWN, 0.5), 0.48, 0, 204);
    s.pot(v3(0.7, -0.02, z1 + 0.45), 0.42, 1, 205);
    s.pot(v3(4.75, -0.02, z1 + 0.35), 0.50, 0, 206);

    // ---- The light over the steps. Somebody once crossed the square under arrows because it had gone out.
    let b = &mut s.b;
    b.with(iron());
    b.beam(v3(2.8, 2.90, z1 - 0.05), v3(2.8, 2.96, z1 + 0.62), 0.05, 0.05, Vec3::Y, 0.0);
    b.tube(&[v3(2.8, 2.45, z1 - 0.10), v3(2.8, 2.62, z1 + 0.22), v3(2.8, 2.90, z1 + 0.40)], &[0.02; 3], 5, 1.0, Vec3::X, true);
    b.at(v3(2.8, 2.94, z1 + 0.56), Quat::IDENTITY);
    porch_light(b);
    b.pop();
    s.shine(v3(2.8, 2.35, z1 + 0.62), 13.0, 22.0);

    // ---- What it is called: a level as long as a man, and the only thing on it that is level is the name.
    let b = &mut s.b;
    b.at(v3(-1.35, 4.02, z1 + 0.48), Quat::IDENTITY);
    b.with(iron());
    for x in [-1.55f32, 1.55] {
        b.beam(v3(x, -0.86, 0.0), v3(x, -0.40, 0.0), 0.05, 0.05, Vec3::Z, 0.0);
        b.beam(v3(x, 0.0, -0.10), v3(x, -0.90, -0.42), 0.05, 0.05, Vec3::Y, 0.0);
    }
    board(b, &["THE LEVEL BEST"], 0.36, 0x4a3226, 0xffdf9a);
    b.at(v3(0.0, 0.62, 0.0), tip(TILT));
    level(b, 1.62);
    b.pop();
    b.pop();

    // ---- On top it is level again: sheets, chimneys, a tent for those who snore.
    let b = &mut s.b;
    let y = 8.95;
    b.with(plank_mat(PLANK));
    b.cube(v3(0.0, y, -7.2), v3(5.2, 0.05, 6.4), 0.0);
    b.with(beam_mat(POST));
    for x in [-5.0f32, -2.5, 0.0, 2.5, 5.0] {
        let h = y - (corner(x / HALF.x, 1.0, 0.0).y - 0.2);
        for z in [-1.0f32, -4.2, -7.4, -10.6, -13.4] {
            if h > 0.1 {
                b.timber(v3(x, y - h, z), v3(x, y, z), 0.14);
            }
        }
        b.timber(v3(x, y - 0.11, -13.6), v3(x, y - 0.11, -0.7), 0.12);
    }
    railing(b, v3(-5.1, y + 0.05, -0.85), v3(5.1, y + 0.05, -0.85), 0.92);
    railing(b, v3(-5.1, y + 0.05, -0.85), v3(-5.1, y + 0.05, -13.4), 0.92);
    railing(b, v3(5.1, y + 0.05, -13.4), v3(5.1, y + 0.05, -0.85), 0.92);
    for (x, z) in [(-4.4f32, -1.6f32), (4.4, -1.6), (-4.4, -5.6), (4.4, -5.6)] {
        b.with(beam_mat(POST));
        b.timber(v3(x, y, z), v3(x, y + 2.35, z), 0.12);
    }
    for (i, z) in [-1.6f32, -3.6, -5.6].into_iter().enumerate() {
        sheets(b, v3(-4.4, y + 2.25, z), v3(4.4, y + 2.25, z), 4, 40 + i as u64);
    }
    s.pot(v3(-4.4, y + 0.05, -2.6), 0.44, 1, 211);
    s.pot(v3(4.5, y + 0.05, -3.2), 0.50, 2, 212);
    // The room at the back belongs to her, and nobody has ever been in there.
    let hers = [Hole::window(-0.95, 0.85).round().size(0.8, 1.3), Hole::door(0.85, BRICK).size(0.92, 1.95)];
    volume(&mut s, v3(-1.6, y, -10.9), &Volume { w: 4.6, d: 3.9, h: 2.5, rim: 0.40, foot: 0.0, wall: lime(LIME), holes: [&hers, &[Hole::window(0.0, 0.9)], &[Hole::window(0.0, 0.9)], &[Hole::window(0.0, 0.9)]], ..Default::default() });
    chimney(&mut s, v3(2.6, y, -10.2), 1.25, 213);
    chimney(&mut s, v3(3.9, y, -11.6), 1.05, 214);
    chimney(&mut s, v3(-2.9, y + 2.5, -11.9), 0.8, 215);
    s.blaze(&[(4.9, 0.7, 0.6, 0.55), (5.1, 1.5, 0.45, 0.58), (5.0, 2.4, 0.35, 0.60), (5.2, 3.3, 0.25, 0.58), (5.3, 4.2, 0.15, 0.52), (4.7, 3.7, 0.3, 0.46), (5.45, 5.0, 0.1, 0.42), (5.3, 2.8, -0.7, 0.6), (5.45, 3.7, -0.9, 0.52)], 216);

    // ---- What stops one.
    let whole = 5.0;
    s.block(v3(-5.6, 3.5, -8.0), v3(1.0, whole, 8.05));
    s.block(v3(5.5, 3.5, -8.0), v3(0.9, whole, 8.05));
    s.block(v3(0.0, 3.5, (BACK - 16.0) * 0.5), v3(5.6, whole, (16.0 + BACK) * 0.5));
    let door = openings()[0];
    let (a, c) = (door.x - door.w * 0.5, door.x + door.w * 0.5);
    s.block(v3((a - 5.6) * 0.5, 3.5, -SKIN * 0.5), v3((a + 5.6) * 0.5, whole, SKIN * 0.5));
    s.block(v3((c + 5.6) * 0.5, 3.5, -SKIN * 0.5), v3((5.6 - c) * 0.5, whole, SKIN * 0.5));
    s.block(v3(door.x, 5.6, -SKIN * 0.5), v3(door.w * 0.5, 2.9, SKIN * 0.5));
    // The roof keeps the lens inside.
    s.block(v3(0.0, 7.7, BACK * 0.5), v3(IN, 0.95, -BACK * 0.5));
    s.walk(v3((x0 + x1) * 0.5, DOWN, z1), v3((x0 + x1) * 0.5, DOWN, -0.05), (x1 - x0) * 0.5);
    s.block(v3((x0 + posts[2]) * 0.5, 0.5, z1 - 0.14), v3((posts[2] - x0) * 0.5, 0.6, 0.07));
    s.block(v3(x0 + 0.12, 0.5, z1 * 0.5), v3(0.07, 0.6, z1 * 0.5 - 0.1));
    s.block(v3(x1 - 0.12, 1.4, z1 - 0.14), v3(0.10, 1.5, 0.10));
    s.block(v3(-1.9, 0.4, 0.34), v3(1.55, 0.3, 0.22));
    s.finish("the level best", 1500.0)
}

/// The oldest lantern in town: glass in lead, a hat of copper, and it has been polished every day.
fn porch_light(b: &mut Builder) {
    b.with(Mat { metal: 1.0, ..Mat::hex(0xb8794a, layer::METAL, 0.4) });
    b.lathe(&[(0.0, -0.20), (0.24, -0.19), (0.24, -0.15), (0.13, -0.05), (0.05, -0.02), (0.05, 0.0)], 8, true);
    b.with(iron());
    b.lathe(&[(0.0, -0.76), (0.10, -0.74), (0.17, -0.66), (0.17, -0.63), (0.0, -0.63)], 8, true);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let p = v3(a.cos(), 0.0, a.sin());
        b.beam(p * 0.155 - Vec3::Y * 0.64, p * 0.215 - Vec3::Y * 0.19, 0.022, 0.022, p, 0.0);
    }
    b.with(glow(0xffd58e, 9.0));
    b.lathe(&[(0.140, -0.64), (0.200, -0.19)], 8, true);
}

/// A carpenter's level, `half` to either side: the bubble sits where one would expect it.
fn level(b: &mut Builder, half: f32) {
    b.with(beam_mat(0x8a5a34));
    b.cube(Vec3::ZERO, v3(half, 0.19, 0.075), 0.02);
    b.with(brass());
    for e in [-1.0f32, 1.0] {
        b.cube(v3(e * (half - 0.03), 0.0, 0.0), v3(0.05, 0.205, 0.085), 0.01);
        b.cube(v3(e * 0.46, 0.0, 0.055), v3(0.035, 0.13, 0.05), 0.01);
    }
    b.with(Mat { emissive: 0.5, ..Mat::hex(0xb9e07a, layer::NONE, 0.15) });
    b.cylinder(v3(-0.44, 0.0, 0.075), v3(0.44, 0.0, 0.075), 0.085, 0.085, 10, true);
    b.with(Mat { emissive: 1.1, ..Mat::hex(0xfaffe0, layer::NONE, 0.1) });
    b.blob(2, |d| v3(0.26, 0.018, 0.092) + d * v3(0.13, 0.066, 0.072));
    b.with(dab(INK));
    for e in [-1.0f32, 1.0] {
        b.cylinder(v3(e * 0.12 - 0.008, 0.0, 0.075), v3(e * 0.12 + 0.008, 0.0, 0.075), 0.089, 0.089, 10, true);
    }
}

/// Bed sheets between two posts, `n` of them.
fn sheets(b: &mut Builder, p: Vec3, q: Vec3, n: usize, seed: u64) {
    let mut r = Rng::new(seed);
    b.with(dab(ROPE));
    let sag = 0.12;
    rope(b, p, q, sag, 0.014);
    let long = p.distance(q);
    let d = (q - p) / long;
    let out = d.cross(Vec3::Y).normalize();
    let w = (long - 0.8) / n as f32;
    for i in 0..n {
        let (x0, x1) = (0.4 + w * i as f32 + 0.05, 0.4 + w * (i + 1) as f32 - 0.05);
        let l = r.range(1.45, 1.85);
        let blow = r.range(0.10, 0.34);
        let phase = r.f() * 6.0;
        let at = |u: f32, v: f32| {
            let x = lerp(x0, x1, u);
            let t = x / long;
            p + d * x - Vec3::Y * (sag * 4.0 * t * (1.0 - t) + l * v) + out * (blow * v * v + 0.06 * v * (u * 9.0 + phase).sin())
        };
        b.with(sailcloth(*r.pick(&[0xfffaf0, 0xfffaf0, 0xf6ecd8, 0xdfe6f4])));
        let (nu, nv) = (6, 4);
        for a in 0..nu {
            for c in 0..nv {
                let (u0, u1, v0, v1) = (a as f32 / nu as f32, (a + 1) as f32 / nu as f32, c as f32 / nv as f32, (c + 1) as f32 / nv as f32);
                let f = |u: f32, v: f32| (at(u + 0.02, v) - at(u - 0.02, v)).cross(at(u, v - 0.02) - at(u, v + 0.02)).normalize();
                for side in [1.0f32, -1.0] {
                    b.ao = if side > 0.0 { 1.0 } else { 0.85 };
                    let id = [(u0, v1), (u1, v1), (u1, v0), (u0, v0)].map(|(u, v)| {
                        let n = f(u, v) * side;
                        let id = b.vert(at(u, v) + n * 0.005, n, v2(u, v));
                        b.mesh.verts[id as usize].normal[3] = snorm16(v * 0.32);
                        id
                    });
                    if side > 0.0 { b.quad_idx(id[0], id[1], id[2], id[3]) } else { b.quad_idx(id[3], id[2], id[1], id[0]) }
                }
            }
        }
        b.ao = 1.0;
    }
}

// ---------------------------------------------------------------- Inside

/// Where things are in there, for whoever has something to say about them.
pub const BED: Vec3 = Vec3::new(-2.75, UP, -1.95);
pub const BESIDE: Vec3 = Vec3::new(-1.35, UP, -2.15);
pub const COUNTER: Vec3 = Vec3::new(-2.6, DOWN, -5.6);
pub const HOOKS: Vec3 = Vec3::new(-IN, DOWN, -5.4);
pub const FOOT_OF_STAIRS: Vec3 = Vec3::new(3.85, DOWN, -2.6);

/// The two rooms: one to eat in, and above it one to sleep in.
pub fn inside() -> Thing {
    let mut s = Site::new();
    let white = lime(0xf0e4cd);
    let all = openings();
    let rooms = [(DOWN, UP - 0.16), (UP, 6.75)];
    for (k, (y0, y1)) in rooms.into_iter().enumerate() {
        let here: Vec<Hole> = all.iter().filter(|h| h.y >= y0 - 0.01 && h.y < y1).map(|h| Hole { x: -h.x, ..*h }).collect();
        let b = &mut s.b;
        b.ao = 0.88;
        b.with(white);
        b.at(Vec3::NEG_Z * SKIN, turn(PI));
        pierced(b, &[-IN, IN], y0, &|_| y0, &|_| y1, &here);
        b.pop();
        let long = (-SKIN - BACK) * 0.5;
        let mid = (BACK - SKIN) * 0.5;
        let street: Vec<Hole> = STREET[..4].iter().filter(|h| h.1 > y0 && h.1 < y1).map(|h| Hole { fill: Fill::Air, ..Hole::window(mid - h.0, h.1).size(h.2, h.3) }).collect();
        b.at(v3(-IN, 0.0, mid), turn(PI * 0.5));
        pierced(b, &[-long, long], y0, &|_| y0, &|_| y1, &street);
        b.pop();
        b.at(v3(IN, 0.0, mid), turn(-PI * 0.5));
        pierced(b, &[-long, long], y0, &|_| y0, &|_| y1, &[]);
        b.pop();
        b.at(Vec3::Z * BACK, Quat::IDENTITY);
        pierced(b, &[-IN, IN], y0, &|_| y0, &|_| y1, &[]);
        b.pop();
        // The ceiling, which one only sees from below.
        b.with(plank_mat(0xc09a6c));
        let x = if k == 0 { WELL } else { IN };
        quad_ao(b, [v3(-IN, y1, BACK), v3(x, y1, BACK), v3(x, y1, -SKIN), v3(-IN, y1, -SKIN)], [0.7; 4]);
        b.with(beam_mat(POST));
        for i in 0..7 {
            let z = lerp(-1.5, BACK + 0.6, i as f32 / 6.0);
            b.beam(v3(-IN, y1 - 0.09, z), v3(x, y1 - 0.09, z), 0.16, 0.18, Vec3::Y, 0.012);
        }
        b.with(beam_mat(0x8a6446));
        for (p, q) in [(v3(-IN, y0, -SKIN - 0.02), v3(IN, y0, -SKIN - 0.02)), (v3(-IN + 0.02, y0, -SKIN), v3(-IN + 0.02, y0, BACK)), (v3(IN - 0.02, y0, -SKIN), v3(IN - 0.02, y0, BACK)), (v3(-IN, y0, BACK + 0.02), v3(IN, y0, BACK + 0.02))] {
            let up = Vec3::Y * 0.10;
            if k == 1 || (p.z + q.z).abs() > 2.0 * SKIN + 0.1 {
                b.beam(p + up, q + up, 0.05, 0.20, Vec3::Y, 0.0);
            } else {
                b.beam(p + up, v3(all[0].x - all[0].w * 0.5, p.y, p.z) + up, 0.05, 0.20, Vec3::Y, 0.0);
            }
        }
        b.ao = 1.0;
    }
    let b = &mut s.b;
    // Floors.
    b.with(plank_mat(0xb48a5e));
    b.quad(v3(-IN, DOWN, -0.02), v3(IN, DOWN, -0.02), v3(IN, DOWN, BACK), v3(-IN, DOWN, BACK));
    b.quad(v3(-IN, UP, -SKIN), v3(WELL, UP, -SKIN), v3(WELL, UP, BACK), v3(-IN, UP, BACK));
    b.quad(v3(WELL, UP, STAIRS[0]), v3(IN, UP, STAIRS[0]), v3(IN, UP, BACK), v3(WELL, UP, BACK));
    b.with(beam_mat(POST));
    b.beam(v3(WELL, UP - 0.09, -SKIN), v3(WELL, UP - 0.09, STAIRS[0]), 0.10, 0.20, Vec3::Y, 0.0);
    b.beam(v3(WELL, UP - 0.09, STAIRS[0]), v3(IN, UP - 0.09, STAIRS[0]), 0.10, 0.20, Vec3::Y, 0.0);
    railing(b, v3(WELL, UP, -SKIN - 0.05), v3(WELL, UP, STAIRS[0] + 0.1), 0.95);
    s.walk(v3(0.0, DOWN, 0.02), v3(0.0, DOWN, BACK), IN);
    s.walk(v3((WELL - IN) * 0.5, UP, -SKIN), v3((WELL - IN) * 0.5, UP, BACK), (WELL + IN) * 0.5);
    s.walk(v3((WELL + IN) * 0.5, UP, STAIRS[0]), v3((WELL + IN) * 0.5, UP, BACK), (IN - WELL) * 0.5);
    s.block(v3((WELL - IN) * 0.5, UP - 0.16, (BACK - SKIN) * 0.5), v3((WELL + IN) * 0.5, 0.17, (-SKIN - BACK) * 0.5));
    s.block(v3(WELL, UP + 0.5, (STAIRS[0] - SKIN) * 0.5), v3(0.06, 0.55, (-SKIN - STAIRS[0]) * 0.5));
    stairs(&mut s);
    bar(&mut s);
    // ---- Upstairs: five beds, and yours is the one by the window, so that the others can sleep.
    bed(&mut s, BED, turn(0.0), [CREAM, INDIGO, BRICK], 1);
    for (i, z) in [-5.2f32, -7.6].into_iter().enumerate() {
        bed(&mut s, v3(-3.35, UP, z), turn(PI * 0.5), [[BRICK, CREAM, OCHRE], [INDIGO, CREAM, 0x9fb4d8]][i], 2 + i as u64);
    }
    for (i, x) in [-0.9f32, 1.5].into_iter().enumerate() {
        bed(&mut s, v3(x, UP, BACK + 1.25), turn(PI), [[OCHRE, CREAM, BRICK], [CREAM, 0x9fb4d8, INDIGO]][i], 4 + i as u64);
    }
    let b = &mut s.b;
    // A curtain that can be drawn round the first one.
    b.with(iron());
    b.beam(v3(-4.55, UP + 2.35, -3.55), v3(-0.5, UP + 2.35, -3.55), 0.03, 0.03, Vec3::Y, 0.0);
    b.with(sailcloth(INDIGO));
    for i in 0..7 {
        let x = -4.5 + 0.13 * i as f32;
        let z = -3.55 + if i % 2 == 0 { 0.05 } else { -0.05 };
        let (p, q) = (v3(x, UP + 0.12, z), v3(x + 0.13, UP + 0.12, -7.10 - z));
        let up = Vec3::Y * 2.2;
        b.quad(p, q, q + up, p + up);
        b.quad(q, p, p + up, q + up);
    }
    rug(b, v3(-0.7, UP + 0.012, -3.1), 1.25, 0.85, [BRICK, CREAM, INDIGO]);
    // Beside the bed: a stool, a candle, and somebody has put water there.
    stool(b, v3(-1.45, UP, -1.35), 0.24, 0.50);
    s.b.at(v3(-1.50, UP + 0.50, -1.32), Quat::IDENTITY);
    candle(&mut s.b);
    s.b.pop();
    s.b.with(dab(0x8fb0c8));
    s.b.at(v3(-1.34, UP + 0.50, -1.44), Quat::IDENTITY);
    s.b.lathe(&[(0.05, 0.0), (0.065, 0.10), (0.045, 0.16), (0.05, 0.19), (0.035, 0.19), (0.03, 0.14)], 10, false);
    s.b.pop();
    s.shine(v3(-1.50, UP + 0.80, -1.35), 5.0, 3.6);
    s.shine(v3(-1.0, UP + 2.2, -6.2), 7.0, 6.0);
    s.b.at(v3(-1.0, UP + 3.1, -6.2), Quat::IDENTITY);
    s.b.with(dab(INK));
    s.b.beam(Vec3::ZERO, Vec3::NEG_Y * 0.5, 0.012, 0.012, Vec3::X, 0.0);
    s.b.at(Vec3::NEG_Y * 0.5, Quat::IDENTITY);
    lantern(&mut s.b, 0.46, 6.0);
    s.b.pop();
    s.b.pop();
    s.finish("inside the level best", 70.0)
}

/// A stool with three legs.
fn stool(b: &mut Builder, at: Vec3, r: f32, h: f32) {
    b.at(at, Quat::IDENTITY);
    b.with(plank_mat(PLANK));
    b.lathe(&[(0.0, h - 0.05), (r * 0.92, h - 0.05), (r, h - 0.03), (r, h), (0.0, h)], 12, true);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.4;
        let d = v3(a.cos(), 0.0, a.sin());
        b.beam(d * r * 0.95, d * r * 0.55 + Vec3::Y * (h - 0.04), 0.05, 0.05, d, 0.0);
    }
    b.pop();
}

fn candle(b: &mut Builder) {
    b.with(brass());
    b.lathe(&[(0.0, 0.0), (0.075, 0.0), (0.075, 0.014), (0.022, 0.018), (0.022, 0.045), (0.0, 0.045)], 10, true);
    b.with(dab(0xfff3d8));
    b.cylinder(v3(0.0, 0.04, 0.0), v3(0.0, 0.17, 0.0), 0.019, 0.017, 8, true);
    b.with(glow(0xffb84a, 9.0));
    b.tuft(v3(0.0, 0.175, 0.0), Vec3::Y, Vec3::Z, 0.055, 0.012, 0.0);
}

fn rug(b: &mut Builder, at: Vec3, x: f32, z: f32, c: [u32; 3]) {
    for (k, (s, colour)) in [(1.0f32, c[0]), (0.86, c[1]), (0.74, c[0]), (0.40, c[2])].into_iter().enumerate() {
        b.with(Mat::hex(colour, layer::CLOTH, 0.95).tint(1.2));
        let (x, z, y) = (x * s, z * s, k as f32 * 0.004);
        b.quad(at + v3(-x, y, z), at + v3(x, y, z), at + v3(x, y, -z), at + v3(-x, y, -z));
    }
}

/// A bed with its foot along -Z and its head at +Z, and a glass tube in the headboard to prove it.
fn bed(s: &mut Site, at: Vec3, rot: Quat, quilt: [u32; 3], seed: u64) {
    let mut r = Rng::new(seed);
    s.b.at(at, rot);
    let b = &mut s.b;
    let (w, l) = (0.56, 1.02);
    b.with(plank_mat(0x8a5f3e));
    b.cube(v3(0.0, 0.62, l + 0.03), v3(w + 0.05, 0.50, 0.04), 0.015);
    b.cube(v3(0.0, 0.42, -l - 0.03), v3(w + 0.05, 0.28, 0.035), 0.015);
    for e in [-1.0f32, 1.0] {
        b.cube(v3(e * (w + 0.02), 0.34, 0.0), v3(0.03, 0.10, l), 0.0);
    }
    b.with(beam_mat(POST));
    for (x, z, h) in [(-1.0f32, 1.0f32, 0.60f32), (1.0, 1.0, 0.60), (-1.0, -1.0, 0.36), (1.0, -1.0, 0.36)] {
        b.cube(v3(x * (w + 0.05), h, z * (l + 0.03)), v3(0.045, h, 0.045), 0.012);
        b.blob(1, |d| v3(x * (w + 0.05), h * 2.0 + 0.04, z * (l + 0.03)) + d * 0.055);
    }
    // The level.
    b.with(brass());
    b.cube(v3(0.0, 0.98, l - 0.02), v3(0.13, 0.035, 0.02), 0.0);
    b.with(Mat { emissive: 0.4, ..Mat::hex(0xb9e07a, layer::NONE, 0.15) });
    b.cube(v3(0.0, 0.98, l - 0.042), v3(0.09, 0.016, 0.01), 0.0);
    b.with(dab(0xfaffe0));
    b.cube(v3(0.0, 0.982, l - 0.054), v3(0.022, 0.012, 0.004), 0.0);
    b.with(dab(0xf7efdd));
    b.cube(v3(0.0, 0.47, 0.0), v3(w - 0.01, 0.09, l - 0.02), 0.04);
    b.with(dab(0xfffaf0));
    b.blob(2, |d| v3(0.0, 0.62, l - 0.26) + v3(d.x.signum() * d.x.abs().powf(0.6) * 0.38, d.y * 0.085, d.z.signum() * d.z.abs().powf(0.6) * 0.20));
    // A quilt of squares, thrown back at one corner by whoever got up last.
    let (nx, nz) = (6, 8);
    let up = |u: f32, v: f32| {
        let x = (u - 0.5) * (w * 2.0 + 0.30);
        let z = lerp(-l + 0.02, l - 0.52, v);
        let over = ((x.abs() - w) / 0.10).max(0.0);
        v3(x.clamp(-w - 0.045, w + 0.045), 0.605 + 0.02 * ((u * 14.0 + seed as f32).sin() + (v * 17.0).cos()) - (over * 0.26).min(0.34), z)
    };
    for i in 0..nx {
        for j in 0..nz {
            let c = quilt[(i + j * 2 + r.below(2)) % 3];
            b.with(Mat::hex(c, layer::CLOTH, 0.95).tint(1.2 * r.range(0.92, 1.05)));
            let (u0, u1, v0, v1) = (i as f32 / nx as f32, (i + 1) as f32 / nx as f32, j as f32 / nz as f32, (j + 1) as f32 / nz as f32);
            b.quad(up(u0, v0), up(u0, v1), up(u1, v1), up(u1, v0));
        }
    }
    b.with(dab(0xfffaf0));
    b.cube(v3(0.0, 0.615, l - 0.50), v3(w + 0.03, 0.022, 0.09), 0.015);
    s.b.pop();
    s.b.at(at, rot);
    s.block(v3(0.0, 0.3, 0.0), v3(w + 0.08, 0.5, l + 0.06));
    s.b.pop();
}

/// Down along the wall towards the door, so that whoever comes from bed sees the daylight first.
fn stairs(s: &mut Site) {
    let [top, foot] = STAIRS;
    let x = (WELL + IN) * 0.5 + 0.02;
    let half = (IN - WELL) * 0.5 - 0.08;
    let n = 17;
    let b = &mut s.b;
    let at = |t: f32| v3(x, lerp(DOWN, UP, t), lerp(foot, top, t));
    for i in 0..n {
        let c = at((i as f32 + 0.5) / n as f32);
        b.with(plank_mat(0xb48a5e));
        b.cube(c + v3(0.0, 0.065, 0.02), v3(half, 0.025, 0.19), 0.0);
        b.with(plank_mat(0x9a7048));
        b.cube(c + v3(0.0, -0.04, -0.13), v3(half, 0.10, 0.012), 0.0);
    }
    b.with(beam_mat(POST));
    for e in [-1.0f32, 1.0] {
        b.beam(at(0.0) + v3(e * half, -0.02, 0.1), at(1.0) + v3(e * half, -0.02, 0.0), 0.06, 0.34, Vec3::Y, 0.0);
    }
    let rail = v3(-half - 0.02, 0.0, 0.0);
    b.beam(at(0.02) + rail + Vec3::Y * 0.98, at(0.86) + rail + Vec3::Y * 0.98, 0.07, 0.07, Vec3::Y, 0.01);
    for i in 0..8 {
        let p = at(0.02 + 0.12 * i as f32) + rail;
        b.beam(p, p + Vec3::Y * 0.98, 0.05, 0.05, Vec3::Z, 0.0);
    }
    b.cube(at(0.0) + rail + v3(0.0, 0.58, 0.12), v3(0.06, 0.60, 0.06), 0.015);
    s.walk(at(1.0) + Vec3::Y * 0.02, at(0.0) + Vec3::Y * 0.02, half + 0.10);
    for k in 0..5 {
        let (a, c) = (at(k as f32 / 5.0), at((k + 1) as f32 / 5.0));
        let h = a.y + 0.12;
        s.block(v3(x, h * 0.5 - 0.3, (a.z + c.z) * 0.5), v3(half + 0.06, h * 0.5 + 0.3, (a.z - c.z) * 0.5));
    }
}

/// The room downstairs: the counter, the board with the keys, the fire, two tables.
fn bar(s: &mut Site) {
    let b = &mut s.b;
    let y = DOWN;
    // The counter stands so that she sees the door and the stairs at once.
    let (x0, x1, z) = (-3.4, -0.6, -4.75);
    b.with(plank_mat(0x8a5f3e));
    b.cube(v3((x0 + x1) * 0.5, y + 0.52, z), v3((x1 - x0) * 0.5, 0.50, 0.26), 0.0);
    b.cube(v3(x1 - 0.24, y + 0.52, z - 0.95), v3(0.24, 0.50, 0.75), 0.0);
    b.with(plank_mat(0xb98a5c));
    b.cube(v3((x0 + x1) * 0.5 + 0.02, y + 1.06, z), v3((x1 - x0) * 0.5 + 0.10, 0.04, 0.36), 0.015);
    b.cube(v3(x1 - 0.22, y + 1.06, z - 1.0), v3(0.34, 0.04, 0.80), 0.015);
    b.with(beam_mat(POST));
    for i in 0..5 {
        let x = lerp(x0 + 0.08, x1 - 0.08, i as f32 / 4.0);
        b.cube(v3(x, y + 0.52, z + 0.27), v3(0.05, 0.50, 0.02), 0.0);
    }
    s.block(v3((x0 + x1) * 0.5, y + 0.55, z), v3((x1 - x0) * 0.5 + 0.06, 0.6, 0.32));
    s.block(v3(x1 - 0.22, y + 0.55, z - 1.0), v3(0.32, 0.6, 0.80));
    let b = &mut s.b;
    // On it: the book of beds, a bell, the level she tries every bed with.
    b.at(v3(-1.75, y + 1.10, z + 0.02), turn(PI + 0.12) * Quat::from_rotation_x(-0.06));
    b.with(dab(BRICK));
    b.cube(v3(0.0, 0.012, 0.0), v3(0.33, 0.012, 0.23), 0.0);
    b.with(dab(0xfbf3df));
    for e in [-1.0f32, 1.0] {
        b.cube(v3(e * 0.155, 0.040, 0.0), v3(0.150, 0.018, 0.21), 0.012);
        b.with(dab(0x8b8198));
        for k in 0..6 {
            b.cube(v3(e * 0.155, 0.0592, -0.15 + 0.055 * k as f32), v3(0.11, 0.0006, 0.005), 0.0);
        }
        b.with(dab(0xfbf3df));
    }
    b.pop();
    b.at(v3(-0.95, y + 1.10, z + 0.06), Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.0, 0.0), (0.085, 0.0), (0.085, 0.012), (0.070, 0.02), (0.060, 0.055), (0.020, 0.075), (0.012, 0.095), (0.0, 0.10)], 12, false);
    b.pop();
    b.push(Mat4::from_translation(v3(-2.85, y + 1.14, z + 0.02)) * Mat4::from_rotation_y(PI + 0.4) * Mat4::from_scale(Vec3::splat(0.22)));
    level(b, 1.62);
    b.pop();
    s.b.at(v3(-2.35, y + 1.10, z - 0.10), Quat::IDENTITY);
    candle(&mut s.b);
    s.b.pop();
    s.shine(v3(-2.35, y + 1.55, z - 0.05), 6.0, 5.0);
    keys(&mut s.b);
    // Shelves behind her, jars on them.
    let b = &mut s.b;
    let mut r = Rng::new(8);
    for k in 0..3 {
        let h = y + 0.75 + 0.62 * k as f32;
        b.with(plank_mat(0x9a7048));
        b.cube(v3(-4.38, h, -8.1), v3(0.20, 0.025, 1.35), 0.0);
        for i in 0..8 {
            let c = *r.pick(&[0x8fb0c8u32, POT, 0xd9b45a, 0x7f9a6a, 0xe8dcc0, 0x9a5a4a]);
            b.at(v3(-4.38 + r.s() * 0.04, h + 0.025, -9.30 + 0.34 * i as f32), Quat::IDENTITY);
            let (w, t) = (r.range(0.085, 0.125), r.range(0.18, 0.34));
            b.with(dab(c));
            b.lathe(&[(w * 0.8, 0.0), (w, t * 0.35), (w * 0.95, t * 0.75), (w * 0.55, t * 0.9), (w * 0.6, t)], 9, false);
            b.with(dab(PLANK));
            b.lathe(&[(w * 0.6, t), (w * 0.62, t + 0.03), (0.0, t + 0.035)], 9, true);
            b.pop();
        }
    }
    // The fire in the back wall.
    b.with(giant(0.92));
    b.cube(v3(0.9, y + 0.95, BACK + 0.42), v3(1.35, 1.0, 0.45), 0.06);
    b.with(dab(0x241a1c));
    b.cube(v3(0.9, y + 0.62, BACK + 0.50), v3(0.86, 0.62, 0.40), 0.0);
    b.with(giant(1.05));
    b.cube(v3(0.9, y + 1.98, BACK + 0.46), v3(1.50, 0.09, 0.56), 0.04);
    b.with(lime(LIME));
    b.quad(v3(0.05, y + 2.05, BACK + 0.85), v3(1.75, y + 2.05, BACK + 0.85), v3(1.45, UP - 0.16, BACK + 0.45), v3(0.35, UP - 0.16, BACK + 0.45));
    b.tri3(v3(1.75, y + 2.05, BACK + 0.85), v3(1.75, y + 2.05, BACK), v3(1.45, UP - 0.16, BACK + 0.45));
    b.tri3(v3(0.05, y + 2.05, BACK), v3(0.05, y + 2.05, BACK + 0.85), v3(0.35, UP - 0.16, BACK + 0.45));
    b.with(Mat::hex(0x5a4034, layer::BARK, 0.95).tint(1.3));
    for (x, a) in [(0.55f32, 0.35f32), (0.95, -0.3), (1.25, 0.2)] {
        b.cylinder(v3(x - 0.3, y + 0.10, BACK + 0.72 + a * 0.2), v3(x + 0.3, y + 0.16, BACK + 0.80 - a * 0.2), 0.065, 0.06, 7, true);
    }
    for i in 0..12 {
        let a = i as f32 * 2.4;
        b.with(Mat::glow(if i % 3 == 0 { 0xffc24a } else { 0xff6a24 }, 3.2));
        b.blob(0, |d| v3(0.9 + a.cos() * 0.42, y + 0.10, BACK + 0.76 + a.sin() * 0.14) + d * 0.075);
    }
    // A cauldron on its hook.
    b.with(iron());
    b.at(v3(0.9, y + 0.52, BACK + 0.76), Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.16, 0.03), (0.25, 0.14), (0.24, 0.28), (0.20, 0.33), (0.23, 0.36), (0.18, 0.36), (0.17, 0.30), (0.0, 0.28)], 12, false);
    b.beam(v3(0.0, 0.36, 0.0), v3(0.0, 0.95, 0.0), 0.02, 0.02, Vec3::X, 0.0);
    b.pop();
    s.block(v3(0.9, y + 0.9, BACK + 0.45), v3(1.40, 1.1, 0.50));
    // Two tables, and who sat here last did not finish.
    for (i, (x, z)) in [(1.15f32, -6.6f32), (0.35, -3.05)].into_iter().enumerate() {
        table(s, v3(x, y, z), 30 + i as u64);
    }
    rug(&mut s.b, v3(2.35, y + 0.012, -1.9), 0.85, 0.62, [INDIGO, CREAM, OCHRE]);
    s.b.at(v3(-0.4, UP - 0.55, -7.0), Quat::IDENTITY);
    lantern(&mut s.b, 0.46, 6.0);
    s.b.pop();
    s.shine(v3(-0.4, UP - 1.0, -7.0), 7.5, 7.0);
    s.b.at(v3(1.2, UP - 0.55, -2.5), Quat::IDENTITY);
    lantern(&mut s.b, 0.46, 6.0);
    s.b.pop();
    s.shine(v3(1.2, UP - 1.0, -2.5), 7.0, 6.0);
}

/// The board with the hooks: a dozen beds, a dozen keys, each on a piece of wood too big for any pocket. One is out.
fn keys(b: &mut Builder) {
    b.at(HOOKS + v3(0.03, 1.62, 0.0), turn(PI * 0.5));
    b.with(plank_mat(0x7a5236));
    b.cube(Vec3::ZERO, v3(1.05, 0.62, 0.025), 0.01);
    b.with(beam_mat(POST));
    for e in [-1.0f32, 1.0] {
        b.beam(v3(-1.09, e * 0.62, 0.01), v3(1.09, e * 0.62, 0.01), 0.07, 0.07, Vec3::Z, 0.0);
        b.beam(v3(e * 1.05, -0.62, 0.01), v3(e * 1.05, 0.62, 0.01), 0.07, 0.07, Vec3::Z, 0.0);
    }
    for i in 0..12 {
        let (x, y) = (-0.80 + 0.32 * (i % 6) as f32, 0.36 - 0.56 * (i / 6) as f32);
        b.with(dab(0xffe6b0));
        b.at(v3(x, y + 0.115, 0.0), Quat::IDENTITY);
        words(b, &format!("{}", i + 1), 0.075, 0.028);
        b.pop();
        b.with(brass());
        b.beam(v3(x, y + 0.02, 0.02), v3(x, y + 0.035, 0.08), 0.018, 0.018, Vec3::Y, 0.0);
        if i == 6 {
            continue;
        }
        b.at(v3(x, y, 0.062), tip((i as f32 * 2.1).sin() * 0.10));
        let ring: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0 * TAU).map(|a| v3(a.cos() * 0.033, a.sin() * 0.033 - 0.03, 0.0)).collect();
        b.tube(&ring, &[0.007; 9], 5, 1.0, Vec3::Z, false);
        b.beam(v3(0.0, -0.06, 0.0), v3(0.0, -0.20, 0.0), 0.014, 0.014, Vec3::Z, 0.0);
        b.cube(v3(0.022, -0.18, 0.0), v3(0.022, 0.018, 0.005), 0.0);
        b.with(plank_mat(if i % 2 == 0 { BRICK } else { 0xc99a5a }));
        b.cube(v3(-0.045, -0.16, -0.012), v3(0.035, 0.085, 0.010), 0.006);
        b.pop();
    }
    b.pop();
}

fn table(s: &mut Site, at: Vec3, seed: u64) {
    let mut r = Rng::new(seed);
    s.b.at(at, turn(r.s() * 0.08));
    let b = &mut s.b;
    b.with(plank_mat(0xb98a5c));
    b.cube(v3(0.0, 0.76, 0.0), v3(0.85, 0.035, 0.42), 0.012);
    for z in [-0.72f32, 0.72] {
        b.cube(v3(0.0, 0.45, z), v3(0.80, 0.03, 0.15), 0.012);
    }
    b.with(beam_mat(POST));
    for x in [-0.62f32, 0.62] {
        b.cube(v3(x, 0.37, 0.0), v3(0.05, 0.37, 0.30), 0.0);
        for z in [-0.72f32, 0.72] {
            b.cube(v3(x, 0.21, z), v3(0.04, 0.21, 0.12), 0.0);
        }
    }
    for i in 0..3 {
        b.at(v3(-0.5 + 0.45 * i as f32, 0.795, r.s() * 0.18), turn(r.f() * TAU));
        b.with(plank_mat(0xc99a5a));
        b.lathe(&[(0.045, 0.0), (0.050, 0.12), (0.040, 0.12), (0.038, 0.09), (0.0, 0.09)], 9, true);
        b.with(brass());
        b.lathe(&[(0.050, 0.03), (0.055, 0.03), (0.055, 0.045), (0.050, 0.045)], 9, true);
        b.pop();
    }
    b.at(v3(0.55, 0.795, 0.08), Quat::IDENTITY);
    b.with(dab(0xf6ecd8));
    b.lathe(&[(0.07, 0.0), (0.14, 0.022), (0.135, 0.027), (0.0, 0.012)], 14, false);
    b.with(dab(0xd9a05a));
    b.blob(1, |d| v3(0.0, 0.05, 0.0) + d * v3(0.08, 0.045, 0.06));
    b.pop();
    s.block(v3(0.0, 0.4, 0.0), v3(0.86, 0.5, 0.80));
    s.b.pop();
}
