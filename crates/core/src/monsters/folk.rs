//! What goes on two legs and is nobody: here the thieves of light. Those who show people out are in
//! [`super::ushers`].
//!
//! A Wickling is a candle stub that has bent itself arms and legs out of wire. What it feels stands
//! on its head: the flame is small when it is afraid and tall when it is about to jump. The Snuffer
//! is a church candle with a paunch, dressed in his own candlestick, and the only one of them whose
//! wick is out.

use crate::body::*;
use crate::cast::Who;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::scene::{joint, Joint};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3, Vec4};

pub(crate) use super::ushers::{headusher, usher};

pub(super) fn wax(c: u32) -> Mat {
    Mat { emissive: 0.04, ..skin(c) }
}
fn wire() -> Mat {
    steel(0x5d6272, 0.42)
}
pub(super) fn brass() -> Mat {
    steel(0xc8963c, 0.30)
}
const SOOT: u32 = 0x1a1416;

// ---------------------------------------------------------------- Fire

/// The two flames such a creature can have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    /// The one on its own wick: 0 is out, 0.35 afraid, 1 as usual, 2.2 about to jump.
    pub own: f32,
    /// One that it has stolen, between its hands.
    pub loot: f32,
    /// Beaten, it goes down into itself: at 1 there is only the puddle ([`super::pieces::Bits::Wax`]).
    pub melt: f32,
}

impl Default for Fire {
    fn default() -> Self {
        Fire { own: 1.0, loot: 0.0, melt: 0.0 }
    }
}

/// How a flame is coloured from the wick to its tip: three clean tones.
fn glow(t: f32) -> Mat {
    if t < 0.24 {
        Mat::glow(0xfff1c4, 4.2)
    } else if t < 0.60 {
        Mat::glow(0xffc24e, 3.0)
    } else {
        Mat::glow(0xff7d26, 2.2)
    }
}

/// A flame as a drawn shape, on a chain so that it trails and sways.
fn flame(b: &mut Body, parent: u8, foot: Vec3, h: f32, r: f32) {
    let pts: Vec<Vec3> = [(0.0, 0.0), (0.016, 0.26), (-0.020, 0.54), (0.030, 0.80), (0.012, 1.0)].iter().map(|(x, y)| foot + v3(x * h * 2.0, y * h, 0.0)).collect();
    let chain = Chain { parent, pts: vec![], stiff: 10.0, drag: 4.0, gravity: -0.9, wind: 0.9, keep: Keep::Nothing, swing: 1.1, next: None };
    let from = b.mesh.verts.len();
    b.rope(parent, pts, chain, 6, &|t| r * if t < 0.30 { 0.45 + 0.55 * (t / 0.30 * PI * 0.5).sin() } else { (1.0 - ((t - 0.30) / 0.70).powf(1.35)).max(0.02) }, &glow);
    for (i, x) in b.mesh.verts[from..].iter_mut().enumerate() {
        x.v.mat = glow((i / 11) as f32 / 24.0).pack_mat();
    }
    // Below it is open, and there it is brightest.
    let mut m = Builder::new();
    m.with(glow(0.0));
    m.at(foot, Quat::IDENTITY);
    m.blob(2, |d| v3(d.x * r * 0.62, d.y * r * 0.50, d.z * r * 0.62));
    m.pop();
    let base = b.rig.chain_base(b.rig.chains.len() - 1);
    b.mesh.append(m.finish().rigid(base));
    b.mesh.pen(from, 0.0);
}

fn matrix(j: &Joint) -> Mat4 {
    Mat4::from_cols(Vec4::from(j[0]), Vec4::from(j[1]), Vec4::from(j[2]), Vec4::W).transpose()
}

/// Gives both flames their size, and takes from the body what has melted. Works on the finished
/// joints, chains and all; `world` is where it stands.
pub(crate) fn tend(who: Who, rig: &Rig, fire: &Fire, time: f32, world: &Mat4, joints: &mut [Joint]) {
    if !matches!(who, Who::Wickling | Who::Snuffer) || rig.chains.len() < 2 {
        return;
    }
    if fire.melt > 0.0 {
        // It goes down like the sun, and gets wider towards the end.
        let m = fire.melt.min(1.0);
        let tall = (rig.rest[HEAD as usize].y + 0.42) * m;
        let sway = Vec3::new((time * 9.0).sin(), 0.0, (time * 7.0).cos()) * 0.012 * (m * PI).sin();
        let sink = *world * Mat4::from_translation(sway - Vec3::Y * tall) * Mat4::from_scale(Vec3::new(1.0 + 0.55 * m * m, 1.0, 1.0 + 0.55 * m * m)) * world.inverse();
        joints.iter_mut().for_each(|j| *j = joint(&(sink * matrix(j))));
    }
    let hand = |s: usize| matrix(&joints[HAND[s] as usize]).transform_point3(rig.rest[HAND[s] as usize]);
    // What it carries burns above the hollow of its hands.
    let hands = [hand(0), hand(1)];
    let size = matrix(&joints[0]).x_axis.truncate().length();
    let between = (hands[0] + hands[1]) * 0.5 + Vec3::Y * 0.075 * size;
    for (i, k) in [fire.own, fire.loot].map(|k| k * (1.0 - fire.melt.clamp(0.0, 1.0))).into_iter().enumerate() {
        let c = &rig.chains[i];
        let (base, n) = (rig.chain_base(i) as usize, c.pts.len() - 1);
        let root = matrix(&joints[base]).transform_point3(c.pts[0]);
        let tip = matrix(&joints[base + n - 1]).transform_point3(c.pts[n]);
        let q = Quat::from_rotation_arc(Vec3::Y, (tip - root).normalize_or(Vec3::Y));
        // It never stands quite still, and the taller the less.
        let t = time + i as f32 * 3.0;
        let restless = 0.07 * (t * 23.0).sin() + 0.05 * (t * 37.0 + 1.0).sin();
        let (wide, high) = ((k.max(0.0).powf(0.55) * (1.0 - 0.5 * restless)).max(1e-3), (k * (1.0 + restless)).max(1e-3));
        let to = if i == 0 { root } else { between };
        let m = Mat4::from_translation(to) * Mat4::from_quat(q) * Mat4::from_scale(Vec3::new(wide, high, wide)) * Mat4::from_quat(q.inverse()) * Mat4::from_translation(-root);
        for j in &mut joints[base..base + n] {
            *j = joint(&(m * matrix(j)));
        }
    }
}

// ---------------------------------------------------------------- Wax and wire

/// The point of a surface straight behind a place seen from the front.
fn front(f: &Field, x: f32, y: f32) -> Vec3 {
    let mut p = v3(x, y, -0.60);
    for _ in 0..48 {
        p.z += f.eval(p) * 0.85;
    }
    p
}

/// Lays an outline that can be seen from its middle onto the front of a body.
fn painted(m: &mut Builder, f: &Field, c: Vec2, line: &[Vec2], off: f32, mat: Mat) {
    m.with(mat);
    let rows: Vec<Vec<Vec3>> = [0.02f32, 0.5, 1.0].iter().map(|k| (0..=line.len()).map(|i| { let q = c + (line[i % line.len()] - c) * *k; let p = front(f, q.x, q.y); p + f.normal(p, 0.004) * off }).collect()).collect();
    grid(m, &rows, &|_| Vec3::NEG_Z);
}
fn ellipse(c: Vec2, r: Vec2, tilt: f32, n: usize) -> Vec<Vec2> {
    let (s, k) = tilt.sin_cos();
    (0..n).map(|i| { let (y, x) = (i as f32 / n as f32 * TAU).sin_cos(); let q = Vec2::new(x * r.x, y * r.y); c + Vec2::new(q.x * k - q.y * s, q.x * s + q.y * k) }).collect()
}

/// Two strands of wire wound round each other from `a` to `b`, with a coil at the end if it is a
/// joint.
fn twist(m: &mut Builder, a: Vec3, b: Vec3, r: f32, turns: f32, coil: bool) {
    m.with(wire());
    let d = (b - a).normalize();
    let (x, z) = (d.any_orthonormal_vector(), d.cross(d.any_orthonormal_vector()));
    let n = (turns * 7.0) as usize;
    for k in 0..2 {
        let line: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let w = t * turns * TAU + k as f32 * PI; a.lerp(b, t) + (x * w.cos() + z * w.sin()) * r * 0.85 }).collect();
        m.tube(&line, &vec![r; n + 1], 5, 1.0, x, true);
    }
    if coil {
        let line: Vec<Vec3> = (0..=30).map(|i| { let t = i as f32 / 30.0; let w = t * 3.0 * TAU; b + (d * w.cos() + x * w.sin()) * r * 2.5 + z * (t - 0.5) * r * 6.0 }).collect();
        m.tube(&line, &[r * 0.9; 31], 5, 1.0, z, true);
    }
}

/// Arms and legs of wire: `out` is where they come out of the body.
fn limbs(b: &mut Body, r: f32, out: [f32; 2]) {
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        let mut m = Builder::new();
        twist(&mut m, a.lerp(e, out[0]), e, r, 3.5, true);
        b.attach(ARM[s], m);
        let mut m = Builder::new();
        twist(&mut m, e, w, r, 3.5, false);
        b.attach(FORE[s], m);
        let (t, k, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let mut m = Builder::new();
        twist(&mut m, t.lerp(k, out[1]), k, r, 2.5, true);
        b.attach(THIGH[s], m);
        let mut m = Builder::new();
        twist(&mut m, k, f, r, 2.5, false);
        b.attach(SHIN[s], m);
    }
}

/// Hands and shoes, all of wax, and of a size with what such hands are for.
fn mitts(b: &mut Body, c: u32, big: f32, curl: [f32; 2]) {
    let k = b.build.bulk;
    b.build.bulk = big;
    let mut f = Field::default();
    for s in 0..2 {
        b.hand(&mut f, s, curl[s], 0.004, 0);
        b.hand(&mut f, s, curl[s], 0.0, 1);
        let (_, d, ..) = b.hand_frame(s);
        // It has run down over the wire.
        let w = b.j(HAND[s]);
        f.limb(HAND[s], w - d * 0.050, w + d * 0.010, 0.016 * big.sqrt(), 0.030 * big.sqrt(), 0.02);
    }
    b.wear(&f, 0.0085, 0.01, &|_, _| wax(c));
    let mut f = Field::default();
    let q = big.sqrt();
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        f.limb(FOOT[s], a + v3(0.0, 0.020, 0.0), v3(a.x, 0.045, a.z - 0.010), 0.020 * q, 0.046 * q, 0.03);
        f.limb(FOOT[s], v3(a.x, 0.030, a.z + 0.020), v3(t.x, 0.030, t.z + 0.020), 0.050 * q, 0.054 * q, 0.03);
        f.ball(TOE[s], v3(t.x + SIDE[s] * 0.010, 0.030, t.z - 0.020), v3(0.062, 0.042, 0.070) * q, 0.03);
        f.carve_block(v3(a.x, -0.25, 0.0), v3(0.4, 0.25, 0.6), Quat::IDENTITY, 0.006);
    }
    b.wear(&f, 0.0110, 0.02, &|_, _| wax(c));
    b.build.bulk = k;
}

/// What tells the two heads apart.
struct Head {
    /// Height and distance of the eyes, their half width and height, and how much they slant.
    eye: [f32; 5],
    /// Height of the mouth, half its width, half its height when it is wide open.
    mouth: [f32; 3],
    white: Mat,
    wax: u32,
}

/// Eyes, their lids, and a mouth that can do both a grin and a shout.
fn face(b: &mut Body, f: &Field, k: &Head) {
    let from = b.mesh.verts.len();
    let [ey, ex, rx, ry, slant] = k.eye;
    let mut m = Builder::new();
    for s in [-1.0f32, 1.0] {
        let c = Vec2::new(s * ex, ey);
        painted(&mut m, f, c, &ellipse(c, Vec2::new(rx, ry) * 1.24, s * slant, 24), 0.0016, wax(0x7a4a2a));
        painted(&mut m, f, c, &ellipse(c, Vec2::new(rx, ry), s * slant, 24), 0.0034, k.white);
        let p = c + Vec2::new(-s * rx * 0.20, -ry * 0.06);
        painted(&mut m, f, p, &ellipse(p, Vec2::new(rx, ry) * 0.50, 0.0, 18), 0.0052, cloth(SOOT));
        let g = p + Vec2::new(-rx * 0.16, ry * 0.18);
        painted(&mut m, f, g, &ellipse(g, Vec2::splat(rx * 0.17), 0.0, 10), 0.0068, Mat { emissive: 1.4, ..cloth(0xffffff) });
    }
    b.attach(HEAD, m);
    // Lids hang from the upper edge of the eyes, and are as long as they are shut.
    b.rig.rest[LIDS as usize] = v3(0.0, ey + ry * 1.26, 0.0);
    let mut m = Builder::new();
    for s in [-1.0f32, 1.0] {
        let c = Vec2::new(s * ex, ey);
        painted(&mut m, f, c, &ellipse(c, Vec2::new(rx, ry) * 1.27, s * slant, 24), 0.0078, wax(k.wax));
    }
    b.attach(LIDS, m);
    let [my, mw, mh] = k.mouth;
    b.rig.rest[MOUTH as usize] = v3(0.0, my, 0.0);
    // A line that turns up at the ends, whatever happens.
    let mut m = Builder::new();
    let smile = |t: f32| my + 0.42 * mw * t * t;
    let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 8.0 - 1.0; let p = front(f, t * mw * 1.12, smile(t * 1.12)); p + f.normal(p, 0.004) * 0.002 }).collect();
    m.with(cloth(0x3a1410)).tube(&line, &(0..=16).map(|i| { let t: f32 = i as f32 / 8.0 - 1.0; mw * 0.050 * (1.2 - t * t) }).collect::<Vec<_>>(), 6, 0.6, Vec3::Y, true);
    b.attach(HEAD, m);
    let mut m = Builder::new();
    let gape: Vec<Vec2> = (0..=14).map(|i| { let t = i as f32 / 7.0 - 1.0; Vec2::new(t * mw, my + 0.30 * mh * (1.0 - t * t)) }).chain((1..14).rev().map(|i| { let t = i as f32 / 7.0 - 1.0; Vec2::new(t * mw, my - mh * (1.0 - t.abs().powf(2.4)).max(0.0).sqrt()) })).collect();
    let c = Vec2::new(0.0, my - 0.30 * mh);
    painted(&mut m, f, c, &gape, 0.0036, cloth(0x4a1512));
    // Drops of wax for teeth, not all of them there.
    for (x, w, h, up) in [(-0.62f32, 0.17f32, 0.42f32, true), (-0.22, 0.15, 0.30, true), (0.34, 0.20, 0.50, true), (-0.40, 0.16, 0.36, false), (0.12, 0.17, 0.44, false)] {
        let (t, y) = (x, if up { my + 0.30 * mh * (1.0 - x * x) } else { my - mh * (1.0 - x.abs().powf(2.4)).sqrt() });
        let d = if up { -1.0f32 } else { 1.0 };
        let q = [Vec2::new((t - w) * mw, y), Vec2::new((t + w) * mw, y), Vec2::new((t + 0.5 * w) * mw, y + d * h * mh), Vec2::new((t - 0.4 * w) * mw, y + d * h * mh * 0.9)];
        let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
        painted(&mut m, f, mid, &q, 0.0060, wax(0xfff0cc));
    }
    b.attach(MOUTH, m);
    b.mesh.pen(from, 0.0);
}

/// Wax that has run down the outside: from the rim at `y`, `r` from the middle; the angles are
/// turns with 0 in front, and with each comes how far the drip got and how thick it is.
fn drips(f: &mut Field, bone: u8, y: f32, r: f32, all: &[(f32, f32, f32)]) {
    for &(turn, long, thick) in all {
        let (s, c) = (turn * TAU).sin_cos();
        let d = v3(s, 0.0, -c);
        let (top, end) = (d * (r - thick * 0.35) + Vec3::Y * y, d * (r + thick * 0.10) + Vec3::Y * (y - long));
        f.limb(bone, top, end, thick * 0.82, thick * 0.74, 0.022);
        f.ball(bone, end, v3(thick, thick * 1.35, thick) * 1.06, 0.016);
    }
}

/// An imp with a candle for a head, which steals light.
pub(crate) fn wickling() -> Body {
    let mut b = Body::new(Build { leg: 0.56, torso: 0.56, arm: 1.02, shoulders: 1.08, hips: 1.08, head: 1.0, low: 0.0, bulk: 0.70, scale: 0.46 });
    b.coarse *= 1.15;
    const WAX: u32 = 0xeed8a6;
    let (h, sp, c, n) = (b.j(HIPS).y, b.j(SPINE).y, b.j(CHEST).y, b.j(NECK).y);
    let top = n + 0.300;
    let at = |y: f32| v3(0.0, y, 0.0);
    // A stub: broad below, a little crooked, melted open above.
    let mut stub = Field::default();
    stub.limb(HIPS, at(h - 0.02), at(sp), 0.194, 0.188, 0.03);
    stub.limb(SPINE, at(sp), at(c), 0.188, 0.182, 0.05);
    stub.limb(CHEST, at(c), at(n), 0.182, 0.178, 0.05);
    stub.limb(HEAD, at(n + 0.02), v3(0.010, top - 0.040, 0.004), 0.178, 0.170, 0.05);
    stub.carve_block(v3(0.0, top + 0.25, 0.0), v3(0.5, 0.25, 0.5), Quat::from_rotation_z(0.06), 0.004);
    drips(&mut stub, HEAD, top - 0.030, 0.172, &[(0.115, 0.075, 0.032), (0.205, 0.260, 0.034), (0.290, 0.130, 0.029), (0.385, 0.330, 0.036), (0.480, 0.170, 0.031), (0.590, 0.250, 0.034), (0.690, 0.110, 0.030), (0.790, 0.300, 0.035), (0.890, 0.090, 0.033), (0.985, 0.045, 0.036)]);
    // A nose is what happens to a drip that stops.
    stub.limb(HEAD, v3(0.004, n + 0.126, -0.176), v3(0.0, n + 0.092, -0.200), 0.020, 0.030, 0.02);
    stub.carve(v3(0.0, top + 0.010, 0.0), v3(0.118, 0.052, 0.118), Quat::IDENTITY, 0.020);
    b.occlude(&stub);
    b.wear(&stub, 0.0165, 0.06, &|p, n| {
        // Clear and warm round the flame, sooty right under it.
        let pit = p.y > top - 0.055 && n.y > 0.3 && Vec2::new(p.x, p.z).length() < 0.110;
        if pit { Mat { emissive: 0.55, ..wax(0xffc870) } } else if p.y > top - 0.075 { Mat { emissive: 0.16, ..wax(0xfbe3ac) } } else { wax(WAX) }
    });
    face(&mut b, &stub, &Head { eye: [n + 0.166, 0.074, 0.050, 0.066, 0.14], mouth: [n + 0.036, 0.094, 0.090], white: Mat { emissive: 0.85, ..cloth(0xfff3cc) }, wax: 0xe2c78f });
    // Brows: two drips that ran the wrong way.
    let mut m = Builder::new();
    m.with(wax(0xd9b878));
    for s in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; let p = front(&stub, s * lerp(0.026, 0.120, t), n + lerp(0.234, 0.268, t) - 0.012 * (t * PI).sin()); p + Vec3::NEG_Z * 0.004 }).collect();
        m.tube(&line, &[0.006, 0.014, 0.018, 0.018, 0.016, 0.011, 0.003], 7, 0.8, Vec3::Y, true);
    }
    // The wick.
    m.with(cloth(SOOT)).tube(&[v3(0.0, top - 0.050, 0.0), v3(0.004, top + 0.000, 0.0), v3(0.018, top + 0.036, 0.004)], &[0.013, 0.012, 0.009], 7, 1.0, Vec3::X, true);
    m.with(Mat::glow(0xff5a1e, 2.2));
    m.at(v3(0.018, top + 0.038, 0.004), Quat::IDENTITY);
    m.blob(1, |d| d * 0.0125);
    m.pop();
    b.attach(HEAD, m);

    // The tin it was sold in, for trousers.
    let mut m = Builder::new();
    let tin = |r: f32, g: f32| -> Vec<Vec3> { (0..=96).map(|i| { let a = i as f32 / 96.0 * TAU; let w = r + g * 0.0065 * (a * 24.0).sin(); v3(a.sin() * w, 0.0, a.cos() * w) }).collect() };
    let up = |row: Vec<Vec3>, y: f32| -> Vec<Vec3> { row.into_iter().map(|p| p + Vec3::Y * y).collect() };
    m.with(steel(0xb9bfcc, 0.34));
    grid(&mut m, &[up(tin(0.190, 1.0), h - 0.128), up(tin(0.212, 1.0), h - 0.020), up(tin(0.222, 1.0), h + 0.056)], &|p| v3(p.x, 0.0, p.z));
    m.with(steel(0x6a7080, 0.45));
    grid(&mut m, &[up(tin(0.02, 0.0), h - 0.128), up(tin(0.190, 1.0), h - 0.128)], &|_| Vec3::NEG_Y);
    grid(&mut m, &[up(tin(0.194, 0.0), h + 0.040), up(tin(0.218, 1.0), h + 0.056)], &|p| v3(-p.x, 0.4, -p.z));
    m.with(steel(0xd9deea, 0.28));
    m.tube(&up(tin(0.224, 0.0), h + 0.058), &[0.0085; 97], 6, 1.0, Vec3::Y, false);
    b.attach(HIPS, m);

    limbs(&mut b, 0.0140, [0.0, 0.10]);
    mitts(&mut b, WAX, 1.60, [0.22, 0.22]);
    flame(&mut b, HEAD, v3(0.012, top + 0.020, 0.0), 0.300, 0.074);
    flame(&mut b, CHEST, v3(0.0, c + 0.10, -0.36), 0.360, 0.092);
    b
}

/// The one that shouts at the others and carries the snuffer.
pub(crate) fn snuffer() -> Body {
    let mut b = Body::new(Build { leg: 0.46, torso: 0.92, arm: 1.14, shoulders: 1.08, hips: 1.14, head: 1.0, low: 0.0, bulk: 1.35, scale: 0.80 });
    b.coarse *= 1.15;
    const WAX: u32 = 0xe9dcc2;
    let (h, sp, c, n) = (b.j(HIPS).y, b.j(SPINE).y, b.j(CHEST).y, b.j(NECK).y);
    let top = n + 0.345;
    let at = |y: f32, z: f32| v3(0.0, y, z);
    let mut stub = Field::default();
    stub.limb(HIPS, at(h - 0.02, 0.0), at(sp, 0.0), 0.225, 0.235, 0.04);
    stub.limb(SPINE, at(sp, 0.0), at(c - 0.02, 0.0), 0.235, 0.228, 0.05);
    // Three hundred services a year, and everybody brings cake.
    stub.ball(SPINE, at(sp + 0.080, -0.075), v3(0.285, 0.220, 0.250), 0.08);
    stub.limb(CHEST, at(c, 0.0), at(n - 0.02, 0.0), 0.224, 0.205, 0.05);
    stub.limb(HEAD, at(n + 0.04, 0.0), v3(0.006, top - 0.05, 0.004), 0.200, 0.190, 0.04);
    stub.carve_block(v3(0.0, top + 0.25, 0.0), v3(0.6, 0.25, 0.6), Quat::from_rotation_z(-0.05), 0.004);
    drips(&mut stub, HEAD, top - 0.034, 0.192, &[(0.130, 0.060, 0.036), (0.225, 0.230, 0.040), (0.320, 0.390, 0.043), (0.410, 0.200, 0.038), (0.500, 0.440, 0.046), (0.600, 0.240, 0.040), (0.695, 0.360, 0.043), (0.790, 0.180, 0.038), (0.885, 0.070, 0.037)]);
    // A shirt front of what ran down in better years.
    drips(&mut stub, CHEST, n + 0.010, 0.208, &[(-0.130, 0.110, 0.036), (-0.066, 0.170, 0.040), (0.004, 0.215, 0.044), (0.070, 0.160, 0.040), (0.136, 0.120, 0.036)]);
    // The nose of somebody who has opinions.
    let ny = n + 0.150;
    stub.limb(HEAD, at(ny + 0.040, -0.200), at(ny, -0.238), 0.030, 0.044, 0.025);
    stub.ball(HEAD, at(ny - 0.030, -0.246), v3(0.047, 0.056, 0.046), 0.02);
    stub.carve(v3(0.0, top + 0.012, 0.0), v3(0.135, 0.060, 0.135), Quat::IDENTITY, 0.020);
    b.occlude(&stub);
    b.wear(&stub, 0.0165, 0.07, &|p, nn| {
        let pit = p.y > top - 0.060 && nn.y > 0.3 && Vec2::new(p.x, p.z).length() < 0.125;
        // Nobody has lit him for a long time: it is grey in there.
        if pit { wax(0x8f8478) } else if v3(p.x / 0.052, (p.y - ny + 0.030) / 0.060, 0.0).length() < 1.0 && p.z < -0.225 { wax(0xd99a78) } else { wax(WAX) }
    });
    face(&mut b, &stub, &Head { eye: [ny + 0.068, 0.078, 0.034, 0.040, 0.10], mouth: [n + 0.018, 0.092, 0.105], white: Mat { emissive: 0.50, ..cloth(0xfff3d8) }, wax: 0xd6c6a6 });
    let mut m = Builder::new();
    m.with(wax(0xfff6e2));
    for s in [-1.0f32, 1.0] {
        // Brows like awnings, and a moustache that has been waxed with himself.
        let line: Vec<Vec3> = (0..=7).map(|i| { let t = i as f32 / 7.0; let p = front(&stub, s * lerp(0.022, 0.158, t), ny + lerp(0.112, 0.146, t) + 0.010 * (t * PI).sin()); p + Vec3::NEG_Z * lerp(0.012, 0.018, (t * PI).sin()) }).collect();
        m.tube(&line, &[0.010, 0.022, 0.027, 0.028, 0.026, 0.022, 0.014, 0.004], 8, 0.85, Vec3::Y, true);
        let y0 = n + 0.082;
        let way = [v3(s * 0.008, y0, -0.222), v3(s * 0.066, y0 - 0.010, -0.232), v3(s * 0.124, y0 - 0.004, -0.196), v3(s * 0.176, y0 + 0.030, -0.156), v3(s * 0.196, y0 + 0.074, -0.146)];
        let line: Vec<Vec3> = (0..=14).map(|i| curve(&way, i as f32 / 14.0)).collect();
        let thick: Vec<f32> = (0..=14).map(|i| { let t = i as f32 / 14.0; 0.034 * (1.0 - t).powf(0.75).max(0.06) * smoothstep(-0.25, 0.20, t) }).collect();
        m.tube(&line, &thick, 9, 0.9, Vec3::Y, true);
    }
    // A wick that hangs its head.
    m.with(cloth(SOOT)).tube(&[v3(0.0, top - 0.060, 0.0), v3(0.0, top + 0.010, 0.0), v3(0.016, top + 0.052, 0.0), v3(0.046, top + 0.058, 0.0), v3(0.060, top + 0.030, 0.0)], &[0.016, 0.015, 0.013, 0.012, 0.010], 7, 1.0, Vec3::Z, true);
    m.with(Mat::glow(0xff4a18, 1.6));
    m.at(v3(0.061, top + 0.026, 0.0), Quat::IDENTITY);
    m.blob(1, |d| d * 0.0130);
    m.pop();
    b.attach(HEAD, m);

    // He wears his candlestick: a socket, a dish that goes ahead of him, and the ring one carried
    // him by.
    let mut m = Builder::new();
    m.with(brass());
    m.at(v3(0.0, h, 0.0), Quat::IDENTITY);
    m.spun(&[(0.236, 0.010), (0.262, 0.030), (0.262, 0.074), (0.276, 0.090), (0.262, 0.102)], 40);
    m.spun(&[(0.060, -0.070), (0.250, -0.076), (0.360, -0.058), (0.425, -0.012), (0.442, 0.018), (0.430, 0.026)], 48);
    m.with(brass().tint(0.72));
    m.spun(&[(0.430, 0.026), (0.408, -0.004), (0.340, -0.036), (0.250, -0.040)], 48);
    m.with(brass());
    let ring: Vec<Vec3> = (0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; v3(0.0, 0.050 + a.sin() * 0.092, 0.500 + a.cos() * 0.080) }).collect();
    m.at(Vec3::ZERO, Quat::from_rotation_y(0.85));
    m.tube(&ring, &[0.0170; 29], 8, 1.0, Vec3::X, false);
    m.cube(v3(0.0, 0.138, 0.490), v3(0.034, 0.008, 0.044), 0.006);
    m.pop();
    m.pop();
    b.attach(HIPS, m);

    limbs(&mut b, 0.0165, [0.26, 0.16]);
    mitts(&mut b, WAX, 2.0, [0.62, 0.66]);
    flame(&mut b, HEAD, v3(0.0, top + 0.030, 0.0), 0.330, 0.082);
    flame(&mut b, CHEST, v3(0.0, c + 0.06, -0.46), 0.300, 0.078);
    b
}

/// Where the wick of one of them is, in the world, for a light or smoke: from its joint of the head.
pub fn wick(who: Who, rig: &Rig, head: &Mat4) -> Vec3 {
    let c = &rig.chains[0];
    let up = if who == Who::Snuffer { 0.02 } else { 0.10 };
    head.transform_point3(c.pts[0] + Vec3::Y * up)
}

// ---------------------------------------------------------------- What their hands hold

/// A solid of soft shapes, as a part of something modelled by hand.
pub(super) fn soft(b: &mut Builder, f: &Field, voxel: f32, paint: Paint) {
    let (pts, idx) = polygonize(f, voxel);
    let base = b.mesh.verts.len() as u32;
    for p in pts {
        let n = f.normal(p, voxel * 0.5);
        b.with(paint(p, n));
        b.vert(p, n, Vec2::new(p.x, p.y));
    }
    b.mesh.idx.extend(idx.into_iter().map(|i| i + base));
}

/// The brass bell on a pole with which one puts out candles that are higher up than oneself, or
/// lower down. Its mouth looks the way the knuckles do, so that it comes down over whatever is hit.
pub(crate) fn snuff(b: &mut Builder) {
    b.with(cloth(0x4a2a1e));
    b.cylinder(v3(0.0, -0.62, 0.0), v3(0.0, 0.95, 0.0), 0.0165, 0.0150, 10, true);
    b.with(brass());
    for (y, r) in [(-0.62f32, 0.024f32), (-0.30, 0.021), (0.30, 0.021), (0.905, 0.022)] {
        b.lathe(&[(r * 0.72, y - 0.022), (r, y - 0.012), (r, y + 0.012), (r * 0.72, y + 0.022)], 12, false);
    }
    b.at(v3(0.0, -0.655, 0.0), Quat::IDENTITY);
    b.blob(2, |d| d * 0.030);
    b.pop();
    // The arm bends over like the neck of a swan.
    let arm = [v3(0.0, 0.90, 0.0), v3(-0.012, 1.02, 0.0), v3(0.022, 1.115, 0.0), v3(0.105, 1.130, 0.0), v3(0.150, 1.075, 0.0)];
    let line: Vec<Vec3> = (0..=16).map(|i| curve(&arm, i as f32 / 16.0)).collect();
    b.tube(&line, &(0..=16).map(|i| lerp(0.0165, 0.0110, i as f32 / 16.0)).collect::<Vec<_>>(), 9, 1.0, Vec3::Z, true);
    // The bell hangs with its mouth towards +x and a little down the pole.
    b.at(v3(0.150, 1.060, 0.0), Quat::from_rotation_z(-PI * 0.5 - 0.42));
    let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v3(a.sin() * 0.022, 0.008 + a.cos() * 0.022, 0.0) }).collect();
    b.tube(&ring, &[0.0055; 17], 6, 1.0, Vec3::Z, false);
    b.spun(&[(0.004, -0.016), (0.026, -0.024), (0.046, -0.060), (0.086, -0.130), (0.128, -0.200), (0.158, -0.240), (0.166, -0.256)], 30);
    b.with(brass().tint(1.15));
    b.lathe(&[(0.160, -0.268), (0.174, -0.262), (0.176, -0.250), (0.164, -0.244)], 30, false);
    b.lathe(&[(0.062, -0.090), (0.071, -0.096), (0.074, -0.106), (0.068, -0.110)], 26, false);
    // Inside it is black from everybody it has ever put out, and one is still glowing.
    let dark = |r: f32, y: f32| (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; v3(a.cos() * r, y, a.sin() * r) }).collect::<Vec<_>>();
    b.with(cloth(0x140f10));
    grid(b, &[dark(0.158, -0.262), dark(0.122, -0.204), dark(0.078, -0.130), dark(0.034, -0.066), dark(0.002, -0.050)], &|p| v3(-p.x, -0.6, -p.z));
    b.with(Mat::glow(0xff5a1e, 1.2));
    let ember: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * 4.2; v3(a.cos() * 0.098, -0.170, a.sin() * 0.098) }).collect();
    b.tube(&ember, &(0..=20).map(|i| 0.0052 * (i as f32 / 20.0 * PI).sin().max(0.02)).collect::<Vec<_>>(), 5, 0.6, Vec3::Y, false);
    b.pop();
}

/// Rotates +Y onto a direction, keeping +X as well as it can.
pub(super) fn along(d: Vec3) -> Quat {
    let y = d.normalize();
    let z = Vec3::X.cross(y).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
}
