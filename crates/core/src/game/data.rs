//! The rulebook: creatures and how they fight, things, weapons, numbers.
//!
//! Still thin: the blows of everybody here are the plain ones of the engine, and nobody has composure
//! by class yet. The law is `docs/FIGHTING.md`.

use crate::anim::{Move, WolfMove};
use crate::beast::Kind;
use crate::cast::{Gear, Who};
use crate::fx::Elem;
use crate::monsters::giants;
use super::week::Disc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Breed {
    /// Living ink: common, red, gold.
    Blot,
    RedBlot,
    GoldBlot,
    /// Wolves folded out of paper, and the one that leads them.
    Crease,
    Dogear,
    /// A tollhouse that turns out to be somebody.
    Toll,
    /// Drawers, drawers, drawers.
    Registrar,
    Usher,
    HeadUsher,
    /// Imps that steal light, and the one that shouts at them.
    Wickling,
    Snuffer,
    /// A man in a grey coat. An enemy once, at one's side later.
    Regards,
    /// The Last Lamplighter.
    Hal,
    /// Friends, who fight at one's side.
    Quiet,
    Wick,
}

pub const BREEDS: [Breed; 15] = [
    Breed::Blot,
    Breed::RedBlot,
    Breed::GoldBlot,
    Breed::Crease,
    Breed::Dogear,
    Breed::Toll,
    Breed::Registrar,
    Breed::Usher,
    Breed::HeadUsher,
    Breed::Wickling,
    Breed::Snuffer,
    Breed::Regards,
    Breed::Hal,
    Breed::Quiet,
    Breed::Wick,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    Man(Move),
    Beast(WolfMove),
    Hop,
}

/// What an attack covers, measured from the attacker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Area {
    Cone { r: f32, half: f32 },
    Circle { r: f32, ahead: f32 },
    Lane { len: f32, half: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    None,
    /// A ring of force along the ground: jump it.
    Wave,
    /// Throws something heavy.
    Boulder,
    /// Calls the pack.
    Howl,
    /// Something falls around the target.
    Spears,
    /// Is gone, and stands behind.
    Blink,
}

/// One attack.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub anim: Anim,
    /// Playback speed of the move.
    pub rate: f32,
    /// Distances at which it is used.
    pub reach: (f32, f32),
    pub area: Area,
    /// Times the attack power.
    pub dmg: f32,
    /// How far it may carry the attacker.
    pub lunge: f32,
    pub leap: f32,
    /// Shown on the ground while it winds up.
    pub mark: bool,
    pub parry: bool,
    /// Knocks people off their feet.
    pub heavy: bool,
    pub weight: f32,
    pub extra: Extra,
    /// Goes straight on into this attack of the same list.
    pub then: Option<u8>,
    /// What Addie calls out.
    pub call: &'static str,
}

const BLOW: Blow = Blow {
    anim: Anim::Hop,
    rate: 1.0,
    reach: (0.0, 3.0),
    area: Area::Circle { r: 1.1, ahead: 0.0 },
    dmg: 1.0,
    lunge: 0.0,
    leap: 0.0,
    mark: false,
    parry: true,
    heavy: false,
    weight: 1.0,
    extra: Extra::None,
    then: None,
    call: "",
};

pub struct Info {
    pub name: &'static str,
    /// What stands under the name of a great one, and one fact about it.
    pub sub: &'static str,
    pub odds: &'static str,
    pub kind: Kind,
    pub gear: Option<Gear>,
    /// How big it is compared to its mesh, or, for whoever has two legs, how tall in metres.
    pub size: f32,
    pub radius: f32,
    pub height: f32,
    pub hp: f32,
    pub atk: f32,
    pub def: f32,
    /// Composure: how much it takes to breach it.
    pub poise: f32,
    pub xp: u32,
    pub coin: u32,
    /// Prowling and hunting speeds.
    pub walk: f32,
    pub run: f32,
    pub sight: f32,
    /// Seconds between attacks.
    pub pause: (f32, f32),
    pub boss: bool,
    pub weak: Option<Elem>,
    pub tough: Option<Elem>,
    pub drop: Option<(Thing, f32)>,
    pub blows: &'static [Blow],
}

impl Breed {
    pub fn key(self) -> &'static str {
        ["blot", "redblot", "goldblot", "crease", "dogear", "toll", "registrar", "usher", "headusher", "wickling", "snuffer", "regards", "hal", "quiet", "wick"][self as usize]
    }
    pub fn from_key(s: &str) -> Option<Breed> {
        BREEDS.into_iter().find(|b| b.key() == s)
    }
    pub fn info(self) -> &'static Info {
        &INFO[self as usize]
    }
}

const BLOT_BLOWS: &[Blow] = &[Blow { reach: (0.0, 3.6), area: Area::Circle { r: 1.05, ahead: 0.0 }, lunge: 3.4, leap: 1.25, call: "It crouches first.", ..BLOW }];
const RED_BLOWS: &[Blow] = &[Blow { reach: (0.0, 4.2), area: Area::Circle { r: 1.7, ahead: 0.0 }, lunge: 4.0, leap: 1.6, mark: true, dmg: 1.2, call: "It splashes. Leave the circle.", ..BLOW }];
const CREASE_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Beast(WolfMove::Bite), rate: 0.95, reach: (0.0, 2.3), area: Area::Cone { r: 2.0, half: 0.7 }, lunge: 1.1, weight: 1.2, call: "Paper has teeth.", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Pounce), rate: 0.92, reach: (2.4, 6.5), area: Area::Circle { r: 1.15, ahead: 0.7 }, dmg: 1.25, lunge: 6.0, leap: 0.9, call: "It leaps.", ..BLOW },
];
const DOGEAR_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Beast(WolfMove::Bite), rate: 0.9, reach: (0.0, 3.2), area: Area::Cone { r: 3.0, half: 0.75 }, lunge: 1.6, weight: 1.0, then: Some(1), call: "Two bites. Left, then right.", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Bite), rate: 1.25, reach: (0.0, 3.6), area: Area::Cone { r: 3.0, half: 0.75 }, lunge: 1.8, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Pounce), rate: 0.85, reach: (3.0, 10.0), area: Area::Circle { r: 2.0, ahead: 0.6 }, dmg: 1.5, lunge: 9.0, leap: 1.7, mark: true, heavy: true, weight: 1.3, call: "That is one fold.", ..BLOW },
    Blow { anim: Anim::Beast(WolfMove::Tail), rate: 0.9, reach: (0.0, 3.4), area: Area::Circle { r: 3.2, ahead: 0.0 }, dmg: 1.1, mark: true, weight: 0.7, call: "All the way round.", ..BLOW },
];
const TOLL_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Punch), rate: 0.62, reach: (0.0, 5.0), area: Area::Lane { len: 5.4, half: 1.1 }, lunge: 1.4, dmg: 1.0, mark: true, heavy: true, call: "Straight ahead. Not you.", ..BLOW },
    Blow { anim: Anim::Man(Move::Slam), rate: 0.60, reach: (0.0, 5.5), area: Area::Circle { r: 3.1, ahead: 2.3 }, dmg: 1.4, mark: true, heavy: true, parry: false, weight: 1.1, extra: Extra::Wave, call: "Both arms. Jump what comes after.", ..BLOW },
    Blow { anim: Anim::Man(Move::Stomp), rate: 0.70, reach: (0.0, 4.0), area: Area::Circle { r: 3.0, ahead: 0.8 }, dmg: 1.0, mark: true, parry: false, weight: 0.8, extra: Extra::Wave, call: "Jump.", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.55, reach: (0.0, 5.0), area: Area::Cone { r: 5.0, half: 1.3 }, dmg: 1.0, mark: true, heavy: true, weight: 0.8, call: "The barrier!", ..BLOW },
];
const REGISTRAR_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slam), rate: 0.60, reach: (0.0, 5.5), area: Area::Circle { r: 3.1, ahead: 2.3 }, dmg: 1.4, mark: true, heavy: true, parry: false, weight: 1.1, extra: Extra::Wave, call: "He is filing you.", ..BLOW },
    Blow { anim: Anim::Man(Move::Throw), rate: 0.72, reach: (7.0, 30.0), area: Area::Circle { r: 0.0, ahead: 0.0 }, dmg: 1.2, parry: false, weight: 1.2, extra: Extra::Boulder, call: "A drawer!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.55, reach: (0.0, 5.0), area: Area::Cone { r: 5.0, half: 1.3 }, dmg: 1.0, mark: true, heavy: true, weight: 0.8, call: "All of A to M!", ..BLOW },
    Blow { anim: Anim::Man(Move::CastBoth), rate: 0.80, reach: (4.0, 40.0), area: Area::Circle { r: 0.0, ahead: 0.0 }, dmg: 0.8, parry: false, weight: 0.9, extra: Extra::Spears, call: "Loose pages. Keep moving.", ..BLOW },
];
const USHER_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.55, reach: (0.0, 3.8), area: Area::Lane { len: 3.4, half: 0.45 }, lunge: 1.6, dmg: 1.1, weight: 1.4, call: "He points at the way out.", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.80, reach: (0.0, 2.8), area: Area::Cone { r: 2.9, half: 1.2 }, dmg: 0.9, weight: 0.8, call: "Wide.", ..BLOW },
];
const HEADUSHER_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.38, reach: (0.0, 2.9), area: Area::Cone { r: 2.8, half: 0.95 }, lunge: 1.4, then: Some(1), call: "Three of them, all alike.", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.44, reach: (0.0, 3.4), area: Area::Cone { r: 2.8, half: 0.95 }, lunge: 1.2, weight: 0.0, then: Some(2), ..BLOW },
    Blow { anim: Anim::Man(Move::Slash3), rate: 0.46, reach: (0.0, 3.4), area: Area::Lane { len: 3.0, half: 0.6 }, dmg: 1.3, lunge: 1.0, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.60, reach: (2.4, 5.2), area: Area::Lane { len: 3.6, half: 0.5 }, dmg: 1.2, lunge: 3.0, weight: 0.9, call: "This way, please.", ..BLOW },
];
const WICKLING_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.42, reach: (0.0, 2.2), area: Area::Cone { r: 1.7, half: 0.9 }, lunge: 1.0, call: "It wants the light, not you.", ..BLOW },
    Blow { anim: Anim::Man(Move::LeapSlash), rate: 0.95, reach: (2.6, 5.5), area: Area::Circle { r: 1.1, ahead: 0.8 }, dmg: 1.3, lunge: 4.8, leap: 1.1, call: "From above.", ..BLOW },
];
const SNUFFER_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.72, reach: (0.0, 3.2), area: Area::Circle { r: 1.7, ahead: 1.6 }, dmg: 1.4, lunge: 1.2, mark: true, heavy: true, call: "Not on the flame!", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.75, reach: (0.0, 3.4), area: Area::Cone { r: 3.0, half: 1.3 }, lunge: 0.8, call: "Wide.", ..BLOW },
];
const REGARDS_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.62, reach: (0.0, 2.8), area: Area::Cone { r: 2.4, half: 0.95 }, lunge: 1.5, then: Some(1), weight: 1.4, call: "After you, he says.", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.66, reach: (0.0, 3.2), area: Area::Cone { r: 2.4, half: 0.95 }, lunge: 1.3, weight: 0.0, then: Some(2), ..BLOW },
    Blow { anim: Anim::Man(Move::Slash3), rate: 0.62, reach: (0.0, 3.2), area: Area::Lane { len: 2.9, half: 0.6 }, dmg: 1.2, lunge: 1.2, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.60, reach: (2.0, 6.0), area: Area::Lane { len: 3.8, half: 0.5 }, dmg: 1.2, lunge: 3.4, weight: 1.2, call: "Long. Very polite.", ..BLOW },
];
const HAL_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Slash1), rate: 0.34, reach: (0.0, 6.5), area: Area::Cone { r: 6.2, half: 1.05 }, lunge: 2.0, then: Some(1), call: "Two of them. Slow, and then not.", ..BLOW },
    Blow { anim: Anim::Man(Move::Slash2), rate: 0.38, reach: (0.0, 7.0), area: Area::Cone { r: 6.2, half: 1.05 }, lunge: 1.8, weight: 0.0, ..BLOW },
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.58, reach: (0.0, 7.5), area: Area::Lane { len: 8.0, half: 1.0 }, dmg: 1.5, lunge: 1.0, mark: true, heavy: true, call: "Left or right. Not back.", ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.62, reach: (0.0, 7.0), area: Area::Cone { r: 6.8, half: 1.6 }, dmg: 1.2, lunge: 0.8, mark: true, call: "The whole pole!", ..BLOW },
    Blow { anim: Anim::Man(Move::Thrust), rate: 0.60, reach: (4.0, 12.0), area: Area::Lane { len: 7.5, half: 0.8 }, dmg: 1.4, lunge: 5.0, heavy: true, weight: 1.1, call: "The hook!", ..BLOW },
];
/// Friends are careful with everybody but the enemy.
const QUIET_BLOWS: &[Blow] = &[
    Blow { anim: Anim::Man(Move::Overhead), rate: 0.70, reach: (0.0, 3.0), area: Area::Circle { r: 1.6, ahead: 1.4 }, dmg: 1.4, lunge: 1.6, heavy: true, ..BLOW },
    Blow { anim: Anim::Man(Move::Sweep), rate: 0.75, reach: (0.0, 3.0), area: Area::Cone { r: 2.8, half: 1.2 }, lunge: 0.8, ..BLOW },
];
const WICK_BLOWS: &[Blow] = &[Blow { anim: Anim::Man(Move::Thrust), rate: 0.70, reach: (0.0, 4.0), area: Area::Lane { len: 3.6, half: 0.5 }, lunge: 1.0, dmg: 0.8, ..BLOW }];

const fn who(w: Who) -> Kind {
    Kind::Person(w)
}

const COMMON: Info = Info {
    name: "",
    sub: "",
    odds: "",
    kind: Kind::Blot(0),
    gear: None,
    size: 1.0,
    radius: 0.45,
    height: 0.6,
    hp: 60.0,
    atk: 10.0,
    def: 0.0,
    poise: 22.0,
    xp: 20,
    coin: 4,
    walk: 1.2,
    run: 3.4,
    sight: 13.0,
    pause: (1.0, 2.2),
    boss: false,
    weak: None,
    tough: None,
    drop: None,
    blows: BLOT_BLOWS,
};

static INFO: [Info; 15] = [
    Info { name: "Blot", weak: Some(Elem::Light), drop: Some((Thing::Ink, 0.6)), ..COMMON },
    Info { name: "Red Blot", kind: Kind::Blot(1), size: 1.25, radius: 0.55, height: 0.75, hp: 120.0, atk: 14.0, poise: 34.0, xp: 42, coin: 9, blows: RED_BLOWS, drop: Some((Thing::Ink, 0.9)), ..COMMON },
    Info { name: "Gold Blot", kind: Kind::Blot(2), size: 1.1, hp: 90.0, atk: 8.0, xp: 120, coin: 60, run: 6.2, drop: Some((Thing::Ink, 1.0)), ..COMMON },
    Info { name: "Crease", kind: Kind::Crease(0), size: 1.0, radius: 0.5, height: 1.0, hp: 130.0, atk: 14.0, def: 1.0, poise: 36.0, xp: 48, coin: 8, walk: 1.5, run: 7.4, sight: 20.0, pause: (1.2, 2.8), weak: Some(Elem::Fire), drop: Some((Thing::Paper, 0.6)), blows: CREASE_BLOWS, ..COMMON },
    Info {
        name: "Dogear",
        sub: "Three folds, then he lies flat",
        odds: "Turned down one page too many.",
        kind: Kind::Crease(2),
        size: 1.9,
        radius: 1.0,
        height: 1.9,
        hp: 1500.0,
        atk: 19.0,
        def: 4.0,
        poise: 130.0,
        xp: 420,
        coin: 90,
        walk: 1.6,
        run: 8.2,
        sight: 28.0,
        pause: (0.9, 1.9),
        boss: true,
        weak: Some(Elem::Fire),
        drop: Some((Thing::Paper, 1.0)),
        blows: DOGEAR_BLOWS,
        ..COMMON
    },
    Info {
        name: "The Toll Keeper",
        sub: "None shall pass who has not paid",
        odds: "Eats what one owes him.",
        kind: Kind::Giant(giants::TOLL),
        size: 4.2,
        radius: 1.25,
        height: 4.2,
        hp: 900.0,
        atk: 15.0,
        def: 6.0,
        poise: 110.0,
        xp: 300,
        coin: 70,
        walk: 1.0,
        run: 2.6,
        sight: 24.0,
        pause: (1.0, 2.0),
        boss: true,
        drop: Some((Thing::Wax, 1.0)),
        blows: TOLL_BLOWS,
        ..COMMON
    },
    Info {
        name: "The Registrar",
        sub: "In opening hours he loses nothing",
        odds: "Has never misplaced a visitor.",
        kind: Kind::Giant(giants::REGISTRAR),
        size: 5.0,
        radius: 1.5,
        height: 5.0,
        hp: 2600.0,
        atk: 24.0,
        def: 9.0,
        poise: 190.0,
        xp: 900,
        coin: 160,
        walk: 1.1,
        run: 2.8,
        sight: 34.0,
        pause: (0.9, 1.8),
        boss: true,
        drop: Some((Thing::Wax, 1.0)),
        blows: REGISTRAR_BLOWS,
        ..COMMON
    },
    Info { name: "Usher", kind: who(Who::Usher), gear: Some(Gear::Halberd), size: 1.95, radius: 0.45, height: 1.95, hp: 230.0, atk: 20.0, def: 4.0, poise: 52.0, xp: 96, coin: 14, run: 4.4, sight: 17.0, pause: (1.1, 2.4), drop: Some((Thing::Wax, 0.3)), blows: USHER_BLOWS, ..COMMON },
    Info { name: "Head Usher", kind: who(Who::HeadUsher), gear: Some(Gear::Halberd), size: 2.2, radius: 0.5, height: 2.2, hp: 620.0, atk: 23.0, def: 6.0, poise: 90.0, xp: 260, coin: 40, run: 4.8, sight: 19.0, pause: (1.0, 2.0), drop: Some((Thing::Wax, 1.0)), blows: HEADUSHER_BLOWS, ..COMMON },
    Info { name: "Wickling", kind: who(Who::Wickling), size: 1.15, radius: 0.36, height: 1.15, hp: 110.0, atk: 14.0, def: 1.0, poise: 30.0, xp: 52, coin: 7, walk: 1.4, run: 5.0, sight: 18.0, drop: Some((Thing::Wax, 0.5)), blows: WICKLING_BLOWS, ..COMMON },
    Info { name: "Snuffer", kind: who(Who::Snuffer), gear: Some(Gear::Snuff), size: 1.7, radius: 0.5, height: 1.7, hp: 420.0, atk: 19.0, def: 4.0, poise: 80.0, xp: 180, coin: 26, walk: 1.2, run: 4.2, sight: 18.0, drop: Some((Thing::Ash, 1.0)), blows: SNUFFER_BLOWS, ..COMMON },
    Info {
        name: "Kind Regards",
        sub: "Nothing personal",
        odds: "Has a card for everybody.",
        kind: who(Who::Regards),
        gear: Some(Gear::Pen),
        size: 1.84,
        radius: 0.4,
        height: 1.84,
        hp: 1100.0,
        atk: 20.0,
        def: 8.0,
        poise: 120.0,
        xp: 300,
        coin: 0,
        walk: 1.6,
        run: 6.4,
        sight: 34.0,
        pause: (0.7, 1.5),
        boss: true,
        blows: REGARDS_BLOWS,
        ..COMMON
    },
    Info {
        name: "The Last Lamplighter",
        sub: "On duty",
        odds: "Relieved so far: nobody.",
        kind: who(Who::Hal),
        gear: Some(Gear::Lamppole),
        size: 5.0,
        radius: 1.1,
        height: 5.0,
        hp: 60000.0,
        atk: 34.0,
        def: 30.0,
        poise: 420.0,
        xp: 0,
        coin: 0,
        walk: 1.6,
        run: 4.6,
        sight: 60.0,
        pause: (0.8, 1.7),
        boss: true,
        blows: HAL_BLOWS,
        ..COMMON
    },
    Info { name: "Big Quiet", kind: who(Who::Quiet), gear: Some(Gear::Knocker), size: 2.1, radius: 0.55, height: 2.1, hp: 900.0, atk: 22.0, def: 14.0, poise: 160.0, xp: 0, coin: 0, run: 5.6, sight: 20.0, pause: (0.9, 1.8), blows: QUIET_BLOWS, ..COMMON },
    Info { name: "wickwatcher", kind: who(Who::Wick), gear: Some(Gear::Candlestaff), size: 1.6, radius: 0.36, height: 1.6, hp: 420.0, atk: 16.0, def: 4.0, poise: 60.0, xp: 0, coin: 0, run: 5.4, sight: 20.0, pause: (1.0, 2.0), blows: WICK_BLOWS, ..COMMON },
];

/// What one can have in one's pockets at night.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Thing {
    Draught,
    Ink,
    Paper,
    Wax,
    Ash,
    /// To the bed by the window. It is only borrowed.
    Key,
    /// What the Unmaker's drawer had in it, and what Joss makes Wicksteel of.
    Wicksteel,
}

pub const THINGS: [Thing; 7] = [Thing::Draught, Thing::Ink, Thing::Paper, Thing::Wax, Thing::Ash, Thing::Key, Thing::Wicksteel];

impl Thing {
    pub fn key(self) -> &'static str {
        ["draught", "ink", "paper", "wax", "ash", "key", "wicksteel"][self as usize]
    }
    pub fn from_key(k: &str) -> Option<Thing> {
        THINGS.into_iter().find(|t| t.key() == k)
    }
    pub fn name(self) -> &'static str {
        ["Draught", "Ink", "Folded paper", "Sealing wax", "Lamp ash", "Key to the bed by the window", "Wicksteel"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "Red, warm, not wine.",
            "Still a little annoyed.",
            "It remembers having been a wolf.",
            "Broken once already.",
            "From lamps that have done their time.",
            "Borrowed. She counts them.",
            "Cold, and it hums the way a lamp does.",
        ][self as usize]
    }
}

pub struct Weapon {
    pub name: &'static str,
    pub gear: Gear,
    pub atk: f32,
    pub text: &'static str,
}

const fn weapon(name: &'static str, gear: Gear, atk: f32, text: &'static str) -> Weapon {
    Weapon { name, gear, atk, text }
}

/// For each discipline the first one, the one from Joss, and the one of Wicksteel.
pub const WEAPONS: [[Weapon; 3]; 4] = [
    [weapon("Dented longblade", Gear::Long0, 10.0, "Honest."), weapon("Ferrow longblade", Gear::Long1, 17.0, "Straight, for once."), weapon("Wicksteel longblade", Gear::Long2, 28.0, "It hums near lamps.")],
    [weapon("Two dented blades", Gear::Twin0, 8.0, "Not a pair. Neighbours."), weapon("Ferrow twins", Gear::Twin1, 14.0, "She has measured your hands."), weapon("Wicksteel twins", Gear::Twin2, 23.0, "They hum in thirds.")],
    [weapon("Fence post", Gear::Gavel0, 14.0, "With ambitions."), weapon("Ferrow gavel", Gear::Gavel1, 23.0, "For closing arguments."), weapon("Wicksteel gavel", Gear::Gavel2, 38.0, "It hums, and then it doesn't.")],
    [weapon("Boat hook", Gear::Pike0, 10.0, "It has never seen a boat."), weapon("Ferrow pike", Gear::Pike1, 17.0, "Longer than it looks."), weapon("Wicksteel pike", Gear::Pike2, 28.0, "It hums at the far end.")],
];

pub fn weapon_of(d: Disc, tier: usize) -> &'static Weapon {
    &WEAPONS[d as usize][tier.min(2)]
}

/// Key, name, and what it is good for.
pub const STATS: [(&str, &str, &str); 6] = [
    ("vigour", "Vigour", "More health."),
    ("breath", "Breath", "Longer before you are out of it."),
    ("strength", "Strength", "Every blow lands harder."),
    ("swiftness", "Swiftness", "Every blow comes sooner."),
    ("craft", "Craft", "Arts do more."),
    ("luck", "Luck", "A wider weak side, a fuller coin."),
];
/// Points for every level.
pub const POINTS: u32 = 3;
/// Nobody gets further than this in one week.
pub const TOP: u32 = 40;

pub fn xp_for(lvl: u32) -> u32 {
    40 + 26 * lvl + 6 * lvl * lvl
}

/// Before a blow lands, a guard that goes up within these seconds is a parry; a nod at the office
/// has the same window. Written down once, for both.
pub const PARRY: f32 = 0.19;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_line_up() {
        for (i, b) in BREEDS.iter().enumerate() {
            assert_eq!(*b as usize, i);
            assert_eq!(Breed::from_key(b.key()), Some(*b));
            let info = b.info();
            assert!(info.blows.iter().any(|x| x.weight > 0.0), "{} never attacks", info.name);
            assert!(!info.boss || !info.sub.is_empty() && info.odds.split_whitespace().count() <= 8, "{} needs a line for its card", info.name);
            for x in info.blows {
                if let Some(n) = x.then {
                    assert!((n as usize) < info.blows.len(), "{}", info.name);
                }
            }
        }
        for (i, t) in THINGS.iter().enumerate() {
            assert_eq!(*t as usize, i);
            assert_eq!(Thing::from_key(t.key()), Some(*t));
        }
    }
}
