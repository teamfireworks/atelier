use self::{hover::Rows, search::Search};
use crate::Editor;
use atelier_ui::{class_icons::ClassIcons, text_field::TextField, theme::Theme, toolbar::Toolbar};
use std::cell::Cell;

mod actions;
mod hover;
mod nodes;
mod query;
mod search;

#[derive(Default)]
pub struct Explorer {
    search: String,
    filter: Option<Search>,
    tree: egui_ltreeview::TreeViewState<ree::InstanceId>,
    results: egui_ltreeview::TreeViewState<ree::InstanceId>,
    icons: ClassIcons,
}

impl Explorer {
    pub fn show(&mut self, ui: &mut egui::Ui, editor: &mut Editor) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search instances")
                    .min_width(ui.available_width()),
            )
        });

        if self
            .filter
            .as_ref()
            .is_none_or(|filter| filter.is_stale(editor, &self.search))
        {
            self.filter = Search::new(editor, &self.search);
        }

        if self.filter.is_none() {
            self.results = Default::default();
        }

        let filter = self.filter.as_ref();
        let icons = &mut self.icons;
        let tree = match filter {
            Some(_) => &mut self.results,
            None => &mut self.tree,
        };

        if tree.selected() != &editor.selection {
            tree.set_selected(editor.selection.clone());
        }

        let hover = Cell::new(None);

        let (response, actions) = egui::ScrollArea::both()
            .auto_shrink(false)
            .show(ui, |ui| {
                let background = hover::reserve(ui);
                let rows = Rows {
                    layer: ui.layer_id(),
                    x: ui.max_rect().x_range(),
                    hover: &hover,
                };

                let shown = egui_ltreeview::TreeView::new(ui.make_persistent_id("explorer"))
                    .show_state(ui, tree, |builder| match filter {
                        Some(search) => {
                            for &id in &search.roots {
                                nodes::build(editor, builder, icons, id, rows, filter);
                            }
                        }
                        None => {
                            for id in editor.place.children(editor.place.world().game) {
                                nodes::build(editor, builder, icons, id, rows, None);
                            }
                        }
                    });

                hover::paint(
                    ui,
                    background,
                    hover.get(),
                    &shown.0,
                    editor.picking.is_some(),
                );
                shown
            })
            .inner;

        actions::handle(ui, editor, actions, &response, hover.get(), filter);
    }
}
