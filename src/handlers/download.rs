use crate::{
    App, Message,
    download_streamer::{
        DownloadFailure, DownloadPlan, DownloadProgress, DownloadProgressMessage, DownloadRequest,
        execute_plan,
    },
    fl,
    instances::{Loader, LoaderInstall},
    jarva::find_all_javas,
};

use iced::Task;
use iced_toaster::{info_toast, success_toast};

#[derive(Debug, Clone)]
pub(crate) enum DownloadMessage {
    Start {
        plan: DownloadPlan,
        request: DownloadRequest,
    },
    Tick,
    Finished,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct DownloadErrorPopup {
    pub open: bool,
    pub failures: Vec<DownloadFailure>,
    pub show_details: bool,
}

impl DownloadErrorPopup {
    pub fn new() -> Self {
        Self {
            open: false,
            failures: Vec::new(),
            show_details: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum DownloadErrorMsg {
    ShowDetails(bool),
    Cancel,
}

impl App {
    pub(crate) fn download_message_handler(&mut self, msg: DownloadMessage) -> Task<Message> {
        match msg {
            DownloadMessage::Start { plan, request } => {
                let mut progress = DownloadProgress::new(request);
                progress.total_batches = plan.batches.len();
                self.download_progress = Some(progress);

                let (task, handle) = Task::sip(
                    execute_plan(plan),
                    move |progress| Message::DownloadProgress(progress),
                    |_| Message::Download(DownloadMessage::Finished),
                )
                .abortable();

                self.download_cancel = Some(handle);

                return task;
            }
            DownloadMessage::Tick => {
                // tick tock, do download speed
                if let Some(p) = self.download_progress.as_mut() {
                    let now = std::time::Instant::now();
                    let elapsed = now.duration_since(p.last_speed_time).as_secs_f64();
                    if elapsed > 0.5 {
                        let delta = p.bytes_downloaded.saturating_sub(p.last_speed_bytes);
                        let instant = delta as f64 / elapsed;
                        let alpha = 0.3;
                        p.speed_bytes_per_sec =
                            alpha * instant + (1.0 - alpha) * p.speed_bytes_per_sec;
                        p.last_speed_bytes = p.bytes_downloaded;
                        p.last_speed_time = now;
                    }
                }
            }
            DownloadMessage::Finished => {
                if let Some(p) = self.download_progress.take() {
                    self.download_cancel = None;
                    if p.failed.is_empty() {
                        match &p.request {
                            DownloadRequest::Game(inst) => {
                                self.update_cached_instance(&inst.path, |c| {
                                    // transition Pending → installed variant
                                    c.metadata.install = match &c.metadata.install {
                                        LoaderInstall::Pending {
                                            loader: Loader::Fabric,
                                            loader_version,
                                        } => LoaderInstall::Fabric {
                                            version: loader_version.clone(),
                                        },
                                        LoaderInstall::Pending {
                                            loader: Loader::Quilt,
                                            loader_version,
                                        } => LoaderInstall::Quilt {
                                            version: loader_version.clone(),
                                        },
                                        LoaderInstall::Pending {
                                            loader: Loader::Forge,
                                            loader_version,
                                        } => LoaderInstall::Forge {
                                            version: loader_version.clone(),
                                        },
                                        LoaderInstall::Pending {
                                            loader: Loader::NeoForge,
                                            loader_version,
                                        } => LoaderInstall::NeoForge {
                                            version: loader_version.clone(),
                                        },
                                        LoaderInstall::Pending {
                                            loader: Loader::Vanilla,
                                            ..
                                        } => LoaderInstall::Vanilla,
                                        other => other.clone(), // already installed, leave it
                                    };
                                    c.metadata.save(&c.path).ok();
                                });
                                self.toaster
                                    .push(success_toast!(fl!("download-toast-success")));
                                // scan jarva

                                return Task::perform(
                                    async {
                                        tokio::task::spawn_blocking(|| find_all_javas())
                                            .await
                                            .unwrap()
                                    },
                                    Message::JavasRefreshed,
                                );
                            }
                            DownloadRequest::Injector => {}
                        }
                    } else {
                        self.download_error_popup.open = true;
                        self.download_error_popup.failures = p.failed.clone();
                    }
                }
            }
            DownloadMessage::Cancel => {
                let Some(handle) = self.download_cancel.take() else {
                    spdlog::warn!("tried to cancel download with no handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    spdlog::warn!("tried to cancel download when IT WAS ALREADY CANCELLED");
                    return Task::none();
                }

                handle.abort();

                self.download_progress = None;
                self.toaster.push(info_toast!(fl!("download-cancel")));
            }
        }
        Task::none()
    }

    pub(crate) fn download_progress_handler(
        &mut self,
        msg: DownloadProgressMessage,
    ) -> Task<Message> {
        let Some(progress) = self.download_progress.as_mut() else {
            return Task::none();
        };

        match msg {
            DownloadProgressMessage::Chonk(n) => progress.bytes_downloaded += n,
            DownloadProgressMessage::Rewind(n) => {
                progress.bytes_downloaded = progress.bytes_downloaded.saturating_sub(n)
            }
            DownloadProgressMessage::BytenFileCalc { bytes, files } => {
                progress.bytes_total = bytes;
                progress.files_total = files;
            }
            DownloadProgressMessage::FileStarted(url) => progress.current_file = url,
            DownloadProgressMessage::FileDone => progress.files_done += 1,
            DownloadProgressMessage::FileFailed { url, error } => {
                progress.failed.push(DownloadFailure { url, error })
            }
            DownloadProgressMessage::BatchStarted(label, index) => {
                progress.batch_index = index + 1; // this plus 1 is here to go like... 1/5, 2/5, not 0/5, 1/5
                progress.current_batch = label;
            }
        }
        Task::none()
    }
}
