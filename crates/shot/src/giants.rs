//! The two giants, moment by moment: many small pictures on one sheet.
//!
//! `giants out.png who=toll "do=house@0;idle@2;overhead*8" at=0.4,13,1.8,2.6 size=480,400 cols=4`
//!
//! Every moment is acted from its beginning, so that whatever swings has had its time. `at` is the
//! way round (0 is from the front), distance, height of the eye, height it looks at, and how far to
//! the side it looks; several views, separated by `;`, are drawn of every moment. `man=x,z` puts
//! somebody of ordinary size there (his right, and in front of him), `hold=0` onto the handle.

use super::*;
use breach_core::beast::Kind;
use breach_core::doll::{Look, Stage};
use breach_core::monsters::giants::{self, Act, Giant};

/// `act@time`, or `act*n` for a film strip, or `act@from-to*n`.
fn moments(which: u8, s: &str) -> Vec<(Act, f32)> {
    s.split(';').filter(|w| !w.is_empty()).flat_map(|w| {
        let (w, n) = w.split_once('*').map_or((w, 1usize), |(a, n)| (a, n.parse().expect("how many")));
        let (name, span) = w.split_once('@').unwrap_or((w, ""));
        let act = Act::named(name).unwrap_or_else(|| panic!("no such act: {name}"));
        let len = giants::clip(which, act).len;
        let (a, b) = match span.split_once('-') {
            Some((a, b)) => (a.parse().unwrap(), b.parse().unwrap()),
            None => span.parse().map_or((0.0, len), |t| (t, if n > 1 { len } else { t })),
        };
        (0..n).map(move |i| (act, if n > 1 { lerp(a, b, i as f32 / (n - 1) as f32) } else { a })).collect::<Vec<_>>()
    }).collect()
}

pub fn giants(args: &[String]) {
    let which = if arg(args, "who") == Some("registrar") { giants::REGISTRAR } else { giants::TOLL };
    let kind = Kind::Giant(which);
    let mut lib = Library::default();
    let mut stage = Stage::default();
    let t0 = std::time::Instant::now();
    stage.build(kind, &mut lib);
    println!("built   {:?}: {} triangles, {} joints", t0.elapsed(), lib.bodies[0].tris(), 23 + giants::extras(which));
    let who = cast::ALL.iter().find(|w| w.1 == arg(args, "person").unwrap_or("avatar")).expect("no such character").0;
    stage.build(Kind::Person(who), &mut lib);
    let mut props = vec![];
    if arg(args, "prop").is_some() {
        for (m, x) in [(giants::toll_house(), 0.0), (giants::toll_rest(), 9.72)] {
            println!("prop    {} triangles", m.tris());
            let id = lib.add(breach_core::scene::Model::simple("toll", m, 900.0));
            props.push((id, Inst::new(Vec3::new(-x, 0.0, if x > 0.0 { 0.68 } else { 0.0 }), 0.0, 1.0)));
        }
    }
    let size = arg(args, "size").map(nums).map_or((480, 400), |v| (v[0] as u32, v[1] as u32));
    let (gpu, tex) = Headless::open(size);
    let target = tex.create_view(&Default::default());
    let leaves = LeafAtlas::paint(64);
    let mut r = Renderer::new(gpu, FORMAT, size, quality(args), &Terrain::flat(), &leaves, &mut lib);
    let num = |k: &str, d: f32| arg(args, k).map_or(d, |v| v.parse().unwrap());
    let views: Vec<Vec<f32>> = arg(args, "at").unwrap_or("0.4,13,1.8,2.6").split(';').map(nums).collect();
    let shots: Vec<((Act, f32), &Vec<f32>)> = moments(which, arg(args, "do").unwrap_or("idle@2")).into_iter().flat_map(|m| views.iter().map(move |v| (m, v))).collect();
    let cols = (num("cols", 4.0) as usize).min(shots.len());
    let rows = shots.len().div_ceil(cols);
    let (w, h) = (size.0 as usize, size.1 as usize);
    let mut sheet = vec![255u8; w * cols * h * rows * 4];
    let speed = num("speed", 1.2);
    let sun = arg(args, "sun").map_or(sun_at(num("hour", 10.0)), |v| { let v = nums(v); Vec3::new(v[0], v[1], v[2]).normalize() });
    for (n, ((act, t), v)) in shots.iter().enumerate() {
        let (yaw, dist, height, look) = (v[0], v[1], v[2], v[3]);
        let side = Quat::from_rotation_y(yaw) * Vec3::X * v.get(4).copied().unwrap_or(0.0);
        let eye = yaw_dir(yaw + PI) * dist + Vec3::Y * height + side;
        let mut list = DrawList {
            view: View { pos: eye, rot: look_rot(Vec3::Y * look + side - eye, Vec3::Y), fov: num("fov", 0.72) },
            env: Env { sun, ..Default::default() },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        // The person first, for he is what the other one looks at.
        let man = arg(args, "man").map(nums).map(|v| Vec3::new(-v[0], 0.0, v[1]));
        let mut g = Giant::new(&stage, which);
        g.look = man.filter(|_| arg(args, "look").is_none()).map(|p| p + Vec3::Y * 1.5);
        let dt = 1.0 / 60.0;
        let before = if matches!(act, Act::Idle | Act::Walk | Act::Roll) { 0.0 } else { 0.6 };
        let mut now = -before;
        while now < *t + dt * 0.5 {
            let left = (*t - now).max(0.0);
            let from = match act {
                Act::Walk => Vec3::NEG_Z * speed * left,
                Act::Roll => Vec3::X * speed * left,
                _ => Vec3::ZERO,
            };
            // Until it begins he stands the way the act finds him.
            if now < 0.0 {
                g.take(&stage, None, &if before > 0.0 { giants::clip(which, *act).at(0.0) } else { giants::idle(which, 0.0) }, from, Quat::from_rotation_y(PI), 20.0 + now, dt);
            } else {
                g.play(&stage, None, *act, now, from, PI, 20.0 + now, dt);
            }
            now += dt;
        }
        if arg(args, "prop").is_some() && *act == Act::House {
            list.props.extend(props.iter().copied());
        } else {
            g.draw(&stage, 1, &Look::default(), &mut list);
        }
        let rig = stage.rig(Kind::Person(who));
        let mut person = |place: Mat4, pose: &Pose| {
            let start = list.joints.len() as u32;
            let s = rig.solve(pose);
            rig.joints(&s, &place, &mut list.joints);
            let mut strings = Strings::default();
            strings.reset(rig, &s, &place);
            for _ in 0..60 {
                strings.step(rig, &s, &place, Vec3::ZERO, 1.0 / 60.0);
            }
            strings.joints(rig, &s, &place, &mut list.joints);
            list.actors.push(Actor {
                key: 2, mesh: stage.mesh(Kind::Person(who)), joints: (start, list.joints.len() as u32 - start), tint: Vec3::ONE, spectral: 0.0, dissolve: 0.0, flash: 0.0,
                glow: Vec3::ONE, rim: 0.0, aura: Vec4::ZERO, center: place.w_axis.truncate() + Vec3::Y, radius: 3.0, face: Expression::default(),
            });
        };
        if let Some(i) = arg(args, "hold") {
            let k = g.hold(i.parse().unwrap());
            let long = k.hands[0].midpoint(k.hands[1]).distance(k.feet);
            let rot = Quat::from_rotation_y(dir_yaw(k.ahead));
            let place = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), rot, k.feet);
            // Hanging, or crouching if the ground is too near for that.
            let mut p = if long > 1.75 { anim::airborne(0.3, 0.0) } else { Pose::stand().body(Vec3::new(0.0, -0.20 - 0.35 * (1.75 - long).clamp(0.0, 1.0), 0.05), Vec3::new(0.35, 0.0, 0.0), Vec3::new(0.35, 0.0, 0.0)) };
            if long > 1.75 {
                p.foot = [Vec3::new(-0.10, 0.10, 0.10), Vec3::new(0.12, 0.22, 0.26)];
            }
            giants::cling(rig, &mut p, &place, k.hands);
            person(place, &p);
        } else if let Some(p) = man {
            person(Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), Quat::from_rotation_y(dir_yaw(-p)), p), &anim::guard());
        }
        for i in 0..warm(args) {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        let one = read_back(&r.gpu, &tex);
        let (x, y) = (n % cols * w, n / cols * h);
        for j in 0..h {
            let to = ((y + j) * w * cols + x) * 4;
            sheet[to..to + w * 4].copy_from_slice(&one[j * w * 4..(j + 1) * w * 4]);
        }
    }
    save(&args[1], (w * cols) as u32, (h * rows) as u32, &sheet);
}
