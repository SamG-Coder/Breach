//! Big Quiet, drum major, two metres ten without the hat. By day she says eleven words, and here is
//! where all the others went.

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

/// By day all of it is tied up and holds a pencil. By night it is let out: a cloud from temple to
/// temple, and below it curls as long as a forearm, which arrive a little later than she does.
fn mane(b: &mut Body, k: &Hair) {
    let (c, hs) = (b.head(), b.build.head);
    let on = |p: Vec3| c + p * hs;
    let seat = Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::IDENTITY, c);
    // What lies on the head goes where the head goes.
    let from = b.mesh.verts.len();
    let mut m = Builder::new();
    m.push(seat);
    for (x, seed) in [(-1.0f32, 1), (1.0, 2)] {
        curls(&mut m, k, v3(x * 0.104, -0.038, 0.030), v3(0.052, 0.090, 0.066), 66, 0.0186, seed, &|d| d.x * x > -0.36);
    }
    curls(&mut m, k, v3(0.0, -0.040, 0.082), v3(0.122, 0.102, 0.060), 80, 0.0200, 3, &|d| d.z > 0.0 && d.y > -0.75);
    m.pop();
    // Some have got out from under the peak, close enough to frame the face and never in front of it.
    for (i, [x, y, z, len]) in [[0.070f32, 0.060, -0.052, 0.052], [0.054, 0.068, -0.076, 0.036], [0.031, 0.072, -0.090, 0.030], [0.006, 0.074, -0.095, 0.026], [-0.020, 0.073, -0.093, 0.032], [-0.045, 0.069, -0.083, 0.034], [-0.066, 0.061, -0.060, 0.050]].into_iter().enumerate() {
        let way = [v3(x, y, z), v3(x * 1.05, y - len * 0.5, z - 0.011), v3(x * 1.13, y - len, z - 0.006)].map(on);
        ringlet(&mut m, k, &way, 0.0094 * hs, 2.0 + 0.2 * (i % 3) as f32, i);
    }
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.75);
    // Down the back.
    let way = [v3(0.0, -0.085, 0.100), v3(0.0, -0.170, 0.122), v3(0.0, -0.255, 0.134), v3(0.0, -0.345, 0.140)].map(on);
    let mut m = Builder::new();
    m.push(seat);
    curls(&mut m, k, v3(0.0, -0.140, 0.102), v3(0.128, 0.108, 0.054), 82, 0.0196, 4, &|d| d.z > -0.18 && d.y < 0.80);
    m.pop();
    for i in 0..9 {
        let x = (i as f32 - 4.0) / 4.0;
        let len = 0.120 + 0.022 * ((i * 5) % 4) as f32 - 0.030 * x * x;
        let z = 0.140 - 0.026 * x * x;
        ringlet(&mut m, k, &[v3(x * 0.096, -0.190, z - 0.014), v3(x * 0.112, -0.190 - len * 0.5, z + 0.004), v3(x * 0.120, -0.190 - len, z)].map(on), 0.0150 * hs, len * 26.0, 10 + i);
    }
    dangle(b, m, Chain { parent: HEAD, pts: way.to_vec(), stiff: 4.2, drag: 2.6, gravity: 0.6, wind: 0.16, keep: Keep::Back(0.030), swing: 0.60, next: None }, 0.75);
    // And over both shoulders, before the braid.
    for x in [-1.0f32, 1.0] {
        let way = [v3(x * 0.112, -0.075, 0.000), v3(x * 0.124, -0.150, -0.030), v3(x * 0.112, -0.235, -0.068)].map(on);
        let mut m = Builder::new();
        for (i, [dx, dz, len]) in [[0.018f32, 0.012, 0.86], [-0.010, -0.012, 1.0], [0.004, 0.034, 0.74], [0.030, 0.040, 0.62]].into_iter().enumerate() {
            let o = v3(x * dx, 0.0, dz) * hs;
            let end = way[0].lerp(way[2], len);
            ringlet(&mut m, k, &[way[0] + o, way[1] + o, end + o], 0.0140 * hs, 4.4 * len, 20 + i + if x > 0.0 { 5 } else { 0 });
        }
        dangle(b, m, Chain { parent: HEAD, pts: way.to_vec(), stiff: 3.0, drag: 2.4, gravity: 0.7, wind: 0.30, keep: Keep::Nothing, swing: 0.55, next: None }, 0.75);
    }
}

/// A tall cap worn on the back of all that hair, with a plume one can see over any crowd.
fn cap(b: &mut Body, red: Mat, ink: Mat, gold: Mat, brass: Mat) {
    let (c, hs) = (b.head(), b.build.head);
    let seat = Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_z(-0.11) * Quat::from_rotation_x(0.13), c + v3(0.004, 0.055, 0.014) * hs);
    let oval = Mat4::from_scale(v3(0.96, 1.0, 1.08));
    let mut m = Builder::new();
    m.push(seat * oval);
    m.with(red);
    m.lathe(&rounded(&[(0.1090, -0.004), (0.1080, 0.030), (0.1070, 0.084), (0.1130, 0.136), (0.1240, 0.178), (0.1245, 0.186)], 18), 44, false);
    m.lathe(&[(0.1245, 0.186), (0.1180, 0.1895), (0.0, 0.1860)], 44, true);
    m.with(ink.tint(0.5));
    m.disc(0.004, 0.106, 40, false);
    m.with(gold);
    for (r, y0, y1) in [(0.1112f32, 0.000f32, 0.017f32), (0.1262, 0.171, 0.187)] {
        m.lathe(&[(r - 0.003, y0 - 0.002), (r + 0.0015, y0), (r + 0.0015, y1), (r - 0.003, y1 + 0.002)], 44, true);
    }
    // Cords looped from one side to the other, where a sterner cap would have a badge.
    for (drop, r) in [(0.040f32, 0.0036f32), (0.064, 0.0036)] {
        let cord: Vec<Vec3> = (0..=30)
            .map(|i| {
                let u = i as f32 / 15.0 - 1.0;
                let a = u * 1.45;
                let y = 0.150 - drop * (1.0 - u * u) - 0.018;
                let r = lerp(0.1115, 0.1215, smoothstep(0.08, 0.17, y)) + 0.0045;
                v3(a.sin() * r, y, -a.cos() * r)
            })
            .collect();
        m.tube(&cord, &[r; 31], 7, 1.0, Vec3::Y, true);
    }
    // The peak is short: she wants to see, and to be seen.
    for (lift, mat, up) in [(0.0f32, Mat::hex(0x171a2e, layer::NONE, 0.26), 1.0f32), (-0.0035, ink.tint(0.4), -1.0)] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=5).map(|j| (0..=22).map(|i| { let (u, t) = (i as f32 / 11.0 - 1.0, j as f32 / 5.0); let a = u * 1.12; let r = 0.1085 + 0.040 * (1.0 - u.abs().powf(2.6)) * t; v3(a.sin() * r, 0.006 - 0.016 * t * t - 0.010 * u * u * t + lift, -a.cos() * r) }).collect()).collect();
        grid(&mut m, &net, &|_| Vec3::Y * up);
    }
    m.pop();
    // The same small brass thing she wears at her collar, only bigger.
    m.push(seat);
    m.at(v3(0.0, 0.062, -0.1165), Quat::from_rotation_y(PI) * Quat::from_rotation_x(-0.02));
    pin(&mut m, 0.0270, brass);
    m.pop();
    // Cords end in two tassels, and those hang over her right ear.
    let side = v3(0.1165, 0.124, -0.012);
    m.with(gold);
    for x in [-1.0f32, 1.0] {
        m.at(side * v3(x, 1.0, 1.0), Quat::IDENTITY);
        m.blob(2, |d| d * 0.0125);
        m.pop();
    }
    m.pop();
    let on = |p: Vec3| seat.transform_point3(p);
    b.attach(HEAD, m);
    for (i, len) in [0.092f32, 0.066].into_iter().enumerate() {
        let (p, q) = (on(side + v3(0.006, -0.004, 0.008 * i as f32 - 0.004)), on(side + v3(0.016, -len, 0.016 * i as f32 - 0.008)));
        let mut t = Builder::new();
        t.with(gold);
        t.tube(&[p, p.lerp(q, 0.5) + v3(0.003, 0.0, 0.0), q], &[0.0036; 3], 6, 1.0, Vec3::Z, false);
        tassel(&mut t, q, q - p, 0.056, 0.0125, gold);
        swinging(b, t, HEAD, p, q, 1.1, 0.8);
    }
    // The plume: longer than her forearm, white, and always a little late.
    let root = v3(0.0, 0.172, -0.092);
    let way = [root, root + v3(0.004, 0.100, -0.008), root + v3(0.008, 0.205, -0.004), root + v3(0.012, 0.305, 0.022), root + v3(0.018, 0.385, 0.080), root + v3(0.024, 0.415, 0.150)].map(on);
    let mut t = Builder::new();
    t.with(brass);
    let up = (way[1] - way[0]).normalize();
    t.tube(&[way[0] - up * 0.030, way[0] + up * 0.010, way[0] + up * 0.034], &[0.0120, 0.0190, 0.0250], 10, 1.0, Vec3::X, true);
    // Down, not leaves: many thin tufts, and the light falls on all of them together as on one thing.
    const ROWS: usize = 26;
    let from = t.mesh.verts.len();
    for j in 0..ROWS {
        let u = j as f32 / ROWS as f32;
        let p = curve(&way, u * 0.96);
        let d = (curve(&way, (u + 0.05).min(1.0)) - curve(&way, (u - 0.05).max(0.0))).normalize();
        let full = lerp(0.50, 1.0, smoothstep(0.0, 0.40, u)) * lerp(1.0, 0.66, smoothstep(0.74, 1.0, u));
        let n = 10;
        for i in 0..n {
            let a = (i as f32 + 0.5 * (j % 2) as f32 + 0.3 * hash01(i as i32, j as i32, 6)) / n as f32 * TAU;
            let x = d.cross(Vec3::Z).normalize();
            let o = x * a.cos() + d.cross(x) * a.sin();
            t.with(cloth([0xffffff, 0xf0f1f8, 0xfbf6ec][(i * 2 + j) % 3]));
            t.tuft(p + o * 0.030 * full, d * 0.78 + o * 0.62, o, 0.098 * full * (1.0 + 0.28 * hash01(i as i32, j as i32, 5)), 0.0190 * full, -0.20);
            let last = t.mesh.verts.len() - 30;
            for v in &mut t.mesh.verts[last..] {
                v.normal = pack_normal(o.lerp(unpack_normal(v.normal), 0.30).normalize_or(o), 0.0);
            }
        }
    }
    debug_assert_eq!(t.mesh.verts.len() - from, ROWS * 10 * 30);
    dangle(b, t, Chain { parent: HEAD, pts: way.to_vec(), stiff: 11.0, drag: 3.0, gravity: 0.25, wind: 0.40, keep: Keep::Nothing, swing: 0.60, next: None }, 0.55);
}

/// A board from the collar, a crescent at the end of it and a fringe of bullion over the shoulder.
fn epaulette(b: &mut Body, s: usize, gold: Mat) {
    let x = SIDE[s];
    let (a, n, k) = (b.j(ARM[s]), b.j(NECK), b.build.bulk);
    let c = a + v3(x * 0.026, 0.072 * k, 0.0);
    let tilt = Quat::from_rotation_z(-x * 0.36);
    let mut m = Builder::new();
    // The board, two fingers thick, with a button at the collar.
    let from = v3(x * 0.082, n.y - 0.006, 0.004);
    m.with(gold.tint(0.82));
    let line: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; from.lerp(c, t) + Vec3::Y * 0.016 * (t * PI).sin() }).collect();
    m.tube(&line, &[0.026, 0.028, 0.030, 0.032, 0.034, 0.037, 0.040, 0.043, 0.044], 12, 0.26, Vec3::Y, true);
    m.at(c, tilt);
    m.with(gold);
    m.push(Mat4::from_scale(v3(0.94, 1.0, 1.06)));
    m.lathe(&rounded(&[(0.0, 0.017), (0.040, 0.015), (0.066, 0.006), (0.074, -0.006), (0.066, -0.014), (0.0, -0.014)], 14), 26, false);
    // The crescent.
    m.with(gold.tint(1.22));
    let moon: Vec<Vec3> = (0..=26).map(|i| { let q = lerp(-2.05, 2.05, i as f32 / 26.0); v3(x * q.cos() * 0.066, 0.008, q.sin() * 0.066) }).collect();
    let thick: Vec<f32> = (0..=26).map(|i| 0.0045 + 0.0085 * (i as f32 / 26.0 * PI).sin()).collect();
    m.tube(&moon, &thick, 9, 0.9, Vec3::Y, true);
    for i in 0..21 {
        let q = lerp(-2.0, 2.0, i as f32 / 20.0);
        let o = v3(x * q.cos(), 0.0, q.sin());
        let p = o * 0.070 - Vec3::Y * 0.006;
        let len = 0.074 + 0.006 * (i % 2) as f32;
        m.with(gold.tint([1.0, 0.84][i % 2]));
        m.tube(&[p, p + o * 0.014 - Vec3::Y * len * 0.35, p + o * 0.017 - Vec3::Y * len], &[0.0056, 0.0066, 0.0056], 6, 1.0, o, true);
    }
    m.pop();
    m.pop();
    b.attach(CLAV[s], m);
}

pub(crate) fn quiet() -> Body {
    let mut b = Body::new(Build { leg: 1.13, torso: 1.00, arm: 1.06, shoulders: 1.22, hips: 1.00, head: 1.20, low: 0.0, bulk: 1.00, scale: 1.115 });
    b.coarse *= 1.08;
    let female = 0.62;
    let red = cloth(0xd42a20);
    let ink = cloth(0x222a4e);
    let white = cloth(0xf6f2e8);
    let hide = leather(0xf4efe4);
    let gold = cloth(0xf2bd4a);
    let brass = steel(0xe3ae44, 0.26);
    let coat = top(&b, &Top { g: 0.022, female, sleeve: 0.70, cuff: 0.004, bare: false });
    let pants = legs(&b, 0.010);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let mut gloves = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.78, 0.0034, 0);
        b.hand(&mut gloves, s, 0.78, 0.0016, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.52), w, 0.070, 0.036, 0.012);
    }
    for f in [&coat, &pants, &gloves] {
        b.occlude(f);
    }

    // ---- Nothing covers this face, ever
    let looks = Face {
        skin: 0x865238, iris: [0x5a2408, 0xffa436], line: 0x150c0c, lips: 0xb2584c, jaw: 0.95, chin: 0.92, nose: 0.80, tip: -45.0, grace: 0.88, eye: [36.8, -9.5, 25.0, 20.4], tilt: 0.10, soft: 0.50, pupil: 0.98, lash: 0.32, flick: 0.26,
        brow: [27.0, 20.5, 4.4, 0.08, 0.20], mouth: [-60.5, 28.5, 0.12, 0.30], blush: 0.50, ears: false, ..Face::lady()
    };
    b.face(&looks);
    let hair = Hair { root: 0x1d1516, tip: 0x9a5632, body: 5.0, ..Hair::default() };
    eprintln!("TRIS face {}", b.mesh.idx.len() / 3);
    b.hair(&hair, &[]);
    eprintln!("TRIS scalp {}", b.mesh.idx.len() / 3);
    mane(&mut b, &hair);
    eprintln!("TRIS mane {}", b.mesh.idx.len() / 3);
    cap(&mut b, red, ink, gold, brass);

    eprintln!("TRIS cap {}", b.mesh.idx.len() / 3);
    // ---- The coat
    let folds = b.creases(0.0056);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| ink);
    b.trousers(&pants, ink);
    b.wear_folded(&coat, 0.0112, 0.045, Some(&folds), &|_, _| red);
    eprintln!("TRIS coat+pants {}", b.mesh.idx.len() / 3);
    b.seams(&coat, red, true, &[]);
    b.elbows(&coat, red);
    for s in 0..2 {
        // A stripe down the leg.
        let (t, k, a) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let side: Vec<Vec3> = (0..=20).map(|i| { let u = i as f32 / 20.0; let p = if u < 0.5 { (t + v3(0.0, 0.05, 0.0)).lerp(k, u * 2.0) } else { k.lerp(a, (u - 0.5) * 1.4) }; p + v3(SIDE[s] * 0.2, 0.0, 0.0) }).collect();
        b.band(&pants, &side, 0.024, 0.0022, 0.0008, gold);
        // Four chevrons, points up: that is how one tells her from a band.
        let (p, q) = (b.j(FORE[s]), b.j(HAND[s]));
        for i in 0..4 {
            b.band(&coat, &hoop(p, q, 0.06 + 0.115 * i as f32, 0.075, 0.0, -0.050, 28), 0.0105, 0.0030, 0.0010, gold);
        }
    }
    // Rows of braid from loop to loop, narrower towards the waist, and a button wherever one fits.
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let (y, w) = (lerp(n.y - 0.100, h.y + 0.100, t), lerp(0.152, 0.082, t.powf(0.85)));
        let eye = |s: f32, a: f32| v3(s * (w - a.cos() * 0.0150), y + a.sin() * 0.0150, -0.3);
        let mut row: Vec<Vec3> = (0..=9).map(|j| eye(-1.0, -0.4 - j as f32 / 9.0 * 5.6)).collect();
        row.extend((0..=18).map(|j| { let u = j as f32 / 9.0 - 1.0; v3(u * (w - 0.020), y - 0.016 * (1.0 - u * u), -0.3) }));
        row.extend((0..=9).map(|j| eye(1.0, 0.4 + j as f32 / 9.0 * 5.6)));
        b.band(&coat, &row, 0.0125, 0.0044, 0.0006, gold);
        buttons(&mut b, &coat, v3(-w, y, -0.3), v3(w, y, -0.3), 3, 0.0125, brass);
    }
    eprintln!("TRIS braid {}", b.mesh.idx.len() / 3);
    // White leather over both shoulders, crossed before and behind.
    let k = b.build.shoulders;
    let mid = lerp(h.y + 0.05, n.y, 0.52);
    for x in [-1.0f32, 1.0] {
        let way = [v3(-0.150, h.y + 0.050, -0.145), v3(0.0, mid, -0.185), v3(0.112 * k, n.y - 0.062, -0.150), v3(0.134 * k, n.y - 0.002, -0.060), v3(0.136 * k, n.y + 0.010, 0.010), v3(0.132 * k, n.y - 0.004, 0.080), v3(0.110 * k, n.y - 0.055, 0.150), v3(0.0, mid + 0.010, 0.185), v3(-0.150, h.y + 0.050, 0.150)];
        let strap: Vec<Vec3> = (0..=60).map(|i| curve(&way, i as f32 / 60.0) * v3(x, 1.0, 1.0)).collect();
        b.band(&coat, &strap, 0.042, 0.0060, if x > 0.0 { 0.0052 } else { 0.0105 }, hide);
    }
    b.stud(&coat, v3(0.0, mid, -0.3), |m| {
        m.at(Vec3::Z * 0.017, Quat::IDENTITY);
        pin(m, 0.0360, brass);
        m.pop();
    });
    belt(&mut b, &coat, 0.036, 0.058, hide, None);
    b.stud(&coat, h + v3(0.0, 0.036, -0.3), |m| {
        m.with(brass);
        m.cube(v3(0.0, 0.0, 0.010), v3(0.036, 0.030, 0.004), 0.004);
        // Fourteenth floor.
        m.with(brass.tint(0.34));
        m.at(v3(0.0, 0.0, 0.0148), Quat::IDENTITY);
        m.tubes("14", 0.036, false, 0.0030, true);
        m.pop();
    });
    b.band(&coat, &ring(h, h.y - 0.018, Vec2::new(0.18, 0.15), 0.0, 1.0, 40), 0.014, 0.0040, 0.0006, gold);
    b.collar(0.078, Vec2::new(0.078, 0.080), 0.10, 0.050, red, white, Some((gold, 0.0042)));
    // The small one. Whoever sits next to Nell has seen it before.
    b.stud(&coat, v3(-0.104, n.y - 0.060, -0.25), |m| pin(m, 0.0150, brass));
    for s in 0..2 {
        epaulette(&mut b, s, gold);
    }
    eprintln!("TRIS belts+epaulettes {}", b.mesh.idx.len() / 3);
    // Two tails, lined with white, for turning round in.
    for (from, to) in [(-0.215f32, -0.010f32), (0.010, 0.215)] {
        let edge = |v0: f32, v1: f32, u: f32| Cord { mat: gold, r: 0.0050, path: (0..=12).map(|i| Vec2::new(u, lerp(v0, v1, i as f32 / 12.0))).collect(), taper: false };
        let inner = if from < 0.0 { 0.93 } else { 0.07 };
        b.skirt(&Skirt { from, to, top: 0.022, hem: 0.52, r0: Vec2::new(0.168, 0.142), r1: Vec2::new(0.245, 0.250), folds: 0.8, cols: 12, strings: 3, links: 4, wrap: false, clear: 0.0, stiff: 2.6, wind: 0.55, outside: red, inside: white, trim: Some((gold, 0.0044)), rag: 0.0, cords: vec![edge(0.06, 0.90, inner)] });
    }
    eprintln!("TRIS tails {}", b.mesh.idx.len() / 3);
    // ---- Gloves and boots, white, so that three hundred people can see the beat
    b.wear(&gloves, 0.0066, 0.010, &|_, _| white);
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        b.band(&gloves, &hoop(e, w, 0.545, 0.085, 0.0, 0.0, 24), 0.016, 0.0045, 0.0004, hide);
        b.band(&gloves, &hoop(e, w, 0.93, 0.060, 0.0, 0.0, 20), 0.0070, 0.0022, 0.0004, gold);
    }
    eprintln!("TRIS gloves {}", b.mesh.idx.len() / 3);
    b.boots(0.018, 0.94, hide, Mat::hex(0x2a2130, layer::NONE, 0.9), None);
    for s in 0..2 {
        let (q, f) = (b.j(SHIN[s]), b.j(FOOT[s]));
        let rim = f.lerp(q, 0.945);
        let mut boot = Field::default();
        b.feet(&mut boot, 0.018, 0.94);
        // Cut to a point in front, and something hangs from the point.
        let line: Vec<Vec3> = (0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; v3(rim.x + a.sin() * 0.085, rim.y - 0.012 - 0.016 * a.cos(), rim.z + a.cos() * 0.085) }).collect();
        b.band(&boot, &line, 0.014, 0.0042, 0.0068, gold);
        let (p, _) = project(&boot, rim + v3(0.0, 0.0, -0.10));
        let p = p + v3(0.0, -0.004, -0.014);
        let mut t = Builder::new();
        tassel(&mut t, p, Vec3::NEG_Y, 0.070, 0.0130, gold);
        swinging(&mut b, t, SHIN[s], p, p - Vec3::Y * 0.05, 0.8, 0.8);
    }
    b
}
