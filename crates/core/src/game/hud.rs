//! What the page draws over the picture: one JSON object for every picture. The contract is
//! `docs/PROTOCOL.md`, and a test holds both against each other.

use super::cine::Cine;
use super::data::*;
use super::foe::State;
use super::json::{object, quote, J};
use super::skills;
use super::windows::perk_name;
use super::{Game, DEAD};
use crate::math::*;
use crate::sets::{self, Zone};
use crate::terrain::place;
use crate::world::LampKind;
use glam::{Vec2, Vec3};

/// Loudness of the surroundings.
#[derive(Clone, Copy, Default)]
pub struct Hum {
    pub wind: f32,
    pub birds: f32,
    pub crickets: f32,
    pub water: f32,
    pub fire: f32,
    pub hall: f32,
    pub leaves: f32,
    pub rain: f32,
    pub office: f32,
    pub tram: f32,
    pub city: f32,
    pub sea: f32,
}

/// Parts of the Marches: key, spots around which they lie and how far they reach, name, and a line.
const REGIONS: [(&str, &str, f32, &str, &str); 9] = [
    ("worldsend", "worlds end", 46.0, "World's End", "The land stops here"),
    ("avenue", "avenue mid", 250.0, "The Long Avenue", "Somebody lights it, every night"),
    ("threshold", "square", 118.0, "Threshold", "Everybody comes through here once"),
    ("toll", "toll keeper", 52.0, "Tollbridge", "None shall pass who has not paid"),
    ("landfall", "blots 1", 150.0, "Landfall", "Where everybody falls out"),
    ("paperwood", "paperwood deep", 170.0, "Paperwood", "Some of it is still legible"),
    ("cut", "cut duel", 130.0, "The Cut", "No witnesses"),
    ("archive", "archive mouth", 70.0, "The Archive", "Every oath ever sworn"),
    ("sea", "last lamp", 90.0, "World's End", "The land stops here"),
];

impl Game {
    /// `w` and `h`: the size of the page's picture, in its own units.
    pub fn hud(&self, w: f32, h: f32) -> String {
        let mode = if self.title_on {
            "title"
        } else if self.cine.is_some() {
            "scene"
        } else if self.talk.is_some() {
            "talk"
        } else if self.dead.is_some() {
            "dead"
        } else if self.calm() {
            "walk"
        } else {
            "play"
        };
        object(|j| {
            j.str("m", mode).str("mood", self.mood());
            self.hum_json(j);
            let cover = self.turned().max(self.fade.as_ref().map_or(0.0, |f| f.cover()));
            if cover > 0.0 {
                // What it fades through is the page's affair, unless it is meant to blind one.
                j.num("fade", cover).yes("white", self.fade.as_ref().is_some_and(|f| f.white));
            }
            if self.ink > 0.0 {
                j.yes("ink", true);
            }
            if mode == "title" {
                j.int("relieved", self.week.flag("relieved") as u32);
                return;
            }
            let part = self.part();
            j.str("part", part.key).str("step", &self.step_key()).str("day", self.week.day.name());
            j.yes("real", sets::zone(self.hero.pos).real()).str("place", self.place_name()).str("time", &self.clock_face()).yes("dark", self.night() > 0.5);
            j.str("name", &if sets::zone(self.hero.pos).real() { self.week.badge.clone() } else { self.week.over_head() }).num("sh", self.fx.shake.min(1.0));
            if let Some(u) = &self.up {
                j.str("up", u.name).int("upn", self.upn);
                if !u.arg.is_empty() {
                    j.str("uparg", &u.arg);
                }
            }
            if self.hush > 0.0 {
                j.yes("hush", true);
            }
            self.near_things(j, mode, w, h);
            match mode {
                "play" => self.play_json(j, w, h),
                "talk" => self.talk_json(j, w, h),
                "scene" => {}
                "dead" => {
                    if let Some(d) = &self.dead {
                        j.obj("dead", |j| {
                            j.str("why", &d.why).num("left", (DEAD - d.t).max(0.0)).num("of", DEAD).yes("help", false);
                        });
                    }
                }
                _ => {
                    j.int("pay", self.week.pay);
                }
            }
            if !matches!(mode, "talk" | "dead") {
                self.said_json(j, w, h);
            }
            if let Some(s) = &self.stretch {
                s.hud(self, j);
            }
        })
    }

    fn on(&self, p: Vec3, w: f32, h: f32) -> Option<(f32, f32, f32)> {
        self.project(p).map(|(x, y, d)| ((x * 0.5 + 0.5) * w, (0.5 - y * 0.5) * h, d))
    }
    fn seen(&self, p: Vec3, w: f32, h: f32) -> Option<(f32, f32, f32)> {
        self.on(p, w, h).filter(|a| a.0 > -40.0 && a.0 < w + 40.0 && a.1 > -40.0 && a.1 < h + 40.0)
    }

    /// Where to, what to press E for, and names over heads.
    fn near_things(&self, j: &mut J, mode: &str, w: f32, h: f32) {
        let me = self.hero.pos;
        if matches!(mode, "scene" | "talk") {
            return;
        }
        if !self.goal.task.is_empty() {
            j.obj("goal", |j| {
                j.str("h", self.goal.head).str("t", &self.fill(&self.goal.task)).str("n", &self.goal.n);
                let to = self.goal.at.map(|p| super::nav::first_turn(&self.world, me, p));
                if let Some(p) = to.filter(|p| p.distance(me) > 1.5 && sets::zone(*p) == sets::zone(me)) {
                    // Above a head, or a little above a thing, and where that is on the ground.
                    let up = if self.folk.iter().any(|f| f.pos.distance(p) < 0.6) { 2.35 } else { 1.7 };
                    if let (Some(a), Some(b)) = (self.seen(p + Vec3::Y * up, w, h), self.on(p, w, h)) {
                        j.raw("at", &format!("[{:.1},{:.1},{:.1},{:.1},{:.1}]", a.0, a.1, p.distance(me), b.0, b.1));
                    }
                }
            });
        }
        if let Some((_, p, verb, what)) = self.reach() {
            if let Some(a) = self.seen(p, w, h) {
                j.raw("use", &format!("[{:.1},{:.1},{},{}]", a.0, a.1, quote(verb), quote(&what)));
            }
        }
        let tags: Vec<String> = self
            .folk
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.hidden && !f.aloof && f.pos.distance(me) < 11.0)
            .filter_map(|(i, f)| {
                let a = self.seen(self.folk_head(i) + Vec3::Y * 0.12, w, h)?;
                Some(format!("[{:.1},{:.1},{:.2},{}]", a.0, a.1, smoothstep(11.0, 7.0, f.pos.distance(me)), quote(&self.name_here(i))))
            })
            .collect();
        if !tags.is_empty() {
            j.list("tags", &tags);
        }
        if !self.week.perks.is_empty() {
            let perks: Vec<String> = self.week.perks.iter().map(|p| format!("[{},{},{}]", quote(&p.0), quote(perk_name(&p.0)), p.1)).collect();
            j.list("perks", &perks);
        }
    }

    /// Voices in passing, and words that jump out of hits.
    fn said_json(&self, j: &mut J, w: f32, h: f32) {
        if let Some((who, text, call)) = self.voice.now() {
            let name = self.name_of(who);
            let at = self.mouth(who, w, h);
            j.obj("say", |j| {
                j.int("n", self.voice.n).str("k", who).str("w", &name).str("t", text).yes("c", call);
                if let Some((x, y)) = at {
                    j.raw("at", &format!("[{x:.1},{y:.1}]"));
                }
            });
        }
        let pops: Vec<String> = self.fx.pops.iter().filter_map(|p| self.seen(p.pos, w, h).map(|a| format!("[{:.1},{:.1},{:.1},{},{},{:.2},{:.2}]", a.0, a.1, a.2, quote(&p.text), quote(p.kind), p.age, p.seed))).collect();
        if !pops.is_empty() {
            j.list("pops", &pops);
        }
    }

    /// Where somebody's mouth is, if one can see it: the tail of a balloon points at it.
    fn mouth(&self, who: &str, w: f32, h: f32) -> Option<(f32, f32)> {
        use super::foe::Body;
        use crate::rig::bone::MOUTH;
        let p = if who == "you" {
            self.hero.body.joint(MOUTH)
        } else if who == "addie" {
            (!self.addie.gone).then_some(self.addie.pos)?
        } else if let Some(f) = self.folk.iter().find(|f| f.key() == who && !f.hidden) {
            f.body.joint(MOUTH)
        } else {
            match &self.foes.iter().find(|f| f.breed.key() == who)?.body {
                Body::Man(b) => b.joint(MOUTH),
                _ => return None,
            }
        };
        self.seen(p, w, h).map(|a| (a.0, a.1))
    }
    fn talk_json(&self, j: &mut J, w: f32, h: f32) {
        let Some(t) = &self.talk else { return };
        let picks: Vec<&str> = t.picks.iter().map(|p| p.0.as_str()).collect();
        let (name, at) = (self.name_of(t.who), self.mouth(t.who, w, h));
        j.obj("talk", |j| {
            j.int("n", t.n).str("k", t.who).str("w", &name).str("t", &t.text).int("c", t.shown() as u32).yes("d", t.done()).strs("p", &picks).yes("wait", t.wait > 0.05 || self.up.is_some() || t.text.is_empty());
            if let Some((x, y)) = at {
                j.raw("at", &format!("[{x:.1},{y:.1}]"));
            }
        });
    }

    /// Everything about a fight, and about whoever fights.
    fn play_json(&self, j: &mut J, w: f32, h: f32) {
        let (s, hero) = (&self.sheet, &self.hero);
        let me = hero.pos;
        j.num("hp", hero.hp.max(0.0)).num("hpm", s.max_hp()).num("br", hero.sp / s.max_sp());
        j.int("lvl", s.lvl).num("xp", s.xp as f32 / xp_for(s.lvl) as f32).int("points", s.points).int("coin", s.coin).str("disc", self.week.disc.trade().key);
        j.int("draughts", s.has(Thing::Draught)).num("dcd", hero.potion);
        let arts: Vec<String> = (0..4)
            .map(|i| {
                let Some(e) = s.arts[i].and_then(skills::entry) else { return "null".into() };
                let wait = e.art.as_ref().map_or(1.0, |a| a.wait);
                object(|j| {
                    j.str("k", e.key).str("n", e.name).num("cd", hero.cools[i] / wait).yes("ok", hero.cools[i] <= 0.0).int("lvl", self.skill(e.key));
                })
            })
            .collect();
        j.list("arts", &arts);
        if self.week.flag("overtime") {
            let on = self.overtime();
            j.num("ot", if on { self.over.left / super::overtime::LAST } else { self.over.full }).yes("oton", on);
        }
        if !self.addie.gone {
            j.num("addie", saturate(hero.assist / 15.0));
        }
        j.yes("danger", self.danger());
        // The compass.
        j.num("head", wrap_angle(-self.cam.yaw));
        let bearing = |p: Vec3| wrap_angle(self.cam.yaw - dir_yaw(flat(p - me)));
        let mut dial = vec![];
        let mut mark = |k: &str, p: Vec3| dial.push(format!("[{},{:.3},{:.0}]", quote(k), bearing(p), flat(p - me).length()));
        if let Some(p) = self.goal.at.filter(|p| sets::zone(*p) == sets::zone(me)) {
            mark("goal", super::nav::first_turn(&self.world, me, p));
        }
        for f in &self.foes {
            if f.ours {
                mark("friend", f.pos);
            } else if f.hostile() && f.aware && f.pos.distance(me) < 45.0 {
                mark("foe", f.pos);
            }
        }
        j.list("dial", &dial);
        // Blows on their way from somewhere that is not in the picture, and how soon they land.
        let shown = |p: Vec3| self.on(p, w, h).is_some_and(|a| a.0 > w * 0.015 && a.0 < w * 0.985 && a.1 > 0.0 && a.1 < h);
        let behind: Vec<String> = self
            .foes
            .iter()
            .filter(|f| f.hostile() && f.target.is_none() && !f.struck && f.current().is_some() && f.pos.distance(me) < 26.0 && !shown(f.center()))
            .map(|f| format!("[{:.2},{:.2}]", bearing(f.pos), saturate(f.t / f.times(&self.stage).0.max(0.1))))
            .collect();
        if !behind.is_empty() {
            j.list("behind", &behind);
        }
        j.int("near", self.foes.iter().filter(|f| f.after_hero() && f.pos.distance(me) < 15.0).count() as u32);
        if let Some(d) = self.foes.iter().filter(|f| f.hostile()).map(|f| f.pos.distance(me)).filter(|d| *d < 40.0).min_by(f32::total_cmp) {
            j.num("first", d);
        }
        if let Some(t) = self.coming() {
            j.num("coming", t.0).yes("parry", t.1);
        }
        let boss = self.boss();
        let eye = self.cam.view.pos;
        let foes: Vec<String> = self
            .foes
            .iter()
            .enumerate()
            .filter(|(i, f)| Some(*i) != boss && !f.ours && f.alive() && f.state != State::Sleep && f.pos.distance(me) < 38.0 && (f.aware || f.hp < f.max || hero.lock == Some(f.id)))
            .filter_map(|(_, f)| {
                let p = f.head();
                let a = self.seen(p, w, h)?;
                if self.world.clear(eye, p, 0.05) < 0.96 {
                    return None;
                }
                let warn = f.current().is_some() && !f.struck;
                Some(object(|j| {
                    j.int("i", f.id).num("x", a.0).num("y", a.1).num("d", a.2).num("hp", saturate(f.hp / f.max)).num("lag", saturate((f.hp + f.lag) / f.max)).num("co", saturate(f.poise / f.info().poise)).int("lvl", f.lvl).str("n", f.info().name);
                    j.yes("w", warn).yes("open", f.open()).yes("t", hero.lock == Some(f.id));
                }))
            })
            .collect();
        if !foes.is_empty() {
            j.list("foes", &foes);
        }
        if let Some(a) = hero.lock.and_then(|id| self.foes.iter().find(|f| f.id == id)).and_then(|f| self.seen(f.center(), w, h)) {
            j.raw("lock", &format!("[{:.1},{:.1}]", a.0, a.1));
        }
        if let Some(f) = boss.map(|i| &self.foes[i]) {
            let i = f.info();
            j.obj("boss", |j| {
                j.str("n", i.name).str("s", i.sub);
                if !f.bare {
                    j.num("hp", saturate(f.hp / f.max)).num("lag", saturate((f.hp + f.lag) / f.max));
                }
                j.num("co", saturate(f.poise / i.poise.max(1.0))).yes("open", f.open()).yes("w", f.current().is_some() && !f.struck).str("lvl", &if f.breed == Breed::Hal { "?".into() } else { f.lvl.to_string() });
            });
        }
        if !self.party.members.is_empty() {
            let party: Vec<String> = self
                .party
                .members
                .iter()
                .filter_map(|m| Some((m, self.foes.iter().find(|f| f.id == m.id)?)))
                .map(|(m, f)| {
                    object(|j| {
                        j.str("k", m.who.key()).str("n", &self.name_of(m.who.key())).num("hp", saturate(f.hp / f.max)).yes("up", m.down <= 0.0);
                        if let Some(a) = self.seen(f.head(), w, h) {
                            j.num("x", a.0).num("y", a.1);
                        }
                    })
                })
                .collect();
            j.list("party", &party);
        }
        if self.week.perk("steady") > 0 {
            j.int("steady", self.week.perk("steady"));
        }
        if let Some((k, name, foe)) = self.close_name() {
            j.obj("close", |j| {
                j.num("k", k).str("n", &name).yes("foe", foe);
            });
        }
    }

    /// The next blow that will land on us if nobody does anything: in how many seconds, and whether a
    /// blade can meet it.
    fn coming(&self) -> Option<(f32, bool)> {
        let hits = self.foes.iter().filter(|f| f.after_hero() && !f.struck).filter_map(|f| {
            let b = f.current()?;
            let r = match b.area {
                Area::Circle { r, ahead } => r + ahead,
                Area::Cone { r, .. } => r,
                Area::Lane { len, .. } => len,
            } + b.lunge.max(b.leap)
                + f.radius();
            (flat(f.pos - self.hero.pos).length() < r + 0.4).then(|| (f.times(&self.stage).0 - f.t, b.parry))
        });
        hits.filter(|h| h.0 > 0.0).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    // ------------------------------------------------------------ Where we are

    /// The part of the Marches around us, or nothing if it has no name.
    fn region_here(&self) -> &'static str {
        let me = self.hero.pos;
        if sets::inside(me) {
            return "";
        }
        // The Avenue is long and narrow, and begins where the town ends.
        let (a, b) = (self.spot("avenue head"), self.spot("worlds end"));
        let along = seg_dist2(xz(me), xz(a), xz(b)).0.sqrt();
        let near = |r: &&(&str, &str, f32, &str, &str)| match r.0 {
            "avenue" => along < 12.0,
            _ => flat(me - self.spot(r.1)).length() < r.2,
        };
        REGIONS.iter().find(near).map_or("", |r| if r.0 == "sea" { "worldsend" } else { r.0 })
    }
    /// In words.
    pub fn place_name(&self) -> &'static str {
        match sets::zone(self.hero.pos) {
            Zone::Marches => REGIONS.iter().find(|r| r.0 == self.region_here()).map_or("The Marches", |r| r.3),
            Zone::Tram => "Line 9",
            Zone::Street => "Sol's noodle bar",
            Zone::Office => "Breach Notices",
            Zone::Roof => "The roof",
            Zone::Flat => "Home",
            Zone::Ante => "The antechamber",
            Zone::Archive => "The Archive",
        }
    }
    /// A banner when one comes somewhere new, and what there is to hear.
    pub(super) fn step_region(&mut self, real: f32) {
        self.region_t += real;
        if self.region_t < 0.35 {
            return;
        }
        self.region_t = 0.0;
        self.hum = self.listen();
        if self.quiet() || self.dead.is_some() || self.hush > 0.0 {
            return;
        }
        let k = self.region_here();
        if k.is_empty() || k == self.region {
            return;
        }
        // Not while hopping back and forth over a border.
        if self.region_next != k {
            self.region_next = k;
            return;
        }
        self.region = k;
        let Some(r) = REGIONS.iter().find(|r| r.0 == k) else { return };
        let been = format!("been {k}");
        let new = !self.week.flag(&been);
        self.week.set(&been);
        let (now, every) = (self.real, format!("region {k}"));
        if new || self.said.get(&every).is_none_or(|t| now - t > 150.0) {
            self.said.insert(every, now);
            self.emit(|j| {
                j.str("e", "region").str("k", k).str("t", r.3).str("x", r.4).yes("new", new);
            });
            self.week.name(r.3);
        }
    }

    // ------------------------------------------------------------ What one hears

    /// Which music fits.
    fn mood(&self) -> &'static str {
        if self.title_on {
            return "title";
        }
        if let Some(m) = self.stretch.as_ref().and_then(|s| s.mood(self)) {
            return m;
        }
        if self.dead.is_some() {
            return "none";
        }
        if let Some(i) = self.boss() {
            return match self.foes[i].breed {
                Breed::Hal => "hal",
                Breed::Toll => "toll",
                Breed::Regards => "duel",
                Breed::Registrar => "registrar",
                _ => "battle",
            };
        }
        if self.danger() {
            return "battle";
        }
        match sets::zone(self.hero.pos) {
            Zone::Tram => "tram",
            Zone::Office if self.air.power < 0.5 => "outage",
            Zone::Office => "office",
            Zone::Roof => "roof",
            Zone::Flat => "flat",
            Zone::Street => "supper",
            Zone::Ante => "ante",
            Zone::Archive => "archive",
            Zone::Marches => match self.region {
                "threshold" => "town",
                "paperwood" => "wood",
                "cut" => "cut",
                _ => "landfall",
            },
        }
    }

    fn hum_json(&self, j: &mut J) {
        let h = &self.hum;
        let all = [("wind", h.wind), ("birds", h.birds), ("crickets", h.crickets), ("water", h.water), ("fire", h.fire), ("hall", h.hall), ("leaves", h.leaves), ("rain", h.rain), ("office", h.office), ("tram", h.tram), ("city", h.city), ("sea", h.sea)];
        j.obj("hum", |j| {
            for (k, v) in all {
                if v > 0.01 {
                    j.num(k, v);
                }
            }
        });
    }
    fn listen(&self) -> Hum {
        let p = self.cam.view.pos;
        let storm = self.air.storm;
        match sets::zone(p) {
            Zone::Tram => return Hum { tram: 1.0, rain: 0.35, ..Hum::default() },
            Zone::Street => return Hum { city: 0.6, rain: 0.4 + 0.6 * storm, ..Hum::default() },
            Zone::Office => return Hum { office: self.air.power, rain: 0.15 + 0.6 * storm, wind: 0.5 * storm, ..Hum::default() },
            Zone::Roof => return Hum { wind: 0.7, city: 0.5, ..Hum::default() },
            Zone::Flat => return Hum { city: 0.25, rain: 0.25, ..Hum::default() },
            Zone::Ante => return Hum { hall: 0.5, ..Hum::default() },
            Zone::Archive => return Hum { hall: 0.9, leaves: 0.15, ..Hum::default() },
            Zone::Marches => {}
        }
        let t = &self.world.terrain;
        let q = xz(p);
        let night = self.night();
        let mut wet = 0.0f32;
        for i in 0..12 {
            let a = yaw_dir(i as f32 / 12.0 * TAU);
            for (r, k) in [(5.0, 1.0), (13.0, 0.6), (28.0, 0.28)] {
                if t.height(p.x + a.x * r, p.z + a.z * r) < -0.05 {
                    wet += k;
                }
            }
        }
        let falls = smoothstep(210.0, 25.0, q.distance(place::FALLS));
        let river = smoothstep(60.0, 8.0, q.distance(place::BRIDGE)) * 0.5;
        let woods = t.forest_at(q);
        let fire = self.world.lamps.iter().filter(|l| l.kind == LampKind::Fire).map(|l| l.pos.distance(p)).fold(1e9, f32::min);
        Hum {
            wind: 0.35 + 0.35 * smoothstep(12.0, 70.0, p.y) + 0.1 * self.wind().length(),
            birds: (1.0 - night) * (0.45 + 0.55 * woods),
            crickets: night,
            water: saturate(wet / 9.0 + falls + river),
            fire: 1.0 / (1.0 + (fire * 0.35).powi(2)),
            leaves: woods,
            sea: smoothstep(260.0, 60.0, xz(self.spot("worlds end")).distance(q)),
            ..Hum::default()
        }
    }
    /// Whose scene is on, for whoever films it.
    pub fn filmed(&self) -> Option<&Cine> {
        self.cine.as_ref()
    }
}

/// The square of the Marches shown on the map: its north-west corner and its side.
pub const SHEET: (Vec2, f32) = (Vec2::new(-680.0, -680.0), 1360.0);
