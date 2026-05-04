use crate::jarva::JavaInstall;
use crate::settings::JavaSettings;
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loader {
    Vanilla,
    Fabric,
    Quilt,
    NeoForge,
    Forge,
}

impl std::fmt::Display for Loader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Loader::Vanilla => write!(f, "Vanilla"),
            Loader::Fabric => write!(f, "Fabric"),
            Loader::Quilt => write!(f, "Quilt"),
            Loader::NeoForge => write!(f, "NeoForge"),
            Loader::Forge => write!(f, "Forge"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoaderInstall {
    Vanilla,
    Fabric {
        version: String,
    },
    Quilt {
        version: String,
    },
    Forge {
        version: String,
    },
    NeoForge {
        version: String,
    },
    Pending {
        loader: Loader,
        loader_version: String,
    },
}

impl LoaderInstall {
    pub fn version_prefix(&self, mc_version: &str) -> Option<String> {
        match self {
            Self::Vanilla => Some(mc_version.to_string()),
            Self::Fabric { version } => Some(format!("fabric-loader-{version}-{mc_version}")),
            Self::Quilt { version } => Some(format!("quilt-loader-{version}-{mc_version}")),
            Self::Forge { version } => Some(format!("{mc_version}-forge-{version}")),
            Self::NeoForge { version } => Some(format!("neoforge-{version}")),
            Self::Pending { .. } => None,
        }
    }

    pub fn loader_version(&self) -> Option<&str> {
        match self {
            Self::Forge { version }
            | Self::Quilt { version }
            | Self::Fabric { version }
            | Self::NeoForge { version } => Some(version),
            Self::Pending { loader_version, .. } => Some(loader_version),
            _ => None,
        }
    }

    pub fn loader(&self) -> Loader {
        match self {
            Self::Pending { loader, .. } => *loader,
            Self::Vanilla => Loader::Vanilla,
            Self::Fabric { .. } => Loader::Fabric,
            Self::Quilt { .. } => Loader::Quilt,
            Self::Forge { .. } => Loader::Forge,
            Self::NeoForge { .. } => Loader::NeoForge,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceMetadata {
    pub display_name: String,
    pub version: String,
    pub install: LoaderInstall,
    pub java_args: String,
    pub index: i32,
    pub uuid: Uuid, // fast quick identifier, rather than comparing paths everywhere.
    #[serde(default)]
    pub java_major: Option<u32>,
}

impl InstanceMetadata {
    pub fn default() -> Self {
        Self {
            display_name: String::new(),
            version: String::new(),
            install: LoaderInstall::Pending {
                loader: Loader::Vanilla,
                loader_version: "".into(),
            },
            java_args: String::new(),
            index: -1,
            uuid: Uuid::new_v4(),
            java_major: None,
        }
    }

    pub fn load(path: &Path) -> Option<Self> {
        let instance_meta_path = path.join("instance.json");

        if instance_meta_path.exists()
            && let Ok(instance_meta) = std::fs::read_to_string(&instance_meta_path)
            && let Ok(metadata) = serde_json::from_str::<InstanceMetadata>(&instance_meta)
        {
            return metadata.into();
        }

        None
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let instance_meta_path = path.join("instance.json");
        let json = serde_json::to_string(&self)?;
        std::fs::write(instance_meta_path, json)?;
        Ok(())
    }
}

#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinuxSettings {
    pub mangohud: bool,
    pub gamemode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WindowSettings {
    pub height: u32,
    pub width: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceSettings {
    pub java_settings: JavaSettings,
    pub java_install: Option<JavaInstall>,
    pub window_settings: WindowSettings,

    // linux specific settings
    #[cfg(target_os = "linux")]
    pub linux_settings: LinuxSettings,
}

impl InstanceSettings {
    pub fn default() -> Self {
        Self {
            java_settings: JavaSettings {
                min_mb: 512,
                max_mb: 4096,
                spawn_term: false,
                optimized_defaults: true,
            },
            java_install: None,
            window_settings: WindowSettings::default(),

            #[cfg(target_os = "linux")]
            linux_settings: LinuxSettings::default(),
        }
    }

    pub fn load(path: &Path) -> Self {
        let instance_settings_path = path.join("settings.ron");

        if instance_settings_path.exists() {
            let ron_str = std::fs::read_to_string(instance_settings_path.clone()).ok();

            if let Some(ron_str) = ron_str
                && let Ok(instance_settings) = ron::from_str::<InstanceSettings>(&ron_str)
            {
                return instance_settings;
            }

            let backup = path.join("settings.ron.bak");
            let _ = std::fs::rename(&instance_settings_path, backup);
        }

        let instance_settings = InstanceSettings::default();

        match instance_settings.save(path) {
            Ok(_) => tracing::debug!("successfully saved default instance settings!"),
            Err(e) => tracing::error!(?e, "failed to save default instance settings"),
        }

        instance_settings
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let instance_settings_path = path.join("settings.ron");
        let ron_str = ron::ser::to_string_pretty(&self, PrettyConfig::default())?;
        std::fs::write(instance_settings_path, ron_str)?;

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
    // instances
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
        let Some(metadata) = InstanceMetadata::load(&path) else {
            continue;
        };
        instances.push(Instance {
            metadata,
            settings: InstanceSettings::load(&path),
            path,
        })
    }

    let max_index = instances
        .iter()
        .map(|i| i.metadata.index)
        .filter(|&i| i >= 0)
        .max()
        .unwrap_or(-1);

    let mut next = max_index + 1;
    for inst in &mut instances {
        if inst.metadata.index == -1 {
            inst.metadata.index = next;
            inst.metadata.save(&inst.path).ok();
            next += 1;
        }
    }

    instances
}

pub fn initialize_required_dirs(data_path: &Path) -> anyhow::Result<()> {
    for path in [
        &data_path.join("java"),
        &data_path.join("libraries"),
        &data_path.join("assets"),
        &data_path.join("instances"),
        &data_path.join("rusty_logs"),
        &data_path.join("themes"),
        &data_path.join("versions"),
        &data_path.join("log4j_config"),
    ] {
        std::fs::create_dir_all(path)?;
    }

    // create launcher_profiles.json so Forge's installer is satisfied
    std::fs::write(data_path.join("launcher_profiles.json"), "{}")?;

    Ok(())
}

#[derive(Debug, Clone)]
pub enum CreateResponse {
    Success,
    AlreadyExists,
}

// create the folder for the instance
pub fn create_instance(
    instances_dir: &Path,
    metadata: InstanceMetadata,
    name: &str,
) -> anyhow::Result<CreateResponse> {
    let real_dir = instances_dir.join(name);

    if real_dir.exists() {
        return Ok(CreateResponse::AlreadyExists);
    }

    std::fs::create_dir(&real_dir)?;

    // metadata and settings
    metadata.save(&real_dir)?;

    let settings = InstanceSettings::default();
    settings.save(&real_dir)?;

    // Fine, no fun naming
    let minecraft_dir = real_dir.join(".minecraft");
    std::fs::create_dir(minecraft_dir)?;

    Ok(CreateResponse::Success)
}
