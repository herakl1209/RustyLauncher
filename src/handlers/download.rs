use std::sync::{Arc, Mutex, atomic::Ordering};

use iced::Task;
use iced_toaster::{error_toast, info_toast, success_toast};

use crate::{
    App, DownloadMessage, Message,
    downloads::{DownloadProgress, execute_plan},
};

impl App {
    pub(crate) fn download_message_handler(&mut self, msg: DownloadMessage) -> Task<Message> {
        match msg {
            DownloadMessage::Start { plan, target } => {
                let progress = Arc::new(Mutex::new(DownloadProgress::new(target)));
                let p = progress.clone();
                self.download_progress = Some(progress);
                self.download_popup_cancel.store(false, Ordering::Relaxed);

                let cancel = self.download_popup_cancel.clone();

                return Task::perform(
                    blocking::unblock(move || execute_plan(plan, p, cancel)),
                    |_| Message::Download(DownloadMessage::Finished),
                );
            }
            DownloadMessage::Tick => {
                // tick tock, do download speed
                if let Some(ref progress) = self.download_progress {
                    let mut p = progress.lock().unwrap();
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
                if let Some(ref progress) = self.download_progress.as_mut() {
                    let mut p = progress.lock().unwrap();
                    if p.failed.is_empty() {
                        p.instance_target.metadata.is_downloaded = true;
                        match p.instance_target.metadata.save(&p.instance_target.path) {
                            Ok(_) => {
                                self.toaster
                                    .push(success_toast!(t!("download_msg.success")));
                            }
                            Err(e) => {
                                tracing::error!(?e, "failed to save downloaded status");
                                self.toaster
                                    .push(error_toast!(t!("download_msg.error_save", err = e)));
                            }
                        }

                        // Update cache
                        if let Some(ref mut cache) = self.cached_instances.as_mut() {
                            if let Some(i) =
                                cache.iter_mut().find(|i| i.path == p.instance_target.path)
                            {
                                i.metadata.is_downloaded = true;
                            }
                        }
                    } else {
                        self.download_error_popup.open = true;
                        self.download_error_popup.failures = p.failed.clone();
                    }
                }
                self.download_progress = None;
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
