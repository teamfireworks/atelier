use std::collections::HashMap;

static ROBLOX_CUSTOM: include_dir::Dir<'static> =
    include_dir::include_dir!("$CARGO_MANIFEST_DIR/assets/PLACEHOLDER_RobloxCustom");

#[derive(Default)]
pub struct ClassIcons {
    cache: HashMap<ree::ClassId, Option<egui::ImageSource<'static>>>,
}

impl ClassIcons {
    const SIZES: [&str; 2] = ["32x", "16x"];
    const SCALES: [&str; 4] = ["300", "200", "150", "100"];

    pub fn get(
        &mut self,
        reflection: &ree::Reflection,
        class: ree::ClassId,
    ) -> Option<egui::ImageSource<'static>> {
        self.cache
            .entry(class)
            .or_insert_with(|| {
                reflection
                    .class_chain(class)
                    .into_iter()
                    .rev()
                    .find_map(|class| Self::load(&reflection.class(class).name))
            })
            .clone()
    }

    fn load(name: &str) -> Option<egui::ImageSource<'static>> {
        Self::SIZES
            .into_iter()
            .flat_map(|size| {
                Self::SCALES
                    .into_iter()
                    .map(move |scale| format!("instance/{size}/{scale}/{name}.png"))
            })
            .find_map(|path| {
                let file = ROBLOX_CUSTOM.get_file(&path)?;
                Some(egui::ImageSource::Bytes {
                    uri: format!("bytes://RobloxCustom/{path}").into(),
                    bytes: file.contents().into(),
                })
            })
    }
}

pub struct ClassIcon(pub egui::ImageSource<'static>);

impl egui::Widget for ClassIcon {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let size = egui::Vec2::splat(ui.text_style_height(&egui::TextStyle::Body));
        ui.add(egui::Image::new(self.0).fit_to_exact_size(size))
    }
}
