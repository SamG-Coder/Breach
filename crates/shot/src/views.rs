//! Many pictures of one place in one go, each with its own hour, weather, knobs and people:
//! `views out%.png at=flat v="eye=3.2,1.7,2.3 look=-1,0.8,-1.5 hour=9.8 | hour=22 knob=up_lamp:1" fast=1`.
//! What a view does not say it takes from the one before. `spot=flat_eye` looks from a named spot.
//! `cat=loaf:x,y,z,yaw` puts the cat there; after that come seconds, darkness, how much his eyes shine, and
//! 1 if he is to look into the lens. `cat=loaf@cat_sill` puts him on a spot. In the antechamber `step=2.5`
//! is the camera of that step, and `under=nell` hangs somebody below whoever stands there. A yaw of 99
//! looks at the camera. `close=1` for portraits: otherwise whoever is nearer than an arm's length fades.

use super::*;
use breach_core::monsters::cat::{self, Act, Memo};

pub fn views(args: &[String]) {
    let name = arg(args, "at").expect("at=flat");
    let (zone, _, at) = sets::ZONES.into_iter().find(|z| z.1 == name).expect("no such place");
    let mut lib = Library::default();
    let t0 = std::time::Instant::now();
    let mut world = World::only(zone, &mut lib);
    println!("built   {:?}: {} models, {} placed", t0.elapsed(), lib.models.len(), lib.statics.len());
    let mut all: Vec<Vec<String>> = vec![];
    for v in arg(args, "v").unwrap_or("").split('|') {
        let mut now: Vec<String> = v.split_whitespace().map(|s| s.to_string()).collect();
        if let Some(last) = all.last() {
            for old in last {
                let key = old.split_once('=').map_or(old.as_str(), |k| k.0);
                if !now.iter().any(|n| n.split_once('=').map_or(n.as_str(), |k| k.0) == key) {
                    now.push(old.clone());
                }
            }
        }
        all.push(now);
    }
    let mut people: Vec<(cast::Who, &str, rig::Rig)> = vec![];
    for v in &all {
        for w in arg(v, "who").unwrap_or("").split(';').filter(|w| w.contains(':')).chain(arg(v, "under").filter(|u| *u != "-")) {
            let key = w.split(':').next().expect("who=nell:x,y,z,yaw");
            if !people.iter().any(|p| p.1 == key) {
                let (who, key) = *cast::ALL.iter().find(|c| c.1 == key).expect("no such character");
                let b = cast::make(who);
                lib.bodies.push(b.mesh);
                people.push((who, key, b.rig));
            }
        }
    }
    let memo = lib.bodies.len() as u16;
    if all.iter().any(|v| arg(v, "cat").is_some_and(|c| c != "-")) {
        lib.bodies.push(cat::memo());
    }
    let size = arg(args, "size").map(nums).map_or((960, 540), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &world.terrain, &leaves, &mut lib);
    for (n, v) in all.iter().enumerate() {
        let num = |k: &str, d: f32| arg(v, k).map_or(d, |v| v.parse().unwrap());
        let vec = |s: &str| { let v = nums(s); at + Vec3::new(v[0], v[1], v[2]) };
        world.knobs.clear();
        for k in arg(v, "knob").unwrap_or("").split(',').filter(|k| k.contains(':')) {
            let (k, v) = k.split_once(':').unwrap();
            world.knobs.insert(k.replace('_', " ").leak(), v.parse().expect("number"));
        }
        let air = sets::Air { hour: num("hour", 10.0), storm: num("storm", 0.0), power: num("power", 1.0), time: num("time", 20.0) };
        let round = arg(v, "step").filter(|s| *s != "-").map(|s| sets::ante::view(s.parse().unwrap()));
        let (eye, look) = match arg(v, "spot").filter(|_| round.is_none()).filter(|s| *s != "-") {
            Some(s) => { let s = world.spot(&s.replace('_', " ")); (s.pos, s.pos + yaw_dir(s.yaw) * 3.0 - Vec3::Y * num("down", 0.6)) }
            None => (vec(arg(v, "eye").unwrap_or("0,1.7,5")), vec(arg(v, "look").unwrap_or("0,1.2,0"))),
        };
        let seen = round.unwrap_or(View { pos: eye, rot: look_rot(look - eye, Vec3::Y), fov: num("fov", 0.9) });
        let eye = seen.pos;
        let mut list = DrawList {
            view: seen,
            env: sets::env(eye, &air).unwrap(),
            time: air.time,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        if arg(v, "close") == Some("1") {
            // A picture that is framed on purpose: nothing before the lens thins out.
            list.env.lens.w = 1.0;
        }
        list.lights = world.lamps.iter().filter(|l| air.power > 0.0 || l.kind != LampKind::Always).take(60).map(|l| l.light(1.0)).collect();
        sets::draw(&world, eye, &air, &mut list);
        for (i, w) in arg(v, "who").unwrap_or("").split(';').filter(|w| w.contains(':')).enumerate() {
            let (key, p) = w.split_once(':').unwrap();
            let mut p = nums(p);
            if p.get(3) == Some(&99.0) {
                p[3] = dir_yaw(eye - at - Vec3::new(p[0], p[1], p[2]));
            }
            let k = people.iter().position(|p| p.1 == key).unwrap();
            stand(&mut list, i as u32 + 1, k as u16, people[k].0, &people[k].2, at, &p, None);
            if let Some(k) = arg(v, "under").and_then(|key| people.iter().position(|p| p.1 == key)) {
                let (j, a) = (list.joints.len(), list.actors.len());
                stand(&mut list, i as u32 + 50, k as u16, people[k].0, &people[k].2, at, &p, Some(people[k].0));
                sets::ante::below(&mut list, j, a, at + Vec3::new(p[0], 0.0, p[2]), p.get(3).copied().unwrap_or(0.0));
            }
        }
        for (i, w) in arg(v, "cat").unwrap_or("").split(';').filter(|w| w.contains([':', '@'])).enumerate() {
            let (act, p) = w.split_once([':', '@']).unwrap();
            let (at, yaw, p) = if w.contains('@') {
                let (name, rest) = p.split_once(',').unwrap_or((p, ""));
                let s = world.spot(&name.replace('_', " "));
                (s.pos, s.yaw, if rest.is_empty() { vec![] } else { nums(rest) })
            } else {
                let p = nums(p);
                (at + Vec3::new(p[0], p[1], p[2]), p.get(3).copied().unwrap_or(0.0), p[4.min(p.len())..].to_vec())
            };
            let n = |i: usize, d: f32| p.get(i).copied().unwrap_or(d);
            let mut cat = Memo::new(Act::named(act).expect("he does not do that"), at, yaw);
            (cat.dark, cat.shine, cat.since) = (n(1, 0.0), n(2, 0.0), 0.0);
            cat.look = (n(3, 0.0) > 0.5).then_some(eye);
            for _ in 0..(n(0, 2.0) * 60.0) as usize {
                cat.step(1.0 / 60.0);
            }
            cat.draw(900 + i as u32, memo, &mut list);
        }
        for i in 0..warm(args) {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        println!("{} lights, {} moving", list.lights.len(), list.props.len());
        save(&args[1].replace("%", &n.to_string()), size.0, size.1, &read_back(&r.gpu, &tex));
    }
}

/// Somebody standing or, with a fifth number of 1, sitting at x, y, z, yaw.
/// Whoever copies somebody else (`of`) does it the wrong way round.
#[allow(clippy::too_many_arguments)]
fn stand(list: &mut DrawList, key: u32, mesh: u16, who: cast::Who, rig: &rig::Rig, at: Vec3, p: &[f32], of: Option<cast::Who>) {
    let start = list.joints.len() as u32;
    let pos = at + Vec3::new(p[0], p[1], p[2]);
    let m = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), Quat::from_rotation_y(p.get(3).copied().unwrap_or(0.0)), pos);
    let pose = if p.get(4) == Some(&1.0) { anim::sit(4.0) } else { anim::bearing(rig, anim::Manner::of(who), 4.0 + (key % 49) as f32) };
    let pose = if of.is_some() { pose.mirrored() } else { pose };
    let s = rig.solve(&pose);
    rig.joints(&s, &m, &mut list.joints);
    let mut strings = Strings::default();
    strings.reset(rig, &s, &m);
    for _ in 0..60 {
        strings.step(rig, &s, &m, Vec3::ZERO, 1.0 / 60.0);
    }
    strings.joints(rig, &s, &m, &mut list.joints);
    list.actors.push(Actor {
        key,
        mesh,
        joints: (start, list.joints.len() as u32 - start),
        tint: Vec3::ONE,
        spectral: 0.0,
        dissolve: 0.0,
        flash: 0.0,
        glow: Vec3::ONE,
        rim: 0.0,
        aura: Vec4::ZERO,
        center: pos + Vec3::Y,
        radius: 2.5 * rig.scale,
        face: Mood::of(who).still(),
    });
}
