use anyhow::Context;
use parking_lot::Mutex;
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
};

use iced::{Task, window};
use iced_toaster::{error_toast, info_toast, success_toast};

use crate::{
    App, DownloadMessage, Message,
    downloads::{DownloadProgress, DownloadRequest, execute_plan},
    jarva::JavaInstall,
    loaders::{forge, neoforge},
    moyang::VersionDetail,
    types::LoggingPopup,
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
                                    self.toaster.push(error_toast!(t!(
                                        "download_msg.error_save",
                                        err = format!("{e:#}")
                                    )));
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
                            DownloadRequest::Forge(locked_inst) => {
                                // Entirely rewrite Forge handling to actually be robust...
                                // oh yeah also spawn logging UI

                                let inst = locked_inst.clone();

                                let (id, open_task) = self
                                    .log4r_popup
                                    .start(t!("log4r.title", name = "Forge").into(), inst.path);
                                self.log_window_id = Some(id);

                                let (task, handle) = Task::abortable(forge::patch_stream(
                                    inst.metadata.version,
                                    self.cached_javas.clone(),
                                    self.data_path.clone(),
                                    "forge".into(),
                                ));

                                self.log4r_popup.cancel_handle = Some(handle);

                                return Task::batch([task, open_task]);
                            }
                            DownloadRequest::NeoForge(locked_inst) => {
                                let inst = locked_inst.clone();

                                let (id, open_task) = self
                                    .log4r_popup
                                    .start(t!("log4r.title", name = "NeoForge").into(), inst.path);
                                self.log_window_id = Some(id);

                                let (task, handle) = Task::abortable(forge::patch_stream(
                                    inst.metadata.version,
                                    self.cached_javas.clone(),
                                    self.data_path.clone(),
                                    "neoforge".into(),
                                ));

                                self.log4r_popup.cancel_handle = Some(handle);
                                return Task::batch([task, open_task]);
                            }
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
