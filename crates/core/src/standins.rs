//! Those who stand in: a few people and tools from one pattern each, for whoever has no body of
//! their own yet. Once `people`, `monsters` and `people/things.rs` have made everybody properly,
//! this file can go.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

#[derive(Clone, Copy)]
struct Folk {
    female: bool,
    build: Build,
    skin: u32,
    hair: u32,
    tip: u32,
    top: u32,
    low: u32,
    accent: u32,
    hat: u8,
    beard: f32,
    iris: [u32; 2],
    line: u32,
}

/// Ambient villagers from one pattern.
fn folk(k: Folk) -> Body {
    let mut b = Body::new(k.build);
    b.coarse *= 1.32;
    let fem = if k.female { 0.8 } else { 0.0 };
    let shirt = top(&b, &Top { g: 0.014, female: fem, sleeve: if k.female { 0.80 } else { 0.45 }, cuff: 0.012, bare: false });
    let pants = legs(&b, if k.female { -0.022 } else { 0.012 });
    let mut vest = top(&b, &Top { g: 0.023, female: fem, sleeve: 0.0, cuff: 0.0, bare: true });
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let whole = vest.clone();
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.11, -0.150), b: v3(0.0, n.y + 0.025, -0.048), ra: 0.016, rb: 0.078 };
    let rest = b.rig.rest;
    let arm = |s: usize| Solid::Ball { c: rest[ARM[s] as usize] + v3(SIDE[s] * 0.050, -0.02, 0.0), r: v3(0.082, 0.112, 0.2), rot: Quat::IDENTITY };
    vest.push(throat, CHEST, 0.004, true).push(arm(0), CHEST, 0.004, true).push(arm(1), CHEST, 0.004, true);
    for f in [&shirt, &pants, &vest] {
        b.occlude(f);
    }
    let base = if k.female { Face::lady() } else { Face { jaw: 1.06, chin: 0.98, nose: 1.1, tip: -53.0, soft: 0.45, tilt: 0.06, eye: [34.5, -10.5, 19.5, 11.2], brow: [19.4, 20.0, 4.0, 0.02, 0.14], mouth: [-75.0, 15.0, 0.03, 0.12], ..Face::default() } };
    let old = k.beard > 0.0;
    let looks = Face { iris: k.iris, line: k.line, skin: k.skin, age: if old { 1.0 } else { 0.0 }, brow: if old { [18.0, 21.0, 8.0, -0.10, 0.20] } else { base.brow }, ..base };
    let face = b.face(&looks);
    let hair = Hair { root: k.hair, tip: k.tip, body: if k.hat > 0 { 4.0 } else { 7.0 }, full: if k.hat > 0 || old { 0.0 } else { 11.0 }, part: if k.female { 24.0 } else { 0.0 }, recede: if old { 9.0 } else { 0.0 }, ..Hair::default() };
    let hs = b.build.head;
    // Where a tail of hair is tied, high up behind.
    const TIE: [f32; 3] = [0.0, 40.0, -116.0];
    let tail = k.female && k.hat == 0;
    let plait = k.female && k.hat > 0;
    let mut locks = if tail {
        both(&[
            drawn(&[[16.0, 78.0], [40.0, 72.0], [70.0, 68.0], [96.0, 56.0], [104.0, 40.0]], TIE, 17.0, 14.0),
            drawn(&[[58.0, 42.0], [62.0, 27.0], [67.0, 12.0], [75.0, -4.0]], TIE, 14.0, 13.0),
            drawn(&[[112.0, 12.0], [118.0, -10.0], [134.0, -30.0], [152.0, -42.0], [172.0, -46.0]], TIE, 14.0, 9.0),
            pointed(vec![lock([56.0, 48.0], [77.0, -66.0, 28.0], 8.0, 14.0).split(2, 8.0).bend(-6.0)]),
        ].concat())
    } else if plait {
        both(&[
            drawn(&[[50.0, 50.0], [58.0, 40.0], [63.0, 26.0], [68.0, 11.0], [76.0, -4.0]], [0.0, -34.0, -90.0], 14.0, 8.0),
            drawn(&[[116.0, -14.0], [126.0, -24.0], [142.0, -38.0], [160.0, -46.0]], [0.0, -46.0, -92.0], 12.0, 5.0),
            pointed(vec![lock([60.0, 40.0], [78.0, -58.0, 22.0], 6.5, 11.0).split(2, 7.0).bend(-5.0)]),
        ].concat())
    } else if k.hat > 0 {
        pointed(back(13, [98.0, 262.0], 12.0, -78.0, 90.0, 13.0, 6.0))
    } else {
        pointed(tufts(back(7, [96.0, 264.0], 50.0, -74.0, 94.0, 23.0, 10.0), 2, 26.0))
    };
    if !k.female {
        // Down before the ears.
        locks.extend(pointed(both(&[lock([62.0, 22.0], [73.0, -40.0, 28.0], 10.0, 6.0), lock([78.0, 20.0], [81.0, -30.0, 8.0], 12.0, 7.0)])));
    }
    if old {
        // Combed straight back from the forehead.
        for (i, az) in [-70.0f32, -56.0, -42.0, -30.0, -18.0, -6.0, 6.0, 18.0, 30.0, 42.0, 56.0, 70.0].into_iter().enumerate() {
            let up = [-8.0, 4.0, 16.0, 12.0, 24.0, 16.0, 26.0, 14.0, 22.0, 12.0, 6.0, -10.0][i];
            locks.push(Lock { bend: az * 0.12, hold: 0.5, ..lock([az, 54.0 - az.abs() * 0.52], [az * 1.30, up, -112.0 + az.abs() * 0.55], 13.0, 9.0 + (i % 3) as f32 * 1.2) }.fine().flip(5.0));
        }
    } else {
        locks.extend(pointed(swept(
            &[[-70.0, -42.0, 9.0], [-60.0, -16.0, 10.0], [-49.0, 2.0, 11.0], [-37.0, 12.0, 11.0], [-24.0, 6.0, 11.0], [-11.0, 17.0, 11.0], [2.0, 8.0, 10.0], [14.0, 21.0, 9.0], [36.0, 20.0, 10.0], [48.0, 6.0, 11.0], [59.0, -14.0, 10.0], [70.0, -46.0, 9.0]].map(|[x, y, w]| if k.female { [x, y, w] } else { [-x, y + 4.0, w] }),
            if k.female { 24.0 } else { -24.0 },
            if k.hat > 0 { 7.0 } else { 16.0 },
            0.45,
            0.14,
        )));
    }
    b.hair(&hair, &locks);
    if k.female {
        let (from, dir, out) = (b.head() + v3(0.0, -0.045, 0.098) * hs, v3(0.0, -0.96, 0.20).normalize(), v3(0.0, 0.20, 0.96).normalize());
        if k.hat > 0 {
            b.braid(&hair, from, dir, out, 0.36, 0.032, cloth(k.accent));
        } else {
            let from = b.head() + v3(TIE[0], TIE[1], -TIE[2]) * 0.001 * hs;
            b.mane(&hair, from, dir, out, 0.44, 0.046, 5, 2.0, 0.045);
            // The ribbon it is tied with.
            let mut m = Builder::new();
            m.with(cloth(k.accent));
            let ring: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; from + (out * 0.014 + v3(1.0, 0.0, 0.0) * a.sin() * 0.015 + v3(0.0, 0.93, -0.36) * a.cos() * 0.015) * hs }).collect();
            m.tube(&ring, &[0.0062 * hs; 17], 8, 1.0, out, false);
            // Through the ribbon and over into the tail.
            m.with(hair.mat(0.3).model(model::STANDARD));
            let neck: Vec<Vec3> = [(0.000f32, 0.004f32), (0.016, 0.001), (0.030, -0.006), (0.040, -0.020), (0.044, -0.040)].iter().map(|&(o, y)| from + (out * o + v3(0.0, y, 0.0)) * hs).collect();
            m.tube(&neck, &[0.015 * hs, 0.015 * hs, 0.017 * hs, 0.019 * hs, 0.016 * hs], 10, 1.0, v3(1.0, 0.0, 0.0), true);
            b.attach(HEAD, m);
        }
    }
    if old {
        b.beard(&hair, &looks, k.beard * 1000.0);
        b.moustache(&hair, &looks, &face, 47.0, 10.0, 28.0);
    }
    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0170, 0.04, Some(&folds), &|_, _| cloth(k.low));
    if !k.female {
        b.trousers(&pants, cloth(k.low));
    }
    b.wear_folded(&shirt, 0.0145, 0.04, Some(&folds), &|_, _| cloth(k.top));
    b.elbows(&shirt, cloth(k.top));
    b.wear_folded(&vest, 0.0140, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| cloth(k.accent));
    palms(&mut b, k.skin, 0.25, if k.female { 0.72 } else { 0.46 }, 0.0064);
    b.neckline(&whole, throat, 0.0085, cloth(k.accent).tint(0.55));
    b.armholes(&whole, &arm, 0.0075, cloth(k.accent).tint(0.55));
    b.darts(&vest, cloth(k.accent), (n.y - 0.170, h.y + 0.062), if k.female { (0.102, 0.074) } else { (0.118, 0.096) });
    if k.female {
        b.cuffs(&shirt, &[(0.74, 0.0075)], cloth(k.accent));
    } else {
        b.turned(&shirt, 0.40, 0.040, cloth(k.top).tint(1.08));
        for x in [-1.0f32, 1.0] {
            b.stud(&vest, v3(x * 0.082, h.y + 0.105, -0.3), |m| {
                m.with(cloth(k.accent).tint(0.55));
                m.cube(Vec3::Z * 0.001, v3(0.030, 0.0055, 0.0020), 0.0008);
            });
        }
    }
    b.placket(&whole, cloth(k.accent), (h.y + 0.092, h.y + 0.060), 1, gold());
    let r = if k.female { 0.047 } else { 0.056 };
    b.flaps(&shirt, Vec2::splat(r), 0.034, 0.026, 0.044, 0.20, cloth(k.top).tint(1.08));
    if k.female {
        b.bow(&shirt, v3(0.0, n.y - 0.042, -0.2), 0.038, cloth(k.low));
    }
    b.boots(0.012, 0.42, leather(0x5a4430), sole(), None);
    if k.female {
        let c = cloth(k.accent);
        skirt_with(&mut b, 0.0, 1.0, 0.16, 0.110, 0.0, cloth(k.low), Some((c, 0.004)), [vec![Cord::level(c, 0.0050, 0.86), Cord::zigzag(c, 0.0022, (0.885, 0.945), 34)], Cord::folds(cloth(k.low).tint(0.42), 0.0032, 11)].concat());
        let c = cloth(k.low).tint(1.1);
        skirt_with(&mut b, 0.36, 0.64, 0.34, 0.085, 0.016, cloth(0xd8d0bc), None, [vec![Cord::level(c, 0.0022, 0.90), Cord::zigzag(c, 0.0020, (0.915, 0.965), 12)], Cord::folds(cloth(0xd8d0bc).tint(0.50), 0.0026, 3)].concat());
    } else if old {
        // He sits all day: his shirt lies on his thighs instead of hanging from the belt.
        let tails = lap(&b, 0.030, 0.66);
        b.wear_folded(&tails, 0.0112, 0.05, Some(&|p| folds(p) * 0.5), &|_, _| cloth(k.top));
    } else {
        skirt(&mut b, 0.0, 1.0, 0.66, 0.030, 0.0, cloth(k.top), None);
    }
    belt(&mut b, &vest, 0.040, 0.040, leather(0x5a4028), Some(steel(0x9a8a6a, 0.4)));
    let c = b.head();
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs * 0.96), Quat::from_rotation_x(0.10), c + v3(0.0, 0.050, 0.010) * hs));
    match k.hat {
        1 => {
            // Straw hat.
            let straw = Mat::hex(0xd0b060, layer::CLOTH, 0.9).tint(1.5);
            m.with(straw);
            m.lathe(&rounded(&[(0.205, -0.030), (0.190, -0.012), (0.114, 0.004), (0.108, 0.050), (0.090, 0.078), (0.046, 0.088), (0.0, 0.089)], 20), 44, false);
            m.with(straw.tint(0.6));
            m.lathe(&[(0.0, 0.076), (0.074, 0.070), (0.094, 0.046), (0.102, -0.002), (0.188, -0.018), (0.205, -0.032)], 30, false);
            m.with(cloth(k.accent));
            m.lathe(&[(0.1165, 0.003), (0.1135, 0.028)], 36, true);
        }
        2 => {
            // Headscarf.
            let c = cloth(k.accent);
            b.skullcap(15.0, 2.6, c, (c.tint(1.25), 3.0), &|a| lerp(-36.0, 52.0, smoothstep(140.0, 40.0, a.abs())));
            for x in [-1.0f32, 1.0] {
                let from = b.head() + v3(x * 0.012, -0.055, 0.110) * hs;
                b.ribbon(HEAD, from, v3(x * 0.50, -0.80, 0.30).normalize(), v3(0.8, x * 0.3, -0.3).normalize(), 0.15, (0.028, 0.050), 3, c, 2.0);
            }
        }
        _ => {}
    }
    m.pop();
    b.attach(HEAD, m);
    b
}

pub(crate) fn villager(i: usize) -> Body {
    let man = Build { leg: 1.08, torso: 0.93, shoulders: 0.84, hips: 0.90, head: 1.26, bulk: 0.82, scale: 0.95, ..Build::default() };
    let woman = Build { leg: 1.11, torso: 0.90, arm: 0.94, shoulders: 0.70, hips: 0.90, head: 1.30, low: 0.008, bulk: 0.71, scale: 0.90 };
    let d = Folk { female: false, build: man, skin: 0xeab994, hair: 0x4a2c18, tip: 0x8a5a34, top: 0xd8c8a0, low: 0x5a5040, accent: 0x7a6236, hat: 1, beard: 0.0, iris: [0x3c5230, 0xa0c878], line: 0x382214 };
    folk(match i {
        0 => d,
        1 => Folk { female: true, build: woman, skin: 0xfad2b8, top: 0xf0e4cc, low: 0xa04a5c, accent: 0x3f8f88, hat: 2, hair: 0x7a3a18, tip: 0xc07840, iris: [0x5a3018, 0xd89050], line: 0x5a2a14, ..d },
        2 => Folk { build: Build { leg: 0.98, shoulders: 0.78, bulk: 0.76, scale: 0.93, ..man }, skin: 0xe8c0a4, hair: 0xb0aeb4, tip: 0xf4f2f0, top: 0x9aa08c, low: 0x4a4a46, accent: 0x46607c, hat: 0, beard: 0.17, iris: [0x44505c, 0xa8bccc], line: 0x8c8a90, ..d },
        _ => Folk { female: true, skin: 0xb67a50, top: 0xf0e0b0, low: 0x2f7480, accent: 0xd88430, hat: 0, hair: 0x1c1418, tip: 0x46343a, iris: [0x3a2010, 0xb87838], line: 0x140c0c, build: woman, ..d },
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Arm {
    /// A blade that has been out in the rain.
    Dented,
    /// A blade somebody has paid for.
    Good,
    /// A blade one keeps.
    Fine,
    /// A smith's hammer.
    Hammer,
    /// Something heavy at both ends.
    Maul,
    /// Ash, iron, a tassel.
    Spear,
    /// A piece of root with opinions.
    Club,
    /// Grown rather than carved.
    Staff,
    /// Half its size, and its colour: a plate, a book, a box.
    Slab(Vec3, u32),
}

/// Something to hold, modelled point up around the grip.
pub(crate) fn arm(a: Arm, b: &mut Builder) {
    let wood = cloth(0x8a5a34);
    let glow = |c: u32, e: f32| Mat { emissive: e, ..Mat::hex(c, layer::NONE, 0.4) };
    let y0 = 0.075;
    // A cut stone: two pyramids, base to base.
    let gem = |b: &mut Builder, c: Vec3, r: Vec3, m: Mat| {
        b.with(m);
        b.at(c, Quat::IDENTITY);
        b.lathe(&[(0.0, -r.y), (r.x, 0.0), (0.0, r.y)], 6, true);
        b.pop();
    };
    match a {
        Arm::Dented => {
            // It has been out in the rain for longer than anyone remembers.
            let s = [
                (0.0, 0.026, 0.026), (0.05, 0.028, 0.028), (0.29, 0.027, 0.027), (0.31, 0.027, 0.018), (0.345, 0.027, 0.026), (0.56, 0.025, 0.025), (0.575, 0.017, 0.025),
                (0.60, 0.019, 0.025), (0.625, 0.025, 0.025), (0.74, 0.024, 0.024), (0.752, 0.024, 0.014), (0.79, 0.023, 0.023), (0.93, 0.019, 0.019), (0.955, 0.004, 0.016), (1.0, -0.004, 0.006),
            ];
            blade(b, y0, 0.72, 0.012, 0.58, &s, steel(0x8a7f74, 0.52), steel(0xb7aca0, 0.42));
            hilt(b, 0.080, steel(0x7a5a40, 0.55), leather(0x5a4030));
            // A strip of the wrapping has come loose.
            b.with(cloth(0xb9a68a));
            b.tube(&[v3(0.012, -0.070, 0.0), v3(0.028, -0.100, 0.004), v3(0.024, -0.140, 0.0), v3(0.036, -0.176, -0.006)], &[0.0030, 0.0085, 0.0080, 0.0010], 4, 0.18, Vec3::Z, true);
        }
        Arm::Good => {
            let s = [(0.0, 0.024, 0.024), (0.03, 0.033, 0.033), (0.10, 0.030, 0.030), (0.78, 0.028, 0.028), (0.88, 0.026, 0.026), (1.0, 0.0, 0.0)];
            blade(b, y0, 0.80, 0.014, 0.50, &s, steel(0xa9b2c4, 0.30), steel(0xe6ebf4, 0.22));
            hilt(b, 0.0, steel(0xd0a04a, 0.30), leather(0x2f4a86));
            // Brass quillons that sweep forward, and the guild's blue stone.
            b.with(steel(0xd0a04a, 0.30));
            for s in [-1.0f32, 1.0] {
                b.tube(&[v3(0.0, y0 - 0.002, 0.0), v3(s * 0.045, y0 + 0.002, 0.0), v3(s * 0.085, y0 + 0.018, 0.0), v3(s * 0.112, y0 + 0.052, 0.0)], &[0.0165, 0.0125, 0.0100, 0.0010], 6, 0.8, Vec3::Z, true);
            }
            for z in [-1.0f32, 1.0] {
                gem(b, v3(0.0, y0 - 0.001, z * 0.0100), v3(0.0105, 0.0140, 0.0), Mat { emissive: 0.35, ..Mat::hex(0x3f8fff, layer::NONE, 0.25) });
            }
        }
        Arm::Fine => {
            // Night-blue steel that widens towards the point, forked around a splinter of star.
            let s = [(0.10, 0.043, 0.043), (0.16, 0.036, 0.036), (0.26, 0.031, 0.031), (0.56, 0.038, 0.038), (0.72, 0.040, 0.040), (0.86, 0.031, 0.031), (1.0, 0.0, 0.0)];
            let (night, light) = (steel(0x2d3a63, 0.26), glow(0x7fdcff, 1.25));
            blade(b, y0, 0.90, 0.016, 0.62, &s, night, light);
            for x in [-1.0f32, 1.0] {
                // The two horns of the fork, and barbs outside them.
                b.with(night);
                b.tube(&[v3(x * 0.017, y0 - 0.004, 0.0), v3(x * 0.034, y0 + 0.030, 0.0), v3(x * 0.036, y0 + 0.066, 0.0), v3(x * 0.026, y0 + 0.108, 0.0)], &[0.0090, 0.0120, 0.0110, 0.0080], 6, 0.62, Vec3::Z, true);
                b.with(light);
                b.tuft(v3(x * 0.040, y0 + 0.066, 0.0), v3(x * 0.55, 1.0, 0.0), Vec3::Z, 0.058, 0.0085, 0.0);
                b.with(steel(0xe0b65c, 0.26));
                for (y, l, a) in [(0.010f32, 0.128f32, 0.36f32), (0.000, 0.098, 0.12), (-0.009, 0.066, -0.12)] {
                    for z in [-1.0f32, 1.0] {
                        b.tuft(v3(x * 0.008, y0 + y, 0.0), v3(x, a, 0.0), Vec3::Z * z, l, 0.0115, 0.0);
                    }
                }
            }
            gem(b, v3(0.0, y0 + 0.054, 0.0), v3(0.0145, 0.036, 0.0), glow(0xc8f4ff, 2.6));
            hilt(b, 0.0, steel(0xe0b65c, 0.26), leather(0x2a3358));
            for z in [-1.0f32, 1.0] {
                gem(b, v3(0.0, y0 + 0.001, z * 0.0100), v3(0.0100, 0.0120, 0.0), glow(0x5fd0ff, 1.6));
            }
            // Runes, small and even, up the middle.
            b.with(light);
            for i in 0..6 {
                let y = y0 + 0.26 + 0.090 * i as f32;
                for z in [-1.0f32, 1.0] {
                    b.at(v3(0.0, y, z * 0.0056), Quat::from_rotation_z([0.0, 0.6, -0.6][i % 3]));
                    b.cube(Vec3::ZERO, v3(0.0022, 0.019, 0.0014), 0.0004);
                    b.cube(v3([0.006, -0.006, 0.0][i % 3], 0.004, 0.0), v3(0.0075, 0.0018, 0.0014), 0.0004);
                    b.pop();
                }
            }
        }
        Arm::Hammer => {
            b.with(wood);
            b.cylinder(v3(0.0, -0.14, 0.0), v3(0.0, 0.33, 0.0), 0.0150, 0.0140, 8, true);
            b.with(steel(0x6d778c, 0.36));
            b.cube(v3(0.0, 0.34, 0.0), v3(0.060, 0.036, 0.036), 0.008);
            for x in [-1.0f32, 1.0] {
                b.cube(v3(x * 0.082, 0.34, 0.0), v3(0.020, 0.045, 0.045), 0.009);
            }
            b.with(steel(0xd0a04a, 0.30));
            b.cube(v3(0.0, 0.34, 0.0), v3(0.014, 0.0405, 0.0405), 0.004);
        }
        Arm::Maul => {
            // An office stamp, for somebody whose office is a valley.
            b.with(cloth(0x7a3b2e));
            b.lathe(&[(0.0, -0.400), (0.034, -0.385), (0.046, -0.345), (0.040, -0.300), (0.022, -0.270), (0.019, -0.10), (0.021, 0.40), (0.026, 0.80), (0.052, 0.86), (0.0, 0.862)], 10, true);
            b.with(steel(0xd0a04a, 0.30));
            for y in [-0.262f32, 0.46, 0.815] {
                b.lathe(&[(0.024, y - 0.014), (0.033, y), (0.024, y + 0.014)], 10, true);
            }
            b.with(steel(0x3c4152, 0.36));
            b.cube(v3(0.0, 0.960, 0.0), v3(0.205, 0.108, 0.108), 0.016);
            b.with(steel(0xd0a04a, 0.30));
            for x in [-0.120f32, 0.120] {
                b.cube(v3(x, 0.960, 0.0), v3(0.017, 0.114, 0.114), 0.005);
            }
            for x in [-1.0f32, 1.0] {
                b.with(cloth(0x4a1218)).cube(v3(x * 0.222, 0.960, 0.0), v3(0.020, 0.122, 0.122), 0.006);
                // The ink never dries.
                b.with(Mat { emissive: 0.55, ..cloth(0xe5202a) });
                b.cube(v3(x * 0.2425, 0.960, 0.0), v3(0.0025, 0.108, 0.108), 0.0);
                b.with(cloth(0x5a0f16));
                for (y, half) in [(0.052f32, 0.074f32), (0.018, 0.088), (-0.018, 0.058), (-0.052, 0.080)] {
                    b.cube(v3(x * 0.2455, 0.960 + y, 0.004), v3(0.0025, 0.0105, half), 0.0);
                }
            }
        }
        Arm::Spear => {
            b.with(wood);
            b.cylinder(v3(0.0, -0.95, 0.0), v3(0.0, 1.05, 0.0), 0.0150, 0.0140, 8, true);
            b.with(steel(0xb9862f, 0.40));
            b.lathe(&[(0.019, 0.97), (0.023, 1.00), (0.018, 1.03), (0.018, 1.07), (0.010, 1.10)], 8, true);
            b.lathe(&[(0.0, -0.99), (0.018, -0.94), (0.019, -0.90)], 8, true);
            let s = [(0.0, 0.010, 0.010), (0.10, 0.030, 0.030), (0.30, 0.040, 0.040), (0.42, 0.034, 0.034), (1.0, 0.0, 0.0)];
            blade(b, 1.07, 0.32, 0.018, 0.46, &s, steel(0xa7b0c0, 0.30), steel(0xe4e9f2, 0.24));
            // A red tassel, so that blood does not run down to the hands. Mostly it looks good.
            for i in 0..9 {
                let a = i as f32 / 9.0 * TAU;
                b.with(cloth([0xc0392f, 0xa32c2a][i % 2]));
                let o = v3(a.sin(), 0.0, a.cos());
                b.tuft(v3(0.0, 0.985, 0.0) + o * 0.010, o * 0.34 - Vec3::Y, o, 0.115 + 0.02 * (i % 3) as f32, 0.0125, 0.0);
            }
        }
        Arm::Club => {
            b.with(cloth(0x7a5136));
            let pts: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(0.014 * (t * 7.0).sin(), lerp(-0.10, 0.54, t), 0.012 * (t * 5.0).cos()) }).collect();
            b.tube(&pts, &[0.020, 0.017, 0.018, 0.023, 0.032, 0.046, 0.060, 0.066, 0.046], 7, 1.0, Vec3::Z, true);
            b.with(cloth(0xb49a72));
            for i in 0..3 {
                let y = -0.045 + 0.030 * i as f32;
                b.lathe(&[(0.0195, y - 0.012), (0.0235, y), (0.0195, y + 0.012)], 8, true);
            }
            b.with(cloth(0xe9e0c8));
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let d = v3(a.sin(), 0.25, a.cos()).normalize();
                let p = v3(0.0, 0.32 + 0.019 * i as f32, 0.0) + d * 0.046;
                b.cylinder(p, p + d * 0.052, 0.0110, 0.0005, 5, false);
            }
        }
        Arm::Staff => {
            // Grown rather than carved: the head curls round a light.
            b.with(cloth(0x9a7350));
            let pts: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; v3(0.016 * (t * 6.0).sin(), lerp(-0.95, 0.72, t), 0.0) }).collect();
            b.tube(&pts, &[0.0130, 0.0150, 0.0145, 0.0150, 0.0145, 0.0150, 0.0145, 0.0150, 0.0160, 0.0175, 0.0190], 8, 1.0, Vec3::Z, true);
            let c = v3(0.010, 0.905, 0.0);
            let curl: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; let a = -PI * 0.5 - t * 5.1; c + v3(a.cos(), a.sin(), 0.10 * (t * PI).sin()) * lerp(0.185, 0.088, t.sqrt()) }).collect();
            let r: Vec<f32> = (0..=16).map(|i| lerp(0.0190, 0.0050, (i as f32 / 16.0).powf(1.2))).collect();
            b.tube(&curl, &r, 8, 1.0, Vec3::Z, true);
            gem(b, c, v3(0.030, 0.054, 0.0), glow(0x7ff0c0, 1.9));
            for (y, a) in [(0.70f32, 0.9f32), (0.64, -1.0), (0.75, 2.4)] {
                b.with(cloth(0x7fb85a));
                b.tuft(v3(0.0, y, 0.0), v3(a.sin(), 0.55, a.cos() * 0.6), Vec3::Y, 0.078, 0.0165, 0.12);
            }
        }
        Arm::Slab(half, c) => {
            b.with(cloth(c)).cube(Vec3::Y * half.y, half, half.min_element() * 0.4);
        }
    }
}
