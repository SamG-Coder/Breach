//! Everybody by name, everything they carry, and the garments they have in common.

use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

pub(crate) use crate::standins::villager;

/// Where the grip of a weapon on somebody's back is, seen from the chest.
pub const BACK: Vec3 = Vec3::new(0.128, 0.225, 0.134);

/// Things carried in the hand or on the back, modelled point up around the grip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Gear {
    /// The first longblade: honest, dented.
    Long0,
    /// A longblade from Joss Ferrow.
    Long1,
    /// The longblade of Wicksteel.
    Long2,
    /// One of the first pair.
    Twin0,
    /// One of a pair from Joss.
    Twin1,
    /// One of the pair of Wicksteel.
    Twin2,
    /// The first gavel: a fence post with ambitions.
    Gavel0,
    /// A gavel from Joss.
    Gavel1,
    /// The gavel of Wicksteel.
    Gavel2,
    /// The first pike.
    Pike0,
    /// A pike from Joss.
    Pike1,
    /// The pike of Wicksteel.
    Pike2,
    /// What the best player in the world carries.
    Vantage,
    /// The weapon of Kind Regards: a slim blade like a fountain pen.
    Pen,
    /// Somebody's front door, number 14, worn on the left arm.
    Door,
    /// A mace that used to be a door knocker.
    Knocker,
    /// A staff with a candle that never burns down.
    Candlestaff,
    /// Six metres of ash and brass: the pole of the Lamplighter, made for his size.
    Lamppole,
    /// A candle snuffer on a long handle.
    Snuff,
    /// What an Usher points at the way out with.
    Halberd,
    /// A hand lantern, lit.
    Lantern,
    /// An electric torch.
    Torch,
    /// A mug that says WORLD'S OKAYEST BOSS.
    Mug,
    /// A tray of snacks.
    Tray,
    /// A broom.
    Broom,
    /// The stamp of the department.
    OfficeStamp,
    /// A sticky note.
    Note,
    /// Chopsticks.
    Chopsticks,
    /// The visor. Worn on a head, not held.
    Visor,
    /// A visiting card: Kind Regards.
    Card,
    /// Addie: her body.
    CraneBody,
    /// One of her wings, spread to the right.
    CraneWing,
    /// Her neck and her head.
    CraneNeck,
    /// Her tail.
    CraneTail,
    /// Addie unfolded: one page, creased.
    Sheet,
}

pub const GEAR: &[Gear] = &[Gear::Long0, Gear::Long1, Gear::Long2, Gear::Twin0, Gear::Twin1, Gear::Twin2, Gear::Gavel0, Gear::Gavel1, Gear::Gavel2, Gear::Pike0, Gear::Pike1, Gear::Pike2, Gear::Vantage, Gear::Pen, Gear::Door, Gear::Knocker, Gear::Candlestaff, Gear::Lamppole, Gear::Snuff, Gear::Halberd, Gear::Lantern, Gear::Torch, Gear::Mug, Gear::Tray, Gear::Broom, Gear::OfficeStamp, Gear::Note, Gear::Chopsticks, Gear::Visor, Gear::Card, Gear::CraneBody, Gear::CraneWing, Gear::CraneNeck, Gear::CraneTail, Gear::Sheet];

/// What a script may put into somebody's hand.
pub const HELD: [(Gear, &str); 11] = [
    (Gear::Lantern, "lantern"),
    (Gear::Torch, "torch"),
    (Gear::Mug, "mug"),
    (Gear::Tray, "tray"),
    (Gear::Broom, "broom"),
    (Gear::OfficeStamp, "stamp"),
    (Gear::Note, "note"),
    (Gear::Chopsticks, "chopsticks"),
    (Gear::Visor, "visor"),
    (Gear::Card, "card"),
    (Gear::Sheet, "sheet"),
];

/// What people have with them unless somebody says otherwise.
pub fn carries(who: Who) -> Option<Gear> {
    Some(match who {
        Who::Quiet => Gear::Knocker,
        Who::Regards => Gear::Pen,
        Who::Wick => Gear::Candlestaff,
        Who::Vantage => Gear::Vantage,
        Who::Hal => Gear::Lamppole,
        Who::Snuffer => Gear::Snuff,
        Who::Usher | Who::HeadUsher => Gear::Halberd,
        _ => return None,
    })
}
/// And in the other hand.
pub fn carries_left(who: Who) -> Option<Gear> {
    (who == Who::Quiet).then_some(Gear::Door)
}

/// How tall somebody has to be, in metres, whatever the mesh says. Everybody else is as tall as they are made.
pub fn height(who: Who) -> Option<f32> {
    (who == Who::Hal).then_some(5.0)
}

/// Whether it is so long that one carries it with the head up, on the back as well.
pub fn long(g: Gear) -> bool {
    matches!(g, Gear::Pike0 | Gear::Pike1 | Gear::Pike2 | Gear::Candlestaff | Gear::Lamppole | Gear::Snuff | Gear::Halberd | Gear::Broom)
}

/// Length from the grip, for trails and hit tests.
pub fn reach(g: Gear) -> f32 {
    match g {
        Gear::Long0 => 0.84,
        Gear::Long1 => 0.92,
        Gear::Long2 => 0.98,
        Gear::Twin0 => 0.62,
        Gear::Twin1 => 0.66,
        Gear::Twin2 => 0.70,
        Gear::Gavel0 => 0.95,
        Gear::Gavel1 => 1.05,
        Gear::Gavel2 => 1.15,
        Gear::Pike0 => 1.30,
        Gear::Pike1 => 1.40,
        Gear::Pike2 => 1.50,
        Gear::Vantage => 1.25,
        Gear::Pen => 1.05,
        Gear::Door => 0.60,
        Gear::Knocker => 0.72,
        Gear::Candlestaff => 0.90,
        Gear::Lamppole => 1.55,
        Gear::Snuff => 1.10,
        Gear::Halberd => 1.45,
        Gear::Lantern => 0.30,
        Gear::Torch => 0.30,
        Gear::Mug => 0.30,
        Gear::Tray => 0.30,
        Gear::Broom => 0.90,
        Gear::OfficeStamp => 0.30,
        Gear::Note => 0.30,
        Gear::Chopsticks => 0.30,
        Gear::Visor => 0.30,
        Gear::Card => 0.30,
        Gear::CraneBody => 0.30,
        Gear::CraneWing => 0.30,
        Gear::CraneNeck => 0.30,
        Gear::CraneTail => 0.30,
        Gear::Sheet => 0.30,
    }
}

/// Weapons are modelled point up, with the grip at the origin.
pub fn gear(g: Gear) -> SkinMesh {
    let mut b = Builder::new();
    crate::people::things::build(g, &mut b);
    let mut m = b.finish().rigid(0);
    m.ink();
    m
}

pub(crate) struct Top {
    pub g: f32,
    pub female: f32,
    /// How far down the forearm the sleeve goes; 0 stops at the elbow.
    pub sleeve: f32,
    pub cuff: f32,
    /// No sleeves at all.
    pub bare: bool,
}

/// Torso and sleeves, ending under the belt.
pub(crate) fn top(b: &Body, k: &Top) -> Field {
    let mut f = Field::default();
    b.torso(&mut f, k.g, k.female);
    if !k.bare {
        b.sleeves(&mut f, k.g * 0.7, k.cuff, k.sleeve);
    } else {
        for s in 0..2 {
            f.carve(b.j(ARM[s]) + v3(SIDE[s] * 0.052, -0.020, 0.0), v3(0.080, 0.112, 0.2), Quat::from_rotation_z(SIDE[s] * 0.12), 0.010);
        }
    }
    let h = b.j(HIPS);
    f.carve_block(v3(0.0, h.y - 0.200, 0.0), v3(0.17 * b.build.hips.max(b.build.bulk), 0.17, 0.4), Quat::IDENTITY, 0.004);
    f
}
/// The lower end of a long shirt on somebody who sits down: a shell round both thighs, `upto`
/// a part of the way to the knee.
pub(crate) fn lap(b: &Body, g: f32, upto: f32) -> Field {
    let mut f = Field::default();
    let k = b.build.bulk;
    f.ball(HIPS, b.j(HIPS) + v3(0.0, -0.030, 0.006), v3(0.130 * b.build.hips.max(k * 0.92) + g, 0.092 + g, 0.104 * k + g), 0.05);
    let mut end = 0.0;
    for s in 0..2 {
        let (t, n) = (b.j(THIGH[s]), b.j(SHIN[s]));
        let e = t.lerp(n, upto + 0.1);
        end = t.lerp(n, upto).y;
        f.limb(THIGH[s], t + v3(0.0, -0.01, 0.0), e, 0.084 * k + g, 0.066 * k + g + 0.010, 0.07);
        f.ball(THIGH[s], t + v3(0.0, -0.02, 0.040), v3(0.074, 0.082, 0.070) * k + g, 0.05);
    }
    for s in 0..2 {
        let e = b.j(THIGH[s]).lerp(b.j(SHIN[s]), upto);
        f.push(Solid::Limb { a: e + v3(0.0, 0.070, 0.0), b: e - v3(0.0, 0.200, 0.0), ra: 0.050 * k + g * 0.6, rb: 0.076 * k + g * 0.6 }, THIGH[s], 0.004, true);
    }
    f.carve_block(v3(0.0, end - 0.300, 0.0), v3(0.6, 0.300, 0.6), Quat::IDENTITY, 0.004);
    f
}
pub(crate) fn legs(b: &Body, g: f32) -> Field {
    let mut f = Field::default();
    b.legs(&mut f, g);
    f
}
#[allow(dead_code)]
pub(crate) fn arms(b: &Body, from: f32) -> Field {
    let mut f = Field::default();
    let k = b.build.bulk;
    for s in 0..2 {
        let (a, e, w) = (b.j(ARM[s]), b.j(FORE[s]), b.j(HAND[s]));
        if from < 1.0 {
            f.ball(CLAV[s], a + v3(-SIDE[s] * 0.022, 0.0, 0.0), v3(0.050, 0.052, 0.050) * k, 0.03);
            f.ball(ARM[s], a.lerp(e, 0.12), v3(0.054, 0.062, 0.055) * k, 0.03);
            f.limb(ARM[s], a.lerp(e, from), e, 0.048 * k, 0.041 * k, 0.03);
            f.ball(ARM[s], a.lerp(e, 0.55) + v3(0.0, 0.0, -0.012), v3(0.044, 0.070, 0.046) * k, 0.03);
        }
        // Under a sleeve there is nothing to see, and nothing that could show through it.
        let hidden = (from - 1.0).max(0.0);
        f.limb(FORE[s], e.lerp(w, hidden), w, lerp(0.040, 0.030, hidden) * k, 0.029 * k, 0.03);
        if hidden == 0.0 {
            f.ball(FORE[s], e.lerp(w, 0.28), v3(0.043, 0.062, 0.043) * k, 0.03);
        }
    }
    f
}
pub(crate) fn belt(b: &mut Body, f: &Field, dy: f32, w: f32, m: Mat, buckle: Option<Mat>) {
    let c = b.j(HIPS);
    let k = b.build.hips.max(b.build.bulk);
    b.band(f, &ring(c, c.y + dy, Vec2::new(0.17, 0.14) * k, 0.0, 1.0, 36), w, 0.006, 0.0015, m);
    if let Some(m) = buckle {
        b.buckle(f, c + v3(0.0, dy, -0.18 * k), w * 0.52, w * 0.60, 0.010, m);
    }
}
pub(crate) fn skirt(b: &mut Body, from: f32, to: f32, hem: f32, flare: f32, over: f32, m: Mat, trim: Option<(Mat, f32)>) {
    skirt_with(b, from, to, hem, flare, over, m, trim, Cord::folds(m.tint(0.42), 0.0030, (9.0 * (to - from)).ceil() as usize));
}
/// The same with something stitched on it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn skirt_with(b: &mut Body, from: f32, to: f32, hem: f32, flare: f32, over: f32, m: Mat, trim: Option<(Mat, f32)>, cords: Vec<Cord>) {
    let k = b.build.hips.max(b.build.bulk);
    let wrap = to - from > 0.99;
    let span = to - from;
    b.skirt(&Skirt {
        from,
        to,
        top: 0.026,
        hem,
        // Close to the waist, so that nobody looks down into it.
        r0: Vec2::new(0.136 * b.build.hips.max(b.build.bulk * 0.92) + 0.018, 0.104 * b.build.bulk + 0.026) + over,
        r1: Vec2::new(0.178 + flare, 0.160 + flare) * k.sqrt() + over * 1.6,
        folds: 1.2,
        cols: (32.0 * span) as usize + 4,
        strings: (12.0 * span).ceil() as usize + if wrap { 0 } else { 1 },
        links: 4,
        wrap,
        clear: over * 2.8,
        stiff: 4.5,
        wind: 0.35,
        outside: m,
        inside: m.tint(0.5),
        trim,
        rag: 0.0,
        cords,
    });
}
#[allow(dead_code)]
pub(crate) fn hands(b: &mut Body, c: u32, curl: f32) {
    hands_from(b, c, curl, 0.35);
}
/// Hands and as much of the forearm as comes out of the sleeve.
#[allow(dead_code)]
pub(crate) fn hands_from(b: &mut Body, c: u32, curl: f32, from: f32) {
    palms(b, c, curl, from, 0.0049);
}
/// The same, as fine as asked for: nobody holds a goblin's hand up to the camera.
pub(crate) fn palms(b: &mut Body, c: u32, curl: f32, from: f32, voxel: f32) {
    let mut f = Field::default();
    for s in 0..2 {
        b.hand(&mut f, s, curl, 0.0, 0);
        b.hand(&mut f, s, curl, 0.0, 1);
        let (e, w, k) = (b.j(FORE[s]), b.j(HAND[s]), b.build.bulk);
        f.limb(FORE[s], e.lerp(w, from), w, lerp(0.041, 0.029, from) * k, 0.029 * k, 0.02);
    }
    b.wear(&f, voxel, 0.008, &|_, _| skin(c));
}
/// Cloth or leather laid over the front, from the chest to the knees, with something drawn
/// on it: spots on the net, or cords.
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(crate) fn apron(b: &mut Body, under: &Field, top: f32, hem: f32, w: (f32, f32), m: Mat, trim: Mat, net: (usize, usize), shade: fn(f32, f32) -> f32, cords: &[Cord]) {
    let h = b.j(HIPS);
    let y0 = h.y + top;
    b.sheet(
        &Sheet { parent: HIPS, cols: net.0, rows: net.1, strings: &[0.02, 0.26, 0.5, 0.74, 0.98], links: 4, hold: (top - 0.01) / (y0 - hem), stiff: 5.0, drag: 3.0, gravity: 0.8, wind: 0.3, keep: Keep::Legs(0.004), outside: m, inside: m.tint(0.6), trim: Some((trim, 0.003)), size: Vec2::new(0.5, 0.8), flip: true, shade, cords, ..Sheet::default() },
        &|u, v| {
            let y = lerp(y0, hem, v);
            // Bib above the belt, wide below it.
            let a = PI + (u - 0.5) * 2.0 * lerp(w.0, w.1, smoothstep(h.y + 0.10, h.y + 0.02, y));
            let q = y.max(h.y - 0.08);
            let (p, n) = project(under, v3(h.x + a.sin() * 0.36, q, h.z + a.cos() * 0.36));
            let p = p + n * 0.011;
            let low = q - y;
            v3(p.x * (1.0 + 0.30 * low), y, p.z - 0.05 * low)
        },
    );
}
const DARK_SOLE: u32 = 0x1c1712;
pub(crate) fn sole() -> Mat {
    Mat::hex(DARK_SOLE, layer::NONE, 0.9)
}
pub(crate) fn gold() -> Mat {
    steel(0xc79a45, 0.32)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Who {
    /// You, at nine in the morning.
    You,
    /// You, at nine in the evening.
    Avatar,
    /// Next desk: headphones, a cardigan two sizes too big, sticky notes.
    Nell,
    /// Team lead: rolled sleeves, a tie that gave up at ten, a mug.
    Dom,
    /// The intern: dyed hair, a lanyard full of pins, a cardigan of many colours.
    Tam,
    /// The caretaker of the evening: overall, white beard, a torch on his belt.
    Halvard,
    /// From Accounts.
    Gwen,
    /// From Claims.
    Osman,
    /// From Legal.
    Bea,
    /// Behind the counter of the noodle bar.
    Sol,
    /// Big Quiet: an enormous knight with a door for a shield.
    Quiet,
    /// Kind Regards: a grey coat, gloves, perfect manners.
    Regards,
    /// wickwatcher: small, robes, a rucksack of notes.
    Wick,
    /// Vantage, level 99: everything money and time can get.
    Vantage,
    /// A passer-by with too many belts.
    Passer0,
    /// A passer-by in a robe that sweeps the street.
    Passer1,
    /// A passer-by in full plate and flip-flops.
    Passer2,
    /// A passer-by with a hat like a mushroom.
    Passer3,
    /// A passer-by who has bought every dye there is.
    Passer4,
    /// A passer-by who began this morning.
    Passer5,
    /// The binder: old, a lens over one eye, fingers full of glue.
    Oona,
    /// The smith: a huge woman with a very small hammer.
    Joss,
    /// Mother Quince, who keeps the inn and remembers every bed.
    Quince,
    /// Corporal Pym, who keeps the notice board and counts things.
    Pym,
    /// Five metres of patience: a long dark coat, brass buttons, small lanterns on the brim of his hat, and the face of somebody one knows.
    Hal,
    /// An imp with a candle for a head, which steals light.
    Wickling,
    /// The one that shouts at the others and carries the snuffer.
    Snuffer,
    /// Hollow armour in livery that shows people out of the Archive.
    Usher,
    /// The same, with epaulettes.
    HeadUsher,
}

impl Who {
    /// What scripts, windows and tools call them.
    pub fn key(self) -> &'static str {
        ALL.iter().find(|w| w.0 == self).map_or("", |w| w.1)
    }
    pub fn from_key(k: &str) -> Option<Who> {
        ALL.iter().find(|w| w.1 == k).map(|w| w.0)
    }
    /// Empty armour, more or less.
    pub fn hollow(self) -> bool {
        matches!(self, Who::Usher | Who::HeadUsher)
    }
}

/// The first two are the ones that may change: the renderer keeps room for them.
pub const ALL: &[(Who, &str)] = &[
    (Who::You, "you"),
    (Who::Avatar, "avatar"),
    (Who::Nell, "nell"),
    (Who::Dom, "dom"),
    (Who::Tam, "tam"),
    (Who::Halvard, "halvard"),
    (Who::Gwen, "gwen"),
    (Who::Osman, "osman"),
    (Who::Bea, "bea"),
    (Who::Sol, "sol"),
    (Who::Quiet, "quiet"),
    (Who::Regards, "regards"),
    (Who::Wick, "wick"),
    (Who::Vantage, "vantage"),
    (Who::Passer0, "passer0"),
    (Who::Passer1, "passer1"),
    (Who::Passer2, "passer2"),
    (Who::Passer3, "passer3"),
    (Who::Passer4, "passer4"),
    (Who::Passer5, "passer5"),
    (Who::Oona, "oona"),
    (Who::Joss, "joss"),
    (Who::Quince, "quince"),
    (Who::Pym, "pym"),
    (Who::Hal, "hal"),
    (Who::Wickling, "wickling"),
    (Who::Snuffer, "snuffer"),
    (Who::Usher, "usher"),
    (Who::HeadUsher, "headusher"),
];

pub fn make(who: Who) -> Body {
    let mut b = dress(who);
    b.mesh.verts.shrink_to_fit();
    b.mesh.ink();
    b
}

fn dress(who: Who) -> Body {
    match who {
        Who::You => crate::looks::body(crate::looks::Slot::You),
        Who::Avatar => crate::looks::body(crate::looks::Slot::Avatar),
        Who::Nell => crate::people::office::nell(),
        Who::Dom => crate::people::office::dom(),
        Who::Tam => crate::people::office::tam(),
        Who::Halvard => crate::people::office::halvard(),
        Who::Gwen => crate::people::office::gwen(),
        Who::Osman => crate::people::office::osman(),
        Who::Bea => crate::people::office::bea(),
        Who::Sol => crate::people::office::sol(),
        Who::Quiet => crate::people::players::quiet(),
        Who::Regards => crate::people::players::regards(),
        Who::Wick => crate::people::players::wick(),
        Who::Vantage => crate::people::players::vantage(),
        Who::Passer0 => crate::people::players::passer0(),
        Who::Passer1 => crate::people::players::passer1(),
        Who::Passer2 => crate::people::players::passer2(),
        Who::Passer3 => crate::people::players::passer3(),
        Who::Passer4 => crate::people::players::passer4(),
        Who::Passer5 => crate::people::players::passer5(),
        Who::Oona => crate::people::town::oona(),
        Who::Joss => crate::people::town::joss(),
        Who::Quince => crate::people::town::quince(),
        Who::Pym => crate::people::town::pym(),
        Who::Hal => crate::people::hal::hal(),
        Who::Wickling => crate::monsters::folk::wickling(),
        Who::Snuffer => crate::monsters::folk::snuffer(),
        Who::Usher => crate::monsters::folk::usher(),
        Who::HeadUsher => crate::monsters::folk::headusher(),
    }
}
