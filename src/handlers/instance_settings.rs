use iced::Task;
use iced_toaster::{error_toast, success_toast};

use crate::{
    App, InstanceConfMsg, Message,
    types::{InstConfPage, JavaMsg, JavaRam, Menu},
};

impl App {
    fn instance_settings_mut(&mut self) -> Option<&mut crate::instances::Instance> {
        match &mut self.menu {
            Menu::InstanceSettingsMenu { instance, .. } => instance.as_mut(),
            _ => None,
        }
    }

    pub(crate) fn instance_settings_msg_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        match msg {
            InstanceConfMsg::Open(inst) => {
                self.menu = Menu::InstanceSettingsMenu {
                    page: InstConfPage::Java,
                    instance: Some(inst),
                };
            }
            InstanceConfMsg::OpenDelete(inst) => {
                self.menu = Menu::InstanceSettingsMenu {
                    page: InstConfPage::Delete {
                        input: String::new(),
                        error: false,
                    },
                    instance: Some(inst),
                };
            }
            InstanceConfMsg::Java(java_msg) => {
                let Some(inst) = self.instance_settings_mut() else {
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
            }
            InstanceConfMsg::Page(page) => {
                if let Menu::InstanceSettingsMenu { page: p, .. } = &mut self.menu {
                    *p = page;
                }
            }
            InstanceConfMsg::AddonPage(addon_type) => {
                if let Menu::InstanceSettingsMenu { page, .. } = &mut self.menu {
                    *page = InstConfPage::Addons(addon_type);
                }
            }
            InstanceConfMsg::DeleteInput(input) => {
                if let Menu::InstanceSettingsMenu { page, .. } = &mut self.menu {
                    *page = InstConfPage::Delete {
                        input,
                        error: false,
                    };
                }
            }
            InstanceConfMsg::DeleteConfirm => {
                let Menu::InstanceSettingsMenu { page, instance } = &mut self.menu else {
                    return Task::none();
                };

                let InstConfPage::Delete { input, .. } = page else {
                    return Task::none();
                };

                let Some(inst) = instance.as_ref() else {
                    tracing::warn!("tried to call delete on a non-selected instance");
                    return Task::none();
                };

                if inst.metadata.display_name != *input {
                    *page = InstConfPage::Delete {
                        input: input.clone(),
                        error: true,
                    };
                    return Task::none();
                }

                let path = inst.path.clone();
                if let Err(e) = std::fs::remove_dir_all(&path) {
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
                    instances.retain(|i| i.path != path);
                    for (i, inst) in instances.iter_mut().enumerate() {
                        inst.metadata.index = i as i32;
                        inst.metadata.save(&inst.path).ok();
                    }
                }

                self.menu = Menu::InstanceMenu;
            }
            InstanceConfMsg::Close => {
                // Save and go back
                let Menu::InstanceSettingsMenu { instance, .. } = &self.menu else {
                    return Task::none();
                };

                let Some(inst) = instance else {
                    tracing::error!("failed to save instance settings, instance not selected");
                    return Task::none();
                };

                if let Err(e) = inst.settings.save(&inst.path) {
                    tracing::error!(?e, "failed to save instance settings");
                    self.toaster.push(error_toast!(t!(
                        "instance_settings_menu.fail_to_save",
                        err = e
                    )));
                }

                let path = inst.path.clone();
                let inst_clone = inst.clone();
                self.update_cached_instance(&path, |c| *c = inst_clone);
                self.menu = Menu::InstanceMenu;
            }
        }
        Task::none()
    }
}
