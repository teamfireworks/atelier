use crate::{
    Editor,
    panels::explorer::{hover::Rows, search::Search},
};
use atelier_ui::{
    class_icons::{ClassIcon, ClassIcons},
    theme::Theme,
};

pub fn sorted_children(editor: &Editor, id: ree::InstanceId) -> Vec<ree::InstanceId> {
    let mut children = editor.place.children(id);
    children
        .sort_by_cached_key(|&child| (editor.place.class_name(child), editor.place.name(child)));
    children
}

pub fn build(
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
            sorted = sorted_children(editor, id);
            &sorted
        }
    };

    let label: egui::WidgetText = match search {
        Some(search) if !search.matched.contains(&id) => egui::RichText::new(name).weak().into(),
        _ => name.into(),
    };

    let pickable = editor
        .picking
        .as_ref()
        .is_some_and(|pick| editor.place.is_a(id, &pick.class));

    let mut node = egui_ltreeview::NodeBuilder::dir(id)
        .default_open(search.is_some())
        .label_ui(move |ui| {
            rows.track(ui, pickable);
            ui.add(egui::Label::new(label.clone()).truncate());
        });

    if let Some(icon) = icons.get(editor.place.reflection(), editor.place.class_id(id)) {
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
            build(editor, builder, icons, child, rows, search);
        }
    }

    builder.close_dir();
}
