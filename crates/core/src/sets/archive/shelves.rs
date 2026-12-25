//! The streets: shelves fifteen metres high, cut into bays, and what leans on them, hangs from them
//! and leads from one to the next. A bay stands with its face on z = 0 and its middle on x = 0.

use super::parts::*;
use crate::math::*;
use crate::mesh::*;
use crate::scene::{Model, Part};
use glam::{Quat, Vec2, Vec3};

/// How wide a bay is, how high, how deep behind its face, and how far its foot stands out.
pub const BAY: f32 = 3.0;
pub const HIGH: f32 = 15.0;
pub const DEEP: f32 = 1.05;
pub const SILL: f32 = 0.25;
/// How much of its colour a shelf has left at the top.
pub const GLOOM: f32 = 0.50;
/// Height of the bridge everybody may use.
pub const BRIDGE: f32 = 7.0;

/// What a bay keeps at the height of the eyes. Above that it is paper, whatever the sign says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Pigeon holes.
    Holes,
    /// Small drawers, for what fits on a card.
    Cards,
    /// Two tall doors that have been shut for a while.
    Doors,
    /// Ledgers too heavy for anybody's arm.
    Ledgers,
}

/// What lies in one pigeon hole.
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    Stack,
    Rolls,
    Files,
    Books,
    Carton,
    Gone,
}

/// A bay, drawn three times: for whoever stands before it, for the next street, and for the far end.
pub fn bay(kind: Kind, seed: u64) -> Model {
    let lods = [15.0f32, 34.0, 420.0].into_iter().enumerate().map(|(level, far)| (Part::solid(dusk(drawn(kind, seed, level), 3.6, 14.0, GLOOM)), far)).collect();
    Model { name: "archive shelf", lods, impostor: 0.0, shell: false }
}

fn drawn(kind: Kind, seed: u64, level: usize) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed * 977 + 5);
    let h = BAY * 0.5;
    // The foot, and a cupboard as high as a table.
    b.with(stone(3));
    case(&mut b, v(-h, 0.0, 0.0), v(h, 0.20, SILL + 0.05), "ft");
    b.with(lacquer(3));
    plate(&mut b, [-h, h, 0.20, 1.17], SILL - 0.02);
    for j in 0..2 {
        for i in 0..3 {
            let (x, y) = (-1.40 + 0.94 * i as f32, 0.23 + 0.465 * j as f32);
            drawer(&mut b, &mut r, [x, x + 0.92, y, y + 0.45], SILL - 0.02, level);
        }
    }
    ledge(&mut b, h, 1.17, SILL + 0.07, 0.07, level);
    // Three storeys. The higher, the bigger the holes: from below they all look the same.
    let hole = |j: usize| Rng::new(seed * 131 + j as u64);
    match kind {
        Kind::Holes => storey(&mut b, &mut hole(0), [-h, h, 1.24, 3.94], (6, 6), level, true),
        Kind::Ledgers => storey(&mut b, &mut hole(3), [-h, h, 1.24, 3.94], (3, 4), level, true),
        Kind::Cards => {
            b.with(lacquer(3));
            plate(&mut b, [-h, h, 1.24, 3.94], 0.0);
            for j in 0..8 {
                for i in 0..5 {
                    let (x, y) = (-1.40 + 0.562 * i as f32, 1.27 + 0.332 * j as f32);
                    drawer(&mut b, &mut r, [x, x + 0.552, y, y + 0.322], 0.0, level);
                }
            }
        }
        Kind::Doors => doors(&mut b, &mut r, level),
    }
    storey(&mut b, &mut hole(1), [-h, h, 4.36, 8.70], (4, 7), level, false);
    storey(&mut b, &mut hole(2), [-h, h, 9.12, 13.92], (3, 6), level, false);
    // Friezes between them, the rail for the ladders, a crown.
    for (y0, y1, out) in [(3.94f32, 4.36f32, 0.10f32), (8.70, 9.12, 0.12), (13.92, 15.0, 0.16)] {
        b.with(lacquer(1));
        case(&mut b, v(-h, y0, -0.02), v(h, y1, out - 0.05), "f");
        ledge(&mut b, h, y0, out + 0.02, 0.055, level);
        ledge(&mut b, h, y1 - 0.06, out + 0.05, 0.06, level);
    }
    if level < 2 {
        b.with(brass());
        let y = 4.15;
        b.cylinder(v(-h, y, 0.17), v(h, y, 0.17), 0.022, 0.022, 6 - level as u32 * 2, false);
        case(&mut b, v(-0.03, y - 0.05, 0.05), v(0.03, y + 0.05, 0.17), "ftlru");
        // Where one is.
        b.with(brass());
        plate(&mut b, [-0.36, 0.36, 8.79, 9.03], 0.078);
        b.with(paper(0));
        plate(&mut b, [-0.33, 0.33, 8.82, 9.00], 0.082);
        b.with(paint(INK).tint(1.6));
        scribble(&mut b, &mut r, [-0.27, 0.27, 8.85, 8.97], 0.086, 1);
    }
    // Half a pilaster on either side; the neighbour brings the other half.
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-h, -h + 0.10) } else { (h - 0.10, h) };
        b.with(lacquer(1));
        case(&mut b, v(x0, 1.24, -0.05), v(x1, 13.92, 0.07), if s < 0.0 { "fr" } else { "fl" });
        b.with(lacquer(0));
        let x = if s < 0.0 { x1 - 0.022 } else { x0 };
        plate(&mut b, [x, x + 0.022, 1.24, 13.92], 0.073);
        if level < 2 {
            b.with(brass());
            for (y, t) in [(1.24f32, 0.16f32), (3.70, 0.10), (8.46, 0.10), (13.66, 0.12)] {
                case(&mut b, v(x0, y, 0.0), v(x1, y + t, 0.09), if s < 0.0 { "frtu" } else { "fltu" });
            }
        }
    }
    // Against the light from above: a row of battlements for clerks.
    for i in 0..if level < 2 { 5 } else { 3 } {
        let n = if level < 2 { 5.0 } else { 3.0 };
        let x = -h + (i as f32 + 0.5) * BAY / n;
        b.with(lacquer(1));
        case(&mut b, v(x - 0.16, 15.0, -0.12), v(x + 0.16, 15.34, 0.06), "ftlrb");
        b.with(brass());
        case(&mut b, v(x - 0.06, 15.34, -0.09), v(x + 0.06, 15.52, 0.03), "ftlrb");
    }
    b.finish()
}

/// A board that stands out: a light front, a shade below it.
fn ledge(b: &mut Builder, h: f32, y: f32, out: f32, t: f32, level: usize) {
    b.with(lacquer(0));
    case(b, v(-h, y, 0.0), v(h, y + t, out), if level < 2 { "ft" } else { "f" });
    b.with(lacquer(3));
    case(b, v(-h, y, 0.0), v(h, y + t, out), "u");
}

/// Pigeon holes in the field, so many side by side and one above the other. `low`: one can look
/// down into them.
pub fn storey(b: &mut Builder, r: &mut Rng, [x0, x1, y0, y1]: Field, (cols, rows): (usize, usize), level: usize, low: bool) {
    let (x0, x1) = (x0 + 0.10, x1 - 0.10);
    let (w, h) = ((x1 - x0) / cols as f32, (y1 - y0) / rows as f32);
    let t = 0.018 + 0.006 * w;
    let back = [-DEEP * 0.55, -0.34, -0.10][level];
    b.with(lacquer(3).tint(0.8));
    b.ao = 0.35;
    plate(b, [x0, x1, y0, y1], back);
    // Lined on all sides, or one would see the light behind the walls.
    b.quad(v(x0, y0, 0.0), v(x0, y0, back), v(x0, y1, back), v(x0, y1, 0.0));
    b.quad(v(x1, y0, back), v(x1, y0, 0.0), v(x1, y1, 0.0), v(x1, y1, back));
    b.quad(v(x0, y0, 0.0), v(x1, y0, 0.0), v(x1, y0, back), v(x0, y0, back));
    b.quad(v(x0, y1, back), v(x1, y1, back), v(x1, y1, 0.0), v(x0, y1, 0.0));
    if level < 2 {
        for i in 0..=cols {
            let x = x0 + w * i as f32;
            b.ao = 1.0;
            b.with(lacquer(1));
            plate(b, [x - t, x + t, y0, y1], 0.0);
            if level == 0 {
                b.with(lacquer(2));
                b.ao = 0.55;
                case(b, v(x - t, y0, -0.5), v(x + t, y1, 0.0), "lr");
            }
        }
        for j in 0..rows {
            let y = y0 + h * j as f32;
            let low = low || y < 2.2;
            b.ao = 1.0;
            b.with(lacquer(0));
            plate(b, [x0, x1, y - t, y + t], 0.004);
            b.with(lacquer(2));
            b.ao = if low { 0.8 } else { 0.5 };
            case(b, v(x0, y - t, -0.5), v(x1, y + t, 0.004), if low { "tu" } else { "u" });
        }
    }
    b.ao = 1.0;
    // Things of a kind lie side by side, until somebody was in a hurry.
    let draw = |r: &mut Rng| [Fill::Stack, Fill::Stack, Fill::Stack, Fill::Rolls, Fill::Files, Fill::Books, Fill::Carton, Fill::Stack][r.below(8)];
    let mut what = draw(r);
    for j in 0..rows {
        for i in 0..cols {
            if r.chance(0.42) {
                what = draw(r);
            }
            let q = [x0 + w * i as f32 + t, x0 + w * (i + 1) as f32 - t, y0 + h * j as f32 + t, y0 + h * (j + 1) as f32 - t];
            let one = &mut Rng::new(r.next_u64());
            let here = if one.chance(0.06) { Fill::Gone } else { what };
            fill(b, one, here, q, level, low || q[3] < 2.0);
        }
    }
}

fn fill(b: &mut Builder, r: &mut Rng, what: Fill, [x0, x1, y0, y1]: Field, level: usize, low: bool) {
    let (w, h, mid) = (x1 - x0, y1 - y0, (x0 + x1) * 0.5);
    let top = if low { "ft" } else { "f" };
    let shade = r.range(0.80, 1.0);
    match what {
        // A bundle: a few hundred sheets, a ribbon round them and wax on the knot.
        Fill::Stack => {
            let c = paper(r.below(4)).tint(shade);
            let (full, half, z) = (h * r.range(0.50, 0.90), w * r.range(0.36, 0.46), -r.range(0.03, 0.10));
            let mid = mid + r.s() * (w * 0.5 - half) * 0.8;
            let rx = mid + r.s() * half * 0.35;
            let band = (half * 0.14).max(0.022);
            if level > 0 {
                b.with(c);
                case(b, v(mid - half, y0, z - 0.3), v(mid + half, y0 + full, z), if level == 1 { top } else { "f" });
                b.with(ribbon(r));
                plate(b, [rx - band, rx + band, y0, y0 + full], z + 0.006);
                if level == 1 {
                    b.with(paint(WAX));
                    round(b, v(rx, y0 + full * 0.55, z + 0.012), band * 1.9, 5);
                }
                return;
            }
            let n = 2 + r.below(2);
            let mut y = y0;
            for _ in 0..n {
                let (t, o, d) = (full / n as f32 * r.range(0.85, 1.12), r.s() * half * 0.07, r.f() * 0.035);
                b.with(c.tint(r.range(0.90, 1.06)));
                case(b, v(mid - half + o, y, z - 0.4), v(mid + half + o, y + t, z - d), if low { "ftlr" } else { "flr" });
                b.with(c.tint(0.70));
                for k in 0..2 {
                    let e = y + t * (0.22 + 0.46 * k as f32 + 0.1 * r.f());
                    let (a, c) = (r.range(-0.98, -0.3), r.range(0.3, 0.98));
                    plate(b, [mid + o + half * a, mid + o + half * c, e, e + 0.0055 + 0.004 * w], z - d + 0.002);
                }
                y += t;
            }
            let m = ribbon(r);
            b.with(m);
            case(b, v(rx - band, y0, z - 0.4), v(rx + band, y + 0.004, z + 0.006), top);
            b.with(m.tint(0.72));
            let (sy, l) = (y0 + (y - y0) * r.range(0.45, 0.65), h * 0.26);
            for s in [-1.0f32, 1.0] {
                let e = v(rx + s * band * r.range(0.7, 2.2), sy - l * r.range(0.7, 1.1), z + 0.010);
                b.quad(e, e + v(band * 1.1, 0.0, 0.0), v(rx + band * 0.5, sy, z + 0.012), v(rx - band * 0.5, sy, z + 0.012));
            }
            seal(b, r, v(rx, sy, z + 0.012), band * 1.75);
        }
        // Rolls, piled the way pipes are.
        Fill::Rolls => {
            if level == 2 {
                b.with(paper(1).tint(0.62 * shade));
                return plate(b, [x0 + w * 0.06, x1 - w * 0.06, y0, y0 + h * 0.72], -0.06);
            }
            let n = 3;
            let s = (w * 0.96 / (2.0 * n as f32)).min(h * 0.96 / 5.5);
            let c = paper(r.below(4));
            let tie = ribbon(r);
            for j in 0..n {
                for i in 0..n - j {
                    if j == n - 1 && r.chance(0.4) {
                        continue;
                    }
                    let at = v(mid + (i as f32 * 2.0 - (n - 1 - j) as f32) * s, y0 + s + j as f32 * s * 1.74, -r.range(0.01, 0.09));
                    let m = c.tint(shade * r.range(0.86, 1.05));
                    b.with(m);
                    if level == 0 {
                        b.with(m.tint(0.80));
                        b.cylinder(at - Vec3::Z * 0.32, at, s * 0.96, s * 0.96, 8, false);
                        b.with(m);
                    }
                    round(b, at, s * 0.97, if level == 0 { 8 } else { 6 });
                    b.with(m.tint(0.55));
                    round(b, at + Vec3::Z * 0.004, s * 0.66, if level == 0 { 7 } else { 4 });
                    if level == 0 {
                        b.with(m.tint(0.94));
                        round(b, at + Vec3::Z * 0.008, s * 0.48, 6);
                        b.with(if r.chance(0.3) { tie } else { m.tint(0.30) });
                        round(b, at + Vec3::Z * 0.012, s * 0.20, 5);
                    }
                }
            }
        }
        // Files, upright, with a coloured rider each.
        Fill::Files | Fill::Books => {
            let books = what == Fill::Books;
            if level == 2 {
                b.with(if books { binding(r) } else { paper(1) }.tint(shade));
                return plate(b, [x0 + w * 0.04, x1 - w * 0.12, y0, y0 + h * 0.78], -0.06);
            }
            let n = if level == 0 { if books { 6 } else { 9 } } else { 4 };
            let mut x = x0 + w * 0.02;
            let c = if books { binding(r) } else { paper(r.below(4)) };
            for _ in 0..n {
                let t = w / n as f32 * r.range(0.70, 1.02);
                if x + t > x1 {
                    break;
                }
                let up = h * r.range(0.66, 0.92);
                let z = -r.range(0.03, 0.09);
                b.with(if books && r.chance(0.4) { binding(r) } else { c }.tint(shade * r.range(0.86, 1.10)));
                case(b, v(x, y0, z - 0.3), v(x + t * 0.94, y0 + up, z), top);
                if level == 0 {
                    if books {
                        b.with(brass());
                        for k in [0.16f32, 0.78] {
                            plate(b, [x, x + t * 0.94, y0 + up * k, y0 + up * k + 0.010], z + 0.003);
                        }
                    } else {
                        b.with(ribbon(r));
                        let k = r.range(0.55, 0.85);
                        plate(b, [x + t * 0.14, x + t * 0.80, y0 + up * k, y0 + up * (k + 0.12)], z + 0.004);
                    }
                }
                x += t;
            }
        }
        // A box. Somebody meant to sort it.
        Fill::Carton => {
            let c = binding(r).tint(shade);
            let q = [x0 + w * 0.05, x1 - w * 0.05, y0, y0 + h * r.range(0.62, 0.88)];
            b.with(c);
            case(b, v(q[0], q[2], -0.4), v(q[1], q[3], -0.05), top);
            if level == 0 {
                b.with(c.tint(1.4));
                plate(b, [q[0], q[1], q[3] - h * 0.16, q[3]], -0.044);
                b.with(brass());
                plate(b, [mid - w * 0.19, mid + w * 0.19, y0 + h * 0.20, y0 + h * 0.42], -0.044);
            }
            b.with(paper(0));
            plate(b, [mid - w * 0.16, mid + w * 0.16, y0 + h * 0.225, y0 + h * 0.395], -0.040);
        }
        // Lent. A red card says since when.
        Fill::Gone => {
            if level < 2 {
                b.with(paint(RED));
                let (a, k) = (mid + r.s() * w * 0.2, w * 0.13);
                b.quad(v(a - k, y0, -0.10), v(a + k, y0, -0.10), v(a + k * 0.8, y0 + h * 0.42, -0.16), v(a - k * 1.2, y0 + h * 0.42, -0.16));
            }
        }
    }
}

/// Two tall doors with a lattice in the upper half and paper pressed against it from behind.
fn doors(b: &mut Builder, r: &mut Rng, level: usize) {
    b.with(lacquer(3));
    plate(b, [-1.4, 1.4, 1.24, 3.94], 0.0);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-1.38, -0.015) } else { (0.015, 1.38) };
        let m = lacquer(1).tint(r.range(0.94, 1.06));
        if level > 1 {
            b.with(m);
            plate(b, [x0, x1, 1.27, 3.91], 0.02);
            continue;
        }
        raised(b, [x0, x1, 1.27, 3.91], 0.0, 0.040, 0.02, m);
        raised(b, [x0 + 0.13, x1 - 0.13, 1.40, 2.16], 0.040, 0.022, 0.05, lacquer(1).tint(0.86));
        // The lattice.
        let q = [x0 + 0.13, x1 - 0.13, 2.30, 3.78];
        b.with(paper(1).tint(0.42));
        plate(b, q, 0.043);
        b.with(brass());
        if level == 0 {
            for i in -3..8 {
                for up in [-1.0f32, 1.0] {
                    // From one edge to the other, wherever a slanted line happens to meet them.
                    let c = q[0] + 0.21 * i as f32;
                    let y = |x: f32| if up > 0.0 { q[2] + (x - c) * 1.25 } else { q[3] - (x - c) * 1.25 };
                    let at = |y1: f32| if up > 0.0 { c + (y1 - q[2]) / 1.25 } else { c + (q[3] - y1) / 1.25 };
                    let (a, e) = (c.max(q[0]), at(if up > 0.0 { q[3] } else { q[2] }).min(q[1]));
                    if e - a > 0.05 {
                        b.beam(v(a, y(a), 0.050), v(e, y(e), 0.050), 0.014, 0.012, Vec3::Z, 0.0);
                    }
                }
            }
        }
        for q in [[q[0] - 0.02, q[1] + 0.02, q[2] - 0.03, q[2]], [q[0] - 0.02, q[1] + 0.02, q[3], q[3] + 0.03], [q[0] - 0.03, q[0], q[2], q[3]], [q[1], q[1] + 0.03, q[2], q[3]]] {
            plate(b, q, 0.054);
        }
        let k = if s < 0.0 { x1 - 0.065 } else { x0 + 0.065 };
        raised(b, [k - 0.022, k + 0.022, 2.10, 2.42], 0.040, 0.035, 0.012, brass());
    }
}

/// The end of a double row, 2.6 m wide, like the narrow side of a house: a sign in the light of its
/// lamp, and above it an awful lot of panelling.
pub fn row_end(sign: &'static str, seed: u64) -> Model {
    let lods = [22.0f32, 420.0].into_iter().enumerate().map(|(level, far)| (Part::solid(dusk(end_drawn(sign, seed, level), 5.2, 14.0, GLOOM)), far)).collect();
    Model { name: "archive row end", lods, impostor: 0.0, shell: false }
}

/// How far the end of a row stands out before its last bay.
pub const CAP: f32 = 0.16;

fn end_drawn(sign: &str, seed: u64, level: usize) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let h = 1.3;
    b.with(stone(3));
    case(&mut b, v(-h - 0.05, 0.0, -0.3), v(h + 0.05, 0.20, 0.06), "ftlr");
    b.with(lacquer(2));
    case(&mut b, v(-h, 0.20, -CAP), v(h, HIGH, 0.0), "ftlr");
    // Corner posts, all the way up.
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-h - 0.03, -h + 0.17) } else { (h - 0.17, h + 0.03) };
        b.with(lacquer(1));
        case(&mut b, v(x0, 0.20, -CAP), v(x1, HIGH, 0.06), "flr");
        b.with(lacquer(0));
        let x = if s < 0.0 { x1 - 0.025 } else { x0 };
        plate(&mut b, [x, x + 0.025, 0.20, HIGH], 0.064);
        b.with(brass());
        for (y, t) in [(0.20f32, 0.22f32), (3.72, 0.12), (8.5, 0.12), (13.7, 0.14)] {
            case(&mut b, v(x0 - 0.02, y, -CAP), v(x1 + 0.02, y + t, 0.085), "ftulr");
        }
    }
    // Small drawers below, for whoever wants to know where to look.
    let n = (3, 2);
    for j in 0..n.1 {
        for i in 0..n.0 {
            let (x, y) = (-1.10 + 0.735 * i as f32, 0.30 + 0.41 * j as f32);
            drawer(&mut b, &mut r, [x, x + 0.73, y, y + 0.40], 0.0, level);
        }
    }
    ledge_at(&mut b, h + 0.05, 1.17, 0.17, 0.07);
    raised(&mut b, [-1.10, 1.10, 1.36, 3.30], 0.0, 0.03, 0.05, lacquer(1).tint(0.92));
    if level == 0 {
        // The order of the day, by somebody who has left since.
        for (x, y, w, h, t) in [(-0.62f32, 2.55f32, 0.21f32, 0.29f32, 0.03f32), (-0.10, 2.44, 0.17, 0.23, -0.05), (0.50, 2.58, 0.26, 0.19, 0.02), (0.36, 2.02, 0.15, 0.20, -0.03)] {
            b.at(v(x, y, 0.034), Quat::from_rotation_z(t));
            b.with(paper(r.below(4)).tint(0.92));
            plate(&mut b, [-w, w, -h, h], 0.0);
            b.with(paint(INK).tint(2.6));
            scribble(&mut b, &mut r, [-w * 0.8, w * 0.8, -h * 0.75, h * 0.55], 0.003, 5);
            b.with(brass());
            round(&mut b, v(0.0, h * 0.86, 0.006), 0.014, 6);
            b.pop();
        }
    }
    ledge_at(&mut b, h + 0.05, 3.42, 0.16, 0.08);
    // The sign: cream enamel in a frame of brass.
    let w = width(sign) * 0.30 * 0.5 + 0.16;
    let y = 4.42;
    b.with(brass());
    case(&mut b, v(-w - 0.035, y - 0.285, 0.0), v(w + 0.035, y + 0.285, 0.075), "ftulr");
    b.with(paper(2));
    plate(&mut b, [-w, w, y - 0.25, y + 0.25], 0.079);
    b.with(paint(RED));
    for e in [y - 0.215, y + 0.195] {
        plate(&mut b, [-w + 0.05, w - 0.05, e, e + 0.02], 0.082);
    }
    b.with(paint(INK));
    b.at(v(0.0, y, 0.084), Quat::IDENTITY);
    write(&mut b, sign, 0.27);
    b.pop();
    // Two storeys of panels with a drop of brass between them.
    for (y0, y1) in [(5.0f32, 8.36f32), (8.80, 13.5)] {
        ledge_at(&mut b, h + 0.05, y0 - 0.12, 0.14, 0.07);
        let m = lacquer(1).tint(0.95);
        let mid = (y0 + y1) * 0.5;
        raised(&mut b, [-1.06, 1.06, y0 + 0.16, y1 - 0.10], 0.0, 0.035, 0.05, m);
        raised(&mut b, [-0.78, 0.78, y0 + 0.44, y1 - 0.38], 0.035, 0.02, 0.05, lacquer(1).tint(1.12));
        b.with(brass());
        b.quad(v(0.0, mid - 0.55, 0.06), v(0.30, mid, 0.06), v(0.0, mid + 0.55, 0.06), v(-0.30, mid, 0.06));
        b.with(lacquer(3));
        b.quad(v(0.0, mid - 0.40, 0.065), v(0.21, mid, 0.065), v(0.0, mid + 0.40, 0.065), v(-0.21, mid, 0.065));
    }
    // A gable, because a street without gables is a corridor.
    ledge_at(&mut b, h + 0.10, 13.9, 0.24, 0.12);
    ledge_at(&mut b, h + 0.16, 14.9, 0.30, 0.14);
    let roof = [Vec2::new(-h - 0.1, 15.04), Vec2::new(h + 0.1, 15.04), Vec2::new(0.52, 15.62), Vec2::new(0.0, 16.30), Vec2::new(-0.52, 15.62)];
    b.with(lacquer(1));
    b.prism(&roof, -CAP, 0.12);
    b.with(brass());
    round(&mut b, v(0.0, 15.52, 0.125), 0.24, 12);
    b.with(paper(0));
    round(&mut b, v(0.0, 15.52, 0.130), 0.18, 12);
    b.at(v(0.0, 16.26, -0.02), Quat::IDENTITY);
    b.with(brass());
    b.lathe(&[(0.05, 0.0), (0.03, 0.10), (0.11, 0.20), (0.11, 0.28), (0.03, 0.38), (0.0, 0.62)], 8, false);
    b.pop();
    b.finish()
}

fn ledge_at(b: &mut Builder, h: f32, y: f32, out: f32, t: f32) {
    b.with(lacquer(0));
    case(b, v(-h, y, -CAP), v(h, y + t, out), "ftlr");
    b.with(lacquer(3));
    case(b, v(-h, y, -CAP), v(h, y + t, out), "u");
}

// ---------------------------------------------------------------- Lamps

/// Where the light sits, seen from where the bracket is screwed on.
pub const BULB: Vec3 = Vec3::new(0.0, -0.34, 0.78);

/// The glass, a pear hanging by its stalk, `k` times as big and with a little to spare: nearly white where
/// the light sits in it, amber above. Unless it is `lit` it is only glass.
pub fn pear(b: &mut Builder, more: f32, k: f32, lit: bool) {
    let at = |r: f32, y: f32| (r * k + more, y * k + if y < -0.1 { -more } else { more });
    let drop = [(0.0, -0.215 * k - more), at(0.075, -0.20), at(0.135, -0.14), at(0.158, -0.05), at(0.150, 0.01), at(0.125, 0.07), at(0.085, 0.13), at(0.062, 0.20)];
    for (part, c, e) in [(&drop[..4], 0xffedbeu32, 3.4f32), (&drop[3..6], 0xffd070, 2.8), (&drop[5..], 0xffa93c, 2.2)] {
        b.with(if lit { Mat { emissive: e, ..paint(c) } } else { Mat { rough: 0.2, ..paint(0x39424a) } });
        b.lathe(part, 14, false);
    }
}

/// A lamp on its bracket: brass arm, a hat of green enamel, and a pear of amber glass.
pub fn lamp() -> Mesh {
    let mut b = Builder::new();
    b.with(brass());
    round(&mut b, v(0.0, 0.0, 0.035), 0.13, 12);
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.13, 0.0), (0.13, 0.035)], 12, true);
    b.pop();
    let arm: Vec<Vec3> = [v(0.0, 0.0, 0.02), v(0.0, 0.10, 0.16), v(0.0, 0.32, 0.34), v(0.0, 0.42, 0.58), v(0.0, 0.32, 0.76), v(0.0, 0.10, 0.78)].to_vec();
    let line: Vec<Vec3> = (0..=14).map(|i| curve(&arm, i as f32 / 14.0)).collect();
    b.with(bronze());
    b.tube(&line, &[0.020; 15], 7, 1.0, Vec3::X, true);
    // A curl under the arm, which holds nothing.
    let curl: Vec<Vec3> = (0..=12).map(|i| i as f32 / 12.0).map(|t| { let (a, q) = (t * 7.2 + 2.4, 0.15 * (1.0 - 0.80 * t)); v(0.0, 0.06 + a.sin() * q, 0.32 + a.cos() * q) }).collect();
    b.tube(&curl, &[0.012; 13], 5, 1.0, Vec3::X, true);
    b.at(BULB, Quat::IDENTITY);
    b.with(bronze());
    b.lathe(&[(0.075, 0.18), (0.085, 0.21), (0.060, 0.27), (0.030, 0.33), (0.020, 0.46)], 10, false);
    b.lathe(&[(0.0, -0.275), (0.022, -0.26), (0.012, -0.235), (0.040, -0.215), (0.030, -0.20)], 8, false);
    b.with(Mat { rough: 0.25, ..lacquer(1).tint(1.15) });
    b.lathe(&[(0.36, 0.115), (0.345, 0.135), (0.20, 0.235), (0.085, 0.275), (0.0, 0.28)], 18, false);
    // The inside of the hat has the light all to itself.
    b.with(Mat { emissive: 0.75, ..paint(0xffd38a) });
    b.lathe(&[(0.0, 0.262), (0.085, 0.258), (0.20, 0.218), (0.36, 0.115)], 18, false);
    b.with(bronze());
    b.lathe(&[(0.352, 0.100), (0.366, 0.107), (0.366, 0.120), (0.352, 0.127)], 18, true);
    pear(&mut b, 0.0, 1.0, true);
    b.pop();
    b.finish()
}

/// What stands in the world cannot be changed any more. So a lamp that burns low, or not at all, gets a
/// second glass over the first, a hair bigger. The origin is its light; `hat` is the inside of its shade.
pub fn cover(lit: bool, k: f32, hat: &[(f32, f32)]) -> Mesh {
    let mut b = Builder::new();
    pear(&mut b, 0.006 * k, k, lit);
    b.with(if lit { Mat { emissive: 0.75, ..paint(0xffd38a) } } else { paint(0x55645f) });
    b.lathe(hat, 18, false);
    b.finish()
}
pub fn lamp_cover(lit: bool) -> Mesh {
    cover(lit, 1.0, &[(0.0, 0.257), (0.085, 0.253), (0.20, 0.213), (0.350, 0.113)])
}

// ---------------------------------------------------------------- Ladders, bridges, trolleys

/// A ladder on wheels, `h` high where it hooks onto its rail. It leans against z = 0; its foot stands
/// at z = `out`.
pub fn ladder(h: f32, out: f32) -> Mesh {
    let mut b = Builder::new();
    let up = v(0.0, h, -out).normalize();
    let foot = |x: f32| v(x, 0.10, out);
    let len = (h - 0.10) / up.y;
    for s in [-1.0f32, 1.0] {
        b.with(lacquer(0).tint(0.86));
        b.beam(foot(s * 0.27), foot(s * 0.27) + up * len, 0.050, 0.085, Vec3::Z, 0.008);
        b.with(brass());
        // Wheel below, hook above.
        b.at(v(s * 0.27, 0.10, out), Quat::from_rotation_z(PI * 0.5));
        b.lathe(&[(0.0, -0.022), (0.095, -0.022), (0.10, 0.0), (0.095, 0.022), (0.0, 0.022)], 12, true);
        b.pop();
        let t = foot(s * 0.27) + up * len;
        b.tube(&[t, t + v(0.0, 0.12, -0.02), t + v(0.0, 0.14, -0.10), t + v(0.0, 0.03, -0.14)], &[0.017; 4], 6, 1.0, Vec3::X, true);
        for k in [0.12f32, 0.5, 0.88] {
            let p = foot(s * 0.27) + up * len * k;
            b.beam(p - up * 0.05, p + up * 0.05, 0.060, 0.095, Vec3::Z, 0.006);
        }
    }
    let n = (len / 0.31) as i32;
    for i in 1..n {
        let p = foot(0.0) + up * (len * i as f32 / n as f32);
        b.with(lacquer(0).tint(if i % 2 == 0 { 1.05 } else { 0.95 }));
        b.beam(p - Vec3::X * 0.26, p + Vec3::X * 0.26, 0.030, 0.075, Vec3::Y, 0.0);
    }
    b.finish()
}

/// A bridge between two rows: `span` long along X, `w` wide, its deck at y = 0. `gaps`: where along
/// X the railing is open, on the side of +Z (`true`) or of −Z.
pub fn bridge(span: f32, w: f32, arches: &[(f32, f32)], gaps: &[(f32, bool)], words: [&str; 2]) -> Mesh {
    let mut b = Builder::new();
    let (h, d) = (span * 0.5, w * 0.5);
    let n = (span / 0.34).round() as i32;
    for i in 0..n {
        let x = -h + (i as f32 + 0.5) * span / n as f32;
        b.with(lacquer(2).tint(if i % 2 == 0 { 1.25 } else { 1.08 }));
        case(&mut b, v(x - span / n as f32 * 0.48, -0.07, -d), v(x + span / n as f32 * 0.48, 0.0, d), "tufb");
    }
    for front in [true, false] {
        let s = if front { 1.0f32 } else { -1.0 };
        // Seen from its own side, left is always left.
        b.at(v(0.0, 0.0, s * d), turn(if front { 0.0 } else { PI }));
        for &(a, e) in arches {
            // A girder that is deep where it rests and thin where one passes under it.
            let (a, e) = if front { (a, e) } else { (-e, -a) };
            let (mid, half) = ((a + e) * 0.5, (e - a) * 0.5);
            let low = |t: f32| -0.24 - 0.86 * (1.0 - (1.0 - t * t).max(0.0).sqrt());
            let m = 10;
            for i in 0..m {
                let t = |i: i32| i as f32 / m as f32 * 2.0 - 1.0;
                let (t0, t1) = (t(i), t(i + 1));
                let (x0, x1) = (mid + half * t0, mid + half * t1);
                b.with(lacquer(1));
                b.quad(v(x0, low(t0), 0.05), v(x1, low(t1), 0.05), v(x1, 0.03, 0.05), v(x0, 0.03, 0.05));
                b.quad(v(x1, low(t1), -0.05), v(x0, low(t0), -0.05), v(x0, 0.03, -0.05), v(x1, 0.03, -0.05));
                b.with(brass());
                b.quad(v(x0, low(t0), -0.05), v(x1, low(t1), -0.05), v(x1, low(t1), 0.07), v(x0, low(t0), 0.07));
                b.quad(v(x0, low(t0), 0.07), v(x1, low(t1), 0.07), v(x1, low(t1) + 0.045, 0.07), v(x0, low(t0) + 0.045, 0.07));
            }
        }
        b.with(lacquer(0));
        case(&mut b, v(-h, -0.02, -0.06), v(h, 0.05, 0.08), "ftub");
        // The railing.
        let posts = (span / 1.1).round() as i32;
        let open = |x: f32| gaps.iter().any(|g| g.1 == front && (x * s - g.0).abs() < 0.62);
        let at = |i: i32| -h + span * i as f32 / posts as f32;
        for i in 0..=posts {
            let x = at(i);
            if open(x) && i > 0 && i < posts {
                continue;
            }
            b.with(lacquer(1));
            case(&mut b, v(x - 0.035, 0.05, -0.035), v(x + 0.035, 1.0, 0.035), "fblr");
            b.with(brass());
            case(&mut b, v(x - 0.05, 1.05, -0.05), v(x + 0.05, 1.13, 0.05), "fblrt");
            if i == posts || open(at(i + 1)) && i + 1 < posts || open((x + at(i + 1)) * 0.5) {
                continue;
            }
            let e = at(i + 1);
            b.with(brass());
            b.beam(v(x, 1.02, 0.0), v(e, 1.02, 0.0), 0.055, 0.045, Vec3::Y, 0.0);
            b.with(lacquer(0));
            b.beam(v(x, 0.10, 0.0), v(e, 0.96, 0.0), 0.022, 0.030, Vec3::Z, 0.0);
            b.beam(v(x, 0.96, 0.0), v(e, 0.10, 0.0), 0.022, 0.030, Vec3::Z, 0.0);
        }
        let text = words[!front as usize];
        if !text.is_empty() {
            let w = width(text) * 0.42 * 0.5 + 0.22;
            b.with(brass());
            case(&mut b, v(-w - 0.04, -0.02, 0.0), v(w + 0.04, 0.80, 0.11), "ftulr");
            b.with(paper(2));
            plate(&mut b, [-w, w, 0.02, 0.76], 0.115);
            b.with(paint(RED));
            for y in [0.07f32, 0.685] {
                plate(&mut b, [-w + 0.06, w - 0.06, y, y + 0.025], 0.118);
            }
            b.with(paint(INK));
            b.at(v(0.0, 0.39, 0.12), Quat::IDENTITY);
            write(&mut b, text, 0.40);
            b.pop();
        }
        b.pop();
    }
    b.finish()
}

/// Two decks on four wheels, full. It was on its way somewhere.
pub fn trolley(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.with(brass());
        b.at(v(x * 0.62, 0.11, z * 0.27), Quat::from_rotation_x(PI * 0.5));
        b.lathe(&[(0.0, -0.03), (0.10, -0.03), (0.11, 0.0), (0.10, 0.03), (0.0, 0.03)], 12, true);
        b.pop();
        b.with(lacquer(1));
        b.timber(v(x * 0.68, 0.16, z * 0.33), v(x * 0.68, 1.42, z * 0.33), 0.055);
        b.with(brass());
        b.cube(v(x * 0.68, 1.45, z * 0.33), v(0.038, 0.030, 0.038), 0.01);
    }
    for y in [0.24f32, 0.86] {
        b.with(lacquer(0));
        b.cube(v(0.0, y, 0.0), v(0.74, 0.028, 0.38), 0.01);
        let mut x = -0.60;
        while x < 0.46 {
            let w = r.range(0.24, 0.34);
            let (at, size) = (v(x + w * 0.5, y + 0.028, r.s() * 0.03), v(w * 0.47, r.range(0.14, 0.42), 0.29));
            bundle(&mut b, &mut r, at, size);
            x += w;
        }
    }
    b.with(brass());
    b.beam(v(-0.68, 1.36, -0.40), v(-0.68, 1.36, 0.40), 0.035, 0.035, Vec3::Y, 0.0);
    b.beam(v(0.68, 1.36, -0.40), v(0.68, 1.36, 0.40), 0.035, 0.035, Vec3::Y, 0.0);
    b.finish()
}

/// Paper tied up with a ribbon, to be seen from all sides: the middle of its foot, half its width, its
/// height and half its depth.
pub fn bundle(b: &mut Builder, r: &mut Rng, at: Vec3, size: Vec3) {
    let c = paper(r.below(4)).tint(r.range(0.86, 1.0));
    let n = ((size.y / 0.13).round() as i32).max(1);
    let t = size.y / n as f32;
    for i in 0..n {
        b.at(at + v(r.s() * 0.015, t * (i as f32 + 0.5), r.s() * 0.015), turn(r.s() * 0.05));
        b.with(c.tint(r.range(0.92, 1.05)));
        b.cube(Vec3::ZERO, v(size.x, t * 0.49, size.z), 0.0);
        b.with(c.tint(0.68));
        for s in [-1.0f32, 1.0] {
            b.at(Vec3::ZERO, turn(if s < 0.0 { PI } else { 0.0 }));
            plate(b, [-size.x * 0.96, size.x * r.range(0.4, 0.96), -t * 0.10, -t * 0.03], size.z + 0.002);
            b.pop();
        }
        b.pop();
    }
    b.with(ribbon(r));
    let (h, k) = (size.y * 0.5, 0.012);
    b.cube(at + v(size.x * 0.1, h, 0.0), v(0.022, h + k, size.z + k), 0.0);
    b.cube(at + v(0.0, h, size.z * 0.15), v(size.x + k, h + k, 0.022), 0.0);
    b.at(at + v(size.x * 0.1, size.y + k + 0.002, size.z * 0.15), Quat::from_rotation_x(-PI * 0.5));
    seal(b, r, Vec3::ZERO, 0.048);
    b.pop();
}

/// A tower of bundles, higher than a man and not quite straight. Nobody dares to take the lowest.
pub fn tower(seed: u64, h: f32) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let (mut y, mut o) = (0.0f32, Vec2::ZERO);
    while y < h {
        let t = r.range(0.20, 0.36);
        b.at(v(o.x, y, o.y), turn(r.s() * 0.30));
        let size = v(r.range(0.32, 0.40), t, r.range(0.27, 0.33));
        bundle(&mut b, &mut r, Vec3::ZERO, size);
        b.pop();
        y += t + 0.012;
        o += r.in_disc() * 0.055;
    }
    b.finish()
}

/// Boxes, stacked by somebody with a system.
pub fn boxes(seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    for (x, y, z, a) in [(-0.43f32, 0.0f32, 0.02f32, 0.04f32), (0.45, 0.0, -0.03, -0.06), (-0.05, 0.62, 0.0, 0.12), (0.02, 1.24, 0.02, -0.10)] {
        b.at(v(x, y, z), turn(a));
        let c = [0x9c7a4e, 0x8a6a45, 0xa98858][r.below(3)];
        b.with(Mat::hex(c, layer::PLANK, 0.85).tint(1.35));
        b.cube(v(0.0, 0.30, 0.0), v(0.41, 0.30, 0.36), 0.012);
        b.with(brass());
        for (x, z) in [(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            for y in [0.05f32, 0.55] {
                b.cube(v(x * 0.385, y, z * 0.335), v(0.045, 0.045, 0.045), 0.0);
            }
        }
        for s in [-1.0f32, 1.0] {
            b.at(Vec3::ZERO, turn(if s < 0.0 { PI } else { 0.0 }));
            b.with(paper(1));
            plate(&mut b, [-0.15, 0.15, 0.20, 0.40], 0.364);
            b.with(paint(INK).tint(2.0));
            scribble(&mut b, &mut r, [-0.12, 0.12, 0.22, 0.38], 0.367, 3);
            b.pop();
        }
        b.pop();
    }
    b.finish()
}

// ---------------------------------------------------------------- Floor and ceiling

/// Slabs in two blues, `w` by `l` metres round the origin, with a line of brass along both long sides
/// if anything on wheels is meant to pass.
pub fn slabs(w: f32, l: f32, rail: bool, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let (hw, hl) = (w * 0.5, l * 0.5);
    b.with(stone(3).tint(0.62));
    b.quad(v(-hw, -0.03, hl), v(hw, -0.03, hl), v(hw, -0.03, -hl), v(-hw, -0.03, -hl));
    let edge = if rail { 0.52 } else { 0.0 };
    let rows = ((l / 0.98).round() as i32).max(1);
    let d = l / rows as f32;
    for j in 0..rows {
        let z = -hl + d * j as f32;
        let n = ((w - edge * 2.0) / 1.45).round().max(1.0) as i32;
        let long = (w - edge * 2.0) / n as f32;
        for i in 0..=n {
            // Every other row begins with half a slab.
            let shift = if j % 2 == 0 { 0.0 } else { 0.5 };
            let (a, e) = (((i as f32 - shift) * long).max(0.0), ((i as f32 + 1.0 - shift) * long).min(w - edge * 2.0));
            if e - a > 0.05 {
                tile(&mut b, [a + edge - hw, e + edge - hw, z, z + d], stone(1).tint(r.range(0.84, 1.02)));
            }
        }
        if rail {
            for s in [-1.0f32, 1.0] {
                let q = if s < 0.0 { [-hw, -hw + edge, z, z + d] } else { [hw - edge, hw, z, z + d] };
                tile(&mut b, q, stone(2).tint(r.range(0.90, 1.05)));
            }
        }
    }
    if rail {
        b.with(brass());
        for s in [-1.0f32, 1.0] {
            let x = s * (hw - edge);
            b.quad(v(x - 0.022, 0.006, hl), v(x + 0.022, 0.006, hl), v(x + 0.022, 0.006, -hl), v(x - 0.022, 0.006, -hl));
        }
    }
    b.finish()
}

/// One slab of the floor: left, right, back and front, a joint round it and a light edge.
pub fn tile(b: &mut Builder, [x0, x1, z0, z1]: Field, m: Mat) {
    let (g, e) = (0.012, 0.030);
    let p = |x: f32, z: f32, y: f32| v(x, y, z);
    let (a, c) = ([(x0 + g, z1 - g), (x1 - g, z1 - g), (x1 - g, z0 + g), (x0 + g, z0 + g)], [(x0 + e, z1 - e), (x1 - e, z1 - e), (x1 - e, z0 + e), (x0 + e, z0 + e)]);
    b.with(m.tint(1.16));
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.quad(p(a[i].0, a[i].1, -0.014), p(a[j].0, a[j].1, -0.014), p(c[j].0, c[j].1, 0.0), p(c[i].0, c[i].1, 0.0));
    }
    b.with(m);
    b.quad(p(c[0].0, c[0].1, 0.0), p(c[1].0, c[1].1, 0.0), p(c[2].0, c[2].1, 0.0), p(c[3].0, c[3].1, 0.0));
}

/// Across the carpet: where its colours change, as shares of half its width.
const WEFT: [f32; 7] = [-1.0, -0.90, -0.84, 0.0, 0.84, 0.90, 1.0];
/// Half the width of the carpet.
pub const CARPET: f32 = 1.25;

/// The red carpet along a line of points: straight, down a stair, wherever. Where it lies flat there are
/// lozenges in it, and the middle is worn.
pub fn carpet(line: &[Vec3]) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(40);
    let mut m = 0;
    for w in line.windows(2) {
        let n = ((w[0].distance(w[1]) / 1.1).round() as usize).max(1);
        let steep = (w[1] - w[0]).normalize_or(Vec3::NEG_Z).y.abs() > 0.7;
        for i in 0..n {
            let (p, q) = (w[0].lerp(w[1], i as f32 / n as f32), w[0].lerp(w[1], (i + 1) as f32 / n as f32));
            for k in 0..6 {
                let c = match k {
                    1 | 4 => 0xcf9f45,
                    0 | 5 => 0x7c262a,
                    _ => RED,
                };
                let (x0, x1) = (WEFT[k] * CARPET, WEFT[k + 1] * CARPET);
                b.with(cloth(c).tint(if steep { 0.70 } else { 1.0 } * r.range(0.96, 1.03)));
                b.quad(p + Vec3::X * x0, p + Vec3::X * x1, q + Vec3::X * x1, q + Vec3::X * x0);
            }
            let long = p.distance(q);
            if steep || long < 0.8 {
                continue;
            }
            m += 1;
            let (c, d) = ((p + q) * 0.5 + Vec3::Y * 0.003, (q - p) * 0.5);
            for (k, wide, tone, up) in [(0.98f32, 0.52f32, 0x7c262au32, 0.0f32), (0.80, 0.42, if m % 4 == 0 { 0xcf9f45 } else { 0xc24a3e }, 0.002), (0.58, 0.30, 0x8f2d2c, 0.004)] {
                b.with(cloth(tone));
                let (c, x) = (c + Vec3::Y * up, Vec3::X * wide);
                b.quad(c - d * k, c + x, c + d * k, c - x);
            }
        }
    }
    b.finish()
}

/// What is woven into the carpet where one comes in, for whoever looks where they are going.
pub fn woven(lines: &[&str], h: f32) -> Mesh {
    let mut b = Builder::new();
    b.at(Vec3::ZERO, Quat::from_rotation_x(-PI * 0.5));
    let n = lines.len() as f32;
    b.with(cloth(0x7c262a));
    let (w, t) = (CARPET * 0.80, n * h * 0.80 + 0.10);
    plate(&mut b, [-w, w, -t, t], 0.0);
    b.with(cloth(0xe0b255));
    for y in [-t + 0.04, t - 0.06] {
        plate(&mut b, [-w + 0.05, w - 0.05, y, y + 0.02], 0.002);
    }
    for (i, text) in lines.iter().enumerate() {
        b.at(v(0.0, ((n - 1.0) * 0.5 - i as f32) * h * 1.45, 0.003), Quat::IDENTITY);
        write(&mut b, text, h);
        b.pop();
    }
    b.pop();
    b.finish()
}

/// The ceiling over the streets: a flat barrel between ribs that stand at `zs`, from south to north, `half`
/// wide on either side, springing at `foot` and `rise` higher in the middle. Where `slit` says so there is a
/// hole for the day to come in. The second mesh is what one sees through it.
pub fn ceiling(half: f32, foot: f32, rise: f32, zs: &[f32], slit: &dyn Fn(Vec3) -> bool) -> [Mesh; 2] {
    let (mut b, mut sky) = (Builder::new(), Builder::new());
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let y = |x: f32| foot + rise - radius + (radius * radius - x * x).max(0.0).sqrt();
    let n = 32;
    let x = |i: i32| (i as f32 / n as f32 * 2.0 - 1.0) * half;
    let (first, last) = (zs[0], zs[zs.len() - 1]);
    let m = ((first - last) / 1.06).round() as i32;
    let z = |j: i32| lerp(first, last, j as f32 / m as f32);
    let open = |i: i32, j: i32| {
        let (p, q) = ((x(i) + x(i + 1)) * 0.5, (z(j) + z(j + 1)) * 0.5);
        slit(v(p, y(p), q))
    };
    for j in 0..m {
        for i in 0..n {
            let (p, q, a, e) = (x(i), x(i + 1), z(j), z(j + 1));
            let c = [v(p, y(p), a), v(p, y(p), e), v(q, y(q), e), v(q, y(q), a)];
            if !open(i, j) {
                b.with(ashlar(2));
                b.quad(c[0], c[1], c[2], c[3]);
                continue;
            }
            // Half a metre of wall round it, and the light behind.
            let up = Vec3::Y * 0.55;
            b.with(stone(0));
            for (k, next) in [(i - 1, j), (i, j + 1), (i + 1, j), (i, j - 1)].into_iter().enumerate() {
                if !open(next.0, next.1) {
                    let (f, g) = (c[k], c[(k + 1) % 4]);
                    b.quad(f, g, g + up, f + up);
                }
            }
            sky.with(Mat { emissive: 3.2, ..paint(0xdcecff) });
            sky.quad(c[0] + up, c[1] + up, c[2] + up, c[3] + up);
        }
    }
    for &z in zs {
        for i in 0..n {
            let (p, q) = (x(i), x(i + 1));
            b.with(stone(0));
            let (a, e) = (v(p, y(p) - 0.42, z), v(q, y(q) - 0.42, z));
            let (l, up) = (Vec3::Z * 0.32, Vec3::Y * 0.5);
            b.quad(a - l, e - l, e + l, a + l);
            b.with(stone(1));
            b.quad(a + l, e + l, e + l + up, a + l + up);
            b.quad(e - l, a - l, a - l + up, e - l + up);
        }
    }
    [b.finish(), sky.finish()]
}

/// The outer wall behind the shelves, `long` along X: stone, and a cornice the ceiling rests on.
pub fn outer_wall(long: f32, high: f32) -> Mesh {
    let mut b = Builder::new();
    let h = long * 0.5;
    b.with(ashlar(2));
    plate(&mut b, [-h, h, 0.0, high], 0.0);
    for (y0, y1, out, k) in [(0.0f32, 0.45f32, 0.10f32, 2usize), (16.2, 16.5, 0.22, 1), (16.5, 16.75, 0.40, 0)] {
        b.with(stone(k));
        case(&mut b, v(-h, y0, 0.0), v(h, y1, out), "ftu");
    }
    b.finish()
}

/// Where a crossing meets the outer shelves: 4.6 m of stone with the name of the row on it, a bench below
/// the lamp for whoever has lost heart, and an arch that goes up as high as the shelves.
pub fn recess(sign: &str) -> Mesh {
    let mut b = Builder::new();
    let h = 2.3;
    let back = -0.24;
    b.with(ashlar(1));
    plate(&mut b, [-h, h, 0.0, HIGH + 1.5], back);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-h, -h + 0.22) } else { (h - 0.22, h) };
        b.with(lacquer(1));
        case(&mut b, v(x0, 0.0, -0.6), v(x1, HIGH, SILL + 0.06), if s < 0.0 { "fr" } else { "fl" });
        b.with(lacquer(0));
        let x = if s < 0.0 { x1 - 0.025 } else { x0 };
        plate(&mut b, [x, x + 0.025, 0.2, HIGH], SILL + 0.064);
        b.with(brass());
        for (y, t) in [(0.20f32, 0.22f32), (3.72, 0.12), (8.5, 0.12), (13.7, 0.14)] {
            case(&mut b, v(x0, y, back), v(x1, y + t, SILL + 0.09), if s < 0.0 { "frtu" } else { "fltu" });
        }
    }
    // The bench.
    b.with(stone(0));
    case(&mut b, v(-1.5, 0.40, back), v(1.5, 0.50, 0.24), "ftulr");
    b.with(stone(2));
    for x in [-1.2f32, 1.2] {
        case(&mut b, v(x - 0.14, 0.0, back), v(x + 0.14, 0.40, 0.16), "flr");
    }
    // The sign and what holds the lamp.
    b.with(stone(1));
    case(&mut b, v(-1.62, 3.30, back), v(1.62, 5.0, 0.20), "ftulr");
    let (w, y) = (width(sign) * 0.30 * 0.5 + 0.16, 4.46);
    b.with(brass());
    case(&mut b, v(-w - 0.035, y - 0.285, 0.0), v(w + 0.035, y + 0.285, 0.245), "ftulr");
    b.with(paper(2));
    plate(&mut b, [-w, w, y - 0.25, y + 0.25], 0.249);
    b.with(paint(RED));
    for e in [y - 0.215, y + 0.195] {
        plate(&mut b, [-w + 0.05, w - 0.05, e, e + 0.02], 0.252);
    }
    b.with(paint(INK));
    b.at(v(0.0, y, 0.254), Quat::IDENTITY);
    write(&mut b, sign, 0.27);
    b.pop();
    // A blind arch above it, and steps of stone up to the ceiling.
    let (r, spring) = (1.45, 11.6);
    let line: Vec<Vec3> = [v(-r, 5.6, back), v(-r, spring, back)].into_iter().chain((1..12).map(|i| PI - i as f32 / 12.0 * PI).map(|a| v(a.cos() * r, spring + a.sin() * r, back))).chain([v(r, spring, back), v(r, 5.6, back)]).collect();
    for k in line.windows(2) {
        b.with(stone(0));
        b.beam(k[0] + Vec3::Z * 0.08, k[1] + Vec3::Z * 0.08, 0.16, 0.26, Vec3::Z.cross((k[1] - k[0]).normalize()), 0.0);
    }
    b.with(stone(0));
    case(&mut b, v(-1.75, 5.36, back), v(1.75, 5.60, 0.10), "ftulr");
    b.with(brass());
    b.quad(v(0.0, 7.6, back + 0.02), v(0.42, 8.6, back + 0.02), v(0.0, 9.6, back + 0.02), v(-0.42, 8.6, back + 0.02));
    b.with(stone(2));
    b.quad(v(0.0, 7.85, back + 0.03), v(0.31, 8.6, back + 0.03), v(0.0, 9.35, back + 0.03), v(-0.31, 8.6, back + 0.03));
    b.finish()
}

/// The narrow side of an outer row, 1.3 m wide, where it begins and where it ends.
pub fn jamb() -> Mesh {
    let mut b = Builder::new();
    let h = 0.65;
    b.with(stone(3));
    case(&mut b, v(-h - 0.05, 0.0, -0.3), v(h + 0.05, 0.20, 0.06), "ftlr");
    b.with(lacquer(2));
    case(&mut b, v(-h, 0.20, -0.4), v(h, HIGH, 0.0), "ftlr");
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-h - 0.03, -h + 0.13) } else { (h - 0.13, h + 0.03) };
        b.with(lacquer(1));
        case(&mut b, v(x0, 0.20, -0.4), v(x1, HIGH, 0.06), "flr");
        b.with(brass());
        for (y, t) in [(0.20f32, 0.22f32), (3.72, 0.12), (8.5, 0.12), (13.7, 0.14)] {
            case(&mut b, v(x0 - 0.02, y, -0.4), v(x1 + 0.02, y + t, 0.085), "ftulr");
        }
    }
    for (y0, y1) in [(0.36f32, 1.10f32), (1.36, 3.55), (4.05, 8.30), (8.80, 13.5)] {
        raised(&mut b, [-0.46, 0.46, y0, y1], 0.0, 0.035, 0.05, lacquer(1).tint(0.95));
        ledge_at(&mut b, h + 0.05, y0 - 0.17, 0.12, 0.07);
    }
    ledge_at(&mut b, h + 0.10, 13.9, 0.24, 0.12);
    ledge_at(&mut b, h + 0.16, 14.9, 0.30, 0.14);
    b.finish()
}

/// A beam from row to row under the bridge, `long` along Z.
pub fn trestle(long: f32) -> Mesh {
    let mut b = Builder::new();
    let h = long * 0.5;
    b.with(lacquer(1));
    b.cube(v(0.0, -0.20, 0.0), v(0.11, 0.15, h), 0.0);
    b.with(brass());
    b.cube(v(0.0, -0.36, 0.0), v(0.13, 0.018, h), 0.0);
    for s in [-1.0f32, 1.0] {
        b.with(lacquer(2));
        b.beam(v(0.0, -1.10, s * (h - 0.02)), v(0.0, -0.32, s * (h - 0.80)), 0.14, 0.14, Vec3::X, 0.0);
    }
    b.finish()
}

/// The rail the long ladders run on, `long` along X, 7.25 m up. Its brackets reach back to the shelves.
pub fn rail(long: f32) -> Mesh {
    let mut b = Builder::new();
    let (h, y) = (long * 0.5, BRIDGE + 0.25);
    b.with(brass());
    b.cylinder(v(-h, y, 0.0), v(h, y, 0.0), 0.034, 0.034, 8, true);
    let n = (long / 3.0).round() as i32;
    for i in 0..=n {
        let x = lerp(-h + 0.1, h - 0.1, i as f32 / n as f32);
        b.beam(v(x, y - 0.10, -0.42), v(x, y, 0.0), 0.05, 0.07, Vec3::Y, 0.0);
        b.cube(v(x, y, 0.0), v(0.045, 0.055, 0.055), 0.0);
    }
    b.finish()
}
