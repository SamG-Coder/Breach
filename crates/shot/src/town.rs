//! The Marches from many places at many hours in one go, with people in them for scale:
//! `town out%.png "v=0,10.7,44>5,30,-60@9.5;-40,10.6,20>0,10,20@21*1.0" "who=nell:0,9,20,3.1" fast=1`.
//! A view is an eye, what it looks at, the hour and (if one likes) the angle of the lens, all of it in the
//! coordinates of the world. `lit=1` lights the window that is dark all week. For every view it says how
//! many triangles are in it.

use crate::{arg, fast, nums, quality, read_back, save, warm, Headless, FORMAT};
use breach_core::cast;
use breach_core::doll::Mood;
use breach_core::foliage::LeafAtlas;
use breach_core::game::sun_at;
use breach_core::math::*;
use breach_core::rig::Strings;
use breach_core::scene::{Actor, DrawList, Env, Inst, Library, View};
use breach_core::terrain::Terrain;
use breach_core::world::{LampKind, World};
use breach_core::anim;
use breach_render::Renderer;
use glam::{Mat4, Quat, Vec3, Vec4};

struct Look {
    eye: Vec3,
    at: Vec3,
    hour: f32,
    fov: f32,
}

fn looks(s: &str) -> Vec<Look> {
    s.split(';')
        .filter(|v| !v.trim().is_empty())
        .map(|v| {
            let (v, fov) = v.split_once('*').map_or((v, 1.0), |(a, b)| (a, b.trim().parse().expect("*lens")));
            let (v, hour) = v.split_once('@').map_or((v, 9.5), |(a, b)| (a, b.trim().parse().expect("@hour")));
            let (eye, at) = v.split_once('>').expect("eye>look");
            let p = |s: &str| {
                let n = nums(s);
                Vec3::new(n[0], n[1], n[2])
            };
            Look { eye: p(eye), at: p(at), hour, fov }
        })
        .collect()
}

pub fn town(args: &[String]) {
    let mut lib = Library::default();
    let t0 = std::time::Instant::now();
    let world = World::build(Terrain::generate(), &mut lib);
    println!("built   {:?}: {} models, {} placed, {} lamps, {} walls, {} decks", t0.elapsed(), lib.models.len(), lib.statics.len(), world.lamps.len(), world.walls.len(), world.decks.len());
    let views = looks(arg(args, "v").expect("v=eye>look@hour;..."));
    let size = arg(args, "size").map(nums).map_or((960, 540), |v| (v[0] as u32, v[1] as u32));

    // What there is to draw in each of them, before the renderer takes it all.
    let bounds: Vec<(Vec3, f32)> = lib.models.iter().map(|m| m.lods[0].0.bounds()).map(|(a, b)| ((a + b) * 0.5, (b - a).length() * 0.5)).collect();
    for (n, v) in views.iter().enumerate() {
        let dir = (v.at - v.eye).normalize();
        let half = ((v.fov * 0.5).tan() * (1.0 + (size.0 as f32 / size.1 as f32).powi(2)).sqrt()).atan();
        let mut by: std::collections::HashMap<&str, usize> = Default::default();
        for (m, i) in &lib.statics {
            let md = &lib.models[*m as usize];
            let (c, r) = bounds[*m as usize];
            let p = Vec3::from(i.pos);
            let d = p.distance(v.eye);
            let to = p + Quat::from_array(i.rot) * c * i.scale - v.eye;
            let r = r * i.scale;
            let off = to.normalize_or(dir).dot(dir).clamp(-1.0, 1.0).acos();
            if to.length() > r && off > half + (r / to.length()).min(1.0).asin() {
                continue;
            }
            if let Some((part, _)) = md.lods.iter().find(|l| d < l.1) {
                *by.entry(md.name).or_default() += part.solid.tris() + part.leafy.tris();
            }
        }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by_key(|b| std::cmp::Reverse(b.1));
        let sum: usize = by.iter().map(|b| b.1).sum();
        let near = world.lamps.iter().filter(|l| l.pos.distance(v.eye) < l.radius).count();
        println!("view {n}: {sum} triangles, {near} lamps reach the eye; {}", by.iter().take(9).map(|b| format!("{} {}", b.0, b.1)).collect::<Vec<_>>().join(", "));
    }

    let mut people = vec![];
    for w in arg(args, "who").unwrap_or("").split(';').filter(|w| !w.is_empty()) {
        let (key, v) = w.split_once(':').expect("who=nell:x,y,z,yaw");
        let who = cast::ALL.iter().find(|c| c.1 == key).expect("no such character").0;
        let b = cast::make(who);
        lib.bodies.push(b.mesh);
        people.push((who, b.rig, nums(v)));
    }
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(if fast(args) { 256 } else { 512 });
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &world.terrain, &leaves, &mut lib);
    for (n, v) in views.iter().enumerate() {
        let sun = sun_at(v.hour);
        let mut list = DrawList {
            view: View { pos: v.eye, rot: look_rot(v.at - v.eye, Vec3::Y), fov: v.fov },
            env: Env { sun, moon: Vec3::new(-sun.x, (-sun.y).max(0.25), 0.55).normalize(), ..Env::default() },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        // The same choice as the game makes.
        let night = smoothstep(0.12, -0.05, sun.y);
        let mut lamps: Vec<_> = world.lamps.iter().filter(|l| night > 0.02 || l.kind != LampKind::Night).map(|l| (l.pos.distance(v.eye) - l.radius, l)).filter(|l| l.0 < 150.0).collect();
        lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, l) in lamps.iter().take(40) {
            let k = if l.kind == LampKind::Night { night } else { 1.0 };
            list.lights.push(l.light(k * smoothstep(150.0, 90.0, *d)));
            list.props.extend(world.flame(l, k, v.eye, 20.0));
        }
        if arg(args, "lit").is_some() {
            if let (Some(m), Some(s)) = (world.moving.get("far window"), world.spots.get("far window")) {
                list.props.push((*m, Inst::new(s.pos, s.yaw + PI, 1.0)));
            }
        }
        for (i, (who, rig, p)) in people.iter().enumerate() {
            let start = list.joints.len() as u32;
            let pos = Vec3::new(p[0], p[1], p[2]);
            let m = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), Quat::from_rotation_y(p.get(3).copied().unwrap_or(0.0)), pos);
            let s = rig.solve(&anim::bearing(rig, anim::Manner::of(*who), 4.0 + i as f32));
            rig.joints(&s, &m, &mut list.joints);
            let mut strings = Strings::default();
            strings.reset(rig, &s, &m);
            for _ in 0..60 {
                strings.step(rig, &s, &m, Vec3::ZERO, 1.0 / 60.0);
            }
            strings.joints(rig, &s, &m, &mut list.joints);
            list.actors.push(Actor {
                key: i as u32 + 1,
                mesh: i as u16,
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
