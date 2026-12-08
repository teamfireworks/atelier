mod actions;

#[cfg(target_os = "macos")]
use atelier_actions::native::NativeMenu;
use atelier_actions::{action::Registry, keymap::Keymap};
use atelier_browser::{Browser, recents::Recents};
use atelier_editor::Editor;
use atelier_place::{Place, session::Session};
use atelier_ui::theme::Theme;
use atelier_viewport::graphics::Graphics;
use std::{path::Path, rc::Rc, sync::Arc};

pub enum Screen {
    Browser(Browser),
    Editor(Box<Editor>),
}

impl Default for Screen {
    fn default() -> Self {
        Self::Browser(Browser::default())
    }
}

pub struct App {
    screen: Screen,
    graphics: Graphics,
    recents: Recents,

    actions: Rc<Registry<App>>,
    keymap: Keymap,
    #[cfg(target_os = "macos")]
    native_menu: Option<NativeMenu>,
}

impl App {
    pub const NAME: &'static str = "Atelier";
    pub const ID: &'static str = "org.teamfireworks.Atelier";

    pub fn new(
        cc: &eframe::CreationContext,
        gpu: Arc<ror::render::gpu::Gpu>,
    ) -> anyhow::Result<Self> {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Theme::default().install(&cc.egui_ctx);

        let mut recents = Recents::load(cc.storage);
        recents.prune_missing();

        let state_dir = eframe::storage_dir(Self::ID).unwrap_or_else(|| ".atelier".into());
        let assets = ror_assets::AssetConfig::new(state_dir.join("ror"));
        let graphics = Graphics::new(gpu, cc, assets)?;

        let mut keymap =
            Keymap::parse(include_str!("../assets/keymap.json")).expect("default keymap");
        if let Some(text) = eframe::storage_dir(Self::ID)
            .and_then(|dir| std::fs::read_to_string(dir.join("keymap.json")).ok())
        {
            match Keymap::parse(&text) {
                Ok(user) => keymap.extend(user),
                Err(error) => log::warn!("keymap.json: {error:#}"),
            }
        }

        Ok(Self {
            screen: Screen::Browser(Browser::default()),
            graphics,
            recents,

            actions: Rc::new(Self::actions()),
            keymap,
            native_menu: Some(NativeMenu::new(&cc.egui_ctx)),
        })
    }

    fn open(&mut self, path: &Path) {
        let place = match Place::open(path, Default::default()) {
            Ok(place) => place,
            Err(error) => {
                log::error!("failed to open {}: {error:#}", path.display());
                return;
            }
        };

        self.screen = Screen::Editor(Box::new(Editor::new(
            Session::new(place),
            self.graphics.clone(),
        )));
        self.recents.opened(path);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let bar = self.menu();
        let mut pending = Vec::new();

        #[cfg(target_os = "macos")]
        if let Some(mut native) = self.native_menu.take() {
            native.sync(&bar, self);
            pending.extend(native.poll());
            self.native_menu = Some(native);
        }

        #[cfg(not(target_os = "macos"))]
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            pending.extend(bar.show(ui, self, &self.keymap));
        });

        pending.extend(
            self.keymap
                .pressed(ctx)
                .and_then(|name| self.find_action(name)),
        );

        for id in pending {
            self.dispatch(id);
        }

        match &mut self.screen {
            Screen::Browser(browser) => {
                if let Some(path) = browser.show(ctx, &mut self.recents) {
                    self.open(&path);
                }
            }

            Screen::Editor(editor) => editor.show(ctx),
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.recents.save(storage);
    }
}
