use atelier_ui::load_icons;
use iced::Task;

#[derive(Debug, Clone)]
pub enum Message {
    Home(atelier_home::Message),
    IconsLoaded,
}

pub enum Screen {
    Home(atelier_home::Home),
}

pub struct App {
    pub screen: Screen,
}

impl App {
    pub const ID: &'static str = "org.teamfireworks.Atelier";

    pub fn new() -> (Self, Task<Message>) {
        (
            Self {
                screen: Screen::Home(atelier_home::Home::default()),
            },
            load_icons(Message::IconsLoaded),
        )
    }

    pub fn title(&self) -> String {
        match &self.screen {
            Screen::Home(home) => home.title(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match (&mut self.screen, message) {
            (Screen::Home(home), Message::Home(message)) => match home.update(message) {
                _ => {}
            },

            (_, _) => {}
        }

        Task::none()
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        match &self.screen {
            Screen::Home(home) => home.view().map(Message::Home),
        }
    }
}
