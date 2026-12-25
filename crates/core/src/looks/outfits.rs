//! What people wear on the other side of the crack. Six sets of clothes follow from where somebody
//! says they come from, four more hang beside them, and one is made of Wicksteel and hangs nowhere.
//!
//! Each of them has an outline of its own from ten metres away, a hem at a height of its own, and one
//! thing that is not the same on both sides. Three dyes go through all of it; leather stays leather.

use super::frames::Frame;
use super::person::Person;
use super::wear::{self, neck, Hung, Leg, Tails, Top};
use super::work;
use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

/// Where one can come from, and the dyes one arrives in.
pub static ORIGINS: [(&str, [u8; 3]); 6] = [
    ("courier", [11, 2, 7]),
    ("debtor", [9, 2, 4]),
    ("gambler", [14, 3, 7]),
    ("clerk", [13, 3, 5]),
    ("warden", [0, 7, 8]),
    ("nobody", [1, 12, 5]),
];

/// Somebody at the tailor's: measures, and the three dyes.
struct Fit<'a> {
    p: &'a Person,
    k: &'a Frame,
    /// Where the neck begins, and the hips.
    n: Vec3,
    h: Vec3,
    /// How far the belly pushes everything forward.
    deep: f32,
    a: Mat,
    b: Mat,
    c: Mat,
}

pub fn dress(b: &mut Body, p: &Person, outfit: u8, dyes: [u32; 3]) {
    let [d, e, f] = dyes.map(cloth);
    let t = Fit { p, k: &p.frame, n: b.j(NECK), h: b.j(HIPS), deep: 0.05 * p.frame.belly, a: d, b: e, c: f };
    match outfit {
        0 => courier(b, &t),
        1 => debtor(b, &t),
        2 => gambler(b, &t),
        3 => clerk(b, &t),
        4 => warden(b, &t),
        5 => work::nobody(b, p, t.a, t.b, t.c),
        6 => robes(b, &t),
        7 => plate(b, &t),
        8 => leathers(b, &t),
        9 => wraps(b, &t),
        _ => wicksteel(b, &t),
    }
}

// ---------------------------------------------------------------- Things that turn up more than once

const BRASS: u32 = 0xd2a24a;
const IRON: u32 = 0x9aa0ac;

fn brass() -> Mat {
    steel(BRASS, 0.30)
}

/// Trousers with all their folds.
fn trousers(b: &mut Body, l: Leg, m: Mat) -> Field {
    let f = wear::legs(b, l);
    b.occlude(&f);
    let folds = b.creases(if l.g > 0.010 { 0.0062 } else { 0.0042 });
    b.wear_folded(&f, 0.0132, 0.04, Some(&folds), &|_, _| m);
    b.trousers(&f, m);
    f
}

/// The front of a coat cut open, from beside the throat down to a height.
fn opening(t: &Fit, y: f32, low: f32, high: f32) -> Solid {
    Solid::Limb { a: v3(0.0, y, -0.190 - t.deep), b: v3(0.0, t.n.y + 0.030, -0.066), ra: low, rb: high }
}

/// Cuts both arms off where a sleeveless thing ends.
fn armhole(b: &Body, s: usize, r: Vec2) -> Solid {
    let k = b.build.bulk.sqrt();
    Solid::Ball { c: b.j(ARM[s]) + v3(SIDE[s] * 0.040, -0.024, 0.0), r: v3(r.x * k, r.y * k, 0.24), rot: Quat::from_rotation_z(SIDE[s] * 0.10) }
}

/// A bag at the hip, its broad side outwards, and what sticks out of it.
fn satchel(b: &mut Body, x: f32, hide: Mat, trim: Mat) {
    let q = b.build.hips.max(b.build.bulk);
    let mut m = Builder::new();
    m.at(b.j(HIPS) + v3(x * (0.150 * q + 0.052), -0.118, 0.040), Quat::from_rotation_y(x * PI * 0.5) * Quat::from_rotation_x(-0.16));
    m.with(hide);
    m.cube(v3(0.0, 0.0, 0.0), v3(0.094, 0.066, 0.027), 0.014);
    m.with(hide.tint(1.18));
    m.cube(v3(0.0, 0.026, 0.027), v3(0.098, 0.044, 0.0052), 0.004);
    m.with(hide.tint(0.72));
    for s in [-1.0f32, 1.0] {
        m.cube(v3(s * 0.052, 0.006, 0.033), v3(0.0085, 0.050, 0.0034), 0.002);
        m.with(brass());
        m.cube(v3(s * 0.052, -0.028, 0.037), v3(0.0120, 0.0095, 0.0030), 0.002);
        m.with(hide.tint(0.72));
    }
    m.with(trim);
    m.cube(v3(0.0, 0.028, 0.033), v3(0.022, 0.020, 0.0022), 0.0015);
    // Two letters that should have been there yesterday.
    m.with(cloth(0xf4efe2));
    m.at(v3(-0.020, 0.074, -0.004), Quat::from_rotation_z(0.20));
    m.cube(Vec3::ZERO, v3(0.050, 0.030, 0.0022), 0.0);
    m.pop();
    m.with(cloth(0xe6dcc6));
    m.at(v3(0.030, 0.070, 0.006), Quat::from_rotation_z(-0.13));
    m.cube(Vec3::ZERO, v3(0.044, 0.026, 0.0022), 0.0);
    m.with(Mat::hex(0xc02a22, layer::NONE, 0.4));
    m.at(v3(0.004, 0.014, 0.0022), Quat::from_rotation_x(PI * 0.5));
    m.lathe(&[(0.0, 0.0030), (0.0085, 0.0024), (0.0098, 0.0)], 10, false);
    m.pop();
    m.pop();
    m.pop();
    b.attach(HIPS, m);
}

/// A lantern, lit, hung from something at `p`.
fn lantern(b: &mut Body, bone: u8, p: Vec3, k: f32, frame: Mat, light: u32) {
    let mut m = Builder::new();
    m.at(p, Quat::IDENTITY);
    m.with(frame);
    let hook: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * PI; v3(a.cos() * 0.021, -0.016 + a.sin() * 0.026, 0.0) * k }).collect();
    m.tube(&hook, &[0.0028 * k; 13], 6, 1.0, Vec3::Z, true);
    m.at(v3(0.0, -0.066, 0.0) * k, Quat::IDENTITY);
    let l = |m: &mut Builder, r: &[(f32, f32)], n: u32| m.lathe(&r.iter().map(|(x, y)| (x * k, y * k)).collect::<Vec<_>>(), n, true);
    l(&mut m, &[(0.0, 0.056), (0.010, 0.052), (0.014, 0.044), (0.036, 0.028), (0.036, 0.022), (0.026, 0.022)], 6);
    l(&mut m, &[(0.026, -0.034), (0.034, -0.034), (0.034, -0.043), (0.0, -0.043)], 6);
    for i in 0..6 {
        let a = (i as f32) / 6.0 * TAU;
        let (x, z) = (a.cos() * 0.0285 * k, a.sin() * 0.0285 * k);
        m.cylinder(v3(x, -0.034 * k, z), v3(x, 0.022 * k, z), 0.0024 * k, 0.0024 * k, 5, false);
    }
    m.with(Mat::glow(light, 2.2));
    l(&mut m, &[(0.0, 0.022), (0.023, 0.020), (0.024, -0.005), (0.022, -0.033), (0.0, -0.034)], 10);
    m.pop();
    m.pop();
    b.attach(bone, m);
}

/// Two ends of a sash that has been tied over a hip.
fn ends(b: &mut Body, x: f32, len: (f32, f32), w: f32, m: Mat, trim: Mat) {
    let q = b.build.hips.max(b.build.bulk);
    let h = b.j(HIPS);
    for (i, l) in [len.0, len.1].into_iter().enumerate() {
        let o = i as f32 * 0.030;
        let p = h + v3(x * (0.112 * q + 0.022), 0.028, -0.110 * q - 0.012 + o * 1.3);
        let side = v3(0.62, 0.0, x * 0.78).normalize() * w * 0.5;
        let stripes = [0.93, 0.965].map(|v| Cord::level(trim, 0.0042, v)).to_vec();
        wear::hung(b, Hung { wide: 1.35, off: 0.035, waves: 1.2, strings: 1, links: 4, cords: stripes, wind: 1.0, trim: Some((m.tint(0.6), 0.0022)), ..Hung::new(HIPS, p - side, p + side, v3(x * 0.62, 0.0, -0.78), l, m) });
    }
    let mut k = Builder::new();
    k.with(m.tint(1.08));
    k.at(h + v3(x * (0.112 * q + 0.030), 0.040, -0.110 * q - 0.018), Quat::from_rotation_y(-x * 0.62));
    k.blob(2, |d| d * v3(0.027, 0.023, 0.018));
    k.pop();
    b.attach(HIPS, k);
}

/// Boots by the shape of the foot, with a turned-down top and as many straps as one likes.
fn boots(b: &mut Body, top: f32, hide: Mat, straps: Option<Mat>) {
    b.boots(0.0085, top, hide, leather(0x241d1a), straps);
}

// ---------------------------------------------------------------- Where one comes from

/// A short cape over the shoulder on which nothing is carried, a satchel under the other, and boots
/// to run in.
fn courier(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let hide = leather(0x8a5a36);
    trousers(b, Leg::CLOSE, t.a.tint(0.50));
    let f = wear::top(b, t.k, &Top { g: 0.014, sleeve: 0.93, cuff: 0.004, ..Top::default() });
    b.occlude(&f);
    let folds = b.creases(0.0060);
    b.wear_folded(&f, 0.0122, 0.04, Some(&folds), &|_, _| t.b);
    b.seams(&f, t.b, true, &[]);
    b.elbows(&f, t.b);
    b.cuffs(&f, &[(0.86, 0.022)], t.c);
    // It closes over the heart, with loops.
    let edge: Vec<Vec3> = (0..=16).map(|i| { let u = i as f32 / 16.0; v3(lerp(0.050, 0.030, u), lerp(n.y - 0.034, h.y + 0.050, u), -0.40) }).collect();
    b.band(&f, &edge, 0.0160, 0.0026, 0.0006, t.c);
    for i in 0..4 {
        let y = lerp(n.y - 0.090, h.y + 0.100, i as f32 / 3.0);
        let x = lerp(0.046, 0.032, (i as f32 + 0.6) / 3.6);
        wear::line(b, &f, v3(x - 0.034, y, -0.4), v3(x + 0.010, y, -0.4), Vec3::ZERO, 0.0056, t.a.tint(0.7));
        wear::knob(b, &f, v3(x - 0.036, y, -0.4), 0.0068, brass());
    }
    b.collar(0.050, neck(b, 0.007), 0.10, 0.070, t.b, t.b.tint(0.6), Some((t.c, 0.0036)));
    // The tunic is open over the right thigh: that is the leg that goes first.
    wear::tails(b, t.k, Tails { flare: 0.012, over: 0.006, trim: Some((t.c, 0.0050)), cords: Cord::folds(t.b.tint(0.42), 0.0028, 7), cut: |u| 0.30 * (1.0 - u).powi(3), ..Tails::new(-0.66, 0.31, 0.76, t.b) });
    let hips = wear::waist(&f, &wear::legs(b, Leg::CLOSE));
    wear::belt(b, &hips, 0.036, 0.034, hide.tint(0.62), Some(brass()));
    // The strap runs under the cape.
    wear::strap(b, &f, SIDE[L], 0.030, hide.tint(0.62));
    satchel(b, SIDE[R], hide, t.c);
    let wavy = [Cord::drape(t.a, 0.017, 4), vec![Cord::level(t.c, 0.0052, 0.925)]].concat();
    wear::mantle(b, 0.455, 1.105, &|u| 0.085 + 0.250 * smoothstep(0.05, 0.92, u), t.a, t.c.tint(0.85), Some((t.a.tint(0.55), 0.0038)), &wavy);
    // From the brooch under the arm to the other end: a cape on one shoulder has to be told to stay.
    let a = b.j(ARM[R]);
    let under = [v3(0.034, n.y - 0.046, -0.22), v3(0.086, n.y - 0.094, -0.20), v3(a.x - 0.012, a.y - 0.105, -0.09), v3(a.x - 0.002, a.y - 0.118, 0.010), v3(a.x - 0.022, a.y - 0.090, 0.13), v3(0.070, n.y - 0.070, 0.22)];
    let way: Vec<Vec3> = (0..=26).map(|i| curve(&under, i as f32 / 26.0)).collect();
    b.band(&f, &way, 0.020, 0.0040, 0.0010, t.a.tint(0.62));
    b.stud(&f, v3(0.036, n.y - 0.048, -0.30), |m| {
        // The sign of the post: a folded letter with wings, if one looks at it for long enough.
        m.at(v3(0.0, 0.0, 0.020), Quat::from_rotation_x(PI * 0.5));
        m.with(brass());
        m.lathe(&[(0.0, 0.0085), (0.0150, 0.0065), (0.0190, 0.0010), (0.0190, -0.012)], 14, true);
        m.with(t.c);
        m.lathe(&[(0.0, 0.0110), (0.0085, 0.0085), (0.0100, 0.0040)], 8, true);
        m.pop();
    });
    wear::gloves(b, hide.tint(0.70), 0.26, 0.28, false);
    wear::arms(b, t.p.tone.lit, -1.0, 0.28);
    boots(b, 0.60, hide, None);
    let boot = { let mut f = Field::default(); b.feet(&mut f, 0.0085, 0.60); f };
    for s in 0..2 {
        // Laced to the top, and a tongue at the heel to pull them on by.
        let (k, a) = (b.j(SHIN[s]), b.j(FOOT[s]));
        for u in [0.55f32, 0.70, 0.85] {
            wear::cuff(b, &boot, k, a, u, 0.0085, 0.0032, t.c);
        }
        let heel = a + v3(0.0, 0.055, 0.052);
        b.leaf(SHIN[s], heel, v3(SIDE[s] * 0.10, 0.80, 0.62), Vec3::Z, Leaf { len: 0.085, w: 0.020, drop: 0.008, curl: 0.20 }, 0.0016, t.c, t.c.tint(0.6));
    }
}

/// A good coat. Whoever it was made for was a size larger, and is still owed for it.
fn debtor(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let hide = leather(0x6a4a34);
    let grey = cloth(0x6e6a66);
    let legs = trousers(b, Leg { g: 0.015, knee: 0.074, hem: 0.066, end: 0.10 }, grey);
    let shirt = wear::top(b, t.k, &Top { g: 0.012, sleeve: 0.30, ..Top::default() });
    let mut coat = wear::top(b, t.k, &Top { g: 0.036, sleeve: 1.16, right: Some(1.00), cuff: 0.020, bare: false });
    for s in 0..2 {
        // Another man's shoulders.
        let a = b.j(ARM[s]);
        coat.ball(CLAV[s], a + v3(SIDE[s] * 0.006, 0.010, 0.0), v3(0.060, 0.048, 0.066) * b.build.bulk + 0.020, 0.035);
    }
    let whole = coat.clone();
    let open = opening(t, h.y + 0.02, 0.040, 0.086);
    coat.push(open, CHEST, 0.010, true);
    for f in [&shirt, &coat] {
        b.occlude(f);
    }
    let folds = b.creases(0.0064);
    b.wear_folded(&shirt, 0.0128, 0.04, Some(&folds), &|_, _| t.b);
    b.placket(&shirt, t.b, (n.y - 0.066, h.y + 0.050), 5, Mat::hex(0x8a7a60, layer::NONE, 0.5));
    b.flaps(&shirt, neck(b, 0.000), 0.030, 0.028, 0.050, 0.42, t.b.tint(0.94));
    let deep = b.creases(0.0085);
    b.wear_folded(&coat, 0.0122, 0.045, Some(&deep), &|_, _| t.a);
    b.seams(&coat, t.a, true, &[]);
    b.elbows(&coat, t.a);
    // The collar is up. It is always up.
    b.collar(0.098, neck(b, 0.030), 0.46, 0.105, t.a, t.a.tint(0.55), Some((t.a.tint(0.55), 0.0046)));
    wear::lapels(b, &whole, h.y + 0.13, 0.092, t.a.tint(1.18));
    for (x, y) in [(0.082f32, 0.13f32), (0.086, 0.06), (-0.082, 0.13)] {
        // The fourth button is a debt of its own.
        wear::knob(b, &whole, v3(x, h.y + y, -0.4), 0.0125, brass());
    }
    let stitched = |m: Mat, u: f32, v: f32, w: f32, l: f32| {
        // A square of something else, and the needle that did it was large.
        let mut c = vec![Cord { mat: m, r: w, path: (0..=4).map(|i| Vec2::new(u, lerp(v - l, v + l, i as f32 / 4.0))).collect(), taper: false }];
        for i in 0..4 {
            let q = lerp(v - l * 0.8, v + l * 0.8, i as f32 / 3.0);
            for x in [-1.0f32, 1.0] {
                let du = x * w / 1.05;
                c.push(Cord { mat: m.tint(0.30), r: 0.0018, path: vec![Vec2::new(u + du * 0.82, q), Vec2::new(u + du * 1.18, q)], taper: false });
            }
        }
        c
    };
    let mut cords = Cord::folds(t.a.tint(0.40), 0.0036, 8);
    cords.extend(stitched(t.c, 0.80, 0.62, 0.044, 0.070));
    cords.extend(stitched(t.b.tint(0.72), 0.20, 0.78, 0.036, 0.055));
    wear::tails(b, t.k, Tails { flare: 0.034, over: 0.026, rag: 0.040, inside: t.c.tint(0.50), trim: Some((t.a.tint(0.55), 0.0042)), stiff: 3.0, cords, ..Tails::new(0.548, 1.452, 0.330, t.a) });
    // One pocket has been let go with everything that was in it.
    for (x, turn) in [(-1.0f32, 0.0f32), (1.0, 0.34)] {
        b.stud(&whole, v3(x * 0.128, h.y + 0.060, -0.30), |m| {
            m.at(v3(0.0, 0.0, 0.004), Quat::from_rotation_z(-turn));
            m.with(t.a.tint(0.80));
            m.cube(v3(0.0, -0.020, 0.004), v3(0.044, 0.044, 0.0040), 0.003);
            m.with(t.a.tint(1.18));
            m.cube(v3(0.0, 0.026, 0.008), v3(0.047, 0.013, 0.0050), 0.003);
            m.pop();
        });
    }
    // The right sleeve is turned back, so that one hand can sign. The other has never been seen.
    let (e, w) = (b.j(FORE[R]), b.j(HAND[R]));
    wear::cuff(b, &whole, e, w, 0.885, 0.066, 0.0085, t.c.tint(0.85));
    wear::cuff(b, &whole, e, w, 0.765, 0.0055, 0.0100, t.a.tint(0.45));
    let (e, w) = (b.j(FORE[L]), b.j(HAND[L]));
    b.patch(&whole, e.lerp(w, -0.02) + v3(-0.02, 0.0, 0.10), 0.036, 0.25, t.c);
    b.patch(&whole, v3(-0.098, n.y - 0.190, -0.4), 0.030, -0.18, t.b.tint(0.72));
    let rope = cloth(0xc2a878);
    let hips = wear::waist(&shirt, &legs);
    wear::belt(b, &hips, 0.036, 0.020, rope, None);
    wear::belt(b, &hips, 0.050, 0.016, rope.tint(0.8), None);
    // What it is all about, on a string: number 41, not redeemed.
    b.stud(&whole, v3(-0.076, n.y - 0.128, -0.4), |m| {
        m.with(rope);
        m.cylinder(v3(0.0, 0.012, 0.012), v3(0.004, -0.014, 0.014), 0.0012, 0.0012, 5, false);
        m.at(v3(0.007, -0.042, 0.015), Quat::from_rotation_z(0.14));
        m.with(cloth(0xf3e7c4));
        m.cube(Vec3::ZERO, v3(0.0205, 0.0290, 0.0014), 0.0);
        m.with(Mat::hex(0xc02a22, layer::NONE, 0.6));
        m.cube(v3(0.0, 0.010, 0.0016), v3(0.0130, 0.0032, 0.0006), 0.0);
        m.cube(v3(0.0, 0.000, 0.0016), v3(0.0130, 0.0014, 0.0006), 0.0);
        m.cube(v3(0.002, -0.012, 0.0016), v3(0.0090, 0.0052, 0.0006), 0.0);
        m.pop();
    });
    wear::arms_as(b, [-1.0, 0.0], 0.34, &|_, _| skin(t.p.tone.lit));
    b.boots(0.0100, 0.34, hide, leather(0x241d1a), None);
}

/// Dressed for a table that closes at four: waistcoat, tails, and one sleeve up so that everybody can
/// see there is nothing in it.
fn gambler(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let dark = cloth(0x474a5c);
    let legs = trousers(b, Leg { g: 0.010, knee: 0.066, hem: 0.060, end: 0.0 }, dark);
    for s in 0..2 {
        let (q, k, a) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let side: Vec<Vec3> = (0..=22).map(|i| { let u = i as f32 / 22.0; let p = if u < 0.5 { (q + v3(0.0, 0.04, 0.0)).lerp(k, u * 2.0) } else { k.lerp(a, (u - 0.5) * 1.9) }; p + v3(SIDE[s] * 0.2, 0.0, 0.004) }).collect();
        b.band(&legs, &side, 0.0150, 0.0016, 0.0008, t.c);
    }
    let shirt = wear::top(b, t.k, &Top { g: 0.019, sleeve: 0.95, right: Some(-0.24), cuff: 0.008, bare: false });
    let mut vest = wear::top(b, t.k, &Top { g: 0.024, bare: false, sleeve: -1.0, ..Top::default() });
    let whole = vest.clone();
    let cut = [armhole(b, L, Vec2::new(0.086, 0.118)), armhole(b, R, Vec2::new(0.086, 0.118))];
    for c in cut {
        vest.push(c, CHEST, 0.006, true);
    }
    let button = h.y + 0.150;
    let open = opening(t, button, 0.012, 0.082);
    vest.push(open, CHEST, 0.004, true);
    for f in [&shirt, &vest] {
        b.occlude(f);
    }
    let folds = b.creases(0.0068);
    b.wear_folded(&shirt, 0.0128, 0.04, Some(&folds), &|_, _| t.b);
    let tight = b.creases(0.0034);
    // The back is the lining, as with everybody who keeps his back to the wall.
    let back = t.a.tint(0.55);
    b.wear_folded(&vest, 0.0108, 0.045, Some(&tight), &|_, m| if m.z > 0.30 { back } else { t.a });
    b.armholes(&whole, &|s| cut[s], 0.0080, t.a.tint(0.62));
    wear::lapels(b, &whole, button, 0.070, t.a.tint(1.30));
    b.darts(&vest, t.a, (n.y - 0.180, h.y + 0.050), (0.104, 0.078));
    for i in 0..4 {
        wear::knob(b, &whole, v3(0.0, lerp(button - 0.016, h.y + 0.050, i as f32 / 3.0), -0.4), 0.0088, brass());
    }
    for x in [-1.0f32, 1.0] {
        // Two pockets with two watches, one of which is right.
        wear::line(b, &whole, v3(x * 0.050, h.y + 0.094, -0.4), v3(x * 0.100, h.y + 0.102, -0.36), Vec3::ZERO, 0.0110, t.a.tint(0.60));
    }
    let chain: Vec<Vec3> = (0..=16).map(|i| { let u = i as f32 / 16.0; v3(lerp(0.0, -0.078, u), lerp(h.y + 0.128, h.y + 0.098, u) - 0.036 * (u * PI).sin(), -0.4) }).collect();
    b.band(&whole, &chain, 0.0050, 0.0040, 0.0010, brass());
    // Tails like a swallow's.
    let stripe = |m: Mat| [vec![Cord::level(t.c, 0.0040, 0.955)], Cord::folds(m.tint(0.42), 0.0026, 3)].concat();
    let tail = Tails { flare: 0.020, over: 0.016, inside: t.c.tint(0.80), stiff: 2.4, ..Tails::new(0.0, 0.2, 0.36, t.a) };
    wear::tails(b, t.k, Tails { span: (0.012, 0.235), cut: |u| 0.62 * u.powf(1.3), cords: stripe(t.a), ..tail });
    let tail = Tails { flare: 0.020, over: 0.016, inside: t.c.tint(0.80), stiff: 2.4, ..Tails::new(0.0, 0.2, 0.36, t.a) };
    wear::tails(b, t.k, Tails { span: (0.765, 0.988), cut: |u| 0.62 * (1.0 - u).powf(1.3), cords: stripe(t.a), ..tail });
    let hips = wear::waist(&whole, &legs);
    wear::belt(b, &hips, 0.034, 0.024, t.a.tint(0.50), Some(brass()));
    b.flaps(&shirt, neck(b, 0.000), 0.036, 0.026, 0.044, 0.30, t.b);
    b.bow(&shirt, v3(0.0, n.y - 0.036, -0.3), 0.062, t.c);
    // The left sleeve is long and has a link in it. The right one is held up, and holds two cards.
    let (e, w) = (b.j(FORE[L]), b.j(HAND[L]));
    wear::cuff(b, &shirt, e, w, 0.89, 0.046, 0.0046, t.b.tint(0.90));
    wear::knob(b, &shirt, e.lerp(w, 0.89) + v3(-0.02, 0.0, -0.08), 0.0070, brass());
    let (a, e) = (b.j(ARM[R]), b.j(FORE[R]));
    wear::cuff(b, &shirt, a, e, 0.700, 0.040, 0.0085, t.b.tint(0.88));
    wear::cuff(b, &shirt, a, e, 0.560, 0.0150, 0.0050, t.c);
    let d = (e - a).normalize();
    let mut m = Builder::new();
    let out = v3(-d.y, d.x, 0.0).normalize();
    let up = a.lerp(e, 0.545) + out * (0.050 * b.build.bulk + 0.024);
    for (i, turn) in [0.24f32, -0.10].into_iter().enumerate() {
        // Local: x along the arm's front, y up the arm, z outwards.
        let q = Quat::from_mat3(&glam::Mat3::from_cols((-d).cross(out), -d, out));
        m.at(up + out * (0.0024 * i as f32), q * Quat::from_rotation_z(turn));
        m.with(Mat::hex(0xfaf7ee, layer::NONE, 0.5));
        m.cube(v3(0.0, 0.018, 0.0), v3(0.0170, 0.0250, 0.0008), 0.0);
        m.with(Mat::hex(0xc02a22, layer::NONE, 0.5));
        for y in [0.006f32, 0.018, 0.030] {
            m.at(v3(0.0, y, 0.0009), Quat::from_rotation_z(PI * 0.25));
            m.cube(Vec3::ZERO, v3(0.0036, 0.0036, 0.0004), 0.0);
            m.pop();
        }
        m.pop();
    }
    b.attach(ARM[R], m);
    wear::arms_as(b, [-1.0, 0.46], 0.26, &|_, _| skin(t.p.tone.lit));
    wear::shoes(b, leather(0x2a2430), Mat::hex(0x17151a, layer::NONE, 0.8));
    spats(b, t.b, Mat::hex(0x2a2430, layer::NONE, 0.4));
}

/// White over the instep, with buttons down the outer side.
fn spats(b: &mut Body, m: Mat, button: Mat) {
    let k = b.build.bulk.sqrt();
    let mut f = Field::default();
    for s in 0..2 {
        let a = b.j(FOOT[s]);
        f.limb(FOOT[s], a + v3(0.0, 0.050, 0.004), v3(a.x, 0.046, a.z + 0.030), 0.046 * k + 0.012, 0.043 * k + 0.012, 0.02);
        f.limb(FOOT[s], v3(a.x, 0.070, a.z), v3(a.x, 0.046, a.z - 0.050), 0.044 * k + 0.012, 0.040 * k + 0.010, 0.02);
        f.carve_block(v3(a.x, 0.026 - 0.2, a.z), v3(0.2, 0.2, 0.4), Quat::from_rotation_x(-0.10), 0.003);
        f.carve_block(v3(a.x, a.y + 0.042 + 0.2, a.z), v3(0.2, 0.2, 0.4), Quat::IDENTITY, 0.003);
    }
    b.wear(&f, 0.0088, 0.02, &|_, _| m);
    for s in 0..2 {
        let a = b.j(FOOT[s]);
        for i in 0..3 {
            wear::knob(b, &f, v3(a.x + SIDE[s] * 0.2, 0.052 + 0.026 * i as f32, a.z + 0.010 - 0.004 * i as f32), 0.0050, button);
        }
    }
}

/// An open gown to the knee, a collar one could serve dinner on, and black covers over the sleeves,
/// because ink gets everywhere. It has got to three fingers already.
fn clerk(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let ink = cloth(0x2b2d38);
    // Breeches, stockings, buckles.
    let low = t.a.tint(0.62);
    let legs = trousers(b, Leg { g: 0.015, knee: 0.072, hem: 0.060, end: 0.76 }, low);
    let stockings = wear::legs(b, Leg { g: 0.003, knee: 0.050, hem: 0.040, end: 0.0 });
    let mut calves = Field::of(stockings.prims.iter().filter(|p| p.bone == SHIN[0] || p.bone == SHIN[1]).copied().collect());
    calves.carve_block(v3(0.0, b.j(SHIN[0]).y + 0.17, 0.0), v3(0.4, 0.2, 0.4), Quat::IDENTITY, 0.002);
    b.wear(&calves, 0.0125, 0.03, &|_, _| t.b);
    for s in 0..2 {
        let (k, a) = (b.j(SHIN[s]), b.j(FOOT[s]));
        wear::cuff(b, &legs, k, a, 0.20, 0.018, 0.0050, t.c);
    }
    let shirt = wear::top(b, t.k, &Top { g: 0.021, sleeve: 0.95, cuff: 0.006, ..Top::default() });
    let mut gown = wear::top(b, t.k, &Top { g: 0.031, sleeve: -1.0, ..Top::default() });
    let whole = gown.clone();
    let cut = [armhole(b, L, Vec2::new(0.082, 0.120)), armhole(b, R, Vec2::new(0.082, 0.120))];
    for c in cut {
        gown.push(c, CHEST, 0.006, true);
    }
    let open = opening(t, h.y, 0.050, 0.084);
    gown.push(open, CHEST, 0.006, true);
    for f in [&shirt, &gown] {
        b.occlude(f);
    }
    let folds = b.creases(0.0070);
    b.wear_folded(&shirt, 0.0126, 0.04, Some(&folds), &|_, _| t.b);
    b.placket(&shirt, t.b, (n.y - 0.120, h.y + 0.050), 5, Mat::hex(0x2b2d38, layer::NONE, 0.5));
    let calm = b.creases(0.0050);
    b.wear_folded(&gown, 0.0116, 0.045, Some(&calm), &|_, _| t.a);
    b.armholes(&whole, &|s| cut[s], 0.0140, t.a.tint(0.60));
    b.neckline(&whole, open, 0.0300, t.a.tint(1.30));
    b.neckline(&whole, open, 0.0050, t.c);
    let folded = [vec![Cord::level(t.c, 0.0040, 0.955)], Cord::folds(t.a.tint(0.42), 0.0034, 9)].concat();
    wear::tails(b, t.k, Tails { flare: 0.016, over: 0.020, inside: t.a.tint(0.5), cords: folded, ..Tails::new(0.556, 1.444, 0.400, t.a) });
    // The collar and its two tabs.
    b.flaps(&shirt, neck(b, 0.002), 0.034, 0.044, 0.056, 0.10, t.b.tint(1.04));
    for x in [-1.0f32, 1.0] {
        let tab: Vec<Vec3> = (0..=8).map(|i| { let u = i as f32 / 8.0; v3(x * lerp(0.007, 0.026, u), lerp(n.y - 0.034, n.y - 0.150, u), -0.4) }).collect();
        b.band(&shirt, &tab, 0.034, 0.0030, 0.0052, t.b.tint(1.04));
    }
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        wear::cuff(b, &shirt, a, e, 0.66, 0.0130, 0.0040, t.c);
        // An elastic at both ends of the covers.
        let mut f = Field::default();
        let k = b.build.bulk;
        f.limb(FORE[s], e.lerp(w, 0.02), e.lerp(w, 0.96), 0.044 * k + 0.0205, 0.031 * k + 0.0245, 0.02);
        let q = Quat::from_rotation_arc(Vec3::Y, (w - e).normalize());
        f.carve_block(e.lerp(w, 0.07) - (w - e).normalize() * 0.1, v3(0.2, 0.1, 0.2), q, 0.003);
        f.carve_block(e.lerp(w, 0.96) + (w - e).normalize() * 0.1, v3(0.2, 0.1, 0.2), q, 0.003);
        b.wear_folded(&f, 0.0104, 0.02, Some(&folds), &|_, _| ink);
        for (u, l) in [(0.115f32, 0.0120f32), (0.905, 0.0120)] {
            wear::cuff(b, &f, e, w, u, l, 0.0016, ink.tint(0.55));
        }
    }
    let hips = wear::waist(&shirt, &legs);
    wear::belt(b, &hips, 0.036, 0.030, leather(0x3a2a24), Some(brass()));
    let q = b.build.bulk;
    // Ink on the right, where one can reach it, and a quill that has seen better geese.
    b.stud(&hips, v3(0.070 * q, h.y + 0.004, -0.3), |m| {
        m.with(Mat::hex(0x1c2440, layer::NONE, 0.12));
        m.lathe(&[(0.0, -0.026), (0.017, -0.026), (0.019, -0.020), (0.019, 0.004), (0.009, 0.011), (0.009, 0.018), (0.0, 0.018)].map(|(r, y)| (r, y)), 12, true);
        m.with(brass());
        m.lathe(&[(0.0, 0.026), (0.0105, 0.024), (0.0105, 0.015)], 10, true);
    });
    b.stud(&hips, v3(0.112 * q, h.y + 0.026, -0.22), |m| {
        m.with(cloth(0xf5f2ea));
        m.at(v3(0.0, 0.010, 0.016), Quat::from_rotation_z(-0.30));
        m.tube(&[v3(0.0, -0.040, 0.0), v3(0.0, 0.040, 0.004), v3(0.006, 0.115, 0.010)], &[0.0014, 0.0014, 0.0008], 5, 1.0, Vec3::Z, true);
        for i in 0..9 {
            let y = 0.020 + i as f32 * 0.011;
            for s in [-1.0f32, 1.0] {
                m.tuft(v3(0.0008 * i as f32, y, 0.004), v3(s * 0.75, 0.75, 0.0), Vec3::Z, 0.026, 0.0052, 0.05);
            }
        }
        m.pop();
    });
    ledger(b, SIDE[L], t.c);
    // Three fingers and the thumb.
    let (w, e1, _, _) = b.hand_frame(R);
    let ink_c = 0x232a4c;
    wear::arms_as(b, [-1.0; 2], 0.24, &|p, _| {
        let far = (p - w).dot(e1);
        skin(if p.x > 0.0 && far > 0.098 && p.z < w.z + 0.016 { super::faces::blend(t.p.tone.lit, ink_c, 0.80) } else { t.p.tone.lit })
    });
    wear::shoes(b, leather(0x26222a), Mat::hex(0x5a2a20, layer::NONE, 0.8));
    for s in 0..2 {
        let (a, o) = (b.j(FOOT[s]), b.j(TOE[s]));
        let mut f = Field::default();
        b.feet(&mut f, 0.008, 0.0);
        b.stud(&f, v3(a.x, 0.20, lerp(a.z, o.z, 0.42)), |m| {
            m.with(steel(0xd8dce4, 0.25));
            for x in [-1.0f32, 1.0] {
                m.cube(v3(x * 0.0155, 0.0, 0.004), v3(0.0028, 0.0150, 0.0026), 0.001);
                m.cube(v3(0.0, x * 0.0135, 0.004), v3(0.0170, 0.0026, 0.0026), 0.001);
            }
        });
    }
}

/// A book as thick as a brick on a strap: what everybody owes, in a good hand.
fn ledger(b: &mut Body, x: f32, trim: Mat) {
    let q = b.build.hips.max(b.build.bulk);
    let hide = leather(0x6a3a2a);
    let mut m = Builder::new();
    m.at(b.j(HIPS) + v3(x * (0.158 * q + 0.052), -0.100, 0.022), Quat::from_rotation_y(x * PI * 0.5) * Quat::from_rotation_x(-0.14) * Quat::from_rotation_z(0.10 * x));
    m.with(cloth(0xf0e8d4));
    m.cube(Vec3::ZERO, v3(0.056, 0.076, 0.0175), 0.001);
    m.with(hide);
    for s in [-1.0f32, 1.0] {
        m.cube(v3(0.0, 0.0, s * 0.0200), v3(0.061, 0.081, 0.0036), 0.002);
    }
    m.cube(v3(-0.058, 0.0, 0.0), v3(0.0040, 0.081, 0.0215), 0.002);
    m.with(brass());
    for (cx, cy) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        m.cube(v3(cx * 0.053, cy * 0.073, 0.0235), v3(0.0090, 0.0090, 0.0020), 0.001);
    }
    m.with(trim);
    m.cube(v3(0.0, 0.022, 0.0240), v3(0.028, 0.012, 0.0012), 0.0);
    // The strap, and a ribbon at the page where it stops being funny.
    m.with(hide.tint(0.55));
    for s in [-1.0f32, 1.0] {
        m.beam(v3(s * 0.034, -0.082, 0.0255), v3(s * 0.034, 0.082, 0.0255), 0.012, 0.0032, Vec3::Z, 0.001);
        m.beam(v3(s * 0.034, 0.080, 0.0240), v3(s * 0.020, 0.150, -0.030), 0.012, 0.0032, Vec3::Z, 0.001);
    }
    m.with(trim);
    m.beam(v3(0.016, -0.070, 0.004), v3(0.022, -0.122, 0.010), 0.010, 0.0016, Vec3::Z, 0.0);
    m.pop();
    b.attach(HIPS, m);
}

/// Somebody who is out when everybody else goes in: a coat closed against the wind, a collar to look
/// over, half a mask that has slipped to the throat, and a light.
fn warden(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let hide = leather(0x3c332e);
    let k = b.build.bulk;
    let legs = trousers(b, Leg::CLOSE, t.a.tint(0.80));
    let coat = wear::top(b, t.k, &Top { g: 0.027, sleeve: 0.96, cuff: 0.012, ..Top::default() });
    b.occlude(&coat);
    let folds = b.creases(0.0064);
    b.wear_folded(&coat, 0.0118, 0.045, Some(&folds), &|_, _| t.a);
    b.seams(&coat, t.a, true, &[]);
    b.elbows(&coat, t.a);
    // Closed far over to one side, with two rows of buttons.
    let edge = [v3(0.082, n.y - 0.020, -0.30), v3(0.104, n.y - 0.090, -0.36), v3(0.088, h.y + 0.200, -0.40), v3(0.052, h.y + 0.040, -0.40)];
    let way: Vec<Vec3> = (0..=20).map(|i| curve(&edge, i as f32 / 20.0)).collect();
    b.band(&coat, &way, 0.0120, 0.0030, 0.0006, t.c);
    for i in 0..4 {
        let u = i as f32 / 3.0;
        let y = lerp(n.y - 0.108, h.y + 0.092, u);
        for x in [lerp(0.078, 0.046, u), -lerp(0.062, 0.034, u)] {
            wear::knob(b, &coat, v3(x, y, -0.42), 0.0102, brass());
        }
    }
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        wear::cuff(b, &coat, e, w, 0.80, 0.080, 0.0080, t.a.tint(1.35));
        wear::cuff(b, &coat, e, w, 0.665, 0.0070, 0.0100, t.c);
    }
    let lines = [vec![Cord::level(t.c, 0.0050, 0.965)], Cord::folds(t.a.tint(0.42), 0.0036, 8)].concat();
    wear::tails(b, t.k, Tails { flare: 0.034, over: 0.018, inside: t.b.tint(0.62), trim: Some((t.a.tint(0.5), 0.0040)), cords: lines, stiff: 3.4, ..Tails::new(-0.450, 0.440, 0.250, t.a) });
    let hips = wear::waist(&coat, &legs);
    wear::belt(b, &hips, 0.036, 0.046, hide, Some(brass()));
    b.collar(0.150, neck(b, 0.032), 0.62, 0.086, t.a, t.b, Some((t.c, 0.0050)));
    // One shoulder of a cape, in two layers: rain comes from the west.
    let deep = [Cord::drape(t.a, 0.015, 3), vec![Cord::level(t.c, 0.0046, 0.93)]].concat();
    wear::mantle(b, 0.585, 0.955, &|u| 0.250 + 0.060 * u, t.a, t.b.tint(0.8), Some((t.a.tint(0.5), 0.0040)), &deep);
    wear::mantle(b, 0.600, 0.940, &|u| 0.100 + 0.040 * u, t.a.tint(1.22), t.b.tint(0.8), Some((t.c, 0.0040)), &[]);
    // It belongs over the mouth. He says he can think better without.
    let plate = steel(0x59606f, 0.34);
    let c = n + v3(0.0, 0.004, -0.030);
    let mut m = Builder::new();
    let r = v3(0.066 * k.sqrt() + 0.012, 0.050, 0.074 * k.sqrt() + 0.012);
    let at = |u: f32, v: f32, g: f32| {
        let a = u * 1.30;
        let bow = (v - 0.45) * 1.9;
        c + v3(a.sin() * (r.x + g) * bow.cos().max(0.2).sqrt(), lerp(0.044, -0.046, v) + 0.010 * u * u, -a.cos() * (r.z + g) * bow.cos().max(0.2).sqrt() - 0.012 * (1.0 - u.abs()).powi(2))
    };
    for (g, tint, s) in [(0.0f32, 1.0f32, 1.0f32), (-0.0022, 0.4, -1.0)] {
        m.with(plate.tint(tint));
        let net: Vec<Vec<Vec3>> = (0..=10).map(|j| (0..=24).map(|i| at(i as f32 / 12.0 - 1.0, j as f32 / 10.0, g)).collect()).collect();
        grid(&mut m, &net, &|q| (q - c) * v3(1.0, 0.0, 1.0) * s);
    }
    m.with(steel(0xb6bcc8, 0.3));
    for v in [0.0f32, 1.0] {
        m.tube(&(0..=24).map(|i| at(i as f32 / 12.0 - 1.0, v, 0.0)).collect::<Vec<_>>(), &[0.0022; 25], 6, 1.0, Vec3::Y, true);
    }
    m.with(t.b);
    for x in [-1.0f32, 1.0] {
        for i in 0..3 {
            let v = 0.32 + 0.17 * i as f32;
            m.tube(&(0..=5).map(|j| at(x * lerp(0.15, 0.46 - 0.05 * i as f32, j as f32 / 5.0), v, 0.0014)).collect::<Vec<_>>(), &[0.0022; 6], 5, 0.5, Vec3::Z, true);
        }
    }
    b.attach(CHEST, m);
    let q = b.build.hips.max(k);
    lantern(b, HIPS, h + v3(0.118 * q + 0.050, 0.014, -0.106 * k - 0.030), 1.15, steel(0x6a665e, 0.4), 0xffc05a);
    wear::gloves(b, hide.tint(1.25), 0.20, 0.28, true);
    boots(b, 0.80, hide.tint(1.15), Some(hide.tint(0.6)));
}

// ---------------------------------------------------------------- Beside them on the rail

/// Two robes, the outer open and wide in the sleeve; and at the sash what one has promised, on slips.
fn robes(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let k = b.build.bulk;
    let under = wear::top(b, t.k, &Top { g: 0.015, sleeve: 0.90, cuff: 0.002, ..Top::default() });
    let mut over = wear::top(b, t.k, &Top { g: 0.030, sleeve: 0.0, ..Top::default() });
    let mut deep = vec![];
    for s in 0..2 {
        // Bells: narrow at the elbow, and at the wrist one could keep a cat in them.
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        let mouth = e.lerp(w, 0.95) + v3(0.0, -0.020, 0.018);
        over.limb(FORE[s], e, mouth, 0.044 * k + 0.022, 0.094 * k.sqrt(), 0.05);
        deep.push(((mouth - e).normalize(), mouth));
    }
    for (d, m) in &deep {
        let q = Quat::from_rotation_arc(Vec3::Y, *d);
        over.carve_block(*m + *d * 0.106, v3(0.2, 0.1, 0.2), q, 0.004);
        over.push(Solid::Limb { a: *m - *d * 0.075, b: *m + *d * 0.05, ra: 0.050, rb: 0.092 * k.sqrt() }, FORE[0], 0.004, true);
    }
    let whole = over.clone();
    let open = opening(t, h.y - 0.02, 0.058, 0.080);
    over.push(open, CHEST, 0.006, true);
    for f in [&under, &over] {
        b.occlude(f);
    }
    let folds = b.creases(0.0064);
    b.wear_folded(&under, 0.0128, 0.04, Some(&folds), &|_, _| t.b);
    b.wear_folded(&over, 0.0118, 0.045, Some(&folds), &|p, m| {
        // What one sees of the inside of a sleeve is dark.
        let s = (p.x > 0.0) as usize;
        let (d, o) = deep[s];
        if (p - o).dot(d) > -0.080 && m.dot(d) > -0.2 && m.dot((p - o) - d * (p - o).dot(d)) < 0.0 { t.a.tint(0.42) } else { t.a }
    });
    for s in 0..2 {
        let (e, _) = (b.j(FORE[s]), 0);
        let (d, o) = deep[s];
        let len = (o - e).length();
        let x = d.cross(Vec3::Z).normalize();
        let z = x.cross(d);
        for (u, w, m) in [(len - 0.012, 0.0200f32, t.c), (len - 0.034, 0.0050, t.c.tint(0.6))] {
            let way: Vec<Vec3> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; e + d * u + (x * a.cos() + z * a.sin()) * 0.110 }).collect();
            b.band(&whole, &way, w, 0.0026, 0.0008, m);
        }
    }
    b.neckline(&whole, open, 0.0360, t.c);
    b.neckline(&whole, open, 0.0060, t.c.tint(0.55));
    // The under one crosses over the chest.
    for (x, lift) in [(1.0f32, 0.0010f32), (-1.0, 0.0044)] {
        let line = [v3(x * 0.056, n.y + 0.016, -0.06), v3(x * 0.050, n.y - 0.040, -0.26), v3(-x * 0.030, n.y - 0.180, -0.40), v3(-x * 0.074, h.y + 0.070, -0.40)];
        let way: Vec<Vec3> = (0..=20).map(|i| curve(&line, i as f32 / 20.0)).collect();
        b.band(&under, &way, 0.0300, 0.0034, lift, t.b.tint(1.12));
        b.band(&under, &way, 0.0046, 0.0036, lift + 0.0022, t.a.tint(0.7));
    }
    let long = |m: Mat, n: usize| [vec![Cord::level(m, 0.0050, 0.972), Cord::level(m, 0.0024, 0.950)], Cord::folds(t.b.tint(0.44), 0.0034, n)].concat();
    wear::tails(b, t.k, Tails { flare: 0.004, over: 0.002, trim: Some((t.b.tint(0.6), 0.0032)), cords: long(t.a.tint(0.7), 9), stiff: 3.2, ..Tails::new(0.0, 1.0, 0.052, t.b) });
    let fine = [vec![Cord::level(t.c, 0.0070, 0.965), Cord::level(t.c, 0.0028, 0.930)], Cord::folds(t.a.tint(0.42), 0.0036, 9)].concat();
    wear::tails(b, t.k, Tails { flare: 0.012, over: 0.020, trim: Some((t.a.tint(0.55), 0.0036)), inside: t.a.tint(0.45), cords: fine, stiff: 3.2, ..Tails::new(0.590, 1.410, 0.140, t.a) });
    // A sash over both, and its ends.
    let hips = wear::waist(&whole, &wear::legs(b, Leg::STRAIGHT));
    wear::belt(b, &hips, 0.046, 0.066, t.c, None);
    wear::belt(b, &hips, 0.046, 0.012, t.c.tint(0.55), None);
    ends(b, SIDE[L], (0.46, 0.34), 0.060, t.c, t.c.tint(0.55));
    let q = b.build.hips.max(k);
    for i in 0..3 {
        // Oaths, each sealed. The short one has been kept.
        let f = i as f32;
        let p = h + v3(0.074 * q + 0.026 * f, 0.016, -0.128 * k - 0.026 + 0.014 * f);
        let side = v3(0.0165, 0.0, 0.004 + 0.004 * f);
        let paper = cloth([0xf6f0e0, 0xeadfc6, 0xf6f0e0][i]);
        let lines = (0..4).map(|j| Cord { mat: Mat::hex(0x4a4a58, layer::NONE, 0.8), r: 0.0012, path: vec![Vec2::new(0.22, 0.20 + 0.12 * j as f32), Vec2::new(0.78 - 0.14 * (j % 2) as f32, 0.20 + 0.12 * j as f32)], taper: false }).collect::<Vec<_>>();
        let seal = Cord { mat: Mat::hex(0xc02a22, layer::NONE, 0.4), r: 0.0085, path: vec![Vec2::new(0.5, 0.80), Vec2::new(0.5, 0.80 + 0.017 / [0.17, 0.22, 0.12][i])], taper: false };
        wear::hung(b, Hung { wide: 1.0, off: 0.022, waves: 1.0, strings: 1, links: 2, cords: [lines, vec![seal]].concat(), trim: None, inside: paper.tint(0.8), wind: 1.3, ..Hung::new(HIPS, p - side, p + side, v3(0.35, 0.0, -0.94), [0.17, 0.22, 0.12][i], paper) });
    }
    wear::arms(b, t.p.tone.lit, 0.0, 0.26);
    wear::shoes(b, leather(0x4a3a34), Mat::hex(0x2a2020, layer::NONE, 0.9));
}

/// The half of a suit of armour that one can pay for first.
fn plate(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let k = b.build.bulk;
    let (iron, rim) = (steel(0xb4bbc8, 0.30), steel(BRASS, 0.32));
    let hide = leather(0x4a3a32);
    let legs = trousers(b, Leg::CLOSE, cloth(0x585260));
    let quilt = wear::top(b, t.k, &Top { g: 0.020, sleeve: 0.92, cuff: 0.004, ..Top::default() });
    b.occlude(&quilt);
    let folds = b.creases(0.0046);
    b.wear_folded(&quilt, 0.0124, 0.04, Some(&folds), &|_, _| t.a);
    for s in 0..2 {
        // Quilted in rolls, as far as one sees any of it.
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        for u in [0.42f32, 0.56, 0.70, 0.84] {
            wear::cuff(b, &quilt, a, e, u, 0.0034, 0.0010, t.a.tint(0.42));
        }
        wear::cuff(b, &quilt, e, w, 0.06, 0.0034, 0.0010, t.a.tint(0.42));
    }
    let rolls = |m: Mat, n: usize| (0..n).map(|i| { let u = (i as f32 + 0.5) / n as f32; Cord { mat: m, r: 0.0022, path: vec![Vec2::new(u, 0.03), Vec2::new(u, 0.5), Vec2::new(u, 0.985)], taper: false } }).collect::<Vec<_>>();
    wear::tails(b, t.k, Tails { flare: 0.006, over: 0.010, trim: Some((t.b, 0.0060)), cords: rolls(t.a.tint(0.44), 26), stiff: 6.0, ..Tails::new(-0.49, 0.49, 0.700, t.a) });
    // The plate over the chest, drawn out to a ridge, so that whatever hits it goes past.
    let mut shell = Field::default();
    wear::trunk(b, &Frame { belly: t.k.belly * 0.6, ..*t.k }, &mut shell, 0.032);
    let y0 = h.y + 0.100;
    shell.limb(CHEST, v3(0.0, n.y - 0.130, -0.104 * k - 0.030), v3(0.0, y0 + 0.030, -0.104 * k - 0.040 - t.deep), 0.012, 0.014, 0.075);
    for s in 0..2 {
        let a = b.j(ARM[s]);
        shell.push(Solid::Ball { c: a + v3(SIDE[s] * 0.052, -0.016, 0.0), r: v3(0.094 * k.sqrt(), 0.126 * k.sqrt(), 0.26), rot: Quat::from_rotation_z(SIDE[s] * 0.16) }, CHEST, 0.004, true);
    }
    let throat = Solid::Limb { a: v3(0.0, n.y - 0.034, -0.150), b: v3(0.0, n.y + 0.040, 0.02), ra: 0.050, rb: 0.086 * k.sqrt() };
    let solid = shell.clone();
    shell.push(throat, CHEST, 0.003, true);
    shell.carve_block(v3(0.0, y0 - 0.25, 0.0), v3(0.4, 0.25, 0.4), Quat::IDENTITY, 0.003);
    b.occlude(&shell);
    // Stiff: it goes where the ribs go and bends nowhere.
    let from = b.mesh.verts.len();
    b.wear(&shell, 0.0112, 0.004, &|p, m| if p.y < y0 + 0.004 && m.y < -0.6 { iron.tint(0.3) } else { iron });
    b.band(&solid, &ring(h, y0 + 0.010, Vec2::new(0.20, 0.18) * k.max(0.9), 0.0, 1.0, 48), 0.0150, 0.0034, 0.0008, rim);
    b.neckline(&solid, throat, 0.0130, rim);
    let ridge: Vec<Vec3> = (0..=14).map(|i| v3(0.0, lerp(n.y - 0.105, y0 + 0.018, i as f32 / 14.0), -0.5)).collect();
    b.band(&solid, &ridge, 0.0060, 0.0030, 0.0004, iron.tint(1.35));
    for v in &mut b.mesh.verts[from..] {
        (v.joints, v.weights) = pack_weights(&[(CHEST, 1.0)]);
    }
    // Hoops below it, each under the last.
    for (i, y) in [0.082f32, 0.050].into_iter().enumerate() {
        let hips = wear::waist(&quilt, &legs);
        b.band(&hips, &ring(h, h.y + y, Vec2::new(0.20, 0.18) * k.max(0.9), 0.0, 1.0, 44), 0.036, 0.0070 - 0.0010 * i as f32, 0.0050, iron.tint(0.86 - 0.10 * i as f32));
    }
    b.collar(0.058, neck(b, 0.022), 0.22, 0.055, iron, iron.tint(0.35), Some((rim, 0.0036)));
    // The left shoulder has been paid off. The right one is on loan.
    b.spaulder(L, 1.16, iron, rim);
    b.pauldron(R, 0.88, iron.tint(0.86), rim);
    wear::guards(b, (FORE, HAND), (0.22, 0.90), (0.060, 0.049), iron, rim);
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        let out = ((e - (a + w) * 0.5) * 0.3 + v3(SIDE[s] * 0.7, 0.0, 0.75)).normalize();
        b.cap(FORE[s], e - out * 0.002, v3(0.052, 0.058, 0.052) * k.sqrt(), Quat::from_rotation_arc(Vec3::Y, out), 0.36, 0.0032, iron, rim);
        // Knee, shin, and two leaves over the thigh.
        let (q, o) = (b.j(SHIN[s]), b.j(FOOT[s]));
        b.cap(SHIN[s], q + v3(0.0, 0.004, -0.004), v3(0.062, 0.070, 0.064) * k.sqrt(), Quat::from_rotation_arc(Vec3::Y, v3(SIDE[s] * 0.10, 0.05, -1.0).normalize()), 0.42, 0.0034, iron, rim);
        let side = v3(SIDE[s] * (0.118 * b.build.hips.max(k) + 0.030), 0.006, -0.052);
        b.leaf(HIPS, h + side, v3(SIDE[s] * 0.24, -1.0, -0.10), v3(SIDE[s] * 0.86, 0.10, -0.50), Leaf { len: 0.215, w: 0.082, drop: 0.030, curl: 0.05 }, 0.0036, iron, rim);
        let _ = o;
    }
    wear::guards(b, (SHIN, FOOT), (0.16, 0.86), (0.064, 0.051), iron, rim);
    b.boots(0.0085, 0.30, hide, leather(0x241d1a), None);
    // Half of a cape, from under the big shoulder.
    let a = b.j(ARM[L]);
    let (p, q) = (v3(a.x - 0.030, a.y + 0.030, 0.108), v3(0.030, n.y - 0.030, 0.122));
    let torn = |u: f32| 0.05 + 0.10 * (1.0 - u) + 0.045 * ((u * 17.0).sin() * 0.5 + 0.5);
    wear::hung(b, Hung { wide: 1.55, off: 0.075, waves: 2.2, cut: &torn, strings: 4, links: 5, inside: t.c.tint(0.55), cords: Cord::drape(t.c, 0.015, 3), wind: 0.6, keep: Keep::Legs(0.03), ..Hung::new(CHEST, p, q, v3(-0.15, 0.0, 1.0), 0.80, t.c) });
    let hips = wear::waist(&quilt, &legs);
    wear::belt(b, &hips, 0.020, 0.030, t.c, None);
    ends(b, SIDE[R], (0.36, 0.26), 0.052, t.c, t.b);
    wear::gloves(b, hide, 0.10, 0.28, true);
}

/// For people who climb out of windows: nothing on it rustles, and everything has a pocket.
fn leathers(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let k = b.build.bulk;
    let (hide, dark) = (Mat { layer: leather(0).layer, ..t.a }, leather(0x3e3028));
    let legs = trousers(b, Leg::CLOSE, cloth(0x4d4a52));
    let shirt = wear::top(b, t.k, &Top { g: 0.014, sleeve: 0.94, cuff: 0.003, ..Top::default() });
    let mut coat = wear::top(b, t.k, &Top { g: 0.024, sleeve: -1.0, ..Top::default() });
    let whole = coat.clone();
    let cut = [armhole(b, L, Vec2::new(0.084, 0.116)), armhole(b, R, Vec2::new(0.084, 0.116))];
    for c in cut {
        coat.push(c, CHEST, 0.006, true);
    }
    let open = opening(t, n.y - 0.150, 0.006, 0.076);
    coat.push(open, CHEST, 0.004, true);
    for f in [&shirt, &coat] {
        b.occlude(f);
    }
    let folds = b.creases(0.0062);
    b.wear_folded(&shirt, 0.0124, 0.04, Some(&folds), &|_, _| t.b);
    b.seams(&shirt, t.b, false, &[]);
    b.elbows(&shirt, t.b);
    let tight = b.creases(0.0036);
    b.wear_folded(&coat, 0.0112, 0.045, Some(&tight), &|_, _| hide);
    b.armholes(&whole, &|s| cut[s], 0.0120, hide.tint(0.60));
    b.neckline(&whole, open, 0.0130, hide.tint(0.60));
    b.darts(&whole, hide, (n.y - 0.190, h.y + 0.050), (0.110, 0.080));
    // Laced down the middle.
    for i in 0..5 {
        let y = lerp(n.y - 0.172, h.y + 0.090, i as f32 / 4.0);
        for x in [-1.0f32, 1.0] {
            wear::line(b, &whole, v3(-x * 0.020, y + 0.012, -0.4), v3(x * 0.020, y - 0.012, -0.4), Vec3::ZERO, 0.0048, t.c);
            wear::knob(b, &whole, v3(x * 0.022, y + 0.012, -0.4), 0.0042, steel(IRON, 0.3));
        }
    }
    for (from, to) in [(0.030f32, 0.225f32), (0.250, 0.462), (0.538, 0.750), (0.775, 0.970)] {
        let edge = Tails { flare: 0.012, over: 0.012, trim: Some((hide.tint(0.55), 0.0034)), cut: |u| 0.12 * (u * PI).sin().powi(2), cords: vec![Cord::level(hide.tint(0.55), 0.0018, 0.90)], stiff: 5.0, ..Tails::new(from, to, 0.795, hide) };
        wear::tails(b, t.k, edge);
    }
    let hips = wear::waist(&whole, &legs);
    wear::belt(b, &hips, 0.036, 0.032, dark, Some(steel(IRON, 0.3)));
    // A second one, for what the first has no room for, and it hangs.
    let slung: Vec<Vec3> = ring(h, h.y, Vec2::new(0.20, 0.18) * b.build.hips.max(k), 0.0, 1.0, 44).into_iter().map(|p| p + v3(0.0, -0.006 - 0.180 * p.x, 0.0)).collect();
    let mut over = hips.clone();
    over.ball(HIPS, h + v3(0.0, -0.03, 0.0), v3(0.150 * b.build.hips.max(k) + 0.024, 0.10, 0.130 * k + 0.030), 0.04);
    b.band(&over, &slung, 0.026, 0.0046, 0.0012, dark.tint(1.4));
    for (x, z, s) in [(0.140f32, -0.10f32, 1.0f32), (0.165, 0.03, 0.86), (-0.150, -0.08, 0.9)] {
        b.pouch(&over, v3(x * 1.4 * k.max(0.8), h.y - 0.018 - 0.180 * x, z * 1.4), v3(0.030, 0.033, 0.014) * s, dark.tint(1.3), brass());
    }
    wear::strap(b, &whole, SIDE[R], 0.030, dark);
    // On the strap a knife, handle down: over the heart it is nearer than any other.
    b.stud(&whole, v3(0.046, n.y - 0.150, -0.4), |m| {
        m.at(v3(0.0, 0.0, 0.012), Quat::from_rotation_z(-0.62));
        m.with(dark.tint(0.7));
        m.cube(v3(0.0, 0.030, 0.0), v3(0.0125, 0.052, 0.0060), 0.004);
        m.with(steel(IRON, 0.3));
        m.cube(v3(0.0, -0.025, 0.0), v3(0.0190, 0.0036, 0.0062), 0.001);
        m.with(t.c);
        m.cylinder(v3(0.0, -0.028, 0.0), v3(0.0, -0.078, 0.0), 0.0072, 0.0062, 8, true);
        m.with(steel(IRON, 0.3));
        m.at(v3(0.0, -0.081, 0.0), Quat::IDENTITY);
        m.blob(1, |d| d * 0.0085);
        m.pop();
        m.pop();
    });
    // One leg carries more than the other.
    let (th, kn) = (b.j(THIGH[R]), b.j(SHIN[R]));
    for u in [0.30f32, 0.44] {
        b.band(&legs, &wear::around(th, kn, u, 0.095 * k.max(0.8)), 0.018, 0.0042, 0.0010, dark);
    }
    let out = th.lerp(kn, 0.37) + v3(0.2, 0.0, -0.02);
    b.pouch(&legs, out, v3(0.034, 0.044, 0.016), dark.tint(1.5), brass());
    b.spaulder(L, 0.80, hide.tint(0.82), hide.tint(0.45));
    wear::guards(b, (FORE, HAND), (0.24, 0.94), (0.053, 0.042), hide.tint(0.80), hide.tint(0.45));
    b.wound(0.074 * k.sqrt() + 0.008, 0.030, 0.006, t.c);
    wear::hood(b, 0.92, t.c.tint(0.94));
    wear::gloves(b, dark.tint(1.2), 0.10, 0.28, false);
    wear::arms(b, t.p.tone.lit, -1.0, 0.28);
    boots(b, 0.66, dark.tint(1.45), Some(dark.tint(0.8)));
}

/// Against sun, sand and questions: everything wound round twice, and the ends left to the wind.
fn wraps(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let k = b.build.bulk;
    // Wide to the shin and then all at once narrow.
    let mut legs = wear::legs(b, Leg { g: 0.026, knee: 0.092, hem: 0.088, end: 0.42 });
    for s in 0..2 {
        let (q, a) = (b.j(SHIN[s]), b.j(FOOT[s]));
        legs.ball(SHIN[s], q.lerp(a, 0.38), v3(0.092, 0.110, 0.092) * k, 0.05);
        legs.carve_block(v3(a.x + SIDE[s] * 0.10, lerp(a.y, q.y, 0.40) - 0.2, 0.0), v3(0.2, 0.2, 0.4), Quat::IDENTITY, 0.012);
    }
    let shins = { let mut f = Field::default(); b.feet(&mut f, 0.004, 0.62); f };
    let shirt = wear::top(b, t.k, &Top { g: 0.016, sleeve: -0.16, cuff: 0.012, ..Top::default() });
    let arm = { let mut f = Field::default(); for s in 0..2 { f.limb(FORE[s], b.j(FORE[s]).lerp(b.j(HAND[s]), 0.10), b.j(FORE[s]).lerp(b.j(HAND[s]), 0.92), 0.043 * k + 0.004, 0.030 * k + 0.004, 0.02); } f };
    for f in [&legs, &shirt] {
        b.occlude(f);
    }
    let deep = b.creases(0.0092);
    b.wear_folded(&legs, 0.0134, 0.05, Some(&deep), &|_, _| t.a);
    b.trousers(&legs, t.a);
    let folds = b.creases(0.0070);
    b.wear_folded(&shirt, 0.0126, 0.04, Some(&folds), &|_, _| t.b);
    let hide = leather(0x9a6a40);
    b.wear(&shins, 0.0096, 0.02, &|p, _| if p.y < 0.074 { hide } else { t.b.tint(0.9) });
    b.wear(&arm, 0.0102, 0.02, &|_, _| t.b.tint(0.9));
    for s in 0..2 {
        let (e, w, q, a) = (b.j(FORE[s]), b.j(HAND[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        wear::wraps(b, &arm, e.lerp(w, 0.12), e.lerp(w, 0.93), 0.070 * k.max(0.8), 7, 0.0290, t.b);
        wear::wraps(b, &shins, q.lerp(a, 0.42), a + v3(0.0, 0.012, 0.0), 0.080 * k.max(0.8), 7, 0.0330, t.b);
        wear::cuff(b, &legs, q, a, 0.555, 0.022, 0.0040, t.c);
        // Sandals: two straps over the foot and a sole.
        let o = b.j(TOE[s]);
        for z in [lerp(a.z, o.z, 0.42), lerp(a.z, o.z, 0.94)] {
            let over: Vec<Vec3> = (0..=10).map(|i| { let x = i as f32 / 5.0 - 1.0; v3(a.x + x * 0.060, 0.20 - 0.17 * x * x, z) }).collect();
            b.band(&shins, &over, 0.020, 0.0036, 0.0008, hide.tint(0.62));
        }
    }
    let sole = { let mut f = Field::default(); b.feet(&mut f, 0.010, 0.0); f.carve_block(v3(0.0, 0.022 + 0.25, 0.0), v3(0.5, 0.25, 0.5), Quat::IDENTITY, 0.002); f };
    b.wear(&sole, 0.0098, 0.02, &|_, _| hide.tint(0.45));
    // Two lengths of cloth over the chest, one over the other.
    for (x, m, lift) in [(SIDE[L], t.a.tint(1.10), 0.0008f32), (SIDE[R], t.c, 0.0050)] {
        for o in [0.0f32, 0.030] {
            let (hh, kk) = (h.y, b.build.shoulders.max(0.72) / 0.86);
            let way = [v3(-x * 0.150, hh + 0.030 + o, -0.17), v3(0.0, lerp(hh + 0.05, n.y, 0.50) + o, -0.24), v3(x * 0.104 * kk, n.y - 0.052 + o * 0.5, -0.16), v3(x * 0.122 * kk, n.y - 0.002, -0.050 + o), v3(x * 0.122 * kk, n.y - 0.002, 0.060), v3(x * 0.100 * kk, n.y - 0.056 + o * 0.5, 0.150), v3(0.0, lerp(hh + 0.05, n.y, 0.50) + o, 0.22), v3(-x * 0.150, hh + 0.030 + o, 0.17)];
            let path: Vec<Vec3> = (0..=48).map(|i| curve(&way, i as f32 / 48.0)).collect();
            b.band(&shirt, &path, 0.040, 0.0040, lift + 0.0016 * (o > 0.0) as u8 as f32, m.tint(if o > 0.0 { 1.0 } else { 0.86 }));
        }
    }
    // A long split cloth, open in front, that says which way the wind blows.
    for (from, to) in [(0.030f32, 0.390f32), (0.610, 0.970)] {
        let cords = [vec![Cord::zigzag(t.c, 0.0036, (0.86, 0.915), 9), Cord::level(t.c, 0.0040, 0.945)], Cord::folds(t.b.tint(0.44), 0.0034, 4)].concat();
        wear::tails(b, t.k, Tails { flare: 0.030, over: 0.022, cords, rag: 0.014, stiff: 2.2, trim: Some((t.b.tint(0.6), 0.0030)), ..Tails::new(from, to, 0.365, t.b) });
    }
    let hips = wear::waist(&shirt, &legs);
    for (y, w, m) in [(0.030f32, 0.040f32, t.c), (0.062, 0.036, t.c.tint(0.88)), (0.046, 0.012, t.a.tint(0.6))] {
        wear::belt(b, &hips, y, w, m, None);
    }
    ends(b, SIDE[R], (0.52, 0.38), 0.074, t.c, t.a.tint(0.7));
    // The shawl, and the end of it that never stays where it was put.
    b.wound(0.084 * k.sqrt() + 0.010, 0.036, 0.004, t.c);
    let (p, q) = (n + v3(-0.092, -0.006, 0.090), n + v3(0.018, 0.000, 0.112));
    let stripes = [0.90, 0.93, 0.96].map(|v| Cord::level(t.a, 0.0036, v)).to_vec();
    wear::hung(b, Hung { wide: 1.4, off: 0.090, waves: 1.6, strings: 2, links: 6, wind: 1.3, inside: t.c.tint(0.7), cords: stripes, keep: Keep::Back(0.055), ..Hung::new(CHEST, p, q, v3(-0.1, 0.0, 1.0), 0.72, t.c) });
    wear::arms_as(b, [0.62; 2], 0.28, &|_, _| skin(t.p.tone.lit));
}

// ---------------------------------------------------------------- And one that has to be earned

/// What Joss Ferrow makes on Thursday night. Dark plates, and in every seam the light that goes out
/// everywhere else.
fn wicksteel(b: &mut Body, t: &Fit) {
    let (n, h) = (t.n, t.h);
    let k = b.build.bulk;
    let (dark, edge) = (steel(0x4a5264, 0.30), steel(0x8a93a6, 0.26));
    let ember = Mat::glow(0xffa02e, 2.0);
    let suit = cloth(0x2c2f3c);
    let legs = trousers(b, Leg::CLOSE, suit);
    let f = wear::top(b, t.k, &Top { g: 0.014, sleeve: 0.93, cuff: 0.002, ..Top::default() });
    b.occlude(&f);
    let folds = b.creases(0.0052);
    b.wear_folded(&f, 0.0124, 0.04, Some(&folds), &|_, _| suit);
    b.elbows(&f, suit);
    // The breastplate: two leaves that overlap, and between them it glows.
    let mut shell = Field::default();
    wear::trunk(b, &Frame { belly: t.k.belly * 0.6, ..*t.k }, &mut shell, 0.028);
    let y0 = h.y + 0.120;
    shell.limb(CHEST, v3(0.0, n.y - 0.120, -0.104 * k - 0.026), v3(0.0, y0 + 0.020, -0.104 * k - 0.034 - t.deep), 0.012, 0.010, 0.080);
    for s in 0..2 {
        let a = b.j(ARM[s]);
        shell.push(Solid::Ball { c: a + v3(SIDE[s] * 0.052, -0.020, 0.0), r: v3(0.096 * k.sqrt(), 0.130 * k.sqrt(), 0.26), rot: Quat::from_rotation_z(SIDE[s] * 0.18) }, CHEST, 0.004, true);
        // Cut away towards the hips, so that it ends in a point.
        shell.carve_block(v3(SIDE[s] * 0.200, y0 - 0.060, 0.0), v3(0.200, 0.080, 0.4), Quat::from_rotation_z(SIDE[s] * 0.46), 0.004);
    }
    let throat = Solid::Limb { a: v3(0.0, n.y - 0.050, -0.150), b: v3(0.0, n.y + 0.040, 0.02), ra: 0.040, rb: 0.088 * k.sqrt() };
    let solid = shell.clone();
    shell.push(throat, CHEST, 0.003, true);
    b.occlude(&shell);
    let from = b.mesh.verts.len();
    b.wear(&shell, 0.0108, 0.004, &|_, _| dark);
    b.neckline(&solid, throat, 0.0110, edge);
    for x in [-1.0f32, 1.0] {
        // Seams from the lamp up over the chest and down to the ribs.
        for (p, q, r) in [
            (v3(x * 0.030, n.y - 0.128, -0.4), v3(x * 0.090, n.y - 0.086, -0.4), v3(x * 0.128, n.y - 0.052, -0.3)),
            (v3(x * 0.024, n.y - 0.176, -0.4), v3(x * 0.066, n.y - 0.226, -0.4), v3(x * 0.108, n.y - 0.236, -0.3)),
        ] {
            let way: Vec<Vec3> = (0..=14).map(|i| curve(&[p, q, r], i as f32 / 14.0)).collect();
            b.band(&solid, &way, 0.0046, 0.0024, 0.0006, ember);
        }
    }
    let lamp = v3(0.0, n.y - 0.152, -0.4);
    b.stud(&solid, lamp, |m| {
        m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        m.with(edge);
        m.lathe(&[(0.030, 0.0), (0.034, 0.010), (0.030, 0.015), (0.024, 0.014)], 6, true);
        m.with(ember);
        m.lathe(&[(0.0, 0.018), (0.014, 0.016), (0.025, 0.010)], 12, true);
        m.pop();
        m.with(edge);
        // Three bars, as on any lamp that has to survive somebody.
        for i in 0..3 {
            m.at(v3(0.0, 0.0, 0.0175), Quat::from_rotation_z(i as f32 / 3.0 * PI));
            m.cube(Vec3::ZERO, v3(0.0290, 0.0022, 0.0020), 0.001);
            m.pop();
        }
    });
    for v in &mut b.mesh.verts[from..] {
        (v.joints, v.weights) = pack_weights(&[(CHEST, 1.0)]);
    }
    b.collar(0.082, neck(b, 0.024), 0.34, 0.080, dark, t.c.tint(0.7), Some((edge, 0.0036)));
    hood_of_a_lamp(b, L, 1.0, dark, edge, ember);
    b.spaulder(R, 0.84, dark, edge);
    let hips = wear::waist(&f, &legs);
    wear::belt(b, &hips, 0.044, 0.050, leather(0x2a2526), None);
    wear::belt(b, &hips, 0.044, 0.0050, ember, None);
    b.buckle(&hips, h + v3(0.0, 0.044, -0.3), 0.026, 0.026, 0.012, edge);
    wear::guards(b, (FORE, HAND), (0.20, 0.92), (0.055, 0.045), dark, edge);
    wear::guards(b, (SHIN, FOOT), (0.14, 0.84), (0.062, 0.050), dark, edge);
    let long = [vec![Cord { mat: ember, ..Cord::level(ember, 0.0034, 0.985) }], Cord::folds(t.a.tint(0.42), 0.0036, 4)].concat();
    for (from, to) in [(0.030f32, 0.360f32), (0.640, 0.970)] {
        wear::tails(b, t.k, Tails { flare: 0.034, over: 0.016, inside: t.c.tint(0.45), rag: 0.050, trim: Some((t.a.tint(0.5), 0.0032)), cords: long.clone(), stiff: 2.8, ..Tails::new(from, to, 0.300, t.a) });
    }
    for s in 0..2 {
        let x = SIDE[s];
        let (e, w, q, o) = (b.j(FORE[s]), b.j(HAND[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let g = { let mut g = Field::default(); g.limb(FORE[s], e.lerp(w, 0.2), e.lerp(w, 0.92), 0.055 * k, 0.045 * k, 0.02); g.limb(SHIN[s], q.lerp(o, 0.14), q.lerp(o, 0.84), 0.062 * k, 0.050 * k, 0.02); g };
        wear::cuff(b, &g, e, w, 0.55, 0.0050, 0.0024, ember);
        wear::cuff(b, &g, q, o, 0.48, 0.0050, 0.0024, ember);
        b.cap(SHIN[s], q + v3(0.0, 0.004, -0.004), v3(0.060, 0.072, 0.064) * k.sqrt(), Quat::from_rotation_arc(Vec3::Y, v3(x * 0.10, 0.10, -1.0).normalize()), 0.40, 0.0034, dark, edge);
        b.leaf(HIPS, h + v3(x * (0.124 * b.build.hips.max(k) + 0.026), 0.012, -0.040), v3(x * 0.26, -1.0, -0.04), v3(x * 0.92, 0.12, -0.36), Leaf { len: 0.230, w: 0.074, drop: 0.034, curl: 0.06 }, 0.0036, dark, edge);
    }
    wear::gloves(b, leather(0x33302f), 0.10, 0.28, true);
    b.boots(0.0085, 0.30, leather(0x33302f), leather(0x1c1816), None);
}

/// A shoulder that was the lid of a street lamp until this evening.
fn hood_of_a_lamp(b: &mut Body, s: usize, size: f32, plate: Mat, edge: Mat, light: Mat) {
    let x = SIDE[s];
    let k = b.build.bulk.sqrt() * size;
    let a = b.j(ARM[s]);
    let mut m = Builder::new();
    m.at(a + v3(x * 0.020, 0.014, 0.0) * k, Quat::from_rotation_z(-x * 0.50));
    // Six sides, a flared brim, a vent on top.
    let ring = |r: f32, y: f32, turn: f32| -> Vec<Vec3> { (0..=6).map(|i| { let a = i as f32 / 6.0 * TAU + turn; v3(a.sin() * r, y, a.cos() * r * 1.08) * k }).collect() };
    let rows = [ring(0.026, 0.108, 0.0), ring(0.052, 0.096, 0.0), ring(0.088, 0.048, 0.0), ring(0.098, 0.004, 0.0), ring(0.136, -0.030, 0.0)];
    for (inner, mat) in [(false, plate), (true, plate.tint(0.35))] {
        m.with(mat);
        for w in rows.windows(2) {
            for i in 0..6 {
                let q = [w[0][i], w[0][i + 1], w[1][i + 1], w[1][i]].map(|p| if inner { p * 0.965 - v3(0.0, 0.002, 0.0) } else { p });
                if inner { m.quad(q[0], q[1], q[2], q[3]) } else { m.quad(q[0], q[3], q[2], q[1]) };
            }
        }
    }
    m.with(edge);
    for (r, t) in [(&rows[4], 0.0040f32), (&rows[3], 0.0026), (&rows[1], 0.0026)] {
        m.tube(r, &[t * k; 7], 6, 1.0, Vec3::Y, false);
    }
    for i in 0..6 {
        let way: Vec<Vec3> = rows.iter().map(|r| r[i]).collect();
        m.tube(&way, &[0.0024 * k; 5], 5, 1.0, Vec3::Z, false);
        // Between the ribs the panes.
        let mid = |j: usize| (rows[j][i] + rows[j][i + 1]) * 0.5;
        m.with(light);
        let (p, q) = (mid(1).lerp(mid(2), 0.30) * 1.012, mid(1).lerp(mid(2), 0.92) * 1.012);
        let side = (rows[2][i + 1] - rows[2][i]).normalize();
        let n = (p + q).normalize();
        let w = 0.010 * k;
        let face = [p - side * w * 0.7, p + side * w * 0.7, q + side * w, q - side * w].map(|v| v + n * 0.0022);
        m.quad(face[3], face[2], face[1], face[0]);
        m.quad(face[0], face[1], face[2], face[3]);
        m.with(edge);
    }
    m.with(edge);
    m.lathe(&[(0.0, 0.128 * k), (0.010 * k, 0.126 * k), (0.012 * k, 0.116 * k), (0.028 * k, 0.108 * k)], 6, true);
    m.pop();
    b.attach(CLAV[s], m);
    // Two plates below it.
    let e = b.j(FORE[s]);
    let d = (e - a).normalize();
    let o = (Vec3::X * x - d * d.x * x).normalize();
    b.leaf(ARM[s], a + (d * 0.066 + o * 0.046) * k, d + o * 0.20, o, Leaf { len: 0.170 * k, w: 0.076 * k, drop: 0.058 * k, curl: 0.10 }, 0.0036, plate, edge);
}
