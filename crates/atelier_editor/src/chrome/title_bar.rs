use atelier_session::Session;

pub struct TitleBar;

impl TitleBar {
    pub fn show(ui: &mut egui::Ui, session: &mut Session) {
        ui.horizontal(|ui| {
            let fps = (1.0 / ui.input(|input| input.stable_dt)).round();
            ui.weak(format!("FPS {fps}"));
        });
    }
}
