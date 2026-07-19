use std::path::PathBuf;

use crate::{
    App,
    Message,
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
    // launch::{launch, llaunch},
    launch::{LaunchMessage, build_launch_args, launch},
    loaders::forge,
    moyang::{VersionDetail, maven_to_path},
    utils::GenericLoadable,
};
use iced::{Task, futures::channel::oneshot};
use iced_toaster::{error_toast, info_toast};
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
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
        instance: Instance,
        detail: VersionDetail,
    },
    LaunchError(String),
    HoveredInstance(Option<Instance>),
    ReorderInstances(DragEvent),
    InstanceFinished(PathBuf),
    OpenSettings,
    OpenDelete,
    KillRequest,
    Kill {
        path: PathBuf,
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
pub type InstanceLoadable = GenericLoadable<Vec<Instance>, Arc<IoError>>;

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

                let base_versions_folder = self.data_path.join("versions");
                let vanilla_detail_path = base_versions_folder
                    .join(&inst.metadata.version)
                    .join(format!("{}.json", &inst.metadata.version));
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

                        Ok((inst, final_detail))
                    },
                    |r: LaunchResult<(Instance, VersionDetail)>| match r {
                        Ok((instance, detail)) => {
                            Message::InstanceMsg(InstanceMsg::Launch { instance, detail })
                        }
                        Err(e) => Message::InstanceMsg(InstanceMsg::LaunchError(e.to_string())),
                    },
                );
            }
            InstanceMsg::Launch { instance, detail } => {
                let required_java = detail
                    .java_version
                    .as_ref()
                    .map(|java| java.major_version)
                    .unwrap_or(8);

                let Some(javas) = self.cached_javas.as_ref() else {
                    self.toaster
                        .push(error_toast!(fl!("inst-launch-toast-nojvm")));
                    return Task::none();
                };

                let Some(java) = instance.settings.java_install.clone().or_else(|| {
                    self.toaster.push(info_toast!(fl!(
                        "inst-launch-toast-autoselecting",
                        major = required_java
                    )));
                    javas.iter().find(|j| j.major == required_java).cloned()
                }) else {
                    self.toaster
                        .push(error_toast!(fl!("inst-launch-toast-nojvm")));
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
                        .push(error_toast!(fl!("inst-launch-toast-noselectedacc")));
                    return Task::none();
                };

                let launch_args =
                    match build_launch_args(&detail, account, &instance, &java, &self.data_path) {
                        Ok(a) => a,
                        Err(e) => {
                            spdlog::error!("failed to build launch arguments: {:?}", e);
                            self.toaster.push(error_toast!(fl!(
                                "inst-launch-toast-internalerr",
                                error = e.to_string()
                            )));
                            return Task::none();
                        }
                    };

                let (tx, rx) = oneshot::channel();

                let path = instance.path.clone();

                let task = if instance.settings.java_settings.spawn_term {
                    let state = MCLogger::new(instance.path.clone(), detail.logging.is_none());
                    let (id, open_task) = state.open();

                    let sip = match launch(launch_args, true, rx) {
                        Ok(s) => s,
                        Err(e) => {
                            spdlog::error!("failed to launch instance in logging mode: {:?}", e);
                            self.toaster.push(error_toast!(fl!(
                                "inst-launch-toast-internalerr",
                                error = e.to_string()
                            )));
                            return Task::none();
                        }
                    };

                    self.loggers.insert(id, state);

                    open_task.discard().chain(Task::sip(
                        sip,
                        move |m| match m {
                            LaunchMessage::Log(l) => Message::Logging {
                                window: id,
                                event: logging::Event::Line(l),
                            },
                        },
                        move |_| Message::InstanceMsg(InstanceMsg::InstanceFinished(path)),
                    ))
                } else {
                    let sip = match launch(launch_args, false, rx) {
                        Ok(s) => s,
                        Err(e) => {
                            spdlog::error!("failed to launch instance in regular mode: {:?}", e);
                            self.toaster.push(error_toast!(fl!(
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
                        move |_| Message::InstanceMsg(InstanceMsg::InstanceFinished(path)),
                    )
                };

                self.running_instances.insert(instance.path.clone(), tx);

                self.update_cached_instance(&instance.path, |c| {
                    c.settings.java_install = Some(java.clone());
                    c.settings.save(&c.path)
                });

                return task;
            }
            InstanceMsg::OpenSettings => {
                let Some(inst) = self.hovered_instance.take() else {
                    return Task::none();
                };

                // call raw update here directly instead of Task::done; no need to hand back another message to the runtime
                return self.update(Message::InstanceConf(InstanceConfMsg::Open(inst.path)));
            }
            InstanceMsg::OpenDelete => {
                let Some(inst) = self.hovered_instance.take() else {
                    return Task::none();
                };

                return self.update(Message::InstanceConf(InstanceConfMsg::Delete(
                    InstanceDeleteMsg::Open(inst.path),
                )));
            }
            InstanceMsg::LaunchError(e) => {
                self.toaster.push(error_toast!(fl!(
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
                        let item = instances.remove(index);
                        instances.insert(target_index, item);

                        for (i, inst) in instances.iter_mut().enumerate() {
                            inst.metadata.index = i as i32;
                            inst.metadata.save(&inst.path).ok();
                        }
                    }
                }
                DragEvent::Canceled { .. } => {
                    self.is_dragging_instances = false;
                }
            },
            InstanceMsg::KillRequest => {
                let Some(inst) = self.hovered_instance.as_ref() else {
                    return Task::none();
                };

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
                    |r| {
                        Message::InstanceMsg(InstanceMsg::Kill {
                            path,
                            dialog_result: r,
                        })
                    },
                );
            }
            InstanceMsg::Kill {
                path,
                dialog_result: MessageDialogResult::Yes,
            } => {
                if let Some(sender) = self.running_instances.remove(&path) {
                    let _ = sender.send(());
                };
            }
            InstanceMsg::Kill { .. } => {
                spdlog::info!("user cancelled instance kill dialog");
            }
            InstanceMsg::InstanceFinished(path) => {
                self.running_instances.remove(&path);

                if let Some((_, logger_state)) = self
                    .loggers
                    .iter_mut()
                    .find(|(_, state)| state.path == path)
                {
                    logger_state.is_alive = false;
                };
            }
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
