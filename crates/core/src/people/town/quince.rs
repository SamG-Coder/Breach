//! Mother Quince, who keeps the inn. Nobody has ever left it without breakfast, or with a key.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

/// A key as long as a finger with a disc of wood that says which bed it belongs to. It hangs by its bow.
fn key(m: &mut Builder, no: &str, iron: Mat, tag: Mat) {
    m.with(iron);
    let bow: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; v3(a.sin() * 0.0130, -0.0130 + a.cos() * 0.0130, 0.0) }).collect();
    m.tube(&bow, &[0.0032; 15], 6, 1.0, Vec3::Z, false);
    m.cylinder(v3(0.0, -0.026, 0.0), v3(0.0, -0.082, 0.0), 0.0036, 0.0036, 7, true);
    m.cube(v3(0.0085, -0.074, 0.0), v3(0.0070, 0.0064, 0.0024), 0.0);
    m.cube(v3(0.0070, -0.060, 0.0), v3(0.0055, 0.0036, 0.0024), 0.0);
    m.with(tag);
    m.at(v3(-0.004, -0.030, 0.0075), Quat::from_rotation_z(0.16) * Quat::from_rotation_x(PI * 0.5));
    m.lathe(&[(0.0, -0.0024), (0.0170, -0.0024), (0.0170, 0.0024), (0.0, 0.0024)], 16, true);
    m.pop();
    m.with(cloth(0x5a2a1c));
    m.at(v3(-0.004, -0.030, 0.0102), Quat::from_rotation_z(0.16));
    m.tubes(no, 0.0170, false, 0.0013, true);
    m.pop();
}

pub(crate) fn quince() -> Body {
    let mut b = Body::new(Build { leg: 0.88, torso: 0.92, arm: 0.94, shoulders: 0.92, hips: 1.40, head: 1.28, low: 0.024, bulk: 1.22, scale: 0.92 });
    b.coarse *= 1.18;
    let k = b.build.bulk;
    let (gold_, cream, white) = (cloth(0xe0ac38), cloth(0xf4ead2), cloth(0xfbf7ee));
    let (iron, green) = (steel(0x4d515e, 0.42), cloth(0x5f8a3c));
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let blouse = top(&b, &Top { g: 0.012, female: 0.90, sleeve: 0.10, cuff: 0.020, bare: false });
    let mut dress = top(&b, &Top { g: 0.024, female: 0.90, sleeve: 0.0, cuff: 0.0, bare: true });
    // She tastes everything before it goes out.
    dress.ball(SPINE, h + v3(0.0, 0.110, -0.050), v3(0.172, 0.140, 0.140), 0.08);
    dress.ball(SPINE, h + v3(0.0, 0.060, 0.030), v3(0.180, 0.110, 0.130), 0.08);
    dress.carve_block(v3(0.0, h.y - 0.230, 0.0), v3(0.32, 0.20, 0.4), Quat::IDENTITY, 0.004);
    let whole = dress.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.290, -0.200), b: v3(0.0, n.y + 0.026, -0.052), ra: 0.030, rb: 0.092 };
    dress.push(throat, CHEST, 0.004, true);
    let pants = legs(&b, -0.022);
    let fore = arms(&b, 1.06);
    for f in [&blouse, &dress, &pants, &fore] {
        b.occlude(f);
    }
    let rosy = 0xf0bf9e;
    let looks = Face {
        iris: [0x3a4a24, 0xa8c070], line: 0x5a4038, skin: rosy, lips: 0xc8625a, jaw: 1.14, chin: 0.92, nose: 0.95, tip: -48.0, grace: 0.80, eye: [35.5, -11.5, 20.0, 11.4], tilt: 0.0, soft: 0.70, pupil: 1.02, lash: 0.26, flick: 0.12,
        brow: [18.6, 19.5, 4.0, 0.12, 0.12], mouth: [-67.0, 15.5, 0.12, 0.35], age: 0.62, blush: 0.75, ..Face::lady()
    };
    b.face(&looks);
    let hair = Hair { root: 0x8c7c78, tip: 0xe2d8d0, full: 11.0, body: 7.0, part: -8.0, ..Hair::default() };
    const KNOT: [f32; 3] = [0.0, 62.0, -98.0];
    let mut locks = both(&[
        drawn(&[[14.0, 76.0], [40.0, 72.0], [66.0, 64.0], [90.0, 50.0], [104.0, 34.0]], KNOT, 18.0, 15.0),
        drawn(&[[56.0, 42.0], [62.0, 27.0], [68.0, 12.0], [76.0, -4.0]], KNOT, 15.0, 14.0),
        drawn(&[[112.0, 10.0], [120.0, -12.0], [136.0, -30.0], [154.0, -42.0], [172.0, -46.0]], KNOT, 15.0, 10.0),
    ].concat());
    locks.extend(pointed(swept(&[[-66.0, -26.0, 10.0], [-54.0, -2.0, 13.0], [-40.0, 14.0, 14.0], [-24.0, 24.0, 13.0], [-10.0, 31.0, 10.0], [6.0, 30.0, 11.0], [22.0, 22.0, 13.0], [38.0, 11.0, 14.0], [53.0, -6.0, 13.0], [66.0, -30.0, 10.0]], -8.0, 16.0, 0.28, 0.20)));
    locks.extend(pointed(vec![lock([60.0, 40.0], [80.0, -52.0, 26.0], 6.0, 14.0).bend(-6.0), lock([-60.0, 40.0], [-81.0, -44.0, 26.0], 6.5, 14.0).bend(6.0)]));
    b.hair(&hair, &locks);
    let (c, hs) = (b.head(), b.build.head);
    let knot = c + v3(KNOT[0], KNOT[1], -KNOT[2]) * 0.001 * hs;
    let mut m = Builder::new();
    m.at(knot + v3(0.0, 0.010, 0.014) * hs, Quat::from_rotation_x(0.95));
    m.with(hair.mat(0.25).model(model::STANDARD));
    m.blob(3, |d| d * v3(0.058, 0.040, 0.056) * hs);
    for j in 0..7 {
        let a0 = j as f32 * 0.90;
        let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; let a = a0 + t * 3.0; v3(a.sin() * lerp(0.059, 0.022, t), lerp(-0.008, 0.041, t.powf(0.8)), a.cos() * lerp(0.057, 0.021, t)) * hs }).collect();
        m.with(hair.mat(0.10 + 0.20 * (j % 3) as f32).model(model::STANDARD));
        m.tube(&line, &(0..=16).map(|i| 0.0145 * hs * (1.0 - 0.5 * i as f32 / 16.0)).collect::<Vec<_>>(), 7, 0.75, Vec3::Y, true);
    }
    // Held by a wooden spoon.
    m.with(cloth(0xb98a56));
    m.tube(&[v3(-0.105, 0.012, 0.0) * hs, v3(0.060, 0.012, 0.0) * hs, v3(0.082, 0.012, 0.0) * hs], &[0.0050 * hs, 0.0056 * hs, 0.0070 * hs], 7, 1.0, Vec3::Y, true);
    m.at(v3(0.106, 0.012, 0.0) * hs, Quat::IDENTITY);
    m.blob(2, |d| d * v3(0.030, 0.010, 0.021) * hs);
    m.pop();
    m.pop();
    b.attach(HEAD, m);

    let folds = b.creases(0.0060);
    b.wear(&pants, 0.0180, 0.04, &|_, _| cream);
    b.wear_folded(&blouse, 0.0135, 0.04, Some(&folds), &|_, _| cream);
    b.wear_folded(&dress, 0.0132, 0.045, Some(&|p| folds(p) * 0.5), &|_, _| gold_);
    b.neckline(&whole, throat, 0.0120, green);
    b.turned(&blouse, 0.075, 0.052, cream.tint(1.06));
    b.wear(&fore, 0.0125, 0.03, &|_, _| skin(rosy));
    hands(&mut b, rosy, 0.45);
    b.flaps(&blouse, Vec2::new(0.060, 0.058), 0.038, 0.036, 0.050, 0.30, cream);
    b.stud(&blouse, v3(0.0, n.y - 0.056, -0.15), |m| {
        // A brooch: a small yellow fruit with one leaf.
        m.at(v3(0.0, 0.0, 0.014), Quat::IDENTITY);
        m.with(cloth(0xf6cc3c));
        m.blob(2, |d| d * v3(0.0140, 0.0125, 0.0080) + v3(0.0, 0.003 * (d.y > 0.6) as u8 as f32, 0.0));
        m.with(green);
        m.tuft(v3(0.002, 0.011, 0.002), v3(0.8, 0.7, 0.0), Vec3::Z, 0.018, 0.0052, 0.0);
        m.pop();
    });
    lined(&mut b, 0.0, 1.0, 0.085, 0.120, 0.024, gold_, gold_.tint(0.5), Some((green, 0.0046)), [Cord::folds(gold_.tint(0.46), 0.0034, 13), vec![Cord::level(green, 0.0034, 0.880)], Cord::twig(green, 0.0018, 0.925, 0.040, 16)].concat());
    // ---- White, starched, and not one spot on it at any hour of the day.
    let mut under = whole.clone();
    under.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS));
    let sewn = cloth(0xc9962c);
    let ring_ = |cu: f32, cv: f32, ru: f32, rv: f32, m: Mat, r: f32| Cord { mat: m, r, path: (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; Vec2::new(cu + a.sin() * ru, cv + a.cos() * rv * if a.cos() < -0.6 { 1.14 } else { 1.0 }) }).collect(), taper: false };
    apron(&mut b, &under, 0.300, 0.240, (0.44, 0.98), white, cloth(0xd8d0bc), (22, 20), |_, _| 1.0, &[
        ring_(0.42, 0.200, 0.090, 0.034, sewn, 0.0034), ring_(0.60, 0.215, 0.080, 0.030, sewn, 0.0034),
        Cord { mat: green, r: 0.0060, path: (0..=8).map(|i| { let t = i as f32 / 8.0; Vec2::new(lerp(0.44, 0.62, t), 0.160 - 0.018 * (t * PI).sin()) }).collect(), taper: true },
        Cord::level(sewn, 0.0022, 0.930), Cord::zigzag(sewn, 0.0020, (0.945, 0.975), 26),
    ]);
    belt(&mut b, &under, 0.052, 0.044, white, None);
    for (x, len) in [(-1.0f32, 0.40f32), (1.0, 0.36)] {
        // The bow behind.
        b.ribbon(HIPS, h + v3(x * 0.020, 0.040, 0.215 * k * 0.86), v3(x * 0.24, -1.0, 0.20).normalize(), v3(1.0, 0.0, 0.0), len, (0.050, 0.080), 4, white.tint(0.96), 0.5);
    }
    b.stud(&under, h + v3(0.0, 0.052, 0.4), |m| {
        m.with(white);
        for x in [-1.0f32, 1.0] {
            m.tube(&[v3(x * 0.006, 0.0, 0.018), v3(x * 0.046, 0.026, 0.026), v3(x * 0.092, 0.018, 0.018), v3(x * 0.070, -0.018, 0.018), v3(x * 0.006, -0.004, 0.018)], &[0.0100, 0.0220, 0.0260, 0.0210, 0.0100], 8, 0.32, Vec3::Z, true);
        }
        m.at(v3(0.0, 0.0, 0.022), Quat::IDENTITY);
        m.blob(1, |d| d * v3(0.018, 0.020, 0.013));
        m.pop();
    });
    // A cloth over the left shoulder. It is not for drying dishes.
    let mut m = Builder::new();
    let a = b.j(ARM[L]);
    let way = [v3(0.040, -0.130, -0.150), v3(0.044, -0.020, -0.138), v3(0.042, 0.062, -0.070), v3(0.040, 0.082, 0.004), v3(0.040, 0.058, 0.082), v3(0.044, -0.030, 0.142), v3(0.048, -0.120, 0.150)];
    for (off, mat, side) in [(0.0f32, cloth(0xf6f1e6), 1.0f32), (-0.006, cloth(0xd8d2c4), -1.0)] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=24).map(|i| { let p = a + curve(&way, i as f32 / 24.0) * k.sqrt(); let o = (p - a - v3(0.040, -0.06, 0.0)).normalize(); (0..=6).map(|j| p + Vec3::X * (j as f32 / 6.0 - 0.5) * 0.105 + o * (0.012 + off + 0.0035 * (j as f32 * 2.1).sin())).collect() }).collect();
        let mid = a + v3(0.04, -0.06, 0.0);
        grid(&mut m, &net, &|p| (p - mid) * side);
    }
    m.with(cloth(0xc8402e));
    for i in 0..8 {
        let t = (i as f32 + 0.5) / 8.0;
        let p = a + curve(&way, t) * k.sqrt();
        let o = (p - a - v3(0.040, -0.06, 0.0)).normalize();
        m.tube(&[p - Vec3::X * 0.052 + o * 0.0145, p + o * 0.0145, p + Vec3::X * 0.052 + o * 0.0145], &[0.0062; 3], 5, 0.35, o, true);
    }
    b.attach(CLAV[L], m);
    // ---- The ring. Bed four is still out.
    let from = h + v3(0.205, 0.020, -0.120);
    let mid = from - Vec3::Y * 0.060;
    let mut t = Builder::new();
    t.with(leather(0x5a3a26));
    t.cube(from - Vec3::Y * 0.006, v3(0.0075, 0.026, 0.0150), 0.002);
    t.with(iron);
    let big: Vec<Vec3> = (0..=26).map(|i| { let a = i as f32 / 26.0 * TAU; mid + v3(0.010 + a.sin() * 0.012, a.cos() * 0.042, a.sin() * 0.042) }).collect();
    t.tube(&big, &[0.0042; 27], 7, 1.0, Vec3::X, false);
    swinging(&mut b, t, HIPS, from, from - Vec3::Y * 0.12, 0.45, 0.85);
    for (i, no) in ["1", "2", "8", "9", "10", "11", "12", "14"].into_iter().enumerate() {
        let q = lerp(-1.25, 1.25, i as f32 / 7.0);
        let at = mid + v3(0.012 + q.sin() * 0.012, -q.cos() * 0.042, q.sin() * 0.042);
        let mut t = Builder::new();
        t.at(at, Quat::from_rotation_y(PI * 0.5 + q * 0.5) * Quat::from_rotation_z(q * 0.16));
        key(&mut t, no, iron, cloth([0xd9b070, 0xc8954c][i % 2]));
        t.pop();
        swinging(&mut b, t, HIPS, at, at - Vec3::Y * 0.08, 0.65, 0.7);
    }
    b.boots(0.010, 0.24, leather(0x5a3a30), sole(), None);
    b
}
