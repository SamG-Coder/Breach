//! Long Hill, from the tower with the offices down to the river: what lies on the ground, what stands on
//! both sides of it, and what one sees at either end.

use super::super::bills::{self, field, oval, patch, stroke, Hand};
use super::super::block::*;
use super::super::tram::outside::{boat, candelabra, soaked, terrace, SETTS, SLABS};
use super::super::tram::whole::WIRE;
use super::{at, edges, slant, BOTTOM, PAVE, POCKET, TOP};
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

const IRON: u32 = 0x4d6a6e;
const STONE: u32 = 0xc9c4b8;
/// How wide a gutter is, and how deep the water stands in it when it stands.
const GUTTER: f32 = 0.34;
/// The road is a little higher in the middle, or the rain would stay.
pub(super) fn camber(x: f32) -> f32 {
    -0.055 * (x / 2.9).powi(2)
}

// ---------------------------------------------------------------- The ground

/// Four corners of ground: two at `z.1`, two at `z.0`, seen from above, with the stones laid along the street.
fn ply(b: &mut Builder, z: (f32, f32), l: (f32, f32), r: (f32, f32), y: (f32, f32), k: f32) {
    if r.0 - l.0 < 0.01 && r.1 - l.1 < 0.01 {
        return;
    }
    let q = [(l.1, z.1, y.0), (r.1, z.1, y.1), (r.0, z.0, y.1), (l.0, z.0, y.0)];
    let p = q.map(|(x, z, y)| at(x, z) + Vec3::Y * y);
    let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
    let c: [u32; 4] = std::array::from_fn(|i| b.vert(p[i], n, p2(q[i].0, q[i].1) * k));
    b.quad_idx(c[0], c[1], c[2], c[3]);
}

/// Setts, two rails, gutters, kerbs and slabs, all the way down.
pub(super) fn ground() -> Mesh {
    let mut b = Builder::new();
    let mut cuts: Vec<f32> = (0..=(BOTTOM - TOP) as i32).map(|i| TOP + i as f32).collect();
    cuts.extend([POCKET.0, POCKET.1]);
    cuts.sort_by(f32::total_cmp);
    for (i, q) in cuts.windows(2).enumerate() {
        if q[1] - q[0] > 0.01 {
            strip(&mut b, (q[0], q[1]), i);
        }
    }
    // Where the water goes, if a leaf has not got there first.
    for z in [-36.0f32, -17.5, -4.4, 3.0, 21.6, 34.0, 47.0] {
        let e = edges(z);
        for x in [e[1] + GUTTER * 0.5, e[2] - GUTTER * 0.5] {
            b.at(at(x, z) + Vec3::Y * (camber(2.7) + 0.004), slant(z));
            b.with(paint(0x5a6064)).cube(Vec3::ZERO, v(0.15, 0.006, 0.27), 0.0);
            b.with(paint(0x343c42));
            for i in 0..6 {
                b.cube(v(0.0, 0.0065, -0.21 + 0.084 * i as f32), v(0.115, 0.001, 0.017), 0.0);
            }
            b.pop();
        }
    }
    // Lids, and what is written on them.
    for (x, z) in [(1.85f32, -6.4f32), (-1.80, 23.5), (1.75, 38.0), (-1.7, -27.0)] {
        b.at(at(x, z) + Vec3::Y * (camber(x) + 0.004), slant(z));
        b.with(Mat { rough: 0.16, ..paint(0x6b7378) }).lathe(&[(0.36, 0.0), (0.35, 0.010), (0.0, 0.010)], 22, true);
        b.with(paint(0x4c555a));
        for r in [0.13f32, 0.26] {
            b.lathe(&[(r + 0.012, 0.0104), (r + 0.010, 0.0125), (r - 0.010, 0.0125), (r - 0.012, 0.0104)], 20, true);
        }
        b.pop();
    }
    // Leaves: they come down from the square and stay wherever it is wet.
    let mut r = Rng::new(1409);
    for _ in 0..330 {
        let z = lerp(TOP + 0.5, BOTTOM - 0.5, r.f().powf(1.15));
        let e = edges(z);
        let near = r.f().powi(2) * 1.6;
        let (x, y) = match r.below(5) {
            0 | 1 => (e[1] + 0.05 + near * 0.5, 0.0),
            2 => (e[2] - 0.05 - near * 0.5, 0.0),
            3 => (e[1] - 0.25 - near * 0.5, PAVE),
            _ => (e[2] + 0.25 + near * 0.5, PAVE),
        };
        let y = if y > 0.0 { y } else { camber(x) + 0.004 };
        b.at(at(x, z) + Vec3::Y * (y + 0.004 + 0.006 * r.f()), slant(z) * turn(r.f() * TAU));
        let s = r.range(0.034, 0.062);
        let tone = [0xe0912e, 0xd9702a, 0xe6b23c, 0xb8562c][r.below(4)];
        b.with(paint(tone).tint(r.range(0.7, 1.0)));
        b.quad(v(-s, 0.0, 0.0), v(0.0, 0.004, s * 0.62), v(s, 0.0, 0.0), v(0.0, 0.002, -s * 0.62));
        b.pop();
    }
    b.finish()
}

/// One metre of it.
fn strip(b: &mut Builder, z: (f32, f32), i: usize) {
    let (e0, e1) = (edges(z.0 + 1e-3), edges(z.1 - 1e-3));
    let k = 1.5;
    // The road, from gutter to gutter, with finer stones between the rails.
    let (l, r) = ((e0[1] + GUTTER, e1[1] + GUTTER), (e0[2] - GUTTER, e1[2] - GUTTER));
    b.with(soaked(Mat::hex(SETTS, layer::COBBLE, 0.8)));
    let inner = (l.0.max(-1.85), l.1.max(-1.85));
    ply(b, z, l, inner, (camber(-2.56), camber(-1.85)), k);
    ply(b, z, inner, (-0.79, -0.79), (camber(-1.85), camber(-0.79)), k);
    ply(b, z, (0.79, 0.79), (1.85, 1.85), (camber(0.79), camber(1.85)), k);
    ply(b, z, (1.85, 1.85), r, (camber(1.85), camber(2.56)), k);
    b.with(soaked(Mat::hex(0xa9aab2, layer::COBBLE, 0.8)));
    ply(b, z, (-0.79, -0.79), (0.79, 0.79), (camber(0.79), camber(0.79)), k * 1.5);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.7175;
        b.with(paint(0x5a5f66));
        ply(b, z, (x - 0.075, x - 0.075), (x + 0.075, x + 0.075), (0.003, 0.003), 1.0);
        b.with(shiny(0xc2c8cc, 0.24));
        let x = x + s * 0.012;
        ply(b, z, (x - 0.032, x - 0.032), (x + 0.032, x + 0.032), (0.007, 0.007), 1.0);
    }
    // Gutters.
    let low = camber(2.7);
    b.with(soaked(paint(0x8f9299)));
    ply(b, z, (e0[1], e1[1]), l, (low, low), 1.0);
    ply(b, z, r, (e0[2], e1[2]), (low, low), 1.0);
    // Kerbs.
    b.with(paint(STONE).tint(if i.is_multiple_of(3) { 0.95 } else { 1.0 }));
    let w = 0.16;
    ply(b, z, (e0[1] - w, e1[1] - w), (e0[1], e1[1]), (PAVE, PAVE), 1.0);
    ply(b, z, (e0[2], e1[2]), (e0[2] + w, e1[2] + w), (PAVE, PAVE), 1.0);
    let p = |x: f32, z: f32, y: f32| at(x, z) + Vec3::Y * y;
    b.with(paint(STONE).tint(0.86));
    b.quad(p(e1[1], z.1, -0.12), p(e0[1], z.0, -0.12), p(e0[1], z.0, PAVE), p(e1[1], z.1, PAVE));
    b.quad(p(e0[2], z.0, -0.12), p(e1[2], z.1, -0.12), p(e1[2], z.1, PAVE), p(e0[2], z.0, PAVE));
    // Slabs, and the joints between them.
    b.with(soaked(paint(SLABS)));
    ply(b, z, (e0[0] - 0.4, e1[0] - 0.4), (e0[1] - w, e1[1] - w), (PAVE, PAVE), 1.0);
    // Before the bar they end at its front, whose floor lies deeper.
    let under = if z.0 > -3.1 && z.1 < 3.1 { 0.0 } else { 0.4 };
    ply(b, z, (e0[2] + w, e1[2] + w), (e0[3] + under, e1[3] + under), (PAVE, PAVE), 1.0);
    b.with(paint(SLABS).tint(0.68));
    let line = (z.0, z.0 + 0.018);
    let up = PAVE + 0.003;
    ply(b, line, (e0[0], e0[0]), (e0[1], e0[1]), (up, up), 1.0);
    ply(b, line, (e0[2], e0[2]), (e0[3], e0[3]), (up, up), 1.0);
    for (a0, a1, c0, c1) in [(e0[0], e1[0], e0[1] - w, e1[1] - w), (e0[2] + w, e1[2] + w, e0[3], e1[3])] {
        let n = ((c0 - a0) / 0.86).round().max(1.0) as i32;
        for j in 1..n {
            let t = j as f32 / n as f32;
            let (x0, x1) = (lerp(a0, c0, t), lerp(a1, c1, t));
            ply(b, z, (x0 - 0.008, x1 - 0.008), (x0 + 0.008, x1 + 0.008), (up, up), 1.0);
        }
        // Seams along the kerb.
        let (x0, x1) = if a0 < 0.0 { (c0, c1) } else { (a0, a1) };
        ply(b, z, (x0 - 0.007, x1 - 0.007), (x0 + 0.007, x1 + 0.007), (up, up), 1.0);
    }
}

/// Rain on its way to the river: a torn band of water along both kerbs.
pub(super) fn stream() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0xcfe6f2, layer::FALLS, 0.5));
    let n = (BOTTOM - TOP) as i32;
    for s in [1usize, 2] {
        let out = if s == 1 { 1.0f32 } else { -1.0 };
        let mut last: Option<[u32; 4]> = None;
        for i in 0..=n {
            let z = TOP + i as f32;
            let kerb = edges(z)[s];
            // It grows on the way down.
            let wide = lerp(0.16, 0.34, i as f32 / n as f32);
            let row: [u32; 4] = std::array::from_fn(|k| {
                let t = k as f32 / 3.0;
                b.ao = [0.62, 1.0, 0.85, 0.02][k];
                let q = at(kerb + out * (0.012 + wide * t), z) + Vec3::Y * (camber(2.7) + 0.014 + 0.004 * (1.0 - t));
                b.vert(q, Vec3::Y, p2(t * wide * 11.0 + s as f32 * 3.0, z * 7.0))
            });
            if let Some(p) = last {
                for k in 0..3 {
                    // `row` lies further down the street, `p` before it.
                    if out > 0.0 { b.quad_idx(row[k], row[k + 1], p[k + 1], p[k]) } else { b.quad_idx(row[k + 1], row[k], p[k], p[k + 1]) }
                }
            }
            last = Some(row);
        }
    }
    b.ao = 1.0;
    b.finish()
}

// ---------------------------------------------------------------- The houses

/// A house on Long Hill.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plot {
    /// The number of its lights in [`LIT`].
    pub right: bool,
    pub z: (f32, f32),
    pub house: House,
    /// Its power goes when less than this share of the street has any.
    pub own: f32,
}

impl Plot {
    /// The middle of its front on the pavement before the door, and where that looks.
    pub(super) fn base(&self) -> (Vec3, f32) {
        let x = |z: f32| if self.right { edges(z)[3] } else { edges(z)[0] };
        let (p, q) = (at(x(self.z.0 + 1e-3), self.z.0), at(x(self.z.1 - 1e-3), self.z.1));
        // Local x runs downhill on the right and uphill on the left.
        let d = if self.right { q - p } else { p - q };
        let mid = (p + q) * 0.5;
        // Every door is at the upper end, or one would need a ladder.
        let door = lerp(self.z.0, self.z.1, 0.12);
        (mid.with_y(at(0.0, door).y + PAVE), (-d.z).atan2(d.x))
    }
    /// How wide its front really is.
    fn wide(&self) -> f32 {
        let x = |z: f32| if self.right { edges(z)[3] } else { edges(z)[0] };
        (at(x(self.z.0 + 1e-3), self.z.0) - at(x(self.z.1 - 1e-3), self.z.1)).with_y(0.0).length()
    }
    pub(super) fn build(&self) -> Built {
        house(&House { wide: self.wide(), ..self.house })
    }
}

/// The lit windows of each house, apart from it, because the power goes.
pub(super) const LIT: [&str; 21] = [
    "long hill 0", "long hill 1", "long hill 2", "long hill 3", "long hill 4", "long hill 5", "long hill 6", "long hill 7", "long hill 8", "long hill 9", "long hill 10",
    "long hill 11", "long hill 12", "long hill 13", "long hill 14", "long hill 15", "long hill 16", "long hill 17", "long hill 18", "long hill 19", "long hill 20",
];

/// Everybody who lives here. The upper half hangs on a power station that does not like storms.
pub(super) fn plots() -> Vec<Plot> {
    let shop = |name, goods, paint, ink, awning, right, lit, card| Ground::Shop(Shop { name, goods, paint, ink, awning, right, lit, card });
    let d = House::default();
    let up = |z, own, seed: u64, house| Plot { right: true, z, own, house: House { seed: seed * 2, ..house } };
    let across = |z, own, seed: u64, house| Plot { right: false, z, own, house: House { seed: seed * 2 + 1, ..house } };
    vec![
        // On the right, from the top.
        up((-44.0, -34.5), 0.90, 11, House { floors: 4, bays: 4, skin: Skin::Stone, color: 0xd6ccb8, top: Top::Flat, flank: -1, ground: Ground::Door(0x7a3a34, "6"), ..d }),
        up((-34.5, -26.2), 0.80, 12, House { floors: 3, bays: 3, skin: Skin::Brick, color: 0xb4634a, top: Top::Steps, tile: 0xa85c42, sash: Sash::Grid, ground: Ground::Door(0x35506a, "8"), ..d }),
        up((-26.2, -15.0), 0.70, 13, House { floors: 3, bays: 4, color: 0xe6c588, tile: 0x5f6f80, ground: shop("BOOKS BY WEIGHT", Goods::Books, 0x3f3f5c, 0xf4e2b8, None, false, 0.0, "CLOSED. READ ONE."), ..d }),
        up((-15.0, -2.35), 0.60, 14, House { floors: 4, bays: 5, skin: Skin::Brick, color: 0x9a5a48, top: Top::Flat, sash: Sash::Two, tile: 0x5f6f80, ground: shop("SUNDAY WASH", Goods::Washing, 0x3f7f84, 0xf4ede0, None, false, 0.0, "BACK WHEN THE POWER IS"), ..d }),
        up((2.35, 12.0), 0.42, 15, House { floors: 2, bays: 3, color: 0xc9d2ba, top: Top::Eaves, tile: 0xa85c42, shutters: Some(0x4f7a6c), ground: shop("SECOND HAND TIME", Goods::Clocks, 0x5a4a38, 0xf4d99a, None, true, 0.13, "NOT NOW"), ..d }),
        up((12.0, 19.8), 0.34, 16, House { floors: 3, bays: 3, skin: Skin::Brick, color: 0xc4835a, top: Top::Steps, tile: 0xa85c42, sash: Sash::Grid, ground: Ground::Door(0x8a3a36, "15"), ..d }),
        up((19.8, 30.6), 0.26, 17, House { floors: 3, bays: 4, color: 0xbfd0cc, balconies: true, tile: 0x5f6f80, ground: shop("THE LATE BUTTON", Goods::Tables, 0x7a3a34, 0xf4d99a, Some((0x7a3a34, 0xecd9b0)), false, 0.30, "LAST ORDERS"), ..d }),
        up((30.6, 39.6), 0.30, 18, House { floors: 3, bays: 3, skin: Skin::Stone, color: 0xcfc0a4, tile: 0x5a6a72, ground: shop("PLUMS & CO", Goods::Fruit, 0x6a7a3c, 0xfff1d6, Some((0xe0a83c, 0xf4ede0)), false, 0.24, "TOMORROW"), ..d }),
        up((39.6, 48.8), 0.20, 19, House { floors: 3, bays: 4, color: 0xe2ab8c, tile: 0x5f6f80, shutters: Some(0x4f7a6c), ground: Ground::Door(0x2f5f54, "23"), ..d }),
        up((48.8, 58.0), 0.15, 20, House { floors: 3, bays: 4, skin: Skin::Brick, color: 0xb4634a, top: Top::Flat, flank: 1, ground: shop("BREAD, STILL WARM", Goods::Bread, 0x2f5f54, 0xf6e6c4, Some((0xd9593a, 0xf4ede0)), false, 0.28, "FROM SIX"), ..d }),
        // On the left.
        across((-44.0, -34.2), 0.95, 21, House { floors: 4, bays: 4, skin: Skin::Brick, color: 0xa8604a, top: Top::Flat, flank: 1, sash: Sash::Two, ground: Ground::Shut(0x6f8a94), ..d }),
        across((-34.2, -26.4), 0.85, 22, House { floors: 3, bays: 3, color: 0xd8dcc4, top: Top::Eaves, tile: 0xa85c42, shutters: Some(0x9a4a3a), ground: Ground::Door(0x8a3a36, "5"), ..d }),
        across((-26.4, -16.0), 0.75, 23, House { floors: 3, bays: 4, skin: Skin::Brick, color: 0xb87a5a, tile: 0x54636f, ground: shop("FINCH & DAUGHTER", Goods::Umbrellas, 0x2f5f54, 0xf6e6c4, None, true, 0.0, "WE DID SAY"), ..d }),
        across((-16.0, -7.0), 0.65, 24, House { floors: 2, bays: 3, color: 0xe8d9b8, top: Top::Eaves, tile: 0xa85c42, shutters: Some(0x55796e), sash: Sash::Grid, ground: shop("SAY IT WITH THESE", Goods::Flowers, 0x4f7a5a, 0xfff1d6, Some((0x4f8a72, 0xf4ede0)), true, 0.0, "GONE HOME"), ..d }),
        across((-7.0, POCKET.0), 0.46, 25, House { floors: 3, bays: 4, color: 0xeee6d6, balconies: true, tile: 0x5f6f80, ground: shop("THE QUIET KETTLE", Goods::Tea, 0x4a5a48, 0xf4e2b8, None, true, 0.12, "SSH"), ..d }),
        // The two that stand back so that a tram can wait there. Number 14 has a good door.
        across((POCKET.0, 11.0), 0.36, 26, House { floors: 3, bays: 3, skin: Skin::Brick, color: 0xb86a4e, tile: 0x5f6f80, sash: Sash::Grid, trim: 0xefe6cf, home: 0.55, ground: Ground::Door(0x1f747c, "14"), ..d }),
        across((11.0, POCKET.1), 0.28, 27, House { floors: 3, bays: 3, color: 0xd8a890, top: Top::Eaves, tile: 0x9a5a42, shutters: Some(0x4f7a6c), ground: shop("HATS THAT FIT", Goods::Hats, 0x3f3f5c, 0xf4d99a, Some((0x35506a, 0xecdcb8)), true, 0.24, "TRY AGAIN AT NINE"), ..d }),
        across((POCKET.1, 27.4), 0.32, 28, House { floors: 4, bays: 3, skin: Skin::Brick, color: 0xa5624c, top: Top::Flat, sash: Sash::Two, ground: Ground::Shut(0x7a8a84), ..d }),
        across((27.4, 36.6), 0.22, 29, House { floors: 3, bays: 4, color: 0xe6c588, tile: 0x5f6f80, ground: Ground::Door(0x3f3f5c, "22"), ..d }),
        across((36.6, 47.4), 0.18, 30, House { floors: 3, bays: 4, skin: Skin::Stone, color: 0xd0c6b2, balconies: true, tile: 0x5a6a72, ground: shop("SECOND POST", Goods::Stamps, 0x5a4a6a, 0xf4e2b8, Some((0x6a5a80, 0xf0e4c8)), true, 0.26, "IT WILL COME"), ..d }),
        across((47.4, 58.0), 0.12, 31, House { floors: 3, bays: 4, color: 0xb7c4a4, top: Top::Flat, flank: -1, shutters: Some(0x9a4a3a), ground: Ground::Door(0xc4932f, "28"), ..d }),
    ]
}

/// What hangs on walls that have nothing to look out of: soap, tea, and the thing with the crack in it.
pub(super) fn bare_walls() -> Mesh {
    let mut b = Builder::new();
    // Over the roof of the bar, seen from below: paint older than everybody who walks past it.
    let faded = |c: u32| Mat::hex(c, layer::PLASTER, 0.95).tint(0.92);
    b.push(Mat4::from_translation(v(8.7, 7.6, -2.35 + 0.014)));
    b.with(faded(0x4f6a86));
    field(&mut b, (-3.3, 4.6), (-2.7, 3.1), 0.0);
    b.with(faded(0xe6d6ae));
    stroke(&mut b, &[p2(-3.1, -2.5), p2(4.4, -2.5), p2(4.4, 2.9), p2(-3.1, 2.9), p2(-3.1, -2.5)], 0.055, 0.004);
    Hand::sign(1.35).write(&mut b, "MOON TEA", p2(0.65, 1.55), 0.004);
    Hand::sign(0.62).write(&mut b, "STILL UP?", p2(1.65, -1.55), 0.004);
    oval(&mut b, p2(-1.75, -0.75), Vec2::splat(1.05), 0.004);
    b.with(faded(0x4f6a86));
    oval(&mut b, p2(-1.35, -0.52), Vec2::splat(0.88), 0.006);
    b.pop();
    // On the other side, seen from above, and to the point.
    b.at(v(8.9, 6.2, 2.35 - 0.014), turn(PI));
    b.with(faded(0xb8503c));
    field(&mut b, (-3.5, 3.6), (-1.5, 1.5), 0.0);
    b.with(faded(0xf0dfb4));
    Hand::sign(1.45).write(&mut b, "SOUP", p2(-1.15, 0.15), 0.004);
    stroke(&mut b, &[p2(1.35, 0.95), p2(2.55, 0.95), p2(2.55, -0.55)], 0.13, 0.004);
    patch(&mut b, &[p2(2.10, -0.45), p2(2.55, -1.15), p2(3.00, -0.45)], 0.004);
    b.pop();
    // Where the houses stand back: three metres by four and a half, for everybody who runs for the tram.
    let foot = at(-6.7, POCKET.1).y;
    b.at(v(-6.72, foot + 5.15, POCKET.1 - 0.03), turn(PI));
    b.with(paint(0x6d7d80));
    for (c, h) in [(v(0.0, 2.36, 0.02), v(1.66, 0.05, 0.05)), (v(0.0, -2.36, 0.02), v(1.66, 0.05, 0.05)), (v(1.62, 0.0, 0.02), v(0.05, 2.4, 0.05)), (v(-1.62, 0.0, 0.02), v(0.05, 2.4, 0.05))] {
        b.cube(c, h, 0.0);
    }
    b.push(Mat4::from_translation(v(0.0, 0.0, 0.03)));
    bills::breach(&mut b, 3.18, 4.64, 0.0);
    b.pop();
    b.pop();
    // Behind the bar: a wall, and the end of the yard.
    b.at(v(8.05, -0.6, 0.0), turn(-PI * 0.5));
    b.with(courses(0x8a6a5c));
    pierced(&mut b, (-2.4, 2.4), (0.0, 4.4), 0.0, &[], 3.4);
    b.with(paint(STONE)).cube(v(0.0, 4.44, -0.1), v(2.4, 0.05, 0.18), 0.0);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- Over the street

/// Where wires are strung from house to house for the current, and where lamps hang.
const SPANS: [f32; 9] = [-42.0, -32.0, -21.5, -9.5, 3.2, 16.5, 28.5, 42.0, 55.5];
/// Where a lamp hangs over the street, how high, and which share of the street must have power for it.
pub(super) const LAMPS: [(f32, f32); 7] = [(-38.5, 0.92), (-27.0, 0.78), (-14.6, 0.66), (9.4, 0.10), (22.8, 0.30), (35.5, 0.24), (49.0, 0.16)];

/// Where the lamp at `z` is hung up.
pub(super) fn hook(z: f32) -> Vec3 {
    let e = edges(z);
    at((e[0] + e[3]) * 0.5, z) + Vec3::Y * 7.05
}

pub(super) fn wires() -> Mesh {
    let mut b = Builder::new();
    let sag = |b: &mut Builder, p: Vec3, q: Vec3, d: f32, r: f32| {
        let n = 8;
        let pts: Vec<Vec3> = (0..=n).map(|i| i as f32 / n as f32).map(|t| p.lerp(q, t) - Vec3::Y * 4.0 * d * t * (1.0 - t)).collect();
        b.tube(&pts, &vec![r; n + 1], 4, 1.0, Vec3::Y, false);
    };
    let span = |b: &mut Builder, z: f32, low: f32, up: f32| {
        let e = edges(z);
        let (p, q) = (at(e[0], z) + Vec3::Y * up, at(e[3], z) + Vec3::Y * up);
        b.with(paint(0x47525a));
        sag(b, p, q, up - low, 0.0085);
        for q in [p, q] {
            b.with(paint(IRON)).blob(1, |d| q + d * 0.075);
        }
    };
    for z in SPANS {
        span(&mut b, z, WIRE + 0.42, 6.35);
        let mid = at(0.0, z);
        b.with(paint(0x47525a)).cylinder(mid + Vec3::Y * (WIRE + 0.02), mid + Vec3::Y * (WIRE + 0.46), 0.010, 0.010, 5, false);
        b.with(paint(0xd9cbb0)).cylinder(mid + Vec3::Y * (WIRE + 0.16), mid + Vec3::Y * (WIRE + 0.30), 0.036, 0.036, 7, true);
    }
    for (z, _) in LAMPS {
        span(&mut b, z, 7.05, 7.70);
    }
    b.with(paint(0x47525a));
    // The wire itself, straight from span to span.
    let mut last = at(0.0, TOP) + Vec3::Y * WIRE;
    for z in SPANS.into_iter().chain([BOTTOM]) {
        let q = at(0.0, z) + Vec3::Y * WIRE;
        b.tube(&[last, q], &[0.0115; 2], 4, 1.0, Vec3::Y, false);
        last = q;
    }
    // Whatever else has been strung up over the years.
    for (z0, z1, x0, x1, y0, y1) in [(-24.0f32, -13.0f32, -4.8f32, 4.8f32, 8.2f32, 9.6f32), (-3.0, 2.9, -4.8, 4.8, 9.0, 7.2), (20.0, 26.0, 4.8, -4.8, 9.4, 8.6), (30.0, 33.0, -4.8, 4.8, 8.8, 8.9)] {
        sag(&mut b, at(x0, z0) + Vec3::Y * y0, at(x1, z1) + Vec3::Y * y1, 0.7, 0.009);
    }
    // Lines for washing.
    for l in LINES {
        let (p, q) = line(l);
        b.with(paint(0xd9d2c0));
        sag(&mut b, p, q, 0.28, 0.0065);
        for q in [p, q] {
            b.with(paint(IRON)).blob(1, |d| q + d * 0.055);
        }
    }
    b.finish()
}

/// A lamp that hangs in the middle of the street. Its hook is at the origin.
pub(super) fn lantern() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(IRON));
    b.cylinder(v(0.0, -0.22, 0.0), Vec3::ZERO, 0.010, 0.010, 5, false);
    b.push(Mat4::from_translation(v(0.0, -0.52, 0.0)));
    b.lathe(&[(0.34, 0.0), (0.315, 0.055), (0.140, 0.175), (0.075, 0.300), (0.0, 0.315)], 18, false);
    b.with(paint(0xeef0e8)).lathe(&[(0.0, 0.10), (0.30, 0.045), (0.335, 0.002)], 18, false);
    b.with(glow(0xe4f3ff, 9.0)).lathe(&[(0.0, -0.105), (0.095, -0.075), (0.125, 0.010), (0.100, 0.060)], 14, false);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- Washing

/// Lines from window to window: where, how high on the left and on the right.
const LINES: [(f32, f32, f32); 3] = [(-5.6, 7.7, 7.4), (24.6, 7.9, 8.4), (-23.0, 8.8, 8.2)];

fn line(l: (f32, f32, f32)) -> (Vec3, Vec3) {
    let e = edges(l.0);
    (at(e[0], l.0) + Vec3::Y * l.1, at(e[3], l.0) + Vec3::Y * l.2)
}

pub(super) const WASH: [&str; 5] = ["wash shirt", "wash sheet", "wash socks", "wash trousers", "wash towel"];

/// Whatever hangs there: which piece, where, and the way along the line.
pub(super) fn hung() -> Vec<(usize, Vec3, f32)> {
    let mut all = vec![];
    for (k, l) in LINES.into_iter().enumerate() {
        let (p, q) = line(l);
        let d = q - p;
        for (i, t) in [0.24f32, 0.36, 0.52, 0.68, 0.79].into_iter().enumerate() {
            let what = [[0, 2, 1, 4, 0], [3, 0, 2, 0, 1], [1, 2, 0, 3, 2]][k][i];
            all.push((what, p + d * t - Vec3::Y * 4.0 * 0.28 * t * (1.0 - t), (-d.z).atan2(d.x)));
        }
    }
    all
}

/// Cloth that hangs from the origin, seen from both sides.
pub(super) fn wash(kind: usize) -> Mesh {
    let mut b = Builder::new();
    let mut both = |c: u32, pts: &[Vec2], z: f32| {
        let cloth = Mat::hex(c, layer::CLOTH, 0.9).tint(1.25);
        b.with(cloth);
        patch(&mut b, pts, 0.006 + z);
        b.at(Vec3::ZERO, turn(PI));
        b.with(cloth.tint(0.86));
        let back: Vec<Vec2> = pts.iter().rev().map(|q| p2(-q.x, q.y)).collect();
        patch(&mut b, &back, 0.006 + z);
        b.pop();
    };
    match kind {
        0 => {
            both(0xf4ede0, &[p2(-0.24, -0.72), p2(0.24, -0.72), p2(0.22, 0.0), p2(-0.22, 0.0)], 0.0);
            both(0xf4ede0, &[p2(-0.46, -0.52), p2(-0.34, -0.58), p2(-0.20, -0.12), p2(-0.22, 0.0)], 0.0);
            both(0xf4ede0, &[p2(0.34, -0.58), p2(0.46, -0.52), p2(0.22, 0.0), p2(0.20, -0.12)], 0.0);
            both(0xd9d0bc, &[p2(-0.014, -0.70), p2(0.014, -0.70), p2(0.014, -0.02), p2(-0.014, -0.02)], 0.002);
        }
        1 => {
            both(0xe6dcc6, &[p2(-0.62, -1.34), p2(0.62, -1.34), p2(0.62, 0.0), p2(-0.62, 0.0)], 0.0);
            both(0x7fa3b0, &[p2(-0.62, -1.22), p2(0.62, -1.22), p2(0.62, -1.14), p2(-0.62, -1.14)], 0.002);
            both(0x7fa3b0, &[p2(-0.62, -1.08), p2(0.62, -1.08), p2(0.62, -1.05), p2(-0.62, -1.05)], 0.002);
        }
        2 => {
            for (x, c) in [(-0.17f32, 0xc4543c), (0.17, 0x4f7f8c)] {
                both(c, &[p2(x - 0.045, -0.30), p2(x + 0.045, -0.34), p2(x + 0.045, 0.0), p2(x - 0.045, 0.0)], 0.0);
                both(c, &[p2(x - 0.045, -0.34), p2(x + 0.10, -0.42), p2(x + 0.13, -0.36), p2(x + 0.045, -0.29)], 0.0);
            }
        }
        3 => {
            both(0x5a6a80, &[p2(-0.20, -0.16), p2(0.20, -0.16), p2(0.19, 0.0), p2(-0.19, 0.0)], 0.0);
            both(0x5a6a80, &[p2(-0.23, -0.98), p2(-0.06, -0.98), p2(0.0, -0.16), p2(-0.20, -0.16)], 0.0);
            both(0x5a6a80, &[p2(0.06, -0.98), p2(0.23, -0.98), p2(0.20, -0.16), p2(0.0, -0.16)], 0.0);
        }
        _ => {
            both(0xe0a83c, &[p2(-0.24, -0.62), p2(0.24, -0.62), p2(0.24, 0.0), p2(-0.24, 0.0)], 0.0);
            both(0xf4ede0, &[p2(-0.24, -0.54), p2(0.24, -0.54), p2(0.24, -0.47), p2(-0.24, -0.47)], 0.002);
        }
    }
    b.with(beams(0xd8a468));
    let w = [0.20f32, 0.58, 0.17, 0.17, 0.21][kind];
    for x in [-w, w] {
        b.cube(v(x, 0.0, 0.0), v(0.010, 0.045, 0.012), 0.0);
    }
    b.finish()
}

// ---------------------------------------------------------------- The square at the top

/// How far the square goes back, where the steps of the tower begin, and its front.
pub(super) const SQUARE: f32 = -18.0;
pub(super) const STEPS: (f32, f32) = (-15.5, -16.6);
/// How high the landing before its doors lies over the square.
pub(super) const LANDING: f32 = PAVE + 0.45;
/// Half the width of the steps.
pub(super) const FLIGHT: f32 = 3.4;
/// The floor somebody never leaves dark, and which window.
const HIS: (usize, usize) = (14, 6);
/// How high a floor is down there and up here, and where the tower steps back.
const PODIUM: f32 = 10.8;
const STOREY: f32 = 3.3;
const BACK: f32 = -27.0;

/// Between two circles, a piece of rail.
fn arc(b: &mut Builder, c: Vec2, r: f32, from: f32, to: f32, y: f32) {
    let n = 14;
    let p = |a: f32, r: f32| v(c.x + a.cos() * r, y, c.y + a.sin() * r);
    for i in 0..n {
        let (a0, a1) = (lerp(from, to, i as f32 / n as f32), lerp(from, to, (i + 1) as f32 / n as f32));
        for s in [-0.7175f32, 0.7175] {
            for (m, t, up) in [(paint(0x5a5f66), 0.075, 0.003), (shiny(0xc2c8cc, 0.24), 0.032, 0.007)] {
                b.with(m);
                let q = [p(a0, r + s - t), p(a0, r + s + t), p(a1, r + s + t), p(a1, r + s - t)].map(|q| q + Vec3::Y * up);
                if (q[1] - q[0]).cross(q[3] - q[0]).y > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[3], q[2], q[1], q[0]) }
            }
        }
    }
}

/// A flat field of setts, in pieces.
fn setts(b: &mut Builder, x: (f32, f32), z: (f32, f32), y: f32) {
    let (n, m) = (((x.1 - x.0) / 6.0).ceil() as i32, ((z.1 - z.0) / 6.0).ceil() as i32);
    b.with(soaked(Mat::hex(SETTS, layer::COBBLE, 0.8)));
    for i in 0..n {
        for j in 0..m {
            let (a, c) = (lerp(x.0, x.1, i as f32 / n as f32), lerp(x.0, x.1, (i + 1) as f32 / n as f32));
            let (e, f) = (lerp(z.0, z.1, j as f32 / m as f32), lerp(z.0, z.1, (j + 1) as f32 / m as f32));
            let q = [(a, f), (c, f), (c, e), (a, e)].map(|q| b.vert(v(q.0, y, q.1), Vec3::Y, p2(q.0, q.1) * 1.5));
            b.quad_idx(q[0], q[1], q[2], q[3]);
        }
    }
}

/// Slabs with their joints, from corner to corner.
fn slabs(b: &mut Builder, x: (f32, f32), z: (f32, f32)) {
    b.with(soaked(paint(SLABS)));
    b.quad(v(x.0, PAVE, z.1), v(x.1, PAVE, z.1), v(x.1, PAVE, z.0), v(x.0, PAVE, z.0));
    b.with(paint(SLABS).tint(0.68));
    let up = PAVE + 0.003;
    for i in 1..((x.1 - x.0) / 1.0) as i32 {
        let q = x.0 + i as f32;
        b.quad(v(q - 0.008, up, z.1), v(q + 0.008, up, z.1), v(q + 0.008, up, z.0), v(q - 0.008, up, z.0));
    }
    let n = ((z.1 - z.0) / 0.9).round().max(1.0) as i32;
    for i in 1..n {
        let q = lerp(z.0, z.1, i as f32 / n as f32);
        b.quad(v(x.0, up, q + 0.008), v(x.1, up, q + 0.008), v(x.1, up, q - 0.008), v(x.0, up, q - 0.008));
    }
}

/// The square, its rails, and the foot of the tower. The street begins at the origin and goes down along +Z.
pub(super) fn square() -> Mesh {
    let mut b = Builder::new();
    let wide = 34.0;
    let kerb = paint(STONE);
    setts(&mut b, (-wide, wide), (-13.4, 0.0), 0.0);
    slabs(&mut b, (-wide, wide), (SQUARE, -13.4));
    b.with(kerb).cube(v(0.0, PAVE * 0.5 - 0.06, -13.32), v(wide, PAVE * 0.5 + 0.063, 0.08), 0.0);
    // The rails come round the corner on the left.
    arc(&mut b, p2(-11.0, 0.0), 11.0, 0.0, -PI * 0.5, 0.0);
    for s in [-0.7175f32, 0.7175] {
        for (m, t, up) in [(paint(0x5a5f66), 0.075f32, 0.003f32), (shiny(0xc2c8cc, 0.24), 0.032, 0.007)] {
            let z = -11.0 + s;
            b.with(m).quad(v(-wide, up, z + t), v(-11.0, up, z + t), v(-11.0, up, z - t), v(-wide, up, z - t));
        }
    }
    // Pavements round both corners.
    for s in [-1.0f32, 1.0] {
        let x = if s > 0.0 { (2.9, wide) } else { (-wide, -2.9) };
        slabs(&mut b, x, (-1.9, 0.02));
        b.with(kerb);
        b.cube(v((x.0 + x.1) * 0.5, PAVE * 0.5 - 0.06, -1.94), v((x.1 - x.0) * 0.5, PAVE * 0.5 + 0.063, 0.08), 0.0);
        b.cube(v(s * 2.94, PAVE * 0.5 - 0.06, -0.96), v(0.08, PAVE * 0.5 + 0.063, 0.98), 0.0);
        // Rows of houses along the square, beyond the two on the corners.
        b.at(v(s * 24.0, 0.0, 0.0), turn(PI));
        terrace(&mut b, 20.0, &mut Rng::new(33 + (s > 0.0) as u64), 14.0);
        b.pop();
        b.at(v(s * wide, 0.0, -20.0), turn(-s * PI * 0.5));
        terrace(&mut b, 40.0, &mut Rng::new(43 + (s > 0.0) as u64), 15.0);
        b.pop();
        // Benches for people who are early.
        b.at(v(s * 12.6, 0.0, -5.8), turn(if s > 0.0 { -2.6 } else { 2.6 }));
        b.with(boards(0xa87a4c));
        for i in 0..4 {
            b.cube(v(0.0, 0.46, -0.16 + 0.11 * i as f32), v(0.85, 0.016, 0.044), 0.006);
        }
        for i in 0..3 {
            b.cube(v(0.0, 0.62 + 0.12 * i as f32, -0.25 - 0.02 * i as f32), v(0.85, 0.042, 0.014), 0.006);
        }
        b.with(paint(IRON));
        for x in [-0.70f32, 0.70] {
            b.cube(v(x, 0.23, 0.0), v(0.025, 0.23, 0.17), 0.0);
            b.beam(v(x, 0.44, -0.20), v(x, 0.92, -0.30), 0.04, 0.03, Vec3::X, 0.0);
        }
        b.pop();
    }
    tower_foot(&mut b);
    b.finish()
}

/// Three floors of dressed stone, a flight of steps, and doors that have been polished every morning since.
fn tower_foot(b: &mut Builder) {
    let w = 21.0;
    b.push(Mat4::from_translation(v(0.0, 0.0, SQUARE)));
    let stone = courses(0xcdc3b0);
    // The great bay in the middle, and four on either side.
    let mut holes = vec![Hole { arch: 0.0, ..Hole::new(0.0, LANDING, 5.6, 4.6) }];
    for s in [-1.0f32, 1.0] {
        for i in 0..4 {
            let x = s * (5.6 + 4.1 * i as f32);
            holes.push(Hole { arch: 0.9, ..Hole::new(x, 0.95, 2.6, 4.2) });
            for k in 0..2 {
                holes.push(Hole::new(x - 0.75 + 1.5 * k as f32, 6.5, 1.05, 2.7));
            }
        }
    }
    for i in 0..4 {
        holes.push(Hole::new(-2.25 + 1.5 * i as f32, 6.5, 1.05, 2.7));
    }
    b.with(stone);
    pierced(b, (-w, w), (-0.4, PODIUM), 0.0, &holes, 1.0);
    for h in &holes {
        b.with(stone.tint(0.90));
        reveal(b, h, 0.0, 0.34);
        if h.w < 5.0 {
            b.with(glass(None));
            patch(b, &h.outline(), -0.33);
            b.with(paint(0x4a5a5c));
            b.cube(v(h.x, h.y + h.h * 0.5, -0.31), v(0.030, h.h * 0.5, 0.025), 0.0);
            for t in [0.36f32, 0.70] {
                b.cube(v(h.x, h.y + h.h * t, -0.31), v(h.w * 0.5, 0.026, 0.025), 0.0);
            }
            b.with(paint(0xd8d0c0)).cube(v(h.x, h.y - 0.06, 0.05), v(h.w * 0.5 + 0.14, 0.06, 0.13), 0.0);
        }
    }
    for y in [5.75f32, PODIUM - 0.35] {
        b.with(paint(0xd8d0c0)).cube(v(0.0, y, 0.09), v(w + 0.1, 0.16, 0.24), 0.0);
    }
    b.with(paint(0x8f9896)).quad(v(-w, PODIUM - 0.2, 0.0), v(w, PODIUM - 0.2, 0.0), v(w, PODIUM - 0.2, -34.0), v(-w, PODIUM - 0.2, -34.0));
    for s in [-1.0f32, 1.0] {
        b.at(v(s * w, 0.0, -17.0), turn(s * PI * 0.5));
        b.with(stone);
        pierced(b, (-17.0, 17.0), (-0.4, PODIUM), 0.0, &[], 1.0);
        b.pop();
    }
    // The hall one sees through the glass: a floor, a desk, a light somebody has left on.
    let (hx, hy, hz) = (2.8, LANDING, -3.6);
    b.with(paint(0xb9b2a2)).quad(v(-hx, hy, 0.0), v(hx, hy, 0.0), v(hx, hy, hz), v(-hx, hy, hz));
    b.with(paint(0xa98a62));
    b.quad(v(-hx, hy, hz), v(hx, hy, hz), v(hx, hy + 4.6, hz), v(-hx, hy + 4.6, hz));
    b.quad(v(-hx, hy, 0.0), v(-hx, hy, hz), v(-hx, hy + 4.6, hz), v(-hx, hy + 4.6, 0.0));
    b.quad(v(hx, hy, hz), v(hx, hy, 0.0), v(hx, hy + 4.6, 0.0), v(hx, hy + 4.6, hz));
    b.with(varnish(0x8a5a38)).cube(v(-1.2, hy + 0.55, hz + 0.9), v(0.95, 0.55, 0.32), 0.03);
    b.with(paint(0x3f6a5c));
    b.cube(v(1.7, hy + 0.32, hz + 0.6), v(0.22, 0.32, 0.22), 0.04);
    for i in 0..12 {
        let a = i as f32 * 2.4;
        b.tuft(v(1.7, hy + 0.62, hz + 0.6), v(a.cos() * 0.6, 1.0, a.sin() * 0.6).normalize(), v(a.cos(), 0.4, a.sin()), 0.95, 0.075, -0.14);
    }
    // Doors: two leaves of glass and brass, standing in a frame of it.
    let gold = shiny(0xd8a850, 0.30);
    b.with(gold);
    for x in [-2.74f32, -1.05, 1.05, 2.74] {
        b.cube(v(x, hy + 2.3, -0.30), v(0.050, 2.3, 0.050), 0.01);
    }
    for y in [2.35f32, 4.54] {
        b.cube(v(0.0, hy + y, -0.30), v(2.8, 0.055, 0.050), 0.01);
    }
    b.cube(v(0.0, hy + 1.16, -0.30), v(0.036, 1.16, 0.036), 0.01);
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * 0.53, hy + 0.12, -0.30), v(0.50, 0.12, 0.022), 0.0);
        b.tube(&[v(s * 0.14, hy + 0.85, -0.24), v(s * 0.14, hy + 0.90, -0.17), v(s * 0.14, hy + 1.45, -0.17), v(s * 0.14, hy + 1.50, -0.24)], &[0.016; 4], 7, 1.0, Vec3::X, true);
        // Who is at home: a brass plate each, and a bell.
        b.at(v(s * 3.55, hy + 1.45, 0.012), Quat::IDENTITY);
        b.with(gold).cube(Vec3::ZERO, v(0.42, 0.62, 0.012), 0.004);
        b.with(paint(0x4a3a2a));
        let names: [&str; 6] = if s > 0.0 { ["16 UNLET", "15 WEATHER", "14 PELL & ARDENT", "13 THERE IS NONE", "12 PELL & ARDENT", "11 PELL & ARDENT"] } else { ["BASEMENT", "NO HAWKERS", "RING ONCE", "WE HEARD YOU", "THE LIFT", "IS SLOW"] };
        for (i, n) in names.into_iter().enumerate() {
            Hand::small(0.060).fit(n, 0.74).write(b, n, p2(0.0, 0.46 - 0.185 * i as f32), 0.014);
        }
        b.pop();
    }
    // A canopy of iron, the address standing on its edge in brass, and the steps.
    b.with(gold);
    Hand::sign(0.52).write(b, "1 LONG HILL", p2(0.0, LANDING + 3.44), 2.24);
    b.with(paint(IRON));
    b.cube(v(0.0, LANDING + 3.05, 1.15), v(3.1, 0.07, 1.15), 0.02);
    for x in [-2.9f32, 2.9] {
        b.tube(&[v(x, LANDING + 5.2, 0.05), v(x, LANDING + 3.10, 2.15)], &[0.018; 2], 6, 1.0, Vec3::X, true);
    }
    let (front, back) = (STEPS.0 - SQUARE, STEPS.1 - SQUARE);
    b.with(courses(0xc6bdac));
    b.cube(v(0.0, LANDING * 0.5 - 0.1, back * 0.5), v(FLIGHT, LANDING * 0.5 + 0.1, back * 0.5), 0.0);
    let n = 3;
    for i in 0..n {
        let z = lerp(front, back, (i as f32 + 0.5) / n as f32);
        let y = PAVE + 0.15 * (i + 1) as f32 - 0.075;
        b.with(paint(0xc9c0b0)).cube(v(0.0, y - 0.15, z - 0.25), v(FLIGHT, 0.225, (front - back) / n as f32 * 0.5 + 0.25), 0.0);
        b.with(paint(0x9a927f)).cube(v(0.0, y + 0.072, z + (front - back) / n as f32 * 0.5), v(FLIGHT, 0.006, 0.012), 0.0);
    }
    for s in [-1.0f32, 1.0] {
        b.with(gold).tube(&[v(s * (FLIGHT - 0.1), PAVE + 0.80, front - 0.1), v(s * (FLIGHT - 0.1), LANDING + 0.85, back), v(s * (FLIGHT - 0.1), LANDING + 0.85, 0.3)], &[0.022; 3], 7, 1.0, Vec3::X, true);
        for (z, y) in [(front - 0.12, PAVE), (back - 0.05, LANDING)] {
            b.cylinder(v(s * (FLIGHT - 0.1), y, z), v(s * (FLIGHT - 0.1), y + 0.83, z), 0.018, 0.018, 7, false);
        }
    }
    b.pop();
}

/// The tower itself. It stands further back, and nobody has ever finished counting its windows.
pub(super) fn tower() -> Built {
    let (mut b, mut g) = (Builder::new(), Builder::new());
    let mut r = Rng::new(140);
    let (w, d) = (13.0, 9.0);
    let floors = 3..20usize;
    let y = |n: usize| PODIUM + (n - 3) as f32 * STOREY;
    let top = y(20);
    for (m, yaw, half, bays) in [(v(0.0, 0.0, BACK), 0.0f32, w, 10usize), (v(w, 0.0, BACK - d), PI * 0.5, d, 7), (v(-w, 0.0, BACK - d), -PI * 0.5, d, 7)] {
        b.at(m, turn(yaw));
        g.at(m, turn(yaw));
        let step = half * 2.0 / bays as f32;
        b.with(paint(0x7f9896)).quad(v(-half, PODIUM - 0.3, -0.02), v(half, PODIUM - 0.3, -0.02), v(half, top, -0.02), v(-half, top, -0.02));
        for n in floors.clone() {
            for i in 0..bays {
                let x = -half + (i as f32 + 0.5) * step;
                let his = yaw == 0.0 && (n, i) == HIS;
                b.with(if his { glass(Some((0xffbe5e, 2.4))) } else { glass(None) });
                field(&mut b, (x - step * 0.5 + 0.16, x + step * 0.5 - 0.16), (y(n) + 0.85, y(n) + 3.05), 0.0);
                if his {
                    b.with(lamp(0xffe6ac, 9.0)).blob(1, |d| v(x + 0.35, y(n) + 1.35, 0.03) + d * v(0.22, 0.26, 0.10));
                } else if r.chance(0.40) {
                    g.with(glass(Some([(0xffe2b0, 0.85), (0xf6e8cf, 0.8), (0xffd79a, 0.7)][r.below(3)])));
                    field(&mut g, (x - step * 0.5 + 0.16, x + step * 0.5 - 0.16), (y(n) + 0.85, y(n) + 3.05), 0.015);
                }
            }
            b.with(paint(0xc3beb2)).cube(v(0.0, y(n) + 0.36, 0.06), v(half, 0.42, 0.10), 0.0);
        }
        b.with(paint(0xcfcabd));
        for i in 0..=bays {
            let x = -half + i as f32 * step;
            b.cube(v(x, (PODIUM + top) * 0.5, 0.14), v(0.15, (top - PODIUM) * 0.5 + 0.4, 0.22), 0.0);
        }
        b.cube(v(0.0, top + 0.5, 0.0), v(half + 0.2, 0.5, 0.36), 0.0);
        b.pop();
        g.pop();
    }
    b.with(paint(0x8f9896));
    b.quad(v(-w, top + 0.4, BACK), v(w, top + 0.4, BACK), v(w, top + 0.4, BACK - d * 2.0), v(-w, top + 0.4, BACK - d * 2.0));
    b.with(paint(0xb9b4a8)).cube(v(-3.0, top + 2.2, BACK - d), v(4.0, 1.9, 3.2), 0.0);
    b.with(paint(0x5d6a70));
    for (x, h) in [(5.0f32, 7.0f32), (6.2, 5.0), (-9.0, 4.0)] {
        b.cylinder(v(x, top, BACK - 5.0), v(x, top + h, BACK - 5.0), 0.09, 0.05, 6, true);
    }
    Built { body: b.finish(), lights: g.finish() }
}

/// A clock with four faces on a post, for everybody who is late. Its hands are the game's.
pub(super) const CLOCK: Vec3 = Vec3::new(4.4, 3.62, -2.9);
pub(super) const FACE: f32 = 0.36;
pub(super) fn clock() -> Mesh {
    let mut b = Builder::new();
    let iron = paint(IRON);
    b.push(Mat4::from_translation(CLOCK.with_y(0.0)));
    b.with(iron).lathe(&[(0.24, 0.0), (0.24, 0.16), (0.13, 0.30), (0.075, 0.55), (0.060, 2.90), (0.12, 3.02), (0.06, 3.12), (0.05, 3.30)], 12, false);
    b.cube(v(0.0, CLOCK.y, 0.0), v(FACE + 0.06, FACE + 0.07, FACE + 0.06), 0.05);
    b.lathe(&[(FACE + 0.12, CLOCK.y + FACE + 0.06), (0.16, CLOCK.y + FACE + 0.30), (0.05, CLOCK.y + FACE + 0.36), (0.0, CLOCK.y + FACE + 0.62)], 12, false);
    for i in 0..4 {
        b.at(v(0.0, CLOCK.y, 0.0), turn(i as f32 * PI * 0.5));
        b.push(Mat4::from_translation(v(0.0, 0.0, FACE + 0.062)));
        dial(&mut b, FACE, -1.0, 0xd8a850, 0.0);
        b.pop();
        b.pop();
    }
    b.pop();
    b.finish()
}

/// The middle of the window behind which the lamp burns, measured like the square.
pub(super) fn his() -> Vec3 {
    v(-13.0 + (HIS.1 as f32 + 0.5) * 2.6 + 0.35, PODIUM + (HIS.0 - 3) as f32 * STOREY + 1.5, BACK + 0.4)
}

/// Three lamps on a stem, as on the bridge. The game says whether they burn.
pub(super) fn stem() -> Mesh {
    let mut b = Builder::new();
    b.with(courses(0xb9b0a0)).cube(v(0.0, 0.42, 0.0), v(0.24, 0.44, 0.24), 0.0);
    b.with(paint(STONE)).cube(v(0.0, 0.89, 0.0), v(0.29, 0.05, 0.29), 0.0);
    b.push(Mat4::from_translation(v(0.0, 0.92, 0.0)));
    candelabra(&mut b);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- The quay at the bottom

/// How wide the quay is, and how far down the water lies.
pub(super) const QUAY: f32 = 14.0;
const WATER: f32 = -3.9;

/// The street ends at the origin, and the river lies along +Z.
pub(super) fn quay() -> Mesh {
    let mut b = Builder::new();
    let wide = 60.0;
    setts(&mut b, (-wide, wide), (0.0, QUAY - 2.6), 0.0);
    slabs(&mut b, (-wide, wide), (QUAY - 2.6, QUAY));
    b.with(paint(STONE)).cube(v(0.0, PAVE * 0.5 - 0.06, QUAY - 2.68), v(wide, PAVE * 0.5 + 0.063, 0.08), 0.0);
    arc(&mut b, p2(9.0, 0.0), 9.0, PI, PI * 0.5, 0.0);
    for s in [-0.7175f32, 0.7175] {
        for (m, t, up) in [(paint(0x5a5f66), 0.075f32, 0.003f32), (shiny(0xc2c8cc, 0.24), 0.032, 0.007)] {
            let z = 9.0 + s;
            b.with(m).quad(v(9.0, up, z + t), v(wide, up, z + t), v(wide, up, z - t), v(9.0, up, z - t));
        }
    }
    for s in [-1.0f32, 1.0] {
        let x = if s > 0.0 { (2.9, wide) } else { (-wide, -2.9) };
        slabs(&mut b, x, (-0.02, 1.7));
        b.with(paint(STONE));
        b.cube(v((x.0 + x.1) * 0.5, PAVE * 0.5 - 0.06, 1.74), v((x.1 - x.0) * 0.5, PAVE * 0.5 + 0.063, 0.08), 0.0);
        b.cube(v(s * 2.94, PAVE * 0.5 - 0.06, 0.86), v(0.08, PAVE * 0.5 + 0.063, 0.88), 0.0);
        b.at(v(s * 36.8, PAVE, 0.0), Quat::IDENTITY);
        terrace(&mut b, 46.0, &mut Rng::new(53 + (s > 0.0) as u64), 11.5);
        b.pop();
    }
    let rail = railing();
    for i in 0..16 {
        b.mesh.append(&rail, Mat4::from_rotation_translation(turn(PI * 0.5), v(-30.0 + 4.0 * i as f32, PAVE, QUAY - 0.12)));
    }
    b.with(paint(0xd0c9ba)).cube(v(0.0, PAVE - 0.05, QUAY + 0.05), v(wide, 0.09, 0.30), 0.0);
    b.finish()
}

/// The river, the other bank, and the hills one never gets to. It throws no shadows.
pub(super) fn beyond() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(97);
    let (far, bank) = (190.0f32, 118.0f32);
    b.with(Mat { rough: 0.05, ..paint(0x5f8f94) });
    let n = 12;
    for i in 0..n {
        for j in 0..4 {
            let (x0, x1) = (lerp(-far, far, i as f32 / n as f32), lerp(-far, far, (i + 1) as f32 / n as f32));
            let (z0, z1) = (lerp(QUAY, bank, j as f32 / 4.0), lerp(QUAY, bank, (j + 1) as f32 / 4.0));
            b.quad(v(x0, WATER, z1), v(x1, WATER, z1), v(x1, WATER, z0), v(x0, WATER, z0));
        }
    }
    for _ in 0..150 {
        let (x, z) = (r.s() * far * 0.7, lerp(QUAY + 2.0, bank - 2.0, r.f()));
        let (l, t) = (r.range(1.0, 5.0), r.range(0.05, 0.18));
        b.with(Mat { rough: 0.05, emissive: 0.05, ..paint([0x8fbdbf, 0x4d7a82, 0xb4d4d2][r.below(3)]) });
        b.quad(v(x - l, WATER + 0.02, z), v(x, WATER + 0.02, z + t), v(x + l, WATER + 0.02, z), v(x, WATER + 0.02, z - t));
    }
    // The wall of this side, and the other side.
    b.with(courses(0xb0a792));
    b.quad(v(-far, WATER - 1.0, QUAY), v(far, WATER - 1.0, QUAY), v(far, 0.1, QUAY), v(-far, 0.1, QUAY));
    b.at(v(0.0, 0.0, bank), turn(PI));
    b.with(courses(0xb0a792));
    b.quad(v(-far, WATER - 1.0, 0.0), v(far, WATER - 1.0, 0.0), v(far, 0.4, 0.0), v(-far, 0.4, 0.0));
    b.with(paint(SLABS)).quad(v(-far, 0.4, 0.0), v(far, 0.4, 0.0), v(far, 0.4, -9.0), v(-far, 0.4, -9.0));
    b.pop();
    b.at(v(0.0, 0.4, bank + 9.0), turn(PI));
    terrace(&mut b, far * 1.5, &mut r, 12.0);
    b.pop();
    // A bridge downstream, on whose far end something is always being repaired.
    for i in 0..5 {
        let z = lerp(QUAY + 4.0, bank - 4.0, i as f32 / 4.0);
        b.with(courses(0xbcb29c)).cube(v(-66.0, WATER * 0.5 - 0.4, z), v(3.6, -WATER * 0.5 + 0.4, 1.8), 0.0);
    }
    b.with(courses(0xbcb29c)).cube(v(-66.0, 0.2, (QUAY + bank) * 0.5), v(3.6, 0.6, (bank - QUAY) * 0.5), 0.0);
    for i in 0..8 {
        let z = lerp(QUAY + 5.0, bank - 5.0, i as f32 / 7.0);
        b.with(paint(IRON)).cube(v(-62.6, 2.0, z), v(0.06, 1.4, 0.06), 0.0);
        b.with(lamp(0xffe9c0, 6.0)).blob(1, |d| v(-62.6, 3.6, z) + d * 0.30);
    }
    for (z, c, low, high) in [(300.0f32, 0x9db4b6u32, 26.0f32, 46.0f32), (262.0, 0x89a6a4, 14.0, 34.0), (226.0, 0x7d9a8c, 6.0, 22.0)] {
        b.with(paint(c));
        let n = 60;
        let ridge = |i: i32| {
            let t = i as f32 / n as f32 * TAU * 2.0;
            let q = 0.5 + 0.5 * ((t + z).sin() * 0.55 + (t * 2.7 + z * 0.3).sin() * 0.28 + (t * 6.1).sin() * 0.10);
            v(lerp(-300.0, 300.0, i as f32 / n as f32), lerp(low, high, q), z)
        };
        for i in 0..n {
            let (p, q) = (ridge(i), ridge(i + 1));
            b.quad(q.with_y(-10.0), p.with_y(-10.0), p, q);
        }
    }
    boat(&mut b, v(16.0, WATER, 34.0), 0.12, 0x3f6f8a, 15.0);
    boat(&mut b, v(-24.0, WATER, 58.0), PI + 0.1, 0xb5523c, 18.0);
    b.finish()
}

/// Roofs behind the houses, for whoever looks down on the street from above.
pub(super) fn behind() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(71);
    for s in [-1.0f32, 1.0] {
        for (z, len) in [(-26.0f32, 38.0f32), (10.0, 34.0), (41.0, 28.0)] {
            let foot = at(0.0, (z + 8.0).min(BOTTOM));
            b.at(v(foot.x * 0.5 + s * 25.0, foot.y, z), turn(-s * PI * 0.5));
            terrace(&mut b, len, &mut r, 13.5);
            b.pop();
            b.at(v(foot.x * 0.5 + s * 36.0, foot.y, z), turn(s * PI * 0.5));
            terrace(&mut b, len, &mut r, 14.5);
            b.pop();
        }
    }
    b.finish()
}
