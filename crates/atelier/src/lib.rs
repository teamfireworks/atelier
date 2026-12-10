#[derive(Debug, Clone)]
pub enum Message {
    Projects(atelier_projects::Message),
}

pub enum View {
    Projects(atelier_projects::Projects),
}

pub struct App {
    pub view: View,
}

impl App {
    pub const NAME: &'static str = "Atelier";
    pub const ID: &'static str = "org.teamfireworks.Atelier";

    pub fn new() -> Self {
        Self {
            view: View::Projects(atelier_projects::Projects::default()),
        }
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match (&mut self.view, message) {
            (View::Projects(browser), Message::Projects(message)) => {
                match browser.update(message) {
                    _ => {}
                }
            }
        }

        iced::Task::none()
    }

    pub fn title(&self) -> String {
        match &self.view {
            _ => "Atelier".into(),
        }
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        match &self.view {
            View::Projects(browser) => browser.view().map(Message::Projects),
        }
    }
}
