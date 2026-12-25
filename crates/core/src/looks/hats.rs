//! Things on heads. Nobody remembers a face among eleven million, but everybody remembers the one
//! with the lampshade.
//!
//! Each of them says how much room it leaves for hair, and whatever stands higher is pressed down
//! under it: any of them goes with any haircut.

use super::extras::Head;
use super::faces::blend;
use super::hairs::STYLES;
use super::person::Person;
use crate::body::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::rig::{bone::*, *};
use crate::tailor::*;
use glam::{Mat4, Quat, Vec3};

const CROWN: u8 = 1;
const WELDER: u8 = 2;
const COSY: u8 = 3;
const SHADE: u8 = 4;
const DIVER: u8 = 5;
const WREATH: u8 = 6;
const CONE: u8 = 7;
const FUR: u8 = 8;

/// How high the hair of a cut stands over an ordinary head of hair, in millimetres.
pub fn pile(cut: u8) -> f32 {
    match STYLES[cut as usize].name {
        "Afro" => 34.0,
        "Spikes" => 16.0,
        "Shaved" | "Undercut" | "Headscarf" | "Cornrows and a puff" => -8.0,
        "Ringlets" => 10.0,
        _ => 0.0,
    }
}
/// Nothing that grows on top of a head has room under it.
pub fn covers(hat: u8) -> bool {
    matches!(hat, WELDER | COSY | SHADE | DIVER | CONE | FUR)
}
/// How much higher something that floats has to float.
pub fn tall(hat: u8) -> f32 {
    [0.0, 14.0, 74.0, 66.0, 108.0, 24.0, 0.0, 300.0, 60.0][hat as usize]
}
pub fn shows_hair(_hat: u8) -> bool {
    true
}

/// Room for hair between the skin and the hat, in millimetres, at an angle round from the front and
/// one up from the horizon.
fn room(hat: u8, az: f32, el: f32) -> f32 {
    const FREE: f32 = 400.0;
    // Held in a band round the head, free over it and under it.
    let band = |mid: f32, half: f32, tight: f32| lerp(tight, FREE, smoothstep(half, half + 46.0, (el - mid).abs()).powf(2.4));
    // Closed from an edge upwards.
    let cap = |edge: f32, tight: f32| if el > edge { tight } else { lerp(tight, FREE, smoothstep(0.0, 52.0, edge - el).powf(2.2)) };
    let front = smoothstep(130.0, 30.0, az.abs());
    match hat {
        CROWN => band(lerp(20.0, 36.0, front), 12.0, 15.0),
        WELDER => cap(lerp(12.0, 34.0, front), 14.0),
        COSY => cap(lerp(-8.0, 22.0, front), 15.0),
        SHADE => cap(24.0, 58.0),
        WREATH => band(lerp(14.0, 32.0, front), 8.0, 12.0),
        CONE => cap(28.0, 13.0),
        FUR => cap(lerp(-14.0, 22.0, front), 13.0),
        _ => FREE,
    }
}

/// Presses whatever has grown since vertex `from` and string `strings` into the room there is.
pub fn press(b: &mut Body, hat: u8, from: usize, strings: usize) {
    if hat == 0 {
        return;
    }
    let (c, hs) = (b.head(), b.build.head);
    if hat == DIVER {
        // It ends at the collar: what hangs lower stays at home today.
        let hung = |v: &SkinVertex| v.joints.iter().zip(v.weights).any(|(j, w)| w > 0 && *j as usize >= COUNT);
        let m = &mut b.mesh;
        let keep: Vec<u32> = m.idx.chunks_exact(3).filter(|t| t[0] < from as u32 || !t.iter().any(|i| hung(&m.verts[*i as usize]))).flatten().copied().collect();
        m.idx = keep;
        for v in &mut m.verts[from..] {
            if hung(v) {
                (v.joints, v.weights) = ([HEAD, 0, 0, 0], [255, 0, 0, 0]);
            }
        }
        b.rig.chains.truncate(strings);
    }
    let into = |p: Vec3| {
        let q = (p - c) / hs;
        if hat == DIVER {
            let o = v3(0.0, -0.004, 0.006);
            let d = q - o;
            let q = o + d * (0.126 / d.length().max(1e-4)).min(1.0);
            return c + v3(q.x, q.y.max(-0.112), q.z) * hs;
        }
        let d = (q - SKULL) / SKULL_R;
        let r = d.length().max(1e-4);
        let n = d / r;
        let (az, el) = (n.x.atan2(-n.z).to_degrees(), n.y.clamp(-1.0, 1.0).asin().to_degrees());
        let most = 1.0 + room(hat, az, el) / 88.0;
        if r <= most { p } else { c + (SKULL + n * SKULL_R * most) * hs }
    };
    for v in &mut b.mesh.verts[from..] {
        v.v.pos = into(v.v.pos.into()).into();
    }
    for k in &mut b.rig.chains[strings..] {
        k.pts.iter_mut().for_each(|p| *p = into(*p));
    }
}

/// Puts it on.
pub fn hat(b: &mut Body, p: &Person) {
    let h = Head::of(b);
    let k = h.mm(1000.0);
    let (a, c, t) = match p.dress {
        super::person::Dress::Night { dyes, .. } => (cloth(dyes[0]), cloth(dyes[1]), cloth(dyes[2])),
        super::person::Dress::Day { dye, .. } => (cloth(dye), cloth(0xe9e1d0), cloth(dye)),
    };
    let mut m = Builder::new();
    let from = b.mesh.verts.len();
    match p.hat {
        CROWN => paper_crown(&mut m, &h, k),
        WELDER => welder(&mut m, &h, k, a),
        COSY => cosy(&mut m, &h, k, a, c, t),
        SHADE => shade(&mut m, &h, k, c, t),
        DIVER => diver(b, &mut m, &h, k),
        WREATH => wreath(&mut m, &h, k),
        CONE => cone(&mut m, &h, k),
        FUR => fur(&mut m, &h, k),
        _ => return,
    }
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.95);
}

/// Somebody has read as far as page two and then made something sensible of it.
fn paper_crown(m: &mut Builder, h: &Head, k: f32) {
    let page = Mat { emissive: 0.10, ..Mat::hex(0xf4ede0, layer::NONE, 0.85) };
    let line = Mat::hex(0x8f93a3, layer::NONE, 0.8);
    m.at(h.at(0.0, 58.0, -14.0), Quat::from_rotation_z(-0.10) * Quat::from_rotation_x(-0.13));
    let n = 7;
    let high = |u: f32| {
        // Seven points, and two of them have been sat on.
        let i = (u * n as f32).floor();
        let f = (u * n as f32).fract();
        let tall = [66.0, 74.0, 60.0, 70.0, 52.0, 72.0, 62.0][i as usize % 7];
        lerp(22.0, tall, 1.0 - (f * 2.0 - 1.0).abs())
    };
    let at = |u: f32, y: f32, out: f32| {
        let a = u * TAU;
        // Folded, not bent: it has as many corners as points.
        let c = (u * n as f32).fract() - 0.5;
        let flat = (PI / n as f32).cos() / (c * TAU / n as f32).cos();
        let r = lerp(1.0, 1.06, y / 70.0) * lerp(1.0, flat, 0.7) + 0.0;
        v3(a.sin() * (88.0 * r + out), y, a.cos() * (102.0 * r + out)) * 0.001 * k
    };
    for (out, s, tint) in [(0.0f32, 1.0f32, 1.0f32), (-1.4, -1.0, 0.80)] {
        m.with(page.tint(tint));
        for q in 0..n {
            // Every point is a face of its own.
            let net: Vec<Vec<Vec3>> = (0..=3).map(|j| (0..=6).map(|i| { let u = (q as f32 + (i as f32 / 6.0).clamp(0.0005, 0.9995)) / n as f32; at(u, lerp(0.0, high(u), j as f32 / 3.0), out) }).collect()).collect();
            grid(m, &net, &|p| v3(p.x, 0.0, p.z) * s);
        }
    }
    // The hem is turned up once.
    m.with(page.tint(0.93));
    let net: Vec<Vec<Vec3>> = (0..=2).map(|j| (0..=56).map(|i| at((i as f32 / 56.0).min(0.9999), 15.0 * j as f32 / 2.0, 2.2)).collect()).collect();
    grid(m, &net, &|p| v3(p.x, 0.0, p.z));
    // Clauses, all the way round, and one of them has been stamped.
    for q in 0..n {
        for (j, (y, w)) in [(21.0f32, 0.34f32), (27.0, 0.40), (33.0, 0.30), (39.0, 0.20)].into_iter().enumerate() {
            m.with(line);
            let mid = (q as f32 + 0.5) / n as f32;
            let cut = w * [1.0, 0.8, 0.9, 0.7, 1.0, 0.75, 0.95][(q + j) % 7];
            let row: Vec<Vec3> = (0..=4).map(|i| at(mid + lerp(-0.5, 0.5, i as f32 / 4.0) * cut / n as f32, y, 0.9)).collect();
            m.tube(&row, &[0.0010 * k; 5], 4, 0.4, Vec3::Y, true);
        }
    }
    let mid = 3.42 / n as f32;
    m.with(Mat { emissive: 0.15, ..Mat::hex(0xe03522, layer::NONE, 0.7) });
    let ring: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; at(mid + 0.026 * a.cos(), 33.0 + 14.0 * a.sin(), 1.6) }).collect();
    m.tube(&ring, &[0.0014 * k; 25], 5, 0.5, Vec3::Z, false);
    m.tube(&[at(mid - 0.030, 29.0, 1.8), at(mid + 0.030, 37.0, 1.8)], &[0.0034 * k; 2], 5, 0.3, Vec3::Z, true);
    m.pop();
}

/// Pushed up: it is hot under there, and the view is better.
fn welder(m: &mut Builder, h: &Head, k: f32, dye: Mat) {
    let strap = leather(0x2c2a30);
    m.with(strap);
    let band = |el: f32, off: f32| -> Vec<Vec3> { (0..=44).map(|i| { let a = i as f32 / 44.0 * 360.0 - 180.0; h.at(0.0, 0.0, 0.0) + over(a, lerp(el - 26.0, el, smoothstep(150.0, 40.0, a.abs())), off) * k }).collect() };
    m.tube(&band(36.0, 16.0), &[0.0085 * k; 45], 8, 0.42, Vec3::Y, false);
    let over_top: Vec<Vec3> = (0..=20).map(|i| { let a = lerp(-1.25, 1.25, i as f32 / 20.0); h.at(a.sin() * 92.0, 14.0 + a.cos() * 108.0, -10.0) }).collect();
    m.tube(&over_top, &[0.0080 * k; 21], 8, 0.42, Vec3::Y, true);
    // It turns on two screws at the temples.
    let hinge = h.at(0.0, 22.0, 0.0);
    m.push(Mat4::from_translation(hinge) * Mat4::from_quat(Quat::from_rotation_x(1.12)));
    let shell = Mat { rough: 0.40, ..dye };
    let at = |u: f32, v: f32, out: f32| {
        // Closed, it would reach from the hair to the throat.
        let y = lerp(66.0, -124.0, v);
        let a = u * lerp(1.42, 1.18, v * v);
        let r = lerp(1.0, 0.80, smoothstep(0.55, 1.0, v)) * lerp(0.90, 1.0, smoothstep(0.0, 0.25, v));
        v3(a.sin() * (100.0 * r + out), y, -(a.cos() * (118.0 * r + out) + 4.0)) * 0.001 * k
    };
    for (out, s, tint) in [(0.0f32, 1.0f32, 1.0f32), (-3.5, -1.0, 0.35)] {
        m.with(shell.tint(tint));
        let net: Vec<Vec<Vec3>> = (0..=14).map(|j| (0..=26).map(|i| at(i as f32 / 13.0 - 1.0, j as f32 / 14.0, out)).collect()).collect();
        grid(m, &net, &|p| v3(p.x, 0.0, p.z - 0.02 * k) * s);
    }
    m.with(shell.tint(0.6));
    let mut rim: Vec<Vec3> = (0..=20).map(|i| at(i as f32 / 10.0 - 1.0, 0.0, -1.5)).collect();
    rim.extend((1..=14).map(|j| at(1.0, j as f32 / 14.0, -1.5)));
    rim.extend((0..20).rev().map(|i| at(i as f32 / 10.0 - 1.0, 1.0, -1.5)));
    rim.extend((0..14).rev().map(|j| at(-1.0, j as f32 / 14.0, -1.5)));
    m.tube(&rim, &vec![0.0034 * k; rim.len()], 6, 1.0, Vec3::Z, false);
    // The window: black glass in a steel frame, with a piece of sky in it.
    for (out, w, hi, mat) in [(3.0f32, 0.50f32, 0.120f32, steel(0x9aa0ae, 0.32)), (5.0, 0.42, 0.088, Mat { emissive: 0.05, ..Mat::hex(0x0e1b22, layer::NONE, 0.06) })] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=3).map(|j| (0..=12).map(|i| at((i as f32 / 6.0 - 1.0) * w, 0.385 + (j as f32 / 1.5 - 1.0) * hi, out)).collect()).collect();
        grid(m, &net, &|p| v3(p.x, 0.0, p.z));
    }
    m.with(Mat { emissive: 0.7, ..Mat::hex(0x9fe4f0, layer::NONE, 0.3) });
    m.tube(&[at(-0.34, 0.45, 5.8), at(-0.22, 0.32, 5.8)], &[0.0030 * k, 0.0012 * k], 5, 0.4, Vec3::Z, true);
    // Somebody has painted teeth on it. It was a long shift.
    m.with(Mat::hex(0xf2ece0, layer::NONE, 0.7));
    for i in 0..8 {
        let u = (i as f32 - 3.5) * 0.098;
        let v = 0.70 + 0.55 * u * u;
        let (p, q, r, s) = (at(u - 0.042, v, 0.9), at(u + 0.042, v, 0.9), at(u, v + 0.085, 0.9), at(u, v - 0.004, 0.9));
        m.tri3(p, r, s);
        m.tri3(s, r, q);
        m.tri3(p, s, r);
        m.tri3(s, q, r);
    }
    m.pop();
    m.with(steel(0xaab0be, 0.3));
    for x in [-1.0f32, 1.0] {
        m.cylinder(h.at(x * 92.0, 22.0, 0.0), h.at(x * 110.0, 22.0, 0.0), 0.0130 * k, 0.0110 * k, 12, true);
    }
}

/// Knitted for a teapot by somebody's aunt. The hole for the spout is over the left ear.
fn cosy(m: &mut Builder, h: &Head, k: f32, a: Mat, c: Mat, t: Mat) {
    let ribs = 26.0;
    let line = |az: f32| lerp(-12.0, 19.0, smoothstep(140.0, 40.0, az.abs()));
    let at = |az: f32, v: f32| {
        let el = lerp(90.0, line(az), v);
        let rib = (az.to_radians() * ribs).cos();
        let puff = 21.0 + 13.0 * (v * PI).sin() + 3.6 * rib.abs().powf(0.6) * smoothstep(0.05, 0.25, v) + 9.0 * smoothstep(0.35, 0.0, v);
        h.at(0.0, 0.0, 0.0) + over(az, el, puff) * k
    };
    let rows = 26;
    let cols = 156;
    // Stripes, as wide as the wool lasted.
    let hue = |v: f32| match (v * 9.0) as usize {
        0 | 1 | 4 | 7 => a,
        2 | 5 => c,
        3 | 6 => t,
        _ => a.tint(0.84),
    };
    for r in 0..rows {
        let (v0, v1) = (r as f32 / rows as f32, (r + 1) as f32 / rows as f32);
        m.with(hue((v0 + v1) * 0.5));
        let net: Vec<Vec<Vec3>> = [v0, v1].iter().map(|v| (0..=cols).map(|i| at(i as f32 / cols as f32 * 360.0 - 180.0, *v)).collect()).collect();
        let mid = h.at(0.0, 10.0, -14.0);
        grid(m, &net, &|p| p - mid);
    }
    // A frill round the bottom.
    m.with(c);
    let frill: Vec<Vec3> = (0..=120).map(|i| { let az = i as f32 / 120.0 * 360.0 - 180.0; h.at(0.0, 0.0, 0.0) + over(az, line(az) - 2.0 + 2.4 * (i as f32 * 0.9).sin(), 25.0 + 2.6 * (i as f32 * 0.9).cos()) * k }).collect();
    m.tube(&frill, &vec![0.0066 * k; 121], 7, 1.0, Vec3::Y, false);
    // Where the spout goes, and a flap for the handle on the other side.
    m.with(t);
    let hole: Vec<Vec3> = (0..=24).map(|i| { let q = i as f32 / 24.0 * TAU; h.at(0.0, 0.0, 0.0) + over(-88.0 + 15.0 * q.cos(), 32.0 + 13.0 * q.sin(), 36.0) * k }).collect();
    m.tube(&hole, &[0.0050 * k; 25], 7, 1.0, Vec3::X, false);
    m.with(a.tint(0.25));
    let o = h.at(0.0, 0.0, 0.0) + over(-88.0, 32.0, 34.0) * k;
    for i in 0..24 {
        m.tri3(o, hole[i], hole[i + 1]);
        m.tri3(o, hole[i + 1], hole[i]);
    }
    // The pompon.
    let top = h.at(0.0, 158.0, -16.0);
    for i in 0..58 {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / 58.0;
        let q = i as f32 * 2.4;
        let d = v3(q.cos() * (1.0 - y * y).sqrt(), y, q.sin() * (1.0 - y * y).sqrt());
        m.with([t, c, a][i % 3].tint(lerp(0.85, 1.12, 0.5 + 0.5 * y)));
        m.tuft(top + d * 0.008 * k, d, d.any_orthonormal_vector(), (0.024 + 0.004 * (i % 4) as f32) * k, 0.0105 * k, 0.05);
    }
    m.with(a.tint(0.7));
    m.at(top, Quat::IDENTITY);
    m.blob(1, |d| d * 0.018 * k);
    m.pop();
}

/// It still works. That is the best thing about it, and also the reason why one is always found.
fn shade(m: &mut Builder, h: &Head, k: f32, silk: Mat, trim: Mat) {
    m.at(h.at(2.0, 30.0, -8.0), Quat::from_rotation_z(-0.09) * Quat::from_rotation_x(0.05));
    let (r0, r1, high) = (0.166 * k, 0.090 * k, 0.158 * k);
    let n = 48u32;
    let at = |i: f32, v: f32, out: f32| {
        let a = i / n as f32 * TAU;
        let pleat = 0.0042 * k * (a * 24.0).cos().abs();
        // A waist, as such things have.
        let r = lerp(r0, r1, v) - 0.013 * k * (v * PI).sin() + pleat + out;
        v3(a.sin() * r, v * high, a.cos() * r)
    };
    let lit = Mat { emissive: 0.34, color: silk.color.lerp(hex(0xffd9a0), 0.45), ..silk };
    for (out, s, mat) in [(0.0f32, 1.0f32, lit), (-0.0022 * k, -1.0, Mat { emissive: 0.95, ..Mat::hex(0xffe2ae, layer::NONE, 0.7) })] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=7).map(|j| (0..=n * 2).map(|i| at(i as f32 * 0.5, j as f32 / 7.0, out)).collect()).collect();
        grid(m, &net, &|p| v3(p.x, 0.0, p.z) * s);
    }
    m.with(trim);
    for (v, r) in [(0.0f32, 0.0052f32), (0.055, 0.0026), (1.0, 0.0052)] {
        let ring: Vec<Vec3> = (0..=n).map(|i| at(i as f32, v, 0.0030 * k)).collect();
        m.tube(&ring, &vec![r * k; n as usize + 1], 7, 1.0, Vec3::Y, false);
    }
    // Fringe: forty tassels, of which thirty-nine are left.
    for i in 0..40 {
        if i == 13 {
            continue;
        }
        let q = at(i as f32 * n as f32 / 40.0, 0.0, 0.0);
        m.tuft(q, Vec3::NEG_Y, v3(q.x, 0.0, q.z).normalize(), 0.017 * k, 0.0046 * k, 0.05);
    }
    // The frame it hangs on, the bulb, and the chain.
    m.with(steel(0xd0a04a, 0.3));
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.4;
        m.tube(&[v3(0.0, high * 0.96, 0.0), v3(a.sin() * r1, high * 0.99, a.cos() * r1)], &[0.0022 * k; 2], 5, 1.0, Vec3::Y, false);
    }
    m.lathe(&[(0.0, high * 1.10), (0.010 * k, high * 1.06), (0.013 * k, high * 0.97), (0.0, high * 0.95)], 12, false);
    let chain: Vec<Vec3> = (0..=14).map(|i| v3(0.112 * k, 0.012 * k - i as f32 * 0.0088 * k, -0.082 * k)).collect();
    m.tube(&chain, &(0..=14).map(|i| if i % 2 == 0 { 0.0024 * k } else { 0.0010 * k }).collect::<Vec<_>>(), 6, 1.0, Vec3::Z, true);
    m.with(trim);
    m.at(chain[14], Quat::IDENTITY);
    m.blob(1, |d| d * 0.0072 * k);
    m.pop();
    m.pop();
}

/// Copper, three windows and a door, and the door is open: one can hear oneself think in there, but
/// nobody else.
fn diver(b: &mut Body, m: &mut Builder, h: &Head, k: f32) {
    let copper = steel(0xc07a44, 0.34);
    let brass = steel(0xe0b050, 0.28);
    let c = h.at(0.0, -6.0, -4.0);
    m.at(c, Quat::IDENTITY);
    let r = 0.146 * k;
    // A ball with a round hole in front: rings run round the way one looks.
    let hole = 0.60f32;
    let n = 40u32;
    for (rr, s, mat) in [(r, 1.0f32, copper), (r - 0.006 * k, -1.0, copper.tint(0.32))] {
        m.with(mat);
        let net: Vec<Vec<Vec3>> = (0..=18)
            .map(|j| {
                let t = lerp(hole, PI, j as f32 / 18.0);
                (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; let d = v3(t.sin() * a.cos(), t.sin() * a.sin(), -t.cos()); let p = d * rr; v3(p.x, p.y.max(-0.128 * k), p.z) }).collect()
            })
            .collect();
        grid(m, &net, &|p| p * s);
    }
    let ring = |z: f32, rr: f32| -> Vec<Vec3> { (0..=36).map(|i| { let a = i as f32 / 36.0 * TAU; v3(a.cos() * rr, a.sin() * rr, z) }).collect() };
    m.with(brass);
    let edge = r * hole.sin();
    m.tube(&ring(-r * hole.cos() - 0.004 * k, edge), &[0.0095 * k; 37], 8, 1.0, Vec3::Z, false);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.2;
        m.at(v3(a.cos() * edge, a.sin() * edge, -r * hole.cos() - 0.013 * k), Quat::IDENTITY);
        m.blob(1, |d| d * 0.0048 * k);
        m.pop();
    }
    // The door, on its hinge at the side.
    m.push(Mat4::from_translation(v3(edge + 0.010 * k, 0.0, -r * hole.cos() - 0.006 * k)) * Mat4::from_quat(Quat::from_rotation_y(-2.05)));
    m.at(v3(-edge, 0.0, 0.0), Quat::IDENTITY);
    m.with(brass);
    m.tube(&ring(0.0, edge * 0.94), &[0.0085 * k; 37], 8, 1.0, Vec3::Z, false);
    m.with(Mat { emissive: 0.18, ..Mat::hex(0x7cb8c0, layer::NONE, 0.10) });
    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    m.disc(0.002 * k, edge * 0.92, 28, true);
    m.disc(-0.002 * k, edge * 0.92, 28, false);
    m.pop();
    m.with(brass);
    for a in [0.0f32, PI * 0.5] {
        m.at(Vec3::ZERO, Quat::from_rotation_z(a));
        m.cylinder(v3(-edge * 0.92, 0.0, 0.0), v3(edge * 0.92, 0.0, 0.0), 0.0040 * k, 0.0040 * k, 7, false);
        m.pop();
    }
    m.pop();
    m.pop();
    // Two small windows at the sides, one on top, and the pipe the air comes through.
    for d in [v3(1.0, 0.12, 0.10), v3(-1.0, 0.12, 0.10), v3(0.0, 0.92, -0.42)] {
        let d = d.normalize();
        m.at(d * r * 0.97, Quat::from_rotation_arc(Vec3::Z, d));
        m.with(brass);
        m.tube(&ring(0.004 * k, 0.040 * k), &[0.0075 * k; 37], 8, 1.0, Vec3::Z, false);
        m.with(Mat { emissive: 0.10, ..Mat::hex(0x24505c, layer::NONE, 0.08) });
        m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        m.disc(0.007 * k, 0.039 * k, 24, true);
        m.pop();
        m.with(brass);
        m.cylinder(v3(-0.038 * k, 0.0, 0.010 * k), v3(0.038 * k, 0.0, 0.010 * k), 0.0026 * k, 0.0026 * k, 6, false);
        m.pop();
    }
    let pipe: Vec<Vec3> = [v3(-0.052, 0.090, 0.090), v3(-0.066, 0.118, 0.128), v3(-0.074, 0.112, 0.172), v3(-0.070, 0.070, 0.196)].iter().map(|p| *p * k).collect();
    let pipe: Vec<Vec3> = (0..=14).map(|i| curve(&pipe, i as f32 / 14.0)).collect();
    m.with(brass);
    m.tube(&pipe, &(0..=14).map(|i| 0.0145 * k * if i % 2 == 0 { 1.0 } else { 0.88 }).collect::<Vec<_>>(), 10, 1.0, Vec3::X, true);
    // The seam over the crown, with rivets.
    for x in [-1.0f32, 1.0] {
        for i in 0..11 {
            let a = lerp(-0.62, 2.5, i as f32 / 10.0);
            let d = v3(x * 0.30, a.cos(), a.sin()).normalize();
            m.at(d * (r + 0.001 * k), Quat::IDENTITY);
            m.blob(1, |d| d * 0.0046 * k);
            m.pop();
        }
    }
    m.pop();
    // The collar stays on the shoulders when the head turns.
    let n = b.j(NECK);
    let wide = b.j(ARM[R]).x;
    let mut s = Builder::new();
    s.at(v3(0.0, n.y + 0.002, 0.010), Quat::IDENTITY);
    let (x, y0) = (0.114 * k, h.at(0.0, -118.0, 0.0).y - n.y);
    s.with(copper);
    let out = (wide * 0.92).max(x * 1.28);
    let rows: Vec<Vec<Vec3>> = [(1.0f32, y0 + 0.006), (1.04, y0 - 0.014), (1.02, y0 - 0.022)].iter().map(|(q, y)| (x * q, x * q, *y)).chain([(lerp(x, out, 0.55), x * 1.24, -0.002), (out, x * 1.36, -0.044), (out * 1.02, x * 1.40, -0.068)]).map(|(rx, rz, y)| (0..=48).map(|i| { let a = i as f32 / 48.0 * TAU; v3(a.sin() * rx, y - 0.018 * a.cos().abs() * smoothstep(0.0, -0.05, y), a.cos() * rz) }).collect()).collect();
    grid(&mut s, &rows, &|p| v3(p.x, 0.05, p.z));
    s.with(copper.tint(0.4));
    let inner: Vec<Vec<Vec3>> = rows.iter().map(|r| r.iter().map(|p| *p - v3(p.x, 0.0, p.z).normalize_or(Vec3::Z) * 0.004 - Vec3::Y * 0.003).collect()).collect();
    grid(&mut s, &inner, &|p| -v3(p.x, 0.05, p.z));
    s.with(brass);
    s.tube(&rows[1], &[0.0072; 49], 8, 1.0, Vec3::Y, false);
    s.tube(&rows[5], &[0.0066; 49], 8, 1.0, Vec3::Y, false);
    for i in 0..12 {
        let q = rows[4][i * 4 + 2];
        s.at(q, Quat::IDENTITY);
        s.blob(1, |d| d * 0.0074);
        s.pop();
    }
    s.pop();
    b.attach(CHEST, s);
}

/// The last sheaf of the year. Whoever wears it has to dance with everybody.
fn wreath(m: &mut Builder, h: &Head, k: f32) {
    let (straw, gold, green) = (cloth(0xc89a3c), cloth(0xe8c25c), Mat::hex(0x6f8a3e, layer::NONE, 0.8).model(model::FOLIAGE));
    let at = |a: f32, off: f32| h.at(0.0, 0.0, 0.0) + over(a, lerp(14.0, 34.0, smoothstep(150.0, 20.0, wrap_angle(a.to_radians()).abs().to_degrees())), 17.0 + off) * k;
    for q in 0..3 {
        m.with(straw.tint([0.85, 1.0, 1.12][q]));
        let line: Vec<Vec3> = (0..=60).map(|i| { let a = i as f32 * 6.0; let w = (a.to_radians() * 7.0 + q as f32 * TAU / 3.0).sin_cos(); at(a, 4.0 * w.0) + Vec3::Y * 0.0042 * k * w.1 }).collect();
        m.tube(&line, &[0.0046 * k; 61], 6, 1.0, Vec3::Y, false);
    }
    // Ears of wheat, all lying the same way round, some of them standing up for themselves.
    for i in 0..26 {
        let a = i as f32 * 360.0 / 26.0 + 4.0 * hash01(i, 1, 1);
        let p = at(a, 4.0);
        let round = (at(a + 6.0, 4.0) - at(a - 6.0, 4.0)).normalize();
        let out = (p - h.at(0.0, 20.0, -14.0)).normalize();
        let up = if i % 5 == 2 { 1.15 } else { 0.24 + 0.34 * hash01(i, 2, 1) };
        let d = (round + Vec3::Y * up + out * (0.35 + 0.35 * hash01(i, 3, 1))).normalize();
        let long = (0.050 + 0.018 * hash01(i, 4, 1)) * k * if up > 1.0 { 1.5 } else { 1.0 };
        m.with(straw);
        m.cylinder(p, p + d * long * 0.45, 0.0014 * k, 0.0012 * k, 5, false);
        let side = d.cross(out).normalize();
        for j in 0..5 {
            let q = p + d * long * (0.36 + 0.14 * j as f32);
            for s in [-1.0f32, 1.0] {
                m.with(gold.tint(0.92 + 0.05 * j as f32));
                m.tuft(q, d + side * s * 0.62, out, 0.0165 * k, 0.0046 * k, 0.12);
            }
        }
        m.with(gold);
        m.tuft(p + d * long * 0.98, d, out, 0.024 * k, 0.0034 * k, 0.0);
    }
    for i in 0..9 {
        let a = 20.0 + i as f32 * 41.0;
        let p = at(a, 5.0);
        let out = (p - h.at(0.0, 20.0, -14.0)).normalize();
        m.with(green);
        m.tuft(p, (out * 0.5 + Vec3::NEG_Y * 0.4 + Vec3::X * (a.to_radians().cos())).normalize(), out, 0.036 * k, 0.0075 * k, 0.10);
    }
    // Three poppies that were in the way of the scythe.
    for (a, s) in [(-46.0f32, 1.0f32), (-24.0, 0.78), (128.0, 0.92)] {
        let p = at(a, 13.0);
        let out = (p - h.at(0.0, 6.0, -14.0)).normalize();
        m.at(p, Quat::from_rotation_arc(Vec3::Y, out));
        for q in 0..5 {
            let t = q as f32 / 5.0 * TAU;
            m.with(Mat::hex(if q % 2 == 0 { 0xe0402c } else { 0xc83022 }, layer::NONE, 0.7).model(model::FOLIAGE));
            m.at(v3(t.sin() * 0.009, 0.003 + 0.001 * q as f32, t.cos() * 0.009) * k * s, Quat::from_rotation_y(t) * Quat::from_rotation_x(0.55));
            m.blob(1, |d| d * v3(0.0125, 0.0024, 0.0130) * k * s);
            m.pop();
        }
        m.with(cloth(0x1d1a24));
        m.at(v3(0.0, 0.007, 0.0) * k * s, Quat::IDENTITY);
        m.blob(1, |d| d * 0.0052 * k * s);
        m.pop();
        m.pop();
    }
}

/// Stands for: caution. Also stands very well on a head.
fn cone(m: &mut Builder, h: &Head, k: f32) {
    let orange = Mat { emissive: 0.08, ..Mat::hex(0xf0602a, layer::NONE, 0.55) };
    let white = Mat { emissive: 0.22, ..Mat::hex(0xf4f4f0, layer::NONE, 0.4) };
    m.at(h.at(0.0, 66.0, -14.0), Quat::from_rotation_z(0.13) * Quat::from_rotation_x(0.07));
    let r = |y: f32| lerp(0.099, 0.021, y / 0.300) * k;
    let bands = [(0.000f32, 0.085f32, orange), (0.085, 0.150, white), (0.150, 0.195, orange), (0.195, 0.238, white), (0.238, 0.300, orange)];
    for (a, b, mat) in bands {
        m.with(mat);
        m.lathe(&[(r(a), a * k), (r(b), b * k)], 32, false);
    }
    m.with(orange.tint(0.5));
    m.lathe(&[(r(0.300), 0.300 * k), (r(0.300) * 0.62, 0.300 * k), (r(0.300) * 0.55, 0.270 * k)], 20, true);
    // The foot, with the number of the street it is missed in, and one corner that a van has met.
    m.with(orange.tint(0.86));
    let half = 0.134 * k;
    let foot = |u: f32, v: f32, y: f32| {
        let bent = smoothstep(0.55, 1.0, u) * smoothstep(0.2, 1.0, v);
        v3(u * half, y + 0.030 * k * bent, v * half * (1.0 - 0.06 * bent))
    };
    for (y, s) in [(0.004f32, 1.0f32), (-0.014, -1.0)] {
        let net: Vec<Vec<Vec3>> = (0..=8).map(|j| (0..=8).map(|i| foot(i as f32 / 4.0 - 1.0, j as f32 / 4.0 - 1.0, y * k)).collect()).collect();
        m.with(if s > 0.0 { orange.tint(0.86) } else { orange.tint(0.4) });
        grid(m, &net, &|_| Vec3::Y * s);
    }
    m.with(orange.tint(0.70));
    let edge = |t: f32| { let q = t * 4.0; let f = q.fract() * 2.0 - 1.0; match q as usize % 4 { 0 => (f, -1.0), 1 => (1.0, f), 2 => (-f, 1.0), _ => (-1.0, -f) } };
    let rim: Vec<Vec3> = (0..=32).map(|i| { let (u, v) = edge(i as f32 / 32.0 * 0.99999); foot(u, v, -0.005 * k) }).collect();
    m.tube(&rim, &[0.0105 * k; 33], 7, 1.0, Vec3::Y, false);
    // A scuff.
    m.with(cloth(0x3a3034));
    for (y, a, l) in [(0.050f32, 2.6f32, 0.040f32), (0.064, 2.8, 0.026), (0.118, 3.5, 0.030)] {
        let q = |t: f32| { let a = a + t * l / r(y) * k; v3(a.sin() * (r(y) + 0.0012 * k), (y + 0.006 * t) * k, a.cos() * (r(y) + 0.0012 * k)) };
        m.tube(&[q(0.0), q(0.5), q(1.0)], &[0.0004 * k, 0.0022 * k, 0.0004 * k], 4, 0.3, Vec3::Y, false);
    }
    m.pop();
}

/// Four kilos. No animal has been asked, because it is made of an old carpet.
fn fur(m: &mut Builder, h: &Head, k: f32) {
    let pile = [0x5a4232u32, 0x6e5340, 0x84664e, 0x4a3628];
    let line = |a: f32| lerp(-12.0, 21.0, smoothstep(140.0, 40.0, a.abs()));
    let deep = |el: f32| 40.0 + 16.0 * smoothstep(10.0, 70.0, el);
    let c = h.at(0.0, 0.0, 0.0);
    m.with(cloth(pile[3]));
    let net: Vec<Vec<Vec3>> = (0..=10).map(|j| (0..=48).map(|i| { let a = i as f32 * 7.5 - 180.0; let el = lerp(90.0, line(a) - 2.0, j as f32 / 10.0); c + over(a, el, deep(el) - 9.0) * k }).collect()).collect();
    let mid = h.at(0.0, 14.0, -14.0);
    grid(m, &net, &|q| q - mid);
    // From the edge up, so that every row lies over the one below... which is how fur is not.
    let mut n = 0;
    for r in 0..9 {
        let el = lerp(86.0, 0.0, r as f32 / 8.0);
        let count = (9.0 + 32.0 * el.to_radians().cos()) as usize;
        for i in 0..count {
            n += 1;
            let j = |q: u32| hash01(n, 3, q) * 2.0 - 1.0;
            let a = wrap_angle((i as f32 + 0.5 * (r % 2) as f32) / count as f32 * TAU).to_degrees() + 4.0 * j(1);
            let e = lerp(line(a) + 1.0, 90.0, el / 90.0) + 2.0 * j(2);
            let q = c + over(a, e, deep(e) - 13.0) * k;
            let out = (q - mid).normalize();
            let down = (Vec3::NEG_Y - out * out.dot(Vec3::NEG_Y)).normalize_or(Vec3::Z);
            m.with(cloth(pile[(n as usize * 7) % 4]).tint(1.0 + 0.10 * j(3)));
            m.tuft(q, down + out * (0.72 + 0.2 * j(4)) + out.cross(down) * 0.45 * j(5), out, (0.046 + 0.010 * j(6)) * k, 0.0165 * k, 0.18);
        }
    }
    // Flaps, tied up on one side only.
    for x in [-1.0f32, 1.0] {
        let (from, dir, long) = if x > 0.0 { (h.at(88.0, 22.0, -18.0), v3(0.24, -1.0, 0.0), 0.120) } else { (h.at(-96.0, 34.0, -18.0), v3(-0.62, 0.78, 0.10), 0.085) };
        let dir = dir.normalize();
        for i in 0..12 {
            let t = i as f32 / 11.0;
            let j = |q: u32| hash01(i, 11, q) * 2.0 - 1.0;
            for z in [-0.026f32, 0.0, 0.026] {
                m.with(cloth(pile[(i as usize + (z * 90.0) as usize) % 4]));
                m.tuft(from + dir * long * t * k + v3(0.0, 0.0, z * k * (1.0 - 0.3 * t)), dir + v3(x * 0.30, 0.0, 0.4 * j(1)), v3(x, 0.0, 0.0), 0.040 * k, 0.0150 * k, 0.15);
            }
        }
        if x > 0.0 {
            m.with(leather(0x3a2a20));
            m.tube(&[from + dir * long * k, from + dir * (long + 0.040) * k + v3(0.006, 0.0, 0.006) * k, from + dir * (long + 0.085) * k], &[0.0024 * k; 3], 5, 1.0, Vec3::Z, true);
        }
    }
    // The badge in front, of an office that has closed.
    let q = c + over(0.0, 46.0, deep(46.0) + 13.0) * k;
    m.at(q, Quat::from_rotation_x(0.62) * Quat::from_rotation_y(PI));
    m.with(steel(0xe0b050, 0.25));
    m.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    m.lathe(&[(0.0, 0.007 * k), (0.018 * k, 0.006 * k), (0.022 * k, 0.0)], 8, true);
    m.pop();
    m.with(Mat { emissive: 0.3, ..Mat::hex(blend(0xe03522, 0xff7a4a, 0.3), layer::NONE, 0.4) });
    m.at(v3(0.0, 0.0, 0.006 * k), Quat::from_rotation_z(PI * 0.25));
    m.cube(Vec3::ZERO, v3(0.0075, 0.0075, 0.0030) * k, 0.001);
    m.pop();
    m.pop();
}
