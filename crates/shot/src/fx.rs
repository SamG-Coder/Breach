//! Previews of what the renderer can do beyond people and places: `fx out%.png what=room`, and so on.
//! Everything stands in a small scene of its own, so that a picture takes seconds.

use super::*;
use breach_core::mesh::{layer, Builder, Mat, Mesh};
use breach_core::scene::{Light, Model, Window};
use breach_core::sets::Air;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn run(args: &[String]) {
    match arg(args, "what").unwrap_or("room") {
        "room" => room(args),
        other => panic!("nothing called {other} to show"),
    }
}

/// Draws one picture for every view and saves it.
struct Easel {
    r: Renderer,
    tex: wgpu::Texture,
    target: wgpu::TextureView,
    size: (u32, u32),
    warm: u32,
    out: String,
    n: usize,
}

impl Easel {
    fn new(args: &[String], lib: &mut Library, terrain: &Terrain) -> Easel {
        let size = arg(args, "size").map(nums).map_or((960, 540), |v| (v[0] as u32, v[1] as u32));
        let (gpu, tex) = Headless::open(size);
        let target = tex.create_view(&Default::default());
        let r = Renderer::new(gpu, FORMAT, size, quality(args), terrain, &LeafAtlas::paint(64), lib);
        Easel { r, tex, target, size, warm: warm(args), out: args[1].clone(), n: 0 }
    }
    /// Lets the picture settle, then takes it.
    fn snap(&mut self, list: &mut DrawList) {
        list.dt = 1.0 / 60.0;
        list.cut = true;
        for i in 0..self.warm {
            self.r.render(list, &self.target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                self.r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        self.keep();
    }
    fn keep(&mut self) {
        save(&self.out.replace("%", &self.n.to_string()), self.size.0, self.size.1, &read_back(&self.r.gpu, &self.tex));
        self.n += 1;
    }
}

/// `eye=x,y,z look=x,y,z`, several with `;` between them.
fn views(args: &[String], eye: &str, look: &str) -> Vec<View> {
    let p = |s: &str| {
        let n = nums(s);
        v(n[0], n[1], n[2])
    };
    let eyes: Vec<Vec3> = arg(args, "eye").unwrap_or(eye).split(';').map(p).collect();
    let looks: Vec<Vec3> = arg(args, "look").unwrap_or(look).split(';').map(p).collect();
    let fov = num(args, "fov", 0.9);
    eyes.iter().enumerate().map(|(i, e)| View { pos: *e, rot: look_rot(looks[i.min(looks.len() - 1)] - *e, Vec3::Y), fov }).collect()
}

fn num(args: &[String], key: &str, d: f32) -> f32 {
    arg(args, key).map_or(d, |v| v.parse().unwrap())
}

/// Somebody who stands about: `name:x,y,z,yaw;...`.
fn people(args: &[String], who: &str, lib: &mut Library) -> Vec<(cast::Who, rig::Rig, u16, Vec<f32>)> {
    arg(args, "who").unwrap_or(who).split(';').filter(|w| !w.is_empty()).map(|w| {
        let (key, at) = w.split_once(':').expect("who=nell:x,y,z,yaw");
        let who = cast::ALL.iter().find(|c| c.1 == key).expect("no such character").0;
        let b = cast::make(who);
        lib.bodies.push(b.mesh);
        (who, b.rig, lib.bodies.len() as u16 - 1, nums(at))
    }).collect()
}

fn stand(list: &mut DrawList, all: &[(cast::Who, rig::Rig, u16, Vec<f32>)]) {
    for (i, (who, rig, mesh, p)) in all.iter().enumerate() {
        let start = list.joints.len() as u32;
        let pos = v(p[0], p[1], p[2]);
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
            mesh: *mesh,
            joints: (start, list.joints.len() as u32 - start),
            tint: Vec3::ONE,
            spectral: 0.0,
            dissolve: 0.0,
            flash: 0.0,
            glow: Vec3::ONE,
            rim: 0.0,
            aura: Vec4::ZERO,
            center: pos + Vec3::Y * rig.scale,
            radius: 2.5 * rig.scale,
            face: Mood::of(*who).still(),
        });
    }
}

/// The example of docs/LIGHT.md: a room with a row of windows on its left, twelve metres by nine.
/// `hour=10`, `storm=1` for the day when the power is out.
fn room(args: &[String]) {
    let mut lib = Library::default();
    let m = lib.add(Model::simple("room", walls(), 400.0));
    lib.place(m, Inst::new(Vec3::ZERO, 0.0, 1.0));
    let m = lib.add(Model::simple("furniture", furniture(), 400.0));
    lib.place(m, Inst::new(Vec3::ZERO, 0.0, 1.0));
    let m = lib.add(Model { shell: true, ..Model::simple("town", town(), 4000.0) });
    lib.place(m, Inst::new(Vec3::ZERO, 0.0, 1.0));
    let all = people(args, "nell:-2.3,0,-0.4,2.2;dom:1.4,0,-1.9,2.6", &mut lib);
    let mut e = Easel::new(args, &mut lib, &Terrain::flat());
    let air = Air { hour: num(args, "hour", 10.0), storm: num(args, "storm", 0.0), power: num(args, "power", 1.0), time: 20.0 };
    for view in views(args, "4.6,1.62,3.9", "-2.6,1.05,-1.8") {
        let mut list = DrawList { view, env: room_air(&air), time: 20.0, ..Default::default() };
        stand(&mut list, &all);
        if air.power > 0.0 {
            // Tubes in the ceiling: by day they do little.
            list.lights.extend([-3.0, 1.0].map(|x| Light::new(v(x, 2.7, -1.0), 7.0, v(1.0, 0.97, 0.90) * 1.2)));
        }
        e.snap(&mut list);
    }
}

/// How the day looks from inside. The same lines stand in docs/LIGHT.md.
fn room_air(air: &Air) -> Env {
    let sun = v(-0.80, 0.62, 0.34);
    let day = 1.0 - air.storm;
    Env {
        indoor: true,
        ambient: v(0.36, 0.42, 0.47).lerp(v(0.085, 0.105, 0.140), air.storm),
        bounce: v(0.50, 0.44, 0.36).lerp(v(0.055, 0.062, 0.075), air.storm),
        windows: [
            Window::new(v(-6.0, 1.70, 0.0), Vec3::X, 8.4, 1.75, v(0.90, 0.98, 1.04).lerp(v(0.20, 0.25, 0.32), air.storm) * 3.2).panes(5),
            Window::default(),
            Window::default(),
            Window::default(),
        ],
        sun,
        key: sun,
        key_color: v(1.00, 0.88, 0.70) * 7.0 * day,
        sky: 1.0,
        clouds: 0.5 + 0.5 * air.storm,
        fog_density: 0.0060,
        fog_falloff: 0.0,
        fog_color: v(0.98, 1.08, 1.14).lerp(v(0.24, 0.29, 0.36), air.storm),
        shafts: 0.0,
        dust: 0.0,
        ..Env::default()
    }
}

fn paint(c: u32, rough: f32) -> Mat {
    Mat::hex(c, layer::NONE, rough)
}

fn walls() -> Mesh {
    let mut b = Builder::new();
    let (w, d, h) = (6.0, 4.5, 2.85);
    // Carpet in squares, and a strip of polished boards along the windows.
    for i in 0..12 {
        for j in 0..9 {
            let k = if (i + j) % 2 == 0 { 0x8d9196 } else { 0x858a90 };
            let (x, z) = (-w + i as f32 + 0.5, -d + j as f32 + 0.5);
            let polished = i < 3;
            b.with(if polished { Mat::hex(0xcfa877, layer::PLANK, 0.26).tint(1.9) } else { Mat::hex(k, layer::CLOTH, 0.95).tint(1.9) });
            b.cube(v(x, -0.05, z), v(0.5, 0.05, 0.5), 0.0);
        }
    }
    b.with(paint(0xf2efe6, 0.9));
    b.cube(v(0.0, h + 0.1, 0.0), v(w + 0.2, 0.1, d + 0.2), 0.0);
    b.with(paint(0xcfd8d6, 0.9));
    for x in -5..=5 {
        b.cube(v(x as f32, h - 0.004, 0.0), v(0.012, 0.005, d), 0.0);
    }
    for z in -4..=4 {
        b.cube(v(0.0, h - 0.004, z as f32), v(w, 0.005, 0.012), 0.0);
    }
    let teal = paint(0x8fb0ad, 0.9);
    let cream = paint(0xe9e2d2, 0.9);
    b.with(cream);
    b.cube(v(w + 0.1, h * 0.5, 0.0), v(0.1, h * 0.5, d + 0.2), 0.0);
    b.with(teal);
    b.cube(v(0.0, h * 0.5, -d - 0.1), v(w + 0.2, h * 0.5, 0.1), 0.0);
    b.with(cream);
    b.cube(v(0.0, h * 0.5, d + 0.1), v(w + 0.2, h * 0.5, 0.1), 0.0);
    // The wall with the windows: a sill, a lintel, two ends and four bars.
    b.cube(v(-w - 0.1, 0.41, 0.0), v(0.1, 0.41, d + 0.2), 0.0);
    b.cube(v(-w - 0.1, 2.72, 0.0), v(0.1, 0.14, d + 0.2), 0.0);
    for s in [-1.0, 1.0] {
        b.cube(v(-w - 0.1, h * 0.5, s * (d - 0.10)), v(0.1, h * 0.5, 0.22), 0.0);
    }
    b.with(paint(0xf6f4ee, 0.5));
    b.cube(v(-w + 0.10, 0.83, 0.0), v(0.22, 0.02, d), 0.008);
    for i in 0..=5 {
        b.cube(v(-w - 0.06, 1.70, -4.2 + i as f32 * 1.68), v(0.05, 0.90, 0.045), 0.006);
    }
    b.cube(v(-w - 0.06, 2.16, 0.0), v(0.04, 0.022, d - 0.2), 0.004);
    // Skirting, and a door.
    b.with(paint(0x6d7f80, 0.7));
    b.cube(v(0.0, 0.05, -d + 0.012), v(w, 0.05, 0.012), 0.004);
    b.cube(v(w - 0.012, 0.05, 0.0), v(0.012, 0.05, d), 0.004);
    b.with(paint(0x5f7c7e, 0.6));
    b.cube(v(4.2, 1.05, -d + 0.03), v(0.46, 1.05, 0.03), 0.008);
    b.with(paint(0xe9e2d2, 0.6));
    for s in [-1.0, 1.0] {
        b.cube(v(4.2 + s * 0.50, 1.07, -d + 0.03), v(0.04, 1.07, 0.045), 0.006);
    }
    b.cube(v(4.2, 2.16, -d + 0.03), v(0.54, 0.04, 0.045), 0.006);
    b.with(Mat::metal(0xc8ccd0, 0.3));
    b.cube(v(3.84, 1.02, -d + 0.09), v(0.06, 0.012, 0.03), 0.006);
    b.finish()
}

fn furniture() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(9);
    for (n, (x, z, turn)) in [(-3.0f32, -2.2f32, 0.0f32), (-3.0, 1.2, 0.0), (0.7, -2.8, 0.0), (0.7, 0.6, 0.0)].into_iter().enumerate() {
        b.at(v(x, 0.0, z), Quat::from_rotation_y(turn));
        b.with(Mat::hex(0xd8b98f, layer::NONE, 0.32));
        b.cube(v(0.0, 0.73, 0.0), v(0.85, 0.018, 0.40), 0.008);
        b.with(Mat::metal(0x9aa2a6, 0.4));
        for s in [-1.0, 1.0] {
            b.cube(v(s * 0.78, 0.36, 0.30), v(0.022, 0.355, 0.022), 0.004);
            b.cube(v(s * 0.78, 0.36, -0.30), v(0.022, 0.355, 0.022), 0.004);
        }
        b.with(paint(0x7f9a99, 0.9));
        b.cube(v(0.0, 0.95, -0.41), v(0.85, 0.24, 0.018), 0.008);
        // A screen, a keyboard, a pile of folders, a mug.
        b.with(paint(0x2a2f36, 0.35));
        b.cube(v(0.0, 1.10, -0.22), v(0.29, 0.18, 0.014), 0.008);
        b.cube(v(0.0, 0.84, -0.24), v(0.025, 0.10, 0.012), 0.0);
        b.cube(v(0.0, 0.752, -0.22), v(0.12, 0.006, 0.08), 0.003);
        b.with(Mat::glow(0x9fd0d8, 0.55));
        b.quad(v(-0.27, 0.94, -0.204), v(0.27, 0.94, -0.204), v(0.27, 1.26, -0.204), v(-0.27, 1.26, -0.204));
        b.with(paint(0xe4e0d6, 0.6));
        b.cube(v(0.0, 0.757, 0.06), v(0.20, 0.008, 0.07), 0.004);
        for k in 0..4 + n {
            b.at(v(-0.60 + r.s() * 0.01, 0.762 + k as f32 * 0.024, 0.02 + r.s() * 0.02), Quat::from_rotation_y(r.s() * 0.09));
            b.with(paint([0xe0bd7c, 0xe8cd95, 0xd9ad66][k % 3], 0.9));
            b.cube(Vec3::ZERO, v(0.12, 0.010, 0.16), 0.002);
            b.pop();
        }
        b.with(paint([0xff4b2e, 0xf4ede0, 0x4c8f95, 0xffb648][n], 0.4));
        b.at(v(0.48, 0.748, 0.10), Quat::IDENTITY);
        b.lathe(&[(0.036, 0.0), (0.040, 0.02), (0.040, 0.095), (0.034, 0.095), (0.034, 0.015), (0.0, 0.015)], 18, true);
        b.pop();
        // The chair.
        b.at(v(0.05, 0.0, 0.62), Quat::from_rotation_y(0.2 - 0.3 * n as f32));
        b.with(paint(0x4d6468, 0.9));
        b.cube(v(0.0, 0.46, 0.0), v(0.23, 0.035, 0.22), 0.02);
        b.cube(v(0.0, 0.80, 0.21), v(0.21, 0.21, 0.028), 0.02);
        b.with(Mat::metal(0x5a6266, 0.4));
        b.cylinder(v(0.0, 0.07, 0.0), v(0.0, 0.44, 0.0), 0.024, 0.024, 10, false);
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU;
            b.beam(v(0.0, 0.08, 0.0), v(a.cos() * 0.27, 0.045, a.sin() * 0.27), 0.03, 0.02, Vec3::Y, 0.004);
        }
        b.pop();
        b.pop();
    }
    // Shelves on the right with a wall of folders.
    b.at(v(5.72, 0.0, -1.2), Quat::from_rotation_y(-PI * 0.5));
    b.with(paint(0xaebcbb, 0.7));
    for x in [-1.6, 0.0, 1.6] {
        b.cube(v(x, 0.95, 0.0), v(0.02, 0.95, 0.17), 0.004);
    }
    for k in 0..5 {
        b.cube(v(0.0, 0.03 + k as f32 * 0.46, 0.0), v(1.62, 0.018, 0.17), 0.004);
    }
    for k in 0..4 {
        let mut x = -1.55f32;
        while x < 1.5 {
            let w = r.range(0.018, 0.045);
            let h = r.range(0.29, 0.37);
            if (x.abs() > 0.05 || x > 0.05) && r.f() > 0.08 {
                b.with(paint(*r.pick(&[0xe0bd7c, 0xe8cd95, 0xd9ad66, 0xf0e2c4, 0x6f9596, 0xc6cfce]), 0.9));
                b.cube(v(x + w, 0.05 + k as f32 * 0.46 + h * 0.5, 0.01), v(w * 0.92, h * 0.5, 0.13), 0.003);
            }
            x += w * 2.0 + 0.003;
        }
    }
    b.pop();
    // Something green by the window.
    b.at(v(-5.3, 0.0, 3.3), Quat::IDENTITY);
    b.with(paint(0xc9653f, 0.8));
    b.lathe(&[(0.15, 0.0), (0.21, 0.36), (0.23, 0.36), (0.23, 0.42), (0.19, 0.42), (0.18, 0.34), (0.0, 0.34)], 24, true);
    b.with(paint(0x4f8a55, 0.8));
    for k in 0..15 {
        let a = k as f32 * 2.4;
        let up = 0.55 + 0.4 * r.f();
        let d = v(a.cos() * 0.5, up, a.sin() * 0.5);
        b.with(paint(*r.pick(&[0x4f8a55, 0x6ba566, 0x3f7650]), 0.8));
        b.tuft(v(0.0, 0.34, 0.0), d, v(a.cos(), 0.4, a.sin()), r.range(0.55, 0.95), 0.055, 0.34);
    }
    b.pop();
    // The one warm thing: a lamp nobody ever turns off.
    b.at(v(1.36, 0.748, 0.42), Quat::IDENTITY);
    b.with(Mat::metal(0xc79a4b, 0.38));
    b.lathe(&[(0.0, 0.0), (0.07, 0.0), (0.07, 0.012), (0.008, 0.02), (0.008, 0.30), (0.0, 0.30)], 18, true);
    b.with(Mat::glow(0xffc46b, 1.6));
    b.lathe(&[(0.10, 0.22), (0.055, 0.36), (0.0, 0.36)], 24, true);
    b.pop();
    b.finish()
}

/// What stands outside: pale blocks in the haze.
fn town() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(5);
    for k in 0..90 {
        let far = r.range(55.0, 420.0);
        let a = r.range(-1.25, 1.25);
        let h = r.range(8.0, 34.0) - 30.0 + far * 0.05;
        let w = r.range(7.0, 18.0);
        b.with(paint(*r.pick(&[0xd8dcd8, 0xb9c4c8, 0xe6ddcd, 0x9fb0b8]), 0.9));
        b.at(v(-a.cos() * far, 0.0, a.sin() * far), Quat::from_rotation_y(r.range(0.0, 3.0)));
        b.cube(v(0.0, h - 60.0, 0.0), v(w, 60.0, w * r.range(0.6, 1.2)), 0.0);
        if k % 3 == 0 {
            b.cube(v(0.0, h + 1.5, 0.0), v(w * 0.3, 1.5, w * 0.3), 0.0);
        }
        b.pop();
    }
    b.finish()
}
