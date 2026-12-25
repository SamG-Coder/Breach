//! Which files make up each shader module.

/// One file of shader code.
#[derive(Clone, Copy)]
pub struct File {
    pub name: &'static str,
    pub text: &'static str,
}

macro_rules! wgsl {
    ($name:literal) => {
        File { name: $name, text: include_str!(concat!("../shaders/", $name, ".wgsl")) }
    };
}

const COMMON: File = wgsl!("common");
const MATS: File = wgsl!("materials");
const BRDF: File = wgsl!("brdf");
const BREACH: File = wgsl!("breach");
const DAWN: File = wgsl!("dawn");

pub const ATMO: &[File] = &[wgsl!("atmo")];
pub const NOISE: &[File] = &[wgsl!("noise")];
pub const MIPS: &[File] = &[wgsl!("mips")];
pub const TEXSYNTH: &[File] = &[wgsl!("texsynth")];
pub const RELIEF: &[File] = &[wgsl!("relief")];
pub const TERRAIN: &[File] = &[COMMON, MATS, wgsl!("fold"), wgsl!("terrain")];
pub const SCENE: &[File] = &[COMMON, MATS, BREACH, wgsl!("scene"), wgsl!("skin"), wgsl!("face"), wgsl!("impostor")];
pub const GRASS_FILL: &[File] = &[COMMON, MATS, wgsl!("grass")];
pub const GRASS_DRAW: &[File] = &[COMMON, MATS, wgsl!("fold"), wgsl!("grass_draw")];
pub const SSAO: &[File] = &[COMMON, wgsl!("ssao")];
pub const CUMULUS: &[File] = &[wgsl!("cumulus")];
pub const LIGHTING: &[File] = &[COMMON, BRDF, BREACH, DAWN, wgsl!("skybox"), wgsl!("window"), wgsl!("lamp"), wgsl!("cel"), wgsl!("lighting")];
pub const WATER: &[File] = &[COMMON, BRDF, BREACH, DAWN, wgsl!("fold"), wgsl!("water")];
pub const VOLUME: &[File] = &[COMMON, wgsl!("volume")];
pub const FX: &[File] = &[COMMON, wgsl!("stamp"), wgsl!("fx")];
pub const POST: &[File] = &[COMMON, wgsl!("post"), wgsl!("impact")];
pub const EXPOSURE: &[File] = &[wgsl!("exposure")];

/// Where the water lies, for `water.wgsl`.
fn pools() -> String {
    let all = breach_core::terrain::WATERS;
    let one = all.iter().map(|(a, b, y, ink)| format!("vec4f({:?}, {:?}, {:?}, {:?}), vec4f({y:?}, {:?}, 0.0, 0.0)", a.x, a.y, b.x, b.y, *ink as u8 as f32));
    let n = all.len() * 2;
    format!("const POOLS = array<vec4f, {n}>({});\n", one.collect::<Vec<_>>().join(", "))
}
/// The water, which has to know where it lies.
pub fn water() -> Vec<File> {
    [&[File { name: "pools", text: pools().leak() }], WATER].concat()
}

/// Joins the files of a module.
pub fn join(parts: &[File]) -> String {
    let mut src = String::from("diagnostic(off, derivative_uniformity);\n");
    for p in parts {
        src.push_str(&read(p));
        src.push('\n');
    }
    src
}

/// While one paints, `SHADERS=some/folder` takes the files from there and saves the build.
#[cfg(not(target_arch = "wasm32"))]
fn read(f: &File) -> std::borrow::Cow<'static, str> {
    let live = std::env::var("SHADERS").ok().and_then(|dir| std::fs::read_to_string(format!("{dir}/{}.wgsl", f.name)).ok());
    live.map_or(f.text.into(), Into::into)
}
#[cfg(target_arch = "wasm32")]
fn read(f: &File) -> &'static str {
    f.text
}

/// What naga has to say against any of them. Nothing, one hopes.
#[cfg(not(target_arch = "wasm32"))]
pub fn faults() -> String {
    use wgpu::naga;
    let all: &[(&str, &[File])] = &[
        ("atmo", ATMO),
        ("noise", NOISE),
        ("mips", MIPS),
        ("texsynth", TEXSYNTH),
        ("relief", RELIEF),
        ("terrain", TERRAIN),
        ("scene", SCENE),
        ("grass fill", GRASS_FILL),
        ("grass draw", GRASS_DRAW),
        ("ssao", SSAO),
        ("cumulus", CUMULUS),
        ("lighting", LIGHTING),
        ("water", WATER),
        ("volume", VOLUME),
        ("fx", FX),
        ("post", POST),
        ("exposure", EXPOSURE),
    ];
    let mut bad = String::new();
    for (name, parts) in all {
        let src = if *name == "water" { join(&water()) } else { join(parts) };
        match naga::front::wgsl::parse_str(&src) {
            Err(e) => bad += &format!("--- {name}\n{}\n", e.emit_to_string(&src)),
            Ok(m) => {
                let mut v = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::default());
                if let Err(e) = v.validate(&m) {
                    bad += &format!("--- {name}\n{}\n", e.emit_to_string(&src));
                }
            }
        }
    }
    bad
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[test]
    fn every_shader_is_valid() {
        let bad = super::faults();
        assert!(bad.is_empty(), "\n{bad}");
    }
}
