use crate::io::{IoResult, load_json, load_toml, save_json, save_toml};
use iced::font::Family;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::OnceLock;

use iced::Theme;

use crate::accounts::Account;
use crate::themes::SillyIcon;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub locale: String,
    pub appearance: Appearance,
    pub modrinth: Modrinth,
    #[serde(skip)]
    family_cache: OnceLock<Family>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Appearance {
    pub theme: String,
    pub icon: SillyIcon,
    pub logging_font: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Modrinth {
    pub no_link_dialog: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: i18n_embed::DesktopLanguageRequester::requested_languages()
                .first()
                .map(|l| l.to_string())
                .unwrap_or_else(|| "en".to_string())
                .split_once('-')
                .map(|(main, _)| main.to_string())
                .unwrap_or_else(|| "en".to_string()),
            family_cache: OnceLock::new(),
            appearance: Appearance::default(),
            modrinth: Modrinth::default(),
        }
    }
}

// Loading and saving Settings. Before, this had code but now this has been replaced by the functions from misc/io.rs
impl Settings {
    pub fn load(data_path: &Path) -> IoResult<Settings> {
        load_toml(data_path, "settings.toml")
    }

    pub fn save(&self, data_path: &Path) -> IoResult<()> {
        save_toml(&self, data_path, "settings.toml")
    }

    pub fn resolve_theme(&self, themes: &[Theme], fallback: &Theme) -> Theme {
        themes
            .iter()
            .find(|t| t.to_string() == self.appearance.theme)
            .cloned()
            .unwrap_or_else(|| fallback.clone())
    }

    pub fn logging_family(&self) -> Option<&Family> {
        let name = self.appearance.logging_font.as_deref()?;
        Some(self.family_cache.get_or_init(|| Family::name(name)))
    }

    pub fn set_logging_font(&mut self, name: Option<String>) {
        self.appearance.logging_font = name;
        self.family_cache = OnceLock::new();
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub active_account: Option<String>,
}

impl AccountStore {
    pub fn load(data_path: &Path) -> IoResult<AccountStore> {
        load_json::<AccountStore>(data_path, "accounts.json")
    }

    pub fn save(&self, data_path: &Path) -> IoResult<()> {
        save_json(&self, data_path, "accounts.json")
    }
}
