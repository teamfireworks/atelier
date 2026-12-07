use atelier_ui::theme::Theme;

pub struct Row;

impl Row {
    pub fn show(
        ui: &mut egui::Ui,
        label: &str,
        add_value: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let theme = Theme::of(ui);
        let clip = ui.clip_rect();
        let left = ui.cursor().left();

        let scroll = &ui.spacing().scroll;
        let gutter = scroll.bar_inner_margin + scroll.bar_width + scroll.bar_outer_margin;
        let right = clip.right() - gutter;

        let (row, _) = ui.allocate_exact_size(
            egui::vec2((right - left).max(0.0), theme.row_height),
            egui::Sense::hover(),
        );

        let split = (clip.left() + clip.width() * theme.label_fraction).max(row.left());
        let name = egui::Rect::from_min_max(row.min, egui::pos2(split, row.max.y));
        let value = egui::Rect::from_min_max(egui::pos2(split, row.min.y), row.max);

        Self::cell(ui, name, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(label).weak()).truncate())
        });

        Self::cell(ui, value, add_value)
    }

    fn cell(
        ui: &mut egui::Ui,
        rect: egui::Rect,
        add_contents: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let theme = Theme::of(ui);
        let rect = rect - theme.interact_margin();

        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );

        child.set_clip_rect(rect.intersect(ui.clip_rect()));

        add_contents(&mut child)
    }
}
