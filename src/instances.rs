use crate::jarva::JavaInstall;
use crate::settings::JavaSettings;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Loader {
    Vanilla,
    Fabric,
    Quilt,
    NeoForge,
    Forge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceMetadata {
    version: String,
    loader: Loader,
}

impl InstanceMetadata {
    pub fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            loader: Loader::Vanilla,
        }
    }

    pub fn load(path: &Path) -> Option<Self> {
        let instance_meta_path = path.join("instance.json");

        if instance_meta_path.exists() {
            if let Ok(instance_meta) = std::fs::read_to_string(&instance_meta_path) {
                if let Ok(metadata) = serde_json::from_str::<InstanceMetadata>(&instance_meta) {
                    return metadata.into();
                }
            }
        }

        None
    }

    pub fn save(&self, path: &Path) {
        let instance_meta_path = path.join("instance.json");
        let json = serde_json::to_string(&self).unwrap();
        std::fs::write(instance_meta_path, json).expect("Failed to write to instance.json");
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceSettings {
    pub java_settings: JavaSettings,
    pub java_install: Option<JavaInstall>,
}

impl InstanceSettings {
    pub fn default() -> Self {
        Self {
            java_settings: JavaSettings {
                min_mb: 512,
                max_mb: 2048,
                advanced: false,
            },
            java_install: None,
        }
    }

    pub fn load(path: &Path) -> Self {
        let instance_settings_path = path.join("settings.toml");

        if instance_settings_path.exists() {
            let toml_str = std::fs::read_to_string(instance_settings_path.clone()).ok();

            if let Some(toml_str) = toml_str {
                if let Ok(instance_settings) = toml::from_str::<InstanceSettings>(&toml_str) {
                    return instance_settings;
                }
            }

            let backup = path.join("settings.toml.bak");
            let _ = std::fs::rename(&instance_settings_path, backup);
        }

        let instance_settings = InstanceSettings::default();

        match instance_settings.save(path) {
            Ok(_) => tracing::debug!("Successfully saved default instance settings!"),
            Err(e) => tracing::error!("Failed to save default instance settings, error: {:?}", e),
        }

        instance_settings
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let instance_settings_path = path.join("settings.toml");
        let toml_str = toml::to_string_pretty(&self)?;
        std::fs::write(instance_settings_path, toml_str)?;

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub metadata: InstanceMetadata,
    pub settings: InstanceSettings,
    pub path: PathBuf,
}

pub fn scan_instances(instances_dir: &Path) -> Vec<Instance> {
    let mut instances = Vec::new();

    let entries = match std::fs::read_dir(instances_dir) {
        Ok(e) => e,
        Err(_) => return instances,
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if !path.is_dir() {
            continue;
        }

        let loaded_metadata = InstanceMetadata::load(&path);

        let Some(metadata) = loaded_metadata else {
            continue;
        };

        instances.push(Instance {
            metadata: metadata,
            settings: InstanceSettings::load(&path),
            path: path,
        });
    }

    instances
}

pub fn create_instance(instances_dir: &Path, metadata: InstanceMetadata) {
    // A whole bunch of crashes are expected if your system is full :D
}
