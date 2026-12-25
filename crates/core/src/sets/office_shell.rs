//! The fourteenth floor before anybody moved in: floors, walls, windows, doors, the ceiling.

use super::office::*;
use super::office_bits::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec3};

const WALL: u32 = 0xf4efe5;
const DADO: u32 = 0x9cbfba;
/// Up to here a wall is painted teal, because chairs have backs.
const RAIL: f32 = 1.02;
/// One piece of the front, from the middle of a pier to the next.
pub(super) const BAY: f32 = 3.25;
/// The glass begins and ends here.
pub(super) const GLASS: (f32, f32) = (0.52, 3.04);

/// A wall with holes in it, seen from the side it looks to. A hole is from, to along the wall and
/// from, to upwards; its sides are `thick`.
fn wall(b: &mut Builder, f: Face, w: f32, holes: &[[f32; 4]], thick: f32, plain: bool) {
    let mut xs = vec![-w * 0.5, w * 0.5];
    let mut ys = vec![0.0, RAIL, TOP];
    for h in holes {
        xs.extend([h[0], h[1]]);
        ys.extend([h[2], h[3]]);
    }
    for l in [&mut xs, &mut ys] {
        l.sort_by(f32::total_cmp);
        l.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    }
    for x in xs.windows(2) {
        for y in ys.windows(2) {
            let (cx, cy) = ((x[0] + x[1]) * 0.5, (y[0] + y[1]) * 0.5);
            if holes.iter().any(|h| cx > h[0] && cx < h[1] && cy > h[2] && cy < h[3]) {
                continue;
            }
            b.with(paint(if cy < RAIL && !plain { DADO } else { WALL }));
            f.pane(b, (x[0], x[1]), (y[0], y[1]), 0.0);
        }
    }
    for h in holes {
        b.with(paint(WALL).tint(0.92));
        let t = -thick;
        b.quad(f.at(h[0], h[2], 0.0), f.at(h[0], h[2], t), f.at(h[0], h[3], t), f.at(h[0], h[3], 0.0));
        b.quad(f.at(h[1], h[2], t), f.at(h[1], h[2], 0.0), f.at(h[1], h[3], 0.0), f.at(h[1], h[3], t));
        b.quad(f.at(h[0], h[3], 0.0), f.at(h[0], h[3], t), f.at(h[1], h[3], t), f.at(h[1], h[3], 0.0));
    }
    // A rail and a skirting board, except where one walks through.
    if !plain {
        let mut x = -w * 0.5;
        let mut gaps: Vec<[f32; 4]> = holes.iter().copied().filter(|h| h[2] < 0.05).collect();
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        gaps.push([w * 0.5, w * 0.5, 0.0, 0.0]);
        for g in gaps {
            if g[0] > x + 0.02 {
                let along = |b: &mut Builder, y: f32, h: f32, out: f32| b.beam(f.at(x, y, out * 0.5), f.at(g[0], y, out * 0.5), out, h, Vec3::Y, 0.004);
                b.with(wood(0xc49a68));
                along(b, RAIL, 0.045, 0.026);
                b.with(wood(0xb68d5e));
                along(b, 0.05, 0.10, 0.018);
            }
            x = g[1];
        }
    }
}

/// A frame round a door that has one.
fn casing(b: &mut Builder, f: Face, x: (f32, f32), h: f32, m: Mat) {
    b.with(m);
    for q in [x.0 - 0.035, x.1 + 0.035] {
        b.beam(f.at(q, 0.0, 0.015), f.at(q, h + 0.07, 0.015), 0.07, 0.05, f.n, 0.006);
    }
    b.beam(f.at(x.0 - 0.07, h + 0.035, 0.015), f.at(x.1 + 0.07, h + 0.035, 0.015), 0.05, 0.07, Vec3::Y, 0.006);
}

/// One bay of the front, seen from the room: the glass is the local XY plane, outside is +Z. The
/// ledge under it is half a metre deep and as high as a chair.
fn bay(b: &mut Builder, seat: bool) {
    let w = BAY;
    let glass = w * 0.5 - 0.20;
    // The ledge: a board, and under it the radiator behind slats.
    b.with(wood(0xd2a876));
    block(b, (-w * 0.5, w * 0.5), (0.420, 0.460), (-0.62, -0.04), 0.008);
    grain(b, (-w * 0.5, w * 0.5), (-0.60, -0.31), 0.460, 0xd2a876);
    b.with(paint(0xd9d2c2));
    if seat {
        // Here one can put one's feet back.
        block(b, (-w * 0.5, w * 0.5), (0.0, 0.42), (-0.26, -0.04), 0.0);
        b.with(wood(0xb98f5f));
        for x in [-w * 0.5 + 0.05, w * 0.5 - 0.05] {
            block(b, (x - 0.03, x + 0.03), (0.0, 0.42), (-0.58, -0.26), 0.004);
        }
    } else {
        block(b, (-w * 0.5, w * 0.5), (0.08, 0.42), (-0.56, -0.04), 0.0);
        b.with(paint(0x8f9a9b));
        block(b, (-w * 0.5, w * 0.5), (0.0, 0.08), (-0.50, -0.04), 0.0);
        b.with(paint(0xa9aca2));
        let n = 44;
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * (w - 0.5) - (w - 0.5) * 0.5;
            b.quad(v(x + 0.016, 0.14, -0.561), v(x - 0.016, 0.14, -0.561), v(x - 0.016, 0.36, -0.561), v(x + 0.016, 0.36, -0.561));
        }
    }
    // The wall below the glass, and what carries the ceiling.
    b.with(paint(WALL));
    block(b, (-w * 0.5, w * 0.5), (0.0, GLASS.0 - 0.02), (-0.05, 0.14), 0.0);
    block(b, (-w * 0.5, w * 0.5), (GLASS.1, TOP), (-0.22, 0.14), 0.0);
    // Frames. The panes lie behind them, two to a bay, each with a flap at the top.
    b.with(paint(0x6d8587));
    let (y0, y1) = GLASS;
    for y in [y0, y1 - 0.03] {
        block(b, (-glass, glass), (y - 0.03, y + 0.03), (-0.035, 0.045), 0.004);
    }
    for x in [-glass + 0.028, 0.0, glass - 0.028] {
        block(b, (x - 0.028, x + 0.028), (y0, y1), (-0.040, 0.050), 0.004);
    }
    for s in [-1.0f32, 1.0] {
        block(b, (s * glass * 0.5 - glass * 0.5 + 0.03, s * glass * 0.5 + glass * 0.5 - 0.03), (2.345, 2.385), (-0.030, 0.040), 0.004);
        b.cube(v(s * glass * 0.5, 2.44, -0.045), v(0.045, 0.010, 0.010), 0.004);
    }
    // Outside a sill of stone, wide enough for a pigeon.
    b.with(paint(0xcfc8b8));
    block(b, (-w * 0.5, w * 0.5), (0.26, 0.34), (0.14, 0.46), 0.0);
}
/// The pier between two bays.
fn pier(b: &mut Builder) {
    b.with(paint(WALL));
    block(b, (-0.21, 0.21), (0.46, TOP), (-0.30, 0.16), 0.012);
}
/// A blind that has come down by `drop`, for half a bay. Every slat is tilted a little.
fn blind(b: &mut Builder, x: f32, w: f32, drop: f32) {
    let z = -0.13;
    let top = GLASS.1 - 0.02;
    b.with(paint(0xe6e0d0));
    b.cube(v(x, top, z), v(w * 0.5, 0.028, 0.030), 0.006);
    let n = (drop / 0.052) as i32;
    for i in 0..n {
        let y = top - 0.055 - 0.052 * i as f32;
        for (s, k) in [(1.0f32, 1.0f32), (-1.0, 0.92)] {
            b.with(paint(0xf0eadb).tint(k));
            let (a, c) = (v(x - w * 0.5, y - 0.010, z - 0.021), v(x + w * 0.5, y + 0.010, z + 0.021));
            // Seen from above, and from below.
            if s > 0.0 { b.quad(v(a.x, a.y, a.z), v(a.x, c.y, c.z), v(c.x, c.y, c.z), v(c.x, a.y, a.z)); } else { b.quad(v(c.x, a.y, a.z), v(c.x, c.y, c.z), v(a.x, c.y, c.z), v(a.x, a.y, a.z)); }
        }
    }
    let y = top - 0.055 - 0.052 * n as f32;
    b.with(paint(0xe6e0d0)).cube(v(x, y, z), v(w * 0.5, 0.012, 0.024), 0.004);
    for s in [-0.34f32, 0.34] {
        b.cube(v(x + s * w, (top + y) * 0.5, z - 0.024), v(0.0035, (top - y) * 0.5, 0.001), 0.0);
    }
    // The cord, with a wooden acorn on it.
    b.with(paint(0xd8d0bd)).cylinder(v(x + w * 0.46, top, z - 0.04), v(x + w * 0.46, 1.25, z - 0.04), 0.0028, 0.0028, 4, false);
    b.with(wood(0xb98f5f)).cylinder(v(x + w * 0.46, 1.21, z - 0.04), v(x + w * 0.46, 1.26, z - 0.04), 0.010, 0.006, 6, true);
}

/// All that stands still for as long as the building does.
pub(super) fn shell() -> Mesh {
    let mut b = Builder::new();

    // ---- Floors. Carpet in tiles, of which some have been replaced, by whatever was in stock.
    let kitchen = |x: f32, z: f32| x > KITCHEN.0 && x < MEET.0 && z < KITCHEN.1;
    let meeting = |x: f32, z: f32| x > MEET.0 && z < MEET.1;
    let lay = |b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32, s: f32, m: &mut dyn FnMut(i32, i32, f32, f32) -> Mat| {
        let (nx, nz) = (((x1 - x0) / s).ceil() as i32, ((z1 - z0) / s).ceil() as i32);
        for i in 0..nx {
            for k in 0..nz {
                let (a, c) = (x0 + s * i as f32, z0 + s * k as f32);
                b.with(m(i, k, a + s * 0.5, c + s * 0.5));
                mat(b, a, (a + s).min(x1), c, (c + s).min(z1), 0.0);
            }
        }
    };
    lay(&mut b, -X, LOBBY, -Z, Z, 0.65, &mut |i, k, _, _| {
        let k = 0.96 + 0.05 * hash01(i, k, 3);
        Mat::hex(0xe4ddcd, layer::NONE, 0.36).tint(k)
    });
    lay(&mut b, LOBBY, X, -Z, Z, 0.5, &mut |i, k, x, z| {
        let t = 0.95 + 0.09 * hash01(i, k, 5);
        if kitchen(x, z) {
            return Mat::hex(if (i + k) % 2 == 0 { 0xefe6d2 } else { 0x8fb7b1 }, layer::NONE, 0.36).tint(0.98 + 0.03 * hash01(i, k, 6));
        }
        if meeting(x, z) {
            return cloth(0x9db9b6).tint(t);
        }
        // The way from the lift to the window in the east is a street of its own. Beside it carpet, and
        // between the desks a path that no architect has drawn.
        if (0.0..2.0).contains(&z) {
            return cloth(0xb3c4be).tint(t + if (0.5..1.5).contains(&z) { 0.05 } else { 0.0 });
        }
        let worn = 0.05 * smoothstep(1.2, 0.3, (x + 1.1).abs()) * smoothstep(-3.0, 0.0, z);
        let new = hash01(i / 2, k / 2, 11) > 0.955;
        cloth(if new { 0xb0bcba } else { 0xbabdbb }).tint(t + worn)
    });
    b.with(crate::kit::brass()).cube(v(LOBBY, 0.003, 0.55), v(0.022, 0.004, 2.24), 0.0);
    for z in [0.0f32, 2.0] {
        b.with(cloth(0xe6d9b8)).cube(v((LOBBY + X) * 0.5, 0.0015, z), v((X - LOBBY) * 0.5, 0.0025, 0.020), 0.0);
    }
    // Coffee, 2009. Tea, 2016.
    for (x, z, s, c) in [(-2.1f32, 2.9f32, 0.13f32, 0xa9a69c), (0.3, 6.9, 0.09, 0xaea99c), (4.4, 2.6, 0.11, 0xa9aaa2)] {
        b.with(cloth(c));
        for k in 0..3 {
            b.at(v(x + s * 0.7 * k as f32, 0.002 + 0.0006 * k as f32, z + s * 0.4 * (k % 2) as f32), Quat::IDENTITY);
            b.disc(0.0, s * (1.0 - 0.28 * k as f32), 12, true);
            b.pop();
        }
    }
    // And nothing to be seen through the cracks.
    b.with(paint(DARK));
    mat(&mut b, -X - 0.4, X + 0.4, -Z - 0.4, Z + 0.2, -0.03);

    // ---- The ceiling: plates on a grid, one of which has had enough.
    b.with(paint(0xcfccc0));
    let down = |b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32, y: f32| b.quad(v(x0, y, z0), v(x1, y, z0), v(x1, y, z1), v(x0, y, z1));
    down(&mut b, -X, X, -Z, Z, TOP + 0.02);
    let (sx, sz) = (26.0 / 22.0, 18.0 / 30.0);
    for i in 0..22 {
        for k in 0..30 {
            let (x, z) = (-X + sx * i as f32, -Z + sz * k as f32);
            let leak = i == 7 && k == 20;
            let t = 0.985 + 0.025 * hash01(i, k, 8);
            b.with(paint(if leak { 0xe9dcc0 } else { 0xf7f4ea }).tint(t));
            down(&mut b, x + 0.012, x + sx - 0.012, z + 0.012, z + sz - 0.012, TOP);
            if leak {
                for (s, c) in [(0.21f32, 0xdcc9a2), (0.18, 0xe6d7b6)] {
                    b.with(paint(c));
                    b.at(v(x + sx * 0.5, TOP - 0.002 - (0.22 - s) * 0.05, z + sz * 0.5), Quat::IDENTITY);
                    b.disc(0.0, s, 14, false);
                    b.pop();
                }
            }
            if (i % 5 == 2) && (k % 9 == 4) {
                // Air comes out here, in theory.
                b.with(paint(0xd4d1c5));
                b.cube(v(x + sx * 0.5, TOP - 0.008, z + sz * 0.5), v(0.24, 0.010, 0.24), 0.0);
                b.with(paint(0x9aa09c));
                for q in 0..4 {
                    down(&mut b, x + sx * 0.5 - 0.20, x + sx * 0.5 + 0.20, z + sz * 0.5 - 0.17 + 0.10 * q as f32, z + sz * 0.5 - 0.13 + 0.10 * q as f32, TOP - 0.0195);
                }
            }
        }
    }

    // ---- The long front, and three windows to the east.
    for i in 0..8 {
        let x = -X + BAY * (i as f32 + 0.5);
        b.at(v(x, 0.0, Z), Quat::IDENTITY);
        bay(&mut b, i == 3);
        let half = BAY * 0.25 - 0.13;
        // Each blind is where the person under it wants it.
        let drops = [[0.32f32, 0.32], [0.32, 0.32], [0.62, 0.62], [0.26, 0.26], [0.26, 0.26], [0.95, 0.62], [0.32, 0.32], [0.62, 0.95]][i];
        for (s, d) in [(-1.0f32, drops[0]), (1.0, drops[1])] {
            blind(&mut b, s * (BAY * 0.25 - 0.08), half * 2.0 - 0.06, d);
        }
        b.pop();
    }
    for i in 0..=8 {
        b.at(v((-X + BAY * i as f32).clamp(-X + 0.16, X - 0.16), 0.0, Z), Quat::IDENTITY);
        pier(&mut b);
        b.pop();
    }
    let east = Face::new(v(X, 0.0, 0.0), Vec3::NEG_X);
    let holes: Vec<[f32; 4]> = EAST.iter().map(|z| [z - BAY * 0.5, z + BAY * 0.5, 0.0, TOP]).collect();
    wall(&mut b, east, Z * 2.0, &holes, 0.0, false);
    for (i, z) in EAST.into_iter().enumerate() {
        b.at(v(X, 0.0, z), Quat::from_rotation_y(PI * 0.5));
        bay(&mut b, false);
        for s in [-1.0f32, 1.0] {
            blind(&mut b, s * (BAY * 0.25 - 0.08), BAY * 0.5 - 0.32, [0.62, 0.26, 0.40][i]);
            b.at(v(s * BAY * 0.5, 0.0, 0.0), Quat::IDENTITY);
            pier(&mut b);
            b.pop();
        }
        b.pop();
    }

    // ---- The walls that have no view.
    let north = Face::new(v(0.0, 0.0, -Z), Vec3::Z);
    wall(&mut b, north, X * 2.0, &[[STAIRS.0 - 0.50, STAIRS.0 + 0.50, 0.0, 2.10]], 0.12, false);
    let west = Face::new(v(-X, 0.0, 0.0), Vec3::X);
    // Along this wall, x runs towards the north.
    let holes = LIFTS.map(|z| [-z - 0.58, -z + 0.58, 0.0, 2.16]);
    wall(&mut b, west, Z * 2.0, &holes, 0.16, false);

    // ---- The stationery cupboard, and the wall behind reception.
    let (cx, cz) = CUPBOARD;
    let half = 0.05;
    let front = Face::new(v((LOBBY + cx) * 0.5, 0.0, cz + half), Vec3::Z);
    let w = cx - LOBBY;
    let door = [-0.30f32, 0.84, 0.0, 2.10];
    wall(&mut b, front, w + 0.1, &[door], half * 2.0, false);
    wall(&mut b, Face::new(v((LOBBY + cx) * 0.5, 0.0, cz - half), Vec3::NEG_Z), w - 0.1, &[[-door[1], -door[0], 0.0, 2.10]], 0.0, true);
    casing(&mut b, front, (door[0], door[1]), 2.10, wood(0xb98f5f));
    wall(&mut b, Face::new(v(cx + half, 0.0, (cz - Z) * 0.5), Vec3::X), Z + cz + 0.1, &[], 0.0, false);
    wall(&mut b, Face::new(v(cx - half, 0.0, (cz - Z) * 0.5), Vec3::NEG_X), Z + cz, &[], 0.0, true);
    let (z0, z1) = (-Z, SCREEN);
    wall(&mut b, Face::new(v(LOBBY - half, 0.0, (z0 + z1) * 0.5), Vec3::NEG_X), z1 - z0, &[], 0.0, false);
    wall(&mut b, Face::new(v(LOBBY + half, 0.0, (cz + z1) * 0.5), Vec3::X), z1 - cz, &[], 0.0, false);
    wall(&mut b, Face::new(v(LOBBY + half, 0.0, (cz - Z) * 0.5), Vec3::X), Z + cz, &[], 0.0, true);
    b.with(paint(WALL).tint(0.95)).cube(v(LOBBY, TOP * 0.5, z1), v(half + 0.012, TOP * 0.5, 0.012), 0.0);
    // The leaf of the cupboard door stands open; it has not been shut since the key went missing.
    b.at(v((LOBBY + cx) * 0.5 + door[0], 0.0, cz + 0.06), Quat::from_rotation_y(-PI * 0.5));
    b.with(paint(0x8db3ae));
    block(&mut b, (0.0, 1.10), (0.01, 2.08), (0.0, 0.042), 0.004);
    b.with(paint(0x7ba5a1));
    for y in [(0.18f32, 0.92f32), (1.06, 1.92)] {
        block(&mut b, (0.14, 0.96), y, (0.040, 0.047), 0.004);
        block(&mut b, (0.14, 0.96), y, (-0.005, 0.002), 0.004);
    }
    b.with(crate::kit::brass());
    b.cylinder(v(1.02, 1.0, 0.02), v(1.02, 1.0, 0.10), 0.012, 0.012, 8, true);
    b.cylinder(v(1.02, 1.0, 0.10), v(0.92, 1.0, 0.10), 0.010, 0.010, 8, true);
    b.pop();

    // ---- The meeting room: a wall up to the kitchen, and glass.
    wall(&mut b, Face::new(v(MEET.0 - half, 0.0, (-Z + SOLID) * 0.5), Vec3::NEG_X), SOLID + Z, &[], 0.0, false);
    wall(&mut b, Face::new(v(MEET.0 + half, 0.0, (-Z + SOLID) * 0.5), Vec3::X), SOLID + Z, &[], 0.0, false);
    b.with(paint(WALL).tint(0.95)).cube(v(MEET.0, TOP * 0.5, SOLID), v(half + 0.012, TOP * 0.5, 0.012), 0.0);
    glass(&mut b, v(MEET.0, 0.0, SOLID), v(MEET.0, 0.0, MEET.1), &[]);
    glass(&mut b, v(MEET.0, 0.0, MEET.1), v(X - 0.02, 0.0, MEET.1), &[(DOOR.0, DOOR.1)]);

    // ---- Doors: the stairs, with a small window in it, wired like a spider's web.
    let s = Face::new(v(STAIRS.0, 0.0, -Z - 0.07), Vec3::Z);
    casing(&mut b, Face::new(v(STAIRS.0, 0.0, -Z), Vec3::Z), (-0.50, 0.50), 2.10, paint(0x5d8283));
    s.pen(&mut b, 0.0, 0.0, 0.0);
    b.with(paint(0x6f9896));
    block(&mut b, (-0.49, 0.49), (0.01, 2.09), (-0.02, 0.025), 0.004);
    b.with(gloss(0xc6dcdc));
    card(&mut b, v(0.0, 1.62, 0.0265), 0.26, 0.42);
    b.with(paint(0x5d8283));
    for x in [-0.14f32, 0.14] {
        b.cube(v(x, 1.62, 0.030), v(0.012, 0.23, 0.008), 0.0);
    }
    for y in [1.40f32, 1.84] {
        b.cube(v(0.0, y, 0.030), v(0.15, 0.012, 0.008), 0.0);
    }
    b.with(steel(0xb9c2c4));
    b.cube(v(0.36, 1.02, 0.050), v(0.012, 0.012, 0.030), 0.0);
    b.cube(v(-0.02, 1.02, 0.075), v(0.40, 0.016, 0.012), 0.006);
    block(&mut b, (-0.45, 0.45), (0.05, 0.26), (0.025, 0.028), 0.0);
    b.pop();
    b.finish()
}

/// A wall of glass between two points: posts, a band that keeps people from walking into it, and two
/// strokes of light, because glass that is clean cannot be drawn. `doors` leave a hole.
fn glass(b: &mut Builder, a: Vec3, e: Vec3, doors: &[(f32, f32)]) {
    let len = a.distance(e);
    let along = (e - a) / len;
    let frame = paint(0x5d8283);
    let from = |p: f32| (Vec3::new(p, 0.0, 0.0) - a).dot(along);
    let holes: Vec<(f32, f32)> = doors.iter().map(|d| (from(d.0), from(d.1))).collect();
    let mut cuts = vec![0.0, len];
    holes.iter().for_each(|h| cuts.extend([h.0, h.1]));
    cuts.sort_by(f32::total_cmp);
    b.at(a, Quat::from_rotation_y((-along.z).atan2(along.x)));
    b.with(frame);
    block(b, (0.0, len), (TOP - 0.40, TOP), (-0.035, 0.035), 0.0);
    for c in cuts.windows(2) {
        let door = holes.iter().any(|h| (c[0] + c[1]) * 0.5 > h.0 && (c[0] + c[1]) * 0.5 < h.1);
        let n = if door { 1 } else { ((c[1] - c[0]) / 1.25).round().max(1.0) as i32 };
        for i in 0..=n {
            let x = c[0] + (c[1] - c[0]) * i as f32 / n as f32;
            b.with(frame);
            block(b, (x - 0.024, x + 0.024), (0.0, TOP - 0.39), (-0.032, 0.032), 0.003);
        }
        if door {
            b.with(frame);
            block(b, (c[0], c[1]), (2.15, 2.21), (-0.030, 0.030), 0.0);
            continue;
        }
        b.with(frame);
        block(b, (c[0], c[1]), (0.0, 0.10), (-0.032, 0.032), 0.003);
        block(b, (c[0], c[1]), (2.15, 2.19), (-0.026, 0.026), 0.0);
        for i in 0..n {
            let (x0, x1) = (c[0] + (c[1] - c[0]) * i as f32 / n as f32 + 0.024, c[0] + (c[1] - c[0]) * (i + 1) as f32 / n as f32 - 0.024);
            // Frosted: a broad stripe and three thin ones, at the height of a sitting head.
            b.with(paint(0xe3ebe6));
            for y in [(1.02f32, 1.30f32), (1.325, 1.345), (1.375, 1.390), (0.965, 0.990)] {
                block(b, (x0, x1), y, (-0.003, 0.003), 0.0);
            }
        }
    }
    b.pop();
}

/// Boxes nobody walks through: from, to along x, from, to along z, how high.
pub(super) fn solid() -> Vec<([f32; 4], f32)> {
    let t = 0.06;
    let (cx, cz) = CUPBOARD;
    let door = ((LOBBY + cx) * 0.5 - 0.30, (LOBBY + cx) * 0.5 + 0.84);
    let mut all = vec![
        // Outside, and the ledge along the front.
        ([-X - 0.5, X + 0.5, -Z - 0.5, -Z], TOP),
        ([-X - 0.5, -X, -Z, Z], TOP),
        ([X, X + 0.5, -Z, Z], TOP),
        ([-X, X, Z - 0.06, Z + 0.5], TOP),
        ([-X, SILL.0 - 0.75, Z - 0.62, Z], 0.46),
        ([SILL.0 + 0.75, X, Z - 0.62, Z], 0.46),
        // The cupboard and the wall behind reception.
        ([LOBBY - t, door.0, cz - t, cz + t], TOP),
        ([door.1, cx + t, cz - t, cz + t], TOP),
        ([cx - t, cx + t, -Z, cz], TOP),
        ([LOBBY - t, LOBBY + t, -Z, SCREEN], TOP),
        ([door.0 - 0.05, door.0 + 0.05, cz, cz + 1.10], 2.0),
        // The meeting room. Glass stops people and lets the camera through.
        ([MEET.0 - t, MEET.0 + t, -Z, SOLID], TOP),
        ([MEET.0 - t, MEET.0 + t, SOLID, MEET.1], 1.3),
        ([MEET.0 - t, DOOR.0, MEET.1 - t, MEET.1 + t], 1.3),
        ([DOOR.1, X, MEET.1 - t, MEET.1 + t], 1.3),
    ];
    all.extend(EAST.iter().map(|z| ([X - 0.62, X, z - BAY * 0.5, z + BAY * 0.5], 0.46)));
    all
}

/// Outside of the glass, for whoever leans out: nothing but the stone ledge and its guests.
pub(super) fn guests() -> Mesh {
    let mut b = Builder::new();
    for (x, yaw, tilt) in [(-0.9f32, 2.7f32, 0.25f32), (-0.35, 3.5, -0.10)] {
        b.at(v(x, 0.34, Z + 0.30), Quat::from_rotation_y(yaw));
        pigeon(&mut b, tilt);
        b.pop();
    }
    b.finish()
}

