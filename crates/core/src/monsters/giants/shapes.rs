//! What both giants are made of: worn slabs, courses of stone, leaves and letters. A figure is
//! painted without any grain, so whatever is to be seen on it has to be there.

use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub(super) fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
pub(super) fn tip(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
pub(super) fn roll(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}

pub(super) fn paint(c: u32) -> Mat {
    Mat::hex(c, layer::NONE, 0.92)
}
pub(super) fn metal(c: u32, rough: f32) -> Mat {
    Mat { layer: layer::NONE, ..Mat::metal(c, rough) }
}
pub(super) fn glow(c: u32, k: f32) -> Mat {
    Mat { emissive: k, ..Mat::hex(c, layer::NONE, 0.7) }
}
/// One of several colours, a little lighter or darker each time.
pub(super) fn any(g: &mut Rng, of: &[u32]) -> Mat {
    let c = *g.pick(of);
    paint(c).tint(g.range(0.94, 1.06))
}

/// A flat convex piece, `th` thick, the edges of its upper side worn off. `top` runs
/// counter-clockwise for whoever looks against `n`. The side it lies on is left out.
pub(super) fn slab(b: &mut Builder, top: &[Vec3], n: Vec3, th: f32, worn: f32) {
    let k = top.len();
    let inward: Vec<Vec3> = (0..k).map(|i| n.cross((top[(i + 1) % k] - top[i]).normalize_or_zero())).collect();
    let upper: Vec<Vec3> = (0..k)
        .map(|i| {
            let (p, q) = (inward[(i + k - 1) % k], inward[i]);
            top[i] + (p + q) * (worn / (1.0 + p.dot(q)).max(0.3))
        })
        .collect();
    b.facet(&upper, n);
    for i in 0..k {
        let j = (i + 1) % k;
        let (p, q) = (top[i], top[j]);
        b.quad(p - n * worn, q - n * worn, upper[j], upper[i]);
        b.quad(p - n * th, q - n * th, q - n * worn, p - n * worn);
    }
}
/// The same lying on the local XY plane, `out` high.
pub(super) fn plate(b: &mut Builder, outline: &[Vec2], out: f32, th: f32, worn: f32) {
    let top: Vec<Vec3> = outline.iter().map(|p| p.extend(out)).collect();
    slab(b, &top, Vec3::Z, th, worn);
}
pub(super) fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> [Vec2; 4] {
    [Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)]
}

/// Half a finger of mortar round every stone.
const JOINT: f32 = 0.009;

/// Courses of dressed stone on a wall whose face is the local XY plane. `left` says what is left
/// of the wall at a height, as pieces from left to right.
pub(super) fn masonry(b: &mut Builder, g: &mut Rng, y: (f32, f32), course: f32, bed: Mat, stones: &[u32], left: &dyn Fn(f32) -> Vec<(f32, f32)>) {
    let n = ((y.1 - y.0) / course).round().max(1.0) as usize;
    let beds: Vec<f32> = (0..=n).map(|i| lerp(y.0, y.1, i as f32 / n as f32) + if i == 0 || i == n { 0.0 } else { g.s() * course * 0.16 }).collect();
    for k in 0..n {
        let (lo, hi) = (beds[k], beds[k + 1]);
        for (from, to) in left((lo + hi) * 0.5) {
            b.with(bed);
            b.quad(v(from, lo, 0.0), v(to, lo, 0.0), v(to, hi, 0.0), v(from, hi, 0.0));
            let mut x = from;
            while x < to - 0.03 {
                let mut long = course * g.range(1.0, 2.3);
                if to - x - long < course * 0.7 {
                    long = to - x;
                }
                let out = g.range(0.024, 0.058);
                let mut top = rect(x + JOINT, lo + JOINT, x + long - JOINT, hi - JOINT).map(|p| p.extend(out));
                top.iter_mut().for_each(|p| *p += v(g.s(), g.s(), g.s() * 0.7) * 0.010);
                let flat = (top[1] - top[0]).cross(top[3] - top[0]).normalize();
                b.with(any(g, stones));
                slab(b, &top, flat, out + 0.03, g.range(0.012, 0.024));
                x += long;
            }
        }
    }
}

/// A block as it leaves the quarry: a crooked box with all its edges knocked off.
pub(super) fn chunk(b: &mut Builder, c: Vec3, half: Vec3, q: Quat, seed: u64, mat: &dyn Fn(Vec3) -> Mat) {
    let mut g = Rng::new(seed * 7 + 3);
    let mut cuts: Vec<(Vec3, f32)> = vec![];
    let mut cut = |d: Vec3, k: f32| {
        // Distance to the corner of the box in this direction, less what was knocked off.
        let n = (d / half).normalize();
        cuts.push((n, half.dot(n.abs()) * k));
    };
    for a in [Vec3::X, Vec3::Y, Vec3::Z] {
        for s in [-1.0f32, 1.0] {
            cut(a * s + v(g.s(), g.s(), g.s()) * 0.07, g.range(0.93, 1.0));
        }
    }
    for (x, y) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        for d in [v(x, y, 0.0), v(x, 0.0, y), v(0.0, x, y)] {
            cut(d + v(g.s(), g.s(), g.s()) * 0.18, g.range(0.84, 0.95));
        }
        for z in [-1.0f32, 1.0] {
            cut(v(x, y, z) + v(g.s(), g.s(), g.s()) * 0.2, g.range(0.76, 0.92));
        }
    }
    b.at(c, q);
    b.hewn(&cuts, &|n, _| mat(q * n));
    b.pop();
}

/// One leaf of ivy, good from both sides: its stalk at `p`, its tip along `down`.
pub(super) fn leaf(b: &mut Builder, p: Vec3, n: Vec3, down: Vec3, size: f32) {
    const HALF: [(f32, f32); 4] = [(0.0, 0.0), (0.44, -0.06), (0.62, 0.42), (0.30, 0.58)];
    let d = (down - n * down.dot(n)).normalize_or(n.any_orthonormal_vector());
    let s = d.cross(n);
    let at = |x: f32, y: f32, z: f32| p + (s * x + d * y + n * z) * size;
    let mut rim: Vec<Vec3> = HALF.iter().map(|q| at(q.0, q.1, 0.0)).collect();
    rim.push(at(0.0, 1.0, 0.0));
    rim.extend(HALF[1..].iter().rev().map(|q| at(-q.0, q.1, 0.0)));
    let mid = at(0.0, 0.34, 0.12);
    let k = rim.len();
    for i in 0..k {
        let (a, c) = (rim[i], rim[(i + 1) % k]);
        // Halfway between flat and folded, so that a bush is not a heap of splinters.
        for (q, r, n) in [(a, c, n), (c, a, -n)] {
            let own = (q - mid).cross(r - mid).normalize_or(n);
            let own = if own.dot(n) < 0.0 { -own } else { own };
            let n = (own + n).normalize_or(n);
            let ids = [mid, q, r].map(|p| b.vert(p, n, Vec2::ZERO));
            if (q - mid).cross(r - mid).dot(n) > 0.0 { b.tri(ids[0], ids[1], ids[2]) } else { b.tri(ids[0], ids[2], ids[1]) }
        }
    }
}

/// Capitals as an engraver counts them: polylines on a field four wide and six high.
fn glyph(c: char) -> &'static [&'static str] {
    match c {
        'A' => &["002640", "1232"],
        'B' => &["00063645443303", "3342413000"],
        'C' => &["4536160501103041"],
        'D' => &["00062645412000"],
        'E' => &["46060040", "0333"],
        'F' => &["460600", "0333"],
        'G' => &["45361605011030414323"],
        'H' => &["0006", "4046", "0343"],
        'I' => &["2026"],
        'J' => &["4641301001"],
        'K' => &["0006", "4602", "1340"],
        'L' => &["060040"],
        'M' => &["0006234640"],
        'N' => &["00064046"],
        'O' | '0' => &["103041453616050110"],
        'P' => &["00063645443303"],
        'Q' => &["103041453616050110", "2240"],
        'R' => &["00063645443303", "2340"],
        'S' => &["453616050413334241301001"],
        'T' => &["0646", "2620"],
        'U' => &["060110304146"],
        'V' => &["062046"],
        'W' => &["0610243046"],
        'X' => &["0046", "0640"],
        'Y' => &["062346", "2320"],
        'Z' => &["06460040"],
        '1' => &["152620"],
        '2' => &["05163645440040"],
        '3' => &["0516364544334241301001"],
        '4' => &["30360242"],
        '5' => &["460603334241301001"],
        '6' => &["36140110304142331302"],
        '7' => &["064610"],
        '8' => &["13040516364544331302011030414233"],
        '9' => &["10324445361605041343"],
        '-' => &["1333"],
        '/' => &["0046"],
        '.' => &["2021"],
        ',' => &["2110"],
        _ => &[],
    }
}
/// How wide a line gets when it is `size` high.
pub(super) fn width(text: &str, size: f32) -> f32 {
    (text.chars().count() as f32 - 0.24) * size * 0.74
}
/// Writes on the local XY plane, from the left, `size` high, with a brush `pen` wide.
pub(super) fn write(b: &mut Builder, text: &str, at: Vec3, size: f32, pen: f32) {
    for (i, c) in text.chars().enumerate() {
        let o = at + Vec3::X * i as f32 * size * 0.74;
        for line in glyph(c) {
            let p: Vec<Vec3> = line.as_bytes().chunks(2).map(|q| o + v((q[0] - b'0') as f32 * 0.133, (q[1] - b'0') as f32 / 6.0, 0.0) * size).collect();
            for w in p.windows(2) {
                let d = (w[1] - w[0]).normalize_or(Vec3::X) * pen * 0.5;
                let s = v(-d.y, d.x, 0.0);
                b.quad(w[0] - d - s, w[1] + d - s, w[1] + d + s, w[0] - d + s);
            }
        }
    }
}
pub(super) fn centred(b: &mut Builder, text: &str, at: Vec3, size: f32, pen: f32) {
    write(b, text, at - Vec3::X * width(text, size) * 0.5, size, pen);
}

/// A round thing lying on the local XY plane: a coin, a boss, a badge.
pub(super) fn coin(b: &mut Builder, c: Vec3, r: f32, th: f32, sides: usize) {
    let ring: Vec<Vec3> = (0..sides).map(|i| { let a = i as f32 / sides as f32 * TAU; c + v(a.cos() * r, a.sin() * r, 0.0) }).collect();
    slab(b, &ring, Vec3::Z, th, (th * 0.4).min(r * 0.2));
}
