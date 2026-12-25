//! The seventeen stretches of the week, one file each, with its script beside it.
//!
//! How to write one: `docs/ARCHITECTURE.md` has the contract, [`super::flow`] the trait, [`super::staging`]
//! the words for people, places and fights, [`super::talk`] the format of the scripts. Any of these files
//! is an example; `mon_day.rs` has a little of everything by day, `mon_night.rs` at night.
//!
//! The pattern: an enum of steps ([`steps!`](super::flow::steps)), a [`Chain`](super::flow::Chain) that knows
//! where we are. `begin` puts everybody where they are at that step, and may be called at any of them.
//! `step` sets a step up in its first picture and waits for what ends it. `goal` says what to do, `offers`
//! what there is to press E for, `cue` hears scripts and windows.

pub mod clip;
pub mod create;
pub mod free;
pub mod fri_day;
pub mod fri_night;
pub mod mon_day;
pub mod mon_home;
pub mod mon_night;
pub mod sat;
pub mod thu_dawn;
pub mod thu_day;
pub mod thu_night;
pub mod tue_day;
pub mod tue_night;
pub mod wed_day;
pub mod wed_night;
pub mod wed_supper;

/// What every one of them needs, or will.
#[allow(unused_imports)]
mod kit {
    pub use super::super::cine::{cue, Cine, On, Take};
    pub use super::super::data::{Breed, Thing};
    pub(super) use super::super::flow::{keeps, steps};
    pub use super::super::flow::{Chain, Day, Goal, Offers, Part, Steps, Stretch};
    pub use super::super::folk::{Habit, IDLE};
    pub use super::super::hero::Act;
    pub use super::super::windows::Offer;
    pub use super::super::{Game, Note};
    pub use crate::anim::Move;
    pub use crate::cast::{Gear, Who};
    pub use crate::math::*;
    pub use crate::scene::{DrawList, Env};
    pub use glam::Vec3;
}
