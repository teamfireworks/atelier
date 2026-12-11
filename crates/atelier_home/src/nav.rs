use atelier_ui::{logomark, tabler};
use iced::{Length, widget};
use shadcn_iced::{prelude::*, sidebar};

use crate::{Home, Message, community::Link};

pub const VERSION: &'static str = env!("CARGO_PKG_VERSION");

pub fn nav(home: &Home) -> sidebar::Sidebar<'_, Message> {
    sidebar()
        .header_item(
            sidebar::item(format!("Atelier {VERSION}"))
                .size(sidebar::Size::Lg)
                .icon_element(widget::container(logomark(24.0)).center(32.0))
                .content(
                    widget::column![
                        widget::text("Atelier")
                            .size(14)
                            .font(shadcn_iced::font::medium())
                            .line_height(1.25),
                        widget::text(VERSION).size(12).line_height(1.25),
                    ]
                    .width(Length::Fill),
                ),
        )
        .group(
            sidebar::group("Places")
                .item(
                    sidebar::item("Create")
                        .icon_element(tabler("plus"))
                        .on_press(Message::CreatePressed),
                )
                .item(
                    sidebar::item("Open")
                        .icon_element(tabler("folder"))
                        .on_press(Message::OpenPressed),
                )
                .item(
                    sidebar::item("Scan Folder")
                        .icon_element(tabler("folder-search"))
                        .on_press(Message::ScanPressed),
                ),
        )
        .group(
            sidebar::group("Community")
                .item(
                    sidebar::item("Discord")
                        .icon_element(tabler("brand-discord"))
                        .on_press(Message::LinkPressed(Link::Discord)),
                )
                .item(
                    sidebar::item("GitHub")
                        .icon_element(tabler("brand-github"))
                        .on_press(Message::LinkPressed(Link::GitHub)),
                )
                .item(
                    sidebar::item("YouTube")
                        .icon_element(tabler("brand-youtube"))
                        .on_press(Message::LinkPressed(Link::YouTube)),
                ),
        )
        .variant(sidebar::Variant::Inset)
        .collapsed(home.sidebar_collapsed)
}
