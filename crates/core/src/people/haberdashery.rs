//! Buttons, braid, lapels, fringes: what is sewn on when the coat is finished, and whatever dangles
//! from it afterwards.

use crate::body::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Mat4, Quat, Vec2, Vec3};

/// A domed button, for [`Body::stud`]: it lies on the cloth and looks outwards.
pub(crate) fn button(m: &mut Builder, r: f32, mat: Mat) {
    m.with(mat);
    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    m.lathe(&[(0.0, r * 0.66), (r * 0.70, r * 0.52), (r, 0.0)], 14, false);
    m.pop();
}

/// `n` of them on the front, from one place to another.
pub(crate) fn buttons(b: &mut Body, on: &Field, from: Vec3, to: Vec3, n: usize, r: f32, mat: Mat) {
    for i in 0..n {
        let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
        b.stud(on, from.lerp(to, t), |m| button(m, r, mat));
    }
}

/// A small round brass thing in the shape of a door knocker, `r` in radius. Two people wear one,
/// and neither has noticed that about the other.
pub(crate) fn pin(m: &mut Builder, r: f32, mat: Mat) {
    m.with(mat);
    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    m.lathe(&[(0.0, r * 0.34), (r * 0.78, r * 0.30), (r, r * 0.12), (r, 0.0)], 22, true);
    m.pop();
    m.with(mat.tint(0.30));
    let ring = |k: f32, z: f32| -> Vec<Vec3> { (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; v3(a.sin() * r * k, -r * 0.16 - a.cos() * r * k, r * z) }).collect() };
    m.tube(&ring(0.55, 0.30), &[r * 0.15; 21], 6, 0.5, Vec3::Z, false);
    m.with(mat.tint(1.25));
    m.tube(&ring(0.55, 0.42), &[r * 0.105; 21], 7, 1.0, Vec3::Z, false);
    m.at(v3(0.0, r * 0.42, r * 0.34), Quat::IDENTITY);
    m.blob(1, |d| d * v3(0.20, 0.16, 0.18) * r);
    m.pop();
}

/// Points round a limb, a part `t` of the way from joint `p` to joint `q`; `lean` slants the ring,
/// `point` pulls it into a V on the outer side.
pub(crate) fn hoop(p: Vec3, q: Vec3, t: f32, r: f32, lean: f32, point: f32, n: usize) -> Vec<Vec3> {
    let d = (q - p).normalize();
    let x = d.cross(Vec3::Z).normalize();
    let out = if x.x * p.x < 0.0 { -x } else { x };
    (0..=n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            let v = (wrap_angle(a).abs() / PI).min(1.0);
            p.lerp(q, t) + (out * a.cos() + Vec3::Z * a.sin()) * r + d * (lean * a.cos() + point * (0.5 - v))
        })
        .collect()
}

/// The turned-back front of a coat, from beside the throat down to the button at height `foot`:
/// `top` is how far from the middle it begins, `wide` how broad it gets.
pub(crate) fn lapels(b: &mut Body, on: &Field, foot: f32, top: f32, wide: f32, m: Mat) {
    let n = b.j(NECK);
    let k = b.build.shoulders.max(0.8);
    let mut mesh = Builder::new();
    let place = |s: f32, t: f32, u: f32, lift: f32| {
        // The outer edge runs out to a point just under the collar, and home to the button.
        let w = wide * smoothstep(-0.05, 0.16, t) * (1.0 - t).max(0.0).powf(0.58);
        let x = lerp(top, 0.004, t.powf(0.85)) * k + w * u;
        let (q, nn) = project(on, v3(s * x, lerp(n.y - 0.036, foot, t) + 0.040 * u * (1.0 - t).powf(3.0), -0.3));
        q + nn * lift
    };
    for s in [-1.0f32, 1.0] {
        mesh.with(m);
        let rows: Vec<Vec<Vec3>> = (0..=22).map(|j| (0..=5).map(|i| { let u = i as f32 / 5.0; place(s, j as f32 / 22.0, u, lerp(0.0085, 0.0045, u)) }).collect()).collect();
        grid(&mut mesh, &rows, &|_| Vec3::NEG_Z);
        mesh.with(m.tint(0.42));
        let edge: Vec<Vec3> = (0..=22).map(|j| place(s, j as f32 / 22.0, 1.0, 0.0050)).collect();
        mesh.tube(&edge, &[0.0013; 23], 5, 1.0, Vec3::NEG_Z, true);
    }
    b.lay(on, mesh);
}

/// The lower half of a long coat whose lining one is meant to see when he turns round: otherwise like
/// [`crate::cast::skirt_with`].
pub(crate) fn lined(b: &mut Body, from: f32, to: f32, hem: f32, flare: f32, over: f32, out: Mat, lining: Mat, trim: Option<(Mat, f32)>, cords: Vec<Cord>) {
    let (k, span) = (b.build.hips.max(b.build.bulk), to - from);
    let wrap = span > 0.99;
    b.skirt(&Skirt {
        from,
        to,
        top: 0.026,
        hem,
        r0: Vec2::new(0.136 * b.build.hips.max(b.build.bulk * 0.92) + 0.018, 0.104 * b.build.bulk + 0.026) + over,
        r1: Vec2::new(0.178 + flare, 0.160 + flare) * k.sqrt() + over * 1.6,
        folds: 1.1,
        cols: (32.0 * span) as usize + 4,
        strings: (12.0 * span).ceil() as usize + if wrap { 0 } else { 1 },
        links: 4,
        wrap,
        clear: over * 2.8,
        stiff: 3.6,
        wind: 0.40,
        outside: out,
        inside: lining,
        trim,
        rag: 0.0,
        cords,
    });
}

/// Binds what was modelled along a line of points to a chain of its own, so that it swings, bends
/// and is late. Whatever lies before the first point stays with the body.
pub(crate) fn dangle(b: &mut Body, m: Builder, chain: Chain, pen: f32) {
    let (pts, parent) = (chain.pts.clone(), chain.parent);
    let links = pts.len() - 1;
    b.rig.chains.push(chain);
    let base = b.rig.chain_base(b.rig.chains.len() - 1);
    let mut out = m.finish().rigid(parent);
    for v in &mut out.verts {
        let p = Vec3::from(v.v.pos);
        let (mut near, mut x) = (f32::MAX, 0.0);
        for k in 0..links {
            let d = pts[k + 1] - pts[k];
            let t = (p - pts[k]).dot(d) / d.length_squared().max(1e-9);
            let e = p.distance_squared(pts[k] + d * t.clamp(0.0, 1.0));
            if e < near {
                (near, x) = (e, k as f32 + if k == 0 { t.min(1.0) } else { t.clamp(0.0, 1.0) });
            }
        }
        let held = 1.0 - smoothstep(-0.05, 0.40, x);
        let t = (x - 0.5).clamp(0.0, links as f32 - 1.0);
        let k = (t as usize).min(links - 1);
        let q = (k + 1).min(links - 1);
        let y = if q == k { 0.0 } else { smoothstep(0.0, 1.0, t - k as f32) };
        let mut w = vec![(parent, held), (base + k as u8, (1.0 - held) * (1.0 - y)), (base + q as u8, (1.0 - held) * y)];
        w.retain(|e| e.1 > 0.004);
        w.sort_by(|a, b| b.1.total_cmp(&a.1));
        (v.joints, v.weights) = pack_weights(&w);
    }
    let from = b.mesh.verts.len();
    b.mesh.append(out);
    b.mesh.pen(from, pen);
}

/// The same for something that does not bend, a lantern or a key: it hangs at `from` and swings as
/// one piece round it. `down` is where its weight is.
pub(crate) fn swinging(b: &mut Body, m: Builder, parent: u8, from: Vec3, down: Vec3, swing: f32, pen: f32) {
    b.rig.chains.push(Chain { parent, pts: vec![from, down], stiff: 0.6, drag: 1.1, gravity: 1.0, wind: 0.25, keep: Keep::Nothing, swing, next: None });
    let base = b.rig.chain_base(b.rig.chains.len() - 1);
    let start = b.mesh.verts.len();
    b.mesh.append(m.finish().rigid(base));
    b.mesh.pen(start, pen);
}

/// A tassel: a turned head and a skirt of threads, hanging `down` from `at`.
pub(crate) fn tassel(m: &mut Builder, at: Vec3, down: Vec3, len: f32, r: f32, mat: Mat) {
    let q = Quat::from_rotation_arc(Vec3::NEG_Y, down.normalize_or(Vec3::NEG_Y));
    m.push(Mat4::from_rotation_translation(q, at));
    m.with(mat);
    m.lathe(&[(0.0, 0.0), (r * 0.75, -r * 0.35), (r * 0.80, -r * 1.10), (r * 0.42, -r * 1.55), (r * 0.62, -r * 1.90)], 10, false);
    for i in 0..9 {
        let a = i as f32 / 9.0 * TAU;
        let o = v3(a.sin(), 0.0, a.cos());
        m.with(mat.tint([1.0, 0.80, 0.92][i % 3]));
        m.tuft(v3(0.0, -r * 1.55, 0.0) + o * r * 0.30, Vec3::NEG_Y + o * 0.22, o, len - r * 1.4 - 0.05 * len * (i % 2) as f32, r * 0.44, 0.0);
    }
    m.pop();
}

/// Washes colour over whatever has been added to a body since vertex `from`: `f` gets a place in the
/// rest pose and says what the colour there is multiplied by.
pub(crate) fn wash(b: &mut Body, from: usize, f: &dyn Fn(Vec3) -> Vec3) {
    for v in &mut b.mesh.verts[from..] {
        let k = f(Vec3::from(v.v.pos));
        for i in 0..3 {
            v.v.color[i] = unorm8(v.v.color[i] as f32 / 255.0 * k[i].max(0.0).sqrt());
        }
    }
}

/// Lines drawn on something flat, the way a pen writes when nobody is meant to read it: words of
/// different length on `rows` lines within a field `w` wide and `h` high, on the local XY plane.
/// `on` says where such a place is, and which way is out there, or that there is nothing to write on;
/// `r` is half as wide as the pen.
pub(crate) fn scribble(m: &mut Builder, w: f32, h: f32, rows: usize, r: f32, seed: u64, on: &dyn Fn(f32, f32) -> Option<(Vec3, Vec3)>) {
    let mut g = Rng::new(seed);
    let high = h / rows as f32;
    for row in 0..rows {
        let y = h * 0.5 - high * (row as f32 + 0.62);
        let end = if row + 1 == rows { w * g.range(-0.25, 0.10) } else { w * 0.5 - high * g.range(0.0, 1.2) };
        let mut x = -w * 0.5 + if row == 0 { high * 1.2 } else { 0.0 };
        while x < end - high * 0.7 {
            let long = (high * g.range(0.9, 3.4)).min(end - x);
            // One word: a line that goes up and down, and now and then higher than that.
            let n = (long / (high * 0.24)).ceil().max(2.0) as usize;
            let mut line: Vec<(Vec3, Vec3)> = vec![];
            for i in 0..=n {
                let up = if i % 2 == 0 { 0.0 } else if g.chance(0.22) { 0.62 } else { 0.30 };
                let down = if i % 2 == 0 && g.chance(0.10) { -0.24 } else { 0.0 };
                let yy = y + high * (up + down);
                match on(x + long * i as f32 / n as f32 + (yy - y) * 0.30, yy) {
                    Some(p) => line.push(p),
                    None => {
                        ink_line(m, &line, r);
                        line.clear();
                    }
                }
            }
            ink_line(m, &line, r);
            x += long + high * g.range(0.35, 0.60);
        }
    }
}

/// A stroke of a pen on a surface: places and which way is out there.
pub(crate) fn ink_line(m: &mut Builder, line: &[(Vec3, Vec3)], r: f32) {
    if line.len() < 2 {
        return;
    }
    let n = line.len();
    let base = m.mesh.verts.len() as u32;
    for (i, (p, o)) in line.iter().enumerate() {
        let d = (line[(i + 1).min(n - 1)].0 - line[i.saturating_sub(1)].0).normalize_or(Vec3::X);
        let side = o.cross(d).normalize_or(Vec3::Y);
        let r = r * if i == 0 || i + 1 == n { 0.55 } else { 1.0 };
        m.vert(*p - side * r, *o, Vec2::ZERO);
        m.vert(*p + side * r, *o, Vec2::ZERO);
    }
    for i in 0..n as u32 - 1 {
        let a = base + i * 2;
        m.quad_idx(a, a + 2, a + 3, a + 1);
    }
}
