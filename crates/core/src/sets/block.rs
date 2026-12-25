//! What a street of the city is made of: house fronts, shop windows, lamps, trees, umbrellas. The tram
//! drives through such streets, and the noodle bar stands in one.
//!
//! A front lies on the local XY plane with the pavement at height 0 and the street towards +Z.

use super::bills::{field, oval, patch, stroke, Hand};
use crate::foliage::{self, leaf};
use crate::math::*;
use crate::mesh::*;
use crate::scene::Model;
use glam::{Mat4, Quat, Vec2, Vec3};

pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub(super) fn p2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
pub(super) fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}

// ---------------------------------------------------------------- Paint

/// Paint, enamel, paper: one flat tone.
pub(super) fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.75)
}
/// Limewash, put on with a wide brush.
pub(super) fn lime(c: u32) -> Mat {
    Mat::hex(c, layer::PLASTER, 0.9).tint(1.08)
}
/// Dressed stone, and brick, which is the same with smaller courses.
pub(super) fn courses(c: u32) -> Mat {
    Mat::hex(c, layer::BRICK, 0.9).tint(1.5)
}
pub(super) fn tiles(c: u32) -> Mat {
    Mat::hex(c, layer::ROOF, 0.85).tint(1.5)
}
pub(super) fn beams(c: u32) -> Mat {
    Mat::hex(c, layer::BEAM, 0.60).tint(1.32)
}
pub(super) fn boards(c: u32) -> Mat {
    Mat::hex(c, layer::PLANK, 0.70).tint(1.42)
}
/// Wood under many coats of varnish.
pub(super) fn varnish(c: u32) -> Mat {
    Mat::hex(c, layer::BEAM, 0.36).tint(1.32)
}
/// Paving that gets wet, see `fs_wet` in water.wgsl.
pub(super) fn soaked_stone() -> Mat {
    Mat { rough: 0.13, ..paint(0xb4ada0) }
}
pub(super) fn shiny(c: u32, rough: f32) -> Mat {
    Mat::metal(c, rough)
}
/// What shines by itself, by day and by night.
pub(super) fn glow(c: u32, k: f32) -> Mat {
    Mat::glow(c, k)
}
/// What shines when the lamps of the city do.
pub(super) fn lamp(c: u32, k: f32) -> Mat {
    Mat { emissive: k, ..Mat::hex(c, layer::LAMP, 0.5) }
}
/// A colour that has been out in the weather.
fn faded(c: u32) -> Vec3 {
    let c = hex(c);
    Vec3::splat(c.dot(v(0.30, 0.59, 0.11))).lerp(c, 0.66)
}
/// Window glass: a piece of sky by day, and after dark the light of the room behind it.
pub(super) fn glass(room: Option<(u32, f32)>) -> Mat {
    let (c, k) = room.unwrap_or((0x1f3149, 0.0));
    Mat { emissive: k, ..Mat::hex(c, layer::PANE, 0.3) }
}
/// Paint that also has a little light of its own, for whatever stands in a lit shop window.
fn shown(c: u32, lit: f32) -> Mat {
    Mat { emissive: lit, ..paint(c) }
}

/// Rooms after dark: warm, white, tired, and now and then a television.
const ROOMS: [(u32, f32); 6] = [(0xffcf8a, 0.95), (0xffe2b0, 0.95), (0xffb870, 0.80), (0xffd79a, 0.75), (0xf6e8cf, 0.85), (0x9fc0f0, 0.55)];

// ---------------------------------------------------------------- Walls with holes in them

/// A hole in a wall: the middle of its foot, how wide and high it is, and how much of that is an arch.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hole {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub arch: f32,
}

impl Hole {
    pub(super) fn new(x: f32, y: f32, w: f32, h: f32) -> Hole {
        Hole { x, y, w, h, arch: 0.0 }
    }
    pub(super) fn left(&self) -> f32 {
        self.x - self.w * 0.5
    }
    pub(super) fn right(&self) -> f32 {
        self.x + self.w * 0.5
    }
    pub(super) fn top(&self) -> f32 {
        self.y + self.h
    }
    /// Its head from the left to the right.
    fn head(&self) -> Vec<Vec2> {
        if self.arch <= 0.0 {
            return vec![p2(self.left(), self.top()), p2(self.right(), self.top())];
        }
        let n = 8;
        (0..=n).map(|i| PI * (1.0 - i as f32 / n as f32)).map(|a| p2(self.x + a.cos() * self.w * 0.5, self.top() - self.arch * (1.0 - a.sin()))).collect()
    }
    /// All of it, the way one walks round it.
    pub(super) fn outline(&self) -> Vec<Vec2> {
        let mut o = vec![p2(self.left(), self.y), p2(self.right(), self.y)];
        o.extend(self.head().into_iter().rev());
        o
    }
}

/// A flat piece of wall, laid out so that the courses run on from one piece to the next. `k`: how much
/// finer they are than dressed stone.
fn sheet(b: &mut Builder, x: (f32, f32), y: (f32, f32), z: f32, k: f32) {
    let c = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)].map(|q| b.vert(v(q.0, q.1, z), Vec3::Z, p2(q.0, q.1) * k));
    b.quad_idx(c[0], c[1], c[2], c[3]);
}

/// Any four corners, with courses of the same size as in `sheet`.
fn side(b: &mut Builder, q: [Vec3; 4], k: f32) {
    let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
    let u = (q[1] - q[0]).normalize_or(Vec3::X);
    // On a wall they are counted from the pavement, on a roof from the gutter.
    let up = |p: Vec3| if n.y.abs() < 0.3 { p.y } else { (p - q[0]).dot(n.cross(u)) };
    let c = q.map(|p| b.vert(p, n, p2((p - q[0]).dot(u), up(p)) * k));
    b.quad_idx(c[0], c[1], c[2], c[3]);
}

/// A wall at `z` with holes in it.
pub(super) fn pierced(b: &mut Builder, x: (f32, f32), y: (f32, f32), z: f32, holes: &[Hole], k: f32) {
    let mut ys = vec![y.0, y.1];
    ys.extend(holes.iter().flat_map(|h| [h.y, h.top()]).filter(|q| *q > y.0 && *q < y.1));
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, c| (*a - *c).abs() < 1e-3);
    for band in ys.windows(2) {
        let mid = (band[0] + band[1]) * 0.5;
        let mut cuts: Vec<(f32, f32)> = holes.iter().filter(|h| h.y < mid && h.top() > mid).map(|h| (h.left(), h.right())).collect();
        cuts.sort_by(|a, c| a.0.total_cmp(&c.0));
        let mut at = x.0;
        for (l, r) in cuts {
            if l > at + 1e-3 {
                sheet(b, (at, l), (band[0], band[1]), z, k);
            }
            at = at.max(r);
        }
        if at < x.1 - 1e-3 {
            sheet(b, (at, x.1), (band[0], band[1]), z, k);
        }
    }
    // What is left over an arch.
    for h in holes.iter().filter(|h| h.arch > 0.0) {
        let head = h.head();
        let half = head.len() / 2;
        for i in 0..head.len() - 1 {
            let corner = if i < half { p2(h.left(), h.top()) } else { p2(h.right(), h.top()) };
            let c = [corner, head[i], head[i + 1]].map(|q| b.vert(q.extend(z), Vec3::Z, q * k));
            b.tri(c[0], c[1], c[2]);
        }
    }
}

/// The inner sides of a hole in a wall that is `deep`.
pub(super) fn reveal(b: &mut Builder, h: &Hole, z: f32, deep: f32) {
    let ao = std::mem::replace(&mut b.ao, 0.72);
    let (l, r, y0) = (h.left(), h.right(), h.y);
    let y1 = h.top() - h.arch;
    b.quad(v(l, y0, z), v(l, y0, z - deep), v(l, y1, z - deep), v(l, y1, z));
    b.quad(v(r, y0, z - deep), v(r, y0, z), v(r, y1, z), v(r, y1, z - deep));
    b.quad(v(l, y0, z), v(r, y0, z), v(r, y0, z - deep), v(l, y0, z - deep));
    for q in h.head().windows(2) {
        b.quad(q[0].extend(z - deep), q[1].extend(z - deep), q[1].extend(z), q[0].extend(z));
    }
    b.ao = ao;
}

// ---------------------------------------------------------------- Houses

/// How high the ground floor of every house is.
pub(super) const FOOT: f32 = 3.5;
/// How far down its walls go below the pavement, because no street is level.
const ROOT: f32 = -1.3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Skin {
    Lime,
    Brick,
    Stone,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Top {
    /// A steep front of slate with windows in it.
    Mansard,
    /// Tiles that come down to the street.
    Eaves,
    /// The gable stands to the street, in steps.
    Steps,
    /// A parapet, and nobody knows what is behind it.
    Flat,
}

/// How a window is divided.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Sash {
    Cross,
    Two,
    Grid,
}

/// What a shop sells.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Goods {
    Bread,
    Umbrellas,
    Clocks,
    Books,
    Tea,
    Flowers,
    Hats,
    Tables,
    Washing,
    Stamps,
    Fruit,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Shop {
    pub name: &'static str,
    pub goods: Goods,
    pub paint: u32,
    pub ink: u32,
    pub awning: Option<(u32, u32)>,
    /// The door is on the right, seen from the street.
    pub right: bool,
    /// How much of its own light the window has. With none it wants a lamp.
    pub lit: f32,
    /// What hangs on the door.
    pub card: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Ground {
    Shop(Shop),
    /// A front door of some colour with a number on it, and two windows.
    Door(u32, &'static str),
    /// A shutter that has come down, and somebody's back door.
    Shut(u32),
}

/// How a house is built.
#[derive(Clone, Copy, Debug)]
pub(super) struct House {
    /// Along the street, back from it, and from floor to floor.
    pub wide: f32,
    pub deep: f32,
    pub storey: f32,
    /// How many floors lie over the first, and how many windows each of them has.
    pub floors: usize,
    pub bays: usize,
    pub skin: Skin,
    pub color: u32,
    pub trim: u32,
    pub shutters: Option<u32>,
    pub balconies: bool,
    pub top: Top,
    pub tile: u32,
    pub sash: Sash,
    pub ground: Ground,
    /// Share of the windows behind which somebody is up after dark.
    pub home: f32,
    /// On which side it stands at a corner and has windows there as well: -1 left, 1 right, 0 neither.
    pub flank: i32,
    pub seed: u64,
}

impl Default for House {
    fn default() -> Self {
        House {
            wide: 9.0,
            deep: 9.0,
            storey: 3.1,
            floors: 3,
            bays: 4,
            skin: Skin::Lime,
            color: 0xe8d9b8,
            trim: 0xf3ead6,
            shutters: None,
            balconies: false,
            top: Top::Mansard,
            tile: 0x5b6878,
            sash: Sash::Cross,
            ground: Ground::Door(0x2f5a4e, "7"),
            home: 0.35,
            flank: 0,
            seed: 1,
        }
    }
}

/// A house, and apart from it whatever goes out when the power does.
#[derive(Default)]
pub(super) struct Built {
    pub body: Mesh,
    /// Lit rooms and lamps, a finger's breadth before the dark ones.
    pub lights: Mesh,
}

impl Built {
    /// All in one, for places where there is always power.
    pub(super) fn whole(mut self) -> Mesh {
        self.body.append(&self.lights, Mat4::IDENTITY);
        self.body
    }
}

/// Two builders that stand in the same place: what is there, and what is there if there is power.
struct Pair {
    b: Builder,
    g: Builder,
}

pub(super) fn house(h: &House) -> Built {
    let mut r = Rng::new(h.seed);
    let mut p = Pair { b: Builder::new(), g: Builder::new() };
    let w = h.wide * 0.5;
    let top = FOOT + h.floors as f32 * h.storey;
    // Bricks are a good deal smaller than blocks.
    let (wall, k) = match h.skin {
        Skin::Lime => (lime(h.color), 1.0),
        // As they come out of the kiln they would shout. A hundred years of rain have seen to that.
        Skin::Brick => (Mat { color: faded(h.color), ..courses(h.color) }, 3.4),
        Skin::Stone => (courses(h.color), 1.0),
    };
    // Sides, back, and the ground floor.
    let rear = if h.skin == Skin::Lime { courses(0x9c8274) } else { wall };
    p.b.with(rear);
    if h.flank >= 0 {
        side(&mut p.b, [v(-w, ROOT, -h.deep), v(-w, ROOT, 0.0), v(-w, top, 0.0), v(-w, top, -h.deep)], 3.4);
    }
    if h.flank <= 0 {
        side(&mut p.b, [v(w, ROOT, 0.0), v(w, ROOT, -h.deep), v(w, top, -h.deep), v(w, top, 0.0)], 3.4);
    }
    side(&mut p.b, [v(w, ROOT, -h.deep), v(-w, ROOT, -h.deep), v(-w, top, -h.deep), v(w, top, -h.deep)], 3.4);
    match h.ground {
        Ground::Shop(s) => shopfront(&mut p, w, &s, &mut r),
        Ground::Door(c, n) => parlour(&mut p, h, wall, k, (c, n), &mut r),
        Ground::Shut(c) => shuttered(&mut p.b, h, wall, k, c),
    }
    storeys(&mut p, h, w, h.bays, h.balconies, (wall, k), &mut r);
    if h.flank != 0 {
        // Its second face, plain as a profile.
        let e = h.flank as f32;
        let half = h.deep * 0.5;
        let m = Mat4::from_rotation_translation(turn(e * PI * 0.5), v(e * (w + 0.015), 0.0, -half));
        p.b.push(m);
        p.g.push(m);
        let holes = [Hole::new(-half * 0.5, 0.95, 1.12, 1.75), Hole::new(half * 0.5, 0.95, 1.12, 1.75)];
        p.b.with(wall);
        pierced(&mut p.b, (-half, half), (ROOT, FOOT), 0.0, &holes, k);
        for q in &holes {
            p.b.with(wall.tint(0.92));
            reveal(&mut p.b, q, 0.0, 0.20);
            let room = r.chance(h.home).then(|| *r.pick(&ROOMS));
            glaze(&mut p, q, -0.19, h.sash, h.trim, room, &mut r);
            dress(&mut p.b, q, &House { shutters: None, ..*h }, false);
        }
        storeys(&mut p, h, half, (h.deep / 2.7).round() as usize, false, (wall, k), &mut r);
        p.b.with(paint(h.trim));
        p.b.cube(v(0.0, top + 0.10, 0.10), v(half + 0.04, 0.10, 0.18), 0.0);
        p.b.cube(v(0.0, top + 0.25, 0.16), v(half + 0.06, 0.06, 0.27), 0.0);
        p.b.pop();
        p.g.pop();
    }
    // Rain has to go somewhere.
    p.b.with(paint(0x6d7d80));
    p.b.cylinder(v(-w + 0.40, 0.1, 0.10), v(-w + 0.40, top + 0.1, 0.10), 0.052, 0.052, 6, false);
    p.b.with(paint(h.trim));
    p.b.cube(v(0.0, top + 0.10, 0.10), v(w + 0.04, 0.10, 0.18), 0.0);
    p.b.cube(v(0.0, top + 0.25, 0.16), v(w + 0.06, 0.06, 0.27), 0.0);
    roof(&mut p, h, wall, k, w, top, &mut r);
    Built { body: p.b.finish(), lights: p.g.finish() }
}

/// The floors over the first, each a little plainer than the one below. The wall is `w` to both sides.
fn storeys(p: &mut Pair, h: &House, w: f32, bays: usize, balconies: bool, (wall, k): (Mat, f32), r: &mut Rng) {
    let step = w * 2.0 / bays as f32;
    let ww = (step * 0.50).min(1.12);
    for i in 0..h.floors {
        let y0 = FOOT + i as f32 * h.storey;
        let low = balconies && i == 0;
        let hh = h.storey * if low { 0.80 } else if i + 1 == h.floors && h.floors > 2 { 0.50 } else { 0.60 };
        let foot = y0 + h.storey * if low { 0.03 } else { 0.24 };
        let holes: Vec<Hole> = (0..bays).map(|j| Hole { arch: if h.skin == Skin::Brick { 0.13 } else { 0.0 }, ..Hole::new((j as f32 + 0.5) * step - w, foot, ww, hh) }).collect();
        p.b.with(wall);
        pierced(&mut p.b, (-w, w), (y0, y0 + h.storey), 0.0, &holes, k);
        for q in &holes {
            p.b.with(wall.tint(0.92));
            reveal(&mut p.b, q, 0.0, 0.16);
            let room = r.chance(h.home).then(|| *r.pick(&ROOMS));
            glaze(p, q, -0.15, h.sash, h.trim, room, r);
            dress(&mut p.b, q, h, low);
        }
        // A string course, so that nobody loses count.
        p.b.with(paint(h.trim).tint(0.90)).cube(v(0.0, y0 - 0.02, 0.03), v(w, 0.075, 0.075), 0.0);
        if low {
            for q in holes.iter().step_by(if bays > 3 { 2 } else { 1 }) {
                balcony(&mut p.b, v(q.x, foot - 0.02, 0.0), ww + 0.5, 0x3d4c55);
            }
        }
    }
    if h.skin != Skin::Brick {
        let top = FOOT + h.floors as f32 * h.storey;
        p.b.with(paint(h.trim).tint(0.96));
        for s in [-1.0f32, 1.0] {
            p.b.cube(v(s * (w - 0.17), (FOOT + top) * 0.5, 0.02), v(0.17, (top - FOOT) * 0.5, 0.05), 0.0);
        }
    }
}

/// Glass, bars, and whatever hangs behind them.
fn glaze(p: &mut Pair, q: &Hole, z: f32, sash: Sash, frame: u32, room: Option<(u32, f32)>, r: &mut Rng) {
    let shape = q.outline();
    let b = &mut p.b;
    b.with(glass(None));
    patch(b, &shape, z);
    if let Some((c, k)) = room {
        p.g.with(glass(room));
        patch(&mut p.g, &shape, z + 0.010);
        // Seen against the light: curtains, a blind, a plant.
        p.g.with(lamp(c, k * 0.55));
        match r.below(5) {
            0 | 1 => {
                field(&mut p.g, (q.left(), q.left() + q.w * r.range(0.16, 0.30)), (q.y, q.top() - q.arch), z + 0.018);
                field(&mut p.g, (q.right() - q.w * r.range(0.16, 0.30), q.right()), (q.y, q.top() - q.arch), z + 0.018);
            }
            2 => field(&mut p.g, (q.left(), q.right()), (q.y + q.h * r.range(0.35, 0.70), q.top() - q.arch), z + 0.018),
            3 => {
                b.with(paint(0x3c5a46));
                let x = q.x + q.w * r.range(-0.22, 0.22);
                for (dx, y, s) in [(-0.10f32, 0.20f32, 0.11f32), (0.09, 0.26, 0.12), (0.0, 0.38, 0.10)] {
                    oval(b, p2(x + dx, q.y + y), Vec2::splat(s), z + 0.022);
                }
                b.with(paint(0x9c5a42));
                field(b, (x - 0.08, x + 0.08), (q.y, q.y + 0.14), z + 0.024);
            }
            _ => {}
        }
    } else if r.chance(0.55) {
        // Curtains of somebody who is out.
        b.with(paint([0xd9d2c0, 0xc9d0cc, 0xcfc0ae][r.below(3)]));
        let c = q.w * r.range(0.14, 0.24);
        field(b, (q.left(), q.left() + c), (q.y, q.top() - q.arch), z + 0.006);
        field(b, (q.right() - c, q.right()), (q.y, q.top() - q.arch), z + 0.006);
    }
    // The frame, and what divides it.
    let b = &mut p.b;
    b.with(paint(frame));
    let (t, f) = (0.055, z + 0.030);
    let (l, e, y0, y1) = (q.left(), q.right(), q.y, q.top());
    field(b, (l, l + t), (y0, y1 - q.arch), f);
    field(b, (e - t, e), (y0, y1 - q.arch), f);
    field(b, (l, e), (y0, y0 + t * 1.3), f);
    let mid = p2(q.x, y0 + q.h * 0.4);
    for s in q.head().windows(2) {
        let i = |a: Vec2| a + (mid - a).normalize() * t * 1.25;
        patch(b, &[i(s[0]), i(s[1]), s[1], s[0]], f);
    }
    let up = |b: &mut Builder, x: f32, t: f32, y1: f32| field(b, (x - t, x + t), (y0, y1), f + 0.004);
    let across = |b: &mut Builder, y: f32, t: f32| field(b, (l, e), (y - t, y + t), f + 0.004);
    match sash {
        Sash::Cross => {
            up(b, q.x, 0.032, y1 - q.arch * 0.02);
            across(b, y0 + q.h * 0.68, 0.030);
        }
        Sash::Two => across(b, y0 + q.h * 0.50, 0.040),
        Sash::Grid => {
            up(b, q.x, 0.020, y1 - q.arch * 0.02);
            for i in 1..4 {
                across(b, y0 + q.h * i as f32 / 4.0, if i == 2 { 0.034 } else { 0.016 });
            }
        }
    }
}

/// What a mason puts round a window, and a joiner on both sides of it.
fn dress(b: &mut Builder, q: &Hole, h: &House, low: bool) {
    let half = q.w * 0.5;
    b.with(paint(h.trim).tint(0.96));
    if !low {
        b.cube(v(q.x, q.y - 0.045, 0.05), v(half + 0.09, 0.045, 0.10), 0.0);
    }
    match h.skin {
        Skin::Lime => {
            for s in [-1.0f32, 1.0] {
                b.cube(v(q.x + s * (half + 0.06), q.y + q.h * 0.5, 0.012), v(0.06, q.h * 0.5, 0.030), 0.0);
            }
            b.cube(v(q.x, q.top() + 0.09, 0.02), v(half + 0.12, 0.09, 0.040), 0.0);
            b.cube(v(q.x, q.top() + 0.205, 0.07), v(half + 0.18, 0.030, 0.090), 0.0);
        }
        Skin::Brick => {
            let (y, d) = (q.top() - q.arch, 0.20);
            let head = q.head();
            for s in head.windows(2) {
                let o = |a: Vec2| p2(q.x + (a.x - q.x) * 1.16, y + (a.y - y) + d);
                patch(b, &[s[0], s[1], o(s[1]), o(s[0])], 0.014);
            }
            b.cube(v(q.x, q.top() + 0.09, 0.02), v(0.075, 0.14, 0.045), 0.0);
        }
        Skin::Stone => b.cube(v(q.x, q.top() + 0.13, 0.015), v(half + 0.16, 0.11, 0.035), 0.0),
    }
    if let Some(c) = h.shutters {
        for s in [-1.0f32, 1.0] {
            let x = q.x + s * (half + 0.13 + half * 0.50);
            b.with(paint(c)).cube(v(x, q.y + q.h * 0.5, 0.045), v(half * 0.50, q.h * 0.5, 0.022), 0.0);
            b.with(paint(c).tint(0.74));
            for t in [0.27f32, 0.73] {
                field(b, (x - half * 0.36, x + half * 0.36), (q.y + q.h * (t - 0.19), q.y + q.h * (t + 0.19)), 0.0685);
            }
        }
    }
}

/// A little iron balcony with its floor at `at`.
pub(super) fn balcony(b: &mut Builder, at: Vec3, w: f32, c: u32) {
    let (x, d) = (w * 0.5, 0.52);
    b.with(paint(0xcfc8b8)).cube(at + v(0.0, -0.06, d * 0.5), v(x + 0.04, 0.05, d * 0.5 + 0.03), 0.0);
    b.with(paint(c));
    b.cube(at + v(0.0, 0.90, d), v(x, 0.022, 0.022), 0.0);
    b.cube(at + v(0.0, 0.08, d), v(x, 0.014, 0.014), 0.0);
    for s in [-1.0f32, 1.0] {
        b.cube(at + v(s * x, 0.90, d * 0.5), v(0.022, 0.022, d * 0.5), 0.0);
        b.cube(at + v(s * x, 0.45, d * 0.5), v(0.012, 0.45, 0.012), 0.0);
    }
    let n = (w / 0.17).round() as i32;
    for i in 0..=n {
        b.cube(at + v(lerp(-x, x, i as f32 / n as f32), 0.45, d), v(0.010, 0.45, 0.010), 0.0);
    }
}

fn chimney(b: &mut Builder, x: f32, z: f32, y: f32, h: f32, pots: usize) {
    b.with(courses(0xa36a52)).cube(v(x, y + h * 0.5, z), v(0.32, h * 0.5, 0.26 + 0.14 * pots as f32), 0.0);
    b.with(paint(0xcabba2)).cube(v(x, y + h + 0.05, z), v(0.38, 0.06, 0.32 + 0.14 * pots as f32), 0.0);
    b.with(paint(0xb8694a));
    for i in 0..pots {
        let q = z + (i as f32 - (pots - 1) as f32 * 0.5) * 0.30;
        b.cylinder(v(x, y + h + 0.10, q), v(x, y + h + 0.52, q), 0.105, 0.085, 7, true);
    }
}

fn roof(p: &mut Pair, h: &House, wall: Mat, k: f32, w: f32, top: f32, r: &mut Rng) {
    let step = h.wide / h.bays as f32;
    match h.top {
        Top::Mansard => {
            let (y0, y1, z0, z1) = (top + 0.31, top + 2.7, 0.06, -0.95);
            p.b.with(tiles(h.tile));
            side(&mut p.b, [v(-w, y0, z0), v(w, y0, z0), v(w, y1, z1), v(-w, y1, z1)], 1.0);
            p.b.with(paint(h.tile).tint(0.9));
            p.b.quad(v(-w, y1, z1), v(w, y1, z1), v(w, y1, -h.deep), v(-w, y1, -h.deep));
            p.b.cube(v(0.0, y1 + 0.02, z1), v(w, 0.09, 0.10), 0.0);
            // Fire walls, with whatever smokes on them.
            for s in [-1.0f32, 1.0] {
                p.b.with(courses(0xa36a52)).cube(v(s * (w - 0.11), (y0 + y1) * 0.5 + 0.12, -h.deep * 0.5 + 0.03), v(0.11, (y1 - y0) * 0.5 + 0.22, h.deep * 0.5), 0.0);
                if r.chance(0.8) {
                    let z = -h.deep * r.range(0.25, 0.55);
                    chimney(&mut p.b, s * (w - 0.33), z, y1, 0.9, 1 + r.below(3));
                }
            }
            for j in (0..h.bays).step_by(if h.bays > 3 { 2 } else { 1 }) {
                let x = (j as f32 + if h.bays > 3 && h.bays.is_multiple_of(2) { 1.0 } else { 0.5 }) * step - w;
                dormer(p, h, v(x, y0 + 0.28, -0.02), r);
            }
        }
        Top::Eaves => {
            let rise = h.deep * 0.33;
            let (y0, ridge) = (top + 0.18, top + 0.30 + rise);
            let mid = -h.deep * 0.5;
            p.b.with(tiles(h.tile));
            side(&mut p.b, [v(-w - 0.1, y0, 0.52), v(w + 0.1, y0, 0.52), v(w + 0.1, ridge, mid), v(-w - 0.1, ridge, mid)], 1.0);
            side(&mut p.b, [v(w + 0.1, y0, -h.deep - 0.4), v(-w - 0.1, y0, -h.deep - 0.4), v(-w - 0.1, ridge, mid), v(w + 0.1, ridge, mid)], 1.0);
            p.b.with(wall);
            for s in [-1.0f32, 1.0] {
                let q = [v(s * w, top, 0.0), v(s * w, top, -h.deep), v(s * w, ridge - 0.1, mid)];
                if s > 0.0 { p.b.tri3(q[0], q[1], q[2]) } else { p.b.tri3(q[1], q[0], q[2]) }
            }
            p.b.with(paint(h.tile).tint(1.08)).cube(v(0.0, ridge + 0.02, mid), v(w + 0.1, 0.09, 0.12), 0.0);
            p.b.with(paint(0x6d7d80)).tube(&[v(-w, y0 - 0.02, 0.56), v(w, y0 - 0.02, 0.56)], &[0.075; 2], 6, 1.0, Vec3::Y, true);
            for _ in 0..1 + r.below(2) {
                let z = mid * r.range(0.5, 1.4);
                let x = w * r.s() * 0.75;
                chimney(&mut p.b, x, z, ridge - rise * 0.55, rise * 0.55 + 0.7, 1 + r.below(2));
            }
            if h.bays > 1 {
                for j in 0..h.bays / 2 {
                    let x = (j as f32 * 2.0 + 1.0) * step - w;
                    dormer(p, h, v(x, y0 + 0.62, -0.62), r);
                }
            }
        }
        Top::Steps => {
            let n = 4;
            let up = (w * 0.30).max(0.72);
            let half = |i: usize| w * (1.0 - i as f32 / n as f32 * 0.80);
            let lit = r.chance(h.home * 1.5).then(|| *r.pick(&ROOMS));
            let hole = Hole { arch: 0.35, ..Hole::new(0.0, top + 0.55, 0.80, 1.25) };
            let holes = [hole];
            for i in 0..n {
                let (y0, y1) = (top + 0.31 + i as f32 * up, top + 0.31 + (i + 1) as f32 * up);
                p.b.with(wall);
                let inside: &[Hole] = if hole.y < y1 && hole.top() > y0 { &holes } else { &[] };
                stepped(&mut p.b, half(i), (y0, y1), inside, k);
                p.b.with(paint(h.trim));
                p.b.cube(v(0.0, y1 + 0.05, -0.12), v(half(i) + 0.06, 0.05, 0.20), 0.0);
                p.b.with(wall);
                for s in [-1.0f32, 1.0] {
                    let q = [v(s * half(i), y0, 0.0), v(s * half(i), y0, -0.28), v(s * half(i), y1, -0.28), v(s * half(i), y1, 0.0)];
                    p.b.quad_to(q, s);
                }
            }
            p.b.with(wall.tint(0.92));
            reveal(&mut p.b, &hole, 0.0, 0.16);
            glaze(p, &hole, -0.15, Sash::Cross, h.trim, lit, r);
            let ridge = top + 0.31 + (n as f32 - 0.6) * up;
            p.b.with(tiles(h.tile));
            side(&mut p.b, [v(w + 0.05, top + 0.2, -0.2), v(w + 0.05, top + 0.2, -h.deep), v(0.0, ridge, -h.deep), v(0.0, ridge, -0.2)], 1.0);
            side(&mut p.b, [v(-w - 0.05, top + 0.2, -h.deep), v(-w - 0.05, top + 0.2, -0.2), v(0.0, ridge, -0.2), v(0.0, ridge, -h.deep)], 1.0);
            chimney(&mut p.b, w * 0.45, -h.deep * 0.6, ridge - up * 1.6, up * 1.6 + 0.6, 2);
        }
        Top::Flat => {
            p.b.with(wall);
            sheet(&mut p.b, (-w, w), (top + 0.31, top + 0.95), 0.0, k);
            p.b.cube(v(0.0, top + 0.62, -0.12), v(w, 0.33, 0.11), 0.0);
            p.b.cube(v(0.0, top + 0.48, -h.deep + 0.10), v(w, 0.48, 0.10), 0.0);
            for s in [-1.0f32, 1.0] {
                p.b.cube(v(s * (w - 0.10), top + 0.48, -h.deep * 0.5), v(0.10, 0.48, h.deep * 0.5), 0.0);
            }
            p.b.with(paint(h.trim)).cube(v(0.0, top + 1.0, -0.12), v(w + 0.05, 0.06, 0.20), 0.0);
            p.b.with(paint(0x76807f)).quad(v(-w, top + 0.5, 0.0), v(w, top + 0.5, 0.0), v(w, top + 0.5, -h.deep), v(-w, top + 0.5, -h.deep));
            // A hut over the stairs, and an aerial.
            let x = w * r.s() * 0.5;
            p.b.with(wall.tint(0.9)).cube(v(x, top + 1.5, -h.deep * 0.6), v(1.2, 1.0, 1.1), 0.0);
            p.b.with(paint(0x5d6a70));
            p.b.cylinder(v(-x, top + 0.5, -2.0), v(-x, top + 3.6, -2.0), 0.03, 0.02, 5, false);
            for (y, l) in [(3.4f32, 0.6f32), (3.1, 0.45), (2.8, 0.35)] {
                p.b.cube(v(-x, top + y, -2.0), v(l, 0.012, 0.012), 0.0);
            }
            chimney(&mut p.b, w - 0.6, -h.deep * 0.4, top + 0.4, 1.4, 3);
        }
    }
}

/// One step of a gable: a wall with a hole that may begin in it and end in the next.
fn stepped(b: &mut Builder, half: f32, y: (f32, f32), holes: &[Hole], k: f32) {
    let mut cut: Vec<Hole> = vec![];
    for h in holes {
        let (lo, hi) = (h.y.max(y.0), h.top().min(y.1));
        cut.push(Hole { y: lo, h: hi - lo, arch: if h.top() <= y.1 { h.arch } else { 0.0 }, ..*h });
    }
    pierced(b, (-half, half), y, 0.0, &cut, k);
}

/// A window that stands in a roof.
fn dormer(p: &mut Pair, h: &House, at: Vec3, r: &mut Rng) {
    let (w, t) = (0.86, 1.35);
    p.b.push(Mat4::from_translation(at));
    p.g.push(Mat4::from_translation(at));
    p.b.with(paint(h.trim)).cube(v(0.0, t * 0.5 + 0.05, -0.55), v(w * 0.5 + 0.13, t * 0.5 + 0.12, 0.55), 0.0);
    let q = Hole { arch: 0.22, ..Hole::new(0.0, 0.10, w, t) };
    let room = r.chance(h.home).then(|| *r.pick(&ROOMS));
    glaze(p, &q, 0.015, Sash::Cross, h.trim, room, r);
    p.b.with(tiles(h.tile).tint(0.92));
    let peak = v(0.0, t + 0.62, 0.10);
    let (e, y) = (w * 0.5 + 0.26, t + 0.13);
    p.b.quad(v(0.0, peak.y, -1.0), v(-e, y, -1.0), v(-e, y, 0.12), peak);
    p.b.quad(v(e, y, -1.0), v(0.0, peak.y, -1.0), peak, v(e, y, 0.12));
    p.b.with(paint(h.trim).tint(0.94));
    p.b.tri3(v(-e + 0.05, y, 0.04), v(e - 0.05, y, 0.04), peak - v(0.0, 0.05, 0.06));
    p.b.pop();
    p.g.pop();
}

impl Builder {
    /// Four corners on a plane across the street, facing right for `s` > 0 and left for less.
    fn quad_to(&mut self, q: [Vec3; 4], s: f32) {
        if s > 0.0 { self.quad(q[0], q[1], q[2], q[3]) } else { self.quad(q[1], q[0], q[3], q[2]) }
    }
}

// ---------------------------------------------------------------- Ground floors

/// Somebody lives on the ground floor.
fn parlour(p: &mut Pair, h: &House, wall: Mat, k: f32, door: (u32, &str), r: &mut Rng) {
    let w = h.wide * 0.5;
    let at = if h.seed.is_multiple_of(2) { -w * 0.55 } else { w * 0.55 };
    let mut holes = vec![Hole { arch: 0.28, ..Hole::new(at, 0.0, 1.16, 2.72) }];
    let n = ((h.wide - 2.6) / 2.1).floor().max(1.0) as i32;
    for i in 0..n {
        let x = -at.signum() * (w - 1.15 - 2.05 * i as f32);
        holes.push(Hole { arch: if h.skin == Skin::Brick { 0.13 } else { 0.0 }, ..Hole::new(x, 0.85, 1.12, 1.75) });
    }
    p.b.with(wall);
    pierced(&mut p.b, (-w, w), (0.0, FOOT), 0.0, &holes, k);
    p.b.with(courses(0xb9b0a0));
    sheet(&mut p.b, (-w, w), (ROOT, 0.0), 0.05, 1.0);
    for q in &holes {
        p.b.with(wall.tint(0.92));
        reveal(&mut p.b, q, 0.0, 0.20);
        if q.y > 0.1 {
            let room = r.chance(h.home).then(|| *r.pick(&ROOMS));
            glaze(p, q, -0.19, h.sash, h.trim, room, r);
            dress(&mut p.b, q, &House { shutters: None, ..*h }, false);
        }
    }
    p.b.push(Mat4::from_translation(v(at, 0.0, -0.20)));
    front_door(&mut p.b, door.0, door.1, h.trim);
    p.b.pop();
    p.g.push(Mat4::from_translation(v(at, 0.0, -0.20)));
    fanlight(&mut p.g);
    p.g.pop();
}

/// A front door 1.16 m wide and 2.72 m high with a fanlight, two steps, a knocker and a number.
/// Its threshold is at the origin.
pub(super) fn front_door(b: &mut Builder, c: u32, number: &str, trim: u32) {
    b.with(paint(c)).cube(v(0.0, 1.06, 0.0), v(0.50, 1.06, 0.030), 0.006);
    b.with(paint(c).tint(0.72));
    for (x, y, w, h) in [(-0.235f32, 0.40f32, 0.165f32, 0.26f32), (0.235, 0.40, 0.165, 0.26), (-0.235, 1.42, 0.165, 0.48), (0.235, 1.42, 0.165, 0.48)] {
        field(b, (x - w, x + w), (y - h, y + h), 0.0305);
        let m = b.mat;
        b.with(paint(c).tint(1.10));
        field(b, (x - w + 0.03, x + w - 0.03), (y - h + 0.03, y + h - 0.03), 0.0315);
        b.with(m);
    }
    b.with(paint(trim));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.54, 1.10, 0.02), v(0.040, 1.10, 0.05), 0.0);
    }
    b.cube(v(0.0, 2.15, 0.03), v(0.58, 0.035, 0.065), 0.0);
    b.with(glass(None));
    let h = Hole { arch: 0.28, ..Hole::new(0.0, 2.18, 1.16, 0.54) };
    patch(b, &h.outline(), -0.01);
    b.with(paint(trim));
    for a in [0.72f32, PI * 0.5, PI - 0.72] {
        stroke(b, &[p2(0.0, 2.20), p2(a.cos() * 0.52, 2.20 + a.sin() * 0.44)], 0.013, 0.004);
    }
    // Brass: the number, a slot for letters, a knob, and a ring to knock with.
    let gold = shiny(0xd9a94e, 0.34);
    b.with(gold);
    Hand::sign(0.115).write(b, number, p2(0.0, 1.985), 0.034);
    b.cube(v(0.0, 0.93, 0.034), v(0.115, 0.024, 0.006), 0.0);
    b.at(v(0.40, 1.02, 0.03), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.012, 0.0), (0.014, 0.030), (0.034, 0.038), (0.036, 0.060), (0.0, 0.074)], 9, false);
    b.pop();
    let ring: Vec<Vec3> = (0..=12).map(|i| i as f32 / 12.0 * TAU).map(|a| v(a.sin() * 0.062, 1.47 + a.cos() * 0.062, 0.052)).collect();
    b.tube(&ring, &[0.0105; 13], 6, 1.0, Vec3::Z, false);
    b.cube(v(0.0, 1.535, 0.045), v(0.026, 0.030, 0.020), 0.008);
    b.with(courses(0xc2b9a8));
    b.cube(v(0.0, -0.62, 0.30), v(0.72, 0.60, 0.34), 0.02);
    b.with(paint(0x8a6a4a)).cube(v(0.0, -0.012, 0.32), v(0.36, 0.010, 0.17), 0.0);
}

/// Light in the hall.
fn fanlight(g: &mut Builder) {
    g.with(glass(Some((0xffcf8a, 0.8))));
    let h = Hole { arch: 0.27, ..Hole::new(0.0, 2.19, 1.12, 0.52) };
    patch(g, &h.outline(), -0.004);
}

/// Everybody has gone home.
fn shuttered(b: &mut Builder, h: &House, wall: Mat, k: f32, c: u32) {
    let w = h.wide * 0.5;
    let big = Hole::new(-0.85, 0.0, h.wide - 3.0, 2.75);
    let small = Hole::new(w - 0.85, 0.0, 0.98, 2.15);
    b.with(wall);
    pierced(b, (-w, w), (ROOT, FOOT), 0.0, &[big, small], k);
    for q in [&big, &small] {
        b.with(wall.tint(0.92));
        reveal(b, q, 0.0, 0.16);
    }
    let n = 16;
    for i in 0..n {
        let y = big.h * i as f32 / n as f32;
        let d = big.h / n as f32;
        b.with(paint(c).tint(if i % 2 == 0 { 1.0 } else { 0.93 }));
        b.quad(v(big.left(), y, -0.10), v(big.right(), y, -0.10), v(big.right(), y + d * 0.8, -0.125), v(big.left(), y + d * 0.8, -0.125));
        b.with(paint(c).tint(0.6));
        b.quad(v(big.left(), y + d * 0.8, -0.125), v(big.right(), y + d * 0.8, -0.125), v(big.right(), y + d, -0.10), v(big.left(), y + d, -0.10));
    }
    b.with(paint(c).tint(0.8)).cube(v(small.x, 1.07, -0.13), v(0.48, 1.07, 0.03), 0.0);
    b.with(shiny(0xc9cdd0, 0.4)).cube(v(small.x - 0.36, 1.0, -0.085), v(0.05, 0.016, 0.022), 0.0);
}

/// A shop: a frame of painted wood with a name over it, and a room behind glass.
fn shopfront(p: &mut Pair, w: f32, s: &Shop, r: &mut Rng) {
    let (sill, head, deep) = (0.52, 2.78, 1.9);
    let e = if s.right { 1.0f32 } else { -1.0 };
    let door = e * (w - 0.98);
    let near = door - e * 0.66;
    let (x0, x1) = if s.right { (-w + 0.36, near) } else { (near, w - 0.36) };
    let (mid, len) = ((x0 + x1) * 0.5, x1 - x0);
    // The room, seen from the street.
    let room = |c: u32, k: f32| shown(c, s.lit * k);
    let mut b = Builder::new();
    b.ao = 0.40;
    let l = w - 0.2;
    b.with(room(0xe6d3ad, 1.0));
    b.quad(v(-l, 0.0, -deep), v(l, 0.0, -deep), v(l, head, -deep), v(-l, head, -deep));
    b.with(room(0xd9c39a, 0.8));
    b.quad(v(-l, 0.0, 0.0), v(-l, 0.0, -deep), v(-l, head, -deep), v(-l, head, 0.0));
    b.quad(v(l, 0.0, -deep), v(l, 0.0, 0.0), v(l, head, 0.0), v(l, head, -deep));
    b.with(room(0xf4ead2, 1.1));
    b.quad(v(-l, head, -deep), v(l, head, -deep), v(l, head, 0.0), v(-l, head, 0.0));
    b.with(room(0x9a7a58, 0.7));
    b.quad(v(-l, 0.02, 0.0), v(l, 0.02, 0.0), v(l, 0.02, -deep), v(-l, 0.02, -deep));
    b.with(room(0xb08a5e, 0.8));
    b.quad(v(x0, sill, 0.0), v(x1, sill, 0.0), v(x1, sill, -0.62), v(x0, sill, -0.62));
    goods(&mut b, s.goods, (x0, x1), s.lit, r);
    let mut inside = b.finish();
    // Without a lamp in it, it is darker in there than out here.
    let dim = (0.40 + s.lit * 1.8).min(1.0).sqrt();
    for q in &mut inside.verts {
        for c in &mut q.color[..3] {
            *c = (*c as f32 * dim) as u8;
        }
    }
    p.b.mesh.append(&inside, Mat4::IDENTITY);
    let b = &mut p.b;
    // Its frame.
    b.with(paint(s.paint));
    for q in [-1.0f32, 1.0] {
        b.cube(v(q * (w - 0.18), (FOOT + ROOT) * 0.5 - 0.1, 0.03), v(0.18, (FOOT - ROOT) * 0.5 - 0.1, 0.09), 0.0);
    }
    b.cube(v(mid, (sill + ROOT) * 0.5, -0.02), v(len * 0.5, (sill - ROOT) * 0.5, 0.07), 0.0);
    b.cube(v(near - e * 0.05, head * 0.5, -0.02), v(0.055, head * 0.5, 0.06), 0.0);
    b.cube(v(0.0, 3.06, 0.04), v(w - 0.03, 0.27, 0.12), 0.0);
    let n = (len / 1.35).round().max(1.0) as i32;
    for i in 1..n {
        b.cube(v(lerp(x0, x1, i as f32 / n as f32), (sill + head) * 0.5, 0.0), v(0.026, (head - sill) * 0.5, 0.030), 0.0);
    }
    b.cube(v(mid, 2.24, 0.0), v(len * 0.5, 0.022, 0.026), 0.0);
    b.with(paint(s.paint).tint(1.22));
    b.cube(v(mid, sill, 0.05), v(len * 0.5 + 0.05, 0.035, 0.09), 0.0);
    b.cube(v(0.0, 3.38, 0.10), v(w + 0.02, 0.055, 0.20), 0.0);
    b.cube(v(0.0, 2.80, 0.06), v(w - 0.02, 0.025, 0.12), 0.0);
    b.with(paint(s.paint).tint(0.70));
    let n = (len / 1.0).round().max(1.0) as i32;
    for i in 0..n {
        let c = lerp(x0, x1, (i as f32 + 0.5) / n as f32);
        field(b, (c - len / n as f32 * 0.40, c + len / n as f32 * 0.40), (0.08, sill - 0.10), 0.052);
    }
    for q in [-1.0f32, 1.0] {
        field(b, (q * (w - 0.18) - 0.10, q * (w - 0.18) + 0.10), (0.30, 2.55), 0.122);
    }
    b.with(paint(s.ink));
    Hand::sign(0.33).fit(s.name, w * 2.0 - 0.9).write(b, s.name, p2(0.0, 3.06), 0.163);
    // The way in, set back from the rain.
    let d = -0.62;
    b.with(paint(s.paint).tint(0.86));
    b.quad(v(door - 0.60, 0.0, 0.0), v(door - 0.60, 0.0, d), v(door - 0.60, head, d), v(door - 0.60, head, 0.0));
    b.quad(v(door + 0.60, 0.0, d), v(door + 0.60, 0.0, 0.0), v(door + 0.60, head, 0.0), v(door + 0.60, head, d));
    b.with(paint(0xb9b0a0)).quad(v(door - 0.60, 0.03, 0.02), v(door + 0.60, 0.03, 0.02), v(door + 0.60, 0.03, d), v(door - 0.60, 0.03, d));
    b.cube(v(door, ROOT * 0.5, -0.30), v(0.62, -ROOT * 0.5 + 0.02, 0.34), 0.0);
    b.with(paint(s.paint)).cube(v(door, 1.06, d), v(0.48, 1.06, 0.03), 0.0);
    b.cube(v(door, 2.16, d + 0.01), v(0.60, 0.045, 0.05), 0.0);
    b.with(room(0xdcc69c, 0.9));
    field(b, (door - 0.34, door + 0.34), (0.82, 1.95), d + 0.034);
    field(b, (door - 0.56, door + 0.56), (2.22, head), d + 0.034);
    b.with(paint(0xf4ede0));
    let card = Hand::small(0.052);
    let half = card.length(s.card) * 0.5 + 0.035;
    field(b, (door - half, door + half), (1.42, 1.54), d + 0.038);
    b.with(paint(0x4a3a34));
    card.write(b, s.card, p2(door, 1.48), d + 0.040);
    b.with(shiny(0xd9a94e, 0.34)).cube(v(door - e * 0.40, 1.08, d + 0.06), v(0.014, 0.15, 0.014), 0.0);
    // Glass, the way it is drawn: a broad stroke and a thin one.
    b.with(Mat { emissive: 0.20, ..paint(0xd9e8ea) });
    for i in 0..n.min(3) {
        let x = lerp(x0, x1, (i as f32 + 0.55) / n.min(3) as f32) - 0.35;
        for (o, t) in [(0.0f32, 0.045f32), (0.15, 0.014)] {
            patch(b, &[p2(x + o, 0.75), p2(x + o + t, 0.75), p2(x + o + t + 0.45, 2.15), p2(x + o + 0.45, 2.15)], 0.004);
        }
    }
    // Lamps under the ceiling.
    let n = (len / 1.8).round().max(1.0) as i32;
    for i in 0..n {
        let x = lerp(x0, x1, (i as f32 + 0.5) / n as f32);
        b.with(paint(0x5d6a60));
        b.cylinder(v(x, 2.36, -0.95), v(x, head, -0.95), 0.008, 0.008, 4, false);
        b.push(Mat4::from_translation(v(x, 2.26, -0.95)));
        b.lathe(&[(0.17, 0.0), (0.045, 0.11), (0.0, 0.11)], 10, true);
        b.pop();
        p.g.push(Mat4::from_translation(v(x, 2.26, -0.95)));
        p.g.with(glow(0xffe0a8, 1.9));
        p.g.disc(0.004, 0.15, 10, false);
        p.g.blob(1, |d| d * 0.055 - Vec3::Y * 0.02);
        p.g.pop();
    }
    if let Some((a, c)) = s.awning {
        p.b.awning(w * 2.0 - 0.5, 2.80, 2.36, 0.12, 1.15, a, c);
    }
}

/// Fills a window from `x.0` to `x.1`: a board at 0.52, and a room 1.9 deep behind it.
fn goods(b: &mut Builder, what: Goods, x: (f32, f32), lit: f32, r: &mut Rng) {
    let (x0, x1) = x;
    let len = x1 - x0;
    let t = |c: u32| shown(c, lit);
    let shelf = |b: &mut Builder, y: f32| {
        b.with(t(0x8a6240)).cube(v((x0 + x1) * 0.5, y, -1.70), v(len * 0.5 - 0.1, 0.018, 0.16), 0.0);
    };
    match what {
        Goods::Bread => {
            for (row, y) in [1.02f32, 1.52].into_iter().enumerate() {
                shelf(b, y);
                let n = (len / 0.36) as i32;
                for i in 0..n {
                    let at = v(x0 + 0.25 + 0.36 * i as f32 + 0.04 * r.s(), y + 0.09, -1.66);
                    b.with(t([0xc98a48, 0xb87436, 0xdba862][r.below(3)]));
                    let s = if row == 0 { v(0.14, 0.085, 0.09) } else { v(0.07, 0.07, 0.12) };
                    b.blob(1, |d| at + d * s);
                }
            }
            for i in 0..(len / 0.30) as i32 {
                b.with(t([0xe0ae62, 0xc98a48][r.below(2)]));
                let at = v(x0 + 0.18 + 0.30 * i as f32, 0.58, -0.30 + 0.05 * r.s());
                b.blob(1, |d| at + d * v(0.115, 0.075, 0.085));
            }
        }
        Goods::Umbrellas => {
            let colors = [0xd9593a, 0xe0a83c, 0x3f8088, 0x7a4a6a, 0xe9dcc0];
            let n = (len / 1.05).round().max(1.0) as i32;
            for i in 0..n {
                let at = v(lerp(x0, x1, (i as f32 + 0.5) / n as f32), 1.30 + 0.34 * (i % 2) as f32, -0.62 - 0.35 * (i % 2) as f32);
                b.at(at, Quat::from_rotation_z(0.16 * (i as f32 * 2.1).sin()) * Quat::from_rotation_x(0.35));
                canopy(b, 0.50, t(colors[i as usize % 5]));
                b.with(t(0x7a5236)).cylinder(v(0.0, -0.55, 0.0), v(0.0, 0.24, 0.0), 0.012, 0.012, 5, false);
                b.pop();
            }
            for i in 0..(len / 0.22) as i32 {
                let at = v(x0 + 0.15 + 0.22 * i as f32, 0.55, -0.24);
                b.with(t(colors[r.below(5)]));
                b.cylinder(at, at + v(0.02, 0.62, 0.0), 0.014, 0.036, 6, true);
                b.with(t(0x7a5236)).cylinder(at + v(0.02, 0.62, 0.0), at + v(0.02, 0.76, 0.0), 0.012, 0.012, 5, true);
            }
        }
        Goods::Clocks => {
            let n = (len / 0.52) as i32;
            for i in 0..n {
                for j in 0..3 {
                    let s = r.range(0.13, 0.21);
                    let at = v(x0 + 0.30 + 0.52 * i as f32 + 0.05 * r.s(), 0.95 + 0.55 * j as f32 + 0.06 * r.s(), -1.86);
                    b.push(Mat4::from_translation(at));
                    dial(b, s, r.f() * 12.0, [0x8a5a38, 0xc79a4b, 0x3f5a52, 0x9c3f34][r.below(4)], lit);
                    b.pop();
                }
            }
            // One that stands on the floor and is the only one that is right.
            b.with(t(0x6b4428)).cube(v(x1 - 0.42, 1.0, -1.35), v(0.20, 0.98, 0.14), 0.02);
            b.push(Mat4::from_translation(v(x1 - 0.42, 1.66, -1.20)));
            dial(b, 0.155, 8.33, 0xc79a4b, lit);
            b.pop();
            for i in 0..(len / 0.5) as i32 {
                b.push(Mat4::from_translation(v(x0 + 0.28 + 0.5 * i as f32, 0.64, -0.25)));
                b.with(t(0x8a5a38)).cube(v(0.0, -0.05, -0.05), v(0.12, 0.09, 0.05), 0.03);
                dial(b, 0.075, r.f() * 12.0, 0xc79a4b, lit);
                b.pop();
            }
        }
        Goods::Books => {
            let spines = [0x9c3f34, 0x3f6a78, 0xc79a4b, 0x4f6b4a, 0xd9c7a0, 0x6a4a6a, 0x35506a, 0xb8683f];
            for j in 0..5 {
                let y = 0.30 + 0.45 * j as f32;
                shelf(b, y);
                let mut q = x0 + 0.16;
                while q < x1 - 0.22 {
                    let (tw, th) = (r.range(0.030, 0.062), r.range(0.24, 0.37));
                    if r.chance(0.94) {
                        b.with(t(spines[r.below(8)]));
                        field(b, (q, q + tw * 0.92), (y + 0.02, y + th), -1.56);
                    }
                    q += tw;
                }
            }
            for i in 0..(len / 0.42) as i32 {
                let at = v(x0 + 0.24 + 0.42 * i as f32, 0.56, -0.30);
                for k in 0..1 + r.below(4) {
                    b.with(t(spines[r.below(8)])).cube(at + v(0.02 * r.s(), 0.042 * k as f32, 0.02 * r.s()), v(0.12, 0.020, 0.085), 0.0);
                }
            }
        }
        Goods::Tea => {
            let tins = [0xb33a2a, 0x3f7f84, 0xe0a83c, 0x35506a, 0xe9dcc0];
            for (j, y) in [0.90f32, 1.34, 1.78].into_iter().enumerate() {
                shelf(b, y);
                for i in 0..(len / 0.23) as i32 {
                    let at = v(x0 + 0.22 + 0.23 * i as f32, y + 0.02, -1.68);
                    b.with(t(tins[(i as usize + j * 2) % 5])).cube(at + v(0.0, 0.12, 0.0), v(0.080, 0.12, 0.07), 0.0);
                    b.with(t(0xf4ede0));
                    field(b, (at.x - 0.05, at.x + 0.05), (at.y + 0.08, at.y + 0.16), at.z + 0.0715);
                }
            }
            for i in 0..(len / 0.7) as i32 {
                let at = v(x0 + 0.40 + 0.7 * i as f32, 0.53, -0.32);
                b.with(t([0xf4ede0, 0x7d9a86, 0xd9a78f][i as usize % 3]));
                teapot(b, at, 0.115);
            }
        }
        Goods::Flowers => {
            for i in 0..(len / 0.40) as i32 {
                let at = v(x0 + 0.25 + 0.40 * i as f32, 0.53, -0.34 - 0.55 * (i % 2) as f32);
                posy(b, at, [0xe9634a, 0xf0b944, 0xf0dfe0, 0xc77ba0, 0xef8f3c][r.below(5)], lit, r);
            }
        }
        Goods::Hats => {
            for i in 0..(len / 0.62) as i32 {
                let at = v(x0 + 0.36 + 0.62 * i as f32, 0.53, -0.40 - 0.5 * (i % 2) as f32);
                let h = 0.42 + 0.30 * (i % 2) as f32;
                b.with(t(0x7a5236)).cylinder(at, at + Vec3::Y * h, 0.014, 0.014, 5, false);
                b.with(t([0x3f5a52, 0xb8683f, 0xd9c7a0, 0x6a3a40, 0x5a6a80][r.below(5)]));
                b.push(Mat4::from_translation(at + Vec3::Y * h));
                b.lathe(&[(0.0, -0.01), (0.20, 0.0), (0.205, 0.012), (0.118, 0.022), (0.108, 0.15), (0.0, 0.17)], 14, false);
                b.with(t(0x3a2c2a)).lathe(&[(0.119, 0.026), (0.117, 0.060)], 14, true);
                b.pop();
            }
        }
        Goods::Tables => {
            for i in 0..(len / 1.5).max(1.0) as i32 {
                let c = v(x0 + 0.75 + 1.5 * i as f32, 0.0, -0.85);
                b.with(t(0x8a6240));
                b.push(Mat4::from_translation(c));
                b.lathe(&[(0.0, 0.72), (0.34, 0.72), (0.34, 0.75), (0.0, 0.75)], 16, true);
                b.cylinder(Vec3::ZERO, v(0.0, 0.72, 0.0), 0.03, 0.03, 6, false);
                b.pop();
                b.with(t(0xf4ede0));
                for s in [-1.0f32, 1.0] {
                    b.cylinder(c + v(s * 0.15, 0.75, 0.05), c + v(s * 0.15, 0.81, 0.05), 0.030, 0.040, 8, true);
                }
                // Two people who have not said anything for some time, and like it.
                for (s, coat) in [(-1.0f32, 0x5a6a80), (1.0, 0xa0563f)] {
                    let at = c + v(s * 0.55, 0.0, -0.05);
                    b.with(t(coat)).blob(2, |d| at + v(0.0, 0.92, 0.0) + d * v(0.19, 0.34, 0.15));
                    b.with(t(0xe6b898)).blob(2, |d| at + v(-s * 0.03, 1.40, 0.02) + d * v(0.095, 0.115, 0.10));
                    b.with(t(0x3c2c28)).blob(2, |d| at + v(s * 0.015, 1.435, -0.010) + d * v(0.108, 0.108, 0.108));
                }
            }
        }
        Goods::Washing => {
            let n = (len / 0.72) as i32;
            for i in 0..n {
                for j in 0..2 {
                    washer(b, v(x0 + 0.42 + 0.72 * i as f32, 0.10 + 0.90 * j as f32, -1.50), lit, r);
                }
            }
            b.with(t(0x8a6240)).cube(v((x0 + x1) * 0.5, 0.44, -0.62), v(len * 0.35, 0.025, 0.16), 0.0);
            // Somebody's basket.
            b.with(t(0xe0a83c)).cube(v(x0 + 0.8, 0.60, -0.62), v(0.20, 0.13, 0.14), 0.02);
            b.with(t(0xf4ede0)).blob(1, |d| v(x0 + 0.8, 0.73, -0.62) + d * v(0.17, 0.08, 0.11));
        }
        Goods::Stamps => {
            let inks = [0xb33a2a, 0x3f7f84, 0x5a6a9a, 0xe0a83c, 0x6b8a4f, 0x8a5a78];
            for i in 0..(len / 0.44) as i32 {
                for j in 0..4 {
                    let c = p2(x0 + 0.30 + 0.44 * i as f32, 0.72 + 0.46 * j as f32);
                    b.with(t(0xf6efe0));
                    field(b, (c.x - 0.17, c.x + 0.17), (c.y - 0.19, c.y + 0.19), -1.88);
                    b.with(t(inks[r.below(6)]));
                    field(b, (c.x - 0.135, c.x + 0.135), (c.y - 0.155, c.y + 0.155), -1.876);
                    b.with(t(0xf4dfae));
                    oval(b, c + p2(0.02, 0.0), p2(0.06, 0.09), -1.872);
                }
            }
        }
        Goods::Fruit => {
            for i in 0..(len / 0.62) as i32 {
                crate_of(b, v(x0 + 0.36 + 0.62 * i as f32, 0.56, -0.34), [0xd9593a, 0xe9a23c, 0x7fa84a, 0xc9b04a][i as usize % 4], lit, r);
            }
            shelf(b, 1.3);
            for i in 0..(len / 0.26) as i32 {
                b.with(t([0xc9764a, 0x6b8a4f, 0xe0b85a][r.below(3)]));
                let at = v(x0 + 0.2 + 0.26 * i as f32, 1.32, -1.66);
                b.cylinder(at, at + Vec3::Y * 0.20, 0.055, 0.050, 7, true);
            }
        }
    }
}

/// The top of an umbrella with its tip up, `r` across half, seen from above and from below.
pub(super) fn canopy(b: &mut Builder, r: f32, m: Mat) {
    let n = 8;
    let h = r * 0.52;
    let ring = |i: i32, t: f32| {
        let (a, t) = (i as f32 / n as f32 * TAU, t * PI * 0.5);
        v(a.cos() * r * t.sin(), h * (t.cos() - 0.22), a.sin() * r * t.sin())
    };
    let tip = v(0.0, h * 0.82, 0.0);
    for i in 0..n {
        let light = if i % 2 == 0 { 1.0 } else { 0.90 };
        let (p, q, s, t) = (ring(i, 0.55), ring(i + 1, 0.55), ring(i, 1.0), ring(i + 1, 1.0));
        // Between the ribs the cloth is pulled in a little.
        let low = (s + t) * 0.5 * v(0.94, 1.0, 0.94) + Vec3::Y * h * 0.07;
        b.with(m.tint(light));
        b.tri3(tip, q, p);
        b.tri3(p, q, low);
        b.tri3(p, low, s);
        b.tri3(q, t, low);
        b.with(m.tint(light * 0.68));
        b.tri3(tip, p, q);
        b.tri3(p, low, q);
        b.tri3(p, s, low);
        b.tri3(q, low, t);
    }
}

/// The face of a clock on the XY plane. It says `hours`, or nothing if that is less than nought.
pub(super) fn dial(b: &mut Builder, r: f32, hours: f32, rim: u32, lit: f32) {
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.with(shown(rim, lit)).lathe(&[(r, -0.02), (r * 1.02, 0.02), (r * 0.86, 0.026), (r * 0.86, 0.008)], 16, true);
    b.pop();
    b.with(shown(0xf6efdf, lit));
    oval(b, Vec2::ZERO, Vec2::splat(r * 0.88), 0.010);
    b.with(paint(0x3a3438));
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let d = p2(a.sin(), a.cos());
        stroke(b, &[d * r * 0.70, d * r * 0.78], r * if k % 3 == 0 { 0.030 } else { 0.014 }, 0.012);
    }
    if hours < 0.0 {
        return;
    }
    for (a, l, t) in [(hours / 12.0, 0.42f32, 0.034f32), (hours.fract(), 0.64, 0.022)] {
        let a = a * TAU;
        stroke(b, &[Vec2::ZERO, p2(a.sin(), a.cos()) * r * l], r * t, 0.015);
    }
}

fn teapot(b: &mut Builder, at: Vec3, s: f32) {
    b.push(Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(s)));
    b.lathe(&[(0.0, 0.0), (0.60, 0.0), (0.98, 0.45), (0.92, 0.95), (0.45, 1.25), (0.0, 1.30)], 14, false);
    b.lathe(&[(0.0, 1.28), (0.12, 1.34), (0.15, 1.45), (0.0, 1.54)], 8, false);
    b.tube(&[v(0.80, 0.55, 0.0), v(1.30, 0.75, 0.0), v(1.55, 1.18, 0.0)], &[0.20, 0.15, 0.10], 7, 1.0, Vec3::Z, true);
    let arc: Vec<Vec3> = (0..=8).map(|i| -1.25 + i as f32 / 8.0 * 2.5).map(|a| v(-0.82 - a.cos() * 0.52, 0.66 + a.sin() * 0.42, 0.0)).collect();
    b.tube(&arc, &[0.085; 9], 6, 1.0, Vec3::Z, false);
    b.pop();
}

/// A bucket full of flowers.
pub(super) fn posy(b: &mut Builder, at: Vec3, c: u32, lit: f32, r: &mut Rng) {
    b.with(shown(0x8fa3a5, lit));
    b.push(Mat4::from_translation(at));
    b.lathe(&[(0.0, 0.0), (0.095, 0.0), (0.13, 0.24), (0.115, 0.245), (0.0, 0.20)], 10, true);
    b.pop();
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let d = 0.035 + 0.10 * (i as f32 / 9.0).sqrt();
        let q = at + v(a.cos() * d, 0.36 + 0.10 * (1.0 - d * 5.0) + 0.05 * r.f(), a.sin() * d);
        b.with(shown(0x4f7a4a, lit));
        b.beam(at + v(a.cos() * 0.05, 0.20, a.sin() * 0.05), q, 0.014, 0.014, Vec3::Z, 0.0);
        b.with(shown(c, lit).tint(r.range(0.85, 1.12)));
        b.blob(0, |n| q + n * v(0.058, 0.046, 0.058));
    }
}

/// A box of fruit, tipped towards whoever comes by.
pub(super) fn crate_of(b: &mut Builder, at: Vec3, c: u32, lit: f32, r: &mut Rng) {
    b.at(at, Quat::from_rotation_x(0.30));
    b.with(shown(0xb98e5a, lit));
    b.cube(v(0.0, 0.0, 0.0), v(0.28, 0.02, 0.20), 0.0);
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.275, 0.07, 0.0), v(0.012, 0.08, 0.20), 0.0);
        b.cube(v(0.0, 0.07, s * 0.195), v(0.28, 0.08, 0.012), 0.0);
    }
    for i in 0..5 {
        for j in 0..3 {
            b.with(shown(c, lit).tint(r.range(0.84, 1.12)));
            let q = v(-0.21 + 0.105 * i as f32 + 0.02 * (j % 2) as f32, 0.105 + 0.02 * r.f(), -0.12 + 0.12 * j as f32);
            b.blob(0, |n| q + n * 0.062);
        }
    }
    b.pop();
}

/// A washing machine that works on Sundays as well. The middle of its foot is at `at`.
fn washer(b: &mut Builder, at: Vec3, lit: f32, r: &mut Rng) {
    b.push(Mat4::from_translation(at));
    b.with(shown(0xdde5e4, lit)).cube(v(0.0, 0.42, -0.02), v(0.32, 0.42, 0.28), 0.02);
    b.with(shown(0x7f9aa0, lit)).cube(v(0.0, 0.77, 0.262), v(0.31, 0.055, 0.010), 0.0);
    b.with(glow([0xff7a4a, 0x7fe0a0, 0xffc45a][r.below(3)], 1.4)).cube(v(0.22, 0.77, 0.275), v(0.016, 0.016, 0.004), 0.0);
    b.at(v(0.0, 0.38, 0.262), Quat::from_rotation_x(PI * 0.5));
    b.with(shiny(0xc4ced2, 0.35)).lathe(&[(0.225, 0.0), (0.225, 0.030), (0.170, 0.036), (0.165, 0.006)], 18, true);
    b.pop();
    b.with(glass(None));
    oval(b, p2(0.0, 0.38), Vec2::splat(0.168), 0.272);
    // Socks, going round.
    b.with(shown([0xd9593a, 0xe9dcc0, 0x5a8a9a, 0xe0a83c][r.below(4)], lit));
    let a = r.f() * TAU;
    for k in 0..3 {
        let q = a + k as f32 * 0.7;
        oval(b, p2(q.cos() * 0.085, 0.36 + q.sin() * 0.085), p2(0.055, 0.045), 0.2745 + 0.001 * k as f32);
    }
    b.pop();
}

// ---------------------------------------------------------------- What stands in the street

/// A lime tree late in the year: a stem, a crown the colour of `tone`, and a grate round its foot.
pub(super) fn tree(name: &'static str, tone: Vec3, seed: u64) -> Model {
    let mut r = Rng::new(seed);
    let mut stem = Builder::new();
    stem.with(Mat::hex(0x8a7a6a, layer::BARK, 0.95).tint(1.3));
    let lean = p2(r.s(), r.s()) * 0.18;
    let fork = v(lean.x * 0.6, 2.7, lean.y * 0.6);
    stem.tube(&[v(0.0, -0.4, 0.0), v(0.0, 0.25, 0.0), v(lean.x * 0.3, 1.4, lean.y * 0.3), fork], &[0.24, 0.165, 0.130, 0.120], 8, 1.0, Vec3::X, false);
    let mut masses = vec![(lean.x, 5.9, lean.y, 1.35f32)];
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + r.f();
        let c = v(lean.x + a.cos() * r.range(1.05, 1.35), r.range(4.0, 4.9), lean.y + a.sin() * r.range(1.05, 1.35));
        masses.push((c.x, c.y, c.z, r.range(1.0, 1.28)));
        stem.tube(&[fork, fork.lerp(c, 0.45) + Vec3::Y * 0.25, c], &[0.085, 0.058, 0.022], 5, 1.0, Vec3::X, false);
    }
    stem.tube(&[fork, v(lean.x, 5.6, lean.y)], &[0.10, 0.03], 5, 1.0, Vec3::X, false);
    // The grate, and the leaves nobody has swept up.
    stem.with(paint(0x5d6a68));
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        stem.beam(v(a.cos() * 0.26, 0.012, a.sin() * 0.26), v(a.cos() * 0.66, 0.012, a.sin() * 0.66), 0.05, 0.02, Vec3::Y, 0.0);
    }
    for _ in 0..34 {
        let (a, d) = (r.f() * TAU, r.range(0.3, 2.1));
        let (q, s) = (v(a.cos() * d, 0.016 + 0.006 * r.f(), a.sin() * d), r.range(0.035, 0.065));
        let u = r.f() * TAU;
        let (e, f) = (v(u.cos(), 0.0, u.sin()) * s, v(-u.sin(), 0.0, u.cos()) * s * 0.7);
        stem.with(Mat { color: tone * r.range(0.45, 0.95) * v(0.95, 0.80, 0.70), ..paint(0xffffff) });
        stem.quad(q - e, q + f, q + e, q - f);
    }
    let solid = stem.finish();
    let mut m = foliage::shrub(name, leaf::SAKURA, tone * v(0.52, 0.36, 0.30), &masses, 260.0, seed);
    for (part, _) in &mut m.lods {
        // The leaves are petals of another season.
        for q in part.leafy.verts.iter_mut().filter(|q| q.is_spray()) {
            for k in 0..3 {
                let c = (q.color[k] as f32 / 255.0).powi(2) * tone[k];
                q.color[k] = unorm8(c.sqrt());
            }
        }
        part.solid = solid.clone();
    }
    m
}

/// Somebody under an umbrella, or without one, on the way to somewhere. They look along -Z.
pub(super) fn walker(umbrella: Option<u32>, coat: u32, seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut b = Builder::new();
    let step = 0.17;
    b.with(paint(0x3f4854));
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(s * 0.085, 0.05, -s * step), v(s * 0.075, 0.70, 0.0), 0.050, 0.075, 7, true);
        b.with(paint(0x4a3a34)).cube(v(s * 0.085, 0.045, -s * step - 0.04), v(0.045, 0.045, 0.115), 0.02);
        b.with(paint(0x3f4854));
    }
    b.with(paint(coat));
    b.push(Mat4::from_scale(v(1.0, 1.0, 0.72)));
    b.lathe(&[(0.0, 0.58), (0.255, 0.58), (0.215, 0.88), (0.200, 1.12), (0.225, 1.32), (0.150, 1.44), (0.060, 1.47)], 14, false);
    b.pop();
    for s in [-1.0f32, 1.0] {
        let hand = if s > 0.0 && umbrella.is_some() { v(0.16, 1.18, -0.22) } else { v(s * 0.25, 0.82, s * 0.10) };
        b.tube(&[v(s * 0.205, 1.36, 0.0), v(s * 0.265, 1.10, 0.02), hand], &[0.062, 0.055, 0.042], 7, 1.0, Vec3::Z, true);
    }
    let hair = [0x2f2624, 0x6a4a34, 0xb98a50, 0x8f8a86][r.below(4)];
    b.with(paint(0xe6b898)).blob(2, |d| v(0.0, 1.60, -0.012) + d * v(0.092, 0.118, 0.100));
    b.with(paint(hair)).blob(2, |d| v(0.0, 1.638, 0.016) + d * v(0.108, 0.108, 0.108));
    b.with(paint([0xd9593a, 0xe0a83c, 0x4f8a8a, 0xe9dcc0][r.below(4)]));
    b.lathe_at(v(0.0, 1.455, -0.005), &[(0.075, -0.03), (0.100, 0.0), (0.075, 0.035)], 10);
    // A bag for whatever the day needs.
    b.with(paint([0x8a5a3a, 0x5a6a70, 0x7a3a38][r.below(3)])).cube(v(-0.30, 0.66, -0.08), v(0.035, 0.13, 0.17), 0.02);
    if let Some(c) = umbrella {
        b.with(paint(0x6a5040)).cylinder(v(0.15, 1.10, -0.22), v(0.09, 2.02, -0.10), 0.010, 0.008, 5, false);
        b.at(v(0.085, 1.96, -0.09), Quat::from_rotation_x(-0.14) * Quat::from_rotation_z(0.08));
        canopy(&mut b, 0.56, paint(c));
        b.pop();
    }
    b.finish()
}

/// A small round car nobody makes. It looks along -Z.
pub(super) fn car(c: u32) -> Mesh {
    let mut b = Builder::new();
    // Its side, the nose to the left.
    b.at(Vec3::ZERO, turn(-PI * 0.5));
    let low = [p2(-1.62, 0.30), p2(1.60, 0.30), p2(1.72, 0.55), p2(1.62, 0.86), p2(1.10, 0.97), p2(-0.95, 0.97), p2(-1.58, 0.84), p2(-1.74, 0.58)];
    b.with(paint(c)).prism(&low, -0.74, 0.74);
    let cabin = [p2(-0.78, 0.96), p2(1.24, 0.96), p2(0.96, 1.36), p2(0.50, 1.47), p2(-0.14, 1.46), p2(-0.44, 1.34)];
    b.with(paint(c).tint(1.06)).prism(&cabin, -0.62, 0.62);
    for s in [-1.0f32, 1.0] {
        let z = s * 0.625;
        let panes = [[p2(-0.62, 1.00), p2(0.18, 1.00), p2(0.18, 1.38), p2(-0.12, 1.38), p2(-0.36, 1.28)], [p2(0.26, 1.00), p2(1.08, 1.00), p2(0.86, 1.30), p2(0.48, 1.38), p2(0.26, 1.38)]];
        b.with(glass(None));
        for q in panes {
            if s > 0.0 {
                patch(&mut b, &q, z);
            } else {
                b.at(Vec3::ZERO, turn(PI));
                let m: Vec<Vec2> = q.iter().rev().map(|a| p2(-a.x, a.y)).collect();
                patch(&mut b, &m, -z);
                b.pop();
            }
        }
        b.with(paint(c).tint(0.70)).cube(v(0.0, 0.42, s * 0.745), v(1.0, 0.03, 0.012), 0.0);
        for x in [-1.02f32, 1.05] {
            b.with(paint(0x3a3f45)).cylinder(v(x, 0.31, s * 0.50), v(x, 0.31, s * 0.77), 0.31, 0.31, 14, true);
            b.with(shiny(0xc9d0d4, 0.35)).cylinder(v(x, 0.31, s * 0.765), v(x, 0.31, s * 0.785), 0.17, 0.15, 10, true);
        }
    }
    b.pop();
    // Lights, bumpers, a windscreen.
    for s in [-1.0f32, 1.0] {
        b.with(lamp(0xfff0cf, 5.0)).blob(1, |d| v(s * 0.52, 0.66, -1.70) + d * v(0.12, 0.12, 0.06));
        b.with(glow(0xd9402e, 0.5)).cube(v(s * 0.58, 0.68, 1.66), v(0.07, 0.06, 0.05), 0.02);
        b.with(shiny(0xc9d0d4, 0.35)).cube(v(0.0, 0.40, s * 1.72), v(0.74, 0.045, 0.05), 0.02);
    }
    b.with(glass(None));
    b.quad(v(0.56, 0.99, -0.795), v(-0.56, 0.99, -0.795), v(-0.50, 1.33, -0.460), v(0.50, 1.33, -0.460));
    b.quad(v(-0.56, 0.99, 1.24), v(0.56, 0.99, 1.24), v(0.50, 1.34, 0.985), v(-0.50, 1.34, 0.985));
    b.finish()
}

/// Two wheels, leaning on whatever is there. It stands along X.
pub(super) fn bicycle(c: u32) -> Mesh {
    let mut b = Builder::new();
    b.at(Vec3::ZERO, Quat::from_rotation_x(-0.10));
    let wheel = |b: &mut Builder, x: f32| {
        let ring: Vec<Vec3> = (0..=18).map(|i| i as f32 / 18.0 * TAU).map(|a| v(x + a.cos() * 0.33, 0.35 + a.sin() * 0.33, 0.0)).collect();
        b.with(paint(0x3a3f45)).tube(&ring, &[0.018; 19], 5, 1.0, Vec3::Z, false);
        b.with(shiny(0xb9c2c8, 0.4));
        for i in 0..6 {
            let a = i as f32 / 6.0 * PI + 0.2;
            let d = v(a.cos(), a.sin(), 0.0) * 0.32;
            b.beam(v(x, 0.35, 0.0) - d, v(x, 0.35, 0.0) + d, 0.005, 0.005, Vec3::Z, 0.0);
        }
    };
    wheel(&mut b, -0.54);
    wheel(&mut b, 0.54);
    b.with(paint(c));
    let (rear, feet, seat, head) = (v(-0.54, 0.35, 0.0), v(-0.06, 0.30, 0.0), v(-0.20, 0.82, 0.0), v(0.37, 0.86, 0.0));
    for (p, q) in [(rear, feet), (rear, seat), (feet, seat), (seat - Vec3::Y * 0.04, head), (feet, head - Vec3::Y * 0.10), (head, v(0.54, 0.35, 0.0))] {
        b.tube(&[p, q], &[0.016; 2], 6, 1.0, Vec3::Z, true);
    }
    b.with(shiny(0xb9c2c8, 0.4));
    b.tube(&[head, v(0.34, 1.02, 0.0)], &[0.013; 2], 6, 1.0, Vec3::Z, true);
    b.tube(&[v(0.20, 1.04, -0.27), v(0.34, 1.05, -0.12), v(0.34, 1.05, 0.12), v(0.20, 1.04, 0.27)], &[0.011; 4], 6, 1.0, Vec3::Y, true);
    b.with(paint(0x6a4430)).blob(1, |d| v(-0.22, 0.90, 0.0) + d * v(0.13, 0.034, 0.075));
    b.with(boards(0xb98e5a)).cube(v(0.62, 0.88, 0.0), v(0.15, 0.10, 0.14), 0.01);
    b.pop();
    b.finish()
}

/// A round pillar plastered with bills, the way cities have had them for a hundred and fifty years.
/// Eight faces; the first looks along +Z.
pub(super) fn pillar(bills: &[&dyn Fn(&mut Builder)]) -> Mesh {
    let mut b = Builder::new();
    let r = 0.74;
    b.with(paint(0x6f8a80));
    let k = 1.0 / (PI / 8.0).cos();
    b.at(Vec3::ZERO, turn(PI / 8.0));
    b.lathe(&[(r * k + 0.10, -0.3), (r * k + 0.10, 0.26), (r * k + 0.02, 0.34)], 8, true);
    b.with(paint(0xd9ceb8)).lathe(&[(r * k, 0.30), (r * k, 2.72)], 8, true);
    b.with(paint(0x5f7a72)).lathe(&[(r * k + 0.02, 2.66), (r * k + 0.16, 2.74), (r * k + 0.16, 2.90), (r * k * 0.80, 3.16), (r * k * 0.34, 3.40), (0.10, 3.46), (0.0, 3.80)], 8, true);
    b.pop();
    for (i, f) in bills.iter().enumerate() {
        b.at(Vec3::Y * 1.58, turn(i as f32 / 8.0 * TAU));
        b.push(Mat4::from_translation(v(0.0, 0.0, r + 0.004)));
        f(&mut b);
        b.pop();
        b.pop();
    }
    b.finish()
}

/// Cast iron along the water, four metres of it along Z, seen from both sides.
pub(super) fn railing() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x4d6a6e));
    for z in [-2.0f32, 0.0] {
        b.cube(v(0.0, 0.52, z), v(0.050, 0.54, 0.050), 0.0);
        b.blob(1, |d| v(0.0, 1.13, z) + d * 0.075);
    }
    for (y, t) in [(1.0f32, 0.032f32), (0.84, 0.016), (0.14, 0.022)] {
        b.cube(v(0.0, y, 0.0), v(t, t, 2.0), 0.0);
    }
    for i in 0..20 {
        let z = -1.9 + 0.2 * i as f32;
        b.cube(v(0.0, 0.49, z), v(0.012, 0.35, 0.012), 0.0);
    }
    b.with(paint(0x5d7c80));
    for i in 0..10 {
        let z = -1.8 + 0.4 * i as f32;
        let ring: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0 * TAU).map(|a| v(0.0, 0.92 + a.sin() * 0.060, z + a.cos() * 0.060)).collect();
        b.tube(&ring, &[0.011; 9], 4, 1.0, Vec3::X, false);
    }
    b.finish()
}

/// A letter box. It is red, because they are.
pub(super) fn letter_box() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0xc8432f)).cube(v(0.0, 0.92, 0.0), v(0.24, 0.40, 0.17), 0.05);
    b.with(paint(0xc8432f).tint(0.8)).cube(v(0.0, 1.34, 0.01), v(0.26, 0.035, 0.20), 0.02);
    b.with(paint(0x6d7d80)).cube(v(0.0, 0.26, -0.03), v(0.05, 0.27, 0.05), 0.0);
    b.with(paint(0x4a2320)).cube(v(0.0, 1.18, 0.165), v(0.16, 0.022, 0.010), 0.0);
    b.with(paint(0xf4ede0));
    field(&mut b, (-0.11, 0.11), (0.80, 0.96), 0.172);
    b.with(paint(0x8a7a70));
    for i in 0..4 {
        field(&mut b, (-0.085, 0.085 - 0.03 * (i % 2) as f32), (0.925 - 0.032 * i as f32, 0.932 - 0.032 * i as f32), 0.174);
    }
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(m: &Mesh, what: &str) {
        assert!(m.tris() > 0, "{what} is empty");
        assert!(m.verts.iter().all(|q| q.pos.iter().chain(&q.uv).all(|x| x.is_finite())), "{what}");
        assert!(m.idx.iter().all(|i| (*i as usize) < m.verts.len()), "{what}");
    }

    #[test]
    fn every_kind_of_house_stands() {
        let shop = |goods| Shop { name: "BUTTONS & CO", goods, paint: 0x2f5a4e, ink: 0xf3ead6, awning: Some((0xc8432f, 0xf4ede0)), right: true, lit: 0.4, card: "OPEN" };
        for (i, top) in [Top::Mansard, Top::Eaves, Top::Steps, Top::Flat].into_iter().enumerate() {
            for skin in [Skin::Lime, Skin::Brick, Skin::Stone] {
                for ground in [Ground::Shop(shop(Goods::Books)), Ground::Door(0x7c2f2c, "14"), Ground::Shut(0x6d7d80)] {
                    let h = house(&House { top, skin, ground, balconies: i % 2 == 0, shutters: Some(0x3f6a5c), home: 0.6, seed: i as u64 + 3, ..House::default() });
                    let m = h.whole();
                    sound(&m, "a house");
                    assert!(m.tris() < 16_000, "{top:?} {skin:?}: {} triangles", m.tris());
                }
            }
        }
        for goods in [Goods::Bread, Goods::Umbrellas, Goods::Clocks, Goods::Books, Goods::Tea, Goods::Flowers, Goods::Hats, Goods::Tables, Goods::Washing, Goods::Stamps, Goods::Fruit] {
            let h = house(&House { ground: Ground::Shop(shop(goods)), ..House::default() });
            sound(&h.body, "a shop");
            assert!(h.body.tris() < 18_000, "{goods:?}: {} triangles", h.body.tris());
        }
    }

    #[test]
    fn a_wall_covers_everything_but_its_holes() {
        let mut b = Builder::new();
        let holes = [Hole::new(-1.0, 1.0, 1.0, 1.5), Hole::new(1.2, 0.5, 0.8, 2.0)];
        pierced(&mut b, (-3.0, 3.0), (0.0, 3.0), 0.0, &holes, 1.0);
        let m = b.finish();
        let sum: f32 = m.idx.chunks(3).map(|t| { let q = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos)); (q[1] - q[0]).cross(q[2] - q[0]).z * 0.5 }).sum();
        assert!((sum - (18.0 - 1.5 - 1.6)).abs() < 1e-3, "{sum}");
    }
}
