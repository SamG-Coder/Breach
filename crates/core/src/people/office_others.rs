//! The rest of the house: the caretaker, Accounts, Claims, Legal, and the noodle bar across the road.

use super::office::strand;
use super::office_things as things;
use super::office_wear::*;
use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

// ---------------------------------------------------------------- Halvard

/// The face of Halvard Lindqvist. There is an enemy who wears it, five metres up, so it is made here
/// for both of them: whoever knows one of them has to know the other.
pub fn halvard_face() -> Face {
    Face {
        iris: [0x2a5470, 0x9fd0e4], line: 0x4c4540, skin: 0xe9b594, lips: 0xc07a68, jaw: 1.08, chin: 0.99, nose: 1.34, tip: -56.5, eye: [34.4, -10.5, 18.4, 9.8], tilt: -0.07, soft: 0.80, pupil: 1.18, lash: 0.36, flick: 0.10,
        brow: [17.6, 21.0, 8.4, -0.09, 0.21], mouth: [-78.5, 14.0, 0.10, 0.0], blush: 0.26, age: 2.0, ..Face::default()
    }
}
/// White, and there is still a lot of it.
pub fn halvard_hair() -> Hair {
    Hair { root: 0xb4b2b6, tip: 0xfaf8f4, body: 6.0, recede: 6.0, ..Hair::default() }
}
/// His beard, his moustache and the ends of his brows. `face` is what [`Body::face`] gave back for
/// [`halvard_face`], `len` how far the beard hangs below the chin, in millimetres: 62 by day.
///
/// It is one soft mass from ear to ear, with broad strands laid over it that run out into points.
pub fn halvard_beard(b: &mut Body, face: &Field, len: f32) {
    const COLS: usize = 32;
    const ON: usize = 5;
    const ROWS: usize = ON + 8;
    let (looks, hair) = (halvard_face(), halvard_hair());
    let (c, hs) = (b.head(), b.build.head);
    let m = looks.mouth[0];
    // Half a face, from the middle outwards: where it begins, and the edge of the jaw below;
    // millimetres to the side and up.
    let top = [(0.0f32, m - 8.0), (10.0, m - 7.5), (18.0, m - 2.0), (25.0, m + 13.0), (39.0, m + 25.0), (54.0, m + 40.0), (66.0, m + 58.0), (70.5, m + 76.0)].map(|q| v3(q.0, q.1, 0.0));
    let low = [(0.0f32, -106.0f32), (13.0, -106.0), (26.0, -102.0), (39.0, -93.0), (52.0, -79.0), (62.0, -60.0), (69.0, -38.0), (72.0, -14.0)].map(|q| v3(q.0, q.1, 0.0));
    let half: Vec<[(Vec3, Vec3); ROWS + 1]> = (0..=COLS)
        .map(|i| {
            let u = i as f32 / COLS as f32;
            let (t, l) = (curve(&top, u) * 0.001, curve(&low, u) * 0.001);
            let mut edge = (Vec3::ZERO, Vec3::NEG_Z);
            std::array::from_fn(|j| {
                if j <= ON {
                    // As thin as the skin where it begins, then quickly thick.
                    let q = j as f32 / ON as f32;
                    let p = t.lerp(l, q);
                    let (p, n) = if j < 2 { skin_at(&looks, p.x.max(1e-4), p.y) } else { let (p, n) = project(face, c + v3(p.x, p.y, -front(p.x * 1000.0, p.y * 1000.0) * 0.001) * hs); ((p - c) / hs, n) };
                    edge = (p + n * (0.0004 + smoothstep(0.0, 0.62, q) * lerp(0.0165, 0.0085, u)), n);
                    edge
                } else {
                    let s = (j - ON) as f32 / (ROWS - ON) as f32;
                    let long = len * 0.001 * lerp(1.0, 0.10, smoothstep(0.04, 0.80, u));
                    let (e, n) = edge;
                    let p = e + v3(-e.x * 0.26 * s * s, -long * s, (0.013 * s * s - 0.0070 * (s * PI).sin()) * (1.0 - u)) - n * v3(1.0, 0.0, 1.0) * 0.0120 * s.powi(3);
                    (p, (n * v3(1.0, 0.0, 1.0)).normalize_or(n))
                }
            })
        })
        .collect();
    // `x` runs from one ear (-1) to the other, `v` down from where it begins (0) to its lower edge (1).
    let at = |x: f32, v: f32| {
        let (f, g) = (x.abs().min(1.0) * COLS as f32, v.clamp(0.0, 1.0) * ROWS as f32);
        let (i, j) = ((f as usize).min(COLS - 1), (g as usize).min(ROWS - 1));
        let mix = |k: usize| { let (a, b) = (half[k][j], half[k][j + 1]); (a.0.lerp(b.0, g - j as f32), a.1.lerp(b.1, g - j as f32)) };
        let (a, b) = (mix(i), mix(i + 1));
        let (p, n) = (a.0.lerp(b.0, f - i as f32), a.1.lerp(b.1, f - i as f32).normalize_or(Vec3::NEG_Z));
        let side = v3(x.signum(), 1.0, 1.0);
        (p * side, n * side)
    };
    let mut k = Builder::new();
    on_head(b, &mut k);
    for (inner, tone) in [(false, 0.30f32), (true, 0.0)] {
        k.with(hair.mat(tone));
        k.ao = if inner { 0.5 } else { 1.0 };
        let net: Vec<Vec<Vec3>> = (if inner { ON - 1 } else { 0 }..=ROWS).map(|j| (0..=COLS * 2).map(|i| { let (p, n) = at(i as f32 / COLS as f32 - 1.0, j as f32 / ROWS as f32); if inner { p - n * 0.0105 * (1.0 - ((j - ON.min(j)) as f32 / (ROWS - ON) as f32).powi(4)) } else { p } }).collect()).collect();
        grid(&mut k, &net, &|p| { let o = (p - v3(0.0, -0.060, -0.010)) * v3(1.0, 0.3, 1.0); if inner { -o } else { o } });
    }
    k.ao = 1.0;
    // From below upwards, like tiles: each row hides where the one under it begins.
    for (row, (n, v0, v1, w)) in [(11usize, 0.34f32, 1.16f32, 9.5f32), (12, 0.20, 0.94, 10.0), (13, 0.09, 0.72, 9.0), (12, 0.02, 0.46, 7.0)].into_iter().enumerate() {
        for i in 0..n {
            let j = |q: u32| hash01(i as i32, row as i32, q) * 2.0 - 1.0;
            let x0 = ((i as f32 + 0.5 + 0.22 * j(1)) / n as f32 * 2.0 - 1.0) * 0.97;
            // They lean towards the middle on their way down.
            let x1 = x0 * lerp(0.86, 0.72, v1) + 0.030 * j(2);
            let end = v1 + 0.075 * j(3) - 0.10 * x0.abs();
            let line: Vec<Vec3> = (0..=12)
                .map(|q| {
                    let t = q as f32 / 12.0;
                    let v = lerp(v0, end, t);
                    let (p, o) = at(lerp(x0, x1, t * t), v);
                    p + o * (0.0010 + 0.0034 * (t * PI).sin()) - Vec3::Y * (v - 1.0).max(0.0) * len * 0.0009
                })
                .collect();
            let w = w * 0.001 * (1.0 + 0.16 * j(4)) * lerp(1.0, 0.70, x0.abs());
            let thick: Vec<f32> = (0..=12).map(|q| { let t = q as f32 / 12.0; w * lerp(0.30, 1.0, smoothstep(0.0, 0.34, t)) * (1.0 - t.powf(2.1)).max(0.012) }).collect();
            k.with(hair.mat(0.50 + 0.22 * j(5) + 0.10 * row as f32));
            k.tube(&line, &thick, 7, 0.40, at(x0, v0).1, false);
        }
    }
    for x in [-1.0f32, 1.0] {
        // The ends of his brows need a comb of their own.
        for (px, py, dx, dy, l) in [(47.0f32, 7.6f32, 0.92f32, -0.02f32, 11.0f32), (51.5, 5.4, 0.86, -0.36, 9.0)] {
            let (p, n) = skin_at(&looks, x * px * 0.001, py * 0.001);
            k.with(hair.mat(0.95));
            k.tuft(p + n * 0.0008, v3(x * dx, dy, -0.10), n, l * 0.001, 0.0026, 0.16);
        }
    }
    // No ring of light on it: that belongs to the head.
    k.mesh.verts.iter_mut().for_each(|v| v.uv = [0.0; 2]);
    k.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, k);
    b.mesh.pen(from, 0.75);
    b.moustache(&hair, &looks, face, 45.0, 12.5, 24.0);
}

/// The caretaker of the evening: a blue overall with more pockets than he has things, a checked shirt,
/// a flat cap, a torch and the keys to everything. He has never been seen to hurry.
pub(crate) fn halvard() -> Body {
    let mut b = Body::new(Build { leg: 0.98, torso: 1.00, arm: 1.02, shoulders: 1.02, hips: 1.05, head: 1.22, low: 0.0, bulk: 1.06, scale: 0.98 });
    b.coarse *= 1.18;
    let (blue, brick, milk) = (cloth(0x5b7698), cloth(0xa84c40), cloth(0xf0e4cc));
    let thread = cloth(0xc3cfdf);
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let mut shirt = top(&b, &Top { g: 0.013, female: 0.0, sleeve: 0.66, cuff: 0.014, bare: false });
    square(&b, &mut shirt, 0.58);
    let belly = |f: &mut Field, g: f32| {
        f.ball(SPINE, h + v3(0.0, 0.130, -0.045), v3(0.140, 0.140, 0.098) + g, 0.07);
    };
    belly(&mut shirt, 0.004);
    let uncut = shirt.clone();
    shirt.push(Solid::Limb { a: v3(0.0, n.y - 0.105, -0.155), b: v3(0.0, n.y + 0.040, -0.052), ra: 0.010, rb: 0.072 }, CHEST, 0.004, true);
    let mut vest = Field::default();
    vest.limb(CHEST, n + v3(0.0, -0.006, 0.002), n + v3(0.0, -0.130, -0.034), 0.063, 0.070, 0.02);
    // Trousers and bib are one piece of cloth: all of it below the waist, above it only the front.
    let mut overall = legs(&b, 0.022);
    b.torso(&mut overall, 0.023, 0.0);
    belly(&mut overall, 0.014);
    let (waist, bib) = (h.y + 0.120, c.y + 0.118);
    overall.carve_block(v3(0.0, waist + 0.50, 0.490), v3(0.50, 0.50, 0.50), Quat::IDENTITY, 0.004);
    for x in [-1.0f32, 1.0] {
        overall.carve_block(v3(x * 0.515, waist + 0.51, -0.20), v3(0.40, 0.50, 0.40), Quat::from_rotation_z(-x * 0.10), 0.004);
    }
    overall.carve_block(v3(0.0, bib + 0.30, 0.0), v3(0.5, 0.30, 0.5), Quat::IDENTITY, 0.004);
    let fore = arms(&b, 1.50);
    for f in [&shirt, &overall] {
        b.occlude(f);
    }

    let looks = halvard_face();
    let face = b.face(&looks);
    let hair = halvard_hair();
    // What the cap leaves of it, down into the beard.
    let mut locks = pointed(back(13, [94.0, 266.0], 8.0, -80.0, 93.0, 14.0, 7.0)).into_iter().map(|k| k.flip(5.0)).collect::<Vec<_>>();
    locks.extend(pointed(back(9, [104.0, 256.0], 16.0, -58.0, 100.0, 15.0, 9.0)).into_iter().map(|k| k.split(2, 14.0).flip(8.0)));
    locks.extend(pointed(both(&[lock([62.0, 22.0], [75.0, -52.0, 26.0], 12.0, 8.0).split(2, 9.0), lock([76.0, 20.0], [84.0, -46.0, 8.0], 13.0, 9.0).split(2, 12.0).flip(4.0), lock([92.0, 18.0], [92.0, -40.0, -14.0], 14.0, 10.0).split(2, 14.0).flip(7.0)])));
    b.hair(&hair, &locks);
    halvard_beard(&mut b, &face, 62.0);
    flat_cap(&mut b, cloth(0x7c7468));
    let mut m = Builder::new();
    on_head(&b, &mut m);
    // The pencil has been there since he wrote things.
    things::pencil(&mut m, v3(0.0805, 0.0040, -0.066), v3(0.0900, 0.0150, 0.034), 0.0040, 0xb8463a);
    m.pop();
    b.attach(HEAD, m);

    let folds = b.creases(0.0068);
    b.wear_folded(&shirt, 0.0128, 0.045, Some(&folds), &|_, _| brick);
    checked(&mut b, &shirt, 0.56, h.y + 0.10, brick.tint(0.42), milk);
    b.wear(&vest, 0.0090, 0.02, &|_, _| milk);
    b.band(&vest, &ring(n, n.y - 0.018, Vec2::splat(0.080), 0.0, 1.0, 26), 0.0130, 0.0036, 0.0006, milk.tint(0.88));
    b.elbows(&shirt, brick);
    b.turned(&shirt, 0.530, 0.050, brick.tint(1.16));
    b.wear(&fore, 0.0115, 0.03, &|_, _| skin(looks.skin));
    b.flaps(&uncut, Vec2::new(0.066, 0.066), 0.034, 0.036, 0.058, 0.62, brick.tint(1.22));
    button(&mut b, &uncut, v3(0.0, lerp(n.y - 0.105, bib, 0.45), -0.4), 0.0072, plain(0xe8dcc4, 0.5));
    b.wear_folded(&overall, 0.0128, 0.045, Some(&folds), &|p, _| if p.y < 0.56 && p.y > 0.44 && p.z < 0.0 { blue.tint(1.20) } else { blue });
    b.trousers(&overall, blue);
    let line = |b: &mut Body, p: &[Vec3]| b.band(&overall, p, 0.0036, 0.0011, 0.0004, thread);
    let run = |p: Vec3, q: Vec3, k: usize| -> Vec<Vec3> { (0..=k).map(|i| p.lerp(q, i as f32 / k as f32)).collect() };
    for x in [-1.0f32, 1.0] {
        line(&mut b, &run(v3(x * 0.086, bib - 0.014, -0.4), v3(x * 0.097, waist + 0.016, -0.4), 10));
        line(&mut b, &run(v3(x * 0.077, bib - 0.014, -0.4), v3(x * 0.088, waist + 0.016, -0.4), 10));
        // Slanting pockets, where the big hands go.
        line(&mut b, &run(v3(x * 0.080, h.y + 0.058, -0.4), v3(x * 0.142, h.y - 0.022, -0.4), 7));
        line(&mut b, &run(v3(x * 0.071, h.y + 0.054, -0.4), v3(x * 0.133, h.y - 0.030, -0.4), 7));
    }
    line(&mut b, &run(v3(-0.086, bib - 0.014, -0.4), v3(0.086, bib - 0.014, -0.4), 12));
    line(&mut b, &ring(h, waist - 0.014, Vec2::new(0.19, 0.17), 0.0, 1.0, 44));
    // Braces, crossed behind, on brass buttons.
    for x in [-1.0f32, 1.0] {
        let way = [v3(x * 0.076, bib - 0.030, -0.3), v3(x * 0.086, n.y - 0.080, -0.18), v3(x * 0.094, n.y - 0.004, -0.030), v3(x * 0.092, n.y - 0.010, 0.050), v3(x * 0.062, n.y - 0.110, 0.20), v3(x * 0.006, c.y + 0.030, 0.30), v3(-x * 0.062, waist - 0.016, 0.30)];
        let mut under = shirt.clone();
        under.prims.extend(overall.prims.iter().filter(|p| !p.cut && p.bone == HIPS));
        let strap: Vec<Vec3> = (0..=36).map(|i| curve(&way, i as f32 / 36.0)).collect();
        b.band(&under, &strap, 0.0300, 0.0034, 0.0044, blue.tint(0.86));
        b.stud(&overall, v3(x * 0.076, bib - 0.024, -0.4), |k| {
            k.with(brass());
            k.cube(v3(0.0, 0.012, 0.0065), v3(0.0175, 0.0024, 0.0020), 0.001);
            for q in [-1.0f32, 1.0] {
                k.cube(v3(q * 0.0160, 0.002, 0.0065), v3(0.0022, 0.0110, 0.0020), 0.001);
            }
            k.at(v3(0.0, -0.004, 0.0060), Quat::from_rotation_x(PI * 0.5));
            k.lathe(&[(0.0, 0.0046), (0.0070, 0.0042), (0.0092, 0.0)], 16, false);
            k.pop();
        });
    }
    // On the bib: a pocket with a flap, a folding rule, and a thing for tightening things.
    b.stud(&overall, v3(0.0, c.y + 0.030, -0.4), |k| {
        k.with(plain(0xf0c24a, 0.5));
        k.cube(v3(-0.030, 0.030, 0.0060), v3(0.0082, 0.0360, 0.0036), 0.001);
        k.with(plain(0x2c2a2a, 0.5));
        for i in 0..5 {
            k.cube(v3(-0.030, 0.050 + 0.0040 * i as f32, 0.0098), v3(0.0082, 0.0004, 0.0002), 0.0);
        }
        k.with(plain(0xc9382e, 0.35));
        k.cylinder(v3(0.030, 0.034, 0.0070), v3(0.031, 0.064, 0.0080), 0.0062, 0.0070, 8, true);
        k.with(chrome());
        k.cylinder(v3(0.0295, 0.000, 0.0066), v3(0.030, 0.036, 0.0070), 0.0026, 0.0026, 6, true);
        k.with(blue.tint(0.92));
        k.cube(v3(0.0, 0.0, 0.0050), v3(0.054, 0.040, 0.0052), 0.003);
        k.with(blue.tint(1.10));
        k.cube(v3(0.004, 0.034, 0.0098), v3(0.024, 0.0120, 0.0026), 0.002);
        k.with(thread);
        k.cube(v3(0.0, -0.0345, 0.0103), v3(0.049, 0.0008, 0.0003), 0.0);
        k.with(brass());
        k.at(v3(0.004, 0.0275, 0.0122), Quat::from_rotation_x(PI * 0.5));
        k.lathe(&[(0.0, 0.0028), (0.0044, 0.0022), (0.0056, 0.0)], 12, false);
        k.pop();
    });
    for s in 0..2 {
        // On the thighs: bags with bellows.
        let q = b.j(THIGH[s]).lerp(b.j(SHIN[s]), 0.46);
        b.stud(&overall, q + v3(SIDE[s] * 0.2, 0.0, -0.030), |k| {
            k.with(blue.tint(0.92));
            k.cube(v3(0.0, 0.0, 0.0060), v3(0.043, 0.056, 0.0070), 0.004);
            k.with(blue.tint(1.10));
            k.cube(v3(0.0, 0.045, 0.0095), v3(0.046, 0.0180, 0.0060), 0.003);
            k.with(brass());
            k.at(v3(0.0, 0.034, 0.0156), Quat::from_rotation_x(PI * 0.5));
            k.lathe(&[(0.0, 0.0028), (0.0044, 0.0022), (0.0056, 0.0)], 12, false);
            k.pop();
        });
    }
    let mut hip = overall.clone();
    hip.prims.retain(|p| p.cut || p.bone == HIPS || p.bone == SPINE);
    let hide = leather(0x5c3d28);
    b.band(&hip, &ring(h, h.y + 0.080, Vec2::new(0.22, 0.20), 0.0, 1.0, 44), 0.044, 0.0060, 0.0090, hide);
    b.buckle(&hip, h + v3(0.0, 0.080, -0.26), 0.023, 0.026, 0.0180, brass());
    // On his right the torch, head down in its loop; on his left a ring with every key of the house.
    b.stud(&hip, h + v3(0.26, 0.076, -0.020), |k| {
        // Both hang over the hip, and lean away from it.
        k.at(v3(0.0, -0.030, 0.050), Quat::from_rotation_x(PI - 0.42));
        things::torch(k, false);
        k.with(hide.tint(1.2));
        for y in [-0.040f32, 0.020] {
            let r: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; v3(a.sin() * 0.0215, y, a.cos() * 0.0215) }).collect();
            k.tube(&r, &[0.0046; 19], 6, 0.5, Vec3::Y, false);
        }
        k.pop();
        k.with(hide.tint(1.2));
        k.cube(v3(0.0, -0.012, 0.0190), v3(0.0130, 0.0300, 0.0040), 0.002);
    });
    b.stud(&hip, h + v3(-0.26, 0.070, -0.040), |k| {
        k.at(v3(0.0, 0.0, 0.0090), Quat::from_rotation_x(-0.42));
        things::keys(k);
        k.pop();
    });
    // Hands one would like to be handed a cup of tea by.
    let own = b.build.bulk;
    b.build.bulk = own * 1.26;
    hands_from(&mut b, looks.skin, 0.36, 0.86);
    b.build.bulk = own;
    turnups(&mut b, &overall, blue.tint(1.45), 0.150, 0.036);
    shoes(&mut b, &Shoe { g: 0.0170, top: 0.170, sole: [0.024, 0.034], upper: leather(0x5a4030), under: plain(0x221c18, 0.9), cap: Some(leather(0x46301f)), laces: Some(cloth(0xc9a870)), welt: Some(cloth(0xb8925a)) });
    b
}

/// Rings and lines on a shirt, broad dark ones and fine pale ones between them: sleeves down to `upto`,
/// the trunk down to the height `foot`.
fn checked(b: &mut Body, f: &Field, upto: f32, foot: f32, dark: Mat, pale: Mat) {
    const STEP: f32 = 0.0225;
    let kind = |i: usize, broad: f32| if i.is_multiple_of(2) { (broad, dark) } else { (0.0036, pale) };
    let n = b.j(NECK);
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        let (l0, l1) = (a.distance(e), e.distance(w));
        let long = l0 + l1 * upto;
        for i in 0..((long - 0.052) / STEP) as usize {
            let d = 0.052 + STEP * i as f32;
            let ring = if d < l0 { around(a, e, d / l0, 0.085, 22) } else { around(e, w, (d - l0) / l1, 0.075, 22) };
            let (wide, m) = kind(i, 0.0150);
            b.band(f, &ring, wide, 0.0010, 0.0004, m);
        }
        let x = (e - a).normalize().cross(Vec3::Z).normalize();
        for k in 0..10 {
            let q = k as f32 / 10.0 * TAU;
            let o = (x * q.cos() + Vec3::Z * q.sin()) * 0.085;
            let line: Vec<Vec3> = (0..=16).map(|i| { let d = lerp(0.050, long - 0.012, i as f32 / 16.0); if d < l0 { a.lerp(e, d / l0) + o } else { e.lerp(w, (d - l0) / l1) + o } }).collect();
            let (wide, m) = kind(k, 0.0135);
            b.band(f, &line, wide, 0.0010, 0.0004, m);
        }
    }
    // Rows from side to side, in front and behind.
    let rows = ((n.y - 0.072 - foot) / STEP) as usize;
    for (z, d) in [(-0.4f32, Vec3::Z), (0.4, Vec3::NEG_Z)] {
        for i in 0..rows {
            let row: Vec<Vec3> = (0..=18).map(|k| meet(f, v3(lerp(-0.150, 0.150, k as f32 / 18.0), n.y - 0.072 - STEP * i as f32, z), d)).collect();
            let (wide, m) = kind(i, 0.0150);
            b.band(f, &row, wide, 0.0010, 0.0004, m);
        }
    }
    // And lines that go up in front, over the shoulder and down again.
    let mid = n.y - 0.170;
    for i in 0..13 {
        let x = -0.135 + STEP * i as f32;
        let line: Vec<Vec3> = (0..=28).map(|k| { let a = lerp(-0.62, PI + 0.62, k as f32 / 28.0); let o = v3(0.0, a.sin(), -a.cos()); meet(f, v3(x, mid, 0.0) + o * 0.34, -o) }).collect();
        let (wide, m) = kind(i, 0.0135);
        b.band(f, &line, wide, 0.0010, 0.0004, m);
    }
}

/// A flat cap: a cushion of tweed that has been sat on, pulled forward and sewn to a small peak.
fn flat_cap(b: &mut Body, m: Mat) {
    let mut k = Builder::new();
    on_head(b, &mut k);
    let hem = |a: f32| { let az = wrap_angle(a).to_degrees(); over(az, lerp(0.0, 21.0, smoothstep(150.0, 30.0, az.abs())), lerp(13.5, 4.5, smoothstep(76.0, 38.0, az.abs()))) };
    // For every angle from the front: the band, over the edge of the cushion, across its top.
    let line = |a: f32, t: f32| {
        let (s, c) = a.sin_cos();
        let fr = 0.5 + 0.5 * c;
        let wide = v3(s * 0.1060, lerp(0.047, 0.050, fr), 0.012 - c * lerp(0.1130, 0.1320, fr));
        let edge = v3(s * 0.1020, lerp(0.082, 0.062, fr), 0.012 - c * lerp(0.1080, 0.1270, fr));
        let up = v3(s * 0.0640, lerp(0.108, 0.094, fr), 0.012 - c * lerp(0.0660, 0.0780, fr));
        curve(&[hem(a), wide, edge, up, v3(0.0, 0.1120, 0.010)], t)
    };
    let sag = |a: f32, t: f32| 0.0022 * ((a * 7.0 + 1.0).sin() * 0.6 + (a * 11.0).sin() * 0.4) * smoothstep(0.05, 0.3, t) * smoothstep(1.0, 0.6, t);
    let net: Vec<Vec<Vec3>> = (0..=16).map(|j| (0..=60).map(|i| { let (a, t) = (i as f32 / 60.0 * TAU, j as f32 / 16.0); let p = line(a, t); p + (p - v3(0.0, 0.05, 0.012)).normalize() * sag(a, t) }).collect()).collect();
    k.with(m);
    grid(&mut k, &net, &|p| p - v3(0.0, 0.040, 0.010));
    k.with(m.tint(0.42));
    for a in [0.62f32, -0.62, 1.75, -1.75, PI] {
        let seam: Vec<Vec3> = (0..=14).map(|j| { let t = 0.10 + 0.88 * j as f32 / 14.0; let p = line(a, t); p + (p - v3(0.0, 0.05, 0.012)).normalize() * (sag(a, t) + 0.0004) }).collect();
        k.tube(&seam, &[0.0011; 15], 4, 1.0, Vec3::Y, true);
    }
    // Its lining, for whoever is shorter than he is.
    k.with(m.tint(0.30));
    let lining: Vec<Vec<Vec3>> = [0.0f32, 0.5, 1.0].iter().map(|q| (0..=60).map(|i| { let p = hem(i as f32 / 60.0 * TAU); p.lerp(v3(p.x * 0.80, p.y + 0.020, p.z * 0.80), *q) }).collect()).collect();
    grid(&mut k, &lining, &|p| v3(-p.x, -0.05, -p.z));
    k.with(m.tint(0.62));
    let band: Vec<Vec3> = (0..=60).map(|i| hem(i as f32 / 60.0 * TAU)).collect();
    k.tube(&band, &[0.0034; 61], 6, 1.0, Vec3::Y, false);
    // The peak: stiff, short, bent down at the sides.
    for (lift, c, up) in [(0.0f32, m.tint(0.90), 1.0f32), (-0.0042, m.tint(0.42), -1.0)] {
        k.with(c);
        let net: Vec<Vec<Vec3>> = (0..=6)
            .map(|j| {
                (0..=24)
                    .map(|i| {
                        let (u, v) = (i as f32 / 12.0 - 1.0, j as f32 / 6.0);
                        let p = hem(u * 1.02) + v3(0.0, 0.004, 0.0);
                        let out = 0.050 * (1.0 - u.abs().powf(2.8));
                        p + v3(u * 0.003 * v, -0.0120 * v * v - 0.0150 * u * u * v + lift, -out * v)
                    })
                    .collect()
            })
            .collect();
        grid(&mut k, &net, &|_| Vec3::Y * up);
    }
    k.with(m.tint(0.62));
    let rim: Vec<Vec3> = (0..=24).map(|i| { let u = i as f32 / 12.0 - 1.0; hem(u * 1.02) + v3(u * 0.003, -0.0080 - 0.0150 * u * u - 0.0021, -0.050 * (1.0 - u.abs().powf(2.8))) }).collect();
    k.tube(&rim, &[0.0026; 25], 6, 1.0, Vec3::Y, true);
    k.with(m.tint(0.80));
    k.at(v3(0.0, 0.1115, 0.010), Quat::IDENTITY);
    k.lathe(&[(0.0, 0.0050), (0.0060, 0.0038), (0.0085, 0.0)], 14, false);
    k.pop();
    k.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, k);
    b.mesh.pen(from, 0.9);
}

// ---------------------------------------------------------------- Accounts, Claims, Legal

/// From Accounts. The silver is real, the plum is deliberate, and the figures are correct.
pub(crate) fn gwen() -> Body {
    let mut b = Body::new(Build { leg: 1.10, torso: 0.92, arm: 0.95, shoulders: 0.82, hips: 1.00, head: 1.24, low: 0.006, bulk: 0.80, scale: 0.94 });
    b.coarse *= 1.15;
    let female = 0.95;
    let (plum, silk, sheer) = (cloth(0x7a3355), cloth(0xf6e6dc), cloth(0x56444c));
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let mut blouse = top(&b, &Top { g: 0.010, female, sleeve: 0.0, cuff: 0.0, bare: true });
    inlay(&b, &mut blouse, 0.092);
    let mut coat = top(&b, &Top { g: 0.021, female, sleeve: 0.98, cuff: 0.012, bare: false });
    for s in 0..2 {
        // Shoulders one can hang a department on.
        coat.ball(CLAV[s], b.j(ARM[s]) + v3(SIDE[s] * 0.004, 0.018, 0.0), v3(0.052, 0.036, 0.052), 0.03);
    }
    square(&b, &mut coat, 0.90);
    let whole = coat.clone();
    let foot = h.y + 0.128;
    coat.push(Solid::Limb { a: v3(0.0, foot, -0.180), b: v3(0.0, n.y + 0.034, -0.060), ra: 0.010, rb: 0.076 }, CHEST, 0.004, true);
    let hose = legs(&b, -0.006);
    for f in [&blouse, &hose, &coat] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x39305e, 0x9c94cc], line: 0x2e2430, skin: 0xf3cfb8, lips: 0xb8345a, jaw: 0.97, chin: 0.92, nose: 0.82, tip: -49.5, grace: 1.0, eye: [35.0, -11.5, 20.5, 12.0], tilt: 0.15, soft: 0.34, pupil: 1.06, lash: 0.42, flick: 0.36,
        brow: [20.8, 20.0, 2.9, 0.07, 0.20], mouth: [-67.5, 13.5, 0.06, 1.0], blush: 0.32, age: 0.54, ..Face::lady()
    };
    b.face(&looks);
    // Cut to one line all round, a little longer in front, and it knows what it is worth.
    let hair = Hair { root: 0x8c8c94, tip: 0xf0efec, full: 18.0, body: 6.0, part: 30.0, ..Hair::default() };
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| Lock { hold: 0.80, ..lock(root, tip, w, puff).bend(bend) };
    let mut locks = vec![];
    for (layer, (el, y, r, w, puff)) in [(26.0f32, -79.0f32, 90.0f32, 14.0f32, 14.0f32), (64.0, -77.0, 98.0, 16.5, 21.0)].into_iter().enumerate() {
        for i in 0..18 {
            let az = 62.0 + 236.0 * (i as f32 + 0.5 * layer as f32) / 17.5;
            let d = v3(az.to_radians().sin(), 0.0, az.to_radians().cos());
            // Longer the further it comes to the front, and turned in under the jaw.
            let long = 15.0 * smoothstep(125.0, 60.0, wrap_angle(az.to_radians()).abs().to_degrees());
            locks.push(l([lerp(az, 180.0, 0.14), el], [d.x * r * 0.86, y - long, d.z * r - 11.0], w, puff, 1.5 * d.x).flip(-5.0));
        }
    }
    for x in [-1.0f32, 1.0] {
        // Beside the cheeks.
        locks.push(l([x * 55.0, 62.0], [x * 69.0, -93.0, 47.0], 13.0, 19.0, x * -6.0).flip(-4.0));
        locks.push(l([x * 60.0, 64.0], [x * 76.0, -94.0, 34.0], 14.0, 21.0, x * -5.0).flip(-4.0));
    }
    // Swept across from the parting in one go; what lies on top reaches furthest.
    for (x, y, w, up) in [(12.0f32, 29.0f32, 13.0f32, 17.0f32), (0.0, 26.0, 15.0, 17.5), (-13.0, 22.0, 16.0, 18.0), (-26.0, 16.0, 16.5, 18.5), (-38.0, 8.0, 16.5, 19.0), (-49.0, -3.0, 16.0, 19.5), (-58.0, -17.0, 15.0, 20.0), (-66.0, -36.0, 13.0, 20.5), (38.0, 24.0, 13.0, 17.0), (48.0, 12.0, 14.0, 18.0), (57.0, -4.0, 14.0, 19.0), (65.0, -28.0, 13.0, 20.0)] {
        let far = x - 28.0;
        locks.push(l([30.0 + far * 0.10, 70.0], [x, y, front(x, y) + 8.0 + 0.05 * far.abs()], w, up, -far * 0.17));
    }
    // Earrings that arrive a moment after she does.
    for s in 0..2 {
        let ear = b.head() + v3(SIDE[s] * 0.0815, -0.0470, 0.0100) * b.build.head;
        let mut m = Builder::new();
        m.at(ear, Quat::from_rotation_y(SIDE[s] * 0.35));
        m.with(brass());
        m.at(Vec3::Y * 0.002, Quat::from_rotation_z(-SIDE[s] * PI * 0.5));
        m.lathe(&[(0.0, 0.0036), (0.0052, 0.0030), (0.0068, 0.0)], 14, false);
        m.pop();
        let hoop: Vec<Vec3> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; v3(0.0, -0.0300 + a.cos() * 0.0265, a.sin() * 0.0265) }).collect();
        m.tube(&hoop, &(0..=30).map(|i| 0.0026 + 0.0026 * (0.5 - 0.5 * (i as f32 / 30.0 * TAU).cos())).collect::<Vec<_>>(), 8, 1.0, Vec3::X, false);
        m.with(plain(0x9c4a8c, 0.2));
        m.at(v3(0.0, -0.0300, 0.0), Quat::IDENTITY);
        m.blob(2, |d| d * v3(0.0064, 0.0110, 0.0080));
        m.pop();
        m.pop();
        hung(&mut b, m, ear, 0.048);
    }

    let folds = b.creases(0.0048);
    b.wear(&hose, 0.0135, 0.04, &|_, _| sheer);
    b.wear_folded(&blouse, 0.0122, 0.04, Some(&folds), &|_, _| silk);
    b.wear_folded(&coat, 0.0110, 0.045, Some(&folds), &|_, _| plum);
    b.seams(&coat, plum, true, &[]);
    b.elbows(&coat, plum);
    b.darts(&coat, plum, (n.y - 0.160, h.y + 0.010), (0.106, 0.070));
    openings(&mut b, 0.90, 0.024, [0.0480, 0.0500], plum, 0);
    b.flaps(&coat, Vec2::new(0.066, 0.066), 0.026, 0.036, 0.040, 0.98, plum);
    lapels(&mut b, &whole, foot, 0.080, plum.tint(1.38));
    button(&mut b, &whole, v3(0.0, foot - 0.014, -0.4), 0.0125, brass());
    for x in [-1.0f32, 1.0] {
        b.stud(&whole, v3(x * 0.088, h.y + 0.036, -0.3), |k| {
            k.at(Vec3::ZERO, Quat::from_rotation_z(-x * 0.16));
            k.with(plum.tint(0.62));
            k.cube(Vec3::Z * 0.0014, v3(0.031, 0.0070, 0.0024), 0.001);
            k.pop();
        });
    }
    // Silk at the throat, tied as if it had been easy.
    b.wound(0.050, 0.0135, 0.004, silk);
    b.bow(&blouse, v3(0.004, n.y - 0.060, -0.2), 0.050, silk);
    b.stud(&whole, v3(0.104, n.y - 0.112, -0.3), |k| {
        // Her brooch is an abacus, and every bead of it moves.
        k.with(brass());
        for y in [-1.0f32, 1.0] {
            k.cube(v3(0.0, y * 0.0100, 0.0080), v3(0.0160, 0.0014, 0.0016), 0.0006);
        }
        for x in [-1.0f32, 1.0] {
            k.cube(v3(x * 0.0150, 0.0, 0.0080), v3(0.0014, 0.0110, 0.0016), 0.0006);
        }
        for i in 0..4 {
            let x = -0.0087 + 0.0058 * i as f32;
            k.with(brass());
            k.cylinder(v3(x, -0.0095, 0.0080), v3(x, 0.0095, 0.0080), 0.0006, 0.0006, 5, false);
            for (y, c) in [([0.0048f32, -0.0052, 0.0048, 0.0010][i], 0xfff4e4u32), ([-0.0044, 0.0040, -0.0010, -0.0050][i], 0xe8a8c8)] {
                k.with(plain(c, 0.3));
                k.at(v3(x, y, 0.0080), Quat::IDENTITY);
                k.blob(1, |d| d * v3(0.0026, 0.0021, 0.0026));
                k.pop();
            }
        }
    });
    let dark = plum.tint(0.42);
    skirt_with(&mut b, 0.512, 1.488, h.y - 0.128, 0.012, 0.010, plum, Some((plum.tint(0.60), 0.0028)), Cord::folds(dark, 0.0024, 4));
    // A skirt one can only take small steps in. She takes them quickly.
    let k = b.build.hips;
    b.skirt(&Skirt {
        from: 0.0, to: 1.0, top: 0.026, hem: 0.455, r0: Vec2::new(0.146 * k, 0.116 * k), r1: Vec2::new(0.150 * k, 0.122 * k), folds: 0.10, cols: 34, strings: 12, links: 4, wrap: true, clear: 0.0, stiff: 7.0, wind: 0.12,
        outside: plum.tint(0.94), inside: plum.tint(0.4), trim: Some((plum.tint(0.60), 0.0026)), rag: 0.0,
        cords: vec![Cord { mat: dark, r: 0.0018, path: (0..=16).map(|i| Vec2::new(0.25, lerp(0.10, 0.99, i as f32 / 16.0))).collect(), taper: false }, Cord { mat: dark, r: 0.0018, path: (0..=16).map(|i| Vec2::new(0.75, lerp(0.10, 0.99, i as f32 / 16.0))).collect(), taper: false }],
    });
    hands_from(&mut b, looks.skin, 0.26, 0.90);
    // A ring, and nails in the colour of the suit.
    nails(&mut b, 0.26, 0xb8345a);
    shoes(&mut b, &Shoe { g: 0.0040, top: 0.076, sole: [0.008, 0.040], upper: leather(0x5c2c54), under: plain(0x2a1a28, 0.8), cap: None, laces: None, welt: None });
    b
}

/// Something small that dangles: all of it hangs from `p` on one short thread and swings.
fn hung(b: &mut Body, m: Builder, p: Vec3, len: f32) {
    b.rig.chains.push(Chain { parent: HEAD, pts: vec![p, p - Vec3::Y * len], stiff: 5.0, drag: 1.4, gravity: 1.0, wind: 0.25, keep: Keep::Nothing, swing: 0.55, next: None });
    let bone = b.rig.chain_base(b.rig.chains.len() - 1);
    b.attach(bone, m);
}

/// Varnish on the last joint of every finger, on hands that curl as much as `curl` says.
fn nails(b: &mut Body, curl: f32, c: u32) {
    for s in 0..2 {
        let (w, e1, e2, e3) = b.hand_frame(s);
        let k = b.build.bulk.sqrt();
        let mut m = Builder::new();
        m.with(plain(c, 0.25));
        for i in 0..4 {
            let side = 0.0295 - 0.0195 * i as f32;
            let len = [0.92, 1.0, 0.95, 0.78][i];
            let base = w + e1 * (0.088 - 0.004 * (i as f32 - 1.0).abs()) * k + e2 * side * k;
            let a0 = lerp(0.18, 1.05, curl) + 0.05 * i as f32;
            let a1 = a0 + lerp(0.22, 1.55, curl);
            let a2 = a1 + lerp(0.15, 1.00, curl);
            let dir = |a: f32| e1 * a.cos() + e3 * a.sin();
            let p2 = base + (dir(a0) * 0.040 + dir(a1) * 0.026) * len * k;
            let up = -(e3 * a2.cos() - e1 * a2.sin());
            let tip = p2 + dir(a2) * 0.0225 * len * k;
            m.tube(&[p2 + dir(a2) * 0.0110 * len * k + up * 0.0052 * k, tip + up * 0.0034 * k, tip + dir(a2) * 0.0050 * k + up * 0.0010 * k], &[0.0046 * k, 0.0050 * k, 0.0014 * k], 7, 0.55, up, true);
        }
        b.attach(HAND[s], m);
    }
}

/// From Claims: rings everybody, worries about water, and has been given a new jumper every winter.
pub(crate) fn osman() -> Body {
    let mut b = Body::new(Build { leg: 0.98, torso: 0.98, arm: 0.99, shoulders: 1.02, hips: 1.03, head: 1.32, low: 0.008, bulk: 1.08, scale: 0.95 });
    b.coarse *= 1.18;
    let (pine, milk, red, straw) = (cloth(0x2f7462), cloth(0xf6efdf), cloth(0xd4483c), cloth(0xf0b840));
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let mut jumper = top(&b, &Top { g: 0.024, female: 0.0, sleeve: 1.02, cuff: 0.010, bare: false });
    jumper.ball(SPINE, h + v3(0.0, 0.120, -0.040), v3(0.140, 0.130, 0.106), 0.07);
    square(&b, &mut jumper, 0.94);
    let whole = jumper.clone();
    let neck = Solid::Limb { a: v3(0.0, n.y - 0.024, -0.075), b: v3(0.0, n.y + 0.050, -0.020), ra: 0.050, rb: 0.074 };
    jumper.push(neck, CHEST, 0.004, true);
    let mut shirt = top(&b, &Top { g: 0.012, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    inlay(&b, &mut shirt, 0.080);
    let pants = legs(&b, 0.014);
    for f in [&jumper, &pants] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x3a2010, 0xb87a40], line: 0x1e1412, skin: 0xcd9468, lips: 0xb46a58, jaw: 1.13, chin: 0.92, nose: 1.02, tip: -51.5, grace: 0.10, eye: [35.2, -12.0, 20.0, 13.0], tilt: -0.02, soft: 0.72, pupil: 1.12, lash: 0.36, flick: 0.12,
        brow: [21.4, 20.0, 5.6, -0.05, 0.17], mouth: [-71.5, 17.5, 0.16, 0.10], blush: 0.34, ..Face::default()
    };
    b.face(&looks);
    let hair = Hair { root: 0x1b1414, tip: 0x5c4236, body: 9.0, ..Hair::default() };
    b.hair(&hair, &pointed(back(9, [100.0, 260.0], 0.0, -56.0, 90.0, 13.0, 5.0)));
    let mut m = Builder::new();
    on_head(&b, &mut m);
    // Short curls, all over, except where his ears are.
    coils(&mut m, &hair, v3(0.0, 0.018, 0.016), v3(0.0835, 0.0990, 0.1030), 230, 0.0104, 3, &|d| {
        let (az, el) = (d.x.atan2(-d.z).to_degrees().abs(), d.y.asin().to_degrees());
        let line = if az < 62.0 { lerp(40.0, 30.0, az / 62.0) } else if az < 112.0 { lerp(12.0, 4.0, smoothstep(62.0, 80.0, az)) } else { lerp(0.0, -24.0, smoothstep(112.0, 150.0, az)) };
        el > line
    });
    glasses(&mut m, &looks, [0.0232, 0.0222], 2.0, 0.0017, plain(0x7a3b22, 0.35));
    m.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.85);

    let folds = b.creases(0.0066);
    b.wear_folded(&pants, 0.0140, 0.04, Some(&folds), &|_, _| cloth(0x5b4d44));
    b.trousers(&pants, cloth(0x5b4d44));
    b.wear(&shirt, 0.0135, 0.04, &|_, _| cloth(0xbcd3ea));
    b.wear_folded(&jumper, 0.0122, 0.045, Some(&folds), &|_, _| pine);
    b.seams(&jumper, pine, false, &[]);
    b.elbows(&jumper, pine);
    b.neckline(&whole, neck, 0.0200, pine.tint(0.62));
    b.flaps(&shirt, Vec2::new(0.058, 0.058), 0.040, 0.036, 0.052, 0.30, cloth(0xbcd3ea));
    openings(&mut b, 0.94, 0.036, [0.0560, 0.0500], pine.tint(0.72), 18);
    // The pattern: a yoke, a snowfall below it, and the same again round both arms. No reindeer were asked.
    // Each row runs from one sleeve to the other, in front and then behind.
    let row = |b: &mut Body, y: f32, w: f32, m: Mat, waves: Option<(f32, usize)>| {
        let (high, k) = waves.unwrap_or((0.0, 12));
        for (z, d) in [(-0.4f32, Vec3::Z), (0.4, Vec3::NEG_Z)] {
            let path: Vec<Vec3> = (0..=k * 2).map(|i| meet(&whole, v3(lerp(-0.168, 0.168, i as f32 / (k * 2) as f32), y + high * if i % 2 == 0 { 0.5 } else { -0.5 }, z), d)).collect();
            b.band(&whole, &path, w, 0.0010, 0.0004, m);
        }
    };
    let y0 = c.y + 0.050;
    row(&mut b, y0 - 0.052, 0.0080, milk, None);
    row(&mut b, y0 - 0.030, 0.0058, milk, Some((0.022, 11)));
    row(&mut b, y0 - 0.008, 0.0110, red, None);
    row(&mut b, y0 + 0.020, 0.0064, milk, Some((0.030, 9)));
    row(&mut b, y0 + 0.020, 0.0064, milk, Some((-0.030, 9)));
    row(&mut b, y0 + 0.048, 0.0110, red, None);
    row(&mut b, y0 + 0.068, 0.0058, straw, Some((0.018, 12)));
    for (i, j) in (0..5).flat_map(|j| (0..12).map(move |i| (i, j))) {
        let a = (i as f32 + 0.5 * (j % 2) as f32) / 12.0 * TAU;
        flake(&mut b, &whole, v3(h.x + a.sin() * 0.3, h.y + 0.022 + 0.046 * j as f32, h.z + a.cos() * 0.3), milk);
    }
    let rest = b.rig.rest;
    for s in 0..2 {
        let (a, e, w) = (rest[ARM[s] as usize], rest[FORE[s] as usize], rest[HAND[s] as usize]);
        for (p, q, t, wide, m) in [(a, e, 0.42f32, 0.0080f32, milk), (a, e, 0.58, 0.0110, red), (a, e, 0.74, 0.0080, milk), (e, w, 0.62, 0.0080, milk), (e, w, 0.74, 0.0100, red)] {
            b.band(&whole, &around(p, q, t, 0.095, 24), wide, 0.0010, 0.0004, m);
        }
        for (p, q, t) in [(a, e, 0.50f32), (a, e, 0.66)] {
            let x = (q - p).normalize();
            let line: Vec<Vec3> = around(p, q, t, 0.095, 24).into_iter().enumerate().map(|(i, v)| v + x * if i % 2 == 0 { 0.008 } else { -0.008 }).collect();
            b.band(&whole, &line, 0.0050, 0.0010, 0.0004, straw);
        }
    }
    let hem = ring(h, h.y - 0.014, Vec2::new(0.20, 0.17), 0.0, 1.0, 44);
    b.band(&whole, &hem, 0.036, 0.0032, 0.0008, pine.tint(0.72));
    hands_from(&mut b, looks.skin, 0.32, 0.90);

    laptop_bag(&mut b, &whole);
    shoes(&mut b, &Shoe { g: 0.0130, top: 0.128, sole: [0.020, 0.028], upper: leather(0xb0835a), under: plain(0xe9dcc0, 0.8), cap: None, laces: Some(cloth(0x6b4a30)), welt: Some(cloth(0x7a5636)) });
    b
}

/// A knitted snowflake: three strokes that cross.
fn flake(b: &mut Body, on: &Field, p: Vec3, m: Mat) {
    b.stud(on, p, |k| {
        k.with(m);
        for i in 0..3 {
            k.at(Vec3::Z * 0.0034, Quat::from_rotation_z(i as f32 * PI / 3.0));
            k.cube(Vec3::ZERO, v3(0.0082, 0.0016, 0.0007), 0.0);
            k.pop();
        }
    });
}

/// His laptop, a flask, and a folding umbrella in the side pocket: one never knows.
fn laptop_bag(b: &mut Body, on: &Field) {
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let (grey, zip) = (cloth(0x474d5c), plain(0xf08a3c, 0.5));
    let mut m = Builder::new();
    let side = 0.136 * b.build.hips.max(b.build.bulk) + 0.066;
    m.at(h + v3(side, -0.105, 0.012), Quat::from_rotation_z(0.10));
    m.with(grey);
    m.cube(Vec3::ZERO, v3(0.036, 0.112, 0.158), 0.018);
    m.with(grey.tint(1.22));
    m.cube(v3(0.016, -0.020, 0.0), v3(0.030, 0.082, 0.140), 0.014);
    m.with(zip);
    m.tube(&[v3(0.010, 0.098, -0.150), v3(0.012, 0.113, -0.136), v3(0.012, 0.1135, 0.0), v3(0.012, 0.113, 0.136), v3(0.010, 0.098, 0.150)], &[0.0030; 5], 6, 1.0, Vec3::X, true);
    m.cube(v3(0.0470, 0.030, -0.060), v3(0.0012, 0.0022, 0.075), 0.0);
    m.cube(v3(0.0490, 0.018, -0.128), v3(0.0014, 0.0120, 0.0040), 0.001);
    // A drop, in a circle, with a line through it.
    m.at(v3(0.0468, -0.040, 0.040), Quat::from_rotation_y(PI * 0.5));
    m.with(plain(0xf6efdf, 0.6));
    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    m.disc(0.0008, 0.0290, 24, true);
    m.pop();
    m.with(plain(0x3f8fc8, 0.4));
    m.tube(&[v3(0.0, -0.008, 0.0012), v3(0.0, 0.000, 0.0012), v3(0.0, 0.0180, 0.0012)], &[0.0085, 0.0098, 0.0004], 10, 0.10, Vec3::Z, true);
    m.with(plain(0xd4483c, 0.5));
    let ring_: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v3(a.sin() * 0.0250, a.cos() * 0.0250, 0.0020) }).collect();
    m.tube(&ring_, &[0.0026; 25], 5, 0.5, Vec3::Z, false);
    m.beam(v3(-0.0175, 0.0175, 0.0022), v3(0.0175, -0.0175, 0.0022), 0.0050, 0.0020, Vec3::Z, 0.0);
    m.pop();
    // The umbrella, bright yellow, ready.
    m.with(grey.tint(0.80));
    m.cube(v3(0.004, -0.050, -0.170), v3(0.026, 0.052, 0.016), 0.010);
    m.with(cloth(0xf4c93a));
    m.cylinder(v3(0.004, -0.030, -0.172), v3(0.004, 0.092, -0.174), 0.0210, 0.0190, 10, true);
    m.with(plain(0x2b2a30, 0.4));
    m.cylinder(v3(0.004, 0.090, -0.174), v3(0.004, 0.138, -0.174), 0.0130, 0.0150, 10, true);
    m.pop();
    b.attach(HIPS, m);
    let way = [v3(0.185, h.y + 0.020, -0.140), v3(0.100, h.y + 0.150, -0.26), v3(0.010, c.y + 0.030, -0.26), v3(-0.082, n.y - 0.070, -0.18), v3(-0.108, n.y - 0.004, -0.030), v3(-0.106, n.y - 0.006, 0.050), v3(-0.070, n.y - 0.110, 0.20), v3(0.030, c.y - 0.040, 0.26), v3(0.120, h.y + 0.110, 0.24), v3(0.185, h.y + 0.020, 0.150)];
    let strap: Vec<Vec3> = (0..=56).map(|i| curve(&way, i as f32 / 56.0)).collect();
    b.band(on, &strap, 0.0340, 0.0040, 0.0044, grey);
    b.band(on, &(0..=12).map(|i| curve(&way, lerp(0.385, 0.545, i as f32 / 12.0))).collect::<Vec<_>>(), 0.0480, 0.0080, 0.0060, grey.tint(1.22));
}

/// From Legal: tall, a black plait to the waist, a suit the colour of sand, a crutch she forgets about
/// and nobody else does, and a smile that is always a sentence ahead.
pub(crate) fn bea() -> Body {
    let mut b = Body::new(Build { leg: 1.20, torso: 0.95, arm: 1.00, shoulders: 0.82, hips: 0.92, head: 1.17, low: 0.002, bulk: 0.76, scale: 0.955 });
    b.coarse *= 1.15;
    let female = 0.75;
    let (sand, black) = (cloth(0xcdad86), cloth(0x2c2a34));
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let mut roll = top(&b, &Top { g: 0.010, female, sleeve: 0.0, cuff: 0.0, bare: true });
    inlay(&b, &mut roll, 0.094);
    roll.limb(NECK, n + v3(0.0, -0.040, 0.012), n + v3(0.0, 0.040, 0.012), 0.062, 0.053, 0.02);
    let mut coat = top(&b, &Top { g: 0.022, female, sleeve: 1.00, cuff: 0.012, bare: false });
    square(&b, &mut coat, 0.93);
    let whole = coat.clone();
    let foot = h.y + 0.100;
    coat.push(Solid::Limb { a: v3(0.0, foot, -0.180), b: v3(0.0, n.y + 0.034, -0.060), ra: 0.010, rb: 0.078 }, CHEST, 0.004, true);
    // Trousers that fall straight from the hip and break over the boot.
    let mut pants = legs(&b, 0.013);
    for s in 0..2 {
        let (t, k, a) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        pants.limb(THIGH[s], t.lerp(k, 0.55), k, 0.066, 0.061, 0.04);
        pants.limb(SHIN[s], k, a + v3(SIDE[s] * 0.006, -0.030, 0.004), 0.061, 0.071, 0.04);
    }
    pants.carve_block(v3(0.0, 0.036 - 0.25, 0.0), v3(0.5, 0.25, 0.5), Quat::IDENTITY, 0.004);
    for f in [&roll, &pants, &coat] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x24140c, 0x8a5830], line: 0x17100f, skin: 0xbd8a64, lips: 0x9e4c48, jaw: 0.95, chin: 0.95, nose: 0.84, tip: -50.0, grace: 0.92, eye: [34.8, -11.5, 21.0, 11.8], tilt: 0.13, soft: 0.22, pupil: 1.08, lash: 0.40, flick: 0.28,
        brow: [19.6, 20.5, 3.2, 0.07, 0.11], mouth: [-69.0, 14.0, 0.03, 0.70], blush: 0.12, age: 0.48, ..Face::lady()
    };
    b.face(&looks);
    let hair = Hair { root: 0x141319, tip: 0x3c3a4c, full: 13.0, body: 6.0, part: -4.0, recede: -7.0, ..Hair::default() };
    // From a parting in the middle, over the ears, to the nape.
    const NAPE: [f32; 3] = [0.0, -36.0, -103.0];
    let mut locks = both(&[
        drawn(&[[12.0, 82.0], [34.0, 80.0], [62.0, 74.0], [86.0, 62.0], [100.0, 46.0]], NAPE, 17.0, 12.5),
        drawn(&[[112.0, 26.0], [120.0, 2.0], [138.0, -24.0], [158.0, -40.0]], NAPE, 14.0, 9.0),
        vec![
            strand([6.0, 72.0], [89.0, 6.0, -28.0], 17.0, 17.0, -20.0),
            strand([7.0, 65.0], [87.0, -8.0, -34.0], 16.0, 16.0, -18.0),
            strand([8.0, 57.0], [85.0, -20.0, -30.0], 15.0, 15.0, -15.0),
            strand([9.0, 49.0], [82.0, -27.0, -14.0], 14.0, 13.5, -12.0),
            strand([10.0, 41.0], [78.0, -30.0, 6.0], 12.0, 11.0, -9.0),
        ],
    ].concat());
    // One that has slipped out, and stays out.
    locks.extend([strand([-20.0, 56.0], [-74.0, -78.0, 34.0], 6.5, 17.0, 10.0).split(2, 7.0), strand([50.0, 40.0], [78.0, -46.0, 24.0], 4.5, 12.0, -5.0)]);
    b.hair(&hair, &locks);
    let hs = b.build.head;
    b.braid(&hair, b.head() + v3(0.0, -0.036, 0.102) * hs, v3(0.0, -0.985, 0.17).normalize(), v3(0.0, 0.17, 0.985).normalize(), 0.62, 0.038, cloth(0xcf5a3a));
    let mut m = Builder::new();
    on_head(&b, &mut m);
    for x in [-1.0f32, 1.0] {
        m.with(brass());
        m.at(v3(x * 0.0822, -0.0450, 0.0085), Quat::from_rotation_z(-x * PI * 0.5));
        m.lathe(&[(0.0, 0.0034), (0.0030, 0.0028), (0.0044, 0.0)], 12, false);
        m.pop();
    }
    m.pop();
    b.attach(HEAD, m);

    let folds = b.creases(0.0052);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| sand.tint(0.94));
    b.trousers(&pants, sand.tint(0.94));
    ironed(&mut b, &pants, sand);
    b.wear_folded(&roll, 0.0122, 0.04, Some(&folds), &|_, _| black);
    let collar = ring(n + v3(0.0, 0.0, 0.012), n.y + 0.030, Vec2::splat(0.075), 0.0, 1.0, 28);
    b.band(&roll, &collar, 0.034, 0.0050, 0.0010, black.tint(1.30));
    b.wear_folded(&coat, 0.0110, 0.045, Some(&folds), &|_, _| sand);
    b.seams(&coat, sand, true, &[]);
    b.elbows(&coat, sand);
    b.darts(&coat, sand, (n.y - 0.160, h.y + 0.030), (0.106, 0.078));
    openings(&mut b, 0.93, 0.022, [0.0480, 0.0490], sand, 0);
    b.flaps(&coat, Vec2::new(0.068, 0.068), 0.026, 0.038, 0.044, 0.94, sand);
    lapels(&mut b, &whole, foot, 0.064, sand.tint(1.10));
    button(&mut b, &whole, v3(0.0, foot - 0.014, -0.4), 0.0110, plain(0x4a3426, 0.35));
    for x in [-1.0f32, 1.0] {
        b.stud(&whole, v3(x * 0.090, h.y + 0.020, -0.3), |k| {
            k.at(Vec3::ZERO, Quat::from_rotation_z(-x * 0.10));
            k.with(sand.tint(0.66));
            k.cube(Vec3::Z * 0.0014, v3(0.032, 0.0066, 0.0024), 0.001);
            k.pop();
        });
    }
    // A small § on the lapel. It is the only jewellery that has ever made her laugh.
    b.stud(&whole, v3(-0.092, n.y - 0.112, -0.3), |k| {
        k.with(brass());
        k.at(v3(0.0, 0.0, 0.0082), Quat::from_rotation_x(PI * 0.5));
        k.lathe(&[(0.0, 0.0024), (0.0100, 0.0020), (0.0112, 0.0)], 20, false);
        k.pop();
        k.with(plain(0x2c2a34, 0.4));
        let s: Vec<Vec3> = [(0.0030f32, 0.0062f32), (0.0, 0.0076), (-0.0030, 0.0058), (0.0, 0.0030), (0.0032, 0.0), (0.0, -0.0026), (-0.0032, 0.0), (0.0, 0.0026), (0.0030, 0.0002), (0.0032, -0.0030), (0.0, -0.0058), (-0.0030, -0.0062)].iter().map(|q| v3(q.0, q.1, 0.0112)).collect();
        k.tube(&s, &[0.0007; 12], 4, 1.0, Vec3::Z, true);
    });
    let dark = sand.tint(0.42);
    skirt_with(&mut b, 0.514, 1.486, h.y - 0.190, 0.014, 0.010, sand, Some((sand.tint(0.62), 0.0028)), Cord::folds(dark, 0.0024, 5));
    hands_from(&mut b, looks.skin, 0.30, 0.93);
    shoes(&mut b, &Shoe { g: 0.0080, top: 0.150, sole: [0.012, 0.036], upper: leather(0x33303c), under: plain(0x1c1a22, 0.9), cap: None, laces: None, welt: None });
    b
}

// ---------------------------------------------------------------- Across the road

/// Behind the counter of the noodle bar: a white jacket, a headband, a towel, and the arms of somebody
/// who rowed for a country that has since changed its name.
pub(crate) fn sol() -> Body {
    let mut b = Body::new(Build { leg: 0.94, torso: 0.98, arm: 1.00, shoulders: 1.04, hips: 1.02, head: 1.22, low: 0.0, bulk: 1.02, scale: 0.95 });
    b.coarse *= 1.15;
    let (white, indigo, coral) = (cloth(0xf5f2ea), cloth(0x3d4a72), cloth(0xe2573f));
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let mut coat = top(&b, &Top { g: 0.022, female: 0.0, sleeve: 0.16, cuff: 0.020, bare: false });
    square(&b, &mut coat, 0.02);
    let whole = coat.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.210, -0.172), b: v3(0.0, n.y + 0.034, -0.060), ra: 0.012, rb: 0.078 };
    coat.push(throat, CHEST, 0.004, true);
    let mut shirt = top(&b, &Top { g: 0.011, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    inlay(&b, &mut shirt, 0.092);
    let pants = legs(&b, 0.016);
    // Twenty years at the oar, forty at the pot.
    let mut fore = arms(&b, 0.55);
    let k = b.build.bulk;
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        fore.ball(FORE[s], e.lerp(w, 0.26) + v3(0.0, 0.004, -0.006), v3(0.058, 0.080, 0.056) * k, 0.03);
        fore.ball(FORE[s], e.lerp(w, 0.46), v3(0.046, 0.064, 0.044) * k, 0.03);
        fore.limb(FORE[s], e.lerp(w, 0.10), w, 0.047 * k, 0.034 * k, 0.03);
    }
    for f in [&coat, &pants, &shirt] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x2a1a12, 0x86603c], line: 0x2a2422, skin: 0xdda77c, lips: 0xb86e5a, jaw: 1.06, chin: 0.96, nose: 1.08, tip: -53.0, grace: 0.20, eye: [34.4, -10.5, 19.0, 10.0], tilt: 0.06, soft: 0.50, pupil: 1.12, lash: 0.38, flick: 0.14,
        brow: [18.6, 20.5, 5.4, 0.05, 0.13], mouth: [-75.0, 16.0, 0.14, 0.05], blush: 0.22, age: 1.0, ..Face::default()
    };
    b.face(&looks);
    // Cropped, grey, and pushed up out of the steam by the headband.
    let hair = Hair { root: 0x5e5c66, tip: 0xc2c0c8, full: 10.0, body: 6.0, ..Hair::default() };
    let l = strand;
    let mut locks = pointed(tufts(back(9, [96.0, 264.0], 6.0, -58.0, 92.0, 14.0, 6.0), 2, 13.0));
    locks.extend(pointed(both(&[lock([62.0, 18.0], [75.0, -40.0, 28.0], 9.0, 6.0), lock([78.0, 18.0], [82.0, -30.0, 6.0], 11.0, 7.0)])));
    for (i, az) in [-68.0f32, -52.0, -38.0, -25.0, -12.0, 1.0, 13.0, 26.0, 39.0, 53.0, 68.0].into_iter().enumerate() {
        let j = [0.0f32, 1.0, -0.6, 0.7, -0.3][i % 5];
        locks.push(l([az, 44.0 - az.abs() * 0.10], [az * 1.25, 108.0 + 10.0 * j - az.abs() * 0.34, -8.0 + 12.0 * j - az.abs() * 0.20], 13.5, 17.0 + 3.0 * j, az * 0.10).split(2, 15.0).flip(10.0));
    }
    locks.extend([
        l([140.0, 66.0], [66.0, 58.0, -102.0], 19.0, 17.0, 6.0).split(2, 24.0).flip(10.0),
        l([178.0, 68.0], [6.0, 66.0, -122.0], 20.0, 18.0, 4.0).split(3, 30.0).flip(10.0),
        l([218.0, 66.0], [-68.0, 56.0, -100.0], 19.0, 17.0, -6.0).split(2, 24.0).flip(10.0),
        l([112.0, 50.0], [98.0, 12.0, -44.0], 18.0, 14.0, 5.0).split(2, 20.0).flip(8.0),
        l([-112.0, 50.0], [-98.0, 10.0, -46.0], 18.0, 14.0, -5.0).split(2, 20.0).flip(8.0),
        l([150.0, 44.0], [58.0, -10.0, -112.0], 19.0, 12.0, 4.0).split(2, 20.0).flip(8.0),
        l([210.0, 44.0], [-52.0, -14.0, -114.0], 19.0, 12.0, -4.0).split(2, 20.0).flip(8.0),
    ]);
    b.hair(&hair, &locks);
    headband(&mut b, coral, white);

    let folds = b.creases(0.0062);
    b.wear_folded(&pants, 0.0140, 0.04, Some(&folds), &|_, _| cloth(0x5a5862));
    b.trousers(&pants, cloth(0x5a5862));
    b.wear(&shirt, 0.0135, 0.04, &|_, _| cloth(0x47506c));
    b.wear(&fore, 0.0110, 0.03, &|_, _| skin(looks.skin));
    let rest = b.rig.rest;
    let ends = [L, R].map(|s| (rest[HAND[s] as usize] - rest[FORE[s] as usize]).normalize());
    b.wear_folded(&coat, 0.0118, 0.045, Some(&folds), &|p, q| if q.dot(ends[(p.x > 0.0) as usize]) > 0.86 && p.x.abs() > 0.2 { white.tint(0.35) } else { white });
    b.seams(&coat, white, true, &[]);
    for s in 0..2 {
        // Sleeves that stop above the elbow, with one stripe.
        let (a, e) = (b.j(ARM[s]), b.j(FORE[s]));
        b.band(&whole, &around(a, e, 0.90, 0.09, 24), 0.030, 0.0050, 0.0008, white);
        b.band(&whole, &around(a, e, 0.80, 0.09, 24), 0.0070, 0.0012, 0.0006, indigo);
    }
    // One side lies over the other, with a band of indigo all the way down.
    b.neckline(&whole, throat, 0.0260, indigo);
    let flap: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; v3(lerp(0.002, -0.070, t), lerp(h.y + 0.200, h.y - 0.020, t), -0.3) }).collect();
    b.band(&whole, &flap, 0.0260, 0.0034, 0.0006, indigo);
    b.stud(&whole, v3(0.088, n.y - 0.150, -0.3), |k| {
        // A bowl, and what rises from it.
        k.with(coral);
        k.at(v3(0.0, -0.006, 0.0012), Quat::IDENTITY);
        k.prism(&[Vec2::new(-0.0190, 0.0040), Vec2::new(-0.0130, -0.0080), Vec2::new(-0.0070, -0.0115), Vec2::new(0.0070, -0.0115), Vec2::new(0.0130, -0.0080), Vec2::new(0.0190, 0.0040)], 0.0, 0.0020);
        for x in [-0.0085f32, 0.0, 0.0085] {
            let s: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(x + 0.0022 * (t * 7.0).sin(), 0.0080 + 0.0160 * t, 0.0010) }).collect();
            k.tube(&s, &[0.0011; 9], 4, 0.6, Vec3::Z, true);
        }
        k.pop();
    });
    // A half apron with waves along the hem, for whoever cannot see the sea from here.
    let mut under = coat.clone();
    under.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS));
    let sea = |v: f32, m: Mat, r: f32| Cord { mat: m, r, path: (0..=72).map(|i| { let u = i as f32 / 72.0; let x = (u * 9.0).fract(); Vec2::new(u, v - 0.030 * (x * PI).sin().abs().powf(0.7)) }).collect(), taper: false };
    apron(&mut b, &under, 0.050, 0.40, (0.98, 0.98), indigo, indigo.tint(0.62), (20, 14), |_, _| 1.0, &[sea(0.955, white, 0.0024), sea(0.895, white, 0.0020), sea(0.835, white.tint(0.70), 0.0016)]);
    belt(&mut b, &under, 0.036, 0.058, indigo.tint(1.30), None);
    b.bow(&under, h + v3(0.096, 0.036, -0.3), 0.038, indigo.tint(1.30));
    towel(&mut b, &whole, c.y + 0.010);
    let own = b.build.bulk;
    b.build.bulk = own * 1.20;
    hands_from(&mut b, looks.skin, 0.42, 0.90);
    b.build.bulk = own;
    shoes(&mut b, &Shoe { g: 0.0150, top: 0.240, sole: [0.020, 0.028], upper: plain(0xf0ece0, 0.40), under: plain(0xb9b2a4, 0.8), cap: None, laces: None, welt: None });
    b
}

/// Two cloths twisted into one and knotted over the temple.
fn headband(b: &mut Body, one: Mat, two: Mat) {
    let mut m = Builder::new();
    on_head(b, &mut m);
    let at = |az: f32| over(az, lerp(-4.0, 30.0, smoothstep(160.0, 20.0, az.abs())), 19.0);
    for (phase, c) in [(0.0f32, one), (PI, two)] {
        let n = 108;
        let line: Vec<Vec3> = (0..=n)
            .map(|i| {
                let az = i as f32 / n as f32 * 360.0 - 180.0;
                let p = at(az);
                let d = (at(az + 1.0) - at(az - 1.0)).normalize();
                let o = (p - v3(0.0, 0.016, 0.016)).normalize();
                let u = d.cross(o).normalize();
                let a = az.to_radians() * 9.0 + phase;
                p + (o * a.cos() + u * a.sin()) * 0.0052
            })
            .collect();
        m.with(c);
        m.tube(&line, &vec![0.0070; n + 1], 8, 1.0, Vec3::Y, false);
    }
    let knot = at(-46.0) + (at(-46.0) - v3(0.0, 0.016, 0.016)).normalize() * 0.006;
    m.with(one);
    m.at(knot, Quat::from_rotation_y(0.80));
    m.blob(2, |d| d * v3(0.0140, 0.0150, 0.0130));
    m.pop();
    let out = (knot - v3(0.0, 0.016, 0.016)).normalize();
    for (c, d, l) in [(one, v3(-0.55, 0.85, -0.10), 0.040f32), (two, v3(-0.10, 0.70, -0.75), 0.034), (one, v3(-0.80, -0.35, -0.35), 0.030)] {
        let d = (d.normalize() + out * 0.35).normalize();
        m.with(c);
        m.tube(&[knot, knot + d * l * 0.35, knot + d * l * 0.75 + out * 0.003, knot + d * l], &[0.0050, 0.0095, 0.0105, 0.0060], 8, 0.55, out, true);
    }
    m.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.9);
}

/// A towel over the left shoulder: down in front to height `foot`, a little less far behind.
fn towel(b: &mut Body, on: &Field, foot: f32) {
    let n = b.j(NECK);
    let way = [v3(-0.098, foot, -0.30), v3(-0.098, lerp(foot, n.y, 0.45), -0.26), v3(-0.100, n.y - 0.070, -0.17), v3(-0.104, n.y + 0.004, -0.050), v3(-0.104, n.y + 0.004, 0.040), v3(-0.100, n.y - 0.070, 0.15), v3(-0.096, lerp(foot, n.y, 0.50), 0.26), v3(-0.094, foot + 0.040, 0.30)];
    let mut m = Builder::new();
    let (cream, blue) = (cloth(0xcfe3e0), cloth(0x3f7f9c));
    let rows = 44;
    let at = |t: f32, u: f32| {
        let p = curve(&way, t);
        let (q, nn) = project(on, p + Vec3::X * u * 0.046);
        // Folded once lengthwise, so one edge is fatter than the other.
        q + nn * (0.0115 + 0.0030 * (u * 4.0 + t * 9.0).sin() + 0.0040 * (1.0 - (u + 1.0) * 0.5))
    };
    let net: Vec<Vec<Vec3>> = (0..=rows).map(|j| (0..=8).map(|i| at(j as f32 / rows as f32, i as f32 / 4.0 - 1.0)).collect()).collect();
    for (k, r) in net.windows(2).enumerate() {
        let t = (k as f32 + 0.5) / rows as f32;
        let striped = [0.040f32, 0.075, 0.110, 0.890, 0.925, 0.960].iter().any(|s| (t - s).abs() < 0.0125);
        m.with(if striped { blue } else { cream });
        grid(&mut m, r, &|p| p - v3(-0.10, n.y - 0.15, 0.0));
    }
    m.with(cream.tint(0.66));
    for u in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=rows).map(|j| { let p = at(j as f32 / rows as f32, u); p - project(on, p).1 * 0.0035 }).collect();
        m.tube(&edge, &vec![0.0040; rows + 1], 6, 1.0, Vec3::X, true);
    }
    for t in [0.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=8).map(|i| { let p = at(t, i as f32 / 4.0 - 1.0); p - project(on, p).1 * 0.0035 }).collect();
        m.tube(&edge, &[0.0040; 9], 6, 1.0, Vec3::Z, true);
    }
    b.lay(on, m);
}
