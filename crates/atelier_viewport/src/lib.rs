mod camera;
pub mod graphics;
mod render_thread;
mod scene;
mod texture;

use crate::{
    camera::Freecam, graphics::Graphics, render_thread::RenderThread, scene::SceneCache,
    texture::Texture,
};
use atelier_place::{Place, number::Narrow as _};
use atelier_ui::theme::Theme;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Viewport {
    camera: Option<Freecam>,
    scene: SceneCache,
    thread: Option<RenderThread>,
    submitted: Option<(Arc<ror::scene::Scene>, [u32; 2])>,
    texture: Texture,
    waiting: Option<Instant>,
}

impl Viewport {
    const PROGRESS_DELAY: Duration = Duration::from_millis(200);

    pub fn show(&mut self, ui: &mut egui::Ui, place: &Place, graphics: &Graphics) {
        let (rect, response) = egui::Frame::new()
            .inner_margin(ui.spacing().window_margin)
            .show(ui, |ui| {
                ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag())
            })
            .inner;

        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }

        let camera = self.camera.get_or_insert_with(|| Freecam::new(place));
        let moved = camera.update(ui, &response);
        let view = camera.view().request(ui, rect);
        let size = [view.width, view.height];

        let cached = self.scene.get(place, ui.ctx());
        let animated = cached.animated();
        let scene = cached.at_time(ui.input(|i| i.time).to_f32());

        let thread = self
            .thread
            .get_or_insert_with(|| RenderThread::new(graphics.renderer.clone(), ui.ctx().clone()));

        let changed = moved
            || self
                .submitted
                .as_ref()
                .is_none_or(|(last, last_size)| !Arc::ptr_eq(last, &scene) || *last_size != size);

        if changed {
            thread.submit(scene.clone(), view);
            self.submitted = Some((scene, size));
            self.waiting.get_or_insert_with(Instant::now);
        }

        match thread.latest() {
            Some(Ok(frame)) => {
                self.texture.present(frame, graphics);
                self.waiting = None;
            }
            Some(Err(error)) => {
                log::error!("render failed: {error:#}");
                self.waiting = None;
            }
            None => {}
        }

        self.texture.paint(ui, rect);
        self.show_progress(ui, rect);

        if animated {
            ui.ctx().request_repaint();
        }
    }

    fn show_progress(&self, ui: &egui::Ui, rect: egui::Rect) {
        let Some(since) = self.waiting else {
            return;
        };

        let elapsed = since.elapsed();
        if self.texture.is_available() && elapsed < Self::PROGRESS_DELAY {
            ui.ctx()
                .request_repaint_after(Self::PROGRESS_DELAY - elapsed);
            return;
        }

        let theme = Theme::of(ui);
        let size = egui::Vec2::splat(theme.control_height);
        let align = if self.texture.is_available() {
            egui::Align2::RIGHT_BOTTOM
        } else {
            egui::Align2::CENTER_CENTER
        };

        let spinner = align.align_size_within_rect(size, rect.shrink(theme.spacing));
        egui::Spinner::new().size(size.y).paint_at(ui, spinner);
    }
}
