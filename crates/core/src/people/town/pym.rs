//! Corporal Pym counts things. The helmet was his predecessor's, who counted them, too, and had a bigger
//! head.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::*;
use crate::rig::{bone::*, *};
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// A steel counter with four windows, a lever for the thumb and a ring for the finger. Up is +Y, and one
/// reads it from +Z.
fn counter(m: &mut Builder) {
    let chrome = steel(0xc9cfdb, 0.18);
    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    m.with(chrome);
    m.lathe(&[(0.0, -0.0120), (0.0225, -0.0120), (0.0255, -0.0080), (0.0255, 0.0080), (0.0225, 0.0120), (0.0, 0.0120)], 24, true);
    m.pop();
    m.with(Mat::hex(0x14161c, layer::NONE, 0.3));
    m.cube(v3(0.0, 0.0020, 0.0122), v3(0.0185, 0.0064, 0.0008), 0.0);
    m.with(Mat::glow(0xf4f0e2, 0.7));
    for (i, d) in ["4", "1", "0", "8"].into_iter().enumerate() {
        m.at(v3(-0.0132 + 0.0088 * i as f32, 0.0020, 0.0132), Quat::IDENTITY);
        m.tubes(d, 0.0086, false, 0.00055, true);
        m.pop();
    }
    m.with(chrome);
    m.cylinder(v3(0.0, 0.0240, 0.0), v3(0.0, 0.0330, 0.0), 0.0050, 0.0050, 10, true);
    m.cube(v3(0.0, 0.0345, 0.0), v3(0.0105, 0.0026, 0.0060), 0.001);
    m.cylinder(v3(0.0250, 0.0020, 0.0), v3(0.0320, 0.0020, 0.0), 0.0052, 0.0052, 10, true);
    let ring_: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; v3(a.sin() * 0.0125, -0.0370 + a.cos() * 0.0125, 0.0) }).collect();
    m.tube(&ring_, &[0.0022; 15], 6, 1.0, Vec3::Z, false);
}

pub(crate) fn pym() -> Body {
    let mut b = Body::new(Build { leg: 1.06, torso: 0.91, arm: 1.00, shoulders: 0.76, hips: 0.84, head: 1.28, low: 0.008, bulk: 0.72, scale: 0.93 });
    b.coarse *= 1.18;
    let (watch, cream, sand) = (cloth(0x3f7078), cloth(0xefe4c8), cloth(0xb8a27a));
    let (brass, plate, edge) = (steel(0xd9a441, 0.28), steel(0x9aa4b4, 0.32), steel(0xc6cddb, 0.26));
    let coat = top(&b, &Top { g: 0.022, female: 0.0, sleeve: 0.94, cuff: 0.012, bare: false });
    let pants = legs(&b, 0.012);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    for f in [&coat, &pants] {
        b.occlude(f);
    }
    let fair = 0xf4ccac;
    let looks = Face {
        iris: [0x3a5a78, 0x9ccbe8], line: 0x7a4a24, skin: fair, lips: 0xd08a78, jaw: 0.94, chin: 0.90, nose: 0.84, tip: -48.5, grace: 0.22, eye: [35.5, -14.0, 21.0, 15.0], tilt: -0.04, soft: 0.58, pupil: 0.98, lash: 0.30, flick: 0.10,
        brow: [22.0, 17.0, 3.2, -0.16, 0.14], mouth: [-67.0, 11.5, -0.04, 0.05], blush: 0.45, ..Face::default()
    };
    b.face(&looks);
    let hair = Hair { root: 0xa8642c, tip: 0xeab068, full: 0.0, body: 5.0, ..Hair::default() };
    let mut locks = pointed(tufts(back(9, [94.0, 266.0], 4.0, -70.0, 86.0, 14.0, 5.0), 2, 14.0));
    locks.extend(pointed(both(&[lock([62.0, 14.0], [74.0, -46.0, 30.0], 9.0, 5.0).split(2, 8.0), lock([76.0, 10.0], [80.0, -30.0, 10.0], 10.0, 5.0)])));
    locks.extend(pointed(swept(&[[-52.0, -8.0, 10.0], [-34.0, 2.0, 11.0], [-14.0, -8.0, 11.0], [6.0, 3.0, 10.0], [24.0, -6.0, 11.0], [44.0, 1.0, 10.0]], 0.0, 4.0, 0.80, 0.10)));
    b.hair(&hair, &locks);
    // ---- Freckles; and the nose, with which he follows the lines.
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    let mut spot = |x: f32, y: f32, r: f32, col: u32| {
        let net: Vec<Vec<Vec3>> = (0..=2).map(|j| (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; let k = r * j as f32 / 2.0 * (1.0 + if r > 0.004 { 0.20 * (a * 3.0 + 1.0).sin() } else { 0.0 }); let (p, nn) = skin_at(&looks, x + a.cos() * k, y + a.sin() * k); c + (p + nn * 0.0007) * hs }).collect()).collect();
        m.with(skin(col));
        grid(&mut m, &net, &|_| Vec3::NEG_Z);
    };
    for (x, y) in [(-0.050f32, -0.040f32), (-0.041, -0.045), (-0.031, -0.041), (0.031, -0.042), (0.041, -0.046), (0.051, -0.040), (-0.044, -0.036), (0.045, -0.035)] {
        spot(x, y, 0.0014, 0xcf8d5e);
    }
    spot(0.0030, -0.0425, 0.0068, 0x2c3a5c);
    spot(-0.0300, -0.0600, 0.0044, 0x3c4a6c);
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);
    // ---- The helmet. It turns a moment after he does, and there is a towel in it.
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_z(0.075) * Quat::from_rotation_x(-0.10), c + v3(-0.004, 0.026, 0.010) * hs));
    m.push(Mat4::from_scale(v3(1.0, 1.0, 1.08)));
    m.with(plate);
    m.spun(&[(0.176, -0.026), (0.164, -0.006), (0.140, 0.012), (0.1290, 0.026), (0.1275, 0.056), (0.1205, 0.094), (0.0990, 0.128), (0.0620, 0.150), (0.0240, 0.158), (0.0, 0.159)], 44);
    m.with(plate.tint(0.36));
    m.lathe(&rounded(&[(0.0, 0.140), (0.080, 0.124), (0.112, 0.086), (0.121, 0.040), (0.124, 0.022), (0.160, -0.010), (0.176, -0.028)], 16), 40, false);
    m.with(edge);
    m.tube(&(0..=44).map(|i| { let a = i as f32 / 44.0 * TAU; v3(a.sin() * 0.176, -0.026, a.cos() * 0.176) }).collect::<Vec<_>>(), &[0.0048; 45], 6, 1.0, Vec3::Y, false);
    m.with(brass);
    m.lathe(&[(0.1310, 0.020), (0.1325, 0.026), (0.1310, 0.042)], 44, true);
    // His number, and a dent from the day he got it.
    for i in 0..12 {
        let a = (i as f32 + 0.5) / 12.0 * TAU;
        m.at(v3(a.sin() * 0.1318, 0.032, a.cos() * 0.1318), Quat::from_rotation_y(a) * Quat::from_rotation_x(PI * 0.5));
        m.lathe(&[(0.0, 0.0030), (0.0038, 0.0020), (0.0050, 0.0)], 8, false);
        m.pop();
    }
    m.pop();
    m.with(brass);
    m.at(v3(0.0, 0.084, -0.1340), Quat::from_rotation_y(PI) * Quat::from_rotation_x(0.20));
    m.cube(Vec3::ZERO, v3(0.0250, 0.0290, 0.0030), 0.003);
    m.with(cloth(0x2a2430));
    m.at(v3(0.0, 0.0, 0.0034), Quat::IDENTITY);
    m.tubes("4", 0.0360, false, 0.0034, true);
    m.pop();
    m.pop();
    // The towel shows behind the ear.
    m.with(cloth(0xf0e6d8));
    m.tube(&(0..=14).map(|i| { let a = lerp(1.0, 5.3, i as f32 / 14.0); v3(a.sin() * 0.1120, 0.010 + 0.004 * (a * 5.0).sin(), -a.cos() * 0.1200) }).collect::<Vec<_>>(), &[0.0135; 15], 7, 1.0, Vec3::Y, true);
    // A brush of red horsehair on top, for visibility.
    for i in 0..9 {
        let t = i as f32 / 8.0;
        for z in [-1.0f32, 1.0] {
            m.with(cloth([0xc8402e, 0xa8322a][i % 2]));
            m.tuft(v3(z * 0.004, 0.148 - 0.050 * (t - 0.42).powi(2), lerp(-0.050, 0.070, t)), v3(z * 0.16, 1.0, 0.20 + 0.5 * t), v3(z, 0.0, 0.0), 0.062 * (1.0 - 0.45 * (t - 0.45).abs()), 0.0150, 0.0);
        }
    }
    m.pop();
    // The strap hangs loose under the chin: at its shortest it is still too long.
    m.with(leather(0x5a3a26));
    m.tube(&(0..=24).map(|i| { let a = lerp(-1.0, 1.0, i as f32 / 24.0); let down = 1.0 - a.abs().powf(2.4); c + v3((a * PI * 0.5).sin() * lerp(0.0830, 0.074, down), lerp(0.010, -0.156, down), lerp(-0.004, -0.040, down)) * hs }).collect::<Vec<_>>(), &[0.0062 * hs; 25], 7, 0.35, Vec3::Z, false);
    b.attach(HEAD, m);
    // A pen behind the ear, which is why there is ink on the ear as well.
    let mut m = Builder::new();
    m.with(cloth(0xf6f2e6));
    let q = c + v3(0.0860, -0.012, 0.004) * hs;
    m.tuft(q + v3(0.004, 0.0, -0.030), v3(0.10, 0.22, 1.0), v3(1.0, 0.1, 0.0), 0.135, 0.0140, 0.10);
    m.with(cloth(0x2c3a5c));
    m.cylinder(q + v3(0.004, 0.0, -0.030), q + v3(-0.002, -0.014, -0.066), 0.0022, 0.0006, 5, true);
    b.attach(HEAD, m);

    // ---- The coat of the watch, pressed by himself
    let folds = b.creases(0.0058);
    b.wear_folded(&pants, 0.0140, 0.04, Some(&folds), &|_, _| sand);
    b.trousers(&pants, sand);
    b.wear_folded(&coat, 0.0122, 0.045, Some(&folds), &|_, _| watch);
    b.seams(&coat, watch, true, &[]);
    b.elbows(&coat, watch);
    for x in [-1.0f32, 1.0] {
        let edge_: Vec<Vec3> = [v3(x * 0.104, n.y - 0.060, -0.3), v3(x * 0.090, n.y - 0.160, -0.3), v3(x * 0.052, h.y + 0.090, -0.3), v3(x * 0.050, h.y + 0.010, -0.3)].to_vec();
        b.band(&coat, &(0..=16).map(|i| curve(&edge_, i as f32 / 16.0)).collect::<Vec<_>>(), 0.0072, 0.0026, 0.0005, cream);
        buttons(&mut b, &coat, v3(x * 0.088, n.y - 0.085, -0.3), v3(x * 0.044, h.y + 0.070, -0.3), 5, 0.0098, brass);
    }
    b.cuffs(&coat, &[(0.76, 0.0180), (0.86, 0.0060)], cream);
    b.collar(0.070, Vec2::new(0.072, 0.074), 0.08, 0.060, cream, watch, Some((brass, 0.0024)));
    skirt_with(&mut b, 0.530, 1.470, 0.700, 0.020, 0.004, watch, Some((cream, 0.0040)), Cord::folds(watch.tint(0.42), 0.0026, 7));
    belt(&mut b, &coat, 0.040, 0.044, leather(0x5a3a26), Some(brass));
    // A sash with four medals on it: for four years of counting.
    let way = [v3(0.130, h.y + 0.050, -0.130), v3(0.010, lerp(h.y, n.y, 0.56), -0.180), v3(-0.098, n.y - 0.052, -0.140), v3(-0.120, n.y - 0.004, -0.050), v3(-0.120, n.y + 0.004, 0.020), v3(-0.100, n.y - 0.060, 0.140), v3(0.010, lerp(h.y, n.y, 0.52), 0.180), v3(0.130, h.y + 0.050, 0.120)];
    let sash: Vec<Vec3> = (0..=48).map(|i| curve(&way, i as f32 / 48.0)).collect();
    b.band(&coat, &sash, 0.044, 0.0048, 0.0030, cream);
    for i in 0..4 {
        b.stud(&coat, curve(&way, 0.200 + 0.052 * i as f32) + v3(0.0, 0.0, -0.05), |m| {
            m.at(Vec3::Z * 0.0085, Quat::IDENTITY);
            m.with(cloth([0xc8402e, 0x3f7078][i % 2]));
            m.cube(v3(0.0, 0.0090, 0.0), v3(0.0052, 0.0080, 0.0010), 0.0);
            m.pop();
            m.at(v3(0.0, -0.0050, 0.0085), Quat::IDENTITY);
            button(m, 0.0078, brass);
            m.pop();
        });
    }
    hands_from(&mut b, fair, 0.62, 0.90);
    // ---- The counter lives in his left hand. It clicks in his sleep.
    let g = grip(&b.rig, L);
    let mut m = Builder::new();
    m.push(g * Mat4::from_rotation_translation(Quat::from_rotation_y(PI * 0.5), v3(0.006, 0.026, 0.004)));
    counter(&mut m);
    m.pop();
    b.attach(HAND[L], m);
    // Notices, rolled and flat, and the nails for them.
    let hide = leather(0x7d4d2c);
    let mut m = Builder::new();
    m.at(h + v3(0.186, -0.075, 0.020), Quat::from_rotation_z(0.08));
    m.with(hide);
    m.cube(Vec3::ZERO, v3(0.030, 0.090, 0.105), 0.010);
    m.with(hide.tint(0.80));
    m.cube(v3(0.0060, 0.036, 0.0), v3(0.0300, 0.056, 0.108), 0.010);
    m.with(brass);
    m.cube(v3(0.0370, -0.012, 0.0), v3(0.0030, 0.0110, 0.0090), 0.002);
    for (i, (z, up, lean)) in [(-0.060f32, 0.100f32, -0.10f32), (-0.020, 0.140, 0.04), (0.026, 0.085, 0.12), (0.066, 0.120, 0.22)].into_iter().enumerate() {
        m.with(cloth([0xf4ead0, 0xe8dcb8][i % 2]));
        m.cylinder(v3(-0.004, 0.040, z), v3(-0.004 + 0.02 * lean, 0.090 + up, z + lean * 0.12), 0.0165, 0.0165, 11, true);
        m.with(cloth(0xc8402e));
        let (p, q) = (v3(-0.004, 0.040, z), v3(-0.004 + 0.02 * lean, 0.090 + up, z + lean * 0.12));
        m.cylinder(p.lerp(q, 0.70), p.lerp(q, 0.76), 0.0180, 0.0180, 11, true);
    }
    m.pop();
    b.attach(HIPS, m);
    b.boots(0.013, 0.66, leather(0x4a3a30), sole(), Some(leather(0x6a5040)));
    b
}
