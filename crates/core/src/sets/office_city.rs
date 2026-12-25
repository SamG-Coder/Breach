//! The city, as one sees it from the fourteenth floor and from the roof above it: rows of houses that
//! look at us, an avenue with trams, a downtown that believes in itself, a bay with a bridge, a wheel
//! and a ferry, hills behind it, and in the east the open sea.
//!
//! The origin is the pavement under the office; x is east, z south, metres are metres. Everything is
//! far away, so everything is simple.

use super::office_bits::*;
use crate::math::*;
use crate::mesh::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Pieces of the circle, so that whoever looks south does not draw the north.
pub(super) const SLICES: usize = 8;

pub(super) struct City {
    pub day: Vec<Mesh>,
    /// What shines after dark: windows, street lamps, the signs on the towers.
    pub night: Vec<Mesh>,
    pub sea: Mesh,
    pub hills: Mesh,
}

/// Where the land ends, going east, for a place so far south.
fn coast(z: f32) -> f32 {
    const LINE: [(f32, f32); 21] = [
        (-3000.0, 1000.0), (-1200.0, 640.0), (-600.0, 440.0), (-250.0, 335.0), (0.0, 268.0), (130.0, 236.0), (230.0, 178.0), (320.0, 92.0),
        (400.0, 8.0), (500.0, -96.0), (620.0, -168.0), (760.0, -190.0), (900.0, -150.0), (1000.0, -10.0), (1080.0, 128.0), (1130.0, 196.0),
        (1200.0, 140.0), (1300.0, -90.0), (1500.0, -480.0), (2200.0, -1300.0), (3000.0, -2000.0),
    ];
    let i = LINE.iter().rposition(|p| p.0 <= z).unwrap_or(0).min(LINE.len() - 2);
    let (a, b) = (LINE[i], LINE[i + 1]);
    lerp(a.1, b.1, saturate((z - a.0) / (b.0 - a.0)))
}
fn land(p: Vec2, room: f32) -> bool {
    [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)].iter().all(|(x, z)| p.x + x * room < coast(p.y + z * room))
}
/// The middle of the avenue, and how much of it stays free of houses.
const AVENUE: f32 = -29.0;
const WIDE: f32 = 17.0;
/// Two trams share it.
pub(super) const TRACKS: [f32; 2] = [AVENUE - 2.4, AVENUE + 2.4];
pub(super) const TRACK_ENDS: (f32, f32) = (46.0, 352.0);

const WALLS: [u32; 8] = [0xf2e7d2, 0xe9d2b4, 0xdcb79a, 0xcdd8d8, 0xece7de, 0xc8d3c4, 0xe7c7a4, 0xd8dfe2];
const TILES: [u32; 4] = [0xc67a5c, 0xb96d54, 0xd08c68, 0xa9695a];
const FLATS: [u32; 5] = [0xb4bcbd, 0xa7b1b4, 0xc7c5bb, 0x9fb79a, 0xbfae9a];
const PANES: [u32; 3] = [0x7f9cad, 0x90b0bd, 0x6f8c9f];
/// Who is at home, and under what kind of lamp.
const ROOMS: [(u32, f32); 5] = [(0xffcf86, 1.15), (0xffe0ae, 1.25), (0xffbd72, 0.95), (0xdfeaff, 0.95), (0xffd796, 1.35)];

struct Maker {
    day: Vec<Builder>,
    night: Vec<Builder>,
    r: Rng,
}

impl Maker {
    fn slice(p: Vec3) -> usize {
        (((p.x.atan2(p.z) / TAU + 0.5) * SLICES as f32) as usize).min(SLICES - 1)
    }

    /// The windows of one side, up to height `h`. Near ones are windows, far ones are stripes.
    fn windows(&mut self, k: usize, f: Face, w: f32, h: f32, far: f32, rows: f32, lit: f32) {
        let floors = ((h - 1.2) / rows).floor().max(1.0) as i32;
        let glass = PANES[self.r.below(3)];
        let step = if far < 210.0 { 2.9 } else if far < 380.0 { 4.4 } else { 7.0 };
        let n = ((w - 1.0) / step).floor().max(1.0) as i32;
        let step = (w - 1.0) / n as f32;
        for i in 0..floors {
            let y = 1.3 + rows * i as f32;
            let top = (y + rows * 0.56).min(h - 0.5);
            if i == 0 {
                // Shops.
                self.day[k].with(paint([0x8a6f5c, 0x6f8c8a, 0x9a8a78][self.r.below(3)]));
                f.pane(&mut self.day[k], (-w * 0.46, w * 0.46), (0.3, 2.9), 0.06);
                if self.r.chance(0.7) {
                    self.night[k].with(Mat::glow(ROOMS[self.r.below(5)].0, 1.1));
                    f.pane(&mut self.night[k], (-w * 0.40, w * self.r.range(0.1, 0.4)), (0.6, 2.5), 0.12);
                }
                continue;
            }
            self.day[k].with(paint(glass).tint(0.94 + 0.12 * self.r.f()));
            if far > 420.0 {
                f.pane(&mut self.day[k], (-w * 0.46, w * 0.46), (y, top), 0.06);
            }
            for j in 0..n {
                let x = (j as f32 + 0.5 - n as f32 * 0.5) * step;
                let half = step * 0.31;
                if far <= 420.0 {
                    f.pane(&mut self.day[k], (x - half, x + half), (y, top), 0.06);
                }
                if self.r.chance(lit) {
                    let (c, g) = ROOMS[self.r.below(5)];
                    self.night[k].with(Mat::glow(c, g * self.r.range(0.55, 1.0)));
                    f.pane(&mut self.night[k], (x - half, x + half), (y, top), 0.14);
                }
            }
        }
    }

    /// A house of `h` metres that stands square to the streets.
    fn house(&mut self, c: Vec2, w: f32, d: f32, h: f32) {
        let far = c.length();
        let k = Self::slice(v(c.x, 0.0, c.y));
        let color = WALLS[self.r.below(8)];
        let at = v(c.x, 0.0, c.y);
        let tiled = h < 24.0 && self.r.chance(0.42);
        let b = &mut self.day[k];
        b.with(paint(color));
        b.cube(at + v(0.0, h * 0.5, 0.0), v(w * 0.5, h * 0.5, d * 0.5), 0.0);
        if tiled {
            // A roof with its ridge along the longer side.
            let c = TILES[self.r.below(4)];
            let b = &mut self.day[k];
            b.with(paint(c));
            let (along, across) = if w > d { (Vec3::X * w * 0.5, Vec3::Z * d * 0.5) } else { (Vec3::Z * d * 0.5, -Vec3::X * w * 0.5) };
            let rise = Vec3::Y * across.length() * 0.62;
            let y = at + Vec3::Y * h;
            let hip = 0.72;
            let (a, c, e, g) = (y - along * 1.04 + across * 1.08, y + along * 1.04 + across * 1.08, y + along * 1.04 - across * 1.08, y - along * 1.04 - across * 1.08);
            let (p, q) = (y + rise - along * hip, y + rise + along * hip);
            b.quad(a, c, q, p);
            b.quad(e, g, p, q);
            b.tri3(c, e, q);
            b.tri3(g, a, p);
            if far < 260.0 {
                b.with(paint(0xcaa48c));
                let s = y + rise * 0.7 + along * 0.4 + across * 0.35;
                b.cube(s, v(0.5, 1.4, 0.5), 0.0);
            }
        } else {
            let c = FLATS[self.r.below(5)];
            let b = &mut self.day[k];
            b.with(paint(c));
            mat(b, at.x - w * 0.5 + 0.5, at.x + w * 0.5 - 0.5, at.z - d * 0.5 + 0.5, at.z + d * 0.5 - 0.5, h + 0.05);
            if far < 420.0 {
                for _ in 0..self.r.below(4) + 1 {
                    let q = at + v(self.r.s() * w * 0.32, h, self.r.s() * d * 0.32);
                    let s = v(self.r.range(0.9, 2.6), self.r.range(0.6, 1.5), self.r.range(0.9, 2.2));
                    let b = &mut self.day[k];
                    b.with(paint([0xd6d8d2, 0xb9c1c2, 0xcdbba6][self.r.below(3)]));
                    b.cube(q + Vec3::Y * s.y, s, 0.0);
                }
                if self.r.chance(0.22) && far < 330.0 {
                    let q = at + v(self.r.s() * w * 0.25, h, self.r.s() * d * 0.25);
                    let b = &mut self.day[k];
                    b.with(paint(0xa98766)).cylinder(q + Vec3::Y * 1.6, q + Vec3::Y * 4.4, 1.5, 1.5, 9, true);
                    b.with(paint(0x8d9599)).cylinder(q + Vec3::Y * 4.4, q + Vec3::Y * 5.4, 1.65, 0.1, 9, false);
                    b.with(paint(0x7b868b));
                    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        b.cube(q + v(x, 0.8, z), v(0.12, 0.8, 0.12), 0.0);
                    }
                }
            }
        }
        for n in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            // Only the sides that look at us. The others are nobody's business.
            if n.dot(-at) < far * 0.12 {
                continue;
            }
            let (wide, deep) = if n.x.abs() > 0.5 { (d, w) } else { (w, d) };
            let f = Face::new(at + n * deep * 0.5, n);
            self.windows(k, f, wide, h, far, 3.1, 0.30);
        }
    }

    /// Somebody's idea of a skyline: bodies that get narrower, a crown, now and then a mast.
    fn tower(&mut self, c: Vec2, w: f32, d: f32, h: f32, style: usize, color: u32) {
        let far = c.length();
        let k = Self::slice(v(c.x, 0.0, c.y));
        let at = v(c.x, 0.0, c.y);
        let parts: Vec<(f32, f32, f32)> = match style {
            0 => vec![(0.0, h * 0.62, 1.0), (h * 0.62, h * 0.86, 0.78), (h * 0.86, h, 0.52)],
            1 => vec![(0.0, h, 1.0)],
            _ => vec![(0.0, h * 0.94, 1.0), (h * 0.94, h, 0.6)],
        };
        for (y0, y1, s) in parts {
            let b = &mut self.day[k];
            b.with(paint(color));
            if style == 2 {
                b.at(at, Quat::IDENTITY);
                b.cylinder(v(0.0, y0, 0.0), v(0.0, y1, 0.0), w * 0.5 * s, w * 0.5 * s, 28, true);
                b.pop();
                // Belts of glass all round.
                for i in 0..((y1 - y0) / 3.4) as i32 {
                    let y = y0 + 1.2 + 3.4 * i as f32;
                    let b = &mut self.day[k];
                    b.with(paint(PANES[(i % 2) as usize]));
                    b.at(at, Quat::IDENTITY);
                    b.lathe(&[(w * 0.5 * s + 0.08, y), (w * 0.5 * s + 0.08, y + 1.9)], 28, true);
                    b.pop();
                    for q in 0..14 {
                        if self.r.chance(0.34) {
                            let a = (q as f32 + 0.5) / 14.0 * TAU;
                            let n = v(a.sin(), 0.0, a.cos());
                            let f = Face::new(at + n * (w * 0.5 * s + 0.25), n);
                            let (c, g) = ROOMS[self.r.below(5)];
                            self.night[k].with(Mat::glow(c, g * 0.9));
                            f.pane(&mut self.night[k], (-1.7, 1.7), (y, y + 1.9), 0.0);
                        }
                    }
                }
                continue;
            }
            b.cube(at + v(0.0, (y0 + y1) * 0.5, 0.0), v(w * 0.5 * s, (y1 - y0) * 0.5, d * 0.5 * s), 0.0);
            b.with(paint(color).tint(0.72));
            mat(b, at.x - w * 0.5 * s + 0.6, at.x + w * 0.5 * s - 0.6, at.z - d * 0.5 * s + 0.6, at.z + d * 0.5 * s - 0.6, y1 + 0.06);
            for n in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                if n.dot(-at) < far * 0.12 {
                    continue;
                }
                let (wide, deep) = if n.x.abs() > 0.5 { (d * s, w * s) } else { (w * s, d * s) };
                let f = Face::new(at + n * deep * 0.5 + Vec3::Y * y0, n);
                self.windows(k, f, wide, y1 - y0, if style == 1 { 500.0 } else { far.min(300.0) }, 3.5, 0.40);
                // Ribs from the pavement to the top.
                let b = &mut self.day[k];
                b.with(paint(color).tint(1.12));
                if style == 0 {
                    for i in 0..=3 {
                        let x = (i as f32 / 3.0 - 0.5) * (wide - 0.8);
                        f.pane(b, (x - 0.4, x + 0.4), (0.0, y1 - y0), 0.24);
                    }
                } else {
                    // A slab has a spine of stairs, sharp corners, and a crown somebody was proud of.
                    f.pane(b, (-wide * 0.5, -wide * 0.5 + 0.9), (0.0, y1 - y0), 0.24);
                    f.pane(b, (wide * 0.5 - 0.9, wide * 0.5), (0.0, y1 - y0), 0.24);
                    f.pane(b, (wide * 0.12, wide * 0.26), (0.0, y1 - y0), 0.26);
                    b.with(paint(0xd98c64));
                    f.pane(b, (-wide * 0.5, wide * 0.5), (y1 - y0 - 4.6, y1 - y0 - 1.0), 0.30);
                }
            }
        }
        if h > 80.0 {
            let b = &mut self.day[k];
            b.with(paint(0xd8dcdd));
            b.cylinder(at + Vec3::Y * h, at + Vec3::Y * (h * 1.22), 0.8, 0.25, 6, false);
            self.night[k].with(Mat::glow(0xff4b3a, 5.0));
            self.night[k].cube(at + Vec3::Y * (h * 1.22 + 0.8), Vec3::splat(0.9), 0.0);
        }
    }

    fn tree(&mut self, at: Vec3, s: f32) {
        let k = Self::slice(at);
        let c = [0x7fae78, 0x6c9f70, 0x93bb7c][self.r.below(3)];
        let b = &mut self.day[k];
        b.with(paint(c));
        b.push(Mat4::from_translation(at + Vec3::Y * s * 1.05) * Mat4::from_scale(v(s * 0.72, s * 0.85, s * 0.72)));
        b.blob(1, |d| d);
        b.pop();
        b.with(paint(0x8a7460)).cylinder(at, at + Vec3::Y * s * 0.5, s * 0.09, s * 0.08, 5, false);
    }

    /// A lamp in the street: by day hardly there, by night all one sees.
    fn street_lamp(&mut self, at: Vec3) {
        let k = Self::slice(at);
        self.day[k].with(paint(0x74858c)).cylinder(at, at + Vec3::Y * 7.0, 0.16, 0.10, 4, false);
        self.night[k].with(Mat::glow(0xffc27a, 6.0)).cube(at + Vec3::Y * 7.0, v(0.55, 0.28, 0.55), 0.0);
    }
}

/// How high the hills stand behind it all, and how green they are.
fn hill(p: Vec2) -> f32 {
    let far = p.length();
    let inland = saturate((coast(p.y) - p.x) / 260.0);
    let west = 0.55 + 0.75 * saturate(-p.x / 1500.0) + 0.30 * saturate(-p.y / 1800.0);
    // The headland with the lighthouse has hills of its own.
    let head = (1.0 - (p - Vec2::new(-60.0, 1130.0)).length() / 330.0).max(0.0);
    let k = 0.5 + 0.5 * fbm2(p.x / 520.0 + 3.0, p.y / 520.0 - 7.0, 4, 0.5, 91);
    let ridge = ridged2(p.x / 900.0, p.y / 900.0 + 4.0, 3, 17);
    smoothstep(720.0, 1700.0, far) * inland * west * (70.0 * k + 190.0 * ridge * ridge) + head.sqrt() * inland.max(saturate((coast(p.y) - p.x) / 60.0)) * (34.0 + 30.0 * k)
}

pub(super) fn city() -> City {
    let mut m = Maker { day: (0..SLICES).map(|_| Builder::new()).collect(), night: (0..SLICES).map(|_| Builder::new()).collect(), r: Rng::new(1407) };

    // ---- Downtown, placed by hand, because chance has no sense for silhouettes.
    let towers: [(f32, f32, f32, f32, f32, usize, u32); 13] = [
        (-116.0, 252.0, 25.0, 23.0, 98.0, 0, 0xe8d8bf),
        (-74.0, 322.0, 23.0, 23.0, 80.0, 2, 0xdfe6e8),
        (-172.0, 306.0, 28.0, 19.0, 114.0, 1, 0xc3d3d8),
        (-204.0, 210.0, 23.0, 23.0, 86.0, 0, 0xdab89c),
        (-236.0, 356.0, 25.0, 25.0, 132.0, 0, 0xe6e2d8),
        (-292.0, 262.0, 30.0, 18.0, 92.0, 1, 0xb9cbd0),
        (-150.0, 398.0, 21.0, 21.0, 74.0, 1, 0xe3cfb0),
        (116.0, 204.0, 20.0, 17.0, 76.0, 1, 0xf0e8d8),
        (150.0, 178.0, 20.0, 17.0, 67.0, 1, 0xf0e8d8),
        (-352.0, 372.0, 24.0, 24.0, 104.0, 2, 0xdcd2c0),
        (190.0, -96.0, 24.0, 20.0, 82.0, 0, 0xe4d9c6),
        (-262.0, -214.0, 26.0, 22.0, 96.0, 0, 0xd6dcda),
        (72.0, -286.0, 24.0, 24.0, 88.0, 2, 0xe6dac4),
    ];
    for (x, z, w, d, h, style, c) in towers {
        m.tower(Vec2::new(x, z), w, d, h, style, c);
    }
    let taken = |p: Vec2, s: f32| towers.iter().any(|t| (p.x - t.0).abs() < (t.2 + s) * 0.5 + 3.0 && (p.y - t.1).abs() < (t.3 + s) * 0.5 + 3.0);

    // ---- Blocks of houses. The first rows stay low, or there would be no view.
    let (px, pz) = (58.0f32, 66.0f32);
    for i in -15i32..=9 {
        for k in -13i32..=11 {
            let c = Vec2::new(i as f32 * px, k as f32 * pz);
            let far = c.length();
            if far > 760.0 || (i == 0 && k == 0) || !land(c, 34.0) {
                continue;
            }
            // Two parks, where the city breathes.
            let park = (i == 1 && k == 3) || (i == -4 && k == 1) || (i == -2 && k == -3);
            if park {
                for _ in 0..15 {
                    let q = c + Vec2::new(m.r.s() * 21.0, m.r.s() * 25.0);
                    let s = m.r.range(4.5, 7.5);
                    m.tree(v(q.x, 0.0, q.y), s);
                }
                let s = Maker::slice(v(c.x, 0.0, c.y));
                m.day[s].with(paint(0xa9c98a));
                mat(&mut m.day[s], c.x - 24.0, c.x + 24.0, c.y - 28.0, c.y + 28.0, 0.12);
                continue;
            }
            let (nx, nz) = if m.r.chance(0.6) { (2, 2) } else { (3, 2) };
            for a in 0..nx {
                for e in 0..nz {
                    let (w, d) = (46.0 / nx as f32 - 1.0, 54.0 / nz as f32 - 1.5);
                    let q = c + Vec2::new((a as f32 + 0.5) * 46.0 / nx as f32 - 23.0, (e as f32 + 0.5) * 54.0 / nz as f32 - 27.0);
                    if (q.x - AVENUE).abs() < WIDE + w * 0.5 || taken(q, w) || !land(q, 16.0) {
                        continue;
                    }
                    let near = smoothstep(230.0, 70.0, far);
                    let high = (13.0 + 17.0 * m.r.f() + 10.0 * m.r.f() * smoothstep(120.0, 300.0, far)) * (1.0 - 0.28 * near);
                    let (w, d) = (w - m.r.f() * 2.0, d - m.r.f() * 2.0);
                    m.house(q, w, d, high);
                }
            }
        }
    }

    // ---- The avenue: trees and lamps down both sides as far as the water.
    let mut z = 34.0;
    while z < 372.0 {
        for s in [-1.0f32, 1.0] {
            let size = m.r.range(3.6, 4.6);
            m.tree(v(AVENUE + s * 11.2, 0.0, z), size);
            m.street_lamp(v(AVENUE + s * 7.6, 0.0, z + 6.5));
        }
        z += 13.0;
    }
    // And along the water.
    for i in 0..46 {
        let z = -420.0 + 20.0 * i as f32;
        m.street_lamp(v(coast(z) - 7.0, 0.0, z));
        if i % 2 == 0 {
            let s = m.r.range(3.4, 4.8);
            m.tree(v(coast(z + 9.0) - 13.0, 0.0, z + 9.0), s);
        }
    }

    // ---- The ground: pavement-coloured streets, darker roads, rails, a quay.
    {
        let step = 40.0;
        for i in -38..38 {
            let (z0, z1) = (i as f32 * step, (i + 1) as f32 * step);
            let (c0, c1) = (coast(z0), coast(z1));
            let k = Maker::slice(v(if c0.min(c1) < 0.0 { -200.0 } else { 0.0 }, 0.0, z0 + step * 0.5));
            let b = &mut m.day[k];
            b.with(paint(if z0.abs() > 760.0 { 0x9dbb8c } else { 0xcfcabd }));
            b.quad(v(-1500.0, 0.0, z1), v(c1, 0.0, z1), v(c0, 0.0, z0), v(-1500.0, 0.0, z0));
            // The quay has a pale edge, and its wall stands in the water.
            b.with(paint(0xeee6d4));
            b.quad(v(c1 - 3.0, 0.15, z1), v(c1, 0.15, z1), v(c0, 0.15, z0), v(c0 - 3.0, 0.15, z0));
        }
        for i in -15i32..=9 {
            let x = (i as f32 + 0.5) * px;
            let k = Maker::slice(v(x, 0.0, 200.0));
            let end = (-8..18).map(|q| q as f32 * 40.0).take_while(|z| x + 8.0 < coast(*z)).last().unwrap_or(0.0);
            m.day[k].with(paint(0xa9adab));
            let half = if (x - AVENUE).abs() < 2.0 { 13.0 } else { 4.2 };
            mat(&mut m.day[k], x - half, x + half, -300.0, end, 0.05);
        }
        for i in -11i32..=11 {
            let z = (i as f32 + 0.5) * pz;
            let k = Maker::slice(v(-100.0, 0.0, z));
            m.day[k].with(paint(0xa9adab));
            mat(&mut m.day[k], -800.0, coast(z).min(coast(z + 5.0)) - 6.0, z - 4.2, z + 4.2, 0.06);
        }
        let k = Maker::slice(v(AVENUE, 0.0, 200.0));
        let b = &mut m.day[k];
        // Grass between the rails, which somebody has to mow at four in the morning.
        b.with(paint(0x9fc084));
        mat(b, AVENUE - 4.6, AVENUE + 4.6, 34.0, 366.0, 0.09);
        b.with(paint(0x8f9896));
        for t in TRACKS {
            for s in [-0.75f32, 0.75] {
                mat(b, t + s - 0.09, t + s + 0.09, 34.0, 366.0, 0.13);
            }
        }
        let mut r = Rng::new(8);
        for _ in 0..70 {
            let (x, z) = if r.chance(0.5) { (AVENUE + 9.4 * if r.chance(0.5) { 1.0 } else { -1.0 }, r.range(36.0, 350.0)) } else { ((r.below(8) as f32 - 4.5) * px + 3.0, r.range(-60.0, 320.0)) };
            if !land(Vec2::new(x, z), 9.0) {
                continue;
            }
            let b = &mut m.day[Maker::slice(v(x, 0.0, z))];
            b.with(paint([0xf0ece2, 0xc4665a, 0x6f97a6, 0xe0b45e, 0x9aa6aa][r.below(5)]));
            b.cube(v(x, 0.62, z), v(0.9, 0.42, 2.1), 0.0);
            b.cube(v(x, 1.20, z), v(0.78, 0.30, 1.2), 0.0);
        }
    }

    // ---- The harbour in the east: sheds, cranes, somebody's containers.
    {
        for (i, z) in [-250.0f32, -170.0, -96.0, -22.0, 52.0].into_iter().enumerate() {
            let x = coast(z) - 21.0;
            let k = Maker::slice(v(x, 0.0, z));
            let b = &mut m.day[k];
            b.with(paint([0xd2a184, 0xb9c4c0, 0xd8c9a8, 0x9fb4b8, 0xc99a80][i]));
            b.cube(v(x - 16.0, 5.0, z), v(12.0, 5.0, 26.0), 0.0);
            b.with(paint(0x8f9ca0));
            b.at(v(x - 16.0, 10.0, z), Quat::IDENTITY);
            b.prism(&[Vec2::new(-12.6, 0.0), Vec2::new(12.6, 0.0), Vec2::new(0.0, 4.2)], -26.4, 26.4);
            b.pop();
            // A crane with its arm over the water.
            if i % 2 == 0 {
                let q = v(coast(z + 20.0) - 6.0, 0.0, z + 20.0);
                b.with(paint(0xe07a4f));
                for (dx, dz) in [(-4.0f32, -4.0f32), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)] {
                    b.beam(q + v(dx, 0.0, dz), q + v(dx * 0.4, 24.0, dz * 0.4), 0.9, 0.9, Vec3::Z, 0.0);
                }
                b.cube(q + v(0.0, 25.0, 0.0), v(3.0, 2.0, 3.0), 0.0);
                b.beam(q + v(-12.0, 30.0, 0.0), q + v(30.0, 34.0, 0.0), 1.3, 1.6, Vec3::Y, 0.0);
                b.beam(q + v(0.0, 25.0, 0.0), q + v(2.0, 44.0, 0.0), 1.0, 1.0, Vec3::Z, 0.0);
                b.beam(q + v(2.0, 44.0, 0.0), q + v(27.0, 34.0, 0.0), 0.3, 0.3, Vec3::Y, 0.0);
                m.night[k].with(Mat::glow(0xff4b3a, 5.0)).cube(q + v(2.0, 45.0, 0.0), Vec3::splat(0.7), 0.0);
            }
            let mut r = Rng::new(60 + i as u64);
            for n in 0..14 {
                let c = [0xc4665a, 0x6f97a6, 0xe0b45e, 0x7fae90, 0xe9e2d2][r.below(5)];
                m.day[k].with(paint(c)).cube(v(coast(z) - 9.0 - 6.4 * (n % 2) as f32, 1.4 + 2.7 * (n / 8) as f32, z - 24.0 + 6.6 * (n % 7) as f32), v(1.3, 1.3, 3.0), 0.0);
            }
        }
    }

    // ---- The bridge over the bay, all white, and the lighthouse on the headland.
    {
        let (a, e) = (v(74.0, 0.0, 338.0), v(142.0, 0.0, 1082.0));
        let k = Maker::slice(v(100.0, 0.0, 700.0));
        let b = &mut m.day[k];
        let p = |t: f32| a.lerp(e, t) + Vec3::Y * (15.0 + 13.0 * (t * PI).sin());
        b.with(paint(0xf0ece2));
        for i in 0..24 {
            b.beam(p(i as f32 / 24.0), p((i + 1) as f32 / 24.0), 9.0, 1.7, Vec3::Y, 0.0);
        }
        for t in [0.30f32, 0.70] {
            let q = p(t);
            let side = (e - a).normalize().cross(Vec3::Y);
            for s in [-1.0f32, 1.0] {
                b.beam(q.with_y(0.0) + side * s * 9.0, q + side * s * 6.0 + Vec3::Y * 12.0, 3.2, 3.2, Vec3::Z, 0.0);
                b.beam(q + side * s * 6.0 + Vec3::Y * 12.0, q.with_y(104.0) + side * s * 1.4, 2.8, 2.8, Vec3::Z, 0.0);
            }
            for d in 1..=8 {
                for s in [-1.0f32, 1.0] {
                    let foot = p(t + s * d as f32 * 0.036);
                    b.beam(q.with_y(102.0 - 5.0 * d as f32), foot, 0.75, 0.75, Vec3::Y, 0.0);
                }
            }
            m.night[k].with(Mat::glow(0xff4b3a, 6.0)).cube(q.with_y(106.0), Vec3::splat(1.3), 0.0);
        }
        for i in 1..30 {
            m.night[k].with(Mat::glow(0xffd08a, 5.0)).cube(p(i as f32 / 30.0) + Vec3::Y * 3.4, v(0.8, 0.5, 0.8), 0.0);
        }
        let q = v(150.0, 0.0, 1124.0);
        let q = q.with_y(hill(Vec2::new(q.x, q.z)) - 1.0);
        let b = &mut m.day[k];
        for i in 0..5 {
            let r = |y: f32| 5.2 - 1.9 * y / 40.0;
            let (y0, y1) = (8.0 * i as f32, 8.0 * (i + 1) as f32);
            b.with(paint(if i % 2 == 0 { 0xf4efe4 } else { 0xd4604c })).cylinder(q + Vec3::Y * y0, q + Vec3::Y * y1, r(y0), r(y1), 12, false);
        }
        b.with(paint(0xd4604c)).cylinder(q + Vec3::Y * 40.0, q + Vec3::Y * 41.5, 4.6, 4.6, 12, true);
        b.with(paint(0xbfd8dc)).cylinder(q + Vec3::Y * 41.5, q + Vec3::Y * 46.0, 2.6, 2.6, 10, true);
        b.with(paint(0xd4604c)).cylinder(q + Vec3::Y * 46.0, q + Vec3::Y * 50.0, 3.2, 0.2, 12, false);
        m.night[k].with(Mat::glow(0xfff0c0, 10.0)).cube(q + Vec3::Y * 44.0, Vec3::splat(2.7), 0.0);
        // A pier for the wheel.
        let k = Maker::slice(WHEEL);
        let b = &mut m.day[k];
        b.with(paint(0xe4dac6));
        b.cube(v(WHEEL.x, 0.6, WHEEL.z), v(24.0, 0.6, 13.0), 0.0);
        b.with(paint(0xf0ece2));
        for s in [-1.0f32, 1.0] {
            for x in [-13.0f32, 13.0] {
                b.beam(v(WHEEL.x + x, 0.0, WHEEL.z + s * 6.0), WHEEL + v(0.0, 0.0, s * 2.6), 1.0, 1.0, Vec3::Z, 0.0);
            }
        }
        for i in 0..4 {
            b.with(paint([0xd4604c, 0xf0ece2, 0x5f918f, 0xe0b45e][i])).cube(v(WHEEL.x - 18.0 + 5.0 * i as f32, 2.8, WHEEL.z + 9.0), v(2.0, 1.6, 2.0), 0.0);
        }
    }

    // ---- Hills, in rings, with houses where the view is best. Beyond them, blue ones.
    let hills = {
        let mut b = Builder::new();
        const N: usize = 120;
        let rings = [700.0f32, 800.0, 900.0, 1010.0, 1130.0, 1270.0, 1430.0, 1620.0, 1850.0, 2150.0, 2600.0];
        let start = b.mesh.verts.len() as u32;
        let p = |i: usize, r: f32| { let a = i as f32 / N as f32 * TAU; Vec2::new(a.sin(), a.cos()) * r };
        // How high the ground lies that was really laid there, between the rings and their corners.
        let lies = |q: Vec2| {
            let far = q.length();
            let k = rings.iter().rposition(|r| *r <= far).unwrap_or(0).min(rings.len() - 2);
            let a = (q.x.atan2(q.y) / TAU).rem_euclid(1.0) * N as f32;
            let (i, t) = (a as usize, saturate((far - rings[k]) / (rings[k + 1] - rings[k])));
            let edge = |r: f32| lerp(hill(p(i, r)), hill(p(i + 1, r)), a.fract());
            lerp(edge(rings[k]), edge(rings[k + 1]), t)
        };
        for r in rings {
            for i in 0..=N {
                let q = p(i, r);
                // Beyond the coast it dives under the water.
                let y = if q.x < coast(q.y) { hill(q) } else { -30.0 };
                let e = 24.0;
                let n = v(hill(q - Vec2::X * e) - hill(q + Vec2::X * e), 2.0 * e, hill(q - Vec2::Y * e) - hill(q + Vec2::Y * e)).normalize();
                let k = fbm2(q.x / 170.0, q.y / 170.0, 3, 0.5, 5);
                let c = hex(0x86b07c).lerp(hex(0x5f9a7c), smoothstep(-0.05, 0.12, k)).lerp(hex(0xb9c98c), smoothstep(0.14, 0.24, -k));
                b.with(Mat { color: c, ..paint(0) });
                b.vert(v(q.x, y, q.y), n, Vec2::ZERO);
            }
        }
        for r in 0..rings.len() - 1 {
            for i in 0..N {
                let a = start + (r * (N + 1) + i) as u32;
                let w = N as u32 + 1;
                b.quad_idx(a, a + w, a + w + 1, a + 1);
            }
        }
        let mut r = Rng::new(33);
        for _ in 0..520 {
            let a = r.f() * TAU;
            let q = Vec2::new(a.sin(), a.cos()) * r.range(740.0, 1500.0);
            let y = lies(q) - 1.2;
            if q.x + 12.0 > coast(q.y) || y > 120.0 || y < 2.0 {
                continue;
            }
            let s = r.range(3.5, 6.0);
            b.with(paint(WALLS[r.below(8)])).cube(v(q.x, y + s * 0.4, q.y), v(s, s * 0.8, s * 0.8), 0.0);
            b.with(paint(TILES[r.below(4)]));
            b.at(v(q.x, y + s * 1.2, q.y), Quat::IDENTITY);
            b.prism(&[Vec2::new(-s * 1.1, 0.0), Vec2::new(s * 1.1, 0.0), Vec2::new(0.0, s * 0.7)], -s * 0.9, s * 0.9);
            b.pop();
        }
        // The mast every city by the sea has on the hill in the west.
        let q = Vec2::new(-1010.0, 560.0);
        let y = lies(q) - 1.0;
        for i in 0..6 {
            b.with(paint(if i % 2 == 0 { 0xd4604c } else { 0xf4efe4 }));
            b.cylinder(v(q.x, y + 24.0 * i as f32, q.y), v(q.x, y + 24.0 * (i + 1) as f32, q.y), 3.6 - 0.55 * i as f32, 3.05 - 0.55 * i as f32, 6, false);
        }
        // Mountains nobody has the time to visit.
        for (dist, high, c, seed) in [(3600.0f32, 330.0f32, 0x8fb0b8, 3u32), (3000.0, 210.0, 0x7fa6a4, 9)] {
            let n = 220;
            let top = |i: usize| {
                let a = i as f32 / n as f32 * TAU;
                let q = Vec2::new(a.sin(), a.cos());
                // Open water between the east and the south-south-east.
                let open = smoothstep(0.26, 0.05, (((a - 1.02) / TAU + 0.5).rem_euclid(1.0) - 0.5).abs() * 2.0);
                let h = high * (0.35 + 0.65 * ridged2(q.x * 3.1 + seed as f32, q.y * 3.1, 4, seed)) * (1.0 - open);
                (q * dist, h - 60.0 * open)
            };
            b.with(paint(c));
            for i in 0..n {
                let ((p, a), (q, d)) = (top(i), top(i + 1));
                let back = |p: Vec2, h: f32| v(p.x, h, p.y) * v(1.10, 1.0, 1.10);
                b.quad(v(q.x, -80.0, q.y), v(p.x, -80.0, p.y), back(p, a), back(q, d));
            }
        }
        b.finish()
    };

    City {
        day: m.day.into_iter().map(Builder::finish).collect(),
        night: m.night.into_iter().map(Builder::finish).collect(),
        sea: sea(),
        hills,
    }
}

/// The water: smooth, so that the sky lies on it, with strokes of a lighter blue where a wind goes.
fn sea() -> Mesh {
    let mut b = Builder::new();
    let deep = Mat { ..Mat::hex(0x4f93a6, layer::NONE, 0.26) };
    b.with(deep);
    let y = -2.2;
    for i in 0..18 {
        for k in 0..20 {
            // Small squares near us, big ones far out.
            let f = |t: f32, a: f32, c: f32| a + (c - a) * t * t.abs().sqrt();
            let (x0, x1) = (f(i as f32 / 18.0, -260.0, 5200.0), f((i + 1) as f32 / 18.0, -260.0, 5200.0));
            let (z0, z1) = (f(k as f32 / 10.0 - 1.0, 0.0, 5200.0), f((k + 1) as f32 / 10.0 - 1.0, 0.0, 5200.0));
            mat(&mut b, x0, x1, z0, z1, y);
        }
    }
    // And on, as far as there is a horizon.
    let (near, far) = (5200.0f32, 60000.0f32);
    for (x, z) in [((-far, far), (near, far)), ((-far, far), (-far, -near)), ((near, far), (-near, near))] {
        mat(&mut b, x.0, x.1, z.0, z.1, y);
    }
    let mut r = Rng::new(21);
    for _ in 0..340 {
        let a = r.range(-0.4, 2.9);
        let far = 330.0 + 1700.0 * r.f() * r.f();
        let q = Vec2::new(a.sin(), a.cos()) * far;
        if q.x < coast(q.y) + 14.0 {
            continue;
        }
        let (w, d) = (far * r.range(0.018, 0.055), far * r.range(0.0012, 0.0030));
        b.with(Mat::hex([0x79b7c2, 0x8fc6cb, 0x3f8297][r.below(3)], layer::NONE, 0.30));
        let c = v(q.x, y + 0.25, q.y);
        // Lying across the line of sight, pointed at both ends.
        let across = v(q.y, 0.0, -q.x) / far;
        let along = v(q.x, 0.0, q.y) / far;
        b.quad(c - across * w, c + along * d, c + across * w, c - along * d);
    }
    // Sails.
    for (x, z, s) in [(180.0f32, 520.0f32, 1.0f32), (232.0, 610.0, 0.8), (90.0, 700.0, 1.1), (330.0, 480.0, 0.9), (420.0, 300.0, 1.0), (520.0, 120.0, 1.2), (12.0, 560.0, 0.7), (640.0, 760.0, 1.3), (470.0, -40.0, 1.0)] {
        b.at(v(x, y, z), Quat::from_rotation_y(x * 0.7));
        b.with(paint(0xf8f4ea));
        let (a, c, d) = (v(-3.0, 1.2, 0.0) * s, v(3.6, 1.2, 0.0) * s, v(0.4, 12.0, 0.0) * s);
        b.tri3(a, c, d);
        b.tri3(c, a, d);
        b.with(paint(0xc4665a)).cube(v(0.0, 0.5, 0.0), v(4.0, 0.7, 1.1) * s, 0.0);
        b.pop();
    }
    b.finish()
}

/// The middle of the big wheel by the water.
pub(super) const WHEEL: Vec3 = Vec3::new(40.0, 31.0, 330.0);

/// It turns once in six minutes, which is why people get engaged on it. The axle is the origin.
pub(super) fn wheel(night: bool) -> Mesh {
    let mut b = Builder::new();
    let r = 27.0;
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU;
        let d = v(a.cos(), a.sin(), 0.0);
        let e = v((a + TAU / 18.0).cos(), (a + TAU / 18.0).sin(), 0.0);
        if night {
            b.with(Mat::glow([0xffc27a, 0xff8a5c, 0xffe2a8][i % 3], 4.0));
            for k in 1..=5 {
                b.cube(d * r * k as f32 / 5.0, Vec3::splat(0.42), 0.0);
            }
            b.cube((d + e) * 0.5 * r, Vec3::splat(0.42), 0.0);
            continue;
        }
        b.with(paint(0xf6f1e6));
        for z in [-1.3f32, 1.3] {
            b.beam(d * r + v(0.0, 0.0, z), e * r + v(0.0, 0.0, z), 0.55, 0.55, Vec3::Z, 0.0);
        }
        b.beam(Vec3::ZERO, d * r, 0.34, 0.34, Vec3::Z, 0.0);
    }
    b.finish()
}
/// One of its cabins, hanging from the origin.
pub(super) fn cabin(c: u32) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(c)).cube(v(0.0, -2.2, 0.0), v(1.5, 1.0, 1.4), 0.3);
    b.with(paint(0xbfd8dc)).cube(v(0.0, -1.3, 0.0), v(1.25, 0.5, 1.2), 0.0);
    b.with(paint(c)).cube(v(0.0, -0.6, 0.0), v(1.6, 0.25, 1.5), 0.1);
    b.finish()
}
pub(super) const CABINS: [u32; 3] = [0xd4604c, 0x5f918f, 0xe0b45e];

/// A tram seen from above: two carriages, along Z.
pub(super) fn little_tram(night: bool) -> Mesh {
    let mut b = Builder::new();
    for z in [-7.2f32, 7.2] {
        if night {
            b.with(Mat::glow(0xffdf9e, 1.6));
            for s in [-1.0f32, 1.0] {
                b.cube(v(s * 1.33, 2.25, z), v(0.02, 0.50, 6.2), 0.0);
            }
            continue;
        }
        b.with(paint(0xf1e4c6)).cube(v(0.0, 2.5, z), v(1.28, 0.95, 6.9), 0.2);
        b.with(paint(0x3f7f78)).cube(v(0.0, 1.1, z), v(1.31, 0.65, 6.95), 0.1);
        b.with(paint(0x7f9cad));
        for s in [-1.0f32, 1.0] {
            b.cube(v(s * 1.30, 2.5, z), v(0.02, 0.42, 6.2), 0.0);
        }
        b.with(paint(0xd5d2c6)).cube(v(0.0, 3.6, z), v(0.9, 0.22, 5.6), 0.0);
    }
    b.finish()
}

/// The ferry is never late, unless somebody on the quay is running with a cake. Along X.
pub(super) fn ferry(night: bool) -> Mesh {
    let mut b = Builder::new();
    if night {
        b.with(Mat::glow(0xffd796, 3.0));
        for s in [-1.0f32, 1.0] {
            b.cube(v(0.0, 6.2, s * 5.1), v(15.0, 0.6, 0.05), 0.0);
            b.cube(v(0.0, 9.6, s * 4.1), v(9.0, 0.6, 0.05), 0.0);
        }
        return b.finish();
    }
    b.with(paint(0x3f6f78));
    b.at(Vec3::ZERO, Quat::from_rotation_x(-PI * 0.5));
    b.prism(&[Vec2::new(-19.0, -5.0), Vec2::new(17.0, -5.0), Vec2::new(23.0, 0.0), Vec2::new(17.0, 5.0), Vec2::new(-19.0, 5.0), Vec2::new(-21.0, 0.0)], -1.0, 4.0);
    b.pop();
    b.with(paint(0xf6f1e6)).cube(v(-1.0, 6.0, 0.0), v(16.0, 2.0, 5.0), 0.0);
    b.cube(v(-1.0, 9.6, 0.0), v(10.0, 1.6, 4.0), 0.0);
    b.with(paint(0x7f9cad));
    for s in [-1.0f32, 1.0] {
        b.cube(v(-1.0, 6.3, s * 5.02), v(15.0, 0.7, 0.03), 0.0);
        b.cube(v(-1.0, 9.8, s * 4.02), v(9.0, 0.6, 0.03), 0.0);
    }
    b.with(paint(0xe08a4a)).cylinder(v(-3.0, 11.0, 0.0), v(-4.0, 16.0, 0.0), 1.5, 1.4, 10, true);
    b.finish()
}
