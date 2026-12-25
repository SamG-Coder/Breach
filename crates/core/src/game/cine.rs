//! Scenes: a camera of its own, things that happen at given seconds, and covering the picture for a
//! moment. Everything can be skipped, and whatever a scene would have done still happens then.

use super::cam::Stand;
use super::data::Breed;
use super::foe::Body;
use super::hero::Act;
use super::Game;
use crate::cast::Who;
use crate::math::*;
use crate::rig::bone;
use glam::Vec3;

/// What a take is measured from: the world, or somebody's eyes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    World,
    Hero,
    Who(Who),
    Foe(Breed),
}

/// One camera move of a scene.
#[derive(Clone, Debug)]
pub struct Take {
    pub secs: f32,
    pub eye: (Vec3, Vec3),
    pub look: (Vec3, Vec3),
    pub fov: (f32, f32),
}

impl Take {
    /// From one place to another, looking from one point to another.
    pub fn new(secs: f32, eye: (Vec3, Vec3), look: (Vec3, Vec3), fov: f32) -> Take {
        Take { secs, eye, look, fov: (fov, fov) }
    }
    /// A camera that stands still, but breathes.
    pub fn still(secs: f32, eye: Vec3, look: Vec3, fov: f32) -> Take {
        let on = (look - eye).normalize_or(Vec3::Z) * 0.12;
        Take { secs, eye: (eye, eye + on), look: (look, look), fov: (fov, fov) }
    }
}

/// Something that happens so many seconds into a scene.
pub type Cue = (f32, fn(&mut Game));

pub fn cue(t: f32, f: fn(&mut Game)) -> Cue {
    (t, f)
}

pub struct Cine {
    pub name: &'static str,
    takes: Vec<Take>,
    cues: Vec<Cue>,
    next: usize,
    pub t: f32,
    /// Seconds to glide into the first take.
    ease: f32,
    /// Ends with a cut instead of gliding back.
    cuts: bool,
    /// Takes that stay with a face.
    on: Vec<(usize, On)>,
}

impl Cine {
    pub fn new(name: &'static str, ease: f32, takes: Vec<Take>, cues: Vec<Cue>) -> Cine {
        debug_assert!(!takes.is_empty(), "a scene has at least one take");
        Cine { name, takes, cues, next: 0, t: 0.0, ease, cuts: false, on: vec![] }
    }
    /// Ends on the last picture, and the next one is the game again.
    pub fn cutting(mut self) -> Cine {
        self.cuts = true;
        self
    }
    /// Take `i` stays with a face: its places are measured from the eyes.
    pub fn with(mut self, i: usize, on: On) -> Cine {
        self.on.push((i, on));
        self
    }
    fn len(&self) -> f32 {
        self.takes.iter().map(|t| t.secs).sum()
    }
    /// The present take, and how far it has got in seconds.
    fn now(&self) -> (usize, f32) {
        let mut t = self.t;
        for (i, k) in self.takes.iter().enumerate() {
            if t < k.secs || i + 1 == self.takes.len() {
                return (i, t);
            }
            t -= k.secs;
        }
        (0, 0.0)
    }
    /// What the present take is measured from.
    pub fn on(&self) -> On {
        let i = self.now().0;
        self.on.iter().find(|o| o.0 == i).map_or(On::World, |o| o.1)
    }
    pub(super) fn stand(&self) -> Stand {
        let (i, t) = self.now();
        let k = &self.takes[i];
        let s = smoothstep(0.0, 1.0, saturate(t / k.secs)) * 0.6 + 0.4 * saturate(t / k.secs);
        let ease = if self.cuts && i + 1 == self.takes.len() { -1.0 } else if i == 0 { self.ease } else { 0.0 };
        Stand { eye: k.eye.0.lerp(k.eye.1, s), look: k.look.0.lerp(k.look.1, s), fov: lerp(k.fov.0, k.fov.1, s), ease }
    }
}

/// Covers the picture, does something unseen, and shows it again.
pub struct Fade {
    pub t: f32,
    pub secs: f32,
    pub white: bool,
    pub(super) then: Option<fn(&mut Game)>,
}

impl Fade {
    /// How much of the picture is covered.
    pub fn cover(&self) -> f32 {
        if self.then.is_some() { smoothstep(0.0, self.secs, self.t) } else { smoothstep(self.secs, 0.0, self.t) }
    }
}

impl Game {
    /// Begins a scene. Whatever was going on stops for it.
    pub fn play(&mut self, c: Cine) {
        self.hold_still();
        self.shots.clear();
        self.falls.clear();
        self.waves.clear();
        self.cine = Some(c);
    }
    /// The hero lets go of everything.
    pub fn hold_still(&mut self) {
        self.hero.speed = 0.0;
        self.hero.vel = Vec3::ZERO;
        self.hero.sprint = false;
        self.hero.lock = None;
        if matches!(self.hero.act, Act::Swing(_) | Act::Heavy | Act::Guard | Act::Dodge | Act::Cast(_) | Act::Sever) {
            self.hero.go(Act::Free, 0.25);
        }
        self.over.stop_looking();
        self.voice.hush();
    }
    /// Which scene is on, if any.
    pub fn scene(&self) -> Option<&'static str> {
        self.cine.as_ref().map(|c| c.name)
    }

    pub(super) fn step_cine(&mut self, real: f32) {
        if let Some(f) = &mut self.fade {
            f.t += real;
            if f.t >= f.secs {
                if let Some(then) = f.then.take() {
                    f.t = 0.0;
                    f.secs *= 1.2;
                    then(self);
                } else {
                    self.fade = None;
                }
            }
        }
        let Some(c) = &mut self.cine else { return };
        c.t += real;
        let (t, end, name) = (c.t, c.t >= c.len(), c.name);
        let mut due = vec![];
        while c.next < c.cues.len() && (c.cues[c.next].0 <= t || end) {
            due.push(c.cues[c.next].1);
            c.next += 1;
        }
        for f in due {
            f(self);
        }
        // Something may have started another scene.
        if end && self.scene() == Some(name) {
            self.cine = None;
        }
    }

    /// Jumps to the end of a scene.
    pub fn skip(&mut self) -> bool {
        let Some(c) = &mut self.cine else { return false };
        c.t = 1e6;
        self.step_cine(0.0);
        self.cam.cut = true;
        true
    }

    /// Covers the picture for a moment and does something while nobody can see it.
    pub fn fade(&mut self, secs: f32, white: bool, then: fn(&mut Game)) {
        self.fade = Some(Fade { t: 0.0, secs, white, then: Some(then) });
    }

    // ------------------------------------------------------------ The camera in scenes

    /// Where the camera stands if it is not simply behind us.
    pub(super) fn scene_view(&self) -> Option<Stand> {
        if self.title_on {
            return Some(self.title_shot().1);
        }
        if let Some(c) = &self.cine {
            let mut s = c.stand();
            if let Some(e) = self.eyes(c.on()) {
                s.eye += e;
                s.look += e;
            }
            return Some(s);
        }
        if let Some(t) = &self.talk {
            return Some(self.talk_stand(t));
        }
        self.close_stand().or(self.view)
    }

    /// Between the eyes of whoever a take is about.
    pub fn eyes(&self, on: On) -> Option<Vec3> {
        let of = |h: &crate::doll::Human| h.joint(bone::HEAD) + Vec3::Y * 0.125 * h.scale(&self.stage) * self.stage.rig(h.kind).head;
        match on {
            On::World => None,
            On::Hero => Some(of(&self.hero.body)),
            On::Who(w) => self.folk.iter().find(|f| f.who == w).map(|f| of(&f.body)),
            On::Foe(b) => self.foes.iter().find(|f| f.breed == b).map(|f| match &f.body {
                Body::Man(h) => of(h),
                _ => f.head(),
            }),
        }
    }

    /// The camera's slow flight behind the title: which shot is on, where it stands, and the hour.
    pub fn title_shot(&self) -> (usize, Stand, f32) {
        let spot = |n: &str| self.world.spot(n).pos;
        let up = |x: f32, z: f32, h: f32| Vec3::new(x, self.world.terrain.height(x, z).max(0.0) + h, z);
        let (end, view, square, last) = (spot("worlds end"), spot("landfall view"), spot("square"), spot("last lamp"));
        let to = flat(square - view).normalize_or(Vec3::X);
        let right = Vec3::new(-to.z, 0.0, to.x);
        let back = flat(end - last).normalize_or(-Vec3::X);
        let side = Vec3::new(-back.z, 0.0, back.x);
        // One sees it through a crack in the dark: a wedge in the upper half, between 45 and 60 percent
        // of the width. Whatever matters stands there.
        // Eye from and to, look from and to, field of view, seconds, hour from and to.
        type Shot = (Vec3, Vec3, Vec3, Vec3, f32, f32, f32, f32);
        let shots: [Shot; 4] = [
            // Behind the last lamp of the Avenue. The title is written over the sea.
            (last + back * 9.0 + side * 3.4 + Vec3::Y * 1.5, last + back * 7.6 + side * 2.6 + Vec3::Y * 1.8, last - back * 30.0 + Vec3::Y * 7.0, last - back * 30.0 + Vec3::Y * 8.0, 0.86, 24.0, 20.2, 20.6),
            (view - to * 4.6 + Vec3::Y * 1.8, view - to * 6.2 + right * 0.8 + Vec3::Y * 2.9, square - right * 74.0 + Vec3::Y * 30.0, square - right * 64.0 + Vec3::Y * 18.0, 0.85, 22.0, 16.7, 17.0),
            (up(square.x + 26.0, square.z + 40.0, 7.0), up(square.x - 14.0, square.z + 44.0, 8.0), square + Vec3::Y * 4.0, square + Vec3::Y * 5.0, 0.80, 20.0, 20.4, 20.7),
            (spot("avenue mid") + Vec3::Y * 2.4 + side * 1.2, spot("avenue mid") - back * 12.0 + Vec3::Y * 3.0, end + Vec3::Y * 12.0, end + Vec3::Y * 16.0, 0.72, 22.0, 5.2, 5.6),
        ];
        let all: f32 = shots.iter().map(|s| s.5).sum();
        let mut t = self.title_t % all;
        let mut i = 0;
        while t >= shots[i].5 && i + 1 < shots.len() {
            t -= shots[i].5;
            i += 1;
        }
        let s = &shots[i];
        let k = saturate(t / s.5);
        (i, Stand { eye: s.0.lerp(s.1, k), look: s.2.lerp(s.3, k), fov: s.4, ease: 0.0 }, lerp(s.6, s.7, k))
    }
}
