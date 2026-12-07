use crate::theme::Theme;

pub struct Toolbar;

impl Toolbar {
    pub fn separator(ui: &mut egui::Ui) {
        ui.add(egui::Separator::default().vertical().spacing(0.0));
    }

    pub fn show<R>(
        ui: &mut egui::Ui,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let theme = Theme::of(ui);

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            let inner = egui::Frame::new()
                .inner_margin(theme.margin())
                .show(ui, |ui| ui.horizontal(add_contents).inner)
                .inner;

            ui.add(egui::Separator::default().spacing(0.0));

            inner
        })
    }
}
