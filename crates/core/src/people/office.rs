//! The people of the fourteenth floor, as they come in at nine: here the three who are somebody else
//! at night. The rest of the house is in `office_others.rs`.

use super::office_print::*;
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

pub(crate) use super::office_others::{bea, gwen, halvard, osman, sol};
pub use super::office_others::{halvard_beard, halvard_face, halvard_hair};

/// A lock as most of them are: it runs out into a point.
pub(super) fn strand(root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32) -> Lock {
    lock(root, tip, w, puff).bend(bend).fine()
}

/// Next desk: headphones, a cardigan two sizes too big, sticky notes on one sleeve, and on the other
/// side of it a small brass pin in the shape of a door knocker. She looks at everything twice.
pub(crate) fn nell() -> Body {
    let mut b = Body::new(Build { leg: 1.02, torso: 0.88, arm: 0.96, shoulders: 0.72, hips: 0.92, head: 1.36, low: 0.014, bulk: 0.74, scale: 0.86 });
    b.coarse *= 1.15;
    let (wool, cream, dusk) = (cloth(0xd39a34), cloth(0xf3ebd9), cloth(0x403858));
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let mut tee = top(&b, &Top { g: 0.010, female: 0.6, sleeve: 0.0, cuff: 0.0, bare: true });
    let front = tee.clone();
    let scoop = Solid::Limb { a: v3(0.0, n.y - 0.040, -0.110), b: v3(0.0, n.y + 0.045, -0.030), ra: 0.030, rb: 0.064 };
    tee.push(scoop, CHEST, 0.004, true);
    inlay(&b, &mut tee, 0.098);
    let mut under = Field::default();
    under.limb(CHEST, n + v3(0.0, 0.020, -0.004), n + v3(0.0, -0.080, -0.026), 0.043, 0.056, 0.02);
    let mut coat = top(&b, &Top { g: 0.036, female: 0.35, sleeve: 1.20, cuff: 0.020, bare: false });
    // It hangs from the shoulders, and whoever is inside of it is her own business.
    for x in [-1.0f32, 1.0] {
        coat.limb(SPINE, v3(x * 0.036, h.y - 0.03, 0.004), v3(x * 0.040, n.y - 0.200, 0.002), 0.106, 0.100, 0.05);
    }
    square(&b, &mut coat, 1.10);
    coat.push(Solid::Limb { a: v3(0.0, h.y - 0.05, -0.165), b: v3(0.0, n.y + 0.045, -0.070), ra: 0.046, rb: 0.088 }, CHEST, 0.010, true);
    let tights = legs(&b, -0.004);
    for f in [&tee, &tights, &coat] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x2c1408, 0xb56e2a], line: 0x150c0c, skin: 0x865238, lips: 0xb2584c, jaw: 0.92, chin: 0.88, nose: 0.72, tip: -47.5, grace: 0.94, eye: [35.5, -12.5, 21.5, 14.2], tilt: 0.19, soft: 0.28, pupil: 1.04, lash: 0.36,
        flick: 0.28, brow: [20.4, 19.5, 3.5, 0.10, 0.09], mouth: [-65.5, 13.0, 0.02, 0.80], blush: 0.20, ..Face::lady()
    };
    b.face(&looks);
    // All of it goes up, and holds a pencil.
    let hair = Hair { root: 0x1d1516, tip: 0x5e443c, body: 5.0, ..Hair::default() };
    const KNOT: [f32; 3] = [0.0, 100.0, -18.0];
    let locks = both(&[
        drawn(&[[5.0, 45.0], [18.0, 44.0], [32.0, 39.0], [46.0, 30.0], [58.0, 14.0], [67.0, -4.0], [82.0, -9.0]], KNOT, 12.0, 6.5),
        drawn(&[[98.0, -6.0], [112.0, -13.0], [126.0, -24.0], [140.0, -34.0], [154.0, -42.0], [170.0, -46.0]], KNOT, 13.0, 6.0),
    ].concat());
    b.hair(&hair, &locks);
    let mut m = Builder::new();
    on_head(&b, &mut m);
    let (puff, r) = (v3(0.0, 0.154, 0.022), v3(0.073, 0.061, 0.069));
    m.with(hair.mat(0.02).model(model::STANDARD));
    m.at(puff, Quat::IDENTITY);
    m.blob(3, |d| d * r * 0.94);
    m.pop();
    coils(&mut m, &hair, puff, r, 124, 0.0118, 1, &|d| d.y > -0.80);
    m.with(cloth(0x1f7f86));
    let band: Vec<Vec3> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; v3(a.sin() * 0.036, 0.104 + 0.004 * a.cos(), 0.018 + a.cos() * 0.035) }).collect();
    m.tube(&band, &(0..=30).map(|i| 0.0088 + 0.0014 * (i as f32 * 2.1).sin()).collect::<Vec<_>>(), 8, 1.0, Vec3::Y, false);
    for x in [-1.0f32, 1.0] {
        // What is too short to be gathered curls where it likes.
        spring(&mut m, &hair, v3(x * 0.0755, 0.004, -0.020), v3(x * 0.10, -1.0, -0.12), 0.048 + 0.008 * x, 0.0052, 4.0);
        spring(&mut m, &hair, v3(x * 0.0765, 0.010, -0.008), v3(x * 0.16, -1.0, -0.10), 0.030, 0.0046, 2.8);
        spring(&mut m, &hair, v3(x * 0.040, -0.052, 0.076), v3(x * 0.25, -1.0, 0.35), 0.030, 0.0052, 2.6);
    }
    things::pencil(&mut m, puff + v3(-0.092, -0.030, -0.006), puff + v3(0.100, 0.034, 0.004), 0.0042, 0xf4bc34);
    m.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.85);

    let folds = b.creases(0.0066);
    b.wear(&tights, 0.0135, 0.04, &|_, _| cloth(0x34343f));
    b.wear(&under, 0.0085, 0.02, &|_, _| skin(looks.skin));
    let at = b.mesh.idx.len();
    b.wear_folded(&tee, 0.0125, 0.04, Some(&folds), &|_, _| cream);
    let print = Print::of(&b, at);
    b.neckline(&front, scoop, 0.0080, cream.tint(0.86));
    let seen = Chart::flat(&b, -1.0);
    for i in 0..7 {
        let line: Vec<Vec2> = (0..=8).map(|k| Vec2::new(lerp(-0.094, 0.094, k as f32 / 8.0), n.y - 0.098 - 0.046 * i as f32)).collect();
        print.line(&mut b, &seen, &line, 0.0150, 0.0009, cloth(0x37456b));
    }
    let at = b.mesh.idx.len();
    b.wear_folded(&coat, 0.0115, 0.045, Some(&folds), &|_, _| wool);
    let print = Print::of(&b, at);
    let (seen, behind) = (Chart::flat(&b, -1.0), Chart::flat(&b, 1.0));
    b.seams(&coat, wool, true, &[]);
    b.elbows(&coat, wool);
    openings(&mut b, 1.10, 0.034, [0.070, 0.066], wool.tint(0.90), 20);
    let ribs = wool.tint(0.58);
    for x in [-1.0f32, 1.0] {
        // The band with the buttons, and two cables somebody's aunt has knitted.
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.048, 0.087, t) + 0.010), lerp(h.y - 0.018, n.y - 0.022, t), -0.25) }).collect();
        b.band(&coat, &edge, 0.0240, 0.0040, 0.0005, wool.tint(0.88));
        for phase in [0.0f32, PI] {
            let wave = |t: f32| 0.0066 * (t * TAU + phase).sin();
            let line: Vec<Vec2> = (0..=34).map(|i| { let t = i as f32 / 34.0; Vec2::new(x * (lerp(0.092, 0.108, t) + wave(t * 7.0)), lerp(h.y - 0.020, c.y + 0.030, t)) }).collect();
            print.line(&mut b, &seen, &line, 0.0040, 0.0011, ribs);
            // And two more down the back, from the seam between the shoulders.
            let line: Vec<Vec2> = (0..=44).map(|i| { let t = i as f32 / 44.0; Vec2::new(x * (0.052 + wave(t * 9.0)), lerp(h.y - 0.020, n.y - 0.098, t)) }).collect();
            print.line(&mut b, &behind, &line, 0.0040, 0.0011, ribs);
        }
    }
    let yoke: Vec<Vec2> = (0..=22).map(|i| { let x = lerp(-0.126, 0.126, i as f32 / 22.0); Vec2::new(x, n.y - 0.090 - 0.16 * x.abs()) }).collect();
    print.line(&mut b, &behind, &yoke, 0.0056, 0.0012, ribs);
    let nape: Vec<Vec3> = (0..=20).map(|i| { let a = lerp(-2.05, 2.05, i as f32 / 20.0); n + v3(a.sin() * 0.092, 0.030 - 0.050 * smoothstep(0.6, 2.0, a.abs()), a.cos() * 0.090) }).collect();
    b.band(&coat, &nape, 0.0240, 0.0040, 0.0005, wool.tint(0.88));
    for i in 0..4 {
        let t = 0.10 + 0.215 * i as f32;
        button(&mut b, &coat, v3(-(lerp(0.048, 0.087, t) + 0.010), lerp(h.y - 0.018, n.y - 0.022, t), -0.25), 0.0098, plain(0x5b3826, 0.4));
    }
    // Below the hip it swings: ribs along the hem, the cables again, and pockets for more paper.
    let mut knit: Vec<Cord> = (0..58).map(|i| { let u = (i as f32 + 0.5) / 58.0; Cord { mat: ribs, r: 0.0014, path: vec![Vec2::new(u, 0.885), Vec2::new(u, 0.94), Vec2::new(u, 0.985)], taper: false } }).collect();
    knit.push(Cord::level(ribs, 0.0020, 0.875));
    for u in [0.155f32, 0.845] {
        let bag = [(-0.062, 0.30), (-0.062, 0.76), (-0.050, 0.80), (0.050, 0.80), (0.062, 0.76), (0.062, 0.30), (-0.062, 0.30)];
        knit.push(Cord { mat: ribs, r: 0.0020, path: bag.windows(2).flat_map(|q| (0..6).map(move |i| { let t = i as f32 / 5.0; Vec2::new(u + lerp(q[0].0, q[1].0, t), lerp(q[0].1, q[1].1, t)) })).collect(), taper: false });
        knit.push(Cord { mat: ribs, r: 0.0016, path: (0..=6).map(|i| Vec2::new(u - 0.062 + 0.124 * i as f32 / 6.0, 0.375)).collect(), taper: false });
    }
    for (u, phase) in [(0.440f32, 0.0f32), (0.440, PI), (0.560, 0.0), (0.560, PI)] {
        knit.push(Cord { mat: ribs, r: 0.0021, path: (0..=40).map(|i| { let t = i as f32 / 40.0; Vec2::new(u + 0.0062 * (t * 8.0 * TAU + phase).sin(), lerp(0.03, 0.87, t)) }).collect(), taper: false });
    }
    knit.extend(Cord::folds(wool.tint(0.42), 0.0026, 4));
    skirt_with(&mut b, 0.560, 1.440, 0.650, 0.006, 0.022, wool, Some((wool.tint(0.72), 0.0042)), knit);
    skirt_with(&mut b, 0.0, 1.0, 0.490, 0.052, 0.0, dusk, Some((dusk.tint(1.8), 0.0026)), Cord::folds(dusk.tint(0.42), 0.0030, 9));

    // What she has to say today. Yellow would be lost on it.
    let (a, e, w) = (b.j(ARM[L]), b.j(FORE[L]), b.j(HAND[L]));
    let out = v3(-0.743, 0.669, 0.0);
    for (i, (p, c, turn)) in [(a.lerp(e, 0.50) + v3(0.0, 0.0, -0.045), 0xff9fb8u32, 0.10f32), (a.lerp(e, 0.96) + v3(0.0, 0.0, -0.022), 0x9fe0ea, -0.12), (e.lerp(w, 0.42) + v3(0.0, 0.0, -0.050), 0xc8ec8c, 0.08), (e.lerp(w, 0.80) + v3(0.0, 0.0, 0.012), 0xffb27a, -0.06)].into_iter().enumerate() {
        b.stud(&coat, p + out * 0.085, |k| {
            k.at(v3(0.0, 0.025, 0.0062), Quat::from_rotation_z(turn));
            things::sticky(k, c, i as u32, 0.0250, 13.0);
            k.pop();
        });
    }
    b.stud(&coat, v3(0.118, n.y - 0.118, -0.3), |k| things::knocker(k, 0.0150));

    shoes(&mut b, &Shoe { g: 0.0165, top: 0.212, sole: [0.030, 0.038], upper: leather(0x74332f), under: plain(0x2a221f, 0.9), cap: None, laces: Some(cloth(0xf0c860)), welt: Some(cloth(0xefc25c)) });
    let q = b.j(FOOT[0]).y + 0.130;
    for s in 0..2 {
        let c = b.j(FOOT[s]).lerp(b.j(SHIN[s]), (q - 0.088) / (b.j(SHIN[s]).y - 0.088));
        b.band(&tights, &ring(c, c.y, Vec2::splat(0.075), 0.0, 1.0, 20), 0.030, 0.0085, 0.0010, cream);
    }
    hands_from(&mut b, looks.skin, 0.34, 0.95);
    b
}

/// Team lead: rolled sleeves, a tie that gave up at ten, a waistcoat, his reading glasses wherever
/// he last pushed them. Grey at the temples, two days of beard, and kind all the same.
pub(crate) fn dom() -> Body {
    let mut b = Body::new(Build { leg: 1.12, torso: 1.00, arm: 1.02, shoulders: 0.93, hips: 0.90, head: 1.16, low: 0.0, bulk: 0.84, scale: 0.99 });
    b.coarse *= 1.15;
    let (white, wool, slate, red) = (cloth(0xe9eef4), cloth(0x4d586e), cloth(0x5c6170), cloth(0xb0403a));
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let mut shirt = top(&b, &Top { g: 0.014, female: 0.0, sleeve: 0.26, cuff: 0.012, bare: false });
    square(&b, &mut shirt, 0.20);
    let uncut = shirt.clone();
    let undone = Solid::Limb { a: v3(0.0, n.y - 0.072, -0.150), b: v3(0.0, n.y + 0.040, -0.050), ra: 0.004, rb: 0.064 };
    shirt.push(undone, CHEST, 0.004, true);
    let mut under = Field::default();
    under.limb(CHEST, n + v3(0.0, 0.020, -0.004), n + v3(0.0, -0.095, -0.030), 0.048, 0.062, 0.02);
    // The waistcoat: two points in front, straight across behind.
    let mut vest = Field::default();
    b.torso(&mut vest, 0.025, 0.0);
    vest.carve_block(v3(0.0, h.y - 0.248, 0.190), v3(0.30, 0.20, 0.20), Quat::IDENTITY, 0.004);
    for x in [-1.0f32, 1.0] {
        let mut below = |p: Vec2, q: Vec2| {
            let (d, m) = (q - p, (p + q) * 0.5);
            let turn = Quat::from_rotation_z((d.y / d.x).atan());
            vest.carve_block(v3(m.x, h.y + m.y, -0.20) - turn * Vec3::Y * 0.20, v3(d.length() * 0.5, 0.20, 0.20), turn, 0.002);
        };
        below(Vec2::new(-0.002 * x, -0.058), Vec2::new(x * 0.052, -0.094));
        below(Vec2::new(x * 0.052, -0.094), Vec2::new(x * 0.260, -0.020));
    }
    let whole = vest.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.190, -0.172), b: v3(0.0, n.y + 0.030, -0.060), ra: 0.012, rb: 0.080 };
    let rest = b.rig.rest;
    let arm = |s: usize| Solid::Ball { c: rest[ARM[s] as usize] + v3(SIDE[s] * 0.052, -0.02, 0.0), r: v3(0.082, 0.114, 0.2), rot: Quat::from_rotation_z(SIDE[s] * 0.08) };
    vest.push(throat, CHEST, 0.004, true).push(arm(0), CHEST, 0.004, true).push(arm(1), CHEST, 0.004, true);
    let pants = legs(&b, 0.013);
    let fore = arms(&b, 1.14);
    for f in [&shirt, &pants, &vest] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x2e3c34, 0x8fa886], line: 0x2c2220, skin: 0xeec3a4, jaw: 1.03, chin: 1.02, nose: 1.16, tip: -55.0, eye: [33.8, -10.5, 18.8, 10.0], tilt: -0.05, soft: 0.52, pupil: 1.12, lash: 0.34, flick: 0.10,
        brow: [18.4, 20.5, 4.8, -0.07, 0.13], mouth: [-77.0, 14.5, 0.02, 0.0], age: 0.57, ..Face::default()
    };
    let from = b.mesh.verts.len();
    b.face(&looks);
    stubble(&mut b, from, &looks, 0x5c4d4e, 0.50);
    // Combed back this morning with one hand while the other held the mug.
    let hair = Hair { root: 0x2e2422, tip: 0x6d574c, full: 11.0, body: 6.0, recede: 4.0, streak: 0x8f8a8c, ..Hair::default() };
    let l = strand;
    let mut locks = pointed(tufts(back(9, [100.0, 260.0], 8.0, -56.0, 93.0, 15.0, 6.0), 2, 11.0));
    locks.extend(pointed(back(7, [104.0, 256.0], 46.0, -26.0, 107.0, 21.0, 12.0)).into_iter().map(|k| k.split(2, 18.0).flip(5.0)));
    locks.extend([
        l([128.0, 72.0], [92.0, 22.0, -66.0], 20.0, 17.0, 6.0).split(2, 20.0).flip(6.0),
        l([160.0, 76.0], [42.0, 34.0, -116.0], 21.0, 18.0, 5.0).split(2, 22.0).flip(7.0),
        l([198.0, 76.0], [-36.0, 38.0, -118.0], 21.0, 18.0, -5.0).split(2, 22.0).flip(7.0),
        l([232.0, 72.0], [-92.0, 18.0, -64.0], 20.0, 17.0, -6.0).split(2, 20.0).flip(6.0),
    ]);
    // Grey where one worries: from the temples back over the ears.
    locks.extend(both(&[
        l([56.0, 30.0], [90.0, 12.0, -40.0], 8.0, 9.0, -4.0).split(2, 8.0).dyed(),
        l([61.0, 16.0], [88.0, -8.0, -32.0], 8.0, 7.5, -3.0).split(2, 8.0).dyed(),
        l([64.0, 2.0], [76.0, -40.0, 27.0], 8.0, 5.5, -2.0).split(2, 6.0).dyed(),
        l([82.0, 26.0], [95.0, -16.0, -40.0], 12.0, 9.0, 3.0).split(2, 12.0).dyed(),
    ]));
    for (i, az) in [-52.0f32, -41.0, -30.0, -19.0, -8.0, 4.0, 15.0, 26.0, 37.0, 49.0].into_iter().enumerate() {
        // Up from the brow and back; no two reach equally far.
        let up = [40.0, 58.0, 66.0, 84.0, 74.0, 92.0, 78.0, 70.0, 62.0, 42.0][i];
        locks.push(Lock { hold: 0.54, ..l([az, 50.0 - (az.abs() * 0.052).powi(2) * 1.9], [az * 1.36 + 4.0, up, -92.0 + az.abs() * 0.35], 13.5, 15.0 + (i % 3) as f32 * 2.0, az * 0.16) }.flip(5.0));
    }
    // And what does not stay there.
    locks.extend([l([10.0, 60.0], [25.0, 12.0, front(25.0, 12.0) + 9.0], 6.5, 17.0, 9.0).split(2, 8.0), l([-24.0, 58.0], [-42.0, 22.0, front(42.0, 22.0) + 8.0], 5.0, 14.0, -6.0)]);
    b.hair(&hair, &locks);
    let mut m = Builder::new();
    on_head(&b, &mut m);
    // They are up there. He will look for them later.
    let ear = v3(0.0, -0.006, 0.010);
    m.at(ear + v3(0.0, 0.021, -0.012), Quat::from_rotation_x(1.04) * Quat::from_rotation_z(0.05));
    m.at(-ear, Quat::IDENTITY);
    glasses(&mut m, &looks, [0.0225, 0.0150], 3.2, 0.0015, plain(0x2c2624, 0.35));
    m.pop();
    m.pop();
    m.pop();
    b.attach(HEAD, m);

    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| slate);
    b.trousers(&pants, slate);
    ironed(&mut b, &pants, slate);
    b.wear(&under, 0.0090, 0.02, &|_, _| skin(looks.skin));
    let ends = [L, R].map(|s| (rest[HAND[s] as usize] - rest[FORE[s] as usize]).normalize());
    b.wear_folded(&shirt, 0.0125, 0.04, Some(&folds), &|p, q| if q.dot(ends[(p.x > 0.0) as usize]) > 0.86 && p.x.abs() > 0.2 { white.tint(0.35) } else { white });
    b.seams(&shirt, white, true, &[]);
    b.elbows(&shirt, white);
    b.turned(&shirt, 0.150, 0.052, white);
    b.turned(&shirt, 0.060, 0.030, white.tint(0.94));
    b.wear(&fore, 0.0110, 0.03, &|_, _| skin(looks.skin));
    let (lining, cloth_) = (cloth(0x343b50), wool);
    b.wear_folded(&vest, 0.0112, 0.045, Some(&|p| folds(p) * 0.6), &move |p, _| if p.z > 0.012 { lining } else { cloth_ });
    b.neckline(&whole, throat, 0.0080, wool.tint(0.62));
    b.armholes(&whole, &arm, 0.0070, wool.tint(0.62));
    b.darts(&vest, wool, (n.y - 0.200, h.y - 0.020), (0.100, 0.088));
    b.placket(&whole, wool, (h.y + 0.172, h.y - 0.050), 5, plain(0x2b2a30, 0.4));
    // The strap behind that nobody ever pulls tight.
    let tab: Vec<Vec3> = (0..=10).map(|i| v3(lerp(-0.075, 0.075, i as f32 / 10.0), h.y + 0.050, 0.3)).collect();
    b.band(&vest, &tab, 0.022, 0.0030, 0.0010, lining.tint(1.25));
    b.buckle(&vest, v3(0.0, h.y + 0.050, 0.3), 0.013, 0.015, 0.0055, chrome());
    for x in [-1.0f32, 1.0] {
        b.stud(&vest, v3(x * 0.088, h.y + 0.040, -0.3), |k| {
            k.at(Vec3::ZERO, Quat::from_rotation_z(-x * 0.10));
            k.with(wool.tint(0.70));
            k.cube(Vec3::Z * 0.0012, v3(0.031, 0.0062, 0.0022), 0.001);
            k.pop();
        });
    }
    b.stud(&vest, v3(-0.094, n.y - 0.200, -0.3), |k| {
        // A pen, and the corner of a visiting card, very white.
        k.with(plain(0xfbfaf4, 0.5));
        k.at(v3(0.010, 0.006, 0.0014), Quat::from_rotation_z(-0.14));
        k.cube(Vec3::ZERO, v3(0.0150, 0.0110, 0.0008), 0.0);
        k.pop();
        k.with(plain(0x1d2230, 0.3));
        k.cylinder(v3(-0.013, -0.010, 0.0035), v3(-0.013, 0.021, 0.0040), 0.0036, 0.0033, 8, true);
        k.with(chrome());
        k.cube(v3(-0.013, 0.012, 0.0082), v3(0.0009, 0.0100, 0.0007), 0.0);
        k.with(wool.tint(0.70));
        k.cube(Vec3::Z * 0.0016, v3(0.026, 0.0062, 0.0026), 0.001);
    });
    tie(&mut b, &uncut, 0.092, h.y + 0.165, 0.046, red, Some(red.tint(1.9)));
    b.flaps(&uncut, Vec2::new(0.057, 0.057), 0.036, 0.034, 0.052, 0.56, white);
    // The watch he looks at. On the right wrist, which is the hand he is not careful with.
    let (e, w) = (b.j(FORE[R]), b.j(HAND[R]));
    b.band(&fore, &around(e, w, 0.88, 0.05, 20), 0.0170, 0.0030, 0.0006, leather(0x4a3022));
    b.stud(&fore, e.lerp(w, 0.88) + v3(0.743, 0.669, 0.0) * 0.06, |k| {
        k.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        k.with(chrome());
        k.lathe(&[(0.0165, 0.0), (0.0172, 0.0050), (0.0150, 0.0078), (0.0138, 0.0070)], 22, true);
        k.with(plain(0xf6f3ea, 0.4));
        k.disc(0.0068, 0.0140, 22, true);
        k.pop();
        k.with(plain(0x22242e, 0.5));
        for (a, l) in [(0.5f32, 0.0100f32), (2.6, 0.0070)] {
            k.at(v3(0.0, 0.0, 0.0074), Quat::from_rotation_z(a));
            k.cube(v3(0.0, l * 0.5, 0.0), v3(0.0008, l * 0.5, 0.0003), 0.0);
            k.pop();
        }
    });
    hands_from(&mut b, looks.skin, 0.32, 0.62);
    turnups(&mut b, &pants, slate.tint(0.92), 0.115, 0.032);
    shoes(&mut b, &Shoe { g: 0.0095, top: 0.106, sole: [0.013, 0.027], upper: leather(0x764a2e), under: plain(0x2a201a, 0.9), cap: Some(leather(0x633c25)), laces: Some(cloth(0x33241b)), welt: Some(cloth(0xb08c60)) });
    b
}

/// The intern: teal hair with the roots growing out, a lanyard with a dozen pins, a vest knitted in
/// every colour there was, a pocket full of pens and a bag full of notes. Never still.
pub(crate) fn tam() -> Body {
    let mut b = Body::new(Build { leg: 1.11, torso: 0.89, arm: 1.00, shoulders: 0.78, hips: 0.82, head: 1.30, low: 0.010, bulk: 0.68, scale: 0.93 });
    b.coarse *= 1.15;
    let (white, rust, denim) = (cloth(0xf4f3ee), cloth(0xd0633a), cloth(0x5d80aa));
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let mut shirt = top(&b, &Top { g: 0.014, female: 0.15, sleeve: 0.72, cuff: 0.012, bare: false });
    square(&b, &mut shirt, 0.62);
    let mut vest = top(&b, &Top { g: 0.027, female: 0.15, sleeve: 0.0, cuff: 0.0, bare: true });
    let whole = vest.clone();
    let throat = Solid::Limb { a: v3(0.0, n.y - 0.175, -0.150), b: v3(0.0, n.y + 0.030, -0.052), ra: 0.010, rb: 0.078 };
    let rest = b.rig.rest;
    let arm = |s: usize| Solid::Ball { c: rest[ARM[s] as usize] + v3(SIDE[s] * 0.052, -0.02, 0.0), r: v3(0.080, 0.108, 0.2), rot: Quat::from_rotation_z(SIDE[s] * 0.10) };
    vest.push(throat, CHEST, 0.004, true).push(arm(0), CHEST, 0.004, true).push(arm(1), CHEST, 0.004, true);
    let pants = legs(&b, 0.013);
    let fore = arms(&b, 1.55);
    for f in [&shirt, &pants, &vest] {
        b.occlude(f);
    }

    let looks = Face {
        iris: [0x2c5220, 0xa8cf5c], line: 0x3c261a, skin: 0xf5cfae, lips: 0xd08070, jaw: 0.95, chin: 0.89, nose: 0.68, tip: -47.5, grace: 0.34, eye: [35.6, -13.5, 21.5, 15.2], tilt: 0.05, soft: 0.54, pupil: 1.08, lash: 0.34, flick: 0.16,
        brow: [23.4, 17.5, 3.7, -0.02, 0.18], mouth: [-66.0, 15.0, 0.12, 0.12], blush: 0.34, ..Face::default()
    };
    b.face(&looks);
    // Out of one whorl, cut at home, teal all the way to where it has grown since.
    let hair = Hair { root: 0x46301f, tip: 0x6e4c30, full: 14.0, body: 6.0, streak: 0x24b4ac, ..Hair::default() };
    let l = strand;
    let mut locks = tufts(back(6, [104.0, 256.0], 6.0, -76.0, 86.0, 17.0, 6.0), 2, 18.0).into_iter().map(|k| k.flip(8.0).tone(0.86)).collect::<Vec<_>>();
    locks.extend(wild(9, [96.0, 264.0], 34.0, -52.0, 110.0, 19.0, 13.0).into_iter().map(|k| k.split(2, 24.0).flip(16.0)));
    locks.extend(wild(7, [104.0, 256.0], 60.0, -2.0, 124.0, 21.0, 18.0).into_iter().map(|k| k.split(2, 30.0).flip(17.0)));
    locks.extend([
        l([148.0, 76.0], [88.0, 52.0, -88.0], 18.0, 23.0, 9.0).split(2, 24.0).flip(12.0),
        l([178.0, 78.0], [10.0, 60.0, -136.0], 19.0, 24.0, 7.0).split(2, 26.0).flip(12.0),
        l([210.0, 76.0], [-84.0, 56.0, -94.0], 18.0, 23.0, -9.0).split(2, 24.0).flip(12.0),
        // Round the ears, and never the same on both sides.
        l([64.0, 38.0], [78.0, -54.0, 30.0], 9.0, 10.0, -3.0).split(2, 9.0),
        l([80.0, 52.0], [97.0, -24.0, 10.0], 17.0, 17.0, 6.0).split(2, 24.0).flip(12.0),
        l([102.0, 70.0], [110.0, 26.0, -14.0], 18.0, 20.0, 8.0).split(2, 24.0).flip(11.0),
        l([-64.0, 38.0], [-77.0, -40.0, 31.0], 9.0, 10.0, 3.0).split(2, 8.0),
        l([-80.0, 52.0], [-98.0, -34.0, 6.0], 17.0, 17.0, -6.0).split(2, 26.0).flip(13.0),
        l([-104.0, 70.0], [-108.0, 34.0, -20.0], 18.0, 20.0, -8.0).split(2, 24.0).flip(11.0),
        l([120.0, 6.0], [76.0, -68.0, -38.0], 10.0, 7.0, 3.0).split(2, 13.0).flip(7.0).tone(0.86),
        l([-120.0, 6.0], [-75.0, -64.0, -42.0], 10.0, 7.0, -3.0).split(2, 13.0).flip(7.0).tone(0.86),
        // It has opinions.
        l([176.0, 58.0], [44.0, 136.0, -10.0], 10.5, 20.0, 11.0).spike(),
        l([190.0, 58.0], [-36.0, 146.0, -22.0], 11.0, 20.0, -11.0).spike(),
        l([158.0, 56.0], [82.0, 114.0, -8.0], 10.0, 20.0, 10.0).spike(),
        l([206.0, 56.0], [-82.0, 112.0, -14.0], 10.0, 20.0, -10.0).spike(),
        l([28.0, 72.0], [36.0, 124.0, -100.0], 11.0, 22.0, 10.0).spike(),
        l([-28.0, 72.0], [-46.0, 118.0, -104.0], 11.0, 22.0, -10.0).spike(),
    ]);
    locks.extend(fall([170.0, 72.0], &[[-66.0, -30.0, 9.0, -5.0], [-55.0, -6.0, 11.5, -6.0], [-42.0, 8.0, 11.5, -6.0], [-29.0, -8.0, 12.0, -5.0], [-15.0, 13.0, 11.0, -4.0], [-3.0, -4.0, 11.5, 6.0], [10.0, 16.0, 11.0, 4.0], [24.0, -14.0, 13.0, 7.0], [39.0, 6.0, 12.0, 6.0], [53.0, -10.0, 11.5, 6.0], [66.0, -34.0, 9.0, 5.0]], 21.0));
    // The dye has let go of the first finger's breadth.
    b.hair(&hair, &locks.into_iter().map(Lock::dyed).collect::<Vec<_>>());
    let mut m = Builder::new();
    on_head(&b, &mut m);
    // A small ring in one ear, two in the other.
    for (x, y, z) in [(0.0800f32, -0.0455f32, 0.0110f32), (-0.0800, -0.0455, 0.0110), (-0.0835, -0.0370, 0.0180)] {
        let hoop: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; v3(x, y + a.cos() * 0.0046, z + a.sin() * 0.0046) }).collect();
        m.with(brass());
        m.tube(&hoop, &[0.0011; 15], 5, 1.0, Vec3::X, false);
    }
    m.pop();
    b.attach(HEAD, m);

    let folds = b.creases(0.0060);
    let ankle = b.j(FOOT[0]).lerp(b.j(SHIN[0]), 0.21).y;
    b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|p, _| if p.y < ankle { cloth(0xf6d64a) } else { denim });
    b.trousers(&pants, denim);
    b.wear_folded(&shirt, 0.0125, 0.04, Some(&folds), &|_, _| white);
    b.seams(&shirt, white, true, &[]);
    b.elbows(&shirt, white);
    b.turned(&shirt, 0.560, 0.044, white);
    b.wear(&fore, 0.0110, 0.03, &|_, _| skin(looks.skin));
    let at = b.mesh.idx.len();
    b.wear_folded(&vest, 0.0112, 0.045, Some(&|p| folds(p) * 0.5), &|_, _| rust);
    let print = Print::of(&b, at);
    // Row upon row, the way it comes off the needles. Diamonds are two zigzags that disagree.
    let (navy, straw, milk, pine) = (cloth(0x2c3a66), cloth(0xf2b73c), cloth(0xf6ead0), cloth(0x1f8a86));
    let trunk = Chart::trunk(&b);
    let y0 = h.y - 0.006;
    for (y, w, m) in [(0.022f32, 0.0100f32, navy), (0.060, 0.0060, milk), (0.114, 0.0060, milk), (0.152, 0.0100, straw), (0.200, 0.0100, navy), (0.254, 0.0060, milk), (0.293, 0.0080, navy)] {
        print.line(&mut b, &trunk, &round(y0 + y), w, 0.0009, m);
    }
    for (y, high, waves, w, m) in [(0.041f32, 0.016f32, 24usize, 0.0050f32, straw), (0.087, 0.030, 16, 0.0056, navy), (0.087, -0.030, 16, 0.0056, navy), (0.133, 0.016, 24, 0.0050, pine), (0.176, 0.018, 20, 0.0052, milk), (0.227, 0.030, 16, 0.0056, straw), (0.227, -0.030, 16, 0.0056, straw), (0.273, 0.016, 24, 0.0050, pine)] {
        print.line(&mut b, &trunk, &zigzag(y0 + y, high, waves), w, if high < 0.0 { 0.0013 } else { 0.0010 }, m);
    }
    b.neckline(&whole, throat, 0.0170, rust.tint(0.60));
    b.armholes(&whole, &arm, 0.0130, rust.tint(0.60));
    let hem = ring(h, h.y - 0.018, Vec2::new(0.17, 0.14), 0.0, 1.0, 40);
    b.band(&whole, &hem, 0.030, 0.0030, 0.0008, rust.tint(0.72));
    b.flaps(&shirt, Vec2::new(0.050, 0.050), 0.034, 0.030, 0.046, 0.26, white);
    b.placket(&shirt, white, (n.y - 0.052, n.y - 0.150), 2, plain(0xd8d4c6, 0.5));
    hands_from(&mut b, looks.skin, 0.34, 0.80);

    // The pocket, and every pen the third floor is looking for.
    b.stud(&whole, v3(-0.082, n.y - 0.168, -0.3), |k| {
        for (i, (c, l)) in [(0xe5484du32, 0.022f32), (0x2f6fd0, 0.027), (0xf4bc34, 0.019), (0x1c2030, 0.025), (0x2ba36a, 0.021)].into_iter().enumerate() {
            let x = -0.018 + 0.009 * i as f32;
            k.with(plain(c, 0.35));
            k.cylinder(v3(x, -0.020, 0.0050), v3(x * 1.12, l, 0.0062), 0.0036, 0.0033, 7, true);
            k.with(plain(c, 0.35).tint(0.6));
            k.cube(v3(x * 1.1, l - 0.007, 0.0098), v3(0.0009, 0.0068, 0.0006), 0.0);
        }
        k.with(rust.tint(0.84));
        k.cube(v3(0.0, -0.020, 0.0050), v3(0.027, 0.024, 0.0056), 0.003);
        k.with(straw);
        k.cube(v3(0.0, 0.001, 0.0106), v3(0.027, 0.0026, 0.0008), 0.0);
    });
    folder_bag(&mut b, &whole);
    lanyard(&mut b, &whole);
    turnups(&mut b, &pants, denim.tint(1.9), 0.25, 0.046);
    for s in 0..2 {
        let q = b.j(FOOT[s]).lerp(b.j(SHIN[s]), 0.135);
        b.band(&pants, &ring(q, q.y, Vec2::splat(0.075), 0.0, 1.0, 18), 0.0080, 0.0012, 0.0006, cloth(0xe5533d));
    }
    shoes(&mut b, &Shoe { g: 0.0120, top: 0.112, sole: [0.027, 0.036], upper: leather(0xff5f45), under: plain(0xfbf7ec, 0.6), cap: Some(plain(0xfbf7ec, 0.6)), laces: Some(cloth(0xfdf3c8)), welt: Some(cloth(0x24b4ac)) });
    b
}

/// A flat bag for paper across the back, on a strap from the right shoulder to the left hip. Nine
/// thousand footprints are in it, on graph paper, and what sticks out has been given tabs.
fn folder_bag(b: &mut Body, on: &Field) {
    let (n, h, c) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let (canvas, edge) = (cloth(0x34456e), cloth(0xf2b73c));
    let back = 0.104 * b.build.bulk + 0.030;
    let mut m = Builder::new();
    m.at(v3(-0.034, c.y - 0.075, back + 0.022), Quat::from_rotation_z(-0.30) * Quat::from_rotation_x(-0.06));
    for (i, (x, y, turn, tab)) in [(0.030f32, 0.128f32, -0.05f32, 0xe5533du32), (-0.036, 0.120, 0.07, 0x24b4ac), (0.004, 0.136, 0.01, 0xf2b73c)].into_iter().enumerate() {
        m.at(v3(x, y - 0.090, -0.006 + 0.005 * i as f32), Quat::from_rotation_z(turn));
        m.with(plain([0xf7f3e6, 0xfdfbf4, 0xefe8d4][i], 0.8));
        m.cube(Vec3::ZERO, v3(0.088, 0.090, 0.0012), 0.0);
        m.with(plain(tab, 0.6));
        for k in 0..3 {
            m.cube(v3(-0.066 + 0.050 * k as f32 + 0.012 * i as f32, 0.093, 0.0), v3(0.0110, 0.0085, 0.0014), 0.0);
        }
        m.pop();
    }
    m.with(canvas);
    m.cube(Vec3::ZERO, v3(0.140, 0.100, 0.019), 0.010);
    m.with(canvas.tint(1.25));
    m.cube(v3(0.0, 0.030, 0.0050), v3(0.142, 0.071, 0.0175), 0.009);
    m.with(edge);
    m.tube(&[v3(-0.139, -0.030, 0.0215), v3(-0.128, -0.0395, 0.0225), v3(0.128, -0.0395, 0.0225), v3(0.139, -0.030, 0.0215)], &[0.0030; 4], 6, 1.0, Vec3::Z, true);
    for x in [-0.085f32, 0.085] {
        m.with(edge);
        m.cube(v3(x, -0.030, 0.0232), v3(0.0100, 0.0260, 0.0016), 0.001);
        m.with(chrome());
        m.cube(v3(x, -0.050, 0.0250), v3(0.0125, 0.0075, 0.0018), 0.001);
    }
    // A sticker. It is a lamp, and it is the only thing on the bag that has been put on straight.
    m.at(v3(0.0, 0.028, 0.0228), Quat::from_rotation_z(0.30));
    things::lamp_badge(&mut m, 0.0270);
    m.pop();
    m.pop();
    b.attach(CHEST, m);
    let way = [v3(0.055, c.y + 0.030, 0.30), v3(0.092, n.y - 0.050, 0.20), v3(0.104, n.y - 0.004, 0.050), v3(0.102, n.y + 0.004, -0.010), v3(0.100, n.y - 0.036, -0.110), v3(0.070, c.y + 0.065, -0.20), v3(0.000, c.y - 0.055, -0.20), v3(-0.075, h.y + 0.100, -0.18), v3(-0.160, h.y + 0.055, -0.020), v3(-0.135, h.y + 0.075, 0.120), v3(-0.115, h.y + 0.100, 0.20)];
    let strap: Vec<Vec3> = (0..=60).map(|i| curve(&way, i as f32 / 60.0)).collect();
    b.band(on, &strap, 0.0290, 0.0040, 0.0040, canvas);
    b.band(on, &strap, 0.0040, 0.0046, 0.0044, edge);
    b.buckle(on, v3(-0.034, h.y + 0.150, -0.2), 0.0185, 0.0150, 0.0105, chrome());
}

/// A pass nobody can read for all the pins on its ribbon. One of them is a street lamp.
fn lanyard(b: &mut Body, on: &Field) {
    let n = b.j(NECK);
    let violet = cloth(0x6a54b4);
    let foot = n.y - 0.262;
    let at = |x: f32, t: f32| v3(x * lerp(0.066, 0.004, t.powf(1.35)), lerp(n.y - 0.008, foot, t), -0.3);
    for x in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..=16).map(|i| at(x, i as f32 / 16.0)).collect();
        b.band(on, &line, 0.0125, 0.0024, 0.0085, violet);
    }
    let behind: Vec<Vec3> = (0..=14).map(|i| { let a = lerp(-1.9, 1.9, i as f32 / 14.0); n + v3(a.sin() * 0.070, 0.030 - 0.036 * smoothstep(0.7, 1.9, a.abs()), a.cos() * 0.074) }).collect();
    b.band(on, &behind, 0.0125, 0.0024, 0.0060, violet);
    for (i, (x, t)) in [(-1.0f32, 0.30f32), (1.0, 0.26), (-1.0, 0.42), (1.0, 0.38), (-1.0, 0.54), (1.0, 0.50), (-1.0, 0.655), (1.0, 0.615), (-1.0, 0.77), (1.0, 0.73), (-1.0, 0.885), (1.0, 0.845)].into_iter().enumerate() {
        b.stud(on, at(x, t) + v3(x * 0.004, 0.0, 0.0), |k| {
            k.at(v3(0.0, 0.0, 0.0118), Quat::from_rotation_z([0.10, -0.14, 0.0, 0.18, -0.08, 0.05][i % 6]));
            things::pin(k, i, 0.0092);
            k.pop();
        });
    }
    b.stud(on, v3(0.0, foot - 0.030, -0.3), |k| {
        k.with(chrome());
        k.cube(v3(0.0, 0.029, 0.0125), v3(0.0040, 0.0090, 0.0026), 0.001);
        k.with(plain(0xfbfaf4, 0.4));
        k.cube(v3(0.0, -0.012, 0.0110), v3(0.0245, 0.0340, 0.0018), 0.002);
        k.with(plain(0x24b4ac, 0.5));
        k.cube(v3(0.0, 0.0140, 0.0131), v3(0.0245, 0.0080, 0.0006), 0.0);
        k.with(plain(0xf5cfae, 0.6));
        k.cube(v3(-0.0085, -0.0100, 0.0131), v3(0.0095, 0.0115, 0.0006), 0.0);
        k.with(plain(0x24b4ac, 0.6));
        k.cube(v3(-0.0085, -0.0015, 0.0135), v3(0.0100, 0.0040, 0.0006), 0.0);
        k.with(plain(0x5b6377, 0.7));
        for (y, w) in [(-0.0050f32, 0.0075f32), (-0.0115, 0.0055), (-0.0300, 0.0170), (-0.0370, 0.0130)] {
            k.cube(v3(if y > -0.02 { 0.0125 } else { 0.0 }, y, 0.0131), v3(w, 0.0013, 0.0006), 0.0);
        }
    });
}

#[cfg(test)]
mod tests {
    use crate::cast::{person, Who};
    use glam::Vec3;

    const HOUSE: [Who; 8] = [Who::Nell, Who::Dom, Who::Tam, Who::Halvard, Who::Gwen, Who::Osman, Who::Bea, Who::Sol];

    /// Nobody has a corner at the end of the world, nobody lets a thread trail over the floor, and
    /// nobody is dearer than what was agreed.
    #[test]
    fn the_house_is_sound() {
        for who in HOUSE {
            let t0 = std::time::Instant::now();
            let b = person(who);
            let took = t0.elapsed();
            let bad = b.mesh.verts.iter().filter(|v| !Vec3::from(v.v.pos).is_finite()).count();
            let far = b.mesh.verts.iter().filter(|v| { let p = Vec3::from(v.v.pos); p.x.abs() > 0.95 || p.z.abs() > 0.45 || p.y < -0.02 || p.y > 2.1 }).count();
            let hair = b.mesh.verts.iter().filter(|v| v.v.mat[0] >> 5 == crate::mesh::model::LOCK).count();
            println!("{who:?}: {} triangles, {took:?}, {bad} bad, {far} far, {hair} corners of hair", b.mesh.tris());
            assert_eq!(bad, 0, "{who:?}");
            assert!(b.mesh.tris() < 140_000, "{who:?}: {}", b.mesh.tris());
        }
    }
}
