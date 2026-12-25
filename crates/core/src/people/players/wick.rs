//! wickwatcher, all in small letters. Keeps the only wiki on the Lamplighter, carries most of it, and has
//! come out with a candle on their hat, because one of the theories says that it helps.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

const INK: u32 = 0x2b3670;
const CANDLE: u32 = 0xf2be48;
const PAGE: u32 = 0xf3ead0;

fn wax() -> Mat {
    Mat::hex(0xf7ecd2, layer::NONE, 0.42)
}
fn brass() -> Mat {
    steel(0xd9a441, 0.30)
}

/// Out from under the hat in every direction, dyed the same colour as by day and with more courage.
fn hair() -> Vec<Lock> {
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32, flip: f32| lock(root, tip, w, puff).bend(bend).split(2, w * 1.3).flip(flip).fine();
    let mut all = both(&[
        l([60.0, 24.0], [78.0, -66.0, 34.0], 11.0, 11.0, -4.0, 6.0),
        l([74.0, 22.0], [94.0, -78.0, 12.0], 14.0, 14.0, 5.0, 13.0),
        l([88.0, 24.0], [106.0, -52.0, -8.0], 16.0, 16.0, 6.0, 17.0),
        l([100.0, 14.0], [94.0, -92.0, -30.0], 14.0, 11.0, 5.0, 12.0),
    ]);
    all.extend(tufts(wild(8, [104.0, 256.0], 24.0, -66.0, 112.0, 17.0, 13.0), 2, 24.0).into_iter().map(|k| k.flip(16.0).fine()));
    all.extend(tufts(wild(6, [110.0, 250.0], 6.0, -96.0, 96.0, 15.0, 8.0), 2, 20.0).into_iter().map(|k| k.flip(10.0).fine()));
    all.extend(pointed(swept(&[[-66.0, -28.0, 10.0], [-54.0, -4.0, 11.5], [-41.0, 6.0, 12.0], [-27.0, -6.0, 12.0], [-12.0, 10.0, 11.0], [2.0, -10.0, 11.0], [16.0, 8.0, 11.0], [30.0, -4.0, 12.0], [44.0, 8.0, 12.0], [57.0, -8.0, 11.0], [68.0, -32.0, 10.0]], 6.0, 8.0, 0.60, 0.16)));
    all
}

/// The hat is a chamberstick: a saucer with a loop for a finger, a tall crooked cone, and at the tip of it a
/// candle that has been burning for a while.
fn hat(b: &mut Body) {
    let (c, hs) = (b.head(), b.build.head);
    let (felt, gold) = (cloth(INK), cloth(CANDLE));
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_z(0.07) * Quat::from_rotation_x(0.13), c + v3(0.0, 0.056, 0.010) * hs));
    // The brim turns up all round, like the edge of a saucer.
    let brim = |u: f32, v: f32| {
        let a = u * TAU;
        let r = lerp(0.104, 0.196 + 0.005 * (a * 3.0 + 0.6).sin(), v);
        v3(a.sin() * r * 0.98, 0.002 - 0.013 * (v * PI).sin() + 0.036 * smoothstep(0.62, 1.0, v) + 0.005 * v * (a * 2.0 + 0.8).sin(), a.cos() * r * 1.02)
    };
    for (lift, mat, up) in [(0.0020f32, felt, 1.0f32), (-0.0020, felt.tint(0.46), -1.0)] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=9).map(|j| (0..=56).map(|i| brim(i as f32 / 56.0, j as f32 / 9.0) + Vec3::Y * lift).collect()).collect();
        grid(&mut m, &net, &|_| Vec3::Y * up);
    }
    m.with(felt.tint(0.30));
    m.disc(0.0, 0.106, 36, false);
    m.with(gold);
    let edge: Vec<Vec3> = (0..=56).map(|i| brim(i as f32 / 56.0, 1.0)).collect();
    m.tube(&edge, &[0.0044; 57], 7, 1.0, Vec3::Y, false);
    // The loop.
    let ring: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; v3(0.222 + 0.030 * a.cos(), 0.022 + 0.030 * a.sin(), 0.020) }).collect();
    m.tube(&ring, &[0.0068; 19], 8, 1.0, Vec3::Z, false);
    // The cone, with a bend where somebody once opened a door.
    let way = [v3(0.0, 0.004, 0.0), v3(0.002, 0.064, 0.002), v3(0.010, 0.124, 0.010), v3(0.026, 0.176, 0.030), v3(0.034, 0.228, 0.050), v3(0.026, 0.284, 0.058)];
    let wide = [0.1070f32, 0.0930, 0.0720, 0.0520, 0.0350, 0.0235];
    let at = |t: f32| { let f = t * 5.0; let i = (f as usize).min(4); (curve(&way, t), lerp(wide[i], wide[i + 1], f - i as f32)) };
    m.with(felt);
    let line: Vec<Vec3> = (0..=38).map(|i| at(i as f32 / 38.0).0).collect();
    let thick: Vec<f32> = (0..=38).map(|i| { let t = i as f32 / 38.0; at(t).1 * (1.0 + 0.050 * (t * 40.0).sin() * smoothstep(0.20, 0.50, t) * smoothstep(1.0, 0.80, t)) }).collect();
    m.tube(&line, &thick, 24, 1.0, Vec3::Z, true);
    m.with(gold);
    m.lathe(&[(0.1085, 0.004), (0.1100, 0.010), (0.1030, 0.036), (0.0995, 0.040)], 34, false);
    // A note is stuck in the band. It says something about rain.
    m.at(v3(-0.066, 0.044, -0.086), Quat::from_rotation_y(0.64) * Quat::from_rotation_z(0.18) * Quat::from_rotation_x(-0.10));
    m.with(cloth(PAGE));
    m.cube(Vec3::ZERO, v3(0.021, 0.028, 0.0011), 0.0);
    m.with(cloth(0x5a4a42));
    for (y, w) in [(0.017f32, 0.014f32), (0.009, 0.011), (0.001, 0.014)] {
        m.cube(v3(0.0, y, -0.0014), v3(w, 0.0013, 0.0004), 0.0);
    }
    m.pop();
    // The candle, in a brass cup.
    let (tip, r) = at(1.0);
    let up = (at(1.0).0 - at(0.94).0).normalize();
    m.at(tip, Quat::from_rotation_arc(Vec3::Y, (up + Vec3::Y * 1.2).normalize()));
    m.with(brass());
    m.lathe(&[(r * 0.8, -0.016), (r * 1.22, -0.008), (r * 1.70, 0.004), (r * 1.70, 0.009), (r * 0.9, 0.006)], 18, true);
    m.with(wax());
    m.lathe(&rounded(&[(0.0205, 0.004), (0.0212, 0.040), (0.0204, 0.072), (0.0214, 0.084), (0.0178, 0.089), (0.0110, 0.082), (0.0, 0.080)], 14), 16, false);
    // It runs down over the cup and the cone, longest where the bend is.
    for (a, len, w) in [(0.2f32, 0.120f32, 0.0070f32), (1.3, 0.168, 0.0082), (2.3, 0.098, 0.0062), (3.2, 0.142, 0.0076), (4.3, 0.108, 0.0068), (5.3, 0.156, 0.0080)] {
        let o = v3(a.sin(), 0.0, a.cos());
        let pts = [o * 0.0190 + Vec3::Y * 0.085, o * 0.0215 + Vec3::Y * 0.040, o * 0.0400 + Vec3::Y * 0.009, o * 0.0365 - Vec3::Y * 0.010, o * lerp(0.0270, 0.0370, (len - 0.09) / 0.08) - Vec3::Y * (len - 0.085)];
        m.tube(&pts, &[w * 0.55, w * 0.80, w * 1.05, w * 0.85, w * 1.10], 7, 0.8, o, true);
    }
    m.with(Mat::hex(0x2c2018, layer::NONE, 0.9));
    m.cylinder(v3(0.0, 0.078, 0.0), v3(0.003, 0.102, 0.0), 0.0022, 0.0018, 5, true);
    m.with(Mat::glow(0xff9a2e, 3.0));
    m.lathe(&rounded(&[(0.0, 0.092), (0.0125, 0.103), (0.0175, 0.121), (0.0128, 0.144), (0.0058, 0.166), (0.0, 0.184)], 14), 12, false);
    m.with(Mat::glow(0xffe7a6, 5.0));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        m.tuft(o * 0.0122 + Vec3::Y * 0.101, Vec3::Y, o, 0.052, 0.0088, -0.04);
    }
    m.pop();
    m.pop();
    b.attach(HEAD, m);
}

/// Round rims, brass, with the strap under the hat. The glass is clean, which cannot be said of the hands.
fn goggles(b: &mut Body, looks: &Face) {
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    let (ex, ey) = (looks.eye[0] * 0.001, looks.eye[1] * 0.001);
    let ahead = skin_at(looks, 0.022, ey).0.z - 0.0125;
    let turn = |s: f32| Quat::from_rotation_y(-s * 0.26);
    let on = |s: f32, a: f32, r: f32, z: f32| c + (v3(s * (ex + 0.0010), ey + 0.0015, ahead + 0.0035) + turn(s) * v3(a.sin() * r, a.cos() * r, z)) * hs;
    for s in [-1.0f32, 1.0] {
        // From the rim back to the face.
        m.with(leather(0x5a3a26));
        let net: Vec<Vec<Vec3>> = [(0.0315f32, 0.0010f32), (0.0325, 0.0100), (0.0345, 0.0215)].iter().map(|&(r, z)| (0..=30).map(|i| on(s, i as f32 / 30.0 * TAU, r, z)).collect()).collect();
        let mid = on(s, 0.0, 0.0, 0.010);
        grid(&mut m, &net, &|p| p - mid);
        m.with(brass());
        for (r, z, w) in [(0.0315f32, 0.0f32, 0.0036f32), (0.0328, 0.0090, 0.0020)] {
            let rim: Vec<Vec3> = (0..=34).map(|i| on(s, i as f32 / 34.0 * TAU, r, z)).collect();
            m.tube(&rim, &[w * hs; 35], 7, 1.0, Vec3::Z, false);
        }
        // Two strokes of light on the glass.
        m.with(Mat::glow(0xf4fbff, 1.1));
        for (a0, a1, r, w) in [(-1.15f32, -0.45f32, 0.0240f32, 0.0013f32), (-1.02, -0.72, 0.0195, 0.0009)] {
            let arc: Vec<Vec3> = (0..=8).map(|i| on(s, lerp(a0, a1, i as f32 / 8.0), r, -0.0004)).collect();
            m.tube(&arc, &[0.0002 * hs, w * 0.7 * hs, w * hs, w * hs, w * hs, w * hs, w * hs, w * 0.7 * hs, 0.0002 * hs], 5, 0.4, Vec3::Z, true);
        }
        m.with(leather(0x5a3a26));
        let strap: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; let az = lerp(48.0, 128.0, t); c + over(s * az, lerp(-14.0, 6.0, t), lerp(9.0, 13.0, t)) * hs }).collect();
        m.tube(&strap, &[0.0088 * hs; 13], 7, 0.40, Vec3::Y, true);
    }
    m.with(brass());
    m.tube(&[on(-1.0, PI * 0.5, 0.0315, 0.0), c + v3(0.0, ey + 0.006, ahead - 0.004) * hs, on(1.0, -PI * 0.5, 0.0315, 0.0)], &[0.0030 * hs; 3], 7, 1.0, Vec3::Y, true);
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.8);
}

/// A lamp the size of a jam jar, that hangs by its ring at the origin.
fn jar(m: &mut Builder, glass: u32, k: f32) {
    m.push(Mat4::from_scale(Vec3::splat(k)));
    m.with(brass());
    let ring: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; v3(a.sin() * 0.0120, -0.012 + a.cos() * 0.0120, 0.0) }).collect();
    m.tube(&ring, &[0.0026; 11], 5, 1.0, Vec3::Z, false);
    m.lathe(&[(0.0, -0.022), (0.0100, -0.026), (0.0400, -0.052), (0.0430, -0.060), (0.0, -0.060)], 8, true);
    m.lathe(&[(0.0, -0.166), (0.0400, -0.166), (0.0430, -0.160), (0.0380, -0.152), (0.0, -0.152)], 8, true);
    m.with(Mat::glow(glass, 2.0));
    m.lathe(&[(0.0300, -0.154), (0.0360, -0.120), (0.0360, -0.090), (0.0300, -0.058)], 8, true);
    m.with(brass());
    for i in 0..4 {
        let a = (i as f32 + 0.5) / 4.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        m.tube(&[o * 0.0385 - Vec3::Y * 0.156, o * 0.0400 - Vec3::Y * 0.106, o * 0.0385 - Vec3::Y * 0.056], &[0.0032; 3], 5, 1.0, o, false);
    }
    m.pop();
}

/// The rucksack: taller than its owner is broad, twice over. Rolled notes look out of it, a folding stool
/// is strapped to its side, and three lamps hang from the frame. Its back is the wiki.
fn rucksack(b: &mut Body, on: &Field) {
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let (canvas, hide, wood) = (cloth(0xb48a58), leather(0x6d4528), cloth(0x8a6238));
    let red = cloth(0xd8402c);
    let (y0, y1) = (h.y + 0.020, n.y + 0.225);
    let (cy, hy) = ((y0 + y1) * 0.5, (y1 - y0) * 0.5);
    let c = v3(0.0, cy, 0.300);
    let mut m = Builder::new();
    let e = |x: f32, p: f32| x.abs().powf(p) * x.signum();
    m.at(c, Quat::from_rotation_x(0.05));
    m.with(canvas);
    m.blob(4, |d| { let l = 1.0 - 0.10 * d.y + 0.020 * (d.y * 9.0 + d.x * 4.0).sin(); v3(e(d.x, 0.45) * 0.205 * l, e(d.y, 0.50) * hy, e(d.z, 0.42) * 0.135 * l) });
    // The lid, and two straps over it.
    m.with(canvas.tint(0.80));
    m.at(v3(0.0, hy * 0.72, 0.006), Quat::IDENTITY);
    m.blob(4, |d| v3(e(d.x, 0.45) * 0.214, e(d.y, 0.55) * hy * 0.35, e(d.z, 0.42) * 0.146));
    m.pop();
    for x in [-0.118f32, 0.118] {
        m.with(hide);
        m.cube(v3(x, hy * 0.26, 0.143), v3(0.0135, hy * 0.46, 0.0050), 0.002);
        m.with(brass());
        m.cube(v3(x, -hy * 0.10, 0.149), v3(0.0195, 0.0165, 0.0038), 0.002);
        m.with(hide.tint(0.6));
        m.cube(v3(x, -hy * 0.10, 0.153), v3(0.0110, 0.0090, 0.0022), 0.001);
    }
    // Ten rolls of paper. The tallest is the map with nine thousand footprints on it.
    for (i, (x, z, up, lean, r)) in [(-0.150f32, 0.020f32, 0.150f32, -0.30f32, 0.0190f32), (-0.108, -0.050, 0.250, -0.16, 0.0230), (-0.066, 0.045, 0.190, -0.10, 0.0180), (-0.026, -0.030, 0.310, -0.03, 0.0250), (0.020, 0.050, 0.215, 0.05, 0.0200), (0.062, -0.045, 0.275, 0.10, 0.0220), (0.104, 0.030, 0.175, 0.20, 0.0195), (0.146, -0.030, 0.225, 0.32, 0.0210), (-0.040, 0.090, 0.110, -0.08, 0.0160), (0.082, 0.088, 0.125, 0.12, 0.0165)].into_iter().enumerate() {
        let from = v3(x * 0.8, hy * 0.60, z);
        let to = v3(x + lean * 0.10, hy + up, z * 1.2);
        m.with(cloth([PAGE, 0xe6d8b0, 0xfaf4e2][i % 3]));
        m.cylinder(from, to, r, r, 12, true);
        let d = (to - from).normalize();
        // One sees that they are rolled, and what holds them.
        m.with(cloth(0x9a865e));
        m.cylinder(to - d * 0.001, to + d * 0.0012, r * 0.55, r * 0.55, 10, true);
        m.with(if i % 3 == 0 { red } else { cloth(INK) });
        let q = from.lerp(to, 0.72);
        m.cylinder(q - d * 0.0060, q + d * 0.0060, r + 0.0018, r + 0.0018, 12, true);
    }
    // Bedding below.
    m.with(cloth(0x5a3f7a));
    m.cylinder(v3(-0.190, -hy - 0.028, 0.030), v3(0.190, -hy - 0.028, 0.030), 0.058, 0.058, 16, true);
    m.with(cloth(CANDLE));
    m.cylinder(v3(-0.196, -hy - 0.028, 0.030), v3(0.196, -hy - 0.028, 0.030), 0.032, 0.032, 14, true);
    m.with(hide);
    for x in [-0.110f32, 0.110] {
        m.cylinder(v3(x - 0.011, -hy - 0.028, 0.030), v3(x + 0.011, -hy - 0.028, 0.030), 0.0615, 0.0615, 16, true);
    }
    // ---- The wiki: slips of paper, each with a pin in it, and a red thread that joins what belongs together.
    let back = |x: f32, y: f32| v3(x, y, 0.1370 + 0.006 * (1.0 - (x / 0.2).powi(2)));
    let slips: [(f32, f32, f32, f32, f32); 9] = [(-0.118, 0.100, 0.034, 0.030, 0.16), (-0.030, 0.128, 0.030, 0.036, -0.08), (0.062, 0.100, 0.036, 0.028, 0.10), (0.140, 0.040, 0.026, 0.032, -0.20), (-0.146, -0.010, 0.026, 0.034, -0.10), (0.000, 0.006, 0.044, 0.052, 0.03), (0.098, -0.072, 0.034, 0.030, 0.18), (-0.092, -0.104, 0.036, 0.030, 0.12), (0.012, -0.130, 0.032, 0.026, -0.14)];
    for (i, &(x, y, w, hh, a)) in slips.iter().enumerate() {
        let y = y - 0.075;
        m.at(back(x, y) + Vec3::Z * 0.0040 * (1 + i % 2) as f32, Quat::from_rotation_z(a) * Quat::from_rotation_x(-0.05));
        m.with(cloth([PAGE, 0xffe39a, 0xdfeaf0, 0xf6d7c8][[0, 1, 0, 2, 1, 0, 3, 0, 2][i]]));
        m.cube(Vec3::ZERO, v3(w, hh, 0.0012), 0.0);
        m.with(cloth(0x4a3c38));
        if i == 5 {
            // The middle one is a drawing: a lamp on a post, and an arrow with a question mark.
            for (p, q) in [(v3(-0.012, -0.040, 0.0), v3(-0.012, 0.012, 0.0)), (v3(-0.012, 0.012, 0.0), v3(0.004, 0.022, 0.0)), (v3(0.004, 0.022, 0.0), v3(0.010, 0.010, 0.0)), (v3(-0.022, -0.040, 0.0), v3(-0.002, -0.040, 0.0))] {
                m.beam(p + Vec3::Z * 0.0016, q + Vec3::Z * 0.0016, 0.0026, 0.0008, Vec3::Z, 0.0);
            }
            m.with(cloth(0xe89a20));
            m.cube(v3(0.010, 0.000, 0.0016), v3(0.0062, 0.0085, 0.0005), 0.0);
            m.with(red);
            m.beam(v3(0.034, -0.026, 0.0018), v3(0.019, -0.006, 0.0018), 0.0026, 0.0008, Vec3::Z, 0.0);
        } else {
            scribble(&mut m, w * 1.70, hh * 1.45, 3 + i % 2, 0.0011, 60 + i as u64, &|x, y| Some((v3(x, y - hh * 0.10, 0.0016), Vec3::Z)));
        }
        m.with(red);
        m.at(v3(0.0, hh * 0.80, 0.0030), Quat::IDENTITY);
        m.blob(1, |d| d * 0.0056);
        m.pop();
        m.pop();
    }
    m.with(red);
    let pin = |i: usize| { let (x, y, _, hh, _) = slips[i]; back(x, y - 0.075 + hh * 0.80) + Vec3::Z * 0.0130 };
    for (i, j) in [(0usize, 1usize), (1, 2), (2, 3), (1, 5), (4, 5), (5, 6), (0, 4), (7, 5), (7, 8), (3, 6)] {
        m.cylinder(pin(i), pin(j), 0.0013, 0.0013, 4, false);
    }
    // ---- A folding stool on the left, legs crossed.
    m.with(wood);
    for z in [-0.075f32, 0.075] {
        for s in [-1.0f32, 1.0] {
            m.cylinder(v3(-0.236 + 0.012 * s, -hy * 0.70, z - s * 0.062), v3(-0.236 + 0.012 * s, hy * 0.42, z + s * 0.062), 0.0095, 0.0095, 7, true);
        }
    }
    m.with(cloth(0xb8382a));
    m.cube(v3(-0.236, hy * 0.42, 0.0), v3(0.024, 0.0120, 0.150), 0.005);
    m.with(hide);
    for y in [-hy * 0.42, hy * 0.18] {
        m.cube(v3(-0.224, y, 0.0), v3(0.036, 0.0105, 0.092), 0.004);
    }
    // ---- A mug on the right, for tea that is always cold.
    m.with(cloth(0xe9e4da));
    m.at(v3(0.232, -hy * 0.30, 0.040), Quat::from_rotation_z(0.10));
    m.lathe(&[(0.0, -0.030), (0.0290, -0.030), (0.0310, 0.034), (0.0275, 0.034), (0.0250, -0.022), (0.0, -0.022)], 14, true);
    let ear: Vec<Vec3> = (0..=8).map(|i| { let a = lerp(-1.3, 1.3, i as f32 / 8.0); v3(0.029 + 0.018 * a.cos(), 0.002 + 0.020 * a.sin(), 0.0) }).collect();
    m.tube(&ear, &[0.0040; 9], 6, 1.0, Vec3::Z, true);
    m.pop();
    // ---- The frame, and the yoke across the top of it.
    m.with(wood.tint(0.86));
    for x in [-0.166f32, 0.166] {
        m.cylinder(v3(x, -hy * 0.95, -0.118), v3(x * 1.05, hy + 0.260, -0.100), 0.0120, 0.0110, 8, true);
    }
    let yoke = v3(0.0, hy + 0.236, -0.100);
    let bar: Vec<Vec3> = (0..=12).map(|i| { let u = i as f32 / 6.0 - 1.0; yoke + v3(u * 0.360, 0.030 * (1.0 - u * u) , 0.0) }).collect();
    m.tube(&bar, &[0.0130; 13], 8, 1.0, Vec3::Z, true);
    m.with(hide);
    for x in [-0.170f32, 0.170] {
        m.cylinder(yoke + v3(x - 0.012, 0.020, 0.0), yoke + v3(x + 0.012, 0.020, 0.0), 0.0195, 0.0195, 10, true);
    }
    let place = m.xf;
    m.pop();
    // Straps over the shoulders and under the arms.
    b.attach(CHEST, m);
    for x in [-1.0f32, 1.0] {
        let way = [v3(x * 0.096, n.y - 0.026, 0.110), v3(x * 0.100, n.y + 0.004, 0.030), v3(x * 0.104, n.y - 0.020, -0.050), v3(x * 0.112, n.y - 0.100, -0.120), v3(x * 0.132, n.y - 0.190, -0.090), v3(x * 0.150, n.y - 0.240, 0.0), v3(x * 0.140, n.y - 0.265, 0.090)];
        let strap: Vec<Vec3> = (0..=34).map(|i| curve(&way, i as f32 / 34.0)).collect();
        b.band(on, &strap, 0.034, 0.0070, 0.0030, hide);
        b.buckle(on, v3(x * 0.114, n.y - 0.112, -0.20), 0.0200, 0.0180, 0.0125, brass());
    }
    // Three lamps, none of them of the same light, and none of them quite still.
    for (at, down, c, k) in [(yoke + v3(-0.345, 0.002, 0.0), 0.120f32, 0xffb648u32, 1.0f32), (yoke + v3(0.345, 0.002, 0.0), 0.110, 0xffd27a, 0.90), (yoke + v3(0.262, 0.012, 0.012), 0.210, 0xff9a48, 0.78)] {
        let p = place.transform_point3(at);
        let q = p - Vec3::Y * down;
        let mut t = Builder::new();
        t.with(brass());
        t.cylinder(p, q, 0.0022, 0.0022, 5, false);
        t.at(q, Quat::IDENTITY);
        jar(&mut t, c, k);
        t.pop();
        swinging(b, t, CHEST, p, q - Vec3::Y * 0.10, 0.75, 0.85);
    }
}

pub(crate) fn wick() -> Body {
    let mut b = Body::new(Build { leg: 0.94, torso: 0.86, arm: 0.94, shoulders: 0.76, hips: 0.88, head: 1.50, low: 0.018, bulk: 0.76, scale: 0.85 });
    b.coarse *= 1.12;
    let (ink, candle, page) = (cloth(INK), cloth(CANDLE), cloth(PAGE));
    let tunic = top(&b, &Top { g: 0.013, female: 0.20, sleeve: 0.96, cuff: 0.004, bare: false });
    let mut robe = top(&b, &Top { g: 0.029, female: 0.20, sleeve: 0.78, cuff: 0.040, bare: false });
    let whole = robe.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let throat = Solid::Limb { a: v3(0.0, h.y - 0.040, -0.180), b: v3(0.0, n.y + 0.030, -0.066), ra: 0.030, rb: 0.076 };
    robe.push(throat, CHEST, 0.004, true);
    let pants = legs(&b, 0.006);
    for f in [&tunic, &pants, &robe] {
        b.occlude(f);
    }
    // Tam's eyes, Tam's freckles, and no idea that anybody might notice.
    let looks = Face {
        iris: [0x2c5220, 0xb8e064], line: 0x2a3a36, skin: 0xf5cfae, lips: 0xd08070, jaw: 0.97, chin: 0.82, nose: 0.60, tip: -44.0, grace: 0.42, eye: [36.0, -15.0, 22.5, 17.2], tilt: 0.04, soft: 0.62, pupil: 1.04, lash: 0.32, flick: 0.14,
        brow: [25.5, 16.5, 3.6, -0.04, 0.20], mouth: [-62.0, 14.0, 0.18, 0.10], blush: 0.55, ..Face::default()
    };
    b.face(&looks);
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.with(skin(0xc98a62));
    for (x, y) in [(-0.049f32, -0.0435f32), (-0.040, -0.0470), (-0.031, -0.0430), (0.030, -0.0440), (0.041, -0.0475), (0.050, -0.0430), (0.0, -0.0310), (-0.009, -0.0335)] {
        let (p, nn) = skin_at(&looks, x, y);
        m.at(c + (p + nn * 0.0004) * hs, Quat::from_rotation_arc(Vec3::Y, nn));
        m.disc(0.0004, 0.0016 * hs, 7, true);
        m.pop();
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);
    b.hair(&Hair { root: 0x147f80, tip: 0x5ce6d2, full: 4.0, body: 6.0, ..Hair::default() }, &hair());
    goggles(&mut b, &looks);
    hat(&mut b);

    // ---- Everything they own, one over the other
    let folds = b.creases(0.0064);
    b.wear_folded(&pants, 0.0145, 0.04, Some(&folds), &|_, _| cloth(0x4a4258));
    b.wear_folded(&tunic, 0.0128, 0.04, Some(&folds), &|_, _| candle);
    b.wear_folded(&robe, 0.0118, 0.045, Some(&folds), &|_, _| ink);
    b.seams(&robe, ink, true, &[]);
    b.elbows(&robe, ink);
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.030, 0.074, t) + 0.006), lerp(h.y - 0.018, n.y - 0.020, t), -0.25) }).collect();
        b.band(&robe, &edge, 0.0130, 0.0032, 0.0005, candle);
    }
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        b.band(&robe, &hoop(e, w, 0.735, 0.12, 0.0, 0.0, 26), 0.0160, 0.0036, 0.0006, candle);
        // Ink up to the wrist. It is a real one: one writes on parchment here.
        b.band(&tunic, &hoop(e, w, 0.92, 0.06, 0.0, 0.0, 18), 0.0110, 0.0028, 0.0006, candle.tint(0.72));
    }
    b.wound(0.066, 0.028, 0.012, candle.tint(1.02));
    let stain = [b.j(HAND[R]) + v3(0.06, -0.075, -0.02), b.j(HAND[L]) + v3(-0.055, -0.080, -0.01)];
    let mut f = Field::default();
    for s in 0..2 {
        b.hand(&mut f, s, 0.60, 0.0, 0);
        b.hand(&mut f, s, 0.60, 0.0, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        f.limb(FORE[s], e.lerp(w, 0.84), w, 0.028, 0.026, 0.01);
    }
    b.wear(&f, 0.0052, 0.008, &|p, _| if stain.iter().any(|q| p.distance(*q) < 0.020) { skin(0x36426e) } else { skin(0xf5cfae) });
    // Skirts of the robe: yellow to the ankle, ink over it, and a short one with flames along the hem.
    lined(&mut b, 0.0, 1.0, 0.115, 0.065, -0.004, candle, candle.tint(0.55), Some((candle.tint(0.70), 0.0034)), Cord::folds(candle.tint(0.50), 0.0028, 9));
    let slip = |u: f32, v: f32, k: f32, m: Mat| Cord { mat: m, r: 0.0190 * k, path: vec![Vec2::new(u, v), Vec2::new(u + 0.002, v + 0.030), Vec2::new(u + 0.004, v + 0.060), Vec2::new(u + 0.005, v + 0.088 * k)], taper: false };
    // Notes that did not fit into the rucksack are sewn to the hem.
    let mut trim = Cord::folds(ink.tint(0.42), 0.0030, 8);
    trim.push(Cord::level(candle, 0.0040, 0.955));
    trim.extend([(0.10f32, 0.800f32, 1.0f32), (0.235, 0.770, 0.86), (0.36, 0.815, 0.95), (0.50, 0.780, 1.0), (0.635, 0.812, 0.88), (0.77, 0.774, 1.0), (0.895, 0.806, 0.9)].map(|(u, v, k)| slip(u, v, k, page)));
    lined(&mut b, 0.545, 1.455, 0.175, 0.090, 0.014, ink, cloth(0x1b2148), Some((candle, 0.0036)), trim);
    let mut flames = Cord::folds(ink.tint(0.50), 0.0026, 6);
    flames.push(Cord::zigzag(candle, 0.0046, (0.850, 0.965), 19));
    lined(&mut b, 0.560, 1.440, 0.430, 0.072, 0.030, ink.tint(0.78), cloth(0x1b2148), Some((candle, 0.0030)), flames);
    belt(&mut b, &whole, 0.040, 0.044, leather(0x6d4528), Some(brass()));
    b.pouch(&whole, h + v3(0.150, 0.006, -0.070), v3(0.036, 0.042, 0.020), leather(0x8a5a34), brass());
    // An ink bottle and two pencils, where others have a dagger.
    b.stud(&whole, h + v3(-0.140, 0.030, -0.100), |m| {
        m.at(v3(0.0, -0.034, 0.024), Quat::IDENTITY);
        m.with(Mat::hex(0x1a2450, layer::NONE, 0.16));
        m.lathe(&[(0.0, -0.026), (0.0200, -0.024), (0.0215, 0.004), (0.0110, 0.014), (0.0110, 0.020)], 10, true);
        m.with(cloth(0xb98a5a));
        m.lathe(&[(0.0090, 0.018), (0.0100, 0.032), (0.0, 0.033)], 9, true);
        m.pop();
        for (x, c) in [(0.034f32, 0xe8a030u32), (0.046, 0xc8402e)] {
            m.with(cloth(c));
            m.cylinder(v3(x, -0.050, 0.012), v3(x + 0.004, 0.034, 0.012), 0.0042, 0.0042, 6, true);
            m.with(cloth(0xe9cfa0));
            m.cylinder(v3(x + 0.004, 0.034, 0.012), v3(x + 0.0045, 0.046, 0.012), 0.0042, 0.0006, 6, false);
        }
    });
    b.boots(0.012, 0.50, leather(0x6d4528), sole(), Some(leather(0x8a5a34)));
    rucksack(&mut b, &whole);
    b
}
