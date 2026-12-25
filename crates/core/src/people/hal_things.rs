//! What the Lamplighter carries: seven metres of pole, and a hat with eight lanterns on its brim.
//!
//! Lengths are in units of his skeleton, which is [`TALL`] times as big as a man's.

use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::tailor::grid;
use glam::{Mat4, Quat, Vec3};

/// How big he is: metres to one unit of his skeleton.
pub const TALL: f32 = 2.2;
/// How far the pole reaches beyond the right hand, up to the wick, and how far behind it.
pub const UP: f32 = 1.75;
pub const DOWN: f32 = 1.43;
/// Half as thick as the pole is where somebody might run along it, and how far below its middle the
/// point of the claw hangs.
pub const THICK: f32 = 0.031;
pub const CLAW: f32 = 0.172;

pub(crate) fn brass() -> Mat {
    steel(0xd2a24a, 0.30)
}
/// Brass where nobody has polished it for a hundred years.
pub(crate) fn tarnished() -> Mat {
    steel(0x8c6a34, 0.42)
}
pub(crate) const FLAME: u32 = 0xffa63c;

/// How thick the pole is, `y` from the hand.
fn shaft(y: f32) -> f32 {
    // Slim where he holds it, stout above, and a little thinner towards the lamp.
    let grip = smoothstep(0.17, 0.36, y).max(smoothstep(-0.82, -1.00, y) * 0.6);
    lerp(0.0232, THICK, grip) * lerp(1.0, 0.90, smoothstep(0.7, 1.5, y))
}

/// Ash wood bound in brass: a claw, a key for the little doors of lamps, and a flame.
pub(crate) fn pole(b: &mut Builder) {
    // It grew, nobody turned it: hardly straight, but one has to look twice.
    let way = |y: f32| v3(0.0075 * (y * 2.3 + 0.4).sin(), y, 0.0060 * (y * 1.7 + 2.0).sin()) * v3(smoothstep(0.05, 0.6, y.abs()), 1.0, smoothstep(0.05, 0.6, y.abs()));
    let ash = cloth(0x8f7356);
    b.with(ash);
    let n = 64;
    let at = |i: usize| lerp(-1.36, 1.46, i as f32 / n as f32);
    b.tube(&(0..=n).map(|i| way(at(i))).collect::<Vec<_>>(), &(0..=n).map(|i| shaft(at(i))).collect::<Vec<_>>(), 14, 1.0, Vec3::Z, false);
    // The grain, as a pen would draw it.
    b.with(ash.tint(0.50));
    for (i, (y, len, a)) in [(0.24f32, 0.30f32, 0.3f32), (0.42, 0.30, 2.2), (0.62, 0.36, 4.1), (0.80, 0.26, 1.2), (0.96, 0.32, 5.4), (1.12, 0.26, 3.0), (0.50, 0.22, 5.2), (-0.96, 0.22, 1.0), (-1.16, 0.18, 3.6), (-0.90, 0.20, 5.0)].into_iter().enumerate() {
        let line: Vec<Vec3> = (0..=10).map(|k| { let t = k as f32 / 10.0; let y = y + len * t; let a = a + 0.22 * (t * 5.0 + i as f32).sin(); way(y) + v3(a.cos(), 0.0, a.sin()) * shaft(y) * 0.995 }).collect();
        let thick: Vec<f32> = (0..=10).map(|k| 0.0004 + 0.0014 * (k as f32 / 10.0 * PI).sin().max(0.0)).collect();
        b.tube(&line, &thick, 4, 1.0, Vec3::Y, false);
    }
    // Flat bands, two together where the strain is.
    let ring = |b: &mut Builder, y: f32, h: f32, m: Mat| {
        let r = shaft(y);
        b.with(m);
        b.at(way(y) - Vec3::Y * y, Quat::IDENTITY);
        b.lathe(&[(r * 0.98, y - h), (r + 0.0034, y - h), (r + 0.0034, y + h), (r * 0.98, y + h)], 16, false);
        b.pop();
    };
    for (y, h) in [(0.330f32, 0.0085f32), (0.356, 0.0085), (0.905, 0.0170), (1.262, 0.0085), (1.288, 0.0085), (-0.90, 0.0130), (-1.215, 0.0085), (-1.240, 0.0085)] {
        ring(b, y, h, brass());
    }
    // Cord where the hands go. It has been renewed more often than the wood.
    // And here it broke, one night, and was mended before morning with what somebody had in her basket.
    for (from, to, c) in [(-0.120f32, 0.130f32, 0x4a3b32), (-0.760, -0.400, 0x3f342e), (0.560, 0.690, 0x767a88)] {
        b.with(leather(c));
        let n = ((to - from) / 0.0085) as usize;
        let p = |i: usize| lerp(from, to, i as f32 / n as f32);
        b.tube(&(0..=n).map(|i| way(p(i))).collect::<Vec<_>>(), &(0..=n).map(|i| shaft(p(i)) + 0.0012 + 0.0022 * (i % 2) as f32).collect::<Vec<_>>(), 12, 1.0, Vec3::Z, false);
        ring(b, from - 0.004, 0.0075, tarnished());
        ring(b, to + 0.004, 0.0075, tarnished());
    }
    // The heel: iron, rounded by a million paving stones.
    b.with(steel(0x565a66, 0.44));
    b.at(Vec3::Y * -DOWN, Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.0165, 0.004), (0.0275, 0.020), (0.0315, 0.046), (0.0310, 0.112), (0.0262, 0.128), (0.0, 0.132)], 14, false);
    b.pop();

    // ---- The head, from the top of the wood
    b.at(Vec3::Y * (UP - 0.415), Quat::IDENTITY);
    b.with(tarnished());
    b.lathe(&[(0.0262, 0.000), (0.0350, 0.013), (0.0365, 0.045), (0.0315, 0.067), (0.0300, 0.145), (0.0330, 0.195), (0.0410, 0.217), (0.0420, 0.237), (0.0320, 0.253), (0.0, 0.253)], 18, false);
    // The burner: a tube with holes for the draught.
    b.with(steel(0x6b4f2c, 0.46));
    b.lathe(&[(0.0245, 0.245), (0.0245, 0.330)], 14, true);
    b.with(Mat::hex(0x140f0c, layer::NONE, 0.95));
    for i in 0..12 {
        let a = (i as f32 + 0.5 * (i / 6) as f32) / 6.0 * TAU;
        b.at(v3(a.cos() * 0.0238, 0.271 + 0.030 * (i / 6) as f32, a.sin() * 0.0238), Quat::IDENTITY);
        b.blob(1, |d| d * 0.0056);
        b.pop();
    }
    b.with(brass());
    b.lathe(&[(0.0245, 0.323), (0.0330, 0.337), (0.0385, 0.363), (0.0360, 0.365), (0.0290, 0.345), (0.0, 0.343)], 16, false);
    b.with(cloth(0xe9e0cc));
    b.cylinder(v3(0.0, 0.340, 0.0), v3(0.0, 0.379, 0.0), 0.0105, 0.0085, 8, true);
    tongue(b, v3(0.0, 0.373, 0.0), 0.0165, 0.070);

    // The claw: out to the side and back, so that what it has hold of comes along.
    b.with(steel(0x6c7180, 0.36));
    let claw = [v3(0.012, 0.080, 0.0), v3(0.060, 0.137, 0.0), v3(0.124, 0.145, 0.0), v3(CLAW, 0.097, 0.0), v3(0.183, 0.017, 0.0), v3(0.160, -0.055, 0.0), v3(0.118, -0.095, 0.0)];
    let line: Vec<Vec3> = (0..=26).map(|i| curve(&claw, i as f32 / 26.0)).collect();
    let thick: Vec<f32> = (0..=26).map(|i| { let t = i as f32 / 26.0; lerp(0.0165, 0.0190, smoothstep(0.0, 0.3, t)) * (1.0 - smoothstep(0.52, 1.04, t)).max(0.03).powf(0.7) }).collect();
    b.tube(&line, &thick, 10, 0.80, Vec3::Z, true);
    // Its back has been hammered flat, and shines where it has been at work.
    b.with(steel(0xc9ced8, 0.26));
    let edge: Vec<Vec3> = line[13..].iter().zip(&line[12..]).map(|(p, q)| { let d = (*p - *q).normalize_or(Vec3::NEG_Y); *p + v3(-d.y, d.x, 0.0) * -0.0088 }).collect();
    let fine: Vec<f32> = (0..edge.len()).map(|i| 0.0062 * (1.0 - i as f32 / (edge.len() - 1) as f32).max(0.05).sqrt()).collect();
    b.tube(&edge, &fine, 6, 0.6, Vec3::Z, true);
    b.with(brass());
    b.lathe(&[(0.030, 0.079), (0.0385, 0.085), (0.0400, 0.103), (0.0385, 0.121), (0.030, 0.127)], 16, false);
    // The key for the little doors.
    b.beam(v3(-0.026, 0.183, 0.0), v3(-0.092, 0.211, 0.0), 0.0135, 0.0100, Vec3::Y, 0.002);
    b.beam(v3(-0.086, 0.185, 0.0), v3(-0.086, 0.241, 0.0), 0.0110, 0.0100, Vec3::X, 0.002);
    b.beam(v3(-0.066, 0.201, 0.0), v3(-0.066, 0.229, 0.0), 0.0090, 0.0090, Vec3::X, 0.002);
    b.pop();
}

/// A little fire standing still: what is left of one when nobody draws it. The living one is laid
/// over it by whoever draws him.
fn tongue(b: &mut Builder, at: Vec3, r: f32, h: f32) {
    b.at(at, Quat::IDENTITY);
    for (k, c, e) in [(1.0f32, FLAME, 2.4f32), (0.62, 0xffdf9a, 5.0)] {
        b.with(Mat::glow(c, e));
        let row = |t: f32| (r * k * (t * 4.4).min(1.0).powf(0.55) * (1.0 - t).max(0.0).powf(0.80) * 1.12, t * h * k);
        b.lathe(&(0..=9).map(|i| row(i as f32 / 9.0)).collect::<Vec<_>>(), 10, false);
    }
    b.pop();
}

// ---------------------------------------------------------------- The hat

/// Where the brim ends, on a head of size one.
const BRIM: f32 = 0.3175;
/// The opening at the top of the hat, seen from the joint of his head: where the smoke comes out.
pub const HAT_TOP: Vec3 = Vec3::new(0.128, 0.690, 0.040);
/// Lanterns on it, and how long one of them hangs.
pub const LANTERNS: usize = 8;
const HANG: f32 = 0.128;

/// How high the brim stands at an angle (0 in front) and a part of its width. It has been sat on.
fn brim(a: f32, t: f32) -> Vec3 {
    let r = v3(0.0740, 0.0, 0.0930).lerp(v3(BRIM, 0.0, BRIM), t);
    // Higher before the face, so that one looks out from under it, and low over the neck.
    let y = 0.010 * (1.0 - t) + t.powf(1.6) * (0.012 * a.cos() - 0.028 + 0.017 * (2.0 * a + 0.9).sin() + 0.010 * (3.0 * a + 2.2).sin());
    v3(a.sin() * r.x, y, -a.cos() * r.z)
}
/// Where the hook of one of the lanterns sits, on a head of size one.
fn hook(i: usize) -> Vec3 {
    // None hangs before the face: it looks out between two of them.
    let a = (i as f32 + 0.5) / LANTERNS as f32 * TAU;
    brim(a, 0.955) - Vec3::Y * 0.006
}
/// Puts whatever is modelled round the band of the hat where the hat is.
fn seat(b: &Body) -> Mat4 {
    let hs = b.build.head;
    Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_x(0.05) * Quat::from_rotation_z(-0.035), b.head() + v3(0.0, 0.050, 0.008) * hs)
}

/// The line up the middle of the crown: straight as far as the band, and then somebody sat on it.
fn crooked(t: f32) -> Vec3 {
    curve(&[v3(0.0, 0.0, 0.0), v3(-0.002, 0.082, 0.002), v3(-0.010, 0.158, 0.004), v3(0.014, 0.226, 0.018), v3(0.074, 0.276, 0.036), v3(0.114, 0.346, 0.040), v3(0.112, 0.422, 0.024)], t)
}

/// Which joints of his belong to the hat: they go along when he takes it off.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    /// Brim and band, then the crown above the kink, then the lanterns.
    pub hat: u8,
    pub crown: u8,
    pub lantern: u8,
}

/// The hat, with everything on it. Has to be the first thing with strings on that body: the joints
/// of what hangs from it are counted from the first one that is not a bone.
pub(crate) fn hat(b: &mut Body) -> Joints {
    let m = seat(b);
    let at = |p: Vec3| m.transform_point3(p);
    let stiff = Chain { parent: HEAD, pts: vec![], stiff: 60.0, drag: 6.0, gravity: 0.0, wind: 0.0, keep: Keep::Nothing, swing: 0.0, next: None };
    let first = b.rig.chains.len();
    b.rig.chains.push(Chain { pts: vec![at(Vec3::ZERO), at(v3(0.0, 0.18, 0.0))], ..stiff.clone() });
    // What is above the kink nods a moment after he does.
    b.rig.chains.push(Chain { pts: vec![at(crooked(0.42)), at(crooked(1.0))], stiff: 14.0, drag: 3.0, gravity: 0.2, wind: 0.05, swing: 0.13, ..stiff.clone() });
    for i in 0..LANTERNS {
        b.rig.chains.push(Chain { pts: vec![at(hook(i)), at(hook(i)) - Vec3::Y * HANG * b.build.head], stiff: 0.7, drag: 1.1, gravity: 1.0, wind: 0.25, swing: 1.25, ..stiff.clone() });
    }
    let j = |k: usize| b.rig.chain_base(first + k);
    let joints = Joints { hat: j(0), crown: j(1), lantern: j(2) };

    let felt = cloth(0x2c2d3e);
    let under = cloth(0x4c4049);
    let mut low = Builder::new();
    low.push(m);
    // ---- The brim
    let (cols, rows) = (72, 6);
    let net = |g: f32| -> Vec<Vec<Vec3>> { (0..=rows).map(|j| (0..=cols).map(|i| brim(i as f32 / cols as f32 * TAU, j as f32 / rows as f32) + Vec3::Y * g).collect()).collect() };
    low.with(felt);
    grid(&mut low, &net(0.0035), &|_| Vec3::Y);
    low.with(under);
    grid(&mut low, &net(-0.0035), &|_| Vec3::NEG_Y);
    low.with(felt.tint(1.5));
    low.tube(&(0..=cols).map(|i| brim(i as f32 / cols as f32 * TAU, 1.0)).collect::<Vec<_>>(), &[0.0052; 73], 7, 1.0, Vec3::Y, false);
    // Lines where it has been bent.
    low.with(felt.tint(0.45));
    for (a, t0, t1, bow) in [(0.62f32, 0.28f32, 0.92f32, 0.10f32), (2.35, 0.22, 0.80, -0.12), (3.60, 0.35, 0.95, 0.10), (5.05, 0.25, 0.75, -0.08)] {
        let line: Vec<Vec3> = (0..=12).map(|k| { let t = k as f32 / 12.0; brim(a + bow * (t * PI).sin(), lerp(t0, t1, t)) + Vec3::Y * 0.0042 }).collect();
        low.tube(&line, &(0..=12).map(|k| 0.0004 + 0.0018 * (1.0 - k as f32 / 12.0)).collect::<Vec<_>>(), 4, 0.7, Vec3::Y, false);
    }
    // ---- The crown, up to the kink
    let round = |t: f32, a: f32, g: f32| {
        let r = v3(0.0875, 0.0, 0.1065).lerp(Vec3::splat(0.0810), smoothstep(0.0, 0.40, t));
        // Pinched where it broke, wider at the top like a chimney.
        let k = 1.0 - 0.19 * (-((t - 0.52) / 0.080).powi(2)).exp() + 0.17 * smoothstep(0.62, 1.0, t);
        // Dents, and folds round the kink.
        let dent = 0.010 * (-((wrap_angle(a - 2.6)) / 0.5).powi(2) - ((t - 0.27) / 0.09).powi(2)).exp() + 0.012 * (-((wrap_angle(a - 5.3)) / 0.45).powi(2) - ((t - 0.80) / 0.10).powi(2)).exp();
        let fold = 0.0042 * ((t - 0.50) * 95.0 + 1.6 * (a + 0.6).sin()).sin() * (-((t - 0.50) / 0.085).powi(2)).exp();
        let d = (crooked((t + 0.02).min(1.0)) - crooked((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
        let q = Quat::from_rotation_arc(Vec3::Y, d);
        crooked(t) + q * (v3(a.sin() * r.x, 0.0, -a.cos() * r.z) * k * (1.0 + (g + fold - dent) / 0.08))
    };
    let side = |lo: f32, hi: f32, n: usize| -> Vec<Vec<Vec3>> { (0..=n).map(|j| (0..=40).map(|i| round(lerp(lo, hi, j as f32 / n as f32), i as f32 / 40.0 * TAU, 0.0)).collect()).collect() };
    low.with(felt);
    grid(&mut low, &side(0.0, 0.46, 15), &|p| p * v3(1.0, 0.0, 1.0));
    // Three lines where it has given way.
    low.with(felt.tint(0.42));
    for (t, a0, a1) in [(0.395f32, 0.3f32, 2.3f32), (0.425, 2.6, 4.4), (0.44, 4.9, 6.6)] {
        let line: Vec<Vec3> = (0..=14).map(|k| { let u = k as f32 / 14.0; round(t + 0.012 * (u * PI).sin(), lerp(a0, a1, u), 0.0012) }).collect();
        low.tube(&line, &(0..=14).map(|k| 0.0003 + 0.0016 * (k as f32 / 14.0 * PI).sin()).collect::<Vec<_>>(), 4, 0.8, Vec3::Y, false);
    }
    // ---- A band of brass, and in it the wicks he will need next
    for (t, g, w, c) in [(0.074f32, 0.0036f32, 0.0190f32, tarnished()), (0.074, 0.0062, 0.0045, brass())] {
        for s in if w > 0.01 { vec![0.0f32] } else { vec![-0.040, 0.040] } {
            low.with(c);
            let line: Vec<Vec3> = (0..=48).map(|i| round(t + s, i as f32 / 48.0 * TAU, g)).collect();
            low.tube(&line, &[w; 49], 8, if w > 0.01 { 0.30 } else { 1.0 }, Vec3::Y, false);
        }
    }
    for (i, (a, h, lean)) in [(1.18f32, 0.118f32, 0.10f32), (1.32, 0.142, -0.04), (1.47, 0.108, -0.14), (1.60, 0.130, 0.06)].into_iter().enumerate() {
        let p = round(0.040, a, 0.010);
        let out = v3(a.sin(), 0.0, -a.cos());
        let q = p + v3(out.z * -lean, 1.0, out.x * lean) * h + out * 0.014;
        low.with(cloth(0xe6dcc4));
        low.cylinder(p, q, 0.0056, 0.0052, 7, true);
        // The third one has been used before, and put back. One never knows.
        low.with(if i == 2 { cloth(0x1b1614) } else { cloth(0xb7a88c) });
        low.cylinder(q - (q - p) * 0.10, q + (q - p) * 0.03, 0.0062, 0.0050, 7, true);
    }
    // Hooks along the edge.
    low.with(tarnished());
    for i in 0..LANTERNS {
        let p = hook(i);
        let ring: Vec<Vec3> = (0..=10).map(|k| { let (s, c) = (k as f32 / 10.0 * TAU).sin_cos(); let o = v3(p.x, 0.0, p.z).normalize(); p + (o * c + Vec3::Y * s) * 0.0085 + Vec3::Y * 0.004 }).collect();
        low.tube(&ring, &[0.0026; 11], 5, 1.0, Vec3::Y, false);
    }
    low.pop();
    let from = b.mesh.verts.len();
    b.attach(joints.hat, low);

    // ---- Above the kink, with a lid that does not close. The lanterns draw through it.
    let mut top = Builder::new();
    top.push(m);
    top.with(felt);
    grid(&mut top, &side(0.44, 1.0, 14), &|p| { let c = crooked(0.75); (p - c) * v3(1.0, 0.0, 1.0) });
    top.with(cloth(0x16161c));
    grid(&mut top, &(0..=5).map(|j| (0..=40).map(|i| round(lerp(1.0, 0.86, j as f32 / 5.0), i as f32 / 40.0 * TAU, -0.004 - 0.010 * j as f32)).collect()).collect::<Vec<_>>(), &|p| crooked(1.0) - p + Vec3::Y * 0.02);
    top.with(cloth(0x0d0c10));
    let c = crooked(0.90);
    top.at(c, Quat::from_rotation_arc(Vec3::Y, (crooked(1.0) - crooked(0.9)).normalize()));
    top.disc(0.0, 0.082, 28, true);
    top.pop();
    top.with(felt.tint(1.5));
    top.tube(&(0..=40).map(|i| round(1.0, i as f32 / 40.0 * TAU, 0.0)).collect::<Vec<_>>(), &[0.0046; 41], 6, 1.0, Vec3::Y, false);
    // The lid hangs on by a quarter of its edge.
    let hinge = round(1.0, 2.7, 0.0);
    let axis = (round(1.0, 2.1, 0.0) - round(1.0, 3.3, 0.0)).normalize();
    top.push(Mat4::from_translation(hinge) * Mat4::from_quat(Quat::from_axis_angle(axis, 0.36)) * Mat4::from_translation(-hinge));
    top.with(felt.tint(1.12));
    let lid = |r: f32, g: f32| -> Vec<Vec3> { (0..=36).map(|i| { let a = i as f32 / 36.0 * TAU; crooked(1.0).lerp(round(1.0, a, 0.002), r) + Vec3::Y * (g + 0.010 * (1.0 - r * r)) }).collect() };
    grid(&mut top, &[lid(0.02, 0.004), lid(0.35, 0.004), lid(0.70, 0.004), lid(1.0, 0.004)], &|_| Vec3::Y);
    top.with(under.tint(0.6));
    grid(&mut top, &[lid(0.02, -0.002), lid(0.35, -0.002), lid(0.70, -0.002), lid(1.0, -0.002)], &|_| Vec3::NEG_Y);
    top.with(felt.tint(1.5));
    top.tube(&lid(1.0, 0.001), &[0.0042; 37], 6, 1.0, Vec3::Y, false);
    top.pop();
    // Mended once, in the only blue there was, by somebody who usually knits.
    let patch = |u: f32, v: f32, g: f32| round(0.74 + 0.105 * v, 0.62 + 0.42 * u, g);
    top.with(cloth(0x5a6f9e));
    grid(&mut top, &(0..=5).map(|j| (0..=5).map(|i| patch(i as f32 / 2.5 - 1.0, j as f32 / 2.5 - 1.0, 0.0030)).collect()).collect::<Vec<_>>(), &|_| v3(0.5, 0.0, -0.8));
    top.with(cloth(0xd9cfb4));
    for k in 0..4 {
        for i in 0..4 {
            let t = (i as f32 - 1.5) * 0.52;
            let turn = |a: f32, b: f32| [(a, b), (-b, a), (-a, -b), (b, -a)][k];
            let ((a0, b0), (a1, b1)) = (turn(t, 0.74), turn(t + 0.05, 1.20));
            top.tube(&[patch(a0, b0, 0.0046), patch(a1, b1, 0.0026)], &[0.0017, 0.0017], 4, 1.0, Vec3::Y, true);
        }
    }
    top.pop();
    b.attach(joints.crown, top);

    // ---- Eight lanterns
    for i in 0..LANTERNS {
        let mut l = Builder::new();
        let hs = b.build.head;
        l.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_y(-(i as f32 + 0.5) / LANTERNS as f32 * TAU), at(hook(i))));
        l.push(Mat4::from_scale(Vec3::splat(0.88)));
        lantern(&mut l);
        l.pop();
        l.pop();
        b.attach(joints.lantern + i as u8, l);
    }
    b.mesh.pen(from, 0.9);
    joints
}

/// One of them, hanging from its hook at the origin; on a head of size one.
fn lantern(b: &mut Builder) {
    let (dark, light) = (tarnished(), brass());
    b.with(light);
    let ring: Vec<Vec3> = (0..=12).map(|k| { let (s, c) = (k as f32 / 12.0 * TAU).sin_cos(); v3(c * 0.0095, -0.0105 + s * 0.0105, 0.0) }).collect();
    b.tube(&ring, &[0.0024; 13], 5, 1.0, Vec3::Z, false);
    b.with(dark);
    b.lathe(&[(0.0, -0.0185), (0.0070, -0.0190), (0.0095, -0.0260), (0.0080, -0.0290), (0.0270, -0.0430), (0.0345, -0.0470), (0.0335, -0.0500), (0.0, -0.0500)], 12, true);
    // Six panes with the light behind them, brighter in the middle, and the bars between.
    let corner = |k: usize, r: f32, y: f32| { let (s, c) = ((k as f32 + 0.5) / 6.0 * TAU).sin_cos(); v3(c * r, y, s * r) };
    for k in 0..6 {
        let rows = [(-0.0500f32, 0.0255f32), (-0.0690, 0.0268), (-0.0880, 0.0262), (-0.1030, 0.0232)];
        for w in rows.windows(2) {
            let mid = (w[0].0 + w[1].0) * 0.5;
            b.with(Mat::glow(if mid < -0.066 { 0xffbe5c } else { 0xf09a34 }, if mid < -0.090 { 1.5 } else if mid < -0.066 { 2.1 } else { 1.15 }));
            b.quad(corner(k, w[0].1, w[0].0), corner(k + 1, w[0].1, w[0].0), corner(k + 1, w[1].1, w[1].0), corner(k, w[1].1, w[1].0));
        }
        b.with(dark);
        b.tube(&rows.map(|(y, r)| corner(k, r + 0.0010, y)), &[0.0026; 4], 5, 1.0, Vec3::X, false);
    }
    b.with(light);
    b.lathe(&[(0.0, -0.1160), (0.0060, -0.1150), (0.0080, -0.1105), (0.0170, -0.1085), (0.0275, -0.1060), (0.0275, -0.1015), (0.0, -0.1010)], 12, true);
}
