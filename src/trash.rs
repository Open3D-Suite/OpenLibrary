// SPDX-License-Identifier: GPL-3.0-or-later
//! Deleting from the library without losing anything: Windows has no Recycle Bin for a network drive, so what is
//! deleted is moved inside its own library, to a folder no version of the app reads:
//!
//! ```text
//! S:\Library\.openlibrary\deleted\2026-12-17\Chairs\Eames.max
//! ```
//!
//! The person empties it by hand, or takes back from it what should not have gone.

use crate::catalog::MAPS_FOLDER;
use crate::library::{Asset, norm_key};
use std::path::{Component, Path, PathBuf};

/// Where what is deleted from a library goes.
pub fn folder(root: &Path) -> PathBuf {
    root.join(".openlibrary").join("deleted")
}

/// The library a path is in: of two, one inside the other, the inner one.
pub fn root_of<'a>(roots: &'a [PathBuf], path: &Path) -> Option<&'a Path> {
    let key = norm_key(path);
    let holds = |root: &&PathBuf| key.strip_prefix(&norm_key(root)).is_some_and(|rest| rest.starts_with('\\') && rest.len() > 1);
    roots.iter().filter(holds).max_by_key(|r| r.components().count()).map(PathBuf::as_path)
}

/// What a model is made of: its `.max`, its image, and its folder of maps when it has one of its own.
pub fn of_asset(asset: &Asset) -> Vec<PathBuf> {
    let maps = asset.folder.join(MAPS_FOLDER).join(&asset.name);
    let files = asset.all_files().into_iter().map(Path::to_path_buf).chain(asset.preview.clone());
    files.chain(maps.is_dir().then_some(maps)).collect()
}

/// Moves a file or a folder to the deleted ones of its library, under the day and the folder it was in; where it is
/// now. It refuses what is not inside a library, and what is deleted already.
pub fn put_away(roots: &[PathBuf], path: &Path, day: &str) -> Result<PathBuf, String> {
    let told = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let root = root_of(roots, path).ok_or_else(|| told(&"it is not in a library"))?;
    let inside: PathBuf = path.components().skip(root.components().count()).collect();
    let plain = inside.components().all(|c| matches!(c, Component::Normal(_)));
    if !plain || norm_key(path).starts_with(&norm_key(&root.join(".openlibrary"))) {
        return Err(told(&"it is not in a library"));
    }
    let wanted = folder(root).join(day).join(&inside);
    let parent = wanted.parent().ok_or_else(|| told(&"it is not in a library"))?;
    std::fs::create_dir_all(parent).map_err(|e| told(&e))?;
    let target = free(&wanted);
    std::fs::rename(path, &target).map_err(|e| told(&e))?;
    Ok(target)
}

/// The path, or with a number when there is something there: `Eames (2).max`.
fn free(path: &Path) -> PathBuf {
    let part = |p: Option<&std::ffi::OsStr>| p.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let (stem, ext) = (part(path.file_stem()), part(path.extension()));
    let ext = if ext.is_empty() { ext } else { format!(".{ext}") };
    let mut out = path.to_path_buf();
    let mut n = 2;
    while out.symlink_metadata().is_ok() {
        out = path.with_file_name(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str, files: &[&str]) -> Self {
            let dir = std::env::temp_dir().join(format!("openlibrary-trash-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            for file in files {
                let path = dir.join(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, file).unwrap();
            }
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn what_is_deleted_keeps_its_place_and_can_come_back() {
        let s = Scratch::new("move", &[r"Lib\Chairs\Eames.max", r"Lib\Chairs\z-maps\Eames\wood.jpg"]);
        let root = s.0.join("Lib");
        let roots = [root.clone()];
        let file = root.join("Chairs").join("Eames.max");
        let gone = put_away(&roots, &file, "2026-12-17").unwrap();
        assert_eq!(gone, folder(&root).join(r"2026-12-17\Chairs\Eames.max"));
        assert!(!file.exists() && gone.is_file());
        // a folder goes whole
        let maps = put_away(&roots, &root.join(r"Chairs\z-maps\Eames"), "2026-12-17").unwrap();
        assert!(maps.join("wood.jpg").is_file());
        // another of the same name, the same day, does not step on it
        fs::write(&file, "again").unwrap();
        let second = put_away(&roots, &file, "2026-12-17").unwrap();
        assert_eq!(second.file_name().unwrap(), "Eames (2).max");
        assert_eq!(fs::read_to_string(&gone).unwrap(), r"Lib\Chairs\Eames.max");
        // what is deleted is not in the library any more
        let mut index = crate::library::LibraryIndex::new(&roots);
        index.scan_reporting(false, &|| false, &mut |_, _| {});
        assert!(index.assets().is_empty());
    }

    #[test]
    fn only_what_is_inside_a_library_is_moved() {
        let s = Scratch::new("refuse", &[r"Lib\a.max", r"Library 2\b.max"]);
        let roots = [s.0.join("Lib")];
        for path in [r"Lib", r"Library 2\b.max", r"Lib\..\Library 2\b.max"] {
            assert!(put_away(&roots, &s.0.join(path), "d").is_err(), "{path}");
        }
        let gone = put_away(&roots, &s.0.join(r"Lib\a.max"), "d").unwrap();
        assert!(put_away(&roots, &gone, "d").is_err(), "deleted already");
        assert!(put_away(&roots, &s.0.join(r"Lib\none.max"), "d").is_err());
        assert!(s.0.join(r"Library 2\b.max").is_file());
    }

    #[test]
    fn the_inner_library_keeps_its_own() {
        let roots = [PathBuf::from(r"S:\Lib"), PathBuf::from(r"S:\Lib\Trees")];
        assert_eq!(root_of(&roots, Path::new(r"s:\lib\trees\Oak.max")), Some(roots[1].as_path()));
        assert_eq!(root_of(&roots, Path::new(r"S:\Lib\Trees.max")), Some(roots[0].as_path()));
        assert_eq!(root_of(&roots, Path::new(r"S:\Lib")), None);
    }

    #[test]
    fn a_model_goes_with_its_versions_its_image_and_its_own_maps() {
        let s = Scratch::new(
            "asset",
            &["Eames_corona.max", "Eames_vray.max", "Eames.jpg", "Other.max", "Other.jpg", r"z-maps\Eames\wood.jpg", r"z-maps\Other x\a.jpg"],
        );
        let mut index = crate::library::LibraryIndex::new(std::slice::from_ref(&s.0));
        index.scan_reporting(false, &|| false, &mut |_, _| {});
        let names = |name: &str| {
            let assets = index.assets();
            let files = of_asset(assets.iter().find(|a| a.name == name).unwrap());
            let mut out: Vec<String> = files.iter().map(|f| f.strip_prefix(&s.0).unwrap().display().to_string()).collect();
            out.sort();
            out
        };
        assert_eq!(names("Eames"), ["Eames.jpg", "Eames_corona.max", "Eames_vray.max", r"z-maps\Eames"]);
        assert_eq!(names("Other"), ["Other.jpg", "Other.max"]);
    }
}
