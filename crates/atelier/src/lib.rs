use atelier_browser::{Browser, recents::Recents};
use atelier_editor::view::EditorView;
use atelier_place::Place;
use atelier_session::Session;
use atelier_ui::theme::Theme;
use atelier_viewport::graphics::Graphics;
use log::warn;
use std::sync::Arc;

pub enum Screen {
    Browser(Browser),
    Editor(EditorView),
}

pub struct App {
    screen: Screen,
    graphics: Graphics,
    recents: Recents,
}

impl App {
    pub const NAME: &'static str = "Atelier";
    pub const ID: &'static str = "org.teamfireworks.Atelier";

    pub fn new(cc: &eframe::CreationContext, gpu: Arc<ror::render::gpu::Gpu>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        atelier_ui::fonts::install(&cc.egui_ctx);
        Theme::default().install(&cc.egui_ctx);

        let mut recents = Recents::load(cc.storage);
        recents.prune_missing();

        let state_dir = eframe::storage_dir(Self::ID).unwrap_or_else(|| ".atelier".into());
        let assets = ror_assets::AssetConfig::new(state_dir.join("ror"));
        let graphics = Graphics::new(gpu, cc, assets).expect("viewport renderer");

        Self {
            screen: Screen::Browser(Browser::default()),
            graphics,
            recents,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        match &mut self.screen {
            Screen::Browser(browser) => match browser.show(ctx, &mut self.recents) {
                None => {}
                Some(path) => {
                    let Ok(place) = Place::open(&path, Default::default()) else {
                        warn!("failed to open place");
                        return;
                    };

                    let name = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();

                    self.screen =
                        Screen::Editor(EditorView::new(Session::new(place), self.graphics.clone()));

                    self.recents.opened(path, name);
                }
            },

            Screen::Editor(editor) => {
                editor.show(ctx);
            }
        };
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.recents.save(storage);
    }
}
