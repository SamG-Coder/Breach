//! People the way the game draws them: both hands full, in any pose, their clothes in motion.
//!
//! `row out%.png jobs=file size=960,540 fast=1`: every line of the file is one picture, so that one
//! run of the renderer makes many of them. A line is made of `key=value`:
//!
//! ```text
//! who=quiet:own:Knocker:Door;regards:pair:Pen     name:pose:right hand:left hand:mask
//! at=0.3,4.0,1.5,1.0                              yaw, distance, height, where to look; more after a ;
//! gap=1.3  fov=0.72  hour=10  dark=1              dark: nothing but the shape, black on white
//! crane=fly 0.2;sit;undone 0.5                    Addie instead, once for every fold
//! ```
//!
//! A pose is `stand`, a manner (`easy`, `akimbo` ...), `own`, `pair`, `run`, `walk`, `sprint`, `charge`, or a move and how
//! far into it: `slash1@0.4`.

use crate::{arg, nums, quality, read_back, save, warm, Headless, FORMAT};
use breach_core::beast::Kind;
use breach_core::cast::{self, Gear, Who, GEAR};
use breach_core::doll::{Human, Look, Mood, Stage};
use breach_core::foliage::LeafAtlas;
use breach_core::game::sun_at;
use breach_core::math::*;
use breach_core::people::crane;
use breach_core::rig::Pose;
use breach_core::scene::{DrawList, Env, Library, Light, View};
use breach_core::terrain::Terrain;
use breach_core::{anim, gesture};
use breach_render::Renderer;
use glam::{Mat4, Quat, Vec3};

fn gear(name: &str) -> Option<Gear> {
    (!name.is_empty()).then(|| *GEAR.iter().find(|g| format!("{g:?}").eq_ignore_ascii_case(name)).unwrap_or_else(|| panic!("no such thing: {name}")))
}

struct Player<'a> {
    who: Who,
    pose: &'a str,
    gear: Option<Gear>,
    off: Option<Gear>,
    mask: Option<Gear>,
}

fn player(s: &str) -> Player<'_> {
    let mut p = s.split(':');
    let name = p.next().unwrap();
    let who = cast::ALL.iter().find(|w| w.1 == name).unwrap_or_else(|| panic!("no such character: {name}")).0;
    let pose = p.next().filter(|p| !p.is_empty()).unwrap_or("own");
    let mut held = p.map(gear);
    Player { who, pose, gear: held.next().flatten(), off: held.next().flatten(), mask: held.next().flatten() }
}

fn posed(stage: &Stage, p: &Player, time: f32) -> (Pose, f32, f32) {
    let rig = stage.rig(Kind::Person(p.who));
    let armed = p.gear.is_some() as u8 as f32;
    let pace = |speed: f32| anim::locomotion(&anim::Loco { phase: (time * speed / anim::stride(speed)).fract(), speed, armed, time, ..Default::default() });
    let (name, at) = p.pose.split_once('@').unwrap_or((p.pose, "0"));
    let at: f32 = at.parse().expect("how far into it");
    let mut out = match name {
        "stand" => (Pose::stand(), 0.0, 0.0),
        "guard" => (anim::idle(time, 1.0, 0.0), 0.0, 0.0),
        "own" => (anim::bearing(rig, anim::Manner::of(p.who), time), 0.0, 0.0),
        "pair" => (anim::bearing(rig, anim::Manner::pair(p.who).expect("nobody by day"), 0.0), 0.0, 0.0),
        "walk" => (pace(1.5), 0.0, 1.5),
        "run" => (pace(5.2), 0.0, 5.2),
        "charge" => (pace(6.2), 0.0, 6.2),
        "sprint" => (pace(8.4), 0.0, 8.4),
        _ => match (anim::Manner::named(name), anim::MOVES.iter().find(|m| m.1 == name), gesture::Gesture::named(name)) {
            (Some(m), ..) => (anim::bearing(rig, m, time), 0.0, 0.0),
            (_, Some(m), _) => {
                let c = &stage.moves[m.0];
                (c.at(at * c.len), c.turn(at * c.len), 0.0)
            }
            (.., Some(g)) => {
                let mut q = anim::bearing(rig, anim::Manner::of(p.who), time);
                gesture::Say { t: at.max(0.1) * 2.4, ..gesture::Say::new(g, 2.4) }.over(rig, &mut q, 1, true);
                (q, 0.0, 0.0)
            }
            _ => panic!("no such pose: {name}"),
        },
    };
    // A blow swings the door aside, as a run does; only who waits hides behind it.
    let struck = anim::MOVES.iter().any(|m| m.1 == name);
    let guard = (name == "guard") as u8 as f32;
    if name == "charge" {
        anim::carry(rig, &mut out.0, anim::Load::Ram, 1.0);
    } else {
        anim::laden(rig, &mut out.0, p.gear, p.off, if struck { 5.0 } else { out.2 }, guard);
    }
    out
}

pub fn row(args: &[String]) {
    let file = arg(args, "jobs").expect("jobs=file");
    let text = std::fs::read_to_string(file).expect("the file with the jobs");
    let jobs: Vec<Vec<String>> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split("  ").map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect()).collect();
    let mut lib = Library::default();
    let mut stage = Stage::default();
    let mut need: Vec<Kind> = vec![];
    for j in &jobs {
        for p in arg(j, "who").unwrap_or("").split(';').filter(|w| !w.is_empty()).map(player) {
            need.push(Kind::Person(p.who));
            need.extend([p.gear, p.off, p.mask].into_iter().flatten().map(Kind::Gear));
        }
        if arg(j, "crane").is_some() {
            need.extend(crane::GEARS.iter().copied().map(Kind::Gear));
        }
        need.extend(arg(j, "lay").unwrap_or("").split(';').filter(|w| !w.is_empty()).map(|w| Kind::Gear(gear(w.split('@').next().unwrap()).unwrap())));
    }
    for (i, k) in need.iter().enumerate() {
        if !need[..i].contains(k) {
            let t0 = std::time::Instant::now();
            let made = Stage::make(*k);
            println!("{k:?} {:?}: {} triangles, {} joints", t0.elapsed(), made.0.tris(), made.1.as_ref().map_or(1, |r| r.joint_count()));
            stage.add(*k, made, &mut lib);
        }
    }
    let size = arg(args, "size").map(nums).map_or((960, 540), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &Terrain::flat(), &leaves, &mut lib);
    let mut shots = 0;
    for j in &jobs {
        let num = |k: &str, d: f32| arg(j, k).map_or(d, |v| v.parse().unwrap());
        let (gap, dark, hour) = (num("gap", 1.3), num("dark", 0.0) > 0.0, num("hour", 10.0));
        let look = if dark { Look { spectral: 2.0, glow: Vec3::new(1.0, 0.0, 1.0), ..Look::default() } } else { Look { rim: num("rim", 0.0), ..Look::default() } };
        let mut base = DrawList { env: Env { sun: sun_at(hour), wind: glam::Vec2::new(0.4, 0.2), ..Default::default() }, time: 20.0, dt: 1.0 / 60.0, cut: true, ..Default::default() };
        let people: Vec<Player> = arg(j, "who").unwrap_or("").split(';').filter(|w| !w.is_empty()).map(player).collect();
        let turn = Quat::from_rotation_y(PI + num("turn", 0.0));
        for (i, p) in people.iter().enumerate() {
            let x = (i as f32 - (people.len() - 1) as f32 * 0.5) * gap;
            let mut h = Human::new(&stage, Kind::Person(p.who), p.gear, i as f32 * 0.37 + 0.2);
            (h.off, h.mask) = (p.off, p.mask);
            h.feel(arg(j, "mood").and_then(Mood::named).map_or(Mood::of(p.who), |m| Mood::of(p.who).put(m)));
            let scale = h.scale(&stage);
            // Long enough for cloth to know which way they are going.
            let (n, dt) = (96, 1.0 / 60.0);
            let t0 = 4.0 + i as f32 * 1.7 + num("time", 0.0);
            for k in 0..=n {
                let left = (k as f32 - n as f32) * dt;
                let (pose, spin, speed) = posed(&stage, p, t0 + left);
                let at = Vec3::new(x, 0.0, 0.0) + turn * Vec3::NEG_Z * speed * scale * left;
                let gust = 0.5 + 0.5 * ((t0 + left) * 2.3).sin();
                h.act(&stage, None, &pose, at, turn * Quat::from_rotation_y(spin), Vec3::new(0.9, 0.0, 0.4) * gust, t0 + left, dt);
                if k == 0 {
                    h.settle(&stage);
                }
            }
            h.draw(&stage, i as u32 + 1, &look, &mut base);
        }
        if let Some(folds) = arg(j, "crane") {
            let folds: Vec<&str> = folds.split(';').collect();
            for (i, f) in folds.iter().enumerate() {
                let x = (i as f32 - (folds.len() - 1) as f32 * 0.5) * num("gap", 0.36);
                let at = Mat4::from_scale_rotation_translation(Vec3::splat(num("size", 1.0)), turn * Quat::from_rotation_y(num("spin", 0.0)), Vec3::new(x, num("up", 0.25), 0.0));
                let shape = crane::Shape::named(f).unwrap_or_else(|| panic!("no such shape: {f}"));
                crane::draw(&stage, &at, shape, &crane::Wear { scars: num("scars", 0.0) as u8, stamped: num("stamped", 0.0) > 0.0, crooked: num("crooked", 0.0) > 0.0 }, &look, 100 + i as u32 * 16, &mut base);
            }
        }
        for (i, w) in arg(j, "lay").unwrap_or("").split(';').filter(|w| !w.is_empty()).enumerate() {
            // A thing by itself: `lay=Glove@x,y,z,pitch,yaw`.
            let (name, at) = w.split_once('@').unwrap_or((w, "0,0.25,0,0,0"));
            let v = nums(at);
            let g = |i: usize| v.get(i).copied().unwrap_or(0.0);
            let m = Mat4::from_rotation_translation(turn * Quat::from_rotation_y(g(4)) * Quat::from_rotation_x(g(3)), Vec3::new(g(0), g(1), g(2)));
            stage.draw_gear(gear(name).unwrap(), 600 + i as u32, &m, &look, &mut base);
        }
        for l in arg(j, "lamp").unwrap_or("").split(';').filter(|w| !w.is_empty()) {
            let v = nums(l);
            base.lights.push(Light::new(Vec3::new(v[0], v[1], v[2]), 7.0, Vec3::new(1.0, 0.62, 0.24) * v.get(3).copied().unwrap_or(14.0)));
        }
        for v in arg(j, "at").unwrap_or("0.35,4.6,1.5,1.0").split(';') {
            let v = nums(v);
            let eye = yaw_dir(v[0] + PI) * v[1] + Vec3::Y * v[2] + Vec3::X * v.get(4).copied().unwrap_or(0.0);
            let aim = Vec3::Y * v[3] + Vec3::X * v.get(4).copied().unwrap_or(0.0);
            base.view = View { pos: eye, rot: look_rot(aim - eye, Vec3::Y), fov: num("fov", 0.72) };
            base.cut = true;
            for i in 0..warm(args) {
                r.render(&base, &target);
                base.cut = false;
                base.time += base.dt;
                if i % 8 == 7 {
                    r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                }
            }
            let mut px = read_back(&r.gpu, &tex);
            if dark {
                for p in px.chunks_mut(4) {
                    let on = p[0] as i32 + p[2] as i32 - 2 * p[1] as i32 > 120;
                    p[..3].fill(if on { 0 } else { 255 });
                }
            }
            save(&args[1].replace('%', &format!("{shots:02}")), size.0, size.1, &px);
            shots += 1;
        }
    }
}
