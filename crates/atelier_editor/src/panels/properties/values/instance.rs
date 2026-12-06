use atelier_place::Place;
use atelier_ui::{
    button::Button,
    icons::{self, Style},
    theme::Theme,
};

pub struct InstanceField<'a> {
    pub value: &'a mut ree::Value,
    pub place: &'a Place,
    pub mixed: bool,
    pub picking: bool,
    pub clearable: bool,
}

pub struct InstanceResponse {
    pub response: egui::Response,
    pub pick: bool,
}

impl InstanceField<'_> {
    pub fn show(self, ui: &mut egui::Ui) -> InstanceResponse {
        let theme = Theme::of(ui);
        let target = match &*self.value {
            ree::Value::Instance(id) if !self.mixed && self.place.exists(*id) => Some(*id),
            _ => None,
        };

        let clear_width = if self.clearable {
            theme.control_height + ui.spacing().item_spacing.x
        } else {
            0.0
        };

        let mut response = ui.add(
            Button::default()
                .text(if self.mixed {
                    egui::RichText::new("Mixed").weak()
                } else if let Some(id) = target {
                    egui::RichText::new(self.place.name(id))
                } else {
                    egui::RichText::default().weak()
                })
                .min_size(egui::vec2(
                    (ui.available_width() - clear_width).max(0.0),
                    theme.control_height,
                ))
                .selected(self.picking),
        );

        let pick = response.clicked();

        if self.clearable {
            let clear = ui.add_enabled(
                target.is_some() || self.mixed,
                Button::default().leading_icon(icons::X, Style::Regular),
            );

            if clear.clicked() {
                *self.value = ree::Value::Nil;
                response.mark_changed();
            }

            response = response.union(clear);
        }

        InstanceResponse { response, pick }
    }
}
