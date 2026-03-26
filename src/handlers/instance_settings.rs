use iced::Task;
use iced_toaster::{error_toast, success_toast};

use crate::{
    App, InstanceConfMsg, Message,
    types::{InstConfPage, JavaMsg, JavaRam},
};

impl App {
    // looooong name
    pub(crate) fn instance_settings_msg_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        match msg {
            InstanceConfMsg::Open(inst) => {
                self.instance_settings_popup.selected_instance = Some(inst);
                self.instance_settings_popup.open = true;
                self.instance_settings_popup.page = InstConfPage::Java;
            }
            InstanceConfMsg::OpenDelete(inst) => {
                self.instance_settings_popup.selected_instance = Some(inst);
                self.instance_settings_popup.open = true;
                self.instance_settings_popup.page = InstConfPage::Delete {
                    input: "".into(),
                    error: false,
                }
            }
            InstanceConfMsg::Java(java_msg) => {
                let Some(inst) = self.instance_settings_popup.selected_instance.as_mut() else {
                    tracing::warn!("tried to send java message while an instance wasn't set");
                    return Task::none();
                };

                match java_msg {
                    JavaMsg::MemChange(value, kind) => {
                        if matches!(kind, JavaRam::Min) {
                            inst.settings.java_settings.min_mb =
                                value.clamp(512, inst.settings.java_settings.max_mb);
                        } else {
                            inst.settings.java_settings.max_mb =
                                value.clamp(inst.settings.java_settings.min_mb, 16384);
                        }
                    }
                    JavaMsg::JavaChange(install) => {
                        inst.settings.java_install = Some(install);
                    }
                    JavaMsg::Term(toggle) => {
                        inst.settings.java_settings.spawn_term = toggle;
                    }
                    JavaMsg::OptimizedDefaults(toggle) => {
                        inst.settings.java_settings.optimized_defaults = toggle;
                    }
                }

                // We're done for now.
            }
            InstanceConfMsg::Page(page) => {
                self.instance_settings_popup.page = page;
            }
            InstanceConfMsg::AddonPage(addon_type) => {
                self.instance_settings_popup.page = InstConfPage::Addons(addon_type);
            }
            InstanceConfMsg::DeleteInput(input) => {
                self.instance_settings_popup.page = InstConfPage::Delete {
                    input,
                    error: false,
                }
            }
            InstanceConfMsg::DeleteConfirm => {
                let input = match &self.instance_settings_popup.page {
                    InstConfPage::Delete { input, .. } => input.clone(),
                    _ => return Task::none(),
                };

                let err = self
                    .instance_settings_popup
                    .selected_instance
                    .as_ref()
                    .is_some_and(|i| i.metadata.display_name != input);

                match err {
                    true => {
                        self.instance_settings_popup.page = InstConfPage::Delete {
                            input: input,
                            error: true,
                        }
                    }
                    false => {
                        let Some(inst) = self.instance_settings_popup.selected_instance.take()
                        else {
                            tracing::warn!("tried to call delete on a non-selected instance");
                            return Task::none();
                        };

                        if let Err(e) = std::fs::remove_dir_all(&inst.path) {
                            tracing::error!("failed to delete instance, error: {e}");
                            self.toaster.push(error_toast!(t!(
                                "instance_settings_menu.delete_fail",
                                error = e
                            )));
                            return Task::none();
                        }

                        self.toaster
                            .push(success_toast!(t!("instance_settings_menu.delete_success")));
                        if let Some(instances) = self.cached_instances.as_mut() {
                            instances.retain(|i| i.path != inst.path);
                        }
                        self.instance_settings_popup.open = false;
                        self.instance_settings_popup.selected_instance = None;
                    }
                }
            }
            InstanceConfMsg::Close => {
                let Some(inst) = &self.instance_settings_popup.selected_instance else {
                    // The edge case of all edge cases
                    tracing::error!("failed to save instance settings, instance not selected");
                    return Task::none();
                };

                if let Err(e) = inst.settings.save(&inst.path) {
                    tracing::error!(?e, "failed to save instance settings");
                    self.toaster.push(error_toast!(format!(
                        "Failed to save instance settings, error: {e}"
                    )));
                }

                // To update the cache...
                if let Some(cached) = self
                    .cached_instances
                    .as_mut()
                    .and_then(|insts| insts.iter_mut().find(|i| i.path == inst.path))
                {
                    *cached = inst.clone();
                }
                // Just close and remove the instance
                self.instance_settings_popup.open = false;
                self.instance_settings_popup.selected_instance = None;
            }
        }
        Task::none()
    }
}
