use crate::{
    recents::{Recents, place::RecentPlace},
    sort::Sort,
};
use atelier_ui::{button::Button, context_menu::ContextMenu, text_field::TextField, theme::Theme};
use std::{path::PathBuf, time::SystemTime};

enum Action {
    Open,
    TogglePin,
    Unlist,
}

#[derive(Default)]
pub struct RecentsView {
    pub search: String,
    pub sort: Sort,
    pub time: timeago::Formatter,
}

impl RecentsView {
    pub fn search(&mut self) -> TextField<'_> {
        TextField::new(&mut self.search).hint("Search recent places")
    }

    fn show_header(ui: &mut egui::Ui, title: &str) {
        ui.weak(title);
        ui.add_space(Theme::of(ui).spacing / 2.0);
    }

    fn show_section(
        &self,
        ui: &mut egui::Ui,
        places: &[&RecentPlace],
        widths: (f32, f32),
    ) -> Option<(Action, PathBuf)> {
        let mut action = None;

        for &place in places {
            let response = ui.add(PlaceRow {
                place,
                time: &self.time,
                widths,
            });

            if response.clicked() {
                action = Some((Action::Open, place.path.clone()));
            }

            ContextMenu::default().show(&response, |ui| {
                if ui.add(Button::default().text("Open")).clicked() {
                    action = Some((Action::Open, place.path.clone()));
                }

                if ui.add(Button::default().text("Copy Path")).clicked() {
                    ui.ctx().copy_text(place.path.display().to_string());
                }

                if ui
                    .add(Button::default().text(if place.pinned { "Unpin" } else { "Pin" }))
                    .clicked()
                {
                    action = Some((Action::TogglePin, place.path.clone()));
                }

                if ui.add(Button::default().text("Unlist")).clicked() {
                    action = Some((Action::Unlist, place.path.clone()));
                }
            });
        }

        action
    }

    pub fn show(&mut self, ctx: &egui::Context, recents: &mut Recents) -> Option<PathBuf> {
        let theme = Theme::of_ctx(ctx);
        let mut action = None;

        let query = self.search.trim().to_lowercase();
        let mut places: Vec<&RecentPlace> = recents
            .places
            .iter()
            .filter(|place| place.matches(&query))
            .collect();
        places.sort_by(|a, b| self.sort.compare(a, b));
        let (pinned, unpinned): (Vec<_>, Vec<_>) =
            places.into_iter().partition(|place| place.pinned);

        egui::CentralPanel::default()
            .frame(theme.frame())
            .show(ctx, |ui| {
                let widths = column_widths(&recents.places, ui, &self.time);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;

                    if !pinned.is_empty() {
                        Self::show_header(ui, "Pinned");
                        action = self.show_section(ui, &pinned, widths);
                        ui.add_space(theme.spacing);
                        Self::show_header(ui, "Recent");
                    }

                    if let Some(unpinned_action) = self.show_section(ui, &unpinned, widths) {
                        action = Some(unpinned_action);
                    }
                });
            });

        match action? {
            (Action::Open, path) => Some(path),
            (Action::TogglePin, path) => {
                if let Some(place) = recents.get_mut(&path) {
                    place.pinned = !place.pinned;
                }
                None
            }
            (Action::Unlist, path) => {
                recents.remove(&path);
                None
            }
        }
    }
}

struct PlaceRow<'a> {
    place: &'a RecentPlace,
    time: &'a timeago::Formatter,
    widths: (f32, f32),
}

impl egui::Widget for PlaceRow<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let PlaceRow {
            place,
            time,
            widths: (modified_width, size_width),
        } = self;

        let theme = Theme::of(ui);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), frame_height(ui)),
            egui::Sense::click(),
        );

        if ui.rect_contains_pointer(rect) {
            ui.painter()
                .rect_filled(rect, theme.corner_radius(), theme.colors.surface());
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(theme.spacing, 0.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        ui.style_mut().interaction.selectable_labels = false;
        ui.spacing_mut().item_spacing.x = theme.spacing;
        let height = content_height(&ui);

        ui.allocate_ui_with_layout(
            egui::vec2(size_width, height),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.set_min_width(size_width);
                if let Some(text) = size_text(place) {
                    ui.weak(text);
                }
            },
        );

        ui.allocate_ui_with_layout(
            egui::vec2(modified_width, height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(modified_width);
                if let Some(text) = modified_text(place, time) {
                    ui.weak(text);
                }
            },
        );

        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            show_thumbnail(ui, height);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(egui::Label::new(&place.name).truncate());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(place.path.display().to_string()).weak(),
                        )
                        .truncate(),
                    );
                },
            );
        });

        response
    }
}

fn content_height(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body) * 2.0
}

fn frame_height(ui: &egui::Ui) -> f32 {
    content_height(ui) + 2.0 * Theme::of(ui).spacing
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.1} {}", UNITS[unit])
}

fn size_text(place: &RecentPlace) -> Option<String> {
    place.size.map(format_size)
}

fn modified_text(place: &RecentPlace, time: &timeago::Formatter) -> Option<String> {
    let since = SystemTime::now().duration_since(place.modified).ok()?;
    Some(if since.as_secs() <= 60 {
        "Just now".into()
    } else {
        time.convert(since)
    })
}

fn text_width(ui: &egui::Ui, text: String) -> f32 {
    egui::WidgetText::from(text)
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        )
        .size()
        .x
}

fn show_thumbnail(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());

    if ui.is_rect_visible(rect) {
        let theme = Theme::of(ui);
        let visuals = ui.visuals();
        ui.painter().rect(
            rect,
            theme.corner_radius(),
            visuals.extreme_bg_color,
            visuals.widgets.noninteractive.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }

    response
}

fn column_widths(places: &[RecentPlace], ui: &egui::Ui, time: &timeago::Formatter) -> (f32, f32) {
    places.iter().fold((0.0, 0.0), |(modified, size), place| {
        (
            modified_text(place, time).map_or(modified, |text| modified.max(text_width(ui, text))),
            size_text(place).map_or(size, |text| size.max(text_width(ui, text))),
        )
    })
}
