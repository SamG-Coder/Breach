//! Creases: wolves folded out of paper. They lie flat as sheets until somebody walks by.
//!
//! The trunk of such a wolf *is* the sheet. Its corners know where they are when the page lies flat,
//! when its sides stand up like a boat, when they hang down like a tent, and on the wolf, and no
//! facet gives by more than a tenth on the way. Everything else was tucked inside: the neck and the
//! tail come out with the second fold, the legs with the third.
//!
//! What the body does over time is in [`Act`]; Dogear, who leads them, has a file of his own.

use super::dogear;
use super::paper::*;
use crate::beast::{paw, Gait, Quad, Stance};
use crate::body::cloth;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{joint, Joint};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::sync::OnceLock;

/// How many there are: two of the pack, and Dogear, who leads it.
pub const COUNT: usize = 3;
/// His number among them.
pub const DOGEAR: usize = 2;

pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

// ---------------------------------------------------------------- The sheet

/// Half the length and half the width of a sheet, and how far from the middle the two folds run
/// that cross it. Metres, for one of the pack.
pub(super) const LONG: f32 = 0.60;
pub(super) const WIDE: f32 = 0.55;
pub(super) const MID: f32 = 0.20;
const END: f32 = LONG - MID;
const HALF: f32 = WIDE * 0.5;

/// Corners of the crease pattern on the right half of the sheet, x across and z along it. First the
/// four on the long fold in the middle, which becomes the back, then those half way out, then the
/// edge, and last the two places from which the folds at either end fan out.
const FLAT: [[f32; 2]; 14] = [
    [0.0, -LONG], [0.0, -MID], [0.0, MID], [0.0, LONG],
    [HALF, -LONG], [HALF, -MID], [HALF, MID], [HALF, LONG],
    [WIDE, -LONG], [WIDE, -MID], [WIDE, MID], [WIDE, LONG],
    [HALF, -(LONG + MID) * 0.5], [HALF, (LONG + MID) * 0.5],
];
/// The same corners on the wolf: nape, withers, loin, root of the tail; throat, ribs, flank, thigh;
/// chest, keel, and two that are tucked away inside; shoulder and haunch. With the joint of the
/// skeleton that carries each.
const WOLF: [([f32; 3], usize); 14] = [
    ([0.000, 1.051, -0.551], paw::NECK), ([0.000, 0.951, -0.170], paw::CHEST), ([0.000, 0.879, 0.216], paw::SPINE), ([0.000, 0.920, 0.615], paw::PELVIS),
    ([0.115, 0.820, -0.600], paw::CHEST), ([0.191, 0.719, -0.201], paw::CHEST), ([0.102, 0.613, 0.217], paw::SPINE), ([0.090, 0.665, 0.600], paw::PELVIS),
    ([0.018, 0.555, -0.579], paw::CHEST), ([0.034, 0.537, -0.140], paw::CHEST), ([0.012, 0.840, 0.179], paw::SPINE), ([0.031, 0.900, 0.593], paw::PELVIS),
    ([0.168, 0.753, -0.401], paw::CHEST), ([0.151, 0.700, 0.413], paw::PELVIS),
];
/// The facets between them.
const FACETS: [[usize; 3]; 16] = [
    [12, 1, 5], [12, 5, 9], [12, 9, 8], [12, 8, 4], [12, 4, 0], [12, 0, 1],
    [13, 2, 6], [13, 6, 10], [13, 10, 11], [13, 11, 7], [13, 7, 3], [13, 3, 2],
    [1, 2, 6], [1, 6, 5], [5, 6, 10], [5, 10, 9],
];

/// The corners of the left and of the right half.
type Corners = [[Vec3; 14]; 2];

/// One facet of the sheet.
pub(super) struct Plate {
    /// 0 left, 1 right.
    side: usize,
    c: [usize; 3],
    /// Takes a point of the flat sheet apart into how much of each side it is.
    apart: Mat4,
}

/// Three corners and the way out of the paper, as a frame.
fn frame(p: [Vec3; 3]) -> Mat4 {
    let (a, b) = (p[1] - p[0], p[2] - p[0]);
    Mat4::from_cols(a.extend(0.0), b.extend(0.0), a.cross(b).normalize_or(Vec3::Y).extend(0.0), p[0].extend(1.0))
}

impl Plate {
    fn at(&self, c: &Corners) -> Mat4 {
        frame(self.c.map(|i| c[self.side][i])) * self.apart
    }
}

fn flat_corners() -> Corners {
    [-1.0f32, 1.0].map(|s| FLAT.map(|p| v(p[0] * s, 0.0, p[1])))
}

/// All 32 facets, each turned so that the printed side looks up when the sheet lies flat.
pub(super) fn plates() -> &'static [Plate] {
    static ALL: OnceLock<Vec<Plate>> = OnceLock::new();
    ALL.get_or_init(|| {
        let flat = flat_corners();
        (0..2)
            .flat_map(|side| FACETS.map(|c| (side, c)))
            .map(|(side, mut c)| {
                let p = c.map(|i| flat[side][i]);
                if (p[1] - p[0]).cross(p[2] - p[0]).y < 0.0 {
                    c.swap(1, 2);
                }
                Plate { side, c, apart: frame(c.map(|i| flat[side][i])).inverse() }
            })
            .collect()
    })
}

/// The sheet with its sides standing `open` radians away from straight up (a quarter turn is flat,
/// less is a boat, more a tent) and its two ends closed by `shut`. Exact: nothing stretches.
fn trunk(open: f32, shut: f32) -> [Vec3; 14] {
    let (s, c) = open.sin_cos();
    let (out, inward) = (v(s, c, 0.0), v(-c, s, 0.0));
    let mut p = [Vec3::ZERO; 14];
    for ([tip, fold, half, rib, corner, edge, heart], z) in [([0, 1, 4, 5, 8, 9, 12], -1.0f32), ([3, 2, 7, 6, 11, 10, 13], 1.0)] {
        let a = Vec3::Z * z * MID;
        let e = a + out * WIDE;
        let r = e + (Vec3::Z * z * shut.cos() + inward * shut.sin()) * END;
        // The tip stays in the middle, as far from the fold and from the corner as on the flat
        // sheet. Of the two places where that is true it takes the upper one: inside of a boat,
        // but in front of a tent, where it will be a neck.
        let d = Vec2::new(r.y - a.y, r.z - a.z);
        let far = d.length();
        let u = d / far;
        let along = (far * far + END * END - (WIDE * WIDE - r.x * r.x).max(0.0)) / (2.0 * far);
        let off = (END * END - along * along).max(0.0).sqrt();
        let side = Vec2::new(-u.y, u.x) * if u.y > 0.0 { -1.0 } else { 1.0 };
        let q = u * along + side * off;
        p[tip] = v(0.0, a.y + q.x, a.z + q.y);
        p[fold] = a;
        p[edge] = e;
        p[corner] = r;
        p[rib] = a + out * HALF;
        p[half] = (p[tip] + r) * 0.5;
        p[heart] = (a + r) * 0.5;
    }
    p
}

/// How far the sides of a boat lean out, and of a tent; and how far the ends of each are closed: those
/// of a boat until they meet.
const BOAT: f32 = 0.349;
const TENT: f32 = 2.76;
const TENT_SHUT: f32 = 0.20;
/// How high the back of the tent stands, and that of the wolf.
const LOW: f32 = 0.51;
const HIGH: f32 = 0.951;

/// The sheet after `n` folds: none is flat, one a boat, two a tent. Stands on the ground.
fn sheet_after(n: f32) -> [Vec3; 14] {
    let meet = (WIDE * BOAT.tan() / END).min(1.0).asin();
    let (open, shut) = if n < 1.0 {
        (lerp(PI * 0.5, BOAT, n), meet * n)
    } else {
        // Its sides beat once like wings, through flat and down.
        let open = lerp(BOAT, TENT, (n - 1.0).min(1.0));
        let q = PI * 0.5;
        (open, if open < q { meet * (q - open) / (q - BOAT) } else { TENT_SHUT * (open - q) / (TENT - q) })
    };
    let mut p = trunk(open, shut);
    let low = p.iter().fold(f32::MAX, |a, q| a.min(q.y));
    p.iter_mut().for_each(|q| q.y -= low);
    p
}

// ---------------------------------------------------------------- The joints

/// The joints of a Crease: those of a [`Quad`] with its tail, the fan round the neck, the peak in the
/// middle of the boat, and one for every facet of the sheet.
pub(super) const FAN: usize = Quad::JOINTS;
pub(super) const SAIL: usize = FAN + 1;
pub(super) const SHEET: usize = SAIL + 1;
pub const JOINTS: usize = SHEET + 32;

/// Where the fan sits, and the way the neck runs through it.
pub(super) const COLLAR: Vec3 = Vec3::new(0.0, 1.085, -0.640);
pub(super) fn neckwards() -> Vec3 {
    v(0.0, 0.62, -0.79).normalize()
}

/// What Dogear folds himself into to strike.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    /// Nothing: a wolf.
    #[default]
    Wolf,
    /// The first fold: a boat, bow first.
    Boat,
    /// The second: a star that lies flat in the air and spins.
    Star,
    /// The third: a whole sheet that comes down on its edge.
    Blade,
    /// The fourth, which is one too many: a crumpled ball.
    Ball,
}

/// How far somebody made of paper is folded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fold {
    /// 0 is a wolf, 1 a flat sheet. In between lie a boat (two thirds) and a tent with a head on it
    /// (one third). Dogear loses his hundred pages first, one after the other.
    pub undone: f32,
    /// The paper fan round the neck: it snaps open before every blow.
    pub fan: f32,
    /// What he has made of himself instead, and how far he is.
    pub shape: Shape,
    pub into: f32,
    /// Which way a star or a blade is turned: about the upright axis, and over on its edge.
    pub spin: f32,
    pub edge: f32,
    /// A sheet that nobody holds: 0 lies on the ground, 1 is gone with the wind.
    pub adrift: f32,
    /// How many of the corners behind Dogear's head are turned down: one for every fold he has
    /// made, up to three. Towards four he is about to regret it.
    pub folds: f32,
    /// Somebody hangs on his ear.
    pub hung: f32,
}

impl Default for Fold {
    fn default() -> Self {
        Fold { undone: 0.0, fan: 0.0, shape: Shape::Wolf, into: 0.0, spin: 0.0, edge: 0.0, adrift: 0.0, folds: 0.0, hung: 0.0 }
    }
}

impl Fold {
    /// A sheet among others.
    pub const FLAT: Fold = Fold { undone: 1.0, fan: 0.0, shape: Shape::Wolf, into: 0.0, spin: 0.0, edge: 0.0, adrift: 0.0, folds: 0.0, hung: 0.0 };
}

/// A size of nothing, for whatever is still folded away.
pub(super) const GONE: f32 = 1e-3;

pub(super) fn about(p: Vec3, m: Mat4) -> Mat4 {
    Mat4::from_translation(p) * m * Mat4::from_translation(-p)
}

/// Works out all joints of a Crease in its own space.
pub(super) struct Kit<'a> {
    pub quad: &'a Quad,
    pub gait: &'a Gait,
    /// The tail as it hangs, in the space of the body.
    pub tail: [Mat4; 5],
    pub time: f32,
}

impl Kit<'_> {
    pub fn bone(&self, b: usize) -> Mat4 {
        Mat4::from_rotation_translation(self.gait.rot[b], self.gait.pos[b]) * Mat4::from_translation(-self.quad.rest[b])
    }
    /// The corners of the sheet as the wolf carries them.
    fn worn(&self) -> Corners {
        [-1.0f32, 1.0].map(|s| WOLF.map(|(p, b)| self.bone(b).transform_point3(v(p[0] * s, p[1], p[2]))))
    }
    /// The fan: it lies back along the neck, or stands open.
    pub fn fan(&self, open: f32) -> Mat4 {
        let head = self.bone(paw::HEAD).transform_point3(COLLAR);
        let q = self.gait.rot[paw::NECK].slerp(self.gait.rot[paw::HEAD], 0.55);
        let a = Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, neckwards()));
        let wide = lerp(1.0, 1.55, open);
        Mat4::from_rotation_translation(q, head) * a * Mat4::from_scale(v(wide, lerp(1.0, 0.34, open), wide)) * a.inverse() * Mat4::from_translation(-COLLAR)
    }
    /// Everything after `n` folds, of three. `loose` is a sheet in the wind.
    pub fn folded(&self, n: f32, fan: f32, loose: f32) -> Vec<Mat4> {
        let n = n.clamp(0.0, 3.0);
        // The second fold brings out neck and tail, the third the legs, on which he gets up.
        let (out, up) = (smoothstep(1.42, 2.0, n), n.max(2.0) - 2.0);
        let drop = (1.0 - up) * (HIGH - LOW);
        // He hops as the sides come round.
        let hop = if n > 1.0 && n < 2.0 { 0.55 * ((n - 1.0) * PI).sin() } else { 0.0 };
        let sink = Mat4::from_translation(Vec3::Y * (hop - drop));
        let tuck = |p: Vec3, turn: f32| about(p, Mat4::from_rotation_x(turn * (1.0 - out)) * Mat4::from_scale(Vec3::splat(out.max(GONE)))) * sink;
        let (neck, rump) = (tuck(v(0.0, 0.93 - drop, -0.40), 2.0), tuck(v(0.0, 0.90 - drop, 0.56), -2.0));
        // Legs grow out of the body like a ruler that is unfolded, feet first.
        let grown = smoothstep(0.0, 0.34, up).max(GONE);
        let short = (0.76 - drop) / 0.76;
        let mut all: Vec<Mat4> = Vec::with_capacity(JOINTS + 120);
        for b in 0..paw::COUNT {
            let m = self.bone(b);
            all.push(match b {
                paw::PELVIS..=7 => neck * m,
                8.. => {
                    let hip = self.quad.rest[8 + (b - 8) / 3 * 3];
                    about(v(hip.x, 0.0, hip.z), Mat4::from_scale(v(grown, short, grown))) * m
                }
            });
        }
        all.extend(self.tail.map(|m| rump * m));
        all.push(neck * self.fan(fan));
        // The peak rises with the sides of the boat and goes down as the neck comes up.
        let peak = smoothstep(0.30, 1.0, n) * smoothstep(1.62, 1.10, n);
        let lean = smoothstep(1.0, 1.6, n) * 0.9;
        let there = if peak > 0.02 { v(1.0, peak, lerp(0.5, 1.0, peak)) } else { Vec3::splat(GONE) };
        all.push(Mat4::from_translation(Vec3::Y * hop) * about(v(0.0, 0.20, 0.0), Mat4::from_rotation_x(-lean) * Mat4::from_scale(there)));
        let c = self.corners(n, hop, up, loose);
        all.extend(plates().iter().map(|p| p.at(&c)));
        all
    }
    fn corners(&self, n: f32, hop: f32, up: f32, loose: f32) -> Corners {
        let paper = sheet_after(n);
        let mut c = [-1.0f32, 1.0].map(|s| paper.map(|p| v(p.x * s, p.y + hop, p.z)));
        if up > 0.0 {
            let worn = self.worn();
            for s in 0..2 {
                for i in 0..14 {
                    c[s][i] = c[s][i].lerp(worn[s][i], up);
                }
            }
        }
        if n < 0.6 {
            self.stir(&mut c, 1.0 - n / 0.6, loose);
        }
        c
    }
    /// A sheet does not lie quite still. One that is alive has a corner that moves when there is no
    /// wind. And one that is not any more goes where the wind goes.
    fn stir(&self, c: &mut Corners, k: f32, loose: f32) {
        let t = self.time;
        let beat = (t * 0.23).fract();
        let twitch = smoothstep(0.0, 0.03, beat) * smoothstep(0.16, 0.05, beat) * (0.6 + 0.4 * (t * 41.0).sin());
        for (s, half) in c.iter_mut().enumerate() {
            for (i, p) in half.iter_mut().enumerate() {
                let [x, z] = FLAT[i];
                let far = (x / WIDE).powi(2) * (z / LONG).powi(2);
                let mine = if s == 1 && z < 0.0 { twitch } else { 0.0 };
                p.y += k * (0.008 + far * (0.020 + 0.012 * (t * 1.1 + z * 3.0 + s as f32).sin() + 0.060 * mine));
                if loose > 0.0 {
                    p.y += k * loose.min(0.25) * 4.0 * 0.075 * ((z * 5.2 + p.x * 2.4) + t * 7.0).sin() * (0.4 + (z / LONG).abs());
                }
            }
        }
        if loose > 0.0 {
            let turn = Quat::from_rotation_y(loose * 2.2) * Quat::from_rotation_z(0.55 * (t * 2.3).sin() * loose.min(0.4) * 2.5) * Quat::from_rotation_x(0.42 * (t * 1.7 + 1.0).sin() * loose.min(0.4) * 2.5);
            let at = v(0.35 * (loose * 9.0).sin() * loose, 0.10 * loose.sqrt() + 1.9 * loose * loose, 0.9 * loose * loose);
            c.iter_mut().flatten().for_each(|p| *p = at + turn * *p);
        }
    }
}

/// Everything the renderer needs to know about one of them this frame. `tail` are the joints of the
/// tail in the world, as [`crate::rig::Strings`] left them.
pub fn joints(which: usize, quad: &Quad, gait: &Gait, tail: &[Joint], fold: &Fold, time: f32, world: &Mat4, out: &mut Vec<Joint>) {
    let home = world.inverse();
    let mut own = [Mat4::IDENTITY; 5];
    for (m, t) in own.iter_mut().zip(tail) {
        let r = |i: usize| glam::Vec4::from(t[i]);
        *m = home * Mat4::from_cols(r(0), r(1), r(2), glam::Vec4::W).transpose();
    }
    let kit = Kit { quad, gait, tail: own, time };
    let all = if which == DOGEAR { dogear::joints(&kit, fold) } else { kit.folded(3.0 * (1.0 - fold.undone), fold.fan, fold.adrift) };
    out.extend(all.iter().map(|m| joint(&(*world * *m))));
}

/// How many joints one of them has.
pub fn joint_count(which: usize) -> usize {
    if which == DOGEAR { dogear::JOINTS } else { JOINTS }
}

// ---------------------------------------------------------------- The body

/// The mesh of one of them. The facets of the sheet lie flat in it, the rest is where it is on the
/// wolf.
pub fn crease(i: usize) -> SkinMesh {
    if i == DOGEAR {
        return dogear::mesh();
    }
    let size = Vec2::new(WIDE, LONG) * 2.0;
    let mut s = [Stock::plain(0xeadfc8, 0x6f8ac6, size), Stock::plain(0xe2e0b8, 0x3f8c80, size)][i].clone();
    s.print = [ledger(size, 5), map(size, 9)][i].clone();
    s.lining = hatching(size, 0.050, s.back.tint(0.80));
    let look = Looks { eye: Mat::glow(0xff4b2e, 2.0), ears: [true; 2], big: 1.28, heavy: 0.0 };
    let mut f = Folder::default();
    sheet(&mut f, &s, None);
    wolf(&mut f, &s, &look);
    fan(&mut f, &s);
    tail(&mut f, &s);
    f.mesh
}

/// What tells the heads apart.
pub(super) struct Looks {
    pub eye: Mat,
    /// Which ears are the usual ones, left and right.
    pub ears: [bool; 2],
    pub big: f32,
    /// How much heavier jaw and legs are.
    pub heavy: f32,
}

/// The sheet itself, with its creases, and with one corner folded over if `ear` says how much.
pub(super) fn sheet(f: &mut Folder, s: &Stock, ear: Option<f32>) {
    let mut s = s.clone();
    let worn = s.front.tint(0.80);
    for side in [-1.0f32, 1.0] {
        for t in FACETS {
            for k in 0..3 {
                let (a, b) = (FLAT[t[k]], FLAT[t[(k + 1) % 3]]);
                // Not along the edge of the page.
                if (a[0] == WIDE && b[0] == WIDE) || (a[1].abs() == LONG && a[1] == b[1]) {
                    continue;
                }
                line(&mut s.print, Vec2::new(a[0] * side, a[1]), Vec2::new(b[0] * side, b[1]), 0.0055, worn);
            }
        }
    }
    let flat = flat_corners();
    // As light as it will be on the wolf, but not so much that the sheet looks like a quilt.
    let shade = |p: &Plate| {
        let q = p.c.map(|i| Vec3::from(WOLF[i].0) * v([-1.0, 1.0][p.side], 1.0, 1.0));
        lerp(1.0, tone_of((q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y), 0.5), 0.55)
    };
    let page = |c: [usize; 3], side: usize| c.map(|i| { let p = flat[side][i]; Vec2::new(p.x, p.z) }).to_vec();
    // The page without the corner that is turned down.
    let d = ear.unwrap_or(0.0);
    let whole = [Vec2::new(-WIDE + d, -LONG), Vec2::new(WIDE, -LONG), Vec2::new(WIDE, LONG), Vec2::new(-WIDE, LONG), Vec2::new(-WIDE, -LONG + d.max(1e-4))];
    let flap = [Vec2::new(-WIDE, -LONG + d), Vec2::new(-WIDE + d, -LONG), Vec2::new(-WIDE + d, -LONG + d)];
    let over = s.turned();
    for (i, p) in plates().iter().enumerate() {
        let j = (SHEET + i) as u8;
        let mut lay = |shape: Vec<Vec2>, y: f32, s: &Stock| {
            if shape.len() > 2 {
                let mut at: Vec<Vec3> = shape.iter().map(|q| v(q.x, y, q.y)).collect();
                let mut on = shape;
                if (at[1] - at[0]).cross(at[2] - at[0]).y < 0.0 {
                    at.reverse();
                    on.reverse();
                }
                f.facet(&at, &vec![j; on.len()], &on, shade(p), s);
            }
        };
        if d > 0.0 {
            lay(cut(&page(p.c, p.side), &whole), 0.0, &s);
            lay(cut(&page(p.c, p.side), &flap), 0.012, &over);
        } else {
            lay(page(p.c, p.side), 0.0, &s);
        }
    }
}

/// Head, breast, legs, and the peak of the boat.
pub(super) fn wolf(f: &mut Folder, s: &Stock, k: &Looks) {
    let white = Stock { print: vec![], ..Stock::plain(0xfffdf4, 0xfffdf4, s.size) };
    let (bare, over) = (s.blank(), s.turned().blank());
    let dark = cloth(0x1b1d28);
    let hd = [paw::HEAD as u8; 2];
    // The head is drawn a size smaller than it is.
    let c = v(0.0, 1.10, -0.64);
    let h = |x: f32, y: f32, z: f32| (v(x, y, z) - c) * k.big + c - Vec3::Z * 0.03;
    let down = v(0.0, -0.3, -1.0);
    f.heart = Some(h(0.0, 1.090, -0.660));
    let crown = h(0.0, 1.200, -0.565);
    let brow = h(0.0, 1.190, -0.715);
    let stop = h(0.0, 1.130, -0.785);
    let nose = h(0.0, 1.088, -0.955);
    let under = h(0.0, 1.036, -0.965);
    let ridge = h(0.082, 1.165, -0.695);
    let snout = h(0.050, 1.090, -0.812);
    let nostril = h(0.032, 1.078, -0.948);
    let lip = [h(0.070, 1.018 - 0.012 * k.heavy, -0.740), h(0.027, 1.030 - 0.010 * k.heavy, -0.945)];
    let temple = h(0.108, 1.135, -0.610);
    let cheek = [h(0.200, 1.000, -0.530), h(0.140, 0.915, -0.575)];
    f.both(&[crown, temple, ridge], hd, down, &bare);
    f.both(&[crown, ridge, brow], hd, down, s);
    f.both(&[brow, ridge, stop], hd, down, &bare);
    f.both(&[stop, ridge, snout], hd, down, &bare);
    f.both(&[stop, snout, nostril, nose], hd, down, &bare);
    f.both(&[snout, lip[0], lip[1], nostril], hd, down, &bare);
    f.both(&[ridge, temple, cheek[0]], hd, down, &bare);
    f.both(&[ridge, cheek[0], snout], hd, down, s);
    f.both(&[snout, cheek[0], lip[0]], hd, down, &bare);
    f.both(&[lip[0], cheek[0], cheek[1]], hd, down, s);
    f.both(&[temple, crown, h(0.0, 1.06, -0.52), cheek[0]], hd, down, &bare);
    // The roof of the mouth, and a nose dipped in ink.
    let gum = cloth(0x8c3140);
    f.spots(&[lip[0] - Vec3::Y * 0.002, lip[1] - Vec3::Y * 0.002, under, h(0.0, 1.020, -0.72)], hd, gum);
    let proud = Vec3::NEG_Z * 0.004;
    f.spots(&[nose + proud, nostril + proud, lip[1] + proud, under + proud], hd, dark);
    f.spots(&[nose + v(0.0, 0.005, 0.0), h(0.0, 1.0905, -0.938) + Vec3::Y * 0.005, h(0.030, 1.0815, -0.938) + v(0.003, 0.005, 0.0), nostril + v(0.004, 0.003, 0.0)], hd, dark);
    // A cut in the paper, with something awake behind it.
    let n = (cheek[0] - ridge).cross(snout - ridge).normalize();
    let on = |a: f32, b: f32, off: f32| ridge + (cheek[0] - ridge) * a + (snout - ridge) * b + n * (0.0044 + off);
    f.spots(&[on(-0.02, -0.02, 0.0), on(0.24, -0.10, 0.0), on(0.21, 0.12, 0.0), on(0.02, 0.88, 0.0), on(-0.02, 0.86, 0.0)], hd, dark);
    f.spots(&[on(0.030, 0.10, 0.002), on(0.170, 0.02, 0.002), on(0.140, 0.16, 0.002), on(0.030, 0.62, 0.002)], hd, k.eye);
    f.spots(&[on(0.045, 0.16, 0.0035), on(0.105, 0.115, 0.0035), on(0.090, 0.20, 0.0035), on(0.045, 0.38, 0.0035)], hd, Mat::glow(0xffe9c4, 2.4));
    // Teeth: the edge of the page, cut in points.
    for (i, (u, w, l)) in [(0.10f32, 0.15f32, 0.026f32), (0.27, 0.15, 0.024), (0.45, 0.17, 0.030), (0.70, 0.24, 0.056)].into_iter().enumerate() {
        let (a, b) = (lip[0].lerp(lip[1], u), lip[0].lerp(lip[1], u + w));
        let tip = (a + b) * 0.5 - v(0.004, l * (1.0 + 0.3 * k.heavy), 0.006 * i as f32);
        f.both(&[a, tip, b], hd, down, &white);
    }
    // The lower jaw: a slit between two folds.
    f.heart = Some(h(0.0, 0.995, -0.790));
    let jw = [paw::JAW as u8; 2];
    let hang = 0.020 * k.heavy;
    let (jl, jt, jb, jr) = (h(0.060, 0.994, -0.735), h(0.0, 0.980, -0.920), h(0.0, 0.928 - hang, -0.765), h(0.0, 0.965, -0.640));
    let rim = h(0.026, 0.988, -0.905);
    f.both(&[jl, jb, jt, rim], jw, down, &bare);
    f.both(&[jr, jb, jl], jw, down, &bare);
    f.spots(&[jl, rim, jt, h(0.0, 0.986, -0.72)], jw, gum);
    for (u, l) in [(0.30f32, 0.020f32), (0.55, 0.020), (0.86, 0.040)] {
        let (a, b) = (jl.lerp(rim, u - 0.10), jl.lerp(rim, u + 0.09));
        f.both(&[b, (a + b) * 0.5 + v(0.0, l * (1.0 + 0.3 * k.heavy), 0.0), a], jw, down, &white);
    }
    f.heart = None;
    // Ears: a long fold, dark within.
    let (e0, e1, e2, tip) = (h(0.024, 1.196, -0.640), h(0.124, 1.126, -0.604), h(0.086, 1.160, -0.548), h(0.146, 1.340, -0.558));
    let deep = (e0 + e1) * 0.5 + v(0.010, 0.0, 0.034);
    let turned = s.turned();
    for side in 0..2 {
        if k.ears[side] {
            let m = v([-1.0, 1.0][side], 1.0, 1.0);
            let j = paw::EAR[side] as u8;
            let mut one = |p: [Vec3; 3], s: &Stock| {
                let mut q = p.map(|p| p * m).to_vec();
                if side == 0 {
                    q.reverse();
                }
                f.stiff(&q, j, Vec3::Y, s);
            };
            one([e0, tip, deep], &turned);
            one([deep, tip, e1], &turned);
            one([e0, e2, tip], &bare);
            one([e1, tip, e2], &bare);
        }
    }

    // ---- The breast closes the open end of the sheet.
    let ch = [paw::CHEST as u8; 2];
    let bib = [v(0.0, 1.010, -0.610), v(0.112, 0.820, -0.606), v(0.0, 0.550, -0.592), v(0.0, 0.800, -0.690)];
    f.both(&[bib[0], bib[1], bib[3]], ch, Vec3::X, s);
    f.both(&[bib[3], bib[1], bib[2]], ch, Vec3::X, s);

    // ---- Legs: a plate, and struts folded once along their length.
    let fat = 1.0 + 0.30 * k.heavy;
    let leg = |i: usize, part: usize| [(paw::LEG[i] + part) as u8, (paw::LEG[i + 1] + part) as u8];
    let strut = |f: &mut Folder, j: [u8; 2], a: Vec3, b: Vec3, front: [f32; 2], back: [f32; 2]| {
        let (x, z) = (Vec3::X, Vec3::Z);
        let (ra, rb) = (a + x * 0.028 * fat, b + x * 0.022 * fat);
        let (fa, fb) = (a - x * 0.012 - z * front[0] * fat, b - x * 0.010 - z * front[1] * fat);
        let (ba, bb) = (a - x * 0.012 + z * back[0] * fat, b - x * 0.010 + z * back[1] * fat);
        f.both(&[ra, rb, fb, fa], j, b - a, s);
        f.both(&[ba, bb, rb, ra], j, b - a, s);
        f.both(&[fa, fb, bb, ba], j, b - a, &turned);
    };
    // Three points for toes, and a heel.
    let foot = |f: &mut Folder, j: [u8; 2], x: f32, z: f32, top: Vec3| {
        let g = |dx: f32, y: f32, dz: f32| v(x + dx * fat, y, z + dz * fat);
        let (fr, ou, bk) = (top + v(0.0, 0.0, -0.044 * fat), top + v(0.020 * fat, 0.0, -0.004), top + v(0.0, 0.0, 0.038 * fat));
        let toes = [g(-0.052, 0.0, -0.100), g(0.004, 0.0, -0.160), g(0.062, 0.0, -0.104)];
        let gaps = [g(-0.022, 0.022, -0.078), g(0.034, 0.022, -0.080)];
        let (heel, side) = (g(0.0, 0.0, 0.064), g(0.050, 0.0, 0.020));
        // The page ended here, so its other side shows.
        f.heart = Some(g(0.0, 0.040, -0.020));
        for p in [[fr, toes[0], gaps[0]], [fr, gaps[0], toes[1]], [fr, toes[1], gaps[1]], [fr, gaps[1], toes[2]], [fr, toes[2], ou], [ou, toes[2], side], [ou, side, bk], [side, heel, bk], [fr, bk, toes[0]], [bk, heel, toes[0]]] {
            f.both(&p, j, Vec3::Y, &over);
        }
        f.heart = None;
    };
    let sh = [v(0.150, 0.930, -0.460), v(0.226, 0.780, -0.340), v(0.160, 0.450, -0.270), v(0.165, 0.880, -0.090)];
    f.both(&[sh[0], sh[1], sh[2]], leg(0, 0), sh[2] - sh[0], s);
    f.both(&[sh[1], sh[3], sh[2]], leg(0, 0), sh[2] - sh[3], s);
    strut(f, leg(0, 1), v(0.130, 0.540, -0.285), v(0.124, 0.170, -0.335), [0.066, 0.042], [0.062, 0.036]);
    // A corner that was too long, behind the elbow.
    f.both(&[v(0.150, 0.520, -0.235), v(0.138, 0.440, -0.110), v(0.136, 0.360, -0.262)], leg(0, 1), Vec3::Z, &bare);
    foot(f, leg(0, 2), 0.125, -0.365, v(0.125, 0.190, -0.335));
    let ha = [v(0.070, 0.945, 0.380), v(0.045, 0.925, 0.665), v(0.170, 0.460, 0.250), v(0.140, 0.560, 0.540), v(0.212, 0.740, 0.440), v(0.150, 0.700, 0.170)];
    f.both(&[ha[0], ha[4], ha[2], ha[5]], leg(2, 0), ha[2] - ha[0], s);
    f.both(&[ha[0], ha[1], ha[4]], leg(2, 0), ha[1] - ha[0], s);
    f.both(&[ha[1], ha[3], ha[4]], leg(2, 0), ha[3] - ha[1], s);
    f.both(&[ha[4], ha[3], ha[2]], leg(2, 0), ha[2] - ha[3], s);
    strut(f, leg(2, 1), v(0.138, 0.520, 0.320), v(0.122, 0.250, 0.530), [0.074, 0.036], [0.094, 0.042]);
    f.both(&[v(0.136, 0.330, 0.545), v(0.128, 0.300, 0.660), v(0.126, 0.215, 0.565)], leg(2, 1), Vec3::Z, &bare);
    strut(f, leg(2, 2), v(0.122, 0.280, 0.525), v(0.120, 0.130, 0.480), [0.038, 0.034], [0.044, 0.034]);
    foot(f, leg(2, 2), 0.120, 0.465, v(0.120, 0.150, 0.480));

    // ---- The peak of the boat: a double triangle, printed side out.
    let (a, b, t) = (v(0.0, 0.20, -0.40), v(0.0, 0.20, 0.40), v(0.0, 0.90, 0.0));
    let low = v(0.030, 0.20, 0.0);
    f.both(&[a + low - Vec3::Y * 0.2, t, b + low - Vec3::Y * 0.2], [SAIL as u8; 2], Vec3::Z, s);
}

/// The fan round the neck, like one that ladies carried: mountain, valley, mountain.
fn fan(f: &mut Folder, s: &Stock) {
    const PLEATS: usize = 9;
    let a = neckwards();
    let up = Vec3::X.cross(a).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    let at = |x: f32, row: [f32; 5]| {
        let k = [0.0f32, 0.65, 1.6, 2.45, PI];
        let i = (0..3).rev().find(|i| k[*i] <= x).unwrap_or(0);
        let i = if x >= k[3] { 3 } else { i };
        lerp(row[i], row[i + 1], saturate((x - k[i]) / (k[i + 1] - k[i])))
    };
    let mut last: Option<[Vec3; 2]> = None;
    for j in 0..=2 * PLEATS {
        let x = j as f32 / (2 * PLEATS) as f32 * PI;
        let valley = j % 2 == 1;
        let d = up * x.cos() + Vec3::X * x.sin();
        let (deep, out, ring) = if valley { (0.80, 0.78, 0.075) } else { (1.0, 1.0, 0.092) };
        let long = at(x, [0.44, 0.40, 0.38, 0.44, 0.50]) * deep;
        let wide = at(x, [0.205, 0.265, 0.300, 0.265, 0.230]) * out;
        let now = [COLLAR + d * ring, COLLAR - a * long + d * wide];
        if let Some(p) = last {
            // Pleats are only nearly flat: two triangles each.
            f.both(&[p[0], p[1], now[1]], [FAN as u8; 2], now[1] - now[0], s);
            f.both(&[p[0], now[1], now[0]], [FAN as u8; 2], now[1] - now[0], &s.blank());
        }
        last = Some(now);
    }
}

/// A closed fan for a tail.
fn tail(f: &mut Folder, s: &Stock) {
    let root = v(0.0, 0.905, 0.560);
    // Of each fold: across, up, and how long.
    let ribs = [(0.000f32, 0.055f32, 0.86f32), (0.046, 0.000, 0.66), (0.080, 0.045, 0.78), (0.112, -0.030, 0.58), (0.124, -0.010, 0.62)];
    let held = |p: Vec3| (paw::COUNT + (((p.z - 0.52) / 0.092).max(0.0) as usize).min(4)) as u8;
    let at = |(x, y, l): (f32, f32, f32), t: f32| {
        let d = v(x * 1.5, -0.30 + y * 2.2, 1.0 - x * 1.6).normalize();
        root + v(x * 0.30, y * 0.30 - 0.01, 0.0) + d * l * t
    };
    const CUTS: [f32; 5] = [0.0, 0.22, 0.46, 0.72, 1.0];
    for r in ribs.windows(2) {
        for t in CUTS.windows(2) {
            let q = [at(r[0], t[0]), at(r[0], t[1]), at(r[1], t[1]), at(r[1], t[0])];
            for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let j = tri.map(held);
                f.scrap(&tri, &j, Vec3::Z, s);
                let m = tri.map(|p| p * v(-1.0, 1.0, 1.0));
                f.scrap(&[m[2], m[1], m[0]], &[j[2], j[1], j[0]], Vec3::Z, s);
            }
        }
    }
}

// ---------------------------------------------------------------- What they do

/// What a Crease does, as a clip: where the skeleton is and how far it is folded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    /// Lies there as a sheet. One corner moves, if one looks.
    Lie,
    /// Folds itself up: three folds, and a snarl.
    Up,
    /// Comes undone and goes with the wind.
    Beaten,
    /// The fan snaps open, and shut again when the jaws do.
    Bite,
    /// Flat on its belly with the fan open, then over a long way.
    Pounce,
    // ---- Dogear
    /// The first fold: a boat that comes straight on.
    Boat,
    /// The second: a star.
    Star,
    /// The third: he leaps, comes down as the edge of a sheet, and lies flat.
    Blade,
    /// The fourth.
    Greed,
    /// Somebody hangs on his ear, and he comes undone page by page.
    Hang,
}

/// Seconds: how long an act is, from when to when it hurts, from when to when whoever does it is
/// open; and how far it reaches from the middle of the body, in metres for a body of size one.
#[derive(Clone, Copy, Debug)]
pub struct Info {
    pub name: &'static str,
    pub len: f32,
    pub hit: (f32, f32),
    pub open: (f32, f32),
    pub reach: f32,
}

pub const ACTS: [(Act, Info); 10] = [
    (Act::Lie, Info { name: "lie", len: 4.35, hit: (0.0, 0.0), open: (0.0, 0.0), reach: 0.0 }),
    (Act::Up, Info { name: "up", len: 1.15, hit: (0.0, 0.0), open: (0.0, 0.7), reach: 0.0 }),
    (Act::Beaten, Info { name: "beaten", len: 2.6, hit: (0.0, 0.0), open: (0.0, 0.0), reach: 0.0 }),
    (Act::Bite, Info { name: "bite", len: 1.30, hit: (0.62, 0.70), open: (0.70, 1.10), reach: 1.25 }),
    (Act::Pounce, Info { name: "pounce", len: 1.75, hit: (0.80, 1.04), open: (1.04, 1.60), reach: 1.05 }),
    (Act::Boat, Info { name: "boat", len: 1.90, hit: (0.74, 1.06), open: (1.10, 1.55), reach: 0.75 }),
    (Act::Star, Info { name: "star", len: 2.20, hit: (0.74, 1.46), open: (1.50, 1.95), reach: 1.20 }),
    (Act::Blade, Info { name: "blade", len: 5.40, hit: (1.26, 1.34), open: (1.62, 4.35), reach: 0.70 }),
    (Act::Greed, Info { name: "greed", len: 5.00, hit: (0.0, 0.0), open: (1.00, 4.20), reach: 0.0 }),
    (Act::Hang, Info { name: "hang", len: 2.40, hit: (0.0, 0.0), open: (0.0, 2.4), reach: 0.0 }),
];

/// A body at one moment: skeleton, paper, and where it is while the clip carries it, in metres for a
/// body of size one: how high, and how far ahead of where it began.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub stance: Stance,
    pub fold: Fold,
    pub lift: f32,
    pub ahead: f32,
}

/// Quickly there, a little too far, and back.
fn snap(a: f32, b: f32, t: f32) -> f32 {
    ease_out_back(saturate((t - a) / (b - a)))
}
/// There by `a` to `b`, and away again by `c` to `d`.
pub(super) fn while_(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    smoothstep(a, b, t) * smoothstep(d, c, t)
}
/// Blends through stances: when, and which.
pub(super) fn through(keys: &[(f32, Stance)], t: f32) -> Stance {
    let Some(i) = keys.windows(2).position(|k| t < k[1].0) else { return keys[keys.len() - 1].1 };
    let (a, b) = (&keys[i], &keys[i + 1]);
    a.1.lerp(&b.1, smoothstep(a.0, b.0, t))
}

/// How many folds it has made `t` seconds after somebody walked by: each is over in a blink, and
/// between them it holds still long enough to be seen.
pub const UP: f32 = 0.70;
fn folds_up(t: f32) -> f32 {
    snap(0.03, 0.17, t).min(1.08) + snap(0.24, 0.41, t).min(1.05) * (t > 0.24) as u8 as f32 + snap(0.47, 0.64, t) * (t > 0.47) as u8 as f32
}

impl Act {
    pub fn info(self) -> &'static Info {
        &ACTS.iter().find(|a| a.0 == self).unwrap().1
    }
    pub fn named(name: &str) -> Option<Act> {
        ACTS.iter().find(|a| a.1.name == name).map(|a| a.0)
    }
    /// What the body does `t` seconds into it.
    pub fn at(self, t: f32) -> Pose {
        let rest = Stance { jaw: 0.10, ..Default::default() };
        let low = Stance { hips: v(0.0, -0.10, 0.08), spine: v(0.05, 0.0, 0.0), neck: v(0.30, 0.0, 0.0), head: v(-0.36, 0.0, 0.0), ears: 0.6, jaw: 0.35, paws: [v(0.0, 0.0, -0.06), v(0.0, 0.0, -0.02), v(0.0, 0.0, 0.06), v(0.0, 0.0, 0.02)], ..rest };
        let snarl = Stance { hips: v(0.0, -0.05, 0.03), neck: v(0.12, 0.0, 0.0), head: v(-0.14, 0.0, 0.0), ears: 0.3, jaw: 0.95, tail: 0.5, ..low };
        match self {
            Act::Lie => Pose { fold: Fold::FLAT, ..Default::default() },
            Act::Up => {
                let n = folds_up(t);
                let stance = through(&[(0.0, low), (0.47, low), (0.62, Stance { hips: v(0.0, 0.04, 0.0), head: v(0.10, 0.0, 0.0), ..snarl }), (0.72, snarl), (0.92, snarl), (1.15, rest)], t);
                Pose { stance, fold: Fold { undone: 1.0 - n / 3.0, fan: while_(0.66, 0.74, 0.92, 1.10, t), ..Default::default() }, ..Default::default() }
            }
            Act::Beaten => {
                let n = 3.0 - smoothstep(0.10, 0.26, t) - smoothstep(0.36, 0.54, t) - smoothstep(0.62, 0.82, t);
                let stance = through(&[(0.0, rest), (0.10, Stance { hips: v(0.0, 0.02, 0.10), neck: v(-0.45, 0.2, 0.0), head: v(-0.2, 0.0, 0.3), jaw: 0.9, ears: 1.0, ..rest }), (0.26, Stance { hips: v(0.0, -0.10, 0.04), neck: v(0.25, 0.0, 0.0), head: v(0.3, 0.0, 0.0), jaw: 0.5, ears: 1.0, ..rest }), (0.8, low)], t);
                Pose { stance, fold: Fold { undone: 1.0 - n / 3.0, adrift: ease_in_out(saturate((t - 0.95) / 1.65)), ..Default::default() }, ..Default::default() }
            }
            Act::Bite => {
                let wind = Stance { hips: v(0.0, -0.12, 0.20), neck: v(-0.42, 0.0, 0.0), head: v(0.22, 0.0, 0.0), jaw: 0.70, ears: 0.0, tail: 0.7, paws: [v(0.0, 0.0, 0.04), v(0.0, 0.0, 0.10), v(0.0, 0.0, 0.04), v(0.0, 0.0, 0.0)], ..low };
                let gape = Stance { hips: v(0.0, -0.03, -0.20), neck: v(0.30, 0.0, 0.0), head: v(-0.22, 0.0, -0.25), jaw: 1.35, paws: [v(0.0, 0.05, -0.30), v(0.0, 0.0, -0.10), v(0.0, 0.0, 0.10), v(0.0, 0.0, 0.0)], ..low };
                let shut = Stance { hips: v(0.0, -0.09, -0.26), neck: v(0.46, 0.0, 0.0), head: v(-0.36, 0.0, -0.40), jaw: 0.0, paws: [v(0.0, 0.0, -0.32), v(0.0, 0.0, -0.12), v(0.0, 0.0, 0.10), v(0.0, 0.0, 0.0)], ..low };
                let stance = through(&[(0.0, rest), (0.22, wind), (0.52, Stance { hips: v(0.0, -0.14, 0.24), ..wind }), (0.62, gape), (0.67, shut), (0.98, shut), (1.30, rest)], t);
                Pose { stance, fold: Fold { fan: while_(0.05, 0.17, 0.56, 0.64, t), ..Default::default() }, ahead: 0.55 * smoothstep(0.54, 0.66, t), ..Default::default() }
            }
            Act::Pounce => {
                let flat = Stance { hips: v(0.0, -0.30, 0.18), lean: v(0.05, 0.0, 0.0), neck: v(0.20, 0.0, 0.0), head: v(-0.24, 0.0, 0.0), jaw: 0.5, ears: 1.0, tail: 0.9, paws: [v(0.0, 0.0, -0.12), v(0.0, 0.0, -0.08), v(0.0, 0.0, 0.02), v(0.0, 0.0, 0.06)], ..low };
                let fly = Stance { hips: v(0.0, 0.10, 0.0), lean: v(-0.30, 0.0, 0.0), spine: v(-0.22, 0.0, 0.0), neck: v(0.16, 0.0, 0.0), head: v(0.05, 0.0, 0.0), jaw: 1.25, ears: 0.8, paws: [v(0.0, 0.34, -0.36), v(0.0, 0.26, -0.32), v(0.0, 0.10, 0.34), v(0.0, 0.10, 0.30)], curl: [-0.3, -0.3, 1.1, 1.1], tail: 0.6 };
                let land = Stance { hips: v(0.0, -0.17, -0.06), lean: v(0.18, 0.0, 0.0), jaw: 0.0, paws: [v(0.0, 0.0, -0.20), v(0.0, 0.0, -0.12), v(0.0, 0.0, -0.10), v(0.0, 0.0, -0.06)], ..low };
                let k = saturate((t - 0.64) / 0.36);
                let stance = through(&[(0.0, rest), (0.30, flat), (0.60, Stance { hips: v(0.0, -0.33, 0.24), ..flat }), (0.74, fly), (0.94, Stance { lean: v(0.12, 0.0, 0.0), ..fly }), (1.04, land), (1.30, land), (1.75, rest)], t);
                Pose { stance, fold: Fold { fan: while_(0.08, 0.20, 0.58, 0.68, t), ..Default::default() }, lift: 0.85 * 4.0 * k * (1.0 - k), ahead: 2.6 * k }
            }
            _ => dogear::act(self, t),
        }
    }
}

/// A thin line across a sleeve, from an edge one did not see, and what comes out of it in place of
/// blood. Modelled round the lower arm of somebody of ordinary size, elbow to wrist along -Y from the
/// elbow at the origin; the outside of the arm looks along +X.
pub fn paper_cut() -> Mesh {
    let mut b = Builder::new();
    let r = 0.064;
    let at = |a: f32, y: f32, off: f32| v(a.cos() * (r + off), y, a.sin() * (r + off));
    let n = 14;
    let way = |t: f32| lerp(-1.25, 1.05, t);
    let high = |t: f32| -0.120 - 0.052 * t;
    let line: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; at(way(t), high(t), 0.0) }).collect();
    let taper = |k: f32| -> Vec<f32> { (0..=n).map(|i| { let t = i as f32 / n as f32; k * (t * PI).sin().max(0.04).sqrt() }).collect() };
    b.with(cloth(0xf6efe0)).tube(&line, &taper(0.0052), 6, 0.8, Vec3::Y, false);
    let over: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; at(way(t), high(t), 0.0034) }).collect();
    b.with(Mat { rough: 0.30, ..cloth(0x1b2138) }).tube(&over, &taper(0.0034), 6, 0.8, Vec3::Y, false);
    // Three drops, one of which is already on its way.
    for (t, long, big) in [(0.34f32, 0.030f32, 0.0050f32), (0.55, 0.066, 0.0072), (0.80, 0.020, 0.0040)] {
        let (a, y) = (way(t), high(t));
        let run: Vec<Vec3> = (0..=5).map(|i| at(a, y - long * i as f32 / 5.0, 0.0028)).collect();
        b.tube(&run, &[0.0022, 0.0024, 0.0028, big * 0.72, big, big * 0.30], 7, 0.9, Vec3::X, true);
    }
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Paper folds. It does not stretch.
    #[test]
    fn the_sheet_becomes_a_wolf_without_tearing() {
        let far = |p: &[Vec3; 14], a: usize, b: usize| p[a].distance(p[b]);
        let flat = FLAT.map(|p| v(p[0], 0.0, p[1]));
        let worst = |p: &[Vec3; 14]| {
            FACETS.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (far(p, a, b) / far(&flat, a, b) - 1.0).abs()).fold(0.0f32, f32::max)
        };
        for i in 0..=40 {
            let n = i as f32 / 20.0;
            assert!(worst(&sheet_after(n)) < 0.002, "after {n} folds the paper gives by {}", worst(&sheet_after(n)));
        }
        let wolf = WOLF.map(|w| Vec3::from(w.0));
        assert!(worst(&wolf) < 0.12, "on the wolf it gives by {}", worst(&wolf));
    }

    #[test]
    fn every_joint_has_its_place() {
        let q = Quad::default();
        let g = q.solve(&Stance::default());
        for which in 0..COUNT {
            let mesh = crease(which);
            let most = mesh.verts.iter().flat_map(|v| v.joints).max().unwrap() as usize;
            assert!(most < joint_count(which), "{which}: joint {most}");
            println!("{which}: {} triangles, {} joints", mesh.tris(), joint_count(which));
            for (act, info) in ACTS {
                for k in 0..=30 {
                    let p = act.at(info.len * k as f32 / 30.0);
                    let g = q.solve(&p.stance);
                    let mut out = vec![];
                    joints(which, &q, &g, &[joint(&Mat4::IDENTITY); 5], &p.fold, k as f32 * 0.1, &Mat4::IDENTITY, &mut out);
                    assert_eq!(out.len(), joint_count(which));
                    assert!(out.iter().flatten().flatten().all(|x| x.is_finite() && x.abs() < 20.0), "{}: {k}", info.name);
                }
            }
        }
        let _ = g;
    }

    /// Nothing that hurts comes without a warning, and whoever has struck stands open for a moment.
    #[test]
    fn blows_are_announced() {
        for (_, i) in ACTS {
            assert!(i.hit.1 == 0.0 || i.hit.0 >= 0.6, "{}: {}", i.name, i.hit.0);
            assert!(i.hit.1 == 0.0 || i.open.1 - i.open.0 >= 0.4, "{}", i.name);
            assert!(i.open.1 <= i.len && i.hit.1 <= i.len);
        }
    }
}
