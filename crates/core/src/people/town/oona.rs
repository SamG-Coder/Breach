//! Oona, the binder. She has been stuck to something for sixty years, and has never minded.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use glam::{Mat4, Quat, Vec2, Vec3};

pub(crate) fn oona() -> Body {
    let mut b = Body::new(Build { leg: 0.90, torso: 0.86, arm: 0.95, shoulders: 0.76, hips: 0.98, head: 1.36, low: 0.022, bulk: 0.80, scale: 0.83 });
    b.coarse *= 1.18;
    let (slate, cream, cuffs) = (cloth(0x4d4a68), cloth(0xefe6d2), cloth(0x2f3a4c));
    let (brass, iron) = (steel(0xd9a441, 0.28), steel(0x454a56, 0.42));
    let glue = Mat::hex(0xf6e6b4, layer::NONE, 0.30);
    let blouse = top(&b, &Top { g: 0.014, female: 0.45, sleeve: 0.94, cuff: 0.012, bare: false });
    let dress = top(&b, &Top { g: 0.024, female: 0.45, sleeve: 0.0, cuff: 0.0, bare: true });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let pants = legs(&b, -0.018);
    // Over her sleeves she wears other sleeves, and those have seen everything.
    let mut over_ = Field::default();
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        over_.limb(FORE[s], e.lerp(w, -0.02), e.lerp(w, 0.86), 0.064, 0.052, 0.01);
    }
    for f in [&blouse, &dress, &pants, &over_] {
        b.occlude(f);
    }
    let brown = 0xc4936c;
    let looks = Face {
        iris: [0x3a2412, 0xb88850], line: 0x5a4a44, skin: brown, lips: 0xa8685a, jaw: 0.95, chin: 0.92, nose: 1.02, tip: -50.0, grace: 0.62, eye: [35.0, -12.0, 19.5, 10.4], tilt: -0.04, soft: 0.55, lash: 0.26, flick: 0.10,
        brow: [19.0, 17.5, 3.0, -0.08, 0.16], mouth: [-68.0, 13.0, 0.04, 0.10], age: 1.0, blush: 0.14, ..Face::lady()
    };
    b.face(&looks);
    // White, up, and pinned with what lay on the bench.
    let hair = Hair { root: 0xc9c4c8, tip: 0xffffff, full: 10.0, body: 6.0, part: 12.0, ..Hair::default() };
    const KNOT: [f32; 3] = [0.0, 88.0, -76.0];
    let mut locks = both(&[
        drawn(&[[14.0, 74.0], [38.0, 70.0], [62.0, 62.0], [86.0, 50.0], [102.0, 34.0]], KNOT, 16.0, 12.0),
        drawn(&[[22.0, 48.0], [38.0, 44.0], [52.0, 36.0], [62.0, 22.0], [70.0, 6.0]], KNOT, 13.0, 10.0),
        drawn(&[[112.0, 10.0], [120.0, -12.0], [136.0, -30.0], [154.0, -42.0], [172.0, -46.0]], KNOT, 13.0, 8.0),
    ].concat());
    locks.extend(pointed(vec![lock([54.0, 44.0], [78.0, -58.0, 30.0], 6.0, 14.0).bend(-7.0), lock([-56.0, 42.0], [-79.0, -40.0, 28.0], 6.5, 15.0).bend(8.0), lock([-30.0, 52.0], [-58.0, -12.0, 78.0], 4.6, 16.0).bend(9.0), lock([140.0, -30.0], [46.0, -92.0, -54.0], 6.0, 8.0).bend(5.0)]));
    b.hair(&hair, &locks);
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    let knot = c + v3(KNOT[0], KNOT[1], -KNOT[2]) * 0.001 * hs;
    m.at(knot + v3(0.0, 0.014, 0.004) * hs, Quat::from_rotation_x(0.55));
    m.with(hair.mat(0.25).model(model::STANDARD));
    m.blob(3, |d| d * v3(0.046, 0.036, 0.045) * hs);
    for k in 0..5 {
        let a0 = k as f32 * 1.26;
        let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; let a = a0 + t * 3.4; v3(a.sin() * lerp(0.047, 0.019, t), lerp(-0.006, 0.036, t.powf(0.8)), a.cos() * lerp(0.046, 0.018, t)) * hs }).collect();
        m.with(hair.mat(0.20 + 0.16 * (k % 3) as f32).model(model::STANDARD));
        m.tube(&line, &(0..=16).map(|i| 0.0120 * hs * (1.0 - 0.5 * i as f32 / 16.0)).collect::<Vec<_>>(), 7, 0.75, Vec3::Y, true);
    }
    m.pop();
    // A bone folder, an awl, and a brush that is not quite dry.
    for (a, tilt, what) in [(0.75f32, 0.25f32, 0u8), (-0.70, 0.10, 1), (1.35, -0.35, 2)] {
        m.at(knot + v3(0.0, 0.016, 0.004) * hs, Quat::from_rotation_z(a) * Quat::from_rotation_x(tilt));
        match what {
            0 => {
                m.with(cloth(0xf4ecd8));
                m.tube(&[v3(0.0, -0.075, 0.0) * hs, v3(0.0, 0.070, 0.0) * hs, v3(0.0, 0.096, 0.0) * hs], &[0.0085 * hs, 0.0085 * hs, 0.0020 * hs], 8, 0.34, Vec3::Z, true);
            }
            1 => {
                m.with(cloth(0x8a4a2a));
                m.lathe(&[(0.0, 0.060 * hs), (0.0095 * hs, 0.066 * hs), (0.0115 * hs, 0.088 * hs), (0.0, 0.100 * hs)], 10, false);
                m.with(steel(0xc3c9d6, 0.25));
                m.cylinder(v3(0.0, -0.080, 0.0) * hs, v3(0.0, 0.062, 0.0) * hs, 0.0004, 0.0030 * hs, 7, false);
            }
            _ => {
                m.with(cloth(0x3f6a78));
                m.cylinder(v3(0.0, -0.060, 0.0) * hs, v3(0.0, 0.074, 0.0) * hs, 0.0044 * hs, 0.0050 * hs, 8, true);
                m.with(steel(0xc3c9d6, 0.3));
                m.cylinder(v3(0.0, 0.074, 0.0) * hs, v3(0.0, 0.088, 0.0) * hs, 0.0060 * hs, 0.0066 * hs, 8, true);
                m.with(glue);
                m.tuft(v3(0.0, 0.086, 0.0) * hs, Vec3::Y, Vec3::Z, 0.032 * hs, 0.0080 * hs, 0.0);
            }
        }
        m.pop();
    }
    // The lens: a brass barrel over her right eye, on a strap, with a second glass turned up.
    let (ex, ey) = (looks.eye[0] * 0.001, looks.eye[1] * 0.001);
    let z = skin_at(&looks, 0.030, ey).0.z;
    m.at(c + v3(ex + 0.001, ey + 0.001, z - 0.004) * hs, Quat::from_rotation_y(-0.20) * Quat::from_rotation_x(-PI * 0.5));
    m.push(Mat4::from_scale(Vec3::splat(hs)));
    m.with(brass);
    m.lathe(&[(0.0270, -0.012), (0.0280, 0.004), (0.0240, 0.008), (0.0240, 0.020), (0.0275, 0.024), (0.0275, 0.031), (0.0225, 0.033), (0.0215, 0.027)], 26, true);
    m.with(Mat { emissive: 0.22, ..Mat::hex(0x7fc4b8, layer::NONE, 0.08) });
    m.disc(0.0275, 0.0220, 24, true);
    m.with(Mat::glow(0xf4fffb, 1.0));
    m.tube(&(0..=8).map(|i| { let a = lerp(2.2, 3.6, i as f32 / 8.0); v3(a.sin() * 0.0150, 0.0282, a.cos() * 0.0150) }).collect::<Vec<_>>(), &[0.0003, 0.0011, 0.0015, 0.0016, 0.0016, 0.0016, 0.0015, 0.0011, 0.0003], 5, 0.4, Vec3::Y, true);
    m.with(brass);
    m.at(v3(0.0, 0.026, -0.034), Quat::from_rotation_x(-0.75));
    let ring_: Vec<Vec3> = (0..=22).map(|i| { let a = i as f32 / 22.0 * TAU; v3(a.sin() * 0.0170, 0.0, -0.012 + a.cos() * 0.0170) }).collect();
    m.tube(&ring_, &[0.0022; 23], 6, 1.0, Vec3::Y, false);
    m.pop();
    m.pop();
    m.pop();
    m.with(leather(0x5a3a26));
    for s in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; c + over(s * lerp(if s > 0.0 { 46.0 } else { 0.0 }, 178.0, t), lerp(if s > 0.0 { -10.0 } else { 6.0 }, 14.0, smoothstep(0.0, 0.5, t)) + if s < 0.0 { 24.0 * (1.0 - t).powi(2) } else { 0.0 }, lerp(3.0, 15.0, smoothstep(0.10, 0.42, t))) * hs }).collect();
        m.tube(&line, &[0.0062 * hs; 17], 6, 0.42, Vec3::Y, false);
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.85);

    let folds = b.creases(0.0062);
    b.wear(&pants, 0.0170, 0.04, &|_, _| slate);
    b.wear_folded(&blouse, 0.0130, 0.04, Some(&folds), &|_, _| cream);
    b.wear_folded(&dress, 0.0124, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| slate);
    b.wear_folded(&over_, 0.0105, 0.02, Some(&|p| 0.0024 * (p.y * 210.0).sin()), &|_, _| cuffs);
    b.placket(&dress, slate, (n.y - 0.060, h.y + 0.150), 4, brass);
    b.flaps(&blouse, Vec2::new(0.052, 0.052), 0.040, 0.034, 0.050, 0.20, cream);
    hands_from(&mut b, brown, 0.34, 0.90);
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        for t in [0.02f32, 0.84] {
            b.band(&over_, &hoop(e, w, t, 0.085, 0.0, 0.0, 20), 0.0130, 0.0040, 0.0006, cuffs.tint(1.5));
        }
        // Glue. Some of it is older than the town.
        let mut g = Rng::new(7 + s as u64);
        for _ in 0..9 {
            let (t, a, r) = (g.range(0.12, 0.80), g.range(-2.4, 0.6), g.range(0.0060, 0.0125));
            let p = e.lerp(w, t) + v3(a.sin() * 0.08 * SIDE[s], 0.02, a.cos() * -0.08);
            b.stud(&over_, p, |m| {
                m.with(glue);
                m.push(Mat4::from_scale(v3(1.0, g.range(1.0, 1.9), 0.42)));
                m.blob(1, |d| d * r);
                m.pop();
            });
        }
    }
    lined(&mut b, 0.0, 1.0, 0.090, 0.075, 0.0, slate, slate.tint(0.5), Some((slate.tint(0.6), 0.0040)), Cord::folds(slate.tint(0.42), 0.0030, 10));
    // ---- The apron is made of what is left over: marbled paper, combed while it was wet.
    let mut under = dress.clone();
    under.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS));
    let sea = cloth(0x1f6f78);
    let mut waves = vec![];
    for row in 0..15 {
        let v0 = 0.030 + 0.064 * row as f32;
        let m = [cloth(0xf2d9a0), cloth(0xc8473a), cloth(0x7fc4c0), cloth(0xe8a53c)][(row * 3 + row / 4) % 4];
        let path: Vec<Vec2> = (0..=60).map(|i| { let u = i as f32 / 60.0; Vec2::new(lerp(0.02, 0.98, u), v0 + 0.021 * ((u * 9.0 + (row % 2) as f32 * 0.5) * TAU * 0.5).sin().abs().powf(0.55) - 0.010) }).collect();
        waves.push(Cord { mat: m, r: [0.0062, 0.0040, 0.0050, 0.0034][row % 4], path, taper: false });
    }
    apron(&mut b, &under, 0.245, 0.300, (0.52, 1.10), sea, cream.tint(0.9), (22, 18), |_, _| 1.0, &waves);
    belt(&mut b, &under, 0.040, 0.036, leather(0x6d4528), Some(brass));
    // A needle in the bib, with a red thread that is still attached to somewhere.
    b.stud(&under, v3(-0.050, h.y + 0.205, -0.3), |m| {
        m.with(steel(0xe0e4ec, 0.2));
        m.cylinder(v3(-0.016, -0.010, 0.017), v3(0.016, 0.012, 0.017), 0.0012, 0.0012, 5, true);
        m.with(cloth(0xd8402c));
        m.tube(&[v3(0.016, 0.012, 0.017), v3(0.030, 0.006, 0.019), v3(0.028, -0.030, 0.018), v3(0.040, -0.062, 0.018), v3(0.030, -0.100, 0.018)], &[0.0014; 5], 5, 1.0, Vec3::Z, true);
    });
    // The press: two iron plates, a screw and a wheel. Whatever she is thinking about is in it.
    let at = h + v3(0.200, -0.075, -0.020);
    let mut m = Builder::new();
    m.at(at, Quat::from_rotation_y(0.25));
    m.with(leather(0x6d4528));
    m.cube(v3(-0.012, 0.105, 0.0), v3(0.0060, 0.034, 0.018), 0.002);
    m.with(iron);
    m.cube(v3(0.0, -0.062, 0.0), v3(0.050, 0.0085, 0.066), 0.003);
    m.cube(v3(0.0, 0.066, 0.0), v3(0.014, 0.0085, 0.066), 0.003);
    for z in [-0.058f32, 0.058] {
        m.cylinder(v3(0.0, -0.060, z), v3(0.0, 0.066, z), 0.0068, 0.0068, 8, true);
    }
    m.with(cloth(0xb8382a));
    m.cube(v3(0.0, -0.036, 0.0), v3(0.042, 0.0165, 0.046), 0.003);
    m.with(cloth(0xf6efdc));
    m.cube(v3(0.0025, -0.036, 0.0), v3(0.0415, 0.0125, 0.0475), 0.001);
    m.with(iron);
    m.cube(v3(0.0, -0.011, 0.0), v3(0.046, 0.0080, 0.050), 0.003);
    m.with(steel(0xb0b6c4, 0.28));
    m.cylinder(v3(0.0, -0.004, 0.0), v3(0.0, 0.098, 0.0), 0.0088, 0.0088, 10, true);
    m.with(brass);
    let wheel: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; v3(a.sin() * 0.036, 0.094, a.cos() * 0.036) }).collect();
    m.tube(&wheel, &[0.0056; 21], 7, 1.0, Vec3::Y, false);
    for i in 0..3 {
        let a = i as f32 / 3.0 * PI;
        m.cylinder(v3(a.sin() * 0.036, 0.094, a.cos() * 0.036), v3(-a.sin() * 0.036, 0.094, -a.cos() * 0.036), 0.0036, 0.0036, 6, false);
    }
    m.pop();
    b.attach(HIPS, m);
    b.pouch(&under, h + v3(-0.200, 0.0, -0.020), v3(0.036, 0.040, 0.020), leather(0x6d4528), brass);
    b.boots(0.010, 0.22, leather(0x4a3a48), sole(), None);
    b
}
