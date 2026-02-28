use crate::io::{get_or_create_encryption_key, load_toml, save_toml};
use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::Engine;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::path::Path;

use iced::Theme;

use crate::account::Account;
use crate::ferris::SillyIcon;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theming: ThemingSettings,
    pub java: JavaSettings,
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
            theme: "Light".to_string(),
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
    pub advanced: bool,
}

impl Default for JavaSettings {
    fn default() -> Self {
        Self {
            min_mb: 512,
            max_mb: 4096,
            advanced: false,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theming: ThemingSettings::default(),
            java: JavaSettings::default(),
        }
    }
}

// the response for loading Settings, AccountStore
pub enum LoadResponse {
    Success,
    FileDoesNotExist,
    FailedToReadFile,
    FailedToDecrypt,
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

    pub fn resolve_theme(&self) -> Theme {
        Theme::ALL
            .iter()
            .find(|t| t.to_string() == self.theming.theme)
            .cloned()
            .unwrap_or(Theme::Light)
    }

    pub fn fix_jvm_ram(&mut self) {
        if !self.java.advanced {
            self.java.min_mb = self.java.min_mb.max(512);
            self.java.max_mb = self.java.max_mb.min(16384);
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub active_account: Option<String>,
}

// Still keep manual code in AccountStore but make it handle errors better...
impl AccountStore {
    pub fn load(data_path: &Path) -> (Self, LoadResponse) {
        let account_key = get_or_create_encryption_key();

        let dat_path = data_path.join("accounts.dat");

        if !dat_path.exists() {
            return (AccountStore::default(), LoadResponse::FileDoesNotExist);
        }

        let Ok(data) = std::fs::read(&dat_path) else {
            return (AccountStore::default(), LoadResponse::FailedToReadFile);
        };

        let Some(json) = decrypt(&data, &account_key) else {
            return (AccountStore::default(), LoadResponse::FailedToDecrypt);
        };

        let Ok(store) = serde_json::from_str::<AccountStore>(&json) else {
            return (AccountStore::default(), LoadResponse::FailedToConvert);
        };

        (store, LoadResponse::Success)
    }

    pub fn save(&self, data_path: &Path) -> anyhow::Result<()> {
        let account_key = get_or_create_encryption_key();

        let dat_path = data_path.join("accounts.dat");

        let json = serde_json::to_string(&self)?;
        let encrypted = encrypt(&json, &account_key);
        std::fs::write(dat_path, encrypted)?;

        Ok(())
    }
}

fn derive_key(secret: &str) -> Aes256Gcm {
    let key_bytes = base64::engine::general_purpose::STANDARD
        .decode(secret)
        .expect("Invalid base64 encryption key");
    Aes256Gcm::new(key_bytes[..32].into())
}

fn encrypt(json: &str, secret: &str) -> Vec<u8> {
    let cipher = derive_key(secret);

    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let cipher_text = cipher.encrypt(nonce, json.as_bytes()).unwrap();

    [nonce_bytes.as_slice(), &cipher_text].concat()
}

fn decrypt(data: &[u8], secret: &str) -> Option<String> {
    if data.len() < 12 {
        return None;
    }

    let cipher = derive_key(secret);
    let nonce = Nonce::from_slice(&data[..12]);
    let plaintext = cipher.decrypt(nonce, &data[12..]).ok()?;

    String::from_utf8(plaintext).ok()
}
