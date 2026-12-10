use shadcn_iced::prelude::*;
use std::path::PathBuf;

use iced::widget;

#[derive(Debug, Clone)]
pub enum Message {
    Open(PathBuf),
    Search(String),
}

pub enum Action {
    None,
    Open(PathBuf),
}

#[derive(Default)]
pub struct Projects {
    search: String,
}

impl Projects {
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::Open(path) => return Action::Open(path),
            Message::Search(search) => self.search = search,
        }

        Action::None
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        widget::row![
            input("Search recents", &self.search).on_input(Message::Search),
            button("Open")
        ]
        .spacing(4.0)
        .padding(4.0)
        .align_y(iced::Alignment::Center)
        .into()
    }
}
