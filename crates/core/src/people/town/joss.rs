//! Joss Ferrow, the smith. Everything about her is large except for the hammer.

use crate::body::*;
use crate::cast::*;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::people::haberdashery::*;
use crate::rig::{bone::*, *};
use crate::sdf::*;
use crate::tailor::*;
use glam::{Quat, Vec2, Vec3};

pub(crate) fn joss() -> Body {
    let mut b = Body::new(Build { leg: 1.06, torso: 1.02, arm: 1.06, shoulders: 1.24, hips: 1.10, head: 1.10, low: 0.0, bulk: 1.18, scale: 1.12 });
    b.coarse *= 1.12;
    let k = b.build.bulk;
    let (rust, hide, dark) = (cloth(0xa8462c), leather(0x6a452c), cloth(0x3f3c48));
    let (brass, steel_) = (steel(0xd9a441, 0.28), steel(0xaab2c2, 0.28));
    let (cream, red) = (cloth(0xefe4c8), cloth(0xb8382a));
    let mut shirt = top(&b, &Top { g: 0.010, female: 0.55, sleeve: 0.0, cuff: 0.0, bare: true });
    let whole = shirt.clone();
    let (n, h, chest) = (b.j(NECK), b.j(HIPS), b.j(CHEST));
    let scoop = Solid::Limb { a: v3(0.0, n.y - 0.085, -0.150), b: v3(0.0, n.y + 0.050, -0.030), ra: 0.040, rb: 0.086 };
    shirt.push(scoop, CHEST, 0.004, true);
    let mut skin_f = Field::default();
    b.torso(&mut skin_f, 0.001, 0.55);
    skin_f.carve_block(v3(0.0, chest.y - 0.36, 0.0), v3(0.5, 0.40, 0.5), Quat::IDENTITY, 0.004);
    let pants = legs(&b, 0.014);
    let bare = arms(&b, 0.0);
    for f in [&shirt, &pants, &bare] {
        b.occlude(f);
    }
    let umber = 0x7d4c33;
    let looks = Face {
        iris: [0x2a160c, 0xa86a34], line: 0x140c0a, skin: umber, lips: 0xa85648, jaw: 1.06, chin: 0.98, nose: 1.02, tip: -50.0, grace: 0.66, eye: [35.0, -11.5, 20.5, 12.8], tilt: 0.06, soft: 0.46, pupil: 1.04, lash: 0.32, flick: 0.20,
        brow: [19.6, 20.0, 4.6, 0.06, 0.12], mouth: [-71.0, 18.5, 0.20, 0.30], blush: 0.30, ..Face::lady()
    };
    b.face(&looks);
    // Ropes of hair, tied up with a rag, out of the way of the sparks. Some of them did not make it.
    let hair = Hair { root: 0x171114, tip: 0x54393a, full: 9.0, body: 6.0, ..Hair::default() };
    const KNOT: [f32; 3] = [6.0, 96.0, -46.0];
    let locks = both(&[
        drawn(&[[8.0, 48.0], [22.0, 46.0], [36.0, 41.0], [48.0, 33.0], [58.0, 18.0], [68.0, 0.0]], KNOT, 10.0, 11.0),
        drawn(&[[92.0, 40.0], [100.0, 20.0], [110.0, 0.0], [124.0, -20.0], [142.0, -34.0], [160.0, -44.0]], KNOT, 11.0, 9.0),
        drawn(&[[20.0, 72.0], [60.0, 72.0], [100.0, 66.0], [140.0, 50.0], [168.0, 30.0]], KNOT, 12.0, 12.0),
    ].concat());
    b.hair(&hair, &locks);
    let (c, hs) = (b.head(), b.build.head);
    let knot = c + v3(KNOT[0], KNOT[1], -KNOT[2]) * 0.001 * hs;
    let mut m = Builder::new();
    for (i, (a, len, up)) in [(0.2f32, 0.120f32, 0.55f32), (0.9, 0.150, 0.30), (1.7, 0.130, 0.60), (2.5, 0.160, 0.20), (3.2, 0.140, 0.42), (4.0, 0.165, 0.25), (4.8, 0.125, 0.60), (5.6, 0.145, 0.36), (0.5, 0.100, 1.0), (3.6, 0.110, 1.1)].into_iter().enumerate() {
        let o = v3(a.sin(), 0.0, a.cos());
        let pts = [knot, knot + (o * 0.30 + Vec3::Y * (0.40 + up * 0.4)) * len * hs, knot + (o * 0.74 + Vec3::Y * (0.30 + up * 0.5)) * len * hs, knot + (o * 1.02 + Vec3::Y * (-0.10 + up * 0.5)) * len * hs];
        m.with(hair.mat(0.15 + 0.22 * (i % 3) as f32).model(model::STANDARD));
        let line: Vec<Vec3> = (0..=10).map(|j| curve(&pts, j as f32 / 10.0)).collect();
        m.tube(&line, &(0..=10).map(|j| 0.0125 * hs * (1.0 - 0.32 * j as f32 / 10.0) * (1.0 + 0.10 * (j % 2) as f32)).collect::<Vec<_>>(), 7, 1.0, Vec3::Y, true);
        if i % 3 == 1 {
            m.with(brass);
            m.cylinder(line[7], line[8], 0.0128 * hs, 0.0124 * hs, 8, false);
        }
    }
    m.with(red);
    for (d, r) in [(0.004f32, 0.0330f32), (0.017, 0.0290)] {
        let ring_: Vec<Vec3> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; knot + v3(a.sin() * r, d + 0.006 * (a * 2.0).sin(), a.cos() * r) * hs }).collect();
        m.tube(&ring_, &[0.0105 * hs; 19], 7, 1.0, Vec3::Y, false);
    }
    for x in [-1.0f32, 1.0] {
        m.tuft(knot + v3(x * 0.020, 0.010, -0.026) * hs, v3(x * 0.9, 0.55, -0.5), Vec3::NEG_Z, 0.074 * hs, 0.0165 * hs, 0.10);
    }
    // Brass in both ears, heavy enough to be used for something.
    m.with(brass);
    for x in [-1.0f32, 1.0] {
        let hoop_: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; c + v3(x * 0.079, -0.056 - a.cos() * 0.016, 0.012 + a.sin() * 0.016) * hs }).collect();
        m.tube(&hoop_, &[0.0030 * hs; 17], 7, 1.0, Vec3::X, false);
    }
    b.attach(HEAD, m);
    // Under the lip a tooth of gold; on the cheek a thumb of soot.
    let mut m = Builder::new();
    m.with(skin(0x3e2820));
    for (x, y, r) in [(-0.046f32, -0.040f32, 0.0125f32), (-0.054, -0.052, 0.0085), (0.020, 0.030, 0.0095)] {
        let net: Vec<Vec<Vec3>> = (0..=2).map(|j| (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; let k = r * j as f32 / 2.0 * (1.0 + 0.22 * (a * 3.0 + x * 90.0).sin()); let (p, nn) = skin_at(&looks, x + a.cos() * k, y + a.sin() * k * 0.62); c + (p + nn * 0.0006) * hs }).collect()).collect();
        grid(&mut m, &net, &|_| Vec3::NEG_Z);
    }
    let from = b.mesh.verts.len();
    b.attach(HEAD, m);
    b.mesh.pen(from, 0.0);

    let folds = b.creases(0.0060);
    b.wear_folded(&pants, 0.0145, 0.04, Some(&folds), &|_, _| dark);
    b.trousers(&pants, dark);
    b.wear(&skin_f, 0.0140, 0.04, &|_, _| skin(umber));
    b.wear_folded(&shirt, 0.0125, 0.045, Some(&|p| folds(p) * 0.6), &|_, _| rust);
    b.neckline(&whole, scoop, 0.0110, rust.tint(0.62));
    // Burns: old ones, pale and round-edged, from the elbow down. She knows the name of each.
    let (e, w) = ([b.j(FORE[L]), b.j(FORE[R])], [b.j(HAND[L]), b.j(HAND[R])]);
    let burnt = move |p: Vec3| {
        let s = (p.x > 0.0) as usize;
        let t = (p - e[s]).dot(w[s] - e[s]) / (w[s] - e[s]).length_squared();
        let q = p * 24.0 + Vec3::splat(3.0 * s as f32);
        smoothstep(-0.05, 0.10, t) * smoothstep(1.02, 0.86, t) * (noise3(q, 5) + 0.35 * noise3(q * 2.1, 6)) > 0.17
    };
    b.wear(&bare, 0.0085, 0.03, &|p, _| if burnt(p) { skin(0xb27a5c) } else { skin(umber) });
    palms(&mut b, umber, 0.62, 0.55, 0.0062);
    // A strap round the wrist, and on the other hand a glove, because only one of them holds the iron.
    b.band(&bare, &hoop(e[R], w[R], 0.86, 0.060 * k, 0.0, 0.0, 20), 0.040, 0.0060, 0.0014, hide);
    let mut glove = Field::default();
    b.hand(&mut glove, L, 0.62, 0.0052, 0);
    b.hand(&mut glove, L, 0.62, 0.0030, 1);
    glove.limb(FORE[L], e[L].lerp(w[L], 0.56), w[L], 0.066, 0.046, 0.012);
    b.wear(&glove, 0.0080, 0.010, &|_, _| leather(0x4b3222));
    b.band(&glove, &hoop(e[L], w[L], 0.585, 0.085, 0.0, 0.0, 20), 0.020, 0.0050, 0.0010, red);
    b.boots(0.018, 0.62, leather(0x3a2a22), sole(), Some(leather(0x6a4a30)));
    // ---- The apron: ox hide, scorched along the hem, riveted where others are sewn.
    let mut under = whole.clone();
    under.prims.extend(pants.prims.iter().filter(|p| p.bone == HIPS));
    let stitch = leather(0xb98a56);
    let line = |x: f32| Cord { mat: stitch, r: 0.0018, path: (0..=24).map(|i| Vec2::new(x, lerp(0.02, 0.96, i as f32 / 24.0))).collect(), taper: false };
    let pocket = |u: f32, v: f32, w: f32, hh: f32| Cord { mat: stitch, r: 0.0022, path: [[-1.0f32, -1.0f32], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].windows(2).flat_map(|q| (0..6).map(move |i| { let t = i as f32 / 5.0; Vec2::new(u + lerp(q[0][0], q[1][0], t) * w, v + lerp(q[0][1], q[1][1], t) * hh) })).collect(), taper: false };
    apron(&mut b, &under, chest.y + 0.135 - h.y, 0.300, (0.56, 1.04), hide, leather(0x33201a), (22, 26), |u, v| {
        let e = 0.90 + 0.030 * (u * 17.0).sin() + 0.016 * (u * 41.0).sin();
        let hole = |cu: f32, cv: f32, r: f32| ((u - cu).powi(2) + ((v - cv) * 1.7).powi(2)).sqrt() < r;
        if v > e || hole(0.30, 0.62, 0.045) || hole(0.72, 0.78, 0.035) || hole(0.62, 0.50, 0.025) { 0.42 } else { 1.0 }
    }, &[line(0.045), line(0.955), pocket(0.5, 0.300, 0.20, 0.070)]);
    let top_y = chest.y + 0.132;
    for x in [-1.0f32, 1.0] {
        let strap: Vec<Vec3> = (0..=26).map(|i| { let a = lerp(-0.30, 0.78, i as f32 / 26.0) * PI; let y = top_y + 0.010 + 0.135 * a.sin().max(0.0) - 0.20 * (a - PI * 0.5).max(0.0) / PI * 1.4; v3(x * lerp(0.092, -0.030, smoothstep(0.55, 1.0, i as f32 / 26.0)), y, -0.18 * a.cos()) }).skip(6).collect();
        b.band(&whole, &strap, 0.034, 0.0050, 0.0020, hide.tint(0.8));
        b.stud(&whole, v3(x * 0.092, top_y - 0.008, -0.3), |m| {
            m.at(Vec3::Z * 0.013, Quat::IDENTITY);
            button(m, 0.0140, brass);
            m.pop();
        });
    }
    belt(&mut b, &under, 0.040, 0.052, leather(0x33201a), Some(steel_));
    // Tongs, a file and a stick of chalk in the bib.
    b.stud(&whole, v3(0.0, chest.y + 0.048, -0.3), |m| {
        for (x, len, r, mat) in [(-0.040f32, 0.084f32, 0.0070f32, steel(0x4a4e5a, 0.4)), (-0.022, 0.070, 0.0060, steel(0x4a4e5a, 0.4)), (0.014, 0.092, 0.0085, cloth(0xb58a58)), (0.044, 0.050, 0.0064, cloth(0xffffff))] {
            m.with(mat);
            m.cylinder(v3(x, -0.010, 0.022), v3(x * 1.10, len, 0.024), r, r * 0.9, 8, true);
        }
    });
    // Her colours: cord, red and cream. A piece of it is on everything she lets out of the shop.
    b.wound(0.076, 0.026, 0.004, cream);
    let c0 = n + v3(0.0, -0.010, -0.006);
    let mut m = Builder::new();
    m.with(red);
    let twist: Vec<Vec3> = (0..=150).map(|i| { let a = i as f32 / 150.0 * TAU; let q = a * 13.0; let r = 0.090 + 0.0265 * q.cos(); c0 + v3(a.sin() * r, 0.0 - 0.028 * (-a.cos()).max(0.0) + 0.018 * a.cos().max(0.0) + 0.0280 * q.sin(), a.cos() * r * 0.98) }).collect();
    m.tube(&twist, &[0.0050; 151], 5, 0.8, Vec3::Y, false);
    b.attach(CHEST, m);
    b
}
