//! What everything down here is made of: lacquer, brass, blue stone, paper, wax, and the lettering.
//! Fronts face +Z.

use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}

/// Cold blue stone, from the light into the dark.
pub const STONE: [u32; 4] = [0xbecbd6, 0x90a3b6, 0x677d95, 0x3f5068];
/// Dark green lacquer, the same way.
pub const GREEN: [u32; 4] = [0x6fae90, 0x35735b, 0x1f5041, 0x0f2b25];
/// Paper of four ages.
pub const PAPER: [u32; 4] = [0xf3e4c1, 0xe7d3a8, 0xf8efd8, 0xd8c08f];
pub const INK: u32 = 0x1b2130;
pub const RED: u32 = 0xb23a32;
pub const WAX: u32 = 0xa3211f;
pub const AMBER: u32 = 0xffb648;
/// Ribbons. Most are red, for no reason anybody remembers.
const RIBBON: [u32; 6] = [RED, RED, RED, 0x2f5f8f, 0xc58a2c, 0x3f7f62];
/// Backs of ledgers and files.
const CLOTH: [u32; 6] = [0x7c2f33, 0x8a5a2c, 0x2f4a72, 0x5b6b45, 0xa9824a, 0x4d3a56];

pub fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.85)
}
/// Walls: courses of dressed stone.
pub fn ashlar(k: usize) -> Mat {
    Mat::hex(STONE[k], layer::BRICK, 0.9).model(model::ROUGH).tint(1.35)
}
/// Slabs, steps and mouldings: the same stone, one piece at a time.
pub fn stone(k: usize) -> Mat {
    Mat::hex(STONE[k], layer::PLASTER, 0.8).model(model::ROUGH)
}
pub fn lacquer(k: usize) -> Mat {
    Mat::hex(GREEN[k], layer::PLASTER, 0.31)
}
pub fn brass() -> Mat {
    Mat { metal: 0.65, ..Mat::hex(0xe6b45c, layer::NONE, 0.33) }
}
/// Brass close to a flame, which has to be darker or nobody could tell it from the light.
pub fn bronze() -> Mat {
    Mat { metal: 0.2, ..Mat::hex(0x6d5233, layer::NONE, 0.5) }
}
pub fn paper(k: usize) -> Mat {
    paint(PAPER[k % 4])
}
pub fn cloth(c: u32) -> Mat {
    Mat::hex(c, layer::CLOTH, 0.9).tint(1.2)
}
pub fn ribbon(r: &mut Rng) -> Mat {
    paint(*r.pick(&RIBBON))
}
pub fn binding(r: &mut Rng) -> Mat {
    paint(*r.pick(&CLOTH))
}

/// The lamps hang low and the day falls in thin slices, so whatever stands higher than `from` gets darker
/// and colder on its way up, until at `to` only the share `k` of its colour is left.
pub fn dusk(mut m: Mesh, from: f32, to: f32, k: f32) -> Mesh {
    for v in &mut m.verts {
        // Lamps keep what they have.
        if v.mat[3] == 0 {
            let t = smoothstep(from, to, v.pos[1]);
            // Colours are kept as roots.
            for (c, cold) in v.color.iter_mut().zip([0.86f32, 1.0, 1.10]) {
                *c = (*c as f32 * (lerp(1.0, k * cold, t)).sqrt()).round().min(255.0) as u8;
            }
        }
    }
    m
}

/// A rectangle on the plane at `z`: left, right, bottom, top.
pub type Field = [f32; 4];

pub fn plate(b: &mut Builder, [x0, x1, y0, y1]: Field, z: f32) {
    b.quad(v(x0, y0, z), v(x1, y0, z), v(x1, y1, z), v(x0, y1, z));
}

/// A box of which only some sides will ever be seen: `f`ront, `b`ack, `t`op, `u`nderside, `l`eft
/// and `r`ight.
pub fn case(b: &mut Builder, lo: Vec3, hi: Vec3, sides: &str) {
    let p = |x: u8, y: u8, z: u8| v(if x > 0 { hi.x } else { lo.x }, if y > 0 { hi.y } else { lo.y }, if z > 0 { hi.z } else { lo.z });
    for s in sides.bytes() {
        let [a, c, d, e] = match s {
            b'f' => [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
            b'b' => [p(1, 0, 0), p(0, 0, 0), p(0, 1, 0), p(1, 1, 0)],
            b't' => [p(0, 1, 1), p(1, 1, 1), p(1, 1, 0), p(0, 1, 0)],
            b'u' => [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
            b'l' => [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
            _ => [p(1, 0, 1), p(1, 0, 0), p(1, 1, 0), p(1, 1, 1)],
        };
        b.quad(a, c, d, e);
    }
}

/// A panel that stands `out` of the plane at `z`. Its slanted edges are painted: light above, dark
/// below, whatever the lamps think of it.
pub fn raised(b: &mut Builder, [x0, x1, y0, y1]: Field, z: f32, out: f32, edge: f32, m: Mat) {
    let (e, f) = (edge, z + out);
    let (a, c) = ([v(x0, y0, z), v(x1, y0, z), v(x1, y1, z), v(x0, y1, z)], [v(x0 + e, y0 + e, f), v(x1 - e, y0 + e, f), v(x1 - e, y1 - e, f), v(x0 + e, y1 - e, f)]);
    for (i, k) in [0.62f32, 0.86, 1.55, 1.12].into_iter().enumerate() {
        let j = (i + 1) % 4;
        b.with(m.tint(k));
        b.quad(a[i], a[j], c[j], c[i]);
    }
    b.with(m);
    b.quad(c[0], c[1], c[2], c[3]);
}

/// A round face that looks along +Z.
pub fn round(b: &mut Builder, c: Vec3, r: f32, n: usize) {
    let pts: Vec<Vec3> = (0..n).map(|i| (i as f32 + 0.5) / n as f32 * TAU).map(|a| c + v(a.cos() * r, a.sin() * r, 0.0)).collect();
    b.facet(&pts, Vec3::Z);
}

/// A flat ring that looks along +Z.
pub fn hoop(b: &mut Builder, c: Vec3, r0: f32, r1: f32, n: usize) {
    let p = |i: usize, r: f32| { let a = i as f32 / n as f32 * TAU; c + v(a.cos() * r, a.sin() * r, 0.0) };
    for i in 0..n {
        b.quad(p(i, r0), p(i, r1), p(i + 1, r1), p(i + 1, r0));
    }
}

/// A blot of sealing wax with a stamp in it.
pub fn seal(b: &mut Builder, r: &mut Rng, at: Vec3, size: f32) {
    let n = 9;
    let wide: Vec<f32> = (0..n).map(|_| size * r.range(0.88, 1.16)).collect();
    let p = |i: usize, k: f32, z: f32| { let a = i as f32 / n as f32 * TAU; at + v(a.cos() * wide[i % n] * k, a.sin() * wide[i % n] * k, z) };
    b.with(paint(WAX));
    b.facet(&(0..n).map(|i| p(i, 1.0, size * 0.18)).collect::<Vec<_>>(), Vec3::Z);
    b.with(paint(0xd0453c));
    b.facet(&(0..n).map(|i| p(i, 0.58, size * 0.22)).collect::<Vec<_>>(), Vec3::Z);
}

/// The front of a drawer: a dark joint all round, a raised panel, a brass frame with a card in it,
/// and something to pull. `level` is how far away one is.
pub fn drawer(b: &mut Builder, r: &mut Rng, [x0, x1, y0, y1]: Field, z: f32, level: usize) {
    let g = 0.012;
    let (w, h, mid) = (x1 - x0, y1 - y0, (x0 + x1) * 0.5);
    let q = [x0 + g, x1 - g, y0 + g, y1 - g];
    let m = lacquer(1).tint(r.range(0.90, 1.10));
    let (lw, lh) = ((w * 0.30).clamp(0.09, 0.22), (h * 0.24).clamp(0.045, 0.085));
    let card = [mid - lw * 0.5, mid + lw * 0.5, y0 + h * 0.60 - lh * 0.5, y0 + h * 0.60 + lh * 0.5];
    if level > 1 {
        b.with(m);
        plate(b, q, z + 0.012);
        b.with(brass().tint(1.1));
        return plate(b, card, z + 0.016);
    }
    if level == 1 {
        b.with(m);
        plate(b, q, z + 0.02);
        b.with(m.tint(1.5));
        plate(b, [q[0], q[1], q[3] - 0.02, q[3]], z + 0.022);
        b.with(paper(0));
        return plate(b, card, z + 0.024);
    }
    raised(b, q, z, 0.024, 0.016, m);
    b.with(brass());
    plate(b, card, z + 0.030);
    b.with(paper(r.below(3)));
    let k = 0.011;
    plate(b, [card[0] + k, card[1] - k, card[2] + k, card[3] - k], z + 0.033);
    b.with(paint(INK).tint(2.4));
    let y = (card[2] + card[3]) * 0.5;
    plate(b, [card[0] + 2.2 * k, card[0] + 2.2 * k + (lw - 4.4 * k) * r.range(0.5, 1.0), y - 0.004, y + 0.004], z + 0.035);
    let pull = [mid - lw * 0.28, mid + lw * 0.28, y0 + h * 0.17, y0 + h * 0.17 + lh * 0.62];
    raised(b, pull, z + 0.024, 0.028, 0.010, brass());
}

// ---------------------------------------------------------------- Lettering

/// Capitals the way a broad pen draws them, on a grid nine high: how far to the next letter, and the
/// strokes, pairs of digits with a space between two of them.
const LETTERS: &[(char, u8, &str)] = &[
    ('A', 7, "0039 3960 1353"),
    ('B', 7, "1019 194958564515 154564614010"),
    ('C', 7, "67593917050412305062"),
    ('D', 8, "1019 194967624010"),
    ('E', 7, "1019 195957 1545 105052"),
    ('F', 6, "1019 195957 1545"),
    ('G', 8, "6759391705041230506164 4474"),
    ('H', 8, "1019 6069 1565"),
    ('I', 4, "2029"),
    ('J', 6, "4942301001"),
    ('K', 8, "1019 6914 3660"),
    ('L', 6, "1019 105052"),
    ('M', 9, "0019 1941 4179 7980"),
    ('N', 8, "1019 1960 6069"),
    ('O', 8, "30110306183949687673614030"),
    ('P', 7, "1019 194968654414"),
    ('Q', 8, "30110306183949687673614030 4270"),
    ('R', 8, "1019 194968654414 3460"),
    ('S', 7, "5758492908061544636140200102"),
    ('T', 7, "3039 0969 0907 6967"),
    ('U', 8, "191220406269"),
    ('V', 7, "0930 3069"),
    ('W', 9, "0920 2047 4760 6089"),
    ('X', 7, "0960 0069"),
    ('Y', 7, "0934 3469 3430"),
    ('Z', 7, "0969 6900 0060"),
    ('0', 7, "200207294967624020"),
    ('1', 6, "173930 1050"),
    ('2', 7, "0719496765006061"),
    ('3', 7, "082949585635 355462401001"),
    ('4', 8, "50590373"),
    ('5', 7, "591905456362401001"),
    ('6', 7, "5927040220406263451503"),
    ('7', 7, "0969 6920"),
    ('8', 7, "351618294958563563614020010335"),
    ('9', 7, "1042656749290706245466"),
    (',', 3, "1110"),
    ('.', 3, "1011"),
];

fn letter(c: char) -> (f32, &'static str) {
    LETTERS.iter().find(|l| l.0 == c).map_or((4.0, ""), |l| (l.1 as f32, l.2))
}

/// How wide a line is, in heights of a letter.
pub fn width(text: &str) -> f32 {
    (text.chars().map(|c| letter(c).0).sum::<f32>() - 1.0) / 9.0
}

/// One line with its middle at the origin of the local XY plane, letters `h` high. The nib never
/// turns, so the strokes close by themselves; stems get a foot and a cap.
pub fn write(b: &mut Builder, text: &str, h: f32) {
    let k = h / 9.0;
    let nib = Vec2::from_angle(0.50) * 0.80;
    let mut x = -width(text) * 4.5;
    let mut bar = |p: Vec2, q: Vec2, n: Vec2| {
        let at = |c: Vec2| v(c.x * k, (c.y - 4.5) * k, 0.0);
        if (q - p).perp_dot(n) > 0.0 {
            b.quad(at(p - n), at(q - n), at(q + n), at(p + n));
        } else {
            b.quad(at(p + n), at(q + n), at(q - n), at(p - n));
        }
    };
    for c in text.chars() {
        let (step, strokes) = letter(c);
        for s in strokes.split(' ') {
            let p: Vec<Vec2> = s.as_bytes().chunks_exact(2).map(|d| Vec2::new(x + (d[0] - b'0') as f32, (d[1] - b'0') as f32)).collect();
            for w in p.windows(2) {
                let d = (w[1] - w[0]).normalize_or(Vec2::X);
                bar(w[0], w[1], nib);
                if d.perp_dot(nib).abs() < 0.30 {
                    bar(w[0], w[1], d.perp() * 0.30);
                }
            }
            if p.len() == 2 && (p[1] - p[0]).y.abs() > (p[1] - p[0]).x.abs() * 0.8 {
                for e in p.iter().filter(|e| e.y < 0.5 || e.y > 8.5) {
                    let y = e.y.clamp(0.1, 8.9);
                    bar(Vec2::new(e.x - 1.25, y), Vec2::new(e.x + 1.25, y), Vec2::Y * 0.26);
                }
            }
        }
        x += step;
    }
}

/// A line of writing nobody can read, which is most of what is kept here.
pub fn scribble(b: &mut Builder, r: &mut Rng, [x0, x1, y0, y1]: Field, z: f32, lines: usize) {
    let step = (y1 - y0) / lines as f32;
    for i in 0..lines {
        let y = y1 - (i as f32 + 0.5) * step;
        let mut x = x0;
        let end = if i + 1 == lines { lerp(x0, x1, r.range(0.3, 0.8)) } else { x1 - (x1 - x0) * 0.06 * r.f() };
        while x < end - step * 0.3 {
            let w = (step * r.range(0.9, 3.8)).min(end - x);
            plate(b, [x, x + w, y - step * 0.17, y + step * 0.17], z);
            x += w + step * 0.42;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sign_can_be_written() {
        for text in super::super::SIGNS {
            for c in text.chars().filter(|c| *c != ' ') {
                assert!(!letter(c).1.is_empty(), "no letter for {c} in {text}");
            }
            let mut b = Builder::new();
            write(&mut b, text, 1.0);
            let m = b.finish();
            let (lo, hi) = m.bounds();
            assert!((hi.x - lo.x) < width(text) + 0.4 && hi.y < 0.62 && lo.y > -0.75, "{text}: {lo} to {hi}");
            // Every stroke is to be read from the front.
            for t in m.idx.chunks(3) {
                let p = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos));
                assert!((p[1] - p[0]).cross(p[2] - p[0]).z >= -1e-6, "{text} has a stroke that shows its back");
            }
        }
    }
}
