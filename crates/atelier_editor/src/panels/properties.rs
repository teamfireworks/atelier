use crate::panels::properties::{
    categories::{Property, categorize},
    instance_field::InstanceField,
    row::Row,
    value_editor::ValueEditor,
};
use atelier_place::{Place, datatypes};
use atelier_session::{Pick, Session, commands::Command};
use atelier_ui::{text_field::TextField, theme::Theme, toolbar::Toolbar};

mod categories;
mod instance_field;
mod row;
mod value_editor;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Node {
    Category(String),
    Property(ree::NameId),
    Component(ree::NameId, Vec<usize>),
}

struct Context<'a> {
    name: ree::NameId,
    read_only: bool,
    reflection: &'a ree::Reflection,
}

#[derive(Default)]
pub struct Properties {
    search: String,
    tree: egui_ltreeview::TreeViewState<Node>,
}

impl Properties {
    fn add_categories(
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        session: &mut Session,
        ids: &[ree::InstanceId],
        search: &str,
    ) {
        let mut changes = Vec::new();
        let mut pick_request = None;

        {
            let categories = categorize(session, ids, search);
            let picking = session.picking.as_ref().map(|pick| pick.name);
            let place = &session.place;
            let reflection = place.reflection();

            for category in categories {
                builder.node(
                    egui_ltreeview::NodeBuilder::dir(Node::Category(category.name.clone()))
                        .label(category.name),
                );

                for mut property in category.properties {
                    let changed = if property.instance_class.is_some() {
                        let is_picking = picking == Some(property.name);
                        let (changed, pick) =
                            Self::add_instance(builder, place, &mut property, is_picking);

                        if pick {
                            pick_request = property
                                .instance_class
                                .clone()
                                .map(|class| (property.name, class));
                        }

                        changed
                    } else {
                        let context = Context {
                            name: property.name,
                            read_only: property.read_only,
                            reflection,
                        };

                        Self::add_value(
                            builder,
                            &context,
                            &mut Vec::new(),
                            &property.label,
                            &mut property.value,
                            property.mixed,
                        )
                    };

                    if changed {
                        changes.push((property.name, property.value));
                    }
                }

                builder.close_dir();
            }
        }

        if let Some((name, class)) = pick_request {
            session.picking = match session.picking.take() {
                Some(pick) if pick.name == name => None,
                _ => Some(Pick {
                    ids: ids.to_vec(),
                    name,
                    class,
                }),
            };
        }

        for (name, value) in changes {
            for &id in ids {
                session.commands.push(Command::SetProperty {
                    id,
                    name,
                    value: value.clone(),
                });
            }
        }
    }

    fn add_instance(
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        place: &Place,
        property: &mut Property,
        picking: bool,
    ) -> (bool, bool) {
        let mut changed = false;
        let mut pick = false;

        builder.node(
            egui_ltreeview::NodeBuilder::leaf(Node::Property(property.name)).label_ui(|ui| {
                ui.spacing_mut().interact_size.y = Theme::of(ui).control_height;
                let response = Row::show(ui, &property.label, |ui| {
                    ui.add_enabled_ui(!property.read_only, |ui| {
                        let field = InstanceField {
                            value: &mut property.value,
                            place,
                            mixed: property.mixed,
                            picking,
                            clearable: property.label != "Parent",
                        }
                        .show(ui);

                        pick |= field.pick;
                        field.response
                    })
                    .inner
                });
                changed |= response.changed();
            }),
        );

        (changed, pick)
    }

    fn add_value(
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        context: &Context,
        path: &mut Vec<usize>,
        label: &str,
        value: &mut ree::Value,
        mixed: bool,
    ) -> bool {
        let node = if path.is_empty() {
            Node::Property(context.name)
        } else {
            Node::Component(context.name, path.clone())
        };

        let id = egui::Id::new(("property", context.name, path.as_slice()));
        let components = if mixed {
            Vec::new()
        } else {
            datatypes::components(value)
        };

        let mut changed = false;
        let add_row = |ui: &mut egui::Ui| {
            ui.spacing_mut().interact_size.y = Theme::of(ui).control_height;
            let response = Row::show(ui, label, |ui| {
                ui.add_enabled(
                    !context.read_only,
                    &mut ValueEditor {
                        id,
                        value: &mut *value,
                        reflection: context.reflection,
                        mixed,
                    },
                )
            });
            changed |= response.changed();
        };

        if components.is_empty() {
            builder.node(egui_ltreeview::NodeBuilder::leaf(node).label_ui(add_row));
            return changed;
        }

        builder.node(
            egui_ltreeview::NodeBuilder::dir(node)
                .default_open(false)
                .label_ui(add_row),
        );

        for (index, (component_label, mut component)) in components.into_iter().enumerate() {
            path.push(index);
            if Self::add_value(
                builder,
                context,
                path,
                component_label,
                &mut component,
                false,
            ) {
                datatypes::set_component(value, index, &component);
                changed = true;
            }
            path.pop();
        }

        builder.close_dir();
        changed
    }

    pub fn show(&mut self, ui: &mut egui::Ui, session: &mut Session) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search properties")
                    .min_width(ui.available_width()),
            );
        });

        if session.selection.is_empty() {
            ui.centered_and_justified(|ui| ui.weak("Nothing selected"));
            return;
        }

        let ids = session.selection.clone();

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                self.tree.set_selected(Vec::new());

                egui_ltreeview::TreeView::new(ui.make_persistent_id("properties"))
                    .allow_drag_and_drop(false)
                    .allow_multi_selection(false)
                    .show_state(ui, &mut self.tree, |builder| {
                        Self::add_categories(builder, session, &ids, &self.search);
                    })
            });
    }
}
