//! What goes on two legs and does what nobody else does: thieves reach, snatch and hug what they have
//! got, the one who shouts at them brings his bell down, and livery points, bows, takes people by the
//! arm and bars the way.
//!
//! Hands and arms say it all, and they say it in the outline. The seconds are in `docs/MONSTERS.md`,
//! where whoever writes their behaviour finds them, and a test here makes sure that they are true.

use crate::anim::{Clip, Key, Manner, Move};
use crate::math::*;
use crate::rig::{bone::*, Pose, Rig, L, R, SIDE};
use glam::Vec3;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn key(t: f32, pose: Pose) -> Key {
    Key { t, pose, stop: false }
}
fn hold(t: f32, pose: Pose) -> Key {
    Key { t, pose, stop: true }
}
fn clip_of(hit: (f32, f32), keys: Vec<Key>) -> Clip {
    Clip { len: keys.last().unwrap().t, keys, hit, spin: (0.0, 0.0, 1.0) }
}

// ---------------------------------------------------------------- Standing about

/// On its toes, elbows out, hands where they could take something.
fn thief() -> Pose {
    let mut p = Pose::stand().body(v(0.0, -0.13, 0.02), v(0.10, 0.0, 0.0), v(0.08, 0.0, 0.0));
    p = p.left(v(-0.16, -0.40, -0.66), v(0.45, 0.80, -0.35)).right(v(0.16, -0.40, -0.66), v(-0.45, 0.80, -0.35));
    p = p.elbows(v(-1.0, 0.10, 0.25), v(1.0, 0.10, 0.25)).feet((-0.20, -0.07), (0.20, 0.09));
    p.head = v(-0.10, 0.0, 0.0);
    p
}

/// The pole upright beside him, and a fist where he has never found his hip.
fn shouter() -> Pose {
    let mut p = Pose::stand().body(v(0.0, -0.02, 0.03), v(-0.05, 0.0, 0.0), v(-0.07, 0.0, 0.0));
    p = p.right(v(0.42, -0.40, -0.52), v(0.05, 1.0, -0.10)).left(v(-0.44, -0.66, -0.30), v(0.45, 0.10, -0.90));
    p = p.elbows(v(-1.0, 0.20, 0.35), v(1.0, -0.35, 0.40)).feet((-0.22, -0.06), (0.22, 0.04));
    p
}

/// As straight as a coat on a hanger, which is what it is.
fn livery() -> Pose {
    let mut p = Pose::stand().body(v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0), v(-0.03, 0.0, 0.0));
    p = p.right(v(0.24, -0.62, -0.40), v(0.0, 1.0, -0.03)).left(v(0.20, -0.72, 0.30), v(0.2, 0.9, 0.3));
    p = p.elbows(v(-1.0, 0.10, 0.60), v(0.80, -0.60, 0.45)).feet((-0.10, 0.0), (0.10, 0.02));
    p.sole = [v(0.0, 0.36, 0.0), v(0.0, 0.36, 0.0)];
    p.head = Vec3::ZERO;
    p
}

/// Both hands on what stands upright on either side.
fn doorway() -> Pose {
    let p = livery();
    p.left(v(-0.24, -0.62, -0.40), v(0.0, 1.0, -0.03)).elbows(v(-0.80, -0.60, 0.45), v(0.80, -0.60, 0.45))
}

/// Puts a hand where it belongs as seen from the feet, whatever the trunk is doing: what stands
/// upright stays upright.
fn place(rig: &Rig, p: &mut Pose, s: usize, wrist: Vec3, aim: Vec3, elbow: Vec3, k: f32) {
    let g = rig.solve(p);
    let (c, a) = (CHEST as usize, ARM[s] as usize);
    let back = g.rot[c].inverse();
    let base = g.pos[c] + g.rot[c] * (rig.rest[a] - rig.rest[c]);
    p.hand[s] = p.hand[s].lerp(back * (wrist - base) / rig.arm_len(), k);
    p.aim[s] = p.aim[s].normalize_or(Vec3::NEG_Z).lerp(back * aim.normalize(), k).normalize_or(Vec3::NEG_Z);
    p.elbow[s] = p.elbow[s].lerp(back * elbow, k);
}

/// How far below the hand the foot of each pole is, in metres.
const HALBERD: f32 = 1.13;
const SNUFF: f32 = 0.685;

/// A pole that stands on the ground beside whoever holds it. `lift` metres above it while they walk.
fn stand_pole(rig: &Rig, p: &mut Pose, s: usize, foot: f32, lift: f32, k: f32) {
    let a = rig.rest[ARM[s] as usize];
    let x = SIDE[s];
    let out = if foot > 1.0 { 0.145 } else { 0.300 };
    place(rig, p, s, v(a.x + x * out, (foot + lift) / rig.scale + 0.030, -0.235), v(0.0, 1.0, -0.02), v(x * 0.70, -0.70, 0.45), k);
}

/// How each of them stands about; the rest is [`crate::anim::bearing`].
pub(crate) fn bearing(rig: &Rig, m: Manner, time: f32) -> Pose {
    let b = (time * 1.7).sin();
    match m {
        Manner::Thief => {
            let mut p = thief();
            // It cannot keep still. Hands that have nothing rub each other.
            let rub = (time * 11.0).sin() * smoothstep(-0.2, 0.3, (time * 0.9).sin());
            let hop = (time * 5.3).sin().abs() * smoothstep(0.2, 0.7, (time * 0.63).sin());
            p.hips.y += 0.05 * hop + 0.012 * b;
            for s in 0..2 {
                p.hand[s] += v(-SIDE[s] * 0.075, SIDE[s] * 0.070 * rub, -0.040 * SIDE[s] * rub);
                p.sole[s].x += 0.45 * hop;
                p.foot[s].y += 0.035 * hop;
            }
            // Is anybody looking?
            let t = time * 0.47;
            let to = |k: f32| (hash01(k as i32, 3, 77) - 0.5) * 1.7;
            p.head.y = lerp(to(t.floor()), to(t.floor() + 1.0), smoothstep(0.82, 1.0, t.fract()));
            p.head.z = 0.14 * (time * 0.8).sin();
            p.torso.y = p.head.y * 0.25;
            p
        }
        Manner::Shouter => {
            let mut p = shouter();
            stand_pole(rig, &mut p, R, SNUFF, 0.0, 1.0);
            // Breathing is work, with a paunch like that.
            p.torso.x += 0.030 * b;
            p.hips.y += 0.010 * b;
            p.head.y = 0.35 * (time * 0.5).sin();
            p
        }
        Manner::Livery | Manner::Doorway => {
            let mut p = if m == Manner::Livery { livery() } else { doorway() };
            stand_pole(rig, &mut p, R, HALBERD, 0.0, 1.0);
            if m == Manner::Doorway {
                stand_pole(rig, &mut p, L, HALBERD, 0.0, 1.0);
            }
            // Nothing in it breathes. Only the lamp goes over the room, slowly, and stops, and goes back.
            let t = (time * 0.13).fract() * 4.0;
            let a = smoothstep(0.0, 0.8, t) - smoothstep(2.0, 2.8, t);
            p.head = v(0.14, (a * 2.0 - 1.0) * 0.55, 0.0);
            p
        }
        _ => Pose::stand(),
    }
}

// ---------------------------------------------------------------- Laid over walking and running

/// Lays both arms round a stolen flame, over any pose. `k` is how much of that happens.
pub fn hug(p: &mut Pose, time: f32, k: f32) {
    let t = (time * 9.0).sin();
    for s in 0..2 {
        let x = SIDE[s];
        p.hand[s] = p.hand[s].lerp(v(-x * 0.150, -0.330 + 0.015 * t, -0.700), k);
        p.aim[s] = p.aim[s].normalize_or(Vec3::NEG_Z).lerp(v(-x * 0.10, 0.90, -0.42), k).normalize_or(Vec3::Y);
        p.elbow[s] = p.elbow[s].lerp(v(x, -0.10, 0.20), k);
    }
    // It has eyes for nothing else.
    p.head.x = lerp(p.head.x, 0.10, k);
    p.torso.x = lerp(p.torso.x, 0.02, k);
}

/// Arms up towards somebody else's light, over any pose: it takes hold of nothing, first with one
/// hand, then with the other. `k` is how much of that happens.
pub fn reach(p: &mut Pose, time: f32, k: f32) {
    let t = time * 7.5;
    for s in 0..2 {
        let x = SIDE[s];
        let g = 0.5 + 0.5 * (t + s as f32 * PI).sin();
        p.hand[s] = p.hand[s].lerp(v(-x * 0.10, lerp(0.10, 0.30, g), lerp(-0.62, -0.94, g)), k);
        p.aim[s] = p.aim[s].normalize_or(Vec3::NEG_Z).lerp(v(-x * 0.55, lerp(0.95, 0.35, g), 0.20), k).normalize_or(Vec3::Y);
        p.elbow[s] = p.elbow[s].lerp(v(x, -0.45, 0.20), k);
    }
    p.head.x = lerp(p.head.x, -0.30, k);
    p.torso.x = lerp(p.torso.x, 0.12, k);
    p.mouth = p.mouth.max(0.45 * k);
}

/// How livery walks: legs from [`crate::anim::locomotion`], and above them nothing moves. The halberd
/// is carried upright (`both`: one on either side), a free hand lies behind the back.
pub fn march(rig: &Rig, p: &mut Pose, both: bool, k: f32) {
    let still = if both { doorway() } else { livery() };
    let w = |a: Vec3, b: Vec3| a.lerp(b, k);
    p.lean = w(p.lean, v(0.03, 0.0, 0.0));
    p.torso = w(p.torso, still.torso);
    p.head = w(p.head, v(0.08, 0.0, 0.0));
    p.hips.x *= 1.0 - k;
    for s in 0..2 {
        p.hand[s] = w(p.hand[s], still.hand[s]);
        p.aim[s] = w(p.aim[s].normalize_or(Vec3::NEG_Z), still.aim[s]).normalize_or(Vec3::Y);
        p.elbow[s] = w(p.elbow[s], still.elbow[s]);
    }
    stand_pole(rig, p, R, HALBERD, 0.16, k);
    if both {
        stand_pole(rig, p, L, HALBERD, 0.16, k);
    }
}

// ---------------------------------------------------------------- What they do on purpose

/// The clips that [`Move`] has for them.
pub(crate) fn clip(m: Move) -> Clip {
    let t = thief();
    let q = shouter();
    let s = livery();
    let d = doorway();
    let wide = (v(-1.0, 0.3, 0.2), v(1.0, 0.3, 0.2));
    match m {
        // Down on its heels with both arms thrown up behind it, as if the light were a ball; then with
        // everything it has. If there was something to catch, it has it now.
        Move::Snatch => {
            let mut wind = t.body(v(0.0, -0.40, 0.10), v(0.42, 0.0, 0.0), v(0.20, 0.0, 0.0)).left(v(-0.62, 0.62, 0.30), v(0.3, 0.6, 0.6)).right(v(0.62, 0.62, 0.30), v(-0.3, 0.6, 0.6)).elbows(wide.0, wide.1).feet((-0.26, -0.10), (0.26, 0.10));
            wind.head = v(-0.62, 0.0, 0.0);
            wind.mouth = 0.5;
            let mut fly = t.body(v(0.0, 0.02, -0.26), v(0.72, 0.0, 0.0), v(0.10, 0.0, 0.0)).left(v(-0.20, 0.26, -0.96), v(0.7, 0.6, 0.0)).right(v(0.20, 0.26, -0.96), v(-0.7, 0.6, 0.0));
            fly.foot = [v(-0.16, 0.26, 0.40), v(0.18, 0.20, 0.56)];
            fly.sole = [v(1.0, 0.1, 0.4), v(1.1, 0.1, 0.4)];
            fly.head = v(-0.60, 0.0, 0.0);
            fly.mouth = 1.0;
            let mut clap = t.body(v(0.0, -0.30, -0.20), v(0.40, 0.0, 0.0), v(0.20, 0.0, 0.0)).left(v(0.14, 0.02, -0.92), v(0.5, 0.8, 0.0)).right(v(-0.14, 0.02, -0.92), v(-0.5, 0.8, 0.0)).feet((-0.24, -0.34), (0.24, 0.24));
            clap.head = v(-0.40, 0.0, 0.0);
            let mut mine = t.body(v(0.0, -0.20, 0.04), v(-0.06, 0.0, 0.0), v(0.02, 0.0, 0.0)).feet((-0.22, -0.10), (0.22, 0.10));
            hug(&mut mine, 0.0, 1.0);
            clip_of((0.64, 0.78), vec![key(0.0, t), hold(0.36, wind), hold(0.56, wind), key(0.67, fly), hold(0.78, clap), hold(1.06, mine), hold(1.30, mine)])
        }
        // The whole of him goes up on his toes, and above him the bell. Then he lies on the pole and
        // presses, for as long as it takes to be sure.
        Move::Smother => {
            let e = (v(-0.9, -0.2, 0.2), v(0.9, -0.2, 0.2));
            let mut wind = q.body(v(0.0, 0.03, 0.10), v(-0.14, -0.14, 0.0), v(-0.30, 0.0, 0.0)).right(v(-0.10, 0.70, -0.06), v(0.0, 0.88, 0.46)).both().elbows(e.0, e.1).feet((-0.22, -0.16), (0.22, 0.16));
            wind.sole = [v(0.5, 0.2, 0.5), v(0.5, 0.3, 0.5)];
            wind.foot[0].y += 0.05;
            wind.foot[1].y += 0.05;
            wind.mouth = 1.0;
            let mid = q.body(v(0.0, -0.06, -0.08), v(0.14, 0.0, 0.0), v(0.12, 0.0, 0.0)).right(v(-0.14, 0.40, -0.72), v(0.0, 0.75, -0.66)).both().elbows(e.0, e.1).feet((-0.22, -0.36), (0.22, 0.20));
            let mut end = q.body(v(0.0, -0.24, -0.16), v(0.34, 0.0, 0.0), v(0.34, 0.0, 0.0)).right(v(-0.16, -0.34, -0.80), v(0.0, -0.06, -1.0)).both().elbows(e.0, e.1).feet((-0.24, -0.44), (0.24, 0.30));
            end.lids = 0.5;
            let mut press = end;
            press.hips.y += 0.09;
            press.foot[1].y += 0.05;
            press.sole[1] = v(0.8, 0.4, 0.8);
            press.lids = 0.0;
            press.mouth = 0.3;
            clip_of((0.86, 0.98), vec![key(0.0, q), hold(0.44, wind), hold(0.74, wind), key(0.84, mid), hold(0.93, end), hold(1.30, press), hold(1.48, end), hold(1.80, press), hold(1.95, end), hold(2.45, q)])
        }
        // "There! THERE!" The others are more afraid of him than of anybody else.
        Move::Scold => {
            let mut a = q.body(v(0.02, 0.0, -0.04), v(0.10, -0.20, 0.0), v(0.06, -0.20, 0.0)).left(v(-0.20, 0.16, -0.94), v(0.3, 0.9, 0.0)).right(v(0.46, 0.05, -0.34), v(0.25, 0.95, 0.10));
            a.mouth = 1.0;
            a.foot[R] = v(0.22, 0.34, -0.14);
            a.sole[R] = v(-0.2, 0.2, 0.0);
            let mut b = q.body(v(0.02, -0.10, -0.06), v(0.16, -0.20, 0.0), v(0.10, -0.20, 0.0)).left(v(-0.16, 0.10, -0.98), v(0.3, 0.9, 0.0)).right(v(0.44, -0.22, -0.46), v(0.05, 1.0, -0.12));
            b.mouth = 0.25;
            clip_of((0.0, 0.0), vec![key(0.0, q), hold(0.26, a), hold(0.40, b), hold(0.66, a), hold(0.80, b), hold(1.10, b), hold(1.50, q)])
        }
        // "This way, please." A bow, and an arm like a signpost. What comes after it clears out all
        // that is not on that side, and in the end the halberd points at the door as well.
        Move::Exit => {
            let bow = s.body(v(0.0, -0.02, 0.05), v(0.20, 0.0, 0.0), v(0.26, 0.0, 0.0)).left(v(0.24, -0.34, -0.44), v(0.3, 0.8, -0.4));
            let mut bow = bow;
            bow.head = v(0.22, 0.0, 0.0);
            let mut point = s.body(v(0.0, 0.0, 0.0), v(0.0, 0.10, 0.0), v(-0.02, 0.22, 0.0)).left(v(-1.0, 0.10, -0.12), v(0.0, 1.0, 0.0)).elbows(v(-0.4, -0.8, 0.4), v(0.8, -0.6, 0.45));
            point.head = v(0.06, 0.95, 0.0);
            let mut wind = point.body(v(0.03, -0.08, 0.05), v(0.02, -0.42, 0.0), v(0.02, -0.46, 0.0)).right(v(0.70, -0.16, 0.34), v(0.72, 0.10, 0.68)).left(v(-0.92, 0.12, -0.42), v(0.0, 1.0, 0.0)).feet((-0.14, -0.14), (0.16, 0.18));
            wind.head = v(0.06, 0.70, 0.0);
            let mid = s.body(v(0.0, -0.10, -0.04), v(0.08, 0.10, 0.0), v(0.08, 0.10, 0.0)).right(v(0.18, -0.22, -0.94), v(0.10, -0.04, -1.0)).left(v(-0.98, 0.06, 0.10), v(0.0, 1.0, 0.0)).feet((-0.15, -0.24), (0.16, 0.20));
            let mut end = s.body(v(-0.02, -0.10, -0.04), v(0.06, 0.46, 0.0), v(0.04, 0.44, 0.0)).right(v(-0.56, 0.02, -0.66), v(-0.96, 0.04, -0.24)).left(v(-0.90, 0.10, 0.36), v(0.0, 1.0, 0.0)).elbows(v(-0.5, -0.8, 0.3), v(0.5, -0.9, 0.1)).feet((-0.15, -0.24), (0.17, 0.22));
            end.head = v(0.10, 0.10, 0.0);
            let mut nod = end;
            nod.head.x = 0.42;
            clip_of((1.22, 1.40), vec![key(0.0, s), hold(0.26, bow), hold(0.52, point), hold(0.94, point), hold(1.14, wind), key(1.27, mid), key(1.38, end), hold(1.62, end), hold(1.82, nod), hold(2.10, end), hold(2.60, s)])
        }
        // A bow, a hand held out, and whoever does not take it is taken. Then the arm goes out towards
        // the door, and it does not come down until one is through it.
        Move::Escort => {
            let mut offer = s.body(v(0.0, -0.04, -0.02), v(0.26, 0.0, 0.0), v(0.30, 0.0, 0.0)).left(v(0.04, 0.04, -0.94), v(-1.0, 0.10, 0.0)).elbows(v(-0.6, -0.8, 0.2), v(0.8, -0.6, 0.45)).feet((-0.12, -0.18), (0.12, 0.08));
            offer.head = v(-0.20, 0.0, 0.0);
            let grab = s.body(v(0.0, -0.14, -0.22), v(0.24, -0.20, 0.0), v(0.20, -0.30, 0.0)).left(v(0.26, 0.00, -0.90), v(0.2, 1.0, 0.0)).elbows(v(-0.8, -0.5, 0.2), v(0.8, -0.6, 0.45)).feet((-0.12, -0.46), (0.14, 0.24));
            let mut lead = s.body(v(0.0, 0.0, 0.0), v(0.0, -0.20, 0.0), v(-0.02, -0.16, 0.0)).left(v(-0.10, -0.42, -0.62), v(0.4, 0.8, -0.2)).right(v(0.52, -0.02, -0.80), v(0.46, 0.06, -0.88)).elbows(v(-1.0, -0.2, 0.3), v(0.6, -0.8, 0.2)).feet((-0.11, -0.10), (0.12, 0.10));
            lead.head = v(0.12, -0.36, 0.0);
            clip_of((0.96, 1.08), vec![key(0.0, s), hold(0.34, offer), hold(0.84, offer), key(1.02, grab), hold(1.10, grab), hold(1.50, lead), hold(2.60, lead), hold(3.10, s)])
        }
        // Two halberds make a barrier. Then they make a door that opens outwards.
        Move::Bar => {
            let mut bar = d.body(v(0.0, -0.05, 0.03), v(0.04, 0.0, 0.0), v(0.04, 0.0, 0.0)).right(v(-0.18, -0.22, -0.62), v(-0.62, 0.76, -0.16)).left(v(0.18, -0.22, -0.76), v(0.62, 0.76, -0.16)).elbows(v(-1.0, -0.3, 0.2), v(1.0, -0.3, 0.2)).feet((-0.16, -0.12), (0.16, 0.12));
            bar.head = v(0.05, 0.0, 0.0);
            let mut tight = bar.body(v(0.0, -0.20, 0.06), v(0.20, 0.0, 0.0), v(0.22, 0.0, 0.0)).right(v(-0.40, -0.26, -0.46), v(-0.84, 0.50, -0.20)).left(v(0.40, -0.26, -0.60), v(0.84, 0.50, -0.20)).feet((-0.20, -0.16), (0.20, 0.18));
            tight.head = v(-0.05, 0.0, 0.0);
            let mid = d.body(v(0.0, -0.14, -0.08), v(0.08, 0.0, 0.0), v(0.02, 0.0, 0.0)).right(v(0.16, -0.12, -0.96), v(0.02, 0.10, -1.0)).left(v(-0.16, -0.12, -0.96), v(-0.02, 0.10, -1.0)).feet((-0.18, -0.30), (0.18, 0.20));
            let mut open = d.body(v(0.0, -0.10, -0.06), v(-0.04, 0.0, 0.0), v(-0.16, 0.0, 0.0)).right(v(0.94, 0.02, -0.24), v(0.95, 0.10, -0.10)).left(v(-0.94, 0.02, -0.24), v(-0.95, 0.10, -0.10)).elbows(v(-0.5, -0.8, 0.2), v(0.5, -0.8, 0.2)).feet((-0.18, -0.30), (0.18, 0.20));
            open.head = v(0.18, 0.0, 0.0);
            clip_of((1.36, 1.54), vec![key(0.0, d), hold(0.30, bar), hold(0.92, bar), hold(1.26, tight), key(1.40, mid), key(1.52, open), hold(2.30, open), hold(2.90, d)])
        }
        // Livery does not die. It is put away: straight down, and the arms on top.
        _ => {
            let mut stop = s.body(v(0.0, 0.0, 0.03), v(-0.08, 0.0, 0.0), v(-0.10, 0.0, 0.0)).right(v(0.40, -0.80, -0.20), v(0.4, 0.7, -0.6)).left(v(-0.30, -0.94, 0.0), v(0.2, 0.0, -1.0));
            stop.head = v(0.70, 0.0, 0.0);
            let mut down = s.body(v(0.0, -0.80, 0.16), v(0.12, 0.0, 0.0), v(0.50, 0.0, 0.0)).right(v(0.16, -0.70, -0.50), v(-0.8, 0.0, -0.5)).left(v(-0.16, -0.70, -0.50), v(0.8, 0.0, -0.5));
            down.foot = [v(-0.11, 0.105, -0.26), v(0.11, 0.105, -0.26)];
            down.head = v(0.60, 0.0, 0.0);
            let mut away = s.body(v(0.0, -0.90, 0.12), v(0.34, 0.0, 0.0), v(1.10, 0.0, 0.0)).right(v(-0.10, -0.50, -0.56), v(-0.9, 0.0, -0.3)).left(v(0.10, -0.44, -0.62), v(0.9, 0.0, -0.3));
            away.foot = [v(-0.12, 0.105, -0.30), v(0.12, 0.105, -0.30)];
            away.head = v(0.70, 0.0, 0.0);
            clip_of((0.0, 0.0), vec![key(0.0, s), hold(0.30, stop), hold(0.62, stop), key(0.94, down), hold(1.30, away), hold(1.60, away)])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::MOVES;

    /// Whoever writes their behaviour relies on this, and whoever plays them on the first line of it.
    #[test]
    fn creatures_on_two_legs_give_warning() {
        for (m, name) in MOVES.iter().filter(|m| matches!(m.0, Move::Snatch | Move::Smother | Move::Scold | Move::Exit | Move::Escort | Move::Bar | Move::Neat)) {
            let c = clip(*m);
            println!("{name}: {:.2} s, hits {:.2} to {:.2}", c.len, c.hit.0, c.hit.1);
            assert!(c.hit.1 == 0.0 || c.hit.0 >= 0.60, "{name} comes out of nowhere");
            assert!(c.keys.windows(2).all(|k| k[0].t < k[1].t), "{name}");
            for i in 0..=60 {
                let p = c.at(c.len * i as f32 / 60.0);
                for s in 0..2 {
                    assert!(p.hand[s].length() < 1.25, "{name} has arms of {} at {i}", p.hand[s].length());
                    assert!(p.foot[s].y > 0.05, "{name} stands in the ground");
                }
            }
        }
    }
}
