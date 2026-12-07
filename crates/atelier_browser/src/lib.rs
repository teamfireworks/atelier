pub mod banner;
pub mod recents;

use crate::{
    banner::Banner,
    recents::{Recents, view::RecentsView},
};
use atelier_ui::{
    button::Button, context_menu::ContextMenu, icons, theme::Theme, toolbar::Toolbar,
};
use std::path::PathBuf;

#[derive(Default)]
pub struct Browser {
    recents: RecentsView,
}

impl Browser {
    const TEMPLATE: &[u8] = include_bytes!("../assets/template.rbxl");
    const EXTENSION: &str = "rbxl";
    const FILTER_NAME: &str = "Roblox Studio Document";

    pub fn show(&mut self, ctx: &egui::Context, recents: &mut Recents) -> Option<PathBuf> {
        let theme = Theme::of_ctx(ctx);
        let mut open = None;

        Banner::show(ctx);

        egui::TopBottomPanel::top("browser_toolbar")
            .frame(egui::Frame::new().fill(theme.colors.background))
            .show_separator_line(false)
            .show(ctx, |ui| {
                Toolbar::show(ui, |ui| open = self.show_toolbar(ui, recents));
            });

        self.recents.show(ctx, recents).or(open)
    }

    fn show_toolbar(&mut self, ui: &mut egui::Ui, recents: &mut Recents) -> Option<PathBuf> {
        let mut open = None;

        if ui
            .add(
                Button::default()
                    .leading_icon(icons::PLUS, icons::Style::Regular)
                    .text("Create")
                    .accent(),
            )
            .clicked()
        {
            open = Self::create_place();
        }

        if ui
            .add(
                Button::default()
                    .leading_icon(icons::FOLDER, icons::Style::Regular)
                    .text("Import"),
            )
            .clicked()
        {
            open = Self::file_dialog().pick_file();
        }

        if ui
            .add(
                Button::default()
                    .leading_icon(icons::MAGNIFYING_GLASS, icons::Style::Regular)
                    .text("Scan"),
            )
            .clicked()
            && let Some(folder) = rfd::FileDialog::new().pick_folder()
        {
            recents.scan(&folder);
        }

        ui.add(self.recents.search());

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let more =
                ui.add(Button::default().leading_icon(icons::DOTS_THREE, icons::Style::Regular));
            ContextMenu.show_on_click(&more, |ui| {
                if ui.add(Button::default().text("Prune Missing")).clicked() {
                    recents.prune_missing();
                }

                if ui
                    .add(Button::default().text("Unlist All Places"))
                    .clicked()
                {
                    recents.clear();
                }
            });

            self.recents.sort.show(ui);
        });

        open
    }

    fn file_dialog() -> rfd::FileDialog {
        rfd::FileDialog::new().add_filter(Self::FILTER_NAME, &[Self::EXTENSION])
    }

    fn create_place() -> Option<PathBuf> {
        let mut path = Self::file_dialog().save_file()?;

        if path.extension().is_none() {
            path.set_extension(Self::EXTENSION);

            if path.exists() && !Self::confirm_overwrite(&path) {
                return None;
            }
        }

        match std::fs::write(&path, Self::TEMPLATE) {
            Ok(()) => Some(path),
            Err(error) => {
                log::error!("failed to create {}: {error}", path.display());
                None
            }
        }
    }

    fn confirm_overwrite(path: &std::path::Path) -> bool {
        let answer = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Replace existing place?")
            .set_description(format!("{} already exists. Replace it?", path.display()))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();

        matches!(answer, rfd::MessageDialogResult::Yes)
    }
}
