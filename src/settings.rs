use serde::{Serialize, Deserialize};
use std::path::{Path};
use uuid::Uuid;
use iced::widget::combo_box;

use crate::account::Account;
use crate::themes::Themes;
use crate::ferris::SillyIcon;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub client_token: String,
    pub active_account: Option<String>,
    pub accounts: Vec<Account>,
    pub theme: Themes,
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
            active_account: None,
            accounts: Vec::new(),
            theme: Themes::Light,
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

    pub fn get_active_account(&self) -> Option<&Account> {
        let uuid = self.active_account.as_ref()?;
        self.accounts.iter().find(|acc| &acc.uuid == uuid)
    }

    pub fn get_active_account_mut(&mut self) -> Option<&mut Account> {
        let uuid = self.active_account.as_ref()?.clone();
        self.accounts.iter_mut().find(|acc| acc.uuid == uuid)
    }

    pub fn fix_jvm_ram(&mut self) {
        if !self.java_advanced_controls {
            self.java_min_mb = self.java_min_mb.max(512);
            self.java_max_mb = self.java_max_mb.min(16384);
        }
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