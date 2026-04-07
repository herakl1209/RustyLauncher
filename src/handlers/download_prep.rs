use iced::{Task, window};
use iced_toaster::error_toast;

use crate::{
    App, Message,
    accounts::base::AccountType,
    downloads::{DownloadPlan, DownloadRequest},
    instances::Loader,
    loaders::{
        authlib_injector, fabric_quilt, forge,
        neoforge::{self},
    },
    moyang::{self},
    types::{DownloadMessage, PrepMessage},
};
use anyhow::Context;

impl App {
    pub(crate) fn prep_message_handler(&mut self, msg: PrepMessage) -> Task<Message> {
        match msg {
            PrepMessage::Start(request) => {
                // this is now handled outside of the downloadprep
                // self.download_prep = Some(DownloadPrep {
                //     label: TranslationKey::Static(""),
                //     cancel: None,
                // });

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
                                    .find(|v| &v.id == &inst.metadata.version)
                                    .map(|v| v.url.clone())
                                    .context("Version not found in version manifest")?;

                                let (mut plan, mut detail) = moyang::build_download_plan(
                                    &url,
                                    &data_path,
                                    &inst.metadata.version,
                                    available_majors,
                                )
                                .await?;

                                let mut loader_version = None;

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

                                        loader_version = Some(fabric_entry.loader.version);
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
                                        loader_version = Some(quilt_entry.loader.version);
                                    }
                                    Loader::Forge | Loader::NeoForge => {}
                                }

                                if needs_authlib {
                                    // authlib injector
                                    let authlib_batch =
                                        authlib_injector::get_batch(&data_path).await?;
                                    plan.batches.push(authlib_batch);
                                }

                                // cache version detail here because we mutate it
                                let version_folder =
                                    &data_path.join("versions").join(&inst.metadata.version);
                                std::fs::create_dir_all(version_folder)?;

                                let json = serde_json::to_string_pretty(&detail)?;
                                std::fs::write(
                                    version_folder.join(format!("{}.json", inst.metadata.version)),
                                    &json,
                                )?;

                                Ok(plan)
                            }
                            DownloadRequest::Injector => {
                                let authlib_batch = authlib_injector::get_batch(&data_path).await?;
                                Ok(DownloadPlan {
                                    batches: vec![authlib_batch],
                                })
                            }
                            DownloadRequest::Forge(inst) => {
                                let forge_latest =
                                    forge::fetch_latest_stable(&inst.metadata.version).await?;

                                Ok(DownloadPlan {
                                    batches: vec![forge_latest],
                                })
                            }
                            DownloadRequest::NeoForge(inst) => {
                                let neoforge_latest =
                                    neoforge::fetch_latest_stable(&inst.metadata.version).await?;

                                Ok(DownloadPlan {
                                    batches: vec![neoforge_latest],
                                })
                            }
                        }
                    },
                    move |result: anyhow::Result<DownloadPlan>| match result {
                        Ok(plan) => Message::PrepMessage(PrepMessage::Ready { plan, request }),
                        Err(e) => Message::PrepMessage(PrepMessage::Failed(e.to_string())),
                    },
                ));

                if let Some(prep) = self.download_prep.as_mut() {
                    prep.cancel = Some(handle);
                }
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
                let Some(prep) = self.download_prep.as_mut() else {
                    tracing::warn!(
                        "tried to cancel download preparation when there was NO download preparation"
                    );
                    return Task::none();
                };

                let Some(handle) = prep.cancel.take() else {
                    tracing::warn!("tried to cancel download preparation when there was no handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    tracing::warn!(
                        "tried to cancel download preparation when it was already aborted"
                    );
                    self.download_prep = None;
                    return Task::none();
                };

                handle.abort();
                self.download_prep = None;
            }
        }
        Task::none()
    }
}
