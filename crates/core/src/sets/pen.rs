//! Lettering for whatever has something to say: posters, parcels, door mats, and the small print.
//! Strokes of a flat pen on the local XY plane, to be read from +Z.

use crate::math::*;
use crate::mesh::*;
use glam::{Vec2, Vec3};

/// The strokes of a letter on a grid four wide and six high: pairs of digits, a space between lines.
fn strokes(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "0004264440 0242",
        'B' => "00063645443303 3342413000",
        'C' => "4536160501103041",
        'D' => "00063645413000",
        'E' => "46060040 0333",
        'F' => "460600 0333",
        'G' => "45361605011030414323",
        'H' => "0006 4046 0343",
        'I' => "2026",
        'J' => "4641301001",
        'K' => "0006 4602 1340",
        'L' => "060040",
        'M' => "0006234640",
        'N' => "00064046",
        'O' => "100105163645413010",
        'P' => "00063645443303",
        'Q' => "100105163645413010 2240",
        'R' => "00063645443303 2340",
        'S' => "453616050413334241301001",
        'T' => "0646 2620",
        'U' => "060110304146",
        'V' => "062046",
        'W' => "0610233046",
        'X' => "0046 0640",
        'Y' => "062346 2320",
        'Z' => "06460040",
        '0' => "100105163645413010 1135",
        '1' => "142620 1030",
        '2' => "05163645440040",
        '3' => "05163645443323 334241301001",
        '4' => "30360242",
        '5' => "460603334241301001",
        '6' => "4536160501103041423303",
        '7' => "064610",
        '8' => "13040516364544331302011030414233",
        '9' => "0110304145361605041343",
        '.' => "2021",
        ',' => "2110",
        ':' => "2122 2425",
        '-' => "1333",
        '!' => "2021 2326",
        '?' => "05163645442322 2021",
        '/' => "0046",
        '\'' => "2625",
        '&' => "4013152635240211203042",
        '(' => "36151130",
        ')' => "16353110",
        '+' => "2125 0343",
        // The sign every contract is full of.
        '§' => "352615143322 241332312011",
        _ => "",
    }
}

/// How wide a line is, in heights of a letter.
pub fn width(text: &str) -> f32 {
    text.chars().count() as f32 * 0.86 - 0.19
}

/// One line with its middle at the origin, letters `h` high, the pen `pen` heights wide.
pub fn write(b: &mut Builder, text: &str, h: f32, pen: f32) {
    let x0 = -width(text) * h * 0.5;
    line(b, text, Vec2::new(x0, -h * 0.5), h, pen);
}

/// One line that begins at `at`, the foot of its first letter.
pub fn line(b: &mut Builder, text: &str, at: Vec2, h: f32, pen: f32) {
    let k = h / 6.0;
    let half = pen * h * 0.5;
    for (i, c) in text.chars().enumerate() {
        let foot = at + Vec2::X * (i as f32 * 0.86 * h);
        for s in strokes(c).split(' ') {
            let d: Vec<Vec2> = s.as_bytes().chunks_exact(2).map(|q| foot + Vec2::new((q[0] - b'0') as f32, (q[1] - b'0') as f32) * k).collect();
            for w in d.windows(2) {
                bar(b, w[0], w[1], half);
            }
        }
    }
}

/// Several lines under each other, the first one with its feet at `at`.
pub fn write_block(b: &mut Builder, text: &[&str], at: Vec2, h: f32, step: f32, pen: f32) {
    for (i, t) in text.iter().enumerate() {
        line(b, t, at - Vec2::Y * step * i as f32, h, pen);
    }
}

/// One straight stroke of the pen.
pub fn bar(b: &mut Builder, p: Vec2, q: Vec2, half: f32) {
    let d = (q - p).normalize_or(Vec2::X) * half;
    let n = Vec2::new(-d.y, d.x);
    let (p, q) = (p - d * 0.9, q + d * 0.9);
    let v = |c: Vec2| Vec3::new(c.x, c.y, 0.0);
    b.quad(v(p - n), v(q - n), v(q + n), v(p + n));
}

/// A block of small print from `at` downwards: words nobody can read, which is the point of them.
/// Returns how far down it went.
pub fn small_print(b: &mut Builder, r: &mut Rng, at: Vec2, wide: f32, lines: usize, step: f32, h: f32) -> f32 {
    for i in 0..lines {
        let y = at.y - i as f32 * step;
        let end = wide * if i + 1 == lines { r.range(0.25, 0.8) } else { 1.0 };
        let mut x = 0.0;
        while x < end {
            let w = (h * r.range(1.2, 6.5)).min(end - x);
            if w > h * 0.6 {
                let (x0, x1) = (at.x + x, at.x + x + w);
                b.quad(Vec3::new(x0, y - h, 0.0), Vec3::new(x1, y - h, 0.0), Vec3::new(x1, y, 0.0), Vec3::new(x0, y, 0.0));
            }
            x += w + h * 0.75;
        }
    }
    lines as f32 * step
}

/// A flat outline of any shape, seen from +Z: ears are cut off it until nothing is left.
pub fn cut_out(b: &mut Builder, pts: &[Vec2]) {
    let area = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    let turn: f32 = (0..pts.len()).map(|i| pts[i].perp_dot(pts[(i + 1) % pts.len()])).sum();
    let mut left: Vec<Vec2> = if turn < 0.0 { pts.iter().rev().copied().collect() } else { pts.to_vec() };
    while left.len() > 2 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let (p, q, r) = (left[(i + n - 1) % n], left[i], left[(i + 1) % n]);
            area(p, q, r) > 1e-9 && !left.iter().any(|x| *x != p && *x != q && *x != r && area(p, q, *x) >= 0.0 && area(q, r, *x) >= 0.0 && area(r, p, *x) >= 0.0)
        });
        let i = ear.unwrap_or(0);
        let v = |c: Vec2| Vec3::new(c.x, c.y, 0.0);
        if ear.is_some() {
            b.tri3(v(left[(i + n - 1) % n]), v(left[i]), v(left[(i + 1) % n]));
        }
        left.remove(i);
    }
}

/// A round spot on the plane one writes on.
pub fn dot(b: &mut Builder, c: Vec2, r: f32, corners: usize) {
    let pts: Vec<Vec3> = (0..corners).map(|i| { let a = i as f32 / corners as f32 * TAU; Vec3::new(c.x + a.cos() * r, c.y + a.sin() * r, 0.0) }).collect();
    b.facet(&pts, Vec3::Z);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_strokes() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:-!?/'&()+§".chars() {
            let s = strokes(c);
            assert!(!s.is_empty(), "no strokes for {c}");
            assert!(s.bytes().all(|x| x == b' ' || (b'0'..=b'6').contains(&x)), "{c} leaves the grid");
        }
    }

    #[test]
    fn a_cut_out_covers_what_it_should() {
        // An arrow: seven corners, two of them inwards.
        let p = [(0.0, -1.0), (2.0, -1.0), (2.0, -2.0), (4.0, 0.0), (2.0, 2.0), (2.0, 1.0), (0.0, 1.0)].map(|q| Vec2::new(q.0, q.1));
        let mut b = Builder::new();
        cut_out(&mut b, &p);
        let m = b.finish();
        let sum: f32 = m.idx.chunks(3).map(|t| { let q = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos)); (q[1] - q[0]).cross(q[2] - q[0]).z * 0.5 }).sum();
        assert!((sum - 8.0).abs() < 1e-3, "{sum}");
    }
}
