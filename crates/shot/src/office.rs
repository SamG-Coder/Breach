//! Postcards from the fourteenth floor and the roof: the pictures the story needs, by name.
//! `office out%.png what=desk,nell fast=1`; `hour=`, `storm=`, `power=`, `knob=` have the last word.
//! Without `what`, a list. The number of a picture is its place in `what`.

use super::*;
use sets::{Air, Zone};

struct Card {
    name: &'static str,
    zone: Zone,
    eye: [f32; 3],
    look: [f32; 3],
    fov: f32,
    /// Hour, storm, power.
    air: [f32; 3],
    /// Who is in it, by spot: `name@spot`, with a `~` in front of the spot if they sit.
    who: &'static str,
    knob: &'static str,
}
const fn card(name: &'static str, eye: [f32; 3], look: [f32; 3], fov: f32, hour: f32, who: &'static str) -> Card {
    Card { name, zone: Zone::Office, eye, look, fov, air: [hour, 0.0, 1.0], who, knob: "" }
}
const fn up(name: &'static str, eye: [f32; 3], look: [f32; 3], fov: f32, hour: f32, who: &'static str) -> Card {
    Card { zone: Zone::Roof, ..card(name, eye, look, fov, hour, who) }
}
const CARDS: &[Card] = &[
    // The six the story needs.
    card("desk", [-6.75, 1.50, 4.55], [-4.75, 0.92, 6.75], 0.80, 9.2, ""),
    card("nell", [-6.95, 1.62, 3.25], [-4.55, 0.92, 5.55], 0.85, 9.2, "nell@~desk nell"),
    card("table", [10.0, 1.52, -2.95], [10.05, 1.10, -8.6], 0.95, 11.0, "gwen@meeting screen;dom@~meeting 3;osman@~meeting 5;bea@~meeting 6;nell@~meeting 1"),
    card("sill", [-1.62, 1.28, 5.35], [-1.62, 1.12, 8.9], 0.80, 12.4, "nell@~sill;dom@~sill 2"),
    card("lift", [-8.35, 1.62, 0.35], [-12.9, 1.25, -1.75], 0.85, 9.0, "dom@lift"),
    Card { air: [21.0, 0.0, 1.0], ..card("last", [3.6, 1.75, 1.35], [-5.6, 1.05, 5.4], 0.85, 21.0, "") },
    // Out of the lift.
    card("arrive", [-12.3, 1.72, -1.0], [-3.0, 1.10, 1.3], 0.95, 9.0, ""),
    card("reception", [-12.4, 1.65, -1.55], [-8.3, 1.45, -4.1], 0.95, 9.0, "tam@reception seat"),
    card("badge", [-8.0, 1.70, 3.05], [-11.9, 1.15, 5.9], 0.95, 9.0, "tam@badge camera;nell@badge mark"),
    card("portrait", [-9.75, 1.52, 5.4], [-11.7, 1.42, 5.4], 0.55, 9.0, "nell@badge mark"),
    card("halvard", [-8.4, 1.65, -5.0], [-12.4, 1.20, -8.1], 0.95, 18.2, ""),
    // Each corner, at the height of the eyes.
    card("floor", [-7.0, 1.85, 1.3], [3.5, 0.95, 4.2], 0.95, 10.0, ""),
    card("back", [6.6, 1.85, 1.5], [-5.0, 0.95, 5.0], 0.95, 15.5, ""),
    card("bartleby", [-1.9, 1.55, -5.5], [-1.9, 1.45, -9.0], 0.95, 10.0, ""),
    card("altar", [-2.2, 1.70, -0.4], [-1.7, 1.45, -9.0], 0.80, 10.0, ""),
    card("kitchen", [2.2, 1.70, -4.2], [4.6, 1.15, -8.6], 0.95, 12.3, "dom@kettle"),
    card("board", [2.6, 1.62, -6.9], [1.6, 1.72, -9.0], 0.70, 12.3, ""),
    card("poster", [5.3, 1.62, -6.6], [7.0, 1.60, -7.2], 0.80, 12.3, ""),
    card("glass", [4.4, 1.75, 0.2], [9.6, 1.1, -5.6], 0.90, 10.0, ""),
    card("cupboard", [-6.0, 1.70, -5.9], [-6.2, 1.15, -8.9], 0.95, 14.0, "nell@cupboard"),
    card("dom", [8.35, 1.62, 4.15], [11.7, 0.95, 6.6], 0.90, 9.5, "dom@~desk dom"),
    card("domsview", [12.2, 1.75, 6.9], [4.0, 0.85, 4.6], 0.95, 15.5, ""),
    card("post", [3.6, 1.55, 7.4], [5.6, 0.95, 5.5], 0.90, 11.0, ""),
    card("tam", [-2.55, 1.45, 3.65], [-4.2, 0.92, 4.45], 0.80, 14.0, ""),
    card("osman", [-2.35, 1.50, 6.9], [-4.2, 0.80, 5.9], 0.80, 14.0, ""),
    card("gwen", [0.05, 1.45, 3.55], [2.0, 0.90, 4.5], 0.80, 14.0, ""),
    card("bea", [0.15, 1.45, 5.35], [1.95, 0.92, 6.05], 0.80, 14.0, ""),
    card("ward", [3.95, 1.45, 5.05], [2.1, 0.92, 6.0], 0.80, 14.0, ""),
    card("yours", [-5.75, 1.45, 5.35], [-4.55, 0.78, 6.15], 0.85, 9.2, ""),
    card("stickies", [-5.35, 1.22, 4.25], [-4.50, 0.98, 4.32], 0.70, 9.2, ""),
    card("folder", [-4.93, 0.92, 7.42], [-4.93, 0.03, 6.68], 0.50, 9.2, ""),
    card("across", [-2.55, 1.62, 3.05], [-5.35, 0.95, 6.75], 0.80, 9.2, ""),
    card("game", [-8.6, 2.35, 5.9], [-4.6, 1.0, 5.6], 0.95, 9.4, "nell@~desk nell;dom@~desk you"),
    card("walk", [-9.9, 2.45, 1.9], [-5.6, 1.15, 1.0], 0.95, 9.4, "nell@office"),
    card("window", [5.4, 1.65, 7.6], [4.6, 0.4, 14.0], 0.95, 9.4, ""),
    card("east", [11.6, 1.65, -0.4], [16.0, 1.2, -0.2], 0.95, 7.4, ""),
    // Hours.
    card("gold", [6.4, 1.75, 1.6], [-5.0, 0.95, 5.2], 0.95, 17.4, ""),
    card("evening", [-7.0, 1.85, 1.3], [3.5, 1.05, 4.2], 0.95, 19.2, ""),
    Card { air: [11.0, 1.0, 1.0], ..card("storm", [-2.4, 1.70, 2.2], [-1.0, 1.25, 9.0], 0.95, 11.0, "") },
    Card { air: [11.0, 1.0, 0.0], ..card("outage", [-7.0, 1.85, 1.3], [3.5, 1.05, 4.2], 0.95, 11.0, "") },
    Card { air: [11.0, 1.0, 0.0], ..card("exit", [-8.6, 1.65, -1.8], [-11.6, 1.35, -9.0], 0.95, 11.0, "") },
    Card { knob: "desk:1", ..card("lean", [-3.7, 1.35, 8.0], [-5.1, 0.55, 6.0], 0.85, 9.2, "") },
    Card { knob: "desk:1.55", ..card("falling", [-3.4, 1.35, 8.1], [-5.1, 0.55, 6.0], 0.95, 17.4, "") },
    Card { knob: "desk:2", ..card("fallen", [-3.4, 1.35, 8.1], [-5.1, 0.35, 6.2], 0.95, 17.4, "") },
    Card { knob: "desk:3", ..card("mended", [-3.7, 1.35, 8.0], [-5.1, 0.55, 6.0], 0.85, 9.2, "") },
    Card { knob: "rows:4", ..card("rows", [-8.0, 2.0, 4.9], [3.0, 1.2, 3.6], 0.95, 20.4, "") },
    Card { air: [21.0, 0.0, 1.0], ..card("lastdesk", [-7.3, 1.55, 3.9], [-4.7, 1.05, 6.4], 0.85, 21.0, "nell@~desk you") },
    // The roof.
    up("roof", [-3.6, 1.95, 5.6], [3.4, 1.0, -0.6], 0.95, 12.4, ""),
    up("roofdoor", [-6.4, 1.70, -6.2], [4.0, 1.3, -0.4], 1.0, 12.4, ""),
    up("house", [-3.2, 1.75, -0.6], [-9.8, 1.7, -6.6], 1.0, 12.4, ""),
    up("noon", [-1.35, 1.80, 3.35], [1.9, 0.75, 0.3], 0.85, 12.4, "nell@~roof 1;dom@~roof 2;tam@~roof 3"),
    Card { knob: "pizza:4", ..up("plan", [1.05, 1.75, 1.62], [1.15, 0.84, 0.92], 0.75, 12.6, "") },
    up("loft", [-8.0, 1.6, 6.0], [-11.2, 1.1, 3.6], 0.9, 12.4, ""),
    up("herbs", [-10.7, 1.35, 0.7], [-12.6, 0.75, -0.9], 0.85, 12.4, ""),
    up("beds", [1.6, 1.65, 4.6], [2.2, 0.95, 8.6], 0.95, 12.4, ""),
    up("wash", [3.2, 1.65, -0.8], [-3.0, 1.7, -5.4], 0.95, 12.4, ""),
    up("edge", [9.2, 1.70, 1.8], [16.0, 0.8, -2.6], 0.95, 12.4, ""),
    up("dawn", [8.35, 1.42, -2.65], [16.0, 1.15, 0.9], 0.90, 6.1, ""),
    up("sunrise", [9.0, 1.45, -1.05], [16.0, 1.42, -1.75], 0.85, 6.35, "nell@~roof chair"),
    up("grey", [8.35, 1.42, -2.65], [16.0, 1.15, 0.9], 0.90, 5.3, ""),
    up("down", [12.4, 1.75, -1.5], [22.0, -22.0, 3.0], 0.95, 12.4, ""),
    up("west", [2.0, 1.80, 3.0], [-20.0, 1.0, 0.0], 1.0, 12.4, ""),
    up("north", [2.0, 1.80, 3.0], [4.0, 1.4, -20.0], 1.0, 12.4, ""),
    up("south", [0.0, 1.80, -3.0], [-2.0, 1.0, 20.0], 1.0, 12.4, ""),
    up("upgame", [-3.4, 2.5, 1.2], [1.4, 1.1, 0.9], 0.95, 12.4, "nell@~roof 2;dom@~roof you"),
];

pub fn run(args: &[String]) {
    let Some(what) = arg(args, "what") else {
        CARDS.iter().for_each(|c| println!("{:10} {:?} at {:5.2}, {}", c.name, c.zone, c.air[0], c.who));
        return;
    };
    let picks: Vec<&Card> = what.split(',').map(|w| CARDS.iter().find(|c| c.name == w).unwrap_or_else(|| panic!("no card called {w}"))).collect();
    let zone = picks[0].zone;
    assert!(picks.iter().all(|c| c.zone == zone), "one place at a time");
    let at = sets::ZONES.into_iter().find(|z| z.0 == zone).expect("a place").2;
    let mut lib = Library::default();
    let t0 = std::time::Instant::now();
    let mut world = World::only(zone, &mut lib);
    let tris: usize = lib.statics.iter().map(|(m, _)| lib.models[*m as usize].lods[0].0.solid.tris()).sum();
    println!("built   {:?}: {} models, {} placed, {tris} triangles", t0.elapsed(), lib.models.len(), lib.statics.len());
    // Everybody once, however many cards they are on.
    let mut cast_: Vec<(&str, cast::Who, rig::Rig)> = vec![];
    for key in picks.iter().flat_map(|c| c.who.split(';')).filter(|w| !w.is_empty()).map(|w| w.split('@').next().unwrap()) {
        if !cast_.iter().any(|c| c.0 == key) {
            let who = cast::ALL.iter().find(|c| c.1 == key).expect("no such character").0;
            let b = cast::make(who);
            lib.bodies.push(b.mesh);
            cast_.push((key, who, b.rig));
        }
    }
    let size = arg(args, "size").map(nums).map_or((960, 540), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &world.terrain, &LeafAtlas::paint(64), &mut lib);
    let last = |k: &str, d: f32| arg(args, k).map_or(d, |v| v.parse().unwrap());
    for (n, c) in picks.iter().enumerate() {
        world.knobs.clear();
        for k in arg(args, "knob").unwrap_or(c.knob).split(',').filter(|k| !k.is_empty()) {
            let (k, v) = k.split_once(':').expect("knob=rows:3");
            world.knobs.insert(k.replace('_', " ").leak(), v.parse().expect("number"));
        }
        let air = Air { hour: last("hour", c.air[0]), storm: last("storm", c.air[1]), power: last("power", c.air[2]), time: last("time", 20.0) };
        let (eye, look) = (at + Vec3::from(c.eye), at + Vec3::from(c.look));
        let mut list = DrawList {
            view: View { pos: eye, rot: look_rot(look - eye, Vec3::Y), fov: c.fov },
            env: sets::env(eye, &air).unwrap(),
            time: air.time,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        sets::draw(&world, eye, &air, &mut list);
        for (i, w) in c.who.split(';').filter(|w| !w.is_empty()).enumerate() {
            let (key, spot) = w.split_once('@').expect("name@spot");
            let (mesh, (_, who, rig)) = cast_.iter().enumerate().find(|c| c.1 .0 == key).unwrap();
            let sits = spot.starts_with('~');
            let s = world.spot(spot.trim_start_matches('~'));
            let time = 4.0 + i as f32;
            let pose = if sits { seated(rig, time) } else { anim::bearing(rig, anim::Manner::of(*who), time) };
            let m = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), Quat::from_rotation_y(s.yaw), s.pos);
            let start = list.joints.len() as u32;
            let solved = rig.solve(&pose);
            rig.joints(&solved, &m, &mut list.joints);
            let mut strings = Strings::default();
            strings.reset(rig, &solved, &m);
            for _ in 0..60 {
                strings.step(rig, &solved, &m, Vec3::ZERO, 1.0 / 60.0);
            }
            strings.joints(rig, &solved, &m, &mut list.joints);
            list.actors.push(Actor {
                key: i as u32 + 1,
                mesh: mesh as u16,
                joints: (start, list.joints.len() as u32 - start),
                tint: Vec3::ONE,
                spectral: 0.0,
                dissolve: 0.0,
                flash: 0.0,
                glow: Vec3::ONE,
                rim: 0.0,
                aura: Vec4::ZERO,
                center: s.pos + Vec3::Y,
                radius: 2.5 * rig.scale,
                face: Mood::of(*who).still(),
            });
        }
        for i in 0..warm(args) {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        save(&args[1].replace('%', &n.to_string()), size.0, size.1, &read_back(&r.gpu, &tex));
    }
}

/// On a chair 0.46 high, feet on the floor.
fn seated(rig: &rig::Rig, time: f32) -> Pose {
    let mut p = anim::sit(time);
    let hips = rig.rest[rig::bone::HIPS as usize].y;
    p.hips.y = (0.46 / rig.scale + 0.09 - hips) / rig.leg_len();
    p.torso.x = 0.06;
    p.lean.x = 0.0;
    p.head.x = 0.04;
    p
}
