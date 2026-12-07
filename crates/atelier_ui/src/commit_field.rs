use crate::text_field::TextField;

pub struct CommitField<'a> {
    id: egui::Id,
    current: &'a str,
    hint: egui::WidgetText,
}

pub struct Commit {
    pub response: egui::Response,
    pub text: Option<String>,
}

impl<'a> CommitField<'a> {
    pub fn new(id: egui::Id, current: &'a str) -> Self {
        Self {
            id,
            current,
            hint: egui::WidgetText::default(),
        }
    }

    pub fn hint(mut self, hint: impl Into<egui::WidgetText>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> Commit {
        let Self { id, current, hint } = self;

        let mut buffer = ui
            .data(|data| data.get_temp::<String>(id))
            .unwrap_or_else(|| current.to_owned());

        let response = ui.add(
            TextField::new(&mut buffer)
                .hint(hint)
                .min_width(ui.available_width()),
        );

        if response.lost_focus() {
            ui.data_mut(|data| data.remove::<String>(id));

            let cancelled = ui.input(|input| input.key_pressed(egui::Key::Escape));
            let text = (!cancelled && buffer != current).then_some(buffer);
            return Commit { response, text };
        }

        if response.has_focus() {
            ui.data_mut(|data| data.insert_temp(id, buffer));
        }

        Commit {
            response,
            text: None,
        }
    }
}
