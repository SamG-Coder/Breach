//! Puts the built world on the terrain and answers "can I stand here?".

use crate::built::hump;
use crate::marches::{self, avenue::Rows};
use crate::math::*;
use crate::mesh::Mesh;
use crate::scene::{DrawList, Env, Inst, Library, Light, Model};
use crate::terrain::{Terrain, SEA, WORLD};
use crate::wild::{Post, Wild};
use crate::{city, halls, sets};
use glam::{Quat, Vec2, Vec3, Vec4};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LampKind {
    /// Lit from dusk to dawn.
    Night,
    /// Magic: steady, always on.
    Always,
    /// Flickers, throws sparks.
    Fire,
    /// Blue ghost-fire in the crypt.
    Ghost,
    /// The throne hall's fires, which light one after another.
    Hall(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub pos: Vec3,
    pub radius: f32,
    pub color: Vec3,
    pub kind: LampKind,
    /// Across half: how soft the light is right next to it.
    pub size: f32,
    /// An open fire: where it burns and how high.
    pub flame: Option<(Vec3, f32)>,
}

impl Lamp {
    /// Its light when it burns with strength `k`.
    pub fn light(&self, k: f32) -> Light {
        Light { size: self.size, ..Light::new(self.pos, self.radius, self.color * k) }
    }
}

/// Oriented box that blocks movement.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub c: Vec2,
    pub half: Vec2,
    /// Direction of the box's local X axis.
    pub x: Vec2,
    pub y0: f32,
    pub y1: f32,
}

impl Wall {
    fn local(&self, p: Vec2) -> Vec2 {
        let d = p - self.c;
        Vec2::new(d.dot(self.x), d.dot(self.x.perp()))
    }
    /// Does the straight way from `a` to `b` lead into it?
    pub fn bars(&self, a: Vec3, b: Vec3, r: f32) -> bool {
        let y = (a.y + b.y) * 0.5;
        if y + 1.2 < self.y0 || y > self.y1 - 0.25 {
            return false;
        }
        let (p, q) = (self.local(xz(a)), self.local(xz(b)));
        let (d, h) = (q - p, self.half + Vec2::splat(r));
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p, d, h) in [(p.x, d.x, h.x), (p.y, d.y, h.y)] {
            if d.abs() < 1e-5 {
                if p.abs() > h {
                    return false;
                }
                continue;
            }
            let (u, v) = ((-h - p) / d, (h - p) / d);
            t0 = t0.max(u.min(v));
            t1 = t1.min(u.max(v));
        }
        t0 < t1
    }
    pub fn holds(&self, p: Vec3, r: f32) -> bool {
        let l = self.local(xz(p)).abs();
        p.y > self.y0 && p.y < self.y1 && l.x < self.half.x + r && l.y < self.half.y + r
    }
}

/// A walkable strip above the ground: bridges and the pier.
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub a: Vec3,
    pub b: Vec3,
    pub half: f32,
    pub rise: f32,
}

impl Deck {
    fn height(&self, p: Vec2) -> Option<f32> {
        let (a, b) = (xz(self.a), xz(self.b));
        let d = b - a;
        let t = (p - a).dot(d) / d.length_squared();
        let side = (p - a).perp_dot(d.normalize()).abs();
        ((0.0..=1.0).contains(&t) && side <= self.half).then(|| lerp(self.a.y, self.b.y, t) + hump(t) * self.rise)
    }
}

/// A place with a facing: where someone stands or something happens.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub pos: Vec3,
    pub yaw: f32,
}

impl Spot {
    /// Which way a building or prop looks: models are made with their front at +Z.
    pub fn front(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos())
    }
}

/// Models the game itself moves around.
#[derive(Clone, Copy, Default)]
pub struct Movers {
    pub sails: u16,
    pub chest: u16,
    pub chest_open: u16,
    pub door: u16,
    pub herb: u16,
    /// The clock window by night and by day, its short and its long hand.
    pub clock: [u16; 4],
    /// The measuring stone, what is left of it, its needle, and the note on it.
    pub assayer: [u16; 4],
    /// First drawing of a blue and of a warm fire; the others follow.
    pub flames: [u16; 2],
    /// What the scenes in the other places move about.
    pub sets: city::Sets,
}

pub struct World {
    pub terrain: Terrain,
    pub posts: Vec<Post>,
    pub walls: Vec<Wall>,
    pub decks: Vec<Deck>,
    pub lamps: Vec<Lamp>,
    pub smoke: Vec<Vec3>,
    /// Where falling water lands, and how wide the spray is.
    pub mist: Vec<(Vec3, f32)>,
    pub movers: Movers,
    pub sails_at: Spot,
    pub spots: HashMap<&'static str, Spot>,
    pub chests: Vec<Spot>,
    pub waystones: Vec<(&'static str, Spot)>,
    /// Models that a stretch of the week moves about or changes: a drawer, a parcel, the visor.
    pub moving: HashMap<&'static str, u16>,
    /// The lamps of the Avenue in the order he lights them: where each stands and how high it burns.
    /// How brightly is the game's affair, see `Game::wicks`.
    pub avenue: Vec<Post>,
    /// Which of them stand where: the ones along the road from Tollbridge are his as well.
    pub rows: Rows,
    /// Whatever never stops moving: see [`marches::stir`].
    pub drifts: Vec<marches::Drift>,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

const HASH: f32 = 8.0;
/// Index bit that marks a wall rather than a post.
const WALL: u32 = 1 << 31;

/// Yaw that turns a +Z front towards `d`.
pub fn face(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}

/// The crypt lies far outside the valley, on the other side of the Gate.
pub const CRYPT: Vec3 = Vec3::new(6000.0, 0.0, 6000.0);
pub fn crypt(x: f32, y: f32, z: f32) -> Vec3 {
    CRYPT + Vec3::new(x, y, z)
}
pub fn in_crypt(p: Vec3) -> bool {
    p.x > 4000.0
}
/// Floor of the throne hall relative to the entrance.
pub const HALL_Y: f32 = -6.0;
/// The throne stands this much higher than the hall.
pub const THRONE_Y: f32 = halls::STEPS[5].0;
/// Holes in the first two vaults: centre and radius.
const OCULI: [(Vec3, f32); 2] = [(Vec3::new(0.0, 15.75, -8.0), 1.9), (Vec3::new(0.0, 18.4, -56.0), 2.9)];
/// Middle of the great clock.
const ROSE: Vec3 = Vec3::new(0.0, HALL_Y + 15.0, -151.72);

/// What the clock over the throne shows.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Morning behind it, not the moon.
    pub day: bool,
    pub light: f32,
    /// Minutes after twelve.
    pub minutes: f32,
}

impl Default for Clock {
    fn default() -> Self {
        Clock { day: false, light: 1.0, minutes: -5.0 }
    }
}

/// The air of the crypt around `eye`. One light falls in from outside: through a hole in the
/// first vault, through another in the second, and then through the clock.
pub fn crypt_env(eye: Vec3, clock: &Clock) -> Env {
    let mut e = Env::crypt();
    let z = eye.z - CRYPT.z;
    let k = smoothstep(0.5, 5.0, (z + 30.0).abs().min((z + 86.0).abs())) * clock.light;
    if z > -86.0 {
        let (p, r) = OCULI[(z < -30.0) as usize];
        e.key = Vec3::new(0.10, 1.0, 0.07);
        e.window = (CRYPT + p).extend(r);
        e.key_color = Vec3::new(0.66, 0.86, 1.12) * 4.6 * k;
    } else {
        e.key = Vec3::new(0.0, 0.505, -1.0);
        e.window = (CRYPT + ROSE).extend(halls::ROSE);
        e.dial = Vec4::new(clock.minutes / 720.0, clock.minutes / 60.0, 1.0, 0.0);
        e.key_color = if clock.day { Vec3::new(1.50, 1.02, 0.62) } else { Vec3::new(0.62, 0.84, 1.20) } * 4.8 * k;
    }
    e
}

fn crypt_floor(p: Vec3) -> f32 {
    let l = p - CRYPT;
    if l.z > -72.0 {
        0.0
    } else if l.z > -96.0 {
        HALL_Y * saturate((-72.0 - l.z) / 24.0)
    } else {
        // The steps up to the throne.
        let d = Vec2::new(l.x, l.z + 145.0).length();
        HALL_Y + halls::STEPS.iter().rev().find(|s| d < s.1).map_or(0.0, |s| s.0)
    }
}

/// Puts models, walls, lamps and named spots into the world while it is being built.
pub(crate) struct Placer<'a> {
    pub w: &'a mut World,
    pub lib: &'a mut Library,
}

impl Placer<'_> {
    pub fn model(&mut self, name: &'static str, m: Mesh, far: f32) -> u16 {
        self.lib.add(Model::simple(name, m, far))
    }
    /// Something the light from outside passes through.
    pub fn shell(&mut self, name: &'static str, m: Mesh, far: f32) -> u16 {
        self.lib.add(Model { shell: true, ..Model::simple(name, m, far) })
    }
    pub fn ground(&self, p: Vec2) -> Vec3 {
        self.w.terrain.at(p)
    }
    /// A model that a stretch will move about, under a name.
    pub fn moving(&mut self, name: &'static str, m: Mesh, far: f32) -> u16 {
        let m = self.model(name, m, far);
        self.w.moving.insert(name, m);
        m
    }
    pub fn put(&mut self, m: u16, p: Vec2, yaw: f32, s: f32) -> Vec3 {
        let g = self.ground(p);
        self.lib.place(m, Inst::new(g, yaw, s));
        g
    }
    pub fn lamp(&mut self, pos: Vec3, radius: f32, color: Vec3, kind: LampKind) {
        self.w.lamps.push(Lamp { pos, radius, color, kind, size: 0.12, flame: None });
    }
    /// Gives the last lamp an open fire, `h` high, at `at`.
    pub fn flame(&mut self, at: Vec3, h: f32) {
        self.w.lamps.last_mut().expect("no lamp").flame = Some((at, h));
    }
    pub fn wall(&mut self, c: Vec2, half: Vec2, yaw: f32, y0: f32, y1: f32) {
        let x = Quat::from_rotation_y(yaw) * Vec3::X;
        self.w.walls.push(Wall { c, half, x: xz(x), y0, y1 });
    }
    pub fn post(&mut self, pos: Vec3, radius: f32, height: f32) {
        self.w.posts.push(Post { pos, radius, height });
    }
    pub fn spot(&mut self, name: &'static str, p: Vec2, towards: Vec2) {
        let pos = self.ground(p);
        let d = towards - p;
        self.w.spots.insert(name, Spot { pos, yaw: dir_yaw(Vec3::new(d.x, 0.0, d.y)) });
    }
}

/// The drawings that open fires are made of.
fn flames(p: &mut Placer) {
    let first = |p: &mut Placer, c: [u32; 3]| (0..halls::DRAWINGS).map(|i| p.shell("flame", halls::flame(c, i), 160.0)).min().expect("drawings");
    p.w.movers.flames = [first(p, halls::GHOST_FIRE), first(p, halls::WOOD_FIRE)];
}

const GHOST: Vec3 = Vec3::new(0.27, 0.66, 1.0);

impl World {
    fn bare(terrain: Terrain) -> World {
        World {
            terrain,
            posts: vec![],
            walls: vec![],
            decks: vec![],
            lamps: vec![],
            smoke: vec![],
            mist: vec![],
            movers: Movers::default(),
            sails_at: Spot::default(),
            spots: HashMap::new(),
            chests: vec![],
            waystones: vec![],
            moving: HashMap::new(),
            avenue: vec![],
            rows: Rows::default(),
            drifts: vec![],
            grid: HashMap::new(),
        }
    }
    /// One of the places off the map and nothing else, on flat ground: for looking at it.
    pub fn only(z: sets::Zone, lib: &mut Library) -> World {
        let mut w = World::bare(Terrain::flat());
        let mut p = Placer { w: &mut w, lib };
        flames(&mut p);
        sets::build_one(&mut p, Some(z));
        w.index();
        w
    }
    pub fn build(terrain: Terrain, lib: &mut Library) -> World {
        let mut w = World::bare(terrain);
        let wild = Wild::models(lib);
        let mut posts = vec![];
        wild.plant(&w.terrain, lib, &mut posts);
        w.posts = posts;
        let mut p = Placer { w: &mut w, lib };
        flames(&mut p);
        marches::build(&mut p, &wild);
        crypt_rooms(&mut p);
        elsewhere(&mut p);
        sets::build(&mut p);
        w.index();
        w
    }

    fn index(&mut self) {
        self.grid.clear();
        let cell = |v: f32| (v / HASH).floor() as i32;
        for (i, p) in self.posts.iter().enumerate() {
            let r = p.radius + 0.9;
            for z in cell(p.pos.z - r)..=cell(p.pos.z + r) {
                for x in cell(p.pos.x - r)..=cell(p.pos.x + r) {
                    self.grid.entry((x, z)).or_default().push(i as u32);
                }
            }
        }
        for (i, q) in self.walls.iter().enumerate() {
            let e = q.x.abs() * q.half.x + q.x.perp().abs() * q.half.y + 0.9;
            for z in cell(q.c.y - e.y)..=cell(q.c.y + e.y) {
                for x in cell(q.c.x - e.x)..=cell(q.c.x + e.x) {
                    self.grid.entry((x, z)).or_default().push(i as u32 | WALL);
                }
            }
        }
    }

    fn near(&self, p: Vec3) -> &[u32] {
        self.grid.get(&((p.x / HASH).floor() as i32, (p.z / HASH).floor() as i32)).map_or(&[], |v| v)
    }

    /// Height of whatever is underfoot, given roughly where the feet are now.
    pub fn floor(&self, p: Vec3) -> f32 {
        if let Some(y) = sets::floor(p) {
            return self.stand(p, y);
        }
        if in_crypt(p) {
            return crypt_floor(p);
        }
        if city::away(p) {
            return city::floor(p);
        }
        self.stand(p, self.terrain.height(p.x, p.z))
    }
    /// The same on a ground at height `y`, with whatever lies on it.
    fn stand(&self, p: Vec3, mut y: f32) -> f32 {
        for d in &self.decks {
            if let Some(h) = d.height(xz(p)) {
                if h <= p.y + 0.75 && h > y {
                    y = h;
                }
            }
        }
        y
    }

    /// Moves a standing cylinder out of anything solid.
    pub fn push_out(&self, mut p: Vec3, r: f32) -> Vec3 {
        for _ in 0..2 {
            for &i in self.near(p) {
                if i & WALL != 0 {
                    let w = &self.walls[(i & !WALL) as usize];
                    if p.y + 1.2 < w.y0 || p.y > w.y1 - 0.25 {
                        continue;
                    }
                    let l = w.local(xz(p));
                    let q = l.clamp(-w.half, w.half);
                    let d = l - q;
                    let n = if d == Vec2::ZERO {
                        // Inside: leave through the nearest side.
                        let gap = w.half - l.abs();
                        if gap.x < gap.y {
                            Vec2::new(l.x.signum() * (gap.x + r), 0.0)
                        } else {
                            Vec2::new(0.0, l.y.signum() * (gap.y + r))
                        }
                    } else if d.length() < r {
                        d.normalize() * (r - d.length())
                    } else {
                        continue;
                    };
                    let m = w.x * n.x + w.x.perp() * n.y;
                    p += Vec3::new(m.x, 0.0, m.y);
                } else {
                    let c = &self.posts[i as usize];
                    if p.y > c.pos.y + c.height - 0.2 || p.y + 1.2 < c.pos.y {
                        continue;
                    }
                    let d = xz(p) - xz(c.pos);
                    let min = c.radius + r;
                    let l = d.length();
                    if l < min {
                        let n = if l > 1e-4 { d / l } else { Vec2::X } * (min - l);
                        p += Vec3::new(n.x, 0.0, n.y);
                    }
                }
            }
        }
        self.hold_back(p)
    }

    /// Where the land falls away for good, into the gorge or the sea, nobody takes the last step, unless
    /// there is a bridge.
    fn hold_back(&self, p: Vec3) -> Vec3 {
        const ROOM: f32 = 1.1;
        let q = xz(p);
        if q.abs().max_element() > WORLD * 0.5 {
            return p;
        }
        let d = self.terrain.brink(q);
        if d >= ROOM || self.decks.iter().any(|k| k.height(q).is_some_and(|h| p.y > h - 1.5)) {
            return p;
        }
        let at = |x: f32, z: f32| self.terrain.brink(q + Vec2::new(x, z));
        let back = Vec2::new(at(1.0, 0.0) - at(-1.0, 0.0), at(0.0, 1.0) - at(0.0, -1.0)).normalize_or_zero() * (ROOM - d);
        Vec3::new(p.x + back.x, p.y, p.z + back.y)
    }

    /// How much of the way from `a` to `b` a small ball travels before it hits a
    /// building, a thick pillar or the ground, 0..1.
    pub fn clear(&self, a: Vec3, b: Vec3, r: f32) -> f32 {
        // Thin poles do not count, and neither does what one leans against.
        self.way(a, b, r, |q| q.radius >= if q.height > 1.6 { 0.5 } else { 0.35 })
    }

    /// The same for the camera. Trees and pillars do not stop it, for the renderer opens whatever
    /// hides the hero, but it may not end up inside of one.
    pub fn arm(&self, a: Vec3, b: Vec3, r: f32) -> f32 {
        let k = self.way(a, b, r, |q| q.radius > 1.4);
        let long = (b - a).length() * k;
        let dir = (b - a).normalize_or(Vec3::Z);
        let within = |p: Vec3| self.near(p).iter().any(|&i| i & WALL == 0 && {
            let q = &self.posts[i as usize];
            q.radius > 0.2 && xz(p).distance(xz(q.pos)) < q.radius + 0.20 && p.y < q.pos.y + q.height + 0.2
        });
        let mut l = long;
        while l > 1.0 && within(a + dir * l) {
            l -= 0.12;
        }
        if l <= 1.0 { k } else { k * l / long.max(0.01) }
    }

    fn way(&self, a: Vec3, b: Vec3, r: f32, wide: impl Fn(&Post) -> bool) -> f32 {
        let n = ((b - a).length() / 0.22).ceil().max(1.0) as i32;
        let inside = |q: &Post, p: Vec3| xz(p).distance_squared(xz(q.pos)) < (q.radius + r) * (q.radius + r) && p.y < q.pos.y + q.height + r;
        let blocks = |q: &Post, p: Vec3| wide(q) && inside(q, p) && !inside(q, a);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let p = a.lerp(b, t);
            let ground = if let Some(y) = sets::floor(p) { y } else if in_crypt(p) { crypt_floor(p) } else if city::away(p) { city::floor(p) } else { self.terrain.height(p.x, p.z).max(SEA - 0.1) };
            let hit = p.y < ground + r
                || self.near(p).iter().any(|&i| if i & WALL != 0 { self.walls[(i & !WALL) as usize].holds(p, r) } else { blocks(&self.posts[i as usize], p) });
            if hit {
                return (i - 1) as f32 / n as f32;
            }
        }
        1.0
    }

    /// Can one see from `a` to `b`? Unlike for [`World::clear`], thin poles count as well.
    pub fn sees(&self, a: Vec3, b: Vec3) -> bool {
        let n = ((b - a).length() / 0.10).ceil().max(1.0) as i32;
        let hit = |p: Vec3| self.near(p).iter().any(|&i| i & WALL == 0 && {
            let q = &self.posts[i as usize];
            let on = |p: Vec3| xz(p).distance(xz(q.pos)) < q.radius + 0.03 && p.y < q.pos.y + q.height;
            on(p) && !on(a) && !on(b)
        });
        self.clear(a, b, 0.05) > 0.99 && !(1..n).any(|i| hit(a.lerp(b, i as f32 / n as f32)))
    }

    /// The fire of a lamp that burns with strength `k`: a drawing, turned to whoever looks at it.
    pub fn flame(&self, l: &Lamp, k: f32, eye: Vec3, time: f32) -> Option<(u16, Inst)> {
        let (p, h) = l.flame?;
        let first = self.movers.flames[(l.kind == LampKind::Fire) as usize];
        let n = halls::DRAWINGS as f32;
        let i = (time * 13.0 + p.x * 3.7 + p.z * 1.9).rem_euclid(n).min(n - 1.0) as u16;
        let k = saturate(k);
        Some((first + i, Inst::new(p, face(xz(eye - p)), h * (0.25 + 0.75 * k)).glow(0.4 + 0.6 * k)))
    }

    /// The great clock behind the throne.
    pub fn draw_clock(&self, list: &mut DrawList, clock: &Clock) {
        let c = CRYPT + ROSE;
        let [night, dawn, short, long] = self.movers.clock;
        list.props.push((if clock.day { dawn } else { night }, Inst::new(c, 0.0, 1.0).glow(clock.light)));
        let hand = |a: f32, z: f32| Inst::posed(c + Vec3::Z * z, Quat::from_rotation_z(-a * TAU), 1.0);
        list.props.push((short, hand(clock.minutes / 720.0, 0.40)));
        list.props.push((long, hand(clock.minutes / 60.0, 0.58)));
        let color = if clock.day { Vec3::new(1.5, 0.95, 0.5) } else { Vec3::new(0.42, 0.66, 1.25) };
        list.lights.push(Light { size: 3.0, ..Light::new(c + Vec3::new(0.0, -1.0, 7.0), 34.0, color * 30.0 * clock.light) });
    }

    pub fn spot(&self, name: &str) -> Spot {
        self.spots.get(name).copied().unwrap_or_else(|| panic!("no spot called {name}"))
    }
}

fn crypt_rooms(p: &mut Placer) {
    let v = Vec2::new;
    let put = |p: &mut Placer, m: u16, x: f32, y: f32, z: f32, yaw: f32| p.lib.place(m, Inst::new(crypt(x, y, z), yaw, 1.0));
    let block = |p: &mut Placer, x: f32, z: f32, half: Vec2, y: f32, h: f32| p.wall(xz(crypt(x, 0.0, z)), half, 0.0, y - 1.0, y + h);
    // Vaults, with the walls across the rooms.
    for (name, m, y, z) in [
        ("arrival vault", halls::entry_shell(), 0.0, 4.0),
        ("passage vault", halls::passage_shell(), 0.0, -20.0),
        ("guard vault", halls::guard_shell(), 0.0, -40.0),
        ("stair vault", halls::stair_shell(), 0.0, -72.0),
        ("hall vault", halls::hall_shell(), HALL_Y, -96.0),
    ] {
        let m = p.shell(name, m, 300.0);
        put(p, m, 0.0, y, z, 0.0);
    }
    block(p, 0.0, 4.4, v(8.0, 0.5), 0.0, 6.0);
    for s in [-1.0f32, 1.0] {
        block(p, s * 6.4, -20.5, v(2.4, 0.5), 0.0, 6.0);
        block(p, s * 10.4, -39.6, v(6.4, 0.5), 0.0, 7.0);
        block(p, s * 9.6, -72.05, v(6.5, 0.85), 0.0, 7.0);
        block(p, s * 14.4, -95.6, v(10.4, 0.5), HALL_Y, 9.0);
    }
    block(p, 0.0, -152.3, v(24.0, 0.7), HALL_Y, 12.0);
    // Along the sides: half a width, from z to z, height of the floor, and two kinds of panel in turn.
    let floor = p.model("crypt floor", halls::floor_tile(), 240.0);
    for (room, x, z0, z1, y, kinds) in [
        (0usize, 8i32, 4i32, -20i32, 0.0f32, [2u32, 1]),
        (1, 4, -20, -40, 0.0, [1, 0]),
        (2, 16, -40, -72, 0.0, [1, 2]),
        (3, 4, -72, -96, HALL_Y, [3, 3]),
        (4, 24, -96, -152, HALL_Y, [2, 1]),
    ] {
        let h = halls::WALLS[room];
        let first = p.shell("crypt wall", halls::crypt_wall(h, kinds[0]), 240.0);
        let second = if kinds[1] == kinds[0] { first } else { p.shell("crypt wall", halls::crypt_wall(h, kinds[1]), 240.0) };
        for s in [-1.0f32, 1.0] {
            for i in 0..(z0 - z1) / 4 {
                put(p, [first, second][(i as usize + (s > 0.0) as usize) % 2], s * x as f32, y, z0 as f32 - 2.0 - 4.0 * i as f32, -s * PI * 0.5);
            }
            block(p, s * (x as f32 + 0.4), (z0 + z1) as f32 * 0.5, v(0.5, (z0 - z1) as f32 * 0.5), y, h);
        }
        if room == 3 {
            continue;
        }
        let mut r = Rng::new((x * 7 + z0 + 40) as u64);
        for z in (z1..z0).step_by(4) {
            for x in (-x..x).step_by(4) {
                p.lib.place(floor, Inst::new(crypt(x as f32 + 2.0, y, z as f32 + 2.0), r.below(4) as f32 * PI * 0.5, 1.0).tint(r.range(0.90, 1.08)));
            }
        }
    }
    let way = p.model("way", halls::way(), 200.0);
    for i in 0..19 {
        put(p, way, 0.0, 0.0, 2.0 - 4.0 * i as f32, 0.0);
    }
    let m = p.model("crypt stairs", halls::stairs(24.0, -HALL_Y), 240.0);
    put(p, m, 0.0, 0.0, -72.0, 0.0);

    // Fires.
    let fire = p.model("brazier", halls::brazier(), 240.0);
    let burn = |p: &mut Placer, x: f32, y: f32, z: f32, kind: LampKind| {
        let q = crypt(x, y, z);
        p.lib.place(fire, Inst::new(q, x, 1.0));
        p.post(q, 0.6, 1.4);
        p.lamp(q + Vec3::Y * 2.0, 13.0, GHOST * 30.0, kind);
        p.flame(q + Vec3::Y * 1.36, 1.25);
    };
    let cup = p.model("sconce", halls::sconce(), 160.0);
    let pillar = p.model("crypt pillar", halls::pillar(4.6, 0.55), 240.0);
    let great = p.model("hall pillar", halls::pillar(7.0, 0.76), 300.0);
    let tomb = p.model("sarcophagus", halls::sarcophagus(), 180.0);
    let knight = p.model("statue", halls::statue(halls::Giant::Whole), 300.0);
    let broken = p.model("broken statue", halls::statue(halls::Giant::Legs), 300.0);
    let rub = p.model("crypt rubble", halls::rubble(7, halls::PALE), 160.0);
    let flags = [1u64, 2, 3].map(|k| p.model("banner", halls::banner(7.0, k), 300.0));
    let flag = p.model("banner", halls::banner(5.0, 5), 240.0);
    for s in [-1.0f32, 1.0] {
        burn(p, s * 6.2, 0.0, -1.0, LampKind::Ghost);
        burn(p, s * 6.2, 0.0, -17.6, LampKind::Ghost);
        burn(p, s * 13.6, 0.0, -43.0, LampKind::Ghost);
        burn(p, s * 13.6, 0.0, -69.0, LampKind::Ghost);
        burn(p, s * 3.0, 0.0, -30.0, LampKind::Ghost);
        for z in [-40.3f32, -48.0, -56.0, -64.0, -71.7] {
            put(p, pillar, s * 8.0, 0.0, z, 0.0);
            p.post(crypt(s * 8.0, 0.0, z), 0.95, 8.0);
        }
        for z in [-48.0f32, -56.0, -64.0] {
            if z != -56.0 || s > 0.0 {
                put(p, tomb, s * 12.4, 0.0, z, -s * PI * 0.5);
                block(p, s * 12.4, z, v(1.5, 0.8), 0.0, 1.1);
            }
        }
        put(p, flag, s * 6.1, 9.2, -71.95, 0.0);
        for z in [-76.0f32, -84.0, -92.0] {
            let q = crypt(s * 4.0, HALL_Y * (-72.0 - z) / 24.0 + 2.4, z);
            p.lib.place(cup, Inst::new(q, -s * PI * 0.5, 1.0));
            p.lamp(q + Vec3::new(-s * 0.7, 0.5, 0.0), 8.0, GHOST * 10.0, LampKind::Ghost);
            p.flame(q + Vec3::new(-s * 0.42, 0.0, 0.0), 0.62);
        }
        for z in [-96.2f32, -151.8].into_iter().chain(halls::ROWS.map(|z| z - 96.0)) {
            put(p, great, s * 16.0, HALL_Y, z, 0.0);
            p.post(crypt(s * 16.0, HALL_Y, z), 1.15, 12.0);
        }
        for i in 0..5 {
            let z = -96.0 + halls::ROWS[i];
            put(p, flags[(i + (s > 0.0) as usize) % 3], s * 14.62, HALL_Y + 13.0, z, -s * PI * 0.5);
            let z = z - 4.75;
            burn(p, s * 13.4, HALL_Y, z, LampKind::Hall(i as u8));
            let l = p.w.lamps.last_mut().expect("just lit");
            (l.radius, l.color) = (17.0, l.color * 1.8);
            let down = i == 3 && s > 0.0;
            put(p, if down { broken } else { knight }, s * 20.4, HALL_Y, z, -s * PI * 0.5);
            block(p, s * 20.4, z, v(1.9, 2.0), HALL_Y, 6.0);
        }
    }
    let mut r = Rng::new(17);
    for (x, z) in [(6.6f32, -8.0f32), (-6.4, -12.0), (14.2, -53.0), (-14.0, -60.0), (17.4, -137.6), (17.0, -131.8), (-22.4, -148.6)] {
        let y = crypt_floor(crypt(x, 0.0, z));
        put(p, rub, x, y, z, r.f() * TAU);
        p.post(crypt(x, y, z), 0.8, 0.5);
    }
    // Under the hole in the first vault.
    for (name, (at, r), k) in [("oculus", OCULI[0], 0), ("great oculus", OCULI[1], 1)] {
        let m = p.shell(name, halls::oculus(r), 240.0);
        p.lib.place(m, Inst::new(CRYPT + at, k as f32, 1.0));
    }
    let m = p.model("lone grave", halls::lone_grave(), 160.0);
    put(p, m, -2.1, 0.0, -9.2, 0.0);
    p.post(crypt(-2.1, 0.0, -9.2), 0.85, 0.5);
    let wheel = p.model("chandelier", halls::chandelier(13.2), 240.0);
    for z in [-46.0f32, -66.0] {
        let q = crypt(0.0, 6.5, z);
        p.lib.place(wheel, Inst::new(q, z, 1.0));
        p.lamp(q + Vec3::Y * 0.3, 16.0, GHOST * 26.0, LampKind::Ghost);
        p.w.lamps.last_mut().expect("just lit").size = 1.5;
    }

    // The throne on its steps, the runner that leads there, the door and the clock.
    let m = p.model("carpet", halls::carpet(38.6), 300.0);
    put(p, m, 0.0, HALL_Y, -97.2, 0.0);
    let m = p.model("throne steps", halls::throne_steps(), 300.0);
    put(p, m, 0.0, HALL_Y, -145.0, 0.0);
    let m = p.model("throne", halls::throne(), 300.0);
    put(p, m, 0.0, HALL_Y + THRONE_Y, -146.0, 0.0);
    block(p, 0.0, -146.75, v(1.5, 1.2), HALL_Y, 7.0);
    let m = p.model("portal", halls::portal(), 240.0);
    put(p, m, 0.0, 0.0, -72.0, 0.0);
    p.w.movers.door = p.model("crypt door", halls::crypt_door(), 240.0);
    p.w.movers.clock = [
        p.shell("clock window", halls::clock_window(false), 400.0),
        p.shell("dawn window", halls::clock_window(true), 400.0),
        p.shell("short hand", halls::clock_hand(halls::ROSE * 0.48, 0.34), 400.0),
        p.shell("long hand", halls::clock_hand(halls::ROSE * 0.80, 0.24), 400.0),
    ];
    // The way back, behind the player as they arrive.
    let m = p.model("return ring", halls::gate_ring(halls::SLATE), 240.0);
    p.lib.place(m, Inst::new(crypt(0.0, 3.0, 2.6), 0.0, 0.92));
    let mut spot = |name, at: Vec3, yaw| {
        p.w.spots.insert(name, Spot { pos: at, yaw });
    };
    // Far enough from the way back that the camera does not look through it.
    spot("crypt entry", crypt(0.0, 0.0, -7.5), 0.0);
    spot("crypt return", crypt(0.0, 0.0, 2.2), PI);
    spot("crypt door", crypt(0.0, 0.0, -72.0), 0.0);
    spot("hall entry", crypt(0.0, HALL_Y, -99.0), 0.0);
    spot("throne", crypt(0.0, HALL_Y + THRONE_Y, -145.0), PI);
    spot("hall centre", crypt(0.0, HALL_Y, -122.0), 0.0);
    p.w.chests.push(Spot { pos: crypt(-13.2, 0.0, -56.0), yaw: PI * 0.5 });
}

/// The crossing in the rain and the office behind it.
fn elsewhere(p: &mut Placer) {
    for piece in city::street().into_iter().chain(city::office()) {
        let m = if piece.shell { p.shell(piece.name, piece.mesh, 420.0) } else { p.model(piece.name, piece.mesh, 420.0) };
        for (at, yaw) in piece.at {
            p.lib.place(m, Inst::new(at, yaw, 1.0));
            for &(q, r, c) in &piece.lights {
                p.lamp(at + Quat::from_rotation_y(yaw) * q, r, c, LampKind::Always);
            }
        }
    }
    for (c, half, h) in city::solid() {
        p.wall(c, half, 0.0, -1.0, h);
    }
    let m: HashMap<&str, u16> = city::moved().into_iter().map(|(name, mesh)| (name, p.model(name, mesh, 260.0))).collect();
    p.w.movers.sets = city::Sets {
        truck: m["truck"],
        train: m["train"],
        signal: [m["signal wait"], m["signal walk"]],
        trap: [m["trapdoor"], m["open trapdoor"]],
        cloud: m["cloud"],
        umbrella: m["umbrella"],
        sheet: m["sheet"],
        pane: m["system pane"],
        parcel: [m["parcel"], m["open parcel"]],
        crate_: m["cardboard box"],
        cat: [m["cat"], m["cat head"], m["sleepy cat head"]],
        jar: m["jar"],
        returns: m["returns"],
    };
    p.w.spots.insert("street", Spot { pos: city::city(6.6, city::KERB, 40.5), yaw: 0.0 });
    p.w.spots.insert("desk", Spot { pos: city::DESK + city::TRAP, yaw: 0.0 });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{paths, place};

    fn world() -> (World, Library) {
        let mut lib = Library::default();
        (World::build(Terrain::generate(), &mut lib), lib)
    }

    #[test]
    fn roads_and_spots_are_open() {
        let (w, lib) = world();
        let tris: usize = lib.models.iter().map(|m| m.lods[0].0.solid.tris() + m.lods[0].0.leafy.tris()).sum();
        println!("{} models, {tris} triangles, {} posts, {} walls, {} lamps", lib.models.len(), w.posts.len(), w.walls.len(), w.lamps.len());
        // One bad number makes a model vanish, and with it everything drawn in the same cell.
        for m in &lib.models {
            for (part, _) in &m.lods {
                let bad = part.solid.verts.iter().chain(&part.leafy.verts).filter(|v| !v.pos.iter().chain(&v.uv).all(|x| x.is_finite())).count();
                assert_eq!(bad, 0, "{} has vertices that are not numbers", m.name);
            }
        }
        assert!(lib.statics.iter().all(|(_, i)| i.pos.iter().chain(&i.rot).all(|x| x.is_finite())), "something stands nowhere");
        // You can walk every road from end to end without getting stuck.
        for (k, road) in paths().iter().enumerate() {
            let mut y = w.terrain.at(road.pts[0]).y;
            for q in &road.pts {
                let f = w.floor(Vec3::new(q.x, y + 0.5, q.y));
                assert!(f > 1.0, "road {k} falls into the gorge at {q}: {f}");
                y = f;
                let p = Vec3::new(q.x, f, q.y);
                let moved = (w.push_out(p, 0.4) - p).length();
                assert!(moved < 0.9, "road {k} is blocked at {q} by {moved}");
            }
        }
        for (name, s) in &w.spots {
            let p = s.pos;
            let moved = (w.push_out(p, 0.35) - p).length();
            assert!(moved < 0.6 || *name == "throne", "{name} is inside something: {moved}");
        }
        // The crypt is one connected walk.
        for i in 0..140 {
            let p = crypt(0.0, 0.0, -(i as f32));
            let p = Vec3::new(p.x, w.floor(p), p.z);
            assert!((w.push_out(p, 0.4) - p).length() < 0.05, "crypt blocked at {i}");
        }
    }

    /// Whoever runs at the edge of the world from anywhere stops there, and can always go back.
    #[test]
    fn nobody_falls_off() {
        let (w, _) = world();
        let mut r = Rng::new(12);
        for (from, n) in [(place::LANDFALL, 40), (place::TOLL, 30), (Vec2::new(60.0, 300.0), 40), (Vec2::new(480.0, 180.0), 40), (place::WORLDS_END, 40), (Vec2::new(470.0, -100.0), 30), (place::PAPERWOOD, 20)] {
            for _ in 0..n {
                let d = Vec2::from_angle(r.f() * TAU) * 0.2;
                let mut p = w.terrain.at(from);
                for _ in 0..2600 {
                    let q = w.push_out(p + Vec3::new(d.x, 0.0, d.y), 0.35);
                    let y = w.floor(Vec3::new(q.x, p.y + 0.6, q.z));
                    // What rises too steeply stops him as well: see `hero::walkable`.
                    if y - p.y > 1.15 * xz(q).distance(xz(p)).max(0.05) {
                        break;
                    }
                    assert!(y > -4.0, "from {from} towards {d} one falls to {y} at {q}");
                    p = Vec3::new(q.x, y, q.z);
                }
            }
        }
    }
}
