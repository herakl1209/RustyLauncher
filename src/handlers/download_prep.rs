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

                                let (mut plan, detail) = moyang::build_download_plan(
                                    &url,
                                    &data_path,
                                    &inst.metadata.version,
                                    available_majors,
                                )
                                .await?;

                                let mut loader_version = None;
                                let mut loader_detail = None;

                                match inst.metadata.loader {
                                    Loader::Vanilla => {}
                                    Loader::Fabric => {
                                        let fabric_entry = fabric_quilt::fetch_latest_stable(
                                            &inst.metadata.version,
                                            fabric_quilt::FABRIC_META,
                                        )
                                        .await?;
                                        let (fabric_batch, mut fabric_detail) =
                                            fabric_quilt::apply_loader(
                                                &fabric_entry,
                                                // &mut detail,
                                                &data_path,
                                                fabric_quilt::FABRIC_MAVEN,
                                            );
                                        plan.batches.insert(0, fabric_batch);
                                        fabric_detail.inherits_from =
                                            Some(inst.metadata.version.clone());

                                        loader_version = Some(fabric_entry.loader.version);
                                        loader_detail = Some(fabric_detail);
                                    }
                                    Loader::Quilt => {
                                        let quilt_entry = fabric_quilt::fetch_latest_stable(
                                            &inst.metadata.version,
                                            fabric_quilt::QUILT_META,
                                        )
                                        .await?;
                                        let (quilt_batch, mut quilt_detail) =
                                            fabric_quilt::apply_loader(
                                                &quilt_entry,
                                                // &mut detail,
                                                &data_path,
                                                fabric_quilt::QUILT_MAVEN,
                                            );
                                        plan.batches.insert(0, quilt_batch);
                                        quilt_detail.inherits_from =
                                            Some(inst.metadata.version.clone());

                                        loader_version = Some(quilt_entry.loader.version);
                                        loader_detail = Some(quilt_detail);
                                    }
                                    Loader::Forge | Loader::NeoForge => {}
                                }

                                if needs_authlib {
                                    // authlib injector
                                    let authlib_batch =
                                        authlib_injector::get_batch(&data_path).await?;
                                    plan.batches.push(authlib_batch);
                                }

                                // cache version detail here ;)
                                // let prefix = if inst.metadata.loader != Loader::NeoForge
                                //     && inst.metadata.loader != Loader::Forge
                                // {
                                //     &inst.metadata.version
                                // } else {
                                //     &inst.metadata.version_prefix()
                                // };

                                // let version_folder = &data_path.join("versions").join(prefix);
                                // std::fs::create_dir_all(version_folder)?;

                                // let json = serde_json::to_string_pretty(&detail)?;
                                // std::fs::write(
                                //     version_folder.join(format!("{}.json", prefix)),
                                //     &json,
                                // )?;
                                //
                                let vanilla_folder =
                                    data_path.join("versions").join(&inst.metadata.version);
                                std::fs::create_dir_all(&vanilla_folder)?;
                                std::fs::write(
                                    vanilla_folder.join(format!("{}.json", inst.metadata.version)),
                                    serde_json::to_string_pretty(&detail)?,
                                )?;

                                if let Some(loader_detail) = loader_detail {
                                    // Build prefix using the loader_version we just obtained,
                                    // because inst.metadata.loader_version hasn't been set yet
                                    // (that happens later in PrepMessage::Ready).
                                    let prefix = match (&inst.metadata.loader, &loader_version) {
                                        (Loader::Fabric, Some(v)) => {
                                            format!("fabric-loader-{}-{}", v, inst.metadata.version)
                                        }
                                        (Loader::Quilt, Some(v)) => {
                                            format!("quilt-loader-{}-{}", v, inst.metadata.version)
                                        }
                                        (Loader::Forge, Some(v)) => {
                                            format!("{}-forge-{}", inst.metadata.version, v)
                                        }
                                        (Loader::NeoForge, Some(v)) => format!("neoforge-{v}"),
                                        _ => inst.metadata.version.clone(),
                                    };
                                    let loader_folder = data_path.join("versions").join(&prefix);
                                    std::fs::create_dir_all(&loader_folder)?;
                                    std::fs::write(
                                        loader_folder.join(format!("{}.json", prefix)),
                                        serde_json::to_string_pretty(&loader_detail)?,
                                    )?;
                                }

                                Ok((plan, loader_version))
                            }
                            DownloadRequest::Injector => {
                                let authlib_batch = authlib_injector::get_batch(&data_path).await?;
                                Ok((
                                    DownloadPlan {
                                        batches: vec![authlib_batch],
                                    },
                                    None,
                                ))
                            }
                            DownloadRequest::Forge(inst) => {
                                let forge_latest =
                                    forge::fetch_latest_stable(&inst.metadata.version).await?;

                                Ok((
                                    DownloadPlan {
                                        batches: vec![forge_latest],
                                    },
                                    None,
                                ))
                            }
                            DownloadRequest::NeoForge(inst) => {
                                let neoforge_latest =
                                    neoforge::fetch_latest_stable(&inst.metadata.version).await?;

                                Ok((
                                    DownloadPlan {
                                        batches: vec![neoforge_latest],
                                    },
                                    None,
                                ))
                            }
                        }
                    },
                    move |result: anyhow::Result<(DownloadPlan, Option<String>)>| match result {
                        Ok((plan, version)) => Message::PrepMessage(PrepMessage::Ready {
                            plan,
                            request,
                            loader_version: version,
                        }),
                        Err(e) => Message::PrepMessage(PrepMessage::Failed(e.to_string())),
                    },
                ));

                if let Some(prep) = self.download_prep.as_mut() {
                    prep.cancel = Some(handle);
                }
                return task;
            }
            PrepMessage::Ready {
                plan,
                mut request,
                loader_version,
            } => {
                self.download_prep = None;

                if let (Some(version), DownloadRequest::Game(inst)) =
                    (loader_version.as_ref(), &mut request)
                {
                    inst.metadata.loader_version = Some(version.clone());
                    if let Err(e) = inst.metadata.save(&inst.path) {
                        tracing::error!(
                            ?e,
                            "failed to save instance metadata after changing loader version"
                        )
                    }
                    self.update_cached_instance(&inst.path, |c| {
                        c.metadata.loader_version = Some(version.clone());
                    })
                }
                return Task::done(Message::Download(DownloadMessage::Start { plan, request }));
            }
            PrepMessage::Failed(e) => {
                self.download_prep = None;
                tracing::error!(?e, "failed to prep version install");
                self.toaster.push(error_toast!(t!(
                    "download_prep.failed",
                    err = format!("{e:#}")
                )));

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
