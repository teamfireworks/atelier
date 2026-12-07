use crate::recents::place::RecentPlace;
use std::{cmp::Ordering, fmt::Display};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Modified,
    Size,
    Path,
    Name,
}

impl Display for Sort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Modified => write!(f, "Last modified"),
            Self::Size => write!(f, "File size"),
            Self::Path => write!(f, "File path"),
            Self::Name => write!(f, "Name"),
        }
    }
}

impl Sort {
    pub const ALL: [Self; 4] = [Self::Modified, Self::Size, Self::Path, Self::Name];

    pub fn compare(self, lhs: &RecentPlace, rhs: &RecentPlace) -> Ordering {
        match self {
            Self::Modified => rhs.modified.cmp(&lhs.modified),
            Self::Size => rhs.size.cmp(&lhs.size),
            Self::Path => lhs.path.cmp(&rhs.path),
            Self::Name => lhs.name.to_lowercase().cmp(&rhs.name.to_lowercase()),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_id_salt("sort")
            .selected_text(format!("Sort: {self}"))
            .show_ui(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for sort in Self::ALL {
                    ui.selectable_value(self, sort, sort.to_string());
                }
            });
    }
}
