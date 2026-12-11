use atelier::App;
use atelier_ui::AtelierApplication;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .atelier()
        .theme(shadcn_iced::theme::dark().build())
        .run()
}
