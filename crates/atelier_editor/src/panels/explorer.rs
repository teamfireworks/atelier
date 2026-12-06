use self::search::Search;
use crate::{Editor, commands::Command};
use atelier_ui::{
    class_icons::{ClassIcon, ClassIcons},
    text_field::TextField,
    theme::Theme,
    toolbar::Toolbar,
};
use std::cell::Cell;

mod query;
mod search;

const DESELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Escape);
const SELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::A);

const SERVICES: [&str; 19] = [
    "ReplicatedFirst",
    "ReplicatedStorage",
    "ServerStorage",
    "ServerScriptService",
    "Debris",
    "MaterialService",
    "Workspace",
    "Lighting",
    "CoreGui",
    "PluginGuiService",
    "RobloxPluginGuiService",
    "StarterGui",
    "SoundService",
    "Players",
    "StarterPack",
    "StarterPlayer",
    "Teams",
    "TextChatService",
    "VoiceChatService",
];

#[derive(Clone, Copy)]
struct Hover {
    row: egui::Rect,
    pickable: bool,
}

#[derive(Clone, Copy)]
struct Rows<'a> {
    layer: egui::LayerId,
    x: egui::Rangef,
    hover: &'a Cell<Option<Hover>>,
}

#[derive(Default)]
pub struct Explorer {
    search: String,
    filter: Option<Search>,
    tree: egui_ltreeview::TreeViewState<ree::InstanceId>,
    results: egui_ltreeview::TreeViewState<ree::InstanceId>,
    icons: ClassIcons,
}

impl Explorer {
    fn children(editor: &Editor, id: ree::InstanceId) -> Vec<ree::InstanceId> {
        let mut children = editor.place.children(id);
        children.sort_by_cached_key(|&child| {
            editor.place.class_name(child).to_lowercase() + &editor.place.name(child).to_lowercase()
        });
        children
    }

    fn can_drop(editor: &Editor, dnd: &egui_ltreeview::DragAndDrop<ree::InstanceId>) -> bool {
        matches!(
            dnd.position,
            egui_ltreeview::DirPosition::First | egui_ltreeview::DirPosition::Last
        ) && dnd
            .source
            .iter()
            .all(|&id| editor.place.can_reparent_to(id, dnd.target))
    }

    fn build_children_nodes(
        editor: &Editor,
        builder: &mut egui_ltreeview::TreeViewBuilder<ree::InstanceId>,
        icons: &mut ClassIcons,
        id: ree::InstanceId,
        rows: Rows<'_>,
        search: Option<&Search>,
    ) {
        let name = editor.place.name(id);

        let sorted;
        let children: &[ree::InstanceId] = match search {
            Some(search) => &search.children[&id],
            None => {
                sorted = Self::children(editor, id);
                &sorted
            }
        };

        let label: egui::WidgetText = match search {
            Some(search) if !search.matched.contains(&id) => {
                egui::RichText::new(name).weak().into()
            }
            _ => name.into(),
        };

        let pickable = editor
            .picking
            .as_ref()
            .is_some_and(|pick| editor.place.is_a(id, &pick.class));

        let mut node = egui_ltreeview::NodeBuilder::dir(id)
            .default_open(search.is_some())
            .label_ui(move |ui| {
                let row = egui::Rect::from_x_y_ranges(rows.x, ui.max_rect().y_range());
                if ui
                    .ctx()
                    .pointer_hover_pos()
                    .is_some_and(|pointer| row.contains(pointer))
                {
                    rows.hover.set(Some(Hover { row, pickable }));
                }

                ui.add(egui::Label::new(label.clone()).truncate());
            });

        let class = editor.place.class_id(id);
        if let Some(icon) = icons.get(editor.place.reflection(), class) {
            node = node.icon(move |ui| {
                ui.add(ClassIcon(icon.clone()));
            });
        }

        if children.is_empty() {
            let nested = builder.parent_id().is_some();
            node = node.closer(move |ui, _| {
                if nested && ui.layer_id() == rows.layer {
                    const HOOK_INSET: f32 = 2.0;

                    let rect = ui.max_rect();
                    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
                    let x = egui::Rangef::new(
                        rect.left() - HOOK_INSET,
                        rect.right() - Theme::of(ui).spacing,
                    );
                    ui.painter().hline(x, rect.center().y, stroke);
                }
            });
        }

        if builder.node(node) {
            for &child in children {
                Self::build_children_nodes(editor, builder, icons, child, rows, search);
            }
        }

        builder.close_dir();
    }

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
                let background = ui.painter().add(egui::Shape::Noop);
                let rows = Rows {
                    layer: ui.layer_id(),
                    x: ui.max_rect().x_range(),
                    hover: &hover,
                };

                let shown = egui_ltreeview::TreeView::new(ui.make_persistent_id("explorer"))
                    .show_state(ui, tree, |builder| match filter {
                        Some(search) => {
                            for &id in &search.roots {
                                Self::build_children_nodes(
                                    editor, builder, icons, id, rows, filter,
                                );
                            }
                        }
                        None => {
                            for service in SERVICES {
                                let game = editor.place.world().game;
                                let dom = editor.place.dom();
                                if let Some(id) = dom.find_child(game, service.as_bytes()) {
                                    Self::build_children_nodes(
                                        editor, builder, icons, id, rows, None,
                                    );
                                };
                            }
                        }
                    });

                if let Some(Hover { row, pickable }) = hover.get()
                    && shown.0.contains_pointer()
                {
                    let visuals = ui.visuals();
                    let fill = if editor.picking.is_some() && pickable {
                        visuals.selection.bg_fill
                    } else {
                        visuals.widgets.hovered.weak_bg_fill
                    };

                    ui.painter()
                        .set(background, egui::Shape::rect_filled(row, 0.0, fill));
                }

                shown
            })
            .inner;

        for action in actions {
            match action {
                egui_ltreeview::Action::SetSelected(ids) if editor.picking.is_some() => {
                    if let &[target] = ids.as_slice() {
                        editor.pick(target);
                    }
                }

                egui_ltreeview::Action::SetSelected(ids) => {
                    editor.commands.push(Command::SetSelection(ids))
                }

                egui_ltreeview::Action::Drag(dnd) if !Self::can_drop(editor, &dnd) => {
                    dnd.remove_drop_marker(ui);
                }

                egui_ltreeview::Action::Move(dnd) if Self::can_drop(editor, &dnd) => {
                    editor.commands.push(Command::Reparent {
                        ids: dnd.source,
                        parent: dnd.target,
                    });
                }

                _ => {}
            }
        }

        if editor.picking.is_some() && response.contains_pointer() {
            let pickable = hover.get().is_some_and(|hover| hover.pickable);
            ui.ctx().set_cursor_icon(if pickable {
                egui::CursorIcon::Crosshair
            } else {
                egui::CursorIcon::NotAllowed
            });
        }

        if ui.input_mut(|input| input.consume_shortcut(&DESELECT_ALL)) {
            editor.commands.push(Command::SetSelection(vec![]));
        } else if let Some(filter) = filter
            && response.has_focus()
            && ui.input_mut(|input| input.consume_shortcut(&SELECT_ALL))
        {
            editor
                .commands
                .push(Command::SetSelection(filter.matches.clone()));
        }
    }
}
