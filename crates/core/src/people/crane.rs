//! Addie: one page of a very old contract, folded into a crane 26 centimetres across.
//!
//! She is made of stiff pieces that hinge where paper would. A [`Stance`] says how, [`draw`] puts her
//! into the world with one call. Her great shapes are things of their own, and each of them leaves a
//! crease on her that can be seen from then on ([`Wear::scars`]). On Friday she comes undone:
//! [`Shape::Undone`] goes from the crane (0) to a flat sheet (1), and backwards in five folds.

use crate::beast::Kind;
use crate::body::v3;
use crate::cast::Gear;
use crate::doll::{Look, Stage};
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::{ink_line, scribble};
use crate::scene::{joint, DrawList};
use glam::{Mat4, Quat, Vec2, Vec3};

/// Everything she can be made of.
pub const GEARS: &[Gear] = &[
    Gear::CraneBody, Gear::CraneWing, Gear::CraneNeck, Gear::CraneTail, Gear::CraneWingLeft, Gear::CrookedWing, Gear::Quarter0, Gear::Quarter1, Gear::Quarter2, Gear::Quarter3, Gear::Scar0, Gear::Scar1, Gear::Scar2, Gear::Scar3,
    Gear::StampMark, Gear::Kite, Gear::PaperShield, Gear::PaperLantern, Gear::SmallCrane,
];

/// Half of the side of the sheet she is, in metres.
pub const HALF: f32 = 0.150;
/// Where wings, neck and tail are hinged to the body.
const WING: Vec3 = Vec3::new(0.0165, 0.0060, 0.0);
const NECK: Vec3 = Vec3::new(0.0, 0.0030, -0.0330);
const TAIL: Vec3 = Vec3::new(0.0, 0.0030, 0.0330);

// ---------------------------------------------------------------- How she holds herself

/// Where her joints are, in radians; all of it can be blended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// How far the left and the right wing are raised: 0 is level, a quarter turn straight up.
    pub wing: [f32; 2],
    /// How far both are swept back.
    pub sweep: f32,
    /// How far the neck is raised, and turned to the left.
    pub neck: f32,
    pub turn: f32,
    pub tail: f32,
    /// The whole of her: nose up, left wing down.
    pub pitch: f32,
    pub roll: f32,
    /// How high the middle of the body is over the place she is drawn at.
    pub up: f32,
}

impl Stance {
    /// Beating her wings; `phase` in turns, 0 at the top of the stroke.
    pub fn fly(phase: f32) -> Stance {
        let (s, c) = (phase * TAU).sin_cos();
        // Down hard, up soft, and the body answers.
        let w = 0.24 + 0.78 * c - 0.10 * (2.0 * phase * TAU).cos();
        Stance { wing: [w, w], sweep: 0.12 * s, neck: 0.72 - 0.10 * c, turn: 0.0, tail: 0.30 + 0.14 * s, pitch: 0.10 + 0.05 * s, roll: 0.0, up: -0.016 * c }
    }
    pub fn glide() -> Stance {
        Stance { wing: [0.16, 0.16], sweep: 0.20, neck: 0.44, turn: 0.0, tail: 0.20, pitch: 0.04, roll: 0.0, up: 0.0 }
    }
    /// On a hand, a rail, a shoulder: she stands on her keel at the place she is drawn at.
    pub fn sit() -> Stance {
        Stance { wing: [0.42, 0.42], sweep: 0.30, neck: 1.08, turn: 0.0, tail: 0.66, pitch: 0.0, roll: 0.0, up: 0.0225 }
    }
    /// Offended. It takes very little.
    pub fn bristle() -> Stance {
        Stance { wing: [1.12, 1.12], sweep: -0.14, neck: 1.34, turn: 0.0, tail: 1.12, pitch: 0.10, roll: 0.0, up: 0.0225 }
    }
    pub fn bow() -> Stance {
        Stance { wing: [-0.10, -0.10], sweep: 0.62, neck: 0.10, turn: 0.0, tail: 0.86, pitch: -0.42, roll: 0.0, up: 0.0240 }
    }
    /// All of her in one plane, as far as she goes without coming undone.
    fn level() -> Stance {
        Stance { wing: [0.0, 0.0], sweep: 0.0, neck: 0.0, turn: 0.0, tail: 0.0, pitch: 0.0, roll: 0.0, up: 0.0 }
    }
    pub fn lerp(self, o: Stance, k: f32) -> Stance {
        let l = |a: f32, b: f32| lerp(a, b, k);
        Stance {
            wing: [l(self.wing[0], o.wing[0]), l(self.wing[1], o.wing[1])],
            sweep: l(self.sweep, o.sweep),
            neck: l(self.neck, o.neck),
            turn: l(self.turn, o.turn),
            tail: l(self.tail, o.tail),
            pitch: l(self.pitch, o.pitch),
            roll: l(self.roll, o.roll),
            up: l(self.up, o.up),
        }
    }
}

/// What she is right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Crane(Stance),
    /// On the way from the crane (0) to the sheet (1). Every fifth is one fold.
    Undone(f32),
    /// Monday. Drawn at the bar somebody hangs from.
    Kite,
    /// Tuesday. Drawn at its middle, the front towards -Z.
    Shield,
    /// Wednesday. Drawn at the loop it hangs by.
    Lantern,
}

impl Shape {
    /// By a name and a number: `fly 0.2`, `sit`, `undone 0.5`.
    pub fn named(s: &str) -> Option<Shape> {
        let (name, k) = s.split_once(' ').unwrap_or((s, "0"));
        let k = k.trim().parse().ok()?;
        Some(match name {
            "fly" => Shape::Crane(Stance::fly(k)),
            "glide" => Shape::Crane(Stance::glide()),
            "sit" => Shape::Crane(Stance::sit()),
            "bristle" => Shape::Crane(Stance::bristle()),
            "bow" => Shape::Crane(Stance::bow()),
            "undone" => Shape::Undone(k),
            "kite" => Shape::Kite,
            "shield" => Shape::Shield,
            "lantern" => Shape::Lantern,
            _ => return None,
        })
    }
}

/// What the week has done to her.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wear {
    /// How many of the great shapes lie behind her, 0 to 4: kite, shield, lantern, a hundred cranes.
    pub scars: u8,
    /// Since Friday afternoon: stamped.
    pub stamped: bool,
    /// Since Friday night: folded again, by you, with a crooked left wing.
    pub crooked: bool,
}

// ---------------------------------------------------------------- Putting her together

/// The pieces of the crane in a stance, each with its place.
fn pieces(s: &Stance, w: &Wear, out: &mut Vec<(Gear, Mat4)>) {
    let body = Mat4::from_rotation_translation(Quat::from_rotation_z(s.roll) * Quat::from_rotation_x(s.pitch), Vec3::Y * s.up);
    let right = body * Mat4::from_rotation_translation(Quat::from_rotation_z(s.wing[1]) * Quat::from_rotation_y(-s.sweep), WING);
    let left = body * Mat4::from_rotation_translation(Quat::from_rotation_z(-s.wing[0]) * Quat::from_rotation_y(s.sweep), WING * v3(-1.0, 1.0, 1.0));
    let neck = body * Mat4::from_rotation_translation(Quat::from_rotation_y(s.turn) * Quat::from_rotation_x(s.neck), NECK);
    let tail = body * Mat4::from_rotation_translation(Quat::from_rotation_x(-s.tail), TAIL);
    out.extend([(Gear::CraneBody, body), (Gear::CraneWing, right), (if w.crooked { Gear::CrookedWing } else { Gear::CraneWingLeft }, left), (Gear::CraneNeck, neck), (Gear::CraneTail, tail)]);
    for (i, (g, m)) in [(Gear::Scar0, right), (Gear::Scar1, left), (Gear::Scar2, tail), (Gear::Scar3, body)].into_iter().enumerate() {
        // The wing that was folded wrong has lost the crease that was on the old one.
        if i < w.scars as usize && !(i == 1 && w.crooked) {
            out.push((g, m));
        }
    }
    if w.stamped {
        out.push((Gear::StampMark, right));
    }
}

/// A quarter of the sheet after so much of both folds: the first along one diagonal, the second along
/// the other. The sheet lies in the XY plane, its good side towards +Z.
fn quarter(i: usize, first: f32, second: f32) -> Mat4 {
    let (a, b) = (v3(1.0, 1.0, 0.0).normalize(), v3(-1.0, 1.0, 0.0).normalize());
    // Top and left lie on one side of the diagonal that rises to the right; top and right on the
    // upper side of the other one.
    let one = matches!(i, 0 | 3);
    let mut m = Mat4::IDENTITY;
    // Both towards the good side, so that the writing is inside. Paper is never quite flat.
    if one {
        m = Mat4::from_quat(Quat::from_axis_angle(a, first * PI * 0.985)) * m;
    }
    // Once folded, what was on the left lies on the bottom, and the top on the right.
    if matches!(i, 0 | 1) {
        m = Mat4::from_quat(Quat::from_axis_angle(b, -second * PI * 0.975)) * m;
    }
    m
}

/// How she comes undone: wings up, neck and tail down, a kite of paper, a triangle, and open.
fn undone(t: f32, w: &Wear, out: &mut Vec<(Gear, Mat4)>) {
    // Paper does nothing for a while and then everything at once.
    let snap = |a: f32, b: f32| { let x = saturate((t - a) / (b - a)); x * x * x * (x * (x * 6.0 - 15.0) + 10.0) };
    if t < 0.42 {
        let up = Stance { wing: [1.52, 1.52], neck: -1.30, tail: -1.30, ..Stance::level() };
        let flat = Stance { neck: 0.0, tail: 0.0, ..up };
        let s = Stance::sit().lerp(flat, snap(0.0, 0.20)).lerp(up, snap(0.20, 0.40));
        // It turns towards whoever is to read it.
        let turn = Mat4::from_quat(Quat::from_rotation_y(snap(0.10, 0.40) * PI * 0.5));
        let from = out.len();
        pieces(&s, w, out);
        for p in &mut out[from..] {
            p.1 = turn * p.1;
        }
        return;
    }
    let (first, second) = (1.0 - snap(0.72, 0.96), 1.0 - snap(0.50, 0.74));
    // The triangle opens out of the narrow shape she was a moment ago, and rises as it does. What
    // she had to say she says to whoever she was looking at.
    let open = snap(0.40, 0.52);
    let at = Mat4::from_scale_rotation_translation(v3(lerp(0.30, 1.0, open), lerp(1.25, 1.0, open), 1.0), Quat::from_rotation_y(PI), Vec3::Y * lerp(HALF * 0.80, HALF, snap(0.50, 0.96)));
    for (i, g) in [Gear::Quarter0, Gear::Quarter1, Gear::Quarter2, Gear::Quarter3].into_iter().enumerate() {
        out.push((g, at * quarter(i, first, second)));
    }
}

/// The pieces she is made of in a shape, and where each of them is.
pub fn parts(shape: Shape, w: &Wear) -> Vec<(Gear, Mat4)> {
    let mut out = vec![];
    match shape {
        Shape::Crane(s) => pieces(&s, w, &mut out),
        Shape::Undone(t) => undone(saturate(t), w, &mut out),
        Shape::Kite => out.push((Gear::Kite, Mat4::IDENTITY)),
        Shape::Shield => out.push((Gear::PaperShield, Mat4::IDENTITY)),
        Shape::Lantern => out.push((Gear::PaperLantern, Mat4::IDENTITY)),
    }
    out
}

/// Draws her at `at`, looking along its -Z. `key` stays the same from frame to frame; she takes the
/// sixteen numbers from there on.
pub fn draw(stage: &Stage, at: &Mat4, shape: Shape, w: &Wear, look: &Look, key: u32, list: &mut DrawList) {
    let center = at.transform_point3(Vec3::ZERO);
    let size = at.x_axis.length();
    for (i, (g, m)) in parts(shape, w).into_iter().enumerate() {
        let start = list.joints.len() as u32;
        list.joints.push(joint(&(*at * m)));
        list.actors.push(look.actor(key + i as u32, stage.mesh(Kind::Gear(g)), (start, 1), center, if g == Gear::Kite { 2.2 } else { 0.6 } * size));
    }
}

/// Where the kite belongs when both hands of somebody hold its bar.
pub fn overhead(left: Vec3, right: Vec3, yaw: f32, bank: f32) -> Mat4 {
    Mat4::from_rotation_translation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(bank), (left + right) * 0.5)
}

/// A hundred of her: one small crane, whose wings beat because it is pressed flat and let go again.
/// `phase` in turns.
pub fn small(at: Vec3, yaw: f32, bank: f32, phase: f32, size: f32) -> Mat4 {
    let beat = 0.42 + 0.58 * (phase * TAU).cos();
    Mat4::from_scale_rotation_translation(v3(1.0, beat + 0.12 * beat.signum(), 1.0) * size, Quat::from_rotation_y(yaw) * Quat::from_rotation_z(bank), at)
}

// ---------------------------------------------------------------- Paper

fn paper() -> Mat {
    Mat::hex(0xf3e6c4, layer::NONE, 0.92)
}
fn inside() -> Mat {
    Mat::hex(0xe6d4a8, layer::NONE, 0.92)
}
fn crease() -> Mat {
    Mat::hex(0xbfa878, layer::NONE, 0.92)
}
fn ink() -> Mat {
    Mat::hex(0x43322a, layer::NONE, 0.92)
}
/// Ink on something as small as she is: half as dark, or from across a street she would look fly-blown.
fn faint() -> Mat {
    Mat::hex(0x8a7558, layer::NONE, 0.92)
}
fn red() -> Mat {
    Mat { emissive: 0.12, ..Mat::hex(0xe8402a, layer::NONE, 0.9) }
}

/// A flat piece of paper as thick as `t`, its corners counter-clockwise as seen from the good side.
fn leaf(b: &mut Builder, p: &[Vec3], t: f32, front: Mat, back: Mat) {
    let n = (1..p.len() - 1).map(|i| (p[i] - p[0]).cross(p[i + 1] - p[0])).sum::<Vec3>().normalize_or(Vec3::Y);
    let (up, down): (Vec<Vec3>, Vec<Vec3>) = (p.iter().map(|q| *q + n * t * 0.5).collect(), p.iter().rev().map(|q| *q - n * t * 0.5).collect());
    b.with(front).facet(&up, n);
    b.with(back).facet(&down, -n);
    b.with(front.tint(0.86));
    for i in 0..p.len() {
        let (a, c) = (p[i], p[(i + 1) % p.len()]);
        b.quad(a - n * t * 0.5, c - n * t * 0.5, c + n * t * 0.5, a + n * t * 0.5);
    }
}

/// A line that has been folded and unfolded again.
fn fold_line(b: &mut Builder, a: Vec3, c: Vec3, n: Vec3, r: f32) {
    let line: Vec<(Vec3, Vec3)> = (0..=4).map(|i| (a.lerp(c, i as f32 / 4.0) + n * 0.0002, n)).collect();
    b.with(crease());
    ink_line(b, &line, r);
}

// ---------------------------------------------------------------- The crane

/// The outline of a wing, `x` metres out from the shoulder: where its leading edge lies and where its
/// trailing one. Half a square's diagonal makes a broad triangle, as everybody finds out who folds one.
fn outline(x: f32) -> (f32, f32) {
    let k = x / SPAN;
    (lerp(-0.049, -0.003, k) - 0.0035 * (k * PI).sin(), lerp(0.049, -0.002, k) - 0.0030 * (k * PI).sin())
}
/// How long a wing is.
const SPAN: f32 = 0.1140;
/// Where the ridge of a wing runs, and how high it stands.
fn ridge(x: f32) -> (f32, f32) {
    let k = x / SPAN;
    (lerp(-0.004, -0.0025, k), lerp(0.0065, 0.0110, smoothstep(0.0, 0.45, k)) * (1.0 - smoothstep(0.45, 1.0, k)) + 0.0010)
}
/// How high the paper lies there.
fn height(x: f32, z: f32) -> f32 {
    let ((f, r), (m, h)) = (outline(x), ridge(x));
    let k = if z < m { (z - f) / (m - f).max(1e-4) } else { (r - z) / (r - m).max(1e-4) };
    lerp(0.0030 * smoothstep(0.0, 0.03, x) * (1.0 - x / SPAN), h, saturate(k))
}

/// A wing, spread to the right: a broad triangle with a ridge from the shoulder to the tip, and under its
/// back edge the second layer, which never quite lies on the first. The left one is the same, mirrored.
fn wing(b: &mut Builder, side: f32, crooked: bool) {
    let t = 0.0011;
    let at = |x: f32, y: f32, z: f32| v3(x * side, y, z);
    // Seen from above, x to the right and z towards us: counter-clockwise is lead, root, trail, tip.
    let mut flat = |c: &[Vec3], front: Mat, back: Mat| {
        let c: Vec<Vec3> = c.iter().map(|p| at(p.x, p.y, p.z)).collect();
        leaf(b, &if side > 0.0 { c } else { c.into_iter().rev().collect::<Vec<_>>() }, t, front, back);
    };
    let lead = |x: f32| v3(x, height(x, outline(x).0), outline(x).0);
    let trail = |x: f32| v3(x, height(x, outline(x).1), outline(x).1);
    let top = |x: f32| v3(x, ridge(x).1, ridge(x).0);
    let low = Vec3::Y * -0.0024;
    if crooked {
        // Folded again by somebody in a hurry: the ridge has missed the corner by a finger, the back
        // edge hangs, and the tip has been turned over to hide it.
        let (l1, r1, t1) = (v3(0.044, 0.0075, -0.0400), v3(0.050, 0.0045, -0.0120), v3(0.042, -0.0050, 0.0265));
        let (l2, r2, t2) = (v3(0.079, 0.0130, -0.0350), v3(0.087, 0.0070, -0.0175), v3(0.076, 0.0000, 0.0030));
        let r0 = v3(0.0, 0.0065, 0.006);
        flat(&[lead(0.0), r0, r1, l1], paper(), inside());
        flat(&[r0, trail(0.0), t1, r1], paper().tint(0.93), inside());
        flat(&[l1, r1, r2, l2], paper(), inside());
        flat(&[r1, t1, t2, r2], paper().tint(0.93), inside());
        // The corner that is left over, turned back.
        let up = Vec3::Y * 0.0028;
        flat(&[l2 + up, v3(0.058, 0.0125, -0.0290), v3(0.063, 0.0080, -0.0030), t2 + up], inside(), paper());
        flat(&[v3(0.004, 0.0, 0.0) + low, v3(0.0, 0.0, 0.054) + low, v3(0.050, -0.0050, 0.0320) + low, v3(0.050, 0.0, 0.0) + low], inside(), inside().tint(0.92));
    } else {
        flat(&[lead(0.0), top(0.0), top(0.050), lead(0.050)], paper(), inside());
        flat(&[top(0.0), trail(0.0), trail(0.050), top(0.050)], paper().tint(0.93), inside());
        flat(&[lead(0.050), top(0.050), top(SPAN)], paper(), inside());
        flat(&[top(0.050), trail(0.050), top(SPAN)], paper().tint(0.93), inside());
        flat(&[v3(0.004, 0.0, 0.0) + low, v3(0.0, 0.0, 0.055) + low, v3(0.058, 0.0, 0.0310) + low, v3(0.095, 0.0, 0.0090) + low], inside(), inside().tint(0.92));
    }
    // The lines on her run the way they ran on the page, slantwise.
    let on = |x: f32, z: f32| {
        let end = if crooked { 0.056 } else { 0.098 };
        let (f, r) = outline(x);
        if !(0.007..end).contains(&x) || z < f + 0.006 || z > r - 0.006 {
            return None;
        }
        let y = if crooked { lerp(0.0064, 0.0052, x / 0.050) + if z < 0.0 { -0.05 * (z + 0.010).min(0.0) } else { -0.20 * z } } else { height(x, z) };
        Some(at(x, y + 0.0016, z))
    };
    b.with(faint());
    let (s, c) = 0.62f32.sin_cos();
    scribble(b, 0.170, 0.110, 8, 0.00075, if side > 0.0 { 5 } else { 11 }, &|x, y| {
        // Out of the page onto the wing.
        let (q, r) = (x * c - y * s + 0.050, -(x * s + y * c));
        on(q, r).map(|p| (p, Vec3::Y))
    });
}

fn body(b: &mut Builder) {
    let (f, k, t, d) = (v3(0.0, 0.004, -0.042), v3(0.0, 0.004, 0.042), v3(0.0, 0.0290, 0.001), v3(0.0, -0.0225, 0.0));
    for x in [-1.0f32, 1.0] {
        let r = v3(x * 0.0200, 0.0050, 0.0);
        let mut three = |p: [Vec3; 3], m: Mat| {
            let p = if x > 0.0 { p } else { [p[0], p[2], p[1]] };
            b.with(m).tri3(p[0], p[1], p[2]);
        };
        three([t, r, f], paper());
        three([t, k, r], paper().tint(0.94));
        three([d, f, r], inside());
        three([d, r, k], inside().tint(0.92));
    }
    // The slit along the keel, where the two halves of the paper meet.
    b.with(ink().tint(0.7));
    b.beam(f.lerp(d, 0.30), d, 0.0012, 0.0016, Vec3::X, 0.0);
    b.beam(k.lerp(d, 0.30), d, 0.0012, 0.0016, Vec3::X, 0.0);
    b.with(faint());
    for x in [-1.0f32, 1.0] {
        let n = v3(x * 0.711, 0.607, -0.353);
        let on = |u: f32, v: f32| { let r = v3(x * 0.0200, 0.0050, 0.0); r.lerp(t, v).lerp(f, u) + n * 0.0006 };
        for (v, a, c) in [(0.72f32, 0.08f32, 0.42f32), (0.50, 0.06, 0.56), (0.28, 0.10, 0.62)] {
            let line: Vec<(Vec3, Vec3)> = (0..=9).map(|i| (on(lerp(a, c, i as f32 / 9.0), v + if i % 2 == 1 { 0.09 } else { 0.0 }), n)).collect();
            ink_line(b, &line, 0.00070);
        }
    }
}

/// Neck and head, stretched out along -Z: raised, the head looks ahead. The second layer of the head has
/// been folded up on one side, and stands there like an ear that has heard something.
fn neck(b: &mut Builder) {
    // A spike of paper folded lengthwise: the fold is in front, and behind it is open.
    let at = |z: f32| (lerp(-0.0125, -0.0022, z), lerp(0.0105, 0.0052, z), lerp(0.0058, 0.0024, z));
    let len = 0.082;
    for x in [-1.0f32, 1.0] {
        let q = |z: f32, top: bool| { let (lo, hi, w) = at(z); if top { v3(x * w, hi, -z * len) } else { v3(0.0, lo, -z * len) } };
        let c = [q(0.0, true), q(1.0, true), q(1.0, false), q(0.0, false)];
        let c: Vec<Vec3> = if x > 0.0 { vec![c[0], c[3], c[2], c[1]] } else { c.to_vec() };
        leaf(b, &c, 0.0010, paper().tint(if x > 0.0 { 1.0 } else { 0.97 }), inside().tint(0.75));
        // The head, turned down between the layers of the neck.
        let (w, z) = (0.0030, -len);
        let h = [v3(x * w, 0.0058, z + 0.0060), v3(x * w, -0.0040, z + 0.0030), v3(0.0, -0.0350, z - 0.0085), v3(x * w * 0.8, 0.0030, z - 0.0130)];
        let h: Vec<Vec3> = if x > 0.0 { h.to_vec() } else { h.iter().rev().copied().collect() };
        leaf(b, &h, 0.0010, paper(), inside().tint(0.75));
        // The dot of an i. It happens to be where an eye would be.
        b.with(ink().tint(0.6));
        b.at(v3(x * (w + 0.0004), -0.0040, z - 0.0040), Quat::from_rotation_z(-x * PI * 0.5) * Quat::from_rotation_y(0.4));
        b.lathe(&[(0.0, 0.0010), (0.0013, 0.0008), (0.0020, 0.0)], 10, false);
        b.pop();
        b.with(faint());
        let line: Vec<(Vec3, Vec3)> = (0..=26).map(|i| { let t = lerp(0.10, 0.86, i as f32 / 26.0); let (lo, hi, w) = at(t); let v = 0.62 + if i % 2 == 1 { 0.16 } else { 0.0 }; (v3(x * (w * v + 0.0008), lerp(lo, hi, v), -t * len), v3(x, 0.0, 0.0)) }).collect();
        ink_line(b, &line, 0.00062);
    }
    // The ear: only one.
    leaf(b, &[v3(0.0034, 0.0052, -0.0790), v3(0.0042, -0.0008, -0.0900), v3(0.0110, 0.0190, -0.1065), v3(0.0046, 0.0120, -0.0868)], 0.0011, inside(), paper());
}

/// The tail, along +Z.
fn tail(b: &mut Builder) {
    let len = 0.096;
    for x in [-1.0f32, 1.0] {
        let c = [v3(x * 0.0058, 0.0105, 0.0), v3(0.0, -0.0125, 0.0), v3(0.0, -0.0010, len), v3(x * 0.0008, 0.0010, len * 0.985)];
        let c: Vec<Vec3> = if x > 0.0 { vec![c[0], c[3], c[2], c[1]] } else { c.to_vec() };
        leaf(b, &c, 0.0010, paper().tint(if x > 0.0 { 1.0 } else { 0.97 }), inside().tint(0.75));
        b.with(faint());
        let line: Vec<(Vec3, Vec3)> = (0..=22).map(|i| { let t = lerp(0.08, 0.66, i as f32 / 22.0); let v = 0.60 + if i % 2 == 1 { 0.20 } else { 0.0 }; (v3(x * (lerp(0.0058, 0.0008, t) * v + 0.0008), lerp(lerp(-0.0125, -0.0010, t), lerp(0.0105, 0.0010, t), v), t * len), v3(x, 0.0, 0.0)) }).collect();
        ink_line(b, &line, 0.00062);
    }
}

/// What the great shapes have left on her, each on the piece it can be seen on best.
fn scar(b: &mut Builder, i: usize) {
    let up = Vec3::Y;
    let r = 0.00105;
    match i {
        // Monday: the kite. Two lines right across the right wing.
        0 => {
            for x in [0.040f32, 0.048] {
                let ((f, k), (m, _)) = (outline(x), ridge(x));
                let on = |z: f32| v3(x, height(x, z) + 0.0013, z);
                fold_line(b, on(f + 0.001), on(m), up, r);
                fold_line(b, on(m), on(k - 0.001), up, r);
            }
        }
        // Tuesday: the shield. A fan on the left wing.
        1 => {
            for a in [-0.52f32, -0.17, 0.17, 0.52] {
                let on = |d: f32| { let (x, z) = (d * a.cos(), d * a.sin() - 0.004); v3(-x, height(x, z) + 0.0013, z) };
                for (p, q) in [(0.010f32, 0.036f32), (0.036, 0.062)] {
                    fold_line(b, on(p), on(q), up, r);
                }
            }
        }
        // Wednesday: the lantern. Pleats in the tail.
        2 => {
            for x in [-1.0f32, 1.0] {
                for t in [0.16f32, 0.27, 0.38] {
                    let q = |v: f32| v3(x * (lerp(0.0058, 0.0008, t) * v + 0.0009), lerp(lerp(-0.0125, -0.0010, t), lerp(0.0105, 0.0010, t), v), t * 0.096 + 0.004 * v);
                    fold_line(b, q(0.06), q(0.96), v3(x, 0.0, 0.0), r);
                }
            }
        }
        // Thursday: a hundred cranes. A net of very small folds on her back.
        _ => {
            for x in [-1.0f32, 1.0] {
                let (t, f, k, s) = (v3(0.0, 0.0290, 0.001), v3(0.0, 0.004, -0.042), v3(0.0, 0.004, 0.042), v3(x * 0.0200, 0.0050, 0.0));
                for (e, n) in [(f, v3(x * 0.711, 0.607, -0.353)), (k, v3(x * 0.724, 0.588, 0.359))] {
                    for u in [0.25f32, 0.50, 0.75] {
                        fold_line(b, t.lerp(e, u) + n * 0.0007, s.lerp(e, u) + n * 0.0007, n, r * 0.8);
                        fold_line(b, t.lerp(s, u) + n * 0.0007, t.lerp(e, u) + n * 0.0007, n, r * 0.8);
                    }
                }
            }
        }
    }
}

/// As much of the stamp as fits on a wing.
fn stamp_mark(b: &mut Builder) {
    b.with(red());
    b.at(v3(0.043, 0.0094, -0.0100), Quat::from_rotation_y(0.12) * Quat::from_rotation_x(-PI * 0.5 + 0.12));
    b.tubes("ADMI", 0.0150, false, 0.0010, true);
    for (a, c) in [(v3(-0.024, 0.0105, 0.0), v3(0.028, 0.0105, 0.0)), (v3(-0.024, -0.0105, 0.0), v3(0.028, -0.0105, 0.0)), (v3(-0.024, -0.0105, 0.0), v3(-0.024, 0.0105, 0.0))] {
        b.beam(a, c, 0.0012, 0.0005, Vec3::Z, 0.0);
    }
    b.pop();
}

// ---------------------------------------------------------------- The page

/// How the upper edge is torn, in metres: up to a finger less than there was.
fn torn(x: f32) -> f32 {
    let u = (x + HALF) / (2.0 * HALF) * 15.0;
    let i = u.floor();
    let h = |k: f32| 0.0025 + 0.0125 * hash01(k as i32, 3, 41);
    lerp(h(i), h(i + 1.0), u - i)
}

/// The sheet, or one of its four quarters (top, right, bottom, left), flat in the XY plane with its middle
/// at the origin and its good side towards +Z.
fn page(b: &mut Builder, only: Option<usize>) {
    let t = 0.0011;
    let h = HALF;
    let top: Vec<Vec3> = (0..=30).map(|i| { let x = lerp(h, -h, i as f32 / 30.0); v3(x, h - torn(x), 0.0) }).collect();
    let corner = [v3(h, h - torn(h), 0.0), v3(h, -h, 0.0), v3(-h, -h, 0.0), v3(-h, h - torn(-h), 0.0)];
    let shape = |i: usize| -> Vec<Vec3> {
        match i {
            0 => std::iter::once(Vec3::ZERO).chain(top.iter().copied()).collect(),
            1 => vec![Vec3::ZERO, corner[1], corner[0]],
            2 => vec![Vec3::ZERO, corner[2], corner[1]],
            _ => vec![Vec3::ZERO, corner[3], corner[2]],
        }
    };
    let here = |i: usize| only.is_none_or(|k| k == i);
    for i in (0..4).filter(|i| here(*i)) {
        leaf(b, &shape(i), t, paper(), inside());
    }
    // Which quarter a place belongs to.
    let which = |x: f32, y: f32| if y.abs() > x.abs() { if y > 0.0 { 0 } else { 2 } } else if x > 0.0 { 1 } else { 3 };
    let on = |x: f32, y: f32| (x.abs() < h - 0.012 && y > -h + 0.010 && y < h - 0.018 && here(which(x, y))).then_some((v3(x, y, t * 0.5 + 0.0003), Vec3::Z));
    // Where it has been folded: into a crane, and into everything else it has been.
    let mut lines: Vec<(Vec2, Vec2, f32)> = vec![];
    let v = Vec2::new;
    for s in [-1.0f32, 1.0] {
        lines.extend([(v(0.0, 0.0), v(s * h, h * 0.94), 1.2), (v(0.0, 0.0), v(s * h, -h), 1.2)]);
        // The bird base: lines from every corner that halve its angle.
        let k = h * (1.0 - std::f32::consts::FRAC_1_SQRT_2 * 0.5858);
        for (c, q) in [(v(s * h, -h), v(0.0, -k * 0.58)), (v(s * h, -h), v(s * k * 0.58, 0.0)), (v(s * h, h * 0.94), v(0.0, k * 0.58)), (v(s * h, h * 0.94), v(s * k * 0.58, 0.0))] {
            lines.push((c, q, 0.8));
        }
        // The kite, and the pleats of the lantern.
        lines.extend([(v(s * h, 0.036), v(0.0, -h), 0.7), (v(s * 0.030, h * 0.93), v(s * 0.030, -h), 0.5), (v(s * 0.060, h * 0.93), v(s * 0.060, -h), 0.5)]);
    }
    lines.extend([(v(-h, 0.0), v(h, 0.0), 1.0), (v(0.0, -h), v(0.0, h * 0.94), 1.0)]);
    for a in [0.35f32, 0.75, 1.15] {
        lines.extend([(v(0.0, 0.0), v(h * a.cos() / a.cos().max(a.sin()), h * 0.94 * a.sin() / a.cos().max(a.sin())), 0.5), (v(0.0, 0.0), v(-h * a.cos() / a.cos().max(a.sin()), h * 0.94 * a.sin() / a.cos().max(a.sin())), 0.5)]);
    }
    b.with(crease().tint(1.22));
    for (p, q, w) in lines {
        // Cut where it leaves the piece that is drawn.
        let mut run: Vec<(Vec3, Vec3)> = vec![];
        for i in 0..=24 {
            let c = p.lerp(q, i as f32 / 24.0);
            let inner = c * 0.999;
            let inside = here(which(inner.x, inner.y)) && c.y < h - torn(c.x.clamp(-h, h)) - 0.001;
            if inside {
                run.push((v3(c.x, c.y, t * 0.5 + 0.0002), Vec3::Z));
            }
            if (!inside || i == 24) && run.len() > 1 {
                ink_line(b, &run, 0.00050 * w);
            }
            if !inside {
                run.clear();
            }
        }
    }
    // Nine lines in a hand that took its time. What they say is nobody's business before Friday.
    b.with(ink());
    scribble(b, 0.236, 0.200, 9, 0.00085, 23, &|x, y| on(x, y + 0.018));
    if here(2) {
        // Admitted, on a Friday, at two minutes to six.
        b.with(red());
        b.at(v3(0.016, -0.1130, t * 0.5 + 0.0009), Quat::from_rotation_z(0.10));
        b.tubes("ADMITTED", 0.0205, false, 0.0016, true);
        for (y, r) in [(0.0170f32, 0.0014f32), (-0.0170, 0.0014)] {
            b.beam(v3(-0.066, y, 0.0), v3(0.066, y, 0.0), r * 2.0, 0.0006, Vec3::Z, 0.0);
        }
        for x in [-0.066f32, 0.066] {
            b.beam(v3(x, -0.0184, 0.0), v3(x, 0.0184, 0.0), 0.0028, 0.0006, Vec3::Z, 0.0);
        }
        b.pop();
    }
}

// ---------------------------------------------------------------- Great shapes

/// Monday: two wings of pleated paper, 2.7 metres from tip to tip, and a bar to hold on to.
fn kite(b: &mut Builder) {
    let nose = v3(0.0, 1.02, -0.74);
    let t = 0.007;
    for s in [-1.0f32, 1.0] {
        // Nine folds that run back from the nose, every second one a valley.
        let rib = |i: usize| {
            let u = i as f32 / 9.0;
            let a = lerp(0.06, 1.24, u);
            let long = lerp(1.18, 1.62, (u * PI * 0.5).sin()) * lerp(1.0, 0.93, (i % 2) as f32);
            let lift = lerp(0.02, 0.15, u) + if i % 2 == 0 { 0.045 } else { -0.030 };
            v3(s * a.sin() * long, 1.02 + lift, -0.74 + a.cos() * long)
        };
        for i in 0..9 {
            let (p, q) = (rib(i), rib(i + 1));
            let c = if s > 0.0 { vec![nose, p, q] } else { vec![nose, q, p] };
            let m = if i % 2 == 0 { paper() } else { paper().tint(0.90) };
            leaf(b, &c, t, m, inside().tint(if i % 2 == 0 { 0.96 } else { 0.86 }));
            // Writing, as big as a hand, on the under side, where somebody who hangs there can read it.
            let n = (p - nose).cross(q - nose).normalize() * -(p - nose).cross(q - nose).y.signum();
            b.with(ink());
            for k in 0..5 {
                let u = lerp(0.42, 0.90, k as f32 / 4.0);
                let (a, c) = (nose.lerp(p, u), nose.lerp(q, u));
                let m = (a.distance(c) / 0.034) as usize;
                if m < 3 || (k + i) % 4 == 3 {
                    continue;
                }
                let line: Vec<(Vec3, Vec3)> = (0..=m).map(|j| { let x = lerp(0.12, 0.88, j as f32 / m as f32); (a.lerp(c, x) + (a - nose).normalize() * if j % 2 == 1 { 0.030 } else { 0.0 } + n * (t * 0.5 + 0.002), n) }).collect();
                ink_line(b, &line, 0.0042);
            }
        }
        // Lines from the bar to the wings.
        b.with(Mat::hex(0x6b5640, layer::NONE, 0.9));
        for (i, u) in [(1usize, 0.42f32), (4, 0.62)] {
            b.cylinder(v3(s * 0.250, 0.0, 0.0), nose.lerp(rib(i), u) - Vec3::Y * 0.02, 0.0045, 0.0045, 5, false);
        }
    }
    // The bar is paper, too, rolled up tight.
    b.with(paper());
    b.cylinder(v3(-0.290, 0.0, 0.0), v3(0.290, 0.0, 0.0), 0.0170, 0.0170, 10, true);
    b.with(inside().tint(0.8));
    for x in [-0.250f32, 0.250] {
        b.cylinder(v3(x - 0.012, 0.0, 0.0), v3(x + 0.012, 0.0, 0.0), 0.0205, 0.0205, 10, true);
    }
    // She looks ahead, as far as the wind lets her.
    b.push(Mat4::from_scale_rotation_translation(Vec3::splat(5.2), Quat::from_rotation_x(0.40), nose + v3(0.0, 0.010, 0.060)));
    neck(b);
    b.pop();
    // A tail of bows.
    let way = [v3(0.0, 1.03, 0.42), v3(0.05, 0.98, 0.80), v3(-0.06, 0.88, 1.20), v3(0.07, 0.82, 1.62), v3(-0.02, 0.70, 2.02)];
    b.with(Mat::hex(0x6b5640, layer::NONE, 0.9));
    let cord: Vec<Vec3> = (0..=24).map(|i| curve(&way, i as f32 / 24.0)).collect();
    b.tube(&cord, &[0.0045; 25], 5, 1.0, Vec3::Y, false);
    for i in 0..5 {
        let c = curve(&way, 0.18 + 0.20 * i as f32);
        for s in [-1.0f32, 1.0] {
            let w = 0.115 - 0.010 * i as f32;
            let c0 = [c, c + v3(s * w, 0.042, 0.02), c + v3(s * w, -0.042, -0.01)];
            leaf(b, &if s > 0.0 { [c0[0], c0[2], c0[1]] } else { c0 }, 0.006, if i % 2 == 0 { paper() } else { inside() }, inside().tint(0.9));
        }
    }
}

/// Tuesday: a round of pleats as wide as an arm is long, and in the middle somebody who disapproves.
/// Like the door, it is worn on the left arm and looks towards -Z.
fn shield(b: &mut Builder) {
    b.push(Mat4::from_rotation_translation(Quat::from_rotation_y(PI), v3(-0.04, 0.0, -0.105)));
    const N: usize = 32;
    let rim = |i: usize| {
        let a = i as f32 / N as f32 * TAU;
        let r = if i.is_multiple_of(2) { 0.500 } else { 0.468 };
        v3(a.sin() * r, a.cos() * r, if i.is_multiple_of(2) { 0.000 } else { 0.058 })
    };
    let hub = |i: usize| { let a = i as f32 / N as f32 * TAU; v3(a.sin() * 0.095, a.cos() * 0.095, if i.is_multiple_of(2) { 0.050 } else { 0.085 }) };
    for i in 0..N {
        let c = [hub(i), hub(i + 1), rim(i + 1), rim(i)];
        let m = if i % 2 == 0 { paper() } else { paper().tint(0.86) };
        leaf(b, &c, 0.0060, m, inside().tint(0.85));
        let n = (c[1] - c[0]).cross(c[3] - c[0]).normalize_or(Vec3::Z);
        let n = if n.z < 0.0 { -n } else { n };
        b.with(ink());
        for k in 0..6 {
            let u = lerp(0.20, 0.90, k as f32 / 5.0);
            let (p, q) = (c[0].lerp(c[3], u), c[1].lerp(c[2], u));
            let m = (p.distance(q) / 0.0135).max(3.0) as usize;
            let line: Vec<(Vec3, Vec3)> = (0..=m).map(|j| { let x = lerp(0.14, 0.86, j as f32 / m as f32); (p.lerp(q, x) + (c[3] - c[0]).normalize() * if j % 2 == 1 { 0.012 } else { 0.0 } + n * 0.0046, n) }).collect();
            if (i * 5 + k * 3) % 7 != 0 {
                ink_line(b, &line, 0.0019);
            }
        }
    }
    // A seal of folded paper holds it together, and she looks out over the edge of that.
    for k in 0..8 {
        let (a, c) = (k as f32 / 8.0 * TAU, (k + 1) as f32 / 8.0 * TAU);
        leaf(b, &[v3(0.0, 0.0, 0.118), v3(c.sin() * 0.112, c.cos() * 0.112, 0.078), v3(a.sin() * 0.112, a.cos() * 0.112, 0.078)], 0.0050, if k % 2 == 0 { inside() } else { paper() }, inside());
    }
    b.push(Mat4::from_scale_rotation_translation(Vec3::splat(3.1), Quat::from_rotation_y(PI) * Quat::from_rotation_x(1.02), v3(0.0, -0.020, 0.105)));
    neck(b);
    b.pop();
    // Behind: a strap, and something to hold.
    b.with(inside().tint(0.8));
    for (x, r) in [(-0.04f32, 0.0105f32), (0.115, 0.0170)] {
        b.tube(&[v3(x, -0.085, 0.020), v3(x, -0.070, -0.085), v3(x, 0.0, -0.105), v3(x, 0.070, -0.085), v3(x, 0.085, 0.020)], &[r; 5], 7, if r > 0.012 { 0.35 } else { 1.0 }, Vec3::X, true);
    }
    b.pop();
}

/// Wednesday: a lantern. The light in it is the one she has been given to carry.
fn lantern(b: &mut Builder) {
    let lit = Mat { emissive: 0.95, ..Mat::hex(0xffcf82, layer::NONE, 0.9) };
    let warm = Mat { emissive: 0.62, ..Mat::hex(0xf2a552, layer::NONE, 0.9) };
    const N: usize = 16;
    // Five rings of folds: the paper goes out and in again.
    let rings = [(-0.100f32, 0.048f32), (-0.124, 0.090), (-0.166, 0.104), (-0.190, 0.092), (-0.214, 0.106), (-0.238, 0.092), (-0.262, 0.104), (-0.304, 0.090), (-0.328, 0.052)];
    let at = |j: usize, i: usize| { let (y, r) = rings[j]; let a = (i as f32 + 0.5 * (j % 2) as f32) / N as f32 * TAU; v3(a.sin() * r, y, a.cos() * r) };
    for j in 0..rings.len() - 1 {
        for i in 0..N {
            let (p, q) = if j % 2 == 0 { ([at(j, i), at(j + 1, i), at(j, i + 1)], [at(j, i + 1), at(j + 1, i), at(j + 1, i + 1)]) } else { ([at(j, i), at(j + 1, i), at(j + 1, i + 1)], [at(j, i), at(j + 1, i + 1), at(j, i + 1)]) };
            b.with(if (i + j) % 2 == 0 { lit } else { lit.tint(0.94) });
            b.tri3(p[0], p[1], p[2]);
            b.with(warm);
            b.tri3(q[0], q[1], q[2]);
        }
    }
    // What is written on her is dark against the light.
    b.with(Mat { emissive: 0.0, ..ink() });
    for (row, y) in [-0.142f32, -0.178, -0.226, -0.284].into_iter().enumerate() {
        let mut a = 0.3 * row as f32;
        let mut g = Rng::new(31 + row as u64);
        while a < TAU - 0.4 + 0.3 * row as f32 {
            let long = g.range(0.16, 0.46);
            let n = (long / 0.045) as usize + 2;
            let line: Vec<(Vec3, Vec3)> = (0..=n).map(|i| { let q = a + long * i as f32 / n as f32; let o = v3(q.sin(), 0.0, q.cos()); (o * 0.1085 + Vec3::Y * (y + if i % 2 == 1 { 0.0075 } else { 0.0 }), o) }).collect();
            ink_line(b, &line, 0.00125);
            a += long + g.range(0.10, 0.18);
        }
    }
    b.with(paper());
    b.lathe(&[(0.0, -0.336), (0.054, -0.334), (0.054, -0.326), (0.0, -0.324)], N as u32, true);
    b.lathe(&[(0.050, -0.104), (0.052, -0.094), (0.036, -0.092)], N as u32, true);
    // Her neck is the handle. She looks down to see whether it is still burning.
    let loop_: Vec<Vec3> = (0..=16).map(|i| { let a = lerp(-0.2, PI + 0.55, i as f32 / 16.0); v3(0.0, -0.050 + a.sin() * 0.056, a.cos() * 0.042) }).collect();
    b.with(paper());
    b.tube(&loop_, &(0..=16).map(|i| lerp(0.0105, 0.0066, i as f32 / 16.0)).collect::<Vec<_>>(), 4, 0.75, Vec3::X, true);
    let end = loop_[16];
    b.push(Mat4::from_scale_rotation_translation(Vec3::splat(1.25), Quat::from_rotation_x(-0.55), end + v3(0.0, -0.006, 0.100)));
    neck(b);
    b.pop();
}

/// One of a hundred.
fn small_crane(b: &mut Builder) {
    let t = 0.0016;
    for x in [-1.0f32, 1.0] {
        let c = |p: [Vec3; 3]| if x > 0.0 { p } else { [p[0], p[2], p[1]] };
        let (f, k, r) = (v3(0.0, 0.004, -0.030), v3(0.0, 0.004, 0.030), v3(x * 0.014, 0.004, 0.0));
        leaf(b, &c([r + v3(0.0, 0.0, -0.040), r + v3(0.0, 0.0, 0.040), v3(x * 0.108, 0.052, -0.002)]), t, paper(), inside());
        b.with(paper().tint(0.95));
        for p in [[v3(0.0, 0.022, 0.0), r, f], [v3(0.0, 0.022, 0.0), k, r], [v3(0.0, -0.016, 0.0), f, r], [v3(0.0, -0.016, 0.0), r, k]] {
            let p = c(p);
            b.tri3(p[0], p[1], p[2]);
        }
    }
    leaf(b, &[v3(0.0, 0.010, -0.026), v3(0.0, -0.006, -0.030), v3(0.0, 0.050, -0.082), v3(0.0, 0.054, -0.080)], 0.0022, paper(), paper());
    leaf(b, &[v3(0.0, 0.055, -0.079), v3(0.0, 0.049, -0.080), v3(0.0, 0.036, -0.104)], 0.0022, paper(), paper());
    leaf(b, &[v3(0.0, -0.006, 0.030), v3(0.0, 0.010, 0.026), v3(0.0, 0.048, 0.100)], 0.0022, paper(), paper());
}

/// Builds one of her pieces. False if it is none of hers.
pub(crate) fn build(g: Gear, b: &mut Builder) -> bool {
    match g {
        Gear::CraneBody => body(b),
        Gear::CraneWing => wing(b, 1.0, false),
        Gear::CraneWingLeft => wing(b, -1.0, false),
        Gear::CrookedWing => wing(b, -1.0, true),
        Gear::CraneNeck => neck(b),
        Gear::CraneTail => tail(b),
        Gear::Quarter0 => page(b, Some(0)),
        Gear::Quarter1 => page(b, Some(1)),
        Gear::Quarter2 => page(b, Some(2)),
        Gear::Quarter3 => page(b, Some(3)),
        Gear::Sheet => {
            // Held at its lower edge, and read from the left like everything one reads in the hand.
            b.push(Mat4::from_rotation_translation(Quat::from_rotation_y(-PI * 0.5), Vec3::Y * (HALF - 0.012)));
            page(b, None);
            b.pop();
        }
        Gear::Scar0 => scar(b, 0),
        Gear::Scar1 => scar(b, 1),
        Gear::Scar2 => scar(b, 2),
        Gear::Scar3 => scar(b, 3),
        Gear::StampMark => stamp_mark(b),
        Gear::Kite => kite(b),
        Gear::PaperShield => shield(b),
        Gear::PaperLantern => lantern(b),
        Gear::SmallCrane => small_crane(b),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever she does, she stays in one piece: every hinge is where the body is.
    #[test]
    fn she_holds_together() {
        let wear = Wear { scars: 4, stamped: true, crooked: false };
        for s in [Stance::fly(0.0), Stance::fly(0.3), Stance::glide(), Stance::sit(), Stance::bristle(), Stance::bow()] {
            let all = parts(Shape::Crane(s), &wear);
            assert_eq!(all.len(), 5 + 4 + 1);
            for (g, m) in &all {
                assert!(m.is_finite(), "{g:?}");
                assert!(m.transform_point3(Vec3::ZERO).distance(all[0].1.transform_point3(Vec3::ZERO)) < 0.05, "{g:?} has come off");
            }
        }
    }

    /// Undone all the way she is a sheet: four quarters side by side in one plane.
    #[test]
    fn she_comes_undone_flat() {
        let all = parts(Shape::Undone(1.0), &Wear::default());
        assert_eq!(all.len(), 4);
        for (_, m) in &all {
            assert!(m.transform_vector3(Vec3::Z).dot(Vec3::NEG_Z) > 0.999);
            assert!((m.transform_vector3(Vec3::Y) - Vec3::Y).length() < 1e-3);
        }
        // And folded up twice, all four of them lie on one another.
        for i in 0..4 {
            let c = quarter(i, 1.0, 1.0).transform_point3([v3(0.0, 0.1, 0.0), v3(0.1, 0.0, 0.0), v3(0.0, -0.1, 0.0), v3(-0.1, 0.0, 0.0)][i]);
            assert!(c.distance(v3(0.0, -0.1, 0.0)) < 0.01, "quarter {i} ends up at {c}");
        }
    }
}
