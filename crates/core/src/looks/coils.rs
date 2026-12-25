//! Hair that grows in coils. Pointed locks cannot draw it, so it has builders of its own: *lumps*, one
//! for every curl on the outside of a cloud, and *ropes*, for whatever has been twisted, plaited or
//! left to lock by itself. Both take their light partly from the head as a whole, so that a cloud of
//! three hundred curls is still one shape with one border between light and shade.

use super::hairs::Salon;
use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::bone::*;
use glam::{Vec2, Vec3};

/// One curl on the outside of the cloud.
struct Lump {
    at: Vec3,
    out: Vec3,
    r: f32,
    /// How far it stands up, in its own radii.
    up: f32,
    tone: f32,
}

/// Directions spread evenly over a ball, `n` of them, each pushed a little out of its place: the
/// eye finds a spiral at once, and hair has none.
fn spread(n: usize) -> impl Iterator<Item = Vec3> {
    let far = (4.0 / n as f32).sqrt() * 0.62;
    (0..n).map(move |i| {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let a = i as f32 * 2.399_963;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let j = |q: u32| (hash01(i as i32, n as i32, q) * 2.0 - 1.0) * far;
        (v3(a.cos() * r, y, a.sin() * r) + v3(j(1), j(2), j(3))).normalize_or(Vec3::Y)
    })
}
/// The angles of a direction, in degrees: round from the front, up from the horizon.
fn angles(d: Vec3) -> (f32, f32) {
    (d.x.atan2(-d.z).to_degrees(), d.y.clamp(-1.0, 1.0).asin().to_degrees())
}

impl Salon<'_> {
    /// How high something lies, the way the shader wants to know it.
    fn high(&self) -> impl Fn(Vec3) -> f32 + use<> {
        let (h, hs) = (self.b.head(), self.b.build.head);
        move |p: Vec3| 0.5 + (p.y - h.y) / hs / 0.2
    }

    /// Sets lumps on a head. `round` is the middle and the size of the ball they are lit as.
    fn curls(&mut self, lumps: &[Lump], round: (Vec3, Vec3), segs: usize, pen: f32, id0: usize) {
        let hs = self.b.build.head;
        let h = self.b.head();
        let k = self.hair;
        let high = self.high();
        let mut b = Builder::new();
        const RINGS: [f32; 3] = [0.0, 0.92, 1.72];
        for (i, l) in lumps.iter().enumerate() {
            let x = l.out.cross(Vec3::Y).normalize_or(Vec3::X);
            let y = x.cross(l.out);
            let base = b.mesh.verts.len() as u32;
            for (j, a) in RINGS.iter().enumerate() {
                let (sn, cs) = a.sin_cos();
                b.with(k.mat(lerp(0.12, 0.72, cs.max(0.0)) + 0.26 * (l.tone - 0.5)));
                b.ao = lerp(0.60, 1.0, smoothstep(-0.2, 0.6, cs));
                for s in 0..if j == 0 { 1 } else { segs } {
                    let (sa, ca) = (s as f32 / segs as f32 * TAU).sin_cos();
                    let side = x * ca + y * sa;
                    let p = l.at + (side * sn + l.out * cs * l.up) * l.r;
                    let own = (side * sn + l.out * (0.30 + cs)).normalize_or(l.out);
                    let ball = ((p - round.0) / (round.1 * round.1)).normalize_or(l.out);
                    b.vert(h + p * hs, ball.lerp(own, 0.36).normalize_or(own), Vec2::new((id0 + i) as f32 * 4.0 + ca * sn * 0.9, high(h + p * hs)));
                }
            }
            for s in 0..segs as u32 {
                let t = (s + 1) % segs as u32;
                let (a, c) = (base + 1 + s, base + 1 + t);
                let (d, e) = (a + segs as u32, c + segs as u32);
                b.tri(base, a, c);
                b.quad_idx(a, d, e, c);
            }
        }
        // Whichever way round they came out.
        face_out(&mut b);
        let from = self.b.mesh.verts.len();
        self.b.attach(HEAD, b);
        self.b.mesh.pen(from, pen);
    }

    /// A cloud: `thick` millimetres deep at every place of the head, with curls `r` millimetres big.
    fn cloud(&mut self, thick: &dyn Fn(f32, f32) -> f32, n: usize, r: f32, up: f32, segs: usize, from_edge: f32, pen: f32) {
        let k = self.hair;
        self.shell(0.0, &|az, el| thick(az, el) * 0.90, &|_, _| k.mat(0.10));
        let lumps: Vec<Lump> = spread(n)
            .enumerate()
            .filter_map(|(i, d)| {
                let j = |q: u32| hash01(i as i32, 5, q) * 2.0 - 1.0;
                let (az, el) = angles(d);
                if el < hairline(az, 0.0) + from_edge {
                    return None;
                }
                let t = thick(az, el);
                let p = |az: f32, el: f32| over(az, el, thick(az, el));
                let at = over(az, el, t - r * 0.30);
                let (a, b) = (p(az + 2.0, el) - p(az - 2.0, el), p(az, (el + 2.0).min(89.0)) - p(az, el - 2.0));
                let out = a.cross(b).normalize_or(d);
                let out = if out.dot(d) < 0.0 { -out } else { out };
                Some(Lump { at, out: out.lerp(d, 0.4).normalize_or(d), r: r * 0.001 * (1.0 + 0.22 * j(1)), up: up * (1.0 + 0.2 * j(2)), tone: 0.5 + 0.5 * j(3) })
            })
            .collect();
        let deep = thick(150.0, 40.0) * 0.001;
        self.curls(&lumps, (SKULL, SKULL_R + deep), segs, pen, 60);
    }

    /// A ball of it, held together where it leaves the head.
    fn puff(&mut self, at: [f32; 3], r: f32, id: usize) {
        let r = r * (1.0 + 0.22 * self.full + 0.10 * self.long);
        let c = v3(at[0], at[1], -at[2]) * 0.001;
        let hs = self.b.build.head;
        let mut b = Builder::new();
        b.with(self.hair.mat(0.10));
        b.at(self.b.head() + c * hs, glam::Quat::IDENTITY);
        b.blob(3, |d| d * (r - 3.0) * 0.001 * hs);
        b.pop();
        b.mesh.verts.iter_mut().for_each(|v| v.uv = [0.0; 2]);
        self.b.attach(HEAD, b);
        let lumps: Vec<Lump> = spread((r * 2.7) as usize)
            .enumerate()
            .map(|(i, d)| {
                let j = |q: u32| hash01(i as i32, id as i32, q) * 2.0 - 1.0;
                Lump { at: c + d * (r - 5.0) * 0.001, out: d, r: 0.0128 * (1.0 + 0.2 * j(1)), up: 0.80, tone: 0.5 + 0.5 * j(3) }
            })
            .collect();
        self.curls(&lumps, (c, Vec3::splat(r * 0.001)), 8, 0.55, id);
    }

    /// A rope: two strands round each other. `r` is its half thickness along its length in
    /// millimetres, `lay` how long one turn is, `deep` how far the groove goes in.
    fn rope(&self, b: &mut Builder, line: &[Vec3], r: &dyn Fn(f32) -> f32, lay: f32, deep: f32, segs: usize, id: usize, flat: f32) {
        let hs = self.b.build.head;
        let h = self.b.head();
        let high = self.high();
        let k = self.hair;
        let dyed = match self.way {
            4 => id % 2 == 0,
            6 => id % 4 == 1,
            _ => false,
        };
        let k = if dyed { Hair { root: self.hair.streak, tip: self.hair.streak, ..k } } else { k };
        let n = line.len();
        let tangent = |i: usize| (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
        let mut t = tangent(0);
        let away = |p: Vec3| ((p - SKULL) / SKULL_R / SKULL_R).normalize_or(Vec3::Y);
        let mut u = away(line[0]);
        u = (u - t * u.dot(t)).normalize_or(t.any_orthonormal_vector());
        let base = b.mesh.verts.len() as u32;
        let mut along = 0.0;
        for i in 0..n {
            if i > 0 {
                along += line[i].distance(line[i - 1]) * 1000.0;
            }
            t = tangent(i);
            // Up is always away from the head, so that a flat one lies on it.
            let a = away(line[i]);
            u = (a - t * a.dot(t)).normalize_or(u);
            let x = u.cross(t);
            let f = i as f32 / (n - 1) as f32;
            let turn = along / lay * TAU;
            let rr = r(f) * 0.001;
            for s in 0..=segs {
                let th = s as f32 / segs as f32 * TAU;
                let g = (th - turn * 0.5).cos().abs().powf(0.8);
                let (sn, cs) = th.sin_cos();
                let o = x * cs + u * sn * flat;
                let p = line[i] + o * rr * (1.0 - deep + deep * g);
                b.with(k.mat(0.18 + 0.72 * f * f.sqrt()).tint(lerp(0.50, 1.0, smoothstep(0.10, 0.62, g))));
                b.ao = 1.0;
                let own = (x * cs * flat + u * sn).normalize_or(u);
                let q = h + p * hs;
                b.vert(q, away(p).lerp(own, 0.55).normalize_or(own), Vec2::new(id as f32 * 4.0 + cs, high(q)));
            }
        }
        for i in 0..n as u32 - 1 {
            for s in 0..segs as u32 {
                let a = base + i * (segs as u32 + 1) + s;
                b.quad_idx(a, a + 1, a + segs as u32 + 2, a + segs as u32 + 1);
            }
        }
        // Its end is round.
        let c = b.vert(h + line[n - 1] * hs + t * r(1.0) * 0.0006 * hs, t, Vec2::new(id as f32 * 4.0, 0.0));
        let last = base + (n as u32 - 1) * (segs as u32 + 1);
        for s in 0..segs as u32 {
            b.tri(last + s, last + s + 1, c);
        }
    }

    /// A ring round a rope, of whatever things are tied with here.
    fn cuff(&self, b: &mut Builder, line: &[Vec3], at: f32, r: f32) {
        let (h, hs) = (self.b.head(), self.b.build.head);
        let i = ((at * (line.len() - 1) as f32) as usize).clamp(1, line.len() - 2);
        let d = (line[i + 1] - line[i - 1]).normalize_or(Vec3::Y);
        let c = h + line[i] * hs;
        b.with(self.ribbon);
        b.cylinder(c - d * 0.0044 * hs, c + d * 0.0044 * hs, r * 0.001 * hs, r * 0.001 * hs, 8, true);
    }
}

/// Turns round whatever triangles look into the head.
fn face_out(b: &mut Builder) {
    let m = &mut b.mesh;
    for t in m.idx.chunks_exact_mut(3) {
        let v = [t[0], t[1], t[2]].map(|i| m.verts[i as usize]);
        let p = v.map(|v| Vec3::from(v.pos));
        let n = v.iter().map(|v| unpack_normal(v.normal)).sum::<Vec3>();
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0 {
            t.swap(1, 2);
        }
    }
}

/// The way of a strand that hangs: along the head from its root to the angle `to`, `off`
/// millimetres over the skin, and from there straight down to the height `end`.
fn hang(az: f32, el: f32, to: f32, turn: f32, off: f32, end: f32, n: usize) -> Vec<Vec3> {
    let p3 = over(az + turn, to, off);
    let ways = [over(az, el, 1.0), over(az + turn * 0.35, lerp(el, to, 0.30), off * 0.95), over(az + turn * 0.75, lerp(el, to, 0.70), off * 1.10), p3, v3(p3.x * 1.03, lerp(p3.y, end * 0.001, 0.5), p3.z * 1.02), v3(p3.x * 1.04, end * 0.001, p3.z * 1.01)];
    (0..=n).map(|i| curve(&ways, i as f32 / n as f32)).collect()
}

/// Strings that a lot of hair hangs on together: every part of it follows the two it lies between.
struct Strings {
    az: Vec<f32>,
    base: Vec<u8>,
    top: f32,
    len: f32,
    links: usize,
}

impl Strings {
    /// At these angles, beginning `top` millimetres over the middle of the head and `len` long.
    fn new(s: &mut Salon, az: &[f32], top: f32, len: f32, stiff: f32) -> Strings {
        let links = 4;
        let (h, hs) = (s.b.head(), s.b.build.head);
        let base = az
            .iter()
            .map(|a| {
                let p = over(*a, 0.0, 12.0);
                s.b.hair_chain(h + v3(p.x, top * 0.001, p.z) * hs, v3(p.x * 0.4, -1.0, p.z.max(0.0) * 0.6).normalize(), len * 0.001 * hs, links, stiff)
            })
            .collect();
        Strings { az: az.to_vec(), base, top: h.y + top * 0.001 * hs, len: len * 0.001 * hs, links }
    }
    /// Hangs something modelled round the head on them.
    fn hold(&self, s: &mut Salon, b: Builder, pen: f32) {
        let h = s.b.head();
        let mut m = b.finish().rigid(HEAD);
        for v in &mut m.verts {
            let p = Vec3::from(v.v.pos);
            let x = (self.top - p.y) / self.len * self.links as f32;
            if x <= 0.0 {
                continue;
            }
            // Round from the front, always the short way over the back.
            let mut a = (p.x - h.x).atan2(-(p.z - h.z)).to_degrees();
            if a < 0.0 {
                a += 360.0;
            }
            let i = (1..self.az.len() - 1).rev().find(|&i| self.az[i] <= a).unwrap_or(0);
            let side = saturate((a - self.az[i]) / (self.az[i + 1] - self.az[i]));
            let t = (x - 0.5).clamp(0.0, self.links as f32 - 1.0);
            let k = (t as usize).min(self.links - 1);
            let y = smoothstep(0.0, 1.0, t - k as f32);
            let q = (k + 1).min(self.links - 1);
            let held = 1.0 - smoothstep(0.0, 0.9, x);
            let mut w = vec![(HEAD, held)];
            for (c, wc) in [(i, 1.0 - side), (i + 1, side)] {
                for (l, wl) in [(k, if q == k { 1.0 } else { 1.0 - y }), (q, if q == k { 0.0 } else { y })] {
                    w.push((self.base[c] + l as u8, (1.0 - held) * wc * wl));
                }
            }
            w.retain(|e| e.1 > 0.004);
            w.sort_by(|a, b| b.1.total_cmp(&a.1));
            (v.joints, v.weights) = crate::sdf::pack_weights(&w);
        }
        let from = s.b.mesh.verts.len();
        s.b.mesh.append(m);
        s.b.mesh.pen(from, pen);
    }
}

/// From one place on the head to another, the shortest way, `off` millimetres over the skin.
fn along(from: [f32; 2], to: Vec3, off: f32, n: usize) -> Vec<Vec3> {
    let a = (toward(from[0], from[1]) / SKULL_R).normalize();
    let b = ((to - SKULL) / SKULL_R).normalize();
    let w = a.dot(b).clamp(-1.0, 1.0).acos().max(1e-3);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let d = (a * ((1.0 - t) * w).sin() + b * (t * w).sin()) / w.sin();
            SKULL + d * (SKULL_R + off * 0.001 * lerp(0.55, 1.0, smoothstep(0.0, 0.2, t)))
        })
        .collect()
}

// ---------------------------------------------------------------- Cuts

/// Round, and as big as it wants to be.
pub fn afro(s: &mut Salon) {
    let big = 50.0 * (1.0 + 0.40 * s.full + 0.25 * s.long);
    let thick = move |az: f32, el: f32| {
        let e = hairline(az, 0.0);
        // Over the brow it leans forward slowly, at the sides it stands out at once: round from
        // every side, and widest at the ears.
        let soon = lerp(30.0, 17.0, smoothstep(30.0, 80.0, az.abs()));
        big * smoothstep(-5.0, soon, el - e).powf(0.60) * (1.0 - 0.34 * smoothstep(-16.0, -50.0, el)) * (1.0 - 0.10 * smoothstep(50.0, 90.0, el)) + 1.0
    };
    s.cloud(&thick, 470, 17.5, 0.72, 9, 1.0, 0.60);
}

/// A finger's breadth, with a line at the front that was drawn by somebody who takes pride in it.
pub fn short(s: &mut Salon) {
    let deep = 9.0 * (1.0 + 0.45 * s.full + 0.55 * s.long);
    let (low, high) = (s.stubble(0.30), s.stubble(0.92));
    // Faded out towards the ears.
    s.shell(-1.0, &|_, _| 1.4, &|az, el| { let edge = lerp(26.0, -8.0, smoothstep(55.0, 100.0, az.abs().min(180.0 - az.abs() + 60.0))); Mat { color: low.color.lerp(high.color, smoothstep(-34.0, edge, el)), ..low } });
    let thick = move |az: f32, el: f32| {
        let a = az.abs();
        // Full on top, close at the sides.
        let line = if a < 50.0 { hairline(az, -1.0) - 2.0 } else { lerp(34.0, 12.0, smoothstep(60.0, 150.0, a)) };
        deep * smoothstep(line - 2.0, line + 26.0, el).powf(0.7)
    };
    let k = s.hair;
    let lumps: Vec<Lump> = spread(620)
        .enumerate()
        .filter_map(|(i, d)| {
            let j = |q: u32| hash01(i as i32, 9, q) * 2.0 - 1.0;
            let (az, el) = angles(d);
            let t = thick(az, el);
            if el < hairline(az, -1.0) + 2.5 || t < 1.4 {
                return None;
            }
            Some(Lump { at: over(az, el, t - 2.0), out: d, r: 0.0088 * (1.0 + 0.18 * j(1)) * lerp(0.75, 1.0, saturate(t / deep)), up: 0.85, tone: 0.5 + 0.5 * j(2) })
        })
        .collect();
    let full = s.hair;
    s.hair = k;
    s.curls(&lumps, (SKULL, SKULL_R + deep * 0.001), 7, 0.50, 60);
    s.hair = full;
}

/// Roots of what hangs in rows round the head: how high, how many, how far they start from the
/// face, how far they stand off, the angle down to which they lie on the head.
const TIERS: [(f32, usize, f32, f32, f32); 5] = [(-24.0, 10, 112.0, 4.0, -34.0), (4.0, 13, 84.0, 8.0, -14.0), (28.0, 15, 60.0, 13.0, 0.0), (52.0, 17, 0.0, 19.0, 8.0), (76.0, 11, 0.0, 25.0, 14.0)];

/// Every strand of a head of them: where it grows, the tier, a number of its own.
fn tiers(gap: f32) -> Vec<(f32, f32, usize, usize)> {
    let mut all = vec![];
    for (t, (el, n, open, _, _)) in TIERS.iter().enumerate() {
        for i in 0..*n {
            let a = lerp(*open, 360.0 - *open, (i as f32 + 0.5) / *n as f32);
            let a = if a > 180.0 { a - 360.0 } else { a };
            if t == 3 && a.abs() < gap {
                continue;
            }
            all.push((a + 3.0 * (hash01(i as i32, t as i32, 3) - 0.5), *el, t, all.len()));
        }
    }
    all
}

/// Two strands each, down to the chin, and they bounce.
pub fn twists(s: &mut Salon) {
    let mm = 34.0 * s.long;
    let scalp = s.stubble(0.80);
    s.shell(0.0, &|_, _| 2.2, &|_, _| scalp);
    let more = 1.0 + 0.30 * s.full;
    let mut b = Builder::new();
    for (az, el, tier, id) in tiers(0.0) {
        let (_, _, _, off, to) = TIERS[tier];
        let j = |q: u32| hash01(id as i32, 2, q) * 2.0 - 1.0;
        // Whatever grows in front falls to the left, out of the eyes; all but one.
        let front = az.abs() < 52.0;
        let turn = if front { -26.0 - 0.45 * az + 8.0 * j(1) } else { 5.0 * j(1) };
        let a = (az + turn).abs();
        let end = lerp(4.0, -64.0, smoothstep(26.0, 66.0, a)) - mm * lerp(0.4, 1.0, smoothstep(20.0, 60.0, a)) + 11.0 * j(2);
        let to = if a < 58.0 { 34.0 } else { to };
        let line = hang(az, el, to, turn, off * more + 2.0 * j(3), end, 34);
        s.rope(&mut b, &line, &|t| 7.6 * more * lerp(0.8, 1.0, smoothstep(0.0, 0.15, t)) * lerp(1.0, 0.62, smoothstep(0.75, 1.0, t)), 30.0, 0.34, 8, 60 + id, 1.0);
    }
    let from = s.b.mesh.verts.len();
    s.b.attach(HEAD, b);
    s.b.mesh.pen(from, 0.75);
}

/// Years of them, half tied back.
pub fn locs(s: &mut Salon) {
    let mm = 70.0 * s.long;
    let scalp = s.stubble(0.80);
    s.shell(0.0, &|_, _| 2.2, &|_, _| scalp);
    let more = 1.0 + 0.24 * s.full;
    const TIE: [f32; 3] = [0.0, 48.0, -112.0];
    let knot = v3(TIE[0], TIE[1], -TIE[2]) * 0.001;
    let thick = |id: usize| move |t: f32| 7.4 * more * lerp(0.75, 1.0, smoothstep(0.0, 0.12, t)) * (1.0 + 0.10 * (t * 31.0 + id as f32 * 1.7).sin()) * lerp(1.0, 0.80, smoothstep(0.85, 1.0, t));
    let hung = Strings::new(s, &[62.0, 112.0, 152.0, 180.0, 208.0, 248.0, 298.0], -20.0, 250.0 + mm, 2.4);
    let mut b = Builder::new();
    let mut id = 60;
    for (az, el, tier, _) in tiers(0.0) {
        id += 1;
        let j = |q: u32| hash01(id as i32, 4, q) * 2.0 - 1.0;
        let (_, _, _, off, to) = TIERS[tier];
        if tier >= 3 {
            // Back to the knot, and out of it again.
            let mut line = along([az, el.min(if az.abs() < 60.0 { 47.0 } else { el })], knot + v3(0.004 * j(1), 0.006 * j(2), 0.0), 9.0 * more + 3.0 * j(3), 14);
            let end = -150.0 - mm + 26.0 * j(4);
            let x = 0.052 * j(1);
            let out = [knot, knot + v3(x * 0.25, 0.004, 0.022), knot + v3(x * 0.6, -0.030, 0.034), v3(x, -0.060, 0.128), v3(x * 1.15, end * 0.0005 - 0.03, 0.136), v3(x * 1.2, end * 0.001, 0.140)];
            line.extend((1..=30).map(|i| curve(&out, i as f32 / 30.0)));
            s.rope(&mut b, &line, &thick(id), 46.0, 0.20, 7, id, 1.0);
        } else {
            let front = az.abs() < 84.0;
            let end = -168.0 - mm + 30.0 * j(2) + if front { 30.0 } else { 0.0 };
            let line = hang(az, el, to, 4.0 * j(1), off * 0.8 * more + 2.0 * j(3), end, 34);
            s.rope(&mut b, &line, &thick(id), 46.0, 0.20, 7, id, 1.0);
            if id % 6 == 1 {
                s.cuff(&mut b, &line, 0.72, 7.6 * more);
            }
        }
    }
    // What it is tied with.
    let hs = s.b.build.head;
    let c = s.b.head() + knot * hs;
    b.with(s.ribbon);
    let ring: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; c + v3(a.sin() * 0.0205, a.cos() * 0.0190, 0.012) * hs }).collect();
    b.tube(&ring, &[0.0062 * hs; 19], 8, 1.0, Vec3::Z, false);
    hung.hold(s, b, 0.75);
}

/// Plaited flat along the head from the brow to the crown, and let go there.
pub fn rows(s: &mut Salon) {
    let scalp = s.stubble(0.52);
    s.shell(-1.0, &|_, _| 0.8, &|_, _| scalp);
    const TIE: [f32; 3] = [0.0, 88.0, -84.0];
    let knot = v3(TIE[0], TIE[1], -TIE[2]) * 0.001;
    let mut b = Builder::new();
    let from = [
        [6.0, 43.0], [20.0, 42.0], [34.0, 37.5], [47.0, 28.0], [57.0, 12.0], [70.0, -8.0], [104.0, -4.0], [122.0, -20.0], [140.0, -34.0], [162.0, -43.0],
    ];
    for (i, r) in from.iter().flat_map(|r| [*r, [-r[0], r[1]]]).enumerate() {
        let line = along(r, knot, 4.2, 44);
        s.rope(&mut b, &line, &|t| 6.2 * lerp(0.42, 1.0, smoothstep(0.0, 0.18, t)) * lerp(1.0, 0.72, smoothstep(0.75, 1.0, t)), 19.0, 0.36, 7, 60 + i, 0.72);
    }
    let at = s.b.mesh.verts.len();
    s.b.attach(HEAD, b);
    s.b.mesh.pen(at, 0.6);
    s.band([0.0, 92.0, -92.0], v3(0.0, 0.62, 0.78), 26.0);
    s.puff([0.0, 114.0, -122.0], 50.0, 100);
}

/// Parted in the middle, and one for either side.
pub fn puffs(s: &mut Salon) {
    let k = s.hair;
    let scalp = s.stubble(0.55);
    // Smooth down to the puffs, with the parting left bare.
    s.shell(-1.0, &|az, el| { let x = toward(az, el).x.abs(); 5.0 * smoothstep(0.03, 0.10, x) }, &|az, el| { let x = toward(az, el).x.abs(); if x < 0.045 { scalp } else { k.mat(0.30) } });
    let mut b = Builder::new();
    let mut id = 60;
    for x in [-1.0f32, 1.0] {
        let knot = v3(x * 0.066, 0.082, 0.040);
        for r in [[5.0, 43.0], [18.0, 42.0], [32.0, 38.0], [46.0, 28.0], [57.0, 12.0], [70.0, -8.0], [104.0, -5.0], [122.0, -22.0], [142.0, -35.0], [160.0, -42.0], [174.0, -30.0], [175.0, 0.0], [175.0, 34.0]] {
            id += 1;
            let line = along([r[0] * x, r[1]], knot, 7.0, 16);
            s.rope(&mut b, &line, &|t| 6.4 * lerp(0.30, 1.0, smoothstep(0.0, 0.3, t)) * lerp(1.0, 0.7, t), 400.0, 0.10, 6, id, 0.50);
        }
    }
    let at = s.b.mesh.verts.len();
    s.b.attach(HEAD, b);
    s.b.mesh.pen(at, 0.45);
    for x in [-1.0f32, 1.0] {
        s.band([x * 72.0, 90.0, -44.0], v3(x * 0.66, 0.70, 0.20), 23.0);
        s.puff([x * 98.0, 112.0, -54.0], 43.0, if x > 0.0 { 100 } else { 300 });
    }
}

/// Ninety of them, it says on the bill. Down to the waist, with a ring on some.
pub fn braids(s: &mut Salon) {
    let mm = 80.0 * s.long;
    let scalp = s.stubble(0.72);
    s.shell(0.0, &|_, _| 2.0, &|_, _| scalp);
    let more = 1.0 + 0.22 * s.full;
    let hung = Strings::new(s, &[58.0, 104.0, 150.0, 180.0, 210.0, 256.0, 302.0], -24.0, 330.0 + mm, 2.2);
    let mut b = Builder::new();
    for (az, el, tier, id) in tiers(0.0) {
        let (_, _, _, off, to) = TIERS[tier];
        let j = |q: u32| hash01(id as i32, 6, q) * 2.0 - 1.0;
        // From a parting on the left everything goes over to where it belongs.
        let turn = if az.abs() < 70.0 && tier >= 3 {
            let side = if az > -20.0 { 1.0 } else { -1.0 };
            side * (76.0 + 10.0 * j(1)) - az
        } else {
            4.0 * j(1)
        };
        let end = -262.0 - mm + 34.0 * j(2);
        let line = hang(az, el, if turn.abs() > 12.0 { 10.0 } else { to }, turn, off * 0.92 * more + 2.0 * j(3), end, 46);
        s.rope(&mut b, &line, &|t| 6.0 * more * lerp(0.9, 1.0, smoothstep(0.0, 0.1, t)) * lerp(1.0, 0.66, smoothstep(0.86, 1.0, t)), 24.0, 0.30, 6, 60 + id, 1.0);
        if id % 5 == 2 {
            s.cuff(&mut b, &line, 0.52 + 0.10 * j(4), 7.0 * more);
        }
        s.cuff(&mut b, &line, 0.97, 5.0 * more);
    }
    hung.hold(s, b, 0.65);
}

/// Corkscrews, every one with its own idea of where down is.
pub fn ringlets(s: &mut Salon) {
    let mm = 46.0 * s.long;
    let k = s.hair;
    let more = 1.0 + 0.34 * s.full;
    s.shell(0.0, &|az, el| 13.0 * more * smoothstep(0.0, 30.0, el - hairline(az, 0.0)), &|_, _| k.mat(0.08));
    let hung = Strings::new(s, &[60.0, 110.0, 150.0, 180.0, 210.0, 250.0, 300.0], -30.0, 130.0 + mm, 3.4);
    let mut b = Builder::new();
    for (az, el, tier, id) in tiers(0.0).into_iter().filter(|t| t.3 % 7 != 3) {
        let (_, _, _, off, to) = TIERS[tier];
        let j = |q: u32| hash01(id as i32, 8, q) * 2.0 - 1.0;
        let front = az.abs() < 50.0;
        let side = if az > 14.0 { 1.0 } else { -1.0 };
        let turn = if front && tier >= 3 { side * 34.0 - az * 0.30 + 6.0 * j(1) } else { 5.0 * j(1) };
        let a = (az + turn).abs();
        let end = lerp(-2.0, -118.0, smoothstep(28.0, 72.0, a)) - mm * lerp(0.4, 1.0, smoothstep(20.0, 60.0, a)) + 15.0 * j(2);
        let n = 58;
        let axis = hang(az, el, if a < 58.0 { 30.0 } else { to + 4.0 }, turn, (off + 7.0) * more + 3.0 * j(3), end, n);
        // Round the axis it goes, wider and wider.
        let mut along = 0.0;
        let way = if id % 2 == 0 { 1.0 } else { -1.0 };
        let line: Vec<Vec3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                if i > 0 {
                    along += axis[i].distance(axis[i - 1]) * 1000.0;
                }
                let d = (axis[(i + 1).min(n)] - axis[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
                let u = d.cross(Vec3::X).normalize_or(Vec3::Z);
                let v = d.cross(u);
                let (sn, cs) = (way * along / (33.0 + 7.0 * j(5)) * TAU + 3.0 * j(6)).sin_cos();
                axis[i] + (u * cs + v * sn) * (0.0128 + 0.0026 * j(7)) * more * smoothstep(0.05, 0.42, t) * lerp(1.0, 0.66, smoothstep(0.80, 1.0, t))
            })
            .collect();
        s.rope(&mut b, &line, &|t| 7.8 * more * lerp(0.8, 1.0, smoothstep(0.0, 0.1, t)) * lerp(1.0, 0.20, smoothstep(0.86, 1.0, t)), 900.0, 0.0, 6, 60 + id, 0.70);
    }
    hung.hold(s, b, 0.62);
}

impl Salon<'_> {
    /// A band round the foot of a puff.
    fn band(&mut self, at: [f32; 3], out: Vec3, r: f32) {
        let hs = self.b.build.head;
        let c = self.b.head() + v3(at[0], at[1], -at[2]) * 0.001 * hs;
        let out = out.normalize();
        let x = out.cross(Vec3::Y).normalize_or(Vec3::X);
        let y = x.cross(out);
        let mut m = Builder::new();
        m.with(self.ribbon);
        let ring: Vec<Vec3> = (0..=22).map(|i| { let a = i as f32 / 22.0 * TAU; c + (x * a.sin() + y * a.cos()) * r * 0.001 * hs }).collect();
        m.tube(&ring, &[0.0070 * hs; 23], 8, 1.0, out, false);
        self.b.attach(HEAD, m);
    }
}
