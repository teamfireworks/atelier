pub use egui_phosphor::regular::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Regular,
    Fill,
}

impl Style {
    pub const ALL: [Self; 2] = [Self::Regular, Self::Fill];

    fn font_name(self) -> &'static str {
        match self {
            Self::Regular => "phosphor-regular",
            Self::Fill => "phosphor-fill",
        }
    }

    fn variant(self) -> egui_phosphor::Variant {
        match self {
            Self::Regular => egui_phosphor::Variant::Regular,
            Self::Fill => egui_phosphor::Variant::Fill,
        }
    }

    fn family(self) -> egui::FontFamily {
        egui::FontFamily::Name(self.font_name().into())
    }

    pub fn text(self, icon: &str) -> egui::RichText {
        egui::RichText::new(icon).family(self.family())
    }

    pub fn register(self, fonts: &mut egui::FontDefinitions) {
        let name = self.font_name();
        fonts
            .font_data
            .insert(name.to_owned(), self.variant().font_data().into());
        fonts.families.insert(self.family(), vec![name.to_owned()]);
    }
}
