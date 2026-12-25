//! Vantage, level 99, the best in the world: everything that time and money can get, and the taste to
//! leave half of it at home. One plays this figure for ninety seconds and sees it from behind, so that is
//! the side it was made for.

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

const IVORY: u32 = 0xf7f4ec;
const MIDNIGHT: u32 = 0x262c52;

fn gold() -> Mat {
    steel(0xf0c262, 0.20)
}
/// The light that comes out of the crack in the sky. There is a shop that sells it.
fn crack() -> Mat {
    Mat::glow(0x9fe9ff, 1.7)
}

/// White, and blown back by a wind that is not there for anybody else.
fn hair() -> Vec<Lock> {
    let l = |root: [f32; 2], tip: [f32; 3], w: f32, puff: f32, bend: f32, n: u8, fan: f32, flip: f32| lock(root, tip, w, puff).bend(bend).split(n, fan).flip(flip).fine();
    let mut all = vec![
        // The nape, in three layers.
        l([150.0, 2.0], [46.0, -108.0, -76.0], 17.0, 7.0, 4.0, 2, 20.0, 9.0),
        l([178.0, 2.0], [4.0, -128.0, -92.0], 20.0, 8.0, -3.0, 3, 26.0, 11.0),
        l([208.0, 2.0], [-42.0, -112.0, -78.0], 18.0, 7.0, -4.0, 2, 20.0, 9.0),
        l([130.0, 30.0], [82.0, -66.0, -84.0], 19.0, 13.0, 6.0, 2, 24.0, 15.0),
        l([158.0, 36.0], [38.0, -70.0, -126.0], 22.0, 14.0, 5.0, 3, 32.0, 17.0),
        l([190.0, 36.0], [-22.0, -60.0, -134.0], 22.0, 14.0, -5.0, 3, 32.0, 17.0),
        l([220.0, 32.0], [-72.0, -72.0, -100.0], 20.0, 13.0, -6.0, 2, 26.0, 15.0),
        l([122.0, 54.0], [106.0, -20.0, -76.0], 21.0, 17.0, 8.0, 2, 26.0, 17.0),
        l([150.0, 62.0], [68.0, -10.0, -138.0], 23.0, 18.0, 7.0, 3, 34.0, 18.0),
        l([182.0, 64.0], [-4.0, 4.0, -156.0], 24.0, 18.0, -5.0, 3, 36.0, 18.0),
        l([214.0, 62.0], [-76.0, -8.0, -134.0], 23.0, 18.0, -8.0, 3, 34.0, 18.0),
        l([242.0, 54.0], [-106.0, -14.0, -70.0], 20.0, 17.0, -8.0, 2, 26.0, 16.0),
        l([160.0, 78.0], [52.0, 56.0, -138.0], 20.0, 23.0, 8.0, 2, 26.0, 11.0),
        l([196.0, 78.0], [-46.0, 60.0, -136.0], 20.0, 23.0, -8.0, 2, 26.0, 11.0),
        // Round the ears.
        l([62.0, 36.0], [77.0, -58.0, 26.0], 9.0, 10.0, -3.0, 2, 9.0, 4.0),
        l([80.0, 50.0], [98.0, -28.0, -8.0], 17.0, 16.0, 6.0, 2, 22.0, 13.0),
        l([98.0, 66.0], [108.0, 14.0, -44.0], 19.0, 19.0, 8.0, 2, 24.0, 12.0),
        l([-62.0, 36.0], [-77.0, -48.0, 28.0], 9.0, 10.0, 3.0, 2, 9.0, 4.0),
        l([-80.0, 50.0], [-98.0, -22.0, -14.0], 17.0, 16.0, -6.0, 2, 22.0, 13.0),
        l([-98.0, 66.0], [-107.0, 20.0, -50.0], 19.0, 19.0, -8.0, 2, 24.0, 12.0),
    ];
    // Away from the forehead to one side, and one strand that was told to stay.
    all.extend(fall([166.0, 70.0], &[[-66.0, -30.0, 10.0, -6.0], [-55.0, -10.0, 12.0, -8.0], [-42.0, 6.0, 13.0, -9.0], [-28.0, 18.0, 12.0, -9.0], [-14.0, 27.0, 11.0, -7.0], [6.0, 24.0, 11.0, 7.0], [20.0, 9.0, 12.0, 9.0], [33.0, -8.0, 12.5, 10.0], [47.0, -2.0, 12.0, 9.0], [59.0, -16.0, 11.0, 7.0], [69.0, -38.0, 9.0, 5.0]], 16.0));
    all
}

/// Three thin rings that hang a hand's breadth behind the head. The widest has ninety-nine marks on it.
fn halo(b: &mut Body) {
    let (c, hs) = (b.head(), b.build.head);
    let shine = Mat::glow(0xffdf9c, 2.6);
    let mut m = Builder::new();
    m.push(Mat4::from_scale_rotation_translation(Vec3::splat(hs), Quat::from_rotation_x(-0.10), c + v3(0.0, 0.022, 0.178) * hs));
    let ring = |r: f32, up: f32, z: f32| -> Vec<Vec3> { (0..=72).map(|i| { let a = i as f32 / 72.0 * TAU; v3(a.sin() * r, up + a.cos() * r, z) }).collect() };
    m.with(shine);
    // They touch where they are highest, like ripples from a stone.
    m.tube(&ring(0.146, 0.000, 0.000), &[0.0044; 73], 6, 1.0, Vec3::Z, false);
    m.tube(&ring(0.190, -0.034, 0.010), &[0.0034; 73], 6, 1.0, Vec3::Z, false);
    m.tube(&ring(0.246, -0.080, 0.022), &[0.0052; 73], 6, 1.0, Vec3::Z, false);
    for i in 0..99 {
        let a = i as f32 / 99.0 * TAU;
        let long = if i % 9 == 0 { 0.0240 } else { 0.0095 };
        let o = v3(a.sin(), a.cos(), 0.0);
        let mid = v3(0.0, -0.080, 0.022);
        m.beam(mid + o * 0.250, mid + o * (0.250 + long), if i % 9 == 0 { 0.0056 } else { 0.0032 }, 0.0030, Vec3::Z, 0.0);
    }
    // Where all three meet there is a small star.
    m.with(crack());
    m.at(v3(0.0, 0.166, 0.012), Quat::IDENTITY);
    for (x, y) in [(0.0095f32, 0.0400f32), (0.0290, 0.0085)] {
        m.push(Mat4::from_scale(v3(x, y, 0.0050)));
        m.lathe(&[(0.0, -1.0), (1.0, 0.0), (0.0, 1.0)], 4, true);
        m.pop();
    }
    m.pop();
    m.pop();
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);
}

/// Over each shoulder three crescents, like ripples from the stone that made the halo. They touch neither
/// him nor one another, and when he turns they arrive one by one.
fn ripples(b: &mut Body, s: usize) {
    let x = SIDE[s];
    let a = b.j(ARM[s]);
    let white = steel(0xf4f3f0, 0.30);
    // Radius, from where to where (0 is up, outwards positive), half width at the widest, and how far it is
    // turned out of the plane of the shoulders.
    for (r, from, to, w, fan, stiff) in [(0.124f32, -0.42f32, 1.62f32, 0.0180f32, -0.42f32, 15.0f32), (0.170, -0.12, 1.42, 0.0185, 0.0, 11.0), (0.218, 0.08, 1.20, 0.0170, 0.42, 8.0)] {
        let turn = Quat::from_rotation_y(x * fan);
        let c = a + v3(-x * 0.004, -0.012, 0.004);
        let at = |t: f32, off: f32| { let q = lerp(from, to, t); c + turn * v3(x * q.sin(), q.cos(), 0.0) * (r + off) };
        const N: usize = 26;
        let full = |t: f32| w * (t * PI).sin().max(0.0).powf(0.62);
        let line = |k: f32, more: f32| -> Vec<Vec3> { (0..=N).map(|i| { let t = i as f32 / N as f32; at(t, k * full(t) + more) }).collect() };
        let thin = |k: f32| -> Vec<f32> { (0..=N).map(|i| k * (0.35 + 0.65 * (i as f32 / N as f32 * PI).sin().max(0.0).sqrt())).collect() };
        let up = turn * Vec3::Z;
        let mut m = Builder::new();
        m.with(white);
        m.tube(&line(0.0, 0.0), &(0..=N).map(|i| full(i as f32 / N as f32).max(0.0006)).collect::<Vec<_>>(), 8, 0.46, up, true);
        m.with(gold());
        m.tube(&line(1.0, 0.0), &thin(0.0052), 6, 1.0, up, true);
        // What holds it up there.
        m.with(crack());
        m.tube(&line(-1.0, -0.0010), &thin(0.0036), 5, 1.0, up, true);
        hovering(b, m, CLAV[s], c, at(0.5, 0.0), stiff);
    }
}

/// Half a cape, over the left shoulder, woven from light: lamplight above, and further down whatever is
/// behind the sky. It ends in five points, and after those in sparks.
fn cape(b: &mut Body) {
    let (n, a) = (b.j(NECK), b.j(ARM[L]));
    let hem = 0.215;
    let (rx, rz) = (a.x.abs() + 0.062, 0.128);
    let over = n.y + 0.030 - (a.y + 0.074);
    let long = n.y + 0.030 - over - hem;
    let cloth_ = Mat { emissive: 0.92, ..cloth(0xffffff) };
    let strings = [0.04f32, 0.22, 0.40, 0.58, 0.76, 0.94];
    let arms = |u: f32, v: f32| -smoothstep(0.02, 0.22, u) * smoothstep(0.86, 0.60, u) * smoothstep(0.10, 0.20, v) * smoothstep(0.52, 0.26, v) * 0.62;
    let mut lines = Cord::drape(cloth_, 0.026, 5);
    for c in &mut lines {
        c.mat = Mat { emissive: 0.92, ..cloth_.tint(if c.r > 0.01 { 0.70 } else { 0.46 }) };
    }
    let beam = Mat::glow(0xffffff, 1.5);
    let mut g = Rng::new(99);
    for i in 0..5 {
        // A thread of light down to every point.
        let u = (i as f32 + 0.5) / 5.0;
        lines.push(Cord { mat: beam, r: 0.0058, path: (0..=18).map(|k| Vec2::new(u, lerp(0.995, 0.24 + 0.05 * (i % 2) as f32, k as f32 / 18.0))).collect(), taper: true });
        // And then it comes apart, the smaller the further.
        for k in 0..6 {
            let (x, y) = (u + g.range(-0.045, 0.045) * k as f32 / 3.0, 1.035 + 0.040 * k as f32 + g.range(0.0, 0.014));
            let r = 0.0150 * (1.0 - k as f32 / 7.5) * g.range(0.75, 1.0);
            for up in [-1.0f32, 1.0] {
                lines.push(Cord { mat: beam, r, path: (0..=2).map(|j| Vec2::new(x, y + up * r * 1.15 * j as f32 / 2.0)).collect(), taper: true });
            }
        }
    }
    // The three rings once more, as large as a shoulder blade, worked in the same light.
    for (r, w) in [(0.056f32, 0.0046f32), (0.082, 0.0040), (0.118, 0.0056)] {
        lines.push(Cord { mat: beam, r: w, path: (0..=40).map(|i| { let a = i as f32 / 40.0 * TAU; Vec2::new(0.735 + a.sin() * r / 0.50, 0.225 + (1.0 - a.cos()) * r * 0.80) }).collect(), taper: false });
    }
    let from = b.mesh.verts.len();
    b.sheet(
        &Sheet {
            parent: CHEST,
            cols: 50,
            rows: 30,
            strings: &strings,
            links: 6,
            hold: 0.15,
            thick: 0.005,
            stiff: 1.25,
            drag: 2.0,
            gravity: 0.72,
            wind: 0.95,
            swing: 1.15,
            keep: Keep::Legs(0.02),
            outside: cloth_,
            inside: cloth_.tint(0.80),
            trim: Some((Mat::glow(0xfff4d8, 1.6), 0.0052)),
            size: Vec2::new(0.9, 1.2),
            flip: true,
            cords: &lines,
            arms: Some(&arms),
            ..Sheet::default()
        },
        &move |u, v| {
            // From the left collar bone round the shoulder to the spine.
            let t = lerp(-0.385, -0.004, u) * TAU;
            let (sn, cs) = t.sin_cos();
            let edge = ((sn.abs() / rx).powf(2.4) + (cs.abs() / rz).powf(2.4)).powf(-1.0 / 2.4);
            let q = (v / 0.17).min(1.0);
            let d = ((v - 0.13) / 0.87).clamp(0.0, 1.4);
            let fold = 1.0 + 0.055 * d.sqrt() * ((t * 9.0).cos() + 0.35 * (t * 17.0 + 0.6).cos());
            let r = lerp(0.082, edge, (q * PI * 0.5).sin()) * fold + 0.185 * d.powf(0.85);
            // Longer behind than in front, and every fifth of it cut to a point.
            let point = 1.0 - 0.15 * (((u * 5.0).fract() - 0.5).abs() * 2.0).powf(1.25);
            let down = long * d * lerp(0.60, 1.0, smoothstep(0.0, 0.60, u)) * point;
            v3(n.x + sn * r - 0.050 * d, n.y + 0.030 - over * q * q - down, n.z - 0.004 + cs * r + 0.060 * d)
        },
    );
    let (top, sky, deep, gilt) = (n.y + 0.02, hex(0x8fe6ff), hex(0x9a7cff), hex(0xffe9b8));
    wash(b, from, &|p| {
        let t = saturate((top - p.y) / (top - hem));
        gilt.lerp(sky, smoothstep(0.26, 0.60, t)).lerp(deep, smoothstep(0.62, 0.98, t))
    });
    b.mesh.pen(from, 0.0);
    // The clasp it hangs from.
    let mut m = Builder::new();
    let at = v3(-0.092, n.y - 0.050, -0.104);
    m.at(at, Quat::from_rotation_y(0.35) * Quat::from_rotation_x(-PI * 0.5 + 0.5));
    m.with(gold());
    m.lathe(&[(0.0, 0.010), (0.012, 0.0095), (0.023, 0.004), (0.026, -0.004)], 24, true);
    m.with(crack());
    m.lathe(&[(0.0105, 0.0095), (0.0060, 0.0135), (0.0, 0.0145)], 14, false);
    m.pop();
    b.attach(CHEST, m);
}

pub(crate) fn vantage() -> Body {
    let mut b = Body::new(Build { leg: 1.20, torso: 0.95, arm: 1.03, shoulders: 0.96, hips: 0.86, head: 1.12, low: 0.0, bulk: 0.80, scale: 1.04 });
    b.coarse *= 1.05;
    let white = cloth(IVORY);
    let pearl = cloth(0xd3d6e4);
    let night = cloth(MIDNIGHT);
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let under = top(&b, &Top { g: 0.008, female: 0.18, sleeve: 0.50, cuff: 0.0, bare: false });
    let mut coat = top(&b, &Top { g: 0.022, female: 0.18, sleeve: 0.88, cuff: 0.010, bare: false });
    let whole = coat.clone();
    let throat = Solid::Limb { a: v3(0.0, n.y - 0.160, -0.150), b: v3(0.0, n.y + 0.036, -0.056), ra: 0.004, rb: 0.074 };
    coat.push(throat, CHEST, 0.004, true);
    let pants = legs(&b, 0.009);
    let mut gloves = Field::default();
    for s in 0..2 {
        b.hand(&mut gloves, s, 0.70, 0.0024, 0);
        b.hand(&mut gloves, s, 0.70, 0.0012, 1);
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        gloves.limb(FORE[s], e.lerp(w, 0.60), w, 0.050, 0.030, 0.010);
    }
    for f in [&under, &coat, &pants, &gloves] {
        b.occlude(f);
    }
    let looks = Face {
        iris: [0x15667e, 0x92f2ff], line: 0x4a3d48, skin: 0xb9825a, lips: 0xa05e4c, jaw: 0.96, chin: 0.95, nose: 0.90, tip: -50.5, grace: 0.34, eye: [34.8, -11.5, 21.5, 11.8], tilt: 0.18, soft: 0.16, pupil: 1.04, lash: 0.46, flick: 0.32,
        brow: [18.6, 21.0, 3.2, 0.14, 0.08], mouth: [-70.5, 13.5, 0.04, 0.24], glow: 0.55, ..Face::default()
    };
    b.face(&looks);
    b.hair(&Hair { root: 0xc3c6da, tip: 0xffffff, full: 13.0, ..Hair::default() }, &hair());
    halo(&mut b);

    let folds = b.creases(0.0052);
    b.wear_folded(&pants, 0.0130, 0.04, Some(&folds), &|_, _| pearl);
    b.trousers(&pants, pearl);
    b.wear(&under, 0.0130, 0.04, &|_, _| night);
    b.wear_folded(&coat, 0.0108, 0.045, Some(&folds), &|_, _| white);
    b.seams(&coat, white, true, &[]);
    b.elbows(&coat, white);
    b.neckline(&whole, throat, 0.0090, gold());
    // Down the front one line of gold and no buttons. How it is closed is part of the price.
    let line: Vec<Vec3> = (0..=14).map(|i| v3(0.0, lerp(n.y - 0.166, h.y - 0.012, i as f32 / 14.0), -0.3)).collect();
    b.band(&whole, &line, 0.0080, 0.0030, 0.0006, gold());
    for x in [-1.0f32, 1.0] {
        let panel: Vec<Vec3> = [v3(x * 0.128, n.y - 0.120, -0.3), v3(x * 0.090, n.y - 0.200, -0.3), v3(x * 0.066, h.y + 0.130, -0.3), v3(x * 0.082, h.y - 0.010, -0.3)].to_vec();
        b.band(&whole, &(0..=16).map(|i| curve(&panel, i as f32 / 16.0)).collect::<Vec<_>>(), 0.0052, 0.0024, 0.0005, gold());
    }
    // ---- The back
    // A stole as dark as the sky was before it cracked, with a line of light down the middle; across it,
    // between the shoulder blades, the three rings.
    let gilt = Mat { emissive: 0.30, ..gold() };
    let c = v3(0.0, n.y - 0.118, 0.4);
    let down = |x: f32, from: f32| -> Vec<Vec3> { (0..=22).map(|i| v3(x, lerp(from, h.y - 0.016, i as f32 / 22.0), 0.4)).collect() };
    b.band(&whole, &down(0.0, n.y - 0.020), 0.074, 0.0011, 0.0016, night);
    for x in [-0.0385f32, 0.0385] {
        b.band(&whole, &down(x, n.y - 0.020), 0.0080, 0.0011, 0.0030, gilt);
    }
    let ring_on = |r: f32| -> Vec<Vec3> { (0..=40).map(|i| { let a = i as f32 / 40.0 * TAU; c + v3(a.sin() * r, (a.cos() - 1.0) * r, 0.0) }).collect() };
    for (r, w) in [(0.042f32, 0.0075f32), (0.062, 0.0060), (0.090, 0.0090)] {
        b.band(&whole, &ring_on(r), w, 0.0011, 0.0042, gilt);
    }
    let from = b.mesh.verts.len();
    b.band(&whole, &down(0.0, c.y - 0.196), 0.0105, 0.0011, 0.0040, crack());
    b.stud(&whole, c - Vec3::Y * 0.042, |m| {
        m.with(crack());
        m.at(Vec3::Z * 0.009, Quat::IDENTITY);
        for q in [v3(0.0100, 0.0330, 0.0060), v3(0.0250, 0.0080, 0.0060)] {
            m.push(Mat4::from_scale(q));
            m.lathe(&[(0.0, -1.0), (1.0, 0.0), (0.0, 1.0)], 4, true);
            m.pop();
        }
        m.pop();
    });
    b.mesh.pen(from, 0.0);
    // Feathers of gold from the stole out to the sides, each shorter than the one above it.
    for x in [-1.0f32, 1.0] {
        for i in 0..5 {
            let t = i as f32 / 4.0;
            let y0 = lerp(c.y - 0.120, h.y + 0.070, t);
            let wide = lerp(0.112, 0.050, t);
            let feather: Vec<Vec3> = (0..=14).map(|j| { let u = j as f32 / 14.0; v3(x * (0.044 + wide * u), y0 + (0.082 - 0.030 * t) * u.powf(1.7), 0.4) }).collect();
            b.band(&whole, &feather, 0.0100, 0.0011, 0.0024, gilt);
        }
    }
    b.collar(0.112, Vec2::new(0.090, 0.090), 0.16, 0.130, white, night, Some((gold(), 0.0036)));
    // The coat below the belt: parted in front and behind, long enough to be seen turning round.
    let edge = |u: f32, m: Mat, r: f32| Cord { mat: m, r, path: (0..=20).map(|i| Vec2::new(u, lerp(0.03, 0.965, i as f32 / 20.0))).collect(), taper: false };
    for (from, to) in [(-0.440f32, -0.006f32), (0.006, 0.440)] {
        let back = if from < 0.0 { 0.955 } else { 0.045 };
        let mut cords = Cord::folds(white.tint(0.62), 0.0028, 4);
        cords.extend([edge(back, gilt, 0.0060), Cord::level(gilt, 0.0085, 0.930), Cord::level(gilt, 0.0034, 0.885)]);
        lined(&mut b, from, to, 0.165, 0.125, 0.012, white, night, Some((gilt, 0.0046)), cords);
    }
    belt(&mut b, &whole, 0.040, 0.034, gold(), None);
    b.stud(&whole, h + v3(0.0, 0.040, -0.3), |m| {
        m.at(Vec3::Z * 0.008, Quat::IDENTITY);
        m.with(gold());
        m.push(Mat4::from_scale(v3(0.030, 0.034, 0.010)));
        m.lathe(&[(0.0, -1.0), (1.0, 0.0), (0.0, 1.0)], 4, true);
        m.pop();
        m.pop();
    });
    for s in 0..2 {
        ripples(&mut b, s);
    }
    cape(&mut b);
    // ---- Hands and feet
    b.wear(&gloves, 0.0064, 0.010, &|_, _| white);
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        b.band(&gloves, &hoop(e, w, 0.625, 0.070, 0.0, -0.030, 26), 0.0120, 0.0044, 0.0006, gold());
        b.band(&gloves, &hoop(e, w, 0.900, 0.056, 0.0, 0.0, 20), 0.0060, 0.0030, 0.0006, gold());
        let (t, k, f) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let _ = t;
        // A plate before the shin that does not touch it either.
        b.leaf(SHIN[s], k + v3(0.0, 0.060, -0.082), v3(0.0, -0.985, 0.06), v3(0.0, 0.0, -1.0), Leaf { len: 0.300, w: 0.050, drop: 0.030, curl: 0.03 }, 0.0036, steel(0xf4f3f0, 0.30), gold());
        let mut m = Builder::new();
        m.with(gold());
        for y in [0.30f32, 0.62] {
            let q = f.lerp(k, y);
            let r: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; q + v3(a.sin() * 0.066, 0.006 * a.cos(), a.cos() * 0.066 + 0.008) }).collect();
            m.tube(&r, &[0.0040; 21], 6, 1.0, Vec3::Y, false);
        }
        b.attach(SHIN[s], m);
    }
    b.boots(0.010, 0.86, leather(IVORY), steel(0xc99c48, 0.4), None);
    b
}
