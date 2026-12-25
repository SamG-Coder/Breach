//! Ushers: hollow livery that shows people out of the Archive.
//!
//! There is nobody in it. The gloves hang a hand's breadth from the cuffs, out of the collar comes
//! the neck of a reading lamp, and where a face would be there is a lampshade with a light in it.
//! They are impeccable, slow and not to be stopped, and before they strike they point at the way out.
//! Whoever goes that way is not touched.

use super::folk::{along, brass, soft};
use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

const VELVET: u32 = 0x74182a;
const DARK: u32 = 0x3c0d1a;
const GLOVE: u32 = 0xf6f1e6;
/// What one sees where somebody should be.
const NOBODY: u32 = 0x0b0709;
/// The light they read by.
const LAMP: u32 = 0xffd98a;

/// Hollow armour in livery that shows people out of the Archive.
pub(crate) fn usher() -> Body {
    livery(false)
}
/// The same, with epaulettes.
pub(crate) fn headusher() -> Body {
    livery(true)
}

/// One glove, `curl` for each finger from the first to the last, and for the thumb.
fn glove(b: &Body, f: &mut Field, s: usize, big: f32, curl: [f32; 5]) {
    let (w, e1, e2, e3) = b.hand_frame(s);
    // It hangs in the air where a wrist would hold it.
    let w = w + e1 * 0.030;
    let q = Quat::from_mat3(&Mat3::from_cols(e1, e2, e1.cross(e2)));
    let k = big;
    let bone = HAND[s];
    f.block(bone, w + e1 * 0.052 * k, v3(0.042, 0.041, 0.0155) * k + 0.004, q, 0.016, 0.02);
    f.ball(bone, w + (e1 * 0.034 + e2 * 0.022 + e3 * 0.012) * k, v3(0.024, 0.024, 0.022) * k, 0.02);
    for i in 0..4 {
        let side = 0.0310 - 0.0205 * i as f32;
        let len = [0.98, 1.06, 1.0, 0.82][i];
        let base = w + (e1 * (0.088 - 0.004 * (i as f32 - 1.0).abs()) + e2 * side) * k;
        let c = curl[i];
        let a = [lerp(0.06, 1.05, c), lerp(0.10, 2.60, c), lerp(0.12, 3.55, c)];
        let dir = |a: f32| e1 * a.cos() + e3 * a.sin();
        let mut p = base - e1 * 0.010 * k;
        for (j, l) in [0.050f32, 0.032, 0.026].into_iter().enumerate() {
            let n = p + dir(a[j]) * l * len * k;
            f.limb(bone, p, n, (0.0112 - 0.0006 * j as f32) * k, (0.0107 - 0.0006 * j as f32) * k, 0.006);
            p = n;
        }
    }
    let c = curl[4];
    let t0 = w + (e1 * 0.030 + e2 * 0.036 + e3 * 0.010) * k;
    let t1 = t0 + (e1 * lerp(0.036, 0.030, c) + e2 * lerp(0.026, 0.004, c) + e3 * lerp(0.008, 0.030, c)) * k;
    let t2 = t1 + (e1 * lerp(0.032, 0.010, c) + e2 * lerp(0.010, -0.018, c) + e3 * lerp(0.004, 0.022, c)) * k;
    f.limb(bone, t0, t1, 0.0145 * k, 0.0122 * k, 0.010);
    f.limb(bone, t1, t2, 0.0122 * k, 0.0100 * k, 0.006);
}

/// One that lies about on its own, palm down.
pub(super) fn loose_glove(b: &mut Builder, right: bool) {
    let x = if right { 1.0f32 } else { -1.0 };
    let mut f = Field::default();
    f.block(0, v3(0.0, 0.022, 0.0), v3(0.052, 0.020, 0.060), Quat::IDENTITY, 0.018, 0.02);
    for i in 0..4 {
        let (at, a) = (v3(x * (0.040 - 0.026 * i as f32), 0.024, -0.050), x * (0.16 - 0.11 * i as f32));
        let long = [0.118, 0.132, 0.120, 0.092][i];
        let mid = at + v3(a.sin(), 0.10, -a.cos()) * long * 0.55;
        f.limb(0, at, mid, 0.0158, 0.0150, 0.012);
        f.limb(0, mid, mid + v3(a.sin(), -0.26, -a.cos()) * long * 0.45, 0.0150, 0.0135, 0.006);
    }
    f.limb(0, v3(x * 0.036, 0.022, 0.020), v3(x * 0.088, 0.020, -0.016), 0.0190, 0.0160, 0.014);
    f.limb(0, v3(x * 0.088, 0.020, -0.016), v3(x * 0.104, 0.018, -0.050), 0.0160, 0.0135, 0.006);
    soft(b, &f, 0.0090, &|_, _| cloth(GLOVE));
    b.at(v3(0.0, 0.024, 0.056), Quat::from_rotation_x(PI * 0.5));
    b.push(Mat4::from_scale(v3(1.0, 1.0, 0.52)));
    b.with(cloth(0xe4dccb));
    b.spun(&[(0.042, -0.006), (0.044, 0.018), (0.058, 0.060)], 18);
    b.with(cloth(NOBODY));
    b.lathe(&[(0.057, 0.0592), (0.030, 0.050), (0.0, 0.048)], 18, false);
    b.pop();
    b.pop();
    // Three seams on the back.
    b.with(cloth(0xb9ae9a));
    for i in -1..=1 {
        let x = i as f32 * 0.021;
        b.tube(&[v3(x, 0.0425, 0.030), v3(x, 0.0430, -0.044)], &[0.0024, 0.0016], 5, 0.8, Vec3::Y, true);
    }
}

/// A rope of velvet, two strands of it, through `pts`.
fn rope(m: &mut Builder, pts: &[Vec3], r: f32, turns: f32) {
    let n = pts.len() * 10;
    for k in 0..2 {
        m.with(cloth([0xa8233a, 0x7c1528][k]));
        let line: Vec<Vec3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let (p, d) = (curve(pts, t), (curve(pts, (t + 0.01).min(1.0)) - curve(pts, (t - 0.01).max(0.0))).normalize_or(Vec3::X));
                let x = d.cross(Vec3::Y).normalize_or(Vec3::X);
                let y = x.cross(d);
                let a = t * turns * TAU + k as f32 * PI;
                p + (x * a.cos() + y * a.sin()) * r * 0.55
            })
            .collect();
        m.tube(&line, &vec![r * 0.66; n + 1], 7, 1.0, Vec3::Y, true);
    }
}

/// Where a rope ends it has a brass head, and a hook.
pub(super) fn hook(m: &mut Builder, at: Vec3, d: Vec3, r: f32) {
    m.at(at, along(d));
    m.with(brass());
    m.spun(&[(r * 0.9, -0.6 * r), (r * 1.35, 0.0), (r * 1.30, 1.3 * r), (r * 0.7, 2.0 * r), (r * 0.4, 2.3 * r)], 14);
    let bow: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * 4.3 - 0.4; v3(a.sin() * r * 0.95, 3.2 * r - a.cos() * r * 0.95, 0.0) }).collect();
    m.tube(&bow, &[r * 0.28; 11], 6, 1.0, Vec3::Z, true);
    m.pop();
}

fn livery(head: bool) -> Body {
    let mut b = Body::new(if head {
        Build { leg: 1.20, torso: 1.06, arm: 1.10, shoulders: 1.36, hips: 0.98, head: 0.92, low: 0.0, bulk: 1.06, scale: 1.24 }
    } else {
        Build { leg: 1.22, torso: 1.02, arm: 1.08, shoulders: 1.18, hips: 0.92, head: 0.90, low: 0.0, bulk: 0.96, scale: 1.12 }
    });
    b.coarse *= 1.22;
    let (h, c, n) = (b.j(HIPS), b.j(CHEST), b.j(NECK));
    let k = b.build.bulk;
    let wide = b.build.shoulders;
    let velvet = cloth(if head { 0x641324 } else { VELVET });
    let lining = cloth(0xa8803a);
    let braid = Mat { emissive: 0.03, ..steel(0xd9ab4c, 0.36) };

    // ---- Trousers with a stripe, and greaves turned like the posts that rope hangs from
    let mut legs = Field::default();
    b.legs(&mut legs, 0.010);
    let mut coat = Field::default();
    b.torso(&mut coat, 0.024, 0.0);
    // Nobody has a chest like that. Somebody has padded it.
    coat.ball(CHEST, c + v3(0.0, 0.110, -0.030) * k, v3(0.168 * wide.sqrt(), 0.150, 0.118) * k + 0.016, 0.06);
    b.sleeves(&mut coat, 0.022, 0.004, 0.70);
    // The way out for a hand that is not there.
    coat.push(Solid::Limb { a: n + v3(0.0, -0.030, 0.012), b: n + v3(0.0, 0.20, 0.012), ra: 0.066, rb: 0.090 }, CHEST, 0.008, true);
    let mut plate = Field::default();
    b.torso(&mut plate, 0.036, 0.0);
    plate.ball(CHEST, c + v3(0.0, 0.110, -0.030) * k, v3(0.168 * wide.sqrt(), 0.150, 0.118) * k + 0.028, 0.06);
    plate.carve_block(v3(0.0, c.y, 0.330), v3(0.8, 0.8, 0.33), Quat::IDENTITY, 0.004);
    let throat = Solid::Limb { a: c + v3(0.0, 0.050, -0.30), b: n + v3(0.0, 0.010, -0.16), ra: 0.010, rb: 0.088 };
    plate.push(throat, CHEST, 0.006, true);
    for s in 0..2 {
        let x = SIDE[s];
        plate.carve(b.j(ARM[s]) + v3(x * 0.040, -0.055, 0.0), v3(0.112, 0.170, 0.30), Quat::IDENTITY, 0.006);
        // Two points below, like any waistcoat.
        plate.carve_block(v3(x * 0.205, h.y - 0.062, -0.2), v3(0.170, 0.075, 0.4), Quat::from_rotation_z(-x * 0.52), 0.004);
        plate.carve_block(v3(0.0, h.y - 0.110, -0.2), v3(0.070, 0.070, 0.4), Quat::from_rotation_z(PI * 0.25), 0.004);
    }
    for f in [&legs, &coat, &plate] {
        b.occlude(f);
    }
    let folds = b.creases(0.0045);
    let trousers = cloth(0x241920);
    b.wear_folded(&legs, 0.0140, 0.04, Some(&folds), &|_, _| trousers);
    // Where a shirt would be, and in it somebody, there is nothing either.
    let open = move |p: Vec3| p.z < 0.0 && p.x.abs() < lerp(-0.004, 0.106, (p.y - c.y - 0.050) / (n.y - c.y - 0.050));
    b.wear_folded(&coat, 0.0135, 0.045, Some(&folds), &|p, _| if open(p) { cloth(NOBODY) } else { velvet });
    b.wear(&plate, 0.0115, 0.04, &|_, _| steel(0xcd8f34, 0.26));
    b.seams(&coat, velvet, true, &[]);
    for s in 0..2 {
        let x = SIDE[s];
        let (t, q, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let side: Vec<Vec3> = (0..=16).map(|i| (t + v3(0.0, 0.02, 0.0)).lerp(q, i as f32 / 16.0) + v3(x * 0.2, 0.0, 0.0)).collect();
        b.band(&legs, &side, 0.016, 0.0014, 0.0006, braid);
        let mut m = Builder::new();
        m.with(brass());
        m.at(f, rot_between(Vec3::Y, q - f));
        let l = q.distance(f);
        m.spun(&[(0.052, 0.020), (0.064, 0.034), (0.064, 0.052), (0.050, 0.066), (0.050, 0.10), (0.060, l * 0.42), (0.074, l * 0.66), (0.078, l * 0.80), (0.070, l * 0.90), (0.084, l * 0.935), (0.084, l * 0.965), (0.066, l * 0.985)].map(|(r, y)| (r * k.sqrt(), y)), 22);
        m.pop();
        b.attach(SHIN[s], m);
        b.cap(SHIN[s], q + v3(0.0, 0.012, -0.034), v3(0.062, 0.074, 0.050) * k.sqrt(), Quat::from_rotation_x(-PI * 0.5), 0.22, 0.0042, brass(), braid);
    }
    b.boots(0.010, 0.10, Mat { rough: 0.30, ..cloth(0x17131a) }, cloth(0x0e0b10), None);

    // ---- What hangs from the coat
    let hem = if head { 0.20 } else { 0.36 };
    let line = |v: f32| Cord::level(braid, 0.0055, v);
    for (from, to) in [(0.735, 0.990), (1.010, 1.265)] {
        b.skirt(&Skirt { from, to, top: 0.040, hem, r0: Vec2::new(0.168, 0.142) * k.max(1.0), r1: Vec2::new(0.262, 0.290), folds: 0.8, cols: 14, strings: 4, links: 5, wrap: false, clear: 0.0, stiff: 3.0, wind: 0.35, outside: velvet, inside: lining, trim: Some((braid, 0.0046)), rag: 0.0, cords: vec![line(0.90), line(0.86)] });
    }
    // Lapels, and a row of buttons on either side of a front that has never been open.
    for s in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(s * lerp(0.030, 0.108, t.powf(0.8)), lerp(c.y + 0.055, n.y + 0.004, t), -0.36) }).collect();
        b.band(&plate, &edge, 0.054, 0.008, 0.001, velvet);
        b.band(&plate, &edge.iter().map(|p| *p + v3(s * 0.028, -0.012, 0.0)).collect::<Vec<_>>(), 0.010, 0.0092, 0.002, braid);
        for i in 0..4 {
            let y = lerp(c.y + 0.030, h.y + 0.062, i as f32 / 3.0);
            b.stud(&plate, v3(s * lerp(0.074, 0.048, i as f32 / 3.0) * wide.sqrt(), y, -0.4), |m| {
                m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
                m.with(cloth(DARK));
                m.lathe(&[(0.0170, 0.0), (0.0170, 0.006), (0.0, 0.0072)], 16, true);
                m.with(braid);
                m.lathe(&[(0.0135, 0.004), (0.0120, 0.0115), (0.0, 0.0135)], 16, false);
                m.pop();
            });
        }
    }
    b.band(&plate, &(0..=14).map(|i| v3(0.0, lerp(h.y - 0.020, c.y + 0.030, i as f32 / 14.0), -0.4)).collect::<Vec<_>>(), 0.0055, 0.0012, 0.0004, steel(0x6a4312, 0.4));

    // ---- Collar and cuffs, and the nothing in them
    b.collar(0.118, Vec2::new(0.112, 0.108), 0.14, 0.120, velvet, cloth(NOBODY), Some((braid, 0.0046)));
    let mut m = Builder::new();
    m.with(cloth(NOBODY));
    m.at(n + v3(0.0, -0.028, 0.006), Quat::IDENTITY);
    m.disc(0.0, 0.112, 26, true);
    m.pop();
    b.attach(CHEST, m);
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        let d = (w - e).normalize();
        let end = e.lerp(w, 0.80);
        let mut m = Builder::new();
        m.at(end, along(d));
        let r = 0.060 * k.sqrt();
        m.with(velvet);
        m.spun(&[(r * 0.80, -0.115), (r * 0.98, -0.100), (r * 1.10, -0.060), (r * 1.22, 0.0)], 24);
        m.with(braid);
        for (y, q) in [(-0.100f32, 0.99f32), (-0.030, 1.17), (0.002, 1.235)] {
            m.lathe(&[(r * q - 0.002, y - 0.006), (r * q + 0.0045, y), (r * q - 0.002, y + 0.006)], 24, false);
        }
        m.with(cloth(NOBODY));
        m.lathe(&[(r * 1.18, 0.0), (r * 0.95, -0.055), (0.0, -0.060)], 24, false);
        // Seen from the hand one looks into it.
        let from = m.mesh.idx.len() - 24 * 12;
        m.mesh.idx[from..].chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        let first = m.mesh.verts.len() - 25 * 4;
        for v in &mut m.mesh.verts[first..] {
            for i in 0..3 {
                v.normal[i] = -v.normal[i];
            }
        }
        m.pop();
        b.attach(FORE[s], m);
    }
    let mut gloves = Field::default();
    let point = [0.0, 0.92, 0.94, 0.96, 0.62];
    glove(&b, &mut gloves, R, 1.34, [0.74, 0.78, 0.82, 0.86, 0.60]);
    // The left one is for pointing, and never quite stops.
    glove(&b, &mut gloves, L, 1.34, if head { [0.74, 0.78, 0.82, 0.86, 0.60] } else { point });
    b.wear(&gloves, 0.0082, 0.01, &|_, _| cloth(GLOVE));
    for s in 0..2 {
        let (w, d, thumb, palm) = b.hand_frame(s);
        let mut m = Builder::new();
        m.at(w + d * 0.034, along(d));
        m.with(cloth(0xe4dccb));
        let r = 0.046;
        m.spun(&[(r * 1.30, -0.058), (r * 1.18, -0.030), (r * 0.90, 0.006), (r * 0.86, 0.022)], 20);
        m.with(cloth(NOBODY));
        m.disc(-0.050, r * 1.22, 20, false);
        m.pop();
        // Three seams on the back, as there have to be.
        m.with(cloth(0xb9ae9a));
        for i in -1..=1 {
            let o = w + d * 0.030 - palm * (0.0155 * 1.34 + 0.0052) + thumb * (i as f32 * 0.017);
            m.tube(&[o + d * 0.052, o + d * 0.115], &[0.0026, 0.0016], 5, 0.8, palm, true);
        }
        b.attach(HAND[s], m);
    }

    // ---- The rope: once round the waist, and the rest of it as it hangs between two posts
    let mut under = coat.clone();
    under.prims.extend(plate.prims.iter().copied());
    let y = h.y + 0.052;
    let round: Vec<Vec3> = ring(h, y, Vec2::new(0.24, 0.21), 0.0, 1.0, 26).into_iter().map(|p| { let (q, nn) = project(&under, p); v3(q.x, y, q.z) + flat(nn).normalize_or(Vec3::Z) * 0.020 }).collect();
    let mut m = Builder::new();
    rope(&mut m, &round, 0.026, 16.0);
    let (a, z) = (v3(-0.150 * k, y - 0.012, -0.120), v3(0.150 * k, y - 0.012, -0.120));
    let (a, z) = (project(&under, a).0 + v3(-0.010, 0.0, -0.036), project(&under, z).0 + v3(0.010, 0.0, -0.036));
    let deep = if head { 0.185 } else { 0.145 };
    let swag: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; let x = t * 2.0 - 1.0; a.lerp(z, t) - Vec3::Y * deep * (1.0 - x * x) + Vec3::NEG_Z * (0.050 + 0.030 * (1.0 - x * x)) }).collect();
    rope(&mut m, &swag, 0.0235, 9.0);
    for (p, q) in [(swag[0], swag[1]), (swag[10], swag[9])] {
        hook(&mut m, p, (p - q).normalize() * 0.6 + Vec3::Y * 0.6, 0.020);
    }
    b.attach(HIPS, m);

    lamp(&mut b, head);

    if head {
        for s in 0..2 {
            epaulette(&mut b, s, braid);
        }
        curtain(&mut b, braid);
        // His badge says what he is. Nobody has ever read it: one is outside by then.
        b.stud(&plate, v3(-0.092 * wide.sqrt(), c.y + 0.120, -0.4), |m| {
            m.with(cloth(GLOVE));
            m.cube(v3(0.0, 0.0, 0.008), v3(0.046, 0.020, 0.004), 0.002);
            m.with(cloth(DARK));
            for (x, w) in [(-0.020f32, 0.013f32), (0.012, 0.022)] {
                m.cube(v3(x, 0.004, 0.0125), v3(w * 0.8, 0.0032, 0.0010), 0.0);
                m.cube(v3(x * 0.6, -0.007, 0.0125), v3(w, 0.0024, 0.0010), 0.0);
            }
        });
    } else {
        // Shoulders like the backs of theatre seats.
        for s in 0..2 {
            let x = SIDE[s];
            let a = b.j(ARM[s]);
            b.cap(ARM[s], a + v3(x * 0.026, -0.004, 0.0), v3(0.082, 0.076, 0.092) * k.sqrt(), Quat::from_rotation_z(-x * 0.62), 0.10, 0.0052, steel(0xcd8f34, 0.26), braid);
            b.cap(ARM[s], a + v3(x * 0.052, -0.058, 0.0), v3(0.074, 0.070, 0.082) * k.sqrt(), Quat::from_rotation_z(-x * 0.86), 0.30, 0.0044, steel(0xcd8f34, 0.26), braid);
        }
    }
    b
}

/// The neck of a reading lamp, and its shade. What he looks at is in the light.
fn lamp(b: &mut Body, head: bool) {
    let n = b.j(NECK);
    let hd = b.j(HEAD);
    let big = if head { 1.32 } else { 1.18 };
    let at = hd + v3(0.0, 0.205, -0.075) * big;
    // Thin rings, so that it bends like a snake.
    let way = [n + v3(0.0, -0.030, 0.030), n + v3(0.0, 0.060, 0.062), hd + v3(0.0, 0.140, 0.085), hd + v3(0.0, 0.262, 0.030) * big, at + v3(0.0, 0.108, 0.010) * big];
    let steps = 58;
    let line: Vec<Vec3> = (0..=steps).map(|i| curve(&way, i as f32 / steps as f32)).collect();
    let mut m = Builder::new();
    m.with(brass());
    m.tube(&line, &(0..=steps).map(|i| 0.0205 + if i % 2 == 0 { 0.0034 } else { -0.0010 }).collect::<Vec<_>>(), 12, 1.0, Vec3::X, true);
    let mut t = m.finish().rigid(0);
    for x in &mut t.verts {
        let p = Vec3::from(x.v.pos);
        let i = (0..=steps).min_by(|a, b| line[*a].distance_squared(p).total_cmp(&line[*b].distance_squared(p))).unwrap();
        let t = i as f32 / steps as f32;
        let w = [(CHEST, saturate(1.0 - t * 4.0)), (NECK, saturate(1.0 - (t - 0.30).abs() * 3.2)), (HEAD, smoothstep(0.30, 0.75, t))];
        let mut w: Vec<(u8, f32)> = w.into_iter().filter(|w| w.1 > 0.004).collect();
        w.sort_by(|a, b| b.1.total_cmp(&a.1));
        (x.joints, x.weights) = pack_weights(&w);
    }
    b.mesh.append(t);

    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(big), Quat::IDENTITY, at));
    shade(&mut m, head, true);
    m.pop();
    b.attach(HEAD, m);
    // A little chain with a bead on it. It swings when he turns, and that is all one hears.
    let from = at + v3(HALF - 0.020, -0.010, -0.030) * big;
    let pts: Vec<Vec3> = (0..=3).map(|i| from - Vec3::Y * 0.052 * i as f32).collect();
    let tip = pts[3];
    b.rope(HEAD, pts, Chain { parent: HEAD, pts: vec![], stiff: 1.2, drag: 0.9, gravity: 1.0, wind: 0.2, keep: Keep::Nothing, swing: 1.0, next: None }, 4, &|t| if (t * 12.0) as i32 % 2 == 0 { 0.0052 } else { 0.0034 }, &|_| brass());
    let base = b.rig.chain_base(b.rig.chains.len() - 1);
    let mut m = Builder::new();
    m.with(brass());
    m.at(tip - Vec3::Y * 0.010, Quat::IDENTITY);
    m.blob(2, |d| v3(d.x * 0.0125, d.y * 0.0180, d.z * 0.0125));
    m.pop();
    b.mesh.append(m.finish().rigid(base + 2));
}

/// Half as wide as the shade is.
const HALF: f32 = 0.165;

/// The shade of a reading lamp: half a barrel lying across, open below and in front. `on` is whether
/// anybody is at home.
pub(super) fn shade(m: &mut Builder, head: bool, on: bool) {
    let lit = if on { 1.0 } else { 0.08 };
    let half = HALF;
    // From the front lip over the top to the back, in radians up from straight ahead.
    let (a0, a1) = (0.34f32, 3.72f32);
    let arc = |x: f32, r: f32| -> Vec<Vec3> {
        (0..=26)
            .map(|i| {
                let a = lerp(a0, a1, i as f32 / 26.0);
                // The lip stands out like the peak of a cap.
                let r = r + 0.022 * smoothstep(0.95, 0.30, a) + 0.010 * smoothstep(3.1, 3.7, a);
                v3(x, a.sin() * r, -a.cos() * r)
            })
            .collect()
    };
    let bow = |t: f32| 0.112 * (1.0 - 0.10 * t.abs().powi(4));
    let xs: Vec<f32> = (0..=8).map(|i| i as f32 / 4.0 - 1.0).collect();
    m.with(steel(if head { 0x2f6a4c } else { 0xc48f3a }, 0.24));
    grid(m, &xs.iter().map(|t| arc(t * half, bow(*t))).collect::<Vec<_>>(), &|p| v3(0.0, p.y, p.z));
    m.with(Mat { emissive: 1.5 * lit, ..cloth(0xffe9b8) });
    grid(m, &xs.iter().map(|t| arc(t * half * 0.985, bow(*t) - 0.007)).collect::<Vec<_>>(), &|p| v3(0.0, -p.y, -p.z));
    let trim = brass().tint(1.15);
    for s in [-1.0f32, 1.0] {
        // Ends, and what holds the bulb.
        let rim = arc(s * half, bow(1.0));
        for (off, mat, out) in [(0.0f32, brass(), s), (-0.006, Mat { emissive: lit, ..cloth(0xffe0a0) }, -s)] {
            m.with(mat);
            let mid = m.vert(v3(s * (half + off), 0.012, 0.0), Vec3::X * out, Vec2::ZERO);
            let ids: Vec<u32> = rim.iter().map(|p| m.vert(*p + Vec3::X * s * off, Vec3::X * out, Vec2::ZERO)).collect();
            for w in ids.windows(2) {
                if out > 0.0 { m.tri(mid, w[1], w[0]) } else { m.tri(mid, w[0], w[1]) }
            }
        }
        m.with(trim).tube(&rim, &[0.0070; 27], 7, 1.0, Vec3::X, true);
        m.at(v3(s * (half + 0.004), 0.018, 0.0), Quat::from_rotation_z(-s * PI * 0.5));
        m.spun(&[(0.030, 0.0), (0.030, 0.010), (0.016, 0.020), (0.010, 0.034), (0.014, 0.044), (0.0, 0.052)], 14);
        m.pop();
    }
    for i in [0usize, 26] {
        let lip: Vec<Vec3> = xs.iter().map(|t| arc(t * half, bow(*t))[i]).collect();
        m.with(trim).tube(&lip, &[0.0080; 9], 7, 1.0, Vec3::Y, true);
    }
    m.with(if on { Mat::glow(LAMP, 6.5) } else { cloth(0xd8d2c4) });
    m.cylinder(v3(-half * 0.86, 0.016, 0.004), v3(half * 0.86, 0.016, 0.004), 0.030, 0.030, 12, true);
    m.with(trim);
    m.at(v3(0.0, 0.110, 0.010), Quat::IDENTITY);
    m.spun(&[(0.040, -0.006), (0.040, 0.008), (0.024, 0.018), (0.026, 0.030), (0.0, 0.036)], 16);
    m.pop();
    if head {
        // A second light on top, for looking down on one's own people.
        m.with(steel(0x2f6a4c, 0.24));
        m.at(v3(0.0, 0.150, 0.0), Quat::IDENTITY);
        m.spun(&[(0.020, 0.0), (0.060, 0.006), (0.052, 0.030), (0.022, 0.050)], 20);
        m.with(Mat::glow(LAMP, 4.0)).disc(0.0035, 0.052, 20, false);
        m.with(trim).spun(&[(0.022, 0.050), (0.010, 0.062), (0.014, 0.076), (0.0, 0.092)], 14);
        m.pop();
    }
}

/// A board on the shoulder with a fringe that has been counted.
fn epaulette(b: &mut Body, s: usize, braid: Mat) {
    let x = SIDE[s];
    let a = b.j(ARM[s]);
    let k = b.build.bulk.sqrt();
    let c = a + v3(x * 0.012, 0.070 * k, 0.0);
    let tilt = Quat::from_rotation_z(-x * 0.20);
    let mut m = Builder::new();
    m.at(c, tilt);
    m.with(steel(0xd2a040, 0.30));
    m.push(Mat4::from_scale(v3(1.22, 1.0, 1.0)));
    m.spun(&[(0.088, -0.014), (0.098, -0.004), (0.096, 0.010), (0.070, 0.020), (0.0, 0.026)], 30);
    m.with(cloth(DARK));
    m.lathe(&[(0.060, 0.0215), (0.0, 0.0275)], 26, false);
    m.pop();
    m.with(braid);
    // The same hand that is on his halberd, small.
    m.cube(v3(x * 0.004, 0.030, 0.0), v3(0.034, 0.004, 0.008), 0.003);
    m.cube(v3(-x * 0.034, 0.030, 0.0), v3(0.014, 0.0045, 0.020), 0.003);
    for i in 0..21 {
        let t = i as f32 / 20.0 * 2.0 - 1.0;
        let q = t * 1.95;
        let o = v3(x * q.cos() * 0.116, -0.004, q.sin() * 0.095);
        m.with(if i % 2 == 0 { braid } else { braid.tint(0.72) });
        let d = v3(o.x * 0.16, -1.0, o.z * 0.16).normalize();
        m.tube(&[o, o + d * 0.045, o + d * 0.092], &[0.0088, 0.0082, 0.0066], 6, 1.0, Vec3::Z, true);
    }
    m.pop();
    b.attach(CLAV[s], m);
}

/// A theatre curtain on its rod, and the rod across his shoulders.
fn curtain(b: &mut Body, braid: Mat) {
    let n = b.j(NECK);
    let a = b.j(ARM[R]);
    let (y, z) = (n.y + 0.040, 0.178);
    let reach = a.x + 0.150;
    let mut m = Builder::new();
    m.with(brass());
    m.cylinder(v3(-reach, y, z), v3(reach, y, z), 0.0130, 0.0130, 12, true);
    for s in [-1.0f32, 1.0] {
        m.at(v3(s * reach, y, z), Quat::from_rotation_z(-s * PI * 0.5));
        m.spun(&[(0.016, -0.012), (0.026, 0.0), (0.016, 0.014), (0.034, 0.040), (0.036, 0.056), (0.020, 0.080), (0.008, 0.112), (0.0, 0.122)], 16);
        m.pop();
        // It rests on two forks that nobody has asked about.
        m.beam(v3(s * a.x * 0.62, n.y - 0.050, 0.110), v3(s * a.x * 0.62, y, z), 0.018, 0.012, Vec3::X, 0.003);
    }
    for i in 0..9 {
        let x = lerp(-reach + 0.040, reach - 0.040, i as f32 / 8.0);
        let ring: Vec<Vec3> = (0..=14).map(|j| { let a = j as f32 / 14.0 * TAU; v3(x + 0.004 * a.sin(), y - 0.010 + a.cos() * 0.027, z + a.sin() * 0.027) }).collect();
        m.tube(&ring, &[0.0048; 15], 6, 1.0, Vec3::X, false);
    }
    b.attach(CHEST, m);
    let red = cloth(0x8c1c30);
    let mut cords = Cord::drape(red, 0.022, 5);
    cords.push(Cord::level(braid, 0.010, 0.945));
    b.cape(&Cape { top: 0.012, hem: 0.085, wide: 1.58, hem_w: 0.52, back: 0.168, folds: 15.0, cols: 54, strings: 6, links: 6, stiff: 1.3, wind: 0.6, outside: red, inside: cloth(DARK), trim: Some((braid, 0.0060)), shade: |_, _| 1.0, rag: 0.0, roll: 0.0, cords });
}

// ---------------------------------------------------------------- What they point with

/// A pole with a brass hand on top that points where it is pointed, and the cuff of that hand has
/// been ground sharp.
pub(crate) fn halberd(b: &mut Builder) {
    let wood = cloth(0x3a1620);
    b.with(wood);
    b.cylinder(v3(0.0, -1.06, 0.0), v3(0.0, 1.10, 0.0), 0.0180, 0.0165, 10, true);
    b.with(brass());
    for (y, r) in [(-1.04f32, 0.027f32), (-0.52, 0.0225), (0.36, 0.0225), (0.78, 0.0225)] {
        b.lathe(&[(r * 0.75, y - 0.026), (r, y - 0.014), (r, y + 0.014), (r * 0.75, y + 0.026)], 14, false);
    }
    b.lathe(&[(0.0, -1.13), (0.016, -1.10), (0.026, -1.065), (0.020, -1.05)], 12, false);
    // Velvet where one holds it.
    b.with(cloth(0x8c1c30));
    b.tube(&(0..=24).map(|i| v3(0.0, lerp(-0.14, 0.17, i as f32 / 24.0), 0.0)).collect::<Vec<_>>(), &(0..=24).map(|i| 0.0205 + 0.0018 * (i % 2) as f32).collect::<Vec<_>>(), 10, 1.0, Vec3::Z, false);

    // ---- The hand, seen from the side as such hands are drawn: a cuff, a first finger as long as an
    // argument, a thumb, and three that stay out of it.
    let y0 = 1.150;
    let at = |x: f32, y: f32, z: f32| v3(x, y0 + y, z);
    let mut f = Field::default();
    f.block(0, at(0.004, 0.150, 0.0), v3(0.068, 0.076, 0.030), Quat::IDENTITY, 0.028, 0.02);
    f.limb(0, at(-0.040, 0.190, 0.0), at(-0.046, 0.310, 0.0), 0.0290, 0.0265, 0.02);
    f.limb(0, at(-0.046, 0.310, 0.0), at(-0.048, 0.455, 0.0), 0.0265, 0.0190, 0.006);
    f.limb(0, at(-0.058, 0.110, 0.012), at(-0.118, 0.180, 0.018), 0.0260, 0.0225, 0.02);
    f.limb(0, at(-0.118, 0.180, 0.018), at(-0.126, 0.262, 0.016), 0.0225, 0.0155, 0.006);
    for i in 0..3 {
        let y = 0.206 - 0.047 * i as f32;
        f.limb(0, at(0.012, y, 0.0), at(0.082 - 0.008 * i as f32, y + 0.004, 0.0), 0.0245, 0.0255, 0.006);
        f.limb(0, at(0.080 - 0.008 * i as f32, y + 0.002, 0.012), at(0.022, y - 0.004, 0.030), 0.0215, 0.0195, 0.006);
        f.limb(0, at(0.080 - 0.008 * i as f32, y + 0.002, -0.012), at(0.022, y - 0.004, -0.030), 0.0215, 0.0195, 0.006);
    }
    soft(b, &f, 0.0105, &|_, _| steel(0xd7a748, 0.26));
    // Knuckles and the nail, engraved.
    b.with(steel(0x6a4312, 0.4));
    for z in [-1.0f32, 1.0] {
        for i in 0..2 {
            let y = 0.183 - 0.047 * i as f32;
            b.tube(&[at(0.014, y, z * 0.034), at(0.060, y - 0.001, z * 0.036), at(0.092, y, z * 0.018)], &[0.0010, 0.0028, 0.0010], 5, 0.7, Vec3::Z, false);
        }
        b.tube(&[at(-0.072, 0.312, z * 0.006), at(-0.046, 0.316, z * 0.0262), at(-0.021, 0.312, z * 0.006)], &[0.0010, 0.0026, 0.0010], 5, 0.7, Vec3::Z, false);
    }
    // The nail goes on: this is the end one meets first.
    b.with(steel(0xe9edf6, 0.20));
    let tip = [(0.0f32, 0.0190f32, 0.0190f32), (0.20, 0.0210, 0.0210), (1.0, 0.0, 0.0)];
    b.at(v3(-0.048, 0.0, 0.0), Quat::IDENTITY);
    blade(b, y0 + 0.440, 0.190, 0.024, 0.34, &tip, steel(0x9aa3b8, 0.26), steel(0xeef2fa, 0.18));
    b.pop();
    // A frill, and below it the cuff with its button.
    b.with(steel(0xe6c274, 0.30));
    let frill: Vec<Vec3> = (0..=40).map(|i| { let a = i as f32 / 40.0 * TAU; v3(a.cos() * (0.076 + 0.007 * (a * 10.0).cos()), y0 + 0.070 + 0.005 * (a * 10.0).sin(), a.sin() * (0.042 + 0.007 * (a * 10.0).cos())) }).collect();
    b.tube(&frill, &[0.0085; 41], 6, 1.0, Vec3::Y, false);
    b.with(cloth(VELVET));
    b.push(Mat4::from_translation(v3(0.0, y0, 0.0)) * Mat4::from_scale(v3(1.0, 1.0, 0.62)));
    b.spun(&[(0.024, -0.072), (0.066, -0.052), (0.086, 0.0), (0.082, 0.058)], 26);
    b.pop();
    b.with(brass());
    for z in [-1.0f32, 1.0] {
        b.at(v3(0.030, y0 + 0.012, z * 0.052), Quat::IDENTITY);
        b.blob(2, |d| d * v3(0.0125, 0.0125, 0.0070));
        b.pop();
    }
    // ---- The blade: a half moon that grows out of the cuff on the side of the knuckles, and a
    // short hook on the other for whoever does not want to go.
    for side in [-1.0f32, 1.0] {
        let moon = |t: f32, r: f32| { let a = lerp(-1.06, 1.12, t); v3(-0.030 + a.cos() * r, y0 - 0.030 + a.sin() * r * 1.14, 0.0) };
        let n = 18;
        for (r0, r1, z0, z1, mat) in [(0.150f32, 0.232f32, 0.0125f32, 0.0105f32, steel(0x8f98ac, 0.28)), (0.232, 0.276, 0.0105, 0.0004, steel(0xeef2fa, 0.18))] {
            b.with(mat);
            let row = |r: f32, z: f32| -> Vec<Vec3> { (0..=n).map(|i| { let t = i as f32 / n as f32; let w = (t * PI).sin().max(0.0).powf(0.55); moon(t, lerp(0.216, r, w)) + Vec3::Z * z * side * w.max(0.10) }).collect() };
            grid(b, &[row(r0, z0), row(r1, z1)], &|_| Vec3::Z * side);
        }
        b.with(steel(0x8f98ac, 0.28));
        let fluke = [Vec2::new(-0.070, 0.026), Vec2::new(-0.070, -0.040), Vec2::new(-0.128, -0.052), Vec2::new(-0.180, -0.104), Vec2::new(-0.160, -0.020)];
        let mid = fluke.iter().sum::<Vec2>() / 5.0;
        for i in 0..5 {
            let (p, q) = (fluke[i], fluke[(i + 1) % 5]);
            let z = |p: Vec2| if p.x < -0.10 { 0.001 } else { 0.009 };
            let t = [mid.extend(0.0125), p.extend(z(p)), q.extend(z(q))].map(|p| v3(p.x, y0 + p.y, p.z * side));
            if (t[1] - t[0]).cross(t[2] - t[0]).z * side > 0.0 { b.tri3(t[0], t[1], t[2]) } else { b.tri3(t[0], t[2], t[1]) }
        }
    }
}
