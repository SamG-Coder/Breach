//! What stays when one moves out: kitchen, door, radiator. And what hangs on walls and lines.
//! Feet or nail at the origin, front at +Z.

use super::stuff::*;
use crate::math::*;
use crate::mesh::*;
use crate::sets::pen;
use glam::{Quat, Vec2, Vec3};

// ---------------------------------------------------------------- The kitchen

/// Two metres twenty of it, the wall at −0.30, the front at 0.30. The kettle goes to [`HOB`].
pub fn kitchen() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(19);
    let top = 0.900;
    b.with(paint(0x5a5060)).cube(v(0.0, 0.050, -0.02), v(1.09, 0.050, 0.25), 0.0);
    // Three cupboards from two kitchens, and drawers from a third.
    b.with(paint(0xd8ccb0)).cube(v(0.0, 0.48, -0.01), v(1.10, 0.385, 0.285), 0.0);
    for (x0, x1, c, drawers) in [(-1.095f32, -0.660f32, 0xefe3c6u32, false), (-0.120, 0.330, 0x9cb8a2, false), (0.340, 0.790, 0xefe3c6, true), (0.800, 1.095, 0x9cb8a2, false)] {
        let (c0, half) = ((x0 + x1) * 0.5, (x1 - x0) * 0.5 - 0.004);
        let boards: Vec<(f32, f32)> = if drawers { vec![(0.760, 0.092), (0.555, 0.102), (0.275, 0.168)] } else { vec![(0.480, 0.375)] };
        for (y, h) in boards {
            b.with(paint(c)).cube(v(c0, y, 0.282), v(half, h - 0.004, 0.011), 0.004);
            b.with(paint(c).tint(0.86)).cube(v(c0, y, 0.2925), v(half - 0.045, h - 0.042, 0.0016), 0.0);
            b.with(steel(0xb9a06a));
            if drawers {
                b.cylinder(v(c0 - 0.040, y + 0.012, 0.308), v(c0 + 0.040, y + 0.012, 0.308), 0.0055, 0.0055, 7, true);
            } else {
                b.blob(1, |d| v(c0 + half - 0.035, y + 0.24, 0.306) + d * 0.013);
            }
        }
    }
    // The worktop, in two pieces with the sink between them.
    for (x0, x1) in [(-1.10f32, -0.640f32), (-0.135, 1.10)] {
        let n = ((x1 - x0) / 0.09f32).round() as i32;
        for i in 0..n {
            let (p, q) = (lerp(x0, x1, i as f32 / n as f32), lerp(x0, x1, (i + 1) as f32 / n as f32));
            b.with(wood([0xb98553, 0xa9764a, 0xc08d5a][r.below(3)])).cube(v((p + q) * 0.5, top - 0.017, 0.006), v((q - p) * 0.5 - 0.0006, 0.017, 0.306), 0.0);
        }
    }
    // An old white sink with a front.
    let (s0, s1, white) = (-0.635f32, -0.140f32, enamel(0xf2f1ea));
    b.with(white);
    b.cube(v((s0 + s1) * 0.5, top - 0.115, 0.298), v((s1 - s0) * 0.5, 0.118, 0.018), 0.012);
    b.cube(v((s0 + s1) * 0.5, top - 0.115, -0.285), v((s1 - s0) * 0.5, 0.118, 0.015), 0.006);
    for x in [s0 + 0.014, s1 - 0.014] {
        b.cube(v(x, top - 0.115, 0.0), v(0.014, 0.118, 0.300), 0.006);
    }
    b.with(white.tint(0.80)).cube(v((s0 + s1) * 0.5, top - 0.215, 0.0), v((s1 - s0) * 0.5, 0.015, 0.29), 0.0);
    b.with(paint(0x5b626e)).cylinder(v(-0.39, top - 0.201, 0.0), v(-0.39, top - 0.199, 0.0), 0.022, 0.022, 12, true);
    // One bowl still in it.
    b.at(v(-0.47, top - 0.198, 0.09), Quat::from_rotation_z(0.10));
    b.with(enamel(0x3f6f73)).lathe(&[(0.0, 0.0), (0.030, 0.0), (0.062, 0.040), (0.070, 0.066), (0.066, 0.066), (0.056, 0.040), (0.0, 0.008)], 18, false);
    b.pop();
    // The tap.
    b.with(steel(0xc9b27a));
    rod(&mut b, &[v(-0.39, top, -0.262), v(-0.39, top + 0.21, -0.262), v(-0.39, top + 0.275, -0.225), v(-0.39, top + 0.285, -0.150), v(-0.39, top + 0.255, -0.095), v(-0.39, top + 0.215, -0.088)], 0.0095);
    for s in [-1.0f32, 1.0] {
        b.cylinder(v(-0.39, top + 0.035, -0.262), v(-0.39 + s * 0.055, top + 0.035, -0.262), 0.006, 0.006, 7, true);
        b.blob(1, |d| v(-0.39 + s * 0.060, top + 0.035, -0.262) + d * v(0.008, 0.019, 0.019));
    }
    // Two rings to cook on.
    b.with(enamel(0xe9e6da)).cube(v(0.50, top + 0.012, -0.02), v(0.245, 0.013, 0.160), 0.008);
    for (x, q) in [(0.385f32, 0.086f32), (0.610, 0.072)] {
        b.with(steel(0x8d9299)).cylinder(v(x, top + 0.024, -0.035), v(x, top + 0.029, -0.035), q + 0.006, q + 0.006, 22, true);
        b.with(paint(0x43434f)).cylinder(v(x, top + 0.024, -0.035), v(x, top + 0.033, -0.035), q, q, 22, true);
        b.with(paint(DARK)).cylinder(v(x, top + 0.013, 0.140), v(x, top + 0.013, 0.152), 0.017, 0.015, 12, true);
    }
    // Dishes in a rack.
    b.with(wood(0xc9a06a));
    for z in [-0.12f32, 0.10] {
        b.cube(v(-0.875, top + 0.020, z), v(0.185, 0.006, 0.006), 0.0);
        for i in 0..8 {
            b.cube(v(-1.045 + 0.048 * i as f32, top + 0.050, z), v(0.003, 0.030, 0.003), 0.0);
        }
    }
    for (i, (c, q)) in [(0xf0eee6u32, 0.105f32), (0xd9e2dd, 0.105), (0xf0eee6, 0.085), (0xd9917a, 0.085)].into_iter().enumerate() {
        b.at(v(-1.018 + 0.048 * i as f32, top + 0.018 + q, -0.01), Quat::from_rotation_z(PI * 0.5 - 0.10));
        b.with(enamel(c)).lathe(&[(0.0, -0.004), (q * 0.62, -0.004), (q, 0.008), (q, 0.011), (q * 0.62, 0.001), (0.0, 0.001)], 24, false);
        b.pop();
    }
    b.at(v(-0.775, top + 0.112, 0.0), Quat::from_rotation_x(PI));
    mug(&mut b, 0xd3a24c);
    b.pop();
    // Tiles; whoever put them up ran out of white.
    b.with(paint(0xc9c2b0)).quad(v(-1.10, top, -0.297), v(1.10, top, -0.297), v(1.10, 1.360, -0.297), v(-1.10, 1.360, -0.297));
    for i in 0..20 {
        for j in 0..4 {
            let (x, y) = (-1.0945 + 0.11 * i as f32, top + 0.004 + 0.1135 * j as f32);
            let c = if r.chance(0.13) { *r.pick(&[0x7fa8a4u32, 0x9cb8a2, 0xd9b98a]) } else { 0xf0ede2 };
            b.with(enamel(c).tint(r.range(0.95, 1.04)));
            b.quad(v(x, y, -0.2945), v(x + 0.105, y, -0.2945), v(x + 0.105, y + 0.109, -0.2945), v(x, y + 0.109, -0.2945));
        }
    }
    // Before them: a board, a bottle of oil, salt.
    b.at(v(0.985, top, -0.275), Quat::IDENTITY);
    b.with(wood(0xc9965e)).cube(v(0.0, 0.165, 0.0), v(0.105, 0.165, 0.009), 0.008);
    b.pop();
    b.at(v(0.045, top, -0.205), Quat::IDENTITY);
    b.with(enamel(0x9a9a3e)).lathe(&[(0.0, 0.0), (0.030, 0.0), (0.031, 0.130), (0.012, 0.178), (0.011, 0.222), (0.0, 0.224)], 14, false);
    b.with(paint(DARK)).cylinder(v(0.0, 0.222, 0.0), v(0.0, 0.240, 0.0), 0.012, 0.010, 10, true);
    b.with(enamel(0xefe4cc)).cylinder(v(0.075, 0.0, 0.03), v(0.075, 0.070, 0.03), 0.024, 0.019, 12, true);
    b.pop();
    // A towel over the edge of the sink.
    let over = [w(0.262, top - 0.022), w(0.292, top + 0.010), w(0.322, top - 0.010), w(0.330, top - 0.10), w(0.331, top - 0.30)];
    let p = laid(&over, (-0.330, -0.170), 12, 18, &|u, s| 0.004 + 0.010 * (u * 17.0).sin() * s);
    net(&mut b, &p, &|_| v(0.0, 0.3, 1.0), true, &|i, j| if j == 14 || j == 16 || i == 1 || i == 10 { cloth(0xb5563a) } else { cloth(0xf0eadb) });
    // Two shelves, over the tiles.
    for (y, x0, x1) in [(1.455f32, -0.36f32, 1.09f32), (1.815, 0.02, 1.09)] {
        b.with(wood(0x9a6b45)).cube(v((x0 + x1) * 0.5, y, -0.195), v((x1 - x0) * 0.5, 0.013, 0.102), 0.004);
        b.with(paint(DARK));
        for x in [x0 + 0.12, x1 - 0.12] {
            b.beam(v(x, y - 0.013, -0.110), v(x, y - 0.115, -0.290), 0.014, 0.010, Vec3::Y, 0.0);
        }
    }
    let low = 1.468;
    for (i, (x, c)) in [(-0.29f32, 0xb5563au32), (-0.17, 0xefe4cc), (-0.06, 0x3d4d6e)].into_iter().enumerate() {
        b.at(v(x, low, -0.195), yaw(0.7 - 0.8 * i as f32));
        mug(&mut b, c);
        b.pop();
    }
    for (x, c, h) in [(0.085f32, 0xd9b36au32, 0.150f32), (0.205, 0x8a5a42, 0.120), (0.315, 0xe6d9b8, 0.165), (0.430, 0x9a9a5a, 0.110)] {
        b.at(v(x, low, -0.195), Quat::IDENTITY);
        b.with(enamel(c)).cylinder(Vec3::ZERO, v(0.0, h * 0.78, 0.0), 0.044, 0.044, 16, true);
        b.with(enamel(0xdfe8e6)).cylinder(v(0.0, h * 0.78, 0.0), v(0.0, h, 0.0), 0.044, 0.042, 16, true);
        b.with(steel(0xb9a06a)).cylinder(v(0.0, h, 0.0), v(0.0, h + 0.018, 0.0), 0.046, 0.046, 16, true);
        b.pop();
    }
    // Food for somebody else.
    b.at(v(0.580, low, -0.185), Quat::IDENTITY);
    cat_food(&mut b);
    b.pop();
    for i in 0..3 {
        b.with(enamel([0xdfe6e0, 0x9cb8a2, 0xefe4cc][i]));
        b.at(v(0.800, low + 0.026 * i as f32, -0.195), Quat::IDENTITY);
        b.lathe(&[(0.0, 0.0), (0.032, 0.0), (0.070, 0.046), (0.078, 0.066), (0.073, 0.066), (0.062, 0.044), (0.0, 0.012)], 20, false);
        b.pop();
    }
    b.at(v(0.985, low, -0.195), Quat::IDENTITY);
    pot(&mut b, 0.052, 0.085, 0xc98060);
    spider_plant(&mut b, &mut Rng::new(3), v(0.0, 0.080, 0.0), 0.16);
    b.pop();
    let high = 1.828;
    b.at(v(0.150, high, -0.195), Quat::IDENTITY);
    b.with(steel(0xa8adb3)).lathe(&[(0.0, 0.0), (0.100, 0.0), (0.104, 0.010), (0.104, 0.120), (0.108, 0.124), (0.0, 0.126)], 22, false);
    for s in [-1.0f32, 1.0] {
        rod(&mut b, &[v(s * 0.100, 0.100, -0.026), v(s * 0.128, 0.100, -0.018), v(s * 0.128, 0.100, 0.018), v(s * 0.100, 0.100, 0.026)], 0.0048);
    }
    b.pop();
    b.at(v(0.330, high, -0.285), Quat::IDENTITY);
    row(&mut b, &mut Rng::new(77), 0.0, 0.215, 0.235);
    b.pop();
    // Biscuits, or buttons. One never knows until one has the lid off.
    b.at(v(0.660, high, -0.195), Quat::IDENTITY);
    b.with(enamel(0x3f6f73)).cylinder(Vec3::ZERO, v(0.0, 0.085, 0.0), 0.082, 0.082, 26, true);
    b.with(enamel(0xd3a24c)).cylinder(v(0.0, 0.085, 0.0), v(0.0, 0.108, 0.0), 0.085, 0.085, 26, true);
    b.pop();
    b.at(v(0.900, high, -0.195), Quat::IDENTITY);
    pot(&mut b, 0.060, 0.095, 0xefe4cc);
    let mut g = Rng::new(12);
    for (i, x) in [-0.05f32, 0.02, 0.065].into_iter().enumerate() {
        let long = [0.30f32, 0.46, 0.22][i];
        vine(&mut b, &mut g, &[v(x * 0.4, 0.090, 0.0), v(x, 0.110, 0.060), v(x * 1.3, 0.040, 0.112), v(x * 1.5 + 0.01, -long * 0.6, 0.120), v(x * 1.7, -long, 0.112)], Vec3::Z, 0.036);
    }
    b.pop();
    // Things on hooks.
    for (i, x) in [-0.25f32, -0.12, 0.62].into_iter().enumerate() {
        b.with(steel(0x8d9299));
        b.at(v(x, 1.440, -0.150), Quat::IDENTITY);
        rod(&mut b, &[Vec3::ZERO, v(0.0, -0.020, 0.0), v(0.0, -0.020, 0.012)], 0.0025);
        if i < 2 {
            rod(&mut b, &[v(0.0, -0.020, 0.004), v(0.0, -0.230, 0.004)], 0.0036);
            b.blob(1, |d| v(0.0, -0.250, 0.010) + d * if i == 0 { v(0.030, 0.026, 0.018) } else { v(0.032, 0.040, 0.004) });
        } else {
            rod(&mut b, &[v(0.0, -0.020, 0.004), v(0.0, -0.150, 0.004)], 0.0052);
            b.with(paint(0x4a4a58));
            b.at(v(0.0, -0.245, 0.0), Quat::from_rotation_x(PI * 0.5));
            b.lathe(&[(0.0, -0.004), (0.094, -0.004), (0.104, 0.024), (0.099, 0.024), (0.090, 0.004), (0.0, 0.004)], 24, false);
            b.pop();
        }
        b.pop();
    }
    b.finish()
}
/// On the kitchen: where something with water in it stands.
pub const HOB: Vec3 = Vec3::new(0.610, 0.934, -0.035);

/// A box with his face on it. He has seen the face and does not think much of it.
fn cat_food(b: &mut Builder) {
    b.with(paint(0x3d4d6e)).cube(v(0.0, 0.115, 0.0), v(0.072, 0.115, 0.030), 0.003);
    b.with(paint(0xd3a24c)).cube(v(0.0, 0.045, 0.0), v(0.0725, 0.022, 0.0305), 0.0);
    b.at(v(0.0, 0.140, 0.0312), Quat::IDENTITY);
    b.with(paint(0xf4ede0));
    pen::cut_out(b, &[w(-0.044, 0.050), w(-0.034, 0.028), w(0.034, 0.028), w(0.044, 0.050), w(0.046, 0.0), w(0.030, -0.034), w(-0.030, -0.034), w(-0.046, 0.0)]);
    b.at(Vec3::Z * 0.0008, Quat::IDENTITY);
    b.with(paint(DARK));
    for s in [-1.0f32, 1.0] {
        pen::dot(b, w(s * 0.018, 0.0), 0.0058, 10);
        pen::bar(b, w(s * 0.009, 0.0075), w(s * 0.028, 0.0095), 0.0014);
    }
    pen::cut_out(b, &[w(-0.005, -0.012), w(0.0, -0.018), w(0.005, -0.012)]);
    b.pop();
    b.pop();
    b.at(v(0.0, 0.045, 0.0314), Quat::IDENTITY);
    b.with(paint(DARK));
    pen::write(b, "SENIOR", 0.017, 0.16);
    b.pop();
}

/// It hums at night. 1.18 high.
pub fn fridge() -> Mesh {
    let mut b = Builder::new();
    let c = enamel(0xa9c4ba);
    b.with(paint(0x5a5060)).cube(v(0.0, 0.025, 0.0), v(0.25, 0.025, 0.26), 0.0);
    b.with(c).cube(v(0.0, 0.612, -0.03), v(0.285, 0.565, 0.265), 0.035);
    b.with(c.tint(1.05)).cube(v(0.0, 0.612, 0.265), v(0.285, 0.560, 0.032), 0.028);
    b.with(paint(0x5f7a70)).cube(v(0.0, 0.612, 0.234), v(0.280, 0.556, 0.003), 0.0);
    b.with(steel(0xd2d6da));
    rod(&mut b, &[v(0.215, 0.760, 0.296), v(0.215, 0.770, 0.328), v(0.215, 0.960, 0.328), v(0.215, 0.970, 0.296)], 0.0085);
    b.cube(v(-0.150, 1.085, 0.299), v(0.060, 0.012, 0.003), 0.002);
    // The archive.
    let note = |b: &mut Builder, x: f32, y: f32, half: Vec2, c: u32, f: &mut dyn FnMut(&mut Builder)| {
        b.at(v(x, y, 0.2985), Quat::IDENTITY);
        b.with(paint(c)).cube(Vec3::ZERO, v(half.x, half.y, 0.0007), 0.0);
        b.at(Vec3::Z * 0.0014, Quat::IDENTITY);
        f(b);
        b.pop();
        b.with(enamel(TASTE[(x.abs() * 97.0) as usize % 9])).cylinder(v(0.0, half.y - 0.008, 0.0), v(0.0, half.y - 0.008, 0.008), 0.0105, 0.0105, 12, true);
        b.pop();
    };
    note(&mut b, -0.120, 0.880, w(0.052, 0.066), PAPER, &mut |b| {
        b.with(paint(DARK));
        pen::write_block(b, &["MILK", "BREAD", "RENT"], w(-0.040, 0.036), 0.0155, 0.026, 0.13);
        b.with(paint(STAMP));
        pen::bar(b, w(-0.042, 0.029), w(0.012, 0.031), 0.0016);
    });
    note(&mut b, 0.020, 0.930, w(0.046, 0.046), 0xf6e27a, &mut |b| {
        b.with(paint(DARK));
        pen::write_block(b, &["FEED", "HIM"], w(-0.034, 0.018), 0.0165, 0.028, 0.14);
    });
    note(&mut b, 0.060, 0.740, w(0.066, 0.048), 0xefe8da, &mut |b| {
        // A picture postcard: the sea, a sail, somebody else's holidays.
        b.with(paint(0x8fc3cf)).quad(v(-0.058, -0.008, 0.0), v(0.058, -0.008, 0.0), v(0.058, 0.040, 0.0), v(-0.058, 0.040, 0.0));
        b.with(paint(0x3f7f94)).quad(v(-0.058, -0.040, 0.0), v(0.058, -0.040, 0.0), v(0.058, -0.008, 0.0), v(-0.058, -0.008, 0.0));
        b.at(Vec3::Z * 0.0006, Quat::IDENTITY);
        b.with(paint(0xfff4e0));
        pen::cut_out(b, &[w(-0.012, -0.010), w(0.016, -0.010), w(-0.008, 0.030)]);
        b.with(paint(0xf0b13c));
        pen::dot(b, w(0.036, 0.024), 0.0075, 14);
        b.pop();
    });
    note(&mut b, -0.150, 0.690, w(0.040, 0.054), PAPER, &mut |b| {
        b.with(paint(0x8a8578));
        pen::small_print(b, &mut Rng::new(8), w(-0.031, 0.034), 0.062, 9, 0.0085, 0.0034);
    });
    // On top: cereal, a basket with two onions and a lemon.
    b.at(v(-0.165, 1.177, -0.02), yaw(0.35));
    b.with(paint(0xd8663a)).cube(v(0.0, 0.145, 0.0), v(0.092, 0.145, 0.031), 0.002);
    b.at(v(0.0, 0.150, 0.0316), Quat::IDENTITY);
    b.with(paint(0xf6e6c0));
    pen::dot(&mut b, w(0.0, -0.030), 0.062, 24);
    b.at(v(0.0, 0.095, 0.0), Quat::IDENTITY);
    pen::write(&mut b, "OATS", 0.034, 0.18);
    b.pop();
    b.at(Vec3::Z * 0.0006, Quat::IDENTITY);
    b.with(paint(0xb5563a));
    for i in 0..7 {
        let a = i as f32 * 0.9;
        pen::dot(&mut b, w(a.cos() * 0.036, a.sin() * 0.030 - 0.030), 0.0090, 10);
    }
    b.pop();
    b.pop();
    b.pop();
    b.at(v(0.110, 1.177, 0.02), Quat::IDENTITY);
    b.with(paint(0xb98a52)).lathe(&[(0.0, 0.0), (0.075, 0.0), (0.100, 0.060), (0.106, 0.064), (0.098, 0.068), (0.070, 0.010), (0.0, 0.010)], 20, false);
    for (x, z, c, q) in [(-0.032f32, 0.0f32, 0xc98a5au32, 0.036f32), (0.034, 0.022, 0xb5764a, 0.034), (0.020, -0.034, 0xf0cc4a, 0.030)] {
        b.with(paint(c));
        b.blob(2, |d| v(x, 0.050, z) + d * v(q, q * 0.92, q));
    }
    b.pop();
    b.finish()
}

/// Hot water, on principle. Hangs on its nail, 0.6 long.
pub fn boiler() -> Mesh {
    let mut b = Builder::new();
    b.with(enamel(0xeceae0)).cube(v(0.0, -0.30, 0.125), v(0.170, 0.300, 0.115), 0.030);
    b.with(paint(0xcfcabc)).cube(v(0.0, -0.44, 0.2405), v(0.105, 0.085, 0.003), 0.004);
    b.with(paint(0x5a5a66));
    for i in 0..5 {
        b.cube(v(0.0, -0.395 - 0.017 * i as f32, 0.2445), v(0.085, 0.0032, 0.001), 0.0);
    }
    b.with(Mat::glow(0x5fb8ff, 1.6)).cube(v(0.0, -0.510, 0.2405), v(0.012, 0.007, 0.003), 0.002);
    b.with(steel(0xb0764a));
    for (x, l) in [(-0.09f32, 0.12f32), (0.0, 0.16), (0.09, 0.12)] {
        rod(&mut b, &[v(x, -0.595, 0.09), v(x, -0.60 - l, 0.09), v(x, -0.62 - l, 0.03)], 0.0085);
    }
    b.with(steel(0xb9bec4)).cylinder(v(0.0, -0.01, 0.12), v(0.0, 0.26, 0.12), 0.050, 0.050, 14, false);
    b.finish()
}

/// Cast iron, painted every ten years.
pub fn radiator(n: usize) -> Mesh {
    let mut b = Builder::new();
    let white = enamel(0xe9e4d6);
    let step = 0.062;
    let x0 = -(n as f32 - 1.0) * 0.5 * step;
    for i in 0..n {
        let x = x0 + step * i as f32;
        b.with(white);
        for z in [-0.045f32, 0.045] {
            b.tube(&[v(x, 0.090, z), v(x, 0.62, z)], &[0.0215; 2], 9, 1.0, Vec3::Z, false);
        }
        for y in [0.100f32, 0.625] {
            b.blob(1, |d| v(x, y, 0.0) + d * v(0.028, 0.036, 0.074));
        }
        if i == 0 || i + 1 == n {
            b.cube(v(x, 0.036, 0.0), v(0.016, 0.036, 0.050), 0.008);
        }
    }
    b.with(steel(0xb9a06a));
    rod(&mut b, &[v(x0 - 0.02, 0.100, 0.0), v(x0 - 0.10, 0.100, 0.0), v(x0 - 0.10, 0.0, 0.0)], 0.009);
    b.with(paint(0x5a5a66));
    b.blob(1, |d| v(x0 - 0.10, 0.128, 0.0) + d * v(0.022, 0.020, 0.022));
    b.finish()
}

// ---------------------------------------------------------------- By the door

/// The door on the local XY plane, seen from inside. Behind it are the stairs, five floors of them.
pub fn door() -> Mesh {
    let mut b = Builder::new();
    let (wide, high) = (0.88f32, 2.04f32);
    let c = paint(0x6f8f86);
    b.with(c).cube(v(0.0, high * 0.5, 0.012), v(wide * 0.5, high * 0.5, 0.020), 0.004);
    for (x, y, hx, hy) in [(-0.205f32, 1.50f32, 0.145f32, 0.400f32), (0.205, 1.50, 0.145, 0.400), (-0.205, 0.50, 0.145, 0.330), (0.205, 0.50, 0.145, 0.330)] {
        b.with(c.tint(0.70)).cube(v(x, y, 0.0325), v(hx, hy, 0.0012), 0.0);
        b.with(c.tint(0.90)).cube(v(x, y, 0.036), v(hx - 0.020, hy - 0.020, 0.006), 0.012);
    }
    b.with(paint(0xe9dfca));
    for s in [-1.0f32, 1.0] {
        b.cube(v(s * (wide * 0.5 + 0.050), high * 0.5 + 0.03, 0.018), v(0.050, high * 0.5 + 0.03, 0.020), 0.007);
    }
    b.cube(v(0.0, high + 0.050, 0.020), v(wide * 0.5 + 0.115, 0.052, 0.024), 0.008);
    // Handle, lock, spy hole, and the chain.
    let x = 0.365;
    b.with(steel(0xc2a55e));
    b.cube(v(x, 1.010, 0.036), v(0.020, 0.085, 0.004), 0.004);
    rod(&mut b, &[v(x, 1.030, 0.036), v(x, 1.030, 0.080), v(x - 0.030, 1.030, 0.086), v(x - 0.115, 1.030, 0.082)], 0.0092);
    b.cylinder(v(x, 0.955, 0.038), v(x, 0.955, 0.046), 0.011, 0.011, 10, true);
    b.cylinder(v(0.0, 1.520, 0.040), v(0.0, 1.520, 0.052), 0.015, 0.012, 12, true);
    b.cube(v(x - 0.055, 1.300, 0.0395), v(0.065, 0.010, 0.006), 0.003);
    b.cube(v(wide * 0.5 + 0.045, 1.300, 0.045), v(0.020, 0.018, 0.008), 0.003);
    for i in 0..13 {
        let t = i as f32 / 12.0;
        let p = v(x - 0.10, 1.300, 0.052).lerp(v(wide * 0.5 + 0.045, 1.300, 0.056), t) - Vec3::Y * 0.17 * 4.0 * t * (1.0 - t);
        b.at(p, Quat::from_rotation_z((t - 0.5) * 2.2) * Quat::from_rotation_x(if i % 2 == 0 { 0.0 } else { PI * 0.5 }));
        for s in [-1.0f32, 1.0] {
            b.cube(v(0.0, s * 0.0050, 0.0), v(0.0085, 0.0016, 0.0018), 0.0);
            b.cube(v(s * 0.0080, 0.0, 0.0), v(0.0016, 0.0050, 0.0018), 0.0);
        }
        b.pop();
    }
    b.finish()
}

/// The mat. It says it from the inside, so that one reads it when one leaves.
pub fn mat() -> Mesh {
    let mut b = Builder::new();
    b.with(paint(0x8a6a48)).cube(v(0.0, 0.008, 0.0), v(0.36, 0.008, 0.22), 0.006);
    b.with(paint(0xa9875f)).cube(v(0.0, 0.0125, 0.0), v(0.335, 0.0045, 0.195), 0.0);
    b.at(v(0.0, 0.0178, 0.0), Quat::from_rotation_x(-PI * 0.5));
    b.with(paint(DARK));
    b.at(v(0.0, 0.068, 0.0), Quat::IDENTITY);
    pen::write(&mut b, "KEYS", 0.094, 0.17);
    b.pop();
    b.at(v(0.0, -0.072, 0.0), Quat::IDENTITY);
    pen::write(&mut b, "PHONE. CAT.", 0.058, 0.16);
    b.pop();
    b.pop();
    b.finish()
}

/// Hooks on the wall with what one takes along: a coat, a bag, an umbrella. The board is at the origin.
pub fn hooks() -> Mesh {
    let mut b = Builder::new();
    b.with(wood(0x9a6b45)).cube(v(0.0, 0.0, 0.012), v(0.30, 0.042, 0.012), 0.005);
    b.with(steel(0xb9a06a));
    for x in [-0.22f32, -0.02, 0.20] {
        rod(&mut b, &[v(x, 0.010, 0.02), v(x, -0.012, 0.055), v(x, 0.008, 0.075)], 0.0055);
    }
    // The coat.
    b.at(v(-0.215, -0.040, 0.085), yaw(PI * 0.5));
    let rings: Vec<(f32, f32, f32)> = [(0.0f32, 0.030f32, 0.030f32), (0.05, 0.090, 0.050), (0.13, 0.155, 0.066), (0.30, 0.150, 0.070), (0.55, 0.155, 0.074), (0.80, 0.168, 0.082), (0.98, 0.178, 0.086)].iter().map(|q| (-q.0, q.1, q.2)).collect();
    hollow(&mut b, &rings, 5.0, 0.30, &|_, _| cloth(0x4a5a7c));
    b.pop();
    for s in [-1.0f32, 1.0] {
        b.with(cloth(0x445374));
        b.tube(&[v(-0.215 + s * 0.120, -0.150, 0.085), v(-0.215 + s * 0.165, -0.32, 0.100), v(-0.215 + s * 0.160, -0.66, 0.110)], &[0.050, 0.046, 0.040], 10, 0.8, Vec3::Z, true);
    }
    // A bag with a slogan that has worn off.
    b.with(cloth(0xe6dcc4));
    b.blob(3, |d| v(0.0, -0.50, 0.075) + v(d.x.signum() * d.x.abs().powf(0.55) * 0.155, d.y.signum() * d.y.abs().powf(0.55) * 0.175, d.z * 0.052));
    for z in [0.045f32, 0.105] {
        rod(&mut b, &[v(-0.085, -0.340, z), v(-0.055, -0.14, 0.072), v(-0.02, -0.012, 0.066), v(0.020, -0.14, 0.072), v(0.075, -0.340, z)], 0.0080);
    }
    b.with(cloth(0xb5563a));
    b.at(v(-0.005, -0.50, 0.1275), Quat::IDENTITY);
    pen::dot(&mut b, Vec2::ZERO, 0.062, 26);
    b.pop();
    // An umbrella, still wet.
    b.with(cloth(0x7c3532));
    b.at(v(0.215, -0.02, 0.070), Quat::IDENTITY);
    b.lathe(&[(0.0, -0.80), (0.010, -0.78), (0.034, -0.50), (0.040, -0.22), (0.018, -0.17), (0.012, -0.16)], 12, false);
    b.with(wood(0x7a4a30));
    rod(&mut b, &[v(0.0, -0.17, 0.0), v(0.0, -0.045, 0.0), v(0.012, -0.012, 0.0), v(0.034, -0.012, 0.0), v(0.046, -0.040, 0.0)], 0.0095);
    b.pop();
    b.finish()
}

/// Two pairs, of which one is for best.
pub fn shoes(b: &mut Builder, c: u32) {
    for (x, a) in [(-0.055f32, 0.06f32), (0.060, -0.12)] {
        b.at(v(x, 0.0, 0.0), yaw(a));
        b.with(paint(0xe9e2d2)).cube(v(0.0, 0.012, 0.0), v(0.044, 0.012, 0.138), 0.010);
        b.with(paint(c));
        b.blob(2, |d| v(d.x * 0.044, 0.024 + d.y.max(-0.05) * 0.046, 0.045 + d.z * 0.092));
        b.blob(2, |d| v(d.x * 0.040, 0.024 + d.y.max(-0.05) * 0.078, -0.062 + d.z * 0.072));
        b.with(paint(0x5a5060));
        b.blob(1, |d| v(d.x * 0.024, 0.092 + d.y * 0.012, -0.066 + d.z * 0.040));
        b.pop();
    }
}

/// A mirror with a round head, standing against the wall. 1.68 high.
pub fn mirror() -> Mesh {
    let mut b = Builder::new();
    let (half, up) = (0.285f32, 1.36f32);
    let arch = |k: f32| -> Vec<Vec2> {
        let mut p = vec![w(half + k, -k + 0.02), w(half + k, up)];
        p.extend((1..=18).map(|i| { let a = i as f32 / 18.0 * PI; w(a.cos() * (half + k), up + a.sin() * (half + k)) }));
        p.push(w(-half - k, -k + 0.02));
        p
    };
    b.at(v(0.0, 0.03, 0.030), Quat::IDENTITY);
    b.with(wood(0xa87a4c));
    let edge = arch(0.022);
    let line: Vec<Vec3> = edge.iter().chain([&edge[0]]).map(|q| q.extend(0.0)).collect();
    b.tube(&line, &vec![0.026; line.len()], 8, 0.8, Vec3::Z, false);
    // By day it is full of window, by night of whoever stands before it.
    b.at(v(0.0, 0.0, 0.004), Quat::IDENTITY);
    b.with(Mat { metal: 1.0, ..Mat::hex(0xb9c8c8, layer::NONE, 0.12) });
    pen::cut_out(&mut b, &arch(0.0));
    b.with(Mat { metal: 0.6, ..Mat::hex(0xdfe9e6, layer::NONE, 0.3) });
    b.at(Vec3::Z * 0.0008, Quat::IDENTITY);
    for (x, k) in [(-0.10f32, 0.052f32), (0.015, 0.016)] {
        pen::cut_out(&mut b, &[w(x - 0.10, 0.62), w(x - 0.10 + k, 0.62), w(x + 0.14 + k, 1.30), w(x + 0.14, 1.30)]);
    }
    b.pop();
    // A photo in the frame: two people on a roof, squinting.
    b.at(v(0.225, 0.92, 0.004), Quat::IDENTITY);
    b.with(paint(PAPER)).cube(Vec3::ZERO, v(0.042, 0.052, 0.0008), 0.0);
    b.with(paint(0x8fc3cf)).cube(v(0.0, 0.008, 0.001), v(0.034, 0.036, 0.0006), 0.0);
    b.with(paint(0x6a5862)).cube(v(-0.010, -0.010, 0.002), v(0.010, 0.018, 0.0006), 0.0);
    b.with(paint(0xb5563a)).cube(v(0.012, -0.013, 0.002), v(0.010, 0.015, 0.0006), 0.0);
    b.pop();
    b.pop();
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- On the walls

/// What hangs in the corner, by number, the middle of the picture at the origin. Returns half its size.
fn poster(b: &mut Builder, i: usize) -> Vec2 {
    let sheet = |b: &mut Builder, half: Vec2, c: u32| {
        b.with(paint(c)).quad(v(-half.x, -half.y, 0.0), v(half.x, -half.y, 0.0), v(half.x, half.y, 0.0), v(-half.x, half.y, 0.0));
    };
    // Every colour lies a breath of paper above the last.
    let mut depth = 0;
    let mut up = |b: &mut Builder| {
        b.at(Vec3::Z * 0.0008, Quat::IDENTITY);
        depth += 1;
    };
    let words = |b: &mut Builder, text: &str, y: f32, h: f32, pen: f32| {
        b.at(v(0.0, y, 0.0), Quat::IDENTITY);
        pen::write(b, text, h, pen);
        b.pop();
    };
    let half = match i {
        // A play about a moth and a lamp. It ran for three nights.
        0 => {
            let half = w(0.30, 0.42);
            sheet(b, half, 0x3a4668);
            up(b);
            b.with(paint(0xf2b34a));
            pen::dot(b, w(0.0, 0.060), 0.205, 40);
            up(b);
            b.with(paint(0xf8d98c));
            pen::dot(b, w(0.0, 0.060), 0.135, 36);
            up(b);
            b.with(paint(0x2c3654));
            // The moth: two pairs of wings and not much between them.
            for s in [-1.0f32, 1.0] {
                pen::cut_out(b, &[w(0.0, 0.065), w(s * 0.030, 0.110), w(s * 0.125, 0.150), w(s * 0.140, 0.120), w(s * 0.105, 0.055), w(s * 0.040, 0.035), w(0.0, 0.040)]);
                pen::cut_out(b, &[w(0.0, 0.050), w(s * 0.050, 0.034), w(s * 0.085, 0.0), w(s * 0.070, -0.040), w(s * 0.030, -0.020), w(0.0, 0.010)]);
                pen::bar(b, w(0.0, 0.10), w(s * 0.030, 0.150), 0.0022);
            }
            pen::cut_out(b, &[w(-0.010, 0.105), w(0.010, 0.105), w(0.013, 0.050), w(0.0, -0.040), w(-0.013, 0.050)]);
            b.with(paint(PAPER));
            words(b, "THE MOTH", -0.250, 0.066, 0.17);
            words(b, "AND THE LAMP", -0.335, 0.034, 0.15);
            half
        }
        // A band nobody else remembers.
        1 => {
            let half = w(0.25, 0.35);
            sheet(b, half, 0xf0dcc0);
            for (k, c) in [(0.225f32, 0xc9482eu32), (0.180, 0xf0dcc0), (0.150, 0xe08a4a), (0.108, 0xf0dcc0), (0.078, 0x3f6f73), (0.040, 0xf0dcc0)] {
                up(b);
                b.with(paint(c));
                let mut p: Vec<Vec2> = (0..=22).map(|i| { let a = i as f32 / 22.0 * PI; w(a.cos() * k, -0.040 + a.sin() * k) }).collect();
                p.push(w(-k, -0.150));
                p.push(w(k, -0.150));
                pen::cut_out(b, &p);
            }
            up(b);
            b.with(paint(DARK));
            words(b, "QUIET CARS", 0.255, 0.050, 0.18);
            words(b, "LIVE AT THE DEPOT", -0.225, 0.024, 0.15);
            words(b, "BRING EARPLUGS", -0.285, 0.018, 0.15);
            half
        }
        // The tram map. One stop is ringed in red.
        2 => {
            let half = w(0.34, 0.25);
            sheet(b, half, 0xf2eee2);
            let lines: [(u32, &[(f32, f32)]); 4] = [
                (0xd8402a, &[(-0.29, 0.10), (-0.14, 0.10), (-0.04, 0.0), (0.12, 0.0), (0.20, -0.08), (0.30, -0.08)]),
                (0x3f6f73, &[(-0.26, -0.17), (-0.10, -0.17), (0.02, -0.05), (0.02, 0.13), (0.08, 0.19)]),
                (0xd3a24c, &[(-0.29, -0.04), (-0.04, -0.04), (0.10, 0.10), (0.29, 0.10)]),
                (0x3d4d6e, &[(-0.18, 0.20), (-0.18, -0.02), (-0.10, -0.10), (0.24, -0.10), (0.24, -0.20)]),
            ];
            for (c, pts) in lines {
                up(b);
                b.with(paint(c));
                pts.windows(2).for_each(|q| pen::bar(b, w(q[0].0, q[0].1), w(q[1].0, q[1].1), 0.0062));
            }
            for (ink, r) in [(DARK, 0.0105f32), (0xffffff, 0.0068)] {
                up(b);
                b.with(paint(ink));
                lines.iter().flat_map(|l| l.1).for_each(|q| pen::dot(b, w(q.0, q.1), r, 14));
            }
            b.with(paint(STAMP));
            let ring: Vec<Vec2> = (0..=20).map(|i| { let a = i as f32 / 20.0 * 6.6; w(0.12 + a.cos() * (0.026 + 0.0006 * i as f32), a.sin() * 0.024) }).collect();
            ring.windows(2).for_each(|q| pen::bar(b, q[0], q[1], 0.0022));
            b.with(paint(DARK));
            b.at(v(-0.185, 0.0, 0.0), Quat::IDENTITY);
            words(b, "TRAMS", 0.225, 0.026, 0.18);
            b.pop();
            half
        }
        // Hills, or a graph of the rent.
        3 => {
            let half = w(0.16, 0.21);
            sheet(b, half, 0xf2e4cf);
            up(b);
            b.with(paint(0xd8542f));
            pen::dot(b, w(0.055, 0.135), 0.034, 28);
            for (k, c) in [(0.060f32, 0xe3b98cu32), (0.0, 0xc98060), (-0.065, 0x8a4f4a), (-0.130, 0x4d4460)] {
                up(b);
                b.with(paint(c));
                let mut p: Vec<Vec2> = (0..=16).map(|i| { let x = lerp(-0.16, 0.16, i as f32 / 16.0); w(x, k + 0.030 * (x * 17.0 + k * 40.0).sin() + 0.016 * (x * 39.0 + k * 70.0).sin()) }).collect();
                p.push(w(0.16, -0.21));
                p.push(w(-0.16, -0.21));
                pen::cut_out(b, &p);
            }
            half
        }
        // His passport photo. He did not look at the camera.
        4 => {
            let half = w(0.105, 0.075);
            sheet(b, half, PAPER);
            up(b);
            b.with(paint(0xb9cbc6)).quad(v(-0.095, -0.065, 0.0), v(0.095, -0.065, 0.0), v(0.095, 0.065, 0.0), v(-0.095, 0.065, 0.0));
            up(b);
            b.with(paint(0x33313f));
            pen::cut_out(b, &[w(-0.040, 0.044), w(-0.026, 0.022), w(0.020, 0.022), w(0.034, 0.042), w(0.040, 0.0), w(0.052, -0.065), w(-0.056, -0.065), w(-0.044, 0.0)]);
            up(b);
            b.with(paint(PAPER));
            pen::cut_out(b, &[w(-0.012, -0.006), w(0.008, -0.006), w(0.018, -0.022), w(0.010, -0.065), w(-0.014, -0.065), w(-0.022, -0.022)]);
            half
        }
        // Thanks for ten years with the firm. It has been three.
        _ => {
            let half = w(0.115, 0.155);
            sheet(b, half, 0xfaf6ea);
            up(b);
            b.with(paint(DARK));
            words(b, "THANK YOU", 0.105, 0.022, 0.15);
            b.with(paint(0x8a8578));
            pen::small_print(b, &mut Rng::new(4), w(-0.080, 0.062), 0.160, 6, 0.0165, 0.0050);
            b.with(paint(STAMP));
            pen::dot(b, w(0.055, -0.095), 0.021, 22);
            half
        }
    };
    (0..depth).for_each(|_| { b.pop(); });
    half
}

/// A poster with strips of tape on its corners.
pub fn hung(b: &mut Builder, i: usize) {
    let half = poster(b, i);
    b.with(paint(if i % 2 == 0 { 0xe9d9a8 } else { 0xc9d6d0 }));
    for (sx, sy) in [(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        b.at(v(sx * half.x, sy * half.y, 0.0075), Quat::from_rotation_z(-sx * sy * (PI * 0.25)));
        let (a, c) = (0.030, 0.0085);
        b.quad(v(-a, -c, 0.0), v(a, -c, 0.0), v(a, c, 0.0), v(-a, c, 0.0));
        b.pop();
    }
}

/// The face of the clock; its hands are models of their own, because they move.
pub fn clock() -> Mesh {
    let mut b = Builder::new();
    b.at(Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    b.with(enamel(0xb5563a)).lathe(&[(0.0, 0.0), (0.150, 0.0), (0.158, 0.012), (0.150, 0.030), (0.136, 0.032), (0.133, 0.020), (0.0, 0.020)], 34, false);
    b.pop();
    b.at(v(0.0, 0.0, 0.0212), Quat::IDENTITY);
    b.with(paint(PAPER));
    pen::dot(&mut b, Vec2::ZERO, 0.133, 36);
    b.at(Vec3::Z * 0.0008, Quat::IDENTITY);
    b.with(paint(DARK));
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        let d = w(a.sin(), a.cos());
        pen::bar(&mut b, d * if i % 3 == 0 { 0.100 } else { 0.112 }, d * 0.120, if i % 3 == 0 { 0.0040 } else { 0.0022 });
    }
    b.pop();
    b.pop();
    b.finish()
}
/// One of its hands, pointing to twelve.
pub fn hand(long: f32, half: f32, c: u32) -> Mesh {
    let mut b = Builder::new();
    b.with(paint(c)).cube(v(0.0, long * 0.42, 0.0), v(half, long * 0.58, 0.0012), 0.0);
    b.at(Vec3::Z * 0.0014, Quat::IDENTITY);
    pen::dot(&mut b, Vec2::ZERO, half * 2.2, 12);
    b.pop();
    b.finish()
}

// ---------------------------------------------------------------- On the floor and under the roof

/// A rug somebody carried home from a market: 2.3 by 1.55, long side along X.
pub fn rug() -> Mesh {
    let mut b = Builder::new();
    let (x, z) = (1.15f32, 0.775f32);
    let flat = |b: &mut Builder, c: u32, y: f32, p: &[Vec2]| {
        b.with(cloth(c));
        b.at(v(0.0, y, 0.0), Quat::from_rotation_x(-PI * 0.5));
        pen::cut_out(b, p);
        b.pop();
    };
    let field = |hx: f32, hz: f32| [w(-hx, -hz), w(hx, -hz), w(hx, hz), w(-hx, hz)];
    b.with(cloth(0x9c4a38)).cube(v(0.0, 0.006, 0.0), v(x, 0.006, z), 0.004);
    flat(&mut b, 0xe6d3ae, 0.0126, &field(x - 0.065, z - 0.065));
    flat(&mut b, 0x3d4d6e, 0.0132, &field(x - 0.085, z - 0.085));
    flat(&mut b, 0xb5563a, 0.0138, &field(x - 0.175, z - 0.175));
    // Teeth along the inner border.
    for s in [-1.0f32, 1.0] {
        for i in 0..18 {
            let c = -0.92 + 0.1082 * i as f32;
            flat(&mut b, 0xd3a24c, 0.0136, &[w(c - 0.040, s * 0.615), w(c + 0.040, s * 0.615), w(c, s * 0.672)]);
        }
        for i in 0..11 {
            let c = -0.541 + 0.1082 * i as f32;
            flat(&mut b, 0xd3a24c, 0.0136, &[w(s * 0.990, c - 0.040), w(s * 0.990, c + 0.040), w(s * 1.047, c)]);
        }
    }
    // Three diamonds, each in another.
    for k in -1..=1 {
        let c = k as f32 * 0.62;
        for (q, col) in [(1.0f32, 0xe6d3ae), (0.84, 0x3d4d6e), (0.62, 0x4f8a86), (0.38, 0xe6d3ae), (0.20, 0x9c4a38)] {
            let y = 0.0144 + (1.0 - q) * 0.003;
            flat(&mut b, col, y, &[w(c - 0.300 * q, 0.0), w(c, -0.500 * q), w(c + 0.300 * q, 0.0), w(c, 0.500 * q)]);
        }
        for (dx, dz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (px, pz) = (c + dx * 0.225, dz * 0.430);
            if px.abs() < 0.93 {
                flat(&mut b, 0xe6d3ae, 0.0144, &[w(px - 0.040, pz), w(px, pz - 0.066), w(px + 0.040, pz), w(px, pz + 0.066)]);
            }
        }
    }
    // Fringe, combed by nobody.
    let mut r = Rng::new(15);
    b.with(cloth(0xe6d3ae));
    for s in [-1.0f32, 1.0] {
        for i in 0..52 {
            let c = -z + 0.012 + (2.0 * z - 0.024) * i as f32 / 51.0;
            b.beam(v(s * x, 0.006, c), v(s * (x + r.range(0.040, 0.062)), 0.003, c + r.s() * 0.016), 0.0075, 0.004, Vec3::Y, 0.0);
        }
    }
    b.finish()
}

/// A washing line from the origin to `to`, with the week on it.
pub fn washing(to: Vec3) -> Mesh {
    let mut b = Builder::new();
    let sag = 0.085;
    b.with(paint(0xe9dfca));
    cord(&mut b, Vec3::ZERO, to, sag, 0.0032);
    let at = |t: f32| to * t - Vec3::Y * 4.0 * sag * t * (1.0 - t);
    let turn = (-to.z).atan2(to.x);
    let peg = |b: &mut Builder, x: f32| {
        b.with(wood(0xc9a06a)).cube(v(x, 0.0, 0.0), v(0.0055, 0.026, 0.008), 0.002);
    };
    let sock = |b: &mut Builder, c: u32, toe: u32| {
        let p = [w(-0.030, 0.0), w(0.030, 0.0), w(0.031, -0.125), w(0.052, -0.160), w(0.094, -0.182), w(0.098, -0.206), w(0.072, -0.222), w(0.018, -0.214), w(-0.026, -0.182), w(-0.032, -0.140)];
        b.with(cloth(c));
        cut(b, &p, 0.007);
        b.with(cloth(toe));
        cut(b, &[w(0.060, -0.166), w(0.094, -0.182), w(0.098, -0.206), w(0.072, -0.222), w(0.052, -0.220)], 0.0082);
        cut(b, &[w(-0.030, 0.0), w(0.030, 0.0), w(0.0303, -0.030), w(-0.0305, -0.030)], 0.0082);
        peg(b, 0.0);
    };
    for (t, a, what) in [(0.10f32, 0.05f32, 0usize), (0.175, -0.10, 1), (0.355, 0.03, 2), (0.560, -0.02, 3), (0.700, 0.08, 4), (0.765, -0.06, 5), (0.90, 0.04, 6)] {
        b.at(at(t), yaw(turn + a));
        match what {
            0 | 1 => sock(&mut b, 0x3f6f73, 0xd3a24c),
            // A shirt upside down, by its hem.
            2 => {
                b.with(cloth(0xe9e2d0));
                cut(&mut b, &[w(-0.225, 0.0), w(0.225, 0.0), w(0.215, -0.30), w(0.330, -0.250), w(0.365, -0.345), w(0.215, -0.445), w(0.085, -0.475), w(0.045, -0.445), w(-0.045, -0.445), w(-0.085, -0.475), w(-0.215, -0.445), w(-0.365, -0.345), w(-0.330, -0.250), w(-0.215, -0.30)], 0.006);
                b.with(cloth(0xb5563a));
                for y in [-0.10f32, -0.17, -0.24] {
                    cut(&mut b, &[w(-0.2205, y), w(0.2205, y), w(0.2195, y - 0.026), w(-0.2195, y - 0.026)], 0.0072);
                }
                peg(&mut b, -0.19);
                peg(&mut b, 0.19);
            }
            // A towel that hangs in soft folds.
            3 => {
                let rows: Vec<Vec<Vec3>> = (0..=16).map(|i| { let u = i as f32 / 16.0; (0..=10).map(|j| { let t = j as f32 / 10.0; v(-0.17 + 0.34 * u, -0.46 * t, 0.018 * (u * 13.0).sin() * (0.3 + t)) }).collect() }).collect();
                net(&mut b, &rows, &|_| Vec3::Z, true, &|_, j| cloth(if j == 1 || j == 8 { 0xefe4cc } else { 0x6f9a9a }));
                peg(&mut b, -0.155);
                peg(&mut b, 0.155);
            }
            4 => sock(&mut b, 0x8a3f3c, 0xefe4cc),
            // The other one of that pair has not been seen since March.
            5 => sock(&mut b, 0x3d4d6e, 0xd9917a),
            _ => {
                b.with(cloth(0xd9917a));
                cut(&mut b, &[w(-0.150, 0.0), w(0.150, 0.0), w(0.172, -0.250), w(0.024, -0.262), w(0.0, -0.130), w(-0.024, -0.262), w(-0.172, -0.250)], 0.008);
                b.with(cloth(0xefe4cc));
                cut(&mut b, &[w(-0.150, 0.0), w(0.150, 0.0), w(0.152, -0.030), w(-0.152, -0.030)], 0.0092);
                peg(&mut b, -0.12);
                peg(&mut b, 0.12);
            }
        }
        b.pop();
    }
    b.finish()
}

/// What stands along the sill, from one end of the window to the other: 2.2 long, 0.2 deep.
pub fn sill() -> Mesh {
    let mut b = Builder::new();
    let mut r = Rng::new(61);
    b.at(v(-0.98, 0.0, 0.0), Quat::IDENTITY);
    pot(&mut b, 0.080, 0.125, 0xefe4cc);
    rubber_plant(&mut b, &mut r, v(0.0, 0.11, 0.0), 0.52, 9);
    b.pop();
    b.at(v(-0.70, 0.0, 0.02), yaw(0.2));
    pile(&mut b, &mut r, 3);
    b.pop();
    b.at(v(0.62, 0.0, 0.0), Quat::IDENTITY);
    pot(&mut b, 0.050, 0.080, 0xc98060);
    b.at(v(0.0, 0.070, 0.0), Quat::IDENTITY);
    cactus(&mut b, 0.105);
    b.pop();
    b.pop();
    b.at(v(0.785, 0.0, 0.015), Quat::IDENTITY);
    b.with(enamel(0x9fc3c4)).lathe(&[(0.0, 0.0), (0.030, 0.0), (0.040, 0.030), (0.034, 0.085), (0.020, 0.105), (0.024, 0.125), (0.0, 0.125)], 16, false);
    // A branch from the park.
    b.with(paint(0x7a5a3a));
    rod(&mut b, &[v(0.0, 0.08, 0.0), v(0.03, 0.22, 0.01), v(0.02, 0.34, 0.02), v(0.07, 0.46, 0.0)], 0.0032);
    rod(&mut b, &[v(0.027, 0.24, 0.01), v(-0.05, 0.33, 0.0), v(-0.07, 0.40, 0.02)], 0.0025);
    b.with(paint(0xf2c4b4));
    for (x, y, z) in [(0.03f32, 0.24f32, 0.02f32), (0.018, 0.30, 0.03), (0.04, 0.39, 0.02), (0.07, 0.46, 0.0), (-0.03, 0.305, 0.01), (-0.06, 0.36, 0.02), (-0.07, 0.41, 0.02), (0.055, 0.43, -0.01)] {
        b.blob(1, |d| v(x, y, z) + d * 0.0135);
    }
    b.pop();
    b.at(v(0.985, 0.0, 0.0), Quat::IDENTITY);
    pot(&mut b, 0.068, 0.105, 0x3f6f73);
    spider_plant(&mut b, &mut r, v(0.0, 0.095, 0.0), 0.30);
    b.pop();
    b.finish()
}
