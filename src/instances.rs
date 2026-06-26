use crate::io::{IoResult, IoSnafu, load_json, load_ron, save_json, save_ron};
use crate::jarva::{JavaInstall, JavaSettings};
use serde::{Deserialize, Serialize};
use snafu::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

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

    pub fn finish_download(&self) -> Self {
        match self.clone() {
            Self::Pending {
                loader: Loader::Fabric,
                loader_version,
            } => LoaderInstall::Fabric {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::Quilt,
                loader_version,
            } => LoaderInstall::Quilt {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::NeoForge,
                loader_version,
            } => LoaderInstall::NeoForge {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::Forge,
                loader_version,
            } => LoaderInstall::Forge {
                version: loader_version,
            },
            other => other,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceMetadata {
    pub display_name: String,
    pub version: String,
    pub install: LoaderInstall,
    pub index: i32,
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
            index: -1,
            java_major: None,
        }
    }

    pub fn load(base_path: &Path) -> IoResult<Self> {
        load_json(base_path, "instance.json")
    }

    pub fn save(&self, base_path: &Path) -> IoResult<()> {
        save_json(&self, base_path, "instance.json")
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
    pub height: u16,
    pub width: u16,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceSettings {
    pub java_settings: JavaSettings,
    pub java_install: Option<JavaInstall>,
    pub window_settings: WindowSettings,
    pub game_args: String,

    // linux specific settings
    #[cfg(target_os = "linux")]
    pub linux_settings: LinuxSettings,
}

impl InstanceSettings {
    pub fn default() -> Self {
        Self {
            java_settings: JavaSettings::default(),
            java_install: None,
            window_settings: WindowSettings::default(),
            game_args: String::new(),

            #[cfg(target_os = "linux")]
            linux_settings: LinuxSettings::default(),
        }
    }

    pub fn load(base_path: &Path) -> IoResult<Self> {
        load_ron(base_path, "settings.ron")
    }

    pub fn save(&self, base_path: &Path) -> IoResult<()> {
        save_ron(&self, base_path, "settings.ron")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceModrinthItem {
    pub version_id: String,
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstanceModrinthData(pub HashMap<String, InstanceModrinthItem>);

impl InstanceModrinthData {
    pub fn load(base_path: &Path) -> IoResult<Self> {
        load_json(base_path, "modrinth-meta.json")
    }

    pub fn save(&self, base_path: &Path) -> IoResult<()> {
        save_json(&self, base_path, "modrinth-meta.json")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub metadata: InstanceMetadata,
    pub settings: InstanceSettings,
    pub rinth_meta: InstanceModrinthData,
    pub path: PathBuf,
}

impl Instance {
    // convenience method

    pub fn load(path: &Path) -> IoResult<Self> {
        let metadata = InstanceMetadata::load(&path)?;
        let settings = InstanceSettings::load(&path)?;
        let rinth_meta = InstanceModrinthData::load(&path)?;

        Ok(Instance {
            metadata,
            settings,
            rinth_meta,
            path: path.to_owned(),
        })
    }
}

pub fn find_instances(path: &Path) -> IoResult<Vec<Instance>> {
    let entries = std::fs::read_dir(path).context(IoSnafu)?;

    let instances = entries
        .flat_map(|data| match data {
            Ok(entry) => {
                let path = entry.path();
                if !path.is_dir() {
                    spdlog::warn!("found illegal file in instances folder: {}", path.display());
                    return None;
                };

                match Instance::load(&path) {
                    Ok(inst) => Some(inst),
                    Err(e) => {
                        spdlog::error!("failure while loading instance: {:?}", e);
                        None
                    }
                }
            }
            Err(e) => {
                spdlog::error!("failed to load entry in instance folder: {:?}", e);
                None
            }
        })
        .collect::<Vec<Instance>>();

    Ok(instances)
}

pub fn create_instance(
    instances_dir: &Path,
    metadata: InstanceMetadata,
    name: &str,
) -> IoResult<Instance> {
    let dir = instances_dir.join(name);

    std::fs::create_dir(&dir).context(IoSnafu)?;

    let settings = InstanceSettings::default();
    let rinth_meta = InstanceModrinthData::default();

    metadata.save(&dir)?;
    settings.save(&dir)?;
    rinth_meta.save(&dir)?;

    std::fs::create_dir(dir.join(".minecraft")).context(IoSnafu)?;

    Ok(Instance {
        metadata,
        settings,
        rinth_meta,
        path: dir,
    })
}
