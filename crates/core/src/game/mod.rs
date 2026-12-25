//! The game: one struct that owns everything and moves it forward.
//!
//! What happens in which order is the business of the stretches (`stretch/`, `flow.rs`), what outlives
//! them that of the week (`week.rs`). Here is only what is always there: time, light, and the picture.

pub mod addie;
pub mod book;
pub mod cam;
pub mod chart;
pub mod cine;
pub mod command;
pub mod data;
pub mod film;
pub mod flow;
pub mod foe;
pub mod folk;
pub mod hero;
pub mod hud;
pub mod input;
pub mod json;
pub mod nav;
pub mod overtime;
#[cfg(test)]
mod pace;
pub mod party;
pub mod save;
pub mod shots;
pub mod skills;
pub mod spell;
pub mod staging;
pub mod stretch;
pub mod talk;
pub mod voice;
pub mod week;
pub mod windows;

use crate::cast::Who;
use crate::doll::Stage;
use crate::fx::{Elem, Fx, EMBER, STAMP};
use crate::math::*;
use crate::scene::{DrawList, Env, Inst, View};
use crate::sets::{self, Air, Zone};
pub use crate::world::Spot;
use crate::world::{LampKind, World};
use addie::Addie;
use cam::{Cam, Stand};
use cine::{Cine, Fade};
use data::*;
use flow::{Goal, Offer, Stretch, Turn};
use foe::{Foe, Nest};
use folk::Folk;
use glam::{Vec2, Vec3, Vec4};
use hero::{Act, Hero, Sheet};
pub use flow::Day;
pub use input::{Btn, Input, ARTS, BTNS};
use overtime::Overtime;
use party::Party;
use shots::{Fall, Shot, Wave};
use std::collections::HashMap;
use talk::Talk;
use voice::Voice;
use week::Week;
use windows::Windows;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Hero,
    Addie,
    Friend,
    Foe,
}

/// Damage on its way to a creature.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub dmg: f32,
    /// What it does to composure.
    pub poise: f32,
    pub from: Vec3,
    pub at: Vec3,
    pub push: f32,
    pub elem: Option<Elem>,
    /// How hard it feels; 0 for damage over time.
    pub weight: f32,
    pub by: By,
    /// An art, not the blade itself.
    pub magic: bool,
}

/// Things a stretch may be waiting for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note {
    /// Feet at the edge of deep water, or of the map.
    Water,
    Edge,
    /// A blow has been answered: by stepping aside late, or with the blade.
    Dodge,
    Parry,
    Hurt,
    Seen(Breed),
    /// We have hit it, and this is what is left of its health, 0 to 1.
    Struck(Breed, f32),
    Kill(Breed),
    /// A friend is down.
    Down(Breed),
    WindUp { id: u32, breed: Breed, call: &'static str, parry: bool, mark: bool, eta: f32 },
    Cast(usize),
    Level(u32),
}

pub struct Game {
    pub world: World,
    pub stage: Stage,
    pub hero: Hero,
    pub sheet: Sheet,
    pub week: Week,
    /// The present stretch of the week. Not here while it is being called.
    pub stretch: Option<Box<dyn Stretch>>,
    /// What it wants now, and what there is to press E for.
    pub goal: Goal,
    pub offers: Vec<Offer>,
    turn: Option<Turn>,
    /// Where it was when it was last written down.
    kept: String,
    notes: Vec<Note>,
    cues: Vec<String>,
    pub foes: Vec<Foe>,
    pub nests: Vec<Nest>,
    pub folk: Vec<Folk>,
    pub party: Party,
    pub shots: Vec<Shot>,
    pub falls: Vec<Fall>,
    pub waves: Vec<Wave>,
    pub fx: Fx,
    pub cam: Cam,
    pub addie: Addie,
    /// What is said in passing.
    pub voice: Voice,
    /// The conversation going on.
    pub talk: Option<Talk>,
    pub cine: Option<Cine>,
    pub fade: Option<Fade>,
    /// The window the game wants open, how many there have been, and what is in them.
    pub up: Option<windows::Up>,
    pub upn: u32,
    pub win: Windows,
    /// A camera that a stretch has set up, for as long as it wants.
    pub view: Option<Stand>,
    pub over: Overtime,
    pub nav: nav::Nav,
    pub input: Input,
    pub rng: Rng,
    /// Time in the world, which can run slow, and outside of it.
    pub time: f32,
    pub real: f32,
    pub hour: f32,
    /// Whether the hours go by of themselves.
    pub clock: bool,
    /// Where the hour is being moved to, and how long that still takes.
    drift: Option<(f32, f32)>,
    /// Storm and power, for the places by day.
    pub air: Air,
    /// How brightly each lamp of the Avenue burns, 0 to 1.
    pub wicks: Vec<f32>,
    /// Somebody else is being played: the clip on a phone.
    pub role: Option<Who>,
    pub aspect: f32,
    /// Menus stop the world.
    pub paused: bool,
    /// Fights stay inside this circle.
    pub arena: Option<(Vec3, f32)>,
    /// The great ones are locked on to without being asked.
    pub keep_eyes: bool,
    /// What one looks at when idle.
    pub gaze: Option<Vec3>,
    /// Pause between attacks, and damage taken: how hard it is.
    pub mercy: f32,
    pub harm: f32,
    /// How wide the windows of parries and nods are; 1 as they are meant.
    pub generous: f32,
    charge: f32,
    dodged: bool,
    /// Lying there, for so many seconds, and what of.
    pub dead: Option<Dead>,
    next_id: u32,
    slow: (f32, f32),
    stop: f32,
    /// The last blow heavy enough for two drawings of its own: where, its colour, and when.
    burst: (Vec3, Vec3, f32),
    /// How long its first and its second drawing stay.
    stills: (f32, f32),
    /// The same for the one cut that turns the whole picture black: where, and when.
    black: (Vec3, f32),
    /// Whether whoever plays wants to see those.
    pub flashes: bool,
    /// Whether numbers jump out of hits.
    pub numbers: bool,
    /// The colour of danger: red, blue or yellow.
    pub peril: usize,
    /// How long lines stay, and how bright the picture is, both 1 as they are meant.
    pub patience: f32,
    pub light: f32,
    /// Seconds for which the world holds back, so that somebody can find the right key.
    pub lull: f32,
    /// Seconds without any interface.
    pub hush: f32,
    said: HashMap<String, f32>,
    events: Vec<String>,
    /// A ring of light running over the ground: from where, how old, colour.
    pub scan: Option<(Vec3, f32, Vec3)>,
    clouds: f32,
    /// How much of the picture is drawn in ink, for stills.
    pub ink: f32,
    /// Nobody is playing yet; the camera flies about by itself.
    pub title_on: bool,
    title_t: f32,
    /// Part of the world we are in, and the one that may be next.
    pub region: &'static str,
    region_next: &'static str,
    region_t: f32,
    hum: hud::Hum,
    /// Brightness of the picture, for scenes with a face in dark grass.
    meter: f32,
}

/// Ten seconds on the ground.
pub struct Dead {
    /// "Sat on by a Blot".
    pub why: String,
    pub t: f32,
}
/// How long one lies there if nobody presses anything.
pub const DEAD: f32 = 10.0;

impl Game {
    pub fn new(world: World, stage: Stage) -> Game {
        let sheet = Sheet::default();
        let start = world.spot("landfall");
        let hero = Hero::new(&stage, &sheet, start.pos, start.yaw);
        let wicks = vec![1.0; world.avenue.len()];
        Game {
            cam: Cam::new(start.pos + Vec3::Y * 1.5, start.yaw),
            addie: Addie::new(start.pos + Vec3::Y * 1.8),
            voice: Voice::default(),
            nav: nav::Nav::new(&world),
            week: Week::default(),
            stretch: None,
            goal: Goal::default(),
            offers: vec![],
            turn: None,
            kept: String::new(),
            notes: vec![],
            cues: vec![],
            talk: None,
            cine: None,
            fade: None,
            up: None,
            upn: 0,
            win: Windows::default(),
            view: None,
            over: Overtime::default(),
            party: Party::default(),
            folk: vec![],
            nests: vec![],
            hero,
            sheet,
            world,
            stage,
            foes: vec![],
            shots: vec![],
            falls: vec![],
            waves: vec![],
            fx: Fx::default(),
            input: Input::default(),
            rng: Rng::new(4113),
            time: 0.0,
            real: 0.0,
            hour: 9.0,
            clock: false,
            drift: None,
            air: Air::default(),
            wicks,
            role: None,
            aspect: 16.0 / 9.0,
            paused: false,
            arena: None,
            keep_eyes: true,
            gaze: None,
            mercy: 1.0,
            harm: 1.0,
            generous: 1.0,
            charge: 0.0,
            dodged: false,
            dead: None,
            next_id: 0,
            slow: (1.0, 0.0),
            stop: 0.0,
            burst: (Vec3::ZERO, Vec3::ONE, -9.0),
            stills: (0.042, 0.042),
            black: (Vec3::ZERO, -9.0),
            flashes: true,
            numbers: false,
            peril: 0,
            patience: 1.0,
            light: 1.0,
            lull: 0.0,
            hush: 0.0,
            said: HashMap::new(),
            events: vec![],
            scan: None,
            clouds: 0.45,
            ink: 0.0,
            title_on: false,
            title_t: 0.0,
            region: "",
            region_next: "",
            region_t: 0.0,
            hum: hud::Hum::default(),
            meter: 1.0,
        }
    }

    /// Nobody about, nothing going on: before a stretch puts everybody in their places.
    pub fn clear_stage(&mut self) {
        self.foes.clear();
        self.nests.clear();
        self.folk.clear();
        self.party.clear();
        self.shots.clear();
        self.falls.clear();
        self.waves.clear();
        self.arena = None;
        self.talk = None;
        self.cine = None;
        self.fade = None;
        self.up = None;
        self.win = Windows::default();
        self.view = None;
        self.gaze = None;
        self.dead = None;
        self.lull = 0.0;
        self.slow = (1.0, 0.0);
        self.notes.clear();
        self.cues.clear();
        self.voice.hush();
        let full = self.over.full;
        self.over = Overtime::default();
        self.over.full = full;
        self.clock = false;
        self.drift = None;
        self.air = Air::default();
        self.role = None;
        self.ink = 0.0;
        self.wicks.fill(1.0);
        self.addie.gone = true;
        self.fx.clear();
        let h = &mut self.hero;
        h.go(Act::Free, 0.0);
        (h.holds, h.off, h.face, h.say, h.hang, h.armed, h.buffer) = (None, None, None, None, false, 0.0, None);
        self.rest();
    }
    /// Everything is well again.
    pub fn rest(&mut self) {
        let h = &mut self.hero;
        (h.hp, h.sp, h.assist, h.cools) = (self.sheet.max_hp(), self.sheet.max_sp(), 0.0, [0.0; 4]);
    }

    // ------------------------------------------------------------ Who one is

    /// A place where nobody fights: everything by day, and the antechamber.
    pub fn calm(&self) -> bool {
        let z = sets::zone(self.hero.pos);
        z.real() || z == Zone::Ante
    }
    /// The body that belongs to the place: the real one by day, the other one at night.
    pub fn dress(&mut self) {
        let who = self.role.unwrap_or(if sets::zone(self.hero.pos).real() { Who::You } else { Who::Avatar });
        if self.hero.who != who {
            self.hero.who = who;
            self.hero.body.kind = crate::beast::Kind::Person(who);
            self.hero.body.settle(&self.stage);
        }
    }
    /// One of the two bodies that may change has got another skeleton.
    pub fn refit(&mut self, who: Who, r: crate::rig::Rig) {
        self.stage.refit(crate::beast::Kind::Person(who), r);
        if self.hero.who == who {
            self.hero.body.settle(&self.stage);
        }
    }
    pub fn weapon(&self) -> &'static Weapon {
        weapon_of(self.week.disc, self.sheet.tier)
    }
    pub fn atk(&self) -> f32 {
        let s = &self.sheet;
        self.weapon().atk + 2.5 * s.plus as f32 + 1.5 * s.strength() + s.lvl as f32
    }

    // ------------------------------------------------------------ Talking to the page

    /// Queues something for the page: a sound, a window, a line.
    pub fn emit(&mut self, f: impl FnOnce(&mut json::J)) {
        self.events.push(json::object(f));
    }
    /// Everything queued since the last call, as a JSON array.
    pub fn events(&mut self) -> String {
        for s in std::mem::take(&mut self.fx.sounds) {
            // Direction and distance become stereo position and volume.
            let (mut gain, mut pan) = (s.gain, 0.0);
            if let Some(p) = s.pos {
                let v = &self.cam.view;
                let d = p - v.pos;
                let l = d.length();
                gain *= (1.0 / (1.0 + (l * 0.10).powi(2))) * smoothstep(90.0, 40.0, l);
                pan = (v.rot * Vec3::X).dot(d) / l.max(1.5) * smoothstep(0.5, 4.0, l);
            }
            if gain > 0.012 {
                self.events.push(json::object(|j| {
                    j.str("e", "sfx").str("n", s.name).num("g", gain).num("p", pan * 0.8).num("r", s.rate);
                }));
            }
        }
        let e = std::mem::take(&mut self.events);
        format!("[{}]", e.join(","))
    }
    /// A small notice at the edge of the screen.
    pub fn toast(&mut self, kind: &str, title: &str, text: &str) {
        self.emit(|j| {
            j.str("e", "toast").str("k", kind).str("t", title).str("x", text);
        });
    }
    /// Now is the moment to teach this.
    pub fn learn(&mut self, what: &str) {
        self.emit(|j| {
            j.str("e", "learn").str("k", what);
        });
    }
    /// A number that jumps out of a hit, for those who want that.
    fn number(&mut self, at: Vec3, text: String, kind: &'static str) {
        if self.numbers {
            self.fx.pop(at, text, kind);
        }
    }

    // ------------------------------------------------------------ Time

    /// The world slows down for a while; whoever plays less so.
    pub fn slow(&mut self, scale: f32, secs: f32) {
        self.slow = (scale, secs);
    }
    /// Everything holds its breath.
    pub fn stop(&mut self, secs: f32) {
        self.stop = self.stop.max(secs);
    }
    /// The instant a heavy blow lands gets two drawings in black, white and its own colour,
    /// but never more than one a second.
    pub fn impact(&mut self, at: Vec3, color: Vec3) {
        if self.flashes && self.real - self.burst.2.max(self.black.1) > 1.0 {
            self.burst = (at, color, self.real);
            self.stills = (0.042, 0.042);
            self.stop(0.10);
        }
    }
    /// The same for the one blow that everything led to: long enough to be looked at.
    pub fn freeze(&mut self, at: Vec3, color: Vec3, secs: f32) {
        if self.flashes {
            self.burst = (at, color, self.real);
            self.stills = (0.07, secs);
        }
        self.stop(secs + 0.10);
    }
    /// The hour on the clock, now or in so many seconds.
    pub fn set_hour(&mut self, h: f32) {
        (self.hour, self.drift) = (h.rem_euclid(24.0), None);
    }
    pub fn drift_to(&mut self, h: f32, secs: f32) {
        self.drift = Some((h, secs.max(0.01)));
    }
    /// How fast the world goes, and how fast whoever plays.
    fn rates(&self) -> (f32, f32) {
        if let Some(r) = self.held() {
            return r;
        }
        if self.stop > 0.0 {
            return (0.03, 0.03);
        }
        // While somebody reads an oath in the air, everything else has to wait.
        if self.is_up("oath") {
            return (0.10, 0.10);
        }
        let (mut w, mut h) = (1.0, 1.0);
        if self.lull > 0.0 {
            let k = lerp(1.0, 0.14, smoothstep(0.0, 0.3, self.lull));
            w *= k;
            h *= k;
        }
        if self.slow.1 > 0.0 {
            let k = lerp(1.0, self.slow.0, smoothstep(0.0, 0.25, self.slow.1));
            w *= k;
            h *= k.sqrt();
        }
        (w, h)
    }
    /// Someone nearby means harm.
    pub fn danger(&self) -> bool {
        self.foes.iter().any(|f| f.hostile() && f.aware && f.pos.distance(self.hero.pos) < 30.0)
    }
    /// Nobody is in charge of the hero right now.
    pub fn quiet(&self) -> bool {
        self.title_on || self.talk.is_some() || self.cine.is_some() || self.up.is_some() || self.turn.is_some() || self.fade.as_ref().is_some_and(|f| f.then.is_some())
    }

    pub fn update(&mut self, real: f32, input: Input) {
        let real = real.clamp(0.0, 0.1);
        self.input = input;
        self.real += real;
        if self.paused {
            self.input.clear();
            return;
        }
        let n = (real / 0.02).ceil().max(1.0);
        for _ in 0..n as i32 {
            self.step(real / n);
            let look = (self.input.look, self.input.zoom);
            self.input.after();
            (self.input.look, self.input.zoom) = look;
        }
        self.camera(real);
        self.input.after();
        self.fx.step_pops(real);
    }

    fn step(&mut self, real: f32) {
        let (w, h) = self.rates();
        self.stop = (self.stop - real).max(0.0);
        self.slow.1 = (self.slow.1 - real).max(0.0);
        self.lull = (self.lull - real).max(0.0);
        self.hush = (self.hush - real).max(0.0);
        let (dw, dh) = (real * w, real * h);
        self.time += dw;
        self.week.secs += if self.title_on { 0.0 } else { real };
        if self.clock {
            self.hour = (self.hour + dw / 60.0) % 24.0;
        }
        if let Some((to, left)) = &mut self.drift {
            self.hour += (*to - self.hour) * (real / *left).min(1.0);
            *left -= real;
            if *left <= 0.0 {
                self.set_hour(self.hour);
            }
        }
        if let Some(s) = &mut self.scan {
            s.1 += real;
            if s.1 > 3.0 {
                self.scan = None;
            }
        }
        self.dress();
        self.step_windows(real);
        if self.quiet() {
            self.step_talk(real);
            if self.cine.is_some() && (self.input.take(Btn::Jump) || self.input.take(Btn::Use)) {
                self.skip();
            }
            self.input.clear();
        }
        self.keys();
        self.step_hero(dh, real);
        self.step_overtime(dh, real);
        self.step_foes(dw);
        self.step_shots(dw);
        self.step_folk(dw);
        self.step_party(dw);
        self.step_addie(real);
        self.step_voice(real);
        self.step_cine(real);
        self.step_dead(real);
        self.step_turn(real);
        if !self.title_on {
            self.step_stretch(dw, real);
        }
        self.step_region(real);
        if self.title_on {
            let before = self.title_shot().0;
            self.title_t += real;
            let (shot, _, hour) = self.title_shot();
            self.hour = hour;
            self.cam.cut |= shot != before;
        }
        self.meter = damp(self.meter, if self.hero.act == Act::Lie { 0.55 } else { 1.0 }, 1.4, real);
        let wind = self.wind();
        self.fx.step(lerp(dw, dh, 0.5), wind);
    }

    /// Keys that do not depend on what the hero is doing.
    fn keys(&mut self) {
        if self.quiet() || self.over.looking().is_some() || self.dead.is_some() || matches!(self.hero.act, Act::Led | Act::Lie) {
            return;
        }
        if self.input.take(Btn::Overtime) {
            self.go_overtime();
        }
        if self.input.take(Btn::Addie) {
            self.ask_addie();
        }
        if self.input.take(Btn::Use) {
            self.use_it();
        }
    }

    // ------------------------------------------------------------ Falling, and getting up again

    /// Health is at nothing.
    fn goes_down(&mut self) {
        if self.with_stretch(|s, g| s.beaten(g)).unwrap_or(false) {
            return;
        }
        self.hero.go(Act::Dead, 0.10);
        self.hero.lock = None;
        self.slow(0.25, 1.6);
        self.fx.ui("death");
        let by = self.hero.by.map_or("", |b| b.info().name);
        let why = match self.hero.by {
            Some(Breed::Blot | Breed::RedBlot | Breed::GoldBlot) => format!("Sat on by a {by}"),
            Some(Breed::Usher | Breed::HeadUsher) => "Shown out".into(),
            Some(_) => format!("Beaten by {by}"),
            None => "Gravity, mostly".into(),
        };
        self.dead = Some(Dead { why, t: 0.0 });
    }
    fn step_dead(&mut self, real: f32) {
        let Some(d) = &mut self.dead else { return };
        d.t += real;
        if d.t >= DEAD {
            self.up_again();
        }
    }
    /// From the beginning of the present step, with everything whole.
    pub fn up_again(&mut self) {
        if self.dead.take().is_none() {
            return;
        }
        let i = self.week.part;
        let at = self.stretch.as_ref().map_or(String::new(), |s| s.keep());
        self.begin_part(i, &at);
        self.hero.safe = 2.0;
    }

    // ------------------------------------------------------------ Rewards

    pub fn gain_xp(&mut self, n: u32) {
        if n == 0 {
            return;
        }
        self.sheet.xp += n;
        self.emit(|j| {
            j.str("e", "xp").int("n", n);
        });
        while self.sheet.lvl < TOP && self.sheet.xp >= xp_for(self.sheet.lvl) {
            self.sheet.xp -= xp_for(self.sheet.lvl);
            self.level_up();
        }
    }
    fn level_up(&mut self) {
        self.sheet.lvl += 1;
        self.sheet.points += POINTS;
        self.hero.hp = self.sheet.max_hp();
        self.hero.glee = 3.0;
        let p = self.hero.pos;
        self.fx.ring(p + Vec3::Y * 0.3, STAMP * 0.5, 0.5, 3.0, 0.6);
        self.fx.flakes(p + Vec3::Y, Vec3::Y, EMBER * 0.5, 22, 3.0, 0.06);
        let lvl = self.sheet.lvl;
        self.emit(|j| {
            j.str("e", "level").int("n", lvl);
        });
        self.fx.ui("level");
        self.note(Note::Level(lvl));
    }
    pub fn gain_coin(&mut self, n: u32) {
        if n > 0 {
            self.sheet.coin += n;
            self.emit(|j| {
                j.str("e", "coin").int("n", n);
            });
        }
    }
    /// Money of the day.
    pub fn gain_pay(&mut self, n: u32) {
        if n > 0 {
            self.week.pay += n;
            self.emit(|j| {
                j.str("e", "pay").int("n", n);
            });
        }
    }
    pub fn gain(&mut self, t: Thing, n: u32) {
        self.sheet.things[t as usize] += n;
        self.emit(|j| {
            j.str("e", "thing").str("k", t.key()).str("t", t.name()).int("n", n);
        });
    }
    /// Something under one's name.
    pub fn title(&mut self, t: &str) {
        if !self.sheet.titles.iter().any(|x| x == t) {
            self.sheet.titles.push(t.to_string());
            self.toast("title", "Title", t);
        }
    }
    /// Tells the stretch.
    pub fn note(&mut self, n: Note) {
        self.notes.push(n);
    }
    /// The living great one that has noticed us.
    pub fn boss(&self) -> Option<usize> {
        self.foes.iter().position(|f| f.info().boss && f.alive() && !f.ours && f.aware)
    }

    // ------------------------------------------------------------ Light and weather

    /// Towards the sun, for the hour of the day.
    pub fn sun(&self) -> Vec3 {
        sun_at(self.hour)
    }
    pub fn night(&self) -> f32 {
        smoothstep(0.12, -0.05, self.sun().y)
    }
    pub fn wind(&self) -> Vec3 {
        match sets::zone(self.hero.pos) {
            Zone::Marches => {
                let g = 0.75 + 0.45 * noise2(self.time * 0.23, 0.0, 61) + 0.25 * noise2(self.time * 0.9, 3.0, 62);
                let a = 0.42 + 0.35 * noise2(self.time * 0.05, 9.0, 63);
                let k = if self.title_on { 2.4 } else { 1.0 };
                Vec3::new(a.cos(), 0.0, a.sin()) * (1.35 * g).max(0.1) * k
            }
            // Under the open sky of the city it comes in gusts, along the street.
            Zone::Street | Zone::Roof => Vec3::new(0.35, 0.0, 0.94) * (0.8 + 0.5 * noise2(self.time * 0.4, 1.0, 64)) * (1.0 + self.air.storm),
            _ => Vec3::new(0.02, 0.0, 0.10),
        }
    }
    fn env(&self) -> Env {
        let eye = self.cam.view.pos;
        let air = Air { hour: self.hour, time: self.time, ..self.air };
        let mut e = sets::env(eye, &air).unwrap_or_else(|| {
            let sun = self.sun();
            Env { sun, moon: Vec3::new(-sun.x, (-sun.y).max(0.25), 0.55).normalize(), clouds: self.clouds, ..Env::default() }
        });
        let w = self.wind();
        e.wind = Vec2::new(w.x, w.z) * 0.8;
        e.exposure *= self.meter;
        e.light = self.light;
        e.hurt = self.hero.hurt;
        e.lens = self.cam.lens;
        e.ink = e.ink.max(self.ink);
        e.hero = (self.hero.pos + Vec3::Y * 1.05).extend(self.cam.window());
        let age = self.real - self.burst.2;
        e.impact = self.burst.0.extend(if age < self.stills.0 { 1.0 } else if age < self.stills.0 + self.stills.1 { 2.0 } else { 0.0 });
        e.impact_color = self.burst.1;
        let age = (self.real - self.black.1) / 0.36;
        if (0.0..1.0).contains(&age) {
            e.impact = self.black.0.extend(3.0 + 0.999 * age);
            e.impact_color = EMBER;
        }
        let hp = self.hero.hp / self.sheet.max_hp();
        e.low_health = if self.calm() { 0.0 } else { smoothstep(0.34, 0.12, hp) * if self.hero.act == Act::Dead { 1.6 } else { 1.0 } };
        if let Some((p, t, c)) = self.scan {
            e.scan = Vec4::new(p.x, p.y, p.z, t * 34.0);
            e.scan_color = c.extend(smoothstep(0.0, 0.1, t) * smoothstep(3.0, 1.6, t));
        }
        if let (Some(s), false) = (&self.stretch, self.title_on) {
            s.light(self, &mut e);
        }
        e
    }

    // ------------------------------------------------------------ The picture

    /// Fills the list with everything that is not part of the fixed world.
    pub fn draw(&mut self, list: &mut DrawList, dt: f32) {
        list.clear();
        list.view = self.cam.view;
        list.env = self.env();
        list.time = self.time;
        list.dt = dt;
        list.cut = std::mem::take(&mut self.cam.cut);
        if self.over.looking().is_some() && !self.quiet() {
            return self.draw_close(list);
        }
        self.draw_lamps(list);
        self.draw_avenue(list);
        self.draw_things(list);
        if !self.hero.hidden && !self.title_on {
            self.hero.body.draw(&self.stage, 1, &self.hero.look, list);
            list.push.push(self.hero.pos.extend(0.55));
            self.draw_ghosts(list);
        }
        self.draw_foes(list);
        self.draw_folk(list);
        self.draw_shots(list);
        self.draw_addie(list);
        if let (Some(s), false) = (&self.stretch, self.title_on) {
            s.draw(self, list);
        }
        self.fx.draw(list);
        // A bracket under whoever is locked on.
        if let Some(f) = self.hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id)) {
            list.marks.push(crate::scene::Mark {
                pos: f.pos.into(),
                radius: f.radius() + 0.75,
                kind: crate::scene::mark::TARGET,
                progress: 0.5,
                yaw: self.real * 0.7,
                color: [1.5, 0.9, 0.6],
                strength: 0.9,
                ..Default::default()
            });
        }
    }

    /// The lamps of the Avenue, as brightly as somebody lets them burn. None by day.
    fn draw_avenue(&self, list: &mut DrawList) {
        let (eye, dark) = (list.view.pos, self.night());
        let mut lit: Vec<(f32, Vec3, f32)> = self
            .world
            .avenue
            .iter()
            .zip(&self.wicks)
            .map(|(p, k)| (p.pos + Vec3::Y * p.height, k * dark))
            .filter(|l| l.1 > 0.01)
            .map(|(p, k)| (p.distance(eye), p, k))
            .filter(|l| l.0 < 520.0)
            .collect();
        lit.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, (d, p, k)) in lit.into_iter().enumerate() {
            let flick = 0.92 + 0.08 * noise2(self.time * 6.0, p.x, 43);
            // Far away a lamp is a dot of light and lights nothing.
            if i < 16 && d < 130.0 {
                list.lights.push(crate::scene::Light::new(p, 13.0, Vec3::new(1.0, 0.56, 0.22) * 7.0 * k * flick * smoothstep(130.0, 80.0, d)));
            }
            list.particles.push(crate::scene::Particle { pos: p.into(), size: 0.34 * (1.0 + d * 0.012), color: (EMBER * 0.8 * k * flick).into(), kind: crate::scene::part::GLOW, age: 0.3, seed: p.z.fract(), ..Default::default() });
        }
    }

    fn draw_lamps(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        let night = self.night();
        let mut near: Vec<(f32, &crate::world::Lamp)> = self
            .world
            .lamps
            .iter()
            .filter(|l| night > 0.02 || l.kind != LampKind::Night)
            .map(|l| (l.pos.distance(eye) - l.radius, l))
            .filter(|l| l.0 < 150.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, (d, l)) in near.iter().take(40).enumerate() {
            let s = l.pos.x * 3.1 + l.pos.z * 1.7;
            let flick = 0.86 + 0.14 * noise2(self.time * 7.0, s, 41) + 0.08 * noise2(self.time * 17.0, s, 42);
            let k = match l.kind {
                LampKind::Night => night,
                LampKind::Always => 1.0,
                LampKind::Fire => flick,
                LampKind::Ghost => 0.7 + 0.3 * flick,
            };
            if k <= 0.01 {
                continue;
            }
            let fade = smoothstep(150.0, 90.0, *d);
            list.lights.push(l.light(k * fade));
            list.props.extend(self.world.flame(l, if l.kind == LampKind::Ghost { 1.0 } else { k }, eye, self.time));
            // Sparks over open fires.
            let Some((base, high)) = l.flame else { continue };
            let ember = if l.kind == LampKind::Fire { Vec3::new(4.5, 1.5, 0.3) } else { Vec3::new(0.5, 1.6, 4.5) };
            if i < 12 && *d < 45.0 {
                for n in 0..9 {
                    let h = hash01(n, (s * 10.0) as i32, 7);
                    let t = (self.time * (0.35 + 0.3 * h) + h * 7.0).fract();
                    let a = h * 40.0 + self.time * 0.8;
                    let p = base + Vec3::new(a.cos() * 0.24 * (0.4 + t), 0.4 + t * (1.0 + h) * 1.6, a.sin() * 0.24 * (0.4 + t)) * high;
                    let c = ember * k * (1.0 - t);
                    list.particles.push(crate::scene::Particle { pos: p.into(), size: 0.022 * (1.2 - t), color: c.into(), age: t, seed: h, ..Default::default() });
                }
            }
        }
    }

    /// Smoke, sails and whatever else moves without thinking.
    fn draw_things(&self, list: &mut DrawList) {
        let eye = list.view.pos;
        let s = self.world.sails_at;
        let turn = glam::Quat::from_rotation_y(s.yaw) * glam::Quat::from_rotation_z(self.time * 0.42);
        list.props.push((self.world.movers.sails, Inst::posed(s.pos, turn, 1.0)));
        let w = self.wind();
        for (i, p) in self.world.smoke.iter().enumerate() {
            if p.distance(eye) > 260.0 {
                continue;
            }
            // One ribbon that curls, widens and is gone.
            let h = hash01(i as i32, 0, 3);
            let across = Vec3::Y.cross(p.with_y(0.0) - eye.with_y(0.0)).normalize_or(Vec3::X);
            let pts: Vec<Vec3> = (0..=18)
                .map(|k| {
                    let t = k as f32 / 18.0;
                    let curl = (t * 8.5 - self.time * 0.55 + h * 9.0).sin() * 0.42 + (t * 15.0 - self.time * 0.9 + h * 5.0).sin() * 0.14;
                    *p + Vec3::Y * (7.4 * t.powf(0.9)) + w * t * t * 3.6 + across * curl * smoothstep(0.0, 0.5, t)
                })
                .collect();
            list.streak(&pts, 0.34, 2.5, Vec3::new(0.84, 0.86, 0.92), crate::scene::ribbon::SMOKE, h, 0.52);
        }
        for (i, &(p, wide)) in self.world.mist.iter().enumerate() {
            if p.distance(eye) > 420.0 {
                continue;
            }
            // A haze one can look through, and drops that fly in arcs.
            for k in 0..9 {
                let h = hash01(i as i32, k, 7);
                let t = (self.time * (0.10 + 0.03 * h) + h * 3.0 + k as f32 / 9.0).fract();
                let x = (hash01(i as i32, k, 8) * 2.0 - 1.0) * wide;
                list.particles.push(crate::scene::Particle {
                    pos: (p + Vec3::new(x, (0.10 + t * 0.50) * wide, t * wide * 0.50) + w * t * 0.9).into(),
                    size: wide * (0.34 + 0.34 * t),
                    color: [0.92, 0.97, 1.0],
                    opacity: 0.34 * smoothstep(0.0, 0.25, t) * smoothstep(1.0, 0.45, t),
                    kind: crate::scene::part::SMOKE,
                    rot: h * 6.0 + t * 0.4,
                    age: t,
                    seed: h,
                    ..Default::default()
                });
            }
            for k in 0..40 {
                let h = |n: i32| hash01(i as i32 * 64 + k, n, 9);
                let t = (self.time * (0.75 + 0.35 * h(0)) + h(1) * 5.0).fract();
                let speed = wide * (0.55 + 0.50 * h(2));
                list.particles.push(crate::scene::Particle {
                    pos: (p + Vec3::new((h(3) * 2.0 - 1.0) * wide * (1.0 + 0.25 * t), speed * t * (1.0 - t) * 1.9, (0.05 + (0.25 + 0.40 * h(4)) * t) * wide)).into(),
                    size: 0.050 + 0.060 * h(5) * (1.0 - t),
                    color: [0.92, 0.98, 1.0],
                    kind: crate::scene::part::DROP,
                    age: t,
                    seed: h(6),
                    ..Default::default()
                });
            }
        }
    }

    pub fn view(&self) -> View {
        self.cam.view
    }
}

/// Direction of the sun at an hour of the day.
pub fn sun_at(hour: f32) -> Vec3 {
    // The best light of the day is when the sun stands low, so it takes its time there, and hurries
    // where nobody looks: the hour on the clock, and the hour by the sun.
    const BY: [(f32, f32); 12] = [(0.0, 0.0), (4.4, 4.4), (6.0, 6.0), (7.7, 7.0), (9.2, 9.2), (12.0, 12.0), (15.4, 15.4), (16.3, 16.75), (18.2, 17.82), (19.2, 18.7), (20.4, 20.4), (24.0, 24.0)];
    let h = hour.rem_euclid(24.0);
    let i = BY.iter().rposition(|x| x.0 <= h).unwrap_or(0).min(BY.len() - 2);
    let ((a, x), (b, y)) = (BY[i], BY[i + 1]);
    let hour = lerp(x, y, (h - a) / (b - a));
    let a = (hour - 6.0) / 12.0 * PI;
    Vec3::new(a.cos() * 0.92, a.sin(), 0.42 * a.sin().abs() + 0.12).normalize()
}
