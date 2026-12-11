mod branding;
mod icons;
pub mod theme;
pub use branding::*;
pub use icons::*;

use iced::{Application, Program};
use shadcn_iced::ApplicationExt;

pub trait AtelierApplication {
    fn atelier(self) -> Self;
}

impl<P: Program> AtelierApplication for Application<P> {
    fn atelier(self) -> Self {
        theme::fonts(self).shadcn_iced()
    }
}
