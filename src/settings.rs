use crate::io::{load_json, load_ron, save_json, save_ron};
use iced::font::Family;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::OnceLock;

use iced::Theme;

use crate::accounts::base::Account;
use crate::themes::SillyIcon;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theming: ThemingSettings,
    pub locale: String,
    pub logging_font: Option<String>,
    #[serde(skip)]
    family_cache: OnceLock<Family>,
}

// Theming
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemingSettings {
    pub theme: String,
    pub icon: SillyIcon,
}

impl Default for ThemingSettings {
    fn default() -> Self {
        Self {
            theme: "".to_string(),
            icon: SillyIcon::Ferris,
        }
    }
}

// Java
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct JavaSettings {
    pub min_mb: u32,
    pub max_mb: u32,
    pub spawn_term: bool,
    pub term_limit: usize,
    pub optimized_defaults: bool,
}

impl Default for JavaSettings {
    fn default() -> Self {
        Self {
            min_mb: 512,
            max_mb: 4096,
            spawn_term: false,
            term_limit: 1000,
            optimized_defaults: true,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theming: ThemingSettings::default(),
            locale: i18n_embed::DesktopLanguageRequester::requested_languages()
                .first()
                .map(|l| l.to_string())
                .unwrap_or_else(|| "en".to_string())
                .split_once('-')
                .map(|(main, _)| main.to_string())
                .unwrap_or_else(|| "en".to_string()),
            logging_font: None,
            family_cache: OnceLock::new(),
        }
    }
}

// the response for loading Settings, AccountStore
pub enum LoadResponse {
    Success,
    FileDoesNotExist,
    FailedToReadFile,
    FailedToConvert,
}

// Loading and saving Settings. Before, this had code but now this has been replaced by the functions from misc/utilities.rs
impl Settings {
    pub fn load(data_path: &Path) -> (Self, LoadResponse) {
        load_ron::<Settings>(data_path, "settings.ron")
    }

    pub fn save(&self, data_path: &Path) -> anyhow::Result<()> {
        save_ron(&self, data_path, "settings.ron")
    }

    pub fn resolve_theme(&self, custom_themes: &[Theme], fallback: &Theme) -> Theme {
        Theme::ALL
            .iter()
            .chain(custom_themes.iter())
            .find(|t| t.to_string() == self.theming.theme)
            .cloned()
            .unwrap_or_else(|| fallback.clone())
    }

    pub fn logging_family(&self) -> Option<&Family> {
        let name = self.logging_font.as_deref()?;
        Some(self.family_cache.get_or_init(|| Family::name(name)))
    }

    pub fn set_logging_font(&mut self, name: Option<String>) {
        self.logging_font = name;
        self.family_cache = OnceLock::new();
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub active_account: Option<String>,
}

// sadly we have to store unencrypted, any other solutions just don't work, you can't truly protect something
// clientside
impl AccountStore {
    pub fn load(data_path: &Path) -> (Self, LoadResponse) {
        load_json::<AccountStore>(data_path, "accounts.json")
    }

    pub fn save(&self, data_path: &Path) -> anyhow::Result<()> {
        save_json(&self, data_path, "accounts.json")
    }
}
