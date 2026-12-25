//! The Long Avenue, World's End, and the road that leads there: every lamp Hal looks after.
//!
//! Somebody wrote this street for his wife, who worked nights. So it is straight, because one is tired; it has
//! a white kerb, because lamps do go out; there are benches, a letter box and a light in one window. Nobody
//! ever says so. Up to the kerb everything is his and in order. Beyond it nobody has weeded for a hundred years,
//! because he cannot get there.
//!
//! What it is laid with is in `stones.rs`, the lamps are in `lamps.rs`, what grows beyond the kerb in
//! `garden.rs`, what people have left behind in `things.rs`, and the queue by day in `queue.rs`. Here is where all
//! of it stands, and what moves:
//!
//! - [`burn`] draws the lamps the way `Game::wicks` has them, with their light: every frame, from anywhere.
//! - [`serving`] puts a number on the board of the queue. On Friday it turns over.
//! - [`gather`] lights the lanterns of those who are only lights any more, as many as have come.

use super::{along_road, numbered};
use crate::kit;
use crate::math::*;
use crate::mesh::{layer, Mat, Mesh};
use crate::scene::{part, DrawList, Inst, Model, Particle, Wick, AMBER};
use crate::terrain::{paths, place, AVENUE_Y, SEA};
use crate::wild::Post;
use crate::world::{face, Deck, Placer, World};
use glam::{Quat, Vec2, Vec3};
use std::ops::Range;

mod garden;
mod lamps;
mod letters;
mod queue;
mod stones;
mod things;

pub use lamps::{BURNS, LAST_BURNS, ROAD_BURNS};
pub use stones::{GAP, PIECE, RING};

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
/// Bare stone: one colour, laid on with a brush.
fn bare(c: u32) -> Mat {
    Mat::hex(c, layer::PLASTER, 0.93)
}
/// Stone in courses.
fn dressed(c: u32) -> Mat {
    kit::stone_mat(c)
}
fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.8)
}
fn wood(c: u32) -> Mat {
    kit::beam_mat(c)
}
fn plank(c: u32) -> Mat {
    kit::plank_mat(c)
}
fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.9).tint(1.2)
}

// ---------------------------------------------------------------------------- Where things are

/// Metres between two pairs of lamps on the road from Tollbridge, and on the Avenue.
pub const ROAD_STEP: f32 = 14.0;
pub const AVENUE_STEP: f32 = PIECE;
/// So many pairs stand on the Avenue.
pub const PAIRS: usize = 34;
/// How far the middle of World's End is from the head of the Avenue.
pub const END_ALONG: f32 = 495.25;
/// How far from a lamp its circle of light ends, on the road: up to here a Blot dares to come.
pub const POOL: f32 = 4.8;
/// How far beside the middle of the Avenue its lamps stand, and how far from the middle of World's End.
const BESIDE: f32 = 6.9;
const ROUND: f32 = RING - 1.05;
/// Where the last lamp stands, seen from there.
const LAST: f32 = 20.2;

/// Which way the Avenue runs, from the town to the sea.
pub fn way() -> Vec2 {
    let [a, b] = place::AVENUE;
    (b - a).normalize()
}
/// A place on the Avenue or beside it: metres from its head, and metres to the right of its middle for whoever
/// comes from the town.
pub fn on(along: f32, side: f32) -> Vec2 {
    place::AVENUE[0] + way() * along + way().perp() * side
}
/// A place at World's End. Angle 0 is out to sea, and angles run to the right from there.
pub fn round(angle: f32, r: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    on(END_ALONG + c * r, s * r)
}
/// How something is turned whose x runs along the Avenue; its front looks to the right.
pub fn along_it() -> f32 {
    let u = way();
    (-u.y).atan2(u.x)
}

/// Which of `World::avenue` are which.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    /// Along the Avenue from its head, left and right in turn.
    pub avenue: Range<usize>,
    /// The eight at World's End, and the last one.
    pub end: Range<usize>,
    pub last: usize,
    /// Along the road from Tollbridge to the head of the Avenue, left and right in turn, the first ones at
    /// the bridge. On Monday they come on from the far end.
    pub road: Range<usize>,
    /// How each of them stands. None is quite straight.
    pub stand: Vec<Inst>,
}

impl Rows {
    /// Which of the lamps it is, and which kind of head it has.
    fn kind(&self, i: usize) -> (usize, usize) {
        if i == self.last {
            return (0, 3);
        }
        if self.road.contains(&i) {
            return ((i * 7 + 2) % 3, 4);
        }
        // Three of them one remembers, the others one only thinks one has seen before.
        let k = match i {
            2 => 9,
            13 | 48 => 4,
            33 => 6,
            _ => [0usize, 1, 0, 3, 7, 2, 0, 5, 8, 0, 1, 3, 0][i * 5 % 13],
        };
        (k, lamps::HEAD[k])
    }
}

/// Where the lamps stand.
pub fn lamps() -> (Vec<Vec2>, Rows) {
    let mut all = vec![];
    for i in 0..PAIRS {
        all.extend([-BESIDE, BESIDE].map(|s| on((i as f32 + 0.5) * PIECE, s)));
    }
    let avenue = 0..all.len();
    all.extend((0..8).map(|i| round((i as f32 + 0.5) / 8.0 * TAU, ROUND)));
    let end = avenue.end..all.len();
    let last = all.len();
    all.push(round(0.0, LAST));
    // The road: from the far end of the bridge up to where the Avenue begins.
    let road = &paths()[1];
    let long: f32 = road.pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut m = 40.0;
    while m < long - 38.0 {
        let (q, d) = along_road(1, m);
        all.extend([-1.0f32, 1.0].map(|s| q + d.perp() * s * (road.half_width + 1.1)));
        m += ROAD_STEP;
    }
    let rows = Rows { avenue, end, last, road: last + 1..all.len(), stand: vec![] };
    (all, rows)
}

/// The flame of a lamp: where it burns, lean of the post and all. Good for `Hal::lamp`, too.
pub fn flame(w: &World, i: usize) -> Vec3 {
    let s = &w.rows.stand[i];
    Vec3::from(s.pos) + Quat::from_array(s.rot) * Vec3::Y * w.avenue[i].height
}

// ---------------------------------------------------------------------------- What changes

/// Draws every lamp the way it is right now. `wicks` says how brightly each burns, in the order of
/// `World::avenue`: 0 is out, 1 is as always, up to 1.4 in the moment it catches. Less than nothing is out, and
/// its glass is broken. Lamps that `wicks` does not know about are dark.
pub fn burn(w: &World, wicks: &[f32], list: &mut DrawList) {
    let (eye, time) = (list.view.pos, list.time);
    if eye.abs().max_element() > crate::terrain::WORLD * 0.5 {
        return;
    }
    let [whole, dark, broken] = ["lamp glass", "dark glass", "broken glass"].map(|n| (0..lamps::HEADS).map(|k| w.moving[numbered(n, k)]).collect::<Vec<_>>());
    let hook = w.moving["lamp hook"];
    // Fires change their drawing twelve times a second here.
    let beat = |i: usize, k: u32| hash01((time * 12.0) as i32, i as i32, k);
    for (i, q) in w.avenue.iter().enumerate() {
        let d = q.pos.distance(eye);
        let k = wicks.get(i).copied().unwrap_or(0.0);
        let (kind, head) = w.rows.kind(i);
        let stand = w.rows.stand[i];
        let lit = k > 0.02;
        list.props.push((if lit { &whole } else if k < 0.0 { &broken } else { &dark }[head], stand.glow(k.min(1.3) * (0.95 + 0.10 * beat(i, 3)))));
        if d < 60.0 && !w.rows.road.contains(&i) && i != w.rows.last && kind != 9 {
            // The hook swings in whatever wind there is, and goes on for a while when somebody has hit the post.
            let rot = Quat::from_array(stand.rot);
            let at = Vec3::from(stand.pos) + rot * v3(-lamps::BAR.1 + 0.03, lamps::BAR.0, 0.0);
            let loose = if k < 0.0 { 2.6 } else { 1.0 };
            let a = 0.10 * loose * ((time * 1.9 + i as f32 * 2.1).sin() + 0.4 * (time * 3.1 + i as f32).sin());
            list.props.push((hook, Inst::posed(at, rot * Quat::from_rotation_z(a) * Quat::from_rotation_x(a * 0.6), 1.0)));
        }
        if !lit {
            continue;
        }
        let at = flame(w, i);
        let burn = k * (0.955 + 0.09 * beat(i, 4));
        let last = i == w.rows.last;
        let road = w.rows.road.contains(&i);
        // On the road its circle is a promise. On the Avenue they stand close enough to need none.
        let (reach, power, edge) = if last { (19.0, 62.0, 0.0) } else if road { (12.0, 34.0, POOL) } else { (15.5, 40.0, 0.0) };
        list.wicks.push(Wick { burn, edge, size: if last { 0.19 } else if road { 0.09 } else { 0.12 }, ..Wick::new(at, reach, AMBER * power) });
        if d < 26.0 && !last {
            // Moths. They have nowhere else to go, either.
            for m in 0..2 {
                let (a, r) = (time * (1.7 + 0.6 * m as f32) + (i * 3 + m) as f32 * 1.9, 0.62 + 0.18 * (time * 2.3 + m as f32 * 2.0).sin());
                let p = at + v3(a.sin() * r, 0.10 + 0.30 * (time * 2.9 + i as f32 + m as f32 * 3.0).sin(), a.cos() * r);
                list.particles.push(Particle { pos: p.into(), size: 0.030, color: [1.5, 1.1, 0.6], kind: part::MOTE, seed: hash01(i as i32, m, 9), ..Default::default() });
            }
        }
    }
}

/// Puts a number on the board of the queue. While it changes, `turn` runs from 0 to 1 and the cards that are
/// different fall over from `was` to `now`.
pub fn serving(w: &World, was: u32, now: u32, turn: f32, list: &mut DrawList) {
    let at = w.spot("queue board");
    let rot = Quat::from_rotation_y(face(-xz(yaw_dir(at.yaw)) * -1.0));
    let old = |k: usize| (was as f32 / 10f32.powi(3 - k as i32)) as u32;
    let new = |k: usize| (now as f32 / 10f32.powi(3 - k as i32)) as u32;
    for (k, x) in queue::CARDS.into_iter().enumerate() {
        // One after the other, from the right.
        let t = saturate(turn * 2.2 - (3 - k) as f32 * 0.4);
        let changes = old(k) != new(k) && (old(k) % 10 != new(k) % 10 || old(k) == 0 || new(k) == 0);
        let n = if changes && t < 0.5 { old(k) } else { new(k) };
        if n == 0 && k < 3 {
            continue;
        }
        let tip = if changes { (t * PI).sin() * 1.5 * if t < 0.5 { 1.0 } else { -1.0 } } else { 0.0 };
        let p = at.pos + rot * v3(x, queue::CARD_Y, 0.046);
        list.props.push((w.moving[numbered("digit", (n % 10) as usize)], Inst::posed(p, rot * Quat::from_rotation_x(tip), queue::FIGURE)));
    }
    if (if turn < 0.5 { was } else { now }) >= 1000 {
        let p = at.pos + rot * v3((queue::CARDS[0] + queue::CARDS[1]) * 0.5 + 0.02, queue::CARD_Y - 0.02, 0.040);
        list.props.push((w.moving["digit comma"], Inst::posed(p, rot, queue::FIGURE)));
    }
}

/// Lights the lanterns of the first `n` of those who came: see `World::far_lights`. A part of one is somebody
/// who is just lighting his.
pub fn gather(w: &World, n: f32, list: &mut DrawList) {
    let time = list.time;
    for (i, p) in w.far_lights.iter().enumerate().take(n.ceil().max(0.0) as usize) {
        let burn = saturate(n - i as f32) * (0.94 + 0.12 * hash01((time * 12.0) as i32, i as i32, 6));
        // Nobody can hold still for that long.
        let sway = v3((time * 0.7 + i as f32).sin(), 0.5 * (time * 1.1 + i as f32 * 1.7).sin(), (time * 0.6 + i as f32 * 2.3).cos()) * 0.05;
        list.wicks.push(Wick { burn, size: 0.05, ..Wick::new(*p + sway, 4.4, AMBER * 5.0) });
    }
}

// ---------------------------------------------------------------------------- Building it

/// A model that has more than one level of detail, under a name by which the game finds it.
fn moving(p: &mut Placer, name: &'static str, m: Model) {
    let k = p.lib.add(m);
    p.w.moving.insert(name, k);
}
fn put(p: &mut Placer, m: u16, q: Vec2, yaw: f32) -> Vec3 {
    let g = p.ground(q);
    p.lib.place(m, Inst::new(g, yaw, 1.0));
    g
}
/// Puts something on the stones, which lie a little higher than the ground.
fn on_stones(p: &mut Placer, m: u16, q: Vec2, yaw: f32) -> Vec3 {
    let g = v3(q.x, AVENUE_Y + stones::TOP, q.y);
    p.lib.place(m, Inst::new(g, yaw, 1.0));
    g
}

pub(crate) fn build(p: &mut Placer) {
    lay_stones(p);
    stand_lamps(p);
    end(p);
    gardens(p);
    seats_and_things(p);
    line_up(p);
    people(p);
}

fn lay_stones(p: &mut Placer) {
    let yaw = along_it();
    let y = AVENUE_Y;
    let v = |q: Vec2, up: f32| v3(q.x, y + up, q.y);
    let pieces = ["road a", "road b", "road c", "road d", "road e"].map(|n| (n, n.as_bytes()[5] as u64)).map(|(n, s)| p.lib.add(stones::piece(n, s, None)));
    for i in 0..PAIRS {
        p.lib.place(pieces[i * 3 % 5], Inst::new(v(on(i as f32 * PIECE, 0.0), 0.0), yaw, 1.0));
    }
    let from = PAIRS as f32 * PIECE;
    let mouth = p.lib.add(stones::piece("road mouth", 7, Some(v2(END_ALONG - from, 0.0))));
    p.lib.place(mouth, Inst::new(v(on(from, 0.0), 0.0), yaw, 1.0));
    let head = p.model("road head", stones::threshold(), 300.0);
    p.lib.place(head, Inst::new(v(on(0.0, 0.0), 0.0), yaw, 1.0));

    let middle = v(on(END_ALONG, 0.0), 0.0);
    let wedges = [p.lib.add(stones::wedge("end a", 41)), p.lib.add(stones::wedge("end b", 42)), p.lib.add(stones::wedge("end c", 43))];
    for i in 0..8 {
        p.lib.place(wedges[i % 3], Inst::new(middle, yaw - i as f32 / 8.0 * TAU, 1.0));
    }
    let heart = p.model("end heart", stones::heart(), 300.0);
    p.lib.place(heart, Inst::new(middle, yaw, 1.0));
    let ring = p.lib.add(stones::ring());
    p.lib.place(ring, Inst::new(middle, yaw, 1.0));

    // What feet feel: the stones lie a hand's breadth of nothing above the ground, and the kerb is a step.
    let mut strip = |a: Vec2, b: Vec2, half: f32, up: f32| p.w.decks.push(Deck { a: v(a, up), b: v(b, up), half, rise: 0.0 });
    let close = END_ALONG - (stones::RING_OUT * stones::RING_OUT - stones::KERB * stones::KERB).sqrt();
    strip(on(-0.4, 0.0), on(close, 0.0), stones::KERB, stones::TOP);
    for s in [-1.0f32, 1.0] {
        let z = s * (stones::KERB + stones::KERB_OUT) * 0.5;
        strip(on(0.0, z), on(close, z), (stones::KERB_OUT - stones::KERB) * 0.5, stones::KERB_UP);
    }
    let n = 9;
    let wide = RING * 2.0 / n as f32;
    for i in 0..n {
        let z = (i as f32 + 0.5) * wide - RING;
        let far = z.abs() + wide * 0.5;
        let half = (RING * RING - far * far).max(9.0).sqrt();
        strip(on(END_ALONG - half, z), on(END_ALONG + half, z), wide * 0.5, stones::TOP);
    }
    let n = 40;
    let r = (RING + stones::RING_OUT) * 0.5;
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        let m = wrap_angle((a + b) * 0.5);
        let open = m.abs() < 0.16 || (m.abs() > PI * 0.5 && (m.sin() * r).abs() < stones::KERB) || (m > GAP.0 - 0.04 && m < GAP.1 + 0.04);
        if !open {
            strip(round(a, r), round(b, r), 0.235, stones::KERB_UP);
        }
    }

    // How far it still is. The last one stands where the land ends.
    for n in 0..10usize {
        let m = p.model(numbered("milestone", n), stones::milestone(n), 170.0);
        let (q, to) = if n == 0 { (round(0.205, 23.2), round(PI, 5.0)) } else { (on(31.0 + (9 - n) as f32 * 54.0, 8.92), on(0.0, 6.0)) };
        let g = put(p, m, q, face(to - q));
        p.post(g, 0.26, 1.0);
    }
}

fn stand_lamps(p: &mut Placer) {
    let (at, mut rows) = lamps();
    let kinds: Vec<u16> = (0..lamps::KINDS).map(|k| p.lib.add(lamps::post(k))).collect();
    let small: Vec<u16> = (0..3).map(|k| p.lib.add(lamps::road_post(k))).collect();
    let last = p.lib.add(lamps::last_post());
    for k in 0..lamps::HEADS {
        moving(p, numbered("lamp glass", k), lamps::glass(k));
        moving(p, numbered("dark glass", k), lamps::dark(k));
        p.moving(numbered("broken glass", k), lamps::shards(k), 90.0);
    }
    p.moving("lamp hook", lamps::hook(), 60.0);
    for (k, c) in "0123456789".chars().enumerate() {
        p.moving(numbered("digit", k), lamps::digit(c), 90.0);
    }
    p.moving("digit comma", lamps::digit(','), 90.0);
    let plate = p.model("lamp plate", lamps::plate(), 30.0);
    let mut r = Rng::new(14);
    for (i, q) in at.iter().enumerate() {
        let road = rows.road.contains(&i);
        let g = if road { p.ground(*q) } else { v3(q.x, AVENUE_Y + stones::TOP, q.y) };
        // On the Avenue the fronts look at whoever comes from the town, at World's End into the middle.
        let to = if rows.avenue.contains(&i) { -way() } else if road { place::TOLLBRIDGE - *q } else { on(END_ALONG, 0.0) - *q };
        let lean = if i == rows.last { 0.004 } else if road { 0.030 } else { 0.011 };
        let (kind, _) = rows.kind(i);
        let tip = if kind == 7 && !road { v2(0.0, 0.045) } else { v2(r.s(), r.s()) * lean };
        let rot = turn(face(to) + r.s() * if i == rows.last { 0.0 } else { 0.07 }) * Quat::from_rotation_x(tip.x) * Quat::from_rotation_z(tip.y);
        let inst = Inst::posed(g, rot, 1.0);
        p.lib.place(if i == rows.last { last } else if road { small[kind] } else { kinds[kind] }, inst.tint(r.range(0.90, 1.10)));
        rows.stand.push(inst);
        let height = if i == rows.last { LAST_BURNS } else if road { ROAD_BURNS } else { BURNS };
        let radius = if i == rows.last { 1.22 } else if road { 0.20 } else { 0.34 };
        p.post(g, radius, 3.0);
        p.w.avenue.push(Post { pos: g, radius, height });
        if !road && i != rows.last {
            // They have numbers, and the numbers have been painted over once or twice.
            let at = |x: f32, z: f32| g + rot * v3(x, 1.40, z);
            p.lib.place(plate, Inst::posed(at(0.0, 0.092), rot, 1.0));
            let text = (i + 1).to_string();
            for (k, c) in text.chars().enumerate() {
                let x = (k as f32 - (text.len() - 1) as f32 * 0.5) * 0.068;
                let m = p.w.moving[numbered("digit", c as usize - '0' as usize)];
                p.lib.place(m, Inst::posed(at(x, 0.101), rot, 0.082));
            }
        }
    }
    p.w.rows = rows;
}

/// World's End beyond its kerb: the bridge, what is left of it out at sea, a wall for people who lean, clouds.
fn end(p: &mut Placer) {
    let yaw = along_it();
    let middle = on(END_ALONG, 0.0);
    let v = |q: Vec2, y: f32| v3(q.x, y, q.y);
    let bridge = p.lib.add(stones::bridge());
    p.lib.place(bridge, Inst::new(v(middle, AVENUE_Y), yaw, 1.0));
    p.w.decks.push(Deck { a: v(round(0.0, RING), AVENUE_Y + stones::TOP), b: v(round(0.0, stones::BROKEN), AVENUE_Y + stones::TOP), half: stones::SPAN - 0.2, rise: 0.0 });
    let long = (stones::BROKEN - 23.0) * 0.5;
    for s in [-1.0f32, 1.0] {
        let c = on(END_ALONG + 23.0 + long, s * stones::SPAN);
        p.wall(c, v2(long + 0.4, 0.24), yaw, AVENUE_Y - 3.0, AVENUE_Y + 1.4);
    }
    // Nobody takes the last step.
    p.wall(on(END_ALONG + stones::BROKEN + 0.3, 0.0), v2(0.9, stones::SPAN), yaw, AVENUE_Y - 3.0, AVENUE_Y + 1.8);

    // Piers without a road, in one line with it, fewer and fewer stones on each.
    let deep = AVENUE_Y - SEA;
    let left: [(f32, [f32; 2]); 9] = [(-0.2, [5.2, 8.2]), (-0.9, [9.6, 2.8]), (-4.6, [0.0, 4.2]), (-1.6, [3.0, 0.0]), (-12.0, [0.0, 0.0]), (-5.5, [2.2, 1.6]), (-17.0, [0.0, 0.0]), (-10.5, [0.0, 0.0]), (-22.0, [0.0, 0.0])];
    for (i, (head, arms)) in left.into_iter().enumerate() {
        let m = p.lib.add(stones::pier("lost pier", deep, head, arms, 80 + i as u64));
        let tip = Quat::from_rotation_z([0.0f32, 0.0, 0.03, -0.02, 0.05, -0.04, 0.09, 0.06, 0.12][i]) * Quat::from_rotation_x([0.0f32, 0.0, 0.0, 0.03, -0.04, 0.05, 0.04, -0.07, 0.05][i]);
        let q = on(END_ALONG + 65.2 + 30.0 * i as f32, 0.0);
        p.lib.place(m, Inst::posed(v(q, AVENUE_Y), turn(yaw) * tip, 1.0));
    }

    let wall = p.lib.add(garden::parapet(5));
    let other = p.lib.add(garden::parapet(6));
    let mut r = Rng::new(55);
    let step = garden::PARAPET / 29.3;
    for s in [-1.0f32, 1.0] {
        for i in 0..20 {
            let a = s * (0.20 + (i as f32 + 0.5) * step);
            if a.abs() > 2.62 || r.chance(0.30) {
                continue;
            }
            let q = round(a, 29.3);
            // Along the edge, its front to the middle.
            let g = put(p, if r.chance(0.5) { wall } else { other }, q, face(middle - q));
            p.wall(q, v2(garden::PARAPET * 0.5, 0.30), face(middle - q), g.y - 1.0, g.y + 0.9);
        }
    }

    // Other places have a garden below them. Here there are clouds.
    let banks = [p.lib.add(stones::cloud("cloud bank", 1)), p.lib.add(stones::cloud("cloud bank", 2)), p.lib.add(stones::cloud("cloud bank", 3))];
    for i in 0..64 {
        let a = r.range(-1.75, 1.75);
        let far = 56.0 + 330.0 * r.f().powf(1.5);
        let q = round(a, far);
        // The sun needs a road across the sea.
        let aside = (a.sin() * far).abs();
        if aside < 13.0 + far * 0.07 {
            continue;
        }
        let y = lerp(-20.0, -7.0, smoothstep(60.0, 230.0, far)) + r.s() * 4.0;
        let size = lerp(0.9, 2.5, smoothstep(60.0, 300.0, far)) * r.range(0.8, 1.25);
        p.lib.place(banks[i % 3], Inst::new(v(q, y), r.f() * TAU, size).tint(r.range(0.94, 1.04)));
    }
}

fn gardens(p: &mut Placer) {
    use garden::Wall;
    let yaw = along_it();
    let mut r = Rng::new(204);
    let trees = [
        p.lib.add(garden::cypress("cypress", 11.6, 1.12, 1.0, 1)),
        p.lib.add(garden::cypress("cypress", 10.2, 1.04, 1.0, 2)),
        p.lib.add(garden::cypress("cypress", 12.8, 1.20, 1.0, 3)),
        p.lib.add(garden::cypress("cypress", 11.8, 1.16, 0.66, 4)),
        p.lib.add(garden::cypress("cypress", 5.2, 0.66, 1.0, 5)),
    ];
    // They stand where the light of one lamp ends and that of the next has not begun.
    for i in 1..=PAIRS {
        for s in [-1.0f32, 1.0] {
            let q = on(i as f32 * PIECE + r.s() * 0.5, s * (13.5 + 0.5 * r.s()));
            let k = if r.chance(0.07) { 4 } else if r.chance(0.08) { 3 } else { r.below(3) };
            if i > 1 && r.chance(0.05) {
                continue;
            }
            let g = p.ground(q);
            p.lib.place(trees[k], Inst::posed(g - Vec3::Y * 0.1, Quat::from_rotation_z(r.s() * 0.02) * Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.02), r.range(0.88, 1.10)).tint(r.range(0.85, 1.15)));
            p.post(g, 0.34, 3.0);
        }
    }

    // To the right the gardens, behind walls that would hold back nobody.
    let whole = [p.lib.add(garden::wall(Wall::Whole, 1)), p.lib.add(garden::wall(Wall::Whole, 2)), p.lib.add(garden::wall(Wall::Whole, 3))];
    let fallen = [p.lib.add(garden::wall(Wall::Fallen, 4)), p.lib.add(garden::wall(Wall::Fallen, 5))];
    let gate = p.lib.add(garden::wall(Wall::Gate, 6));
    let door = p.lib.add(garden::wall(Wall::Door, 7));
    let green: Vec<u16> = garden::shrubs().into_iter().map(|m| p.lib.add(m)).collect();
    let thrift = p.lib.add(garden::thrift());
    let front = yaw + PI;
    let half = PIECE * 0.5;
    for i in 1..PAIRS - 1 {
        let hedge = matches!(i, 7 | 20 | 29);
        let q = on((i + 1) as f32 * PIECE, WALL_AT);
        let g = v3(q.x, VERGE, q.y);
        if !hedge {
            // Turned round, so that the front looks at the road: its x runs back to the town.
            let m = match i {
                DOOR_AT => door,
                3 | 9 | 16 | 22 | 28 => gate,
                5 | 14 | 19 | 26 | 31 => fallen[i % 2],
                _ => whole[i % 3],
            };
            p.lib.place(m, Inst::new(g, front, 1.0));
            let mut solid = |x0: f32, x1: f32, up: f32| p.wall(on((i + 1) as f32 * PIECE - (x0 + x1) * 0.5, WALL_AT), v2((x1 - x0) * 0.5, garden::THICK + 0.05), yaw, VERGE - 1.0, VERGE + up);
            match i {
                DOOR_AT => {
                    solid(0.0, PIECE, garden::WALL_UP);
                    solid(4.4, 9.6, 2.7);
                }
                3 | 9 | 16 | 22 | 28 => {
                    solid(0.0, garden::GATE.0, garden::WALL_UP);
                    solid(garden::GATE.1, PIECE, garden::WALL_UP);
                }
                5 | 14 | 19 | 26 | 31 => {
                    solid(0.0, 5.0, garden::WALL_UP);
                    solid(9.6, PIECE, garden::WALL_UP);
                }
                _ => solid(0.0, PIECE, garden::WALL_UP),
            }
        }
        // What has climbed over it since.
        let mut grow = |k: usize, along: f32, side: f32, s: f32, r: &mut Rng| {
            let q = on(i as f32 * PIECE + along, side);
            let g = p.ground(q);
            p.lib.place(green[k], Inst::new(g - Vec3::Y * 0.05, r.f() * TAU, s).tint(r.range(0.72, 1.0)));
        };
        if hedge {
            for k in 0..4 {
                grow(0, (k as f32 + 0.5) * PIECE / 4.0, WALL_AT + r.s() * 0.2, r.range(0.95, 1.25), &mut r);
            }
        }
        for _ in 0..3 {
            let k = [0usize, 1, 2, 1, 2][r.below(5)];
            let along = r.range(0.6, PIECE - 0.6);
            if i == DOOR_AT && (along - half).abs() < 2.6 {
                continue;
            }
            let side = if r.chance(0.35) { WALL_AT - r.range(0.45, 0.7) } else { WALL_AT + r.range(0.6, 4.2) };
            let s = r.range(0.75, 1.30);
            grow(k, along, side, s, &mut r);
        }
        // To the left there is less to hide.
        for _ in 0..2 {
            let (along, side, s) = (r.range(0.0, PIECE), -r.range(13.6, 16.4), r.range(0.8, 1.35));
            grow([0usize, 1, 2, 3][r.below(4)], along, side, s, &mut r);
        }
    }
    for _ in 0..260 {
        let side = r.range(8.9, 11.0) * if r.chance(0.5) { 1.0 } else { -1.0 };
        let q = on(r.range(18.0, 470.0), side);
        let g = p.ground(q);
        p.lib.place(thrift, Inst::new(g, r.f() * TAU, r.range(0.8, 1.5)));
    }
    for _ in 0..150 {
        let a = r.range(-2.7, 2.7);
        let q = round(a, r.range(22.9, 29.0));
        if a.abs() > 0.18 {
            let g = p.ground(q);
            p.lib.place(thrift, Inst::new(g, r.f() * TAU, r.range(0.8, 1.5)));
        }
    }
    for (a, d, s) in [(0.62f32, 27.9f32, 0.9f32), (1.55, 28.2, 1.1), (2.30, 27.6, 1.0), (-0.55, 28.0, 1.0), (-1.05, 27.8, 0.8), (-1.90, 28.2, 1.15), (-2.45, 27.4, 0.9)] {
        let g = p.ground(round(a, d));
        p.lib.place(green[3], Inst::new(g - Vec3::Y * 0.05, a * 3.0, s));
    }

    // To the left the canal. The water has gone home, too.
    let beds = [p.lib.add(garden::canal(1, false)), p.lib.add(garden::canal(2, false)), p.lib.add(garden::canal(3, true))];
    let bridge = p.model("footbridge", garden::footbridge(), 150.0);
    let boat = p.model("stranded boat", garden::boat(), 170.0);
    for i in 3..29 {
        let q = on(i as f32 * PIECE, -CANAL_AT);
        p.lib.place(beds[if i % 7 == 4 { 2 } else { i % 2 }], Inst::new(v3(q.x, VERGE, q.y), yaw, 1.0));
        let crossed = matches!(i, 6 | 13 | 21 | 27);
        if crossed {
            let q = on((i as f32 + 0.5) * PIECE + 3.2, -CANAL_AT);
            p.lib.place(bridge, Inst::new(v3(q.x, VERGE, q.y), yaw, 1.0));
        }
        for s in [-1.0f32, 1.0] {
            let side = -CANAL_AT + s * (garden::CANAL * 0.5 + 0.19);
            let mut rim = |a: f32, b: f32| p.wall(on(i as f32 * PIECE + (a + b) * 0.5, side), v2((b - a) * 0.5, 0.20), yaw, VERGE - 1.0, VERGE + garden::RIM);
            if crossed {
                rim(0.0, half + 2.5);
                rim(half + 3.9, PIECE);
            } else {
                rim(0.0, PIECE);
            }
        }
    }
    let q = on(17.4 * PIECE, -CANAL_AT);
    p.lib.place(boat, Inst::posed(v3(q.x, VERGE + 0.10, q.y), turn(yaw + 0.10) * Quat::from_rotation_x(0.16), 1.0));
}

/// The ground beside the kerb, the walls of the gardens, the middle of the canal, and the piece of wall with a door.
const VERGE: f32 = crate::terrain::VERGE_Y;
const WALL_AT: f32 = 11.3;
const CANAL_AT: f32 = 11.6;
const DOOR_AT: usize = 12;

fn seats_and_things(p: &mut Placer) {
    let yaw = along_it();
    // Two small houses beside the head of the Avenue. He keeps his lamps in the left one. In the right one
    // somebody has left a light on.
    let lodges = [p.lib.add(things::lodge(false)), p.lib.add(things::lodge(true))];
    for (k, s) in [(0usize, -1.0f32), (1, 1.0)] {
        let q = on(3.6, s * 12.3);
        let g = p.ground(q);
        let front = if s < 0.0 { yaw } else { yaw + PI };
        p.lib.place(lodges[k], Inst::new(g - Vec3::Y * 0.05, front, 1.0));
        p.wall(q, v2(1.86, 1.86), yaw, g.y - 1.0, g.y + 4.5);
        p.spot(["lodge lamps", "lodge home"][k], on(3.6, s * 9.7), q);
        if k == 1 {
            p.w.smoke.push(g + turn(front) * v3(-0.95, 4.95, -0.75));
        }
    }
    let bench = p.model("workshop", things::workshop(), 60.0);
    let g = put(p, bench, on(8.0, -11.2), yaw);
    p.wall(xz(g), v2(1.0, 0.4), yaw, g.y - 1.0, g.y + 0.9);
    // By the door of the other: shoes, a saucer, a pot with two umbrellas.
    let door = |x: f32, z: f32| on(3.6 - x, 12.3 - z);
    let shoes = p.model("two pairs of shoes", things::shoes(), 40.0);
    put(p, shoes, door(1.55, 2.02), yaw + PI);
    let saucer = p.model("saucer", things::saucer(), 24.0);
    let g = put(p, saucer, door(-0.30, 2.30), yaw);
    p.w.spots.insert("saucer", crate::world::Spot { pos: g, yaw: yaw + PI });
    let pot = p.model("umbrella pot", things::umbrellas(), 45.0);

    let bench = p.model("park bench", things::bench(false), 120.0);
    let mut n = 0;
    let mut sit = |p: &mut Placer, m: u16, name: &'static str, q: Vec2, to: Vec2| {
        let g = on_stones(p, m, q, face(to - q));
        p.wall(q, v2(0.88, 0.30), face(to - q), g.y - 1.0, g.y + 0.5);
        let seat = q + (to - q).normalize() * 0.10;
        p.spot(name, seat, to);
        p.w.spots.get_mut(name).expect("just put down").pos.y = g.y;
    };
    for (k, s) in [(5usize, 1.0f32), (11, -1.0), (18, 1.0), (24, -1.0), (30, 1.0)] {
        n += 1;
        sit(p, bench, numbered("bench", n), on(k as f32 * PIECE, s * 7.38), on(k as f32 * PIECE, 0.0));
    }
    // One stands apart, by the last lamp, and looks out to where a bridge used to come from.
    let hers = p.model("the bench", things::bench(true), 120.0);
    let a = 0.37;
    sit(p, hers, "bench end", round(a, 19.6), round(a * 0.35, 60.0));
    let g = on_stones(p, pot, round(a + 0.062, 19.75), yaw);
    p.post(g, 0.16, 0.5);
    // Beside it lies a doorstep without a door, as wide as he is.
    let step = p.model("doorstep", doorstep(), 120.0);
    let q = round(a + 0.150, 19.3);
    on_stones(p, step, q, face(round(a * 0.35, 60.0) - q));
    let d = (round(a * 0.35, 60.0) - q).normalize().perp() * 0.95;
    p.w.decks.push(Deck { a: v3(q.x - d.x, AVENUE_Y + 0.18, q.y - d.y), b: v3(q.x + d.x, AVENUE_Y + 0.18, q.y + d.y), half: 0.42, rise: 0.0 });
    p.spot("hal seat", q + (round(a * 0.35, 60.0) - q).normalize() * 0.55, round(a * 0.35, 60.0));

    let post = p.model("letter box", things::letter_box(), 110.0);
    let g = on_stones(p, post, on(PIECE + 0.6, -7.28), yaw);
    p.post(g, 0.28, 1.4);
    p.spot("letter box", on(PIECE + 0.6, -6.3), on(PIECE + 0.6, -8.0));

    // A door that leads nowhere, and a chair for whoever would like to wait there.
    let chair = p.model("kitchen chair", things::chair(), 60.0);
    let at = |x: f32, z: f32| on((DOOR_AT + 1) as f32 * PIECE - x, WALL_AT - z);
    let g = put(p, chair, at(garden::DOOR + 1.12, 0.52), yaw + PI + 0.22);
    p.post(g, 0.24, 0.9);
    p.spot("chair", at(garden::DOOR + 1.12, 0.62), at(garden::DOOR + 0.9, 3.0));
    p.spot("nowhere", at(garden::DOOR, 0.95), at(garden::DOOR, 0.0));
    let saucer_two = at(garden::DOOR - 0.75, 0.55);
    put(p, saucer, saucer_two, yaw);
    // And gloves on a wall. The other things one finds by looking over it.
    let gloves = p.model("gloves", things::gloves(), 26.0);
    let q = on(8.0 * PIECE + 5.0, WALL_AT - 0.03);
    let on_top = v3(q.x, VERGE + garden::WALL_UP + 0.125, q.y);
    p.lib.place(gloves, Inst::new(on_top, yaw + PI + 0.3, 1.0));
    p.w.spots.insert("gloves", crate::world::Spot { pos: on_top, yaw });
    let table = p.model("table for two", things::table(), 70.0);
    let q = on(9.0 * PIECE + 6.4, 14.4);
    let g = put(p, table, q, yaw);
    p.post(g, 0.42, 0.7);
    for s in [-1.0f32, 1.0] {
        let c = q + way() * s * 0.72;
        put(p, chair, c, face(q - c));
    }
    let hives = p.model("beehives", things::hives(), 90.0);
    put(p, hives, on(22.0 * PIECE + 4.6, 14.6), yaw + PI);
    let line = p.lib.add(things::washing());
    put(p, line, on(16.0 * PIECE + 6.0, 14.9), yaw + 0.10);
}

/// What is left of a house: the one stone everybody stepped on.
fn doorstep() -> Mesh {
    let mut b = crate::mesh::Builder::new();
    b.with(bare(0xded5c4));
    b.cube(v3(0.0, 0.055, 0.0), v3(0.95, 0.095, 0.42), 0.035);
    b.with(bare(0xeee5d4));
    // Hollow from use: two feet wide, and paler.
    b.at(v3(0.0, 0.1506, 0.05), Quat::IDENTITY);
    b.facet(&(0..16).map(|k| k as f32 / 16.0 * TAU).map(|a| v3(a.cos() * 0.52, 0.0, -a.sin() * 0.26)).collect::<Vec<_>>(), Vec3::Y);
    b.pop();
    b.finish()
}

/// The queue by day. See `queue 1..20` in the named spots for where people stand in it.
fn line_up(p: &mut Placer) {
    let yaw = along_it();
    let gate = v2(55.0, 34.0);
    let ropes = p.model("queue ropes", queue::ropes(), 140.0);
    put(p, ropes, on(0.0, 0.0), yaw);
    let board = p.model("queue board", queue::board(), 220.0);
    let q = on(-3.4, 7.6);
    let to = q + (gate - q).normalize() + way().perp() * -0.35;
    let g = put(p, board, q, face(to - q));
    p.wall(q, v2(1.05, 0.12), face(to - q), g.y - 1.0, g.y + 2.6);
    p.spot("queue board", q, to);
    let soup = p.model("soup cart", queue::soup(), 200.0);
    let q = on(-15.0, 11.6);
    let g = put(p, soup, q, face(on(-15.0, 0.0) - q));
    p.wall(q, v2(1.3, 0.62), yaw, g.y - 1.0, g.y + 1.6);
    p.w.smoke.push(g + turn(face(on(-15.0, 0.0) - q)) * v3(0.46, 1.34, 0.08));
    p.spot("soup", on(-15.0, 12.5), on(-15.0, 0.0));
    let desk = p.model("ticket desk", queue::desk(), 90.0);
    let q = on(-12.4, -6.6);
    let g = put(p, desk, q, face(gate - q));
    p.wall(q, v2(0.55, 0.34), face(gate - q), g.y - 1.0, g.y + 0.9);
    let back = (q - gate).normalize();
    p.spot("queue desk", q + back * 0.62, gate);
    let seats: Vec<u16> = (0..3).map(|k| p.model("folding chair", queue::seat(k), 90.0)).collect();
    // Beside whoever has been here for more than a day. They look the way the queue goes.
    for (i, (row, k)) in [(0usize, 2.45f32), (0, 4.5), (1, 5.5), (1, 3.5), (1, 1.5), (1, 0.45), (2, 0.5), (2, 1.5), (2, 3.5), (2, 5.5)].into_iter().enumerate() {
        let s = -5.0 + 1.55 * k;
        let q = on(-4.0 - 2.2 * row as f32 + 0.72, s);
        let ahead = if row % 2 == 0 { -1.0f32 } else { 1.0 };
        put(p, seats[i % 3], q, face(way().perp() * ahead + way() * 0.25 * (i as f32).sin()));
    }
    let bags: Vec<u16> = (0..3).map(|k| p.model("queue things", queue::camp(k), 60.0)).collect();
    for (k, along, side, a) in [(0usize, -4.5f32, 1.35f32, 0.3f32), (1, -5.65, 3.0, 1.0), (2, -7.0, -2.8, 0.2), (0, -8.95, -3.0, 2.0), (1, -8.9, 0.7, 0.4), (1, -10.4, 4.3, 0.0), (2, -11.0, 2.2, 0.8)] {
        put(p, bags[k], on(along, side), yaw + a);
    }
}

/// Sixty places for people with faces, and six hundred for lights. All of them stand beyond the kerb or well
/// behind, so that nobody is in the way.
fn people(p: &mut Placer) {
    let middle = on(END_ALONG, 0.0);
    let mut r = Rng::new(4113);
    let mut all: Vec<(Vec2, Vec2)> = vec![];
    // In loose groups, the way people come: whoever is first stands where the Avenue opens, right and left in turn.
    let groups: [(f32, usize); 12] = [(2.47, 4), (-2.44, 4), (2.08, 3), (-2.02, 4), (1.68, 4), (-1.62, 3), (1.24, 3), (-0.88, 4), (0.84, 3), (-0.52, 3), (0.56, 2), (-0.30, 3)];
    for (a, n) in groups {
        for k in 0..n {
            let row = k % 2;
            let a = a + (k as f32 - (n - 1) as f32 * 0.5) * 0.036 + r.s() * 0.006;
            all.push((round(a, 23.4 + 1.05 * row as f32 + r.s() * 0.22), middle + v2(r.s(), r.s()) * 3.0));
        }
    }
    for (along, side, n) in [(459.0f32, 9.7f32, 4usize), (452.0, -9.6, 4), (440.0, 9.6, 3), (431.0, -9.7, 3), (418.0, 9.7, 3), (404.0, -9.6, 3)] {
        for k in 0..n {
            let q = on(along - k as f32 * 0.95 + r.s() * 0.12, side + side.signum() * (0.62 * (k % 2) as f32 + r.s() * 0.10));
            all.push((q, on(along + 22.0, 0.0)));
        }
    }
    assert!(all.len() == 60, "sixty with faces, and not {}", all.len());
    for (i, (q, to)) in all.into_iter().enumerate() {
        p.spot(numbered("crowd", i + 1), q, to);
    }
    // Behind them only lights: along both sides of the Avenue and down its edges, back to the town, through the
    // gate, and there still more. The middle stays free.
    let mut lights = vec![];
    while lights.len() < 600 {
        let t = lights.len() as f32 / 600.0;
        let along = lerp(448.0, -44.0, t.powf(1.15)) + r.s() * 16.0;
        let c = if along < -8.0 { r.s() * lerp(9.0, 5.0, saturate(-along / 40.0)) } else if r.chance(0.62) { r.range(3.4, 7.2) * if r.chance(0.5) { 1.0 } else { -1.0 } } else { r.range(8.8, 10.2) * if r.chance(0.5) { 1.0 } else { -1.0 } };
        for _ in 0..1 + r.below(4) {
            let q = on(along + r.s() * 1.3, c + r.s() * 0.8);
            if lights.len() < 600 {
                lights.push(p.ground(q) + Vec3::Y * r.range(1.0, 1.75));
            }
        }
    }
    p.w.far_lights = lights;
    // Where one looks at all of it from, and where the shabby ending is.
    p.spot("worlds end", round(PI, 13.0), round(0.0, 20.0));
    p.spot("last lamp", round(0.0, LAST - 2.6), round(0.0, 40.0));
    p.spot("hal", round(0.0, 15.6), round(PI, 20.0));
    p.spot("avenue head", on(6.0, 0.0), middle);
    p.spot("avenue mid", on(235.0, 0.0), middle);
    p.spot("kerb gap", round((GAP.0 + GAP.1) * 0.5, RING - 1.4), round((GAP.0 + GAP.1) * 0.5, 30.0));
    p.spot("bridge end", round(0.0, stones::BROKEN - 2.4), round(0.0, 90.0));
    p.w.spots.get_mut("bridge end").expect("just put down").pos.y = AVENUE_Y + stones::TOP;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Library;
    use crate::terrain::Terrain;

    fn world() -> (World, Library) {
        let mut lib = Library::default();
        let w = World::build(Terrain::generate(), &mut lib);
        (w, lib)
    }

    /// One test, because the land takes a while to make.
    #[test]
    fn the_avenue_holds_what_it_promises() {
        let (w, lib) = world();
        // Every lamp is where he can reach it, and stands on his side of the kerb.
        assert_eq!(w.rows.avenue.len(), PAIRS * 2);
        assert_eq!(w.rows.stand.len(), w.avenue.len());
        for i in 0..w.avenue.len() {
            let up = flame(&w, i).y - w.avenue[i].pos.y;
            assert!((4.8..7.5).contains(&up), "lamp {i} burns {up} m up");
        }
        for i in w.rows.avenue.clone() {
            let (along, off) = super::super::ground::on_avenue(xz(w.avenue[i].pos));
            assert!(off.abs() < stones::KERB && (0.0..474.0).contains(&along), "lamp {i} at {along}, {off}");
        }
        // The arena is free, and so is the middle of the road that leads there.
        for i in 0..400 {
            let a = i as f32 * 2.39996;
            let q = round(a, (i as f32 / 400.0).sqrt() * 17.8);
            let at = v3(q.x, w.floor(v3(q.x, 10.0, q.y)), q.y);
            assert!(w.push_out(at, 0.45).distance(at) < 1e-3, "something stands at World's End, {q}");
            assert!((at.y - AVENUE_Y - stones::TOP).abs() < 0.02, "World's End is not level at {q}: {}", at.y);
        }
        for i in 0..470 {
            for side in [-5.6f32, 0.0, 5.6] {
                let q = on(i as f32, side);
                let at = v3(q.x, w.floor(v3(q.x, 10.0, q.y)), q.y);
                assert!(w.push_out(at, 0.45).distance(at) < 1e-3, "something stands on the Avenue at {i}, {side}");
            }
        }
        // Beyond the kerb it goes down, all the way round.
        for i in 0..72 {
            let a = (i as f32 - 36.0) * PI / 36.0;
            let q = round(a, 25.0);
            if (0.18..2.7).contains(&a.abs()) {
                let y = w.terrain.height(q.x, q.y);
                assert!((y - VERGE).abs() < 0.12, "the ground beyond the kerb is at {y} at angle {a}");
            }
        }
        // Everybody who comes on Friday has room to stand, and does not stand in the fight.
        let crowd: Vec<_> = (1..=60).map(|i| (i, w.spot(numbered("crowd", i)))).collect();
        for (i, s) in &crowd {
            let (along, off) = super::super::ground::on_avenue(xz(s.pos));
            let d = xz(s.pos).distance(on(END_ALONG, 0.0));
            assert!(d > stones::RING_OUT + 0.4 && (d < 28.0 || off.abs() > stones::KERB_OUT + 0.4), "crowd {i} is in the way: {along}, {off}");
            assert!(w.push_out(s.pos, 0.3).distance(s.pos) < 0.02, "crowd {i} stands in something at {along}, {off}");
            let near = crowd.iter().filter(|o| o.0 != *i).map(|o| o.1.pos.distance(s.pos)).fold(f32::MAX, f32::min);
            assert!(near > 0.62, "crowd {i} stands on somebody's foot: {near}");
        }
        assert_eq!(w.far_lights.len(), 600);
        // And all of it together is not too much.
        let names = ["road", "end ", "avenue lamp", "last lamp", "road lamp", "cypress", "garden", "dry canal", "wild hedge", "ivy", "rose", "thrift", "lost pier", "broken bridge", "cloud", "lodge", "queue", "folding", "bench", "salt"];
        let mut sum = 0;
        let mut each: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        for (m, _) in &lib.statics {
            let m = &lib.models[*m as usize];
            if names.iter().any(|n| m.name.contains(n)) {
                let t = m.lods[0].0.solid.tris() + m.lods[0].0.leafy.tris();
                sum += t;
                let e = each.entry(m.name).or_default();
                *e = (e.0 + 1, e.1 + t);
            }
        }
        each.iter().for_each(|(k, v)| println!("{k:16} {:4} placed, {:7} triangles", v.0, v.1));
        assert!(sum < 900_000, "{sum} triangles on the Avenue");
        println!("{sum} triangles");
    }
}
