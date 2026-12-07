mod hover;
mod query;
mod search;
mod tree;

use crate::{
    class_icons::ClassIcons,
    explorer::{
        hover::{Hover, HoverBackground, Rows},
        search::Search,
        tree::ExplorerTree,
    },
    inserter::Inserter,
    picker::Picker,
};
use atelier_place::{Place, command::Command, session::Session};
use atelier_ui::{text_field::TextField, theme::Theme, toolbar::Toolbar};
use std::cell::Cell;

type TreeAction = egui_ltreeview::Action<ree::InstanceId>;
type DragAndDrop = egui_ltreeview::DragAndDrop<ree::InstanceId>;

#[derive(Default)]
pub struct Explorer {
    search: String,
    filter: Option<Search>,
    tree: egui_ltreeview::TreeViewState<ree::InstanceId>,
    results: egui_ltreeview::TreeViewState<ree::InstanceId>,
    icons: ClassIcons,
}

impl Explorer {
    const DELETE_ALL: egui::KeyboardShortcut =
        egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Backspace);

    const DESELECT_ALL: egui::KeyboardShortcut =
        egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Escape);

    const SELECT_ALL: egui::KeyboardShortcut =
        egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::A);

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        session: &mut Session,
        picker: &mut Picker,
        inserter: &mut Inserter,
    ) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search instances")
                    .min_width(ui.available_width()),
            );
        });

        if self
            .filter
            .as_ref()
            .is_none_or(|filter| filter.is_stale(session.place(), &self.search))
        {
            self.filter = Search::new(session.place(), &self.search);
        }

        if self.filter.is_none() {
            self.results = Default::default();
        }

        let filter = self.filter.as_ref();
        let state = match filter {
            Some(_) => &mut self.results,
            None => &mut self.tree,
        };

        if state.selected() != session.selection() {
            state.set_selected(session.selection().to_vec());
        }

        let hover = Cell::new(None);
        let add = Cell::new(None);
        let place = session.place();
        let picking = picker.is_active();
        let icons = &mut self.icons;

        let (response, actions) = egui::ScrollArea::both()
            .auto_shrink(false)
            .show(ui, |ui| {
                let background = HoverBackground::reserve(ui);
                let mut tree = ExplorerTree {
                    place,
                    picker: &*picker,
                    inserter: &*inserter,
                    add: &add,
                    icons,
                    search: filter,
                    rows: Rows {
                        layer: ui.layer_id(),
                        x: ui.max_rect().x_range(),
                        hover: &hover,
                    },
                };

                let shown = egui_ltreeview::TreeView::new(ui.make_persistent_id("explorer"))
                    .show_state(ui, state, |builder| tree.build_roots(builder));

                background.paint(ui, hover.get(), &shown.0, picking);
                shown
            })
            .inner;

        if let Some((id, anchor)) = add.take() {
            let targets = if session.selection().contains(&id) {
                session.selection().to_vec()
            } else {
                vec![id]
            };
            inserter.open(targets, anchor);
            ui.ctx().request_repaint();
        }

        self.handle_actions(ui, session, picker, actions, &response, hover.get());
    }

    fn handle_actions(
        &self,
        ui: &mut egui::Ui,
        session: &mut Session,
        picker: &mut Picker,
        actions: Vec<TreeAction>,
        response: &egui::Response,
        hover: Option<Hover>,
    ) {
        for action in actions {
            match action {
                TreeAction::SetSelected(ids) if picker.is_active() => {
                    if let &[target] = ids.as_slice() {
                        picker.pick(session, target);
                    }
                }

                TreeAction::SetSelected(ids) => {
                    session.push(Command::SetSelection(ids));
                }

                TreeAction::Drag(dnd) if !Self::can_drop(session.place(), &dnd) => {
                    dnd.remove_drop_marker(ui);
                }

                TreeAction::Move(dnd) if Self::can_drop(session.place(), &dnd) => {
                    session.push(Command::Reparent {
                        ids: dnd.source,
                        parent: dnd.target,
                    });
                }

                _ => {}
            }
        }

        if picker.is_active() && response.contains_pointer() {
            let pickable = hover.is_some_and(|hover| hover.pickable);
            ui.ctx().set_cursor_icon(if pickable {
                egui::CursorIcon::Crosshair
            } else {
                egui::CursorIcon::NotAllowed
            });
        }

        if !response.has_focus() {
            return;
        }

        if ui.input_mut(|input| input.consume_shortcut(&Self::DELETE_ALL)) {
            session.push(Command::Destroy(session.selection().into()));
        } else if ui.input_mut(|input| input.consume_shortcut(&Self::DESELECT_ALL)) {
            session.push(Command::SetSelection(Vec::new()));
        } else if let Some(filter) = &self.filter
            && ui.input_mut(|input| input.consume_shortcut(&Self::SELECT_ALL))
        {
            session.push(Command::SetSelection(filter.matches.clone()));
        }
    }

    fn can_drop(place: &Place, dnd: &DragAndDrop) -> bool {
        matches!(
            dnd.position,
            egui_ltreeview::DirPosition::First | egui_ltreeview::DirPosition::Last
        ) && dnd
            .source
            .iter()
            .all(|&id| place.can_reparent_to(id, dnd.target))
    }
}
