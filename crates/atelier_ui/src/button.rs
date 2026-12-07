use crate::{
    icons,
    theme::{Palette, Theme},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Warning,
    Danger,
}

impl Tone {
    fn color(self, palette: &Palette) -> Option<egui::Color32> {
        match self {
            Self::Neutral => None,
            Self::Accent => Some(palette.accent),
            Self::Warning => Some(palette.warning),
            Self::Danger => Some(palette.danger),
        }
    }

    fn tint(self, visuals: &mut egui::Visuals, palette: &Palette, ghost: bool) {
        let Some(color) = self.color(palette) else {
            return;
        };

        let w = &mut visuals.widgets;

        if ghost {
            for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                state.fg_stroke.color = color;
            }
            return;
        }

        let on = palette.on(color);
        for (state, fill) in [
            (&mut w.inactive, color),
            (&mut w.hovered, palette.tone_hovered(color)),
            (&mut w.active, palette.tone_active(color)),
            (&mut w.open, palette.tone_active(color)),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.fg_stroke.color = on;
        }
    }
}

#[derive(Default)]
pub struct Button {
    leading: Option<egui::RichText>,
    text: Option<egui::WidgetText>,
    trailing: Option<egui::RichText>,
    tone: Tone,
    ghost: bool,
    selected: bool,
    min_size: Option<egui::Vec2>,
}

impl Button {
    pub fn text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn leading_icon(mut self, icon: &str, style: icons::Style) -> Self {
        self.leading = Some(style.text(icon));
        self
    }

    pub fn trailing_icon(mut self, icon: &str, style: icons::Style) -> Self {
        self.trailing = Some(style.text(icon));
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn min_size(mut self, min_size: egui::Vec2) -> Self {
        self.min_size = Some(min_size);
        self
    }

    pub fn accent(self) -> Self {
        self.tone(Tone::Accent)
    }

    pub fn warning(self) -> Self {
        self.tone(Tone::Warning)
    }

    pub fn danger(self) -> Self {
        self.tone(Tone::Danger)
    }

    pub fn ghost(mut self) -> Self {
        self.ghost = true;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_square(&self) -> bool {
        self.text.is_none() && self.leading.is_some() != self.trailing.is_some()
    }

    fn min_size_for(&self, theme: &Theme) -> egui::Vec2 {
        let height = theme.control_height;
        if let Some(min_size) = self.min_size {
            min_size
        } else if self.is_square() {
            egui::Vec2::splat(height)
        } else {
            egui::vec2(0.0, height)
        }
    }

    fn atoms(self) -> egui::Atoms<'static> {
        let mut atoms = egui::Atoms::default();
        if let Some(leading) = self.leading {
            atoms.push_right(leading);
        }
        if let Some(text) = self.text {
            atoms.push_right(text);
        }
        if let Some(trailing) = self.trailing {
            atoms.push_right(trailing);
        }
        atoms
    }
}

impl egui::Widget for Button {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = Theme::of(ui);
        let min_size = self.min_size_for(&theme);
        let Self {
            tone,
            ghost,
            selected,
            ..
        } = self;

        let button = egui::Button::new(self.atoms())
            .min_size(min_size)
            .selected(selected)
            .frame_when_inactive(!ghost);

        if tone == Tone::Neutral {
            return ui.add(button);
        }

        ui.scope(|ui| {
            tone.tint(ui.visuals_mut(), &theme.colors, ghost);
            ui.add(button)
        })
        .inner
    }
}
