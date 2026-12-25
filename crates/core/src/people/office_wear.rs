//! What people of the day have in common: shoes with soles, jackets with lapels, sleeves that end in
//! an opening, spectacles, and hair that grows in coils instead of locks.

use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

/// Paper, enamel, plastic: a colour and nothing woven into it.
pub(crate) fn plain(c: u32, rough: f32) -> Mat {
    Mat::hex(c, layer::NONE, rough)
}
pub(crate) fn brass() -> Mat {
    steel(0xd8a842, 0.26)
}
pub(crate) fn chrome() -> Mat {
    steel(0xc6ccd6, 0.28)
}

/// Points round a limb from `a` to `b`, a part `t` of the way along it.
pub(crate) fn around(a: Vec3, b: Vec3, t: f32, r: f32, n: usize) -> Vec<Vec3> {
    let x = (b - a).normalize().cross(Vec3::Z).normalize();
    (0..=n).map(|i| { let q = i as f32 / n as f32 * TAU; a.lerp(b, t) + (x * q.cos() + Vec3::Z * q.sin()) * r }).collect()
}

/// Where a straight line from `p` along `d` meets the cloth. The nearest place on a slope is not the
/// one in front of us, so whatever is drawn on shoulders and chest is laid on from in front.
pub(crate) fn meet(f: &Field, mut p: Vec3, d: Vec3) -> Vec3 {
    for _ in 0..48 {
        let x = f.eval(p);
        if x < 0.0005 {
            break;
        }
        p += d * x * 0.85;
    }
    p
}

/// Leaves of what is worn under a jacket only as much as shows in front, `half` to either side: the
/// rest would come through under the arms.
pub(crate) fn inlay(b: &Body, f: &mut Field, half: f32) {
    for x in [-1.0f32, 1.0] {
        f.carve_block(b.j(CHEST) + v3(x * (half + 0.25), 0.0, 0.0), v3(0.25, 0.6, 0.4), Quat::IDENTITY, 0.004);
    }
}

/// A line across a garment with holes in it: laid out on the `whole` of it, but only where something
/// is `left`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn across(b: &mut Body, whole: &Field, left: &Field, path: &[Vec3], w: f32, t: f32, lift: f32, m: Mat) {
    let on: Vec<Option<Vec3>> = path.iter().map(|p| project(whole, *p).0).map(|q| (left.eval(q).abs() < 0.004).then_some(q)).collect();
    for run in on.split(|q| q.is_none()).filter(|r| r.len() > 1) {
        let run: Vec<Vec3> = run.iter().flatten().copied().collect();
        b.band(whole, &run, w, t, lift, m);
    }
}

// ---------------------------------------------------------------- Shoes

/// How a shoe is cut.
#[derive(Clone, Copy)]
pub(crate) struct Shoe {
    /// How far it stands off the foot, and how high over the ground it ends.
    pub g: f32,
    pub top: f32,
    /// Thickness of the sole, under the toes and under the heel.
    pub sole: [f32; 2],
    pub upper: Mat,
    pub under: Mat,
    /// The toe, if it is made of something else.
    pub cap: Option<Mat>,
    pub laces: Option<Mat>,
    /// The thread that holds upper and sole together.
    pub welt: Option<Mat>,
}

/// Both shoes, down to the bow.
pub(crate) fn shoes(b: &mut Body, k: &Shoe) {
    let bulk = b.build.bulk.sqrt();
    let knee = b.j(SHIN[0]).y;
    let boot = k.top > 0.135;
    let mut f = Field::default();
    b.feet(&mut f, k.g, if boot { (k.top + 0.03 - 0.088) / (knee - 0.088) } else { 0.0 });
    let mut soles = Field::default();
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        // Cut off round the ankle: low shoes higher in front, where the tongue is.
        f.carve_block(v3(a.x, k.top + 0.20, a.z), v3(0.2, 0.20, 0.3), Quat::from_rotation_x(if boot { -0.06 } else { 0.12 }), 0.006);
        if !boot {
            f.push(Solid::Ball { c: v3(a.x, k.top + 0.002, a.z - 0.046), r: v3(0.024, 0.028, 0.010), rot: Quat::from_rotation_x(0.55) }, FOOT[s], 0.010, false);
        }
        let g = k.g * 0.55 + 0.003;
        soles.limb(FOOT[s], v3(a.x, 0.012, a.z + 0.038), v3(t.x, 0.012, t.z), 0.038 * bulk + g, 0.044 * bulk + g, 0.03);
        soles.ball(TOE[s], v3(t.x, 0.012, t.z - 0.032), v3(0.044, 0.032, 0.066) * bulk + g, 0.03);
        let (z0, z1) = (t.z - 0.095, a.z + 0.070);
        let q = Quat::from_rotation_x(-((k.sole[1] - k.sole[0]) / (z1 - z0)).atan());
        soles.carve_block(v3(a.x, (k.sole[0] + k.sole[1]) * 0.5, (z0 + z1) * 0.5) + q * Vec3::Y * 0.25, v3(0.3, 0.25, 0.5), q, 0.003);
        soles.carve_block(v3(a.x, -0.25, 0.0), v3(0.3, 0.25, 0.5), Quat::IDENTITY, 0.002);
        if k.sole[1] > 0.028 {
            // Between the heel and the ball of the foot there is air.
            soles.carve(v3(a.x, 0.0, lerp(a.z, t.z, 0.42)), v3(0.2, k.sole[1] * 0.42, 0.030), Quat::IDENTITY, 0.004);
        }
    }
    b.occlude(&f);
    let (upper, cap, toe) = (k.upper, k.cap.unwrap_or(k.upper), b.j(TOE[0]).z);
    let folds = |p: Vec3| {
        let r = |t: f32| (-(t / 0.010) * (t / 0.010)).exp();
        if boot { (r(p.y - 0.122 - p.z * 0.35) + 0.7 * r(p.y - 0.150 + p.z * 0.25)) * 0.0040 } else { 0.0 }
    };
    b.wear_folded(&f, 0.0080, 0.02, Some(&folds), &move |p, _| if p.z < toe - 0.034 { cap } else { upper });
    let under = k.under;
    b.wear(&soles, 0.0088, 0.02, &move |_, _| under);
    for s in 0..2 {
        let (a, t) = (b.j(FOOT[s]), b.j(TOE[s]));
        let x = SIDE[s];
        if k.cap.is_some() {
            let seam: Vec<Vec3> = (0..=10).map(|i| { let u = i as f32 / 5.0 - 1.0; v3(t.x + u * 0.075, 0.075 - 0.060 * u * u, toe - 0.034 + 0.010 * u * u) }).collect();
            b.band(&f, &seam, 0.0050, 0.0010, 0.0004, k.upper.tint(0.45));
        }
        if let Some(m) = k.laces {
            // Rows across the tongue, and a bow nobody has tied twice.
            let (y1, z1) = if boot { (k.top - 0.018, a.z - 0.060) } else { (k.top - 0.004, a.z - 0.050) };
            let rows = if boot { 6 } else { 4 };
            for i in 0..rows {
                let u = i as f32 / (rows - 1) as f32;
                let c = v3(a.x, 0.0, 0.0) + v3(0.0, lerp(0.080, y1, u.powf(1.3)), lerp(t.z + 0.036, z1, u.powf(0.7)));
                let row: Vec<Vec3> = (0..=6).map(|j| { let q = j as f32 / 3.0 - 1.0; c + v3(q * 0.021, 0.05, -0.05 + 0.010 * q * q) }).collect();
                b.band(&f, &row, 0.0066, 0.0028, 0.0006, m);
            }
            b.stud(&f, v3(a.x, y1 + 0.004, z1 - 0.06), |n| {
                n.with(m);
                for q in [-1.0f32, 1.0] {
                    n.tube(&[v3(0.0, 0.0, 0.003), v3(q * 0.012, 0.007, 0.009), v3(q * 0.023, 0.002, 0.008), v3(q * 0.015, -0.005, 0.006), v3(0.0, 0.0, 0.003)], &[0.0021; 5], 5, 0.8, Vec3::Z, true);
                    n.tube(&[v3(0.0, 0.0, 0.003), v3(q * 0.010, -0.014, 0.007), v3(q * 0.013, -0.028, 0.004)], &[0.0019; 3], 5, 0.8, Vec3::Z, true);
                }
            });
        }
        if let Some(m) = k.welt {
            let mid = (a.z + t.z) * 0.5 - 0.014;
            let line: Vec<Vec3> = (0..=34).map(|i| { let q = i as f32 / 34.0 * TAU; let z = mid - q.cos() * 0.150; v3(a.x + x * 0.004 + q.sin() * 0.085, lerp(k.sole[0], k.sole[1], saturate((z - t.z + 0.095) / 0.30)) * 0.76, z) }).collect();
            b.band(&soles, &line, 0.0036, 0.0011, 0.0006, m);
        }
    }
}

/// Trouser legs turned up over the shoes, `w` wide, a part `t` of the way from ankle to knee.
pub(crate) fn turnups(b: &mut Body, pants: &Field, m: Mat, t: f32, w: f32) {
    for s in 0..2 {
        let q = b.j(FOOT[s]).lerp(b.j(SHIN[s]), t);
        b.band(pants, &ring(q, q.y, Vec2::splat(0.085), 0.0, 1.0, 24), w, 0.0060, 0.0016, m);
        b.band(pants, &ring(q, q.y - w * 0.40, Vec2::splat(0.085), 0.0, 1.0, 24), 0.0032, 0.0070, 0.0016, m.tint(0.62));
    }
}

/// The fold somebody has ironed into the front of the trousers.
pub(crate) fn ironed(b: &mut Body, pants: &Field, m: Mat) {
    for s in 0..2 {
        let (t, n, a) = (b.j(THIGH[s]), b.j(SHIN[s]), b.j(FOOT[s]));
        let line: Vec<Vec3> = (0..=16).map(|i| { let u = i as f32 / 16.0; let p = if u < 0.5 { t.lerp(n, 0.25 + u * 1.5) } else { n.lerp(a, (u - 0.5) * 1.7) }; p + v3(SIDE[s] * 0.004, 0.0, -0.2) }).collect();
        b.band(pants, &line, 0.0032, 0.0010, 0.0004, m.tint(0.50));
    }
}

// ---------------------------------------------------------------- Sleeves, lapels, ties

/// Cuts both sleeves off square, a part `t` of the way down the forearm: a sleeve is a solid and ends
/// in a dome, but an opening has an edge.
pub(crate) fn square(b: &Body, f: &mut Field, t: f32) {
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        let d = (w - e).normalize();
        f.carve_block(e.lerp(w, t) + d * 0.15, v3(0.15, 0.12, 0.12), Quat::from_rotation_arc(Vec3::X, d), 0.003);
    }
}

/// The openings that belong there: short tubes from `t` on, `long` metres, `r` wide, dark inside.
/// `ribs` lines run down them if they are knitted.
pub(crate) fn openings(b: &mut Body, t: f32, long: f32, r: [f32; 2], m: Mat, ribs: usize) {
    for s in 0..2 {
        let (e, w) = (b.j(FORE[s]), b.j(HAND[s]));
        let d = (w - e).normalize();
        let x = d.cross(Vec3::Z).normalize();
        let at = |u: f32, a: f32, k: f32| e.lerp(w, t) + d * u * long + (x * a.cos() + Vec3::Z * a.sin()) * lerp(r[0], r[1], u) * k;
        let axis = |p: Vec3| p - e - d * (p - e).dot(d);
        let round = |u: f32, k: f32| -> Vec<Vec3> { (0..=26).map(|i| at(u, i as f32 / 26.0 * TAU, k)).collect() };
        let mut n = Builder::new();
        n.with(m);
        grid(&mut n, &[round(-0.35, 0.92), round(0.1, 1.0), round(0.6, 1.015), round(1.0, 1.0)], &axis);
        n.with(m.tint(0.30));
        n.ao = 0.4;
        grid(&mut n, &[round(1.0, 0.92), round(0.35, 0.90), round(0.22, 0.50), round(0.20, 0.02)], &|p| -axis(p) + d * 0.02);
        n.ao = 1.0;
        n.with(m.tint(1.06));
        n.tube(&round(1.0, 0.96), &[r[1] * 0.052; 27], 6, 1.0, d, false);
        n.with(m.tint(0.56));
        for i in 0..ribs {
            let a = i as f32 / ribs as f32 * TAU;
            n.tube(&[at(0.06, a, 1.008), at(0.5, a, 1.022), at(0.96, a, 1.012)], &[0.0011; 3], 4, 1.0, d, true);
        }
        b.attach(FORE[s], n);
    }
}

/// The turned-back front of a jacket from beside the throat down to the button at height `foot`: a
/// collar that ends in a notch, below it the lapel, which runs out to a point and home again.
pub(crate) fn lapels(b: &mut Body, on: &Field, foot: f32, wide: f32, m: Mat) {
    const EDGE: [(f32, f32); 9] = [(0.0, 0.34), (0.10, 0.50), (0.205, 0.72), (0.225, 0.46), (0.245, 1.0), (0.40, 0.93), (0.62, 0.66), (0.84, 0.30), (1.0, 0.02)];
    let n = b.j(NECK);
    let k = b.build.shoulders.max(0.8);
    let place = |s: f32, t: f32, w: f32, u: f32, lift: f32| {
        let x = lerp(0.058, 0.004, t.powf(0.85)) * k + wide * w * u;
        let (q, nn) = project(on, v3(s * x, lerp(n.y - 0.034, foot, t) + 0.020 * u * (1.0 - t), -0.3));
        q + nn * lift
    };
    // Straight from corner to corner, with a few points between.
    let mut rows = vec![];
    for q in EDGE.windows(2) {
        let n = ((q[1].0 - q[0].0) * 26.0).ceil().max(1.0) as usize;
        rows.extend((0..n).map(|i| { let x = i as f32 / n as f32; (lerp(q[0].0, q[1].0, x), lerp(q[0].1, q[1].1, x)) }));
    }
    rows.push(EDGE[8]);
    let mut mesh = Builder::new();
    for s in [-1.0f32, 1.0] {
        mesh.with(m);
        let net: Vec<Vec<Vec3>> = rows.iter().map(|&(t, w)| (0..=5).map(|i| { let u = i as f32 / 5.0; place(s, t, w, u, lerp(0.0090, 0.0050, u)) }).collect()).collect();
        grid(&mut mesh, &net, &|_| Vec3::NEG_Z);
        mesh.with(m.tint(0.34));
        let edge: Vec<Vec3> = rows.iter().map(|&(t, w)| place(s, t, w, 1.0, 0.0056)).collect();
        mesh.tube(&edge, &vec![0.0014; edge.len()], 5, 1.0, Vec3::NEG_Z, true);
    }
    b.lay(on, mesh);
}

/// A round button that lies on `on`.
pub(crate) fn button(b: &mut Body, on: &Field, p: Vec3, r: f32, m: Mat) {
    b.stud(on, p, |n| {
        n.with(m);
        n.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        n.lathe(&[(0.0, r * 0.52), (r * 0.62, r * 0.50), (r * 0.76, r * 0.66), (r * 0.92, r * 0.56), (r, 0.0)], 16, false);
        n.pop();
    });
}

/// A tie: the knot `drop` below the throat, its two ends up to the collar, and down to height `foot`.
/// The further it has been pulled down, the more it hangs to one side.
pub(crate) fn tie(b: &mut Body, on: &Field, drop: f32, foot: f32, w: f32, m: Mat, stripe: Option<Mat>) {
    let n = b.j(NECK);
    let loose = saturate((drop - 0.05) / 0.05);
    let knot = v3(-0.006 * loose, n.y - drop, -0.3);
    let at = |t: f32| v3(knot.x + 0.012 * loose * (t * 2.6).sin(), lerp(knot.y - 0.008, foot, t), -0.3);
    let wide = |t: f32| w * lerp(0.62, 1.0, smoothstep(0.0, 0.7, t));
    let mut mesh = Builder::new();
    mesh.with(m);
    let net: Vec<Vec<Vec3>> = (0..=14).map(|j| (0..=4).map(|i| { let (t, u) = (j as f32 / 14.0, i as f32 / 2.0 - 1.0); let (q, nn) = project(on, at(t) + Vec3::X * u * wide(t) * 0.5); q + nn * (0.0085 - 0.0030 * u * u) }).collect()).collect();
    grid(&mut mesh, &net, &|_| Vec3::NEG_Z);
    if let Some(c) = stripe {
        mesh.with(c);
        for i in 0..7 {
            let t = 0.09 + 0.135 * i as f32;
            let line: Vec<Vec3> = (0..=4).map(|j| { let u = j as f32 / 2.0 - 1.0; let (q, nn) = project(on, at(t + 0.030 * u) + Vec3::X * u * wide(t) * 0.49); q + nn * (0.0092 - 0.0030 * u * u) }).collect();
            mesh.tube(&line, &[0.0017; 5], 4, 0.5, Vec3::NEG_Z, true);
        }
    }
    b.lay(on, mesh);
    for x in [-1.0f32, 1.0] {
        // From the knot up and under the collar.
        let up: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(lerp(knot.x + x * 0.006, x * 0.050, t), lerp(knot.y + 0.004, n.y - 0.010, t.powf(0.85)), lerp(-0.16, -0.055, t)) }).collect();
        b.band(on, &up, 0.0130, 0.0030, 0.0030, m.tint(0.80));
    }
    b.stud(on, knot, |k| {
        k.with(m.tint(0.90));
        k.at(v3(0.0, 0.0, 0.0090), Quat::from_rotation_z(0.16 * loose));
        k.prism(&[Vec2::new(-0.0095, -0.0135), Vec2::new(0.0095, -0.0135), Vec2::new(0.0155, 0.0125), Vec2::new(-0.0155, 0.0125)], -0.0070, 0.0065);
        k.pop();
    });
}

// ---------------------------------------------------------------- Things on a head

/// The frame everything on a head is modelled in: its middle, for a head of size one.
pub(crate) fn on_head(b: &Body, m: &mut Builder) {
    m.push(glam::Mat4::from_scale_rotation_translation(Vec3::splat(b.build.head), Quat::IDENTITY, b.head()));
}

/// Spectacles in front of these eyes. `half` is the half width and half height of a glass, `corner` 2
/// for round ones, more for square ones.
pub(crate) fn glasses(m: &mut Builder, looks: &Face, half: [f32; 2], corner: f32, r: f32, rim: Mat) {
    let mid = Vec2::new(looks.eye[0] * 0.001 + 0.0008, looks.eye[1] * 0.001 - 0.0012);
    let far = skin_at(looks, 0.030, -0.020).0.z - 0.0165;
    let lens = |s: f32, a: f32, k: f32| {
        let (sn, cs) = a.sin_cos();
        let e = 2.0 / corner;
        let (x, y) = (mid.x + half[0] * k * cs.abs().powf(e) * cs.signum(), mid.y + half[1] * k * sn.abs().powf(e) * sn.signum());
        v3(s * x, y, far + 5.2 * (x - 0.012).max(0.0).powi(2))
    };
    for s in [-1.0f32, 1.0] {
        m.with(rim);
        let ring: Vec<Vec3> = (0..=32).map(|i| lens(s, i as f32 / 32.0 * TAU, 1.0)).collect();
        m.tube(&ring, &[r; 33], 6, 1.0, Vec3::Z, false);
        let hinge = lens(s, 0.34, 1.02);
        m.tube(&[hinge, v3(s * 0.0795, hinge.y - 0.001, -0.050), v3(s * 0.0812, -0.006, 0.006), v3(s * 0.0790, -0.020, 0.022)], &[r * 1.05; 4], 6, 1.0, Vec3::Y, true);
        // Two strokes of light: that is how glass is drawn. On the same side of both.
        m.with(Mat::glow(0xffffff, 0.42));
        for (a, l) in [(2.30f32, 0.52f32), (2.02, 0.30)] {
            let p = lens(s, if s > 0.0 { a } else { PI - a }, 0.70);
            let d = v3(0.0042, 0.0062, 0.0) * l;
            m.tube(&[p - d, p, p + d], &[0.0001, 0.00075 * l + 0.00025, 0.0001], 4, 0.4, Vec3::Z, true);
        }
    }
    m.with(rim);
    let (p, q) = (lens(-1.0, PI - 0.42, 1.0), lens(1.0, PI - 0.42, 1.0));
    m.tube(&[p, p.lerp(q, 0.25) + v3(0.0, 0.0030, -0.0030), p.lerp(q, 0.75) + v3(0.0, 0.0030, -0.0030), q], &[r; 4], 6, 1.0, Vec3::Y, true);
}

// ---------------------------------------------------------------- Hair in coils

/// Coils of hair, `n` of them all over a ball: short fat snails, each a little different. They are
/// shaded partly like the ball, so that light falls on the whole of it. Everything is measured on a
/// head of size one, and `keep` says in which directions there is hair at all.
#[allow(clippy::too_many_arguments)]
pub(crate) fn coils(m: &mut Builder, k: &Hair, c: Vec3, r: Vec3, n: usize, size: f32, seed: u32, keep: &dyn Fn(Vec3) -> bool) {
    const LONG: usize = 14;
    for i in 0..n {
        let j = |q: u32| hash01(i as i32, seed as i32, q) * 2.0 - 1.0;
        // Spread evenly, then shaken.
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let (s, q) = (i as f32 * 2.399_963).sin_cos();
        let flat = (1.0 - y * y).max(0.0).sqrt();
        let d = (v3(q * flat, y, s * flat) + v3(j(1), j(2), j(3)) * 0.09).normalize();
        if !keep(d) {
            continue;
        }
        let o = (d / r).normalize();
        let u = Quat::from_axis_angle(o, j(4) * PI) * o.any_orthonormal_vector();
        let w = o.cross(u);
        let big = size * (1.0 + 0.22 * j(5));
        let way = if j(6) > 0.0 { 1.0 } else { -1.0 };
        let p = c + d * r * (1.0 + 0.045 * j(7));
        let line: Vec<Vec3> = (0..=LONG).map(|i| { let t = i as f32 / LONG as f32; let a = way * t * 1.72 * TAU; p + (u * a.cos() + w * a.sin()) * big * lerp(1.0, 0.16, t.powf(0.85)) + o * big * lerp(-0.42, 0.52, t.sqrt()) }).collect();
        let thick: Vec<f32> = (0..=LONG).map(|i| { let t = i as f32 / LONG as f32; big * 0.47 * smoothstep(-0.10, 0.16, t) * lerp(1.0, 0.72, t) }).collect();
        let from = m.mesh.verts.len();
        m.with(k.mat(0.34 + 0.34 * saturate(o.y * 0.6 + 0.4) + 0.14 * j(8)));
        m.mat.rough = 0.5;
        m.ao = lerp(0.55, 1.0, smoothstep(-0.9, -0.1, o.y));
        m.tube(&line, &thick, 6, 1.0, o, true);
        let side = o.cross(Vec3::Y).normalize_or(Vec3::X);
        for v in &mut m.mesh.verts[from..] {
            let own = unpack_normal(v.normal);
            v.normal = pack_normal(o.lerp(own, 0.52).normalize_or(o), 0.0);
            // Hair like this drinks the light: no glints.
            v.uv = [(900 + i) as f32 * 4.0 + own.dot(side).clamp(-1.0, 1.0), 0.0];
        }
    }
    m.ao = 1.0;
}

/// A coil that has got away: a spring of hair, `len` long, that hangs from `p` along `dir`.
pub(crate) fn spring(m: &mut Builder, k: &Hair, p: Vec3, dir: Vec3, len: f32, r: f32, turns: f32) {
    let d = dir.normalize();
    let u = d.any_orthonormal_vector();
    let w = d.cross(u);
    let n = (turns * 9.0) as usize;
    let line: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * turns * TAU; p + d * len * t + (u * a.cos() + w * a.sin()) * r * smoothstep(0.0, 0.2, t) * lerp(1.0, 0.7, t) }).collect();
    let thick: Vec<f32> = (0..=n).map(|i| { let t = i as f32 / n as f32; r * 0.42 * (1.0 - t.powi(5)).max(0.05) }).collect();
    m.with(k.mat(0.45));
    m.tube(&line, &thick, 5, 1.0, d, true);
}

// ---------------------------------------------------------------- What a face has besides its features

/// Goes over the skin of a face that has just been made: `f` gets a place on it, millimetres to the
/// side and up from the middle of the head, and the colour, and says what is there instead.
pub(crate) fn tinted(b: &mut Body, from: usize, f: &dyn Fn(f32, f32, Vec3) -> Vec3) {
    let (c, hs) = (b.head(), b.build.head);
    for v in &mut b.mesh.verts[from..] {
        let m = v.v.mat[0] >> 5;
        let p = (Vec3::from(v.v.pos) - c) / hs * 1000.0;
        // The head, and what is under the jaw, but neither neck nor ears.
        if m != model::FACE && !(m == model::SKIN && p.y > -128.0 && p.y < -60.0 && p.z < 40.0) {
            continue;
        }
        let own = v.v.color.map(|x| x as f32 / 255.0);
        let col = f(p.x.abs(), p.y, v3(own[0] * own[0], own[1] * own[1], own[2] * own[2]));
        for k in 0..3 {
            v.v.color[k] = unorm8(col[k].max(0.0).sqrt());
        }
    }
}

/// Two days without a razor: a shade over jaw, chin and lip.
pub(crate) fn stubble(b: &mut Body, from: usize, looks: &Face, c: u32, how: f32) {
    let (m, c) = (looks.mouth[0], hex(c));
    tinted(b, from, &move |x, y, own| {
        // Its upper edge runs from the ear under the cheekbone to the corner of the mouth, and over the lip.
        let cheek = lerp(m + 5.0, -22.0, smoothstep(24.0, 70.0, x));
        let lip = m + 12.5 - 3.0 * smoothstep(8.0, 20.0, x);
        let edge = lerp(lip, cheek, smoothstep(17.0, 27.0, x));
        let k = smoothstep(edge + 4.0, edge - 9.0, y);
        // Bare below the lower lip, to both sides of the tuft there.
        let bare = smoothstep(8.0, 5.0, (x - 9.0).abs()) * smoothstep(5.0, 2.0, (y - m + 9.0).abs());
        let k = k * lerp(1.0, 0.72, smoothstep(34.0, 58.0, x));
        own.lerp(own * 0.40 + c * 0.60, how * k * (1.0 - 0.75 * bare))
    });
}
