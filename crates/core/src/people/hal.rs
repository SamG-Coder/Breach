//! Old Hal, the Last Lamplighter.
//!
//! He was drawn as a street lamp that has begun to walk: a thin post, a crossbar, and light round the
//! head. As long as he stands still between the lamps nobody can tell him from them.
//!
//! What he carries is in `hal_things.rs`, how he moves in `hal_moves.rs`, and `hal_stage.rs` puts it all
//! together and lights him.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::hal_face::*;
use crate::people::hal_things::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

/// Legs like stilts, arms that reach a lamp, and a small head: that is what makes five metres look like
/// five metres.
pub const BUILD: Build = Build { leg: 1.62, torso: 1.0, arm: 1.36, shoulders: 0.94, hips: 0.76, head: 1.16, low: 0.0, bulk: 0.80, scale: TALL };

/// Joints he has besides his bones, always in this order: brim and crown of the hat, the lanterns, the
/// oil can, and two for the fingers of each hand. The cloth comes after them.
pub const HAT: u8 = COUNT as u8;
pub const CROWN: u8 = HAT + 1;
pub const LANTERN: u8 = HAT + 2;
pub const CAN: u8 = LANTERN + LANTERNS as u8;
pub const FINGERS: [u8; 2] = [CAN + 1, CAN + 3];

const COAT: u32 = 0x2c3550;
const LINING: u32 = 0xa8743a;
const PIPING: u32 = 0x66759c;
const WOOL: u32 = 0x767a88;
const SKIN: u32 = 0xe9b594;

/// Of the caretaker's white hair a hundred years of wind have left him some.
fn white() -> Hair {
    Hair { recede: 30.0, body: 2.2, ..halvard_hair() }
}

/// Fine lines on the skin: from, to and half as wide, in metres on a head of size one, seen from the front.
fn lines(b: &mut Body, k: &Face, of: &[(Vec2, Vec2, f32)], c: u32) {
    let (hs, h) = (b.build.head, b.head());
    let mut m = Builder::new();
    m.with(skin(c));
    for &(p, q, w) in of {
        let side = (q - p).perp().normalize() * w;
        let rows: Vec<Vec<Vec3>> = [-1.0f32, 0.0, 1.0].iter().map(|s| (0..=8).map(|i| { let t = i as f32 / 8.0; let x = p.lerp(q, t) + side * *s * (t * PI).sin().max(0.0).powf(0.6); let (a, n) = skin_at(k, x.x, x.y); h + (a + n * 0.0010) * hs }).collect()).collect();
        grid(&mut m, &rows, &|_| Vec3::NEG_Z);
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);
}

/// Head, hair, beard, and the lines that come from looking down a long road. The face is that of
/// somebody one knows: Halvard's, who turns off the lights by day.
fn head(b: &mut Body) {
    let looks = halvard_face();
    let solid = b.face(&looks);
    let s = Vec2::new;
    let mut of = vec![];
    for x in [-1.0f32, 1.0] {
        of.extend([
            (s(x * 0.0570, -0.0085), s(x * 0.0660, -0.0010), 0.00062),
            (s(x * 0.0580, -0.0122), s(x * 0.0685, -0.0118), 0.00070),
            (s(x * 0.0568, -0.0160), s(x * 0.0660, -0.0225), 0.00062),
            // And across the forehead, which one only sees when he takes off his hat.
            (s(x * 0.0300, 0.0325), s(x * 0.0030, 0.0350), 0.00075),
            (s(x * 0.0260, 0.0415), s(x * 0.0050, 0.0432), 0.00065),
        ]);
    }
    lines(b, &looks, &of, 0xa8745c);
    let hair = white();
    // A thin wreath from ear to ear, and three strands over the top that know they are alone.
    let mut locks = pointed(tufts(back(9, [98.0, 262.0], -2.0, -82.0, 98.0, 13.0, 6.0), 2, 15.0));
    locks.extend(pointed(both(&[
        lock([72.0, 14.0], [80.0, -46.0, 14.0], 9.0, 8.0).bend(3.0),
        lock([84.0, 20.0], [95.0, -30.0, -14.0], 11.0, 10.0).split(2, 13.0).flip(5.0),
        lock([98.0, 18.0], [98.0, -46.0, -40.0], 12.0, 9.0).split(2, 14.0).flip(6.0),
    ])));
    locks.extend(pointed(vec![
        lock([14.0, 70.0], [-22.0, 84.0, -92.0], 6.0, 4.0).bend(5.0),
        lock([-12.0, 74.0], [18.0, 90.0, -84.0], 5.0, 5.0).bend(-6.0),
        lock([30.0, 62.0], [40.0, 70.0, -90.0], 5.5, 3.5).bend(4.0),
    ]));
    b.hair(&hair, &locks);
    longer(b, &hair);
    halvard_beard(b, &solid, 62.0);
    walrus(b, &hair, &halvard_face(), &solid);
    brows(b, &hair, &solid);
}

/// What grows on under the beard one knows by day. It moves: it lies on his chest, and hangs when he
/// bends down to somebody.
fn longer(b: &mut Body, k: &Hair) {
    let (hs, c) = (b.build.head, b.head());
    let (from, dir, out) = (c + v3(0.0, -0.092, -0.056) * hs, v3(0.0, -0.955, -0.297), v3(0.0, 0.297, -0.955));
    let (len, links) = (0.300, 5);
    let base = b.hair_chain(from, dir, len, links, 2.6);
    let mut m = Builder::new();
    // Like tiles, from below upwards: the lowest row is the longest.
    for (row, (n, wide, long, w)) in [(5usize, 0.050f32, 1.00f32, 0.0205f32), (6, 0.060, 0.80, 0.0185), (5, 0.052, 0.60, 0.0180)].into_iter().enumerate() {
        for i in 0..n {
            let j = |q: u32| hash01(i as i32, row as i32 + 7, q) * 2.0 - 1.0;
            let x = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let l = len * long * (1.0 - 0.26 * x * x + 0.07 * j(1));
            let line: Vec<Vec3> = (0..=14)
                .map(|q| {
                    let t = q as f32 / 14.0;
                    let d = t * l / len;
                    // Broad under the chin, and then all of it is on its way to one point.
                    let to = x * wide * (1.0 + 0.30 * (d * PI).sin()) * (1.0 - 0.72 * d * d);
                    from + dir * t * l + Vec3::X * (to + 0.010 * (t * 5.5 + 3.0 * j(2)).sin() * t) + out * (0.004 + 0.0085 * row as f32 + 0.020 * (1.0 - x * x) * (1.0 - 0.6 * d))
                })
                .collect();
            let w = w * (1.0 + 0.14 * j(3));
            let thick: Vec<f32> = (0..=14).map(|q| { let t = q as f32 / 14.0; w * lerp(0.45, 1.0, smoothstep(0.0, 0.36, t)) * (1.0 - t.powf(2.0)).max(0.012) }).collect();
            m.with(k.mat(0.42 + 0.26 * j(4) + 0.12 * row as f32));
            m.tube(&line, &thick, 7, 0.42, (out + Vec3::X * x * 0.7).normalize(), false);
        }
    }
    m.mesh.verts.iter_mut().for_each(|v| v.uv = [0.0; 2]);
    b.hang(m, base, from, dir, len, links, 0.75);
}

/// Nobody has trimmed his moustache since he began: from under the nose it goes over the mouth to both
/// sides, and hangs.
fn walrus(b: &mut Body, k: &Hair, looks: &Face, face: &Field) {
    let (hs, h) = (b.build.head, b.head());
    let mut m = Builder::new();
    let high = lerp(looks.tip, looks.mouth[0], 0.40) * 0.001;
    // From the outside in, each over the one before.
    for (i, (x0, x1, down, w)) in [(0.0150f32, 0.0420f32, 0.0290f32, 0.0060f32), (0.0115, 0.0345, 0.0300, 0.0066), (0.0080, 0.0262, 0.0285, 0.0068), (0.0048, 0.0172, 0.0255, 0.0064), (0.0018, 0.0085, 0.0215, 0.0056)].into_iter().enumerate() {
        for x in [-1.0f32, 1.0] {
            let line: Vec<Vec3> = (0..=10)
                .map(|q| {
                    let t = q as f32 / 10.0;
                    let (px, py) = (lerp(x0, x1, t.powf(0.8)), high - down * t.powf(1.7) + 0.0020 * (t * PI).sin());
                    let (p, n) = project(face, h + v3(x * px, py, -0.11) * hs);
                    p + n * (0.0050 + 0.0065 * (t * PI).sin() + 0.0008 * i as f32) * hs
                })
                .collect();
            let thick: Vec<f32> = (0..=10).map(|q| { let t = q as f32 / 10.0; w * hs * lerp(0.55, 1.0, smoothstep(0.0, 0.35, t)) * (1.0 - t.powf(2.2)).max(0.012) }).collect();
            m.with(k.mat(0.62 + 0.16 * (i % 2) as f32 + 0.06 * x));
            m.tube(&line, &thick, 7, 0.50, v3(x * 0.3, 0.2, -1.0).normalize(), false);
        }
    }
    m.mesh.verts.iter_mut().for_each(|v| v.uv = [0.0; 2]);
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.75);
}

/// Brows like two small roofs. Each is a row of tufts that has been growing for some time.
fn brows(b: &mut Body, k: &Hair, face: &Field) {
    let (hs, h) = (b.build.head, b.head());
    let mut m = Builder::new();
    for x in [-1.0f32, 1.0] {
        for (i, (at, up, len, w, droop)) in [(0.0115f32, 0.0100f32, 0.0200f32, 0.0082f32, 0.16f32), (0.0205, 0.0128, 0.0225, 0.0098, 0.06), (0.0300, 0.0140, 0.0235, 0.0104, -0.12), (0.0395, 0.0128, 0.0240, 0.0096, -0.36), (0.0485, 0.0092, 0.0220, 0.0080, -0.70)].into_iter().enumerate() {
            let (p, n) = project(face, h + v3(x * at, up, -0.11) * hs);
            m.with(k.mat(0.55 + 0.11 * (i % 3) as f32));
            m.tuft(p - n * 0.0015, v3(x * 0.86, droop, 0.0) + n * 0.42, n + Vec3::Y * 0.5, len * hs, w * hs, -0.12);
        }
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.75);
}

/// Long hands. The fingers hang on joints of their own, two for each hand, so that a hand can open.
/// `curl` is how far they are bent as modelled; both follow the hand unless somebody turns them.
fn hands(b: &mut Body, curl: [f32; 2], glove: Option<Mat>) {
    let k = 1.07;
    let mut fingers = Field::default();
    let mut palms = Field::default();
    let first = b.rig.chain_base(b.rig.chains.len());
    debug_assert_eq!(first, FINGERS[0]);
    for s in 0..2 {
        let (w, e1, e2, e3) = b.hand_frame(s);
        let joint = FINGERS[s];
        let dir = |a: f32| e1 * a.cos() + e3 * a.sin();
        let g = if glove.is_some() { 0.0022 } else { 0.0 };
        let q = Quat::from_mat3(&glam::Mat3::from_cols(e1, e2, e1.cross(e2)));
        palms.limb(HAND[s], w - e1 * 0.030, w + e1 * 0.020, 0.0275 * k + g, 0.0265 * k + g, 0.02);
        palms.block(HAND[s], w + e1 * 0.052 * k, v3(0.043, 0.039, 0.0145) * k + g, q, 0.013 + g, 0.025);
        palms.ball(HAND[s], w + (e1 * 0.034 + e2 * 0.022 + e3 * 0.012) * k, v3(0.021, 0.021, 0.021) * k + g, 0.02);
        let mut knuckles = [Vec3::ZERO; 3];
        for i in 0..4 {
            let side = 0.0300 - 0.0200 * i as f32;
            // An old man's fingers: long, thin, thick at the joints.
            let len = [1.06, 1.18, 1.10, 0.88][i] * k;
            let base = w + (e1 * (0.088 - 0.004 * (i as f32 - 1.0).abs()) + e2 * side) * k;
            let a0 = lerp(0.18, 1.02, curl[s]) + 0.05 * i as f32;
            let a1 = a0 + lerp(0.22, 1.45, curl[s]);
            let a2 = a1 + lerp(0.15, 0.95, curl[s]);
            let p1 = base + dir(a0) * 0.040 * len;
            let p2 = p1 + dir(a1) * 0.027 * len;
            let p3 = p2 + dir(a2) * 0.021 * len;
            let r = 0.0088 * k;
            fingers.limb(joint, base, p1, r, r * 0.92, 0.003);
            fingers.ball(joint, p1, Vec3::splat(r * 1.10), 0.004);
            fingers.limb(joint + 1, p1, p2, r * 0.94, r * 0.86, 0.003);
            fingers.ball(joint + 1, p2, Vec3::splat(r * 0.98), 0.004);
            fingers.limb(joint + 1, p2, p3, r * 0.86, r * 0.70, 0.003);
            if g > 0.0 {
                // Cut off behind the middle joint. It is easier to trim a wick that way.
                palms.limb(HAND[s], base - e1 * 0.010, base, r + g, r + g, 0.010);
                palms.limb(joint, base, base.lerp(p1, 0.72), r + g, r + g * 1.4, 0.004);
            }
            if i == 1 {
                knuckles = [base, p1, p3];
            }
        }
        let t0 = w + (e1 * 0.030 + e2 * 0.034 + e3 * 0.012) * k;
        let t1 = t0 + (e1 * lerp(0.036, 0.032, curl[s]) + e2 * lerp(0.022, 0.006, curl[s]) + e3 * lerp(0.012, 0.028, curl[s])) * k;
        let t2 = t1 + (e1 * lerp(0.030, 0.016, curl[s]) + e2 * lerp(0.006, -0.012, curl[s]) + e3 * lerp(0.010, 0.022, curl[s])) * k;
        fingers.limb(HAND[s], t0, t1, 0.0112 * k, 0.0100 * k, 0.004);
        fingers.limb(HAND[s], t1, t2, 0.0104 * k, 0.0080 * k, 0.004);
        if g > 0.0 {
            palms.limb(HAND[s], t0, t0.lerp(t1, 0.7), 0.0125 * k + g, 0.0108 * k + g, 0.010);
            let e = b.j(FORE[s]);
            palms.limb(FORE[s], e.lerp(w, 0.80), w, 0.0320, 0.0285, 0.01);
        }
        b.rig.chains.push(Chain { parent: HAND[s], pts: knuckles.to_vec(), stiff: 60.0, drag: 6.0, gravity: 0.0, wind: 0.0, keep: Keep::Nothing, swing: 0.0, next: None });
    }
    b.occlude(&palms);
    b.wear(&palms, 0.0074, 0.007, &|_, _| glove.unwrap_or(skin(SKIN)));
    b.wear(&fingers, 0.0056, 0.004, &|_, _| skin(SKIN));
    // The cut edge of every glove finger.
    if let Some(m) = glove {
        for s in 0..2 {
            let (w, e1, e2, _) = b.hand_frame(s);
            let back = w + e1 * 0.030;
            // Two seams on the back of the hand.
            for x in [-0.012f32, 0.010] {
                b.crease(&palms, &(0..=8).map(|i| back + e2 * x + e1 * 0.052 * (i as f32 / 8.0) + e1.cross(e2) * -0.05 * SIDE[s]).collect::<Vec<_>>(), 0.0015, m.tint(0.45));
            }
        }
    }
}

/// Stilts: trousers, long buttoned gaiters, and shoes made for walking slowly.
fn legs_of(b: &mut Body) -> Field {
    let mut legs = Field::default();
    let mut gaiters = Field::default();
    let mut shoes = Field::default();
    let mut soles = Field::default();
    let hips = b.j(HIPS);
    legs.ball(HIPS, hips + v3(0.0, -0.030, 0.006), v3(0.108, 0.094, 0.088), 0.05);
    for s in 0..2 {
        let x = SIDE[s];
        let (t, n, a, toe) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]), b.j(TOE[s]));
        legs.limb(THIGH[s], t - Vec3::Y * 0.010, n, 0.0660, 0.0415, 0.05);
        legs.ball(SHIN[s], n + v3(0.0, 0.006, -0.012), v3(0.0420, 0.0520, 0.0430), 0.04);
        legs.limb(SHIN[s], n, a, 0.0400, 0.0290, 0.04);
        legs.ball(SHIN[s], n.lerp(a, 0.26) + v3(0.0, 0.0, 0.016), v3(0.0370, 0.1200, 0.0360), 0.05);
        let top = n.lerp(a, 0.34);
        gaiters.limb(SHIN[s], top, a + Vec3::Y * 0.010, 0.0445, 0.0365, 0.02);
        gaiters.ball(SHIN[s], n.lerp(a, 0.30) + v3(0.0, 0.0, 0.014), v3(0.0400, 0.1050, 0.0400), 0.04);
        gaiters.carve_block(v3(a.x, top.y + 0.200, 0.0), v3(0.10, 0.200, 0.3), Quat::IDENTITY, 0.004);
        // It flares over the instep.
        gaiters.limb(FOOT[s], a + v3(0.0, 0.010, 0.0), v3(a.x, 0.062, -0.050), 0.0370, 0.0290, 0.02);
        gaiters.carve_block(v3(a.x, -0.158, 0.0), v3(0.3, 0.20, 0.5), Quat::IDENTITY, 0.004);
        // Long shoes, turned up a little: he has been walking uphill for a hundred years.
        shoes.limb(FOOT[s], a + v3(0.0, -0.006, 0.006), v3(a.x, 0.042, 0.050), 0.0340, 0.0330, 0.02);
        shoes.limb(FOOT[s], v3(a.x, 0.046, 0.020), v3(toe.x, 0.040, toe.z + 0.020), 0.0350, 0.0340, 0.03);
        shoes.limb(TOE[s], v3(toe.x, 0.040, toe.z + 0.010), v3(toe.x + x * 0.004, 0.047, toe.z - 0.108), 0.0355, 0.0205, 0.03);
        shoes.carve_block(v3(a.x, -0.232, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.004);
        soles.limb(FOOT[s], v3(a.x, 0.010, 0.052), v3(a.x, 0.010, 0.014), 0.0375, 0.0340, 0.004);
        soles.limb(TOE[s], v3(toe.x, 0.014, toe.z + 0.050), v3(toe.x + x * 0.004, 0.024, toe.z - 0.112), 0.0385, 0.0235, 0.02);
        soles.carve_block(v3(a.x, 0.025 + 0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.003);
        soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
    }
    for f in [&legs, &gaiters, &shoes] {
        b.occlude(f);
    }
    let grey = cloth(0x34333f);
    let folds = b.creases(0.0052);
    b.wear_folded(&legs, 0.0125, 0.04, Some(&folds), &|_, _| grey);
    let canvas = cloth(0x77717a);
    let wrinkle = |p: Vec3| { let r = |c: f32, w: f32| (-((p.y - c) / w).powi(2)).exp(); 0.0035 * (r(0.150 + p.z * 0.30, 0.008) + 0.8 * r(0.185 - p.z * 0.25, 0.008)) };
    b.wear_folded(&gaiters, 0.0090, 0.02, Some(&wrinkle), &|_, _| canvas);
    b.wear(&shoes, 0.0080, 0.02, &|_, _| leather(0x4a3a33));
    b.wear(&soles, 0.0085, 0.012, &|_, _| Mat::hex(0x1b1715, layer::NONE, 0.9));
    let ink = grey.tint(0.42);
    for s in 0..2 {
        let x = SIDE[s];
        let (t, n, a) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        // A knee that has been let out twice, and patched.
        for (y, p, q) in [(0.052f32, -0.040f32, 0.012f32), (0.004, 0.040, -0.014), (-0.046, -0.036, 0.008)] {
            b.crease(&legs, &(0..=8).map(|i| { let u = i as f32 / 8.0; v3(n.x + lerp(p, q, u), n.y + y - 0.012 * u, -0.2) }).collect::<Vec<_>>(), 0.0024, ink);
        }
        b.band(&legs, &(0..=14).map(|i| t.lerp(n, i as f32 / 14.0) + v3(x * 0.2, 0.0, 0.010)).collect::<Vec<_>>(), 0.0036, 0.0010, 0.0003, ink);
        // Gaiters: a seam up the outside with nine little buttons, and a rim.
        let top = n.lerp(a, 0.34).y;
        b.band(&gaiters, &(0..=16).map(|i| v3(n.x + x * 0.2, lerp(top - 0.006, 0.075, i as f32 / 16.0), 0.004)).collect::<Vec<_>>(), 0.0036, 0.0010, 0.0003, canvas.tint(0.40));
        for i in 0..9 {
            b.stud(&gaiters, v3(n.x + x * 0.2, lerp(top - 0.026, 0.090, i as f32 / 8.0), -0.006), |m| {
                m.with(tarnished());
                m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
                m.lathe(&[(0.0, 0.0046), (0.0046, 0.0036), (0.0062, 0.0)], 8, false);
                m.pop();
            });
        }
        let c = n.lerp(a, 0.34);
        b.band(&gaiters, &ring(c, top - 0.006, Vec2::splat(0.065), 0.0, 1.0, 20), 0.0130, 0.0042, 0.0006, canvas.tint(0.80));
        // The strap that goes under the shoe, and an iron tip.
        b.band(&shoes, &(0..=14).map(|i| { let q = lerp(-0.62, 0.62, i as f32 / 14.0) * PI; v3(a.x + q.sin() * 0.06, 0.020 + 0.070 * q.cos().max(0.0), -0.022) }).collect::<Vec<_>>(), 0.0120, 0.0030, 0.0008, leather(0x2a211d));
    }
    legs
}

/// Somebody knitted it, a row a night. Every so often she was tired.
fn scarf(b: &mut Body, out: Vec2) {
    let wool = cloth(WOOL);
    let c = b.j(NECK) + v3(0.0, 0.004, -0.004);
    // Twice round, the lower turn wide and loose, the upper one close.
    for (bone, y, r, t, dip, seed) in [(CHEST, -0.026f32, 0.098f32, 0.0350f32, 0.036f32, 0.7f32), (NECK, 0.022, 0.080, 0.0315, 0.022, 2.9)] {
        let mid = |a: f32| {
            let front = -a.cos();
            let rr = r * (1.0 - 0.16 * (-front).max(0.0));
            c + v3(a.sin() * rr * 1.08, y - dip * front.max(0.0).powf(1.4) + 0.020 * (-front).max(0.0) + 0.006 * (2.0 * a + seed).sin(), a.cos() * rr - 0.012 * front.max(0.0))
        };
        let mut m = Builder::new();
        let (n, k) = (44u32, 64u32);
        let at = |a: f32, q: f32| {
            let e = v3(a.sin(), 0.0, a.cos());
            // Ribs run along it and wander a little.
            let rib = ((q + 0.10 * (a * 2.0 + seed).sin()) * 9.0).cos();
            let full = t * (1.0 + 0.10 * (3.0 * a + seed * 2.0).sin());
            mid(a) + (e * q.cos() * 0.92 + Vec3::Y * q.sin() * 1.12) * full * (1.0 + 0.085 * rib)
        };
        for i in 0..=n {
            let a = i as f32 / n as f32 * TAU;
            for j in 0..=k {
                let q = j as f32 / k as f32 * TAU;
                let e = 0.02;
                let nn = (at(a, q + e) - at(a, q - e)).cross(at(a + e, q) - at(a - e, q)).normalize_or(Vec3::Y);
                let nn = if nn.dot(at(a, q) - mid(a)) < 0.0 { -nn } else { nn };
                let rib = ((q + 0.10 * (a * 2.0 + seed).sin()) * 9.0).cos();
                m.with(wool.tint(lerp(0.70, 1.06, smoothstep(-0.6, 0.5, rib))));
                m.vert(at(a, q), nn, Vec2::new(a, q));
            }
        }
        for i in 0..n {
            for j in 0..k {
                let q = i * (k + 1) + j;
                m.quad_idx(q, q + k + 1, q + k + 2, q + 1);
            }
        }
        b.attach(bone, m);
    }
    // One end lies on his left breast, the other has been thrown over the right shoulder.
    end(b, true, out, 0.47, 0.108, 6);
    end(b, false, out, 0.98, 0.116, 9);
}
fn end(b: &mut Body, front: bool, out: Vec2, len: f32, w: f32, links: usize) {
    let n = b.j(NECK);
    let wool = cloth(WOOL);
    let (x, z) = if front { (-0.078, -1.0) } else { (0.088, 1.0) };
    let deep = (out.y - 0.112).max(0.0);
    let bend = [(0.000f32, 0.060f32), (0.024, 0.098), (0.012, 0.126), (-0.024, 0.138)].map(|(y, r)| n + v3(x * lerp(0.7, 1.0, r / 0.138), y - 0.016, z * (r + deep)));
    let dir = v3(x * if front { 0.35 } else { 1.5 }, -1.0, z * if front { 0.10 } else { 0.22 }).normalize();
    let side = v3(1.0, 0.0, 0.0);
    let arc: f32 = bend.windows(2).map(|w| w[0].distance(w[1])).sum();
    let whole = arc + len;
    let start = arc / whole;
    let line = |d: f32| if d < arc { curve(&bend, d / arc) } else { bend[3] + dir * (d - arc) };
    let teeth = 6.0;
    b.sheet(
        &Sheet {
            parent: CHEST,
            keep: Keep::Back(0.050),
            swing: 1.45,
            cols: 18,
            rows: links * 7,
            strings: &[0.5],
            links,
            start,
            hold: 0.06,
            stiff: 0.40,
            drag: 1.1,
            gravity: 0.80,
            wind: 1.3,
            thick: 0.013,
            outside: wool,
            inside: wool.tint(0.88),
            trim: None,
            // Ribs, and near the end two darker stripes, one of them a row too wide.
            shade: |u, v| { let rib = if ((u * 18.0) as i32) % 2 == 0 { 1.0 } else { 0.80 }; if (v - 0.885).abs() < 0.014 || (v - 0.815).abs() < 0.024 { 0.45 * rib } else { rib } },
            size: Vec2::new(w, whole),
            flip: !front,
            cords: &[],
            ..Sheet::default()
        },
        &|u, v| {
            let q = u * 2.0 - 1.0;
            let ww = w * lerp(0.66, 1.0, smoothstep(0.0, 0.5, v)) * (1.0 + 0.030 * (v * 31.0).sin());
            // The fringe: every other bit of the edge hangs on.
            let comb = ((u * teeth).fract() * 2.0 - 1.0).abs();
            let v = v - 0.050 * smoothstep(0.35, 0.75, comb) * smoothstep(0.93, 1.0, v);
            let d = v * whole;
            let down = (line(d + 0.004) - line((d - 0.004).max(0.0))).normalize();
            let pleat = (q * 3.6 + v * 2.0).cos() * lerp(0.010, 0.013, v);
            line(d) + side * q * 0.5 * ww + side.cross(down) * z * (pleat + (v * 8.0).sin() * 0.010 * smoothstep(start, start + 0.2, v))
        },
    );
}

/// One half of the coat below the waist, from its edge in front, round the side, to the split behind.
/// It is cut away over the legs, longest in the middle of the back, and as heavy as it looks.
fn tail(b: &mut Body, s: usize) {
    let x = SIDE[s];
    let c = b.j(HIPS);
    let top = c.y + 0.036;
    let out = cloth(COAT);
    let line = Mat::hex(PIPING, layer::NONE, 0.8);
    let hem = |u: f32| lerp(0.560, 0.270, smoothstep(0.02, 0.72, u)) + 0.060 * smoothstep(0.86, 1.0, u);
    let at = move |u: f32, v: f32| {
        // Angle from the middle of the back; in front the halves part more and more.
        let open = lerp(0.03, 0.42, smoothstep(0.02, 0.95, v));
        // Behind they lie over each other at the belt, and a hand's breadth apart at the hem.
        let close = lerp(if s == 1 { -0.10 } else { 0.04 }, 0.26, smoothstep(0.10, 1.0, v));
        let a = lerp(PI - open, close, u);
        let y0 = top - 0.006 * (1.0 - u);
        let deep = v * (y0 - hem(u));
        let back = 0.5 + 0.5 * a.cos();
        let r0 = Vec2::new(0.1340, 0.1130);
        let r1 = Vec2::new(0.255, 0.225 + 0.085 * back);
        // Four deep folds a side that begin under the belt and grow.
        let fold = (a * 8.0 + 0.6).cos() * 0.62 + (a * 16.0 + 1.9).cos() * 0.20;
        let r = r0.lerp(r1, v) * (1.0 + 0.062 * fold * smoothstep(0.02, 0.9, v)) + 0.012 * smoothstep(0.0, 0.05, deep);
        v3(c.x + x * a.sin() * r.x, y0 - deep, c.z + a.cos() * r.y)
    };
    let brass = steel(0xd2a24a, 0.30);
    let disc = |u: f32, v: f32, r: f32, m: Mat| Cord { mat: m, r: r * 0.62, path: (0..=12).map(|i| { let (sn, cs) = (i as f32 / 12.0 * TAU).sin_cos(); Vec2::new(u + sn * r * 0.55 / 0.62, v + cs * r * 0.55 / 0.95) }).collect(), taper: false };
    let mut cords = vec![
        // The hem, turned up and stitched, and the edge of the facing.
        Cord { mat: out.tint(0.46), r: 0.0020, path: (0..=60).map(|i| Vec2::new(i as f32 / 60.0, 0.958)).collect(), taper: false },
        Cord { mat: out.tint(0.46), r: 0.0020, path: (0..=40).map(|i| Vec2::new(0.120, i as f32 / 40.0 * 0.956)).collect(), taper: false },
    ];
    // Lines of the folds, from the waist and from the hem, none like the other.
    for (u, v0, v1, r) in [(0.215f32, 0.05f32, 0.44f32, 0.0036f32), (0.330, 0.97, 0.38, 0.0048), (0.455, 0.05, 0.62, 0.0040), (0.560, 0.97, 0.30, 0.0052), (0.680, 0.05, 0.48, 0.0042), (0.780, 0.97, 0.42, 0.0050), (0.890, 0.06, 0.70, 0.0038)] {
        cords.push(Cord { mat: out.tint(0.52), r: r * 2.6, path: (0..=16).map(|k| { let t = k as f32 / 16.0; Vec2::new(u + 0.012 * (t * PI).sin(), lerp(v0, v1, t)) }).collect(), taper: true });
        cords.push(Cord { mat: out.tint(0.26), r: r * 0.62, path: (0..=16).map(|k| { let t = k as f32 / 16.0; Vec2::new(u + 0.010 + 0.012 * (t * PI).sin(), lerp(v0, lerp(v0, v1, 0.92), t)) }).collect(), taper: true });
    }
    // The rows of buttons go on for two more below the belt.
    for v in [0.065f32, 0.165] {
        cords.push(disc(0.075, v, 0.0165, tarnished()));
        cords.push(disc(0.075, v - 0.0015, 0.0120, brass));
    }
    b.sheet(
        &Sheet {
            parent: HIPS,
            cols: 36,
            rows: 20,
            strings: &[0.03, 0.22, 0.42, 0.62, 0.81, 0.97],
            links: 6,
            hold: 0.05,
            thick: 0.0095,
            stiff: 1.15,
            drag: 1.25,
            gravity: 1.0,
            wind: 0.30,
            keep: Keep::Legs(0.004),
            swing: 1.05,
            outside: out,
            inside: cloth(LINING),
            trim: Some((line, 0.0040)),
            size: Vec2::new(0.62, 0.95),
            flip: s == 0,
            cords: &cords,
            ..Sheet::default()
        },
        &at,
    );
}

/// Two rows of brass on a double-breasted coat, wide at the chest and close at the waist.
fn buttons(b: &mut Body, on: &Field, y: (f32, f32), x: (f32, f32), n: usize, r: f32) {
    for s in [-1.0f32, 1.0] {
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            b.stud(on, v3(s * lerp(x.0, x.1, t.powf(1.3)), lerp(y.0, y.1, t), -0.4), |m| {
                m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
                m.with(tarnished());
                m.lathe(&[(r, 0.0), (r, 0.0030), (r * 0.80, 0.0042)], 16, false);
                m.with(brass());
                m.lathe(&[(r * 0.80, 0.0036), (r * 0.62, 0.0072), (r * 0.30, 0.0092), (0.0, 0.0096)], 16, false);
                m.pop();
            });
        }
    }
}

/// A bag full of wicks at his left side.
fn satchel(b: &mut Body, strap_on: &Field) {
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let hide = leather(0x7a5638);
    let way = [v3(-0.150, h.y + 0.010, -0.080), v3(-0.075, h.y + 0.150, -0.160), v3(0.030, lerp(h.y, n.y, 0.62), -0.165), v3(0.112, n.y - 0.075, -0.125), v3(0.140, n.y - 0.026, -0.040), v3(0.140, n.y - 0.022, 0.030), v3(0.112, n.y - 0.075, 0.110), v3(0.030, lerp(h.y, n.y, 0.62), 0.165), v3(-0.075, h.y + 0.150, 0.160), v3(-0.150, h.y + 0.010, 0.100)];
    let line: Vec<Vec3> = (0..=60).map(|i| curve(&way, i as f32 / 60.0)).collect();
    b.band(strap_on, &line, 0.030, 0.0055, 0.0016, leather(0x4d3626));
    b.buckle(strap_on, v3(0.048, lerp(h.y, n.y, 0.68), -0.18), 0.018, 0.021, 0.0075, brass());
    let mut m = Builder::new();
    m.at(v3(-0.198, h.y - 0.040, 0.018), Quat::from_rotation_z(-0.10) * Quat::from_rotation_y(0.06));
    m.with(hide);
    m.cube(v3(0.0, -0.012, 0.0), v3(0.032, 0.078, 0.088), 0.020);
    m.with(leather(0x8d6844));
    m.cube(v3(-0.009, 0.032, 0.0), v3(0.030, 0.050, 0.094), 0.018);
    m.with(leather(0x4d3626));
    for z in [-0.046f32, 0.046] {
        m.cube(v3(-0.0390, 0.002, z), v3(0.0040, 0.052, 0.0085), 0.002);
        m.with(brass());
        m.cube(v3(-0.0420, -0.022, z), v3(0.0040, 0.0120, 0.0130), 0.002);
        m.with(leather(0x4d3626));
        m.cube(v3(-0.0450, -0.022, z), v3(0.0026, 0.0060, 0.0068), 0.001);
    }
    // Wicks, tied in bundles like asparagus.
    for (i, (z, lean, tall)) in [(-0.052f32, -0.22f32, 0.092f32), (-0.030, -0.10, 0.112), (-0.010, 0.02, 0.100), (0.012, 0.10, 0.118), (0.034, 0.18, 0.096), (0.054, 0.30, 0.084)].into_iter().enumerate() {
        let p = v3(0.004 - 0.008 * (i % 2) as f32, 0.066, z);
        let q = p + v3(0.012 * (i as f32 * 1.7).sin(), 1.0, lean).normalize() * tall;
        m.with(cloth(if i % 3 == 1 { 0xd8cbad } else { 0xeee5d0 }));
        m.cylinder(p, q, 0.0082, 0.0074, 8, true);
    }
    m.with(leather(0x4d3626));
    m.pop();
    b.attach(HIPS, m);
}

/// The oil can on his belt. It has a spout as long as a heron's beak, and swings.
fn can(b: &mut Body) {
    let h = b.j(HIPS);
    let hook = h + v3(0.168, 0.004, -0.030);
    debug_assert_eq!(b.rig.chain_base(b.rig.chains.len()), CAN);
    b.rig.chains.push(Chain { parent: HIPS, pts: vec![hook, hook - Vec3::Y * 0.17], stiff: 1.1, drag: 1.2, gravity: 1.0, wind: 0.05, keep: Keep::Nothing, swing: 0.8, next: None });
    let copper = steel(0xb9673a, 0.32);
    let mut m = Builder::new();
    m.at(hook + v3(0.028, 0.0, 0.0), Quat::from_rotation_y(0.35));
    m.with(brass());
    let arc: Vec<Vec3> = (0..=14).map(|i| { let a = lerp(-0.62, 0.62, i as f32 / 14.0) * PI; v3(0.0, -0.030 + a.cos() * 0.034, a.sin() * 0.040) }).collect();
    m.tube(&arc, &[0.0042; 15], 6, 1.0, Vec3::X, true);
    m.with(copper);
    m.lathe(&[(0.0, -0.172), (0.0500, -0.172), (0.0545, -0.166), (0.0530, -0.120), (0.0420, -0.086), (0.0210, -0.064), (0.0150, -0.052), (0.0180, -0.046), (0.0150, -0.040), (0.0, -0.038)], 18, false);
    m.with(brass());
    m.lathe(&[(0.0530, -0.158), (0.0575, -0.152), (0.0530, -0.146)], 18, false);
    // The spout, first out and then up.
    m.with(copper);
    let spout: Vec<Vec3> = (0..=16).map(|i| curve(&[v3(0.0, -0.140, -0.046), v3(0.0, -0.118, -0.096), v3(0.0, -0.060, -0.132), v3(0.0, 0.006, -0.150), v3(0.0, 0.040, -0.172)], i as f32 / 16.0)).collect();
    m.tube(&spout, &(0..=16).map(|i| lerp(0.0130, 0.0040, (i as f32 / 16.0).powf(0.7))).collect::<Vec<_>>(), 9, 1.0, Vec3::X, true);
    m.pop();
    b.attach(CAN, m);
}

/// Everything he has in common with himself after hours: the joints that come first, a head, a hat.
fn begin() -> Body {
    let mut b = Body::new(BUILD);
    hat(&mut b);
    can(&mut b);
    b
}

/// Five metres of patience: a long dark coat, brass buttons, small lanterns on the brim of his hat, and
/// the face of somebody one knows.
pub(crate) fn hal() -> Body {
    let mut b = begin();
    hands(&mut b, [0.52, 0.80], Some(leather(0x5a4e44)));
    head(&mut b);
    // Fine at the head and the hands, coarser where nobody comes close.
    b.coarse *= 1.22;
    let (n, h) = (b.j(NECK), b.j(HIPS));
    legs_of(&mut b);

    // ---- The upper part of the coat
    let blue = cloth(COAT);
    let mut coat = Field::default();
    b.torso(&mut coat, 0.030, 0.0);
    b.sleeves(&mut coat, 0.019, 0.013, 0.93);
    // He has been bending down to people for a long time.
    coat.ball(CHEST, b.j(CHEST) + v3(0.0, 0.150, 0.052), v3(0.115, 0.105, 0.080), 0.08);
    let whole = coat.clone();
    coat.carve_block(v3(0.0, h.y - 0.180, 0.0), v3(0.20, 0.20, 0.40), Quat::IDENTITY, 0.004);
    b.occlude(&coat);
    let folds = b.creases(0.0075);
    b.wear_folded(&coat, 0.0118, 0.045, Some(&folds), &|_, _| blue);
    b.seams(&coat, blue, true, &[]);
    b.elbows(&coat, blue);
    b.turned(&coat, 0.76, 0.066, cloth(COAT).tint(1.35));
    let ink = blue.tint(0.34);
    // One half lies over the other, the way it is on the left with men, and always was.
    b.band(&whole, &(0..=20).map(|i| { let t = i as f32 / 20.0; v3(lerp(0.104, 0.084, t.powf(0.8)), lerp(n.y - 0.070, h.y + 0.030, t), -0.4) }).collect::<Vec<_>>(), 0.0052, 0.0014, 0.0004, ink);
    b.darts(&coat, blue, (n.y - 0.190, h.y + 0.080), (0.128, 0.090));
    buttons(&mut b, &whole, (n.y - 0.165, h.y + 0.078), (0.070, 0.046), 5, 0.0172);
    // Down the back a seam, and a half belt with two buttons that has never held anything together.
    b.band(&whole, &(0..=16).map(|i| v3(0.0, lerp(n.y - 0.060, h.y + 0.030, i as f32 / 16.0), 0.4)).collect::<Vec<_>>(), 0.0048, 0.0012, 0.0004, ink);
    let across: Vec<Vec3> = (0..=16).map(|i| { let a = lerp(-0.80, 0.80, i as f32 / 16.0); v3(a.sin() * 0.20, h.y + 0.078 - 0.010 * (1.0 - a * a), a.cos() * 0.20) }).collect();
    b.band(&whole, &across, 0.040, 0.0060, 0.0012, blue.tint(1.22));
    for x in [-1.0f32, 1.0] {
        b.stud(&whole, v3(x * 0.076, h.y + 0.074, 0.4), |m| {
            m.with(brass());
            m.at(Vec3::Z * 0.007, Quat::from_rotation_x(PI * 0.5));
            m.lathe(&[(0.0, 0.0085), (0.0100, 0.0068), (0.0160, 0.0)], 14, false);
            m.pop();
        });
        b.patch(&whole, b.j(FORE[(x > 0.0) as usize]) + v3(x * 0.020, 0.0, 0.2), 0.034, 0.3 * x, cloth(0x4b5f97));
    }
    for s in 0..2 {
        tail(&mut b, s);
    }
    // The collar is turned up behind, because of the wind at the end of the world.
    b.flaps(&coat, Vec2::new(0.092, 0.092), 0.074, 0.092, 0.128, 0.42, blue.tint(1.22));
    scarf(&mut b, Vec2::new(0.16, 0.118));
    satchel(&mut b, &whole);
    b
}

/// The same, when his shift is over: shirtsleeves, waistcoat, braces, and the coat over his arm.
pub(crate) fn hal_home() -> Body {
    let mut b = begin();
    hands(&mut b, [0.62, 0.30], None);
    head(&mut b);
    b.coarse *= 1.22;
    let (n, h) = (b.j(NECK), b.j(HIPS));
    let legs = legs_of(&mut b);
    let linen = cloth(0xe6dfcf);
    let mut shirt = Field::default();
    b.torso(&mut shirt, 0.012, 0.0);
    b.sleeves(&mut shirt, 0.012, 0.006, 0.52);
    shirt.ball(CHEST, b.j(CHEST) + v3(0.0, 0.150, 0.046), v3(0.105, 0.100, 0.070), 0.08);
    shirt.carve_block(v3(0.0, h.y - 0.160, 0.0), v3(0.20, 0.20, 0.40), Quat::IDENTITY, 0.004);
    let mut vest = Field::default();
    b.torso(&mut vest, 0.021, 0.0);
    vest.ball(CHEST, b.j(CHEST) + v3(0.0, 0.150, 0.046), v3(0.112, 0.100, 0.078), 0.08);
    let whole = vest.clone();
    let arm = |b: &Body, s: usize| Solid::Ball { c: b.j(ARM[s]) + v3(SIDE[s] * 0.044, -0.016, 0.0), r: v3(0.074, 0.104, 0.2), rot: Quat::IDENTITY };
    let throat = Solid::Limb { a: v3(0.0, h.y + 0.230, -0.150), b: v3(0.0, n.y + 0.025, -0.048), ra: 0.014, rb: 0.074 };
    vest.push(throat, CHEST, 0.004, true).push(arm(&b, 0), CHEST, 0.004, true).push(arm(&b, 1), CHEST, 0.004, true);
    vest.carve_block(v3(0.0, h.y - 0.190, 0.0), v3(0.20, 0.20, 0.40), Quat::IDENTITY, 0.004);
    let mut bare = Field::default();
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        bare.limb(FORE[s], e.lerp(w, 0.40), w, 0.0330, 0.0265, 0.02);
    }
    for f in [&shirt, &vest] {
        b.occlude(f);
    }
    let folds = b.creases(0.0068);
    b.wear(&bare, 0.0085, 0.02, &|_, _| skin(SKIN));
    b.wear_folded(&shirt, 0.0118, 0.045, Some(&folds), &|_, _| linen);
    b.elbows(&shirt, linen);
    b.seams(&shirt, linen, true, &[]);
    b.turned(&shirt, 0.44, 0.050, linen.tint(1.06));
    let brown = cloth(0x5b4d52);
    b.wear_folded(&vest, 0.0118, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| brown);
    b.neckline(&whole, throat, 0.0080, brown.tint(0.6));
    b.armholes(&whole, &|s| arm_of(s), 0.0075, brown.tint(0.6));
    b.placket(&whole, brown, (h.y + 0.215, h.y + 0.050), 5, brass());
    // Braces, crossed behind.
    for x in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..=20).map(|i| { let t = i as f32 / 20.0; v3(x * lerp(0.108, -0.074, t.powf(0.9)), lerp(n.y - 0.030, h.y + 0.035, t), 0.4) }).collect();
        b.band(&whole, &line, 0.026, 0.0040, 0.0012, cloth(0x2f3c6a));
    }
    belt(&mut b, &legs, 0.040, 0.036, leather(0x4a3626), Some(brass()));
    b.flaps(&shirt, Vec2::splat(0.062), 0.030, 0.026, 0.038, 0.26, linen.tint(1.06));
    scarf(&mut b, Vec2::new(0.13, 0.112));
    over_arm(&mut b);
    b
}

fn arm_of(s: usize) -> Solid {
    let r = Rig::new(&BUILD);
    Solid::Ball { c: r.rest[ARM[s] as usize] + v3(SIDE[s] * 0.044, -0.016, 0.0), r: v3(0.074, 0.104, 0.2), rot: Quat::IDENTITY }
}

/// The coat, folded once and hung over the left forearm, one half with the lining out. A sleeve has got
/// away.
fn over_arm(b: &mut Body) {
    let (e, w) = (b.j(FORE[L]), b.j(HAND[L]));
    let along = (w - e).normalize();
    // He carries that arm before him with the thumb up: then +Z of the body at rest points to the ground.
    let out = along.cross(Vec3::Z).normalize();
    let mid = e.lerp(w, 0.50);
    let cord = Mat::hex(PIPING, layer::NONE, 0.8);
    for (side, len, wide, good, back) in [(1.0f32, 0.66f32, 0.250f32, COAT, LINING), (-1.0, 0.54, 0.225, LINING, COAT)] {
        let m = cloth(good);
        b.sheet(
            &Sheet {
                parent: FORE[L],
                cols: 26,
                rows: 18,
                strings: &[0.06, 0.36, 0.66, 0.94],
                links: 4,
                hold: 0.16,
                thick: 0.0095,
                stiff: 0.9,
                drag: 1.6,
                gravity: 1.0,
                wind: 0.25,
                keep: Keep::Nothing,
                swing: 1.9,
                outside: m,
                inside: cloth(back),
                trim: Some((cord, 0.0040)),
                size: Vec2::new(wide, len),
                flip: side < 0.0,
                cords: &Cord::folds(m.tint(0.46), 0.0034, 5),
                ..Sheet::default()
            },
            &move |u, v| {
                let q = u * 2.0 - 1.0;
                let turn = smoothstep(0.0, 0.14, v) * PI * 0.5;
                let lie = Vec3::NEG_Z * turn.cos() + out * side * turn.sin();
                mid + along * q * 0.5 * wide * lerp(0.84, 1.0, v) + lie * 0.050 + Vec3::Z * (v - 0.10).max(0.0) * len + out * side * (0.004 + 0.014 * (q * 7.0 + v * 2.0).cos() * v)
            },
        );
    }
    b.ribbon(FORE[L], mid - along * 0.070 + Vec3::Z * 0.040 + out * 0.056, Vec3::Z, along, 0.58, (0.086, 0.074), 4, cloth(COAT).tint(1.12), 0.4);
}
