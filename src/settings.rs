use serde::{Serialize, Deserialize};
use std::path::{Path};
use uuid::Uuid;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use aes_gcm::aead::Aead;
use sha2::{Sha256, Digest};
use rand::Rng;

use iced::Theme;

use crate::account::Account;
use crate::ferris::SillyIcon;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub client_token: String,
    pub theme: String,
    pub icon: SillyIcon,
    pub java_path: Option<String>,
    pub java_args: Option<String>,
    pub java_max_mb: u32,
    pub java_min_mb: u32,
    pub java_advanced_controls: bool
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            client_token: Uuid::new_v4().to_string(),
            theme: "Light".to_string(),
            icon: SillyIcon::Ferris,
            java_path: None,
            java_args: None,
            java_max_mb: 2048,
            java_min_mb: 512,
            java_advanced_controls: false
        }
    }
}

impl Settings {
    pub fn load(data_path: &Path) -> Self {
        let settings_path = data_path.join("settings.json");

        if settings_path.exists() {
            let json = std::fs::read_to_string(settings_path.clone()).ok();

            if let Some(json) = json {
                if let Ok(settings) = serde_json::from_str::<Settings>(&json) {
                    return settings;
                }
            }

            let backup = data_path.join("settings.json.bak");
            let _ = std::fs::rename(&settings_path, backup);
        }

        let settings = Settings::default();
        settings.save(data_path);
        settings
    }

    pub fn save(&self, data_path: &Path) {
        let settings_path = data_path.join("settings.json");
        let json = serde_json::to_string_pretty(&self).unwrap();
     
        std::fs::write(settings_path, json).expect("Failed to write to settings.json");
    }

    pub fn resolve_theme(&self) -> Theme {
        Theme::ALL
            .iter()
            .find(|t| t.to_string() == self.theme)
            .cloned()
            .unwrap_or(Theme::Light)
    }

    pub fn fix_jvm_ram(&mut self) {
        if !self.java_advanced_controls {
            self.java_min_mb = self.java_min_mb.max(512);
            self.java_max_mb = self.java_max_mb.min(16384);
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub active_account: Option<String>
}

impl AccountStore {
    pub fn load(data_path: &Path) -> Self {
        let account_key= std::env::var("ENCRYPTION_KEY").unwrap_or("".to_string());
        let dat_path = data_path.join("accounts.dat");

        if dat_path.exists() {
            if let Ok(data) = std::fs::read(&dat_path) {
                if let Some(json) = decrypt(&data, &account_key) {
                    if let Ok(store) = serde_json::from_str::<AccountStore>(&json) {
                        return store;
                    }
                }
            }

            let _ = std::fs::rename(&dat_path, data_path.join("accounts.dat.bak"));
        }

        AccountStore::default()
    }

    pub fn save(&self, data_path: &Path) {
        let account_key= std::env::var("ENCRYPTION_KEY").unwrap_or("".to_string());
        let dat_path = data_path.join("accounts.dat");
        let json = serde_json::to_string(&self).unwrap();
        let encrypted = encrypt(&json, &account_key);
        std::fs::write(dat_path, encrypted).expect("Failed to write accounts.dat");
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceSettings {
    pub name: String,
    pub game_version: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub java_ram_mb: Option<u32>,
    pub java_path: Option<String>
}

#[derive(Debug, Clone)]
pub struct RealInstance {
    pub settings: InstanceSettings,
    pub path: std::path::PathBuf
}

pub fn scan_instances(instances_dir: &Path) -> Vec<RealInstance> {
    let mut instances = Vec::new();

    let entries = match std::fs::read_dir(instances_dir) {
        Ok(e) => e,
        Err(_) => return instances
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if !path.is_dir() {
            continue;
        }

        let config_path = path.join("instance.json");

        if !config_path.exists() {
            continue;
        }

        let json = match std::fs::read_to_string(config_path) {
            Ok(j) => j,
            Err(_) => continue
        };

        let settings: InstanceSettings = match serde_json::from_str(&json) {
            Ok(c) => c,
            Err(_) => continue
        };

        instances.push(RealInstance {
            settings,
            path
        });
    }

    instances
}

fn derive_key(secret: &str) -> Aes256Gcm {
    let hash: [u8; 32] = Sha256::digest(secret.as_bytes()).into();
    Aes256Gcm::new(&hash.into())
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
    if data.len() < 12 { return None; }

    let cipher = derive_key(secret);
    let nonce = Nonce::from_slice(&data[..12]);
    let plaintext = cipher.decrypt(nonce, &data[12..]).ok()?;

    String::from_utf8(plaintext).ok()
}