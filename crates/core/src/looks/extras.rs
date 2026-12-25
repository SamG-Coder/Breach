//! Ears that are not round, horns, beards, and what is worn on a face.
//!
//! Places on a head are millimetres from its middle, to the right, up and forward.

use super::faces::blend;
use super::hats;
use super::person::Person;
use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec3};

/// From millimetres on somebody's head to a place in the body.
#[derive(Clone, Copy)]
pub struct Head {
    c: Vec3,
    hs: f32,
}

impl Head {
    pub fn of(b: &Body) -> Head {
        Head { c: b.head(), hs: b.build.head * 0.001 }
    }
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.c + v3(x, y, -z) * self.hs
    }
    pub fn mm(&self, x: f32) -> f32 {
        x * self.hs
    }
    /// A smooth line through places on the head.
    pub fn line(&self, p: &[[f32; 3]], n: usize) -> Vec<Vec3> {
        let q: Vec<Vec3> = p.iter().map(|p| self.at(p[0], p[1], p[2])).collect();
        (0..=n).map(|i| curve(&q, i as f32 / n as f32)).collect()
    }
}

/// Values between a few given ones, `t` from 0 to 1.
pub fn between(v: &[f32], t: f32) -> f32 {
    let f = saturate(t) * (v.len() - 1) as f32;
    let i = (f as usize).min(v.len() - 2);
    lerp(v[i], v[i + 1], f - i as f32)
}

// ---------------------------------------------------------------- Ears

/// A leaf of skin with a hollow in it: along a line, so and so wide, open towards `open`.
fn leaf(b: &mut Builder, h: &Head, p: &[[f32; 3]], wide: &[f32], open: Vec3, outer: Mat, inner: Mat, flat: f32) {
    let n = 14;
    let line = h.line(p, n);
    let r: Vec<f32> = (0..=n).map(|i| h.mm(between(wide, i as f32 / n as f32)).max(0.0002)).collect();
    b.with(outer);
    b.tube(&line, &r, 12, flat, open, true);
    b.with(inner);
    let line: Vec<Vec3> = line.iter().skip(2).take(n - 3).enumerate().map(|(i, p)| *p + open * r[i + 2] * flat * 0.62).collect();
    let r: Vec<f32> = (0..n - 3).map(|i| r[i + 2] * 0.60 * smoothstep(-1.5, 3.0, i as f32) * smoothstep((n - 3) as f32, (n - 7) as f32, i as f32) + 0.0002).collect();
    b.tube(&line, &r, 10, flat * 0.72, open, true);
}

/// What there is instead of round ones. The first three are made with the head.
pub fn ears(b: &mut Body, p: &Person) {
    let h = Head::of(b);
    let flesh = skin(p.tone.lit);
    let inside = skin(blend(p.tone.lit, p.tone.ink.shade, 0.62));
    let fur = Mat { model: model::STANDARD, ..cloth(blend(p.dye.root, p.dye.tip, 0.45)) };
    let mut m = Builder::new();
    let up = hats::pile(p.cut);
    for x in [-1.0f32, 1.0] {
        match p.ears {
            3 => leaf(&mut m, &h, &[[x * 68.0, -14.0, -4.0], [x * 84.0, -14.0, -12.0], [x * 112.0, -30.0, -26.0], [x * 132.0, -62.0, -36.0], [x * 138.0, -104.0, -40.0]], &[10.0, 17.0, 22.0, 17.0, 0.5], v3(x * 0.62, 0.16, -0.77), flesh, inside, 0.30),
            4 if !hats::covers(p.hat) => {
                // Set into the hair, wherever that ends; one of them is always listening to something else.
                let turn = if x > 0.0 { 0.20 } else { 0.0 };
                let y = up * 0.72;
                let tip = [x * (74.0 + 20.0 * turn), 164.0 + y - 14.0 * turn, -2.0 - 30.0 * turn];
                leaf(&mut m, &h, &[[x * 48.0, 70.0 + y, -4.0], [x * 52.0, 98.0 + y, -2.0], [x * 62.0, 134.0 + y, 0.0], tip], &[31.0, 34.0, 23.0, 0.6], v3(x * (0.25 + turn), 0.12, -0.96).normalize(), fur, skin(blend(p.tone.ink.blush, p.tone.lit, 0.35)), 0.28);
                for (k, a) in [(-0.5f32, 24.0f32), (0.1, 30.0), (0.6, 22.0)] {
                    m.with(fur.tint(1.25));
                    m.tuft(h.at(x * (52.0 + 10.0 * k), 84.0 + y, 8.0), v3(x * 0.2 + k * 0.4, 1.0, -0.25), Vec3::NEG_Z, h.mm(a), h.mm(4.6), 0.12);
                }
            }
            5 => leaf(&mut m, &h, &[[x * 66.0, 8.0, -6.0], [x * 86.0, 14.0, -10.0], [x * 122.0, 8.0, -16.0], [x * 160.0, -14.0, -18.0]], &[9.0, 17.0, 20.0, 0.6], v3(x * 0.20, -0.42, -0.88).normalize(), fur, inside, 0.34),
            6 => {
                // Three bones and the skin between them, which moves to the light.
                let web = blend(p.tone.lit, 0x2f94a8, 0.55);
                let root = h.at(x * 70.0, -14.0, -8.0);
                let ends = [h.at(x * 128.0, 66.0, -54.0), h.at(x * 150.0, 6.0, -62.0), h.at(x * 122.0, -56.0, -48.0)];
                m.with(skin(p.tone.lit));
                for e in ends {
                    let line: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; root.lerp(e, t) + v3(x * 0.006 * (t * PI).sin(), 0.0, 0.0) }).collect();
                    m.tube(&line, &(0..=6).map(|i| h.mm(lerp(5.0, 0.8, i as f32 / 6.0))).collect::<Vec<_>>(), 6, 1.0, Vec3::Z, true);
                }
                for side in [-1.0f32, 1.0] {
                    m.with(Mat::hex(if side < 0.0 { web } else { blend(web, 0x0f3a4a, 0.35) }, layer::NONE, 0.5));
                    let net: Vec<Vec<Vec3>> = (0..=7)
                        .map(|j| {
                            (0..=16)
                                .map(|i| {
                                    let u = i as f32 / 16.0;
                                    let e = if u < 0.5 { ends[0].lerp(ends[1], u * 2.0) } else { ends[1].lerp(ends[2], u * 2.0 - 1.0) };
                                    // It hangs between the bones.
                                    let sag = 1.0 - 0.17 * (u * TAU).sin().abs();
                                    root.lerp(e, j as f32 / 7.0 * sag) + v3(0.0, 0.0, side * 0.0009)
                                })
                                .collect()
                        })
                        .collect();
                    grid(&mut m, &net, &|_| v3(0.0, 0.0, side));
                }
            }
            7 => {
                // Two feathers that smell the weather.
                let line = h.line(&[[x * 20.0, 74.0 + up * 0.6, 58.0], [x * 34.0, 128.0 + up * 0.5, 74.0], [x * 74.0, 166.0 + up * 0.4, 62.0], [x * 118.0, 158.0 + up * 0.3, 34.0]], 18);
                m.with(fur.tint(0.8));
                m.tube(&line, &(0..=18).map(|i| h.mm(lerp(2.4, 0.6, i as f32 / 18.0))).collect::<Vec<_>>(), 6, 1.0, Vec3::Z, true);
                m.with(fur.tint(1.35));
                for i in 3..18 {
                    let d = (line[i + 1] - line[i - 1]).normalize();
                    let s = d.cross(v3(0.2 * x, 0.3, -1.0)).normalize();
                    let long = h.mm(21.0 * ((i as f32 - 2.0) / 17.0 * PI).sin().max(0.12));
                    for k in [-1.0f32, 1.0] {
                        m.tuft(line[i], s * k + d * 0.7, Vec3::NEG_Z, long, h.mm(2.5), 0.10);
                    }
                }
            }
            _ => {}
        }
    }
    b.attach(HEAD, m);
}

/// Where an earring hangs, if there is an ear for it: on his left and on his right.
fn lobe(p: &Person, h: &Head, x: f32) -> Option<Vec3> {
    Some(match p.ears {
        0 | 7 => h.at(x * 80.0, -51.0, -12.0),
        1 | 2 => h.at(x * 78.0, -27.0, -8.0),
        3 => h.at(x * 101.0, -44.0, -20.0),
        4 if !hats::covers(p.hat) => h.at(x * 84.0, 104.0 + hats::pile(p.cut) * 0.72, 0.0),
        5 => h.at(x * 116.0, -9.0, -14.0),
        _ => return None,
    })
}

// ---------------------------------------------------------------- Horns and halos

pub fn horns(b: &mut Body, p: &Person) {
    if p.horns == 0 || (p.horns < 5 && hats::covers(p.hat)) {
        return;
    }
    let h = Head::of(b);
    let up = hats::pile(p.cut);
    let (dark, pale) = (hex(0x3a302e), hex(0xd6c8b0));
    let bone = |t: f32| Mat::new(dark.lerp(pale, smoothstep(0.05, 0.85, t)), layer::NONE, 0.42);
    let mut m = Builder::new();
    // A horn is a row of rings, each a little thinner than the last.
    let horn = |m: &mut Builder, p: &[[f32; 3]], r0: f32, rings: f32, n: usize| {
        let line = h.line(p, n);
        for i in 0..n {
            let t = i as f32 / n as f32;
            m.with(bone(t));
            let r = |t: f32| h.mm(r0 * (1.0 - t).powf(0.72) * (1.0 + if rings > 0.0 { 0.075 * (t * rings * TAU).sin() * (1.0 - t) } else { 0.0 })).max(0.0004);
            m.tube(&line[i..=i + 1], &[r(t), r((i + 1) as f32 / n as f32)], 10, 1.0, Vec3::Z, false);
        }
    };
    for x in [-1.0f32, 1.0] {
        match p.horns {
            1 => horn(&mut m, &[[x * 32.0, 78.0, 50.0], [x * 36.0, 104.0 + up * 0.4, 56.0], [x * 44.0, 128.0 + up * 0.5, 50.0]], 12.5, 0.0, 10),
            2 => horn(&mut m, &[[x * 38.0, 70.0, 50.0], [x * 54.0, 108.0 + up * 0.5, 50.0], [x * 74.0, 142.0 + up * 0.6, 6.0], [x * 78.0, 148.0 + up * 0.6, -58.0], [x * 66.0, 168.0 + up * 0.6, -112.0]], 15.0, 9.0, 26),
            3 => {
                // Once round the ear and forward again.
                let line: Vec<[f32; 3]> = (0..=9).map(|i| { let t = i as f32 / 9.0; let a = lerp(1.9, -3.9, t); let r = lerp(52.0, 30.0, t); [x * (52.0 + up * 0.5 + 44.0 * smoothstep(0.0, 0.35, t) + 16.0 * t), 26.0 + r * a.sin(), -18.0 + r * a.cos()] }).collect();
                horn(&mut m, &line, 20.0, 13.0, 34);
            }
            4 => {
                let beam = [[x * 28.0, 76.0, 22.0], [x * 42.0, 126.0 + up * 0.5, 14.0], [x * 88.0, 172.0 + up * 0.5, -10.0], [x * 104.0, 232.0 + up * 0.5, 2.0]];
                horn(&mut m, &beam, 9.0, 0.0, 16);
                let line = h.line(&beam, 16);
                for (i, end, r) in [(5usize, [x * 40.0, 172.0 + up * 0.5, 52.0], 6.0f32), (9, [x * 132.0, 190.0 + up * 0.5, 22.0], 6.0), (12, [x * 74.0, 226.0 + up * 0.5, -30.0], 5.0)] {
                    let (a, e) = (line[i], h.at(end[0], end[1], end[2]));
                    let mid = a.lerp(e, 0.5) + v3(0.0, -h.mm(7.0), 0.0);
                    let way: Vec<Vec3> = (0..=8).map(|k| curve(&[a, mid, e], k as f32 / 8.0)).collect();
                    for k in 0..8 {
                        let t = k as f32 / 8.0;
                        m.with(bone(0.35 + 0.65 * t));
                        m.tube(&way[k..=k + 1], &[h.mm(r * (1.0 - t).powf(0.7)), h.mm(r * (1.0 - t - 0.125).max(0.0).powf(0.7)).max(0.0004)], 8, 1.0, Vec3::Z, false);
                    }
                }
            }
            _ => {}
        }
    }
    if p.horns >= 5 {
        let high = 158.0 + up.max(hats::tall(p.hat));
        let (r, turn) = (74.0, Quat::from_rotation_z(-0.16) * Quat::from_rotation_x(0.14));
        m.at(h.at(6.0, high, -14.0), turn);
        if p.horns == 5 {
            m.with(Mat::glow(0xffe2a0, 2.4));
            let ring: Vec<Vec3> = (0..=44).map(|i| { let a = i as f32 / 44.0 * TAU; v3(a.sin(), 0.0, a.cos()) * h.mm(r) }).collect();
            m.tube(&ring, &[h.mm(5.4); 45], 8, 0.8, Vec3::Y, false);
        } else {
            // It fell down some stairs. All of the pieces are still there, more or less where they were.
            m.with(Mat::glow(0x9fe8ff, 2.4));
            for (a0, a1, out, dy, tip) in [(0.10f32, 1.95f32, 0.0f32, 0.0f32, 0.0f32), (2.20, 3.70, 9.0, -9.0, 0.20), (3.92, 4.75, 3.0, 9.0, -0.24), (5.02, 5.86, 13.0, 1.0, 0.30)] {
                m.at(v3((a0 + a1).sin() * 0.0, h.mm(dy), 0.0), Quat::from_rotation_x(tip));
                let ring: Vec<Vec3> = (0..=14).map(|i| { let a = lerp(a0, a1, i as f32 / 14.0); v3(a.sin(), 0.0, a.cos()) * h.mm(r + out) }).collect();
                m.tube(&ring, &(0..=14).map(|i| h.mm(if i == 0 || i == 14 { 2.6 } else { 5.4 })).collect::<Vec<_>>(), 8, 0.8, Vec3::Y, true);
                m.pop();
            }
        }
        m.pop();
    }
    b.attach(HEAD, m);
}

// ---------------------------------------------------------------- Beards

/// How much beard grows at a place on the face, 0 to 1: `x` and `y` in millimetres.
fn growth(face: &Face, x: f32, y: f32, z: f32) -> f32 {
    let m = face.mouth[0];
    let a = (x / 74.0).clamp(-1.0, 1.0).asin().abs().max(if z < 0.0 { 1.5 } else { 0.0 });
    let line = [(0.0, m - 6.0), (0.20, m - 5.5), (0.36, m + 1.0), (0.60, m + 16.0), (0.95, m * 0.60), (1.28, m * 0.32), (1.60, 0.0)];
    let i = (0..line.len() - 1).rev().find(|&i| line[i].0 <= a).unwrap_or(0);
    let top = lerp(line[i].1, line[i + 1].1, smoothstep(line[i].0, line[i + 1].0, a));
    let jaw = smoothstep(top + 5.0, top - 5.0, y) * smoothstep(-44.0, -20.0, z);
    // And over the lip.
    let lip = smoothstep(face.tip - 1.0, face.tip - 6.0, y) * smoothstep(m + 1.0, m + 4.0, y) * smoothstep(24.0, 16.0, x.abs()) * (z > 40.0) as u8 as f32;
    jaw.max(lip)
}

/// `flesh` is where in the mesh the head lies.
pub fn beard(b: &mut Body, p: &Person, solid: &Field, flesh: std::ops::Range<usize>) {
    if p.beard == 0 {
        return;
    }
    let h = Head::of(b);
    let k = Hair { root: p.dye.root, tip: blend(p.dye.root, p.dye.tip, 0.80), ..Hair::default() };
    // A shadow under all of them, and all there is of the first.
    let much = [0.0, 0.34, 0.16, 0.18, 0.40, 0.18, 0.40, 0.40, 0.40][p.beard as usize];
    let (skin_c, hair_c) = (hex(p.tone.lit), hex(blend(p.dye.root, p.dye.tip, 0.35)));
    for v in &mut b.mesh.verts[flesh] {
        let q = (Vec3::from(v.v.pos) - h.c) / h.hs;
        if v.joints[0] == HEAD && q.y < 10.0 {
            let g = growth(&p.face, q.x, q.y, -q.z) * much;
            if g > 0.0 {
                let c = Mat::new(skin_c.lerp(hair_c, g), 0, 0.0).pack_color(0.0);
                v.v.color[..3].copy_from_slice(&c[..3]);
            }
        }
    }
    // Points of hair that grow out of a place and run to another.
    let tuft = |b: &mut Body, list: &[([f32; 3], [f32; 3], [f32; 3], f32)]| {
        let mut m = Builder::new();
        for (i, (from, mid, to, w)) in list.iter().enumerate() {
            let q = [h.at(from[0], from[1], from[2]), h.at(mid[0], mid[1], mid[2]), h.at(to[0], to[1], to[2])];
            let pts: Vec<Vec3> = (0..=9).map(|j| curve(&q, j as f32 / 9.0)).collect();
            let o = (q[1] - h.c + v3(0.0, h.mm(40.0), 0.0)).normalize();
            let cut = Cut { w: h.mm(*w), thick: h.mm(w * 0.55), root: 0.30, hold: 0.34, own: 0.45, fine: 1.0, dense: 1.0 };
            strand(&mut m, &cut.even(9), &pts, &[o; 10], cut, i, &|_| o, &|_| 0.0, &|t| k.mat(0.30 + 0.70 * t));
        }
        let from = b.mesh.verts.len();
        b.attach(HEAD, m);
        b.mesh.pen(from, 0.8);
    };
    let m = p.face.mouth[0];
    let chin = -12.0 - 97.5 * p.face.chin;
    match p.beard {
        2 => b.moustache(&k, &p.face, solid, 40.0, 9.5, 5.0),
        3 => {
            b.moustache(&k, &p.face, solid, 27.0, 4.6, 9.0);
            tuft(b, &[([-9.0, m - 13.0, 80.0], [-11.0, chin + 4.0, 83.0], [-4.0, chin - 20.0, 84.0], 7.5), ([9.0, m - 13.0, 80.0], [11.0, chin + 4.0, 83.0], [4.0, chin - 18.0, 84.0], 7.5), ([0.0, m - 11.0, 81.0], [0.0, chin + 2.0, 87.0], [1.0, chin - 27.0, 86.0], 8.5)]);
        }
        4 => {
            b.beard(&k, &p.face, 3.0);
            b.moustache(&k, &p.face, solid, 33.0, 5.5, 12.0);
        }
        5 => {
            for x in [-1.0f32, 1.0] {
                let j = 72.0 * p.face.jaw;
                tuft(b, &[([x * 74.0, 2.0, 26.0], [x * (j + 3.0), -30.0, 36.0], [x * (j - 12.0), -62.0, 58.0], 11.0), ([x * 76.0, -8.0, 14.0], [x * (j + 4.0), -40.0, 22.0], [x * (j - 6.0), -74.0, 42.0], 12.0), ([x * 72.0, -4.0, 36.0], [x * (j - 2.0), -28.0, 48.0], [x * (j - 18.0), -48.0, 68.0], 9.0)]);
            }
            b.moustache(&k, &p.face, solid, 46.0, 8.0, 11.0);
        }
        6 => {
            b.beard(&k, &p.face, 26.0);
            b.moustache(&k, &p.face, solid, 45.0, 11.5, 16.0);
        }
        7 => {
            b.beard(&k, &p.face, 118.0);
            b.moustache(&k, &p.face, solid, 50.0, 10.5, 30.0);
        }
        8 => {
            b.beard(&k, &p.face, 20.0);
            b.moustache(&k, &p.face, solid, 54.0, 9.5, 26.0);
            for x in [-1.0f32, 1.0] {
                b.braid(&k, h.at(x * 17.0, chin - 6.0, 66.0), v3(x * 0.10, -0.97, -0.20).normalize(), v3(x * 0.10, 0.18, -0.98).normalize(), h.mm(120.0), h.mm(17.0), p.accent());
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- Worn

pub fn worn(b: &mut Body, p: &Person, solid: &Field) {
    let h = Head::of(b);
    // Measured on a face that no slider of the eyes can move.
    let plain = Face { eye: Face::default().eye, ..p.face };
    let skin_z = |x: f32, y: f32| -skin_at(&plain, x * 0.001, y * 0.001).0.z * 1000.0;
    let mut m = Builder::new();
    let accent = p.accent();
    let brass = steel(0xd6a848, 0.28);
    let dark = Mat::hex(0x22242e, layer::NONE, 0.35);
    match p.eyes {
        k @ (1 | 2) => {
            let y0 = -14.5;
            let z0 = skin_z(30.0, -20.0) + 15.0;
            // Outline of a glass: `a` from 0 to 1 round it.
            let lens = |x: f32, a: f32| {
                let (sn, cs) = (a * TAU).sin_cos();
                let (u, v) = if k == 1 { (20.5 * cs, 20.0 * sn) } else { let e = |v: f32| v.abs().powf(0.36) * v.signum(); (22.5 * e(cs), 13.0 * e(sn) - 1.5) };
                let px = 33.5 + u;
                h.at(x * px, y0 + v, z0 - 0.0052 * (px - 12.0).max(0.0).powi(2))
            };
            let (mat, r) = if k == 1 { (steel(0xc99a44, 0.25), 1.7) } else { (dark, 2.9) };
            m.with(mat);
            for x in [-1.0f32, 1.0] {
                let rim: Vec<Vec3> = (0..=34).map(|i| lens(x, i as f32 / 34.0)).collect();
                m.tube(&rim, &[h.mm(r); 35], 6, 1.0, Vec3::Z, false);
                let hinge = lens(x, if k == 1 { 0.06 } else { 0.10 });
                let ear = h.at(x * 79.0, -5.0, -6.0);
                m.tube(&[hinge, hinge.lerp(ear, 0.5) + v3(x * h.mm(4.0), 0.0, 0.0), ear, h.at(x * 77.0, -16.0, -26.0)], &[h.mm(r); 4], 6, 1.0, Vec3::Y, true);
            }
            let (a, c) = (lens(-1.0, 0.46), lens(1.0, 0.46));
            m.tube(&[a, (a + c) * 0.5 + v3(0.0, h.mm(3.5), -h.mm(2.5)), c], &[h.mm(r); 3], 6, 1.0, Vec3::Y, true);
            // A stroke of light on each, or nobody would believe in the glass.
            m.with(Mat { emissive: 0.5, ..Mat::hex(0xffffff, layer::NONE, 0.3) });
            for x in [-33.5f32, 33.5] {
                let s = if k == 1 { 9.0 } else { 6.0 };
                m.tube(&[h.at(x + 7.0, y0 + s, z0 - 1.0), h.at(x + 13.0, y0 + s * 0.2, z0 - 2.2)], &[h.mm(0.9), h.mm(0.5)], 5, 1.0, Vec3::Z, true);
            }
        }
        3 => {
            // Pushed up on the brow, where goggles spend their lives.
            let off = 17.0 + hats::pile(p.cut) * 0.10;
            m.with(leather(0x3a2a20));
            let strap: Vec<Vec3> = (0..=44).map(|i| { let a = i as f32 / 44.0 * 360.0 - 180.0; h.c + over(a, lerp(-4.0, 33.0, smoothstep(150.0, 30.0, a.abs())), lerp(off, off + 5.0, smoothstep(78.0, 18.0, a.abs())) + 3.0 * smoothstep(110.0, 175.0, a.abs())) * h.hs * 1000.0 }).collect();
            m.tube(&strap, &[h.mm(9.5); 45], 8, 0.42, Vec3::Y, false);
            for x in [-1.0f32, 1.0] {
                m.at(h.at(x * 32.0, 58.0, 82.0 + off), Quat::from_rotation_y(-x * 0.26) * Quat::from_rotation_x(-PI * 0.5 + 0.38));
                m.with(brass);
                let k = h.hs * 1000.0;
                m.lathe(&[(0.027 * k, -0.016 * k), (0.029 * k, 0.006 * k), (0.0255 * k, 0.012 * k), (0.0225 * k, 0.008 * k)], 20, true);
                m.with(Mat { emissive: 0.12, ..Mat::hex(blend(0x2a5a62, 0x14202a, 0.3), layer::NONE, 0.08) });
                m.disc(0.006 * k, 0.0235 * k, 20, true);
                m.with(Mat { emissive: 0.5, ..Mat::hex(0xffffff, layer::NONE, 0.3) });
                m.cube(v3(-0.006, 0.0068, -0.006) * k, v3(0.0016, 0.0004, 0.0080) * k, 0.0);
                m.pop();
            }
            m.with(brass);
            m.tube(&[h.at(-8.0, 58.0, 88.0 + off), h.at(0.0, 60.0, 90.0 + off), h.at(8.0, 58.0, 88.0 + off)], &[h.mm(3.2); 3], 6, 1.0, Vec3::Y, true);
        }
        4 => {
            // Over his left eye. He never says which story is true.
            let patch = |u: f32, v: f32, lift: f32| {
                let r = (u * u + v * v).sqrt().min(1.0);
                let (x, y) = (-35.0 + u * 25.0, -11.0 + v * 21.0 - 3.0 * v.max(0.0) * u * u);
                h.at(x, y, skin_z(x, y) + lift + 5.0 * (1.0 - r * r))
            };
            m.with(leather(0x1f2028));
            let net: Vec<Vec<Vec3>> = (0..=8).map(|j| (0..=22).map(|i| { let (r, a) = (j as f32 / 8.0, i as f32 / 22.0 * TAU); patch(r * a.cos(), r * a.sin(), 3.4) }).collect()).collect();
            grid(&mut m, &net, &|_| Vec3::NEG_Z);
            m.with(leather(0x4a4048));
            let rim: Vec<Vec3> = (0..=26).map(|i| { let a = i as f32 / 26.0 * TAU; patch(a.cos(), a.sin(), 3.6) }).collect();
            m.tube(&rim, &[h.mm(1.3); 27], 5, 1.0, Vec3::Z, false);
            // The strap goes up over the brow on one side and down behind the ear on the other.
            m.with(leather(0x1f2028));
            let up: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; let (x, y) = (lerp(-16.0, 44.0, t), lerp(4.0, 40.0, t)); h.at(x, y, front(x, y) + 2.0) }).collect();
            m.tube(&up, &[h.mm(3.4); 13], 6, 0.35, Vec3::Z, true);
            let back: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; h.c + over(lerp(-50.0, -178.0, t), lerp(-16.0, -4.0, t), 2.6) * h.hs * 1000.0 }).collect();
            m.tube(&back, &[h.mm(3.4); 17], 6, 0.35, Vec3::Y, true);
        }
        5 => {
            let z = skin_z(34.0, -20.0) + 12.0;
            m.with(brass);
            let rim: Vec<Vec3> = (0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; h.at(34.0 + 21.5 * a.cos(), -11.0 + 20.0 * a.sin(), z - 4.0 * a.cos().max(0.0)) }).collect();
            m.tube(&rim, &[h.mm(1.9); 29], 6, 1.0, Vec3::Z, false);
            let chain = h.line(&[[55.0, -14.0, z - 6.0], [64.0, -46.0, z - 22.0], [60.0, -96.0, z - 24.0], [48.0, -150.0, z - 16.0]], 22);
            m.tube(&chain, &(0..=22).map(|i| h.mm(if i % 2 == 0 { 1.5 } else { 0.7 })).collect::<Vec<_>>(), 5, 1.0, Vec3::Z, true);
        }
        _ => {}
    }
    match p.mask {
        1 => {
            // Over the nose, knotted behind, a point down on the chest.
            let top = p.face.tip + 9.0;
            let at = |u: f32, v: f32| {
                let a = u * 1.52;
                let y = lerp(top - 15.0 * u * u, lerp(-150.0, -72.0, u.abs().powf(0.8)), v);
                let (sn, cs) = a.sin_cos();
                let deep = lerp(74.0, 52.0, smoothstep(-70.0, -120.0, y));
                let z = (front(0.0, y.max(-70.0)) + 17.0).max(80.0) * cs.max(0.0).powf(0.72) - 4.0 * v;
                h.at(sn * (deep + 9.0) * 1.03, y, z - 8.0 * u * u + 2.4 * ((u * 9.0).sin() * v))
            };
            for (lift, tint, up) in [(0.0f32, 1.0f32, -1.0f32), (-1.6, 0.6, 1.0)] {
                m.with(accent.tint(tint));
                let net: Vec<Vec<Vec3>> = (0..=12).map(|j| (0..=30).map(|i| at(i as f32 / 15.0 - 1.0, j as f32 / 12.0) + v3(0.0, 0.0, -h.mm(lift))).collect()).collect();
                grid(&mut m, &net, &|q| v3(q.x - h.c.x, 0.0, q.z - h.c.z) * -up);
            }
            m.with(accent.tint(0.62));
            let edge: Vec<Vec3> = (0..=30).map(|i| at(i as f32 / 15.0 - 1.0, 0.0)).collect();
            m.tube(&edge, &[h.mm(1.5); 31], 6, 1.0, Vec3::Y, true);
            for u in [-0.45f32, 0.40, 0.05] {
                let crease: Vec<Vec3> = (0..=8).map(|i| { let v = i as f32 / 8.0; at(u * (1.0 - 0.4 * v), 0.10 + 0.55 * v) + v3(0.0, 0.0, -h.mm(0.8)) }).collect();
                m.tube(&crease, &(0..=8).map(|i| h.mm(1.1 * (1.0 - i as f32 / 8.5))).collect::<Vec<_>>(), 4, 0.5, Vec3::Z, true);
            }
        }
        2 => {
            // A stalk of something, chewed on one end.
            let y = p.face.mouth[0];
            let line = h.line(&[[9.0, y, 78.0], [22.0, y - 3.0, 100.0], [44.0, y - 1.0, 126.0], [70.0, y + 7.0, 148.0]], 12);
            m.with(cloth(0xc9ae58));
            m.tube(&line, &[h.mm(1.4); 13], 6, 1.0, Vec3::Y, true);
            m.with(cloth(0xdcc46e));
            for i in 6..13 {
                let d = (line[i.min(11) + 1] - line[i.min(11)]).normalize();
                for s in [-1.0f32, 1.0] {
                    m.tuft(line[i], d + Vec3::Y * 0.55 * s, Vec3::NEG_Z, h.mm(15.0), h.mm(3.0), 0.05);
                }
            }
        }
        3 => {
            // Steel over mouth and jaw, with slits to breathe through.
            let top = p.face.tip + 6.0;
            let low = -12.0 - 97.5 * p.face.chin - 3.0;
            let at = |u: f32, v: f32, lift: f32| {
                let a = u * 1.36;
                let y = lerp(top - 6.0 * u * u + 6.0 * (1.0 - (u * 5.0).abs()).max(0.0), low + 26.0 * u * u, v);
                let t = v * v;
                let j = p.face.jaw;
                h.at(a.sin() * lerp(74.0, 60.0 * j, t), y, (front(0.0, y.max(low + 14.0)) + 10.0 + lift) * a.cos().powf(0.80) + lift * 0.3)
            };
            let plate = steel(0x4b5060, 0.36);
            for (lift, tint, s) in [(0.0f32, 1.0f32, 1.0f32), (-2.4, 0.4, -1.0)] {
                m.with(plate.tint(tint));
                let net: Vec<Vec<Vec3>> = (0..=12).map(|j| (0..=30).map(|i| at(i as f32 / 15.0 - 1.0, j as f32 / 12.0, lift)).collect()).collect();
                grid(&mut m, &net, &|q| v3(q.x - h.c.x, 0.0, q.z - h.c.z) * s);
            }
            m.with(steel(0xaab0be, 0.3));
            for v in [0.0f32, 1.0] {
                let edge: Vec<Vec3> = (0..=30).map(|i| at(i as f32 / 15.0 - 1.0, v, 0.0)).collect();
                m.tube(&edge, &[h.mm(1.8); 31], 6, 1.0, Vec3::Y, true);
            }
            m.with(Mat { emissive: 0.35, ..accent });
            for x in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let v = 0.34 + 0.15 * k as f32;
                    let slit: Vec<Vec3> = (0..=5).map(|i| at(x * lerp(0.16, 0.44 - 0.05 * k as f32, i as f32 / 5.0), v, 1.2)).collect();
                    m.tube(&slit, &[h.mm(1.9); 6], 5, 0.5, Vec3::Z, true);
                }
            }
            m.with(leather(0x2a2426));
            for x in [-1.0f32, 1.0] {
                m.tube(&h.line(&[[x * 73.0, top - 8.0, 14.0], [x * 80.0, -20.0, -14.0], [x * 70.0, -6.0, -62.0], [x * 10.0, -2.0, -112.0]], 16), &[h.mm(3.6); 17], 6, 0.4, Vec3::Y, true);
            }
        }
        _ => {}
    }
    // One is lost sooner or later: some of these are only worn on one side.
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let Some(o) = lobe(p, &h, x) else { continue };
        match p.rings {
            1 => {
                m.with(brass);
                m.at(o + v3(x * h.mm(2.0), 0.0, 0.0), Quat::IDENTITY);
                m.blob(1, |d| d * h.mm(3.4));
                m.pop();
            }
            2 => {
                m.with(brass);
                for k in 0..=(i * (p.ears == 0) as usize) {
                    let r = h.mm([10.0, 6.5][k]);
                    let c = o + v3(x * h.mm(1.5), h.mm(14.0 * k as f32) - r * 0.8, h.mm(5.0 * k as f32));
                    let ring: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; c + v3(x * 0.25 * a.sin(), a.cos(), a.sin()) * r }).collect();
                    m.tube(&ring, &[h.mm(1.5); 19], 6, 1.0, Vec3::X, false);
                }
            }
            3 => {
                m.with(brass);
                m.cylinder(o, o - Vec3::Y * h.mm(16.0), h.mm(0.8), h.mm(0.8), 5, false);
                m.with(Mat { emissive: 0.45, rough: 0.2, ..accent });
                m.at(o - Vec3::Y * h.mm(27.0), Quat::IDENTITY);
                m.lathe(&[(0.0, -h.mm(13.0)), (h.mm(5.0), -h.mm(4.0)), (0.0, h.mm(12.0))], 6, true);
                m.pop();
            }
            4 if x > 0.0 => {
                m.with(brass);
                m.cylinder(o, o - Vec3::Y * h.mm(10.0), h.mm(0.9), h.mm(0.9), 5, false);
                for (c, l, w, a) in [(accent, 74.0f32, 9.0f32, 0.16f32), (cloth(0xf1ece0), 60.0, 7.0, -0.14)] {
                    m.with(c);
                    m.tuft(o - Vec3::Y * h.mm(8.0), v3(0.10 + a, -1.0, 0.16 + a), v3(x, 0.1, -0.35), h.mm(l), h.mm(w), 0.10);
                }
            }
            _ => {}
        }
    }
    if p.aid {
        // Behind the ear, in the colour of the week: nobody has to look for it.
        m.with(Mat::hex(0x2f8f98, layer::NONE, 0.35));
        m.tube(&h.line(&[[76.0, -4.0, -20.0], [80.0, -4.0, -28.0], [82.0, -20.0, -33.0], [79.0, -38.0, -31.0]], 10), &(0..=10).map(|i| h.mm(between(&[2.5, 4.6, 5.2, 4.4, 3.0], i as f32 / 10.0))).collect::<Vec<_>>(), 8, 0.8, Vec3::X, true);
        m.with(Mat::hex(0xe9eef2, layer::NONE, 0.3));
        m.tube(&h.line(&[[76.0, -4.0, -20.0], [80.0, 1.0, -10.0], [84.0, -12.0, -3.0], [80.0, -24.0, -7.0]], 10), &[h.mm(1.1); 11], 5, 1.0, Vec3::X, true);
        m.at(h.at(80.0, -25.0, -7.0), Quat::IDENTITY);
        m.blob(1, |d| d * h.mm(3.4));
        m.pop();
    }
    b.attach(HEAD, m);
    neck(b, p, solid);
}

fn neck(b: &mut Body, p: &Person, _solid: &Field) {
    let (n, k) = (b.j(NECK), b.build.bulk.sqrt());
    let accent = p.accent();
    let brass = steel(0xd6a848, 0.28);
    let mut m = Builder::new();
    match p.neck {
        1 => {
            b.wound(0.068 * k + 0.006, 0.027, 0.012, accent);
            b.tail(0.036, 0.0, 0.52, 0.104, 7, accent, 1.25);
        }
        2 => {
            m.with(accent.tint(0.8));
            let c = n + v3(0.0, 0.006, -0.002);
            let ring: Vec<Vec3> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; c + v3(a.sin() * 0.058 * k, 0.006 * a.cos(), a.cos() * 0.056 * k + 0.004) }).collect();
            m.tube(&ring, &[0.0085; 31], 8, 0.5, Vec3::Y, false);
            m.with(brass);
            m.at(c + v3(0.0, -0.024, -0.062 * k - 0.004), Quat::IDENTITY);
            m.blob(2, |d| d * v3(0.0165, 0.0170, 0.0165));
            m.lathe(&[(0.0168, -0.0040), (0.0186, -0.0015), (0.0168, 0.0010)], 18, true);
            m.with(Mat::hex(0x2a2018, layer::NONE, 0.8));
            m.cube(v3(0.0, -0.0105, -0.0130), v3(0.0022, 0.0075, 0.0040), 0.001);
            m.pop();
        }
        3 | 4 => {
            // Round the neck and down on whatever is worn: the cloth is measured roughly, but outside.
            let mut f = Field::default();
            super::wear::trunk(b, &p.frame, &mut f, 0.030);
            let key = p.neck == 4;
            let low = if key { 0.185 } else { 0.105 };
            let at = |a: f32| {
                let (sn, cs) = a.sin_cos();
                let front = cs.max(0.0).powf(1.6);
                let y = n.y + 0.004 - low * front;
                let (q, nn) = project(&f, v3(n.x + sn * lerp(0.080 * k, 0.030, front), y, if cs > 0.0 { -0.30 } else { 0.16 }));
                q + nn * 0.006
            };
            if key {
                m.with(cloth(0x6b4a34));
                let line: Vec<Vec3> = (0..=48).map(|i| at(i as f32 / 48.0 * TAU)).collect();
                m.tube(&line, &[0.0022; 49], 5, 1.0, Vec3::Y, false);
                m.with(brass);
                m.at(at(0.0) + v3(0.0, -0.034, -0.004), Quat::from_rotation_z(0.10));
                let bow: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v3(a.sin() * 0.012, 0.022 + a.cos() * 0.012, 0.0) }).collect();
                m.tube(&bow, &[0.0030; 17], 6, 1.0, Vec3::Z, false);
                m.cylinder(v3(0.0, 0.010, 0.0), v3(0.0, -0.034, 0.0), 0.0032, 0.0032, 7, true);
                m.cube(v3(0.008, -0.028, 0.0), v3(0.007, 0.0030, 0.0020), 0.0);
                m.cube(v3(0.006, -0.019, 0.0), v3(0.005, 0.0030, 0.0020), 0.0);
                m.pop();
            } else {
                for i in 0..38 {
                    let c = at(i as f32 / 38.0 * TAU);
                    m.with(if i % 5 == 0 { brass } else if i % 2 == 0 { Mat { rough: 0.3, ..accent } } else { Mat::hex(0xeae2d2, layer::NONE, 0.3) });
                    m.at(c, Quat::IDENTITY);
                    let r = if i % 5 == 0 { 0.0092 } else { 0.0072 };
                    m.blob(1, |d| d * r);
                    m.pop();
                }
            }
        }
        _ => {}
    }
    b.attach(CHEST, m);
}
