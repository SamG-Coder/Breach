//! Two that are more of a building than a body: the Toll Keeper and the Registrar.
//!
//! Both stand on the skeleton of a person ([`crate::rig`]), so they walk, bend and reach like one.
//! What no person has, a bell in the chest, an arm of eight metres, a hundred drawers, hangs on
//! joints of its own in the same mesh, behind those of the skeleton. [`Stand`] holds the numbers
//! for both, [`Act`] names what they do, [`Giant`] does it on stage, the way [`crate::doll::Human`]
//! is a person on stage, and [`Hold`] is where somebody small holds on. `docs/GIANTS.md` says how
//! to fight with them.

mod keeper;
mod registrar;
mod shapes;

use crate::beast::Kind;
use crate::body::Body;
use crate::doll::{Look, Stage};
use crate::math::*;
use crate::rig::{bone, turn, Build, Chain, Keep, Pose, Rig, Solved, SIDE};
use crate::scene::{joint, Actor, DrawList, Expression, Light};
use crate::world::World;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::sync::OnceLock;

pub use keeper::{toll_house, toll_rest, TOLL_WALLS};

pub const TOLL: u8 = 0;
pub const REGISTRAR: u8 = 1;
/// How many there are.
pub const COUNT: u8 = 2;

pub fn giant(i: u8) -> Body {
    match i {
        TOLL => keeper::body(),
        _ => registrar::body(),
    }
}

// ---------------------------------------------------------------- What they do

/// Everything they can do. Most of it belongs to one of the two; whoever is asked for something
/// that is not his stands about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Idle,
    Walk,
    /// Thrown off balance.
    Stagger,
    /// Three seconds open to everything.
    Breach,
    Fall,
    /// What is left, for as long as anybody looks.
    Wreck,
    // ---- The Toll Keeper
    /// Nobody here but a house.
    House,
    Rise,
    /// Demands it, with a hand held out.
    Ask,
    /// Tolls his own bell and does nothing else.
    Toll,
    Overhead,
    /// The same with somebody under the bell: it rings after the blow.
    Late,
    /// Round along the ground, and then down in front of whoever jumped.
    Sweep,
    Punch,
    Stamp,
    /// The barrier goes up with somebody on it.
    Lift,
    /// Paid. A house again, and the barrier opens. Next.
    Sit,
    // ---- The Registrar
    /// Filing, with his back to the room.
    Work,
    Notice,
    Hush,
    /// Sideways along the shelves, on his wheels.
    Roll,
    Volley,
    Stairs,
    /// Everything shut at once.
    Slam,
    /// The hand stamp, as big as a barrel.
    Mark,
    Shelf,
    Cards,
    /// Looks something up, and nothing else: the bell on his counter is within reach.
    LookUp,
    /// The same with all six arms, and in a hurry.
    Search,
    Open,
    /// Closing time.
    Close,
    /// Somebody files a complaint. He folds his hands and waits.
    Complaint,
    /// Folds his hands and turns off the lamp.
    Night,
}

/// The names of all acts, and whose they are.
pub const ACTS: [(Act, &str, &[u8]); 33] = [
    (Act::Idle, "idle", &[TOLL, REGISTRAR]),
    (Act::Walk, "walk", &[TOLL, REGISTRAR]),
    (Act::Stagger, "stagger", &[TOLL, REGISTRAR]),
    (Act::Breach, "breach", &[TOLL, REGISTRAR]),
    (Act::Fall, "fall", &[TOLL, REGISTRAR]),
    (Act::Wreck, "wreck", &[TOLL, REGISTRAR]),
    (Act::House, "house", &[TOLL]),
    (Act::Rise, "rise", &[TOLL]),
    (Act::Ask, "ask", &[TOLL]),
    (Act::Toll, "toll", &[TOLL]),
    (Act::Overhead, "overhead", &[TOLL]),
    (Act::Late, "late", &[TOLL]),
    (Act::Sweep, "sweep", &[TOLL]),
    (Act::Punch, "punch", &[TOLL]),
    (Act::Stamp, "stamp", &[TOLL]),
    (Act::Lift, "lift", &[TOLL]),
    (Act::Sit, "sit", &[TOLL]),
    (Act::Work, "work", &[REGISTRAR]),
    (Act::Notice, "notice", &[REGISTRAR]),
    (Act::Hush, "hush", &[REGISTRAR]),
    (Act::Roll, "roll", &[REGISTRAR]),
    (Act::Volley, "volley", &[REGISTRAR]),
    (Act::Stairs, "stairs", &[REGISTRAR]),
    (Act::Slam, "slam", &[REGISTRAR]),
    (Act::Mark, "mark", &[REGISTRAR]),
    (Act::Shelf, "shelf", &[REGISTRAR]),
    (Act::Cards, "cards", &[REGISTRAR]),
    (Act::LookUp, "lookup", &[REGISTRAR]),
    (Act::Search, "search", &[REGISTRAR]),
    (Act::Open, "open", &[REGISTRAR]),
    (Act::Close, "close", &[REGISTRAR]),
    (Act::Complaint, "complaint", &[REGISTRAR]),
    (Act::Night, "night", &[REGISTRAR]),
];

impl Act {
    pub fn named(name: &str) -> Option<Act> {
        ACTS.iter().find(|a| a.1 == name).map(|a| a.0)
    }
}

/// How many numbers a giant has beyond those of a person.
pub const MORE: usize = 26;

/// What [`Stand::more`] means for both. The rest is in the files of the two.
pub mod more {
    /// Lengths of a leg and an arm in metres, so that clips can be written in metres.
    pub const LEG: usize = 0;
    pub const ARM: usize = 1;
    /// 1 puts out every light on the body.
    pub const DARK: usize = 2;
    /// Trembling, in metres.
    pub const SHAKE: usize = 3;
    /// From here on they differ.
    pub const OWN: usize = 4;
}
use more::*;

/// One moment of a giant: what a person could do, and what only a building can. Plain numbers, so
/// that moments blend.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Stand {
    pub pose: Pose,
    pub more: [f32; MORE],
}

impl Stand {
    fn new(leg: f32, arm: f32) -> Stand {
        let mut s = Stand { pose: Pose::stand(), more: [0.0; MORE] };
        (s.more[LEG], s.more[ARM]) = (leg, arm);
        (s.pose.hips, s.pose.torso, s.pose.head) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        s.pose.sole = [Vec3::ZERO; 2];
        s
    }
    fn mix(parts: &[(&Stand, f32)]) -> Stand {
        let mut r = Stand::zeroed();
        let out: &mut [f32] = bytemuck::cast_slice_mut(std::slice::from_mut(&mut r));
        for (s, w) in parts {
            let from: &[f32] = bytemuck::cast_slice(std::slice::from_ref(*s));
            out.iter_mut().zip(from).for_each(|(o, x)| *o += x * w);
        }
        r
    }
    pub fn lerp(&self, o: &Stand, t: f32) -> Stand {
        Stand::mix(&[(self, 1.0 - t), (o, t)])
    }

    // Small edits, in metres, so that keys stay readable.

    fn sink(mut self, m: f32) -> Stand {
        self.pose.hips.y = -m / self.more[LEG];
        self
    }
    /// To his right, and back.
    fn shift(mut self, x: f32, z: f32) -> Stand {
        (self.pose.hips.x, self.pose.hips.z) = (x / self.more[LEG], z / self.more[LEG]);
        self
    }
    /// Forward, to the left, and over to the left: the hips and all above them.
    fn lean(mut self, p: f32, y: f32, r: f32) -> Stand {
        self.pose.lean = Vec3::new(p, y, r);
        self
    }
    fn bend(mut self, p: f32, y: f32, r: f32) -> Stand {
        self.pose.torso = Vec3::new(p, y, r);
        self
    }
    fn nod(mut self, p: f32, y: f32, r: f32) -> Stand {
        self.pose.head = Vec3::new(p, y, r);
        self
    }
    /// One foot: out to the right, off the ground, and back; how far the heel is lifted.
    fn foot(mut self, s: usize, x: f32, up: f32, z: f32, heel: f32) -> Stand {
        let ankle = Stand::ankle(&self);
        self.pose.foot[s] = Vec3::new(x, ankle + up, z) / self.more[LEG];
        self.pose.sole[s].x = heel;
        self
    }
    /// Both on the ground: x and z of the left one, then of the right one.
    fn feet(self, l: (f32, f32), r: (f32, f32)) -> Stand {
        self.foot(0, l.0, 0.0, l.1, 0.0).foot(1, r.0, 0.0, r.1, 0.0)
    }
    /// Height of an ankle above the ground.
    fn ankle(&self) -> f32 {
        if self.more[LEG] < 1.5 { keeper::ANKLE } else { registrar::ANKLE }
    }
    /// Toes outwards.
    fn toes(mut self, l: f32, r: f32) -> Stand {
        (self.pose.sole[0].y, self.pose.sole[1].y) = (l, r);
        self
    }
    fn elbow(mut self, s: usize, d: (f32, f32, f32)) -> Stand {
        self.pose.elbow[s] = Vec3::from(d);
        self
    }
    fn with(mut self, i: usize, x: f32) -> Stand {
        self.more[i] = x;
        self
    }
    fn lids(mut self, k: f32) -> Stand {
        self.pose.lids = k;
        self
    }
}

#[derive(Clone, Copy)]
pub struct Key {
    pub t: f32,
    pub stand: Stand,
    /// Come to rest here instead of flowing through.
    pub stop: bool,
}
fn key(t: f32, stand: Stand) -> Key {
    Key { t, stand, stop: false }
}
fn hold(t: f32, stand: Stand) -> Key {
    Key { t, stand, stop: true }
}

/// Places on them that somebody else may want to know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On the ground between the feet.
    Ground,
    Foot(u8),
    /// The palm of a hand.
    Palm(u8),
    // ---- The Toll Keeper
    /// The middle of the bell, and the spot on the ground right under it.
    Bell,
    Under,
    Mouth,
    /// Where the barrier turns, its far end, the handle on it, and the stone at its short end.
    Pivot,
    Tip,
    Grip,
    Weight,
    Chimney,
    /// The tile that falls and is put back.
    Tile,
    Nest,
    // ---- The Registrar
    Lamp,
    /// The bell on his counter, and the middle of the shutter over it.
    Closing,
    Window,
    /// The front of one of the great drawers, from the lowest up.
    Step(u8),
    /// Where the hand stamp comes down.
    Stamp,
}

/// Something to be heard, and perhaps dust, at a moment of a clip.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub t: f32,
    /// A name for `fx.sound`.
    pub sound: &'static str,
    pub at: Place,
    /// Metres across; 0 is none.
    pub dust: f32,
}
fn cue(t: f32, sound: &'static str, at: Place, dust: f32) -> Cue {
    Cue { t, sound, at, dust }
}

/// How a blow reaches people.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reach {
    /// Straight ahead from the feet: how far, half how wide.
    Lane(f32, f32),
    /// Round the body: from how near to how far, and half the angle.
    Arc(f32, f32, f32),
    /// A circle on the ground: how far ahead its middle lies, and its radius.
    Ring(f32, f32),
}

/// A moment at which something lands.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub from: f32,
    pub to: f32,
    pub reach: Reach,
    /// Stays so low that one can jump it.
    pub low: bool,
}

pub struct Clip {
    pub keys: Vec<Key>,
    pub len: f32,
    /// When the warning begins that belongs to the first hit.
    pub tell: f32,
    pub hits: Vec<Hit>,
    /// From when to when somebody may take hold of him.
    pub open: Option<(f32, f32)>,
    /// When the bell in the chest is struck.
    pub rings: Vec<f32>,
    pub cues: Vec<Cue>,
    /// Goes on for ever.
    pub again: bool,
    /// The whole body turns this far between two moments, and stays turned.
    pub turn: (f32, f32, f32),
}

impl Clip {
    fn new(keys: Vec<Key>) -> Clip {
        let len = keys.last().expect("a clip without keys").t;
        Clip { keys, len, tell: 0.0, hits: vec![], open: None, rings: vec![], cues: vec![], again: false, turn: (0.0, 0.0, 1.0) }
    }
    fn hit(mut self, from: f32, to: f32, reach: Reach, low: bool) -> Clip {
        self.hits.push(Hit { from, to, reach, low });
        self
    }
    fn tells(mut self, t: f32) -> Clip {
        self.tell = t;
        self
    }
    fn opens(mut self, from: f32, to: f32) -> Clip {
        self.open = Some((from, to));
        self
    }
    fn rings(mut self, at: &[f32]) -> Clip {
        self.rings = at.to_vec();
        self
    }
    fn cues(mut self, cues: Vec<Cue>) -> Clip {
        self.cues = cues;
        self
    }
    fn again(mut self) -> Clip {
        self.again = true;
        self
    }
    fn turns(mut self, by: f32, from: f32, to: f32) -> Clip {
        self.turn = (by, from, to);
        self
    }

    pub fn at(&self, t: f32) -> Stand {
        let t = if self.again { t.rem_euclid(self.len.max(0.01)) } else { t };
        let k = &self.keys;
        let n = k.len();
        if t <= k[0].t {
            return k[0].stand;
        }
        if t >= k[n - 1].t {
            return k[n - 1].stand;
        }
        let i = (0..n - 1).find(|&i| t < k[i + 1].t).expect("between two keys");
        let (a, b) = (&k[i], &k[i + 1]);
        let h = b.t - a.t;
        let x = (t - a.t) / h;
        // Cubic Hermite with slopes taken from the neighbours.
        let (h00, h10, h01, h11) = (2.0 * x * x * x - 3.0 * x * x + 1.0, x * x * x - 2.0 * x * x + x, -2.0 * x * x * x + 3.0 * x * x, x * x * x - x * x);
        let mut parts = vec![(&a.stand, h00), (&b.stand, h01)];
        if !a.stop && i > 0 {
            let s = h10 * h / (b.t - k[i - 1].t);
            parts.extend([(&b.stand, s), (&k[i - 1].stand, -s)]);
        }
        if !b.stop && i + 2 < n {
            let s = h11 * h / (k[i + 2].t - a.t);
            parts.extend([(&k[i + 2].stand, s), (&a.stand, -s)]);
        }
        Stand::mix(&parts)
    }
    pub fn turned(&self, t: f32) -> f32 {
        let (a, from, to) = self.turn;
        a * smoothstep(from, to, t)
    }
}

/// How one of them does something. Walking and standing about have no clip: see [`Giant::play`].
pub fn clip(which: u8, act: Act) -> &'static Clip {
    static ALL: OnceLock<Vec<Vec<Clip>>> = OnceLock::new();
    let all = ALL.get_or_init(|| (0..COUNT).map(|w| ACTS.iter().map(|a| if w == TOLL { keeper::clip(a.0) } else { registrar::clip(a.0) }).collect()).collect());
    &all[which.min(COUNT - 1) as usize][ACTS.iter().position(|a| a.0 == act).expect("every act has a name")]
}

// ---------------------------------------------------------------- Things that swing

/// Something that turns about an axle and has weight, like a bell: how far, and how fast.
#[derive(Clone, Copy, Debug, Default)]
struct Swing {
    a: f32,
    w: f32,
}
impl Swing {
    /// `tip` is how far the axle's own frame leans, `len` how long the pendulum is.
    fn step(&mut self, tip: f32, len: f32, drag: f32, dt: f32) {
        self.w += (-(9.8 / len) * (self.a + tip).sin() - drag * self.w) * dt;
        self.a += self.w * dt;
    }
}

/// Something that hangs by one end: where the other one is, and where it was.
#[derive(Clone, Copy, Debug, Default)]
struct Bob {
    p: Vec3,
    q: Vec3,
}
impl Bob {
    /// The way it hangs, after another `dt` seconds of being held at `top`.
    fn step(&mut self, top: Vec3, len: f32, pull: Vec3, drag: f32, dt: f32) -> Vec3 {
        if self.p.distance(top) > len * 4.0 {
            (self.p, self.q) = (top - Vec3::Y * len, top - Vec3::Y * len);
        }
        let v = (self.p - self.q) * (1.0 - drag * dt).max(0.0) + (Vec3::NEG_Y * 9.8 + pull) * dt * dt;
        self.q = self.p;
        let d = (self.p + v - top).normalize_or(Vec3::NEG_Y);
        self.p = top + d * len;
        d
    }
}

/// A sheet that has got away: out of a drawer, or out of a hand.
#[derive(Clone, Copy, Debug, Default)]
struct Sheet {
    p: Vec3,
    v: Vec3,
    turn: Quat,
    spin: Vec3,
    /// Seconds until nobody misses it any more.
    left: f32,
}

/// Everything about one of them that has a will of its own.
#[derive(Clone, Default)]
struct Hung {
    swings: [Swing; 3],
    bobs: [Bob; 6],
    sheets: [Sheet; registrar::SHEETS],
    /// How many sheets have ever got away.
    lost: u32,
    /// How far the wheels have rolled, in metres.
    rolled: f32,
    time: f32,
}

// ---------------------------------------------------------------- On stage

/// Where somebody of ordinary size holds on.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    /// Left and right wrist.
    pub hands: [Vec3; 2],
    /// Between the feet, and which way is up from there.
    pub feet: Vec3,
    pub up: Vec3,
    /// Where he faces.
    pub ahead: Vec3,
    /// What glints before anybody has taken it.
    pub glint: Vec3,
}

/// One of the two on stage.
#[derive(Clone)]
pub struct Giant {
    pub which: u8,
    /// On top of the size it has anyway.
    pub size: f32,
    pub stand: Stand,
    from: Stand,
    fade: f32,
    len: f32,
    now: Option<(Act, f32)>,
    /// What it looks at.
    pub look: Option<Vec3>,
    gaze: Vec2,
    /// How far through a stride it is: the left foot comes down at 0, the right one at 0.5.
    pub phase: f32,
    pub solved: Solved,
    pub world: Mat4,
    /// For every joint of the mesh, from where it was modelled to where it is now, in the body's own frame.
    bones: Vec<Mat4>,
    hung: Hung,
}

impl Giant {
    pub fn new(stage: &Stage, which: u8) -> Giant {
        let stand = idle(which, 0.0);
        let solved = stage.rig(Kind::Giant(which)).solve(&stand.pose);
        Giant { which, size: 1.0, stand, from: stand, fade: 1.0, len: 1.0, now: None, look: None, gaze: Vec2::ZERO, phase: 0.0, solved, world: Mat4::IDENTITY, bones: vec![Mat4::IDENTITY; bone::COUNT + extras(which)], hung: Hung::default() }
    }
    /// From here on, blend out of the present moment for `len` seconds.
    pub fn cross(&mut self, len: f32) {
        self.from = self.stand;
        self.fade = 0.0;
        self.len = len.max(1e-3);
    }
    /// Goes on with something that began `t` seconds ago, and says what there is to hear meanwhile.
    /// Walking takes its steps from how far `pos` has come since the last time, so no foot slides.
    #[allow(clippy::too_many_arguments)]
    pub fn play(&mut self, stage: &Stage, ground: Option<&World>, act: Act, t: f32, pos: Vec3, yaw: f32, time: f32, dt: f32) -> Vec<Cue> {
        let c = clip(self.which, act);
        let before = match self.now {
            Some((a, b)) if a == act && b <= t => b,
            Some(_) => {
                self.cross(0.20);
                -1.0
            }
            None => -1.0,
        };
        self.now = Some((act, t));
        let old = self.world.w_axis.truncate();
        let go = if before < 0.0 && self.world == Mat4::IDENTITY { Vec3::ZERO } else { flat(pos - old) };
        let along = go.dot(yaw_dir(yaw));
        let mut cues: Vec<Cue> = vec![];
        let stand = match act {
            Act::Idle => idle(self.which, time),
            Act::Walk | Act::Roll => {
                let speed = go.length() / dt.max(1e-4);
                let step = self.phase;
                self.phase += if act == Act::Walk { along.signum() * go.length() / stride(self.which, speed) } else { 0.0 };
                self.hung.rolled += if act == Act::Roll { go.dot(yaw_dir(yaw - PI * 0.5)) } else { along };
                for s in 0..2 {
                    let at = |p: f32| (p - 0.5 * s as f32).floor();
                    if act == Act::Walk && at(step) != at(self.phase) {
                        cues.push(cue(t, if self.which == TOLL { "stomp" } else { "castor" }, Place::Foot(s), if self.which == TOLL { 0.9 } else { 0.25 }));
                    }
                }
                let side = go.dot(yaw_dir(yaw - PI * 0.5)) / dt.max(1e-4);
                if act == Act::Walk { walk(self.which, self.phase, speed, time) } else { registrar::rolling(side, time) }
            }
            _ => c.at(t),
        };
        cues.extend(c.cues.iter().filter(|c| c.t > before && c.t <= t));
        if self.which == REGISTRAR && self.world != Mat4::IDENTITY {
            for c in &cues {
                if let Some((n, speed)) = registrar::spills(c.sound) {
                    self.scatter(n, c.at, speed);
                }
            }
        }
        for r in c.rings.iter().filter(|r| **r > before && **r <= t) {
            self.hung.swings[0].w += keeper::PEAL;
            cues.push(cue(*r, "toll", Place::Bell, 0.0));
        }
        self.take(stage, ground, &stand, pos, Quat::from_rotation_y(yaw + c.turned(t)), time, dt);
        cues
    }
    /// Takes up `target` at a place. `ground`: let the feet find the floor.
    #[allow(clippy::too_many_arguments)]
    pub fn take(&mut self, stage: &Stage, ground: Option<&World>, target: &Stand, pos: Vec3, rot: Quat, time: f32, dt: f32) {
        let rig = stage.rig(Kind::Giant(self.which));
        self.fade = (self.fade + dt / self.len).min(1.0);
        self.stand = self.from.lerp(target, smoothstep(0.0, 1.0, self.fade));
        let mut st = self.stand;
        let leg = st.more[LEG] * self.size;
        if let Some(w) = ground {
            // Each foot stands at its own height; the hips follow the lower one.
            let mut low = 0.0f32;
            for s in 0..2 {
                let f = st.pose.foot[s];
                let dy = ((w.floor(pos + rot * Vec3::new(f.x, 0.0, f.z) * leg + Vec3::Y * 0.5) - pos.y) / leg).clamp(-0.45, 0.45);
                st.pose.foot[s].y += dy;
                low = low.min(dy);
            }
            st.pose.hips.y += low * 0.9;
        }
        let shake = st.more[SHAKE] / leg;
        st.pose.hips += Vec3::new((time * 71.0).sin(), (time * 53.0).cos() * 0.6, (time * 61.0).sin()) * shake;
        // The eyes are there first, and the head comes after, as far as masonry can.
        let want = self.look.map_or(Vec2::ZERO, |t| {
            let d = rot.inverse() * (t - self.joint(bone::HEAD));
            let yaw = (-d.x).atan2(-d.z);
            if yaw.abs() > 2.2 { Vec2::ZERO } else { Vec2::new(yaw, d.y.atan2(Vec2::new(d.x, d.z).length())) }
        });
        self.gaze += (want - self.gaze) * (1.0 - (-5.0 * dt).exp());
        if self.which == TOLL { keeper::watch(&mut st, self.gaze, want) } else { registrar::watch(&mut st, self.gaze) }

        self.solved = stood(self.which, rig, &st);
        let scale = rig.scale * self.size;
        let was = self.world;
        self.world = Mat4::from_scale_rotation_translation(Vec3::splat(scale), rot, pos);
        let jump = was.w_axis.distance(self.world.w_axis) > 2.0;
        self.hung.time = time;
        let body = skeleton(rig, &self.solved, st.pose.lids);
        // Weights swing in small steps, however slow the picture is. The first time they hang still.
        let n = (dt * 120.0).ceil().max(1.0);
        for _ in 0..n as u32 {
            self.bones.clone_from(&body);
            if self.which == TOLL {
                keeper::bones(&st, &self.world, &mut self.hung, if jump { 0.0 } else { dt / n }, &mut self.bones);
            } else {
                registrar::bones(&st, &self.world, &mut self.hung, if jump { 0.0 } else { dt / n }, &mut self.bones);
            }
        }
    }

    /// Lets `n` sheets of paper go at a place, most of them forward. They flutter down and lie about for a while.
    pub fn scatter(&mut self, n: usize, from: Place, speed: f32) {
        let ahead = self.world.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(Vec3::Y);
        for _ in 0..n {
            let k = self.hung.lost as i32;
            let h = |i: i32| hash01(k, i, 53) * 2.0 - 1.0;
            // From all over the front, unless it was thrown.
            let at = if speed > 6.0 { self.place(from) } else { self.place(from) + side * h(1) * 0.9 + Vec3::Y * h(2) * 0.9 };
            let v = ahead * speed * (0.75 + 0.25 * h(3)) + side * h(4) * speed.min(4.0) * 0.45 + Vec3::Y * (1.1 + 0.9 * h(5)) * speed.min(3.0) * 0.6;
            self.hung.sheets[k as usize % registrar::SHEETS] = Sheet { p: at, v, turn: Quat::from_euler(glam::EulerRot::YXZ, h(6) * PI, h(7) * PI, h(8)), spin: Vec3::new(h(9), h(10), h(11)) * 7.0, left: 6.5 + 1.5 * h(12) };
            self.hung.lost += 1;
        }
    }

    pub fn joint(&self, b: u8) -> Vec3 {
        self.world.transform_point3(self.solved.pos[b as usize])
    }
    /// Where a point is now that was modelled `at` (in metres, standing) on one of the joints.
    fn on(&self, joint: u8, at: Vec3) -> Vec3 {
        let size = if self.which == TOLL { keeper::S } else { registrar::S };
        (self.world * self.bones[joint as usize]).transform_point3(at / size)
    }
    pub fn place(&self, p: Place) -> Vec3 {
        let root = self.world.w_axis.truncate();
        match p {
            Place::Ground => root,
            Place::Foot(s) => {
                let f = self.joint(bone::TOE[(s & 1) as usize]);
                Vec3::new(f.x, root.y + (f.y - root.y - 0.3).max(0.0), f.z)
            }
            _ => {
                let (j, at) = if self.which == TOLL { keeper::place(p) } else { registrar::place(p) };
                let q = self.on(j, at);
                if p == Place::Under { Vec3::new(q.x, root.y, q.z) } else { q }
            }
        }
    }
    /// Where to hold on. The Toll Keeper has one such place, the Registrar one for every step.
    pub fn hold(&self, i: usize) -> Hold {
        let [l, r, feet, up, ahead, glint] = if self.which == TOLL { keeper::grips() } else { registrar::grips(i) }.map(|(j, at)| self.on(j, at));
        Hold { hands: [l, r], feet, up: (up - feet).normalize_or(Vec3::Y), ahead: (ahead - feet).normalize_or(Vec3::Z), glint }
    }

    pub fn draw(&self, stage: &Stage, key: u32, look: &Look, list: &mut DrawList) {
        let start = list.joints.len() as u32;
        list.joints.extend(self.bones.iter().map(|m| joint(&(self.world * *m))));
        let dark = self.stand.more[DARK].clamp(0.0, 1.0);
        list.actors.push(Actor {
            key,
            mesh: stage.mesh(Kind::Giant(self.which)),
            joints: (start, self.bones.len() as u32),
            tint: look.tint,
            spectral: look.spectral,
            dissolve: look.dissolve,
            // Below nothing the lights on a body go out.
            flash: if look.flash > 0.0 { look.flash } else { look.flash.min(-dark) },
            glow: look.glow,
            rim: look.rim,
            aura: look.aura,
            center: self.joint(bone::CHEST),
            // The barrier reaches far.
            radius: if self.which == TOLL { 10.5 } else { 7.0 } * self.size,
            face: Expression::default(),
        });
        if look.dissolve < 0.5 {
            let k = (1.0 - dark) * (1.0 + look.flash.min(0.0)).max(0.0);
            let (p, r, c) = if self.which == TOLL { keeper::light() } else { registrar::light() };
            if k > 0.02 {
                list.lights.push(Light { size: 0.4, ..Light::new(self.on(p.0, p.1), r * self.size, c * k) });
            }
        }
    }
}

/// The skeleton in a pose. Legs are worked out here once more: a knee goes forward and up, because
/// both of them sit down now and then, and a leg that is folded away inside does not have to reach.
fn stood(which: u8, rig: &Rig, st: &Stand) -> Solved {
    let mut k = rig.solve(&st.pose);
    for s in 0..2 {
        let [t, n, f, o] = [bone::THIGH[s], bone::SHIN[s], bone::FOOT[s], bone::TOE[s]].map(|b| b as usize);
        let r = &rig.rest;
        let end = st.pose.foot[s] * rig.leg_len();
        let ahead = Quat::from_rotation_y(st.pose.lean.y - SIDE[s] * st.pose.sole[s].y) * Vec3::new(0.0, 0.6, -1.0);
        let (pole, face) = if which == TOLL { (ahead, ahead) } else { registrar::knee(st, s, ahead) };
        let (knee, ankle) = limb(k.pos[t], end, r[t].distance(r[n]), r[n].distance(r[f]), pole);
        (k.pos[n], k.pos[f]) = (knee, end);
        k.rot[t] = turn(Vec3::NEG_Y, Vec3::NEG_Z, knee - k.pos[t], face);
        k.rot[n] = turn(Vec3::NEG_Y, Vec3::NEG_Z, ankle - knee, face);
        k.pos[o] = end + k.rot[f] * (r[o] - r[f]);
    }
    k
}
/// The first joints of the mesh, from where they were modelled to where they are.
fn skeleton(rig: &Rig, k: &Solved, lids: f32) -> Vec<Mat4> {
    (0..bone::COUNT)
        .map(|b| {
            let size = if b == bone::LIDS as usize { Vec3::new(1.0, lids.clamp(0.02, 1.0), 1.0) } else { Vec3::ONE };
            Mat4::from_scale_rotation_translation(size, k.rot[b], k.pos[b]) * Mat4::from_translation(-rig.rest[b])
        })
        .collect()
}
/// Middle joint and reachable end of a limb of two rods, bent towards `pole`.
fn limb(root: Vec3, target: Vec3, a: f32, b: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = target - root;
    let len = d.length().clamp((a - b).abs() + 0.02, (a + b) * 0.998);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let c = ((a * a + len * len - b * b) / (2.0 * a * len)).clamp(-1.0, 1.0);
    let side = (pole - dir * pole.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    (root + (dir * c + side * (1.0 - c * c).sqrt()) * a, root + dir * len)
}

/// How many joints there are beyond those of the skeleton.
pub fn extras(which: u8) -> usize {
    if which == TOLL { keeper::JOINTS } else { registrar::JOINTS }
}
/// Standing about.
pub fn idle(which: u8, time: f32) -> Stand {
    if which == TOLL { keeper::idle(time) } else { registrar::idle(time) }
}
/// Taking a step at `speed` metres a second; the left foot comes down at phase 0.
pub fn walk(which: u8, phase: f32, speed: f32, time: f32) -> Stand {
    if which == TOLL { keeper::walk(phase, speed, time) } else { registrar::walk(phase, speed, time) }
}
/// Metres covered by two steps.
pub fn stride(which: u8, speed: f32) -> f32 {
    if which == TOLL { 0.95 + 0.30 * speed } else { 1.7 + 0.45 * speed }
}

/// Joints modelled in metres, for a body `size` times as big as a person.
fn rigged(size: f32, rest: [Vec3; bone::COUNT], extra: Vec<(u8, Vec3)>) -> Body {
    let mut b = Body::new(Build { scale: size, ..Build::default() });
    b.rig.rest = rest.map(|p| p / size);
    // Whoever draws this body like a person's gets every joint as a stiff string, and a house that stands up straight.
    b.rig.chains = extra
        .into_iter()
        .map(|(parent, at)| Chain { parent, pts: vec![at / size, (at - Vec3::Y * 0.3) / size], stiff: 60.0, drag: 6.0, gravity: 0.0, wind: 0.0, keep: Keep::Nothing, swing: 0.1, next: None })
        .collect();
    b
}

/// Puts both hands of a person on two places in the world, whatever the rest of the body is doing:
/// for whoever holds on to one of them. `along` is the way from the left hand to the right one.
pub fn cling(rig: &Rig, p: &mut Pose, world: &Mat4, hands: [Vec3; 2]) {
    let s = rig.solve(p);
    let back = world.inverse();
    let (c, turn) = (bone::CHEST as usize, s.rot[bone::CHEST as usize]);
    let h = hands.map(|h| back.transform_point3(h));
    for k in 0..2 {
        let base = s.pos[c] + turn * (rig.rest[bone::ARM[k] as usize] - rig.rest[c]);
        p.hand[k] = turn.inverse() * (h[k] - base) / rig.arm_len();
        // Thumbs towards each other, as round a rail.
        p.aim[k] = turn.inverse() * (h[1 - k] - h[k]).normalize_or(Vec3::X);
        p.elbow[k] = Vec3::new(SIDE[k] * 0.7, -0.6, 0.4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;

    fn stage() -> Stage {
        let mut s = Stage::default();
        for i in 0..COUNT {
            s.build(Kind::Giant(i), &mut Library::default());
        }
        s
    }
    /// Plays an act up to a moment, at the origin, facing -Z.
    fn after(s: &Stage, which: u8, act: Act, t: f32) -> Giant {
        let mut g = Giant::new(s, which);
        let mut now = 0.0;
        while now <= t {
            g.play(s, None, act, now, Vec3::ZERO, 0.0, now, 1.0 / 60.0);
            now += 1.0 / 60.0;
        }
        g
    }
    fn own() -> impl Iterator<Item = (u8, Act, &'static str)> {
        (0..COUNT).flat_map(|w| ACTS.iter().filter(move |a| a.2.contains(&w)).map(move |a| (w, a.0, a.1)))
    }

    #[test]
    fn they_are_warned_of_every_blow() {
        for (w, act, name) in own() {
            let c = clip(w, act);
            for h in &c.hits {
                assert!(h.from < h.to && h.to < c.len, "{name} hits after it is over");
            }
            if let Some(h) = c.hits.first() {
                assert!(h.from - c.tell >= 0.45, "{name}: only {:.2} s of warning", h.from - c.tell);
            }
            assert!(c.keys.windows(2).all(|k| k[0].t < k[1].t), "{name}: keys out of order");
            assert!(c.open.is_none_or(|o| o.0 < o.1 && o.1 <= c.len), "{name} opens when nobody is there");
        }
    }

    #[test]
    fn nothing_jumps_or_leaves() {
        let s = stage();
        for (w, act, name) in own() {
            let mut g = Giant::new(&s, w);
            let mut last: Option<Vec<Vec3>> = None;
            let len = clip(w, act).len;
            for i in 0..=(len * 60.0) as usize {
                let t = i as f32 / 60.0;
                g.play(&s, None, act, t, Vec3::ZERO, 0.0, t, 1.0 / 60.0);
                // Every joint, and a place a hand's breadth beside it, so that nothing spins on the spot either.
                let hinge = |j: usize| if j < bone::COUNT { s.rig(Kind::Giant(w)).rest[j] } else { s.rig(Kind::Giant(w)).chains[j - bone::COUNT].pts[0] };
                let p: Vec<Vec3> = g.bones.iter().enumerate().flat_map(|(j, m)| [Vec3::ZERO, Vec3::new(0.1, 0.0, 0.1)].map(|o| (g.world * *m).transform_point3(hinge(j) + o))).collect();
                assert!(p.iter().all(|p| p.is_finite() && p.length() < 25.0), "{name} at {t}");
                if let Some(l) = last.filter(|_| t > 0.3) {
                    let (j, far) = l.iter().zip(&p).map(|(a, b)| a.distance(*b)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                    assert!(far < 0.75, "{name} at {t:.2}: joint {} of {w} moves {far:.2} m in a sixtieth", j / 2);
                }
                last = Some(p);
            }
        }
    }

    /// The bell hangs where one can stand under it, and the handle goes past it up to his face.
    #[test]
    fn the_barrier_lifts_somebody_to_the_bell() {
        let s = stage();
        let still = after(&s, TOLL, Act::Idle, 1.0);
        let (bell, under) = (still.place(Place::Bell), still.place(Place::Under));
        assert!(bell.y - 0.36 > 1.70 && under.y == 0.0 && under.x.abs() < 0.3, "bell at {bell}");
        for act in [Act::Overhead, Act::Sweep] {
            let c = clip(TOLL, act);
            let g = after(&s, TOLL, act, c.open.unwrap().0 + 0.1);
            assert!((0.15..1.0).contains(&g.hold(0).glint.y), "after {act:?} the handle is at {}", g.hold(0).glint);
        }
        let up = clip(TOLL, Act::Lift);
        let eyes = |t: f32| after(&s, TOLL, Act::Lift, t).hold(0).feet.y + 1.62;
        assert!((1.45..1.55).any_near(|t| (eyes(t) - bell.y).abs() < 0.8), "past the bell: {}", eyes(1.45));
        let g = after(&s, TOLL, Act::Lift, 2.6);
        let (face, him) = (g.place(Place::Mouth), g.hold(0));
        assert!((him.feet.y + 1.62 - face.y).abs() < 0.7 && flat(him.feet - face).length() < 4.0, "face at {face}, he hangs at {:?}", him.feet);
        assert!(up.len > 3.0);
    }
    trait AnyNear {
        fn any_near(self, f: impl Fn(f32) -> bool) -> bool;
    }
    impl AnyNear for std::ops::Range<f32> {
        fn any_near(self, f: impl Fn(f32) -> bool) -> bool {
            (0..=5).any(|i| f(lerp(self.start, self.end, i as f32 / 5.0)))
        }
    }

    /// A flight of steps: none higher than a big stride, and the lamp at the end of it.
    #[test]
    fn the_drawers_are_stairs() {
        let s = stage();
        let g = after(&s, REGISTRAR, Act::Stairs, 2.4);
        let feet: Vec<Vec3> = (0..7).map(|i| g.hold(i).feet).collect();
        assert!((0.3..0.9).contains(&feet[0].y), "the first step is at {}", feet[0]);
        for w in feet.windows(2) {
            let (up, across) = (w[1].y - w[0].y, flat(w[1] - w[0]).length());
            assert!((0.2..0.7).contains(&up) && across < 0.9, "from {} to {}", w[0], w[1]);
        }
        let lamp = g.place(Place::Lamp);
        assert!((feet[6].y + 1.6 - lamp.y).abs() < 0.8 && flat(feet[6] - lamp).length() < 1.6, "lamp at {lamp}, last step at {}", feet[6]);
        // Each comes far enough out to stand on.
        for i in [0, 2, 3, 4, 5, 6] {
            let out = g.place(Place::Step(i)).distance(g.on(bone::CHEST, registrar::place(Place::Step(i)).1));
            assert!(out > 0.8, "step {i} is only {out:.2} m out");
        }
    }

    #[test]
    fn they_stay_within_their_budget() {
        for i in 0..COUNT {
            let b = giant(i);
            assert!(b.mesh.tris() < 160_000, "{} triangles", b.mesh.tris());
            assert!(b.mesh.verts.iter().all(|v| (v.joints[0] as usize) < bone::COUNT + extras(i)));
            assert_eq!(b.rig.joint_count(), bone::COUNT + extras(i), "whoever draws him like a person must find every joint");
        }
    }

    /// Whoever builds the bridge gets the very house that will get up.
    #[test]
    fn the_house_is_the_keeper() {
        let (m, s) = (toll_house(), stage());
        let g = after(&s, TOLL, Act::House, 0.5);
        let (lo, hi) = m.bounds();
        assert!(lo.x < -9.5 && hi.y > 4.3 && hi.y < 5.2, "from {lo} to {hi}");
        let (tip, chimney) = (g.place(Place::Tip), g.place(Place::Chimney));
        // The prop looks the other way.
        assert!((-tip.x - lo.x).abs() < 0.3 && (hi.y - chimney.y).abs() < 0.5, "tip at {tip}, chimney at {chimney}, and the prop from {lo} to {hi}");
        assert!(m.tris() < 60_000);
    }
}
