use crate::SIDEBAR_MINIMUM_SPLIT;
use crate::screen::modrinth::PROJECT_INFO_MINIMUM_SPLIT;
use crate::{DATA_DIR, error::Error, themes::SillyIcon};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use strum::VariantArray;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub locale: Option<String>,
    pub use_hardware_acceleration: bool,
    pub window_size: WindowSize,
    pub appearance: Appearance,
    pub java: Java,
    pub modrinth: Modrinth,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: None,
            use_hardware_acceleration: true,
            window_size: WindowSize::default(),
            appearance: Appearance::default(),
            java: Java::default(),
            modrinth: Modrinth::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowSize {
    pub width: f32,
    pub height: f32,
}

impl Default for WindowSize {
    fn default() -> Self {
        Self {
            width: 800.0,
            height: 650.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub theme: Theme,
    pub sidebar_placement: SidebarPlacement,
    pub sidebar_split: f32,
    pub icon: Option<SillyIcon>,
    pub monospace_font: Option<String>,
    pub scale_factor: f32,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            sidebar_placement: SidebarPlacement::default(),
            sidebar_split: SIDEBAR_MINIMUM_SPLIT,
            icon: None,
            monospace_font: None,
            scale_factor: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Copy, VariantArray)]
pub enum SidebarPlacement {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Java {
    pub download_java: DownloadJava,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq, VariantArray)]
pub enum DownloadJava {
    Always,
    #[default]
    RequiredIsMissing,
    Never,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Modrinth {
    pub no_link_dialog: bool,
    pub unstable_update_releases: bool,
    pub show_amount: u8,
    pub no_ai: bool,
    pub project_info_split: f32,
}

impl Default for Modrinth {
    fn default() -> Self {
        Self {
            no_link_dialog: false,
            unstable_update_releases: false,
            show_amount: 20,
            no_ai: false,
            project_info_split: PROJECT_INFO_MINIMUM_SPLIT,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum Theme {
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
    #[default]
    Oxocarbon,
    Ferra,
    Custom(String),
}

impl Theme {
    pub fn from_iced_theme(theme: &iced::Theme) -> Self {
        match theme {
            iced::Theme::Light => Self::Light,
            iced::Theme::Dark => Self::Dark,
            iced::Theme::Dracula => Self::Dracula,
            iced::Theme::Nord => Self::Nord,
            iced::Theme::SolarizedLight => Self::SolarizedLight,
            iced::Theme::SolarizedDark => Self::SolarizedDark,
            iced::Theme::GruvboxLight => Self::GruvboxLight,
            iced::Theme::GruvboxDark => Self::GruvboxDark,
            iced::Theme::CatppuccinLatte => Self::CatppuccinLatte,
            iced::Theme::CatppuccinFrappe => Self::CatppuccinFrappe,
            iced::Theme::CatppuccinMacchiato => Self::CatppuccinMacchiato,
            iced::Theme::CatppuccinMocha => Self::CatppuccinMocha,
            iced::Theme::TokyoNight => Self::TokyoNight,
            iced::Theme::TokyoNightStorm => Self::TokyoNightStorm,
            iced::Theme::TokyoNightLight => Self::TokyoNightLight,
            iced::Theme::KanagawaWave => Self::KanagawaWave,
            iced::Theme::KanagawaDragon => Self::KanagawaDragon,
            iced::Theme::KanagawaLotus => Self::KanagawaLotus,
            iced::Theme::Moonfly => Self::Moonfly,
            iced::Theme::Nightfly => Self::Nightfly,
            iced::Theme::Oxocarbon => Self::Oxocarbon,
            iced::Theme::Ferra => Self::Ferra,
            iced::Theme::Custom(custom) => Self::Custom(custom.to_string()),
        }
    }

    pub fn to_iced_theme(&self, custom_themes: &[iced::Theme]) -> iced::Theme {
        match self {
            Self::Light => iced::Theme::Light,
            Self::Dark => iced::Theme::Dark,
            Self::Dracula => iced::Theme::Dracula,
            Self::Nord => iced::Theme::Nord,
            Self::SolarizedLight => iced::Theme::SolarizedLight,
            Self::SolarizedDark => iced::Theme::SolarizedDark,
            Self::GruvboxLight => iced::Theme::GruvboxLight,
            Self::GruvboxDark => iced::Theme::GruvboxDark,
            Self::CatppuccinLatte => iced::Theme::CatppuccinLatte,
            Self::CatppuccinFrappe => iced::Theme::CatppuccinFrappe,
            Self::CatppuccinMacchiato => iced::Theme::CatppuccinMacchiato,
            Self::CatppuccinMocha => iced::Theme::CatppuccinMocha,
            Self::TokyoNight => iced::Theme::TokyoNight,
            Self::TokyoNightStorm => iced::Theme::TokyoNightStorm,
            Self::TokyoNightLight => iced::Theme::TokyoNightLight,
            Self::KanagawaWave => iced::Theme::KanagawaWave,
            Self::KanagawaDragon => iced::Theme::KanagawaDragon,
            Self::KanagawaLotus => iced::Theme::KanagawaLotus,
            Self::Moonfly => iced::Theme::Moonfly,
            Self::Nightfly => iced::Theme::Nightfly,
            Self::Oxocarbon => iced::Theme::Oxocarbon,
            Self::Ferra => iced::Theme::Ferra,
            Self::Custom(custom_theme_name) => custom_themes
                .iter()
                .find(|t| t.to_string() == *custom_theme_name)
                .cloned()
                .unwrap_or_else(|| Self::default().to_iced_theme(&[])),
        }
    }
}

// Loading and saving Settings. Before, this had code but now this has been replaced by the functions from misc/io.rs
impl Settings {
    pub fn fetch() -> Result<Self, Error> {
        if !Self::path().exists() {
            return Ok(Self::default());
        };

        let settings = fs_err::read_to_string(Self::path())?;
        let settings: Self = toml::from_str(&settings)?;

        Ok(settings)
    }

    pub fn save(&self) -> Result<(), Error> {
        let settings = toml::to_string_pretty(&self)?;

        fs_err::write(Self::path(), settings)?;

        Ok(())
    }

    fn path() -> PathBuf {
        DATA_DIR.join("settings.toml")
    }
}
