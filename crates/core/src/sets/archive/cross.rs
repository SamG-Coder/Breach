//! Where the streets end: the wall of the five drawers, with the way to the court through its middle.
//! Every drawer has a sign on it that can be told from eight metres away. The origin of the wall is the
//! middle of its foot, and it looks along +Z, down the middle street.

use super::parts::*;
use super::shelves::{self, storey};
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Half the width of the doorway, and how high it is in the middle and at its sides.
pub const DOOR: f32 = 2.2;
pub const DOOR_HIGH: f32 = 4.6;
const SPRING: f32 = 3.9;
/// Where the wall bends towards whoever stands before it, and where it meets the outer walls.
pub const BEND: f32 = 7.75;
pub const WING: Vec2 = Vec2::new(12.1, 4.3);
/// How far one of the great drawers comes out, half its width and its height.
pub const PULL: f32 = 1.2;
const FRONT: (f32, f32) = (1.50, 1.90);
/// The lower edge of a drawer over the floor it stands on, and of the one over the door.
const SHELF: f32 = 0.92;
const OVER: f32 = 5.12;
/// Half the width of the house a drawer lives in, how far it stands out of the wall, and how high the
/// opening in it reaches.
pub const HOUSE: (f32, f32) = (2.06, 0.50);
const HEAD: f32 = SHELF + FRONT.1 + 0.06;

/// The five drawers from left to right: the foot of the wall under each, and its yaw.
pub fn places() -> [(Vec3, f32); 5] {
    let d = (WING - Vec2::new(BEND, 0.0)).normalize();
    let wing = v((BEND + WING.x) * 0.5, 0.0, WING.y * 0.5);
    let yaw = (-d.y).atan2(d.x);
    [(v(-wing.x, 0.0, wing.z), -yaw), (v(-5.40, 0.0, 0.0), 0.0), (Vec3::ZERO, 0.0), (v(5.40, 0.0, 0.0), 0.0), (wing, yaw)]
}

/// Where a drawer rests when it is shut: the middle of its lower edge.
pub fn rest(i: usize) -> (Vec3, f32) {
    let (at, yaw) = places()[i];
    (at + Vec3::Y * if i == 2 { OVER } else { SHELF } + turn(yaw) * Vec3::Z * if i == 2 { 0.36 } else { HOUSE.1 }, yaw)
}

/// The head of the doorway over a place in it.
pub fn arch(x: f32) -> f32 {
    SPRING + (DOOR_HIGH - SPRING) * (1.0 - (x / DOOR).powi(2)).max(0.0).sqrt()
}

/// Plates that fill a field but leave its holes open.
pub fn pierced(b: &mut Builder, [x0, x1, y0, y1]: Field, holes: &[Field], z: f32) {
    let mut xs: Vec<f32> = holes.iter().flat_map(|h| [h[0], h[1]]).filter(|x| *x > x0 && *x < x1).chain([x0, x1]).collect();
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    for w in xs.windows(2) {
        let mid = (w[0] + w[1]) * 0.5;
        let mut over: Vec<[f32; 2]> = holes.iter().filter(|h| h[0] < mid && mid < h[1]).map(|h| [h[2], h[3]]).collect();
        over.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut y = y0;
        for h in over.into_iter().chain([[y1, y1]]) {
            if h[0] > y + 1e-3 {
                plate(b, [w[0], w[1], y, h[0].min(y1)], z);
            }
            y = y.max(h[1]);
        }
    }
}

/// A flat shape that is the same on both sides: half its width at every height, from below upwards.
fn mirrored(b: &mut Builder, outline: &[(f32, f32)], z: f32) {
    for w in outline.windows(2) {
        let ((a, y0), (c, y1)) = (w[0], w[1]);
        b.quad(v(-a, y0, z), v(a, y0, z), v(c, y1, z), v(-c, y1, z));
    }
}
fn stroke(b: &mut Builder, p: Vec2, q: Vec2, w: f32, z: f32) {
    let n = (q - p).normalize_or(Vec2::X).perp() * w * 0.5;
    b.quad((p - n).extend(z), (q - n).extend(z), (q + n).extend(z), (p + n).extend(z));
}

/// The signs: bell, folded page, lamp, footprint, torn edge. Ink on a round of cream enamel, 1.3 m
/// across, in a ring of brass.
fn emblem(b: &mut Builder, which: usize) {
    b.with(brass());
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.69, 0.0), (0.69, 0.055), (0.67, 0.070), (0.62, 0.070), (0.605, 0.045)], 28, true);
    b.pop();
    b.with(paper(2));
    round(b, v(0.0, 0.0, 0.046), 0.615, 28);
    b.with(paint(RED));
    hoop(b, v(0.0, 0.0, 0.050), 0.545, 0.565, 28);
    let (ink, z) = (paint(INK), 0.052);
    b.with(ink);
    match which {
        0 => {
            mirrored(b, &[(0.385, -0.27), (0.40, -0.22), (0.37, -0.17), (0.275, -0.07), (0.235, 0.08), (0.205, 0.20), (0.135, 0.295), (0.04, 0.325), (0.04, 0.36)], z);
            hoop(b, v(0.0, 0.395, z), 0.028, 0.062, 12);
            round(b, v(0.0, -0.325, z), 0.078, 12);
            b.with(brass().tint(1.1));
            stroke(b, Vec2::new(-0.285, -0.17), Vec2::new(-0.175, -0.02), 0.030, z + 0.004);
            stroke(b, Vec2::new(-0.170, 0.01), Vec2::new(-0.145, 0.17), 0.028, z + 0.004);
        }
        1 => {
            b.facet(&[v(-0.27, -0.38, z), v(0.27, -0.38, z), v(0.27, 0.16, z), v(0.05, 0.38, z), v(-0.27, 0.38, z)], Vec3::Z);
            b.with(brass().tint(1.15));
            b.tri3(v(0.05, 0.16, z + 0.006), v(0.27, 0.16, z + 0.006), v(0.05, 0.38, z + 0.006));
            b.with(paper(2));
            for i in 0..5 {
                let y = 0.05 - 0.085 * i as f32;
                plate(b, [-0.20, if i == 4 { 0.02 } else { 0.20 }, y, y + 0.026], z + 0.004);
            }
            plate(b, [-0.20, -0.02, 0.22, 0.25], z + 0.004);
        }
        2 => {
            hoop(b, v(0.0, 0.40, z), 0.030, 0.062, 12);
            mirrored(b, &[(0.215, 0.185), (0.215, 0.215), (0.075, 0.325), (0.045, 0.35)], z);
            mirrored(b, &[(0.05, -0.36), (0.05, -0.315), (0.15, -0.275), (0.15, -0.225), (0.125, -0.215), (0.19, 0.185)], z);
            b.with(Mat { emissive: 0.8, ..paint(AMBER) });
            mirrored(b, &[(0.095, -0.19), (0.152, 0.155)], z + 0.004);
            b.with(ink);
            plate(b, [-0.013, 0.013, -0.19, 0.155], z + 0.008);
            for (a, s) in [(0.42f32, 1.0f32), (0.0, 1.0), (-0.42, 1.0), (0.42, -1.0), (0.0, -1.0), (-0.42, -1.0)] {
                let d = Vec2::new(a.cos() * s, a.sin());
                let (p, q) = (d * 0.29 - Vec2::Y * 0.01, d * 0.43 - Vec2::Y * 0.01);
                stroke(b, p, q, 0.034, z);
            }
        }
        3 => {
            b.at(Vec3::ZERO, Quat::from_rotation_z(-0.20));
            let sole = [(-0.09f32, 0.07f32, -0.12f32), (-0.12, 0.085, -0.01), (-0.175, 0.115, 0.13), (-0.18, 0.135, 0.25), (-0.135, 0.13, 0.35), (-0.05, 0.075, 0.415)];
            let heel = [(-0.07f32, 0.06f32, -0.43f32), (-0.115, 0.10, -0.38), (-0.12, 0.105, -0.27), (-0.10, 0.085, -0.20)];
            for part in [&sole[..], &heel[..]] {
                for w in part.windows(2) {
                    b.quad(v(w[0].0, w[0].2, z), v(w[0].1, w[0].2, z), v(w[1].1, w[1].2, z), v(w[1].0, w[1].2, z));
                }
            }
            b.with(paper(2));
            for y in [0.10f32, 0.18, 0.26, -0.33] {
                plate(b, [-0.10, 0.065, y, y + 0.024], z + 0.004);
            }
            b.pop();
        }
        _ => {
            let tear = [0.02f32, 0.11, -0.01, 0.07, -0.07, 0.05, -0.02, 0.10, 0.03];
            for (up, lean) in [(false, 0.0f32), (true, 0.10)] {
                b.at(if up { v(0.02, 0.075, 0.0) } else { v(0.0, -0.035, 0.0) }, Quat::from_rotation_z(lean));
                b.with(ink);
                for i in 0..8 {
                    let (x0, x1) = (-0.30 + 0.075 * i as f32, -0.225 + 0.075 * i as f32);
                    if up {
                        b.quad(v(x0, tear[i], z), v(x1, tear[i + 1], z), v(x1, 0.33, z), v(x0, 0.33, z));
                    } else {
                        b.quad(v(x0, -0.36, z), v(x1, -0.36, z), v(x1, tear[i + 1], z), v(x0, tear[i], z));
                    }
                }
                b.with(paper(2));
                for y in if up { [0.17f32, 0.245] } else { [-0.27, -0.17] } {
                    plate(b, [-0.23, 0.23, y, y + 0.026], z + 0.004);
                }
                b.pop();
            }
            b.with(paint(RED));
            round(b, v(0.17, -0.27, z + 0.008), 0.065, 10);
        }
    }
}

/// One of the five, as it slides: a front with its sign, and behind it a box full of files. The origin is
/// the middle of its lower edge.
pub fn great_drawer(which: usize) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(60 + which as u64);
    let (w, h) = FRONT;
    b.with(lacquer(2));
    case(&mut b, v(-w + 0.06, 0.02, -PULL - 0.25), v(w - 0.06, 1.15, 0.0), "lrub");
    b.with(lacquer(3));
    plate(&mut b, [-w + 0.09, w - 0.09, 0.05, h - 0.03], -0.012);
    b.quad(v(-w + 0.08, 0.60, -0.01), v(w - 0.08, 0.60, -0.01), v(w - 0.08, 0.60, -PULL - 0.2), v(-w + 0.08, 0.60, -PULL - 0.2));
    let n = 15;
    for i in 0..n {
        let z = -0.10 - (PULL + 0.05) * i as f32 / n as f32;
        let (y, o) = (r.range(1.15, 1.50), r.s() * 0.03);
        b.with(paper(r.below(4)).tint(r.range(0.84, 1.0)));
        case(&mut b, v(-w + 0.14 + o, 0.55, z - 0.018), v(w - 0.14 + o, y, z), "ftb");
        b.with(ribbon(&mut r));
        let x = r.range(-1.15, 0.9);
        case(&mut b, v(x, y - 0.01, z - 0.016), v(x + 0.28, y + 0.08, z - 0.002), "ftb");
    }
    raised(&mut b, [-w, w, 0.0, h], -0.01, 0.075, 0.035, lacquer(1));
    b.with(lacquer(2));
    case(&mut b, v(-w, 0.0, -0.05), v(w, h, -0.01), "bltru");
    // A line of brass round the edge.
    b.with(brass());
    let (e, t) = (0.11, 0.028);
    for q in [[-w + e, w - e, e, e + t], [-w + e, w - e, h - e - t, h - e], [-w + e, -w + e + t, e, h - e], [w - e - t, w - e, e, h - e]] {
        plate(&mut b, q, 0.069);
    }
    b.push(Mat4::from_translation(v(0.0, h * 0.5, 0.062)) * Mat4::from_scale(Vec3::splat(1.22)));
    emblem(&mut b, which);
    b.pop();
    // Two rings to pull at. Nobody has ever needed both.
    for s in [-1.0f32, 1.0] {
        let c = v(s * 1.165, h * 0.5, 0.066);
        b.with(brass());
        round(&mut b, c + Vec3::Z * 0.030, 0.052, 10);
        b.at(c, Quat::from_rotation_x(PI * 0.5));
        b.lathe(&[(0.07, 0.0), (0.052, 0.030)], 10, true);
        b.pop();
        let ring: Vec<Vec3> = (0..=16).map(|i| i as f32 / 16.0 * TAU).map(|a| c + v(a.sin() * 0.105, -0.095 + a.cos() * 0.105, 0.038)).collect();
        b.tube(&ring, &[0.017; 17], 6, 1.0, Vec3::Z, false);
    }
    if which == 2 {
        // It hangs over the door, so it comes with a chain.
        let (x, foot) = (1.32, -(OVER - 1.42));
        b.with(brass());
        for i in 0..32 {
            let (y0, y1) = (foot * i as f32 / 32.0, foot * (i as f32 + 1.25) / 32.0);
            let flat = i % 2 == 0;
            let (a, c) = if flat { (0.024, 0.009) } else { (0.009, 0.024) };
            case(&mut b, v(x - a, y1, 0.05 - c), v(x + a, y0, 0.05 + c), "fblr");
        }
        let ring: Vec<Vec3> = (0..=14).map(|i| i as f32 / 14.0 * TAU).map(|a| v(x + a.sin() * 0.085, foot - 0.10 + a.cos() * 0.085, 0.05)).collect();
        b.tube(&ring, &[0.018; 15], 6, 1.0, Vec3::Z, false);
        b.with(paint(RED));
        b.at(v(x, foot - 0.42, 0.05), Quat::IDENTITY);
        b.lathe(&[(0.050, 0.0), (0.045, 0.16), (0.016, 0.20), (0.022, 0.24)], 8, true);
        b.pop();
    }
    b.finish()
}

/// The house a great drawer lives in, and the tongue of stone it comes out on, with rollers. Nobody can
/// stand where it goes.
fn housing(b: &mut Builder) {
    let (half, out) = HOUSE;
    let w = FRONT.0 + 0.04;
    // The hole it leaves.
    b.with(lacquer(3).tint(0.6));
    b.ao = 0.4;
    plate(b, [-w, w, SHELF - 0.1, HEAD], -PULL);
    b.quad(v(-w, SHELF - 0.1, out), v(-w, SHELF - 0.1, -PULL), v(-w, HEAD, -PULL), v(-w, HEAD, out));
    b.quad(v(w, SHELF - 0.1, -PULL), v(w, SHELF - 0.1, out), v(w, HEAD, out), v(w, HEAD, -PULL));
    b.quad(v(-w, HEAD, -PULL), v(w, HEAD, -PULL), v(w, HEAD, out), v(-w, HEAD, out));
    b.quad(v(-w, SHELF - 0.1, out), v(w, SHELF - 0.1, out), v(w, SHELF - 0.1, -PULL), v(-w, SHELF - 0.1, -PULL));
    b.ao = 1.0;
    b.with(stone(2));
    case(b, v(-half - 0.14, 0.0, 0.0), v(half + 0.14, 0.34, out + 0.14), "ftlr");
    b.with(lacquer(2));
    case(b, v(-w, 0.34, 0.0), v(w, SHELF - 0.04, out), "ft");
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-half, -w) } else { (w, half) };
        b.with(lacquer(1));
        case(b, v(x0, 0.34, 0.0), v(x1, HEAD + 0.08, out + 0.10), "flr");
        raised(b, [x0 + 0.08, x1 - 0.08, 0.92, HEAD - 0.32], out + 0.10, 0.028, 0.03, lacquer(1).tint(1.12));
        b.with(brass());
        for (y, t) in [(0.34f32, 0.26f32), (HEAD - 0.12, 0.16)] {
            case(b, v(x0 - 0.035, y, 0.0), v(x1 + 0.035, y + t, out + 0.145), "ftulr");
        }
    }
    // Two cornices with a frieze between them, and a low round pediment.
    let (y0, y1) = (HEAD + 0.08, HEAD + 0.86);
    b.with(lacquer(0));
    case(b, v(-half - 0.12, y0, 0.0), v(half + 0.12, y0 + 0.13, out + 0.24), "ftulr");
    b.with(lacquer(1));
    case(b, v(-half, y0 + 0.13, 0.0), v(half, y1, out + 0.08), "flr");
    b.with(brass());
    plate(b, [-half + 0.10, half - 0.10, y0 + 0.20, y0 + 0.23], out + 0.084);
    plate(b, [-half + 0.10, half - 0.10, y1 - 0.09, y1 - 0.06], out + 0.084);
    b.with(lacquer(0));
    case(b, v(-half - 0.20, y1, 0.0), v(half + 0.20, y1 + 0.15, out + 0.32), "ftulr");
    let (n, r, rise) = (12, half + 0.04, 0.72);
    let at = |i: i32, k: f32| { let a = PI - i as f32 / n as f32 * PI; Vec2::new(a.cos() * r * k, y1 + 0.15 + a.sin() * rise * k) };
    for i in 0..n {
        let (p, q, c) = (at(i, 1.0), at(i + 1, 1.0), Vec2::new(0.0, y1 + 0.15));
        b.with(lacquer(2));
        b.tri3(c.extend(out - 0.02), q.extend(out - 0.02), p.extend(out - 0.02));
        let (g, h) = (at(i, 0.86), at(i + 1, 0.86));
        b.with(lacquer(1));
        b.quad(g.extend(out + 0.10), h.extend(out + 0.10), q.extend(out + 0.10), p.extend(out + 0.10));
        b.with(lacquer(0));
        b.quad(p.extend(out + 0.10), q.extend(out + 0.10), q.extend(0.0), p.extend(0.0));
        b.with(lacquer(3));
        b.quad(h.extend(out + 0.10), g.extend(out + 0.10), g.extend(out - 0.02), h.extend(out - 0.02));
    }
    b.with(brass());
    round(b, v(0.0, y1 + 0.42, out + 0.04), 0.17, 14);
    for s in [-1.0f32, 1.0] {
        for (i, l) in [0.62f32, 0.86, 0.62].into_iter().enumerate() {
            let a = s * (0.55 + 0.42 * i as f32);
            let d = Vec2::new(a.sin(), a.cos());
            stroke(b, Vec2::new(0.0, y1 + 0.36) + d * 0.24, Vec2::new(0.0, y1 + 0.36) + d * Vec2::new(l * 1.1, 0.42), 0.045, out);
        }
    }
    b.at(v(0.0, y1 + 0.15 + rise, 0.24), Quat::IDENTITY);
    b.lathe(&[(0.09, -0.02), (0.06, 0.06), (0.17, 0.20), (0.17, 0.32), (0.05, 0.42), (0.0, 0.56)], 12, false);
    b.pop();
    // The tongue.
    let end = out + PULL + 0.16;
    b.with(stone(1));
    case(b, v(-1.22, 0.0, out), v(1.22, SHELF - 0.20, end), "ftlr");
    b.with(stone(0));
    case(b, v(-1.30, 0.0, out), v(1.30, 0.16, end + 0.08), "ftlr");
    raised(b, [-1.02, 1.02, 0.26, SHELF - 0.32], end, 0.03, 0.04, stone(2));
    for s in [-1.0f32, 1.0] {
        b.with(brass());
        let x = s * 1.12;
        case(b, v(x - 0.07, SHELF - 0.20, out), v(x + 0.07, SHELF - 0.05, end + 0.02), "ftlr");
    }
    for i in 0..6 {
        let z = out + 0.14 + 0.22 * i as f32;
        b.with(brass().tint(if i % 2 == 0 { 0.95 } else { 0.85 }));
        b.cylinder(v(-1.05, SHELF - 0.105, z), v(1.05, SHELF - 0.105, z), 0.078, 0.078, 10, false);
    }
}

/// The dial over the door. The hours he is open are green, the end of them is red, and the hand has been
/// standing just before it for as long as anybody can remember.
fn dial(b: &mut Builder, r: f32, lit: bool) {
    let glow = |k: f32, c: u32| if lit { Mat { emissive: k, ..paint(c) } } else { paint(c).tint(0.42) };
    b.with(stone(0));
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(r * 1.24, 0.0), (r * 1.24, 0.14), (r * 1.17, 0.22), (r * 1.05, 0.22), (r * 1.02, 0.10)], 36, true);
    b.with(brass());
    b.lathe(&[(r * 1.055, 0.215), (r * 1.055, 0.245), (r * 1.0, 0.245), (r * 0.985, 0.12)], 36, true);
    b.pop();
    b.with(glow(0.62, 0xffeccb));
    round(b, Vec3::Z * 0.11, r, 36);
    let at = |h: f32, k: f32| { let a = h / 12.0 * TAU; Vec2::new(a.sin(), a.cos()) * r * k };
    // From nine to a little after five.
    let n = 30;
    for i in 0..n {
        let (h, g) = (lerp(-3.0, 5.0, i as f32 / n as f32), lerp(-3.0, 5.0, (i + 1) as f32 / n as f32));
        b.with(glow(0.10, GREEN[1]));
        b.quad(at(h, 0.80).extend(0.115), at(g, 0.80).extend(0.115), at(g, 0.93).extend(0.115), at(h, 0.93).extend(0.115));
    }
    b.with(glow(0.5, 0xd8352c));
    b.quad(at(5.0, 0.74).extend(0.12), at(5.35, 0.74).extend(0.12), at(5.35, 0.97).extend(0.12), at(5.0, 0.97).extend(0.12));
    b.with(paint(INK));
    for h in 0..12 {
        let k = if h % 3 == 0 { (0.60, 0.050) } else { (0.67, 0.028) };
        stroke(b, at(h as f32, k.0), at(h as f32, 0.77), r * k.1, 0.118);
    }
    stroke(b, at(4.86, -0.16), at(4.86, 0.72), r * 0.045, 0.135);
    stroke(b, at(4.86, 0.44), at(4.86, 0.58), r * 0.12, 0.137);
    round(b, Vec3::Z * 0.140, r * 0.085, 14);
}

/// Where it hangs, and what is put over it when its light goes out.
pub const DIAL: Vec3 = Vec3::new(0.0, 10.9, 0.0);
pub fn dark_dial() -> Mesh {
    let mut b = Builder::new();
    b.at(Vec3::Z * 0.02, Quat::IDENTITY);
    dial(&mut b, 1.75, false);
    b.finish()
}

/// All of the wall that never moves.
pub fn wall(high: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(5);
    let door = [-DOOR, DOOR, 0.0, DOOR_HIGH];
    let hole = |x: f32| [x - FRONT.0 - 0.04, x + FRONT.0 + 0.04, SHELF - 0.1, HEAD];
    let nook = |x: f32| [x - 1.30, x + 1.30, 9.0, 13.8];
    let side = places()[3].0.x;
    let shelf = [-FRONT.0 - 0.04, FRONT.0 + 0.04, OVER - 0.03, OVER + FRONT.1 + 0.04];
    b.with(ashlar(1));
    pierced(&mut b, [-BEND, BEND, 0.0, high], &[door, hole(-side), hole(side), nook(-side), nook(side), shelf], 0.0);
    // The round head of the doorway.
    for i in 0..10 {
        let x = |i: i32| (i as f32 / 5.0 - 1.0) * DOOR;
        b.quad(v(x(i), arch(x(i)), 0.0), v(x(i + 1), arch(x(i + 1)), 0.0), v(x(i + 1), DOOR_HIGH, 0.0), v(x(i), DOOR_HIGH, 0.0));
    }
    // A step along the foot, a cornice over the drawers, another under the ceiling.
    let bands = [(0.0f32, 0.42f32, 0.14f32, 2usize), (7.42, 7.66, 0.24, 1), (7.66, 7.92, 0.42, 0), (14.6, 14.85, 0.20, 1), (14.85, 15.05, 0.34, 0)];
    for (y0, y1, out, k) in bands {
        for (x0, x1) in if y0 < 1.0 { vec![(-BEND, -DOOR - 0.55), (DOOR + 0.55, BEND)] } else { vec![(-BEND - 0.05, BEND + 0.05)] } {
            b.with(stone(k));
            case(&mut b, v(x0, y0, 0.0), v(x1, y1, out), "ftu");
        }
    }
    // Pillars beside the door, right up to the cornice.
    for s in [-1.0f32, 1.0] {
        let (c, w) = (s * (DOOR + 0.42), 0.42);
        b.with(stone(0).tint(0.94));
        case(&mut b, v(c - w, 0.0, 0.0), v(c + w, 7.42, 0.30), "flr");
        b.with(stone(1));
        case(&mut b, v(c - w - 0.08, 0.0, 0.0), v(c + w + 0.08, 0.62, 0.40), "ftlr");
        case(&mut b, v(c - w - 0.06, 6.96, 0.0), v(c + w + 0.06, 7.42, 0.38), "ftulr");
        b.with(brass());
        for (y, t) in [(0.62f32, 0.07f32), (6.86, 0.10)] {
            case(&mut b, v(c - w - 0.03, y, 0.0), v(c + w + 0.03, y + t, 0.34), "ftulr");
        }
    }
    // The door frame: a roll of pale stone and a line of brass.
    let line: Vec<Vec2> = [Vec2::new(-DOOR, 0.0), Vec2::new(-DOOR, SPRING)].into_iter().chain((1..12).map(|i| (i as f32 / 6.0 - 1.0) * DOOR).map(|x| Vec2::new(x, arch(x)))).chain([Vec2::new(DOOR, SPRING), Vec2::new(DOOR, 0.0)]).collect();
    for (o, w, z, m) in [(0.11f32, 0.24f32, 0.20f32, stone(0)), (0.27, 0.07, 0.24, brass())] {
        b.with(m);
        for k in 0..line.len() - 1 {
            let out = |p: Vec2| (p - Vec2::new(0.0, if p.y < SPRING { p.y } else { SPRING * 0.8 })).normalize_or(Vec2::Y);
            let (p, q) = (line[k], line[k + 1]);
            let (a, c) = (p + out(p) * o, q + out(q) * o);
            b.beam(a.extend(z * 0.5), c.extend(z * 0.5), z, w, (q - p).normalize_or(Vec2::Y).perp().extend(0.0), 0.0);
        }
    }
    // Five houses, four of them on the ground.
    for (i, (at, yaw)) in places().into_iter().enumerate() {
        if i != 2 {
            b.at(at, turn(yaw));
            housing(&mut b);
            b.pop();
        }
    }
    // The fifth stands on the lintel, between two panels of its own.
    b.with(lacquer(3).tint(0.6));
    b.ao = 0.4;
    plate(&mut b, shelf, -PULL);
    b.ao = 1.0;
    let (y0, y1, out) = (OVER - 0.13, OVER + FRONT.1 + 0.06, 0.34);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-DOOR, shelf[0]) } else { (shelf[1], DOOR) };
        b.with(lacquer(2));
        case(&mut b, v(x0, y0, 0.0), v(x1, y1, out), "flr");
        raised(&mut b, [x0 + 0.08, x1 - 0.08, y0 + 0.12, y1 - 0.12], out, 0.03, 0.03, lacquer(1));
        b.with(brass());
        let c = (x0 + x1) * 0.5;
        b.quad(v(c, y0 + 0.50, out + 0.035), v(c + 0.17, (y0 + y1) * 0.5, out + 0.035), v(c, y1 - 0.50, out + 0.035), v(c - 0.17, (y0 + y1) * 0.5, out + 0.035));
    }
    for (y, t, o) in [(y0 - 0.14, 0.14, 0.50f32), (y1, 0.13, 0.52)] {
        b.with(lacquer(0));
        case(&mut b, v(-DOOR - 0.06, y, 0.0), v(DOOR + 0.06, y + t, o), "ftulr");
        b.with(brass());
        plate(&mut b, [-DOOR - 0.06, DOOR + 0.06, y + 0.045, y + 0.075], o + 0.004);
    }
    // Above the cornice: the dial, and shelves nobody has a ladder for.
    b.at(DIAL, Quat::IDENTITY);
    dial(&mut b, 1.75, true);
    b.pop();
    let nooks = |b: &mut Builder, r: &mut Rng, x: f32| {
        let q = nook(x);
        storey(b, r, [q[0] - 0.05, q[1] + 0.05, q[2], q[3]], (3, 5), 1, false);
        for s in [-1.0f32, 1.0] {
            b.with(stone(0));
            let c = x + s * 1.42;
            case(b, v(c - 0.14, 8.6, 0.0), v(c + 0.14, 13.9, 0.22), "flr");
        }
        b.with(stone(0));
        case(b, v(x - 1.70, 8.62, 0.0), v(x + 1.70, 8.98, 0.34), "ftulr");
        case(b, v(x - 1.70, 13.8, 0.0), v(x + 1.70, 14.1, 0.34), "ftulr");
    };
    for x in [-side, side] {
        nooks(&mut b, &mut r, x);
    }
    // The wings.
    let long = (WING - Vec2::new(BEND, 0.0)).length();
    for i in [0usize, 4] {
        let (at, yaw) = places()[i];
        b.at(at, turn(yaw));
        let half = long * 0.5 + 0.12;
        b.with(ashlar(1));
        pierced(&mut b, [-half, half, 0.0, high], &[hole(0.0), nook(0.0)], 0.0);
        for (y0, y1, out, k) in bands {
            b.with(stone(k));
            case(&mut b, v(-half, y0, 0.0), v(half, y1, out), "ftu");
        }
        nooks(&mut b, &mut r, 0.0);
        b.pop();
    }
    b.finish()
}

/// A lattice that shuts the doorway. It goes up behind the lintel. The origin is the middle of its foot.
pub fn lattice() -> Mesh {
    let mut b = Builder::new();
    let (w, h) = (DOOR - 0.03, DOOR_HIGH - 0.02);
    b.with(brass());
    for i in -4..=4 {
        let x = i as f32 * w / 4.0;
        b.cylinder(v(x, 0.0, 0.0), v(x, h, 0.0), 0.030, 0.030, 7, false);
        b.at(v(x, 0.0, 0.0), Quat::IDENTITY);
        b.lathe(&[(0.0, 0.0), (0.05, 0.06), (0.03, 0.14)], 7, true);
        b.pop();
    }
    for y in [0.32f32, 1.45, 2.58, 3.71] {
        b.with(brass().tint(0.9));
        case(&mut b, v(-w, y - 0.045, -0.045), v(w, y + 0.045, 0.045), "fbtu");
    }
    b.with(lacquer(1));
    for i in -4..4 {
        let (x0, x1) = (i as f32 * w / 4.0, (i + 1) as f32 * w / 4.0);
        for y in [0.32f32, 1.45, 2.58] {
            b.beam(v(x0, y, 0.0), v(x1, y + 1.13, 0.0), 0.025, 0.030, Vec3::Z, 0.0);
            b.beam(v(x0, y + 1.13, 0.0), v(x1, y, 0.0), 0.025, 0.030, Vec3::Z, 0.0);
        }
    }
    // In case anybody wonders.
    b.with(brass());
    case(&mut b, v(-0.92, 1.80, 0.03), v(0.92, 2.34, 0.10), "fbtulr");
    b.with(paper(2));
    plate(&mut b, [-0.88, 0.88, 1.84, 2.30], 0.104);
    b.with(paint(RED));
    b.at(v(0.0, 2.07, 0.108), Quat::IDENTITY);
    write(&mut b, "CLOSED", 0.27);
    b.pop();
    b.finish()
}

/// A table to spread things out on, with its own lamp hanging over it from somewhere.
pub fn table(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    b.with(lacquer(0));
    b.cube(v(0.0, 0.92, 0.0), v(1.45, 0.045, 0.62), 0.015);
    b.with(cloth(0x7a2529));
    plate_up(&mut b, [-1.30, 1.30, -0.48, 0.48], 0.968);
    b.with(lacquer(1));
    b.cube(v(0.0, 0.76, 0.0), v(1.36, 0.11, 0.54), 0.01);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.with(lacquer(1));
        b.at(v(x * 1.24, 0.0, z * 0.44), Quat::IDENTITY);
        b.lathe(&[(0.07, 0.0), (0.05, 0.08), (0.04, 0.20), (0.085, 0.42), (0.05, 0.56), (0.075, 0.68)], 8, false);
        b.pop();
    }
    for (x, z, h) in [(-1.02f32, -0.10f32, 0.34f32), (-0.55, 0.14, 0.16), (0.98, 0.08, 0.24)] {
        let size = v(0.20, h, 0.27);
        shelves::bundle(&mut b, &mut r, v(x, 0.97, z), size);
    }
    // Somebody was in the middle of something.
    for (x, z, a) in [(0.12f32, 0.10f32, 0.10f32), (0.34, 0.02, -0.22), (0.24, 0.20, 0.35)] {
        b.at(v(x, 0.972 + 0.003 * a.abs(), z), turn(a) * Quat::from_rotation_x(-PI * 0.5));
        b.with(paper(2));
        plate(&mut b, [-0.15, 0.15, -0.21, 0.21], 0.0);
        b.with(paint(INK).tint(2.4));
        scribble(&mut b, &mut r, [-0.11, 0.11, -0.16, 0.15], 0.002, 8);
        b.pop();
    }
    b.with(paint(INK));
    b.at(v(0.60, 0.97, -0.20), Quat::IDENTITY);
    b.lathe(&[(0.06, 0.0), (0.065, 0.05), (0.03, 0.08), (0.035, 0.10), (0.0, 0.10)], 10, false);
    b.pop();
    b.finish()
}

/// A rectangle on a table or a floor: left, right, back and front.
pub fn plate_up(b: &mut Builder, [x0, x1, z0, z1]: Field, y: f32) {
    b.quad(v(x0, y, z1), v(x1, y, z1), v(x1, y, z0), v(x0, y, z0));
}

/// Lines of brass in the floor, from the middle of the cross to every drawer. `to` are their ends.
pub fn rays(to: &[Vec3]) -> Mesh {
    let mut b = Builder::new();
    b.at(Vec3::Y * 0.008, Quat::from_rotation_x(-PI * 0.5));
    b.with(stone(0));
    hoop(&mut b, Vec3::ZERO, 2.02, 2.42, 40);
    b.with(brass());
    hoop(&mut b, Vec3::Z * 0.002, 1.96, 2.02, 40);
    hoop(&mut b, Vec3::Z * 0.002, 2.42, 2.48, 40);
    b.pop();
    for q in to {
        let d = flat(*q).normalize_or(Vec3::NEG_Z);
        let (a, e, n) = (d * 2.45, flat(*q), d.cross(Vec3::Y));
        b.with(brass());
        let y = Vec3::Y * 0.009;
        b.quad(a - n * 0.03 + y, a + n * 0.03 + y, e + n * 0.03 + y, e - n * 0.03 + y);
    }
    b.finish()
}
