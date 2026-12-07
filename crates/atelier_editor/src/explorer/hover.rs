use atelier_ui::theme::Theme;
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
    const HOOK_INSET: f32 = 2.0;

    pub fn track(self, ui: &egui::Ui, pickable: bool) -> bool {
        let row = egui::Rect::from_x_y_ranges(self.x, ui.max_rect().y_range());
        let hovered = ui
            .ctx()
            .pointer_hover_pos()
            .is_some_and(|pointer| row.contains(pointer));

        if hovered {
            self.hover.set(Some(Hover { row, pickable }));
        }

        hovered
    }

    pub fn paint_hook(self, ui: &egui::Ui) {
        if ui.layer_id() != self.layer {
            return;
        }

        let rect = ui.max_rect();
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        let x = egui::Rangef::new(
            rect.left() - Self::HOOK_INSET,
            rect.right() - Theme::of(ui).spacing,
        );
        ui.painter().hline(x, rect.center().y, stroke);
    }
}

pub struct HoverBackground(egui::layers::ShapeIdx);

impl HoverBackground {
    pub fn reserve(ui: &egui::Ui) -> Self {
        Self(ui.painter().add(egui::Shape::Noop))
    }

    pub fn paint(self, ui: &egui::Ui, hover: Option<Hover>, tree: &egui::Response, picking: bool) {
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
            .set(self.0, egui::Shape::rect_filled(row, 0.0, fill));
    }
}
