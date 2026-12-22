// SPDX-License-Identifier: GPL-3.0-or-later
//! What is remembered of each material (its real size), the options of the surface tabs, and the
//! requests to 3ds Max that come out of them.

use crate::favorites::Key;
use crate::interiors::{self, Light, Room};
use crate::library::norm_key;
use crate::settings::Settings;
use crate::surfaces::{self, Aspect, Channel, Material, Res, Texture};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub const SIZES: &str = "surface_sizes";
/// How each person works (the bar of Materials among them): never the team's.
pub const OPTIONS: &str = "surfaces";
/// The size of what does not tell it, in cm.
const DEFAULT_SIZE: f64 = 100.0;

/// How materials go to 3ds Max: the buttons of the bar, the same for all of them until they are changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Laying {
    /// The maps with their real size.
    pub real: bool,
    pub triplanar: bool,
    /// A box of X, Y, Z.
    pub uvw: bool,
    pub randomize: bool,
    pub multimap: bool,
}

impl Laying {
    pub const KEYS: [&str; 5] = ["real", "triplanar", "uvw", "randomize", "multimap"];

    pub fn of(settings: &Settings) -> Self {
        let on = |key: &str| option(settings, key).and_then(Value::as_bool).unwrap_or(false);
        let [real, triplanar, uvw, randomize, multimap] = Self::KEYS.map(on);
        Self { real, triplanar, uvw: uvw && !real, randomize, multimap }
    }

    /// Turns one of [`Self::KEYS`] on or off. Real World and UVW Map are the same modifier: one turns the other off.
    pub fn toggle(settings: &mut Settings, key: &str) {
        let on = !option(settings, key).and_then(Value::as_bool).unwrap_or(false);
        set_option(settings, key, on.into());
        let other = match key {
            "real" => "uvw",
            "uvw" => "real",
            _ => return,
        };
        if on {
            set_option(settings, other, false.into());
        }
    }

    /// What the bridge is told. The triplanar has one size for both sides: a texture that is not square goes through
    /// it with its real size in the maps, as when both are on.
    fn mapping(self, aspect: Option<Aspect>) -> &'static str {
        let square = aspect.is_none_or(|a| a == Aspect::Square);
        match self {
            Self { triplanar: true, real, .. } if real || !square => "triplanar_real",
            Self { triplanar: true, .. } => "triplanar",
            Self { real: true, .. } => "realworld",
            Self { uvw: true, .. } => "uvw",
            _ => "uv",
        }
    }
}

/// The key a material is remembered by: relative to its root folder ("02_poliigon/bricks/oak|pbr"), so that it
/// is the same with the library open as a drive or as a server.
pub fn stored_key(roots: &[PathBuf], material: &Material) -> Key {
    let suffix = if material.is_library() { "|mat" } else { "|pbr" };
    Key::new(roots, &norm_key(&material.folder.join(&material.name)), suffix)
}

/// What is remembered of a material; the Python version's oldest keys, the whole path, are read too.
fn stored<'a>(settings: &'a Settings, store: &str, roots: &[PathBuf], material: &Material) -> Option<&'a Value> {
    let list = settings.data.get(store)?.as_object()?;
    stored_key(roots, material).find(list).or_else(|| list.get(&material.key()))
}

/// Remembers a value of a material, or forgets it.
pub fn remember(settings: &mut Settings, store: &str, roots: &[PathBuf], material: &Material, value: Option<Value>) {
    let list = settings.data.entry(store).or_insert_with(|| json!({}));
    if !list.is_object() {
        *list = json!({});
    }
    if let Some(list) = list.as_object_mut() {
        let key = stored_key(roots, material);
        list.remove(&material.key());
        key.forget(list);
        if let Some(value) = value {
            list.insert(key.stored, value);
        }
    }
}

/// X, Y, Z in cm; a size of two repeats the last.
fn xyz(values: &[f64]) -> Option<[f64; 3]> {
    let last = *values.last()?;
    let at = |i: usize| values.get(i).copied().unwrap_or(last);
    Some([at(0), at(1), at(2)])
}

/// The size remembered for a material.
pub fn saved_size(settings: &Settings, roots: &[PathBuf], material: &Material) -> Option<[f64; 3]> {
    let list = stored(settings, SIZES, roots, material)?.as_array()?;
    let values: Vec<f64> = list.iter().filter_map(Value::as_f64).filter(|v| *v > 0.0).collect();
    xyz(&values)
}

/// The size of a material that is known: remembered, or told by its name.
pub fn known_size(settings: &Settings, roots: &[PathBuf], material: &Material) -> Option<[f64; 3]> {
    saved_size(settings, roots, material).or_else(|| material.size.and_then(|(w, h)| xyz(&[w, h])))
}

/// The size of a material, known or else supposed, with the proportions of its image.
pub fn size_of(settings: &Settings, roots: &[PathBuf], material: &Material, pixels: Option<(u32, u32)>) -> [f64; 3] {
    known_size(settings, roots, material).unwrap_or_else(|| {
        let side = DEFAULT_SIZE * tallness(pixels);
        [DEFAULT_SIZE, side, side]
    })
}

/// The height of an image against its width; 1 for one that is square but for a few pixels.
fn tallness(pixels: Option<(u32, u32)>) -> f64 {
    shape(None, pixels).filter(|(a, _)| *a != Aspect::Square).map_or(1.0, |(_, ratio)| 1.0 / ratio)
}

/// A size after a change by hand: Y and Z follow X while the size has the proportions of the image.
pub fn resized(before: [f64; 3], after: [f64; 3], pixels: Option<(u32, u32)>) -> [f64; 3] {
    let ratio = tallness(pixels);
    let follows = after[0] != before[0] && (before[1] / before[0] - ratio).abs() < 0.02 && before[1] == before[2];
    let size = if follows { [after[0], after[0] * ratio, after[0] * ratio] } else { after };
    size.map(|v| (v * 10_000.0).round() / 10_000.0)
}

/// Whether a texture is square, by its real size or else by its pixels.
pub fn shape(size: Option<[f64; 3]>, pixels: Option<(u32, u32)>) -> Option<(Aspect, f64)> {
    let (w, h) = size.map(|s| (s[0], s[1])).or_else(|| pixels.map(|(w, h)| (f64::from(w), f64::from(h))))?;
    Some((surfaces::aspect(w, h)?, w / h))
}

/// An option of the surface tabs.
pub fn option<'a>(settings: &'a Settings, key: &str) -> Option<&'a Value> {
    settings.data.get(OPTIONS)?.get(key)
}

pub fn set_option(settings: &mut Settings, key: &str, value: Value) {
    let options = settings.data.entry(OPTIONS).or_insert_with(|| json!({}));
    if !options.is_object() {
        *options = json!({});
    }
    if let Some(options) = options.as_object_mut() {
        options.insert(key.to_string(), value);
    }
}

pub fn resolution(settings: &Settings) -> Res {
    match option(settings, "res") {
        Some(Value::Number(n)) => n.as_u64().and_then(|n| u32::try_from(n).ok()).map_or(Res::Highest, Res::K),
        Some(Value::String(s)) if s == "min" => Res::Lowest,
        _ => Res::Highest,
    }
}

pub fn set_resolution(settings: &mut Settings, res: Res) {
    let value = match res {
        Res::Highest => json!("max"),
        Res::Lowest => json!("min"),
        Res::K(k) => json!(k),
    };
    set_option(settings, "res", value);
}

pub fn light(settings: &Settings) -> Light {
    if option(settings, "light").and_then(Value::as_str) == Some("night") { Light::Night } else { Light::Day }
}

fn text(path: &Path) -> String {
    path.display().to_string()
}

/// A material for the bridge: its name, maps, mapping and size.
pub fn material_args(settings: &Settings, roots: &[PathBuf], material: &Material, pixels: Option<(u32, u32)>) -> Value {
    let mut maps = serde_json::Map::new();
    for (channel, file) in material.pick(resolution(settings)) {
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let dx = channel == Channel::Normal && surfaces::parse_name(&name).dx;
        maps.insert(if dx { "normaldx" } else { channel.key() }.to_string(), text(&file).into());
    }
    let aspect = shape(known_size(settings, roots, material), pixels).map(|(a, _)| a);
    json!({
        "name": material.name,
        "maps": maps,
        "mapping": Laying::of(settings).mapping(aspect),
        "size": size_of(settings, roots, material, pixels),
    })
}

/// `apply_material` from [`material_args`].
pub fn apply_material(settings: &Settings, material: &Value, target: &str, existing: &str) -> Value {
    let mut args = material.clone();
    let laying = Laying::of(settings);
    args["randomize"] = laying.randomize.into();
    args["multimap"] = laying.multimap.into();
    // a triplanar puts a UVW Map on the object only when its button is lit too
    args["uvw_map"] = laying.uvw.into();
    args["target"] = target.into();
    args["existing"] = existing.into();
    args["routed"] = true.into();
    args
}

pub fn apply_materials(settings: &Settings, items: Vec<Value>) -> Value {
    let laying = Laying::of(settings);
    json!({"items": items, "randomize": laying.randomize, "multimap": laying.multimap, "existing": "use"})
}

pub fn add_textures(textures: &[Texture], target: &str) -> Value {
    let files: Vec<String> = textures.iter().map(|t| text(&t.path)).collect();
    let roles: Vec<&str> = files.iter().map(|f| surfaces::guess_role(f.rsplit('\\').next().unwrap_or(f))).collect();
    json!({"files": files, "roles": roles, "target": target})
}

/// `None` when the folders have no shader that reads it.
pub fn apply_interior(settings: &Settings, room: &Room, target: &str) -> Option<Value> {
    let light = light(settings);
    let depth = option(settings, "depth").and_then(Value::as_i64).unwrap_or(-1);
    Some(json!({
        "name": room.name,
        "exr": text(room.pick(light, resolution(settings))?),
        "osl": text(room.osl.as_deref()?),
        "preview": room.thumb_source(light).map(|p| text(p)).unwrap_or_default(),
        "size_code": room.size.code(),
        "width": room.size.width(),
        "height": interiors::HEIGHT,
        "depth": depth,
        "target": target,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces::{build_materials, testing::listing};

    fn oak() -> Material {
        let names: &[&str] = &["Oak_basecolor.png", "Oak_normal_directx.png"];
        build_materials(&listing(&[(r"B:\Lib\Vendor\Wood", names)])).remove(0)
    }

    fn settings() -> Settings {
        Settings::load(Path::new("no-such-folder/settings.json"))
    }

    #[test]
    fn a_material_is_remembered_the_same_from_a_drive_and_from_a_server() {
        let mut material = oak();
        assert_eq!(stored_key(&[r"B:\Lib\Vendor".into()], &material).stored, "vendor/wood/oak|pbr");
        material.folder = r"\\SERVER\Lib\Vendor\Wood".into();
        assert_eq!(stored_key(&[r"\\server\lib\vendor\".into()], &material).stored, "vendor/wood/oak|pbr");
        assert_eq!(stored_key(&[r"C:\Other".into()], &material).stored, material.key());
    }

    #[test]
    fn sizes_are_remembered_and_forgotten_and_old_keys_read() {
        let (mut s, material, roots) = (settings(), oak(), [PathBuf::from(r"B:\Lib\Vendor")]);
        assert_eq!((known_size(&s, &roots, &material), size_of(&s, &roots, &material, None)), (None, [100.0; 3]));
        s.data.insert(SIZES.into(), json!({material.key(): [30.0, 60.0]}));
        assert_eq!(saved_size(&s, &roots, &material), Some([30.0, 60.0, 60.0]));
        remember(&mut s, SIZES, &roots, &material, Some(json!([1.0, 2.0, 3.0])));
        assert_eq!(s.data[SIZES], json!({"vendor/wood/oak|pbr": [1.0, 2.0, 3.0]}));
        remember(&mut s, SIZES, &roots, &material, None);
        assert_eq!(s.data[SIZES], json!({}));
    }

    #[test]
    fn the_buttons_are_for_every_material() {
        let mut s = settings();
        assert_eq!(Laying::of(&s).mapping(None), "uv");
        Laying::toggle(&mut s, "uvw");
        assert_eq!(Laying::of(&s).mapping(None), "uvw");
        Laying::toggle(&mut s, "real");
        assert_eq!((Laying::of(&s).uvw, Laying::of(&s).mapping(None)), (false, "realworld"));
        Laying::toggle(&mut s, "triplanar");
        assert_eq!(Laying::of(&s).mapping(Some(Aspect::Square)), "triplanar_real");
        Laying::toggle(&mut s, "real");
        assert_eq!(Laying::of(&s).mapping(Some(Aspect::Square)), "triplanar");
        assert_eq!(Laying::of(&s).mapping(Some(Aspect::Wide)), "triplanar_real");
        assert_eq!(shape(None, Some((4096, 2048))), Some((Aspect::Wide, 2.0)));
        assert_eq!(shape(Some([60.0, 60.0, 60.0]), Some((4096, 2048))), Some((Aspect::Square, 1.0)));
    }

    #[test]
    fn the_size_keeps_the_proportions_of_the_image() {
        let wide = Some((4096, 2048));
        assert_eq!(size_of(&settings(), &[], &oak(), wide), [100.0, 50.0, 50.0]);
        assert_eq!(size_of(&settings(), &[], &oak(), Some((4096, 4080))), [100.0; 3]);
        assert_eq!(resized([100.0; 3], [200.0, 100.0, 100.0], None), [200.0; 3]);
        assert_eq!(resized([100.0, 50.0, 50.0], [30.0, 50.0, 50.0], wide), [30.0, 15.0, 15.0]);
        assert_eq!(resized([100.0; 3], [100.0, 60.0, 100.0], None), [100.0, 60.0, 100.0]); // only X carries the others
        assert_eq!(resized([100.0, 60.0, 100.0], [50.0, 60.0, 100.0], None), [50.0, 60.0, 100.0]);
    }

    #[test]
    fn a_triplanar_asks_for_a_uvw_map_only_when_it_is_lit() {
        let (mut s, material, roots) = (settings(), oak(), [PathBuf::from(r"B:\Lib\Vendor")]);
        let asked = |s: &Settings| {
            let args = apply_material(s, &material_args(s, &roots, &material, None), "selection", "new");
            (args["mapping"].clone(), args["uvw_map"].clone())
        };
        Laying::toggle(&mut s, "triplanar");
        assert_eq!(asked(&s), (json!("triplanar"), json!(false)));
        Laying::toggle(&mut s, "uvw");
        assert_eq!(asked(&s), (json!("triplanar"), json!(true)));
        Laying::toggle(&mut s, "real"); // turns UVW Map off
        assert_eq!(asked(&s), (json!("triplanar_real"), json!(false)));
    }

    #[test]
    fn a_request_carries_the_maps_and_the_options() {
        let (mut s, material, roots) = (settings(), oak(), [PathBuf::from(r"B:\Lib\Vendor")]);
        Laying::toggle(&mut s, "randomize");
        let args = apply_material(&s, &material_args(&s, &roots, &material, None), "cursor", "new");
        assert_eq!(args["maps"]["color"], json!(r"B:\Lib\Vendor\Wood\Oak_basecolor.png"));
        assert_eq!(args["maps"]["normaldx"], json!(r"B:\Lib\Vendor\Wood\Oak_normal_directx.png"));
        assert_eq!((&args["randomize"], &args["multimap"], &args["routed"]), (&json!(true), &json!(false), &json!(true)));
        let texture = Texture { name: "a_roughness".into(), folder: r"L:\".into(), path: r"L:\a_roughness.jpg".into(), mtime: 0 };
        let args = add_textures(&[texture], "slate");
        assert_eq!((&args["roles"], &args["target"]), (&json!(["data"]), &json!("slate")));
        set_resolution(&mut s, Res::K(4));
        assert_eq!(resolution(&s), Res::K(4));
        set_resolution(&mut s, Res::Lowest);
        assert_eq!(resolution(&s), Res::Lowest);
    }
}
