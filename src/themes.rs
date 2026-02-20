// this file is made specifically not to clutter main.rs with the painful theme stuff

use iced::Theme;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Themes {
    Light,
    Dark,
    Dracula,
    Nord,
    SolarizedLight,
    SolarizedDark,
    GruvboxLight,
    GruvboxDark,
    CatppuccinLatte,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    CatppuccinMocha,
    TokyoNight,
    TokyoNightStorm,
    TokyoNightLight,
    KanagawaWave,
    KanagawaDragon,
    KanagawaLotus,
    Moonfly,
    Nightfly,
    Oxocarbon,
    Ferra,
}

pub const ALL_THEMES: [Themes; 22] = [
    Themes::Light,
    Themes::Dark,
    Themes::Dracula,
    Themes::Nord,
    Themes::SolarizedLight,
    Themes::SolarizedDark,
    Themes::GruvboxLight,
    Themes::GruvboxDark,
    Themes::CatppuccinLatte,
    Themes::CatppuccinFrappe,
    Themes::CatppuccinMacchiato,
    Themes::CatppuccinMocha,
    Themes::TokyoNight,
    Themes::TokyoNightStorm,
    Themes::TokyoNightLight,
    Themes::KanagawaWave,
    Themes::KanagawaDragon,
    Themes::KanagawaLotus,
    Themes::Moonfly,
    Themes::Nightfly,
    Themes::Oxocarbon,
    Themes::Ferra,
];

impl std::fmt::Display for Themes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Themes::Light => write!(f, "Light"),
            Themes::Dark => write!(f, "Dark"),
            Themes::Dracula => write!(f, "Dracula"),
            Themes::Nord => write!(f, "Nord"),
            Themes::SolarizedLight => write!(f, "Solarized Light"),
            Themes::SolarizedDark => write!(f, "Solarized Dark"),
            Themes::GruvboxLight => write!(f, "Gruvbox Light"),
            Themes::GruvboxDark => write!(f, "Gruvbox Dark"),
            Themes::CatppuccinLatte => write!(f, "Catppuccin Latte"),
            Themes::CatppuccinFrappe => write!(f, "Catppuccin Frappe"),
            Themes::CatppuccinMacchiato => write!(f, "Catppuccin Macchiato"),
            Themes::CatppuccinMocha => write!(f, "Catppuccin Mocha"),
            Themes::TokyoNight => write!(f, "Tokyo Night"),
            Themes::TokyoNightStorm => write!(f, "Tokyo Night Storm"),
            Themes::TokyoNightLight => write!(f, "Tokyo Night Light"),
            Themes::KanagawaWave => write!(f, "Kanagawa Wave"),
            Themes::KanagawaDragon => write!(f, "Kanagawa Dragon"),
            Themes::KanagawaLotus => write!(f, "Kanagawa Lotus"),
            Themes::Moonfly => write!(f, "Moonfly"),
            Themes::Nightfly => write!(f, "Nightfly"),
            Themes::Oxocarbon => write!(f, "Oxocarbon"),
            Themes::Ferra => write!(f, "Ferra"),
        }
    }
}

impl From<Themes> for Theme {
    fn from(t: Themes) -> Theme {
        match t {
            Themes::Light => Theme::Light,
            Themes::Dark => Theme::Dark,
            Themes::Dracula => Theme::Dracula,
            Themes::Nord => Theme::Nord,
            Themes::SolarizedLight => Theme::SolarizedLight,
            Themes::SolarizedDark => Theme::SolarizedDark,
            Themes::GruvboxLight => Theme::GruvboxLight,
            Themes::GruvboxDark => Theme::GruvboxDark,
            Themes::CatppuccinLatte => Theme::CatppuccinLatte,
            Themes::CatppuccinMacchiato => Theme::CatppuccinMacchiato,
            Themes::CatppuccinFrappe => Theme::CatppuccinFrappe,
            Themes::CatppuccinMocha => Theme::CatppuccinMocha,
            Themes::TokyoNight => Theme::TokyoNight,
            Themes::TokyoNightStorm => Theme::TokyoNightStorm,
            Themes::TokyoNightLight => Theme::TokyoNightLight,
            Themes::KanagawaWave => Theme::KanagawaWave,
            Themes::KanagawaDragon => Theme::KanagawaDragon,
            Themes::KanagawaLotus => Theme::KanagawaLotus,
            Themes::Moonfly => Theme::Moonfly,
            Themes::Nightfly => Theme::Nightfly,
            Themes::Oxocarbon => Theme::Oxocarbon,
            Themes::Ferra => Theme::Ferra,
        }
    }
}
