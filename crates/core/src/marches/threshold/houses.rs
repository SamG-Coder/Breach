//! The houses. The first ones were built from what lay about, the next ones on top of the first ones. All of
//! them look along +Z and stand on y = 0.

use super::parts::*;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec3};

const FAR: f32 = 1200.0;

/// Tiles on a roof that only slopes one way: from `y1` at the back down to `y0` in front, over walls `w` by `d`.
fn lean_to(b: &mut Builder, w: f32, d: f32, y0: f32, y1: f32, c: u32) {
    let over = 0.45;
    let k = (y1 - y0) / d;
    let (x, z0, z1) = (w * 0.5 + 0.28, d * 0.5 + over, -d * 0.5 - 0.15);
    let y = |z: f32| y0 + (d * 0.5 - z) * k + 0.05;
    let t = 0.13;
    let long = ((z0 - z1).powi(2) + (y(z1) - y(z0)).powi(2)).sqrt();
    let n = v3(0.0, 1.0, k).normalize();
    let rows = 5;
    for i in 0..rows {
        let (p, q) = (lerp(z0, z1, i as f32 / rows as f32), lerp(z0, z1, (i + 1) as f32 / rows as f32));
        // Every row lies a little over the one below it.
        let lip = 0.045;
        b.with(Mat::hex(c, layer::ROOF, 0.85).tint(1.5));
        let id = [(-x, p, 0.0), (x, p, 0.0), (x, q, 1.0), (-x, q, 1.0)].map(|(x, z, f)| b.vert(v3(x, y(z) + t + lip * (1.0 - f), z), n, v2(x, (z0 - z) / (z0 - z1) * long)));
        b.quad_idx(id[0], id[1], id[2], id[3]);
        b.with(dab(c).tint(0.55));
        b.quad(v3(-x, y(p) + if i == 0 { 0.0 } else { t }, p), v3(x, y(p) + if i == 0 { 0.0 } else { t }, p), v3(x, y(p) + t + lip, p), v3(-x, y(p) + t + lip, p));
    }
    b.with(plank_mat(POST));
    quad_ao(b, [v3(x, y(z0), z0), v3(-x, y(z0), z0), v3(-x, y(z1), z1), v3(x, y(z1), z1)], [0.8, 0.8, 0.5, 0.5]);
    b.with(beam_mat(POST));
    for e in [-1.0f32, 1.0] {
        b.beam(v3(e * x, y(z0) + 0.05, z0), v3(e * x, y(z1) + 0.05, z1), 0.07, 0.20, Vec3::Y, 0.0);
    }
    let m = (w / 0.8) as i32;
    for i in 0..=m {
        let q = lerp(-w * 0.5, w * 0.5, i as f32 / m as f32);
        b.beam(v3(q, y(z0) - 0.06, z0 - 0.06), v3(q, y(d * 0.5 - 0.3) - 0.06, d * 0.5 - 0.3), 0.09, 0.10, Vec3::Y, 0.0);
    }
}

/// A tent on four posts on somebody's roof: `at` is the middle of it, striped if there are two colours.
fn tent(b: &mut Builder, at: Vec3, w: f32, d: f32, h: f32, colours: [u32; 2]) {
    b.at(at, Quat::IDENTITY);
    let (x, z, eave) = (w * 0.5, d * 0.5, h * 0.72);
    b.with(beam_mat(POST));
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.timber(v3(sx * (x - 0.08), 0.0, sz * (z - 0.08)), v3(sx * (x - 0.08), eave, sz * (z - 0.08)), 0.09);
    }
    let top = Vec3::Y * h;
    let n = 6;
    for k in 0..4 {
        b.at(Vec3::ZERO, turn(k as f32 * PI * 0.5));
        let (long, out) = if k % 2 == 0 { (x, z) } else { (z, x) };
        for i in 0..n {
            let (a, c) = (lerp(-long, long, i as f32 / n as f32) * 1.06, lerp(-long, long, (i + 1) as f32 / n as f32) * 1.06);
            let o = out * 1.06;
            b.with(sailcloth(colours[i % 2]).tint(if k % 2 == 0 { 1.0 } else { 0.94 }));
            // Canvas between a post and a point hangs hollow.
            let low = |x: f32| v3(x, eave, o);
            let mid = |x: f32| low(x).lerp(top, 0.5) - Vec3::Y * h * 0.045;
            b.quad(low(a), low(c), mid(c), mid(a));
            b.tri3(mid(a), mid(c), top);
            b.ao = 0.72;
            let e = Vec3::Y * 0.014;
            b.quad(low(c) - e, low(a) - e, mid(a) - e, mid(c) - e);
            b.tri3(mid(c) - e, mid(a) - e, top - e);
            b.ao = 1.0;
            let m = (a + c) * 0.5;
            b.facet(&[v3(a, eave, o), v3(m, eave - 0.24, o + 0.02), v3(c, eave, o)], Vec3::Z);
            b.facet(&[v3(c, eave, o - 0.01), v3(m, eave - 0.24, o + 0.01), v3(a, eave, o - 0.01)], Vec3::NEG_Z);
        }
        b.pop();
    }
    b.with(brass());
    b.blob(1, |q| top + Vec3::Y * 0.07 + q * 0.09);
    b.pop();
}

/// Two storeys and a room on the roof; steps at its right side go up to a door somebody lets.
pub fn corner() -> Thing {
    let mut s = Site::new();
    let wall = lime(LIME);
    let front = [
        Hole::door(1.75, INDIGO).band(INDIGO),
        Hole::window(-1.55, 0.95).size(1.0, 1.25).shutters(INDIGO),
        Hole::window(-2.15, 3.72).flowers(1).shutters(INDIGO),
        Hole::window(0.05, 3.72).lit(0.3).shutters(INDIGO),
        Hole::window(2.15, 3.72).flowers(4).shutters(INDIGO),
    ];
    let right = [Hole::window(-1.5, 1.05).size(0.62, 0.80), Hole { fill: Fill::Door(OCHRE), ..Hole::door(1.55, OCHRE).at(3.0).size(0.92, 1.95) }, Hole::window(-0.6, 3.85).lit(5.0)];
    volume(&mut s, Vec3::ZERO, &Volume { w: 7.0, d: 5.6, h: 5.7, wall, holes: [&front, &right, &[Hole::window(-1.6, 3.7), Hole::window(1.6, 3.7), Hole::window(0.0, 1.1)], &[Hole::window(-1.2, 1.1), Hole::window(1.2, 3.7).round()]], ..Default::default() });
    let up = [Hole::window(-0.7, 0.75).size(0.72, 1.05), Hole::window(0.75, 0.75).size(0.72, 1.05).lit(0.3)];
    volume(&mut s, v3(-1.45, 5.7, -0.35), &Volume { w: 3.7, d: 4.6, h: 2.45, rim: 0.42, foot: -0.05, wall: lime(BONE), holes: [&up, &[Hole { sill: false, ..Hole::door(0.6, INDIGO).size(0.86, 1.86) }], &[], &[Hole::window(0.0, 0.8)]], ..Default::default() });
    s.b.at(v3(3.5, 0.0, 0.0), turn(PI * 0.5));
    let top = wall_steps(&mut s, v3(-2.55, 0.0, 0.0), 1.05, 3.0, 3.6, lime(BONE));
    s.b.with(stone_mat(BONE));
    s.b.cube(v3(top.x + 0.72, 1.3, 0.525), v3(0.72, 1.7, 0.525), 0.0);
    s.walk(v3(top.x - 0.05, 3.0, 0.525), v3(top.x + 1.44, 3.0, 0.525), 0.525);
    s.block(v3(top.x + 0.72, 1.3, 0.525), v3(0.72, 1.6, 0.52));
    let b = &mut s.b;
    railing(b, v3(top.x, 3.0, 1.0), v3(top.x + 1.40, 3.0, 1.0), 0.9);
    railing(b, v3(top.x + 1.40, 3.0, 1.0), v3(top.x + 1.40, 3.0, 0.08), 0.9);
    s.pot(v3(top.x + 1.15, 3.0, 0.72), 0.34, 1, 3);
    s.b.pop();
    s.b.at(Vec3::Z * 2.8, Quat::IDENTITY);
    beam_ends(&mut s.b, [-3.1, 3.1], 5.42);
    beam_ends(&mut s.b, [-3.1, 3.1], 2.92);
    worn_patch(&mut s.b, v3(0.1, 1.9, 0.0), 0.62, 3);
    wall_lamp(&mut s, v3(0.75, 2.25, 0.0), 8.0, 9.0);
    s.pot(v3(0.72, 0.0, 0.42), 0.46, 2, 8);
    s.pot(v3(-0.45, 0.0, 0.38), 0.34, 1, 9);
    s.pot(v3(3.0, 0.0, 0.40), 0.38, 0, 11);
    s.b.pop();
    // The roof is the best room of the house.
    tent(&mut s.b, v3(1.75, 5.7, -0.2), 2.7, 3.4, 2.5, [CREAM, BRICK]);
    s.pot(v3(3.0, 5.7, 1.95), 0.40, 0, 4);
    s.pot(v3(0.75, 5.7, 2.1), 0.36, 1, 5);
    chimney(&mut s, v3(-2.6, 8.15, -1.7), 0.85, 6);
    s.ivy(&[(-3.35, 0.5, 2.75, 0.50), (-3.45, 1.35, 2.75, 0.46), (-3.35, 2.2, 2.8, 0.42), (-3.45, 3.0, 2.8, 0.36), (-3.55, 1.6, 2.2, 0.42)], 7);
    s.block(v3(0.0, 4.0, 0.0), v3(3.55, 4.4, 2.85));
    settle(&mut s.b, 0, v2(0.004, -0.003), 0.10, 21);
    s.finish("corner house", FAR)
}

/// Four storeys on the ground of one: narrow, not quite upright, with a wooden room stuck to its front.
pub fn tower() -> Thing {
    let mut s = Site::new();
    let front = [Hole::door(-0.75, BRICK).band(BRICK), Hole::window(1.05, 1.15).size(0.62, 0.86), Hole::window(0.0, 3.5).size(0.92, 1.2).shutters(BRICK).flowers(2), Hole::window(0.9, 9.0).round().size(0.60, 1.05).lit(5.4), Hole::window(-0.9, 9.0).round().size(0.60, 1.05).lit(5.4)];
    let right = [Hole::window(-0.8, 2.3).size(0.6, 0.9), Hole::window(0.9, 4.6).size(0.6, 0.9).lit(0.3), Hole::window(-0.7, 6.7).size(0.7, 1.05), Hole::window(0.0, 9.0).round().size(0.60, 1.05)];
    let left = [Hole::window(0.6, 3.4).size(0.7, 1.0), Hole::window(-0.8, 6.4).size(0.7, 1.0).shutters(BRICK), Hole::window(0.0, 9.0).round().size(0.60, 1.05)];
    volume(&mut s, Vec3::ZERO, &Volume { w: 4.5, d: 4.5, h: 10.6, rim: 0.7, wall: lime(BONE), holes: [&front, &right, &[Hole::window(0.0, 5.0), Hole::window(0.0, 9.0).round().size(0.60, 1.05)], &left], ..Default::default() });
    s.b.at(Vec3::Z * 2.25, Quat::IDENTITY);
    // The wooden room: slats, a lamp behind them, a roof of tin.
    let b = &mut s.b;
    b.with(glow(0xffb765, 3.4));
    b.cube(v3(0.0, 6.55, 0.52), v3(1.12, 0.70, 0.50), 0.0);
    b.with(plank_mat(INDIGO));
    b.cube(v3(0.0, 5.62, 0.58), v3(1.24, 0.30, 0.60), 0.0);
    b.cube(v3(0.0, 7.36, 0.58), v3(1.24, 0.14, 0.60), 0.0);
    for i in 0..=8 {
        let x = -1.18 + 0.295 * i as f32;
        b.cube(v3(x, 6.55, 1.13), v3(0.035, 0.80, 0.035), 0.0);
    }
    for e in [-1.0f32, 1.0] {
        for i in 0..3 {
            b.cube(v3(e * 1.19, 6.55, 0.18 + 0.33 * i as f32), v3(0.035, 0.80, 0.035), 0.0);
        }
    }
    b.cube(v3(0.0, 6.55, 1.14), v3(1.2, 0.03, 0.03), 0.0);
    b.with(dab(0x55606e));
    b.quad(v3(-1.40, 7.46, 1.34), v3(1.40, 7.46, 1.34), v3(1.28, 7.95, 0.0), v3(-1.28, 7.95, 0.0));
    b.tri3(v3(1.40, 7.46, 1.34), v3(1.40, 7.46, 0.0), v3(1.28, 7.95, 0.0));
    b.tri3(v3(-1.40, 7.46, 0.0), v3(-1.40, 7.46, 1.34), v3(-1.28, 7.95, 0.0));
    b.with(beam_mat(POST));
    for x in [-0.95f32, 0.0, 0.95] {
        b.timber(v3(x, 4.55, 0.02), v3(x, 5.32, 0.95), 0.11);
    }
    beam_ends(b, [-1.8, 1.8], 8.35);
    beam_ends(b, [-1.8, 1.8], 10.4);
    worn_patch(b, v3(1.1, 4.7, 0.0), 0.5, 13);
    wall_lamp(&mut s, v3(0.15, 2.35, 0.0), 8.0, 9.0);
    s.pot(v3(0.35, 0.0, 0.36), 0.40, 1, 21);
    s.pot(v3(1.55, 0.0, 0.42), 0.50, 2, 23);
    s.b.pop();
    tent(&mut s.b, v3(0.0, 10.6, 0.0), 3.6, 3.6, 3.1, [CREAM, INDIGO]);
    // The flag says that somebody is at home.
    s.b.with(beam_mat(POST));
    s.b.timber(v3(0.0, 13.7, 0.0), v3(0.0, 15.2, 0.0), 0.06);
    pennon(&mut s.b, v3(0.0, 15.1, 0.0), 1.5, BRICK);
    chimney(&mut s, v3(-1.6, 10.9, -1.6), 0.8, 31);
    s.block(v3(0.0, 5.5, 0.0), v3(2.32, 6.0, 2.32));
    settle(&mut s.b, 0, v2(0.022, 0.008), 0.10, 33);
    s.finish("tower house", FAR)
}

/// A long flag flying along +X from a pole at `at`.
pub fn pennon(b: &mut Builder, at: Vec3, len: f32, c: u32) {
    b.with(sailcloth(c));
    let n = 6;
    let p = |t: f32, e: f32| at + v3(0.04 + len * t, -0.22 + e * 0.22 * (1.0 - t * 0.92) - 0.10 * t, 0.16 * (t * 7.0).sin() * t);
    for i in 0..n {
        let (a, c) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        for side in [1.0f32, -1.0] {
            let z = Vec3::Z * 0.006 * side;
            let q = [p(a, -1.0) + z, p(c, -1.0) + z, p(c, 1.0) + z, p(a, 1.0) + z];
            let v0 = b.mesh.verts.len();
            if side > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[1], q[0], q[3], q[2]) }
            for (k, v) in b.mesh.verts[v0..].iter_mut().enumerate() {
                let far = if (side > 0.0) == [false, true, true, false][k] { c } else { a };
                v.normal[3] = snorm16(far * 0.35);
            }
        }
    }
}

/// One long storey with two deep arches for somebody's trade, and a small room on one end of the roof.
pub fn shop(cloth: [u32; 2]) -> Thing {
    let mut s = Site::new();
    let wall = lime(LIME);
    let front = [Hole::arch(-2.7, 2.9, 2.75, 1.7), Hole::arch(0.9, 2.3, 2.45, 1.4), Hole::door(3.65, OCHRE)];
    volume(&mut s, Vec3::ZERO, &Volume { w: 10.0, d: 5.4, h: 3.45, wall, holes: [&front, &[Hole::window(0.0, 1.05)], &[Hole::window(-2.6, 1.2), Hole::window(1.4, 1.2)], &[Hole::window(0.4, 1.1).shutters(OCHRE)]], ..Default::default() });
    let up = [Hole::window(-0.85, 0.85).shutters(OCHRE), Hole::window(1.05, 0.85).flowers(6)];
    volume(&mut s, v3(2.6, 3.45, -0.35), &Volume { w: 4.3, d: 4.4, h: 2.75, rim: 0.45, foot: -0.05, wall: lime(BONE), holes: [&up, &[Hole::window(0.0, 0.9)], &[Hole::window(0.6, 0.9)], &[Hole { sill: false, ..Hole::door(0.9, OCHRE).size(0.86, 1.88) }]], ..Default::default() });
    s.b.at(Vec3::Z * 2.7, Quat::IDENTITY);
    awning(&mut s.b, [-4.55, 2.35], [3.32, 2.62], 1.75, cloth);
    beam_ends(&mut s.b, [-4.6, 4.6], 3.40);
    // Goods, on the sill of the arch and in front of it.
    counter(&mut s, v3(-2.7, 0.0, -0.10), 2.7, 7);
    s.pot(v3(-0.72, 0.0, 0.34), 0.42, 0, 31);
    s.pot(v3(2.55, 0.0, 0.36), 0.44, 2, 32);
    s.pot(v3(4.55, 0.0, 0.34), 0.34, 1, 33);
    wall_lamp(&mut s, v3(2.72, 2.3, 0.0), 8.0, 9.0);
    s.shine(v3(-2.7, 2.0, -0.6), 5.0, 5.0);
    s.b.pop();
    s.b.at(v3(-2.2, 3.45, 0.0), Quat::IDENTITY);
    s.pot(v3(-2.2, 0.0, 1.9), 0.42, 1, 34);
    s.pot(v3(-1.5, 0.0, 2.1), 0.30, 0, 35);
    s.pot(v3(1.9, 0.0, 1.9), 0.36, 0, 36);
    ladder(&mut s.b, v3(1.7, 0.0, -1.5), v3(2.45, 3.3, -1.5), 0.42);
    s.b.pop();
    chimney(&mut s, v3(4.2, 6.2, -1.9), 0.9, 37);
    s.block(v3(0.0, 1.6, -0.0), v3(5.05, 2.2, 2.75));
    s.blaze(&[(4.75, 3.3, 2.75, 0.42), (4.6, 2.7, 2.82, 0.40), (4.85, 2.2, 2.75, 0.34), (4.2, 3.55, 2.7, 0.36)], 38);
    settle(&mut s.b, 0, v2(-0.003, 0.0), 0.09, 41);
    s.finish("shop", FAR)
}

/// A plank counter with baskets on it, across +X, its front at z = 0.
fn counter(s: &mut Site, at: Vec3, w: f32, seed: u64) {
    let mut r = Rng::new(seed);
    s.b.at(at, Quat::IDENTITY);
    s.b.with(plank_mat(PLANK));
    s.b.cube(v3(0.0, 0.44, -0.30), v3(w * 0.5 - 0.06, 0.42, 0.24), 0.0);
    s.b.cube(v3(0.0, 0.89, -0.28), v3(w * 0.5 - 0.02, 0.035, 0.36), 0.01);
    let n = (w / 0.62) as i32;
    for i in 0..n {
        let c = v3(lerp(-w * 0.5 + 0.4, w * 0.5 - 0.4, i as f32 / (n - 1) as f32), 0.92, -0.26);
        s.b.at(c, turn(r.f() * TAU));
        s.b.with(Mat::hex(0xc99a5a, layer::CLOTH, 0.9).tint(1.2));
        s.b.lathe(&[(0.17, 0.0), (0.24, 0.13), (0.22, 0.13), (0.15, 0.05)], 9, true);
        let fruit = [0xe2543cu32, 0xf0a63a, 0x9ab84a, 0xd9c08a, 0x8a4a7a][r.below(5)];
        for k in 0..7 {
            let a = k as f32 * 2.4;
            let d = (k as f32 / 7.0).sqrt() * 0.15;
            s.b.with(dab(fruit).tint(r.range(0.88, 1.08)));
            s.b.blob(1, |q| v3(a.cos() * d, 0.15 - d * 0.2, a.sin() * d) + q * 0.062);
        }
        s.b.pop();
    }
    s.b.pop();
}

/// One room under a white vault, with an eye over the door.
pub fn vault() -> Thing {
    let mut s = Site::new();
    let wall = lime(LIME);
    let (w, d, h) = (5.6, 6.6, 2.75);
    let r = w * 0.5;
    let front = [Hole::door(0.0, INDIGO).size(1.15, 2.25).band(INDIGO), Hole::window(-1.75, 0.95).size(0.72, 0.95), Hole::window(1.75, 0.95).size(0.72, 0.95).lit(0.3)];
    volume(&mut s, Vec3::ZERO, &Volume { w, d, h, rim: 0.0, wall, holes: [&front, &[Hole::window(-1.6, 1.0), Hole::window(1.6, 1.0)], &[], &[Hole::window(0.0, 1.0)]], ..Default::default() });
    let b = &mut s.b;
    let n = 14;
    let arc = |i: usize, k: f32| {
        let a = PI - i as f32 / n as f32 * PI;
        v3(a.cos() * r * k, h + a.sin() * r * 0.86 * k, 0.0)
    };
    for i in 0..n {
        let (p, q) = (arc(i, 1.0), arc(i + 1, 1.0));
        b.with(wall);
        let id = [(p, d * 0.5, i), (q, d * 0.5, i + 1), (q, -d * 0.5, i + 1), (p, -d * 0.5, i)].map(|(c, z, i)| {
            let a = PI - i as f32 / n as f32 * PI;
            b.vert(c + Vec3::Z * z, v3(a.cos(), a.sin(), 0.0), v2(i as f32 * 0.6, z))
        });
        b.quad_idx(id[0], id[1], id[2], id[3]);
        for e in [1.0f32, -1.0] {
            let z = Vec3::Z * d * 0.5 * e;
            if e > 0.0 { b.tri3(v3(0.0, h, 0.0) + z, q + z, p + z) } else { b.tri3(v3(0.0, h, 0.0) + z, p + z, q + z) }
            // A rib along both ends.
            b.with(wall.tint(1.05));
            b.beam(arc(i, 1.03) + z, arc(i + 1, 1.03) + z, 0.34, 0.24, Vec3::Y, 0.05);
            b.with(wall);
        }
    }
    b.at(v3(0.0, h + 1.05, d * 0.5), Quat::from_rotation_x(PI * 0.5));
    b.with(glass(5.2));
    b.disc(0.05, 0.42, 14, true);
    b.with(stone_mat(BONE));
    b.lathe(&[(0.40, 0.0), (0.40, 0.14), (0.58, 0.14), (0.58, 0.0)].iter().rev().copied().collect::<Vec<_>>(), 14, true);
    b.pop();
    b.with(dab(CREAM));
    b.cube(v3(0.0, h + 1.05, d * 0.5 + 0.07), v3(0.40, 0.022, 0.02), 0.0);
    b.cube(v3(0.0, h + 1.05, d * 0.5 + 0.07), v3(0.022, 0.40, 0.02), 0.0);
    s.b.at(Vec3::Z * d * 0.5, Quat::IDENTITY);
    wall_lamp(&mut s, v3(-0.95, 2.35, 0.0), 8.0, 9.0);
    s.pot(v3(-1.05, 0.0, 0.40), 0.46, 0, 51);
    s.pot(v3(1.05, 0.0, 0.40), 0.46, 0, 52);
    s.pot(v3(1.62, 0.0, 0.36), 0.30, 1, 53);
    // A bench along the wall, whitewashed with the rest.
    s.b.with(wall);
    s.b.cube(v3(-2.0, 0.22, 0.26), v3(0.72, 0.24, 0.26), 0.06);
    s.b.pop();
    s.blaze(&[(2.75, 0.6, 3.25, 0.42), (2.85, 1.35, 3.30, 0.46), (2.7, 2.1, 3.35, 0.50), (2.3, 2.75, 3.40, 0.50), (1.7, 3.15, 3.42, 0.42), (2.75, 2.75, 3.0, 0.46)], 54);
    chimney(&mut s, v3(-1.5, 4.3, -1.6), 0.95, 55);
    s.block(v3(0.0, 2.2, 0.0), v3(2.85, 2.8, 3.38));
    settle(&mut s.b, 0, v2(0.0, 0.003), 0.08, 57);
    s.finish("vault house", FAR)
}

/// One stone of the great arch, where it came to rest, and what somebody made of it.
pub fn boulder_house() -> Thing {
    let mut s = Site::new();
    let half = v3(4.5, 3.5, 3.5);
    s.b.at(v3(0.0, 2.75, 0.0), tip(0.115));
    fallen(&mut s.b, half, 0.22, 1.0, 61);
    s.b.pop();
    // It lies on two smaller ones, which nobody has asked.
    s.b.at(v3(3.3, -0.1, 1.4), turn(0.5) * tip(-0.2));
    fallen(&mut s.b, v3(1.6, 0.8, 1.9), 0.12, 0.92, 62);
    s.b.pop();
    let z = half.z * 0.985;
    s.b.at(Vec3::Z * z, Quat::IDENTITY);
    let b = &mut s.b;
    // The door stands upright, whatever the house does.
    b.with(lime(LIME));
    let o = |k: f32, up: f32| -> Vec<Vec3> { [(-0.62f32, 0.0f32), (0.62, 0.0), (0.62, 1.75), (0.38, 2.15), (-0.38, 2.15), (-0.62, 1.75)].map(|p| v3(p.0 * k - 0.6, p.1 * up, 0.0)).to_vec() };
    b.facet(&o(1.42, 1.13).iter().map(|p| *p + Vec3::Z * 0.10).collect::<Vec<_>>(), Vec3::Z);
    b.with(plank_mat(BRICK).tint(1.1));
    let ids: Vec<u32> = o(1.0, 1.0).iter().map(|p| b.vert(*p + Vec3::Z * 0.13, Vec3::Z, v2(p.x, p.y))).collect();
    for k in 1..ids.len() - 1 {
        b.tri(ids[0], ids[k], ids[k + 1]);
    }
    b.with(iron());
    for y in [0.45f32, 1.45] {
        b.cube(v3(-0.72, y, 0.145), v3(0.44, 0.035, 0.012), 0.0);
    }
    b.with(stone_mat(BONE));
    b.cube(v3(-0.6, -0.02, 0.50), v3(0.95, 0.14, 0.50), 0.02);
    for (i, (x, y)) in [(1.6f32, 1.25f32), (-2.7, 1.6), (0.75, 3.9), (-1.6, 4.1), (2.9, 3.6)].into_iter().enumerate() {
        super::wall::burrow(&mut s, v3(x, y, 0.07), 600 + i as u64);
    }
    wall_lamp(&mut s, v3(0.45, 2.3, 0.05), 8.0, 9.0);
    s.pot(v3(-1.95, 0.0, 0.40), 0.46, 1, 63);
    s.pot(v3(0.62, 0.0, 0.46), 0.52, 2, 64);
    s.b.pop();
    // Up there it is level, because somebody could not stand it any more.
    let b = &mut s.b;
    let y = 6.95;
    b.with(plank_mat(PLANK));
    b.cube(v3(-0.2, y, 0.0), v3(3.5, 0.05, 2.7), 0.0);
    b.with(beam_mat(POST));
    for (x, h) in [(-3.4f32, 1.35f32), (-1.2, 1.0), (1.0, 0.75), (3.0, 0.5)] {
        for z in [-2.4f32, 2.4] {
            b.timber(v3(x, y - h, z), v3(x, y, z), 0.13);
        }
        b.timber(v3(x, y - 0.10, -2.7), v3(x, y - 0.10, 2.7), 0.11);
    }
    railing(b, v3(-3.6, y + 0.05, 2.6), v3(3.2, y + 0.05, 2.6), 0.9);
    railing(b, v3(3.2, y + 0.05, 2.6), v3(3.2, y + 0.05, -2.6), 0.9);
    railing(b, v3(-3.6, y + 0.05, -2.6), v3(-3.6, y + 0.05, 2.6), 0.9);
    tent(b, v3(-1.2, y + 0.05, -0.3), 3.6, 3.6, 2.7, [CREAM, CREAM]);
    s.pot(v3(2.6, y + 0.05, 1.9), 0.46, 2, 65);
    s.pot(v3(1.8, y + 0.05, 2.1), 0.36, 1, 66);
    // A stove pipe finds its way out at the side.
    s.b.with(iron());
    s.b.tube(&[v3(4.2, 3.4, -0.8), v3(5.0, 3.5, -0.8), v3(5.15, 3.8, -0.8), v3(5.15, 8.2, -0.8)], &[0.13; 4], 8, 1.0, Vec3::Z, true);
    s.b.at(v3(5.15, 8.2, -0.8), Quat::IDENTITY);
    s.b.lathe(&[(0.0, 0.34), (0.26, 0.14), (0.24, 0.12), (0.0, 0.22)].iter().rev().copied().collect::<Vec<_>>(), 8, true);
    s.b.pop();
    s.smoke.push(v3(5.15, 8.7, -0.8));
    s.ivy(&[(4.2, 0.6, 3.1, 0.7), (4.4, 1.6, 2.9, 0.66), (4.45, 2.6, 2.6, 0.6), (4.6, 1.2, 1.9, 0.7)], 67);
    s.block(v3(0.0, 3.0, 0.0), v3(4.7, 3.8, 3.55));
    s.block(v3(4.2, 0.4, 1.5), v3(1.0, 0.6, 1.9));
    s.finish("house in a stone", FAR)
}

/// Three houses on top of one another against something high behind them. Each has the roof of the one below
/// for a garden.
pub fn stack() -> Thing {
    let mut s = Site::new();
    let a = [Hole::arch(-2.9, 2.1, 2.35, 1.2), Hole::door(-0.6, OCHRE).band(OCHRE), Hole::window(1.35, 1.0).shutters(OCHRE), Hole::window(3.3, 1.0).lit(0.3)];
    volume(&mut s, v3(0.0, 0.0, 0.0), &Volume { w: 9.4, d: 6.2, h: 3.35, wall: lime(LIME), holes: [&a, &[Hole::window(-0.8, 1.0), Hole::window(1.4, 1.0)], &[], &[Hole::window(0.9, 1.0)]], ..Default::default() });
    let c = [Hole::window(-2.0, 0.9).shutters(INDIGO).flowers(3), Hole { sill: false, ..Hole::door(0.0, INDIGO) }, Hole::window(1.9, 0.9).size(1.1, 1.25).shutters(INDIGO)];
    volume(&mut s, v3(-0.9, 3.35, -0.95), &Volume { w: 7.0, d: 4.3, h: 3.15, foot: -0.05, wall: lime(BONE), holes: [&c, &[Hole::window(0.0, 1.0)], &[], &[Hole::window(0.4, 1.0)]], ..Default::default() });
    let e = [Hole::window(-0.9, 0.9).round().size(0.74, 1.3), Hole::window(0.9, 0.9).round().size(0.74, 1.3)];
    volume(&mut s, v3(0.9, 6.5, -1.25), &Volume { w: 4.1, d: 3.6, h: 2.95, rim: 0.42, foot: -0.05, wall: lime(LIME), holes: [&e, &[Hole::window(0.0, 0.9).round().size(0.74, 1.3)], &[], &[Hole { sill: false, ..Hole::door(0.4, BRICK).size(0.86, 1.86) }]], ..Default::default() });
    s.b.at(Vec3::Z * 3.1, Quat::IDENTITY);
    beam_ends(&mut s.b, [-4.3, 4.3], 3.12);
    wall_lamp(&mut s, v3(0.35, 2.3, 0.0), 8.0, 9.0);
    worn_patch(&mut s.b, v3(-4.05, 1.1, 0.0), 0.42, 71);
    s.pot(v3(-1.55, 0.0, 0.38), 0.44, 1, 72);
    s.pot(v3(0.55, 0.0, 0.38), 0.36, 0, 73);
    s.pot(v3(4.25, 0.0, 0.42), 0.50, 2, 74);
    awning(&mut s.b, [-4.1, -1.75], [2.95, 2.45], 1.2, [BRICK, CREAM]);
    s.b.pop();
    s.b.at(v3(-0.9, 3.35, 1.2), Quat::IDENTITY);
    beam_ends(&mut s.b, [-3.2, 3.2], 2.95);
    s.pot(v3(-2.9, 0.0, 1.0), 0.44, 0, 75);
    s.pot(v3(1.1, 0.0, 0.42), 0.36, 1, 76);
    s.pot(v3(4.6, 0.0, 1.0), 0.52, 2, 77);
    s.b.pop();
    // Outside from storey to storey.
    s.b.at(v3(2.62, 3.35, -0.1), turn(PI * 0.5));
    wall_steps(&mut s, v3(-1.0, 0.0, 0.0), 0.9, 3.1, 3.0, lime(BONE));
    s.b.pop();
    s.walks.clear();
    s.blocks.clear();
    s.b.at(v3(0.9, 6.5, 0.55), Quat::IDENTITY);
    balcony(&mut s.b, v3(0.0, 0.75, 0.0), 3.4, 0.75);
    s.b.pop();
    tent(&mut s.b, v3(-2.9, 6.5, -1.0), 2.5, 3.2, 2.4, [INDIGO, CREAM]);
    chimney(&mut s, v3(2.1, 9.45, -2.2), 0.9, 78);
    chimney(&mut s, v3(-3.9, 6.6, -2.6), 0.8, 79);
    s.blaze(&[(-4.6, 3.4, 3.0, 0.50), (-4.75, 2.7, 3.1, 0.46), (-4.6, 2.0, 3.15, 0.40), (-4.0, 3.65, 2.9, 0.44), (-3.4, 3.75, 2.8, 0.36)], 80);
    s.block(v3(0.0, 4.6, 0.0), v3(4.75, 5.2, 3.15));
    settle(&mut s.b, 0, v2(-0.004, 0.0), 0.10, 81);
    s.finish("stacked houses", FAR)
}

/// The ordinary one: a door, windows, and tiles that somebody had left over.
pub fn tiled(trim: u32) -> Thing {
    let mut s = Site::new();
    let front = [Hole::door(-1.35, trim), Hole::window(1.2, 0.95).size(1.05, 1.2).shutters(trim), Hole::window(-1.35, 3.35).shutters(trim), Hole::window(1.2, 3.35).size(1.05, 1.1).shutters(trim).flowers(5)];
    volume(&mut s, Vec3::ZERO, &Volume { w: 5.9, d: 5.2, h: 5.0, rim: 0.05, wall: lime(LIME), holes: [&front, &[Hole::window(-0.8, 1.0), Hole::window(1.0, 3.3).lit(0.3)], &[Hole::window(-1.2, 3.3), Hole::window(1.2, 3.3)], &[Hole::window(0.8, 1.0), Hole::window(-0.9, 3.3)]], ..Default::default() });
    // The back wall is higher, and so are the sides towards it.
    let b = &mut s.b;
    b.with(lime(LIME));
    let (x, z, y0, y1) = (2.95, 2.6, 5.04, 6.85);
    b.tri3(v3(x, y0, z), v3(x, y0, -z), v3(x, y1, -z));
    b.tri3(v3(-x, y0, -z), v3(-x, y0, z), v3(-x, y1, -z));
    b.quad(v3(x, y0, -z), v3(-x, y0, -z), v3(-x, y1, -z), v3(x, y1, -z));
    lean_to(b, 5.9, 5.2, y0, y1, 0xc9654a);
    s.b.at(Vec3::Z * z, Quat::IDENTITY);
    beam_ends(&mut s.b, [-2.5, 2.5], 2.75);
    worn_patch(&mut s.b, v3(2.35, 0.75, 0.0), 0.46, 91);
    wall_lamp(&mut s, v3(-0.35, 2.3, 0.0), 8.0, 9.0);
    s.pot(v3(-2.45, 0.0, 0.40), 0.44, 0, 92);
    s.pot(v3(-0.25, 0.0, 0.36), 0.36, 1, 93);
    // The bench everybody has in front of the house.
    s.b.with(plank_mat(PLANK));
    s.b.cube(v3(1.2, 0.45, 0.34), v3(0.80, 0.03, 0.17), 0.0);
    s.b.with(beam_mat(POST));
    for e in [0.6f32, 1.8] {
        s.b.cube(v3(e, 0.21, 0.34), v3(0.05, 0.21, 0.14), 0.0);
    }
    s.b.pop();
    chimney(&mut s, v3(1.9, 6.35, -1.5), 0.95, 94);
    s.ivy(&[(2.9, 0.5, 2.5, 0.46), (3.0, 1.3, 2.45, 0.46), (2.95, 2.1, 2.55, 0.42), (3.0, 2.9, 2.5, 0.38), (3.05, 1.7, 1.9, 0.44)], 95);
    s.block(v3(0.0, 2.8, 0.0), v3(3.0, 3.3, 2.68));
    settle(&mut s.b, 0, v2(0.006, 0.004), 0.10, 97);
    s.finish("tiled house", FAR)
}

/// Three arches one can walk under, a row of rooms above them with a gallery in front, and a sail over the
/// half of the roof where everybody sits.
pub fn arcade() -> Thing {
    let mut s = Site::new();
    let (w, d) = (10.4, 6.4);
    let wall = lime(LIME);
    let front = [Hole::arch(-3.3, 2.7, 2.75, 2.3), Hole::arch(0.0, 2.7, 2.75, 2.3), Hole::arch(3.3, 2.7, 2.75, 2.3)];
    volume(&mut s, Vec3::ZERO, &Volume { w, d, h: 6.4, wall, holes: [&front, &[Hole::window(-1.6, 1.0), Hole::window(1.2, 4.0).shutters(BRICK)], &[Hole::window(-3.0, 4.0), Hole::window(0.0, 4.0), Hole::window(3.0, 4.0)], &[Hole::window(1.6, 1.0), Hole::window(-1.0, 4.0).shutters(BRICK)]], ..Default::default() });
    // The rooms look out on to the gallery.
    s.b.at(Vec3::Z * d * 0.5, Quat::IDENTITY);
    for (i, x) in [-3.6f32, -1.2, 1.2, 3.6].into_iter().enumerate() {
        let h = if i % 2 == 0 { Hole { sill: false, ..Hole::window(x, 3.62).size(0.90, 1.95) } } else { Hole::window(x, 4.35) };
        let b = &mut s.b;
        b.with(glass(if i == 2 { 0.3 } else { 5.0 }));
        b.quad(v3(x - h.w * 0.5, h.y, 0.03), v3(x + h.w * 0.5, h.y, 0.03), v3(x + h.w * 0.5, h.y + h.h, 0.03), v3(x - h.w * 0.5, h.y + h.h, 0.03));
        b.with(dab(BRICK));
        for e in [-1.0f32, 0.0, 1.0] {
            b.cube(v3(x + e * h.w * 0.5, h.y + h.h * 0.5, 0.05), v3(0.035, h.h * 0.5, 0.045), 0.0);
        }
        for k in 0..4 {
            b.cube(v3(x, h.y + h.h * k as f32 / 3.0, 0.05), v3(h.w * 0.5 + 0.035, 0.03, 0.04), 0.0);
        }
    }
    balcony(&mut s.b, v3(0.0, 3.60, 0.0), 9.6, 1.25);
    let b = &mut s.b;
    b.with(beam_mat(POST));
    for i in 0..5 {
        let x = lerp(-4.7, 4.7, i as f32 / 4.0);
        b.timber(v3(x, 3.6, 1.18), v3(x, 6.0, 1.18), 0.10);
    }
    b.timber(v3(-4.85, 6.0, 1.18), v3(4.85, 6.0, 1.18), 0.11);
    lean_to_at(b, 10.0, v3(0.0, 6.02, 1.45), v3(0.0, 6.62, -0.05));
    s.pot(v3(-4.2, 3.6, 0.85), 0.36, 1, 101);
    s.pot(v3(2.4, 3.6, 0.85), 0.40, 0, 102);
    s.flower_box(v3(0.0, 4.55, 1.34), 1.6, 9);
    for x in [-1.65f32, 1.65] {
        wall_lamp(&mut s, v3(x, 2.45, 0.0), 8.0, 7.0);
    }
    s.b.pop();
    s.shine(v3(0.0, 2.2, 1.9), 7.0, 7.0);
    chimney(&mut s, v3(-4.2, 6.4, -2.0), 0.95, 103);
    chimney(&mut s, v3(1.0, 6.4, -2.4), 0.85, 104);
    tent(&mut s.b, v3(2.9, 6.4, -0.6), 3.6, 3.8, 2.5, [CREAM, OCHRE]);
    s.pot(v3(-1.0, 6.4, 2.1), 0.44, 2, 105);
    // One may stand under the arches: only what is behind them is solid.
    s.block(v3(0.0, 1.5, -1.15), v3(w * 0.5 + 0.05, 2.0, 2.1));
    for x in [-4.95f32, -1.65, 1.65, 4.95] {
        s.block(v3(x, 1.5, 2.1), v3(if x.abs() > 3.0 { 0.28 } else { 0.32 }, 2.0, 1.15));
    }
    s.block(v3(0.0, 5.2, 0.0), v3(w * 0.5 + 0.05, 1.7, d * 0.5));
    settle(&mut s.b, 0, v2(0.0, 0.002), 0.08, 107);
    s.finish("arcade", FAR)
}

/// A narrow strip of tiles from `low` up to `high`, `w` wide.
fn lean_to_at(b: &mut Builder, w: f32, low: Vec3, high: Vec3) {
    let long = low.distance(high);
    let n = Vec3::X.cross(high - low).normalize();
    let n = if n.y < 0.0 { -n } else { n };
    b.with(Mat::hex(0xc9654a, layer::ROOF, 0.85).tint(1.5));
    let x = Vec3::X * w * 0.5;
    let id = [(low - x, 0.0f32), (low + x, 0.0), (high + x, long), (high - x, long)].map(|(p, v)| b.vert(p + n * 0.07, n, v2(p.x, v)));
    b.quad_idx(id[0], id[1], id[2], id[3]);
    b.with(plank_mat(POST));
    b.ao = 0.6;
    b.quad(low + x, low - x, high - x, high + x);
    b.ao = 1.0;
    b.with(dab(0x7a3a2a));
    b.quad(low - x, low + x, low + x + n * 0.07, low - x + n * 0.07);
}

/// What hangs on the wall itself, like nests: rooms on struts, 0 small, 1 high, 2 broad. The wall is at
/// z = 0, y = 0 is the floor.
pub fn nest(kind: usize) -> Thing {
    let mut s = Site::new();
    let struts = |b: &mut Builder, w: f32, d: f32| {
        b.with(beam_mat(POST));
        let n = (w / 1.5).round() as i32;
        for i in 0..=n {
            let x = lerp(-w * 0.5 + 0.2, w * 0.5 - 0.2, i as f32 / n as f32);
            b.timber(v3(x, -0.18, -0.3), v3(x, -0.18, d + 0.12), 0.17);
            b.timber(v3(x, -2.0, 0.0), v3(x, -0.22, d * 0.82), 0.14);
        }
        b.with(plank_mat(PLANK));
        b.cube(v3(0.0, -0.05, d * 0.5), v3(w * 0.5 + 0.12, 0.06, d * 0.5 + 0.10), 0.0);
    };
    match kind {
        0 => {
            let (w, d) = (3.6, 2.5);
            struts(&mut s.b, w, d);
            let f = [Hole::window(-0.75, 0.75).shutters(BRICK), Hole::window(0.95, 0.75).flowers(2)];
            volume(&mut s, Vec3::Z * d * 0.5, &Volume { w, d, h: 2.3, rim: 0.05, foot: 0.0, wall: lime(LIME), holes: [&f, &[Hole::window(0.0, 0.8).size(0.7, 1.0)], &[], &[Hole::window(0.0, 0.8).size(0.7, 1.0)]], ..Default::default() });
            s.b.at(Vec3::Z * d * 0.5, Quat::IDENTITY);
            s.b.with(lime(LIME));
            let (x, z) = (w * 0.5, d * 0.5);
            s.b.tri3(v3(x, 2.35, z), v3(x, 2.35, -z), v3(x, 3.2, -z));
            s.b.tri3(v3(-x, 2.35, -z), v3(-x, 2.35, z), v3(-x, 3.2, -z));
            lean_to(&mut s.b, w, d, 2.35, 3.2, 0xc9654a);
            s.b.pop();
            chimney(&mut s, v3(1.1, 2.9, 0.7), 0.8, 111);
        }
        1 => {
            let (w, d) = (3.1, 2.4);
            struts(&mut s.b, w, d);
            let f = [Hole::window(0.0, 0.8).size(1.0, 1.25).shutters(INDIGO), Hole::window(-0.6, 3.5).round().size(0.7, 1.2), Hole::window(0.7, 3.5).round().size(0.7, 1.2).lit(0.3)];
            volume(&mut s, Vec3::Z * d * 0.5, &Volume { w, d, h: 5.4, rim: 0.45, foot: 0.0, wall: lime(BONE), holes: [&f, &[Hole::window(0.0, 3.5).size(0.6, 1.0)], &[], &[Hole::window(0.0, 0.9).size(0.6, 1.0)]], ..Default::default() });
            s.b.at(Vec3::Z * d, Quat::IDENTITY);
            balcony(&mut s.b, v3(0.0, 3.0, 0.0), 2.6, 0.9);
            s.pot(v3(0.9, 3.0, 0.5), 0.34, 1, 121);
            s.b.pop();
            tent(&mut s.b, v3(0.0, 5.4, 1.2), 2.6, 1.9, 2.0, [CREAM, BRICK]);
            chimney(&mut s, v3(-1.1, 5.5, 0.4), 0.7, 122);
        }
        _ => {
            let (w, d) = (6.2, 2.6);
            struts(&mut s.b, w, d + 1.1);
            let f = [Hole::window(-2.0, 0.8).shutters(OCHRE), Hole { sill: false, ..Hole::door(0.0, OCHRE) }, Hole::window(2.0, 0.8).shutters(OCHRE)];
            volume(&mut s, Vec3::Z * d * 0.5, &Volume { w, d, h: 2.75, foot: 0.0, wall: lime(LIME), holes: [&f, &[Hole::window(0.0, 0.9)], &[], &[Hole::window(0.0, 0.9)]], ..Default::default() });
            s.b.at(Vec3::Z * d, Quat::IDENTITY);
            s.b.with(plank_mat(PLANK));
            s.b.cube(v3(0.0, -0.05, 0.6), v3(w * 0.5 + 0.12, 0.06, 0.66), 0.0);
            railing(&mut s.b, v3(-w * 0.5, 0.0, 1.18), v3(w * 0.5, 0.0, 1.18), 0.9);
            beam_ends(&mut s.b, [-2.8, 2.8], 2.7);
            wall_lamp(&mut s, v3(0.95, 2.1, 0.0), 10.0, 9.0);
            s.pot(v3(-2.7, 0.0, 0.75), 0.42, 2, 131);
            s.pot(v3(2.75, 0.0, 0.80), 0.36, 1, 132);
            s.b.pop();
            chimney(&mut s, v3(2.3, 2.8, 0.7), 0.85, 133);
            s.blaze(&[(-2.9, 2.9, 2.6, 0.45), (-3.1, 2.3, 2.7, 0.42), (-2.3, 3.1, 2.5, 0.42), (-3.05, 1.7, 2.7, 0.34)], 134);
        }
    }
    s.finish("nest", FAR)
}
