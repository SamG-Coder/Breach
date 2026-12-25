//! Stage directions: puts everybody, the weather and the camera where a picture or a film needs them.
//! The picture tool and the film build of the page speak this; the game itself never does.

use super::cam::Stand;
use super::data::{Breed, Thing};
use super::flow::part;
use super::week::{Disc, Origin};
use super::{foe, skills, Game};
use crate::cast::Who;
use crate::fx::{Elem, EMBER};
use crate::math::*;
use crate::sets;
use glam::Vec3;

fn nums(s: &str) -> Vec<f32> {
    s.split(',').map(|v| v.trim().parse().expect("number")).collect()
}

/// The words, for whoever asks.
pub const WORDS: &str = "part=stretch[:step] at=x,z,yaw spot=name in=office:x,z,yaw cam=yaw,pitch,dist film=eye,look,fov orbit=around,far,high,look,fov lens seed hour \
title lvl stats weapon draughts disc=pike origin=clerk clock=0..1 skill=key flag=words thing=key spawn=breed,n,far foe=index,blow hurt=index,share slip=index join=who \
fx=kind,far,size goto=who goal=metres talk=label who=key:spot do=command";

impl Game {
    /// One direction, like `at=12,-40,0` or `spawn=blot,3,6`. False if there is no such word.
    pub fn direct(&mut self, word: &str) -> bool {
        let (cmd, val) = word.split_once('=').unwrap_or((word, ""));
        let real = || val.parse::<f32>().expect("number");
        let named = val.replace('_', " ");
        match cmd {
            // part=tue_night, part=tue_night:hunt
            "part" => {
                let (p, step) = val.split_once(':').unwrap_or((val, ""));
                let i = part(p).unwrap_or_else(|| panic!("no stretch called {p}"));
                self.jump_to(i, step);
            }
            "at" => {
                let v = nums(val);
                let y = self.world.floor(Vec3::new(v[0], 500.0, v[1]));
                self.place_at(Vec3::new(v[0], y, v[1]), v[2]);
            }
            "spot" => self.place(&named),
            // A place off the map, in its own coordinates.
            "in" => {
                let (z, v) = val.split_once(':').expect("place:x,z,yaw");
                let at = sets::ZONES.iter().find(|q| q.1 == z).expect("place").2;
                let v = nums(v);
                self.place_at(at + Vec3::new(v[0], 0.0, v[1]), v.get(2).copied().unwrap_or(0.0));
            }
            "cam" => {
                let v = nums(val);
                (self.cam.yaw, self.cam.pitch, self.cam.dist) = (v[0], v[1], v[2]);
            }
            // film=eye x,y,z, look x,y,z, fov: a camera of its own. Without numbers it goes back.
            "film" if val.is_empty() => self.cam.film = None,
            "film" => {
                let v = nums(val);
                self.cam.film = Some(Stand { eye: Vec3::new(v[0], v[1], v[2]), look: Vec3::new(v[3], v[4], v[5]), fov: v.get(6).copied().unwrap_or(0.8), ease: 0.0 });
            }
            // The same as seen from us: around, how far, how high, how high it looks, fov.
            "orbit" => {
                let v = nums(val);
                let p = self.hero.pos;
                self.cam.film = Some(Stand { eye: p + yaw_dir(v[0]) * v[1] + Vec3::Y * v[2], look: p + Vec3::Y * v[3], fov: v.get(4).copied().unwrap_or(0.8), ease: 0.0 });
            }
            "hour" => self.set_hour(real()),
            // A longer or a shorter lens for the camera behind us.
            "lens" => self.cam.wide = real(),
            // The same dice again: what is filmed twice happens twice.
            "seed" => {
                self.rng = Rng::new(val.parse().expect("number"));
                self.fx.rng = Rng::new(val.parse().expect("number"));
                (self.time, self.fx.time) = (100.0, 100.0);
            }
            "title" => self.show_title(val == "1"),
            "lvl" => {
                self.sheet.lvl = real() as u32;
                self.rest();
            }
            "stats" => {
                self.sheet.stats = [real() as u32; 6];
                self.rest();
            }
            "weapon" => {
                self.sheet.tier = (real() as usize).min(2);
                self.week.set("armed");
            }
            "disc" => self.week.disc = Disc::from_key(val).expect("discipline"),
            "origin" => self.week.origin = Origin::from_key(val).expect("origin"),
            "draughts" => self.sheet.things[Thing::Draught as usize] = real() as u32,
            // How far the clock face of Overtime has filled.
            "clock" => {
                self.week.set("overtime");
                self.over.full = real();
            }
            "skill" => {
                self.gain_skill(skills::entry(val).expect("skill").key);
            }
            "flag" => self.week.set(&named),
            "thing" => self.gain(Thing::from_key(val).expect("thing"), 1),
            // spawn=breed,how many,how far ahead[,how wide]
            "spawn" => {
                let v: Vec<&str> = val.split(',').collect();
                let (n, d) = (v[1].parse::<usize>().expect("how many"), v[2].parse::<f32>().expect("how far"));
                let wide: f32 = v.get(3).map_or(0.45, |s| s.parse().expect("how wide"));
                let lvl = self.sheet.lvl;
                for i in 0..n {
                    let a = self.hero.yaw + (i as f32 - (n - 1) as f32 * 0.5) * wide;
                    let p = self.hero.pos + yaw_dir(a) * d;
                    self.spawn(Breed::from_key(v[0]).expect("breed"), lvl, p, a + PI, foe::BAND);
                }
            }
            // foe=index,blow: starts an attack at once.
            "foe" => {
                let v = nums(val);
                self.foes[v[0] as usize].aware = true;
                self.force(v[0] as usize, v[1] as usize);
            }
            // Someone has just struck at us and hit nothing: slip=index
            "slip" => {
                let id = self.foes[real() as usize].id;
                self.missed(Some(id));
            }
            // hurt=index,share: this much of its health is left, and it takes offence.
            "hurt" => {
                let v = nums(val);
                let f = &mut self.foes[v[0] as usize];
                (f.hp, f.aware) = (f.max * v[1], true);
            }
            // join=quiet: somebody fights at our side.
            "join" => {
                let p = self.hero.pos + yaw_dir(self.hero.yaw - PI * 0.5) * 2.0;
                self.join(Who::from_key(val).expect("who"), p);
            }
            // who=nell:kitchen
            "who" => {
                let (w, s) = named.split_once(':').expect("who:spot");
                self.stand(Who::from_key(w).expect("who"), s, super::folk::IDLE);
            }
            // fx=fire,4,1.2[,side]: an effect so far ahead, so big.
            "fx" => {
                let v: Vec<&str> = val.split(',').collect();
                let n = |i: usize| v.get(i).map_or(0.0, |s| s.parse::<f32>().expect("number"));
                let yaw = self.hero.yaw;
                let q = self.hero.pos + yaw_dir(yaw) * n(1) + yaw_dir(yaw - PI * 0.5) * n(3);
                let q = Vec3::new(q.x, self.world.floor(q + Vec3::Y), q.z);
                let dust = Vec3::new(0.62, 0.50, 0.36);
                match v[0] {
                    "strike" => self.fx.strike(q + Vec3::Y * 1.1, yaw_dir(yaw), Vec3::new(4.0, 2.5, 0.9), n(2)),
                    "dust" => self.fx.dust(q, dust, 14, n(2), 2.0),
                    "ring" => self.fx.dust_ring(q, dust, 16, n(2), 5.0),
                    "pillar" => self.fx.pillar(q, EMBER, n(2), 5.0, 1.2),
                    "arc" => self.fx.arc(q + Vec3::Y, self.hero.pos + Vec3::Y * 1.2, Elem::Storm.color(), n(2), 0.3),
                    e => self.fx.blast(Elem::from_name(e).expect("element"), q + Vec3::Y * 0.4, n(2)),
                }
            }
            "talk" => self.chat(&named),
            // Anything the page may say as well: do=skip, do=slots_pick_nell
            "do" => {
                let a = self.command(&named);
                println!("{named}: {a}");
            }
            // Before somebody's face.
            "goto" => {
                let i = self.folk.iter().position(|f| f.key() == val).expect("nobody of that name is here");
                let (p, yaw) = (self.folk[i].pos, self.folk[i].yaw);
                self.place_at(p + yaw_dir(yaw) * 1.7, yaw + PI);
            }
            // So many metres before wherever the story wants us.
            "goal" => {
                self.look_up();
                let d = val.parse().unwrap_or(1.5);
                let at = self.goal.at.expect("nowhere to go");
                let q = at + flat(self.hero.pos - at).normalize_or(Vec3::Z) * d;
                self.place_at(q.with_y(at.y + 0.5), dir_yaw(flat(at - q)));
            }
            _ => return false,
        }
        true
    }

    /// Uses one attack of a creature's list at once, whatever it was doing.
    pub fn force(&mut self, i: usize, blow: usize) {
        let mut v = std::mem::take(&mut self.foes);
        if let Some(f) = v.get_mut(i) {
            f.blow = blow;
            f.set(foe::State::Strike);
            self.begin_blow(f);
        }
        v.append(&mut self.foes);
        self.foes = v;
    }

    /// The end of a great one gets pictures of its own: the last blow from the side, the fall from
    /// below.
    pub fn great_fall(&mut self, id: u32) {
        use super::cine::{Cine, Take};
        let me = self.hero.pos;
        if self.quiet() || self.dead.is_some() || self.foes.iter().any(|f| f.id != id && f.after_hero() && f.pos.distance(me) < 18.0) {
            return;
        }
        let Some(f) = self.foes.iter().find(|f| f.id == id) else { return };
        let (c, size, tall) = (f.pos, f.radius(), f.height());
        let d = flat(c - me).normalize_or(yaw_dir(self.hero.yaw));
        let r = Vec3::new(-d.z, 0.0, d.x);
        let mid = me.lerp(c, 0.55) + Vec3::Y * (0.54 * tall).min(1.9);
        let from = |s: f32| mid + r * s * (3.3 + 1.4 * size + 1.05 * (tall - 1.8).max(0.0)) + Vec3::Y * 0.10;
        let s = if self.world.clear(mid, from(-1.0), 0.3) > self.world.clear(mid, from(1.0), 0.3) { -1.0 } else { 1.0 };
        if self.world.clear(mid, from(s), 0.3) < 0.8 {
            return;
        }
        let low = c + (r * s * 0.75 + d * 0.65).normalize() * (2.5 + 1.6 * size) + Vec3::Y * 0.45;
        let low = Vec3::new(low.x, low.y.max(self.world.floor(low + Vec3::Y) + 0.30), low.z);
        let up = Vec3::Y;
        self.hero.lock = None;
        self.slow(0.16, 0.95);
        self.cine = Some(Cine::new(
            "fall",
            0.0,
            vec![
                Take { secs: 0.95, eye: (from(s) + up * 0.1, from(s) - r * s * 0.35), look: (mid, mid + d * 0.15), fov: (0.66, 0.60) },
                Take { secs: 1.55, eye: (low, low + up * 0.06 - d * 0.15), look: (c + up * 0.60 * tall, c + up * 0.24 * tall), fov: (0.78, 0.72) },
            ],
            vec![],
        ));
    }
}
