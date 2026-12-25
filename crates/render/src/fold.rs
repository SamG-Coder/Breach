//! The land struck like scenery: which pieces of it are tipping up round their hinges, what stands on
//! them, and the same in numbers for the shaders (`fold.wgsl`).

use breach_core::scene::{Env, Fold, Inst, FOLDS};
use glam::{Quat, Vec3, Vec4};

/// A piece on its way out.
pub struct Struck {
    hinge: Vec3,
    out: Vec3,
    half: f32,
    depth: f32,
    turn: Quat,
    gone: bool,
}

fn active(e: &Env) -> impl Iterator<Item = &Fold> {
    e.folds.iter().filter(|f| f.width > 0.0 && f.angle > 0.0)
}
fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::X)
}

/// Three numbers of four for each piece, and how many pieces there are.
pub fn numbers(e: &Env) -> ([[Vec4; 3]; FOLDS], usize) {
    let mut out = [[Vec4::ZERO; 3]; FOLDS];
    let n = out.iter_mut().zip(active(e)).map(|(o, f)| {
        *o = [f.hinge.extend(f.width * 0.5), level(f.out).extend(f.depth), Vec4::new(f.angle.cos(), f.angle.sin(), (f.angle >= Fold::GONE) as u32 as f32, 0.0)];
    }).count();
    (out, n)
}

impl Struck {
    pub fn all(e: &Env) -> Vec<Struck> {
        active(e)
            .map(|f| {
                let out = level(f.out);
                Struck { hinge: f.hinge, out, half: f.width * 0.5, depth: f.depth, turn: Quat::from_axis_angle(out.cross(Vec3::Y), f.angle), gone: f.angle >= Fold::GONE }
            })
            .collect()
    }
    /// How far across the piece, and how far along its hinge.
    fn on(&self, p: Vec3) -> (f32, f32) {
        let q = p - self.hinge;
        (q.dot(self.out), q.dot(Vec3::new(-self.out.z, 0.0, self.out.x)))
    }
    /// Whether any part of a box might lie on it. Such a box may be anywhere by now.
    pub fn touches(&self, lo: Vec3, hi: Vec3) -> bool {
        let r = (hi - lo).length() * 0.5;
        let (o, a) = self.on((lo + hi) * 0.5);
        o > -r && o < self.depth + r && a.abs() < self.half + r
    }
    /// The same thing where the land has taken it. None once both are gone.
    pub fn carry(all: &[Struck], i: &Inst) -> Option<Inst> {
        let p = Vec3::from(i.pos);
        let on = all.iter().find(|s| {
            let (o, a) = s.on(p);
            o > 0.0 && o <= s.depth && a.abs() <= s.half
        });
        let Some(s) = on else { return Some(*i) };
        (!s.gone).then(|| Inst { pos: (s.hinge + s.turn * (p - s.hinge)).into(), rot: (s.turn * Quat::from_array(i.rot)).into(), ..*i })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    /// The far edge comes up, the hinge stays, and the neighbours notice nothing.
    #[test]
    fn a_piece_tips_up_round_its_hinge() {
        let f = Fold { hinge: Vec3::new(10.0, 2.0, 0.0), out: Vec3::NEG_X, width: 40.0, depth: 30.0, angle: FRAC_PI_2 };
        let mut e = Env::default();
        e.folds[0] = f;
        let all = Struck::all(&e);
        let at = |x: f32, z: f32| Struck::carry(&all, &Inst::new(Vec3::new(x, 2.0, z), 0.0, 1.0)).map(|i| Vec3::from(i.pos));
        assert!(at(-20.0, 5.0).unwrap().distance(Vec3::new(10.0, 32.0, 5.0)) < 1e-3);
        assert!(at(9.999, 0.0).unwrap().distance(Vec3::new(10.0, 2.0, 0.0)) < 0.01);
        assert_eq!(at(11.0, 0.0), Some(Vec3::new(11.0, 2.0, 0.0)));
        assert_eq!(at(0.0, 21.0), Some(Vec3::new(0.0, 2.0, 21.0)));
        e.folds[0].angle = Fold::GONE;
        assert!(Struck::carry(&Struck::all(&e), &Inst::new(Vec3::new(0.0, 2.0, 0.0), 0.0, 1.0)).is_none());
    }
}
