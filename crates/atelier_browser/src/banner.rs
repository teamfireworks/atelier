use atelier_ui::{cover_image::CoverImage, theme::Theme};

pub struct Banner;

impl Banner {
    const HEIGHT: f32 = 120.0;
    const WORDMARK_HEIGHT: f32 = 72.0;

    const CAPTION: &str = "'Citadel of Windblown Abyss' by Miantoz1980";
    const CAPTION_URL: &str = "https://www.roblox.com/games/98711678607105/";

    const BACKGROUND: egui::ImageSource<'static> = egui::include_image!("../assets/background.png");
    const WORDMARK: egui::ImageSource<'static> = egui::include_image!("../assets/wordmark.png");

    pub fn show(ctx: &egui::Context) {
        egui::TopBottomPanel::top("browser_banner")
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let theme = Theme::of(ui);
                let banner = ui.add(
                    CoverImage::new(Self::BACKGROUND, Self::HEIGHT)
                        .align(egui::Align2::CENTER_CENTER),
                );

                let wordmark = egui::Image::new(Self::WORDMARK).max_height(Self::WORDMARK_HEIGHT);
                if let Some(size) = wordmark.load_and_calc_size(ui, banner.rect.size()) {
                    ui.put(
                        egui::Rect::from_center_size(banner.rect.center(), size),
                        wordmark,
                    );
                }

                let mut overlay = ui.new_child(
                    egui::UiBuilder::default()
                        .max_rect(banner.rect)
                        .layout(egui::Layout::bottom_up(egui::Align::Max)),
                );

                overlay.visuals_mut().hyperlink_color = theme.colors.caption();

                egui::Frame::new()
                    .inner_margin(theme.margin())
                    .show(&mut overlay, |ui| {
                        ui.hyperlink_to(Self::CAPTION, Self::CAPTION_URL);
                    });
            });
    }
}
