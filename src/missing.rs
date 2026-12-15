// SPDX-License-Identifier: GPL-3.0-or-later
//! The external files a `.max` does not find, and changing or removing their paths inside it. The `.max` is not
//! opened: a 3ds Max in the background writes again its table of external files (`olib_batchPaths`).

use crate::library::{IMAGE_EXTS, MAX_EXT, norm_key};
use crate::maxbatch::Job;
use crate::maxfile;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Found,
    Missing,
    /// Not where the file says, but in the model's folder.
    Nearby,
}

/// One external file of a `.max`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    pub kind: String,
    pub stored: String,
    pub state: State,
}

/// The name at the end of a path as a `.max` stores it.
pub fn base_name(stored: &str) -> &str {
    stored.rsplit(['\\', '/']).next().unwrap_or(stored)
}

/// The folder of a path as a `.max` stores it; empty when it is only a name.
pub fn folder_name(stored: &str) -> &str {
    stored.rfind(['\\', '/']).map_or("", |end| &stored[..end])
}

fn extension(name: &str) -> String {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// The files under a folder by lower-case name: three levels down, and up to 20 000 of them.
fn files_under(folder: &Path) -> HashMap<String, PathBuf> {
    let mut out = HashMap::new();
    let mut pending = vec![(folder.to_path_buf(), 0)];
    while let Some((dir, level)) = pending.pop() {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => {
                    if level < 3 && !name.starts_with('.') && !name.starts_with("_proxies") {
                        pending.push((entry.path(), level + 1));
                    }
                }
                Ok(_) => {
                    out.entry(name.to_lowercase()).or_insert_with(|| entry.path());
                }
                Err(_) => {}
            }
        }
        if out.len() > 20_000 {
            break;
        }
    }
    out
}

/// The folder of maps of a pack left as it came, which is not under that of its `.max` but beside it, or beside one of
/// the two folders above (`VOL.100\V100_VRay\V100\*.max` and `VOL.100\V100_Maps`). A folder with `.max` of its own
/// ends the search: its maps are of those, and a name like `wood.jpg` is in many.
pub fn maps_beside(base: &Path, roots: &[PathBuf]) -> Vec<PathBuf> {
    // nothing is looked at out of the person's libraries, nor above the root of one
    let mut inside = base.to_path_buf();
    let roots: Vec<String> = roots.iter().map(|r| norm_key(r)).collect();
    let Some(root) = std::iter::from_fn(|| inside.pop().then(|| norm_key(&inside))).find(|p| roots.contains(p)) else { return Vec::new() };
    let mut child = base.to_path_buf();
    for _ in 0..3 {
        if norm_key(&child) == root {
            break;
        }
        let Some(parent) = child.parent().map(Path::to_path_buf) else { break };
        let mut maps = Vec::new();
        for entry in std::fs::read_dir(&parent).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            if !is_dir && extension(&name) == MAX_EXT {
                return Vec::new();
            }
            if is_dir && entry.path() != child && names_maps(&name) {
                maps.push(entry.path());
            }
        }
        if !maps.is_empty() {
            maps.sort();
            return maps;
        }
        child = parent;
    }
    Vec::new()
}

/// Whether a folder is called maps or textures (`MT_PM_V100_Maps`); one of materials or images may be anything.
fn names_maps(name: &str) -> bool {
    let words = ["map", "maps", "texture", "textures", "texturas", "tex"];
    name.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| words.contains(&w))
}

/// What is looked at for the files of a model: its folder, and the maps beside it.
fn files_around(base: &Path, roots: &[PathBuf]) -> HashMap<String, PathBuf> {
    let mut out = files_under(base);
    for folder in maps_beside(base, roots) {
        for (name, path) in files_under(&folder) {
            out.entry(name).or_insert(path);
        }
    }
    out
}

/// The computer of a network path (two slashes, then its name), in lower case; `None` for any other path. What is not
/// a plain server (`?`, `.`, `server@SSL`) keeps its signs, so that no known server is called so.
fn host(path: &str) -> Option<String> {
    let rest = path.strip_prefix(['\\', '/'])?.strip_prefix(['\\', '/'])?;
    Some(rest.split(['\\', '/']).next().unwrap_or_default().to_lowercase())
}

/// The computers the person's own folders are on: the libraries, the folder of the `.max` and the drives.
fn known_hosts(max: &Path, roots: &[PathBuf]) -> HashSet<String> {
    let mut out: HashSet<String> = roots.iter().map(PathBuf::as_path).chain([max]).filter_map(|p| host(&p.to_string_lossy())).collect();
    out.extend(crate::platform::mapped_shares().iter().filter_map(|s| host(s)));
    out
}

/// Whether a path read from a file may be looked at: asking for one on an unknown computer would make Windows
/// sign in to it.
fn may_look(path: &str, hosts: &HashSet<String>) -> bool {
    host(path).is_none_or(|h| hosts.contains(&h))
}

/// The files under the folders looked at: the models of a folder share it.
type Folders = HashMap<PathBuf, HashMap<String, PathBuf>>;

/// The external files of a `.max`, one per stored path; `roots` are the folders of the person's libraries.
pub fn externals(max: &Path, roots: &[PathBuf]) -> Vec<External> {
    let base = max.parent().unwrap_or(Path::new(""));
    externals_from(base, maxfile::read_assets(max), &known_hosts(max, roots), roots, &mut Folders::new())
}

/// The external files that several `.max` do not find, each file read once: (the `.max`, what it lacks).
pub fn lacking(files: &[PathBuf], roots: &[PathBuf], cancelled: &dyn Fn() -> bool) -> Vec<(PathBuf, External)> {
    let hosts = known_hosts(Path::new(""), &[roots, files].concat());
    let mut folders = Folders::new();
    let mut out = Vec::new();
    for file in files {
        if cancelled() {
            break;
        }
        let base = file.parent().unwrap_or(Path::new(""));
        let list = externals_from(base, maxfile::read_assets(file), &hosts, roots, &mut folders);
        out.extend(list.into_iter().filter(|e| e.state != State::Found).map(|e| (file.clone(), e)));
    }
    out
}

fn externals_from(base: &Path, assets: Vec<maxfile::Asset>, hosts: &HashSet<String>, roots: &[PathBuf], folders: &mut Folders) -> Vec<External> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for asset in assets {
        if Path::new(&asset.stored).extension().is_none() || !seen.insert(asset.stored.to_lowercase()) {
            continue;
        }
        let stored = Path::new(&asset.stored);
        let there = |path: &Path| may_look(&path.to_string_lossy(), hosts) && path.is_file();
        let found = there(&if stored.is_absolute() { stored.to_path_buf() } else { base.join(stored) })
            || (!asset.resolved.is_empty() && there(Path::new(&asset.resolved)));
        let state = if found {
            State::Found
        } else if folders
            .entry(base.to_path_buf())
            .or_insert_with(|| files_around(base, roots))
            .contains_key(&base_name(&asset.stored).to_lowercase())
        {
            State::Nearby
        } else {
            State::Missing
        };
        out.push(External { kind: asset.kind, stored: asset.stored, state });
    }
    out
}

/// What is wrong with the external files of a `.max`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub total: usize,
    /// The names of those not found.
    pub missing: Vec<String>,
    /// Those that are in the model's folder, and are found by themselves on import.
    pub nearby: usize,
}

impl Check {
    pub fn warns(&self) -> bool {
        self.nearby > 0 || !self.missing.is_empty()
    }
}

#[derive(Serialize, Deserialize)]
struct CheckRecord {
    date: u64,
    size: u64,
    /// When it was looked at, in seconds.
    at: u64,
    check: Check,
}

/// The external files of each `.max` as they were last looked at, kept in `external_files.json`.
pub struct CheckCache {
    path: PathBuf,
    data: Mutex<HashMap<String, CheckRecord>>,
    dirty: AtomicBool,
}

/// How long a look is good for: the files it names may come and go without the `.max` changing.
const CHECK_AGE: u64 = 12 * 3600;

fn stamp(file: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(file).ok()?;
    Some((meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs(), meta.len()))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl CheckCache {
    pub fn load(path: &Path) -> Self {
        let data = std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { path: path.to_path_buf(), data: Mutex::new(data), dirty: AtomicBool::new(false) }
    }

    /// The last look, without asking the disk.
    pub fn peek(&self, file: &Path) -> Option<Check> {
        self.data.lock().ok()?.get(&norm_key(file)).map(|r| r.check.clone())
    }

    /// Whether the last look has something to tell.
    pub fn warns(&self, file: &Path) -> bool {
        self.data.lock().is_ok_and(|d| d.get(&norm_key(file)).is_some_and(|r| r.check.warns()))
    }

    /// Looks at a file, unless the last look is recent and the file is the same. Not for the window's thread.
    pub fn check(&self, file: &Path, roots: &[PathBuf]) {
        let Some((date, size)) = stamp(file) else { return };
        let key = norm_key(file);
        let good = |r: &CheckRecord| r.date == date && r.size == size && now().saturating_sub(r.at) < CHECK_AGE;
        if self.data.lock().is_ok_and(|d| d.get(&key).is_some_and(good)) {
            return;
        }
        let list = externals(file, roots);
        let mut missing: Vec<String> = list.iter().filter(|e| e.state == State::Missing).map(|e| base_name(&e.stored).to_string()).collect();
        missing.sort_by_key(|n| n.to_lowercase());
        missing.dedup_by_key(|n| n.to_lowercase());
        let nearby = list.iter().filter(|e| e.state == State::Nearby).count();
        let record = CheckRecord { date, size, at: now(), check: Check { total: list.len(), missing, nearby } };
        if let Ok(mut data) = self.data.lock() {
            data.insert(key, record);
            self.dirty.store(true, Ordering::Relaxed);
        }
    }

    /// Forgets a file, to look at it again.
    pub fn forget(&self, file: &Path) {
        if let Ok(mut data) = self.data.lock() {
            data.remove(&norm_key(file));
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        if !self.dirty.swap(false, Ordering::Relaxed) {
            return Ok(());
        }
        let bytes = {
            let data = self.data.lock().map_err(|_| std::io::Error::other("checks lock"))?;
            serde_json::to_vec(&*data).map_err(std::io::Error::other)?
        };
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, &self.path)
    }
}

/// What is almost never needed and can go at once when it does not turn up: Corona LUTs (.cube), environment
/// HDRs (.hdr) and the "checker" images for unwrapping.
pub fn is_disposable(kind: &str, stored: &str) -> bool {
    let name = base_name(stored).to_lowercase();
    let ext = extension(&name);
    if ext == "cube" || ext == "hdr" {
        return true;
    }
    let image = IMAGE_EXTS.contains(&ext.as_str()) || ["tga", "gif", "exr", "psd"].contains(&ext.as_str());
    name.contains("checker") && (image || kind.trim_start_matches('#').eq_ignore_ascii_case("bitmap"))
}

/// The missing files of one type, to remove at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leftover {
    /// The extension, with its dot; `None` for the "checker" images.
    pub extension: Option<String>,
    /// Almost never needed (see [`is_disposable`]).
    pub disposable: bool,
    /// The `.max`, and the path it stores.
    pub lost: Vec<(PathBuf, String)>,
}

/// What is missing, by type: first what is almost never needed, then what there is most of.
pub fn leftovers(lacking: &[(PathBuf, External)]) -> Vec<Leftover> {
    let mut out: Vec<Leftover> = Vec::new();
    for (file, e) in lacking.iter().filter(|(_, e)| e.state == State::Missing) {
        let ext = extension(base_name(&e.stored));
        let disposable = is_disposable(&e.kind, &e.stored);
        let extension = (!disposable || ext == "cube" || ext == "hdr").then(|| format!(".{ext}"));
        let lost = (file.clone(), e.stored.clone());
        match out.iter_mut().find(|l| l.extension == extension) {
            Some(leftover) => leftover.lost.push(lost),
            None => out.push(Leftover { extension, disposable, lost: vec![lost] }),
        }
    }
    out.sort_by_key(|l| (!l.disposable, std::cmp::Reverse(l.lost.len())));
    out
}

/// Looks for files by name in a folder and its subfolders: lower-case name, and where the first one is.
pub fn find_by_name(folder: &Path, names: &HashSet<String>, cancelled: &dyn Fn() -> bool) -> HashMap<String, PathBuf> {
    let mut found = HashMap::new();
    let mut seen = 0usize;
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            // a link to a folder is not followed, so that a circle of links ends
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                if !name.starts_with('.') && name != "$recycle.bin" {
                    pending.push(entry.path());
                }
                continue;
            }
            seen += 1;
            if names.contains(&name) {
                found.entry(name).or_insert_with(|| entry.path());
            }
        }
        if found.len() == names.len() || seen > 300_000 || cancelled() {
            break;
        }
    }
    found
}

/// What is to be done with a missing file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    To(PathBuf),
    Remove,
}

/// A change of a path: the `.max`, the path it stores and what becomes of it.
pub type Edit = (PathBuf, String, Change);

/// The job that writes the changes, and the `.max` of each of its lines.
pub fn job(edits: &[Edit]) -> (Job, Vec<PathBuf>) {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut lines: Vec<Vec<String>> = Vec::new();
    for (file, stored, change) in edits {
        let at = files.iter().position(|f| f == file).unwrap_or_else(|| {
            files.push(file.clone());
            lines.push(vec![file.display().to_string()]);
            files.len() - 1
        });
        let new = match change {
            Change::To(path) => path.display().to_string(),
            Change::Remove => String::new(),
        };
        if let Some(line) = lines.get_mut(at) {
            line.extend([stored.clone(), new]);
        }
    }
    (Job { function: "olib_batchPaths", arguments: Vec::new(), lines, stall: Duration::from_secs(150) }, files)
}

/// The file of this name in the folder of a `.max` (three levels down) or in the maps beside it, for what is
/// [`State::Nearby`].
pub fn nearby(max: &Path, stored: &str, roots: &[PathBuf]) -> Option<PathBuf> {
    files_around(max.parent()?, roots).remove(&base_name(stored).to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("openlibrary-missing-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn asset(stored: &str) -> maxfile::Asset {
        maxfile::Asset { kind: "Bitmap".into(), stored: stored.into(), resolved: String::new() }
    }

    #[test]
    fn the_maps_of_a_pack_left_as_it_came_are_found() {
        let dir = folder("beside");
        let (volume, shop) = (dir.join("VOL.100"), dir.join("Shop"));
        let mesh = volume.join("V100_VRay").join("V100");
        for sub in [&mesh, &volume.join("V100_Maps"), &shop.join("Sofas"), &shop.join("z-maps").join("Chair")] {
            std::fs::create_dir_all(sub).unwrap();
        }
        std::fs::write(volume.join("V100_Maps").join("Leaf.jpg"), b"x").unwrap();
        std::fs::write(shop.join("z-maps").join("Chair").join("oak.jpg"), b"x").unwrap();
        std::fs::write(shop.join("Chair.max"), b"x").unwrap();
        let roots = [dir.clone()];
        assert_eq!(maps_beside(&mesh, &roots), [volume.join("V100_Maps")]);
        assert_eq!(nearby(&mesh.join("a.max"), r"\\leaf.jpg", &roots), Some(volume.join("V100_Maps").join("Leaf.jpg")));
        // the maps beside other models are theirs
        assert!(maps_beside(&shop.join("Sofas"), &roots).is_empty());
        // and nothing above the library is looked at
        assert!(maps_beside(&mesh, std::slice::from_ref(&mesh)).is_empty());
    }

    #[test]
    fn each_file_is_found_nearby_or_missing_and_told_once() {
        let dir = folder("states");
        std::fs::create_dir_all(dir.join("maps")).unwrap();
        std::fs::write(dir.join("here.jpg"), b"x").unwrap();
        std::fs::write(dir.join("maps").join("Oak.JPG"), b"x").unwrap();
        let list = ["here.jpg", r"Q:\old\oak.jpg", r"Q:\old\OAK.jpg", r"Q:\old\gone.png", "noextension"];
        let out = externals_from(&dir, list.into_iter().map(asset).collect(), &HashSet::new(), &[], &mut Folders::new());
        let states: Vec<_> = out.iter().map(|e| (base_name(&e.stored), e.state)).collect();
        assert_eq!(states, [("here.jpg", State::Found), ("oak.jpg", State::Nearby), ("gone.png", State::Missing)]);
        assert_eq!(nearby(&dir.join("a.max"), r"Q:\old\oak.jpg", &[]), Some(dir.join("maps").join("Oak.JPG")));
    }

    #[test]
    fn a_path_on_an_unknown_computer_is_not_looked_at() {
        let max = Path::new(r"\\Studio\lib\a.max");
        let hosts = known_hosts(max, &[PathBuf::from(r"\\NAS\maps"), PathBuf::from(r"B:\Lib")]);
        for path in [r"\\studio\x\a.jpg", "//NAS/x/a.jpg", r"C:\x\a.jpg", "a.jpg", r"\x\a.jpg"] {
            assert!(may_look(path, &hosts), "{path}");
        }
        for path in [r"\\evil.example\s\a.jpg", "//evil/s/a.jpg", r"\/evil\s\a.jpg", r"\\?\UNC\evil\s\a.jpg", r"\\.\pipe\x", r"\\nas@SSL\s\a.jpg"] {
            assert!(!may_look(path, &hosts), "{path}");
        }
    }

    #[test]
    fn a_look_is_kept_until_the_file_changes() {
        let dir = folder("check");
        let (max, cache) = (dir.join("a.max"), dir.join("external_files.json"));
        std::fs::write(&max, b"not a max").unwrap();
        let checks = CheckCache::load(&cache);
        assert_eq!(checks.peek(&max), None);
        checks.check(&max, &[]);
        assert_eq!(checks.peek(&max), Some(Check::default()));
        assert!(!checks.warns(&max));
        checks.save().unwrap();
        let again = CheckCache::load(&cache);
        assert_eq!(again.peek(&max), Some(Check::default()));
        again.forget(&max);
        assert_eq!(again.peek(&max), None);
    }

    #[test]
    fn luts_hdrs_and_checkers_are_disposable() {
        assert!(is_disposable("Photometric", r"C:\x\Film.CUBE") && is_disposable("Bitmap", "sky.hdr"));
        assert!(is_disposable("Bitmap", "UV_Checker.png") && is_disposable("#bitmap", "checker.xyz"));
        assert!(!is_disposable("Bitmap", "oak.png") && !is_disposable("XRef", "checker.max"));
    }

    #[test]
    fn what_is_missing_goes_by_type_with_the_disposable_first() {
        let max = |n: &str| PathBuf::from(format!(r"S:\{n}.max"));
        let lack = |n: &str, stored: &str, state| (max(n), External { kind: "Bitmap".into(), stored: stored.into(), state });
        let list = [
            lack("a", r"Q:\oak.JPG", State::Missing),
            lack("b", r"Q:\pine.jpg", State::Missing),
            lack("a", r"Q:\Film.cube", State::Missing),
            lack("a", "UV_Checker.jpg", State::Missing),
            lack("a", "near.cube", State::Nearby),
            lack("b", r"Q:\Film.CUBE", State::Missing),
        ];
        let out: Vec<_> = leftovers(&list).into_iter().map(|l| (l.extension, l.disposable, l.lost.len())).collect();
        assert_eq!(out, [(Some(".cube".into()), true, 2), (None, true, 1), (Some(".jpg".into()), false, 2)]);
        assert_eq!(leftovers(&list)[0].lost, [(max("a"), r"Q:\Film.cube".into()), (max("b"), r"Q:\Film.CUBE".into())]);
    }

    #[test]
    fn files_are_found_by_name_in_subfolders() {
        let dir = folder("find");
        std::fs::create_dir_all(dir.join("a").join("b")).unwrap();
        std::fs::write(dir.join("a").join("b").join("Oak.jpg"), b"x").unwrap();
        let names = HashSet::from(["oak.jpg".to_string(), "pine.jpg".to_string()]);
        let found = find_by_name(&dir, &names, &|| false);
        assert_eq!(found, HashMap::from([("oak.jpg".to_string(), dir.join("a").join("b").join("Oak.jpg"))]));
    }

    #[test]
    fn the_changes_of_a_file_go_in_one_line() {
        let (a, b) = (PathBuf::from(r"S:\a.max"), PathBuf::from(r"S:\b.max"));
        let edits = [
            (a.clone(), "x.jpg".to_string(), Change::To(PathBuf::from(r"S:\x.jpg"))),
            (b.clone(), "y.cube".to_string(), Change::Remove),
            (a.clone(), "z.hdr".to_string(), Change::Remove),
        ];
        let (job, files) = job(&edits);
        assert_eq!(files, [a, b]);
        assert_eq!(job.lines, [vec![r"S:\a.max", "x.jpg", r"S:\x.jpg", "z.hdr", ""], vec![r"S:\b.max", "y.cube", ""]]);
    }

    #[test]
    fn a_stored_path_splits_into_folder_and_name() {
        assert_eq!((base_name(r"C:\a/b.jpg"), folder_name(r"C:\a/b.jpg")), ("b.jpg", r"C:\a"));
        assert_eq!((base_name("b.jpg"), folder_name("b.jpg")), ("b.jpg", ""));
    }
}
