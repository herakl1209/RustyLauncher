// Code for theming svgs and mascots

use crate::App;
use iced::Color;
use iced::widget::svg;
use serde::{Deserialize, Serialize};

// these use currentColor with fill-opacity for theming
pub const BOBCAT: &str = include_str!("../assets/ferry/bobcat.svg");
pub const BOBCAT_HISS: &str = include_str!("../assets/ferry/bobcat_hiss.svg");
pub const CUDDLY_FERRIS: &str = include_str!("../assets/ferry/cuddlyferris.svg");
pub const FERRIS_EYES: &str = include_str!("../assets/ferry/ferriseyes.svg");

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum SillyIcon {
    Ferris,
    Blobcat,
    None,
}

impl SillyIcon {
    pub fn all() -> [SillyIcon; 3] {
        [SillyIcon::Ferris, SillyIcon::Blobcat, SillyIcon::None]
    }
}

impl std::fmt::Display for SillyIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub fn to_hex(c: Color) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        (c.r * 255.0) as u8,
        (c.g * 255.0) as u8,
        (c.b * 255.0) as u8,
    )
}

impl App {
    pub(crate) fn theme_svg(&self, raw: &str) -> svg::Handle {
        let fg = self
            .current_theme()
            .extended_palette()
            .background
            .base
            .color;
        self.theme_svg_fg(raw, fg)
    }

    pub(crate) fn theme_svg_fg(&self, raw: &str, fg_color: Color) -> svg::Handle {
        let fg = to_hex(fg_color);

        let recolored = raw.replace("currentColor", &fg);

        svg::Handle::from_memory(recolored.into_bytes())
    }
}
