use atelier_place::{Place, command::Command, session::Session};
use atelier_ui::{button::Button, text_field::TextField, theme::Theme};

struct Request {
    targets: Vec<ree::InstanceId>,
    anchor: egui::Pos2,
}

#[derive(Default)]
pub struct Inserter {
    request: Option<Request>,
    search: String,
}

impl Inserter {
    const CLOSE: egui::KeyboardShortcut =
        egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Escape);

    const VISIBLE_ROWS: f32 = 10.0;

    pub fn is_active(&self) -> bool {
        self.request.is_some()
    }

    pub fn is_targeting(&self, id: ree::InstanceId) -> bool {
        self.request
            .as_ref()
            .is_some_and(|request| request.targets.contains(&id))
    }

    pub fn open(&mut self, targets: Vec<ree::InstanceId>, anchor: egui::Pos2) {
        self.request = Some(Request { targets, anchor });
        self.search.clear();
    }

    pub fn cancel(&mut self) {
        self.request = None;
    }

    pub fn show(&mut self, ctx: &egui::Context, session: &mut Session) {
        let Some(anchor) = self.request.as_ref().map(|request| request.anchor) else {
            return;
        };

        let theme = Theme::of_ctx(ctx);
        let mut chosen = None;

        let area = egui::Area::new(egui::Id::new("inserter"))
            .order(egui::Order::Foreground)
            .fixed_pos(anchor)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.add(TextField::new(&mut self.search).hint("Search classes"))
                        .request_focus();

                    egui::ScrollArea::vertical()
                        .max_height(theme.row_height * Self::VISIBLE_ROWS)
                        .show(ui, |ui| {
                            for (class, name) in Self::classes(session.place(), &self.search) {
                                if ui.add(Button::default().ghost().text(name)).clicked() {
                                    chosen = Some(class);
                                }
                            }
                        });
                });
            });

        if let Some(class) = chosen
            && let Some(request) = self.request.take()
        {
            session.push(Command::Insert {
                parents: request.targets,
                class,
            });
        } else if area.response.clicked_elsewhere()
            || ctx.input_mut(|input| input.consume_shortcut(&Self::CLOSE))
        {
            self.cancel();
        }
    }

    fn classes<'p>(place: &'p Place, search: &str) -> Vec<(ree::ClassId, &'p str)> {
        let search = search.trim().to_lowercase();
        let reflection = place.reflection();

        let mut classes: Vec<_> = reflection
            .all_classes()
            .filter(|&info| {
                !info.service && info.creatable && info.name.to_lowercase().contains(&search)
            })
            .map(|info| (info.id, &*info.name))
            .collect();

        classes.sort_by_key(|&(_, name)| name);
        classes
    }
}
