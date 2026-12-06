use std::cell::Cell;

#[derive(Clone, Copy)]
pub struct Hover {
    pub row: egui::Rect,
    pub pickable: bool,
}

#[derive(Clone, Copy)]
pub struct Rows<'a> {
    pub layer: egui::LayerId,
    pub x: egui::Rangef,
    pub hover: &'a Cell<Option<Hover>>,
}

impl Rows<'_> {
    pub fn track(self, ui: &egui::Ui, pickable: bool) {
        let row = egui::Rect::from_x_y_ranges(self.x, ui.max_rect().y_range());
        if ui
            .ctx()
            .pointer_hover_pos()
            .is_some_and(|pointer| row.contains(pointer))
        {
            self.hover.set(Some(Hover { row, pickable }));
        }
    }
}

pub fn reserve(ui: &egui::Ui) -> egui::layers::ShapeIdx {
    ui.painter().add(egui::Shape::Noop)
}

pub fn paint(
    ui: &egui::Ui,
    background: egui::layers::ShapeIdx,
    hover: Option<Hover>,
    tree: &egui::Response,
    picking: bool,
) {
    let Some(Hover { row, pickable }) = hover else {
        return;
    };

    if !tree.contains_pointer() {
        return;
    }

    let visuals = ui.visuals();
    let fill = if picking && pickable {
        visuals.selection.bg_fill
    } else {
        visuals.widgets.hovered.weak_bg_fill
    };

    ui.painter()
        .set(background, egui::Shape::rect_filled(row, 0.0, fill));
}
