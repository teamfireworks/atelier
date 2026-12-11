use iconflow::{Pack, Size, Style, try_icon};

pub fn load_icons<Message: Send + Clone + 'static>(on_loaded: Message) -> iced::Task<Message> {
    iced::Task::batch(iconflow::fonts().iter().map(move |f| {
        let message = on_loaded.clone();
        iced::font::load(f.bytes).map(move |_| message.clone())
    }))
}

pub fn tabler<'a>(name: &str) -> iced::widget::Text<'a> {
    let icon = try_icon(Pack::Tabler, name, Style::Regular, Size::Regular)
        .unwrap_or_else(|err| panic!("missing tabler icon {name}: {err:?}"));

    iced::widget::text(char::from_u32(icon.codepoint).unwrap_or('?'))
        .font(iced::Font::with_name(icon.family))
        .size(16)
        .line_height(1.0)
        .width(16)
        .height(16)
        .center()
}
