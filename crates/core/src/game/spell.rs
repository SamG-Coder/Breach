//! The shapes arts are made of: an element, a form, how many and how big. `skills.rs` says which art
//! is made of what, `shots.rs` makes it fly.

use crate::fx::Elem;
use crate::math::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Form {
    /// Flies at the enemy.
    Bolt,
    /// Fast, straight, goes through.
    Lance,
    /// Explodes at the target.
    Burst,
    /// Explodes around whoever does it.
    Nova,
    /// Falls from the sky for a while.
    Rain,
    /// Runs along the ground in a line.
    Rift,
    /// Takes hits for you.
    Ward,
    Mend,
    /// Sets the weapon alight.
    Edge,
    /// Circles.
    Orbit,
    /// Leaps from enemy to enemy.
    Chain,
    /// Carries one through the enemy.
    Step,
}

impl Form {
    /// Damage (or healing, or shielding) in units of craft.
    fn force(self) -> f32 {
        match self {
            Form::Bolt => 1.5,
            Form::Lance => 2.2,
            Form::Burst => 2.4,
            Form::Nova => 2.2,
            Form::Rain => 0.85,
            Form::Rift => 1.9,
            Form::Ward => 2.6,
            Form::Mend => 2.4,
            Form::Edge => 0.32,
            Form::Orbit => 0.55,
            Form::Chain => 1.5,
            Form::Step => 2.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spell {
    pub elem: Elem,
    pub form: Form,
    pub count: u8,
    /// 0.6 small .. 1.8 huge.
    pub size: f32,
    pub homing: bool,
}

impl Spell {
    pub const fn new(elem: Elem, form: Form, count: u8, size: f32) -> Spell {
        Spell { elem, form, count, size, homing: false }
    }
    pub const fn homing(self) -> Spell {
        Spell { homing: true, ..self }
    }
    /// What one part of it does.
    pub fn force(&self) -> f32 {
        let many = matches!(self.form, Form::Bolt | Form::Lance | Form::Burst | Form::Chain);
        let share = if many { (1.0 + 0.45 * (self.count as f32 - 1.0)) / self.count as f32 } else { 1.0 };
        self.form.force() * share * (0.45 + 0.55 * self.size)
    }
}

/// Where the parts of a rain come down: spread over `r`, different every time.
pub fn scatter(rng: &mut Rng, r: f32) -> glam::Vec3 {
    let d = rng.in_disc() * r;
    glam::Vec3::new(d.x, 0.0, d.y)
}
