//! What stands between the desks and along the walls: Bartleby and his files, the packing table, the
//! kitchen with too many mugs, the meeting room, the stationery cupboard, the post, and the ledge at
//! the window with two cushions on it.
//!
//! Everything is measured from the middle of the floor, like the plan in `office.rs`.

use super::office::*;
use super::office_bits::*;
use super::office_desks::star;
use crate::kit::brass;
use crate::math::*;
use crate::mesh::*;
use glam::{Quat, Vec2, Vec3};

// ---------------------------------------------------------------- Files, and Bartleby

/// Four drawers and what is said to be in them. The front looks along +Z, the back is at -0.62.
fn cabinet(b: &mut Builder, c: u32, names: [&str; 4], r: &mut Rng) {
    b.with(paint(c));
    block(b, (-0.228, 0.228), (0.05, 1.34), (-0.62, 0.0), 0.006);
    b.with(paint(c).tint(0.75));
    block(b, (-0.218, 0.218), (0.0, 0.05), (-0.60, -0.02), 0.0);
    for (i, name) in names.iter().enumerate() {
        let y = 1.18 - 0.318 * i as f32;
        // One is never quite shut.
        let out = if r.chance(0.10) { 0.05 } else { 0.0 };
        b.with(paint(c).tint(1.09));
        block(b, (-0.210, 0.210), (y - 0.148, y + 0.148), (0.0, 0.018 + out), 0.005);
        b.with(steel(0xb9c2c4)).cube(v(0.0, y - 0.045, 0.034 + out), v(0.062, 0.010, 0.014), 0.004);
        b.cube(v(0.0, y + 0.050, 0.019 + out), v(0.080, 0.033, 0.003), 0.0);
        b.with(paint(PAPER));
        card(b, v(0.0, y + 0.050, 0.0225 + out), 0.146, 0.054);
        b.with(paint(INK));
        write_at(b, v(0.0, y + 0.050, 0.0232 + out), name, 0.036, 0.17);
    }
}

/// Bartleby: scanner, sorter, four drawers, and an opinion. He stands on a step of his own and looks
/// along +Z; the origin is in the middle of his back.
fn bartleby(b: &mut Builder, lit: &mut Builder) {
    let mut r = Rng::new(1853);
    let (body, dark) = (0xe3dac5, 0xb9b3a4);
    // The step. It was a pallet once.
    b.with(wood(0xb98f5f));
    block(b, (-1.02, 1.02), (0.0, 0.10), (0.02, 1.02), 0.010);
    b.at(v(0.0, 0.10, 0.0), Quat::IDENTITY);
    // The middle: drawers for paper that he prefers not to take.
    b.with(paint(body));
    block(b, (-0.36, 0.36), (0.03, 1.02), (0.04, 0.80), 0.016);
    b.with(paint(dark));
    block(b, (-0.34, 0.34), (0.0, 0.03), (0.06, 0.78), 0.0);
    for i in 0..3 {
        let y = 0.14 + 0.185 * i as f32;
        b.with(paint(body).tint(1.06));
        block(b, (-0.335, 0.335), (y - 0.082, y + 0.082), (0.80, 0.815), 0.006);
        b.with(paint(0x8a8f8a));
        block(b, (-0.110, 0.110), (y + 0.030, y + 0.055), (0.812, 0.818), 0.0);
        b.with(paint(0x5f918f));
        card(b, v(0.27, y - 0.045, 0.8162), 0.06, 0.030);
    }
    b.with(paint(0x8f958f));
    block(b, (-0.33, 0.33), (0.60, 0.80), (0.50, 0.803), 0.0);
    b.with(paint(0xf7f2e4));
    // A sheet that has come out half way, and thought better of it.
    b.quad(v(-0.105, 0.655, 0.80), v(0.105, 0.655, 0.80), v(0.105, 0.690, 0.60), v(-0.105, 0.690, 0.60));
    b.quad(v(-0.105, 0.610, 0.905), v(0.105, 0.610, 0.905), v(0.105, 0.655, 0.80), v(-0.105, 0.655, 0.80));
    // The lid on top, and the glass under it.
    b.with(paint(body).tint(0.93));
    block(b, (-0.40, 0.40), (1.02, 1.075), (0.02, 0.76), 0.010);
    b.with(paint(body).tint(1.06));
    b.at(v(0.0, 1.078, 0.03), Quat::from_rotation_x(-0.045));
    block(b, (-0.395, 0.395), (0.0, 0.060), (0.0, 0.72), 0.014);
    block(b, (-0.38, 0.10), (0.060, 0.135), (0.04, 0.46), 0.012);
    b.with(paint(dark));
    block(b, (-0.34, 0.06), (0.135, 0.141), (0.08, 0.42), 0.0);
    b.pop();
    // To his right the sorter, twelve arms held out for paper that is still to come.
    b.with(paint(body));
    block(b, (0.38, 0.92), (0.03, 0.42), (0.10, 0.74), 0.014);
    block(b, (0.38, 0.45), (0.42, 1.34), (0.12, 0.72), 0.010);
    for i in 0..12 {
        let y = 0.50 + 0.068 * i as f32;
        b.with(paint(if i % 2 == 0 { 0xd3cab6 } else { 0xc6bda9 }));
        b.at(v(0.44, y, 0.42), Quat::from_rotation_z(0.16));
        b.cube(v(0.235, 0.0, 0.0), v(0.235, 0.0045, 0.235), 0.0);
        if [0, 1, 4, 7].contains(&i) {
            b.with(paint(PAPER));
            b.cube(v(0.17 + 0.02 * r.s(), 0.0045 + 0.010, 0.0), v(0.148, 0.010, 0.105), 0.0);
        }
        b.pop();
    }
    // To his left a drawer for four thousand sheets, reams piled up on it like something one brings.
    b.with(paint(body));
    block(b, (-0.92, -0.38), (0.03, 0.62), (0.10, 0.74), 0.014);
    b.with(paint(body).tint(1.06));
    block(b, (-0.895, -0.405), (0.08, 0.58), (0.74, 0.755), 0.006);
    b.with(paint(0x8a8f8a));
    block(b, (-0.75, -0.55), (0.48, 0.51), (0.752, 0.760), 0.0);
    for (i, (x, z)) in [(-0.66f32, 0.40f32), (-0.65, 0.41), (-0.665, 0.39), (-0.655, 0.40)].into_iter().enumerate() {
        let y = 0.62 + 0.052 * i as f32;
        ream(b, v(x, y, z), 0.02 * (i as f32 - 1.5));
    }
    // What he has to say.
    b.at(v(0.12, 1.02, 0.84), Quat::from_rotation_x(-0.62));
    b.with(paint(0x76868a));
    block(b, (-0.46, 0.36), (-0.115, 0.125), (-0.020, 0.012), 0.010);
    b.with(paint(0x55666e));
    card(b, v(-0.17, 0.035, 0.0126), 0.52, 0.115);
    lit.push(b.xf);
    lit.with(Mat::glow(0x9fd0a8, 0.60));
    card(lit, v(-0.17, 0.035, 0.0132), 0.505, 0.100);
    lit.with(Mat::glow(0x24463c, 0.35));
    write_at(lit, v(-0.17, 0.058, 0.0140), "WOULD PREFER", 0.034, 0.17);
    write_at(lit, v(-0.17, 0.012, 0.0140), "NOT TO", 0.034, 0.17);
    lit.pop();
    for i in 0..12 {
        b.with(paint(if i == 11 { 0x7fb58f } else { 0xe9e2d0 }));
        b.cube(v(0.155 + 0.046 * (i % 4) as f32, 0.075 - 0.046 * (i / 4) as f32, 0.016), v(0.016, 0.014, 0.006), 0.004);
    }
    for i in 0..5 {
        b.with(paint(0xc9c2b2)).cube(v(-0.36 + 0.09 * i as f32, -0.070, 0.015), v(0.030, 0.013, 0.005), 0.004);
    }
    b.pop();
    // The light itself is [`Placer`]'s business: it blinks. Here is what it stands on.
    b.with(steel(0xb9c2c4)).cylinder(v(ERROR_AT.x, 1.10, ERROR_AT.z), v(ERROR_AT.x, ERROR_AT.y - 0.10 - 0.045, ERROR_AT.z), 0.014, 0.012, 8, true);
    b.with(paint(DARK)).cylinder(v(ERROR_AT.x, ERROR_AT.y - 0.155, ERROR_AT.z), v(ERROR_AT.x, ERROR_AT.y - 0.135, ERROR_AT.z), 0.052, 0.052, 14, true);
    // Two candles, electric ones, because of the insurance.
    for x in [-0.30f32, 0.05] {
        b.at(v(x, 1.222, 0.20), Quat::IDENTITY);
        b.with(paint(0xf6ecd2)).cylinder(Vec3::ZERO, v(0.0, 0.045, 0.0), 0.024, 0.024, 12, true);
        lit.push(b.xf);
        lit.with(Mat::glow(0xffc36a, 2.8));
        cushion(lit, v(0.0, 0.064, 0.0), v(0.0075, 0.018, 0.0075), 2.0, 2);
        lit.pop();
        b.pop();
    }
    // Somebody's advice.
    b.at(v(-0.215, 0.90, 0.803), Quat::IDENTITY);
    note_with(b, Vec3::ZERO, 0.115, 0xffe08a, &["BE KIND", "HE HEARS"]);
    b.pop();
    b.pop();
}
/// Where his error light is, seen from his feet.
const ERROR_AT: Vec3 = Vec3::new(0.31, 1.60, 0.16);
/// Where he stands.
const BARTLEBY: Vec3 = Vec3::new(-1.9, 0.0, -8.97);
/// The middle of his error light on the plan.
pub(super) const ERROR: Vec3 = Vec3::new(BARTLEBY.x + ERROR_AT.x, ERROR_AT.y, BARTLEBY.z + ERROR_AT.z);
/// The lamp by itself: the glass, or what shines in it.
pub(super) fn error_light(on: bool) -> Mesh {
    let mut b = Builder::new();
    b.with(if on { Mat::glow(0xff5a36, 4.0) } else { gloss(0xb5493a) });
    let k = if on { 1.015 } else { 1.0 };
    b.lathe(&rounded(&[(0.042 * k, -0.035), (0.044 * k, 0.010), (0.030 * k, 0.040), (0.0, 0.050 * k)], 8), 14, false);
    b.finish()
}
/// Five hundred sheets in their paper.
fn ream(b: &mut Builder, at: Vec3, yaw: f32) {
    b.at(at, Quat::from_rotation_y(yaw));
    b.with(paint(0xf2efe4)).cube(v(0.0, 0.0255, 0.0), v(0.106, 0.025, 0.150), 0.003);
    b.with(paint(0x6fa39f)).cube(v(0.0, 0.0255, 0.0), v(0.1068, 0.0256, 0.045), 0.0);
    b.pop();
}

pub(super) const CLOCK: Vec3 = Vec3::new(BARTLEBY.x, 2.72, -Z + 0.055);
pub(super) const CLOCK_R: f32 = 0.27;
/// The face of the clock. Its hands are somebody else's business: see [`hand`].
fn clock(b: &mut Builder) {
    b.at(CLOCK, Quat::from_rotation_x(PI * 0.5));
    b.with(wood(0x9c6f49));
    b.lathe(&[(CLOCK_R + 0.045, -0.050), (CLOCK_R + 0.045, 0.004), (CLOCK_R + 0.028, 0.020), (CLOCK_R, 0.014), (CLOCK_R, -0.004)], 40, true);
    b.with(paint(0xfaf6ea)).disc(0.0, CLOCK_R, 40, true);
    b.pop();
    b.at(CLOCK, Quat::IDENTITY);
    b.with(paint(INK));
    for i in 0..60 {
        let a = i as f32 / 60.0 * TAU;
        b.at(v(0.0, 0.0, 0.0012), Quat::from_rotation_z(-a));
        if i % 5 == 0 {
            card(b, v(0.0, CLOCK_R * 0.90, 0.0), 0.011, 0.034);
        } else {
            card(b, v(0.0, CLOCK_R * 0.935, 0.0), 0.0042, 0.013);
        }
        b.pop();
    }
    for h in 1..=12 {
        let a = h as f32 / 12.0 * TAU;
        write_at(b, v(a.sin(), a.cos(), 0.0) * CLOCK_R * 0.70 + Vec3::Z * 0.0012, &h.to_string(), 0.050, 0.17);
    }
    write_at(b, v(0.0, -CLOCK_R * 0.36, 0.0012), "ARDENT", 0.020, 0.14);
    b.pop();
}
/// A hand of the clock, pointing up from the origin: hours, minutes, seconds.
pub(super) fn hand(which: usize) -> Mesh {
    let mut b = Builder::new();
    let (len, w, c) = [(0.150f32, 0.0105f32, INK), (0.222, 0.0075, INK), (0.232, 0.0026, RED)][which];
    b.with(paint(c));
    let z = 0.006 + 0.004 * which as f32;
    b.quad(v(-w, -len * 0.18, z), v(w, -len * 0.18, z), v(w * 0.55, len, z), v(-w * 0.55, len, z));
    spot(&mut b, v(0.0, 0.0, z + 0.0006), [0.019, 0.015, 0.008][which], 14);
    b.finish()
}

/// The sheet everybody looks at and nobody mentions.
fn planner(b: &mut Builder) {
    b.at(PLANNER, Quat::IDENTITY);
    let (w, h) = (0.98f32, 0.74f32);
    // The clip, and the stubs of the quarters before this one.
    b.with(paint(0xe9dfc6)).cube(v(0.0, 0.0, -0.006), v(w * 0.5, h * 0.5, 0.006), 0.0);
    b.with(paint(0xfcf8ec));
    card(b, v(0.0, -0.012, 0.0012), w - 0.012, h - 0.030);
    b.with(steel(0xb9c2c4)).cube(v(0.0, h * 0.5, 0.006), v(w * 0.5 + 0.012, 0.018, 0.013), 0.004);
    let mut r = Rng::new(12);
    b.with(paint(0xf1e8d0));
    for i in 0..26 {
        let x = -w * 0.5 + w * (i as f32 + 0.5) / 26.0;
        let d = r.range(0.012, 0.030);
        b.quad(v(x - w / 52.0, h * 0.5 - d, 0.0024), v(x + w / 52.0, h * 0.5 - r.range(0.012, 0.030), 0.0024), v(x + w / 52.0, h * 0.5 - 0.010, 0.0024), v(x - w / 52.0, h * 0.5 - 0.010, 0.0024));
    }
    b.with(paint(0x5f918f));
    card(b, v(0.0, 0.235, 0.0024), w - 0.012, 0.150);
    b.with(paint(0xfcf8ec));
    write_at(b, v(0.0, 0.235, 0.0032), "QUARTER END", 0.092, 0.18);
    b.with(paint(INK));
    write_at(b, v(0.0, 0.035, 0.0024), "FRIDAY 18:00", 0.112, 0.18);
    // Drawn round it twice, with the red pen, by somebody who pressed hard.
    b.with(paint(RED));
    for k in 0..2 {
        let pts: Vec<Vec2> = (0..=44).map(|i| { let a = 0.5 + i as f32 / 44.0 * TAU * 1.03; Vec2::new(a.cos() * (0.448 + 0.010 * k as f32), 0.033 + a.sin() * (0.106 - 0.012 * k as f32) + 0.006 * (a * 2.0).sin()) }).collect();
        b.at(v(0.0, 0.0, 0.0034 + 0.0004 * k as f32), Quat::IDENTITY);
        line(b, &pts, 0.0062 - 0.002 * k as f32);
        b.pop();
    }
    // The week under it, a box a day.
    for (i, d) in ["MO", "TU", "WE", "TH", "FR"].iter().enumerate() {
        let x = -0.36 + 0.18 * i as f32;
        b.with(paint(if i == 4 { 0xffd9c4 } else { 0xeef0e6 }));
        card(b, v(x, -0.235, 0.0024), 0.160, 0.170);
        b.with(paint(0x6f7f88));
        write_at(b, v(x, -0.180, 0.0032), d, 0.040, 0.16);
        for k in 0..3 {
            scrawl(b, v(x - 0.060, -0.225 - 0.032 * k as f32, 0.0032), 0.11 * r.range(0.4, 1.0), 0.012, &mut r);
        }
    }
    b.pop();
}
const PLANNER: Vec3 = Vec3::new(0.12, 2.12, -Z + 0.03);
/// The block with the day on it hangs beside the big sheet.
pub(super) const TODAY: Vec3 = Vec3::new(0.86, 2.12, -Z + 0.02);
pub(super) const DAYS: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "MON"];
/// One leaf of it. Under the day stands a motto, and one has to come closer to read that.
pub(super) fn today(day: usize) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0xe6d9ba)).cube(v(0.0, 0.0, 0.0), v(0.130, 0.165, 0.016), 0.0);
    b.with(paint(0xfdf9ee));
    card(&mut b, v(0.0, 0.0, 0.0166), 0.256, 0.326);
    b.with(paint(if day == 5 { 0xe0b45e } else { RED }));
    card(&mut b, v(0.0, 0.130, 0.0172), 0.256, 0.058);
    b.with(paint(INK));
    write_at(&mut b, v(0.0, 0.032, 0.0176), DAYS[day], 0.092, 0.19);
    let mut r = Rng::new(70 + day as u64);
    b.with(paint(0x7d8890));
    for k in 0..2 {
        scrawl(&mut b, v(-0.085, -0.072 - 0.034 * k as f32, 0.0176), 0.17 * r.range(0.7, 1.0), 0.013, &mut r);
    }
    b.with(steel(0xb9c2c4)).cube(v(0.0, 0.168, 0.008), v(0.134, 0.010, 0.014), 0.003);
    b.finish()
}

/// The north wall between the cupboard and the kitchen.
pub(super) fn north(lit: &mut Builder) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(99);
    const NAMES: [[&str; 4]; 8] = [
        ["A", "B", "C", "D-E"], ["F", "G", "H", "I-K"], ["L", "M", "N", "O"], ["P-Q", "R", "S", "SCH"],
        ["T", "U-V", "W", "X-Z"], ["OPEN", "SHUT", "KEPT", "LOST"], ["1998", "2004", "2011", "NOW"], ["CATS", "BOATS", "CHOIRS", "OTHER"],
    ];
    for (i, names) in NAMES.into_iter().enumerate() {
        let x = if i < 4 { -4.62 + 0.462 * i as f32 } else { -0.57 + 0.462 * (i - 4) as f32 };
        b.at(v(x, 0.0, -Z + 0.65), Quat::IDENTITY);
        cabinet(&mut b, [0x8fb0ac, 0x8fb0ac, 0xd9c08c, 0x8fb0ac, 0xa9b4b2, 0x8fb0ac, 0xd9c08c, 0x8fb0ac][i], names, &mut r);
        b.pop();
    }
    b.at(BARTLEBY, Quat::IDENTITY);
    bartleby(&mut b, lit);
    b.pop();
    clock(&mut b);
    planner(&mut b);
    // On top of the files.
    archive_box(&mut b, v(-4.55, 1.34, -8.72), 0.0, "2003");
    archive_box(&mut b, v(-4.55, 1.602, -8.72), 0.03, "2002");
    archive_box(&mut b, v(-4.08, 1.34, -8.72), 0.0, "2004");
    b.at(v(-3.50, 1.34, -8.70), Quat::IDENTITY);
    plant(&mut b, Green::Spider, 0.42, 0xe9dcc0, 51);
    b.pop();
    b.at(v(-0.50, 1.34, -8.70), Quat::from_rotation_y(1.0));
    plant(&mut b, Green::Gone, 0.40, 0x7fa9a4, 52);
    b.pop();
    b.at(v(0.0, 0.0, -8.62), Quat::IDENTITY);
    binders(&mut b, 0.0, 0.86, 1.34, 0.0, 0.92, &mut r);
    b.pop();
    // A cup, for bowling. Accounts against Claims, and it was close.
    b.at(v(-3.16, 1.34, -8.70), Quat::IDENTITY);
    b.with(wood(0x7d573b)).cube(v(0.0, 0.030, 0.0), v(0.060, 0.030, 0.060), 0.004);
    b.with(brass());
    b.lathe(&rounded(&[(0.0, 0.060), (0.040, 0.062), (0.012, 0.090), (0.012, 0.120), (0.055, 0.165), (0.072, 0.240)], 12), 16, false);
    b.lathe(&rounded(&[(0.070, 0.240), (0.052, 0.170), (0.0, 0.130)], 6), 16, false);
    for s in [-1.0f32, 1.0] {
        b.tube(&[v(s * 0.066, 0.225, 0.0), v(s * 0.108, 0.215, 0.0), v(s * 0.098, 0.165, 0.0), v(s * 0.050, 0.160, 0.0)], &[0.006; 4], 6, 1.0, Vec3::Z, false);
    }
    b.pop();
    // A sign from the building site next door. It has never had to be changed.
    b.at(v(-3.92, 2.14, -Z + 0.02), Quat::IDENTITY);
    b.with(paint(0x5f9a78)).cube(Vec3::ZERO, v(0.52, 0.30, 0.012), 0.004);
    b.with(paint(0xfaf6ea));
    card(&mut b, v(0.0, 0.0, 0.0126), 0.99, 0.55);
    b.with(paint(0x4f8a68));
    write_at(&mut b, v(-0.115, 0.135, 0.0134), "DAYS WITHOUT", 0.064, 0.17);
    write_at(&mut b, v(-0.115, 0.020, 0.0134), "A BREACH:", 0.064, 0.17);
    b.with(paint(0x55666e));
    card(&mut b, v(0.345, 0.040, 0.0134), 0.20, 0.27);
    b.with(paint(0xfaf6ea));
    write_at(&mut b, v(0.345, 0.040, 0.0142), "0", 0.20, 0.17);
    b.with(paint(0x8b929a));
    write_at(&mut b, v(-0.115, -0.165, 0.0134), "WELL DONE EVERYBODY", 0.034, 0.15);
    b.pop();
    // The founders, one to either side of him: Mr. Pell, Mr. Ardent.
    for (i, x) in [-2.72f32, -1.08].into_iter().enumerate() {
        b.at(v(x, 1.98, -Z + 0.02), Quat::IDENTITY);
        b.with(wood(0x9c6f49)).cube(Vec3::ZERO, v(0.17, 0.215, 0.014), 0.006);
        b.with(paint(0xe6dcc0));
        card(&mut b, v(0.0, 0.0, 0.0146), 0.285, 0.375);
        b.with(paint([0x7d8a92, 0x8f8478][i]));
        // A gentleman of a certain age: shoulders, head, moustache or beard.
        b.at(v(0.0, -0.02, 0.0152), Quat::IDENTITY);
        b.tri3(v(-0.115, -0.150, 0.0), v(0.115, -0.150, 0.0), v(0.0, 0.055, 0.0));
        b.with(paint(0xdcae8c));
        spot(&mut b, v(0.0, 0.055, 0.0006), 0.048, 16);
        b.with(paint(0xf1ede2));
        if i == 0 {
            card(&mut b, v(0.0, 0.036, 0.0012), 0.052, 0.012);
            card(&mut b, v(0.0, 0.098, 0.0012), 0.070, 0.018);
        } else {
            spot(&mut b, v(0.0, 0.022, 0.0012), 0.033, 12);
        }
        b.with(paint(INK));
        for s in [-1.0f32, 1.0] {
            card(&mut b, v(s * 0.016, 0.062, 0.0014), 0.007, 0.007);
        }
        b.pop();
        b.with(brass()).cube(v(0.0, -0.200, 0.016), v(0.055, 0.008, 0.002), 0.0);
        b.pop();
    }

    // ---- The packing table: here a breach becomes a letter.
    b.at(v(-1.9, 0.0, -4.60), Quat::IDENTITY);
    b.with(wood(0xcfa87a));
    block(&mut b, (-1.50, 1.50), (0.86, 0.91), (-0.48, 0.48), 0.008);
    grain(&mut b, (-1.48, 1.48), (-0.46, 0.46), 0.91, 0xcfa87a);
    b.with(paint(0x8fb0ac));
    for (x, z) in [(-1.42f32, -0.40f32), (1.42, -0.40), (-1.42, 0.40), (1.42, 0.40)] {
        block(&mut b, (x - 0.030, x + 0.030), (0.0, 0.86), (z - 0.030, z + 0.030), 0.004);
    }
    block(&mut b, (-1.42, 1.42), (0.20, 0.23), (-0.40, 0.40), 0.004);
    // Below: boxes, envelopes, more boxes.
    for (x, n) in [(-1.10f32, "C4"), (-0.62, "C5"), (0.10, "FORMS"), (0.62, "FORMS"), (1.14, "2017")] {
        archive_box(&mut b, v(x, 0.23, 0.12), 0.0, n);
    }
    // The guillotine, with its arm down, as the sheet on the wall demands.
    b.at(v(-1.05, 0.91, 0.02), Quat::from_rotation_y(0.10));
    b.with(wood(0xb98f5f)).cube(v(0.0, 0.014, 0.0), v(0.23, 0.014, 0.19), 0.004);
    b.with(paint(0xd6e2dc));
    mat(&mut b, -0.21, 0.19, -0.17, 0.17, 0.0285);
    b.with(paint(0x9fb7ae));
    for i in 0..9 {
        mat(&mut b, -0.21, 0.19, -0.161 + 0.040 * i as f32, -0.159 + 0.040 * i as f32, 0.0290);
    }
    b.with(steel(0xc2cbcb)).beam(v(0.222, 0.045, -0.20), v(0.222, 0.045, 0.19), 0.008, 0.032, Vec3::Y, 0.0);
    b.with(paint(0xc4543f)).cylinder(v(0.222, 0.050, 0.18), v(0.222, 0.055, 0.30), 0.014, 0.016, 8, true);
    b.pop();
    // Envelopes in rows, the scales, the machine that says how sorry one is, in cents.
    for i in 0..4 {
        let x = -0.42 + 0.02 * r.s();
        let n = [18, 12, 22, 7][i];
        b.with(paint([0xf4ecd8, 0xe9d3a0, 0xf4ecd8, 0xd9e2de][i]));
        for k in 0..n {
            b.at(v(x + 0.245 * (i % 2) as f32 + 0.003 * r.s(), 0.914 + 0.0052 * k as f32, -0.22 + 0.36 * (i / 2) as f32), Quat::from_rotation_y(0.03 * r.s()));
            b.cube(Vec3::ZERO, v(0.110, 0.0022, 0.080), 0.0);
            b.pop();
        }
    }
    b.at(v(0.62, 0.91, -0.10), Quat::from_rotation_y(-0.08));
    b.with(paint(0xd6cfbf)).cube(v(0.0, 0.10, 0.0), v(0.21, 0.10, 0.15), 0.014);
    b.with(paint(0x7ba5a1)).cube(v(0.0, 0.052, 0.10), v(0.24, 0.016, 0.11), 0.006);
    b.with(paint(0x55666e)).cube(v(-0.08, 0.150, 0.149), v(0.080, 0.026, 0.004), 0.0);
    lit.push(b.xf);
    lit.with(Mat::glow(0xffa060, 1.3));
    write_at(lit, v(-0.08, 0.150, 0.1545), "1.20", 0.034, 0.16);
    lit.pop();
    for i in 0..6 {
        b.with(paint(if i == 5 { RED } else { 0xf7f1e3 })).cube(v(0.045 + 0.045 * (i % 3) as f32, 0.166 - 0.036 * (i / 3) as f32, 0.150), v(0.016, 0.012, 0.005), 0.003);
    }
    b.pop();
    // A wheel of rubber stamps: URGENT, FINAL, SORRY, FINAL.
    b.at(v(1.12, 0.91, -0.20), Quat::IDENTITY);
    b.with(steel(0x9aa6aa));
    b.cylinder(Vec3::ZERO, v(0.0, 0.012, 0.0), 0.075, 0.075, 16, true);
    b.cylinder(Vec3::ZERO, v(0.0, 0.17, 0.0), 0.007, 0.007, 6, true);
    b.cylinder(v(0.0, 0.150, 0.0), v(0.0, 0.156, 0.0), 0.080, 0.080, 16, true);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let d = v(a.cos() * 0.074, 0.0, a.sin() * 0.074);
        b.with(wood(0xa8744c)).cylinder(d + Vec3::Y * 0.052, d + Vec3::Y * 0.150, 0.010, 0.008, 7, true);
        b.with(paint([0xb5493a, 0x4f7f9a][i % 2])).cube(d + Vec3::Y * 0.045, v(0.018, 0.009, 0.011), 0.0);
    }
    b.pop();
    b.with(paint(0xe6c58c));
    b.at(v(1.28, 0.945, 0.24), Quat::from_rotation_x(PI * 0.5));
    b.lathe(&[(0.040, -0.024), (0.070, -0.024), (0.070, 0.024), (0.040, 0.024), (0.040, -0.024)], 18, true);
    b.pop();
    for (x, z, w, h, d, c) in [(0.98f32, 0.20f32, 0.30f32, 0.13f32, 0.24f32, 0xcaa574), (0.60, 0.30, 0.22, 0.09, 0.17, 0xd9b98a)] {
        b.with(paint(c)).cube(v(x, 0.91 + h * 0.5, z), v(w * 0.5, h * 0.5, d * 0.5), 0.003);
        b.with(paint(0x9c7a4f)).cube(v(x, 0.91 + h * 0.5, z), v(w * 0.5 + 0.0012, h * 0.5 + 0.0012, 0.0035), 0.0);
        b.cube(v(x, 0.91 + h * 0.5, z), v(0.0035, h * 0.5 + 0.0012, d * 0.5 + 0.0012), 0.0);
    }
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- Shelves

/// A low shelf with backs of files to both sides. It runs along X, `half` to either side.
fn low_shelf(b: &mut Builder, half: f32, high: f32, deep: f32, both: bool, r: &mut Rng) {
    let m = wood(0xcfa87a);
    b.with(m);
    block(b, (-half - 0.02, half + 0.02), (high - 0.035, high), (-deep, deep), 0.006);
    block(b, (-half, half), (0.06, 0.09), (-deep + 0.01, deep - 0.01), 0.0);
    b.with(paint(0x8f9a9b));
    block(b, (-half + 0.02, half - 0.02), (0.0, 0.06), (-deep + 0.04, deep - 0.04), 0.0);
    let n = (half * 2.0 / 0.86).round().max(1.0) as i32;
    let mid = (high - 0.035 + 0.09) * 0.5;
    b.with(m);
    for i in 0..=n {
        let x = -half + half * 2.0 * i as f32 / n as f32;
        block(b, (x - 0.012, x + 0.012), (0.06, high - 0.035), (-deep + 0.01, deep - 0.01), 0.0);
    }
    block(b, (-half, half), (mid - 0.012, mid + 0.012), (-deep + 0.01, deep - 0.01), 0.0);
    b.with(paint(0xe3d3b4));
    if both {
        block(b, (-half, half), (0.09, high - 0.035), (-0.006, 0.006), 0.0);
    } else {
        block(b, (-half, half), (0.09, high - 0.035), (-deep, -deep + 0.012), 0.0);
    }
    for side in 0..if both { 2 } else { 1 } {
        b.at(Vec3::ZERO, Quat::from_rotation_y(side as f32 * PI));
        for i in 0..n {
            let (x0, x1) = (-half + half * 2.0 * i as f32 / n as f32 + 0.016, -half + half * 2.0 * (i + 1) as f32 / n as f32 - 0.016);
            for y in [0.09, mid + 0.012] {
                binders(b, x0, x1, y, deep - 0.030, if r.chance(0.8) { 0.95 } else { 0.72 }, r);
            }
        }
        b.pop();
    }
}

/// The middle of the floor: twenty years of files, waist high, and what has been put down on them.
pub(super) fn middle() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(303);
    b.at(v(-2.5, 0.0, -1.62), Quat::IDENTITY);
    low_shelf(&mut b, 2.12, 1.0, 0.29, true, &mut r);
    b.pop();
    for (x, k, s, c) in [(-4.30f32, Green::Rubber, 0.62f32, 0xd98c64), (-3.55, Green::Spider, 0.36, 0x7fa9a4), (-0.62, Green::Monstera, 0.66, 0xe9dcc0)] {
        b.at(v(x, 1.0, -1.62), Quat::from_rotation_y(x));
        plant(&mut b, k, s, c, (x * -10.0) as u64);
        b.pop();
    }
    pile(&mut b, v(-2.95, 1.0, -1.60), 11, 1.0, &mut r);
    pile(&mut b, v(-2.62, 1.0, -1.64), 5, 1.0, &mut r);
    // A globe with countries on it that have since changed their minds.
    b.at(v(-1.95, 1.0, -1.62), Quat::from_rotation_y(0.5));
    b.with(wood(0x9c6f49));
    b.lathe(&[(0.0, 0.0), (0.075, 0.0), (0.070, 0.015), (0.016, 0.026), (0.012, 0.060), (0.0, 0.060)], 14, true);
    b.with(gloss(0x8fc0c6));
    cushion(&mut b, v(0.0, 0.195, 0.0), Vec3::splat(0.118), 2.0, 3);
    b.with(paint(0xe3cf9a));
    let mut land = Rng::new(6);
    for _ in 0..13 {
        let d = land.unit3() * v(1.0, 0.7, 1.0);
        let d = d.normalize();
        b.at(v(0.0, 0.195, 0.0) + d * 0.1185, rot_between(Vec3::Z, d));
        spot(&mut b, Vec3::ZERO, land.range(0.018, 0.044), 7);
        b.pop();
    }
    b.with(brass());
    let arc: Vec<Vec3> = (0..=12).map(|i| { let a = -PI * 0.5 + PI * i as f32 / 12.0 + 0.4; v(-0.130 * a.cos(), 0.195 + 0.130 * a.sin(), 0.0) }).collect();
    b.tube(&arc, &[0.005; 13], 5, 1.0, Vec3::Z, true);
    b.pop();
    // Two mugs that belong somewhere else.
    mug(&mut b, v(-1.48, 1.0, -1.48), 0.4, 0xd98c64, None);
    mug(&mut b, v(-1.34, 1.0, -1.58), 2.4, 0x8fbcb2, Some(0x9c7a56));
    archive_box(&mut b, v(-1.12, 1.0, -1.66), 0.0, "ASK DOM");

    // ---- The post: a hole for everybody, and some for nobody.
    b.at(v(5.35, 0.0, 5.85), Quat::from_rotation_y(-PI * 0.5));
    let (w, h, d) = (1.26f32, 1.36f32, 0.17f32);
    b.with(wood(0xcfa87a));
    block(&mut b, (-w, w), (0.0, 0.42), (-d, d), 0.006);
    block(&mut b, (-w, w), (h - 0.03, h), (-d, d), 0.004);
    for i in 0..=6 {
        let x = -w + 0.012 + (w * 2.0 - 0.024) * i as f32 / 6.0;
        block(&mut b, (x - 0.010, x + 0.010), (0.42, h - 0.03), (-d, d), 0.0);
    }
    for k in 1..4 {
        let y = 0.42 + (h - 0.45) * k as f32 / 4.0;
        block(&mut b, (-w, w), (y - 0.009, y + 0.009), (-d, d), 0.0);
    }
    b.with(paint(0xc9a67c));
    block(&mut b, (-w, w), (0.42, h - 0.03), (-d, -d + 0.012), 0.0);
    b.with(paint(0x8fb0ac));
    for i in 0..3 {
        let x = -w + w * 2.0 * (i as f32 + 0.5) / 3.0;
        block(&mut b, (x - 0.38, x + 0.38), (0.05, 0.38), (d, d + 0.014), 0.005);
        b.with(steel(0xb9c2c4)).cube(v(x, 0.31, d + 0.022), v(0.055, 0.008, 0.010), 0.003);
        b.with(paint(0x8fb0ac));
    }
    const HOLES: [&str; 24] = [
        "YOU", "NELL", "DOM", "TAM", "GWEN", "OSMAN", "BEA", "HALVARD", "PELL", "ARDENT", "MAREK", "ROOF",
        "IN", "OUT", "LATE", "LATER", "KEPT", "LOST", "MOSS", "CATS", "CLAIMS", "LEGAL", "NOBODY", "?",
    ];
    for (i, name) in HOLES.iter().enumerate() {
        let (cx, cy) = (-w + w * 2.0 * ((i % 6) as f32 + 0.5) / 6.0, 0.42 + (h - 0.45) * (3.5 - (i / 6) as f32) / 4.0);
        b.with(paint(PAPER));
        card(&mut b, v(cx, cy - 0.114, d + 0.0012), 0.20, 0.034);
        b.with(paint(INK));
        write_at(&mut b, v(cx, cy - 0.114, d + 0.0020), name, 0.022, 0.17);
        // Dom's is empty: he answers everything. The one for the cats is full.
        let n = match *name { "DOM" => 0, "CATS" => 9, "LATER" => 11, "ROOF" => 1, _ => r.below(5) };
        for _ in 0..n {
            let c = [0xf4ecd8, 0xe9d3a0, 0xf4ecd8, 0xd9e2de, 0xf2c9b0][r.below(5)];
            b.with(paint(c));
            b.at(v(cx + r.s() * 0.05, cy - 0.095 + 0.004, r.range(-0.05, 0.02)), Quat::from_rotation_z(r.range(-0.22, 0.22)));
            b.cube(v(0.0, 0.055, 0.0), v(0.0022, 0.055 + 0.012 * r.f(), 0.112), 0.0);
            b.pop();
        }
    }
    b.at(v(-0.75, h, 0.0), Quat::IDENTITY);
    plant(&mut b, Green::Snake, 0.44, 0xe0b45e, 61);
    b.pop();
    // Moss, the captain's: a cake tin that has come back empty, with thanks.
    b.at(v(0.55, h, 0.0), Quat::IDENTITY);
    b.with(gloss(0xd9a0a0)).cylinder(Vec3::ZERO, v(0.0, 0.085, 0.0), 0.135, 0.135, 22, true);
    b.with(gloss(0xe9e0c8)).cylinder(v(0.0, 0.085, 0.0), v(0.0, 0.105, 0.0), 0.140, 0.140, 22, true);
    b.pop();
    // The back of it is cork, for Dom to look at.
    b.at(v(0.0, 0.0, -d - 0.004), Quat::from_rotation_y(PI));
    b.with(paint(0xd3a878));
    card(&mut b, v(0.0, 0.88, 0.0), w * 2.0 - 0.06, 0.84);
    for i in 0..9 {
        let c = [0xffe08a, 0xfaf4e2, 0xa9dccd, 0xffc3a0, 0xfaf4e2][i % 5];
        note(&mut b, v(-1.0 + 0.25 * i as f32, 0.92 + 0.16 * r.s(), 0.002), 0.11 + 0.05 * r.f(), c, &mut r);
    }
    b.pop();
    b.pop();

    // ---- Dom's corner: a shelf one can look over, and law he has read.
    b.at(v(7.55, 0.0, 6.25), Quat::from_rotation_y(-PI * 0.5));
    low_shelf(&mut b, 1.72, 0.95, 0.17, false, &mut r);
    b.pop();
    b.at(v(10.85, 0.0, 3.10), Quat::from_rotation_y(PI));
    low_shelf(&mut b, 1.72, 0.95, 0.17, false, &mut r);
    b.pop();
    for (x, z, k, s, c, seed) in [(7.55f32, 4.85f32, Green::Rubber, 0.60f32, 0xe9dcc0, 71u64), (7.55, 7.70, Green::Spider, 0.36, 0xd98c64, 72), (12.30, 3.10, Green::Snake, 0.48, 0x7fa9a4, 73)] {
        b.at(v(x, 0.95, z), Quat::from_rotation_y(z));
        plant(&mut b, k, s, c, seed);
        b.pop();
    }
    pile(&mut b, v(7.55, 0.95, 5.60), 7, 0.0, &mut r);
    // His coat, grey, on a hanger. Gloves in the pocket: one white, and one one cannot see.
    b.at(v(12.02, 0.0, 7.95), Quat::from_rotation_y(-2.2));
    b.with(wood(0x8a5f40));
    b.cylinder(Vec3::ZERO, v(0.0, 1.82, 0.0), 0.022, 0.018, 10, true);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.4;
        b.tube(&[v(0.0, 0.16, 0.0), v(0.14 * a.cos(), 0.09, 0.14 * a.sin()), v(0.24 * a.cos(), 0.012, 0.24 * a.sin())], &[0.015, 0.014, 0.012], 6, 1.0, Vec3::Y, true);
        b.tube(&[v(0.0, 1.70, 0.0), v(0.09 * a.cos(), 1.69, 0.09 * a.sin()), v(0.13 * a.cos(), 1.77, 0.13 * a.sin())], &[0.011, 0.010, 0.012], 6, 1.0, Vec3::Y, true);
    }
    coat(&mut b);
    b.pop();
    // The jug his coffee comes from. It has never been cold, or good.
    b.at(v(12.70, 0.46, 4.60), Quat::from_rotation_y(-PI * 0.5));
    b.with(paint(DARK).tint(1.1)).cube(v(0.0, 0.020, 0.0), v(0.10, 0.020, 0.12), 0.008);
    b.cube(v(0.0, 0.16, -0.085), v(0.10, 0.14, 0.032), 0.010);
    b.cube(v(0.0, 0.285, 0.0), v(0.10, 0.032, 0.115), 0.010);
    b.with(gloss(0x7a5a45));
    b.lathe(&rounded(&[(0.0, 0.042), (0.068, 0.044), (0.076, 0.090), (0.056, 0.150)], 8), 14, false);
    b.with(gloss(0xcfdedc));
    b.lathe(&[(0.0565, 0.150), (0.050, 0.180), (0.056, 0.200)], 14, false);
    b.with(paint(DARK));
    b.tube(&[v(0.055, 0.185, 0.02), v(0.112, 0.170, 0.04), v(0.105, 0.085, 0.04), v(0.070, 0.075, 0.02)], &[0.008; 4], 6, 1.0, Vec3::Z, true);
    b.pop();
    b.finish()
}
/// A long grey coat that hangs from the origin at the height of a coat stand.
fn coat(b: &mut Builder) {
    let grey = cloth(0x8c969c);
    b.with(grey);
    // From the shoulders down in folds.
    let rings = [(1.66f32, 0.045f32, 0.040f32), (1.62, 0.120, 0.060), (1.54, 0.195, 0.085), (1.30, 0.200, 0.095), (0.95, 0.215, 0.110), (0.55, 0.245, 0.135)];
    let n = 28u32;
    let start = b.mesh.verts.len() as u32;
    let p = |k: usize, i: u32| {
        let (y, rx, rz) = rings[k];
        let a = i as f32 / n as f32 * TAU;
        let fold = 1.0 + 0.085 * (a * 7.0).sin() * smoothstep(1.5, 0.6, y);
        v(a.cos() * rx * fold, y, a.sin() * rz * fold + 0.055)
    };
    for k in 0..rings.len() {
        for i in 0..=n {
            let (q, a, c) = (p(k, i), p(k, i + 1), p(k.max(1) - 1, i));
            let e = if k == 0 { p(1, i) } else { q };
            let up = if k == 0 { q - e } else { c - q };
            let m = up.cross(a - q).normalize_or(Vec3::Z);
            let out = (q - v(0.0, q.y, 0.055)).normalize_or(Vec3::Z);
            b.vert(q, if m.dot(out) < 0.0 { -m } else { m }, Vec2::new(i as f32 * 0.05, q.y));
        }
    }
    for k in 0..rings.len() as u32 - 1 {
        for i in 0..n {
            let a = start + k * (n + 1) + i;
            b.quad_idx(a, a + 1, a + n + 2, a + n + 1);
        }
    }
    b.with(paint(0x5d676c));
    let last = rings.len() - 1;
    for i in 0..n {
        b.tri3(v(0.0, rings[last].0 + 0.02, 0.055), p(last, i + 1), p(last, i));
    }
    for s in [-1.0f32, 1.0] {
        b.with(grey);
        b.tube(&[v(s * 0.155, 1.555, 0.055), v(s * 0.235, 1.42, 0.065), v(s * 0.250, 1.18, 0.080), v(s * 0.240, 0.98, 0.100)], &[0.062, 0.062, 0.055, 0.052], 10, 0.8, Vec3::Z, true);
        b.with(cloth(0x7b868c));
        b.tube(&[v(s * 0.030, 1.655, 0.115), v(s * 0.085, 1.56, 0.155), v(s * 0.030, 1.36, 0.170)], &[0.026, 0.034, 0.010], 6, 0.35, Vec3::Z, true);
    }
    b.with(paint(0x5d676c));
    for y in [1.28f32, 1.12, 0.96] {
        b.cylinder(v(0.035, y, 0.160), v(0.035, y, 0.172), 0.012, 0.012, 8, true);
    }
    // One white glove looks out of the pocket.
    b.with(cloth(0xf7f3ea));
    b.at(v(0.120, 1.045, 0.150), Quat::from_rotation_z(-0.2));
    cushion(b, v(0.0, 0.012, 0.0), v(0.034, 0.030, 0.012), 2.6, 2);
    for i in 0..4 {
        b.cylinder(v(-0.024 + 0.016 * i as f32, 0.030, 0.0), v(-0.027 + 0.018 * i as f32, 0.078 - 0.006 * (i as f32 - 1.5).abs(), 0.004), 0.0078, 0.0066, 6, true);
    }
    b.pop();
}

// ---------------------------------------------------------------- The kitchen

const MUGS: [u32; 11] = [0xd98c64, 0x5f918f, 0xe0b45e, 0xf4ede0, 0xc4665a, 0x8fbcb2, 0x5f8fa8, 0xe9c9a0, 0x9aa66f, 0xd9a0a0, 0x7d8fa0];

pub(super) fn kitchen(lit: &mut Builder) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(45);
    let (x0, x1) = (2.50f32, 5.95f32);
    let back = -Z + 0.02;
    // Tiles behind it, one of them with a boat.
    for i in 0..23 {
        for k in 0..4 {
            let (x, y) = (x0 + 0.15 * (i as f32 + 0.5), 0.94 + 0.15 * (k as f32 + 0.5));
            b.with(gloss(0xf3ecdb).tint(0.97 + 0.05 * r.f()));
            card(&mut b, v(x, y, back), 0.143, 0.143);
            if i == 15 && k == 2 {
                b.with(paint(0x5f8fa8));
                b.tri3(v(x - 0.030, y - 0.010, back + 0.001), v(x + 0.034, y - 0.010, back + 0.001), v(x, y + 0.046, back + 0.001));
                card(&mut b, v(x, y - 0.026, back + 0.001), 0.080, 0.014);
            }
        }
    }
    b.with(paint(0xcfc6b2));
    card(&mut b, v((x0 + x1) * 0.5, 1.24, back - 0.004), x1 - x0, 0.62);
    // Cupboards below, a board on top.
    b.with(paint(0x8fb7b1));
    block(&mut b, (x0, x1), (0.09, 0.87), (-8.95, -8.40), 0.004);
    b.with(paint(0x76898a));
    block(&mut b, (x0 + 0.02, x1 - 0.02), (0.0, 0.09), (-8.95, -8.45), 0.0);
    for i in 0..6 {
        let x = x0 + (x1 - x0) * (i as f32 + 0.5) / 6.0;
        b.with(paint(0x9dc2bb));
        block(&mut b, (x - 0.270, x + 0.270), (0.12, 0.84), (-8.40, -8.385), 0.005);
        b.with(brass()).cube(v(x + if i % 2 == 0 { 0.215 } else { -0.215 }, 0.72, -8.372), v(0.008, 0.050, 0.010), 0.004);
    }
    b.with(wood(0xd2a876));
    block(&mut b, (x0 - 0.03, x1 + 0.02), (0.87, 0.91), (-8.97, -8.34), 0.008);
    grain(&mut b, (x0, x1), (-8.95, -8.37), 0.91, 0xd2a876);
    // The sink, with the mugs of people who meant to do it later.
    b.with(steel(0xc9d2d2));
    b.at(v(3.22, 0.911, -8.66), Quat::IDENTITY);
    b.quad(v(-0.25, 0.0, 0.19), v(0.25, 0.0, 0.19), v(0.25, 0.0, -0.19), v(-0.25, 0.0, -0.19));
    b.with(steel(0x9fabab));
    b.quad(v(-0.21, 0.002, 0.15), v(0.21, 0.002, 0.15), v(0.21, 0.002, -0.15), v(-0.21, 0.002, -0.15));
    b.with(steel(0xc9d2d2));
    b.tube(&[v(0.0, 0.0, -0.215), v(0.0, 0.22, -0.215), v(0.0, 0.285, -0.150), v(0.0, 0.250, -0.080), v(0.0, 0.215, -0.075)], &[0.014, 0.012, 0.012, 0.012, 0.012], 8, 1.0, Vec3::X, true);
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(s * 0.075, 0.0, -0.215), v(s * 0.075, 0.045, -0.215), 0.013, 0.013, 8, true);
        b.with(gloss(if s < 0.0 { 0xd9574a } else { 0x5f8fa8 })).cylinder(v(s * 0.075, 0.045, -0.215), v(s * 0.075, 0.058, -0.215), 0.022, 0.022, 10, true);
        b.with(steel(0xc9d2d2));
    }
    for (x, z, i) in [(-0.10f32, 0.02f32, 0usize), (0.02, -0.06, 4), (0.11, 0.05, 2), (-0.02, 0.08, 9)] {
        b.at(v(x, 0.004, z), Quat::from_rotation_z([0.0f32, 1.2, 0.0, -1.1][i % 4]));
        mug(&mut b, Vec3::ZERO, i as f32, MUGS[i], None);
        b.pop();
    }
    b.pop();
    // A rack for the dry ones. The dry ones stay in the rack.
    b.at(v(3.78, 0.91, -8.66), Quat::IDENTITY);
    b.with(paint(0xe0ddd0));
    for i in 0..8 {
        b.cylinder(v(-0.18 + 0.051 * i as f32, 0.006, -0.15), v(-0.18 + 0.051 * i as f32, 0.10, -0.15), 0.0036, 0.0036, 4, true);
    }
    block(&mut b, (-0.20, 0.20), (0.0, 0.012), (-0.17, 0.17), 0.003);
    for (i, (x, z)) in [(-0.13f32, -0.07f32), (0.0, -0.07), (0.13, -0.07), (-0.07, 0.07), (0.07, 0.07)].into_iter().enumerate() {
        b.at(v(x, 0.107, z), Quat::from_rotation_x(PI));
        mug(&mut b, Vec3::ZERO, i as f32 * 1.3, MUGS[(i * 3 + 1) % 11], None);
        b.pop();
    }
    b.pop();
    // The kettle. It has outlived two managing directors.
    b.at(v(4.72, 0.91, -8.64), Quat::from_rotation_y(0.5));
    b.with(paint(DARK)).cylinder(Vec3::ZERO, v(0.0, 0.016, 0.0), 0.088, 0.088, 18, true);
    b.with(steel(0xd3dada));
    b.lathe(&rounded(&[(0.090, 0.018), (0.104, 0.060), (0.092, 0.135), (0.050, 0.185), (0.030, 0.192)], 12), 20, false);
    b.with(gloss(0xe0503a));
    b.lathe(&[(0.0, 0.225), (0.010, 0.222), (0.013, 0.208), (0.008, 0.198), (0.034, 0.192)], 12, false);
    b.tube(&[v(-0.070, 0.165, 0.0), v(-0.055, 0.245, 0.0), v(0.0, 0.272, 0.0), v(0.050, 0.245, 0.0), v(0.062, 0.170, 0.0)], &[0.009, 0.011, 0.012, 0.011, 0.009], 7, 1.0, Vec3::Z, true);
    b.with(steel(0xd3dada));
    b.tube(&[v(0.085, 0.080, 0.0), v(0.140, 0.115, 0.0), v(0.165, 0.165, 0.0)], &[0.022, 0.015, 0.011], 8, 1.0, Vec3::Z, true);
    b.pop();
    // Coffee for everybody else, in a machine with a face.
    b.at(v(5.36, 0.91, -8.70), Quat::IDENTITY);
    b.with(gloss(0xc4543f)).cube(v(0.0, 0.18, -0.02), v(0.135, 0.18, 0.15), 0.018);
    b.with(paint(0x6f7f82)).cube(v(0.0, 0.125, 0.115), v(0.100, 0.085, 0.030), 0.0);
    b.with(steel(0xc9d2d2)).cube(v(0.0, 0.026, 0.130), v(0.110, 0.010, 0.060), 0.004);
    b.with(paint(0xf4ede0));
    for s in [-1.0f32, 1.0] {
        spot(&mut b, v(s * 0.050, 0.285, 0.1312), 0.021, 14);
        b.with(steel(0x9aa6aa)).cylinder(v(s * 0.030, 0.200, 0.125), v(s * 0.030, 0.180, 0.125), 0.008, 0.006, 7, true);
        b.with(paint(0xf4ede0));
    }
    mug(&mut b, v(0.0, 0.037, 0.130), 0.4, 0xf4ede0, None);
    b.pop();
    // Tea, sugar, something in a jar that says NOT SUGAR.
    for (i, (x, c)) in [(4.10f32, 0xe0b45eu32), (4.24, 0x8fbcb2), (4.38, 0xd98c64)].into_iter().enumerate() {
        let h = 0.15 - 0.012 * i as f32;
        b.with(gloss(c)).cylinder(v(x, 0.91, -8.78), v(x, 0.91 + h, -8.78), 0.058, 0.058, 16, true);
        b.with(wood(0xb98f5f)).cylinder(v(x, 0.91 + h, -8.78), v(x, 0.93 + h, -8.78), 0.055, 0.055, 16, true);
        b.with(paint(PAPER));
        card(&mut b, v(x, 0.975, -8.7215), 0.075, 0.034);
        b.with(paint(INK));
        write_at(&mut b, v(x, 0.975, -8.7208), ["TEA", "SUGAR", "NOT"][i], 0.020, 0.17);
    }
    // Two boards full of mugs, and hooks under them, also full. There are nine people on this floor.
    for (row, y) in [1.58f32, 1.93].into_iter().enumerate() {
        b.with(wood(0xc99e70));
        block(&mut b, (x0, x1 - 0.35), (y - 0.030, y), (-8.98, -8.74), 0.005);
        b.with(brass());
        for x in [x0 + 0.25, (x0 + x1 - 0.35) * 0.5, x1 - 0.60] {
            b.beam(v(x, y - 0.03, -8.76), v(x, y - 0.16, -8.975), 0.014, 0.010, Vec3::Y, 0.0);
        }
        let mut x = x0 + 0.085;
        while x < x1 - 0.42 {
            if r.chance(0.95) {
                let z = -8.86 + 0.015 * r.s();
                mug(&mut b, v(x, y, z), r.f() * TAU, MUGS[r.below(11)], None);
                if r.chance(0.22) {
                    mug(&mut b, v(x + 0.006, y + 0.086, z), r.f() * TAU, MUGS[r.below(11)], None);
                }
            }
            x += 0.118;
        }
        if row == 0 {
            for i in 0..14 {
                let x = x0 + 0.16 + 0.205 * i as f32;
                b.with(brass()).tube(&[v(x, y - 0.03, -8.80), v(x, y - 0.050, -8.80), v(x + 0.010, y - 0.058, -8.80), v(x + 0.016, y - 0.048, -8.80)], &[0.0026; 4], 4, 1.0, Vec3::Z, false);
                b.at(v(x + 0.008, y - 0.054 - 0.062, -8.80), Quat::from_rotation_z(PI * 0.5 + 0.2));
                b.at(v(0.0, -0.050, 0.0), Quat::IDENTITY);
                mug(&mut b, Vec3::ZERO, 0.0, MUGS[(i * 7 + 2) % 11], None);
                b.pop();
                b.pop();
            }
        }
    }
    // The fridge hums in B flat. On its door: a rota, magnets, a drawing by somebody's daughter.
    b.at(v(6.42, 0.0, -8.62), Quat::IDENTITY);
    b.with(gloss(0xf1e6cc));
    block(&mut b, (-0.32, 0.32), (0.05, 1.72), (-0.33, 0.27), 0.050);
    b.with(paint(0x7f8b8c));
    block(&mut b, (-0.29, 0.29), (0.0, 0.06), (-0.30, 0.22), 0.0);
    b.with(paint(0xcfc3a6));
    block(&mut b, (-0.322, 0.322), (1.205, 1.215), (-0.30, 0.272), 0.0);
    b.with(steel(0xc9d2d2));
    for (y0, y1) in [(0.80f32, 1.14f32), (1.28, 1.48)] {
        b.tube(&[v(-0.255, y0, 0.268), v(-0.255, y0 + 0.02, 0.305), v(-0.255, y1 - 0.02, 0.305), v(-0.255, y1, 0.268)], &[0.011; 4], 7, 1.0, Vec3::X, true);
    }
    pinned_note(&mut b, v(0.10, 0.98, 0.2715), 0.23, 0.30, 0xfaf4e2, |b| {
        b.with(paint(INK));
        write_at(b, v(0.0, 0.112, 0.0), "WHOSE", 0.034, 0.17);
        write_at(b, v(0.0, 0.062, 0.0), "IS THIS?", 0.034, 0.17);
        let mut r = Rng::new(3);
        for i in 0..5 {
            scrawl(b, v(-0.085, 0.010 - 0.030 * i as f32, 0.0), 0.17 * r.range(0.4, 1.0), 0.013, &mut r);
        }
    });
    pinned_note(&mut b, v(-0.12, 1.55, 0.2715), 0.20, 0.15, 0xfdfaf0, |b| {
        // A house, a sun, and a cat as big as the house.
        b.with(paint(0xe0803f));
        spot(b, v(0.066, 0.044, 0.0), 0.017, 12);
        b.with(paint(0xc4665a));
        line(b, &[Vec2::new(-0.075, -0.052), Vec2::new(-0.075, 0.002), Vec2::new(-0.045, 0.034), Vec2::new(-0.015, 0.002), Vec2::new(-0.015, -0.052), Vec2::new(-0.075, -0.052)], 0.0022);
        b.with(paint(0x5f6f7d));
        line(b, &[Vec2::new(0.012, -0.052), Vec2::new(0.012, 0.0), Vec2::new(0.020, 0.018), Vec2::new(0.028, 0.004), Vec2::new(0.040, 0.004), Vec2::new(0.048, 0.018), Vec2::new(0.056, 0.0), Vec2::new(0.056, -0.052)], 0.0022);
    });
    for (x, y, c) in [(0.20f32, 1.42f32, 0xe0503au32), (0.24, 1.30, 0xffb648), (-0.05, 1.33, 0x5f918f), (0.23, 0.72, 0x5f8fa8), (-0.08, 0.76, 0xe0503a)] {
        b.with(gloss(c));
        b.cylinder(v(x, y, 0.270), v(x, y, 0.280), 0.015, 0.013, 10, true);
    }
    // On top: a radio, and a basket.
    b.with(wood(0xa8764e)).cube(v(0.06, 1.81, -0.05), v(0.17, 0.085, 0.075), 0.014);
    b.with(paint(0xe6d3a8));
    card(&mut b, v(0.00, 1.81, 0.0256), 0.18, 0.12);
    b.with(brass());
    spot(&mut b, v(0.165, 1.84, 0.0256), 0.017, 12);
    spot(&mut b, v(0.165, 1.785, 0.0256), 0.017, 12);
    b.pop();

    // ---- The board everybody reads while the water boils.
    b.at(v(1.88, 1.66, -Z + 0.02), Quat::IDENTITY);
    b.with(wood(0xb98f5f)).cube(Vec3::ZERO, v(0.53, 0.42, 0.014), 0.006);
    b.with(paint(0xd3a878));
    card(&mut b, v(0.0, 0.0, 0.0146), 1.00, 0.78);
    b.at(v(0.0, 0.0, 0.0160), Quat::IDENTITY);
    pinned_note(&mut b, v(-0.27, 0.10, 0.0), 0.36, 0.48, 0xfff1d0, |b| {
        // The raffle that nobody entered.
        b.with(paint(0x5f918f));
        card(b, v(0.0, 0.178, 0.0), 0.35, 0.095);
        b.with(paint(0xfff1d0));
        write_at(b, v(0.0, 0.178, 0.0008), "WELLNESS", 0.050, 0.18);
        b.with(paint(0xc4543f));
        write_at(b, v(0.0, 0.092, 0.0), "RAFFLE", 0.066, 0.19);
        // First prize: something to put over one's eyes.
        b.with(paint(0x55666e));
        b.at(v(0.0, -0.022, 0.0), Quat::IDENTITY);
        line(b, &[Vec2::new(-0.070, 0.0), Vec2::new(0.070, 0.0)], 0.032);
        b.with(paint(0x8fdcf0));
        b.at(v(0.0, 0.0, 0.0008), Quat::IDENTITY);
        line(b, &[Vec2::new(-0.056, 0.004), Vec2::new(0.056, 0.004)], 0.014);
        b.pop();
        b.with(paint(0x8a7f70));
        line(b, &[Vec2::new(-0.095, 0.004), Vec2::new(-0.125, 0.020)], 0.008);
        line(b, &[Vec2::new(0.095, 0.004), Vec2::new(0.125, 0.020)], 0.008);
        b.pop();
        b.with(paint(INK));
        write_at(b, v(0.0, -0.105, 0.0), "1ST PRIZE", 0.030, 0.16);
        write_at(b, v(0.0, -0.155, 0.0), "A VISOR", 0.040, 0.18);
        b.with(paint(0x8b929a));
        write_at(b, v(0.0, -0.205, 0.0), "TICKETS SOLD: 0", 0.020, 0.15);
    });
    pinned_note(&mut b, v(0.11, 0.17, 0.0), 0.27, 0.32, 0xfaf4e2, |b| {
        b.with(paint(0x4f7f7e));
        write_at(b, v(0.0, 0.118, 0.0), "KETTLE ROTA", 0.026, 0.17);
        for i in 0..5 {
            b.with(paint(0xc9cfc6));
            card(b, v(0.0, 0.078 - 0.050 * i as f32, 0.0), 0.23, 0.0015);
            b.with(paint(INK));
            write_at(b, v(-0.055, 0.056 - 0.050 * i as f32, 0.0), ["DOM", "DOM", "DOM", "NELL", "DOM"][i], 0.022, 0.16);
        }
    });
    let mut q = Rng::new(17);
    for (x, y, s, c) in [(0.36f32, 0.24f32, 0.13f32, 0xffe08au32), (0.39, 0.06, 0.12, 0xa9dccd), (0.10, -0.14, 0.13, 0xffc3a0), (-0.02, -0.28, 0.11, 0xffe08a), (0.27, -0.25, 0.14, 0xfaf4e2), (-0.24, -0.27, 0.14, 0xa9dccd), (-0.42, -0.26, 0.11, 0xffe08a)] {
        note(&mut b, v(x, y, 0.001), s, c, &mut q);
    }
    note_with(&mut b, v(0.40, -0.13, 0.002), 0.13, 0xffc3a0, &["LOST:", "ONE GLOVE", "BLACK"]);
    b.pop();
    b.pop();

    // ---- The poster. It is the only thing on the floor that comes from the other half of the day.
    let f = Face::new(v(MEET.0 - 0.05, 0.0, -7.22), Vec3::NEG_X);
    f.pen(&mut b, 0.0, 1.62, 0.004);
    poster(&mut b, 0.92, 1.34);
    b.pop();

    // ---- A round table, two chairs, a bowl with one apple too few.
    b.at(v(4.20, 0.0, -5.75), Quat::IDENTITY);
    b.with(steel(0x9aa6aa));
    b.lathe(&[(0.0, 0.0), (0.21, 0.0), (0.20, 0.018), (0.035, 0.040), (0.030, 0.70), (0.10, 0.712), (0.0, 0.712)], 20, true);
    b.with(gloss(0xf1e6cc)).cylinder(v(0.0, 0.712, 0.0), v(0.0, 0.738, 0.0), 0.44, 0.44, 32, true);
    b.with(brass()).cylinder(v(0.0, 0.716, 0.0), v(0.0, 0.734, 0.0), 0.4435, 0.4435, 32, false);
    b.at(v(0.05, 0.738, -0.10), Quat::IDENTITY);
    b.with(gloss(0x5f918f));
    b.lathe(&rounded(&[(0.0, 0.0), (0.050, 0.0), (0.120, 0.050), (0.138, 0.080)], 8), 20, false);
    b.lathe(&rounded(&[(0.136, 0.080), (0.115, 0.052), (0.0, 0.012)], 6), 20, false);
    for (i, (x, z)) in [(-0.045f32, 0.02f32), (0.040, 0.035), (0.010, -0.050)].into_iter().enumerate() {
        b.with(gloss([0xd9574a, 0xe0b45e, 0x9cba5c][i]));
        cushion(&mut b, v(x, 0.070, z), v(0.040, 0.037, 0.040), 2.0, 2);
        b.with(paint(0x7a5a3c)).cylinder(v(x, 0.104, z), v(x + 0.004, 0.120, z), 0.0025, 0.002, 4, true);
    }
    b.pop();
    // Yesterday's paper. BRIDGE STILL WHITE.
    b.at(v(-0.17, 0.739, 0.17), Quat::from_rotation_y(0.4));
    b.with(paint(0xe9e5d8)).cube(v(0.0, 0.004, 0.0), v(0.14, 0.004, 0.10), 0.0);
    b.at(v(0.0, 0.0085, 0.0), Quat::from_rotation_x(-PI * 0.5));
    b.with(paint(INK));
    write_at(&mut b, v(0.0, 0.068, 0.0), "BRIDGE STILL WHITE", 0.020, 0.18);
    print(&mut b, v(-0.070, -0.020, 0.0), 0.115, 0.125, 9, 0x9aa0a0);
    print(&mut b, v(0.070, -0.052, 0.0), 0.115, 0.060, 5, 0x9aa0a0);
    b.with(paint(0x8fa5ac));
    card(&mut b, v(0.070, 0.014, 0.0), 0.110, 0.060);
    b.pop();
    b.pop();
    mug(&mut b, v(0.20, 0.739, 0.18), 1.2, 0xe0b45e, Some(0x9c6b46));
    b.pop();
    for (x, yaw) in [(3.55f32, -PI * 0.5), (4.85, PI * 0.5)] {
        b.at(v(x, 0.0, -5.75), Quat::from_rotation_y(yaw));
        plain_chair(&mut b, 0xe59a5c);
        b.pop();
    }
    // Water for people who have been told to drink more of it.
    b.at(v(1.62, 0.0, -5.15), Quat::from_rotation_y(PI * 0.5));
    b.with(paint(0xe9e2d2)).cube(v(0.0, 0.48, 0.0), v(0.155, 0.48, 0.155), 0.014);
    b.with(paint(0x8f9c9e)).cube(v(0.0, 0.72, 0.150), v(0.105, 0.090, 0.012), 0.0);
    for (x, c) in [(-0.045f32, 0x5f8fa8u32), (0.045, 0xd9574a)] {
        b.with(paint(c)).cube(v(x, 0.775, 0.172), v(0.014, 0.018, 0.016), 0.004);
    }
    b.with(gloss(0xa9d6e0));
    b.at(v(0.0, 0.96, 0.0), Quat::IDENTITY);
    b.lathe(&rounded(&[(0.045, 0.0), (0.130, 0.060), (0.135, 0.18), (0.135, 0.31), (0.110, 0.355), (0.0, 0.360)], 14), 18, false);
    b.with(gloss(0xcfeaf0));
    b.lathe(&[(0.1365, 0.13), (0.1385, 0.14), (0.1385, 0.155), (0.1365, 0.165)], 18, true);
    b.lathe(&[(0.1365, 0.23), (0.1385, 0.24), (0.1385, 0.255), (0.1365, 0.265)], 18, true);
    b.pop();
    b.pop();
    // It warms things up. Its clock has said midnight since the last power cut.
    b.at(v(2.80, 0.91, -8.70), Quat::IDENTITY);
    b.with(gloss(0xe9e2d2)).cube(v(0.0, 0.135, 0.0), v(0.225, 0.135, 0.170), 0.012);
    b.with(gloss(0x6f8086)).cube(v(-0.055, 0.135, 0.170), v(0.150, 0.100, 0.004), 0.004);
    b.with(paint(0x55666e)).cube(v(0.160, 0.215, 0.171), v(0.045, 0.018, 0.002), 0.0);
    for i in 0..6 {
        b.with(paint(0xcfc8b8)).cube(v(0.138 + 0.044 * (i % 2) as f32, 0.165 - 0.040 * (i / 2) as f32, 0.172), v(0.015, 0.012, 0.003), 0.003);
    }
    lit.push(b.xf);
    lit.with(Mat::glow(0x9ff0c0, 1.2));
    write_at(lit, v(0.160, 0.215, 0.1745), "0:00", 0.022, 0.16);
    lit.pop();
    b.pop();
    b.finish()
}

/// Something held by a magnet or a pin, on the local XY plane.
fn pinned_note(b: &mut Builder, at: Vec3, w: f32, h: f32, c: u32, f: impl FnOnce(&mut Builder)) {
    b.at(at, Quat::IDENTITY);
    b.with(paint(c));
    card(b, Vec3::ZERO, w, h);
    b.at(v(0.0, 0.0, 0.0010), Quat::IDENTITY);
    f(b);
    b.pop();
    b.with(gloss(0xe0503a));
    b.cylinder(v(0.0, h * 0.5 - 0.014, 0.0), v(0.0, h * 0.5 - 0.014, 0.009), 0.009, 0.007, 8, true);
    b.pop();
}

/// BREACH: a road of lamps under a sky with a crack in it, and somebody very small at its beginning.
/// On the local XY plane, the middle at the origin.
pub(super) fn poster(b: &mut Builder, w: f32, h: f32) {
    let q = |x: f32, y: f32| Vec2::new(x * w, y * h);
    let p = |x: f32, y: f32, z: f32| v(x * w, y * h, z);
    b.with(paint(0xf4ede0));
    card(b, Vec3::ZERO, w + 0.03, h + 0.03);
    // The sky, from indigo to a last line of ember over the land.
    let sky = [(0.5f32, 0x1d2148u32), (0.25, 0x2b2f66), (0.02, 0x4b4a86), (-0.12, 0x8a5f8c), (-0.19, 0xe0896a)];
    for s in sky.windows(2) {
        b.with(paint(s[0].1));
        let (a, c) = (b.vert(p(-0.5, s[0].0, 0.0012), Vec3::Z, Vec2::ZERO), b.vert(p(0.5, s[0].0, 0.0012), Vec3::Z, Vec2::ZERO));
        b.with(paint(s[1].1));
        let (d, e) = (b.vert(p(-0.5, s[1].0, 0.0012), Vec3::Z, Vec2::ZERO), b.vert(p(0.5, s[1].0, 0.0012), Vec3::Z, Vec2::ZERO));
        b.quad_idx(d, e, c, a);
    }
    let mut r = Rng::new(60);
    b.with(paint(0xf4ede0));
    for _ in 0..34 {
        let (x, y) = (r.range(-0.47, 0.47), r.range(0.06, 0.47));
        card(b, p(x, y, 0.0016), 0.0042, 0.0042);
    }
    // The crack: another sky behind it.
    const CRACK: [(f32, f32, f32); 9] = [(0.30, 0.50, 0.040), (0.21, 0.42, 0.058), (0.27, 0.34, 0.050), (0.14, 0.26, 0.074), (0.20, 0.17, 0.056), (0.08, 0.09, 0.050), (0.12, 0.02, 0.032), (0.05, -0.05, 0.018), (0.06, -0.10, 0.0)];
    for (grow, z, c0, c1) in [(1.7f32, 0.0020f32, 0x6a6fc8u32, 0x5b55a8u32), (1.0, 0.0024, 0x7fe6ff, 0xa88cff), (0.42, 0.0028, 0xf2fdff, 0xd9ccff)] {
        for (i, s) in CRACK.windows(2).enumerate() {
            let t = i as f32 / 8.0;
            let mix = |t: f32| Mat { color: hex(c0).lerp(hex(c1), t), ..paint(0) };
            b.with(mix(t));
            let (a, c) = (b.vert(p(s[0].0 - s[0].2 * grow, s[0].1, z), Vec3::Z, Vec2::ZERO), b.vert(p(s[0].0 + s[0].2 * grow, s[0].1, z), Vec3::Z, Vec2::ZERO));
            b.with(mix(t + 0.125));
            let (d, e) = (b.vert(p(s[1].0 - s[1].2 * grow, s[1].1, z), Vec3::Z, Vec2::ZERO), b.vert(p(s[1].0 + s[1].2 * grow, s[1].1, z), Vec3::Z, Vec2::ZERO));
            b.quad_idx(d, e, c, a);
        }
    }
    // The land, and the road that runs to a point.
    b.with(paint(0x262a4e));
    b.quad(p(-0.5, -0.5, 0.0030), p(0.5, -0.5, 0.0030), p(0.5, -0.19, 0.0030), p(-0.5, -0.19, 0.0030));
    b.with(paint(0x4a4470));
    b.tri3(p(-0.42, -0.5, 0.0034), p(0.30, -0.5, 0.0034), p(0.06, -0.19, 0.0034));
    // Lamps on both sides, each with its light on the ground, smaller and smaller.
    for i in 0..7 {
        let t = 1.0 - 0.72f32.powi(i);
        for (x0, s) in [(-0.40f32, -1.0f32), (0.34, 1.0)] {
            let (x, y) = (lerp(x0, 0.06 + 0.008 * s, t), lerp(-0.40, -0.19, t));
            let k = 1.0 - t;
            b.with(paint(0xb0785a));
            b.at(p(x, y, 0.0038), Quat::IDENTITY);
            b.push(glam::Mat4::from_scale(v(1.0, 0.26, 1.0)));
            spot(b, Vec3::ZERO, 0.085 * k + 0.004, 16);
            b.pop();
            b.pop();
            b.with(paint(0x15172c));
            card(b, p(x, y + 0.075 * k, 0.0042), 0.010 * k + 0.0014, 0.150 * k * h);
            b.with(paint(0xffb648));
            spot(b, p(x, y + 0.160 * k, 0.0046), 0.024 * k + 0.0022, 12);
            b.with(paint(0xfff2cf));
            spot(b, p(x, y + 0.160 * k, 0.0050), 0.012 * k + 0.0012, 10);
        }
    }
    // Far down the road, with a pole and a wide hat, he who cannot be relieved.
    b.with(paint(0x15172c));
    b.at(p(0.055, -0.155, 0.0050), Quat::IDENTITY);
    b.tri3(v(-0.030, -0.052, 0.0), v(0.030, -0.052, 0.0), v(0.0, 0.050, 0.0));
    card(b, v(0.0, 0.050, 0.0), 0.058, 0.007);
    card(b, v(0.0, 0.062, 0.0), 0.026, 0.020);
    line(b, &[Vec2::new(0.034, -0.054), Vec2::new(0.040, 0.105)], 0.0022);
    b.with(paint(0xffb648));
    spot(b, v(0.040, 0.112, 0.0004), 0.0075, 8);
    b.pop();
    // And you.
    b.with(paint(0xf4ede0));
    b.at(p(-0.06, -0.415, 0.0054), Quat::IDENTITY);
    b.tri3(v(-0.020, -0.045, 0.0), v(0.020, -0.045, 0.0), v(0.0, 0.026, 0.0));
    spot(b, v(0.0, 0.030, 0.0), 0.013, 10);
    b.pop();
    // The word, with the crack through the middle of it.
    b.with(paint(0xf4ede0));
    b.at(p(-0.005, 0.375, 0.0056), Quat::IDENTITY);
    write(b, "BREACH", w * 0.235, 0.24, 0.0);
    b.pop();
    b.with(paint(0x7fe6ff));
    b.at(v(0.0, 0.0, 0.0062), Quat::IDENTITY);
    line(b, &[q(0.050, 0.475), q(0.020, 0.420), q(0.040, 0.385), q(-0.005, 0.335), q(0.012, 0.285)], 0.0048);
    b.pop();
    b.with(paint(RED));
    write_at(b, p(0.0, -0.462, 0.0058), "0 OF 6", w * 0.052, 0.17);
}

// ---------------------------------------------------------------- The meeting room

pub(super) fn meeting(lit: &mut Builder) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(9);
    // The table: long, oval at the ends, with one burn from the time when people smoked at each other.
    let c = v(10.0, 0.0, -5.60);
    let (hw, hl) = (0.62f32, 1.52f32);
    b.at(c, Quat::IDENTITY);
    let outline: Vec<Vec2> = (0..48).map(|i| { let a = i as f32 / 48.0 * TAU; let (s, k) = a.sin_cos(); Vec2::new(k.signum() * k.abs().powf(0.42) * hw, s.signum() * s.abs().powf(0.42) * hl) }).collect();
    b.at(v(0.0, 0.74, 0.0), Quat::from_rotation_x(PI * 0.5));
    b.with(wood(0xc4946a));
    b.prism(&outline, 0.0, 0.036);
    b.pop();
    grain(&mut b, (-hw * 0.88, hw * 0.88), (-hl * 0.92, hl * 0.92), 0.74, 0xc4946a);
    b.with(paint(0x8f9c9e));
    for z in [-0.95f32, 0.95] {
        b.at(v(0.0, 0.0, z), Quat::IDENTITY);
        b.lathe(&[(0.0, 0.0), (0.25, 0.0), (0.24, 0.022), (0.055, 0.050), (0.048, 0.66), (0.17, 0.704), (0.0, 0.704)], 20, true);
        b.pop();
    }
    // A telephone like a starfish, papers at every place, water, glasses.
    b.at(v(0.0, 0.741, 0.10), Quat::IDENTITY);
    b.with(paint(DARK).tint(1.15));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.52;
        b.tube(&[Vec3::ZERO + Vec3::Y * 0.016, v(a.cos() * 0.10, 0.013, a.sin() * 0.10), v(a.cos() * 0.150, 0.010, a.sin() * 0.150)], &[0.046, 0.032, 0.014], 8, 0.55, Vec3::Y, true);
    }
    b.with(paint(0x9fc4b4)).cube(v(0.0, 0.040, 0.0), v(0.030, 0.004, 0.020), 0.003);
    b.pop();
    for (x, z, yaw) in [(-0.36f32, 0.95f32, PI * 0.5), (-0.36, 0.0, PI * 0.5), (-0.36, -0.95, PI * 0.5), (0.36, 0.95, -PI * 0.5), (0.36, 0.0, -PI * 0.5), (0.36, -0.95, -PI * 0.5), (0.0, 1.22, 0.0)] {
        sheet(&mut b, v(x, 0.7415, z), yaw + r.s() * 0.05, 0.21, 0.297, 0xfaf6ea, 8);
        b.with(paint(0xe0b45e));
        b.at(v(x, 0.7460, z) + Quat::from_rotation_y(yaw) * v(0.150, 0.0, 0.02), Quat::from_rotation_y(yaw + 0.1));
        b.cylinder(v(0.0, 0.0, -0.08), v(0.0, 0.0, 0.08), 0.0042, 0.0042, 5, true);
        b.pop();
    }
    b.at(v(0.0, 0.741, -0.42), Quat::IDENTITY);
    b.with(gloss(0xb9dce0));
    b.lathe(&rounded(&[(0.0, 0.0), (0.052, 0.002), (0.058, 0.070), (0.040, 0.165), (0.052, 0.215)], 12), 16, false);
    b.pop();
    for (x, z) in [(-0.10f32, -0.52f32), (0.11, -0.46), (0.07, -0.60)] {
        b.with(gloss(0xcfe6e6));
        b.at(v(x, 0.741, z), Quat::IDENTITY);
        b.lathe(&[(0.0, 0.0), (0.026, 0.0), (0.032, 0.092), (0.029, 0.092), (0.024, 0.006), (0.0, 0.006)], 12, true);
        b.pop();
    }
    b.pop();
    // Seven chairs. One of them belongs to nobody, and is always the last to be taken.
    for (x, z, yaw, c) in [
        (10.0f32, -3.78f32, 0.0f32, 0x5f918fu32), (9.06, -4.65, -PI * 0.5, 0x7fa9a4), (9.06, -5.60, -PI * 0.5, 0x7fa9a4), (9.06, -6.55, -PI * 0.5, 0x7fa9a4),
        (10.94, -4.65, PI * 0.5, 0x7fa9a4), (10.94, -5.60, PI * 0.5, 0x7fa9a4), (10.94, -6.55, PI * 0.5, 0xe0a050),
    ] {
        b.at(v(x, 0.0, z), Quat::from_rotation_y(yaw));
        swivel(&mut b, c);
        b.pop();
    }
    // The screen on the north wall, and what Gwen has prepared.
    b.at(v(10.0, 1.62, -Z + 0.03), Quat::IDENTITY);
    b.with(paint(0x5d6b72)).cube(v(0.0, 0.0, 0.0), v(1.03, 0.61, 0.030), 0.010);
    b.with(gloss(0x6b7d84));
    card(&mut b, v(0.0, 0.0, 0.0306), 1.96, 1.12);
    lit.push(b.xf);
    lit.at(v(0.0, 0.0, 0.0320), Quat::IDENTITY);
    slide(lit);
    lit.pop();
    lit.pop();
    b.pop();
    // The pointer lies on the ledge under it, and next to it the clicker, which has no batteries.
    b.with(wood(0xc99e70));
    block(&mut b, (9.2, 10.8), (0.915, 0.935), (-Z, -Z + 0.10), 0.003);
    b.with(wood(0xb98f5f)).cylinder(v(9.45, 0.944, -8.945), v(10.30, 0.944, -8.945), 0.008, 0.005, 7, true);
    b.with(paint(RED)).cylinder(v(10.30, 0.944, -8.945), v(10.33, 0.944, -8.945), 0.0065, 0.004, 7, true);
    // Paper on an easel, with last week on it.
    b.at(v(12.30, 0.0, -8.15), Quat::from_rotation_y(-0.55));
    b.with(wood(0xc9a06a));
    for x in [-1.0f32, 1.0] {
        b.beam(v(x * 0.34, 0.0, 0.12), v(x * 0.22, 1.86, -0.03), 0.030, 0.020, Vec3::Z, 0.003);
    }
    b.beam(v(0.0, 0.0, -0.46), v(0.0, 1.80, -0.05), 0.030, 0.020, Vec3::Z, 0.003);
    b.at(v(0.0, 1.30, 0.035), Quat::from_rotation_x(-0.08));
    b.with(paint(0xe6dcc6)).cube(Vec3::ZERO, v(0.36, 0.49, 0.008), 0.0);
    b.with(paint(0xfdfaf0));
    card(&mut b, v(0.0, 0.0, 0.009), 0.68, 0.94);
    b.at(v(0.0, 0.0, 0.0100), Quat::IDENTITY);
    b.with(paint(0x5f8fa8));
    write_at(&mut b, v(0.0, 0.36, 0.0), "WE NOD", 0.090, 0.17);
    b.with(paint(INK));
    line(&mut b, &[Vec2::new(-0.27, 0.20), Vec2::new(-0.27, -0.33), Vec2::new(0.28, -0.33)], 0.004);
    b.with(paint(0xc4543f));
    line(&mut b, &[Vec2::new(-0.27, -0.28), Vec2::new(-0.14, -0.20), Vec2::new(-0.04, -0.22), Vec2::new(0.08, -0.05), Vec2::new(0.18, 0.02), Vec2::new(0.27, 0.19)], 0.008);
    b.at(v(0.215, 0.235, 0.0), Quat::IDENTITY);
    star(&mut b, 0.042, 0xeab13c);
    b.pop();
    b.pop();
    b.pop();
    b.pop();
    // Along the solid wall: a sideboard, biscuits for the third hour, a clock that is an hour ahead.
    b.at(v(MEET.0 + 0.32, 0.0, -7.20), Quat::from_rotation_y(PI * 0.5));
    b.with(wood(0xb98a60));
    block(&mut b, (-0.95, 0.95), (0.12, 0.74), (-0.24, 0.20), 0.008);
    b.with(paint(DARK));
    for x in [-0.85f32, 0.85] {
        block(&mut b, (x - 0.02, x + 0.02), (0.0, 0.12), (-0.18, 0.14), 0.0);
    }
    for i in 0..4 {
        let x = -0.70 + 0.467 * i as f32;
        b.with(wood(0xc79a70));
        block(&mut b, (x - 0.222, x + 0.222), (0.15, 0.71), (0.20, 0.212), 0.004);
        b.with(brass()).cube(v(x + if i % 2 == 0 { 0.17 } else { -0.17 }, 0.55, 0.220), v(0.006, 0.040, 0.009), 0.003);
    }
    b.with(gloss(0xf4ede0)).cylinder(v(-0.45, 0.74, 0.0), v(-0.45, 0.752, 0.0), 0.130, 0.135, 22, true);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let q = v(-0.45 + a.cos() * 0.030 * (i as f32).sqrt(), 0.756 + 0.004 * (i % 3) as f32, a.sin() * 0.030 * (i as f32).sqrt());
        b.with(paint([0xd9a565, 0xc08a50, 0x8a5a3c][i % 3])).cylinder(q, q + Vec3::Y * 0.010, 0.027, 0.027, 10, true);
    }
    for i in 0..6 {
        mug(&mut b, v(0.10 + 0.105 * (i % 3) as f32, 0.74, -0.06 + 0.11 * (i / 3) as f32), 0.6, 0xf4ede0, None);
    }
    b.at(v(0.72, 0.74, 0.0), Quat::IDENTITY);
    plant(&mut b, Green::Rubber, 0.52, 0x7fa9a4, 91);
    b.pop();
    b.pop();
    let m = Face::new(v(MEET.0 + 0.05, 0.0, -7.20), Vec3::X);
    m.pen(&mut b, 0.0, 1.66, 0.0);
    b.with(wood(0xb98f5f)).cube(v(0.0, 0.0, 0.010), v(0.88, 0.46, 0.010), 0.004);
    b.with(paint(0xfbf8ee));
    card(&mut b, v(0.0, 0.0, 0.0206), 1.72, 0.88);
    // What is left of the last idea, and the circle round it.
    b.at(v(0.0, 0.0, 0.0214), Quat::IDENTITY);
    b.with(paint(0x5f918f));
    write_at(&mut b, v(-0.42, 0.29, 0.0), "WHAT IF WE", 0.080, 0.15);
    write_at(&mut b, v(-0.42, 0.16, 0.0), "ASKED THEM?", 0.080, 0.15);
    b.with(paint(0xc4543f));
    let ring: Vec<Vec2> = (0..=36).map(|i| { let a = i as f32 / 36.0 * TAU * 1.04; Vec2::new(-0.42 + 0.40 * a.cos(), 0.225 + 0.175 * a.sin()) }).collect();
    line(&mut b, &ring, 0.005);
    b.with(paint(INK));
    for (x, y) in [(0.35f32, 0.24f32), (0.66, 0.24), (0.35, -0.04), (0.66, -0.04)] {
        line(&mut b, &[Vec2::new(x - 0.11, y - 0.07), Vec2::new(x + 0.11, y - 0.07), Vec2::new(x + 0.11, y + 0.07), Vec2::new(x - 0.11, y + 0.07), Vec2::new(x - 0.11, y - 0.07)], 0.003);
    }
    line(&mut b, &[Vec2::new(0.46, 0.24), Vec2::new(0.55, 0.24)], 0.003);
    line(&mut b, &[Vec2::new(0.35, 0.17), Vec2::new(0.35, 0.03)], 0.003);
    line(&mut b, &[Vec2::new(0.66, 0.17), Vec2::new(0.66, 0.03)], 0.003);
    let mut q = Rng::new(81);
    for i in 0..4 {
        scrawl(&mut b, v(-0.78, -0.06 - 0.075 * i as f32, 0.0), 0.75 * q.range(0.5, 1.0), 0.026, &mut q);
    }
    b.pop();
    b.pop();
    b.finish()
}
/// What Gwen shows: bars that go up, a line that goes up, and a date. On the local XY plane,
/// 1.92 x 1.08.
fn slide(b: &mut Builder) {
    b.with(Mat::glow(0xeaf0e8, 0.72));
    card(b, Vec3::ZERO, 1.92, 1.08);
    b.with(Mat::glow(0x5f918f, 0.62));
    card(b, v(0.0, 0.44, 0.0012), 1.92, 0.20);
    b.with(Mat::glow(0xf4f6ee, 0.80));
    write_at(b, v(0.0, 0.44, 0.0024), "QUARTER END", 0.115, 0.18);
    for i in 0..8 {
        let h = 0.12 + 0.065 * i as f32;
        b.with(Mat::glow([0x7fb5af, 0xe8b866][(i == 7) as usize], 0.75));
        card(b, v(-0.76 + 0.155 * i as f32, -0.42 + h * 0.5, 0.0012), 0.105, h);
    }
    b.with(Mat::glow(0x55707a, 0.5));
    card(b, v(-0.22, -0.425, 0.0014), 1.28, 0.010);
    b.with(Mat::glow(0xd9583e, 0.85));
    b.at(v(0.0, 0.0, 0.0024), Quat::IDENTITY);
    line(b, &[Vec2::new(-0.78, -0.24), Vec2::new(-0.45, -0.16), Vec2::new(-0.14, -0.10), Vec2::new(0.16, 0.05), Vec2::new(0.40, 0.24)], 0.010);
    b.pop();
    b.with(Mat::glow(0x46606a, 0.5));
    write_at(b, v(0.68, 0.10, 0.0016), "FRIDAY", 0.085, 0.17);
    write_at(b, v(0.68, -0.05, 0.0016), "18:00", 0.110, 0.18);
}

// ---------------------------------------------------------------- The cupboard

/// Shelves up to the ceiling on three sides, and room for one person, or two who like each other.
pub(super) fn cupboard(lit: &mut Builder) -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(64);
    let (cx, cz) = CUPBOARD;
    let mid = (LOBBY + cx) * 0.5;
    let zmid = (cz - Z) * 0.5;
    let names = ["CLIPS", "A4", "RED INK", "STAMPS", "FORMS B", "PENS", "TAPE", "A5", "STRING", "FORMS C", "LABELS", "GLUE", "RULERS", "BLOTTERS", "A4", "SEALS"];
    let mut n = 0;
    let mut wall = |b: &mut Builder, at: Vec3, yaw: f32, half: f32| {
        b.at(at, Quat::from_rotation_y(yaw));
        b.with(wood(0xc9a57c));
        for x in [-half, half] {
            block(b, (x - 0.014, x + 0.014), (0.0, 2.75), (0.0, 0.32), 0.0);
        }
        for k in 0..6 {
            let y = 0.12 + 0.44 * k as f32;
            b.with(wood(0xc9a57c));
            block(b, (-half, half), (y - 0.022, y), (0.0, 0.32), 0.0);
            let mut x = -half + 0.04;
            while x < half - 0.18 {
                let w = r.range(0.17, 0.34).min(half - 0.02 - x);
                let h = r.range(0.14, 0.32);
                match r.below(8) {
                    0 => {
                        for q in 0..5 {
                            ream(b, v(x + 0.11, y + 0.052 * q as f32, 0.17), 0.02 * r.s());
                        }
                        x += 0.24;
                        continue;
                    }
                    1 => {
                        // Rolls of something that is always the wrong width.
                        for q in 0..3 {
                            b.with(paint([0xe6c58c, 0xb5493a, 0x5f8fa8][q]));
                            let at = v(x + 0.045 + 0.075 * q as f32, y, 0.20);
                            b.cylinder(at, at + Vec3::Y * r.range(0.12, 0.26), 0.032, 0.032, 10, true);
                        }
                        x += 0.26;
                        continue;
                    }
                    _ => {}
                }
                let c = [0xcaa574, 0xd9b98a, 0x8fb0ac, 0xe9dcc0, 0xc98f77, 0xa9b4b2][r.below(6)];
                b.with(paint(c)).cube(v(x + w * 0.5, y + h * 0.5, 0.165), v(w * 0.5 - 0.006, h * 0.5, 0.135), 0.003);
                b.with(paint(c).tint(1.1)).cube(v(x + w * 0.5, y + h - 0.02, 0.165), v(w * 0.5 - 0.002, 0.022, 0.139), 0.002);
                b.with(paint(PAPER));
                card(b, v(x + w * 0.5, y + h * 0.42, 0.302), (w - 0.05).min(0.20), 0.055);
                b.with(paint(INK));
                let name = names[n % names.len()];
                n += 1;
                write_at(b, v(x + w * 0.5, y + h * 0.42, 0.303), name, (0.030f32).min((w - 0.07) / long(name)), 0.17);
                x += w + 0.008;
            }
        }
        b.pop();
    };
    wall(&mut b, v(mid, 0.0, -Z), 0.0, 1.18);
    wall(&mut b, v(LOBBY + 0.05, 0.0, zmid - 0.25), PI * 0.5, 0.92);
    wall(&mut b, v(cx - 0.05, 0.0, zmid - 0.05), -PI * 0.5, 0.86);
    // A stool to stand on, or to sit on when it all gets too much.
    b.at(v(-6.95, 0.0, -6.98), Quat::IDENTITY);
    b.with(wood(0xb98a5a)).cylinder(v(0.0, 0.42, 0.0), v(0.0, 0.455, 0.0), 0.155, 0.155, 18, true);
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU;
        b.cylinder(v(a.cos() * 0.17, 0.0, a.sin() * 0.17), v(a.cos() * 0.10, 0.42, a.sin() * 0.10), 0.014, 0.014, 6, true);
    }
    b.pop();
    // A bulb on a string.
    b.with(paint(0x5f7f80)).cylinder(v(mid + 0.1, 2.62, -7.6), v(mid + 0.1, TOP, -7.6), 0.005, 0.005, 5, false);
    b.with(brass()).cylinder(v(mid + 0.1, 2.56, -7.6), v(mid + 0.1, 2.63, -7.6), 0.017, 0.014, 8, true);
    lit.with(Mat::glow(0xffd9a0, 2.6));
    cushion(lit, v(mid + 0.1, 2.525, -7.6), v(0.032, 0.042, 0.032), 2.0, 2);
    b.finish()
}

// ---------------------------------------------------------------- The ledge, and odds and ends

/// Two cushions with the city behind them, and what people keep on the ledge along the windows.
pub(super) fn ledge() -> Mesh {
    let mut b = Builder::new();
    let y = 0.46;
    let mut r = Rng::new(27);
    for (s, c) in [(-1.0f32, 0xe0a24f), (1.0, 0x6fa39f)] {
        b.with(cloth(c));
        cushion(&mut b, v(SILL.0 + s * 0.42, y + 0.020, 8.66), v(0.30, 0.026, 0.265), 4.5, 3);
        b.with(paint(c).tint(0.75));
        cushion(&mut b, v(SILL.0 + s * 0.42, y + 0.047, 8.66), v(0.011, 0.004, 0.011), 2.0, 1);
    }
    // One more to lean on, square, with a stripe.
    b.at(v(SILL.0 - 1.22, y + 0.175, 8.80), Quat::from_rotation_x(0.20));
    for (half, c) in [(0.17f32, 0xe6d3a6), (0.045, 0xc98f77)] {
        b.with(cloth(c));
        cushion(&mut b, Vec3::ZERO, v(half, 0.17 + (0.17 - half) * 0.02, 0.055 + (0.17 - half) * 0.03), 6.0, 3);
    }
    b.pop();
    // West to east: magazines for the lobby, then plants, glasses to watch the ferry with, a radio.
    for (x, k, s, c, seed) in [
        (-12.2f32, Green::Spider, 0.42f32, 0xd98c64u32, 1u64), (-8.35, Green::Monstera, 0.62, 0xe9dcc0, 2), (-6.05, Green::Snake, 0.50, 0x7fa9a4, 3), (-4.75, Green::Spider, 0.34, 0xe0b45e, 4),
        (0.72, Green::Cactus, 0.24, 0xd98c64, 5), (1.55, Green::Rubber, 0.62, 0x7fa9a4, 6), (3.85, Green::Gone, 0.36, 0xe9dcc0, 7), (6.95, Green::Snake, 0.46, 0xd98c64, 8), (9.35, Green::Monstera, 0.58, 0x7fa9a4, 9), (11.6, Green::Spider, 0.40, 0xe9dcc0, 10),
    ] {
        b.at(v(x, y, 8.69), Quat::from_rotation_y(x));
        plant(&mut b, k, s, c, 100 + seed);
        b.pop();
    }
    for (i, x) in [-11.2f32, -11.0, -10.2].into_iter().enumerate() {
        pile(&mut b, v(x, y, 8.68), 4 + i, 1.0, &mut r);
    }
    b.at(v(0.0, y, 8.94), Quat::from_rotation_y(PI));
    binders(&mut b, -3.40, -2.30, 0.0, 0.32, 0.9, &mut r);
    binders(&mut b, -8.80, -7.75, 0.0, 0.32, 0.9, &mut r);
    b.pop();
    // Binoculars.
    b.at(v(4.75, y, 8.66), Quat::from_rotation_y(0.2));
    for s in [-1.0f32, 1.0] {
        b.with(paint(DARK).tint(1.1));
        b.cylinder(v(s * 0.036, 0.034, -0.045), v(s * 0.036, 0.034, 0.060), 0.022, 0.034, 12, true);
        b.with(gloss(0x7fa6b8));
        spot(&mut b, v(s * 0.036, 0.034, 0.0606), 0.028, 12);
    }
    b.with(paint(DARK).tint(1.1)).cube(v(0.0, 0.036, -0.005), v(0.020, 0.012, 0.022), 0.006);
    b.pop();
    // On the way to the wall in the east.
    b.at(v(12.70, y, -0.85), Quat::from_rotation_y(-1.2));
    plant(&mut b, Green::Rubber, 0.70, 0xd98c64, 121);
    b.pop();
    b.at(v(12.70, y, 0.35), Quat::from_rotation_y(-1.2));
    plant(&mut b, Green::Spider, 0.38, 0x7fa9a4, 122);
    b.pop();
    b.at(v(12.70, y, -6.80), Quat::IDENTITY);
    plant(&mut b, Green::Snake, 0.50, 0xe9dcc0, 123);
    b.pop();
    b.finish()
}

/// Coats on hooks behind reception, a fan, and a pouf that came with somebody's old flat.
pub(super) fn odds() -> Mesh {
    let mut b = Builder::new();
    // Hooks along the back of the wall with the sign.
    let f = Face::new(v(LOBBY + 0.05, 0.0, -4.00), Vec3::X);
    f.pen(&mut b, 0.0, 0.0, 0.0);
    b.with(wood(0xc99e70)).cube(v(0.0, 1.72, 0.012), v(1.25, 0.055, 0.012), 0.004);
    let things: [(f32, Option<(u32, f32, f32)>); 8] = [
        (-1.08, Some((0xd9a560, 0.92, 0.17))), (-0.77, Some((0x5f8fa8, 1.02, 0.18))), (-0.46, None), (-0.15, Some((0xc4665a, 0.80, 0.16))),
        (0.16, Some((0x9aa66f, 0.98, 0.18))), (0.47, None), (0.78, Some((0xe9d9b8, 0.70, 0.13))), (1.09, None),
    ];
    for (i, (x, c)) in things.into_iter().enumerate() {
        b.with(brass());
        b.tube(&[v(x, 1.735, 0.022), v(x, 1.72, 0.065), v(x, 1.745, 0.090)], &[0.008, 0.007, 0.008], 6, 1.0, Vec3::X, true);
        let Some((c, len, w)) = c else { continue };
        b.with(cloth(c));
        let y = 1.73;
        b.blob(3, |d| {
            let a = d.abs();
            let k = (a.x.powf(2.8) + a.y.powf(2.8) + a.z.powf(2.8)).powf(-1.0 / 2.8);
            let p = d * k;
            let low = saturate(0.5 - p.y * 0.5);
            let wide = w * (0.42 + 0.62 * smoothstep(0.0, 0.22, low) + 0.10 * low);
            v(x + p.x * wide * (1.0 + 0.05 * (low * 9.0 + i as f32).sin()), y - len * low, 0.085 + p.z * (0.040 + 0.035 * low) * (1.0 + 0.22 * (p.x * 9.0 + i as f32).sin() * low))
        });
    }
    // A bag, a helmet for a bicycle.
    b.with(cloth(0xb98a5a)).cube(v(0.47, 1.42, 0.09), v(0.14, 0.17, 0.045), 0.020);
    b.tube(&[v(0.37, 1.58, 0.09), v(0.42, 1.72, 0.09), v(0.52, 1.72, 0.09), v(0.57, 1.58, 0.09)], &[0.009; 4], 6, 1.0, Vec3::Z, true);
    b.with(gloss(0xe0803f));
    b.at(v(1.09, 1.60, 0.12), Quat::from_rotation_x(0.35));
    b.blob(2, |d| v(d.x * 0.105, if d.y > -0.1 { d.y * 0.095 } else { -0.0095 }, d.z * 0.135));
    b.pop();
    b.pop();
    // A bench under the coats, shoes under the bench.
    b.at(v(LOBBY + 0.26, 0.0, -4.00), Quat::from_rotation_y(PI * 0.5));
    b.with(wood(0xc99e70));
    block(&mut b, (-1.25, 1.25), (0.40, 0.44), (-0.17, 0.17), 0.006);
    for x in [-1.10f32, 0.0, 1.10] {
        block(&mut b, (x - 0.02, x + 0.02), (0.0, 0.40), (-0.14, 0.14), 0.0);
    }
    for (x, c) in [(-0.75f32, 0x8a5f40u32), (-0.35, 0x5f8fa8), (0.55, 0xc4665a)] {
        for s in [-0.062f32, 0.062] {
            b.with(paint(c));
            cushion(&mut b, v(x + s, 0.050, 0.01), v(0.046, 0.050, 0.125), 2.8, 2);
            b.with(paint(0xefe6d2)).cube(v(x + s, 0.009, 0.01), v(0.047, 0.009, 0.126), 0.006);
        }
    }
    b.pop();
    // The fan, whose third speed has been taped over.
    b.at(v(0.10, 0.0, 3.05), Quat::from_rotation_y(0.0));
    b.with(paint(0x7ba5a1));
    b.lathe(&[(0.0, 0.0), (0.17, 0.0), (0.165, 0.025), (0.025, 0.045), (0.018, 0.08), (0.016, 1.10), (0.0, 1.10)], 18, true);
    b.at(v(0.0, 1.20, 0.05), Quat::from_rotation_x(PI * 0.5));
    for (y, rad) in [(-0.045f32, 0.20f32), (0.0, 0.215), (0.045, 0.20)] {
        let p: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; v(a.cos() * rad, y, a.sin() * rad) }).collect();
        b.tube(&p, &[0.0045; 25], 4, 1.0, Vec3::Y, false);
    }
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU;
        let d = v(a.cos(), 0.0, a.sin());
        for s in [-1.0f32, 1.0] {
            b.tube(&[d * 0.03 + Vec3::Y * s * 0.060, d * 0.14 + Vec3::Y * s * 0.058, d * 0.215], &[0.0022; 3], 3, 1.0, Vec3::Y, false);
        }
    }
    b.with(paint(0xe9e2d2));
    for i in 0..4 {
        let a = i as f32 / 4.0 * TAU + 0.3;
        b.at(Vec3::ZERO, Quat::from_rotation_y(a) * Quat::from_rotation_x(0.35));
        b.cube(v(0.10, 0.0, 0.0), v(0.080, 0.003, 0.045), 0.0);
        b.pop();
    }
    b.with(brass()).cylinder(v(0.0, 0.055, 0.0), v(0.0, 0.068, 0.0), 0.030, 0.026, 12, true);
    b.with(paint(0x7ba5a1)).cylinder(v(0.0, -0.14, 0.0), v(0.0, -0.045, 0.0), 0.050, 0.060, 12, true);
    b.pop();
    b.pop();
    b.finish()
}

/// Tam's trolley: crisps, fruit nobody takes, tea, a bell. It runs along X; whoever pushes it stands at
/// the end at -X.
pub(super) fn trolley() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(22);
    let (hx, hz) = (0.42f32, 0.24f32);
    b.with(steel(0xb9c2c4));
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        b.cylinder(v(x * hx, 0.10, z * hz), v(x * hx, if x < 0.0 { 0.92 } else { 0.80 }, z * hz), 0.013, 0.013, 8, true);
        b.with(paint(DARK)).cylinder(v(x * hx, 0.045, z * hz - 0.014), v(x * hx, 0.045, z * hz + 0.014), 0.045, 0.045, 12, true);
        b.with(steel(0xb9c2c4));
    }
    b.cylinder(v(-hx, 0.92, -hz), v(-hx, 0.92, hz), 0.014, 0.014, 8, true);
    for (y, c) in [(0.20f32, 0xe0a24fu32), (0.50, 0xe0a24f), (0.78, 0xe0a24f)] {
        b.with(gloss(c));
        block(&mut b, (-hx, hx), (y - 0.012, y), (-hz, hz), 0.004);
        for z in [-hz, hz] {
            block(&mut b, (-hx, hx), (y, y + 0.045), (z - 0.004, z + 0.004), 0.0);
        }
        for x in [-hx, hx] {
            block(&mut b, (x - 0.004, x + 0.004), (y, y + 0.045), (-hz, hz), 0.0);
        }
    }
    // Bags, standing like books.
    const BAGS: [u32; 6] = [0xe0503a, 0xffcf4a, 0x5f918f, 0x7fb56a, 0x5f8fa8, 0xe59a7c];
    for i in 0..8 {
        let x = -0.33 + 0.095 * i as f32;
        for z in [-0.11f32, 0.10] {
            let c = BAGS[r.below(6)];
            b.with(gloss(c));
            b.at(v(x, 0.50 + 0.092, z), Quat::from_rotation_y(PI * 0.5 + r.s() * 0.12) * Quat::from_rotation_x(r.s() * 0.10));
            cushion(&mut b, Vec3::ZERO, v(0.066, 0.092, 0.030), 3.2, 2);
            b.with(paint(0xf7f1e3));
            spot(&mut b, v(0.0, 0.010, 0.0312), 0.030, 10);
            b.pop();
        }
    }
    // Below: tins, and a box of paper cups.
    for i in 0..9 {
        let at = v(-0.32 + 0.080 * i as f32, 0.20, 0.10 * if i % 2 == 0 { 1.0 } else { -0.4 });
        b.with(gloss(BAGS[(i * 5) % 6])).cylinder(at, at + Vec3::Y * 0.115, 0.032, 0.032, 10, true);
        b.with(steel(0xc9d2d2)).cylinder(at + Vec3::Y * 0.115, at + Vec3::Y * 0.119, 0.030, 0.027, 10, true);
    }
    // On top: a flask, biscuits under a dome, apples, the tin for the money, the bell.
    b.at(v(-0.28, 0.78, -0.08), Quat::IDENTITY);
    b.with(gloss(0xc4543f));
    b.lathe(&[(0.0, 0.0), (0.056, 0.0), (0.056, 0.23), (0.044, 0.265), (0.0, 0.265)], 16, true);
    b.with(steel(0xc9d2d2)).cylinder(v(0.0, 0.265, 0.0), v(0.0, 0.325, 0.0), 0.040, 0.036, 14, true);
    b.pop();
    b.at(v(0.02, 0.78, -0.02), Quat::IDENTITY);
    b.with(gloss(0xf4ede0)).cylinder(Vec3::ZERO, v(0.0, 0.012, 0.0), 0.130, 0.135, 22, true);
    for i in 0..8 {
        let a = i as f32 * 2.4;
        let q = v(a.cos() * 0.030 * (i as f32).sqrt(), 0.014 + 0.012 * (i % 2) as f32, a.sin() * 0.030 * (i as f32).sqrt());
        b.with(paint([0xd9a565, 0xc08a50, 0xe59a9a][i % 3])).cylinder(q, q + Vec3::Y * 0.012, 0.030, 0.030, 10, true);
    }
    b.pop();
    for (x, z, c) in [(0.26f32, -0.10f32, 0xd9574au32), (0.33, -0.03, 0x9cba5c), (0.25, 0.02, 0xd9574a)] {
        b.with(gloss(c));
        cushion(&mut b, v(x, 0.82, z), v(0.038, 0.036, 0.038), 2.0, 2);
    }
    b.with(brass());
    b.at(v(-0.28, 0.78, 0.12), Quat::IDENTITY);
    b.lathe(&rounded(&[(0.040, 0.0), (0.034, 0.024), (0.018, 0.048), (0.0, 0.054)], 8), 14, false);
    b.with(wood(0x9c6b46)).cylinder(v(0.0, 0.052, 0.0), v(0.0, 0.118, 0.0), 0.007, 0.010, 7, true);
    b.pop();
    // The price list.
    b.at(v(0.30, 0.78, 0.17), Quat::from_rotation_x(-0.25));
    b.with(paint(0x55707a)).cube(v(0.0, 0.085, 0.0), v(0.095, 0.085, 0.005), 0.002);
    b.with(paint(0xf7f1e3));
    write_at(&mut b, v(0.0, 0.132, 0.0056), "SNACKS", 0.030, 0.17);
    write_at(&mut b, v(0.0, 0.086, 0.0056), "ASK TAM", 0.024, 0.16);
    b.at(v(0.0, 0.040, 0.0056), Quat::IDENTITY);
    star(&mut b, 0.018, 0xffb648);
    b.pop();
    b.pop();
    // A flag on a stick, so that one sees it coming between the desks.
    b.with(paint(0xe9e2d2)).cylinder(v(0.40, 0.78, -0.22), v(0.40, 1.42, -0.22), 0.005, 0.004, 5, true);
    for s in [-1.0f32, 1.0] {
        b.with(paint(0xffb648));
        let (a, c, d) = (v(0.398, 1.41, -0.22), v(0.398, 1.29, -0.22), v(0.22, 1.35, -0.22));
        if s > 0.0 { b.tri3(d, c, a); } else { b.tri3(a, c, d); }
    }
    b.finish()
}

/// Boxes nobody walks through: from, to along x, from, to along z, how high.
pub(super) fn solid() -> Vec<([f32; 4], f32)> {
    vec![
        // Files, Bartleby, files.
        ([-4.90, 1.10, -Z, -8.32], 1.35),
        ([-2.95, -0.85, -8.40, -7.93], 1.2),
        ([-3.42, -0.38, -5.10, -4.10], 0.92),
        ([-4.66, -0.34, -1.92, -1.32], 1.0),
        // The post, and Dom's two shelves.
        ([5.17, 5.54, 4.58, 7.12], 1.36),
        ([7.37, 7.73, 4.51, 7.99], 0.95),
        ([9.11, 12.59, 2.92, 3.28], 0.95),
        ([11.80, 12.24, 7.73, 8.17], 1.7),
        // Kitchen.
        ([2.46, 5.98, -Z, -8.33], 0.92),
        ([6.08, 6.76, -Z, -8.33], 1.8),
        ([3.78, 4.62, -6.17, -5.33], 0.74),
        ([1.46, 1.79, -5.32, -4.98], 1.3),
        // Meeting room.
        ([9.38, 10.62, -7.12, -4.08], 0.74),
        ([MEET.0, 7.55, -8.16, -6.24], 0.75),
        ([11.90, 12.72, -8.62, -7.78], 1.8),
        // Cupboard.
        ([LOBBY, CUPBOARD.0, -Z, -8.66], TOP),
        ([LOBBY, LOBBY + 0.38, -8.95, -7.05], TOP),
        ([CUPBOARD.0 - 0.38, CUPBOARD.0, -8.70, -6.92], TOP),
        ([-7.12, -6.78, -7.15, -6.81], 0.46),
        // Coats, fan.
        ([LOBBY, LOBBY + 0.46, -5.28, -2.72], 0.5),
        ([-0.07, 0.27, 2.88, 3.22], 1.2),
    ]
}
