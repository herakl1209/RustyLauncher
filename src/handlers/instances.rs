use crate::{
    App, Message,
    accounts::base::AccountType,
    downloads::DownloadRequest,
    instances::Loader,
    jarva::find_all_javas,
    launch::{launch, launch_stream},
    moyang::VersionDetail,
    types::{DownloadPrep, InstanceMsg, PrepMessage, RunningInstance, TranslationKey},
};
use iced::Task;
use iced_toaster::{error_toast, info_toast};
use native_dialog::{DialogBuilder, MessageLevel};
use sweeten::widget::drag::DragEvent;

impl App {
    pub(crate) fn instance_msg_handler(&mut self, msg: InstanceMsg) -> Task<Message> {
        match msg {
            InstanceMsg::Play => {
                let Some(inst) = self.hovered_instance.take() else {
                    return Task::none();
                };

                if !inst.metadata.is_downloaded {
                    self.hovered_instance = Some(inst.clone());

                    let (task, handle) = Task::abortable(Task::done(Message::PrepMessage(
                        PrepMessage::Start(DownloadRequest::Game(inst)),
                    )));

                    self.download_prep = Some(DownloadPrep {
                        label: TranslationKey::Static("download_prep.version_manifest"),
                        cancel: Some(handle),
                    });

                    return task;
                }

                // check EVERYTHING
                let prefix = inst.metadata.version_prefix();
                let version_folder = self.data_path.join("versions").join(&prefix);
                let detail_path = version_folder.join(format!("{prefix}.json"));

                if inst.metadata.loader != Loader::Vanilla && !detail_path.exists() {
                    let (request, label) = match inst.metadata.loader {
                        Loader::Forge => (
                            DownloadRequest::Forge(inst),
                            TranslationKey::WithName {
                                key: "download_prep.forge_download",
                                var: "Forge".into(),
                            },
                        ),
                        Loader::NeoForge => (
                            DownloadRequest::NeoForge(inst),
                            TranslationKey::WithName {
                                key: "download_prep.forge_download",
                                var: "NeoForge".into(),
                            },
                        ),
                        _ => (
                            DownloadRequest::Game(inst),
                            TranslationKey::Static("download_prep.version_manifest"),
                        ),
                    };

                    let (task, handle) = Task::abortable(Task::done(Message::PrepMessage(
                        PrepMessage::Start(request),
                    )));

                    self.download_prep = Some(DownloadPrep {
                        label,
                        cancel: Some(handle),
                    });
                    return task;
                }

                let needs_authlib = self
                    .account_store
                    .accounts
                    .iter()
                    .any(|a| a.kind == AccountType::Ely);
                let authlib_path = self
                    .data_path
                    .join("libraries")
                    .join("authlib-injector.jar");

                if needs_authlib && !authlib_path.exists() {
                    let (task, handle) = Task::abortable(Task::done(Message::PrepMessage(
                        PrepMessage::Start(DownloadRequest::Injector),
                    )));

                    self.download_prep = Some(DownloadPrep {
                        label: TranslationKey::Static("download_prep.authlib_download"),
                        cancel: Some(handle),
                    });
                    return task;
                }

                let Some(ref active_uuid) = self.account_store.active_account else {
                    self.toaster
                        .push(error_toast!(t!("instance_launch_toasts.no_account")));
                    return Task::none();
                };

                let Some(account) = self
                    .account_store
                    .accounts
                    .iter()
                    .find(|a| a.uuid == *active_uuid)
                else {
                    self.toaster
                        .push(error_toast!("instance_launch_toasts.account_not_found"));
                    return Task::none();
                };

                // let version_folder = self.data_path.join("versions").join(&prefix);
                // let detail_path = version_folder.join(format!("{}.json", prefix));
                let detail: VersionDetail = match std::fs::read_to_string(&detail_path)
                    .map_err(anyhow::Error::from)
                    .and_then(|s| serde_json::from_str(&s).map_err(Into::into))
                {
                    Ok(d) => d,
                    Err(e) => {
                        tracing::error!(?e, "failed to load version detail from file");
                        self.toaster.push(error_toast!(t!(
                            "instance_launch_toasts.no_version_detail",
                            err = format!("{e:#}")
                        )));
                        return Task::none();
                    }
                };

                let detail = if let Some(ref parent) = detail.inherits_from {
                    let base_path = self
                        .data_path
                        .join("versions")
                        .join(parent)
                        .join(format!("{parent}.json"));
                    match std::fs::read_to_string(&base_path)
                        .map_err(anyhow::Error::from)
                        .and_then(|s| serde_json::from_str(&s).map_err(Into::into))
                    {
                        Ok(base) => detail.merge_with_base(base),
                        Err(e) => {
                            tracing::error!(?e, "failed to load base version detail for merge");
                            self.toaster.push(error_toast!(t!(
                                "instance_launch_toasts.no_version_detail",
                                err = format!("{e:#}")
                            )));
                            return Task::none();
                        }
                    }
                } else {
                    detail
                };

                // Since we have version detail, now we can set a Java :)
                let needed = detail
                    .java_version
                    .as_ref()
                    .map(|j| j.major_version)
                    .unwrap_or(8);

                let javas = find_all_javas(); // CALL A REFRESH
                self.cached_javas = Some(javas.clone());

                let java = inst.settings.java_install.as_ref().or_else(|| {
                    self.toaster.push(info_toast!(t!(
                        "instance_launch_toasts.autoselecting_java",
                        major = needed
                    )));
                    javas.iter().find(|j| j.major == needed)
                });

                let Some(java) = java else {
                    self.toaster
                        .push(error_toast!(t!("instance_launch_toasts.no_javas")));
                    return Task::none();
                };

                let task = if inst.settings.java_settings.spawn_term {
                    let (id, open_task) = self.log4r_popup.start(
                        t!("log4r.title", name = &inst.metadata.display_name).into(),
                        inst.path.clone(),
                    );
                    self.log_window_id = Some(id);

                    match launch_stream(&detail, &inst, account, java, &self.data_path) {
                        Ok((child, stream_task)) => {
                            let (real_task, handle) = Task::abortable(stream_task);
                            self.running_instances.insert(
                                inst.path.clone(),
                                RunningInstance::Streaming(child, handle),
                            );
                            Task::batch([open_task, real_task])
                        }
                        Err(e) => {
                            tracing::error!(?e, "failed to launch instance");
                            self.toaster.push(error_toast!(t!(
                                "log4r.minecraft_error",
                                err = format!("{e:#}")
                            )));
                            self.close_log_window()
                        }
                    }
                } else {
                    match launch(&detail, &inst, account, java, &self.data_path) {
                        Ok(child) => {
                            self.running_instances
                                .insert(inst.path.clone(), RunningInstance::Silent(child));
                            Task::none()
                        }
                        Err(e) => {
                            tracing::error!(?e, "failed to launch instance");
                            self.toaster.push(error_toast!(t!(
                                "log4r.minecraft_error",
                                err = format!("{e:#}")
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
                        DialogBuilder::message()
                            .set_title("RustyLauncher")
                            .set_level(MessageLevel::Warning)
                            .set_text(t!("dialogs.instance_kill_confirm"))
                            .confirm()
                            .show()
                    },
                    |r| match r {
                        Ok(resp) => {
                            if resp {
                                Message::InstanceMsg(InstanceMsg::Kill(path))
                            } else {
                                Message::Dummy
                            }
                        }
                        Err(e) => {
                            tracing::debug!(?e, "failed to spawn dialog");
                            Message::Dummy
                        }
                    },
                );
            }
            InstanceMsg::Kill(path) => match self.running_instances.remove(&path) {
                Some(RunningInstance::Silent(mut c)) => {
                    c.kill().ok();
                    return Task::none();
                }
                Some(RunningInstance::Streaming(mut c, h)) => {
                    h.abort();
                    c.start_kill().ok();
                    return self.close_log_window();
                }
                None => return Task::none(),
            },
        }
        Task::none()
    }
}
