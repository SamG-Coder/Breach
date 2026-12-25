//! From picks to somebody: every number looked up once, and then the order in which a person is
//! put together.

use super::faces::{self, Parts, Whole};
use super::frames::{nine, Frame};
use super::hairs::{self, Salon};
use super::rows;
use super::skin::{Dye, Tone, DYES, TONES};
use super::{extras, hats, outfits, work, Looks, Slot};
use crate::body::*;
use crate::head::{Face, Hair, Ink};
use crate::math::*;
use crate::mesh::*;
use glam::Vec3;

/// What somebody has on.
#[derive(Clone, Copy)]
pub enum Dress {
    Day { look: u8, skirt: bool, dye: u32, trainers: bool },
    Night { outfit: u8, dyes: [u32; 3] },
}

pub struct Person {
    pub frame: Frame,
    pub tone: &'static Tone,
    pub face: Face,
    pub cut: u8,
    pub dye: &'static Dye,
    pub way: u8,
    pub streak: &'static Dye,
    pub long: f32,
    pub full: f32,
    pub beard: u8,
    pub ears: u8,
    pub horns: u8,
    pub eyes: u8,
    pub mask: u8,
    pub rings: u8,
    pub neck: u8,
    pub aid: bool,
    pub hat: u8,
    pub dress: Dress,
}

impl Person {
    pub fn of(l: &Looks) -> Person {
        if l.slot == Slot::You {
            let mut p = Person::of(&Looks::from_badge(l));
            p.aid = l.get("aid") > 0;
            p.dress = Dress::Day { look: l.get("outfit"), skirt: l.get("bottoms") > 0, dye: rows::MUTED[l.get("dye") as usize].1[0], trainers: l.get("shoes") > 0 };
            return p;
        }
        let g = |k: &str| l.get(k);
        let s = |k: &str| nine(l.get(k));
        let (tone, dye) = (&TONES[g("skin") as usize], &DYES[g("hair.tint") as usize]);
        let whole = Whole {
            name: "",
            eyes: g("eyes"),
            trim: [g("eyes.size"), g("eyes.tilt"), g("eyes.soft")],
            brows: g("brows"),
            weight: g("brows.weight"),
            lashes: g("lashes"),
            mouth: g("mouth"),
            nose: g("nose"),
            big: g("nose.size"),
            jaw: g("jaw"),
            long: g("long"),
            cheeks: g("cheeks"),
            age: g("age"),
            lines: g("lines"),
            blush: g("blush"),
            iris: g("iris"),
            dark: 0,
        };
        let face = faces::face(&Parts {
            whole,
            tone,
            hair: dye,
            iris: g("iris"),
            odd: g("iris.other").checked_sub(1),
            pupil: g("pupil"),
            marks: [g("mark"), g("mark.more")],
            paint: rows::PAINTS[g("mark.tint") as usize].1[0],
            glow: g("eyes.glow") as f32 * 0.25,
        });
        let cloth = |k: &str| rows::CLOTHS[g(k) as usize].1[0];
        Person {
            frame: Frame::new(g("frame"), [s("build.height"), s("build.legs"), s("build.shoulders"), s("build.hips"), s("build.bulk")], g("build.curve") as f32 / 4.0),
            tone,
            face,
            cut: g("hair.cut"),
            dye,
            way: g("hair.way"),
            streak: &DYES[g("hair.streak") as usize],
            long: s("hair.long"),
            full: s("hair.full"),
            beard: g("beard"),
            ears: g("ears"),
            horns: g("horns"),
            eyes: g("wear.eyes"),
            mask: g("wear.face"),
            rings: g("wear.ears"),
            neck: g("wear.neck"),
            aid: false,
            hat: g("hat"),
            dress: Dress::Night { outfit: g("outfit"), dyes: [cloth("dye.a"), cloth("dye.b"), cloth("dye.c")] },
        }
    }

    /// What things are tied with: the third dye, or an elastic band from the bottom of a bag.
    pub fn accent(&self) -> Mat {
        match self.dress {
            Dress::Day { dye, .. } => cloth(faces::blend(dye, 0x2a2c36, 0.55)),
            Dress::Night { dyes, .. } => cloth(dyes[2]),
        }
    }

    pub fn features(&self) -> Features {
        let b = Body::new(self.frame.build);
        self.face.features(b.head(), b.build.head)
    }

    pub fn body(&self) -> Body {
        let mut b = Body::new(self.frame.build);
        b.coarse *= 1.16;
        b.rig.stance = self.frame.stance;
        // Ears that are not round are made elsewhere.
        let face = Face { ears: matches!(self.ears, 0 | 1 | 2 | 7), ear: [0.0, 0.62, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0][self.ears as usize], ..self.face };
        let from = b.mesh.verts.len();
        let solid = b.face(&face);
        let flesh = from..b.mesh.verts.len();
        extras::ears(&mut b, self);
        let (hair_from, strings) = (b.mesh.verts.len(), b.rig.chains.len());
        if hats::shows_hair(self.hat) {
            let hair = Hair { root: self.dye.root, tip: self.dye.tip, streak: faces::blend(self.streak.tip, self.streak.root, 0.12), ..Hair::default() };
            let ribbon = self.accent();
            hairs::cut(&mut Salon { b: &mut b, hair, skin: self.tone.lit, long: self.long, full: self.full, way: self.way, ribbon }, self.cut);
            hats::press(&mut b, self.hat, hair_from, strings);
        }
        extras::beard(&mut b, self, &solid, flesh);
        extras::horns(&mut b, self);
        extras::worn(&mut b, self, &solid);
        hats::hat(&mut b, self);
        match self.dress {
            Dress::Day { look, skirt, dye, trainers } => work::dress(&mut b, self, look, skirt, dye, trainers),
            Dress::Night { outfit, dyes } => outfits::dress(&mut b, self, outfit, dyes),
        }
        b
    }

    pub fn scan(&self) -> Body {
        const PALE: u32 = 0xdfe3ea;
        let mut b = self.body();
        for v in &mut b.mesh.verts {
            // How dark something was is all that is left of it.
            let c = Vec3::from_array([0, 1, 2].map(|i| (v.v.color[i] as f32 / 255.0).powi(2)));
            let k = lerp(0.74, 1.0, c.dot(Vec3::new(0.2126, 0.7152, 0.0722)).sqrt().min(1.0));
            let m = v.v.mat[0] >> 5;
            let p = Mat::new(hex(PALE) * k, layer::NONE, 0.8).model(m);
            let c = p.pack_color(0.0);
            v.v.color[..3].copy_from_slice(&c[..3]);
            v.v.mat = p.pack_mat();
        }
        let ink = Ink { shade: 0x9aa1b0, line: 0x5a6070, blush: 0xc9ced8, gleam: 0xffffff, shine: 0 };
        let grey = Face { skin: PALE, ink: Some(ink), iris: [0x6a7182, 0xb8bfcc], odd: None, line: 0x5a6070, lips: 0xb4bac6, blush: 0.0, glow: 0.0, paint: 0x8a91a2, ..self.face };
        b.mesh.face = Some(grey.features(b.head(), b.build.head));
        b
    }
}
