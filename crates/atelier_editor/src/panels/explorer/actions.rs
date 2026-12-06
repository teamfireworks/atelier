use crate::{
    Editor,
    commands::Command,
    panels::explorer::{hover::Hover, search::Search},
};

const DESELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Escape);
const SELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::A);

fn can_drop(editor: &Editor, dnd: &egui_ltreeview::DragAndDrop<ree::InstanceId>) -> bool {
    matches!(
        dnd.position,
        egui_ltreeview::DirPosition::First | egui_ltreeview::DirPosition::Last
    ) && dnd
        .source
        .iter()
        .all(|&id| editor.place.can_reparent_to(id, dnd.target))
}

pub fn handle(
    ui: &mut egui::Ui,
    editor: &mut Editor,
    actions: Vec<egui_ltreeview::Action<ree::InstanceId>>,
    response: &egui::Response,
    hover: Option<Hover>,
    filter: Option<&Search>,
) {
    for action in actions {
        match action {
            egui_ltreeview::Action::SetSelected(ids) if editor.picking.is_some() => {
                if let &[target] = ids.as_slice() {
                    editor.pick(target);
                }
            }

            egui_ltreeview::Action::SetSelected(ids) => {
                editor.commands.push(Command::SetSelection(ids));
            }

            egui_ltreeview::Action::Drag(dnd) if !can_drop(editor, &dnd) => {
                dnd.remove_drop_marker(ui);
            }

            egui_ltreeview::Action::Move(dnd) if can_drop(editor, &dnd) => {
                editor.commands.push(Command::Reparent {
                    ids: dnd.source,
                    parent: dnd.target,
                });
            }

            _ => {}
        }
    }

    if editor.picking.is_some() && response.contains_pointer() {
        let pickable = hover.is_some_and(|hover| hover.pickable);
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
