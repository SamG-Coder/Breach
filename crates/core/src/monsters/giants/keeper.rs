//! The Toll Keeper. Asleep he is a tollhouse of honey-coloured stone with a slate roof, a door, a
//! hatch for coachmen and a striped barrier across the road. Awake the same things are somebody:
//! the roof a hat, two windows the eyes, geraniums the cheeks, ivy the moustache, the hatch the
//! mouth, the doorstep his toes, the barrier an arm of eight metres. Behind the door hangs the bell.
//!
//! Everything is modelled in metres and standing up, facing -Z; `UP` is how far the walls are then
//! off the ground.

use super::shapes::*;
use super::*;
use crate::mesh::*;
use crate::rig::{L, R};

/// How many times as big as a person the skeleton is drawn. It also says how fat the ink may get.
pub(super) const S: f32 = 3.0;
const UP: f32 = 1.15;
/// Half the width and half the depth of the house.
const W: f32 = 1.70;
const D: f32 = 1.30;
/// Half the width of the doorway, and the height at which its arch begins.
const DOOR: f32 = 0.74;
const SPRING: f32 = 1.04;
pub(super) const ANKLE: f32 = 0.34;
const LEG_LEN: f32 = 0.98;
const ARM_LEN: f32 = 1.93;
/// Asleep, the house stands this far behind its own doorstep, which is where he stands when he gets up.
const BACK: f32 = 1.02;
/// Where the barrier turns, and how far out on it one holds on.
const PIVOT: Vec3 = Vec3::new(1.96, 1.79, -0.55);
const LONG: f32 = 8.0;
const GRIP: f32 = 3.55;
/// How far below the middle of the barrier the handle hangs.
const HANDLE: f32 = 0.42;

const BASE: u8 = bone::COUNT as u8;
const BAR: u8 = BASE;
const BELL: u8 = BASE + 1;
const CLAPPER: u8 = BASE + 2;
const ROPE: u8 = BASE + 3;
const HATCH: u8 = BASE + 6;
const BROW: [u8; 2] = [BASE + 7, BASE + 8];
const PUPIL: [u8; 2] = [BASE + 9, BASE + 10];
/// Leaves of the doors: front left and right, back left and right.
const LEAF: u8 = BASE + 11;
const HAT: u8 = BASE + 15;
const TILE: u8 = BASE + 16;
const NEST: u8 = BASE + 17;
const BIRD: u8 = BASE + 18;
const LAMP: u8 = BASE + 19;
const BOARD: u8 = BASE + 20;
pub(super) const JOINTS: usize = 21;

/// His own numbers in [`Stand::more`].
mod n {
    use super::super::more::OWN;
    /// Where the barrier points: 0 is straight ahead, positive to his left; up; and over.
    pub const YAW: usize = OWN;
    pub const PITCH: usize = OWN + 1;
    pub const ROLL: usize = OWN + 2;
    /// 0 shut, 1 as wide as the hatch goes.
    pub const MOUTH: usize = OWN + 3;
    /// Both brows, below 0 angry, above it worried; how far they are raised, in metres; and by how much the left one more.
    pub const BROWS: usize = OWN + 4;
    pub const RAISED: usize = OWN + 5;
    pub const ODD: usize = OWN + 6;
    /// Where he looks without turning his head, -1 to 1: to his right, and up.
    pub const LOOK_X: usize = OWN + 7;
    pub const LOOK_Y: usize = OWN + 8;
    pub const DOORS: usize = OWN + 9;
    /// The hat: lifted in metres, tipped back, and askew to his left.
    pub const HAT: usize = OWN + 10;
    pub const TIPPED: usize = OWN + 11;
    pub const ASKEW: usize = OWN + 12;
    /// The loose tile: 0 in its place, 1 at the edge, 2 in his left hand.
    pub const TILE: usize = OWN + 13;
    /// The nest: 0 on the roof, 1 in his left hand.
    pub const NEST: usize = OWN + 14;
}

const HONEY: [u32; 7] = [0xdcb679, 0xd1a866, 0xe5c88f, 0xc79a5a, 0xd8b17c, 0xcaa36b, 0xe0bd84];
const RUBBLE: [u32; 5] = [0xb99a69, 0xc6a87b, 0xa98a5d, 0xb5a17e, 0x9f865c];
const DRESSED: [u32; 3] = [0xecd9ae, 0xe2ca99, 0xf0e0bc];
const STEP: [u32; 3] = [0xcdc2ab, 0xc0b49c, 0xd6ccb6];
const SLATE: [u32; 6] = [0x5b6883, 0x6a7790, 0x525e78, 0x727e96, 0x636d89, 0x5f6b80];
const VIOLET: [u32; 3] = [0x786d90, 0x6d6386, 0x82779a];
const EARTH: [u32; 3] = [0x5b4330, 0x4c3727, 0x6a5039];
const IVY: [u32; 5] = [0x4f7a3a, 0x64913f, 0x3d6437, 0x588544, 0x7aa24a];
const OAK: u32 = 0x74502f;
const DARK_OAK: u32 = 0x4e3522;
const GREEN: u32 = 0x2f665a;
const RED: u32 = 0xd23a27;
const CREAM: u32 = 0xf4ead2;
const INK: u32 = 0x29252f;
const IRON: u32 = 0x454750;
const BRASS: u32 = 0xe0ac4c;
const BRONZE: u32 = 0xd98f36;
const COPPER: u32 = 0x6cab97;
const TERRACOTTA: u32 = 0xbb5a3a;

fn iron() -> Mat {
    metal(IRON, 0.55)
}
fn brass() -> Mat {
    metal(BRASS, 0.32)
}

/// The skeleton, standing, both arms hanging down.
fn rest() -> [Vec3; bone::COUNT] {
    use bone::*;
    let mut p = [Vec3::ZERO; COUNT];
    let mut set = |b: u8, x: f32, y: f32, z: f32| p[b as usize] = v(x, y, z);
    set(HIPS, 0.0, 1.30, 0.0);
    set(SPINE, 0.0, 0.44 + UP, 0.0);
    set(CHEST, 0.0, 0.90 + UP, 0.0);
    set(NECK, 0.0, 1.98 + UP, 0.0);
    set(HEAD, 0.0, 2.08 + UP, 0.0);
    set(MOUTH, 0.0, 2.32 + UP, -D);
    set(LIDS, 0.0, EYE.1 + UP, -D);
    for s in [L, R] {
        let x = SIDE[s];
        set(CLAV[s], x * 0.5, 3.72, [-0.05, -0.45][s]);
        set(ARM[s], x * 1.96, 3.72, [-0.05, -0.55][s]);
        set(FORE[s], x * 1.96, [2.62, 2.74][s], [-0.05, -0.55][s]);
        set(HAND[s], x * 1.96, [1.55, 1.79][s], [-0.05, -0.55][s]);
        set(THIGH[s], x * 1.15, 1.32, 0.05);
        set(SHIN[s], x * 1.15, 0.80, 0.05);
        set(FOOT[s], x * 1.15, ANKLE, 0.05);
        set(TOE[s], x * 1.15, 0.09, -0.38);
    }
    p
}

const YOKE: Vec3 = Vec3::new(0.0, 1.62 + UP, 0.0);
const TONGUE: Vec3 = Vec3::new(0.0, 1.36 + UP, 0.0);
const ROPE_END: Vec3 = Vec3::new(0.0, 0.66 + UP, 0.0);
/// Length of each of the three pieces of the rope.
const LINK: f32 = 0.40;
/// The windows: middle, half the width, lower and upper edge. The hatch lies on the keystone, well
/// below them, or it would be a house and not a face.
const EYE_X: f32 = 0.99;
const EYE_W: f32 = 0.285;
const EYE: (f32, f32) = (2.545, 3.055);
const HATCH_Y: (f32, f32) = (2.135, 2.505);
const HATCH_W: f32 = 0.52;
/// Where the walls end, and the hat begins.
const WALL: f32 = 3.24;
const LANTERN: Vec3 = Vec3::new(-W - 0.40, 2.50 + UP, -D + 0.10);
const NEST_AT: Vec3 = Vec3::new(-1.74, 3.36 + UP, -1.40);
const HAT_AT: Vec3 = Vec3::new(0.0, WALL - 0.02 + UP, 0.55);
const PALM: Vec3 = Vec3::new(-1.68, 1.14, -0.05);

/// Where everything hinges that no person has, and on what it hangs.
fn hinges() -> [(u8, Vec3); JOINTS] {
    use bone::*;
    let tile = tile_at();
    let mut h = [(CHEST, Vec3::ZERO); JOINTS];
    let mut set = |j: u8, on: u8, at: Vec3| h[(j - BASE) as usize] = (on, at);
    set(BAR, HAND[R], PIVOT);
    set(BELL, CHEST, YOKE);
    set(CLAPPER, CHEST, TONGUE);
    for i in 0..3 {
        set(ROPE + i, CHEST, ROPE_END - Vec3::Y * LINK * i as f32);
    }
    set(HATCH, HEAD, v(0.0, HATCH_Y.1 - 0.005 + UP, -D - 0.02));
    for s in [L, R] {
        set(BROW[s], HEAD, v(SIDE[s] * EYE_X, 3.125 + UP, -D - 0.05));
        set(PUPIL[s], HEAD, v(SIDE[s] * EYE_X, 2.79 + UP, -D + 0.07));
        set(LEAF + s as u8, CHEST, v(SIDE[s] * 0.73, UP, -D + 0.12));
        set(LEAF + 2 + s as u8, CHEST, v(SIDE[s] * 0.73, UP, D - 0.12));
    }
    set(HAT, HEAD, HAT_AT);
    set(TILE, HEAD, tile);
    set(NEST, HEAD, NEST_AT);
    set(BIRD, HEAD, NEST_AT + v(0.0, 0.10, 0.0));
    set(LAMP, HEAD, LANTERN);
    set(BOARD, CHEST, v(-1.33, 1.85 + UP, -D - 0.09));
    h
}

/// Slow, but it swings for a while: a peal takes it to about forty degrees.
const BELL_LEN: f32 = 0.55;
pub(super) const PEAL: f32 = 3.1;

/// Puts everything in its place that hangs on the skeleton, and lets time pass for what swings.
pub(super) fn bones(st: &Stand, world: &Mat4, hung: &mut Hung, dt: f32, out: &mut Vec<Mat4>) {
    use bone::*;
    let h = hinges();
    let at = |j: u8| h[(j - BASE) as usize].1 / S;
    let x = &st.more;
    let (chest, head) = (out[CHEST as usize], out[HEAD as usize]);
    let (left, right) = (out[HAND[L] as usize], out[HAND[R] as usize]);
    let hinge = |on: &Mat4, at: Vec3, q: Quat| *on * Mat4::from_rotation_translation(q, at) * Mat4::from_translation(-at);

    let pivot = right.transform_point3(at(BAR));
    let aim = Quat::from_rotation_y(x[n::YAW]) * Quat::from_rotation_x(x[n::PITCH]) * Quat::from_rotation_z(x[n::ROLL]);
    out.push(Mat4::from_rotation_translation(aim, pivot) * Mat4::from_translation(-at(BAR)));

    // The bell hangs in its own weight, and its clapper in his, until one finds the other.
    let up = chest.transform_vector3(Vec3::Y);
    let lean = (-up.z).atan2(up.y);
    let [bell, tongue, board] = &mut hung.swings;
    bell.step(-lean, BELL_LEN, 0.28, dt);
    bell.a = bell.a.clamp(-1.05, 1.05);
    tongue.step(bell.a - lean, 0.40, 0.8, dt);
    // What the bell does the tongue does not know yet.
    tongue.a -= bell.w * dt * 0.8;
    if tongue.a.abs() > 0.34 {
        tongue.a = 0.34 * tongue.a.signum();
        tongue.w = -0.35 * tongue.w;
    }
    // When the doors open it comes forward, as a cuckoo does.
    let ahead = Mat4::from_translation(Vec3::NEG_Z * 0.46 * smoothstep(0.55, 1.0, x[n::DOORS]) / S);
    out.push(hinge(&(chest * ahead), at(BELL), Quat::from_rotation_x(bell.a)));
    let on = out[BELL as usize];
    out.push(hinge(&on, at(CLAPPER), Quat::from_rotation_x(tongue.a)));

    // Whatever hangs on a string falls down in the world, not in his chest.
    let (scale, rot, _) = world.to_scale_rotation_translation();
    let size = scale.x / S;
    let back = rot.inverse();
    let mut top = out[CLAPPER as usize].transform_point3(at(ROPE));
    for i in 0..3usize {
        let d = back * hung.bobs[i].step(world.transform_point3(top), LINK * size, Vec3::ZERO, 1.6, dt);
        out.push(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::NEG_Y, d), top) * Mat4::from_translation(-at(ROPE + i as u8)));
        top += d * LINK / S;
    }

    out.push(hinge(&head, at(HATCH), Quat::from_rotation_x(1.38 * x[n::MOUTH].clamp(-0.02, 1.1))));
    for s in [L, R] {
        let odd = if s == L { x[n::ODD] } else { 0.0 };
        let q = Quat::from_rotation_z(-SIDE[s] * x[n::BROWS]);
        out.push(head * Mat4::from_translation(Vec3::Y * (x[n::RAISED] + odd) / S) * head.inverse() * hinge(&head, at(BROW[s]), q));
    }
    for s in [L, R] {
        let look = v(x[n::LOOK_X].clamp(-1.0, 1.0) * 0.125, x[n::LOOK_Y].clamp(-1.0, 1.0) * 0.10, 0.0) / S;
        out.push(hinge(&head, at(PUPIL[s]), Quat::IDENTITY) * Mat4::from_translation(look));
    }
    for (i, way) in [1.0f32, -1.0].into_iter().enumerate() {
        for s in [L, R] {
            out.push(hinge(&chest, at(LEAF + (i * 2 + s) as u8), Quat::from_rotation_y(SIDE[s] * way * 1.60 * x[n::DOORS])));
        }
    }
    let hat = hinge(&head, at(HAT), Quat::from_rotation_x(x[n::TIPPED]) * Quat::from_rotation_z(x[n::ASKEW])) * Mat4::from_translation(Vec3::Y * x[n::HAT] / S);
    out.push(hat);

    // From one place into another, by the shortest way.
    let carry = |a: Mat4, b: Mat4, c: Vec3, k: f32| {
        let (qa, qb) = (Quat::from_mat4(&a), Quat::from_mat4(&b));
        Mat4::from_rotation_translation(qa.slerp(qb, k), a.transform_point3(c).lerp(b.transform_point3(c), k)) * Mat4::from_translation(-c)
    };
    let palm = |c: Vec3, q: Quat| left * Mat4::from_rotation_translation(q, PALM / S) * Mat4::from_translation(-c);
    let k = x[n::TILE].clamp(0.0, 2.0);
    let slip = hat * Mat4::from_translation(v(0.0, -0.20, -0.42) * k.min(1.0) / S);
    let c = at(TILE);
    out.push(if k <= 1.0 { slip } else { carry(slip, palm(c, Quat::from_rotation_arc(roof_normal(0, TILE_X, 0.09), Vec3::X)), c, k - 1.0) });
    let c = at(NEST);
    let nest = if x[n::NEST] <= 0.0 { hat } else { carry(hat, palm(c - Vec3::Y * 0.05 / S, Quat::from_rotation_arc(Vec3::Y, Vec3::X)), c, x[n::NEST].min(1.0)) };
    out.push(nest);
    // The bird has opinions, but it does not leave.
    let t = hung.time;
    let hop = smoothstep(0.93, 0.96, (t * 0.31).fract()) * smoothstep(1.0, 0.97, (t * 0.31).fract());
    let turned = (hash01((t * 0.9) as i32, 5, 77) - 0.5) * 1.8;
    out.push(nest * Mat4::from_translation(Vec3::Y * hop * 0.05 / S) * hinge(&Mat4::IDENTITY, at(BIRD), Quat::from_rotation_y(turned)));

    let hook = head.transform_point3(at(LAMP));
    let d = back * hung.bobs[3].step(world.transform_point3(hook), 0.34 * size, Vec3::ZERO, 1.1, dt);
    let q0 = Quat::from_mat4(&head);
    out.push(Mat4::from_rotation_translation(Quat::from_rotation_arc((q0 * Vec3::NEG_Y).normalize(), d) * q0, hook) * Mat4::from_translation(-at(LAMP)));
    board.step(-lean, 0.6, 2.2, dt);
    board.a = board.a.max(0.0);
    out.push(hinge(&chest, at(BOARD), Quat::from_rotation_x(board.a)));
}

/// Pupils first, then as much of a turn as a house can manage.
pub(super) fn watch(st: &mut Stand, gaze: Vec2, want: Vec2) {
    let awake = 1.0 - st.more[DARK].clamp(0.0, 1.0);
    let k = awake * (1.0 - st.pose.lids).clamp(0.0, 1.0).sqrt();
    st.pose.head.y += gaze.x.clamp(-0.8, 0.8) * 0.38 * k;
    st.pose.head.x -= gaze.y.clamp(-0.7, 0.4) * 0.30 * k;
    // His left is where a positive turn goes, and to look there the crosses go to -X.
    st.more[n::LOOK_X] -= (want.x * 2.2 - gaze.x * 0.8).clamp(-1.0, 1.0) * k;
    st.more[n::LOOK_Y] += (want.y * 2.2 - gaze.y * 0.6).clamp(-1.0, 1.0) * k;
}

pub(super) fn place(p: Place) -> (u8, Vec3) {
    use bone::*;
    match p {
        Place::Bell | Place::Under => (BELL, YOKE - Vec3::Y * 0.55),
        Place::Mouth => (HEAD, v(0.0, 2.32 + UP, -D - 0.15)),
        Place::Pivot | Place::Palm(1) => (BAR, PIVOT),
        Place::Tip => (BAR, PIVOT + v(0.0, 0.0, -LONG)),
        Place::Grip => (BAR, PIVOT + v(0.0, -HANDLE, -GRIP)),
        Place::Weight => (BAR, PIVOT + v(0.0, -0.08, 1.12)),
        Place::Chimney => (HAT, v(0.92, 5.14 + UP, 0.50)),
        Place::Tile => (TILE, tile_at()),
        Place::Nest => (NEST, NEST_AT),
        Place::Palm(_) => (HAND[L], PALM),
        _ => (CHEST, v(0.0, 0.9 + UP, -D)),
    }
}
/// Left and right hand, feet, straight up, ahead, and what glints: see [`Hold`].
pub(super) fn grips() -> [(u8, Vec3); 6] {
    let c = PIVOT + v(0.0, -HANDLE, -GRIP);
    [v(0.17, 0.0, 0.0), v(-0.17, 0.0, 0.0), v(0.0, -1.95, 0.0), v(0.0, -0.95, 0.0), v(0.0, -1.95, 1.0), Vec3::ZERO].map(|o| (BAR, c + o))
}
/// The lamplight behind the windows, as it falls on his own front.
pub(super) fn light() -> ((u8, Vec3), f32, Vec3) {
    ((bone::HEAD, v(0.0, 1.95 + UP, -D - 1.1)), 8.0, Vec3::new(1.0, 0.56, 0.20) * 2.6)
}

// ---------------------------------------------------------------- The house

/// Half of the brim and of the ridge, and how high above the ground both lie while he sleeps.
const EAVES: (f32, f32) = (2.14, 1.74);
const RIDGE: f32 = 0.40;
const BRIM: f32 = 3.14;
const RISE: f32 = 1.40;

/// A point on the roof. `side`: front, his right, back, his left; `x` metres to the right along the
/// eaves for whoever looks at that side; `s` 0 at the brim and 1 at the top; `off` away from it.
fn roof(side: usize, x: f32, s: f32, off: f32) -> Vec3 {
    let bare = |x: f32, s: f32| {
        let (half, deep) = if side.is_multiple_of(2) { (lerp(EAVES.0, RIDGE, s), EAVES.1 * (1.0 - s)) } else { (EAVES.1 * (1.0 - s), lerp(EAVES.0, RIDGE, s)) };
        let u = (x / half.max(0.01)).abs().min(1.1);
        // Hollow, with the corners kicked up, and by now it leans.
        let t = 0.52 * s + 0.48 * s * s;
        let p = turn([PI, PI * 0.5, 0.0, -PI * 0.5][side]) * v(x, BRIM + RISE * t + 0.17 * u.powi(3) * (1.0 - s) * (1.0 - s), deep);
        p + v(-0.17 * t * t - 0.03 * t, UP - 0.035 * (p.x * 1.1 + 0.6).cos() * (1.0 - s), 0.11 * t * t)
    };
    if off == 0.0 {
        return bare(x, s);
    }
    let e = 0.02;
    let n = (bare(x + e, s) - bare(x - e, s)).cross(bare(x, (s + e).min(1.0)) - bare(x, s - e)).normalize_or(Vec3::Y);
    bare(x, s) + n * off
}
fn roof_normal(side: usize, x: f32, s: f32) -> Vec3 {
    (roof(side, x, s, 1.0) - roof(side, x, s, 0.0)).normalize()
}
fn roof_half(side: usize, s: f32) -> f32 {
    if side.is_multiple_of(2) { lerp(EAVES.0, RIDGE, s) } else { EAVES.1 * (1.0 - s) }
}
/// The loose tile lies in the lowest row in front, near the corner on his left.
const TILE_X: f32 = 1.50;
fn tile_at() -> Vec3 {
    roof(0, TILE_X, 0.09, 0.06)
}

pub(super) fn body() -> Body {
    let mut b = rigged(S, rest(), hinges().to_vec());
    let mut g = Rng::new(1842);
    let mut fine = vec![];
    for (joint, m, pen) in parts(&mut g) {
        fine.push((b.mesh.verts.len(), pen));
        b.mesh.append(m.finish().rigid(joint));
    }
    for x in &mut b.mesh.verts {
        x.v.pos = (Vec3::from(x.v.pos) / S).into();
    }
    b.mesh.ink();
    for (from, pen) in fine {
        b.mesh.pen(from, pen);
    }
    b
}

/// Every piece of him, the joint it hangs on, and how thick the pen draws it.
fn parts(g: &mut Rng) -> Vec<(u8, Builder, f32)> {
    use bone::*;
    let mut out = vec![(HIPS, plinth(g), 1.0), (CHEST, walls(g), 0.75), (HEAD, face(g), 0.8), (HAT, hat(g), 0.8), (HAT, trim(), 1.0)];
    let mut one = |j: u8, pen: f32, f: &mut dyn FnMut(&mut Builder)| {
        let mut b = Builder::new();
        f(&mut b);
        out.push((j, b, pen));
    };
    one(HEAD, 0.0, &mut |b| lettering(b));
    one(HEAD, 0.35, &mut |b| greenery(b, g));
    one(LIDS, 0.6, &mut |b| blinds(b));
    one(BELL, 1.0, &mut |b| bell(b));
    one(CLAPPER, 1.0, &mut |b| {
        b.with(metal(0x5a4a40, 0.5)).cylinder(TONGUE, TONGUE - Vec3::Y * 0.52, 0.030, 0.038, 8, false);
        b.at(TONGUE - Vec3::Y * 0.56, Quat::IDENTITY);
        b.lathe(&rounded(&[(0.0, -0.14), (0.05, -0.13), (0.055, -0.08), (0.105, -0.03), (0.11, 0.03), (0.06, 0.09), (0.0, 0.10)], 14), 12, false);
        b.pop();
    });
    for i in 0..3u8 {
        one(ROPE + i, 0.8, &mut |b| rope(b, i));
    }
    one(HATCH, 1.0, &mut |b| hatch(b));
    one(HATCH, 0.0, &mut |b| {
        b.at(v(0.0, UP, -D), turn(PI));
        b.with(paint(CREAM));
        centred(b, "TOLL", v(0.0, HATCH_Y.0 + 0.083, 0.078), 0.205, 0.038);
        b.pop();
    });
    for s in [L, R] {
        one(BROW[s], 1.0, &mut |b| {
            let x = SIDE[s];
            chunk(b, v(x * EYE_X, 3.125 + UP, -D - 0.105), v(0.41, 0.092, 0.140), roll(-x * 0.03), 60 + s as u64, &|n| paint(0xf1eadb).tint(if n.y < -0.5 { 0.80 } else { 1.0 }));
            b.with(iron());
            for e in [-0.28f32, 0.28] {
                b.cube(v(x * EYE_X + e, 3.125 + UP, -D - 0.105), v(0.018, 0.098, 0.146), 0.006);
            }
        });
        one(PUPIL[s], 0.0, &mut |b| {
            b.at(v(SIDE[s] * EYE_X, 2.79 + UP, -D + 0.07), turn(PI));
            b.with(paint(0x6b3f24));
            plate(b, &rect(-0.44, -0.014, 0.44, 0.014), 0.0, 0.02, 0.0);
            plate(b, &rect(-0.014, -0.44, 0.014, 0.44), 0.0, 0.02, 0.0);
            coin(b, v(0.0, 0.0, 0.006), 0.152, 0.02, 20);
            b.with(paint(INK));
            coin(b, v(0.0, 0.0, 0.014), 0.128, 0.02, 20);
            b.with(glow(0xfff3d0, 2.4));
            coin(b, v(0.046, 0.052, 0.018), 0.036, 0.004, 10);
            coin(b, v(-0.050, -0.048, 0.018), 0.016, 0.004, 8);
            b.pop();
        });
        one(LEAF + s as u8, 0.9, &mut |b| leaf_of_door(b, s, true));
        one(LEAF + 2 + s as u8, 0.9, &mut |b| leaf_of_door(b, s, false));
    }
    one(TILE, 1.0, &mut |b| {
        let at = |x: f32, s: f32, o: f32| roof(0, TILE_X + x, s, o);
        b.with(paint(TERRACOTTA).tint(1.15));
        slab(b, &[at(-0.17, -0.02, 0.085), at(0.17, -0.02, 0.085), at(0.17, 0.17, 0.035), at(-0.17, 0.17, 0.035)], roof_normal(0, TILE_X, 0.09), 0.05, 0.010);
    });
    one(NEST, 0.7, &mut |b| nest(b));
    one(BIRD, 0.8, &mut |b| bird(b));
    one(LAMP, 1.0, &mut |b| lantern(b));
    one(BOARD, 1.0, &mut |b| board(b));
    one(BOARD, 0.0, &mut |b| terms(b));
    one(BAR, 1.0, &mut |b| barrier(b));
    one(BAR, 0.0, &mut |b| {
        for s in [-1.0f32, 1.0] {
            b.at(PIVOT + v(s * 0.036, 0.46, -6.95), turn(s * PI * 0.5));
            b.with(paint(CREAM));
            centred(b, "PAY", v(0.0, -0.075, 0.0), 0.15, 0.030);
            b.pop();
        }
    });
    limbs(&mut one);
    out
}

/// The wall on one side: 0 the front, then his right, the back, his left. `x` runs to the right for
/// whoever stands before it, and the wall is the XY plane.
fn on_wall(b: &mut Builder, side: usize) {
    let q = turn([PI, PI * 0.5, 0.0, -PI * 0.5][side]);
    b.at(q * v(0.0, 0.0, if side.is_multiple_of(2) { D } else { W }) + Vec3::Y * UP, q);
}

/// Rough stone at the foot of the walls, and what one sees when the house is off the ground.
fn plinth(g: &mut Rng) -> Builder {
    let mut b = Builder::new();
    for side in 0..4 {
        let half = if side % 2 == 0 { W } else { D } + 0.10;
        on_wall(&mut b, side);
        let mut x = -half;
        let mut i = 0;
        while x < half - 0.1 {
            let mut w = g.range(0.42, 0.66);
            if half - x - w < 0.3 {
                w = half - x;
            }
            // Up to the doorway and on from its other side.
            if side % 2 == 0 && x < -DOOR && x + w > -DOOR - 0.16 {
                w = -DOOR - x;
            }
            if side % 2 == 0 && x >= -DOOR - 0.01 && x < DOOR {
                x = DOOR;
                continue;
            }
            let (tone, tall) = (*g.pick(&RUBBLE), g.range(0.25, 0.31));
            let t = g.range(0.94, 1.08);
            chunk(&mut b, v(x + w * 0.5, tall - 0.13 + g.s() * 0.015, 0.0), v(w * 0.5 + 0.005, tall, g.range(0.13, 0.17)), roll(g.s() * 0.03), side as u64 * 100 + i, &|_| paint(tone).tint(t));
            x += w;
            i += 1;
        }
        b.pop();
    }
    // Underneath: earth, roots, and the odd worm's home.
    for s in [-1.0f32, 1.0] {
        for (i, z) in [-0.86f32, 0.0, 0.86].into_iter().enumerate() {
            chunk(&mut b, v(s * 1.22, UP + 0.01, z), v(0.46, 0.13, 0.47), turn(0.1 * i as f32), 400 + i as u64, &|_| paint(EARTH[i]));
        }
        for _ in 0..11 {
            let p = v(s * g.range(0.82, 1.66), UP - 0.06, g.range(-1.2, 1.2));
            let l = g.range(0.16, 0.42);
            let sway = v(g.s(), 0.0, g.s()) * 0.10;
            b.with(paint(*g.pick(&[0x7a5a3c, 0x8d6c4a, 0x5f452f])));
            b.tube(&[p, p + sway - Vec3::Y * l * 0.5, p + sway * 0.4 - Vec3::Y * l], &[0.020, 0.013, 0.002], 5, 1.0, Vec3::X, false);
        }
    }
    // Turf that has grown up against the wall comes along.
    for i in 0..46 {
        let side = i % 4;
        let half = if side % 2 == 0 { W } else { D } + 0.1;
        let x = g.s() * half;
        if side % 2 == 0 && x.abs() < DOOR + 0.1 {
            continue;
        }
        on_wall(&mut b, side);
        b.with(any(g, &[0x7fae45, 0x93bd52, 0x678f3a, 0xa8c45c]));
        for _ in 0..3 {
            b.tuft(v(x + g.s() * 0.09, -0.10, 0.17 + g.f() * 0.05), v(g.s() * 0.5, 1.0, 0.25 + g.f() * 0.4), Vec3::Z, g.range(0.16, 0.34), 0.016, 0.3);
        }
        b.pop();
    }
    b
}

/// Half the opening of the doorway at a height, `more` metres outside of its edge.
fn doorway(y: f32, more: f32) -> f32 {
    let r = DOOR + more;
    if y < SPRING { r } else { (r * r - (y - SPRING) * (y - SPRING)).max(0.0).sqrt() }
}

/// From the plinth to the chin: masonry, an arch in front and one at the back, a vault between them.
fn walls(g: &mut Rng) -> Builder {
    let mut b = Builder::new();
    let bed = paint(0x94703f);
    for side in 0..4 {
        on_wall(&mut b, side);
        let q = if side % 2 == 0 { W } else { D } - 0.20;
        masonry(&mut b, g, (0.36, 2.04), 0.235, bed, &HONEY, &|y| {
            let a = if side % 2 == 0 { doorway(y, 0.13) } else { 0.0 };
            if a > 0.0 { vec![(-q, -a), (a, q)] } else { vec![(-q, q)] }
        });
        if side % 2 == 0 {
            // Stones of the arch, and those it stands on.
            let count = 13;
            for i in 0..count {
                let (a0, a1) = (PI * i as f32 / count as f32 + 0.008, PI * (i + 1) as f32 / count as f32 - 0.008);
                let key = i == count / 2;
                let (r0, r1) = (DOOR - if key { 0.05 } else { 0.0 }, DOOR + if key { 0.30 } else { 0.215 + 0.03 * (i % 2) as f32 });
                let p = |r: f32, a: f32| Vec2::new(r * a.cos(), SPRING + r * a.sin());
                b.with(any(g, &DRESSED));
                plate(&mut b, &[p(r0, a0), p(r1, a0), p(r1, a1), p(r0, a1)], if key { 0.150 } else { 0.088 + 0.012 * (i % 2) as f32 }, 0.24, 0.020);
            }
            for k in 0..3 {
                let (y0, y1) = (0.30 + 0.247 * k as f32, 0.30 + 0.247 * (k + 1) as f32);
                let w = if k % 2 == 0 { 0.36 } else { 0.25 };
                for s in [-1.0f32, 1.0] {
                    let (a, c) = (s * DOOR, s * (DOOR + w));
                    b.with(any(g, &DRESSED));
                    plate(&mut b, &rect(a.min(c), y0 + 0.006, a.max(c), y1 - 0.006), 0.090, 0.24, 0.018);
                }
            }
        }
        b.pop();
    }
    // Corners of longer and shorter blocks.
    corners(&mut b, g, 0.36, 2.04, 5, (0.44, 0.28));
    // The way through, and the vault over it.
    for s in [-1.0f32, 1.0] {
        b.at(v(s * DOOR, UP, 0.0), turn(-s * PI * 0.5));
        masonry(&mut b, g, (0.0, SPRING), 0.26, paint(0x6f5230), &[0xb98f56, 0xc09760, 0xae8650, 0xc7a16c], &|_| vec![(-D + 0.12, D - 0.12)]);
        b.pop();
    }
    for i in 0..8 {
        for k in 0..4 {
            let (a0, a1) = (PI * i as f32 / 8.0, PI * (i + 1) as f32 / 8.0);
            let (z0, z1) = (-D + 0.12 + 0.59 * k as f32, -D + 0.12 + 0.59 * (k + 1) as f32);
            let p = |a: f32, z: f32| v(DOOR * a.cos(), UP + SPRING + DOOR * a.sin(), z);
            let m = (a0 + a1) * 0.5;
            b.with(any(g, &[0xa57d48, 0xb0874f, 0x9a7341]));
            let n = v(-m.cos(), -m.sin(), 0.0);
            slab(&mut b, &[p(a0 + 0.012, z0 + 0.008), p(a1 - 0.012, z0 + 0.008), p(a1 - 0.012, z1 - 0.008), p(a0 + 0.012, z1 - 0.008)], n, 0.05, 0.014);
        }
    }
    // What shows in the gap when he turns his head: the ends of the beams on which the upper floor lies.
    b.with(paint(0x3c2a1c)).cube(v(0.0, 2.06 + UP, 0.0), v(W - 0.16, 0.22, D - 0.16), 0.02);
    for side in 0..4 {
        on_wall(&mut b, side);
        let half = if side % 2 == 0 { W } else { D } - 0.20;
        let m = (half * 2.0 / 0.31).round() as i32;
        for i in 0..=m {
            let x = -half + half * 2.0 * i as f32 / m as f32;
            b.with(paint(OAK).tint(1.0 + 0.10 * (i % 3) as f32)).cube(v(x, 2.13, -0.11), v(0.070, 0.105, 0.075), 0.012);
        }
        b.pop();
    }
    b
}

/// Blocks round all four corners of the house, by turns longer on one side and on the other.
fn corners(b: &mut Builder, g: &mut Rng, y0: f32, y1: f32, count: usize, (long, short): (f32, f32)) {
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            for k in 0..count {
                let h = (y1 - y0) / count as f32;
                let (lx, lz) = if (k + (sx * sz > 0.0) as usize).is_multiple_of(2) { (long, short) } else { (short, long) };
                let out = 0.062 + g.f() * 0.018;
                b.with(any(g, &DRESSED));
                b.cube(v(sx * (W + out - lx * 0.5), y0 + h * (k as f32 + 0.5) + UP, sz * (D + out - lz * 0.5)), v(lx * 0.5, h * 0.5 - 0.007, lz * 0.5), 0.020);
            }
        }
    }
}

/// From the chin to the eaves: a string course, two windows, a hatch, a nose.
fn face(g: &mut Rng) -> Builder {
    let mut b = Builder::new();
    let bed = paint(0x94703f);
    for side in 0..4 {
        let half = if side % 2 == 0 { W } else { D };
        on_wall(&mut b, side);
        // The course that runs round the house where the chin is.
        let m = if side % 2 == 0 { 7 } else { 5 };
        for i in 0..m {
            let w = (half + 0.10) * 2.0 / m as f32;
            let x = -half - 0.10 + w * (i as f32 + 0.5);
            if side == 0 && x.abs() < 0.70 {
                continue;
            }
            b.with(any(g, &DRESSED));
            b.cube(v(x, 2.075, 0.035), v(w * 0.5 - 0.005, 0.066, 0.085), 0.022);
        }
        let q = half - 0.15;
        masonry(&mut b, g, (2.06, WALL + 0.02), 0.200, bed, &HONEY, &|y| {
            if side != 0 {
                return vec![(-q, q)];
            }
            let eye = (EYE.0 - 0.01..EYE.1 + 0.02).contains(&y);
            let m = if (2.0..HATCH_Y.1 + 0.02).contains(&y) { HATCH_W + 0.01 } else { 0.0 };
            let (e0, e1) = (EYE_X - EYE_W - 0.01, EYE_X + EYE_W + 0.01);
            let mut v = vec![];
            if eye { v.push((-q, -e1)) }
            let edge = if eye { e0 } else { q };
            if m > 0.0 { v.extend([(-edge, -m), (m, edge)]) } else { v.push((-edge, edge)) }
            if eye { v.push((e1, q)) }
            v
        });
        b.pop();
    }
    corners(&mut b, g, 2.14, WALL - 0.01, 3, (0.31, 0.21));

    on_wall(&mut b, 0);
    for s in [-1.0f32, 1.0] {
        let x = s * EYE_X;
        let (w, (y0, y1)) = (EYE_W, EYE);
        // The glass, its light, and the two strokes that say it is glass.
        b.with(glow(0xffb23c, 1.7));
        b.quad(v(x - w, y0, -0.12), v(x + w, y0, -0.12), v(x + w, y1, -0.12), v(x - w, y1, -0.12));
        b.with(glow(0xffd987, 2.2));
        for (a, c) in [(-0.20f32, 0.085f32), (-0.075, 0.03)] {
            b.quad(v(x + a - 0.05, y0 + 0.10, -0.117), v(x + a + c - 0.05, y0 + 0.10, -0.117), v(x + a + c + 0.14, y1 - 0.05, -0.117), v(x + a + 0.14, y1 - 0.05, -0.117));
        }
        reveal(&mut b, (x - w, y0, x + w, y1), 0.12, paint(0x7d5c34));
        for e in [-1.0f32, 1.0] {
            for (k, h) in [(0, 0.255f32), (1, 0.255)] {
                let y = y0 + 0.255 * k as f32;
                let c = [x + e * (w - 0.012), x + e * (w + 0.105 + 0.03 * ((k as f32 * e) as i32 % 2) as f32)];
                b.with(any(g, &DRESSED));
                plate(&mut b, &rect(c[0].min(c[1]), y + 0.004, c[0].max(c[1]), y + h - 0.004), 0.080, 0.12, 0.014);
            }
        }
        b.with(any(g, &DRESSED)).cube(v(x, y0 - 0.035, 0.055), v(w + 0.115, 0.036, 0.095), 0.014);
        // A box for geraniums, just below.
        b.with(paint(GREEN).tint(1.05)).cube(v(x, 2.400, 0.165), v(0.31, 0.066, 0.085), 0.012);
        b.with(iron());
        for e in [-0.21f32, 0.21] {
            b.cube(v(x + e, 2.390, 0.168), v(0.014, 0.078, 0.090), 0.003);
        }
    }
    // The hatch: a lit office behind it, pigeonholes, and a row of hand stamps on their rack.
    let (w, (y0, y1)) = (HATCH_W, HATCH_Y);
    b.with(glow(0xff9a3a, 1.15));
    b.quad(v(-w, y0, -0.34), v(w, y0, -0.34), v(w, y1, -0.34), v(-w, y1, -0.34));
    reveal(&mut b, (-w, y0, w, y1), 0.34, paint(0x4a2d1d));
    b.with(paint(0x3a2217));
    for i in -2..=2 {
        b.cube(v(i as f32 * 0.20, (y0 + y1) * 0.5, -0.31), v(0.016, 0.19, 0.025), 0.0);
    }
    b.cube(v(0.0, y0 + 0.16, -0.31), v(w, 0.014, 0.025), 0.0);
    for i in 0..7 {
        let x = -0.39 + 0.13 * i as f32;
        b.at(v(x, y1 + 0.004 * ((i * 3 % 4) as f32), -0.075), tip(PI));
        b.with(paint(0xe9d6b0)).lathe(&[(0.0, 0.165), (0.050, 0.165), (0.050, 0.115), (0.020, 0.095)], 8, true);
        b.with(paint(0x8a4c2c)).lathe(&[(0.020, 0.095), (0.026, 0.05), (0.034, 0.02), (0.0, 0.0)], 8, false);
        b.pop();
    }
    // The counter, worn hollow by coins, and what lies on it.
    b.with(paint(0x8f6238)).cube(v(0.0, 2.103, 0.215), v(0.69, 0.034, 0.215), 0.014);
    b.with(paint(DARK_OAK)).cube(v(0.0, 2.058, 0.20), v(0.64, 0.020, 0.17), 0.006);
    for s in [-1.0f32, 1.0] {
        chunk(&mut b, v(s * 0.55, 1.985, 0.13), v(0.075, 0.090, 0.13), Quat::IDENTITY, 70, &|_| paint(DRESSED[1]));
    }
    b.at(v(-0.42, 2.137, 0.24), Quat::IDENTITY);
    b.with(brass()).lathe(&[(0.05, 0.0), (0.115, 0.010), (0.140, 0.045), (0.128, 0.045), (0.10, 0.018), (0.0, 0.016)], 16, false);
    for i in 0..7 {
        let a = i as f32 * 2.4;
        b.at(v(a.cos() * 0.045, 0.022 + 0.007 * i as f32, a.sin() * 0.045), tip(-PI * 0.5 + 0.10 * a.sin()));
        b.with(metal([0xf2c24c, 0xd9dde2][i % 2], 0.3));
        coin(&mut b, Vec3::ZERO, 0.040, 0.010, 10);
        b.pop();
    }
    b.pop();
    b.at(v(0.45, 2.137, 0.22), Quat::IDENTITY);
    b.with(paint(DARK_OAK)).lathe(&[(0.065, 0.0), (0.060, 0.022), (0.0, 0.024)], 10, true);
    b.with(iron()).cylinder(Vec3::ZERO, Vec3::Y * 0.21, 0.005, 0.002, 5, false);
    for i in 0..5 {
        b.at(v(0.0, 0.034 + 0.020 * i as f32, 0.0), turn(0.5 * i as f32) * roll(0.12 * (i as f32 - 2.0)));
        b.with(paint([CREAM, 0xf0c9a0, CREAM, 0xe7e2d4, CREAM][i])).cube(Vec3::ZERO, v(0.058, 0.0025, 0.040), 0.0);
        b.pop();
    }
    b.pop();
    // The nose is a corbel on which nothing has rested for a long time.
    for (y, h, w, out, seed) in [(2.985f32, 0.090f32, 0.085f32, 0.085f32, 75u64), (2.845, 0.110, 0.120, 0.155, 76)] {
        chunk(&mut b, v(0.0, y, out * 0.6), v(w, h, out), tip(0.10), seed, &|_| paint(DRESSED[(seed % 3) as usize]));
    }
    // The iron arm for the lantern, at the corner on his left.
    b.with(iron());
    let hook = v(-LANTERN.x, LANTERN.y - UP, -LANTERN.z - D);
    b.tube(&[v(W + 0.02, 2.42, hook.z), v(W + 0.16, 2.60, hook.z), hook + v(0.0, 0.14, 0.0), hook + v(0.06, 0.06, 0.0), hook], &[0.022, 0.022, 0.020, 0.016, 0.014], 6, 1.0, Vec3::Z, true);
    b.cube(v(W + 0.03, 2.44, hook.z), v(0.02, 0.14, 0.05), 0.008);
    b.pop();

    // Under the hat: boards, and some hay that would like to be hair.
    b.with(paint(DARK_OAK));
    b.quad(v(-W, WALL + UP, D), v(W, WALL + UP, D), v(W, WALL + UP, -D), v(-W, WALL + UP, -D));
    for i in 0..15 {
        let a = i as f32 * 2.4;
        let r = 0.10 + 0.045 * i as f32;
        b.with(paint([0xe6c25a, 0xd2a83f, 0xf0d57e][i % 3]));
        b.tuft(v(a.cos() * r, WALL - 0.01 + UP, a.sin() * r - 0.2), v(a.cos() * 0.7, 1.0, a.sin() * 0.7), v(a.cos(), 0.0, a.sin()), 0.24 + 0.02 * (i % 4) as f32, 0.022, 0.5);
    }
    b
}

/// The four sides of a hole in a wall, `deep` metres to the back.
fn reveal(b: &mut Builder, (x0, y0, x1, y1): (f32, f32, f32, f32), deep: f32, m: Mat) {
    b.with(m);
    b.quad(v(x0, y0, 0.0), v(x1, y0, 0.0), v(x1, y0, -deep), v(x0, y0, -deep));
    b.quad(v(x0, y1, -deep), v(x1, y1, -deep), v(x1, y1, 0.0), v(x0, y1, 0.0));
    b.quad(v(x0, y0, 0.0), v(x0, y0, -deep), v(x0, y1, -deep), v(x0, y1, 0.0));
    b.quad(v(x1, y0, -deep), v(x1, y0, 0.0), v(x1, y1, 0.0), v(x1, y1, -deep));
}

/// Writing on the edge of the counter: small, and quite clear.
fn lettering(b: &mut Builder) {
    on_wall(b, 0);
    b.with(paint(CREAM).tint(0.95));
    centred(b, "NO CHANGE GIVEN", v(0.0, 2.086, 0.432), 0.036, 0.007);
    b.pop();
}

/// Ivy for a moustache, geraniums for cheeks, and more ivy up the corner on his left.
fn greenery(b: &mut Builder, g: &mut Rng) {
    on_wall(b, 0);
    for s in [-1.0f32, 1.0] {
        let line = [v(s * 0.02, 2.690, 0.16), v(s * 0.15, 2.675, 0.215), v(s * 0.33, 2.610, 0.215), v(s * 0.50, 2.550, 0.185), v(s * 0.640, 2.555, 0.155), v(s * 0.735, 2.640, 0.145), v(s * 0.742, 2.735, 0.150)];
        let r = [0.060f32, 0.105, 0.112, 0.088, 0.058, 0.034, 0.006];
        b.with(paint(0x2f4f2b));
        b.tube(&line, &r, 9, 0.8, Vec3::Z, true);
        for i in 0..120 {
            let t = (i as f32 + g.f()) / 120.0;
            let (p, q) = (curve(&line, t), curve(&line, (t + 0.03).min(1.0)));
            let along = (q - p).normalize_or(Vec3::NEG_Y);
            let r = 0.02 + 0.100 * (t * PI * 0.90 + 0.42).sin().max(0.0);
            let a = g.range(-1.9, 1.9);
            let side = along.cross(Vec3::Z).normalize();
            let n = (Vec3::Z * a.cos() + side * a.sin()).normalize();
            b.with(any(g, &IVY));
            // Combed outwards and down, as one does.
            leaf(b, p + n * r * 0.86 - along * 0.03, (n + Vec3::Z * 0.35).normalize(), along + Vec3::NEG_Y * 0.30 * (1.0 - t) + v(g.s(), g.s(), 0.0) * 0.28, g.range(0.066, 0.100) * (1.0 - 0.35 * t));
        }
        // Geraniums.
        for _ in 0..26 {
            let x = s * EYE_X + g.range(-0.27, 0.27);
            b.with(any(g, &[0x5f9a3e, 0x4c8436, 0x79b04c]));
            leaf(b, v(x, 2.455 + g.f() * 0.04, 0.12 + g.f() * 0.12), v(g.s() * 0.5, 0.6, 1.0).normalize(), v(g.s(), -0.3 + g.f(), 0.5), g.range(0.055, 0.085));
        }
        for i in 0..11 {
            let x = s * EYE_X + lerp(-0.25, 0.25, i as f32 / 10.0) + g.s() * 0.02;
            let c = v(x, 2.505 + 0.030 * (i % 3) as f32 + g.s() * 0.012, 0.185 + 0.045 * ((i * 2) % 3) as f32 - 0.03);
            let r = g.range(0.044, 0.060);
            b.with(any(g, &[0xe5432e, 0xd6341f, 0xf0604a]));
            b.at(c, Quat::from_rotation_y(g.f() * TAU));
            b.blob(1, |d| d * r * v(1.0, 0.80, 1.0) * (1.0 + 0.13 * (d.x * 11.0).sin() * (d.z * 11.0).cos()));
            b.pop();
        }
    }
    b.pop();
    // Up the corner and on to the wall beside it, thinning out towards the eaves.
    for side in [0usize, 3] {
        on_wall(b, side);
        let edge = if side == 0 { W } else { -D };
        for _ in 0..150 {
            let t = g.f();
            let y = 2.16 + 1.06 * t;
            let reach = lerp(0.40, 0.10, t) * g.f().powf(1.5) + 0.02;
            let x = edge - edge.signum() * reach;
            b.with(any(g, &IVY));
            leaf(b, v(x, y, 0.085 + g.f() * 0.05), v(g.s() * 0.5, 0.25, 1.0).normalize(), v(g.s() * 0.7, -1.0, 0.1), g.range(0.060, 0.105));
        }
        b.pop();
    }
}

/// Two roller blinds. How far they are down is how tired he is.
fn blinds(b: &mut Builder) {
    on_wall(b, 0);
    for s in [-1.0f32, 1.0] {
        let x = s * EYE_X;
        b.with(paint(0xe9dfc4));
        plate(b, &rect(x - EYE_W, EYE.0 + 0.01, x + EYE_W, EYE.1), -0.012, 0.02, 0.0);
        b.with(paint(0xb9a983));
        plate(b, &rect(x - EYE_W, EYE.0, x + EYE_W, EYE.0 + 0.055), -0.004, 0.02, 0.004);
        b.with(paint(GREEN));
        for k in [-0.16f32, 0.16] {
            plate(b, &rect(x + k - 0.018, EYE.0 + 0.05, x + k + 0.018, EYE.1), -0.009, 0.01, 0.0);
        }
    }
    b.pop();
}

/// Slates, moss, ridge tiles, a chimney with an opinion of its own.
fn hat(g: &mut Rng) -> Builder {
    let mut b = Builder::new();
    let rows = 10;
    for side in 0..4usize {
        // What lies under the slates, seen from above and, at the brim, from below.
        let (nx, ns) = (8, 5);
        for i in 0..nx {
            for k in 0..ns {
                let p = |i: i32, k: i32, off: f32| { let s = k as f32 / ns as f32; roof(side, roof_half(side, s) * (i as f32 / nx as f32 * 2.0 - 1.0) * 0.999, s, off) };
                b.with(paint(0x39404f));
                b.quad(p(i, k, 0.004), p(i + 1, k, 0.004), p(i + 1, k + 1, 0.004), p(i, k + 1, 0.004));
                if k < 2 {
                    b.with(paint(0x6d4c31).tint(if i % 2 == 0 { 1.0 } else { 0.9 }));
                    b.quad(p(i, k + 1, -0.05), p(i + 1, k + 1, -0.05), p(i + 1, k, -0.05), p(i, k, -0.05));
                }
            }
        }
        for j in 0..rows {
            let (s0, s1) = ((j as f32 - 0.12) / rows as f32, ((j as f32 + 1.45) / rows as f32).min(1.0));
            let w = roof_half(side, s0.max(0.0));
            let count = (w * 2.0 / 0.265).round().max(1.0);
            let step = w * 2.0 / count;
            let shift = if j % 2 == 0 { 0.0 } else { 0.5 };
            // A few rows have been laid with round tails, by somebody who enjoyed it.
            let round = (4..7).contains(&j);
            for i in 0..=count as i32 {
                let (a, c) = (-w + (i as f32 - shift) * step, -w + (i as f32 + 1.0 - shift) * step);
                let (a, c) = (a.max(-w) + 0.006, c.min(w) - 0.006);
                if c - a < 0.06 || (side == 0 && j == 0 && (a + c) * 0.5 > TILE_X - 0.24 && (a + c) * 0.5 < TILE_X + 0.24) {
                    continue;
                }
                let h = roof_half(side, s1);
                let (at, ct) = (a.max(-h), c.min(h));
                let lift = 0.052 + g.f() * 0.024;
                let slip = g.s() * 0.008;
                let tail = |x: f32, k: f32| roof(side, x, s0 + slip + k, lift);
                let head = |x: f32| roof(side, x, s1, 0.012);
                let mut p = vec![];
                if round {
                    let q = (c - a) * 0.28;
                    p.extend([tail(a, 0.045), tail(a + q, 0.006), tail(c - q, 0.006), tail(c, 0.045)]);
                } else if g.chance(0.12) {
                    p.extend([tail(a + 0.05, 0.0), tail(c, 0.0)]);
                    p.push(tail(c, 0.02));
                } else {
                    p.extend([tail(a, 0.0), tail(c, 0.0)]);
                }
                if ct - at > 0.02 { p.extend([head(ct), head(at)]) } else { p.push(head((ct + at) * 0.5)) }
                if !round && p.len() == 5 {
                    // A chipped corner.
                    p[0] = tail(a + 0.055, 0.0);
                    p[2] = tail(c, 0.012);
                    p.push(tail(a, 0.022));
                }
                let n = roof_normal(side, (a + c) * 0.5, (s0 + s1).max(0.02) * 0.5);
                b.with(if g.chance(0.05) { any(g, &[0x7d8c63, 0x8a9a6c]) } else if round { any(g, &VIOLET) } else { any(g, &SLATE) });
                slab(&mut b, &p, n, 0.045, 0.008);
            }
        }
        // Rafters under the brim.
        let half = roof_half(side, 0.0) - 0.25;
        let m = (half * 2.0 / 0.40).round() as i32;
        b.with(paint(0x573b26));
        for i in 0..=m {
            let x = -half + half * 2.0 * i as f32 / m as f32;
            b.beam(roof(side, x, 0.015, -0.095), roof(side, x * 0.94, 0.27, -0.095), 0.085, 0.09, roof_normal(side, x, 0.1), 0.0);
        }
    }
    // Red tiles along the hips and the ridge, each lying over the next.
    let mut ridge = |b: &mut Builder, p: Vec3, q: Vec3, r: f32| {
        b.with(any(g, &[TERRACOTTA, 0xad5135, 0xc4664a]));
        b.tube(&[p, q + (q - p) * 0.12], &[r * 1.12, r * 0.94], 8, 0.85, Vec3::Y, true);
    };
    for x in [-1.0f32, 1.0] {
        for side in [0usize, 2] {
            for k in 0..9 {
                let at = |k: usize| { let s = k as f32 / 9.0; roof(side, x * roof_half(side, s), s, 0.045) };
                ridge(&mut b, at(k), at(k + 1), 0.088);
            }
        }
    }
    let end = |x: f32| roof(0, x, 1.0, 0.0) + Vec3::Y * 0.055;
    for k in 0..3 {
        let x = |k: i32| RIDGE - RIDGE * 2.0 * k as f32 / 3.0;
        ridge(&mut b, end(x(k)), end(x(k + 1)), 0.10);
    }

    // The chimney.
    b.at(v(0.86, 3.51 + UP, 0.46), roll(-0.075) * tip(0.03));
    for i in 0..5 {
        let y = 0.12 + 0.235 * i as f32;
        for e in [-1.0f32, 1.0] {
            let split = if i % 2 == 0 { v(e * 0.120, y, 0.0) } else { v(0.0, y, e * 0.110) };
            let half = if i % 2 == 0 { v(0.115, 0.113, 0.215) } else { v(0.235, 0.113, 0.105) };
            b.at(split, turn(g.s() * 0.03));
            b.with(any(g, &HONEY)).cube(Vec3::ZERO, half, 0.018);
            b.pop();
        }
    }
    b.with(paint(DRESSED[1])).cube(v(0.0, 1.29, 0.0), v(0.295, 0.050, 0.275), 0.016);
    b.with(paint(TERRACOTTA)).at(v(0.0, 1.33, 0.0), Quat::IDENTITY);
    b.lathe(&[(0.150, 0.0), (0.125, 0.06), (0.105, 0.26), (0.130, 0.29), (0.130, 0.335), (0.085, 0.335), (0.075, 0.20), (0.0, 0.18)], 12, true);
    b.pop();
    b.pop();
    b
}

/// The copper gutter round the brim and the badge of his office.
fn trim() -> Builder {
    let mut b = Builder::new();
    b.with(paint(COPPER));
    for side in 0..4usize {
        let half = roof_half(side, 0.0);
        let p: Vec<Vec3> = (0..=10).map(|i| roof(side, half * (i as f32 / 5.0 - 1.0), -0.012, -0.012)).collect();
        b.tube(&p, &[0.058; 11], 7, 1.0, Vec3::Y, true);
    }
    // Knobs where two gutters meet.
    for x in [-1.0f32, 1.0] {
        for side in [0usize, 2] {
            b.at(roof(side, x * EAVES.0, -0.01, -0.005), Quat::IDENTITY);
            b.lathe(&rounded(&[(0.0, -0.13), (0.03, -0.11), (0.085, -0.03), (0.085, 0.04), (0.0, 0.08)], 8), 9, false);
            b.pop();
        }
    }
    let n = (roof_normal(0, 0.0, 0.42) + v(0.0, -0.15, -0.55)).normalize();
    b.at(roof(0, 0.0, 0.40, 0.17), look_rot(-n, Vec3::Y));
    b.with(paint(DARK_OAK)).cube(v(0.0, -0.05, -0.14), v(0.10, 0.10, 0.12), 0.01);
    b.with(brass());
    coin(&mut b, v(0.0, 0.0, 0.03), 0.285, 0.055, 24);
    b.with(paint(RED));
    coin(&mut b, v(0.0, 0.0, 0.038), 0.225, 0.02, 24);
    b.with(brass());
    // A key across a coin.
    coin(&mut b, v(0.0, 0.105, 0.056), 0.082, 0.02, 14);
    plate(&mut b, &rect(-0.021, -0.165, 0.021, 0.03), 0.056, 0.02, 0.004);
    plate(&mut b, &rect(0.0, -0.160, 0.085, -0.122), 0.056, 0.02, 0.004);
    plate(&mut b, &rect(0.0, -0.095, 0.070, -0.060), 0.056, 0.02, 0.004);
    b.with(paint(RED));
    coin(&mut b, v(0.0, 0.105, 0.060), 0.040, 0.008, 12);
    b.pop();
    // And a knob on top.
    b.with(brass()).at(roof(0, 0.0, 1.0, 0.0) + Vec3::Y * 0.10, roll(0.10));
    b.lathe(&rounded(&[(0.06, 0.0), (0.05, 0.06), (0.10, 0.13), (0.10, 0.19), (0.045, 0.25), (0.02, 0.33), (0.0, 0.40)], 16), 12, false);
    b.pop();
    b
}

fn bell(b: &mut Builder) {
    // The beam it turns with, and the iron that holds it there.
    b.with(paint(DARK_OAK).tint(1.2)).cube(YOKE, v(0.86, 0.085, 0.095), 0.02);
    b.with(iron());
    for x in [-0.15f32, 0.15] {
        b.cube(YOKE + v(x, -0.02, 0.0), v(0.028, 0.115, 0.108), 0.006);
    }
    b.at(YOKE, Quat::IDENTITY);
    b.with(metal(BRONZE, 0.34));
    b.lathe(&rounded(&[(0.505, -0.905), (0.520, -0.880), (0.468, -0.795), (0.398, -0.660), (0.350, -0.500), (0.322, -0.350), (0.300, -0.240), (0.245, -0.165), (0.130, -0.125), (0.0, -0.115)], 26), 30, false);
    for (y, r) in [(-0.800f32, 0.476f32), (-0.755, 0.453), (-0.300, 0.318), (-0.262, 0.308)] {
        b.lathe(&[(r - 0.01, y - 0.014), (r + 0.012, y - 0.009), (r + 0.012, y + 0.009), (r - 0.012, y + 0.014)], 30, true);
    }
    // A frieze of coins between the bands, one for everybody who ever paid.
    for i in 0..14 {
        let a = i as f32 / 14.0 * TAU;
        b.at(v(a.sin() * 0.352, -0.415, a.cos() * 0.352), turn(a) * tip(-0.20));
        coin(b, v(0.0, 0.0, 0.010), 0.050, 0.02, 10);
        b.pop();
    }
    b.with(metal(0xffc66a, 0.25));
    b.lathe(&[(0.440, -0.900), (0.505, -0.905)], 30, true);
    // Inside it is as dark as one would expect.
    b.with(Mat { metal: 0.0, ..paint(0x5e3a1c) });
    b.lathe(&[(0.0, -0.20), (0.20, -0.21), (0.265, -0.30), (0.300, -0.50), (0.352, -0.68), (0.440, -0.900)], 24, false);
    b.with(metal(BRONZE, 0.34)).lathe(&[(0.09, -0.13), (0.10, -0.05), (0.07, 0.02)], 10, true);
    b.pop();
}

/// The bell rope, with the woolly part at the end that one takes hold of.
fn rope(b: &mut Builder, i: u8) {
    let top = ROPE_END - Vec3::Y * LINK * i as f32;
    b.with(paint(0xcdb283));
    let end = top - Vec3::Y * LINK * if i == 2 { 1.35 } else { 1.0 };
    b.cylinder(end, top, 0.017, 0.017, 6, true);
    if i == 2 {
        for k in 0..6 {
            let y = -0.01 - 0.080 * k as f32;
            b.at(top + Vec3::Y * y, Quat::IDENTITY);
            b.with(paint(if k % 2 == 0 { RED } else { CREAM })).lathe(&[(0.030, -0.079), (0.066, -0.062), (0.066, -0.016), (0.030, 0.0)], 10, false);
            b.pop();
        }
        b.with(paint(0xcdb283));
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            b.tuft(end + Vec3::Y * 0.03, v(a.cos() * 0.35, -1.0, a.sin() * 0.35), v(a.cos(), 0.0, a.sin()), 0.10, 0.012, 0.1);
        }
    }
}

fn hatch(b: &mut Builder) {
    on_wall(b, 0);
    b.with(paint(GREEN));
    let (w, (y0, y1)) = (HATCH_W + 0.045, HATCH_Y);
    let h = (y1 - y0) / 3.0;
    for k in 0..3 {
        plate(b, &rect(-w, y0 + 0.004 + h * k as f32, w, y0 + h * (k + 1) as f32), 0.068, 0.045, 0.008);
    }
    b.with(paint(0x24483f)).quad(v(w, y0, 0.022), v(-w, y0, 0.022), v(-w, y1, 0.022), v(w, y1, 0.022));
    b.with(iron());
    for x in [-0.49f32, 0.49] {
        plate(b, &rect(x - 0.026, y0 + 0.02, x + 0.026, y1 + 0.02), 0.082, 0.02, 0.005);
        for k in [0.17f32, 0.5, 0.83] {
            coin(b, v(x, lerp(y0, y1, k), 0.092), 0.013, 0.01, 6);
        }
    }
    b.pop();
}

/// Half of a door: green boards under an arch, on two long hinges.
fn leaf_of_door(b: &mut Builder, s: usize, front: bool) {
    on_wall(b, if front { 0 } else { 2 });
    // From the front his left is on the right.
    let e = if front { -SIDE[s] } else { SIDE[s] };
    let shape = |x0: f32, x1: f32, y0: f32, a: f32, c: f32| {
        let mut p = vec![Vec2::new(e * x0, y0), Vec2::new(e * x1, y0), Vec2::new(e * x1, c), Vec2::new(e * x0, a)];
        if e < 0.0 { p.reverse() }
        p
    };
    let top = |x: f32| SPRING + ((DOOR - 0.012) * (DOOR - 0.012) - x * x).max(0.0).sqrt() - 0.004;
    for k in 0..4 {
        let (x0, x1) = (0.004 + 0.180 * k as f32, 0.176 + 0.180 * k as f32);
        b.with(paint([0x3b7a6b, 0x34705f, 0x3f8071, 0x377466][k]));
        plate(b, &shape(x0, x1, 0.03, top(x0), top(x1)), -0.075, 0.05, 0.008);
        // The other side, for whoever looks through from behind.
        let mut back: Vec<Vec3> = shape(x0, x1, 0.03, top(x0), top(x1)).iter().map(|p| p.extend(-0.128)).collect();
        back.reverse();
        b.with(paint(0x5c4128).tint(1.0 + 0.08 * (k % 2) as f32)).facet(&back, Vec3::NEG_Z);
    }
    b.with(iron());
    for y in [0.42f32, 1.16] {
        plate(b, &shape(0.13, 0.72, y - 0.030, y + 0.022, y + 0.034), -0.058, 0.03, 0.006);
        coin(b, v(e * 0.13, y, -0.056), 0.045, 0.03, 8);
        for x in [0.28f32, 0.45, 0.62] {
            coin(b, v(e * x, y, -0.048), 0.014, 0.02, 6);
        }
    }
    if front {
        // A ring to pull, and a card that has hung there for forty years.
        let c = v(e * 0.085, 0.86, -0.045);
        let ring: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; c + v(a.sin() * 0.055, a.cos() * 0.055 - 0.05, 0.012) }).collect();
        b.with(brass()).tube(&ring, &[0.011; 11], 6, 1.0, Vec3::Z, false);
        coin(b, c, 0.028, 0.03, 8);
        if e > 0.0 {
            b.at(v(0.37, 1.44, -0.050), roll(-0.09));
            b.with(paint(0xb59a6b)).tube(&[v(-0.17, 0.10, 0.0), v(0.0, 0.20, 0.0), v(0.17, 0.10, 0.0)], &[0.006; 3], 4, 1.0, Vec3::Z, false);
            b.with(paint(CREAM)).cube(v(0.0, 0.0, 0.0), v(0.215, 0.115, 0.010), 0.004);
            b.with(paint(INK));
            centred(b, "BACK", v(0.0, 0.012, 0.013), 0.075, 0.015);
            centred(b, "SOON", v(0.0, -0.090, 0.013), 0.075, 0.015);
            b.pop();
        }
    }
    b.pop();
}

fn lantern(b: &mut Builder) {
    b.at(LANTERN, Quat::IDENTITY);
    b.with(iron());
    b.cylinder(v(0.0, -0.09, 0.0), Vec3::ZERO, 0.010, 0.010, 5, false);
    b.lathe(&[(0.155, -0.200), (0.165, -0.185), (0.060, -0.105), (0.030, -0.080), (0.0, -0.070)], 6, true);
    b.lathe(&[(0.0, -0.520), (0.120, -0.520), (0.130, -0.500), (0.120, -0.480), (0.0, -0.480)], 6, true);
    for i in 0..6 {
        let a = (i as f32 + 0.0) / 6.0 * TAU;
        let p = v(a.cos() * 0.122, 0.0, a.sin() * 0.122);
        b.beam(p - Vec3::Y * 0.49, p * 1.12 - Vec3::Y * 0.19, 0.016, 0.016, Vec3::Z, 0.0);
    }
    b.with(glow(0xffb648, 2.4)).lathe(&[(0.104, -0.480), (0.118, -0.195)], 6, true);
    b.pop();
}

/// His terms, beside the door, where everybody can read them.
fn board(b: &mut Builder) {
    on_wall(b, 0);
    b.with(paint(0xefe3c2));
    plate(b, &rect(1.015, 0.72, 1.645, 1.80), 0.115, 0.04, 0.006);
    b.with(paint(OAK));
    for x in [1.000f32, 1.660] {
        b.cube(v(x, 1.255, 0.110), v(0.032, 0.575, 0.032), 0.008);
    }
    b.cube(v(1.33, 0.715, 0.110), v(0.350, 0.032, 0.036), 0.008);
    b.with(paint(DARK_OAK).tint(1.2));
    b.cube(v(1.33, 1.835, 0.125), v(0.405, 0.034, 0.066), 0.010);
    // Its own back, for when it swings.
    b.quad(v(1.645, 0.72, 0.070), v(1.015, 0.72, 0.070), v(1.015, 1.80, 0.070), v(1.645, 1.80, 0.070));
    b.with(iron());
    for x in [1.12f32, 1.54] {
        b.cube(v(x, 1.885, 0.100), v(0.012, 0.045, 0.012), 0.0);
    }
    b.pop();
}
fn terms(b: &mut Builder) {
    on_wall(b, 0);
    let z = 0.1175;
    b.with(paint(RED));
    centred(b, "TERMS", v(1.33, 1.655, z), 0.100, 0.021);
    b.quad(v(1.06, 1.622, z), v(1.60, 1.622, z), v(1.60, 1.632, z), v(1.06, 1.632, z));
    b.with(paint(INK));
    for (i, t) in ["I. NONE SHALL", "PASS WHO HAS", "NOT PAID.", "II. THE KEEPER", "SHALL STRIKE", "NO ONE BEFORE", "THE BELL."].into_iter().enumerate() {
        write(b, t, v(1.058, 1.535 - 0.078 * i as f32 - if i > 2 { 0.030 } else { 0.0 }, z), 0.050, 0.0105);
    }
    b.quad(v(1.06, 0.985, z), v(1.60, 0.985, z), v(1.60, 0.991, z), v(1.06, 0.991, z));
    for (i, (t, k)) in [("ON FOOT", "1"), ("ON WHEELS", "2"), ("IN DOUBT", "3")].into_iter().enumerate() {
        let y = 0.915 - 0.070 * i as f32;
        write(b, t, v(1.058, y, z), 0.044, 0.009);
        write(b, k, v(1.555, y, z), 0.044, 0.009);
    }
    b.pop();
}

/// Twigs, two eggs, and nobody is to touch it.
fn nest(b: &mut Builder) {
    let mut g = Rng::new(5);
    b.at(NEST_AT, Quat::IDENTITY);
    b.with(paint(0x5a4229)).lathe(&[(0.10, -0.07), (0.215, 0.0), (0.225, 0.055), (0.17, 0.055), (0.10, 0.005), (0.0, 0.0)], 12, false);
    for i in 0..44 {
        let a = i as f32 * 2.4;
        let (r, y) = (g.range(0.155, 0.235), g.range(-0.04, 0.09));
        let p = |d: f32, k: f32| { let a = a + d; v(a.cos() * r * k, y + 0.05 * (k - 1.0) + g.clone().s() * 0.01, a.sin() * r * k) };
        b.with(paint([0x9a7748, 0x7d5d37, 0xb8955f, 0x6b4e2e][i % 4]));
        b.tube(&[p(-0.62, 1.05), p(0.0, 0.98), p(0.62, 1.12)], &[0.009, 0.013, 0.005], 4, 1.0, Vec3::Y, false);
        g.f();
    }
    b.with(paint(0xbfe0e2));
    for (x, z) in [(-0.055f32, -0.07f32), (0.065, -0.085)] {
        b.at(v(x, 0.045, z), roll(0.4 * x.signum()));
        b.blob(2, |d| d * v(0.042, 0.055 + 0.006 * d.y, 0.042));
        b.pop();
    }
    b.pop();
}
fn bird(b: &mut Builder) {
    b.at(NEST_AT + v(0.01, 0.10, 0.03), Quat::IDENTITY);
    let part = |b: &mut Builder, c: Vec3, half: Vec3, q: Quat, m: Mat| {
        b.with(m).at(c, q);
        b.blob(2, |d| d * half);
        b.pop();
    };
    part(b, v(0.0, 0.055, 0.02), v(0.082, 0.078, 0.115), tip(0.35), paint(0x8a6a4c));
    part(b, v(0.0, 0.058, -0.035), v(0.069, 0.074, 0.078), tip(0.2), paint(0xe0672f));
    part(b, v(0.0, 0.150, -0.055), v(0.062, 0.058, 0.062), Quat::IDENTITY, paint(0x8a6a4c));
    part(b, v(0.0, 0.140, -0.082), v(0.045, 0.040, 0.042), Quat::IDENTITY, paint(0xe0672f));
    b.with(paint(0x3a2f2a)).cylinder(v(0.0, 0.142, -0.112), v(0.0, 0.136, -0.160), 0.015, 0.001, 6, false);
    for x in [-1.0f32, 1.0] {
        part(b, v(x * 0.043, 0.162, -0.092), v(0.012, 0.014, 0.012), Quat::IDENTITY, paint(0x15131a));
        part(b, v(x * 0.074, 0.062, 0.035), v(0.022, 0.050, 0.090), tip(0.45), paint(0x6d5139));
    }
    b.with(paint(0x6d5139)).at(v(0.0, 0.075, 0.115), tip(0.55));
    b.cube(v(0.0, 0.0, 0.055), v(0.032, 0.008, 0.075), 0.003);
    b.pop();
    b.pop();
}

/// Red and white, with a stone at the short end, a handle under it, and a disc that comes to the point.
fn barrier(b: &mut Builder) {
    b.at(PIVOT, Quat::IDENTITY);
    let half = |r: f32| Vec2::new(lerp(0.235, 0.195, r.max(0.0) / LONG), lerp(0.160, 0.115, r.max(0.0) / LONG));
    let ring = |r: f32, slant: f32, more: f32| -> Vec<Vec3> {
        let h = half(r) + more;
        let c = 0.045;
        [(h.x, -h.y + c), (h.x, h.y - c), (h.x - c, h.y), (c - h.x, h.y), (-h.x, h.y - c), (-h.x, c - h.y), (c - h.x, -h.y), (h.x - c, -h.y)].map(|p| v(p.0, p.1, -(r + p.1 * slant))).to_vec()
    };
    let skin = |b: &mut Builder, a: &[Vec3], c: &[Vec3]| {
        for i in 0..8 {
            let j = (i + 1) % 8;
            b.quad(a[i], a[j], c[j], c[i]);
        }
    };
    let cap = |b: &mut Builder, r: &[Vec3], n: Vec3| {
        let mut r = r.to_vec();
        if n.z < 0.0 { r.reverse() }
        b.facet(&r, n);
    };
    let n = 14;
    let at = |i: usize| lerp(0.30, LONG - 0.12, i as f32 / n as f32);
    for i in 0..n {
        b.with(paint(if i % 2 == 0 { RED } else { CREAM }));
        let (s0, s1) = (if i == 0 { 0.0 } else { 1.1 }, if i == n - 1 { 0.0 } else { 1.1 });
        // Seen from the pivot the ring runs the other way round.
        skin(b, &ring(at(i + 1), s1, 0.0), &ring(at(i), s0, 0.0));
    }
    let band = |b: &mut Builder, r: f32, w: f32, more: f32| {
        let (a, c) = (ring(r, 0.0, more), ring(r + w, 0.0, more));
        skin(b, &c, &a);
        cap(b, &a, Vec3::Z);
        cap(b, &c, Vec3::NEG_Z);
    };
    b.with(iron());
    for (r, w) in [(0.42f32, 0.09f32), (GRIP - 0.62, 0.07), (GRIP + 0.55, 0.07), (6.55, 0.06), (LONG - 0.16, 0.18)] {
        band(b, r, w, 0.014);
    }
    // The short end: a stouter beam, and the stone.
    b.with(paint(DARK_OAK).tint(1.25));
    band(b, -0.95, 1.27, -0.004);
    chunk(b, v(0.0, -0.06, 1.12), v(0.315, 0.315, 0.300), Quat::IDENTITY, 81, &|n| paint(STEP[1]).tint(if n.y > 0.6 { 1.1 } else { 1.0 }));
    b.with(iron());
    for z in [0.98f32, 1.26] {
        b.cube(v(0.0, -0.06, z), v(0.328, 0.328, 0.030), 0.010);
    }
    b.cube(v(0.0, 0.30, 1.12), v(0.05, 0.05, 0.05), 0.01);
    // The handle one pulls it down by: a bar in leather and brass, hung from two irons.
    let c = v(0.0, -HANDLE, -GRIP);
    for x in [-1.0f32, 1.0] {
        b.with(iron());
        b.tube(&[v(x * 0.25, -0.08, -GRIP), v(x * 0.315, -0.17, -GRIP), c + v(x * 0.315, 0.02, 0.0)], &[0.022, 0.022, 0.020], 6, 1.0, Vec3::Z, true);
        b.with(brass()).at(c + v(x * 0.285, 0.0, 0.0), roll(-x * PI * 0.5));
        b.lathe(&rounded(&[(0.034, -0.03), (0.048, 0.0), (0.050, 0.045), (0.034, 0.085), (0.0, 0.10)], 10), 10, false);
        b.pop();
    }
    b.with(paint(0x7a4326)).cylinder(c - Vec3::X * 0.27, c + Vec3::X * 0.27, 0.036, 0.036, 10, false);
    b.with(paint(0xc08a4e));
    for i in 0..7 {
        let x = -0.21 + 0.07 * i as f32;
        b.cylinder(c + v(x - 0.006, 0.0, 0.0), c + v(x + 0.006, 0.0, 0.0), 0.0395, 0.0395, 10, true);
    }
    // Battens on top for whoever would rather stand.
    b.with(paint(OAK));
    for i in 0..4 {
        b.cube(v(0.0, half(GRIP).y + 0.010, -GRIP + 0.42 - 0.24 * i as f32), v(0.165, 0.020, 0.022), 0.006);
    }
    // PAY, says the disc.
    b.with(iron()).cylinder(v(0.0, 0.10, -6.95), v(0.0, 0.24, -6.95), 0.022, 0.018, 6, false);
    for s in [-1.0f32, 1.0] {
        b.at(v(0.0, 0.46, -6.95), turn(s * PI * 0.5));
        b.with(paint(CREAM));
        coin(b, v(0.0, 0.0, 0.028), 0.285, 0.03, 26);
        b.with(paint(RED));
        coin(b, v(0.0, 0.0, 0.034), 0.245, 0.01, 26);
        b.pop();
    }
    // A red lamp at the very end, for the night, and for those who have to jump.
    b.at(v(0.0, 0.13, -LONG + 0.10), Quat::IDENTITY);
    b.with(iron()).lathe(&[(0.085, 0.0), (0.085, 0.03), (0.0, 0.03)], 8, true);
    b.with(glow(0xff2d1a, 2.6)).lathe(&rounded(&[(0.066, 0.03), (0.076, 0.09), (0.056, 0.16), (0.0, 0.18)], 8), 10, false);
    b.with(iron()).lathe(&[(0.072, 0.170), (0.030, 0.215), (0.0, 0.225)], 8, true);
    b.pop();
    b.pop();
}

/// Arms and legs: stone from the walls, stairs from the door.
fn limbs(one: &mut dyn FnMut(u8, f32, &mut dyn FnMut(&mut Builder))) {
    use bone::*;
    let j = rest();
    let q0 = Quat::IDENTITY;
    let stone = |i: usize| move |n: Vec3| paint(HONEY[i % 7]).tint(if n.y < -0.5 { 0.86 } else { 1.0 });
    let rough = |i: usize| move |n: Vec3| paint(RUBBLE[i % 5]).tint(if n.y < -0.5 { 0.86 } else { 1.0 });
    for s in [L, R] {
        let x = SIDE[s];
        let (a, e, w) = (j[ARM[s] as usize], j[FORE[s] as usize], j[HAND[s] as usize]);
        let k = s * 40;
        one(ARM[s], 1.0, &mut |b| {
            chunk(b, a + v(x * 0.02, 0.02, 0.0), v(0.30, 0.25, 0.36), q0, 200 + k as u64, &stone(k));
            chunk(b, a.lerp(e, 0.40), v(0.245, 0.25, 0.285), turn(0.10), 201 + k as u64, &stone(k + 1));
            chunk(b, a.lerp(e, 0.80), v(0.265, 0.21, 0.305), turn(-0.08), 202 + k as u64, &stone(k + 2));
            // A little roof for an epaulette, as every buttress has one.
            b.at(a + v(x * 0.03, 0.27, 0.0), turn(x * PI * 0.5) * tip(0.42));
            for r in 0..3 {
                for i in 0..3 {
                    let (px, pz) = (-0.27 + 0.27 * i as f32, 0.27 - 0.20 * r as f32);
                    b.with(paint(SLATE[(r * 3 + i + s) % 6]));
                    let y = 0.035 + 0.030 * r as f32;
                    slab(b, &[v(px - 0.13, y, pz + 0.13), v(px + 0.13, y, pz + 0.13), v(px + 0.13, y - 0.02, pz - 0.13), v(px - 0.13, y - 0.02, pz - 0.13)], v(0.0, 1.0, 0.08).normalize(), 0.05, 0.010);
                }
            }
            b.with(paint(COPPER)).cylinder(v(-0.42, 0.0, 0.41), v(0.42, 0.0, 0.41), 0.040, 0.040, 7, true);
            b.pop();
        });
        one(FORE[s], 1.0, &mut |b| {
            chunk(b, e, v(0.215, 0.185, 0.235), turn(0.3), 210 + k as u64, &rough(k));
            if s == L {
                chunk(b, e.lerp(w, 0.34), v(0.275, 0.21, 0.310), turn(-0.10), 211, &stone(3));
                chunk(b, e.lerp(w, 0.70), v(0.325, 0.22, 0.360), turn(0.08), 212, &stone(5));
                chunk(b, e.lerp(w, 0.98), v(0.285, 0.13, 0.320), q0, 213, &rough(2));
            } else {
                chunk(b, e.lerp(w, 0.42), v(0.215, 0.23, 0.235), turn(0.12), 214, &stone(4));
                b.with(iron());
                b.cube(e.lerp(w, 0.66), v(0.232, 0.045, 0.250), 0.012);
                chunk(b, e.lerp(w, 0.78), v(0.195, 0.14, 0.215), q0, 215, &rough(3));
            }
        });
        if s == L {
            one(HAND[s], 1.0, &mut |b| {
                // Palm towards the house, thumb ahead: a fistful of masonry.
                chunk(b, w + v(0.0, -0.25, 0.0), v(0.185, 0.235, 0.335), q0, 220, &stone(2));
                for i in 0..4 {
                    let z = -0.250 + 0.167 * i as f32;
                    let l = [0.94, 1.04, 1.0, 0.86][i];
                    chunk(b, w + v(0.050, -0.47 - 0.105 * l, z), v(0.092, 0.142 * l, 0.079), roll(0.28), 221 + i as u64, &stone(i + 1));
                    chunk(b, w + v(0.158, -0.68 - 0.13 * l, z), v(0.082, 0.124 * l, 0.072), roll(0.72), 226 + i as u64, &rough(i));
                }
                chunk(b, w + v(0.095, -0.22, -0.400), v(0.098, 0.170, 0.095), tip(0.55) * roll(0.3), 231, &stone(6));
                chunk(b, w + v(0.170, -0.400, -0.490), v(0.080, 0.122, 0.078), tip(0.25) * roll(0.7), 232, &rough(4));
            });
        } else {
            one(HAND[s], 1.0, &mut |b| {
                // An iron drum in which the barrier turns whichever way he likes.
                b.at(w, roll(PI * 0.5));
                b.with(iron());
                b.lathe(&[(0.0, -0.33), (0.20, -0.33), (0.27, -0.29), (0.345, -0.16), (0.345, 0.16), (0.27, 0.29), (0.20, 0.33), (0.0, 0.33)], 18, true);
                b.with(brass());
                b.lathe(&[(0.350, -0.055), (0.368, -0.040), (0.368, 0.040), (0.350, 0.055)], 18, true);
                for i in 0..8 {
                    let t = i as f32 / 8.0 * TAU;
                    for y in [-0.315f32, 0.315] {
                        b.at(v(t.cos() * 0.145, y, t.sin() * 0.145), if y > 0.0 { tip(-PI * 0.5) } else { tip(PI * 0.5) });
                        coin(b, v(0.0, 0.0, 0.030), 0.032, 0.03, 6);
                        b.pop();
                    }
                }
                b.pop();
                chunk(b, w + v(0.0, 0.33, 0.0), v(0.205, 0.10, 0.225), q0, 233, &rough(1));
            });
        }
        let (t, n, f, o) = (j[THIGH[s] as usize], j[SHIN[s] as usize], j[FOOT[s] as usize], j[TOE[s] as usize]);
        one(THIGH[s], 1.0, &mut |b| {
            chunk(b, t.lerp(n, 0.35) + v(0.0, 0.03, 0.0), v(0.370, 0.28, 0.430), turn(x * 0.06), 240 + k as u64, &rough(k + 1));
        });
        one(SHIN[s], 1.0, &mut |b| {
            chunk(b, n + v(0.0, 0.01, -0.03), v(0.310, 0.170, 0.350), turn(-x * 0.10), 241 + k as u64, &stone(k + 5));
            chunk(b, n.lerp(f, 0.62), v(0.345, 0.170, 0.365), turn(x * 0.12), 242 + k as u64, &rough(k + 3));
        });
        // Half of the doorstep each: the upper step, and the lower one, which bends.
        one(FOOT[s], 1.0, &mut |b| {
            let y = |h0: f32, h1: f32| ((h0 + h1) * 0.5, (h1 - h0) * 0.5);
            let (c, h) = y(0.0, 0.165);
            b.with(paint(STEP[1])).cube(v(f.x, c, f.z - 0.07), v(0.386, h, 0.365), 0.022);
            let (c, h) = y(0.170, 0.325);
            b.with(paint(STEP[0])).cube(v(f.x, c, f.z - 0.075), v(0.380, h, 0.375), 0.024);
            // Two boots a day for a hundred years.
            b.with(paint(STEP[2]));
            b.at(v(f.x, 0.3265, f.z - 0.08), Quat::IDENTITY);
            b.facet(&(0..12).map(|i| { let a = -(i as f32) / 12.0 * TAU; v(a.cos() * 0.255, 0.0, a.sin() * 0.21) }).collect::<Vec<_>>(), Vec3::Y);
            b.pop();
            if s == R {
                // Something to scrape one's boots on.
                b.with(iron());
                for z in [-0.09f32, 0.09] {
                    b.cube(v(f.x + 0.30, 0.40, f.z - 0.18 + z), v(0.012, 0.085, 0.012), 0.0);
                }
                b.cube(v(f.x + 0.30, 0.435, f.z - 0.18), v(0.008, 0.020, 0.09), 0.0);
            }
        });
        one(TOE[s], 1.0, &mut |b| {
            b.with(paint(STEP[2])).cube(v(o.x, 0.082, o.z - 0.265), v(0.392, 0.082, 0.215), 0.024);
            chunk(b, v(o.x - x * 0.20, 0.03, o.z - 0.40), v(0.10, 0.05, 0.08), q0, 250, &rough(k));
        });
    }
}

// ---------------------------------------------------------------- What he does

fn rig() -> &'static Rig {
    static RIG: OnceLock<Rig> = OnceLock::new();
    RIG.get_or_init(|| rigged(S, rest(), vec![]).rig)
}

/// More edits for his keys. Hands are given where they are in the picture: metres in front of his
/// feet, whatever the body above them does, so they come after everything about the body.
impl Stand {
    fn reach(mut self, s: usize, at: (f32, f32, f32), aim: (f32, f32, f32)) -> Stand {
        let r = rig();
        let k = r.solve(&self.pose);
        let (c, q) = (bone::CHEST as usize, k.rot[bone::CHEST as usize]);
        let base = k.pos[c] + q * (r.rest[bone::ARM[s] as usize] - r.rest[c]);
        self.pose.hand[s] = q.inverse() * (Vec3::from(at) / S - base) / r.arm_len();
        self.pose.aim[s] = q.inverse() * Vec3::from(aim).normalize();
        self
    }
    /// Where the barrier turns, and where it points: to his left, and up.
    fn bar(self, at: (f32, f32, f32), yaw: f32, pitch: f32) -> Stand {
        self.reach(R, at, (0.0, 0.0, -1.0)).with(n::YAW, yaw).with(n::PITCH, pitch)
    }
    fn mouth(self, k: f32) -> Stand {
        self.with(n::MOUTH, k)
    }
    /// Below 0 angry, above it worried; and how far they are raised.
    fn brows(self, k: f32, up: f32) -> Stand {
        self.with(n::BROWS, k).with(n::RAISED, up)
    }
    fn eyes(self, x: f32, y: f32) -> Stand {
        self.with(n::LOOK_X, x).with(n::LOOK_Y, y)
    }
    fn hat(self, up: f32, tipped: f32, askew: f32) -> Stand {
        self.with(n::HAT, up).with(n::TIPPED, tipped).with(n::ASKEW, askew)
    }
    /// The palm of the left hand at a place, whatever the wrist has to do for that.
    fn palm(self, at: Vec3, aim: (f32, f32, f32)) -> Stand {
        let r = rig();
        let h = bone::HAND[L] as usize;
        let mut wrist = at;
        let mut s = self;
        for _ in 0..8 {
            s = self.reach(L, wrist.into(), aim);
            let k = r.solve(&s.pose);
            wrist += (at - (k.pos[h] + k.rot[h] * (PALM / S - r.rest[h])) * S) * 0.8;
        }
        s
    }
    /// Where something on the hat is, in front of his feet.
    fn on_hat(&self, p: Vec3) -> Vec3 {
        let (r, h) = (rig(), bone::HEAD as usize);
        let k = r.solve(&self.pose);
        (k.pos[h] + k.rot[h] * (p / S - r.rest[h])) * S
    }
    /// The left hand up at the brim, where the nest is.
    fn mind_the_nest(self) -> Stand {
        let s = self.elbow(L, (-1.0, -0.6, 0.25));
        s.palm(s.on_hat(NEST_AT + v(-0.10, -0.40, 0.02)), (-1.0, 0.15, -0.55))
    }
}

/// At attention, the barrier upright beside him like a halberd.
fn upright() -> Stand {
    Stand::new(LEG_LEN, ARM_LEN)
        .sink(0.07)
        .feet((-1.13, 0.05), (1.13, -0.03))
        .toes(0.16, 0.16)
        .with(n::DOORS, 1.0)
        .lids(0.26)
        .elbow(L, (-0.8, 0.2, 0.7))
        .elbow(R, (0.8, -0.1, 0.7))
        .reach(L, (-2.22, 1.62, -0.40), (0.25, 0.0, -1.0))
        .bar((2.30, 2.32, -1.22), -0.18, 1.49)
}

pub(super) fn idle(time: f32) -> Stand {
    let b = (time * 1.15).sin();
    let w = (time * 0.42).sin();
    let mut s = upright().sink(0.07 + 0.012 * b).shift(0.05 * w, 0.0).lean(0.0, 0.03 * w, 0.018 * w).bend(0.012 * b, -0.03 * w, -0.020 * w);
    // He blinks one shutter of a second at a time, and now and then looks at the hour.
    let blink = (time * 0.21).fract();
    s.pose.lids = 0.26 + 0.74 * smoothstep(0.0, 0.03, blink) * smoothstep(0.075, 0.045, blink);
    s.pose.head.z = 0.02 * (time * 0.7).sin();
    s.reach(L, (-2.24 + 0.05 * w, 1.62 + 0.012 * b, -0.40), (0.25, 0.0, -1.0)).bar((2.30 + 0.05 * w, 2.32, -1.22), -0.18 + 0.02 * b, 1.49 + 0.012 * w).with(n::ODD, 0.02 * smoothstep(0.6, 0.9, (time * 0.23).sin()))
}

/// A house on short legs waddles.
pub(super) fn walk(phase: f32, speed: f32, time: f32) -> Stand {
    let go = smoothstep(0.02, 0.6, speed);
    let still = idle(time);
    if go <= 0.0 {
        return still;
    }
    let hurry = smoothstep(1.2, 2.4, speed);
    let (duty, step) = (lerp(0.62, 0.52, hurry), stride(TOLL, speed));
    let travel = step * duty;
    let a = phase * TAU;
    // Over the foot that stands.
    let sway = -(a - 0.9).sin();
    let mut s = upright()
        .sink(0.16 + 0.05 * hurry + 0.035 * (a * 2.0 + 0.6).cos())
        .shift(0.17 * sway, 0.0)
        .lean(0.03 + 0.05 * hurry, 0.10 * a.cos(), 0.085 * sway)
        .bend(0.02, -0.08 * a.cos(), -0.05 * sway)
        .nod(-0.03, 0.0, -0.045 * sway)
        .hat(0.035 * (a * 2.0 - 0.4).sin().max(0.0) * (0.6 + hurry), 0.0, 0.02 * sway);
    for k in [L, R] {
        let ph = (phase + 0.5 * k as f32).rem_euclid(1.0);
        let (z, up, heel) = if ph < duty {
            let t = ph / duty;
            (lerp(-0.5, 0.5, t) * travel, 0.0, 0.30 * smoothstep(0.80, 1.0, t))
        } else {
            let t = (ph - duty) / (1.0 - duty);
            (lerp(0.5, -0.5, smoothstep(0.0, 1.0, t)) * travel, 0.24 * (t * PI).sin(), lerp(0.30, -0.16, t))
        };
        s = s.foot(k, SIDE[k] * (1.10 - 0.04 * hurry), up, z, heel);
    }
    let swing = 0.32 * a.cos();
    let s = s.lids(0.18).reach(L, (-2.30, 1.70, -0.30 + swing), (0.2, 0.0, -1.0)).bar((2.32 + 0.17 * sway, 2.30, -1.10 - 0.4 * swing), -0.18, 1.42 + 0.05 * (a * 2.0).cos());
    still.lerp(&s, go)
}

/// Folded up: nobody here but a house.
fn house() -> Stand {
    Stand::new(LEG_LEN, ARM_LEN)
        .sink(UP)
        .shift(0.0, BACK)
        .feet((-0.392, -0.21), (0.392, -0.21))
        .lids(0.34)
        .with(DARK, 1.0)
        .elbow(L, (-0.2, 0.0, 1.0))
        .elbow(R, (0.3, 0.0, 1.0))
        .reach(L, (-1.97, 0.41, 0.96), (0.0, 0.0, -1.0))
        .bar((2.12, 1.12, -0.68), -PI * 0.5, 0.0)
}

/// The barrier on the ground in front of him after a great blow, where one can take hold of it.
fn down() -> Stand {
    upright()
        .sink(0.36)
        .shift(0.04, -0.12)
        .lean(0.34, 0.10, -0.02)
        .bend(0.32, 0.16, 0.0)
        .nod(-0.30, -0.10, 0.0)
        .feet((-1.15, 0.42), (1.18, -0.42))
        .lids(0.10)
        .brows(-0.22, -0.02)
        .hat(0.0, -0.04, 0.0)
        .mind_the_nest()
        .bar((1.72, 0.98, -2.42), 0.25, -0.108)
}

pub(super) fn clip(a: Act) -> Clip {
    let u = upright();
    match a {
        Act::House => Clip::new(vec![hold(0.0, house()), hold(1.0, house())]).again(),
        Act::Rise => rise(),
        Act::Sit => sit(),
        Act::Overhead => overhead(false),
        Act::Late => overhead(true),
        Act::Sweep => sweep(),
        Act::Lift => lift(),
        Act::Ask => {
            let out = |o: f32, y: f32| u.shift(0.0, -0.10).sink(0.12).lean(0.12, -0.10, 0.02).bend(0.10, -0.12, 0.0).nod(-0.06, 0.04, 0.05).mouth(o).brows(0.05, 0.05).with(n::ODD, 0.05).lids(0.15).reach(L, (-1.05, y, -2.55), (-1.0, 0.0, 0.1)).elbow(L, (-0.8, -0.7, 0.2)).bar((2.34, 2.24, -1.15), -0.2, 1.50);
            Clip::new(vec![key(0.0, u), hold(0.45, out(0.0, 1.95)), key(0.62, out(0.95, 2.0)), key(0.86, out(0.25, 1.92)), key(1.02, out(0.80, 2.0)), hold(1.35, out(0.0, 1.95)), hold(2.60, out(0.0, 1.95)), hold(3.20, u)])
                .cues(vec![cue(0.60, "toll_say", Place::Mouth, 0.0)])
        }
        Act::Toll => {
            let back = u.shift(0.0, 0.10).lean(-0.10, 0.0, 0.0).bend(-0.06, 0.0, 0.0).mouth(0.2).brows(-0.1, 0.03);
            let fore = u.shift(0.0, -0.10).sink(0.13).lean(0.10, 0.0, 0.0).bend(0.06, 0.0, 0.0).mouth(0.85).brows(-0.2, 0.0).lids(0.05);
            Clip::new(vec![key(0.0, u), key(0.24, back), key(0.52, fore), key(0.90, back), key(1.24, fore), hold(1.95, u)]).rings(&[0.36, 1.08])
        }
        Act::Punch => {
            let wind = u.shift(0.10, 0.20).sink(0.16).lean(-0.04, -0.24, 0.0).bend(-0.02, -0.42, 0.0).nod(0.0, 0.30, 0.0).feet((-1.14, -0.28), (1.16, 0.30)).brows(-0.3, -0.02).lids(0.08).reach(L, (-1.75, 2.5, -1.75), (0.3, 0.6, -0.8)).bar((2.45, 2.55, 0.75), 0.05, 2.50);
            let end = u.shift(-0.05, -0.38).sink(0.30).lean(0.22, 0.26, 0.0).bend(0.12, 0.34, 0.0).nod(-0.14, -0.30, 0.0).feet((-1.12, 0.20), (1.12, -0.55)).brows(-0.35, -0.02).mouth(0.6).lids(0.0).mind_the_nest().bar((1.05, 1.62, -2.75), 0.18, 2.86);
            Clip::new(vec![key(0.0, u), hold(0.74, wind), key(0.93, end), hold(1.36, end), hold(2.05, u)]).tells(0.20).hit(0.86, 0.98, Reach::Lane(4.6, 0.75), false)
                .cues(vec![cue(0.18, "stone", Place::Pivot, 0.0), cue(0.90, "swing", Place::Weight, 0.0), cue(0.95, "thud", Place::Weight, 0.8)])
        }
        Act::Stamp => {
            let wind = u.shift(-0.30, 0.06).sink(0.02).lean(-0.08, 0.0, 0.13).bend(-0.05, 0.0, -0.10).nod(0.12, 0.0, 0.0).foot(R, 1.18, 0.78, -0.34, -0.30).brows(-0.25, 0.0).lids(0.05).reach(L, (-2.95, 2.75, -0.35), (0.0, 0.3, -1.0)).bar((2.75, 2.95, -0.70), -0.45, 1.34);
            let end = u.shift(0.12, -0.08).sink(0.27).lean(0.13, 0.0, -0.03).bend(0.10, 0.0, 0.0).nod(-0.10, 0.0, 0.0).feet((-1.13, 0.12), (1.18, -0.40)).brows(-0.35, -0.03).mouth(0.5).hat(0.20, 0.03, 0.0).reach(L, (-2.60, 1.60, -0.50), (0.0, 0.0, -1.0)).bar((2.60, 1.95, -1.10), -0.35, 1.52);
            Clip::new(vec![key(0.0, u), hold(0.66, wind), key(0.80, end), key(0.95, end.hat(0.0, 0.0, 0.0).sink(0.30)), hold(1.20, end.hat(0.0, 0.0, 0.0)), hold(1.75, u)]).tells(0.12).hit(0.76, 0.86, Reach::Ring(0.4, 4.4), true)
                .cues(vec![cue(0.79, "stomp", Place::Foot(1), 2.4), cue(0.95, "tiles", Place::Tile, 0.0)])
        }
        Act::Stagger => {
            let hit = u.shift(-0.05, 0.36).sink(0.10).lean(-0.26, 0.05, 0.08).bend(-0.16, 0.10, 0.06).nod(-0.12, 0.0, 0.10).feet((-1.15, 0.30), (1.20, 0.50)).brows(0.38, 0.06).mouth(0.8).lids(0.0).eyes(0.3, 0.5).hat(0.34, 0.16, 0.08).reach(L, (-3.0, 3.2, -0.7), (0.3, 0.8, -0.4)).bar((2.9, 2.9, -0.35), -0.9, 1.72);
            let sag = u.shift(0.0, 0.26).sink(0.34).lean(0.10, 0.0, -0.06).bend(0.12, 0.05, 0.0).nod(0.14, 0.10, -0.08).feet((-1.15, 0.30), (1.20, 0.50)).brows(0.30, 0.0).mouth(0.35).lids(0.55).hat(0.0, -0.05, 0.10).mind_the_nest().bar((2.5, 1.85, -0.85), -0.7, 1.12);
            Clip::new(vec![key(0.0, u), hold(0.13, hit), key(0.50, sag), hold(1.35, sag), hold(2.00, u)]).cues(vec![cue(0.02, "stone", Place::Bell, 0.6), cue(0.10, "clank", Place::Bell, 0.0), cue(0.44, "tiles", Place::Tile, 0.4)])
        }
        Act::Breach => {
            let reel = u.shift(0.0, 0.30).sink(0.12).lean(-0.22, 0.0, -0.06).bend(-0.14, 0.0, 0.0).brows(0.40, 0.08).mouth(1.0).lids(0.0).hat(0.30, 0.20, -0.06).reach(L, (-3.0, 2.9, -0.5), (0.3, 0.8, -0.4)).bar((2.95, 2.4, -0.3), -1.1, 1.2);
            let sat = u.shift(0.0, 0.42).sink(0.98).lean(-0.10, 0.0, -0.04).bend(-0.04, 0.0, 0.03).nod(0.08, 0.0, -0.07).foot(L, -1.02, 0.10, -0.62, -0.55).foot(R, 1.06, 0.10, -0.68, -0.55).brows(0.42, 0.03).mouth(0.62).lids(0.42).hat(0.05, 0.17, -0.09).reach(L, (-2.75, 0.72, -0.35), (0.6, 0.0, -0.8)).bar((2.72, 0.84, -0.55), -0.72, -0.085);
            let breath = |k: f32| sat.sink(0.98 + 0.02 * k).nod(0.08 + 0.02 * k, 0.0, -0.07);
            Clip::new(vec![key(0.0, u), hold(0.22, reel), key(0.62, sat), hold(0.80, breath(1.0)), key(1.60, breath(-1.0)), key(2.40, breath(1.0)), hold(3.20, breath(0.0)), key(3.75, u.sink(0.40).shift(0.0, 0.10).lean(0.14, 0.0, 0.0).lids(0.3).bar((2.6, 1.9, -0.9), -0.4, 1.0)), hold(4.30, u)])
                .opens(0.55, 3.55).rings(&[0.10]).cues(vec![cue(0.60, "crash", Place::Ground, 2.6), cue(0.70, "wood", Place::Tip, 0.8), cue(0.66, "tiles", Place::Tile, 0.5)])
        }
        Act::Fall => {
            let w = wreck(0.0);
            let reel = u.shift(0.05, 0.30).sink(0.10).lean(-0.20, 0.0, -0.10).bend(-0.16, 0.0, -0.04).brows(0.42, 0.10).mouth(1.0).lids(0.0).hat(0.28, 0.10, -0.10).mind_the_nest().bar((2.95, 2.6, -0.4), -0.9, 1.5);
            // First things first: the nest.
            let save = u.shift(0.08, 0.26).sink(0.42).lean(0.06, 0.0, -0.12).bend(0.04, 0.0, -0.05).nod(0.0, 0.16, 0.05).brows(0.45, 0.06).lids(0.10).mouth(0.4).eyes(-0.9, 0.7).mind_the_nest().bar((2.90, 1.9, -0.5), -0.8, 0.9);
            Clip::new(vec![key(0.0, u), hold(0.30, reel), key(0.85, save), hold(1.05, save), key(1.12, save.with(n::NEST, 1.0)), key(1.62, w.with(DARK, 0.0).lids(0.3)), hold(1.85, w.sink(1.06).with(DARK, 0.0).lids(0.4)), hold(2.70, w)])
                .rings(&[0.28, 1.70, 2.55]).cues(vec![cue(1.58, "collapse", Place::Ground, 4.0), cue(1.70, "tiles", Place::Tile, 0.8), cue(1.80, "wood", Place::Tip, 1.0)])
        }
        // Nobody rings it. It rings.
        Act::Wreck => Clip::new(vec![key(0.0, wreck(0.0)), key(1.35, wreck(1.0)), key(2.70, wreck(0.0))]).again().rings(&[0.02, 1.37]),
        _ => Clip::new(vec![hold(0.0, u), hold(1.0, u)]).again(),
    }
}

/// Sat down for good, the hat over his eyes. In the hand he still holds up: the nest.
fn wreck(k: f32) -> Stand {
    upright()
        .shift(0.05, 0.55)
        .sink(1.09)
        .lean(-0.13, 0.03, -0.15)
        .bend(-0.03, 0.0, -0.05)
        .nod(0.16, 0.05, -0.06)
        .foot(L, -1.05, 0.13, -0.60, -0.70)
        .foot(R, 1.22, 0.10, -0.70, -0.60)
        .toes(0.30, 0.55)
        .brows(0.12, -0.04)
        .mouth(0.42)
        .lids(1.0)
        .hat(-0.02, -0.17, -0.12)
        .with(DARK, 1.0)
        .with(n::DOORS, 0.72)
        .with(n::NEST, 1.0)
        .reach(L, (-2.62, 1.66 + 0.015 * k, -1.05), (-1.0, 0.0, -0.25))
        .elbow(L, (-0.7, -1.0, 0.3))
        .bar((2.62, 0.62, -0.75), -0.52, -0.062)
}

/// He tolls, and with the same movement he strikes. With somebody under the bell it cannot swing
/// before his arm has come down, and the clause is broken.
fn overhead(late: bool) -> Clip {
    let u = upright();
    let gather = u.shift(0.0, 0.12).sink(0.05).lean(-0.09, -0.08, 0.0).bend(-0.06, -0.12, 0.0).nod(0.04, 0.12, 0.0).brows(-0.20, 0.0).lids(0.10).mouth(0.15).mind_the_nest().bar((2.42, 3.35, -0.80), -0.10, 1.72);
    let top = u.shift(0.0, 0.24).sink(-0.01).lean(-0.17, -0.10, 0.0).bend(-0.15, -0.14, 0.0).nod(0.16, 0.16, 0.0).feet((-1.14, -0.05), (1.16, 0.30)).brows(-0.32, 0.02).lids(0.0).mouth(0.55).mind_the_nest().bar((2.12, 4.88, 0.10), 0.0, 2.22);
    let still = top.bar((2.12, 4.94, 0.16), 0.0, 2.28);
    let mid = u.shift(0.02, -0.02).sink(0.14).lean(0.10, 0.0, 0.0).bend(0.10, 0.04, 0.0).nod(-0.08, 0.0, 0.0).feet((-1.14, 0.20), (1.18, -0.30)).brows(-0.36, 0.0).lids(0.0).mouth(0.9).mind_the_nest().bar((1.98, 3.80, -2.05), 0.14, 0.92);
    let d = down();
    let bounce = d.bar((1.72, 1.06, -2.42), 0.25, -0.090).mouth(0.5);
    let up = u.shift(0.0, 0.0).sink(0.18).lean(0.12, 0.0, 0.0).bend(0.08, 0.0, 0.0).lids(0.2).bar((2.15, 2.2, -1.70), 0.05, 0.75);
    Clip::new(vec![key(0.0, u), key(0.38, gather), hold(0.84, top), hold(1.00, still), key(1.16, mid), hold(1.27, d.mouth(0.8)), key(1.36, bounce), hold(1.48, d), hold(2.95, d.brows(-0.08, 0.02).lids(0.24)), key(3.42, up), hold(3.95, u)])
        .tells(if late { 0.40 } else { 0.36 })
        .hit(1.20, 1.30, Reach::Lane(9.6, 0.85), false)
        .opens(1.50, 2.90)
        .rings(if late { &[1.62] } else { &[0.40] })
        .cues(vec![cue(0.30, "stone", Place::Pivot, 0.0), cue(1.08, "swing", Place::Tip, 0.0), cue(1.26, "crash", Place::Tip, 2.2), cue(1.27, "thud", Place::Grip, 1.4), cue(3.05, "wood", Place::Grip, 0.4)])
}

/// Once round along the ground, for whoever cannot jump, and then down in front of whoever can.
fn sweep() -> Clip {
    let u = upright();
    let draw = u.shift(0.12, 0.06).sink(0.20).lean(0.02, -0.26, -0.03).bend(0.02, -0.40, 0.0).nod(0.0, 0.36, 0.0).feet((-1.14, -0.20), (1.18, 0.25)).brows(-0.24, 0.0).lids(0.10).mind_the_nest().bar((2.75, 1.80, 0.05), -1.55, 0.35);
    let wind = u.shift(0.16, 0.10).sink(0.34).lean(0.06, -0.34, -0.03).bend(0.05, -0.56, 0.0).nod(-0.04, 0.52, 0.0).feet((-1.16, -0.32), (1.20, 0.34)).brows(-0.34, 0.0).lids(0.0).mouth(0.4).mind_the_nest().bar((2.72, 1.02, 0.52), -2.35, -0.075);
    let a = u.shift(0.05, -0.05).sink(0.38).lean(0.14, -0.10, 0.0).bend(0.12, -0.16, 0.0).nod(-0.12, 0.16, 0.0).feet((-1.16, -0.10), (1.20, 0.10)).brows(-0.38, 0.0).lids(0.0).mouth(0.8).mind_the_nest().bar((2.40, 0.92, -1.35), -1.02, -0.082);
    let b = a.lean(0.16, 0.12, 0.0).bend(0.14, 0.16, 0.0).nod(-0.12, -0.18, 0.0).mind_the_nest().bar((1.20, 0.94, -2.35), 0.30, -0.085);
    let c = u.shift(-0.06, -0.05).sink(0.34).lean(0.10, 0.34, 0.0).bend(0.10, 0.50, 0.0).nod(-0.08, -0.50, 0.0).feet((-1.16, 0.14), (1.18, -0.22)).brows(-0.34, 0.0).lids(0.05).mouth(0.4).mind_the_nest().bar((-0.15, 1.05, -2.35), 1.50, -0.055);
    let over = c.sink(0.24).bar((-0.10, 1.50, -2.20), 1.86, 0.12);
    let raise = u.shift(0.0, 0.14).sink(0.06).lean(-0.08, 0.10, 0.0).bend(-0.08, 0.14, 0.0).nod(0.08, -0.12, 0.0).feet((-1.15, 0.12), (1.18, 0.05)).brows(-0.30, 0.02).lids(0.0).mouth(0.5).mind_the_nest().bar((1.72, 4.20, -0.90), 0.75, 1.45);
    let top = u.shift(0.0, 0.22).sink(-0.01).lean(-0.15, 0.0, 0.0).bend(-0.13, 0.0, 0.0).nod(0.14, 0.02, 0.0).feet((-1.15, 0.12), (1.18, 0.20)).brows(-0.34, 0.02).lids(0.0).mouth(0.6).mind_the_nest().bar((2.10, 4.80, 0.05), 0.28, 2.05);
    let d = down();
    let up = u.shift(0.0, 0.0).sink(0.18).lean(0.12, 0.0, 0.0).bend(0.08, 0.0, 0.0).lids(0.2).bar((2.15, 2.2, -1.70), 0.05, 0.75);
    Clip::new(vec![key(0.0, u), key(0.46, draw), hold(0.98, wind), key(1.20, a), key(1.38, b), key(1.60, c), hold(1.90, over), key(2.36, raise), hold(2.70, top), hold(2.94, d.mouth(0.8)), key(3.03, d.bar((1.72, 1.06, -2.42), 0.25, -0.090)), hold(3.14, d), hold(4.62, d.brows(-0.08, 0.02).lids(0.24)), key(5.08, up), hold(5.60, u)])
        .tells(0.42)
        .hit(1.08, 1.62, Reach::Arc(1.8, 9.4, 2.0), true)
        .hit(2.88, 2.97, Reach::Lane(9.6, 0.85), false)
        .opens(3.15, 4.55)
        .rings(&[0.46])
        .cues(vec![cue(0.40, "stone", Place::Pivot, 0.0), cue(0.90, "scrape", Place::Tip, 0.8), cue(1.10, "swing", Place::Tip, 1.2), cue(1.34, "scrape", Place::Tip, 1.4), cue(2.74, "swing", Place::Tip, 0.0), cue(2.93, "crash", Place::Tip, 2.2), cue(2.94, "thud", Place::Grip, 1.4), cue(4.72, "wood", Place::Grip, 0.4)])
}

/// Up goes the barrier, and somebody with it: past the bell, up to his face, and there he sees whom
/// he has caught.
fn lift() -> Clip {
    let u = upright();
    let d = down();
    let heavy = d.sink(0.40).brows(0.10, 0.03).with(SHAKE, 0.012).bar((1.72, 1.02, -2.36), 0.25, -0.112);
    let bell = u.shift(0.0, 0.05).sink(0.24).lean(0.08, 0.02, -0.04).bend(0.06, 0.04, -0.03).nod(0.06, 0.02, 0.0).feet((-1.15, 0.34), (1.18, -0.32)).brows(0.12, 0.05).lids(0.06).mouth(0.12).eyes(0.0, -0.6).mind_the_nest().bar((1.92, 2.58, -1.62), 0.42, 0.075);
    let face = u.shift(0.0, 0.14).sink(0.12).lean(-0.05, 0.0, -0.05).bend(-0.05, 0.02, -0.03).nod(0.05, 0.02, 0.04).feet((-1.15, 0.34), (1.18, -0.32)).brows(0.34, 0.09).lids(0.0).mouth(0.30).eyes(0.05, 0.1).mind_the_nest().bar((2.05, 3.55, -1.18), 0.56, 0.185);
    let stare = face.brows(0.38, 0.11).mouth(0.55).bar((2.05, 3.60, -1.16), 0.57, 0.195);
    let shake = u.shift(0.05, 0.05).sink(0.10).lean(-0.10, -0.10, 0.0).bend(-0.08, -0.18, 0.0).feet((-1.15, 0.34), (1.18, -0.32)).brows(-0.30, 0.0).lids(0.0).mouth(0.9).bar((2.45, 3.75, -0.50), -0.10, 1.10);
    Clip::new(vec![hold(0.0, d), hold(0.40, heavy), key(1.45, bell), hold(2.35, face), hold(3.00, stare), key(3.30, shake), hold(3.95, u)])
        .opens(0.0, 3.05)
        .cues(vec![cue(0.05, "wood", Place::Grip, 0.5), cue(0.45, "stone", Place::Pivot, 0.0), cue(2.40, "puzzled", Place::Mouth, 0.0), cue(3.18, "swing", Place::Tip, 0.0)])
}

/// Three seconds and a bit from a tollhouse to somebody. A tile comes off; he puts it back.
fn rise() -> Clip {
    let u = upright();
    let h = house();
    let k = |s: Stand| s.with(DARK, 0.0);
    let twitch = h.with(DARK, 0.6).with(SHAKE, 0.020).with(n::RAISED, 0.03);
    let awake = k(h).with(SHAKE, 0.010).lids(0.55).brows(0.0, 0.06).mouth(0.05).eyes(0.8, 0.0);
    let yawn = k(h).sink(UP - 0.12).lids(0.75).brows(0.25, 0.07).mouth(0.95).eyes(-0.6, 0.2).lean(-0.03, 0.0, 0.0).reach(L, (-2.55, 0.62, 0.20), (0.3, 0.0, -1.0)).bar((2.12, 1.20, -0.68), -PI * 0.5, 0.0).with(SHAKE, 0.012);
    // Both feet under him, the left hand on the ground, and up.
    let heave = k(h).sink(0.78).shift(0.0, 0.72).lean(0.16, 0.0, 0.0).bend(0.08, 0.0, 0.0).nod(-0.12, 0.0, 0.0).feet((-1.06, 0.02), (0.60, -0.16)).lids(0.10).brows(-0.18, 0.0).mouth(0.10).with(SHAKE, 0.014).with(n::DOORS, 0.05).reach(L, (-2.60, 0.62, -0.75), (0.3, 0.0, -1.0)).bar((2.42, 1.42, -0.95), -1.42, 0.10).with(n::TILE, 0.55);
    let up = |s: Stand| s.elbow(L, (-1.0, -0.7, 0.2));
    let half = up(u.sink(0.42).shift(0.0, 0.34).lean(0.12, 0.0, 0.03).bend(0.05, 0.0, 0.0).nod(-0.04, 0.10, 0.03).feet((-1.12, 0.04), (1.10, -0.04)).lids(0.0).brows(0.32, 0.08).with(n::DOORS, 0.45).eyes(-0.9, 0.9).with(n::TILE, 1.0)).palm(v(-1.95, 3.15, -2.15), (-1.0, 0.0, 0.1)).bar((2.55, 2.05, -1.15), -1.05, 0.62);
    let caught = up(u.sink(0.20).shift(0.0, 0.14).lean(0.04, 0.0, 0.02).nod(0.04, 0.16, 0.04).lids(0.0).brows(0.34, 0.09).eyes(-0.9, 0.5).with(n::DOORS, 1.0).with(n::TILE, 2.0)).palm(v(-1.95, 3.25, -2.15), (-1.0, 0.0, 0.1)).bar((2.42, 2.25, -1.20), -0.55, 1.15);
    let lay = up(caught.sink(0.09).shift(0.0, 0.03).nod(0.02, 0.10, 0.03).lids(0.18).brows(0.05, 0.04)).bar((2.32, 2.32, -1.22), -0.22, 1.47);
    let over = lay.on_hat(tile_at());
    let lay = lay.palm(over + v(0.0, 0.10, -0.10), (-1.0, 0.3, 0.1));
    let put = lay.with(n::TILE, 0.0);
    let pat = put.palm(over + v(-0.02, 0.34, -0.20), (-1.0, 0.4, 0.1));
    Clip::new(vec![
        hold(0.0, h), hold(0.10, twitch), key(0.40, h.with(DARK, 0.0).with(SHAKE, 0.012)), hold(0.72, awake), key(1.10, yawn), key(1.55, heave), key(1.95, half), hold(2.22, caught), key(2.48, lay), hold(2.62, put),
        key(2.74, pat), hold(2.86, put), key(2.98, pat), hold(3.10, put), hold(3.65, u),
    ])
    .rings(&[2.16])
    .cues(vec![
        cue(0.05, "rumble", Place::Ground, 0.8), cue(0.34, "lamp", Place::Mouth, 0.0), cue(0.66, "tiles", Place::Tile, 0.0), cue(0.90, "creak", Place::Mouth, 0.0), cue(1.30, "stone", Place::Ground, 2.6), cue(1.46, "stomp", Place::Foot(0), 1.4),
        cue(1.70, "stomp", Place::Foot(1), 1.6), cue(1.74, "tiles", Place::Tile, 0.2), cue(2.02, "door", Place::Bell, 0.4), cue(2.60, "click", Place::Tile, 0.0), cue(2.86, "click", Place::Tile, 0.0),
    ])
}

/// Paid. He sits down, shuts everything, and the barrier opens by itself.
fn sit() -> Clip {
    let u = upright();
    let h = house();
    let k = |s: Stand| s.with(DARK, 0.0);
    let nod = u.sink(0.14).lean(0.10, 0.0, 0.0).nod(0.10, 0.0, 0.0).lids(0.75).brows(0.10, 0.02).hat(0.24, 0.20, 0.0).elbow(L, (-1.0, -0.7, 0.2)).palm(v(-1.70, 4.42, -1.95), (-1.0, 0.4, 0.1)).bar((2.32, 2.28, -1.22), -0.3, 1.40);
    let back = u.sink(0.60).shift(0.0, 0.62).lean(0.14, 0.0, 0.0).bend(0.05, 0.0, 0.0).nod(-0.08, 0.0, 0.0).feet((-1.08, 0.02), (0.62, -0.14)).lids(0.4).with(n::DOORS, 0.55).reach(L, (-2.50, 0.90, 0.10), (0.3, 0.0, -1.0)).bar((2.42, 1.55, -0.95), -1.35, 0.28);
    let bump = k(h).sink(UP + 0.03).lids(0.5).with(SHAKE, 0.015);
    let shut = k(h).lids(0.40).brows(0.0, 0.03);
    // Next.
    let next = shut.mouth(0.85).lids(0.15).brows(0.0, 0.07);
    let open = shut.bar((2.12, 1.12, -0.68), -PI * 0.5, 1.22);
    Clip::new(vec![key(0.0, u), hold(0.55, nod), key(0.95, nod.hat(0.0, 0.0, 0.0).lids(0.4)), key(1.55, back), hold(2.05, bump), hold(2.30, shut), key(2.52, next), hold(2.80, shut), key(3.55, open), hold(4.00, open.lids(0.9)), hold(4.40, h.bar((2.12, 1.12, -0.68), -PI * 0.5, 1.22))])
        .cues(vec![cue(0.40, "tiles", Place::Tile, 0.0), cue(1.40, "stomp", Place::Foot(1), 1.0), cue(2.02, "crash", Place::Ground, 2.6), cue(2.20, "door", Place::Bell, 0.0), cue(2.46, "next", Place::Mouth, 0.0), cue(2.90, "creak", Place::Pivot, 0.0), cue(4.05, "click", Place::Mouth, 0.0)])
}

// ---------------------------------------------------------------- For whoever builds the bridge

/// The house as it stands there when nobody suspects anything, as a prop: front at +Z, the origin
/// on the ground at the doorstep, the barrier out to -X. Exactly the first picture of him getting up.
pub fn toll_house() -> Mesh {
    let b = body();
    let st = house();
    let solved = b.rig.solve(&st.pose);
    let mut m: Vec<Mat4> = (0..bone::COUNT).map(|i| Mat4::from_rotation_translation(solved.rot[i], solved.pos[i]) * Mat4::from_translation(-b.rig.rest[i])).collect();
    for s in [L, R] {
        for k in [bone::FOOT[s], bone::TOE[s]] {
            let at = st.pose.foot[s] * b.rig.leg_len() + b.rig.rest[k as usize] - b.rig.rest[bone::FOOT[s] as usize];
            m[k as usize] = Mat4::from_translation(at - b.rig.rest[k as usize]);
        }
    }
    m[bone::LIDS as usize] *= Mat4::from_translation(b.rig.rest[bone::LIDS as usize]) * Mat4::from_scale(Vec3::new(1.0, st.pose.lids, 1.0)) * Mat4::from_translation(-b.rig.rest[bone::LIDS as usize]);
    let front = Mat4::from_rotation_y(PI) * Mat4::from_scale(Vec3::splat(S));
    bones(&st, &front, &mut Hung::default(), 0.0, &mut m);
    let mut out = Mesh::default();
    let mut to = vec![u32::MAX; b.mesh.verts.len()];
    // His legs are folded away inside, and what is under the ground stays there.
    let hidden = |j: u8| bone::THIGH.contains(&j) || bone::SHIN.contains(&j) || (BELL..=ROPE + 2).contains(&j);
    for t in b.mesh.idx.chunks_exact(3) {
        let q = [t[0], t[1], t[2]].map(|i| &b.mesh.verts[i as usize]);
        let p = q.map(|x| (front * m[x.joints[0] as usize]).transform_point3(x.v.pos.into()));
        if hidden(q[0].joints[0]) || p.iter().all(|p| p.y < -0.12) {
            continue;
        }
        for (k, i) in t.iter().enumerate() {
            if to[*i as usize] == u32::MAX {
                to[*i as usize] = out.verts.len() as u32;
                let mut x = q[k].v;
                let normal = (front * m[q[k].joints[0] as usize]).transform_vector3(unpack_normal(x.normal)).normalize_or(Vec3::Y);
                x.pos = p[k].into();
                x.normal = pack_normal(normal, 0.0);
                if x.mat[3] > 45 {
                    // Nobody is in: the lights are out.
                    x.mat[3] = 0;
                    for c in &mut x.color[..3] {
                        *c = (*c as f32 * 0.32) as u8;
                    }
                }
                out.verts.push(x);
            }
            out.idx.push(to[*i as usize]);
        }
    }
    out
}

/// What the sleeping house leaves no way through, seen like [`toll_house`]: middle x and z, half
/// width and depth, from which height to which. The first is the house, the second the barrier.
pub const TOLL_WALLS: [([f32; 2], [f32; 2], f32, f32); 4] =
    [([0.0, -1.02], [2.24, 1.46], -2.0, 3.2), ([-6.20, 0.68], [3.95, 0.24], 0.80, 1.38), ([-1.0, 0.68], [0.36, 0.36], 0.65, 1.50), ([-9.72, 0.68], [0.18, 0.18], -1.0, 1.25)];

/// The forked post on the far side of the road in which the barrier rests, its foot at the origin.
/// It stands at (-9.72, 0, 0.68) from the house.
pub fn toll_rest() -> Mesh {
    let mut b = Builder::new();
    chunk(&mut b, v(0.0, 0.10, 0.0), v(0.26, 0.24, 0.26), turn(0.4), 301, &|_| paint(RUBBLE[1]));
    b.with(paint(OAK)).cube(v(0.0, 0.48, 0.0), v(0.105, 0.42, 0.105), 0.02);
    b.with(iron());
    b.cube(v(0.0, 0.86, 0.0), v(0.118, 0.035, 0.118), 0.01);
    b.tube(&[v(0.0, 0.88, -0.02), v(0.0, 0.92, -0.17), v(0.0, 1.04, -0.255), v(0.0, 1.27, -0.285)], &[0.030, 0.030, 0.026, 0.014], 7, 1.0, Vec3::X, true);
    b.tube(&[v(0.0, 0.88, 0.02), v(0.0, 0.92, 0.17), v(0.0, 1.04, 0.255), v(0.0, 1.27, 0.285)], &[0.030, 0.030, 0.026, 0.014], 7, 1.0, Vec3::X, true);
    b.finish()
}
