use parking_lot::Mutex;
use std::sync::{Arc, atomic::Ordering};

use iced::{Task, window};
use iced_toaster::{error_toast, info_toast, success_toast};

use crate::{
    App, DownloadMessage, Message,
    downloads::{DownloadProgress, DownloadRequest, execute_plan},
    loaders::forge,
    moyang::VersionDetail,
};

impl App {
    pub(crate) fn download_message_handler(&mut self, msg: DownloadMessage) -> Task<Message> {
        match msg {
            DownloadMessage::Start { plan, request } => {
                let progress = Arc::new(Mutex::new(DownloadProgress::new(request)));
                let p = progress.clone();
                self.download_progress = Some(progress);
                self.download_popup_cancel.store(false, Ordering::Relaxed);

                let cancel = self.download_popup_cancel.clone();

                let plan_task = Task::perform(execute_plan(plan, p, cancel), |_| {
                    Message::Download(DownloadMessage::Finished)
                });

                return plan_task;
            }
            DownloadMessage::Tick => {
                // tick tock, do download speed
                if let Some(ref progress) = self.download_progress {
                    let mut p = progress.lock();
                    let now = std::time::Instant::now();
                    let elapsed = now.duration_since(p.last_speed_time).as_secs_f64();
                    if elapsed > 0.5 {
                        let delta = p.bytes_downloaded.saturating_sub(p.last_speed_bytes);
                        p.speed_bytes_per_sec = delta as f64 / elapsed;
                        p.last_speed_bytes = p.bytes_downloaded;
                        p.last_speed_time = now;
                    }
                }
            }
            DownloadMessage::Finished => {
                if let Some(progress) = self.download_progress.take() {
                    let p = progress.lock();
                    if p.failed.is_empty() {
                        match &p.request {
                            DownloadRequest::Game(inst) => {
                                if let Err(e) = inst.metadata.save(&inst.path) {
                                    tracing::error!(?e, "failed to save downloaded status");
                                    self.toaster
                                        .push(error_toast!(t!("download_msg.error_save", err = e)));
                                } else {
                                    self.toaster
                                        .push(success_toast!(t!("download_msg.success")));
                                }
                                self.update_cached_instance(&inst.path, |c| {
                                    c.metadata.is_downloaded = true;
                                    match c.metadata.save(&c.path) {
                                        Ok(_) => {},
                                        Err(e) => tracing::error!(?e, "failed to save metadata for instance, to set is_downloaded=true")
                                    }
                                });
                            }
                            DownloadRequest::Injector => {}
                            DownloadRequest::Forge(inst) => {
                                let forge_task = (|| -> Option<Task<Message>> {
                                    let installer_path = std::env::temp_dir()
                                        .join(format!("forge-{}.jar", &inst.metadata.version));

                                    if !installer_path.exists() {
                                        tracing::error!("forge installer not found in temp dir");
                                        self.toaster
                                            .push(error_toast!("Forge installer download failed"));
                                        return None;
                                    }

                                    let detail_path = self
                                        .data_path
                                        .join("versions")
                                        .join(&inst.metadata.version)
                                        .join(format!("{}.json", &inst.metadata.version));

                                    let detail: VersionDetail =
                                        std::fs::read_to_string(&detail_path)
                                            .map_err(anyhow::Error::from)
                                            .and_then(|s| {
                                                serde_json::from_str(&s).map_err(Into::into)
                                            })
                                            .map_err(|e| {
                                                tracing::error!(
                                                    ?e,
                                                    "failed to read version detail for forge"
                                                );
                                                self.toaster.push(error_toast!(
                                                    "Failed to read version detail"
                                                ));
                                            })
                                            .ok()?;

                                    let needed = detail
                                        .java_version
                                        .as_ref()
                                        .map(|j| j.major_version)
                                        .unwrap_or(8);

                                    let java = self
                                        .cached_javas
                                        .as_ref()
                                        .and_then(|c| c.iter().find(|j| j.major == needed).cloned())
                                        .or_else(|| {
                                            self.toaster.push(error_toast!(format!(
                                                "No Java {needed} found for Forge installer"
                                            )));
                                            None
                                        })?;

                                    let data_path = self.data_path.clone();
                                    let inst_path = inst.path.clone();
                                    Some(Task::perform(
                                        async move {
                                            forge::patch(installer_path, java, data_path).await
                                        },
                                        move |result| match result {
                                            Ok(()) => Message::Dummy,
                                            Err(e) => {
                                                tracing::error!(?e, "forge patch failed");
                                                Message::Dummy
                                            }
                                        },
                                    ))
                                })();

                                if let Some(task) = forge_task {
                                    return task;
                                }
                            }
                        }
                    } else {
                        self.download_error_popup.open = true;
                        self.download_error_popup.failures = p.failed.clone();
                    }
                }
                return window::oldest().then(|id| {
                    if let Some(id) = id {
                        window::request_user_attention(
                            id,
                            Some(window::UserAttention::Informational),
                        )
                    } else {
                        Task::none()
                    }
                });
            }
            DownloadMessage::Cancel => {
                self.download_popup_cancel.store(true, Ordering::Relaxed);
                self.download_progress = None;
                self.toaster
                    .push(info_toast!(t!("download_msg.cancelled_download")));
            }
        }
        Task::none()
    }
}
