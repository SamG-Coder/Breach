//! The antechamber: what the game shows before it is the game. Endless black, white paper, and whoever one
//! is about to be.
//!
//! There is no floor. What looks like one is the skin of a pool of ink (`wetness: 3`, see `water.wgsl`),
//! and under it everything stands a second time, head down. So somebody else can stand there: draw them on
//! `ante shadow` like anybody, in the avatar's pose mirrored, and hand them to [`below`].
//!
//! Five giant sheets stand in a circle round `ante you`, one for each step, and they watch the camera.
//! Wherever it goes round there, at 2.5 to 4 m, one of them is between it and the figure halfway from each
//! step to the next, with the figure's shadow and the writing the wrong way round on it; then it swings
//! round, and when the camera arrives it hangs behind the figure on the left. [`view`] is such a camera.
//! [`light`] and [`lamps`] are four kinds of light to judge somebody by, and [`KNOBS`] turns the rest.

use super::{pen, Air};
use crate::math::*;
use crate::mesh::*;
use crate::scene::{part, DrawList, Env, Inst, Light, Particle, View, Window};
use crate::world::{Placer, Spot, World};
use glam::{Mat3, Quat, Vec2, Vec3, Vec4};
use std::sync::OnceLock;

pub const AT: Vec3 = Vec3::new(-5000.0, 0.0, -6000.0);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn w2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
const fn c(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

/// What a stretch may turn, by the name in [`World::knobs`].
///
/// - `terms`: 0 to 1 the terms of service run past, at 1 they have stopped at § 41.3, and from 1 to 2 the
///   paper is pulled up into the dark. Without it there is none.
/// - `tick`: 1 puts a tick into the box.
/// - `gate`: 0 shut, 1 open. Without it there is none.
/// - `sheets`: 1 where they belong, down to 0 gone up into the dark, for whoever is to stand alone. By
///   themselves the five keep up there as long as the terms are running.
/// - `light`: 0 the crack, 1 noon, 2 lamplight, 3 storm; what lies between is a mixture.
pub const KNOBS: [&str; 5] = ["terms", "tick", "gate", "sheets", "light"];

/// Height of the floor at a place measured from [`AT`].
pub fn floor(_l: Vec3) -> f32 {
    0.0
}

// ---------------------------------------------------------------- Going round

/// From one step to the next: a fifth of the way round.
const STEP: f32 = TAU / 5.0;

/// The way out at an angle, 0 being south, where the first look comes from. Then to its right.
fn out(a: f32) -> Vec3 {
    v(a.sin(), 0.0, a.cos())
}

/// Six ways to look at somebody: how far away, how high, at what height, and through what lens.
/// The whole room; discipline; origin, with both of them in it like a court card; looks; handle; receipt.
const EYES: [[f32; 4]; 6] = [[7.20, 1.60, 1.12, 0.80], [3.90, 1.20, 0.62, 0.74], [4.00, 0.86, 0.03, 0.94], [2.70, 1.44, 1.22, 0.62], [3.00, 0.95, 1.10, 0.66], [3.90, 1.05, 0.88, 0.50]];
/// And the one through the paper.
const THROUGH: [f32; 4] = [3.55, 1.26, 1.14, 0.76];

/// The camera at a step from 0 to 5. In between it goes round behind a sheet.
pub fn view(step: f32) -> View {
    let step = step.clamp(0.0, 5.0);
    let k = (step as usize).min(4);
    let t = ease_in_out(step - k as f32);
    let m = (t * PI).sin().max(0.0).powf(0.8);
    let e: [f32; 4] = std::array::from_fn(|i| lerp(lerp(EYES[k][i], EYES[k + 1][i], t), THROUGH[i], m));
    let pos = out((k as f32 + t) * STEP) * e[0] + Vec3::Y * e[1];
    View { pos: AT + pos, rot: look_rot(v(0.0, e[2], 0.0) - pos, Vec3::Y), fov: e[3] }
}

/// Where a sheet stands, by how far to the right of the camera it belongs, in degrees: where it really is,
/// how far out and how high, how far it has turned away, how bright it is, how much light it takes, and
/// how big it is.
const STANDS: [[f32; 8]; 8] = [
    [-180.0, -149.0, 14.0, 2.60, 12.0, 0.75, 1.0, 1.0],
    [-108.0, -153.5, 7.0, 3.10, -10.0, 0.75, 1.0, 1.0],
    [-36.0, -143.0, 4.6, 1.74, -12.0, 0.95, 1.0, 1.0],
    [-21.0, -21.0, 1.80, 1.22, 0.0, 0.04, 1.0, 1.36],
    [21.0, 21.0, 1.80, 1.22, 0.0, 0.04, 1.0, 1.36],
    [36.0, 42.0, 3.40, 1.80, 62.0, 0.12, 0.06, 1.0],
    [108.0, 118.0, 4.80, 1.80, 78.0, 0.05, 0.06, 1.0],
    [180.0, 211.0, 14.0, 2.60, 12.0, 0.75, 1.0, 1.0],
];

/// How far the camera has gone round, and how far away it is.
fn round(eye: Vec3) -> (f32, f32) {
    (eye.x.atan2(eye.z), xz(eye).length())
}
/// The angle between the camera and the place where a sheet belongs: 0 when it is right behind it.
fn to_sheet(k: usize, eye: Vec3) -> f32 {
    wrap_angle((k as f32 + 0.5) * STEP - round(eye).0)
}

/// One of the five, as it hangs just now.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// Its middle, measured from [`AT`], and how it is turned; what is written on it looks along +Z.
    pub pos: Vec3,
    pub rot: Quat,
    /// 1 is 2.10 by 2.97 m.
    pub size: f32,
    /// How much it shines, and how much light it takes from elsewhere.
    pub glow: f32,
    pub tint: f32,
}

/// One of the five sheets as somebody at `eye` (measured from [`AT`]) finds it.
pub fn sheet(k: usize, eye: Vec3, time: f32) -> Sheet {
    let at = to_sheet(k, eye).to_degrees();
    let i = STANDS.iter().rposition(|s| s[0] <= at).unwrap_or(0).min(STANDS.len() - 2);
    let (a, b) = (&STANDS[i], &STANDS[i + 1]);
    let t = smoothstep(0.0, 1.0, (at - a[0]) / (b[0] - a[0]));
    let [_, side, out_to, high, turn, glow, tint, size]: [f32; 8] = std::array::from_fn(|j| lerp(a[j], b[j], t));
    let (angle, far) = round(eye);
    // How much it is before the lens. A camera that comes closer pushes it before itself.
    let front = (size - 1.0) / 0.36;
    let r = lerp(out_to, out_to.min((far - 0.95).max(1.2)), front);
    let sway = |f: f32, o: f32| (time * f + o + k as f32 * 2.1).sin();
    let here = angle + side.to_radians();
    let lean = [0.30, -0.27, 0.32, -0.30, 0.28][k] * lerp(1.0, 0.8, front) + 0.020 * sway(0.50, 0.0);
    let turn = here + PI + turn.to_radians() + 0.05 * (1.0 - front) * sway(0.33, 2.0);
    Sheet {
        pos: out(here) * r + Vec3::Y * (high + 0.03 * sway(0.41, 1.0)),
        rot: Quat::from_rotation_y(turn) * Quat::from_rotation_x(0.03 * sway(0.37, 0.5)) * Quat::from_rotation_z(lean),
        size,
        glow,
        tint,
    }
}

/// How much of a sheet is between somebody at `eye` and the figure, 0 or 1 and little in between.
pub fn passing(eye: Vec3) -> f32 {
    let near = (0..5).map(|k| to_sheet(k, eye).abs()).fold(f32::MAX, f32::min).to_degrees();
    let far = round(eye).1;
    smoothstep(27.0, 20.0, near) * smoothstep(2.0, 2.4, far) * smoothstep(5.4, 4.6, far)
}

// ---------------------------------------------------------------- Light

/// The kinds of light one can look at oneself in, in the order of the knob `light`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    /// What there is before anybody asks: paper that shines, and the crack in the dark.
    Crack,
    /// A meadow at noon.
    Noon,
    /// An inn.
    Lamplight,
    /// Wednesday.
    Storm,
}
pub const MOODS: [Mood; 4] = [Mood::Crack, Mood::Noon, Mood::Lamplight, Mood::Storm];

const BLACK: Vec3 = c(0.0026, 0.0028, 0.0052);
/// The light along the edges of the crack.
const COLD: Vec3 = c(0.212, 0.791, 1.000);
const VIOLET: Vec3 = c(0.392, 0.262, 1.000);

/// As the camera sees it, from where the figure stands: to its right, up, and towards the camera.
fn seen_from(eye: Vec3) -> impl Fn(f32, f32, f32) -> Vec3 {
    let to = out(round(eye).0);
    move |x, y, z| v(to.z, 0.0, -to.x) * x + Vec3::Y * y + to * z
}

/// The air in a kind of light, as somebody at `eye` (measured from [`AT`]) sees it: the light goes round
/// with the camera, so that every step shows the same light on another side of one. Put [`lamps`] with it.
pub fn light(kind: Mood, eye: Vec3) -> Env {
    let p = seen_from(eye);
    let e = Env {
        indoor: true,
        land: false,
        fog_density: 0.020,
        fog_falloff: 0.0,
        fog_color: BLACK,
        shafts: 0.0,
        dust: 0.0,
        saturation: 1.05,
        wetness: 3.0,
        // A lamp somewhere far up, with a round hole in front of it.
        window: (AT + Vec3::Y * 0.95).extend(1.55),
        dial: Vec4::new(0.0, 0.0, -1.0, 0.0),
        hero: (AT + Vec3::Y).extend(0.0),
        ..Env::default()
    };
    let e = match kind {
        Mood::Crack => Env {
            // White paper on the left, and on the right, from far away, the crack.
            ambient: c(0.100, 0.104, 0.150),
            bounce: c(0.055, 0.060, 0.105),
            key: p(0.56, 0.36, -0.82).normalize(),
            key_color: COLD.lerp(Vec3::ONE, 0.12) * 4.6,
            windows: [Window::new(AT + p(-2.9, 2.1, 3.3), p(2.9, -0.9, -3.3).normalize(), 2.2, 3.0, c(2.50, 2.50, 2.58)), Window::default(), Window::default(), Window::default()],
            ..e
        },
        Mood::Noon => Env {
            ambient: c(0.80, 0.93, 1.08),
            bounce: c(0.60, 0.66, 0.56),
            key: p(-0.50, 0.96, 0.62).normalize(),
            key_color: c(4.30, 4.00, 3.40),
            ..e
        },
        Mood::Lamplight => Env { ambient: c(0.040, 0.046, 0.082), bounce: c(0.050, 0.036, 0.030), key: p(0.72, 0.42, -0.80).normalize(), key_color: c(0.20, 0.34, 0.78) * 1.6, ..e },
        Mood::Storm => Env {
            ambient: c(0.200, 0.250, 0.310),
            bounce: c(0.110, 0.135, 0.160),
            key: p(0.45, 0.85, -0.42).normalize(),
            key_color: c(1.05, 1.35, 1.65),
            rain: 0.9,
            saturation: 0.95,
            ..e
        },
    };
    // Behind a sheet the light comes from beyond the figure, low, and draws it on the paper.
    let k = passing(eye);
    if k <= 0.0 {
        return e;
    }
    let mut windows = e.windows;
    windows[0].color *= 1.0 - k;
    Env {
        ambient: e.ambient.lerp(c(0.030, 0.034, 0.060), k),
        bounce: e.bounce.lerp(c(0.020, 0.022, 0.040), k),
        windows,
        key: if k > 0.5 { p(0.06, 0.055, -1.0).normalize() } else { e.key },
        key_color: if k > 0.5 { c(8.6, 9.0, 9.6) * (k * 2.0 - 1.0) } else { e.key_color * (1.0 - k * 2.0) },
        // The round light of a projector, a little smaller than the picture.
        window: e.window.truncate().extend(lerp(e.window.w, 1.02, k)),
        ..e
    }
}

/// The lamps that go with a kind of light.
pub fn lamps(kind: Mood, eye: Vec3) -> Vec<Light> {
    let p = seen_from(eye);
    let k = 1.0 - passing(eye);
    let lamp = |at: Vec3, size: f32, radius: f32, color: Vec3| Light { size, ..Light::new(AT + at, radius, color * k) };
    match kind {
        Mood::Crack => vec![lamp(p(-1.5, 1.30, -1.5), 0.3, 4.6, VIOLET * 4.0), lamp(p(0.5, 1.6, 3.2), 0.9, 7.0, c(0.95, 0.97, 1.05) * 2.6)],
        Mood::Lamplight => vec![lamp(p(-1.15, 1.72, 1.25), 0.16, 7.5, c(1.0, 0.60, 0.29) * 7.0), lamp(p(1.9, 0.75, 1.6), 0.6, 5.0, c(1.0, 0.46, 0.22) * 1.5)],
        _ => vec![],
    }
}

/// Two airs mixed, for as long as it takes to change the light.
fn mixed(a: &Env, b: &Env, t: f32) -> Env {
    let mut e = if t < 0.5 { *a } else { *b };
    e.ambient = a.ambient.lerp(b.ambient, t);
    e.bounce = a.bounce.lerp(b.bounce, t);
    e.saturation = lerp(a.saturation, b.saturation, t);
    e.rain = lerp(a.rain, b.rain, t);
    // One light goes out before the other one comes on.
    e.key_color *= (t * 2.0 - 1.0).abs();
    e.windows[0].color *= (t * 2.0 - 1.0).abs();
    e
}

/// The air at a place measured from [`AT`].
pub fn env(eye: Vec3, _air: &Air) -> Env {
    light(Mood::Crack, eye)
}

// ---------------------------------------------------------------- Whoever stands below

/// Turns somebody who has just been put on the list on their head: whoever stood on the ink at `at`, looking
/// along `yaw`, now hangs below it, soles to soles with the avatar. `joints` and `actors` are how long
/// those lists were before. With the avatar's pose mirrored they copy every move.
pub fn below(list: &mut DrawList, joints: usize, actors: usize, at: Vec3, yaw: f32) {
    let f = yaw_dir(yaw);
    // Half a turn about the way they look.
    let m = Mat3::from_cols(f * 2.0 * f.x - Vec3::X, f * 2.0 * f.y - Vec3::Y, f * 2.0 * f.z - Vec3::Z);
    let at = v(at.x, AT.y, at.z);
    for j in &mut list.joints[joints..] {
        let old = *j;
        for (k, row) in j.iter_mut().enumerate() {
            let r = m.row(k);
            for (i, x) in row.iter_mut().enumerate() {
                *x = r.x * old[0][i] + r.y * old[1][i] + r.z * old[2][i];
            }
            row[3] += at[k] - r.dot(at);
        }
    }
    for a in &mut list.actors[actors..] {
        a.center = at + m * (a.center - at);
    }
}

// ---------------------------------------------------------------- Whatever moves

type Pair = [&'static str; 2];
const SHEETS: [Pair; 5] = [["ante sheet 1", "below sheet 1"], ["ante sheet 2", "below sheet 2"], ["ante sheet 3", "below sheet 3"], ["ante sheet 4", "below sheet 4"], ["ante sheet 5", "below sheet 5"]];
const LEAVES: [Pair; 4] = [["ante leaf 1", "below leaf 1"], ["ante leaf 2", "below leaf 2"], ["ante leaf 3", "below leaf 3"], ["ante leaf 4", "below leaf 4"]];
const STRIP: Pair = ["ante strip", "below strip"];
const BOX: Pair = ["ante box", "below box"];
const TICK: Pair = ["ante tick", "below tick"];
const FRAME: Pair = ["ante gate", "below gate"];
const FLAP: Pair = ["ante flap", "below flap"];
const LIGHT: Pair = ["ante beyond", "below beyond"];

/// Puts a thing on the ink, and once more below it.
fn show(w: &World, list: &mut DrawList, name: Pair, i: Inst) {
    list.props.push((w.moving[name[0]], i));
    let ([x, y, z], [a, b, c, d]) = (i.pos, i.rot);
    list.props.push((w.moving[name[1]], Inst { pos: [x, 2.0 * AT.y - y, z], rot: [-a, b, -c, d], ..i }));
}

/// Where the strip with the terms comes out of the ink, and which way it faces.
const TERMS: (Vec3, f32) = (c(-2.9, 0.0, -4.2), 0.30);
/// How much bigger it is than it was drawn.
const LARGE: f32 = 1.5;
/// How high the last section stops, and from where to where one sees any writing at all.
const STOP: f32 = 0.98;
const HIGH: f32 = 12.0;
/// The middle of the gate.
const GATE: Vec3 = c(0.0, 2.28, -12.0);
/// From its middle to a corner of the opening.
const HOLE: f32 = 2.35;

/// Far away there are more of them than anybody will ever read.
struct Leaf {
    kind: usize,
    at: Vec3,
    yaw: f32,
    lean: f32,
    tip: f32,
    size: f32,
    pace: f32,
    glow: f32,
}

fn leaves() -> &'static [Leaf] {
    static ALL: OnceLock<Vec<Leaf>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut r = Rng::new(413);
        let mut all: Vec<Leaf> = vec![];
        let mut leaf = |r: &mut Rng, a: f32, far: f32, y: f32, glow: f32| {
            let at = out(a) * far + Vec3::Y * y;
            all.push(Leaf {
                kind: r.below(4),
                at,
                yaw: a + PI + r.s() * 0.7,
                lean: (0.26 + 0.09 * r.f()) * if r.chance(0.5) { 1.0 } else { -1.0 },
                tip: r.s() * 0.16,
                size: r.range(0.75, 1.45),
                pace: r.range(0.05, 0.12) * if r.chance(0.5) { 1.0 } else { -1.0 },
                glow,
            })
        };
        for k in 0..5 {
            // What the camera of this step has behind the figure: paper on its left, on its right next to nothing.
            let middle = k as f32 * STEP + PI;
            for i in 0..8 {
                let t = i as f32 / 7.0;
                // Where the gate is going to be, and the crack, there is only the dark.
                let far = lerp(if k == 0 { 17.0 } else { 10.5 }, 48.0, t * t) * r.range(0.92, 1.08);
                // Right behind the figure, too: whoever is being looked at stands before nothing.
                let side = lerp(0.60, lerp(0.32, 0.22, t), r.f().powf(0.8));
                let y = r.range(0.9, 2.2) + far * r.range(0.0, 0.20);
                leaf(&mut r, middle + side, far, y, 1.0);
            }
            for _ in 0..if k == 0 { 0 } else { 3 } {
                let far = r.range(26.0, 48.0);
                let (side, y) = (r.range(-0.55, -0.22), 1.0 + far * r.range(0.02, 0.24));
                leaf(&mut r, middle + side, far, y, 0.4);
            }
        }
        all
    })
}

/// What stands on the strip, from the top: how far down, and what it is.
enum Row {
    Section(usize),
    Line(usize),
    Box,
}
const LAST: usize = 41;

fn rows() -> &'static [(f32, Row)] {
    static ALL: OnceLock<Vec<(f32, Row)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut r = Rng::new(41);
        let (mut all, mut y, mut last) = (vec![], 0.0f32, 99);
        for s in 1..=LAST {
            y += 0.13;
            all.push((y, Row::Section(s)));
            y += 0.105;
            if s == LAST {
                break;
            }
            for _ in 0..4 + r.below(5) {
                let mut k = r.below(TEXT.len());
                if k == last {
                    k = (k + 1) % TEXT.len();
                }
                last = k;
                all.push((y, Row::Line(k)));
                y += 0.072;
            }
        }
        all.push((y + 0.115, Row::Box));
        all
    })
}

/// How far the strip hangs out at a height, towards whoever reads it.
fn hang(y: f32) -> f32 {
    0.16 * (y * 0.62 + 0.5).sin() * smoothstep(0.0, 3.0, y) + 0.012 * y * y * 0.35
}

/// Everything that moves, and all of it does. `eye` is measured from [`AT`].
pub fn draw(w: &World, eye: Vec3, air: &Air, list: &mut DrawList) {
    let t = air.time;
    // ---- Light, if somebody has chosen one
    let mood = w.knob("light").unwrap_or(0.0).clamp(0.0, 3.0);
    let (a, k) = (mood.floor() as usize, mood.fract());
    let hero = list.env.hero;
    let mut storm = f32::from(a == 3);
    if mood > 0.0 {
        list.env = light(MOODS[a], eye);
        if k > 0.0 {
            list.env = mixed(&list.env, &light(MOODS[a + 1], eye), k);
            storm = if a == 2 { k } else { 0.0 };
        }
        if hero != Vec4::ZERO {
            list.env.hero = hero;
        }
    }
    let flash = storm * (1.0 - passing(eye)) * super::flat::lightning(&Air { storm: 1.0, ..*air });
    if flash > 0.0 {
        list.env.key = seen_from(eye)(-0.60, 0.55, 0.30).normalize();
        list.env.key_color = c(5.0, 6.0, 8.4) * flash;
    }
    for (m, k) in [(a, 1.0 - k), (a + 1, k)] {
        if k > 0.0 {
            list.lights.extend(lamps(MOODS[m], eye).into_iter().map(|l| Light { color: l.color.map(|x| x * k), ..l }));
        }
    }
    let day = if a == 0 { k } else if a == 1 { 1.0 - k } else { 0.0 };

    // ---- The five of them
    let here = w.knob("sheets").unwrap_or_else(|| w.knob("terms").map_or(1.0, |x| smoothstep(1.25, 2.0, x))).clamp(0.0, 1.0);
    if here > 0.0 {
        let up = (1.0 - here) * (1.0 - here) * 6.0;
        for (k, name) in SHEETS.into_iter().enumerate() {
            let s = sheet(k, eye, t);
            show(w, list, name, Inst::posed(AT + s.pos + Vec3::Y * up, s.rot, s.size).glow(s.glow * 0.34 * here).tint(s.tint));
            if s.size > 1.1 {
                // The one before the lens dips into the ink, so there is nothing of it to be mirrored.
                list.props.pop();
            }
        }
    }
    // And all the others. On the right of the picture, where the writing goes, they keep in the dark.
    let (angle, far) = round(eye);
    let near = smoothstep(9.6, 8.0, far);
    let to = out(angle);
    let there = w.knob("sheets").map_or(1.0, |x| smoothstep(0.0, 1.0, x));
    for l in leaves().iter().filter(|_| there > 0.0) {
        let d = l.at - eye;
        let deep = -(d.x * to.x + d.z * to.z);
        let side = (d.x * to.z - d.z * to.x) / deep.max(0.5);
        let hush = 1.0 - 0.94 * near * smoothstep(0.12, 0.26, side) * f32::from(deep > 0.0);
        let turn = l.yaw + 0.55 * (t * l.pace + l.at.x).sin();
        let rot = Quat::from_rotation_y(turn) * Quat::from_rotation_x(l.tip) * Quat::from_rotation_z(l.lean + 0.03 * (t * 0.31 + l.at.z).sin());
        let i = Inst::posed(AT + l.at + Vec3::Y * (0.06 * (t * 0.23 + l.at.x * 3.0).sin() + 5.0 * (1.0 - there)), rot, l.size);
        show(w, list, LEAVES[l.kind], i.glow(l.glow * hush * there * 0.32).tint(hush));
    }

    // ---- What everybody agrees to
    if let Some(run) = w.knob("terms") {
        let gone = smoothstep(1.0, 2.0, run) * (HIGH + 3.0);
        let q = Quat::from_rotation_y(TERMS.1);
        let on = |y: f32, off: f32| {
            let slope = (hang(y + 0.05) - hang(y - 0.05)) / 0.1;
            (AT + TERMS.0 + q * v(0.0, y, hang(y) + off) * LARGE, q * Quat::from_rotation_x(slope.atan()))
        };
        if gone < HIGH {
            show(w, list, STRIP, Inst::posed(AT + TERMS.0 + Vec3::Y * gone * LARGE, q, LARGE).glow(0.85));
        }
        let all = rows();
        let long = all[all.len() - 1].0;
        // The last section comes up out of the ink and stops before one's eyes.
        let moved = lerp(HIGH, long + STOP, run.min(1.0)) + gone;
        let from = all.partition_point(|r| moved - r.0 > HIGH + 1.0);
        for (d, row) in &all[from..] {
            let y = moved - d;
            if y < 0.05 {
                break;
            }
            let (p, r) = on(y, 0.004);
            let i = Inst::posed(p, r, LARGE);
            match row {
                Row::Line(k) => show(w, list, LINES[*k], i),
                Row::Box => {
                    show(w, list, BOX, i);
                    if w.knob("tick").unwrap_or(0.0) > 0.5 {
                        show(w, list, TICK, i);
                    }
                }
                Row::Section(s) => {
                    // The sign, then the number, set by hand.
                    let digits = [Some(10), (*s >= 10).then_some(s / 10), Some(s % 10), (*s == LAST).then_some(11), (*s == LAST).then_some(3)];
                    let mut x = -0.93;
                    for (j, g) in digits.into_iter().flatten().enumerate() {
                        show(w, list, DIGITS[g], Inst { pos: (p + r * (Vec3::X * x * LARGE)).into(), ..i });
                        x += if j == 0 { 0.105 } else if g == 11 { 0.052 } else { 0.074 };
                    }
                }
            }
        }
    }

    // ---- The way out
    if let Some(open) = w.knob("gate") {
        let open = open.clamp(0.0, 1.0);
        let breath = 0.5 + 0.5 * (t * 0.9).sin();
        show(w, list, FRAME, Inst::new(AT + GATE, 0.0, 1.0).glow(lerp(0.26, 0.55, open)));
        show(w, list, LIGHT, Inst::new(AT + GATE - Vec3::Z * 0.30, 0.0, 1.0).glow(lerp(0.55 + 0.25 * breath, 1.5, open)));
        for k in 0..8 {
            // One after another, like the petals of something that has thought about it.
            let late = [0.00f32, 0.10, 0.22, 0.34, 0.46, 0.40, 0.28, 0.14][k];
            let f = ease_in_out(saturate((open - late * 0.6) / 0.62));
            // The lowest one lies down on the ink, for somebody to walk on.
            let wide = [1.50f32, 1.72, 2.25, 2.55, 2.65, 2.55, 2.25, 1.72][k];
            let turn = Quat::from_rotation_z(k as f32 / 8.0 * TAU);
            let edge = HOLE * (PI / 8.0).cos();
            let q = turn * Quat::from_rotation_x(wide * f);
            let hinge = AT + GATE + turn * v(0.0, -edge, 0.02);
            show(w, list, FLAP, Inst::posed(hinge, q, 1.0).glow(lerp(0.34, 0.70, f)));
        }
        for (at, r, k) in [(GATE + v(0.0, 0.0, 1.6), 9.0, 14.0), (v(0.0, 2.2, -5.5), 9.0, 7.0)] {
            list.lights.push(Light { size: 1.2, ..Light::new(AT + at, r, COLD.lerp(Vec3::ONE, 0.35) * k * open) });
        }
        if open == 0.0 {
            list.lights.truncate(list.lights.len() - 2);
        }
    }

    // ---- Dust: of paper, what else
    let dust = lerp(0.55, 1.0, day);
    for i in 0..60 {
        let h = |k: i32| hash01(i, k, 31);
        let y = 3.6 - (h(0) * 3.6 + t * lerp(0.03, 0.07, h(1))).rem_euclid(3.6);
        let a = h(2) * TAU + t * 0.02;
        let p = out(a) * lerp(0.7, 5.2, h(3).sqrt()) + v(0.10 * (t * 0.5 + h(4) * 9.0).sin(), y, 0.10 * (t * 0.4 + h(5) * 9.0).cos());
        let seen = smoothstep(0.0, 0.4, y) * smoothstep(3.6, 3.0, y) * (0.55 + 0.45 * (t * lerp(0.6, 1.4, h(6)) + h(7) * TAU).sin());
        list.particles.push(Particle {
            pos: (AT + p).into(),
            size: lerp(0.005, 0.011, h(8)),
            color: (c(0.85, 0.92, 1.0) * 0.55 * seen.max(0.0) * dust).into(),
            opacity: 0.0,
            kind: part::MOTE,
            rot: h(9) * TAU,
            age: 0.5,
            seed: h(10),
            ..Default::default()
        });
    }
}

// ---------------------------------------------------------------- Paper

const PAPER: u32 = 0xf6f3ec;
const INK: u32 = 0x181a26;
const RED: u32 = 0xff4b2e;

fn ink() -> Mat {
    Mat::hex(INK, layer::NONE, 0.9)
}
/// It shines by itself as much as whoever puts it there likes: 0.2 is paper in the dark.
fn white() -> Mat {
    Mat { emissive: 1.0, ..Mat::hex(PAPER, layer::NONE, 0.9) }
}

/// The same thing upside down, for below.
fn flipped(m: &Mesh) -> Mesh {
    let mut m = m.clone();
    for x in &mut m.verts {
        x.pos[1] = -x.pos[1];
        x.normal[1] = -x.normal[1];
    }
    for t in m.idx.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    m
}
/// The other side of something flat, lit like the first: light comes through paper.
fn through(m: &Mesh, deep: f32) -> Mesh {
    let mut m = m.clone();
    for x in &mut m.verts {
        x.pos[2] -= deep;
    }
    for t in m.idx.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    m
}

/// How far a sheet has curled at a point of it, and how steeply. No two do it the same way.
fn curl(p: Vec2, half: Vec2, s: f32) -> f32 {
    let (u, t) = (p.x / half.x, p.y / half.y);
    let (sx, sy) = ((s * 7.3).sin().signum(), (s * 3.1).cos().signum());
    let corner = (u * sx + t * sy - 1.15).max(0.0);
    half.x * (0.085 * (u * u - 0.4) * (0.6 + 0.4 * (s * 2.7).sin()) + 0.022 * (t * 2.6 + s).sin() + 0.20 * corner * corner)
}

/// A sheet of paper with something on it, seen from +Z, `wide` by `high`. From behind one reads it the
/// wrong way round.
fn paper(wide: f32, high: f32, s: f32, write: &dyn Fn(&mut Builder)) -> Mesh {
    let half = w2(wide, high) * 0.5;
    let mut b = Builder::new();
    let (nx, ny) = (12, 16);
    let mut ids = vec![];
    for j in 0..=ny {
        for i in 0..=nx {
            let (u, t) = (i as f32 / nx as f32 * 2.0 - 1.0, j as f32 / ny as f32 * 2.0 - 1.0);
            // A little darker towards the edges and at the foot: that is all the drawing it needs.
            let k = 1.0 - 0.10 * u.abs().powi(4) - 0.08 * t.abs().powi(4) - 0.34 * smoothstep(0.9, -1.0, t) + 0.03 * (s * 5.0 + u * 2.0 + t).sin();
            b.with(white().tint(k));
            ids.push(b.vert(v(u * half.x, t * half.y, 0.0), Vec3::Z, w2(u, t)));
        }
    }
    for j in 0..ny {
        for i in 0..nx {
            let a = j * (nx + 1) + i;
            b.quad_idx(ids[a], ids[a + 1], ids[a + nx + 2], ids[a + nx + 1]);
        }
    }
    let blank = b.finish();
    let mut b = Builder::new();
    b.with(ink());
    write(&mut b);
    let print = b.finish();
    let mut m = Mesh::default();
    for (part, z) in [(&blank, 0.0), (&through(&blank, 0.002), 0.0), (&print, 0.003), (&through(&print, 0.0), -0.005)] {
        m.append(part, glam::Mat4::from_translation(Vec3::Z * z));
    }
    for x in &mut m.verts {
        let p = w2(x.pos[0], x.pos[1]);
        let e = 0.01;
        let f = |d: Vec2| curl(p + d, half, s);
        x.pos[2] += f(Vec2::ZERO);
        x.normal = pack_normal(v(f(w2(-e, 0.0)) - f(w2(e, 0.0)), f(w2(0.0, -e)) - f(w2(0.0, e)), 2.0 * e).normalize(), 0.0);
    }
    m
}

/// An empty box, drawn with a pen.
fn frame(b: &mut Builder, c: Vec2, half: Vec2, pen: f32) {
    let q = [c - half, c + w2(half.x, -half.y), c + half, c + w2(-half.x, half.y)];
    for i in 0..4 {
        pen::bar(b, q[i], q[(i + 1) % 4], pen);
    }
}
fn lines(b: &mut Builder, pts: &[(f32, f32)], pen: f32) {
    for w in pts.windows(2) {
        pen::bar(b, w2(w[0].0, w[0].1), w2(w[1].0, w[1].1), pen);
    }
}

/// The five forms, ten times the size of the paper on one's desk: 2.10 by 2.97 m.
const A: (f32, f32) = (2.10, 2.97);
const TITLES: [&str; 5] = ["DISCIPLINE", "ORIGIN", "LOOKS", "HANDLE", "RECEIPT"];

fn form(b: &mut Builder, k: usize) {
    let mut r = Rng::new(70 + k as u64);
    let (l, t) = (-A.0 * 0.5 + 0.20, A.1 * 0.5 - 0.22);
    let wide = A.0 - 0.40;
    // Head: who wants to know, a number, a title.
    pen::line(b, "TALLOWGATE", w2(l, t - 0.040), 0.046, 0.16);
    let no = format!("FORM 7C / {}", k + 1);
    pen::line(b, &no, w2(-l - pen::width(&no) * 0.046, t - 0.040), 0.046, 0.16);
    pen::bar(b, w2(l, t - 0.085), w2(-l, t - 0.085), 0.006);
    pen::line(b, TITLES[k], w2(l, t - 0.330), 0.185, 0.17);
    let mut y = t - 0.44;
    y -= pen::small_print(b, &mut r, w2(l, y), wide, 3, 0.052, 0.020) + 0.06;
    let cy = |i: f32| y - i;
    match k {
        0 => {
            // Six ways to be right, each with its sign.
            for i in 0..6 {
                let (x, yy) = (l + 0.27 + (i % 3) as f32 * 0.58, cy(0.28 + (i / 3) as f32 * 0.74));
                frame(b, w2(x, yy), w2(0.24, 0.24), 0.006);
                let q = |p: &[(f32, f32)]| p.iter().map(|p| (x + p.0, yy + p.1)).collect::<Vec<_>>();
                match i {
                    0 => { lines(b, &q(&[(-0.13, -0.13), (0.15, 0.15)]), 0.013); lines(b, &q(&[(-0.13, 0.0), (0.0, -0.13)]), 0.011) }
                    1 => { lines(b, &q(&[(-0.15, -0.15), (0.15, 0.15)]), 0.008); lines(b, &q(&[(0.05, 0.17), (0.17, 0.17), (0.17, 0.05), (0.05, 0.17)]), 0.012) }
                    2 => { for s in [-1.0f32, 1.0] { lines(b, &q(&[(-0.13 * s, -0.14), (0.11 * s, 0.15)]), 0.010); } }
                    3 => { lines(b, &q(&[(-0.08, -0.16), (0.02, -0.10), (0.07, 0.0), (0.02, 0.10), (-0.08, 0.16), (-0.08, -0.16)]), 0.009); lines(b, &q(&[(-0.14, 0.0), (0.16, 0.0)]), 0.008) }
                    4 => { lines(b, &q(&[(-0.12, 0.13), (0.12, 0.13), (0.12, -0.02), (0.0, -0.16), (-0.12, -0.02), (-0.12, 0.13)]), 0.012) }
                    _ => { frame(b, w2(x, yy), w2(0.10, 0.14), 0.010); lines(b, &q(&[(0.0, 0.14), (0.0, -0.14)]), 0.008) }
                }
                pen::small_print(b, &mut r, w2(x - 0.24, yy - 0.285), 0.48, 2, 0.045, 0.018);
            }
        }
        1 => {
            for i in 0..6 {
                let yy = cy(0.10 + i as f32 * 0.255);
                frame(b, w2(l + 0.055, yy), w2(0.050, 0.050), 0.006);
                let name = ["CLERK", "CARTER", "LAMP TRIMMER", "THIRD CHILD", "FOUNDLING", "OTHER"][i];
                pen::line(b, name, w2(l + 0.19, yy - 0.040), 0.080, 0.15);
                pen::small_print(b, &mut r, w2(l + 0.19, yy - 0.075), wide - 0.19, 1, 0.045, 0.018);
                if i == 0 {
                    lines(b, &[(l + 0.025, yy), (l + 0.050, yy - 0.035), (l + 0.125, yy + 0.075)], 0.010);
                }
            }
        }
        2 => {
            // Somebody, seen from the front, with all measurements still open.
            let m = (0.0, cy(0.86));
            let person: [(f32, f32); 15] = [(0.050, 0.555), (0.055, 0.50), (0.170, 0.46), (0.215, 0.20), (0.235, -0.02), (0.195, -0.03), (0.150, 0.22), (0.125, 0.10), (0.145, -0.10), (0.130, -0.45), (0.115, -0.76), (0.165, -0.80), (0.045, -0.80), (0.040, -0.45), (0.0, -0.12)];
            for s in [-1.0f32, 1.0] {
                lines(b, &person.map(|p| (m.0 + p.0 * s, m.1 + p.1)), 0.008);
            }
            let head: Vec<(f32, f32)> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; (m.0 + a.cos() * 0.085, m.1 + 0.655 + a.sin() * 0.110) }).collect();
            lines(b, &head, 0.008);
            for (i, yy) in [0.77f32, 0.46, 0.10, -0.45, -0.80].into_iter().enumerate() {
                for s in [-1.0f32, 1.0] {
                    let (x0, x1) = (0.30f32, 0.62f32);
                    lines(b, &[(m.0 + s * x0, m.1 + yy), (m.0 + s * x1, m.1 + yy)], 0.004);
                    if (i + usize::from(s > 0.0)) % 2 == 0 {
                        let x = if s > 0.0 { m.0 + 0.64 } else { m.0 - 0.86 };
                        pen::small_print(b, &mut r, w2(x, m.1 + yy + 0.030), 0.22, 2, 0.040, 0.016);
                    }
                }
            }
        }
        3 => {
            pen::line(b, "BLOCK CAPITALS PLEASE", w2(l, cy(0.10)), 0.062, 0.15);
            for row in 0..2 {
                for i in 0..8 {
                    frame(b, w2(l + 0.106 + i as f32 * 0.2125, cy(0.32 + row as f32 * 0.26)), w2(0.094, 0.110), 0.006);
                }
            }
            let y = cy(0.92);
            pen::small_print(b, &mut r, w2(l, y), wide, 6, 0.058, 0.020);
            lines(b, &[(l, y - 0.72), (l + 1.1, y - 0.72)], 0.006);
            pen::line(b, "SIGNED IN YOUR SLEEP", w2(l, y - 0.80), 0.042, 0.15);
        }
        _ => {
            for i in 0..8 {
                let yy = cy(0.09 + i as f32 * 0.142);
                let long = r.range(0.45, 0.95);
                pen::small_print(b, &mut r, w2(l, yy + 0.045), long, 1, 0.05, 0.034);
                // What one lacks is printed as a dash.
                if matches!(i, 2 | 5) { lines(b, &[(-l - 0.12, yy + 0.028), (-l, yy + 0.028)], 0.007) } else { pen::small_print(b, &mut r, w2(-l - 0.22, yy + 0.045), 0.22, 1, 0.05, 0.034); }
            }
            let yy = cy(1.26);
            lines(b, &[(l, yy), (-l, yy)], 0.008);
            lines(b, &[(l, yy - 0.030), (-l, yy - 0.030)], 0.004);
            pen::line(b, "YOU OWE", w2(l, yy - 0.200), 0.105, 0.17);
            pen::line(b, "SEE OVER", w2(-l - pen::width("SEE OVER") * 0.105, yy - 0.200), 0.105, 0.17);
            // A stamp, not quite straight.
            b.with(Mat::hex(RED, layer::NONE, 0.9));
            let (m, q) = (w2(0.38, yy - 0.37), 0.24f32);
            for (rad, pen) in [(0.225f32, 0.011f32), (0.185, 0.005)] {
                let ring: Vec<(f32, f32)> = (0..=36).map(|i| { let a = i as f32 / 36.0 * TAU; (m.x + a.cos() * rad, m.y + a.sin() * rad) }).collect();
                lines(b, &ring, pen);
            }
            b.at(m.extend(0.0), Quat::from_rotation_z(q));
            pen::write(b, "PAID", 0.100, 0.20);
            b.pop();
            b.with(ink());
        }
    }
}

/// What the terms say. Nobody has complained so far.
const TEXT: [&str; 24] = [
    "BY FALLING ASLEEP YOU ACCEPT THESE TERMS. BY WAKING UP AS WELL.",
    "THE PLAYER MAY DIE AS OFTEN AS NECESSARY, BUT NOT MORE OFTEN.",
    "NIGHT MEANS NIGHT. DAY MEANS WHATEVER YOUR EMPLOYER SAYS.",
    "WHOEVER SIGNS FOR A PARTY ANSWERS FOR ITS BREAKFAST.",
    "TREASURE IS TREASURE ONLY ONCE IT HAS BEEN ENTERED ON FORM 7C.",
    "MONSTERS ARE NOT STAFF AND MAY NOT BE ASKED FOR A REFERENCE.",
    "A SWORD DRAWN IN ERROR IS TO BE PUT BACK IN THE SAME ORDER.",
    "THE WEATHER IS PROVIDED AS SEEN.",
    "HEADINGS ARE FOR CONVENIENCE AND DO NOT KNOW WHAT THEY MEAN.",
    "A PROMISE MADE AT ZERO HEALTH COUNTS DOUBLE.",
    "THE HOUSE IS NOT LIABLE FOR THE HOUSE.",
    "SILENCE IS CONSENT. SNORING IS SILENCE.",
    "THE PLAYER KEEPS ALL DREAMS THAT ARE NOT LISTED IN ANNEX C.",
    "ANNEX C HAS BEEN MISLAID AND REMAINS IN FORCE.",
    "LAMPS ARE TO BE LEFT AS ONE WOULD WISH TO FIND THEM.",
    "IN CASE OF DOUBT, THE DOUBT APPLIES.",
    "WHERE TWO CLAUSES DISAGREE, THE OLDER ONE IS TO BE HEARD FIRST.",
    "TIME SPENT READING THIS IS NOT REFUNDED.",
    "FALLING IS PERMITTED. LANDING IS A SEPARATE AGREEMENT.",
    "ONE CAT PER VISOR, AT THE CAT'S OWN RISK.",
    "WORDS IN THE SINGULAR INCLUDE THE PLURAL, IF IT COMES TO THAT.",
    "WE MAY CHANGE THESE TERMS AT ANY TIME, AND SO MAY THEY.",
    "WHOEVER WALKS OUT OF A FIGHT WALKS OUT OF CLAUSE 9 AS WELL.",
    "THIS SENTENCE HAS BEEN LEFT IN BY MISTAKE.",
];
const LINES: [Pair; 24] = [
    ["terms 1", "below 1"], ["terms 2", "below 2"], ["terms 3", "below 3"], ["terms 4", "below 4"], ["terms 5", "below 5"], ["terms 6", "below 6"], ["terms 7", "below 7"], ["terms 8", "below 8"],
    ["terms 9", "below 9"], ["terms 10", "below 10"], ["terms 11", "below 11"], ["terms 12", "below 12"], ["terms 13", "below 13"], ["terms 14", "below 14"], ["terms 15", "below 15"], ["terms 16", "below 16"],
    ["terms 17", "below 17"], ["terms 18", "below 18"], ["terms 19", "below 19"], ["terms 20", "below 20"], ["terms 21", "below 21"], ["terms 22", "below 22"], ["terms 23", "below 23"], ["terms 24", "below 24"],
];
/// The ten digits, the sign of a section, a full stop.
const DIGITS: [Pair; 12] = [
    ["digit 0", "below digit 0"], ["digit 1", "below digit 1"], ["digit 2", "below digit 2"], ["digit 3", "below digit 3"], ["digit 4", "below digit 4"], ["digit 5", "below digit 5"],
    ["digit 6", "below digit 6"], ["digit 7", "below digit 7"], ["digit 8", "below digit 8"], ["digit 9", "below digit 9"], ["section sign", "below section sign"], ["full stop", "below full stop"],
];

fn written(f: impl FnOnce(&mut Builder)) -> Mesh {
    let mut b = Builder::new();
    b.with(ink());
    f(&mut b);
    b.finish()
}

/// The strip: both sides of it, and dark towards the top, where it comes from.
fn strip() -> Mesh {
    let mut b = Builder::new();
    let (n, half) = (72, 1.22);
    for s in [1.0f32, -1.0] {
        let mut last: Option<[u32; 5]> = None;
        for i in 0..=n {
            let y = HIGH * i as f32 / n as f32;
            let slope = (hang(y + 0.05) - hang(y - 0.05)) / 0.1;
            let k = smoothstep(HIGH, HIGH * 0.42, y);
            let now = [-1.0f32, -0.94, 0.0, 0.94, 1.0].map(|x| {
                b.with(white().tint(k * if x.abs() > 0.99 { 0.80 } else { 1.0 }));
                b.vert(v(x * half, y, hang(y) - 0.001 * (1.0 - s)), v(0.0, -slope, 1.0).normalize(), Vec2::ZERO)
            });
            if let Some(p) = last {
                for j in 0..4 {
                    if s > 0.0 { b.quad_idx(p[j], p[j + 1], now[j + 1], now[j]) } else { b.quad_idx(p[j], now[j], now[j + 1], p[j + 1]) }
                }
            }
            last = Some(now);
        }
    }
    b.finish()
}

/// Paper folded into a ring of pleats, like the rosette on a deed. Every fold has a light and a dark side.
fn rosette(b: &mut Builder, r0: f32, r1: f32, n: usize, deep: (f32, f32), z: f32, k: f32) {
    let at = |i: usize, r: f32, d: f32| {
        let a = i as f32 / (2 * n) as f32 * TAU;
        let ridge = if i % 2 == 0 { 1.0 } else { -1.0 };
        v(a.sin() * r * if i % 2 == 0 { 1.0 } else { 0.965 }, a.cos() * r, z + ridge * d)
    };
    for i in 0..2 * n {
        b.with(white().tint(k * if i % 2 == 0 { 1.0 } else { 0.48 }));
        let (p, q, s, t) = (at(i, r0, deep.0), at(i + 1, r0, deep.0), at(i + 1, r1, deep.1), at(i, r1, deep.1));
        // Clockwise as one looks at it, so the corners go the other way round.
        b.quad(p, t, s, q);
        b.with(white().tint(k * 0.40));
        b.quad(p, q, s, t);
    }
}

/// One of the eight flaps that shut the gate, hinged at its foot: a triangle with a fold down its middle and
/// two more across. It points up.
fn flap() -> Mesh {
    let mut b = Builder::new();
    let (half, high) = (HOLE * (PI / 8.0).sin() - 0.012, HOLE * (PI / 8.0).cos() - 0.030);
    let side = |t: f32, s: f32| v(s * half * (1.0 - t), high * t, 0.0);
    let ridge = |t: f32| v(0.0, high * t, 0.10 * (t * PI).sin().max(0.0) + 0.05 * (1.0 - t));
    let cuts = [0.0f32, 0.34, 0.68, 1.0];
    for w in cuts.windows(2) {
        let (a, c) = (w[0], w[1]);
        for s in [-1.0f32, 1.0] {
            let q = [side(a, s), ridge(a), ridge(c), side(c, s)];
            for front in [true, false] {
                let shade = if s < 0.0 { 1.0 } else { 0.74 } * if (a * 3.0) as usize % 2 == 0 { 1.0 } else { 0.92 };
                b.with(white().tint(if front { shade } else { 0.86 * shade }));
                let mut p = q;
                if (s < 0.0) != front {
                    p.reverse();
                }
                let d = if front { Vec3::ZERO } else { Vec3::NEG_Z * 0.003 };
                if c == 1.0 {
                    let tri: Vec<Vec3> = p.iter().filter(|x| x.distance(side(1.0, s)) > 1e-4).copied().chain([side(1.0, s)]).collect();
                    // At the tip both edges meet.
                    let (x, y, z) = (tri[0], tri[1], tri[2]);
                    let up = (y - x).cross(z - x).z > 0.0;
                    if up == front { b.tri3(x + d, y + d, z + d) } else { b.tri3(x + d, z + d, y + d) }
                } else {
                    b.quad(p[0] + d, p[1] + d, p[2] + d, p[3] + d);
                }
            }
        }
    }
    b.finish()
}

/// The light behind the gate: white in the middle, cold round it, violet at the edge.
fn beyond() -> Mesh {
    let mut b = Builder::new();
    let rings = [(0.0f32, 0xffffffu32, 4.6f32), (0.55, 0xeafcff, 3.6), (1.25, 0x8fe6ff, 2.4), (1.9, 0x7f9dff, 1.7), (2.45, 0x7a50f0, 1.1)];
    let n = 40;
    for w in rings.windows(2) {
        for i in 0..n {
            let (a, c) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            let mut put = |r: (f32, u32, f32), a: f32| {
                b.with(Mat::glow(r.1, r.2));
                b.vert(v(a.cos() * r.0, a.sin() * r.0, 0.0), Vec3::Z, Vec2::ZERO)
            };
            let q = [put(w[0], a), put(w[1], a), put(w[1], c), put(w[0], c)];
            b.quad_idx(q[0], q[1], q[2], q[3]);
        }
    }
    b.finish()
}

/// The crack: far away, higher than a house, no wider than a hand looks from here.
fn crack() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(9);
    let tint = |t: f32| [0x7fe6ff, 0x86d4ff, 0x93b4ff, 0xa88cff].windows(2).map(|w| hex(w[0]).lerp(hex(w[1]), (t * 3.0).fract())).nth(((t * 3.0) as usize).min(2)).unwrap_or(hex(0xa88cff));
    let line = |b: &mut Builder, pts: &[Vec2], wide: &dyn Fn(f32) -> f32, z: f32, core: f32, glow: f32, base: f32| {
        let n = pts.len() - 1;
        let mut last: Option<[u32; 2]> = None;
        for (i, p) in pts.iter().enumerate() {
            let t = i as f32 / n as f32;
            let w = wide(t);
            b.with(Mat { color: tint(((p.y - base) / 30.0).clamp(0.0, 0.999)).lerp(Vec3::ONE, core), ..Mat::glow(0xffffff, glow) });
            let now = [-1.0f32, 1.0].map(|s| b.vert(v(p.x + s * w, p.y, z), Vec3::Z, Vec2::ZERO));
            if let Some(q) = last {
                b.quad_idx(q[0], q[1], now[1], now[0]);
            }
            last = Some(now);
        }
    };
    let mut x = 0.0;
    let spine: Vec<Vec2> = (0..=26).map(|i| { x += r.s() * 0.62 - x * 0.10; w2(x * if i == 0 { 0.4 } else { 1.0 }, i as f32 * 1.15) }).collect();
    line(&mut b, &spine, &|t| 0.05 + 0.24 * (1.0 - t).powf(0.7) * (0.75 + 0.25 * (t * 31.0).sin()), 0.0, 0.0, 2.6, 0.0);
    line(&mut b, &spine, &|t| 0.015 + 0.10 * (1.0 - t).powf(0.7), 0.05, 0.85, 7.0, 0.0);
    for (i, side, n) in [(4usize, 1.0f32, 5usize), (7, -1.0, 7), (11, 1.0, 6), (15, -1.0, 5), (18, 1.0, 4)] {
        let mut p = spine[i];
        let twig: Vec<Vec2> = (0..=n).map(|k| { let q = p; p += w2(side * r.range(0.35, 0.95), r.range(0.15, 0.95)); if k == 0 { spine[i] } else { q } }).collect();
        line(&mut b, &twig, &|t| 0.055 * (1.0 - t) + 0.006, 0.02, 0.35, 3.0, 0.0);
    }
    b.finish()
}

// ---------------------------------------------------------------- Building

fn both(p: &mut Placer, name: Pair, m: Mesh) {
    let under = flipped(&m);
    for (n, m) in [(name[0], m), (name[1], under)] {
        // Light goes through all of it: the only shadow in this room is somebody's.
        let id = p.shell(n, m, 900.0);
        p.w.moving.insert(n, id);
    }
}

pub(crate) fn build(p: &mut Placer) {
    for (k, name) in SHEETS.into_iter().enumerate() {
        both(p, name, paper(A.0, A.1, k as f32 * 1.7 + 0.4, &|b| form(b, k)));
    }
    // Pages from the rest of it: a letter, a table, a column of figures, and one that is almost empty.
    for (k, name) in LEAVES.into_iter().enumerate() {
        let (wide, high) = [(1.48f32, 2.10f32), (2.10, 1.48), (1.05, 1.48), (2.10, 2.97)][k];
        let m = paper(wide, high, 11.0 + k as f32 * 2.3, &|b| {
            let mut r = Rng::new(200 + k as u64);
            let (l, t) = (-wide * 0.5 + 0.13, high * 0.5 - 0.16);
            match k {
                0 => {
                    pen::small_print(b, &mut r, w2(l, t), 0.5, 2, 0.075, 0.040);
                    pen::small_print(b, &mut r, w2(l, t - 0.28), wide - 0.26, 19, 0.072, 0.026);
                }
                1 => {
                    for i in 0..=8 {
                        lines(b, &[(l, t - i as f32 * 0.145), (-l, t - i as f32 * 0.145)], 0.0045);
                    }
                    for i in 0..=5 {
                        let x = l + (wide - 0.26) * i as f32 / 5.0;
                        lines(b, &[(x, t), (x, t - 1.16)], 0.0045);
                        for j in 0..8 {
                            if i < 5 && r.chance(0.8) {
                                let long = r.range(0.10, 0.28);
                                pen::small_print(b, &mut r, w2(x + 0.035, t - 0.055 - j as f32 * 0.145), long, 1, 0.1, 0.030);
                            }
                        }
                    }
                }
                2 => {
                    for i in 0..15 {
                        let long = r.range(0.12, 0.30);
                        pen::small_print(b, &mut r, w2(l, t - i as f32 * 0.078), 0.36, 1, 0.1, 0.026);
                        pen::small_print(b, &mut r, w2(-l - long, t - i as f32 * 0.078), long, 1, 0.1, 0.026);
                    }
                }
                _ => {
                    pen::write(b, "SEE OVER", 0.13, 0.15);
                    lines(b, &[(l, -t), (l + 0.8, -t)], 0.006);
                }
            }
        });
        both(p, name, m);
    }
    both(p, STRIP, strip());
    for (k, name) in LINES.into_iter().enumerate() {
        both(p, name, written(|b| pen::line(b, TEXT[k], w2(-0.93, 0.0), 0.0345, 0.15)));
    }
    for (k, name) in DIGITS.into_iter().enumerate() {
        let sign = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "§", "."][k];
        both(p, name, written(|b| pen::line(b, sign, Vec2::ZERO, 0.078, 0.17)));
    }
    both(p, BOX, written(|b| {
        frame(b, w2(-0.865, 0.052), w2(0.066, 0.066), 0.0075);
        pen::line(b, "I HAVE ACTUALLY READ THIS.", w2(-0.74, 0.018), 0.068, 0.16);
        pen::bar(b, w2(-0.93, -0.110), w2(0.93, -0.110), 0.003);
    }));
    both(p, TICK, written(|b| {
        b.with(Mat::hex(RED, layer::NONE, 0.9));
        lines(b, &[(-0.915, 0.060), (-0.875, 0.008), (-0.780, 0.165)], 0.0125);
    }));

    // ---- The gate: a rosette, and in it eight flaps with a light behind them.
    let mut b = Builder::new();
    rosette(&mut b, HOLE * 1.02, 4.05, 40, (0.03, 0.20), -0.16, 0.86);
    rosette(&mut b, HOLE * 0.985, 3.15, 40, (0.03, 0.13), 0.0, 1.0);
    both(p, FRAME, b.finish());
    both(p, FLAP, flap());
    both(p, LIGHT, beyond());

    // ---- The crack, which was there before any of this.
    let m = crack();
    let under = flipped(&m);
    for (name, m) in [("ante crack", m), ("below crack", under)] {
        let id = p.shell(name, m, 900.0);
        p.lib.place(id, Inst::new(AT + v(6.2, 0.0, -52.0), -0.10, 1.0));
    }

    // ---- One can walk about, but not for ever.
    for i in 0..24 {
        let a = i as f32 / 24.0 * TAU;
        p.wall(xz(AT + out(a) * 18.0), w2(2.6, 0.5), a, -1.0, 1.15);
    }
    for s in [-1.0f32, 1.0] {
        p.wall(xz(AT + GATE + Vec3::X * s * 3.0), w2(1.0, 0.25), 0.0, -1.0, 1.15);
    }

    // ---- Where things happen.
    let mut spot = |name: &'static str, at: Vec3, look: Vec3| {
        p.w.spots.insert(name, Spot { pos: AT + at, yaw: dir_yaw(look - at) });
    };
    let to = Quat::from_rotation_y(TERMS.1) * Vec3::Z;
    spot("ante you", Vec3::ZERO, out(STEP));
    spot("ante shadow", Vec3::ZERO, out(STEP));
    spot("ante terms", TERMS.0 + to * 3.2, TERMS.0);
    spot("ante gate", v(0.0, 0.0, GATE.z + 0.8), v(0.0, 0.0, -50.0));
    spot("ante eye", view(0.0).pos - AT, Vec3::ZERO);
    for (k, name) in ["ante cam 1", "ante cam 2", "ante cam 3", "ante cam 4", "ante cam 5"].into_iter().enumerate() {
        spot(name, view(k as f32 + 1.0).pos - AT, Vec3::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Joint, Library};
    use crate::sets::Zone;

    #[test]
    fn it_is_built_twice_and_weighs_little() {
        let mut lib = Library::default();
        let w = World::only(Zone::Ante, &mut lib);
        let mut list = DrawList::default();
        let mut w = w;
        for (knob, x) in [("terms", 1.0), ("tick", 1.0), ("gate", 0.5), ("light", 2.5)] {
            w.knobs.insert(knob, x);
            draw(&w, view(5.0).pos - AT, &Air::default(), &mut list);
        }
        assert!(list.props.iter().all(|p| p.1.pos.iter().chain(&p.1.rot).all(|x| x.is_finite())));
        let mut list = DrawList::default();
        w.knobs.extend([("terms", 0.7), ("gate", 0.3)]);
        draw(&w, view(0.0).pos - AT, &Air::default(), &mut list);
        let tris: usize = list.props.iter().map(|p| lib.models[p.0 as usize].lods[0].0.solid.tris()).sum();
        println!("{} things, {tris} triangles, {} lights", list.props.len(), list.lights.len());
        assert!(tris < 700_000);
        for name in ["ante you", "ante terms", "ante gate"] {
            let p = w.spot(name).pos;
            assert!((w.push_out(p, 0.3) - p).length() < 0.02, "{name} is inside something");
        }
    }

    /// At every step the figure stands free; halfway to the next one a sheet is before the lens.
    #[test]
    fn a_sheet_passes_between_two_steps() {
        for k in 0..5 {
            for (step, covered) in [(k as f32, false), (k as f32 + 0.5, true), (k as f32 + 1.0, false)] {
                let c = view(step);
                let eye = c.pos - AT;
                for y in [0.3f32, 1.0, 1.6] {
                    let to = v(0.0, y, 0.0);
                    let hit = (0..5).any(|i| {
                        let s = sheet(i, eye, 3.0);
                        let (a, b) = (s.rot.inverse() * (eye - s.pos), s.rot.inverse() * (to - s.pos));
                        let t = a.z / (a.z - b.z);
                        let p = a.lerp(b, t);
                        (0.0..1.0).contains(&t) && p.x.abs() < A.0 * 0.5 * s.size && p.y.abs() < A.1 * 0.5 * s.size
                    });
                    assert_eq!(hit, covered, "step {step} at {y} m");
                }
                assert_eq!(passing(eye) > 0.9, covered && round(eye).1 < 4.6, "step {step}");
            }
        }
    }

    #[test]
    fn whoever_is_below_stands_on_the_same_soles() {
        let mut list = DrawList::default();
        let at = AT + v(0.4, 0.0, -0.3);
        let j: Joint = [[1.0, 0.0, 0.0, at.x + 0.2], [0.0, 1.0, 0.0, 1.7], [0.0, 0.0, 1.0, at.z]];
        list.joints.push(j);
        below(&mut list, 0, 0, at, 0.0);
        let j = list.joints[0];
        assert!((j[1][3] + 1.7).abs() < 1e-3 && (j[0][3] - (at.x - 0.2)).abs() < 1e-3 && (j[2][3] - at.z).abs() < 1e-3, "{j:?}");
        assert!((j[1][1] + 1.0).abs() < 1e-5 && (j[2][2] - 1.0).abs() < 1e-5);
    }
}
