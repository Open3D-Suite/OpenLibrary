// SPDX-License-Identifier: GPL-3.0-or-later
//! What is still lost after relinking `.max` files, by type, to remove at once from all of them what is not wanted:
//! Corona's LUTs, environment HDRs and checkers come in many models and are almost never needed.

use crate::kit::{self, Kind, button};
use crate::missing::{Change, Edit, External, Leftover, base_name, leftovers};
use crate::open3d_settings::Language;
use crate::texts::{Text, fill};
use eframe::egui;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Remove(Vec<Edit>),
    /// See these `.max` one by one.
    List(Vec<PathBuf>),
    Leave,
}

struct Row {
    leftover: Leftover,
    on: bool,
    /// Their names without repeating, the most frequent first.
    names: Vec<String>,
}

pub struct LeftoversWindow {
    /// How the relinking went.
    summary: String,
    rows: Vec<Row>,
    lang: Language,
}

/// The names of the files, the most frequent first, with how many times each when there are several.
fn names(lost: &[(PathBuf, String)]) -> Vec<String> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for (_, stored) in lost {
        *count.entry(base_name(stored).to_string()).or_default() += 1;
    }
    let mut list: Vec<(String, usize)> = count.into_iter().collect();
    list.sort_by_key(|(_, n)| std::cmp::Reverse(*n)); // stable: by name among the rest
    list.into_iter().map(|(name, n)| if n > 1 { format!("{name} ({n})") } else { name }).collect()
}

impl LeftoversWindow {
    /// `None` when nothing is missing.
    pub fn new(summary: String, lacking: &[(PathBuf, External)], lang: Language) -> Option<Self> {
        let row = |leftover: Leftover| Row { on: leftover.disposable, names: names(&leftover.lost), leftover };
        let rows: Vec<Row> = leftovers(lacking).into_iter().map(row).collect();
        (!rows.is_empty()).then_some(Self { summary, rows, lang })
    }

    fn t(&self, text: Text) -> &'static str {
        text.get(self.lang)
    }

    /// What is ticked, as changes.
    fn edits(&self) -> Vec<Edit> {
        let on = self.rows.iter().filter(|r| r.on).flat_map(|r| &r.leftover.lost);
        on.map(|(file, stored)| (file.clone(), stored.clone(), Change::Remove)).collect()
    }

    /// The `.max` with something missing.
    fn files(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = self.rows.iter().flat_map(|r| &r.leftover.lost).map(|(file, _)| file.clone()).collect();
        out.sort();
        out.dedup();
        out
    }

    /// Draws the window; what was chosen, once.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<Choice> {
        let mut choice = None;
        egui::Modal::new(egui::Id::unique("openlibrary-leftovers")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.0).clamp(320.0, 560.0));
            ui.heading(self.t(Text::LeftTitle));
            ui.label(&self.summary);
            ui.add_space(6.0);
            ui.label(self.t(Text::LeftHead));
            ui.add_space(4.0);
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| self.list(ui));
            ui.add_space(6.0);
            ui.label(egui::RichText::new(self.t(Text::LeftNote)).small().color(kit::pal(ui).muted));
            ui.add_space(6.0);
            choice = self.buttons(ui);
        });
        choice
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        let checkers = self.t(Text::LeftCheckers);
        let p = kit::pal(ui);
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        for row in &mut self.rows {
            let what = row.leftover.extension.as_deref().unwrap_or(checkers);
            let all = row.names.join("\n");
            let response = ui
                .horizontal(|ui| {
                    ui.set_height(26.0);
                    let label = egui::RichText::new(format!("{what}  ·  {}", row.leftover.lost.len()));
                    let left = egui::Layout::left_to_right(egui::Align::Center);
                    ui.allocate_ui_with_layout(egui::vec2(150.0, 26.0), left, |ui| {
                        ui.set_min_width(150.0);
                        ui.checkbox(&mut row.on, label);
                    });
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::click());
                    let font = egui::FontId::proportional(12.0);
                    let at = rect.left_center();
                    kit::elided(ui.painter(), at, egui::Align2::LEFT_CENTER, &row.names.join(", "), font, p.muted, rect.width());
                    response
                })
                .inner;
            if response.clicked() {
                row.on = !row.on;
            }
            // a list of hundreds would not fit on the screen
            response.on_hover_text(all.lines().take(25).collect::<Vec<_>>().join("\n"));
        }
    }

    fn buttons(&self, ui: &mut egui::Ui) -> Option<Choice> {
        let edits = self.edits();
        let remove = fill(self.t(Text::LeftRemove), &[("count", &edits.len())]);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled_ui(!edits.is_empty(), |ui| button(ui, Kind::Primary, None, &remove)).inner.clicked() {
                return Some(Choice::Remove(edits));
            }
            if button(ui, Kind::Action, None, self.t(Text::LeftList)).on_hover_text(self.t(Text::LeftListTip)).clicked() {
                return Some(Choice::List(self.files()));
            }
            button(ui, Kind::Action, None, self.t(Text::LeftLeave)).clicked().then_some(Choice::Leave)
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::missing::State;

    fn lack(file: &str, stored: &str) -> (PathBuf, External) {
        (PathBuf::from(file), External { kind: "Bitmap".into(), stored: stored.into(), state: State::Missing })
    }

    #[test]
    fn luts_hdrs_and_checkers_come_ticked_and_the_maps_do_not() {
        let list = [lack("a.max", "x.cube"), lack("b.max", "oak.jpg"), lack("b.max", "sky.hdr"), lack("a.max", "checker.png")];
        let mut window = LeftoversWindow::new(String::new(), &list, Language::English).unwrap();
        let edit = |file: &str, stored: &str| (PathBuf::from(file), stored.to_string(), Change::Remove);
        assert_eq!(window.edits(), [edit("a.max", "x.cube"), edit("b.max", "sky.hdr"), edit("a.max", "checker.png")]);
        assert_eq!(window.files(), [PathBuf::from("a.max"), PathBuf::from("b.max")]);
        window.rows.iter_mut().for_each(|r| r.on = !r.on);
        assert_eq!(window.edits(), [edit("b.max", "oak.jpg")]);
    }

    #[test]
    fn nothing_missing_asks_nothing() {
        let near = (PathBuf::from("a.max"), External { kind: "Bitmap".into(), stored: "x.cube".into(), state: State::Nearby });
        assert!(LeftoversWindow::new(String::new(), &[near], Language::English).is_none());
    }

    #[test]
    fn a_name_is_told_once_with_its_count() {
        let lost = [("a.max", r"C:\1\b.cube"), ("a.max", "a.cube"), ("c.max", r"D:\b.cube")];
        assert_eq!(names(&lost.map(|(f, s)| (f.into(), s.into()))), ["b.cube (2)", "a.cube"]);
    }
}
