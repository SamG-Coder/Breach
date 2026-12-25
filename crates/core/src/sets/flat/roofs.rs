//! What one sees from the window: roofs, wires, a side street, and somewhere behind it the firm.
//!
//! It is painted, not lit: every face has its own shade already, and how bright the whole picture is
//! goes by the hour (the glow of the copy that is drawn). The lamps in it are a second model, which
//! comes out when it gets dark. Measured like the flat itself; the street is [`STREET`] metres down.

use super::stuff::*;
use crate::math::*;
use crate::mesh::*;
use crate::sets::pen;
use glam::{Quat, Vec2, Vec3};

pub const STREET: f32 = 15.5;

/// Paint that shines by itself, as bright as the day is.
fn tone(c: u32, k: f32) -> Mat {
    Mat { emissive: 1.0, ..Mat::hex(c, layer::NONE, 0.95).tint(k) }
}
fn tiled(c: u32, k: f32) -> Mat {
    Mat { emissive: 1.0, ..Mat::hex(c, layer::ROOF, 0.95).tint(1.5 * k) }
}
/// A lamp behind a window.
fn lit(c: u32, k: f32) -> Mat {
    Mat::glow(c, k)
}
const ROOMS: [u32; 5] = [0xffc876, 0xffdc9e, 0xffb45e, 0xe9f0ff, 0xffcf90];

struct House {
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    /// Where the roof begins, and how much higher the ridge lies.
    eave: f32,
    rise: f32,
    wall: u32,
    roof: u32,
}

/// Four faces of a box without its bottom, each in a shade of its own: towards us, the sides, the top.
fn block(b: &mut Builder, c: Vec3, half: Vec3, col: u32) {
    let (x, y, z) = (half.x, half.y, half.z);
    let p = |sx: f32, sy: f32, sz: f32| c + v(sx * x, sy * y, sz * z);
    b.with(tone(col, 0.80)).quad(p(-1.0, -1.0, 1.0), p(1.0, -1.0, 1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0));
    b.with(tone(col, 0.94)).quad(p(1.0, -1.0, 1.0), p(1.0, -1.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0));
    b.with(tone(col, 0.66)).quad(p(-1.0, -1.0, -1.0), p(-1.0, -1.0, 1.0), p(-1.0, 1.0, 1.0), p(-1.0, 1.0, -1.0));
    b.with(tone(col, 1.05)).quad(p(-1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0));
}

/// A window in a front, `n` being the way it looks; its lamp goes into the other model.
fn pane(b: &mut Builder, l: &mut Builder, r: &mut Rng, c: Vec3, size: Vec2, n: Vec3, frame: bool) {
    let side = Vec3::Y.cross(n) * size.x * 0.5;
    let up = Vec3::Y * size.y * 0.5;
    let q = |b: &mut Builder, k: f32, out: f32| {
        let (s, u, c) = (side * k, up * k, c + n * out);
        b.quad(c - s - u, c + s - u, c + s + u, c - s + u);
    };
    if frame {
        b.with(tone(0xf2ead8, 0.86));
        q(b, 1.16, 0.02);
    }
    // By day there is sky in it.
    b.with(tone([0x8fb0bd, 0x7c9dae, 0xa3c0c6][r.below(3)], 0.86));
    q(b, 1.0, 0.035);
    if frame {
        b.with(tone(0xf2ead8, 0.86));
        let c = c + n * 0.05;
        let t = side.normalize_or(Vec3::X) * 0.030;
        b.quad(c - t - up, c + t - up, c + t + up, c - t + up);
        let (h, y) = (Vec3::Y * 0.030, c + up * 0.32);
        b.quad(y - side - h, y + side - h, y + side + h, y - side + h);
    }
    if r.chance(0.40) {
        l.with(lit(*r.pick(&ROOMS), r.range(0.7, 1.5)));
        q(l, 0.98, 0.045);
        if frame {
            // The frame stays dark before the light.
            l.with(paint(0x3a3040));
            let c = c + n * 0.055;
            let t = side.normalize_or(Vec3::X) * 0.030;
            l.quad(c - t - up, c + t - up, c + t + up, c - t + up);
        }
    }
}

impl House {
    /// `near` ones have tiles, dormers and somebody's aerial.
    fn build(&self, b: &mut Builder, l: &mut Builder, r: &mut Rng, near: bool) {
        let (hw, hd) = (self.w * 0.5, self.d * 0.5);
        let mid = v(self.x, 0.0, self.z - hd);
        let foot = -STREET;
        block(b, mid + Vec3::Y * (foot + self.eave) * 0.5, v(hw, (self.eave - foot) * 0.5, hd), self.wall);
        // Windows, floor by floor from the top; further down nobody can look.
        let cols = (self.w / 1.9).floor().max(1.0) as i32;
        for f in 0..if near { 3 } else { 2 } {
            for i in 0..cols {
                let x = self.x + (i as f32 - (cols - 1) as f32 * 0.5) * (self.w - 0.8) / cols as f32;
                pane(b, l, r, v(x, self.eave - 1.55 - 3.0 * f as f32, self.z), w(1.0, 1.65), Vec3::Z, near);
            }
        }
        if self.rise <= 0.0 {
            // A flat roof with a low wall round it, and what people keep up there.
            for (c, h) in [(v(0.0, 0.30, hd - 0.12), v(hw, 0.30, 0.12)), (v(0.0, 0.30, 0.12 - hd), v(hw, 0.30, 0.12)), (v(hw - 0.12, 0.30, 0.0), v(0.12, 0.30, hd)), (v(0.12 - hw, 0.30, 0.0), v(0.12, 0.30, hd))] {
                block(b, mid + Vec3::Y * self.eave + c, h, self.wall);
            }
            block(b, mid + v(hw * 0.45, self.eave + 1.1, -hd * 0.2), v(1.3, 1.1, 1.2), 0xb9ad9c);
            return;
        }
        // Two slopes; the one that looks at us has the light of the sky on it.
        let (y0, y1, over) = (self.eave - 0.12, self.eave + self.rise, 0.35);
        let p = |x: f32, y: f32, z: f32| v(self.x + x, y, self.z - hd + z);
        let (ex, ez) = (hw + 0.25, hd + over);
        let skin = |k: f32| if near { tiled(self.roof, k) } else { tone(self.roof, k) };
        b.with(skin(0.98)).quad(p(-ex, y0, ez), p(ex, y0, ez), p(ex, y1, 0.0), p(-ex, y1, 0.0));
        b.with(skin(0.70)).quad(p(ex, y0, -ez), p(-ex, y0, -ez), p(-ex, y1, 0.0), p(ex, y1, 0.0));
        b.with(tone(self.wall, 0.92)).tri3(p(hw, self.eave, hd), p(hw, self.eave, -hd), p(hw, y1 - 0.10, 0.0));
        b.with(tone(self.wall, 0.64)).tri3(p(-hw, self.eave, -hd), p(-hw, self.eave, hd), p(-hw, y1 - 0.10, 0.0));
        // Ridge, gutter, chimneys.
        b.with(tone(self.roof, 1.22)).cube(p(0.0, y1 + 0.02, 0.0), v(ex, 0.09, 0.13), 0.0);
        b.with(tone(0x9aa3a6, 0.80)).cube(p(0.0, y0 - 0.02, ez + 0.05), v(ex, 0.07, 0.07), 0.0);
        for i in 0..1 + r.below(2) {
            let x = hw * (0.75 - 1.35 * i as f32) * r.range(0.8, 1.0);
            let c = p(x, y1 + 0.15, -0.25 * hd);
            block(b, c, v(0.42, 0.95, 0.30), 0xa8674e);
            block(b, c + Vec3::Y * 1.0, v(0.50, 0.08, 0.38), 0xcfc2ae);
            for k in [-0.2f32, 0.2] {
                b.with(tone(0xb5704e, 0.8)).cylinder(c + v(k, 1.05, 0.0), c + v(k, 1.42, 0.0), 0.11, 0.09, 7, true);
            }
        }
        if !near {
            return;
        }
        // Dormers like ours.
        let n = if self.w > 9.0 { 2 } else { 1 };
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * self.w * 0.46;
            let t = 0.34;
            let (y, z) = (lerp(y0, y1, t), lerp(ez, 0.0, t));
            let c = p(x, y, z);
            block(b, c + v(0.0, 0.62, -0.9), v(0.80, 0.80, 0.9), self.wall);
            pane(b, l, r, c + v(0.0, 0.62, 0.0), w(1.0, 1.05), Vec3::Z, true);
            let (e, top) = (c.y + 1.40, c.y + 2.02);
            let g = |s: f32, y: f32, z: f32| v(c.x + s, y, c.z + z);
            b.with(tone(self.wall, 0.84)).tri3(g(-0.80, e, 0.0), g(0.80, e, 0.0), g(0.0, top, 0.0));
            for s in [-1.0f32, 1.0] {
                let q = [g(s * 0.98, e - 0.10, 0.14), g(s * 0.98, e - 0.10, -2.0), g(0.0, top + 0.05, -2.0), g(0.0, top + 0.05, 0.14)];
                b.with(tone(self.roof, if s > 0.0 { 1.12 } else { 0.80 }));
                if s > 0.0 { b.quad(q[0], q[1], q[2], q[3]) } else { b.quad(q[3], q[2], q[1], q[0]) }
            }
        }
        // A hatch, and an aerial that gets four programmes.
        let (y, z) = (lerp(y0, y1, 0.62), lerp(ez, 0.0, 0.62));
        let lean = Quat::from_rotation_x(-(self.rise + 0.12).atan2(ez));
        b.at(p(hw * 0.52, y, z), lean);
        b.with(tone(0xe6e0d0, 0.8)).cube(v(0.0, 0.0, 0.05), v(0.42, 0.55, 0.05), 0.0);
        b.with(tone(0x9ec4cf, 0.95)).cube(v(0.0, 0.0, 0.09), v(0.34, 0.47, 0.03), 0.0);
        b.pop();
        b.with(tone(0x7b8288, 0.62));
        let a = p(-hw * 0.38, y1, 0.0);
        b.timber(a, a + v(0.0, 2.1, 0.0), 0.045);
        for i in 0..5 {
            let y = 1.35 + 0.17 * i as f32;
            b.timber(a + v(-0.50 + 0.06 * i as f32, y, 0.0), a + v(0.50 - 0.06 * i as f32, y, 0.0), 0.026);
        }
    }
}

/// The painted town and its lamps.
pub fn town() -> (Mesh, Mesh) {
    let (mut b, mut l) = (Builder::new(), Builder::new());
    let mut r = Rng::new(4711);
    let h = |x: f32, z: f32, w: f32, d: f32, eave: f32, rise: f32, wall: u32, roof: u32| House { x, z, w, d, eave, rise, wall, roof };
    // Across the street. The gap is a side street with the tram in it.
    for q in [
        h(-29.0, -15.0, 9.5, 9.0, -2.3, 3.3, 0xd9b89a, 0x7f8c98),
        h(-19.2, -14.6, 9.4, 9.5, -1.7, 3.0, 0xe6d6b6, 0xb5654b),
        h(-9.6, -14.5, 9.2, 10.0, -1.5, 0.0, 0xc9a98c, 0xb5654b),
        h(4.3, -14.5, 9.6, 9.5, -2.6, 3.4, 0xe9dcc2, 0x8798a6),
        h(14.0, -14.8, 9.0, 9.0, -1.9, 3.1, 0xd3c0a0, 0xc07a52),
        h(23.6, -15.0, 9.6, 9.0, -2.4, 3.4, 0xbfc9c4, 0x8a5f58),
    ] {
        q.build(&mut b, &mut l, &mut r, true);
    }
    // Row after row behind it, each a little higher, so that something always looks over.
    let walls = [0xe3d3b4u32, 0xd9b49a, 0xb8c2c4, 0xc9cdb4, 0xe6dcc8, 0xc7a88e];
    let roofs = [0xb0604au32, 0x74838f, 0xb98458, 0x86a596, 0x9a5a50];
    for (k, z) in [-28.0f32, -42.0, -57.0, -74.0, -94.0].into_iter().enumerate() {
        let mut x = -20.0 - 17.0 * (k + 1) as f32 * 0.7;
        while x < 22.0 + 13.0 * (k + 1) as f32 {
            let wide = r.range(7.0, 12.0) + k as f32;
            // The side street goes on to the end, slightly to the left.
            let gap = -2.6 + 0.045 * (z + 14.5);
            let c = x + wide * 0.5;
            if (c - gap).abs() > wide * 0.5 + 2.1 {
                let flat = r.chance(0.28);
                h(c, z + r.s() * 1.5, wide - 0.2, 10.0, -1.4 + 1.15 * k as f32 + r.range(-1.0, 2.2), if flat { 0.0 } else { r.range(2.6, 4.0) }, *r.pick(&walls), *r.pick(&roofs)).build(&mut b, &mut l, &mut r, false);
                x += wide;
            } else {
                x = if x < gap { (gap + 2.2).max(x + 1.0) } else { x + 1.0 };
            }
        }
    }
    side_street(&mut b, &mut l);
    far_off(&mut b, &mut l, &mut r);
    noodles(&mut b, &mut l);
    // Our own roof under the window, and its gutter.
    b.with(tiled(0xb5654b, 0.92)).quad(v(-9.0, -1.05, -4.70), v(9.0, -1.05, -4.70), v(9.0, 0.44, -3.12), v(-9.0, 0.44, -3.12));
    b.quad(v(9.0, -1.05, -4.70), v(-9.0, -1.05, -4.70), v(-9.0, 0.44, -3.12), v(9.0, 0.44, -3.12));
    b.with(tone(0x9aa3a6, 0.85)).tube(&[v(-9.0, -1.09, -4.80), v(9.0, -1.09, -4.80)], &[0.075; 2], 8, 1.0, Vec3::Y, false);
    wires(&mut b);
    (b.finish(), l.finish())
}

/// Down there runs the tram; one sees its wires and the light of the shops.
fn side_street(b: &mut Builder, l: &mut Builder) {
    let gap = |z: f32| -2.6 + 0.045 * (z + 14.5);
    b.with(tone(0x8b8f94, 0.75));
    let y = -STREET;
    b.quad(v(-60.0, y, -4.5), v(60.0, y, -4.5), v(60.0, y, -14.5), v(-60.0, y, -14.5));
    b.quad(v(gap(-14.0) - 2.1, y, -14.0), v(gap(-14.0) + 2.1, y, -14.0), v(gap(-140.0) + 2.1, y, -140.0), v(gap(-140.0) - 2.1, y, -140.0));
    b.with(tone(0x4b5058, 0.7));
    for s in [-0.72f32, 0.72] {
        let pts: Vec<Vec3> = (0..=20).map(|i| { let z = lerp(-14.0, -120.0, i as f32 / 20.0); v(gap(z) + s, -6.4 - 0.25 * ((i % 2) as f32), z) }).collect();
        b.tube(&pts, &[0.022; 21], 4, 1.0, Vec3::Y, false);
    }
    for i in 0..9 {
        let z = -16.0 - 11.0 * i as f32;
        b.tube(&[v(gap(z) - 2.2, -5.6, z), v(gap(z), -6.15, z), v(gap(z) + 2.2, -5.6, z)], &[0.018; 3], 4, 1.0, Vec3::Y, false);
        l.with(lit(0xffd9a0, 3.0)).cube(v(gap(z), -6.7, z - 4.0), v(0.20, 0.07, 0.20), 0.0);
        l.with(lit([0xffb45e, 0x8fe0e0, 0xff8a6a][i % 3], 0.9)).cube(v(gap(z) + 2.0, y + 1.6, z - 2.0), v(0.06, 0.9, 1.8), 0.0);
    }
}

/// Towers in the haze: a clock that is four minutes slow, a gasometer, cranes, and the firm.
fn far_off(b: &mut Builder, l: &mut Builder, r: &mut Rng) {
    for _ in 0..34 {
        let (x, z) = (r.range(-150.0, 130.0), r.range(-230.0, -115.0));
        let (w, h) = (r.range(6.0, 15.0), r.range(-2.0, 17.0));
        let c = [0xb8c0c6u32, 0xc9bda8, 0xa9b6bc, 0xd0c4b4][r.below(4)];
        block(b, v(x, (h - STREET) * 0.5, z), v(w, (h + STREET) * 0.5, w * 0.8), c);
        for i in 0..14 {
            if r.chance(0.5) {
                l.with(lit(*r.pick(&ROOMS), r.range(0.5, 1.1)));
                let (px, py) = (x + (i % 7) as f32 * w * 0.26 - w * 0.78, h - 2.0 - 3.2 * (i / 7) as f32 - 3.2 * r.below(3) as f32);
                let z = z + w * 0.8 + 0.05;
                l.quad(v(px, py, z), v(px + 1.1, py, z), v(px + 1.1, py + 1.3, z), v(px, py + 1.3, z));
            }
        }
    }
    // The clock tower at the end of the side street.
    let c = v(-9.6, 0.0, -138.0);
    block(b, c + Vec3::Y * 1.0, v(3.0, 16.5, 3.0), 0xd9c6a4);
    block(b, c + Vec3::Y * 17.9, v(3.5, 0.5, 3.5), 0xcbb48c);
    b.with(tone(0x7fa894, 0.95));
    b.at(c + Vec3::Y * 18.4, yaw(PI * 0.25));
    b.lathe(&[(4.2, 0.0), (2.0, 4.6), (0.0, 11.0)], 4, true);
    b.pop();
    b.with(tone(0xf6efdc, 1.0));
    b.at(c + v(0.0, 14.2, 3.05), Quat::IDENTITY);
    pen::dot(b, Vec2::ZERO, 2.0, 24);
    b.at(Vec3::Z * 0.05, Quat::IDENTITY);
    b.with(tone(0x4b4452, 0.8));
    pen::bar(b, Vec2::ZERO, w(0.35, 1.05), 0.13);
    pen::bar(b, Vec2::ZERO, w(-1.45, 0.60), 0.09);
    b.pop();
    b.pop();
    l.with(lit(0xffe2a8, 1.5));
    l.at(c + v(0.0, 14.2, 3.07), Quat::IDENTITY);
    pen::dot(l, Vec2::ZERO, 2.0, 24);
    l.at(Vec3::Z * 0.05, Quat::IDENTITY);
    l.with(paint(0x3a3040));
    pen::bar(l, Vec2::ZERO, w(0.35, 1.05), 0.13);
    pen::bar(l, Vec2::ZERO, w(-1.45, 0.60), 0.09);
    l.pop();
    l.pop();
    // The firm: a slab of glass. On the fourteenth floor there is always one light on.
    let c = v(19.0, 14.0, -205.0);
    block(b, c, v(9.5, 14.0 + STREET, 7.0), 0x9db3bd);
    for i in 0..19 {
        b.with(tone(0xc9d8dc, 0.85)).cube(c + v(0.0, -26.0 + 2.9 * i as f32, 7.05), v(9.5, 0.28, 0.05), 0.0);
    }
    block(b, c + v(-3.0, 14.0 + STREET + 1.6, 0.0), v(3.6, 1.6, 3.0), 0x8fa4ad);
    l.with(lit(0xffd48a, 2.2)).cube(c + v(3.4, 15.2, 7.15), v(1.3, 0.95, 0.05), 0.0);
    for i in 0..9 {
        l.with(lit(0xdfe9ff, 0.45)).cube(c + v(-7.6 + 1.9 * i as f32, 15.2, 7.12), v(0.75, 0.85, 0.04), 0.0);
    }
    l.with(lit(0xff4a3a, 5.0));
    for x in [-5.0f32, -1.0] {
        l.cube(c + v(x, 14.0 + STREET + 3.7, 2.0), v(0.34, 0.34, 0.34), 0.0);
    }
    // Two cranes. There are always two cranes.
    for (x, z, h, a) in [(-46.0f32, -150.0f32, 27.0f32, 0.5f32), (52.0, -170.0, 31.0, 2.5)] {
        b.with(tone(0xd9a24c, 0.80));
        b.timber(v(x, -STREET, z), v(x, h, z), 0.9);
        let d = v(a.cos(), 0.0, a.sin());
        b.timber(v(x, h - 1.0, z) - d * 8.0, v(x, h - 1.0, z) + d * 24.0, 0.7);
        b.timber(v(x, h + 2.6, z), v(x, h - 1.0, z) + d * 17.0, 0.16);
        l.with(lit(0xff4a3a, 5.0)).cube(v(x, h + 3.0, z), Vec3::splat(0.34), 0.0);
    }
}

/// A sign on the flat roof across the street. The bar itself is down at the corner; the sign is so that
/// one can find the way home.
fn noodles(b: &mut Builder, l: &mut Builder) {
    let (c, h) = (v(-9.3, 0.85, -15.4), 0.92f32);
    let wide = pen::width("NOODLES") * h;
    b.with(tone(0x6b6f7a, 0.72));
    for i in 0..5 {
        let x = c.x - wide * 0.5 + wide * i as f32 / 4.0;
        b.timber(v(x, -1.5, c.z - 0.10), v(x, c.y + 0.80, c.z - 0.10), 0.07);
        b.timber(v(x, -1.5, c.z - 1.3), v(x, c.y + 0.4, c.z - 0.12), 0.05);
    }
    for y in [-0.72f32, 0.0, 0.72] {
        b.timber(v(c.x - wide * 0.5 - 0.3, c.y + y, c.z - 0.06), v(c.x + wide * 0.5 + 0.3, c.y + y, c.z - 0.06), 0.05);
    }
    // By day it is white tubes, after dark it is why one is hungry.
    b.with(tone(0xf1d9cf, 0.95));
    b.at(c, Quat::IDENTITY);
    pen::write(b, "NOODLES", h, 0.115);
    b.pop();
    l.with(lit(0xff5a4a, 4.2));
    l.at(c + Vec3::Z * 0.03, Quat::IDENTITY);
    pen::write(l, "NOODLES", h, 0.105);
    l.pop();
    // A bowl beside it, with steam.
    let bowl = |b: &mut Builder| {
        let arc: Vec<Vec2> = (0..=10).map(|i| { let a = PI + i as f32 / 10.0 * PI; w(a.cos() * 0.60, a.sin() * 0.52) }).collect();
        arc.windows(2).for_each(|q| pen::bar(b, q[0], q[1], 0.050));
        pen::bar(b, w(-0.74, 0.0), w(0.74, 0.0), 0.050);
    };
    let steam = |b: &mut Builder| {
        for x in [-0.28f32, 0.0, 0.28] {
            let s: Vec<Vec2> = (0..=6).map(|i| { let t = i as f32 / 6.0; w(x + 0.07 * (t * TAU).sin(), 0.16 + 0.55 * t) }).collect();
            s.windows(2).for_each(|q| pen::bar(b, q[0], q[1], 0.034));
        }
    };
    let at = c + v(wide * 0.5 + 1.15, 0.0, 0.0);
    b.at(at, Quat::IDENTITY);
    bowl(b);
    steam(b);
    b.pop();
    l.at(at + Vec3::Z * 0.03, Quat::IDENTITY);
    l.with(lit(0x45e0d8, 3.4));
    bowl(l);
    l.with(lit(0xffc46a, 3.0));
    steam(l);
    l.pop();
}

/// Wires from house to house, some of them the tram's, one of them the starlings'.
fn wires(b: &mut Builder) {
    let ink = tone(0x4d5260, 0.62);
    let hung = |p: Vec3, q: Vec3, sag: f32, t: f32| p.lerp(q, t) - Vec3::Y * 4.0 * sag * t * (1.0 - t);
    let lines = [
        (v(-17.0, 4.3, -9.0), v(15.0, 2.5, -12.4), 0.75f32, 0.020f32),
        (v(-17.0, 3.9, -9.1), v(15.0, 2.1, -12.5), 0.82, 0.020),
        (v(-17.0, 3.2, -9.3), v(15.0, 1.5, -12.6), 0.70, 0.026),
        (v(-12.0, 0.9, -13.9), v(9.0, 3.6, -4.2), 0.50, 0.014),
    ];
    for (p, q, sag, thick) in lines {
        let pts: Vec<Vec3> = (0..=22).map(|i| hung(p, q, sag, i as f32 / 22.0)).collect();
        b.with(ink).tube(&pts, &[thick; 23], 5, 1.0, Vec3::Y, false);
    }
    // Hangers between the lower two, as the tram has them.
    for i in 1..14 {
        let t = i as f32 / 14.0;
        b.timber(hung(lines[1].0, lines[1].1, lines[1].2, t), hung(lines[2].0, lines[2].1, lines[2].2, t), 0.018);
    }
    for (t, a) in [(0.425f32, 0.3f32), (0.452, -0.4), (0.487, 0.2), (0.60, 2.9)] {
        let c = hung(lines[0].0, lines[0].1, lines[0].2, t) + Vec3::Y * 0.085;
        b.at(c, yaw(a));
        b.with(tone(0x5a5768, 0.60));
        b.blob(1, |d| d * v(0.062, 0.070, 0.105));
        b.blob(1, |d| v(0.0, 0.075, 0.085) + d * 0.048);
        b.cube(v(0.0, -0.030, -0.140), v(0.026, 0.010, 0.075), 0.0);
        b.with(tone(0xd9a24c, 0.8)).cube(v(0.0, 0.072, 0.142), v(0.010, 0.009, 0.022), 0.0);
        b.pop();
    }
}

/// Rain as one sees it from inside: three curtains of long strokes, nearer and farther.
pub fn rain() -> Mesh {
    let mut b = Builder::new();
    for (z, wide, high, k) in [(-3.7f32, 5.0f32, 4.5f32, 1.0f32), (-6.0, 8.0, 6.5, 0.8), (-10.5, 13.0, 9.0, 0.6)] {
        b.with(Mat { emissive: 0.10, ..Mat::hex(0xe6f2ff, layer::FALLS, 0.6) });
        b.ao = 0.115;
        let at = b.mesh.verts.len();
        b.quad(v(-wide, -high, z), v(wide, -high, z), v(wide, high, z), v(-wide, high, z));
        // Strokes a finger wide and as long as a man.
        for (i, q) in b.mesh.verts[at..].iter_mut().enumerate() {
            let (x, y) = ([-wide, wide, wide, -wide][i], [-high, -high, high, high][i]);
            q.uv = [x * 34.0 * k + z, -y * 1.7 * k];
        }
    }
    b.ao = 1.0;
    b.finish()
}

/// Drops on a pane of glass, `wide` by `high`, middle at the origin, some of them on their way down.
pub fn drops(wide: f32, high: f32, n: usize, seed: u64) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(seed);
    let m = Mat { emissive: 0.16, ..Mat::hex(0xd9ecf6, layer::NONE, 0.20) };
    for i in 0..n {
        let c = w(r.s() * wide * 0.5, r.s() * high * 0.5);
        let q = 0.0024 + 0.0052 * r.f() * r.f();
        b.with(m);
        b.blob(1, |d| c.extend(0.0) + d * v(q, q * 1.25, q * 0.5));
        if i % 9 == 0 {
            let long = r.range(0.10, 0.42);
            let mut p = c;
            let pts: Vec<Vec3> = (0..=6).map(|_| { let q = p.extend(0.0); p += w(r.s() * 0.010, long / 6.0); q }).collect();
            b.tube(&pts, &[q * 0.95, q * 0.62, q * 0.5, q * 0.42, q * 0.34, q * 0.22, 0.0003], 5, 0.5, Vec3::Z, false);
        }
    }
    b.finish()
}
