use crate::{
    App, Message,
    accounts::AccountType,
    download_streamer::DownloadRequest,
    fl,
    handlers::{
        download_prep::{DownloadPrep, PrepMessage},
        instance_settings::{InstanceConfMsg, InstanceDeleteMsg},
        logging::{self, MCLogger},
    },
    instances::{Instance, LoaderInstall},
    io::IoError,
    launch::{LaunchMessage, build_launch_args, launch},
    loaders::forge,
    moyang::{VersionDetail, maven_to_path},
    utils::GenericLoadable,
    widgets::toast::Toast,
};
use iced::{Task, futures::channel::oneshot};
use indexmap::IndexMap;
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use rustc_hash::FxBuildHasher;
use snafu::prelude::*;
use std::{path::Path, sync::Arc};
use sweeten::widget::drag::DragEvent;

fn get_installer_path(libraries_dir: &Path, install: &LoaderInstall) -> Option<std::path::PathBuf> {
    match install {
        LoaderInstall::Forge { version } => Some(libraries_dir.join(maven_to_path(&format!(
            "net.minecraftforge:forge:{}:installer",
            version
        )))),
        LoaderInstall::NeoForge { version } => Some(libraries_dir.join(maven_to_path(&format!(
            "net.neoforged:neoforge:{}:installer",
            version
        )))),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceMsg {
    // when the user presses the play button the play is triggered, and then the play performs an async Task. once that is done, launch is fired with the needed info
    Play,
    Launch {
        id: usize,
        detail: VersionDetail,
    },
    LaunchError(String),
    HoveredInstance(Option<usize>),
    ReorderInstances(DragEvent),
    InstanceFinished(usize),
    OpenSettings,
    OpenDelete,
    KillRequest,
    Kill {
        id: usize,
        dialog_result: MessageDialogResult,
    },
}

#[derive(Debug, Snafu)]
enum LaunchError {
    #[snafu(display("io error: {source}"))]
    IoError { source: std::io::Error },
    #[snafu(display("json parsing error: {source}"))]
    JsonError { source: serde_json::Error },
}

type LaunchResult<T> = Result<T, LaunchError>;
pub type InstanceLoadable = GenericLoadable<IndexMap<usize, Instance, FxBuildHasher>, Arc<IoError>>;

impl App {
    pub(crate) fn instance_msg_handler(&mut self, msg: InstanceMsg) -> Task<Message> {
        match msg {
            InstanceMsg::Play => {
                let Some(id) = self.hovered_instance.take() else {
                    return Task::none();
                };

                let Some(instance) = self.cached_instances.maybe_get().and_then(|c| c.get(&id))
                else {
                    return Task::none();
                };

                let Some(prefix) = instance
                    .metadata
                    .install
                    .version_prefix(&instance.metadata.version)
                else {
                    return self.start_instance_install(instance.clone());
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

                let base_versions_folder = self.data_path.join("versions");
                let vanilla_detail_path = base_versions_folder
                    .join(&instance.metadata.version)
                    .join(format!("{}.json", &instance.metadata.version));
                let modded_detail_path = base_versions_folder
                    .join(&prefix)
                    .join(format!("{prefix}.json"));

                return Task::perform(
                    async move {
                        let vanilla_detail: VersionDetail = serde_json::from_str(
                            &std::fs::read_to_string(&vanilla_detail_path).context(IoSnafu)?,
                        )
                        .context(JsonSnafu)?;

                        let final_detail = if vanilla_detail_path != modded_detail_path {
                            let modded_detail: VersionDetail = serde_json::from_str(
                                &std::fs::read_to_string(&modded_detail_path).context(IoSnafu)?,
                            )
                            .context(JsonSnafu)?;
                            modded_detail.merge_with_base(vanilla_detail)
                        } else {
                            vanilla_detail
                        };

                        Ok((id, final_detail))
                    },
                    |r: LaunchResult<(usize, VersionDetail)>| match r {
                        Ok((id, detail)) => {
                            Message::InstanceMsg(InstanceMsg::Launch { id, detail })
                        }
                        Err(e) => Message::InstanceMsg(InstanceMsg::LaunchError(e.to_string())),
                    },
                );
            }
            InstanceMsg::Launch { id, detail } => {
                let Some(instance) = self.cached_instances.maybe_get().and_then(|c| c.get(&id))
                else {
                    return Task::none();
                };
                let required_java = detail
                    .java_version
                    .as_ref()
                    .map(|java| java.major_version)
                    .unwrap_or(8);

                let Some(javas) = self.cached_javas.as_ref() else {
                    self.toaster
                        .push(Toast::error(fl!("inst-launch-toast-nojvm")));
                    return Task::none();
                };

                let Some(java) = instance.settings.java_install.clone().or_else(|| {
                    self.toaster.push(Toast::info(fl!(
                        "inst-launch-toast-autoselecting",
                        major = required_java
                    )));
                    javas.iter().find(|j| j.major == required_java).cloned()
                }) else {
                    self.toaster
                        .push(Toast::error(fl!("inst-launch-toast-nojvm")));
                    return Task::none();
                };

                if let Some(installer_path) = get_installer_path(
                    &self.data_path.join("libraries"),
                    &instance.metadata.install,
                ) && installer_path.exists()
                {
                    let profile = match forge::read_install_profile(&installer_path) {
                        Ok(p) => p,
                        Err(e) => {
                            spdlog::error!("forging watermelon: {:?}", e);
                            return Task::none();
                        }
                    };
                    if let forge::InstallProfile::Modern(p) = profile {
                        let (task, handle) = Task::abortable(forge::run_processors(
                            p,
                            installer_path,
                            self.data_path.clone(),
                            java.clone(),
                            instance.metadata.version.clone(),
                        ));

                        let loader_name = match &instance.metadata.install {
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
                };

                let Some(account) = self.active_account() else {
                    self.toaster
                        .push(Toast::error(fl!("inst-launch-toast-noselectedacc")));
                    return Task::none();
                };

                let launch_args =
                    match build_launch_args(&detail, account, &instance, &java, &self.data_path) {
                        Ok(a) => a,
                        Err(e) => {
                            spdlog::error!("failed to build launch arguments: {:?}", e);
                            self.toaster.push(Toast::error(fl!(
                                "inst-launch-toast-internalerr",
                                error = e.to_string()
                            )));
                            return Task::none();
                        }
                    };

                let (tx, rx) = oneshot::channel();

                let task = if instance.settings.java_settings.spawn_term {
                    let state = MCLogger::new(id, detail.logging.is_none());
                    let (window_id, open_task) = state.open();

                    let sip = match launch(launch_args, true, rx) {
                        Ok(s) => s,
                        Err(e) => {
                            spdlog::error!("failed to launch instance in logging mode: {:?}", e);
                            self.toaster.push(Toast::error(fl!(
                                "inst-launch-toast-internalerr",
                                error = e.to_string()
                            )));
                            return Task::none();
                        }
                    };

                    self.loggers.insert(window_id, state);

                    open_task.discard().chain(Task::sip(
                        sip,
                        move |m| match m {
                            LaunchMessage::Log(l) => Message::Logging {
                                window: window_id,
                                event: logging::Event::Line(l),
                            },
                        },
                        move |_| Message::InstanceMsg(InstanceMsg::InstanceFinished(id)),
                    ))
                } else {
                    let sip = match launch(launch_args, false, rx) {
                        Ok(s) => s,
                        Err(e) => {
                            spdlog::error!("failed to launch instance in regular mode: {:?}", e);
                            self.toaster.push(Toast::error(fl!(
                                "inst-launch-toast-internalerr",
                                error = e.to_string()
                            )));
                            return Task::none();
                        }
                    };

                    Task::sip(
                        sip,
                        |m| match m {
                            LaunchMessage::Log(_) => unreachable!("logging not enabled"),
                        },
                        move |_| Message::InstanceMsg(InstanceMsg::InstanceFinished(id)),
                    )
                };

                self.running_instances.insert(id, tx);

                self.update_cached_instance(&id, |c| {
                    c.settings.java_install = Some(java.clone());
                    c.settings.save(&c.path)
                });

                return task;
            }
            InstanceMsg::OpenSettings => {
                let Some(id) = self.hovered_instance.take() else {
                    return Task::none();
                };

                // call raw update here directly instead of Task::done; no need to hand back another message to the runtime
                return self.update(Message::InstanceConf(InstanceConfMsg::Open(id)));
            }
            InstanceMsg::OpenDelete => {
                let Some(id) = self.hovered_instance.take() else {
                    return Task::none();
                };

                return self.update(Message::InstanceConf(InstanceConfMsg::Delete(
                    InstanceDeleteMsg::Open(id),
                )));
            }
            InstanceMsg::LaunchError(e) => {
                self.toaster.push(Toast::error(fl!(
                    "inst-launch-toast-internalerr",
                    error = e
                )));
            }
            InstanceMsg::HoveredInstance(inst) => {
                if !self.is_dragging_instances {
                    self.hovered_instance = inst;
                }
            }
            InstanceMsg::ReorderInstances(dragger) => match dragger {
                DragEvent::Picked { .. } => {
                    self.hovered_instance = None;
                    self.is_dragging_instances = true;
                }
                DragEvent::Dropped {
                    index,
                    target_index,
                } => {
                    self.is_dragging_instances = false;
                    if let InstanceLoadable::Loaded(ref mut instances) = self.cached_instances
                        && index < instances.len()
                        && target_index < instances.len()
                    {
                        instances.move_index(index, target_index);

                        for (i, (_, inst)) in instances.iter_mut().enumerate() {
                            inst.metadata.index = i as i32;
                            // instance metadata will be saved on app drop
                        }
                    }
                }
                DragEvent::Canceled { .. } => {
                    self.is_dragging_instances = false;
                }
            },
            InstanceMsg::KillRequest => {
                let Some(id) = self.hovered_instance.take() else {
                    return Task::none();
                };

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
                    move |r| {
                        Message::InstanceMsg(InstanceMsg::Kill {
                            id,
                            dialog_result: r,
                        })
                    },
                );
            }
            InstanceMsg::Kill {
                id,
                dialog_result: MessageDialogResult::Yes,
            } => {
                if let Some(sender) = self.running_instances.remove(&id) {
                    let _ = sender.send(());
                };
            }
            InstanceMsg::Kill { .. } => {
                spdlog::info!("user cancelled instance kill dialog");
            }
            InstanceMsg::InstanceFinished(id) => {
                self.running_instances.remove(&id);

                if let Some((_, logger_state)) = self
                    .loggers
                    .iter_mut()
                    .find(|(_, state)| state.instance_id == id)
                {
                    logger_state.is_alive = false;
                };
            }
        }
        Task::none()
    }

    pub(crate) fn start_instance_install(&mut self, instance: Instance) -> Task<Message> {
        let (request, label) = (DownloadRequest::Game(instance), "manifest");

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
