// SPDX-License-Identifier: GPL-3.0-or-later
//! Which folders inside those of a tab are shown: the ticks under each folder in the settings window. The folders are
//! read on threads, only those that are opened: they may be on a slow server.

use crate::kit;
use crate::library::{is_under, norm_key, subfolders, wildcard_match};
use crate::open3d_settings::Language;
use crate::texts::{Text, fill};
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

const ROW: f32 = 26.0;

enum Found {
    Inside(String, Vec<PathBuf>),
    Hide(Adopted),
}

/// A folder that took the place of some inside it, and what has to be hidden so that the tab shows the same.
pub struct Adopted {
    pub tab: usize,
    pub root: String,
    pub hide: Vec<PathBuf>,
}

/// The folders open in the list, and what is known to be in them.
pub struct FolderPicks {
    open: HashSet<String>,
    /// `None` while it is being read.
    inside: HashMap<String, Option<Vec<PathBuf>>>,
    send: Sender<Found>,
    receive: Receiver<Found>,
    waiting: usize,
    adopting: usize,
}

impl Default for FolderPicks {
    fn default() -> Self {
        let (send, receive) = channel();
        Self { open: HashSet::new(), inside: HashMap::new(), send, receive, waiting: 0, adopting: 0 }
    }
}

/// What to hide under `root` so that only `keep`, and what is in them, is left.
fn hide_but(root: &Path, keep: &HashSet<String>, list: &dyn Fn(&Path) -> Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for kid in list(&folder) {
            let key = norm_key(&kid);
            if keep.contains(&key) {
                continue;
            }
            let prefix = format!("{key}\\");
            if keep.iter().any(|k| k.starts_with(&prefix)) {
                pending.push(kid);
            } else {
                out.push(kid);
            }
        }
    }
    out
}

/// Hides a folder in a list, or shows it. What was hidden inside it is of no use any more when it is hidden whole.
fn set_hidden(hidden: &mut Vec<String>, folder: &Path, hide: bool) {
    let key = HashSet::from([norm_key(folder)]);
    hidden.retain(|h| if hide { !is_under(&key, Path::new(h)) } else { !key.contains(&norm_key(Path::new(h))) });
    if hide {
        hidden.push(folder.display().to_string());
    }
}

/// The hidden folders that still are inside one of the tab.
pub fn tidy(paths: &[String], hidden: &[String]) -> Vec<String> {
    let roots: HashSet<String> = paths.iter().map(|p| norm_key(Path::new(p))).collect();
    let inside = |h: &&String| is_under(&roots, Path::new(h)) && !roots.contains(&norm_key(Path::new(h)));
    hidden.iter().filter(inside).cloned().collect()
}

impl FolderPicks {
    fn ask(&mut self, work: impl FnOnce() -> Found + Send + 'static) {
        let send = self.send.clone();
        self.waiting += 1;
        std::thread::spawn(move || drop(send.send(work()))); // the window may be closed by then
    }

    /// Takes what the threads read. The folders that took the place of others are told, once each.
    pub fn poll(&mut self, ctx: &egui::Context) -> Vec<Adopted> {
        let mut out = Vec::new();
        while let Ok(found) = self.receive.try_recv() {
            self.waiting = self.waiting.saturating_sub(1);
            match found {
                Found::Inside(key, list) => drop(self.inside.insert(key, Some(list))),
                Found::Hide(adopted) => {
                    self.adopting = self.adopting.saturating_sub(1);
                    out.push(adopted);
                }
            }
        }
        if self.waiting > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        out
    }

    /// Finds out what else is in `root`, which takes the place of the folders `keep`, inside it.
    pub fn adopt(&mut self, tab: usize, root: &str, keep: &[String]) {
        let keep: HashSet<String> = keep.iter().map(|k| norm_key(Path::new(k))).collect();
        let root = root.to_string();
        self.adopting += 1;
        self.open.insert(norm_key(Path::new(&root)));
        self.ask(move || {
            let hide = hide_but(Path::new(&root), &keep, &|f| subfolders(f));
            Found::Hide(Adopted { tab, root, hide })
        });
    }

    /// Whether some folder is still being looked into for [`Self::adopt`].
    pub fn adopting(&self) -> bool {
        self.adopting > 0
    }

    /// The arrow that opens a folder; whether it is open.
    pub fn arrow(&mut self, ui: &mut egui::Ui, folder: &Path) -> bool {
        let key = norm_key(folder);
        let open = self.open.contains(&key);
        let (rect, response) = ui.allocate_exact_size(egui::Vec2::new(18.0, ROW), egui::Sense::click());
        if self.inside.get(&key).is_some_and(|k| k.as_ref().is_some_and(Vec::is_empty)) {
            return false;
        }
        let p = kit::pal(ui);
        let color = if response.hovered() { p.text } else { p.muted };
        let square = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(12.0));
        kit::paint_icon(ui.painter(), square, if open { "down" } else { "right" }, color);
        if response.clicked() {
            if open {
                self.open.remove(&key);
            } else {
                self.open.insert(key);
            }
        }
        open
    }

    /// The folders inside one, each with its tick. `names` are those hidden in every tab, which are not here.
    pub fn rows(&mut self, ui: &mut egui::Ui, folder: &Path, hidden: &mut Vec<String>, names: &[String], lang: Language) {
        self.inner(ui, folder, hidden, names, (lang, 1));
    }

    fn inner(&mut self, ui: &mut egui::Ui, folder: &Path, hidden: &mut Vec<String>, names: &[String], (lang, depth): (Language, usize)) {
        let key = norm_key(folder);
        let indent = depth as f32 * 18.0 + 4.0;
        let note = |ui: &mut egui::Ui, text: &str| {
            ui.horizontal(|ui| {
                ui.set_height(ROW);
                ui.add_space(indent + 20.0);
                ui.weak(text);
            });
        };
        let Some(list) = self.inside.get(&key).cloned() else {
            self.inside.insert(key.clone(), None);
            let path = folder.to_path_buf();
            self.ask(move || Found::Inside(key, subfolders(&path)));
            return;
        };
        let Some(list) = list else {
            note(ui, Text::Scanning.get(lang));
            return;
        };
        let file_name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let out = |p: &Path| names.iter().any(|n| wildcard_match(&n.trim().to_lowercase(), &file_name(p).to_lowercase()));
        let list: Vec<PathBuf> = list.into_iter().filter(|p| !out(p)).collect();
        if list.is_empty() {
            if depth == 1 {
                note(ui, Text::SetNoSubfolders.get(lang));
            }
            return;
        }
        let skip: HashSet<String> = hidden.iter().map(|h| norm_key(Path::new(h))).collect();
        let closed = is_under(&skip, folder);
        if list.len() > 1 && !closed {
            ui.horizontal(|ui| {
                ui.set_height(ROW);
                ui.add_space(indent + 20.0);
                ui.spacing_mut().item_spacing.x = 14.0;
                if ui.link(Text::SetShowAll.get(lang)).clicked() {
                    list.iter().for_each(|kid| set_hidden(hidden, kid, false));
                }
                if ui.link(Text::SetShowNone.get(lang)).clicked() {
                    list.iter().for_each(|kid| set_hidden(hidden, kid, true));
                }
            });
        }
        for kid in &list {
            let mut open = false;
            ui.horizontal(|ui| {
                ui.set_height(ROW);
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(indent);
                open = self.arrow(ui, kid);
                let mut on = !is_under(&skip, kid);
                let some = on && skip.iter().any(|h| h.starts_with(&format!("{}\\", norm_key(kid))));
                let tick = egui::Checkbox::new(&mut on, file_name(kid)).indeterminate(some);
                if ui.add_enabled(!closed, tick).on_hover_text(kid.display().to_string()).clicked() {
                    // one with some hidden inside shows them all first
                    if some {
                        let key = HashSet::from([norm_key(kid)]);
                        hidden.retain(|h| !is_under(&key, Path::new(h)));
                    } else {
                        set_hidden(hidden, kid, !on);
                    }
                }
            });
            if open {
                self.inner(ui, kid, hidden, names, (lang, depth + 1));
            }
        }
    }
}

/// "3 hidden", for the row of a folder of the tab.
pub fn hidden_note(folder: &str, hidden: &[String], lang: Language) -> String {
    let root = HashSet::from([norm_key(Path::new(folder))]);
    let count = hidden.iter().filter(|h| is_under(&root, Path::new(h))).count();
    if count == 0 { String::new() } else { fill(Text::SetHiddenCount.get(lang), &[("count", &count)]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn a_folder_takes_the_place_of_those_inside_it() {
        let list = |folder: &Path| -> Vec<PathBuf> {
            let kids: &[&str] = match norm_key(folder).as_str() {
                r"b:\tex" => &["01_A", "04_COM", "08_W", "ZZ"],
                r"b:\tex\04_com" => &["Overlay", "Stone"],
                other => panic!("{other} did not have to be read"),
            };
            kids.iter().map(|k| folder.join(k)).collect()
        };
        let keep = [r"b:\tex\01_a", r"b:\tex\04_com\overlay"].map(str::to_string).into();
        let mut hide = hide_but(Path::new(r"B:\Tex"), &keep, &list);
        hide.sort();
        assert_eq!(hide, [r"B:\Tex\04_COM\Stone", r"B:\Tex\08_W", r"B:\Tex\ZZ"].map(PathBuf::from));
    }

    #[test]
    fn hiding_a_folder_forgets_what_was_hidden_inside() {
        let mut hidden = texts(&[r"B:\Tex\A\old", r"B:\Tex\AB"]);
        set_hidden(&mut hidden, Path::new(r"b:\tex\a"), true);
        assert_eq!(hidden, [r"B:\Tex\AB", r"b:\tex\a"]);
        set_hidden(&mut hidden, Path::new(r"B:\Tex\A"), false);
        assert_eq!(hidden, [r"B:\Tex\AB"]);
    }

    #[test]
    fn what_is_out_of_the_tab_is_not_kept() {
        let hidden = texts(&[r"B:\Tex\A", r"B:\Other\A", r"B:\Tex"]);
        assert_eq!(tidy(&texts(&[r"b:\tex\"]), &hidden), [r"B:\Tex\A"]);
        assert_eq!(hidden_note(r"B:\Tex", &hidden[..2], Language::English), "1 hidden");
    }
}
