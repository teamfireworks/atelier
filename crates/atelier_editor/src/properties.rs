mod instance_field;
mod model;
mod row;
mod value_editor;

use crate::{
    picker::Picker,
    properties::{
        instance_field::InstanceField,
        model::{Category, Property},
        row::Row,
        value_editor::ValueEditor,
    },
};
use atelier_place::{Place, command::Command, session::Session, value::ValueExt as _};
use atelier_ui::{text_field::TextField, theme::Theme, toolbar::Toolbar};

#[derive(Clone, PartialEq, Eq, Hash)]
enum Node {
    Category(String),
    Property(ree::NameId),
    Component(ree::NameId, Vec<usize>),
}

#[derive(Default)]
struct Edits {
    changes: Vec<(ree::NameId, ree::Value)>,
    pick: Option<(ree::NameId, Box<str>)>,
}

impl Edits {
    fn apply(self, session: &mut Session, picker: &mut Picker, ids: &[ree::InstanceId]) {
        if let Some((name, class)) = self.pick {
            picker.toggle(ids, name, class);
        }

        for (name, value) in self.changes {
            session.push(Command::Batch(
                ids.iter()
                    .map(|&id| Command::SetProperty {
                        id,
                        name,
                        value: value.clone(),
                    })
                    .collect(),
            ));
        }
    }
}

#[derive(Clone, Copy)]
struct Field {
    name: ree::NameId,
    read_only: bool,
}

struct PropertyTree<'a> {
    place: &'a Place,
    picker: &'a Picker,
    ids: &'a [ree::InstanceId],
    edits: Edits,
}

impl PropertyTree<'_> {
    fn build(mut self, builder: &mut egui_ltreeview::TreeViewBuilder<Node>, search: &str) -> Edits {
        for category in Category::collect(self.place, self.ids, search) {
            builder.node(
                egui_ltreeview::NodeBuilder::dir(Node::Category(category.name.clone()))
                    .label(category.name),
            );

            for property in category.properties {
                self.add_property(builder, property);
            }

            builder.close_dir();
        }

        self.edits
    }

    fn add_property(
        &mut self,
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        mut property: Property,
    ) {
        let changed = if let Some(class) = property.instance_class.clone() {
            let (changed, pick) = self.add_instance(builder, &mut property);
            if pick {
                self.edits.pick = Some((property.name, class));
            }
            changed
        } else {
            let field = Field {
                name: property.name,
                read_only: property.read_only,
            };
            self.add_value(
                builder,
                field,
                &mut Vec::new(),
                &property.label,
                &mut property.value,
                property.mixed,
            )
        };

        if changed {
            self.edits.changes.push((property.name, property.value));
        }
    }

    fn add_instance(
        &self,
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        property: &mut Property,
    ) -> (bool, bool) {
        let place = self.place;
        let picking = self.picker.is_picking(property.name);
        let clearable = !property.is_parent(place);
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
                            clearable,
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
        &self,
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        field: Field,
        path: &mut Vec<usize>,
        label: &str,
        value: &mut ree::Value,
        mixed: bool,
    ) -> bool {
        let node = if path.is_empty() {
            Node::Property(field.name)
        } else {
            Node::Component(field.name, path.clone())
        };

        let id = egui::Id::new(("property", self.ids, field.name, path.as_slice()));
        let reflection = self.place.reflection();
        let components = if mixed {
            Vec::new()
        } else {
            value.components()
        };

        let mut changed = false;
        let add_row = |ui: &mut egui::Ui| {
            ui.spacing_mut().interact_size.y = Theme::of(ui).control_height;
            let response = Row::show(ui, label, |ui| {
                ui.add_enabled(
                    !field.read_only,
                    &mut ValueEditor {
                        id,
                        value: &mut *value,
                        reflection,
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
            if self.add_value(builder, field, path, component_label, &mut component, false) {
                value.set_component(index, &component);
                changed = true;
            }
            path.pop();
        }

        builder.close_dir();
        changed
    }
}

#[derive(Default)]
pub struct Properties {
    search: String,
    tree: egui_ltreeview::TreeViewState<Node>,
}

impl Properties {
    pub fn show(&mut self, ui: &mut egui::Ui, session: &mut Session, picker: &mut Picker) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search properties")
                    .min_width(ui.available_width()),
            );
        });

        if session.selection().is_empty() {
            ui.centered_and_justified(|ui| ui.weak("Nothing selected"));
            return;
        }

        let ids = session.selection().to_vec();
        let mut edits = Edits::default();

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                self.tree.set_selected(Vec::new());

                egui_ltreeview::TreeView::new(ui.make_persistent_id("properties"))
                    .allow_drag_and_drop(false)
                    .allow_multi_selection(false)
                    .show_state(ui, &mut self.tree, |builder| {
                        edits = PropertyTree {
                            place: session.place(),
                            picker: &*picker,
                            ids: &ids,
                            edits: Edits::default(),
                        }
                        .build(builder, &self.search);
                    })
            });

        edits.apply(session, picker, &ids);
    }
}
