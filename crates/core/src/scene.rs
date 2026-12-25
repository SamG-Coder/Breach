//! What the game hands to the renderer: plain data, no GPU types.

use crate::mesh::Mesh;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

/// One placed copy of a [`Model`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Inst {
    pub pos: [f32; 3],
    pub scale: f32,
    pub rot: [f32; 4],
    /// Tint multiplier, LOD fade (set by the renderer), wind phase, emissive multiplier.
    pub par: [f32; 4],
}

impl Inst {
    pub fn new(pos: Vec3, yaw: f32, scale: f32) -> Self {
        Inst::posed(pos, Quat::from_rotation_y(yaw), scale)
    }
    pub fn posed(pos: Vec3, rot: Quat, scale: f32) -> Self {
        Inst { pos: pos.into(), scale, rot: rot.into(), par: [1.0, 1.0, (pos.x * 0.37 + pos.z * 0.73).fract().abs(), 1.0] }
    }
    pub fn tint(mut self, t: f32) -> Self {
        self.par[0] = t;
        self
    }
    pub fn glow(mut self, e: f32) -> Self {
        self.par[3] = e;
        self
    }
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(self.scale), Quat::from_array(self.rot), self.pos.into())
    }
}

/// Geometry for one level of detail.
#[derive(Default, Clone)]
pub struct Part {
    /// Closed surfaces, drawn with back faces culled.
    pub solid: Mesh,
    /// Leaf cards and other cut-outs, drawn from both sides.
    pub leafy: Mesh,
}

impl Part {
    pub fn solid(m: Mesh) -> Self {
        Part { solid: m, leafy: Mesh::default() }
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (a, b) = self.solid.bounds();
        if self.leafy.verts.is_empty() {
            return (a, b);
        }
        let (c, d) = self.leafy.bounds();
        if self.solid.verts.is_empty() {
            (c, d)
        } else {
            (a.min(c), b.max(d))
        }
    }
}

/// Something that can be placed many times.
pub struct Model {
    pub name: &'static str,
    /// Geometry and the distance up to which it is used, nearest first.
    pub lods: Vec<(Part, f32)>,
    /// Past the last level, draw a baked picture up to this distance. Zero: vanish.
    pub impostor: f32,
    /// Walls and vaults that light from outside falls through: they never cast shadows.
    pub shell: bool,
}

impl Model {
    pub fn simple(name: &'static str, mesh: Mesh, far: f32) -> Self {
        Model { name, lods: vec![(Part::solid(mesh), far)], impostor: 0.0, shell: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub pos: Vec3,
    pub rot: Quat,
    /// Vertical field of view in radians.
    pub fov: f32,
}

impl Default for View {
    fn default() -> Self {
        View { pos: Vec3::ZERO, rot: Quat::IDENTITY, fov: 1.0 }
    }
}

/// A window by day, seen from inside: a rectangle that shines softly into the room, the way the sky does
/// and not the sun. A long row of them is one window with many `panes`. See `docs/LIGHT.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    /// The middle of the glass, in the world.
    pub pos: Vec3,
    /// Which way the light goes: out of the glass and into the room.
    pub into: Vec3,
    pub width: f32,
    pub height: f32,
    /// How bright the sky behind it is. Black is no window at all.
    pub color: Vec3,
    /// How many of them stand side by side, for what a polished floor shows.
    pub panes: f32,
}

impl Window {
    pub fn new(pos: Vec3, into: Vec3, width: f32, height: f32, color: Vec3) -> Self {
        Window { pos, into, width, height, color, panes: 1.0 }
    }
    pub fn panes(mut self, n: usize) -> Self {
        self.panes = n as f32;
        self
    }
}

/// So many windows a room can have.
pub const WINDOWS: usize = 4;

/// Colours that belong to the game rather than to a thing: the light along the edge of the crack from
/// one end to the other, the red of the stamp, the flame of a lamp.
pub const CYAN: Vec3 = Vec3::new(0.212, 0.791, 1.000);
pub const VIOLET: Vec3 = Vec3::new(0.392, 0.262, 1.000);
pub const STAMP_RED: Vec3 = Vec3::new(1.000, 0.070, 0.027);
pub const AMBER: Vec3 = Vec3::new(1.000, 0.468, 0.065);

/// The crack in the sky over the east, from high above down to the sea, and the other sky in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breach {
    /// 0 gone, 1 as it always hangs there, up to 2 when it has something to say.
    pub strength: f32,
    /// How far it gapes: 0 a hair, 1 a gate.
    pub opening: f32,
    /// A beat of light that runs along its edges, from the middle outwards, while this falls from 1 to 0.
    pub pulse: f32,
    /// To be seen from places that do not lie on the Marches, too. Nobody in the city ever has.
    pub abroad: bool,
}

impl Default for Breach {
    fn default() -> Self {
        Breach { strength: 1.0, opening: 0.36, pulse: 0.0, abroad: false }
    }
}

/// So many pieces of the land can be on their way at the same time.
pub const FOLDS: usize = 6;

/// A piece of the land that is struck like a stage flat: a rectangle with a hinge along one side. It
/// tips up round the hinge with everything that stands on it, and past [`Fold::GONE`] it is not there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fold {
    /// The middle of the hinge, at the height of the land.
    pub hinge: Vec3,
    /// Level, from the hinge across the piece.
    pub out: Vec3,
    /// How long the hinge is, and how far the piece reaches from it. Without a width there is no piece.
    pub width: f32,
    pub depth: f32,
    /// 0 lies as it always lay, PI / 2 stands on edge.
    pub angle: f32,
}

impl Fold {
    /// 95 degrees: over the top, and out of the world.
    pub const GONE: f32 = 1.658;
}

/// So many strokes of the eraser at once.
pub const RUBS: usize = 8;

/// One broad stroke of an eraser across the picture, from one place on the screen to another (both from
/// 0, 0 at the top left to 1, 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rub {
    pub from: Vec2,
    pub to: Vec2,
    /// How broad it is, in heights of the picture. Nothing is no stroke.
    pub width: f32,
    /// How hard it presses: up to a half the ink comes off, from there on the colour, too.
    pub press: f32,
}

/// Sky, air and mood.
#[derive(Clone, Copy, Debug)]
pub struct Env {
    /// Towards the sun; below the horizon at night.
    pub sun: Vec3,
    pub moon: Vec3,
    /// 0 clear, 1 overcast.
    pub clouds: f32,
    pub fog_density: f32,
    pub fog_falloff: f32,
    pub fog_base: f32,
    /// Strength of visible light shafts.
    pub shafts: f32,
    pub indoor: bool,
    /// Whether the Marches lie underneath: land, grass and water. No for a roof in the city.
    pub land: bool,
    /// Indoors, light from nowhere in particular.
    pub ambient: Vec3,
    /// Indoors, the light that comes back up from the floor; then `ambient` is what comes down from the
    /// ceiling, and walls get half of each. Black leaves `ambient` to come from everywhere.
    pub bounce: Vec3,
    /// Indoors, the windows the day shines in through. A black one is none.
    pub windows: [Window; WINDOWS],
    /// Indoors, what stands behind the openings: 0 the colour of the fog, 1 the real sky with its clouds.
    pub sky: f32,
    /// How much there is in the air to catch the light of a lamp: 1 a halo round each, 0 clean air.
    pub dust: f32,
    pub fog_color: Vec3,
    /// Indoors one light falls in from outside: the way towards it and its colour.
    pub key: Vec3,
    pub key_color: Vec3,
    /// The one round opening it comes through: centre and radius. Without a radius it comes in wherever
    /// the walls leave a hole.
    pub window: Vec4,
    /// Turns of the short and the long hand if the opening is the great clock, and 1 if it is.
    pub dial: Vec4,
    /// Exposure compensation, 1 = neutral.
    pub exposure: f32,
    /// How bright the player wants it, 1 = as it is meant.
    pub light: f32,
    pub wind: Vec2,
    /// Indoors, how the floor mirrors: 1 is a street in the rain, 2 a still black pool.
    pub wetness: f32,
    /// How hard it rains, 0..1.
    pub rain: f32,
    /// The world as a page out of a manga, ink and screentone, 0..1.
    pub ink: f32,
    /// Long Thought: 0..1.
    pub focus: f32,
    pub hurt: f32,
    pub low_health: f32,
    pub saturation: f32,
    /// The instant a heavy blow lands: where, and which drawing of it is up, 0 being none. 1 and 2 are the
    /// two drawings of a heavy blow or an entry. From 3 to 4 it is a black frame that fills with cuts, from
    /// 5 to 6 one that breaks along red cracks, for a broken word. `docs/PICTURE.md`, part 4, has the times.
    pub impact: Vec4,
    pub impact_color: Vec3,
    /// How far from the lens whoever is hit stands: what lies more than a step behind him is erased. 0 is as
    /// far as the spot itself. And the radius of the blank in the middle, in heights of the picture.
    pub impact_at: Vec2,
    /// For people whom flashes hurt: no drawing covers the picture any more.
    pub calm: bool,
    /// What somebody remembers: the same picture as lines only, grey on paper, 0..1.
    pub memory: f32,
    /// The crack in the sky.
    pub breach: Breach,
    /// 1 is a night without moon and stars, in which only lamps show anything.
    pub dark: f32,
    /// Pieces of the land that are being folded away.
    pub folds: [Fold; FOLDS],
    /// Where the picture has been rubbed out.
    pub rubs: [Rub; RUBS],
    pub scan: Vec4,
    pub scan_color: Vec4,
    /// A lens for scenes: how far away it is sharp, how much the rest blurs as a share of the picture's
    /// height (0 not at all), how deep the sharp part is, and 1 if nothing fades before it.
    pub lens: Vec4,
    /// The one the picture is about: his chest, and how much of whatever stands before it thins out.
    pub hero: Vec4,
}

impl Default for Env {
    fn default() -> Self {
        Env {
            sun: Vec3::new(0.4, 0.6, 0.3).normalize(),
            moon: Vec3::new(-0.3, 0.6, -0.4).normalize(),
            clouds: 0.45,
            fog_density: 0.00065,
            fog_falloff: 0.012,
            fog_base: 0.0,
            shafts: 1.0,
            indoor: false,
            land: true,
            ambient: Vec3::ZERO,
            bounce: Vec3::ZERO,
            windows: [Window::default(); WINDOWS],
            sky: 0.0,
            dust: 1.0,
            fog_color: Vec3::ZERO,
            key: Vec3::Y,
            key_color: Vec3::ZERO,
            window: Vec4::ZERO,
            lens: Vec4::ZERO,
            hero: Vec4::ZERO,
            dial: Vec4::ZERO,
            exposure: 1.0,
            light: 1.0,
            wind: Vec2::new(0.8, 0.35),
            wetness: 0.0,
            rain: 0.0,
            ink: 0.0,
            focus: 0.0,
            hurt: 0.0,
            low_health: 0.0,
            saturation: 1.06,
            impact: Vec4::ZERO,
            impact_color: Vec3::ONE,
            impact_at: Vec2::ZERO,
            calm: false,
            memory: 0.0,
            breach: Breach::default(),
            dark: 0.0,
            folds: [Fold::default(); FOLDS],
            rubs: [Rub::default(); RUBS],
            scan: Vec4::ZERO,
            scan_color: Vec4::ZERO,
        }
    }
}

impl Env {
    /// The crypt: no sky, violet dark.
    pub fn crypt() -> Self {
        Env {
            indoor: true,
            ambient: Vec3::new(0.118, 0.100, 0.200),
            fog_density: 0.0062,
            fog_falloff: 0.02,
            fog_color: Vec3::new(0.022, 0.024, 0.066),
            ..Env::default()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Light {
    pub pos: [f32; 3],
    /// Nothing is lit beyond this distance.
    pub radius: f32,
    pub color: [f32; 3],
    /// Size of the source: softens the falloff right next to it. Less than nothing for a light
    /// that is meant for the ground and leaves figures nearly alone.
    pub size: f32,
    /// If there is one, the light ends here, so many metres from the foot of the lamp, and one sees a
    /// line on the ground.
    pub edge: f32,
    pub pad: [f32; 3],
}

impl Light {
    pub fn new(pos: Vec3, radius: f32, color: Vec3) -> Self {
        Light { pos: pos.into(), radius, color: color.into(), size: 0.12, edge: 0.0, pad: [0.0; 3] }
    }
}

/// A small flame that is seen from far away: a lamp of the Avenue, a lantern in somebody's hand. There
/// may be hundreds. The nearest are real lights, the others only shine on what lies around them, and
/// nobody sees where the one becomes the other.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Wick {
    pub pos: [f32; 3],
    /// Nothing is lit beyond this distance.
    pub reach: f32,
    /// As for a [`Light`].
    pub color: [f32; 3],
    /// 0 out, 1 burning, a little more in the moment it catches.
    pub burn: f32,
    /// Half the width of the flame, in metres: 0.12 for a street lamp, 0.05 for a candle.
    pub size: f32,
    /// See [`Light::edge`].
    pub edge: f32,
    pub pad: [f32; 2],
}

impl Wick {
    pub fn new(pos: Vec3, reach: f32, color: Vec3) -> Self {
        Wick { pos: pos.into(), reach, color: color.into(), burn: 1.0, size: 0.10, edge: 0.0, pad: [0.0; 2] }
    }
}

/// Rows of a 3x4 matrix taking bind-pose space to world space.
pub type Joint = [[f32; 4]; 3];

pub fn joint(m: &Mat4) -> Joint {
    [m.row(0).into(), m.row(1).into(), m.row(2).into()]
}

/// A skinned character to draw.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    /// Stable across frames, so motion vectors can be found.
    pub key: u32,
    pub mesh: u16,
    /// Range in [`DrawList::joints`].
    pub joints: (u32, u32),
    pub tint: Vec3,
    /// 1 turns the body into an Echo, black with lines of light; 2 into a flat afterimage. Below 0
    /// whatever burns on it burns blue.
    pub spectral: f32,
    /// 0 whole, 1 gone.
    pub dissolve: f32,
    pub flash: f32,
    pub glow: Vec3,
    pub rim: f32,
    /// Tongues of power round the body: their colour, and how far they reach, 0 to 1. One more
    /// than that and the body burns in two colours, blue on its right and ember on its left.
    pub aura: Vec4,
    /// Cracks of light that run over the body: their colour ([`CYAN`], or [`STAMP_RED`] for a broken
    /// clause), and how far they have got, 0 whole to 1 all over.
    pub cracks: Vec4,
    /// 1 for whoever is folded out of a sheet of paper with writing on it.
    pub paper: f32,
    pub center: Vec3,
    pub radius: f32,
    pub face: Expression,
}

impl Default for Actor {
    fn default() -> Self {
        Actor {
            key: 0,
            mesh: 0,
            joints: (0, 0),
            tint: Vec3::ONE,
            spectral: 0.0,
            dissolve: 0.0,
            flash: 0.0,
            glow: Vec3::ONE,
            rim: 0.0,
            aura: Vec4::ZERO,
            cracks: Vec4::ZERO,
            paper: 0.0,
            center: Vec3::ZERO,
            radius: 2.5,
            face: Expression::default(),
        }
    }
}

/// What a face is doing right now.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Expression {
    /// 0 open, 1 closed.
    pub lids: f32,
    /// 0 closed, 1 wide open.
    pub mouth: f32,
    /// Where the eyes point: right and up, -1 to 1.
    pub gaze: Vec2,
    /// -1 angry, 1 worried.
    pub brow: f32,
    /// -1 grim, 1 beaming.
    pub smile: f32,
    pub blush: f32,
    /// Light in the eyes; 2 gives each its own colour.
    pub glow: f32,
    /// The irises shrink: 1 is a pinpoint, for terror and for rage.
    pub shrink: f32,
    /// Teeth, clenched or bared.
    pub teeth: f32,
    /// A drop of sweat on the temple.
    pub sweat: f32,
    /// The upper half of the face goes dark.
    pub gloom: f32,
}

pub mod part {
    pub const GLOW: f32 = 0.0;
    pub const SPARK: f32 = 1.0;
    pub const SMOKE: f32 = 2.0;
    pub const LEAF: f32 = 3.0;
    pub const GLINT: f32 = 4.0;
    pub const RING: f32 = 5.0;
    pub const RUNE: f32 = 6.0;
    pub const SHARD: f32 = 7.0;
    /// Where a blow lands.
    pub const STAR: f32 = 8.0;
    /// Dust, steam and spray, in the light of day.
    pub const CLOUD: f32 = 9.0;
    /// Burns down to smoke as it ages.
    pub const FIRE: f32 = 10.0;
    pub const DROP: f32 = 11.0;
    pub const MOTE: f32 = 12.0;
    pub const FLAME: f32 = 13.0;
    /// Power pouring off a body.
    pub const AURA: f32 = 14.0;
    /// A little square of light, as if the thing it came off had been made of them.
    pub const CHIP: f32 = 15.0;
    /// Aldovic: a small flame with a heart of another colour.
    pub const WISP: f32 = 16.0;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Particle {
    pub pos: [f32; 3],
    pub size: f32,
    pub vel: [f32; 3],
    /// Seconds of motion the sprite is stretched over; 0 = round.
    pub stretch: f32,
    pub color: [f32; 3],
    /// 0 adds light, 1 covers what is behind.
    pub opacity: f32,
    /// See [`part`].
    pub kind: f32,
    pub rot: f32,
    pub age: f32,
    pub seed: f32,
}

pub mod ribbon {
    pub const TRAIL: f32 = 0.0;
    pub const BEAM: f32 = 1.0;
    pub const STREAK: f32 = 2.0;
    pub const BOLT: f32 = 3.0;
    pub const CUT: f32 = 4.0;
    /// Smoke from a chimney, from the opening (0) to where it is gone (1).
    pub const SMOKE: f32 = 5.0;
    /// The path of a blade, but black, with its colour only along the edge.
    pub const BLACK: f32 = 6.0;
    /// A straight black cut through the air.
    pub const SLIT: f32 = 7.0;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct RibbonVert {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub misc: [f32; 4],
}

pub mod mark {
    pub const CIRCLE: f32 = 0.0;
    pub const CONE: f32 = 1.0;
    pub const LANE: f32 = 2.0;
    pub const SPELL: f32 = 3.0;
    pub const WAVE: f32 = 4.0;
    pub const TARGET: f32 = 5.0;
    pub const CRACKS: f32 = 6.0;
    pub const TRAIL: f32 = 7.0;
    /// Ink that wells up out of the ground, for something to climb out of.
    pub const POOL: f32 = 8.0;
    /// The word BREACH in a double frame, `radius` being half its width. `progress` runs from the moment it
    /// lands (0) to the moment the ink is gone (1); between 0.1 and 0.8 it only lies there.
    pub const STAMP: f32 = 9.0;
}

/// A picture projected onto the ground.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Mark {
    pub pos: [f32; 3],
    pub radius: f32,
    pub kind: f32,
    pub progress: f32,
    pub yaw: f32,
    /// Half angle of a cone, or half width of a lane relative to its length.
    pub arc: f32,
    pub color: [f32; 3],
    pub strength: f32,
}

pub mod shape {
    pub const WARD: f32 = 0.0;
    pub const GATE: f32 = 1.0;
    pub const CRYSTAL: f32 = 2.0;
    pub const COLUMN: f32 = 3.0;
    pub const SOLID: f32 = 4.0;
    pub const STONE: f32 = 5.0;
    /// Two colours rushing past behind a face.
    pub const RUSH: f32 = 6.0;
    /// The stamp itself while it comes down: a [`ShapeMesh::Plate`], `scale` being half its width. It lies
    /// along X and Y, so turn it by -PI / 2 round X to have it fall flat.
    pub const STAMP: f32 = 7.0;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ShapeMesh {
    Sphere,
    Disc,
    Column,
    /// A six-sided lance along +Z.
    Spike,
    Rock,
    /// Upright, facing +Z, as high as it is wide: for things that are drawn in the shader.
    Plate,
}

/// Glowing geometry: wards, gates, blasts, spears of light.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Shape {
    pub pos: [f32; 3],
    pub scale: f32,
    pub rot: [f32; 4],
    pub kind: f32,
    pub progress: f32,
    pub seed: f32,
    pub opacity: f32,
    pub color: [f32; 4],
    pub size: [f32; 4],
}

impl Shape {
    pub fn new(kind: f32, pos: Vec3, scale: f32, color: Vec3) -> Self {
        Shape {
            pos: pos.into(),
            scale,
            rot: Quat::IDENTITY.into(),
            kind,
            progress: 0.0,
            seed: 0.0,
            opacity: 1.0,
            color: color.extend(1.0).into(),
            size: [1.0; 4],
        }
    }
}

/// Everything that changes from frame to frame.
#[derive(Default)]
pub struct DrawList {
    pub view: View,
    pub env: Env,
    pub time: f32,
    pub dt: f32,
    /// The camera jumped: forget the previous frame.
    pub cut: bool,
    pub props: Vec<(u16, Inst)>,
    pub actors: Vec<Actor>,
    pub joints: Vec<Joint>,
    pub lights: Vec<Light>,
    /// Small flames, near and far. No need to sort them or to leave any out.
    pub wicks: Vec<Wick>,
    pub particles: Vec<Particle>,
    pub ribbons: Vec<RibbonVert>,
    pub marks: Vec<Mark>,
    pub shapes: Vec<(ShapeMesh, Shape)>,
    /// Things that part the grass: position and radius.
    pub push: Vec<Vec4>,
}

impl DrawList {
    pub fn clear(&mut self) {
        self.cut = false;
        self.props.clear();
        self.actors.clear();
        self.joints.clear();
        self.lights.clear();
        self.wicks.clear();
        self.particles.clear();
        self.ribbons.clear();
        self.marks.clear();
        self.shapes.clear();
        self.push.clear();
    }

    /// Camera-facing strip through `pts`, tapering from `w0` to `w1`.
    pub fn streak(&mut self, pts: &[Vec3], w0: f32, w1: f32, color: Vec3, kind: f32, seed: f32, opacity: f32) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let cam = self.view.pos;
        let mut prev: Option<[RibbonVert; 2]> = None;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let d = pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)];
            let side = d.cross(cam - pts[i]).normalize_or(Vec3::Y) * (w0 + (w1 - w0) * t) * 0.5;
            let v = |p: Vec3, y: f32| RibbonVert {
                pos: p.into(),
                uv: [t, y],
                color: color.extend(opacity).into(),
                misc: [kind, seed, 0.0, 0.0],
            };
            let cur = [v(pts[i] - side, 0.0), v(pts[i] + side, 1.0)];
            if let Some(p) = prev {
                self.ribbons.extend([p[0], p[1], cur[1], p[0], cur[1], cur[0]]);
            }
            prev = Some(cur);
        }
    }
}

/// Everything that is built once: models, where they stand, and character meshes.
#[derive(Default)]
pub struct Library {
    pub models: Vec<Model>,
    pub statics: Vec<(u16, Inst)>,
    pub bodies: Vec<crate::mesh::SkinMesh>,
}

impl Library {
    pub fn add(&mut self, m: Model) -> u16 {
        self.models.push(m);
        self.models.len() as u16 - 1
    }
    pub fn place(&mut self, model: u16, i: Inst) {
        self.statics.push((model, i));
    }
}
