//! What bodies fall apart into: ink, paper, wax, livery, coins. Five to twenty pieces, and never blood.
//!
//! All pieces of one body are one mesh with a joint for each of them, so a whole heap is one call. A
//! [`Burst`] throws them and lets every one fall like what it is made of: ink lands and stays where it
//! lands, paper takes its time, brass rings and rolls.
//!
//! ```text
//! let mut b = Burst::throw(Bits::of(kind)?, foot, tall, push, seed);
//! b.step(dt, &|p| ground);        // every frame, until b.gone()
//! b.draw(&stage, key, &mut list);
//! ```

use super::creases::paper_cut;
use super::folk::{brass, wax};
use super::paper::*;
use super::ushers;
use crate::beast::Kind;
use crate::body::*;
use crate::cast::Who;
use crate::doll::{Human, Look, Stage, BLOT, CREASE};
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, SIDE};
use crate::scene::{joint, DrawList};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

/// Which heap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bits {
    /// Fourteen drops, of the colour of the Blot with this number.
    Ink(u8),
    /// Twelve scraps of the page this Crease was; for Dogear whole pages, and the corner of an ear.
    Paper(u8),
    /// A puddle, ten clots, a wick.
    Wax,
    /// Two gloves, a lampshade, six buttons, three rags of velvet, two hooks.
    Livery,
    /// Eighteen coins, all of them somebody's toll.
    Coins,
    /// Not a heap: the thin line that the edge of a page leaves on an arm, and the drop that falls from
    /// it. See [`bleed`].
    Cut,
}

/// All of them by name.
pub const BITS: [(Bits, &str); 10] = [
    (Bits::Ink(0), "ink"),
    (Bits::Ink(1), "redink"),
    (Bits::Ink(2), "goldink"),
    (Bits::Paper(0), "ledger"),
    (Bits::Paper(1), "map"),
    (Bits::Paper(2), "pages"),
    (Bits::Wax, "wax"),
    (Bits::Livery, "livery"),
    (Bits::Coins, "coins"),
    (Bits::Cut, "cut"),
];

/// How something falls.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fall {
    /// Stays where it lands, and is flat from then on.
    Splat,
    /// From side to side, and it lies down on whichever side is up.
    Flutter,
    /// Off the ground again, twice or three times.
    Bounce,
    /// Is on the ground from the beginning and spreads.
    Spread,
}

impl Bits {
    /// What somebody falls apart into.
    pub fn of(kind: Kind) -> Option<Bits> {
        Some(match kind {
            Kind::Slime(i) if i >= BLOT => Bits::Ink(i - BLOT),
            Kind::Wolf(i) if i >= CREASE => Bits::Paper(i - CREASE),
            Kind::Person(Who::Wickling | Who::Snuffer) => Bits::Wax,
            Kind::Person(Who::Usher | Who::HeadUsher) => Bits::Livery,
            Kind::Giant(_) => Bits::Coins,
            _ => return None,
        })
    }
    fn falls(self) -> Vec<Fall> {
        match self {
            Bits::Ink(_) => vec![Fall::Splat; 14],
            Bits::Paper(_) => vec![Fall::Flutter; 12],
            Bits::Wax => [vec![Fall::Spread], vec![Fall::Splat; 10], vec![Fall::Bounce]].concat(),
            Bits::Livery => [vec![Fall::Bounce; 9], vec![Fall::Flutter; 3], vec![Fall::Bounce; 2]].concat(),
            Bits::Coins => vec![Fall::Bounce; 18],
            Bits::Cut => vec![],
        }
    }
}

// ---------------------------------------------------------------- Meshes

/// The mesh of a heap: every piece round the origin, lying as it will lie, on a joint of its own.
pub fn mesh(bits: Bits) -> SkinMesh {
    let mut out = SkinMesh::default();
    let mut add = |b: Builder, i: usize| out.append(b.finish().rigid(i as u8));
    match bits {
        Bits::Ink(k) => {
            let (body, shine) = (hex(super::blots::INKS[k as usize].0), Mat { emissive: 0.4, ..cloth(0xfbf4e4) });
            for i in 0..14 {
                let s = lerp(0.030, 0.095, hash01(i, 1, 71).powi(2));
                let mut b = Builder::new();
                b.with(Mat { emissive: 0.05, ..Mat::new(body, layer::NONE, 0.5) });
                b.push(Mat4::from_scale(Vec3::splat(s)));
                b.spun(&[(0.0, -0.95), (0.62, -0.72), (0.96, -0.10), (0.80, 0.50), (0.36, 1.00), (0.0, 1.45)], 9);
                b.with(shine);
                b.at(v3(-0.42, 0.42, -0.68), Quat::IDENTITY);
                b.blob(1, |d| d * v3(0.15, 0.26, 0.10));
                b.pop();
                b.pop();
                add(b, i as usize);
            }
        }
        Bits::Wax => {
            // What is left of the rest of it, with a dent where it stood.
            let mut b = Builder::new();
            let far = |a: f32| 1.0 + 0.10 * (a * 3.0 + 1.0).sin() + 0.07 * (a * 5.0).sin() + 0.04 * (a * 9.0 + 2.0).sin();
            let row = |r: f32, y: f32| -> Vec<Vec3> { (0..=48).map(|i| { let a = i as f32 / 48.0 * TAU; v3(a.cos() * far(a) * r, y, a.sin() * far(a) * r) }).collect() };
            b.with(wax(0xf3dfae));
            crate::tailor::grid(&mut b, &[row(0.004, 0.012), row(0.13, 0.013), row(0.20, 0.026), row(0.29, 0.024), row(0.34, 0.0)], &|p| v3(p.x * 0.2, 1.0, p.z * 0.2));
            add(b, 0);
            for i in 1..11 {
                let s = lerp(0.020, 0.052, hash01(i, 1, 72));
                let mut b = Builder::new();
                b.with(wax([0xf6e3b4, 0xead09a, 0xfbeccb][i as usize % 3]));
                b.push(Mat4::from_scale(Vec3::splat(s)));
                b.spun(&[(0.0, -0.80), (0.70, -0.62), (0.98, -0.10), (0.72, 0.52), (0.30, 1.10), (0.14, 1.80), (0.0, 1.95)], 10);
                b.pop();
                add(b, i as usize);
            }
            let mut b = Builder::new();
            b.with(cloth(0x1a1416));
            b.tube(&[v3(-0.040, 0.008, 0.0), v3(-0.012, 0.012, 0.010), v3(0.016, 0.008, 0.004), v3(0.040, 0.010, -0.012)], &[0.0070, 0.0085, 0.0080, 0.0060], 7, 1.0, Vec3::Y, true);
            b.with(Mat::glow(0xff5a1e, 1.6));
            b.at(v3(0.043, 0.010, -0.014), Quat::IDENTITY);
            b.blob(1, |d| d * 0.0080);
            b.pop();
            add(b, 11);
        }
        Bits::Coins => {
            for i in 0..18 {
                let r = [0.034f32, 0.028, 0.040][i as usize % 3];
                let mut b = Builder::new();
                b.with(brass().tint(lerp(0.80, 1.20, hash01(i, 2, 73))));
                b.at(Vec3::Y * 0.004, Quat::IDENTITY);
                for up in [1.0f32, -1.0] {
                    b.push(Mat4::from_quat(Quat::from_rotation_x(if up > 0.0 { 0.0 } else { PI })));
                    b.lathe(&[(r, 0.0), (r, 0.0042), (r * 0.82, 0.0042), (r * 0.78, 0.0026), (0.0, 0.0026)], 16, true);
                    // Heads or tails: on both sides there is a door.
                    b.cube(v3(0.0, 0.0032, 0.0), v3(r * 0.26, 0.0012, r * 0.42), 0.0);
                    b.pop();
                }
                b.pop();
                add(b, i as usize);
            }
        }
        Bits::Livery => {
            for i in 0..2 {
                let mut b = Builder::new();
                ushers::loose_glove(&mut b, i == 0);
                add(b, i);
            }
            let mut b = Builder::new();
            b.at(v3(0.0, 0.112, 0.0), Quat::from_rotation_x(0.55));
            ushers::shade(&mut b, false, false);
            b.pop();
            add(b, 2);
            for i in 3..9 {
                let mut b = Builder::new();
                b.with(brass());
                b.lathe(&[(0.0165, 0.0), (0.0170, 0.004), (0.0125, 0.0105), (0.0, 0.0130)], 14, false);
                b.with(brass().tint(0.6));
                b.disc(0.0, 0.0165, 14, false);
                add(b, i);
            }
            for i in 9..12 {
                let mut f = Folder::default();
                let s = Stock::plain(0x8c1c30, 0xa8803a, Vec2::ONE);
                scrap(&mut f, 0, &torn(i as i32, 0.13, 74), &s, 0.10);
                out.append(on_joint(f.mesh, i));
            }
            let mut add = |b: Builder, i: usize| out.append(b.finish().rigid(i as u8));
            for i in 12..14 {
                let mut b = Builder::new();
                ushers::hook(&mut b, v3(0.0, 0.028, 0.030), v3(0.10, 0.0, -1.0), 0.020);
                add(b, i);
            }
        }
        Bits::Paper(k) => {
            let size = Vec2::new(0.42, 0.42);
            let stock = |i: usize| -> Stock {
                match k {
                    0 => Stock { print: ledger(size, 5 + i as u64), ..Stock::plain(0xeadfc8, 0x6f8ac6, size) },
                    1 => Stock { print: map(size, 9 + i as u64), ..Stock::plain(0xe2e0b8, 0x3f8c80, size) },
                    _ => Stock { print: if i % 3 == 0 { music(size, 3) } else { prose(size, 7 + i as u64) }, ..Stock::plain([0xe9dab6, 0xece1c8, 0xe2cfa4][i % 3], 0xc23a26, size) },
                }
            };
            for i in 0..12 {
                let mut f = Folder::default();
                if k == 2 && i == 0 {
                    // His ear. Somebody still has hold of it.
                    let s = Stock::plain(super::dogear::AMBER, 0xe6d2a4, size);
                    scrap(&mut f, 0, &[Vec2::new(-0.29, 0.10), Vec2::new(0.29, 0.13), Vec2::new(-0.06, -0.52)], &s, 0.05);
                } else if k == 2 {
                    let (w, h) = (0.17, 0.25);
                    scrap(&mut f, 0, &[Vec2::new(-w, -h), Vec2::new(w, -h), Vec2::new(w, h), Vec2::new(-w, h)], &stock(i), 0.12);
                } else {
                    scrap(&mut f, 0, &torn(i as i32, lerp(0.07, 0.18, hash01(i as i32, 3, 75)), 75), &stock(i), 0.12);
                }
                out.append(on_joint(f.mesh, i));
            }
        }
        Bits::Cut => {
            add(Builder { mesh: paper_cut(), ..Builder::new() }, 0);
            let mut b = Builder::new();
            b.with(Mat { rough: 0.30, ..cloth(0x1b2138) });
            b.spun(&[(0.0, -0.0085), (0.0060, -0.0060), (0.0082, 0.0), (0.0040, 0.0090), (0.0, 0.0150)], 8);
            add(b, 1);
        }
    }
    if !matches!(bits, Bits::Paper(_)) {
        out.ink();
    }
    out
}

fn on_joint(mut m: SkinMesh, i: usize) -> SkinMesh {
    m.verts.iter_mut().for_each(|x| x.joints = [i as u8, 0, 0, 0]);
    m
}

/// The outline of a scrap: four or five corners, none of them right.
fn torn(i: i32, r: f32, seed: u32) -> Vec<Vec2> {
    let n = 4 + (hash01(i, 11, seed) * 1.99) as i32;
    (0..n).map(|k| Vec2::from_angle((k as f32 + 0.55 * (hash01(i * 7 + k, 12, seed) - 0.5)) / n as f32 * TAU) * r * lerp(0.62, 1.0, hash01(i * 7 + k, 13, seed))).collect()
}

/// A piece of paper that has been folded once in its life, face up.
fn scrap(f: &mut Folder, j: u8, line: &[Vec2], s: &Stock, bow: f32) {
    let far = 4.0;
    for x in [-1.0f32, 1.0] {
        let half = [Vec2::new(0.0, -far), Vec2::new(x * far, -far), Vec2::new(x * far, far), Vec2::new(0.0, far)];
        let mut on = cut(line, &half);
        if on.len() < 3 {
            continue;
        }
        let up = |p: &Vec2| v3(p.x, p.x.abs() * bow, p.y);
        if (up(&on[1]) - up(&on[0])).cross(up(&on[2]) - up(&on[0])).y < 0.0 {
            on.reverse();
        }
        let p: Vec<Vec3> = on.iter().map(up).collect();
        f.facet(&p, &vec![j; p.len()], &on, 0.99 - 0.06 * x, s);
    }
}

// ---------------------------------------------------------------- Falling

#[derive(Clone, Copy, Debug)]
struct Chip {
    fall: Fall,
    pos: Vec3,
    vel: Vec3,
    rot: Quat,
    spin: Vec3,
    /// Seconds since it lay down, or less than nothing.
    lies: f32,
    seed: f32,
}

/// A heap on its way down.
#[derive(Clone, Debug)]
pub struct Burst {
    pub bits: Bits,
    pub age: f32,
    size: f32,
    chips: Vec<Chip>,
}

/// How long everything lies there before it is gone, and how long it takes to go.
const LIES: f32 = 6.0;
const GOES: f32 = 1.2;

impl Burst {
    /// Everything somebody consisted of, thrown apart: `foot` is where they stood, `tall` how high they
    /// reached, `push` where the blow came from and how hard, in metres a second.
    pub fn throw(bits: Bits, foot: Vec3, tall: f32, push: Vec3, seed: u32) -> Burst {
        let chips = bits
            .falls()
            .into_iter()
            .enumerate()
            .map(|(i, fall)| {
                let h = |k: i32| hash01(i as i32, k, seed);
                let a = h(1) * TAU;
                let out = v3(a.cos(), 0.0, a.sin());
                let up = lerp(0.15, 0.95, h(2));
                let light = if fall == Fall::Flutter { 1.35 } else { 1.0 };
                Chip {
                    fall,
                    pos: foot + if fall == Fall::Spread { Vec3::Y * 0.004 } else { out * tall * 0.16 * h(3) + Vec3::Y * tall * up },
                    vel: if fall == Fall::Spread { Vec3::ZERO } else { out * lerp(0.7, 2.3, h(4)) * light + push * lerp(0.35, 1.0, h(5)) + Vec3::Y * lerp(1.2, 3.4, h(6)) * light },
                    rot: if fall == Fall::Spread { Quat::from_rotation_y(a) } else { Quat::from_euler(glam::EulerRot::YXZ, h(7) * TAU, (h(8) - 0.5) * 2.0, (h(9) - 0.5) * 2.0) },
                    spin: v3(h(10) - 0.5, h(11) - 0.5, h(12) - 0.5) * 22.0,
                    lies: -1.0,
                    seed: h(13),
                }
            })
            .collect();
        Burst { bits, age: 0.0, size: 1.0, chips }
    }
    /// The same, bigger or smaller.
    pub fn sized(mut self, size: f32) -> Burst {
        self.size = size;
        self
    }
    pub fn gone(&self) -> bool {
        self.age > LIES + GOES
    }
    /// `floor` says how high the ground is at a place.
    pub fn step(&mut self, dt: f32, floor: &dyn Fn(Vec3) -> f32) {
        self.age += dt;
        let n = (dt / 0.02).ceil().max(1.0);
        let h = dt / n;
        for c in &mut self.chips {
            for _ in 0..n as i32 {
                if c.lies >= 0.0 {
                    c.lies += h;
                    // It comes to rest with the right side up, and turns no further.
                    let yaw = (c.rot * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
                    let flat = Quat::from_rotation_y(yaw.x.atan2(yaw.z));
                    c.rot = c.rot.slerp(flat, 1.0 - (-h * 14.0).exp());
                    continue;
                }
                let t = self.age + c.seed * 20.0;
                match c.fall {
                    Fall::Spread => c.lies = 0.0,
                    Fall::Splat | Fall::Bounce => c.vel.y -= 11.0 * h,
                    Fall::Flutter => {
                        // Once it has been slowed down by the air it lies on it, first on one side, then on
                        // the other.
                        c.vel.y -= 5.5 * h;
                        c.vel += v3((t * 5.1).sin(), 0.0, (t * 4.3 + 1.0).cos()) * 3.2 * h;
                        c.vel *= (-h * 2.6).exp();
                        c.spin *= (-h * 1.3).exp();
                        let sway = Quat::from_rotation_y(t * 0.7) * Quat::from_rotation_z(0.8 * (t * 5.1).cos());
                        c.rot = c.rot.slerp(sway, 1.0 - (-h * 1.8).exp());
                    }
                }
                c.pos += c.vel * h;
                c.rot = (Quat::from_scaled_axis(c.spin * h) * c.rot).normalize();
                let y = floor(c.pos) + 0.004 + 0.004 * c.seed;
                if c.pos.y < y && c.vel.y < 0.0 {
                    c.pos.y = y;
                    if c.fall == Fall::Bounce && c.vel.y < -0.9 {
                        c.vel = v3(c.vel.x * 0.72, -c.vel.y * 0.42, c.vel.z * 0.72);
                        c.spin *= 0.7;
                    } else {
                        c.vel = Vec3::ZERO;
                        c.lies = 0.0;
                    }
                }
            }
        }
    }
    pub fn draw(&self, stage: &Stage, key: u32, list: &mut DrawList) {
        let start = list.joints.len() as u32;
        let left = 1.0 - smoothstep(LIES, LIES + GOES, self.age);
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for c in &self.chips {
            let down = smoothstep(0.0, 0.10, c.lies.max(0.0));
            let shape = match c.fall {
                Fall::Splat => v3(lerp(1.0, 1.9, down), lerp(1.0, 0.16, down), lerp(1.0, 1.9, down)),
                Fall::Spread => { let k = 1.0 - (-self.age * 3.2).exp(); v3(k, k.min(self.age * 4.0), k) }
                _ => Vec3::ONE,
            };
            list.joints.push(joint(&Mat4::from_scale_rotation_translation((shape * self.size * left).max(Vec3::splat(1e-3)), c.rot, c.pos)));
            (lo, hi) = (lo.min(c.pos), hi.max(c.pos));
        }
        let n = list.joints.len() as u32 - start;
        list.actors.push(Look::default().actor(key, stage.mesh(Kind::Bits(self.bits)), (start, n), (lo + hi) * 0.5, (hi - lo).length() * 0.5 + 0.6 * self.size));
    }
}

/// The line on the lower arm `s` of somebody, `age` seconds old, and the drop that keeps falling from
/// it until one sits down by a light. `floor` is how high the ground is under it.
pub fn bleed(stage: &Stage, key: u32, who: &Human, s: usize, age: f32, floor: f32, list: &mut DrawList) {
    let rig = stage.rig(who.kind);
    let (e, w) = (rig.rest[FORE[s] as usize], rig.rest[HAND[s] as usize]);
    let y = (e - w).normalize();
    let out = Vec3::X * SIDE[s];
    let x = (out - y * out.dot(y)).normalize();
    let len = e.distance(w) / 0.255;
    let thick = rig.bulk.sqrt();
    let bone = who.world * Mat4::from_rotation_translation(who.solved.rot[FORE[s] as usize], who.solved.pos[FORE[s] as usize]) * Mat4::from_translation(-e);
    let arm = bone * Mat4::from_translation(e) * Mat4::from_mat3(Mat3::from_cols(x, y, x.cross(y))) * Mat4::from_scale(v3(thick, len, thick) * smoothstep(0.0, 0.12, age).max(1e-3));
    // It gathers, lets go, and falls straight down, whatever the arm is doing.
    let t = (age / 1.9).fract() * 1.9;
    let lip = arm.transform_point3(v3(0.0655, -0.222, 0.004));
    let at = lip - Vec3::Y * 5.5 * (t - 1.15).max(0.0).powi(2);
    let size = smoothstep(0.10, 1.10, t) * if at.y < floor { 1e-3 } else { 1.0 };
    let start = list.joints.len() as u32;
    list.joints.push(joint(&arm));
    list.joints.push(joint(&Mat4::from_scale_rotation_translation(Vec3::splat(size.max(1e-3)), Quat::IDENTITY, at)));
    list.actors.push(Look::default().actor(key, stage.mesh(Kind::Bits(Bits::Cut)), (start, 2), lip, 0.8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_has_its_joint() {
        for (bits, name) in BITS {
            let m = mesh(bits);
            let n = if bits == Bits::Cut { 2 } else { bits.falls().len() };
            println!("{name}: {n} pieces, {} triangles", m.tris());
            let mut seen = vec![false; n];
            m.verts.iter().for_each(|v| seen[v.joints[0] as usize] = true);
            assert!(seen.iter().all(|s| *s), "{name} has a joint with nothing on it");
            assert!(bits == Bits::Cut || (5..=20).contains(&n), "{name}: {n} pieces");
            assert!(m.tris() < 9000, "{name}: {} triangles for something that lies about", m.tris());
        }
    }

    /// All of it comes down, stays down, and goes away.
    #[test]
    fn what_falls_apart_lies_still_in_the_end() {
        for (bits, name) in BITS {
            let mut b = Burst::throw(bits, Vec3::ZERO, 1.2, Vec3::new(0.0, 0.0, -3.0), 5);
            for _ in 0..300 {
                b.step(1.0 / 60.0, &|_| 0.0);
            }
            for c in &b.chips {
                assert!(c.lies > 0.0, "a piece of {name} is still up at {}", c.pos);
                assert!(c.pos.length() < 6.0, "a piece of {name} has gone {:.1} m", c.pos.length());
            }
            assert!(!b.gone());
        }
    }
}
