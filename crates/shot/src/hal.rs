//! Old Hal by himself, by night, under his own light:
//! `hal out%.png act=sweep,caught cam=player,side n=8 size=300,300 fast=1`.
//!
//! One picture for every `act` (a move, or `stand ready dark spent ramp seated aside home walk stalk prowl
//! run stroll`), with a row for every camera and a column for every instant; `t=0.2,0.9` names them.
//! `man=x,z` puts somebody of normal size there, `up=0.6` lets him run up the pole instead, `hour=5.5`
//! `dark=1` `lit=0` `lamps=0` `wick=5.0` set the scene. Cameras: `first` (12 m, a meeting), `player` (a fight),
//! `low` (losing), `side`, `left`, `front`, `back`, `far`, `face`, `pole`, or `x/y/z/x/y/z` for eye and aim.

use super::{arg, nums, quality, read_back, save, warm, Headless, FORMAT};
use breach_core::anim::{self, Loco};
use breach_core::beast::Kind;
use breach_core::cast::{Gear, Who};
use breach_core::doll::{Human, Look, Stage};
use breach_core::foliage::LeafAtlas;
use breach_core::game::sun_at;
use breach_core::math::*;
use breach_core::mesh::{layer, Builder, Mat, Mesh};
use breach_core::people::hal_moves::{Act, Gait, Stance};
use breach_core::people::hal_stage::{Hal, Play};
use breach_core::rig::Pose;
use breach_core::scene::{DrawList, Env, Inst, Library, Light, Model, View};
use breach_core::terrain::Terrain;
use breach_render::Renderer;
use glam::{Quat, Vec2, Vec3};

/// A lamp of the Avenue, or something that will do for one: iron, a door in the glass, and the wick `up`
/// metres above the stones.
fn post(up: f32) -> Mesh {
    let mut b = Builder::new();
    b.push(glam::Mat4::from_translation(Vec3::Y * (up - 5.8)));
    let iron = Mat { metal: 0.6, ..Mat::hex(0x2c3140, layer::NONE, 0.5) };
    b.with(iron);
    b.lathe(&[(0.0, 0.0), (0.30, 0.0), (0.30, 0.16), (0.20, 0.24), (0.15, 0.62), (0.11, 0.74), (0.085, 2.6), (0.075, 5.05), (0.12, 5.12), (0.07, 5.22), (0.07, 5.42), (0.0, 5.42)], 14, false);
    b.beam(Vec3::new(-0.42, 4.86, 0.0), Vec3::new(0.42, 4.86, 0.0), 0.05, 0.05, Vec3::Y, 0.01);
    b.lathe(&[(0.0, 5.42), (0.20, 5.44), (0.22, 5.50), (0.0, 5.50)], 6, true);
    b.with(Mat::glow(0xffb95a, 5.5));
    b.lathe(&[(0.17, 5.50), (0.27, 6.06)], 6, true);
    b.with(iron);
    for i in 0..6 {
        let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
        b.beam(Vec3::new(c * 0.18, 5.50, s * 0.18), Vec3::new(c * 0.28, 6.08, s * 0.28), 0.035, 0.035, Vec3::X, 0.0);
    }
    b.lathe(&[(0.34, 6.06), (0.34, 6.12), (0.16, 6.34), (0.09, 6.40), (0.09, 6.52), (0.04, 6.60), (0.0, 6.72)], 6, true);
    b.pop();
    b.finish()
}

fn play_of(name: &str) -> Option<Play> {
    let ahead = Vec2::Y;
    Some(match name {
        "stand" => Play::Idle(Stance::Stand),
        "ready" => Play::Idle(Stance::Ready),
        "dark" => Play::Idle(Stance::Dark),
        "spent" => Play::Idle(Stance::Spent),
        "ramp" => Play::Idle(Stance::Ramp),
        "seated" => Play::Idle(Stance::Seated),
        "aside" => Play::Idle(Stance::Aside),
        "home" => Play::Idle(Stance::Home),
        "walk" => Play::Walk(Gait::Walk, 1.7, ahead),
        "stalk" => Play::Walk(Gait::Stalk, 1.5, ahead),
        "prowl" => Play::Walk(Gait::Prowl, 3.0, ahead),
        "run" => Play::Walk(Gait::Prowl, 6.5, ahead),
        "stroll" => Play::Walk(Gait::Home, 1.5, ahead),
        _ => Play::Act(Act::named(name)?),
    })
}

pub fn hal(args: &[String]) {
    let num = |k: &str, d: f32| arg(args, k).map_or(d, |v| v.parse().unwrap());
    let acts: Vec<&str> = arg(args, "act").unwrap_or("stand").split(',').collect();
    let cams: Vec<&str> = arg(args, "cam").unwrap_or("player").split(',').collect();
    let mut lib = Library::default();
    let mut stage = Stage::default();
    let after = |a: &str| matches!(a, "home" | "stroll");
    for k in [(Kind::Person(Who::Hal), acts.iter().any(|a| !after(a))), (Kind::Person(Who::HalHome), acts.iter().any(|a| after(a))), (Kind::Person(Who::Avatar), true), (Kind::Gear(Gear::Lamppole), true), (Kind::Gear(Gear::Long0), true), (Kind::Gear(Gear::Lantern), true)] {
        if k.1 {
            let t0 = std::time::Instant::now();
            stage.build(k.0, &mut lib);
            println!("{:?} {:?}: {} triangles", k.0, t0.elapsed(), lib.bodies.last().unwrap().tris());
        }
    }
    let wick = Vec3::Y * num("wick", 5.8);
    let lamp = lib.add(Model::simple("post", post(wick.y), 400.0));
    // The Avenue as he comes down it: two rows, the last ones near the horizon.
    let posts: Vec<Vec3> = if num("lamps", 1.0) > 0.0 { (-3..12).flat_map(|i| [-1.0f32, 1.0].map(|s| Vec3::new(s * num("wide", 5.2), 0.0, 13.0 * i as f32 + 3.0))).collect() } else { vec![] };

    let size = arg(args, "size").map(nums).map_or((300, 300), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let terrain = Terrain::flat();
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &terrain, &leaves, &mut lib);
    let (hour, dark) = (num("hour", 22.5), num("dark", 0.0));
    let night = smoothstep(0.12, -0.05, sun_at(hour).y);
    for name in &acts {
        let play = play_of(name).unwrap_or_else(|| panic!("he does not know how to {name}"));
        let len = match play {
            Play::Act(a) => a.take().len,
            Play::Walk(_, v, _) => breach_core::people::hal_moves::stride(v) / v,
            Play::Idle(_) => 5.0,
        };
        let n = num("n", if matches!(play, Play::Idle(_)) { 1.0 } else { 8.0 }) as usize;
        let times: Vec<f32> = arg(args, "t").map_or_else(|| (0..n).map(|i| len * i as f32 / (n.max(2) - 1) as f32).collect(), nums);
        let (w, h) = (size.0 as usize, size.1 as usize);
        let mut sheet = vec![255u8; w * times.len() * h * cams.len() * 4];
        let mut hal = Hal::new(&stage, after(name));
        (hal.dark, hal.lit) = (dark, num("lit", if after(name) { 0.0 } else { 1.0 }));
        // What he was doing before: whatever that move usually follows.
        let before = match play {
            Play::Act(Act::Step | Act::Double | Act::Flurry) => Play::Idle(Stance::Dark),
            Play::Act(Act::Tired1 | Act::Tired2 | Act::Tired3) => Play::Idle(Stance::Spent),
            Play::Act(Act::Light | Act::Douse | Act::Listen | Act::Look | Act::Sit | Act::Hat | Act::Gives) => Play::Idle(Stance::Stand),
            Play::Act(Act::GetUp) => Play::Idle(Stance::Seated),
            Play::Act(_) => Play::Idle(Stance::Ready),
            p => p,
        };
        hal.play(before, 0.01);
        let man = arg(args, "man").map(nums);
        let mut other = Human::new(&stage, Kind::Person(Who::Avatar), Some(if num("lantern", 0.0) > 0.0 { Gear::Lantern } else { Gear::Long0 }), 0.11);
        let (mut pos, mut yaw) = (Vec3::ZERO, 0.0f32);
        // The lamp he sees to stands where the score expects one.
        let task = match play {
            Play::Act(Act::Light | Act::Douse) => Some(Vec3::new(0.25, 0.0, -3.7)),
            Play::Act(Act::Excuse) => Some(Vec3::new(-0.40, 0.0, 4.35)),
            Play::Act(Act::Excuse2) => Some(Vec3::new(0.90, 0.0, 3.40)),
            _ => None,
        };
        let dt = 1.0 / 60.0;
        let mut time = 20.0;
        let mut list = DrawList::default();
        let mut now = -1.2f32;
        let wind = Vec3::new(0.9, 0.0, 0.35) * num("wind", 1.0);
        for (col, &t) in times.iter().enumerate() {
            while now < t - 1e-4 {
                now += dt;
                time += dt;
                if now >= 0.0 && now - dt < 0.0 {
                    hal.play(play, 0.12);
                }
                let (d, turn) = hal.step(yaw, dt);
                (pos, yaw) = (pos + d, yaw + turn);
                if let Play::Walk(_, v, _) = play {
                    pos.z -= v * dt;
                }
                hal.lamp = task.map(|p| p + wick);
                hal.place(&stage, None, pos, yaw, wind, time, dt);
                if let Some(m) = &man {
                    let to = Vec3::new(m[0], 0.0, m[1]);
                    let mut p = anim::guard();
                    let (mut at, mut look) = (to, dir_yaw(flat(pos - to)));
                    if let Some(u) = arg(args, "up").map(|u| u.parse::<f32>().unwrap()) {
                        // Up the pole, a lantern in his hand.
                        let road = hal.road(&stage);
                        at = road.from.lerp(road.to, u);
                        look = dir_yaw(flat(road.to - road.from));
                        p = if u < 0.97 { anim::locomotion(&Loco { phase: u * 2.6, speed: 5.0, ..Default::default() }) } else { reaching() };
                    } else if num("open", 0.0) > 0.0 {
                        p = open_hand();
                    }
                    other.look = Some(hal.body.joint(breach_core::rig::bone::HEAD));
                    other.act(&stage, None, &p, at, Quat::from_rotation_y(look), wind, time, dt);
                }
            }
            for (row, cam) in cams.iter().enumerate() {
                let m = man.as_ref().map_or(Vec3::new(0.0, 0.0, -5.0), |m| Vec3::new(m[0], 0.0, m[1]));
                let to = flat(pos - m).normalize_or(Vec3::Z);
                let right = Vec3::new(-to.z, 0.0, to.x);
                let head = hal.body.joint(breach_core::rig::bone::HEAD);
                let v3 = Vec3::new;
                let (eye, aim, fov) = match *cam {
                    "first" => (m - to * 1.6 + right * 0.55 + Vec3::Y * 1.6, pos + Vec3::Y * 2.3, 0.80),
                    "player" => (m - to * 3.4 + right * 0.75 + Vec3::Y * 1.6, pos.lerp(m, 0.25) + Vec3::Y * 2.35, 0.95),
                    "low" => (m - to * 5.5 + right * 0.9 + Vec3::Y * 0.9, pos + Vec3::Y * 2.7, 0.85),
                    "side" => (v3(13.0, 1.9, pos.z - 1.9), v3(0.0, 2.7, pos.z - 1.9), 0.55),
                    "left" => (v3(-13.0, 1.9, pos.z - 1.9), v3(0.0, 2.7, pos.z - 1.9), 0.55),
                    "front" => (pos + v3(0.0, 1.8, -12.0), pos + v3(0.0, 2.9, 0.0), 0.55),
                    "back" => (pos + v3(0.0, 1.8, 12.0), pos + v3(0.0, 2.9, 0.0), 0.55),
                    "far" => (pos + v3(1.2, 1.6, -15.0), pos + v3(0.0, 2.6, 0.0), 0.62),
                    "quarter" => (pos + v3(-6.5, 1.7, -8.0), pos + v3(0.0, 2.7, -0.8), 0.60),
                    "face" => { let f = hal.body.facing().1; (head + f * 2.1 + Vec3::Y * 0.10, head + Vec3::Y * 0.42, 0.62) }
                    "pole" => { let r = hal.road(&stage); let s = v3(1.0, 0.0, 0.0); ((r.face + r.to) * 0.5 + s * 2.6 + Vec3::Y * 0.9, (r.face + r.to) * 0.5 + Vec3::Y * 0.75, 0.75) }
                    _ => { let q: Vec<f32> = cam.split('/').map(|x| x.parse().expect("a camera: x/y/z/x/y/z")).collect(); (v3(q[0], q[1], q[2]), v3(q[3], q[4], q[5]), q.get(6).copied().unwrap_or(0.8)) }
                };
                list.clear();
                list.view = View { pos: eye, rot: look_rot(aim - eye, Vec3::Y), fov };
                list.env = Env { sun: sun_at(hour), moon: Vec3::new(-sun_at(hour).x, (-sun_at(hour).y).max(0.25), 0.55).normalize(), clouds: num("clouds", 0.3), fog_density: num("fog", 0.0016), exposure: num("ev", 1.0), wind: Vec2::new(wind.x, wind.z), ..Default::default() };
                (list.time, list.dt, list.cut) = (time, dt, true);
                let lit = |i: usize| if num("behind", 0.0) > 0.0 { ((posts[i].z > pos.z - 1.0) as u8 as f32) * night } else { night * (1.0 - dark) };
                for (i, p) in posts.iter().enumerate() {
                    let k = lit(i);
                    list.props.push((lamp, Inst::new(*p, 0.0, 1.0).glow(k)));
                    if k > 0.0 && p.distance(pos) < 60.0 {
                        list.lights.push(Light { size: 0.3, ..Light::new(*p + wick, 13.0, Vec3::new(1.0, 0.56, 0.22) * 11.0 * k) });
                    }
                }
                if let Some(p) = task {
                    let on = matches!(play, Play::Act(Act::Light)) && t > 2.15 || matches!(play, Play::Act(Act::Excuse)) && t > 2.30 || matches!(play, Play::Act(Act::Excuse2)) && t > 1.45 || matches!(play, Play::Act(Act::Douse)) && t < 0.80;
                    list.props.push((lamp, Inst::new(p, 0.0, 1.0).glow(on as u8 as f32)));
                    if on {
                        list.lights.push(Light { size: 0.3, ..Light::new(p + wick, 13.0, Vec3::new(1.0, 0.56, 0.22) * 11.0) });
                    }
                }
                hal.draw(&stage, 1, &Look::default(), &mut list);
                if man.is_some() {
                    other.draw(&stage, 50, &Look::default(), &mut list);
                }
                if num("tris", 0.0) > 0.0 {
                    println!("{} joints, {} particles, {} lights", list.joints.len(), list.particles.len(), list.lights.len());
                }
                for i in 0..warm(args) {
                    r.render(&list, &target);
                    list.cut = false;
                    if i % 8 == 7 {
                        r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                    }
                }
                let px = read_back(&r.gpu, &tex);
                for y in 0..h {
                    let at = ((row * h + y) * w * times.len() + col * w) * 4;
                    sheet[at..at + w * 4].copy_from_slice(&px[y * w * 4..(y + 1) * w * 4]);
                }
            }
        }
        save(&args[1].replace('%', name), (w * times.len()) as u32, (h * cams.len()) as u32, &sheet);
    }
}

fn reaching() -> Pose {
    let mut p = anim::guard();
    p.hand[1] = Vec3::new(0.26, -0.10, -0.82);
    p.aim[1] = Vec3::new(0.0, 1.0, -0.1);
    p.foot = [Vec3::new(-0.05, 0.105, -0.16), Vec3::new(0.05, 0.105, 0.22)];
    p
}
/// Weapon down, one hand up.
fn open_hand() -> Pose {
    let mut p = Pose::stand();
    p.hand[0] = Vec3::new(0.10, 0.93, -0.22);
    p.aim[0] = Vec3::new(0.9, 0.2, 0.3);
    p.hand[1] = Vec3::new(0.24, -0.90, 0.10);
    p.head = Vec3::new(-0.34, 0.0, 0.0);
    p
}
