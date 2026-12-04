// SPDX-License-Identifier: GPL-3.0-or-later
//! The quick look: the image of a card, large, over the window; the arrows go to the cards beside it.

use crate::open3d_settings::Language;
use crate::task::Wake;
use crate::texts::Text;
use crate::thumbs;
use eframe::egui::{self, TextureHandle, TextureOptions, Vec2};
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex};

/// The longest side of the image, in pixels.
const LARGE: u32 = 2048;

/// A card: its name and where its image is.
pub type Look = (String, Option<PathBuf>);

/// What the loader is asked: the last card wanted, and whether the quick look is still open.
struct Wanted {
    next: Option<(usize, PathBuf)>,
    open: bool,
}

/// Loads one image at a time on a thread of its own. The last card asked for is the one loaded next (going
/// through the cards quickly does not load all of them, nor several at once), and closing never waits: a large
/// image on the server (an HDRI of 400 MB) may take long, and the window would hang until it came.
struct Loader {
    wanted: Arc<(Mutex<Wanted>, Condvar)>,
    results: Receiver<(usize, Option<RgbaImage>)>,
}

impl Loader {
    fn new(wake: Wake, load: fn(&std::path::Path) -> Option<RgbaImage>) -> Self {
        let wanted = Arc::new((Mutex::new(Wanted { next: None, open: true }), Condvar::new()));
        let (send, results) = channel();
        let shared = wanted.clone();
        std::thread::spawn(move || {
            loop {
                let job = {
                    let (lock, ready) = &*shared;
                    let Ok(mut w) = lock.lock() else { return };
                    while w.open && w.next.is_none() {
                        w = match ready.wait(w) {
                            Ok(w) => w,
                            Err(_) => return,
                        };
                    }
                    if !w.open {
                        return;
                    }
                    w.next.take()
                };
                if let Some((at, src)) = job {
                    let image = load(&src);
                    if send.send((at, image)).is_err() {
                        return; // closed meanwhile
                    }
                    wake();
                }
            }
        });
        Self { wanted, results }
    }

    fn ask(&self, at: usize, src: PathBuf) {
        let (lock, ready) = &*self.wanted;
        if let Ok(mut w) = lock.lock() {
            w.next = Some((at, src));
            ready.notify_one();
        }
    }

    /// What has come since the last call, for card `at`: `Some(image or None)` when it came.
    fn take(&self, at: usize) -> Option<Option<RgbaImage>> {
        self.results.try_iter().filter(|(i, _)| *i == at).last().map(|(_, image)| image)
    }
}

impl Drop for Loader {
    /// The thread ends after the image it is loading, without being waited for.
    fn drop(&mut self) {
        let (lock, ready) = &*self.wanted;
        if let Ok(mut w) = lock.lock() {
            (w.open, w.next) = (false, None);
            ready.notify_all();
        }
    }
}

fn load_large(src: &std::path::Path) -> Option<RgbaImage> {
    thumbs::load_large(src, LARGE)
}

pub struct QuickLook {
    items: Vec<Look>,
    at: usize,
    loader: Loader,
    texture: Option<TextureHandle>,
    failed: bool,
    lang: Language,
}

impl QuickLook {
    pub fn new(items: Vec<Look>, at: usize, lang: Language, wake: Wake) -> Self {
        let mut look = Self { items, at, loader: Loader::new(wake, load_large), texture: None, failed: false, lang };
        look.load();
        look
    }

    fn load(&mut self) {
        (self.texture, self.failed) = (None, false);
        match self.items.get(self.at).and_then(|(_, src)| src.clone()) {
            Some(src) => self.loader.ask(self.at, src),
            None => self.failed = true,
        }
    }

    fn step(&mut self, by: isize) {
        let to = self.at.saturating_add_signed(by).min(self.items.len().saturating_sub(1));
        if to != self.at {
            self.at = to;
            self.load();
        }
    }

    /// The card shown.
    pub fn at(&self) -> usize {
        self.at
    }

    /// Draws it over the whole window; `false` when it is closed.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        if let Some(image) = self.loader.take(self.at) {
            self.failed = image.is_none();
            self.texture = image.map(|img| {
                let size = [img.width() as usize, img.height() as usize];
                ctx.load_texture("quick-look", egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), TextureOptions::LINEAR)
            });
        }
        let whole = ctx.content_rect();
        let layer = egui::Area::new(egui::Id::unique("openlibrary-quick-look")).order(egui::Order::Foreground).fixed_pos(whole.min);
        let clicked = layer.show(ctx, |ui| self.paint(ui, whole)).inner;
        let (by, closed) = ctx.input(|i| {
            let pressed = |keys: &[egui::Key]| keys.iter().any(|k| i.key_pressed(*k));
            let wheel: f32 = i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum();
            let next = pressed(&[egui::Key::ArrowRight, egui::Key::ArrowDown]) || wheel < 0.0;
            let back = pressed(&[egui::Key::ArrowLeft, egui::Key::ArrowUp]) || wheel > 0.0;
            (isize::from(next) - isize::from(back), pressed(&[egui::Key::Space, egui::Key::Escape, egui::Key::Enter]))
        });
        if by != 0 {
            self.step(by);
        }
        !(clicked || closed)
    }

    /// `true` when it was clicked.
    fn paint(&self, ui: &mut egui::Ui, whole: egui::Rect) -> bool {
        let response = ui.allocate_rect(whole, egui::Sense::click());
        let painter = ui.painter_at(whole);
        painter.rect_filled(whole, 0.0, egui::Color32::from_black_alpha(242));
        let (light, dim) = (egui::Color32::from_gray(238), egui::Color32::from_gray(150));
        let room = egui::Rect::from_min_max(whole.min + Vec2::new(40.0, 30.0), whole.max - Vec2::new(40.0, 84.0));
        match &self.texture {
            Some(texture) => {
                let size = texture.size_vec2();
                let scale = (room.width() / size.x).min(room.height() / size.y).min(2.0);
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                painter.image(texture.id(), egui::Rect::from_center_size(room.center(), size * scale), uv, egui::Color32::WHITE);
            }
            None => {
                let text = if self.failed { Text::NoPreview } else { Text::Loading };
                painter.text(room.center(), egui::Align2::CENTER_CENTER, text.get(self.lang), egui::FontId::proportional(14.0), dim);
            }
        }
        let name = self.items.get(self.at).map_or("", |(name, _)| name.as_str());
        let at = egui::pos2(whole.center().x, whole.bottom() - 54.0);
        painter.text(at, egui::Align2::CENTER_CENTER, name, crate::kit::strong(17.0), light);
        let note = format!("{} / {}  ·  {}", self.at + 1, self.items.len(), Text::LookKeys.get(self.lang));
        painter.text(at + Vec2::new(0.0, 24.0), egui::Align2::CENTER_CENTER, note, egui::FontId::proportional(12.0), dim);
        response.clicked()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    static LOADS: AtomicUsize = AtomicUsize::new(0);

    /// An image as wide as the number its name is, after a while (as from the server).
    fn slow(src: &std::path::Path) -> Option<RgbaImage> {
        LOADS.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(300));
        let width = src.to_str()?.parse().ok()?;
        Some(RgbaImage::new(width, 1))
    }

    fn very_slow(_src: &std::path::Path) -> Option<RgbaImage> {
        std::thread::sleep(Duration::from_secs(3));
        None
    }

    fn quiet() -> Wake {
        Arc::new(|| {})
    }

    #[test]
    fn closing_does_not_wait_for_the_image() {
        let loader = Loader::new(quiet(), very_slow);
        loader.ask(0, PathBuf::from("huge.hdr"));
        std::thread::sleep(Duration::from_millis(50));
        let t0 = Instant::now();
        drop(loader);
        assert!(t0.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn the_last_card_asked_is_the_one_loaded() {
        let loader = Loader::new(quiet(), slow);
        loader.ask(0, PathBuf::from("1"));
        std::thread::sleep(Duration::from_millis(50)); // the first one is loading
        loader.ask(1, PathBuf::from("2"));
        loader.ask(2, PathBuf::from("3"));
        let t0 = Instant::now();
        let image = loop {
            if let Some(image) = loader.take(2) {
                break image;
            }
            assert!(t0.elapsed() < Duration::from_secs(5), "the image did not come");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(image.map(|i| i.width()), Some(3));
        assert_eq!(LOADS.load(Ordering::SeqCst), 2, "the card passed over is not loaded");
    }
}
