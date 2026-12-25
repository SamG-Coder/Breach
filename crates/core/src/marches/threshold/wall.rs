//! The wall. Nobody knows who built it, or against what. When the sky cracked the crown of its great arch
//! came down, and people moved into the wound, because behind it there is no wind and nobody asked for rent.
//!
//! Here x runs along it to the east, y up from its foot, and +Z looks down on the town. The origin lies on
//! the ground in the middle of the arch.

use super::parts::*;
use crate::kit::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Quat, Vec2, Vec3};

pub const THICK: f32 = 13.0;
/// Half the width of the great arch, and how high the curve of it begins.
pub const SPAN: f32 = 21.0;
pub const SPRING: f32 = 22.5;
/// How deep the stones of the arch are.
const RING: f32 = 6.0;
const COURSE: f32 = 2.5;
const LONG: f32 = 4.4;
/// How far round the arch still stands from either foot, in radians. Between them there is sky.
const LEFT: f32 = 1.10;
const RIGHT: f32 = 1.24;
/// Both ends.
pub const ENDS: [f32; 2] = [-125.0, 122.0];

/// How much of it is left, all along.
const SKYLINE: [(f32, f32); 46] = [
    (-125.0, 15.0), (-118.0, 21.0), (-110.0, 18.0), (-103.0, 27.0), (-96.0, 39.0), (-88.0, 47.0), (-82.0, 44.0), (-76.0, 33.0), (-70.0, 30.0), (-65.0, 41.0),
    (-60.0, 53.0), (-54.0, 60.0), (-36.0, 61.0), (-30.0, 60.0), (-25.0, 55.5), (-19.0, 52.5), (-14.5, 49.0), (-12.6, 46.0), (-12.5, 0.0), (9.2, 0.0),
    (9.3, 48.0), (13.0, 50.5), (18.0, 53.0), (24.0, 58.0), (30.0, 61.0), (44.0, 61.0), (50.0, 57.0), (54.0, 47.0), (58.0, 38.0), (64.0, 30.0),
    (72.0, 26.0), (79.0, 33.0), (86.0, 42.0), (93.0, 45.5), (98.0, 40.0), (103.0, 30.0), (107.0, 22.0), (110.2, 20.0), (110.3, 59.0), (113.0, 62.0),
    (116.0, 61.0), (119.0, 64.0), (122.0, 61.5), (123.0, 0.0), (124.0, 0.0), (125.0, 0.0),
];
pub fn skyline(x: f32) -> f32 {
    let i = SKYLINE.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(SKYLINE.len() - 2);
    let (a, b) = (SKYLINE[i], SKYLINE[i + 1]);
    lerp(a.1, b.1, saturate((x - a.0) / (b.0 - a.0)))
}

/// Blind arches in the face of it, high up: the middle, how far its foot is above the ground.
const NICHES: [(f32, f32); 5] = [(-88.0, 25.0), (-55.0, 27.5), (-38.0, 27.5), (39.5, 27.5), (90.0, 22.5)];
/// Half the width of one, how high up its curve begins above its foot, how deep it is.
const NICHE: (f32, f32, f32) = (4.0, 7.5, 2.9);

/// How far each course stands out from the face: a foot, a band where the arch begins, a cornice.
fn out(j: i32, x: f32) -> f32 {
    let course = match j {
        ..=0 => 1.2,
        1 => 0.9,
        8 => 0.55,
        9 => 0.25,
        19 => -0.15,
        20 => 1.35,
        21 => 0.75,
        22.. => -0.9,
        _ => 0.0,
    };
    // Two piers beside the arch, bonded into the rest.
    let pier = if (28.6..33.4).contains(&x.abs()) && (2..20).contains(&j) { 0.75 } else { 0.0 };
    course + pier
}
/// How far the face stands out at a place, for whoever wants to fasten something to it.
pub fn face(x: f32, y: f32) -> f32 {
    THICK * 0.5 + out((y / COURSE).floor() as i32, x) + 0.05
}

/// The ten pieces it is built in, so that nobody has to draw all of it to see one end.
const CUTS: [f32; 11] = [-126.0, -100.0, -76.0, -50.0, -26.0, 0.0, 26.0, 52.0, 80.0, 106.0, 126.0];

fn planes(half: Vec3) -> Vec<(Vec3, f32)> {
    vec![(Vec3::X, half.x), (Vec3::NEG_X, half.x), (Vec3::Y, half.y), (Vec3::NEG_Y, half.y), (Vec3::Z, half.z), (Vec3::NEG_Z, half.z)]
}

/// One stone: everything between these planes, round `at`.
fn stone(b: &mut Builder, at: Vec3, rot: Quat, cuts: &[(Vec3, f32)], fine: bool, tone: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let tones: Vec<f32> = (0..12).map(|_| tone * r.range(0.97, 1.02)).collect();
    b.at(at, rot);
    if fine {
        b.hewn_worn(cuts, 0.14, &|i, n, edge| giant(if edge { tone * if n.y > 0.1 { 1.10 } else { 0.90 } } else { tones[i % 12] }));
    } else {
        b.hewn(cuts, &|_, _| giant(tone));
    }
    b.pop();
}

/// Cuts a stone, round `c`, to the curve of an arch: whatever of it lies within `r` of `hub` goes. Says
/// whether anything is left.
fn trim(cuts: &mut Vec<(Vec3, f32)>, c: Vec2, half: Vec2, hub: Vec2, r: f32) -> bool {
    let near = (hub.clamp(c - half, c + half) - hub).length();
    let far = ((c - hub).abs() + half).length();
    if far < r + 0.3 {
        return false;
    }
    if near < r {
        let d = (c - hub).normalize_or(Vec2::Y);
        cuts.push(((-d).extend(0.0), -(r - (c - hub).dot(d))));
    }
    true
}

/// The stones of an arch from its foot round to `to` (radians), on the side `s`. `z` is from where to where
/// they reach.
#[allow(clippy::too_many_arguments)]
fn voussoirs(b: &mut Builder, hub: Vec2, r: [f32; 2], s: f32, to: f32, n: i32, z: [f32; 2], fine: bool, seed: u64) {
    let mut g = Rng::new(seed);
    let whole = to > 1.5;
    let dir = |a: f32| v2(s * a.cos(), a.sin());
    for i in 0..n {
        let (a0, a1) = (to * i as f32 / n as f32, to * (i + 1) as f32 / n as f32);
        let mid = (a0 + a1) * 0.5;
        let up = dir(mid);
        let thick = (r[1] - r[0]) * 0.5;
        let c = hub + up * (r[0] + thick);
        // Both sides point at the hub.
        let side = |a: f32, e: f32| {
            let n = v2(-s * a.sin(), a.cos()) * e;
            (n.extend(0.0), n.dot(hub - c) - 0.03)
        };
        let jut = if i % 2 == 0 { 0.10 } else { 0.0 } + g.s() * 0.05;
        let half = (z[1] - z[0]) * 0.5 + jut;
        let cuts = [(up.extend(0.0), thick - g.f() * 0.12), ((-up).extend(0.0), thick), side(a0, -1.0), side(a1, 1.0), (Vec3::Z, half), (Vec3::NEG_Z, half)];
        // The last one has thought about following the others for a hundred years.
        let loose = if !whole && i == n - 1 { 1.0 } else { 0.0 };
        let at = c.extend((z[0] + z[1]) * 0.5) - v3(s * 0.25, 0.45, 0.0) * loose;
        stone(b, at, tip(s * 0.045 * loose), &cuts, fine, if i % 2 == 0 { 1.0 } else { 0.93 } * g.range(0.98, 1.03), seed * 31 + i as u64);
    }
}

fn piece(k: usize, fine: bool) -> Mesh {
    let (from, to) = (CUTS[k], CUTS[k + 1]);
    let mut b = Builder::new();
    b.at(Vec3::NEG_X * (from + to) * 0.5, Quat::IDENTITY);
    let hub = v2(0.0, SPRING);
    let t = THICK * 0.5;
    for j in -1..26 {
        let y = (j as f32 + 0.5) * COURSE;
        let shift = if j % 2 == 0 { 0.0 } else { 0.5 };
        for i in -30..30 {
            let mid = (i as f32 + shift) * LONG;
            if mid < from || mid >= to {
                continue;
            }
            let mut r = Rng::new(((i + 40) * 64 + j + 7) as u64);
            // How far it is up to where nothing is left.
            let above = skyline(mid) + r.s() * 1.7 - (y - COURSE * 0.5);
            if above < COURSE * 0.55 {
                continue;
            }
            let (mut x0, mut x1) = ((mid - LONG * 0.5).max(ENDS[0]), (mid + LONG * 0.5).min(ENDS[1]));
            // The way through: straight up to where the arch begins, with a ledge there.
            if y < SPRING {
                let jamb = SPAN - if j == 8 { 0.9 } else { 0.0 };
                if x0.abs().min(x1.abs()) < jamb && x0 * x1 > 0.0 || x0 * x1 <= 0.0 {
                    if mid > 0.0 { x0 = x0.max(jamb) } else { x1 = x1.min(-jamb) }
                }
            }
            if x1 - x0 < 0.5 {
                continue;
            }
            let c = v2((x0 + x1) * 0.5, y);
            let half = v2((x1 - x0) * 0.5 - 0.03, COURSE * 0.5 - 0.03);
            let jut = out(j, mid) + r.s() * 0.06;
            // Weather comes down in broad streaks, dirt comes up from below.
            let tone = (0.965 + 0.045 * r.s() + 0.06 * noise2(mid / 9.0, y / 34.0, 71)) * lerp(0.86, 1.0, smoothstep(-2.0, 9.0, y));
            let seed = r.next_u64() >> 8;
            let (rest, front) = (if j >= 22 { t - 1.2 } else { t }, t + jut);
            let mut cuts = planes(v3(half.x, half.y, (rest + front) * 0.5));
            let at = c.extend((front - rest) * 0.5);
            if y > SPRING && !trim(&mut cuts, c, half, hub, SPAN + RING) {
                continue;
            }
            let mut whole = true;
            for (nx, foot) in NICHES {
                let (w, spring, deep) = NICHE;
                let o = v2(nx, foot + spring);
                let near = (c.x - nx).abs() - half.x;
                if y < foot || y > o.y + w + 2.6 || near > w + 1.6 {
                    continue;
                }
                // Behind it the wall goes on.
                if near < w && y < o.y + w {
                    stone(&mut b, c.extend(-deep * 0.5), Quat::IDENTITY, &planes(v3(half.x, half.y, t - deep * 0.5)), false, tone * 0.93, seed + 1);
                }
                if y < o.y {
                    let (lo, hi) = (c.x - half.x, c.x + half.x);
                    let (lo, hi) = if c.x < nx { (lo, hi.min(nx - w)) } else { (lo.max(nx + w), hi) };
                    if hi - lo < 0.4 {
                        whole = false;
                    } else {
                        cuts[0].1 = hi - c.x;
                        cuts[1].1 = c.x - lo;
                    }
                } else {
                    whole = trim(&mut cuts, c, half, o, w + 1.3);
                }
            }
            if !whole {
                continue;
            }
            // Up at the edge nothing sits as it was laid.
            let loose = smoothstep(COURSE * 1.9, COURSE * 0.7, above) * (y > 6.0) as u8 as f32;
            let rot = Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.03, r.s() * 0.10, r.s() * 0.05) * loose + Quat::IDENTITY * (1.0 - loose);
            let slip = v3(r.s() * 0.35, 0.0, r.s() * 0.5) * loose;
            stone(&mut b, at + slip, rot.normalize(), &cuts, fine, tone, seed);
        }
    }
    // Under the cornice a row of teeth.
    let n = ((to - from) / 2.2) as i32;
    for i in 0..n {
        let x = from + (i as f32 + 0.5) * 2.2;
        if skyline(x) > 51.0 {
            b.with(giant(0.95));
            b.cube(v3(x, 48.9, t + 0.55), v3(0.55, 0.95, 0.75), if fine { 0.07 } else { 0.0 });
        }
    }
    for (s, end, seed, at) in [(-1.0f32, LEFT, 5u64, 4usize), (1.0, RIGHT, 9, 5)] {
        if k == at {
            voussoirs(&mut b, hub, [SPAN, SPAN + RING], s, end, (end / 0.155) as i32, [-t - 0.45, t + 0.45], fine, seed);
        }
    }
    for (i, (nx, foot)) in NICHES.into_iter().enumerate() {
        if nx < from || nx >= to {
            continue;
        }
        let (w, spring, _) = NICHE;
        for s in [-1.0f32, 1.0] {
            // The first and the last one have lost some.
            let to = if i == 0 && s < 0.0 { 0.75 } else { PI * 0.5 };
            voussoirs(&mut b, v2(nx, foot + spring), [w, w + 1.3], s, to, if to < 1.0 { 3 } else { 5 }, [t - 1.2, t + 0.28], fine, 40 + i as u64);
        }
        b.with(giant(1.0));
        b.cube(v3(nx, foot - 0.28, t + 0.35), v3(w + 1.5, 0.30, 0.75), if fine { 0.08 } else { 0.0 });
    }
    b.finish()
}

/// All of it: every piece, and where its middle lies along the wall.
pub fn wall() -> Vec<(f32, Model)> {
    (0..CUTS.len() - 1)
        .map(|k| {
            let lods = vec![(Part::solid(piece(k, true)), 230.0), (Part::solid(piece(k, false)), 5000.0)];
            ((CUTS[k] + CUTS[k + 1]) * 0.5, Model { name: "the wall", lods, impostor: 0.0, shell: false })
        })
        .collect()
}

/// A window somebody has cut into the wall, on its face at z = 0: `at` is the middle of its foot.
pub fn burrow(s: &mut Site, at: Vec3, seed: u64) {
    let mut r = Rng::new(seed);
    let (w, h) = (r.range(0.78, 1.10), r.range(1.10, 1.50));
    let lit = if r.chance(0.72) { r.range(3.6, 6.2) } else { 0.3 };
    let b = &mut s.b;
    b.at(at, Quat::IDENTITY);
    b.with(glass(lit));
    b.quad(v3(-w * 0.5, 0.0, 0.05), v3(w * 0.5, 0.0, 0.05), v3(w * 0.5, h, 0.05), v3(-w * 0.5, h, 0.05));
    b.with(lime(LIME));
    for e in [-1.0f32, 1.0] {
        b.cube(v3(e * (w * 0.5 + 0.11), h * 0.5, 0.06), v3(0.11, h * 0.5 + 0.02, 0.20), 0.0);
    }
    b.cube(v3(0.0, h + 0.13, 0.06), v3(w * 0.5 + 0.26, 0.13, 0.24), 0.0);
    b.with(stone_mat(BONE));
    b.cube(v3(0.0, -0.07, 0.12), v3(w * 0.5 + 0.26, 0.07, 0.30), 0.0);
    b.with(dab(CREAM));
    b.cube(v3(0.0, h * 0.5, 0.075), v3(0.03, h * 0.5, 0.03), 0.0);
    b.cube(v3(0.0, h * 0.58, 0.075), v3(w * 0.5, 0.028, 0.028), 0.0);
    let c = *r.pick(&[BRICK, INDIGO, INDIGO, OCHRE]);
    match r.below(5) {
        0 => awning(b, [-w * 0.5 - 0.25, w * 0.5 + 0.25], [h + 0.45, h + 0.05], 0.95, [c, CREAM]),
        1 | 2 => {
            b.with(plank_mat(c));
            for e in [-1.0f32, 1.0] {
                b.cube(v3(e * (w * 0.75 + 0.25), h * 0.5, 0.24), v3(w * 0.25, h * 0.5, 0.025), 0.0);
            }
        }
        _ => {}
    }
    b.pop();
    if r.chance(0.35) {
        s.b.at(at, Quat::IDENTITY);
        s.flower_box(v3(0.0, 0.06, 0.42), w * 1.1, seed);
        s.b.pop();
    }
}

/// Windows all over a piece of the face: from where to where, how many, and what they keep clear of.
pub fn burrows(x: [f32; 2], y: [f32; 2], n: usize, seed: u64) -> Thing {
    let mut s = Site::new();
    let mut r = Rng::new(seed);
    let mut done: Vec<Vec2> = vec![];
    let c = (x[0] + x[1]) * 0.5;
    for _ in 0..n * 12 {
        let p = v2(r.range(x[0], x[1]), r.range(y[0], y[1]));
        let inside = p.x.abs() < SPAN + 1.5 || p.y > SPRING - 2.0 && (p - v2(0.0, SPRING)).length() < SPAN + RING + 1.0;
        let niche = NICHES.iter().any(|(nx, foot)| (p.x - nx).abs() < NICHE.0 + 2.4 && p.y > foot - 2.0 && p.y < foot + 14.5);
        let course = (p.y / COURSE).fract();
        if done.len() >= n || inside || niche || p.y + 4.0 > skyline(p.x) || !(0.10..0.42).contains(&course) || done.iter().any(|q| ((*q - p) / v2(1.0, 1.25)).length() < 3.0) {
            continue;
        }
        done.push(p);
        let j = done.len() as u64;
        burrow(&mut s, v3(p.x - c, p.y, face(p.x, p.y)), seed * 100 + j);
    }
    s.finish("wall windows", 900.0)
}

/// The window high up in the east end that is dark all week. Its foot is the origin, it looks along +Z.
/// `lit` is only what burns behind it.
pub fn far_window(lit: bool) -> Mesh {
    let mut b = Builder::new();
    let (w, h) = (1.75f32, 5.9f32);
    let spring = h - w;
    let edge = |k: f32| -> Vec<Vec2> {
        let mut o = vec![v2(-w * k, 0.0), v2(w * k, 0.0)];
        o.extend((0..=12).map(|i| i as f32 / 12.0 * PI).map(|a| v2(a.cos() * w * k, spring + a.sin() * w * k)));
        o
    };
    if lit {
        // Brighter in the middle, where somebody has put the lamp.
        for (k, e, c, z) in [(1.0f32, 9.0f32, 0xffa63cu32, 0.16f32), (0.72, 15.0, 0xffc266, 0.17), (0.42, 24.0, 0xffe2a8, 0.18)] {
            b.with(Mat { emissive: e, ..Mat::hex(c, layer::NONE, 0.5) });
            let o: Vec<Vec3> = edge(k).iter().map(|p| v3(p.x, lerp(h * 0.42, p.y, k.powf(0.4)), z)).collect();
            b.facet(&o, Vec3::Z);
        }
        return b.finish();
    }
    b.with(dab(0x1b1e2e));
    b.facet(&edge(1.0).iter().map(|p| p.extend(0.14)).collect::<Vec<_>>(), Vec3::Z);
    b.with(dab(0x4a4a5c));
    for x in [-w * 0.36, w * 0.36] {
        b.cube(v3(x, h * 0.48, 0.24), v3(0.055, h * 0.48, 0.05), 0.0);
    }
    for y in [0.24f32, 0.48, 0.72] {
        b.cube(v3(0.0, h * y, 0.24), v3(w, 0.05, 0.05), 0.0);
    }
    b.with(giant(1.04));
    for s in [-1.0f32, 1.0] {
        for i in 0..4 {
            let l = if i % 2 == 0 { 0.62 } else { 0.42 };
            let y = spring / 4.0;
            b.cube(v3(s * (w + l), (i as f32 + 0.5) * y, 0.18), v3(l, y * 0.5 - 0.03, 0.42), 0.07);
        }
        voussoirs(&mut b, v2(0.0, spring), [w, w + 0.95], s, PI * 0.5, 4, [-0.1, 0.62], true, 77);
    }
    b.cube(v3(0.0, -0.25, 0.30), v3(w + 1.3, 0.25, 0.75), 0.08);
    b.finish()
}

/// A lantern as tall as a man on a chain, hung from the broken arch; the chain ends at the origin.
pub fn great_lantern(chain: f32) -> Mesh {
    let mut b = Builder::new();
    b.with(dab(0x3a3440));
    let n = (chain / 0.42) as i32;
    for i in 0..n {
        let y = -(i as f32 + 0.5) * chain / n as f32;
        let k = if i % 2 == 0 { v3(0.11, 0.26, 0.035) } else { v3(0.035, 0.26, 0.11) };
        b.cube(v3(0.0, y, 0.0), k, 0.0);
    }
    b.at(Vec3::NEG_Y * chain, Quat::IDENTITY);
    lantern(&mut b, 2.7, 8.0);
    b.pop();
    b.finish()
}

/// What hangs over the edge up there: gardens nobody planted.
pub fn overgrown() -> Thing {
    let mut s = Site::new();
    let mut r = Rng::new(3);
    let t = THICK * 0.5;
    for i in 0..46 {
        let x = r.range(-112.0, 104.0);
        if x > -14.0 && x < 11.0 {
            continue;
        }
        let top = skyline(x) - 1.0;
        let k = r.range(0.8, 1.7);
        let drop = 1 + r.below(4);
        let masses: Vec<_> = (0..drop).map(|j| (r.s() * 1.0, -(j as f32) * k * 1.15, t + if top > 50.0 { 0.9 } else { 0.3 }, k * (1.0 - 0.16 * j as f32))).collect();
        s.b.at(v3(x, top, 0.0), Quat::IDENTITY);
        s.ivy(&masses, 300 + i);
        s.b.pop();
    }
    // Where the arch broke off it is the longest.
    for (x, y, n) in [(-11.2f32, 43.5f32, 5), (8.4, 45.0, 6), (-15.0, 47.5, 3), (13.0, 49.0, 3)] {
        let masses: Vec<_> = (0..n).map(|j| (r.s() * 0.5, -(j as f32) * 1.5, r.range(3.5, 6.0), 1.35 - 0.13 * j as f32)).collect();
        s.b.at(v3(x, y, 0.0), Quat::IDENTITY);
        s.ivy(&masses, 400 + n as u64);
        s.b.pop();
    }
    s.finish("wall ivy", 700.0)
}
