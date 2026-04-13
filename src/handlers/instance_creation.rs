// Instance creation popup handler

use std::collections::{HashMap, HashSet};

use crate::{
    App, InstanceCreationPopup, InstancePopupMessage, Message,
    instances::{CreateResponse, Loader, LoaderInstall, create_instance, scan_instances},
    loaders::{fabric_quilt, forge, neoforge},
    moyang,
    types::ManifestKind,
};
use iced::Task;
use iced_toaster::{error_toast, success_toast};
use slug::slugify;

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

impl App {
    pub(crate) fn instance_handler(&mut self, msg: InstancePopupMessage) -> Task<Message> {
        match msg {
            InstancePopupMessage::Open => {
                self.instance_popup.open = true;

                if let Some(cache) = self.cached_vm.as_ref() {
                    self.instance_popup.meta.version = cache.latest.release.clone();
                }

                let mut tasks = vec![];

                if self.cached_vm.is_none() {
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
                if !self.instance_popup.name_changed {
                    self.instance_popup.name = ver.clone();
                }
            }
            InstancePopupMessage::ManifestsLoaded(manifest) => match manifest {
                Ok(kind) => match kind {
                    ManifestKind::Mojang(m) => {
                        if self.instance_popup.meta.version.is_empty() {
                            self.instance_popup.meta.version = m.latest.release.clone();
                            self.instance_popup.name_changed = false;
                            self.instance_popup.name = m.latest.release.clone();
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
                    tracing::error!(?err, "failed to fetch manifest");
                    self.toaster.push(error_toast!(t!(
                        "instance_creation_toasts.manifest_fail",
                        error = format!("{err:#}")
                    )));
                }
            },
            InstancePopupMessage::NameChange(name) => {
                self.instance_popup.name_changed = true;
                self.instance_popup.name = name;
            }
            InstancePopupMessage::LoaderChange { loader, version } => {
                self.instance_popup.meta.install = LoaderInstall::Pending {
                    loader,
                    loader_version: version,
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
                    Loader::Vanilla => return Task::none(),
                };

                if !loader_versions.contains(&self.instance_popup.meta.version.as_str()) {
                    if let Some(&fallback) = loader_versions.first() {
                        tracing::debug!(?fallback, "hello bob. это я данила. i need help");
                        self.instance_popup.meta.version = fallback.to_owned();
                        if !self.instance_popup.name_changed {
                            self.instance_popup.name = fallback.to_owned();
                        }
                    }
                }
            }
            InstancePopupMessage::VersionTypeChange(ver_type) => {
                self.instance_popup.ver_type = ver_type;
            }
            InstancePopupMessage::SearchChange(new) => {
                self.instance_popup.ver_search = new.to_lowercase()
            }
            InstancePopupMessage::Create => {
                // Check errors
                self.instance_popup.errors.clear();

                if self.instance_popup.meta.version.is_empty() {
                    // What
                    self.instance_popup
                        .errors
                        .push("instance_creation_errors.no_version");
                }

                if self.instance_popup.name.trim().is_empty() {
                    self.instance_popup
                        .errors
                        .push("instance_creation_errors.empty");
                }

                if self.instance_popup.name.len() > 255 {
                    self.instance_popup
                        .errors
                        .push("instance_creation_errors.too_long");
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
                        self.instance_popup
                            .errors
                            .push("instance_creation_errors.reserved_name");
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
                            success_toast!(t!("instance_creation_toasts.success"))
                                .title(t!("instance_creation_popup.manager")),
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
                            error_toast!(t!("instance_creation_toasts.already_exists"))
                                .title(t!("instance_creation_popup.manager")),
                        );
                    }
                    Err(e) => {
                        tracing::error!(?e, "failed to create instance");
                        self.toaster.push(
                            error_toast!(t!(
                                "instance_creation_toasts.creation_fail",
                                error = format!("{e:#}")
                            ))
                            .title(t!("instance_creation_popup.manager")),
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
