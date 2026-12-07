use crate::{
    chrome::Chrome,
    panels::{PanelBehavior, PanelTree, Panels, default_tree, flatten_tabs},
};
use atelier_session::Session;
use atelier_ui::theme::Theme;
use atelier_viewport::graphics::Graphics;

pub struct EditorView {
    pub session: Session,
    pub graphics: Graphics,
    pub panels: Panels,
    pub panel_tree: PanelTree,
}

impl EditorView {
    pub fn new(session: Session, graphics: Graphics) -> Self {
        Self {
            session,
            graphics,
            panels: Panels::default(),
            panel_tree: default_tree(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        Chrome::show(ctx, &mut self.session);

        if self.session.picking.is_some()
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.session.picking = None;
        }

        let theme = Theme::of_ctx(ctx);
        egui::CentralPanel::default()
            .frame(
                theme
                    .frame()
                    .inner_margin(egui::Margin::ZERO)
                    .outer_margin(egui::Margin::ZERO),
            )
            .show(ctx, |ui| {
                flatten_tabs(&mut self.panel_tree.tiles);
                self.panel_tree.ui(
                    &mut PanelBehavior {
                        session: &mut self.session,
                        graphics: &mut self.graphics,
                        panels: &mut self.panels,
                        theme,
                    },
                    ui,
                )
            });

        if !self.session.commands.is_empty() {
            self.session.flush_commands();
            ctx.request_repaint();
        }
    }
}
