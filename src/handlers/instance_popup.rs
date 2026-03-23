// Instance creation popup handler

use crate::{
    App, InstanceCreationPopup, InstancePopupMessage, Message,
    instances::{CreateResponse, create_instance, scan_instances},
    moyang,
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
                if let Some(ref cache) = self.cached_vm.as_ref() {
                    self.instance_popup.meta.version = cache.latest.release.clone();
                    return Task::none();
                }

                return Task::perform(
                    blocking::unblock(|| {
                        moyang::fetch_version_manifest().map_err(|e| e.to_string())
                    }),
                    |r| Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(r)),
                );
            }
            InstancePopupMessage::Refresh => {
                // explicit refresh message requested by user

                self.cached_vm = None;

                return Task::perform(
                    blocking::unblock(|| {
                        moyang::fetch_version_manifest().map_err(|e| e.to_string())
                    }),
                    |r| Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(r)),
                );
            }
            InstancePopupMessage::VersionChange(ver) => {
                self.instance_popup.meta.version = ver.clone();
            }
            InstancePopupMessage::ManifestsLoaded(result) => match result {
                Ok(m) => {
                    if self.instance_popup.meta.version.is_empty() {
                        self.instance_popup.meta.version = m.latest.release.clone();
                        self.instance_popup.name = m.latest.release.clone();
                    }
                    self.cached_vm = Some(m);
                }
                Err(e) => {
                    tracing::error!("Failed to load version manifest: {e}");
                    self.toaster.push(
                        error_toast!(t!("instance_creation_toasts.manifest_fail", error = e))
                            .title(t!("instance_creation_popup.manager")),
                    );
                }
            },
            InstancePopupMessage::NameChange(name) => {
                self.instance_popup.name = name;
            }
            InstancePopupMessage::LoaderChange(modloader) => {
                self.instance_popup.meta.loader = modloader;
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
                // Create the instance
                match create_instance(
                    &self.data_path.join("instances"),
                    self.instance_popup.meta.clone(),
                    &normalized_name,
                ) {
                    Ok(CreateResponse::Success(path)) => {
                        self.toaster.push(
                            success_toast!(t!("instance_creation_toasts.success"))
                                .title(t!("instance_creation_popup.manager")),
                        );

                        // let version_url = self
                        //     .cached_vm
                        //     .as_ref()
                        //     .and_then(|vm| {
                        //         vm.versions
                        //             .iter()
                        //             .find(|v| v.id == self.instance_popup.meta.version)
                        //     })
                        //     .map(|v| v.url.clone());

                        self.instance_popup = InstanceCreationPopup::new();
                        let instances_dir = self.data_path.clone().join("instances");
                        let scan_task = Task::perform(
                            blocking::unblock(move || scan_instances(&instances_dir)),
                            |i| Message::InstancesScanned(i),
                        );
                        return scan_task;

                        // if let Some(url) = version_url {
                        //     let instance_path = path.join(".minecraft");
                        //     let data_path = self.data_path.clone();

                        //     tasks.push(Task::perform(
                        //         blocking::unblock(move || {
                        //             moyang::build_download_plan(&url, &data_path, &instance_path)
                        //         }),
                        //         |result| match result {
                        //             Ok((plan, _detail)) => {
                        //                 Message::Download(DownloadMessage::Start(plan))
                        //             }
                        //             Err(e) => {
                        //                 tracing::error!("Failed to build download plan: {e:#}");
                        //                 Message::Dummy
                        //             }
                        //         },
                        //     ))
                        // }
                        // return Task::batch(tasks);
                        // REFERENCE CODE
                    }
                    Ok(CreateResponse::AlreadyExists) => {
                        self.toaster.push(
                            error_toast!(t!("instance_creation_toasts.already_exists"))
                                .title(t!("instance_creation_popup.manager")),
                        );
                    }
                    Err(e) => {
                        tracing::error!("Failed to create instance: {e}");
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
