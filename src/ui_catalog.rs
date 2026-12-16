// SPDX-License-Identifier: GPL-3.0-or-later
//! The window to catalogue a download: it opens a zip, rar, 7z... or a folder, shares its files out between
//! `.max`, preview and maps, and leaves them in a folder of the library under one name.

use crate::archives::{self, ArchiveError};
use crate::catalog::{self, Bucket, Item, Plan, Request};
use crate::foldertree::{self, Folder};
use crate::kit::{self, Kind};
use crate::library::{LibraryIndex, norm_key};
use crate::maxbatch::{self, Outcome};
use crate::maxfile::{self, Engine};
use crate::open3d_settings::Language;
use crate::pack::{self, From, PackPlan};
use crate::platform;
use crate::task::{Task, Wake};
use crate::texts::{Text, fill};
use crate::thumbs::ThumbLoader;
use eframe::egui::{self, Color32, Rect, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

const ROW: f32 = 44.0;
/// More files than this are a whole library, not a download.
const LIMIT: usize = 5000;
/// How many of the models 3ds Max could not prepare are told one by one.
const TOLD: usize = 5;
/// The renderers a pack is left in, when it can be.
const ENGINES: [Engine; 2] = [Engine::Corona, Engine::VRay];

struct Entry {
    item: Item,
    bucket: Bucket,
    engine: Engine,
    selected: bool,
}

enum Event {
    Opened(Result<Vec<(Item, Engine)>, ArchiveError>),
    Copied(usize),
    Saved(Result<usize, String>),
    Prepared(usize, Outcome),
    PrepareEnded(Result<(), String>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    NoMax,
    Overwrite,
    Password { wrong: bool },
    NewFolder,
}

/// The save that is going on.
struct Saving {
    plan: Plan,
    name: String,
    dest: PathBuf,
    done: usize,
    /// The lines of its job, and those 3ds Max has done.
    job: Option<Vec<Vec<String>>>,
    prepared: usize,
    warnings: Vec<String>,
}

/// What would be saved as things are, worked out again only when something changes.
#[derive(Default)]
struct View {
    key: u64,
    plan: Option<PackPlan>,
    conflicts: Vec<PathBuf>,
}

/// What the window asks of the app after a frame.
#[derive(Default)]
pub struct Answer {
    pub close: bool,
    /// The folder where something was saved.
    pub saved: Option<PathBuf>,
    /// The folder of the maps, to hide it in the tree.
    pub hide: Option<String>,
}

pub struct CatalogWindow {
    lang: Language,
    wake: Wake,
    tmp: PathBuf,
    opened: usize,
    /// Where the download was extracted; `None` when a folder was opened, which is never touched.
    work_dir: Option<PathBuf>,
    source: Option<PathBuf>,
    entries: Vec<Entry>,
    name: String,
    maps_folder: String,
    to_corona: bool,
    clean_layers: bool,
    /// The download is a pack: each model keeps its name (`src/pack.rs`).
    pack: bool,
    pack_maps: String,
    /// Which of [`ENGINES`] are wanted.
    pack_engines: [bool; 2],
    /// The name of the download, and the one proposed from it for the folder chosen.
    download: String,
    proposed: String,
    proposed_for: Option<PathBuf>,
    view: View,
    folders: Vec<Folder>,
    expanded: HashSet<String>,
    filter: String,
    dest: Option<PathBuf>,
    last_dir: PathBuf,
    task: Option<Task<Event>>,
    saving: Option<Saving>,
    ask: Option<Ask>,
    field: String,
    status: String,
    textures: HashMap<String, Option<TextureHandle>>,
    loader: ThumbLoader,
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

fn read_items(folder: &Path) -> Vec<(Item, Engine)> {
    let engine = |item: &Item| {
        if !item.is_max() {
            return Engine::Other;
        }
        // told by the file, by its name, or by the folder it came in
        let folder = item.rel.rsplit('\\').next().unwrap_or_default();
        catalog::engine_of(folder, catalog::engine_of(&item.name, maxfile::detect_engine(&item.path)))
    };
    catalog::list_files(folder, LIMIT).into_iter().map(|i| (engine(&i), i)).map(|(e, i)| (i, e)).collect()
}

impl CatalogWindow {
    pub fn new(
        config: Option<&Map<String, Value>>,
        index: Option<&LibraryIndex>,
        hidden: &HashSet<String>,
        dest: Option<&Path>,
        data_dir: &Path,
        (lang, wake): (Language, Wake),
    ) -> Self {
        let text = |key: &str| config.and_then(|c| c.get(key)).and_then(Value::as_str).unwrap_or_default().to_string();
        let flag = |key: &str| config.and_then(|c| c.get(key)).and_then(Value::as_bool).unwrap_or(true);
        // a folder of this window alone: another copy of the app may be cataloguing too
        let tmp = data_dir.join("catalog").join(std::process::id().to_string());
        let _ = std::fs::remove_dir_all(&tmp); // what an earlier window of this process left
        let folders = index.map(|i| foldertree::rows(&i.roots, &i.folders, hidden)).unwrap_or_default();
        let mut expanded: HashSet<String> = folders.iter().filter(|f| f.parent.is_none()).map(|f| f.key.clone()).collect();
        let mut at = dest.and_then(|d| folders.iter().position(|f| f.key == norm_key(d)));
        while let Some(n) = at {
            expanded.insert(folders[n].key.clone());
            at = folders[n].parent;
        }
        let maps_folder = Some(text("maps_folder")).filter(|m| !m.is_empty()).unwrap_or_else(|| catalog::MAPS_FOLDER.to_string());
        Self {
            lang,
            loader: ThumbLoader::new(tmp.join("thumbs"), 2, wake.clone()),
            wake,
            tmp,
            opened: 0,
            work_dir: None,
            source: None,
            entries: Vec::new(),
            name: String::new(),
            maps_folder,
            to_corona: flag("to_corona"),
            clean_layers: flag("clean_layers"),
            pack: false,
            pack_maps: Some(text("pack_maps")).filter(|m| !m.is_empty()).unwrap_or_else(|| pack::MAPS.to_string()),
            pack_engines: [flag("pack_corona"), flag("pack_vray")],
            download: String::new(),
            proposed: String::new(),
            proposed_for: None,
            view: View::default(),
            folders,
            expanded,
            filter: String::new(),
            dest: dest.map(Path::to_path_buf),
            last_dir: PathBuf::from(text("last_dir")),
            task: None,
            saving: None,
            ask: None,
            field: String::new(),
            status: Text::CatalogHint.get(lang).to_string(),
            textures: HashMap::new(),
        }
    }

    fn t(&self, text: Text) -> &'static str {
        text.get(self.lang)
    }

    /// The choices to keep in the settings.
    pub fn config(&self) -> [(&'static str, Value); 7] {
        [
            ("maps_folder", self.maps_folder.trim().into()),
            ("to_corona", self.to_corona.into()),
            ("clean_layers", self.clean_layers.into()),
            ("last_dir", self.last_dir.display().to_string().into()),
            ("pack_maps", self.pack_maps.trim().into()),
            ("pack_corona", self.pack_engines[0].into()),
            ("pack_vray", self.pack_engines[1].into()),
        ]
    }

    fn busy(&self) -> bool {
        self.task.is_some()
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.textures.clear();
        self.loader.clear_queue();
        self.source = None;
        self.pack = false;
        if let Some(dir) = self.work_dir.take() {
            let _ = std::fs::remove_dir_all(dir); // a copy of the download; the download itself stays
        }
    }

    /// A download to open: an archive, or a folder already extracted.
    fn open(&mut self, path: &Path) {
        if self.busy() {
            return;
        }
        self.clear();
        self.last_dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        self.source = Some(path.to_path_buf());
        if path.is_dir() {
            let folder = path.to_path_buf();
            self.status = fill(self.t(Text::CatalogOpening), &[("name", &file_name(path))]);
            // a folder of the person is only read: what its archives hold goes to the app's own
            self.opened += 1;
            let work = self.tmp.join(format!("open{}", self.opened));
            self.work_dir = Some(work.clone());
            self.task = Some(Task::start(self.wake.clone(), move |link| {
                let mut items = read_items(&folder);
                let mut result = Ok(());
                if !items.iter().any(|(i, _)| i.is_max()) {
                    result = archives::extract_inside(&folder, &work, None, 2, &|| link.cancelled());
                    items.extend(read_items(&work));
                }
                link.send(Event::Opened(result.map(|()| items)));
            }));
        } else {
            self.extract(None);
        }
    }

    fn extract(&mut self, password: Option<String>) {
        let Some(path) = self.source.clone() else { return };
        let names: Vec<String> = path
            .parent()
            .and_then(|d| std::fs::read_dir(d).ok())
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        let volumes = archives::volumes(&path, &names);
        if !volumes.missing.is_empty() {
            self.status = fill(self.t(Text::CatalogParts), &[("parts", &volumes.missing.join(", "))]);
            self.source = None;
            return;
        }
        self.opened += 1;
        let work = self.tmp.join(format!("open{}", self.opened));
        self.work_dir = Some(work.clone());
        self.status = fill(self.t(Text::CatalogOpening), &[("name", &file_name(&volumes.first))]);
        self.task = Some(Task::start(self.wake.clone(), move |link| {
            let password = password.as_deref();
            let result = archives::extract(&volumes.first, &work, password, &|| link.cancelled())
                .and_then(|()| archives::extract_inside(&work, &work, password, 2, &|| link.cancelled()));
            link.send(Event::Opened(result.map(|()| read_items(&work))));
        }));
    }

    fn opened(&mut self, result: Result<Vec<(Item, Engine)>, ArchiveError>) {
        let items = match result {
            Ok(items) => items,
            Err(error) => {
                if let Some(dir) = self.work_dir.take() {
                    let _ = std::fs::remove_dir_all(dir);
                }
                self.status = match error {
                    ArchiveError::Password { wrong } => {
                        self.ask = Some(Ask::Password { wrong });
                        self.field.clear();
                        String::new()
                    }
                    ArchiveError::NoTool => self.t(Text::CatalogNoTool).to_string(),
                    ArchiveError::TooLarge => self.t(Text::CatalogTooLarge).to_string(),
                    ArchiveError::Incomplete => self.t(Text::CatalogIncomplete).to_string(),
                    ArchiveError::Cancelled => self.t(Text::Cancelled).to_string(),
                    ArchiveError::Failed(error) => fill(self.t(Text::CatalogOpenFailed), &[("error", &error)]),
                };
                return;
            }
        };
        if items.len() > LIMIT {
            self.status = fill(self.t(Text::CatalogTooMany), &[("count", &LIMIT)]);
            self.clear();
            return;
        }
        let Some(source) = self.source.clone() else { return };
        self.download = if source.is_dir() { file_name(&source) } else { archives::display_name(&source) };
        self.entries = items.into_iter().map(|(item, engine)| Entry { item, bucket: Bucket::Skip, engine, selected: false }).collect();
        let list: Vec<Item> = self.entries.iter().map(|e| e.item.clone()).collect();
        self.pack = pack::is_pack(&list);
        self.share_out();
        // the Corona version is made only when the download has none
        self.to_corona = !self.entries.iter().any(|e| e.item.is_max() && e.engine == Engine::Corona);
        let total: u64 = self.entries.iter().map(|e| e.item.size).sum();
        self.status = fill(
            self.t(if self.entries.iter().any(|e| e.item.is_max()) { Text::CatalogOpened } else { Text::CatalogOpenedNoMax }),
            &[("name", &file_name(&source)), ("count", &self.entries.len()), ("size", &catalog::human_size(total))],
        );
    }

    /// The proposed share and the proposed name, for a pack or for one model.
    fn share_out(&mut self) {
        let buckets = if self.pack {
            pack::guess(&self.entries.iter().map(|e| (&e.item, e.engine)).collect::<Vec<_>>())
        } else {
            catalog::guess(&self.entries.iter().map(|e| e.item.clone()).collect::<Vec<_>>(), &self.download)
        };
        for (entry, bucket) in self.entries.iter_mut().zip(buckets) {
            (entry.bucket, entry.selected) = (bucket, false);
        }
        self.name = catalog::clean_name(&self.download);
        self.proposed.clone_from(&self.name);
        self.proposed_for = None;
    }

    /// The folder of a pack is called like its neighbours, unless the person has written another name.
    fn propose(&mut self) {
        if !self.pack || self.entries.is_empty() || self.name != self.proposed || self.proposed_for == self.dest {
            return;
        }
        self.proposed_for.clone_from(&self.dest);
        let Some(key) = self.dest.as_deref().map(norm_key) else { return };
        let at = self.folders.iter().position(|f| f.key == key);
        let neighbours: Vec<&str> = self.folders.iter().filter(|f| at.is_some() && f.parent == at).map(|f| f.name.as_str()).collect();
        self.name = pack::folder_name(&self.download, &neighbours);
        self.proposed.clone_from(&self.name);
    }

    /// Images from outside, for the preview: copied (what is in the lists may be moved) and put first.
    fn add_previews(&mut self, paths: &[PathBuf]) {
        self.opened += 1;
        let dir = self.tmp.join(format!("added{}", self.opened));
        for path in paths.iter().rev() {
            let dst = dir.join(path.file_name().unwrap_or_default());
            match std::fs::create_dir_all(&dir).and_then(|()| std::fs::copy(path, &dst)) {
                Ok(_) => self.put_first(&dst),
                Err(error) => self.status = fill(self.t(Text::CatalogOpenFailed), &[("error", &error)]),
            }
        }
    }

    fn put_first(&mut self, path: &Path) {
        self.entries.iter_mut().for_each(|e| e.selected = false);
        let entry = Entry { item: Item::new(path, ""), bucket: Bucket::Preview, engine: Engine::Other, selected: true };
        self.entries.insert(0, entry);
    }

    /// The image of the clipboard ("Copy image" in the browser) as the preview.
    fn paste(&mut self) {
        let image = platform::clipboard_dib()
            .and_then(|dib| maxfile::dib_to_bmp(&dib))
            .and_then(|bmp| image::load_from_memory_with_format(&bmp, image::ImageFormat::Bmp).ok());
        let Some(image) = image else {
            self.status = self.t(Text::CatalogNoImage).to_string();
            return;
        };
        self.opened += 1;
        let dir = self.tmp.join(format!("added{}", self.opened));
        let path = dir.join("preview.png");
        let saved = std::fs::create_dir_all(&dir).map_err(|e| e.to_string());
        match saved.and_then(|()| image.to_rgb8().save(&path).map_err(|e| e.to_string())) {
            Ok(()) => self.put_first(&path),
            Err(error) => self.status = fill(self.t(Text::CatalogOpenFailed), &[("error", &error)]),
        }
    }

    fn paths(&self, bucket: Bucket) -> Vec<PathBuf> {
        self.entries.iter().filter(|e| e.bucket == bucket).map(|e| e.item.path.clone()).collect()
    }

    fn maxes(&self) -> Vec<(PathBuf, Engine)> {
        self.entries.iter().filter(|e| e.bucket == Bucket::Max).map(|e| (e.item.path.clone(), e.engine)).collect()
    }

    /// The folder things are saved in: that of a pack is a new one, unless it has no name.
    fn target(&self) -> Option<PathBuf> {
        let name = catalog::clean_name(&self.name);
        let dest = self.dest.clone()?;
        Some(if self.pack && !name.is_empty() { dest.join(name) } else { dest })
    }

    /// Looks again at what would be saved, if something has changed: it is asked several times per frame, and asks the
    /// disk of the library what is there already.
    fn look(&mut self) {
        let mut hasher = DefaultHasher::new();
        (&self.name, &self.dest, self.pack, &self.pack_maps, self.pack_engines, &self.maps_folder).hash(&mut hasher);
        (self.to_corona, self.clean_layers, self.saving.is_some()).hash(&mut hasher);
        for entry in &self.entries {
            (&entry.item.path, entry.bucket).hash(&mut hasher);
        }
        let key = hasher.finish();
        if key != self.view.key {
            let plan = self.plan();
            let conflicts = plan.as_ref().map(|p| p.plan.conflicts()).unwrap_or_default();
            self.view = View { key, plan, conflicts };
        }
    }

    fn plan(&self) -> Option<PackPlan> {
        let name = catalog::clean_name(&self.name);
        let dest = self.dest.as_deref()?;
        if self.entries.iter().all(|e| e.bucket == Bucket::Skip) {
            return None;
        }
        if self.pack {
            let items: Vec<(&Item, Engine, Bucket)> = self.entries.iter().map(|e| (&e.item, e.engine, e.bucket)).collect();
            let engines: Vec<Engine> = ENGINES.into_iter().zip(self.pack_engines).filter(|(_, on)| *on).map(|(e, _)| e).collect();
            return Some(pack::plan(&pack::Request {
                dest: &self.target()?,
                items: &items,
                maps_folder: &self.pack_maps,
                engines: &engines,
                clean_layers: self.clean_layers,
            }));
        }
        if name.is_empty() {
            return None;
        }
        let plan = Plan::new(&Request {
            dest,
            name: &name,
            maxes: &self.maxes(),
            previews: &self.paths(Bucket::Preview),
            others: &self.paths(Bucket::Maps),
            maps_folder: &self.maps_folder,
            to_corona: self.to_corona,
            clean_layers: self.clean_layers,
        });
        Some(PackPlan { plan, ..PackPlan::default() })
    }

    /// Saves, asking first what has to be asked; `asked` is the last thing the person said yes to.
    fn save(&mut self, asked: Option<Ask>) {
        let Some(PackPlan { plan, .. }) = self.plan() else { return };
        if asked.is_none() && plan.max_dsts.is_empty() && plan.made.is_empty() {
            self.ask = Some(Ask::NoMax);
            return;
        }
        if asked != Some(Ask::Overwrite) && !plan.conflicts().is_empty() {
            self.ask = Some(Ask::Overwrite);
            return;
        }
        let Some(dest) = self.target() else { return };
        let name = Some(catalog::clean_name(&self.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| file_name(&dest));
        self.status = fill(self.t(Text::CatalogSaving), &[("name", &name)]);
        self.saving = Some(Saving { plan: plan.clone(), name, dest, done: 0, job: None, prepared: 0, warnings: Vec::new() });
        let own = self.work_dir.clone();
        self.task = Some(Task::start(self.wake.clone(), move |link| {
            let result = plan.apply(own.as_deref(), &|| link.cancelled(), &mut |n| link.send(Event::Copied(n)));
            link.send(Event::Saved(result.map_err(|(path, error)| format!("{}: {error}", path.display()))));
        }));
    }

    fn saved(&mut self, result: Result<usize, String>, cancelled: bool, answer: &mut Answer) {
        let Some(saving) = &mut self.saving else { return };
        answer.saved = Some(saving.dest.clone());
        match result {
            Err(error) => {
                self.status = fill(self.t(Text::CatalogSaveFailed), &[("error", &error)]);
                self.saving = None;
                return;
            }
            Ok(done) => saving.done = done,
        }
        if cancelled {
            self.finish(Text::CatalogCancelled);
            return;
        }
        // those of a pack are in its folder, called like many others: they are not hidden
        if !self.pack && saving.plan.maps_dir.is_some() {
            answer.hide = saving.plan.maps_dir.as_deref().and_then(Path::parent).map(file_name);
        }
        let Some(job) = saving.plan.job() else {
            self.finish(Text::CatalogSaved);
            return;
        };
        let Some(exe) = maxbatch::find() else {
            let warning = self.t(Text::NoMaxBatch).to_string();
            if let Some(saving) = &mut self.saving {
                saving.warnings.push(warning);
            }
            self.finish(Text::CatalogSaved);
            return;
        };
        saving.job = Some(job.lines.clone());
        self.status = self.t(Text::CatalogPreparing).to_string();
        let dir = self.tmp.join("prepare");
        self.task = Some(Task::start(self.wake.clone(), move |link| {
            let result = maxbatch::run(&exe, &dir, &job, &|| link.cancelled(), &mut |n, o| link.send(Event::Prepared(n, o)));
            link.send(Event::PrepareEnded(result));
        }));
    }

    fn finish(&mut self, text: Text) {
        let Some(saving) = self.saving.take() else { return };
        let values: [(&str, &dyn std::fmt::Display); 3] = [("name", &saving.name), ("folder", &saving.dest.display()), ("count", &saving.done)];
        self.status = fill(self.t(text), &values);
        for warning in saving.warnings.iter().take(TOLD) {
            self.status = format!("{}\n{warning}", self.status);
        }
        if saving.warnings.len() > TOLD {
            let more = fill(self.t(Text::CatalogMore), &[("count", &(saving.warnings.len() - TOLD))]);
            self.status = format!("{}\n{more}", self.status);
        }
        self.clear();
        self.name.clear();
    }

    /// Why 3ds Max could not prepare a file, in words.
    fn reason(&self, code: &str) -> String {
        match code {
            "open" => self.t(Text::ReasonOpen).to_string(),
            "save" => self.t(Text::ReasonSave).to_string(),
            "converter" => self.t(Text::ReasonConverter).to_string(),
            "vray" => self.t(Text::ReasonVray).to_string(),
            "engine" => self.t(Text::ReasonEngine).to_string(),
            "library" => self.t(Text::ReasonLibrary).to_string(),
            maxbatch::STUCK => self.t(Text::ReasonStuck).to_string(),
            other => other.to_string(),
        }
    }

    fn poll(&mut self, answer: &mut Answer) {
        let Some(task) = &self.task else { return };
        let cancelled = task.cancelled();
        for event in task.poll() {
            match event {
                Event::Opened(result) => {
                    self.task = None;
                    self.opened(result);
                }
                Event::Copied(done) => {
                    if let Some(saving) = &mut self.saving {
                        saving.done = done;
                    }
                }
                Event::Saved(result) => {
                    self.task = None;
                    self.saved(result, cancelled, answer);
                }
                Event::Prepared(n, outcome) => {
                    let reason = outcome.err().map(|code| self.reason(&code));
                    if let Some(saving) = &mut self.saving {
                        saving.prepared = n + 1;
                        let lines = saving.job.as_deref().unwrap_or_default();
                        if let Some(reason) = reason {
                            let file = lines.get(n).and_then(|l| l.first()).map(|f| file_name(Path::new(f))).unwrap_or_default();
                            saving.warnings.push(format!("{file}: {reason}"));
                        }
                        if self.pack {
                            let values: [(&str, &dyn std::fmt::Display); 2] = [("done", &saving.prepared), ("count", &lines.len())];
                            self.status = fill(Text::CatalogPreparingPack.get(self.lang), &values);
                        }
                    }
                }
                Event::PrepareEnded(result) => {
                    self.task = None;
                    answer.saved = self.saving.as_ref().map(|s| s.dest.clone());
                    let warning = match result {
                        _ if cancelled => Some(self.t(Text::CatalogPrepareCancelled).to_string()),
                        Err(error) => Some(fill(self.t(Text::BatchFailed), &[("error", &error)])),
                        Ok(()) => None,
                    };
                    if let Some(saving) = &mut self.saving {
                        saving.warnings.extend(warning);
                    }
                    self.finish(Text::CatalogSaved);
                }
            }
        }
    }

    fn take_thumbs(&mut self, ctx: &egui::Context) {
        for loaded in self.loader.poll() {
            let texture = loaded.image.map(|img| {
                let size = [img.width() as usize, img.height() as usize];
                ctx.load_texture(&loaded.key, egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), TextureOptions::LINEAR)
            });
            self.textures.insert(loaded.key, texture);
        }
    }

    fn take_drops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        let Some(first) = dropped.first() else { return };
        if self.busy() {
            return;
        }
        if dropped.iter().all(|p| p.is_file() && Item::new(p, "").is_image()) {
            self.add_previews(&dropped);
        } else {
            self.open(&first.clone());
        }
    }

    fn top(&mut self, ui: &mut egui::Ui) {
        let idle = !self.busy();
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            ui.label(egui::RichText::new(self.t(Text::CatalogGo)).font(kit::strong(20.0)));
            ui.add_space(12.0);
            ui.add_enabled_ui(idle, |ui| {
                if kit::button(ui, Kind::Action, Some("catalog"), self.t(Text::CatalogOpenArchive)).clicked() {
                    let dialog = rfd::FileDialog::new().set_directory(&self.last_dir).add_filter("zip, rar, 7z", &archives::EXTENSIONS);
                    if let Some(path) = dialog.pick_file() {
                        self.open(&path);
                    }
                }
                if kit::button(ui, Kind::Action, Some("folder"), self.t(Text::CatalogOpenFolder)).clicked()
                    && let Some(path) = rfd::FileDialog::new().set_directory(&self.last_dir).pick_folder()
                {
                    self.open(&path);
                }
                let paste = kit::button(ui, Kind::Action, Some("image"), self.t(Text::CatalogPaste));
                if paste.on_hover_text(self.t(Text::CatalogPasteHint)).clicked() {
                    self.paste();
                }
            });
            if self.busy() {
                ui.spinner();
            }
            let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), egui::Sense::hover());
            let font = egui::FontId::proportional(12.5);
            kit::elided(ui.painter(), rect.left_center(), egui::Align2::LEFT_CENTER, &self.status, font, kit::pal(ui).muted, rect.width());
            if !self.status.is_empty() {
                response.on_hover_text(&self.status);
            }
        });
    }

    /// A list of files in its part of the window: files are dragged from one to another.
    fn bucket(&mut self, ui: &mut egui::Ui, bucket: Bucket, title: Text, area: Rect) {
        let p = kit::pal(ui);
        let rows: Vec<usize> = (0..self.entries.len()).filter(|&i| self.entries[i].bucket == bucket).collect();
        let head = Rect::from_min_size(area.min, Vec2::new(area.width(), 24.0));
        let place = Rect::from_min_max(egui::pos2(area.left(), head.bottom()), area.max);
        let text = format!("{}  ({})", self.t(title).to_uppercase(), rows.len());
        kit::elided(ui.painter(), head.left_center(), egui::Align2::LEFT_CENTER, &text, kit::mono_bold(11.0), p.muted, head.width());
        let zone = ui.interact(place, ui.scope_id().with(("bucket", title.get(Language::English))), egui::Sense::click());
        let over = zone.dnd_hover_payload::<usize>().is_some();
        let dropped = zone.dnd_release_payload::<usize>();
        let border = if over { Stroke::new(2.0, p.accent) } else { Stroke::new(1.0, p.border_hi) };
        ui.painter().rect(place, 0.0, p.surface, border, StrokeKind::Inside);
        let mut clicked = None;
        let mut action = None;
        kit::inside(ui, place.shrink(3.0), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let list = egui::ScrollArea::vertical().id_salt(title.get(Language::English)).auto_shrink(false);
            list.show_rows(ui, ROW, rows.len(), |ui, range| {
                for &i in &rows[range] {
                    let response = self.row(ui, i);
                    response.dnd_set_drag_payload(i);
                    if response.double_clicked() {
                        open_file(&self.entries[i].item);
                    } else if response.clicked() {
                        clicked = Some(i);
                    }
                    response.context_menu(|ui| {
                        action = self.row_menu(ui, i, bucket, rows.first() != Some(&i)).or(action.take());
                    });
                }
            });
        });
        if rows.is_empty() {
            let hint = match bucket {
                Bucket::Skip if self.source.is_none() => self.t(Text::CatalogHint),
                Bucket::Preview => self.t(Text::CatalogPreviewHint),
                _ => self.t(Text::CatalogDropHere),
            };
            let galley = ui.painter().layout(hint.to_string(), egui::FontId::proportional(12.0), p.faint, place.width() - 24.0);
            ui.painter().galley(place.center() - galley.size() / 2.0, galley, p.faint);
        }
        if let Some(i) = clicked {
            self.select(i, ui.input(|s| (s.modifiers.command, s.modifiers.shift)));
        }
        if let Some(i) = dropped {
            action = Some((*i, Some(bucket)));
        }
        if self.busy() {
            return;
        }
        match action {
            Some((i, Some(to))) => self.move_to(i, to),
            Some((i, None)) => {
                let entry = self.entries.remove(i);
                self.entries.insert(0, entry);
            }
            None => {}
        }
    }

    /// Where to take a file, or `None` to put it the first.
    fn row_menu(&self, ui: &mut egui::Ui, i: usize, bucket: Bucket, not_first: bool) -> Option<(usize, Option<Bucket>)> {
        let mut action = None;
        for (to, text) in [
            (Bucket::Max, Text::CatalogToMax),
            (Bucket::Preview, Text::CatalogToPreview),
            (Bucket::Maps, Text::CatalogToMaps),
            (Bucket::Skip, Text::CatalogToSkip),
        ] {
            if to != bucket && ui.button(self.t(text)).clicked() {
                action = Some((i, Some(to)));
            }
        }
        if bucket == Bucket::Preview && not_first && ui.button(self.t(Text::CatalogFirst)).clicked() {
            action = Some((i, None));
        }
        ui.separator();
        if ui.button(self.t(Text::CatalogOpenFile)).clicked() {
            open_file(&self.entries[i].item);
        }
        action
    }

    /// The Delete key: what is selected is not copied.
    fn delete_key(&mut self, ctx: &egui::Context) {
        if self.busy() || self.ask.is_some() || ctx.egui_wants_keyboard_input() || !ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            return;
        }
        for entry in self.entries.iter_mut().filter(|e| e.selected && e.bucket != Bucket::Skip) {
            (entry.bucket, entry.selected) = (Bucket::Skip, false);
        }
    }

    fn select(&mut self, i: usize, (ctrl, shift): (bool, bool)) {
        let bucket = self.entries[i].bucket;
        let anchor = self.entries.iter().position(|e| e.selected && e.bucket == bucket).filter(|_| shift).unwrap_or(i);
        let range = anchor.min(i)..=anchor.max(i);
        for (n, entry) in self.entries.iter_mut().enumerate() {
            entry.selected = match (ctrl, n == i) {
                (true, true) => !entry.selected,
                (true, false) => entry.selected,
                (false, _) => range.contains(&n) && entry.bucket == bucket,
            };
        }
    }

    /// Moves an entry, and the selected ones with it when it is one of them.
    fn move_to(&mut self, i: usize, to: Bucket) {
        let (from, all) = (self.entries[i].bucket, self.entries[i].selected);
        for (n, entry) in self.entries.iter_mut().enumerate() {
            let goes = n == i || (all && entry.selected && entry.bucket == from);
            entry.selected = goes;
            if goes {
                entry.bucket = to;
            }
        }
    }

    fn row(&mut self, ui: &mut egui::Ui, i: usize) -> egui::Response {
        let entry = &self.entries[i];
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), egui::Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let visuals = ui.visuals();
        if entry.selected {
            painter.rect_filled(rect, 0.0, visuals.selection.bg_fill);
        } else if response.hovered() {
            painter.rect_filled(rect, 0.0, visuals.faint_bg_color);
        }
        let key = entry.item.path.display().to_string();
        let box_ = egui::Rect::from_min_size(rect.min + Vec2::splat(2.0), Vec2::splat(ROW - 4.0));
        match self.textures.get(&key) {
            Some(Some(texture)) => {
                let size = texture.size_vec2();
                let fit = egui::Rect::from_center_size(box_.center(), size * (box_.width() / size.max_elem()));
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                painter.image(texture.id(), fit, uv, Color32::WHITE);
            }
            Some(None) => {}
            None if (entry.item.is_image() && entry.item.size < (40 << 20)) || entry.item.is_max() => self.loader.request(&key, &entry.item.path),
            None => {}
        }
        let engine = match (entry.item.is_max(), entry.engine) {
            (false, _) => "",
            (true, Engine::Corona) => "  ·  Corona",
            (true, Engine::VRay) => "  ·  V-Ray",
            (true, Engine::FStorm) => "  ·  FStorm",
            (true, Engine::Arnold) => "  ·  Arnold",
            (true, Engine::Other) => Text::EngineUnknown.get(self.lang),
        };
        let left = box_.right() + 6.0;
        let font = egui::FontId::proportional(12.5);
        let room = rect.right() - left - 8.0;
        kit::elided(&painter, egui::pos2(left, rect.top() + 5.0), egui::Align2::LEFT_TOP, &entry.item.name, font, visuals.text_color(), room);
        let small = egui::FontId::proportional(11.0);
        let detail = format!("{}{engine}", catalog::human_size(entry.item.size));
        painter.text(egui::pos2(left, rect.bottom() - 5.0), egui::Align2::LEFT_BOTTOM, detail, small, visuals.weak_text_color());
        let full = if entry.item.rel.is_empty() { entry.item.name.clone() } else { format!("{}\\{}", entry.item.rel, entry.item.name) };
        response.on_hover_text(full)
    }

    fn tree(&mut self, ui: &mut egui::Ui) {
        let hint = self.t(Text::CatalogFindFolder);
        ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text(hint).desired_width(f32::INFINITY));
        let filter = self.filter.clone();
        foldertree::show(ui, "catalog", &self.folders, &mut self.expanded, &filter, &mut self.dest);
    }

    fn new_folder(&mut self) {
        let name = catalog::clean_name(&self.field);
        let Some(parent) = self.dest.clone().filter(|_| !name.is_empty()) else { return };
        let path = parent.join(&name);
        if let Err(error) = std::fs::create_dir_all(&path) {
            self.status = fill(self.t(Text::CatalogSaveFailed), &[("error", &error)]);
            return;
        }
        foldertree::insert(&mut self.folders, &parent, &path);
        self.expanded.insert(norm_key(&parent));
        self.filter.clear();
        self.dest = Some(path);
    }

    /// The name and the folder; below, always in sight, the options and what is going to be saved.
    fn options(&mut self, ui: &mut egui::Ui, answer: &mut Answer) {
        let frame = egui::Frame::NONE.inner_margin(egui::Margin { top: 8, ..egui::Margin::ZERO });
        egui::Panel::bottom("catalog-below").frame(frame).resizable(false).show(ui, |ui| self.below(ui, answer));
        if self.entries.iter().filter(|e| e.item.is_max()).count() > 1 {
            let mut pack = self.pack;
            let tick = ui.add_enabled(!self.busy(), egui::Checkbox::new(&mut pack, self.t(Text::CatalogPack)));
            if tick.on_hover_text(self.t(Text::CatalogPackTip)).changed() {
                self.pack = pack;
                self.share_out();
            }
            ui.add_space(6.0);
        }
        kit::caption(ui, self.t(if self.pack { Text::CatalogPackName } else { Text::CatalogName }));
        let hint = if self.pack { self.t(Text::CatalogPackNoName) } else { "" };
        ui.add(egui::TextEdit::singleline(&mut self.name).hint_text(hint).desired_width(f32::INFINITY));
        ui.add_space(6.0);
        kit::caption(ui, self.t(Text::CatalogWhere));
        self.tree(ui);
    }

    fn below(&mut self, ui: &mut egui::Ui, answer: &mut Answer) {
        let can = self.dest.is_some() && !self.busy();
        let width = ui.available_width();
        ui.add_enabled_ui(can, |ui| {
            if kit::sized_button(ui, Kind::Action, Some("plus"), self.t(Text::CatalogNewFolder), width).clicked() {
                self.field.clear();
                self.ask = Some(Ask::NewFolder);
            }
        });
        ui.horizontal(|ui| {
            ui.weak(self.t(Text::CatalogMapsIn));
            let folder = if self.pack { &mut self.pack_maps } else { &mut self.maps_folder };
            ui.add(egui::TextEdit::singleline(folder).desired_width(f32::INFINITY));
        });
        if self.pack {
            self.pack_options(ui);
        } else {
            let maxes = self.maxes();
            let can = catalog::can_make_corona(&maxes);
            let tick = egui::Checkbox::new(&mut self.to_corona, Text::CatalogToCorona.get(self.lang));
            ui.add_enabled(can || maxes.is_empty(), tick).on_hover_text(self.t(Text::CatalogToCoronaHint));
        }
        let layers = self.t(Text::CatalogCleanLayers);
        ui.checkbox(&mut self.clean_layers, layers);
        ui.add_space(4.0);
        ui.allocate_ui(Vec2::new(width, 96.0), |ui| {
            ui.set_min_height(96.0);
            self.summary(ui);
        });
        self.bottom(ui, answer);
    }

    /// The folders of a pack with `.max` files, and the renderers its models are left in.
    fn pack_options(&mut self, ui: &mut egui::Ui) {
        let list: Vec<(&Item, Engine)> = self.entries.iter().map(|e| (&e.item, e.engine)).collect();
        let sources = pack::sources(&list);
        let libraries = pack::libraries(self.entries.iter().map(|e| &e.item));
        let came: Vec<Engine> = self.entries.iter().filter(|e| e.bucket == Bucket::Max).map(|e| e.engine).collect();
        if sources.len() > 1 {
            ui.weak(self.t(Text::CatalogSources));
            egui::ScrollArea::vertical().id_salt("catalog-sources").max_height(84.0).show(ui, |ui| {
                for source in &sources {
                    let mut on = self.entries.iter().any(|e| e.bucket == Bucket::Max && e.item.rel == source.rel);
                    let name = source.rel.rsplit('\\').next().unwrap_or_default();
                    let engine = if source.engine == Engine::Other { String::new() } else { format!("  ·  {}", engine_name(source.engine)) };
                    let label = format!("{name}  ·  {}{engine}", source.count);
                    if ui.add(egui::Checkbox::new(&mut on, label)).on_hover_text(&source.rel).changed() {
                        for entry in self.entries.iter_mut().filter(|e| e.item.is_max() && e.item.rel == source.rel) {
                            entry.bucket = if on { Bucket::Max } else { Bucket::Skip };
                        }
                    }
                }
            });
        }
        ui.weak(self.t(Text::CatalogVersions)).on_hover_text(self.t(Text::CatalogVersionsTip));
        for (n, engine) in ENGINES.into_iter().enumerate() {
            let from = pack::origin(&came, &libraries, engine);
            let how = match from {
                Some(From::Came) => Text::CatalogCame,
                Some(From::Library) => Text::CatalogFromLibrary,
                Some(From::Converted) => Text::CatalogFromVray,
                None => Text::CatalogNoVersion,
            };
            let label = format!("{}  ·  {}", engine_name(engine), self.t(how));
            let mut off = false;
            let on = if from.is_some() { &mut self.pack_engines[n] } else { &mut off };
            ui.add_enabled(from.is_some(), egui::Checkbox::new(on, label)).on_hover_text(Text::CatalogVersionsTip.get(self.lang));
        }
    }

    /// What a pack is going to leave.
    fn pack_summary(&self, ui: &mut egui::Ui, pack: &PackPlan) {
        let files = pack.plan.max_dsts.len() + pack.plan.made.len();
        let size = catalog::human_size(pack.size);
        let values: [(&str, &dyn std::fmt::Display); 3] = [("models", &pack.models), ("files", &files), ("size", &size)];
        ui.label(fill(self.t(Text::CatalogPackSum), &values));
        if let Some(dir) = &pack.plan.maps_dir {
            let count = pack.plan.ops.iter().filter(|(_, d)| d.parent() == Some(dir)).count();
            let values: [(&str, &dyn std::fmt::Display); 2] = [("count", &count), ("skipped", &pack.plan.skipped)];
            ui.label(format!("{}\\  ·  {}", file_name(dir), fill(self.t(Text::CatalogMapsCount), &values)));
        } else {
            ui.colored_label(kit::pal(ui).warn, self.t(Text::CatalogPackNoMaps));
        }
        if !pack.plan.made.is_empty() {
            ui.label(fill(self.t(Text::CatalogPackMade), &[("count", &pack.plan.made.len())]));
        }
        if pack.bare > 0 {
            ui.weak(fill(self.t(Text::CatalogPackBare), &[("count", &pack.bare)]));
        }
    }

    fn summary(&self, ui: &mut egui::Ui) {
        let Some(found) = &self.view.plan else {
            let text = if self.source.is_none() {
                Text::CatalogHint
            } else if !self.pack && catalog::clean_name(&self.name).is_empty() {
                Text::CatalogNeedName
            } else if self.dest.is_none() {
                Text::CatalogNeedFolder
            } else {
                Text::CatalogNeedFiles
            };
            // what went wrong in the last save: the bar above only has room for a line
            let told: Vec<&str> = self.status.lines().skip(1).filter(|_| self.source.is_none()).collect();
            if told.is_empty() {
                ui.weak(self.t(text));
            } else {
                let warn = kit::pal(ui).warn;
                egui::ScrollArea::vertical().id_salt("catalog-told").max_height(90.0).show(ui, |ui| ui.colored_label(warn, told.join("\n")));
            }
            return;
        };
        if self.pack {
            self.pack_summary(ui, found);
            return;
        }
        let plan = &found.plan;
        egui::ScrollArea::vertical().id_salt("catalog-summary").max_height(90.0).show(ui, |ui| {
            let top: Vec<&PathBuf> = plan.ops.iter().map(|(_, d)| d).filter(|d| d.parent() == self.dest.as_deref()).collect();
            for dst in &top {
                ui.label(file_name(dst));
            }
            for (_, dst) in &plan.corona {
                ui.label(format!("{}  ·  {}", file_name(dst), self.t(Text::CatalogMade)));
            }
            if let Some(dir) = &plan.maps_dir {
                let count = plan.ops.len() - top.len();
                let maps = dir.parent().map(file_name).unwrap_or_default();
                let values: [(&str, &dyn std::fmt::Display); 2] = [("count", &count), ("skipped", &plan.skipped)];
                ui.label(format!("{maps}\\{}\\  ·  {}", file_name(dir), fill(self.t(Text::CatalogMapsCount), &values)));
            }
            if self.paths(Bucket::Preview).is_empty() {
                ui.weak(self.t(Text::CatalogNoPreview));
            }
        });
    }

    fn question(&mut self, ctx: &egui::Context) {
        let Some(ask) = self.ask else { return };
        let text = match ask {
            Ask::NoMax => self.t(Text::CatalogAskNoMax).to_string(),
            Ask::Overwrite => {
                let list = &self.view.conflicts;
                let names: Vec<String> = list.iter().take(10).map(|p| p.display().to_string()).collect();
                let values: [(&str, &dyn std::fmt::Display); 2] = [("count", &list.len()), ("files", &names.join("\n"))];
                fill(self.t(Text::CatalogAskOverwrite), &values)
            }
            Ask::Password { wrong: false } => self.t(Text::CatalogPassword).to_string(),
            Ask::Password { wrong: true } => self.t(Text::CatalogWrongPassword).to_string(),
            Ask::NewFolder => {
                let parent = self.dest.as_ref().map(|d| d.display().to_string()).unwrap_or_default();
                fill(self.t(Text::CatalogAskFolder), &[("folder", &parent)])
            }
        };
        let mut choice = None;
        egui::Modal::new(egui::Id::unique("openlibrary-catalog-ask")).show(ctx, |ui| {
            ui.set_max_width(480.0);
            ui.label(text);
            if matches!(ask, Ask::Password { .. } | Ask::NewFolder) {
                let field = ui.add(egui::TextEdit::singleline(&mut self.field).desired_width(f32::INFINITY));
                field.request_focus();
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    choice = Some(true);
                }
            }
            ui.horizontal(|ui| {
                if kit::button(ui, Kind::Primary, None, self.t(Text::Continue)).clicked() {
                    choice = Some(true);
                }
                if kit::button(ui, Kind::Action, None, self.t(Text::Cancel)).clicked() {
                    choice = Some(false);
                }
            });
        });
        let Some(yes) = choice else { return };
        self.ask = None;
        match ask {
            Ask::Password { .. } if yes && !self.field.is_empty() => {
                let password = std::mem::take(&mut self.field);
                self.extract(Some(password));
            }
            Ask::Password { .. } => {
                self.source = None;
                self.status = self.t(Text::Cancelled).to_string();
            }
            Ask::NewFolder if yes => self.new_folder(),
            Ask::NoMax | Ask::Overwrite if yes => self.save(Some(ask)),
            _ => {}
        }
    }

    fn bottom(&mut self, ui: &mut egui::Ui, answer: &mut Answer) {
        if !self.busy() && !self.view.conflicts.is_empty() {
            ui.colored_label(kit::pal(ui).warn, self.t(Text::CatalogExists));
        }
        if let Some(saving) = &self.saving {
            let (done, all) = saving.job.as_ref().map_or((saving.done, saving.plan.ops.len()), |j| (saving.prepared, j.len()));
            let part = done as f32 / all.max(1) as f32;
            ui.add(egui::ProgressBar::new(part).desired_width(ui.available_width()).desired_height(8.0));
        }
        let width = (ui.available_width() - 8.0) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some(task) = &self.task {
                ui.add_enabled_ui(!task.cancelled(), |ui| {
                    if kit::sized_button(ui, Kind::Action, None, self.t(Text::Cancel), width).clicked() {
                        task.cancel();
                    }
                });
            } else if kit::sized_button(ui, Kind::Action, None, self.t(Text::Close), width).clicked() {
                answer.close = true;
            }
            let ready = !self.busy() && self.view.plan.is_some();
            ui.add_enabled_ui(ready, |ui| {
                if kit::sized_button(ui, Kind::Accent, Some("catalog"), self.t(Text::CatalogGo), width).clicked() {
                    self.save(None);
                }
            });
        });
    }

    /// Draws the window over the whole of the app's.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Answer {
        let mut answer = Answer::default();
        let ctx = ui.ctx().clone();
        self.poll(&mut answer);
        self.take_thumbs(&ctx);
        self.take_drops(&ctx);
        self.delete_key(&ctx);
        self.propose();
        self.look();
        let p = kit::pal(ui);
        let bar = egui::Frame::new().fill(p.sidebar).inner_margin(egui::Margin::symmetric(14, 8));
        egui::Panel::top("catalog-top").frame(bar).show(ui, |ui| self.top(ui));
        let side = egui::Frame::new().fill(p.sidebar).inner_margin(egui::Margin::same(14));
        let right = egui::Panel::right("catalog-options").frame(side).resizable(true).default_size(350.0).min_size(280.0);
        right.show(ui, |ui| self.options(ui, &mut answer));
        let main = egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::same(14));
        egui::CentralPanel::default().frame(main).show(ui, |ui| {
            let [skip, max, preview, maps] = lists(ui.available_rect_before_wrap());
            self.bucket(ui, Bucket::Skip, Text::CatalogSkip, skip);
            self.bucket(ui, Bucket::Max, Text::CatalogMax, max);
            self.bucket(ui, Bucket::Preview, Text::CatalogPreview, preview);
            self.bucket(ui, Bucket::Maps, Text::CatalogMaps, maps);
        });
        self.question(&ctx);
        answer
    }
}

fn engine_name(engine: Engine) -> &'static str {
    match engine {
        Engine::Corona => "Corona",
        Engine::VRay => "V-Ray",
        Engine::FStorm => "FStorm",
        Engine::Arnold => "Arnold",
        Engine::Other => "",
    }
}

/// Where the four lists go: what is not copied at the left, and the other three one over another.
fn lists(whole: Rect) -> [Rect; 4] {
    let gap = 12.0;
    let left = whole.width() * 0.42;
    let skip = Rect::from_min_size(whole.min, Vec2::new(left - gap / 2.0, whole.height()));
    let x = whole.left() + left + gap / 2.0;
    let part = (whole.height() - 2.0 * gap) / 9.0;
    let row =
        |top: f32, parts: f32| Rect::from_min_max(egui::pos2(x, whole.top() + top), egui::pos2(whole.right(), whole.top() + top + part * parts));
    [skip, row(0.0, 2.0), row(part * 2.0 + gap, 2.0), row(part * 4.0 + gap * 2.0, 5.0)]
}

/// Opens a file of the download to look at it. One that Windows would run is only shown in its folder: downloads are
/// not to be trusted.
fn open_file(item: &Item) {
    let text = ["txt", "pdf", "md", "rtf"];
    let extension = item.path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if item.is_image() || text.contains(&extension.as_str()) {
        crate::platform::open_document(&item.path);
    } else {
        crate::platform::reveal(&item.path);
    }
}

impl Drop for CatalogWindow {
    fn drop(&mut self) {
        self.task = None; // stops the work before its folder goes
        let _ = std::fs::remove_dir_all(&self.tmp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_lists_fill_the_window_and_do_not_touch() {
        let whole = Rect::from_min_size(egui::pos2(10.0, 50.0), Vec2::new(900.0, 600.0));
        let all = lists(whole);
        assert!(all.iter().all(|r| whole.expand(0.1).contains_rect(*r) && r.height() > 80.0));
        assert!((all[0].height() - 600.0).abs() < 0.1 && (all[3].bottom() - whole.bottom()).abs() < 0.1);
        for (i, a) in all.iter().enumerate() {
            assert!(all.iter().skip(i + 1).all(|b| !a.intersects(*b)));
        }
    }
}
