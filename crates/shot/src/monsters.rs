//! Creatures at any moment of anything they do, several pictures to a run, all on one sheet:
//!
//! `shot beasts out.png cols=3 size=640,360 fast=1 do="cam=0.6,4,1.7,0.7 put=crease0:0,0,0:up@0.3 snap ..."`
//!
//! | word | |
//! |---|---|
//! | `cam=yaw,distance,height,look[,lens[,x,z]]` | looks at a place `look` high; yaw 0 is their front |
//! | `put=who:x,z,yaw[:act@seconds[:name=value,...]]` | somebody, turned by yaw from facing the camera of yaw 0 |
//! | `film=who:act:from,to,n[:name=value,...]` | `n` pictures of one act, with everybody else left standing |
//! | `crowd=n,seconds` | so many Blots at the edge of the light, which runs along x at z = 0 |
//! | `lamp=x,y,z,radius,strength`, `hour=21.5`, `litter=80` | light, and pages on the ground |
//! | `snap`, `clear` | takes a picture; sends everybody home |
//!
//! `who` is a key of `cast::ALL`, or `crease0`, `crease1`, `dogear`, `blot0` to `blot2`.

use super::*;
use breach_core::anim::Move;
use breach_core::beast::Kind;
use breach_core::cast::Gear;
use breach_core::doll::{Beast, Blob, Human, Look, BLOT, CREASE};
use breach_core::monsters::{blots, creases, dogear, moves};
use breach_core::scene::Light;

/// Somebody who has been put somewhere.
#[derive(Clone)]
struct Guest {
    who: String,
    at: Vec3,
    yaw: f32,
    act: String,
    t: f32,
    with: Vec<(String, f32)>,
}

impl Guest {
    fn read(s: &str) -> Guest {
        let mut p = s.split(':');
        let who = p.next().unwrap().to_string();
        let v = p.next().map_or(vec![], nums);
        let k = |i: usize| v.get(i).copied().unwrap_or(0.0);
        let (act, t) = p.next().unwrap_or("").split_once('@').map_or((String::new(), 0.0), |(a, t)| (a.to_string(), t.parse().unwrap()));
        let with = p.next().unwrap_or("").split(',').filter_map(|w| w.split_once('=')).map(|(k, v)| (k.to_string(), v.parse().expect("name=number"))).collect();
        Guest { who, at: Vec3::new(k(0), 0.0, k(1)), yaw: k(2), act, t, with }
    }
    fn get(&self, name: &str) -> Option<f32> {
        self.with.iter().find(|w| w.0 == name).map(|w| w.1)
    }
    fn kind(&self) -> Kind {
        kind(&self.who)
    }
}

fn kind(who: &str) -> Kind {
    match who {
        "crease0" => Kind::Wolf(CREASE),
        "crease1" => Kind::Wolf(CREASE + 1),
        "dogear" => Kind::Wolf(CREASE + creases::DOGEAR as u8),
        "blot0" => Kind::Slime(BLOT),
        "blot1" => Kind::Slime(BLOT + 1),
        "blot2" => Kind::Slime(BLOT + 2),
        _ => Kind::Person(cast::ALL.iter().find(|w| w.1 == who).unwrap_or_else(|| panic!("nobody is called {who}")).0),
    }
}

/// What they carry, if nothing else is said (`gear=` and a number of [`cast::GEAR`], -1 is nothing).
fn hands(who: &str) -> (Option<Gear>, Option<Gear>) {
    match who {
        "snuffer" => (Some(Gear::Snuff), None),
        "usher" => (Some(Gear::Halberd), None),
        "headusher" => (Some(Gear::Halberd), Some(Gear::Halberd)),
        _ => (None, None),
    }
}

/// Draws one of them at its moment.
fn draw(g: &Guest, key: u32, stage: &Stage, list: &mut DrawList) {
    let yaw = PI + g.yaw;
    let look = Look::default();
    let dt = 1.0 / 60.0;
    match g.kind() {
        Kind::Wolf(coat) => {
            let mut p = creases::Act::named(&g.act).map_or(creases::Pose::default(), |a| a.at(g.t));
            for (k, v) in &g.with {
                match k.as_str() {
                    "undone" => p.fold.undone = *v,
                    "fan" => p.fold.fan = *v,
                    "folds" => p.fold.folds = *v,
                    "hung" => p.fold.hung = *v,
                    "adrift" => p.fold.adrift = *v,
                    "speed" => p.stance = anim::wolf_gait(g.t, *v, 0.0, g.t, 0.0),
                    "low" => p.stance = anim::wolf_gait(g.t, 0.0, 0.0, g.t, *v),
                    "shape" => p.fold.shape = [creases::Shape::Wolf, creases::Shape::Boat, creases::Shape::Star, creases::Shape::Blade, creases::Shape::Ball][*v as usize],
                    "into" => p.fold.into = *v,
                    _ => {}
                }
            }
            let size = g.get("size").unwrap_or(if coat == CREASE + creases::DOGEAR as u8 { dogear::SIZE } else { 1.0 });
            let mut b = Beast::new(stage, coat, size);
            let still = g.get("still").is_some();
            let at = g.at + if still { Vec3::ZERO } else { (Vec3::Y * p.lift + yaw_dir(yaw) * p.ahead) * size };
            for _ in 0..20 {
                b.play(stage, None, &p, at, yaw, Vec3::ZERO, dt);
            }
            b.draw(stage, key, &look, list);
        }
        Kind::Slime(gel) => {
            let seed = g.get("seed").unwrap_or(0.3);
            // The springs need to have seen what came before.
            let size = g.get("size").unwrap_or(1.0);
            let mut b = Blob::new(gel, size);
            let gaze = Vec2::new(g.get("gx").unwrap_or(0.0), g.get("gy").unwrap_or(0.0));
            let at = |t: f32| match g.act.as_str() {
                "jump" => blots::jump(t),
                "beaten" => blots::beaten(t),
                "pressed" => blots::pressed(t, seed, gaze),
                "chase" => blots::chase(t, seed),
                _ => blots::sulk(t, seed),
            };
            let mut t = (g.t - 1.5).max(if g.act == "pressed" { -0.2 } else { 0.0 });
            loop {
                let mut a = at(t);
                for (k, v) in &g.with {
                    match k.as_str() {
                        "mood" => a.ink.mood = *v,
                        "ring" => a.ink.ring = *v,
                        "crown" => a.ink.crown = *v,
                        "edge" => a.ink.edge = *v,
                        _ => {}
                    }
                }
                let hop = if g.get("still").is_some() { 0.0 } else { a.lift * 1.1 };
                b.play(&a, g.at + Vec3::Y * (hop + g.get("up").unwrap_or(0.0)), yaw, dt);
                if t >= g.t {
                    break;
                }
                t += dt;
            }
            b.draw(stage, key, &look, list);
        }
        k => {
            let gear = |name: &str, own: Option<Gear>| g.get(name).map_or(own, |v| (v >= 0.0).then(|| cast::GEAR[v as usize]));
            let own = hands(&g.who);
            let mut h = Human::new(stage, k, gear("gear", own.0), 0.37);
            h.off = gear("off", own.1);
            h.fire.own = g.get("flame").unwrap_or(h.fire.own);
            h.fire.loot = g.get("loot").unwrap_or(h.fire.loot);
            let rig = stage.rig(k);
            let armed = h.gear.is_some() as u32 as f32;
            let speed = g.get("speed").unwrap_or(0.0);
            let clips = &stage.moves;
            let clip: Option<Move> = anim::MOVES.iter().find(|m| m.1 == g.act).map(|m| m.0);
            let who = cast::ALL.iter().find(|w| w.1 == g.who).unwrap().0;
            let pose = |t: f32| match (clip, g.act.as_str()) {
                (Some(m), _) => (clips[m].at(t), clips[m].turn(t)),
                (_, "run") => (anim::locomotion(&anim::Loco { phase: t, speed, armed: armed * g.get("armed").unwrap_or(1.0), hunch: g.get("hunch").unwrap_or(0.0), heavy: g.get("heavy").unwrap_or(0.0), time: t, ..Default::default() }), 0.0),
                (_, "march") => {
                    let mut p = anim::locomotion(&anim::Loco { phase: t * speed.max(1.0) / anim::stride(speed.max(1.0)), speed: speed.max(1.0), time: t, heavy: 0.2, ..Default::default() });
                    moves::march(rig, &mut p, own.1.is_some(), 1.0);
                    (p, 0.0)
                }
                (_, "hug" | "reach") => {
                    let v = if speed > 0.0 { speed } else { 0.0 };
                    let mut p = anim::locomotion(&anim::Loco { phase: t * v / anim::stride(v.max(0.5)) / rig.scale, speed: v / rig.scale, time: t, hunch: 0.3, ..Default::default() });
                    if g.act == "hug" { moves::hug(&mut p, t, 1.0) } else { moves::reach(&mut p, t, 1.0) }
                    (p, 0.0)
                }
                (_, "ready") => (anim::idle(t, 1.0, g.get("hunch").unwrap_or(0.0)), 0.0),
                _ => (anim::bearing(rig, anim::Manner::of(who), 4.0 + t), 0.0),
            };
            h.feel(Mood::of(who));
            let start = (g.t - 0.7).max(0.0);
            let steps = ((g.t - start) / dt).ceil().max(1.0) as i32;
            let (p, _) = pose(start);
            for _ in 0..30 {
                h.cross(1e-3);
                h.act(stage, None, &p, g.at, Quat::from_rotation_y(yaw), Vec3::ZERO, start, dt);
            }
            for i in 0..=steps {
                let t = lerp(start, g.t, i as f32 / steps as f32);
                let (p, turn) = pose(t);
                h.cross(1e-3);
                h.act(stage, None, &p, g.at, Quat::from_rotation_y(yaw + turn), Vec3::ZERO, t, dt);
            }
            h.draw(stage, key, &look, list);
        }
    }
}

/// Everything that can be seen of a script, one word after the other.
pub fn beasts(args: &[String]) {
    let script = arg(args, "do").expect("do=\"cam=... put=... snap\"").to_string();
    let words: Vec<(&str, &str)> = script.split_whitespace().map(|w| w.split_once('=').unwrap_or((w, ""))).collect();
    let mut lib = Library::default();
    let mut stage = Stage::default();
    let mut built = vec![];
    let mut need = |k: Kind, lib: &mut Library| {
        if !built.contains(&k) {
            let t0 = std::time::Instant::now();
            stage.build(k, lib);
            println!("{k:?}: {} triangles, {:?}", lib.bodies.last().unwrap().tris(), t0.elapsed());
            built.push(k);
        }
    };
    for (w, v) in &words {
        match *w {
            "put" | "film" => {
                let who = v.split(':').next().unwrap();
                need(kind(who), &mut lib);
                let g = hands(who);
                for g in [g.0, g.1].into_iter().flatten() {
                    need(Kind::Gear(g), &mut lib);
                }
                for g in v.split([':', ',']).filter_map(|w| w.strip_prefix("gear=").or(w.strip_prefix("off="))).filter_map(|n| n.parse::<f32>().ok()).filter(|n| *n >= 0.0) {
                    need(Kind::Gear(cast::GEAR[g as usize]), &mut lib);
                }
            }
            "crowd" => (0..3).for_each(|k| need(Kind::Slime(BLOT + k), &mut lib)),
            "litter" => need(Kind::Wolf(CREASE), &mut lib),
            _ => {}
        }
    }
    let size = arg(args, "size").map(nums).map_or((640, 360), |v| (v[0] as u32, v[1] as u32));
    let terrain = Terrain::flat();
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &terrain, &leaves, &mut lib);

    let mut shots: Vec<Vec<u8>> = vec![];
    let mut guests: Vec<Guest> = vec![];
    let mut crowd: Option<(usize, f32)> = None;
    let mut cam = vec![0.5, 4.0, 1.7, 0.8];
    let mut hour = arg(args, "hour").map_or(10.0, |v| v.parse().unwrap());
    let mut lamps: Vec<Light> = vec![];
    let mut litter = 0;
    let mut snap = |guests: &[Guest], crowd: Option<(usize, f32)>, cam: &[f32], hour: f32, lamps: &[Light], litter: usize, time: f32| {
        let k = |i: usize, d: f32| cam.get(i).copied().unwrap_or(d);
        let at = Vec3::new(k(5, 0.0), 0.0, k(6, 0.0));
        let eye = at + yaw_dir(cam[0] + PI) * cam[1] + Vec3::Y * cam[2];
        let mut list = DrawList {
            view: View { pos: eye, rot: look_rot(at + Vec3::Y * cam[3] - eye, Vec3::Y), fov: k(4, 0.72) },
            env: Env { sun: sun_at(hour), ..Default::default() },
            time: 20.0 + time,
            dt: 1.0 / 60.0,
            cut: true,
            lights: lamps.to_vec(),
            ..Default::default()
        };
        for (i, g) in guests.iter().enumerate() {
            draw(g, i as u32 * 7 + 1, &stage, &mut list);
        }
        if let Some((n, t)) = crowd {
            for i in 0..n {
                let p = blots::crowd(i, n);
                let g = Guest { who: format!("blot{}", p.kind), at: Vec3::new(p.along, 0.0, -(p.back + blots::EDGE) * p.size), yaw: 0.0, act: "pressed".into(), t: t - p.late, with: vec![("seed".into(), hash01(i as i32, 1, 5)), ("size".into(), p.size), ("up".into(), p.up), ("gx".into(), (-(p.along - at.x) * 0.25).clamp(-1.0, 1.0)), ("gy".into(), 0.4)] };
                draw(&g, 5000 + i as u32, &stage, &mut list);
            }
        }
        for i in 0..litter {
            let h = |k: i32| hash01(i as i32, k, 55) * 2.0 - 1.0;
            let q = Quat::from_rotation_y(h(3) * PI) * Quat::from_rotation_x(h(4) * 0.05);
            let n = creases::JOINTS as u32;
            let start = list.joints.len() as u32;
            let m = Mat4::from_scale_rotation_translation(Vec3::splat(0.30 + 0.05 * h(5)), q, Vec3::new(h(1) * 4.0, 0.012 + 0.006 * h(6), h(2) * 4.0));
            // Only the facets of the sheet, which lie flat in the mesh; the rest is nowhere.
            let none = joint(&Mat4::from_scale(Vec3::splat(1e-4)));
            list.joints.extend((0..n).map(|j| if j >= n - 32 { joint(&m) } else { none }));
            list.actors.push(Actor { key: 9000 + i as u32, mesh: stage.mesh(Kind::Wolf(CREASE)), joints: (start, n), tint: Vec3::ONE, spectral: 0.0, dissolve: 0.0, flash: 0.0, glow: Vec3::ONE, rim: 0.0, aura: Vec4::ZERO, center: m.w_axis.truncate(), radius: 1.0, face: Expression::default() });
        }
        for i in 0..warm(args) {
            r.render(&list, &target);
            list.cut = false;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        shots.push(read_back(&r.gpu, &tex));
    };
    for (w, v) in words {
        match w {
            "cam" => cam = nums(v),
            "put" => guests.push(Guest::read(v)),
            "crowd" => {
                let v = nums(v);
                crowd = Some((v[0] as usize, v[1]));
            }
            "lamp" => {
                let v = nums(v);
                lamps.push(Light::new(Vec3::new(v[0], v[1], v[2]), v[3], Vec3::new(1.0, 0.62, 0.26) * v[4]));
            }
            "hour" => hour = v.parse().unwrap(),
            "litter" => litter = v.parse().unwrap(),
            "clear" => {
                guests.clear();
                lamps.clear();
                (crowd, litter) = (None, 0);
            }
            "snap" => snap(&guests, crowd, &cam, hour, &lamps, litter, 0.0),
            "film" => {
                let p: Vec<&str> = v.split(':').collect();
                let n = nums(p[2]);
                for i in 0..n[2] as usize {
                    let t = lerp(n[0], n[1], i as f32 / (n[2] - 1.0).max(1.0));
                    let mut all = guests.clone();
                    all.push(Guest { t, ..Guest::read(&format!("{}:{}:{}@{t}:{}", p[0], p.get(4).unwrap_or(&"0,0,0"), p[1], p.get(3).unwrap_or(&""))) });
                    snap(&all, crowd, &cam, hour, &lamps, litter, t);
                }
            }
            _ => panic!("unknown word {w}"),
        }
    }
    // All on one sheet.
    let cols = arg(args, "cols").map_or(3, |v| v.parse::<usize>().unwrap()).min(shots.len()).max(1);
    let rows = shots.len().div_ceil(cols);
    let (w, h) = (size.0 as usize, size.1 as usize);
    let mut all = vec![255u8; w * cols * h * rows * 4];
    for (i, s) in shots.iter().enumerate() {
        for y in 0..h {
            let to = ((i / cols * h + y) * w * cols + i % cols * w) * 4;
            all[to..to + w * 4].copy_from_slice(&s[y * w * 4..(y + 1) * w * 4]);
        }
    }
    save(&args[1], (w * cols) as u32, (h * rows) as u32, &all);
}
