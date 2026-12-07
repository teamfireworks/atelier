use crate::{
    class_icons::{ClassIcon, ClassIcons},
    explorer::{hover::Rows, search::Search},
    picker::Picker,
};
use atelier_place::Place;

pub struct ExplorerTree<'a> {
    pub place: &'a Place,
    pub picker: &'a Picker,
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

        let mut node = egui_ltreeview::NodeBuilder::dir(id)
            .default_open(self.search.is_some())
            .label_ui(move |ui| {
                rows.track(ui, pickable);
                ui.add(egui::Label::new(label.clone()).truncate());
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
