//! What the ground of the Marches is like, place by place: the colour of its grass and how tall it
//! stands, and how much red rock, pages, ash and paving there is. The renderer reads it from two small maps
//! (`Terrain::land`), the terrain and the planting ask here.

use crate::math::*;
use crate::terrain::{place, AVENUE_HALF, LAND, VERGE_HALF, WORLD};
use glam::{Vec2, Vec3};

/// The ground in one place.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    /// Colour of the grass, linear. The shader lays it on in three pots: this one, a paler and a deeper.
    pub grass: Vec3,
    /// How tall it stands: 1 is knee-high.
    pub tall: f32,
    /// Rock in red, ochre and white layers instead of pale stone.
    pub red: f32,
    /// Pages lying about instead of leaves.
    pub pages: f32,
    /// Slate and heather.
    pub ash: f32,
    /// Cobbles.
    pub paved: f32,
}

/// The steppe, which is what there is wherever nothing else is.
impl Default for Ground {
    fn default() -> Self {
        Ground { grass: Vec3::new(0.590, 0.385, 0.088), tall: 1.0, red: 0.0, pages: 0.0, ash: 0.0, paved: 0.0 }
    }
}

impl Ground {
    /// As the two maps hold it: colour (gamma 2) and height, then the four kinds.
    pub fn pack(&self) -> [[u8; 4]; 2] {
        let c = self.grass;
        [[c.x, c.y, c.z].map(|v| unorm8(v.max(0.0).sqrt())), [self.red, self.pages, self.ash].map(unorm8)]
            .into_iter()
            .zip([self.tall * 0.5, self.paved])
            .map(|(a, w)| [a[0], a[1], a[2], unorm8(w)])
            .collect::<Vec<_>>()
            .try_into()
            .expect("two of them")
    }
    fn to(self, o: Ground, k: f32) -> Ground {
        let f = |a: f32, b: f32| lerp(a, b, k);
        Ground { grass: self.grass.lerp(o.grass, k), tall: f(self.tall, o.tall), red: f(self.red, o.red), pages: f(self.pages, o.pages), ash: f(self.ash, o.ash), paved: f(self.paved, o.paved) }
    }
}

/// Places that everybody knows, from which one can walk everywhere.
pub const KNOWN: [Vec2; 8] = [
    place::LANDFALL,
    place::TOLL,
    Vec2::new(-115.9, 200.9),
    place::PAPERWOOD,
    place::CUT,
    place::ARCHIVE,
    Vec2::new(80.0, 40.0),
    place::WORLDS_END,
];

/// Where many people stand about: middle, how far it is trodden, and how far it is bare.
pub const TRODDEN: [(Vec2, f32, f32); 9] = [
    (Vec2::new(0.0, 4.0), 66.0, 44.0),
    (Vec2::new(0.0, 46.0), 58.0, 40.0),
    (Vec2::new(74.0, 38.0), 27.0, 17.0),
    (place::TOLL, 22.0, 13.0),
    (Vec2::new(-115.9, 200.9), 11.0, 6.0),
    (place::PAPERWOOD, 10.0, 3.0),
    (place::CUT, 24.0, 18.0),
    (place::ARCHIVE, 27.0, 19.0),
    (place::WORLDS_END, 37.0, 30.5),
];

/// How far `p` lies along the Avenue, and how far beside the middle of it.
pub fn on_avenue(p: Vec2) -> (f32, f32) {
    let [a, b] = place::AVENUE;
    let u = (b - a).normalize();
    ((p - a).dot(u), (p - a).perp_dot(u))
}

/// The country of the red table: 1 on it and at its foot, 0 elsewhere.
fn redness(p: Vec2) -> f32 {
    let along = smoothstep(-250.0, -190.0, p.x);
    along * smoothstep(-168.0, -214.0, p.y) * smoothstep(-478.0, -452.0, p.y)
}

pub fn at(p: Vec2) -> Ground {
    // Nothing on a map this small has a hard edge, but none of them is a ruler's either.
    let q = p + Vec2::new(noise2(p.x / 57.0, p.y / 57.0, 611), noise2(p.x / 57.0, p.y / 57.0, 612)) * 16.0;
    let v = Vec3::new;
    let steppe = Ground::default();
    let mut g = steppe;
    // Far away the gold turns into umber.
    g = g.to(Ground { grass: v(0.430, 0.265, 0.092), tall: 0.8, ..steppe }, smoothstep(640.0, 1300.0, p.length()));
    // The rise of Landfall: as tall as it gets.
    g = g.to(Ground { grass: v(0.680, 0.425, 0.072), tall: 1.62, ..steppe }, smoothstep(230.0, 130.0, q.distance(Vec2::new(-340.0, 330.0))));
    // Low fields behind the gorge, where there is water in the ground.
    let low = smoothstep(420.0, 250.0, q.distance(Vec2::new(150.0, 160.0))) * smoothstep(-40.0, 30.0, q.y);
    g = g.to(Ground { grass: v(0.400, 0.385, 0.092), tall: 0.86, ..steppe }, low * 0.85);
    // The salt meadows along the causeway.
    let (along, off) = on_avenue(q);
    let salt = smoothstep(120.0, 60.0, off.abs()) * smoothstep(40.0, 140.0, along) * smoothstep(490.0, 440.0, along);
    g = g.to(Ground { grass: v(0.330, 0.350, 0.150), tall: 0.95, ..steppe }, salt * 0.9);
    // Dry ground under the red table, and red rock.
    let red = redness(q);
    g = g.to(Ground { grass: v(0.520, 0.285, 0.098), tall: 0.55, red: 1.0, ..steppe }, red);
    // The moor.
    let moor = smoothstep(-452.0, -482.0, q.y) * smoothstep(-300.0, -190.0, q.x);
    g = g.to(Ground { grass: v(0.262, 0.228, 0.205), tall: 0.62, ash: 1.0, ..steppe }, moor);
    // Paperwood.
    let wood = smoothstep(196.0, 150.0, q.distance(place::PAPERWOOD));
    g = g.to(Ground { grass: v(0.640, 0.520, 0.270), tall: 0.60, pages: 1.0, ..steppe }, wood);
    // Paving: the square of the town, the Avenue and its end.
    let (along, off) = on_avenue(p);
    let road = smoothstep(AVENUE_HALF + 2.0, AVENUE_HALF - 2.0, off.abs()) * smoothstep(-4.0, 1.0, along) * smoothstep(482.0, 470.0, along);
    let end = smoothstep(32.0, 28.0, p.distance(place::WORLDS_END));
    let square = smoothstep(24.0, 17.0, q.distance(Vec2::new(0.0, 20.0)));
    g.paved = g.paved.max(road).max(end).max(square);
    g
}

/// Both maps, as `Terrain` keeps them.
pub fn maps() -> [Vec<[u8; 4]>; 2] {
    let cell = WORLD / LAND as f32;
    let all = (0..LAND * LAND).map(|k| at((Vec2::new((k % LAND) as f32, (k / LAND) as f32) + 0.5) * cell - WORLD * 0.5).pack());
    let (a, b) = all.map(|[a, b]| (a, b)).unzip();
    [a, b]
}

/// How well anything grows, by what people and the wind do to it.
pub fn growth(p: Vec2) -> f32 {
    let (along, off) = on_avenue(p);
    let road = smoothstep(AVENUE_HALF, AVENUE_HALF + 1.5, off.abs()).max(smoothstep(-2.0, -6.0, along)).max(smoothstep(466.0, 480.0, along));
    // On the bank the grass comes back.
    let verge = lerp(0.62, 1.0, smoothstep(VERGE_HALF - 5.0, VERGE_HALF + 3.0, off.abs()));
    let red = redness(p);
    let wood = smoothstep(180.0, 120.0, p.distance(place::PAPERWOOD));
    road * verge * lerp(1.0, 0.45, red) * lerp(1.0, 0.72, wood)
}

/// Where a single tree may stand: out on the dry open ground, never where it would be in the way.
pub fn lonely(p: Vec2) -> f32 {
    let (along, off) = on_avenue(p);
    let clear = smoothstep(60.0, 90.0, off.abs()).max(smoothstep(0.0, -60.0, along));
    clear * smoothstep(120.0, 170.0, p.distance(place::THRESHOLD)) * smoothstep(30.0, 60.0, p.distance(place::LANDFALL)) * smoothstep(-470.0, -455.0, p.y).max(0.25) * (1.0 - redness(p))
}

/// How thick the trees stand, 0 to 1. `n` is noise as wide as a grove.
pub fn wood(p: Vec2, n: f32) -> f32 {
    let d = p.distance(place::PAPERWOOD);
    let paper = smoothstep(182.0, 138.0, d + n * 46.0) * smoothstep(23.0, 33.0, d);
    // Everywhere else they keep together in groves, and leave the view alone.
    let open = smoothstep(150.0, 190.0, d)
        * smoothstep(300.0, 420.0, p.distance(Vec2::new(-260.0, 330.0)))
        * smoothstep(120.0, 170.0, p.distance(place::THRESHOLD))
        * (1.0 - redness(p))
        * smoothstep(-455.0, -430.0, p.y).max(smoothstep(-640.0, -700.0, p.y));
    let (along, off) = on_avenue(p);
    let avenue = smoothstep(34.0, 60.0, off.abs()).max(smoothstep(-10.0, -40.0, along));
    paper.max(smoothstep(0.24, 0.40, n) * 0.85 * open * avenue)
}
