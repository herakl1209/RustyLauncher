use std::path::PathBuf;

use iced::Task;
use iced_toaster::{error_toast, success_toast};

use crate::{App, Menu, Message, fl, instances::Instance, jarva::JavaMsg, jarva::JavaRam};

#[derive(Debug, Clone)]
pub(crate) enum InstConfPage {
    Java,
    Addons(InstConfAddon), // serves as basically the entire mods, shaderpacks, resourcepacks entry,
    Delete { input: String, error: bool }, // hidden page for the download button
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum InstConfAddon {
    Mods,
    Shaderpacks,
    Resourcepacks,
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceConfMsg {
    Open(Instance),
    OpenDelete(Instance),
    Java(JavaMsg),
    Page(InstConfPage),
    AddonPage(InstConfAddon),
    DeleteInput(String),
    DeleteConfirm,
    Close,
}

#[derive(Default)]
pub(crate) struct DeleteState {
    pub input: String,
    pub error: bool,
}

pub(crate) struct InstanceSettingsMenu {
    pub target: PathBuf,
    pub page: InstConfPage,
    pub delete: DeleteState,
}

impl Default for InstanceSettingsMenu {
    fn default() -> Self {
        Self {
            target: PathBuf::new(),
            page: InstConfPage::Java,
            delete: DeleteState::default(),
        }
    }
}

impl App {
    fn instance_settings_mut(&mut self) {
        // match &mut self.menu {
        //     Menu::InstanceSettings { instance, .. } => instance.as_mut(),
        //     _ => None,
        // }
    }

    pub(crate) fn instance_settings_msg_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        // match msg {
        //     InstanceConfMsg::Open(inst) => {
        //         self.menu = Menu::InstanceSettings {
        //             page: InstConfPage::Java,
        //             instance: Some(inst),
        //         };
        //     }
        //     InstanceConfMsg::OpenDelete(inst) => {
        //         self.menu = Menu::InstanceSettings {
        //             page: InstConfPage::Delete {
        //                 input: String::new(),
        //                 error: false,
        //             },
        //             instance: Some(inst),
        //         };
        //     }
        //     InstanceConfMsg::Java(java_msg) => {
        //         let Some(inst) = self.instance_settings_mut() else {
        //             tracing::warn!("tried to send java message while an instance wasn't set");
        //             return Task::none();
        //         };

        //         match java_msg {
        //             JavaMsg::MemChange(value, kind) => {
        //                 if matches!(kind, JavaRam::Min) {
        //                     inst.settings.java_settings.min_mb =
        //                         value.clamp(512, inst.settings.java_settings.max_mb);
        //                 } else {
        //                     inst.settings.java_settings.max_mb =
        //                         value.clamp(inst.settings.java_settings.min_mb, 16384);
        //                 }
        //             }
        //             JavaMsg::JavaChange(install) => {
        //                 inst.settings.java_install = Some(install);
        //             }
        //             JavaMsg::Term(toggle) => {
        //                 inst.settings.java_settings.spawn_term = toggle;
        //             }
        //             JavaMsg::OptimizedDefaults(toggle) => {
        //                 inst.settings.java_settings.optimized_defaults = toggle;
        //             }
        //         }
        //     }
        //     InstanceConfMsg::Page(page) => {
        //         if let Menu::InstanceSettings { page: p, .. } = &mut self.menu {
        //             *p = page;
        //         }
        //     }
        //     InstanceConfMsg::AddonPage(addon_type) => {
        //         if let Menu::InstanceSettings { page, .. } = &mut self.menu {
        //             *page = InstConfPage::Addons(addon_type);
        //         }
        //     }
        //     InstanceConfMsg::DeleteInput(input) => {
        //         if let Menu::InstanceSettings { page, .. } = &mut self.menu {
        //             *page = InstConfPage::Delete {
        //                 input,
        //                 error: false,
        //             };
        //         }
        //     }
        //     InstanceConfMsg::DeleteConfirm => {
        //         let Menu::InstanceSettings { page, instance } = &mut self.menu else {
        //             return Task::none();
        //         };

        //         let InstConfPage::Delete { input, .. } = page else {
        //             return Task::none();
        //         };

        //         let Some(inst) = instance.as_ref() else {
        //             tracing::warn!("tried to call delete on a non-selected instance");
        //             return Task::none();
        //         };

        //         if inst.metadata.display_name != *input {
        //             *page = InstConfPage::Delete {
        //                 input: input.clone(),
        //                 error: true,
        //             };
        //             return Task::none();
        //         }

        //         let path = inst.path.clone();
        //         if let Err(e) = std::fs::remove_dir_all(&path) {
        //             tracing::error!("failed to delete instance, error: {e}");
        //             self.toaster.push(error_toast!(fl!(
        //                 "inst-delete-fail",
        //                 error = format!("{e:#}")
        //             )));
        //             return Task::none();
        //         }

        //         self.toaster
        //             .push(success_toast!(fl!("inst-delete-success")));

        //         if let Some(instances) = self.cached_instances.as_mut() {
        //             instances.retain(|i| i.path != path);
        //             for (i, inst) in instances.iter_mut().enumerate() {
        //                 inst.metadata.index = i as i32;
        //                 inst.metadata.save(&inst.path).ok();
        //             }
        //         }

        //         self.menu = Menu::Instance;
        //     }
        //     InstanceConfMsg::Close => {
        //         // Save and go back
        //         let Menu::InstanceSettings { instance, .. } = &self.menu else {
        //             return Task::none();
        //         };

        //         let Some(inst) = instance else {
        //             tracing::error!("failed to save instance settings, instance not selected");
        //             return Task::none();
        //         };

        //         if let Err(e) = inst.settings.save(&inst.path) {
        //             tracing::error!(?e, "failed to save instance settings");
        //             self.toaster.push(error_toast!(fl!(
        //                 "inst-settings-savefail",
        //                 error = format!("{e:#}")
        //             )));
        //         }

        //         let path = inst.path.clone();
        //         let inst_clone = inst.clone();
        //         self.update_cached_instance(&path, |c| *c = inst_clone);
        //         self.menu = Menu::Instance;
        //     }
        // }
        Task::none()
    }
}
