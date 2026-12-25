//! Previews of what the renderer can do beyond people and places, on a small stage of its own: a
//! meadow that ends at a sea in the east, an avenue of lamps, a splinter of another sky, and a room.
//!
//! `fx out%.png what=sky+lamps+body fast=1`; the `%` becomes the name of the scene and a number.
//! Scenes: `room sky dawn body paper stamp impact memory rub fold lamps crowd ring edge shard reshape cost`.
//! `hour=12,18.6,23` and `k=0.3,0.6,1` give one picture for each number; `sky.hour=12` is for that scene
//! alone. With `SHADERS=some/folder` the shaders come from there, and nothing has to be built.

use super::*;
use breach_core::mesh::{layer, Builder, Mat, Mesh};
use breach_core::scene::{mark, shape, Breach, Fold, Light, Mark, Model, Rub, Shape, ShapeMesh, Wick, Window, AMBER, CYAN, STAMP_RED};
use breach_core::sets::Air;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn num(args: &[String], key: &str, d: f32) -> f32 {
    arg(args, key).map_or(d, |v| v.parse().unwrap())
}
fn many(args: &[String], key: &str, d: &[f32]) -> Vec<f32> {
    arg(args, key).map_or(d.to_vec(), nums)
}

/// Where the room stands, out of sight of everything else.
const ROOM: Vec3 = Vec3::new(-8000.0, 0.0, -3000.0);
/// Where people stand on the meadow.
const LAWN: Vec3 = Vec3::new(180.0, 0.0, -150.0);
const COAST: f32 = 596.0;

struct Somebody {
    who: cast::Who,
    rig: rig::Rig,
    mesh: u16,
}

struct Easel {
    r: Renderer,
    tex: wgpu::Texture,
    target: wgpu::TextureView,
    size: (u32, u32),
    warm: u32,
    out: String,
    n: usize,
    scene: String,
    land: Terrain,
    all: Vec<Somebody>,
}

pub fn run(args: &[String]) {
    // All of what is wrong at once, before anything slow happens.
    let bad = breach_render::faults();
    if !bad.is_empty() {
        println!("{bad}");
        std::process::exit(1);
    }
    let mut e = Easel::new(args);
    for what in arg(args, "what").unwrap_or("room").split('+') {
        (e.scene, e.n) = (what.to_string(), 0);
        // What is said to this scene comes before what is said to all.
        let own: Vec<String> = args.iter().filter_map(|a| a.strip_prefix(what)?.strip_prefix('.').map(String::from)).chain(args.iter().cloned()).collect();
        let args = &own;
        let t0 = std::time::Instant::now();
        match what {
            "room" => e.room(args),
            "sky" => e.sky(args),
            "dawn" => e.dawn(args),
            "body" => e.body(args),
            "paper" => e.paper(args),
            "stamp" => e.stamp(args),
            "impact" => e.impact(args),
            "memory" => e.memory(args),
            "rub" => e.rub(args),
            "fold" => e.fold(args),
            "lamps" => e.lamps(args),
            "crowd" => e.crowd(args),
            "ring" => e.ring(args),
            "cost" => e.cost(args),
            "edge" => e.edge(args),
            "shard" => e.shard(args),
            "reshape" => e.reshape(args),
            other => panic!("nothing called {other} to show"),
        }
        println!("{what:8} {:?}", t0.elapsed());
    }
}

/// A meadow with a path, low hills in the west, and the end of the land in the east.
fn meadow() -> Terrain {
    let mut t = Terrain::flat();
    let at = |i: usize, n: usize| (i as f32 / n as f32 - 0.5) * WORLD;
    for j in 0..GRID {
        for i in 0..GRID {
            let (x, z) = (at(i, GRID), at(j, GRID));
            let far = smoothstep(120.0, 900.0, Vec2::new(x - 250.0, z).length());
            let hills = (0.5 + fbm2(x / 190.0, z / 190.0, 4, 0.5, 7)).max(0.0) * 90.0 * far * smoothstep(500.0, 250.0, x);
            let shore = smoothstep(COAST - 3.0, COAST + 5.0, x + fbm2(z / 23.0, 3.0, 3, 0.5, 2) * 9.0);
            t.h[j * GRID + i] = lerp(3.0 + 0.5 * fbm2(x / 40.0, z / 40.0, 3, 0.5, 3) + hills, -14.0, shore);
        }
    }
    for j in 0..BIOME {
        for i in 0..BIOME {
            let (x, z) = (at(i, BIOME), at(j, BIOME));
            let road = smoothstep(6.5, 4.5, (z - avenue(x).z).abs()) * smoothstep(80.0, 95.0, x);
            // Where people stand, and round the splinters, the grass is short.
            let lawn = smoothstep(9.0, 6.0, (x - LAWN.x).hypot(z - LAWN.z)).max(smoothstep(16.0, 8.0, (x - 214.0).hypot(z + 232.0)));
            t.biome[j * BIOME + i] = [unorm8(road), 0, unorm8(smoothstep(COAST - 10.0, COAST, x)), unorm8((1.0 - road) * (1.0 - 0.80 * lawn) * smoothstep(COAST - 6.0, COAST - 14.0, x))];
        }
    }
    t
}

/// The middle of the avenue at `x`.
fn avenue(x: f32) -> Vec3 {
    v(x, 0.0, lerp(40.0, 110.0, (x - 95.0) / 465.0))
}

impl Easel {
    fn new(args: &[String]) -> Easel {
        let mut lib = Library::default();
        let land = meadow();
        for m in [walls(), furniture()] {
            let m = lib.add(Model::simple("room", m, 400.0));
            lib.place(m, Inst::new(ROOM, 0.0, 1.0));
        }
        let m = lib.add(Model { shell: true, ..Model::simple("town", town(), 4000.0) });
        lib.place(m, Inst::new(ROOM, 0.0, 1.0));
        let post = lib.add(Model::simple("post", lamp_post(), 700.0));
        let house = lib.add(Model::simple("house", house(), 900.0));
        let shard = lib.add(Model::simple("shard", splinter(3), 900.0));
        for i in 0..90 {
            let x = 95.0 + (i / 2) as f32 * 10.4;
            let p = avenue(x) + Vec3::Z * if i % 2 == 0 { -5.2 } else { 5.2 };
            lib.place(post, Inst::new(p + Vec3::Y * land.height(p.x, p.z), 0.0, 1.0));
        }
        for i in 0..26 {
            let p = v(-160.0 + hash01(i, 0, 1) * 170.0, 0.0, -70.0 + hash01(i, 0, 2) * 190.0);
            lib.place(house, Inst::new(p + Vec3::Y * land.height(p.x, p.z), hash01(i, 0, 3) * TAU, 0.8 + 0.5 * hash01(i, 0, 4)));
        }
        for (x, z, yaw, s) in [(214.0, -236.0, 0.4, 1.0), (196.0, -252.0, 2.0, 0.55), (236.0, -262.0, 4.0, 0.8)] {
            lib.place(shard, Inst::new(v(x, land.height(x, z) - 0.6, z), yaw, s));
        }
        let mut all = vec![];
        for key in arg(args, "cast").unwrap_or("nell,dom,hal").split(',') {
            let who = cast::ALL.iter().find(|c| c.1 == key).expect("no such character").0;
            let b = cast::make(who);
            let mut mesh = b.mesh;
            mesh.sketch = breach_core::mesh::SKETCH.map(|c| mesh.sketched(c));
            lib.bodies.push(mesh);
            all.push(Somebody { who, rig: b.rig, mesh: lib.bodies.len() as u16 - 1 });
        }
        let size = arg(args, "size").map(nums).map_or((960, 540), |v| (v[0] as u32, v[1] as u32));
        let (gpu, tex) = Headless::open(size);
        let target = tex.create_view(&Default::default());
        let t0 = std::time::Instant::now();
        let r = Renderer::new(gpu, FORMAT, size, if arg(args, "low").is_some() { Quality::LOW } else { quality(args) }, &land, &LeafAtlas::paint(64), &mut lib);
        println!("setup    {:?}", t0.elapsed());
        Easel { r, tex, target, size, warm: warm(args), out: args[1].clone(), n: 0, scene: String::new(), land, all }
    }

    fn draw(&mut self, list: &mut DrawList, frames: u32) {
        list.dt = 1.0 / 60.0;
        for i in 0..frames {
            self.r.render(list, &self.target);
            list.cut = false;
            list.time += list.dt;
            if i % 8 == 7 {
                self.r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
    }
    /// Lets the picture settle, then takes it.
    fn snap(&mut self, list: &mut DrawList) {
        list.cut = true;
        self.draw(list, self.warm);
        self.keep();
    }
    fn keep(&mut self) {
        save(&self.out.replace("%", &format!("{}{}", self.scene, self.n)), self.size.0, self.size.1, &read_back(&self.r.gpu, &self.tex));
        self.n += 1;
    }
    fn ground(&self, p: Vec3) -> Vec3 {
        p + Vec3::Y * self.land.height(p.x, p.z)
    }

    /// Somebody who stands about: number in the cast, place, which way, and how he looks.
    fn stand(&self, list: &mut DrawList, i: usize, pos: Vec3, yaw: f32, look: Actor) {
        let Somebody { who, rig, mesh } = &self.all[i % self.all.len()];
        let start = list.joints.len() as u32;
        let m = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), Quat::from_rotation_y(yaw), pos);
        let s = rig.solve(&anim::bearing(rig, anim::Manner::of(*who), 4.0 + i as f32));
        rig.joints(&s, &m, &mut list.joints);
        let mut strings = Strings::default();
        strings.reset(rig, &s, &m);
        for _ in 0..60 {
            strings.step(rig, &s, &m, Vec3::ZERO, 1.0 / 60.0);
        }
        strings.joints(rig, &s, &m, &mut list.joints);
        list.actors.push(Actor {
            key: list.actors.len() as u32 + 1,
            mesh: *mesh,
            joints: (start, list.joints.len() as u32 - start),
            center: pos + Vec3::Y * rig.scale,
            radius: 2.5 * rig.scale,
            face: Mood::of(*who).still(),
            ..look
        });
    }

    fn outside(&self, args: &[String], hour: f32, eye: &str, look: &str) -> Vec<DrawList> {
        let sun = sun_at(hour);
        let env = Env {
            sun,
            moon: v(-sun.x, (-sun.y).max(0.25), 0.55).normalize(),
            clouds: num(args, "clouds", 0.45),
            dark: num(args, "dark", 0.0),
            breach: Breach { strength: num(args, "breach", 1.0), opening: num(args, "open", 0.36), pulse: num(args, "pulse", 0.0), abroad: false },
            calm: num(args, "calm", 0.0) > 0.5,
            ..Env::default()
        };
        views(args, eye, look).into_iter().map(|view| DrawList { view, env, time: num(args, "time", 20.0), ..Default::default() }).collect()
    }

    // ---- One scene after another

    /// The example of docs/LIGHT.md: a room with a row of windows on its left, twelve metres by nine.
    /// `storm=1` for the day when the power is out.
    fn room(&mut self, args: &[String]) {
        let air = Air { hour: 10.0, storm: num(args, "storm", 0.0), power: num(args, "power", 1.0), time: 20.0 };
        for mut view in views(args, "4.6,1.62,3.9;-1.2,1.5,4.1", "-2.6,1.05,-1.8;-4.6,0.7,-2.6") {
            view.pos += ROOM;
            let mut list = DrawList { view, env: room_air(&air), time: 20.0, ..Default::default() };
            self.stand(&mut list, 0, ROOM + v(-2.3, 0.0, -0.4), 2.2, Actor::default());
            self.stand(&mut list, 1, ROOM + v(1.4, 0.0, -1.9), 2.6, Actor::default());
            if air.power > 0.0 {
                // Tubes in the ceiling: by day they do little.
                list.lights.extend([-3.0, 1.0].map(|x| Light::new(ROOM + v(x, 2.7, -1.0), 7.0, v(1.0, 0.97, 0.90) * 1.2)));
            }
            self.snap(&mut list);
        }
    }

    /// The crack over the east.
    fn sky(&mut self, args: &[String]) {
        for h in many(args, "hour", &[12.0, 18.7, 23.0]) {
            for mut l in self.outside(args, h, "330,5.4,96", "430,42,106") {
                self.snap(&mut l);
            }
        }
    }

    /// Seventy seconds from ink to gold, over the sea.
    fn dawn(&mut self, args: &[String]) {
        for h in many(args, "hour", &[4.6, 5.2, 5.7, 6.05, 6.4, 7.0]) {
            for mut l in self.outside(args, h, "560,6.2,112", "660,18,116") {
                self.snap(&mut l);
            }
        }
    }

    /// Cracks of light, `k=0.25,0.6,1` from left to right; `red=1` for a broken clause.
    fn body(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        let color = if num(args, "red", 0.0) > 0.5 { STAMP_RED } else { CYAN };
        for h in many(args, "hour", &[10.0]) {
            for mut l in self.outside(args, h, "180,4.7,-146.0", "180,3.95,-150") {
                for (i, k) in many(args, "k", &[0.25, 0.6, 1.0]).into_iter().enumerate() {
                    self.stand(&mut l, num(args, "of", i as f32) as usize, at + v((i as f32 - 1.0) * 1.35, 0.0, 0.0), PI, Actor { cracks: color.extend(k), ..Default::default() });
                }
                self.snap(&mut l);
            }
        }
    }

    fn paper(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        for h in many(args, "hour", &[10.0, 17.6]) {
            for mut l in self.outside(args, h, "180,4.7,-146.0", "180,3.95,-150") {
                for i in 0..3 {
                    self.stand(&mut l, i, at + v((i as f32 - 1.0) * 1.35, 0.0, 0.0), PI + 0.3, Actor { paper: 1.0, tint: Vec3::splat(1.6), ..Default::default() });
                }
                self.snap(&mut l);
            }
        }
    }

    /// `k` is how far the mark is: below 0 the stamp is still in the air.
    fn stamp(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        for h in many(args, "hour", &[10.0]) {
            for k in many(args, "k", &[-0.4, 0.02, 0.4]) {
                for mut l in self.outside(args, h, "180,8.6,-138.5", "180,3.2,-151") {
                    self.stand(&mut l, 1, at + v(-6.4, 0.0, 1.0), PI, Actor::default());
                    if k < 0.0 {
                        let mut s = Shape::new(shape::STAMP, at - Vec3::Y * k * 14.0, 5.0, STAMP_RED);
                        s.rot = Quat::from_rotation_x(-PI * 0.5).into();
                        l.shapes.push((ShapeMesh::Plate, s));
                    } else {
                        l.marks.push(Mark { pos: at.into(), radius: 5.0, kind: mark::STAMP, progress: k, color: STAMP_RED.into(), strength: 1.0, ..Default::default() });
                    }
                    self.snap(&mut l);
                }
            }
        }
    }

    /// Two people and a blow between them, `k` being what `Env::impact` wants for its last number.
    fn impact(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        for h in many(args, "hour", &[10.0]) {
            for k in many(args, "k", &[0.0, 1.0, 2.0, 5.05, 5.4, 5.85]) {
                for mut l in self.outside(args, h, "181.3,4.8,-146.3", "180,4.05,-150") {
                    self.stand(&mut l, 0, at + v(-0.75, 0.0, 0.6), PI * 1.3, Actor::default());
                    self.stand(&mut l, 1, at + v(0.75, 0.0, -0.6), PI * 0.3, Actor { cracks: CYAN.extend(if k > 4.0 { 1.0 } else { 0.0 }), ..Default::default() });
                    l.env.impact = (at + v(0.45, 1.25, -0.25)).extend(k);
                    l.env.impact_color = if k > 4.0 { STAMP_RED } else { v(4.0, 2.6, 1.2) };
                    self.snap(&mut l);
                }
            }
        }
    }

    fn memory(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        for k in many(args, "k", &[0.6, 1.0]) {
            for mut l in self.outside(args, 10.0, "181.3,4.8,-146.3", "180,4.05,-150") {
                self.stand(&mut l, 0, at + v(-0.75, 0.0, 0.6), PI * 1.3, Actor::default());
                self.stand(&mut l, 1, at + v(0.75, 0.0, -0.6), PI * 0.3, Actor::default());
                l.env.memory = k;
                self.snap(&mut l);
            }
        }
    }

    /// The eraser at work, `k` being how far it has got.
    fn rub(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        for k in many(args, "k", &[0.35, 0.8, 1.0]) {
            for mut l in self.outside(args, 10.0, "181.3,4.8,-146.3", "180,4.05,-150") {
                self.stand(&mut l, 0, at + v(-0.75, 0.0, 0.6), PI * 1.3, Actor::default());
                self.stand(&mut l, 1, at + v(0.75, 0.0, -0.6), PI * 0.3, Actor::default());
                for i in 0..6 {
                    let (a, y) = (saturate(k * 6.0 - i as f32), 0.10 + 0.15 * i as f32);
                    let (x0, x1) = if i % 2 == 0 { (0.30, 0.88) } else { (0.88, 0.30) };
                    l.env.rubs[i] = Rub { from: Vec2::new(x0, y), to: Vec2::new(lerp(x0, x1, a), y + 0.10 * a), width: if a > 0.0 { 0.24 } else { 0.0 }, press: saturate(1.4 * k - 0.12 * i as f32) };
                }
                self.snap(&mut l);
            }
        }
    }

    /// The land west of the avenue tips up, `k` being the angle of the first of three pieces in degrees.
    fn fold(&mut self, args: &[String]) {
        for h in many(args, "hour", &[23.9]) {
            for k in many(args, "k", &[35.0, 100.0]) {
                for mut l in self.outside(args, h, "150,16,52", "-40,14,24") {
                    let y = self.land.height(80.0, 30.0);
                    for i in 0..3 {
                        let angle = (k - 45.0 * i as f32).clamp(0.0, 96.0).to_radians();
                        l.env.folds[2 - i] = Fold { hinge: v(90.0 - 130.0 * (2 - i) as f32, y, 0.0), out: Vec3::NEG_X, width: 900.0, depth: 130.0, angle };
                    }
                    self.wicks(&mut l, |_| 1.0, 0.0);
                    self.snap(&mut l);
                }
            }
        }
    }

    fn wicks(&self, l: &mut DrawList, burns: impl Fn(usize) -> f32, edge: f32) {
        for i in 0..90 {
            let p = self.ground(avenue(95.0 + (i / 2) as f32 * 10.4) + Vec3::Z * if i % 2 == 0 { -5.2 } else { 5.2 });
            l.wicks.push(Wick { burn: burns(i), edge, size: 0.11, ..Wick::new(p + Vec3::Y * 3.62, 11.0, AMBER * 34.0) });
        }
    }

    /// The avenue, lit from the near end up to the `k`th part of it.
    fn lamps(&mut self, args: &[String]) {
        for h in many(args, "hour", &[23.0]) {
            for k in many(args, "k", &[0.5, 1.0]) {
                for mut l in self.outside(args, h, "88,5.2,39", "300,3.2,71") {
                    self.wicks(&mut l, |i| saturate((k * 90.0 - i as f32) / 3.0), 0.0);
                    let at = self.ground(avenue(101.0));
                    self.stand(&mut l, 1, at, -PI * 0.5, Actor::default());
                    self.snap(&mut l);
                }
            }
        }
    }

    /// Two hundred lanterns in the dark.
    fn crowd(&mut self, args: &[String]) {
        for h in many(args, "hour", &[23.0]) {
            for mut l in self.outside(args, h, "128,6.4,45", "170,3.6,51") {
                l.env.dark = num(args, "dark", 1.0);
                for i in 0..num(args, "n", 200.0) as i32 {
                    let (x, side) = (134.0 + 190.0 * hash01(i, 0, 5).powi(2), if i % 2 == 0 { -1.0 } else { 1.0 });
                    let p = self.ground(avenue(x) + Vec3::Z * side * (2.4 + 3.0 * hash01(i, 0, 6)));
                    if i < 14 {
                        self.stand(&mut l, i as usize, p, if side > 0.0 { 0.0 } else { PI }, Actor::default());
                    }
                    l.wicks.push(Wick { size: 0.05, ..Wick::new(p + v(0.0, 1.05 + 0.25 * hash01(i, 0, 7), -0.4 * side), 4.2, AMBER * 5.0) });
                }
                self.stand(&mut l, 2, self.ground(avenue(141.0)), PI * 0.5, Actor::default());
                self.snap(&mut l);
            }
        }
    }

    /// Friday: `n=60` lanterns in a ring of ten metres round the Lamplighter, and the eight lamps of World's
    /// End burning as well. Nobody may lose his colours, his ink or his dark side.
    fn ring(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        for dark in many(args, "dark", &[1.0, 0.0]) {
            for mut l in self.outside(args, num(args, "hour", 23.0), "180,8.4,-133.2;172.6,4.7,-147.2", "180,4.0,-151;171.2,4.0,-153") {
                l.env.dark = dark;
                let n = num(args, "n", 60.0) as i32;
                for i in 0..n {
                    let a = (i as f32 + 0.5 * hash01(i, 0, 8)) / n as f32 * TAU;
                    let out = v(a.sin(), 0.0, a.cos());
                    let p = self.ground(LAWN + out * (9.4 + 1.6 * hash01(i, 0, 9)));
                    if i % 4 == 0 {
                        self.stand(&mut l, i as usize / 4, p, a, Actor::default());
                    }
                    l.wicks.push(Wick { size: 0.05, ..Wick::new(p + v(0.0, 1.15 + 0.2 * hash01(i, 0, 7), 0.0) - out * 0.42, 4.2, AMBER * 5.0) });
                }
                for i in 0..8 {
                    let a = (i as f32 + 0.5) / 8.0 * TAU;
                    l.wicks.push(Wick::new(self.ground(LAWN + v(a.sin(), 0.0, a.cos()) * 12.5) + Vec3::Y * 3.6, 11.0, AMBER * 34.0));
                }
                self.stand(&mut l, 2, at, PI, Actor::default());
                self.snap(&mut l);
            }
        }
    }

    /// What everything costs, in milliseconds a picture and compared to a plain one. On a software driver
    /// only the proportions mean anything.
    fn cost(&mut self, args: &[String]) {
        let frames = num(args, "n", 12.0) as u32;
        let mut time = |e: &mut Easel, l: &mut DrawList| {
            l.cut = true;
            e.draw(l, 3);
            let t0 = std::time::Instant::now();
            e.draw(l, frames);
            e.r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            t0.elapsed().as_secs_f32() * 1000.0 / frames as f32
        };
        let east = |e: &Easel, hour: f32| e.outside(args, hour, "330,5.4,96", "430,42,106").remove(0);
        let folk = |e: &Easel| {
            let mut l = e.outside(args, 23.0, "181.3,4.8,-146.3", "180,4.05,-150").remove(0);
            for x in [-0.75, 0.75] {
                e.stand(&mut l, 0, e.ground(LAWN + Vec3::X * x), PI, Actor::default());
            }
            l
        };
        let mut say = |what: &str, a: f32, b: f32| println!("{what:44} {a:7.1} ms, without {b:7.1}, more by {:5.1} %", (a / b - 1.0) * 100.0);
        let mut l = east(self, 23.0);
        let a = time(self, &mut l);
        l.env.breach.strength = 0.0;
        say("the crack, looking straight at it", a, time(self, &mut l));
        let mut l = east(self, 5.8);
        let a = time(self, &mut l);
        l.env.clouds = 0.96;
        let b = time(self, &mut l);
        say("sunrise and its banks, against an overcast one", a, b);
        let mut l = folk(self);
        let b = time(self, &mut l);
        l.actors.iter_mut().for_each(|a| a.cracks = CYAN.extend(1.0));
        say("two cracked bodies, four metres away", time(self, &mut l), b);
        l.actors.iter_mut().for_each(|a| (a.cracks, a.paper) = (Vec4::ZERO, 1.0));
        say("two paper bodies, four metres away", time(self, &mut l), b);
        l.actors.iter_mut().for_each(|a| a.paper = 0.0);
        for (what, k) in [("a heavy blow", 1.0), ("a broken word", 5.4)] {
            l.env.impact = (self.ground(LAWN) + Vec3::Y * 1.2).extend(k);
            say(what, time(self, &mut l), b);
        }
        l.env.impact = Vec4::ZERO;
        l.env.memory = 1.0;
        say("a memory", time(self, &mut l), b);
        l.env.memory = 0.0;
        l.env.rubs = [Rub { from: Vec2::new(0.1, 0.5), to: Vec2::new(0.9, 0.5), width: 0.3, press: 1.0 }; breach_core::scene::RUBS];
        say("eight strokes of the eraser", time(self, &mut l), b);
        l.env.rubs = Default::default();
        l.marks.push(Mark { pos: self.ground(LAWN).into(), radius: 5.0, kind: mark::STAMP, progress: 0.4, color: STAMP_RED.into(), strength: 1.0, ..Default::default() });
        say("the stamp on the ground", time(self, &mut l), b);
        let mut l = self.outside(args, 23.0, "88,5.2,39", "300,3.2,71").remove(0);
        let b = time(self, &mut l);
        self.wicks(&mut l, |_| 1.0, 0.0);
        say("ninety lamps down the avenue", time(self, &mut l), b);
        for i in 0..200 {
            let p = self.ground(avenue(100.0 + 220.0 * hash01(i, 0, 5)) + Vec3::Z * 5.0 * (hash01(i, 0, 6) - 0.5));
            l.wicks.push(Wick { size: 0.05, ..Wick::new(p + Vec3::Y * 1.2, 4.2, AMBER * 5.0) });
        }
        say("and two hundred lanterns", time(self, &mut l), b);
        let mut l = self.outside(args, 23.9, "150,16,52", "-40,14,24").remove(0);
        let b = time(self, &mut l);
        l.env.folds[0] = Fold { hinge: v(-40.0, 3.0, 0.0), out: Vec3::NEG_X, width: 900.0, depth: 130.0, angle: 0.9 };
        say("a piece of the land on its way out", time(self, &mut l), b);
        let mut l = DrawList { view: views(args, "4.6,1.62,3.9", "-2.6,1.05,-1.8").remove(0), env: room_air(&Air::default()), time: 20.0, ..Default::default() };
        l.view.pos += ROOM;
        let a = time(self, &mut l);
        l.env.windows = Default::default();
        say("a room with one window", a, time(self, &mut l));
    }

    /// Where the light of a lamp ends, and one can see it.
    fn edge(&mut self, args: &[String]) {
        for h in many(args, "hour", &[20.6]) {
            for mut l in self.outside(args, h, "150,7.4,56", "156.8,3.2,44.6") {
                self.wicks(&mut l, |_| 1.0, num(args, "edge", 5.2));
                self.stand(&mut l, 1, self.ground(avenue(157.4) - Vec3::Z * 1.4), -PI * 0.4, Actor::default());
                self.snap(&mut l);
            }
        }
    }

    fn shard(&mut self, args: &[String]) {
        for h in many(args, "hour", &[12.0, 23.0]) {
            for mut l in self.outside(args, h, "206.5,5.0,-222;211.2,4.9,-231.6", "213.6,7.0,-236;214.6,6.4,-236") {
                self.stand(&mut l, 1, self.ground(v(209.8, 0.0, -230.4)), PI * 1.2, Actor::default());
                self.snap(&mut l);
            }
        }
    }

    /// Draws somebody, gives them another body and then another face while everything runs, and says how long it took.
    fn reshape(&mut self, args: &[String]) {
        let at = self.ground(LAWN);
        let mut l = self.outside(args, 10.0, "180.0,5.0,-146.4", "180,4.2,-150").remove(0);
        let person = |e: &Easel, l: &mut DrawList| {
            l.actors.clear();
            l.joints.clear();
            e.stand(l, 0, at, PI, Actor::default());
        };
        person(self, &mut l);
        self.snap(&mut l);
        let other = cast::ALL.iter().find(|c| c.1 == arg(args, "into").unwrap_or("dom")).expect("no such character").0;
        let b = cast::make(other);
        let mut mesh = b.mesh;
        mesh.sketch = breach_core::mesh::SKETCH.map(|c| mesh.sketched(c));
        println!("from {} to {} triangles", self.r.stats().0, mesh.tris());
        let face = mesh.face;
        let t0 = std::time::Instant::now();
        self.r.reshape(0, mesh);
        println!("reshape {:?}", t0.elapsed());
        self.all[0] = Somebody { who: other, rig: b.rig, mesh: 0 };
        person(self, &mut l);
        // No cut: whoever watches must not see a smear either.
        self.draw(&mut l, 1);
        self.keep();
        self.draw(&mut l, 4);
        self.keep();
        if let Some(mut f) = face {
            // Another pair of eyes: green, and slit.
            (f[0], f[1]) = ([0.10, 0.62, 0.25, 1.0], [0.55, 0.95, 0.40, f[1][3]]);
            self.r.reface(0, f);
        }
        self.draw(&mut l, 3);
        self.keep();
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

/// How the day looks from inside. The same lines stand in docs/LIGHT.md.
fn room_air(air: &Air) -> Env {
    let sun = v(-0.80, 0.62, 0.34);
    let day = 1.0 - air.storm;
    Env {
        indoor: true,
        ambient: v(0.36, 0.42, 0.47).lerp(v(0.085, 0.105, 0.140), air.storm),
        bounce: v(0.50, 0.44, 0.36).lerp(v(0.055, 0.062, 0.075), air.storm),
        windows: [
            Window::new(ROOM + v(-6.0, 1.70, 0.0), Vec3::X, 8.4, 1.75, v(0.90, 0.98, 1.04).lerp(v(0.20, 0.25, 0.32), air.storm) * 3.2).panes(5),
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

/// A lamp of the avenue, only for looking at light: a stone foot, a pole, a cage with a roof.
fn lamp_post() -> Mesh {
    let mut b = Builder::new();
    b.with(Mat::hex(0x8d8894, layer::NONE, 0.9));
    b.lathe(&[(0.34, 0.0), (0.34, 0.18), (0.24, 0.26), (0.20, 0.52), (0.0, 0.52)], 8, true);
    b.with(paint(0x23262e, 0.5));
    b.cylinder(v(0.0, 0.5, 0.0), v(0.0, 3.25, 0.0), 0.055, 0.045, 8, false);
    b.lathe(&[(0.0, 3.22), (0.19, 3.26), (0.19, 3.31), (0.0, 3.31)], 6, true);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        b.timber(v(a.cos() * 0.17, 3.30, a.sin() * 0.17), v(a.cos() * 0.22, 3.92, a.sin() * 0.22), 0.022);
    }
    b.lathe(&[(0.0, 3.92), (0.30, 3.90), (0.10, 4.16), (0.03, 4.20), (0.03, 4.34), (0.0, 4.34)], 6, true);
    b.finish()
}

fn house() -> Mesh {
    let mut b = Builder::new();
    let wall = paint(0xe0d3ba, 0.9);
    b.with(wall);
    b.cube(v(0.0, 2.0, 0.0), v(4.0, 2.0, 3.0), 0.0);
    b.gable_roof(8.0, 6.0, 4.0, 3.2, 0.5, 0x9a4b3c, wall);
    b.finish()
}

/// A splinter of the other sky, some nine metres high, as it stuck in the ground.
fn splinter(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut cuts = vec![(v(0.16, 1.0, 0.10).normalize(), 8.6), (v(-0.72, 0.52, 0.2).normalize(), 5.2), (Vec3::NEG_Y, 1.5)];
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + r.s() * 0.25;
        cuts.push((v(a.cos(), 0.16 + 0.20 * r.f(), a.sin()).normalize(), r.range(1.0, 1.75)));
    }
    let mut b = Builder::new();
    b.push(Mat4::from_rotation_z(0.16));
    b.shard(&cuts);
    b.pop();
    b.finish()
}
