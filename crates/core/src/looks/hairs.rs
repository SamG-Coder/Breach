//! Haircuts. Each is a drawing of its own, made for its outline from the front, from the side and
//! from behind; what the sliders change is only how long and how full it is.
//!
//! Places on a head are millimetres from its middle, to the right, up and forward, and roots are
//! degrees round from the front and up from the horizon, as everywhere in `head.rs`.

use super::coils;
use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::bone::*;
use glam::{Quat, Vec2, Vec3};

pub struct Style {
    pub name: &'static str,
    /// 0 none, 1 short, 2 to the chin, 3 to the shoulders, 4 down the back.
    pub length: u8,
    /// It grows in coils.
    pub coiled: bool,
    pub(super) grow: fn(&mut Salon),
}

const fn style(name: &'static str, length: u8, coiled: bool, grow: fn(&mut Salon)) -> Style {
    Style { name, length, coiled, grow }
}

pub static STYLES: [Style; 27] = [
    style("Crop", 1, false, crop),
    style("Side part", 1, false, side_part),
    style("Swept back", 1, false, swept_back),
    style("Curtains", 2, false, curtains),
    style("Tousled", 1, false, tousled),
    style("Spikes", 1, false, spikes),
    style("Bob", 2, false, bob),
    style("Shag", 3, false, shag),
    style("Long, cut straight", 4, false, straight),
    style("Long waves", 4, false, waves),
    style("High tail", 4, false, high_tail),
    style("Low tail", 3, false, low_tail),
    style("Two tails", 4, false, two_tails),
    style("One braid", 4, false, one_braid),
    style("Topknot", 1, false, topknot),
    style("Undercut", 2, false, undercut),
    style("Bun and pencil", 2, false, bun),
    style("Shaved", 0, false, shaved),
    style("Headscarf", 0, false, headscarf),
    style("Afro", 2, true, coils::afro),
    style("Short coils", 1, true, coils::short),
    style("Twists", 2, true, coils::twists),
    style("Locs", 4, true, coils::locs),
    style("Cornrows and a puff", 2, true, coils::rows),
    style("Two puffs", 2, true, coils::puffs),
    style("Long braids", 4, true, coils::braids),
    style("Ringlets", 3, true, coils::ringlets),
];

/// Where a cut stands in the list.
pub fn find(name: &str) -> u8 {
    STYLES.iter().position(|s| s.name == name).expect("a haircut") as u8
}

/// How a second colour is put into it.
pub static WAYS: [&str; 7] = ["None", "One strand", "Both sides of the face", "Tips", "Underneath", "One half", "Streaks"];

/// The chair, and everything within reach.
pub struct Salon<'a> {
    pub b: &'a mut Body,
    pub hair: Hair,
    pub skin: u32,
    /// Shorter to longer and flat to full, each from -1 to 1.
    pub long: f32,
    pub full: f32,
    pub way: u8,
    /// What it is tied with.
    pub ribbon: Mat,
}

/// A long point, which is what nearly all of them are.
fn l(root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32) -> Lock {
    lock(root, tip, w, puff).bend(bend).fine()
}
/// A lock that lies along the head from one place on it to another, with its point `off`
/// millimetres over the skin.
fn lay(from: [f32; 2], to: [f32; 2], off: f32, w: f32, puff: f32) -> Lock {
    let p = over(to[0], to[1], off) * 1000.0;
    lock(from, [p.x, p.y, -p.z], w, puff).fine()
}
/// A row of them side by side, from an angle to an angle, each a little different.
fn row(n: usize, az: [f32; 2], el: [f32; 2], off: f32, w: f32, puff: f32, turn: f32) -> Vec<Lock> {
    (0..n)
        .map(|i| {
            let j = |k: usize| ((i * 7 + k * 5 + n) % 11) as f32 / 5.0 - 1.0;
            let a = lerp(az[0], az[1], (i as f32 + 0.5) / n as f32) + 3.0 * j(0);
            lay([a, el[0] + 3.0 * j(1)], [a + turn + 4.0 * j(2), el[1] + 5.0 * j(3)], off * (1.0 + 0.30 * j(4)), w * (1.0 + 0.12 * j(5)), puff + j(6)).bend(3.0 * j(7))
        })
        .collect()
}
/// What lies under a fringe at the temples, so that no bare skin shows between locks that part.
fn under() -> Vec<Lock> {
    both(&[l([36.0, 63.0], [58.0, 6.0, front(58.0, 6.0) + 4.0], 14.0, 6.5, -6.0), l([48.0, 56.0], [73.0, -8.0, 44.0], 13.0, 6.0, -5.0)])
}
/// Nobody is the same on both sides.
fn loose(v: Vec<Lock>, mm: f32) -> Vec<Lock> {
    v.into_iter()
        .enumerate()
        .map(|(i, k)| {
            let j = |q: usize| ((i * 7 + q * 5) % 11) as f32 / 5.0 - 1.0;
            Lock { tip: k.tip + v3(j(0), j(1) * 1.3, j(2) * 0.6) * mm, w: k.w * (1.0 + 0.10 * j(3)), bend: k.bend + 0.5 * mm * j(4), ..k }
        })
        .collect()
}

impl Salon<'_> {
    /// Millimetres somebody else would call "a little off the ends".
    fn mm(&self, longest: f32) -> f32 {
        longest * self.long
    }
    fn on(&self, p: [f32; 3]) -> Vec3 {
        self.b.head() + v3(p[0], p[1], -p[2]) * 0.001 * self.b.build.head
    }

    /// Hair of one body with these locks growing out of it: how thick it lies, where it parts and
    /// how high it begins.
    pub fn grow(&mut self, full: f32, part: f32, recede: f32, mut locks: Vec<Lock>) {
        let more = 1.0 + 0.32 * self.full;
        let k = Hair { full: full * more, part, recede, ..self.hair };
        for q in &mut locks {
            q.puff *= lerp(1.0, more, 0.8);
        }
        self.colour(&mut locks);
        self.b.hair(&k, &locks);
    }

    /// The second colour, where it belongs strand by strand.
    fn colour(&self, locks: &mut Vec<Lock>) {
        let front = |k: &Lock| k.tip.z > 60.0 && k.tip.x.abs() > 8.0;
        match self.way {
            1 => {
                // The longest one that hangs over the brow, laid on top of all others.
                let best = locks.iter().filter(|k| front(k) && !k.spike).min_by(|a, b| (a.tip.y + 0.25 * (a.tip.x - 30.0).abs()).total_cmp(&(b.tip.y + 0.25 * (b.tip.x - 30.0).abs())));
                if let Some(k) = best.copied() {
                    locks.push(Lock { puff: k.puff + 5.0, w: k.w * 0.92, tip: k.tip + v3(0.0, -7.0, 5.0), ..k }.dyed());
                }
            }
            2 => {
                for side in [-1.0f32, 1.0] {
                    let best = locks.iter().filter(|k| k.tip.x * side > 48.0 && k.tip.z > 6.0).min_by(|a, b| (a.tip.y - 0.8 * a.tip.z).total_cmp(&(b.tip.y - 0.8 * b.tip.z)));
                    if let Some(k) = best.copied() {
                        locks.push(Lock { puff: k.puff + 4.0, w: k.w * 1.04, tip: k.tip + v3(1.5 * side, -4.0, 5.0), ..k }.dyed());
                    }
                }
            }
            4 => locks.iter_mut().filter(|k| k.root[0].abs() > 58.0 && k.root[1] < 46.0).for_each(|k| k.dyed = true),
            6 => locks.iter_mut().filter(|k| k.root[1] > 44.0).step_by(3).for_each(|k| k.dyed = true),
            _ => {}
        }
    }

    /// Hair so short that it is a colour rather than a shape: how thick, and of what, for every
    /// place, down to the hairline.
    pub fn shell(&mut self, recede: f32, thick: &dyn Fn(f32, f32) -> f32, mat: &dyn Fn(f32, f32) -> Mat) {
        let hs = self.b.build.head;
        let h = self.b.head();
        let (cols, rows) = (96usize, 14usize);
        let at = |az: f32, v: f32| {
            let el = lerp(90.0, hairline(az, recede), v);
            (el, over(az, el, thick(az, el) * (1.0 - v.powf(6.0)) + 0.9))
        };
        let mut b = Builder::new();
        for j in 0..=rows {
            for i in 0..=cols {
                let az = i as f32 / cols as f32 * 360.0 - 180.0;
                let v = j as f32 / rows as f32;
                let (el, p) = at(az, v);
                b.with(mat(az, el));
                b.vert(h + p * hs, (toward(az, el) / SKULL_R).normalize(), Vec2::new(0.0, 0.0));
                if i < cols && j < rows {
                    let q = (j * (cols + 1) + i) as u32;
                    b.quad_idx(q, q + 1, q + cols as u32 + 2, q + cols as u32 + 1);
                }
            }
        }
        let from = self.b.mesh.verts.len();
        self.b.attach(HEAD, b);
        // The skin goes on under it: no line between the two.
        self.b.mesh.pen(from, 0.0);
    }
    /// What a razor leaves: skin with a shadow on it.
    pub fn stubble(&self, much: f32) -> Mat {
        let (s, k) = (hex(self.skin), hex(self.hair.root).lerp(hex(self.hair.tip), 0.35));
        Mat { color: s.lerp(k, much), ..skin(self.skin) }
    }

    /// Hair that hangs and swings: `n` locks side by side on one string, `w` wide in all. It begins
    /// at `at` and runs along `dir`, its good side turned to `out`.
    ///
    /// If it is `tied`, it starts from one point and arches that far away from the head.
    #[allow(clippy::too_many_arguments)]
    fn mane(&mut self, at: [f32; 3], dir: Vec3, out: Vec3, len: f32, w: f32, n: usize, stiff: f32, tied: f32, wave: [f32; 2]) {
        let links = 5;
        let from = self.on(at);
        let (dir, out) = (dir.normalize(), out.normalize());
        let len = len * (1.0 + 0.30 * self.long);
        let w = w * (1.0 + 0.20 * self.full);
        let base = self.b.hair_chain(from, dir, len, links, stiff);
        let hs = self.b.build.head;
        let h = self.b.head();
        let side = dir.cross(out).normalize();
        let high = |p: Vec3| 0.5 + (p.y - h.y) / hs / 0.2;
        let mut b = Builder::new();
        for layer in 0..2 {
            let m = if layer == 0 { n } else { n - 1 };
            for i in 0..m {
                let x = if m > 1 { (i as f32 + 0.5) / m as f32 * 2.0 - 1.0 } else { 0.0 };
                let l = len * [1.0, 0.88, 0.96, 0.82, 0.92][(i * 2 + layer * 2) % 5] * (1.0 - 0.10 * x * x) * if layer == 0 { 1.0 } else { 0.90 };
                let line = |t: f32| {
                    let swell = 0.62 + 0.50 * (t * 2.6).sin().max(0.0) - 0.22 * smoothstep(0.55, 1.0, t);
                    let swell = if tied > 0.0 { lerp(0.16, swell, smoothstep(0.0, 0.30, t)) } else { swell };
                    let arch = tied * (smoothstep(0.0, 0.16, t) - 0.35 * smoothstep(0.25, 0.8, t));
                    let sway = wave[0] * 0.001 * (l * t * 1000.0 * TAU / wave[1].max(1.0) + 0.8 * layer as f32 + 0.35 * x).sin() * smoothstep(0.05, 0.35, t);
                    from + dir * l * t + side * (x * w * swell + sway) + out * (arch + (0.012 + layer as f32 * 0.010 + 0.016 * (t * 5.0 + x).sin() * t - 0.030 * x * x * (1.0 - 0.5 * t)) * w * 6.0)
                };
                let steps = if wave[0] > 0.0 { 26 } else { 14 };
                let ts: Vec<f32> = (0..=steps).map(|j| 1.0 - (1.0 - j as f32 / steps as f32).powf(1.2)).collect();
                let pts: Vec<Vec3> = ts.iter().map(|t| line(*t)).collect();
                let outs = vec![(out + side * x * 0.5).normalize(); steps + 1];
                let ww = w * 1.65 / m as f32;
                let cut = Cut { w: ww, thick: ww * 0.42, root: 0.12, hold: 0.52, own: 0.42, fine: 1.0, dense: 1.2 };
                let dyed = match self.way {
                    4 => layer == 0,
                    6 => i % 3 == 1,
                    _ => false,
                };
                let hair = if dyed { Hair { root: self.hair.streak, tip: self.hair.streak, ..self.hair } } else { self.hair };
                strand(&mut b, &ts, &pts, &outs, cut, 400 + i + layer * n, &|_| (out + side * x * 0.6).normalize(), &high, &|t| hair.mat(0.2 + t * 0.8));
            }
        }
        self.b.hang(b, base, from, dir, len, links, 0.9);
    }

    /// A tail: it leaves its tie the way the tie points, thinks better of it and falls. It is as thick
    /// from the side as from behind, `r` millimetres to either side where it is fullest.
    #[allow(clippy::too_many_arguments)]
    fn tail(&mut self, at: [f32; 3], out: Vec3, down: Vec3, len: f32, tie: f32, r: f32, wave: [f32; 2]) {
        let hs = self.b.build.head;
        let h = self.b.head();
        let from = self.on(at);
        let (out, down) = (out.normalize(), down.normalize());
        let len = len * (1.0 + 0.30 * self.long);
        let r = r * 0.001 * hs * (1.0 + 0.26 * self.full);
        let tie = tie * 0.001 * hs;
        let links = 5;
        let base = self.b.hair_chain(from, down, len, links, 1.9);
        let high = |p: Vec3| 0.5 + (p.y - h.y) / hs / 0.2;
        // How far out it gets before it falls.
        let far = 0.050 * hs + 0.6 * r;
        let way = |t: f32| { let k = 1.0 - (-t * 10.0).exp(); from + out * far * k + down * len * (t - k * 0.085) };
        let side = out.cross(down).normalize_or(Vec3::X);
        let fat = |t: f32| lerp(tie * 0.72, r, smoothstep(0.02, 0.26, t)) * (1.0 - 0.62 * smoothstep(0.42, 1.0, t));
        let mut b = Builder::new();
        let mut id = 380;
        for (layer, n) in [(0usize, 6usize), (1, 9)] {
            for i in 0..n {
                id += 1;
                let j = |k: usize| ((i * 7 + k * 5 + layer * 3) % 11) as f32 / 5.0 - 1.0;
                let a = (i as f32 + 0.5 * layer as f32) / n as f32 * TAU;
                let k = if layer == 0 { 0.42 } else { 1.0 };
                let l = 1.0 - 0.13 * (0.5 + 0.5 * j(1)) + if layer == 0 { 0.07 } else { 0.0 };
                let place = |t: f32| {
                    let q = t * l;
                    let d = (way(q + 0.01) - way(q - 0.01)).normalize_or(down);
                    let up = side.cross(d).normalize_or(out);
                    let e = side * a.cos() + up * a.sin() * 0.82;
                    let sway = wave[0] * 0.001 * (len * q * 1000.0 * TAU / wave[1].max(1.0) + 0.5 * a.sin()).sin() * smoothstep(0.06, 0.3, t);
                    (way(q) + e * fat(q) * k + side * (sway + 0.10 * r * j(2) * t), e)
                };
                let steps = if wave[0] > 0.0 { 24 } else { 15 };
                let ts: Vec<f32> = (0..=steps).map(|j| 1.0 - (1.0 - j as f32 / steps as f32).powf(1.2)).collect();
                let pts: Vec<Vec3> = ts.iter().map(|t| place(*t).0).collect();
                let outs: Vec<Vec3> = ts.iter().map(|t| place(*t).1.normalize_or(out)).collect();
                let ww = TAU * r / n as f32 * if layer == 0 { 0.42 } else { 0.66 };
                let cut = Cut { w: ww, thick: ww * 0.50, root: 0.34, hold: 0.50, own: 0.45, fine: 1.0, dense: 1.2 };
                let dyed = match self.way {
                    4 => layer == 0,
                    6 => i % 3 == 1,
                    _ => false,
                };
                let hair = if dyed { Hair { root: self.hair.streak, tip: self.hair.streak, ..self.hair } } else { self.hair };
                let mid = outs[steps / 3];
                strand(&mut b, &ts, &pts, &outs, cut, id, &|_| mid, &high, &|t| hair.mat(0.2 + t * 0.8));
            }
        }
        self.b.hang(b, base, from, down, len, links, 0.9);
        // What holds it, and the hair that goes through.
        let x = out.cross(Vec3::Y).normalize_or(Vec3::X);
        let y = x.cross(out);
        let mut m = Builder::new();
        m.with(self.hair.mat(0.25).model(model::STANDARD));
        let neck: Vec<Vec3> = [-0.010f32, 0.004, 0.018, 0.034].iter().map(|o| from + out * *o * hs).collect();
        m.tube(&neck, &[tie * 1.25, tie * 0.92, tie * 0.98, tie * 1.15], 12, 1.0, y, true);
        m.with(self.ribbon);
        let ring: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; from + out * 0.008 * hs + (x * a.sin() + y * a.cos()) * tie }).collect();
        m.tube(&ring, &[0.0058 * hs; 19], 8, 1.0, out, false);
        self.b.attach(HEAD, m);
    }

    /// A band round something that stands up.
    fn tie(&mut self, at: [f32; 3], out: Vec3, r: f32) {
        let hs = self.b.build.head;
        let from = self.on(at);
        let out = out.normalize();
        let x = out.cross(Vec3::Z).normalize_or(Vec3::X);
        let y = x.cross(out);
        let mut m = Builder::new();
        m.with(self.ribbon);
        let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; from + (x * a.sin() + y * a.cos()) * r * 0.001 * hs }).collect();
        m.tube(&ring, &[0.0052 * hs; 17], 8, 1.0, out, false);
        self.b.attach(HEAD, m);
    }

    /// A plait from a place on the head.
    fn plait(&mut self, at: [f32; 3], dir: Vec3, out: Vec3, len: f32, w: f32) {
        let (from, len) = (self.on(at), len * (1.0 + 0.28 * self.long));
        let k = self.hair;
        self.b.braid(&k, from, dir.normalize(), out.normalize(), len, w * (1.0 + 0.15 * self.full), self.ribbon);
    }

    /// The other colour from the middle of the head to one side, for everything that has grown since.
    fn halve(&mut self, from: usize) {
        let (r0, t0) = (hex(self.hair.root), hex(self.hair.tip));
        let new = hex(self.hair.streak);
        let (dark, light) = (lum(r0), lum(t0).max(lum(r0) + 1e-3));
        for v in &mut self.b.mesh.verts[from..] {
            if v.v.mat[0] >> 5 == model::LOCK && v.v.pos[0] < 0.0 {
                let c = Vec3::from_array([0, 1, 2].map(|i| (v.v.color[i] as f32 / 255.0).powi(2)));
                let t = saturate((lum(c) - dark) / (light - dark));
                let c = new * lerp(0.42, 1.05, t);
                let p = Mat::new(c, 0, 0.0).pack_color(0.0);
                v.v.color[..3].copy_from_slice(&p[..3]);
            }
        }
    }
}

fn lum(c: Vec3) -> f32 {
    c.dot(v3(0.2126, 0.7152, 0.0722))
}

/// Grows, cuts and dyes it.
pub fn cut(s: &mut Salon, which: u8) {
    if s.way == 3 {
        s.hair.dip = 0.40;
    }
    let from = s.b.mesh.verts.len();
    (STYLES[which as usize].grow)(s);
    if s.way == 5 {
        s.halve(from);
    }
}

const DOWN: Vec3 = Vec3::NEG_Y;

// ---------------------------------------------------------------- Short

/// Close at the sides, a hand's breadth on top, pushed forward with wet fingers.
fn crop(s: &mut Salon) {
    let k = 1.0 + 0.35 * s.long;
    let mut v = row(9, [112.0, 248.0], [-14.0, -40.0], 2.0, 9.0, 3.0, 0.0);
    v.extend(row(9, [100.0, 260.0], [16.0, -18.0], 4.0, 13.0, 6.0, 0.0));
    v.extend(row(9, [96.0, 264.0], [42.0, 6.0], 7.0 * k, 15.0, 10.0, 0.0));
    v.extend(both(&[lay([64.0, 30.0], [70.0, -8.0], 3.0, 8.0, 5.0), lay([78.0, 46.0], [84.0, 6.0], 5.0, 13.0, 9.0), lay([98.0, 46.0], [100.0, 8.0], 5.0, 13.0, 9.0), lock([64.0, 12.0], [74.0, -30.0, 27.0], 7.0, 4.0).fine()]));
    v.extend(row(8, [104.0, 256.0], [70.0, 32.0], 12.0 * k, 16.0, 15.0, 8.0).into_iter().map(|q| q.split(2, 16.0).flip(6.0)));
    // On top it goes forward and stands up where it ends.
    for (az, el, x, y, z, w, bend) in [
        (150.0f32, 72.0f32, 64.0f32, 72.0f32, 30.0f32, 14.0f32, 6.0f32), (170.0, 70.0, 40.0, 96.0, 40.0, 15.0, 5.0), (190.0, 70.0, -28.0, 100.0, 44.0, 15.0, -5.0), (212.0, 72.0, -60.0, 78.0, 30.0, 14.0, -6.0),
        (120.0, 78.0, 55.0, 48.0, 62.0, 13.0, 5.0), (90.0, 82.0, 35.0, 66.0, 74.0, 13.0, 6.0), (40.0, 86.0, 15.0, 50.0, 84.0, 13.0, 6.0), (300.0, 84.0, -7.0, 68.0, 80.0, 12.0, -4.0), (280.0, 82.0, -28.0, 51.0, 80.0, 13.0, -5.0), (250.0, 78.0, -51.0, 58.0, 62.0, 13.0, -6.0),
    ] {
        v.push(l([az, el], [x, y + 6.0 * (1.0 - k), z + 4.0 * k], w, 15.0, bend).split(2, 15.0).flip(8.0 * k));
    }
    // Short points along the forehead under them.
    v.extend(loose(pointed(fringe(&[[-54.0, 34.0, 9.0], [-40.0, 41.0, 10.0], [-26.0, 37.0, 10.0], [-12.0, 43.0, 9.0], [2.0, 38.0, 10.0], [16.0, 43.0, 9.0], [30.0, 38.0, 10.0], [44.0, 40.0, 10.0], [57.0, 32.0, 9.0]].map(|[x, y, w]| [x, y - s.mm(14.0), w]), 0.0, 8.0)), 3.0));
    v.extend(loose(both(&[l([46.0, 58.0], [70.0, 12.0, 44.0], 11.0, 9.0, 3.0), l([52.0, 48.0], [75.0, -4.0, 32.0], 9.0, 8.0, 3.0)]), 3.0));
    s.grow(10.0, 0.0, 1.0, v);
}

/// The haircut of somebody who has an appointment.
fn side_part(s: &mut Salon) {
    let mm = s.mm(12.0);
    let mut v = row(9, [110.0, 250.0], [-16.0, -42.0], 1.6, 9.0, 3.0, 0.0);
    v.extend(row(8, [98.0, 262.0], [14.0, -20.0], 3.0, 14.0, 6.0, 0.0));
    v.extend(row(8, [96.0, 264.0], [50.0, 4.0], 6.0, 17.0, 12.0, 0.0));
    v.extend(both(&[lay([64.0, 28.0], [71.0, -8.0], 2.6, 8.0, 5.0), lay([80.0, 40.0], [92.0, 4.0], 4.0, 14.0, 8.0), lock([64.0, 12.0], [74.0, -28.0, 27.0], 7.0, 4.0).fine()]));
    // From the parting over the top, and back at the end of it.
    v.extend([
        l([-28.0, 80.0], [74.0, 52.0, -52.0], 18.0, 19.0, -8.0).split(2, 16.0),
        l([-28.0, 74.0], [84.0, 40.0, -20.0], 18.0, 21.0, -10.0).split(2, 16.0),
        l([-28.0, 68.0], [86.0, 28.0 - mm * 0.4, 10.0], 17.0, 22.0, -12.0).split(2, 14.0),
        l([-27.0, 62.0], [79.0, 18.0 - mm, 38.0], 16.0, 23.0, -14.0).split(2, 14.0),
        l([-26.0, 57.0], [66.0, 26.0 - mm, 64.0], 15.0, 23.0, -14.0).split(2, 13.0),
        l([-25.0, 52.0], [45.0, 34.0 - mm, 84.0], 13.0, 22.0, -11.0).split(2, 11.0),
        l([-24.0, 48.0], [21.0, 41.0 - mm * 0.6, 93.0], 11.0, 19.0, -7.0),
        // The short side of it.
        l([-33.0, 76.0], [-74.0, 40.0, -44.0], 15.0, 14.0, 6.0),
        l([-33.0, 68.0], [-82.0, 22.0, -10.0], 15.0, 14.0, 7.0),
        l([-33.0, 60.0], [-79.0, 12.0, 18.0], 13.0, 13.0, 7.0),
        l([-33.0, 53.0], [-71.0, 16.0, 44.0], 11.0, 12.0, 6.0),
        // One of them has not read the contract.
        l([-20.0, 58.0], [31.0, 14.0 - mm, 96.0], 5.0, 26.0, -8.0),
    ]);
    s.grow(12.0, -30.0, 2.0, v);
}

/// Combed straight back, with something in it that shines.
fn swept_back(s: &mut Salon) {
    let mm = s.mm(16.0);
    let mut v = vec![];
    for (i, az) in [-74.0f32, -60.0, -46.0, -33.0, -20.0, -7.0, 7.0, 20.0, 33.0, 46.0, 60.0, 74.0].into_iter().enumerate() {
        let j = [0.0, 5.0, -3.0, 3.0][i % 4];
        v.push(Lock { hold: 0.55, ..l([az, 49.0 - az.abs() * 0.50], [az * 1.12, 18.0 + 30.0 * (1.0 - az.abs() / 74.0) + j, -118.0 + az.abs() * 0.52 - mm * 0.4], 13.0, 17.0 - az.abs() * 0.10 + j * 0.3, az * 0.10) }.flip(4.0));
    }
    for (i, az) in [-52.0f32, -30.0, -10.0, 10.0, 30.0, 52.0].into_iter().enumerate() {
        v.push(Lock { hold: 0.55, ..l([az, 72.0], [az * 1.35, 30.0 - (i % 2) as f32 * 14.0, -128.0 + az.abs() * 0.5 - mm * 0.6], 16.0, 21.0, az * 0.12) }.split(2, 17.0).flip(6.0));
    }
    v.extend(both(&[
        Lock { hold: 0.5, ..l([64.0, 14.0], [80.0, -22.0, -52.0], 11.0, 9.0, -4.0) },
        Lock { hold: 0.5, ..l([70.0, 2.0], [66.0, -48.0, -78.0], 11.0, 8.0, -4.0) },
        Lock { hold: 0.5, ..l([112.0, -8.0], [46.0, -70.0 - mm, -88.0], 13.0, 7.0, -3.0) }.split(2, 13.0).flip(6.0),
        Lock { hold: 0.5, ..l([140.0, -30.0], [18.0, -80.0 - mm, -92.0], 13.0, 6.0, -2.0) }.split(2, 13.0).flip(6.0),
    ]));
    v.extend([l([9.0, 47.0], [23.0, 9.0 - mm, 103.0], 4.6, 13.0, 9.0), l([15.0, 46.0], [36.0, -14.0 - mm, 96.0], 3.8, 12.0, 11.0)]);
    s.grow(13.0, 0.0, 4.0, v);
}

/// Got up, was late.
fn tousled(s: &mut Salon) {
    let mm = s.mm(14.0);
    let w = |q: Lock| q.wave(3.0, 58.0);
    let mut v: Vec<Lock> = row(8, [112.0, 248.0], [-6.0, -44.0], 8.0, 14.0, 6.0, 6.0).into_iter().map(|q| Lock { tip: q.tip + v3(0.0, -12.0 - mm, 0.0), ..q }.split(2, 16.0).flip(6.0)).collect();
    v.extend(row(8, [92.0, 268.0], [40.0, -10.0], 17.0, 20.0, 13.0, -9.0).into_iter().map(|q| w(q).split(2, 24.0).flip(13.0)));
    v.extend(row(7, [84.0, 276.0], [62.0, 20.0], 25.0, 23.0, 19.0, 12.0).into_iter().map(|q| w(q).split(3, 32.0).flip(13.0)));
    v.extend(row(6, [70.0, 290.0], [80.0, 48.0], 30.0, 22.0, 23.0, -14.0).into_iter().map(|q| q.split(2, 26.0).flip(10.0)));
    v.extend(loose(both(&[
        l([64.0, 38.0], [77.0, -46.0 - mm, 30.0], 9.0, 10.0, -3.0).split(2, 8.0),
        w(l([78.0, 54.0], [93.0, -22.0 - mm, 10.0], 17.0, 17.0, 6.0)).split(2, 22.0).flip(10.0),
        l([100.0, 70.0], [104.0, 26.0, -14.0], 18.0, 20.0, 8.0).split(2, 22.0).flip(9.0),
    ]), 6.0));
    // What stands up stands up to one side: he sleeps on the other.
    v.extend([
        l([150.0, 66.0], [58.0, 132.0, -10.0], 12.0, 20.0, 16.0).spike(),
        l([172.0, 62.0], [16.0, 142.0, -30.0], 13.0, 20.0, 15.0).spike(),
        l([196.0, 62.0], [-30.0, 130.0, -46.0], 12.0, 20.0, 12.0).spike(),
        l([120.0, 60.0], [92.0, 104.0, -12.0], 12.0, 20.0, 14.0).spike(),
    ]);
    v.extend(fall([160.0, 74.0], &[[68.0, -26.0 - mm, 10.0, 7.0], [55.0, 2.0 - mm * 0.6, 13.0, 9.0], [40.0, 12.0, 13.0, 9.0], [25.0, -6.0 - mm, 13.0, 9.0], [9.0, 14.0, 12.0, 6.0], [-4.0, 2.0 - mm * 0.6, 11.0, 5.0], [-19.0, 22.0, 12.0, -4.0], [-34.0, 4.0 - mm * 0.6, 13.0, -8.0], [-49.0, 14.0, 12.0, -8.0], [-60.0, -8.0 - mm * 0.6, 12.0, -7.0], [-70.0, -34.0 - mm, 9.0, -6.0]], 20.0).into_iter().map(w));
    s.grow(17.0, 0.0, 0.0, v);
}

/// It has its own weather.
fn spikes(s: &mut Salon) {
    let k = 1.0 + 0.22 * s.long;
    let mut v = row(7, [118.0, 242.0], [-8.0, -46.0], 6.0, 13.0, 5.0, 0.0);
    // Broad where they begin and straight to the point: a mountain range, not a palm tree.
    let spike = |az: f32, el: f32, tip: [f32; 3], w: f32, bend: f32| Lock { hold: 0.12, ..l([az, el], [tip[0] * k, 16.0 + (tip[1] - 16.0) * k, -16.0 + (tip[2] + 16.0) * k], w, 12.0, bend).spike() };
    v.extend([
        spike(176.0, 80.0, [14.0, 176.0, -74.0], 34.0, 10.0),
        spike(148.0, 70.0, [78.0, 152.0, -74.0], 32.0, 10.0),
        spike(210.0, 70.0, [-60.0, 162.0, -86.0], 33.0, -10.0),
        spike(122.0, 56.0, [116.0, 104.0, -62.0], 30.0, 10.0),
        spike(236.0, 56.0, [-112.0, 114.0, -68.0], 30.0, -10.0),
        spike(104.0, 36.0, [124.0, 48.0, -52.0], 26.0, 8.0),
        spike(256.0, 36.0, [-126.0, 58.0, -50.0], 26.0, -8.0),
        spike(168.0, 52.0, [44.0, 96.0, -162.0], 33.0, 8.0),
        spike(198.0, 46.0, [-40.0, 66.0, -170.0], 32.0, -8.0),
        spike(146.0, 34.0, [86.0, 34.0, -142.0], 29.0, 8.0),
        spike(216.0, 30.0, [-88.0, 14.0, -140.0], 29.0, -8.0),
        spike(180.0, 20.0, [8.0, 2.0, -160.0], 28.0, 5.0),
        spike(160.0, 2.0, [42.0, -50.0, -128.0], 22.0, 5.0),
        spike(202.0, 0.0, [-44.0, -46.0, -126.0], 22.0, -5.0),
        spike(30.0, 78.0, [48.0, 150.0, 2.0], 27.0, 9.0),
        spike(-24.0, 78.0, [-30.0, 158.0, -8.0], 28.0, -9.0),
        spike(58.0, 62.0, [94.0, 112.0, 4.0], 25.0, 9.0),
        spike(-60.0, 62.0, [-88.0, 118.0, -2.0], 25.0, -9.0),
    ]);
    v.extend(loose(both(&[
        l([64.0, 34.0], [79.0, -50.0, 30.0], 10.0, 11.0, -4.0),
        l([76.0, 44.0], [104.0, -14.0, 14.0], 14.0, 15.0, 6.0).flip(8.0),
        l([92.0, 30.0], [108.0, -22.0, -26.0], 14.0, 13.0, 5.0).flip(9.0),
    ]), 4.0));
    v.extend(fall([176.0, 74.0], &[[66.0, -14.0, 11.0, 6.0], [50.0, 12.0, 14.0, 7.0], [30.0, -2.0, 14.0, 7.0], [12.0, 18.0, 12.0, 6.0], [-6.0, -10.0, 13.0, -5.0], [-26.0, 16.0, 13.0, -6.0], [-46.0, 0.0, 14.0, -7.0], [-65.0, -20.0, 11.0, -6.0]], 17.0));
    s.grow(17.0, 0.0, 0.0, v);
}

/// Long on one side, and nothing but a shadow on the other.
fn undercut(s: &mut Salon) {
    let mm = s.mm(26.0);
    let (low, high) = (s.stubble(0.50), s.stubble(0.72));
    s.shell(0.0, &|_, _| 1.0, &|_, el| Mat { color: low.color.lerp(high.color, smoothstep(-20.0, 34.0, el)), ..low });
    let mut v = vec![];
    // All of it comes from a line high on the right and lies down to the left.
    for (i, (az, el, x, y, z, w)) in [
        (24.0f32, 50.0f32, -22.0f32, 16.0f32, 94.0f32, 12.0f32), (25.0, 55.0, -42.0, 0.0, 88.0, 14.0), (27.0, 60.0, -58.0, -26.0, 74.0, 15.0), (30.0, 65.0, -72.0, -58.0, 56.0, 16.0), (36.0, 70.0, -84.0, -74.0, 32.0, 17.0), (48.0, 74.0, -93.0, -66.0, 4.0, 18.0), (72.0, 76.0, -96.0, -56.0, -24.0, 18.0),
        (110.0, 76.0, -88.0, -50.0, -54.0, 18.0), (138.0, 72.0, -68.0, -44.0, -84.0, 18.0), (152.0, 66.0, -40.0, -30.0, -108.0, 17.0), (162.0, 58.0, -10.0, -14.0, -118.0, 15.0), (164.0, 48.0, 16.0, 4.0, -118.0, 12.0),
    ]
    .into_iter()
    .enumerate()
    {
        let j = [0.0, 6.0, -5.0, 3.0][i % 4];
        v.push(l([az, el], [x, y + j - mm * smoothstep(20.0, -40.0, y), z], w, 24.0 - 0.6 * (i as f32 - 5.0).abs(), 13.0).split(2, 15.0).flip(5.0));
        if i % 2 == 0 {
            v.push(l([az + 4.0, el + 4.0], [x * 0.86, y + 22.0, z * 0.96], w * 0.9, 28.0, 14.0).split(2, 14.0).flip(4.0));
        }
    }
    s.top(16.0, v, |az, el| smoothstep(30.0, 52.0, el + 0.18 * -az.clamp(-90.0, 90.0)));
}

/// The rest is shaved, and what is left has been tied up out of the way.
fn topknot(s: &mut Salon) {
    let (low, high) = (s.stubble(0.42), s.stubble(0.80));
    s.shell(2.0, &|_, _| 1.0, &|_, el| Mat { color: low.color.lerp(high.color, smoothstep(-24.0, 40.0, el)), ..low });
    const KNOT: [f32; 3] = [0.0, 110.0, -52.0];
    let mut v = vec![];
    for (i, az) in [-66.0f32, -50.0, -36.0, -22.0, -8.0, 6.0, 20.0, 34.0, 50.0, 66.0].into_iter().enumerate() {
        let el = 45.0 - 0.10 * az.abs() - (az.abs() - 40.0).max(0.0) * 0.12;
        v.push(Lock { hold: 0.60, ..l([az, el], [KNOT[0] + az.signum() * 4.0, KNOT[1] - 2.0 + (i % 3) as f32 * 2.0, KNOT[2]], 12.0, 11.0 + (i % 2) as f32 * 1.6, az * 0.05) });
    }
    for az in [-150.0f32, -128.0, -106.0, -86.0, 86.0, 106.0, 128.0, 150.0, 172.0, -172.0] {
        v.push(Lock { hold: 0.60, ..l([az, 38.0], [KNOT[0] + az.signum() * 4.0, KNOT[1] - 6.0, KNOT[2] - 4.0], 12.0, 10.0, 0.0) });
    }
    v.push(l([-12.0, 46.0], [-26.0, 2.0, 101.0], 4.4, 11.0, -8.0));
    v.push(l([-20.0, 44.0], [-41.0, -18.0, 92.0], 3.8, 10.0, -9.0));
    s.top(9.0, v, |_, el| smoothstep(34.0, 46.0, el));
    s.knot(KNOT, Quat::from_rotation_x(-0.35), 30.0, 6);
    s.tie([KNOT[0], KNOT[1] - 14.0, KNOT[2] + 4.0], v3(0.0, 1.0, 0.30), 13.0);
}

impl Salon<'_> {
    /// Hair that only grows on a part of the head: `where_` says how much of its thickness it has at a
    /// place. The rest is somebody else's business.
    fn top(&mut self, full: f32, mut locks: Vec<Lock>, where_: impl Fn(f32, f32) -> f32) {
        let more = 1.0 + 0.32 * self.full;
        let k = self.hair;
        for q in &mut locks {
            q.puff *= lerp(1.0, more, 0.8);
        }
        self.colour(&mut locks);
        let hs = self.b.build.head;
        let h = self.b.head();
        let (cols, rows) = (88usize, 13usize);
        let mut b = Builder::new();
        let at = |az: f32, el: f32| { let t = where_(az, el); over(az, el, if t > 0.0 { full * more * t + 1.2 } else { -3.0 }) };
        for j in 0..=rows {
            for i in 0..=cols {
                let az = i as f32 / cols as f32 * 360.0 - 180.0;
                let el = lerp(90.0, 6.0, j as f32 / rows as f32);
                b.with(k.mat(0.40));
                let p = h + at(az, el) * hs;
                b.vert(p, (toward(az, el) / SKULL_R).normalize(), Vec2::new(az / 180.0 * 1.9, 0.5 + (p.y - h.y) / hs / 0.2));
                if i < cols && j < rows {
                    let q = (j * (cols + 1) + i) as u32;
                    b.quad_idx(q, q + 1, q + cols as u32 + 2, q + cols as u32 + 1);
                }
            }
        }
        let from = self.b.mesh.verts.len();
        self.b.attach(HEAD, b);
        self.b.mesh.pen(from, 0.6);
        self.b.hair(&Hair { cap: false, full: full * more, ..k }, &locks);
    }

    /// A bun: strands wound round each other, `r` millimetres across, with `ends` that have got out.
    fn knot(&mut self, at: [f32; 3], turn: Quat, r: f32, ends: usize) {
        let hs = self.b.build.head;
        let k = self.hair;
        let r = r * 0.001 * hs * (1.0 + 0.18 * self.full);
        let mut m = Builder::new();
        m.with(k.mat(0.28).model(model::STANDARD));
        m.at(self.on(at), turn);
        m.blob(3, |d| d * v3(1.0, 0.74, 0.96) * r);
        for i in 0..6 {
            let a0 = i as f32 * 1.05;
            let line: Vec<Vec3> = (0..=18).map(|j| { let t = j as f32 / 18.0; let a = a0 + t * 3.6; v3(a.sin() * lerp(1.02, 0.44, t), lerp(-0.14, 0.74, t.powf(0.8)) + 0.13 * (i % 2) as f32, a.cos() * lerp(0.98, 0.42, t)) * r }).collect();
            let thick: Vec<f32> = (0..=18).map(|j| 0.27 * r * (1.0 - 0.55 * j as f32 / 18.0)).collect();
            m.with(k.mat(0.10 + 0.14 * (i % 4) as f32).model(model::STANDARD));
            m.tube(&line, &thick, 7, 0.75, Vec3::Y, true);
        }
        for i in 0..ends {
            let a = i as f32 * 2.4 + 0.5;
            m.with(k.mat(0.65).model(model::STANDARD));
            m.tuft(v3(a.sin() * 0.62, 0.42, a.cos() * 0.62) * r, v3(a.sin(), 0.75, a.cos()).normalize(), v3(-a.cos(), 0.2, a.sin()).normalize(), r * (1.0 + 0.25 * (i % 3) as f32), 0.18 * r, 0.25);
        }
        m.pop();
        self.b.attach(HEAD, m);
    }
}

/// Nothing but a shadow, and a very good head.
fn shaved(s: &mut Salon) {
    let k = saturate(0.5 + 0.5 * s.long);
    let (low, high) = (s.stubble(lerp(0.26, 0.60, k)), s.stubble(lerp(0.50, 0.86, k)));
    s.shell(0.0, &|_, _| lerp(0.2, 2.6, k), &|_, el| Mat { color: low.color.lerp(high.color, smoothstep(-26.0, 30.0, el)), ..low });
}

// ---------------------------------------------------------------- To the chin and the shoulders

/// Parted in the middle, and each half goes its own way at the cheekbones.
fn curtains(s: &mut Salon) {
    let mm = s.mm(24.0);
    let mut v = row(6, [122.0, 238.0], [-4.0, -44.0], 7.0, 14.0, 6.0, 0.0).into_iter().map(|q| Lock { tip: q.tip + v3(0.0, -16.0 - mm * 0.7, 0.0), ..q }.split(2, 16.0).flip(7.0)).collect::<Vec<_>>();
    v.extend(pointed(back(7, [104.0, 256.0], 52.0, -62.0 - mm, 98.0, 23.0, 14.0)).into_iter().map(|q| q.split(2, 26.0).flip(11.0)));
    v.extend(pointed(back(5, [112.0, 248.0], 74.0, -14.0 - mm * 0.5, 114.0, 24.0, 19.0)).into_iter().map(|q| q.split(2, 28.0).flip(9.0)));
    v.extend(loose(both(&[
        l([9.0, 78.0], [27.0, 26.0, 91.0], 11.0, 20.0, 9.0),
        l([12.0, 76.0], [47.0, 6.0, 83.0], 13.0, 23.0, 14.0),
        l([16.0, 74.0], [64.0, -22.0 - mm * 0.5, 66.0], 14.0, 25.0, 16.0).split(2, 10.0).flip(4.0),
        l([24.0, 73.0], [77.0, -50.0 - mm, 46.0], 14.0, 25.0, 14.0).split(2, 12.0).flip(7.0),
        l([38.0, 72.0], [86.0, -64.0 - mm, 22.0], 15.0, 23.0, 11.0).split(2, 15.0).flip(9.0),
        l([62.0, 70.0], [94.0, -52.0 - mm, -6.0], 18.0, 20.0, 7.0).split(2, 20.0).flip(9.0),
        l([86.0, 66.0], [99.0, -58.0 - mm, -34.0], 18.0, 17.0, 5.0).split(2, 20.0).flip(9.0),
    ]), 4.0));
    s.grow(14.0, 0.01, 0.0, v);
}

/// As if drawn with a ruler. It takes twenty minutes a day and nobody is told.
fn bob(s: &mut Salon) {
    let mm = s.mm(26.0);
    let low = -92.0 - mm;
    let mut v = vec![];
    for i in 0..17 {
        let a = lerp(52.0, 308.0, (i as f32 + 0.5) / 17.0);
        let d = toward(a, 0.0);
        let j = [0.0, 2.0, -1.5][i % 3];
        // Shorter at the nape than beside the jaw.
        let nape = smoothstep(110.0, 180.0, 180.0 - (a - 180.0).abs() + 0.0);
        v.push(lock([a, 62.0], [d.x * 90.0, low + 14.0 * nape + j, -d.z * 88.0 - 14.0], 17.5, 17.0).blunt().flip(-9.0).bend(1.5 * j));
    }
    for i in 0..9 {
        let a = lerp(70.0, 290.0, (i as f32 + 0.5) / 9.0);
        let d = toward(a, 0.0);
        v.push(Lock { hold: 0.7, ..l([a, 82.0], [d.x * 96.0, low + 34.0 + 6.0 * (i % 2) as f32, -d.z * 100.0 - 14.0], 21.0, 21.0, 0.0) });
    }
    v.extend(both(&[lock([50.0, 58.0], [74.0, low - 5.0, 38.0], 12.0, 17.0).blunt(), lock([58.0, 52.0], [82.0, low - 2.0, 18.0], 13.0, 16.0).blunt()]));
    for (i, x) in [-58.0f32, -42.0, -25.0, -8.5, 8.5, 25.0, 42.0, 58.0].into_iter().enumerate() {
        let y = 7.0 - 0.0016 * x * x + [0.0, 1.5, -1.0][i % 3];
        v.push(lock([x * 0.55, 74.0], [x, y, front(x, y) + 8.0], 10.0, 19.0).blunt().bend(x * 0.03));
    }
    s.grow(14.0, 0.0, 0.0, v);
}

/// Cut with a razor, by a friend.
fn shag(s: &mut Salon) {
    let mm = s.mm(30.0);
    let mut v: Vec<Lock> = pointed(back(7, [100.0, 260.0], 10.0, -128.0 - mm, 92.0, 17.0, 10.0)).into_iter().map(|q| q.split(2, 20.0).flip(20.0)).collect();
    v.extend(pointed(back(8, [84.0, 276.0], 50.0, -72.0 - mm * 0.5, 108.0, 24.0, 18.0)).into_iter().map(|q| q.split(3, 32.0).flip(20.0)));
    v.extend(pointed(back(6, [78.0, 282.0], 72.0, -8.0, 122.0, 25.0, 22.0)).into_iter().map(|q| q.split(3, 34.0).flip(16.0)));
    v.extend(row(5, [100.0, 260.0], [84.0, 50.0], 32.0, 21.0, 24.0, 10.0).into_iter().map(|q| q.split(2, 24.0).flip(10.0)));
    v.extend(loose(both(&[
        l([60.0, 50.0], [76.0, -96.0 - mm, 32.0], 11.0, 15.0, -5.0).split(2, 12.0).flip(8.0),
        l([74.0, 54.0], [92.0, -84.0 - mm, 8.0], 15.0, 17.0, 5.0).split(2, 20.0).flip(18.0),
        l([54.0, 60.0], [78.0, -38.0, 44.0], 12.0, 18.0, 6.0).split(2, 14.0).flip(10.0),
        l([86.0, 68.0], [104.0, -18.0, -4.0], 18.0, 20.0, 7.0).split(2, 24.0).flip(14.0),
    ]), 5.0));
    v.extend(fall([176.0, 78.0], &[[66.0, -24.0, 10.0, 6.0], [54.0, -6.0, 12.0, 6.0], [40.0, 6.0, 12.0, 6.0], [27.0, -8.0, 12.0, 5.0], [14.0, 6.0, 11.0, 4.0], [1.0, -12.0, 11.5, 3.0], [-12.0, 6.0, 11.0, -4.0], [-26.0, -6.0, 12.0, -5.0], [-40.0, 7.0, 12.0, -6.0], [-54.0, -4.0, 12.0, -6.0], [-66.0, -26.0, 10.0, -6.0]], 19.0));
    s.grow(17.0, 0.0, 0.0, v);
}

/// Put up in the lift, with what was at hand.
fn bun(s: &mut Salon) {
    const KNOT: [f32; 3] = [0.0, 34.0, -116.0];
    let mut v = both(&[
        drawn(&[[18.0, 78.0], [44.0, 73.0], [70.0, 64.0], [92.0, 50.0], [104.0, 34.0]], KNOT, 16.0, 13.0),
        drawn(&[[58.0, 42.0], [64.0, 26.0], [70.0, 10.0], [78.0, -6.0]], KNOT, 13.0, 12.0),
        drawn(&[[114.0, 8.0], [122.0, -14.0], [138.0, -32.0], [156.0, -42.0], [174.0, -46.0]], KNOT, 13.0, 8.0),
    ]
    .concat());
    v.extend([
        l([56.0, 44.0], [78.0, -80.0, 28.0], 7.5, 14.0, -7.0).split(2, 8.0),
        l([-56.0, 44.0], [-79.0, -58.0, 30.0], 8.0, 15.0, 8.0).split(2, 9.0),
        l([-64.0, 30.0], [-80.0, -86.0, 14.0], 5.0, 11.0, 5.0),
        l([128.0, -22.0], [56.0, -98.0, -46.0], 6.0, 8.0, 6.0),
        l([-136.0, -26.0], [-48.0, -92.0, -56.0], 6.0, 8.0, -6.0),
        l([-28.0, 62.0], [-62.0, 4.0, 70.0], 13.0, 16.0, 8.0).split(2, 11.0),
        l([-40.0, 60.0], [-74.0, -18.0, 46.0], 13.0, 16.0, 8.0).split(2, 11.0),
        l([34.0, 62.0], [72.0, -8.0, 54.0], 13.0, 16.0, -8.0).split(2, 11.0),
    ]);
    v.extend(under());
    v.extend(pointed(swept(&[[-52.0, 6.0, 11.0], [-38.0, 13.0, 12.0], [-22.0, 21.0, 12.0], [-6.0, 27.0, 11.0], [9.0, 25.0, 11.0], [25.0, 18.0, 12.0], [41.0, 10.0, 12.0], [56.0, -2.0, 11.0], [68.0, -24.0, 9.0]], -22.0, 16.0, 0.22, 0.20)));
    s.grow(12.0, -22.0, 0.0, v);
    s.knot([KNOT[0], KNOT[1] + 5.0, KNOT[2] - 14.0], Quat::from_rotation_x(1.05), 40.0, 5);
    // The pencil has been looked for since Tuesday.
    let hs = s.b.build.head;
    let mut m = Builder::new();
    m.at(s.on([0.0, KNOT[1] + 8.0, KNOT[2] - 16.0]), Quat::from_rotation_z(1.12) * Quat::from_rotation_x(0.24));
    m.with(Mat::hex(0xe8b23a, layer::NONE, 0.5));
    m.cylinder(v3(0.0, -0.080, 0.0) * hs, v3(0.0, 0.060, 0.0) * hs, 0.0042 * hs, 0.0042 * hs, 6, true);
    m.with(Mat::hex(0xecd2ae, layer::NONE, 0.7));
    m.cylinder(v3(0.0, -0.092, 0.0) * hs, v3(0.0, -0.080, 0.0) * hs, 0.0012 * hs, 0.0042 * hs, 6, true);
    m.with(Mat::hex(0xb9bcc4, layer::NONE, 0.4));
    m.cylinder(v3(0.0, 0.060, 0.0) * hs, v3(0.0, 0.068, 0.0) * hs, 0.0046 * hs, 0.0046 * hs, 8, true);
    m.with(Mat::hex(0xe4808a, layer::NONE, 0.7));
    m.cylinder(v3(0.0, 0.068, 0.0) * hs, v3(0.0, 0.078, 0.0) * hs, 0.0043 * hs, 0.0040 * hs, 8, true);
    m.pop();
    s.b.attach(HEAD, m);
}

// ---------------------------------------------------------------- Long

/// A fringe like a ruler, two sidelocks like bookmarks, and the rest down to the belt.
fn straight(s: &mut Salon) {
    let mut v = curtain(s.mm(20.0));
    v.extend(both(&[
        l([66.0, 72.0], [88.0, -140.0, 14.0], 14.0, 16.0, 3.0),
        l([92.0, 74.0], [95.0, -120.0, -16.0], 16.0, 16.0, 3.0),
        lock([44.0, 66.0], [68.0, -62.0, 55.0], 9.5, 17.0).blunt().bend(5.0),
        lock([54.0, 60.0], [76.0, -66.0, 40.0], 10.0, 16.0).blunt().bend(5.0),
    ]));
    for (i, x) in [-56.0f32, -40.0, -24.0, -8.0, 8.0, 24.0, 40.0, 56.0].into_iter().enumerate() {
        let y = 4.0 - 0.0014 * x * x + [0.0, 1.2, -1.2][i % 3];
        v.push(lock([x * 0.55, 74.0], [x, y, front(x, y) + 7.0], 9.6, 16.0).blunt().bend(x * 0.03));
    }
    s.grow(11.0, 0.0, 0.0, v);
    for x in [-1.0f32, 0.0, 1.0] {
        s.mane([x * 54.0, -20.0, -92.0 + 12.0 * x.abs()], v3(x * 0.05, -0.99, 0.11), v3(x * 0.30, 0.12, 0.95), if x == 0.0 { 0.66 } else { 0.62 }, 0.048, 4, 2.2, 0.0, [0.0; 2]);
    }
}

/// The sea has something to do with it, or a hot iron.
fn waves(s: &mut Salon) {
    let mm = s.mm(20.0);
    let w = |q: Lock| q.wave(6.5, 74.0);
    let mut v: Vec<Lock> = curtain(mm).into_iter().map(|q| Lock { puff: q.puff + 4.0, ..w(q) }.flip(6.0)).collect();
    v.extend(row(7, [84.0, 276.0], [82.0, -24.0], 17.0, 24.0, 20.0, 4.0).into_iter().map(|q| w(q).split(2, 24.0)));
    v.extend(under());
    v.extend([
        l([-25.0, 70.0], [16.0, 30.0, 92.0], 12.0, 20.0, -10.0),
        l([-24.0, 66.0], [40.0, 22.0, 85.0], 13.0, 20.0, -12.0),
        l([-27.0, 70.0], [-36.0, 24.0, 86.0], 12.0, 17.0, 7.0),
    ]);
    v.extend([
        // Down past the right eye in one long bow.
        w(l([-24.0, 74.0], [30.0, 12.0, 91.0], 13.0, 24.0, -12.0)),
        w(l([-22.0, 75.0], [52.0, -8.0, 82.0], 14.0, 26.0, -15.0)).split(2, 10.0),
        w(l([-20.0, 76.0], [69.0, -40.0, 64.0], 15.0, 27.0, -14.0)).split(2, 12.0),
        w(l([-16.0, 78.0], [81.0, -104.0 - mm, 46.0], 16.0, 27.0, -12.0)).split(2, 16.0).flip(6.0),
        w(l([-6.0, 80.0], [92.0, -130.0 - mm, 22.0], 17.0, 25.0, -8.0)).split(2, 18.0).flip(8.0),
        w(l([20.0, 80.0], [98.0, -116.0 - mm, -8.0], 18.0, 22.0, -5.0)).split(2, 18.0).flip(8.0),
        w(l([-30.0, 72.0], [-50.0, 6.0, 80.0], 13.0, 20.0, 9.0)),
        w(l([-32.0, 72.0], [-68.0, -28.0, 62.0], 14.0, 21.0, 10.0)).split(2, 12.0),
        w(l([-36.0, 72.0], [-82.0, -96.0 - mm, 42.0], 16.0, 21.0, 9.0)).split(2, 16.0).flip(6.0),
        w(l([-44.0, 74.0], [-92.0, -128.0 - mm, 18.0], 17.0, 20.0, 7.0)).split(2, 18.0).flip(8.0),
        w(l([-66.0, 76.0], [-98.0, -112.0 - mm, -10.0], 18.0, 19.0, 5.0)).split(2, 18.0).flip(8.0),
    ]);
    s.grow(15.0, -26.0, 0.0, v);
    for x in [-1.0f32, 0.0, 1.0] {
        s.mane([x * 56.0, -24.0, -94.0 + 12.0 * x.abs()], v3(x * 0.09, -0.98, 0.13), v3(x * 0.34, 0.13, 0.94), if x == 0.0 { 0.54 } else { 0.50 }, 0.056, 4, 2.0, 0.0, [9.0, 92.0]);
    }
}

/// High up, tight, and it hits people when its owner turns round.
fn high_tail(s: &mut Salon) {
    const TIE: [f32; 3] = [0.0, 78.0, -108.0];
    let mut v = both(&[
        drawn(&[[14.0, 78.0], [38.0, 73.0], [66.0, 69.0], [92.0, 60.0], [106.0, 46.0]], TIE, 16.0, 13.0),
        drawn(&[[57.0, 44.0], [61.0, 29.0], [66.0, 13.0], [74.0, -3.0]], TIE, 13.0, 12.0),
        drawn(&[[110.0, 16.0], [116.0, -6.0], [130.0, -28.0], [150.0, -41.0], [172.0, -46.0]], TIE, 14.0, 8.0),
    ]
    .concat());
    v.extend(loose(both(&[l([54.0, 48.0], [76.0, -70.0, 32.0], 8.0, 14.0, -6.0).split(2, 8.0), l([60.0, 40.0], [80.0, -44.0, 20.0], 6.0, 12.0, -5.0)]), 6.0));
    v.extend(under());
    v.extend(pointed(swept(&[[70.0, -34.0, 9.0], [58.0, -8.0, 11.0], [44.0, 5.0, 12.0], [29.0, -4.0, 12.0], [14.0, 10.0, 11.0], [0.0, 2.0, 11.0], [-13.0, 15.0, 10.0], [-28.0, 20.0, 11.0], [-43.0, 8.0, 12.0], [-57.0, -6.0, 11.0], [-69.0, -32.0, 9.0]], -18.0, 15.0, 0.42, 0.14)));
    s.grow(11.0, 0.0, 0.0, v);
    s.tail(TIE, v3(0.0, 0.42, 0.91), v3(0.0, -0.98, 0.20), 0.56, 17.0, 34.0, [0.0; 2]);
}

/// Gathered in the neck. There are three hairs on every one of these people that will not have it.
fn low_tail(s: &mut Salon) {
    const TIE: [f32; 3] = [0.0, -46.0, -98.0];
    let mut v = both(&[
        drawn(&[[14.0, 80.0], [46.0, 77.0], [76.0, 68.0], [94.0, 54.0], [104.0, 38.0], [122.0, 60.0], [150.0, 66.0]], TIE, 17.0, 13.0),
        drawn(&[[58.0, 40.0], [64.0, 24.0], [71.0, 8.0]], TIE, 13.0, 12.0),
        drawn(&[[116.0, 12.0], [122.0, -10.0], [140.0, -30.0], [160.0, -44.0]], TIE, 12.0, 7.0),
    ]
    .concat());
    v.extend(loose(both(&[
        l([10.0, 76.0], [30.0, 20.0, 91.0], 11.0, 18.0, 9.0),
        l([14.0, 74.0], [51.0, 0.0, 82.0], 13.0, 20.0, 12.0),
        l([22.0, 73.0], [69.0, -30.0, 58.0], 13.0, 20.0, 12.0).split(2, 10.0),
        l([34.0, 72.0], [80.0, -66.0, 34.0], 11.0, 19.0, 9.0).split(2, 10.0).flip(4.0),
        l([44.0, 72.0], [84.0, -14.0, -6.0], 14.0, 17.0, 8.0),
    ]), 5.0));
    s.grow(12.0, 0.01, 0.0, v);
    s.tail(TIE, v3(0.0, -0.45, 0.89), v3(0.0, -0.98, 0.18), 0.42, 14.0, 25.0, [0.0; 2]);
}

/// Two of them, and both have opinions.
fn two_tails(s: &mut Salon) {
    const TIE: [f32; 3] = [86.0, 56.0, -52.0];
    let mut v = both(&[
        drawn(&[[176.0, 82.0], [177.0, 62.0], [176.0, 42.0], [174.0, 22.0], [172.0, 2.0], [168.0, -20.0], [160.0, -40.0]], TIE, 15.0, 11.0),
        drawn(&[[20.0, 78.0], [62.0, 76.0], [118.0, 74.0], [140.0, 50.0], [136.0, 22.0], [128.0, -4.0], [118.0, -14.0]], TIE, 15.0, 12.0),
        drawn(&[[56.0, 46.0], [62.0, 30.0], [68.0, 12.0], [80.0, -4.0]], TIE, 13.0, 11.0),
    ]
    .concat());
    v.extend(loose(both(&[l([54.0, 50.0], [75.0, -84.0, 36.0], 8.5, 14.0, -6.0).split(2, 9.0)]), 5.0));
    v.extend(under());
    v.extend(pointed(fringe(&[[-68.0, -30.0, 9.0], [-56.0, -6.0, 11.0], [-43.0, 6.0, 12.0], [-29.0, -4.0, 12.0], [-15.0, 9.0, 11.0], [-2.0, -7.0, 11.0], [11.0, 9.0, 10.0], [25.0, -2.0, 11.0], [39.0, 8.0, 12.0], [54.0, -6.0, 11.0], [67.0, -32.0, 9.0]], 0.0, 16.0)));
    s.grow(11.0, 0.0, 0.0, v);
    for x in [-1.0f32, 1.0] {
        let at = [x * TIE[0], TIE[1], TIE[2]];
        s.tail(at, v3(x * 0.88, 0.30, 0.36), v3(x * 0.20, -0.97, 0.12), 0.56, 15.0, 29.0, [0.0; 2]);
    }
}

/// Three strands and a quarter of an hour, laid over one shoulder.
fn one_braid(s: &mut Salon) {
    const END: [f32; 3] = [74.0, -62.0, -14.0];
    let mut v = drawn(&[[-160.0, 80.0], [-120.0, 74.0], [-96.0, 58.0], [-100.0, 36.0], [-118.0, 12.0], [-128.0, -10.0], [-146.0, -32.0], [-168.0, -44.0], [180.0, 70.0], [170.0, 44.0], [168.0, 16.0], [166.0, -14.0], [156.0, -38.0]], END, 17.0, 13.0);
    v.extend(drawn(&[[20.0, 80.0], [60.0, 76.0], [92.0, 66.0], [104.0, 44.0], [112.0, 18.0], [116.0, -6.0], [134.0, -28.0]], END, 16.0, 13.0));
    v.extend(drawn(&[[-60.0, 40.0], [-64.0, 24.0], [-70.0, 8.0], [-76.0, 64.0], [-40.0, 76.0]], [-50.0, -40.0, -88.0], 13.0, 13.0));
    v.extend([
        l([26.0, 74.0], [44.0, 10.0, 86.0], 12.0, 19.0, 8.0),
        l([32.0, 73.0], [62.0, -14.0, 68.0], 13.0, 20.0, 10.0).split(2, 10.0),
        l([40.0, 72.0], [76.0, -52.0, 42.0], 12.0, 19.0, 9.0).split(2, 11.0).flip(4.0),
        l([54.0, 70.0], [84.0, -22.0, 14.0], 14.0, 18.0, 8.0),
        l([-56.0, 50.0], [-78.0, -74.0, 30.0], 8.0, 14.0, 7.0).split(2, 9.0),
        l([12.0, 72.0], [-70.0, -8.0, 50.0], 14.0, 20.0, 12.0).split(2, 11.0),
        l([8.0, 76.0], [-80.0, 6.0, 14.0], 15.0, 19.0, 10.0),
        l([4.0, 80.0], [-84.0, 14.0, -24.0], 16.0, 18.0, 8.0),
    ]);
    v.extend(under());
    v.extend(pointed(swept(&[[20.0, 24.0, 10.0], [7.0, 14.0, 11.0], [-8.0, 19.0, 11.0], [-23.0, 8.0, 12.0], [-38.0, 13.0, 12.0], [-52.0, 0.0, 11.0], [-64.0, -20.0, 10.0]], 24.0, 17.0, 0.20, 0.22)));
    s.grow(13.0, 24.0, 0.0, v);
    s.plait([END[0], END[1] + 4.0, END[2] + 6.0], v3(0.05, -0.86, -0.50), v3(0.35, 0.42, -0.84), 0.44, 0.036);
}

/// Cloth instead of hair, pinned under the chin and thrown over a shoulder.
fn headscarf(s: &mut Salon) {
    super::wear::headscarf(s.b, s.ribbon, DOWN);
}
