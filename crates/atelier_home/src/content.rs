use iced::{Element, Length, widget};
use shadcn_iced::{prelude::*, sidebar};

use crate::{Home, Message, sort::Sort};

pub fn content(home: &Home) -> Element<'_, Message> {
    widget::column![
        widget::row![
            sidebar::trigger(Message::SidebarToggled(!home.sidebar_collapsed)),
            input("Search recent places", &home.search).on_input(Message::SearchChanged),
            select(Some(home.sort), Message::SortChanged)
                .option(Sort::LastModified, "Last Modified")
                .option(Sort::FileSize, "File size")
                .option(Sort::FilePath, "File path")
                .option(Sort::Alphabetical, "Alphabetical")
        ]
        .spacing(8.0)
        .height(28.0)
    ]
    .padding(8.0)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
