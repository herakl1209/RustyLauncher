use iced::{Task, window};
use iced_toaster::error_toast;

use crate::{
    App, Message,
    accounts::base::AccountType,
    downloads::{DownloadPlan, DownloadRequest},
    instances::Loader,
    loaders::{authlib_injector, fabric_quilt},
    moyang::{self},
    types::{DownloadMessage, PrepMessage},
    utils::trs,
};
use anyhow::Context;

impl App {
    pub(crate) fn prep_message_handler(&mut self, msg: PrepMessage) -> Task<Message> {
        match msg {
            PrepMessage::Start(request) => {
                self.download_prep = Some(trs("download_prep.version_manifest"));

                let data_path = self.data_path.clone();
                let cached_vm = self.cached_vm.clone();
                let request_clone = request.clone();

                let available_majors: Vec<u32> = self
                    .cached_javas
                    .as_ref()
                    .map(|j| j.iter().map(|j| j.major).collect())
                    .unwrap_or_default();

                let needs_authlib = self
                    .account_store
                    .accounts
                    .iter()
                    .any(|a| a.kind == AccountType::Ely);

                let (task, handle) = Task::abortable(Task::perform(
                    async move {
                        match &request_clone {
                            DownloadRequest::Game(inst) => {
                                let vm = match cached_vm {
                                    Some(vm) => vm,
                                    None => moyang::fetch_version_manifest().await?,
                                };
                                let url = vm
                                    .versions
                                    .iter()
                                    .find(|v| v.id == inst.metadata.version)
                                    .map(|v| v.url.clone())
                                    .context("Version not found in version manifest")?;

                                let game_dir = inst.path.join(".minecraft");
                                let (mut plan, mut detail) = moyang::build_download_plan(
                                    &url,
                                    &data_path,
                                    &game_dir,
                                    available_majors,
                                )
                                .await?;

                                match inst.metadata.loader {
                                    Loader::Vanilla => {}
                                    Loader::Fabric => {
                                        let fabric_entry = fabric_quilt::fetch_latest_stable(
                                            &inst.metadata.version,
                                            fabric_quilt::FABRIC_META,
                                        )
                                        .await?;
                                        let fabric_batch = fabric_quilt::apply_loader(
                                            &fabric_entry,
                                            &mut detail,
                                            &data_path,
                                            fabric_quilt::FABRIC_MAVEN,
                                        );
                                        plan.batches.insert(0, fabric_batch);
                                    }
                                    Loader::Quilt => {
                                        let quilt_entry = fabric_quilt::fetch_latest_stable(
                                            &inst.metadata.version,
                                            fabric_quilt::QUILT_META,
                                        )
                                        .await?;
                                        let quilt_batch = fabric_quilt::apply_loader(
                                            &quilt_entry,
                                            &mut detail,
                                            &data_path,
                                            fabric_quilt::QUILT_MAVEN,
                                        );
                                        plan.batches.insert(0, quilt_batch);
                                    }
                                    Loader::Forge => todo!(),
                                    Loader::NeoForge => todo!(),
                                }

                                if needs_authlib {
                                    // authlib injector
                                    let authlib_batch =
                                        authlib_injector::get_batch(&data_path).await?;
                                    plan.batches.push(authlib_batch);
                                }

                                // cache version detail
                                let json = serde_json::to_string_pretty(&detail)?;
                                std::fs::write(inst.path.join("version_detail.json"), &json)?;

                                Ok(plan)
                            }
                            DownloadRequest::Injector => {
                                let authlib_batch = authlib_injector::get_batch(&data_path).await?;
                                Ok(DownloadPlan {
                                    batches: vec![authlib_batch],
                                })
                            }
                        }
                    },
                    move |result: anyhow::Result<DownloadPlan>| match result {
                        Ok(plan) => Message::PrepMessage(PrepMessage::Ready { plan, request }),
                        Err(e) => Message::PrepMessage(PrepMessage::Failed(e.to_string())),
                    },
                ));
                self.download_prep_handle = Some(handle);
                return task;
            }
            PrepMessage::Ready { plan, request } => {
                self.download_prep = None;
                return Task::done(Message::Download(DownloadMessage::Start { plan, request }));
            }
            PrepMessage::Failed(e) => {
                self.download_prep = None;
                tracing::error!(?e, "failed to prep version install");
                self.toaster
                    .push(error_toast!(t!("download_prep.failed", err = e)));

                return window::oldest().then(|id| {
                    if let Some(id) = id {
                        window::request_user_attention(id, Some(window::UserAttention::Critical))
                    } else {
                        Task::none()
                    }
                });
            }
            PrepMessage::Cancel => {
                let Some(handle) = self.download_prep_handle.take() else {
                    tracing::warn!("tried to cancel download preparation when there was no handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    tracing::warn!(
                        "tried to cancel download preparation when it was already aborted"
                    );
                    self.download_prep = None;
                    return Task::none();
                }

                handle.abort();
                self.download_prep = None;
            }
        }
        Task::none()
    }
}
