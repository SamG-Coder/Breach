//! The Registrar. A cabinet of card-index drawers on two library ladders with wheels, arms made of
//! lamp joints in white sleeve protectors, and for a head the green lamp he reads by: under its
//! shade there is a moustache and a pince-nez, and nobody has ever seen more. Below his chest is a
//! counter with a shutter. While that is up he is open, and nothing he has is ever lost.
//!
//! Modelled in metres, standing, facing -Z. Heights on the cabinet are counted from its floor.

use super::shapes::*;
use super::*;
use crate::body::skin;
use crate::mesh::*;
use crate::rig::{turn as swing, L, R};
use crate::sdf::{pack_weights, Field};

pub(super) const S: f32 = 3.4;
pub(super) const ANKLE: f32 = 0.22;
const LEG_LEN: f32 = 2.04;
const ARM_LEN: f32 = 2.87;
/// Half the width and depth of the cabinet, how high its floor is when he stands, and its height.
const CW: f32 = 1.15;
const CD: f32 = 0.62;
const FLOOR: f32 = 2.34;
const TOP: f32 = 3.04;
/// The counter one can lean on, once he has sat down.
const COUNTER: f32 = 0.80;
/// How far he sinks to sit at it, which puts the counter at 1.10 m.
const SIT: f32 = 2.04;

const BASE: u8 = bone::COUNT as u8;
/// One joint for every drawer; the first six are the great ones that make a flight of steps.
const DRAWER: u8 = BASE;
const DRAWERS: usize = 88;
const SHUTTER: u8 = DRAWER + DRAWERS as u8;
const CLOSING: u8 = SHUTTER + 1;
const STAMP: u8 = SHUTTER + 2;
const FAN: u8 = SHUTTER + 3;
const SPECS: u8 = SHUTTER + 4;
const WHISKERS: u8 = SHUTTER + 5;
const PULL: u8 = SHUTTER + 6;
const WHEEL: u8 = SHUTTER + 7;
/// The four arms nobody sees until he is in a hurry: three joints each.
const MORE_ARMS: u8 = SHUTTER + 9;
/// Paper that has got away.
const SHEET: u8 = SHUTTER + 21;
pub(super) const SHEETS: usize = 30;
pub(super) const JOINTS: usize = DRAWERS + 21 + SHEETS;

mod n {
    use super::super::more::OWN;
    /// 0 the shutter is up, 1 it is down.
    pub const SHUTTER: usize = OWN;
    /// How many of the steps are out, counting from below; the counter is not one of them.
    pub const STEPS: usize = OWN + 1;
    /// The volley: 0.0 to 5.0, one drawer for every whole number.
    pub const VOLLEY: usize = OWN + 2;
    /// All of them at once, in a wave from below.
    pub const ALL: usize = OWN + 3;
    /// Fallen open, one here, one there.
    pub const LOOSE: usize = OWN + 4;
    /// A breath that runs over the front, in metres.
    pub const RIPPLE: usize = OWN + 5;
    /// Drawers opened and shut again by somebody who cannot find it.
    pub const BUSY: usize = OWN + 6;
    /// The other four arms: 0 folded away, 1 out.
    pub const SIX: usize = OWN + 7;
    /// The hand stamp: 0 in its place on top, 1 in his right hand.
    pub const STAMP: usize = OWN + 8;
    /// A hand of cards in the left one.
    pub const FAN: usize = OWN + 9;
    /// Knees out to both sides, as when he sits.
    pub const SPLAY: usize = OWN + 10;
    /// The bell on the counter, pressed down.
    pub const PRESSED: usize = OWN + 11;
    /// The pince-nez down his nose, in metres, and how far the moustache bristles.
    pub const SPECS: usize = OWN + 12;
    pub const BRISTLE: usize = OWN + 13;
    /// A longer neck, in metres.
    pub const NECK: usize = OWN + 14;
}

const FRONTS: [u32; 6] = [0x8a5934, 0x7d4f2d, 0x95633c, 0x744827, 0x865430, 0x9c6a42];
const CARCASS: u32 = 0x5a3620;
const SHADOW: u32 = 0x2b1910;
const TRIM: u32 = 0x6d4326;
const BRASS: u32 = 0xe6b450;
const CREAM: u32 = 0xf4e8ca;
const CARDS: [u32; 5] = [0xf6ecd2, 0xefe0bb, 0xf8f1de, 0xc9dde2, 0xf0c7b6];
const INK: u32 = 0x262436;
const TAPE: u32 = 0xd23a27;
const SHADE: u32 = 0x149a61;
const LEATHER: u32 = 0x2f6e52;
const LINEN: u32 = 0xf7f3ea;
const SKIN: u32 = 0xe9c6a4;
const BOOKS: [u32; 7] = [0x8f2f2a, 0x2f5a50, 0x35466f, 0x9b7434, 0x6b3a55, 0x5a6b3a, 0xb9a27a];

fn brass() -> Mat {
    metal(BRASS, 0.30)
}
fn steel() -> Mat {
    metal(0x9aa0ac, 0.35)
}

struct Drawer {
    /// Its middle, and its lower edge.
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// How deep the box is.
    long: f32,
}

/// Six steps, two more fists, and eighty for the letters A to Z.
fn drawers() -> &'static [Drawer] {
    static ALL: OnceLock<Vec<Drawer>> = OnceLock::new();
    ALL.get_or_init(|| {
        let big = |x: f32, y: f32| Drawer { x, y, w: 0.54, h: 0.32, long: 1.02 };
        let mut v = vec![big(0.54, 0.04), big(0.81, 1.04), big(0.54, 1.58), big(0.0, 2.06), big(-0.54, 2.54), big(-0.81, 3.06), big(0.0, 0.04), big(-0.54, 0.04)];
        let small = |x: f32, y: f32| Drawer { x, y, w: 0.27, h: 0.16, long: 0.62 };
        let taken = |v: &[Drawer], d: &Drawer| v.iter().any(|b| (b.x - d.x).abs() < (b.w + d.w) * 0.5 - 0.01 && d.y + d.h > b.y + 0.01 && d.y < b.y + b.h - 0.01);
        for y in (0..4).map(|r| 0.04 + 0.16 * r as f32).chain((0..8).map(|r| 1.58 + 0.16 * r as f32)) {
            for k in 0..8 {
                let d = small(-0.945 + 0.27 * k as f32, y);
                if !taken(&v[..8], &d) {
                    v.push(d);
                }
            }
        }
        for (x, y) in [(0.675, 0.875), (0.945, 0.875), (0.675, 1.375), (0.945, 1.375)] {
            v.push(small(x, y));
        }
        v.extend((0..4).map(|k| Drawer { w: 0.21, h: 0.145, ..small(-0.975, 0.87 + 0.15 * k as f32) }));
        assert_eq!(v.len(), DRAWERS);
        v
    })
}
/// Where the window over the counter is: from his left to his right, and from below.
const WINDOW: (f32, f32, f32, f32) = (-0.80, 0.86, 0.46, 1.42);
const LID: Vec3 = Vec3::new(-0.86, FLOOR + COUNTER, -CD - 0.27);
const STAMP_AT: Vec3 = Vec3::new(0.56, FLOOR + TOP + 0.02, -0.10);

/// How far a drawer is out, in metres.
fn out(i: usize, st: &Stand, time: f32) -> f32 {
    let d = &drawers()[i];
    let x = &st.more;
    let h = |k: i32| hash01(i as i32, k, 91);
    if i < 6 {
        // Out with a bang, and a little back again.
        let k = (x[n::STEPS] - i as f32).clamp(0.0, 1.0);
        let step = if k > 0.0 { 0.93 * ease_out_back(k).min(1.09) } else { 0.0 };
        if step > 0.0 {
            return step;
        }
    }
    if let Some(k) = VOLLEY.iter().position(|v| *v == i) {
        // It leans out, waits a moment, and comes.
        let u = x[n::VOLLEY] - k as f32;
        let go = 0.10 * smoothstep(-0.9, -0.6, u) + 1.52 * smoothstep(0.0, 0.22, u) * smoothstep(1.6, 0.9, u) - 0.10 * smoothstep(0.9, 1.6, u);
        if u > -0.9 && u < 1.6 {
            return go.max(0.0);
        }
    }
    let far = d.long * 0.84;
    let late = (d.y / TOP + 0.25 * h(1)) / 1.25;
    let all = far * smoothstep(0.0, 1.0, x[n::ALL] * 1.7 - late * 0.7) * (0.75 + 0.25 * h(2));
    let loose = far * 0.95 * smoothstep(0.0, 0.22, x[n::LOOSE] * 1.05 - h(3)) * (0.45 + 0.55 * h(4));
    let wave = (d.y * 1.7 + d.x * 0.8 - time * 1.5).sin().max(0.0).powi(3);
    let t = time * 1.6 + h(5) * 7.0;
    let busy = if hash01(i as i32, t.floor() as i32, 17) < x[n::BUSY] * 0.42 { far * smoothstep(0.0, 0.25, t.fract()) * smoothstep(1.0, 0.75, t.fract()) } else { 0.0 };
    all.max(loose).max(busy) + x[n::RIPPLE] * wave
}
/// Which drawers he strikes with, in this order: low, low, high, low, high.
const VOLLEY: [usize; 5] = [7, 0, 1, 6, 2];

fn rest() -> [Vec3; bone::COUNT] {
    use bone::*;
    let mut p = [Vec3::ZERO; COUNT];
    let mut set = |b: u8, x: f32, y: f32, z: f32| p[b as usize] = v(x, y, z);
    set(HIPS, 0.0, 2.30, 0.0);
    set(SPINE, 0.0, 2.34, 0.0);
    set(CHEST, 0.0, 2.60, 0.0);
    set(NECK, 0.0, FLOOR + TOP + 0.05, 0.08);
    set(HEAD, 0.0, 6.28, -0.26);
    set(MOUTH, 0.0, 6.0, -0.6);
    set(LIDS, 0.0, 6.1, -0.6);
    for s in [L, R] {
        let x = SIDE[s];
        set(CLAV[s], x * 0.6, 4.95, 0.0);
        set(ARM[s], x * 1.38, 4.95, -0.05);
        set(FORE[s], x * 1.38, 3.50, -0.05);
        set(HAND[s], x * 1.38, 2.08, -0.05);
        set(THIGH[s], x * 0.70, 2.26, 0.0);
        set(SHIN[s], x * 0.70, 1.24, 0.0);
        set(FOOT[s], x * 0.70, ANKLE, 0.0);
        set(TOE[s], x * 0.70, 0.02, -0.10);
    }
    p
}
/// Shoulders of the other four arms, on the back edge of the cabinet, and the lengths of their rods.
fn shoulder(i: usize) -> Vec3 {
    v(if i.is_multiple_of(2) { -1.20 } else { 1.20 }, FLOOR + if i < 2 { 2.35 } else { 1.30 }, CD - 0.02)
}
const ROD: f32 = 1.34;
const HEAD_AT: Vec3 = Vec3::new(0.0, 6.28, -0.26);
const PULL_AT: Vec3 = Vec3::new(-0.30, 6.22, -0.26);

fn hinges() -> Vec<(u8, Vec3)> {
    use bone::*;
    let mut h: Vec<(u8, Vec3)> = drawers().iter().map(|d| (CHEST, v(d.x, FLOOR + d.y + d.h * 0.5, -CD))).collect();
    h.extend([(CHEST, v(-0.17, FLOOR + WINDOW.1, -CD)), (CHEST, LID), (CHEST, STAMP_AT), (HAND[L], v(-1.38, 1.78, -0.10)), (HEAD, HEAD_AT), (HEAD, HEAD_AT), (HEAD, PULL_AT)]);
    h.extend([L, R].map(|s| (FOOT[s], v(SIDE[s] * 0.70, ANKLE, 0.0))));
    for i in 0..4 {
        h.extend((0..3).map(|k| (CHEST, shoulder(i) - Vec3::Y * ROD * k as f32)));
    }
    // While nothing has got away it is where it belongs: inside.
    h.extend([(CHEST, INSIDE); SHEETS]);
    h
}
const INSIDE: Vec3 = Vec3::new(0.0, FLOOR + 1.9, 0.0);

/// Ladders fold out to both sides when he sits, and still show their rungs.
pub(super) fn knee(st: &Stand, s: usize, ahead: Vec3) -> (Vec3, Vec3) {
    let k = st.more[n::SPLAY].clamp(0.0, 1.0);
    (ahead.lerp(v(SIDE[s] * 0.35, 1.0, 0.0), k), ahead.lerp(Vec3::NEG_Z, smoothstep(0.0, 0.5, k)))
}

/// How much paper gets away at a sound, and how fast.
pub(super) fn spills(sound: &str) -> Option<(usize, f32)> {
    Some(match sound {
        "paper" => (7, 2.6),
        "drawers" => (6, 2.0),
        "slam" => (9, 4.2),
        "cards" => (8, 13.0),
        "books" => (5, 3.4),
        "collapse" => (16, 3.0),
        _ => return None,
    })
}

pub(super) fn bones(st: &Stand, world: &Mat4, hung: &mut Hung, dt: f32, out_: &mut Vec<Mat4>) {
    use bone::*;
    let h = hinges();
    let at = |j: u8| h[(j - BASE) as usize].1 / S;
    let x = &st.more;
    let time = hung.time;

    // A longer neck: the head goes on along the line it already has.
    let more = out_[NECK as usize].transform_vector3(v(0.0, 1.0, -0.25)) * x[n::NECK] / S;
    out_[HEAD as usize] = Mat4::from_translation(more) * out_[HEAD as usize];

    let (chest, head) = (out_[CHEST as usize], out_[HEAD as usize]);
    let (left, right) = (out_[HAND[L] as usize], out_[HAND[R] as usize]);
    let slide = |on: &Mat4, d: Vec3| *on * Mat4::from_translation(d / S);
    let hinge = |on: &Mat4, at: Vec3, q: Quat| *on * Mat4::from_rotation_translation(q, at) * Mat4::from_translation(-at);

    for (i, d) in drawers().iter().enumerate() {
        let o = out(i, st, time);
        // The further out, the more it hangs. The great ones carry a man.
        let sag = if d.long > 1.0 { 0.0 } else { 0.30 * smoothstep(0.55, 1.0, o / d.long) + 0.10 * x[n::LOOSE] * hash01(i as i32, 6, 91) * (o / d.long) };
        // Fists come further than they are long: they are fists.
        let reach = Mat4::from_scale(v(1.0, 1.0, (o / (d.long * 0.94)).max(1.0)));
        let c = at(DRAWER + i as u8);
        out_.push(slide(&chest, Vec3::NEG_Z * o) * Mat4::from_rotation_translation(Quat::from_rotation_x(-sag), c) * reach * Mat4::from_translation(-c));
    }
    out_.push(slide(&chest, Vec3::Y * 0.58 * (1.0 - x[n::SHUTTER].clamp(0.0, 1.0))));
    out_.push(slide(&chest, Vec3::NEG_Y * 0.035 * x[n::PRESSED].clamp(0.0, 1.0)));
    // The stamp stands on his shoulder until he needs it, and then in his fist, head down.
    let c = at(STAMP);
    let palm = right * Mat4::from_translation((v(1.335, 1.72, -0.10) - STAMP_AT - Vec3::Y * 0.64) / S);
    let k = x[n::STAMP].clamp(0.0, 1.0);
    out_.push(if k <= 0.0 { chest } else { Mat4::from_rotation_translation(Quat::from_mat4(&chest).slerp(Quat::from_mat4(&palm), k), chest.transform_point3(c).lerp(palm.transform_point3(c), k)) * Mat4::from_translation(-c) });
    let c = at(FAN);
    out_.push(left * Mat4::from_translation(c) * Mat4::from_scale(Vec3::splat(x[n::FAN].clamp(0.001, 1.0))) * Mat4::from_translation(-c));
    out_.push(slide(&head, v(0.0, -x[n::SPECS], -0.35 * x[n::SPECS])));
    let puff = x[n::BRISTLE];
    let c = at(WHISKERS) + v(0.0, -0.335, -0.37) / S;
    out_.push(head * Mat4::from_translation(c) * Mat4::from_scale(v(1.0 + 0.10 * puff, 1.0 + 0.30 * puff, 1.0 + 0.18 * puff)) * Mat4::from_translation(-c));

    let (_, rot, _) = world.to_scale_rotation_translation();
    let size = world.x_axis.length() / S;
    let hook = head.transform_point3(at(PULL));
    let d = rot.inverse() * hung.bobs[0].step(world.transform_point3(hook), 0.34 * size, Vec3::ZERO, 1.2, dt);
    out_.push(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::NEG_Y, d), hook) * Mat4::from_translation(-at(PULL)));
    for s in [L, R] {
        out_.push(hinge(&out_[FOOT[s] as usize].clone(), at(WHEEL + s as u8), Quat::from_rotation_x(-hung.rolled / 0.21)));
    }

    // The other arms. Folded, they hang along the back like lamps nobody has unpacked.
    let six = x[n::SIX].clamp(0.0, 1.0);
    for i in 0..4usize {
        let e = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let t = time * 2.1 + i as f32 * 0.37;
        let spot = |k: i32| {
            let (a, c) = (hash01(i as i32, k, 41), hash01(i as i32, k, 43));
            v(e * lerp(0.25, 1.10, a), FLOOR + lerp(if i < 2 { 1.7 } else { 0.4 }, if i < 2 { 2.9 } else { 1.7 }, c), -CD - 0.42)
        };
        let busy = spot(t.floor() as i32).lerp(spot(t.floor() as i32 + 1), smoothstep(0.15, 0.65, t.fract())) - Vec3::Z * 0.30 * (smoothstep(0.15, 0.65, t.fract()) * PI).sin();
        let away = shoulder(i) + v(0.0, 0.0, 0.17);
        let target = away.lerp(busy, smoothstep(0.25, 1.0, six)) + v(e * 1.1, 0.25, 0.0) * (six * PI).sin();
        let pole = v(0.0, -1.0, 0.0).lerp(v(e * 1.0, 0.35, 0.10), smoothstep(0.0, 0.5, six)).normalize();
        let (elbow, end) = limb(shoulder(i), target, ROD, ROD, pole);
        let quill = (end - elbow).normalize();
        for (k, (p, d)) in [(shoulder(i), elbow - shoulder(i)), (elbow, end - elbow), (end, quill)].into_iter().enumerate() {
            out_.push(chest * Mat4::from_rotation_translation(swing(Vec3::NEG_Y, Vec3::Z, d, pole), p / S) * Mat4::from_translation(-at(MORE_ARMS + (i * 3 + k) as u8)));
        }
    }

    // Paper falls like paper: quickly, then not at all, then to the side.
    let (back, ground) = (world.inverse(), world.w_axis.y);
    for (i, s) in hung.sheets.iter_mut().enumerate() {
        if s.left <= 0.0 {
            out_.push(chest);
            continue;
        }
        s.left -= dt;
        if s.p.y > ground + 0.015 {
            let t = time * 3.1 + i as f32;
            let flutter = v((t * 1.3).sin(), 0.35 * (t * 2.1).sin(), (t * 1.1).cos()) * 2.6;
            let slow = if s.v.length() > 6.0 { 0.9 } else { 2.6 };
            s.v += (Vec3::NEG_Y * 4.2 + flutter - s.v * slow) * dt;
            s.p += s.v * dt;
            s.turn = (Quat::from_scaled_axis(s.spin * dt) * s.turn).normalize();
            s.spin *= 1.0 - 0.5 * dt;
            if s.p.y <= ground + 0.015 {
                // Down, and flat, with whatever side up it likes.
                s.p.y = ground + 0.012 + 0.0004 * i as f32;
                s.turn = Quat::from_rotation_y(i as f32 * 2.4);
            }
        }
        let big = S * size * smoothstep(0.0, 0.5, s.left);
        out_.push(back * Mat4::from_scale_rotation_translation(Vec3::splat(big.max(1e-3)), s.turn, s.p) * Mat4::from_translation(-at(SHEET + i as u8)));
    }
}

/// The lamp follows whoever moves.
pub(super) fn watch(st: &mut Stand, gaze: Vec2) {
    let k = 1.0 - st.more[DARK].clamp(0.0, 1.0);
    st.pose.head.y += gaze.x.clamp(-1.3, 1.3) * 0.75 * k;
    st.pose.head.x -= gaze.y.clamp(-0.9, 0.5) * 0.55 * k;
}

/// The places one can stand on while the drawers are out, from below: the first drawer, the
/// counter, and the other five. Middle of the edge in front, on the cabinet, and the joint.
fn step(i: usize) -> (u8, Vec3) {
    let i = i.min(6);
    if i == 1 {
        return (bone::CHEST, v(0.72, FLOOR + COUNTER, -CD - 0.48));
    }
    let k = if i == 0 { 0 } else { i - 1 };
    let d = &drawers()[k];
    (DRAWER + k as u8, v(d.x, FLOOR + d.y + d.h - 0.01, -CD))
}

pub(super) fn place(p: Place) -> (u8, Vec3) {
    use bone::*;
    match p {
        Place::Lamp | Place::Mouth => (HEAD, HEAD_AT + v(0.0, -0.18, -0.30)),
        Place::Closing | Place::Bell => (CLOSING, LID + Vec3::Y * 0.20),
        Place::Window => (CHEST, v(-0.17, FLOOR + 1.14, -CD - 0.05)),
        Place::Step(i) => step(i as usize),
        Place::Stamp => (STAMP, STAMP_AT),
        Place::Palm(s) => (HAND[(s & 1) as usize], v(SIDE[(s & 1) as usize] * 1.36, 1.72, -0.05)),
        _ => (CHEST, v(0.0, FLOOR + 1.6, -CD)),
    }
}
/// Somebody on one of the steps: he faces the way up, one hand on the front of the next drawer.
pub(super) fn grips(i: usize) -> [(u8, Vec3); 6] {
    let (j, edge) = step(i);
    // Behind the edge, where the box is full of cards.
    let feet = edge + v(0.0, 0.0, if i == 1 { 0.18 } else { 0.30 });
    let (nj, next) = if i >= 6 { (bone::HEAD, HEAD_AT + v(-0.40, -0.12, 0.0)) } else { step(i + 1) };
    let ahead = if i >= 6 { feet + Vec3::X } else { feet + v((next.x - edge.x).signum(), 0.0, 0.35) };
    let hand = |d: f32| if i >= 6 { HEAD_AT + v(-0.36, -0.10, d) } else { next + v(d, 0.03, 0.0) };
    [(nj, hand(0.15)), (nj, hand(-0.15)), (j, feet), (j, feet + Vec3::Y), (j, ahead), (j, edge + v(0.0, -0.20, -0.06))]
}
pub(super) fn light() -> ((u8, Vec3), f32, Vec3) {
    ((bone::HEAD, HEAD_AT + v(0.0, -0.65, -0.55)), 9.0, Vec3::new(1.0, 0.80, 0.46) * 4.2)
}

// ---------------------------------------------------------------- The body

pub(super) fn body() -> Body {
    let mut b = rigged(S, rest(), hinges());
    let mut g = Rng::new(74);
    let mut fine = vec![];
    for (joint, m, pen) in parts(&mut g) {
        fine.push((b.mesh.verts.len(), pen));
        b.mesh.append(m.finish().rigid(joint));
    }
    for x in &mut b.mesh.verts {
        x.v.pos = (Vec3::from(x.v.pos) / S).into();
    }
    neck(&mut b);
    // Hands are hands. Two of them are his own size, and four are a little smaller.
    let from = b.mesh.verts.len();
    fine.push((from, 1.0));
    let mut f = Field::default();
    for s in [L, R] {
        b.hand(&mut f, s, [0.30, 0.42][s], 0.0, 0);
        b.hand(&mut f, s, [0.30, 0.42][s], 0.0, 1);
    }
    let wrist = b.rig.rest[bone::HAND[R] as usize];
    b.wear(&f, 0.0066, 0.01, &move |p, _| {
        // Two fingers of the right hand have been in the ink since before the sky cracked.
        let (down, ahead) = (wrist.y - p.y, wrist.z - p.z);
        let stained = p.x > 0.0 && down > 0.112 + 0.010 * (p.z * 160.0).sin() && ahead > -0.012;
        if stained { crate::body::cloth(0x2b3160) } else { skin(SKIN) }
    });
    let own = SkinMesh { verts: b.mesh.verts[from..].to_vec(), idx: b.mesh.idx.iter().filter(|i| **i as usize >= from).map(|i| i - from as u32).collect(), ..Default::default() };
    for i in 0..4 {
        let s = if i % 2 == 0 { L } else { R };
        let mut m = SkinMesh::default();
        let mut to = vec![u32::MAX; own.verts.len()];
        let (w, end) = (b.rig.rest[bone::HAND[s] as usize], (shoulder(i) - Vec3::Y * 2.0 * ROD) / S);
        for t in own.idx.chunks_exact(3) {
            if own.verts[t[0] as usize].v.pos[0] * SIDE[s] < 0.0 {
                continue;
            }
            for k in t {
                let k = *k as usize;
                if to[k] == u32::MAX {
                    to[k] = m.verts.len() as u32;
                    let mut x = own.verts[k];
                    x.v.pos = (end + (Vec3::from(x.v.pos) - w) * 0.72).into();
                    (x.joints, x.weights) = ([MORE_ARMS + (i * 3 + 2) as u8, 0, 0, 0], [255, 0, 0, 0]);
                    m.verts.push(x);
                }
                m.idx.push(to[k]);
            }
        }
        b.mesh.append(m);
    }
    b.mesh.ink();
    for (from, pen) in fine {
        b.mesh.pen(from, pen);
    }
    b
}

/// The bendy part of the lamp, held by the cabinet, the neck and the head.
fn neck(b: &mut Body) {
    let line = [v(0.0, FLOOR + TOP - 0.02, 0.10), v(0.0, 5.72, 0.20), v(0.0, 6.12, 0.26), v(0.0, 6.52, 0.14), v(0.0, 6.70, -0.10), v(0.0, 6.62, -0.27)].map(|p| p / S);
    let n = 46;
    let p: Vec<Vec3> = (0..=n).map(|i| curve(&line, i as f32 / n as f32)).collect();
    let r: Vec<f32> = (0..=n).map(|i| if i % 2 == 0 { 0.062 } else { 0.046 } / S).collect();
    let mut m = Builder::new();
    m.with(brass()).tube(&p, &r, 10, 1.0, Vec3::X, true);
    let mut m = m.finish().rigid(bone::NECK);
    let (lo, hi) = (p[0].y, HEAD_AT.y / S);
    for x in &mut m.verts {
        let t = ((x.v.pos[1] - lo) / (hi - lo)).clamp(0.0, 1.0) + if x.v.pos[2] < 0.10 / S && x.v.pos[1] > hi { 1.0 } else { 0.0 };
        let (a, c) = (smoothstep(0.35, 0.0, t), smoothstep(0.45, 1.05, t));
        (x.joints, x.weights) = pack_weights(&[(bone::CHEST, a), (bone::NECK, 1.0 - a - c), (bone::HEAD, c)]);
    }
    b.mesh.append(m);
}

fn front(b: &mut Builder) {
    b.at(v(0.0, FLOOR, -CD), turn(PI));
}

fn parts(g: &mut Rng) -> Vec<(u8, Builder, f32)> {
    use bone::*;
    let mut out: Vec<(u8, Builder, f32)> = vec![];
    let mut one = |j: u8, pen: f32, f: &mut dyn FnMut(&mut Builder)| {
        let mut b = Builder::new();
        f(&mut b);
        out.push((j, b, pen));
    };
    one(CHEST, 1.0, &mut |b| carcass(b));
    one(CHEST, 0.5, &mut |b| flanks(b, g));
    one(CHEST, 0.7, &mut |b| ledgers(b, g));
    one(CHEST, 0.9, &mut |b| counter(b));
    one(CHEST, 0.0, &mut |b| signs(b));
    one(CHEST, 0.9, &mut |b| on_top(b, g));
    for (i, d) in drawers().iter().enumerate() {
        one(DRAWER + i as u8, if d.long > 1.0 { 0.9 } else { 0.55 }, &mut |b| drawer(b, g, d));
    }
    one(SHUTTER, 0.8, &mut |b| {
        front(b);
        for k in 0..8 {
            let y = WINDOW.1 - 0.01 + 0.0735 * k as f32;
            b.with(paint([0x3d6f5f, 0x376657][k % 2]));
            plate(b, &rect(-WINDOW.2 - 0.02, y, -WINDOW.0 + 0.02, y + 0.071), -0.030, 0.02, 0.012);
        }
        b.with(brass()).cube(v(0.17, WINDOW.1 + 0.012, -0.018), v(0.63, 0.018, 0.016), 0.005);
        b.cube(v(0.17, WINDOW.1 + 0.075, -0.015), v(0.10, 0.012, 0.020), 0.004);
        b.with(paint(CREAM));
        centred(b, "CLOSED", v(0.17, WINDOW.1 + 0.19, -0.026), 0.20, 0.036);
        b.pop();
    });
    one(CLOSING, 1.0, &mut |b| {
        b.at(LID, Quat::IDENTITY);
        b.with(paint(0x2a2730)).lathe(&[(0.0, 0.0), (0.185, 0.0), (0.190, 0.020), (0.165, 0.042), (0.0, 0.045)], 20, true);
        b.with(brass()).lathe(&rounded(&[(0.158, 0.050), (0.165, 0.062), (0.150, 0.115), (0.100, 0.165), (0.030, 0.185), (0.0, 0.187)], 14), 20, false);
        b.lathe(&rounded(&[(0.020, 0.185), (0.020, 0.205), (0.040, 0.215), (0.036, 0.235), (0.0, 0.242)], 8), 10, false);
        b.pop();
    });
    one(STAMP, 1.0, &mut |b| stamp(b));
    one(FAN, 0.8, &mut |b| {
        for i in 0..9 {
            let a = (i as f32 - 4.0) * 0.16;
            b.at(v(-1.38, 1.78, -0.10), Quat::from_rotation_y(PI * 0.5) * roll(a) * Quat::IDENTITY);
            b.with(paint(CARDS[i % 5])).cube(v(0.0, -0.38, 0.012 * (i as f32 - 4.0)), v(0.105, 0.15, 0.004), 0.0);
            b.with(paint(TAPE)).cube(v(0.0, -0.27, 0.012 * (i as f32 - 4.0)), v(0.106, 0.008, 0.0045), 0.0);
            b.pop();
        }
    });
    one(HEAD, 1.0, &mut |b| lamp(b));
    one(SPECS, 0.7, &mut |b| pince_nez(b));
    one(WHISKERS, 0.9, &mut |b| whiskers(b));
    one(PULL, 0.8, &mut |b| {
        b.with(brass());
        for i in 0..9 {
            b.at(PULL_AT - Vec3::Y * 0.036 * i as f32, Quat::IDENTITY);
            b.lathe(&[(0.0, -0.034), (0.011, -0.020), (0.011, -0.010), (0.0, 0.0)], 5, false);
            b.pop();
        }
        b.at(PULL_AT - Vec3::Y * 0.32, Quat::IDENTITY);
        b.lathe(&rounded(&[(0.0, -0.085), (0.030, -0.070), (0.026, -0.030), (0.010, 0.0), (0.0, 0.002)], 8), 8, false);
        b.pop();
    });
    for i in 0..SHEETS {
        one(SHEET + i as u8, 0.6, &mut |b| {
            b.at(INSIDE, Quat::IDENTITY);
            b.with(paint(CARDS[i % 5])).cube(Vec3::ZERO, v(0.125, 0.0035, 0.085), 0.0);
            b.with(paint(INK));
            for (k, l) in [(-0.040f32, 0.085f32), (-0.012, 0.060), (0.016, 0.075)] {
                b.quad(v(-0.095, 0.0042, k + 0.004), v(-0.095 + l * 2.0, 0.0042, k + 0.004), v(-0.095 + l * 2.0, 0.0042, k - 0.004), v(-0.095, 0.0042, k - 0.004));
            }
            b.with(paint(TAPE)).quad(v(-0.095, 0.0042, 0.060), v(0.095, 0.0042, 0.060), v(0.095, 0.0042, 0.054), v(-0.095, 0.0042, 0.054));
            b.pop();
        });
    }
    ladders(&mut one);
    arms(&mut one);
    out
}

/// The box that holds it all together: boards, mouldings, a window with a light in it.
fn carcass(b: &mut Builder) {
    front(b);
    let (x0, y0, x1, y1) = (-WINDOW.2, WINDOW.1, -WINDOW.0, WINDOW.3);
    b.with(paint(SHADOW));
    // The front round the window, seen between the drawers.
    for (a, c, d, e) in [(-CW, 0.0, CW, y0), (-CW, y0, x0, y1), (x1, y0, CW, y1), (-CW, y1, CW, TOP)] {
        b.quad(v(a, c, 0.0), v(d, c, 0.0), v(d, e, 0.0), v(a, e, 0.0));
    }
    // What is behind it while he is open: pigeonholes, paper, and a warm light.
    b.with(glow(0xffb84e, 1.35));
    b.quad(v(x0, y0, -0.40), v(x1, y0, -0.40), v(x1, y1, -0.40), v(x0, y1, -0.40));
    b.with(paint(0x7a4c2b));
    b.quad(v(x0, y0, 0.0), v(x1, y0, 0.0), v(x1, y0, -0.40), v(x0, y0, -0.40));
    b.quad(v(x0, y1, -0.40), v(x1, y1, -0.40), v(x1, y1, 0.0), v(x0, y1, 0.0));
    b.quad(v(x0, y0, 0.0), v(x0, y0, -0.40), v(x0, y1, -0.40), v(x0, y1, 0.0));
    b.quad(v(x1, y0, -0.40), v(x1, y0, 0.0), v(x1, y1, 0.0), v(x1, y1, -0.40));
    b.with(paint(0x50301b));
    for i in 1..7 {
        b.cube(v(lerp(x0, x1, i as f32 / 7.0), (y0 + y1) * 0.5, -0.30), v(0.009, 0.28, 0.09), 0.0);
    }
    for y in [1.03f32, 1.22] {
        b.cube(v((x0 + x1) * 0.5, y, -0.30), v(0.63, 0.009, 0.09), 0.0);
    }
    for i in 0..21 {
        let (c, r) = (i % 7, i / 7);
        let x = lerp(x0, x1, (c as f32 + 0.5) / 7.0);
        let y = [0.875, 1.04, 1.23][r];
        let h = 0.03 + 0.08 * hash01(i as i32, 2, 8);
        b.with(paint(CARDS[(i * 3) % 5]));
        b.at(v(x, y, -0.31), roll((hash01(i as i32, 3, 8) - 0.5) * 0.25));
        b.cube(v(0.0, h * 0.5, 0.0), v(0.062, h * 0.5, 0.05), 0.0);
        b.pop();
    }
    // A frame round the window.
    b.with(paint(TRIM).tint(1.15));
    for (c, h) in [(v((x0 + x1) * 0.5, y1 + 0.012, 0.030), v(0.68, 0.022, 0.030)), (v(x0 - 0.022, (y0 + y1) * 0.5, 0.030), v(0.024, 0.30, 0.030)), (v(x1 + 0.022, (y0 + y1) * 0.5, 0.030), v(0.024, 0.30, 0.030))] {
        b.cube(c, h, 0.010);
    }
    b.pop();
    // Floor, roof, sides and back.
    b.with(paint(CARCASS));
    b.cube(v(0.0, FLOOR + 0.010, 0.0), v(CW + 0.07, 0.045, CD + 0.07), 0.018);
    b.with(paint(TRIM)).cube(v(0.0, FLOOR - 0.065, 0.0), v(CW - 0.02, 0.040, CD - 0.02), 0.012);
    for (y, o, h) in [(TOP - 0.125f32, 0.030f32, 0.030f32), (TOP - 0.060, 0.070, 0.040), (TOP + 0.005, 0.125, 0.030)] {
        b.with(paint(if o > 0.05 { TRIM } else { CARCASS }).tint(1.0 + o)).cube(v(0.0, FLOOR + y, 0.0), v(CW + o, h, CD + o), 0.016);
    }
    b.with(paint(SHADOW));
    for e in [-1.0f32, 1.0] {
        b.at(v(e * CW, FLOOR, 0.0), turn(e * PI * 0.5));
        b.quad(v(-CD, 0.0, 0.0), v(CD, 0.0, 0.0), v(CD, TOP, 0.0), v(-CD, TOP, 0.0));
        b.pop();
    }
    b.quad(v(-CW, FLOOR, CD - 0.20), v(CW, FLOOR, CD - 0.20), v(CW, FLOOR + TOP, CD - 0.20), v(-CW, FLOOR + TOP, CD - 0.20));
    // Posts at the corners, shod and capped in brass.
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let p = v(sx * (CW + 0.005), FLOOR + 0.055, sz * (CD + 0.005));
            b.with(paint(TRIM).tint(1.1)).cube(p + Vec3::Y * 1.43, v(0.052, 1.43, 0.052), 0.016);
            b.with(brass());
            for y in [0.05f32, 2.80] {
                b.cube(p + Vec3::Y * y, v(0.060, 0.055, 0.060), 0.012);
            }
            for y in [1.0f32, 1.95] {
                b.cube(p + Vec3::Y * y, v(0.058, 0.014, 0.058), 0.005);
            }
        }
    }
}

/// The face of a drawer on the local XY plane: a panel, a card in a brass frame, a handle.
fn facing(b: &mut Builder, g: &mut Rng, x: f32, y: f32, w: f32, h: f32) {
    let great = w > 0.4;
    b.with(any(g, &FRONTS));
    plate(b, &rect(x - w * 0.5 + 0.006, y + 0.006, x + w * 0.5 - 0.006, y + h - 0.006), 0.036, 0.04, 0.012);
    if great {
        // A great one has a panel within the panel, and corners somebody has kicked before.
        b.with(any(g, &FRONTS).tint(1.12));
        plate(b, &rect(x - w * 0.5 + 0.045, y + 0.040, x + w * 0.5 - 0.045, y + h - 0.040), 0.046, 0.02, 0.012);
        b.with(brass());
        for (sx, sy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
            let c = Vec2::new(x + sx * (w * 0.5 - 0.034), y + 0.034 + sy * (h - 0.068));
            plate(b, &rect(c.x - 0.026, c.y - 0.026, c.x + 0.026, c.y + 0.026), 0.042, 0.02, 0.005);
        }
    }
    let (lw, lh) = if great { (0.105, 0.045) } else { (0.062, 0.031) };
    let ly = y + h - lh - if great { 0.062 } else { 0.022 };
    let z = if great { 0.054 } else { 0.044 };
    b.with(brass());
    plate(b, &rect(x - lw - 0.011, ly - lh - 0.011, x + lw + 0.011, ly + lh + 0.011), z, 0.015, 0.004);
    b.with(any(g, &[CREAM, 0xefe0bb, 0xfaf2dd]));
    b.quad(v(x - lw, ly - lh, z + 0.0015), v(x + lw, ly - lh, z + 0.0015), v(x + lw, ly + lh, z + 0.0015), v(x - lw, ly + lh, z + 0.0015));
    b.with(paint(INK));
    for (k, l) in [(0.30f32, g.range(0.45, 0.85)), (-0.28, g.range(0.3, 0.8))] {
        let (yy, t) = (ly + lh * k, lh * 0.11);
        b.quad(v(x - lw * 0.80, yy - t, z + 0.003), v(x - lw * 0.80 + lw * 1.6 * l, yy - t, z + 0.003), v(x - lw * 0.80 + lw * 1.6 * l, yy + t, z + 0.003), v(x - lw * 0.80, yy + t, z + 0.003));
    }
    b.with(brass());
    let (hy, hw, r) = if great { (y + 0.092, 0.105, 0.014) } else { (y + 0.036, 0.036, 0.008) };
    b.cube(v(x, hy, z + 0.030), v(hw, r, r), r * 0.4);
    for e in [-1.0f32, 1.0] {
        b.cube(v(x + e * hw * 0.82, hy, z + 0.010), v(r * 0.8, r * 0.8, 0.022), 0.0);
    }
}

/// A drawer with its box, and what is filed in it.
fn drawer(b: &mut Builder, g: &mut Rng, d: &Drawer) {
    front(b);
    let x = -d.x;
    facing(b, g, x, d.y, d.w, d.h);
    let great = d.long > 1.0;
    let (w, y0, y1) = (d.w * 0.5 - 0.018, d.y + 0.018, d.y + d.h - if great { 0.012 } else { 0.022 });
    let back = -d.long;
    let t = if great { 0.022 } else { 0.012 };
    b.with(paint(0xb98a57));
    // Outside and inside of the box, and its rim.
    b.quad(v(x - w, y0, back), v(x - w, y0, 0.0), v(x - w, y1, 0.0), v(x - w, y1, back));
    b.quad(v(x + w, y0, 0.0), v(x + w, y0, back), v(x + w, y1, back), v(x + w, y1, 0.0));
    b.quad(v(x - w, y0, back), v(x + w, y0, back), v(x + w, y0, 0.0), v(x - w, y0, 0.0));
    b.with(paint(0xd0a36b));
    for (a, c) in [(x - w, x - w + t), (x + w - t, x + w)] {
        b.quad(v(a, y1, 0.0), v(c, y1, 0.0), v(c, y1, back), v(a, y1, back));
    }
    b.with(paint(0x8a6238));
    b.quad(v(x - w + t, y0, 0.0), v(x - w + t, y0, back), v(x - w + t, y1, back), v(x - w + t, y1, 0.0));
    b.quad(v(x + w - t, y0, back), v(x + w - t, y0, 0.0), v(x + w - t, y1, 0.0), v(x + w - t, y1, back));
    let fill = if great { y1 - 0.006 } else { y1 - 0.030 };
    b.with(paint(0xd8c69c));
    b.quad(v(x - w + t, fill - 0.022, 0.0), v(x + w - t, fill - 0.022, 0.0), v(x + w - t, fill - 0.022, back), v(x - w + t, fill - 0.022, back));
    let m = if great { 26 } else { 9 };
    for i in 0..m {
        let z = lerp(-0.03, back + 0.04, i as f32 / (m - 1) as f32);
        let tab = i % 5 == 2;
        let (c, h) = if tab { (any(g, &[TAPE, 0x3f74a8, 0xe0a93a, 0x4f8f5a]), 0.020) } else { (any(g, &CARDS), g.range(-0.006, 0.004)) };
        let (a, e) = if tab { let k = g.range(-0.6, 0.4) * w; (x + k, x + k + w * 0.34) } else { (x - w + t + 0.004, x + w - t - 0.004) };
        let (lo, hi, lean) = (fill - 0.06, fill + if great { h.min(0.004) } else { h }, 0.012);
        b.with(c);
        b.quad(v(a, lo, z), v(e, lo, z), v(e, hi, z - lean), v(a, hi, z - lean));
        b.quad(v(e, lo, z - 0.010), v(a, lo, z - 0.010), v(a, hi, z - 0.010 - lean), v(e, hi, z - 0.010 - lean));
        b.quad(v(a, hi, z - lean), v(e, hi, z - lean), v(e, hi, z - 0.010 - lean), v(a, hi, z - 0.010 - lean));
    }
    if great {
        // Brass runners, for what is to carry a man.
        b.with(brass());
        for e in [-1.0f32, 1.0] {
            b.cube(v(x + e * (w + 0.004), (y0 + y1) * 0.5, back * 0.5), v(0.006, 0.018, -back * 0.5), 0.0);
        }
    }
    b.pop();
}

/// Both sides are full of drawers, too. Nobody has ever asked for one of those.
fn flanks(b: &mut Builder, g: &mut Rng) {
    for e in [-1.0f32, 1.0] {
        b.at(v(e * CW, FLOOR, 0.0), turn(e * PI * 0.5));
        for r in 0..18 {
            for c in 0..4 {
                facing(b, g, -0.4125 + 0.275 * c as f32, 0.06 + 0.158 * r as f32, 0.275, 0.158);
            }
        }
        b.pop();
    }
}

/// His back is a bookcase: the ledgers in which it says what is in the drawers.
fn ledgers(b: &mut Builder, g: &mut Rng) {
    b.at(v(0.0, FLOOR, CD), Quat::IDENTITY);
    for k in 0..7 {
        let y = 0.06 + 0.475 * k as f32;
        b.with(paint(TRIM)).cube(v(0.0, y, -0.09), v(CW - 0.02, 0.020, 0.10), 0.006);
        if k == 6 {
            continue;
        }
        let mut x = -CW + 0.07;
        while x < CW - 0.12 {
            let (w, h) = (g.range(0.045, 0.105), g.range(0.30, 0.41));
            if g.chance(0.06) {
                x += w * 1.4;
                continue;
            }
            let lean = if g.chance(0.10) { 0.10 } else { 0.0 };
            let c = any(g, &BOOKS);
            b.at(v(x + w * 0.5, y + 0.020, -0.10 + g.f() * 0.03), roll(-lean));
            b.with(c).cube(v(0.0, h * 0.5, 0.0), v(w * 0.5 - 0.003, h * 0.5, 0.075), 0.014);
            b.with(metal(0xe8c060, 0.4));
            for q in [0.16f32, 0.80] {
                b.cube(v(0.0, h * q, 0.002), v(w * 0.5 - 0.0015, 0.006, 0.0755), 0.0);
            }
            if w > 0.07 {
                b.with(paint(CREAM)).cube(v(0.0, h * 0.60, 0.002), v(w * 0.32, 0.036, 0.0765), 0.0);
            }
            b.pop();
            x += w + if lean > 0.0 { 0.035 } else { 0.002 };
        }
    }
    b.pop();
}

fn counter(b: &mut Builder) {
    front(b);
    b.with(paint(0x9a6538)).cube(v(0.0, COUNTER - 0.035, 0.265), v(CW + 0.09, 0.035, 0.275), 0.016);
    b.with(paint(TRIM)).cube(v(0.0, COUNTER - 0.088, 0.225), v(CW + 0.04, 0.022, 0.225), 0.010);
    // Leather let into the top, with a row of studs.
    b.with(paint(LEATHER)).cube(v(-0.10, COUNTER + 0.001, 0.27), v(0.60, 0.004, 0.185), 0.002);
    b.with(brass());
    for i in 0..13 {
        b.at(v(-0.68 + 0.0967 * i as f32, COUNTER + 0.004, 0.435), tip(-PI * 0.5));
        coin(b, v(0.0, 0.0, 0.006), 0.010, 0.006, 6);
        b.pop();
    }
    // Two brackets that look as if they were carved by somebody with time.
    for x in [-0.98f32, 0.98] {
        b.with(paint(TRIM).tint(1.1));
        b.tube(&[v(x, 0.44, 0.045), v(x, 0.50, 0.12), v(x, 0.62, 0.20), v(x, 0.68, 0.40)], &[0.030, 0.050, 0.055, 0.035], 8, 1.0, Vec3::X, true);
        b.at(v(x, 0.47, 0.085), roll(PI * 0.5));
        b.with(brass()).lathe(&[(0.0, -0.058), (0.030, -0.052), (0.030, 0.052), (0.0, 0.058)], 10, true);
        b.pop();
    }
    // An ink pad, a small stamp on it, and the roll from which one takes a number.
    b.with(paint(0x3a3a44)).cube(v(-0.44, COUNTER + 0.018, 0.30), v(0.105, 0.016, 0.075), 0.006);
    b.with(paint(TAPE)).cube(v(-0.44, COUNTER + 0.036, 0.30), v(0.090, 0.004, 0.060), 0.002);
    b.at(v(-0.16, COUNTER + 0.004, 0.25), turn(0.3));
    b.with(paint(0x5e2f1c)).lathe(&rounded(&[(0.0, 0.0), (0.045, 0.0), (0.045, 0.030), (0.016, 0.055), (0.018, 0.095), (0.034, 0.125), (0.0, 0.150)], 14), 10, false);
    b.pop();
    b.at(v(0.36, COUNTER + 0.075, 0.24), roll(PI * 0.5));
    b.with(paint(CREAM)).lathe(&[(0.0, -0.045), (0.070, -0.045), (0.070, 0.045), (0.0, 0.045)], 14, true);
    b.with(paint(TAPE)).lathe(&[(0.0, -0.047), (0.022, -0.047), (0.022, 0.047), (0.0, 0.047)], 10, true);
    b.pop();
    b.with(paint(CREAM)).quad(v(0.315, COUNTER + 0.075, 0.310), v(0.405, COUNTER + 0.075, 0.310), v(0.405, COUNTER + 0.140, 0.292), v(0.315, COUNTER + 0.140, 0.292));
    b.quad(v(0.315, COUNTER + 0.004, 0.42), v(0.405, COUNTER + 0.004, 0.42), v(0.405, COUNTER + 0.075, 0.310), v(0.315, COUNTER + 0.075, 0.310));
    // His name, on a brass bar.
    let bar: Vec<Vec3> = vec![v(-0.40, COUNTER, 0.515), v(0.24, COUNTER, 0.515), v(0.24, COUNTER + 0.085, 0.475), v(-0.40, COUNTER + 0.085, 0.475)];
    b.with(brass());
    slab(b, &bar, v(0.0, 0.40, 0.92).normalize(), 0.03, 0.006);
    b.pop();
}

fn signs(b: &mut Builder) {
    front(b);
    b.at(v(-0.08, COUNTER + 0.0425, 0.4965), tip(-0.435));
    b.with(paint(INK));
    centred(b, "REGISTRAR", v(0.0, -0.022, 0.0035), 0.050, 0.010);
    b.pop();
    // Over the window.
    b.with(paint(0x1f5c49)).quad(v(-0.36, 1.462, 0.012), v(0.70, 1.462, 0.012), v(0.70, 1.562, 0.012), v(-0.36, 1.562, 0.012));
    b.with(paint(CREAM));
    centred(b, "ENQUIRIES", v(0.17, 1.482, 0.014), 0.062, 0.013);
    // And on the edge of the counter, where the bell stands.
    b.with(paint(CREAM));
    centred(b, "RING TO CLOSE", v(0.86, COUNTER - 0.052, 0.5415), 0.036, 0.0075);
    b.pop();
}

/// On top: the box with the last of the great drawers, files in red tape, a collar and a tie.
fn on_top(b: &mut Builder, g: &mut Rng) {
    let y = FLOOR + TOP + 0.035;
    // The box, open to the front.
    let (x0, x1) = (-1.10, -0.52);
    b.with(paint(CARCASS).tint(1.1));
    b.cube(v((x0 + x1) * 0.5, y + 0.355, 0.0), v(0.315, 0.022, CD + 0.03), 0.010);
    for x in [x0, x1] {
        b.cube(v(x, y + 0.165, 0.0), v(0.018, 0.17, CD), 0.006);
    }
    b.with(paint(SHADOW));
    b.quad(v(x1, y, -CD), v(x0, y, -CD), v(x0, y + 0.34, -CD), v(x1, y + 0.34, -CD));
    b.with(paint(CARCASS));
    b.quad(v(x0, y, CD), v(x1, y, CD), v(x1, y + 0.34, CD), v(x0, y + 0.34, CD));
    // Files, most of them older than the town.
    let pile = |b: &mut Builder, g: &mut Rng, at: Vec3, count: usize, yaw: f32| {
        let mut h = 0.0;
        for i in 0..count {
            let t = g.range(0.030, 0.062);
            b.at(at + Vec3::Y * (h + t * 0.5), turn(yaw + g.s() * 0.16));
            let (w, d) = (g.range(0.19, 0.23), g.range(0.145, 0.17));
            b.with(any(g, &[0xe3c98e, 0xd7b877, 0xefe0bb, 0xc9a56a, 0xb7c4b0])).cube(Vec3::ZERO, v(w, t * 0.5 - 0.002, d), 0.004);
            b.with(paint(CREAM)).cube(v(0.006, 0.0, 0.0), v(w - 0.004, t * 0.32, d + 0.003), 0.0);
            if i % 2 == 0 {
                b.with(paint(TAPE));
                b.cube(Vec3::ZERO, v(0.014, t * 0.5 + 0.002, d + 0.006), 0.0);
                b.cube(Vec3::ZERO, v(w + 0.006, t * 0.5 + 0.002, 0.012), 0.0);
            }
            b.pop();
            h += t;
        }
        h
    };
    let h = pile(b, g, v(-0.80, y + 0.378, 0.18), 6, 0.2);
    pile(b, g, v(-0.76, y + 0.378, -0.26), 3, -0.3);
    pile(b, g, v(0.86, y, 0.30), 9, 0.1);
    pile(b, g, v(0.42, y, 0.40), 6, 0.5);
    b.with(paint(0xd8c090)).cylinder(v(-1.00, y + 0.378 + h + 0.04, 0.02), v(-0.55, y + 0.378 + h + 0.05, 0.30), 0.040, 0.040, 9, true);
    b.with(paint(TAPE)).cylinder(v(-0.80, y + 0.378 + h + 0.044, 0.143), v(-0.76, y + 0.378 + h + 0.045, 0.168), 0.044, 0.044, 9, true);
    // A white collar where the lamp comes out, as is right and proper.
    b.with(brass()).at(v(0.0, y - 0.01, 0.10), Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.155, 0.0), (0.150, 0.035), (0.085, 0.060), (0.0, 0.065)], 16, true);
    b.pop();
    for e in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..=8).map(|i| { let a = lerp(0.10, 2.75, i as f32 / 8.0); v(e * a.sin() * 0.225, 0.0, 0.10 - a.cos() * 0.225) }).collect();
        b.with(paint(LINEN));
        for w in line.windows(2) {
            let (p, q) = (w[0] + Vec3::Y * (y - 0.01), w[1] + Vec3::Y * (y - 0.01));
            let up = v(0.0, 0.205, 0.0);
            let out = (p + q) * 0.5 - v(0.0, y - 0.01, 0.10);
            let (p2, q2) = (p + up + out.normalize() * 0.018, q + up + out.normalize() * 0.018);
            let f = [[p, q, q2, p2], [q, p, p2, q2]];
            for c in f {
                b.quad(c[0], c[1], c[2], c[3]);
            }
        }
        // Its wing.
        let c = v(0.0, y + 0.19, -0.135);
        let pts = [c + v(e * 0.012, 0.0, -0.012), c + v(e * 0.150, 0.020, 0.030), c + v(e * 0.115, -0.150, -0.075)];
        let nn = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize();
        let nn = if nn.z > 0.0 { -nn } else { nn };
        let mut pts = pts.to_vec();
        if (pts[1] - pts[0]).cross(pts[2] - pts[0]).dot(nn) < 0.0 { pts.reverse() }
        slab(b, &pts, nn, 0.012, 0.004);
        // Half of the tie.
        b.with(paint(0x201d27));
        b.at(v(0.0, y + 0.015, -CD - 0.125), turn(PI));
        let k = |x: f32, yy: f32| Vec2::new(e * x, yy);
        let mut p = vec![k(0.03, -0.045), k(0.235, -0.115), k(0.255, 0.0), k(0.235, 0.115), k(0.03, 0.045)];
        if e < 0.0 { p.reverse() }
        plate(b, &p, 0.050, 0.07, 0.020);
        b.pop();
    }
    b.with(paint(0x2b2733)).cube(v(0.0, y + 0.015, -CD - 0.165), v(0.048, 0.055, 0.045), 0.018);
}

/// As big as a barrel. It says NO, and it has never run dry.
fn stamp(b: &mut Builder) {
    b.at(STAMP_AT, Quat::IDENTITY);
    b.with(paint(TAPE)).lathe(&[(0.0, 0.0), (0.275, 0.0), (0.285, 0.018), (0.285, 0.045)], 24, true);
    b.with(brass()).lathe(&[(0.285, 0.045), (0.312, 0.052), (0.312, 0.100), (0.292, 0.108)], 24, true);
    b.with(paint(0x6e3620)).lathe(&rounded(&[(0.292, 0.108), (0.290, 0.200), (0.225, 0.262), (0.110, 0.300), (0.080, 0.360), (0.078, 0.470), (0.105, 0.540), (0.158, 0.610), (0.170, 0.690), (0.120, 0.760), (0.0, 0.790)], 26), 20, false);
    b.with(brass()).lathe(&[(0.088, 0.345), (0.100, 0.352), (0.100, 0.385), (0.086, 0.392)], 16, true);
    // The word is on the underside, and of course the wrong way round.
    b.with(paint(CREAM)).at(v(0.0, -0.003, 0.0), tip(PI * 0.5));
    for (x, s) in [(-0.17f32, "N"), (0.03, "O")] {
        write(b, s, v(x, -0.09, 0.0), 0.20, 0.035);
    }
    b.pop();
    b.pop();
}

/// The lamp for a head.
fn lamp(b: &mut Builder) {
    b.at(HEAD_AT, tip(0.34));
    // The shade: green outside, and inside the colour of tea with milk.
    let shade = [(0.455f32, -0.115f32), (0.448, -0.060), (0.405, 0.050), (0.310, 0.165), (0.185, 0.250), (0.095, 0.290), (0.070, 0.300)];
    b.with(Mat::hex(SHADE, layer::NONE, 0.12));
    b.lathe(&rounded(&shade, 18), 32, false);
    let inside: Vec<(f32, f32)> = rounded(&shade, 14).into_iter().rev().map(|(r, y)| ((r - 0.014).max(0.0), y - 0.006)).collect();
    b.with(glow(0xffefc0, 1.5)).lathe(&inside, 28, false);
    b.with(brass());
    b.lathe(&[(0.442, -0.128), (0.468, -0.122), (0.468, -0.100), (0.448, -0.094)], 32, true);
    b.lathe(&rounded(&[(0.100, 0.285), (0.098, 0.325), (0.060, 0.345), (0.055, 0.395), (0.0, 0.400)], 10), 14, false);
    b.with(paint(0x3a2e28)).lathe(&[(0.0, 0.050), (0.055, 0.055), (0.060, 0.20), (0.0, 0.20)], 10, true);
    b.with(glow(0xfff8e2, 3.0)).at(v(0.0, 0.0, 0.0), Quat::IDENTITY);
    b.blob(2, |d| d * v(0.082, 0.090, 0.082));
    b.pop();
    // Pens where the ears would be: a red pencil, and a feather.
    b.at(v(0.445, 0.02, 0.02), tip(-0.20) * roll(0.10));
    b.with(paint(TAPE)).cylinder(v(0.0, 0.0, -0.20), v(0.0, 0.0, 0.24), 0.024, 0.024, 6, true);
    b.with(paint(0xe8c795)).cylinder(v(0.0, 0.0, -0.20), v(0.0, 0.0, -0.275), 0.024, 0.007, 6, false);
    b.with(paint(INK)).cylinder(v(0.0, 0.0, -0.275), v(0.0, 0.0, -0.300), 0.007, 0.001, 6, false);
    b.with(paint(0xf0a8a0)).cylinder(v(0.0, 0.0, 0.24), v(0.0, 0.0, 0.29), 0.024, 0.022, 6, true);
    b.pop();
    b.at(v(-0.445, 0.03, 0.0), tip(-0.35));
    b.with(paint(0xe9dcc0)).tube(&[v(0.0, 0.0, -0.24), v(0.0, 0.0, 0.0), v(0.0, 0.05, 0.42)], &[0.008, 0.013, 0.005], 6, 1.0, Vec3::Y, false);
    for i in 0..11 {
        let t = i as f32 / 10.0;
        for e in [-1.0f32, 1.0] {
            b.with(paint(if i % 3 == 0 { 0xe3e6ea } else { LINEN }));
            b.tuft(v(0.0, 0.006 + 0.05 * t * t, 0.04 + 0.34 * t), v(0.10, e * 0.75, 0.75), Vec3::X, 0.115 * (1.0 - 0.35 * t), 0.024, 0.0);
        }
    }
    b.pop();
    b.pop();
}

fn pince_nez(b: &mut Builder) {
    b.at(HEAD_AT + v(0.0, -0.150, -0.400), tip(-0.12));
    for e in [-1.0f32, 1.0] {
        let c = v(e * 0.142, 0.0, 0.0);
        let ring: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; c + v(a.sin() * 0.120, a.cos() * 0.120, 0.0) }).collect();
        b.with(brass()).tube(&ring, &[0.0150; 21], 6, 1.0, Vec3::Z, false);
        // Glass that has caught the light, on both sides.
        b.with(glow(0xd9f1ff, 1.3));
        for q in [turn(PI), Quat::IDENTITY] {
            b.at(c, q);
            coin(b, Vec3::ZERO, 0.115, 0.001, 20);
            b.pop();
        }
        b.with(glow(0xffffff, 2.2)).at(c + v(0.0, 0.0, -0.004), turn(PI) * roll(0.6));
        plate(b, &rect(-0.018, -0.075, 0.020, 0.082), 0.002, 0.001, 0.0);
        plate(b, &rect(0.040, -0.055, 0.056, 0.060), 0.002, 0.001, 0.0);
        b.pop();
    }
    b.with(brass()).tube(&[v(-0.030, 0.040, 0.0), v(-0.014, 0.078, -0.014), v(0.014, 0.078, -0.014), v(0.030, 0.040, 0.0)], &[0.013; 4], 6, 1.0, Vec3::Z, true);
    // The ribbon it is fastened to, in case it is ever surprised again.
    b.with(paint(0x201d27)).tube(&[v(0.26, 0.0, 0.0), v(0.35, -0.12, 0.08), v(0.41, 0.02, 0.22), v(0.42, 0.12, 0.34)], &[0.006; 4], 5, 1.0, Vec3::Z, false);
    b.pop();
}

fn whiskers(b: &mut Builder) {
    let c = HEAD_AT + v(0.0, -0.335, -0.385);
    for e in [-1.0f32, 1.0] {
        let line = [c + v(e * 0.012, 0.015, 0.0), c + v(e * 0.115, 0.012, -0.018), c + v(e * 0.235, -0.050, 0.010), c + v(e * 0.330, -0.120, 0.055), c + v(e * 0.385, -0.095, 0.095)];
        let r = [0.050f32, 0.078, 0.070, 0.038, 0.004];
        b.with(paint(LINEN));
        let p: Vec<Vec3> = (0..=14).map(|i| curve(&line, i as f32 / 14.0)).collect();
        let q: Vec<f32> = (0..=14).map(|i| { let f = i as f32 / 14.0 * 4.0; let k = (f as usize).min(3); lerp(r[k], r[k + 1], f - k as f32) }).collect();
        b.tube(&p, &q, 10, 0.86, Vec3::Z, true);
        for i in 0..17 {
            let t = 0.03 + 0.050 * i as f32;
            let (p, q) = (curve(&line, t), curve(&line, t + 0.04));
            let d = (q - p).normalize();
            let a = [-0.9f32, 0.1, 0.8, -0.3, 1.5][i % 5];
            let out = (Vec3::NEG_Z * a.cos() + d.cross(Vec3::NEG_Z).normalize() * a.sin() * e).normalize();
            b.with(paint([0xffffff, 0xdfe3ea, LINEN][i % 3]));
            b.tuft(p + out * 0.045, d + Vec3::NEG_Y * 0.25, out, 0.17 - 0.06 * t, 0.020, 0.10);
        }
    }
}

/// Two library ladders with brass at the knees, and wheels.
fn ladders(one: &mut dyn FnMut(u8, f32, &mut dyn FnMut(&mut Builder))) {
    use bone::*;
    let j = rest();
    one(HIPS, 1.0, &mut |b| {
        b.with(paint(TRIM)).cube(v(0.0, 2.225, 0.0), v(0.98, 0.060, 0.17), 0.016);
        b.with(brass()).at(v(0.0, 2.18, 0.0), Quat::IDENTITY);
        b.lathe(&[(0.0, -0.05), (0.20, -0.05), (0.25, 0.0), (0.25, 0.10)], 18, true);
        b.pop();
    });
    let rails = |b: &mut Builder, top: Vec3, end: Vec3, rungs: &[f32]| {
        for e in [-1.0f32, 1.0] {
            b.with(paint(0x9a6538)).cube((top + end) * 0.5 + Vec3::X * e * 0.170, v(0.030, (top.y - end.y) * 0.5, 0.052), 0.012);
        }
        for y in rungs {
            let c = top.lerp(end, *y);
            b.with(paint(0xb98249)).cylinder(c - Vec3::X * 0.165, c + Vec3::X * 0.165, 0.026, 0.026, 8, false);
            // Every rung is worn in the middle, on both ladders.
            b.with(brass()).cylinder(c - Vec3::X * 0.215, c - Vec3::X * 0.200, 0.022, 0.022, 7, true);
            b.cylinder(c + Vec3::X * 0.200, c + Vec3::X * 0.215, 0.022, 0.022, 7, true);
        }
    };
    let knob = |b: &mut Builder, c: Vec3, r: f32, w: f32| {
        b.at(c, roll(PI * 0.5));
        b.with(brass());
        b.lathe(&[(0.0, -w), (r * 0.55, -w), (r * 0.62, -w + 0.022), (r, -w + 0.030), (r, -w + 0.085), (r * 0.5, -w + 0.095)], 16, true);
        b.lathe(&[(r * 0.5, w - 0.095), (r, w - 0.085), (r, w - 0.030), (r * 0.62, w - 0.022), (r * 0.55, w), (0.0, w)], 16, true);
        b.with(steel()).lathe(&[(0.040, -w), (0.040, w)], 10, true);
        b.pop();
    };
    for s in [L, R] {
        let (t, n, f) = (j[THIGH[s] as usize], j[SHIN[s] as usize], j[FOOT[s] as usize]);
        one(THIGH[s], 1.0, &mut |b| {
            rails(b, t, n, &[0.24, 0.50, 0.76]);
            knob(b, t, 0.115, 0.275);
        });
        one(SHIN[s], 1.0, &mut |b| {
            rails(b, n, f + Vec3::Y * 0.20, &[0.20, 0.50, 0.80]);
            knob(b, n, 0.125, 0.285);
        });
        one(FOOT[s], 1.0, &mut |b| {
            b.with(brass());
            b.cube(f + Vec3::Y * 0.235, v(0.215, 0.028, 0.075), 0.010);
            for e in [-1.0f32, 1.0] {
                b.cube(f + v(e * 0.095, 0.115, 0.0), v(0.014, 0.125, 0.045), 0.005);
            }
            b.cylinder(f - Vec3::X * 0.13, f + Vec3::X * 0.13, 0.026, 0.026, 8, true);
            // The brake. He is a careful man.
            b.with(paint(TAPE)).cube(f + v(0.0, 0.205, -0.155), v(0.045, 0.012, 0.060), 0.005);
        });
        one(WHEEL + s as u8, 1.0, &mut |b| {
            b.at(f, roll(PI * 0.5));
            b.with(paint(0x2c2a31)).lathe(&rounded(&[(0.175, -0.040), (0.205, -0.032), (0.215, 0.0), (0.205, 0.032), (0.175, 0.040)], 10), 24, false);
            b.with(brass());
            for y in [-1.0f32, 1.0] {
                let mut p = vec![(0.150, y * 0.036), (0.182, y * 0.040)];
                if y > 0.0 { p.reverse() }
                b.lathe(&p, 24, true);
            }
            b.lathe(&[(0.150, 0.034), (0.150, -0.034)], 24, true);
            b.lathe(&[(0.0, -0.052), (0.045, -0.050), (0.052, 0.0), (0.045, 0.050), (0.0, 0.052)], 12, true);
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                b.cylinder(v(a.cos() * 0.045, 0.0, a.sin() * 0.045), v(a.cos() * 0.155, 0.0, a.sin() * 0.155), 0.013, 0.010, 6, false);
            }
            b.pop();
        });
    }
}

/// Lamp joints, springs, and white sleeve protectors over the lower half.
fn arms(one: &mut dyn FnMut(u8, f32, &mut dyn FnMut(&mut Builder))) {
    use bone::*;
    let j = rest();
    // Two rods, one spring, a nut at the top.
    let rods = |b: &mut Builder, a: Vec3, c: Vec3, k: f32| {
        for e in [-1.0f32, 1.0] {
            b.with(steel()).cylinder(a + v(0.0, -0.02, e * 0.075 * k), c + v(0.0, 0.02, e * 0.075 * k), 0.024 * k, 0.024 * k, 8, true);
        }
        let (lo, hi) = (a.lerp(c, 0.10), a.lerp(c, 0.44));
        let coil: Vec<Vec3> = (0..=66).map(|i| { let t = i as f32 / 66.0; let w = t * TAU * 11.0; lo.lerp(hi, t) + v(w.cos(), 0.0, w.sin()) * 0.034 * k }).collect();
        b.with(brass()).tube(&coil, &[0.0085 * k; 67], 4, 1.0, Vec3::Y, false);
    };
    let nut = |b: &mut Builder, c: Vec3, r: f32, w: f32| {
        b.at(c, roll(PI * 0.5));
        b.with(brass()).lathe(&[(0.0, -w), (r * 0.7, -w), (r, -w * 0.7), (r, w * 0.7), (r * 0.7, w), (0.0, w)], 16, true);
        b.with(paint(0x3a2e28)).lathe(&[(0.0, -w - 0.012), (r * 0.34, -w - 0.012), (r * 0.34, w + 0.012), (0.0, w + 0.012)], 6, true);
        b.pop();
    };
    for s in [L, R] {
        let x = SIDE[s];
        let (a, e, w) = (j[ARM[s] as usize], j[FORE[s] as usize], j[HAND[s] as usize]);
        one(CLAV[s], 1.0, &mut |b| {
            b.with(brass()).cylinder(v(x * (CW + 0.06), a.y, a.z), a - Vec3::X * x * 0.06, 0.055, 0.055, 10, true);
            b.cube(v(x * (CW + 0.075), a.y, a.z), v(0.022, 0.16, 0.13), 0.010);
        });
        one(ARM[s], 1.0, &mut |b| {
            nut(b, a, 0.150, 0.090);
            rods(b, a, e, 1.0);
        });
        one(FORE[s], 1.0, &mut |b| {
            nut(b, e, 0.125, 0.085);
            rods(b, e, w, 0.9);
            // Linen, gathered with elastic at both ends, and ironed.
            let l = |t: f32| e.y - (e.y - w.y) * t;
            b.at(v(e.x, 0.0, e.z), Quat::IDENTITY);
            let p: Vec<(f32, f32)> = [(0.070f32, 0.985f32), (0.112, 0.965), (0.098, 0.925), (0.150, 0.86), (0.186, 0.72), (0.192, 0.55), (0.178, 0.40), (0.150, 0.29), (0.108, 0.245), (0.126, 0.215), (0.075, 0.195)].map(|(r, t)| (r, l(t))).to_vec();
            b.with(paint(LINEN)).lathe(&rounded(&p, 30), 18, false);
            b.with(paint(INK));
            for t in [0.930f32, 0.245] {
                b.lathe(&[(0.100, l(t + 0.012)), (0.112, l(t + 0.008)), (0.112, l(t - 0.008)), (0.100, l(t - 0.012))], 16, true);
            }
            // Folds, and the blot he has never forgiven himself for.
            b.with(paint(0xd3d8e4));
            for i in 0..10 {
                let q = i as f32 / 10.0 * TAU + 0.3;
                let (t0, t1) = if i % 2 == 0 { (0.90, 0.74 - 0.03 * (i % 3) as f32) } else { (0.27, 0.42 + 0.03 * (i % 3) as f32) };
                let at = |t: f32, r: f32| v(q.cos() * r, l(t), q.sin() * r);
                b.tube(&[at(t0, 0.112), at((t0 + t1) * 0.5, 0.172), at(t1, 0.187)], &[0.010, 0.009, 0.001], 4, 0.5, v(q.cos(), 0.0, q.sin()), false);
            }
            if s == R {
                b.with(paint(0x2b3160));
                b.at(v(0.0, l(0.64), -0.191), turn(PI));
                coin(b, v(0.02, 0.0, 0.004), 0.045, 0.004, 11);
                coin(b, v(-0.035, -0.055, 0.004), 0.016, 0.004, 8);
                b.pop();
            }
            b.pop();
        });
        if s == L {
            // One rubber thimble, for turning pages.
            one(HAND[s], 1.0, &mut |b| {
                let k = S * 0.19;
                b.at(w + v(0.020, -0.60 * k, -0.105), tip(0.42) * roll(0.10));
                b.with(paint(0xb8432f));
                b.lathe(&rounded(&[(0.0, -0.105), (0.030, -0.098), (0.045, -0.060), (0.049, 0.0), (0.052, 0.050)], 9), 12, false);
                b.lathe(&[(0.046, 0.046), (0.058, 0.050), (0.058, 0.064), (0.046, 0.068)], 12, true);
                b.pop();
            });
        }
    }
    for i in 0..4usize {
        let a = shoulder(i);
        let c = a - Vec3::Y * ROD;
        let w = c - Vec3::Y * ROD;
        one(MORE_ARMS + (i * 3) as u8, 0.9, &mut |b| {
            nut(b, a, 0.105, 0.070);
            rods(b, a, c, 0.75);
        });
        one(MORE_ARMS + (i * 3 + 1) as u8, 0.9, &mut |b| {
            nut(b, c, 0.090, 0.064);
            rods(b, c, w, 0.70);
            b.at(v(w.x, w.y, w.z), Quat::IDENTITY);
            // Only cuffs: there was never enough linen for all of them.
            b.with(paint(LINEN)).lathe(&rounded(&[(0.050, 0.0), (0.088, 0.012), (0.080, 0.060), (0.100, 0.13), (0.098, 0.21), (0.070, 0.26), (0.050, 0.265)], 14), 12, false);
            b.pop();
        });
    }
}

// ---------------------------------------------------------------- What he does

fn rig() -> &'static Rig {
    static RIG: OnceLock<Rig> = OnceLock::new();
    RIG.get_or_init(|| rigged(S, rest(), vec![]).rig)
}

impl Stand {
    /// A wrist where it is in the picture, metres in front of his wheels, after everything about the body.
    fn wrist(mut self, s: usize, at: (f32, f32, f32), aim: (f32, f32, f32)) -> Stand {
        let r = rig();
        let k = r.solve(&self.pose);
        let (c, q) = (bone::CHEST as usize, k.rot[bone::CHEST as usize]);
        let base = k.pos[c] + q * (r.rest[bone::ARM[s] as usize] - r.rest[c]);
        self.pose.hand[s] = q.inverse() * (Vec3::from(at) / S - base) / r.arm_len();
        self.pose.aim[s] = q.inverse() * Vec3::from(aim).normalize();
        self
    }
    /// The same measured on the cabinet, whatever that is doing: x and height as on the drawers, and how far before its front.
    fn hand_on(self, s: usize, (x, y, off): (f32, f32, f32), aim: (f32, f32, f32)) -> Stand {
        let r = rig();
        let k = r.solve(&self.pose);
        let c = bone::CHEST as usize;
        let p = (k.pos[c] + k.rot[c] * (v(x, FLOOR + y, -CD - off) / S - r.rest[c])) * S;
        self.wrist(s, p.into(), (k.rot[c] * Vec3::from(aim)).into())
    }
    fn folded(self) -> Stand {
        self.hand_on(L, (-0.17, COUNTER + 0.10, 0.36), (0.55, 0.75, -0.35)).hand_on(R, (0.13, COUNTER + 0.15, 0.40), (-0.55, 0.75, -0.35)).elbow(L, (-1.0, -0.35, 0.35)).elbow(R, (1.0, -0.35, 0.35))
    }
}

/// On both ladders, his fingertips together.
fn upright() -> Stand {
    Stand::new(LEG_LEN, ARM_LEN)
        .sink(0.12)
        .feet((-0.74, 0.02), (0.74, -0.02))
        .elbow(L, (-1.0, -0.25, 0.45))
        .elbow(R, (1.0, -0.25, 0.45))
        .nod(0.22, 0.0, 0.0)
        .hand_on(L, (-0.13, 1.72, 0.62), (0.35, 0.90, -0.1))
        .hand_on(R, (0.13, 1.72, 0.62), (-0.35, 0.90, -0.1))
}

/// Sat down at his own counter, the ladders folded up beside him like the legs of a cricket.
fn seated() -> Stand {
    Stand::new(LEG_LEN, ARM_LEN)
        .sink(SIT)
        .feet((-2.12, 0.0), (2.12, 0.0))
        .toes(0.45, 0.45)
        .with(n::SPLAY, 1.0)
        .nod(0.20, 0.0, 0.0)
        .folded()
}

pub(super) fn idle(time: f32) -> Stand {
    let b = (time * 0.9).sin();
    let w = (time * 0.37).sin();
    let s = upright().sink(0.12 + 0.012 * b).shift(0.03 * w, 0.0).lean(0.0, 0.03 * w, 0.010 * w).nod(0.22 + 0.03 * b, 0.10 * (time * 0.23).sin(), 0.05 * w).with(n::RIPPLE, 0.055);
    let s = s.hand_on(L, (-0.13, 1.72 + 0.010 * b, 0.62), (0.35, 0.90, -0.1)).hand_on(R, (0.13, 1.72 + 0.010 * b, 0.62), (-0.35, 0.90, -0.1));
    // Now and then he puts his pince-nez straight.
    let t = (time * 0.105).fract() * 9.5;
    let k = smoothstep(0.2, 0.9, t) * smoothstep(2.3, 1.6, t);
    if k <= 0.0 {
        return s.with(n::SPECS, 0.035 * smoothstep(3.0, 9.4, t));
    }
    let up = s.hand_on(R, (0.16, 3.42, 0.42), (-0.6, 0.6, -0.5)).with(n::SPECS, 0.035 * smoothstep(1.35, 1.1, t));
    s.lerp(&up, k)
}

/// A man on stilts who has done it for a very long time.
pub(super) fn walk(phase: f32, speed: f32, time: f32) -> Stand {
    let go = smoothstep(0.02, 0.6, speed);
    let still = idle(time);
    if go <= 0.0 {
        return still;
    }
    let duty = 0.60;
    let travel = stride(REGISTRAR, speed) * duty;
    let a = phase * TAU;
    let sway = -(a - 0.9).sin();
    let mut s = upright().sink(0.24 + 0.04 * (a * 2.0 + 0.6).cos()).shift(0.12 * sway, 0.0).lean(0.05, 0.10 * a.cos(), 0.045 * sway).bend(0.0, -0.05 * a.cos(), -0.03 * sway).nod(0.16, -0.05 * a.cos(), -0.05 * sway).with(n::RIPPLE, 0.03);
    for k in [L, R] {
        let ph = (phase + 0.5 * k as f32).rem_euclid(1.0);
        let (z, up, heel) = if ph < duty {
            (lerp(-0.5, 0.5, ph / duty) * travel, 0.0, 0.0)
        } else {
            let t = (ph - duty) / (1.0 - duty);
            (lerp(0.5, -0.5, smoothstep(0.0, 1.0, t)) * travel, 0.34 * (t * PI).sin(), lerp(0.35, -0.25, t))
        };
        s = s.foot(k, SIDE[k] * 0.70, up, z, heel);
    }
    let w = 0.30 * a.cos();
    let s = s.hand_on(L, (-0.95, 1.05, 0.55 - w), (0.4, 0.5, -0.8)).hand_on(R, (0.95, 1.05, 0.55 + w), (-0.4, 0.5, -0.8));
    still.lerp(&s, go)
}

/// Sideways along the shelves: wheels across, leaning against the way he goes, one hand on the rail.
pub(super) fn rolling(side: f32, time: f32) -> Stand {
    let k = (side / 3.0).clamp(-1.0, 1.0);
    let e = if side < 0.0 { -1.0 } else { 1.0 };
    let rattle = (time * 23.0).sin() * 0.008 * k.abs();
    let s = upright().sink(0.20 + rattle).shift(-0.10 * k, 0.0).lean(0.0, 0.0, 0.11 * k).bend(0.0, 0.0, 0.05 * k).nod(0.20, -0.30 * k, -0.10 * k).feet((-0.52, 0.0), (0.52, 0.0)).toes(-PI * 0.5, PI * 0.5).with(n::RIPPLE, 0.09 * k.abs()).with(n::BUSY, 0.4 * k.abs());
    s.hand_on(if e > 0.0 { R } else { L }, (e * 1.75, 2.10, 0.35), (-e * 0.2, 0.9, -0.3)).hand_on(if e > 0.0 { L } else { R }, (-e * 0.55, 1.45, 0.65), (e * 0.5, 0.6, -0.6))
}

pub(super) fn clip(a: Act) -> Clip {
    let u = upright();
    let s = seated();
    match a {
        // His face to the shelf, his back to you.
        Act::Work => {
            let file = |l: (f32, f32, f32), r: (f32, f32, f32), nod: f32, side: f32| u.lean(0.04, 0.04 * side, 0.02 * side).nod(nod, 0.30 * side, 0.0).with(n::RIPPLE, 0.03).hand_on(L, l, (0.3, 0.8, -0.5)).hand_on(R, r, (-0.3, 0.8, -0.5));
            Clip::new(vec![
                key(0.0, file((-0.55, 2.60, 1.15), (0.50, 1.20, 0.70), 0.05, 0.5)), hold(0.9, file((-0.60, 2.75, 1.30), (0.45, 1.35, 0.80), 0.0, 0.6)), key(1.6, file((-0.35, 1.45, 0.75), (0.55, 2.10, 1.05), 0.25, -0.3)),
                hold(2.3, file((-0.30, 1.35, 0.70), (0.70, 2.45, 1.30), 0.10, -0.6)), key(3.1, file((-0.40, 1.90, 0.90), (0.30, 1.50, 0.75), 0.35, 0.0)), hold(3.7, file((-0.25, 1.55, 0.80), (0.20, 1.50, 0.75), 0.42, 0.0)), key(4.4, file((-0.55, 2.60, 1.15), (0.50, 1.20, 0.70), 0.05, 0.5)),
            ]).again().cues(vec![cue(0.9, "drawer", Place::Window, 0.0), cue(2.3, "drawer", Place::Window, 0.0), cue(3.4, "paper", Place::Window, 0.0)])
        }
        // First the lamp turns round. Then the rest of him does.
        Act::Notice => {
            let work = u.lean(0.04, 0.0, 0.0).nod(0.42, 0.0, 0.0).with(n::RIPPLE, 0.0).hand_on(L, (-0.25, 1.55, 0.80), (0.3, 0.8, -0.5)).hand_on(R, (0.20, 1.50, 0.75), (-0.3, 0.8, -0.5));
            let still = work.nod(0.10, 0.0, 0.10).with(n::NECK, 0.10);
            let round = still.nod(0.16, 2.75, 0.0).with(n::NECK, 0.80).with(n::BRISTLE, 0.3);
            let turning = u.nod(0.18, 1.30, 0.0).sink(0.20).foot(R, 0.80, 0.22, -0.20, 0.0).with(n::NECK, 0.45).with(n::RIPPLE, 0.06);
            let there = u.nod(0.30, 0.0, 0.0).shift(0.0, -0.10).lean(0.10, 0.0, 0.0).with(n::SPECS, 0.05).hand_on(L, (-0.13, 1.72, 0.62), (0.35, 0.90, -0.1)).hand_on(R, (0.16, 3.30, 0.45), (-0.6, 0.6, -0.5));
            Clip::new(vec![hold(0.0, work), hold(0.35, still), hold(1.05, round), key(1.65, turning), key(2.15, there), hold(2.45, there.with(n::SPECS, 0.0)), hold(3.0, u)]).turns(PI, 1.15, 2.05)
                .cues(vec![cue(0.30, "castor", Place::Ground, 0.0), cue(0.55, "creak", Place::Lamp, 0.0), cue(1.25, "castor", Place::Foot(0), 0.3), cue(1.90, "castor", Place::Foot(1), 0.3)])
        }
        Act::Hush => {
            let lift = u.shift(0.0, -0.14).lean(0.16, 0.0, 0.0).nod(0.26, 0.0, 0.06).with(n::NECK, 0.18).with(n::BRISTLE, 0.6).hand_on(L, (-0.70, 1.55, 1.05), (0.9, 0.2, 0.2)).hand_on(R, (0.06, 3.10, 0.78), (-0.15, 0.10, 1.0));
            Clip::new(vec![key(0.0, u), hold(0.45, lift), hold(0.70, lift.nod(0.34, 0.0, 0.06)), hold(1.45, lift.nod(0.30, 0.0, 0.06)), hold(1.95, u)]).tells(0.10).cues(vec![cue(0.42, "hush", Place::Lamp, 0.0)])
        }
        Act::Volley => {
            // Down he goes, elbows out, and one drawer after the other leans out before it comes.
            let w = |k: f32| s.lean(0.05, 0.0, 0.0).nod(0.34, 0.0, 0.0).with(n::BRISTLE, 0.7).with(n::VOLLEY, k).hand_on(L, (-1.75, 1.25, 0.55), (0.3, 0.5, -0.8)).hand_on(R, (1.75, 1.25, 0.55), (-0.3, 0.5, -0.8));
            let mut keys = vec![key(0.0, u.with(n::VOLLEY, -2.0)), hold(0.62, w(-2.0)), hold(0.80, w(-1.0))];
            // The number runs on evenly, a third of a second for each.
            keys.extend((0..=6).map(|i| key(1.12 + 0.32 * i as f32, w(i as f32).lean(0.05, if i % 2 == 0 { 0.06 } else { -0.06 }, 0.0))));
            keys.extend([hold(3.35, w(6.6)), hold(4.05, u.with(n::VOLLEY, 6.6))]);
            let mut c = Clip::new(keys).tells(0.45);
            for k in 0..5 {
                let t = 1.12 + 0.32 * k as f32;
                c = c.hit(t + 0.04, t + 0.14, Reach::Lane(2.5, 0.95), false);
                c.cues.extend([cue(t - 0.22, "creak", Place::Window, 0.0), cue(t + 0.05, "drawer", Place::Window, 0.0), cue(t + 0.06, "paper", Place::Window, 0.0)]);
            }
            c
        }
        Act::Stairs => {
            let w = |k: f32| s.lean(-0.02, 0.0, 0.0).nod(0.30, 0.30, 0.0).with(n::STEPS, k).with(n::NECK, 1.05).hand_on(L, (-1.80, 1.05, 0.30), (0.3, 0.5, -0.8)).hand_on(R, (1.85, 0.95, 0.25), (-0.3, 0.5, -0.8));
            let mut keys = vec![key(0.0, u), hold(0.62, w(0.0).lean(0.06, 0.0, 0.0).with(n::NECK, 0.1)), hold(0.85, w(0.0).lean(0.08, 0.0, 0.0).with(n::NECK, 0.1))];
            keys.extend((1..=6).map(|i| key(0.85 + 0.19 * i as f32, w(i as f32))));
            keys.extend([hold(2.15, w(6.0)), key(2.9, w(6.0).nod(0.34, 0.42, 0.10).with(n::SPECS, 0.05).with(n::BRISTLE, 0.4)), hold(4.40, w(6.0).nod(0.36, 0.40, 0.0).with(n::SPECS, 0.05)), key(4.62, w(0.0).with(n::NECK, 0.2)), hold(4.75, w(0.0).with(n::NECK, 0.0)), hold(5.45, u)]);
            let mut c = Clip::new(keys).tells(0.35).hit(0.90, 2.0, Reach::Lane(2.4, 1.1), false).opens(2.05, 4.40);
            c.cues.extend((0..6).map(|i| cue(0.90 + 0.19 * i as f32, "drawer", Place::Step(if i == 0 { 0 } else { i + 1 }), 0.0)));
            c.cues.extend([cue(1.0, "paper", Place::Step(3), 0.0), cue(4.55, "slam", Place::Window, 0.6)]);
            c
        }
        Act::Slam => {
            let wide = u.shift(0.0, 0.10).lean(-0.10, 0.0, 0.0).nod(0.10, 0.0, 0.0).with(n::ALL, 1.0).with(n::BRISTLE, 0.8).with(n::NECK, 0.20).hand_on(L, (-2.20, 2.55, 0.35), (0.2, 0.9, -0.3)).hand_on(R, (2.20, 2.55, 0.35), (-0.2, 0.9, -0.3));
            let shut = u.shift(0.0, -0.12).sink(0.30).lean(0.18, 0.0, 0.0).nod(0.30, 0.0, 0.0).with(n::ALL, 0.0).with(n::BRISTLE, 1.0).hand_on(L, (-1.15, 1.60, 0.35), (0.2, 0.8, -0.5)).hand_on(R, (1.15, 1.60, 0.35), (-0.2, 0.8, -0.5));
            Clip::new(vec![key(0.0, u), hold(0.85, wide), hold(1.10, wide.with(SHAKE, 0.012)), key(1.24, shut), hold(1.60, shut), hold(2.20, u)]).tells(0.15).hit(1.20, 1.30, Reach::Ring(0.0, 5.2), true)
                .cues(vec![cue(0.20, "drawers", Place::Window, 0.0), cue(1.22, "slam", Place::Window, 3.0), cue(1.24, "paper", Place::Window, 0.0)])
        }
        Act::Mark => {
            let grab = u.shift(0.0, 0.05).nod(0.10, -0.40, 0.0).hand_on(R, (0.95, 3.45, -0.35), (-0.9, 0.2, -0.1)).elbow(R, (1.0, 0.3, 0.6));
            let got = grab.with(n::STAMP, 1.0);
            let top = u.shift(0.0, 0.18).lean(-0.10, -0.12, 0.0).bend(-0.03, 0.0, 0.0).nod(0.20, 0.06, 0.0).with(n::STAMP, 1.0).with(n::BRISTLE, 0.6).with(n::RIPPLE, 0.05).wrist(R, (1.15, 6.55, -0.85), (0.0, 0.25, -1.0)).elbow(R, (1.0, 0.0, 0.5)).hand_on(L, (-1.30, 1.70, 0.90), (0.4, 0.6, -0.6));
            let mid = top.shift(0.0, -0.10).lean(0.12, 0.04, 0.0).wrist(R, (0.75, 5.10, -2.55), (0.0, -0.55, -0.85));
            let end = u.shift(0.0, -0.34).sink(1.05).feet((-0.80, 0.55), (0.86, -0.40)).lean(0.48, 0.05, 0.0).bend(0.10, 0.0, 0.0).nod(-0.22, 0.0, 0.0).with(n::STAMP, 1.0).with(n::SPLAY, 0.35).wrist(R, (0.25, 1.08, -2.62), (0.0, -1.0, -0.05)).hand_on(L, (-1.65, 1.90, 0.60), (0.4, 0.6, -0.6));
            let back = u.nod(0.10, -0.40, 0.0).with(n::STAMP, 1.0).hand_on(R, (0.95, 3.45, -0.35), (-0.9, 0.2, -0.1)).elbow(R, (1.0, 0.3, 0.6));
            Clip::new(vec![key(0.0, u), hold(0.46, grab), hold(0.54, got), hold(1.12, top), hold(1.24, top.with(SHAKE, 0.008)), key(1.42, mid), key(1.54, end), hold(2.15, end), key(2.85, back), hold(2.95, back.with(n::STAMP, 0.0)), hold(3.45, u)]).tells(0.50)
                .hit(1.50, 1.60, Reach::Ring(2.75, 1.9), false).opens(1.65, 2.35)
                .cues(vec![cue(0.50, "wood", Place::Stamp, 0.0), cue(1.40, "swing", Place::Stamp, 0.0), cue(1.54, "stamp", Place::Stamp, 2.4), cue(2.92, "wood", Place::Stamp, 0.0)])
        }
        Act::Shelf => {
            let wind = u.sink(0.95).shift(0.10, 0.10).feet((-0.95, -0.10), (0.95, 0.25)).lean(0.24, -0.30, 0.0).bend(0.04, -0.30, 0.0).nod(0.05, 0.50, 0.0).with(n::SPLAY, 0.3).with(n::BRISTLE, 0.4).wrist(R, (3.05, 1.30, 0.30), (0.0, -0.1, -1.0)).hand_on(L, (-0.90, 1.30, 0.75), (0.4, 0.6, -0.6));
            let mid = wind.shift(0.0, -0.15).lean(0.32, 0.0, 0.0).bend(0.06, 0.05, 0.0).nod(-0.05, 0.0, 0.0).wrist(R, (1.05, 0.72, -2.65), (-1.0, 0.0, -0.3));
            let end = wind.shift(-0.10, -0.10).lean(0.26, 0.32, 0.0).bend(0.04, 0.34, 0.0).nod(0.0, -0.50, 0.0).wrist(R, (-1.65, 0.95, -2.15), (-0.5, 0.0, 0.9)).hand_on(L, (-1.60, 1.80, 0.20), (0.4, 0.6, -0.6));
            Clip::new(vec![key(0.0, u), hold(0.78, wind), hold(0.90, wind), key(1.10, mid), key(1.28, end), hold(1.65, end), hold(2.45, u)]).tells(0.20).hit(0.98, 1.24, Reach::Arc(0.8, 4.4, 1.5), true)
                .cues(vec![cue(0.95, "swing", Place::Palm(1), 0.0), cue(1.06, "books", Place::Palm(1), 1.2)])
        }
        Act::Cards => {
            // Takes a handful out of the air, it seems, and deals.
            let take = u.lean(0.06, 0.10, 0.0).nod(0.40, 0.0, 0.0).with(n::RIPPLE, 0.10).with(n::BUSY, 0.6).hand_on(L, (-0.35, 1.90, 0.62), (0.4, 0.5, -0.7)).hand_on(R, (0.30, 1.90, 0.62), (-0.4, 0.5, -0.7));
            let back = |side: f32| u.shift(0.0, 0.10).lean(-0.05, 0.20 * side, 0.0).bend(0.0, 0.22 * side, 0.0).nod(0.20, -0.36 * side, 0.0).with(n::FAN, 1.0).with(n::RIPPLE, 0.06).wrist(L, (-1.80, 5.20, -0.60), (0.2, 0.6, 0.8)).hand_on(R, (0.70, 1.70, 0.90), (-0.4, 0.6, -0.6));
            let fling = |side: f32| u.shift(0.0, -0.16).lean(0.14, -0.22 * side, 0.0).bend(0.05, -0.26 * side, 0.0).nod(0.16, 0.42 * side, 0.0).with(n::FAN, 0.6).with(n::RIPPLE, 0.06).wrist(L, (0.70, 3.55, -2.85), (0.9, 0.1, -0.4)).hand_on(R, (0.95, 1.55, 0.50), (-0.4, 0.6, -0.6));
            let mut c = Clip::new(vec![key(0.0, u), hold(0.42, take), hold(0.86, back(1.0)), key(1.02, fling(1.0)), hold(1.34, back(0.8)), key(1.50, fling(0.8)), hold(1.82, back(1.0)), key(1.98, fling(1.1)), hold(2.30, fling(1.1).with(n::FAN, 0.0)), hold(2.95, u)]).tells(0.30);
            for t in [0.98f32, 1.46, 1.94] {
                c = c.hit(t, t + 0.10, Reach::Arc(1.0, 14.0, 0.5), false);
                c.cues.push(cue(t, "cards", Place::Palm(0), 0.0));
            }
            c
        }
        Act::LookUp => {
            // One thing at a time. The bell stands right beside him.
            let read = |k: f32, y: f32| s.lean(0.07, 0.10, 0.0).nod(0.62 + 0.05 * k, 0.16 + 0.10 * k, 0.05).with(n::NECK, 0.12).with(n::SPECS, 0.05).with(n::STEPS, 0.0).with(n::RIPPLE, 0.02).hand_on(L, (-0.42, y, 0.52), (0.4, 0.4, -0.8)).hand_on(R, (0.20 + 0.10 * k, y + 0.08, 0.60), (-0.5, 0.4, -0.7));
            let hm = read(0.0, 1.05).nod(0.30, -0.30, 0.10).with(n::BUSY, 0.25);
            Clip::new(vec![key(0.0, u), hold(0.85, read(0.0, 1.00)), key(1.35, read(1.0, 1.05)), key(1.85, read(-1.0, 1.00)), hold(2.45, hm), key(2.95, read(1.0, 1.02)), key(3.45, read(-1.0, 1.05)), hold(4.30, read(0.0, 1.00)), hold(5.10, u)]).opens(0.85, 4.35)
                .cues(vec![cue(0.80, "castor", Place::Ground, 0.8), cue(1.30, "paper", Place::Window, 0.0), cue(2.40, "drawer", Place::Window, 0.0), cue(3.40, "paper", Place::Window, 0.0)])
        }
        Act::Search => {
            let w = |k: f32, t: f32| s.lean(0.05, 0.12 * k, 0.03 * k).nod(0.45, 0.60 * k, 0.0).with(n::SIX, 1.0).with(n::BUSY, 1.0).with(n::NECK, 0.20).with(n::BRISTLE, 0.5).with(n::RIPPLE, 0.05).hand_on(L, (-0.55, 1.75 + t, 0.55), (0.4, 0.6, -0.6)).hand_on(R, (0.55, 1.75 - t, 0.55), (-0.4, 0.6, -0.6));
            Clip::new(vec![key(0.0, u), hold(0.70, s.with(n::BUSY, 0.4)), key(1.15, w(0.0, 0.0)), key(1.7, w(1.0, 0.5)), key(2.3, w(-1.0, -0.4)), key(2.9, w(0.8, 0.6)), key(3.5, w(-0.8, -0.5)), key(4.1, w(0.4, 0.3)), hold(4.70, w(0.0, 0.0)), key(5.20, s), hold(5.80, u)]).opens(1.1, 4.8)
                .cues((0..9).map(|i| cue(1.0 + 0.42 * i as f32, if i % 3 == 2 { "paper" } else { "drawer" }, Place::Window, 0.0)).collect())
        }
        Act::Open => {
            let pull = |k: f32, y: f32| s.with(n::SHUTTER, k).nod(0.42, -0.10, 0.0).hand_on(R, (0.05, y, 0.12), (-0.8, 0.4, -0.2)).hand_on(L, (-0.75, 0.92, 0.36), (0.5, 0.7, -0.3));
            Clip::new(vec![hold(0.0, s.with(n::SHUTTER, 1.0)), hold(0.45, pull(1.0, 0.90)), key(0.80, pull(0.0, 1.42)), hold(1.00, pull(0.0, 1.42)), hold(1.70, s.nod(0.30, 0.0, 0.0))]).cues(vec![cue(0.48, "shutter", Place::Window, 0.0), cue(0.82, "clank", Place::Window, 0.0)])
        }
        Act::Close => {
            // Somebody has rung. He looks at the bell, at whoever rang it, and at the hour.
            let jump = s.with(n::PRESSED, 1.0).lean(-0.05, 0.0, 0.0).nod(0.05, 0.40, 0.12).with(n::NECK, 0.62).with(n::BRISTLE, 1.0).with(n::SPECS, 0.06).with(n::LOOSE, 0.10).hand_on(L, (-0.85, 1.30, 0.75), (0.5, 0.7, -0.3)).hand_on(R, (0.70, 1.35, 0.80), (-0.5, 0.7, -0.3));
            let look = s.nod(0.55, 0.62, 0.0).with(n::NECK, 0.15).with(n::BRISTLE, 0.6).with(n::SPECS, 0.06);
            let bang = s.lean(0.05, 0.0, 0.0).nod(0.30, 0.0, 0.0).with(n::SHUTTER, 1.0).with(n::BRISTLE, 1.0).with(n::ALL, 0.12);
            let shut = s.nod(0.24, 0.0, 0.06).with(n::SHUTTER, 1.0).with(n::BRISTLE, 0.3);
            Clip::new(vec![key(0.0, s), hold(0.18, jump), hold(0.75, look), hold(1.10, look), key(1.32, bang), hold(1.55, bang.with(n::ALL, 0.0)), hold(2.60, shut)]).opens(1.40, 2.60)
                .cues(vec![cue(0.02, "desk_bell", Place::Closing, 0.0), cue(1.12, "shutter", Place::Window, 0.0), cue(1.32, "slam", Place::Window, 0.5), cue(1.60, "closing_time", Place::Lamp, 0.0)])
        }
        // He listens. He has all the time in the world, and he lets one feel it.
        Act::Complaint => {
            let w = |tilt: f32, nod: f32, tap: f32| s.nod(nod, 0.05, tilt).with(n::RIPPLE, 0.015).hand_on(R, (0.13, COUNTER + 0.15 + tap, 0.40), (-0.55, 0.75, -0.35));
            Clip::new(vec![key(0.0, w(0.05, 0.26, 0.0)), key(1.6, w(0.10, 0.34, 0.0)), key(3.0, w(0.10, 0.30, 0.0)), key(3.16, w(0.10, 0.30, 0.045)), key(3.32, w(0.10, 0.30, 0.0)), key(3.48, w(0.10, 0.30, 0.045)), key(3.64, w(0.10, 0.30, 0.0)), key(5.0, w(-0.04, 0.42, 0.0)), key(6.0, w(0.05, 0.26, 0.0))]).again()
                .opens(0.0, 6.0).cues(vec![cue(3.32, "tap", Place::Closing, 0.0), cue(3.64, "tap", Place::Closing, 0.0)])
        }
        Act::Night => {
            let sum = s.nod(0.34, 0.0, 0.0).with(n::SHUTTER, 1.0);
            let reach = sum.nod(0.20, 0.10, 0.05).hand_on(L, (-0.30, 3.05, 0.02), (0.3, 0.1, -0.9));
            let pull = reach.nod(0.24, 0.10, 0.05).hand_on(L, (-0.30, 2.90, 0.02), (0.3, 0.1, -0.9));
            Clip::new(vec![key(0.0, u), hold(0.95, s), key(1.25, s.with(n::SHUTTER, 0.0)), hold(1.55, sum), hold(2.25, reach), hold(2.42, pull), key(2.46, pull.with(DARK, 1.0)), key(3.10, sum.with(DARK, 1.0).nod(0.50, 0.0, 0.0)), hold(3.60, sum.with(DARK, 1.0).nod(0.56, 0.0, 0.05))])
                .cues(vec![cue(0.90, "castor", Place::Ground, 0.8), cue(1.28, "shutter", Place::Window, 0.0), cue(2.42, "click", Place::Lamp, 0.0)])
        }
        Act::Stagger => {
            let hit = u.shift(0.0, 0.34).sink(0.20).feet((-0.80, 0.25), (0.90, 0.45)).lean(-0.17, 0.05, 0.05).nod(-0.15, 0.10, 0.10).with(n::LOOSE, 0.30).with(n::SPECS, 0.10).with(n::BRISTLE, 1.0).with(n::NECK, 0.45).hand_on(L, (-2.10, 2.70, 0.85), (0.3, 0.9, 0.0)).hand_on(R, (2.10, 2.55, 0.85), (-0.3, 0.9, 0.0));
            let sag = u.shift(0.0, 0.18).sink(0.55).feet((-0.80, 0.25), (0.90, 0.45)).lean(0.14, 0.0, -0.04).nod(0.60, 0.0, -0.10).with(n::LOOSE, 0.62).with(n::SPECS, 0.08).hand_on(L, (-1.10, 0.75, 0.75), (0.4, 0.3, -0.8)).hand_on(R, (1.20, 0.85, 0.70), (-0.4, 0.3, -0.8));
            Clip::new(vec![key(0.0, u), hold(0.14, hit), key(0.55, sag), hold(1.45, sag), key(1.75, u.sink(0.25).with(n::LOOSE, 0.15)), hold(2.15, u)]).cues(vec![cue(0.05, "wood", Place::Window, 0.3), cue(0.20, "drawers", Place::Window, 0.0), cue(0.30, "paper", Place::Window, 0.0), cue(1.75, "slam", Place::Window, 0.0)])
        }
        Act::Breach => {
            let w = |k: f32| s.sink(SIT - 0.04).shift(0.0, 0.10).lean(-0.11, 0.0, 0.06).nod(1.55 + 0.08 * k, 0.25, -0.16).with(n::LOOSE, 1.0).with(n::SHUTTER, 0.45).with(n::SPECS, 0.12).with(n::NECK, 0.10).hand_on(L, (-1.70, 0.25, 0.70), (0.3, 0.0, -0.9)).hand_on(R, (1.75, 0.30, 0.60), (-0.3, 0.0, -0.9));
            let hit = u.shift(0.0, 0.36).sink(0.30).lean(-0.22, 0.0, -0.05).nod(-0.30, 0.0, 0.10).with(n::LOOSE, 0.5).with(n::SPECS, 0.10).with(n::BRISTLE, 1.0).hand_on(L, (-2.10, 2.90, 0.70), (0.3, 0.9, 0.0)).hand_on(R, (2.10, 2.80, 0.70), (-0.3, 0.9, 0.0));
            Clip::new(vec![key(0.0, u), hold(0.22, hit), key(0.70, w(1.0)), key(1.50, w(-1.0)), key(2.40, w(1.0)), hold(3.30, w(0.0)), key(3.55, s.with(n::ALL, 0.05)), hold(4.30, u)]).opens(0.60, 3.40)
                .cues(vec![cue(0.10, "drawers", Place::Window, 0.0), cue(0.30, "paper", Place::Window, 0.0), cue(0.66, "crash", Place::Ground, 2.4), cue(3.52, "slam", Place::Window, 0.5)])
        }
        Act::Fall => {
            let w = wreck(0.0);
            let hit = u.shift(0.05, 0.30).sink(0.25).lean(-0.16, 0.0, 0.08).nod(-0.25, 0.0, 0.12).with(n::LOOSE, 0.35).with(n::SPECS, 0.10).with(n::BRISTLE, 1.0).hand_on(L, (-2.10, 2.90, 0.70), (0.3, 0.9, 0.0)).hand_on(R, (1.90, 3.10, 0.80), (-0.3, 0.9, 0.0));
            // He still tries to hold them shut.
            let hold_on = u.shift(0.0, 0.05).sink(0.55).lean(0.20, 0.0, -0.04).nod(0.62, 0.10, 0.0).with(n::LOOSE, 0.45).with(n::SPECS, 0.06).hand_on(L, (-0.62, 1.95, 0.42), (0.5, 0.8, -0.1)).hand_on(R, (0.55, 2.35, 0.42), (-0.5, 0.8, -0.1));
            Clip::new(vec![key(0.0, u), hold(0.28, hit), hold(0.95, hold_on), hold(1.15, hold_on.with(n::LOOSE, 0.55)), key(1.75, w.with(DARK, 0.0).with(n::LOOSE, 0.85)), hold(1.95, w.sink(SIT - 0.06).with(DARK, 0.0)), hold(3.20, w)])
                .cues(vec![cue(0.20, "drawers", Place::Window, 0.0), cue(1.20, "drawers", Place::Window, 0.0), cue(1.72, "collapse", Place::Window, 3.6), cue(1.80, "paper", Place::Window, 0.0), cue(2.6, "paper", Place::Window, 0.0)])
        }
        Act::Wreck => Clip::new(vec![key(0.0, wreck(0.0)), key(2.4, wreck(1.0)), key(4.8, wreck(0.0))]).again().cues(vec![cue(1.1, "paper", Place::Window, 0.0), cue(3.7, "drawer", Place::Window, 0.0)]),
        _ => Clip::new(vec![hold(0.0, u), hold(1.0, u)]).again(),
    }
}

/// Everything he ever filed lies about him. The lamp still burns, a little.
fn wreck(k: f32) -> Stand {
    seated()
        .sink(SIT + 0.12)
        .shift(0.05, 0.10)
        .lean(-0.12, 0.05, -0.24)
        .feet((-2.05, -0.55), (1.95, 0.45))
        .nod(2.25 + 0.05 * k, 0.35, -0.10)
        .with(n::NECK, 0.12)
        .with(n::LOOSE, 1.0)
        .with(n::SHUTTER, 0.62)
        .with(n::SPECS, 0.14)
        .with(DARK, 0.45)
        .hand_on(L, (-1.95, -0.05, 0.95), (0.3, 0.0, -0.9))
        .hand_on(R, (1.70, 0.35, 1.10), (-0.3, 0.0, -0.9))
}
