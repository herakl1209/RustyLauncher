use crate::io::{IoResult, IoSnafu, load_json, load_toml, save_json, save_toml};
use crate::jarva::{JavaInstall, JavaSettings};
use crate::loaders::fabric_quilt::{FabricIcon, FabricModData};
use crate::loaders::forge::{ForgeModData, LegacyForgeModData};
use crate::modrinth::{ModrinthProjectType, ModrinthVersion};
use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;
use serde::{Deserialize, Serialize};
use slug::slugify;
use snafu::prelude::*;
use std::collections::HashMap;
use std::fmt::Debug;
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

impl Loader {
    pub const ALL: [Loader; 5] = [
        Loader::Vanilla,
        Loader::Fabric,
        Loader::Quilt,
        Loader::NeoForge,
        Loader::Forge,
    ];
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
            Self::Pending {
                loader: Loader::Vanilla,
                ..
            } => LoaderInstall::Vanilla,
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
}

impl InstanceMetadata {
    pub fn default() -> Self {
        Self {
            display_name: String::new(),
            version: String::new(),
            install: LoaderInstall::Pending {
                loader: Loader::Vanilla,
                loader_version: String::new(),
            },
            index: -1,
        }
    }

    pub fn load(base_path: &Path) -> IoResult<Self> {
        load_json(base_path, "instance.json")
    }

    pub fn save(&self, base_path: &Path) -> IoResult<()> {
        save_json(&self, base_path, "instance.json")
    }
}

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
    pub linux_settings: Option<LinuxSettings>, // just unused everywhere other than Linux
}

impl InstanceSettings {
    pub fn default() -> Self {
        Self {
            java_settings: JavaSettings::default(),
            java_install: None,
            window_settings: WindowSettings::default(),
            game_args: String::new(),
            linux_settings: cfg!(target_os = "linux").then(LinuxSettings::default),
        }
    }

    pub fn load(base_path: &Path) -> IoResult<Self> {
        load_toml(base_path, "settings.toml")
    }

    pub fn save(&self, base_path: &Path) -> IoResult<()> {
        save_toml(&self, base_path, "settings.toml")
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

    pub fn resolve_downloads(
        &mut self,
        base_path: &Path,
        versions: Vec<ModrinthVersion>,
        project_type: ModrinthProjectType,
    ) -> IoResult<()> {
        let generated_metadata: HashMap<String, InstanceModrinthItem> = versions
            .into_iter()
            .map(|v| {
                let filename = v
                    .primary_file()
                    .map(|v| v.filename.clone())
                    .unwrap_or_default();

                (
                    v.project_id,
                    InstanceModrinthItem {
                        version_id: v.id,
                        filename,
                    },
                )
            })
            .collect();

        let item_folder = base_path.join(MINECRAFT_DIR).join(match project_type {
            ModrinthProjectType::Mod => "mods",
            ModrinthProjectType::Resourcepack => "resourcepacks",
            ModrinthProjectType::Shader => "shaderpacks",
            _ => todo!(),
        });

        for (id, _) in generated_metadata.iter() {
            if let Some(old_data) = self.0.get(id) {
                let old_path = item_folder.join(&old_data.filename);

                if old_path.exists() {
                    std::fs::remove_file(old_path).context(IoSnafu)?;
                } else {
                    spdlog::warn!(
                        "found nonexistent path while trying to cleanup old modrinth downloads: {:?}",
                        old_path
                    );
                }
            }
        }

        self.0.extend(generated_metadata);
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub metadata: InstanceMetadata,
    pub settings: InstanceSettings,
    pub rinth_meta: InstanceModrinthData,
    pub path: PathBuf,
    #[serde(skip)]
    pub addon_cache: InstanceAddonCache,
}

#[derive(Debug, Clone)]
pub struct InstanceAddon {
    pub name: String,
    pub path: PathBuf,
    pub description: Option<String>,
    pub icon_path: Option<String>, // path directly inside of the ZIP/folder
}

#[derive(Debug, Clone, Default)]
pub struct InstanceAddonCache {
    pub mods: Vec<InstanceAddon>,
    pub resourcepacks: Vec<InstanceAddon>,
    pub shaderpacks: Vec<InstanceAddon>,
}

impl InstanceAddonCache {
    pub fn load(path: &Path, loader: Loader) -> IoResult<Self> {
        let minecraft_dir = path.join(MINECRAFT_DIR);

        // load mods
        let mod_dir = minecraft_dir.join("mods");
        let mods: Vec<InstanceAddon> = if mod_dir.exists()
            && mod_dir.is_dir()
            && loader != Loader::Vanilla
        {
            let entries = std::fs::read_dir(mod_dir).context(IoSnafu)?;

            entries
                .flat_map(|data| match data {
                    Ok(entry) => {
                        let path = entry.path();
                        if path.extension().is_none_or(|ext| ext != "jar") {
                            spdlog::warn!(
                                "wrong file extension detected in mods folder: {:?}",
                                path
                            );
                            return None;
                        };

                        let file = std::fs::File::open(&path).ok()?;
                        let mut archive = zip::ZipArchive::new(file).ok()?;

                        match loader {
                            Loader::Fabric | Loader::Quilt => {
                                let mut data_file = archive.by_name("fabric.mod.json").ok()?;
                                let raw_data = std::io::read_to_string(&mut data_file).ok()?;
                                let data: FabricModData = serde_json::from_str(&raw_data).ok()?;

                                let icon_path = match data.icon {
                                    FabricIcon::Single(p) => Some(p),
                                    FabricIcon::Multiple(paths) => paths
                                        .get("32")
                                        .or_else(|| paths.get("64"))
                                        .or_else(|| paths.get("16"))
                                        .or_else(|| paths.values().next())
                                        .cloned(),
                                };

                                Some(vec![InstanceAddon {
                                    name: data.name.unwrap_or(data.id),
                                    description: data.description,
                                    icon_path,
                                    path,
                                }])
                            }
                            Loader::NeoForge => {
                                let mut data_file =
                                    if let Ok(f) = archive.by_path("META-INF/neoforge.mods.toml") {
                                        Some(f)
                                    } else {
                                        archive.by_name("META-INF/mods.toml").ok()
                                    }?;

                                let raw_data = std::io::read_to_string(&mut data_file).ok()?;
                                let data: ForgeModData = toml::from_str(&raw_data).ok()?;

                                Some(
                                    data.mods
                                        .into_iter()
                                        .map(|info| InstanceAddon {
                                            name: info.display_name.unwrap_or(info.mod_id),
                                            description: info.description,
                                            icon_path: info.logo_file,
                                            path: path.clone(),
                                        })
                                        .collect(),
                                )
                            }
                            Loader::Forge => {
                                if let Ok(mut data_file) = archive.by_path("META-INF/mods.toml") {
                                    let raw_data = std::io::read_to_string(&mut data_file).ok()?;
                                    let data: ForgeModData = toml::from_str(&raw_data).ok()?;

                                    Some(
                                        data.mods
                                            .into_iter()
                                            .map(|info| InstanceAddon {
                                                name: info.display_name.unwrap_or(info.mod_id),
                                                description: info.description,
                                                icon_path: info.logo_file,
                                                path: path.clone(),
                                            })
                                            .collect(),
                                    )
                                } else {
                                    let mut data_file = archive.by_path("mcmod.info").ok()?;
                                    let raw_data = std::io::read_to_string(&mut data_file).ok()?;
                                    let data: LegacyForgeModData =
                                        serde_json::from_str(&raw_data).ok()?;

                                    Some(
                                        data.0
                                            .into_iter()
                                            .map(|info| InstanceAddon {
                                                name: info.name.unwrap_or(info.mod_id),
                                                description: info.description,
                                                icon_path: info.logo_file,
                                                path: path.clone(),
                                            })
                                            .collect(),
                                    )
                                }
                            }
                            Loader::Vanilla => unreachable!(),
                        }
                    }
                    Err(e) => {
                        spdlog::error!("failure while loading entry in mods folder: {:?}", e);
                        None
                    }
                })
                .flatten()
                .collect()
        } else {
            Vec::new()
        };

        let resourcepack_dir = minecraft_dir.join("resourcepacks");
        let resourcepacks: Vec<InstanceAddon> =
            if resourcepack_dir.exists() && resourcepack_dir.is_dir() {
                let entries = std::fs::read_dir(resourcepack_dir).context(IoSnafu)?;

                entries
                .flat_map(|data| match data {
                    Ok(entry) => {
                        // this is so much simpler than loading mods. very thankful for that
                        let path = entry.path();
                        let name = entry.file_name().to_string_lossy().to_string();
                        let icon_path = if path.is_dir() {
                            let pack_path = path.join("pack,png");

                            if !pack_path.exists() {
                                None
                            } else {
                                Some(String::from("pack.png"))
                            }
                        } else {
                            if path.extension().is_none_or(|ext| ext != "zip") {
                                spdlog::error!(
                                    "wrong file extension detected in resourcepacks folder: {:?}",
                                    path
                                );
                            };

                            let file = std::fs::File::open(&path).ok()?;
                            let mut archive = zip::ZipArchive::new(file).ok()?;

                            let pack_exists = archive.by_name("pack.png").is_ok();

                            if !pack_exists { None } else { Some(String::from("pack.png")) }
                        };

                        Some(InstanceAddon {
                            name,
                            description: None,
                            icon_path,
                            path,
                        })
                    }
                    Err(e) => {
                        spdlog::error!(
                            "failure while loading entry in resourcepacks folder: {:?}",
                            e
                        );
                        None
                    }
                })
                .collect()
            } else {
                Vec::new()
            };

        let shaderpack_dir = minecraft_dir.join("shaderpacks");
        let shaderpacks = if shaderpack_dir.exists() && shaderpack_dir.is_dir() {
            let entries = std::fs::read_dir(shaderpack_dir).context(IoSnafu)?;

            entries
                .flat_map(|data| match data {
                    Ok(entry) => {
                        let path = entry.path();
                        let name = entry.file_name().to_string_lossy().to_string();

                        Some(InstanceAddon {
                            name,
                            description: None,
                            icon_path: None,
                            path,
                        })
                    }
                    Err(e) => {
                        spdlog::error!(
                            "failure while loading entry in shaderpacks folder: {:?}",
                            e
                        );
                        None
                    }
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok(InstanceAddonCache {
            mods,
            resourcepacks,
            shaderpacks,
        })
    }
}

impl Instance {
    // convenience method

    pub fn load(path: &Path) -> IoResult<Self> {
        let metadata = InstanceMetadata::load(path)?;
        let settings = InstanceSettings::load(path)?;
        let rinth_meta = InstanceModrinthData::load(path)?;

        let addon_cache = InstanceAddonCache::load(path, metadata.install.loader())?;

        Ok(Instance {
            metadata,
            settings,
            rinth_meta,
            path: path.to_owned(),
            addon_cache,
        })
    }
}

pub fn find_instances(path: &Path) -> IoResult<IndexMap<usize, Instance, FxBuildHasher>> {
    let entries = std::fs::read_dir(path).context(IoSnafu)?;

    let mut next_id = 0;

    Ok(entries
        .flat_map(|data| match data {
            Ok(entry) => {
                let path = entry.path();
                if !path.is_dir() {
                    spdlog::warn!("found illegal file in instances folder: {}", path.display());
                    return None;
                };

                match Instance::load(&path) {
                    Ok(inst) => {
                        next_id += 1;
                        Some((next_id, inst))
                    }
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
        .collect())
}

pub const MINECRAFT_DIR: &str = "minecraft";

pub fn create_instance(instances_dir: &Path, metadata: InstanceMetadata) -> IoResult<Instance> {
    let slug = slugify(&metadata.display_name);

    // THIS WILL ALWAYS RETURN
    let dir = (0..)
        .map(|i| {
            if i == 0 {
                instances_dir.join(&slug)
            } else {
                instances_dir.join(format!("{slug}({i})"))
            }
        })
        .find(|p| !p.exists())
        .unwrap();

    std::fs::create_dir(&dir).context(IoSnafu)?;

    let settings = InstanceSettings::default();
    let rinth_meta = InstanceModrinthData::default();

    metadata.save(&dir)?;
    settings.save(&dir)?;
    rinth_meta.save(&dir)?;

    std::fs::create_dir(dir.join(MINECRAFT_DIR)).context(IoSnafu)?;

    Ok(Instance {
        metadata,
        settings,
        rinth_meta,
        addon_cache: InstanceAddonCache::default(),
        path: dir,
    })
}
