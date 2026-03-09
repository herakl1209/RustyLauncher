// Instance creation popup handler

use crate::{
    App, InstanceCreationPopup, InstancePopupMessage, Message, instances::create_instance, moyang,
};
use iced::Task;
use iced_toaster::{error_toast, success_toast};

impl App {
    pub(crate) fn instance_handler(&mut self, msg: InstancePopupMessage) -> Task<Message> {
        match msg {
            InstancePopupMessage::Open => {
                self.instance_popup.open = true;
                if self.cached_vm.is_some() {
                    return Task::none();
                }

                Task::perform(
                    async { moyang::fetch_version_manifest().map_err(|e| e.to_string()) },
                    |r| Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(r)),
                )
            }
            InstancePopupMessage::Refresh => {
                // explicit refresh message requested by user

                self.cached_vm = None;

                Task::perform(
                    async { moyang::fetch_version_manifest().map_err(|e| e.to_string()) },
                    |r| Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(r)),
                )
            }
            InstancePopupMessage::VersionChange(ver) => {
                self.instance_popup.meta.version = ver.clone();
                self.instance_popup.name = ver;
                Task::none()
            }
            InstancePopupMessage::ManifestsLoaded(result) => {
                match result {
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
                }
                Task::none()
            }
            InstancePopupMessage::NameChange(name) => {
                self.instance_popup.name = name;

                Task::none()
            }
            InstancePopupMessage::LoaderChange(modloader) => {
                self.instance_popup.meta.loader = modloader;
                Task::none()
            }
            InstancePopupMessage::VersionTypeChange(ver_type) => {
                self.instance_popup.ver_type = ver_type;
                Task::none()
            }
            InstancePopupMessage::Create => {
                // Check errors
                let mut errors: Vec<String> = Vec::new();

                if self.instance_popup.name.trim().is_empty() {
                    errors.push(t!("instance_creation_errors.empty").to_string());
                }

                if self.instance_popup.name.len() > 255 {
                    errors.push(t!("instance_creation_errors.too_long").to_string());
                }

                if self.instance_popup.name.chars().any(|c| {
                    matches!(
                        c,
                        '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'
                    )
                }) {
                    errors.push(t!("instance_creation_errors.invalid_character").to_string());
                }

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
                        errors.push(t!("instance_creation_errors.reserved_name").to_string());
                    };
                }

                self.instance_popup.errors = errors.join("\n");

                if !self.instance_popup.errors.is_empty() {
                    // Do Nothing
                    return Task::none();
                }
                // Create the instance
                match create_instance(
                    &self.data_path.join("instances"),
                    self.instance_popup.meta.clone(),
                    &self.instance_popup.name,
                ) {
                    Ok(_) => {
                        self.toaster.push(
                            success_toast!(t!("instance_creation_toasts.success"))
                                .title(t!("instance_creation_popup.manager")),
                        );
                    }
                    Err(e) => {
                        tracing::error!("Failed to create instance: {e}");
                        self.toaster.push(
                            error_toast!(t!("instance_creation_toasts.create_fail", error = e))
                                .title(t!("instance_creation_popup.manager")),
                        );
                    }
                }

                self.instance_popup = InstanceCreationPopup::new();

                Task::none()
            }
            InstancePopupMessage::Cancel => {
                self.instance_popup = InstanceCreationPopup::new();
                Task::none()
            }
        }
    }
}
