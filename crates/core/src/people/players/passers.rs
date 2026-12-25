//! Strangers in the street. Every one of them stood before a mirror for an hour to look like this. On
//! Friday sixty of them come with a lantern, so they are made of fewer triangles than friends are.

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

/// How much coarser than friends.
const CROWD: f32 = 1.36;

fn l(root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32) -> Lock {
    lock(root, tip, w, puff).bend(bend).fine()
}

// ---------------------------------------------------------------- Too many belts

/// A belt round a limb with its buckle on the outer side.
fn strap(b: &mut Body, on: &Field, p: Vec3, q: Vec3, t: f32, r: f32, w: f32, lean: f32, m: Mat, clasp: Mat) {
    b.band(on, &hoop(p, q, t, r * 1.5, lean, 0.0, 20), w, 0.0062, 0.0016, m);
    let d = (q - p).normalize();
    let out = Vec3::X * if p.x > 0.0 { 1.0 } else { -1.0 };
    b.buckle(on, p.lerp(q, t) + (out * 0.55 - Vec3::Z * 0.85) * r * 1.5 + d * lean * 0.5, w * 0.48, w * 0.60, 0.0092, clasp);
}

/// Thirty-one belts. The trousers would stay up without any of them.
pub(crate) fn passer0() -> Body {
    let mut b = Body::new(Build { leg: 1.13, torso: 0.94, arm: 1.00, shoulders: 0.94, hips: 0.88, head: 1.20, low: 0.0, bulk: 0.83, scale: 0.98 });
    b.coarse *= CROWD;
    let black = cloth(0x2f3040);
    let hide = [0x6d4530u32, 0x1f1d26, 0xa33a30, 0xc7a678, 0xe6e0d2].map(leather);
    let (silver, brass) = (steel(0xc3c9d6, 0.28), steel(0xd9a441, 0.30));
    let mut coat = top(&b, &Top { g: 0.020, female: 0.0, sleeve: 0.0, cuff: 0.0, bare: true });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let v = Solid::Limb { a: v3(0.0, n.y - 0.200, -0.150), b: v3(0.0, n.y + 0.034, -0.050), ra: 0.012, rb: 0.074 };
    coat.push(v, CHEST, 0.004, true);
    let mut chest = Field::default();
    b.torso(&mut chest, 0.002, 0.0);
    let pants = legs(&b, 0.011);
    let bare = arms(&b, 0.05);
    for f in [&coat, &pants, &bare] {
        b.occlude(f);
    }
    let tan = 0xe3b48e;
    b.face(&Face { iris: [0x7a1420, 0xff5a50], line: 0x1c1a22, skin: tan, eye: [34.0, -10.5, 20.5, 10.6], tilt: 0.24, soft: 0.04, lash: 0.46, brow: [15.4, 22.0, 5.2, 0.20, 0.04], mouth: [-74.0, 14.5, 0.10, 0.0], ..Face::default() });
    let mut locks = pointed(tufts(back(7, [98.0, 262.0], 12.0, -72.0, 92.0, 17.0, 8.0), 2, 18.0));
    locks.extend(wild(9, [84.0, 276.0], 44.0, 8.0, 142.0, 18.0, 15.0).into_iter().map(|k| k.split(2, 26.0).flip(14.0).fine()));
    locks.extend([(172.0f32, 34.0f32, 158.0f32, -26.0f32), (190.0, -46.0, 160.0, -40.0), (150.0, 88.0, 128.0, -34.0), (212.0, -96.0, 122.0, -40.0), (20.0, 30.0, 150.0, 40.0), (-26.0, -44.0, 140.0, 44.0)].map(|(a, x, y, z)| l([a, 62.0], [x, y, z], 14.0, 16.0, 6.0).spike()));
    locks.extend(pointed(swept(&[[-66.0, -34.0, 9.0], [-52.0, -8.0, 11.0], [-37.0, 6.0, 12.0], [-20.0, -14.0, 12.0], [-3.0, 8.0, 11.0], [14.0, -20.0, 11.0], [30.0, 4.0, 12.0], [46.0, -10.0, 11.0], [62.0, -30.0, 9.0]], 10.0, 14.0, 0.50, 0.18)));
    b.hair(&Hair { root: 0x17161e, tip: 0x4a4658, full: 13.0, ..Hair::default() }, &locks);
    // One round the head, because there was still room.
    let (c, hs) = (b.head(), b.build.head);
    let mut m = Builder::new();
    m.with(hide[2]);
    let band: Vec<Vec3> = (0..=36).map(|i| { let a = i as f32 / 36.0 * 360.0 - 180.0; c + over(a, lerp(2.0, 37.0, smoothstep(150.0, 30.0, a.abs())), 19.0) * hs }).collect();
    m.tube(&band, &[0.0110 * hs; 37], 7, 0.40, Vec3::Y, false);
    m.at(c + over(34.0, 34.0, 25.0) * hs, Quat::from_rotation_y(-0.60) * Quat::from_rotation_x(0.35));
    m.with(brass);
    for s in [-1.0f32, 1.0] {
        m.cube(v3(s * 0.013, 0.0, 0.0), v3(0.0030, 0.0170, 0.0030), 0.001);
        m.cube(v3(0.0, s * 0.015, 0.0), v3(0.0150, 0.0030, 0.0030), 0.001);
    }
    m.pop();
    b.attach(HEAD, m);
    let folds = b.creases(0.0056);
    b.wear_folded(&pants, 0.0140, 0.04, Some(&folds), &|_, _| cloth(0x3a3a48));
    b.trousers(&pants, cloth(0x3a3a48));
    b.wear(&chest, 0.0140, 0.04, &|_, _| skin(tan));
    b.wear(&bare, 0.0125, 0.03, &|_, _| skin(tan));
    b.wear_folded(&coat, 0.0122, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| black);
    b.neckline(&whole, v, 0.0100, silver);
    b.collar(0.105, Vec2::new(0.092, 0.092), 0.20, 0.120, black, cloth(0x7a2028), Some((silver, 0.0030)));
    hands(&mut b, tan, 0.55);
    b.boots(0.013, 0.84, leather(0x26242e), sole(), None);
    let mut boots = Field::default();
    b.feet(&mut boots, 0.013, 0.84);
    // Arms and legs.
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        for (i, (p, q, t, r)) in [(a, e, 0.36f32, 0.050f32), (a, e, 0.60, 0.047), (a, e, 0.84, 0.045), (e, w, 0.26, 0.044), (e, w, 0.48, 0.040), (e, w, 0.70, 0.036)].into_iter().enumerate() {
            strap(&mut b, &bare, p, q, t, r, 0.026, 0.006 * (i % 3) as f32 - 0.006, hide[(i * 2 + s) % 5], if i % 2 == 0 { silver } else { brass });
        }
        let (t, k, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        for (i, u) in [0.30f32, 0.50, 0.70].into_iter().enumerate() {
            strap(&mut b, &pants, t, k, u, 0.075, 0.032, if i % 2 == 0 { 0.012 } else { -0.012 }, hide[(i + s * 2) % 5], if i % 2 == 0 { brass } else { silver });
        }
        for (i, u) in [0.24f32, 0.48, 0.72].into_iter().enumerate() {
            strap(&mut b, &boots, k, f, u, 0.062, 0.026, 0.0, hide[(i * 3 + s + 1) % 5], silver);
        }
    }
    // Two across the chest, three round the hips, and none of them level.
    for (x, i) in [(1.0f32, 0usize), (-1.0, 3)] {
        let way = [v3(-0.130, h.y + 0.055, -0.145), v3(0.0, lerp(h.y + 0.05, n.y, 0.50), -0.175), v3(0.110, n.y - 0.050, -0.130), v3(0.130, n.y - 0.004, -0.050), v3(0.130, n.y + 0.002, 0.020), v3(0.108, n.y - 0.050, 0.130), v3(0.0, lerp(h.y + 0.05, n.y, 0.52), 0.160), v3(-0.130, h.y + 0.055, 0.140)];
        let line: Vec<Vec3> = (0..=44).map(|i| curve(&way, i as f32 / 44.0) * v3(x, 1.0, 1.0)).collect();
        b.band(&whole, &line, 0.030, 0.0060, if x > 0.0 { 0.0020 } else { 0.0075 }, hide[i]);
        b.buckle(&whole, v3(x * 0.050, lerp(h.y, n.y, 0.70), -0.20), 0.0170, 0.0200, if x > 0.0 { 0.0095 } else { 0.0150 }, brass);
    }
    let mut waist = whole.clone();
    waist.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS || THIGH.contains(&p.bone)));
    for (i, (dy, lean, w)) in [(0.045f32, 0.0f32, 0.040f32), (0.010, 0.040, 0.034), (-0.022, -0.046, 0.034)].into_iter().enumerate() {
        let line: Vec<Vec3> = (0..=36).map(|j| { let a = j as f32 / 36.0 * TAU; h + v3(a.sin() * 0.20, dy + lean * a.sin(), a.cos() * 0.17) }).collect();
        b.band(&waist, &line, w, 0.0062, 0.0020 + 0.0045 * i as f32, hide[[1, 0, 2][i]]);
        b.buckle(&waist, h + v3([0.0f32, 0.060, -0.065][i], dy + lean * [0.0f32, 0.30, -0.32][i], -0.22), w * 0.50, w * 0.60, 0.010 + 0.0045 * i as f32, [silver, brass, silver][i]);
    }
    // The last one was too long. It has been following him since the gate.
    let p = h + v3(-0.165, -0.020, 0.040);
    b.ribbon(HIPS, p, v3(-0.20, -1.0, 0.22).normalize(), v3(0.2, 0.0, 1.0).normalize(), 0.62, (0.030, 0.030), 5, hide[3], 0.5);
    b
}

// ---------------------------------------------------------------- A robe that sweeps

/// It has seventeen points of spirit and a train of a metre and a half. The street behind her is clean.
pub(crate) fn passer1() -> Body {
    let mut b = Body::new(Build { leg: 1.17, torso: 0.92, arm: 1.00, shoulders: 0.74, hips: 0.92, head: 1.22, low: 0.006, bulk: 0.70, scale: 0.98 });
    b.coarse *= CROWD;
    let (plum, cream, gilt) = (cloth(0x6f3f8c), cloth(0xf0e4d4), cloth(0xe9b949));
    let robe = top(&b, &Top { g: 0.016, female: 0.80, sleeve: 0.86, cuff: 0.048, bare: false });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let pants = legs(&b, -0.018);
    for f in [&robe, &pants] {
        b.occlude(f);
    }
    let pale = 0xf6ddd2;
    b.face(&Face { iris: [0x4a2a86, 0xc79bff], line: 0x2a1c30, skin: pale, tilt: 0.20, soft: 0.22, lash: 0.42, flick: 0.36, eye: [35.5, -12.0, 22.0, 13.0], brow: [22.0, 20.0, 1.9, 0.12, 0.13], lips: 0xb03a5a, mouth: [-65.0, 12.0, 0.03, 0.85], ..Face::lady() });
    let mut locks = curtain(70.0);
    locks.extend(both(&[l([14.0, 74.0], [30.0, 8.0, 90.0], 11.0, 14.0, 8.0), l([24.0, 74.0], [52.0, -10.0, 74.0], 12.0, 15.0, 9.0), l([40.0, 72.0], [72.0, -60.0, 50.0], 13.0, 15.0, 7.0), l([58.0, 70.0], [84.0, -200.0, 26.0], 13.0, 14.0, 4.0).split(2, 11.0), l([84.0, 72.0], [92.0, -60.0, -10.0], 15.0, 14.0, 4.0)]));
    let hair = Hair { root: 0x1d1726, tip: 0x5a4470, full: 11.0, part: 0.01, ..Hair::default() };
    b.hair(&hair, &locks);
    let (c, hs) = (b.head(), b.build.head);
    for x in [-1.0f32, 1.0] {
        b.mane(&hair, c + v3(x * 0.045, -0.030, 0.092) * hs, v3(x * 0.06, -0.985, 0.13).normalize(), v3(x * 0.30, 0.13, 0.95).normalize(), 0.62, 0.052, 4, 2.0, 0.0);
    }
    // A comb like a small gate, with two moons.
    let mut m = Builder::new();
    m.with(steel(0xe9b949, 0.26));
    let arc: Vec<Vec3> = (0..=16).map(|i| { let a = lerp(-62.0, 62.0, i as f32 / 16.0); c + over(180.0 + a * 0.9, 58.0 - a.abs() * 0.10, 14.0) * hs }).collect();
    m.tube(&arc, &[0.0060 * hs; 17], 7, 1.0, Vec3::Y, true);
    for i in 0..5 {
        let p = arc[2 + i * 3];
        let up = (p - c).normalize();
        m.tube(&[p, p + up * 0.045 * hs * [0.7, 1.0, 1.25, 1.0, 0.7][i]], &[0.0045 * hs, 0.0008], 6, 1.0, Vec3::Z, true);
    }
    b.attach(HEAD, m);
    let folds = b.creases(0.0056);
    b.wear(&pants, 0.0170, 0.04, &|_, _| cream);
    b.wear_folded(&robe, 0.0126, 0.045, Some(&folds), &|_, _| plum);
    b.elbows(&robe, plum);
    let throat: Vec<Vec3> = (0..=18).map(|i| { let u = i as f32 / 9.0 - 1.0; v3(u * 0.070, n.y - 0.020 - 0.190 * (1.0 - u.abs()), -0.3) }).collect();
    b.band(&robe, &throat, 0.022, 0.0040, 0.0008, gilt);
    b.collar(0.120, Vec2::new(0.082, 0.082), 0.34, 0.170, plum, gilt, Some((gilt, 0.0030)));
    hands_from(&mut b, pale, 0.24, 0.86);
    belt(&mut b, &robe, 0.050, 0.075, gilt, None);
    for s in 0..2 {
        // Sleeves that end where her knees do.
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        b.band(&robe, &hoop(e, w, 0.82, 0.12, 0.0, 0.0, 22), 0.0140, 0.0036, 0.0006, gilt);
        let d = (w - e).normalize();
        b.ribbon(FORE[s], e.lerp(w, 0.60) + v3(0.0, -0.040, 0.0), v3(SIDE[s] * 0.10, -1.0, 0.10).normalize(), d, 0.46, (0.130, 0.200), 4, plum.tint(0.92), 0.05);
    }
    // Under it an ordinary skirt, so that nobody sees that she walks like everybody else.
    skirt(&mut b, 0.0, 1.0, 0.030, 0.030, 0.0, cream, None);
    let first = b.rig.chains.len();
    let strings = [0.03f32, 0.17, 0.32, 0.44, 0.56, 0.68, 0.83, 0.97];
    let links = 7;
    let (y0, r0) = (h.y + 0.026, Vec2::new(0.158, 0.128));
    let mut cords = Cord::folds(plum.tint(0.42), 0.0034, 9);
    // Moons over the hem, before the dust begins.
    for i in 0..9 {
        let u = (i as f32 + 0.5) / 9.0;
        cords.push(Cord { mat: gilt, r: 0.0048, path: (0..=12).map(|j| { let a = lerp(0.7, 5.6, j as f32 / 12.0); Vec2::new(u + a.cos() * 0.0165, 0.520 + a.sin() * 0.0150) }).collect(), taper: false });
    }
    let front = 0.455;
    b.sheet(
        &Sheet { parent: HIPS, cols: 52, rows: 26, strings: &strings, links, hold: 0.05, stiff: 5.0, drag: 3.6, gravity: 0.8, wind: 0.15, keep: Keep::Legs(0.030), swing: 0.9, outside: plum, inside: cloth(0x3a2148), trim: Some((gilt.tint(0.72), 0.0060)), shade: |_, v| lerp(1.0, 0.66, smoothstep(0.66, 1.0, v)), size: Vec2::new(2.2, 1.9), flip: true, cords: &cords, ..Sheet::default() },
        &move |u, v| {
            let t = lerp(-front, front, u) * TAU;
            let (sn, cs) = t.sin_cos();
            // How far it goes on behind when it has reached the ground.
            let train = 1.30 * smoothstep(-0.30, 1.0, cs).powf(1.4) + 0.05;
            let high = y0 - 0.016;
            let d = v * (high + train);
            let fold = 1.0 + 0.05 * saturate(d) * ((t * 9.0).cos() + 0.3 * (t * 18.0).cos());
            if d < high {
                let k = d / high;
                let r = r0.lerp(Vec2::new(0.360, 0.330), k.powf(1.15)) * fold;
                v3(sn * r.x, y0 - d + 0.02 * k * k * k, cs * r.y)
            } else {
                let g = d - high;
                v3(sn * (0.360 * fold + 0.16 * g), 0.018 + 0.010 * (g * 9.0 + t * 5.0).sin().max(0.0), cs * 0.330 * fold + g * 0.96)
            }
        },
    );
    // What a street has to offer.
    let joint = |b: &Body, k: usize| b.rig.chain_base(first + k) + links as u8 - 1;
    for (k, x, z, what) in [(2usize, -0.260f32, 1.12f32, 0u8), (3, -0.060, 1.38, 1), (4, 0.130, 1.30, 2), (5, 0.300, 1.02, 0), (3, -0.150, 1.52, 3), (4, 0.020, 1.50, 0)] {
        let mut m = Builder::new();
        m.at(v3(x, 0.036, z), Quat::from_rotation_y(x * 9.0) * Quat::from_rotation_x(0.14));
        match what {
            0 => {
                m.with(cloth([0xc8742c, 0xd9a02e, 0x9a4a26][(k + (z * 10.0) as usize) % 3]));
                m.tuft(v3(-0.050, 0.0, 0.0), Vec3::X, Vec3::Y, 0.105, 0.030, 0.12);
            }
            1 => {
                // A flyer for a guild that is looking for members.
                m.with(cloth(0xf4ecd4));
                m.cube(Vec3::ZERO, v3(0.060, 0.0014, 0.082), 0.0);
                m.with(cloth(0xc8402e));
                m.cube(v3(0.0, 0.0018, -0.050), v3(0.046, 0.0006, 0.0140), 0.0);
                m.with(cloth(0x5a4a42));
                for (z, w) in [(-0.016f32, 0.044f32), (0.006, 0.038), (0.028, 0.044), (0.050, 0.026)] {
                    m.cube(v3(0.0, 0.0018, z), v3(w, 0.0006, 0.0030), 0.0);
                }
            }
            2 => {
                // Somebody's left shoe.
                m.with(leather(0x7a5236));
                m.at(v3(0.0, 0.020, 0.0), Quat::IDENTITY);
                m.blob(2, |d| d * v3(0.034, 0.026, 0.082) + v3(0.0, 0.016 * d.z.max(0.0), 0.0));
                m.pop();
                m.with(cloth(0x2a2024));
                m.at(v3(0.0, 0.050, 0.046), Quat::IDENTITY);
                m.disc(0.0, 0.024, 12, true);
                m.pop();
            }
            _ => {
                m.with(cloth(0xf4f1ea));
                m.tuft(v3(0.0, 0.0, -0.070), Vec3::Z, Vec3::Y, 0.170, 0.021, 0.16);
            }
        }
        m.pop();
        let at = joint(&b, k);
        b.attach(at, m);
    }
    b
}

// ---------------------------------------------------------------- Full plate and flip-flops

/// Boots are the only slot that drops nothing below level forty.
pub(crate) fn passer2() -> Body {
    let mut b = Body::new(Build { leg: 1.10, torso: 0.98, arm: 1.02, shoulders: 1.06, hips: 0.92, head: 1.16, low: 0.0, bulk: 0.94, scale: 1.02 });
    b.coarse *= CROWD;
    let k = b.build.bulk;
    let (plate, edge, mail) = (steel(0x8fa6cc, 0.30), steel(0xe3b14c, 0.26), cloth(0x39415a));
    let blue = cloth(0x2f5fb0);
    let (n, h, chest) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let mut under = Field::default();
    b.torso(&mut under, 0.006, 0.0);
    b.sleeves(&mut under, 0.005, 0.0, 1.0);
    b.legs(&mut under, 0.004);
    // It ends above the ankle. Everything does.
    under.carve_block(v3(0.0, -0.32, 0.0), v3(1.0, 0.47, 1.0), Quat::IDENTITY, 0.004);
    let mut cuirass = Field::default();
    b.torso(&mut cuirass, 0.026, 0.0);
    cuirass.ball(CHEST, chest + v3(0.0, 0.080, -0.070), v3(0.130, 0.130, 0.080) * k, 0.06);
    for s in 0..2 {
        cuirass.carve(b.j(ARM[s]) + v3(SIDE[s] * 0.060, -0.030, 0.0), v3(0.080, 0.116, 0.2), Quat::IDENTITY, 0.008);
    }
    cuirass.carve(n + v3(0.0, 0.052, -0.02), v3(0.082, 0.085, 0.095), Quat::IDENTITY, 0.01);
    cuirass.carve_block(v3(0.0, h.y - 0.180, 0.0), v3(0.30, 0.20, 0.4), Quat::IDENTITY, 0.004);
    let mut limbs = Field::default();
    let mut fists = Field::default();
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        limbs.limb(ARM[s], a.lerp(e, 0.30), a.lerp(e, 0.84), 0.061 * k, 0.054 * k, 0.004);
        limbs.limb(FORE[s], e.lerp(w, 0.18), e.lerp(w, 0.94), 0.056 * k, 0.046 * k, 0.004);
        let (t, q, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        limbs.limb(THIGH[s], t.lerp(q, 0.14), t.lerp(q, 0.86), 0.099 * k, 0.073 * k, 0.004);
        limbs.limb(SHIN[s], q.lerp(f, 0.14), q.lerp(f, 0.80), 0.067 * k, 0.057 * k, 0.004);
        limbs.ball(SHIN[s], q.lerp(f, 0.34) + v3(0.0, 0.0, 0.018), v3(0.055, 0.100, 0.055) * k, 0.03);
        b.hand(&mut fists, s, 0.70, 0.0055, 0);
        b.hand(&mut fists, s, 0.70, 0.0, 1);
    }
    let mut feet = Field::default();
    b.feet(&mut feet, -0.004, 0.30);
    for f in [&under, &cuirass, &limbs, &feet] {
        b.occlude(f);
    }
    let rosy = 0xf0c0a0;
    b.face(&Face { iris: [0x1c5a86, 0x7ccdf6], line: 0x5a3a18, skin: rosy, jaw: 1.08, chin: 1.02, eye: [34.0, -10.5, 20.0, 11.4], soft: 0.4, tilt: 0.04, brow: [19.0, 20.0, 5.0, 0.02, 0.12], mouth: [-75.0, 17.5, 0.20, 0.0], ..Face::default() });
    let mut locks = pointed(tufts(back(8, [94.0, 266.0], 30.0, -70.0, 92.0, 19.0, 9.0), 2, 20.0));
    locks.extend(pointed(both(&[lock([64.0, 22.0], [74.0, -40.0, 28.0], 10.0, 7.0), lock([80.0, 24.0], [84.0, -34.0, 4.0], 13.0, 9.0)])));
    locks.extend(fall([170.0, 72.0], &[[-64.0, -20.0, 10.0, -5.0], [-50.0, 6.0, 12.0, -6.0], [-34.0, 20.0, 12.0, -6.0], [-17.0, 27.0, 12.0, -4.0], [0.0, 22.0, 12.0, 4.0], [17.0, 28.0, 12.0, 5.0], [34.0, 18.0, 12.0, 6.0], [50.0, 4.0, 12.0, 6.0], [64.0, -22.0, 10.0, 5.0]], 17.0));
    b.hair(&Hair { root: 0xa8742c, tip: 0xf6cf74, full: 13.0, ..Hair::default() }, &locks);
    b.wear(&under, 0.0170, 0.04, &|_, _| mail);
    b.wear(&cuirass, 0.0130, 0.035, &|_, _| plate);
    b.wear(&limbs, 0.0130, 0.010, &|_, _| plate);
    b.wear(&fists, 0.0090, 0.008, &|_, _| plate);
    // Engraved, polished, and paid for in four instalments.
    let keel: Vec<Vec3> = (0..=14).map(|i| v3(0.0, lerp(n.y - 0.060, h.y + 0.050, i as f32 / 14.0), -0.4)).collect();
    b.band(&cuirass, &keel, 0.0110, 0.0050, 0.0010, edge);
    for (w, y, d) in [(0.140f32, n.y - 0.075, 0.075f32), (0.128, n.y - 0.170, 0.065), (0.112, n.y - 0.250, 0.050)] {
        let line: Vec<Vec3> = (0..=20).map(|i| { let u = i as f32 / 10.0 - 1.0; v3(u * w, y - d * (1.0 - u.abs().powf(1.4)), -0.4) }).collect();
        b.band(&cuirass, &line, 0.0085, 0.0045, 0.0010, edge);
    }
    b.collar(0.066, Vec2::new(0.100, 0.100), 0.12, 0.030, plate, plate.tint(0.4), Some((edge, 0.0040)));
    let lip = 0.0044;
    for s in 0..2 {
        let x = SIDE[s];
        b.pauldron(s, 1.20, plate, edge);
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        let d = (w - a).normalize();
        let (t, q, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        b.cap(FORE[s], e + v3(0.0, 0.0, 0.020), Vec3::splat(0.066) * k, Quat::from_rotation_x(1.2), 0.20, 0.0034, plate, edge);
        b.cap(SHIN[s], q + v3(0.0, 0.004, -0.030), v3(0.070, 0.066, 0.074) * k, Quat::from_rotation_x(-1.35), 0.20, 0.0036, plate, edge);
        for (p, r) in [(e.lerp(w, 0.92), 0.052), (a.lerp(e, 0.80), 0.064)] {
            let sx = d.cross(Vec3::Z).normalize();
            let path: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; p + (sx * a.cos() + Vec3::Z * a.sin()) * r * 1.3 * k }).collect();
            b.band(&limbs, &path, 0.0130, 0.0045, 0.0030, edge);
        }
        for (p, r) in [(q.lerp(f, 0.775), 0.062), (t.lerp(q, 0.84), 0.080)] {
            b.band(&limbs, &ring(p, p.y, Vec2::splat(r * 1.3 * k), 0.0, 1.0, 18), 0.0160, 0.0050, 0.0030, edge);
        }
        b.leaf(THIGH[s], t + v3(x * 0.100, 0.082, 0.008) * k, v3(x * 0.34, -0.94, 0.03), v3(x, 0.25, 0.0), Leaf { len: 0.260 * k, w: 0.092 * k, drop: 0.050 * k, curl: 0.06 }, lip, plate, edge);
        b.leaf(THIGH[s], t + v3(x * 0.030, 0.082, -0.094) * k, v3(x * 0.18, -0.96, -0.20), v3(x * 0.40, 0.15, -0.90), Leaf { len: 0.240 * k, w: 0.084 * k, drop: 0.046 * k, curl: 0.06 }, lip, plate, edge);
    }
    b.band(&cuirass, &ring(h, h.y + 0.030, Vec2::new(0.20, 0.17) * k, 0.0, 1.0, 32), 0.030, 0.0065, 0.0010, leather(0x4a2f20));
    b.buckle(&cuirass, h + v3(0.0, 0.030, -0.2), 0.020, 0.022, 0.010, edge);
    b.cape(&Cape { top: -0.045, hem: 0.24, wide: 0.86, hem_w: 0.36, back: 0.150, folds: 9.0, cols: 22, strings: 4, links: 5, stiff: 1.4, wind: 0.8, outside: blue, inside: cloth(0x1c3666), trim: Some((edge, 0.0044)), shade: |_, _| 1.0, rag: 0.0, roll: 0.018, cords: Cord::drape(blue, 0.024, 3) });
    // ---- And then the feet
    b.wear(&feet, 0.0098, 0.02, &|_, _| skin(rosy));
    let pink = Mat::hex(0xff5f8f, layer::NONE, 0.42);
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        let mut soles = Field::default();
        soles.limb(FOOT[s], v3(a.x, 0.012, a.z + 0.036), v3(t.x, 0.012, t.z), 0.042, 0.047, 0.03);
        soles.ball(TOE[s], v3(t.x, 0.012, t.z - 0.034), v3(0.047, 0.030, 0.066), 0.03);
        soles.carve_block(v3(a.x, 0.020 + 0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
        soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
        b.wear(&soles, 0.0100, 0.02, &|p, _| if p.y > 0.013 { Mat::hex(0xffe25a, layer::NONE, 0.6) } else { pink });
        // Two straps that meet between the toes, and a flower on each, because they were on offer.
        let mut m = Builder::new();
        m.with(pink);
        let mid = v3(t.x - SIDE[s] * 0.012, 0.050, t.z - 0.052);
        for x in [-1.0f32, 1.0] {
            m.tube(&[mid + v3(0.0, -0.012, -0.006), mid + v3(x * 0.020, 0.010, 0.024), v3(t.x + x * 0.044, 0.052, t.z + 0.022), v3(a.x + x * 0.046, 0.022, t.z + 0.062)], &[0.0060, 0.0078, 0.0082, 0.0070], 7, 0.6, Vec3::Y, true);
        }
        m.with(cloth(0xffffff));
        for i in 0..6 {
            let q = i as f32 / 6.0 * TAU;
            m.tuft(mid + v3(0.0, 0.010, 0.0), v3(q.sin(), 0.15, q.cos()), Vec3::Y, 0.022, 0.0085, 0.2);
        }
        m.with(cloth(0xffc83a));
        m.at(mid + v3(0.0, 0.013, 0.0), Quat::IDENTITY);
        m.blob(1, |d| d * v3(0.0062, 0.0045, 0.0062));
        m.pop();
        b.attach(TOE[s], m);
    }
    b
}

// ---------------------------------------------------------------- A hat like a mushroom

/// It gives two points against rain and rather more against conversation.
pub(crate) fn passer3() -> Body {
    let mut b = Body::new(Build { leg: 1.00, torso: 0.90, arm: 0.96, shoulders: 0.74, hips: 0.94, head: 1.34, low: 0.014, bulk: 0.77, scale: 0.91 });
    b.coarse *= CROWD;
    let (moss, bark, cream) = (cloth(0x6f8a3e), cloth(0x7a5a3a), cloth(0xf2e6cc));
    let coat = top(&b, &Top { g: 0.022, female: 0.4, sleeve: 0.90, cuff: 0.024, bare: false });
    let pants = legs(&b, 0.014);
    for f in [&coat, &pants] {
        b.occlude(f);
    }
    let warm = 0xe8b68c;
    b.face(&Face { iris: [0x4a3410, 0xd8a840], line: 0x4a2c18, skin: warm, eye: [36.0, -14.0, 22.0, 15.8], soft: 0.72, tilt: -0.04, brow: [24.0, 16.0, 3.4, -0.10, 0.18], mouth: [-63.0, 11.0, 0.10, 0.2], chin: 0.84, tip: -44.0, nose: 0.7, blush: 0.6, grace: 0.7, ..Face::lady() });
    let hair = Hair { root: 0x8a4a20, tip: 0xdc9450, full: 4.0, body: 6.0, ..Hair::default() };
    let mut locks = pointed(tufts(back(8, [96.0, 264.0], 16.0, -84.0, 98.0, 17.0, 10.0), 2, 20.0));
    locks.extend(both(&[l([62.0, 24.0], [78.0, -72.0, 32.0], 11.0, 11.0, -4.0).split(2, 11.0), l([78.0, 22.0], [90.0, -66.0, 6.0], 14.0, 12.0, 4.0).split(2, 14.0).flip(8.0)]));
    locks.extend(pointed(swept(&[[-64.0, -26.0, 10.0], [-48.0, -4.0, 12.0], [-30.0, 4.0, 13.0], [-11.0, 0.0, 13.0], [9.0, 6.0, 13.0], [28.0, -2.0, 13.0], [47.0, 0.0, 12.0], [63.0, -24.0, 10.0]], 0.0, 7.0, 0.70, 0.08)));
    b.hair(&hair, &locks);
    let (c, hs) = (b.head(), b.build.head);
    for x in [-1.0f32, 1.0] {
        b.braid(&hair, c + v3(x * 0.070, -0.050, 0.020) * hs, v3(x * 0.12, -0.96, -0.24).normalize(), v3(x * 0.40, 0.20, -0.89).normalize(), 0.30, 0.030, cloth(0xb8382a));
    }
    // ---- The hat: a cap as wide as an umbrella, gills below it, and somebody who lives there.
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_z(-0.05) * Quat::from_rotation_x(0.09), c + v3(0.0, 0.050, 0.008) * hs));
    let shape = [(0.300f32, 0.010f32), (0.306, 0.024), (0.292, 0.052), (0.254, 0.088), (0.196, 0.122), (0.130, 0.146), (0.070, 0.158), (0.036, 0.166), (0.0, 0.169)];
    let cap = |u: f32, t: f32| {
        let f = t * 8.0;
        let i = (f as usize).min(7);
        let (r, y) = (lerp(shape[i].0, shape[i + 1].0, f - i as f32), lerp(shape[i].1, shape[i + 1].1, f - i as f32));
        let a = u * TAU;
        let wave = 1.0 + 0.030 * (a * 3.0 + 0.5).sin() * (1.0 - t);
        v3(a.sin() * r * wave, y + 0.014 * (a * 2.0 + 1.0).sin() * (1.0 - t), a.cos() * r * wave)
    };
    let tawny = cloth(0xc77a3c);
    m.with(tawny);
    grid(&mut m, &(0..=16).map(|j| (0..=56).map(|i| cap(i as f32 / 56.0, j as f32 / 16.0)).collect()).collect::<Vec<Vec<Vec3>>>(), &|p| p + v3(0.0, 0.06, 0.0));
    // Scales, in rings, darker towards the middle.
    for (ring_, (t, n, r)) in [(0.24f32, 15usize, 0.021f32), (0.44, 11, 0.022), (0.62, 8, 0.020), (0.79, 5, 0.016)].into_iter().enumerate() {
        for i in 0..n {
            let u = (i as f32 + 0.5 * (ring_ % 2) as f32 + 0.16 * ((i * 7) % 5) as f32 / 5.0) / n as f32;
            let p = cap(u, t);
            let (du, dt) = (cap(u + 0.01, t) - p, cap(u, t + 0.02) - p);
            let nn = du.cross(dt).normalize();
            let nn = if nn.y < 0.0 { -nn } else { nn };
            m.at(p + nn * 0.001, Quat::from_rotation_arc(Vec3::Y, nn) * Quat::from_rotation_y(i as f32 * 1.7));
            m.with(tawny.tint([0.50, 0.44, 0.38, 0.34][ring_]));
            let k = r * (0.75 + 0.5 * ((i * 5 + ring_) % 4) as f32 / 4.0);
            m.push(Mat4::from_scale(v3(1.0, 1.0, 0.72)));
            m.lathe(&[(0.0, 0.0056), (k * 0.6, 0.0046), (k, 0.0)], 7, true);
            m.pop();
            m.pop();
        }
    }
    // Gills: folds of cream from the rim to the band.
    for i in 0..52 {
        let (u0, u1) = (i as f32 / 52.0, (i + 1) as f32 / 52.0);
        let um = (u0 + u1) * 0.5;
        let rim = |u: f32, y: f32| cap(u, 0.0) * v3(0.985, 1.0, 0.985) + Vec3::Y * y;
        let hub = |u: f32, y: f32| { let a = u * TAU; v3(a.sin() * 0.102, 0.016 + y, a.cos() * 0.102) };
        m.with(cream.tint(0.92));
        m.quad(rim(u0, 0.004), hub(u0, 0.006), hub(um, -0.012), rim(um, -0.004));
        m.with(cream.tint(0.70));
        m.quad(rim(um, -0.004), hub(um, -0.012), hub(u1, 0.006), rim(u1, 0.004));
    }
    m.with(tawny.tint(0.72));
    m.tube(&(0..=56).map(|i| cap(i as f32 / 56.0, 0.0)).collect::<Vec<_>>(), &[0.0062; 57], 6, 1.0, Vec3::Y, false);
    m.with(cream);
    m.lathe(&[(0.1040, -0.012), (0.1090, -0.004), (0.1060, 0.016)], 30, true);
    // The snail was here first.
    let p = cap(0.60, 0.34);
    m.at(p, Quat::from_rotation_y(0.60 * TAU) * Quat::from_rotation_x(0.62));
    m.with(cloth(0xe0c89a));
    m.tube(&[v3(-0.040, 0.004, 0.0), v3(-0.010, 0.0060, 0.0), v3(0.024, 0.0070, 0.0), v3(0.036, 0.022, 0.0), v3(0.046, 0.030, 0.0)], &[0.0016, 0.0074, 0.0084, 0.0064, 0.0058], 7, 0.9, Vec3::Y, true);
    for z in [-1.0f32, 1.0] {
        m.tube(&[v3(0.046, 0.032, z * 0.003), v3(0.054, 0.048, z * 0.008)], &[0.0016, 0.0022], 5, 1.0, Vec3::Y, true);
    }
    m.with(cloth(0x8c3a4a));
    let spiral: Vec<Vec3> = (0..=30).map(|i| { let t = i as f32 / 30.0; let a = t * 11.0; let r = lerp(0.0175, 0.0020, t); v3(-0.004 + a.cos() * r, 0.0270 + a.sin() * r, 0.0) }).collect();
    m.tube(&spiral, &(0..=30).map(|i| lerp(0.0110, 0.0050, i as f32 / 30.0)).collect::<Vec<_>>(), 7, 1.0, Vec3::Z, true);
    m.pop();
    m.pop();
    b.attach(HEAD, m);
    // ---- Everything below the hat tries not to compete with it
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0150, 0.04, Some(&folds), &|_, _| bark);
    b.trousers(&pants, bark);
    b.wear_folded(&coat, 0.0128, 0.045, Some(&folds), &|_, _| moss);
    b.seams(&coat, moss, true, &[0.84]);
    b.elbows(&coat, moss);
    // A ruff, like the ring on a stem.
    let ruff: Vec<Cord> = Cord::folds(cream.tint(0.60), 0.0026, 9);
    b.capelet(0.050, cream, cream.tint(0.6), (cream.tint(0.72), 0.0036), &ruff);
    hands_from(&mut b, warm, 0.30, 0.86);
    lined(&mut b, 0.0, 1.0, 0.520, 0.060, 0.0, moss, bark, Some((bark, 0.0040)), [Cord::folds(moss.tint(0.42), 0.0030, 8), vec![Cord::zigzag(cream, 0.0030, (0.84, 0.93), 18)]].concat());
    belt(&mut b, &coat, 0.040, 0.040, leather(0x5a3d28), Some(steel(0xb98a3c, 0.34)));
    // Three small ones have begun to grow on her shoulder. She has given them names.
    let a = b.j(ARM[R]);
    let mut m = Builder::new();
    for (x, z, k) in [(-0.050f32, 0.010f32, 1.0f32), (-0.024, -0.026, 0.72), (-0.078, 0.034, 0.60)] {
        m.at(a + v3(x, 0.070, z), Quat::from_rotation_z(-x * 3.0 - 0.3));
        m.push(Mat4::from_scale(Vec3::splat(k)));
        m.with(cream);
        m.lathe(&[(0.0100, -0.012), (0.0070, 0.020), (0.0080, 0.044)], 8, false);
        m.with(tawny);
        m.lathe(&rounded(&[(0.0060, 0.036), (0.0290, 0.034), (0.0260, 0.052), (0.0130, 0.062), (0.0, 0.064)], 8), 12, false);
        m.pop();
        m.pop();
    }
    b.attach(CLAV[R], m);
    b.boots(0.013, 0.58, leather(0x6a4a30), sole(), None);
    b
}

// ---------------------------------------------------------------- Every dye there is

const DYES: [u32; 8] = [0xff5a9e, 0xf2463a, 0xff9a2e, 0xffdf3a, 0x86d840, 0x2ccfc0, 0x3f82ff, 0xa060ff];

/// The dyer in Threshold has a rule: no more than one pot a day. This took eight days.
pub(crate) fn passer4() -> Body {
    let mut b = Body::new(Build { leg: 1.08, torso: 0.93, arm: 0.99, shoulders: 0.84, hips: 0.90, head: 1.26, low: 0.004, bulk: 0.79, scale: 0.95 });
    b.coarse *= CROWD;
    let dye = |i: usize| cloth(DYES[i % 8]);
    let shirt = top(&b, &Top { g: 0.014, female: 0.3, sleeve: 0.92, cuff: 0.014, bare: false });
    let vest = top(&b, &Top { g: 0.024, female: 0.3, sleeve: 0.0, cuff: 0.0, bare: true });
    let pants = legs(&b, 0.014);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    for f in [&shirt, &pants, &vest] {
        b.occlude(f);
    }
    let brown = 0x9c6844;
    b.face(&Face { iris: [0x3f82ff, 0xffdf3a], line: 0x24161a, skin: brown, eye: [35.5, -12.5, 22.0, 14.6], soft: 0.40, tilt: 0.12, brow: [21.0, 20.0, 3.8, 0.10, 0.16], mouth: [-67.0, 18.0, 0.22, 0.2], chin: 0.90, tip: -47.0, nose: 0.85, grace: 0.5, ..Face::default() });
    // Hair in eight parts.
    b.hair(&Hair { root: 0xc83a7c, tip: 0xff7ab4, full: 14.0, ..Hair::default() }, &[]);
    let mut all = pointed(tufts(back(8, [92.0, 268.0], 34.0, -80.0, 98.0, 21.0, 13.0), 2, 24.0)).into_iter().map(|k| k.flip(12.0)).collect::<Vec<_>>();
    all.extend(pointed(tufts(wild(8, [88.0, 272.0], 60.0, -18.0, 122.0, 22.0, 18.0), 2, 28.0)).into_iter().map(|k| k.flip(12.0)));
    all.extend(both(&[l([62.0, 38.0], [77.0, -60.0, 32.0], 10.0, 12.0, -4.0), l([80.0, 52.0], [98.0, -34.0, 8.0], 17.0, 16.0, 6.0).split(2, 20.0).flip(10.0)]));
    all.extend(fall([172.0, 72.0], &[[-65.0, -24.0, 11.0, -6.0], [-50.0, 0.0, 13.0, -7.0], [-34.0, 10.0, 13.0, -7.0], [-17.0, -4.0, 13.0, -6.0], [0.0, 12.0, 13.0, 4.0], [17.0, -2.0, 13.0, 6.0], [34.0, 12.0, 13.0, 7.0], [50.0, -2.0, 13.0, 7.0], [65.0, -26.0, 11.0, 6.0]], 17.0));
    for (i, c) in DYES.iter().enumerate() {
        let mine: Vec<Lock> = all.iter().enumerate().filter(|(k, _)| k % 8 == i).map(|(_, k)| *k).collect();
        let deep = { let ch = |s: u32| ((c >> s & 255) as f32 * 0.66) as u32; ch(16) << 16 | ch(8) << 8 | ch(0) };
        b.hair(&Hair { root: deep, tip: *c, full: 14.0, cap: false, ..Hair::default() }, &mine);
    }
    let folds = b.creases(0.0060);
    // One leg, one sleeve and one boot at a time, so that no pot goes to waste.
    b.wear_folded(&pants, 0.0145, 0.04, Some(&folds), &|p, _| if p.x > 0.0 { dye(6) } else { dye(4) });
    b.trousers(&pants, dye(6).tint(0.8));
    b.wear_folded(&shirt, 0.0128, 0.04, Some(&folds), &|p, _| if p.x > 0.0 { dye(3) } else { dye(0) });
    b.elbows(&shirt, dye(2));
    b.wear_folded(&vest, 0.0126, 0.045, Some(&|p| folds(p) * 0.6), &|p, _| if p.x > 0.0 { dye(5) } else { dye(7) });
    // Where two colours meet there is a braid in a third.
    for z in [-0.35f32, 0.35] {
        let mid: Vec<Vec3> = (0..=14).map(|i| v3(0.0, lerp(h.y + 0.020, n.y - 0.044, i as f32 / 14.0), z)).collect();
        b.band(&vest, &mid, 0.0200, 0.0042, 0.0040, dye(1));
        let mid: Vec<Vec3> = (0..=8).map(|i| v3(0.0, lerp(h.y - 0.090, h.y + 0.020, i as f32 / 8.0), z)).collect();
        b.band(&pants, &mid, 0.0140, 0.0034, 0.0030, dye(3));
    }
    buttons(&mut b, &vest, v3(0.0, n.y - 0.090, -0.3), v3(0.0, h.y + 0.080, -0.3), 5, 0.0125, dye(3));
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        for i in 0..4 {
            b.band(&shirt, &hoop(e, w, 0.20 + 0.18 * i as f32, 0.075, 0.0, 0.0, 20), 0.0200, 0.0028, 0.0008, dye(i * 2 + s + 1));
        }
        for i in 0..2 {
            let q = b.j(SHIN[s]) + v3(0.0, 0.110 + 0.080 * i as f32, 0.0);
            b.band(&pants, &ring(q, q.y, Vec2::splat(0.10), 0.0, 1.0, 20), 0.0240, 0.0028, 0.0008, dye(i * 3 + s + 2));
        }
    }
    hands_from(&mut b, brown, 0.35, 0.90);
    b.wound(0.066, 0.028, 0.010, dye(2));
    belt(&mut b, &vest, 0.040, 0.052, dye(0), Some(steel(0xe9b949, 0.28)));
    // A cape in seven stripes and one that was free.
    let stripes: Vec<Cord> = (0..8).map(|i| Cord { mat: dye(i), r: 0.0320, path: (0..=16).map(|k| Vec2::new((i as f32 + 0.5) / 8.0, lerp(0.02, 0.985, k as f32 / 16.0))).collect(), taper: false }).collect();
    b.cape(&Cape { top: -0.050, hem: 0.36, wide: 0.80, hem_w: 0.31, back: 0.140, folds: 8.0, cols: 24, strings: 4, links: 5, stiff: 1.3, wind: 0.9, outside: dye(7), inside: dye(3), trim: Some((dye(1), 0.0050)), shade: |_, _| 1.0, rag: 0.0, roll: 0.0, cords: stripes });
    let mut boots = Field::default();
    b.feet(&mut boots, 0.013, 0.60);
    b.occlude(&boots);
    b.wear(&boots, 0.0120, 0.03, &|p, _| if p.x > 0.0 { leather(DYES[1]) } else { leather(DYES[2]) });
    for s in 0..2 {
        let (q, f) = (b.j(SHIN[s]), b.j(FOOT[s]));
        let rim = f.lerp(q, 0.585);
        b.band(&boots, &ring(rim, rim.y, Vec2::splat(0.080), 0.0, 1.0, 18), 0.030, 0.0060, 0.0010, dye(5 + s * 2));
    }
    b
}

// ---------------------------------------------------------------- The starter shirt

/// Began this morning. The shirt is on back to front, and so far nobody has had the heart.
pub(crate) fn passer5() -> Body {
    let mut b = Body::new(Build { leg: 1.05, torso: 0.90, arm: 0.98, shoulders: 0.76, hips: 0.86, head: 1.32, low: 0.012, bulk: 0.73, scale: 0.90 });
    b.coarse *= CROWD;
    let (linen, string, brown) = (cloth(0xe8dcc0), cloth(0x9a7a50), cloth(0x7d6148));
    let shirt = top(&b, &Top { g: 0.022, female: 0.0, sleeve: 0.40, cuff: 0.024, bare: false });
    let whole = shirt.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let pants = legs(&b, 0.018);
    let fore = arms(&b, 1.30);
    for f in [&shirt, &pants] {
        b.occlude(f);
    }
    let fair = 0xf6d0b0;
    b.face(&Face { iris: [0x2a6a3a, 0x9ae07a], line: 0x4a2c18, skin: fair, jaw: 0.95, chin: 0.86, nose: 0.62, tip: -46.0, grace: 0.30, eye: [36.0, -14.0, 22.0, 17.0], soft: 0.70, tilt: 0.0, pupil: 1.0, brow: [25.0, 17.0, 3.6, -0.10, 0.20], mouth: [-64.0, 13.0, 0.18, 0.1], blush: 0.6, ..Face::default() });
    let mut locks = pointed(tufts(back(8, [94.0, 266.0], 40.0, -66.0, 94.0, 20.0, 11.0), 2, 20.0));
    locks.extend(both(&[l([64.0, 34.0], [76.0, -44.0, 30.0], 10.0, 10.0, -3.0), l([82.0, 46.0], [92.0, -28.0, 6.0], 16.0, 13.0, 5.0).split(2, 18.0).flip(6.0)]));
    locks.extend(fall([172.0, 72.0], &[[-65.0, -20.0, 11.0, -6.0], [-52.0, 14.0, 12.0, -7.0], [-36.0, 21.0, 12.0, -6.0], [-19.0, 17.0, 12.0, -5.0], [-1.0, 24.0, 12.0, 4.0], [17.0, 16.0, 12.0, 6.0], [35.0, 22.0, 12.0, 7.0], [52.0, 12.0, 12.0, 7.0], [65.0, -22.0, 11.0, 6.0]], 16.0));
    let hair = Hair { root: 0x5a3a20, tip: 0xa87444, full: 12.0, ..Hair::default() };
    b.hair(&hair, &locks);
    // Two leaves stand up on the crown. One has not to be told who is new.
    b.cowlick(&hair, -0.034, 0.036, 0.0100);
    b.cowlick(&hair, 0.036, 0.030, 0.0090);
    let folds = b.creases(0.0064);
    b.wear_folded(&pants, 0.0150, 0.04, Some(&folds), &|p, _| if p.y < 0.300 { skin(fair) } else { brown });
    b.trousers(&pants, brown);
    for s in 0..2 {
        let q = b.j(SHIN[s]) - v3(0.0, 0.112, 0.0);
        b.band(&pants, &ring(q, 0.312, Vec2::splat(0.090), 0.0, 1.0, 20), 0.022, 0.0050, 0.0008, brown.tint(0.80));
    }
    b.wear_folded(&shirt, 0.0126, 0.045, Some(&folds), &|_, _| linen);
    b.seams(&shirt, linen, true, &[]);
    b.elbows(&shirt, linen);
    b.turned(&shirt, 0.36, 0.036, linen.tint(1.06));
    b.wear(&fore, 0.0130, 0.03, &|_, _| skin(fair));
    palms(&mut b, fair, 0.30, 0.55, 0.0062);
    // The slit with its laces is where the shoulder blades are.
    let slit: Vec<Vec3> = (0..=10).map(|i| v3(0.0, lerp(n.y - 0.006, n.y - 0.170, i as f32 / 10.0), 0.4)).collect();
    b.band(&whole, &slit, 0.0200, 0.0014, 0.0008, skin(fair));
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = slit.iter().map(|p| *p + v3(x * 0.0125, 0.0, 0.0)).collect();
        b.band(&whole, &edge, 0.0072, 0.0036, 0.0010, linen.tint(0.80));
        for i in 0..4 {
            let y = n.y - 0.040 - 0.032 * i as f32;
            b.band(&whole, &(0..=6).map(|j| { let u = j as f32 / 3.0 - 1.0; v3(x * u * 0.0190, y - 0.012 * u, 0.4) }).collect::<Vec<_>>(), 0.0052, 0.0044, 0.0022, string);
        }
        let end: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0; v3(x * (0.016 + 0.020 * t), n.y - 0.150 - 0.080 * t, 0.4) }).collect();
        b.band(&whole, &end, 0.0050, 0.0044, 0.0020, string);
    }
    let collar: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; n + v3(a.sin() * 0.085, -0.010 + 0.010 * a.cos(), a.cos() * 0.090) }).collect();
    b.band(&whole, &collar, 0.0140, 0.0050, 0.0010, linen.tint(0.84));
    // And under the chin hangs the label.
    b.stud(&whole, v3(0.0, n.y - 0.040, -0.12), |m| {
        m.at(v3(0.004, -0.018, 0.0075), Quat::from_rotation_z(0.12) * Quat::from_rotation_x(-0.18));
        m.with(cloth(0xffffff));
        m.cube(Vec3::ZERO, v3(0.0165, 0.0215, 0.0011), 0.0);
        m.with(cloth(0xc8402e));
        m.at(v3(0.0, 0.0030, 0.0013), Quat::IDENTITY);
        m.tubes("1", 0.0170, false, 0.0016, true);
        m.pop();
        m.with(cloth(0x5a4a42));
        m.cube(v3(0.0, -0.0140, 0.0014), v3(0.0110, 0.0010, 0.0004), 0.0);
        m.pop();
    });
    skirt(&mut b, 0.0, 1.0, 0.690, 0.024, 0.0, linen, None);
    belt(&mut b, &shirt, 0.036, 0.018, string, None);
    b.ribbon(HIPS, h + v3(0.110, 0.030, -0.130), v3(0.10, -1.0, -0.20).normalize(), v3(1.0, 0.0, 0.5).normalize(), 0.20, (0.014, 0.014), 3, string, 0.5);
    b.boots(0.010, 0.20, leather(0x9a7a54), sole(), None);
    b
}
