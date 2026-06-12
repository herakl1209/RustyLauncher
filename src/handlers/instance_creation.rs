// Instance creation popup handler

use std::collections::{HashMap, HashSet};

use crate::{
    App, Message, fl,
    instances::{
        CreateResponse, InstanceMetadata, Loader, LoaderInstall, create_instance, scan_instances,
    },
    loaders::{fabric_quilt, forge, neoforge},
    moyang::{self, VersionManifest, VersionType, VersionVM},
};
use iced::{
    Task,
    widget::{Id, combo_box},
};
use iced_toaster::{error_toast, success_toast};
use slug::slugify;
use sweeten::{scrollable::AbsoluteOffset, widget::operation::position};

#[derive(Debug, Clone)]
pub(crate) enum ManifestKind {
    Mojang(VersionManifest),
    Fabric((HashSet<String>, Vec<String>)),
    Quilt((HashSet<String>, Vec<String>)),
    Forge(HashMap<String, Vec<String>>),
    NeoForge(HashMap<String, Vec<String>>),
}

#[derive(Debug, Clone)]
pub(crate) enum InstancePopupMessage {
    Open,
    ManifestsLoaded(Result<ManifestKind, String>),
    NameChange(String),
    RevertName,
    LoaderChange {
        loader: Loader,
        version: Option<String>,
    },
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
    pub meta: InstanceMetadata,
    pub ver_type: Vec<VersionType>,
    pub ver_search: String,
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
            meta: InstanceMetadata::default(),
            ver_type: vec![VersionType::Release],
            ver_search: String::new(),
            modloader_state: None,
            column_id: position::Id::unique(),
            scrollable_id: Id::unique(),
            errors: Vec::new(),
        }
    }
}

fn fetch_manifest<T: Send + 'static>(
    future: impl Future<Output = anyhow::Result<T>> + Send + 'static,
    wrap: impl FnOnce(T) -> ManifestKind + Send + 'static,
) -> Task<Message> {
    Task::perform(
        async move { future.await.map_err(|e| format!("{e:#}")) },
        move |result| {
            Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(result.map(wrap)))
        },
    )
}

fn nearest_version<'a>(
    all_versions: &'a Vec<VersionVM>,
    supported: impl Fn(&str) -> bool,
    target: &str,
) -> Option<&'a str> {
    let target_idx = all_versions.iter().position(|v| v.id == target)?;

    all_versions
        .iter()
        .enumerate()
        .filter(|(_, v)| supported(&v.id))
        .min_by_key(|(i, _)| i.abs_diff(target_idx))
        .map(|(_, v)| v.id.as_str())
}

impl App {
    pub(crate) fn instance_handler(&mut self, msg: InstancePopupMessage) -> Task<Message> {
        match msg {
            InstancePopupMessage::Open => {
                self.instance_popup.open = true;

                let mut tasks = Vec::new();
                if let Some(cache) = self.cached_vm.as_ref() {
                    self.instance_popup.meta.version = cache.latest.release.clone();
                    self.instance_popup.slugified_name = slugify(&self.instance_popup.name);
                } else {
                    tasks.push(fetch_manifest(
                        moyang::fetch_version_manifest(),
                        ManifestKind::Mojang,
                    ))
                }

                if self.cached_fabric_loaders.is_empty() || self.cached_fabric_versions.is_empty() {
                    tasks.push(fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::FABRIC_META,
                            fabric_quilt::FABRIC_VERSION_LIST,
                        ),
                        ManifestKind::Fabric,
                    ))
                }

                if self.cached_quilt_loaders.is_empty() || self.cached_quilt_versions.is_empty() {
                    tasks.push(fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::QUILT_META,
                            fabric_quilt::QUILT_VERSION_LIST,
                        ),
                        ManifestKind::Quilt,
                    ))
                }

                if self.cached_neoforge_versions.is_empty() {
                    tasks.push(fetch_manifest(
                        neoforge::get_versions(),
                        ManifestKind::NeoForge,
                    ));
                }

                if self.cached_forge_versions.is_empty() {
                    tasks.push(fetch_manifest(forge::get_versions(), ManifestKind::Forge))
                }

                return Task::batch(tasks);
            }
            InstancePopupMessage::Refresh => {
                // explicit refresh message requested by user

                self.cached_vm = None;
                self.cached_fabric_loaders = Vec::new();
                self.cached_quilt_loaders = Vec::new();
                self.cached_fabric_versions = HashSet::new();
                self.cached_quilt_versions = HashSet::new();
                self.cached_forge_versions = HashMap::new();
                self.cached_neoforge_versions = HashMap::new();

                self.instance_popup.modloader_state = None;
                self.instance_popup.meta.version = "".to_string();
                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader: Loader::Vanilla,
                    loader_version: "".to_string(),
                };

                return Task::batch([
                    fetch_manifest(moyang::fetch_version_manifest(), ManifestKind::Mojang),
                    fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::FABRIC_META,
                            fabric_quilt::FABRIC_VERSION_LIST,
                        ),
                        ManifestKind::Fabric,
                    ),
                    fetch_manifest(
                        fabric_quilt::get_everything(
                            fabric_quilt::QUILT_META,
                            fabric_quilt::QUILT_VERSION_LIST,
                        ),
                        ManifestKind::Quilt,
                    ),
                    fetch_manifest(neoforge::get_versions(), ManifestKind::NeoForge),
                    fetch_manifest(forge::get_versions(), ManifestKind::Forge),
                ]);
            }
            InstancePopupMessage::VersionChange(ver) => {
                self.instance_popup.meta.version = ver.clone();

                let loader = self.instance_popup.meta.install.loader();

                // check loader versions
                let loader_version = match loader {
                    Loader::Fabric => self.cached_fabric_loaders.first().cloned(),
                    Loader::Quilt => self.cached_quilt_loaders.first().cloned(),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .get(&self.instance_popup.meta.version)
                        .and_then(|v| v.first())
                        .cloned(),
                    Loader::Forge => self
                        .cached_forge_versions
                        .get(&self.instance_popup.meta.version)
                        .and_then(|v| v.first())
                        .cloned(),
                    Loader::Vanilla => None,
                }
                .unwrap_or_default();

                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader,
                    loader_version,
                };
                if !self.instance_popup.name_changed {
                    self.instance_popup.name = ver.clone();
                    self.instance_popup.slugified_name = slugify(&self.instance_popup.name);
                }
            }
            InstancePopupMessage::ManifestsLoaded(manifest) => match manifest {
                Ok(kind) => match kind {
                    ManifestKind::Mojang(m) => {
                        if self.instance_popup.meta.version.is_empty()
                            && !self.instance_popup.name_changed
                        {
                            self.instance_popup.meta.version = m.latest.release.clone();
                            self.instance_popup.name = m.latest.release.clone();
                            self.instance_popup.slugified_name = slugify(&self.instance_popup.name);
                        }
                        self.cached_vm = Some(m);
                    }
                    ManifestKind::Fabric((game_versions, loader_versions)) => {
                        self.cached_fabric_loaders = loader_versions;
                        self.cached_fabric_versions = game_versions;
                    }
                    ManifestKind::Quilt((game_versions, loader_versions)) => {
                        self.cached_quilt_loaders = loader_versions;
                        self.cached_quilt_versions = game_versions;
                    }
                    ManifestKind::Forge(m) => self.cached_forge_versions = m,
                    ManifestKind::NeoForge(m) => self.cached_neoforge_versions = m,
                },
                Err(err) => {
                    spdlog::error!("failed to fetch version manifest: {:?}", err);
                    self.toaster.push(error_toast!(fl!(
                        "inst-creation-toast-manifest",
                        error = format!("{err:#}")
                    )));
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
            InstancePopupMessage::LoaderChange { loader, version } => {
                let loader_version = version.unwrap_or_else(|| {
                    match loader {
                        Loader::Fabric => self.cached_fabric_loaders.first().cloned(),
                        Loader::Quilt => self.cached_quilt_loaders.first().cloned(),
                        Loader::NeoForge => self
                            .cached_neoforge_versions
                            .get(&self.instance_popup.meta.version)
                            .and_then(|v| v.last())
                            .cloned(),
                        Loader::Forge => self
                            .cached_forge_versions
                            .get(&self.instance_popup.meta.version)
                            .and_then(|v| v.first())
                            .cloned(),
                        Loader::Vanilla => None,
                    }
                    .unwrap_or_default()
                });

                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader,
                    loader_version,
                };

                let loader_versions: Vec<&str> = match loader {
                    Loader::Fabric => self
                        .cached_fabric_versions
                        .iter()
                        .map(|s| s.as_str())
                        .collect(),
                    Loader::Quilt => self
                        .cached_quilt_versions
                        .iter()
                        .map(|s| s.as_str())
                        .collect(),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .keys()
                        .map(|s| s.as_str())
                        .collect(),
                    Loader::Forge => self
                        .cached_forge_versions
                        .keys()
                        .map(|s| s.as_str())
                        .collect(),
                    Loader::Vanilla => {
                        self.instance_popup.modloader_state = None;
                        return Task::none();
                    }
                };

                // Introduce a block for this so it... doesn't exit the whole function. First time using this, this is so funny
                let scroll_task: Task<Message> = 'block: {
                    if !loader_versions.contains(&self.instance_popup.meta.version.as_str()) {
                        let Some(vm) = self.cached_vm.as_ref() else {
                            break 'block Task::none();
                        };

                        let loader_ver = &loader_versions;

                        let Some(fallback) = nearest_version(
                            &vm.versions,
                            |v| loader_ver.contains(&v),
                            &self.instance_popup.meta.version,
                        ) else {
                            spdlog::warn!(
                                "failed to find modloader fallback for mc version: {}",
                                self.instance_popup.meta.version
                            );
                            break 'block Task::none();
                        };

                        self.instance_popup.meta.version = fallback.to_owned();
                        if !self.instance_popup.name_changed {
                            self.instance_popup.name = fallback.to_owned();
                        }

                        // Set the Loader's version.
                        let new_loader_version = match loader {
                            Loader::Fabric => self.cached_fabric_loaders.first(),
                            Loader::Quilt => self.cached_quilt_loaders.first(),
                            Loader::Forge => {
                                self.cached_forge_versions.get(fallback).unwrap().first()
                            }
                            Loader::NeoForge => {
                                self.cached_neoforge_versions.get(fallback).unwrap().first()
                            }
                            Loader::Vanilla => unreachable!(),
                        }
                        .unwrap()
                        .to_owned(); // Theoretically, unwrap here should NEVER error as we already know this version exists...

                        self.instance_popup.meta.install = LoaderInstall::Pending {
                            loader,
                            loader_version: new_loader_version,
                        };

                        // put UI into the version type, attempt to scroll the scrollable to the version
                        let Some(found) = vm.versions.iter().find(|v| v.id == fallback) else {
                            break 'block Task::none();
                        };

                        self.instance_popup.ver_type = vec![found.version_type];

                        let Some(index) = vm
                            .versions
                            .iter()
                            .filter(|v| v.version_type == found.version_type)
                            .enumerate()
                            .position(|v| v.1.id == found.id)
                        else {
                            break 'block Task::none();
                        };

                        position::find_position(self.instance_popup.column_id.clone(), index)
                            .map(|a| Message::InstancePopup(InstancePopupMessage::ScrollResults(a)))
                    } else {
                        Task::none()
                    }
                };

                self.instance_popup.modloader_state = Some(combo_box::State::new(match loader {
                    Loader::Fabric => self.cached_fabric_loaders.clone(),
                    Loader::Quilt => self.cached_quilt_loaders.clone(),
                    Loader::Forge => self
                        .cached_forge_versions
                        .get(&self.instance_popup.meta.version)
                        .unwrap_or(&vec![])
                        .iter()
                        .map(|s| s.to_owned())
                        .collect::<Vec<String>>(),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .get(&self.instance_popup.meta.version)
                        .unwrap_or(&vec![])
                        .iter()
                        .map(|s| s.to_owned())
                        .collect::<Vec<String>>(),
                    Loader::Vanilla => unreachable!(),
                }));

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
            InstancePopupMessage::VersionTypeChange { kind, toggle } => {
                if toggle {
                    self.instance_popup.ver_type.push(*kind);
                } else {
                    self.instance_popup.ver_type.retain(|i| i != kind);
                }
            }
            InstancePopupMessage::SearchChange(new) => {
                self.instance_popup.ver_search = new.to_lowercase()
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
                    // Do Nothing
                    return Task::none();
                }
                self.instance_popup.meta.display_name = self.instance_popup.name.clone();

                // Calculate index

                let next_index = self
                    .cached_instances
                    .as_ref()
                    .map(|insts| insts.iter().map(|i| i.metadata.index).max().unwrap_or(-1) + 1)
                    .unwrap_or(0);
                self.instance_popup.meta.index = next_index;

                // Create the instance
                match create_instance(
                    &self.data_path.join("instances"),
                    self.instance_popup.meta.clone(),
                    &normalized_name,
                ) {
                    Ok(CreateResponse::Success) => {
                        self.toaster.push(
                            success_toast!(fl!("inst-creation-toast-success"))
                                .title(fl!("inst-creation-manager")),
                        );

                        self.instance_popup = InstanceCreationPopup::new();
                        let instances_dir = self.data_path.clone().join("instances");

                        return Task::perform(
                            async move {
                                tokio::task::spawn_blocking(move || scan_instances(&instances_dir))
                                    .await
                                    .unwrap()
                            },
                            Message::InstancesScanned,
                        );
                    }
                    Ok(CreateResponse::AlreadyExists) => {
                        self.toaster.push(
                            error_toast!(fl!("inst-creation-err", kind = "taken"))
                                .title(fl!("inst-creation-manager")),
                        );
                    }
                    Err(e) => {
                        spdlog::error!("failed to create instance: {:?}", e);
                        self.toaster.push(
                            error_toast!(fl!(
                                "inst-creation-toast-creation",
                                error = format!("{e:#}")
                            ))
                            .title(fl!("inst-creation-manager")),
                        );
                    }
                }

                self.instance_popup = InstanceCreationPopup::new();
            }
            InstancePopupMessage::Cancel => {
                self.instance_popup = InstanceCreationPopup::new();
            }
        }
        Task::none()
    }
}
