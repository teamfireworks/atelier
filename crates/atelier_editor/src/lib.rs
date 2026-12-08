pub mod actions;
mod class_icons;
pub mod explorer;
pub mod inserter;
pub mod layout;
pub mod output;
pub mod picker;
pub mod properties;
pub mod status_bar;

use std::rc::Rc;

use crate::{
    inserter::Inserter,
    layout::{Behavior, Layout, Panels},
    picker::Picker,
    status_bar::StatusBar,
};
use atelier_actions::action::Registry;
use atelier_place::session::Session;
use atelier_ui::theme::Theme;
use atelier_viewport::graphics::Graphics;

pub struct Editor {
    session: Session,
    graphics: Graphics,

    pub actions: Rc<Registry<Self>>,
    picker: Picker,
    inserter: Inserter,
    panels: Panels,
    layout: Layout,
}

impl Editor {
    const CANCEL_PICK: egui::KeyboardShortcut =
        egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Escape);

    pub fn new(session: Session, graphics: Graphics) -> Self {
        Self {
            session,
            graphics,

            actions: Rc::new(Self::actions()),
            picker: Picker::default(),
            inserter: Inserter::default(),
            panels: Panels::default(),
            layout: Layout::default(),
        }
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        StatusBar::show(ctx);

        if self.picker.is_active()
            && ctx.input_mut(|input| input.consume_shortcut(&Self::CANCEL_PICK))
        {
            self.picker.cancel();
        }

        self.inserter.show(ctx, &mut self.session);

        let theme = Theme::of_ctx(ctx);
        egui::CentralPanel::default()
            .frame(
                theme
                    .frame()
                    .inner_margin(egui::Margin::ZERO)
                    .outer_margin(egui::Margin::ZERO),
            )
            .show(ctx, |ui| {
                self.layout.show(
                    ui,
                    &mut Behavior {
                        session: &mut self.session,
                        picker: &mut self.picker,
                        inserter: &mut self.inserter,
                        graphics: &self.graphics,
                        panels: &mut self.panels,
                        theme,
                    },
                );
            });

        if self.session.has_pending() {
            self.session.flush();
            ctx.request_repaint();
        }
    }
}
