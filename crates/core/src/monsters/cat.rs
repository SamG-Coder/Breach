//! Memo: black and white, a white moustache, not impressed.
//!
//! He has bones of his own. A [`Posture`] is plain numbers, so that any two of them blend; an [`Act`] is
//! what he is doing, and [`Memo`] is the cat himself, who breathes, blinks, moves an ear and looks at
//! whatever he is told to look at, as far as he thinks it is worth it.
//!
//! ```ignore
//! lib.bodies.push(cat::memo());                       // once
//! let mut cat = Memo::new(Act::Loaf, spot.pos, spot.yaw);
//! cat.look = Some(eye);                               // or None: he looks where he likes
//! cat.act(Act::Stretch);                              // he changes over by himself
//! cat.go(other.pos, other.yaw, Act::Sit);             // walks there in a straight line, sits down
//! cat.step(dt);
//! cat.draw(KEY, mesh, &mut list);
//! ```

use crate::body::{cloth, leather};
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bend, turn};
use crate::scene::{joint, Actor, DrawList, Expression};
use crate::sdf::*;
use crate::sets::pen;
use crate::tailor::{grid, project};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3, Vec4};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const FUR: u32 = 0x37353d;
/// Where the fur is thin, and along the edge of a lid.
const THIN: u32 = 0x62606c;
const WHITE: u32 = 0xf4eee4;
const PINK: u32 = 0xd58c8c;
const COLLAR: u32 = 0xff4b2e;
const YELLOW: u32 = 0xffd75a;

pub mod bone {
    pub const PELVIS: usize = 0;
    pub const LOIN: usize = 1;
    pub const BACK: usize = 2;
    pub const CHEST: usize = 3;
    pub const NECK: usize = 4;
    pub const HEAD: usize = 5;
    pub const JAW: usize = 6;
    pub const EAR: [usize; 2] = [7, 8];
    pub const LID: [usize; 2] = [9, 10];
    pub const LOWER: [usize; 2] = [11, 12];
    pub const PUPIL: [usize; 2] = [13, 14];
    /// First of three for each leg: front left, front right, hind left, hind right.
    pub const LEG: [usize; 4] = [15, 18, 21, 24];
    /// First of six.
    pub const TAIL: usize = 27;
    /// The note on his collar.
    pub const NOTE: usize = 33;
    pub const COUNT: usize = 34;
}
use bone::*;

pub const LINKS: usize = NOTE - TAIL;
const SIDE: [f32; 2] = [-1.0, 1.0];
/// Radius of an eyeball, of which the skull lets the front show.
const EYE: f32 = 0.0265;

// ---------------------------------------------------------------- Bones

/// How he holds himself. Angles in radians: `x` nods, `y` turns to his left, `z` leans his head.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Posture {
    /// Where the hips are, measured from standing.
    pub hips: Vec3,
    pub lean: Vec3,
    /// The bend at the loins, the middle of the back and the chest.
    pub spine: [Vec3; 3],
    pub neck: Vec3,
    pub head: Vec3,
    /// Where the paws are, measured from standing.
    pub paws: [Vec3; 4],
    /// Positive lifts the heel, negative puts it on the floor.
    pub heel: [f32; 4],
    /// Paws that point to the side, knees that do.
    pub swing: [f32; 4],
    pub out: [f32; 4],
    /// 1 draws a leg up into the fur, where nobody sees it.
    pub tuck: [f32; 4],
    /// Every link of the tail, measured from the one before: up, and to his right.
    pub tail: [[f32; 2]; LINKS],
    /// How far below his paws the tail may hang, in metres: 0 on a floor.
    pub drop: f32,
    /// Both ears: laid back, and turned to the side.
    pub ears: [[f32; 2]; 2],
    /// 0 wide open, 0.5 a straight line through the middle, 1 shut.
    pub lids: [f32; 2],
    /// The inner corners come down.
    pub frown: f32,
    /// 0 a slit, 1 round.
    pub pupil: f32,
    /// Where the eyes point: right and up, -1 to 1.
    pub gaze: Vec2,
    pub jaw: f32,
    /// How broad he is behind and in front, 1 being on his feet.
    pub girth: [f32; 2],
}

const NUMS: usize = std::mem::size_of::<Posture>() / 4;

impl Posture {
    pub fn lerp(&self, o: &Posture, t: f32) -> Posture {
        let (a, b): (&[f32; NUMS], &[f32; NUMS]) = (bytemuck::cast_ref(self), bytemuck::cast_ref(o));
        let mut r = [0.0f32; NUMS];
        for i in 0..NUMS {
            r[i] = a[i] + (b[i] - a[i]) * t;
        }
        bytemuck::cast(r)
    }

    /// On all fours.
    pub fn stand() -> Posture {
        Posture {
            hips: Vec3::ZERO,
            lean: Vec3::ZERO,
            spine: [Vec3::ZERO; 3],
            neck: Vec3::ZERO,
            head: Vec3::ZERO,
            paws: [Vec3::ZERO; 4],
            heel: [0.0; 4],
            swing: [0.0; 4],
            out: [0.0; 4],
            tuck: [0.0; 4],
            tail: [[0.10, 0.0], [0.05, 0.02], [0.05, 0.04], [0.10, 0.05], [0.14, 0.06], [0.18, 0.06]],
            drop: 0.0,
            ears: [[0.0, 0.10]; 2],
            lids: [0.40; 2],
            frown: 0.02,
            pupil: 0.34,
            gaze: Vec2::ZERO,
            jaw: 0.0,
            girth: [1.0; 2],
        }
    }

    pub fn sit() -> Posture {
        Posture {
            hips: v(0.0, -0.137, -0.012),
            lean: v(-0.74, 0.0, 0.0),
            spine: [v(-0.08, 0.0, 0.0), v(0.06, 0.0, 0.0), v(0.16, 0.0, 0.0)],
            neck: v(0.0, 0.0, 0.0),
            head: v(0.60, 0.0, 0.0),
            paws: [v(0.014, 0.0, 0.034), v(-0.014, 0.0, 0.034), v(-0.022, 0.0, -0.092), v(0.022, 0.0, -0.092)],
            heel: [0.0, 0.0, -0.84, -0.84],
            swing: [0.0, 0.0, 0.30, -0.30],
            out: [0.0, 0.0, 0.55, 0.55],
            tail: [[0.0, 1.30], [0.0, 0.62], [0.0, 0.44], [0.0, 0.40], [0.05, 0.40], [0.12, 0.42]],
            lids: [0.52; 2],
            girth: [1.16, 1.02],
            ..Posture::stand()
        }
    }

    /// All paws put away.
    pub fn loaf() -> Posture {
        Posture {
            hips: v(0.0, -0.138, -0.012),
            lean: v(-0.08, 0.0, 0.0),
            spine: [v(0.03, 0.0, 0.0), v(0.06, 0.0, 0.0), v(0.02, 0.0, 0.0)],
            neck: v(-0.75, 0.0, 0.0),
            head: v(0.74, 0.0, 0.0),
            paws: [v(0.014, 0.0, 0.040), v(-0.014, 0.0, 0.040), v(-0.018, 0.0, -0.050), v(0.018, 0.0, -0.050)],
            heel: [0.0, 0.0, -0.84, -0.84],
            swing: [0.0, 0.0, 0.15, -0.15],
            out: [0.0, 0.0, 0.42, 0.42],
            tuck: [1.0, 1.0, 0.0, 0.0],
            tail: [[0.0, 1.25], [0.0, 0.62], [0.0, 0.50], [0.0, 0.36], [0.0, 0.28], [0.06, 0.24]],
            lids: [0.58; 2],
            girth: [1.22, 1.20],
            ..Posture::stand()
        }
    }

    /// Asleep, nose to tail.
    pub fn curl() -> Posture {
        Posture {
            hips: v(-0.050, -0.142, -0.060),
            lean: v(0.0, -1.45, 0.0),
            spine: [v(0.0, 0.86, 0.0), v(0.0, 0.88, 0.0), v(0.0, 0.86, 0.0)],
            neck: v(0.55, 0.62, 0.0),
            head: v(-0.18, 0.62, -0.24),
            tuck: [1.0; 4],
            tail: [[0.0, -1.05], [0.0, -0.52], [0.0, -0.50], [0.0, -0.52], [0.04, -0.55], [0.08, -0.55]],
            ears: [[0.20, 0.25], [0.20, 0.25]],
            lids: [1.0; 2],
            frown: 0.0,
            girth: [1.12, 1.10],
            ..Posture::stand()
        }
    }

    /// Bottom up, chest down, both arms as far as they go.
    pub fn stretch() -> Posture {
        Posture {
            hips: v(0.0, 0.020, 0.0),
            lean: v(0.84, 0.0, 0.0),
            spine: [v(0.02, 0.0, 0.0), v(-0.12, 0.0, 0.0), v(-0.36, 0.0, 0.0)],
            neck: v(-0.70, 0.0, 0.0),
            head: v(0.16, 0.0, 0.0),
            paws: [v(0.004, 0.0, -0.105), v(-0.004, 0.0, -0.105), v(0.0, 0.0, 0.012), v(0.0, 0.0, 0.012)],
            heel: [-0.25, -0.25, 0.25, 0.25],
            tail: [[0.80, 0.0], [0.45, 0.04], [0.35, 0.06], [0.05, 0.08], [-0.35, 0.10], [-0.60, 0.12]],
            ears: [[0.45, 0.30]; 2],
            lids: [1.0; 2],
            frown: 0.25,
            ..Posture::stand()
        }
    }

    /// Sitting, with the right one up: he has a point to make.
    pub fn paw() -> Posture {
        let mut p = Posture { head: v(0.54, 0.0, 0.10), hips: v(-0.006, -0.137, -0.012), ..Posture::sit() };
        p.paws[1] = v(-0.006, 0.148, -0.048);
        p.heel[1] = 0.85;
        p.spine[2].z = 0.05;
        p
    }

    /// Sitting, with something of interest on the ceiling.
    pub fn look_up() -> Posture {
        Posture { neck: v(-0.42, 0.0, 0.0), head: v(-0.02, 0.0, 0.06), lids: [0.16; 2], frown: 0.0, pupil: 0.75, ears: [[-0.12, 0.0]; 2], ..Posture::sit() }
    }

    /// A walk that is in no hurry: `phase` in turns of all four, `speed` in metres a second.
    pub fn walk(phase: f32, speed: f32) -> Posture {
        let mut p = Posture::stand();
        let reach = Posture::stride(speed) * 0.62 * 0.5;
        let go = saturate(speed / 0.3);
        // Left hind, left front, right hind, right front.
        for (i, off) in [(0usize, 0.25f32), (1, 0.75), (2, 0.0), (3, 0.5)] {
            let t = (phase + off).rem_euclid(1.0);
            let x = SIDE[i % 2];
            let (z, y, heel) = if t < 0.62 {
                let k = t / 0.62;
                (lerp(-reach, reach, k), 0.0, smoothstep(0.72, 1.0, k) * 0.55)
            } else {
                let k = (t - 0.62) / 0.38;
                (lerp(reach, -reach, ease_in_out(k)), (k * PI).sin() * 0.030, (1.0 - k) * 0.75 - (k * PI).sin() * 0.15)
            };
            // One line of prints, not two.
            p.paws[i] = v(-x * 0.016 * go, y * go, z);
            p.heel[i] = heel * go;
        }
        let (s, c) = (phase * TAU).sin_cos();
        p.hips = v(0.004 * s, 0.003 * (phase * TAU * 2.0).cos() - 0.006, 0.0);
        p.lean = v(0.03, 0.06 * c, 0.05 * s);
        p.spine = [v(0.0, -0.05 * c, -0.03 * s), v(0.0, -0.04 * c, -0.03 * s), v(-0.02, 0.0, -0.04 * s)];
        p.neck = v(0.16, 0.03 * c, 0.0);
        p.head = v(-0.14, 0.03 * c, 0.02 * s);
        // Straight up with a hook at the end: he has decided that this is his flat.
        p.tail = [[0.62, 0.05 * s], [0.42, 0.05 * c], [0.26, 0.06 * c], [0.02, 0.10 * s], [-0.34, 0.12 * s], [-0.52, 0.12 * c]];
        p.lids = [0.34; 2];
        p
    }

    /// How far a full turn of all four paws takes him.
    pub fn stride(speed: f32) -> f32 {
        0.20 + 0.22 * speed.min(1.2)
    }
}

/// Where his joints are while he stands, and where they go from there.
pub struct Bones {
    pub rest: [Vec3; COUNT],
    pub toes: [Vec3; 4],
    pub tip: Vec3,
}

/// The middle of his head, measured from the joint of it.
const SKULL: Vec3 = Vec3::new(0.0, 0.034, -0.030);

impl Default for Bones {
    fn default() -> Self {
        let mut r = [Vec3::ZERO; COUNT];
        r[PELVIS] = v(0.0, 0.215, 0.115);
        r[LOIN] = v(0.0, 0.225, 0.045);
        r[BACK] = v(0.0, 0.225, -0.025);
        r[CHEST] = v(0.0, 0.220, -0.090);
        r[NECK] = v(0.0, 0.243, -0.136);
        r[HEAD] = v(0.0, 0.284, -0.166);
        let c = r[HEAD] + SKULL;
        r[JAW] = c + v(0.0, -0.026, -0.008);
        for (i, x) in SIDE.into_iter().enumerate() {
            r[EAR[i]] = c + v(x * 0.037, 0.034, 0.006);
            for j in [LID[i], LOWER[i], PUPIL[i]] {
                r[j] = c + v(x * 0.0285, 0.0035, -0.0335);
            }
        }
        let mut toes = [Vec3::ZERO; 4];
        for i in 0..4 {
            let x = SIDE[i % 2];
            let l = LEG[i];
            [r[l], r[l + 1], r[l + 2], toes[i]] = if i < 2 {
                [v(x * 0.044, 0.198, -0.100), v(x * 0.049, 0.120, -0.062), v(x * 0.045, 0.040, -0.092), v(x * 0.045, 0.012, -0.115)]
            } else {
                [v(x * 0.046, 0.190, 0.120), v(x * 0.060, 0.115, 0.075), v(x * 0.051, 0.060, 0.150), v(x * 0.051, 0.012, 0.112)]
            };
        }
        let along = v(0.0, -0.22, 0.9755) * 0.047;
        for i in 0..LINKS {
            r[TAIL + i] = v(0.0, 0.225, 0.178) + along * i as f32;
        }
        r[NOTE] = v(0.0, 0.2105, -0.1930);
        Bones { rest: r, toes, tip: r[TAIL + LINKS - 1] + along }
    }
}

/// The eye looks out a little to the side: to the right along the skull, up, and out of it.
fn eye_axes(i: usize) -> (Vec3, Vec3, Vec3) {
    let n = v(SIDE[i] * 0.36, 0.05, -0.93).normalize();
    let s = Vec3::Y.cross(-n).normalize();
    let s = if s.x < 0.0 { -s } else { s };
    (s, n.cross(s) * n.cross(s).y.signum(), n)
}

impl Bones {
    /// What takes every joint from where it was made to where he holds it.
    pub fn solve(&self, p: &Posture) -> [Mat4; COUNT] {
        let r = &self.rest;
        let mut pos = *r;
        let mut rot = [Quat::IDENTITY; COUNT];
        let mut size = [Vec3::ONE; COUNT];
        pos[PELVIS] = r[PELVIS] + p.hips;
        rot[PELVIS] = bend(p.lean);
        for (c, q, b) in [(LOIN, PELVIS, p.spine[0]), (BACK, LOIN, p.spine[1]), (CHEST, BACK, p.spine[2]), (NECK, CHEST, p.neck), (HEAD, NECK, p.head)] {
            pos[c] = pos[q] + rot[q] * (r[c] - r[q]);
            rot[c] = rot[q] * bend(b);
        }
        let mid = (p.girth[0] + p.girth[1]) * 0.5;
        for (b, g) in [(PELVIS, p.girth[0]), (LOIN, lerp(p.girth[0], mid, 0.5)), (BACK, mid), (CHEST, p.girth[1])] {
            size[b] = v(g, 1.0 + (g - 1.0) * 0.15, 1.0);
        }
        let head = |b: usize| pos[HEAD] + rot[HEAD] * (r[b] - r[HEAD]);
        let mut own = [Mat4::IDENTITY; COUNT];
        let (jaw, hd) = (head(JAW), rot[HEAD]);
        pos[JAW] = jaw;
        rot[JAW] = hd * bend(v(p.jaw * 0.62, 0.0, 0.0));
        for i in 0..2 {
            let x = SIDE[i];
            let [back, side] = p.ears[i];
            let ps = [EAR[i], LID[i], LOWER[i], PUPIL[i]].map(|b| pos[HEAD] + hd * (r[b] - r[HEAD]));
            pos[EAR[i]] = ps[0];
            rot[EAR[i]] = hd * Quat::from_rotation_y(-x * side) * Quat::from_rotation_x(back) * Quat::from_rotation_z(-x * back.max(0.0) * 0.45);
            let (s, u, n) = eye_axes(i);
            // The upper lid does the work; the lower one meets it.
            let k = saturate(p.lids[i]);
            let top = if k < 0.5 { lerp(0.98, 0.0, k * 2.0) } else { lerp(0.0, -0.40, k * 2.0 - 1.0) };
            let low = lerp(-0.86, -0.44, smoothstep(0.45, 1.0, k));
            for (j, a, f) in [(LID[i], top, p.frown), (LOWER[i], low, 0.0)] {
                pos[j] = ps[1];
                rot[j] = hd * Quat::from_axis_angle(n, -x * f) * Quat::from_axis_angle(s, a);
            }
            let q = PUPIL[i];
            pos[q] = ps[3];
            rot[q] = hd * Quat::from_rotation_y(-p.gaze.x * 0.30) * Quat::from_axis_angle(s, p.gaze.y * 0.24);
            let f = Mat4::from_mat3(Mat3::from_cols(s, u, s.cross(u)));
            own[q] = f * Mat4::from_scale(v(lerp(0.26, 1.0, p.pupil), lerp(0.94, 1.0, p.pupil), 1.0)) * f.inverse();
        }
        for i in 0..4 {
            let l = LEG[i];
            let body = if i < 2 { CHEST } else { PELVIS };
            let from = r[l] - r[body];
            pos[l] = pos[body] + rot[body] * (from * size[body]);
            // The paw goes where it is told; the ankle follows from its pitch.
            let toe = self.toes[i] + p.paws[i];
            let q = Quat::from_rotation_y(p.swing[i]) * Quat::from_rotation_x(-p.heel[i]);
            let ankle = toe + q * (r[l + 2] - self.toes[i]);
            let (l1, l2) = (r[l].distance(r[l + 1]), r[l + 1].distance(r[l + 2]));
            let ahead = if i < 2 { 1.0 } else { -1.0 };
            let pole = v(SIDE[i % 2] * p.out[i], 0.0, ahead).normalize();
            let d = ankle - pos[l];
            let len = d.length().clamp((l1 - l2).abs() + 0.02, (l1 + l2) * 0.998);
            let dir = d.normalize_or(Vec3::NEG_Y);
            let c = ((l1 * l1 + len * len - l2 * l2) / (2.0 * l1 * len)).clamp(-1.0, 1.0);
            let side = (pole - dir * pole.dot(dir)).normalize_or(Vec3::X);
            pos[l + 1] = pos[l] + (dir * c + side * (1.0 - c * c).sqrt()) * l1;
            pos[l + 2] = pos[l] + dir * len;
            let p0 = Vec3::Z * ahead;
            rot[l] = turn(r[l + 1] - r[l], p0, pos[l + 1] - pos[l], pole);
            rot[l + 1] = turn(r[l + 2] - r[l + 1], p0, pos[l + 2] - pos[l + 1], pole);
            rot[l + 2] = q;
            // Put away: the whole leg shrinks into the shoulder.
            let k = 1.0 - 0.94 * saturate(p.tuck[i]);
            for j in l..l + 3 {
                pos[j] = pos[l] + (pos[j] - pos[l]) * k;
                size[j] = Vec3::splat(k);
            }
        }
        // The note hangs from the collar, whichever way that points.
        pos[NOTE] = pos[NECK] + rot[NECK] * (r[NOTE] - r[NECK]);
        let front = rot[NECK] * Vec3::NEG_Z;
        rot[NOTE] = Quat::from_rotation_y(dir_yaw(front)) * Quat::from_rotation_x(0.16);
        // The tail thinks in directions, not in turns: so it can lie down on whatever he sits on.
        let along = r[TAIL + 1] - r[TAIL];
        let long = along.length();
        let d = rot[PELVIS] * (along / long);
        let own_rise = (along.y / long).asin();
        let (mut rise, mut way) = (d.y.clamp(-1.0, 1.0).asin(), d.x.atan2(d.z));
        let mut at = pos[PELVIS] + rot[PELVIS] * (r[TAIL] - r[PELVIS]);
        for i in 0..LINKS {
            let thick = lerp(0.019, 0.013, i as f32 / LINKS as f32);
            rise += p.tail[i][0];
            way += p.tail[i][1];
            let low = ((thick - p.drop - at.y) / long).clamp(-1.0, 1.0).asin();
            if rise < low {
                rise = low;
            }
            pos[TAIL + i] = at;
            rot[TAIL + i] = Quat::from_rotation_y(way) * Quat::from_rotation_x(own_rise - rise);
            at += v(way.sin() * rise.cos(), rise.sin(), way.cos() * rise.cos()) * long;
        }
        std::array::from_fn(|b| Mat4::from_rotation_translation(rot[b], pos[b]) * own[b] * Mat4::from_scale(size[b]) * Mat4::from_translation(-r[b]))
    }
}

// ---------------------------------------------------------------- What he does

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Stand,
    Sit,
    Loaf,
    Sleep,
    /// In metres a second. He does not run.
    Walk(f32),
    /// Takes three and a half seconds, with a yawn, and then he stands.
    Stretch,
    /// One paw up.
    Paw,
    LookUp,
    /// Asleep until something shines: one eye, a look, and back to sleep, which is his opinion of it.
    Notice,
}

/// How long the thing in the night keeps him awake.
const NOTICE: f32 = 11.0;
const STRETCH: f32 = 3.6;

/// Up at `a`, down again at `b`, each within `w` seconds.
fn between(t: f32, a: f32, b: f32, w: f32) -> f32 {
    smoothstep(a, a + w, t) * (1.0 - smoothstep(b - w, b, t))
}

impl Act {
    /// By name, for scripts and tools.
    pub fn named(name: &str) -> Option<Act> {
        Some(match name {
            "stand" => Act::Stand,
            "sit" => Act::Sit,
            "loaf" => Act::Loaf,
            "sleep" => Act::Sleep,
            "walk" => Act::Walk(0.5),
            "stretch" => Act::Stretch,
            "paw" => Act::Paw,
            "up" => Act::LookUp,
            "notice" => Act::Notice,
            _ => return None,
        })
    }

    /// What comes by itself, and after how long.
    fn then(self) -> Option<(f32, Act)> {
        match self {
            Act::Stretch => Some((STRETCH, Act::Stand)),
            Act::Notice => Some((NOTICE, Act::Sleep)),
            _ => None,
        }
    }

    /// Whether he would turn his head for somebody, 0..1.
    fn cares(self, t: f32) -> f32 {
        match self {
            Act::Sleep | Act::Stretch => 0.0,
            Act::Notice => between(t, 1.6, 8.0, 0.8),
            Act::LookUp => 0.35,
            Act::Walk(_) => 0.5,
            _ => 1.0,
        }
    }

    /// How long it takes him to get into it.
    fn easing(self) -> f32 {
        match self {
            Act::Walk(_) => 0.35,
            Act::Sleep => 1.4,
            Act::Notice => 0.2,
            Act::Paw => 0.30,
            _ => 0.65,
        }
    }

    /// `t` seconds into it; `phase` counts his steps.
    pub fn posture(self, t: f32, phase: f32) -> Posture {
        match self {
            Act::Stand => Posture::stand(),
            Act::Sit => Posture::sit(),
            Act::Loaf => Posture::loaf(),
            Act::Sleep => Posture::curl(),
            Act::Walk(s) => Posture::walk(phase, s),
            Act::Paw => {
                let mut p = Posture::paw();
                // It does not hold quite still. It is a heavy paw.
                p.paws[1].y += 0.004 * (t * 2.6).sin();
                p.heel[1] += 0.10 * (t * 1.7).sin();
                p
            }
            Act::LookUp => Posture::look_up(),
            Act::Stretch => {
                let mut p = Posture::stand().lerp(&Posture::stretch(), between(t, 0.0, STRETCH, 0.8));
                let yawn = between(t, 0.9, 2.7, 0.55);
                p.jaw = yawn;
                p.head.x -= 0.25 * yawn;
                p.neck.x -= 0.10 * yawn;
                p
            }
            Act::Notice => {
                let mut p = Posture::curl();
                // One eye, and an ear.
                let one = between(t, 0.5, 8.6, 0.35);
                p.lids[1] = lerp(1.0, 0.30, one);
                p.ears[1] = [lerp(0.20, -0.10, one), lerp(0.25, -0.10, one)];
                // Then the head.
                let up = between(t, 1.6, 8.2, 0.9);
                p.lids[0] = lerp(1.0, 0.24, smoothstep(0.2, 0.7, up));
                p.ears[0] = [lerp(0.20, -0.12, up), lerp(0.25, -0.05, up)];
                p.neck = p.neck.lerp(v(-0.55, 0.10, 0.0), up);
                p.head = p.head.lerp(v(0.50, 0.05, 0.0), up);
                p.pupil = lerp(0.34, 1.0, one);
                // And then he has seen enough.
                let enough = smoothstep(5.6, 6.6, t);
                p.lids = p.lids.map(|l| l.max(0.54 * enough));
                p.frown = 0.16 * enough;
                p.tail[4][0] += 0.55 * between(t, 5.9, 6.7, 0.25);
                p.tail[5][0] += 0.50 * between(t, 5.9, 6.8, 0.25);
                p
            }
        }
    }
}

/// The cat himself.
#[derive(Clone, Debug)]
pub struct Memo {
    pub at: Vec3,
    /// Which way he faces, like everybody: 0 looks along -Z.
    pub yaw: f32,
    /// What he looks at, in the world.
    pub look: Option<Vec3>,
    /// 0 broad day, 1 the middle of the night: his pupils know.
    pub dark: f32,
    /// How much light his eyes throw back, 0..1.
    pub shine: f32,
    /// How far his tail may hang down: from a sill, 0.25.
    pub drop: f32,
    pub doing: Act,
    /// Seconds since he began.
    pub since: f32,
    from: Posture,
    now: Posture,
    phase: f32,
    /// Where his head is turned to, and what the eyes add.
    turned: Vec2,
    glance: Vec2,
    clock: f32,
    going: Option<(Vec3, f32, Act)>,
}

impl Memo {
    pub fn new(doing: Act, at: Vec3, yaw: f32) -> Memo {
        let now = doing.posture(0.0, 0.0);
        Memo { at, yaw, look: None, dark: 0.0, shine: 0.0, drop: 0.0, doing, since: 10.0, from: now, now, phase: 0.0, turned: Vec2::ZERO, glance: Vec2::ZERO, clock: 0.0, going: None }
    }

    /// Something else now. Again the same is no news to him.
    pub fn act(&mut self, a: Act) {
        self.going = None;
        self.change(a);
    }
    fn change(&mut self, a: Act) {
        if a != self.doing {
            (self.from, self.doing, self.since) = (self.now, a, 0.0);
        }
    }

    /// Walks there in a straight line, turns to `yaw`, and then does `then`. Mind the furniture.
    pub fn go(&mut self, to: Vec3, yaw: f32, then: Act) {
        self.going = Some((to, yaw, then));
        self.change(Act::Walk(0.5));
    }
    pub fn busy(&self) -> bool {
        self.going.is_some() || self.doing.then().is_some_and(|t| self.since < t.0)
    }
    /// Where his nose is, roughly.
    pub fn face(&self) -> Vec3 {
        let b = Bones::default();
        let m = Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw), self.at) * b.solve(&self.now)[HEAD];
        m.transform_point3(b.rest[HEAD] + SKULL + v(0.0, 0.0, -0.05))
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.since += dt;
        if let Some((to, yaw, then)) = self.going {
            let d = flat(to - self.at);
            let far = d.length();
            if far > 0.05 {
                let off = wrap_angle(dir_yaw(d) - self.yaw);
                self.yaw += off.clamp(-4.0 * dt, 4.0 * dt);
                let step = (0.5 * dt * saturate(off.cos())).min(far);
                self.at += yaw_dir(self.yaw) * step * smoothstep(0.0, 0.25, self.since.max(0.05));
                self.at.y = damp(self.at.y, to.y, 10.0, dt);
            } else {
                let off = wrap_angle(yaw - self.yaw);
                self.yaw += off.clamp(-3.0 * dt, 3.0 * dt);
                if off.abs() < 0.05 {
                    (self.at, self.going) = (to, None);
                    self.change(then);
                }
            }
        }
        if let Some((len, next)) = self.doing.then() {
            if self.since >= len {
                self.change(next);
            }
        }
        if let Act::Walk(s) = self.doing {
            self.phase += s * dt / Posture::stride(s);
        }

        let t = self.since;
        let mut p = self.from.lerp(&self.doing.posture(t, self.phase), ease_in_out(saturate(t / self.doing.easing())));
        p.drop = p.drop.max(self.drop);

        // ---- Whom he looks at, and how much of it is the neck
        let cares = self.doing.cares(t);
        let mut want = Vec2::ZERO;
        if let Some(it) = self.look.filter(|_| cares > 0.0) {
            let b = Bones::default();
            let m = b.solve(&p)[HEAD];
            let from = m.transform_point3(b.rest[HEAD] + SKULL);
            let q = Quat::from_rotation_y(-self.yaw) * (it - self.at) - from;
            // The way the face would point by itself.
            let own = m.transform_vector3(Vec3::NEG_Z);
            let to = wrap_angle(dir_yaw(q) - dir_yaw(own));
            let up = q.y.atan2(flat(q).length()) - own.y.clamp(-1.0, 1.0).asin();
            if to.abs() < 2.0 {
                want = Vec2::new(to.clamp(-1.15, 1.15), up.clamp(-0.55, 0.85)) * cares;
            }
        }
        self.glance = (want - self.turned).clamp_length_max(0.5);
        self.turned += (want - self.turned) * (1.0 - (-dt * 5.0).exp());
        p.neck += v(-self.turned.y * 0.35, self.turned.x * 0.40, 0.0);
        p.head += v(-self.turned.y * 0.65, self.turned.x * 0.60, -self.turned.x * 0.10);
        p.gaze += Vec2::new(-self.glance.x, self.glance.y) * 2.0;

        // ---- What goes on by itself
        let c = self.clock;
        let asleep = saturate((p.lids[0] + p.lids[1]) * 0.5 * 4.0 - 3.0) * f32::from(self.doing != Act::Stretch);
        let breath = (c * lerp(2.1, 1.25, asleep)).sin();
        p.girth[1] *= 1.0 + breath * lerp(0.010, 0.030, asleep);
        p.girth[0] *= 1.0 + breath * lerp(0.006, 0.018, asleep);
        p.hips.y += breath * 0.0008;
        // A slow blink now and then: from him that is a compliment.
        let blink = between(c.rem_euclid(6.7), 6.0, 6.7, 0.22).max(between(c.rem_euclid(17.3), 9.1, 9.5, 0.12));
        // One ear hears something.
        let hear = |k: f32, o: f32| between((c + o).rem_euclid(k), 0.0, 0.34, 0.09);
        for i in 0..2 {
            p.lids[i] = lerp(p.lids[i], 1.0, blink * (1.0 - asleep));
            let h = hear([7.9, 5.3][i], [1.0, 3.1][i]);
            p.ears[i][0] += 0.30 * h;
            p.ears[i][1] += 0.45 * h;
        }
        // And the end of the tail has a life of its own.
        let idle = if matches!(self.doing, Act::Walk(_) | Act::Stretch) { 0.0 } else { lerp(1.0, 0.25, asleep) };
        let flick = between(c.rem_euclid(4.3), 0.4, 1.5, 0.35) + 0.6 * between(c.rem_euclid(4.3), 1.6, 2.3, 0.25);
        p.tail[3][0] += 0.10 * flick * idle;
        p.tail[4][0] += 0.34 * flick * idle;
        p.tail[5][0] += 0.42 * flick * idle;
        p.tail[5][1] += 0.10 * (c * 1.3).sin() * idle;
        p.pupil = lerp(p.pupil, 1.0, self.dark * 0.85);
        self.now = p;
    }

    pub fn draw(&self, key: u32, mesh: u16, list: &mut DrawList) {
        let start = list.joints.len() as u32;
        let world = Mat4::from_rotation_translation(Quat::from_rotation_y(self.yaw), self.at);
        list.joints.extend(Bones::default().solve(&self.now).iter().map(|m| joint(&(world * *m))));
        list.actors.push(Actor {
            key,
            mesh,
            joints: (start, COUNT as u32),
            tint: Vec3::ONE,
            spectral: 0.0,
            dissolve: 0.0,
            // Below nothing it dims whatever shines by itself, and that is his eyes.
            flash: -lerp(0.62, 0.0, self.shine),
            glow: Vec3::ONE,
            rim: 0.0,
            aura: Vec4::ZERO,
            center: self.at + Vec3::Y * 0.2,
            radius: 0.6,
            face: Expression::default(),
        });
    }
}

// ---------------------------------------------------------------- What he is made of

/// Which joints of a row a point hangs on: `s` counts from the first, and halfway along a bone
/// it belongs to that one alone.
fn along(s: f32, first: usize, n: usize) -> ([u8; 4], [u8; 4]) {
    let s = (s - 0.5).clamp(0.0, n as f32 - 1.0);
    let k = (s as usize).min(n - 1);
    let y = smoothstep(0.0, 1.0, s - k as f32);
    if k + 1 >= n || y <= 0.0 { pack_weights(&[((first + k) as u8, 1.0)]) } else { pack_weights(&[((first + k) as u8, 1.0 - y), ((first + k + 1) as u8, y)]) }
}

/// How far along the spine a point lies, in bones.
fn along_spine(r: &[Vec3; COUNT], p: Vec3) -> f32 {
    let mut best = (f32::MAX, 0.0);
    for i in PELVIS..HEAD {
        let (a, b) = (r[i], r[i + 1]);
        let mut t = (p - a).dot(b - a) / (b - a).length_squared();
        if i > PELVIS {
            t = t.max(0.0);
        }
        if i + 1 < HEAD {
            t = t.min(1.0);
        }
        let d = p.distance_squared(a.lerp(b, t));
        if d < best.0 {
            best = (d, i as f32 + t);
        }
    }
    best.1
}

/// A patch of colour that lies on the fur like a cushion: along `path`, `half` as wide on each side.
fn patch(b: &mut Builder, f: &Field, path: &[Vec3], half: &dyn Fn(f32) -> f32, high: f32, away: Vec3) {
    let n = 18;
    let at: Vec<Vec3> = (0..=n).map(|i| project(f, curve(path, i as f32 / n as f32)).0).collect();
    let rows: Vec<Vec<Vec3>> = (0..=n)
        .map(|i| {
            let d = (at[(i + 1).min(n)] - at[i.saturating_sub(1)]).normalize_or(Vec3::X);
            let out = f.normal(at[i], 0.004);
            let side = out.cross(d).normalize_or(Vec3::Y);
            let w = half(i as f32 / n as f32);
            (-4..=4)
                .map(|j| {
                    let k = j as f32 / 4.0;
                    let (p, o) = project(f, at[i] + side * k * w);
                    p + o * (high * (w / 0.009).min(1.0) * (1.0 - k * k * k * k) - 0.0007 * k * k)
                })
                .collect()
        })
        .collect();
    grid(b, &rows, &|p| p - away);
}

/// Memo. About forty thousand triangles, every one of them unimpressed.
pub fn memo() -> SkinMesh {
    let bones = Bones::default();
    let r = bones.rest;
    let uv = |_: u8| (v(0.0, 0.2, 0.0), Vec3::Z, 0.05);
    let id = Quat::IDENTITY;
    let mut m = SkinMesh::default();

    // ---- Body: a pear that somebody has put on its side.
    let mut f = Field::default();
    f.ball(0, v(0.0, 0.200, 0.120), v(0.066, 0.068, 0.078), 0.05);
    f.ball(0, v(0.0, 0.190, 0.022), v(0.073, 0.073, 0.112), 0.06);
    f.ball(0, v(0.0, 0.202, -0.082), v(0.064, 0.076, 0.076), 0.06);
    f.limb(0, v(0.0, 0.226, -0.120), v(0.0, 0.290, -0.176), 0.058, 0.044, 0.05);
    let bib = |p: Vec3| {
        let front = smoothstep(-0.040, -0.130, p.z);
        lerp(0.034, 0.041, front) + 0.007 * ((p.z - p.y) * 95.0).sin().abs() * (1.0 - 0.4 * front)
    };
    // The collar sits here; what lies above it belongs to the face and is black.
    let (mid, axis) = (v(0.0, 0.254, -0.146), v(0.0, 0.064, -0.056).normalize());
    let white = move |p: Vec3, n: Vec3| p.x.abs() < bib(p) && -n.z * 0.75 - n.y * 0.85 > 0.42 && p.z < 0.105 && (p - mid).dot(axis) < 0.0;
    let mut body = garment(&f, &f, 0.0050, 0.05, &uv, None, &|p, n| cloth(if white(p, n) { WHITE } else { FUR }));
    for x in &mut body.verts {
        (x.joints, x.weights) = along(along_spine(&r, x.v.pos.into()), PELVIS, 6);
    }
    m.append(body);
    // The shirt front: rows of locks, each over the next.
    let mut g = Rng::new(5);
    let mut fur = Builder::new();
    let mut owner = vec![];
    for (y, z, n, w) in [(0.146f32, -0.150f32, 3usize, 0.020f32), (0.166, -0.165, 4, 0.026), (0.187, -0.180, 5, 0.030), (0.206, -0.188, 4, 0.028)] {
        for i in 0..n {
            let x = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * w;
            let (p, o) = project(&f, v(x, y, z));
            let d = v(x * 7.0, -1.0, 0.10);
            let d = (d - o * d.dot(o) * 0.75).normalize();
            fur.with(cloth(WHITE).tint(1.0 - 0.05 * g.f()));
            let start = fur.mesh.verts.len();
            fur.tuft(p - o * 0.0045 - d * 0.004, d, o, 0.034 * g.range(0.9, 1.12), 0.0105, 0.12);
            owner.extend(std::iter::repeat_n(along(along_spine(&r, p), PELVIS, 6), fur.mesh.verts.len() - start));
        }
    }
    let mut t = fur.finish().rigid(0);
    for (x, o) in t.verts.iter_mut().zip(owner) {
        (x.joints, x.weights) = o;
    }
    let from = m.verts.len();
    m.append(t);
    m.pen(from, 0.45);

    // ---- A collar, and on it a yellow note with his name.
    let mut c = Builder::new();
    let ring: Vec<Vec3> = (0..=40)
        .map(|i| {
            let a = i as f32 / 40.0 * TAU;
            let o = Vec3::X * a.cos() + axis.cross(Vec3::X) * a.sin();
            let (p, n) = project(&f, mid + o * 0.06);
            p + n * 0.0016
        })
        .collect();
    c.with(leather(COLLAR));
    let rows: Vec<Vec<Vec3>> = ring
        .iter()
        .map(|p| {
            let o = (*p - mid - axis * (*p - mid).dot(axis)).normalize();
            [(-1.0f32, -0.004f32), (-0.92, 0.0012), (-0.5, 0.0022), (0.5, 0.0022), (0.92, 0.0012), (1.0, -0.004)].iter().map(|(a, h)| *p + axis * *a * 0.0058 + o * *h).collect()
        })
        .collect();
    grid(&mut c, &rows, &|p| p - mid - axis * (p - mid).dot(axis));
    let mut t = c.finish().rigid(0);
    for x in &mut t.verts {
        (x.joints, x.weights) = along(along_spine(&r, x.v.pos.into()), PELVIS, 6);
    }
    let from = m.verts.len();
    m.append(t);
    m.pen(from, 0.6);
    let mut c = Builder::new();
    let front = r[NOTE];
    c.with(Mat { metal: 1.0, ..Mat::hex(0xd9dde4, layer::NONE, 0.3) });
    let hoop: Vec<Vec3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; front + v(0.0, -0.0065, -0.0058) + v(0.0, a.cos() * 0.0058, a.sin() * 0.0058) }).collect();
    c.tube(&hoop, &[0.0011; 13], 6, 1.0, Vec3::X, false);
    // It curls at the bottom, as they do.
    let hang = |k: f32, x: f32| front + v(x * 0.0125, -0.0110 - 0.0245 * k, -0.0072 - 0.0055 * k * k);
    for (s, n) in [(1.0f32, Vec3::NEG_Z), (-1.0, Vec3::Z)] {
        c.with(cloth(YELLOW).tint(if s > 0.0 { 1.0 } else { 0.8 }));
        let rows: Vec<Vec<Vec3>> = (0..=6).map(|i| (0..=2).map(|j| hang(i as f32 / 6.0, j as f32 - 1.0) + v(0.0, 0.0, -0.0004 * s)).collect()).collect();
        grid(&mut c, &rows, &|_| n);
    }
    c.at(hang(0.52, 0.0) + v(0.0, 0.0, -0.0010), Quat::from_rotation_y(PI) * Quat::from_rotation_x(0.10));
    c.with(cloth(FUR));
    pen::write(&mut c, "MEMO", 0.0062, 0.17);
    c.pop();
    let from = m.verts.len();
    m.append(c.finish().rigid(NOTE as u8));
    m.pen(from, 0.35);

    // ---- Legs, each a thing of its own that ends inside of him.
    for i in 0..4 {
        let x = SIDE[i % 2];
        let l = LEG[i];
        let (a, k, w, t) = (r[l], r[l + 1], r[l + 2], bones.toes[i]);
        let j = l as u8;
        let mut f = Field::default();
        if i < 2 {
            f.ball(j, a + v(-x * 0.006, -0.022, 0.006), v(0.027, 0.052, 0.038), 0.02);
            f.limb(j, a, k, 0.026, 0.0215, 0.02);
            f.limb(j + 1, k, w, 0.0205, 0.0165, 0.015);
        } else {
            f.ball_rot(j, a + v(x * 0.002, -0.030, -0.014), v(0.034, 0.066, 0.052), Quat::from_rotation_x(0.45), 0.02);
            f.limb(j, a.lerp(k, 0.3), k, 0.040, 0.028, 0.03);
            f.limb(j + 1, k, w, 0.026, 0.0155, 0.02);
        }
        f.limb(j + 2, w, t + v(0.0, 0.004, 0.006), 0.0160, 0.0165, 0.012);
        f.ball(j + 2, t + v(0.0, 0.003, -0.003), v(0.0225, 0.0165, 0.0260), 0.012);
        for (s, o) in [(-0.0145f32, 0.004f32), (-0.005, 0.0), (0.005, 0.0), (0.0145, 0.004)] {
            f.ball(j + 2, t + v(s, -0.001, -0.0205 + o), v(0.0072, 0.0100, 0.0105), 0.0035);
        }
        f.carve_block(v(t.x, -0.2, t.z), v(0.08, 0.2, 0.12), id, 0.003);
        let boot = if i < 2 { 0.050 } else { 0.056 };
        let paint = |p: Vec3, _: Vec3| {
            let edge = boot + 0.0050 * ((p.x - t.x).atan2(p.z - w.z) * 4.0).sin();
            // The hock of a hind leg sticks out behind: white only as far as the foot goes.
            cloth(if p.y < edge && (i < 2 || p.z < w.z + 0.012) { WHITE } else { FUR })
        };
        m.append(garment(&f, &f, 0.0042, 0.010, &uv, None, &paint));
        // Clefts between the toes.
        let mut b = Builder::new();
        b.with(cloth(0x8d8798));
        for s in [-0.0100f32, 0.0, 0.0100] {
            let p = |y: f32, z: f32| project(&f, t + v(s, y, z)).0 + v(0.0, 0.0001, -0.0001);
            b.tube(&[p(0.012, -0.022), p(0.006, -0.034), p(-0.006, -0.036)], &[0.0002, 0.0010, 0.0008], 5, 0.6, Vec3::Y, false);
        }
        let from = m.verts.len();
        m.append(b.finish().rigid(j + 2));
        m.pen(from, 0.0);
    }

    // ---- Tail: a thick one, with a white end.
    let mut b = Builder::new();
    let (root, tip) = (r[TAIL], bones.tip);
    let at = |t: f32| root.lerp(tip, t);
    let thick = |t: f32| (0.0185 - 0.0045 * t + 0.0022 * (t * PI).sin()) * (1.0 - ((t - 0.95) / 0.05).max(0.0).powi(2)).max(0.0002).sqrt();
    let cut = 0.72;
    for (from, to, n, c) in [(-0.09f32, cut, 28, FUR), (cut, 1.0, 22, WHITE)] {
        b.with(cloth(c));
        let ts: Vec<f32> = (0..=n).map(|i| lerp(from, to, i as f32 / n as f32)).collect();
        b.tube(&ts.iter().map(|t| at(*t)).collect::<Vec<_>>(), &ts.iter().map(|t| thick(t.max(0.0))).collect::<Vec<_>>(), 14, 1.0, Vec3::X, true);
    }
    // Where black meets white the hair does not stop all at once.
    let d = (tip - root).normalize();
    let up = d.cross(Vec3::X).normalize();
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU;
        let o = Vec3::X * a.cos() + up * a.sin();
        b.with(cloth(FUR));
        b.tuft(at(cut - 0.055) + o * (thick(cut) - 0.0045), d, o, 0.034, 0.0075, -0.03);
    }
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        let o = Vec3::X * a.cos() + up * a.sin();
        b.with(cloth(WHITE));
        b.tuft(at(0.90) + o * 0.0085, d, o, 0.040, 0.0085, -0.16);
    }
    let mut t = b.finish().rigid(0);
    for x in &mut t.verts {
        let s = (Vec3::from(x.v.pos) - root).dot(d) / root.distance(tip) * LINKS as f32;
        (x.joints, x.weights) = along(s, TAIL, LINKS);
    }
    m.append(t);

    head(&mut m, &r);
    m.ink();
    m
}

/// The part of him that people remember.
fn head(m: &mut SkinMesh, r: &[Vec3; COUNT]) {
    let c = r[HEAD] + SKULL;
    let hd = HEAD as u8;
    let uv = |_: u8| (v(0.0, 0.3, 0.0), Vec3::Z, 0.05);
    let mut f = Field::default();
    f.ball(hd, c, v(0.062, 0.051, 0.057), 0.01);
    f.ball(hd, c + v(0.0, 0.022, 0.004), v(0.050, 0.034, 0.046), 0.02);
    for x in SIDE {
        // Jowls of a cat who has never missed a meal, and a brow that weighs something.
        f.ball(hd, c + v(x * 0.034, -0.018, -0.008), v(0.037, 0.032, 0.039), 0.022);
        f.ball_rot(hd, c + v(x * 0.029, 0.026, -0.036), v(0.023, 0.010, 0.017), Quat::from_rotation_z(-x * 0.10), 0.014);
    }
    f.ball(hd, c + v(0.0, -0.016, -0.044), v(0.030, 0.021, 0.025), 0.016);
    f.limb(hd, c + v(0.0, 0.020, -0.048), c + v(0.0, -0.006, -0.064), 0.012, 0.0095, 0.014);
    // The second chin.
    f.ball(hd, c + v(0.0, -0.043, 0.000), v(0.040, 0.020, 0.036), 0.020);
    // ---- Jaw: a black chin under all that white. What it covers when it is shut is the mouth.
    let j = r[JAW];
    let mut jaw = Field::default();
    jaw.limb(JAW as u8, j + v(0.0, -0.0065, -0.010), j + v(0.0, -0.0088, -0.0430), 0.0150, 0.0122, 0.01);
    m.append(garment(&f, &f, 0.0033, 0.02, &uv, None, &|p, _| cloth(if jaw.eval(p) < -0.0012 { 0x8f3b46 } else { FUR })));
    m.append(garment(&jaw, &jaw, 0.0026, 0.02, &uv, None, &|p, n| if f.eval(p) < -0.0008 || n.y > 0.60 && p.z < j.z - 0.014 { cloth(0xe58f93) } else { cloth(FUR) }));

    // ---- Moustache: two pads, and what grows out of them.
    let mut pads = Field::default();
    for x in SIDE {
        pads.ball(hd, c + v(x * 0.0118, -0.0190, -0.0635), v(0.0150, 0.0112, 0.0125), 0.004);
        pads.ball(hd, c + v(x * 0.0185, -0.0222, -0.0585), v(0.0135, 0.0105, 0.0115), 0.007);
    }
    m.append(garment(&pads, &pads, 0.0022, 0.02, &uv, None, &|_, _| cloth(WHITE)));
    let mut b = Builder::new();
    b.with(cloth(WHITE));
    for x in SIDE {
        // It hangs: a walrus, not a villain.
        let path = [v(x * 0.012, -0.0170, -0.070), v(x * 0.027, -0.0185, -0.062), v(x * 0.041, -0.0250, -0.049), v(x * 0.050, -0.0360, -0.037), v(x * 0.0530, -0.0500, -0.027)].map(|p| c + p);
        patch(&mut b, &f, &path, &|t| 0.0098 * (1.0 - smoothstep(0.34, 1.0, t)).powf(0.8) + 0.0003, 0.0034, c + v(0.0, 0.0, 0.02));
    }
    let from = m.verts.len();
    m.append(b.finish().rigid(hd));
    m.pen(from, 0.55);

    // ---- Nose, fangs, whiskers.
    let mut b = Builder::new();
    b.with(leather(PINK));
    b.push(Mat4::from_translation(c + v(0.0, -0.0088, -0.0735)));
    b.blob(3, |d| {
        let low = saturate(0.5 - d.y * 0.8);
        v(d.x * 0.0072 * (1.0 - 0.55 * low), d.y * 0.0046, d.z * 0.0052)
    });
    b.pop();
    b.with(cloth(0x23253a));
    b.tube(&[c + v(0.0, -0.0128, -0.0765), c + v(0.0, -0.0175, -0.0752), c + v(0.0, -0.0250, -0.0700)], &[0.0011, 0.0010, 0.0008], 6, 1.0, Vec3::X, false);
    let from = m.verts.len();
    m.append(b.finish().rigid(hd));
    m.pen(from, 0.25);
    let mut b = Builder::new();
    b.with(cloth(0xfffaf0));
    for x in SIDE {
        let p = c + v(x * 0.0105, -0.0270, -0.0600);
        b.tube(&[p, p + v(0.0, -0.0045, -0.0004), p + v(-x * 0.0004, -0.0085, 0.0006)], &[0.0021, 0.0016, 0.0002], 6, 1.0, Vec3::X, false);
        for (y, z, up, long) in [(-0.0150f32, -0.0640f32, 0.10f32, 0.070f32), (-0.0190, -0.0650, -0.10, 0.074), (-0.0230, -0.0630, -0.34, 0.066)] {
            let p = c + v(x * 0.0215, y, z);
            let d = v(x * 1.0, up, -0.10).normalize();
            let pts: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; p + d * long * t + v(0.0, -0.016 * t * t, 0.022 * t * t) }).collect();
            let rad: Vec<f32> = (0..=6).map(|i| lerp(0.00085, 0.00015, i as f32 / 6.0)).collect();
            b.tube(&pts, &rad, 5, 1.0, Vec3::Y, false);
        }
        for (dx, long) in [(0.0f32, 0.034f32), (0.008, 0.028)] {
            let p = project(&f, c + v(x * (0.026 + dx), 0.040, -0.040)).0;
            let d = v(x * (0.35 + dx * 30.0), 1.0, -0.35).normalize();
            let pts: Vec<Vec3> = (0..=5).map(|i| { let t = i as f32 / 5.0; p + d * long * t + v(x * 0.010 * t * t, -0.006 * t * t, 0.006 * t * t) }).collect();
            let rad: Vec<f32> = (0..=5).map(|i| lerp(0.0007, 0.00015, i as f32 / 5.0)).collect();
            b.tube(&pts, &rad, 5, 1.0, Vec3::Z, false);
        }
    }
    let from = m.verts.len();
    m.append(b.finish().rigid(hd));
    m.pen(from, 0.0);

    // ---- Tufts on the cheeks.
    let mut b = Builder::new();
    b.with(cloth(FUR));
    for x in SIDE {
        for (y, z, long, dy) in [(-0.008f32, 0.004f32, 0.026f32, -0.30f32), (-0.020, -0.002, 0.030, -0.55), (-0.032, -0.006, 0.026, -0.85)] {
            let (p, o) = project(&f, c + v(x * 0.09, y, z));
            let d = v(x * 0.62, dy, 0.55);
            let d = (d - o * d.dot(o) * 0.45).normalize();
            b.tuft(p - o * 0.0050 - d * 0.005, d, o, long, 0.0092, 0.05);
        }
    }
    m.append(b.finish().rigid(hd));

    for i in 0..2 {
        let x = SIDE[i];
        // ---- Ears: a cone with the front cut out of it.
        let e = r[EAR[i]];
        let mut b = Builder::new();
        let up = v(x * 0.30, 1.0, 0.06).normalize();
        let face = (v(x * 0.34, 0.0, -1.0) - up * v(x * 0.34, 0.0, -1.0).dot(up)).normalize();
        let wide = up.cross(face).normalize();
        let shape = |t: f32, a: f32, deep: f32, inset: f32| {
            let w = 0.0265 * (1.0 - t.powf(1.35)).max(0.0) - inset * (1.0 - t);
            e - up * 0.010 + up * (0.062 * t) + wide * w * a.sin() - face * w * a.cos() * deep
        };
        for (deep, inset, front) in [(0.62f32, 0.0f32, false), (0.34, 0.0016, true)] {
            let rows: Vec<Vec<Vec3>> = (0..=12).map(|i| (0..=12).map(|j| shape(i as f32 / 12.0, (j as f32 / 12.0 - 0.5) * PI, deep, inset)).collect()).collect();
            b.with(cloth(if front { 0xa8686e } else { FUR }));
            grid(&mut b, &rows, &|_| if front { face } else { -face });
        }
        // The rim, which is what one sees of it in a drawing.
        for a in [-0.5f32, 0.5] {
            let pts: Vec<Vec3> = (0..=12).map(|i| shape(i as f32 / 12.0, a * PI, 0.4, 0.0004)).collect();
            b.with(cloth(FUR));
            b.tube(&pts, &(0..=12).map(|i| lerp(0.0030, 0.0016, i as f32 / 12.0)).collect::<Vec<_>>(), 7, 1.0, face, true);
        }
        // Hair in it.
        b.with(cloth(0xcfc8cf));
        let inner = -wide * wide.x.signum() * x;
        for (k, long) in [(0.55f32, 0.026f32), (0.20, 0.030), (-0.15, 0.024)] {
            let p = e - up * 0.004 + inner * k * 0.020 + face * 0.002;
            b.tuft(p, up * 0.9 + v(-x * 0.25, 0.0, 0.0) + face * 0.10, face, long, 0.0050, 0.05);
        }
        m.append(b.finish().rigid(EAR[i] as u8));

        // ---- Eyes: a ball, a pupil, and two lids that slide over it.
        let (s, u, n) = eye_axes(i);
        let o = r[LID[i]];
        let ball = |a: f32, el: f32, r: f32| o + (n * a.cos() * el.cos() + s * a.sin() * el.cos() + u * el.sin()) * r;
        let mut b = Builder::new();
        let ring = |b: &mut Builder, t0: f32, t1: f32, c0: Mat, c1: Mat| {
            let k = 36;
            let p = |t: f32, a: f32| o + (n * t.cos() + (s * a.cos() + u * a.sin()) * t.sin()) * EYE;
            for j in 0..k {
                let (a0, a1) = (j as f32 / k as f32 * TAU, (j + 1) as f32 / k as f32 * TAU);
                let mut id = [0u32; 4];
                for (q, (t, a, c)) in [(t0, a0, c0), (t1, a0, c1), (t1, a1, c1), (t0, a1, c0)].into_iter().enumerate() {
                    // Darker above, where the lid throws its shade.
                    b.with(c.tint(1.0 - 0.45 * smoothstep(0.15, 0.55, t.sin() * a.sin())));
                    let at = p(t, a);
                    id[q] = b.vert(at, (at - o).normalize(), Vec2::ZERO);
                }
                let [q0, q1, q2, q3] = id;
                let [a, d, e] = [q0, q1, q2].map(|q| Vec3::from(b.mesh.verts[q as usize].pos));
                if (d - a).cross(e - a).dot(n) > 0.0 {
                    b.quad_idx(q0, q1, q2, q3);
                } else {
                    b.quad_idx(q0, q3, q2, q1);
                }
            }
        };
        let iris = |c: u32| Mat { emissive: 1.25, ..Mat::hex(c, layer::NONE, 0.5) };
        for (t0, t1, c0, c1) in [(0.0f32, 0.18f32, 0xf0dc58, 0xf0dc58), (0.18, 0.42, 0xf0dc58, 0xb8bc3e), (0.42, 0.60, 0xb8bc3e, 0x8a962e)] {
            ring(&mut b, t0, t1, iris(c0), iris(c1));
        }
        ring(&mut b, 0.60, 0.63, cloth(0x20222f), cloth(0x20222f));
        ring(&mut b, 0.63, 1.30, cloth(0x20222f), cloth(0x20222f));
        // A small window in it, as long as the lid is up.
        b.with(cloth(0xffffff));
        let spot = |a: f32, e: f32, w: f32, b: &mut Builder| {
            let p = ball(a, e, EYE + 0.0021);
            let mid = b.vert(p, n, Vec2::ZERO);
            let k: Vec<u32> = (0..12).map(|j| { let q = j as f32 / 12.0 * TAU; b.vert(p + s * q.cos() * w + u * q.sin() * w, n, Vec2::ZERO) }).collect();
            for j in 0..12 {
                b.tri(mid, k[j], k[(j + 1) % 12]);
                b.tri(mid, k[(j + 1) % 12], k[j]);
            }
        };
        spot(-0.22, 0.30, 0.0030, &mut b);
        let from = m.verts.len();
        m.append(b.finish().rigid(hd));
        // The pupil: flat across, bent only up and down, so that it can close to a slit.
        let mut b = Builder::new();
        b.with(cloth(0x14151f));
        let deep = EYE + 0.0014;
        let p = |x: f32, y: f32| o + n * (y / deep).cos() * deep + u * (y / deep).sin() * deep + s * x;
        let mid = b.vert(p(0.0, 0.0), n, Vec2::ZERO);
        let k: Vec<u32> = (0..28).map(|j| { let a = j as f32 / 28.0 * TAU; let q = p(a.cos() * 0.0098, a.sin() * 0.0122); b.vert(q, n, Vec2::ZERO) }).collect();
        for j in 0..28 {
            b.tri(mid, k[j], k[(j + 1) % 28]);
            b.tri(mid, k[(j + 1) % 28], k[j]);
        }
        m.append(b.finish().rigid(PUPIL[i] as u8));
        m.pen(from, 0.0);
        for (bone, sign) in [(LID[i], 1.0f32), (LOWER[i], -1.0)] {
            let mut b = Builder::new();
            b.with(cloth(FUR));
            let rad = EYE + 0.0030;
            let rows: Vec<Vec<Vec3>> = (0..=10).map(|k| (0..=20).map(|j| ball((j as f32 / 10.0 - 1.0) * 1.45, sign * k as f32 / 10.0 * 1.45, rad)).collect()).collect();
            grid(&mut b, &rows, &|p| p - o);
            // Its thickness, and the edge that catches the light.
            let rows: Vec<Vec<Vec3>> = [rad, EYE - 0.001].iter().map(|r| (0..=20).map(|j| ball((j as f32 / 10.0 - 1.0) * 1.45, 0.0, *r)).collect()).collect();
            b.with(cloth(0x20222f));
            grid(&mut b, &rows, &|_| -u * sign);
            b.with(cloth(THIN));
            let edge: Vec<Vec3> = (0..=20).map(|j| ball((j as f32 / 10.0 - 1.0) * 1.30, sign * 0.010, rad + 0.0002)).collect();
            b.tube(&edge, &(0..=20).map(|j| 0.00125 * (1.0 - (j as f32 / 10.0 - 1.0).powi(6)) + 0.0002).collect::<Vec<_>>(), 6, 1.0, u, false);
            let from = m.verts.len();
            m.append(b.finish().rigid(bone as u8));
            m.pen(from, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Act; 9] = [Act::Stand, Act::Sit, Act::Loaf, Act::Sleep, Act::Walk(0.5), Act::Stretch, Act::Paw, Act::LookUp, Act::Notice];

    #[test]
    fn he_is_not_too_heavy() {
        let t = std::time::Instant::now();
        let m = memo();
        println!("{} triangles in {:?}", m.tris(), t.elapsed());
        assert!(m.tris() < 90_000, "{} triangles", m.tris());
        assert!(m.verts.iter().all(|x| x.joints.iter().all(|j| (*j as usize) < COUNT)));
    }

    /// Whatever he does, he does it on the floor and not in it.
    #[test]
    fn nothing_of_him_sinks_into_the_floor() {
        let m = memo();
        let b = Bones::default();
        for a in ALL {
            for t in 0..24 {
                let t = t as f32 * 0.5;
                let j = b.solve(&a.posture(t, t * 0.37));
                assert!(j.iter().all(|m| m.is_finite()), "{a:?} at {t}");
                let low = m.verts.iter().map(|x| (0..4).map(|k| j[x.joints[k] as usize].transform_point3(x.v.pos.into()).y * x.weights[k] as f32 / 255.0).sum::<f32>()).fold(f32::MAX, f32::min);
                assert!(low > -0.022, "{a:?} at {t} reaches {low}");
            }
        }
    }

    #[test]
    fn he_gets_there_and_goes_back_to_sleep() {
        let mut c = Memo::new(Act::Sit, Vec3::ZERO, 0.0);
        c.look = Some(v(1.0, 0.5, -2.0));
        c.go(v(1.0, 0.0, 1.0), 1.0, Act::Loaf);
        for _ in 0..600 {
            c.step(1.0 / 60.0);
        }
        assert!(c.at.distance(v(1.0, 0.0, 1.0)) < 0.01 && c.doing == Act::Loaf && !c.busy());
        c.act(Act::Notice);
        for _ in 0..(NOTICE * 60.0) as usize + 5 {
            c.step(1.0 / 60.0);
        }
        assert_eq!(c.doing, Act::Sleep);
    }
}
