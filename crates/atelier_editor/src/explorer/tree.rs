use crate::{
    class_icons::{ClassIcon, ClassIcons},
    explorer::{hover::Rows, search::Search},
    inserter::Inserter,
    picker::Picker,
};
use atelier_place::Place;
use atelier_ui::{button::Button, icons};
use std::cell::Cell;

pub struct ExplorerTree<'a> {
    pub place: &'a Place,
    pub picker: &'a Picker,
    pub inserter: &'a Inserter,
    pub add: &'a Cell<Option<(ree::InstanceId, egui::Pos2)>>,
    pub icons: &'a mut ClassIcons,
    pub search: Option<&'a Search>,
    pub rows: Rows<'a>,
}

impl ExplorerTree<'_> {
    pub fn build_roots(&mut self, builder: &mut egui_ltreeview::TreeViewBuilder<ree::InstanceId>) {
        let roots = match self.search {
            Some(search) => search.roots.clone(),
            None => self.place.children(self.place.world().game),
        };

        for id in roots {
            self.build(builder, id);
        }
    }

    fn build(
        &mut self,
        builder: &mut egui_ltreeview::TreeViewBuilder<ree::InstanceId>,
        id: ree::InstanceId,
    ) {
        let rows = self.rows;
        let name = self.place.name(id);

        let children = match self.search {
            Some(search) => search.children.get(&id).cloned().unwrap_or_default(),
            None => self.place.sorted_children(id),
        };

        let label: egui::WidgetText = match self.search {
            Some(search) if !search.is_match(id) => egui::RichText::new(name).weak().into(),
            _ => name.into(),
        };

        let pickable = self.picker.accepts(self.place, id);
        let picking = self.picker.is_active();
        let open = self.inserter.is_targeting(id);
        let add = self.add;

        let mut node = egui_ltreeview::NodeBuilder::dir(id)
            .default_open(self.search.is_some())
            .label_ui(move |ui| {
                let hovered = rows.track(ui, pickable);
                let dragging = ui.input(|input| input.pointer.is_decidedly_dragging());

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(label.clone()).truncate());

                    if open || (hovered && !picking && !dragging) {
                        let response = ui.add(
                            Button::default()
                                .leading_icon(icons::PLUS, icons::Style::Regular)
                                .selected(open),
                        );
                        if response.clicked() {
                            add.set(Some((id, response.rect.left_bottom())));
                        }
                    }
                });
            });

        if let Some(icon) = self
            .icons
            .get(self.place.reflection(), self.place.class_id(id))
        {
            node = node.icon(move |ui| {
                ui.add(ClassIcon(icon.clone()));
            });
        }

        if children.is_empty() {
            let nested = builder.parent_id().is_some();
            node = node.closer(move |ui, _| {
                if nested {
                    rows.paint_hook(ui);
                }
            });
        }

        if builder.node(node) {
            for child in children {
                self.build(builder, child);
            }
        }

        builder.close_dir();
    }
}
