use std::sync::LazyLock;

use iced::widget::svg;
use iced::{Element, Length};

static LOGOMARK: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/logomark.svg")));

pub fn logomark<'a, Message: 'a>(size: f32) -> Element<'a, Message> {
    svg(LOGOMARK.clone())
        .width(size)
        .height(size)
        .style(|theme, _| svg::Style {
            color: Some(shadcn_iced::theme::tokens(theme).palette.foreground),
        })
        .into()
}

static WORDMARK: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/wordmark.svg")));

pub fn wordmark<'a, Message: 'a>(height: f32) -> Element<'a, Message> {
    svg(WORDMARK.clone())
        .height(height)
        .width(Length::Shrink)
        .style(|theme, _| svg::Style {
            color: Some(shadcn_iced::theme::tokens(theme).palette.foreground),
        })
        .into()
}
