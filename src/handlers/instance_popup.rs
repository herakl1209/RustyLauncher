// Instance creation popup handler

use crate::{
    App, InstanceCreationPopup, InstancePopupMessage, Message,
    instances::{CreateResponse, Loader, create_instance, scan_instances},
    loaders::{
        fabric_quilt::{self, FABRIC_VERSION_LIST, QUILT_VERSION_LIST},
        forge, neoforge,
    },
    moyang,
    types::CachedManifest,
    utils::trs,
};
use iced::Task;
use iced_toaster::{error_toast, success_toast};
use slug::slugify;

impl App {
    pub(crate) fn instance_handler(&mut self, msg: InstancePopupMessage) -> Task<Message> {
        match msg {
            InstancePopupMessage::Open => {
                self.instance_popup.open = true;

                let mut tasks = vec![];

                if let Some(cache) = self.cached_vm.as_ref() {
                    self.instance_popup.meta.version = cache.latest.release.clone();
                } else {
                    tasks.push(Task::perform(
                        async {
                            moyang::fetch_version_manifest()
                                .await
                                .map_err(|e| e.to_string())
                        },
                        |r| {
                            Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                                CachedManifest::Mojang(r),
                            ))
                        },
                    ))
                };

                if self.cached_fabric_versions.is_none() {
                    tasks.push(Task::perform(
                        async {
                            fabric_quilt::get_versions(FABRIC_VERSION_LIST)
                                .await
                                .map_err(|e| e.to_string())
                        },
                        |r| {
                            Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                                CachedManifest::Fabric(r),
                            ))
                        },
                    ))
                }

                if self.cached_quilt_versions.is_none() {
                    tasks.push(Task::perform(
                        async {
                            fabric_quilt::get_versions(QUILT_VERSION_LIST)
                                .await
                                .map_err(|e| e.to_string())
                        },
                        |r| {
                            Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                                CachedManifest::Quilt(r),
                            ))
                        },
                    ))
                }

                if self.cached_forge_versions.is_none() {
                    tasks.push(Task::perform(
                        async { forge::get_versions().await.map_err(|e| e.to_string()) },
                        |r| {
                            Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                                CachedManifest::Forge(r),
                            ))
                        },
                    ))
                }

                if self.cached_neoforge_versions.is_none() {
                    tasks.push(Task::perform(
                        async { neoforge::get_versions().await.map_err(|e| e.to_string()) },
                        |r| {
                            Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                                CachedManifest::NeoForge(r),
                            ))
                        },
                    ))
                }

                return Task::batch(tasks);
            }
            InstancePopupMessage::Refresh => {
                // explicit refresh message requested by user

                self.cached_vm = None;
                self.cached_fabric_versions = None;
                self.cached_quilt_versions = None;

                let quilt_task = Task::perform(
                    async {
                        fabric_quilt::get_versions(QUILT_VERSION_LIST)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    |r| {
                        Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                            CachedManifest::Quilt(r),
                        ))
                    },
                );
                let fabric_task = Task::perform(
                    async {
                        fabric_quilt::get_versions(FABRIC_VERSION_LIST)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    |r| {
                        Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                            CachedManifest::Fabric(r),
                        ))
                    },
                );
                let moyang_task = Task::perform(
                    async {
                        moyang::fetch_version_manifest()
                            .await
                            .map_err(|e| e.to_string())
                    },
                    |r| {
                        Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(
                            CachedManifest::Mojang(r),
                        ))
                    },
                );

                return Task::batch(vec![moyang_task, fabric_task, quilt_task]);
            }
            InstancePopupMessage::VersionChange(ver) => {
                self.instance_popup.meta.version = ver.clone();
                if !self.instance_popup.name_changed {
                    self.instance_popup.name = ver.clone();
                }
            }
            InstancePopupMessage::ManifestsLoaded(manifest) => match manifest {
                CachedManifest::Mojang(r) => match r {
                    Ok(m) => {
                        if self.instance_popup.meta.version.is_empty() {
                            self.instance_popup.meta.version = m.latest.release.clone();
                            self.instance_popup.name_changed = false;
                            self.instance_popup.name = m.latest.release.clone();
                        }
                        self.cached_vm = Some(m);
                    }
                    Err(e) => {
                        tracing::error!(?e, "failed to load main mojang version manifest");
                        self.toaster.push(
                            error_toast!(t!("instance_creation_toasts.manifest_fail", error = e))
                                .title(t!("instance_creation_popup.manager")),
                        );
                    }
                },
                CachedManifest::Fabric(r) => match r {
                    Ok(m) => {
                        self.cached_fabric_versions = Some(m);
                    }
                    Err(e) => {
                        tracing::error!(?e, "failed to load fabric version list");
                        self.toaster.push(error_toast!(t!(
                            "instance_creation_toasts.modl_fetch_fail",
                            modloader = "Fabric",
                            err = e
                        )));
                    }
                },
                CachedManifest::Quilt(r) => match r {
                    Ok(m) => {
                        self.cached_quilt_versions = Some(m);
                    }
                    Err(e) => {
                        tracing::error!(?e, "failed to load quilt version list");
                        self.toaster.push(error_toast!(t!(
                            "instance_creation_toasts.modl_fetch_fail",
                            modloader = "Quilt",
                            err = e
                        )));
                    }
                },
                CachedManifest::Forge(r) => match r {
                    Ok(m) => {
                        self.cached_forge_versions = Some(m);
                    }
                    Err(e) => {
                        tracing::error!(?e, "failed to load forge version list");
                        self.toaster.push(error_toast!(t!(
                            "instance_creation_toasts.modl_fetch_fail",
                            modloader = "Forge",
                            err = e
                        )));
                    }
                },
                CachedManifest::NeoForge(r) => match r {
                    Ok(m) => {
                        tracing::debug!(?m, "NEOFORGE VERSIONS LOADED");
                        self.cached_neoforge_versions = Some(m);
                    }
                    Err(e) => {
                        tracing::error!(?e, "failed to load neoforge version list");
                        self.toaster.push(error_toast!(t!(
                            "instance_creation_toasts.modl_fetch_fail",
                            modloader = "NeoForge",
                            err = e
                        )));
                    }
                },
            },
            InstancePopupMessage::NameChange(name) => {
                self.instance_popup.name_changed = true;
                self.instance_popup.name = name;
            }
            InstancePopupMessage::LoaderChange(modloader) => {
                self.instance_popup.meta.loader = modloader;

                let loader_versions: Option<&[fabric_quilt::FabricVersion]> = match modloader {
                    Loader::Fabric => self.cached_fabric_versions.as_deref(),
                    Loader::Quilt => self.cached_quilt_versions.as_deref(),
                    _ => None,
                };

                if let Some(lv) = loader_versions
                    && !lv
                        .iter()
                        .any(|fv| fv.version == self.instance_popup.meta.version)
                {
                    let fallback = lv.iter().find(|v| v.stable).or(lv.first());
                    if let Some(v) = fallback {
                        self.instance_popup.meta.version = v.version.clone();
                        if !self.instance_popup.name_changed {
                            self.instance_popup.name = v.version.clone();
                        }
                    }
                }
            }
            InstancePopupMessage::VersionTypeChange(ver_type) => {
                self.instance_popup.ver_type = ver_type;
            }
            InstancePopupMessage::SearchChange(new) => self.instance_popup.ver_search = new,
            InstancePopupMessage::Create => {
                // Check errors
                let mut errors: Vec<String> = Vec::new();

                if self.instance_popup.meta.version.is_empty() {
                    // What
                    errors.push(trs("instance_creation_errors.no_version"))
                }

                if self.instance_popup.name.trim().is_empty() {
                    errors.push(trs("instance_creation_errors.empty"));
                }

                if self.instance_popup.name.len() > 255 {
                    errors.push(trs("instance_creation_errors.too_long"));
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
                        errors.push(trs("instance_creation_errors.reserved_name"));
                    };
                }

                self.instance_popup.errors = errors.join("\n");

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
                            error_toast!(t!("instance_creation_toasts.creation_fail", error = e))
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
