use atelier_ui::theme::Theme;

pub struct StatusBar;

impl StatusBar {
    pub fn show(ctx: &egui::Context) {
        let theme = Theme::of_ctx(ctx);

        egui::TopBottomPanel::bottom("editor_status_bar")
            .frame(theme.frame())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let fps = (1.0 / ui.input(|input| input.stable_dt)).round();
                    ui.weak(format!("FPS {fps}"));
                });
            });
    }
}
