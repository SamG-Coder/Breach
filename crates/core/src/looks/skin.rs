//! Eighteen skins, and what hair is dyed with.
//!
//! No line on a face is its skin times something: on deep skin that leaves lines nobody can see.
//! Every tone has its own shade, blush, lips and line, chosen by eye, and the deep ones a gleam,
//! because there it is light that draws a nose.

use crate::head::Ink;

pub struct Tone {
    pub name: &'static str,
    /// In the light.
    pub lit: u32,
    pub ink: Ink,
    pub lips: u32,
    /// 0 very fair, 5 very deep, 6 nobody was ever born with it.
    pub depth: u8,
}

const fn tone(name: &'static str, depth: u8, lit: u32, shade: u32, line: u32, blush: u32, lips: u32, gleam: u32, shine: u8) -> Tone {
    Tone { name, lit, ink: Ink { shade, line, blush, gleam, shine }, lips, depth }
}

/// Six depths, each once cool and once warm; then six from the other side of the crack.
pub static TONES: [Tone; 18] = [
    tone("Chalk", 0, 0xfce8e0, 0xcb9189, 0x84474c, 0xf8b1ab, 0xd88a8a, 0xffffff, 0),
    tone("Linen", 0, 0xfde7cf, 0xcc9672, 0x864d3a, 0xfab495, 0xd98a76, 0xffffff, 0),
    tone("Shell", 1, 0xf8d5c6, 0xc88877, 0x844648, 0xf3a193, 0xcf7870, 0xffffff, 0),
    tone("Sand", 1, 0xf6d2ac, 0xc58a5d, 0x7f4630, 0xf1a37a, 0xcc7b60, 0xffffff, 0),
    tone("Fawn", 2, 0xe8bb9d, 0xb2725a, 0x6d3636, 0xdf8674, 0xb7625a, 0xfbe0cb, 12),
    tone("Wheat", 2, 0xeabf8b, 0xb4773f, 0x6d3d1e, 0xe18d5b, 0xba6a4a, 0xfde4be, 12),
    tone("Clay", 3, 0xcb9476, 0x90543f, 0x502528, 0xc96a5a, 0x9b4b48, 0xebc0a6, 28),
    tone("Ochre", 3, 0xce985f, 0x925829, 0x502813, 0xcc713f, 0x9f5339, 0xefc692, 28),
    tone("Russet", 4, 0x9d6a53, 0x5f352a, 0x2e1417, 0xa64c40, 0x7c3837, 0xc99b84, 46),
    tone("Bronze", 4, 0xa0703e, 0x613a1b, 0x2f1509, 0xa8522a, 0x833f29, 0xd0a270, 46),
    tone("Umber", 5, 0x74492f, 0x3d2213, 0x190b07, 0x8a3b29, 0x632f25, 0xb08360, 58),
    tone("Ebony", 5, 0x5f413a, 0x301c1b, 0x12070b, 0x7b3338, 0x582a2e, 0x9b766c, 58),
    tone("Delft", 6, 0xd3e2f3, 0x8295bf, 0x39477a, 0xb7afe9, 0x8688c6, 0xffffff, 26),
    tone("Moss", 6, 0xa7bb83, 0x687d4e, 0x2b3820, 0xbfa06c, 0x7a784a, 0xdfeab8, 26),
    tone("Ash", 6, 0xaaaab4, 0x6d6b7a, 0x312f3c, 0xb98f9b, 0x7d6975, 0xdcdce6, 30),
    tone("Ember", 6, 0xc4583c, 0x7a2a22, 0x340c10, 0xe4702f, 0x8a2a26, 0xffb272, 46),
    tone("Heather", 6, 0xb79edb, 0x775fa4, 0x35265a, 0xd287c6, 0x8c589f, 0xe9d8ff, 30),
    tone("Ink", 6, 0x3c4c76, 0x1d2747, 0x090c1d, 0x5e4c90, 0x2b3464, 0x8fb4ea, 60),
];

/// How many of them somebody can have at nine in the morning.
pub const BORN: usize = 12;

/// A colour for hair: at the roots and in the gaps, at the tips, and what brows and lashes take
/// from it.
pub struct Dye {
    pub name: &'static str,
    pub root: u32,
    pub tip: u32,
    pub line: u32,
}

const fn dye(name: &'static str, root: u32, tip: u32, line: u32) -> Dye {
    Dye { name, root, tip, line }
}

/// First what grows, then what is mixed in a bowl.
pub static DYES: [Dye; 24] = [
    dye("Soot", 0x14151c, 0x363845, 0x131015),
    dye("Peat", 0x1f1612, 0x4b372c, 0x1a100c),
    dye("Walnut", 0x31200f, 0x6b4a2c, 0x2a190d),
    dye("Chestnut", 0x4a2614, 0x92552f, 0x3a1d10),
    dye("Rust", 0x5c2010, 0xac4a24, 0x4a1c10),
    dye("Copper", 0x96400f, 0xe58638, 0x6a3012),
    dye("Hazel", 0x6a4f33, 0xb39468, 0x4c3520),
    dye("Straw", 0xa87e3e, 0xf0d48e, 0x7a5a2c),
    dye("Slate", 0x50535c, 0x9da1ab, 0x44454c),
    dye("Snow", 0xb3b4be, 0xf4f4f6, 0x7f8089),
    // ---- From the bowl
    dye("Moonlight", 0x8f9fc4, 0xeaf1ff, 0x66749a),
    dye("Lilac ash", 0x7a6d90, 0xcfc2de, 0x5a4d70),
    dye("Blossom", 0xc0587c, 0xffc2d2, 0x8f3f5e),
    dye("Cherry", 0x6c0f24, 0xdf2f45, 0x4a0d1c),
    dye("Wine", 0x35102a, 0x8c2b56, 0x2c0e22),
    dye("Tangerine", 0xc2410f, 0xffa13a, 0x7e2f10),
    dye("Mint", 0x3c9a88, 0xb6f3d8, 0x2c6c62),
    dye("Bottle", 0x0c3a34, 0x2f8f6c, 0x0d2c28),
    dye("Lagoon", 0x0f4a70, 0x3cc4d6, 0x123a54),
    dye("Cobalt", 0x142a78, 0x4a82f0, 0x14235a),
    dye("Violet", 0x3a1c7a, 0x9a6cf0, 0x2c185a),
    dye("Dusk", 0x26265c, 0xf08a8a, 0x26224c),
    dye("Frost", 0xe6eaf2, 0x74bcec, 0x7288a4),
    dye("Wick", 0x231a20, 0xffa63a, 0x241a1e),
];

/// How many of them grow by themselves.
pub const GROWN: usize = 10;
