//! What more than one region is made with: ropes and what hangs from them, things that lean, a level spot.

use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use crate::wild::Post;
use crate::world::Placer;
use glam::{Quat, Vec2, Vec3};

pub const ROPE: u32 = 0x9a7b52;
/// The red of a stamp, as cloth that has been out in the sun.
pub const RED: u32 = 0xd8432a;

/// A point on a rope from `a` to `b` that hangs `sag` metres low in its middle.
pub fn hang(a: Vec3, b: Vec3, sag: f32, t: f32) -> Vec3 {
    a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t)
}

pub fn rope(b: &mut Builder, from: Vec3, to: Vec3, sag: f32, r: f32, n: usize) {
    let pts: Vec<Vec3> = (0..=n).map(|i| hang(from, to, sag, i as f32 / n as f32)).collect();
    b.tube(&pts, &vec![r; n + 1], 4, 1.0, Vec3::Y, false);
}

/// Cloth: seen from both sides, with light coming through. Goes among the leaves of a model.
pub fn cloth(color: u32) -> Mat {
    Mat::hex(color, layer::CLOTH, 0.92).model(model::FOLIAGE)
}

/// Cloth over a grid: `at` gives a point for u and v from 0 to 1, `loose` how much the wind may do there.
pub fn sail(b: &mut Builder, nu: usize, nv: usize, at: impl Fn(f32, f32) -> Vec3, loose: impl Fn(f32, f32) -> f32) {
    let first = b.mesh.verts.len() as u32;
    let e = 0.01;
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let p = at(u, v);
            let n = (at((u + e).min(1.0), v) - at((u - e).max(0.0), v)).cross(at(u, (v + e).min(1.0)) - at(u, (v - e).max(0.0)));
            let id = b.vert(p, n.normalize_or(Vec3::Y), Vec2::new(p.x + p.z, p.y));
            b.mesh.verts[id as usize].normal[3] = snorm16(loose(u, v));
        }
    }
    let w = nu as u32 + 1;
    for j in 0..nv as u32 {
        for i in 0..nu as u32 {
            let a = first + j * w + i;
            b.quad_idx(a, a + 1, a + 1 + w, a + w);
        }
    }
}

/// A strip of cloth that hangs `long` metres down from the line `a` to `c`, with a notch cut into its lower
/// end: `notch` as a share of its length. `loose` is how far the wind may take that end.
pub fn strip(b: &mut Builder, a: Vec3, c: Vec3, long: f32, notch: f32, loose: f32, belly: Vec3) {
    let n = 5;
    let at = |u: f32, v: f32| {
        let cut = notch * (1.0 - (u * 2.0 - 1.0).abs());
        a.lerp(c, u) - Vec3::Y * long * v * (1.0 - cut) + belly * (v * PI * 0.8).sin()
    };
    sail(b, 2, n, at, |_, v| loose * v * v);
}

/// Solid and cloth in one model that is there up to `far`.
pub fn model(name: &'static str, solid: Builder, leafy: Builder, far: f32) -> Model {
    Model { name, lods: vec![(Part { solid: solid.finish(), leafy: leafy.finish() }, far)], impostor: 0.0, shell: false }
}

/// Colliders for something long and round that leans: as far along it as one could bump one's head.
pub(crate) fn lean(p: &mut Placer, foot: Vec3, dir: Vec3, long: f32, r: f32) {
    let n = (long / (r * 1.2).max(0.4)) as usize;
    for i in 0..=n {
        let q = foot + dir * long * i as f32 / n.max(1) as f32;
        let ground = p.ground(xz(q)).y;
        if q.y - r - ground > 2.1 {
            break;
        }
        p.w.posts.push(Post { pos: Vec3::new(q.x, ground - 1.0, q.z), radius: r, height: 1.0 + (q.y + r - ground).max(0.6) });
    }
}

/// The most level place for something `size` metres across, within `reach` of `p`.
pub(crate) fn level_near(p: &Placer, at: Vec2, reach: f32, size: f32) -> Vec2 {
    let bumpy = |q: Vec2| {
        let y = |x: f32, z: f32| p.ground(q + Vec2::new(x, z) * size * 0.5).y;
        let [a, b, c, d] = [y(-1.0, -1.0), y(1.0, -1.0), y(-1.0, 1.0), y(1.0, 1.0)];
        a.max(b).max(c).max(d) - a.min(b).min(c).min(d)
    };
    let tries = (0..60).map(|i| at + Vec2::from_angle(i as f32 * 2.39996) * reach * (i as f32 / 60.0).sqrt());
    tries.min_by(|a, b| bumpy(*a).total_cmp(&bumpy(*b))).unwrap_or(at)
}

/// Turns something that stands on the ground at `q` the way the ground slopes, `k` of the way.
pub(crate) fn on_slope(p: &Placer, q: Vec2, yaw: f32, k: f32) -> Quat {
    let n = p.w.terrain.normal(q.x, q.y);
    Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(n, k).normalize()) * Quat::from_rotation_y(yaw)
}
