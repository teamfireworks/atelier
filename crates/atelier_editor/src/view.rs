use crate::{
    Editor,
    chrome::{Chrome, title_bar::TitleBar},
    panels::{PanelBehavior, PanelTree, Panels, default_tree, flatten_tabs},
};
use atelier_ui::theme::Theme;
use atelier_viewport::graphics::Graphics;

pub struct EditorView {
    pub editor: Editor,
    pub graphics: Graphics,
    pub panels: Panels,
    pub panel_tree: PanelTree,
}

impl EditorView {
    pub fn new(editor: Editor, graphics: Graphics) -> Self {
        Self {
            editor,
            graphics,
            panels: Panels::default(),
            panel_tree: default_tree(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        Chrome::show(ctx, &mut self.editor);

        if self.editor.picking.is_some()
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.editor.picking = None;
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
                        editor: &mut self.editor,
                        graphics: &mut self.graphics,
                        panels: &mut self.panels,
                        theme,
                    },
                    ui,
                )
            });

        if !self.editor.commands.is_empty() {
            self.editor.flush_commands();
            ctx.request_repaint();
        }
    }
}
