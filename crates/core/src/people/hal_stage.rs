//! Old Hal on stage: body, hat, fingers, eight lanterns and a flame, and the light they throw.
//!
//! Whoever tells a story or a fight with him needs only this: begin something with [`Hal::play`] or
//! [`Hal::act`], let time pass with [`Hal::step`], which says how far he takes himself, put him there
//! with [`Hal::place`], and [`Hal::draw`] him.

use crate::cast::{Gear, Who};
use crate::doll::{Human, Look, Mood, Stage};
use crate::math::*;
use crate::people::hal::{CROWN, FINGERS, HAT, LANTERN};
use crate::people::hal_moves::{self, Act, Frame, Gait, Stance};
use crate::people::hal_things::{DOWN, HAT_TOP, LANTERNS, THICK, UP};
use crate::rig::{bone::*, L, R};
use crate::scene::{joint, part, ribbon, DrawList, Joint, Light, Particle};
use crate::world::World;
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

/// What he is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Play {
    Idle(Stance),
    /// Going somewhere: how, metres a second, and which way, to his right and ahead.
    Walk(Gait, f32, Vec2),
    Act(Act),
}

/// The road up the pole while its claw is caught: from the stones to where one stands before his face.
#[derive(Clone, Copy, Debug)]
pub struct Road {
    pub from: Vec3,
    pub to: Vec3,
    /// His face, for whoever looks at it.
    pub face: Vec3,
}

pub struct Hal {
    pub body: Human,
    /// 0 by lamplight, 1 in the dark: his fires burn blue, his eyes open, and his coat goes up in smoke.
    pub dark: f32,
    /// How brightly he burns, on top of what the moves say. In the morning it is 0.
    pub lit: f32,
    /// The lamp he is seeing to, in the world: the flame of the pole finds it.
    pub lamp: Option<Vec3>,
    pub play: Play,
    /// Seconds since it began.
    pub t: f32,
    phase: f32,
    now: Frame,
    /// Where the smoke from his hat is.
    smoke: Vec<Vec3>,
    vel: Vec3,
    pos: Vec3,
}

const AMBER: Vec3 = Vec3::new(1.0, 0.56, 0.21);
/// Through eight little panes it comes out paler.
const PANE: Vec3 = Vec3::new(1.0, 0.65, 0.35);
/// Cold, and less of it: there is no more to him in the dark than his own fires show.
const BLUE: Vec3 = Vec3::new(0.17, 0.35, 0.62);

impl Hal {
    /// `home`: after hours, without the pole and with the coat over his arm.
    pub fn new(stage: &Stage, home: bool) -> Hal {
        let who = if home { Who::HalHome } else { Who::Hal };
        let mut body = Human::new(stage, crate::beast::Kind::Person(who), (!home).then_some(Gear::Lamppole), 0.37);
        let play = Play::Idle(if home { Stance::Home } else { Stance::Stand });
        let now = hal_moves::idle(if home { Stance::Home } else { Stance::Stand }, 0.0);
        body.pose = now.pose;
        body.mood = Mood::of(who);
        Hal { body, dark: 0.0, lit: if home { 0.0 } else { 1.0 }, lamp: None, play, t: 0.0, phase: 0.0, now, smoke: vec![], vel: Vec3::ZERO, pos: Vec3::ZERO }
    }

    /// Goes over to something else within `len` seconds. What he is doing already goes on.
    pub fn play(&mut self, what: Play, len: f32) {
        let same = match (self.play, what) {
            (Play::Walk(a, ..), Play::Walk(b, ..)) => a == b,
            (a, b) => a == b && !matches!(b, Play::Act(_)),
        };
        if !same {
            self.body.cross(len);
            self.t = 0.0;
        }
        self.play = what;
    }
    /// Begins one of his moves. They all start where the one before is likely to have ended.
    pub fn act(&mut self, a: Act) {
        self.play(Play::Act(a), 0.18);
    }
    pub fn doing(&self) -> Option<Act> {
        if let Play::Act(a) = self.play { Some(a) } else { None }
    }
    /// The move is over; he stays in its last picture until somebody thinks of something else.
    pub fn done(&self) -> bool {
        self.doing().is_none_or(|a| self.t >= a.take().len)
    }

    fn frame(&self, time: f32) -> Frame {
        match self.play {
            Play::Idle(s) => hal_moves::idle(s, time),
            Play::Walk(g, speed, dir) => hal_moves::walk(g, self.phase, speed, dir, time),
            Play::Act(a) => a.take().at(self.t),
        }
    }

    /// Lets time pass. Gives back how far the move takes him, in the world, and how far it turns him;
    /// `yaw` is where he looks now. Walking he leaves the way to whoever sent him.
    pub fn step(&mut self, yaw: f32, dt: f32) -> (Vec3, f32) {
        self.t += dt;
        if let Play::Walk(_, speed, _) = self.play {
            self.phase += speed * dt / hal_moves::stride(speed);
        }
        let Play::Act(a) = self.play else { return (Vec3::ZERO, 0.0) };
        let (was, is) = (a.take().at(self.t - dt), a.take().at(self.t));
        let first = self.t <= dt;
        let was = if first { a.take().at(0.0) } else { was };
        let d = is.go - was.go;
        (Quat::from_rotation_y(yaw - was.turn) * Vec3::new(d.x, 0.0, -d.y), is.turn - was.turn)
    }

    /// Puts him somewhere in the picture of this instant.
    #[allow(clippy::too_many_arguments)]
    pub fn place(&mut self, stage: &Stage, ground: Option<&World>, pos: Vec3, yaw: f32, wind: Vec3, time: f32, dt: f32) {
        self.now = self.frame(time);
        let mut p = self.now.pose;
        if let (Some(l), true) = (self.lamp, matches!(self.play, Play::Act(Act::Light | Act::Douse | Act::Excuse | Act::Excuse2))) {
            // Only while the score has the flame up there itself.
            let len = self.doing().map_or(1.0, |a| a.take().len);
            let k = smoothstep(0.20, 0.36, self.t / len) * smoothstep(0.78, 0.64, self.t / len);
            hal_moves::touch(&mut p, Quat::from_rotation_y(-yaw) * (l - pos), k);
        }
        self.body.mood = self.mood();
        self.body.act(stage, ground, &p, pos, Quat::from_rotation_y(yaw), wind, time, dt);
        if dt > 0.0 {
            let v = (pos - self.pos) / dt;
            self.vel = if v.length() > 30.0 { Vec3::ZERO } else { damp3(self.vel, v, 9.0, dt) };
            let top = self.body.world.transform_point3(self.body.solved.pos[HEAD as usize] + self.body.solved.rot[HEAD as usize] * HAT_TOP);
            for (i, p) in self.smoke.iter_mut().enumerate() {
                *p += (Vec3::Y * 0.62 + wind * 0.22 + Vec3::new(noise2(time * 0.7, i as f32 * 0.31, 3), 0.0, noise2(time * 0.7, i as f32 * 0.31, 4)) * 0.16) * dt;
            }
            if self.smoke.first().is_none_or(|p| p.distance(top) > 0.12) {
                self.smoke.insert(0, top);
                self.smoke.truncate(14);
            }
            if self.smoke.last().is_some_and(|p| p.distance(top) > 9.0) {
                self.smoke.clear();
            }
        }
        self.pos = pos;
    }

    /// What is in his face. He does not look at anybody, he looks for somebody; in the dark his eyes are
    /// two lamps.
    pub fn mood(&self) -> Mood {
        let by_lamp = Mood { lids: 0.55, ..Mood::new(0.35, 0.05) };
        let eyes = Mood { lids: -0.10, glow: 1.0, gloom: 0.85, ..Mood::new(-0.10, -0.20) };
        by_lamp.lerp(eyes, smoothstep(0.35, 1.0, self.dark))
    }

    /// The flame at the end of the pole, and its heel.
    pub fn flame(&self, stage: &Stage) -> (Vec3, Vec3) {
        let m = self.body.held(stage, R);
        (m.transform_point3(Vec3::Y * (UP + 0.02)), m.transform_point3(Vec3::Y * -DOWN))
    }
    /// The pole as a road. Good for anything while [`Act::Caught`] holds it down or he is in
    /// [`Stance::Ramp`].
    pub fn road(&self, stage: &Stage) -> Road {
        let m = self.body.held(stage, R);
        let k = self.body.world.x_axis.length();
        let face = self.body.world.transform_point3(self.body.solved.pos[HEAD as usize] + self.body.solved.rot[HEAD as usize] * (Vec3::new(0.0, 0.105, -0.100) * stage.rig(self.body.kind).head));
        let top = |y: f32| m.transform_point3(Vec3::Y * y) + Vec3::Y * THICK * k;
        // Up to an arm's length before his nose.
        let end = (0..200).map(|i| UP - 0.25 - i as f32 * 0.01).find(|y| flat(top(*y) - face).length() < 0.74).unwrap_or(0.12);
        Road { from: top(UP - 0.42), to: top(end), face }
    }

    pub fn draw(&self, stage: &Stage, key: u32, look: &Look, list: &mut DrawList) {
        let burn = saturate(self.lit * self.now.lit);
        let start = list.joints.len();
        let own = Look { spectral: if look.spectral == 0.0 { -self.dark } else { look.spectral }, flash: if look.flash == 0.0 { burn - 1.0 } else { look.flash }, ..*look };
        self.body.draw(stage, key, &own, list);
        self.hands(stage, &mut list.joints[start..]);
        if let Some(h) = self.now.hat {
            self.carry(stage, h, list.time, &mut list.joints[start..]);
        }
        let joints: Vec<Joint> = list.joints[start + HAT as usize..start + FINGERS[0] as usize].to_vec();
        self.fires(stage, burn, &joints, list);
    }

    /// Opens fingers that were modelled round a pole.
    fn hands(&self, stage: &Stage, joints: &mut [Joint]) {
        let rig = stage.rig(self.body.kind);
        for s in 0..2 {
            let k = self.now.open[s];
            if k < 0.01 {
                continue;
            }
            let c = &rig.chains[FINGERS_AT + s];
            let hand = self.body.world * Mat4::from_rotation_translation(self.body.solved.rot[HAND[s] as usize], self.body.solved.pos[HAND[s] as usize]) * Mat4::from_translation(-rig.rest[HAND[s] as usize]);
            // Both joints turn about the line of the knuckles, away from the palm.
            let (a, b, tip) = (c.pts[0], c.pts[1], c.pts[2]);
            let along = (rig.rest[HAND[s] as usize] - rig.rest[ARM[s] as usize]).normalize();
            let bent = |d: Vec3| d.normalize().dot(along).clamp(-1.0, 1.0).acos();
            let (first, both) = (bent(b - a), bent(tip - b));
            let hinge = (b - a).cross(along).normalize_or(Vec3::Z);
            let turn = |at: Vec3, angle: f32| Mat4::from_translation(at) * Mat4::from_quat(Quat::from_axis_angle(hinge, angle)) * Mat4::from_translation(-at);
            let one = turn(a, k * (first - 0.10).max(0.0));
            let two = one * turn(b, k * (both - first - 0.06).max(0.0));
            let at = FINGERS[s] as usize;
            joints[at] = joint(&(hand * one));
            joints[at + 1] = joint(&(hand * two));
        }
    }

    /// The hat in his hand instead of on his head, and what hangs from it.
    fn carry(&self, stage: &Stage, (at, turned): (Vec3, Quat), time: f32, joints: &mut [Joint]) {
        let rig = stage.rig(self.body.kind);
        let m = self.body.world * Mat4::from_rotation_translation(turned, at) * Mat4::from_translation(-rig.rest[HEAD as usize]);
        joints[HAT as usize] = joint(&m);
        joints[CROWN as usize] = joint(&m);
        let k = self.body.world.x_axis.length();
        for i in 0..LANTERNS {
            let hook = rig.chains[LANTERNS_AT + i].pts[0];
            // Straight down, and still swinging a little.
            let lag = Quat::from_rotation_x(0.10 * (time * 2.6 + i as f32).sin()) * Quat::from_rotation_z(0.08 * (time * 2.1 + i as f32 * 1.7).sin());
            joints[LANTERN as usize + i] = joint(&(Mat4::from_scale_rotation_translation(Vec3::splat(k), lag, m.transform_point3(hook)) * Mat4::from_translation(-hook)));
        }
    }

    /// Everything that burns, and what it lights. `joints` begin with the hat.
    fn fires(&self, stage: &Stage, burn: f32, joints: &[Joint], list: &mut DrawList) {
        let rig = stage.rig(self.body.kind);
        let time = list.time;
        let hue = AMBER.lerp(BLUE, self.dark);
        let at = |j: &Joint, p: Vec3| { let q = p.extend(1.0); Vec3::new(Vec4::from(j[0]).dot(q), Vec4::from(j[1]).dot(q), Vec4::from(j[2]).dot(q)) };
        let glow = |pos: Vec3, size: f32, color: Vec3| Particle { pos: pos.into(), size, color: color.into(), kind: part::GLOW, ..Default::default() };
        // Fires change their drawing twelve times a second here.
        let beat = |i: usize| hash01((time * 12.0) as i32, i as i32, 71);
        let mut middle = Vec3::ZERO;
        for i in 0..LANTERNS {
            let c = &rig.chains[LANTERNS_AT + i].pts;
            let p = at(&joints[(LANTERN - HAT) as usize + i], c[0].lerp(c[1], 0.60));
            middle += p / LANTERNS as f32;
            if burn > 0.02 {
                list.particles.push(glow(p, 0.34 + 0.05 * beat(i), hue * 0.42 * burn));
            }
        }
        if burn > 0.02 {
            // One light before his face and one behind the hat are as good as eight.
            let soft = PANE.lerp(BLUE, self.dark);
            let fwd = flat(self.body.facing().1).normalize_or(Vec3::NEG_Z);
            for (d, k) in [(1.15f32, 3.0f32), (-0.95, 3.0)] {
                let size = 0.55;
                list.lights.push(Light { size, ..Light::new(middle + fwd * d - Vec3::Y * 0.12, 10.5, soft * k * burn * (0.94 + 0.12 * beat(20))) });
            }
        }
        if self.body.gear.is_some() {
            let (tip, _) = self.flame(stage);
            if burn > 0.02 {
                self.tongue(tip, 0.115, hue, burn, beat(9), list);
                list.particles.push(glow(tip + Vec3::Y * 0.10, 0.95 + 0.10 * beat(10), hue * 0.42 * burn));
                list.lights.push(Light { size: 0.30, ..Light::new(tip + Vec3::Y * 0.16, 11.5, hue * 9.0 * burn * (0.92 + 0.16 * beat(11))) });
            }
        }
        if self.now.palm > 0.02 {
            let m = self.body.held(stage, L);
            let p = m.transform_point3(Vec3::ZERO) + Vec3::Y * 0.11;
            self.tongue(p, 0.10 * self.now.palm, AMBER, self.now.palm, beat(12), list);
            list.particles.push(glow(p + Vec3::Y * 0.08, 0.80, AMBER * 0.45 * self.now.palm));
            list.lights.push(Light { size: 0.25, ..Light::new(p + Vec3::Y * 0.12, 7.0, AMBER * 6.0 * self.now.palm) });
        }
        // What the lanterns burn goes up through the hat.
        if self.smoke.len() > 3 && burn > 0.05 && self.now.hat.is_none() {
            list.streak(&self.smoke, 0.10, 0.46, Vec3::new(0.30, 0.31, 0.38), ribbon::SMOKE, 0.37, 0.55 * burn);
        }
        if self.dark > 0.05 {
            self.embers(hue, burn, list);
            // Two cold lamps under the brim, to be seen from the other end of the road.
            let k = smoothstep(0.35, 1.0, self.dark) * burn;
            let big = stage.rig(self.body.kind).head;
            for x in [-1.0f32, 1.0] {
                let eye = self.body.solved.pos[HEAD as usize] + self.body.solved.rot[HEAD as usize] * (Vec3::new(x * 0.0344, -0.0105, -0.106) * big);
                list.particles.push(glow(self.body.world.transform_point3(eye), 0.30, Vec3::new(0.42, 0.66, 1.0) * 0.55 * k));
            }
        }
    }

    fn tongue(&self, p: Vec3, size: f32, color: Vec3, k: f32, beat: f32, list: &mut DrawList) {
        // It leans away from where it is being taken.
        let lean = (Vec3::Y * 1.0 - self.vel * 0.05).normalize_or(Vec3::Y);
        let high = size * (1.25 + 0.35 * beat) * (0.4 + 0.6 * k);
        list.particles.push(Particle { pos: (p + lean * high).into(), size: size * (0.6 + 0.4 * k), vel: (lean * high).into(), stretch: 1.0, color: (color * 2.6 * k).into(), opacity: 1.0, kind: part::FLAME, age: 0.3, seed: beat, ..Default::default() });
    }

    /// In the dark the hem of the coat is not quite there: it goes up in smoke, with a few sparks in it.
    fn embers(&self, hue: Vec3, burn: f32, list: &mut DrawList) {
        let time = list.time;
        for s in 0..COAT_STRINGS {
            let pts = self.body.string(COAT_AT + s);
            let Some(end) = pts.last() else { continue };
            for k in 0..3 {
                let seed = hash01(s as i32, k, 5);
                let life = 0.9 + 0.5 * seed;
                let turn = time / life + seed * 7.0;
                let (age, n) = (turn.fract(), turn.floor() as i32);
                let r = |q: u32| hash01(n, (s * 3) as i32 + k, q) - 0.5;
                let from = end.lerp(pts[pts.len() - 2], 0.9 * hash01(n, s as i32, 8));
                let p = from - self.vel * age * life * 0.55 + Vec3::new(r(1), 0.35 + 0.8 * age, r(2)) * 0.55 * age;
                list.particles.push(Particle { pos: p.into(), size: lerp(0.16, 0.52, age), color: [0.035, 0.050, 0.105], opacity: 0.62 * self.dark * (1.0 - age) * smoothstep(0.0, 0.15, age), kind: part::SMOKE, rot: seed * 6.0 + age, age, seed: r(3) + 0.5, ..Default::default() });
                if k == 0 && r(4) > 0.12 {
                    list.particles.push(Particle { pos: (p + Vec3::Y * 0.3 * age).into(), size: 0.030 * (1.0 - age), color: (hue * 2.4 * burn).into(), kind: part::MOTE, age, seed, ..Default::default() });
                }
            }
        }
    }
}

/// Where in the list of his strings they are: brim and crown first, then the lanterns, the can, two hands.
const LANTERNS_AT: usize = 2;
const FINGERS_AT: usize = LANTERNS_AT + LANTERNS + 1;
/// After the beard the coat: six strings a side.
const COAT_AT: usize = FINGERS_AT + 3;
const COAT_STRINGS: usize = 12;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beast::Kind;
    use crate::people::hal_moves::ACTS;
    use crate::scene::Library;

    fn stage() -> Stage {
        let mut s = Stage::default();
        let mut lib = Library::default();
        for k in [Kind::Person(Who::Hal), Kind::Gear(Gear::Lamppole)] {
            s.build(k, &mut lib);
        }
        assert!(lib.bodies[0].tris() < 140_000, "he is too heavy: {}", lib.bodies[0].tris());
        s
    }

    #[test]
    fn he_is_made_of_what_the_stage_thinks() {
        let s = stage();
        let rig = s.rig(Kind::Person(Who::Hal));
        assert!((HAT..FINGERS[1] + 2).len() + COUNT < rig.joint_count() && rig.joint_count() < 256);
        for i in 0..LANTERNS {
            assert_eq!(rig.chain_base(LANTERNS_AT + i), LANTERN + i as u8);
        }
        assert_eq!([rig.chain_base(FINGERS_AT), rig.chain_base(FINGERS_AT + 1)], FINGERS);
        // The coat hangs from the hips, and nothing before it does except the can.
        assert!((COAT_AT..COAT_AT + COAT_STRINGS).all(|i| rig.chains[i].parent == HIPS && rig.chains[i].pts.len() == 7));
    }

    #[test]
    fn the_pole_is_a_road() {
        let s = stage();
        let mut h = Hal::new(&s, false);
        h.act(Act::Caught);
        let mut slopes = vec![];
        for i in 0..230 {
            h.step(0.0, 1.0 / 60.0);
            h.place(&s, None, Vec3::ZERO, 0.0, Vec3::ZERO, i as f32 / 60.0, 1.0 / 60.0);
            if h.t > 1.75 && h.t < 3.80 {
                let r = h.road(&s);
                let d = r.to - r.from;
                slopes.push(d.y.atan2(flat(d).length()).to_degrees());
                // Three good strides long, from ankle height to where a man of one metre eighty looks him in the face.
                assert!(d.length() > 2.6 && r.from.y < 0.75, "{r:?}");
                let eyes = r.to + Vec3::Y * 1.66;
                assert!(flat(eyes - r.face).length() < 0.80 && (eyes.y - r.face.y).abs() < 0.45, "{:?} looks at {:?}", eyes, r.face);
            }
        }
        assert!(slopes.iter().all(|a| (22.0..29.0).contains(a)), "{slopes:?}");
    }

    #[test]
    fn he_can_do_everything_anywhere() {
        let s = stage();
        let mut h = Hal::new(&s, false);
        let mut list = DrawList::default();
        for (a, name) in ACTS {
            h.act(a);
            let (mut pos, mut yaw) = (Vec3::new(3.0, 0.0, 5.0), 0.7);
            while !h.done() {
                let (d, turn) = h.step(yaw, 1.0 / 30.0);
                (pos, yaw) = (pos + d, yaw + turn);
                h.place(&s, None, pos, yaw, Vec3::X, h.t, 1.0 / 30.0);
            }
            list.clear();
            h.draw(&s, 1, &Look::default(), &mut list);
            assert!(list.joints.iter().all(|j| j.iter().flatten().all(|x| x.is_finite())), "{name}");
        }
    }
}
