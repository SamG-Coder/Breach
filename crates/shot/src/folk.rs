//! Contact sheets of people for whoever dresses them: everybody a row, one view a column, posed and lit
//! by the same code as in the game.
//!
//! `folk out.png who=nell,dom see=front,quarter,side,back,whole,behind tile=300,360 mood=glad
//! pose=pair say=slow@0.8 gear=mug left=crutch visor=1 worn=1 hour=10 time=4 fast=1`
//!
//! A `pose` is a [`anim::Manner`] by name, `stand`, `sit` or `pair`; without one everybody stands in
//! their own way. With `row=1` they all stand side by side instead, and every view is a picture.
//! `things=mug,torch` shows what they carry from three sides. A `+` between arguments begins another
//! sheet, whose file comes first: `folk a.png who=nell fast=1 + b.png things=mug fast=1`.

use super::{arg, nums, quality, read_back, save, warm, Headless, FORMAT};
use breach_core::anim::{self, Manner};
use breach_core::beast::Kind;
use breach_core::cast::{self, Gear, Who, GEAR};
use breach_core::doll::{Human, Look, Mood, Stage};
use breach_core::foliage::LeafAtlas;
use breach_core::game::sun_at;
use breach_core::gesture::{self, Gesture, Say};
use breach_core::math::*;
use breach_core::rig::{Pose, Rig, R};
use breach_core::scene::{DrawList, Env, Library, View};
use breach_core::terrain::Terrain;
use breach_render::Renderer;
use glam::{Mat4, Quat, Vec3};

/// From where one looks: how far round, how much of the height is in the picture, whether it is about the
/// head, and how far up the camera is.
const VIEWS: [(&str, f32, f32, bool, f32); 15] = [
    ("face", 0.0, 0.40, true, 0.0),
    ("turned", 0.66, 0.40, true, 0.02),
    ("front", 0.0, 0.68, true, 0.03),
    ("quarter", 0.62, 0.68, true, 0.05),
    ("left", -0.62, 0.68, true, 0.05),
    ("side", 1.5708, 0.68, true, 0.0),
    ("back", PI, 0.68, true, 0.05),
    ("nape", 2.5, 0.68, true, 0.10),
    ("chest", 0.30, 1.00, true, 0.10),
    ("full", 0.0, 2.10, false, 0.10),
    ("whole", 0.55, 2.10, false, 0.25),
    ("profile", 1.5708, 2.10, false, 0.10),
    ("behind", PI - 0.35, 2.10, false, 0.25),
    ("game", 0.75, 3.00, false, 1.60),
    ("feet", 0.70, 0.55, false, 0.35),
];

fn pose(args: &[String], rig: &Rig, who: Who, time: f32) -> Pose {
    let mut p = match arg(args, "pose") {
        Some("stand") => Pose::stand(),
        Some("sit") => anim::sit(time),
        Some("pair") => gesture::pair(rig, who).unwrap_or_default(),
        Some(name) => anim::bearing(rig, Manner::named(name).expect("no such manner"), time),
        None => anim::bearing(rig, Manner::of(who), time),
    };
    if let Some(s) = arg(args, "say") {
        let (name, t) = s.split_once('@').unwrap_or((s, "1"));
        Say { t: t.parse().unwrap(), ..Say::new(Gesture::named(name).expect("no such gesture"), 2.4) }.over(rig, &mut p, R, true);
    }
    p
}

pub fn folk(args: &[String]) {
    for sheet in args[1..].split(|a| a == "+") {
        let args: Vec<String> = std::iter::once(args[0].clone()).chain(sheet.iter().cloned()).collect();
        if arg(&args, "things").is_some() { things(&args) } else { people(&args) }
    }
}

/// What they carry: each a row, from the side of the reader, from the other one, and from above.
fn things(args: &[String]) {
    let what: Vec<Gear> = arg(args, "things").unwrap().split(',').map(named).collect();
    let tile = arg(args, "tile").map(nums).map_or((300, 300), |v| (v[0] as u32, v[1] as u32));
    let mut lib = Library::default();
    let mut stage = Stage::default();
    for g in &what {
        stage.build(Kind::Gear(*g), &mut lib);
        println!("{:12} {} triangles", format!("{g:?}"), lib.bodies.last().unwrap().tris());
    }
    let bounds: Vec<(Vec3, Vec3)> = lib.bodies.iter().map(|m| m.verts.iter().map(|v| Vec3::from(v.v.pos)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)))).collect();
    let (gpu, tex) = Headless::open(tile);
    let target = tex.create_view(&Default::default());
    let mut r = Renderer::new(gpu, FORMAT, tile, quality(args), &Terrain::flat(), &LeafAtlas::paint(64), &mut lib);
    // Things are held, so the side one reads looks along +X or +Z.
    let see = [(0.45f32, 0.18f32), (2.05, 0.18), (1.10, 1.05)];
    let (w, h) = (tile.0 as usize, tile.1 as usize);
    let mut sheet = vec![255u8; see.len() * w * what.len() * h * 4];
    for (k, g) in what.iter().enumerate() {
        let (lo, hi) = bounds[k];
        let (mid, rad) = ((lo + hi) * 0.5, (hi - lo).length() * 0.5);
        let up = Vec3::Y * (0.01 - lo.y);
        for (j, (yaw, pitch)) in see.iter().enumerate() {
            let look = mid + up;
            let fov = 0.45f32;
            let eye = look + Quat::from_rotation_y(*yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z * (rad / (fov * 0.5).sin());
            let mut list = DrawList { view: View { pos: eye, rot: look_rot(look - eye, Vec3::Y), fov }, env: Env { sun: sun_at(10.0), ..Default::default() }, time: 20.0, dt: 1.0 / 60.0, cut: true, ..Default::default() };
            stage.draw_gear(*g, 1, &Mat4::from_translation(up), &Look::default(), &mut list);
            shoot(&mut r, &mut list, &target, warm(args));
            paste(&mut sheet, see.len() * w, (j * w, k * h), (w, h), &read_back(&r.gpu, &tex));
        }
    }
    save(&args[1], (see.len() * w) as u32, (what.len() * h) as u32, &sheet);
}

fn named(n: &str) -> Gear {
    *GEAR.iter().find(|g| format!("{g:?}").eq_ignore_ascii_case(n)).unwrap_or_else(|| panic!("nothing called {n}"))
}
fn shoot(r: &mut Renderer, list: &mut DrawList, target: &wgpu::TextureView, frames: u32) {
    for i in 0..frames {
        r.render(list, target);
        list.cut = false;
        list.time += list.dt;
        if i % 8 == 7 {
            r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        }
    }
}
fn paste(sheet: &mut [u8], wide: usize, at: (usize, usize), size: (usize, usize), px: &[u8]) {
    for y in 0..size.1 {
        let to = ((at.1 + y) * wide + at.0) * 4;
        sheet[to..to + size.0 * 4].copy_from_slice(&px[y * size.0 * 4..(y + 1) * size.0 * 4]);
    }
}

fn people(args: &[String]) {
    let names: Vec<&str> = arg(args, "who").unwrap_or("nell,dom,tam,halvard,gwen,osman,bea,sol").split(',').collect();
    let cast_: Vec<Who> = names.iter().map(|n| cast::ALL.iter().find(|w| w.1 == *n).unwrap_or_else(|| panic!("nobody called {n}")).0).collect();
    let see: Vec<_> = arg(args, "see").unwrap_or("front,quarter,side,back").split(',').map(|v| *VIEWS.iter().find(|x| x.0 == v).unwrap_or_else(|| panic!("no view called {v}"))).collect();
    let num = |k: &str, d: f32| arg(args, k).map_or(d, |v| v.parse().unwrap());
    let row = num("row", 0.0) > 0.0;
    let tile = arg(args, "tile").map(nums).map_or(if row { (1200, 540) } else { (300, 360) }, |v| (v[0] as u32, v[1] as u32));
    let thing = |k: &str| arg(args, k).map(named);

    let mut lib = Library::default();
    let mut stage = Stage::default();
    for (w, n) in cast_.iter().zip(&names) {
        let t0 = std::time::Instant::now();
        stage.build(Kind::Person(*w), &mut lib);
        println!("{n:8} {:?}: {} triangles, {} joints", t0.elapsed(), lib.bodies.last().unwrap().tris(), stage.rig(Kind::Person(*w)).joint_count());
    }
    for g in GEAR {
        stage.build(Kind::Gear(*g), &mut lib);
    }
    let terrain = Terrain::flat();
    let (gpu, tex) = Headless::open(tile);
    let target = tex.create_view(&Default::default());
    let mut r = Renderer::new(gpu, FORMAT, tile, quality(args), &terrain, &LeafAtlas::paint(64), &mut lib);
    let time = num("time", 4.0);
    let gap = num("gap", 0.80);

    let count = if row { 1 } else { cast_.len() };
    let (cols, w, h) = (see.len(), tile.0 as usize, tile.1 as usize);
    let mut sheet = vec![255u8; cols * w * count * h * 4];
    for k in 0..count {
        // Everybody at once, or one after the other.
        let on: Vec<(usize, Who)> = if row { cast_.iter().copied().enumerate().collect() } else { vec![(k, cast_[k])] };
        let mut dolls: Vec<Human> = on
            .iter()
            .map(|(i, who)| {
                let kind = Kind::Person(*who);
                let mut d = Human::new(&stage, kind, thing("gear"), 0.0);
                d.off = thing("left").or((*who == Who::Bea && arg(args, "pose").is_none()).then_some(Gear::Crutch));
                d.mask = (num("visor", 0.0) > 0.0).then_some(Gear::Visor);
                d.worn = num("worn", if arg(args, "pose") == Some("pair") { 1.0 } else { 0.0 });
                let own = Mood::of(*who);
                d.feel(arg(args, "mood").and_then(Mood::named).map_or(own, |m| own.put(m)));
                let at = if row { Vec3::X * (*i as f32 - (cast_.len() - 1) as f32 * 0.5) * gap } else { Vec3::ZERO };
                for f in 0..80 {
                    let gust = 0.6 + 0.4 * (f as f32 * 0.07).sin();
                    let t = time + if row { *i as f32 * 1.7 } else { 0.0 };
                    d.act(&stage, None, &pose(args, stage.rig(kind), *who, t), at, Quat::from_rotation_y(PI), Vec3::new(0.5, 0.0, 0.2) * gust, t + 6.0, 1.0 / 60.0);
                }
                d
            })
            .collect();
        for (j, (_, yaw, high, bust, up)) in see.iter().enumerate() {
            let d = &dolls[0];
            let head = d.visor(&stage).transform_point3(Vec3::new(0.0, -0.030, 0.010));
            let feet = high < &1.0 && !bust;
            let look = if *bust { head - Vec3::Y * (high - 0.36) * 0.30 } else { Vec3::Y * if feet { 0.16 } else { high * 0.465 } };
            let look = if row { Vec3::Y * if *bust { 1.42 } else { 0.90 } } else { look };
            let fov = 0.5f32;
            let wide = if row { (cast_.len() as f32 * gap + 0.5) / (w as f32 / h as f32) } else { *high };
            let eye = look + yaw_dir(yaw + PI) * (wide * 0.5 / (fov * 0.5).tan()) + Vec3::Y * *up;
            let mut list = DrawList {
                view: View { pos: eye, rot: look_rot(look - eye, Vec3::Y), fov },
                env: Env { sun: sun_at(num("hour", 10.0)), ..Default::default() },
                time: 20.0,
                dt: 1.0 / 60.0,
                cut: true,
                ..Default::default()
            };
            for (i, d) in dolls.iter_mut().enumerate() {
                d.draw(&stage, i as u32 + 1, &Look::default(), &mut list);
            }
            shoot(&mut r, &mut list, &target, warm(args));
            paste(&mut sheet, cols * w, (j * w, k * h), (w, h), &read_back(&r.gpu, &tex));
        }
    }
    save(&args[1], (cols * w) as u32, (count * h) as u32, &sheet);
}
