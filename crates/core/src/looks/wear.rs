//! What clothes are made of: patterns that fit every frame, belly included, shoes, and the few
//! things a tailor does so often that they deserve a name.

use super::frames::Frame;
use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

/// The torso, `g` thicker than the body, and the belly that goes with the frame.
pub fn trunk(b: &Body, k: &Frame, f: &mut Field, g: f32) {
    b.torso(f, g, k.curve);
    if k.belly > 0.0 {
        let (h, s) = (b.j(HIPS), b.build.bulk);
        f.ball(SPINE, h + v3(0.0, 0.115 * b.build.torso, -0.040 - 0.030 * k.belly), v3(0.128 * s + g * 0.6, 0.122, 0.074 + 0.044 * k.belly + g), 0.08);
    }
}

/// How a shirt is cut.
pub struct Top {
    /// How far it stands off the body.
    pub g: f32,
    /// How far down the forearm the sleeves go; 0 ends at the elbow, less than 0 above it, and at -1
    /// there is none.
    pub sleeve: f32,
    /// The right one, if it is not like the left.
    pub right: Option<f32>,
    pub cuff: f32,
    /// No sleeves at all.
    pub bare: bool,
}

impl Default for Top {
    fn default() -> Self {
        Top { g: 0.012, sleeve: 0.96, right: None, cuff: 0.005, bare: false }
    }
}

/// Torso and sleeves, ending under the belt.
pub fn top(b: &Body, k: &Frame, t: &Top) -> Field {
    let mut f = Field::default();
    trunk(b, k, &mut f, t.g);
    if t.bare {
        for s in 0..2 {
            f.carve(b.j(ARM[s]) + v3(SIDE[s] * 0.052, -0.020, 0.0), v3(0.080, 0.112, 0.2), Quat::from_rotation_z(SIDE[s] * 0.12), 0.010);
        }
    }
    let (k, g) = (b.build.bulk, t.g * 0.7);
    for s in 0..2 {
        let far = if s == R { t.right.unwrap_or(t.sleeve) } else { t.sleeve };
        if t.bare || far <= -1.0 {
            continue;
        }
        let (a, e, h) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        f.ball(ARM[s], a + (e - a) * 0.17, v3(0.053, 0.066, 0.057) * k + g, 0.04);
        if far >= 0.0 {
            f.limb(ARM[s], a, e, 0.048 * k + g, 0.042 * k + g, 0.04);
            if far > 0.0 {
                f.limb(FORE[s], e, e.lerp(h, far), 0.044 * k + g, 0.031 * k + g + t.cuff, 0.03);
            }
        } else {
            // Short ones end where the arm is thickest.
            f.limb(ARM[s], a, a.lerp(e, 1.0 + far), 0.048 * k + g, 0.045 * k + g + t.cuff, 0.04);
        }
    }
    let h = b.j(HIPS);
    f.carve_block(v3(0.0, h.y + 0.024 - 0.200, 0.0), v3(0.20 * b.build.hips.max(b.build.bulk), 0.200, 0.4), Quat::IDENTITY, 0.003);
    f
}
/// How wide a collar has to be for this neck.
pub fn neck(b: &Body, more: f32) -> Vec2 {
    Vec2::splat((0.040 + 0.014 * b.build.bulk + more).max(0.049))
}

/// How trousers are cut.
#[derive(Clone, Copy)]
pub struct Leg {
    /// How far they stand off the thighs.
    pub g: f32,
    /// How wide at the knee and at the lower end, for a leg of ordinary bulk.
    pub knee: f32,
    pub hem: f32,
    /// Where that is: 0 at the ankle, 1 at the knee.
    pub end: f32,
}

impl Leg {
    /// Pressed on Sunday evening.
    pub const STRAIGHT: Leg = Leg { g: 0.013, knee: 0.070, hem: 0.064, end: 0.0 };
    /// For running, climbing and boots.
    pub const CLOSE: Leg = Leg { g: 0.007, knee: 0.058, hem: 0.045, end: 0.0 };
}

pub fn legs(b: &Body, l: Leg) -> Field {
    let mut f = Field::default();
    let g = l.g;
    let k = b.build.bulk;
    let hips = b.j(HIPS);
    f.ball(HIPS, hips + v3(0.0, -0.03, 0.006), v3(0.130 * b.build.hips.max(k * 0.92) + g, 0.092 + g, 0.104 * k + g), 0.05);
    for s in 0..2 {
        let (t, n, a) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let low = a.lerp(n, l.end);
        f.limb(THIGH[s], t + v3(0.0, -0.01, 0.0), n, 0.084 * k + g, l.knee * k, 0.05);
        f.ball(THIGH[s], t + v3(0.0, -0.02, 0.040), v3(0.074, 0.082, 0.070) * k + g, 0.05);
        f.limb(SHIN[s], n, low, l.knee * k, l.hem * k, 0.05);
        if l.knee < 0.062 {
            // Close ones show the calf and the cap of the knee.
            f.ball(SHIN[s], n + v3(0.0, 0.0, -0.010), Vec3::splat(0.050 * k + g * 0.6), 0.04);
            f.ball(SHIN[s], n.lerp(a, 0.30) + v3(0.0, 0.0, 0.018), v3(0.045, 0.105, 0.045) * k + g * 0.6, 0.05);
        }
        if l.end > 0.0 || l.hem > 0.052 {
            // A straight end, whatever a capsule thinks of it.
            f.carve_block(v3(low.x, low.y - 0.2 - 0.004, 0.0), v3(0.13, 0.2, 0.4), Quat::IDENTITY, 0.003);
        }
    }
    f
}

/// Shoes one can go to a meeting in.
pub fn shoes(b: &mut Body, upper: Mat, sole: Mat) {
    let g = 0.007;
    let k = b.build.bulk.sqrt();
    let mut f = Field::default();
    b.feet(&mut f, g, 0.0);
    let mut soles = Field::default();
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        f.carve_block(v3(a.x, 0.096 + 0.20, a.z - 0.02), v3(0.2, 0.20, 0.3), Quat::from_rotation_x(0.16), 0.006);
        soles.limb(FOOT[s], v3(a.x, 0.010, a.z + 0.036), v3(t.x, 0.010, t.z), 0.036 * k + g * 0.5, 0.041 * k + g * 0.4, 0.03);
        soles.ball(TOE[s], v3(t.x, 0.010, t.z - 0.034), v3(0.040, 0.022, 0.068) * k + g * 0.3, 0.03);
        // A heel, and the arch before it.
        soles.carve_block(v3(a.x, 0.020 + 0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.003);
        soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
        soles.carve_block(v3(a.x, 0.000, a.z - 0.036), v3(0.3, 0.008, 0.026), Quat::IDENTITY, 0.003);
    }
    b.occlude(&f);
    b.wear(&f, 0.0085, 0.02, &move |_, _| upper);
    b.wear(&soles, 0.0095, 0.02, &move |_, _| sole);
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        // The cap over the toes, and the laces.
        let cap: Vec<Vec3> = (0..=10).map(|i| { let x = i as f32 / 5.0 - 1.0; v3(t.x + x * 0.060, 0.22 - 0.16 * x * x, t.z - 0.022 + 0.016 * x * x) }).collect();
        b.band(&f, &cap, 0.0034, 0.0008, 0.0004, upper.tint(0.45));
        for i in 0..3 {
            let z = lerp(a.z - 0.046, t.z + 0.036, i as f32 / 2.0);
            let row: Vec<Vec3> = (0..=6).map(|j| { let x = j as f32 / 3.0 - 1.0; v3(a.x + x * 0.017, 0.20, z + 0.004 * x * x) }).collect();
            b.band(&f, &row, 0.0050, 0.0022, 0.0004, upper.tint(0.60));
        }
    }
}

/// Hands and as much of the arms as comes out of the sleeves: from the elbow on, or a part `up` of
/// the way to the shoulder.
pub fn arms(b: &mut Body, skin_c: u32, up: f32, curl: f32) {
    arms_as(b, [up; 2], curl, &|_, _| skin(skin_c));
}
/// The same for each arm by itself, in whatever colour a place has.
pub fn arms_as(b: &mut Body, up: [f32; 2], curl: f32, paint: Paint) {
    let mut f = Field::default();
    let k = b.build.bulk;
    for (s, up) in up.into_iter().enumerate() {
        b.hand(&mut f, s, curl, 0.0, 0);
        b.hand(&mut f, s, curl, 0.0, 1);
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        if up > 0.0 {
            f.ball(ARM[s], a.lerp(e, 0.12), v3(0.054, 0.062, 0.055) * k, 0.03);
            f.limb(ARM[s], e.lerp(a, up), e, 0.047 * k, 0.041 * k, 0.03);
            f.ball(ARM[s], a.lerp(e, 0.55) + v3(0.0, 0.0, -0.012), v3(0.044, 0.070, 0.046) * k, 0.03);
        }
        if up >= 0.0 {
            f.limb(FORE[s], e, w, 0.040 * k, 0.029 * k, 0.03);
            f.ball(FORE[s], e.lerp(w, 0.28), v3(0.043, 0.062, 0.043) * k, 0.03);
        } else {
            f.limb(FORE[s], e.lerp(w, 0.80), w, 0.031 * k, 0.029 * k, 0.03);
        }
    }
    b.wear(&f, 0.0064, 0.010, paint);
}
/// Gloves to a part `up` of the forearm; without `fingers` they end at the knuckles.
pub fn gloves(b: &mut Body, m: Mat, up: f32, curl: f32, fingers: bool) {
    let mut f = Field::default();
    let k = b.build.bulk;
    for s in 0..2 {
        b.hand(&mut f, s, curl, 0.0026, 0);
        if fingers {
            b.hand(&mut f, s, curl, 0.0016, 1);
        }
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        f.limb(FORE[s], w.lerp(e, up), w, lerp(0.034, 0.046, up) * k + 0.004, 0.030 * k + 0.003, 0.01);
    }
    b.occlude(&f);
    b.wear(&f, 0.0074, 0.012, &|_, _| m);
}

/// Round an arm or a leg: a ring of points across the way from one joint to another, a part `t` of it.
pub fn around(from: Vec3, to: Vec3, t: f32, r: f32) -> Vec<Vec3> {
    let d = (to - from).normalize();
    let x = d.cross(Vec3::Z).normalize_or(Vec3::X);
    let z = x.cross(d);
    (0..=22).map(|i| { let a = i as f32 / 22.0 * TAU; from.lerp(to, t) + (x * a.cos() + z * a.sin()) * r }).collect()
}
/// A shell round both forearms or both shins, from a part of the way to another.
pub fn guards(b: &mut Body, bones: ([u8; 2], [u8; 2]), at: (f32, f32), r: (f32, f32), m: Mat, edge: Mat) {
    let mut f = Field::default();
    let k = b.build.bulk;
    for s in 0..2 {
        let (e, w) = (b.j(bones.0[s]), b.j(bones.1[s]));
        f.limb(bones.0[s], e.lerp(w, at.0), e.lerp(w, at.1), r.0 * k, r.1 * k, 0.02);
        // Straight ends, whatever a capsule thinks of it.
        let d = (w - e).normalize();
        let q = Quat::from_rotation_arc(Vec3::Y, d);
        f.carve_block(e.lerp(w, at.0) - d * 0.1, v3(0.2, 0.1, 0.2), q, 0.002);
        f.carve_block(e.lerp(w, at.1) + d * 0.1, v3(0.2, 0.1, 0.2), q, 0.002);
    }
    b.occlude(&f);
    b.wear(&f, 0.0098, 0.015, &|_, _| m);
    for s in 0..2 {
        let (e, w) = (b.j(bones.0[s]), b.j(bones.1[s]));
        for t in [at.0 + 0.035, at.1 - 0.035] {
            cuff(b, &f, e, w, t, 0.0110, 0.0034, edge);
        }
    }
}

/// One turn of cloth or leather round a limb.
#[allow(clippy::too_many_arguments)]
pub fn cuff(b: &mut Body, on: &Field, from: Vec3, to: Vec3, t: f32, w: f32, thick: f32, m: Mat) {
    b.band(on, &around(from, to, t, 0.075 * b.build.bulk.max(0.8)), w, thick, 0.0008, m);
}

/// A coat with the hips of whatever is under it: what a belt goes round.
pub fn waist(coat: &Field, under: &Field) -> Field {
    let mut f = coat.clone();
    f.prims.extend(under.prims.iter().filter(|p| p.bone == HIPS));
    f
}
/// A belt `dy` over the hips, with a buckle if it is worth showing.
pub fn belt(b: &mut Body, f: &Field, dy: f32, w: f32, m: Mat, buckle: Option<Mat>) {
    let c = b.j(HIPS);
    let k = b.build.hips.max(b.build.bulk);
    b.band(f, &ring(c, c.y + dy, Vec2::new(0.19, 0.17) * k, 0.0, 1.0, 40), w, 0.0058, 0.0014, m);
    if let Some(m) = buckle {
        b.buckle(f, c + v3(0.0, dy, -0.24 * k), w * 0.52, w * 0.60, 0.010, m);
    }
}

/// What hangs from the hips: skirts, coat tails, tabards.
pub struct Tails {
    /// From an angle to an angle, in turns: 0 is behind, a quarter over the right hip, half in front.
    pub span: (f32, f32),
    /// How high the hem hangs, as a part of the height of the hips.
    pub hem: f32,
    /// How much further out it is at the knee than a plain skirt.
    pub flare: f32,
    /// How far it lies over what is under it.
    pub over: f32,
    pub m: Mat,
    pub inside: Mat,
    pub trim: Option<(Mat, f32)>,
    /// How deep the hem is torn, in metres.
    pub rag: f32,
    /// How much shorter it is at a place from its beginning to its end, as a part of its length.
    pub cut: fn(f32) -> f32,
    pub stiff: f32,
    pub cords: Vec<Cord>,
}

impl Tails {
    pub fn new(from: f32, to: f32, hem: f32, m: Mat) -> Tails {
        let n = (9.0 * (to - from)).ceil() as usize;
        Tails { span: (from, to), hem, flare: 0.0, over: 0.008, m, inside: m.tint(0.5), trim: Some((m.tint(0.6), 0.0032)), rag: 0.0, cut: |_| 0.0, stiff: 4.0, cords: Cord::folds(m.tint(0.42), 0.0030, n) }
    }
}

/// All of them follow one line from the belt to the knees and beyond, whatever their length: so a
/// coat lies over a skirt, and a short coat is no short skirt.
pub fn tails(b: &mut Body, k: &Frame, t: Tails) {
    let c = b.j(HIPS);
    let u = &b.build;
    let (y0, hem) = (c.y + 0.026, c.y * t.hem);
    let long = y0 - hem;
    let knee = y0 - b.j(SHIN[0]).y;
    let r0 = Vec2::new(0.136 * u.hips.max(u.bulk * 0.92) + 0.018, 0.104 * u.bulk + 0.026 + 0.026 * k.belly);
    let r1 = Vec2::new(0.176, 0.158 + 0.016 * k.belly) * u.hips.max(u.bulk).sqrt();
    let span = t.span.1 - t.span.0;
    let wrap = span > 0.99;
    let strings = (11.0 * span).ceil() as usize + if wrap { 0 } else { 1 };
    let strings: Vec<f32> = (0..strings).map(|i| if wrap { i as f32 / strings as f32 } else { (i as f32 + 0.35) / (strings as f32 - 0.3) }).collect();
    let cols = ((30.0 * span) as usize + 4) * 2;
    let full = (long / knee).min(1.0);
    b.sheet(
        &Sheet {
            parent: HIPS,
            cols,
            rows: 12,
            strings: &strings,
            links: if long < 0.16 { 2 } else if long < 0.46 { 3 } else { 4 },
            wrap,
            hold: 0.06,
            stiff: t.stiff,
            drag: 3.0,
            gravity: 0.8,
            wind: 0.40,
            keep: Keep::Legs(t.over * 2.4),
            outside: t.m,
            inside: t.inside,
            trim: t.trim,
            size: Vec2::new(span * TAU * r1.x, long),
            flip: true,
            cords: &t.cords,
            ..Sheet::default()
        },
        &|u, v| {
            let a = lerp(t.span.0, t.span.1, u) * TAU;
            let d = v * long * (1.0 - (t.cut)(u));
            let s = d / knee;
            // Gathered under the belt, full right below it; and behind there is more under it.
            let seat = 0.022 * smoothstep(-0.45, 0.40, a.cos()) * smoothstep(-0.01, 0.034, d) * (1.0 - smoothstep(0.14, 0.40, d));
            let r = r0 + (r1 - r0) * s.min(0.7 + 0.3 * s) + t.flare * s + t.over * (1.0 + 0.6 * s) + seat - 0.013 * (1.0 - smoothstep(0.0, 0.110, d));
            let r = r * (1.0 + v * full * ((a * 8.0).sin() + 0.35 * (a * 16.0 + 0.8).sin()) * 0.058);
            v3(c.x + a.sin() * r.x, y0 - d + t.rag * torn(u, cols / 4) * v, c.z + a.cos() * r.y)
        },
    );
}

/// Cloth that hangs from a line between two points: half a cape, the ends of a sash, a flag.
pub struct Hung<'a> {
    pub parent: u8,
    pub from: Vec3,
    pub to: Vec3,
    /// Away from the body.
    pub out: Vec3,
    pub len: f32,
    /// How many times as wide it is at its foot, how far it stands off there, how many waves it
    /// lies in.
    pub wide: f32,
    pub off: f32,
    pub waves: f32,
    /// How much shorter it is at a place from one edge to the other, as a part of its length.
    pub cut: &'a dyn Fn(f32) -> f32,
    pub strings: usize,
    pub links: usize,
    pub m: Mat,
    pub inside: Mat,
    pub trim: Option<(Mat, f32)>,
    pub cords: Vec<Cord>,
    pub wind: f32,
    pub keep: Keep,
}

impl Hung<'_> {
    pub fn new(parent: u8, from: Vec3, to: Vec3, out: Vec3, len: f32, m: Mat) -> Hung<'static> {
        Hung { parent, from, to, out: out.normalize(), len, wide: 1.2, off: 0.03, waves: 1.6, cut: &|_| 0.0, strings: 2, links: 4, m, inside: m.tint(0.55), trim: Some((m.tint(0.6), 0.0026)), cords: vec![], wind: 0.7, keep: Keep::Legs(0.02) }
    }
}

pub fn hung(b: &mut Body, h: Hung) {
    let strings: Vec<f32> = if h.strings < 2 { vec![0.5] } else { (0..h.strings).map(|i| (i as f32 + 0.3) / (h.strings as f32 - 0.4)).collect() };
    let (mid, side) = ((h.from + h.to) * 0.5, h.to - h.from);
    let w = side.length();
    b.sheet(
        &Sheet {
            parent: h.parent,
            cols: (w * h.wide / 0.016).ceil().clamp(6.0, 40.0) as usize,
            rows: h.links * 4 + 2,
            strings: &strings,
            links: h.links,
            hold: 0.10,
            stiff: 1.6,
            drag: 2.0,
            gravity: 0.8,
            wind: h.wind,
            swing: 1.0,
            keep: h.keep,
            outside: h.m,
            inside: h.inside,
            trim: h.trim,
            size: Vec2::new(w * h.wide, h.len),
            flip: side.cross(Vec3::NEG_Y).dot(h.out) < 0.0,
            cords: &h.cords,
            ..Sheet::default()
        },
        &|u, v| {
            let x = u - 0.5;
            let d = h.len * v * (1.0 - (h.cut)(u));
            mid + side * x * lerp(1.0, h.wide, v.powf(0.8)) - Vec3::Y * d + h.out * (h.off * smoothstep(0.0, 0.35, v) + 0.13 * w / h.waves.max(1.0) * smoothstep(0.0, 0.5, v) * (x * h.waves * TAU).cos())
        },
    );
}

/// Cloth over the shoulders, from an angle round the neck to another (in turns, 0 behind, a quarter
/// over the right arm). How far it hangs below them is up to the place, from 0 to 1 on the way.
#[allow(clippy::too_many_arguments)]
pub fn mantle(b: &mut Body, from: f32, to: f32, len: &dyn Fn(f32) -> f32, out: Mat, inside: Mat, trim: Option<(Mat, f32)>, cords: &[Cord]) {
    let (a, n, k) = (b.j(ARM[R]), b.j(NECK), b.build.bulk);
    let (rx, rz) = (a.x + 0.062 * k + 0.012, 0.112 * k + 0.034);
    let over = n.y + 0.022 - (a.y + 0.066 * k);
    let down = (b.j(FORE[R]) - a).normalize();
    let up = Vec3::Z.cross(down).normalize();
    let wrap = to - from > 0.99;
    let count = ((to - from) * 11.0).ceil() as usize + if wrap { 0 } else { 1 };
    let strings: Vec<f32> = (0..count).map(|i| if wrap { i as f32 / count as f32 } else { (i as f32 + 0.35) / (count as f32 - 0.3) }).collect();
    let turn = |u: f32| lerp(from, to, u) * TAU;
    // What covers the shoulders lies on the arms and goes where they go.
    let arms = |u: f32, v: f32| { let sn = turn(u).sin(); sn.signum() * smoothstep(0.42, 0.86, sn.abs()) * smoothstep(0.26, 0.60, v) * 0.90 };
    b.sheet(
        &Sheet { parent: CHEST, cols: ((to - from) * 90.0) as usize, rows: 16, strings: &strings, links: 3, wrap, hold: 0.50, swing: 0.7, stiff: 5.0, drag: 3.0, gravity: 0.75, wind: 0.5, outside: out, inside, trim, size: Vec2::new(1.2, 0.4), flip: true, cords, arms: Some(&arms), ..Sheet::default() },
        &|u, v| {
            let t = turn(u);
            let (sn, cs) = t.sin_cos();
            let len = len(u);
            let along = saturate((v - 0.24) / 0.76) * (len + 0.030);
            let phi = (cs.atan2(sn.abs()) / 1.13 * 1.62).clamp(-1.7, 1.7);
            let sleeve = a + down * along + (up * phi.cos() + Vec3::Z * phi.sin()) * (0.054 * k + 0.023 + 0.030 * along);
            let sleeve = v3(sleeve.x * sn.signum(), sleeve.y, sleeve.z);
            let edge = ((sn.abs() / rx).powf(2.3) + (cs.abs() / rz).powf(2.3)).powf(-1.0 / 2.3);
            let q = (v / 0.55).min(1.0);
            let d = saturate((v - 0.40) / 0.60);
            let fold = 1.0 + 0.050 * d * ((t * 7.0).cos() + 0.3 * (t * 14.0).cos());
            let r = lerp(0.060 * k.sqrt() + 0.008, edge, (q * PI * 0.5).sin()) * fold + 0.030 * d;
            let front = cs * cs;
            let y = n.y + 0.022 - lerp(over, over + 0.020, front) * q * q - len * d.powf(1.15) * lerp(0.72, 1.0, front.powf(1.5));
            let plain = v3(n.x + sn * r, y, n.z - 0.010 + cs * r);
            plain.lerp(sleeve, smoothstep(0.40, 0.84, sn.abs()) * smoothstep(0.20, 0.52, v))
        },
    );
}

/// The turned-back front of a jacket, from beside the throat down to the button at height `foot`.
pub fn lapels(b: &mut Body, on: &Field, foot: f32, wide: f32, m: Mat) {
    let n = b.j(NECK);
    let k = b.build.shoulders.max(0.8);
    let mut mesh = Builder::new();
    let place = |s: f32, t: f32, u: f32, lift: f32| {
        // The outer edge runs out to a point just under the collar, and home to the button.
        let w = wide * smoothstep(-0.03, 0.13, t) * (1.0 - t).max(0.0).powf(0.62);
        let x = lerp(0.058, 0.004, t.powf(0.85)) * k + w * u;
        let (q, nn) = project(on, v3(s * x, lerp(n.y - 0.040, foot, t) + 0.034 * u * (1.0 - t).powf(3.0), -0.34));
        q + nn * lift
    };
    for s in [-1.0f32, 1.0] {
        mesh.with(m);
        let rows: Vec<Vec<Vec3>> = (0..=18).map(|j| (0..=5).map(|i| { let u = i as f32 / 5.0; place(s, j as f32 / 18.0, u, lerp(0.0085, 0.0045, u)) }).collect()).collect();
        grid(&mut mesh, &rows, &|_| Vec3::NEG_Z);
        mesh.with(m.tint(0.36));
        let edge: Vec<Vec3> = (0..=18).map(|j| place(s, j as f32 / 18.0, 1.0, 0.0050)).collect();
        mesh.tube(&edge, &[0.0014; 19], 5, 1.0, Vec3::NEG_Z, true);
    }
    b.lay(on, mesh);
}

/// A hood that lies on the shoulders: thin at the throat, a sack behind the neck.
pub fn hood(b: &mut Body, size: f32, m: Mat) {
    let mut f = Field::default();
    let c = b.j(NECK) + v3(0.0, -0.004, 0.0);
    let k = b.build.bulk.sqrt();
    let at = |i: usize| {
        let a = lerp(-2.42, 2.42, i as f32 / 16.0);
        let back = smoothstep(-0.7, 0.9, a.cos());
        (c + v3(a.sin() * lerp(0.080, 0.106, back) * k, lerp(-0.040, 0.014, back), a.cos() * lerp(0.098, 0.108, back) * k + 0.010), lerp(0.018, 0.032, back) * size)
    };
    for i in 0..16 {
        let ((p, r), (q, s)) = (at(i), at(i + 1));
        f.limb(CHEST, p, q, r, s, 0.016);
    }
    // The sack hangs off the back, and stands away from it at the lower end.
    f.ball(CHEST, c + v3(0.0, -0.030, 0.140 * k), v3(0.100, 0.060, 0.036) * size, 0.045);
    f.push(Solid::Ball { c: c + v3(0.0, -0.092, 0.160 * k), r: v3(0.078, 0.082, 0.026) * size, rot: Quat::from_rotation_x(-0.10) }, CHEST, 0.045, false);
    b.occlude(&f);
    b.wear_folded(&f, 0.0092, 0.03, Some(&|p| 0.0035 * ((p.x * 62.0).sin() * (p.y * 21.0 + 1.0).cos())), &|_, _| m);
    for (x, y0, y1, w) in [(-0.050f32, 0.010f32, -0.095f32, 0.0026f32), (0.050, 0.006, -0.090, 0.0024), (0.004, -0.030, -0.105, 0.0022)] {
        let line: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; b.j(NECK) + v3(x * lerp(1.0, 0.35, t), lerp(y0, y1, t), 0.30) }).collect();
        b.crease(&f, &line, w, m.tint(0.42));
    }
}

/// Strips of cloth wound round a limb from one end to the other, a little askew every time.
pub fn wraps(b: &mut Body, on: &Field, from: Vec3, to: Vec3, r: f32, n: usize, w: f32, m: Mat) {
    let d = (to - from).normalize();
    let x = d.cross(Vec3::Z).normalize_or(Vec3::X);
    let z = x.cross(d);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let j = [0.6f32, -0.5, 0.9, -0.8, 0.3][i % 5];
        let c = from.lerp(to, t);
        let path: Vec<Vec3> = (0..=16).map(|q| { let a = q as f32 / 16.0 * TAU; c + (x * a.cos() + z * a.sin()) * r + d * 0.010 * j * a.sin() }).collect();
        b.band(on, &path, w, 0.0030, 0.0006 + 0.0010 * (i % 2) as f32, m.tint([1.0, 0.90, 1.06][i % 3]));
    }
}

/// Shoes that end at the ankle, with laces, a tongue and a thick sole.
pub fn trainers(b: &mut Body, upper: Mat, sole: Mat, accent: Mat) {
    let g = 0.011;
    let k = b.build.bulk.sqrt();
    let mut f = Field::default();
    b.feet(&mut f, g, 0.0);
    let mut soles = Field::default();
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        f.carve_block(v3(a.x, 0.112 + 0.20, a.z), v3(0.2, 0.20, 0.3), Quat::from_rotation_x(0.10), 0.008);
        // The heel tab, and the tongue.
        f.ball(FOOT[s], v3(a.x, 0.098, a.z + 0.036), v3(0.024, 0.026, 0.012), 0.012);
        f.push(Solid::Ball { c: v3(a.x, 0.108, a.z - 0.048), r: v3(0.026, 0.030, 0.011), rot: Quat::from_rotation_x(0.55) }, FOOT[s], 0.010, false);
        soles.limb(FOOT[s], v3(a.x, 0.012, a.z + 0.038), v3(t.x, 0.012, t.z), 0.040 * k + g * 0.6, 0.046 * k + g * 0.5, 0.03);
        soles.ball(TOE[s], v3(t.x, 0.012, t.z - 0.032), v3(0.046, 0.028, 0.069) * k + g * 0.4, 0.03);
        soles.carve_block(v3(a.x, 0.030 + 0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::from_rotation_x(0.03), 0.004);
        soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
    }
    b.occlude(&f);
    b.wear(&f, 0.0086, 0.02, &move |_, _| upper);
    b.wear(&soles, 0.0095, 0.02, &move |_, _| sole);
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        for i in 0..4 {
            let z = lerp(a.z - 0.038, t.z + 0.026, i as f32 / 3.0);
            let row: Vec<Vec3> = (0..=6).map(|j| { let x = j as f32 / 3.0 - 1.0; v3(a.x + x * 0.024, 0.20, z + 0.006 * x * x) }).collect();
            b.band(&f, &row, 0.0080, 0.0030, 0.0006, accent);
        }
        let x = SIDE[s];
        let side: Vec<Vec3> = (0..=8).map(|j| { let u = j as f32 / 8.0; v3(a.x + x * 0.2, lerp(0.046, 0.088, (u * PI * 0.5).sin()), lerp(t.z + 0.010, a.z + 0.024, u)) }).collect();
        b.band(&f, &side, 0.0105, 0.0016, 0.0006, accent);
    }
}

/// Feet, and as much of the shins as the trousers leave.
pub fn barefoot(b: &mut Body, skin_c: u32, up: f32) {
    let k = b.build.bulk.sqrt();
    let mut f = Field::default();
    for s in 0..2 {
        let x = SIDE[s];
        let (n, a, t) = (b.j(SHIN[s]), b.j(FOOT[s]), b.j(TOE[s]));
        f.limb(SHIN[s], a.lerp(n, up), a + v3(0.0, -0.006, 0.0), lerp(0.036, 0.048, up) * k, 0.033 * k, 0.02);
        // Ankles, heel, instep, ball of the foot.
        f.ball(FOOT[s], a + v3(-x * 0.024 * k, 0.004, 0.004), Vec3::splat(0.018 * k), 0.012);
        f.ball(FOOT[s], a + v3(x * 0.024 * k, -0.004, 0.006), Vec3::splat(0.018 * k), 0.012);
        f.ball(FOOT[s], v3(a.x, 0.030, a.z + 0.034), v3(0.031 * k, 0.034, 0.034), 0.02);
        f.limb(FOOT[s], v3(a.x, 0.056, a.z - 0.004), v3(t.x - x * 0.006, 0.026, t.z + 0.014), 0.033 * k, 0.026 * k, 0.03);
        f.limb(FOOT[s], v3(a.x + x * 0.010, 0.026, a.z + 0.010), v3(t.x + x * 0.016, 0.022, t.z + 0.012), 0.026 * k, 0.024 * k, 0.03);
        f.ball(TOE[s], v3(t.x + x * 0.002, 0.022, t.z - 0.004), v3(0.044 * k, 0.021, 0.026), 0.02);
        for (i, (dx, dz, r)) in [(-0.0285f32, -0.050f32, 0.0145f32), (-0.0085, -0.052, 0.0105), (0.0085, -0.046, 0.0100), (0.0235, -0.037, 0.0095), (0.0360, -0.025, 0.0090)].into_iter().enumerate() {
            f.limb(TOE[s], v3(t.x + x * dx * 0.86, 0.018, t.z - 0.006), v3(t.x + x * dx, r + 0.001, t.z + dz), r * 0.96, r, if i == 0 { 0.006 } else { 0.004 });
        }
        f.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.004);
    }
    b.wear(&f, 0.0074, 0.014, &|_, _| skin(skin_c));
}

/// A button, a rivet, a coin: something small and round on cloth.
pub fn knob(b: &mut Body, on: &Field, p: Vec3, r: f32, m: Mat) {
    b.stud(on, p, |q| {
        q.with(m);
        q.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        q.lathe(&[(0.0, r * 0.72), (r * 0.72, r * 0.58), (r, 0.0)], 12, false);
        q.pop();
    });
}

/// A seam from a place to another on the front or the back, straight or in a bow.
pub fn line(b: &mut Body, on: &Field, p: Vec3, q: Vec3, bow: Vec3, w: f32, m: Mat) {
    let path: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; p.lerp(q, t) + bow * (t * PI).sin() }).collect();
    b.band(on, &path, w, 0.0011, 0.0004, m);
}

/// A strap from the belt on one side over the other shoulder and back: `x` says which shoulder.
pub fn strap(b: &mut Body, on: &Field, x: f32, w: f32, m: Mat) {
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let k = b.build.shoulders.max(0.72) / 0.86;
    let mid = lerp(h.y + 0.05, n.y, 0.52);
    let way = [v3(-x * 0.150, h.y + 0.03, -0.17), v3(0.0, mid, -0.22), v3(x * 0.112 * k, n.y - 0.050, -0.15), v3(x * 0.136 * k, n.y - 0.004, -0.055), v3(x * 0.138 * k, n.y + 0.004, 0.010), v3(x * 0.134 * k, n.y - 0.006, 0.075), v3(x * 0.112 * k, n.y - 0.050, 0.150), v3(0.0, mid, 0.21), v3(-x * 0.150, h.y + 0.03, 0.17)];
    let path: Vec<Vec3> = (0..=52).map(|i| curve(&way, i as f32 / 52.0)).collect();
    b.band(on, &path, w, 0.0046, 0.0012, m);
}

/// A long scarf round the head, pinned at the side and thrown over a shoulder.
pub fn headscarf(b: &mut Body, m: Mat, _down: Vec3) {
    let hs = b.build.head;
    let c = b.head();
    let at = |x: f32, y: f32, z: f32| c + v3(x, y, z) * 0.001 * hs;
    let (n, k) = (b.j(NECK), b.build.bulk.sqrt());
    let mut f = Field::default();
    f.ball(HEAD, at(0.0, 18.0, 17.0), v3(0.0885, 0.1030, 0.1080) * hs, 0.03);
    f.ball(HEAD, at(0.0, -42.0, 4.0), v3(0.0800, 0.0780, 0.0860) * hs, 0.05);
    f.limb(NECK, at(0.0, -72.0, 20.0), n + v3(0.0, -0.020, 0.010), 0.074 * k, 0.082 * k, 0.05);
    let rim = n + v3(0.0, -0.050, 0.004);
    f.ball(CHEST, rim, v3(0.128 * k, 0.050, 0.112 * k), 0.06);
    // The face looks out of it.
    let face = Solid::Ball { c: at(0.0, -21.0, -96.0), r: v3(0.0665, 0.0890, 0.0760) * hs, rot: Quat::IDENTITY };
    let whole = f.clone();
    f.push(face, HEAD, 0.004, true);
    b.occlude(&f);
    // It falls into folds from the temples to the knot, and round the throat.
    let folds = move |p: Vec3| {
        let q = (p - c) / hs * 1000.0;
        let a = q.x.atan2(-q.z);
        let low = smoothstep(-60.0, -110.0, q.y);
        let head = (q.y * 0.060 + a.abs() * 3.4 + 0.6 * a.signum()).sin() * (1.0 - low) * smoothstep(0.7, 1.5, a.abs());
        let neck = ((q.y + 26.0 * a.cos() + 12.0 * a.sin()) * 0.17).sin() * low;
        0.0024 * head + 0.0040 * neck
    };
    let from = b.mesh.verts.len();
    b.wear_folded(&f, 0.0092, 0.030, Some(&folds), &|_, _| m);
    b.mesh.pen(from, 0.9);
    // The edge round the face.
    if let Solid::Ball { c: o, r, .. } = face {
        let near = (0..40).map(|i| { let t = i as f32 / 40.0 * TAU; o + v3(r.x * t.sin(), r.y * t.cos(), r.z * 0.55) });
        let line = seam(&whole, face, near);
        b.band(&whole, &line, 0.0080, 0.0034, 0.0004, m.tint(1.10));
    }
    // One end is pinned over the ear and lies across the collar bone.
    let side = [at(70.0, -58.0, -30.0), at(34.0, -100.0, -66.0), at(-10.0, -122.0, -64.0), at(-52.0, -128.0, -38.0), at(-78.0, -124.0, 4.0)];
    for (o, w) in [(0.0f32, 0.034f32), (0.012, 0.026)] {
        let path: Vec<Vec3> = (0..=18).map(|i| curve(&side, i as f32 / 18.0) + Vec3::Y * o).collect();
        b.band(&whole, &path, w * hs, 0.0050, 0.0030, m.tint(if o > 0.0 { 1.06 } else { 0.94 }));
    }
    b.stud(&whole, at(76.0, -48.0, -26.0), |q| {
        q.with(steel(0xd8b25a, 0.3));
        q.at(v3(0.0, 0.0, 0.010), Quat::from_rotation_x(PI * 0.5));
        q.lathe(&[(0.0, 0.0040), (0.0050, 0.0030), (0.0062, 0.0)], 10, false);
        q.pop();
    });
    let from = n + v3(-0.082 * k, -0.034, 0.086);
    b.ribbon(CHEST, from, v3(-0.10, -0.97, 0.16).normalize(), v3(1.0, 0.0, 0.25).normalize(), 0.34, (0.075, 0.130), 5, m, 0.8);
}
