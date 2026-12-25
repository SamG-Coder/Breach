//! What the two mirrors offer: every row, with a word for everything in it.
//!
//! The words come out of the same tables the bodies are made from, so that no picture can stand
//! over the wrong one.

use super::{faces, frames, hairs, skin, Pick, Row, Slot};

/// The names in a table, as the page wants them.
macro_rules! names {
    ($t:expr) => {{
        const N: usize = $t.len();
        static A: [&str; N] = {
            let mut a = [""; N];
            let mut i = 0;
            while i < N {
                a[i] = $t[i].name;
                i += 1;
            }
            a
        };
        Pick::Tiles(&A)
    }};
}

type Swatches<const N: usize> = [(&'static str, [u32; 2]); N];

static SKINS: Swatches<18> = {
    let mut a = [("", [0; 2]); 18];
    let mut i = 0;
    while i < 18 {
        a[i] = (skin::TONES[i].name, [skin::TONES[i].lit, skin::TONES[i].ink.shade]);
        i += 1;
    }
    a
};
static HAIRS: Swatches<24> = {
    let mut a = [("", [0; 2]); 24];
    let mut i = 0;
    while i < 24 {
        a[i] = (skin::DYES[i].name, [skin::DYES[i].tip, skin::DYES[i].root]);
        i += 1;
    }
    a
};
static ODD: Swatches<25> = {
    let mut a = [("Both alike", [0x8a8f99, 0x8a8f99]); 25];
    let mut i = 0;
    while i < 24 {
        a[i + 1] = faces::IRISES[i];
        i += 1;
    }
    a
};

/// What faces are painted with.
pub static PAINTS: Swatches<10> = [
    ("Ink", [0x14151f, 0x2c2e3e]),
    ("Chalk", [0xf6f2ea, 0xd8d2c8]),
    ("Stamp red", [0xe03522, 0xa01f18]),
    ("Amber", [0xffb648, 0xc97d1c]),
    ("Fracture", [0x7fe6ff, 0xa88cff]),
    ("Leaf", [0x4f9a54, 0x2c6238]),
    ("Slate blue", [0x3f63a8, 0x27406e]),
    ("Plum", [0x7a3672, 0x4c2148]),
    ("Gold", [0xe2b24a, 0xa87a26]),
    ("Plaster", [0xe9c39c, 0xc99c74]),
];

/// What cloth is dyed with.
pub static CLOTHS: Swatches<16> = [
    ("Ink", [0x262a38, 0x171a24]),
    ("Slate", [0x5a6272, 0x3c4250]),
    ("Paper", [0xe9e1d0, 0xc4b9a2]),
    ("Snow", [0xf2f2f0, 0xc9ccd4]),
    ("Clay", [0xb5653f, 0x7c4028]),
    ("Stamp red", [0xb8322a, 0x7a1c1c]),
    ("Rose", [0xcc7f8e, 0x93505f]),
    ("Mustard", [0xd09c38, 0x936620]),
    ("Straw", [0xdcc288, 0xa88c54]),
    ("Moss", [0x6b7a44, 0x444e2a]),
    ("Pine", [0x2f5a48, 0x1b382e]),
    ("Teal", [0x2c7a80, 0x1a4c54]),
    ("Sky", [0x7aa6cc, 0x4c7298]),
    ("Navy", [0x2f4474, 0x1c2a4c]),
    ("Plum", [0x6a3f68, 0x432646]),
    ("Umber", [0x6b4a34, 0x432c1e]),
];

pub static PUPILS: [&str; 4] = ["Round", "Slit", "Star", "None"];
pub static MARKS: [&str; 17] = ["None", "Freckles", "Beauty spot", "Scar over the eye", "Scar across the nose", "Stitches", "Plaster", "Broad band", "Two stripes", "Three dots", "Diamond", "Tear lines", "Half a face", "Lines on the chin", "Coal round the eyes", "Crack", "Stamp"];
pub static FIGURES: [&str; 3] = ["Straight", "Soft", "Curved"];

const fn row(page: &'static str, key: &'static str, name: &'static str, shot: &'static str, pick: Pick, start: u8) -> Row {
    Row { key, name, page, shot, pick, start, live: false }
}
/// A row that changes the face alone.
const fn live(page: &'static str, key: &'static str, name: &'static str, shot: &'static str, pick: Pick, start: u8) -> Row {
    Row { key, name, page, shot, pick, start, live: true }
}

static AVATAR: [Row; 50] = [
    row("Frame", "frame", "Build", "whole", names!(frames::SHAPES), 0),
    row("Frame", "build.height", "Height", "whole", Pick::Slide("shorter", "taller", 9), 4),
    row("Frame", "build.legs", "Legs", "whole", Pick::Slide("short", "long", 9), 4),
    row("Frame", "build.shoulders", "Shoulders", "whole", Pick::Slide("narrow", "wide", 9), 4),
    row("Frame", "build.hips", "Hips", "whole", Pick::Slide("narrow", "wide", 9), 4),
    row("Frame", "build.bulk", "Weight", "whole", Pick::Slide("light", "solid", 9), 4),
    row("Frame", "build.curve", "Figure", "whole", Pick::Slide("straight", "curved", 5), 0),
    row("Skin", "skin", "Skin", "bust", Pick::Swatch(&SKINS), 3),
    live("Skin", "mark", "Mark", "face", Pick::Tiles(&MARKS), 0),
    live("Skin", "mark.more", "Another", "face", Pick::Tiles(&MARKS), 0),
    live("Skin", "mark.tint", "Paint", "face", Pick::Swatch(&PAINTS), 2),
    live("Skin", "blush", "Blush", "face", Pick::Slide("none", "rosy", 5), 0),
    row("Face", "face", "Whole face", "face", names!(faces::WHOLE), faces::NIGHT as u8),
    row("Face", "nose", "Nose", "face", names!(faces::NOSES), 1),
    row("Face", "nose.size", "Size of the nose", "face", Pick::Slide("small", "big", 9), 4),
    live("Face", "mouth", "Mouth", "face", names!(faces::MOUTHS), 0),
    row("Face", "jaw", "Jaw", "face", Pick::Slide("gentle", "square", 9), 4),
    row("Face", "long", "Length", "face", Pick::Slide("short", "long", 9), 5),
    row("Face", "cheeks", "Cheeks", "face", Pick::Slide("hollow", "round", 9), 4),
    row("Face", "lines", "Lines", "face", Pick::Slide("hard", "soft", 5), 0),
    live("Face", "age", "Years", "face", Pick::Slide("few", "many", 9), 0),
    live("Eyes", "eyes", "Eyes", "eyes", names!(faces::EYES), 1),
    live("Eyes", "iris", "Colour", "eyes", Pick::Swatch(&faces::IRISES), 7),
    live("Eyes", "iris.other", "The left one", "eyes", Pick::Swatch(&ODD), 0),
    live("Eyes", "pupil", "Pupils", "eyes", Pick::Tiles(&PUPILS), 0),
    live("Eyes", "brows", "Brows", "eyes", names!(faces::BROWS), 0),
    live("Eyes", "lashes", "Lashes", "eyes", names!(faces::LASHES), 1),
    live("Eyes", "eyes.size", "Size", "eyes", Pick::Slide("small", "large", 9), 4),
    live("Eyes", "eyes.tilt", "Slant", "eyes", Pick::Slide("down", "up", 9), 4),
    live("Eyes", "eyes.soft", "Shape", "eyes", Pick::Slide("sharp", "round", 9), 4),
    live("Eyes", "brows.weight", "Weight of the brows", "eyes", Pick::Slide("fine", "heavy", 9), 4),
    live("Eyes", "eyes.glow", "Light", "eyes", Pick::Slide("none", "burning", 5), 0),
    row("Hair", "hair.cut", "Cut", "bust", names!(hairs::STYLES), 0),
    row("Hair", "hair.tint", "Colour", "bust", Pick::Swatch(&HAIRS), 2),
    row("Hair", "hair.way", "Second colour", "bust", Pick::Tiles(&hairs::WAYS), 0),
    row("Hair", "hair.streak", "Which one", "bust", Pick::Swatch(&HAIRS), 15),
    row("Hair", "hair.long", "Length", "back", Pick::Slide("shorter", "longer", 9), 4),
    row("Hair", "hair.full", "Fullness", "back", Pick::Slide("flat", "full", 9), 4),
    row("Hair", "beard", "Beard", "face", Pick::Tiles(&BEARDS), 0),
    row("Extras", "ears", "Ears", "bust", Pick::Tiles(&EARS), 0),
    row("Extras", "horns", "Horns and halos", "bust", Pick::Tiles(&HORNS), 0),
    row("Extras", "wear.eyes", "On the nose", "face", Pick::Tiles(&EYEWEAR), 0),
    row("Extras", "wear.face", "On the face", "face", Pick::Tiles(&MASKS), 0),
    row("Extras", "wear.ears", "In the ears", "face", Pick::Tiles(&RINGS), 0),
    row("Extras", "wear.neck", "Round the neck", "bust", Pick::Tiles(&NECKS), 0),
    row("Headpiece", "hat", "On the head", "bust", Pick::Tiles(&HATS), 0),
    row("Clothes", "outfit", "Clothes", "whole", Pick::Tiles(&OUTFITS), 0),
    row("Clothes", "dye.a", "First dye", "whole", Pick::Swatch(&CLOTHS), 0),
    row("Clothes", "dye.b", "Second dye", "whole", Pick::Swatch(&CLOTHS), 2),
    row("Clothes", "dye.c", "Third dye", "whole", Pick::Swatch(&CLOTHS), 7),
];

pub static BEARDS: [&str; 9] = ["None", "Three days", "Moustache", "Chin tuft", "Trimmed", "Sideburns", "Full", "Long", "Two plaits"];
pub static EARS: [&str; 8] = ["Round", "Pointed", "Long", "Drooping", "Cat", "Goat", "Fins", "Moth feelers"];
pub static HORNS: [&str; 7] = ["None", "Nubs", "Swept back", "Ram", "Antlers", "Halo", "Broken halo"];
pub static EYEWEAR: [&str; 6] = ["None", "Round glasses", "Square glasses", "Goggles", "Eye patch", "Monocle"];
pub static MASKS: [&str; 4] = ["None", "Neckerchief", "Straw", "Half mask"];
pub static RINGS: [&str; 5] = ["None", "Studs", "Rings", "Long drops", "Feather"];
pub static NECKS: [&str; 5] = ["None", "Scarf", "Collar with a bell", "Goggles", "Keys"];
pub static HATS: [&str; 9] = ["None", "Paper crown", "Welding mask", "Tea cosy", "Lampshade", "Diving helmet", "Wreath of wheat", "Traffic cone", "Fur hat"];
/// The first six follow from an origin.
pub static OUTFITS: [&str; 10] = ["Courier's cape", "Debtor's coat", "Gambler's waistcoat", "Clerk's sleeves", "Warden's collar", "Nobody's shirt", "Layered robes", "Half plate", "Light leathers", "Desert wraps"];
/// What Joss Ferrow makes of Wicksteel on Thursday night. No mirror offers it.
pub const WICKSTEEL: u8 = OUTFITS.len() as u8;

// ---------------------------------------------------------------- The badge

static PLAIN: [&str; 8] = {
    let mut a = [""; 8];
    let mut i = 0;
    while i < 8 {
        a[i] = frames::PLAIN[i].0;
        i += 1;
    }
    a
};
/// Which of all the haircuts one can wear to a meeting.
pub static OFFICE_HAIR: [u8; 16] = [0, 1, 2, 3, 6, 9, 8, 11, 16, 17, 18, 20, 19, 21, 23, 22];
static CUTS: [&str; 16] = {
    let mut a = [""; 16];
    let mut i = 0;
    while i < 16 {
        a[i] = hairs::STYLES[OFFICE_HAIR[i] as usize].name;
        i += 1;
    }
    a
};
static DAY_FACES: [&str; 12] = {
    let mut a = [""; 12];
    let mut i = 0;
    while i < 12 {
        a[i] = faces::WHOLE[i].name;
        i += 1;
    }
    a
};
static BORN: Swatches<12> = {
    let mut a = [("", [0; 2]); 12];
    let mut i = 0;
    while i < 12 {
        a[i] = SKINS[i];
        i += 1;
    }
    a
};
static GROWN: Swatches<10> = {
    let mut a = [("", [0; 2]); 10];
    let mut i = 0;
    while i < 10 {
        a[i] = HAIRS[i];
        i += 1;
    }
    a
};
/// Which beards and which glasses these are among all there are.
pub const OFFICE_BEARDS: [u8; 5] = [0, 1, 2, 4, 6];
pub const OFFICE_GLASSES: [u8; 3] = [0, 1, 2];

pub static WORK: [&str; 6] = ["Shirt and loose tie", "Cardigan", "Blazer", "Polo shirt", "Turtleneck", "Hoodie and jacket"];
/// Colours nobody has to explain to Personnel.
pub static MUTED: Swatches<8> = [
    ("Navy", [0x33466e, 0x202d4a]),
    ("Teal", [0x3a767a, 0x244c50]),
    ("Moss", [0x6f7a4c, 0x474f30]),
    ("Mustard", [0xc9983e, 0x8c6826]),
    ("Rust", [0xa9583a, 0x733825]),
    ("Plum", [0x6e4a68, 0x472e44]),
    ("Grey", [0x747a86, 0x4c515c]),
    ("Oatmeal", [0xd3c6ad, 0x9f9278]),
];

static YOU: [Row; 13] = [
    row("Frame", "frame", "Build", "whole", Pick::Tiles(&PLAIN), 2),
    row("Frame", "figure", "Figure", "whole", Pick::Tiles(&FIGURES), 0),
    row("Skin", "skin", "Skin", "bust", Pick::Swatch(&BORN), 3),
    row("Face", "face", "Face", "face", Pick::Tiles(&DAY_FACES), 1),
    row("Face", "beard", "Beard", "face", Pick::Tiles(&["None", "Three days", "Moustache", "Trimmed", "Full"]), 0),
    row("Face", "glasses", "Glasses", "face", Pick::Tiles(&["None", "Round", "Square"]), 0),
    row("Face", "aid", "Hearing aid", "face", Pick::Tiles(&["None", "Behind the ear"]), 0),
    row("Hair", "hair.cut", "Hair", "bust", Pick::Tiles(&CUTS), 0),
    row("Hair", "hair.tint", "Colour", "bust", Pick::Swatch(&GROWN), 2),
    row("Work", "outfit", "Clothes", "whole", Pick::Tiles(&WORK), 0),
    row("Work", "bottoms", "Below", "whole", Pick::Tiles(&["Trousers", "Skirt"]), 0),
    row("Work", "dye", "Colour", "whole", Pick::Swatch(&MUTED), 0),
    row("Work", "shoes", "Shoes", "whole", Pick::Tiles(&["Leather", "Trainers"]), 0),
];

pub fn of(s: Slot) -> &'static [Row] {
    match s {
        Slot::You => &YOU,
        Slot::Avatar => &AVATAR,
    }
}

/// How many picks of a row there really are: one set of clothes is not on offer, but it exists.
pub fn reach(s: Slot, i: usize) -> u8 {
    let r = &of(s)[i];
    r.pick.count() + (s == Slot::Avatar && r.key == "outfit") as u8
}
