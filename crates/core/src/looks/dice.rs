//! Luck, with taste.

use super::{rows, Looks, Pick, Slot};
use crate::math::*;

type Preset = (&'static str, &'static [(&'static str, u8)]);

static DAY: [Preset; 1] = [("As it is", &[])];
static NIGHT: [Preset; 1] = [("As it is", &[])];

pub fn presets(s: Slot) -> &'static [Preset] {
    match s {
        Slot::You => &DAY,
        Slot::Avatar => &NIGHT,
    }
}

pub fn throw(l: &mut Looks, r: &mut Rng, wanted: &dyn Fn(&str) -> bool) {
    for (i, row) in rows(l.slot).iter().enumerate() {
        if wanted(row.page) {
            let n = row.pick.count() as usize;
            l.picks[i] = if let Pick::Slide(..) = row.pick { (n / 2) as u8 } else { r.below(n) as u8 };
        }
    }
}

pub fn kin(l: &Looks, seed: u64) -> Looks {
    let mut l = l.clone();
    throw(&mut l, &mut Rng::new(seed), &|p| p == "Face");
    l
}
