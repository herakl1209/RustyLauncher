use crate::io::{load_json, load_toml, save_json, save_toml};
use serde::{Deserialize, Serialize};
use std::path::Path;

use iced::Theme;

use crate::accounts::base::Account;
use crate::ferris::SillyIcon;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theming: ThemingSettings,
    pub java: JavaSettings,
    pub locale: String,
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
    pub optimized_defaults: bool,
}

impl Default for JavaSettings {
    fn default() -> Self {
        Self {
            min_mb: 512,
            max_mb: 4096,
            spawn_term: false,
            optimized_defaults: true,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theming: ThemingSettings::default(),
            java: JavaSettings::default(),
            locale: detect_locale(),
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
        load_toml::<Settings>(data_path, "settings.toml")
    }

    pub fn save(&self, data_path: &Path) -> anyhow::Result<()> {
        save_toml(&self, data_path, "settings.toml")
    }

    pub fn resolve_theme(&self, custom_themes: &[Theme], fallback: &Theme) -> Theme {
        Theme::ALL
            .iter()
            .chain(custom_themes.iter())
            .find(|t| t.to_string() == self.theming.theme)
            .cloned()
            .unwrap_or_else(|| fallback.clone())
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

fn detect_locale() -> String {
    let sys = sys_locale::get_locale().unwrap_or_default();
    let lang = sys.split(['-', '_']).next().unwrap_or("en");

    let available = rust_i18n::available_locales!();
    if available.contains(&lang) {
        lang.to_string()
    } else {
        "en".to_string()
    }
}
