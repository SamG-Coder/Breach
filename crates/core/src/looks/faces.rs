//! Faces. The parts first (eyes, brows, lashes, mouths, noses, irises), then whole faces made of
//! them: twelve people one might sit next to on a tram, twenty to sixty-five years old, and twelve
//! nobody has met by day.
//!
//! A whole face is nothing but a choice of parts, so whoever takes one can go on from there.

use super::skin::{Dye, Tone};
use crate::head::Face;
use crate::math::*;

/// An eye: half width and half height in millimetres, how far its outer corner is up, how round it
/// is, and the size of the iris in eye heights.
pub struct Eyes {
    pub name: &'static str,
    w: f32,
    h: f32,
    tilt: f32,
    soft: f32,
    iris: f32,
    /// How far the upper lid hangs, how far the lower one is drawn up, and the fold over it.
    droop: f32,
    squint: f32,
    fold: f32,
}

const fn eyes(name: &'static str, w: f32, h: f32, tilt: f32, soft: f32, iris: f32, droop: f32, squint: f32, fold: f32) -> Eyes {
    Eyes { name, w, h, tilt, soft, iris, droop, squint, fold }
}

pub static EYES: [Eyes; 14] = [
    eyes("Level", 21.5, 13.0, 0.08, 0.26, 1.10, 0.0, 0.0, 1.0),
    eyes("Almond", 22.0, 12.8, 0.20, 0.12, 1.10, 0.0, 0.0, 1.0),
    eyes("Round", 20.8, 16.8, 0.00, 0.85, 0.98, 0.0, 0.0, 1.0),
    eyes("Bright", 22.2, 18.2, 0.06, 0.52, 0.97, 0.0, 0.0, 1.0),
    eyes("Narrow", 22.6, 9.4, 0.12, 0.08, 1.24, 0.0, 0.0, 1.0),
    eyes("Upswept", 22.0, 14.2, 0.36, 0.20, 1.04, 0.0, 0.0, 1.0),
    eyes("Drooping", 21.4, 14.8, -0.24, 0.62, 1.04, 0.0, 0.0, 1.0),
    eyes("Sleepy", 22.0, 14.2, -0.05, 0.40, 1.04, 0.36, 0.0, 1.0),
    eyes("Keen", 22.4, 11.2, 0.30, 0.00, 1.14, 0.0, 0.0, 1.0),
    eyes("Hooded", 20.6, 12.4, -0.04, 0.34, 1.10, 0.22, 0.0, 1.6),
    eyes("Small", 16.6, 9.8, 0.02, 0.60, 1.14, 0.0, 0.0, 0.8),
    eyes("Smooth", 21.4, 11.2, 0.17, 0.38, 1.16, 0.0, 0.10, 0.0),
    eyes("Laughing", 21.0, 13.6, 0.10, 0.70, 1.06, 0.06, 0.55, 1.0),
    eyes("Shut", 21.0, 12.0, 0.06, 0.50, 1.00, 0.94, 0.0, 0.7),
];

/// A brow: height over the eye, half length and thickness in millimetres, slope and arch, and what
/// is odd about it.
pub struct Brow {
    pub name: &'static str,
    m: [f32; 5],
    quirk: u8,
}

const fn brow(name: &'static str, up: f32, long: f32, thick: f32, slope: f32, arch: f32, quirk: u8) -> Brow {
    Brow { name, m: [up, long, thick, slope, arch], quirk }
}

pub static BROWS: [Brow; 10] = [
    brow("Even", 5.6, 21.0, 3.6, 0.07, 0.08, 0),
    brow("Soft", 7.0, 19.0, 2.5, 0.03, 0.16, 0),
    brow("Arched", 7.4, 19.5, 2.4, 0.09, 0.27, 0),
    brow("Fierce", 4.0, 22.0, 5.0, 0.23, 0.05, 0),
    brow("Worried", 7.4, 18.5, 3.0, -0.17, 0.12, 0),
    brow("Heavy", 5.2, 21.0, 7.4, 0.03, 0.12, 0),
    brow("Pencilled", 8.4, 18.5, 1.5, 0.05, 0.22, 0),
    brow("Short", 8.6, 9.5, 5.4, 0.04, 0.10, 0),
    brow("Cut", 5.8, 21.0, 4.0, 0.12, 0.08, 1),
    brow("Doubtful", 6.4, 20.0, 3.4, 0.05, 0.12, 2),
];

/// Lashes: thickness in eye heights, how far they run out past the corner, points.
pub struct Lash {
    pub name: &'static str,
    thick: f32,
    flick: f32,
    points: u8,
}

pub static LASHES: [Lash; 6] = [
    Lash { name: "Plain", thick: 0.24, flick: 0.10, points: 1 },
    Lash { name: "Firm", thick: 0.40, flick: 0.22, points: 1 },
    Lash { name: "Winged", thick: 0.38, flick: 0.52, points: 1 },
    Lash { name: "Full", thick: 0.33, flick: 0.22, points: 2 },
    Lash { name: "Long", thick: 0.40, flick: 0.40, points: 2 },
    Lash { name: "Doll", thick: 0.42, flick: 0.24, points: 3 },
];

/// A mouth: half width in millimetres, curve, how much of its colour shows, how full it is, one
/// corner up, a tooth.
pub struct Mouth {
    pub name: &'static str,
    w: f32,
    curve: f32,
    lips: f32,
    full: f32,
    smirk: f32,
    fang: bool,
}

const fn mouth(name: &'static str, w: f32, curve: f32, lips: f32, full: f32, smirk: f32, fang: bool) -> Mouth {
    Mouth { name, w, curve, lips, full, smirk, fang }
}

pub static MOUTHS: [Mouth; 8] = [
    mouth("Level", 15.0, 0.02, 0.16, 1.0, 0.0, false),
    mouth("Friendly", 15.5, 0.17, 0.20, 1.0, 0.0, false),
    mouth("Small", 10.8, 0.05, 0.34, 1.0, 0.0, false),
    mouth("Wide", 19.5, 0.08, 0.14, 1.0, 0.0, false),
    mouth("Full", 14.0, 0.04, 0.85, 1.55, 0.0, false),
    mouth("Crooked", 15.5, 0.06, 0.18, 1.0, 0.60, false),
    mouth("Toothy", 15.0, 0.14, 0.18, 1.0, 0.0, true),
    mouth("Sullen", 13.0, -0.15, 0.34, 1.15, 0.0, false),
];

/// A nose: its size, where the tip ends compared to an ordinary one in millimetres, its back (over
/// 0 with a hump, below it hollow), its width.
pub struct Nose {
    pub name: &'static str,
    size: f32,
    tip: f32,
    bridge: f32,
    broad: f32,
}

const fn nose(name: &'static str, size: f32, tip: f32, bridge: f32, broad: f32) -> Nose {
    Nose { name, size, tip, bridge, broad }
}

pub static NOSES: [Nose; 8] = [
    nose("Small", 0.60, 2.5, -0.15, 0.92),
    nose("Straight", 0.98, 0.0, 0.10, 1.00),
    nose("Snub", 0.82, 4.0, -0.95, 1.08),
    nose("Hooked", 1.26, -2.5, 1.15, 1.02),
    nose("Broad", 1.02, 0.5, -0.10, 1.65),
    nose("Long", 1.30, -4.5, 0.25, 0.92),
    nose("Sharp", 1.22, -1.0, 0.45, 0.74),
    nose("Broken", 1.12, -0.5, 0.85, 1.38),
];

/// Two tones in every iris: above, under the shade of the lid, and below.
pub static IRISES: [(&str, [u32; 2]); 24] = [
    ("Coal", [0x1a1210, 0x6e4a36]),
    ("Walnut", [0x36200f, 0x9a6234]),
    ("Chestnut", [0x5e2e10, 0xcf8338]),
    ("Hazel", [0x4a3a14, 0xa9a24a]),
    ("Moss", [0x24401c, 0x86b858]),
    ("Leaf", [0x0c5a34, 0x6fe08a]),
    ("Sea", [0x0c4a54, 0x54c8c0]),
    ("Sky", [0x124a8c, 0x5cc0f8]),
    ("Steel", [0x2c3a4c, 0x92b0c8]),
    ("Rain", [0x3c4452, 0xb4bcc8]),
    // ---- Nobody was born with these.
    ("Cobalt", [0x10207c, 0x4a72ff]),
    ("Violet", [0x3a1c78, 0xa884ff]),
    ("Lilac", [0x6a4a8a, 0xe0b8f4]),
    ("Rose", [0x8a2450, 0xff92ae]),
    ("Ruby", [0x5c0814, 0xf0384a]),
    ("Rust", [0x6a1c08, 0xf0703a]),
    ("Amber", [0x7a3a06, 0xffb43c]),
    ("Gold", [0x8a5a04, 0xffe060]),
    ("Snow", [0x7c8aa8, 0xf2f6ff]),
    ("Mint", [0x14685c, 0xa4ffd8]),
    // Above and below are two colours.
    ("Dawn", [0x3a2478, 0xffb070]),
    ("Tide", [0x122a6c, 0x8cffcc]),
    ("Ember", [0x3c0a1c, 0xffa428]),
    ("Fracture", [0x5638c4, 0x7fe6ff]),
];

/// How a face that is all there is put together, by the numbers of its parts. Sliders run from 0 to 8.
#[derive(Clone, Copy)]
pub struct Whole {
    pub name: &'static str,
    pub eyes: u8,
    /// Size, slant and roundness of the eyes, 4 being as the shape has it.
    pub trim: [u8; 3],
    pub brows: u8,
    pub weight: u8,
    pub lashes: u8,
    pub mouth: u8,
    pub nose: u8,
    /// Size of the nose, 4 being as the shape has it.
    pub big: u8,
    /// Gentle to square, short to long, hollow to round.
    pub jaw: u8,
    pub long: u8,
    pub cheeks: u8,
    /// 0 young, 8 old.
    pub age: u8,
    /// 0 drawn in hard lines, 4 in soft ones.
    pub lines: u8,
    pub blush: u8,
    pub iris: u8,
    /// Under them those who have dark eyes by nature.
    pub dark: u8,
}

const W: Whole = Whole { name: "", eyes: 0, trim: [4; 3], brows: 0, weight: 4, lashes: 1, mouth: 0, nose: 1, big: 4, jaw: 4, long: 5, cheeks: 4, age: 0, lines: 0, blush: 0, iris: 1, dark: 0 };

/// First whoever one could meet by day, from twenty to sixty-five; then twelve of the night.
pub static WHOLE: [Whole; 24] = [
    // ---- By day
    Whole { name: "Open", eyes: 0, trim: [5, 4, 5], brows: 1, weight: 4, lashes: 3, mouth: 1, nose: 0, jaw: 2, long: 3, cheeks: 5, lines: 4, blush: 1, iris: 3, dark: 1, ..W },
    Whole { name: "Easy", eyes: 0, brows: 0, weight: 5, mouth: 1, nose: 1, jaw: 4, long: 5, lines: 0, iris: 8, dark: 1, ..W },
    Whole { name: "Boyish", eyes: 2, trim: [3, 4, 4], brows: 0, weight: 5, lashes: 0, mouth: 6, nose: 2, jaw: 3, long: 3, cheeks: 6, lines: 1, blush: 1, iris: 2, dark: 2, ..W },
    Whole { name: "Composed", eyes: 1, trim: [4, 4, 5], brows: 2, weight: 3, lashes: 3, mouth: 2, nose: 1, big: 2, jaw: 1, long: 4, cheeks: 4, age: 1, lines: 4, iris: 0, dark: 0, ..W },
    Whole { name: "Mild", eyes: 10, trim: [5, 4, 5], brows: 1, weight: 5, lashes: 0, mouth: 0, nose: 4, big: 3, jaw: 4, long: 4, cheeks: 7, age: 2, lines: 1, iris: 1, dark: 0, ..W },
    Whole { name: "Frank", eyes: 0, trim: [4, 5, 6], brows: 0, weight: 4, lashes: 3, mouth: 4, nose: 4, big: 4, jaw: 3, long: 4, cheeks: 5, age: 3, lines: 3, iris: 1, dark: 0, ..W },
    Whole { name: "Dry", eyes: 9, brows: 9, weight: 4, lashes: 1, mouth: 5, nose: 6, big: 3, jaw: 2, long: 6, cheeks: 2, age: 4, lines: 2, iris: 9, dark: 1, ..W },
    Whole { name: "Solid", eyes: 4, trim: [5, 3, 5], brows: 5, weight: 3, lashes: 0, mouth: 0, nose: 7, big: 4, jaw: 7, long: 5, cheeks: 5, age: 4, lines: 0, iris: 8, dark: 0, ..W },
    Whole { name: "Merry", eyes: 12, brows: 1, weight: 4, lashes: 1, mouth: 1, nose: 2, big: 5, jaw: 4, long: 3, cheeks: 8, age: 5, lines: 3, blush: 2, iris: 7, dark: 2, ..W },
    Whole { name: "Hawkish", eyes: 8, trim: [3, 3, 5], brows: 0, weight: 5, lashes: 0, mouth: 0, nose: 3, big: 5, jaw: 4, long: 7, cheeks: 1, age: 5, lines: 0, iris: 3, dark: 1, ..W },
    Whole { name: "Fine", eyes: 6, trim: [3, 5, 4], brows: 6, weight: 4, lashes: 0, mouth: 2, nose: 5, big: 2, jaw: 1, long: 5, cheeks: 2, age: 7, lines: 4, iris: 9, dark: 1, ..W },
    Whole { name: "Craggy", eyes: 9, trim: [3, 3, 4], brows: 5, weight: 5, lashes: 0, mouth: 3, nose: 5, big: 6, jaw: 6, long: 6, cheeks: 1, age: 8, lines: 0, iris: 7, dark: 1, ..W },
    // ---- By night
    Whole { name: "Steadfast", eyes: 1, trim: [5, 4, 4], brows: 0, weight: 5, lashes: 1, mouth: 0, nose: 1, big: 4, jaw: 4, long: 5, lines: 0, iris: 7, ..W },
    Whole { name: "Dauntless", eyes: 3, brows: 1, weight: 5, lashes: 3, mouth: 1, nose: 0, jaw: 2, long: 3, cheeks: 5, lines: 4, blush: 2, iris: 16, ..W },
    Whole { name: "Sly", eyes: 8, trim: [5, 6, 4], brows: 2, weight: 5, lashes: 2, mouth: 5, nose: 6, big: 3, jaw: 2, long: 6, cheeks: 3, lines: 1, iris: 5, ..W },
    Whole { name: "Dreaming", eyes: 7, trim: [5, 4, 5], brows: 1, weight: 3, lashes: 4, mouth: 2, nose: 0, jaw: 1, long: 3, cheeks: 5, lines: 4, blush: 1, iris: 12, ..W },
    Whole { name: "Wild", eyes: 5, trim: [4, 5, 3], brows: 3, weight: 5, lashes: 1, mouth: 6, nose: 2, big: 4, jaw: 4, long: 4, cheeks: 4, lines: 1, iris: 17, ..W },
    Whole { name: "Solemn", eyes: 1, trim: [3, 4, 4], brows: 6, weight: 6, lashes: 4, mouth: 7, nose: 1, big: 3, jaw: 1, long: 5, cheeks: 3, lines: 4, iris: 11, ..W },
    Whole { name: "Gentle", eyes: 6, trim: [5, 4, 5], brows: 4, weight: 4, lashes: 0, mouth: 1, nose: 4, big: 3, jaw: 5, long: 4, cheeks: 6, lines: 1, iris: 4, ..W },
    Whole { name: "Regal", eyes: 1, trim: [5, 5, 5], brows: 2, weight: 4, lashes: 4, mouth: 4, nose: 3, big: 3, jaw: 3, long: 6, cheeks: 3, age: 2, lines: 3, iris: 20, ..W },
    Whole { name: "Battered", eyes: 4, trim: [5, 4, 4], brows: 8, weight: 6, lashes: 0, mouth: 3, nose: 7, big: 5, jaw: 8, long: 6, cheeks: 2, age: 5, lines: 0, iris: 8, ..W },
    Whole { name: "Serene", eyes: 13, brows: 1, weight: 4, lashes: 2, mouth: 1, nose: 1, big: 3, jaw: 3, long: 5, cheeks: 4, lines: 2, iris: 22, ..W },
    Whole { name: "Ancient", eyes: 6, trim: [4, 4, 4], brows: 5, weight: 5, lashes: 0, mouth: 1, nose: 3, big: 6, jaw: 4, long: 7, cheeks: 1, age: 8, lines: 1, iris: 9, ..W },
    Whole { name: "Uncanny", eyes: 2, trim: [7, 5, 3], brows: 7, weight: 4, lashes: 5, mouth: 2, nose: 0, big: 2, jaw: 0, long: 4, cheeks: 3, lines: 4, iris: 23, ..W },
];

/// Where the ones of the night begin.
pub const NIGHT: usize = 12;

/// Everything about a face that is picked, by its numbers.
#[derive(Clone, Copy)]
pub struct Parts<'a> {
    pub whole: Whole,
    pub tone: &'a Tone,
    pub hair: &'a Dye,
    pub iris: u8,
    pub odd: Option<u8>,
    pub pupil: u8,
    pub marks: [u8; 2],
    pub paint: u32,
    pub glow: f32,
}

/// Puts one together.
pub fn face(k: &Parts) -> Face {
    let w = &k.whole;
    // A slider with nine places: -1 to 1.
    let s = |v: u8| v as f32 / 4.0 - 1.0;
    let (e, b, l, m, n) = (&EYES[w.eyes as usize], &BROWS[w.brows as usize], &LASHES[w.lashes as usize], &MOUTHS[w.mouth as usize], &NOSES[w.nose as usize]);
    let grace = w.lines as f32 / 4.0;
    let age = w.age as f32 / 8.0;
    let chin = lerp(0.80, 1.05, w.long as f32 / 8.0);
    let jaw = lerp(0.82, 1.18, w.jaw as f32 / 8.0);
    // Down from the eyes everything keeps its share of the way to the chin.
    let down = |part: f32| -12.0 - 97.5 * chin * part;
    let size = 1.0 + 0.16 * s(w.trim[0]);
    let hh = e.h * size * lerp(0.97, 1.06, grace) * (1.0 - 0.10 * age);
    let hw = e.w * lerp(1.0, size, 0.55);
    let weight = (1.0 + 0.55 * s(w.weight)).max(0.3) * lerp(1.0, 0.86, grace);
    // An old lid hangs, an old brow comes down with it, an old nose has gone on growing.
    let droop = (e.droop + 0.20 * smoothstep(0.45, 1.0, age) * (1.0 - e.droop)).min(0.96);
    let grey = |c: u32| if age > 0.75 { blend(c, 0x8c8a90, 0.35) } else { c };
    let line = grey(k.hair.line);
    // On deep skin a brow of straw is lost, on fair skin one of soot is a moustache.
    let line = if k.tone.depth >= 4 && k.tone.depth < 6 { blend(line, 0x120c0c, 0.55) } else { line };
    Face {
        skin: k.tone.lit,
        ink: Some(k.tone.ink),
        iris: IRISES[k.iris as usize].1,
        odd: k.odd.map(|i| IRISES[i as usize].1),
        line,
        lips: k.tone.lips,
        jaw,
        square: s(w.jaw).max(0.0) * 1.0 + s(w.jaw).min(0.0) * 0.5,
        cheek: s(w.cheeks) - 0.35 * smoothstep(0.5, 1.0, age),
        chin,
        nose: (n.size * (1.0 + 0.34 * s(w.big))).max(0.3) * lerp(1.0, 0.80, grace) * (1.0 + 0.12 * age),
        broad: n.broad * (1.0 + 0.10 * s(w.big)),
        bridge: n.bridge,
        tip: down(lerp(0.427, 0.402, grace)) + n.tip - 1.5 * age,
        grace,
        eye: [35.0 + 0.5 * grace + 0.30 * (hw - 21.5), -11.3 - 9.0 * (0.98 - chin).max(0.0), hw, hh],
        tilt: e.tilt + 0.16 * s(w.trim[1]) - 0.05 * age,
        soft: saturate(e.soft + 0.40 * s(w.trim[2])),
        pupil: e.iris * (1.0 - 0.05 * age),
        slit: [0.0, 1.0, 3.0, 2.0][k.pupil as usize],
        lash: l.thick,
        flick: l.flick,
        points: l.points,
        droop,
        squint: e.squint,
        fold: e.fold,
        brow: [hh + b.m[0] - 1.6 * age, b.m[1], b.m[2] * weight, b.m[3] - 0.05 * age, b.m[4]],
        quirk: b.quirk,
        mouth: [down(lerp(0.657, 0.624, grace)), m.w * lerp(1.0, 0.92, grace), m.curve, m.lips * lerp(1.0, 0.5, age) + 0.14 * grace],
        full: m.full * lerp(1.0, 0.8, age),
        smirk: m.smirk,
        fang: m.fang,
        blush: w.blush as f32 * 0.25,
        // Up to the middle of life only a want of sleep, then what comes after it.
        age: if age < 0.45 { 0.0 } else { lerp(0.52, 1.0, (age - 0.45) / 0.55) },
        lined: smoothstep(0.35, 0.95, age),
        lobe: 1.0 + 0.16 * smoothstep(0.4, 1.0, age),
        glow: k.glow,
        marks: k.marks,
        paint: k.paint,
        ..Face::default()
    }
}

/// Two colours mixed the way the eye does it.
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let part = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        (lerp(x, y, t).round() as u32) << s
    };
    part(16) | part(8) | part(0)
}
