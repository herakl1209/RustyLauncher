// spooky evil code... including UNSAFE COMMANDER, RUSTURCHIN CORRO!

use iced::widget::svg;
use iced::Color;
use serde::{Serialize, Deserialize};

// these are grayscale btw
pub const FERRIS: &str = include_str!("./ferry/ferris.svg");
pub const CORRO: &str = include_str!("./ferry/corro.svg");
pub const FERRIS_THINK: &str = include_str!("./ferry/ferristhink.svg");

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum SillyIcon {
    Ferris,
    Corro
}

impl SillyIcon {
    pub fn all() -> [SillyIcon; 2] {
        [
            SillyIcon::Ferris, SillyIcon::Corro
        ]
    }
}

impl std::fmt::Display for SillyIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub fn to_hex(c: Color) -> String {
    format!("#{:02X}{:02X}{:02X}",
            (c.r * 255.0) as u8,
            (c.g * 255.0) as u8,
            (c.b * 255.0) as u8,
    )
}

pub fn lighten(c: Color, amount: f32) -> Color {
    Color {
        r: (c.r + (1.0 - c.r) * amount).min(1.0),
        g: (c.g + (1.0 - c.g) * amount).min(1.0),
        b: (c.b + (1.0 - c.b) * amount).min(1.0),
        a: c.a,
    }
}

pub fn darken(c: Color, amount: f32) -> Color {
    Color {
        r: (c.r * (1.0 - amount)).max(0.0),
        g: (c.g * (1.0 - amount)).max(0.0),
        b: (c.b * (1.0 - amount)).max(0.0),
        a: c.a,
    }
}

pub fn themed_svg(raw: &str, primary: Color, dark: bool) -> svg::Handle {
    let (real_primary, real_secondary) = if dark {
        (darken(primary, 0.3), darken(primary, 0.6))
    } else {
        (primary, lighten(primary, 0.2))
    };

    let recolored = raw
        .replace("#000000", &to_hex(real_primary))
        .replace("#808080", &to_hex(real_secondary));
    svg::Handle::from_memory(recolored.into_bytes())
}