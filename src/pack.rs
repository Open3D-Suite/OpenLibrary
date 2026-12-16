// SPDX-License-Identifier: GPL-3.0-or-later
//! Cataloguing a pack: a download with many models, each of which keeps its name and its image.
//!
//! ```text
//! Trees\VOL.046\Catalpa 01_corona.max    each model (with _corona / _vray when it is left for both)
//! Trees\VOL.046\Catalpa 01_vray.max
//! Trees\VOL.046\Catalpa 01.jpg           its own image
//! Trees\VOL.046\Maps\...                 the textures of them all, once
//! ```

use crate::catalog::{Bucket, Item, Plan, clean_name, engine_of, extension, is_map, is_maps_folder, stem};
use crate::library::{MAX_EXT, split_engine_suffix};
use crate::maxfile::Engine;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The folder of the textures, inside that of the pack.
pub const MAPS: &str = "Maps";

/// The words of a file name that tell no model from another: the renderer, the version and the program.
const NOISE: [&str; 16] =
    ["corona", "vray", "v", "ray", "fstorm", "cr", "vr", "max", "3dsmax", "3ds", "3dmax", "render", "version", "standard", "scanline", "converted"];

/// What a `.max` is of, without renderer or year: `Sofa_2016_vray` and `sofa corona` are the same model.
fn model_key(name: &str) -> String {
    let low = stem(name).to_lowercase();
    let year = |w: &str| w.strip_prefix("max").unwrap_or(w).parse::<u32>().is_ok_and(|n| (2000..2040).contains(&n));
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !NOISE.contains(w) && !year(w)).collect();
    words.join(" ")
}

/// The name of the model of a file: its own without its renderer.
fn model_name(item: &Item) -> &str {
    split_engine_suffix(stem(&item.name)).0
}

/// Whether a download is a pack: several models, not the versions of one. Four names are; two or three, when each has
/// an image of its own.
pub fn is_pack(items: &[Item]) -> bool {
    let models: HashSet<String> = items.iter().filter(|i| i.is_max()).map(|i| model_key(&i.name)).collect();
    let images: HashSet<String> = items.iter().filter(|i| i.is_image()).map(|i| model_key(&i.name)).collect();
    models.len() >= 4 || (models.len() >= 2 && models.is_subset(&images))
}

/// Whether a folder's name says it holds pictures to look at, not maps.
fn is_preview_folder(rel: &str) -> bool {
    const WORDS: [&str; 8] = ["preview", "previews", "thumbnail", "thumbnails", "thumb", "thumbs", "render", "renders"];
    rel.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| WORDS.contains(&w))
}

/// GrowFX scenes are the plants to grow again, not the ones to use.
fn is_growfx(rel: &str) -> bool {
    rel.to_lowercase().contains("growfx")
}

/// A folder of the download with `.max` files: packs bring one per renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub rel: String,
    pub count: usize,
    pub engine: Engine,
}

/// The folders with `.max` files, in order.
pub fn sources(items: &[(&Item, Engine)]) -> Vec<Source> {
    let mut found: BTreeMap<&str, Vec<Engine>> = BTreeMap::new();
    for (item, engine) in items.iter().filter(|(i, _)| i.is_max()) {
        found.entry(&item.rel).or_default().push(*engine);
    }
    let most = |engines: &[Engine]| {
        let count = |e: &Engine| engines.iter().filter(|x| *x == e).count();
        [Engine::Other, Engine::Arnold, Engine::FStorm, Engine::VRay, Engine::Corona].into_iter().max_by_key(count).unwrap_or(Engine::Other)
    };
    found.into_iter().map(|(rel, engines)| Source { rel: rel.to_string(), count: engines.len(), engine: most(&engines) }).collect()
}

/// The folders proposed: those of a renderer the app knows, or else any; GrowFX ones only when there is nothing more.
fn chosen(sources: &[Source]) -> HashSet<String> {
    let pick = |test: &dyn Fn(&Source) -> bool| -> HashSet<String> { sources.iter().filter(|s| test(s)).map(|s| s.rel.clone()).collect() };
    let known = pick(&|s| !is_growfx(&s.rel) && s.engine != Engine::Other);
    let meshes = if known.is_empty() { pick(&|s| !is_growfx(&s.rel)) } else { known };
    if meshes.is_empty() { pick(&|_| true) } else { meshes }
}

/// The proposed share: the `.max` of the folders chosen, the best image of each model, and the maps; not the
/// thumbnails that came again, nor the sheets that show several models.
pub fn guess(items: &[(&Item, Engine)]) -> Vec<Bucket> {
    let chosen = chosen(&sources(items));
    let models: HashSet<String> = items.iter().filter(|(i, _)| i.is_max()).map(|(i, _)| model_name(i).to_lowercase()).collect();
    let max_folders: HashSet<&str> = items.iter().filter(|(i, _)| i.is_max()).map(|(i, _)| i.rel.as_str()).collect();
    let has_maps = items.iter().any(|(i, _)| i.is_image() && is_maps_folder(&i.rel));
    // the largest image called like the model; of the same size, the first
    let mut best: HashMap<String, (u64, usize)> = HashMap::new();
    for (n, (item, _)) in items.iter().enumerate() {
        let name = model_name(item).to_lowercase();
        if item.is_image() && !is_maps_folder(&item.rel) && models.contains(&name) && best.get(&name).is_none_or(|(size, _)| item.size > *size) {
            best.insert(name, (item.size, n));
        }
    }
    let previews: HashSet<usize> = best.into_values().map(|(_, n)| n).collect();
    let share = |(n, (item, _)): (usize, &(&Item, Engine))| {
        let in_maps = is_maps_folder(&item.rel);
        // beside the maps folder there may be covers and sheets; beside the .max, textures
        let shown = || models.contains(&model_name(item).to_lowercase()) || (has_maps && !max_folders.contains(item.rel.as_str()));
        if item.is_max() {
            if chosen.contains(&item.rel) { Bucket::Max } else { Bucket::Skip }
        } else if previews.contains(&n) {
            Bucket::Preview
        } else if !is_map(item)
            || item.name.starts_with("._")
            || (!in_maps && is_preview_folder(&item.rel))
            || (item.is_image() && !in_maps && shown())
        {
            Bucket::Skip
        } else {
            Bucket::Maps
        }
    };
    items.iter().enumerate().map(share).collect()
}

/// The material libraries of the maker, one per renderer: with them a model is left for a renderer it did not come in.
pub fn libraries<'a>(items: impl Iterator<Item = &'a Item>) -> HashMap<Engine, PathBuf> {
    let mut out = HashMap::new();
    for item in items.filter(|i| i.ext == "mat") {
        let engine = engine_of(&item.name, Engine::Other);
        if engine != Engine::Other {
            out.entry(engine).or_insert_with(|| item.path.clone());
        }
    }
    out
}

/// The number after "vol" or "volume" in a name: (where it starts, where it ends, the number).
fn volume(name: &str) -> Option<(usize, usize, u32)> {
    let low = name.to_ascii_lowercase();
    let after = low.find("vol")? + 3;
    let rest = low[after..].strip_prefix("ume").unwrap_or(&low[after..]);
    let start = low.len() - rest.trim_start_matches([' ', '.', '_', '-']).len();
    let end = low[start..].find(|c: char| !c.is_ascii_digit()).map_or(low.len(), |n| start + n);
    Some((start, end, low[start..end].parse().ok()?))
}

/// The name for the folder of a pack: like its neighbours when they are numbered (`VOL.045` → `VOL.046`), or else the
/// download's.
pub fn folder_name(download: &str, neighbours: &[&str]) -> String {
    let name = clean_name(download);
    let Some((_, _, number)) = volume(&name) else { return name };
    let mut styles: HashMap<(&str, usize), usize> = HashMap::new();
    for neighbour in neighbours {
        if let Some((start, end, _)) = volume(neighbour)
            && end == neighbour.len()
        {
            *styles.entry((&neighbour[..start], end - start)).or_default() += 1;
        }
    }
    match styles.into_iter().filter(|(_, count)| *count > 1).max_by_key(|((prefix, width), count)| (*count, *width, *prefix)) {
        Some(((prefix, width), _)) => format!("{prefix}{number:0width$}"),
        None => name,
    }
}

/// Where the version of a model for a renderer comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Came,
    /// Made with the materials its maker left for that renderer.
    Library,
    /// Made from the V-Ray one by the Corona Converter.
    Converted,
}

/// How a renderer can be had, if it can, for what came in some others.
pub fn origin(came: &[Engine], libraries: &HashMap<Engine, PathBuf>, engine: Engine) -> Option<From> {
    if came.contains(&engine) {
        Some(From::Came)
    } else if came.is_empty() {
        None
    } else if libraries.contains_key(&engine) {
        Some(From::Library)
    } else {
        (engine == Engine::Corona && came.contains(&Engine::VRay)).then_some(From::Converted)
    }
}

/// What is to be catalogued.
pub struct Request<'a> {
    /// The folder of the pack.
    pub dest: &'a Path,
    pub items: &'a [(&'a Item, Engine, Bucket)],
    pub maps_folder: &'a str,
    /// The renderers each model is left for, when it can be.
    pub engines: &'a [Engine],
    pub clean_layers: bool,
}

/// What a pack leaves in the library.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackPlan {
    pub plan: Plan,
    pub models: usize,
    /// Those without an image of their own.
    pub bare: usize,
    /// About what it will take, in bytes.
    pub size: u64,
}

/// A model with its `.max`.
struct Model<'a> {
    title: String,
    /// The name its image goes by.
    name: &'a str,
    files: Vec<(&'a Item, Engine)>,
}

/// The models, in the order they came. One of the same name and renderer as another (two folders of a pack may call
/// them the same) is a model of its own, with a number.
fn models<'a>(items: &[(&'a Item, Engine, Bucket)]) -> Vec<Model<'a>> {
    let mut out: Vec<Model<'a>> = Vec::new();
    for (item, engine, _) in items.iter().filter(|(i, _, b)| *b == Bucket::Max && i.is_max()) {
        let name = model_name(item);
        let same: Vec<usize> = (0..out.len()).filter(|&i| out[i].name.eq_ignore_ascii_case(name)).collect();
        match same.iter().find(|&&i| out[i].files.iter().all(|(_, e)| e != engine)) {
            Some(&at) => out[at].files.push((item, *engine)),
            None => {
                let number = if same.is_empty() { String::new() } else { format!(" {}", same.len() + 1) };
                out.push(Model { title: format!("{}{number}", clean_name(name)), name, files: vec![(item, *engine)] });
            }
        }
    }
    out
}

pub fn plan(request: &Request<'_>) -> PackPlan {
    let mut out = PackPlan::default();
    out.plan.clean_layers = request.clean_layers;
    let libraries = libraries(request.items.iter().map(|(i, _, _)| *i));
    let mut images: HashMap<String, &Item> = HashMap::new();
    for (item, _, _) in request.items.iter().filter(|(i, _, b)| *b == Bucket::Preview && i.is_image()) {
        images.entry(model_name(item).to_lowercase()).or_insert(item);
    }
    let maps: Vec<PathBuf> = request.items.iter().filter(|(_, _, b)| *b == Bucket::Maps).map(|(i, _, _)| i.path.clone()).collect();
    let folder = Some(clean_name(request.maps_folder)).filter(|f| !f.is_empty()).unwrap_or_else(|| MAPS.to_string());
    let maps_dir = request.dest.join(folder);
    let maps_field = if maps.is_empty() { String::new() } else { maps_dir.display().to_string() };
    for model in models(request.items) {
        let came: Vec<Engine> = model.files.iter().map(|(_, e)| *e).collect();
        let mut versions: Vec<(Engine, From)> = request.engines.iter().filter_map(|e| origin(&came, &libraries, *e).map(|from| (*e, from))).collect();
        if versions.is_empty() {
            versions = came.iter().map(|e| (*e, From::Came)).collect(); // none of them can be had: as it came
        }
        let target = |engine: Engine| {
            let suffix = if versions.len() > 1 && engine != Engine::Other { format!("_{}", engine.key()) } else { String::new() };
            request.dest.join(format!("{}{suffix}.{MAX_EXT}", model.title))
        };
        // the rest are made from the V-Ray one, which the converter needs, or from the first
        let base = model.files.iter().position(|(_, e)| *e == Engine::VRay).unwrap_or(0);
        for (n, (item, engine)) in model.files.iter().enumerate() {
            let mut line: Vec<String> = Vec::new();
            let mut read = item.path.clone();
            if versions.contains(&(*engine, From::Came)) {
                let dst = target(*engine);
                out.plan.ops.push((item.path.clone(), dst.clone()));
                out.plan.max_dsts.push(dst.clone());
                out.size += item.size;
                line.extend([dst.display().to_string(), engine.key().to_string(), String::new()]);
                read = dst;
            }
            // the converter changes the scene for good: it goes the last
            let mut made: Vec<&(Engine, From)> = versions.iter().filter(|(_, from)| n == base && *from != From::Came).collect();
            made.sort_by_key(|(_, from)| *from == From::Converted);
            for (engine, from) in made {
                let materials = match (from, libraries.get(engine)) {
                    (From::Library, Some(library)) => library.display().to_string(),
                    _ => "convert".to_string(),
                };
                let dst = target(*engine);
                line.extend([dst.display().to_string(), engine.key().to_string(), materials]);
                out.plan.made.push(dst);
                out.size += item.size;
            }
            if !line.is_empty() {
                let head = [read.display().to_string(), u8::from(request.clean_layers).to_string(), maps_field.clone()];
                out.plan.pack.push(head.into_iter().chain(line).collect());
            }
        }
        match images.get(&model.name.to_lowercase()) {
            Some(image) => {
                out.plan.ops.push((image.path.clone(), request.dest.join(format!("{}.{}", model.title, extension(&image.path)))));
                out.size += image.size;
            }
            None => out.bare += 1,
        }
        out.models += 1;
    }
    let before = out.plan.ops.len();
    out.plan.add_maps(&maps, maps_dir);
    let sizes: HashMap<&Path, u64> = request.items.iter().map(|(i, _, _)| (i.path.as_path(), i.size)).collect();
    out.size += out.plan.ops[before..].iter().filter_map(|(src, _)| sizes.get(src.as_path())).sum::<u64>();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(rel: &str, name: &str, size: u64) -> Item {
        Item { path: Path::new(r"D:\tmp").join(rel).join(name), name: name.into(), rel: rel.into(), ext: extension(Path::new(name)), size }
    }

    /// A pack of trees as they come: V-Ray, with the maker's libraries.
    fn trees() -> Vec<(Item, Engine)> {
        let mut out = Vec::new();
        for n in 1..=4 {
            out.push((item(r"P\Mesh_VRay", &format!("Oak_0{n}.max"), 100), Engine::VRay));
            out.push((item(r"P\Mesh_VRay", &format!("Oak_0{n}.jpg"), 7), Engine::Other));
            out.push((item(r"P\P_Thumbnails", &format!("Oak_0{n}.jpg"), 7), Engine::Other));
        }
        for (rel, name, size) in [
            (r"P\P_Previews", "Oak_01---04.jpg", 50),
            (r"P\P_Maps", "Oak_leaf_albedo.jpg", 30),
            (r"P\matlib", "P_corona.mat", 1),
            (r"P\matlib", "P_standard.mat", 1),
            ("P", "P.pdf", 1),
            ("P", "cover.jpg", 1),
        ] {
            out.push((item(rel, name, size), Engine::Other));
        }
        out
    }

    fn shared(items: &[(Item, Engine)]) -> Vec<(&Item, Engine, Bucket)> {
        let list: Vec<(&Item, Engine)> = items.iter().map(|(i, e)| (i, *e)).collect();
        let buckets = guess(&list);
        list.into_iter().zip(buckets).map(|((i, e), b)| (i, e, b)).collect()
    }

    fn planned(items: &[(Item, Engine)], engines: &[Engine]) -> PackPlan {
        let items = shared(items);
        plan(&Request { dest: Path::new(r"S:\VOL.046"), items: &items, maps_folder: "", engines, clean_layers: false })
    }

    fn first(paths: &[PathBuf], count: usize) -> Vec<String> {
        paths.iter().take(count).map(|p| p.display().to_string().replace(r"S:\VOL.046\", "")).collect()
    }

    const BOTH: [Engine; 2] = [Engine::Corona, Engine::VRay];

    #[test]
    fn a_pack_is_several_models_and_not_the_versions_of_one() {
        let list = |names: &[&str]| -> bool { is_pack(&names.iter().map(|n| item("", n, 1)).collect::<Vec<_>>()) };
        assert!(list(&["a.max", "b.max", "c.max", "d.max"]));
        assert!(list(&["chair.max", "table.max", "chair.jpg", "table.jpg"]));
        assert!(!list(&["chair.max", "table.max", "wood.jpg"]));
        assert!(!list(&["Sofa_2014_vray.max", "Sofa_2016_vray.max", "sofa corona.max", "Sofa max2011.max", "sofa.jpg"]));
    }

    #[test]
    fn each_tree_keeps_its_image_and_the_rest_is_left_out() {
        let trees = trees();
        let list = shared(&trees);
        let of = |bucket: Bucket| -> Vec<String> {
            list.iter().filter(|(_, _, b)| *b == bucket).map(|(i, _, _)| format!("{}\\{}", i.rel, i.name)).collect()
        };
        assert_eq!(of(Bucket::Max).len(), 4);
        assert_eq!(of(Bucket::Preview), (1..=4).map(|n| format!(r"P\Mesh_VRay\Oak_0{n}.jpg")).collect::<Vec<_>>());
        assert_eq!(of(Bucket::Maps), [r"P\P_Maps\Oak_leaf_albedo.jpg"]);
        assert_eq!(of(Bucket::Skip).len(), 4 + 1 + 2 + 2);
    }

    #[test]
    fn both_renderers_are_left_with_the_materials_of_the_maker() {
        let out = planned(&trees(), &BOTH);
        assert_eq!((out.models, out.bare, out.plan.ops.len()), (4, 0, 4 + 4 + 1));
        assert_eq!(first(&out.plan.max_dsts, 1), ["Oak_01_vray.max"]);
        assert_eq!(out.plan.ops[1].1, PathBuf::from(r"S:\VOL.046\Oak_01.jpg"));
        assert_eq!(first(&out.plan.made, 1), ["Oak_01_corona.max"]);
        assert_eq!(out.size, 4 * (100 + 100 + 7) + 30);
        let want = [
            r"S:\VOL.046\Oak_01_vray.max",
            "0",
            r"S:\VOL.046\Maps",
            r"S:\VOL.046\Oak_01_vray.max",
            "vray",
            "",
            r"S:\VOL.046\Oak_01_corona.max",
            "corona",
            r"D:\tmp\P\matlib\P_corona.mat",
        ];
        assert_eq!(out.plan.pack[0], want);
        assert_eq!(out.plan.job().map(|j| (j.function, j.lines.len())), Some(("olib_batchPack", 4)));
    }

    #[test]
    fn one_renderer_alone_takes_the_plain_name() {
        let out = planned(&trees(), &[Engine::Corona]);
        assert!(out.plan.max_dsts.is_empty());
        assert_eq!(first(&out.plan.made, 1), ["Oak_01.max"]);
        assert_eq!(out.plan.pack[0][0], r"D:\tmp\P\Mesh_VRay\Oak_01.max"); // read where it was extracted
        // without a library the converter makes it
        let no_library: Vec<_> = trees().into_iter().filter(|(i, _)| i.ext != "mat").collect();
        assert_eq!(planned(&no_library, &[Engine::Corona]).plan.pack[0][5], "convert");
        let vray = planned(&trees(), &[Engine::VRay]);
        assert_eq!((first(&vray.plan.max_dsts, 1), vray.plan.made.len()), (vec!["Oak_01.max".to_string()], 0));
    }

    #[test]
    fn a_folder_per_renderer_gives_the_two_versions_and_growfx_stays_out() {
        let mut items = Vec::new();
        for n in 1..=4 {
            items.push((item("P_Corona", &format!("Oak_0{n}.max"), 1), Engine::Corona));
            items.push((item("P_VRay", &format!("Oak_0{n}.max"), 1), Engine::VRay));
            items.push((item(r"P_GrowFX\GrowFX_VRay", &format!("Oak_{n}.max"), 1), Engine::VRay));
        }
        let out = planned(&items, &BOTH);
        assert_eq!((out.models, out.bare, out.plan.max_dsts.len(), out.plan.made.len()), (4, 4, 8, 0));
        assert_eq!(first(&out.plan.max_dsts, 2), ["Oak_01_corona.max", "Oak_01_vray.max"]);
        let list: Vec<(&Item, Engine)> = items.iter().map(|(i, e)| (i, *e)).collect();
        let found: Vec<(usize, Engine)> = sources(&list).iter().map(|s| (s.count, s.engine)).collect();
        assert_eq!(found, [(4, Engine::Corona), (4, Engine::VRay), (4, Engine::VRay)]);
    }

    #[test]
    fn a_renderer_the_app_does_not_know_is_replaced_with_the_libraries_or_copied() {
        let mut items: Vec<(Item, Engine)> = (1..=4).map(|n| (item("P_Redshift", &format!("Oak_0{n}.max"), 1), Engine::Other)).collect();
        let as_it_came = planned(&items, &BOTH);
        assert_eq!((first(&as_it_came.plan.max_dsts, 1), as_it_came.plan.made.len()), (vec!["Oak_01.max".to_string()], 0));
        items.push((item("matlib", "P_Corona.mat", 1), Engine::Other));
        items.push((item("matlib", "P_VRay.mat", 1), Engine::Other));
        let out = planned(&items, &BOTH);
        assert_eq!((out.plan.max_dsts.len(), out.plan.made.len()), (0, 8));
    }

    #[test]
    fn two_folders_with_the_same_names_do_not_step_on_each_other() {
        let files = |rel: &'static str| (1..=4).map(move |n| (item(rel, &format!("Oak_0{n}.max"), 1), Engine::VRay));
        let items: Vec<(Item, Engine)> = files("A").chain(files("B")).collect();
        let out = planned(&items, &[Engine::VRay]);
        let dsts: HashSet<&PathBuf> = out.plan.max_dsts.iter().collect();
        assert_eq!((out.models, dsts.len()), (8, 8));
        assert!(dsts.contains(&PathBuf::from(r"S:\VOL.046\Oak_01 2.max")));
    }

    #[test]
    fn the_folder_is_called_like_its_neighbours() {
        let volumes = ["VOL.044", "VOL.045", "VOL.100", "Maxtree - Plant Models Vol.129"];
        assert_eq!(folder_name("MT Plants model vol.46", &volumes), "VOL.046");
        assert_eq!(folder_name("Plants Volume 7", &volumes), "VOL.007");
        assert_eq!(folder_name("MT Plants model vol.46", &["Chairs", "VOL.001"]), "MT Plants model vol.46");
        assert_eq!(folder_name("Volcano chairs 12", &volumes), "Volcano chairs 12");
    }
}
