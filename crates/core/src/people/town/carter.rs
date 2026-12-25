//! A carter. He has to be at the other end of the Avenue by six, and has been doing this road for longer
//! than anybody has been fighting on it.

use crate::body::*;
use crate::cast::*;
use crate::doll::{Look, Stage};
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::arms::{AXLE, TRACK};
use crate::people::haberdashery::*;
use crate::rig::{bone::*, *};
use crate::scene::DrawList;
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// Draws the cart behind him. `at` is where he stands and which way he looks, without his size; `rolled` is
/// how far it has come, in metres, and turns the wheels. Takes three keys.
pub fn draw_cart(stage: &Stage, at: &Mat4, rolled: f32, look: &Look, key: u32, list: &mut DrawList) {
    stage.draw_gear(Gear::Cart, key, at, look, list);
    for (i, x) in [-0.5f32, 0.5].into_iter().enumerate() {
        let m = *at * Mat4::from_rotation_translation(Quat::from_rotation_x(-rolled / AXLE.y), AXLE + Vec3::X * x * TRACK);
        stage.draw_gear(Gear::Wheel, key + 1 + i as u32, &m, look, list);
    }
}

pub(crate) fn carter() -> Body {
    let mut b = Body::new(Build { leg: 0.98, torso: 0.96, arm: 1.00, shoulders: 0.94, hips: 0.98, head: 1.20, low: 0.004, bulk: 0.95, scale: 0.96 });
    b.coarse *= 1.20;
    let (drab, blue, wool) = (cloth(0x7d6a50), cloth(0x4a607a), cloth(0xa8483a));
    let (cream, felt) = (cloth(0xdccfb0), cloth(0x5a4c40));
    let shirt = top(&b, &Top { g: 0.012, female: 0.0, sleeve: 0.97, cuff: 0.004, bare: false });
    let mut coat = top(&b, &Top { g: 0.032, female: 0.0, sleeve: 0.86, cuff: 0.022, bare: false });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    coat.push(Solid::Limb { a: v3(0.0, h.y - 0.06, -0.180), b: v3(0.0, n.y + 0.036, -0.074), ra: 0.034, rb: 0.080 }, CHEST, 0.008, true);
    let pants = legs(&b, 0.018);
    let mut wrap = Field::default();
    b.scarf(&mut wrap, 0.074, 0.028, 0.012);
    for f in [&shirt, &pants, &coat, &wrap] {
        b.occlude(f);
    }
    let tan = 0xd9a27e;
    let looks = Face {
        iris: [0x3a4450, 0x9db0bc], line: 0x5e5650, skin: tan, jaw: 1.10, chin: 1.02, nose: 1.34, tip: -56.0, eye: [33.8, -9.5, 17.5, 8.6], tilt: -0.10, soft: 0.70, pupil: 1.02, lash: 0.30, flick: 0.06,
        brow: [15.4, 20.5, 7.4, -0.10, 0.16], mouth: [-80.0, 14.0, -0.02, 0.0], age: 1.0, blush: 0.25, ..Face::default()
    };
    let face = b.face(&looks);
    let hair = Hair { root: 0x77706c, tip: 0xcfc8c0, full: 0.0, body: 4.0, ..Hair::default() };
    let mut locks = pointed(tufts(back(10, [94.0, 266.0], 8.0, -72.0, 90.0, 14.0, 6.0), 2, 14.0));
    locks.extend(pointed(both(&[lock([62.0, 18.0], [75.0, -52.0, 28.0], 11.0, 7.0), lock([76.0, 16.0], [82.0, -36.0, 8.0], 12.0, 8.0)])));
    b.hair(&hair, &locks);
    b.beard(&hair, &looks, 5.0);
    b.moustache(&hair, &looks, &face, 46.0, 12.5, 20.0);
    // ---- A hat that has been rained on, sat on and, once, eaten from.
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_z(-0.06) * Quat::from_rotation_x(0.04), c + v3(0.0, 0.048, 0.006) * hs));
    let brim = |u: f32, v: f32| { let a = u * TAU; let r = lerp(0.106, 0.198 + 0.010 * (a * 2.0 + 0.4).sin(), v); v3(a.sin() * r, 0.004 - 0.030 * v * v * (0.55 + 0.45 * (a * 2.0).cos()) + 0.008 * v * (a * 5.0 + 1.0).sin(), a.cos() * r * 1.03) };
    for (lift, mat, up) in [(0.0024f32, felt, 1.0f32), (-0.0024, felt.tint(0.5), -1.0)] {
        m.with(mat);
        grid(&mut m, &(0..=7).map(|j| (0..=52).map(|i| brim(i as f32 / 52.0, j as f32 / 7.0) + Vec3::Y * lift).collect()).collect::<Vec<Vec<Vec3>>>(), &|_| Vec3::Y * up);
    }
    m.with(felt.tint(0.84));
    m.tube(&(0..=52).map(|i| brim(i as f32 / 52.0, 1.0)).collect::<Vec<_>>(), &[0.0044; 53], 6, 1.0, Vec3::Y, false);
    m.with(felt.tint(0.30));
    m.disc(0.0, 0.108, 32, false);
    m.with(felt);
    // Low, and pushed in on top.
    let crown = |t: f32, a: f32| { let shape = [(0.1080f32, 0.004f32), (0.1070, 0.040), (0.1020, 0.074), (0.0820, 0.094), (0.0480, 0.090), (0.0, 0.080)]; let f = t * 5.0; let i = (f as usize).min(4); let (r, y) = (lerp(shape[i].0, shape[i + 1].0, f - i as f32), lerp(shape[i].1, shape[i + 1].1, f - i as f32)); v3(a.sin() * r, y + 0.007 * (a * 2.0 + 0.8).sin() * t, a.cos() * r * 1.06) };
    grid(&mut m, &(0..=12).map(|j| (0..=44).map(|i| crown(j as f32 / 12.0, i as f32 / 44.0 * TAU)).collect()).collect::<Vec<Vec<Vec3>>>(), &|p| p - v3(0.0, 0.02, 0.0));
    m.with(wool.tint(0.8));
    m.lathe(&[(0.1095, 0.006), (0.1105, 0.012), (0.1090, 0.030)], 40, true);
    // In the band the ticket for the toll bridge, there and back.
    m.at(v3(0.078, 0.030, -0.084), Quat::from_rotation_y(-0.74) * Quat::from_rotation_z(-0.18));
    m.with(cloth(0xf4e6c0));
    m.cube(Vec3::ZERO, v3(0.0150, 0.0230, 0.0011), 0.0);
    m.with(wool);
    m.cube(v3(0.0, 0.0080, -0.0014), v3(0.0100, 0.0022, 0.0004), 0.0);
    m.pop();
    m.pop();
    b.attach(HEAD, m);

    let folds = b.creases(0.0068);
    b.wear_folded(&pants, 0.0150, 0.04, Some(&folds), &|_, _| blue);
    b.trousers(&pants, blue);
    b.wear_folded(&shirt, 0.0135, 0.04, Some(&folds), &|_, _| cream);
    b.wear_folded(&coat, 0.0124, 0.045, Some(&folds), &|_, _| drab);
    b.seams(&coat, drab, true, &[]);
    b.elbows(&coat, drab);
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.034, 0.080, t) + 0.006), lerp(h.y - 0.018, n.y - 0.030, t), -0.25) }).collect();
        b.band(&coat, &edge, 0.0130, 0.0034, 0.0005, drab.tint(0.62));
        b.stud(&coat, v3(x * 0.118, h.y + 0.070, -0.3), |m| {
            m.with(drab.tint(0.82));
            m.cube(v3(0.0, 0.0, 0.0080), v3(0.044, 0.042, 0.0080), 0.006);
            m.with(drab.tint(1.10));
            m.cube(v3(0.0, 0.036, 0.0120), v3(0.047, 0.014, 0.0090), 0.005);
        });
    }
    // Leather over the shoulders, where the rope goes on the way uphill.
    for s in 0..2 {
        let a = b.j(ARM[s]);
        b.patch(&coat, a + v3(-SIDE[s] * 0.030, 0.10, -0.02), 0.046, 0.10, leather(0x5e4430));
    }
    for (p, r, a, c) in [(v3(0.105, n.y - 0.200, 0.3), 0.036f32, 0.20f32, 0x4a607au32), (v3(-0.080, h.y + 0.130, 0.3), 0.032, -0.24, 0x8a5a3c)] {
        b.patch(&coat, p, r, a, cloth(c));
    }
    b.wound(0.074, 0.028, 0.012, wool);
    b.tail(0.036, 0.0, 0.34, 0.100, 6, wool, 0.9);
    lined(&mut b, 0.540, 1.460, 0.420, 0.070, 0.020, drab, drab.tint(0.5), Some((drab.tint(0.6), 0.0040)), Cord::folds(drab.tint(0.42), 0.0032, 8));
    belt(&mut b, &shirt, 0.036, 0.036, leather(0x4a3626), Some(steel(0x8a8478, 0.4)));
    // Mittens without fingers, knitted by somebody with other things on her mind.
    let mut mitts = Field::default();
    let mut fingers = Field::default();
    for s in 0..2 {
        b.hand(&mut mitts, s, 0.72, 0.0036, 0);
        b.hand(&mut fingers, s, 0.72, 0.0, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        mitts.limb(FORE[s], e.lerp(w, 0.82), w, 0.041, 0.036, 0.01);
    }
    b.wear(&mitts, 0.0080, 0.012, &|_, _| cloth(0x6a7a5a));
    b.wear(&fingers, 0.0060, 0.006, &|_, _| skin(tan));
    turnup(&mut b, &pants, blue.tint(1.3));
    b.boots(0.017, 0.34, leather(0x4a382a), sole(), None);
    b
}

/// Trousers turned up over the boots, once more than was meant.
fn turnup(b: &mut Body, pants: &Field, m: Mat) {
    for s in 0..2 {
        let q = b.j(FOOT[s]).lerp(b.j(SHIN[s]), 0.30);
        b.band(pants, &ring(q, q.y, Vec2::splat(0.085), 0.0, 1.0, 20), 0.040, 0.0064, 0.0016, m);
    }
}
