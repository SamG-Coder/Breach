//! Leaves, trees, bushes and rocks, all grown from numbers.

use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Mat4, Quat, Vec2, Vec3, Vec3Swizzles};

/// Cut-out textures, stored after the surface layers.
pub mod leaf {
    pub const BROAD: u8 = 16;
    pub const NEEDLE: u8 = 17;
    pub const BIRCH: u8 = 18;
    pub const SAKURA: u8 = 19;
    pub const FERN: u8 = 20;
    pub const BUSH: u8 = 21;
    pub const IVY: u8 = 22;
    pub const REED: u8 = 23;
    /// Sheets of paper where others have leaves.
    pub const PAGES: u8 = 24;
    /// A thread with pages on it, hanging down.
    pub const THREAD: u8 = 25;
    /// Quills, growing out of ink.
    pub const QUILL: u8 = 26;
    /// Broad leaves in the gold of a dry country; a tint makes olive of them.
    pub const DRY: u8 = 27;
    pub const COUNT: usize = 12;
}

pub struct LeafAtlas {
    pub size: u32,
    /// [layer][mip] rgba8: gamma-2 colour and coverage.
    pub albedo: Vec<Vec<Vec<u8>>>,
    /// [layer][mip] rgba8: normal xy, translucency, occlusion.
    pub normal: Vec<Vec<Vec<u8>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Outline {
    Oval,
    Heart,
    Needle,
    Petal,
    Blade,
    Sheet,
}

#[derive(Clone, Copy)]
struct Stamp {
    base: Vec2,
    angle: f32,
    len: f32,
    width: f32,
    shape: Outline,
    color: Vec3,
    tilt: Vec2,
    trans: f32,
    shadow: f32,
}

struct Canvas {
    n: usize,
    col: Vec<[f32; 4]>,
    nor: Vec<[f32; 4]>,
    /// Outlines that have been used so far, ready to look up.
    widths: Vec<(Outline, std::rc::Rc<Vec<f32>>)>,
}

fn half_width(s: Outline, u: f32) -> f32 {
    match s {
        Outline::Oval => (PI * u.powf(0.82)).sin().max(0.0).powf(0.85),
        Outline::Heart => {
            (PI * u.powf(0.55)).sin().max(0.0).powf(0.75)
        }
        Outline::Needle => smoothstep(0.0, 0.08, u) * smoothstep(1.0, 0.65, u),
        Outline::Petal => smoothstep(0.0, 0.75, u).powf(0.8) * (1.0 - smoothstep(0.86, 1.0, u)).powf(0.5),
        Outline::Blade => smoothstep(0.0, 0.05, u) * (1.0 - u).powf(0.55),
        Outline::Sheet => smoothstep(0.0, 0.012, u) * smoothstep(1.0, 0.988, u) * (0.94 + 0.06 * u),
    }
}

impl Canvas {
    fn new(n: usize) -> Self {
        Canvas { n, col: vec![[0.0; 4]; n * n], nor: vec![[0.0, 0.0, 0.5, 1.0]; n * n], widths: Vec::new() }
    }

    fn stamp(&mut self, s: &Stamp) {
        const STEPS: usize = 1024;
        let table = match self.widths.iter().find(|w| w.0 == s.shape) {
            Some(w) => w.1.clone(),
            None => {
                let t = std::rc::Rc::new((0..=STEPS).map(|i| half_width(s.shape, i as f32 / STEPS as f32)).collect::<Vec<f32>>());
                self.widths.push((s.shape, t.clone()));
                t
            }
        };
        let width = |u: f32| {
            let x = u * STEPS as f32;
            let i = (x as usize).min(STEPS - 1);
            lerp(table[i], table[i + 1], x - i as f32)
        };
        let n = self.n as f32;
        let d = Vec2::new(s.angle.cos(), s.angle.sin());
        let p = d.perp();
        let tip = s.base + d * s.len;
        let r = s.len * s.width + 0.03;
        let lo = ((s.base.min(tip) - r) * n).floor().max(Vec2::ZERO);
        let hi = ((s.base.max(tip) + r) * n).ceil().min(Vec2::splat(n - 1.0));
        let inside = |q: Vec2| -> (f32, f32, f32) {
            let u = q.dot(d) / s.len;
            let v = q.dot(p) / (s.len * s.width);
            if !(0.0..=1.0).contains(&u) {
                return (-1.0, u, v);
            }
            ((width(u) - v.abs()) * s.len * s.width * n, u, v)
        };
        for y in lo.y as usize..=hi.y as usize {
            for x in lo.x as usize..=hi.x as usize {
                let q = (Vec2::new(x as f32, y as f32) + 0.5) / n - s.base;
                let i = y * self.n + x;
                // Shade whatever lies beneath.
                if s.shadow > 0.0 {
                    let (e, _, _) = inside(q - Vec2::new(0.006, 0.014));
                    let k = saturate(e / (0.012 * n) + 0.4) * s.shadow;
                    if k > 0.0 {
                        self.nor[i][3] *= 1.0 - k * 0.30;
                        for c in 0..3 {
                            self.col[i][c] *= 1.0 - k * 0.20;
                        }
                    }
                }
                let (e, u, v) = inside(q);
                let a = saturate(e + 0.5);
                if a <= 0.0 {
                    continue;
                }
                // Two flat tones, one either side of the rib.
                let w = width(u).max(0.05);
                let mut c = s.color * if v > 0.0 { 1.10 } else { 0.92 };
                if matches!(s.shape, Outline::Petal) {
                    c = s.color.lerp(Vec3::new(0.74, 0.20, 0.36), smoothstep(0.24, 0.10, u) * 0.45);
                }
                let nx = v / w * 0.20;
                let nn = p * nx + s.tilt;
                let g = Vec3::new(c.x.max(0.0).sqrt(), c.y.max(0.0).sqrt(), c.z.max(0.0).sqrt());
                let cur = &mut self.col[i];
                for k in 0..3 {
                    cur[k] = lerp(cur[k], g[k], a);
                }
                cur[3] = cur[3].max(a);
                let m = &mut self.nor[i];
                *m = [
                    lerp(m[0], nn.x.clamp(-0.9, 0.9), a),
                    lerp(m[1], nn.y.clamp(-0.9, 0.9), a),
                    lerp(m[2], s.trans, a),
                    lerp(m[3], 1.0, a),
                ];
            }
        }
    }

    fn twig(&mut self, a: Vec2, b: Vec2, w: f32, color: Vec3) {
        let d = b - a;
        self.stamp(&Stamp {
            base: a,
            angle: d.y.atan2(d.x),
            len: d.length(),
            width: w / d.length(),
            shape: Outline::Needle,
            color,
            tilt: Vec2::ZERO,
            trans: 0.0,
            shadow: 0.0,
        });
    }

    /// A sheet of paper, and with some luck a few lines on it.
    fn sheet(&mut self, s: &Stamp, lines: usize, r: &mut Rng) {
        self.stamp(s);
        let d = Vec2::new(s.angle.cos(), s.angle.sin());
        for j in 0..lines {
            let from = s.base + d * s.len * (0.16 + 0.125 * j as f32) - d.perp() * s.len * s.width * 0.68;
            self.twig(from, from + d.perp() * s.len * s.width * 1.36 * r.range(0.45, 1.0), 0.0021, Vec3::new(0.085, 0.070, 0.100));
        }
    }

    /// Bleeds colour into empty texels, then builds mips that keep coverage, so
    /// distant trees do not go bald.
    fn finish(mut self) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let mut avg = [0.0f32; 4];
        for c in &self.col {
            for k in 0..3 {
                avg[k] += c[k] * c[3];
            }
            avg[3] += c[3];
        }
        let w = avg[3].max(1e-3);
        for c in &mut self.col {
            for k in 0..3 {
                c[k] = lerp(avg[k] / w, c[k], saturate(c[3] * 4.0));
            }
        }
        let coverage = |c: &[[f32; 4]], s: f32| c.iter().filter(|t| t[3] * s > 0.42).count() as f32 / c.len() as f32;
        let want = coverage(&self.col, 1.0);
        let (mut cols, mut nors) = (Vec::new(), Vec::new());
        let mut n = self.n;
        loop {
            let (mut lo, mut hi) = (0.5f32, 6.0f32);
            if n < self.n {
                for _ in 0..12 {
                    let m = (lo + hi) * 0.5;
                    if coverage(&self.col, m) < want {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
            } else {
                hi = 1.0;
            }
            cols.push(self.col.iter().flat_map(|c| [unorm8(c[0]), unorm8(c[1]), unorm8(c[2]), unorm8(c[3] * hi)]).collect());
            nors.push(
                self.nor
                    .iter()
                    .flat_map(|m| [unorm8(m[0] * 0.5 + 0.5), unorm8(m[1] * 0.5 + 0.5), unorm8(m[2]), unorm8(m[3])])
                    .collect(),
            );
            if n == 1 {
                break;
            }
            let h = n / 2;
            let down = |src: &[[f32; 4]], weigh: Option<&[[f32; 4]]>| -> Vec<[f32; 4]> {
                (0..h * h)
                    .map(|i| {
                        let (x, y) = (i % h * 2, i / h * 2);
                        let mut s = [0.0f32; 4];
                        let mut tw = 0.0;
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let j = (y + dy) * n + x + dx;
                            let w = weigh.map_or(src[j][3], |c| c[j][3]) + 0.02;
                            for k in 0..4 {
                                s[k] += src[j][k] * w;
                            }
                            tw += w;
                        }
                        let mut o = s.map(|v| v / tw);
                        if weigh.is_none() {
                            // Coverage itself is a plain average.
                            o[3] = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(dx, dy)| src[(y + dy) * n + x + dx][3]).sum::<f32>() / 4.0;
                        }
                        o
                    })
                    .collect()
            };
            let nor = down(&self.nor, Some(&self.col));
            let col = down(&self.col, None);
            self.col = col;
            self.nor = nor;
            n = h;
        }
        (cols, nors)
    }
}

impl LeafAtlas {
    pub fn paint(size: u32) -> Self {
        Self::paint_some(size, 0..leaf::COUNT)
    }
    /// Only a few of the layers.
    pub fn paint_some(size: u32, layers: std::ops::Range<usize>) -> Self {
        let mut a = LeafAtlas { size, albedo: Vec::new(), normal: Vec::new() };
        for l in layers {
            let (c, n) = Self::layer(l as u8 + leaf::BROAD, size as usize).finish();
            a.albedo.push(c);
            a.normal.push(n);
        }
        a
    }

    fn layer(which: u8, n: usize) -> Canvas {
        let mut c = Canvas::new(n);
        let mut r = Rng::new(which as u64 * 77 + 5);
        let v = Vec3::new;
        let up = -PI * 0.5;
        // Three pots of paint: what lies under, the body, and what catches the light.
        let mix3 = |t: f32, p: [Vec3; 3]| if t < 0.42 { p[0] } else if t < 0.80 { p[1] } else { p[2] };
        match which {
            leaf::PAGES => {
                // The way other crowns are painted, only that these are sheets: a fold down the middle of each,
                // the free edge standing over the dark of the next, and somebody's hand on every other one.
                let cream = [v(0.470, 0.335, 0.170), v(0.800, 0.655, 0.405), v(0.940, 0.870, 0.700)];
                let gold = [v(0.400, 0.210, 0.045), v(0.720, 0.430, 0.085), v(0.900, 0.640, 0.190)];
                let count = 50;
                for i in 0..count {
                    let k = i as f32 / count as f32;
                    let y = lerp(0.27, 0.92, k) + r.s() * 0.05;
                    let half = 0.37 * (PI * ((y - 0.06) * 1.02).clamp(0.05, 0.95)).sin().powf(0.45);
                    let x = r.s() * half;
                    let paint = if r.chance(0.28) { gold } else { cream };
                    let s = Stamp {
                        base: Vec2::new(0.5 + x, y),
                        angle: up + x * 1.9 + r.s() * 0.60,
                        len: r.range(0.185, 0.250),
                        width: r.range(0.33, 0.41),
                        shape: Outline::Sheet,
                        color: mix3(1.02 - 0.85 * k + 0.32 * r.s(), paint),
                        tilt: Vec2::new(r.s(), r.s()) * 0.24,
                        trans: 0.95,
                        shadow: 0.85,
                    };
                    let lines = if r.chance(0.5) { 3 + r.below(4) } else { 0 };
                    c.sheet(&s, lines, &mut r);
                }
            }
            leaf::THREAD => {
                // It hangs from the lower edge of the picture, where it is tied on, to the upper one.
                let at = |t: f32| Vec2::new(0.5 + 0.016 * (t * 7.0).sin(), 1.0 - t * 0.97);
                for i in 0..12 {
                    c.twig(at(i as f32 / 12.0), at((i as f32 + 1.08) / 12.0), 0.0040, v(0.140, 0.095, 0.075));
                }
                for i in 0..9 {
                    let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
                    let t = 0.07 + i as f32 * 0.097;
                    let paint = if i % 4 == 2 { v(0.760, 0.480, 0.110) } else { v(0.900, 0.820, 0.620) };
                    let s = Stamp { base: at(t) - Vec2::new(side * 0.012, 0.0), angle: up + side * r.range(0.30, 0.75), len: r.range(0.125, 0.160), width: 0.36, shape: Outline::Sheet, color: paint * r.range(0.86, 1.04), tilt: Vec2::new(side * 0.25, 0.0), trans: 0.95, shadow: 0.7 };
                    c.sheet(&s, if r.chance(0.6) { 4 } else { 0 }, &mut r);
                }
            }
            leaf::QUILL => {
                for i in 0..11 {
                    let k = i as f32 / 10.0 * 2.0 - 1.0;
                    let a = up + k * 0.52 + r.s() * 0.07;
                    let (len, b) = (r.range(0.70, 0.94) * (1.0 - 0.18 * k.abs()), Vec2::new(0.5 + k * 0.10, 1.0));
                    let d = Vec2::from_angle(a);
                    let tone = r.range(0.80, 1.0);
                    // A bare shaft, a vane on both sides of it, and the tip dipped.
                    c.twig(b, b + d * len * 0.96, 0.0052, v(0.620, 0.520, 0.380));
                    c.stamp(&Stamp { base: b + d * len * 0.28, angle: a, len: len * 0.72, width: 0.092, shape: Outline::Oval, color: v(0.930, 0.900, 0.830) * tone, tilt: Vec2::new(k * 0.3, 0.0), trans: 0.8, shadow: 0.8 });
                    c.stamp(&Stamp { base: b + d * len * 0.80, angle: a, len: len * 0.20, width: 0.20, shape: Outline::Blade, color: v(0.040, 0.034, 0.055), tilt: Vec2::ZERO, trans: 0.2, shadow: 0.0 });
                    c.twig(b + d * len * 0.25, b + d * len * 0.90, 0.0028, v(0.520, 0.440, 0.330));
                }
            }
            leaf::BROAD | leaf::BIRCH | leaf::BUSH | leaf::DRY => {
                // A clump that hangs like a shingle: leaves fan out towards the free edge, and
                // the light ones lie at the tips, over the dark of the next clump below.
                let (count, len, wid, shape, paint) = match which {
                    leaf::BROAD => (96, 0.225, 0.25, Outline::Oval, [v(0.050, 0.190, 0.062), v(0.115, 0.330, 0.070), v(0.255, 0.480, 0.085)]),
                    leaf::BIRCH => (112, 0.185, 0.29, Outline::Heart, [v(0.105, 0.265, 0.060), v(0.235, 0.430, 0.070), v(0.430, 0.590, 0.105)]),
                    leaf::DRY => (104, 0.200, 0.27, Outline::Oval, [v(0.330, 0.200, 0.050), v(0.620, 0.430, 0.095), v(0.860, 0.680, 0.210)]),
                    _ => (104, 0.200, 0.23, Outline::Oval, [v(0.040, 0.165, 0.066), v(0.085, 0.285, 0.085), v(0.185, 0.420, 0.100)]),
                };
                for i in 0..count {
                    // From the free edge back to the root.
                    let k = i as f32 / count as f32;
                    let y = lerp(0.23, 0.90, k) + r.s() * 0.05;
                    let half = 0.40 * (PI * ((y - 0.06) * 1.02).clamp(0.05, 0.95)).sin().powf(0.45);
                    let x = r.s() * half;
                    c.stamp(&Stamp {
                        base: Vec2::new(0.5 + x, y),
                        angle: up + x * 2.3 + r.s() * 0.42,
                        len: len * r.range(0.80, 1.15),
                        width: wid * r.range(0.88, 1.12),
                        shape,
                        color: mix3(1.02 - 0.85 * k + 0.32 * r.s(), paint),
                        tilt: Vec2::new(r.s(), r.s()) * 0.22,
                        trans: 0.9,
                        shadow: 0.7,
                    });
                }
            }
            leaf::NEEDLE => {
                // A bough of fir as a brush would put it: long fingers hanging off a spine.
                let (base, tip) = (Vec2::new(0.5, 1.0), Vec2::new(0.5, 0.05));
                let paint = [v(0.028, 0.120, 0.085), v(0.060, 0.215, 0.115), v(0.150, 0.340, 0.130)];
                for (pass, tone) in [(0u32, 0.25f32), (1, 0.62), (2, 0.92)] {
                    for i in 0..15 {
                        let t = (i as f32 + 0.33 * pass as f32) / 15.0 * 0.93;
                        for s in [-1.0f32, 1.0] {
                            if pass == 2 && r.chance(0.45) {
                                continue;
                            }
                            let l = (0.47 * (1.0 - t).powf(0.70) + 0.09) * r.range(0.86, 1.08) * [1.0, 0.90, 0.62][pass as usize];
                            c.stamp(&Stamp {
                                base: base.lerp(tip, t) + Vec2::new(s * 0.012 * pass as f32, 0.0),
                                angle: up + s * (1.18 - 0.42 * t + r.s() * 0.07 - 0.10 * pass as f32),
                                len: l,
                                width: 0.034 / l.max(0.12) * [1.0, 0.84, 0.66][pass as usize],
                                shape: Outline::Blade,
                                color: mix3(tone + 0.14 * r.s(), paint),
                                tilt: Vec2::new(r.s(), r.s()) * 0.2,
                                trans: 0.5,
                                shadow: 0.55,
                            });
                        }
                    }
                }
                for k in 0..3 {
                    c.stamp(&Stamp { base: Vec2::new(0.5, 0.42), angle: up + (k as f32 - 1.0) * 0.30, len: 0.36, width: 0.085, shape: Outline::Blade, color: paint[1], tilt: Vec2::ZERO, trans: 0.5, shadow: 0.5 });
                }
            }
            leaf::SAKURA => {
                let paint = [v(0.900, 0.470, 0.590), v(0.980, 0.640, 0.735), v(1.000, 0.790, 0.860)];
                let flowers = 58;
                for i in 0..flowers {
                    let k = i as f32 / flowers as f32;
                    let a = i as f32 * 2.39996 + r.s() * 0.3;
                    let p = Vec2::splat(0.5) + Vec2::new(a.cos(), a.sin()) * lerp(0.405, 0.02, k.powf(0.8)) * r.range(0.9, 1.05);
                    let spin = r.f() * TAU;
                    let size = r.range(0.062, 0.080);
                    let squash = r.range(0.70, 1.0);
                    let col = mix3(0.55 * k + 0.55 * r.f(), paint);
                    for j in 0..5 {
                        let pa = spin + j as f32 / 5.0 * TAU;
                        c.stamp(&Stamp {
                            base: p,
                            angle: pa,
                            len: size * lerp(1.0, squash, pa.sin().abs()),
                            width: 0.50,
                            shape: Outline::Petal,
                            color: col,
                            tilt: Vec2::new(r.s(), r.s()) * 0.15,
                            trans: 0.95,
                            shadow: if j == 0 { 0.7 } else { 0.0 },
                        });
                    }
                }
            }
            leaf::FERN => {
                let (b, e) = (Vec2::new(0.5, 1.0), Vec2::new(0.5, 0.02));
                c.twig(b, e, 0.014, v(0.24, 0.20, 0.11));
                for i in 0..15 {
                    let t = 0.07 + i as f32 / 15.0 * 0.90;
                    let l = 0.47 * (PI * (t * 0.86 + 0.13).powf(0.9)).sin().max(0.07);
                    for s in [-1.0f32, 1.0] {
                        c.stamp(&Stamp {
                            base: b.lerp(e, t),
                            angle: up + s * (1.30 - 0.45 * t),
                            len: l * r.range(0.94, 1.05),
                            width: 0.029 / l.max(0.10),
                            shape: Outline::Oval,
                            color: mix3(0.30 + 0.45 * t + 0.25 * r.f(), [v(0.200, 0.225, 0.135), v(0.400, 0.420, 0.255), v(0.700, 0.670, 0.460)]),
                            tilt: Vec2::new(s * 0.15, 0.0),
                            trans: 0.9,
                            shadow: 0.6,
                        });
                    }
                }
            }
            leaf::IVY => {
                for i in 0..84 {
                    let y = i as f32 / 84.0;
                    let spread = 0.40 * (1.0 - 0.55 * (1.0 - y));
                    let p = Vec2::new(0.5 + r.s() * spread * (0.6 + 0.4 * (y * 9.0).sin().abs()), 0.95 - y * 0.92);
                    c.stamp(&Stamp {
                        base: p,
                        angle: PI * 0.5 + r.s() * 0.8,
                        len: r.range(0.115, 0.160),
                        width: 0.52,
                        shape: Outline::Heart,
                        color: mix3(0.35 * y + 0.65 * r.f(), [v(0.050, 0.180, 0.060), v(0.105, 0.300, 0.070), v(0.230, 0.440, 0.090)]),
                        tilt: Vec2::new(r.s(), r.s()) * 0.2,
                        trans: 0.7,
                        shadow: 0.9,
                    });
                }
            }
            _ => {
                // Reeds, and three bulrushes among them.
                for i in 0..30 {
                    let x = 0.5 + r.s() * 0.30;
                    let lean = (x - 0.5) * 1.1 + r.s() * 0.14;
                    let k = i as f32 / 30.0;
                    c.stamp(&Stamp {
                        base: Vec2::new(x, 1.0),
                        angle: up + lean,
                        len: r.range(0.50, 0.92),
                        width: r.range(0.026, 0.038),
                        shape: Outline::Blade,
                        color: mix3(0.45 * k + 0.55 * r.f(), [v(0.090, 0.220, 0.060), v(0.200, 0.370, 0.075), v(0.420, 0.520, 0.130)]),
                        tilt: Vec2::new(r.s() * 0.3, 0.0),
                        trans: 0.9,
                        shadow: 0.7,
                    });
                }
                for (x, a, l) in [(0.40f32, -0.10f32, 0.92f32), (0.56, 0.05, 0.97), (0.68, 0.17, 0.84)] {
                    let (b, d) = (Vec2::new(x, 1.0), Vec2::from_angle(up + a));
                    c.twig(b, b + d * l, 0.0075, v(0.240, 0.360, 0.090));
                    c.twig(b + d * (l - 0.22), b + d * (l - 0.05), 0.026, v(0.260, 0.120, 0.050));
                }
            }
        }
        c
    }
}

// ---------------------------------------------------------------------------
// Trees
// ---------------------------------------------------------------------------

struct Limb {
    pts: Vec<Vec3>,
    radii: Vec<f32>,
    level: u32,
}

/// One rounded mass of leaves. A crown is a heap of them, the way it is painted: each is lit
/// as one ball, and has a dark heart that no sky shines through.
#[derive(Clone, Copy)]
struct Puff {
    c: Vec3,
    r: Vec3,
    tint: f32,
}

/// The dark inside of one layer of a fir: a cone.
struct Skirt {
    top: Vec3,
    out: f32,
    drop: f32,
    puff: Puff,
}

#[derive(Clone, Copy)]
struct Card {
    pos: Vec3,
    /// From the attachment point towards the far edge.
    dir: Vec3,
    normal: Vec3,
    w: f32,
    h: f32,
    pick: f32,
    tint: f32,
    /// The mass it belongs to.
    puff: Puff,
    /// Another texture than the rest of the crown has.
    leaf: Option<u8>,
}

struct Skeleton {
    limbs: Vec<Limb>,
    cards: Vec<Card>,
    /// Hearts to be filled, if the crown has any.
    puffs: Vec<Puff>,
    skirts: Vec<Skirt>,
    height: f32,
    crown: Vec3,
    crown_r: Vec3,
}

fn limb(r: &mut Rng, from: Vec3, dir: Vec3, len: f32, r0: f32, r1: f32, steps: usize, gnarl: f32, lift: f32, level: u32) -> Limb {
    let mut pts = vec![from];
    let mut radii = vec![r0];
    let mut d = dir.normalize();
    let mut p = from;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        d = (d + r.unit3() * gnarl + Vec3::Y * lift / steps as f32).normalize();
        p += d * len / steps as f32;
        pts.push(p);
        radii.push(lerp(r0, r1, t.powf(0.8)));
    }
    Limb { pts, radii, level }
}

fn on_limb(l: &Limb, t: f32) -> (Vec3, Vec3, f32) {
    let n = l.pts.len();
    let f = saturate(t) * (n - 1) as f32;
    let i = (f as usize).min(n - 2);
    let k = f - i as f32;
    (l.pts[i].lerp(l.pts[i + 1], k), (l.pts[i + 1] - l.pts[i]).normalize(), lerp(l.radii[i], l.radii[i + 1], k))
}

/// A bough from the stem into the heart of a mass: up first, then out, thinner all the way,
/// with two twigs that let go of it.
fn bough(r: &mut Rng, from: Vec3, to: Vec3, r0: f32, limbs: &mut Vec<Limb>) {
    let way = to - from;
    let bend = from + Vec3::new(way.x * 0.40, way.y * 0.62, way.z * 0.40) + r.unit3() * way.length() * 0.07;
    let at = |t: f32| from.lerp(bend, t).lerp(bend.lerp(to, t), t);
    let n = 6;
    let b = Limb { pts: (0..=n).map(|i| at(i as f32 / n as f32)).collect(), radii: (0..=n).map(|i| r0 * lerp(1.0, 0.14, (i as f32 / n as f32).powf(0.75))).collect(), level: 1 };
    for t in [0.50f32, 0.70] {
        let (p, d, q) = on_limb(&b, t);
        let side = (Quat::from_axis_angle(d, r.f() * TAU) * d.any_orthonormal_vector() + d * 0.9 + Vec3::Y * 0.3).normalize();
        let l = way.length() * r.range(0.24, 0.36);
        limbs.push(Limb { pts: vec![p, p + side * l * 0.5 + r.unit3() * l * 0.06, p + (side + Vec3::Y * 0.2) * l], radii: vec![q * 0.62, q * 0.38, 0.008], level: 2 });
    }
    limbs.push(b);
}

/// Covers a heap of puffs with sprays of leaves, `card` radii wide and `n` to a puff.
fn dress(r: &mut Rng, puffs: &[Puff], card: f32, n: usize) -> Vec<Card> {
    let mut cards = vec![];
    for (i, p) in puffs.iter().enumerate() {
        let mean = (p.r.x + p.r.y + p.r.z) / 3.0;
        let card = card * mean;
        let turn = r.f() * TAU;
        for k in 0..n {
            let y = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32;
            let a = k as f32 * 2.39996 + turn;
            let s = (1.0 - y * y).sqrt();
            let d = Vec3::new(a.cos() * s, y, a.sin() * s);
            // Underneath they sit closer, so that the mass stays flat below.
            let at = p.c + d * p.r * r.range(0.80, 0.94) * lerp(0.86, 1.0, smoothstep(-0.9, -0.3, y));
            let buried = puffs.iter().enumerate().any(|(j, q)| j != i && ((at - q.c) / q.r).length() < 0.74);
            if buried {
                continue;
            }
            // They hang down the ball like shingles, their free edge standing off it. Every fifth
            // one sticks further out, to break the outline.
            let out_of = (d / p.r).normalize();
            let hang = Vec3::NEG_Y * 0.95 + r.unit3() * 0.55;
            let down = (hang - out_of * hang.dot(out_of)).normalize_or(out_of.any_orthonormal_vector());
            let lift = if k % 5 == 0 { r.range(0.9, 1.3) } else { r.range(0.30, 0.62) };
            let dir = (down + out_of * lift).normalize();
            let normal = (out_of - dir * out_of.dot(dir) + r.unit3() * 0.12).normalize();
            let w = card * r.range(0.88, 1.18);
            cards.push(Card { pos: at, dir, normal, w, h: w, pick: r.f(), tint: p.tint * r.range(0.92, 1.06), puff: *p, leaf: None });
        }
    }
    cards
}

/// What a round-headed tree looks like: `rings` of leaf masses round the stem, each given as
/// height, distance and size (all as parts of the height of the tree) and how many.
struct Species {
    trunk: f32,
    radius: f32,
    rings: &'static [(f32, f32, f32, u32)],
    /// How flat the masses are.
    flat: f32,
    gnarl: f32,
}

fn grow(s: &Species, seed: u64) -> Skeleton {
    let mut r = Rng::new(seed);
    let h = s.trunk;
    let lean = Vec3::new(r.s() * 0.08, 1.0, r.s() * 0.08);
    let trunk = limb(&mut r, Vec3::new(0.0, -0.4, 0.0), lean, h * 0.80, s.radius, s.radius * 0.30, 7, s.gnarl * 0.45, 0.25, 0);
    let mut limbs = vec![];
    let mut puffs: Vec<Puff> = vec![];
    for (k, &(y, out, size, count)) in s.rings.iter().enumerate() {
        let turn = r.f() * TAU;
        for i in 0..count {
            let a = turn + (i as f32 + r.s() * 0.16) / count as f32 * TAU;
            let (stem, _, tr) = on_limb(&trunk, (y * 1.0).min(1.0));
            let c = Vec3::new(stem.x, 0.0, stem.z) + Vec3::new(a.cos() * out * r.range(0.88, 1.14), y + r.s() * 0.030, a.sin() * out * r.range(0.88, 1.14)) * h;
            let q = size * h * r.range(0.86, 1.14);
            // The upper masses stand in the light.
            let tint = lerp(0.84, 1.0, saturate(k as f32 / (s.rings.len() - 1).max(1) as f32)) * r.range(0.94, 1.0);
            puffs.push(Puff { c, r: Vec3::new(q, q * s.flat, q), tint });
            if out > 0.05 {
                let (from, _, fr) = on_limb(&trunk, ((y - out * 0.62) / 0.80).clamp(0.30, 0.95));
                let r0 = (fr * 0.60).min(tr.max(0.02) * 1.6).max(0.03);
                bough(&mut r, from, c, r0, &mut limbs);
            }
        }
    }
    let cards = dress(&mut r, &puffs, 0.86, 48);
    // The stem runs out in a point.
    let mut trunk = trunk;
    let (tip, d, q) = on_limb(&trunk, 1.0);
    trunk.pts.push(tip + d * h * 0.12);
    trunk.radii.push(q * 0.12);
    limbs.push(trunk);
    finish(limbs, cards, puffs, h)
}

fn finish(limbs: Vec<Limb>, cards: Vec<Card>, puffs: Vec<Puff>, trunk: f32) -> Skeleton {
    let (mut lo, mut hi) = (Vec3::splat(1e9), Vec3::splat(-1e9));
    for p in &puffs {
        lo = lo.min(p.c - p.r);
        hi = hi.max(p.c + p.r);
    }
    if puffs.is_empty() {
        (lo, hi) = (Vec3::ZERO, Vec3::new(1.0, trunk, 1.0));
    }
    let crown = (lo + hi) * 0.5 - Vec3::Y * (hi.y - lo.y) * 0.12;
    Skeleton { limbs, cards, puffs, skirts: vec![], height: hi.y.max(trunk * 0.8), crown, crown_r: ((hi - lo) * 0.5).max(Vec3::splat(0.5)) }
}

/// A dead tree: all branch, no leaf.
fn bones(h: f32, seed: u64) -> Skeleton {
    let mut r = Rng::new(seed);
    let trunk = limb(&mut r, Vec3::new(0.0, -0.4, 0.0), Vec3::new(0.12, 1.0, -0.06), h, h * 0.045, 0.03, 9, 0.17, 0.10, 0);
    let mut limbs = vec![];
    let mut az = 0.4;
    for i in 0..8 {
        let t = 0.30 + 0.085 * i as f32;
        let (p, d, tr) = on_limb(&trunk, t);
        az += 2.39996;
        let side = Quat::from_axis_angle(d, az) * d.any_orthonormal_vector();
        let br = limb(&mut r, p, d * 0.45 + side, h * lerp(0.42, 0.20, t), tr * 0.62, 0.016, 6, 0.34, 0.15, 1);
        for k in 0..4 {
            let (q, bd, rr) = on_limb(&br, 0.35 + 0.18 * k as f32);
            let sd = Quat::from_axis_angle(bd, r.f() * TAU) * bd.any_orthonormal_vector();
            let len = h * 0.13 * r.range(0.7, 1.2);
            limbs.push(limb(&mut r, q, bd * 0.6 + sd, len, rr * 0.7, 0.008, 3, 0.34, 0.2, 2));
        }
        limbs.push(br);
    }
    limbs.push(trunk);
    finish(limbs, vec![], vec![], h)
}

/// A fir as a stack of skirts, each hanging over the next.
fn grow_conifer(height: f32, spread: f32, seed: u64) -> Skeleton {
    let mut r = Rng::new(seed);
    let lean = Vec3::new(r.s() * 0.02, 1.0, r.s() * 0.02);
    let trunk = limb(&mut r, Vec3::new(0.0, -0.4, 0.0), lean, height, height * 0.021, 0.02, 6, 0.010, 0.1, 0);
    let mut cards = Vec::new();
    let mut skirts = Vec::new();
    let tiers = (height * 0.46) as u32;
    let mut az = 0.0;
    // Closer together towards the tip.
    let level = |i: f32| 1.0 - 0.80 * (1.0 - i / (tiers - 1) as f32).max(0.0).powf(1.30);
    for i in 0..tiers {
        let t = level(i as f32);
        let gap = height * if i == 0 { level(1.0) - level(0.0) } else { t - level(i as f32 - 1.0) };
        let (p, _, _) = on_limb(&trunk, t);
        // How far this skirt reaches out, and how far it hangs down over the next.
        let out = (spread * 1.18 * (1.02 - t).powf(0.92) + 0.05) * r.range(0.95, 1.05);
        let drop = (gap * 1.42).max(out * 0.55);
        let around = Puff { c: p - Vec3::Y * drop * 1.1, r: Vec3::new(out, drop * 1.3, out), tint: 1.0 };
        skirts.push(Skirt { top: p, out: out * 0.66, drop: drop * 0.86, puff: around });
        let count = (5.0 + out * 2.0).min(12.0) as u32;
        az += 0.55;
        for k in 0..count {
            let a = az + (k as f32 + r.s() * 0.18) / count as f32 * TAU;
            let l = r.range(0.92, 1.10);
            let dir = Vec3::new(a.cos() * out, -drop, a.sin() * out) * l;
            let h = dir.length();
            let dir = dir / h;
            let flat = Vec3::new(a.cos(), 0.0, a.sin());
            let normal = (flat - dir * flat.dot(dir)).normalize();
            let w = (out * TAU / count as f32 * 1.75).max((h * 0.62).min(out * 1.5));
            cards.push(Card { pos: p + Vec3::Y * 0.10, dir, normal, w, h, pick: 0.0, tint: r.range(0.84, 1.0), puff: around, leaf: None });
        }
    }
    Skeleton {
        limbs: vec![trunk],
        cards,
        puffs: vec![],
        skirts,
        height,
        crown: Vec3::new(0.0, height * 0.42, 0.0),
        crown_r: Vec3::new(spread, height * 0.55, spread),
    }
}

struct Bark {
    mat: Mat,
    /// Everything thinner than the stem, if that looks different.
    twig: Option<Mat>,
    leaf: u8,
    leaf_tint: Vec3,
    /// The dark between the leaves.
    heart: Vec3,
}

/// Turns a skeleton into geometry. `detail` 0 is the near version.
fn mesh_tree(s: &Skeleton, b: &Bark, detail: u32) -> Part {
    let mut solid = Builder::new();
    solid.with(b.mat);
    for l in &s.limbs {
        let (segs, skip) = match (detail, l.level) {
            (0, 0) => (10, false),
            (0, 1) => (6, false),
            (0, _) => (3, false),
            (_, 0) => (6, false),
            (_, 1) => (3, false),
            _ => (0, true),
        };
        if skip {
            continue;
        }
        let (mut pts, mut radii) = (l.pts.clone(), l.radii.clone());
        if l.level == 0 {
            // Root flare.
            radii[0] *= 1.95;
            radii[1] *= 1.10;
            pts.insert(1, pts[0].lerp(pts[1], 0.42));
            radii.insert(1, l.radii[0] * 1.30);
        }
        if detail > 0 && l.level > 0 {
            pts = vec![pts[0], pts[pts.len() / 2], pts[pts.len() - 1]];
            radii = vec![radii[0], radii[radii.len() / 2], radii[radii.len() - 1]];
        }
        let v0 = solid.mesh.verts.len();
        solid.with(if l.level == 0 { b.mat } else { b.twig.unwrap_or(b.mat) });
        solid.ao = if l.level == 0 { 1.0 } else { 0.72 };
        solid.tube(&pts, &radii, segs, 1.0, Vec3::X, false);
        for v in &mut solid.mesh.verts[v0..] {
            let p = Vec3::from(v.pos);
            v.normal[3] = snorm16((p.y / s.height).max(0.0).powf(1.5));
            if l.level == 0 && p.y < 1.0 {
                // Buttressed foot, darker towards the soil.
                let a = p.z.atan2(p.x);
                let k = 1.0 + 0.20 * (a * 4.0 + 1.0).sin() * smoothstep(1.0, 0.0, p.y);
                v.pos[0] *= k;
                v.pos[2] *= k;
                v.color[3] = unorm8(0.60 + 0.4 * smoothstep(-0.1, 0.7, p.y));
            }
        }
    }
    Part { solid: solid.finish(), leafy: mesh_leaves(s, b, detail) }
}

fn mesh_leaves(s: &Skeleton, b: &Bark, detail: u32) -> Mesh {
    let mut leafy = Builder::new();
    let sway = |p: Vec3| snorm16((p.y / s.height).max(0.02).powf(1.2).min(1.0));
    // Ways a point on a mass faces, and how much sky it sees.
    let light = |p: Vec3, puff: &Puff| {
        let q = (p - puff.c) / puff.r;
        let o = (p - s.crown) / s.crown_r;
        let n = (q.normalize_or(Vec3::Y) * 0.78 + o.normalize_or(Vec3::Y) * 0.30 + Vec3::Y * 0.12).normalize();
        (n, lerp(0.40, 1.0, smoothstep(-0.60, 0.50, q.y)) * lerp(0.72, 1.0, smoothstep(0.30, 0.90, o.length())))
    };
    for p in &s.puffs {
        leafy.with(Mat { color: b.heart, layer: layer::NONE, model: model::FOLIAGE, rough: 0.9, metal: 0.0, emissive: 0.0 });
        let v0 = leafy.mesh.verts.len();
        leafy.at(p.c, Quat::IDENTITY);
        leafy.blob(if detail == 0 && p.r.x > 0.9 { 2 } else { 1 }, |d| d * p.r * 0.74);
        leafy.pop();
        for v in &mut leafy.mesh.verts[v0..] {
            let q = Vec3::from(v.pos);
            let (n, ao) = light(q, p);
            v.normal = pack_normal(n, 0.0);
            v.normal[3] = sway(q);
            v.color[3] = unorm8(ao * 0.8);
        }
    }
    for k in &s.skirts {
        leafy.with(Mat { color: b.heart, layer: layer::NONE, model: model::FOLIAGE, rough: 0.9, metal: 0.0, emissive: 0.0 });
        let n = if detail == 0 { 9 } else { 5 };
        let ring = |b: &mut Builder, y: f32, x: f32, i: u32| {
            let a = i as f32 / n as f32 * TAU;
            let p = k.top + Vec3::new(a.cos() * x, y, a.sin() * x);
            let (nn, ao) = light(p, &k.puff);
            b.ao = ao * 0.8;
            let v = b.vert(p, nn, Vec2::ZERO);
            b.mesh.verts[v as usize].normal[3] = sway(p);
            v
        };
        let mut last = [0u32; 3];
        for i in 0..=n {
            let ids = [ring(&mut leafy, 0.12, 0.02, i), ring(&mut leafy, -k.drop * 0.55, k.out * 0.42, i), ring(&mut leafy, -k.drop, k.out, i)];
            if i > 0 {
                leafy.quad_idx(last[0], ids[0], ids[1], last[1]);
                leafy.quad_idx(last[1], ids[1], ids[2], last[2]);
            }
            last = ids;
        }
    }
    let keep = if detail == 0 { 1.0 } else { 0.46 };
    let grow_k = if detail == 0 || b.leaf == leaf::NEEDLE { 1.0 } else { 1.38 };
    for c in &s.cards {
        if c.pick > keep {
            continue;
        }
        if b.leaf != leaf::NEEDLE {
            leafy.with(Mat { color: b.leaf_tint * c.tint, layer: c.leaf.unwrap_or(b.leaf), model: model::FOLIAGE, rough: 0.9, metal: 0.0, emissive: 0.0 });
            let (n, ao) = light(c.pos, &c.puff);
            leafy.ao = ao;
            let ids = [(0.0f32, 1.0f32), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)].map(|(u, v)| {
                let i = leafy.vert(c.pos, n, Vec2::new(u, v));
                leafy.mesh.verts[i as usize].normal[3] = sway(c.pos);
                i
            });
            leafy.quad_idx(ids[0], ids[1], ids[2], ids[3]);
            leafy.mesh.spray(c.dir, c.w * grow_k);
            continue;
        }
        leafy.with(Mat { color: b.leaf_tint * c.tint, layer: b.leaf, model: model::FOLIAGE, rough: 0.9, metal: 0.0, emissive: 0.0 });
        let side = c.dir.cross(c.normal).normalize() * c.w * 0.5;
        let end = c.dir * c.h;
        // Boughs of fir bend.
        let rows = if detail == 0 { 2 } else { 1 };
        let mut last = [0u32; 2];
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            let mid = c.pos + end * t - Vec3::Y * if rows == 2 { (t - t * t) * c.h * 0.62 } else { 0.0 };
            let ids = [(-1.0f32, 0.0f32), (1.0, 1.0)].map(|(k, u)| {
                let p = mid + side * k;
                let (n, ao) = light(p, &c.puff);
                leafy.ao = ao;
                let i = leafy.vert(p, n, Vec2::new(u, 1.0 - t));
                leafy.mesh.verts[i as usize].normal[3] = sway(p);
                i
            });
            if i > 0 {
                leafy.quad_idx(last[0], last[1], ids[1], ids[0]);
            }
            last = ids;
        }
    }
    leafy.finish()
}

fn tree_model(name: &'static str, s: &Skeleton, b: &Bark, near: f32, far: f32) -> Model {
    Model { name, lods: vec![(mesh_tree(s, b, 0), near), (mesh_tree(s, b, 1), far)], impostor: 3200.0, shell: false }
}

fn bark(c: u32) -> Mat {
    Mat::hex(c, layer::BARK, 0.92)
}

/// What grows on the Marches, by its number.
pub mod tree {
    /// Bent by the wind all its life, towards +X.
    pub const THORN: u16 = 0;
    /// A bare stem and a crown as flat as a table.
    pub const PARASOL: u16 = 1;
    pub const OLIVE: u16 = 3;
    pub const PINE: u16 = 4;
    pub const CYPRESS: u16 = 5;
    pub const POPLAR: u16 = 7;
    pub const DEAD: u16 = 8;
    /// White, with pages for leaves: four of them, the third old and split, the last hardly more than a rod.
    pub const PAPER: u16 = 9;
    pub const KINDS: usize = 13;
}

pub fn trees() -> Vec<Model> {
    let v = Vec3::new;
    let oak = |tint: Vec3, heart: Vec3| Bark { mat: bark(0xb09078), twig: None, leaf: leaf::DRY, leaf_tint: tint, heart };
    let gold = oak(v(0.94, 0.80, 0.52), v(0.200, 0.118, 0.030));
    let olive = oak(v(0.42, 0.62, 0.66), v(0.085, 0.092, 0.034));
    let pine = Bark { mat: bark(0xa87a62), twig: None, leaf: leaf::NEEDLE, leaf_tint: v(0.80, 0.72, 0.78), heart: v(0.016, 0.058, 0.050) };
    let dark = Bark { mat: bark(0x8a7268), twig: None, leaf: leaf::BUSH, leaf_tint: v(0.42, 0.40, 0.58), heart: v(0.010, 0.030, 0.028) };
    let flat = |h: f32, rings| Species { trunk: h, radius: h * 0.030, rings, flat: 0.44, gnarl: 0.26 };
    let tall = |h: f32, rings, flat| Species { trunk: h, radius: h * 0.018, rings, flat, gnarl: 0.05 };
    let near = |name, s: &Skeleton, b: &Bark| tree_model(name, s, b, 42.0, 135.0);
    let mut all = vec![
        windswept(&gold),
        near("parasol a", &grow(&flat(11.0, &[(0.78, 0.330, 0.150, 7), (0.84, 0.190, 0.165, 5), (0.90, 0.020, 0.170, 1)]), 11), &gold),
        near("parasol b", &grow(&flat(8.6, &[(0.74, 0.390, 0.165, 7), (0.82, 0.210, 0.190, 4), (0.88, 0.040, 0.180, 1)]), 23), &olive),
        near("olive", &grow(&Species { trunk: 6.4, radius: 0.34, rings: &[(0.50, 0.330, 0.190, 6), (0.68, 0.230, 0.210, 4), (0.84, 0.050, 0.200, 1)], flat: 0.78, gnarl: 0.46 }, 37), &olive),
        near("pine", &grow_conifer(15.0, 3.1, 41), &pine),
        near("cypress a", &grow(&tall(13.0, &[(0.16, 0.012, 0.074, 2), (0.27, 0.010, 0.088, 2), (0.39, 0.008, 0.090, 2), (0.51, 0.008, 0.084, 2), (0.63, 0.006, 0.074, 2), (0.75, 0.004, 0.060, 1), (0.86, 0.0, 0.044, 1), (0.95, 0.0, 0.026, 1)], 1.75), 53), &dark),
        near("cypress b", &grow(&tall(9.5, &[(0.17, 0.014, 0.086, 2), (0.30, 0.012, 0.100, 2), (0.44, 0.010, 0.098, 2), (0.58, 0.008, 0.086, 2), (0.72, 0.004, 0.068, 1), (0.85, 0.0, 0.048, 1), (0.95, 0.0, 0.028, 1)], 1.70), 67), &dark),
        near("poplar", &grow(&tall(14.5, &[(0.22, 0.030, 0.070, 3), (0.34, 0.036, 0.078, 3), (0.46, 0.036, 0.080, 3), (0.58, 0.032, 0.076, 3), (0.70, 0.024, 0.068, 2), (0.82, 0.010, 0.058, 2), (0.92, 0.0, 0.042, 1)], 1.45), 71), &gold),
        near("dead", &bones(7.5, 97), &Bark { mat: bark(0xa09aa6), twig: None, leaf: leaf::DRY, leaf_tint: Vec3::ONE, heart: Vec3::ZERO }),
    ];
    all.extend(paper_birches());
    all
}

/// A tree on a bare hill that has leant away from the wind all its life, towards +X.
fn windswept(b: &Bark) -> Model {
    let v = Vec3::new;
    let mut r = Rng::new(9);
    let trunk = Limb {
        pts: vec![v(0.0, -0.4, 0.0), v(0.25, 0.9, 0.05), v(0.85, 2.1, 0.0), v(1.75, 3.2, 0.15), v(2.9, 4.0, 0.1)],
        radii: vec![0.40, 0.36, 0.31, 0.26, 0.16],
        level: 0,
    };
    let puffs: Vec<Puff> = [(1.3f32, 4.6f32, 0.4f32, 1.35f32), (2.7, 5.2, -0.5, 1.70), (3.0, 4.5, 1.4, 1.25), (4.3, 5.2, 0.4, 1.60), (4.4, 4.3, -1.3, 1.15), (5.8, 4.9, -0.2, 1.30), (7.0, 4.5, 0.3, 0.95), (7.9, 4.15, 0.1, 0.62)]
        .iter()
        .map(|m| Puff { c: v(m.0, m.1, m.2), r: v(m.3 * 1.12, m.3 * 0.56, m.3), tint: r.range(0.92, 1.0) })
        .collect();
    let mut limbs: Vec<Limb> = vec![];
    for (i, p) in puffs.iter().enumerate() {
        let (from, _, fr) = on_limb(&trunk, 0.52 + 0.06 * i as f32);
        bough(&mut r, from, p.c, fr * 0.55, &mut limbs);
    }
    let cards = dress(&mut r, &puffs, 0.80, 60);
    limbs.push(trunk);
    tree_model("thorn", &finish(limbs, cards, puffs, 5.5), b, 60.0, 200.0)
}

// ---------------------------------------------------------------------------- Paper birches

const INK: u32 = 0x1b1720;
const PAPER: u32 = 0xf6f0e2;

/// The shade between the pages: paper lets the light through, so it is never dark, only warmer.
const BETWEEN: Vec3 = Vec3::new(0.420, 0.262, 0.105);

/// A white stem, thin black boughs, and clouds of pages that sit on them in storeys.
fn grow_birch(h: f32, thick: f32, bend: f32, storeys: usize, seed: u64) -> (Skeleton, Limb) {
    let mut r = Rng::new(seed);
    // Up, a little out towards +X, and up again.
    let side = Vec3::X;
    let n = 8;
    let at = |t: f32| Vec3::Y * (t * h * 0.93 - 0.4) + side * bend * ((t * 3.4).sin() * 0.55 + t * t * 0.9);
    let trunk = Limb {
        pts: (0..=n).map(|i| at(i as f32 / n as f32) + if i > 1 { r.unit3() * 0.05 } else { Vec3::ZERO }).collect(),
        radii: (0..=n).map(|i| thick * lerp(1.0, 0.16, (i as f32 / n as f32).powf(1.15))).collect(),
        level: 0,
    };
    let (mut limbs, mut puffs) = (vec![], vec![]);
    let mut turn = r.f() * TAU;
    for i in 0..storeys {
        let k = i as f32 / (storeys - 1) as f32;
        let y = lerp(0.40, 0.99, k);
        let many = if k > 0.92 { 1 } else if k > 0.6 { 2 } else { 3 };
        turn += 1.3;
        for j in 0..many {
            let a = turn + (j as f32 + r.s() * 0.22) / many as f32 * TAU;
            let out = if many == 1 { 0.0 } else { h * lerp(0.205, 0.075, k) * r.range(0.72, 1.18) };
            let stem = on_limb(&trunk, (y / 0.93).min(1.0)).0;
            let c = Vec3::new(stem.x + a.cos() * out, y * h + r.s() * h * 0.022, stem.z + a.sin() * out);
            let q = h * lerp(0.098, 0.070, k) * r.range(0.82, 1.16);
            puffs.push(Puff { c, r: Vec3::new(q * 1.10, q * 0.62, q), tint: lerp(0.80, 1.0, k) * r.range(0.94, 1.0) });
            if out > 0.0 {
                let (from, _, fr) = on_limb(&trunk, ((y - out / h * 0.75) / 0.93).clamp(0.24, 0.96));
                bough(&mut r, from, c - Vec3::Y * q * 0.2, (fr * 0.42).max(0.022), &mut limbs);
            }
        }
    }
    let mut cards = dress(&mut r, &puffs, 1.02, 34);
    // Threads of pages under the lowest storeys.
    for (i, p) in puffs.iter().enumerate().take(7) {
        if r.chance(0.62) {
            let a = r.f() * TAU;
            let at = p.c + Vec3::new(a.cos() * p.r.x * 0.62, -p.r.y * 0.35, a.sin() * p.r.z * 0.62);
            let w = r.range(1.9, 3.0);
            // The spray hangs from a point a little below its upper edge.
            cards.push(Card { pos: at - Vec3::Y * w * 0.45, dir: Vec3::NEG_Y, normal: Vec3::new(a.cos(), 0.0, a.sin()), w, h: w, pick: if i % 2 == 0 { 0.0 } else { 0.9 }, tint: 1.0, puff: *p, leaf: Some(leaf::THREAD) });
        }
    }
    let mut stem = Limb { pts: trunk.pts.clone(), radii: trunk.radii.clone(), level: 0 };
    // `mesh_tree` lets it swell a little towards the root.
    stem.radii[1] *= 1.10;
    let mut s = finish(limbs, cards, puffs, h);
    s.limbs.push(trunk);
    (s, stem)
}

/// Draws on the bark of a stem: `at` turns an angle, a place along the stem and a height above the bark
/// into a point, so that whatever is drawn follows the round of it.
struct Skin<'a> {
    stem: &'a Limb,
}

impl Skin<'_> {
    /// Angle 0 looks towards +Z, a quarter turn towards +X on a stem that stands and down on one that lies
    /// along X. `up` is metres above the place `t`.
    fn at(&self, t: f32, up: f32, angle: f32, lift: f32) -> (Vec3, Vec3) {
        let (c, d, r) = on_limb(self.stem, t);
        let x = d.cross(Vec3::Z).normalize_or(Vec3::X);
        let z = x.cross(d);
        let out = (z * angle.cos() + x * angle.sin()).normalize();
        (c + d * up + out * (r * 1.006 + lift), out)
    }
    /// A patch between two curves over `x` from -1 to 1, `wide` metres to each side.
    fn patch(&self, b: &mut Builder, t: f32, angle: f32, wide: f32, lift: f32, n: usize, low: impl Fn(f32) -> f32, high: impl Fn(f32) -> f32) {
        let r = on_limb(self.stem, t).2;
        let mut last = [0u32; 2];
        for i in 0..=n {
            let x = i as f32 / n as f32 * 2.0 - 1.0;
            let ids = [low(x), high(x)].map(|y| {
                let (p, out) = self.at(t, y, angle + x * wide / r, lift);
                b.vert(p, out, Vec2::ZERO)
            });
            if i > 0 {
                b.quad_idx(last[0], ids[0], ids[1], last[1]);
            }
            last = ids;
        }
    }
    /// The scar of a bough, which happens to look at you. `s` is half its width.
    fn eye(&self, b: &mut Builder, t: f32, angle: f32, s: f32, fine: bool) {
        let ink = Mat::hex(INK, layer::NONE, 0.9);
        let lid = |k: f32| move |x: f32| k * s * (1.0 - x * x).max(0.0).powf(0.72);
        b.with(ink);
        self.patch(b, t, angle, s, 0.002, if fine { 10 } else { 4 }, lid(-0.46), lid(0.60));
        if !fine {
            return;
        }
        b.with(Mat::hex(0xe9dfca, layer::NONE, 0.9));
        self.patch(b, t, angle, s * 0.72, 0.005, 8, lid(-0.27), lid(0.36));
        let round = |k: f32| move |x: f32| k * s * 0.36 * (1.0 - x * x).max(0.0).sqrt() + s * 0.05;
        b.with(ink);
        self.patch(b, t, angle, s * 0.36, 0.008, 8, round(-1.0), round(1.0));
        b.with(Mat::hex(PAPER, layer::NONE, 0.9));
        self.patch(b, t, angle + s * 0.13 / on_limb(self.stem, t).2, s * 0.09, 0.011, 2, |_| s * 0.14, |_| s * 0.27);
        // Folds of bark over it, like a brow, and one below.
        b.with(ink);
        for (y, k, w) in [(0.80f32, 0.34f32, 0.085f32), (1.12, 0.30, 0.055), (-0.62, -0.20, 0.045)] {
            let fold = move |x: f32, half: f32| s * (y + k * (1.0 - x * x) + half * w * (1.0 - x * x).max(0.0).sqrt());
            self.patch(b, t, angle, s * 1.12, 0.002, 8, |x| fold(x, -1.0), |x| fold(x, 1.0));
        }
    }
    /// Everything that is on a birch: eyes, short black strokes across, strips that come off.
    fn marks(&self, b: &mut Builder, h: f32, eyes: usize, fine: bool, seed: u64) {
        let mut r = Rng::new(seed);
        for i in 0..eyes {
            // The first one is at the height of one's own, and looks straight ahead.
            let (y, a) = if i == 0 { (1.95, 0.0) } else { (r.range(1.4, h * 0.62), i as f32 * 2.39996 + r.s() * 0.5) };
            let t = (y + 0.4) / (h * 0.93);
            let q = on_limb(self.stem, t).2;
            self.eye(b, t, a, q * if i == 0 { 0.86 } else { r.range(0.55, 0.85) }, fine);
        }
        for _ in 0..if fine { 34 } else { 9 } {
            let y = r.range(1.3, h * 0.80);
            let t = (y + 0.4) / (h * 0.93);
            let q = on_limb(self.stem, t).2;
            let (wide, tall) = (q * r.range(0.25, 0.95) * if fine { 1.0 } else { 1.3 }, r.range(0.008, 0.022));
            b.with(Mat::hex(if r.chance(0.7) { 0x2b2530 } else { 0xb59a78 }, layer::NONE, 0.9));
            self.patch(b, t, r.f() * TAU, wide, 0.002, 3, |x| -tall * (1.0 - x * x), |x| tall * (1.0 - x * x));
        }
        if !fine {
            return;
        }
        // Bark comes off a birch in curls, like the corner of a page.
        for _ in 0..5 {
            let y = r.range(1.35, h * 0.50);
            let t = (y + 0.4) / (h * 0.93);
            let (a, tall, long) = (r.f() * TAU, r.range(0.030, 0.065), r.range(0.7, 1.2));
            let mut last: Option<[Vec3; 2]> = None;
            for i in 0..=6 {
                let k = i as f32 / 6.0;
                // Round the stem for a bit, then off it and back over itself.
                let turn = (k * 1.25).min(0.55 + 0.25 * (k * 6.0).sin());
                let q = [-tall, tall * (1.0 - 0.5 * k)].map(|up| self.at(t, up, a + turn * long, 0.004 + 0.10 * k * k).0);
                if let Some(o) = last {
                    b.with(Mat::hex(PAPER, layer::NONE, 0.9));
                    b.quad(o[0], q[0], q[1], o[1]);
                    b.with(Mat::hex(0xcfa878, layer::NONE, 0.9));
                    b.quad(q[0], o[0], o[1], q[1]);
                }
                last = Some(q);
            }
        }
    }
}

/// Four of them. Their first eye is on the side of +Z: whoever plants them may turn it to the road.
fn paper_birches() -> Vec<Model> {
    let b = Bark { mat: Mat::hex(PAPER, layer::PLASTER, 0.9), twig: Some(Mat::hex(0x352c36, layer::NONE, 0.9)), leaf: leaf::PAGES, leaf_tint: Vec3::ONE, heart: BETWEEN };
    let mut out = vec![];
    for (name, h, thick, bend, storeys, eyes, seed) in [
        ("paper birch a", 14.5f32, 0.235f32, 0.75f32, 7usize, 7usize, 171u64),
        ("paper birch b", 17.0, 0.285, -0.95, 8, 8, 183),
        ("paper birch c", 12.0, 0.360, 1.90, 6, 9, 197),
        ("paper birch d", 9.0, 0.120, 0.45, 5, 3, 211),
    ] {
        let (s, stem) = grow_birch(h, thick, bend, storeys, seed);
        let skin = Skin { stem: &stem };
        let lod = |detail: u32| {
            let mut part = mesh_tree(&s, &b, detail);
            let mut m = Builder::new();
            skin.marks(&mut m, h, eyes, detail == 0, seed);
            for v in &mut m.mesh.verts {
                // They sway with the bark they are on.
                v.normal[3] = snorm16((v.pos[1] / s.height).max(0.0).powf(1.5));
            }
            part.solid.append(&m.finish(), Mat4::IDENTITY);
            part
        };
        out.push(Model { name, lods: vec![(lod(0), 40.0), (lod(1), 130.0)], impostor: 3200.0, shell: false });
    }
    out
}

/// How the fallen giant of Paperwood lies: along X with its roots at -X, over a road that passes along Z.
pub const GIANT: [(Vec3, f32); 6] = [
    (Vec3::new(-12.6, 3.15, 0.0), 1.62),
    (Vec3::new(-7.0, 4.15, 0.25), 1.40),
    (Vec3::new(0.0, 5.55, 0.0), 1.27),
    (Vec3::new(7.5, 6.75, -0.45), 1.12),
    (Vec3::new(15.5, 8.05, -0.20), 0.92),
    (Vec3::new(23.5, 9.35, 0.35), 0.62),
];

/// The oldest of them. It came down across the road, never reached the ground, and has not noticed yet.
pub fn fallen_birch() -> Model {
    let v = Vec3::new;
    let build = |detail: u32| {
        let fine = detail == 0;
        let mut r = Rng::new(404);
        let ends: Vec<Vec3> = GIANT.iter().map(|g| g.0).collect();
        let n = if fine { 20 } else { 8 };
        let thick = |t: f32| { let f = t * 5.0; let i = (f as usize).min(4); lerp(GIANT[i].1, GIANT[i + 1].1, f - i as f32) };
        let stem = Limb { pts: (0..=n).map(|i| curve(&ends, i as f32 / n as f32)).collect(), radii: (0..=n).map(|i| thick(i as f32 / n as f32)).collect(), level: 0 };
        let mut b = Builder::new();
        b.with(Mat::hex(PAPER, layer::PLASTER, 0.9));
        b.tube(&stem.pts, &stem.radii, if fine { 22 } else { 9 }, 1.0, Vec3::Y, true);
        let skin = Skin { stem: &stem };
        // It lies on its side, and so do its eyes. The big one is over the road, looking at whoever comes.
        for (x, a, s) in [(0.0f32, 0.12f32, 0.86f32), (0.2, PI - 0.10, 0.80), (-6.2, 0.5, 0.55), (-9.4, -0.3, 0.40), (6.8, 0.2, 0.50), (12.0, 0.7, 0.36), (4.4, PI + 0.3, 0.42), (-5.0, PI + 0.2, 0.46), (10.0, PI - 0.4, 0.40)] {
            skin.eye(&mut b, (x + 12.6) / 36.1, a, s, fine);
        }
        for _ in 0..if fine { 90 } else { 26 } {
            let t = r.range(0.04, 0.94);
            let q = thick(t);
            let (wide, tall) = (q * r.range(0.20, 0.75), r.range(0.022, 0.070));
            b.with(Mat::hex(if r.chance(0.65) { 0x2b2530 } else { 0xb59a78 }, layer::NONE, 0.9));
            skin.patch(&mut b, t, r.f() * TAU, wide, 0.004, 4, |x| -tall * (1.0 - x * x), |x| tall * (1.0 - x * x));
        }
        // What it stood on: earth, and roots that hold nothing any more.
        let (c, d) = (GIANT[0].0, (GIANT[0].0 - GIANT[1].0).normalize());
        let (x, y) = (d.cross(Vec3::Y).normalize(), Vec3::Y);
        b.with(Mat::hex(0x5a4136, layer::BARK, 0.95));
        b.blob(if fine { 3 } else { 1 }, |q| {
            let k = 1.0 + 0.22 * noise3(q * 2.3, 9);
            c + d * (0.55 + q.z * 0.95) + (x * q.x + y * q.y) * 3.1 * k
        });
        for i in 0..if fine { 19 } else { 9 } {
            let a = i as f32 * 2.39996;
            let out = x * a.cos() + y * a.sin();
            let long = r.range(3.2, 5.2);
            let bend = d * r.range(0.3, 1.5) + r.unit3() * 0.5;
            let pts = [c + d * 0.5 + out * 0.9, c + d * 0.9 + out * long * 0.45 + bend * 0.3, c + d * 0.7 + out * long * 0.78 + bend * 0.8, c + d * 0.2 + out * long + bend * 1.3];
            b.with(Mat::hex(if i % 3 == 0 { 0xcbb9a0 } else { 0x3a2e34 }, layer::NONE, 0.95));
            b.tube(&pts, &[0.34, 0.22, 0.12, 0.02], if fine { 7 } else { 4 }, 1.0, d, false);
        }
        // Boughs, broken off or still alive.
        for (t, a, l, w) in [(0.30f32, -1.9f32, 2.2f32, 0.30f32), (0.46, -1.1, 3.4, 0.30), (0.55, -2.3, 3.0, 0.26), (0.66, -1.5, 4.2, 0.26), (0.76, -2.6, 3.6, 0.22), (0.84, -0.9, 3.8, 0.20), (0.92, -1.8, 4.4, 0.18)] {
            let (p, out) = skin.at(t, 0.0, a, -0.1);
            let go = (out + v(0.5, 0.45, 0.0)).normalize();
            b.with(Mat::hex(0x352c36, layer::NONE, 0.9));
            b.tube(&[p, p + go * l * 0.5 + r.unit3() * 0.2, p + go * l + Vec3::Y * l * 0.2], &[w, w * 0.62, w * 0.12], 6, 1.0, Vec3::X, false);
        }
        // Shelves of old envelopes grow on its flanks.
        for i in 0..if fine { 13 } else { 5 } {
            let (t, a) = (0.10 + 0.058 * i as f32, if i % 2 == 0 { 0.10 } else { PI + 0.05 } + r.s() * 0.45);
            if (t - 0.349).abs() < 0.045 {
                continue;
            }
            for k in 0..3 {
                let (p, out) = skin.at(t, 0.10 * k as f32, a - 0.10 * k as f32 * a.cos().signum(), 0.0);
                let w = r.range(0.26, 0.46) * (1.0 - 0.18 * k as f32);
                b.with(Mat::hex([0xd8b98a, 0xe9d8b4, 0xc79a62][k % 3], layer::NONE, 0.9));
                b.blob(1, |q| p + out.with_y(0.0).normalize_or(Vec3::Z) * q.z * w + Vec3::X * q.x * w * 1.25 + Vec3::Y * q.y * 0.055);
            }
        }
        let solid = b.finish();

        // Crown: what is left of it beyond the trees that caught it, and threads hanging from its belly.
        let spots = [(15.0f32, 9.6f32, 0.6f32, 1.7f32), (18.2, 10.9, -1.5, 2.1), (20.0, 10.4, 1.9, 1.9), (23.4, 11.6, 0.2, 2.4), (25.2, 9.6, -1.7, 1.8), (26.6, 10.4, 1.4, 1.9), (9.0, 9.7, -0.8, 1.35), (4.8, 8.6, 1.0, 1.05), (-4.6, 7.0, -0.6, 0.85)];
        let puffs: Vec<Puff> = spots.iter().map(|q| Puff { c: v(q.0, q.1, q.2), r: v(q.3 * 1.15, q.3 * 0.62, q.3), tint: r.range(0.88, 1.0) }).collect();
        let mut cards = dress(&mut r, &puffs, 0.96, 40);
        for i in 0..26 {
            let x = -11.0 + i as f32 * 1.32 + r.s() * 0.5;
            if x.abs() < 2.7 {
                continue;
            }
            let t = (x + 12.6) / 36.1;
            let (p, _) = skin.at(t, 0.0, PI * 0.5 + r.s() * 0.9, -0.05);
            let w = r.range(2.0, 3.6).min(p.y / 0.95);
            cards.push(Card { pos: p - Vec3::Y * w * 0.45, dir: Vec3::NEG_Y, normal: Vec3::Z, w, h: w, pick: if i % 2 == 0 { 0.0 } else { 0.9 }, tint: r.range(0.9, 1.0), puff: Puff { c: p, r: Vec3::splat(2.0), tint: 1.0 }, leaf: Some(leaf::THREAD) });
        }
        let look = Bark { mat: Mat::hex(PAPER, layer::PLASTER, 0.9), twig: None, leaf: leaf::PAGES, leaf_tint: Vec3::ONE, heart: BETWEEN };
        let mut leafy = mesh_leaves(&finish(vec![], cards, puffs, 11.0), &look, detail);
        // Strips of bark as wide as a door hang off it.
        if fine {
            let mut b = Builder::new();
            for i in 0..15 {
                let (t, s) = (0.07 + 0.056 * i as f32, if i % 2 == 0 { 1.0f32 } else { -1.0 });
                if (t - 0.349).abs() < 0.06 {
                    continue;
                }
                let (half, long) = (r.range(0.10, 0.34), r.range(1.0, 2.8));
                let mut last: Option<[Vec3; 2]> = None;
                for j in 0..=6 {
                    let k = j as f32 / 6.0;
                    // Along the round of the stem at first, then straight down, then up again at the end.
                    let a = lerp(-PI * 0.42, 0.25, (k * 1.8).min(1.0));
                    let (p, out) = skin.at(t, 0.0, if s > 0.0 { a } else { PI - a }, 0.05 + 0.10 * k);
                    let p = p - Vec3::Y * long * (k - 0.45).max(0.0) * 1.4 + out.with_y(0.0) * 0.5 * (k - 0.7).max(0.0);
                    let q = [p - Vec3::X * half * (1.0 - 0.3 * k), p + Vec3::X * half * (1.0 - 0.2 * k)];
                    if let Some(o) = last {
                        b.with(Mat::hex(if j < 4 { PAPER } else { 0xe2c79c }, layer::NONE, 0.9).model(model::FOLIAGE));
                        b.quad(o[0], o[1], q[1], q[0]);
                    }
                    last = Some(q);
                }
            }
            leafy.append(&b.finish(), Mat4::IDENTITY);
        }
        // It has stopped swaying long ago.
        for v in &mut leafy.verts {
            v.normal[3] = (v.normal[3] as f32 * 0.35) as i16;
        }
        Part { solid, leafy }
    };
    Model { name: "fallen birch", lods: vec![(build(0), 95.0), (build(1), 420.0)], impostor: 0.0, shell: false }
}

/// Mushrooms with caps of red sealing wax, each with a stamp in it that nobody can read.
pub fn sealcap_model() -> Model {
    let build = |segs: u32| {
        let mut b = Builder::new();
        let mut r = Rng::new(8);
        for i in 0..7 {
            let (a, d) = (i as f32 * 2.39996, 0.04 + 0.062 * i as f32);
            let (h, c) = (r.range(0.10, 0.26) * (1.0 - 0.06 * i as f32), r.range(0.060, 0.120));
            b.push(Mat4::from_rotation_translation(Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.30, 0.0, r.s() * 0.30), Vec3::new(a.cos() * d, -0.02, a.sin() * d)));
            b.with(Mat::hex(0xf1e6cf, layer::NONE, 0.7));
            b.lathe(&[(0.022, 0.0), (0.014, h * 0.5), (0.018, h)], segs, false);
            // Wax, with a dent where the seal went in and a rim that has run.
            b.with(Mat { emissive: 0.10, ..Mat::hex(0xd8331f, layer::NONE, 0.30) }.model(model::SKIN));
            b.lathe(&[(0.012, h - 0.012), (c * 0.96, h - 0.020), (c * 1.04, h - 0.004), (c * 0.98, h + c * 0.26), (c * 0.74, h + c * 0.34), (c * 0.66, h + c * 0.22), (0.0, h + c * 0.24)], segs, false);
            b.pop();
        }
        b.finish()
    };
    Model { name: "sealcap", lods: vec![(Part::solid(build(12)), 18.0), (Part::solid(build(6)), 80.0)], impostor: 0.0, shell: false }
}

/// Low plants made of leaf cards alone.
fn tuft(name: &'static str, layer: u8, count: u32, size: f32, lean: (f32, f32), far: f32, seed: u64) -> Model {
    let build = |keep: u32, k: f32| {
        let mut r = Rng::new(seed);
        let mut b = Builder::new();
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU + r.s() * 0.5;
            let l = r.range(lean.0, lean.1);
            let s = size * r.range(0.75, 1.2) * k;
            let tint = r.range(0.84, 1.0);
            if i % keep != 0 {
                continue;
            }
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-out.z, 0.0, out.x) * s * 0.5;
            b.with(Mat { color: Vec3::splat(tint), layer, model: model::FOLIAGE, rough: 0.9, metal: 0.0, emissive: 0.0 });
            let base = out * r.f() * size * 0.12;
            let mut last = (0, 0);
            for j in 0..=2 {
                let t = j as f32 / 2.0;
                let ang = l * (0.45 + 0.75 * t);
                let p = base + (out * ang.sin() + Vec3::Y * ang.cos()) * s * t - Vec3::Y * 0.03;
                let n = (out * 0.35 + Vec3::Y).normalize();
                b.ao = lerp(0.50, 1.0, t);
                let v0 = b.vert(p - side, n, Vec2::new(0.0, 1.0 - t));
                let v1 = b.vert(p + side, n, Vec2::new(1.0, 1.0 - t));
                for v in [v0, v1] {
                    b.mesh.verts[v as usize].normal[3] = snorm16(t * 0.42);
                }
                if j > 0 {
                    b.quad_idx(last.0, last.1, v1, v0);
                }
                last = (v0, v1);
            }
        }
        Part { solid: Mesh::default(), leafy: b.finish() }
    };
    Model { name, lods: vec![(build(1, 1.0), far * 0.4), (build(2, 1.3), far)], impostor: 0.0, shell: false }
}

/// A round bush: masses of leaves sitting on the ground, given as x, height, z and radius.
/// Also hedges, flower boxes and whatever else has to look clipped or overgrown.
pub fn shrub(name: &'static str, leaf: u8, heart: Vec3, masses: &[(f32, f32, f32, f32)], far: f32, seed: u64) -> Model {
    let mut r = Rng::new(seed);
    let puffs: Vec<Puff> = masses.iter().map(|m| Puff { c: Vec3::new(m.0, m.1, m.2), r: Vec3::new(m.3, m.3 * 0.82, m.3), tint: r.range(0.90, 1.0) }).collect();
    let s = finish(vec![], dress(&mut r, &puffs, 0.92, 40), puffs, 0.0);
    let b = Bark { mat: bark(0xffffff), twig: None, leaf, leaf_tint: Vec3::ONE, heart };
    let part = |d| {
        let mut m = mesh_leaves(&s, &b, d);
        for v in &mut m.verts {
            // Rooted all along its foot.
            v.normal[3] = snorm16(0.30 * saturate(v.pos[1]));
        }
        Part { solid: Mesh::default(), leafy: m }
    };
    Model { name, lods: vec![(part(0), far * 0.4), (part(1), far)], impostor: 0.0, shell: false }
}

/// Fern, two bushes, and quills.
pub fn undergrowth() -> Vec<Model> {
    let v = Vec3::new;
    vec![
        tuft("fern", leaf::FERN, 9, 0.95, (0.75, 1.25), 80.0, 3),
        shrub("bush a", leaf::BUSH, v(0.030, 0.110, 0.055), &[(0.0, 0.46, 0.0, 0.62), (0.56, 0.30, 0.16, 0.44), (-0.44, 0.26, 0.36, 0.42), (-0.20, 0.28, -0.52, 0.40)], 130.0, 4),
        shrub("bush b", leaf::BIRCH, v(0.070, 0.170, 0.045), &[(0.0, 0.40, 0.0, 0.52), (-0.48, 0.24, 0.12, 0.38), (0.32, 0.22, -0.40, 0.36)], 120.0, 6),
        tuft("quills", leaf::QUILL, 6, 1.35, (0.05, 0.40), 110.0, 8),
    ]
}

// ---------------------------------------------------------------------------
// Rocks and forest litter
// ---------------------------------------------------------------------------

/// One block: seed, height, size, place and turn.
type Block = (u64, f32, f32, [f32; 3], f32);

/// The planes a block of radius 1 is cut by: upright sides, a sloping top, broken corners.
fn block_planes(seed: u64, h: f32) -> Vec<(Vec3, f32)> {
    let mut r = Rng::new(seed);
    let n = 6 + r.below(2);
    let turn = r.f() * TAU;
    let mut v = vec![(Vec3::NEG_Y, 0.45)];
    for i in 0..n {
        let a = turn + (i as f32 + r.s() * 0.30) / n as f32 * TAU;
        v.push((Vec3::new(a.cos(), r.range(-0.02, 0.38), a.sin()).normalize(), r.range(0.76, 0.98)));
    }
    v.push((Vec3::new(r.s() * 0.24, 1.0, r.s() * 0.24).normalize(), h));
    for i in 0..4 {
        let a = turn + (i as f32 + 0.5 + r.s() * 0.4) / 4.0 * TAU;
        let m = Vec3::new(a.cos(), r.range(0.65, 1.25), a.sin()).normalize();
        v.push((m, m.dot(Vec3::new(a.cos() * 0.88, h, a.sin() * 0.88)) * r.range(0.74, 0.95)));
    }
    v
}

/// A heap of blocks as it is painted: clean faces in a few tones of `color`, light along the
/// worn edges, moss on whatever faces the sky.
pub fn boulder(blocks: &[Block], color: u32, moss: bool, worn: f32) -> Mesh {
    let mut b = Builder::new();
    let base = Mat::hex(color, layer::ROCK, 0.92).model(model::ROUGH);
    let mut tones = Rng::new(blocks[0].0 + 7);
    let tone: Vec<f32> = (0..32).map(|_| tones.range(0.86, 1.10)).collect();
    for &(seed, h, size, at, turn) in blocks {
        let cuts: Vec<(Vec3, f32)> = block_planes(seed, h).into_iter().map(|(n, d)| (n, d * size)).collect();
        b.at(Vec3::from(at), Quat::from_rotation_y(turn));
        let from = b.mesh.verts.len();
        b.hewn_worn(&cuts, worn * size, &|i, n, edge| if edge { base.tint(if n.y > 0.1 { 1.26 } else { 1.05 }) } else { base.tint(tone[i % 32]) });
        if moss {
            let open: Vec<(Vec3, f32)> = cuts.iter().copied().filter(|c| c.0.y > 0.80).collect();
            b.moss(from, &open);
        }
        b.pop();
    }
    let mut m = b.finish();
    let (lo, hi) = m.bounds();
    for v in &mut m.verts {
        let k = saturate((v.pos[1] - lo.y) / (hi.y - lo.y));
        v.color[3] = unorm8(lerp(0.55, 1.0, smoothstep(0.1, 0.6, k)));
    }
    m
}

/// Three boulders and a fang of rock.
const ROCKS: [(&str, &[Block]); 4] = [
    ("rock a", &[(101, 0.66, 1.0, [0.0, 0.0, 0.0], 0.0), (111, 0.70, 0.50, [0.74, -0.06, 0.46], 0.8)]),
    ("rock b", &[(102, 1.18, 0.84, [0.0, 0.0, 0.0], 0.0), (112, 0.95, 0.60, [-0.62, -0.05, 0.28], 1.1), (122, 0.80, 0.34, [0.52, -0.05, 0.64], 0.4)]),
    ("rock c", &[(103, 0.42, 1.06, [0.0, 0.0, 0.0], 0.0), (113, 0.62, 0.62, [0.18, 0.12, -0.14], 0.9)]),
    ("fang", &[(104, 3.30, 0.92, [0.0, 0.0, 0.0], 0.0), (114, 2.60, 0.66, [0.66, -0.1, 0.20], 0.7), (124, 1.30, 0.62, [-0.60, -0.05, 0.44], 1.9)]),
];
pub const ROCK_KINDS: usize = ROCKS.len();

/// What stops you at each of the boulders: circles which together follow the outline, as centre,
/// radius and height at size 1.
pub fn rock_outlines() -> [Vec<(Vec2, f32, f32)>; ROCK_KINDS] {
    ROCKS.map(|(_, blocks)| {
        let skin = boulder(blocks, 0xffffff, false, 0.0).scattered(7);
        let n = 13;
        let sides = (0..n).map(|i| {
            let d = Vec2::from_angle(i as f32 / n as f32 * TAU);
            let near = |v: &&Vec3| v.y > 0.0 && v.xz().dot(d) > 0.95 * v.xz().length();
            let reach = skin.iter().filter(near).map(|v| v.xz().dot(d)).fold(0.3, f32::max);
            let r = 0.40 * reach;
            let top = skin.iter().filter(near).filter(|v| v.xz().dot(d) > reach - 1.4 * r).map(|v| v.y).fold(0.1, f32::max);
            (d * (reach - r), r, top)
        });
        let mut out: Vec<_> = sides.collect();
        let core = out.iter().map(|o| o.1 / 0.40).fold(9.0, f32::min);
        out.push((Vec2::ZERO, core * 0.8, skin.iter().map(|v| v.y).fold(0.0, f32::max)));
        out
    })
}

pub fn rocks() -> Vec<Model> {
    let m = |(name, blocks)| Model {
        name,
        lods: vec![(Part::solid(boulder(blocks, 0xffffff, true, 0.035)), 60.0), (Part::solid(boulder(blocks, 0xffffff, true, 0.0)), 520.0)],
        impostor: 0.0,
        shell: false,
    };
    ROCKS.map(m).into()
}

pub fn log_model() -> Model {
    let build = |segs: u32| {
        let mut b = Builder::new();
        b.with(Mat::new(Vec3::new(0.19, 0.14, 0.10), layer::BARK, 0.92));
        let pts: Vec<Vec3> = (0..6).map(|i| Vec3::new(i as f32 * 0.85 - 2.1, 0.30 + 0.05 * (i as f32 * 1.7).sin(), 0.10 * (i as f32).sin())).collect();
        b.tube(&pts, &[0.36, 0.33, 0.33, 0.30, 0.29, 0.26], segs, 1.0, Vec3::Y, false);
        b.with(Mat::new(Vec3::new(0.40, 0.27, 0.15), layer::BEAM, 0.85));
        for (x, r, s) in [(-2.1f32, 0.35f32, -1.0f32), (2.15, 0.255, 1.0)] {
            b.at(Vec3::new(x, if s < 0.0 { 0.30 } else { 0.33 }, 0.0), Quat::from_rotation_z(-s * PI * 0.5));
            b.disc(0.0, r, segs, true);
            b.pop();
        }
        let mut m = b.finish();
        for v in &mut m.verts {
            let n = unpack_normal(v.normal);
            v.color[3] = unorm8(lerp(0.4, 1.0, smoothstep(0.0, 0.4, v.pos[1])));
            if n.y > 0.55 {
                let k = 0.5 * smoothstep(0.55, 0.9, n.y);
                v.color[1] = lerp(v.color[1] as f32, 150.0, k) as u8;
            }
        }
        m
    };
    Model { name: "log", lods: vec![(Part::solid(build(12)), 45.0), (Part::solid(build(5)), 150.0)], impostor: 0.0, shell: false }
}

pub fn stump_model() -> Model {
    let mut b = Builder::new();
    b.with(Mat::new(Vec3::new(0.19, 0.14, 0.10), layer::BARK, 0.92));
    b.lathe(&[(0.62, -0.25), (0.46, 0.05), (0.38, 0.25), (0.36, 0.50)], 14, false);
    b.with(Mat::new(Vec3::new(0.42, 0.29, 0.16), layer::BEAM, 0.85));
    b.disc(0.50, 0.36, 14, true);
    Model::simple("stump", b.finish(), 120.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_cover_part_of_their_card() {
        let a = LeafAtlas::paint(128);
        for (l, mips) in a.albedo.iter().enumerate() {
            for (m, d) in mips.iter().enumerate().take(5) {
                let c = d.chunks(4).filter(|t| t[3] > 107).count() as f32 / (d.len() / 4) as f32;
                assert!((0.12..0.95).contains(&c), "layer {l} mip {m} covers {c}");
            }
        }
    }

    #[test]
    fn trees_are_a_sensible_size() {
        for t in trees() {
            let (lo, hi) = t.lods[0].0.bounds();
            assert!(hi.y > 6.0 && hi.y < 24.0, "{} is {} m tall", t.name, hi.y);
            assert!((hi.x - lo.x) < 18.0);
            let near = t.lods[0].0.solid.tris() + t.lods[0].0.leafy.tris();
            let far = t.lods[1].0.solid.tris() + t.lods[1].0.leafy.tris();
            assert!(near < 14_000, "{}: {near} triangles near", t.name);
            assert!(far < 2_400, "{}: {far} triangles far", t.name);
        }
    }

    #[test]
    fn boulders_are_solid_where_they_look_solid() {
        for ((_, blocks), outline) in ROCKS.iter().zip(rock_outlines()) {
            for v in boulder(blocks, 0xffffff, true, 0.035).scattered(5).iter().filter(|v| v.y > 0.05) {
                let p = v.xz();
                let gap = outline.iter().map(|(c, r, _)| p.distance(*c) - r).fold(9.0, f32::min);
                assert!(gap < 0.11, "{p} sticks out by {gap}");
            }
        }
    }
}
