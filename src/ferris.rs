// Code for theming svgs and mascots

use crate::{App, Message};
use iced::widget::svg;
use iced::{Color, Element};
use serde::{Deserialize, Serialize};

// these are grayscale btw
pub const FERRIS: &str = include_str!("./ferry/ferris.svg");
pub const CORRO: &str = include_str!("./ferry/corro.svg");
pub const FERRIS_THINK: &str = include_str!("./ferry/ferristhink.svg");

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum SillyIcon {
    Ferris,
    Corro,
}

impl SillyIcon {
    pub fn all() -> [SillyIcon; 2] {
        [SillyIcon::Ferris, SillyIcon::Corro]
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

impl App<'_> {
    pub(crate) fn theme_svg(&self, raw: &str) -> svg::Handle {
        let fg = self.theme().extended_palette().background.base.color;
        self.theme_svg_fg(raw, fg)
    }

    pub(crate) fn theme_svg_fg(&self, raw: &str, fg_color: Color) -> svg::Handle {
        let theme = self.theme();
        let palette = theme.extended_palette();

        let fg = to_hex(fg_color);
        let muted = to_hex(palette.background.strong.color);
        let bg = to_hex(palette.background.base.color);

        let recolored = raw
            .replace("currentColor", &fg)
            .replace("#000000", &fg)
            .replace("#808080", &muted)
            .replace("#ffffff", &bg);

        svg::Handle::from_memory(recolored.into_bytes())
    }
}
