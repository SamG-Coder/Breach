//! What one wears to the fourteenth floor. Six ways of having got dressed at seven, with trousers or
//! a skirt, and round every neck the same lanyard with a photo on it that was taken this morning.

use super::faces::blend;
use super::frames::Frame;
use super::person::Person;
use super::wear::{self, Tails, Top};
use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

pub fn dress(b: &mut Body, p: &Person, look: u8, skirt: bool, dye: u32, trainers: bool) {
    let dyed = cloth(dye);
    // Below the belt nobody at the firm takes risks.
    let low = cloth([0x343a48, 0x5b5148, 0x3b4150, 0x9c8a6c, 0x2f3138, 0x46597c][look as usize]);
    let low = if skirt && look != 5 { low.tint(1.05) } else { low };
    let pants = wear::legs(b, if skirt { 0.003 } else { 0.014 });
    let on = match look {
        0 => shirt(b, p, dyed, &pants),
        1 => cardigan(b, p, dyed, &pants),
        2 => blazer(b, p, dyed, &pants),
        3 => polo(b, p, dyed, &pants),
        4 => turtleneck(b, p, dyed, &pants, low),
        _ => hoodie(b, p, dyed, &pants),
    };
    let folds = b.creases(0.0060);
    if skirt {
        // Tights, and a skirt one can run for a tram in.
        let tights = cloth(blend(p.tone.lit, 0x23242c, 0.86));
        b.wear_folded(&pants, 0.0155, 0.04, Some(&|p| folds(p) * 0.25), &|_, _| tights);
        let over = if matches!(look, 1 | 2 | 3 | 5) { 0.000 } else { 0.004 };
        wear::tails(b, &p.frame, Tails { flare: 0.075, over, trim: Some((low.tint(0.6), 0.0030)), stiff: 4.6, ..Tails::new(0.0, 1.0, 0.44, low) });
    } else {
        b.wear_folded(&pants, 0.0135, 0.04, Some(&folds), &|_, _| low);
        b.trousers(&pants, low);
    }
    badge(b, &on, p);
    let leather_c = [0x4a3226, 0x5a3a28, 0x2c2624, 0x6a4a34, 0x2a2628, 0x4a3a30][look as usize];
    if trainers {
        wear::trainers(b, leather(0xeef0f2), Mat::hex(0xf7f7f4, layer::NONE, 0.6), dyed);
    } else {
        wear::shoes(b, leather(leather_c), Mat::hex(0x1c1714, layer::NONE, 0.9));
    }
}

/// How wide a collar has to be for this neck.
fn neck(b: &Body, more: f32) -> Vec2 {
    Vec2::splat((0.040 + 0.014 * b.build.bulk + more).max(0.049))
}
/// The front of a shirt: a line and its buttons, down to the belt.
fn buttons(b: &mut Body, f: &Field, m: Mat, from: f32, n: usize) {
    let h = b.j(HIPS).y;
    b.placket(f, m, (from, h + 0.050), n, Mat::hex(0xe6e2d8, layer::NONE, 0.4));
}

/// White, more or less, with the sleeves up and a tie that has given up.
fn shirt(b: &mut Body, p: &Person, dyed: Mat, pants: &Field) -> Field {
    let k = &p.frame;
    let white = cloth(blend(0xf3f0ea, blend_mat(dyed), 0.10));
    let f = wear::top(b, k, &Top { g: 0.013, sleeve: 0.14, cuff: 0.009, ..Top::default() });
    for f in [&f, pants] {
        b.occlude(f);
    }
    let folds = b.creases(0.0062);
    b.wear_folded(&f, 0.0125, 0.04, Some(&folds), &|_, _| white);
    b.seams(&f, white, true, &[]);
    b.turned(&f, 0.100, 0.044, white.tint(0.95));
    let n = b.j(NECK);
    buttons(b, &f, white, n.y - 0.062, 5);
    wear::arms(b, p.tone.lit, 0.0, 0.30);
    b.flaps(&f, neck(b, 0.0), 0.034, 0.028, 0.048, 0.34, white.tint(1.03));
    tie(b, &f, dyed, 0.076);
    // A pocket, and the pen everybody has been asking for.
    b.stud(&f, v3(-0.082, n.y - 0.158, -0.4), |m| {
        m.with(white.tint(0.93));
        m.cube(v3(0.0, 0.0, 0.0030), v3(0.0290, 0.0320, 0.0022), 0.002);
        m.with(Mat::hex(0x2f6fd0, layer::NONE, 0.35));
        m.cylinder(v3(-0.012, 0.012, 0.0062), v3(-0.012, 0.048, 0.0062), 0.0036, 0.0036, 7, true);
        m.with(steel(0xc8d0dc, 0.3));
        m.cube(v3(-0.012, 0.036, 0.0100), v3(0.0012, 0.0110, 0.0008), 0.0);
    });
    let hips = wear::waist(&f, pants);
    wear::belt(b, &hips, 0.036, 0.032, leather(0x4a3226), Some(steel(0xb9bcc4, 0.3)));
    f
}

fn blend_mat(m: Mat) -> u32 {
    let c = m.pack_color(1.0);
    let part = |v: u8| { let l = (v as f32 / 255.0).powi(2); ((if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u32 };
    part(c[0]) << 16 | part(c[1]) << 8 | part(c[2])
}

/// A tie, its knot `low` under the throat.
fn tie(b: &mut Body, on: &Field, m: Mat, low: f32) {
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let line: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(0.006 - 0.020 * t, lerp(n.y - low - 0.012, h.y + 0.055, t), -0.40) }).collect();
    b.band(on, &line, 0.034, 0.0042, 0.0040, m);
    // Broader towards its end.
    b.band(on, &line[7..], 0.046, 0.0042, 0.0046, m);
    for x in [-1.0f32, 1.0] {
        let loop_: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(lerp(0.006 + x * 0.006, x * 0.052, t), lerp(n.y - low, n.y - 0.012, t.powf(0.8)), lerp(-0.20, -0.060, t)) }).collect();
        b.band(on, &loop_, 0.0140, 0.0030, 0.0040, m.tint(0.82));
    }
    b.stud(on, v3(0.006, n.y - low, -0.30), |q| {
        q.with(m.tint(0.86));
        q.cube(v3(0.0, 0.0, 0.010), v3(0.0165, 0.0145, 0.0080), 0.006);
    });
    for t in [0.24f32, 0.45, 0.66] {
        let y = lerp(n.y - low, h.y + 0.055, t);
        let x = 0.006 - 0.020 * t;
        let w = lerp(0.014, 0.020, t);
        wear::line(b, on, v3(x - w, y - 0.010, -0.4), v3(x + w, y + 0.012, -0.4), Vec3::ZERO, 0.0060, m.tint(1.5));
    }
}

/// Wool, a size too big, with a pocket for each hand.
fn cardigan(b: &mut Body, p: &Person, wool: Mat, pants: &Field) -> Field {
    let k = &p.frame;
    let cream = cloth(0xeee7da);
    let under = wear::top(b, k, &Top { g: 0.011, sleeve: 0.5, cuff: 0.0, ..Top::default() });
    let mut coat = wear::top(b, k, &Top { g: 0.029, sleeve: 0.99, cuff: 0.012, ..Top::default() });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let open = Solid::Limb { a: v3(0.0, h.y + 0.02, -0.19 - 0.05 * k.belly), b: v3(0.0, n.y + 0.030, -0.072), ra: 0.034, rb: 0.078 };
    coat.push(open, CHEST, 0.008, true);
    for f in [&under, pants, &coat] {
        b.occlude(f);
    }
    let folds = b.creases(0.0066);
    b.wear_folded(&under, 0.0135, 0.04, Some(&folds), &|_, _| cream);
    b.wear_folded(&coat, 0.0118, 0.045, Some(&folds), &|_, _| wool);
    b.seams(&coat, wool, true, &[]);
    b.elbows(&coat, wool);
    b.band(&under, &ring(n, n.y - 0.004, neck(b, 0.016), 0.0, 1.0, 30), 0.012, 0.0022, 0.0006, cream.tint(0.88));
    // Ribs at the wrists, along the front and round the hem.
    b.cuffs(&coat, &[(0.90, 0.034), (0.80, 0.0040)], wool.tint(0.80));
    b.neckline(&whole, open, 0.0240, wool.tint(0.84));
    for i in 0..4 {
        let t = i as f32 / 3.0;
        wear::knob(b, &whole, v3(lerp(0.046, 0.060, t), lerp(h.y + 0.075, h.y + 0.235, t), -0.4), 0.0095, Mat::hex(0x5a4030, layer::NONE, 0.4));
    }
    let hem = Tails { flare: 0.012, over: 0.016, trim: Some((wool.tint(0.72), 0.0055)), cords: [vec![Cord::level(wool.tint(0.62), 0.0030, 0.76)], Cord::folds(wool.tint(0.45), 0.0026, 7)].concat(), ..Tails::new(0.542, 1.458, 0.72, wool) };
    wear::tails(b, k, hem);
    for x in [-1.0f32, 1.0] {
        b.stud(&whole, v3(x * 0.120, h.y + 0.070, -0.32), |m| {
            m.with(wool.tint(0.90));
            m.cube(v3(0.0, -0.016, 0.0040), v3(0.036, 0.042, 0.0040), 0.003);
            m.with(wool.tint(0.70));
            m.cube(v3(0.0, 0.022, 0.0065), v3(0.037, 0.0065, 0.0040), 0.002);
        });
    }
    wear::arms(b, p.tone.lit, -1.0, 0.24);
    under
}

/// What one puts on for a meeting with Legal.
fn blazer(b: &mut Body, p: &Person, suit: Mat, pants: &Field) -> Field {
    let k = &p.frame;
    let white = cloth(0xf4f2ec);
    let mut blouse = wear::top(b, k, &Top { g: 0.011, sleeve: 0.97, cuff: 0.006, ..Top::default() });
    let mut coat = wear::top(b, k, &Top { g: 0.026, sleeve: 0.90, cuff: 0.012, ..Top::default() });
    let (whole, front) = (coat.clone(), blouse.clone());
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let undone = Solid::Limb { a: v3(0.0, n.y - 0.080, -0.150), b: v3(0.0, n.y + 0.040, -0.050), ra: 0.004, rb: 0.068 };
    blouse.push(undone, CHEST, 0.004, true);
    let mut under = Field::default();
    under.limb(CHEST, n + v3(0.0, 0.020, -0.004), n + v3(0.0, -0.100, -0.030), 0.046, 0.060, 0.02);
    let button = h.y + 0.118;
    let throat = Solid::Limb { a: v3(0.0, button, -0.175 - 0.05 * k.belly), b: v3(0.0, n.y + 0.030, -0.058), ra: 0.012, rb: 0.078 };
    coat.push(throat, CHEST, 0.004, true);
    for f in [&blouse, pants, &coat] {
        b.occlude(f);
    }
    let folds = b.creases(0.0060);
    b.wear(&under, 0.0095, 0.02, &|_, _| skin(p.tone.lit));
    b.wear_folded(&blouse, 0.0125, 0.04, Some(&folds), &|_, _| white);
    b.wear_folded(&coat, 0.0114, 0.045, Some(&folds), &|_, _| suit);
    b.seams(&coat, suit, true, &[]);
    b.elbows(&coat, suit);
    b.darts(&coat, suit, (n.y - 0.165, h.y + 0.050), (0.108, 0.082));
    b.neckline(&front, undone, 0.0070, white.tint(0.92));
    b.flaps(&front, neck(b, 0.0), 0.034, 0.030, 0.052, 0.55, white);
    b.flaps(&coat, neck(b, 0.014), 0.026, 0.040, 0.048, 0.92, suit);
    wear::lapels(b, &whole, button, 0.064, suit.tint(1.16));
    wear::knob(b, &whole, v3(0.0, button - 0.012, -0.4), 0.0105, Mat::hex(0x2a2e3c, layer::NONE, 0.4));
    for i in 0..3 {
        let q = b.j(FORE[R]).lerp(b.j(HAND[R]), 0.70 + 0.07 * i as f32);
        wear::knob(b, &coat, q + v3(0.05, 0.0, 0.05), 0.0058, Mat::hex(0x2a2e3c, layer::NONE, 0.4));
    }
    // A handkerchief nobody has ever used.
    b.stud(&whole, v3(-0.098, n.y - 0.150, -0.4), |m| {
        m.with(suit.tint(0.66));
        m.cube(v3(0.0, 0.0, 0.0026), v3(0.0260, 0.0042, 0.0018), 0.001);
        m.with(white);
        m.tri3(v3(-0.020, 0.003, 0.0046), v3(0.006, 0.003, 0.0046), v3(-0.010, 0.024, 0.0040));
        m.tri3(v3(-0.004, 0.003, 0.0042), v3(0.020, 0.003, 0.0042), v3(0.010, 0.020, 0.0036));
    });
    wear::tails(b, k, Tails { flare: 0.006, over: 0.012, ..Tails::new(0.518, 1.482, 0.755, suit) });
    wear::arms(b, p.tone.lit, -1.0, 0.24);
    front
}

/// The colour of the summer party of four years ago.
fn polo(b: &mut Body, p: &Person, dyed: Mat, pants: &Field) -> Field {
    let k = &p.frame;
    let f = wear::top(b, k, &Top { g: 0.014, sleeve: -0.36, cuff: 0.009, ..Top::default() });
    for f in [&f, pants] {
        b.occlude(f);
    }
    let folds = b.creases(0.0060);
    b.wear_folded(&f, 0.0125, 0.04, Some(&folds), &|_, _| dyed);
    b.seams(&f, dyed, true, &[]);
    let n = b.j(NECK);
    let trim = cloth(0xf2efe6);
    for s in 0..2 {
        let (a, e) = (b.j(ARM[s]), b.j(FORE[s]));
        let c = a.lerp(e, 0.70);
        let d = (e - a).normalize();
        let x = d.cross(Vec3::Z).normalize();
        for (o, w, m) in [(0.0f32, 0.0200f32, dyed.tint(0.80)), (-0.018, 0.0050, trim)] {
            let path: Vec<Vec3> = (0..=20).map(|i| { let t = i as f32 / 20.0 * TAU; c + d * o + (x * t.cos() + Vec3::Z * t.sin()) * 0.085 }).collect();
            b.band(&f, &path, w, 0.0024, 0.0006, m);
        }
    }
    b.placket(&f, dyed, (n.y - 0.050, n.y - 0.170), 2, Mat::hex(0xe6e2d8, layer::NONE, 0.4));
    b.flaps(&f, neck(b, 0.0), 0.032, 0.030, 0.050, 0.26, dyed.tint(0.86));
    wear::arms(b, p.tone.lit, 0.42, 0.28);
    wear::tails(b, k, Tails { flare: 0.000, over: 0.004, trim: Some((dyed.tint(0.7), 0.0030)), ..Tails::new(0.0, 1.0, 0.835, dyed) });
    // The firm, very small, on the heart.
    b.stud(&f, v3(-0.080, n.y - 0.150, -0.4), |m| {
        m.with(trim);
        m.cube(v3(0.0, 0.004, 0.0024), v3(0.0105, 0.0022, 0.0008), 0.0);
        m.cube(v3(0.0, -0.004, 0.0024), v3(0.0105, 0.0022, 0.0008), 0.0);
    });
    f
}

/// Somebody here has read a book about design.
fn turtleneck(b: &mut Body, p: &Person, wool: Mat, pants: &Field, low: Mat) -> Field {
    let k = &p.frame;
    let mut f = wear::top(b, k, &Top { g: 0.013, sleeve: 0.97, cuff: 0.004, ..Top::default() });
    let n = b.j(NECK);
    let r = neck(b, 0.008).x;
    f.limb(NECK, n + v3(0.0, -0.040, 0.004), n + v3(0.0, 0.034, 0.000), r + 0.012, r, 0.03);
    for f in [&f, pants] {
        b.occlude(f);
    }
    let folds = b.creases(0.0058);
    b.wear_folded(&f, 0.0118, 0.04, Some(&folds), &|_, _| wool);
    b.seams(&f, wool, true, &[0.93]);
    b.elbows(&f, wool);
    // The collar is turned over once.
    for (y, w, t) in [(0.030f32, 0.0340f32, 1.06f32), (0.010, 0.0040, 0.60)] {
        b.band(&f, &ring(n, n.y + y, Vec2::splat(r + 0.05), 0.0, 1.0, 26), w, if w > 0.01 { 0.0062 } else { 0.0012 }, 0.0008, wool.tint(t));
    }
    wear::arms(b, p.tone.lit, -1.0, 0.26);
    let hips = wear::waist(&f, pants);
    wear::belt(b, &hips, 0.040, 0.052, low.tint(1.1), None);
    wear::belt(b, &hips, 0.040, 0.026, leather(0x2a2224), Some(steel(0xd0a04a, 0.3)));
    f
}

/// Has a server to look after, and it is cold in there.
fn hoodie(b: &mut Body, p: &Person, dyed: Mat, pants: &Field) -> Field {
    let k = &p.frame;
    let grey = cloth(0xc6cad2);
    let zip = steel(0xb4bccb, 0.35);
    let soft = wear::top(b, k, &Top { g: 0.014, sleeve: 0.98, cuff: 0.004, ..Top::default() });
    let mut coat = wear::top(b, k, &Top { g: 0.032, sleeve: 0.86, cuff: 0.014, ..Top::default() });
    let whole = coat.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let deep = 0.05 * k.belly;
    let open = Solid::Limb { a: v3(0.0, h.y - 0.05, -0.180 - deep), b: v3(0.0, n.y + 0.040, -0.078), ra: 0.050, rb: 0.090 };
    coat.push(open, CHEST, 0.010, true);
    for f in [&soft, pants, &coat] {
        b.occlude(f);
    }
    let folds = b.creases(0.0064);
    b.wear_folded(&soft, 0.0130, 0.04, Some(&folds), &|_, _| grey);
    b.wear_folded(&coat, 0.0116, 0.045, Some(&folds), &|_, _| dyed);
    b.seams(&coat, dyed, true, &[0.74]);
    b.elbows(&coat, dyed);
    wear::hood(b, 1.0, grey);
    for (x, l) in [(-1.0f32, 0.140f32), (1.0, 0.108)] {
        wear::line(b, &soft, v3(x * 0.038, n.y - 0.062, -0.4), v3(x * 0.033, n.y - 0.062 - l, -0.4), Vec3::ZERO, 0.0080, cloth(0xf1f1ee));
        wear::knob(b, &soft, v3(x * 0.033, n.y - 0.066 - l, -0.4), 0.0060, zip);
    }
    for x in [-1.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; v3(x * (lerp(0.050, 0.088, t) + 0.006), lerp(h.y - 0.018, n.y - 0.018, t), -0.32) }).collect();
        b.band(&coat, &edge, 0.0100, 0.0030, 0.0006, zip);
        wear::line(b, &coat, v3(x * 0.108, h.y + 0.100, -0.32), v3(x * 0.136, h.y + 0.028, -0.32), Vec3::ZERO, 0.0140, dyed.tint(0.70));
    }
    b.cuffs(&coat, &[(0.80, 0.0260)], dyed.tint(0.78));
    let hem = Tails { flare: -0.006, over: 0.018, trim: Some((dyed.tint(0.6), 0.0046)), cords: [vec![Cord::level(dyed.tint(0.55), 0.0030, 0.70)], Cord::folds(dyed.tint(0.45), 0.0026, 6)].concat(), ..Tails::new(0.560, 1.440, 0.775, dyed) };
    wear::tails(b, k, hem);
    wear::arms(b, p.tone.lit, -1.0, 0.30);
    soft
}

/// The lanyard of the firm, and on it, very small, whoever is wearing it.
fn badge(b: &mut Body, on: &Field, p: &Person) {
    let n = b.j(NECK);
    let teal = cloth(0x1f7f86);
    let low = 0.250;
    for x in [-1.0f32, 1.0] {
        let cord: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(x * lerp(0.070, 0.004, t.powf(1.3)) + 0.030 * t, lerp(n.y - 0.014, n.y - low, t), -0.42) }).collect();
        b.band(on, &cord, 0.0078, 0.0022, 0.0075, teal);
    }
    let (face, hair) = (p.tone.lit, blend(p.dye.root, p.dye.tip, 0.4));
    b.stud(on, v3(0.032, n.y - low - 0.038, -0.42), |m| {
        m.with(steel(0xb9bcc4, 0.3));
        m.cube(v3(0.0, 0.037, 0.0130), v3(0.0050, 0.0040, 0.0030), 0.001);
        m.with(Mat::hex(0xfbfaf4, layer::NONE, 0.4));
        m.cube(v3(0.0, 0.0, 0.0125), v3(0.0260, 0.0345, 0.0020), 0.002);
        m.with(teal);
        m.cube(v3(0.0, 0.0265, 0.0152), v3(0.0260, 0.0070, 0.0006), 0.0);
        m.with(Mat::hex(0xcfd8dc, layer::NONE, 0.6));
        m.cube(v3(-0.0085, 0.0030, 0.0152), v3(0.0120, 0.0145, 0.0006), 0.0);
        m.with(Mat::hex(face, layer::NONE, 0.6));
        m.cube(v3(-0.0085, 0.0020, 0.0158), v3(0.0058, 0.0074, 0.0006), 0.0);
        m.with(Mat::hex(hair, layer::NONE, 0.6));
        m.cube(v3(-0.0085, 0.0100, 0.0164), v3(0.0066, 0.0034, 0.0006), 0.0);
        m.with(Mat::hex(0x5b6377, layer::NONE, 0.7));
        for (x, y, w) in [(0.0140f32, 0.0100f32, 0.0075f32), (0.0130, 0.0040, 0.0060), (0.0, -0.0180, 0.0190), (0.0, -0.0250, 0.0130)] {
            m.cube(v3(x, y, 0.0152), v3(w, 0.0013, 0.0006), 0.0);
        }
    });
}

/// The same shirt, twelve hours later and without shoes: for whoever has come through the crack as
/// they stood there.
pub fn nobody(b: &mut Body, p: &Person, low: Mat, dyed: Mat, tie_c: Mat) {
    let k: &Frame = &p.frame;
    let white = cloth(blend(0xf3f0ea, blend_mat(dyed), 0.12));
    let mut pants = wear::legs(b, 0.016);
    // Rolled up to the middle of the shin, one side further than the other.
    for s in 0..2 {
        let cut = b.j(FOOT[s]).lerp(b.j(SHIN[s]), [0.42, 0.56][s]);
        pants.carve_block(v3(cut.x, cut.y - 0.30, 0.0), v3(0.12, 0.30, 0.4), Quat::from_rotation_x(0.06), 0.003);
    }
    let mut f = wear::top(b, k, &Top { g: 0.017, sleeve: 0.16, cuff: 0.012, ..Top::default() });
    let whole = f.clone();
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let undone = Solid::Limb { a: v3(0.0, n.y - 0.135, -0.160), b: v3(0.0, n.y + 0.040, -0.050), ra: 0.004, rb: 0.070 };
    f.push(undone, CHEST, 0.004, true);
    let mut chest = Field::default();
    chest.limb(CHEST, n + v3(0.0, 0.020, -0.004), n + v3(0.0, -0.150, -0.036), 0.046, 0.064, 0.02);
    for f in [&f, &pants] {
        b.occlude(f);
    }
    let folds = b.creases(0.0068);
    b.wear_folded(&pants, 0.0128, 0.04, Some(&folds), &|_, _| low);
    b.trousers(&pants, low);
    for s in 0..2 {
        let q = b.j(FOOT[s]).lerp(b.j(SHIN[s]), [0.47, 0.61][s]);
        b.band(&pants, &ring(q, q.y, Vec2::splat(0.095), 0.0, 1.0, 22), 0.040, 0.0070, 0.0010, low.tint(1.25));
    }
    b.wear(&chest, 0.0095, 0.02, &|_, _| skin(p.tone.lit));
    b.wear_folded(&f, 0.0120, 0.04, Some(&folds), &|_, _| white);
    b.seams(&f, white, true, &[]);
    b.turned(&f, 0.115, 0.048, white.tint(0.94));
    b.neckline(&whole, undone, 0.0080, white.tint(0.92));
    buttons(b, &whole, white, n.y - 0.150, 4);
    b.flaps(&whole, neck(b, 0.002), 0.034, 0.030, 0.052, 0.62, white.tint(1.03));
    // The tie is still there. It hangs open round the neck, and one end is longer.
    for (x, y1) in [(-1.0f32, 0.330f32), (1.0, 0.215)] {
        let line: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(x * (0.064 + 0.010 * (t * PI).sin()), lerp(n.y - 0.010, n.y - y1, t), lerp(-0.10, -0.42, t.min(0.3) / 0.3)) }).collect();
        b.band(&whole, &line, 0.034, 0.0042, 0.0050, tie_c);
        b.band(&whole, &line[9..], 0.044, 0.0042, 0.0056, tie_c);
    }
    // Tucked in on one side only.
    wear::tails(b, k, Tails { flare: 0.024, over: 0.006, trim: Some((white.tint(0.78), 0.0030)), cords: Cord::folds(white.tint(0.62), 0.0026, 7), ..Tails::new(-0.18, 0.56, 0.735, white) });
    let hips = wear::waist(&whole, &pants);
    wear::belt(b, &hips, 0.032, 0.030, leather(0x4a3226), Some(steel(0xb9bcc4, 0.3)));
    let _ = h;
    wear::arms(b, p.tone.lit, 0.0, 0.30);
    wear::barefoot(b, p.tone.lit, 0.80);
}
