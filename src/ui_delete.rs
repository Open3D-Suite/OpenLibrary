// SPDX-License-Identifier: GPL-3.0-or-later
//! The question before deleting: what goes, file by file, and where it goes to.

use crate::kit::{self, Kind, button};
use crate::open3d_settings::Language;
use crate::task::{Task, Wake};
use crate::texts::{Text, fill};
use crate::trash;
use eframe::egui;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// How each file went, with its error.
type Moved = Vec<(PathBuf, Option<String>)>;

/// What came of it.
pub struct Done {
    /// The folders that have changed.
    pub folders: Vec<PathBuf>,
    /// Some folder went whole.
    pub whole: bool,
    /// What to tell.
    pub text: String,
}

pub enum Answer {
    Cancel,
    Done(Done),
}

struct Row {
    path: PathBuf,
    on: bool,
    dir: bool,
}

pub struct DeleteWindow {
    title: String,
    rows: Vec<Row>,
    roots: Vec<PathBuf>,
    moving: Option<Task<Moved>>,
    lang: Language,
    wake: Wake,
}

impl DeleteWindow {
    /// `None` when there is nothing to delete.
    pub fn new(names: &[String], files: Vec<PathBuf>, roots: Vec<PathBuf>, lang: Language, wake: Wake) -> Option<Self> {
        let title = match names {
            [only] => fill(Text::DeleteTitle.get(lang), &[("name", only)]),
            several => fill(Text::DeleteTitleMany.get(lang), &[("count", &several.len())]),
        };
        let files: BTreeSet<PathBuf> = files.into_iter().collect();
        let rows: Vec<Row> = files.into_iter().map(|path| Row { on: true, dir: path.is_dir(), path }).collect();
        (!rows.is_empty()).then_some(Self { title, rows, roots, moving: None, lang, wake })
    }

    fn t(&self, text: Text) -> &'static str {
        text.get(self.lang)
    }

    /// Where the deleted ones go.
    fn bin(&self) -> Option<PathBuf> {
        let first = self.rows.iter().find(|r| r.on).or_else(|| self.rows.first())?;
        trash::root_of(&self.roots, &first.path).map(trash::folder)
    }

    fn start(&mut self) {
        let files: Vec<PathBuf> = self.rows.iter().filter(|r| r.on).map(|r| r.path.clone()).collect();
        let (roots, day) = (self.roots.clone(), crate::library::today());
        self.moving = Some(Task::start(self.wake.clone(), move |link| {
            link.send(files.into_iter().map(|f| (f.clone(), trash::put_away(&roots, &f, &day).err())).collect());
        }));
    }

    fn done(&self, moved: &Moved) -> Done {
        let gone: Vec<&Path> = moved.iter().filter(|(_, e)| e.is_none()).map(|(f, _)| f.as_path()).collect();
        let errors: Vec<&String> = moved.iter().filter_map(|(_, e)| e.as_ref()).collect();
        let bin = self.bin().map(|b| b.display().to_string()).unwrap_or_default();
        let mut text = Vec::new();
        if !gone.is_empty() {
            text.push(fill(self.t(Text::DeleteDone), &[("count", &gone.len()), ("folder", &bin)]));
        }
        if let Some(error) = errors.first() {
            text.push(fill(self.t(Text::DeleteFailed), &[("count", &errors.len()), ("error", error)]));
        }
        let folders: BTreeSet<PathBuf> = gone.iter().filter_map(|f| f.parent()).map(Path::to_path_buf).collect();
        let whole = self.rows.iter().any(|r| r.dir && gone.contains(&r.path.as_path()));
        Done { folders: folders.into_iter().collect(), whole, text: text.join(" ") }
    }

    /// Draws the window; its answer, once.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Answer> {
        if let Some(moved) = self.moving.as_ref().and_then(|t| t.poll().pop()) {
            return Some(Answer::Done(self.done(&moved)));
        }
        let mut answer = None;
        let bin = self.bin();
        egui::Modal::new(egui::Id::unique("openlibrary-delete")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.0).clamp(320.0, 560.0));
            ui.heading(&self.title);
            ui.label(self.t(Text::DeleteHead));
            ui.add_space(4.0);
            ui.add_enabled_ui(self.moving.is_none(), |ui| {
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| self.list(ui));
                ui.add_space(6.0);
                let place = bin.as_ref().map(|b| b.display().to_string()).unwrap_or_default();
                ui.label(fill(self.t(Text::DeleteNote), &[("folder", &place)]));
                ui.label(egui::RichText::new(self.t(Text::DeleteScenes)).small().color(kit::pal(ui).muted));
                ui.add_space(6.0);
                answer = self.buttons(ui, bin.as_deref());
            });
        });
        answer
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        let folder = self.t(Text::DeleteFolder);
        ui.set_width(ui.available_width());
        for row in &mut self.rows {
            let name = row.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let parent = row.path.parent().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let text = if row.dir { format!("{parent}\\{name}  ·  {folder}") } else { name };
            ui.add(egui::Checkbox::new(&mut row.on, egui::RichText::new(text))).on_hover_text(row.path.display().to_string());
        }
    }

    fn buttons(&mut self, ui: &mut egui::Ui, bin: Option<&Path>) -> Option<Answer> {
        let mut answer = None;
        ui.horizontal(|ui| {
            let count = self.rows.iter().filter(|r| r.on).count();
            let go = fill(self.t(Text::DeleteGo), &[("count", &count)]);
            let go = ui.add_enabled_ui(count > 0, |ui| button(ui, Kind::Primary, None, &go).clicked()).inner;
            if go {
                self.start();
            }
            if button(ui, Kind::Action, None, self.t(Text::Cancel)).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                answer = Some(Answer::Cancel);
            }
            if let Some(bin) = bin
                && button(ui, Kind::Action, Some("folder"), self.t(Text::DeleteSee)).clicked()
            {
                crate::platform::reveal(bin);
            }
        });
        answer
    }
}
