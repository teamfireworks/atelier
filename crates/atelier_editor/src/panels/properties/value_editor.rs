use atelier_place::datatypes::{self, number};
use atelier_ui::text_field::TextField;

pub struct ValueEditor<'a> {
    pub id: egui::Id,
    pub value: &'a mut ree::Value,
    pub reflection: &'a ree::Reflection,
    pub mixed: bool,
}

impl ValueEditor<'_> {
    fn is_text(&self) -> bool {
        match &*self.value {
            ree::Value::Number(_) => self.mixed,
            ree::Value::Bool(_) | ree::Value::EnumItem(_) | ree::Value::Color3(_) => false,
            other => datatypes::format(other).is_some(),
        }
    }

    fn text(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let current = if self.mixed {
            String::new()
        } else {
            datatypes::format(self.value).unwrap_or_default()
        };

        let hint = if self.mixed { "Mixed" } else { "" };
        let (mut response, committed) = text_input(ui, self.id, &current, hint);

        if let Some(text) = committed
            && text != current
            && let Some(value) = datatypes::parse(self.value, &text)
        {
            *self.value = value;
            response.mark_changed();
        }

        response
    }
}

impl egui::Widget for &mut ValueEditor<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        if self.is_text() {
            return self.text(ui);
        }

        let mixed = self.mixed;

        match &mut *self.value {
            ree::Value::Bool(v) => {
                let text = if self.mixed {
                    "Mixed"
                } else if *v {
                    "True"
                } else {
                    "False"
                };

                let mut response = ui.add(egui::Checkbox::new(v, text).indeterminate(mixed));
                if mixed && response.changed() {
                    *v = true;
                    response.mark_changed();
                }
                response
            }

            ree::Value::Color3(v) => {
                let mut rgb = [v.r, v.g, v.b];
                let response = ui.color_edit_button_rgb(&mut rgb);
                [v.r, v.g, v.b] = rgb;
                response
            }

            ree::Value::Number(v) => {
                ui.spacing_mut().interact_size.x = ui.available_width();
                ui.add(egui::DragValue::new(v).custom_formatter(|n, _| number::format(n)))
            }

            ree::Value::EnumItem(v) => {
                let reflection = self.reflection;
                let info = reflection.enum_item_info(*v);
                let selected = if mixed { "" } else { info.name.as_ref() };

                let mut picked = None;
                let mut response = egui::ComboBox::from_id_salt(self.id)
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for &item in &reflection.enums[info.enum_type as usize].items {
                            let name = reflection.enum_item_info(item).name.to_string();
                            if ui.selectable_label(!mixed && item == *v, name).clicked() {
                                picked = Some(item);
                            }
                        }
                    })
                    .response;

                if let Some(item) = picked {
                    *v = item;
                    response.mark_changed();
                }

                response
            }

            v => ui.add(
                egui::Label::new(egui::RichText::new(datatypes::summary(v)).weak()).truncate(),
            ),
        }
    }
}

fn text_input(
    ui: &mut egui::Ui,
    id: egui::Id,
    current: &str,
    hint: &str,
) -> (egui::Response, Option<String>) {
    let mut buffer = ui
        .data(|d| d.get_temp::<String>(id))
        .unwrap_or_else(|| current.to_owned());

    let response = ui.add(
        TextField::new(&mut buffer)
            .hint(hint)
            .min_width(ui.available_width()),
    );

    if response.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
        let cancelled = ui.input(|i| i.key_pressed(egui::Key::Escape));
        return (response, (!cancelled).then_some(buffer));
    }

    if response.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, buffer));
    }

    (response, None)
}
