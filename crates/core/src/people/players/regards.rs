//! Kind Regards: as tall as a certain team lead, with the same eyes and none of the coffee. He is always
//! courteous. It is the last thing one notices about him.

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

/// Combed back once, on the first day, and not one hair has moved since. Grey over the ears.
fn combed() -> Vec<Lock> {
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32| Lock { hold: 0.60, ..lock(root, tip, w, puff).bend(bend) }.fine();
    let mut all = vec![];
    // Over the crown, from a parting on his left.
    for (i, az) in [-46.0f32, -34.0, -22.0, -12.0, -2.0, 8.0, 19.0, 31.0, 44.0].into_iter().enumerate() {
        let far = [-112.0f32, -122.0, -128.0, -131.0, -132.0, -131.0, -128.0, -121.0, -111.0][i];
        all.push(l([az, 47.0 - az.abs() * 0.10], [az * 0.86, [16.0, 25.0, 30.0, 33.0, 34.0, 33.0, 30.0, 24.0, 15.0][i], far], 13.5, 11.0 + [0.0, 1.0, 0.4][i % 3], (az + 14.0) * 0.12));
    }
    // From the temples over the ears.
    all.extend(both(&[l([57.0, 34.0], [66.0, -4.0, -98.0], 13.0, 9.0, 5.0), l([64.0, 20.0], [64.0, -30.0, -88.0], 12.0, 8.0, 4.0)]));
    // And down to the nape, close.
    all.extend(pointed(back(11, [96.0, 264.0], 26.0, -62.0, 88.0, 15.0, 6.0)));
    all.extend(pointed(back(9, [102.0, 258.0], 4.0, -78.0, 78.0, 13.0, 4.0)));
    all.extend(both(&[
        l([61.0, 25.0], [74.0, -14.0, -78.0], 7.5, 10.5, 4.0).dyed(),
        l([66.0, 11.0], [77.0, -34.0, -52.0], 7.0, 8.5, 3.0).dyed(),
        l([62.0, 14.0], [73.5, -42.0, 27.0], 7.5, 5.0, 0.0).dyed(),
    ]));
    all
}

/// Porcelain over the right half of his face. Its edge is straight, as if somebody had opened him like a
/// letter; it has one narrow slot, and one crack that he does not mention.
fn porcelain(b: &mut Body) {
    let (c, hs) = (b.head(), b.build.head);
    let china = Mat { emissive: 0.10, ..Mat::hex(0xf5f3ee, layer::NONE, 0.24) };
    // Millimetres on the head, seen from the front: from the parting to the jaw, and round by the ear.
    let rim: [Vec2; 12] = [[-13.0, 57.0], [12.0, 62.0], [36.0, 57.0], [54.0, 42.0], [64.5, 20.0], [68.5, -6.0], [67.0, -32.0], [61.0, -56.0], [51.0, -75.0], [40.0, -88.0], [29.0, -96.0], [8.0, -19.5]].map(|p| Vec2::new(p[0], p[1]));
    let eye = Vec2::new(34.5, -10.5);
    let place = |p: Vec2, off: f32| {
        // The face behind it has a nose and hollows. This has neither.
        let z = [-2.0f32, 0.0, 2.0].iter().map(|d| front(p.x, p.y + d)).sum::<f32>() / 3.0;
        c + v3(p.x * 1.050, p.y, -(z + 4.6 + off)) * 0.001 * hs
    };
    // Rays from the slot to the edge, more of them where the edge has a corner.
    let mut angles: Vec<f32> = (0..76).map(|i| i as f32 / 76.0 * TAU).collect();
    for q in rim {
        let a = (q - eye).to_angle().rem_euclid(TAU);
        if let Some(near) = angles.iter_mut().min_by(|x, y| (**x - a).abs().total_cmp(&(**y - a).abs())) {
            *near = a;
        }
    }
    angles.sort_by(f32::total_cmp);
    angles.push(angles[0] + TAU);
    let edge = |a: f32| {
        let d = Vec2::from_angle(a);
        let mut far = 200.0f32;
        for i in 0..rim.len() {
            let (p, q) = (rim[i] - eye, rim[(i + 1) % rim.len()] - eye);
            let s = q - p;
            let k = d.perp_dot(s);
            if k.abs() < 1e-6 {
                continue;
            }
            let (t, u) = (p.perp_dot(s) / k, p.perp_dot(d) / k);
            if t > 0.0 && (-1e-3..=1.001).contains(&u) {
                far = far.min(t);
            }
        }
        eye + d * far
    };
    // A slot for letters, rather than an eye: straight above, a little deeper below.
    let slot = |a: f32| {
        let (s, k) = a.sin_cos();
        eye + Vec2::new(17.5 * k.signum() * k.abs().powf(0.80), if s > 0.0 { 4.6 } else { 5.8 } * s.signum() * s.abs().powf(0.75))
    };
    let mut m = Builder::new();
    const ROWS: usize = 9;
    for (mat, off, side) in [(china, 0.0f32, -1.0f32), (Mat::hex(0x2a2630, layer::NONE, 0.9), -1.8, 1.0)] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=ROWS).map(|j| angles.iter().map(|a| place(slot(*a).lerp(edge(*a), (j as f32 / ROWS as f32).powf(1.15)), off)).collect()).collect();
        grid(&mut m, &net, &|_| Vec3::Z * side);
    }
    m.with(china.tint(0.74));
    let line: Vec<Vec3> = angles.iter().map(|a| place(edge(*a), -0.7)).collect();
    m.tube(&line, &vec![0.0017 * hs; line.len()], 6, 1.0, Vec3::Z, false);
    m.with(Mat::hex(0x221d24, layer::NONE, 0.9));
    let line: Vec<Vec3> = angles.iter().map(|a| place(slot(*a), -0.4)).collect();
    m.tube(&line, &vec![0.0013 * hs; line.len()], 5, 1.0, Vec3::Z, false);
    // The crack: down from the slot, with one branch that has thought better of it.
    m.with(Mat::hex(0x3a3038, layer::NONE, 0.9));
    for way in [vec![[42.0f32, -16.2f32], [45.0, -24.0], [42.5, -31.0], [47.5, -40.0], [45.5, -48.0], [50.0, -57.0], [48.0, -66.0], [51.5, -74.0]], vec![[47.5, -40.0], [54.0, -44.5], [56.0, -51.0]]] {
        let n = way.len();
        let on: Vec<(Vec3, Vec3)> = way.iter().map(|p| (place(Vec2::new(p[0], p[1]), 0.35), v3(0.42, 0.0, -0.91))).collect();
        for (i, w) in on.windows(2).enumerate() {
            ink_line(&mut m, w, lerp(0.00095, 0.00050, i as f32 / n as f32) * hs);
        }
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.8);
}

/// Where a finger of a hand that is half closed ends, for the ink on it.
fn fingertip(b: &Body, s: usize, i: usize, curl: f32) -> Vec3 {
    let k = b.build.bulk.sqrt();
    let (w, e1, e2, e3) = b.hand_frame(s);
    let len = [0.92, 1.0, 0.95, 0.78][i];
    let mut p = w + e1 * (0.088 - 0.004 * (i as f32 - 1.0).abs()) * k + e2 * (0.0295 - 0.0195 * i as f32) * k;
    let mut a = lerp(0.18, 1.05, curl) + 0.05 * i as f32;
    for (l, more) in [(0.040f32, 0.0f32), (0.026, lerp(0.22, 1.55, curl)), (0.020, lerp(0.15, 1.00, curl))] {
        a += more;
        p += (e1 * a.cos() + e3 * a.sin()) * l * len * k;
    }
    p
}

pub(crate) fn regards() -> Body {
    dressed(true)
}
/// The black glove lies on the ground, and the hand it has always covered is an ordinary one. There is ink
/// on two of its fingers.
pub(crate) fn regards_bare() -> Body {
    dressed(false)
}

fn dressed(gloved: bool) -> Body {
    // To the centimetre the build of Dominic Varga, who carries it differently.
    let mut b = Body::new(Build { leg: 1.12, torso: 1.00, arm: 1.02, shoulders: 0.93, hips: 0.88, head: 1.16, low: 0.0, bulk: 0.80, scale: 0.99 });
    b.coarse *= 1.08;
    let grey = cloth(0xc6ccd6);
    let wax = cloth(0x9c2834);
    let night = cloth(0x2c3140);
    let coal = cloth(0x3a3f4e);
    let linen = cloth(0xf4f3ee);
    let black = cloth(0x1a1b22);
    let horn = steel(0x3b4152, 0.24);
    let gold = steel(0xdcb058, 0.24);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let mut shirt = top(&b, &Top { g: 0.008, female: 0.0, sleeve: 0.975, cuff: 0.004, bare: false });
    let collar = Solid::Limb { a: v3(0.0, n.y - 0.036, -0.120), b: v3(0.0, n.y + 0.044, -0.046), ra: 0.004, rb: 0.058 };
    shirt.push(collar, CHEST, 0.004, true);
    let mut vest = top(&b, &Top { g: 0.017, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    let front_ = vest.clone();
    let deep = Solid::Limb { a: v3(0.0, h.y + 0.265, -0.160), b: v3(0.0, n.y + 0.040, -0.052), ra: 0.012, rb: 0.074 };
    vest.push(deep, CHEST, 0.004, true);
    // Nobody ever sees the sides of it, so it has none.
    for x in [-1.0f32, 1.0] {
        vest.push(Solid::Limb { a: v3(x * 0.170, n.y - 0.020, -0.040), b: v3(x * 0.172, h.y + 0.060, -0.040), ra: 0.076, rb: 0.076 }, CHEST, 0.004, true);
        vest.push(Solid::Limb { a: v3(x * 0.140, n.y + 0.010, 0.020), b: v3(x * 0.200, n.y - 0.080, 0.010), ra: 0.078, rb: 0.090 }, CHEST, 0.004, true);
    }
    let mut coat = top(&b, &Top { g: 0.032, female: 0.0, sleeve: 0.915, cuff: 0.012, bare: false });
    for x in [-1.0f32, 1.0] {
        // Pads in the shoulders, and a waist one can only guess at.
        coat.limb(CHEST, v3(x * 0.070, n.y - 0.020, 0.004), v3(x * b.j(ARM[R]).x * 0.98, b.j(ARM[R]).y + 0.032, 0.002), 0.050, 0.040, 0.03);
        coat.limb(SPINE, v3(x * 0.040, h.y + 0.020, 0.004), v3(x * 0.048, n.y - 0.230, 0.0), 0.098, 0.096, 0.05);
    }
    let whole = coat.clone();
    let button = h.y + 0.175;
    coat.push(Solid::Limb { a: v3(0.0, button, -0.182), b: v3(0.0, n.y + 0.040, -0.064), ra: 0.012, rb: 0.086 }, CHEST, 0.004, true);
    let pants = legs(&b, 0.012);
    let curl = 0.46;
    let hand = |s: usize, g: f32| {
        let mut f = Field::default();
        b.hand(&mut f, s, curl, g, 0);
        b.hand(&mut f, s, curl, g * 0.55, 1);
        let (e, w, k) = (b.j(FORE[s]), b.j(HAND[s]), b.build.bulk);
        f.limb(FORE[s], e.lerp(w, 0.80), w, 0.033 * k + g, 0.029 * k + g, 0.01);
        f
    };
    let (left, right) = (hand(L, if gloved { 0.0024 } else { 0.0 }), hand(R, 0.0024));
    for f in [&shirt, &pants, &vest, &coat, &left, &right] {
        b.occlude(f);
    }

    // ---- Half a face, and one knows it from somewhere
    let looks = Face {
        iris: [0x2e3c34, 0x9dba94], line: 0x2c2220, skin: 0xeec3a4, jaw: 1.02, chin: 1.03, nose: 1.14, tip: -55.0, eye: [33.8, -10.5, 19.2, 10.2], tilt: 0.02, soft: 0.42, pupil: 1.08, lash: 0.38, flick: 0.14,
        brow: [17.4, 20.5, 4.4, 0.02, 0.10], mouth: [-77.0, 14.0, 0.08, 0.0], age: 0.40, ..Face::default()
    };
    b.face(&looks);
    let hair = Hair { root: 0x2a2120, tip: 0x5c4b44, full: 9.0, body: 5.0, recede: 3.0, streak: 0xb9b8bd, ..Hair::default() };
    b.hair(&hair, &combed());
    porcelain(&mut b);

    // ---- What a gentleman wears to somebody else's funeral
    let folds = b.creases(0.0058);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| coal);
    b.trousers(&pants, coal);
    b.wear_folded(&shirt, 0.0125, 0.04, Some(&folds), &|_, _| linen);
    b.wear_folded(&vest, 0.0120, 0.045, Some(&|p| folds(p) * 0.5), &|_, _| night);
    b.neckline(&front_, deep, 0.0070, night.tint(1.7));
    b.flaps(&shirt, Vec2::new(0.054, 0.054), 0.044, 0.026, 0.046, 0.16, linen);
    // A thin black tie, and through it a pin in the shape of a nib.
    let tie: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(0.0, lerp(n.y - 0.052, h.y + 0.170, t), lerp(-0.115, -0.170, t)) }).collect();
    b.band(&front_, &tie, 0.0250, 0.0046, 0.0052, black);
    b.stud(&shirt, v3(0.0, n.y - 0.046, -0.118), |m| {
        m.with(black.tint(1.5));
        m.cube(v3(0.0, 0.0, 0.0135), v3(0.0130, 0.0125, 0.0072), 0.004);
    });
    b.stud(&front_, v3(0.0, n.y - 0.138, -0.3), |m| {
        m.at(v3(0.0, 0.0, 0.0125), Quat::IDENTITY);
        m.with(gold);
        m.prism(&[Vec2::new(0.0, -0.0170), Vec2::new(0.0066, 0.0010), Vec2::new(0.0048, 0.0095), Vec2::new(-0.0048, 0.0095), Vec2::new(-0.0066, 0.0010)], 0.0, 0.0030);
        m.with(black);
        m.cube(v3(0.0, -0.0060, 0.0031), v3(0.0008, 0.0085, 0.0004), 0.0);
        m.pop();
    });
    b.wear_folded(&coat, 0.0110, 0.045, Some(&folds), &|_, _| grey);
    b.seams(&coat, grey, true, &[]);
    b.elbows(&coat, grey);
    b.darts(&coat, grey, (n.y - 0.140, h.y + 0.045), (0.128, 0.096));
    lapels(&mut b, &whole, button, 0.066, 0.092, grey.tint(1.10));
    // Double-breasted: one front lies over the other, and eight buttons see to it that it stays there.
    let over: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(lerp(-0.004, -0.086, smoothstep(0.0, 0.16, t)), lerp(button - 0.004, h.y - 0.020, t), -0.3) }).collect();
    b.band(&whole, &over, 0.0042, 0.0012, 0.0004, grey.tint(0.36));
    for x in [-0.058f32, 0.058] {
        buttons(&mut b, &whole, v3(x * 1.10, button - 0.022, -0.3), v3(x, h.y + 0.012, -0.3), 4, 0.0142, horn);
    }
    b.cuffs(&coat, &[(0.790, 0.0042)], grey.tint(0.36));
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        for i in 0..2 {
            let p = e.lerp(w, 0.835 + 0.045 * i as f32) + v3(SIDE[s] * 0.022, 0.010, 0.10);
            b.stud(&coat, p, |m| button_of(m, horn));
        }
    }
    // Behind: a half belt with two buttons, and a seam as straight as a ruled line.
    let half: Vec<Vec3> = (0..=16).map(|i| v3(lerp(-0.098, 0.098, i as f32 / 16.0), h.y + 0.074, 0.4)).collect();
    b.band(&whole, &half, 0.0340, 0.0050, 0.0010, grey.tint(1.08));
    buttons(&mut b, &whole, v3(-0.080, h.y + 0.074, 0.4), v3(0.080, h.y + 0.074, 0.4), 2, 0.0140, horn);
    let spine: Vec<Vec3> = (0..=14).map(|i| v3(0.0, lerp(n.y - 0.030, h.y + 0.096, i as f32 / 14.0), 0.4)).collect();
    b.band(&whole, &spine, 0.0042, 0.0010, 0.0003, grey.tint(0.36));
    // In the breast pocket a dozen cards, with one of them a little higher than the others.
    b.stud(&whole, v3(-0.108, n.y - 0.150, -0.2), |m| {
        m.at(v3(0.0, 0.0, 0.0030), Quat::from_rotation_z(-0.10));
        m.with(Mat::hex(0xfbf8ef, layer::NONE, 0.7));
        m.cube(v3(0.0040, 0.0125, 0.0012), v3(0.0215, 0.0125, 0.0012), 0.0);
        m.with(Mat::hex(0xe4dfd0, layer::NONE, 0.7));
        m.cube(v3(0.0, 0.0080, 0.0034), v3(0.0215, 0.0110, 0.0010), 0.0);
        m.with(grey.tint(1.08));
        m.cube(v3(0.0, -0.0020, 0.0052), v3(0.0265, 0.0068, 0.0016), 0.001);
        m.pop();
    });
    b.collar(0.128, Vec2::new(0.104, 0.100), 0.22, 0.150, grey, wax, Some((grey.tint(0.46), 0.0024)));
    let mut lines = Cord::folds(grey.tint(0.44), 0.0030, 9);
    lines.push(Cord { mat: grey.tint(0.36), r: 0.0026, path: (0..=20).map(|i| Vec2::new(0.5, lerp(0.02, 0.99, i as f32 / 20.0))).collect(), taper: false });
    lined(&mut b, 0.532, 1.468, 0.235, 0.052, 0.020, grey, wax, Some((grey.tint(0.50), 0.0030)), lines);

    // ---- Hands
    let (white, dark) = (cloth(0xf8f7f3), leather(0x1d1c24));
    b.wear(&right, 0.0060, 0.010, &|_, _| white);
    if gloved {
        b.wear(&left, 0.0060, 0.010, &|_, _| dark);
    } else {
        let tips = [fingertip(&b, L, 0, curl), fingertip(&b, L, 1, curl)];
        let ink = skin(0x2c3354);
        b.wear(&left, 0.0050, 0.008, &|p, _| if tips.iter().enumerate().any(|(i, t)| p.distance(*t) < 0.0165 - 0.004 * i as f32) { ink } else { skin(0xeec3a4) });
    }
    for s in 0..2 {
        // Three lines on the back of a glove, and one button at the wrist.
        if s == L && !gloved {
            continue;
        }
        let on = if s == L { &left } else { &right };
        let (w, e1, e2, e3) = b.hand_frame(s);
        for i in -1..=1 {
            let line: Vec<Vec3> = (0..=6).map(|j| w + e1 * lerp(0.030, 0.080, j as f32 / 6.0) * 0.9 + e2 * (0.014 * i as f32 + 0.002) - e3 * 0.05).collect();
            b.band(on, &line, 0.0024, 0.0007, 0.0004, if s == L { dark.tint(3.2) } else { white.tint(0.50) });
        }
    }
    b.boots(0.004, 0.30, Mat::hex(0x1b1b24, layer::NONE, 0.30), Mat::hex(0x0e0e13, layer::NONE, 0.9), None);
    b
}

fn button_of(m: &mut Builder, mat: Mat) {
    m.push(Mat4::from_scale(Vec3::splat(0.78)));
    button(m, 0.0118, mat);
    m.pop();
}
