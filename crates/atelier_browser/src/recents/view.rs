use crate::recents::{Recents, place::RecentPlace, sort::Sort};
use atelier_ui::{button::Button, context_menu::ContextMenu, text_field::TextField, theme::Theme};
use std::path::PathBuf;

enum Action {
    Open(PathBuf),
    TogglePin(PathBuf),
    Unlist(PathBuf),
}

impl Action {
    fn apply(self, recents: &mut Recents) -> Option<PathBuf> {
        match self {
            Self::Open(path) => Some(path),
            Self::TogglePin(path) => {
                recents.toggle_pin(&path);
                None
            }
            Self::Unlist(path) => {
                recents.remove(&path);
                None
            }
        }
    }
}

#[derive(Default)]
pub struct RecentsView {
    search: String,
    pub(crate) sort: Sort,
    time: timeago::Formatter,
}

impl RecentsView {
    pub fn search(&mut self) -> TextField<'_> {
        TextField::new(&mut self.search).hint("Search recent places")
    }

    pub fn show(&mut self, ctx: &egui::Context, recents: &mut Recents) -> Option<PathBuf> {
        let theme = Theme::of_ctx(ctx);
        let mut action = None;

        let query = self.search.trim().to_lowercase();
        let mut places: Vec<&RecentPlace> = recents
            .iter()
            .filter(|place| place.matches(&query))
            .collect();
        places.sort_by(|a, b| self.sort.compare(a, b));
        let (pinned, unpinned): (Vec<_>, Vec<_>) =
            places.into_iter().partition(|place| place.pinned());

        egui::CentralPanel::default()
            .frame(theme.frame())
            .show(ctx, |ui| {
                let columns = Columns::measure(ui, recents.iter(), &self.time);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;

                    if !pinned.is_empty() {
                        Self::show_header(ui, "Pinned");
                        action = self.show_section(ui, &pinned, columns);
                        ui.add_space(theme.spacing);
                        Self::show_header(ui, "Recent");
                    }

                    if let Some(unpinned_action) = self.show_section(ui, &unpinned, columns) {
                        action = Some(unpinned_action);
                    }
                });
            });

        action?.apply(recents)
    }

    fn show_header(ui: &mut egui::Ui, title: &str) {
        ui.weak(title);
        ui.add_space(Theme::of(ui).spacing / 2.0);
    }

    fn show_section(
        &self,
        ui: &mut egui::Ui,
        places: &[&RecentPlace],
        columns: Columns,
    ) -> Option<Action> {
        let mut action = None;

        for &place in places {
            let response = ui.add(PlaceRow {
                place,
                time: &self.time,
                columns,
            });

            if response.clicked() {
                action = Some(Action::Open(place.path().to_path_buf()));
            }

            ContextMenu.show(&response, |ui| {
                if ui.add(Button::default().text("Open")).clicked() {
                    action = Some(Action::Open(place.path().to_path_buf()));
                }

                if ui.add(Button::default().text("Copy Path")).clicked() {
                    ui.ctx().copy_text(place.path().display().to_string());
                }

                let pin = if place.pinned() { "Unpin" } else { "Pin" };
                if ui.add(Button::default().text(pin)).clicked() {
                    action = Some(Action::TogglePin(place.path().to_path_buf()));
                }

                if ui.add(Button::default().text("Unlist")).clicked() {
                    action = Some(Action::Unlist(place.path().to_path_buf()));
                }
            });
        }

        action
    }
}

#[derive(Clone, Copy, Default)]
struct Columns {
    modified: f32,
    size: f32,
}

impl Columns {
    fn measure<'a>(
        ui: &egui::Ui,
        places: impl Iterator<Item = &'a RecentPlace>,
        time: &timeago::Formatter,
    ) -> Self {
        places.fold(Self::default(), |columns, place| Self {
            modified: place.modified_text(time).map_or(columns.modified, |text| {
                columns.modified.max(Self::text_width(ui, text))
            }),
            size: place.size_text().map_or(columns.size, |text| {
                columns.size.max(Self::text_width(ui, text))
            }),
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
}

struct PlaceRow<'a> {
    place: &'a RecentPlace,
    time: &'a timeago::Formatter,
    columns: Columns,
}

impl PlaceRow<'_> {
    fn content_height(ui: &egui::Ui) -> f32 {
        ui.text_style_height(&egui::TextStyle::Body) * 2.0
    }

    fn frame_height(ui: &egui::Ui) -> f32 {
        Self::content_height(ui) + 2.0 * Theme::of(ui).spacing
    }

    fn show_thumbnail(ui: &mut egui::Ui, size: f32) -> egui::Response {
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());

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
}

impl egui::Widget for PlaceRow<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self {
            place,
            time,
            columns,
        } = self;

        let theme = Theme::of(ui);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), Self::frame_height(ui)),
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
        ui.spacing_mut().item_spacing.x = theme.spacing;
        let height = Self::content_height(&ui);

        ui.allocate_ui_with_layout(
            egui::vec2(columns.size, height),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.set_min_width(columns.size);
                if let Some(text) = place.size_text() {
                    ui.weak(text);
                }
            },
        );

        ui.allocate_ui_with_layout(
            egui::vec2(columns.modified, height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(columns.modified);
                if let Some(text) = place.modified_text(time) {
                    ui.weak(text);
                }
            },
        );

        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            Self::show_thumbnail(ui, height);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(egui::Label::new(place.name()).truncate());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(place.path().display().to_string()).weak(),
                        )
                        .truncate(),
                    );
                },
            );
        });

        response
    }
}
