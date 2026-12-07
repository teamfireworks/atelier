use crate::panels::explorer::{hover::Hover, search::Search};
use atelier_session::{Session, commands::Command};

const DESELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Escape);
const SELECT_ALL: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::A);

fn can_drop(session: &Session, dnd: &egui_ltreeview::DragAndDrop<ree::InstanceId>) -> bool {
    matches!(
        dnd.position,
        egui_ltreeview::DirPosition::First | egui_ltreeview::DirPosition::Last
    ) && dnd
        .source
        .iter()
        .all(|&id| session.place.can_reparent_to(id, dnd.target))
}

pub fn handle(
    ui: &mut egui::Ui,
    session: &mut Session,
    actions: Vec<egui_ltreeview::Action<ree::InstanceId>>,
    response: &egui::Response,
    hover: Option<Hover>,
    filter: Option<&Search>,
) {
    for action in actions {
        match action {
            egui_ltreeview::Action::SetSelected(ids) if session.picking.is_some() => {
                if let &[target] = ids.as_slice() {
                    session.pick(target);
                }
            }

            egui_ltreeview::Action::SetSelected(ids) => {
                session.commands.push(Command::SetSelection(ids));
            }

            egui_ltreeview::Action::Drag(dnd) if !can_drop(session, &dnd) => {
                dnd.remove_drop_marker(ui);
            }

            egui_ltreeview::Action::Move(dnd) if can_drop(session, &dnd) => {
                session.commands.push(Command::Reparent {
                    ids: dnd.source,
                    parent: dnd.target,
                });
            }

            _ => {}
        }
    }

    if session.picking.is_some() && response.contains_pointer() {
        let pickable = hover.is_some_and(|hover| hover.pickable);
        ui.ctx().set_cursor_icon(if pickable {
            egui::CursorIcon::Crosshair
        } else {
            egui::CursorIcon::NotAllowed
        });
    }

    if ui.input_mut(|input| input.consume_shortcut(&DESELECT_ALL)) {
        session.commands.push(Command::SetSelection(vec![]));
    } else if let Some(filter) = filter
        && response.has_focus()
        && ui.input_mut(|input| input.consume_shortcut(&SELECT_ALL))
    {
        session
            .commands
            .push(Command::SetSelection(filter.matches.clone()));
    }
}
