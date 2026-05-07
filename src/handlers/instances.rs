use std::path::PathBuf;

use crate::{
    App, Message,
    accounts::base::AccountType,
    download_streamer::DownloadRequest,
    fl,
    handlers::{
        download_prep::{DownloadPrep, PrepMessage},
        logging::{self, MCLogger},
    },
    instances::{Instance, LoaderInstall},
    launch::{launch, llaunch},
    loaders::forge,
    moyang::{VersionDetail, maven_to_path},
};
use iced::Task;
use iced_toaster::{error_toast, info_toast};
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use sweeten::widget::drag::DragEvent;

fn get_installer_path(install: &LoaderInstall, mc_version: &str) -> Option<std::path::PathBuf> {
    match install {
        LoaderInstall::Forge { version } => {
            Some(std::env::temp_dir().join(format!("forge-{}-{}.jar", mc_version, version)))
        }
        LoaderInstall::NeoForge { version } => {
            Some(std::env::temp_dir().join(format!("neoforge-{}.jar", version)))
        }
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceMsg {
    Play,
    HoveredInstance(Option<Instance>),
    ReorderInstances(DragEvent),
    KillRequest,
    Kill(PathBuf),
}

pub(crate) enum RunningInstance {
    Silent(tokio::process::Child),
    Streaming {
        child: tokio::process::Child,
        handle: iced::task::Handle,
    },
}

impl App {
    pub(crate) fn instance_msg_handler(&mut self, msg: InstanceMsg) -> Task<Message> {
        match msg {
            InstanceMsg::Play => {
                let Some(inst) = self.hovered_instance.take() else {
                    return Task::none();
                };

                let Some(prefix) = inst.metadata.install.version_prefix(&inst.metadata.version)
                else {
                    self.hovered_instance = Some(inst.clone());
                    return self.start_instance_install(&inst);
                };

                let needs_authlib = self
                    .account_store
                    .accounts
                    .iter()
                    .any(|a| a.kind == AccountType::Ely);
                let authlib_path = self
                    .data_path
                    .join("libraries")
                    .join(maven_to_path("moe.yushi:authlibinjector:0.0.0"));

                if needs_authlib && !authlib_path.exists() {
                    let (task, handle) = Task::abortable(Task::done(Message::PrepMessage(
                        PrepMessage::Start(DownloadRequest::Injector),
                    )));

                    self.download_prep = Some(DownloadPrep {
                        label: "skin",
                        name: "",
                        cancel: Some(handle),
                    });
                    return task;
                }

                let Some(ref active_uuid) = self.account_store.active_account else {
                    self.toaster
                        .push(error_toast!(fl!("inst-launch-toast-noacc")));
                    return Task::none();
                };

                let Some(account) = self
                    .account_store
                    .accounts
                    .iter()
                    .find(|a| a.uuid == *active_uuid)
                else {
                    self.toaster
                        .push(error_toast!(fl!("inst-launch-toast-noselectedacc")));
                    return Task::none();
                };

                // if account.kind == AccountType::Msa {
                //     // attempt something
                //     let refresh_task = self.attempt_msa_acc_refresh(&account);
                // }

                let base_versions_folder = self.data_path.join("versions");
                let vanilla_detail_path = base_versions_folder
                    .join(&inst.metadata.version)
                    .join(format!("{}.json", &inst.metadata.version));
                let modded_detail_path = base_versions_folder
                    .join(&prefix)
                    .join(format!("{prefix}.json"));

                let vanilla_detail: VersionDetail =
                    match std::fs::read_to_string(&vanilla_detail_path)
                        .map_err(anyhow::Error::from)
                        .and_then(|s| serde_json::from_str(&s).map_err(Into::into))
                    {
                        Ok(d) => d,
                        Err(e) => {
                            tracing::error!(?e, "failed to load vanilla version detail");
                            self.toaster.push(error_toast!(fl!(
                                "inst-launch-toast-nover",
                                error = format!("{e:#}")
                            )));
                            return Task::none();
                        }
                    };

                let final_detail = if vanilla_detail_path != modded_detail_path {
                    let modded_detail: VersionDetail =
                        match std::fs::read_to_string(&modded_detail_path)
                            .map_err(anyhow::Error::from)
                            .and_then(|s| serde_json::from_str(&s).map_err(Into::into))
                        {
                            Ok(d) => d,
                            Err(e) => {
                                tracing::error!(?e, "failed to load modded version detail");
                                self.toaster.push(error_toast!(fl!(
                                    "inst-launch-toast-nover",
                                    error = format!("{e:#}")
                                )));
                                return Task::none();
                            }
                        };
                    modded_detail.merge_with_base(vanilla_detail)
                } else {
                    vanilla_detail
                };

                // Since we have version detail, now we can set a Java :)
                let needed = final_detail
                    .java_version
                    .as_ref()
                    .map(|j| j.major_version)
                    .unwrap_or(8);

                let Some(javas) = self.cached_javas.as_ref() else {
                    self.toaster
                        .push(error_toast!(fl!("inst-launch-toast-nojvm")));
                    return Task::none();
                };

                let java = inst.settings.java_install.clone().or_else(|| {
                    self.toaster.push(info_toast!(fl!(
                        "inst-launch-toast-autoselecting",
                        major = needed
                    )));
                    javas.iter().find(|j| j.major == needed).cloned()
                });

                let Some(java) = java else {
                    self.toaster
                        .push(error_toast!(fl!("inst-launch-toast-nojvm")));
                    return Task::none();
                };

                if let Some(installer_path) =
                    get_installer_path(&inst.metadata.install, &inst.metadata.version)
                {
                    if installer_path.exists() {
                        let profile = match forge::read_install_profile(&installer_path) {
                            Ok(p) => p,
                            Err(e) => {
                                tracing::error!(?e, "Watermelon");
                                return Task::none();
                            }
                        };
                        if let forge::InstallProfile::Modern(p) = profile {
                            let (task, handle) = Task::abortable(forge::run_processors(
                                p,
                                installer_path,
                                self.data_path.clone(),
                                java.clone(),
                                inst.metadata.version.clone(),
                            ));

                            let loader_name = match &inst.metadata.install {
                                LoaderInstall::Forge { .. } => "Forge",
                                LoaderInstall::NeoForge { .. } => "NeoForge",
                                _ => unreachable!(),
                            };

                            self.forge_popup.cancel = Some(handle);
                            self.forge_popup.title = loader_name.to_string();
                            self.forge_popup.open = true;

                            return task;
                        }
                        std::fs::remove_file(&installer_path).ok();
                    }
                };

                let task = if inst.settings.java_settings.spawn_term {
                    let mut state = MCLogger::new(
                        inst.path.clone(),
                        inst.settings.java_settings.term_limit,
                        final_detail.logging.is_none(),
                    );
                    let (id, open_task) = state.start();

                    match llaunch(&final_detail, &inst, account, &java, &self.data_path, id) {
                        Ok((child, stream_task)) => {
                            let (real_task, handle) = Task::abortable(stream_task);
                            self.running_instances.insert(
                                inst.path.clone(),
                                RunningInstance::Streaming { child, handle },
                            );

                            self.loggers.insert(id, state);
                            Task::batch([real_task, open_task.discard()])
                        }
                        Err(e) => {
                            tracing::error!(?e, "failed to launch instance");
                            self.toaster.push(error_toast!(fl!(
                                "inst-launch-toast-internalerr",
                                error = format!("{e:#}")
                            )));
                            state.update(logging::Event::Close, &id).discard()
                        }
                    }
                } else {
                    match launch(&final_detail, &inst, account, &java, &self.data_path) {
                        Ok(child) => {
                            self.running_instances
                                .insert(inst.path.clone(), RunningInstance::Silent(child));
                            Task::none()
                        }
                        Err(e) => {
                            tracing::error!(?e, "failed to launch instance");
                            self.toaster.push(error_toast!(fl!(
                                "inst-launch-toast-internalerr",
                                error = format!("{e:#}")
                            )));
                            Task::none()
                        }
                    }
                };

                self.update_cached_instance(&inst.path, |c| {
                    c.settings.java_install = Some(java.clone());

                    match c.settings.save(&c.path) {
                        Ok(_) => {}
                        Err(e) => {
                            tracing::warn!(?e, "failed to save cached instance settings");
                        }
                    }
                });
                self.hovered_instance = Some(inst);

                return task;
            }
            InstanceMsg::HoveredInstance(inst) => self.hovered_instance = inst,
            InstanceMsg::ReorderInstances(dragger) => match dragger {
                DragEvent::Picked { .. } => {}
                DragEvent::Dropped {
                    index,
                    target_index,
                } => {
                    if let Some(instances) = self.cached_instances.as_mut()
                        && index < instances.len()
                        && target_index < instances.len()
                    {
                        let item = instances.remove(index);
                        instances.insert(target_index, item);

                        for (i, inst) in instances.iter_mut().enumerate() {
                            inst.metadata.index = i as i32;
                            inst.metadata.save(&inst.path).ok();
                        }
                    }
                }
                DragEvent::Canceled { .. } => {}
            },
            InstanceMsg::KillRequest => {
                let Some(inst) = self.hovered_instance.as_ref() else {
                    return Task::none();
                };

                // windows fix: we have to move native_dialog to another thread because... windows
                let path = inst.path.clone();

                return Task::perform(
                    async {
                        AsyncMessageDialog::new()
                            .set_title("RustyLauncher")
                            .set_level(MessageLevel::Warning)
                            .set_description(fl!("dialogs-inst-kill-confirm"))
                            .set_buttons(MessageButtons::YesNo)
                            .show()
                            .await
                    },
                    |r| match r {
                        MessageDialogResult::Yes => Message::InstanceMsg(InstanceMsg::Kill(path)),
                        _ => Message::Dummy,
                    },
                );
            }
            InstanceMsg::Kill(path) => match self.running_instances.remove(&path) {
                Some(RunningInstance::Silent(mut child)) => {
                    child.start_kill().ok();
                }
                Some(RunningInstance::Streaming { mut child, handle }) => {
                    handle.abort();
                    child.start_kill().ok();
                }
                None => {}
            },
        }
        Task::none()
    }

    pub(crate) fn start_instance_install(&mut self, inst: &Instance) -> Task<Message> {
        let (request, label) = (DownloadRequest::Game(inst.clone()), "manifest");

        let (task, handle) = Task::abortable(Task::done(Message::PrepMessage(PrepMessage::Start(
            request,
        ))));
        self.download_prep = Some(DownloadPrep {
            label,
            name: "",
            cancel: Some(handle),
        });

        task
    }
}
