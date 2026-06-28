use iced::{Task, window};
use iced_toaster::error_toast;

use crate::{
    App, Message,
    accounts::base::AccountType,
    download_streamer::{DownloadPlan, DownloadRequest},
    fl,
    handlers::download::DownloadMessage,
    instances::{Loader, LoaderInstall, MINECRAFT_DIR},
    loaders::{
        authlib_injector, fabric_quilt, forge,
        neoforge::{self},
    },
    modrinth::{self, ModrinthProjectType},
    moyang,
};
use anyhow::Context;

#[derive(Debug, Clone)]
pub(crate) enum PrepMessage {
    Start(DownloadRequest),
    Ready {
        plan: DownloadPlan,
        request: DownloadRequest,
    },
    Failed(String),
    Cancel,
}

pub(crate) struct DownloadPrep {
    pub label: &'static str,
    pub name: &'static str,
    pub cancel: Option<iced::task::Handle>,
}

impl App {
    pub(crate) fn prep_message_handler(&mut self, msg: PrepMessage) -> Task<Message> {
        match msg {
            PrepMessage::Start(request) => {
                let data_path = self.data_path.clone();
                let cached_vm = self.cached_vm.maybe_get().cloned();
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

                                let versions_folder = data_path.join("versions");

                                match &inst.metadata.install {
                                    LoaderInstall::Pending {
                                        loader: Loader::Fabric,
                                        loader_version,
                                    } => {
                                        let fabric_entry = fabric_quilt::fetch_version(
                                            &inst.metadata.version,
                                            &loader_version,
                                            fabric_quilt::FABRIC_META,
                                        )
                                        .await?;
                                        let (fabric_batch, mut fabric_detail) =
                                            fabric_quilt::apply_loader(
                                                &fabric_entry,
                                                &data_path,
                                                fabric_quilt::FABRIC_MAVEN,
                                            );

                                        plan.batches.insert(0, fabric_batch);
                                        fabric_detail.inherits_from =
                                            Some(inst.metadata.version.clone());

                                        let prefix = format!(
                                            "fabric-loader-{}-{}",
                                            loader_version, inst.metadata.version
                                        );
                                        let folder = versions_folder.join(&prefix);
                                        std::fs::create_dir_all(&folder)
                                            .context("failed to create fabric version folder")?;
                                        std::fs::write(
                                            folder.join(format!("{prefix}.json")),
                                            serde_json::to_string_pretty(&fabric_detail).context(
                                                "failed to turn fabric detail into pretty string",
                                            )?,
                                        )
                                        .context("failed to write fabric version detail")?;
                                    }
                                    LoaderInstall::Pending {
                                        loader: Loader::Quilt,
                                        loader_version,
                                    } => {
                                        let quilt_entry = fabric_quilt::fetch_version(
                                            &inst.metadata.version,
                                            &loader_version,
                                            fabric_quilt::QUILT_META,
                                        )
                                        .await?;
                                        let (quilt_batch, mut quilt_detail) =
                                            fabric_quilt::apply_loader(
                                                &quilt_entry,
                                                &data_path,
                                                fabric_quilt::QUILT_MAVEN,
                                            );

                                        plan.batches.insert(0, quilt_batch);
                                        quilt_detail.inherits_from =
                                            Some(inst.metadata.version.clone());

                                        let prefix = format!(
                                            "quilt-loader-{}-{}",
                                            loader_version, inst.metadata.version
                                        );
                                        let folder = versions_folder.join(&prefix);
                                        std::fs::create_dir_all(&folder)
                                            .context("failed to create quilt version folder")?;
                                        std::fs::write(
                                            folder.join(format!("{prefix}.json")),
                                            serde_json::to_string_pretty(&quilt_detail).context(
                                                "failed to turn quilt detail into pretty string",
                                            )?,
                                        )
                                        .context("failed to write quilt version detail")?;
                                    }
                                    LoaderInstall::Pending {
                                        loader: Loader::Forge,
                                        loader_version,
                                    } => {
                                        let installer_path = data_path.join("libraries").join(
                                            moyang::maven_to_path(&format!(
                                                "net.minecraftforge:forge:{}:installer",
                                                &loader_version
                                            )),
                                        );

                                        if !installer_path.exists() {
                                            let installer_bytes =
                                                forge::fetch_version(&loader_version).await?;

                                            if let Some(parent) = installer_path.parent() {
                                                std::fs::create_dir_all(parent)?;
                                            };

                                            std::fs::write(&installer_path, &installer_bytes)
                                                .context("failed to write forge installer bytes")?;
                                        }

                                        let profile = forge::read_install_profile(&installer_path)?;
                                        let prefix = format!(
                                            "{}-forge-{}",
                                            &inst.metadata.version, &loader_version
                                        );

                                        match profile {
                                            forge::InstallProfile::Modern(ref p) => {
                                                forge::extract_from_installer(
                                                    &installer_path,
                                                    &data_path,
                                                    &prefix,
                                                )?;
                                                plan.batches.insert(
                                                    0,
                                                    forge::profile_libraries_to_batch(
                                                        &p.libraries,
                                                        &data_path,
                                                    ),
                                                );
                                                plan.batches.insert(
                                                    0,
                                                    forge::version_libraries_to_batch(
                                                        &prefix, &data_path,
                                                    )?,
                                                );
                                            }
                                            forge::InstallProfile::Legacy(ref p) => {
                                                let version_id = forge::install_legacy(
                                                    p,
                                                    &installer_path,
                                                    &data_path,
                                                    &inst.path.join(".minecraft/mods"),
                                                    &inst.metadata.version,
                                                    inst.metadata
                                                        .install
                                                        .loader_version()
                                                        .unwrap_or(""),
                                                )
                                                .await?;
                                                plan.batches.insert(
                                                    0,
                                                    forge::version_libraries_to_batch(
                                                        &version_id,
                                                        &data_path,
                                                    )?,
                                                );
                                            }
                                        }
                                    }
                                    LoaderInstall::Pending {
                                        loader: Loader::NeoForge,
                                        loader_version,
                                    } => {
                                        let installer_path = data_path.join("libraries").join(
                                            moyang::maven_to_path(&format!(
                                                "net.neoforged:neoforge:{}:installer",
                                                &loader_version
                                            )),
                                        );

                                        if !installer_path.exists() {
                                            let installer_bytes =
                                                neoforge::fetch_version(&loader_version).await?;

                                            if let Some(parent) = installer_path.parent() {
                                                std::fs::create_dir_all(parent)?;
                                            };

                                            std::fs::write(&installer_path, &installer_bytes)
                                                .context(
                                                    "failed to write neoforge installer bytes",
                                                )?;
                                        }

                                        let profile = forge::read_install_profile(&installer_path)?;
                                        let prefix = format!("neoforge-{}", &loader_version);
                                        match profile {
                                            forge::InstallProfile::Modern(ref p) => {
                                                forge::extract_from_installer(
                                                    &installer_path,
                                                    &data_path,
                                                    &prefix,
                                                )?;
                                                plan.batches.insert(
                                                    0,
                                                    forge::profile_libraries_to_batch(
                                                        &p.libraries,
                                                        &data_path,
                                                    ),
                                                );
                                                plan.batches.insert(
                                                    0,
                                                    forge::version_libraries_to_batch(
                                                        &prefix, &data_path,
                                                    )?,
                                                );
                                            }
                                            _ => unreachable!(),
                                        }
                                    }
                                    _ => {}
                                }

                                let vanilla_folder = versions_folder.join(&inst.metadata.version);
                                std::fs::create_dir_all(&vanilla_folder)
                                    .context("failed to create vanilla version directory")?;

                                let vanilla_detail_path =
                                    vanilla_folder.join(format!("{}.json", &inst.metadata.version));
                                if !vanilla_detail_path.exists() {
                                    std::fs::write(
                                        vanilla_detail_path,
                                        serde_json::to_string_pretty(&detail).context("failed to turn vanilla version detail into pretty string")?
                                    ).context("failed to write vanilla version detail")?;
                                }

                                if needs_authlib {
                                    let authlib_batch =
                                        authlib_injector::get_batch(&data_path).await?;
                                    plan.batches.push(authlib_batch);
                                }

                                Ok(plan)
                            }
                            DownloadRequest::Modrinth {
                                base_path,
                                project_type,
                                versions,
                            } => {
                                let path = base_path.join(MINECRAFT_DIR).join(match project_type {
                                    ModrinthProjectType::Mod => "mods",
                                    ModrinthProjectType::Resourcepack => "resourcepacks",
                                    ModrinthProjectType::Shader => "shaderpacks",
                                    _ => todo!(),
                                });

                                let modrinth_batch = modrinth::versions_to_batch(&versions, &path);

                                Ok(DownloadPlan {
                                    batches: vec![modrinth_batch],
                                })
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
                        Err(e) => Message::PrepMessage(PrepMessage::Failed(format!("{e:#}"))),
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
                spdlog::error!("failed to prep download: {:?}", e);
                self.toaster.push(error_toast!(fl!(
                    "download-prep-fail",
                    error = format!("{e:#}")
                )));

                if let Some(id) = self.main_window_id.as_ref() {
                    return window::request_user_attention(
                        id.clone(),
                        Some(window::UserAttention::Critical),
                    );
                };
            }
            PrepMessage::Cancel => {
                let Some(prep) = self.download_prep.as_mut() else {
                    spdlog::warn!(
                        "tried to cancel download preparation when there was, in fact, no download preparation."
                    );
                    return Task::none();
                };

                let Some(handle) = prep.cancel.take() else {
                    spdlog::warn!("tried to cancel download preparation when there was no handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    spdlog::warn!(
                        "tried to cancel download preparation when IT WAS ALREADY CANCELLED"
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
