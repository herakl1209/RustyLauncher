use crate::{
    App, Message,
    downloads::{DownloadFailure, DownloadPlan, DownloadProgress, DownloadRequest, execute_plan},
    instances::{Loader, LoaderInstall},
};
use parking_lot::Mutex;
use std::sync::{Arc, atomic::Ordering};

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
                                    .push(success_toast!(t!("download_msg.success")));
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
                self.download_popup_cancel.store(true, Ordering::Relaxed);
                self.download_progress = None;
                self.toaster
                    .push(info_toast!(t!("download_msg.cancelled_download")));
            }
        }
        Task::none()
    }
}
