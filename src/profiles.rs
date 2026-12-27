use crate::{
    PROFILES_DIR,
    content_reader::{self, Content, ContentType},
    error::Error,
    modrinth::ModrinthVersion,
};
use fs_err as fs;
use iced::{
    futures::{SinkExt, Stream, channel::mpsc},
    stream,
};
use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;
use serde::{Deserialize, Serialize};
use slug::slugify;
use std::{
    collections::HashMap,
    fmt::Debug,
    path::{Path, PathBuf},
};
use strum::{Display, IntoStaticStr, VariantArray};
use uuid::Uuid;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, IntoStaticStr, VariantArray, Display,
)]
pub enum Loader {
    Vanilla,
    Fabric,
    Quilt,
    NeoForge,
    Forge,
    Ornithe,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum LoaderInstall {
    #[default]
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
    Ornithe {
        version: String,
    },
    Pending {
        loader: Loader,
        loader_version: Option<String>,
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
            Self::Ornithe { version } => Some(format!("ornithe-loader-{version}-{mc_version}")),
            Self::Pending { .. } => None,
        }
    }

    pub fn loader_version(&self) -> Option<&str> {
        match self {
            Self::Forge { version }
            | Self::Quilt { version }
            | Self::Fabric { version }
            | Self::NeoForge { version }
            | Self::Ornithe { version } => Some(version),
            Self::Pending { loader_version, .. } => loader_version.as_ref().map(|v| v.as_str()),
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
            Self::Ornithe { .. } => Loader::Ornithe,
        }
    }

    pub fn pending_default() -> Self {
        Self::Pending {
            loader: Loader::Vanilla,
            loader_version: None,
        }
    }

    pub fn finish_download(&self) -> Self {
        match self.clone() {
            Self::Pending {
                loader: Loader::Fabric,
                loader_version: Some(loader_version),
            } => LoaderInstall::Fabric {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::Quilt,
                loader_version: Some(loader_version),
            } => LoaderInstall::Quilt {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::NeoForge,
                loader_version: Some(loader_version),
            } => LoaderInstall::NeoForge {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::Forge,

                loader_version: Some(loader_version),
            } => LoaderInstall::Forge {
                version: loader_version,
            },
            Self::Pending {
                loader: Loader::Ornithe,
                loader_version: Some(loader_version),
            } => LoaderInstall::Ornithe {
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Metadata {
    pub version: String,
    pub install: LoaderInstall,
    pub index: usize,
}

impl Metadata {
    pub fn load(file_path: &Path) -> Result<Self, Error> {
        let metadata = fs::read_to_string(file_path)?;
        let metadata: Metadata = serde_json::from_str(&metadata)?;

        Ok(metadata)
    }

    pub fn save(&self, file_path: &Path) -> Result<(), Error> {
        let metadata = serde_json::to_string(&self)?;

        fs::write(file_path, metadata)?;

        Ok(())
    }

    pub fn path(profile_path: &Path) -> PathBuf {
        profile_path.join("profile.json")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct JavaSettings {
    pub min_mib: u64,
    pub max_mib: u64,
    pub optimized_defaults: bool,
    pub custom_args: String,
    pub home: Option<PathBuf>,
}

impl Default for JavaSettings {
    fn default() -> Self {
        Self {
            min_mib: 4096,
            max_mib: 4096,
            optimized_defaults: true,
            custom_args: String::new(),
            home: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, Copy, PartialEq, Eq, VariantArray)]
pub enum UseElyPatch {
    Always,
    #[default]
    WithElyAccount,
    Never,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Sandbox {
    pub enabled: bool,
    pub allow_network: bool,
    pub read_only_paths: Vec<PathBuf>,
    pub read_write_paths: Vec<PathBuf>,
}

impl Default for Sandbox {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_network: true,
            read_only_paths: Vec::new(),
            read_write_paths: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub display_name: String,
    pub logging_enabled: bool,
    pub use_ely_patch: UseElyPatch,
    pub java: JavaSettings,
    pub custom_game_args: String,
    pub custom_wrapper_args: String,
    pub sandbox: Sandbox,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub enum ArgumentKind {
    Java,
    Game,
    Wrapper,
}

impl Settings {
    pub fn new(display_name: String) -> Self {
        Self {
            display_name,
            ..Self::default()
        }
    }

    pub fn default() -> Self {
        Self {
            display_name: String::new(),
            logging_enabled: false,
            use_ely_patch: UseElyPatch::default(),
            java: JavaSettings::default(),
            custom_game_args: String::new(),
            custom_wrapper_args: String::new(),
            sandbox: Sandbox::default(),
        }
    }

    pub fn add_arguments(&mut self, argument_kind: ArgumentKind, new_arguments: String) {
        let arguments_needed = match argument_kind {
            ArgumentKind::Java => &mut self.java.custom_args,
            ArgumentKind::Game => &mut self.custom_game_args,
            ArgumentKind::Wrapper => &mut self.custom_wrapper_args,
        };

        if !arguments_needed.is_empty() && !arguments_needed.ends_with(" ") {
            arguments_needed.push_str(" ");
        };

        arguments_needed.push_str(&new_arguments);
    }

    pub fn load(file_path: &Path) -> Result<Self, Error> {
        let settings = fs::read_to_string(file_path)?;
        let settings: Settings = toml::from_str(&settings)?;

        Ok(settings)
    }

    pub fn save(&self, file_path: &Path) -> Result<(), Error> {
        let encoded = toml::to_string_pretty(&self)?;

        fs::write(file_path, encoded)?;

        Ok(())
    }

    pub fn path(profile_path: &Path) -> PathBuf {
        profile_path.join("settings.toml")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthItem {
    pub version_id: String,
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModrinthData(pub HashMap<String, ModrinthItem>);

impl ModrinthData {
    pub fn load(file_path: &Path) -> Result<Self, Error> {
        let modrinth_data = fs::read_to_string(file_path)?;
        let modrinth_data: ModrinthData = serde_json::from_str(&modrinth_data)?;

        Ok(modrinth_data)
    }

    pub fn save(&self, file_path: &Path) -> Result<(), Error> {
        let modrinth_data = serde_json::to_string(&self)?;

        fs::write(file_path, modrinth_data)?;

        Ok(())
    }

    pub fn path(profile_path: &Path) -> PathBuf {
        profile_path.join("modrinth-meta.json")
    }

    pub fn resolve_downloads(versions: Vec<ModrinthVersion>) -> HashMap<String, ModrinthItem> {
        versions
            .into_iter()
            .map(|v| {
                let filename = v
                    .primary_file()
                    .map(|v| v.filename.clone())
                    .unwrap_or_default();

                (
                    v.project_id,
                    ModrinthItem {
                        version_id: v.id,
                        filename,
                    },
                )
            })
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub metadata: Metadata,
    pub settings: Settings,
    pub rinth_meta: ModrinthData,
    pub path: PathBuf,
    #[serde(skip)]
    pub content_cache: ContentCache,
}

pub type ContentList = HashMap<Uuid, Content>;

#[derive(Debug, Clone, Default)]
pub struct ContentCache {
    pub mods: ContentList,
    pub resourcepacks: ContentList,
    pub shaderpacks: ContentList,
}

impl ContentCache {
    pub fn load(path: &Path, loader: Loader) -> Result<Self, Error> {
        let minecraft_dir = path.join(MINECRAFT_DIR);

        // load mods
        let mod_dir = minecraft_dir.join("mods");
        let mods: ContentList = if mod_dir.exists() && mod_dir.is_dir() && loader != Loader::Vanilla
        {
            let entries = fs::read_dir(mod_dir)?;

            entries
                .flat_map(|data| match data {
                    Ok(entry) => {
                        let path = entry.path();

                        match content_reader::scan_mod(path) {
                            Ok(mods) => Some(mods),
                            Err(e) => {
                                log::error!("content reader failed to scan mod, error: {:?}", e);
                                None
                            }
                        }
                    }
                    Err(e) => {
                        log::error!("failure while loading entry in mods folder: {:?}", e);
                        None
                    }
                })
                .flatten()
                .map(|content| (Uuid::new_v4(), content))
                .collect()
        } else {
            ContentList::new()
        };

        let resourcepack_dir = minecraft_dir.join("resourcepacks");
        let resourcepacks: ContentList = if resourcepack_dir.exists() && resourcepack_dir.is_dir() {
            let entries = fs::read_dir(resourcepack_dir)?;

            entries
                .flat_map(|data| match data {
                    Ok(entry) => {
                        let path = entry.path();

                        match content_reader::scan_resourcepack(path) {
                            Ok(resourcepack) => Some((Uuid::new_v4(), resourcepack)),
                            Err(e) => {
                                log::error!(
                                    "content_reader failed to scan resourcepack, error: {:?}",
                                    e
                                );
                                None
                            }
                        }
                    }
                    Err(e) => {
                        log::error!(
                            "failure while loading entry in resourcepacks folder: {:?}",
                            e
                        );
                        None
                    }
                })
                .collect()
        } else {
            ContentList::new()
        };

        let shaderpack_dir = minecraft_dir.join("shaderpacks");
        let shaderpacks = if shaderpack_dir.exists() && shaderpack_dir.is_dir() {
            let entries = fs::read_dir(shaderpack_dir)?;

            entries
                .flat_map(|data| match data {
                    Ok(entry) => {
                        let path = entry.path();

                        match content_reader::scan_shaderpack(path) {
                            Ok(shaderpack) => Some((Uuid::new_v4(), shaderpack)),
                            Err(e) => {
                                log::error!(
                                    "content_reader failed to scan shaderpack, error: {:?}",
                                    e
                                );
                                None
                            }
                        }
                    }
                    Err(e) => {
                        log::error!("failure while loading entry in shaderpacks folder: {:?}", e);
                        None
                    }
                })
                .collect()
        } else {
            ContentList::new()
        };

        Ok(ContentCache {
            mods,
            resourcepacks,
            shaderpacks,
        })
    }

    pub fn list(&self, content_type: ContentType) -> &ContentList {
        match content_type {
            ContentType::Mod => &self.mods,
            ContentType::Resourcepack => &self.resourcepacks,
            ContentType::Shaderpack => &self.shaderpacks,
        }
    }

    pub fn list_mut(&mut self, content_type: ContentType) -> &mut ContentList {
        match content_type {
            ContentType::Mod => &mut self.mods,
            ContentType::Resourcepack => &mut self.resourcepacks,
            ContentType::Shaderpack => &mut self.shaderpacks,
        }
    }
}

impl Profile {
    // convenience method

    pub fn load(profile_path: &Path) -> Result<Self, Error> {
        let metadata = Metadata::load(&Metadata::path(profile_path))?;
        let settings = Settings::load(&Settings::path(profile_path))?;
        let rinth_meta = ModrinthData::load(&ModrinthData::path(profile_path))?;

        let content_cache = ContentCache::load(profile_path, metadata.install.loader())?;

        Ok(Profile {
            metadata,
            settings,
            rinth_meta,
            path: profile_path.to_owned(),
            content_cache,
        })
    }
}

pub fn find_profiles() -> Result<Cache, Error> {
    let entries = fs::read_dir(&**PROFILES_DIR)?;

    let mut next_id = 0;

    Ok(entries
        .flat_map(|data| match data {
            Ok(entry) => {
                let path = entry.path();
                if !path.is_dir() {
                    log::warn!("found illegal file in profiles folder: {}", path.display());
                    return None;
                };

                match Profile::load(&path) {
                    Ok(inst) => {
                        next_id += 1;
                        Some((next_id, inst))
                    }
                    Err(e) => {
                        log::error!("failure while loading profile: {:?}", e);
                        None
                    }
                }
            }
            Err(e) => {
                log::error!("failed to load entry in profile folder: {:?}", e);
                None
            }
        })
        .collect())
}

pub const MINECRAFT_DIR: &str = "minecraft";
pub const MAX_DISPLAY_NAME_CHARS: usize = 128;

pub fn create_profile(
    display_name: String,
    install: LoaderInstall,
    version: String,
    index: usize,
) -> Result<Profile, Error> {
    let slug = slugify(&display_name);

    // THIS WILL ALWAYS RETURN
    let dir = (0..)
        .map(|i| {
            if i == 0 {
                PROFILES_DIR.join(&slug)
            } else {
                PROFILES_DIR.join(format!("{slug}({i})"))
            }
        })
        .find(|p| !p.exists())
        .unwrap();

    fs::create_dir(&dir)?;

    let metadata = Metadata {
        install,
        version,
        index,
    };
    let settings = Settings::new(display_name);
    let rinth_meta = ModrinthData::default();

    metadata.save(&Metadata::path(&dir))?;
    settings.save(&Settings::path(&dir))?;
    rinth_meta.save(&ModrinthData::path(&dir))?;

    fs_err::create_dir(dir.join(MINECRAFT_DIR))?;

    Ok(Profile {
        metadata,
        settings,
        rinth_meta,
        content_cache: ContentCache::default(),
        path: dir,
    })
}

pub type Cache = IndexMap<usize, Profile, FxBuildHasher>;

pub fn watch_profile_content(minecraft_dir: PathBuf) -> impl Stream<Item = notify::Event> {
    stream::channel(2, async move |mut output| {
        use notify::{Event, PathOp, RecursiveMode, Watcher};

        let (tx, mut rx) = mpsc::unbounded::<notify::Result<Event>>();

        let mut watcher = match notify::recommended_watcher(move |event_result| {
            let _ = tx.unbounded_send(event_result);
        }) {
            Ok(watcher) => watcher,
            Err(e) => {
                log::error!("failed to get recommended_watcher, error: {:?}", e);
                return;
            }
        };

        let (mod_dir, resourcepack_dir, shaderpack_dir) = (
            minecraft_dir.join("mods"),
            minecraft_dir.join("resourcepacks"),
            minecraft_dir.join("shaderpacks"),
        );

        if let Err(e) = watcher.update_paths(
            [minecraft_dir, mod_dir, resourcepack_dir, shaderpack_dir]
                .iter()
                .filter_map(|path| {
                    if !path.exists() {
                        return None;
                    };
                    Some(PathOp::watch_non_recursive(path))
                })
                .collect(),
        ) {
            log::error!("failed to update watcher paths: {:?}", e);
            return;
        }

        while let Ok(Ok(event)) = rx.recv().await {
            // handle new folder creations
            if matches!(event.kind, notify::EventKind::Create(_)) {
                for path in event.paths.iter() {
                    if path.is_dir()
                        && ["mods", "resourcepacks", "shaderpacks"]
                            .into_iter()
                            .any(|folder| path.ends_with(folder))
                    {
                        if let Err(e) = watcher.watch(&path, RecursiveMode::NonRecursive) {
                            log::error!(
                                "failed to add new watcher path, path: {}, error: {:?}",
                                path.display(),
                                e
                            );
                            return;
                        }
                    }
                }

                continue;
            };

            if let Err(e) = output.send(event).await {
                log::error!("failed to output profile folder event: {:?}", e);
                break;
            }
        }
    })
}
