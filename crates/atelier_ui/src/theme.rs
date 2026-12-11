use iced::{Application, Color, Font, Program, Theme};

pub const MARGIN: f32 = 6.0;
pub const GAP: f32 = 4.0;

pub const MONO_FAMILY: &str = "Katagami Mono";
pub const SANS_FAMILY: &str = "Katagami Sans";
pub const TEXT_FAMILY: &str = "Katagami Text";

pub const MONO: Font = Font::with_name(MONO_FAMILY);
pub const SANS: Font = Font::with_name(SANS_FAMILY);
pub const TEXT: Font = Font::with_name(TEXT_FAMILY);

pub const FONTS: [&[u8]; 10] = [
    include_bytes!("../assets/fonts/KatagamiMono-Italic[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiMono[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiRound-Italic[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiRound[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiSans-Italic[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiSans[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiSerif-Italic[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiSerif[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiText-Italic[wght].ttf"),
    include_bytes!("../assets/fonts/KatagamiText[wght].ttf"),
];

pub fn fonts<P: Program>(app: Application<P>) -> Application<P> {
    shadcn_iced::font::set_mono(MONO_FAMILY);
    shadcn_iced::font::set_sans(SANS_FAMILY);
    shadcn_iced::font::set_heading(Some(TEXT_FAMILY));
    FONTS.iter().fold(app, |app, font| app.font(*font))
}

pub fn dark() -> Theme {
    shadcn_iced::theme::dark()
        .radius_preset(shadcn_iced::theme::Radius::Small)
        .palette(|p| {
            let brand = Color::from_rgb8(0x08, 0xF2, 0x97);

            p.primary = brand;
            p.primary_foreground = Color::from_rgb8(0x0a, 0x0a, 0x0a);
            p.ring = brand;
            p.sidebar_primary = brand;
            p.sidebar_primary_foreground = p.primary_foreground;
            p.sidebar_ring = brand;

            p.background = Color::from_rgb8(0x1c, 0x1c, 0x1c);
            p.card = Color::from_rgb8(0x2f, 0x2f, 0x2f);
            p.popover = p.card;
            p.sidebar = Color::from_rgb8(0x20, 0x20, 0x20);
            p.muted = Color::from_rgb8(0x2e, 0x2e, 0x2e);
            p.border = Color::from_rgb8(0x3a, 0x3a, 0x3a);
            p.input = p.border;
        })
        .build()
}
