//! The land of the Marches as a heightfield: a plan drawn by hand (how high the country lies, where
//! it breaks off into the sea, the gorge, the red table with the Cut in it, the great step behind it
//! all), roughened by noise, worn down by simulated rain, then cut with a knife where there are
//! cliffs, and levelled wherever somebody has to stand.
//!
//! +X is east, +Z is south. The sea lies at [`SEA`], far below everything one can walk on.

use crate::marches::ground;
use crate::math::*;
use glam::{Vec2, Vec3};

/// World edge length in metres.
pub const WORLD: f32 = 4096.0;
/// Height samples per side.
pub const GRID: usize = 2048;
/// Metres between height samples.
pub const CELL: f32 = WORLD / GRID as f32;
/// Biome map samples per side.
pub const BIOME: usize = 1024;
/// Samples per side of the two maps that say what the ground is like.
pub const LAND: usize = 512;
/// Height of the sea, and of the river that runs into it.
pub const SEA: f32 = -31.0;

const SEED: u32 = 7331;

/// Named places. The rest of the game refers to these rather than coordinates.
pub mod place {
    use glam::Vec2;
    pub const LANDFALL: Vec2 = Vec2::new(-330.0, 360.0);
    /// Middle of the bridge, and the way over it towards the town.
    pub const TOLLBRIDGE: Vec2 = Vec2::new(-130.0, 215.0);
    pub const OVER: Vec2 = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
    /// The round place before it, where one pays.
    pub const TOLL: Vec2 = Vec2::new(-151.9, 236.9);
    pub const THRESHOLD: Vec2 = Vec2::new(0.0, 20.0);
    /// Both ends of the broken wall above the town.
    pub const WALL: [Vec2; 2] = [Vec2::new(-120.0, -75.0), Vec2::new(130.0, -60.0)];
    pub const PAPERWOOD: Vec2 = Vec2::new(-340.0, -230.0);
    pub const CUT: Vec2 = Vec2::new(0.0, -340.0);
    pub const ARCHIVE: Vec2 = Vec2::new(130.0, -520.0);
    /// The Long Avenue, from its head at the east gate to World's End.
    pub const AVENUE: [Vec2; 2] = [Vec2::new(95.0, 40.0), Vec2::new(560.0, 110.0)];
    pub const WORLDS_END: Vec2 = Vec2::new(585.0, 112.0);

    /// Where the river comes over the step.
    pub const FALLS: Vec2 = Vec2::new(-552.0, 54.0);

    // Names of the last game that some of its rules still ask for.
    pub const START: Vec2 = LANDFALL;
    pub const VILLAGE: Vec2 = THRESHOLD;
    pub const LAKE: Vec2 = Vec2::new(900.0, 200.0);
    pub const FOREST: Vec2 = PAPERWOOD;
    pub const CAMP: Vec2 = CUT;
    pub const RUINS: Vec2 = ARCHIVE;
    pub const BRIDGE: Vec2 = TOLLBRIDGE;
    pub const MEADOW: Vec2 = Vec2::new(-345.0, 143.0);
}

/// Ground height of the levelled places.
pub const LANDFALL_Y: f32 = 57.0;
pub const TOLL_Y: f32 = 3.0;
/// The three terraces of the town, from the south to the foot of the wall.
pub const TERRACES: [f32; 3] = [5.0, 9.0, 13.0];
pub const AVENUE_Y: f32 = 9.0;
/// The ground beside the kerb of the Avenue.
pub const VERGE_Y: f32 = 8.4;
pub const PAPERWOOD_Y: f32 = 27.0;
pub const CUT_Y: f32 = 23.0;
pub const ARCHIVE_Y: f32 = 24.0;
/// Half the width of the Avenue up to its kerb, and up to the edge of the ground beside it.
pub const AVENUE_HALF: f32 = 8.0;
pub const VERGE_HALF: f32 = 17.0;
/// How far World's End reaches from its middle.
pub const END_R: f32 = 30.0;

/// Where the terraces of the town drop to the next, by z, and the ramps between them: middle, and
/// half the width.
pub const TERRACE_EDGES: [f32; 2] = [44.0, -2.0];
pub const RAMPS: [(f32, f32); 2] = [(-4.0, 3.2), (18.0, 3.2)];

/// Standing water: one corner, the other, its height, and whether it is ink. The sea lies under
/// everything; the land hides it wherever there is land.
pub const WATERS: [(Vec2, Vec2, f32, bool); 5] = [
    (Vec2::new(-24000.0, -24000.0), Vec2::new(30000.0, 24000.0), SEA, false),
    (Vec2::new(-326.0, -212.0), Vec2::new(-274.0, -176.0), PAPERWOOD_Y - 0.50, true),
    (Vec2::new(-424.0, -266.0), Vec2::new(-368.0, -214.0), PAPERWOOD_Y - 0.45, true),
    (Vec2::new(-376.0, -312.0), Vec2::new(-320.0, -272.0), PAPERWOOD_Y - 0.35, true),
    (Vec2::new(-286.0, -278.0), Vec2::new(-242.0, -238.0), PAPERWOOD_Y + 0.45, true),
];
/// Where the ground dips for them: middle, and the radii of the hollow.
const HOLLOWS: [(Vec2, Vec2); 4] = [
    (Vec2::new(-300.0, -193.0), Vec2::new(16.0, 9.0)),
    (Vec2::new(-396.0, -240.0), Vec2::new(17.0, 14.0)),
    (Vec2::new(-347.0, -292.0), Vec2::new(18.0, 10.0)),
    (Vec2::new(-264.0, -258.0), Vec2::new(12.0, 10.0)),
];

pub struct Path {
    pub pts: Vec<Vec2>,
    pub half_width: f32,
}

/// The roads: Landfall to the toll, the lamp road over the bridge to the head of the Avenue and the east
/// gate, west gate to Paperwood, from there round the red table to the north end of the Cut, north gate
/// through the Cut to the Archive, and the carter's track across the lamp road to the mill.
pub fn paths() -> Vec<Path> {
    let v = |half_width: f32, a: &[(f32, f32)]| Path { pts: smooth_path(&a.iter().map(|p| Vec2::new(p.0, p.1)).collect::<Vec<_>>(), 4.0), half_width };
    vec![
        v(1.9, &[(-330.0, 360.0), (-317.0, 322.0), (-336.0, 281.0), (-383.0, 251.0), (-401.0, 204.0), (-371.0, 157.0), (-316.0, 137.0), (-258.0, 157.0), (-207.0, 194.0), (-170.0, 230.0), (-151.9, 236.9)]),
        v(2.6, &[(-140.0, 225.0), (-120.0, 205.0), (-100.0, 193.0), (-74.0, 200.0), (-44.0, 227.0), (-6.0, 258.0), (38.0, 284.0), (84.0, 278.0), (114.0, 240.0), (126.0, 184.0), (121.0, 126.0), (106.0, 82.0), (88.0, 56.0), (74.0, 42.0), (54.0, 34.0)]),
        v(1.8, &[(-52.0, 20.0), (-78.0, 12.0), (-108.0, -10.0), (-152.0, -60.0), (-196.0, -112.0), (-248.0, -158.0), (-300.0, -206.0), (-340.0, -230.0)]),
        v(1.6, &[(-340.0, -230.0), (-362.0, -286.0), (-334.0, -350.0), (-266.0, -394.0), (-192.0, -436.0), (-110.0, -474.0), (-30.0, -484.0), (50.0, -466.0)]),
        v(1.7, &[(5.0, -56.0), (5.0, -86.0), (-4.0, -118.0), (-22.0, -152.0), (-14.0, -190.0), (-20.0, -230.0), (-8.0, -262.0), (-14.0, -300.0), (0.0, -340.0), (16.0, -376.0), (10.0, -412.0), (40.0, -450.0), (62.0, -476.0), (88.0, -498.0), (113.0, -510.0), (130.0, -520.0)]),
        v(1.5, &[(-46.0, 152.0), (18.0, 120.0), (64.0, 86.0), (86.0, 53.0), (91.0, 18.0), (120.0, -12.0), (166.0, -34.0)]),
    ]
}

/// The way of the river, from the west down to the sea.
pub fn river() -> Vec<Vec2> {
    smooth_path(&RIVER.map(Vec2::from), 8.0)
}

// ---------------------------------------------------------------------------- The plan

/// How high the country lies: x, z and metres. In between it is as high as whatever is near.
const COUNTRY: [(f32, f32, f32); 97] = [
    // Landfall on its rise, and the lower meadow along the gorge.
    (-330.0, 360.0, 57.0), (-420.0, 330.0, 59.0), (-470.0, 430.0, 62.0), (-380.0, 470.0, 58.0), (-280.0, 450.0, 54.0), (-225.0, 370.0, 47.0),
    (-240.0, 480.0, 44.0), (-130.0, 430.0, 26.0), (-110.0, 520.0, 26.0), (-390.0, 215.0, 38.0), (-336.0, 165.0, 28.0), (-262.0, 178.0, 18.0),
    (-196.0, 214.0, 9.0), (-146.0, 231.0, 3.0), (-90.0, 330.0, 7.0), (-20.0, 400.0, 8.0), (40.0, 480.0, 8.0), (-60.0, 480.0, 12.0),
    // Fields between the gorge, the town and the coast.
    (-100.0, 190.0, 3.0), (-50.0, 215.0, 3.2), (20.0, 250.0, 3.6), (80.0, 250.0, 4.2), (130.0, 200.0, 5.0), (130.0, 120.0, 6.0), (-60.0, 130.0, 4.0),
    (0.0, 120.0, 3.8), (60.0, 140.0, 4.0), (-130.0, 110.0, 8.0), (-190.0, 70.0, 15.0), (0.0, 20.0, 9.0), (95.0, 40.0, 8.0), (200.0, 0.0, 3.5),
    (200.0, 130.0, 3.0), (320.0, 10.0, 3.0), (320.0, 150.0, 2.4), (440.0, 20.0, 3.2), (450.0, 150.0, 2.8), (530.0, 60.0, 6.0), (585.0, 112.0, 8.4),
    (210.0, 330.0, 3.0), (270.0, 270.0, 2.6), (160.0, 400.0, 4.0),
    // Behind the wall, up to the foot of the red table.
    (0.0, -75.0, 14.0), (-120.0, -80.0, 17.0), (130.0, -70.0, 12.5), (0.0, -150.0, 15.0), (-100.0, -160.0, 19.0), (120.0, -150.0, 13.0), (250.0, -120.0, 9.0),
    (400.0, -120.0, 8.0), (480.0, -60.0, 7.0), (-20.0, -215.0, 17.0), (200.0, -200.0, 15.0), (420.0, -200.0, 13.0),
    // The moor.
    (0.0, -520.0, 31.0), (130.0, -520.0, 31.0), (-120.0, -500.0, 33.0), (-220.0, -420.0, 37.0), (260.0, -520.0, 30.0), (400.0, -520.0, 27.0), (500.0, -540.0, 26.0),
    // Paperwood and the hills round it.
    (-200.0, -70.0, 22.0), (-250.0, -20.0, 27.0), (-200.0, -180.0, 28.0), (-340.0, -230.0, 30.0), (-490.0, -230.0, 52.0), (-420.0, -90.0, 43.0), (-330.0, -60.0, 36.0),
    (-470.0, -10.0, 48.0), (-420.0, -400.0, 50.0), (-300.0, -430.0, 44.0), (-470.0, 150.0, 52.0),
    // Up on the step, and far away.
    (-620.0, -100.0, 64.0), (-620.0, -350.0, 68.0), (-580.0, 250.0, 66.0), (-580.0, 420.0, 68.0), (-600.0, 560.0, 64.0), (130.0, -640.0, 40.0), (-60.0, -660.0, 44.0),
    (300.0, -660.0, 38.0), (500.0, -680.0, 36.0), (-900.0, -300.0, 96.0), (-900.0, 200.0, 88.0), (-900.0, 600.0, 84.0), (-1400.0, -400.0, 140.0), (-1400.0, 300.0, 118.0),
    (-1400.0, 900.0, 104.0), (-1950.0, 0.0, 170.0), (-1950.0, 900.0, 150.0), (-1950.0, -1200.0, 210.0), (-1300.0, -1200.0, 185.0), (-600.0, -900.0, 104.0),
    (0.0, -900.0, 84.0), (400.0, -900.0, 60.0), (0.0, -1300.0, 132.0), (500.0, -1250.0, 92.0), (0.0, -1900.0, 196.0),
];

/// The edge of the cliffs, from the north round World's End to the south-west.
const COAST: [(f32, f32); 37] = [
    (900.0, -2300.0), (800.0, -1700.0), (700.0, -1250.0), (735.0, -900.0), (650.0, -700.0), (575.0, -560.0), (600.0, -420.0), (560.0, -290.0), (520.0, -180.0), (505.0, -60.0),
    (532.0, 18.0), (576.0, 62.0), (612.0, 86.0), (623.0, 112.0), (612.0, 139.0), (578.0, 162.0), (528.0, 182.0), (466.0, 212.0), (415.0, 264.0), (372.0, 330.0), (300.0, 372.0),
    (236.0, 420.0), (206.0, 470.0), (190.0, 520.0), (146.0, 546.0), (96.0, 524.0), (40.0, 530.0), (-40.0, 560.0), (-130.0, 552.0), (-230.0, 528.0), (-330.0, 530.0), (-430.0, 560.0),
    (-540.0, 650.0), (-700.0, 760.0), (-1000.0, 1010.0), (-1600.0, 1520.0), (-2300.0, 2100.0),
];
const RIVER: [(f32, f32); 17] = [
    (-2300.0, -420.0), (-1500.0, -250.0), (-1000.0, -90.0), (-720.0, 10.0), (-545.0, 56.0), (-420.0, 70.0), (-320.0, 80.0), (-240.0, 113.0), (-176.0, 169.0), (-130.0, 215.0),
    (-84.0, 261.0), (-38.0, 304.0), (14.0, 340.0), (62.0, 380.0), (104.0, 432.0), (142.0, 492.0), (172.0, 600.0),
];
/// Where the land steps up at the back of the Marches: from the south coast round to the north one.
const STEP: [(f32, f32); 24] = [
    (-545.0, 900.0), (-505.0, 560.0), (-498.0, 420.0), (-522.0, 300.0), (-506.0, 210.0), (-522.0, 120.0), (-552.0, 50.0), (-572.0, -30.0), (-560.0, -130.0), (-552.0, -250.0),
    (-506.0, -372.0), (-420.0, -466.0), (-306.0, -530.0), (-190.0, -574.0), (-70.0, -592.0), (40.0, -574.0), (130.0, -560.0), (218.0, -572.0), (330.0, -592.0), (450.0, -600.0),
    (560.0, -612.0), (720.0, -640.0), (900.0, -660.0), (1200.0, -660.0),
];
/// The rocky edge of the rise that Landfall lies on, from the ramp in the west to the sea.
const RISE: [(f32, f32); 9] = [(-404.0, 236.0), (-366.0, 243.0), (-318.0, 258.0), (-262.0, 280.0), (-214.0, 316.0), (-186.0, 366.0), (-176.0, 430.0), (-196.0, 500.0), (-190.0, 560.0)];
/// The red table, all the way round.
const TABLE: [(f32, f32); 22] = [
    (-168.0, -300.0), (-134.0, -246.0), (-60.0, -224.0), (30.0, -234.0), (96.0, -216.0), (170.0, -240.0), (262.0, -232.0), (330.0, -258.0), (410.0, -222.0), (500.0, -254.0), (640.0, -262.0),
    (680.0, -330.0), (640.0, -420.0), (480.0, -450.0), (400.0, -424.0), (300.0, -456.0), (210.0, -428.0), (120.0, -452.0), (40.0, -454.0), (-60.0, -440.0), (-140.0, -410.0), (-178.0, -360.0),
];
/// The canyon through it.
const CUT: [(f32, f32); 11] = [
    (-14.0, -190.0), (-20.0, -230.0), (-8.0, -262.0), (-14.0, -300.0), (0.0, -340.0), (16.0, -376.0), (10.0, -412.0), (40.0, -450.0), (56.0, -474.0), (76.0, -492.0), (90.0, -500.0),
];
/// Rocks and islands: x, z, how wide and how high above the water. The nearer ones stand like teeth.
const STACKS: [(f32, f32, f32, f32); 20] = [
    (664.0, 22.0, 8.0, 17.0), (704.0, 176.0, 11.0, 26.0), (752.0, 44.0, 13.0, 35.0), (640.0, -126.0, 13.0, 34.0), (690.0, -196.0, 19.0, 43.0), (842.0, -70.0, 18.0, 30.0),
    (930.0, 214.0, 17.0, 24.0), (612.0, 262.0, 9.0, 14.0), (520.0, 330.0, 12.0, 24.0), (430.0, 420.0, 9.0, 13.0), (330.0, 520.0, 14.0, 26.0), (-60.0, 640.0, 12.0, 20.0), (-300.0, 640.0, 16.0, 33.0),
    (1180.0, -560.0, 150.0, 58.0), (1330.0, -430.0, 70.0, 44.0), (1520.0, 520.0, 210.0, 50.0), (1760.0, -1250.0, 260.0, 96.0), (1080.0, 1010.0, 130.0, 40.0), (420.0, 1300.0, 160.0, 46.0), (1700.0, 1500.0, 220.0, 60.0),
];

/// A line across the land, with a circle round every few points of it, so that far places are told
/// apart quickly.
struct Line {
    pts: Vec<Vec2>,
    rings: Vec<(Vec2, f32)>,
}

/// How a point lies to a line: how far away, how far along it (in points), and on which side: 1 to the
/// right of whoever walks along it, -1 to the left.
#[derive(Clone, Copy, Debug)]
struct Near {
    d: f32,
    at: f32,
    side: f32,
}

impl Line {
    const LINK: usize = 8;

    fn new(pts: &[(f32, f32)], step: f32) -> Line {
        Line::through(smooth_path(&pts.iter().map(|p| Vec2::from(*p)).collect::<Vec<_>>(), step))
    }
    fn closed(pts: &[(f32, f32)], step: f32) -> Line {
        Line::new(&[pts, &pts[..1]].concat(), step)
    }
    fn through(pts: Vec<Vec2>) -> Line {
        let rings = (0..pts.len() - 1)
            .step_by(Self::LINK)
            .map(|i| {
                let part = &pts[i..(i + Self::LINK + 1).min(pts.len())];
                let c = part.iter().sum::<Vec2>() / part.len() as f32;
                (c, part.iter().map(|p| p.distance(c)).fold(0.0, f32::max))
            })
            .collect();
        Line { pts, rings }
    }
    fn len(&self) -> f32 {
        self.pts.len() as f32
    }
    fn near(&self, p: Vec2) -> Near {
        let first = (0..self.rings.len()).min_by(|a, b| p.distance_squared(self.rings[*a].0).total_cmp(&p.distance_squared(self.rings[*b].0))).unwrap_or(0);
        let mut best = Near { d: f32::MAX, at: 0.0, side: 1.0 };
        let link = |k: usize, best: &mut Near| {
            for i in k * Self::LINK..((k + 1) * Self::LINK).min(self.pts.len() - 1) {
                let (a, b) = (self.pts[i], self.pts[i + 1]);
                let (d, t) = seg_dist2(p, a, b);
                if d < best.d {
                    *best = Near { d, at: i as f32 + t, side: if (b - a).perp_dot(p - a) < 0.0 { -1.0 } else { 1.0 } };
                }
            }
        };
        link(first, &mut best);
        for (k, (c, r)) in self.rings.iter().enumerate() {
            if k != first && p.distance_squared(*c) < (best.d + r) * (best.d + r) {
                link(k, &mut best);
            }
        }
        best
    }
}

/// Goes along a row of cells and asks a line only where it could be nearer than `reach`: further away
/// the answer is `reach`, on the side one was on last.
struct Scan<'a> {
    line: &'a Line,
    reach: f32,
    rest: usize,
    last: Near,
}

impl Scan<'_> {
    fn at(&mut self, p: Vec2, cell: f32) -> Near {
        if self.rest > 0 {
            self.rest -= 1;
            return self.last;
        }
        let n = self.line.near(p);
        self.rest = ((n.d - self.reach) / cell).max(0.0) as usize;
        self.last = Near { d: n.d.min(self.reach), ..n };
        self.last
    }
}

struct Plan {
    coast: Line,
    river: Line,
    step: Line,
    rise: Line,
    table: Line,
    cut: Line,
}

impl Plan {
    fn new() -> Plan {
        Plan {
            coast: Line::new(&COAST, 10.0),
            river: Line::through(river()),
            step: Line::new(&STEP, 9.0),
            rise: Line::new(&RISE, 6.0),
            table: Line::closed(&TABLE, 7.0),
            cut: Line::new(&CUT, 5.0),
        }
    }
}

/// A kind of noise at every point of a row.
fn noise_of(at: &[Vec2], place: impl Fn(Vec2) -> Vec2, noise: impl Fn(&[f32], &[f32], &mut [f32])) -> Vec<f32> {
    let (x, y): (Vec<f32>, Vec<f32>) = at.iter().map(|p| place(*p).into()).unzip();
    let mut out = vec![0.0; at.len()];
    noise(&x, &y, &mut out);
    out
}

/// How high the country lies at `p`: the mean of what is near, by how near it is.
fn country(p: Vec2) -> f32 {
    let (mut sum, mut all) = (0.0, 0.0);
    for (x, z, y) in COUNTRY {
        let q = (p.x - x) * (p.x - x) + (p.y - z) * (p.y - z) + 900.0;
        let w = 1.0 / (q * q.sqrt());
        sum += y * w;
        all += w;
    }
    sum / all
}

/// Heights along a row before anything has been cut into them.
fn base_heights(row: &[Vec2]) -> Vec<f32> {
    let warp = |seed: u32| noise_of(row, |p| p / 420.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + seed, o));
    let warp: Vec<Vec2> = warp(11).into_iter().zip(warp(23)).map(Vec2::from).collect();
    let away = |p: Vec2| p.distance(Vec2::new(40.0, -60.0));
    let q: Vec<Vec2> = row.iter().zip(&warp).map(|(p, w)| *p + *w * lerp(14.0, 190.0, smoothstep(600.0, 1500.0, away(*p)))).collect();
    let hills = noise_of(&q, |q| q / 230.0, |x, y, o| fbm2_many(x, y, 5, 0.47, SEED, o));
    (0..row.len())
        .map(|i| {
            let h = country(q[i]);
            let h = h + hills[i] * ((h - 2.0) * 0.115).clamp(0.5, 44.0);
            // Far off the country rises in tables: hard layers on top, soft ones that have gone.
            let far = smoothstep(660.0, 980.0, away(row[i]));
            if far == 0.0 {
                return h;
            }
            let t = h / 27.0 + warp[i].x * 0.8;
            let f = t - t.floor();
            h + (smoothstep(0.42, 0.74, f) - f) * 27.0 * 0.92 * far
        })
        .collect()
}

/// A face of rock from `lo` up to `hi`, seen `k` of the way up. It climbs in layers: hard ones that
/// stand, and soft ones that lie back.
fn face(p: Vec2, lo: f32, hi: f32, k: f32) -> f32 {
    let y = lerp(lo, hi, k);
    if k <= 0.0 || k >= 1.0 {
        return y;
    }
    const LAYER: f32 = 9.5;
    let t = y / LAYER + noise2(p.x / 64.0, p.y / 64.0, SEED + 6) * 0.7;
    let f = t - t.floor();
    y + (smoothstep(0.34, 0.90, f) - f) * LAYER * 0.85 * smoothstep(0.0, 0.12, k) * smoothstep(1.0, 0.88, k)
}

impl Plan {
    /// Lets the ground sink a little towards every edge, before the rain: that is where it runs.
    fn soften(&self, row: &[Vec2], h: &mut [f32]) {
        let cell = row[1].x - row[0].x;
        let mut river = self.river.scan(70.0);
        let mut coast = self.coast.scan(60.0);
        for (p, h) in row.iter().zip(h) {
            *h -= 2.6 * smoothstep(66.0, 24.0, river.at(*p, cell).d);
            *h -= 2.2 * smoothstep(46.0, 6.0, coast.at(*p, cell).d);
        }
    }

    /// Cuts the cliffs: the red table and the Cut, the step behind it all, the edge of the rise, the bowl
    /// of Paperwood, the gorge, and at last the coast.
    fn cut(&self, row: &[Vec2], h: &mut [f32]) {
        let cell = row[1].x - row[0].x;
        let (mut table, mut step, mut rise) = (self.table.scan(64.0), self.step.scan(40.0), self.rise.scan(64.0));
        let (mut cut, mut river, mut coast) = (self.cut.scan(36.0), self.river.scan(84.0), self.coast.scan(66.0));
        for (p, out) in row.iter().zip(h) {
            let (p, mut h) = (*p, *out);
            let (t, s, r) = (table.at(p, cell), step.at(p, cell), rise.at(p, cell));
            let (c, g, sea) = (cut.at(p, cell), river.at(p, cell), coast.at(p, cell));
            let wood = p.distance(place::PAPERWOOD);
            // No edge is ever straight, but nobody has to know about that far from one.
            let near = t.d < 64.0 || s.d < 40.0 || r.d < 64.0 || c.d < 36.0 || g.d < 84.0 || sea.d < 66.0 || wood < 190.0;
            let (e1, e2) = if near { (fbm2(p.x / 70.0, p.y / 70.0, 3, 0.5, 501), fbm2(p.x / 19.0, p.y / 19.0, 2, 0.5, 502)) } else { (0.0, 0.0) };

            // The red table: a skirt of scree, then the wall.
            let m = -t.side * t.d + e1 * 13.0 + e2 * 3.4;
            if m > -46.0 {
                let top = 47.0 + 4.0 * fbm2(p.x / 150.0, p.y / 150.0, 3, 0.5, 77);
                if top > h {
                    h = face(p, h + 5.0 * smoothstep(-42.0, -5.0, m), top, smoothstep(-6.5, 6.5, m));
                }
            }
            if c.d < 36.0 {
                let half = canyon_half(c.at / self.cut.len(), p) + e2 * 1.1;
                let k = smoothstep(half + 6.5, half + 0.6, c.d);
                if k > 0.0 {
                    h = h.min(face(p, canyon_floor(c.at / self.cut.len()), h, 1.0 - k));
                }
            }
            // The step.
            let m = -s.side * s.d + e1 * 10.0 + e2 * 3.2;
            let lift = 16.0 + 3.0 * (p.x / 170.0).sin() + 2.5 * (p.y / 130.0).sin();
            h = face(p, h, h + lift, smoothstep(-6.0, 6.0, m));
            // The edge of the rise.
            if r.d < 64.0 {
                let ends = smoothstep(0.02, 0.15, r.at / self.rise.len()) * smoothstep(1.0, 0.86, r.at / self.rise.len());
                let low = smoothstep(-3.5, 3.5, -r.side * r.d + e1 * 7.0 + e2 * 2.6);
                h -= 10.0 * ends * low * smoothstep(62.0, 14.0, r.d);
            }
            // Paperwood lies in a bowl.
            if wood < 190.0 {
                let d = wood + e1 * 16.0 * smoothstep(30.0, 60.0, wood);
                let bowl = PAPERWOOD_Y + ((d - 42.0).max(0.0) / 116.0).powi(2) * 17.0;
                h = lerp(h, bowl, smoothstep(168.0, 92.0, d));
            }
            // The gorge. Behind the step it lies a storey higher, which is what makes the falls.
            if g.d < 84.0 {
                let toll = p.distance(place::TOLLBRIDGE);
                let wide = smoothstep(17.0, 88.0, toll);
                let rim = lerp(11.0, 28.0 + 5.0 * (g.at * 0.31).sin() + e1 * 9.0, wide) + e2 * 2.4 * wide;
                let foot = lerp(6.8, rim * 0.40 + 1.5, wide);
                let above = smoothstep(-548.0, -560.0, p.x);
                let bed = lerp(SEA - 3.5, h - 17.0 - 6.0 * smoothstep(-600.0, -900.0, p.x), above);
                let k = smoothstep(foot, rim, g.d);
                if k < 1.0 {
                    h = face(p, bed, h, k);
                }
            }
            // The coast.
            let round_end = smoothstep(38.0, 110.0, p.distance(place::WORLDS_END));
            let m = sea.side * sea.d + (e1 * 17.0 + e2 * 4.0) * round_end + e2 * 3.0 * (1.0 - round_end);
            if m < 7.0 {
                let mut bed = SEA - 6.0 - 12.0 * smoothstep(-8.0, -64.0, m);
                for (x, z, r, up) in STACKS {
                    let d = (p.x - x).abs().max((p.y - z).abs());
                    if d < r * 2.2 {
                        let d = p.distance(Vec2::new(x, z)) + fbm2(p.x / (r * 1.1), p.y / (r * 1.1), 3, 0.5, 503) * r * 0.55;
                        bed = bed.max(face(p, bed, SEA + up * (1.0 - 0.16 * (d / r).min(1.0)), smoothstep(r * 1.30, r * 0.86, d)));
                    }
                }
                h = face(p, bed, h.max(bed), smoothstep(-8.5, 6.0, m));
            }
            *out = h;
        }
    }
}

impl Line {
    fn scan(&self, reach: f32) -> Scan<'_> {
        Scan { line: self, reach, rest: 0, last: Near { d: reach, at: 0.0, side: 1.0 } }
    }
}

/// Floor of the Cut, by how far along it one is.
pub fn canyon_floor(t: f32) -> f32 {
    lerp(17.0, 30.5, smoothstep(0.04, 0.96, t))
}
/// Half its width there. It is widest where two people can settle something.
pub fn canyon_half(t: f32, p: Vec2) -> f32 {
    let half = 7.4 + 2.2 * (t * 23.0 + 0.6).sin();
    let d = p.distance(place::CUT);
    let round = if d < 24.0 { 15.0 } else { 0.0 };
    lerp(half, half.max(round), smoothstep(23.0, 13.0, d))
}

/// Droplet erosion: rain runs downhill, digs where fast and drops silt where slow.
fn erode(h: &mut [f32], n: usize, drops: usize, seed: u64) {
    const RADIUS: i32 = 2;
    // How far away in `h`, and how much of the digging happens there.
    let mut brush = Vec::new();
    for y in -RADIUS..=RADIUS {
        for x in -RADIUS..=RADIUS {
            let d = ((x * x + y * y) as f32).sqrt();
            if d <= RADIUS as f32 {
                brush.push((y as isize * n as isize + x as isize, RADIUS as f32 + 0.5 - d));
            }
        }
    }
    let total: f32 = brush.iter().map(|b| b.1).sum();
    brush.iter_mut().for_each(|b| b.1 /= total);

    let mut rng = Rng::new(seed);
    let grad = |h: &[f32], x: f32, y: f32| -> (f32, f32, f32) {
        let (xi, yi) = (x as usize, y as usize);
        let (u, v) = (x - xi as f32, y - yi as f32);
        let i = yi * n + xi;
        let (up, down) = (&h[i..i + 2], &h[i + n..i + n + 2]);
        let (a, b, c, d) = (up[0], up[1], down[0], down[1]);
        (
            (b - a) * (1.0 - v) + (d - c) * v,
            (c - a) * (1.0 - u) + (d - b) * u,
            a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v,
        )
    };
    let lim = (n - 4) as f32;
    for _ in 0..drops {
        let (mut x, mut y) = (rng.range(3.0, lim), rng.range(3.0, lim));
        let (mut dx, mut dy) = (0.0f32, 0.0f32);
        let (mut speed, mut water, mut silt) = (1.0f32, 1.0f32, 0.0f32);
        for _ in 0..44 {
            let (gx, gy, h0) = grad(h, x, y);
            dx = dx * 0.08 - gx * 0.92;
            dy = dy * 0.08 - gy * 0.92;
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-6 {
                break;
            }
            dx /= len;
            dy /= len;
            let (ox, oy) = (x, y);
            x += dx;
            y += dy;
            if x < 3.0 || y < 3.0 || x >= lim || y >= lim {
                break;
            }
            let (_, _, h1) = grad(h, x, y);
            let dh = h1 - h0;
            let cap = (-dh * speed * water * 4.0).max(0.01);
            let (xi, yi) = (ox as usize, oy as usize);
            if silt > cap || dh > 0.0 {
                let drop = if dh > 0.0 { dh.min(silt) } else { (silt - cap) * 0.3 };
                silt -= drop;
                let (u, v) = (ox - xi as f32, oy - yi as f32);
                let i = yi * n + xi;
                h[i] += drop * (1.0 - u) * (1.0 - v);
                h[i + 1] += drop * u * (1.0 - v);
                h[i + n] += drop * (1.0 - u) * v;
                h[i + n + 1] += drop * u * v;
            } else {
                let dig = ((cap - silt) * 0.3).min(-dh);
                for (away, w) in &brush {
                    h[(yi * n + xi).wrapping_add_signed(*away)] -= dig * w;
                }
                silt += dig;
            }
            speed = (speed * speed - dh * 4.0).max(0.0).sqrt();
            water *= 0.985;
        }
    }
}

/// Lets it rain, and keeps `worn` of what that does: fully eroded slopes turn into rows of flutes.
fn rain(h: &mut [f32], n: usize, cell: f32, drops: usize, seed: u64, worn: f32) {
    // Erosion works in cell units.
    h.iter_mut().for_each(|v| *v /= cell);
    let before = h.to_vec();
    erode(h, n, drops, seed);
    h.iter_mut().zip(&before).for_each(|(v, b)| *v = lerp(*b, *v, worn) * cell);
}


/// A grid twice as fine as `src`, which is `n` wide. Even samples are kept, odd
/// ones interpolated with a cubic.
fn refine(src: &[f32], n: usize) -> Vec<f32> {
    let c4 = |a: f32, b: f32, c: f32, d: f32| (9.0 * (b + c) - a - d) / 16.0;
    let (m, end) = (n * 2, n - 1);
    // Along the rows, then across them.
    let mut wide = vec![0.0f32; n * m];
    for (row, out) in src.chunks_exact(n).zip(wide.chunks_exact_mut(m)) {
        for x in 0..n {
            out[2 * x] = row[x];
            out[2 * x + 1] = c4(row[x.saturating_sub(1)], row[x], row[(x + 1).min(end)], row[(x + 2).min(end)]);
        }
    }
    let mut fine = vec![0.0f32; m * m];
    for (j, out) in fine.chunks_exact_mut(m).enumerate() {
        let row = |y: usize| &wide[y.min(end) * m..][..m];
        let y = j / 2;
        if j % 2 == 0 {
            out.copy_from_slice(row(y));
        } else {
            let (a, b, c, d) = (row(y.saturating_sub(1)), row(y), row(y + 1), row(y + 2));
            for i in 0..m {
                out[i] = c4(a[i], b[i], c[i], d[i]);
            }
        }
    }
    fine
}

/// The points of row `j` of a grid that is `n` wide and covers the world.
fn row(n: usize, j: usize) -> Vec<Vec2> {
    (0..n).map(|i| Vec2::new(i as f32, j as f32) * (WORLD / n as f32) - WORLD * 0.5).collect()
}

pub struct Terrain {
    pub h: Vec<f32>,
    /// path, forest floor, shore, grass.
    pub biome: Vec<[u8; 4]>,
    /// What the ground is like, in two maps: the colour of its grass and how tall that stands (128 is
    /// knee-high), and how much red rock, pages, ash and paving there is. See [`ground::Ground`].
    pub land: [Vec<[u8; 4]>; 2],
    /// How far it is to where one would fall, all over the part one can walk: see [`Terrain::brink`].
    pub edge: Vec<u8>,
}

/// The part of the land that anybody ever walks on: its north-west corner, and samples per side of [`Terrain::edge`].
pub const WALK: Vec2 = Vec2::new(-700.0, -760.0);
pub const WALK_N: usize = 704;

impl Terrain {
    /// Generation runs in stages so a loading screen can breathe between them.
    pub fn stage1() -> Vec<f32> {
        let n = GRID / 4;
        let plan = Plan::new();
        let mut h = vec![0.0f32; n * n];
        for (j, h) in h.chunks_exact_mut(n).enumerate() {
            let row = row(n, j);
            h.copy_from_slice(&base_heights(&row));
            plan.soften(&row, h);
        }
        // Heavy rain on a coarse grid makes valleys that branch.
        rain(&mut h, n, CELL * 4.0, 90_000, 98, 0.62);
        h
    }

    pub fn stage2(coarse: Vec<f32>) -> Vec<f32> {
        let n = GRID / 2;
        let mut h = refine(&coarse, n / 2);
        rain(&mut h, n, CELL * 2.0, 90_000, 99, 0.45);
        h
    }

    pub fn stage3(coarse: Vec<f32>) -> Vec<f32> {
        let plan = Plan::new();
        let mut h = refine(&coarse, GRID / 2);
        for (j, h) in h.chunks_exact_mut(GRID).enumerate() {
            let row = row(GRID, j);
            let relief = noise_of(&row, |p| p / 17.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + 5, o));
            h.iter_mut().zip(&relief).for_each(|(h, r)| *h += r * 0.34);
            plan.cut(&row, h);
            for (h, p) in h.iter_mut().zip(row) {
                *h = sites(p, *h);
            }
        }
        h
    }

    pub fn stage4(mut h: Vec<f32>) -> Terrain {
        for path in paths() {
            carve_path(&mut h, &path);
        }
        let mut t = Terrain { h, biome: vec![], land: Default::default(), edge: vec![] };
        t.biome = t.build_biome();
        t.land = ground::maps();
        t.edge = t.edges();
        t
    }

    pub fn generate() -> Terrain {
        Self::stage4(Self::stage3(Self::stage2(Self::stage1())))
    }

    #[inline]
    fn node(&self, x: i32, y: i32) -> f32 {
        let c = |v: i32| v.clamp(0, GRID as i32 - 1) as usize;
        self.h[c(y) * GRID + c(x)]
    }

    /// Bare trodden ground without a hill in it, for looking at characters.
    pub fn flat() -> Terrain {
        let plain = ground::Ground::default().pack();
        Terrain { h: vec![0.0; GRID * GRID], biome: vec![[255, 0, 0, 0]; BIOME * BIOME], land: plain.map(|c| vec![c; LAND * LAND]), edge: vec![] }
    }

    /// Bilinear height, matching what the vertex shader draws.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let fx = (x + WORLD * 0.5) / CELL;
        let fz = (z + WORLD * 0.5) / CELL;
        let (xi, zi) = (fx.floor(), fz.floor());
        let (u, v) = (fx - xi, fz - zi);
        let (xi, zi) = (xi as i32, zi as i32);
        lerp(
            lerp(self.node(xi, zi), self.node(xi + 1, zi), u),
            lerp(self.node(xi, zi + 1), self.node(xi + 1, zi + 1), u),
            v,
        )
    }

    pub fn at(&self, p: Vec2) -> Vec3 {
        Vec3::new(p.x, self.height(p.x, p.y), p.y)
    }

    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = CELL;
        Vec3::new(
            self.height(x - e, z) - self.height(x + e, z),
            2.0 * e,
            self.height(x, z - e) - self.height(x, z + e),
        )
        .normalize()
    }

    /// Height of the water at `p`, if there is any above the ground.
    pub fn water(&self, p: Vec2) -> Option<f32> {
        let g = self.height(p.x, p.y);
        WATERS.iter().rev().find(|w| p.cmpge(w.0).all() && p.cmple(w.1).all() && w.2 > g).map(|w| w.2)
    }

    /// Metres to the nearest place where the land falls away for good: into the gorge or the sea. Less than
    /// nothing beyond it. Fifteen is as far as anybody has measured, up or down.
    pub fn brink(&self, p: Vec2) -> f32 {
        if self.edge.is_empty() {
            return 15.0;
        }
        let q = (p - WALK) / CELL;
        let last = WALK_N as f32 - 1.001;
        if q.min_element() < 0.0 || q.max_element() > last {
            return -15.0;
        }
        let (x, z) = (q.x as usize, q.y as usize);
        let (u, v) = (q.x.fract(), q.y.fract());
        let at = |i: usize, j: usize| self.edge[(z + j) * WALK_N + x + i] as f32;
        (lerp(lerp(at(0, 0), at(1, 0), u), lerp(at(0, 1), at(1, 1), u), v) - 128.0) / 8.0
    }

    /// How much of a road there is within a few steps: nothing big grows that close to one.
    pub fn road_near(&self, x: f32, z: f32) -> f32 {
        [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)].iter().map(|o| self.biome_at(x + o.0, z + o.1)[0]).fold(self.biome_at(x, z)[0], f32::max)
    }

    pub fn biome_at(&self, x: f32, z: f32) -> [f32; 4] {
        let k = BIOME as f32 / WORLD;
        let i = (((x + WORLD * 0.5) * k) as i32).clamp(0, BIOME as i32 - 1) as usize;
        let j = (((z + WORLD * 0.5) * k) as i32).clamp(0, BIOME as i32 - 1) as usize;
        self.biome[j * BIOME + i].map(|v| v as f32 / 255.0)
    }

    /// Normals (xz as half floats) for the GPU, one per height sample.
    pub fn normal_map(&self) -> Vec<[u16; 2]> {
        let mut out = vec![[0u16; 2]; GRID * GRID];
        for j in 0..GRID as i32 {
            for i in 0..GRID as i32 {
                // Sobel: smoother than plain differences on a 2 m grid.
                let s = |dx, dy| self.node(i + dx, j + dy);
                let gx = (s(1, -1) + 2.0 * s(1, 0) + s(1, 1)) - (s(-1, -1) + 2.0 * s(-1, 0) + s(-1, 1));
                let gz = (s(-1, 1) + 2.0 * s(0, 1) + s(1, 1)) - (s(-1, -1) + 2.0 * s(0, -1) + s(1, -1));
                let n = Vec3::new(-gx, 8.0 * CELL, -gz).normalize();
                out[j as usize * GRID + i as usize] = [f16(n.x), f16(n.z)];
            }
        }
        out
    }

    /// How wooded a spot is, 0..1. Drives both trees and the ground texture.
    pub fn forest_at(&self, p: Vec2) -> f32 {
        ground::wood(p, fbm2(p.x / 120.0, p.y / 120.0, 3, 0.5, SEED + 201))
    }

    fn build_biome(&self) -> Vec<[u8; 4]> {
        let cell = WORLD / BIOME as f32;
        let mut out = vec![[0u8; 4]; BIOME * BIOME];
        for j in 0..BIOME {
            let row: Vec<Vec2> = row(BIOME, j).into_iter().map(|p| p + 0.5 * cell).collect();
            let woods = noise_of(&row, |p| p / 120.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + 201, o));
            let patches = noise_of(&row, |p| p / 26.0, |x, y, o| fbm2_many(x, y, 3, 0.5, SEED + 331, o));
            for (i, p) in row.into_iter().enumerate() {
                // Every second height lies right in the middle of one of these.
                let at = |dx: i32, dy: i32| self.node(2 * i as i32 + 1 + dx, 2 * j as i32 + 1 + dy);
                let h = at(0, 0);
                if h < SEA - 1.0 {
                    out[j * BIOME + i] = [0, 0, 255, 0];
                    continue;
                }
                let slope = 1.0 - Vec3::new(at(-1, 0) - at(1, 0), 2.0 * CELL, at(0, -1) - at(0, 1)).normalize().y;
                let forest = ground::wood(p, woods[i]);
                let shore = if h > SEA + 3.0 { 0.0 } else { smoothstep(1.8, 0.4, h - SEA + noise2(p.x / 6.0, p.y / 6.0, SEED + 311) * 0.5) };
                let mut grass = smoothstep(0.24, 0.10, slope) * (1.0 - shore) * smoothstep(420.0, 260.0, h) * ground::growth(p);
                if h < SEA + 1.0 || WATERS[1..].iter().any(|w| h < w.2 + 0.15 && p.cmpge(w.0).all() && p.cmple(w.1).all()) {
                    grass = 0.0;
                }
                if grass > 0.0 {
                    grass *= 1.0 - 0.62 * forest;
                    // Patchy height, so meadows are not a lawn.
                    grass *= 0.62 + 0.55 * patches[i].clamp(-0.6, 0.7);
                }
                out[j * BIOME + i] = [0, unorm8(forest), unorm8(shore), unorm8(grass)];
            }
        }
        // Roads: a worn track that thins the grass on both sides.
        let mut mark = |p: Vec2, path: f32, keep: f32| {
            let i = ((p.x + WORLD * 0.5) / cell) as usize;
            let j = ((p.y + WORLD * 0.5) / cell) as usize;
            if i < BIOME && j < BIOME {
                let b = &mut out[j * BIOME + i];
                b[0] = b[0].max(unorm8(path));
                b[3] = (b[3] as f32 * keep) as u8;
            }
        };
        for path in paths() {
            // The grid hands out corners; a texel lies half a cell further on.
            let pts: Vec<Vec2> = path.pts.iter().map(|q| *q - cell * 0.5).collect();
            for_near(&pts, 9.0, cell, |p, d, _| {
                let w = path.half_width;
                // Worn bare as wide as a cart, and the grass comes up to its edge.
                mark(p, smoothstep(w + 1.2, w * 0.25, d), smoothstep(w * 0.55, w + 2.2, d));
            });
        }
        // Where many people stand about: trodden in the middle, thin at the edge.
        for (c, r, bare) in ground::TRODDEN {
            let steps = (r * 2.0 / cell) as i32;
            for j in 0..=steps {
                for i in 0..=steps {
                    let p = c - r + Vec2::new(i as f32, j as f32) * cell;
                    let d = p.distance(c) + noise2(p.x / 5.0, p.y / 5.0, SEED + 353) * r * 0.22;
                    mark(p, 0.85 * smoothstep(r, r * 0.45, d), smoothstep(bare, r, d));
                }
            }
        }
        out
    }

    /// Finds out where one can get to on foot, and from that how far it is to every drop.
    fn edges(&self) -> Vec<u8> {
        let n = WALK_N;
        let corner = ((WALK + WORLD * 0.5) / CELL).as_ivec2();
        let h = |k: usize| self.node(corner.x + (k % n) as i32, corner.y + (k / n) as i32);
        let beside = |k: usize| {
            let (x, z) = (k % n, k / n);
            [(x > 0, k.wrapping_sub(1)), (x + 1 < n, k + 1), (z > 0, k.wrapping_sub(n)), (z + 1 < n, k + n)].into_iter().filter(|(ok, _)| *ok).map(|(_, q)| q)
        };
        let mut reached = vec![false; n * n];
        let mut open: Vec<usize> = ground::KNOWN.iter().map(|p| ((*p - WALK) / CELL).as_uvec2()).map(|q| q.y as usize * n + q.x as usize).collect();
        open.iter().for_each(|k| reached[*k] = true);
        while let Some(k) = open.pop() {
            for q in beside(k) {
                if !reached[q] && (h(q) - h(k)).abs() < 1.05 * CELL {
                    reached[q] = true;
                    open.push(q);
                }
            }
        }
        // A drop begins where the ground next to a place where people stand lies far below it, and goes on
        // through everything below that rim that nobody can get to.
        let mut rim = vec![f32::MIN; n * n];
        for k in (0..n * n).filter(|k| !reached[*k]) {
            let top = beside(k).filter(|q| reached[*q]).map(h).fold(f32::MIN, f32::max);
            if top > h(k) + 1.05 * CELL {
                rim[k] = top;
                open.push(k);
            }
        }
        while let Some(k) = open.pop() {
            for q in beside(k) {
                if !reached[q] && rim[q] == f32::MIN && h(q) < rim[k] - 1.0 {
                    rim[q] = rim[k];
                    open.push(q);
                }
            }
        }
        let far = 200.0f32;
        let (mut out, mut back): (Vec<f32>, Vec<f32>) = rim.iter().map(|r| if *r > f32::MIN { (0.0, far) } else { (far, 0.0) }).unzip();
        spread(&mut out, n);
        spread(&mut back, n);
        (0..n * n).map(|k| if out[k] > 0.0 { out[k] - 0.5 } else { 0.5 - back[k] }).map(|d| (128.0 + (d * CELL).clamp(-15.0, 15.0) * 8.0) as u8).collect()
    }
}

/// Distances in cells from every cell that holds 0, near enough: there and back over the rows.
fn spread(d: &mut [f32], n: usize) {
    const SLANT: f32 = std::f32::consts::SQRT_2;
    for back in [false, true] {
        for i in 0..n * n {
            let k = if back { n * n - 1 - i } else { i };
            let (x, z) = (k % n, k / n);
            let step = |dx: isize, dz: isize| {
                let (x, z) = (x as isize + if back { -dx } else { dx }, z as isize + if back { -dz } else { dz });
                (x >= 0 && z >= 0 && x < n as isize && z < n as isize).then_some((z * n as isize + x) as usize)
            };
            for (dx, dz, l) in [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, SLANT), (1, -1, SLANT)] {
                if let Some(q) = step(dx, dz) {
                    d[k] = d[k].min(d[q] + l);
                }
            }
        }
    }
}

/// Distance from `p` to a rectangle, 0 inside of it.
fn off_box(p: Vec2, c: Vec2, half: Vec2) -> f32 {
    ((p - c).abs() - half).max(Vec2::ZERO).length()
}

/// The last word: ground that has been levelled by somebody who meant it.
fn sites(p: Vec2, h: f32) -> f32 {
    if p.x < -430.0 || p.x > 640.0 || p.y < -570.0 || p.y > 400.0 {
        return h;
    }
    let v = Vec2::new;
    let mut h = h;
    let round = |h: f32, c: Vec2, y: f32, r0: f32, r1: f32| {
        let d = p.distance(c);
        if d < r1 { lerp(h, y, smoothstep(r1, r0, d)) } else { h }
    };

    // The Avenue: sixteen metres of road, the ground beside the kerb sixty centimetres lower, a bank.
    let [a, b] = place::AVENUE;
    let u = (b - a).normalize();
    let (along, off) = ((p - a).dot(u), (p - a).perp_dot(u).abs());
    if along > -6.0 && along < a.distance(b) + 14.0 {
        let half = AVENUE_HALF + 0.4;
        let y = if off < half { AVENUE_Y } else { lerp(AVENUE_Y, VERGE_Y, smoothstep(half, half + 1.4, off)) };
        if off < VERGE_HALF {
            h = lerp(h, y, smoothstep(-6.0, -1.0, along));
        } else {
            let run = off - VERGE_HALF;
            // The land lies lower on both sides, and where it does not it is dug away.
            h = lerp(h, (VERGE_Y - run * 0.52).max(h.min(VERGE_Y + run * 0.4)), smoothstep(-6.0, -1.0, along));
        }
    }
    h = round(h, place::WORLDS_END, AVENUE_Y, END_R + 1.0, END_R + 6.0);

    // The town: three terraces between the west gate and the head of the Avenue.
    let d = off_box(p, v(0.0, 21.0), v(51.0, 55.0));
    if d < 18.0 {
        let step = |edge: f32, high: f32, low: f32, (x, half): (f32, f32)| {
            // A ramp eats into the terrace on both sides of the edge.
            let run = lerp(8.0, 1.0, smoothstep(half, half + 1.6, (p.x - x).abs()));
            lerp(high, low, saturate((p.y - edge + run) / (2.0 * run)))
        };
        let y = step(TERRACE_EDGES[0], 0.0, TERRACES[0] - TERRACES[1], RAMPS[0]) + step(TERRACE_EDGES[1], TERRACES[2], TERRACES[1], RAMPS[1]);
        h = lerp(h, y, smoothstep(18.0, 3.0, d));
    }
    // The forecourt between the east gate and the kerb, where the queue stands.
    let d = off_box(p, v(74.0, 38.0), v(21.0, 21.0));
    if d < 14.0 {
        h = lerp(h, AVENUE_Y, smoothstep(14.0, 2.0, d));
    }
    let (d, _) = seg_dist2(p, place::WALL[0], place::WALL[1]);
    if d < 22.0 {
        h = lerp(h, TERRACES[2] + 0.4, smoothstep(22.0, 10.0, d));
    }

    // The toll, on both sides of the bridge.
    let over = place::TOLLBRIDGE + place::OVER * 20.0;
    if (p - place::TOLLBRIDGE).dot(place::OVER).abs() > 11.4 {
        h = round(h, place::TOLL, TOLL_Y, 17.0, 32.0);
        h = round(h, over, TOLL_Y, 8.5, 24.0);
    }
    h = round(h, place::LANDFALL, LANDFALL_Y, 8.0, 28.0);
    // Paperwood: the clearing, and hollows for the ink.
    h = round(h, place::PAPERWOOD, PAPERWOOD_Y, 24.0, 38.0);
    for ((c, r), w) in HOLLOWS.iter().zip(&WATERS[1..]) {
        let d = ((p - *c) / *r).length() + noise2(p.x / 7.0, p.y / 7.0, SEED + 91) * 0.16;
        if d < 1.8 {
            h = lerp(h, w.2 + 0.30, smoothstep(1.8, 1.15, d));
            h = h.min(w.2 + 0.30 - 1.5 * smoothstep(1.12, 0.45, d));
        }
    }
    h = round(h, place::CUT, CUT_Y, 14.0, 17.0);
    // The mouth of the Archive: a sunken floor, and a lane down to the gate in the foot of the step.
    h = round(h, place::ARCHIVE, ARCHIVE_Y, 20.0, 27.0);
    let q = p - place::ARCHIVE;
    if q.x.abs() < 9.0 && q.y < -14.0 && q.y > -46.0 {
        let y = lerp(ARCHIVE_Y, ARCHIVE_Y - 6.0, saturate((-q.y - 18.0) / 14.0));
        h = lerp(h, y, smoothstep(9.0, 5.5, q.x.abs()) * smoothstep(-46.0, -42.0, q.y));
    }
    h
}

/// Visits every grid point of spacing `cell` within `r` of a polyline once.
fn for_near(pts: &[Vec2], r: f32, cell: f32, mut f: impl FnMut(Vec2, f32, f32)) {
    let line = Line::through(pts.to_vec());
    let mut seen = std::collections::HashSet::new();
    for c in pts {
        let lo = ((*c - r) / cell).floor();
        let hi = ((*c + r) / cell).ceil();
        for j in lo.y as i32..=hi.y as i32 {
            for i in lo.x as i32..=hi.x as i32 {
                if seen.insert((i, j)) {
                    let p = Vec2::new(i as f32, j as f32) * cell;
                    let n = line.near(p);
                    if n.d <= r {
                        f(p, n.d, n.at);
                    }
                }
            }
        }
    }
}

/// Over the gorge the road is a bridge.
fn bridged(p: Vec2) -> bool {
    (p - place::TOLLBRIDGE).length() < 16.0
}

fn carve_path(h: &mut [f32], path: &Path) {
    let cell = |p: Vec2| {
        let q = ((p + WORLD * 0.5) / CELL).round();
        (q.y as usize) * GRID + q.x as usize
    };
    // A road follows the land, but smooths it along its length.
    let raw: Vec<f32> = path.pts.iter().map(|p| if bridged(*p) { TOLL_Y } else { h[cell(*p)] }).collect();
    let n = raw.len() as i32;
    let prof: Vec<f32> = (0..n)
        .map(|i| {
            let (mut s, mut w) = (0.0, 0.0);
            for k in -7..=7 {
                let g = (-(k * k) as f32 / 18.0).exp();
                s += raw[(i + k).clamp(0, n - 1) as usize] * g;
                w += g;
            }
            s / w
        })
        .collect();
    let half = path.half_width + 0.6;
    for_near(&path.pts, half + 9.0, CELL, |p, d, t| {
        if p.abs().max_element() >= WORLD * 0.5 - CELL {
            return;
        }
        let k = (t.floor() as usize).min(prof.len() - 2);
        let y = lerp(prof[k], prof[k + 1], t - k as f32);
        let cur = &mut h[cell(p)];
        // Leave the gorge open: the bridge carries the road. And what is level already stays as it is.
        if *cur < y - 4.0 || level(p) {
            return;
        }
        *cur = lerp(*cur, y - 0.06, smoothstep(half + 8.0, half, d));
    });
}

/// Ground that somebody has levelled and that no road may touch again.
fn level(p: Vec2) -> bool {
    let [a, b] = place::AVENUE;
    let u = (b - a).normalize();
    let (along, off) = ((p - a).dot(u), (p - a).perp_dot(u).abs());
    (along > -1.0 && along < a.distance(b) && off < VERGE_HALF + 1.0)
        || off_box(p, Vec2::new(0.0, 21.0), Vec2::new(51.0, 55.0)) < 1.0
        || off_box(p, Vec2::new(74.0, 38.0), Vec2::new(21.0, 21.0)) < 0.5
        || [(place::LANDFALL, 8.0), (place::TOLL, 16.0), (place::TOLLBRIDGE + place::OVER * 20.0, 7.0), (place::PAPERWOOD, 23.0), (place::CUT, 13.0), (place::ARCHIVE, 18.0)].iter().any(|(c, r)| p.distance(*c) < *r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_noise_are_the_same_noise() {
        let mut r = Rng::new(3);
        let (x, y): (Vec<f32>, Vec<f32>) = (0..203).map(|_| (r.range(-90.0, 90.0), r.range(-90.0, 90.0))).unzip();
        let mut out = vec![0.0; 203];
        fbm2_many(&x, &y, 5, 0.47, 12, &mut out);
        assert!((0..203).all(|i| out[i] == fbm2(x[i], y[i], 5, 0.47, 12)));
        ridged2_many(&x, &y, 4, 12, &mut out);
        assert!((0..203).all(|i| out[i] == ridged2(x[i], y[i], 4, 12)));
    }

    /// Whoever goes along a row asks a line only now and then, and must not miss anything by it.
    #[test]
    fn going_along_a_row_finds_every_edge() {
        let plan = Plan::new();
        for line in [&plan.coast, &plan.river, &plan.step, &plan.rise, &plan.table, &plan.cut] {
            for j in (0..GRID).step_by(97) {
                let mut scan = line.scan(50.0);
                for p in row(GRID, j) {
                    let (quick, slow) = (scan.at(p, CELL), line.near(p));
                    assert!((quick.d - slow.d.min(50.0)).abs() < 1e-3, "{p}: {quick:?} and {slow:?}");
                }
            }
        }
    }

    #[test]
    fn the_lie_of_the_land() {
        let t0 = std::time::Instant::now();
        let t = Terrain::generate();
        println!("made in {:?}", t0.elapsed());
        let y = |p: Vec2| t.height(p.x, p.y);
        let level = |name: &str, c: Vec2, r: f32, want: f32| {
            for i in 0..200 {
                let a = i as f32 * 2.39996;
                let p = c + Vec2::from_angle(a) * r * (i as f32 / 200.0).sqrt();
                assert!((y(p) - want).abs() < 0.45, "{name} is not level at {p}: {} instead of {want}", y(p));
            }
        };
        level("Landfall", place::LANDFALL, 6.0, LANDFALL_Y);
        level("the toll", place::TOLL, 16.0, TOLL_Y);
        level("the far side of the bridge", place::TOLLBRIDGE + place::OVER * 20.0, 6.0, TOLL_Y);
        level("the clearing", place::PAPERWOOD, 23.0, PAPERWOOD_Y);
        level("the Cut", place::CUT, 13.5, CUT_Y);
        level("the Archive", place::ARCHIVE + Vec2::new(4.0, 2.0), 15.0, ARCHIVE_Y);
        level("World's End", place::WORLDS_END, END_R, AVENUE_Y);
        let [a, b] = place::AVENUE;
        for i in 0..=200 {
            let q = a.lerp(b, i as f32 / 200.0);
            for off in [-7.5f32, 0.0, 7.5] {
                let p = q + (b - a).normalize().perp() * off;
                assert!((y(p) - AVENUE_Y).abs() < 0.1, "the Avenue is at {} at {p}", y(p));
            }
        }
        for (x, z, want) in [(-20.0, 62.0, 5.0), (30.0, 60.0, 5.0), (-20.0, 20.0, 9.0), (30.0, 22.0, 9.0), (-20.0, -20.0, 13.0), (10.0, -30.0, 13.0), (74.0, 38.0, 9.0)] {
            assert!((t.height(x, z) - want).abs() < 0.2, "terrace at {x}, {z}: {}", t.height(x, z));
        }
        assert!(y(place::TOLLBRIDGE) < SEA - 1.0, "no gorge under the bridge: {}", y(place::TOLLBRIDGE));
        assert!(t.height(640.0, 112.0) < SEA, "no sea at World's End");
        // Every road can be walked, and takes as long as it should.
        for (k, path) in paths().iter().enumerate() {
            let mut long = 0.0;
            for w in path.pts.windows(2) {
                long += w[0].distance(w[1]);
                if bridged(w[0]) || bridged(w[1]) {
                    continue;
                }
                let grade = (y(w[0]) - y(w[1])).abs() / w[0].distance(w[1]).max(0.1);
                assert!(grade < 0.62, "road {k} too steep ({grade:.2}) at {:?}", w[0]);
            }
            println!("road {k}: {long:.0} m, {:.0} s at a run, from {:.1} to {:.1}", long / 5.4, y(path.pts[0]), y(path.pts[path.pts.len() - 1]));
        }
    }

    /// Nobody falls off the world: along every road there is ground, and past every edge there is a brink.
    #[test]
    fn every_drop_is_known() {
        let t = Terrain::generate();
        for path in paths() {
            for q in path.pts.iter().filter(|q| !bridged(**q)) {
                assert!(t.brink(*q) > 1.4, "the road at {q} is {} from the edge", t.brink(*q));
            }
        }
        assert!(t.brink(place::TOLLBRIDGE) < 0.0);
        assert!(t.brink(Vec2::new(650.0, 112.0)) < 0.0);
        assert!(t.brink(Vec2::new(-330.0, 600.0)) < 0.0);
        assert!(t.brink(place::WORLDS_END) > 14.0);
        // In the Cut there are walls, and nothing to fall into.
        assert!(t.brink(place::CUT) > 14.0);
    }
}
