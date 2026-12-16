// SPDX-License-Identifier: GPL-3.0-or-later
//! OpenLibrary's own settings: `settings.json` in its settings folder
//! (`%APPDATA%\Open3D\OpenLibrary`, from [`crate::open3d_settings::app_settings_dir`]).
//!
//! The file is kept as JSON values, so that keys this version does not know (written by a newer one, or by the
//! Python version it replaces) are kept as they are. The defaults fill in what the file lacks.

pub mod workspace;

use crate::library::{is_under, norm_key};
use crate::maxfile::Engine;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The renderers whose models are shown, by [`Engine::key`]; personal. Without it, all of them.
pub const ENGINES: &str = "engines";
pub const FILE_NAME: &str = "settings.json";
/// The kinds of tab: models, and the three kinds of surface.
pub const KINDS: [&str; 5] = ["models", "materials", "textures", "interiors", "hdri"];
/// What a tab shows when it opens: favourites and the rest, favourites only, or everything.
pub const SHOW_MODES: [&str; 3] = ["both", "favorites", "all"];

/// The defaults; a file's own values go on top of them.
pub fn defaults() -> Map<String, Value> {
    let value = json!({
        "libraries": [
            {"name": "Models", "kind": "models", "paths": []},
            {"name": "Materials", "kind": "materials", "paths": []},
            {"name": "Textures", "kind": "textures", "paths": []},
        ],
        "current_library": 0,
        "show_info_bar": true,
        "always_on_top": false,
        "thumb_size": 160,
        "include_subfolders": true,
        "import": {
            "group": true,
            "layer_mode": "asset",
            "object_dups": "autorename",
            "material_dups": "scene",
            "import_lights": false,
            "import_cameras": false,
            "place_on_surface": true,
            "place_multiple": true,
            "proxy_mode": "single",
            "proxy_location": "asset",
            "proxy_custom_dir": "",
            "proxy_display": "preview",
            "missing_engine": "ask",
            "relink_on_import": true,
            "relink_dirs": [],
        },
        "catalog": {"maps_folder": "z-maps", "last_dir": ""},
        "preview": {"size": 512, "method": "render", "margin": 1.15, "elevation": 20.0, "azimuth": 35.0},
    });
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// `data` on top of `base`; objects are merged key by key, anything else is replaced.
fn merge(mut base: Map<String, Value>, data: Map<String, Value>) -> Map<String, Value> {
    for (key, value) in data {
        match (base.get_mut(&key), value) {
            (Some(Value::Object(mine)), Value::Object(theirs)) => {
                let merged = merge(std::mem::take(mine), theirs);
                *mine = merged;
            }
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
    base
}

/// The folders of a tab that are not shown in it, nor read.
pub const HIDDEN: &str = "hidden";
/// The folders left open in the tree of each tab, by its name. Of this computer.
const TREE_OPEN: &str = "tree_open";

/// Tabs from any version of the file: the old `[{"name", "path"}]` becomes folders of a models tab.
pub fn migrate_libraries(libraries: Option<&Value>) -> Value {
    let default = || defaults().remove("libraries").unwrap_or(Value::Array(Vec::new()));
    let Some(Value::Array(list)) = libraries else { return default() };
    let mut out: Vec<Map<String, Value>> = Vec::new();
    let mut loose: Vec<Value> = Vec::new();
    for lib in list.iter().filter_map(Value::as_object) {
        if let Some(paths) = lib.get("paths") {
            let mut entry = Map::new();
            let name = lib.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).unwrap_or("Library");
            entry.insert("name".into(), name.into());
            let kind = lib.get("kind").and_then(Value::as_str).filter(|k| KINDS.contains(k)).unwrap_or("models");
            entry.insert("kind".into(), kind.into());
            let paths: Vec<Value> =
                paths.as_array().map(|p| p.iter().filter(|v| v.as_str().is_some_and(|s| !s.is_empty())).cloned().collect()).unwrap_or_default();
            entry.insert("paths".into(), Value::Array(paths));
            if let Some(show) = lib.get("show").and_then(Value::as_str).filter(|s| SHOW_MODES.contains(s)) {
                entry.insert("show".into(), show.into());
            }
            for key in ["tree_fav", "tree_all"] {
                if let Some(flag) = lib.get(key).and_then(Value::as_bool) {
                    entry.insert(key.into(), flag.into());
                }
            }
            let hidden: Vec<Value> = lib.get(HIDDEN).and_then(Value::as_array).into_iter().flatten().filter(|v| v.is_string()).cloned().collect();
            if !hidden.is_empty() {
                entry.insert(HIDDEN.into(), Value::Array(hidden));
            }
            out.push(entry);
        } else if let Some(path) = lib.get("path").filter(|p| p.as_str().is_some_and(|s| !s.is_empty())) {
            loose.push(path.clone());
        }
    }
    if !loose.is_empty() {
        if !out.iter().any(|l| l.get("kind").and_then(Value::as_str) == Some("models")) {
            if out.is_empty() {
                out = default().as_array().into_iter().flatten().filter_map(|v| v.as_object().cloned()).collect();
            }
            if !out.iter().any(|l| l.get("kind").and_then(Value::as_str) == Some("models")) {
                let mut models = Map::new();
                models.insert("name".into(), "Models".into());
                models.insert("kind".into(), "models".into());
                models.insert("paths".into(), Value::Array(Vec::new()));
                out.insert(0, models);
            }
        }
        let models = out.iter_mut().find(|l| l.get("kind").and_then(Value::as_str) == Some("models"));
        if let Some(Value::Array(paths)) = models.and_then(|m| m.get_mut("paths")) {
            for path in loose {
                if !paths.contains(&path) {
                    paths.push(path);
                }
            }
        }
    }
    Value::Array(out.into_iter().map(Value::Object).collect())
}

fn read(path: &Path) -> Result<Map<String, Value>, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    // A file saved by Notepad or PowerShell may start with a byte order mark: it is not part of the JSON.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let Value::Object(data) = serde_json::from_slice::<Value>(bytes).map_err(|e| e.to_string())? else {
        return Err("not a JSON object".into());
    };
    let mut data = merge(defaults(), data);
    let libraries = migrate_libraries(data.get("libraries"));
    data.insert("libraries".into(), libraries);
    Ok(data)
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// The settings, as read from their file.
pub struct Settings {
    pub path: PathBuf,
    pub data: Map<String, Value>,
    /// What the file held when it was last read or written, to tell what this copy changed.
    synced: Map<String, Value>,
    disk: Option<(SystemTime, u64)>,
    /// The workspace's file.
    shared: workspace::Shared,
}

impl Settings {
    /// Reads the settings. A file that cannot be read gives way to the copy of the save before
    /// (`settings.json.bak`); with neither, the defaults.
    pub fn load(path: &Path) -> Self {
        let tries = if path.exists() { vec![path.to_path_buf(), sibling(path, ".bak")] } else { vec![path.to_path_buf()] };
        let data = tries.iter().find_map(|p| read(p).ok()).unwrap_or_else(|| {
            let mut data = defaults();
            let libraries = migrate_libraries(data.get("libraries"));
            data.insert("libraries".into(), libraries);
            data
        });
        let mut settings = Self { path: path.to_path_buf(), synced: data.clone(), data, disk: stamp(path), shared: workspace::Shared::default() };
        settings.load_shared();
        settings
    }

    /// Writes the settings without undoing what another OpenLibrary saved meanwhile: if the file changed
    /// since it was read, this copy starts from it and writes on top only the keys it changed itself. The
    /// file is written whole into a new file that then takes its place, and the old one stays as `.bak`.
    pub fn save(&mut self) -> Result<(), String> {
        let disk = read(&self.path).ok();
        if let Some(mut theirs) = disk.clone()
            && stamp(&self.path) != self.disk
        {
            let keys: Vec<String> = self.data.keys().chain(self.synced.keys()).cloned().collect();
            for key in keys {
                let mine = self.data.get(&key);
                if mine != self.synced.get(&key) {
                    match mine {
                        Some(value) => {
                            theirs.insert(key, value.clone());
                        }
                        None => {
                            theirs.remove(&key);
                        }
                    }
                }
            }
            self.data = theirs;
        }
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_vec_pretty(&self.data).map_err(|e| e.to_string())?;
        let tmp = sibling(&self.path, ".tmp");
        fs::write(&tmp, text).map_err(|e| e.to_string())?;
        if disk.is_some() {
            let _ = fs::copy(&self.path, sibling(&self.path, ".bak")); // a missing backup only loses the backup
        }
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        self.synced = self.data.clone();
        self.disk = stamp(&self.path);
        self.save_shared();
        Ok(())
    }

    /// The tabs, each a JSON object with `name`, `kind` and `paths`.
    pub fn libraries(&self) -> &[Value] {
        self.data.get("libraries").and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }

    /// The index of the tab shown, within the tabs there are.
    pub fn current_library(&self) -> usize {
        let count = self.libraries().len();
        let index = self.data.get("current_library").and_then(Value::as_u64).unwrap_or(0) as usize;
        index.min(count.saturating_sub(1))
    }

    /// The folders of a tab.
    pub fn library_paths(&self, index: usize) -> Vec<PathBuf> {
        self.libraries()
            .get(index)
            .and_then(|l| l.get("paths"))
            .and_then(Value::as_array)
            .map(|p| p.iter().filter_map(Value::as_str).map(PathBuf::from).collect())
            .unwrap_or_default()
    }

    /// The folders of a tab that are not shown in it.
    pub fn tab_hidden(&self, index: usize) -> Vec<PathBuf> {
        let list = self.libraries().get(index).and_then(|l| l.get(HIDDEN)).and_then(Value::as_array);
        list.into_iter().flatten().filter_map(Value::as_str).map(PathBuf::from).collect()
    }

    /// The same, as they are compared.
    pub fn tab_skip(&self, index: usize) -> HashSet<String> {
        self.tab_hidden(index).iter().map(|p| norm_key(p)).collect()
    }

    /// What a tab does not show: the names of every tab, and the folders of every tab and of this one.
    pub fn hidden_in(&self, index: usize) -> (Vec<String>, Vec<PathBuf>) {
        let (names, mut paths) = self.hidden();
        paths.extend(self.tab_hidden(index));
        (names, paths)
    }

    /// Hides a folder in a tab, or shows it again.
    pub fn set_tab_hidden(&mut self, index: usize, path: &Path, hide: bool) {
        let mut list = self.tab_hidden(index);
        list.retain(|p| norm_key(p) != norm_key(path));
        if hide {
            list.push(path.to_path_buf());
        }
        let Some(tab) = self.data.get_mut("libraries").and_then(|l| l.get_mut(index)).and_then(Value::as_object_mut) else { return };
        if list.is_empty() {
            tab.remove(HIDDEN);
        } else {
            tab.insert(HIDDEN.into(), list.iter().map(|p| Value::from(p.display().to_string())).collect());
        }
    }

    fn tab_name(&self, index: usize) -> &str {
        self.libraries().get(index).and_then(|l| l.get("name")).and_then(Value::as_str).unwrap_or_default()
    }

    /// The folders left open in the tree of a tab, or, the first time, those that open: the folder of a tab that has
    /// only one, so that its folders are seen. The rest are closed.
    pub fn tree_open(&self, index: usize) -> HashSet<String> {
        let roots: HashSet<String> = self.library_paths(index).iter().map(|r| norm_key(r)).collect();
        let saved = self.data.get(TREE_OPEN).and_then(|t| t.get(self.tab_name(index))).and_then(Value::as_array);
        if let Some(saved) = saved {
            let open: HashSet<String> =
                saved.iter().filter_map(Value::as_str).filter(|f| is_under(&roots, Path::new(f))).map(str::to_string).collect();
            // with other folders in the tab since, it is the first time again
            if saved.is_empty() || !open.is_empty() {
                return open;
            }
        }
        if roots.len() == 1 { roots } else { HashSet::new() }
    }

    pub fn set_tree_open(&mut self, index: usize, open: &HashSet<String>) {
        let name = self.tab_name(index).to_string();
        let mut open: Vec<&String> = open.iter().collect();
        open.sort();
        let all = self.data.entry(TREE_OPEN).or_insert_with(|| json!({}));
        if !all.is_object() {
            *all = json!({});
        }
        if let Some(all) = all.as_object_mut() {
            all.insert(name, json!(open));
        }
    }

    /// The hidden folders of the tree: names (with wildcards) and paths.
    pub fn hidden(&self) -> (Vec<String>, Vec<PathBuf>) {
        let hidden = self.data.get("hidden_folders");
        let list = |key: &str| -> Vec<String> {
            hidden
                .and_then(|h| h.get(key))
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default()
        };
        (list("names"), list("paths").into_iter().map(PathBuf::from).collect())
    }

    /// Hides the folders of this name in the tree.
    pub fn hide_name(&mut self, name: &str) {
        if !self.hidden().0.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            self.hide("names", name);
        }
    }

    /// The names to hide, as they are written: separated by commas.
    pub fn set_hidden_names(&mut self, text: &str) {
        let names: Vec<&str> = text.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
        let paths: Vec<String> = self.hidden().1.iter().map(|p| p.display().to_string()).collect();
        self.data.insert("hidden_folders".into(), json!({"names": names, "paths": paths}));
    }

    /// Shows again the folders of a name, or a folder; all of them for neither.
    pub fn show_hidden(&mut self, name: Option<&str>, path: Option<&Path>) {
        let (mut names, mut paths) = self.hidden();
        match (name, path) {
            (None, None) => (names, paths) = (Vec::new(), Vec::new()),
            _ => {
                names.retain(|n| name.is_none_or(|x| !n.eq_ignore_ascii_case(x)));
                paths.retain(|p| path.is_none_or(|x| p != x));
            }
        }
        let paths: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
        self.data.insert("hidden_folders".into(), json!({"names": names, "paths": paths}));
    }

    /// Shows everything in a tab again: the names and folders of every tab, and its own.
    pub fn show_all_hidden(&mut self, index: usize) {
        self.show_hidden(None, None);
        if let Some(tab) = self.data.get_mut("libraries").and_then(|l| l.get_mut(index)).and_then(Value::as_object_mut) {
            tab.remove(HIDDEN);
        }
    }

    fn hide(&mut self, list: &str, value: &str) {
        let hidden = self.data.entry("hidden_folders").or_insert_with(|| json!({}));
        if !hidden.is_object() {
            *hidden = json!({});
        }
        if let Some(list) = hidden.as_object_mut().and_then(|h| h.entry(list).or_insert_with(|| json!([])).as_array_mut()) {
            list.push(value.into());
        }
    }
}

/// Brings the settings of the Python version over, once: when there is no `settings.json` in `new_dir` yet and
/// `old_dir` has one, it is copied (whole, into a new file that then takes its name). The old folder is never
/// changed. Returns whether a file was copied.
pub fn carry_over_old_settings(old_dir: &Path, new_dir: &Path) -> Result<bool, String> {
    let old = old_dir.join(FILE_NAME);
    let new = new_dir.join(FILE_NAME);
    if new.exists() || !old.is_file() {
        return Ok(false);
    }
    fs::create_dir_all(new_dir).map_err(|e| e.to_string())?;
    let tmp = sibling(&new, ".tmp");
    fs::copy(&old, &tmp).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &new).map_err(|e| e.to_string())?;
    Ok(true)
}

impl Settings {
    /// The renderers whose models are shown: all of them when none is left.
    pub fn engines(&self) -> Vec<Engine> {
        let keys = self.data.get(ENGINES).and_then(Value::as_array);
        let list: Vec<Engine> = keys.into_iter().flatten().filter_map(Value::as_str).filter_map(Engine::from_key).collect();
        if list.is_empty() { Engine::ALL.into() } else { Engine::ALL.into_iter().filter(|e| list.contains(e)).collect() }
    }

    pub fn set_engines(&mut self, engines: &[Engine]) {
        if engines.len() == Engine::ALL.len() {
            self.data.remove(ENGINES); // one that a later version knows is shown too
        } else {
            self.data.insert(ENGINES.into(), engines.iter().map(|e| e.key()).collect());
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_renderers_shown_are_all_until_some_are_chosen() {
        let mut s = Settings::load(Path::new("no-such-folder/settings.json"));
        assert_eq!(s.engines(), Engine::ALL);
        s.set_engines(&[Engine::Corona]);
        assert_eq!((s.engines(), &s.data[ENGINES]), (vec![Engine::Corona], &json!(["corona"])));
        s.set_engines(&Engine::ALL);
        assert!(!s.data.contains_key(ENGINES));
    }

    use super::*;

    #[test]
    fn a_hidden_name_is_added_once() {
        let mut settings = Settings::load(Path::new("no-such-folder/settings.json"));
        settings.hide_name("z-maps");
        settings.hide_name("Z-Maps");
        assert_eq!(settings.hidden().0.iter().filter(|n| n.eq_ignore_ascii_case("z-maps")).count(), 1);
    }

    #[test]
    fn a_tab_hides_its_own_folders() {
        let mut settings = Settings::load(Path::new("no-such-folder/settings.json"));
        let tabs = json!([{"name": "A", "kind": "models", "paths": ["X:\\A"]}, {"name": "B", "kind": "models", "paths": ["X:\\A"], "hidden": ["X:\\A\\old", 3]}]);
        settings.data.insert("libraries".into(), migrate_libraries(Some(&tabs)));
        assert_eq!(settings.tab_hidden(1), [PathBuf::from("X:\\A\\old")]);
        settings.set_tab_hidden(0, Path::new("X:\\A\\new"), true);
        settings.set_tab_hidden(0, Path::new("x:\\a\\NEW"), true);
        assert_eq!((settings.tab_hidden(0).len(), settings.tab_hidden(1).len()), (1, 1));
        assert!(settings.tab_skip(0).contains("x:\\a\\new"));
        settings.set_tab_hidden(0, Path::new("X:\\A\\new"), false);
        assert!(settings.libraries()[0].get(HIDDEN).is_none());
        settings.show_all_hidden(1);
        assert_eq!(settings.hidden_in(1), (Vec::new(), Vec::new()));
    }

    #[test]
    fn the_tree_opens_as_it_was_left() {
        let mut settings = Settings::load(Path::new("no-such-folder/settings.json"));
        let tabs = |paths: Value| json!([{"name": "A", "kind": "models", "paths": paths}]);
        settings.data.insert("libraries".into(), tabs(json!(["X:\\A"])));
        assert_eq!(settings.tree_open(0), HashSet::from(["x:\\a".to_string()])); // one folder: its folders are seen
        settings.set_tree_open(0, &HashSet::new());
        assert!(settings.tree_open(0).is_empty());
        let open = HashSet::from(["x:\\a".to_string(), "x:\\a\\b".to_string()]);
        settings.set_tree_open(0, &open);
        assert_eq!(settings.tree_open(0), open);
        settings.data.insert("libraries".into(), tabs(json!(["X:\\C"]))); // other folders: the first time again
        assert_eq!(settings.tree_open(0), HashSet::from(["x:\\c".to_string()]));
        settings.data.insert("libraries".into(), tabs(json!(["X:\\C", "X:\\D"])));
        assert!(settings.tree_open(0).is_empty());
    }

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("openlibrary-settings-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn old_libraries_become_a_models_tab() {
        let out = migrate_libraries(Some(&json!([{"name": "Studio", "path": "N:\\Lib"}, {"name": "Home", "path": "D:\\Lib"}])));
        let models = out.as_array().unwrap().iter().find(|l| l["kind"] == "models").unwrap();
        assert_eq!(models["paths"], json!(["N:\\Lib", "D:\\Lib"]));
        let kept = migrate_libraries(Some(
            &json!([{"name": "Wood", "kind": "materials", "paths": ["", "M:\\Wood"], "show": "favorites", "tree_fav": true}]),
        ));
        assert_eq!(kept, json!([{"name": "Wood", "kind": "materials", "paths": ["M:\\Wood"], "show": "favorites", "tree_fav": true}]));
        let odd = migrate_libraries(Some(&json!([{"name": "", "kind": "rockets", "paths": [], "show": "nope"}])));
        assert_eq!(odd, json!([{"name": "Library", "kind": "models", "paths": []}]));
        assert_eq!(migrate_libraries(Some(&json!("broken"))).as_array().unwrap().len(), 3);
    }

    #[test]
    fn settings_round_trip_and_keep_unknown_keys() {
        let dir = Scratch::new("roundtrip");
        let path = dir.0.join(FILE_NAME);
        fs::write(&path, r#"{"thumb_size": 200, "from_python": {"x": 1}, "import": {"group": false}}"#).unwrap();
        let mut settings = Settings::load(&path);
        assert_eq!(settings.data["thumb_size"], 200);
        assert_eq!(settings.data["import"]["group"], false);
        assert_eq!(settings.data["import"]["layer_mode"], "asset"); // a default fills what the file lacks
        settings.data.insert("always_on_top".into(), true.into());
        settings.save().unwrap();
        let again = Settings::load(&path);
        assert_eq!(again.data["always_on_top"], true);
        assert_eq!(again.data["from_python"], json!({"x": 1}));
    }

    #[test]
    fn two_copies_do_not_undo_each_other() {
        let dir = Scratch::new("two");
        let path = dir.0.join(FILE_NAME);
        let mut first = Settings::load(&path);
        first.save().unwrap();
        let mut second = Settings::load(&path);
        let mut a = Settings::load(&path);
        a.data["libraries"][0]["paths"] = json!(["X:\\Models"]);
        a.save().unwrap();
        // the second copy still has the old tabs in memory; it changes something else
        std::thread::sleep(std::time::Duration::from_millis(20));
        second.data.insert("thumb_size".into(), 222.into());
        second.save().unwrap();
        let disk = Settings::load(&path);
        assert_eq!(disk.data["libraries"][0]["paths"], json!(["X:\\Models"]));
        assert_eq!(disk.data["thumb_size"], 222);
        assert_eq!(second.data["libraries"][0]["paths"], json!(["X:\\Models"]));
    }

    #[test]
    fn a_file_with_a_byte_order_mark_is_read() {
        let dir = Scratch::new("bom");
        let path = dir.0.join(FILE_NAME);
        fs::write(&path, b"\xEF\xBB\xBF{\"thumb_size\": 210}").unwrap();
        assert_eq!(Settings::load(&path).data["thumb_size"], 210);
    }

    #[test]
    fn a_broken_file_gives_way_to_its_backup() {
        let dir = Scratch::new("backup");
        let path = dir.0.join(FILE_NAME);
        let mut settings = Settings::load(&path);
        settings.data.insert("thumb_size".into(), 180.into());
        settings.save().unwrap();
        settings.data.insert("thumb_size".into(), 190.into());
        settings.save().unwrap(); // the .bak holds 180
        fs::write(&path, b"{ broken").unwrap();
        assert_eq!(Settings::load(&path).data["thumb_size"], 180);
        fs::remove_file(sibling(&path, ".bak")).unwrap();
        assert_eq!(Settings::load(&path).data["thumb_size"], 160); // neither: the defaults
    }

    #[test]
    fn the_current_tab_and_its_folders() {
        let dir = Scratch::new("tabs");
        let path = dir.0.join(FILE_NAME);
        fs::write(
            &path,
            r#"{"current_library": 9, "libraries": [{"name": "A", "kind": "models", "paths": ["X:\\A"]}],
            "hidden_folders": {"names": ["z-*"], "paths": ["X:\\A\\old"]}}"#,
        )
        .unwrap();
        let settings = Settings::load(&path);
        assert_eq!(settings.current_library(), 0);
        assert_eq!(settings.library_paths(0), [PathBuf::from("X:\\A")]);
        assert!(settings.library_paths(3).is_empty());
        assert_eq!(settings.hidden(), (vec!["z-*".to_string()], vec![PathBuf::from("X:\\A\\old")]));
    }

    #[test]
    fn the_old_settings_are_carried_over_once() {
        let dir = Scratch::new("carry");
        let (old, new) = (dir.0.join("old"), dir.0.join("new"));
        assert_eq!(carry_over_old_settings(&old, &new), Ok(false)); // nothing to carry
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join(FILE_NAME), r#"{"thumb_size": 140}"#).unwrap();
        assert_eq!(carry_over_old_settings(&old, &new), Ok(true));
        assert_eq!(Settings::load(&new.join(FILE_NAME)).data["thumb_size"], 140);
        fs::write(old.join(FILE_NAME), r#"{"thumb_size": 120}"#).unwrap();
        assert_eq!(carry_over_old_settings(&old, &new), Ok(false)); // the new file is never touched
        assert_eq!(Settings::load(&new.join(FILE_NAME)).data["thumb_size"], 140);
        assert!(old.join(FILE_NAME).is_file()); // the old one stays
    }
}
