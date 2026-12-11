mod banner;
mod community;
mod content;
mod nav;
mod sort;

use shadcn_iced::sidebar;
use std::path::PathBuf;

use iced::{Length, widget};

use crate::{community::Link, content::content, nav::nav, sort::Sort};

#[derive(Debug, Clone)]
pub enum Message {
    SidebarToggled(bool),
    CreatePressed,
    OpenPressed,
    ScanPressed,
    LinkPressed(Link),

    SearchChanged(String),
    SortChanged(Sort),

    Open(PathBuf),
}

pub enum Action {
    None,
    Open(PathBuf),
}

#[derive(Default)]
pub struct Home {
    search: String,
    sidebar_collapsed: bool,

    sort: Sort,
    sort_search: String,
}

impl Home {
    pub fn title(&self) -> String {
        "Welcome to Atelier".into()
    }

    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::SidebarToggled(c) => self.sidebar_collapsed = c,
            Message::LinkPressed(link) => _ = open::that(link.url()),

            Message::SearchChanged(s) => self.search = s,
            Message::SortChanged(s) => self.sort = s,

            Message::Open(path) => return Action::Open(path),

            _ => {}
        }

        Action::None
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        widget::container(sidebar::layout(nav(&self), content(&self)))
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }
}
