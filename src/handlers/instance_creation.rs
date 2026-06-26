// Instance creation popup handler

use std::{collections::HashMap, sync::Arc};

use crate::{
    App, Message, fl,
    handlers::instances::InstanceLoadable,
    instances::{InstanceMetadata, Loader, LoaderInstall, create_instance, find_instances},
    loaders::{
        fabric_quilt::{self, FabricCache},
        forge, neoforge,
    },
    moyang::{self, VersionManifest, VersionType, VersionVM},
    utils::GenericLoadable,
};
use iced::{
    Task,
    widget::{Id, combo_box},
};
use iced_toaster::{error_toast, success_toast};
use slug::slugify;
use sweeten::{scrollable::AbsoluteOffset, widget::operation::position};

pub type ManifestLoadable<T, E = String> = GenericLoadable<T, E>;

#[derive(Debug, Clone)]
pub enum ManifestMessage {
    Mojang(Result<VersionManifest, String>),
    Fabric(Result<FabricCache, String>),
    Quilt(Result<FabricCache, String>),
    NeoForge(Result<HashMap<String, Vec<String>>, String>),
    Forge(Result<HashMap<String, Vec<String>>, String>),
}

#[derive(Debug, Clone)]
pub(crate) enum InstancePopupMessage {
    Open,
    Manifest(ManifestMessage),
    NameChange(String),
    RevertName,
    LoaderChange(Loader),
    LoaderVersionChange(String),
    VersionChange(String),
    VersionTypeChange {
        kind: &'static VersionType,
        toggle: bool,
    },
    SearchChange(String),
    ScrollResults(Option<iced::Rectangle>),
    Refresh,
    Create,
    Cancel,
}

pub(crate) struct InstanceCreationPopup {
    pub open: bool,
    pub name: String,
    pub slugified_name: String, // preview
    pub name_changed: bool, // default version name = version, if the user doesn't change the name then it shall keep changing for each version
    pub search: String,
    pub meta: InstanceMetadata,
    pub version_type: Vec<VersionType>,
    pub modloader_state: Option<combo_box::State<String>>,
    pub column_id: position::Id,
    pub scrollable_id: Id,
    pub errors: Vec<&'static str>,
}

impl InstanceCreationPopup {
    pub fn new() -> Self {
        Self {
            open: false,
            name: "My profile".to_string(),
            slugified_name: "my-profile".to_string(),
            name_changed: false,
            search: String::new(),
            meta: InstanceMetadata::default(),
            version_type: vec![VersionType::Release],
            modloader_state: None,
            column_id: position::Id::unique(),
            scrollable_id: Id::unique(),
            errors: Vec::new(),
        }
    }
}

fn fetch_manifest<T: Send + 'static>(
    future: impl Future<Output = reqwest::Result<T>> + Send + 'static,
    wrap: impl FnOnce(Result<T, String>) -> ManifestMessage + Send + 'static,
) -> Task<Message> {
    Task::perform(
        async move { future.await.map_err(|e| format!("{e:#}")) },
        move |result| Message::InstancePopup(InstancePopupMessage::Manifest(wrap(result))),
    )
}

fn nearest_version<'a>(
    all_versions: &'a [VersionVM],
    supported: &'a [&str],
    target: &str,
) -> Option<&'a str> {
    let target_idx = all_versions.iter().position(|v| v.id == target)?;

    all_versions
        .iter()
        .enumerate()
        .filter(|(_, v)| supported.contains(&v.id.as_str()))
        .min_by_key(|(i, _)| i.abs_diff(target_idx))
        .map(|(_, v)| v.id.as_str())
}

impl App {
    pub(crate) fn instance_handler(&mut self, msg: InstancePopupMessage) -> Task<Message> {
        match msg {
            InstancePopupMessage::Open => {
                self.instance_popup.open = true;

                let mut tasks = Vec::new();

                match &self.cached_vm {
                    ManifestLoadable::NotAsked => {
                        tasks.push(fetch_manifest(
                            moyang::fetch_version_manifest(),
                            ManifestMessage::Mojang,
                        ));
                    }
                    ManifestLoadable::Loaded(cache) => {
                        self.instance_popup.meta.version = cache.latest.release.clone();
                        self.instance_popup.slugified_name = slugify(&cache.latest.release);
                    }
                    _ => {}
                }

                if self.cached_fabric_versions.not_asked() {
                    self.cached_fabric_versions = ManifestLoadable::Loading;

                    tasks.push(fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::FABRIC_META,
                            fabric_quilt::FABRIC_VERSION_LIST,
                        ),
                        ManifestMessage::Fabric,
                    ))
                }

                if self.cached_quilt_versions.not_asked() {
                    self.cached_quilt_versions = ManifestLoadable::Loading;

                    tasks.push(fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::QUILT_META,
                            fabric_quilt::QUILT_VERSION_LIST,
                        ),
                        ManifestMessage::Quilt,
                    ))
                }

                if self.cached_neoforge_versions.not_asked() {
                    self.cached_neoforge_versions = ManifestLoadable::Loading;

                    tasks.push(fetch_manifest(
                        neoforge::get_versions(),
                        ManifestMessage::NeoForge,
                    ));
                }

                if self.cached_forge_versions.not_asked() {
                    self.cached_forge_versions = ManifestLoadable::Loading;

                    tasks.push(fetch_manifest(
                        forge::get_versions(),
                        ManifestMessage::Forge,
                    ))
                }

                return Task::batch(tasks);
            }
            InstancePopupMessage::Refresh => {
                self.cached_vm = ManifestLoadable::Loading;
                self.cached_fabric_versions = ManifestLoadable::Loading;
                self.cached_quilt_versions = ManifestLoadable::Loading;
                self.cached_neoforge_versions = ManifestLoadable::Loading;
                self.cached_forge_versions = ManifestLoadable::Loading;

                self.instance_popup.modloader_state = None;
                self.instance_popup.meta.version = String::new();
                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader: Loader::Vanilla,
                    loader_version: String::new(),
                };

                return Task::batch([
                    fetch_manifest(moyang::fetch_version_manifest(), ManifestMessage::Mojang),
                    fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::FABRIC_META,
                            fabric_quilt::FABRIC_VERSION_LIST,
                        ),
                        ManifestMessage::Fabric,
                    ),
                    fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::QUILT_META,
                            fabric_quilt::QUILT_VERSION_LIST,
                        ),
                        ManifestMessage::Quilt,
                    ),
                    fetch_manifest(neoforge::get_versions(), ManifestMessage::NeoForge),
                    fetch_manifest(forge::get_versions(), ManifestMessage::Forge),
                ]);
            }
            InstancePopupMessage::VersionChange(ver) => {
                self.instance_popup.meta.version = ver.clone();

                let loader = self.instance_popup.meta.install.loader();

                match loader {
                    Loader::Fabric | Loader::Quilt => {} // share the same versions across all MC versions
                    Loader::NeoForge
                        if let Some(versions) = self
                            .cached_neoforge_versions
                            .maybe_get()
                            .and_then(|v| v.get(&self.instance_popup.meta.version).cloned()) =>
                    {
                        self.instance_popup.meta.install = LoaderInstall::Pending {
                            loader,
                            loader_version: versions.first().unwrap_or(&String::new()).clone(),
                        };

                        self.instance_popup.modloader_state = Some(combo_box::State::new(versions));
                    }
                    Loader::Forge
                        if let Some(versions) = self
                            .cached_forge_versions
                            .maybe_get()
                            .and_then(|v| v.get(&self.instance_popup.meta.version).cloned()) =>
                    {
                        self.instance_popup.meta.install = LoaderInstall::Pending {
                            loader,
                            loader_version: versions.first().unwrap_or(&String::new()).clone(),
                        };

                        self.instance_popup.modloader_state = Some(combo_box::State::new(versions));
                    }
                    _ => {}
                }

                if !self.instance_popup.name_changed {
                    self.instance_popup.name = ver.clone();
                    self.instance_popup.slugified_name = slugify(&self.instance_popup.name);
                }
            }
            InstancePopupMessage::Manifest(manifest_msg) => match manifest_msg {
                ManifestMessage::Mojang(Ok(v)) => {
                    self.instance_popup.meta.version = v.latest.release.clone();
                    if !self.instance_popup.name_changed {
                        self.instance_popup.name = v.latest.release.clone();
                        self.instance_popup.slugified_name = slugify(&v.latest.release);
                    };

                    self.cached_vm = ManifestLoadable::Loaded(v)
                }
                ManifestMessage::Mojang(Err(e)) => {
                    spdlog::error!("failed to load mojang version manifest: {:?}", e);
                    self.cached_vm = ManifestLoadable::Failed(e);
                }
                ManifestMessage::Fabric(Ok(v)) => {
                    self.cached_fabric_versions = ManifestLoadable::Loaded(v)
                }
                ManifestMessage::Fabric(Err(e)) => {
                    spdlog::error!("failed to load fabric version manifest: {:?}", e);
                    self.cached_fabric_versions = ManifestLoadable::Failed(e);
                }
                ManifestMessage::Quilt(Ok(v)) => {
                    self.cached_quilt_versions = ManifestLoadable::Loaded(v)
                }
                ManifestMessage::Quilt(Err(e)) => {
                    spdlog::error!("failed to load quilt version manifest: {:?}", e);
                    self.cached_quilt_versions = ManifestLoadable::Failed(e);
                }
                ManifestMessage::NeoForge(Ok(v)) => {
                    self.cached_neoforge_versions = ManifestLoadable::Loaded(v)
                }
                ManifestMessage::NeoForge(Err(e)) => {
                    spdlog::error!("failed to load neoforge version manifest: {:?}", e);
                    self.cached_neoforge_versions = ManifestLoadable::Failed(e);
                }
                ManifestMessage::Forge(Ok(v)) => {
                    self.cached_forge_versions = ManifestLoadable::Loaded(v)
                }
                ManifestMessage::Forge(Err(e)) => {
                    spdlog::error!("failed to load forge version manifest: {:?}", e);
                    self.cached_forge_versions = ManifestLoadable::Failed(e);
                }
            },
            InstancePopupMessage::NameChange(name) => {
                self.instance_popup.name_changed = true;
                self.instance_popup.name = name;

                if !self.instance_popup.name.is_empty() {
                    self.instance_popup.slugified_name = slugify(&self.instance_popup.name)
                } else {
                    self.instance_popup.slugified_name = "...".to_string();
                }
            }
            InstancePopupMessage::RevertName => {
                self.instance_popup.name_changed = false;
                self.instance_popup.name = self.instance_popup.meta.version.clone();

                self.instance_popup.slugified_name = slugify(&self.instance_popup.name);
            }
            InstancePopupMessage::LoaderChange(loader) => {
                // the Else clause is there just in case. technically, it shouldn't be possible to switch to any modloader while their data is still loading;
                // but we're in Rust.
                let Some(supported_game_versions) = (match loader {
                    Loader::Fabric => self.cached_fabric_versions.maybe_get().map(|v| {
                        v.game_versions
                            .iter()
                            .map(|s| s.as_str())
                            .collect::<Vec<&str>>()
                    }),
                    Loader::Quilt => self
                        .cached_quilt_versions
                        .maybe_get()
                        .map(|v| v.game_versions.iter().map(|s| s.as_str()).collect()),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .maybe_get()
                        .map(|v| v.keys().map(|s| s.as_str()).collect()),
                    Loader::Forge => self
                        .cached_forge_versions
                        .maybe_get()
                        .map(|v| v.keys().map(|s| s.as_str()).collect()),
                    Loader::Vanilla => None, // trigger the else clause
                }) else {
                    self.instance_popup.modloader_state = None;
                    self.instance_popup.meta.install = LoaderInstall::Pending {
                        loader: Loader::Vanilla,
                        loader_version: String::new(),
                    };

                    return Task::none();
                };

                // despite the name, here we also calculate version fallback and switch to it; not just the scroll_task
                let scroll_task: Task<Message> = 'scroll: {
                    if supported_game_versions.contains(&self.instance_popup.meta.version.as_str())
                    {
                        break 'scroll Task::none();
                    };

                    let Some(version_list) = self.cached_vm.maybe_get() else {
                        break 'scroll Task::none();
                    };

                    let Some(fallback) = nearest_version(
                        version_list.versions.as_slice(),
                        supported_game_versions.as_slice(),
                        &self.instance_popup.meta.version,
                    ) else {
                        spdlog::warn!(
                            "failed to find game version fallback for: {}",
                            &self.instance_popup.meta.version
                        );
                        break 'scroll Task::none();
                    };

                    self.instance_popup.meta.version = fallback.to_owned();
                    if !self.instance_popup.name_changed {
                        self.instance_popup.name = self.instance_popup.meta.version.clone();
                        self.instance_popup.slugified_name =
                            slugify(&self.instance_popup.meta.version);
                    };

                    // find the version type used
                    let Some(fallback_info) =
                        version_list.versions.iter().find(|a| a.id == fallback)
                    else {
                        break 'scroll Task::none();
                    };

                    self.instance_popup.version_type = vec![fallback_info.version_type];

                    let Some(index) = version_list
                        .versions
                        .iter()
                        .filter(|a| a.version_type == fallback_info.version_type)
                        .enumerate()
                        .position(|(_, v)| v.id == fallback)
                    else {
                        break 'scroll Task::none();
                    };

                    position::find_position(self.instance_popup.column_id.clone(), index)
                        .map(|r| Message::InstancePopup(InstancePopupMessage::ScrollResults(r)))
                };

                let Some(loader_versions) = (match loader {
                    Loader::Fabric => self
                        .cached_fabric_versions
                        .maybe_get()
                        .map(|v| v.loader_versions.clone()),
                    Loader::Quilt => self
                        .cached_quilt_versions
                        .maybe_get()
                        .map(|v| v.loader_versions.clone()),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .maybe_get()
                        .and_then(|v| v.get(&self.instance_popup.meta.version).cloned()),
                    Loader::Forge => self
                        .cached_forge_versions
                        .maybe_get()
                        .and_then(|v| v.get(&self.instance_popup.meta.version).cloned()),
                    Loader::Vanilla => unreachable!("cancelled above"),
                }) else {
                    // this should ALSO be impossible, but ultimately, guard
                    return Task::none();
                };

                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader,
                    loader_version: loader_versions.first().cloned().unwrap_or_default(),
                };

                self.instance_popup.modloader_state = Some(combo_box::State::new(loader_versions));

                return scroll_task;
            }
            InstancePopupMessage::ScrollResults(Some(bounds)) => {
                return iced::widget::operation::scroll_to(
                    self.instance_popup.scrollable_id.clone(),
                    AbsoluteOffset {
                        x: None,
                        y: Some(bounds.y),
                    },
                );
            }
            InstancePopupMessage::ScrollResults(None) => {
                spdlog::warn!("didn't find any results in scrollable for modloader fallback :(");
            }
            InstancePopupMessage::LoaderVersionChange(version) => {
                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader: self.instance_popup.meta.install.loader(),
                    loader_version: version,
                }
            }
            InstancePopupMessage::VersionTypeChange { kind, toggle } => {
                if toggle {
                    self.instance_popup.version_type.push(*kind);
                } else {
                    self.instance_popup.version_type.retain(|i| i != kind);
                }
            }
            InstancePopupMessage::SearchChange(new) => {
                self.instance_popup.search = new.to_lowercase()
            }
            InstancePopupMessage::Create => {
                // Check errors
                self.instance_popup.errors.clear();

                if self.instance_popup.meta.version.is_empty() {
                    // What
                    self.instance_popup.errors.push("nover");
                }

                if self.instance_popup.name.trim().is_empty() {
                    self.instance_popup.errors.push("empty");
                }

                if self.instance_popup.name.len() > 255 {
                    self.instance_popup.errors.push("long");
                }

                let normalized_name = slugify(&self.instance_popup.name);

                #[cfg(target_os = "windows")]
                {
                    const RESERVED: &[&str] = &[
                        "CON", "PRN", "AUX", "NUL", "COM0", "COM1", "COM2", "COM3", "COM4", "COM5",
                        "COM6", "COM7", "COM8", "COM9", "LPT0", "LPT1", "LPT2", "LPT3", "LPT4",
                        "LPT5", "LPT6", "LPT7", "LPT8", "CONIN$", "CONOUT$",
                    ];

                    if RESERVED
                        .iter()
                        .any(|r| self.instance_popup.name.eq_ignore_ascii_case(r))
                    {
                        self.instance_popup.errors.push("reserved");
                    };
                }

                if !self.instance_popup.errors.is_empty() {
                    return Task::none();
                }
                self.instance_popup.meta.display_name = self.instance_popup.name.clone();

                let next_index = self
                    .cached_instances
                    .maybe_get()
                    .map(|insts| insts.iter().map(|i| i.metadata.index).max().unwrap_or(-1) + 1)
                    .unwrap_or(0);
                self.instance_popup.meta.index = next_index;

                let instances_dir = self.data_path.join("instances");

                let task = match create_instance(
                    &instances_dir,
                    self.instance_popup.meta.clone(),
                    &normalized_name,
                ) {
                    Ok(inst) => {
                        let cache_task = if let InstanceLoadable::Loaded(ref mut cache) =
                            self.cached_instances
                        {
                            cache.push(inst);
                            Task::none()
                        } else {
                            spdlog::warn!(
                                "still trying to find instances while creating one! are we overload?"
                            );

                            Task::perform(
                                async move {
                                    tokio::task::spawn_blocking(move || {
                                        find_instances(&instances_dir).map_err(Arc::new)
                                    })
                                    .await
                                    .unwrap()
                                },
                                Message::InstancesScanned,
                            )
                        };

                        self.toaster.push(
                            success_toast!(fl!("inst-creation-toast-success"))
                                .title(fl!("inst-creation-manager")),
                        );

                        cache_task
                    }
                    Err(e) => {
                        spdlog::error!("failed to create instance: {:?}", e);
                        self.toaster.push(
                            error_toast!(fl!(
                                "inst-creation-toast-creation",
                                error = e.to_string()
                            ))
                            .title(fl!("inst-creation-manager")),
                        );
                        Task::none()
                    }
                };

                self.instance_popup = InstanceCreationPopup::new();
                return task;
            }
            InstancePopupMessage::Cancel => {
                self.instance_popup = InstanceCreationPopup::new();
            }
        }
        Task::none()
    }
}
