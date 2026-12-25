//! Thirty people in one picture, so that one can judge them together:
//! `looks out%.png slot=avatar row=hair.cut turn=0,0.7,3.14 shot=head`.
//!
//! What differs from cell to cell is one of
//!
//! - `row=hair.cut`, one of everything there is, or `row=hair.cut:3-9`;
//! - `n=12 seed=3`, throws of the dice, for all pages or with `page=Hair` for one;
//! - `presets=1`; `kin=6`, relatives; `codes=...`, separated by commas.
//!
//! `set=skin:4,hair.cut:2` is what all of them have in common. `turn` says from where each one is
//! seen (0 the front, 1.57 a side, 3.14 behind), `shot` how much of them (`eyes face head bust
//! whole`), `light` where (`studio noon dusk torch office`), `cols` and `cell=200,240` how they lie on the sheet.
//! `--` between two sets of arguments makes two sheets in one go. Beside every sheet lies a list of
//! what is in which cell.

use crate::{arg, fast, nums, quality, read_back, save, warm, Headless, FORMAT};
use breach_core::looks::{self, Looks, Pick, Slot};
use breach_core::math::*;
use breach_core::mesh::{layer, Builder, Mat};
use breach_core::rig::{bone, Rig, Strings};
use breach_core::scene::{Actor, DrawList, Env, Expression, Inst, Library, Light, Model, View};
use breach_core::{anim, foliage::LeafAtlas, game::sun_at, terrain::Terrain};
use breach_render::Renderer;
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use std::collections::HashMap;

/// Somebody on the sheet: which of the bodies, from where, and what is written under it.
struct Cell {
    who: usize,
    turn: f32,
    word: String,
}

struct Sheet {
    cells: Vec<Cell>,
    cols: usize,
    /// Of a cell, in metres and in pixels, and how far over the middle of the head its middle lies.
    metres: Vec2,
    pixels: Vec2,
    up: f32,
    whole: bool,
    args: Vec<String>,
}

fn word(p: Pick, v: u8) -> String {
    match p {
        Pick::Tiles(t) => t[v as usize].to_string(),
        Pick::Swatch(s) => s[v as usize].0.to_string(),
        Pick::Slide(a, b, n) => format!("{a} {}/{} {b}", v + 1, n),
    }
}

/// Everybody a set of arguments asks for, with a word for each.
fn people(args: &[String]) -> Vec<(Looks, String)> {
    let slot = arg(args, "slot").map_or(Slot::Avatar, |s| Slot::from_key(s).expect("slot=you or slot=avatar"));
    let mut base = arg(args, "code").map_or(Looks::new(slot), |c| Looks::read(slot, c).expect("a code"));
    for s in arg(args, "set").unwrap_or("").split(',').filter(|s| !s.is_empty()) {
        let (k, v) = s.split_once(':').expect("set=row:number");
        assert!(base.set(k, v.parse().unwrap()), "no {s}");
    }
    if let Some(r) = arg(args, "row") {
        let (key, some) = r.split_once(':').unwrap_or((r, ""));
        let row = looks::rows(slot).iter().find(|r| r.key == key).unwrap_or_else(|| panic!("no row {key}"));
        let all: Vec<u8> = match some.split_once('-') {
            Some((a, b)) => (a.parse().unwrap()..=b.parse().unwrap()).collect(),
            None if !some.is_empty() => some.split('.').map(|v| v.parse().unwrap()).collect(),
            None => (0..row.pick.count()).collect(),
        };
        return all
            .into_iter()
            .map(|v| {
                let mut l = base.clone();
                l.set(key, v);
                (l, if v < row.pick.count() { word(row.pick, v) } else { format!("{key} {v}") })
            })
            .collect();
    }
    if arg(args, "presets").is_some() {
        return (0..looks::presets(slot).len()).map(|i| (Looks::preset(slot, i), looks::presets(slot)[i].0.to_string())).collect();
    }
    if let Some(n) = arg(args, "kin") {
        return (0..=n.parse::<u64>().unwrap()).map(|i| if i == 0 { (base.clone(), "the one".to_string()) } else { (base.kin(i), format!("kin {i}")) }).collect();
    }
    if let Some(c) = arg(args, "codes") {
        return c.split(',').map(|c| (Looks::read(slot, c).expect("a code"), c.to_string())).collect();
    }
    let n: u64 = arg(args, "n").map_or(1, |v| v.parse().unwrap());
    let seed: u64 = arg(args, "seed").map_or(0, |v| v.parse().unwrap());
    if n == 1 && seed == 0 {
        return vec![(base, "as it is".to_string())];
    }
    (0..n)
        .map(|i| {
            let mut l = base.clone();
            l.dice(&mut Rng::new(seed * 1000 + i), arg(args, "page"), &[]);
            (l, format!("{}", seed * 1000 + i))
        })
        .collect()
}

pub fn sheet(args: &[String]) {
    let out = &args[1];
    let mut lib = Library::default();
    let mut rigs: Vec<Rig> = vec![];
    let mut known: HashMap<(Slot, String, u32), usize> = HashMap::new();
    let mut slowest = (0.0f32, String::new());
    let mut sheets = vec![];
    for part in args[2..].split(|a| a == "--") {
        let part: Vec<String> = part.to_vec();
        let turns = arg(&part, "turn").map_or(vec![0.0], nums);
        let shot = arg(&part, "shot").unwrap_or("bust");
        // Busts are busts: whoever stands in the row above would hide the one below.
        let below = match shot {
            "whole" => 9.0,
            "bust" => 0.31,
            "head" => 0.19,
            _ => 0.13,
        };
        let scan = arg(&part, "scan").is_some();
        let mut cells = vec![];
        for (l, word) in people(&part) {
            let who = *known.entry((l.slot, l.code(), (below * 100.0) as u32 + scan as u32)).or_insert_with(|| {
                let t0 = std::time::Instant::now();
                let mut b = if scan { l.scan() } else { looks::make(&l) };
                b.mesh.ink();
                let ms = t0.elapsed().as_secs_f32() * 1000.0;
                println!("{:3} {word:18} {ms:4.0} ms {:6} triangles {:3} joints  {}", rigs.len(), b.mesh.tris(), b.rig.joint_count(), l.code());
                if ms > slowest.0 {
                    slowest = (ms, word.clone());
                }
                let low = b.head().y - below * b.build.head;
                let v = std::mem::take(&mut b.mesh.idx);
                b.mesh.idx = v.chunks_exact(3).filter(|t| t.iter().any(|i| b.mesh.verts[*i as usize].v.pos[1] > low)).flatten().copied().collect();
                lib.bodies.push(b.mesh);
                rigs.push(b.rig);
                rigs.len() - 1
            });
            cells.extend(turns.iter().map(|t| Cell { who, turn: *t, word: word.clone() }));
        }
        let (metres, up) = match shot {
            "eyes" => (Vec2::new(0.170, 0.085), -0.012),
            "face" => (Vec2::new(0.290, 0.310), -0.012),
            "head" => (Vec2::new(0.420, 0.440), 0.000),
            "bust" => (Vec2::new(0.520, 0.600), -0.070),
            "whole" => (Vec2::new(0.980, 2.080), 0.0),
            _ => panic!("shot is eyes, face, head, bust or whole"),
        };
        let metres = metres * arg(&part, "zoom").map_or(1.0, |z| 1.0 / z.parse::<f32>().unwrap());
        let cols = arg(&part, "cols").map_or_else(|| (((cells.len() as f32 * 1.7 * metres.y / metres.x).sqrt()).round() as usize).clamp(1, 16), |v| v.parse().unwrap()).min(cells.len());
        let pixels = arg(&part, "cell").map_or_else(|| { let w = (1600.0 / cols as f32).min(360.0); Vec2::new(w, w * metres.y / metres.x) }, |v| { let v = nums(v); Vec2::new(v[0], v[1]) });
        // The picture decides on the shape of a cell, the cell on how much is in it.
        let metres = Vec2::new(metres.y * pixels.x / pixels.y, metres.y);
        sheets.push(Sheet { cells, cols, metres, pixels, up: up + arg(&part, "up").map_or(0.0, |v| v.parse().unwrap()), whole: shot == "whole", args: part });
    }
    println!("slowest: {} with {:.0} ms", slowest.1, slowest.0);

    // A wall to stand before, and something to stand on.
    let mut b = Builder::new();
    b.with(Mat::hex(0xa9b1ba, layer::NONE, 0.9));
    b.quad(Vec3::new(-60.0, -60.0, 0.0), Vec3::new(60.0, -60.0, 0.0), Vec3::new(60.0, 60.0, 0.0), Vec3::new(-60.0, 60.0, 0.0));
    let wall = lib.add(Model::simple("wall", b.finish(), 900.0));
    let mut b = Builder::new();
    b.with(Mat::hex(0x79828d, layer::NONE, 0.9));
    b.lathe(&[(0.0, -0.05), (0.36, -0.05), (0.37, -0.04), (0.37, 0.0), (0.0, 0.0)], 40, true);
    let plinth = lib.add(Model::simple("plinth", b.finish(), 900.0));

    let terrain = Terrain::flat();
    let leaves = LeafAtlas::paint(16);
    let mut r: Option<Renderer> = None;
    for (n, s) in sheets.iter().enumerate() {
        let rows = s.cells.len().div_ceil(s.cols);
        let size = ((s.cols as f32 * s.pixels.x).round() as u32, (rows as f32 * s.pixels.y).round() as u32);
        if r.is_none() {
            let (gpu, _) = Headless::open((16, 16));
            r = Some(Renderer::new(gpu, FORMAT, size, quality(args), &terrain, &leaves, &mut lib));
        }
        let r = r.as_mut().unwrap();
        r.resize(size);
        let tex = r.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sheet"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let target = tex.create_view(&Default::default());
        let high = rows as f32 * s.metres.y;
        // Near enough for good shadows, far enough that nobody is seen from below.
        let far = (high * 2.4).clamp(3.0, 11.0);
        let eye = Vec3::new(0.0, 60.0, far);
        let light = arg(&s.args, "light").unwrap_or("studio");
        let mut list = DrawList {
            view: View { pos: eye, rot: Quat::IDENTITY, fov: 2.0 * (high * 0.5 / far).atan() },
            env: match light {
                "noon" => Env { sun: sun_at(11.0), ..Default::default() },
                "dusk" => Env { sun: sun_at(18.3), ..Default::default() },
                "torch" => Env { sun: sun_at(23.0), ..Default::default() },
                "office" => breach_core::sets::office::env(Vec3::Y, &breach_core::sets::Air { hour: 9.5, ..Default::default() }),
                _ => Env {
                    indoor: true,
                    ambient: Vec3::new(0.42, 0.44, 0.48),
                    fog_density: 0.0,
                    fog_color: Vec3::new(0.40, 0.42, 0.45),
                    key: Vec3::new(-0.55, 0.80, 0.85).normalize(),
                    key_color: Vec3::new(1.00, 0.96, 0.90) * 2.6,
                    window: Vec4::new(0.0, 4000.0, 0.0, 1.0e5),
                    shafts: 0.0,
                    ..Env::default()
                },
            },
            time: 20.0,
            dt: 1.0 / 60.0,
            cut: true,
            ..Default::default()
        };
        if list.env.indoor {
            list.props.push((wall, Inst::new(Vec3::new(0.0, 60.0, -2.6), 0.0, 1.0)));
        }
        let mood = arg(&s.args, "face").map(nums).map_or(Expression { smile: 0.12, ..Default::default() }, |v| {
            let k = |i: usize| v.get(i).copied().unwrap_or(0.0);
            Expression { lids: k(0), mouth: k(1), gaze: Vec2::new(k(2), k(3)), brow: k(4), smile: k(5), blush: k(6), glow: k(7), shrink: k(8), teeth: k(9), sweat: k(10), gloom: k(11) }
        });
        let tilt = arg(&s.args, "tilt").map_or(0.0, |v| v.parse().unwrap());
        let still = arg(&s.args, "pose") == Some("stand");
        let mut names = String::new();
        for (i, c) in s.cells.iter().enumerate() {
            let rig = &rigs[c.who];
            let (x, y) = ((i % s.cols) as f32, (i / s.cols) as f32);
            let at = Vec3::new((x + 0.5 - s.cols as f32 * 0.5) * s.metres.x, 60.0 + (rows as f32 * 0.5 - y - 0.5) * s.metres.y, 0.0);
            // Everybody turns to the lens, wherever on the sheet they stand.
            let rot = look_rot(eye - at, Vec3::Y) * Quat::from_rotation_x(-tilt) * Quat::from_rotation_y(c.turn);
            let head = rig.rest[bone::HEAD as usize].y + 0.117 * rig.head;
            let focus = if s.whole { 1.0 / rig.scale } else { head + s.up * rig.head };
            let world = Mat4::from_scale_rotation_translation(Vec3::splat(rig.scale), rot, at - rot * Vec3::Y * focus * rig.scale);
            let p = if still { anim::bearing(rig, anim::Manner::Easy, 4.0) } else { anim::bearing(rig, anim::Manner::Easy, 4.0 + c.who as f32 * 1.7) };
            let solved = rig.solve(&p);
            let start = list.joints.len() as u32;
            rig.joints(&solved, &world, &mut list.joints);
            let mut strings = Strings::default();
            strings.reset(rig, &solved, &world);
            for k in 0..70 {
                strings.step(rig, &solved, &world, rot * Vec3::new(-0.5, 0.0, 0.5) * (0.6 + 0.4 * (k as f32 * 0.07).sin()), 1.0 / 60.0);
            }
            strings.joints(rig, &solved, &world, &mut list.joints);
            list.actors.push(Actor {
                key: i as u32 + 1,
                mesh: c.who as u16,
                joints: (start, list.joints.len() as u32 - start),
                tint: Vec3::ONE,
                spectral: 0.0,
                dissolve: 0.0,
                flash: 0.0,
                glow: Vec3::new(0.3, 0.6, 1.0),
                rim: 0.0,
                aura: Vec4::ZERO,
                center: at,
                radius: 2.5,
                face: mood,
            });
            if s.whole {
                list.props.push((plinth, Inst::posed(world.transform_point3(Vec3::ZERO), rot, 1.0)));
            }
            if light == "torch" && i % 3 == 0 {
                list.lights.push(Light::new(at + Vec3::new(0.7, 0.5, 1.1), 6.0, Vec3::new(1.0, 0.55, 0.20) * 9.0));
            }
            names += &format!("{} {} {}\n", (x * s.pixels.x) as u32, (y * s.pixels.y) as u32, c.word);
        }
        for i in 0..arg(args, "warm").map_or(if fast(args) { 6 } else { warm(args) }, |v| v.parse().unwrap()) {
            r.render(&list, &target);
            list.cut = false;
            list.time += list.dt;
            if i % 4 == 3 {
                r.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
        }
        let path = out.replace('%', &n.to_string());
        save(&path, size.0, size.1, &read_back(&r.gpu, &tex));
        std::fs::write(path.replace(".png", ".txt"), names).expect("a list beside it");
    }
}
