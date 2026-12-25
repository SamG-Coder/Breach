//! The Long Avenue and the road that leads to it: every lamp Hal looks after.

use super::{along_road, ground};
use crate::market;
use crate::math::*;
use crate::scene::Inst;
use crate::terrain::{paths, place, AVENUE_HALF, END_R};
use crate::wild::Post;
use crate::world::Placer;
use glam::Vec2;
use std::ops::Range;

/// Which of `World::avenue` are which.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    /// Along the Avenue from its head, left and right in turn.
    pub avenue: Range<usize>,
    /// The eight at World's End, and the last one.
    pub end: Range<usize>,
    pub last: usize,
    /// Along the road from Tollbridge to the head of the Avenue, left and right in turn, the first ones at
    /// the bridge. On Monday they come on from the far end.
    pub road: Range<usize>,
}

/// Metres between two pairs of lamps on the road.
pub const ROAD_STEP: f32 = 14.0;
pub const AVENUE_STEP: f32 = 15.0;
/// How high a lamp burns.
pub const BURNS: f32 = 2.75;

/// Where the lamps stand.
pub fn lamps() -> (Vec<Vec2>, Rows) {
    let [a, b] = place::AVENUE;
    let u = (b - a).normalize();
    let mut all = vec![];
    let pairs = ((a.distance(b) - 18.0) / AVENUE_STEP) as i32;
    for i in 0..=pairs {
        all.extend([-1.0f32, 1.0].map(|s| a + u * (10.0 + AVENUE_STEP * i as f32) + u.perp() * s * (AVENUE_HALF - 1.1)));
    }
    let avenue = 0..all.len();
    let turn = Vec2::from_angle(u.to_angle());
    all.extend((0..8).map(|i| place::WORLDS_END + turn.rotate(Vec2::from_angle((i as f32 + 0.5) / 8.0 * TAU)) * (END_R - 5.0)));
    let end = avenue.end..all.len();
    let last = all.len();
    all.push(place::WORLDS_END + u * (END_R - 5.5));
    // The road: from the far end of the bridge up to where the Avenue begins.
    let road = &paths()[1];
    let long: f32 = road.pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut m = 40.0;
    while m < long - 38.0 {
        let (q, d) = along_road(1, m);
        all.extend([-1.0f32, 1.0].map(|s| q + d.perp() * s * (road.half_width + 1.1)));
        m += ROAD_STEP;
    }
    let rows = Rows { avenue, end, last, road: last + 1..all.len() };
    (all, rows)
}

pub(crate) fn build(p: &mut Placer) {
    let (at, rows) = lamps();
    let post = p.model("avenue lamp", market::lamp_post(true), 900.0);
    for (i, q) in at.iter().enumerate() {
        let g = p.ground(*q);
        let (_, off) = ground::on_avenue(*q);
        let _ = (i, off);
        p.lib.place(post, Inst::new(g, q.x, 1.0));
        p.post(g, 0.22, 3.0);
        p.w.avenue.push(Post { pos: g, radius: 0.22, height: BURNS });
    }
    p.w.rows = rows;
}
