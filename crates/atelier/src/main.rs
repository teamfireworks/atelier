use atelier::App;
use iced::Color;
use shadcn_iced::prelude::*;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .theme(|_: &App| {
            shadcn_iced::theme::dark()
                .accent(shadcn_iced::theme::Accent::Green)
                .radius_preset(shadcn_iced::theme::Radius::Small)
                .palette(|p| {
                    p.background = Color::from_rgb8(0x1c, 0x1c, 0x1c);
                    p.card = Color::from_rgb8(0x24, 0x24, 0x24);
                    p.popover = p.card;
                    p.sidebar = Color::from_rgb8(0x20, 0x20, 0x20);
                    p.muted = Color::from_rgb8(0x2c, 0x2c, 0x2c);
                    p.border = Color::from_rgb8(0x36, 0x36, 0x36);
                    p.input = p.border;
                })
                .radius(8.0)
                .name("Atelier")
                .build()
        })
        .shadcn_iced()
        .run()
}
