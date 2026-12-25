//! The lamps. Either he was drawn after them or they after him: a thin post, a crossbar for the ladder, and
//! light under a crooked hat.
//!
//! They were all the same once. Somebody has mended them for a hundred years, and that is what one sees
//! now: a splint, a mast instead of a post, a head from a ship, a scarf.
//!
//! The front looks along +Z, the crossbar runs along x. Glass and flame are models of their own, because they
//! change; everything else stands still.

use super::{bare, paint, v2, v3};
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Mat4, Quat, Vec3};

/// How high the flame burns above the stones: in the lamps of the Avenue, in the last one, along the road.
/// The brim of his hat is at five metres, and he has to reach up a little to every one of them.
pub const BURNS: f32 = 5.80;
pub const LAST_BURNS: f32 = 6.40;
pub const ROAD_BURNS: f32 = 5.00;
/// How many different ones there are, and which head each of them has: six panes, a ship's, four panes.
pub const KINDS: usize = 10;
pub const HEAD: [usize; KINDS] = [0, 0, 0, 1, 0, 2, 0, 0, 1, 0];
/// Heads: the three of the Avenue, the last lamp's, the road's.
pub const HEADS: usize = 5;
/// Where the crossbar is, and how far it reaches: there hangs the hook.
pub const BAR: (f32, f32) = (4.76, 0.56);

const PAINT: u32 = 0x2d3547;
const RUBBED: u32 = 0x515c74;
const ENAMEL: u32 = 0xf6ead2;
const OLD_BRASS: u32 = 0xa9803c;

pub(super) fn iron(k: f32) -> Mat {
    Mat { metal: 0.25, ..Mat::hex(PAINT, layer::METAL, 0.55) }.tint(k)
}
pub(super) fn brass(k: f32) -> Mat {
    Mat { metal: 0.8, ..Mat::hex(OLD_BRASS, layer::METAL, 0.42) }.tint(k)
}
fn wood(c: u32) -> Mat {
    Mat::hex(c, layer::BEAM, 0.85).tint(1.4)
}
fn wool(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.95).tint(1.2)
}

/// Where the middle of the post is at a height: hardly anything a hundred years old is straight.
fn way(kind: usize, y: f32) -> Vec3 {
    let k = kind as f32;
    let t = smoothstep(1.0, 5.2, y) * smoothstep(5.8, 3.4, y);
    v3((k * 2.4).sin() * 0.055 * t, y, (k * 1.7 + 1.0).cos() * 0.040 * t)
}

fn rod(b: &mut Builder, kind: usize, y: (f32, f32), r: (f32, f32), n: usize, segs: u32) {
    let at = |i: usize| i as f32 / n as f32;
    let pts: Vec<Vec3> = (0..=n).map(|i| way(kind, lerp(y.0, y.1, at(i)))).collect();
    let radii: Vec<f32> = (0..=n).map(|i| lerp(r.0, r.1, at(i))).collect();
    b.tube(&pts, &radii, segs, 1.0, Vec3::X, false);
}

/// A ring round the post.
fn collar(b: &mut Builder, kind: usize, y: f32, r: f32, h: f32) {
    b.at(way(kind, y), Quat::IDENTITY);
    b.lathe(&[(r * 0.82, -h), (r, -h * 0.6), (r * 1.10, 0.0), (r, h * 0.6), (r * 0.82, h)], 12, false);
    b.pop();
}

/// The hat: a brim that throws the light down, enamelled below, and a crooked pipe the smoke goes out by.
/// `s` is its size; its lower edge lies on the origin.
fn hat(b: &mut Builder, s: f32, turn: f32, patched: bool, detail: u32) {
    let segs = [20, 10, 6][detail as usize];
    b.push(Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(turn), Vec3::ZERO));
    if detail == 2 {
        b.with(iron(1.0));
        b.lathe(&[(0.54, -0.03), (0.17, 0.24), (0.16, 0.65), (0.0, 0.67)], segs, true);
        b.pop();
        return;
    }
    b.with(Mat::hex(ENAMEL, layer::NONE, 0.7));
    b.lathe(&[(0.20, 0.055), (0.38, 0.040), (0.535, -0.035)], segs, false);
    b.with(iron(1.45));
    b.lathe(&[(0.535, -0.036), (0.555, -0.028), (0.545, -0.008)], segs, false);
    b.with(iron(1.05));
    b.lathe(&[(0.545, -0.008), (0.40, 0.085), (0.27, 0.150), (0.195, 0.215), (0.175, 0.26)], segs, false);
    // The pipe leans, thinks better of it, and leans the other way.
    let pts = [v3(0.0, 0.24, 0.0), v3(0.010, 0.33, 0.0), v3(0.056, 0.43, 0.008), v3(0.066, 0.52, 0.012), v3(0.030, 0.61, 0.006), v3(0.012, 0.68, 0.0)];
    b.tube(&pts, &[0.176, 0.160, 0.146, 0.142, 0.150, 0.172], if detail == 0 { 14 } else { 7 }, 1.0, Vec3::X, false);
    if detail > 0 {
        b.pop();
        return;
    }
    b.with(paint(0x0d0f16));
    b.at(v3(0.014, 0.668, 0.0), Quat::from_rotation_z(0.18));
    b.disc(0.0, 0.158, 14, true);
    b.pop();
    b.with(iron(1.5));
    b.lathe(&[(0.178, 0.245), (0.192, 0.255), (0.190, 0.300), (0.172, 0.310)], 14, false);
    if patched {
        // A piece of somebody's kettle.
        b.with(brass(0.95));
        b.at(v3(0.058, 0.44, 0.150), Quat::from_rotation_x(-0.05) * Quat::from_rotation_z(0.3));
        b.cube(Vec3::ZERO, v3(0.070, 0.055, 0.006), 0.004);
        b.with(brass(0.6));
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            b.cube(v3(x * 0.055, y * 0.040, 0.008), Vec3::splat(0.007), 0.0);
        }
        b.pop();
    }
    b.pop();
}

/// The corners of a head: how many, and radius and height below and above.
fn cage(head: usize) -> (u32, (f32, f32), (f32, f32)) {
    match head {
        1 => (12, (0.215, 5.49), (0.215, 6.22)),
        2 => (4, (0.250, 5.48), (0.400, 6.24)),
        3 => (8, (0.345, 5.90), (0.535, 7.06)),
        4 => (4, (0.155, 4.77), (0.245, 5.31)),
        _ => (6, (0.185, 5.48), (0.315, 6.24)),
    }
}
fn corner(n: u32, k: u32, r: f32, y: f32) -> Vec3 {
    let a = (k as f32 + 0.5) / n as f32 * TAU;
    v3(a.sin() * r, y, a.cos() * r)
}

/// The frame that holds the glass, with a little door in front, and the burner inside.
fn frame(b: &mut Builder, head: usize, detail: u32) {
    let (n, (r0, y0), (r1, y1)) = cage(head);
    let k = r1 / 0.315;
    b.with(iron(1.12));
    if head == 1 {
        // From a ship: barrel glass, and a cage of wire that has seen worse weather than this.
        let bars = 6;
        for i in 0..bars {
            let a = i as f32 / bars as f32 * TAU;
            let p = |r: f32, y: f32| v3(a.sin() * r, y, a.cos() * r);
            let pts = [p(0.19, y0 - 0.02), p(0.275, y0 + 0.12), p(0.290, (y0 + y1) * 0.5), p(0.275, y1 - 0.12), p(0.19, y1 + 0.02)];
            b.tube(&pts, &[0.012; 5], if detail == 0 { 5 } else { 3 }, 1.0, Vec3::X, false);
        }
        if detail == 0 {
            for y in [y0 + 0.13, y1 - 0.13] {
                b.lathe(&[(0.276, y - 0.010), (0.290, y), (0.276, y + 0.010)], 14, false);
            }
        }
        b.with(brass(1.0));
        b.lathe(&[(0.0, y0 - 0.05), (0.235, y0 - 0.05), (0.245, y0 - 0.02), (0.225, y0 + 0.02), (0.0, y0 + 0.02)], 12, false);
    } else {
        for i in 0..n {
            b.beam(corner(n, i, r0 + 0.004, y0), corner(n, i, r1 + 0.004, y1), 0.028 * k, 0.028 * k, Vec3::X, 0.0);
            if detail == 0 {
                for (r, y, w) in [(r0, y0, 0.030f32), (lerp(r0, r1, 0.70), lerp(y0, y1, 0.70), 0.016), (r1, y1 - 0.01, 0.034)] {
                    b.beam(corner(n, i, r + 0.003, y), corner(n, i + 1, r + 0.003, y), w * k, w * k, Vec3::Y, 0.0);
                }
            }
        }
        if detail == 0 {
            // The little door, its hinges and the knob that his key turns.
            let (a, c) = (corner(n, n - 1, lerp(r0, r1, 0.35) + 0.012, lerp(y0, y1, 0.35)), corner(n, 0, lerp(r0, r1, 0.35) + 0.012, lerp(y0, y1, 0.35)));
            b.with(brass(1.0));
            b.blob(1, |d| a.lerp(c, 0.86) + d * 0.022 * k);
            for t in [0.10f32, 0.58] {
                let q = corner(n, n - 1, lerp(r0, r1, t) + 0.014, lerp(y0, y1, t));
                b.cube(q, Vec3::splat(0.018 * k), 0.004);
            }
        }
        b.with(iron(1.0));
        b.lathe(&[(0.0, y0 - 0.075 * k), (r0 * 0.7, y0 - 0.075 * k), (r0 * 1.16, y0 - 0.03), (r0 * 1.16, y0 + 0.004), (0.0, y0 + 0.004)], n, true);
    }
    if detail == 0 {
        b.with(brass(0.8));
        b.lathe(&[(0.050 * k, y0), (0.036 * k, y0 + 0.05 * k), (0.030 * k, y0 + 0.20 * k), (0.046 * k, y0 + 0.215 * k), (0.0, y0 + 0.22 * k)], 8, false);
    }
}

/// Glass with a flame behind it. By day and by night the same: whether it burns is the game's affair.
pub fn glass(head: usize) -> Model {
    let (n, (r0, y0), (r1, y1)) = cage(head);
    let part = |fine: bool| {
        let mut b = Builder::new();
        // Brightest where the flame is, deeper towards the hat.
        const ROWS: [(f32, u32, f32); 4] = [(0.0, 0xff9a34, 5.0), (0.22, 0xffc766, 11.0), (0.52, 0xffb648, 8.0), (1.0, 0xff8a2a, 3.6)];
        let rows: Vec<(f32, u32, f32)> = if fine { ROWS.to_vec() } else { vec![(0.0, 0xffb648, 8.5), (1.0, 0xffa03a, 6.5)] };
        for i in 0..n {
            let nn = {
                let a = (i as f32 + 1.0) / n as f32 * TAU;
                v3(a.sin(), -(r1 - r0) / (y1 - y0), a.cos()).normalize()
            };
            let mut last = [0u32; 2];
            for (j, (t, c, e)) in rows.iter().enumerate() {
                b.with(Mat { emissive: *e, ..Mat::hex(*c, layer::NONE, 0.5) });
                let (r, y) = (lerp(r0, r1, *t), lerp(y0, y1, *t));
                let ids = [i, i + 1].map(|k| b.vert(corner(n, k, r, y), nn, v2(0.0, 0.0)));
                if j > 0 {
                    b.quad_idx(last[0], last[1], ids[1], ids[0]);
                }
                last = ids;
            }
            if fine && (head != 1 || i % 2 == 0) {
                // The flame as one sees it through this pane.
                let m = |t: f32| (corner(n, i, lerp(r0, r1, t), lerp(y0, y1, t)) + corner(n, i + 1, lerp(r0, r1, t), lerp(y0, y1, t))) * 0.5 + nn * 0.006;
                let s = Vec3::Y.cross(nn).normalize();
                let k = r1 / 0.315;
                b.with(Mat { emissive: 22.0, ..Mat::hex(0xfff2c8, layer::NONE, 0.5) });
                let p = [m(0.16), m(0.24) + s * 0.030 * k, m(0.36) + s * 0.036 * k, m(0.50) + s * 0.020 * k, m(0.68), m(0.50) - s * 0.016 * k, m(0.36) - s * 0.036 * k, m(0.24) - s * 0.030 * k];
                b.facet(&p, nn);
            }
        }
        Part::solid(b.finish())
    };
    Model { name: "lamp glass", lods: vec![(part(true), 46.0), (part(false), 1200.0)], impostor: 0.0, shell: true }
}

/// The same when it is out: panes, and the sky in them.
pub fn dark(head: usize) -> Model {
    let (n, (r0, y0), (r1, y1)) = cage(head);
    let mut b = Builder::new();
    b.with(Mat::hex(0x37435c, layer::PANE, 0.2));
    for i in 0..n {
        b.quad(corner(n, i, r0, y0), corner(n, i + 1, r0, y0), corner(n, i + 1, r1, y1), corner(n, i, r1, y1));
    }
    Model { shell: true, ..Model::simple("dark glass", b.finish(), 260.0) }
}

/// And when somebody has broken it: what is left in the corners, and what lies on the stones.
pub fn shards(head: usize) -> Mesh {
    let (n, (r0, y0), (r1, y1)) = cage(head);
    let mut b = Builder::new();
    let mut r = Rng::new(70 + head as u64);
    b.with(Mat::hex(0x5a6b8c, layer::PANE, 0.2));
    for i in 0..n {
        let q = [corner(n, i, r0, y0), corner(n, i + 1, r0, y0), corner(n, i + 1, r1, y1), corner(n, i, r1, y1)];
        for k in 0..4 {
            if r.chance(0.72) {
                let (a, c, d) = (q[k], q[(k + 1) % 4], q[(k + 3) % 4]);
                let t = [a, a.lerp(c, r.range(0.22, 0.60)), a.lerp(q[(k + 2) % 4], r.range(0.10, 0.34)), a.lerp(d, r.range(0.22, 0.60))];
                b.quad(t[0], t[1], t[2], t[3]);
                b.quad(t[3], t[2], t[1], t[0]);
            }
        }
    }
    for _ in 0..16 {
        let a = r.f() * TAU;
        let c = v3(a.cos(), 0.0, a.sin()) * r.range(0.55, 1.5) + Vec3::Y * 0.045;
        let k = r.range(0.03, 0.09);
        let p: Vec<Vec3> = (0..3).map(|i| a + (i as f32 + r.s() * 0.25) / 3.0 * TAU).map(|t| c + v3(t.sin(), 0.0, t.cos()) * k).collect();
        b.facet(&p, Vec3::Y);
    }
    b.finish()
}

/// What hangs from the crossbar and squeaks. The origin is where it hangs.
pub fn hook() -> Mesh {
    let mut b = Builder::new();
    b.with(iron(1.7));
    let ring: Vec<Vec3> = (0..=12).map(|i| i as f32 / 12.0 * TAU).map(|a| v3(a.sin() * 0.045, -0.035 + a.cos() * 0.045, 0.0)).collect();
    b.tube(&ring, &[0.009; 13], 5, 1.0, Vec3::Z, false);
    let s: Vec<Vec3> = [(0.0f32, -0.07f32), (0.0, -0.20), (0.012, -0.30), (0.060, -0.355), (0.105, -0.32), (0.100, -0.265)].iter().map(|p| v3(p.0, p.1, 0.0)).collect();
    b.tube(&s, &[0.011, 0.012, 0.013, 0.012, 0.010, 0.006], 6, 1.0, Vec3::Z, true);
    b.finish()
}

/// Curled iron from the post out to the head.
fn scrolls(b: &mut Builder, y: f32, s: f32, n: usize) {
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * TAU;
        let d = v3(a.sin(), 0.0, a.cos());
        let line = |p: &[(f32, f32)]| p.iter().map(|q| d * q.0 * s + Vec3::Y * (y + q.1 * s)).collect::<Vec<_>>();
        b.tube(&line(&[(0.055, 0.0), (0.150, 0.045), (0.215, 0.150), (0.195, 0.290), (0.125, 0.400), (0.135, 0.510)]), &[0.016 * s, 0.017 * s, 0.017 * s, 0.016 * s, 0.015 * s, 0.013 * s], 5, 1.0, d.cross(Vec3::Y), false);
        let curl: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0).map(|t| (t * 4.6 + 2.6, 0.062 * (1.0 - t * 0.72))).map(|(q, r)| d * (0.150 + q.cos() * r) * s + Vec3::Y * (y + (0.145 + q.sin() * r) * s)).collect();
        b.tube(&curl, &[0.010 * s; 9], 4, 1.0, d.cross(Vec3::Y), false);
    }
}

/// A lamp of the Avenue without its glass.
pub fn post(kind: usize) -> Model {
    let part = |detail: u32| {
        let mut b = Builder::new();
        let fine = detail == 0;
        let segs = [12, 7, 4][detail as usize];
        if detail == 2 {
            b.with(bare(0xc9c0b0));
            b.cylinder(v3(0.0, 0.0, 0.0), v3(0.0, 0.36, 0.0), 0.40, 0.30, 5, false);
            b.with(iron(1.0));
            b.cylinder(v3(0.0, 0.3, 0.0), way(kind, 5.44), 0.13, 0.066, segs, false);
            b.cube(v3(0.0, BAR.0, 0.0), v3(BAR.1, 0.030, 0.030), 0.0);
        } else {
            // Stone first: it has sunk a little on one side.
            b.at(Vec3::ZERO, Quat::from_rotation_z((kind as f32 * 1.9).sin() * 0.012));
            b.with(bare(0xd3cab9));
            b.lathe(&[(0.46, -0.25), (0.46, 0.115), (0.425, 0.150)], 8, true);
            b.with(bare(0xddd4c3));
            b.lathe(&[(0.425, 0.150), (0.335, 0.156), (0.335, 0.305), (0.300, 0.345), (0.0, 0.347)], 8, true);
            b.pop();
            b.with(iron(1.0));
            b.lathe(&[(0.250, 0.335), (0.262, 0.385), (0.205, 0.450), (0.190, 0.640), (0.158, 0.880), (0.102, 1.040)], segs, false);
            b.with(iron(1.30));
            b.lathe(&[(0.102, 1.035), (0.128, 1.060), (0.128, 1.105), (0.092, 1.130)], segs, false);
        }
        if fine {
            // Eight ribs on the bell, and in front the plate that covers the pipe.
            b.with(iron(1.35));
            for i in 0..8 {
                let a = (i as f32 + 0.5) / 8.0 * TAU;
                let p = |r: f32, y: f32| v3(a.sin() * r, y, a.cos() * r);
                b.tube(&[p(0.212, 0.450), p(0.196, 0.640), p(0.164, 0.880), p(0.106, 1.040)], &[0.013, 0.014, 0.012, 0.007], 4, 1.0, Vec3::X, false);
            }
            b.at(v3(0.0, 0.665, 0.186), Quat::from_rotation_x(-0.12));
            b.cube(Vec3::ZERO, v3(0.066, 0.110, 0.012), 0.008);
            b.with(brass(1.0));
            b.blob(1, |d| v3(0.040, 0.0, 0.016) + d * 0.013);
            b.pop();
        }
        if detail < 2 {
            let mast = kind == 2;
            // The post, or what has taken its place.
            if mast {
                b.with(iron(1.0));
                rod(&mut b, kind, (1.12, 1.62), (0.086, 0.084), 1, segs);
                b.with(wood(0x8a6a48));
                rod(&mut b, kind, (1.45, 5.40), (0.082, 0.058), 7, segs);
            } else {
                b.with(iron(1.0));
                rod(&mut b, kind, (1.12, 5.40), (0.080, 0.056), 8, segs);
            }
            b.with(iron(1.25));
            // The rest for the ladder: he needs none, but the lamps are older than he is tall.
            let (y, x) = BAR;
            let tip = (kind as f32 * 3.1).sin() * 0.030;
            b.tube(&[v3(-x, y - tip, 0.0), way(kind, y), v3(x, y + tip, 0.0)], &[0.021, 0.028, 0.021], if fine { 7 } else { 4 }, 1.0, Vec3::Y, true);
            if fine {
                collar(&mut b, kind, 1.70, 0.094, 0.034);
                collar(&mut b, kind, 3.30, 0.084, 0.030);
                collar(&mut b, kind, y, 0.088, 0.055);
                collar(&mut b, kind, 5.36, 0.095, 0.050);
                for s in [-1.0f32, 1.0] {
                    b.blob(1, |d| v3(s * (x + 0.012), y + tip * s, 0.0) + d * 0.036);
                    b.tube(&[way(kind, y - 0.42) + v3(s * 0.05, 0.0, 0.0), v3(s * 0.15, y - 0.36, 0.0), v3(s * 0.27, y - 0.20, 0.0), v3(s * 0.31, y - 0.02, 0.0)], &[0.013, 0.015, 0.015, 0.011], 5, 1.0, Vec3::Z, false);
                }
                // Rubbed bright where hands take hold of it.
                b.with(Mat { metal: 0.45, ..Mat::hex(RUBBED, layer::METAL, 0.45) });
                if !mast {
                    rod(&mut b, kind, (1.22, 1.58), (0.0815, 0.0795), 1, 12);
                }
                b.with(iron(1.2));
                scrolls(&mut b, 4.90, 1.0, 4);
            }
        }
        frame(&mut b, HEAD[kind], detail);
        let (_, _, (r1, y1)) = cage(HEAD[kind]);
        b.at(v3(0.0, y1 + 0.015, 0.0), Quat::from_rotation_x((kind as f32 * 5.3).sin() * 0.045) * Quat::from_rotation_z((kind as f32 * 2.9).cos() * 0.045));
        hat(&mut b, (r1 / 0.315).clamp(0.92, 1.12), kind as f32 * 1.3, kind % 4 == 0, detail);
        b.pop();
        if fine {
            mended(&mut b, kind);
        }
        Part::solid(b.finish())
    };
    Model { name: "avenue lamp", lods: vec![(part(0), 34.0), (part(1), 120.0), (part(2), 1200.0)], impostor: 0.0, shell: false }
}

/// What has happened to it in the meantime.
fn mended(b: &mut Builder, kind: usize) {
    let mut r = Rng::new(kind as u64 * 31 + 5);
    let rope = |b: &mut Builder, y0: f32, y1: f32, c: u32| {
        b.with(paint(c));
        let turns = ((y1 - y0) / 0.032) as usize;
        let n = turns * 8;
        let pts: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * turns as f32 * TAU; way(kind, lerp(y0, y1, t)) + v3(a.sin(), 0.0, a.cos()) * 0.098 }).collect();
        b.tube(&pts, &vec![0.016; n + 1], 4, 1.0, Vec3::Y, true);
    };
    match kind {
        1 => {
            // Broken by a cart, and splinted like a leg.
            b.with(wood(0x9a7650));
            for a in [0.4f32, 2.5, 4.6] {
                let d = v3(a.sin(), 0.0, a.cos()) * 0.098;
                b.beam(way(kind, 1.95) + d, way(kind, 2.95) + d, 0.062, 0.030, d, 0.006);
            }
            for y in [2.08f32, 2.45, 2.82] {
                rope(b, y - 0.05, y + 0.05, 0xc2a878);
            }
        }
        2 => {
            rope(b, 1.40, 1.64, 0xb59a6c);
            rope(b, 5.18, 5.32, 0xb59a6c);
        }
        4 => {
            // Somebody else lives here as well: a box with a hole in it, right under the light.
            b.with(wood(0xa98256));
            let c = way(kind, 3.62) + v3(0.0, 0.0, 0.185);
            b.cube(c, v3(0.095, 0.130, 0.090), 0.008);
            b.with(wood(0x7a4f38));
            b.at(c + v3(0.0, 0.165, 0.012), Quat::from_rotation_x(0.42));
            b.cube(Vec3::ZERO, v3(0.125, 0.012, 0.130), 0.004);
            b.pop();
            b.with(paint(0x17131a));
            b.at(c + v3(0.0, 0.025, 0.0915), Quat::from_rotation_x(PI * 0.5));
            b.disc(0.0, 0.034, 12, true);
            b.pop();
            b.with(wood(0x9a7650));
            b.cylinder(c + v3(0.0, -0.045, 0.09), c + v3(0.0, -0.045, 0.165), 0.008, 0.008, 5, true);
        }
        5 => {
            b.with(brass(1.0));
            b.at(way(kind, 2.35), Quat::IDENTITY);
            b.lathe(&[(0.082, -0.20), (0.100, -0.19), (0.100, 0.19), (0.082, 0.20)], 12, true);
            for (i, y) in [-0.13f32, 0.0, 0.13].iter().enumerate() {
                for k in 0..3 {
                    let a = (k as f32 + i as f32 * 0.5) / 3.0 * TAU;
                    b.blob(1, |d| v3(a.sin() * 0.100, *y, a.cos() * 0.100) + d * 0.014);
                }
            }
            b.pop();
        }
        6 => scarf(b, kind, 0x9c4a52, 0xd8c9a8),
        7 => {
            // It leans, so it has got a stick.
            b.with(wood(0x86654a));
            b.beam(v3(-0.92, 0.0, 0.16), way(kind, 2.72) + v3(-0.06, 0.0, 0.0), 0.075, 0.060, Vec3::Z, 0.008);
            rope(b, 2.60, 2.76, 0xb59a6c);
            b.with(bare(0xbdb3a4));
            b.cube(v3(-1.00, 0.05, 0.16), v3(0.16, 0.09, 0.13), 0.02);
        }
        8 => {
            // A jar of paint and a brush, for when he comes by again.
            b.with(paint(0x8f9aa8));
            b.at(v3(0.34, 0.15, 0.26), Quat::IDENTITY);
            b.lathe(&[(0.0, 0.0), (0.075, 0.0), (0.078, 0.13), (0.070, 0.135)], 10, false);
            b.with(paint(0xf6f0e2));
            b.disc(0.115, 0.070, 10, true);
            b.with(wood(0xb08a5a));
            b.beam(v3(0.02, 0.10, 0.0), v3(0.10, 0.27, 0.05), 0.016, 0.012, Vec3::Z, 0.0);
            b.pop();
        }
        9 => basket(b, &mut r),
        _ => {}
    }
}

/// It was a cold winter. Its two ends hang down on one side.
fn scarf(b: &mut Builder, kind: usize, a: u32, c: u32) {
    for i in 0..5 {
        let y = 2.02 + i as f32 * 0.062;
        b.with(wool(if i % 2 == 0 { a } else { c }));
        b.at(way(kind, y), Quat::from_rotation_x((i as f32 * 2.0).sin() * 0.10) * Quat::from_rotation_z((i as f32 * 1.3).cos() * 0.10));
        b.lathe(&[(0.080, -0.044), (0.118, -0.026), (0.124, 0.004), (0.112, 0.034), (0.078, 0.046)], 12, false);
        b.pop();
    }
    for (x, long, turn) in [(-0.035f32, 0.62f32, 0.05f32), (0.055, 0.44, -0.12)] {
        let n = 8;
        for i in 0..n {
            let t = |k: usize| k as f32 / n as f32;
            let p = |k: usize| way(kind, 2.12) + v3(x + turn * t(k) * 0.4, -long * t(k), 0.128 + 0.020 * (t(k) * 5.0 + x * 20.0).sin());
            b.with(wool(if (i / 2) % 2 == 0 { a } else { c }));
            b.beam(p(i), p(i + 1), 0.105, 0.022, Vec3::Z, 0.004);
        }
        b.with(wool(c));
        for k in 0..5 {
            let q = way(kind, 2.12) + v3(x + turn * 0.4 + (k as f32 - 2.0) * 0.022, -long, 0.130);
            b.beam(q, q - Vec3::Y * 0.06, 0.009, 0.009, Vec3::Z, 0.0);
        }
    }
}

/// Flowers, where one would have expected a hook.
fn basket(b: &mut Builder, r: &mut Rng) {
    let at = v3(-BAR.1, BAR.0 - 0.52, 0.0);
    b.with(iron(1.5));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        b.beam(at + v3(a.sin() * 0.17, 0.0, a.cos() * 0.17), at + Vec3::Y * 0.50, 0.007, 0.007, Vec3::X, 0.0);
    }
    b.with(wood(0x8a6a48));
    b.at(at, Quat::IDENTITY);
    b.lathe(&[(0.0, -0.17), (0.09, -0.16), (0.155, -0.08), (0.180, 0.01), (0.165, 0.015), (0.0, 0.0)], 12, false);
    b.pop();
    for i in 0..26 {
        let a = i as f32 * 2.39996;
        let d = v3(a.sin(), 0.0, a.cos());
        let k = (i as f32 / 26.0).sqrt();
        let p = at + d * 0.17 * k + Vec3::Y * (0.09 * (1.0 - k) + 0.02);
        b.with(Mat::hex(if i % 3 == 0 { 0x4f7a3a } else { 0x3f6a34 }, layer::NONE, 0.9).model(model::FOLIAGE));
        b.tuft(p, (d * 1.1 + Vec3::Y * r.range(-0.3, 0.9)).normalize(), Vec3::Y, r.range(0.10, 0.19), 0.030, 0.2);
        if i % 2 == 0 {
            b.with(Mat::hex(*r.pick(&[0xe0604c, 0xf08a72, 0xf6d6c4]), layer::NONE, 0.8).model(model::FOLIAGE));
            b.blob(1, |q| p + d * 0.05 + Vec3::Y * 0.10 + q * v3(0.040, 0.030, 0.040));
        }
    }
}

/// The last lamp: it was here before the Avenue was.
pub fn last_post() -> Model {
    let part = |detail: u32| {
        let mut b = Builder::new();
        let fine = detail == 0;
        let bow = |y: f32| v3(0.0, y, 0.0) + v3(0.070, 0.0, 0.030) * smoothstep(1.4, 3.6, y) * smoothstep(5.8, 3.9, y);
        // Three steps, hollow in the middle from whoever has been sitting on them.
        for (i, (r, y0, y1)) in [(1.34f32, -0.3f32, 0.17f32), (1.02, 0.12, 0.35), (0.74, 0.30, 0.55)].into_iter().enumerate() {
            b.with(bare([0xcfc6b5, 0xd8cfbe, 0xe0d7c6][i]));
            if detail == 2 {
                b.cylinder(Vec3::Y * y0, Vec3::Y * y1, r, r, 6, true);
                continue;
            }
            b.lathe(&[(r, y0), (r, y1 - 0.035), (r - 0.035, y1), (0.0, y1)], 8, true);
        }
        if detail == 2 {
            b.with(iron(1.0));
            b.cylinder(v3(0.0, 0.5, 0.0), v3(0.0, 5.86, 0.0), 0.26, 0.11, 5, false);
            b.cube(v3(0.0, 4.36, 0.0), v3(0.86, 0.045, 0.045), 0.0);
        } else {
            let segs = if fine { 16 } else { 8 };
            b.with(iron(0.95));
            b.lathe(&[(0.470, 0.54), (0.480, 0.62), (0.400, 0.72), (0.365, 1.00), (0.300, 1.34), (0.205, 1.62), (0.170, 1.74)], segs, false);
            b.with(iron(1.3));
            b.lathe(&[(0.170, 1.73), (0.222, 1.77), (0.226, 1.85), (0.160, 1.90)], segs, false);
            b.with(iron(1.0));
            let n = 10;
            let y = |i: usize| lerp(1.88, 5.84, i as f32 / n as f32);
            b.tube(&(0..=n).map(|i| bow(y(i))).collect::<Vec<_>>(), &(0..=n).map(|i| lerp(0.142, 0.092, i as f32 / n as f32)).collect::<Vec<_>>(), segs, 1.0, Vec3::X, false);
            b.with(iron(1.25));
            for (y, x, r) in [(4.36f32, 0.88f32, 0.042f32), (5.08, 0.52, 0.032)] {
                b.tube(&[v3(-x, y + 0.02, 0.0), bow(y), v3(x, y - 0.02, 0.0)], &[r * 0.8, r, r * 0.8], 7, 1.0, Vec3::Y, true);
            }
        }
        if fine {
            for (y, r, h) in [(2.55f32, 0.158f32, 0.05f32), (3.46, 0.150, 0.045), (4.36, 0.155, 0.085), (5.08, 0.142, 0.065), (5.78, 0.160, 0.075)] {
                b.at(bow(y), Quat::IDENTITY);
                b.lathe(&[(r * 0.82, -h), (r, -h * 0.6), (r * 1.12, 0.0), (r, h * 0.6), (r * 0.82, h)], 14, false);
                b.pop();
            }
            for s in [-1.0f32, 1.0] {
                for (y, x) in [(4.36f32, 0.88f32), (5.08, 0.52)] {
                    b.blob(1, |d| v3(s * (x + 0.02), y - 0.02 * s, 0.0) + d * 0.055);
                }
                b.tube(&[bow(3.73) + v3(s * 0.12, 0.0, 0.0), v3(s * 0.30, 3.80, 0.0), v3(s * 0.48, 4.03, 0.0), v3(s * 0.52, 4.31, 0.0)], &[0.020, 0.024, 0.024, 0.016], 6, 1.0, Vec3::Z, false);
            }
            // Leaves of iron climb up the bell.
            b.with(Mat { metal: 0.3, ..Mat::hex(0x4f7a72, layer::METAL, 0.6) });
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                let d = v3(a.sin(), 0.0, a.cos());
                b.tuft(d * 0.405 + Vec3::Y * 0.70, (Vec3::Y - d * 0.16).normalize(), d, if i % 2 == 0 { 0.74 } else { 0.52 }, 0.105, 0.10);
            }
            b.with(iron(1.2));
            scrolls(&mut b, 5.16, 1.35, 4);
            // The hook where a coat hangs, on other evenings.
            b.with(brass(1.1));
            b.tube(&[bow(4.02) + v3(0.0, 0.0, 0.13), v3(0.0, 3.99, 0.24), v3(0.0, 4.04, 0.31), v3(0.0, 4.12, 0.31)], &[0.022, 0.020, 0.018, 0.022], 7, 1.0, Vec3::X, true);
        }
        frame(&mut b, 3, detail);
        b.at(v3(0.0, 7.09, 0.0), Quat::from_rotation_z(-0.05) * Quat::from_rotation_x(0.03));
        hat(&mut b, 1.74, 0.5, true, detail);
        b.pop();
        if fine {
            ladder(&mut b, v3(-1.42, 0.0, 0.66), v3(-0.62, 4.43, 0.05), 0.40);
            candles(&mut b);
        }
        Part::solid(b.finish())
    };
    Model { name: "last lamp", lods: vec![(part(0), 60.0), (part(1), 190.0), (part(2), 1600.0)], impostor: 0.0, shell: false }
}

fn ladder(b: &mut Builder, foot: Vec3, head: Vec3, wide: f32) {
    let up = (head - foot).normalize();
    let side = up.cross(Vec3::Z).normalize_or(Vec3::X);
    let side = (side - up * side.dot(up)).normalize();
    let out = side.cross(up);
    b.with(wood(0xa27d54));
    for s in [-1.0f32, 1.0] {
        b.beam(foot + out * s * wide * 0.5, head + up * 0.35 + out * s * wide * 0.42, 0.040, 0.066, side, 0.008);
    }
    let n = ((head - foot).length() / 0.31) as usize;
    for i in 1..=n {
        let p = foot + up * i as f32 * 0.31;
        let w = wide * lerp(0.5, 0.42, i as f32 / n as f32);
        // One rung is newer than the others.
        b.with(wood(if i == 5 { 0xd8b98a } else { 0x957250 }));
        b.cylinder(p - out * w, p + out * w, 0.016, 0.016, 6, false);
    }
}

/// Stubs of candles on the steps, and a jar with whatever is in flower.
fn candles(b: &mut Builder) {
    let mut r = Rng::new(12);
    for (a, d, y, h) in [(0.55f32, 0.86f32, 0.35f32, 0.11f32), (0.72, 0.93, 0.35, 0.06), (0.40, 1.16, 0.17, 0.08), (-0.62, 1.18, 0.17, 0.13), (-0.80, 1.10, 0.17, 0.05), (2.9, 0.88, 0.35, 0.09)] {
        let p = v3(a.sin() * d, y, a.cos() * d);
        b.at(p, Quat::IDENTITY);
        b.with(Mat::hex(0xf1e6cf, layer::NONE, 0.6).model(model::SKIN));
        b.lathe(&[(0.070, 0.0), (0.052, 0.008), (0.030, 0.014), (0.028, h * 0.7), (0.031, h * 0.9), (0.022, h), (0.0, h * 0.94)], 9, false);
        b.with(paint(0x2a2228));
        b.beam(v3(0.0, h * 0.9, 0.0), v3(0.004, h + 0.022, 0.0), 0.005, 0.005, Vec3::X, 0.0);
        b.pop();
    }
    let p = v3(0.44, 0.35, 0.78);
    b.at(p, Quat::IDENTITY);
    b.with(Mat::hex(0x9fc0c4, layer::NONE, 0.3));
    b.lathe(&[(0.0, 0.0), (0.050, 0.0), (0.056, 0.07), (0.044, 0.105), (0.048, 0.125)], 10, false);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let q = v3(a.sin() * r.range(0.03, 0.10), r.range(0.19, 0.30), a.cos() * r.range(0.03, 0.10));
        b.with(paint(0x5a7a3c));
        b.beam(v3(0.0, 0.08, 0.0), q, 0.006, 0.006, Vec3::X, 0.0);
        b.with(Mat::hex(*r.pick(&[0xe85a42, 0xf3e3b0, 0x7a86d8]), layer::NONE, 0.8).model(model::FOLIAGE));
        b.blob(1, |d| q + d * v3(0.030, 0.018, 0.030));
    }
    b.pop();
}

/// A lamp of the road from Tollbridge: the little sister, on a stick from the hedge.
pub fn road_post(kind: usize) -> Model {
    let part = |detail: u32| {
        let mut b = Builder::new();
        let mut r = Rng::new(500 + kind as u64);
        let lean = v2(r.s(), r.s()) * 0.10;
        let bow = |y: f32| smoothstep(0.0, 2.6, y) * smoothstep(4.9, 2.6, y);
        let at = |y: f32| v3(lean.x * bow(y), y, lean.y * bow(y));
        if detail < 2 {
            // Stones to keep it upright.
            for i in 0..if detail == 0 { 7 } else { 3 } {
                let a = i as f32 / 7.0 * TAU + r.s() * 0.2;
                let k = r.range(0.10, 0.17);
                b.with(bare(*r.pick(&[0xbdb5a8, 0xa9a29a, 0xccc3b4])));
                let c = v3(a.sin(), 0.0, a.cos()) * r.range(0.15, 0.24);
                b.at(c + Vec3::Y * 0.05, Quat::from_rotation_y(a) * Quat::from_rotation_x(r.s() * 0.3));
                b.cube(Vec3::ZERO, v3(k, k * 0.75, k * 0.9), k * 0.35);
                b.pop();
            }
        }
        b.with(wood([0x8a6a4a, 0x7c6048, 0x957454][kind % 3]));
        let n = [7usize, 3, 1][detail as usize];
        let y = |i: usize| lerp(-0.4, 4.72, i as f32 / n as f32);
        b.tube(&(0..=n).map(|i| at(y(i))).collect::<Vec<_>>(), &(0..=n).map(|i| lerp(0.092, 0.056, i as f32 / n as f32)).collect::<Vec<_>>(), [8, 5, 4][detail as usize], 1.0, Vec3::X, false);
        if detail < 2 {
            b.with(iron(1.2));
            b.tube(&[v3(-0.38, 4.14, 0.0), at(4.14), v3(0.38, 4.14, 0.0)], &[0.016, 0.021, 0.016], 5, 1.0, Vec3::Y, true);
            for y in [4.14f32, 4.66] {
                b.at(at(y), Quat::IDENTITY);
                b.lathe(&[(0.058, -0.04), (0.076, -0.03), (0.076, 0.03), (0.058, 0.04)], 8, true);
                b.pop();
            }
        }
        frame(&mut b, 4, detail);
        b.at(v3(0.0, 5.32, 0.0), Quat::from_rotation_z(lean.x * 0.5) * Quat::from_rotation_x(lean.y * 0.5));
        hat(&mut b, 0.74, kind as f32 * 1.9, kind == 1, detail);
        b.pop();
        Part::solid(b.finish())
    };
    Model { name: "road lamp", lods: vec![(part(0), 26.0), (part(1), 90.0), (part(2), 900.0)], impostor: 0.0, shell: false }
}

/// A small enamelled plate for a number. The digits come separately.
pub fn plate() -> Mesh {
    let mut b = Builder::new();
    b.with(iron(1.2));
    b.push(Mat4::from_scale(v3(1.0, 0.68, 1.0)));
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.118, -0.012), (0.124, 0.0), (0.112, 0.007)], 18, false);
    b.with(Mat::hex(ENAMEL, layer::NONE, 0.5));
    b.disc(0.006, 0.113, 18, true);
    b.pop();
    b.pop();
    b.finish()
}

/// A figure one metre high, to be made smaller: for plates and for the board at the queue.
pub fn digit(c: char) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x23212c));
    b.write(&c.to_string(), 1.0, 0.15, false);
    b.finish()
}
