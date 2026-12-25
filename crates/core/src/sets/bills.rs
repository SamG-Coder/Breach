//! Whatever is painted, printed or stuck on something in the city: shop signs, the cards over the
//! windows of the tram, a sticker somebody tried to scratch off, and the poster for BREACH, which is
//! the only black thing one sees by day.
//!
//! Everything lies on the local XY plane, to be read from +Z, one sheet of paint over the other.

use super::block::{glow, paint, v};
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

pub(super) const INK: u32 = 0x14151f;
pub(super) const PAPER: u32 = 0xf4ede0;
pub(super) const STAMP: u32 = 0xff4b2e;
pub(super) const AMBER: u32 = 0xffb648;
const CYAN: u32 = 0x7fe6ff;
const VIOLET: u32 = 0xa88cff;

// ---------------------------------------------------------------- Shapes

/// A convex patch of paint, `z` before the plane.
pub(super) fn patch(b: &mut Builder, pts: &[Vec2], z: f32) {
    let c: Vec<u32> = pts.iter().map(|q| b.vert(q.extend(z), Vec3::Z, *q)).collect();
    for k in 1..c.len() - 1 {
        b.tri(c[0], c[k], c[k + 1]);
    }
}

/// A field from corner to corner.
pub(super) fn field(b: &mut Builder, x: (f32, f32), y: (f32, f32), z: f32) {
    patch(b, &[Vec2::new(x.0, y.0), Vec2::new(x.1, y.0), Vec2::new(x.1, y.1), Vec2::new(x.0, y.1)], z);
}

/// An oval with its middle at `c`.
pub(super) fn oval(b: &mut Builder, c: Vec2, r: Vec2, z: f32) {
    let n = 20;
    let pts: Vec<Vec2> = (0..n).map(|i| i as f32 / n as f32 * TAU).map(|a| c + r * Vec2::new(a.cos(), a.sin())).collect();
    patch(b, &pts, z);
}

/// Half an oval, the flat side below if `r.y` is positive and above if it is not.
fn dome(b: &mut Builder, c: Vec2, r: Vec2, z: f32) {
    let n = 12;
    let mut pts: Vec<Vec2> = (0..=n).map(|i| i as f32 / n as f32 * PI).map(|a| c + r * Vec2::new(a.cos(), a.sin())).collect();
    if r.y < 0.0 {
        pts.reverse();
    }
    patch(b, &pts, z);
}

/// A stroke of even width along `pts`, its corners mitred like a picture frame, the sharp ones cut off.
/// The ends reach `half` beyond the last points; a path that ends where it began is closed.
pub(super) fn stroke(b: &mut Builder, pts: &[Vec2], half: f32, z: f32) {
    let n = pts.len();
    let ring = pts[0].distance(pts[n - 1]) < 1e-4;
    let way = |i: usize| (pts[i + 1] - pts[i]).normalize_or(Vec2::X);
    let edge = |i: usize| {
        let before = if i > 0 { Some(way(i - 1)) } else { ring.then(|| way(n - 2)) };
        let after = if i + 1 < n { Some(way(i)) } else { ring.then(|| way(0)) };
        match (before, after) {
            (Some(p), Some(q)) => {
                let m = (p.perp() + q.perp()).normalize_or(p.perp());
                (pts[i], m * half / m.dot(q.perp()).max(0.70))
            }
            (None, Some(q)) => (pts[i] - q * half, q.perp() * half),
            (Some(p), None) => (pts[i] + p * half, p.perp() * half),
            _ => (pts[i], Vec2::ZERO),
        }
    };
    for i in 0..n - 1 {
        let ((p, a), (q, c)) = (edge(i), edge(i + 1));
        patch(b, &[p - a, q - c, q + c, p + a], z);
    }
}

// ---------------------------------------------------------------- Letters

/// A letter the way a sign painter lays it out: strokes on a grid four wide and six high, pairs of
/// digits, a space between two of them.
fn strokes(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "000416364440 0242",
        'B' => "00063645443303 3342413000",
        'C' => "44453616050110304142",
        'D' => "00063645413000",
        'E' => "46060040 0333",
        'F' => "460600 0333",
        'G' => "4445361605011030414323",
        'H' => "0006 4046 0343",
        'I' => "2026",
        'J' => "464130100102",
        'K' => "0006 4602 1340",
        'L' => "060040",
        'M' => "0006234640",
        'N' => "00064046",
        'O' => "100105163645413010",
        'P' => "00063645443303",
        'Q' => "100105163645413010 2140",
        'R' => "00063645443303 2340",
        'S' => "453616050413334241301001",
        'T' => "0646 2620",
        'U' => "060110304146",
        'V' => "062046",
        'W' => "0610243046",
        'X' => "0046 0640",
        'Y' => "062346 2320",
        'Z' => "06460040",
        '0' => "100105163645413010",
        '1' => "152620",
        '2' => "0405163645440040",
        '3' => "05163645443313 334241301001",
        '4' => "30360242",
        '5' => "460603334241301001",
        '6' => "4536160501103041423303",
        '7' => "064620",
        '8' => "130405163645443313 130201103041423313",
        '9' => "0110304145361605041343",
        '.' => "2020",
        ',' => "2120",
        ':' => "2121 2424",
        '-' => "1333",
        '!' => "2020 2326",
        '?' => "05163645442322 2020",
        '&' => "4013152635240211203042",
        '\'' => "2625",
        '/' => "0046",
        _ => "",
    }
}

/// How wide a letter is, in parts of the usual width.
fn width(c: char) -> f32 {
    match c.to_ascii_uppercase() {
        'M' | 'W' => 1.30,
        'I' | '.' | ',' | ':' | '!' | '\'' => 0.36,
        '1' => 0.72,
        ' ' => 0.62,
        '-' => 0.80,
        _ => 1.0,
    }
}

/// How a line is set.
#[derive(Clone, Copy)]
pub(super) struct Hand {
    /// Height of the letters, their width and that of a stroke as parts of it.
    pub high: f32,
    pub wide: f32,
    pub thick: f32,
}

impl Hand {
    /// Tall and narrow, for signs one reads from across the street.
    pub(super) fn sign(high: f32) -> Hand {
        Hand { high, wide: 0.50, thick: 0.150 }
    }
    /// Thin, for whatever is only read by those who look.
    pub(super) fn small(high: f32) -> Hand {
        Hand { high, wide: 0.52, thick: 0.115 }
    }
    /// As black as it gets.
    pub(super) fn heavy(high: f32) -> Hand {
        Hand { high, wide: 0.50, thick: 0.205 }
    }
    fn gap(&self) -> f32 {
        self.high * (0.07 + self.thick * 0.55)
    }
    pub(super) fn length(&self, text: &str) -> f32 {
        text.chars().map(|c| width(c) * self.wide * self.high + self.gap()).sum::<f32>() - self.gap()
    }
    /// Writes a line with its middle at `at`.
    pub(super) fn write(&self, b: &mut Builder, text: &str, at: Vec2, z: f32) {
        let mut x = at.x - self.length(text) * 0.5;
        let half = self.thick * self.high * 0.5;
        for c in text.chars() {
            let w = width(c) * self.wide * self.high;
            // The narrow ones are one stroke in the middle of what room they have.
            let slim = width(c) < 0.5;
            let foot = at.y - self.high * 0.5 + half;
            for s in strokes(c).split(' ').filter(|s| !s.is_empty()) {
                let on = |d: u8| (d - b'0') as f32;
                let pts: Vec<Vec2> = s.as_bytes().chunks_exact(2).map(|q| {
                    let side = if slim { w * 0.5 } else { half + on(q[0]) / 4.0 * (w - half * 2.0) };
                    Vec2::new(x + side, foot + on(q[1]) / 6.0 * (self.high - half * 2.0))
                }).collect();
                if pts[0] == pts[1] {
                    field(b, (pts[0].x - half, pts[0].x + half), (pts[0].y - half, pts[0].y + half), z);
                } else {
                    stroke(b, &pts, half, z);
                }
            }
            x += w + self.gap();
        }
    }
    /// The same, as wide as it may be and no higher than it is.
    pub(super) fn fit(mut self, text: &str, most: f32) -> Hand {
        let l = self.length(text);
        if l > most {
            self.high *= most / l;
        }
        self
    }
}

// ---------------------------------------------------------------- BREACH

/// Cuts a flat drawing along a line through the origin and moves the halves apart.
fn torn(m: &Mesh, along: Vec2, apart: Vec2) -> Mesh {
    let n = along.normalize().perp();
    let mut out = Mesh::default();
    for t in m.idx.chunks_exact(3) {
        let q = [0, 1, 2].map(|k| m.verts[t[k] as usize]);
        for side in [1.0f32, -1.0] {
            let far = |p: Vec2| p.dot(n) * side;
            let mut cut: Vec<Vec2> = vec![];
            for k in 0..3 {
                let at = |k: usize| Vec2::new(q[k].pos[0], q[k].pos[1]);
                let (p, r) = (at(k), at((k + 1) % 3));
                let (dp, dr) = (far(p), far(r));
                if dp >= 0.0 {
                    cut.push(p);
                }
                if dp * dr < 0.0 {
                    cut.push(p.lerp(r, dp / (dp - dr)));
                }
            }
            let base = out.verts.len() as u32;
            for p in &cut {
                let p = *p + apart * side;
                out.verts.push(Vertex { pos: [p.x, p.y, q[0].pos[2]], uv: p.into(), ..q[0] });
            }
            for k in 1..(cut.len() as u32).saturating_sub(1) {
                out.idx.extend([base, base + k, base + k + 1]);
            }
        }
    }
    out
}

/// The crack: a jagged gash from `a` to `c`, light inside, cyan at one end and violet at the other.
pub(super) fn crack(b: &mut Builder, a: Vec2, c: Vec2, wide: f32, lit: f32, z: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let n = 13;
    let side = (c - a).normalize_or(Vec2::X).perp();
    let spine: Vec<Vec2> = (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        a.lerp(c, t) + side * wide * if i % 2 == 0 { 0.62 } else { -0.62 } * r.range(0.35, 1.0) * (t * PI).sin()
    }).collect();
    let open = |i: usize| ((i as f32 / n as f32 * PI).sin().max(0.0)).powf(0.7) * wide * 0.5;
    for (k, grow, white) in [(0, 1.0f32, 0.0f32), (1, 0.52, 1.0)] {
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let tone = hex(CYAN).lerp(hex(VIOLET), t).lerp(Vec3::ONE, white * 0.85);
            b.with(Mat { color: tone, ..glow(0xffffff, lit) });
            let (p, q) = (spine[i], spine[i + 1]);
            let (u, w) = (side * open(i) * grow, side * open(i + 1) * grow);
            patch(b, &[p - u, q - w, q + w, p + u], z + 0.0006 * k as f32);
        }
    }
    // Where it is still running on.
    for i in [3usize, 5, 8, 10] {
        let out = if i % 2 == 0 { side } else { -side };
        let tip = spine[i] + (out * r.range(0.9, 1.7) + (c - a).normalize() * r.range(-0.8, 0.8)) * wide * 1.4;
        b.with(Mat { color: hex(CYAN).lerp(hex(VIOLET), i as f32 / n as f32), ..glow(0xffffff, lit * 0.8) });
        let w = (tip - spine[i]).normalize().perp() * wide * 0.16;
        let tri = [spine[i] - w, tip, spine[i] + w];
        patch(b, &tri, z);
    }
}

/// The word with the crack through it, its middle at the origin. `lit`: how much of its own light it has.
pub(super) fn wordmark(b: &mut Builder, hand: Hand, color: u32, lit: f32, z: f32) {
    let high = hand.high;
    let long = hand.length("BREACH");
    let mut t = Builder::new();
    t.with(if lit > 0.0 { glow(color, lit) } else { paint(color) });
    hand.write(&mut t, "BREACH", Vec2::ZERO, z);
    let along = Vec2::new(long, high * 1.15);
    let word = torn(&t.finish(), along, Vec2::new(-0.030, 0.052) * high);
    let xf = b.xf;
    b.mesh.append(&word, xf);
    let reach = Vec2::new(long * 0.585, high * 0.673);
    crack(b, -reach, reach, high * 0.115, lit.max(0.55), z + 0.0008, 41);
}

/// The poster: black, the word, how many play it, and how many of the six have been relieved so far.
/// It is `w` by `h` and may stand or lie; behind glass with a lamp in it it is `lit`.
pub(super) fn breach(b: &mut Builder, w: f32, h: f32, lit: f32) {
    let ink = |k: f32| if lit > 0.0 { glow(PAPER, lit * k) } else { paint(PAPER).tint(k) };
    b.with(paint(INK));
    field(b, (-w * 0.5, w * 0.5), (-h * 0.5, h * 0.5), 0.0);
    // Another sky, very faintly, behind the word.
    let mut r = Rng::new(9);
    for _ in 0..26 {
        let at = Vec2::new(r.s() * w * 0.47, r.s() * h * 0.47);
        b.with(if lit > 0.0 { glow(VIOLET, lit * r.range(0.25, 0.8)) } else { paint(VIOLET).tint(r.range(0.3, 0.8)) });
        let s = w.min(h) * r.range(0.0025, 0.0060);
        patch(b, &[at - Vec2::X * s, at - Vec2::Y * s, at + Vec2::X * s, at + Vec2::Y * s], 0.0008);
    }
    if w > h * 1.4 {
        // Lying: the word on the left, the numbers on the right.
        b.push(Mat4::from_translation(v(-w * 0.17, h * 0.03, 0.0)));
        wordmark(b, Hand { high: h * 0.56, wide: 0.44, thick: 0.170 }.fit("BREACH", w * 0.52), PAPER, lit, 0.002);
        b.pop();
        let x = w * 0.355;
        b.with(if lit > 0.0 { glow(STAMP, lit * 1.2) } else { paint(STAMP) });
        Hand::heavy(h * 0.27).fit("0 OF 6", w * 0.20).write(b, "0 OF 6", Vec2::new(x, h * 0.17), 0.002);
        b.with(ink(0.9));
        for (i, l) in ["ELEVEN MILLION", "PLAYERS. NOBODY", "HAS FINISHED IT."].iter().enumerate() {
            Hand::small(h * 0.072).write(b, l, Vec2::new(x, -h * (0.10 + 0.125 * i as f32)), 0.002);
        }
        return;
    }
    // Standing. Everything hangs from its width, and is let out if it is taller than usual.
    let y = |k: f32| k * h / 1.456;
    b.push(Mat4::from_translation(v(0.0, y(0.405), 0.0)));
    wordmark(b, Hand { high: w * 0.30, wide: 0.42, thick: 0.165 }.fit("BREACH", w * 0.84), PAPER, lit, 0.002);
    b.pop();
    b.with(if lit > 0.0 { glow(STAMP, lit * 1.25) } else { paint(STAMP) });
    Hand::heavy(w * 0.235).write(b, "0 OF 6", Vec2::new(0.0, y(0.045)), 0.002);
    let line = |b: &mut Builder, text: &str, high: f32, at: f32| Hand::small(w * high).fit(text, w * 0.80).write(b, text, Vec2::new(0.0, y(at)), 0.002);
    b.with(ink(0.62));
    line(b, "RELIEVED SO FAR", 0.050, -0.128);
    b.with(ink(0.95));
    line(b, "ELEVEN MILLION", 0.084, -0.270);
    line(b, "PLAYERS. NOBODY", 0.084, -0.385);
    line(b, "HAS FINISHED IT.", 0.084, -0.500);
    b.with(ink(0.55));
    line(b, "TALLOWGATE", 0.046, -0.630);
    // A thin line round it, the way printers like it.
    b.with(ink(0.45));
    let (x, y, t) = (w * 0.455, h * 0.468, w * 0.004);
    stroke(b, &[Vec2::new(-x, -y), Vec2::new(x, -y), Vec2::new(x, y), Vec2::new(-x, y), Vec2::new(-x, -y)], t, 0.0015);
}

/// A sticker with a lamp on it. It had more to say, but somebody has been at it with a thumbnail.
/// About nine by twelve centimetres.
pub(super) fn sticker(b: &mut Builder) {
    let p = |x: f32, y: f32| Vec2::new(x, y) * 0.01;
    // What is left of its paper.
    b.with(paint(0xdcd3bf));
    patch(b, &[p(-4.6, -6.1), p(1.4, -6.1), p(2.2, -4.6), p(4.7, -2.4), p(4.7, 6.1), p(-4.6, 6.1)], 0.0006);
    b.with(paint(0x2b2f5c));
    patch(b, &[p(-4.2, -5.0), p(0.2, -5.3), p(1.2, -3.7), p(2.7, -3.1), p(4.3, -1.3), p(4.3, 5.7), p(-4.2, 5.7)], 0.0012);
    // The lamp, and its light.
    b.with(paint(0x5a5a94));
    oval(b, p(-0.2, 2.6), Vec2::splat(0.026), 0.0018);
    b.with(paint(INK));
    field(b, (-0.0050, 0.0010), (-0.040, 0.014), 0.0024);
    patch(b, &[p(-1.9, 0.5), p(1.5, 0.5), p(2.0, 1.3), p(-2.4, 1.3)], 0.0024);
    patch(b, &[p(-1.9, 4.2), p(1.5, 4.2), p(-0.2, 5.3)], 0.0024);
    b.with(glow(AMBER, 0.85));
    patch(b, &[p(-1.5, 1.4), p(1.1, 1.4), p(1.4, 4.1), p(-1.8, 4.1)], 0.0030);
    b.with(paint(PAPER));
    Hand::small(0.0105).write(b, "HE HAS", Vec2::new(-0.018, -0.0305), 0.0024);
    Hand::small(0.0105).write(b, "AN EN", Vec2::new(-0.0205, -0.0445), 0.0024);
}

/// The clip as it runs on somebody's phone, one of a few drawings: a night, a row of lamps, somebody
/// very tall, and somebody very small before him. 6.2 by 13.4 centimetres of light.
pub(super) fn clip(frame: usize) -> Mesh {
    let mut b = Builder::new();
    let p = |x: f32, y: f32| Vec2::new(x, y) * 0.01;
    b.with(paint(INK)).cube(v(0.0, 0.0, -0.0048), v(0.0345, 0.0715, 0.0044), 0.004);
    b.with(glow(0x1c2150, 1.0));
    field(&mut b, (-0.031, 0.031), (-0.067, 0.067), 0.0004);
    b.with(glow(0x343a86, 1.0));
    patch(&mut b, &[p(-3.1, -1.6), p(3.1, -1.6), p(3.1, 1.6), p(-3.1, 0.6)], 0.0006);
    crack(&mut b, p(-0.6, 6.2), p(1.9, 2.0), 0.0050, 1.3, 0.0009, 5);
    b.with(glow(0x0f1130, 1.0));
    patch(&mut b, &[p(-3.1, -6.7), p(3.1, -6.7), p(3.1, -2.0), p(-3.1, -2.0)], 0.0008);
    // The avenue, all lit.
    for i in 0..4 {
        let k = 1.0 - i as f32 * 0.21;
        for s in [-1.0f32, 1.0] {
            b.with(glow(AMBER, 2.2));
            oval(&mut b, p(s * 2.8 * k + 0.25 * i as f32, -1.7 + 2.3 * k), Vec2::splat(0.0030 * k), 0.0016);
            b.with(glow(0x0a0b20, 1.0));
            let x = s * 2.8 * k + 0.25 * i as f32;
            field(&mut b, ((x - 0.08) * 0.01, (x + 0.08) * 0.01), ((-2.4 - 1.1 * k) * 0.01, (-1.9 + 2.3 * k) * 0.01), 0.0012);
        }
    }
    // He, with his hat and his pole, and the pole comes down.
    let lift = [0.95f32, 0.60, 0.05, -0.55][frame % 4];
    b.with(glow(0x05060f, 1.0));
    patch(&mut b, &[p(-0.75, -3.1), p(1.35, -3.1), p(0.95, 1.5), p(-0.35, 1.5)], 0.0020);
    oval(&mut b, p(0.3, 2.0), Vec2::new(0.0048, 0.0055), 0.0020);
    patch(&mut b, &[p(-0.85, 2.35), p(1.45, 2.35), p(0.75, 2.65), p(-0.15, 2.65)], 0.0024);
    patch(&mut b, &[p(-0.2, 2.6), p(0.8, 2.6), p(0.6, 3.5), p(0.0, 3.5)], 0.0024);
    let (hand, far) = (p(0.9, 0.9), Vec2::new(-lift.cos(), lift.sin()) * 0.030);
    stroke(&mut b, &[hand - far * 0.35, hand + far], 0.0009, 0.0026);
    b.with(glow(AMBER, 2.6));
    oval(&mut b, hand + far * 1.08, Vec2::splat(0.0030), 0.0028);
    // Whoever is about to find out.
    b.with(glow(0xbfe9ff, 0.9));
    let hop = if frame.is_multiple_of(2) { 0.0 } else { 0.12 };
    patch(&mut b, &[p(-1.75, -4.4 + hop), p(-1.15, -4.4 + hop), p(-1.25, -3.2 + hop), p(-1.65, -3.2 + hop)], 0.0022);
    oval(&mut b, p(-1.45, -2.95 + hop), Vec2::splat(0.0024), 0.0022);
    // How far it has got. It has been watched before.
    b.with(glow(PAPER, 0.35));
    field(&mut b, (-0.027, 0.027), (-0.0605, -0.0595), 0.0012);
    b.with(glow(STAMP, 1.3));
    field(&mut b, (-0.027, 0.004 + 0.0016 * (frame % 4) as f32), (-0.0607, -0.0593), 0.0016);
    b.finish()
}

// ---------------------------------------------------------------- Cards over the windows

/// Whoever pays for the paint of the tram. All of them are harmless.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Card {
    Noodles,
    Umbrellas,
    Glove,
    Tea,
    Whistle,
    Stamps,
    Clocks,
    Route,
}

/// How high such a card is.
pub(super) const CARD: f32 = 0.29;

/// One of them, `w` wide, in its frame.
pub(super) fn card(b: &mut Builder, which: Card, w: f32) {
    let h = CARD * 0.5;
    let x = w * 0.5;
    let p = |x: f32, y: f32| Vec2::new(x, y);
    let ground = match which {
        Card::Noodles => 0xb33a2a,
        Card::Umbrellas => 0x3f7f84,
        Card::Glove => 0xefe2c2,
        Card::Tea => 0x34456f,
        Card::Whistle => 0xe3a9a0,
        Card::Stamps => 0xd9c08a,
        Card::Clocks => 0x7d9a86,
        Card::Route => 0xf1ead8,
    };
    b.with(paint(ground));
    field(b, (-x, x), (-h, h), 0.0);
    // The picture sits on the left, the words on the right of it.
    let (c, tx) = (-x + 0.17, 0.155);
    let room = w - 0.40;
    let say = |b: &mut Builder, color: u32, big: &str, small: &str| {
        b.with(paint(color));
        Hand::sign(0.098).fit(big, room).write(b, big, p(tx, 0.040), 0.0016);
        Hand::small(0.040).fit(small, room).write(b, small, p(tx, -0.072), 0.0016);
    };
    match which {
        Card::Noodles => {
            b.with(paint(0xf6e6c4));
            dome(b, p(c, 0.012), p(0.098, -0.098), 0.0012);
            b.with(paint(0x7c1f1c));
            field(b, (c - 0.040, c + 0.040), (-0.104, -0.086), 0.0012);
            b.with(paint(0xe9a44a));
            field(b, (c - 0.092, c + 0.092), (0.010, 0.024), 0.0018);
            b.with(paint(0xf6e6c4));
            for k in -1..=1 {
                let q = c + 0.045 * k as f32;
                stroke(b, &[p(q, 0.044), p(q + 0.012, 0.064), p(q - 0.008, 0.086), p(q + 0.006, 0.110)], 0.0045, 0.0016);
            }
            say(b, 0xffefcf, "SOL'S NOODLES", "OPEN WHEN NOTHING ELSE IS");
        }
        Card::Umbrellas => {
            b.with(paint(0xf0bf4c));
            dome(b, p(c, 0.004), p(0.104, 0.092), 0.0012);
            b.with(paint(0xd99a2f));
            for k in 0..3 {
                dome(b, p(c - 0.069 + 0.069 * k as f32, 0.004), p(0.034, 0.018), 0.0016);
            }
            b.with(paint(0xf3ead6));
            stroke(b, &[p(c, 0.0), p(c, -0.088), p(c + 0.010, -0.102), p(c + 0.026, -0.098), p(c + 0.030, -0.084)], 0.0045, 0.0014);
            say(b, 0xf6efdc, "FINCH & DAUGHTER", "UMBRELLAS. WE DID SAY.");
        }
        Card::Glove => {
            b.with(paint(0xd59a35));
            patch(b, &[p(c - 0.046, -0.050), p(c + 0.046, -0.050), p(c + 0.052, 0.020), p(c - 0.052, 0.020)], 0.0012);
            for (k, l) in [0.074f32, 0.096, 0.092, 0.068].into_iter().enumerate() {
                let q = c - 0.039 + 0.026 * k as f32;
                stroke(b, &[p(q, 0.012), p(q, 0.012 + l * 0.75)], 0.0105, 0.0012);
            }
            stroke(b, &[p(c + 0.036, -0.030), p(c + 0.072, 0.004), p(c + 0.080, 0.026)], 0.0115, 0.0012);
            b.with(paint(0x9a5f22));
            field(b, (c - 0.050, c + 0.050), (-0.092, -0.052), 0.0016);
            say(b, 0x35505a, "LOST A GLOVE?", "LOOK DOWN. THEN RING LOST PROPERTY.");
        }
        Card::Tea => {
            b.with(paint(0xf6e3a8));
            oval(b, p(c + 0.004, 0.052), Vec2::splat(0.056), 0.0012);
            b.with(paint(0x34456f));
            oval(b, p(c + 0.030, 0.066), Vec2::splat(0.047), 0.0016);
            b.with(paint(0xf4ede0));
            dome(b, p(c, -0.006), p(0.086, -0.078), 0.0020);
            stroke(b, &[p(c + 0.080, -0.018), p(c + 0.104, -0.026), p(c + 0.098, -0.050), p(c + 0.066, -0.056)], 0.0065, 0.0018);
            field(b, (c - 0.098, c + 0.098), (-0.104, -0.092), 0.0020);
            say(b, 0xf6e3a8, "MOON TEA", "FOR THOSE WHO ARE STILL UP");
        }
        Card::Whistle => {
            b.with(paint(0x8a3d4a));
            oval(b, p(c - 0.020, 0.0), Vec2::splat(0.066), 0.0012);
            b.with(paint(0xf3d9c9));
            oval(b, p(c - 0.020, 0.0), Vec2::new(0.020, 0.026), 0.0016);
            b.with(paint(0x8a3d4a));
            for (x, y) in [(0.066f32, 0.052f32), (0.104, 0.082)] {
                oval(b, p(c + x, y - 0.030), Vec2::new(0.013, 0.010), 0.0014);
                field(b, (c + x + 0.008, c + x + 0.013), (y - 0.030, y + 0.018), 0.0014);
            }
            say(b, 0x6b2836, "LEARN TO WHISTLE", "BY POST. TEN EASY LETTERS.");
        }
        Card::Stamps => {
            b.with(paint(0xf6efe0));
            field(b, (c - 0.078, c + 0.078), (-0.092, 0.092), 0.0012);
            b.with(paint(0x4b7f8f));
            field(b, (c - 0.060, c + 0.060), (-0.074, 0.074), 0.0016);
            b.with(paint(0xf1d9a0));
            dome(b, p(c, -0.040), p(0.050, 0.070), 0.0020);
            for k in 0..7 {
                b.with(paint(ground));
                for s in [-1.0f32, 1.0] {
                    oval(b, p(c + s * 0.078, -0.078 + 0.026 * k as f32), Vec2::splat(0.0065), 0.0020);
                }
            }
            say(b, 0x5a3d2a, "MARROW'S STAMPS", "THEY STICK TO WHAT YOU SAY");
        }
        Card::Clocks => {
            b.with(paint(0xf4ede0));
            oval(b, p(c, 0.0), Vec2::splat(0.098), 0.0012);
            b.with(paint(0x3a4a42));
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU;
                let d = p(a.sin(), a.cos());
                stroke(b, &[p(c, 0.0) + d * 0.078, p(c, 0.0) + d * 0.088], 0.0028, 0.0016);
            }
            stroke(b, &[p(c, 0.0), p(c + 0.052, 0.034)], 0.0050, 0.0020);
            stroke(b, &[p(c, 0.0), p(c - 0.020, 0.070)], 0.0036, 0.0020);
            say(b, 0xf6efdc, "SECOND HAND TIME", "CLOCKS BOUGHT, SOLD AND FORGIVEN");
        }
        Card::Route => {
            // The line, with every stop on it and one that is crossed out.
            b.with(paint(0x3f7f84));
            stroke(b, &[p(-x + 0.16, -0.026), p(x - 0.08, -0.026)], 0.0060, 0.0012);
            let n = 9;
            for k in 0..n {
                let q = lerp(-x + 0.16, x - 0.08, k as f32 / (n - 1) as f32);
                b.with(paint(0x3f7f84));
                oval(b, p(q, -0.026), Vec2::splat(0.0155), 0.0016);
                b.with(paint(if k == 5 { STAMP } else { 0xf1ead8 }));
                oval(b, p(q, -0.026), Vec2::splat(0.0090), 0.0020);
            }
            b.with(paint(0x2f4a52));
            Hand::heavy(0.120).write(b, "14", p(-x + 0.080, 0.050), 0.0016);
            Hand::sign(0.052).write(b, "HARBOUR - LONG HILL - ORCHARD END", p(0.09, 0.072), 0.0016);
            Hand::small(0.030).write(b, "PLEASE LEAVE THE TRAM AS YOU FOUND IT, OR BETTER", p(0.04, -0.090), 0.0016);
        }
    }
}

/// A round enamel plate with a number on it that generations of coats have rubbed at.
pub(super) fn plate(b: &mut Builder, number: &str, r: f32) {
    b.with(paint(0x2f4a5c));
    oval(b, Vec2::ZERO, Vec2::splat(r), 0.0);
    b.with(paint(0xefe6d2));
    oval(b, Vec2::ZERO, Vec2::splat(r * 0.86), r * 0.02);
    b.with(paint(0x2f4a5c));
    Hand::sign(r * 1.02).fit(number, r * 1.30).write(b, number, Vec2::ZERO, r * 0.04);
}

/// Something small and square that says what one must not do.
pub(super) fn notice(b: &mut Builder, lines: &[&str], high: f32, ground: u32, ink: u32) {
    let hand = Hand::small(high);
    let w = lines.iter().map(|l| hand.length(l)).fold(0.0, f32::max) * 0.5 + high * 0.9;
    let h = lines.len() as f32 * high * 0.80 + high * 0.55;
    b.with(paint(ink));
    field(b, (-w, w), (-h, h), 0.0);
    b.with(paint(ground));
    field(b, (-w + high * 0.16, w - high * 0.16), (-h + high * 0.16, h - high * 0.16), 0.0008);
    b.with(paint(ink));
    for (i, l) in lines.iter().enumerate() {
        hand.write(b, l, Vec2::new(0.0, ((lines.len() - 1) as f32 * 0.5 - i as f32) * high * 1.6), 0.0016);
    }
}

/// Turns the plane one paints on so that it faces along `yaw`, 0 being +Z, at `at`.
pub(super) fn hang(b: &mut Builder, at: Vec3, yaw: f32, tip: f32) {
    b.at(at, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tip));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_can_be_painted() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:-!?&'/".chars() {
            let s = strokes(c);
            assert!(!s.is_empty(), "no strokes for {c}");
            for part in s.split(' ') {
                assert!(part.len() >= 2 && part.len().is_multiple_of(2), "{c} has half a point in it: {part}");
                assert!(part.bytes().all(|x| (b'0'..=b'6').contains(&x)), "{c} leaves the grid");
            }
        }
    }

    #[test]
    fn a_torn_word_is_as_big_as_a_whole_one() {
        let area = |m: &Mesh| m.idx.chunks(3).map(|t| { let q = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos)); (q[1] - q[0]).cross(q[2] - q[0]).z * 0.5 }).sum::<f32>();
        let mut b = Builder::new();
        Hand::heavy(1.0).write(&mut b, "BREACH", Vec2::ZERO, 0.0);
        let whole = b.finish();
        let halves = torn(&whole, Vec2::new(2.0, 1.0), Vec2::new(0.1, 0.2));
        assert!((area(&whole) - area(&halves)).abs() < 1e-3, "{} {}", area(&whole), area(&halves));
    }
}
