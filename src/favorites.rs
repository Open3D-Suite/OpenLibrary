// SPDX-License-Identifier: GPL-3.0-or-later
//! The favourites of each person, and what a tab shows of them. Their keys are relative to the root folder, so
//! that they are the same with the library open as a drive or as a server; the Python version's are the same.

use crate::library::norm_key;
use crate::settings::Settings;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

const FAVORITES: &str = "favorites";

/// "root/sub/name" and the suffix; the whole path when it is under no root.
pub fn rel_key(roots: &[PathBuf], full: &str, suffix: &str) -> String {
    for root in roots {
        let root = norm_key(root).trim_end_matches('\\').to_string();
        let base = root.rsplit('\\').next().unwrap_or_default();
        if full == root {
            return format!("{base}/.{suffix}");
        }
        if let Some(rel) = full.strip_prefix(&format!("{root}\\")) {
            return format!("{base}/{}{suffix}", rel.replace('\\', "/"));
        }
    }
    format!("{full}{suffix}")
}

/// What something is remembered by. The tab may come to hold the folder above the one it held (or one inside it), and
/// then the key written is another: what was remembered before is found by the whole path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    /// The one that is written.
    pub stored: String,
    /// The whole path and the suffix, with `/`.
    full: String,
}

impl Key {
    pub fn new(roots: &[PathBuf], full: &str, suffix: &str) -> Self {
        Self { stored: rel_key(roots, full, suffix), full: format!("{}{suffix}", full.replace('\\', "/")) }
    }

    /// The names it would have with another root: the end of its path from each of its folders.
    fn others(&self) -> impl Iterator<Item = &str> {
        let ends = self.full.match_indices('/').filter_map(|(at, _)| self.full.get(at + 1..));
        ends.filter(|end| !end.starts_with('/') && end.contains('/') && *end != self.stored)
    }

    /// What a list remembers of it.
    pub fn find<'a>(&self, list: &'a Map<String, Value>) -> Option<&'a Value> {
        list.get(&self.stored).or_else(|| self.others().find_map(|key| list.get(key)))
    }

    /// Forgets it, whatever root it was written with.
    pub fn forget(&self, list: &mut Map<String, Value>) {
        list.remove(&self.stored);
        for key in self.others() {
            list.remove(key);
        }
    }
}

/// The key of a model.
pub fn model_key(roots: &[PathBuf], asset_key: &str) -> Key {
    Key::new(roots, asset_key, "|model")
}

/// The key of a surface, from its own key and its folder and name.
pub fn surface_key(roots: &[PathBuf], key: &str, folder: &Path, name: &str) -> Key {
    let full = norm_key(&folder.join(name));
    let suffix = key.strip_prefix(&full).unwrap_or_default();
    Key::new(roots, &full, suffix)
}

pub fn is_favorite(settings: &Settings, key: &Key) -> bool {
    let list = settings.data.get(FAVORITES).and_then(Value::as_object);
    list.and_then(|f| key.find(f)).is_some_and(|v| v.as_i64() != Some(0) && !v.is_null() && v != &json!(false))
}

pub fn any(settings: &Settings) -> bool {
    settings.data.get(FAVORITES).and_then(Value::as_object).is_some_and(|f| !f.is_empty())
}

/// Marks these as favourites, or takes the mark off when all of them have it.
pub fn toggle(settings: &mut Settings, keys: &[Key]) {
    let on = !keys.iter().all(|k| is_favorite(settings, k));
    let list = settings.data.entry(FAVORITES).or_insert_with(|| json!({}));
    if !list.is_object() {
        *list = json!({});
    }
    if let Some(list) = list.as_object_mut() {
        for key in keys {
            key.forget(list);
            if on {
                list.insert(key.stored.clone(), json!(1));
            }
        }
    }
}

/// What a tab shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabView {
    /// The rows above the tree.
    pub favorites: bool,
    pub all: bool,
    /// It opens on the favourites.
    pub opens_favorites: bool,
    /// With everything, the favourites go first.
    pub favorites_first: bool,
}

pub fn tab_view(library: Option<&Value>) -> TabView {
    let flag = |key: &str| library.and_then(|l| l.get(key)).and_then(Value::as_bool).unwrap_or(true);
    let show = library.and_then(|l| l.get("show")).and_then(Value::as_str).unwrap_or("both");
    let (favorites, all) = (flag("tree_fav"), flag("tree_all"));
    TabView { favorites, all, opens_favorites: favorites && (show == "favorites" || !all), favorites_first: show == "both" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_those_of_the_python_version() {
        let roots = [PathBuf::from(r"B:\01_3D MODELS")];
        assert_eq!(model_key(&roots, r"b:\01_3d models\chairs\oak").stored, "01_3d models/chairs/oak|model");
        let folder = Path::new(r"B:\01_3D MODELS\Tex");
        assert_eq!(surface_key(&roots, r"b:\01_3d models\tex\oak.jpg", folder, "Oak").stored, "01_3d models/tex/oak.jpg");
        assert_eq!(surface_key(&roots, r"b:\01_3d models\tex|room 1", folder, "Room 1").stored, "01_3d models/tex/room 1");
    }

    #[test]
    fn a_favourite_is_marked_and_unmarked() {
        let mut settings = Settings::load(Path::new("no-such-folder/settings.json"));
        let keys = ["a", "b"].map(|k| Key::new(&[r"B:\Lib".into()], &format!(r"b:\lib\{k}"), ""));
        toggle(&mut settings, &keys[..1]);
        toggle(&mut settings, &keys); // one of them lacked it: both have it now
        assert!(is_favorite(&settings, &keys[0]) && is_favorite(&settings, &keys[1]));
        toggle(&mut settings, &keys);
        assert!(!any(&settings));
    }

    #[test]
    fn a_favourite_is_kept_when_the_tab_holds_the_folder_above() {
        let mut settings = Settings::load(Path::new("no-such-folder/settings.json"));
        let (vendor, above) = ([PathBuf::from(r"B:\Tex\Vendor")], [PathBuf::from(r"B:\Tex")]);
        let key = |roots: &[PathBuf], name: &str| Key::new(roots, &format!(r"b:\tex\vendor\wood\{name}"), "|pbr");
        toggle(&mut settings, &[key(&vendor, "oak")]);
        assert_eq!(key(&above, "oak").stored, "tex/vendor/wood/oak|pbr");
        assert!(is_favorite(&settings, &key(&above, "oak")) && !is_favorite(&settings, &key(&above, "ash")));
        toggle(&mut settings, &[key(&above, "ash")]);
        assert!(is_favorite(&settings, &key(&vendor, "ash"))); // and back to the folder inside
        toggle(&mut settings, &[key(&above, "oak"), key(&vendor, "ash")]);
        assert!(!any(&settings));
        // a name alone is not told apart from that of another folder
        assert!(key(&above, "oak").others().all(|k| k != "oak|pbr"));
    }

    #[test]
    fn a_tab_opens_as_its_settings_say() {
        let view = tab_view(None);
        assert!(view.favorites && view.all && !view.opens_favorites && view.favorites_first);
        assert!(tab_view(Some(&json!({"show": "favorites"}))).opens_favorites);
        assert!(tab_view(Some(&json!({"tree_all": false}))).opens_favorites);
        assert!(!tab_view(Some(&json!({"show": "favorites", "tree_fav": false}))).opens_favorites);
    }
}
