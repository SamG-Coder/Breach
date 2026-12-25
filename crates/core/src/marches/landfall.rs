//! Landfall: where whoever comes through the crack comes down. Splinters of the other sky stick in the
//! meadow, all of them pointing back at where they broke off, and some never came down at all.

use super::kit::{self, cloth, hang, model, rope, sail, strip, RED, ROPE};
use super::paperwood::sheet;
use super::{along_road, v2, Drift};
use crate::math::*;
use crate::mesh::*;
use crate::scene::Inst;
use crate::terrain::place;
use crate::world::{face, LampKind, Placer};
use glam::{Quat, Vec2, Vec3};

/// The way to the middle of the crack, from anywhere: it hangs in the sky.
pub const CRACK: Vec3 = Vec3::new(0.847, 0.525, 0.085);

/// The planes of a piece of a pane as thick as a wall, tip up, its middle at nought.
fn cuts(long: f32, wide: f32, thick: f32, r: &mut Rng) -> Vec<(Vec3, f32)> {
    let (h, w, t) = (long * 0.5, wide * 0.5, thick * 0.5);
    let through = |n: Vec3, p: Vec3| (n.normalize(), n.normalize().dot(p));
    // The long edges run together a little, and at the top two breaks meet beside the middle.
    let (a, c) = (r.range(0.03, 0.15), r.range(0.03, 0.15));
    let tip = Vec3::new(r.s() * w * 0.55, h, 0.0);
    let (p, q) = (r.range(0.18, 0.55), r.range(0.45, 1.30));
    let (p, q) = if r.chance(0.5) { (p, q) } else { (q, p) };
    let (left, right) = (Vec3::new(-1.0, a, r.s() * 0.2), Vec3::new(1.0, c, r.s() * 0.2));
    let (front, back) = (Vec3::new(r.s() * 0.03, r.s() * 0.02, 1.0), Vec3::new(r.s() * 0.03, r.s() * 0.02, -1.0));
    let mut all = vec![
        through(front, Vec3::Z * t),
        through(back, -Vec3::Z * t),
        through(left, Vec3::new(-w, -h * 0.3, 0.0)),
        through(right, Vec3::new(w, -h * 0.3, 0.0)),
        through(Vec3::new(-1.0, p, r.s() * 0.3), tip),
        through(Vec3::new(1.0, q, r.s() * 0.3), tip),
        through(Vec3::new(r.s() * 0.5, -1.0, r.s() * 0.2), Vec3::NEG_Y * h),
    ];
    // Light runs along every edge, so the long ones get two.
    for (side, x) in [(left, -w), (right, w)] {
        for (flat, z) in [(front, t), (back, -t)] {
            let n = side.normalize() + flat.normalize() * 0.8;
            all.push(through(n, Vec3::new(x, -h * 0.3, z) - n.normalize() * thick * r.range(0.16, 0.34)));
        }
    }
    all
}

/// One of them with the slivers that split off when it struck.
fn splinter(long: f32, wide: f32, thick: f32, slivers: usize, seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut b = Builder::new();
    b.shard(&cuts(long, wide, thick, &mut r));
    for i in 0..slivers {
        let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let l = long * r.range(0.30, 0.62);
        let at = Vec3::new(side * wide * r.range(0.42, 0.66), -long * 0.5 + l * 0.5, r.s() * thick * 1.3);
        b.at(at, Quat::from_rotation_z(-side * r.range(0.04, 0.17)) * Quat::from_rotation_x(r.s() * 0.10));
        b.shard(&cuts(l, wide * r.range(0.16, 0.34), thick * r.range(0.4, 0.8), &mut r));
        b.pop();
    }
    b.finish()
}

/// Turf that stands up in slabs round a hole.
fn clods(rx: f32, rz: f32, size: f32, n: usize, seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut b = Builder::new();
    for i in 0..n {
        let a = (i as f32 + r.s() * 0.32) / n as f32 * TAU;
        let (l, w, t) = (size * r.range(0.7, 1.25), size * r.range(0.6, 1.0), size * r.range(0.22, 0.34));
        let tilt = r.range(0.35, 0.95);
        let out = r.range(0.95, 1.15);
        b.at(Vec3::new(a.cos() * rx * out, l * 0.34 * tilt.sin(), a.sin() * rz * out), Quat::from_rotation_y(-a + r.s() * 0.35) * Quat::from_rotation_z(-tilt) * Quat::from_rotation_x(r.s() * 0.2));
        let n = |x: f32, y: f32, z: f32| Vec3::new(x, y, z).normalize();
        let cuts = [
            (n(r.s() * 0.06, 1.0, r.s() * 0.06), t * 0.5),
            (n(r.s() * 0.3, -1.0, r.s() * 0.3), t * 0.6),
            (n(1.0, 0.2, r.s() * 0.5), l * 0.5),
            (n(-1.0, -0.3, r.s() * 0.6), l * 0.5),
            (n(r.s() * 0.5, 0.1, 1.0), w * 0.5),
            (n(r.s() * 0.5, 0.1, -1.0), w * 0.5),
        ];
        let turf = Mat::hex(0x9c7a34, layer::GRASS, 0.95).tint(r.range(0.85, 1.1));
        let earth = Mat::hex(0x6d4a30, layer::DIRT, 0.95).tint(r.range(0.8, 1.15));
        b.hewn_worn(&cuts, 0.03 * size, &|_, n, _| if n.y > 0.72 { turf } else { earth });
        b.pop();
    }
    b.finish()
}

/// Which size it is: how long, how wide, how thick.
const SIZES: [(f32, f32, f32); 5] = [(27.0, 6.2, 1.15), (18.0, 4.4, 0.85), (12.5, 2.9, 0.60), (8.0, 2.3, 0.46), (4.0, 1.15, 0.26)];

/// Where the splinters stick: a place, which of them, how big, how steep (radians above the ground), how far
/// it is turned out of the way to the crack, and how far it is turned round itself.
const STUCK: [(f32, f32, usize, f32, f32, f32, f32); 27] = [
    // Round Landfall, as one sees them from there: a tall one on the left, two in the middle, far ones below.
    (-296.0, 306.0, 0, 0.94, 0.98, 0.10, 0.45),
    (-262.0, 309.0, 2, 0.92, 0.78, -0.16, -0.60),
    (-212.0, 338.0, 1, 1.06, 0.72, 0.12, 0.30),
    (-228.0, 246.0, 0, 1.00, 0.86, -0.10, 0.70),
    (-138.0, 347.0, 1, 0.95, 0.92, 0.05, -0.35),
    (-168.0, 292.0, 3, 1.10, 0.66, 0.20, 0.20),
    // Behind one's back.
    (-352.0, 334.0, 3, 1.00, 0.95, 0.15, 0.80),
    (-368.0, 376.0, 2, 1.05, 0.80, -0.12, 0.25),
    (-336.0, 400.0, 1, 1.00, 0.88, 0.08, -0.50),
    (-394.0, 338.0, 0, 0.90, 0.75, -0.05, 0.60),
    (-344.0, 349.0, 4, 0.85, 1.00, 0.30, 0.40),
    (-321.0, 372.5, 4, 1.10, 0.70, -0.20, -0.50),
    // Down along the road.
    (-374.0, 276.0, 2, 1.00, 0.85, 0.10, -0.30),
    (-424.0, 218.0, 1, 1.05, 0.95, -0.15, 0.55),
    (-350.0, 176.0, 3, 1.05, 0.70, 0.18, 0.10),
    (-292.0, 182.0, 2, 0.95, 0.90, 0.02, 0.65),
    (-238.0, 208.0, 3, 0.95, 1.02, -0.22, -0.40),
    // Over the gorge and further on.
    (-98.0, 126.0, 2, 0.90, 0.82, 0.10, 0.40),
    (34.0, 322.0, 3, 1.10, 0.74, -0.10, 0.60),
    (168.0, 312.0, 1, 1.00, 0.90, 0.06, -0.20),
    (308.0, 214.0, 2, 1.05, 0.80, 0.16, 0.50),
    (-168.0, -52.0, 3, 1.00, 0.88, 0.00, 0.35),
    (196.0, -118.0, 1, 0.85, 0.80, -0.08, 0.60),
    (-170.0, -508.0, 1, 1.05, 0.70, 0.12, 0.40),
    (300.0, -500.0, 0, 0.90, 0.95, 0.03, -0.55),
    // Two stand in the sea.
    (352.0, 520.0, 0, 1.75, 1.02, 0.04, 0.50),
    (640.0, 330.0, 0, 1.40, 0.84, -0.10, 0.20),
];

pub(crate) fn build(p: &mut Placer) {
    let mut r = Rng::new(3511);
    let names = ["splinter of 27 m", "splinter of 18 m", "splinter of 12 m", "splinter of 8 m", "splinter of 4 m"];
    let panes: Vec<u16> = (0..5).map(|i| { let s = SIZES[i]; p.model(names[i], splinter(s.0, s.1, s.2, [4, 3, 3, 2, 1][i], 900 + i as u64), if i < 2 { 2600.0 } else { 900.0 }) }).collect();
    let holes: Vec<u16> = [(3.1f32, 1.5f32, 1.9f32, 11usize), (1.35, 0.8, 0.95, 8)].iter().enumerate().map(|(i, h)| p.model("clods", clods(h.0, h.1, h.2, h.3, 40 + i as u64), 320.0)).collect();
    let mut chips = Builder::new();
    for i in 0..9 {
        let at = Vec2::from_angle(i as f32 * 2.39996) * (0.6 + 0.26 * i as f32);
        let l = r.range(0.35, 1.25);
        chips.at(Vec3::new(at.x, l * 0.22, at.y), Quat::from_rotation_arc(Vec3::Y, (CRACK + r.unit3() * 0.45).normalize()) * Quat::from_rotation_y(r.f() * TAU));
        chips.shard(&cuts(l, l * r.range(0.24, 0.42), 0.05 + l * 0.05, &mut r));
        chips.pop();
    }
    let chips = p.model("chips", chips.finish(), 160.0);

    let east = xz(CRACK).normalize();
    for (x, z, kind, s, steep, aside, spin) in STUCK {
        let (q, size) = (v2(x, z), SIZES[kind]);
        let g = p.ground(q);
        let way = Vec2::from_angle(aside).rotate(east);
        let dir = Vec3::new(way.x * steep.cos(), steep.sin(), way.y * steep.cos());
        // A quarter of it is in the ground.
        let long = size.0 * s;
        let rot = Quat::from_rotation_arc(Vec3::Y, dir) * Quat::from_rotation_y(face(way) + spin);
        p.lib.place(panes[kind], Inst::posed(g + dir * long * 0.27, rot, s));
        if g.y < 1.0 {
            continue;
        }
        kit::lean(p, g, dir, long * 0.7, size.1 * s * 0.36);
        let hole = (kind > 2) as usize;
        let k = size.1 * s / if hole == 0 { 4.6 } else { 2.0 };
        let turn = kit::on_slope(p, q, face(way) + spin, 1.0);
        p.lib.place(holes[hole], Inst::posed(g - Vec3::Y * 0.05, turn, k));
        for _ in 0..if kind < 3 { 3 } else { 1 } {
            let c = q + Vec2::from_angle(r.f() * TAU) * size.1 * s * r.range(0.9, 1.9);
            if p.w.terrain.road_near(c.x, c.y) < 0.05 {
                p.put(chips, c, 0.0, r.range(0.7, 1.4));
            }
        }
        if kind < 4 {
            p.lamp(g + dir * 2.2 + Vec3::Y * 0.8, 7.0 + size.1 * s * 1.5, Vec3::new(0.25, 0.62, 1.0) * 5.0, LampKind::Night);
        }
    }

    // What did not come down: a long line of them, up and away to where they belong.
    let view = place::LANDFALL;
    for i in 0..17 {
        let k = i as f32 / 16.0;
        let far = lerp(62.0, 980.0, k.powf(1.6));
        let a = lerp(-0.05, 0.34, k.powf(0.8)) + r.s() * 0.10;
        let way = Vec2::from_angle(a - 0.40).normalize();
        let q = view + way * far;
        let up = lerp(68.0, 70.0, k) + far * lerp(0.13, 0.36, k) + r.s() * far * 0.035;
        let kind = [3usize, 4, 2, 3, 4, 2, 3, 2, 1, 3, 2, 1, 2, 0, 1, 1, 0][i];
        let axis = (Vec3::Y + r.unit3() * 0.7).normalize();
        p.w.drifts.push(Drift {
            model: panes[kind],
            at: Vec3::new(q.x, up, q.y),
            rot: Quat::from_rotation_arc(Vec3::Y, (CRACK + r.unit3() * 0.8).normalize()),
            axis,
            speed: r.range(0.035, 0.10) * if r.chance(0.5) { 1.0 } else { -1.0 } / (1.0 + kind as f32 * 0.1),
            scale: lerp(0.9, 1.7, k),
            bob: lerp(0.5, 3.0, k),
        });
    }
    // And a few that hover over the meadow, low enough to walk under.
    for (x, z, up, kind, s) in [(-309.0f32, 297.0f32, 9.0f32, 4usize, 1.1f32), (-287.0, 318.0, 13.0, 3, 0.8), (-352.0, 352.0, 11.0, 4, 0.9), (-250.0, 262.0, 16.0, 3, 1.1), (-399.0, 262.0, 12.0, 3, 0.9), (-318.0, 158.0, 10.0, 4, 1.2), (-206.0, 300.0, 15.0, 2, 0.8)] {
        let g = p.ground(v2(x, z));
        let speed = r.range(0.06, 0.16);
        p.w.drifts.push(Drift { model: panes[kind], at: g + Vec3::Y * up, rot: Quat::from_rotation_arc(Vec3::Y, (CRACK + r.unit3() * 0.6).normalize()), axis: (Vec3::Y + r.unit3() * 0.5).normalize(), speed, scale: s, bob: 0.7 });
    }

    rods(p, &mut r);
    camp(p, &mut r);
}

/// Surveyors were here before anybody else, and marked the way: rods in red and white, down to the bridge.
fn rods(p: &mut Placer, r: &mut Rng) {
    let rod = |fallen: bool| {
        let (mut b, mut c) = (Builder::new(), Builder::new());
        if fallen {
            b.at(Vec3::Y * 0.10, Quat::from_rotation_z(-1.47));
            c.at(Vec3::Y * 0.10, Quat::from_rotation_z(-1.47));
        }
        for i in 0..5 {
            b.with(Mat::hex(if i % 2 == 0 { RED } else { 0xf0e6d2 }, layer::NONE, 0.8));
            let y = i as f32 * 0.46 - 0.15;
            b.cylinder(Vec3::Y * y, Vec3::Y * (y + 0.46), 0.024, 0.024, 6, i == 4);
        }
        c.with(cloth(RED));
        // A pennant with the wind in it.
        let at = |u: f32, v: f32| Vec3::new(u * 0.72, 2.10 - 0.34 * (v + (0.5 - v) * u * 0.92) - 0.05 * u, 0.055 * (u * 7.0).sin() * u);
        sail(&mut c, 5, 2, at, |u, _| 0.32 * u);
        model("survey rod", b, c, 260.0)
    };
    let (up, down) = (rod(false), rod(true));
    let (up, down) = (p.lib.add(up), p.lib.add(down));
    for i in 0..21 {
        let (q, d) = along_road(0, 13.0 + i as f32 * 24.0);
        let q = q + d.perp() * if i % 5 == 3 { -3.1 } else { 3.1 };
        let g = p.ground(q);
        if g.distance(Vec3::new(place::TOLL.x, g.y, place::TOLL.y)) < 24.0 {
            continue;
        }
        let lost = [6, 11, 12, 17].contains(&i);
        let yaw = crate::wild::WIND + r.s() * 0.25;
        let rot = if lost { kit::on_slope(p, q, r.f() * TAU, 1.0) } else { Quat::from_rotation_y(yaw) * Quat::from_rotation_z(r.s() * 0.10) * Quat::from_rotation_x(r.s() * 0.10) };
        p.lib.place(if lost { down } else { up }, Inst::posed(g, rot, 1.0));
    }
}

/// Their camp. The table is laid, the kettle is on, the instrument points at the sky, and nobody is there.
fn camp(p: &mut Placer, r: &mut Rng) {
    let (canvas, wood, dark) = (0xe2d2ae, Mat::hex(0x9b7146, layer::PLANK, 0.8), Mat::hex(0x5b3f2b, layer::PLANK, 0.8));
    let brass = Mat::metal(0xc99a48, 0.34);
    let mid = kit::level_near(p, v2(-311.0, 343.0), 5.0, 9.0);
    let look = (v2(120.0, 60.0) - mid).normalize();
    let side = look.perp();

    // A tent along X, its door at +X. The canvas has hung there for a while.
    let tent = |up: bool| {
        let (mut b, mut c) = (Builder::new(), Builder::new());
        let (l, w, h) = (3.6f32, 1.45f32, 2.05f32);
        b.with(wood);
        for x in [-0.5f32, 0.5] {
            let foot = Vec3::new(x * l, -0.1, 0.0);
            b.cylinder(foot, if up || x < 0.0 { foot + Vec3::Y * (h + 0.22) } else { foot + Vec3::new(-1.0, 0.75, 0.9) }, 0.035, 0.028, 6, true);
        }
        c.with(cloth(canvas));
        for s in [-1.0f32, 1.0] {
            let at = move |u: f32, v: f32| {
                let x = (u - 0.5) * l;
                // The ridge sags between the poles; where one has given way everything lies on the grass.
                let top = if up { h - 0.20 * (u * PI).sin() } else { lerp(h, 0.34, smoothstep(0.05, 0.85, u)) };
                let y = lerp(top, 0.04, v) - 0.16 * (v * PI).sin() * if up { 1.0 } else { 0.4 } * (0.7 + 0.3 * (u * 9.0 + s).sin());
                Vec3::new(x, y.max(0.05 + 0.05 * (u * 17.0 + v * 9.0).sin().abs()), s * w * v.powf(0.94) * if up { 1.0 } else { lerp(1.0, 1.35, u) })
            };
            sail(&mut c, 9, 6, at, move |u, v| if up { 0.10 * v * (1.0 - v) + 0.10 * u * (1.0 - u) } else { 0.05 * u });
        }
        if up {
            // Its back wall, and one half of the door thrown back.
            sail(&mut c, 4, 5, |u, v| Vec3::new(-l * 0.5 + 0.02, h * (1.0 - v) + 0.04 * v, (u * 2.0 - 1.0) * w * v), |_, v| 0.12 * v * (1.0 - v));
            sail(&mut c, 3, 5, |u, v| Vec3::new(l * 0.5 + 0.5 * u * v + 0.04, h * (1.0 - v) + 0.04, w * v * (1.0 - 0.25 * u)), |u, v| 0.35 * u * v);
        }
        b.with(Mat::hex(ROPE, layer::NONE, 0.9));
        for x in [-1.0f32, 1.0] {
            if up || x < 0.0 {
                rope(&mut b, Vec3::new(x * l * 0.5, h + 0.1, 0.0), Vec3::new(x * (l * 0.5 + 1.5), 0.02, 0.0), 0.06, 0.011, 4);
            }
            for s in [-1.0f32, 1.0] {
                b.cylinder(Vec3::new(x * l * 0.4, -0.05, s * w * 1.42), Vec3::new(x * l * 0.4, 0.16, s * w * 1.5), 0.018, 0.018, 5, true);
                if up {
                    rope(&mut b, Vec3::new(x * l * 0.4, 0.55, s * w * 0.78), Vec3::new(x * l * 0.4, 0.12, s * w * 1.47), 0.02, 0.008, 3);
                }
            }
        }
        model(if up { "survey tent" } else { "fallen tent" }, b, c, 420.0)
    };
    for (up, along, off, turn) in [(true, -2.6f32, -3.4f32, 0.55f32), (false, 3.4, -4.2, -0.30), (true, -4.8, 2.4, -0.45)] {
        let m = p.lib.add(tent(up));
        let q = mid + look * along + side * off;
        let g = p.ground(q);
        // The door towards the middle of the camp.
        let d = (mid - q).normalize();
        let yaw = (-d.y).atan2(d.x) + turn;
        p.lib.place(m, Inst::posed(g - Vec3::Y * 0.03, kit::on_slope(p, q, yaw, 0.8), 1.0));
        let x = Quat::from_rotation_y(yaw) * Vec3::X;
        for k in [-1.3f32, 0.0, 1.3] {
            p.post(g + x * k, if up { 0.95 } else { 0.8 }, if up { 2.0 } else { 0.8 });
        }
    }

    // The table: boards on trestles, a map as big as the table, stones on its corners, ink.
    let (mut b, mut c) = (Builder::new(), Builder::new());
    for i in 0..4 {
        b.with(wood.tint(r.range(0.85, 1.1)));
        b.cube(Vec3::new(0.0, 0.80, (i as f32 - 1.5) * 0.262), Vec3::new(1.05, 0.02, 0.127), 0.006);
    }
    b.with(dark);
    for x in [-0.72f32, 0.72] {
        for (z, k) in [(-1.0f32, 1.0f32), (1.0, -1.0)] {
            b.beam(Vec3::new(x, -0.03, z * 0.46), Vec3::new(x, 0.78, k * -0.05 + z * 0.10), 0.05, 0.05, Vec3::X, 0.006);
        }
        b.beam(Vec3::new(x, 0.42, -0.30), Vec3::new(x, 0.42, 0.30), 0.04, 0.05, Vec3::Y, 0.005);
    }
    sheet(&mut c, Vec3::new(-0.12, 0.832, 0.02), Quat::from_rotation_y(0.06), Vec2::new(1.45, 0.86), 0.012, 0xefe0bd, 0, r);
    sheet(&mut c, Vec3::new(0.62, 0.842, -0.16), Quat::from_rotation_y(-0.4), Vec2::new(0.42, 0.56), 0.02, 0xf6eedb, 7, r);
    // On the map: the coast, the river, the road, and a red cross where the land stops.
    let ink = Mat::hex(0x3a3346, layer::NONE, 0.9).model(model::FOLIAGE);
    let mut line = |pts: &[(f32, f32)], w: f32, m: Mat| {
        c.with(m);
        for q in pts.windows(2) {
            let (a, d) = (Vec2::from(q[0]), Vec2::from(q[1]));
            let n = (d - a).normalize().perp() * w;
            let v = |p: Vec2| Vec3::new(p.x - 0.12, 0.841, p.y + 0.02);
            c.quad(v(a + n), v(d + n), v(d - n), v(a - n));
        }
    };
    line(&[(-0.62, 0.30), (-0.40, 0.34), (-0.18, 0.28), (0.06, 0.33), (0.30, 0.20), (0.44, 0.02), (0.62, -0.02), (0.44, -0.14), (0.50, -0.34)], 0.006, ink);
    line(&[(-0.66, -0.02), (-0.44, 0.04), (-0.24, 0.02), (-0.12, 0.16), (0.04, 0.32)], 0.005, Mat::hex(0x4f7fa8, layer::NONE, 0.9).model(model::FOLIAGE));
    line(&[(-0.50, 0.22), (-0.36, 0.08), (-0.20, 0.04), (0.02, 0.0), (0.24, -0.05), (0.58, -0.03)], 0.004, Mat::hex(RED, layer::NONE, 0.9).model(model::FOLIAGE));
    for s in [1.0f32, -1.0] {
        line(&[(0.61, -0.03 - 0.035 * s), (0.68, -0.03 + 0.035 * s)], 0.006, Mat::hex(RED, layer::NONE, 0.9).model(model::FOLIAGE));
    }
    for (x, z) in [(-0.80f32, -0.36f32), (0.50, 0.36), (-0.78, 0.38)] {
        b.with(Mat::hex(0x8f8578, layer::ROCK, 0.9));
        b.at(Vec3::new(x, 0.86, z), Quat::from_rotation_y(x * 9.0));
        b.blob(1, |d| d * Vec3::new(0.062, 0.035, 0.050) * (1.0 + 0.2 * noise3(d * 2.0, 5)));
        b.pop();
    }
    b.with(Mat::hex(0x2b3350, layer::NONE, 0.25));
    b.at(Vec3::new(0.86, 0.82, 0.30), Quat::IDENTITY);
    b.lathe(&[(0.040, 0.0), (0.042, 0.05), (0.016, 0.062), (0.018, 0.085)], 10, false);
    b.pop();
    b.with(Mat::hex(0xf3ead6, layer::NONE, 0.8));
    b.tube(&[Vec3::new(0.87, 0.89, 0.30), Vec3::new(0.93, 1.02, 0.25), Vec3::new(1.03, 1.12, 0.20)], &[0.004, 0.012, 0.002], 5, 0.35, Vec3::X, false);
    // One stool stands, one has fallen over.
    for (at, rot) in [(Vec3::new(-0.35, 0.0, 0.86), Quat::IDENTITY), (Vec3::new(0.70, 0.16, 1.05), Quat::from_rotation_z(1.5) * Quat::from_rotation_y(0.7))] {
        b.at(at, rot);
        b.with(wood);
        b.cylinder(Vec3::Y * 0.42, Vec3::Y * 0.46, 0.17, 0.17, 12, true);
        b.with(dark);
        for i in 0..3 {
            let a = Vec2::from_angle(i as f32 * TAU / 3.0);
            b.cylinder(Vec3::new(a.x * 0.17, 0.0, a.y * 0.17), Vec3::new(a.x * 0.09, 0.43, a.y * 0.09), 0.016, 0.020, 5, false);
        }
        b.pop();
    }
    let table = p.lib.add(model("survey table", b, c, 140.0));
    let q = mid + look * 0.6 + side * 0.4;
    let yaw = face(-look) + 0.35;
    let g = p.ground(q);
    p.lib.place(table, Inst::posed(g, kit::on_slope(p, q, yaw, 1.0), 1.0));
    p.wall(q, Vec2::new(1.0, 0.5), yaw, g.y - 0.5, g.y + 0.9);

    // The instrument. Whoever used it last had stopped looking at the land.
    let mut b = Builder::new();
    let head = Vec3::Y * 1.34;
    b.with(wood);
    for i in 0..3 {
        let a = Vec2::from_angle(i as f32 * TAU / 3.0 + 0.4);
        b.cylinder(Vec3::new(a.x * 0.52, -0.04, a.y * 0.52), head + Vec3::new(a.x * 0.07, 0.0, a.y * 0.07), 0.020, 0.028, 6, true);
    }
    b.with(brass);
    b.at(head, Quat::IDENTITY);
    b.lathe(&[(0.0, -0.03), (0.11, -0.03), (0.12, 0.0), (0.12, 0.03), (0.075, 0.045), (0.070, 0.10), (0.0, 0.10)], 16, true);
    for s in [-1.0f32, 1.0] {
        b.beam(Vec3::new(s * 0.075, 0.08, 0.0), Vec3::new(s * 0.075, 0.30, 0.0), 0.018, 0.05, Vec3::Z, 0.004);
    }
    b.at(Vec3::Y * 0.27, Quat::from_rotation_x(-0.62));
    b.cylinder(Vec3::Z * -0.20, Vec3::Z * 0.25, 0.034, 0.042, 12, true);
    b.cylinder(Vec3::Z * 0.25, Vec3::Z * 0.30, 0.052, 0.054, 12, false);
    b.with(Mat::hex(0x9fd8f4, layer::NONE, 0.1));
    b.at(Vec3::Z * 0.27, Quat::from_rotation_x(PI * 0.5));
    b.disc(0.0, 0.050, 12, true);
    b.pop();
    b.pop();
    b.pop();
    let m = p.model("survey instrument", b.finish(), 120.0);
    let q = mid + look * 4.6 + side * 1.4;
    let g = p.put(m, q, face(xz(CRACK)), 1.0);
    p.post(g, 0.34, 1.5);

    // A mast for the wind, with a long pennant, and what they carried it all in.
    let (mut b, mut c) = (Builder::new(), Builder::new());
    b.with(wood);
    b.cylinder(Vec3::Y * -0.4, Vec3::Y * 6.4, 0.055, 0.032, 8, true);
    b.with(brass);
    b.at(Vec3::Y * 6.4, Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.05, 0.02), (0.06, 0.07), (0.0, 0.13)], 10, false);
    b.pop();
    b.with(Mat::hex(ROPE, layer::NONE, 0.9));
    for i in 0..3 {
        let a = Vec2::from_angle(i as f32 * TAU / 3.0 + 0.9) * 2.3;
        rope(&mut b, Vec3::Y * 4.4, Vec3::new(a.x, 0.0, a.y), 0.10, 0.010, 5);
    }
    c.with(cloth(RED));
    let at = |u: f32, v: f32| Vec3::new(u * 3.6, 6.25 - 0.62 * (v + (0.5 - v) * u * 0.72) - 0.30 * u * u, 0.16 * (u * 8.5).sin() * u);
    sail(&mut c, 12, 2, at, |u, _| 0.62 * u);
    // Three smaller ones on the stay.
    for (i, color) in [0xf0e2c4u32, 0x4f86a8, 0xe0a23c].into_iter().enumerate() {
        let a = Vec2::from_angle(0.9) * 2.3;
        let q = |t: f32| hang(Vec3::Y * 4.4, Vec3::new(a.x, 0.0, a.y), 0.10, t);
        c.with(cloth(color));
        let t = 0.22 + 0.17 * i as f32;
        strip(&mut c, q(t), q(t + 0.09), 0.52, 0.45, 0.25, Vec3::ZERO);
    }
    let mast = p.lib.add(model("survey mast", b, c, 700.0));
    let q = mid - look * 1.4 + side * 5.0;
    let g = p.put(mast, q, crate::wild::WIND, 1.0);
    p.post(g, 0.14, 4.0);

    let mut b = Builder::new();
    let mut crate_ = |at: Vec3, half: Vec3, yaw: f32, open: bool| {
        b.at(at, Quat::from_rotation_y(yaw));
        b.with(wood.tint(0.9));
        b.cube(Vec3::Y * half.y, half * Vec3::new(0.97, 0.96, 0.97), 0.01);
        b.with(dark);
        for y in [0.05f32, half.y * 2.0 - 0.05] {
            for s in [-1.0f32, 1.0] {
                b.cube(Vec3::new(0.0, y, s * half.z), Vec3::new(half.x, 0.045, 0.014), 0.004);
                b.cube(Vec3::new(s * half.x, y, 0.0), Vec3::new(0.014, 0.045, half.z), 0.004);
            }
        }
        if open {
            b.with(Mat::hex(0x2c2119, layer::NONE, 1.0));
            b.cube(Vec3::Y * (half.y * 1.93), Vec3::new(half.x * 0.88, 0.012, half.z * 0.88), 0.0);
        }
        b.pop();
    };
    crate_(Vec3::ZERO, Vec3::new(0.46, 0.26, 0.32), 0.1, false);
    crate_(Vec3::new(0.98, 0.0, 0.12), Vec3::new(0.36, 0.30, 0.34), -0.25, true);
    crate_(Vec3::new(0.05, 0.52, 0.02), Vec3::new(0.32, 0.20, 0.24), 0.5, false);
    // Rolls of maps in the open one, and a coil of measuring line beside it.
    for (i, x) in [-0.14f32, 0.0, 0.13, 0.05].into_iter().enumerate() {
        b.with(Mat::hex(SHEET[i % 3], layer::NONE, 0.9));
        b.cylinder(Vec3::new(0.98 + x, 0.30, 0.10 + 0.05 * i as f32), Vec3::new(0.92 + x * 1.6, 0.98 + 0.05 * i as f32, 0.04 + 0.08 * i as f32), 0.038, 0.038, 8, true);
    }
    b.with(Mat::hex(ROPE, layer::NONE, 0.9));
    for i in 0..5 {
        let k = 0.19 + 0.012 * (i % 2) as f32;
        let ring: Vec<Vec3> = (0..=14).map(|j| { let a = j as f32 / 14.0 * TAU; Vec3::new(-0.80 + a.cos() * k, 0.03 + 0.035 * i as f32, 0.28 + a.sin() * k) }).collect();
        b.tube(&ring, &[0.018; 15], 5, 1.0, Vec3::Y, false);
    }
    let m = p.model("survey crates", b.finish(), 160.0);
    let q = mid + look * 1.6 - side * 2.0;
    let yaw = face(side) + 0.2;
    let g = p.ground(q);
    p.lib.place(m, Inst::posed(g - Vec3::Y * 0.02, kit::on_slope(p, q, yaw, 1.0), 1.0));
    p.wall(q + xz(Quat::from_rotation_y(yaw) * Vec3::new(0.42, 0.0, 0.05)), Vec2::new(0.95, 0.38), yaw, g.y - 0.5, g.y + 1.0);

    // The fire is out. The kettle still hangs over it.
    let mut b = Builder::new();
    for i in 0..9 {
        let a = Vec2::from_angle(i as f32 / 9.0 * TAU) * 0.42;
        b.with(Mat::hex(0x8b8078, layer::ROCK, 0.95).tint(r.range(0.8, 1.1)));
        b.at(Vec3::new(a.x, 0.04, a.y), Quat::from_rotation_y(r.f() * TAU));
        b.blob(1, |d| d * Vec3::new(0.13, 0.085, 0.10) * (1.0 + 0.25 * noise3(d * 1.7, i as u32)));
        b.pop();
    }
    b.with(Mat::hex(0x37302f, layer::DIRT, 1.0));
    b.at(Vec3::ZERO, Quat::IDENTITY);
    b.lathe(&[(0.36, 0.0), (0.20, 0.05), (0.0, 0.07)], 12, false);
    b.pop();
    b.with(dark);
    for i in 0..3 {
        let a = Vec2::from_angle(i as f32 * TAU / 3.0) * 0.62;
        b.cylinder(Vec3::new(a.x, -0.05, a.y), Vec3::new(-a.x * 0.10, 1.25, -a.y * 0.10), 0.022, 0.016, 5, true);
    }
    b.with(Mat::hex(0x3b3a42, layer::NONE, 0.5));
    b.cylinder(Vec3::Y * 0.62, Vec3::Y * 1.12, 0.006, 0.006, 4, false);
    b.at(Vec3::Y * 0.36, Quat::IDENTITY);
    b.lathe(&[(0.0, 0.0), (0.12, 0.01), (0.155, 0.08), (0.13, 0.18), (0.07, 0.215), (0.02, 0.23), (0.025, 0.26), (0.0, 0.265)], 14, false);
    b.tube(&[Vec3::new(0.13, 0.10, 0.0), Vec3::new(0.21, 0.15, 0.0), Vec3::new(0.24, 0.22, 0.0)], &[0.030, 0.022, 0.016], 7, 1.0, Vec3::Z, true);
    b.pop();
    let m = p.model("cold fire", b.finish(), 120.0);
    let q = mid - look * 2.0 + side * 0.2;
    let g = p.put(m, q, 0.4, 1.0);
    p.post(g, 0.45, 0.9);
}

const SHEET: [u32; 3] = [0xf3e8cc, 0xe5cf9e, 0xf6eedb];
