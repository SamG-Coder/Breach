//! How the Lamplighter moves.
//!
//! His moves are written down as a score: a few pictures each, in metres and degrees, and above all the
//! way of the pole, because that is what one watches in a fight. The hands follow the pole, the feet stay
//! where they were put while the body turns and walks over them, and the rest is worked out once and
//! played like any other clip.
//!
//! Metres are his own: x to his right, y up, z behind him. Angles are degrees: bending forward, turning
//! to his left and tilting to his left count up.

use crate::anim::{Clip, Key as Still};
use crate::math::*;
use crate::people::hal::BUILD;
use crate::people::hal_things::{TALL, UP};
use crate::rig::{bend, bone::*, Pose, Rig, Solved, L, R, SIDE};
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec2, Vec3};
use std::sync::OnceLock;

/// Everything he does. The table with seconds, reach and open sides is in `docs/HAL.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Act {
    // ---- His job
    /// Reaches up to a lamp, waits, and there is a flame.
    Light,
    /// Shuts a lamp's little door: out.
    Douse,
    /// "Excuse me." Turns his back in the middle of a fight and sees to a lamp.
    Excuse,
    /// He has learned: over his shoulder, without taking his eyes off you.
    Excuse2,
    /// Notices a dark lamp behind him, and turns round to it.
    Turn,
    /// Stands still and listens down the road.
    Listen,
    /// Bends down from his height to look at something small.
    Look,
    /// Lowers the pole and stands aside for somebody with a lantern.
    Wait,
    /// And raises it again.
    Onward,
    /// Runs after somebody, and halts with his toes on the last stone.
    Kerb,
    /// Sits down on the kerb beside somebody. All knees.
    Sit,
    GetUp,
    // ---- By lamplight
    /// A long low sweep from his right: jump.
    Sweep,
    /// The great blow from above. The claw stays between the stones, and the pole is a road.
    Caught,
    /// Two thrusts, a rest, and a third. There is always a third.
    Thrusts,
    /// Reaches out over you and fetches you in.
    Hook,
    /// Short and exact: catches a blade and lifts it out of the way.
    Notch,
    /// The heel of the pole on the ground, and a ring of light: jump.
    Heel,
    /// Once round with the whole coat.
    Spin,
    // ---- In the dark
    /// Folds himself up and is behind somebody.
    Step,
    /// Low from the right, high from the left.
    Double,
    /// Four at one beat.
    Flurry,
    // ---- The last lamp
    /// The sweep, older.
    Tired1,
    /// The blow from above, older still.
    Tired2,
    /// The last one ends with the pole lowered.
    Tired3,
    /// Comes down like the first one ever did, and stops a hand's breadth above an open hand.
    Stop,
    // ---- What becomes of him
    /// His blow has been met.
    Met,
    Stagger,
    /// On one knee, both hands on the pole.
    Knee,
    /// Cracks run over him, and he holds on.
    Breach,
    /// The pole comes down for good.
    Lower,
    /// Takes off his hat.
    Hat,
    Bow,
    /// And puts it on again.
    HatOn,
    /// Kneels a little and hands over his light.
    Gives,
}

pub const ACTS: [(Act, &str); 35] = [
    (Act::Light, "light"),
    (Act::Douse, "douse"),
    (Act::Excuse, "excuse"),
    (Act::Excuse2, "excuse2"),
    (Act::Turn, "turn"),
    (Act::Listen, "listen"),
    (Act::Look, "look"),
    (Act::Wait, "wait"),
    (Act::Onward, "onward"),
    (Act::Kerb, "kerb"),
    (Act::Sit, "sit"),
    (Act::GetUp, "getup"),
    (Act::Sweep, "sweep"),
    (Act::Caught, "caught"),
    (Act::Thrusts, "thrusts"),
    (Act::Hook, "hook"),
    (Act::Notch, "notch"),
    (Act::Heel, "heel"),
    (Act::Spin, "spin"),
    (Act::Step, "step"),
    (Act::Double, "double"),
    (Act::Flurry, "flurry"),
    (Act::Tired1, "tired1"),
    (Act::Tired2, "tired2"),
    (Act::Tired3, "tired3"),
    (Act::Stop, "stop"),
    (Act::Met, "met"),
    (Act::Stagger, "stagger"),
    (Act::Knee, "knee"),
    (Act::Breach, "breach"),
    (Act::Lower, "lower"),
    (Act::Hat, "hat"),
    (Act::Bow, "bow"),
    (Act::HatOn, "haton"),
    (Act::Gives, "gives"),
];

// ---------------------------------------------------------------- The notation

/// Everything a picture says, as plain numbers, so that pictures blend.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Row {
    hips: Vec3,
    lean: Vec3,
    back: Vec3,
    head: Vec3,
    foot: [Vec3; 2],
    sole: [Vec3; 2],
    /// Where the right hand has hold of the pole, and which way the flame points: round from straight
    /// ahead to his right, and up.
    hand: Vec3,
    way: Vec2,
    /// The left hand: how far up the pole from the right one, and whether it is there at all.
    along: f32,
    on: f32,
    free: Vec3,
    aim: Vec3,
    elbow: [Vec3; 2],
    go: Vec2,
    turn: f32,
    mouth: f32,
    lids: f32,
    open: Vec2,
    hat: f32,
    brim: Vec3,
    palm: f32,
    lit: f32,
}
const N: usize = std::mem::size_of::<Row>() / 4;

impl Row {
    /// A sum of rows, each times a number.
    fn mix(of: &[(&Row, f32)]) -> Row {
        let mut sum = [0.0f32; N];
        for (r, k) in of {
            let r: &[f32; N] = bytemuck::cast_ref(*r);
            sum.iter_mut().zip(r).for_each(|(s, x)| *s += x * k);
        }
        bytemuck::cast(sum)
    }
}

/// A picture and when it is seen.
#[derive(Clone, Copy)]
struct Key {
    t: f32,
    /// Comes to rest here instead of flowing through.
    stop: bool,
    r: Row,
}

fn at(t: f32) -> Key {
    let mut r = Row::zeroed();
    r.foot = [v(-0.28, 0.0, 0.10), v(0.28, 0.0, -0.06)];
    r.sole = [v(0.0, 9.0, 0.0); 2];
    r.elbow = [v(-0.8, -0.5, 0.45), v(0.8, -0.5, 0.45)];
    r.aim = v(0.2, -0.3, -0.9);
    r.lit = 1.0;
    Key { t, stop: false, r }
}

#[rustfmt::skip]
impl Key {
    /// The hips, from where they are when he stands.
    fn hips(mut self, x: f32, y: f32, z: f32) -> Key { self.r.hips = v(x, y, z); self }
    /// How they are turned, then the spine on top of them, then the head on top of that.
    fn lean(mut self, x: f32, y: f32, z: f32) -> Key { self.r.lean = v(x, y, z); self }
    fn back(mut self, x: f32, y: f32, z: f32) -> Key { self.r.back = v(x, y, z); self }
    fn head(mut self, x: f32, y: f32, z: f32) -> Key { self.r.head = v(x, y, z); self }
    /// Both feet flat on the ground, measured from where he stood when the move began: a foot that keeps
    /// its numbers keeps its place, however far he goes and turns.
    fn feet(mut self, lx: f32, lz: f32, rx: f32, rz: f32) -> Key { self.r.foot = [v(lx, 0.0, lz), v(rx, 0.0, rz)]; self }
    /// One foot: where, how high, heel up, toes out, and how far the toes bend.
    fn left_foot(mut self, x: f32, y: f32, z: f32, heel: f32, out: f32, toe: f32) -> Key { self.r.foot[L] = v(x, y, z); self.r.sole[L] = v(heel, out, toe); self }
    fn right_foot(mut self, x: f32, y: f32, z: f32, heel: f32, out: f32, toe: f32) -> Key { self.r.foot[R] = v(x, y, z); self.r.sole[R] = v(heel, out, toe); self }
    fn pole(mut self, x: f32, y: f32, z: f32, round: f32, up: f32) -> Key { self.r.hand = v(x, y, z); self.r.way = Vec2::new(round, up); self }
    /// The left hand holds it too.
    fn both(mut self, along: f32) -> Key { self.r.along = along; self.r.on = 1.0; self }
    /// The left hand is somewhere else: its palm, and which way the thumb points.
    fn free(mut self, x: f32, y: f32, z: f32, ax: f32, ay: f32, az: f32) -> Key { self.r.on = 0.0; self.r.free = v(x, y, z); self.r.aim = v(ax, ay, az); self }
    /// Where the elbows go, seen from the chest.
    fn elbows(mut self, lx: f32, ly: f32, lz: f32, rx: f32, ry: f32, rz: f32) -> Key { self.r.elbow = [v(lx, ly, lz), v(rx, ry, rz)]; self }
    /// How far he has come, to the right and ahead, and how far he has turned.
    fn go(mut self, right: f32, ahead: f32) -> Key { self.r.go = Vec2::new(right, ahead); self }
    fn turn(mut self, a: f32) -> Key { self.r.turn = a; self }
    fn mouth(mut self, k: f32) -> Key { self.r.mouth = k; self }
    fn lids(mut self, k: f32) -> Key { self.r.lids = k; self }
    /// Fingers of both hands: 0 round the pole, 1 spread.
    fn open(mut self, l: f32, r: f32) -> Key { self.r.open = Vec2::new(l, r); self }
    /// His hat is in his left hand, and how it is turned there.
    fn hat(mut self, k: f32) -> Key { self.r.hat = k; self }
    fn brim(mut self, x: f32, y: f32, z: f32) -> Key { self.r.brim = v(x, y, z); self }
    /// A small flame stands on his left palm.
    fn palm(mut self, k: f32) -> Key { self.r.palm = k; self }
    /// How brightly everything on him burns.
    fn lit(mut self, k: f32) -> Key { self.r.lit = k; self }
    fn hold(mut self) -> Key { self.stop = true; self }
}

/// The picture at an instant: the same curve [`Clip`] uses, with slopes taken from the neighbours.
fn between(k: &[Key], t: f32) -> Row {
    let n = k.len();
    if t <= k[0].t {
        return k[0].r;
    }
    if t >= k[n - 1].t {
        return k[n - 1].r;
    }
    let i = (0..n - 1).find(|&i| t < k[i + 1].t).unwrap();
    let (a, b) = (&k[i], &k[i + 1]);
    let h = b.t - a.t;
    let x = (t - a.t) / h;
    let (h00, h10, h01, h11) = (2.0 * x * x * x - 3.0 * x * x + 1.0, x * x * x - 2.0 * x * x + x, -2.0 * x * x * x + 3.0 * x * x, x * x * x - x * x);
    let mut sum = vec![(&a.r, h00), (&b.r, h01)];
    if !a.stop && i > 0 {
        let q = h10 * h / (b.t - k[i - 1].t);
        sum.extend([(&b.r, q), (&k[i - 1].r, -q)]);
    }
    if !b.stop && i + 2 < n {
        let q = h11 * h / (k[i + 2].t - a.t);
        sum.extend([(&k[i + 2].r, q), (&a.r, -q)]);
    }
    Row::mix(&sum)
}

// ---------------------------------------------------------------- What comes out of it

/// One instant of a move.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub pose: Pose,
    /// How far he has come since it began, in metres, to the right and ahead as he stood then, and how
    /// far he has turned to his left since, in radians.
    pub go: Vec2,
    pub turn: f32,
    /// Fingers: 0 as they lie round the pole, 1 spread.
    pub open: [f32; 2],
    /// Where the head is that the hat believes itself on, in units of the skeleton, while he has it in
    /// his hand.
    pub hat: Option<(Vec3, Quat)>,
    /// A small flame on his left palm.
    pub palm: f32,
    /// How brightly everything on him burns.
    pub lit: f32,
}

impl Frame {
    pub fn lerp(&self, o: &Frame, k: f32) -> Frame {
        Frame {
            pose: self.pose.lerp(&o.pose, k),
            go: self.go.lerp(o.go, k),
            turn: lerp(self.turn, o.turn, k),
            open: [0, 1].map(|s| lerp(self.open[s], o.open[s], k)),
            hat: match (self.hat, o.hat) {
                (Some(a), Some(b)) => Some((a.0.lerp(b.0, k), a.1.slerp(b.1, k))),
                (a, b) => if k < 0.5 { a } else { b },
            },
            palm: lerp(self.palm, o.palm, k),
            lit: lerp(self.lit, o.lit, k),
        }
    }
}

/// A move, worked out.
pub struct Take {
    pub act: Act,
    pub len: f32,
    /// From when to when it can hurt somebody, blow by blow.
    pub hits: Vec<(f32, f32)>,
    frames: Vec<Frame>,
}
const RATE: f32 = 60.0;

impl Take {
    pub fn at(&self, t: f32) -> Frame {
        let x = (t * RATE).clamp(0.0, (self.frames.len() - 1) as f32);
        let i = (x as usize).min(self.frames.len() - 2);
        self.frames[i].lerp(&self.frames[i + 1], x - i as f32)
    }
    /// The blows that begin between two instants.
    pub fn lands(&self, from: f32, to: f32) -> impl Iterator<Item = usize> + '_ {
        self.hits.iter().enumerate().filter(move |(_, h)| h.0 >= from && h.0 < to).map(|h| h.0)
    }
    /// The same as a plain clip, for whoever plays those: without the way he goes and what his hands do.
    pub fn clip(&self) -> Clip {
        let keys = self.frames.iter().enumerate().step_by(2).map(|(i, f)| Still { t: i as f32 / RATE, pose: f.pose, stop: false }).collect();
        let hit = self.hits.first().zip(self.hits.last()).map_or((0.0, 0.0), |(a, b)| (a.0, b.1));
        Clip { keys, len: self.len, hit, spin: (self.frames.last().map_or(0.0, |f| f.turn), 0.0, self.len) }
    }
}

impl Act {
    pub fn named(name: &str) -> Option<Act> {
        ACTS.iter().find(|a| a.1 == name).map(|a| a.0)
    }
    pub fn name(self) -> &'static str {
        ACTS[self as usize].1
    }
    /// Worked out when somebody first asks for it, which takes a few milliseconds.
    pub fn take(self) -> &'static Take {
        static ALL: [OnceLock<Take>; ACTS.len()] = [const { OnceLock::new() }; ACTS.len()];
        ALL[self as usize].get_or_init(|| {
            let (hits, keys) = score(self);
            let len = keys.last().unwrap().t;
            let rig = rig();
            let frames = (0..=(len * RATE).ceil() as usize).map(|i| frame(rig, &between(&keys, i as f32 / RATE))).collect();
            Take { act: self, len, hits, frames }
        })
    }
}

/// His skeleton without the cloth.
pub fn rig() -> &'static Rig {
    static RIG: OnceLock<Rig> = OnceLock::new();
    RIG.get_or_init(|| Rig::new(&BUILD))
}

/// Which way something points that is turned `round` from straight ahead to his right, and `up`.
fn way(w: Vec2) -> Vec3 {
    let (a, e) = (w.x.to_radians(), w.y.to_radians());
    v(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos())
}

/// Middle of the palm, seen from the wrist of a hand at rest.
fn palm(rig: &Rig, s: usize) -> Vec3 {
    let d = (rig.rest[HAND[s] as usize] - rig.rest[ARM[s] as usize]).normalize();
    let p = d.cross(Vec3::NEG_Z).normalize() * -SIDE[s];
    d * 0.082 + if p.x * SIDE[s] > 0.0 { -p } else { p } * 0.026
}
/// Where the middle of a palm is.
pub fn held(rig: &Rig, s: &Solved, side: usize) -> Vec3 {
    s.pos[HAND[side] as usize] + s.rot[HAND[side] as usize] * palm(rig, side)
}

/// Moves a hand until its palm lies at `to`, thumb along `aim`, both in units of the skeleton. The wrist
/// turns with the forearm, so it takes a few tries.
fn reach(rig: &Rig, p: &mut Pose, s: usize, to: Vec3, aim: Vec3) -> Vec3 {
    let mut wrist = to;
    let mut got = to;
    for _ in 0..7 {
        let now = rig.solve(p);
        let (c, chest) = (now.rot[CHEST as usize], CHEST as usize);
        let base = now.pos[chest] + c * (rig.rest[ARM[s] as usize] - rig.rest[chest]);
        p.hand[s] = c.inverse() * (wrist - base) / rig.arm_len();
        p.aim[s] = c.inverse() * aim;
        got = held(rig, &rig.solve(p), s);
        wrist += (to - got) * 0.9;
    }
    got
}

fn frame(rig: &Rig, r: &Row) -> Frame {
    let deg = |a: Vec3| a * (PI / 180.0);
    let leg = rig.leg_len();
    let mut p = Pose::stand();
    p.hips = r.hips / (TALL * leg) - Vec3::Y * 0.004;
    p.lean = deg(r.lean);
    p.torso = deg(r.back);
    p.head = deg(r.head);
    let turn = r.turn.to_radians();
    let ankle = rig.rest[FOOT[L] as usize].y;
    for s in 0..2 {
        // Feet are where they were put; he turns and walks over them.
        let f = Quat::from_rotation_y(-turn) * v(r.foot[s].x - r.go.x, 0.0, r.foot[s].z + r.go.y);
        p.foot[s] = v(f.x / TALL, ankle + r.foot[s].y / TALL, f.z / TALL) / leg;
        p.sole[s] = deg(r.sole[s]);
        p.elbow[s] = r.elbow[s];
    }
    let d = way(r.way);
    let grip = reach(rig, &mut p, R, r.hand / TALL, d);
    let on = saturate(r.on);
    let to = (r.free / TALL).lerp(grip + d * r.along / TALL, on);
    reach(rig, &mut p, L, to, r.aim.normalize_or(Vec3::NEG_Z).lerp(d, on).normalize_or(d));
    p.mouth = r.mouth;
    p.lids = r.lids;
    let hat = (r.hat > 0.5).then(|| {
        let q = bend(deg(r.brim));
        (held(rig, &rig.solve(&p), L) - q * taken(), q)
    });
    Frame { pose: p, go: r.go, turn, open: r.open.into(), hat, palm: r.palm, lit: r.lit }
}

/// Where on the brim he takes his hat, seen from the joint of the head.
fn taken() -> Vec3 {
    static AT: OnceLock<Vec3> = OnceLock::new();
    *AT.get_or_init(|| {
        let keys = score(Act::Hat).1;
        let last = keys.iter().rfind(|k| k.r.hat < 0.5).unwrap();
        let s = rig().solve(&frame(rig(), &last.r).pose);
        s.rot[HEAD as usize].inverse() * (held(rig(), &s, L) - s.pos[HEAD as usize])
    })
}

// ---------------------------------------------------------------- What has no end

/// Breath: nobody who is alive stands still, and he least of all.
fn alive(mut r: Row, time: f32, k: f32) -> Row {
    let b = (time * 1.15).sin();
    r.back.x += 1.3 * k * b;
    r.head.x -= 1.0 * k * b;
    r.hips.y -= 0.012 * k * (0.5 + 0.5 * b);
    r.head.y += 3.0 * k * (time * 0.27).sin();
    r
}

/// Standing about in one of his ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// As he stands on the Avenue.
    Stand,
    /// In a fight, by lamplight and in the dark.
    Ready,
    Dark,
    /// Leaning on the pole, in the last phase.
    Spent,
    /// Bent over the caught pole while somebody runs up it.
    Ramp,
    /// Aside, heels together, until the carter is through: what [`Act::Wait`] ends in.
    Aside,
    /// On the kerb: what [`Act::Sit`] ends in.
    Seated,
    /// After hours, the coat over his arm. Only for the body without it.
    Home,
}

pub fn idle(how: Stance, time: f32) -> Frame {
    let last = |a: Act| score(a).1.last().unwrap().r;
    let (r, k) = match how {
        Stance::Stand => (stand(0.0).r, 1.0),
        Stance::Ready => {
            // The fire weaves a little, the way one lets a dog sniff.
            let mut r = ready(0.0).r;
            r.way += Vec2::new(3.0 * (time * 0.9).sin(), 2.0 * (time * 1.3 + 1.0).sin());
            (r, 1.2)
        }
        Stance::Dark => {
            let mut r = dark(0.0).r;
            r.hips.x += 0.05 * (time * 0.8).sin();
            r.lean.z += 2.0 * (time * 0.8).sin();
            (r, 0.7)
        }
        // He has run a long way without moving from the spot.
        Stance::Spent => (spent(0.0).r, 3.4),
        Stance::Ramp => (ramp(0.0).r, 1.0),
        Stance::Aside => (stand(0.0).hips(0.05, -0.07, 0.02).lean(4.0, -6.0, 0.0).back(19.0, -8.0, 0.0).head(15.0, 8.0, -4.0).feet(-0.22, 0.13, 0.23, -0.09).elbows(-0.9, -0.2, 0.5, 0.8, -0.5, 0.5).free(-0.02, 3.13, -0.66, 0.9, 0.2, -0.1).r, 0.8),
        Stance::Seated => (last(Act::Sit), 1.0),
        Stance::Home => (homeward(0.0).r, 1.0),
    };
    frame(rig(), &alive(r, time, k))
}

/// After hours: upright for once, a coat on the left arm, the other hand with nothing in it.
fn homeward(t: f32) -> Key {
    at(t).hips(0.05, -0.04, 0.0).lean(1.0, 4.0, 1.0).back(6.0, -4.0, -1.0).head(-2.0, 0.0, 1.0).feet(-0.26, 0.10, 0.26, -0.06)
        .pole(0.58, 2.72, -0.10, 20.0, -50.0).elbows(-0.7, -0.9, 0.3, 0.5, -0.4, 1.0).free(-0.34, 3.36, -0.86, 0.10, 1.0, 0.05)
}

/// Metres to one cycle of two steps at a speed in metres a second: how far his legs like to go.
pub fn stride(speed: f32) -> f32 {
    1.9 + 0.80 * speed
}

/// Where a foot is a part `ph` of the way through its cycle: along the way (ahead counts), how high,
/// and how the sole is turned. He lifts it like a heron, carries it forward, looks where it is going to
/// stand, and puts it there.
fn tread(ph: f32, travel: f32, duty: f32, high: f32) -> (f32, f32, f32, f32) {
    if ph < duty {
        let t = ph / duty;
        let off = smoothstep(0.72, 1.0, t);
        return (lerp(0.5, -0.5, t) * travel, 0.0, 30.0 * off, 26.0 * off);
    }
    let t = (ph - duty) / (1.0 - duty);
    let along = lerp(-0.5, 0.5, smoothstep(0.0, 0.84, t)) * travel;
    let up = high * smoothstep(0.0, 0.38, t) * (1.0 - smoothstep(0.70, 1.0, t));
    let heel = lerp(34.0, -9.0, smoothstep(0.10, 0.62, t)) * (1.0 - smoothstep(0.86, 1.0, t));
    (along, up, heel, 26.0 * (1.0 - smoothstep(0.0, 0.25, t)))
}

/// How he gets about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    /// Down the Avenue, the pole a third leg: up to two and a half metres a second.
    Walk,
    /// In a fight, never turning away from whoever it is.
    Stalk,
    /// In the dark, low, fast, and without a sound.
    Prowl,
    /// Slowly home.
    Home,
}

/// `phase` counts cycles, see [`stride`]; the left foot comes down at 0. `dir` is the way he goes, to
/// his right and ahead.
pub fn walk(gait: Gait, phase: f32, speed: f32, dir: Vec2, time: f32) -> Frame {
    let go = smoothstep(0.05, 0.7, speed);
    let still = match gait {
        Gait::Walk => stand(0.0).r,
        Gait::Stalk => ready(0.0).r,
        Gait::Prowl => dark(0.0).r,
        Gait::Home => homeward(0.0).r,
    };
    if go <= 0.0 {
        return frame(rig(), &alive(still, time, 1.0));
    }
    let long = stride(speed);
    let quick = smoothstep(2.5, 6.0, speed);
    let duty = lerp(0.64, 0.46, quick);
    let high = match gait { Gait::Walk => 0.34, Gait::Stalk => 0.24, Gait::Prowl => lerp(0.20, 0.46, quick), Gait::Home => 0.22 };
    let mut r = still;
    let (sn, cs) = (phase * TAU).sin_cos();
    let c2 = (phase * 2.0 * TAU).cos();
    for s in 0..2 {
        let (along, up, heel, toe) = tread((phase + 0.5 * s as f32).rem_euclid(1.0), long * duty, duty, high);
        // Feet wide apart in a fight, one before the other on the way home.
        let at = match gait { Gait::Walk | Gait::Home => v(SIDE[s] * 0.20, 0.0, 0.0), _ => still.foot[s] };
        r.foot[s] = v(at.x + dir.x * along, up, at.z - dir.y * along);
        r.sole[s] = v(heel * dir.y.max(0.3), still.sole[s].y, toe);
    }
    // Over the foot that stands, and highest there.
    let sway = match gait { Gait::Prowl => 0.05, Gait::Home => 0.12, _ => 0.10 };
    r.hips.x -= sway * sn;
    r.hips.y += lerp(-0.055, -0.10, quick) - lerp(0.045, 0.075, quick) * c2 * if gait == Gait::Prowl { 0.35 } else { 1.0 };
    let twist = lerp(5.0, 11.0, quick);
    r.lean.y += twist * cs * dir.y;
    r.lean.z += 1.6 * sn;
    r.lean.x += (1.5 + 8.0 * quick) * dir.y;
    r.back.y -= 1.9 * twist * cs * dir.y;
    r.back.z -= 2.4 * sn;
    r.head.y += 0.9 * twist * cs * dir.y;
    r.head.x += 1.6 * c2;
    match gait {
        Gait::Walk => {
            // The pole goes with the left foot: it is set down before him, and he walks past it.
            let ph = phase.rem_euclid(1.0);
            let (span, stay) = (long * 0.56, 0.56);
            let (heel, up) = if ph < stay {
                (lerp(-1.28, -1.28 + span, ph / stay), 0.0)
            } else {
                let t = (ph - stay) / (1.0 - stay);
                (lerp(-1.28 + span, -1.28, smoothstep(0.0, 0.9, t)), 0.30 * (t * PI).sin())
            };
            let hand = lerp(heel, -0.52, 0.62);
            let dz = hand - heel;
            let y = (super::hal_things::DOWN * TALL).powi(2) - dz * dz;
            r.hand = v(0.88 + 0.02 * sn, y.max(1.0).sqrt() + 0.012 + up, hand);
            r.way = Vec2::new(0.0, 90.0 + dz.atan2(y.max(1.0).sqrt()).to_degrees());
        }
        Gait::Stalk => {
            r.hand.y += 0.05 * c2;
            r.way.y += 1.5 * c2;
        }
        Gait::Prowl => {
            r.hand += v(0.0, 0.04 * c2, 0.12 * cs);
            r.free += v(0.0, 0.05 * c2, 0.34 * cs * quick);
            r.way.y += 4.0 * sn;
        }
        Gait::Home => {
            // An arm that has carried seven metres of ash for a hundred years, and nothing in it.
            r.hand = v(0.60, 2.72 + 0.05 * cs * cs, -0.12 - 0.44 * cs);
            r.way = Vec2::new(18.0, -52.0 + 22.0 * cs);
            r.head.x -= 3.0;
        }
    }
    let r = Row::mix(&[(&still, 1.0 - go), (&r, go)]);
    frame(rig(), &alive(r, time, 0.6))
}

/// Turns the pole so that its flame comes to a place, by a part `k` of what is missing. `to` is in his
/// own space, in metres: a lamp is where it is, not where the score thought.
pub fn touch(p: &mut Pose, to: Vec3, k: f32) {
    let rig = rig();
    let s = rig.solve(p);
    let grip = held(rig, &s, R);
    let c = s.rot[CHEST as usize];
    let was = (c * p.aim[R]).normalize_or(Vec3::Y);
    let full = to / TALL - grip;
    let now = was.lerp(full.normalize_or(was), k).normalize_or(was);
    // Too near or too far: the hand goes along with it.
    let slide = full.normalize_or(was) * (full.length() - UP).clamp(-0.5, 0.35) * k;
    // Whatever holds on to the pole goes on holding it.
    let left = (held(rig, &s, L) - grip).dot(was);
    let on = held(rig, &s, L).distance(grip + was * left) < 0.03;
    let grip = reach(rig, p, R, grip + slide, now);
    if on {
        reach(rig, p, L, grip + now * left, now);
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

// ---------------------------------------------------------------- Stances

/// As he stands on the Avenue: the pole upright beside him with its heel on the stones, the other hand
/// behind his back.
fn stand(t: f32) -> Key {
    at(t).hips(0.05, -0.05, 0.02).lean(3.0, 5.0, 1.0).back(13.0, -5.0, -1.5).head(6.0, 0.0, 1.0).feet(-0.27, 0.13, 0.27, -0.09)
        .pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, -0.1, 0.6, 0.8, -0.5, 0.5).free(0.10, 3.42, 0.40, -0.55, 0.80, 0.10)
}
/// Ready: both hands on it, the flame between him and whoever it is, low, because they are small.
fn ready(t: f32) -> Key {
    at(t).hips(0.02, -0.24, 0.10).lean(9.0, 26.0, 0.0).back(16.0, 14.0, 0.0).head(-8.0, -36.0, 0.0).feet(-0.50, 0.52, 0.40, -0.52)
        .pole(0.34, 2.96, -1.22, -4.0, -17.0).both(-1.38)
}
/// The same in the dark: lower, and the fire trails behind him.
fn dark(t: f32) -> Key {
    at(t).hips(0.0, -0.52, 0.06).lean(20.0, 12.0, 0.0).back(26.0, 6.0, 0.0).head(-28.0, -16.0, 0.0).feet(-0.46, 0.62, 0.38, -0.60)
        .pole(1.02, 2.42, 0.10, 158.0, -9.0).elbows(-0.8, -0.4, 0.4, 0.8, -0.2, 0.6).free(-0.72, 2.50, -0.55, 0.45, 0.35, -0.80)
}
/// Leaning on it, at the end of a very long night.
fn spent(t: f32) -> Key {
    at(t).hips(0.10, -0.26, 0.16).lean(12.0, 6.0, -2.0).back(27.0, -4.0, -4.0).head(10.0, 0.0, 3.0).feet(-0.34, 0.34, 0.34, -0.14)
        .pole(0.46, 3.17, -0.74, 60.0, 84.0).both(0.42)
}
/// Bent over the caught pole: a road from the stones to his face.
fn ramp(t: f32) -> Key {
    at(t).hips(0.30, -0.95, 0.05).lean(20.0, 34.0, -10.0).back(28.0, 18.0, -14.0).head(-46.0, -50.0, 4.0).feet(-0.16, 1.30, 0.60, -1.20)
        .pole(0.00, 1.92, -1.50, 0.0, -25.0).elbows(-0.8, -0.3, 0.45, 0.80, 0.65, 0.20).both(-1.42)
}

// ---------------------------------------------------------------- The score

/// When a move lands, and its pictures.
fn score(a: Act) -> (Vec<(f32, f32)>, Vec<Key>) {
    match a {
        Act::Light => (vec![], vec![
            stand(0.00),
            stand(0.45).head(-16.0, 0.0, 1.0).back(8.0, -4.0, -1.0),
            at(1.15).hips(0.0, 0.02, -0.06).lean(-2.0, 6.0, 0.0).back(-4.0, 6.0, 0.0).head(-24.0, -8.0, 0.0).feet(-0.28, 0.18, 0.28, -0.42).pole(0.24, 3.90, -0.86, 0.0, 36.0).both(-1.05).hold(),
            // He holds it there. It never takes at once.
            at(2.10).hips(0.0, 0.05, -0.08).lean(-2.0, 6.0, 0.0).back(-5.0, 6.0, 0.0).head(-26.0, -8.0, 3.0).feet(-0.28, 0.18, 0.28, -0.42).pole(0.24, 3.94, -0.90, 0.0, 36.0).both(-1.05).hold(),
            at(2.60).hips(0.0, 0.0, -0.04).lean(0.0, 6.0, 0.0).back(0.0, 4.0, 0.0).head(-22.0, -6.0, 5.0).feet(-0.28, 0.18, 0.28, -0.42).pole(0.34, 3.76, -0.78, 5.0, 46.0).both(-1.05).hold(),
            stand(3.40).hold(),
        ]),
        Act::Caught => (vec![(1.30, 1.42)], vec![
            ready(0.00),
            // Up on his toes with it, as high as he goes, and higher.
            at(0.58).hips(0.02, 0.02, 0.10).lean(-6.0, 22.0, 0.0).back(-10.0, 12.0, 0.0).head(4.0, -32.0, 0.0).feet(-0.44, 0.60, 0.40, -0.52).pole(0.36, 4.62, -0.62, 0.0, 74.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.05),
            at(0.96).hips(0.02, 0.10, 0.16).lean(-10.0, 24.0, 0.0).back(-16.0, 14.0, 0.0).head(12.0, -36.0, 0.0).left_foot(-0.40, 0.04, 0.60, 14.0, 12.0, 12.0).right_foot(0.40, 0.06, -0.40, 18.0, 6.0, 16.0).pole(0.30, 5.12, -0.12, 0.0, 112.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.00).hold(),
            at(1.16).hips(0.03, 0.13, 0.20).lean(-11.0, 25.0, 0.0).back(-18.0, 15.0, 0.0).head(14.0, -37.0, 0.0).left_foot(-0.40, 0.05, 0.60, 16.0, 12.0, 14.0).right_foot(0.40, 0.10, -0.36, 20.0, 6.0, 18.0).pole(0.30, 5.16, 0.00, 0.0, 120.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.00).hold(),
            at(1.28).hips(0.12, -0.26, 0.04).lean(4.0, 26.0, -4.0).back(0.0, 14.0, -5.0).head(-4.0, -38.0, 0.0).left_foot(-0.24, 0.00, 0.98, 20.0, 12.0, 10.0).right_foot(0.52, 0.24, -0.92, 0.0, 6.0, 0.0).pole(0.20, 4.20, -1.50, 0.0, 42.0).elbows(-0.8, -0.2, 0.4, 0.9, 0.3, 0.2).both(-1.20),
            ramp(1.39).hips(0.30, -1.08, -0.04).back(34.0, 18.0, -14.0).head(-34.0, -48.0, 4.0).pole(0.00, 1.90, -1.50, 0.0, -24.6).hold(),
            // It does not come out. He pulls, politely, and then less politely.
            ramp(1.62).hold(),
            ramp(1.92).hips(0.30, -0.98, 0.14).lean(16.0, 34.0, -8.0).back(22.0, 18.0, -12.0).pole(0.00, 1.96, -1.45, 0.0, -25.8).both(-1.36).hold(),
            ramp(2.16).hold(),
            ramp(2.46).hips(0.30, -0.99, 0.16).lean(15.0, 34.0, -8.0).back(21.0, 18.0, -12.0).pole(0.00, 1.97, -1.45, 0.0, -26.0).both(-1.36).hold(),
            ramp(2.74).hold(),
            ramp(3.90).hold(),
            // The third time.
            ramp(4.14).hips(0.28, -0.84, 0.34).lean(4.0, 32.0, -6.0).back(6.0, 16.0, -8.0).head(-24.0, -44.0, 2.0).pole(0.06, 2.24, -1.18, 0.0, -28.0).both(-1.20),
            at(4.36).hips(0.12, -0.36, 0.42).lean(-6.0, 28.0, 0.0).back(-6.0, 14.0, 0.0).head(-4.0, -38.0, 0.0).left_foot(-0.40, 0.00, 1.10, 0.0, 12.0, 0.0).right_foot(0.46, 0.16, -0.70, 0.0, 6.0, 0.0).pole(0.26, 3.35, -0.90, -2.0, 22.0).both(-1.30),
            ready(5.00).hold(),
        ]),
        Act::Sweep => (vec![(0.98, 1.16)], vec![
            ready(0.00),
            // Down, and round to his right until the fire is behind him.
            at(0.52).hips(0.20, -0.74, 0.14).lean(10.0, -30.0, 2.0).back(16.0, -36.0, 4.0).head(-10.0, 58.0, 0.0).feet(-0.66, 0.46, 0.66, -0.46).pole(1.16, 2.20, 0.02, 116.0, -13.0).both(-0.80).elbows(-0.9, 0.1, 0.2, 0.8, -0.5, 0.45),
            at(0.88).hips(0.26, -0.86, 0.18).lean(11.0, -34.0, 2.0).back(18.0, -42.0, 4.0).head(-12.0, 66.0, 0.0).feet(-0.66, 0.46, 0.66, -0.46).pole(1.16, 2.06, 0.16, 128.0, -15.0).both(-0.76).elbows(0.6, 0.1, 0.7, 0.8, -0.5, 0.45).hold(),
            at(1.00).hips(0.10, -1.10, 0.06).lean(20.0, -4.0, 0.0).back(24.0, -8.0, 0.0).head(-26.0, 10.0, 0.0).feet(-0.72, 0.42, 0.66, -0.52).pole(0.90, 1.56, -1.12, 48.0, -17.0).both(-1.10),
            at(1.10).hips(-0.06, -1.14, 0.02).lean(20.0, 24.0, 0.0).back(22.0, 28.0, 0.0).head(-24.0, -40.0, 0.0).feet(-0.72, 0.42, 0.64, -0.54).pole(-0.10, 1.54, -1.42, -34.0, -17.0).both(-1.10),
            at(1.24).hips(-0.20, -0.96, 0.10).lean(14.0, 44.0, -2.0).back(16.0, 46.0, 0.0).head(-16.0, -62.0, 0.0).left_foot(-0.72, 0.0, 0.42, 0.0, 24.0, 0.0).right_foot(0.62, 0.0, -0.56, 22.0, -14.0, 16.0).pole(-0.98, 1.98, -0.66, -112.0, -10.0).both(-0.92),
            at(1.52).hips(-0.22, -0.84, 0.12).lean(12.0, 48.0, -2.0).back(16.0, 50.0, 0.0).head(-14.0, -70.0, 0.0).left_foot(-0.72, 0.0, 0.42, 0.0, 24.0, 0.0).right_foot(0.62, 0.0, -0.56, 26.0, -14.0, 18.0).pole(-1.04, 2.22, -0.40, -132.0, -4.0).both(-0.90).hold(),
            ready(2.20).hold(),
        ]),
        Act::Thrusts => (vec![(0.70, 0.80), (1.25, 1.35), (2.36, 2.48)], vec![
            ready(0.00),
            at(0.46).hips(0.04, -0.42, 0.44).lean(8.0, 34.0, 2.0).back(12.0, 22.0, 2.0).head(-8.0, -50.0, 0.0).feet(-0.50, 0.62, 0.38, -0.46).pole(0.50, 3.02, -0.52, -3.0, -17.0).both(-1.12).hold(),
            at(0.62).hips(0.04, -0.44, 0.50).lean(8.0, 35.0, 2.0).back(12.0, 23.0, 2.0).head(-8.0, -52.0, 0.0).feet(-0.50, 0.62, 0.38, -0.46).pole(0.51, 3.03, -0.45, -3.0, -17.0).both(-1.12).hold(),
            // One.
            at(0.76).hips(0.02, -0.70, -0.10).lean(20.0, 26.0, -2.0).back(22.0, 14.0, -4.0).head(-24.0, -34.0, 0.0).feet(-0.50, 0.62, 0.36, -1.62).go(0.0, 0.55).pole(0.12, 2.42, -2.02, -1.0, -18.0).both(-1.42).hold(),
            at(1.06).hips(0.04, -0.48, 0.30).lean(8.0, 32.0, 2.0).back(12.0, 20.0, 2.0).head(-8.0, -48.0, 0.0).feet(-0.50, 0.20, 0.36, -1.62).go(0.0, 0.82).pole(0.48, 2.98, -0.60, -3.0, -17.0).both(-1.12).hold(),
            // Two.
            at(1.31).hips(0.02, -0.72, -0.10).lean(20.0, 26.0, -2.0).back(22.0, 14.0, -4.0).head(-24.0, -34.0, 0.0).feet(-0.50, 0.20, 0.36, -2.42).go(0.0, 1.32).pole(0.12, 2.40, -2.02, -1.0, -18.0).both(-1.42).hold(),
            // And now he seems to be done.
            at(1.72).hips(0.02, -0.26, 0.30).lean(4.0, 30.0, 0.0).back(10.0, 18.0, 0.0).head(-2.0, -46.0, 2.0).feet(-0.52, -0.60, 0.38, -2.42).go(0.0, 1.50).pole(0.50, 3.16, -0.62, -3.0, -13.0).both(-1.12).hold(),
            at(2.24).hips(0.06, -0.52, 0.52).lean(8.0, 38.0, 4.0).back(12.0, 26.0, 4.0).head(-8.0, -56.0, 0.0).feet(-0.52, -0.60, 0.38, -2.42).go(0.0, 1.50).pole(0.56, 3.10, -0.36, -3.0, -17.0).both(-1.05).hold(),
            // There is always a third.
            at(2.42).hips(0.02, -0.98, -0.12).lean(26.0, 20.0, -2.0).back(24.0, 8.0, -4.0).head(-30.0, -24.0, 0.0).left_foot(-0.54, 0.0, -0.60, 24.0, 14.0, 16.0).right_foot(0.36, 0.0, -4.02, 0.0, 6.0, 0.0).go(0.0, 2.72).pole(0.06, 2.14, -2.16, 0.0, -16.0).both(-1.45).hold(),
            at(2.86).hips(0.02, -1.00, -0.08).lean(28.0, 20.0, -2.0).back(27.0, 8.0, -4.0).head(-26.0, -24.0, 0.0).left_foot(-0.54, 0.0, -0.60, 24.0, 14.0, 16.0).right_foot(0.36, 0.0, -4.02, 0.0, 6.0, 0.0).go(0.0, 2.74).pole(0.08, 2.00, -2.06, 0.0, -19.0).both(-1.42).hold(),
            at(3.36).hips(0.02, -0.46, 0.14).lean(12.0, 26.0, 0.0).back(18.0, 14.0, 0.0).head(-10.0, -36.0, 0.0).feet(-0.50, -2.70, 0.38, -4.02).go(0.0, 3.30).pole(0.30, 2.80, -1.34, -3.0, -17.0).both(-1.38),
            ready(3.80).feet(-0.50, -2.88, 0.40, -3.92).go(0.0, 3.40).hold(),
        ]),
        Act::Hook => (vec![(0.98, 1.22)], vec![
            ready(0.00),
            // Out over the head of whoever it is, almost gently.
            at(0.56).hips(0.06, -0.38, -0.10).lean(14.0, 20.0, -2.0).back(14.0, 10.0, -4.0).head(-14.0, -28.0, 0.0).feet(-0.46, 0.60, 0.40, -0.86).go(0.0, 0.20).pole(0.34, 3.34, -1.84, 3.0, -4.0).elbows(-0.8, -0.3, 0.4, 0.8, 0.6, 0.2).both(-1.45).hold(),
            at(0.82).hips(0.06, -0.38, -0.12).lean(14.0, 20.0, -2.0).back(14.0, 10.0, -4.0).head(-14.0, -28.0, 2.0).feet(-0.46, 0.60, 0.40, -0.86).go(0.0, 0.20).pole(0.33, 3.38, -1.88, 3.0, -3.0).elbows(-0.8, -0.3, 0.4, 0.8, 0.6, 0.2).both(-1.45).hold(),
            // Down behind you.
            at(0.94).hips(0.08, -0.62, -0.02).lean(18.0, 24.0, -2.0).back(18.0, 14.0, -4.0).head(-20.0, -34.0, 0.0).feet(-0.46, 0.60, 0.40, -0.86).go(0.0, 0.20).pole(0.30, 2.62, -1.78, 2.0, -22.0).elbows(-0.8, -0.3, 0.4, 0.8, 0.6, 0.2).both(-1.45),
            at(1.18).hips(0.14, -0.72, 0.62).lean(-2.0, -2.0, 4.0).back(4.0, -14.0, 4.0).head(0.0, 14.0, 0.0).feet(-0.46, 0.92, 0.40, -0.86).go(0.0, 0.10).pole(0.84, 2.76, -0.10, 8.0, -24.0).elbows(-0.8, -0.3, 0.4, 0.8, 0.1, 0.6).both(-0.78).hold(),
            at(1.62).hips(0.14, -0.60, 0.56).lean(0.0, -4.0, 4.0).back(6.0, -16.0, 4.0).head(0.0, 18.0, 4.0).feet(-0.46, 0.92, 0.40, -0.86).go(0.0, 0.10).pole(0.90, 2.86, 0.02, 12.0, -21.0).elbows(-0.8, -0.3, 0.4, 0.8, 0.1, 0.6).both(-0.78).hold(),
            ready(2.25).hold(),
        ]),
        Act::Notch => (vec![(0.62, 0.72)], vec![
            ready(0.00),
            at(0.34).hips(0.04, -0.28, 0.20).lean(6.0, 26.0, 0.0).back(12.0, 12.0, 0.0).head(-6.0, -36.0, -6.0).feet(-0.50, 0.52, 0.40, -0.52).pole(0.46, 3.10, -0.98, 12.0, -6.0).both(-1.30).hold(),
            at(0.56).hips(0.04, -0.28, 0.22).lean(6.0, 26.0, 0.0).back(12.0, 12.0, 0.0).head(-6.0, -36.0, -8.0).feet(-0.50, 0.52, 0.40, -0.52).pole(0.47, 3.12, -0.95, 14.0, -4.0).both(-1.30).hold(),
            // As if he were taking a thread off somebody's shoulder.
            at(0.67).hips(0.02, -0.40, 0.02).lean(12.0, 28.0, 0.0).back(16.0, 16.0, 0.0).head(-14.0, -40.0, -4.0).feet(-0.50, 0.52, 0.40, -0.62).pole(0.26, 2.72, -1.58, -7.0, -19.0).both(-1.42).hold(),
            at(0.86).hips(0.02, -0.26, 0.24).lean(4.0, 24.0, 0.0).back(8.0, 10.0, 0.0).head(-4.0, -32.0, 4.0).feet(-0.50, 0.52, 0.40, -0.56).pole(0.38, 3.36, -0.92, -4.0, 10.0).both(-1.20).hold(),
            at(1.24).hips(0.02, -0.24, 0.24).lean(4.0, 24.0, 0.0).back(9.0, 10.0, 0.0).head(-2.0, -32.0, 8.0).feet(-0.50, 0.52, 0.40, -0.56).pole(0.38, 3.40, -0.90, -5.0, 12.0).both(-1.20).hold(),
            ready(1.80).hold(),
        ]),
        Act::Heel => (vec![(0.98, 1.04)], vec![
            ready(0.00),
            at(0.54).hips(0.08, 0.02, -0.02).lean(0.0, 8.0, 0.0).back(-2.0, 4.0, 0.0).head(8.0, -10.0, 0.0).left_foot(-0.44, 0.00, 0.40, 8.0, 12.0, 8.0).right_foot(0.40, 0.00, -0.44, 8.0, 8.0, 8.0).pole(0.46, 4.36, -0.88, 0.0, 89.0).both(-0.74).hold(),
            at(0.86).hips(0.08, 0.09, -0.02).lean(-2.0, 8.0, 0.0).back(-6.0, 4.0, 0.0).head(12.0, -10.0, 0.0).left_foot(-0.44, 0.02, 0.40, 16.0, 12.0, 14.0).right_foot(0.40, 0.02, -0.44, 16.0, 8.0, 14.0).pole(0.46, 4.60, -0.88, 0.0, 89.0).both(-0.74).hold(),
            at(1.00).hips(0.10, -0.44, -0.02).lean(12.0, 8.0, 0.0).back(20.0, 4.0, 0.0).head(-4.0, -10.0, 0.0).feet(-0.50, 0.40, 0.44, -0.44).pole(0.44, 3.16, -1.00, 0.0, 89.0).both(-0.50).hold(),
            at(1.50).hips(0.10, -0.38, -0.02).lean(10.0, 8.0, 0.0).back(18.0, 4.0, 0.0).head(-2.0, -10.0, 0.0).feet(-0.50, 0.40, 0.44, -0.44).pole(0.44, 3.16, -1.00, 0.0, 89.0).both(-0.50).hold(),
            ready(2.05).hold(),
        ]),
        Act::Spin => (vec![(0.86, 1.44)], vec![
            ready(0.00),
            at(0.46).hips(0.06, -0.62, 0.10).lean(8.0, -28.0, 0.0).back(14.0, -34.0, 0.0).head(-8.0, 54.0, 0.0).feet(-0.60, 0.40, 0.52, -0.44).pole(1.12, 2.72, 0.00, 104.0, -11.0).both(-0.80).elbows(-0.9, -0.4, 0.2, 0.8, -0.5, 0.45),
            at(0.78).hips(0.06, -0.78, 0.10).lean(9.0, -32.0, 0.0).back(16.0, -40.0, 0.0).head(-10.0, 62.0, 0.0).feet(-0.60, 0.40, 0.52, -0.44).pole(1.16, 2.62, 0.10, 112.0, -12.0).both(-0.78).hold(),
            // Round, and the coat after him.
            at(0.98).hips(0.0, -0.46, 0.0).lean(10.0, 0.0, 0.0).back(10.0, -6.0, 0.0).head(-8.0, 24.0, 0.0).left_foot(-0.22, 0.16, 0.39, 20.0, 10.0, 0.0).right_foot(0.23, 0.00, -0.55, 14.0, 10.0, 10.0).go(0.0, 0.10).turn(100.0).pole(1.08, 2.62, -0.78, 62.0, -17.0).both(-0.72).elbows(-0.9, -0.4, 0.2, 0.8, -0.5, 0.45),
            at(1.18).hips(0.0, -0.40, 0.0).lean(10.0, 6.0, 0.0).back(8.0, 4.0, 0.0).head(-8.0, 10.0, 0.0).left_foot(0.55, 0.00, -0.24, 14.0, 10.0, 10.0).right_foot(-0.54, 0.18, -0.24, 24.0, 10.0, 0.0).go(0.0, 0.25).turn(220.0).pole(0.98, 2.58, -1.00, 50.0, -17.0).both(-0.78).elbows(-0.9, 0.6, -0.3, 0.8, -0.5, 0.45),
            at(1.42).hips(-0.06, -0.86, 0.02).lean(16.0, 26.0, 0.0).back(18.0, 26.0, 0.0).head(-20.0, -36.0, 0.0).feet(-0.66, 0.06, 0.56, -1.06).go(0.0, 0.40).turn(360.0).pole(0.16, 2.24, -1.44, -28.0, -17.0).both(-1.05),
            at(1.60).hips(-0.16, -0.92, 0.06).lean(16.0, 38.0, -2.0).back(18.0, 40.0, 0.0).head(-18.0, -58.0, 0.0).feet(-0.66, 0.06, 0.56, -1.06).go(0.0, 0.40).turn(360.0).pole(-0.60, 2.24, -1.00, -88.0, -12.0).both(-1.00).elbows(-0.8, -0.5, 0.45, 0.9, 0.1, 0.7).hold(),
            at(1.98).hips(-0.14, -0.80, 0.08).lean(16.0, 38.0, -2.0).back(22.0, 40.0, 0.0).head(-10.0, -58.0, 0.0).feet(-0.66, 0.06, 0.56, -1.06).go(0.0, 0.40).turn(360.0).pole(-0.60, 2.32, -0.92, -96.0, -12.0).both(-1.00).elbows(-0.8, -0.5, 0.45, 0.9, -0.4, 0.7).hold(),
            ready(2.60).feet(-0.50, 0.12, 0.40, -0.92).go(0.0, 0.40).turn(360.0).hold(),
        ]),
        Act::Step => (vec![], vec![
            dark(0.00),
            // Everything goes in: arms, coat, light.
            at(0.30).hips(0.0, -1.46, 0.10).lean(34.0, 0.0, 0.0).back(44.0, 0.0, 0.0).head(20.0, 0.0, 0.0).feet(-0.30, 0.50, 0.30, -0.44).pole(0.66, 1.96, -0.66, 176.0, 34.0).elbows(-0.5, -0.8, 0.3, 0.9, 0.2, 0.5).free(-0.10, 1.96, -0.98, 0.8, 0.5, 0.1).lids(1.0).lit(0.25).hold(),
            at(0.42).hips(0.0, -1.72, 0.10).lean(38.0, 0.0, 0.0).back(52.0, 0.0, 0.0).head(28.0, 0.0, 0.0).feet(-0.28, 0.46, 0.28, -0.40).pole(0.66, 1.74, -0.64, 178.0, 31.0).elbows(-0.5, -0.8, 0.3, 0.9, 0.2, 0.5).free(-0.10, 1.70, -1.00, 0.8, 0.5, 0.1).lids(1.0).lit(0.0).hold(),
            at(0.60).hips(0.0, -1.60, 0.10).lean(36.0, 0.0, 0.0).back(48.0, 0.0, 0.0).head(20.0, 0.0, 0.0).feet(-0.28, 0.46, 0.28, -0.40).pole(0.66, 1.86, -0.64, 176.0, 33.0).elbows(-0.5, -0.8, 0.3, 0.9, 0.2, 0.5).free(-0.10, 1.84, -1.00, 0.8, 0.5, 0.1).lids(1.0).lit(0.0).hold(),
            // First the eyes, then all of him, and he is so much taller than one remembers.
            at(0.98).hips(0.02, -0.30, 0.06).lean(10.0, -14.0, 0.0).back(22.0, -14.0, 0.0).head(8.0, 26.0, 6.0).feet(-0.40, 0.50, 0.40, -0.42).pole(1.04, 3.12, -0.10, 150.0, 34.0).elbows(-0.8, -0.4, 0.4, 0.9, 0.0, 0.5).free(-0.78, 3.10, -0.98, 0.5, 0.6, -0.6).open(0.9, 0.0).lit(1.0),
            at(1.15).hips(0.02, -0.20, 0.06).lean(8.0, -16.0, 0.0).back(20.0, -16.0, 0.0).head(12.0, 30.0, 8.0).feet(-0.40, 0.50, 0.40, -0.42).pole(1.06, 3.20, -0.06, 152.0, 36.0).elbows(-0.8, -0.4, 0.4, 0.9, 0.0, 0.5).free(-0.80, 3.16, -1.02, 0.5, 0.6, -0.6).open(0.9, 0.0).lit(1.0).hold(),
        ]),
        Act::Double => (vec![(0.68, 0.80), (1.00, 1.12)], vec![
            dark(0.00),
            at(0.34).hips(0.20, -0.92, 0.10).lean(14.0, -26.0, 2.0).back(22.0, -34.0, 2.0).head(-14.0, 54.0, 0.0).feet(-0.66, 0.44, 0.62, -0.50).pole(1.14, 1.96, 0.04, 122.0, -13.0).both(-0.66).elbows(-0.9, -0.9, 0.7, 0.8, -0.5, 0.45),
            at(0.60).hips(0.24, -1.00, 0.12).lean(14.0, -30.0, 2.0).back(23.0, -40.0, 2.0).head(-14.0, 62.0, 0.0).feet(-0.66, 0.44, 0.62, -0.50).pole(1.14, 1.88, 0.12, 130.0, -14.0).both(-0.62).elbows(0.6, -0.9, 0.7, 0.8, -0.5, 0.45).hold(),
            // Low.
            at(0.71).hips(0.04, -1.14, 0.02).lean(20.0, 4.0, 0.0).back(24.0, 4.0, 0.0).head(-26.0, -4.0, 0.0).feet(-0.70, 0.40, 0.62, -0.54).pole(0.52, 1.52, -1.32, 26.0, -16.5).both(-1.10),
            at(0.84).hips(-0.18, -0.96, 0.06).lean(15.0, 40.0, 0.0).back(18.0, 42.0, 0.0).head(-16.0, -58.0, 0.0).feet(-0.70, 0.40, 0.62, -0.54).pole(-0.88, 2.10, -0.76, -108.0, -6.0).both(-0.90).hold(),
            // And high, before one is down again.
            at(0.92).hips(-0.16, -0.66, 0.08).lean(10.0, 40.0, 0.0).back(12.0, 40.0, 0.0).head(-10.0, -56.0, 0.0).feet(-0.70, 0.40, 0.62, -0.54).pole(-0.70, 2.76, -0.84, -112.0, 2.0).both(-0.90).elbows(-0.8, -0.5, 0.45, 0.9, 0.1, 0.7).hold(),
            at(1.04).hips(0.02, -0.62, 0.02).lean(12.0, 6.0, 0.0).back(14.0, 6.0, 0.0).head(-14.0, -10.0, 0.0).feet(-0.70, 0.40, 0.62, -0.54).pole(0.12, 2.52, -1.48, -8.0, -16.0).both(-1.20),
            at(1.18).hips(0.20, -0.58, 0.08).lean(10.0, -26.0, 2.0).back(14.0, -34.0, 2.0).head(-10.0, 54.0, 0.0).feet(-0.70, 0.40, 0.62, -0.54).pole(1.14, 2.62, -0.10, 102.0, -7.0).both(-0.62).elbows(0.6, 0.6, 0.7, 0.8, -0.5, 0.45),
            at(1.46).hips(0.22, -0.58, 0.10).lean(10.0, -30.0, 2.0).back(16.0, -38.0, 2.0).head(-8.0, 60.0, 0.0).feet(-0.70, 0.40, 0.62, -0.54).pole(1.14, 2.60, 0.06, 124.0, -8.0).both(-0.56).elbows(-0.4, -0.4, 0.7, 0.8, -0.5, 0.45).hold(),
            dark(1.95).hold(),
        ]),
        Act::Flurry => (vec![(0.62, 0.70), (0.92, 1.00), (1.22, 1.30), (1.52, 1.62)], vec![
            dark(0.00),
            at(0.34).hips(0.08, -0.60, 0.22).lean(8.0, -6.0, 0.0).back(16.0, -12.0, 0.0).head(-8.0, 18.0, 0.0).feet(-0.50, 0.50, 0.44, -0.50).pole(0.86, 3.40, -0.50, 36.0, 26.0).both(-0.90),
            at(0.54).hips(0.10, -0.62, 0.28).lean(6.0, -10.0, 0.0).back(14.0, -16.0, 0.0).head(-6.0, 26.0, 0.0).feet(-0.50, 0.50, 0.44, -0.50).pole(0.92, 3.60, -0.36, 44.0, 34.0).both(-0.90).hold(),
            // Down to his left,
            at(0.67).hips(0.0, -0.80, -0.02).lean(18.0, 20.0, 0.0).back(20.0, 18.0, 0.0).head(-20.0, -32.0, 0.0).feet(-0.50, 0.42, 0.40, -0.98).go(0.0, 0.30).pole(0.00, 2.30, -1.56, -24.0, -17.0).both(-1.25),
            at(0.79).hips(-0.06, -0.76, 0.06).lean(14.0, 32.0, 0.0).back(16.0, 32.0, 0.0).head(-14.0, -50.0, 0.0).feet(-0.50, 0.42, 0.40, -0.98).go(0.0, 0.34).pole(-0.42, 2.48, -1.10, -72.0, -12.0).both(-1.05).elbows(-0.8, -0.5, 0.45, 0.9, 0.1, 0.7).hold(),
            // back up to his right,
            at(0.97).hips(0.04, -0.66, 0.02).lean(12.0, 8.0, 0.0).back(14.0, 4.0, 0.0).head(-12.0, -10.0, 0.0).feet(-0.46, -0.30, 0.40, -0.98).go(0.0, 0.62).pole(0.44, 2.66, -1.42, 8.0, -14.0).both(-1.20),
            at(1.09).hips(0.10, -0.62, 0.14).lean(8.0, -14.0, 0.0).back(12.0, -18.0, 0.0).head(-8.0, 28.0, 0.0).feet(-0.46, -0.30, 0.40, -0.98).go(0.0, 0.66).pole(0.98, 3.06, -0.70, 58.0, 4.0).both(-0.90).hold(),
            // straight ahead,
            at(1.26).hips(0.02, -0.84, -0.06).lean(20.0, 22.0, 0.0).back(22.0, 12.0, 0.0).head(-24.0, -30.0, 0.0).feet(-0.46, -0.30, 0.40, -1.66).go(0.0, 0.98).pole(0.16, 2.26, -1.92, 0.0, -16.0).both(-1.40).hold(),
            at(1.40).hips(0.04, -0.40, 0.18).lean(-2.0, 20.0, 0.0).back(-4.0, 12.0, 0.0).head(2.0, -28.0, 0.0).feet(-0.46, -0.30, 0.40, -1.66).go(0.0, 1.02).pole(0.30, 4.30, -0.60, 0.0, 80.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.05).hold(),
            // and down.
            at(1.57).hips(0.06, -1.00, -0.02).lean(24.0, 24.0, -4.0).back(26.0, 14.0, -6.0).head(-26.0, -36.0, 0.0).feet(-0.46, -0.54, 0.44, -2.10).go(0.0, 1.30).pole(0.06, 1.94, -1.62, 0.0, -21.0).both(-1.36).hold(),
            at(1.96).hips(0.06, -0.94, 0.02).lean(22.0, 24.0, -4.0).back(28.0, 14.0, -6.0).head(-20.0, -36.0, 0.0).feet(-0.46, -0.54, 0.44, -2.10).go(0.0, 1.30).pole(0.08, 2.02, -1.56, 0.0, -21.0).both(-1.36).hold(),
            dark(2.50).feet(-0.46, -0.68, 0.38, -1.90).go(0.0, 1.30).hold(),
        ]),
        Act::Tired1 => (vec![(1.52, 1.86)], vec![
            spent(0.00),
            at(0.80).hips(0.16, -0.46, 0.16).lean(10.0, -16.0, 0.0).back(26.0, -22.0, 2.0).head(-8.0, 34.0, 4.0).feet(-0.52, 0.42, 0.50, -0.34).pole(1.04, 2.56, -0.14, 96.0, -21.0).both(-0.58).elbows(-0.4, -0.4, 0.7, 0.8, -0.5, 0.45),
            at(1.40).hips(0.20, -0.58, 0.20).lean(12.0, -24.0, 2.0).back(30.0, -30.0, 2.0).head(-8.0, 48.0, 6.0).feet(-0.52, 0.42, 0.50, -0.34).pole(1.10, 2.34, 0.04, 112.0, -24.0).both(-0.52).elbows(-0.9, 0.1, 0.2, 0.8, -0.5, 0.45).hold(),
            // It is the same sweep. The fire drags over the stones.
            at(1.66).hips(0.06, -0.78, 0.10).lean(18.0, 0.0, 0.0).back(32.0, 0.0, 0.0).head(-18.0, 0.0, 4.0).feet(-0.56, 0.40, 0.50, -0.40).pole(0.62, 1.80, -1.16, 32.0, -22.0).both(-1.10),
            at(1.90).hips(-0.06, -0.72, 0.08).lean(18.0, 18.0, 0.0).back(32.0, 18.0, -2.0).head(-14.0, -28.0, 2.0).feet(-0.56, 0.40, 0.50, -0.40).pole(-0.12, 1.94, -1.30, -30.0, -24.0).both(-1.15),
            at(2.20).hips(-0.08, -0.66, 0.08).lean(20.0, 22.0, 0.0).back(36.0, 20.0, -2.0).head(0.0, -30.0, 4.0).feet(-0.56, 0.40, 0.50, -0.40).pole(-0.28, 2.02, -1.20, -42.0, -26.5).both(-1.10).hold(),
            at(2.80).hips(-0.06, -0.60, 0.10).lean(20.0, 18.0, 0.0).back(38.0, 16.0, -2.0).head(10.0, -22.0, 6.0).feet(-0.56, 0.40, 0.50, -0.40).pole(-0.24, 2.06, -1.18, -40.0, -27.0).both(-1.10).hold(),
            spent(3.80).hold(),
        ]),
        Act::Tired2 => (vec![(2.74, 2.98)], vec![
            spent(0.00),
            // Up with it. Not quite.
            at(0.90).hips(0.04, -0.20, 0.10).lean(4.0, 14.0, 0.0).back(12.0, 6.0, 0.0).head(-2.0, -18.0, 0.0).feet(-0.42, 0.50, 0.40, -0.40).pole(0.42, 3.80, -0.98, 0.0, 58.0).both(-0.95),
            at(1.30).hips(0.06, -0.34, 0.12).lean(8.0, 14.0, 0.0).back(20.0, 6.0, 0.0).head(6.0, -18.0, 2.0).feet(-0.42, 0.50, 0.40, -0.40).pole(0.42, 3.48, -1.06, 0.0, 44.0).both(-0.95).hold(),
            // Now.
            at(2.20).hips(0.02, 0.00, 0.14).lean(-6.0, 20.0, 0.0).back(-8.0, 12.0, 0.0).head(8.0, -32.0, 0.0).left_foot(-0.42, 0.02, 0.54, 10.0, 12.0, 8.0).right_foot(0.40, 0.02, -0.38, 10.0, 6.0, 8.0).pole(0.30, 4.90, -0.24, 0.0, 104.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.00).hold(),
            at(2.60).hips(0.02, 0.02, 0.18).lean(-8.0, 20.0, 0.0).back(-10.0, 12.0, 0.0).head(10.0, -32.0, 0.0).left_foot(-0.42, 0.02, 0.54, 12.0, 12.0, 10.0).right_foot(0.40, 0.02, -0.38, 12.0, 6.0, 10.0).pole(0.30, 4.92, -0.16, 0.0, 110.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.00).hold(),
            at(2.80).hips(0.10, -0.40, 0.06).lean(8.0, 22.0, -2.0).back(10.0, 12.0, -2.0).head(-8.0, -32.0, 0.0).feet(-0.42, 0.54, 0.44, -0.72).pole(0.24, 3.70, -1.46, 0.0, 26.0).both(-1.20),
            at(2.98).hips(0.16, -1.04, 0.10).lean(24.0, 26.0, -6.0).back(34.0, 14.0, -8.0).head(-20.0, -36.0, 4.0).feet(-0.42, 0.74, 0.50, -0.92).pole(0.08, 1.92, -1.44, 0.0, -24.0).both(-1.30).hold(),
            // He stays down a while, and holds on to what he has just swung.
            at(3.80).hips(0.16, -1.10, 0.12).lean(28.0, 26.0, -6.0).back(42.0, 14.0, -8.0).head(18.0, -30.0, 8.0).feet(-0.42, 0.74, 0.50, -0.92).pole(0.10, 1.92, -1.40, 0.0, -24.5).both(-1.30).lids(1.0).hold(),
            at(4.60).hips(0.14, -1.02, 0.12).lean(26.0, 24.0, -6.0).back(38.0, 12.0, -6.0).head(4.0, -28.0, 6.0).feet(-0.42, 0.74, 0.50, -0.92).pole(0.10, 1.94, -1.40, 0.0, -24.5).both(-1.30).hold(),
            spent(5.80).hold(),
        ]),
        Act::Tired3 => (vec![], vec![
            spent(0.00),
            at(1.10).hips(0.06, -0.30, 0.16).lean(8.0, 18.0, 0.0).back(22.0, 10.0, 0.0).head(-4.0, -26.0, 2.0).feet(-0.44, 0.50, 0.40, -0.44).pole(0.40, 3.20, -0.96, 0.0, 14.0).both(-1.20),
            at(1.90).hips(0.06, -0.32, 0.22).lean(8.0, 20.0, 0.0).back(24.0, 12.0, 0.0).head(-6.0, -30.0, 2.0).feet(-0.44, 0.50, 0.40, -0.44).pole(0.42, 3.22, -0.84, 0.0, 6.0).both(-1.20).hold(),
            // It points at somebody. Then it is too heavy to point at anybody.
            at(2.90).hips(0.06, -0.36, 0.18).lean(10.0, 18.0, 0.0).back(28.0, 10.0, 0.0).head(4.0, -26.0, 4.0).feet(-0.44, 0.50, 0.40, -0.44).pole(0.38, 2.92, -0.98, -4.0, -20.0).both(-1.20),
            at(3.90).hips(0.06, -0.38, 0.14).lean(12.0, 16.0, 0.0).back(32.0, 8.0, 0.0).head(14.0, -20.0, 6.0).feet(-0.44, 0.50, 0.40, -0.44).pole(0.42, 2.72, -0.90, -12.0, -40.0).both(-1.10).hold(),
            at(5.20).hips(0.06, -0.34, 0.12).lean(12.0, 14.0, 0.0).back(33.0, 6.0, 0.0).head(18.0, -14.0, 6.0).feet(-0.44, 0.50, 0.40, -0.44).pole(0.50, 2.74, -0.80, -12.0, -40.5).free(-0.52, 2.44, -0.52, 0.3, -0.2, -0.9).hold(),
        ]),
        Act::Stop => (vec![(1.32, 1.42)], vec![
            ready(0.00),
            at(0.62).hips(0.02, 0.00, 0.10).lean(-6.0, 22.0, 0.0).back(-10.0, 12.0, 0.0).head(4.0, -32.0, 0.0).feet(-0.44, 0.60, 0.40, -0.52).pole(0.36, 4.62, -0.62, 0.0, 74.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.05),
            at(1.00).hips(0.02, 0.10, 0.16).lean(-10.0, 24.0, 0.0).back(-16.0, 14.0, 0.0).head(12.0, -36.0, 0.0).left_foot(-0.40, 0.04, 0.60, 14.0, 12.0, 12.0).right_foot(0.40, 0.06, -0.40, 18.0, 6.0, 16.0).pole(0.30, 5.12, -0.12, 0.0, 112.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.00).hold(),
            at(1.20).hips(0.03, 0.13, 0.20).lean(-11.0, 25.0, 0.0).back(-18.0, 15.0, 0.0).head(14.0, -37.0, 0.0).left_foot(-0.40, 0.05, 0.60, 16.0, 12.0, 14.0).right_foot(0.40, 0.10, -0.36, 20.0, 6.0, 18.0).pole(0.30, 5.16, 0.00, 0.0, 118.0).elbows(-0.9, 0.0, 0.2, 0.9, 0.1, 0.2).both(-1.00).hold(),
            at(1.31).hips(0.10, -0.22, 0.06).lean(2.0, 26.0, -2.0).back(0.0, 14.0, -2.0).head(-2.0, -38.0, 0.0).left_foot(-0.34, 0.0, 0.80, 12.0, 12.0, 8.0).right_foot(0.48, 0.14, -0.80, 0.0, 6.0, 0.0).pole(0.22, 4.32, -1.42, 0.0, 40.0).both(-1.15),
            // There. A hand's breadth, and not a hair more.
            at(1.40).hips(0.08, -0.48, 0.00).lean(12.0, 26.0, -2.0).back(16.0, 14.0, -2.0).head(-14.0, -36.0, 0.0).feet(-0.34, 0.80, 0.48, -0.90).pole(0.20, 3.46, -1.50, 0.0, -16.5).both(-1.30).hold(),
            at(2.70).hips(0.08, -0.48, 0.00).lean(12.0, 26.0, -2.0).back(16.0, 14.0, -2.0).head(-14.0, -36.0, 0.0).feet(-0.34, 0.80, 0.48, -0.90).pole(0.20, 3.46, -1.50, 0.0, -16.5).both(-1.30).hold(),
            // A long breath in,
            at(3.70).hips(0.08, -0.42, 0.02).lean(9.0, 26.0, -2.0).back(9.0, 14.0, -2.0).head(-8.0, -36.0, 2.0).feet(-0.34, 0.80, 0.48, -0.90).pole(0.20, 3.50, -1.48, 0.0, -17.2).both(-1.30).mouth(0.12).hold(),
            // and out.
            at(5.20).hips(0.08, -0.52, 0.02).lean(13.0, 26.0, -2.0).back(23.0, 14.0, -2.0).head(-4.0, -36.0, 8.0).feet(-0.34, 0.80, 0.48, -0.90).pole(0.20, 3.46, -1.48, 0.0, -16.5).both(-1.30).hold(),
        ]),
        Act::Douse => (vec![], vec![
            stand(0.00),
            at(0.60).hips(0.0, -0.02, -0.04).lean(0.0, 6.0, 0.0).back(2.0, 6.0, 0.0).head(-18.0, -8.0, 0.0).feet(-0.28, 0.18, 0.28, -0.42).pole(0.30, 3.90, -0.80, 3.0, 40.0).both(-1.05).hold(),
            // A turn of the wrist.
            at(0.86).hips(0.0, -0.04, -0.06).lean(1.0, 6.0, 0.0).back(3.0, 6.0, 0.0).head(-16.0, -8.0, 0.0).feet(-0.28, 0.18, 0.28, -0.42).pole(0.18, 3.90, -0.88, -3.0, 34.5).elbows(-0.8, -0.5, 0.45, 0.9, 0.3, 0.2).both(-1.05).hold(),
            at(1.16).hips(0.0, -0.06, 0.0).lean(3.0, 6.0, 0.0).back(12.0, 2.0, 0.0).head(8.0, -4.0, 2.0).feet(-0.28, 0.18, 0.28, -0.42).pole(0.40, 3.70, -0.70, 8.0, 52.0).both(-1.05).hold(),
            stand(1.90).hold(),
        ]),
        Act::Excuse => (vec![], vec![
            ready(0.00),
            // He sees it before he turns, and says so with his whole back.
            at(0.40).hips(0.0, -0.10, 0.04).lean(4.0, 34.0, 0.0).back(8.0, 34.0, 0.0).head(2.0, 40.0, 0.0).left_foot(-0.50, 0.00, 0.52, 0.0, 12.0, 0.0).right_foot(-0.11, 0.20, -0.59, 16.0, 8.0, 0.0).turn(26.0).pole(0.62, 3.20, -0.86, 10.0, 34.0).both(-0.85),
            at(0.72).hips(0.0, -0.08, 0.02).lean(3.0, 20.0, 0.0).back(6.0, 24.0, 0.0).head(-6.0, 26.0, 0.0).left_foot(-0.44, 0.00, 0.52, 18.0, 10.0, 14.0).right_foot(-0.32, 0.00, 0.24, 0.0, 8.0, 0.0).turn(108.0).pole(0.56, 3.62, -0.88, 6.0, 48.0).both(-0.90),
            at(0.92).hips(0.0, -0.02, 0.00).lean(0.0, 8.0, 0.0).back(0.0, 10.0, 0.0).head(-16.0, 8.0, 0.0).left_foot(0.02, 0.20, 0.50, 10.0, 10.0, 0.0).right_foot(-0.32, 0.00, 0.24, 0.0, 8.0, 0.0).turn(160.0).pole(0.44, 4.00, -0.88, 3.0, 46.0).both(-0.95),
            // Both arms up. Anybody could.
            at(1.22).hips(0.0, 0.06, -0.06).lean(-3.0, 2.0, 0.0).back(-8.0, 2.0, 0.0).head(-24.0, -4.0, 0.0).left_foot(0.40, 0.02, -0.20, 8.0, 12.0, 6.0).right_foot(-0.34, 0.02, 0.24, 8.0, 8.0, 6.0).turn(180.0).pole(0.46, 5.00, -0.72, -2.0, 18.0).elbows(-0.9, 0.2, 0.1, 0.9, 0.2, 0.1).both(-0.92).hold(),
            at(2.55).hips(0.0, 0.08, -0.08).lean(-3.0, 2.0, 0.0).back(-9.0, 2.0, 0.0).head(-26.0, -4.0, 4.0).left_foot(0.40, 0.02, -0.20, 10.0, 12.0, 8.0).right_foot(-0.34, 0.02, 0.24, 10.0, 8.0, 8.0).turn(180.0).pole(0.46, 5.04, -0.76, -2.0, 17.5).elbows(-0.9, 0.2, 0.1, 0.9, 0.2, 0.1).both(-0.92).hold(),
            at(2.95).hips(0.0, -0.04, 0.0).lean(2.0, -8.0, 0.0).back(4.0, -18.0, 0.0).head(-4.0, -34.0, 0.0).left_foot(0.40, 0.00, -0.20, 0.0, 12.0, 0.0).right_foot(-0.34, 0.00, 0.24, 0.0, 8.0, 0.0).turn(180.0).pole(0.52, 3.90, -0.84, 8.0, 42.0).both(-0.95),
            at(3.20).hips(0.0, -0.10, 0.02).lean(4.0, -16.0, 0.0).back(8.0, -22.0, 0.0).head(-2.0, -30.0, 0.0).left_foot(0.35, 0.18, 0.26, 14.0, 12.0, 0.0).right_foot(-0.34, 0.00, 0.24, 0.0, 8.0, 0.0).turn(128.0).pole(0.60, 3.40, -0.90, 14.0, 30.0).both(-0.95),
            at(3.46).hips(0.0, -0.16, 0.04).lean(6.0, 0.0, 0.0).back(12.0, 0.0, 0.0).head(-4.0, -10.0, 0.0).left_foot(-0.50, 0.00, 0.52, 0.0, 12.0, 0.0).right_foot(-0.24, 0.18, -0.51, 14.0, 8.0, 0.0).turn(52.0).pole(0.50, 3.13, -1.06, 6.0, 4.0).both(-1.15),
            ready(3.90).hold(),
        ]),
        Act::Excuse2 => (vec![], vec![
            ready(0.00),
            // The same lamp. This time it is behind him, and he stays where he is.
            at(0.55).hips(0.10, -0.16, 0.16).lean(2.0, -20.0, 0.0).back(6.0, -28.0, 0.0).head(0.0, 44.0, -4.0).feet(-0.50, 0.44, 0.44, -0.44).pole(0.88, 3.90, -0.28, 40.0, 78.0).elbows(-0.8, -0.4, 0.4, 0.9, 0.2, 0.2).both(-0.70),
            at(0.95).hips(0.12, -0.10, 0.18).lean(0.0, -26.0, 0.0).back(2.0, -32.0, 0.0).head(2.0, 54.0, -8.0).feet(-0.50, 0.44, 0.44, -0.44).pole(0.86, 4.40, -0.06, 176.0, 28.0).elbows(-0.8, -0.4, 0.4, 0.9, 0.1, 0.2).free(-0.62, 3.22, -0.96, 0.4, 0.7, -0.6).open(0.8, 0.0).hold(),
            at(1.60).hips(0.12, -0.10, 0.18).lean(0.0, -26.0, 0.0).back(2.0, -32.0, 0.0).head(6.0, 54.0, -12.0).feet(-0.50, 0.44, 0.44, -0.44).pole(0.86, 4.42, -0.04, 178.0, 27.5).elbows(-0.8, -0.4, 0.4, 0.9, -0.9, 0.2).free(-0.62, 3.26, -0.98, 0.4, 0.7, -0.6).open(0.8, 0.0).hold(),
            at(1.95).hips(0.08, -0.14, 0.14).lean(4.0, -6.0, 0.0).back(8.0, -10.0, 0.0).head(-4.0, 12.0, -4.0).feet(-0.50, 0.44, 0.44, -0.44).pole(0.74, 4.05, -0.50, 60.0, 70.0).elbows(-0.8, -0.4, 0.4, 0.9, 0.1, 0.2).both(-0.80),
            ready(2.40).hold(),
        ]),
        Act::Turn => (vec![], vec![
            ready(0.00),
            // Something has gone out behind him. He feels that in his neck.
            at(0.30).hips(0.0, -0.18, 0.08).lean(6.0, 34.0, 0.0).back(10.0, 34.0, 0.0).head(0.0, 52.0, -4.0).feet(-0.50, 0.52, 0.40, -0.52).pole(0.44, 3.00, -1.08, 4.0, -2.0).both(-1.20).hold(),
            at(0.62).hips(0.0, -0.10, 0.04).lean(4.0, 30.0, 0.0).back(8.0, 30.0, 0.0).head(-4.0, 40.0, 0.0).left_foot(-0.50, 0.00, 0.52, 0.0, 12.0, 0.0).right_foot(-0.11, 0.20, -0.59, 16.0, 8.0, 0.0).turn(34.0).pole(0.66, 3.10, -0.86, 20.0, 30.0).both(-0.90),
            at(0.92).hips(0.0, -0.08, 0.02).lean(3.0, 18.0, 0.0).back(8.0, 18.0, 0.0).head(-6.0, 22.0, 0.0).left_foot(-0.44, 0.00, 0.52, 18.0, 10.0, 14.0).right_foot(-0.27, 0.00, 0.09, 0.0, 8.0, 0.0).turn(116.0).pole(0.74, 3.24, -0.74, 40.0, 58.0).both(-0.50),
            at(1.14).hips(0.02, -0.06, 0.02).lean(3.0, 8.0, 0.0).back(10.0, 4.0, 0.0).head(-8.0, 6.0, 0.0).left_foot(0.02, 0.18, 0.48, 10.0, 10.0, 0.0).right_foot(-0.27, 0.00, 0.09, 0.0, 8.0, 0.0).turn(164.0).pole(0.86, 3.18, -0.52, 70.0, 80.0).free(-0.40, 3.20, -0.10, -0.3, 0.6, -0.4),
            stand(1.50).feet(0.27, -0.13, -0.27, 0.09).turn(180.0).head(-14.0, 0.0, 1.0).hold(),
        ]),
        Act::Listen => (vec![], vec![
            stand(0.00),
            at(0.55).hips(0.05, -0.05, 0.02).lean(2.0, 5.0, 1.0).back(4.0, -8.0, -1.5).head(-10.0, -26.0, -10.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, -0.1, 0.6, 0.8, -0.5, 0.5).free(-0.62, 3.36, -0.96, 0.6, 0.3, -0.7).open(1.0, 0.0).hold(),
            // Not now. There might be somebody.
            at(2.30).hips(0.05, -0.04, 0.0).lean(2.0, 5.0, 1.0).back(2.0, -10.0, -1.5).head(-14.0, -30.0, -13.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, -0.1, 0.6, 0.8, -0.5, 0.5).free(-0.62, 3.44, -1.00, 0.6, 0.3, -0.7).open(1.0, 0.0).hold(),
            at(3.00).hips(0.05, -0.08, 0.02).lean(4.0, 5.0, 1.0).back(18.0, -6.0, -1.5).head(12.0, -6.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, -0.1, 0.6, 0.8, -0.5, 0.5).free(-0.70, 2.78, -0.50, 0.4, 0.0, -0.9).open(0.4, 0.0),
            stand(3.80).hold(),
        ]),
        Act::Look => (vec![], vec![
            stand(0.00),
            at(0.50).hips(0.06, -0.06, 0.02).lean(4.0, 2.0, 1.0).back(16.0, -2.0, 0.0).head(20.0, 0.0, -4.0).feet(-0.30, 0.13, 0.30, -0.09).pole(0.92, 3.17, -0.46, 90.0, 88.5).elbows(-0.9, -0.1, 0.6, 0.8, -0.5, 0.5).free(-0.42, 2.90, 0.02, -0.2, 0.3, -0.8),
            // Down and down. The pole stays where it is, or he would not come up again.
            at(1.55).hips(0.06, -0.66, 0.74).lean(48.0, 0.0, 0.0).back(46.0, 0.0, 0.0).head(-50.0, 0.0, -6.0).feet(-0.42, 0.16, 0.42, -0.20).pole(1.00, 3.15, -0.80, 80.0, 86.0).elbows(-0.8, -0.2, 0.2, 0.8, 0.4, 0.2).free(-0.44, 1.98, -0.36, 0.4, 0.2, -0.8).open(0.3, 0.0),
            at(1.90).hips(0.06, -0.72, 0.78).lean(50.0, 0.0, 0.0).back(50.0, 0.0, 0.0).head(-58.0, 0.0, -8.0).feet(-0.42, 0.16, 0.42, -0.20).pole(1.00, 3.15, -0.80, 80.0, 86.0).elbows(-0.8, -0.2, 0.2, 0.8, 0.4, 0.2).free(-0.44, 1.92, -0.36, 0.4, 0.2, -0.8).open(0.3, 0.0).hold(),
            // A little to one side, the way one looks at a word one used to know.
            at(3.20).hips(0.06, -0.74, 0.78).lean(50.0, 0.0, 0.0).back(51.0, 0.0, 0.0).head(-58.0, 4.0, 12.0).feet(-0.42, 0.16, 0.42, -0.20).pole(1.00, 3.15, -0.80, 80.0, 86.0).elbows(-0.8, -0.2, 0.2, 0.8, 0.4, 0.2).free(-0.44, 1.90, -0.36, 0.4, 0.2, -0.8).open(0.3, 0.0).hold(),
            at(4.40).hips(0.06, -0.74, 0.78).lean(50.0, 0.0, 0.0).back(51.0, 0.0, 0.0).head(-58.0, 4.0, 12.0).feet(-0.42, 0.16, 0.42, -0.20).pole(1.00, 3.15, -0.80, 80.0, 86.0).elbows(-0.8, -0.2, 0.2, 0.8, 0.4, 0.2).free(-0.44, 1.90, -0.36, 0.4, 0.2, -0.8).open(0.3, 0.0).hold(),
            stand(5.80).hold(),
        ]),
        Act::Wait => (vec![], vec![
            ready(0.00),
            at(0.40).hips(0.10, -0.12, 0.06).lean(4.0, 8.0, 0.0).back(12.0, 0.0, 0.0).head(2.0, -14.0, 0.0).left_foot(-0.50, 0.0, 0.52, 14.0, 12.0, 10.0).right_foot(0.98, 0.12, -0.34, 6.0, 8.0, 0.0).go(0.36, 0.0).pole(0.70, 3.10, -0.84, 14.0, 30.0).both(-0.90),
            at(0.82).hips(0.06, -0.08, 0.02).lean(3.0, -4.0, 0.0).back(12.0, -8.0, 0.0).head(8.0, 18.0, -2.0).left_foot(0.20, 0.12, 0.34, 8.0, 12.0, 0.0).right_foot(1.36, 0.0, -0.10, 0.0, 14.0, 0.0).go(0.92, -0.04).pole(0.90, 3.19, -0.44, 60.0, 78.0).elbows(-0.9, -0.2, 0.5, 0.8, -0.5, 0.5).free(-0.30, 3.16, -0.46, 0.5, 0.2, -0.7),
            // He stands aside, heels together, and has all the time in the world.
            stand(1.20).hips(0.05, -0.07, 0.02).lean(4.0, -6.0, 0.0).back(19.0, -8.0, 0.0).head(16.0, 24.0, -4.0).feet(0.88, 0.17, 1.33, -0.05).go(1.10, -0.04).elbows(-0.9, -0.2, 0.5, 0.8, -0.5, 0.5).free(-0.02, 3.13, -0.66, 0.9, 0.2, -0.1).hold(),
            stand(2.40).hips(0.05, -0.07, 0.02).lean(4.0, -6.0, 0.0).back(19.0, -8.0, 0.0).head(15.0, 8.0, -4.0).feet(0.88, 0.17, 1.33, -0.05).go(1.10, -0.04).elbows(-0.9, -0.2, 0.5, 0.8, -0.5, 0.5).free(-0.02, 3.13, -0.66, 0.9, 0.2, -0.1).hold(),
        ]),
        Act::Onward => (vec![], vec![
            stand(0.00).hips(0.05, -0.07, 0.02).lean(4.0, -6.0, 0.0).back(19.0, -8.0, 0.0).head(15.0, 8.0, -4.0).feet(-0.22, 0.13, 0.23, -0.09).elbows(-0.9, -0.2, 0.5, 0.8, -0.5, 0.5).free(-0.02, 3.13, -0.66, 0.9, 0.2, -0.1),
            stand(0.35).hips(0.05, -0.04, 0.02).lean(2.0, 0.0, 0.0).back(9.0, -2.0, 0.0).head(2.0, 10.0, 0.0).feet(-0.22, 0.13, 0.23, -0.09).elbows(-0.9, -0.2, 0.5, 0.8, -0.5, 0.5).free(-0.30, 3.10, -0.60, 0.5, 0.2, -0.7).hold(),
            at(0.70).hips(-0.06, -0.14, 0.06).lean(5.0, 12.0, 0.0).back(12.0, 6.0, 0.0).head(-2.0, -14.0, 0.0).left_foot(-1.10, 0.14, 0.30, 8.0, 12.0, 0.0).right_foot(0.23, 0.0, -0.09, 14.0, 8.0, 10.0).go(-0.50, 0.0).pole(0.62, 3.10, -0.86, 14.0, 34.0).both(-0.95),
            at(1.02).hips(0.0, -0.20, 0.08).lean(7.0, 20.0, 0.0).back(14.0, 10.0, 0.0).head(-6.0, -28.0, 0.0).left_foot(-1.60, 0.0, 0.52, 0.0, 12.0, 0.0).right_foot(-0.40, 0.14, -0.40, 6.0, 8.0, 0.0).go(-1.00, 0.0).pole(0.42, 3.02, -1.12, 0.0, 0.0).both(-1.25),
            ready(1.40).feet(-1.60, 0.52, -0.70, -0.52).go(-1.10, 0.0).hold(),
        ]),
        Act::Kerb => (vec![], vec![
            // In the middle of a stride, and not slowly.
            at(0.00).hips(0.0, -0.20, -0.10).lean(20.0, 14.0, 0.0).back(16.0, -10.0, 0.0).head(-20.0, -4.0, 0.0).left_foot(-0.20, 0.62, 0.70, 60.0, 6.0, 0.0).right_foot(0.18, 0.0, -0.20, 0.0, 6.0, 0.0).pole(0.84, 2.80, -0.10, 164.0, 14.0).elbows(-0.8, -0.3, 0.5, 0.8, -0.1, 0.6).free(-0.52, 3.10, -0.96, 0.3, 0.6, -0.7),
            at(0.24).hips(0.0, -0.14, -0.10).lean(20.0, -12.0, 0.0).back(16.0, 10.0, 0.0).head(-20.0, 4.0, 0.0).left_foot(-0.20, 0.10, -1.90, -8.0, 6.0, 0.0).right_foot(0.18, 0.10, -0.20, 34.0, 6.0, 30.0).go(0.0, 1.10).pole(0.80, 2.90, 0.10, 166.0, 6.0).elbows(-0.8, -0.3, 0.5, 0.8, -0.1, 0.6).free(-0.60, 2.96, -0.40, 0.3, 0.2, -0.9),
            at(0.44).hips(0.0, -0.34, 0.10).lean(12.0, -4.0, 0.0).back(12.0, 4.0, 0.0).head(-14.0, 2.0, 0.0).left_foot(-0.22, 0.0, -1.98, 0.0, 6.0, 0.0).right_foot(0.22, 0.30, -2.00, 20.0, 6.0, 0.0).go(0.0, 2.05).pole(0.86, 2.90, 0.10, 166.0, 8.0).elbows(-0.8, -0.3, 0.5, 0.8, 0.0, 0.6).free(-0.50, 3.10, -0.90, 0.3, 0.4, -0.8),
            // There it ends. His feet know that before he does.
            at(0.62).hips(0.0, -0.30, -0.12).lean(20.0, 4.0, 0.0).back(18.0, 8.0, 0.0).head(-22.0, -6.0, 0.0).left_foot(-0.24, 0.0, -1.98, 20.0, 6.0, 16.0).right_foot(0.24, 0.0, -2.84, 0.0, 6.0, 0.0).go(0.0, 2.44).pole(0.96, 3.06, 0.10, 160.0, 14.0).elbows(-0.6, 0.0, 0.2, 0.9, 0.0, 0.5).free(-0.30, 3.56, -1.66, 0.5, 0.5, -0.4).open(1.0, 0.0),
            at(0.90).hips(0.0, -0.20, -0.52).lean(28.0, 10.0, 0.0).back(26.0, 16.0, 0.0).head(-34.0, -14.0, 0.0).left_foot(-0.26, 0.05, -2.70, 22.0, 8.0, 18.0).right_foot(0.26, 0.06, -2.85, 24.0, 6.0, 22.0).go(0.0, 2.60).pole(1.00, 3.13, 0.12, 156.0, 22.0).elbows(-0.6, 0.0, 0.2, 0.9, 0.1, 0.5).free(-0.20, 3.34, -2.12, 0.5, 0.6, -0.2).open(1.0, 0.0).hold(),
            at(1.15).hips(0.0, -0.20, -0.58).lean(29.0, 10.0, 0.0).back(28.0, 16.0, 0.0).head(-36.0, -14.0, 0.0).left_foot(-0.26, 0.06, -2.70, 26.0, 8.0, 22.0).right_foot(0.26, 0.07, -2.85, 28.0, 6.0, 26.0).go(0.0, 2.60).pole(1.00, 3.16, 0.04, 154.0, 26.0).elbows(-0.6, 0.0, 0.2, 0.9, 0.1, 0.5).free(-0.20, 3.28, -2.16, 0.5, 0.6, -0.2).open(1.0, 0.0).hold(),
            // Back on his heels. The hand stays out a moment longer than the rest of him.
            at(1.75).hips(0.02, -0.12, -0.12).lean(8.0, 10.0, 0.0).back(16.0, 14.0, 0.0).head(-12.0, -14.0, 0.0).feet(-0.26, -2.70, 0.26, -2.85).go(0.0, 2.62).pole(0.98, 3.16, -0.16, 130.0, 58.0).elbows(-0.7, -0.2, 0.2, 0.4, -0.4, 0.7).free(-0.26, 3.36, -1.62, 0.5, 0.6, -0.3).open(1.0, 0.0),
            at(2.60).hips(0.04, -0.08, 0.0).lean(4.0, 6.0, 0.0).back(16.0, 4.0, 0.0).head(0.0, -4.0, 0.0).feet(-0.26, -2.70, 0.26, -2.85).go(0.0, 2.64).pole(0.92, 3.17, -0.42, 96.0, 86.0).elbows(-0.8, -0.4, 0.3, 0.9, -0.2, 0.6).free(-0.44, 3.06, -1.10, 0.5, 0.4, -0.6).open(0.7, 0.0),
            stand(3.50).back(16.0, -2.0, -1.5).head(10.0, 0.0, 1.0).feet(-0.26, -2.70, 0.26, -2.85).go(0.0, 2.64).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.56, 2.72, -0.36, 0.3, -0.2, -0.9).hold(),
        ]),
        Act::Sit => (vec![], vec![
            stand(0.00),
            at(0.60).hips(0.04, -0.16, 0.04).lean(8.0, 0.0, 0.0).back(18.0, 6.0, 0.0).head(14.0, 24.0, 0.0).feet(-0.30, 0.12, 0.30, -0.06).pole(0.92, 3.17, -0.46, 90.0, 87.0).elbows(-0.9, -0.1, 0.6, 0.8, -0.5, 0.5).free(-0.50, 2.80, 0.12, -0.2, 0.2, -0.9),
            // One folds up the other way round from what one would think: first the knees, then the coat, then he.
            at(1.50).hips(0.04, -1.50, 0.62).lean(34.0, 0.0, 0.0).back(26.0, 0.0, 0.0).head(-14.0, 6.0, 0.0).feet(-0.32, -0.30, 0.32, -0.34).pole(0.88, 2.98, -0.82, 168.0, 70.0).elbows(-0.8, -0.2, 0.4, 0.8, 0.2, 0.3).free(-0.60, 1.62, 0.36, -0.2, -0.2, -0.9),
            at(2.30).hips(0.04, -2.76, 0.92).lean(8.0, 0.0, 0.0).back(34.0, 0.0, 0.0).head(-4.0, 8.0, 0.0).feet(-0.34, -0.96, 0.34, -0.90).pole(0.62, 2.30, 0.60, 174.0, 46.5).elbows(-0.8, -0.4, 0.3, 0.8, -0.4, 0.4).free(-0.56, 1.32, -0.02, 0.3, 0.1, -0.9),
            at(2.80).hips(0.04, -2.80, 0.94).lean(4.0, 0.0, 0.0).back(32.0, 2.0, 0.0).head(2.0, 14.0, 2.0).feet(-0.34, -0.96, 0.34, -0.90).pole(0.60, 2.28, 0.66, 174.0, 46.2).elbows(-0.8, -0.4, 0.3, 0.8, -0.4, 0.4).free(-0.46, 1.52, -0.12, 0.5, 0.1, -0.8).hold(),
            // And then he looks at whoever sits there, too.
            at(3.80).hips(0.04, -2.80, 0.94).lean(4.0, 0.0, 0.0).back(34.0, 8.0, 0.0).head(10.0, 34.0, 6.0).feet(-0.34, -0.96, 0.34, -0.90).pole(0.60, 2.28, 0.66, 174.0, 46.2).elbows(-0.8, -0.4, 0.3, 0.8, -0.4, 0.4).free(-0.46, 1.52, -0.12, 0.5, 0.1, -0.8).hold(),
        ]),
        Act::GetUp => (vec![], vec![
            at(0.00).hips(0.04, -2.80, 0.94).lean(4.0, 0.0, 0.0).back(34.0, 8.0, 0.0).head(10.0, 34.0, 6.0).feet(-0.34, -0.96, 0.34, -0.90).pole(0.60, 2.28, 0.66, 174.0, 46.2).elbows(-0.8, -0.4, 0.3, 0.8, -0.4, 0.4).free(-0.46, 1.52, -0.12, 0.5, 0.1, -0.8),
            at(0.55).hips(0.04, -2.72, 0.86).lean(26.0, 0.0, 0.0).back(36.0, 0.0, 0.0).head(-16.0, 6.0, 0.0).left_foot(-0.34, 0.0, -0.60, 0.0, 9.0, 0.0).right_foot(0.34, 0.0, -0.90, 0.0, 9.0, 0.0).pole(0.70, 2.54, 0.20, 172.0, 54.0).elbows(-0.8, -0.4, 0.3, 0.8, -0.2, 0.4).free(-0.46, 1.42, -0.20, 0.5, 0.1, -0.8),
            at(1.25).hips(0.04, -1.36, 0.36).lean(40.0, 0.0, 0.0).back(30.0, 0.0, 0.0).head(-20.0, 0.0, 0.0).left_foot(-0.34, 0.0, -0.20, 0.0, 9.0, 0.0).right_foot(0.34, 0.0, -0.60, 0.0, 9.0, 0.0).pole(0.90, 3.06, -0.70, 160.0, 76.0).elbows(-0.8, -0.2, 0.4, 0.8, 0.2, 0.3).free(-0.44, 1.84, -0.52, 0.4, 0.1, -0.8),
            at(1.95).hips(0.05, -0.30, 0.08).lean(14.0, 4.0, 0.0).back(24.0, -4.0, 0.0).head(-4.0, 0.0, 0.0).feet(-0.27, 0.13, 0.32, -0.20).pole(0.92, 3.17, -0.50, 100.0, 87.0).elbows(-0.9, -0.2, 0.5, 0.8, -0.4, 0.5).free(-0.46, 2.66, 0.02, -0.1, 0.1, -0.9),
            stand(2.70).hold(),
        ]),
        Act::Met => (vec![], vec![
            at(0.00).hips(0.02, -0.60, -0.06).lean(18.0, 22.0, 0.0).back(20.0, 12.0, 0.0).head(-22.0, -30.0, 0.0).feet(-0.50, 0.56, 0.42, -0.80).pole(0.18, 2.50, -1.70, -4.0, -16.0).both(-1.35),
            // Up and away with the pole, and the hat a moment behind.
            at(0.14).hips(0.06, -0.24, 0.34).lean(-12.0, 4.0, 4.0).back(-14.0, -8.0, 4.0).head(10.0, 4.0, 4.0).left_foot(-0.50, 0.0, 0.56, 0.0, 12.0, 0.0).right_foot(0.42, 0.16, -0.62, -10.0, 6.0, 0.0).pole(0.66, 4.10, -0.70, 34.0, 52.0).both(-0.95).hold(),
            at(0.52).hips(0.06, -0.52, 0.42).lean(6.0, 6.0, 4.0).back(18.0, -4.0, 2.0).head(6.0, 2.0, 4.0).feet(-0.50, 0.66, 0.44, -0.50).pole(0.72, 3.30, -0.68, 44.0, 14.0).both(-0.95).elbows(-0.9, -0.4, 0.2, 0.8, -0.5, 0.45),
            at(1.05).hips(0.06, -0.50, 0.38).lean(8.0, 8.0, 2.0).back(24.0, -2.0, 2.0).head(12.0, 0.0, 6.0).feet(-0.50, 0.66, 0.44, -0.50).pole(0.72, 3.02, -0.74, 40.0, -10.0).both(-0.95).hold(),
            ready(1.60).hold(),
        ]),
        Act::Stagger => (vec![], vec![
            ready(0.00),
            at(0.12).hips(0.0, -0.14, 0.36).lean(-14.0, 14.0, 6.0).back(-18.0, 6.0, 6.0).head(-14.0, -20.0, 8.0).left_foot(-0.50, 0.14, 0.70, -8.0, 12.0, 0.0).right_foot(0.40, 0.0, -0.52, 0.0, 8.0, 0.0).pole(0.80, 3.60, -0.60, 40.0, 40.0).free(-0.84, 3.70, -0.60, 0.3, 0.8, -0.3).open(1.0, 0.0).mouth(0.4),
            // One step back, one more, and there the pole has to help.
            at(0.42).hips(-0.06, -0.34, 0.10).lean(-4.0, 10.0, -4.0).back(6.0, 4.0, -4.0).head(2.0, -14.0, -6.0).left_foot(-0.62, 0.0, 1.10, 0.0, 16.0, 0.0).right_foot(0.36, 0.16, -0.20, 6.0, 8.0, 0.0).go(0.0, -0.55).pole(0.88, 3.20, -0.70, 60.0, 62.0).free(-0.90, 3.10, -0.50, 0.3, 0.5, -0.7).open(1.0, 0.0),
            at(0.78).hips(0.10, -0.62, 0.12).lean(16.0, 4.0, 2.0).back(30.0, -4.0, 2.0).head(16.0, 0.0, 4.0).feet(-0.62, 1.10, 0.42, 0.30).go(0.0, -0.80).pole(0.62, 3.08, -0.98, 60.0, 80.0).both(-0.52).hold(),
            at(1.90).hips(0.10, -0.68, 0.14).lean(18.0, 4.0, 2.0).back(34.0, -4.0, 2.0).head(20.0, 0.0, 6.0).feet(-0.62, 1.10, 0.42, 0.30).go(0.0, -0.80).pole(0.62, 3.08, -0.98, 60.0, 80.0).both(-0.52).hold(),
            ready(2.60).feet(-0.50, 1.32, 0.40, 0.28).go(0.0, -0.80).hold(),
        ]),
        Act::Knee => (vec![], vec![
            at(0.00).hips(0.10, -0.62, 0.12).lean(16.0, 4.0, 2.0).back(30.0, -4.0, 2.0).head(16.0, 0.0, 4.0).feet(-0.42, -0.10, 0.42, 0.10).pole(0.62, 3.08, -0.98, 60.0, 80.0).both(-0.52),
            at(0.55).hips(0.08, -1.34, 0.16).lean(12.0, 6.0, 0.0).back(26.0, 0.0, 0.0).head(10.0, 0.0, 0.0).left_foot(-0.44, 0.0, -0.96, 0.0, 10.0, 0.0).right_foot(0.38, 0.10, 0.92, 48.0, 4.0, 40.0).pole(0.54, 3.02, -0.98, 170.0, 74.0).both(-0.62),
            at(0.86).hips(0.06, -1.78, 0.10).lean(8.0, 6.0, 0.0).back(30.0, 0.0, 0.0).head(20.0, 0.0, 0.0).left_foot(-0.44, 0.0, -1.16, 0.0, 10.0, 0.0).right_foot(0.36, 0.14, 1.34, 74.0, 4.0, 58.0).pole(0.46, 2.92, -0.80, 172.0, 68.0).both(-0.70).hold(),
            at(2.20).hips(0.06, -1.80, 0.10).lean(8.0, 6.0, 0.0).back(36.0, 0.0, 0.0).head(30.0, 0.0, 4.0).left_foot(-0.44, 0.0, -1.16, 0.0, 10.0, 0.0).right_foot(0.36, 0.14, 1.34, 74.0, 4.0, 58.0).pole(0.46, 2.92, -0.80, 172.0, 68.0).both(-0.70).hold(),
        ]),
        Act::Breach => (vec![], vec![
            ready(0.00),
            // It goes through him from the feet up.
            at(0.16).hips(0.02, -0.02, 0.10).lean(-10.0, 8.0, 0.0).back(-26.0, 4.0, 0.0).head(-26.0, -6.0, 0.0).feet(-0.50, 0.52, 0.42, -0.40).pole(0.66, 3.56, -0.78, 30.0, 72.0).both(-0.46).mouth(0.7).hold(),
            at(0.50).hips(0.10, -0.74, 0.10).lean(18.0, 4.0, 4.0).back(34.0, 0.0, 6.0).head(18.0, 0.0, 6.0).feet(-0.56, 0.52, 0.52, -0.34).pole(0.56, 3.11, -1.02, 60.0, 80.0).both(-0.56).mouth(0.3),
            // He holds on. That is all he does for three seconds.
            at(0.90).hips(0.12, -0.86, 0.12).lean(20.0, 4.0, 4.0).back(38.0, 0.0, 6.0).head(24.0, 0.0, 8.0).feet(-0.56, 0.52, 0.52, -0.34).pole(0.56, 3.10, -1.04, 60.0, 78.5).both(-0.56).hold(),
            at(1.45).hips(0.04, -0.80, 0.12).lean(19.0, 6.0, -2.0).back(36.0, 2.0, -4.0).head(18.0, 0.0, -6.0).feet(-0.56, 0.52, 0.52, -0.34).pole(0.56, 3.11, -1.02, 60.0, 80.0).both(-0.56),
            at(2.05).hips(0.12, -0.92, 0.12).lean(21.0, 4.0, 4.0).back(40.0, 0.0, 6.0).head(26.0, 0.0, 8.0).feet(-0.56, 0.52, 0.52, -0.34).pole(0.56, 3.09, -1.04, 60.0, 78.0).both(-0.56),
            at(2.65).hips(0.06, -0.84, 0.12).lean(20.0, 6.0, 0.0).back(38.0, 2.0, 0.0).head(20.0, 0.0, 0.0).feet(-0.56, 0.52, 0.52, -0.34).pole(0.56, 3.10, -1.02, 60.0, 79.0).both(-0.56),
            at(3.20).hips(0.06, -0.80, 0.12).lean(18.0, 6.0, 0.0).back(34.0, 2.0, 0.0).head(10.0, 0.0, 0.0).feet(-0.56, 0.52, 0.52, -0.34).pole(0.56, 3.11, -1.00, 60.0, 80.0).both(-0.56).hold(),
            ready(3.90).hold(),
        ]),
        Act::Lower => (vec![], vec![
            // Where the blow stopped.
            at(0.00).hips(0.08, -0.52, 0.02).lean(13.0, 26.0, -2.0).back(23.0, 14.0, -2.0).head(-4.0, -36.0, 8.0).feet(-0.34, 0.80, 0.48, -0.90).pole(0.20, 3.46, -1.48, 0.0, -16.5).both(-1.30),
            at(0.70).hips(0.08, -0.46, 0.04).lean(10.0, 24.0, -2.0).back(18.0, 12.0, -2.0).head(-4.0, -32.0, 6.0).feet(-0.34, 0.80, 0.48, -0.90).pole(0.26, 3.52, -1.36, 8.0, -6.0).both(-1.25).hold(),
            // Up, aside, and down on its heel. It has never been set down so quietly.
            at(1.70).hips(0.08, -0.24, 0.06).lean(6.0, 12.0, 0.0).back(12.0, 6.0, 0.0).head(4.0, -14.0, 2.0).left_foot(-0.34, 0.0, 0.80, 10.0, 12.0, 8.0).right_foot(0.46, 0.0, -0.60, 0.0, 6.0, 0.0).pole(0.72, 3.34, -0.90, 46.0, 52.0).both(-0.80),
            at(2.60).hips(0.06, -0.12, 0.04).lean(4.0, 4.0, 0.0).back(17.0, -2.0, 0.0).head(14.0, -2.0, 0.0).left_foot(-0.32, 0.08, 0.50, 10.0, 12.0, 0.0).right_foot(0.40, 0.0, -0.36, 0.0, 8.0, 0.0).pole(0.90, 3.18, -0.52, 84.0, 86.0).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.42, 2.96, -0.56, 0.4, 0.1, -0.8).open(0.4, 0.0),
            stand(3.40).back(20.0, -4.0, -1.0).head(16.0, 0.0, 2.0).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.62, 2.68, -0.24, 0.3, -0.2, -0.9).open(0.3, 0.0).hold(),
        ]),
        Act::Hat => (vec![], vec![
            stand(0.00).back(20.0, -4.0, -1.0).head(16.0, 0.0, 2.0).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.62, 2.68, -0.24, 0.3, -0.2, -0.9).open(0.3, 0.0),
            // The hand finds the brim by itself. It has done this at every door.
            at(0.75).hips(0.05, -0.06, 0.02).lean(3.0, 4.0, 1.0).back(16.0, -2.0, 2.0).head(14.0, 6.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.1, 0.1, 0.8, -0.5, 0.5).free(-0.72, 4.42, -0.62, 0.9, 0.3, 0.1).open(0.5, 0.0),
            at(1.00).hips(0.05, -0.06, 0.02).lean(3.0, 4.0, 1.0).back(16.0, -2.0, 2.0).head(14.0, 6.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.1, 0.1, 0.8, -0.5, 0.5).free(-0.70, 4.52, -0.62, 0.9, 0.3, 0.1).open(0.0, 0.0).brim(33.0, 8.0, 7.0).hat(0.0).hold(),
            at(1.02).hips(0.05, -0.06, 0.02).lean(3.0, 4.0, 1.0).back(16.0, -2.0, 2.0).head(14.0, 6.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.1, 0.1, 0.8, -0.5, 0.5).free(-0.70, 4.52, -0.62, 0.9, 0.3, 0.1).open(0.0, 0.0).brim(33.0, 8.0, 7.0).hat(1.0).hold(),
            // Off, and one sees how much of him it was.
            at(1.60).hips(0.05, -0.08, 0.02).lean(3.0, 6.0, 1.0).back(18.0, 2.0, 2.0).head(22.0, 2.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.0, 0.1, 0.8, -0.5, 0.5).free(-1.14, 4.86, -0.60, 0.9, 0.3, 0.1).brim(18.0, -10.0, -28.0).hat(1.0),
            at(2.40).hips(0.05, -0.10, 0.02).lean(4.0, 6.0, 1.0).back(22.0, 0.0, 2.0).head(26.0, 0.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, -0.2, 0.2, 0.8, -0.5, 0.5).free(-1.12, 3.40, -0.72, 0.3, 0.1, -0.9).brim(6.0, -50.0, -74.0).hat(1.0),
            at(3.00).hips(0.05, -0.10, 0.02).lean(4.0, 5.0, 1.0).back(23.0, -2.0, 1.0).head(24.0, 0.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.80, 2.70, -0.36, 0.1, 0.0, -1.0).brim(0.0, -72.0, -90.0).hat(1.0).hold(),
            // Then he looks up, and there is no brim in the way.
            at(4.20).hips(0.05, -0.08, 0.02).lean(3.0, 5.0, 1.0).back(16.0, -2.0, 1.0).head(-4.0, 0.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.80, 2.72, -0.30, 0.1, 0.0, -1.0).brim(0.0, -72.0, -90.0).hat(1.0).hold(),
        ]),
        Act::Bow => (vec![], vec![
            at(0.00).hips(0.05, -0.08, 0.02).lean(3.0, 5.0, 1.0).back(16.0, -2.0, 1.0).head(-4.0, 0.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.80, 2.72, -0.30, 0.1, 0.0, -1.0).brim(0.0, -72.0, -90.0).hat(1.0),
            at(0.80).hips(0.05, -0.14, 0.26).lean(20.0, 4.0, 0.0).back(28.0, 0.0, 0.0).head(20.0, 0.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.92, 3.17, -0.50, 90.0, 88.0).elbows(-0.8, -0.3, 0.5, 0.8, -0.3, 0.5).free(-0.92, 2.60, 0.10, 0.1, 0.0, -1.0).brim(0.0, -80.0, -84.0).hat(1.0).lids(1.0).hold(),
            at(1.60).hips(0.05, -0.15, 0.28).lean(21.0, 4.0, 0.0).back(30.0, 0.0, 0.0).head(22.0, 0.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.92, 3.17, -0.50, 90.0, 88.0).elbows(-0.8, -0.3, 0.5, 0.8, -0.3, 0.5).free(-0.92, 2.60, 0.12, 0.1, 0.0, -1.0).brim(0.0, -80.0, -84.0).hat(1.0).lids(1.0).hold(),
            at(2.60).hips(0.05, -0.08, 0.02).lean(3.0, 5.0, 1.0).back(16.0, -2.0, 1.0).head(0.0, 0.0, 2.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.80, 2.72, -0.30, 0.1, 0.0, -1.0).brim(0.0, -72.0, -90.0).hat(1.0).hold(),
        ]),
        Act::HatOn => (vec![], vec![
            at(0.00).hips(0.05, -0.08, 0.02).lean(3.0, 5.0, 1.0).back(16.0, -2.0, 1.0).head(0.0, 0.0, 2.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.80, 2.72, -0.30, 0.1, 0.0, -1.0).brim(0.0, -72.0, -90.0).hat(1.0),
            at(0.55).hips(0.05, -0.08, 0.02).lean(4.0, 6.0, 1.0).back(18.0, 0.0, 2.0).head(16.0, 0.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, -0.2, 0.2, 0.8, -0.5, 0.5).free(-1.14, 3.60, -0.72, 0.3, 0.1, -0.9).brim(8.0, -46.0, -64.0).hat(1.0),
            at(1.05).hips(0.05, -0.06, 0.02).lean(3.0, 5.0, 1.0).back(16.0, 0.0, 2.0).head(16.0, 4.0, 2.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.0, 0.1, 0.8, -0.5, 0.5).free(-1.00, 4.84, -0.58, 0.9, 0.3, 0.1).brim(24.0, 0.0, -10.0).hat(1.0),
            at(1.38).hips(0.05, -0.06, 0.02).lean(3.0, 4.0, 1.0).back(16.0, -2.0, 2.0).head(14.0, 6.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.1, 0.1, 0.8, -0.5, 0.5).free(-0.70, 4.52, -0.62, 0.9, 0.3, 0.1).brim(33.0, 8.0, 7.0).hat(1.0).hold(),
            at(1.40).hips(0.05, -0.06, 0.02).lean(3.0, 4.0, 1.0).back(16.0, -2.0, 2.0).head(14.0, 6.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.1, 0.1, 0.8, -0.5, 0.5).free(-0.70, 4.52, -0.62, 0.9, 0.3, 0.1).brim(33.0, 8.0, 7.0).hat(0.0).hold(),
            // A tug to the front, for the wind.
            at(1.66).hips(0.05, -0.06, 0.02).lean(3.0, 4.0, 1.0).back(16.0, -2.0, 2.0).head(20.0, 6.0, 4.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.90, 3.17, -0.40, 90.0, 88.5).elbows(-0.9, 0.1, 0.1, 0.8, -0.5, 0.5).free(-0.70, 4.42, -0.66, 0.9, 0.3, 0.1).hold(),
            stand(2.50).hold(),
        ]),
        Act::Gives => (vec![], vec![
            stand(0.00),
            // From the pole into the hand, as one takes a bird.
            at(0.70).hips(0.05, -0.10, 0.04).lean(5.0, 0.0, 0.0).back(20.0, 0.0, 0.0).head(10.0, 4.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.86, 3.16, -0.50, 90.0, 87.0).elbows(-0.8, -0.4, 0.3, 0.8, -0.5, 0.5).free(-0.26, 3.36, -0.96, -0.6, 0.0, -0.8).open(0.6, 0.0).palm(0.0),
            at(1.10).hips(0.05, -0.12, 0.04).lean(6.0, 0.0, 0.0).back(22.0, 0.0, 0.0).head(16.0, 6.0, 0.0).feet(-0.27, 0.13, 0.27, -0.09).pole(0.86, 3.16, -0.50, 90.0, 87.0).elbows(-0.8, -0.4, 0.3, 0.8, -0.5, 0.5).free(-0.26, 3.30, -1.00, -0.6, 0.0, -0.8).open(0.7, 0.0).palm(1.0).hold(),
            // Down to somebody who is one metre eighty.
            at(2.10).hips(0.06, -1.30, 0.20).lean(26.0, 4.0, 0.0).back(26.0, 6.0, 0.0).head(-6.0, -6.0, 0.0).left_foot(-0.40, 0.0, -0.86, 0.0, 10.0, 0.0).right_foot(0.36, 0.08, 0.80, 44.0, 4.0, 36.0).pole(0.84, 3.05, -0.84, 170.0, 76.0).elbows(-0.8, -0.4, 0.3, 0.8, 0.3, 0.3).free(-0.16, 2.02, -1.62, -0.6, 0.0, -0.8).open(0.8, 0.0).palm(1.0),
            at(2.60).hips(0.06, -1.60, 0.16).lean(28.0, 4.0, 0.0).back(26.0, 6.0, 0.0).head(-32.0, -8.0, 0.0).left_foot(-0.40, 0.0, -0.98, 0.0, 10.0, 0.0).right_foot(0.36, 0.12, 1.16, 66.0, 4.0, 52.0).pole(0.84, 2.94, -0.86, 170.0, 69.0).elbows(-0.8, -0.4, 0.3, 0.8, 0.3, 0.3).free(-0.10, 1.52, -1.84, -0.6, 0.0, -0.8).open(0.9, 0.0).palm(1.0).hold(),
            at(4.40).hips(0.06, -1.62, 0.16).lean(28.0, 4.0, 0.0).back(27.0, 6.0, 0.0).head(-34.0, -8.0, 6.0).left_foot(-0.40, 0.0, -0.98, 0.0, 10.0, 0.0).right_foot(0.36, 0.12, 1.16, 66.0, 4.0, 52.0).pole(0.84, 2.94, -0.86, 170.0, 69.0).elbows(-0.8, -0.4, 0.3, 0.8, 0.3, 0.3).free(-0.10, 1.50, -1.84, -0.6, 0.0, -0.8).open(0.9, 0.0).palm(1.0).hold(),
            // The hand is empty, and stays there a little.
            at(5.20).hips(0.06, -1.62, 0.16).lean(28.0, 4.0, 0.0).back(28.0, 6.0, 0.0).head(-26.0, -8.0, 4.0).left_foot(-0.40, 0.0, -0.98, 0.0, 10.0, 0.0).right_foot(0.36, 0.12, 1.16, 66.0, 4.0, 52.0).pole(0.84, 2.94, -0.86, 170.0, 69.0).elbows(-0.8, -0.4, 0.3, 0.8, 0.3, 0.3).free(-0.14, 1.60, -1.70, -0.6, 0.0, -0.8).open(0.7, 0.0).palm(0.0).hold(),
            stand(6.80).elbows(-0.8, -0.4, 0.4, 0.8, -0.5, 0.5).free(-0.62, 2.68, -0.24, 0.3, -0.2, -0.9).open(0.3, 0.0).hold(),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::hal_things::DOWN;

    /// Goes through everything he does, sixty times a second: the instant, the row, and the skeleton in
    /// metres. What is wrong is said once for each move, at its worst, and for all of them together.
    fn all(mut f: impl FnMut(&mut Worst, f32, &Row, &Frame, &Solved)) {
        let mut wrong = vec![];
        for (a, name) in ACTS {
            let (_, keys) = score(a);
            let len = keys.last().unwrap().t;
            let mut worst = Worst::default();
            for i in 0..=(len * RATE).ceil() as usize {
                let t = i as f32 / RATE;
                let r = between(&keys, t);
                let q = frame(rig(), &r);
                worst.t = t;
                f(&mut worst, t, &r, &q, &rig().solve(&q.pose));
            }
            wrong.extend(worst.of.iter().map(|(what, by, t)| format!("{name} at {t:.2}: {what}, {by:.2} m")));
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }
    #[derive(Default)]
    struct Worst {
        t: f32,
        of: Vec<(&'static str, f32, f32)>,
    }
    impl Worst {
        /// `is` should not be more than `most`.
        fn most(&mut self, what: &'static str, is: f32, most: f32) {
            if is <= most {
                return;
            }
            match self.of.iter_mut().find(|w| w.0 == what) {
                Some(w) if w.1 < is => (w.1, w.2) = (is, self.t),
                Some(_) => {}
                None => self.of.push((what, is, self.t)),
            }
        }
    }

    #[test]
    fn acts_are_in_order_and_have_names() {
        for (i, a) in ACTS.iter().enumerate() {
            assert_eq!(a.0 as usize, i, "{}", a.1);
            assert_eq!(Act::named(a.1), Some(a.0));
            let (hits, keys) = score(a.0);
            assert!(keys.windows(2).all(|k| k[0].t < k[1].t), "{} goes back in time", a.1);
            assert!(hits.iter().all(|h| h.0 < h.1 && h.1 < keys.last().unwrap().t), "{}", a.1);
        }
    }

    #[test]
    fn the_pole_goes_where_the_hands_are() {
        all(|w, _, r, _, s| {
            let grip = held(rig(), s, R) * TALL;
            w.most("the right hand is off the pole", grip.distance(r.hand), 0.25);
            if r.on > 0.98 {
                w.most("the left hand is off the pole", (held(rig(), s, L) * TALL).distance(grip + way(r.way) * r.along), 0.25);
            }
        });
    }

    #[test]
    fn nothing_goes_through_the_stones() {
        all(|w, _, r, _, s| {
            let grip = held(rig(), s, R) * TALL;
            let (tip, heel) = (grip + way(r.way) * UP * TALL, grip - way(r.way) * DOWN * TALL);
            w.most("the heel of the pole goes into the ground", -heel.y, 0.10);
            w.most("the flame goes into the ground", -tip.y, 0.0);
            for f in FOOT {
                w.most("an ankle is too low", 0.20 - s.pos[f as usize].y * TALL, 0.10);
            }
        });
    }

    #[test]
    fn a_foot_that_stands_stays_where_it_is() {
        let mut last: Option<([Vec3; 2], [Vec3; 2])> = None;
        all(|w, t, r, q, s| {
            // In the world: he turns and walks, the foot does not.
            let at = [0, 1].map(|i| Quat::from_rotation_y(q.turn) * (s.pos[FOOT[i] as usize] * TALL) + v(q.go.x, 0.0, -q.go.y));
            if let (Some((was, told)), true) = (last, t > 0.0) {
                for i in 0..2 {
                    // Nobody told it to go anywhere.
                    if r.foot[i].distance(told[i]) < 1e-4 {
                        w.most("a foot slides", at[i].distance(was[i]), 0.075);
                    }
                }
            }
            last = Some((at, r.foot));
        });
    }

    #[test]
    fn nothing_jumps() {
        let mut last: Option<[Vec3; 4]> = None;
        all(|w, t, r, q, s| {
            let out = |p: Vec3| Quat::from_rotation_y(q.turn) * p + v(q.go.x, 0.0, -q.go.y);
            let grip = held(rig(), s, R) * TALL;
            let now = [out(grip + way(r.way) * UP * TALL), out(grip), out(s.pos[HEAD as usize] * TALL), out(held(rig(), s, L) * TALL)];
            if let (Some(was), true) = (last, t > 0.0) {
                // The flame is fast, everything else is five metres of old man.
                for (i, (what, most)) in [("the flame jumps", 2.1f32), ("the right hand jumps", 0.75), ("the head jumps", 0.30), ("the left hand jumps", 0.75)].into_iter().enumerate() {
                    w.most(what, now[i].distance(was[i]), most);
                }
            }
            last = Some(now);
        });
    }

    #[test]
    fn everybody_gets_a_warning() {
        for (a, name) in ACTS {
            let hits = score(a).0;
            let Some(first) = hits.first() else { continue };
            let least = match a {
                Act::Caught | Act::Stop | Act::Sweep | Act::Spin | Act::Heel | Act::Hook => 0.80,
                _ => 0.60,
            };
            assert!(first.0 >= least, "{name} lands after {:.2} s", first.0);
            // And nothing follows faster than one can answer.
            assert!(hits.windows(2).all(|h| h[1].0 - h[0].0 > 0.27), "{name}");
        }
        // A string keeps its beat, and the third thrust comes exactly one beat late.
        let beat = |a: Act| score(a).0.windows(2).map(|h| h[1].0 - h[0].0).collect::<Vec<_>>();
        assert!(beat(Act::Flurry).iter().all(|b| (b - 0.30).abs() < 0.01));
        let b = beat(Act::Thrusts);
        assert!((b[1] - 2.0 * b[0]).abs() < 0.06, "{b:?}");
    }

    #[test]
    fn a_lamp_is_found_wherever_it_is() {
        // On the road, on the Avenue, the last one, and one too high for anybody else.
        let mut wrong = vec![];
        for (a, t, x, z) in [(Act::Light, 1.7f32, 0.25f32, -3.7f32), (Act::Douse, 1.0, 0.25, -3.7), (Act::Excuse, 1.9, -0.40, 4.35), (Act::Excuse2, 1.2, 0.90, 3.40)] {
            for up in [5.0f32, 5.8, 6.4, 7.2] {
                let f = a.take().at(t);
                // Where the lamp is, seen from him as he stands by then.
                let lamp = Quat::from_rotation_y(-f.turn) * v(x - f.go.x, up, z + f.go.y);
                let mut p = f.pose;
                touch(&mut p, lamp, 1.0);
                let s = rig().solve(&p);
                let tip = (held(rig(), &s, R) + (s.rot[CHEST as usize] * p.aim[R]).normalize() * UP) * TALL;
                if tip.distance(lamp) > 0.20 {
                    wrong.push(format!("{}: a lamp of {up} m is missed by {:.2}: {tip} instead of {lamp}", a.name(), tip.distance(lamp)));
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn he_walks_without_sliding() {
        for (gait, speed) in [(Gait::Walk, 1.7f32), (Gait::Prowl, 5.0), (Gait::Home, 1.5), (Gait::Stalk, 1.4)] {
            let at = |ph: f32| rig().solve(&walk(gait, ph, speed, Vec2::Y, 0.0).pose).pos[FOOT[L] as usize] * TALL;
            let (a, b) = (at(0.10), at(0.20));
            let gone = 0.10 * stride(speed);
            assert!(((b.z - a.z) - gone).abs() < 0.06, "{gait:?}: {} instead of {gone}", b.z - a.z);
        }
    }
}
